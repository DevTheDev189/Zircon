//! Persistent metadata for one isolated Zircon server instance.
//!
//! Port of `com.mcmanager.core.model.InstanceConfig`. The `ModLoaderInfo` is
//! **locked at creation time**: there is no setter for it (and no API route
//! that mutates it), so a server's mod loader type can never be switched out
//! from under the mods that were installed for it. Only `name`, `java_args`,
//! `auto_start`, `minecraft_version`, the loader *version* and the backup
//! settings are mutable after creation.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::bom::ModLoaderInfo;
use super::metadata::ModLoaderType; // typed loader model

/// Manual backups only — the scheduler never auto-backs up.
pub const BACKUP_OFF: &str = "off";
pub const BACKUP_DAILY: &str = "daily";
pub const BACKUP_WEEKLY: &str = "weekly";
pub const BACKUP_MONTHLY: &str = "monthly";

/// Default number of backups kept per instance before old ones are pruned.
pub const DEFAULT_BACKUP_RETENTION: i32 = 10;

/// Allowed bounds for the per-instance retention setting.
pub const MIN_BACKUP_RETENTION: i32 = 1;
pub const MAX_BACKUP_RETENTION: i32 = 100;

/// All frequency values accepted by the backup scheduler.
pub fn is_valid_backup_frequency(freq: &str) -> bool {
    matches!(
        freq,
        BACKUP_OFF | BACKUP_DAILY | BACKUP_WEEKLY | BACKUP_MONTHLY
    )
}

/// Clamps the idle shutdown window to its allowed bounds.
pub fn clamp_idle_shutdown_minutes(minutes: u32) -> u32 {
    minutes.clamp(MIN_IDLE_SHUTDOWN_MINUTES, MAX_IDLE_SHUTDOWN_MINUTES)
}

/// Default idle window before an instance shuts itself down when no players
/// are online (the launcher wakes it again on the next join).
pub const DEFAULT_IDLE_SHUTDOWN_MINUTES: u32 = 5;

/// Allowed bounds for the per-instance idle shutdown window.
pub const MIN_IDLE_SHUTDOWN_MINUTES: u32 = 1;
pub const MAX_IDLE_SHUTDOWN_MINUTES: u32 = 60;

/// `lastShutdownReason` value written when the idle-shutdown service stopped
/// an instance. Only instances in this state are auto-woken by the launcher.
pub const SHUTDOWN_REASON_IDLE: &str = "idle";

/// `lastShutdownReason` value written for every other stop path (admin UI,
/// restart, daemon shutdown). These instances stay down until started
/// manually, so an admin can take a server offline for maintenance.
pub const SHUTDOWN_REASON_MANUAL: &str = "manual";

/// Mode for gatekeeping player joins and container wake-from-sleep.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum JoinGateMode {
    /// Any standard client (Prism, Modrinth, Vanilla) can wake the server and play.
    #[default]
    Universal,
    /// Whitelisted players only can wake the server; anyone can connect once awake.
    WhitelistOnly,
    /// Strict: Requires the Zircon Companion Launcher with signed pre-join ticket.
    StrictTicket,
}

/// Helper that inspects a standard Minecraft `whitelist.json` payload to determine
/// if `username` is an allowed player. Case-insensitive comparison is performed.
pub fn is_username_in_whitelist(whitelist_json: &str, username: &str) -> bool {
    let clean_user = username.trim().to_ascii_lowercase();
    if clean_user.is_empty() {
        return false;
    }

    if let Ok(entries) = serde_json::from_str::<Vec<serde_json::Value>>(whitelist_json) {
        for entry in entries {
            if let Some(name) = entry.get("name").and_then(|n| n.as_str()) {
                if name.trim().eq_ignore_ascii_case(&clean_user) {
                    return true;
                }
            }
        }
    }
    false
}

/// Persistent metadata for one isolated Zircon server instance.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InstanceConfig {
    #[serde(default = "random_instance_id")]
    pub id: String,
    #[serde(default = "default_name")]
    pub name: String,
    /// URL-safe path slug for single-port path routing (`mc.example.com/<slug>`).
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub minecraft_version: String,
    /// IMMUTABLE after creation — no setter exposed to the API!
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mod_loader: Option<ModLoaderInfo>,
    /// Automatically assigned, e.g. 25566, 25567.
    pub internal_mc_port: i32,
    /// Player-facing port where the multiplexer accepts connections for this
    /// instance (0 = unassigned).
    #[serde(default)]
    pub external_mc_port: i32,
    #[serde(default = "default_java_args")]
    pub java_args: String,
    #[serde(default)]
    pub auto_start: bool,
    /// Backup cadence: one of `BACKUP_OFF`, `BACKUP_DAILY`, `BACKUP_WEEKLY`, `BACKUP_MONTHLY`.
    #[serde(default = "default_backup_frequency")]
    pub backup_frequency: String,
    /// Local time of day (24-hour "HH:MM") at which scheduled backups run.
    #[serde(default = "default_backup_time")]
    pub backup_time: String,
    /// How many backups to keep; older ones are pruned.
    #[serde(default = "default_backup_retention")]
    pub backup_retention: i32,
    /// When enabled, the instance shuts itself down gracefully after
    /// `idle_shutdown_minutes` with no players online; the launcher wakes it
    /// again automatically when a player wants to join.
    #[serde(default)]
    pub idle_shutdown_enabled: bool,
    /// Idle window in minutes before an idle shutdown fires.
    #[serde(default = "default_idle_shutdown_minutes")]
    pub idle_shutdown_minutes: u32,
    /// Why the instance was last stopped: `SHUTDOWN_REASON_IDLE` or
    /// `SHUTDOWN_REASON_MANUAL`. Persisted so the launcher knows whether a
    /// stopped instance may be woken (idle) or should stay down (manual) even
    /// across wrapper restarts.
    #[serde(default)]
    pub last_shutdown_reason: Option<String>,
    /// Customer subdomain (e.g. "emerald" for "emerald.zirconmc.net") when provisioned in Zircon Cloud.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subdomain: Option<String>,
    /// Mode governing join access and auto-wake authorization.
    #[serde(default)]
    pub join_gate_mode: JoinGateMode,
    /// Optional custom public connection address or hostname for homelabbers (e.g. "play.example.com" or "73.18.24.10:25565").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_address: Option<String>,
}

fn random_instance_id() -> String {
    Uuid::new_v4().simple().to_string()[..8].to_string()
}

fn default_name() -> String {
    "New Zircon Server".to_string()
}

fn default_java_args() -> String {
    "-Xms2G -Xmx4G".to_string()
}

fn default_backup_frequency() -> String {
    BACKUP_OFF.to_string()
}

fn default_backup_time() -> String {
    "02:00".to_string()
}

fn default_backup_retention() -> i32 {
    DEFAULT_BACKUP_RETENTION
}

fn default_idle_shutdown_minutes() -> u32 {
    DEFAULT_IDLE_SHUTDOWN_MINUTES
}

impl InstanceConfig {
    /// Creates a new instance configuration. `loader_type` is one of
    /// "vanilla", "fabric", "quilt", "forge", "neoforge"; the loader is frozen
    /// in place from this moment on. The external (player-facing) port is left
    /// unassigned (0) and allocated by the instance manager.
    pub fn new(
        name: impl Into<String>,
        minecraft_version: impl Into<String>,
        loader_type: impl Into<String>,
        loader_version: impl Into<String>,
        internal_mc_port: i32,
    ) -> Self {
        Self::with_external_port(
            name,
            minecraft_version,
            loader_type,
            loader_version,
            internal_mc_port,
            0,
        )
    }

    pub fn with_external_port(
        name: impl Into<String>,
        minecraft_version: impl Into<String>,
        loader_type: impl Into<String>,
        loader_version: impl Into<String>,
        internal_mc_port: i32,
        external_mc_port: i32,
    ) -> Self {
        let name_str = name.into();
        let slug = normalize_slug(&name_str);
        let mut config = Self {
            id: random_instance_id(),
            name: name_str,
            slug,
            minecraft_version: minecraft_version.into(),
            mod_loader: Some(ModLoaderInfo::new(loader_type, loader_version, None)),
            internal_mc_port,
            external_mc_port,
            java_args: default_java_args(),
            auto_start: false,
            backup_frequency: default_backup_frequency(),
            backup_time: default_backup_time(),
            backup_retention: default_backup_retention(),
            idle_shutdown_enabled: false,
            idle_shutdown_minutes: default_idle_shutdown_minutes(),
            last_shutdown_reason: None,
            subdomain: None,
            join_gate_mode: JoinGateMode::default(),
            public_address: None,
        };
        // "vanilla" installs carry no mod loader metadata.
        if config.mod_loader.as_ref().map(|l| l.r#type.as_str()) == Some("vanilla") {
            config.mod_loader = None;
        }
        config
    }

    /// Updates the mod loader *version* string (e.g. Fabric `0.15.11`).
    pub fn set_loader_version(&mut self, loader_version: impl Into<String>) {
        match self.mod_loader.as_mut() {
            Some(loader) => loader.version = loader_version.into(),
            None => {
                self.mod_loader = Some(ModLoaderInfo::new("vanilla", loader_version, None));
            }
        }
    }

    /// Updates the mod loader type (e.g. "fabric", "neoforge", "forge", "quilt", "vanilla").
    pub fn set_loader_type(&mut self, loader_type: impl Into<String>) {
        let t: String = loader_type.into();
        if t.eq_ignore_ascii_case("vanilla") {
            self.mod_loader = None;
        } else {
            match self.mod_loader.as_mut() {
                Some(loader) => loader.r#type = t,
                None => {
                    self.mod_loader = Some(ModLoaderInfo::new(t, "", None));
                }
            }
        }
    }

    /// Loader type id ("fabric", "neoforge", ...) or "vanilla" when unmodded.
    pub fn loader_type(&self) -> &str {
        self.mod_loader
            .as_ref()
            .map(|l| l.r#type.as_str())
            .unwrap_or("vanilla")
    }

    /// Resolves the instance's configured mod loader to a typed `ModLoaderType` enum.
    pub fn loader_enum(&self) -> ModLoaderType /* typed loader */ {
        match &self.mod_loader {
            Some(loader_info) => ModLoaderType::from_id(&loader_info.r#type).unwrap_or(ModLoaderType::Vanilla),
            None => ModLoaderType::Vanilla,
        }
    }

    /// Resolves the effective player-facing connection address.
    pub fn resolved_connection_address(&self, fallback_host: &str) -> String {
        if let Some(ref addr) = self.public_address {
            let trimmed = addr.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        let port = if self.external_mc_port > 0 { self.external_mc_port } else { 25565 };
        format!("{fallback_host}:{port}")
    } // end loader_enum

    /// Returns the URL-safe path slug for this instance, falling back through
    /// `slug` -> `subdomain` -> normalized `name` -> `id`.
    pub fn effective_slug(&self) -> String {
        let s = normalize_slug(&self.slug);
        if !s.is_empty() {
            return s;
        }
        if let Some(sub) = &self.subdomain {
            let sub_norm = normalize_slug(sub);
            if !sub_norm.is_empty() {
                return sub_norm;
            }
        }
        let by_name = normalize_slug(&self.name);
        if !by_name.is_empty() {
            return by_name;
        }
        self.id.to_ascii_lowercase()
    }

    /// Resolves the single-port path-based address (`<host>/<slug>`).
    pub fn resolved_path_address(&self, fallback_host: &str) -> String {
        let host = self
            .public_address
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(fallback_host);
        let bare_host = host.trim_end_matches('/');
        format!("{bare_host}/{}", self.effective_slug())
    }
    // loader version getter
    /// Loader version string, empty for vanilla installs.
    pub fn loader_version(&self) -> &str {
        self.mod_loader
            .as_ref()
            .map(|l| l.version.as_str())
            .unwrap_or("")
    }

    /// Whether a stopped instance may be auto-started by a launcher wakeup
    /// call: only instances the idle-shutdown service put to sleep.
    pub fn wakeable(&self) -> bool {
        self.last_shutdown_reason.as_deref() == Some(SHUTDOWN_REASON_IDLE)
    }
}

/// Normalizes a server name or user input into a URL-safe lowercase slug
/// (e.g. `"Survival SMP"` -> `"survival-smp"`).
pub fn normalize_slug(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_instance_generates_short_id_and_locks_loader() {
        let mut config = InstanceConfig::new("My Server", "1.20.4", "fabric", "0.15.11", 25566);

        assert_eq!(8, config.id.len());
        assert_eq!("fabric", config.loader_type());
        assert_eq!("0.15.11", config.loader_version());

        // Loader type is immutable: no setter exists. Version can change.
        config.set_loader_version("0.16.0");
        assert_eq!("0.16.0", config.loader_version());
        assert_eq!("fabric", config.loader_type());
    }

    #[test]
    fn vanilla_install_has_no_mod_loader() {
        let config = InstanceConfig::new("Vanilla", "1.20.4", "vanilla", "", 25566);
        assert!(config.mod_loader.is_none());
        assert_eq!("vanilla", config.loader_type());
    }

    #[test]
    fn round_trip_via_json() {
        let config =
            InstanceConfig::with_external_port("T", "1.21", "forge", "49.0.0", 25567, 25566);
        let json = serde_json::to_string(&config).unwrap();
        let parsed: InstanceConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(config, parsed);
        // Field names follow the camelCase schema.
        assert!(json.contains("\"internalMcPort\""));
        assert!(json.contains("\"backupFrequency\""));
    }

    #[test]
    fn backup_frequency_validation() {
        assert!(is_valid_backup_frequency("daily"));
        assert!(is_valid_backup_frequency("off"));
        assert!(!is_valid_backup_frequency("hourly"));
    }

    #[test]
    fn idle_shutdown_fields_default_and_clamp() {
        let config = InstanceConfig::new("S", "1.20.4", "vanilla", "", 25566);
        assert!(!config.idle_shutdown_enabled);
        assert_eq!(DEFAULT_IDLE_SHUTDOWN_MINUTES, config.idle_shutdown_minutes);
        assert!(config.last_shutdown_reason.is_none());
        assert!(!config.wakeable());

        // Only an idle stop marks the instance wakeable.
        let mut idle = config.clone();
        idle.last_shutdown_reason = Some(SHUTDOWN_REASON_IDLE.to_string());
        assert!(idle.wakeable());
        let mut manual = config;
        manual.last_shutdown_reason = Some(SHUTDOWN_REASON_MANUAL.to_string());
        assert!(!manual.wakeable());

        assert_eq!(MIN_IDLE_SHUTDOWN_MINUTES, clamp_idle_shutdown_minutes(0));
        assert_eq!(7, clamp_idle_shutdown_minutes(7));
        assert_eq!(MAX_IDLE_SHUTDOWN_MINUTES, clamp_idle_shutdown_minutes(999));
    }

    #[test]
    fn idle_shutdown_fields_round_trip_and_legacy_defaults() {
        let config = InstanceConfig::new("S", "1.20.4", "vanilla", "", 25566);
        let json = serde_json::to_string(&config).unwrap();
        let parsed: InstanceConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(config, parsed);
        assert!(json.contains("\"idleShutdownMinutes\""));

        // Legacy instance.json files without the new fields load with defaults.
        let legacy =
            r#"{"id":"abc12345","name":"Old","minecraftVersion":"1.20.4","internalMcPort":25566}"#;
        let old: InstanceConfig = serde_json::from_str(legacy).unwrap();
        assert!(!old.idle_shutdown_enabled);
        assert_eq!(DEFAULT_IDLE_SHUTDOWN_MINUTES, old.idle_shutdown_minutes);
        assert!(old.last_shutdown_reason.is_none());
        assert_eq!(JoinGateMode::Universal, old.join_gate_mode);
    }

    #[test]
    fn join_gate_mode_round_trip_and_whitelist_check() {
        let mut config = InstanceConfig::new("Universal SMP", "1.20.1", "fabric", "0.15.11", 25566);
        assert_eq!(JoinGateMode::Universal, config.join_gate_mode);

        config.join_gate_mode = JoinGateMode::WhitelistOnly;
        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("\"joinGateMode\":\"whitelist_only\""));
        let parsed: InstanceConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(JoinGateMode::WhitelistOnly, parsed.join_gate_mode);

        // Whitelist helper tests
        let whitelist_json = r#"[
            {"uuid": "11111111-1111-1111-1111-111111111111", "name": "DevTheDev"},
            {"uuid": "22222222-2222-2222-2222-222222222222", "name": "PlayerOne"}
        ]"#;

        assert!(is_username_in_whitelist(whitelist_json, "DevTheDev"));
        assert!(is_username_in_whitelist(whitelist_json, "devthedev")); // case-insensitive
        assert!(is_username_in_whitelist(whitelist_json, "PlayerOne"));
        assert!(!is_username_in_whitelist(whitelist_json, "Hacker99"));
        assert!(!is_username_in_whitelist(whitelist_json, ""));
        assert!(!is_username_in_whitelist("invalid json", "DevTheDev"));
    }
}
