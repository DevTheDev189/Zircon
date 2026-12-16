//! Server settings endpoints (legacy single-server): reads/writes
//! `server.properties` plus wrapper settings from the BOM / config.
//!
//! Port of `com.mcmanager.server.web.controller.ConfigController`.

use axum::extract::{Request, State};
use axum::http::header::HOST;
use axum::Json;

use serde::Deserialize;
use zircon_core::model::{InstanceConfig, ModLoaderInfo, ModLoaderType}; // z0

use super::app::{ApiError, AppState, RealIp};
use crate::config::ServerProperties;
use crate::instance::ServerInstanceManager;
use crate::services::resolver::ModServiceResolver;
use crate::web::controllers::config_helpers::instance_to_map;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigUpdate {
    pub server_title: Option<String>,
    pub minecraft_version: Option<String>,
    pub mod_loader: Option<ModLoaderInfo>,
    pub java_args: Option<String>,
    pub curseforge_api_key: Option<String>,
    pub auto_start_server: Option<bool>,
    pub server_properties: Option<std::collections::BTreeMap<String, String>>,
}

/// GET /api/config — wrapper config + server.properties + server status.
pub async fn get_config(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let cfg = state.config.get_config();
    let server_properties = match state.config.load_server_properties() {
        Ok(props) => props.as_map(),
        Err(_) => std::collections::BTreeMap::new(),
    };
    let value = serde_json::json!({
        "serverTitle": cfg.server_title,
        "minecraftVersion": cfg.minecraft_version,
        "modLoader": cfg.mod_loader,
        "javaArgs": cfg.java_args,
        "publicPort": cfg.public_port,
        "mcPort": cfg.mc_port,
        "autoStartServer": cfg.auto_start_server,
        "curseforgeApiKey": mask_api_key(&cfg.curseforge_api_key),
        "curseforgeActive": !state.config.effective_curseforge_key().is_empty(),
        "serverProperties": server_properties,
    });
    Ok(Json(value))
}

/// Masks a secret for display: only the last 4 characters are revealed, so a
/// configured CurseForge API key never leaves the server in full. Empty keys return "".
fn mask_api_key(key: &str) -> String {
    let key = key.trim();
    if key.is_empty() {
        return String::new();
    }
    if key.len() <= 4 {
        return "****".to_string();
    }
    format!("****{}", &key[key.len() - 4..])
}

/// POST /api/config — accepts partial updates.
pub async fn update_config(
    State(state): State<AppState>,
    Json(body): Json<ConfigUpdate>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut bom_updated = false;
    {
        let mut cfg = state.config.get_config();
        if let Some(title) = &body.server_title {
            cfg.server_title = title.clone();
            bom_updated = true;
        }
        if let Some(mc) = &body.minecraft_version {
            cfg.minecraft_version = mc.clone();
            bom_updated = true;
        }
        if let Some(loader) = &body.mod_loader {
            let approved_loader = ModLoaderType::from_id(&loader.r#type).ok_or_else(|| {
                ApiError::BadRequest(format!( /* z0 */
                    "Invalid mod loader '{}'. Allowed loaders: {}", // z0
                    loader.r#type, // z0
                    ModLoaderType::ALLOWED_IDS.join(", ") /* z0 */
                )) /* z0 */
            })?; // z0
            let mut normalized_loader = loader.clone(); // z0
            normalized_loader.r#type = approved_loader.id().to_string();
            cfg.mod_loader = normalized_loader; // z0
            bom_updated = true;
        }
        if let Some(args) = &body.java_args {
            cfg.java_args = args.clone();
        }
        if let Some(key) = &body.curseforge_api_key {
            let key = key.trim();
            // `get_config` returns a masked key ("****abcd"); sending it back
            // on save must NOT overwrite the real stored key.
            if !key.starts_with("****") {
                cfg.curseforge_api_key = key.to_string();
            }
        }
        if let Some(auto) = body.auto_start_server {
            cfg.auto_start_server = auto;
        }
        state.config.with_config(|c| {
            *c = cfg;
        });
    }
    state.config.save_config()?;
    if bom_updated {
        let active_cfg = state.config.get_config();
        state.bom.with_bom(|b| {
            if let Some(title) = &body.server_title {
                b.server_title = Some(title.clone());
            }
            if let Some(mc) = &body.minecraft_version {
                b.minecraft_version = mc.clone();
            }
            if body.mod_loader.is_some()  { // z0
                b.mod_loader = Some(active_cfg.mod_loader.clone());
            }
        });
        state.bom.save()?;
    }
    if let Some(props) = &body.server_properties {
        if !props.is_empty() {
            let mut current = state.config.load_server_properties()?;
            for (key, value) in props {
                current.set(key, value);
            }
            state.config.save_server_properties(&current)?;
        }
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// POST /api/server/start — launch the Minecraft subprocess.
pub async fn start_server(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    state
        .process_manager
        .start()
        .await
        .map_err(|e| ApiError::Conflict(e.to_string()))?;
    Ok(Json(serde_json::json!({ "ok": true, "running": true })))
}

/// POST /api/server/stop — stop the Minecraft subprocess.
pub async fn stop_server(State(state): State<AppState>) -> Json<serde_json::Value> {
    state.process_manager.stop().await;
    Json(serde_json::json!({ "ok": true, "running": false }))
}

/// GET /status — public client-facing status (like `/bom`): online player
/// count, max players, version and running state for the active instance. No
/// admin token is required, so the launcher can render player counts in its
/// server list without authenticating.
pub async fn client_status(
    State(state): State<AppState>,
    request: Request,
) -> Json<serde_json::Value> {
    let host = request.headers().get(HOST).and_then(|v| v.to_str().ok());
    let instance = resolve_instance_for_host(&state, host);
    Json(instance_status(&state, instance.as_ref()))
}

/// GET /{port}/status — same as `/status` but for the instance owning the path
/// port (or id), for HTTPS reverse proxies whose `Host` header carries no port.
pub async fn client_status_by_port(
    State(state): State<AppState>,
    axum::extract::Path(port_or_id): axum::extract::Path<String>,
) -> Json<serde_json::Value> {
    Json(instance_status(
        &state,
        resolve_instance_for_ref(&state, &port_or_id).as_ref(),
    ))
}

/// Resolves an instance for an incoming HTTP request based on its `Host` header:
/// 1. Port in `Host` header (e.g. `localhost:25566` -> `find_by_external_port` or `find_by_internal_port`).
/// 2. Hostname match (e.g. `alpha.example.com` or `my-server` -> `find_by_hostname`).
/// 3. Public port match (e.g. `find_by_external_port(public_port)`).
/// 4. Fallback to active instance.
pub(crate) fn resolve_instance_for_host(
    state: &AppState,
    host: Option<&str>,
) -> Option<InstanceConfig> {
    let public_port = state.config.get_config().public_port;
    resolve_instance_for_host_from_managers(&state.instances, public_port, host)
}

pub(crate) fn resolve_instance_for_host_from_managers(
    instances: &ServerInstanceManager,
    public_port: i32,
    host: Option<&str>,
) -> Option<InstanceConfig> {
    let host_str = host?.trim();
    if host_str.is_empty() {
        return instances.get_active_instance();
    }

    if let Some(port) = ModServiceResolver::host_port(Some(host_str)) {
        if let Some(cfg) = instances.find_by_external_port(port) {
            return Some(cfg);
        }
        if let Some(cfg) = instances.find_by_internal_port(port as u16) {
            return Some(cfg);
        }
    }

    let bare_host = if host_str.starts_with('[') {
        if let Some(end) = host_str.find(']') {
            &host_str[1..end]
        } else {
            host_str
        }
    } else if let Some(idx) = host_str.rfind(':') {
        &host_str[..idx]
    } else {
        host_str
    };

    if let Some(cfg) = instances.find_by_hostname(bare_host) {
        return Some(cfg);
    }

    if let Some(cfg) = instances.find_by_external_port(public_port) {
        return Some(cfg);
    }

    instances.get_active_instance()
}

/// Resolves an instance for a path-based `:port`/instance-id reference.
pub(crate) fn render_slug_invite_html(
    state: &AppState,
    slug: &str,
    host: &str,
) -> Option<String> {
    let cfg = state.instances.find_by_slug(slug)?;
    let eff_slug = cfg.effective_slug();
    let name = html_escape(&cfg.name);
    let mc_ver = html_escape(&cfg.minecraft_version);
    let loader = html_escape(cfg.loader_type());
    let running = state.instances.is_running(&cfg.id);
    let status_label = if running {
        "Online"
    } else if cfg.wakeable() {
        "Sleeping (Wakes on Join)"
    } else {
        "Offline"
    };
    let clean_host = host.trim();
    let deep_link = format!("zircon://join/{clean_host}/{eff_slug}");
    let web_link = format!("{clean_host}/{eff_slug}");

    Some(format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Join {name} — Zircon</title>
  <style>
    body {{ margin:0; min-height:100vh; display:flex; align-items:center; justify-content:center; padding:1.25rem; background:#070b0f; color:#f8fafc; font-family:system-ui,-apple-system,sans-serif; }}
    .card {{ width:100%; max-width:440px; padding:2rem; border-radius:1.25rem; background:rgba(14,22,34,0.82); border:1px solid rgba(255,255,255,0.14); box-shadow:0 24px 64px rgba(0,0,0,0.75); }}
    .badge {{ display:inline-block; padding:0.25rem 0.65rem; border-radius:9999px; font-size:0.75rem; font-weight:700; background:rgba(71,210,201,0.16); color:#5adfd5; border:1px solid rgba(71,210,201,0.4); }}
    h1 {{ margin:0.75rem 0 0.25rem; font-size:1.5rem; font-weight:800; }}
    .meta {{ color:#94a3b8; font-size:0.875rem; margin-bottom:1.25rem; }}
    .addr {{ padding:0.65rem 0.85rem; border-radius:0.75rem; background:rgba(7,11,16,0.7); border:1px solid rgba(255,255,255,0.1); font-family:monospace; font-size:0.85rem; color:#5adfd5; margin-bottom:1.25rem; word-break:break-all; }}
    .btn {{ display:block; text-align:center; padding:0.8rem 1.25rem; border-radius:0.85rem; font-weight:800; text-decoration:none; background:#47d2c9; color:#022623; }}
  </style>
</head>
<body>
  <div class="card">
    <span class="badge">{status_label}</span>
    <h1>{name}</h1>
    <div class="meta">{loader} {mc_ver}</div>
    <div class="addr">{web_link}</div>
    <a class="btn" href="{deep_link}">Join in Zircon Launcher</a>
  </div>
</body>
</html>"#
    ))
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub(crate) fn resolve_instance_for_ref(
    state: &AppState,
    port_or_id: &str,
) -> Option<InstanceConfig> {
    resolve_instance_for_ref_with_host(state, port_or_id, None)
}

/// Resolves an instance for a path-based `:port`/instance-id reference with optional
/// `Host` header awareness. When `port_or_id` is the default Minecraft port 25565,
/// a specific hostname match from the `Host` header takes precedence so that virtual-hosted
/// subdomains (e.g. `mc.winslow.plus`) resolve to their dedicated instance instead of the
/// default port 25565 owner.
pub(crate) fn resolve_instance_for_ref_with_host(
    state: &AppState,
    port_or_id: &str,
    host: Option<&str>,
) -> Option<InstanceConfig> {
    let public_port = state.config.get_config().public_port;
    resolve_instance_for_ref_from_managers(&state.instances, public_port, port_or_id, host)
}

pub(crate) fn resolve_instance_for_ref_from_managers(
    instances: &ServerInstanceManager,
    public_port: i32,
    port_or_id: &str,
    host: Option<&str>,
) -> Option<InstanceConfig> {
    let clean = port_or_id.trim();

    // If the path port is default 25565, check if the Host header specifically matches
    // an instance's subdomain or hostname before defaulting to the 25565 external port.
    if clean == "25565" {
        if let Some(host_str) = host {
            let host_clean = host_str.trim();
            let bare_host = if host_clean.starts_with('[') {
                if let Some(end) = host_clean.find(']') {
                    &host_clean[1..end]
                } else {
                    host_clean
                }
            } else if let Some(idx) = host_clean.rfind(':') {
                &host_clean[..idx]
            } else {
                host_clean
            };
            if !bare_host.is_empty() {
                if let Some(cfg) = instances.find_by_hostname(bare_host) {
                    return Some(cfg);
                }
            }
        }
    }

    if let Some(cfg) = instances.find_by_slug(clean) {
        return Some(cfg);
    }
    if let Ok(port) = clean.parse::<i32>() {
        if let Some(cfg) = instances.find_by_external_port(port) {
            return Some(cfg);
        }
        if let Some(cfg) = instances.find_by_internal_port(port as u16) {
            return Some(cfg);
        }
    }
    if let Ok(cfg) = instances.get_instance(clean) {
        return Some(cfg);
    }
    if let Some(cfg) = instances.find_by_hostname(clean) {
        return Some(cfg);
    }
    if let Some(host_str) = host {
        if let Some(cfg) = resolve_instance_for_host_from_managers(instances, public_port, Some(host_str)) {
            return Some(cfg);
        }
    }
    instances.get_active_instance()
}

fn instance_status(state: &AppState, instance: Option<&InstanceConfig>) -> serde_json::Value {
    match instance {
        Some(instance) => {
            let id = instance.id.clone();
            let running = state.instances.is_running(&id);
            let is_waking = state.instances.is_waking(&id);
            let is_ready = state.instances.is_server_ready(&id);
            let waking = is_waking || (running && !is_ready);
            let players = state.instances.get_online_players(&id);
            let max = max_players_from_properties(
                &state
                    .instances
                    .get_instance_dir(&id)
                    .join("server")
                    .join("server.properties"),
            );
            let bom_service = state.resolver.instance_service(instance).bom;
            let bom = bom_service.get_bom();
            let branding = bom.branding.as_ref();
            let icon_url = branding.and_then(|b| {
                b.icon_url.as_deref().map(|url| {
                    if let Some(sha) = &b.icon_sha1 {
                        if !url.contains("?v=") {
                            format!("{url}?v={sha}")
                        } else {
                            url.to_string()
                        }
                    } else {
                        url.to_string()
                    }
                })
            });
            let banner_url = branding.and_then(|b| {
                b.banner_url.as_deref().map(|url| {
                    if let Some(sha) = &b.banner_sha1 {
                        if !url.contains("?v=") {
                            format!("{url}?v={sha}")
                        } else {
                            url.to_string()
                        }
                    } else {
                        url.to_string()
                    }
                })
            });
            let banner_is_animated = branding.map(|b| b.banner_is_animated).unwrap_or(false);

            serde_json::json!({
                "online": players.len(),
                "players": players,
                "max": max,
                "running": running,
                "wakeable": !running && !is_waking && state.instances.wakeable(&id),
                "waking": waking,
                "ready": is_ready,
                "instanceId": id,
                "version": instance.minecraft_version,
                "name": instance.name,
                "iconUrl": icon_url,
                "bannerUrl": banner_url,
                "bannerIsAnimated": banner_is_animated,
            })
        }
        None => {
            let running = state.process_manager.is_running();
            let players = if running {
                state.console.player_tracker().get_online_players()
            } else {
                Vec::new()
            };
            let is_ready = state.console.player_tracker().is_ready();
            let max = max_players_from_properties(&state.config.server_properties_file);
            serde_json::json!({
                "online": players.len(),
                "players": players,
                "max": max,
                "running": running,
                "wakeable": false,
                "waking": running && !is_ready,
                "ready": is_ready,
                "version": state.config.get_config().minecraft_version,
                "name": state.config.get_config().server_title,
            })
        }
    }
}

/// Reads `max-players` from a `server.properties` file (0 when unavailable).
fn max_players_from_properties(file: &std::path::Path) -> u32 {
    match ServerProperties::load(file) {
        Ok(props) => props
            .as_map()
            .get("max-players")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        Err(_) => 0,
    }
}

/// GET /api/status — process status, online players, port wiring.
pub async fn get_status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let cfg = state.config.get_config();
    let instance = state.instances.get_active_instance();
    let value = match &instance {
        Some(instance) => {
            let running = state.instances.is_running(&instance.id);
            let ready = state.instances.is_server_ready(&instance.id);
            let players = state.instances.get_online_players(&instance.id);
            let stopping_reason = state.instances.stopping_reason(&instance.id);
            let stopping = stopping_reason.is_some();
            instance_to_map(
                instance,
                running,
                ready,
                players.len(),
                players,
                state.instances.get_idle_remaining_seconds(&instance.id),
                stopping,
                stopping_reason,
            )
        }
        None => serde_json::json!({
            "running": state.process_manager.is_running(),
            "exitCode": state.process_manager.exit_code(),
            "onlinePlayers": state.console.player_tracker().get_online_players(),
            "publicPort": cfg.public_port,
            "mcPort": cfg.mc_port,
            "webPort": cfg.web_port,
        }),
    };
    Json(value)
}

// ---------------------------------------------------------------------------
// Wakeup (idle-shutdown companion)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WakeupRequest {
    /// The host the client will connect to; matched against instance id/name
    /// exactly like the TCP multiplexer's hostname routing.
    pub hostname: Option<String>,
    /// The player-facing port the client will connect to.
    pub port: Option<u16>,
}

/// POST /api/wakeup — public (no admin token, like `/api/join-intent`), so the
/// launcher can bring a sleeping instance back up before connecting. Resolves
/// the target the same way the multiplexer routes a Minecraft connection
/// (hostname → player-facing port → active instance) and starts it in the
/// background; the launcher then polls the status ping until it is online.
/// Refuses instances that were stopped manually (not by the idle service).
///
/// Rate-limited per real client IP (same limiter as join intents) and
/// deduplicated per instance so a single attacker cannot thrash sleeping
/// instances into resource exhaustion, and concurrent duplicate wakeups for
/// the same instance collapse into one start attempt.
pub async fn wakeup_server(
    State(state): State<AppState>,
    ip: RealIp,
    Json(body): Json<WakeupRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    wakeup_server_with_target(state, ip, None, body).await
}

pub async fn wakeup_server_by_port(
    State(state): State<AppState>,
    axum::extract::Path(port_or_id): axum::extract::Path<String>,
    ip: RealIp,
    Json(body): Json<WakeupRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let target = resolve_instance_for_ref(&state, &port_or_id);
    if target.is_none() {
        return Err(ApiError::NotFound(format!(
            "No server instance found for '{port_or_id}'."
        )));
    }
    wakeup_server_with_target(state, ip, target, body).await
}

async fn wakeup_server_with_target(
    state: AppState,
    ip: RealIp,
    target_override: Option<InstanceConfig>,
    body: WakeupRequest,
) -> Result<Json<serde_json::Value>, ApiError> {
    // Rate limit wakeup requests identically to join intents.
    if let Err(retry_after) = state.join_intent_limiter.check(&ip.0.to_string()) {
        return Err(ApiError::TooManyRequests(format!(
            "Too many wakeup attempts. Retry in {retry_after}s."
        )));
    }

    let public_port = state.config.get_config().public_port;
    let Some(cfg) = target_override.or_else(|| {
        resolve_wake_target(
            &state.instances,
            public_port,
            body.hostname.as_deref(),
            body.port,
        )
    }) else {
        return Err(ApiError::NotFound(
            "No server instance available to wake — start it from the admin panel.".to_string(),
        ));
    };

    if state.instances.is_running(&cfg.id) {
        // Already up (or currently booting) — treat the wakeup as a keep-alive:
        // restart the idle window so the server does not shut down under a player who is about to connect.
        state.instances.defer_idle_shutdown(&cfg.id);
        let is_ready = state.instances.is_server_ready(&cfg.id);
        return Ok(Json(
            serde_json::json!({
                "ok": true,
                "alreadyRunning": true,
                "waking": !is_ready,
                "ready": is_ready,
                "instanceId": cfg.id,
                "message": if is_ready { "Server is already running" } else { "Server is currently starting up" }
            }),
        ));
    }

    if state.instances.is_waking(&cfg.id) {
        // A concurrent wakeup is already starting this instance: acknowledge the request
        // so the second client knows the server is booting up and can wait for it.
        return Ok(Json(
            serde_json::json!({
                "ok": true,
                "waking": true,
                "ready": false,
                "instanceId": cfg.id,
                "message": "Server is currently starting up"
            }),
        ));
    }

    if !state.instances.wakeable(&cfg.id) {
        return Err(ApiError::Conflict(format!(
            "Server '{}' is stopped and not in idle/sleep mode — start it from the admin panel.",
            cfg.name
        )));
    }

    // Atomically start if not already waking: a duplicate concurrent wakeup
    // for the same instance is collapsed into the existing start attempt.
    if state.instances.mark_waking(&cfg.id) {
        let instances = state.instances.clone();
        let id = cfg.id.clone();
        let log_id = id.clone();
        tokio::spawn(async move {
            let result = instances.start_instance(&id).await;
            instances.unmark_waking(&id);
            if let Err(e) = result {
                tracing::error!("Wakeup start failed for instance {id}: {e}");
            }
        });
        tracing::info!(
            "Wakeup request: starting instance '{}' ({log_id})",
            cfg.name
        );
    }

    Ok(Json(
        serde_json::json!({
            "ok": true,
            "waking": true,
            "ready": false,
            "instanceId": cfg.id,
            "message": "Server wakeup initiated"
        }),
    ))
}

/// Resolves which instance a wakeup targets, mirroring the TCP multiplexer's
/// routing: handshake hostname, then the player-facing port, then the instance
/// owning the main public port, then the active instance. Shared with the
/// join-intent endpoint so both signals resolve the same instance.
pub(crate) fn resolve_wake_target(
    instances: &ServerInstanceManager,
    public_port: i32,
    hostname: Option<&str>,
    port: Option<u16>,
) -> Option<InstanceConfig> {
    if let Some(host) = hostname.map(str::trim).filter(|h| !h.is_empty()) {
        if let Some(cfg) = instances.find_by_hostname(host) {
            return Some(cfg);
        }
    }
    if let Some(port) = port {
        if let Some(cfg) = instances.find_by_external_port(i32::from(port)) {
            return Some(cfg);
        }
    }
    if let Some(cfg) = instances.find_by_external_port(public_port) {
        return Some(cfg);
    }
    instances.get_active_instance()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn temp_dir() -> std::path::PathBuf {
        crate::test_util::temp_dir("wakeup")
    }

    #[test]
    fn wake_target_resolves_hostname_then_port_then_active() {
        let dir = temp_dir();
        let console = Arc::new(crate::process::console::ConsoleStreamHandler::new());
        let manager = ServerInstanceManager::new(&dir, console).unwrap();

        // First-created instance becomes active; its external port is the main
        // public port the multiplexer owns.
        let primary = manager
            .create_instance("Primary", "1.20.4", "vanilla", "")
            .unwrap();
        let secondary = manager
            .create_instance("Secondary", "1.20.4", "vanilla", "")
            .unwrap();

        // Hostname matches instance name (case-insensitive, normalized).
        let hit = resolve_wake_target(&manager, primary.external_mc_port, Some("SECONDARY"), None);
        assert_eq!(Some(secondary.id.clone()), hit.map(|c| c.id));

        // Dedicated player-facing port wins over hostname-less requests.
        let hit = resolve_wake_target(
            &manager,
            primary.external_mc_port,
            None,
            Some(secondary.external_mc_port as u16),
        );
        assert_eq!(Some(secondary.id.clone()), hit.map(|c| c.id));

        // Unknown host + unknown port falls back to the instance owning the
        // public port.
        let hit = resolve_wake_target(&manager, primary.external_mc_port, Some("nope"), Some(1));
        assert_eq!(Some(primary.id.clone()), hit.map(|c| c.id));

        // Empty hostname is treated as absent.
        let hit = resolve_wake_target(&manager, primary.external_mc_port, Some("  "), None);
        assert_eq!(Some(primary.id), hit.map(|c| c.id));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_instance_for_ref_with_host_prioritizes_host_for_port_25565() {
        let dir = temp_dir();
        let console = Arc::new(crate::process::console::ConsoleStreamHandler::new());
        let manager = ServerInstanceManager::new(&dir, console).unwrap();

        let primary = manager
            .create_instance("Primary", "1.20.4", "vanilla", "")
            .unwrap();
        let secondary = manager
            .create_instance("Secondary", "1.20.4", "vanilla", "")
            .unwrap();

        // When ref is "25565" but Host is "secondary", host match takes precedence over port 25565!
        let resolved = resolve_instance_for_ref_from_managers(
            &manager,
            primary.external_mc_port,
            "25565",
            Some("secondary"),
        );
        assert_eq!(Some(secondary.id.clone()), resolved.map(|c| c.id));

        // When ref is "25565" with no host, port 25565 resolves to Primary!
        let resolved_default = resolve_instance_for_ref_from_managers(
            &manager,
            primary.external_mc_port,
            "25565",
            None,
        );
        assert_eq!(Some(primary.id.clone()), resolved_default.map(|c| c.id));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
