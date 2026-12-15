//! Zirky AI Multi-Provider Engine.
//!
//! Supports OpenRouter (PKCE or API key), OpenAI (ChatGPT SSO or API key),
//! and local LM Studio / Ollama endpoints, plus live `/models` discovery.

pub mod chat;
pub mod oauth;

use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AiProvider {
    OpenRouter,
    OpenAi,
    LmStudio,
    Ollama,
}

impl AiProvider {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "openai" => Self::OpenAi,
            "lmstudio" | "lm-studio" => Self::LmStudio,
            "ollama" | "local" => Self::Ollama,
            _ => Self::OpenRouter,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OpenRouter => "openrouter",
            Self::OpenAi => "openai",
            Self::LmStudio => "lmstudio",
            Self::Ollama => "ollama",
        }
    }

    pub fn default_base_url(&self) -> &'static str {
        match self {
            Self::OpenRouter => "https://openrouter.ai/api/v1",
            Self::OpenAi => "https://api.openai.com/v1",
            Self::LmStudio => "http://127.0.0.1:1234/v1",
            Self::Ollama => "http://127.0.0.1:11434/v1",
        }
    }

    pub fn default_model(&self) -> &'static str {
        match self {
            Self::OpenRouter => "openrouter/auto",
            Self::OpenAi => "gpt-4o-mini",
            Self::LmStudio => "local-model",
            Self::Ollama => "llama3.2",
        }
    }

    pub fn requires_api_key(&self) -> bool {
        !matches!(self, Self::Ollama | Self::LmStudio)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyAiConfig {
    pub provider: String,
    pub model: Option<String>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedRemediationAction {
    pub label: String,
    pub tool_name: String,
    pub arguments: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyCrashDiagnosis {
    pub root_cause: String,
    pub severity: String,
    pub explanation: String,
    pub suggested_actions: Vec<SuggestedRemediationAction>,
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommendedModItem {
    pub title: String,
    pub slug_or_id: String,
    pub role: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyModpackPlan {
    pub pack_name: String,
    pub theme_summary: String,
    pub recommended_mods: Vec<RecommendedModItem>,
    pub shader_suggestion: Option<String>,
    pub caveats: Vec<String>,
}

const CRASH_SYSTEM_PROMPT: &str = r#"You are Zirky, an expert Minecraft server & modpack SRE assistant inside Zircon.
Analyze the crash log and installed mod list. Respond ONLY with valid JSON matching this exact schema:
{
  "rootCause": "short one-line root cause",
  "severity": "critical" | "warning" | "info",
  "explanation": "clear, plain-English explanation for the server owner (2-4 sentences)",
  "suggestedActions": [
    {
      "label": "Human-readable action button label",
      "toolName": "toggle_mod_status" | "patch_config_file" | "verify_server_boot",
      "arguments": {}
    }
  ],
  "confidence": 0.0
}"#;

const ARCHITECT_SYSTEM_PROMPT: &str = r#"You are Zirky, an expert Minecraft modpack architect inside Zircon.
Given a theme prompt, Minecraft version, and loader, design a cohesive, crash-free modpack recommendation.
Respond ONLY with valid JSON matching this exact schema:
{
  "packName": "creative pack title",
  "themeSummary": "1-2 sentence overview of the gameplay experience",
  "recommendedMods": [
    {
      "title": "Mod Name",
      "slugOrId": "modrinth-slug-if-known",
      "role": "Core | Performance | Worldgen | Magic | Tech | QoL",
      "reason": "why this mod fits the theme"
    }
  ],
  "shaderSuggestion": "optional shader pack name or null",
  "caveats": ["optional compatibility or RAM notes"]
}"#;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyModelInfo {
    pub id: String,
    pub name: String,
    pub context_length: Option<u64>,
    pub is_free: bool,
    pub pricing_label: Option<String>,
    pub created: Option<u64>,
}

/// Lists live available models from the selected provider.
/// OpenRouter's `/api/v1/models` and local Ollama `/api/tags` work without an API key.
pub async fn list_models(cfg: &ZirkyAiConfig) -> Result<Vec<ZirkyModelInfo>, String> {
    let provider = AiProvider::from_str_lossy(&cfg.provider);
    let api_key = cfg
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let base_url = cfg
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| provider.default_base_url())
        .trim_end_matches('/');

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    match provider {
        AiProvider::OpenRouter => {
            let url = format!("{base_url}/models");
            let resp = client
                .get(&url)
                .header("Accept", "application/json")
                .send()
                .await
                .map_err(|e| format!("OpenRouter models request failed: {e}"))?;
            let status = resp.status();
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Invalid OpenRouter models JSON: {e}"))?;
            if !status.is_success() {
                return Err(format!("OpenRouter models error ({status}): {val}"));
            }
            let mut models = Vec::new();
            models.push(ZirkyModelInfo {
                id: "openrouter/auto".to_string(),
                name: "OpenRouter Auto (Best Available)".to_string(),
                context_length: None,
                is_free: false,
                pricing_label: Some("Auto".to_string()),
                created: Some(u64::MAX),
            });
            if let Some(arr) = val["data"].as_array() {
                for item in arr {
                    let Some(id) = item["id"].as_str() else { continue };
                    let name = item["name"].as_str().unwrap_or(id).to_string();
                    let context_length = item["context_length"].as_u64();
                    let created = item["created"].as_u64();
                    let prompt_price = item["pricing"]["prompt"].as_str().unwrap_or("");
                    let comp_price = item["pricing"]["completion"].as_str().unwrap_or("");
                    let is_free = id.ends_with(":free")
                        || (prompt_price == "0" && comp_price == "0");
                    let pricing_label = if is_free {
                        Some("Free".to_string())
                    } else if let Ok(p) = prompt_price.parse::<f64>() {
                        if p > 0.0 {
                            Some(format!("${:.2}/1M in", p * 1_000_000.0))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    models.push(ZirkyModelInfo {
                        id: id.to_string(),
                        name,
                        context_length,
                        is_free,
                        pricing_label,
                        created,
                    });
                }
            }
            models.sort_by(|a, b| b.created.unwrap_or(0).cmp(&a.created.unwrap_or(0)));
            Ok(models)
        }
        AiProvider::Ollama => {
            let root = base_url.strip_suffix("/v1").unwrap_or(base_url);
            let url = format!("{root}/api/tags");
            let resp = client
                .get(&url)
                .send()
                .await
                .map_err(|e| format!("Could not reach local Ollama at {root}: {e}"))?;
            let status = resp.status();
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Invalid Ollama tags JSON: {e}"))?;
            if !status.is_success() {
                return Err(format!("Ollama error ({status}): {val}"));
            }
            let mut models = Vec::new();
            if let Some(arr) = val["models"].as_array() {
                for item in arr {
                    let Some(name) = item["name"].as_str() else { continue };
                    models.push(ZirkyModelInfo {
                        id: name.to_string(),
                        name: name.to_string(),
                        context_length: None,
                        is_free: true,
                        pricing_label: Some("Local".to_string()),
                        created: None,
                    });
                }
            }
            Ok(models)
        }
        AiProvider::LmStudio => {
            let url = format!("{base_url}/models");
            let resp = client
                .get(&url)
                .send()
                .await
                .map_err(|e| format!("Could not reach LM Studio at {base_url}: {e}"))?;
            let status = resp.status();
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Invalid LM Studio models JSON: {e}"))?;
            if !status.is_success() {
                return Err(format!("LM Studio models error ({status}): {val}"));
            }
            let mut models = Vec::new();
            if let Some(arr) = val["data"].as_array() {
                for item in arr {
                    let Some(id) = item["id"].as_str() else { continue };
                    models.push(ZirkyModelInfo {
                        id: id.to_string(),
                        name: id.to_string(),
                        context_length: None,
                        is_free: true,
                        pricing_label: Some("Local".to_string()),
                        created: item["created"].as_u64(),
                    });
                }
            }
            Ok(models)
        }
        AiProvider::OpenAi => {
            let Some(key) = api_key else {
                return Err(format!(
                    "Sign in or add your {} API key first to fetch live models.",
                    provider.as_str()
                ));
            };
            let url = format!("{base_url}/models");
            let resp = client
                .get(&url)
                .header("Authorization", format!("Bearer {key}"))
                .send()
                .await
                .map_err(|e| format!("{} models request failed: {e}", provider.as_str()))?;
            let status = resp.status();
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Invalid {} models JSON: {e}", provider.as_str()))?;
            if !status.is_success() {
                return Err(format!("{} models error ({status}): {val}", provider.as_str()));
            }
            let mut models = Vec::new();
            if let Some(arr) = val["data"].as_array() {
                for item in arr {
                    let Some(id) = item["id"].as_str() else { continue };
                    if provider == AiProvider::OpenAi {
                        let lower = id.to_ascii_lowercase();
                        let is_chat = lower.starts_with("gpt-")
                            || lower.starts_with("o1")
                            || lower.starts_with("o3")
                            || lower.starts_with("o4")
                            || lower.contains("codex")
                            || lower.contains("chatgpt");
                        if !is_chat || lower.contains("realtime") || lower.contains("audio") || lower.contains("tts") || lower.contains("transcribe") {
                            continue;
                        }
                    }
                    models.push(ZirkyModelInfo {
                        id: id.to_string(),
                        name: id.to_string(),
                        context_length: None,
                        is_free: false,
                        pricing_label: None,
                        created: item["created"].as_u64(),
                    });
                }
            }
            models.sort_by(|a, b| b.created.unwrap_or(0).cmp(&a.created.unwrap_or(0)));
            Ok(models)
        }
    }
}

/// Runs crash triage against the configured AI provider.
pub async fn diagnose_crash(
    cfg: &ZirkyAiConfig,
    log_excerpt: &str,
    installed_mods: &[String],
) -> Result<ZirkyCrashDiagnosis, String> {
    let mods_preview = if installed_mods.is_empty() {
        "None listed".to_string()
    } else {
        installed_mods
            .iter()
            .take(80)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    };
    let user_prompt = format!(
        "Installed mods:\n{mods_preview}\n\nCrash / Log excerpt:\n{}",
        truncate_chars(log_excerpt, 8000)
    );

    let raw = complete_json_prompt(cfg, CRASH_SYSTEM_PROMPT, &user_prompt).await?;
    let cleaned = strip_markdown_json_fence(&raw);
    serde_json::from_str::<ZirkyCrashDiagnosis>(cleaned)
        .map_err(|e| format!("Failed to parse Zirky crash diagnosis JSON: {e}\nRaw: {cleaned}"))
}

/// Runs thematic modpack architecture against the configured AI provider.
pub async fn architect_modpack(
    cfg: &ZirkyAiConfig,
    theme_prompt: &str,
    mc_version: &str,
    loader: &str,
) -> Result<ZirkyModpackPlan, String> {
    let user_prompt = format!(
        "Minecraft Version: {mc_version}\nMod Loader: {loader}\nUser Theme Request: {theme_prompt}"
    );
    let raw = complete_json_prompt(cfg, ARCHITECT_SYSTEM_PROMPT, &user_prompt).await?;
    let cleaned = strip_markdown_json_fence(&raw);
    serde_json::from_str::<ZirkyModpackPlan>(cleaned)
        .map_err(|e| format!("Failed to parse Zirky modpack plan JSON: {e}\nRaw: {cleaned}"))
}

async fn complete_json_prompt(
    cfg: &ZirkyAiConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let provider = AiProvider::from_str_lossy(&cfg.provider);
    let api_key = cfg
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if provider.requires_api_key() && api_key.is_none() {
        return Err(format!(
            "No API key configured for {}. Add your API key in Settings -> Zirky AI.",
            provider.as_str()
        ));
    }

    let model = cfg
        .model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| provider.default_model());
    let base_url = cfg
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| provider.default_base_url())
        .trim_end_matches('/');

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    // OpenAI-compatible schema: OpenRouter, OpenAI, LM Studio, Ollama
    let url = format!("{base_url}/chat/completions");
    let mut body = json!({
        "model": model,
        "temperature": 0.2,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ]
    });
    if provider == AiProvider::OpenAi {
        body["response_format"] = json!({ "type": "json_object" });
    }

    let mut req = client.post(&url).header("content-type", "application/json");
    if let Some(key) = api_key {
        req = req.header("Authorization", format!("Bearer {key}"));
    }
    if provider == AiProvider::OpenRouter {
        req = req
            .header("HTTP-Referer", "https://zircon.local")
            .header("X-Title", "Zircon");
    }

    let resp = req
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("{} request failed: {e}", provider.as_str()))?;
    let status = resp.status();
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid {} JSON response: {e}", provider.as_str()))?;
    if !status.is_success() {
        return Err(format!("{} error ({status}): {val}", provider.as_str()));
    }

    val["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| format!("Unexpected {} response shape: {val}", provider.as_str()))
}

pub fn strip_markdown_json_fence(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```json") {
        return rest.trim().strip_suffix("```").unwrap_or(rest).trim();
    }
    if let Some(rest) = trimmed.strip_prefix("```") {
        return rest.trim().strip_suffix("```").unwrap_or(rest).trim();
    }
    trimmed
}

fn truncate_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => &s[..idx],
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_defaults_and_auth_requirements() {
        assert_eq!(AiProvider::from_str_lossy("openrouter"), AiProvider::OpenRouter);
        assert_eq!(AiProvider::from_str_lossy("openai"), AiProvider::OpenAi);
        assert_eq!(AiProvider::from_str_lossy("lmstudio"), AiProvider::LmStudio);
        assert_eq!(AiProvider::from_str_lossy("ollama"), AiProvider::Ollama);
        assert!(AiProvider::OpenAi.requires_api_key());
        assert!(AiProvider::OpenRouter.requires_api_key());
        assert!(!AiProvider::LmStudio.requires_api_key());
        assert!(!AiProvider::Ollama.requires_api_key());
    }

    #[test]
    fn strips_markdown_fences_and_parses_diagnosis() {
        let fenced = "```json\n{\"rootCause\":\"Mixin conflict\",\"severity\":\"critical\",\"explanation\":\"Sodium conflicted.\",\"suggestedActions\":[],\"confidence\":0.92}\n```";
        let cleaned = strip_markdown_json_fence(fenced);
        let parsed: ZirkyCrashDiagnosis = serde_json::from_str(cleaned).unwrap();
        assert_eq!(parsed.root_cause, "Mixin conflict");
        assert_eq!(parsed.severity, "critical");
    }

    #[tokio::test]
    async fn missing_key_returns_clear_error_for_cloud_provider() {
        let cfg = ZirkyAiConfig {
            provider: "openai".into(),
            model: None,
            api_key: None,
            base_url: None,
        };
        let err = diagnose_crash(&cfg, "crash", &[]).await.unwrap_err();
        assert!(err.contains("No API key configured"));
    }
}
