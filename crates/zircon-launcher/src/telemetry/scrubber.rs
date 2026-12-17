//! Zero-PII payload scrubber for outgoing telemetry and crash reports.

use std::sync::OnceLock;

use regex::Regex;

static PATH_USER_REGEX: OnceLock<Regex> = OnceLock::new();
static RCON_PASS_REGEX: OnceLock<Regex> = OnceLock::new();
static TOKEN_REGEX: OnceLock<Regex> = OnceLock::new();
static API_KEY_REGEX: OnceLock<Regex> = OnceLock::new();
static IPV4_REGEX: OnceLock<Regex> = OnceLock::new();

/// Strips OS usernames, RCON passwords, bearer/JWT tokens, API keys, and
/// non-loopback IPv4 addresses from any text before it leaves the user's machine.
pub fn scrub_payload(input: &str) -> String {
    let user_re = PATH_USER_REGEX.get_or_init(|| {
        Regex::new(r"(?i)(?:Users|home)([/\\])([^/\\\s]+)").expect("valid user path regex")
    });
    let pass_re = RCON_PASS_REGEX.get_or_init(|| {
        Regex::new(r"(?i)(rcon\.password\s*=\s*)([^\r\n]+)").expect("valid rcon regex")
    });
    let token_re = TOKEN_REGEX.get_or_init(|| {
        Regex::new(r"(?i)(bearer\s+|jwt\s+|token\s*=\s*|api_key\s*=\s*)([A-Za-z0-9\-_.]{20,})")
            .expect("valid token regex")
    });
    let api_key_re = API_KEY_REGEX.get_or_init(|| {
        Regex::new(r"\b(?:sk|pk|ghp|xoxb)-[A-Za-z0-9\-_]{16,}\b").expect("valid api key regex")
    });
    let ipv4_re = IPV4_REGEX.get_or_init(|| {
        Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").expect("valid ipv4 regex")
    });

    let step1 = user_re.replace_all(input, "Users${1}<redacted>");
    let step2 = pass_re.replace_all(&step1, "${1}******");
    let step3 = token_re.replace_all(&step2, "${1}[REDACTED_TOKEN]");
    let step4 = api_key_re.replace_all(&step3, "[REDACTED_KEY]");
    ipv4_re
        .replace_all(&step4, |caps: &regex::Captures| {
            let ip = &caps[0];
            if ip == "127.0.0.1" || ip == "0.0.0.0" {
                ip.to_string()
            } else {
                "[REDACTED_IP]".to_string()
            }
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::scrub_payload;

    #[test]
    fn scrubs_windows_and_unix_home_paths() {
        let raw = r"java.io.FileNotFoundException: C:\Users\dwinslow\AppData\Roaming\.minecraft\mods\foo.jar and /home/alice/server/world";
        let scrubbed = scrub_payload(raw);
        assert!(!scrubbed.contains("dwinslow"));
        assert!(!scrubbed.contains("alice"));
        assert!(scrubbed.contains(r"C:\Users\<redacted>\AppData"));
        assert!(scrubbed.contains("Users/<redacted>/server/world"));
    }

    #[test]
    fn scrubs_rcon_password_and_tokens() {
        let raw = "rcon.password=super_secret_123\nAuthorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.abc.def\nsk-proj-1234567890abcdef1234567890";
        let scrubbed = scrub_payload(raw);
        assert!(!scrubbed.contains("super_secret_123"));
        assert!(!scrubbed.contains("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9"));
        assert!(!scrubbed.contains("sk-proj-1234567890abcdef1234567890"));
        assert!(scrubbed.contains("rcon.password=******"));
        assert!(scrubbed.contains("Bearer [REDACTED_TOKEN]"));
        assert!(scrubbed.contains("[REDACTED_KEY]"));
    }

    #[test]
    fn scrubs_public_ipv4_addresses_while_keeping_loopback() {
        let raw = "Connecting to 203.0.113.42:25565 via relay 127.0.0.1:51234 (bind 0.0.0.0)";
        let scrubbed = scrub_payload(raw);
        assert!(!scrubbed.contains("203.0.113.42"));
        assert!(scrubbed.contains("[REDACTED_IP]:25565"));
        assert!(scrubbed.contains("127.0.0.1:51234"));
        assert!(scrubbed.contains("0.0.0.0"));
    }
}
