//! Privacy-first anonymous telemetry and sanitized crash reporting client.

pub mod scrubber;

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use serde::Serialize;
use tracing::{debug, warn};
use uuid::Uuid;

use crate::paths::mcmanager_dir;
use crate::settings::load_settings;

const DEFAULT_TELEMETRY_BASE_URL: &str = "https://telemetry.zirconmc.net";
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

fn client() -> &'static reqwest::Client {
    HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent(concat!("ZirconLauncher/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("telemetry reqwest client")
    })
}

fn base_url() -> String {
    std::env::var("ZIRCON_TELEMETRY_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_TELEMETRY_BASE_URL.to_string())
        .trim_end_matches('/')
        .to_string()
}

fn install_id_file() -> PathBuf {
    mcmanager_dir().join("telemetry_id")
}

/// Returns the persistent anonymous install UUID, generating one on first run.
pub fn get_or_create_install_id() -> String {
    let path = install_id_file();
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    let id = Uuid::new_v4().to_string();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&path, &id);
    id
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HeartbeatPayload<'a> {
    install_id: &'a str,
    version: &'a str,
    os: &'a str,
    arch: &'a str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CrashPayload {
    install_id: String,
    mc_version: String,
    loader: String,
    error_signature: String,
    full_report: String,
}

/// Returns true only when telemetry is enabled AND the user has acknowledged
/// the first-run notice (zero network calls before consent).
pub fn is_telemetry_active() -> bool {
    let s = load_settings();
    s.telemetry_enabled && s.telemetry_notice_dismissed
}

/// Returns a sample JSON string of the exact heartbeat payload sent.
pub fn sample_heartbeat_json() -> String {
    let install_id = get_or_create_install_id();
    let payload = HeartbeatPayload {
        install_id: &install_id,
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    };
    serde_json::to_string_pretty(&payload).unwrap_or_default()
}

/// Sends a single anonymous heartbeat ping if telemetry is active.
pub async fn send_heartbeat_if_enabled() {
    if !is_telemetry_active() {
        debug!("Telemetry inactive or awaiting consent; skipping heartbeat.");
        return;
    }

    let install_id = get_or_create_install_id();
    let payload = HeartbeatPayload {
        install_id: &install_id,
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    };

    let url = format!("{}/v1/telemetry/heartbeat", base_url());
    match client().post(&url).json(&payload).send().await {
        Ok(resp) if resp.status().is_success() => {
            debug!("Telemetry heartbeat recorded.");
        }
        Ok(resp) => {
            warn!("Telemetry heartbeat returned HTTP {}", resp.status());
        }
        Err(err) => {
            debug!("Telemetry heartbeat failed (non-fatal): {err}");
        }
    }
}

/// Spawns the background 24-hour heartbeat loop inside the Tauri runtime.
pub fn spawn_heartbeat_loop() {
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(HEARTBEAT_INTERVAL);
        loop {
            ticker.tick().await;
            send_heartbeat_if_enabled().await;
        }
    });
}

/// Scrubs and submits an anonymous crash report if telemetry is active.
pub async fn report_crash_if_enabled(
    mc_version: &str,
    loader: &str,
    error_signature: &str,
    full_report: &str,
) {
    if !is_telemetry_active() {
        debug!("Telemetry inactive or awaiting consent; dropping crash report.");
        return;
    }

    let install_id = get_or_create_install_id();
    let payload = CrashPayload {
        install_id,
        mc_version: mc_version.to_string(),
        loader: loader.to_string(),
        error_signature: scrubber::scrub_payload(error_signature),
        full_report: scrubber::scrub_payload(full_report),
    };

    let url = format!("{}/v1/telemetry/crash", base_url());
    match client().post(&url).json(&payload).send().await {
        Ok(resp) if resp.status().is_success() => {
            debug!("Sanitized crash report submitted.");
        }
        Ok(resp) => {
            warn!("Crash telemetry returned HTTP {}", resp.status());
        }
        Err(err) => {
            debug!("Crash telemetry submission failed (non-fatal): {err}");
        }
    }
}

/// Requests deletion of all telemetry & crash records for this `install_id`
/// on Cloudflare, then removes the local `telemetry_id` file.
pub async fn delete_telemetry_data() -> Result<(), String> {
    let path = install_id_file();
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let install_id = existing.trim();
        if !install_id.is_empty() {
            let url = format!("{}/v1/telemetry/install/{}", base_url(), install_id);
            let resp = client()
                .delete(&url)
                .send()
                .await
                .map_err(|e| format!("Failed to reach telemetry server: {e}"))?;
            if !resp.status().is_success() && resp.status() != reqwest::StatusCode::NOT_FOUND {
                return Err(format!("Server returned HTTP {}", resp.status()));
            }
        }
    }
    if path.is_file() {
        let _ = std::fs::remove_file(&path);
    }
    Ok(())
}
