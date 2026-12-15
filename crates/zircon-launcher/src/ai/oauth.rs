//! OAuth 2.0 PKCE flows for Zirky AI:
//! - Sign in with ChatGPT (OpenAI dynamic client registration + plan-usage sharing)
//! - Connect OpenRouter (PKCE -> user-scoped `sk-or-v1-...` API key)

use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const OPENAI_AUTHORIZE_URL: &str = "https://auth.openai.com/oauth/authorize";
const OPENAI_TOKEN_URL: &str = "https://auth.openai.com/api/accounts/oauth/token";
const OPENROUTER_AUTH_URL: &str = "https://openrouter.ai/auth";
const OPENROUTER_KEYS_URL: &str = "https://openrouter.ai/api/v1/auth/keys";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenAiOAuthSession {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<u64>,
    pub client_id: Option<String>,
}

pub fn generate_pkce_pair() -> Result<(String, String), String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| format!("RNG error: {e}"))?;
    let verifier = URL_SAFE_NO_PAD.encode(bytes);
    let challenge = derive_s256_challenge(&verifier);
    Ok((verifier, challenge))
}

pub fn derive_s256_challenge(verifier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let digest = hasher.finalize();
    URL_SAFE_NO_PAD.encode(digest)
}

pub fn random_state_token() -> Result<String, String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| format!("RNG error: {e}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn parse_query_params(request_line: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some(path_part) = request_line.split_whitespace().nth(1) else {
        return map;
    };
    let Ok(parsed) = url::Url::parse(&format!("http://127.0.0.1{path_part}")) else {
        return map;
    };
    for (k, v) in parsed.query_pairs() {
        map.insert(k.to_string(), v.to_string());
    }
    map
}

async fn wait_for_loopback_callback(listener: TcpListener) -> Result<HashMap<String, String>, String> {
    let accept_res = tokio::time::timeout(Duration::from_secs(180), listener.accept())
        .await
        .map_err(|_| "Timed out waiting for browser authorization (3 minutes).".to_string())?
        .map_err(|e| format!("Loopback accept failed: {e}"))?;

    let (mut socket, _) = accept_res;
    let mut buf = [0u8; 8192];
    let n = socket
        .read(&mut buf)
        .await
        .map_err(|e| format!("Failed reading callback request: {e}"))?;
    let raw = String::from_utf8_lossy(&buf[..n]);
    let first_line = raw.lines().next().unwrap_or("");
    let params = parse_query_params(first_line);

    let html = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Zircon AI Connected</title>
<style>body{margin:0;background:#070b10;color:#e2e8f0;font-family:system-ui,sans-serif;display:grid;place-items:center;height:100vh}
.card{padding:28px 34px;border-radius:16px;background:#0f1621;border:1px solid rgba(71,210,201,.35);text-align:center;max-width:420px}
h2{margin:0 0 8px;color:#6ef3eb}p{margin:0;font-size:14px;color:#94a3b8}</style></head>
<body><div class="card"><h2>Connected to Zircon</h2><p>Authorization succeeded. You can close this browser tab and return to Zircon Launcher.</p></div></body></html>"#;

    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        html.len(),
        html
    );
    let _ = socket.write_all(response.as_bytes()).await;
    let _ = socket.shutdown().await;

    if let Some(err) = params.get("error") {
        let desc = params
            .get("error_description")
            .cloned()
            .unwrap_or_else(|| err.clone());
        return Err(format!("Authorization denied: {desc}"));
    }

    Ok(params)
}

/// Runs OpenRouter's OAuth PKCE flow and returns a user-scoped `sk-or-v1-...` API key.
pub async fn connect_openrouter_oauth() -> Result<String, String> {
    let (verifier, challenge) = generate_pkce_pair()?;
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to bind local OAuth callback port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read local port: {e}"))?
        .port();
    let callback_url = format!("http://127.0.0.1:{port}/callback");

    let mut auth_url = url::Url::parse(OPENROUTER_AUTH_URL).unwrap();
    auth_url
        .query_pairs_mut()
        .append_pair("callback_url", &callback_url)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256");

    open::that(auth_url.as_str()).map_err(|e| format!("Failed to open browser: {e}"))?;
    let params = wait_for_loopback_callback(listener).await?;
    let code = params
        .get("code")
        .cloned()
        .ok_or_else(|| "OpenRouter callback did not include an authorization code.".to_string())?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .post(OPENROUTER_KEYS_URL)
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .json(&serde_json::json!({
            "code": code,
            "code_verifier": verifier,
            "code_challenge_method": "S256"
        }))
        .send()
        .await
        .map_err(|e| format!("OpenRouter key exchange failed: {e}"))?;

    let status = resp.status();
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid OpenRouter key response: {e}"))?;
    if !status.is_success() {
        return Err(format!("OpenRouter key exchange error ({status}): {body}"));
    }

    body["key"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| format!("OpenRouter response missing 'key': {body}"))
}

/// Runs OpenAI's "Sign in with ChatGPT" (SIWC) OAuth PKCE flow with dynamic client registration.
pub async fn connect_openai_oauth(
    existing_client_id: Option<&str>,
    host_id: &str,
) -> Result<OpenAiOAuthSession, String> {
    let (verifier, challenge) = generate_pkce_pair()?;
    let state = random_state_token()?;
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to bind local OAuth callback port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read local port: {e}"))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");
    let client_id = existing_client_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("dynamic_agent_client");

    let mut auth_url = url::Url::parse(OPENAI_AUTHORIZE_URL).unwrap();
    auth_url
        .query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair(
            "scope",
            "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct",
        )
        .append_pair("resource", "https://api.openai.com/v1")
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &state)
        .append_pair("agent_name_hint", "Zircon Launcher")
        .append_pair("ext_agent_host_id", host_id);

    open::that(auth_url.as_str()).map_err(|e| format!("Failed to open browser: {e}"))?;
    let params = wait_for_loopback_callback(listener).await?;

    if params.get("state").map(String::as_str) != Some(state.as_str()) {
        return Err("OAuth state mismatch; aborting sign-in for security.".to_string());
    }
    let code = params
        .get("code")
        .cloned()
        .ok_or_else(|| "OpenAI callback did not include an authorization code.".to_string())?;
    let issued_client_id = params
        .get("client_id")
        .cloned()
        .or_else(|| existing_client_id.map(str::to_string));

    let effective_client_id = issued_client_id
        .as_deref()
        .unwrap_or("dynamic_agent_client");

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .post(OPENAI_TOKEN_URL)
        .form(&[
            ("grant_type", "authorization_code"),
            ("client_id", effective_client_id),
            ("code", code.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("code_verifier", verifier.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("OpenAI token exchange failed: {e}"))?;

    parse_openai_token_response(resp, issued_client_id).await
}

/// Refreshes an existing OpenAI SIWC OAuth session using its refresh token.
pub async fn refresh_openai_oauth_token(
    refresh_token: &str,
    client_id: &str,
) -> Result<OpenAiOAuthSession, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .post(OPENAI_TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", client_id),
            ("refresh_token", refresh_token),
        ])
        .send()
        .await
        .map_err(|e| format!("OpenAI token refresh failed: {e}"))?;

    parse_openai_token_response(resp, Some(client_id.to_string())).await
}

async fn parse_openai_token_response(
    resp: reqwest::Response,
    fallback_client_id: Option<String>,
) -> Result<OpenAiOAuthSession, String> {
    let status = resp.status();
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid OpenAI token JSON: {e}"))?;
    if !status.is_success() {
        return Err(format!("OpenAI token error ({status}): {body}"));
    }

    let access_token = body["access_token"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("OpenAI token response missing access_token: {body}"))?;
    let refresh_token = body["refresh_token"].as_str().map(str::to_string);
    let expires_in = body["expires_in"].as_u64();
    let expires_at = expires_in.map(|secs| unix_now().saturating_add(secs));
    let client_id = body["client_id"]
        .as_str()
        .map(str::to_string)
        .or(fallback_client_id);

    Ok(OpenAiOAuthSession {
        access_token,
        refresh_token,
        expires_at,
        client_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_matches_rfc7636_vector() {
        // RFC 7636 Appendix B test vector
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let expected = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
        assert_eq!(derive_s256_challenge(verifier), expected);
    }

    #[test]
    fn parses_loopback_callback_query_params() {
        let params = parse_query_params("GET /callback?code=abc123&state=xyz&client_id=oaiapp_42 HTTP/1.1");
        assert_eq!(params.get("code").map(String::as_str), Some("abc123"));
        assert_eq!(params.get("state").map(String::as_str), Some("xyz"));
        assert_eq!(params.get("client_id").map(String::as_str), Some("oaiapp_42"));
    }
}
