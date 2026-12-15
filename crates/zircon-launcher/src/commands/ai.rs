use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::ai::chat::{
    run_zirky_chat, LocalToolExecutor, ZirkyChatContext, ZirkyChatMessage, ZirkyChatResponse,
    ZirkyUiAction,
};
use crate::ai::oauth::{
    connect_openai_oauth, connect_openrouter_oauth, refresh_openai_oauth_token,
};
use crate::ai::{
    architect_modpack, diagnose_crash, list_models, ZirkyAiConfig, ZirkyCrashDiagnosis,
    ZirkyModelInfo, ZirkyModpackPlan,
};
use crate::settings::{save_settings as persist_settings, LauncherSettings};

use super::LauncherState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyConfigView {
    pub enabled: bool,
    pub provider: String,
    pub model: String,
    pub base_url: String,
    pub has_api_key: bool,
    pub api_key_masked: String,
    pub has_openai_oauth: bool,
    pub openai_oauth_expires_at: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveZirkyConfigInput {
    pub enabled: Option<bool>,
    pub provider: String,
    pub model: Option<String>,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    #[serde(default)]
    pub clear_api_key: bool,
}

fn mask_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.len() <= 8 {
        return "••••••••".to_string();
    }
    format!("{}••••{}", &trimmed[..4], &trimmed[trimmed.len() - 4..])
}

fn view_from_settings(settings: &LauncherSettings) -> ZirkyConfigView {
    let key = settings.ai_api_key.as_deref().unwrap_or("");
    let oauth = settings
        .ai_openai_oauth_access_token
        .as_deref()
        .unwrap_or("");
    ZirkyConfigView {
        enabled: settings.ai_enabled.unwrap_or(false),
        provider: settings
            .ai_provider
            .clone()
            .unwrap_or_else(|| "openai".to_string()),
        model: settings.ai_model.clone().unwrap_or_default(),
        base_url: settings.ai_base_url.clone().unwrap_or_default(),
        has_api_key: !key.trim().is_empty(),
        api_key_masked: if key.trim().is_empty() {
            String::new()
        } else {
            mask_key(key)
        },
        has_openai_oauth: !oauth.trim().is_empty(),
        openai_oauth_expires_at: settings.ai_openai_oauth_expires_at,
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[tauri::command]
pub fn zirky_get_config(state: State<'_, LauncherState>) -> Result<ZirkyConfigView, String> {
    let settings = state.settings.lock().unwrap();
    Ok(view_from_settings(&settings))
}

#[tauri::command]
pub fn zirky_save_config(
    state: State<'_, LauncherState>,
    input: SaveZirkyConfigInput,
) -> Result<ZirkyConfigView, String> {
    let mut settings = state.settings.lock().unwrap();
    if let Some(en) = input.enabled {
        settings.ai_enabled = Some(en);
    }
    settings.ai_provider = Some(input.provider.trim().to_ascii_lowercase());
    settings.ai_model = input
        .model
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    settings.ai_base_url = input
        .base_url
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if input.clear_api_key {
        settings.ai_api_key = None;
    } else if let Some(new_key) = input.api_key {
        let trimmed = new_key.trim();
        if !trimmed.is_empty() {
            settings.ai_api_key = Some(trimmed.to_string());
        }
    }

    persist_settings(&settings);
    Ok(view_from_settings(&settings))
}

#[tauri::command]
pub async fn zirky_connect_openrouter(
    state: State<'_, LauncherState>,
) -> Result<ZirkyConfigView, String> {
    let key = connect_openrouter_oauth().await?;
    let mut settings = state.settings.lock().unwrap();
    settings.ai_provider = Some("openrouter".to_string());
    settings.ai_api_key = Some(key);
    persist_settings(&settings);
    Ok(view_from_settings(&settings))
}

#[tauri::command]
pub async fn zirky_connect_openai_sso(
    state: State<'_, LauncherState>,
) -> Result<ZirkyConfigView, String> {
    let (existing_client_id, host_id) = {
        let mut settings = state.settings.lock().unwrap();
        let host = settings
            .ai_openai_host_id
            .get_or_insert_with(|| uuid::Uuid::new_v4().to_string())
            .clone();
        persist_settings(&settings);
        (settings.ai_openai_client_id.clone(), host)
    };

    let session = connect_openai_oauth(existing_client_id.as_deref(), &host_id).await?;

    let mut settings = state.settings.lock().unwrap();
    settings.ai_provider = Some("openai".to_string());
    settings.ai_openai_oauth_access_token = Some(session.access_token);
    if let Some(rt) = session.refresh_token {
        settings.ai_openai_oauth_refresh_token = Some(rt);
    }
    settings.ai_openai_oauth_expires_at = session.expires_at;
    if let Some(cid) = session.client_id {
        settings.ai_openai_client_id = Some(cid);
    }
    persist_settings(&settings);
    Ok(view_from_settings(&settings))
}

#[tauri::command]
pub fn zirky_disconnect_openai_sso(
    state: State<'_, LauncherState>,
) -> Result<ZirkyConfigView, String> {
    let mut settings = state.settings.lock().unwrap();
    settings.ai_openai_oauth_access_token = None;
    settings.ai_openai_oauth_refresh_token = None;
    settings.ai_openai_oauth_expires_at = None;
    persist_settings(&settings);
    Ok(view_from_settings(&settings))
}

async fn resolve_effective_ai_config(
    state: &State<'_, LauncherState>,
    provider_override: Option<&str>,
    base_url_override: Option<String>,
) -> ZirkyAiConfig {
    let (provider, model, api_key, base_url, oauth_token, refresh_token, expires_at, client_id) = {
        let settings = state.settings.lock().unwrap();
        (
            provider_override
                .map(str::to_string)
                .or_else(|| settings.ai_provider.clone())
                .unwrap_or_else(|| "openai".to_string()),
            settings.ai_model.clone(),
            settings.ai_api_key.clone(),
            base_url_override.or_else(|| settings.ai_base_url.clone()),
            settings.ai_openai_oauth_access_token.clone(),
            settings.ai_openai_oauth_refresh_token.clone(),
            settings.ai_openai_oauth_expires_at,
            settings.ai_openai_client_id.clone(),
        )
    };

    let mut effective_key = api_key;
    if provider.eq_ignore_ascii_case("openai")
        && effective_key
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_none()
    {
        if let Some(mut token) = oauth_token {
            let needs_refresh = expires_at
                .map(|exp| unix_now().saturating_add(60) >= exp)
                .unwrap_or(false);
            if needs_refresh {
                if let (Some(rt), Some(cid)) = (refresh_token.as_deref(), client_id.as_deref()) {
                    if let Ok(refreshed) = refresh_openai_oauth_token(rt, cid).await {
                        token = refreshed.access_token.clone();
                        let mut settings = state.settings.lock().unwrap();
                        settings.ai_openai_oauth_access_token = Some(refreshed.access_token);
                        if let Some(new_rt) = refreshed.refresh_token {
                            settings.ai_openai_oauth_refresh_token = Some(new_rt);
                        }
                        settings.ai_openai_oauth_expires_at = refreshed.expires_at;
                        persist_settings(&settings);
                    }
                }
            }
            effective_key = Some(token);
        }
    }

    ZirkyAiConfig {
        provider,
        model,
        api_key: effective_key,
        base_url,
    }
}

#[tauri::command]
pub async fn zirky_list_models(
    state: State<'_, LauncherState>,
    provider: Option<String>,
    base_url: Option<String>,
    api_key: Option<String>,
) -> Result<Vec<ZirkyModelInfo>, String> {
    let mut cfg = resolve_effective_ai_config(&state, provider.as_deref(), base_url).await;
    if let Some(k) = api_key.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
        cfg.api_key = Some(k);
    }
    list_models(&cfg).await
}

#[tauri::command]
pub async fn zirky_diagnose_crash(
    state: State<'_, LauncherState>,
    log_excerpt: String,
    installed_mods: Vec<String>,
) -> Result<ZirkyCrashDiagnosis, String> {
    let cfg = resolve_effective_ai_config(&state, None, None).await;
    diagnose_crash(&cfg, &log_excerpt, &installed_mods).await
}

#[tauri::command]
pub async fn zirky_architect_modpack(
    state: State<'_, LauncherState>,
    prompt: String,
    mc_version: String,
    loader: String,
) -> Result<ZirkyModpackPlan, String> {
    let cfg = resolve_effective_ai_config(&state, None, None).await;
    architect_modpack(&cfg, &prompt, &mc_version, &loader).await
}

#[tauri::command]
pub async fn zirky_chat(
    state: State<'_, LauncherState>,
    messages: Vec<ZirkyChatMessage>,
    context: ZirkyChatContext,
) -> Result<ZirkyChatResponse, String> {
    let cfg = resolve_effective_ai_config(&state, None, None).await;
    let settings_mutex = &state.settings;

    let exec_local: LocalToolExecutor<'_> = Box::new(move |name, args| {
        let result = match name.as_str() {
            "get_launcher_settings" => {
                let s = settings_mutex.lock().unwrap().clone();
                Some((true, serde_json::to_value(&s).unwrap_or_default(), None))
            }
            "get_system_specs" => {
                let mut sys = sysinfo::System::new();
                sys.refresh_memory();
                let ram_gb =
                    (sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0).round() as u64;
                let cpus = std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(4);
                Some((
                    true,
                    serde_json::json!({ "totalRamGb": ram_gb, "cpuThreads": cpus }),
                    None,
                ))
            }
            "set_theme_appearance" => {
                let mut s = settings_mutex.lock().unwrap();
                if let Some(t) = args.get("theme").and_then(|v| v.as_str()) {
                    s.theme = t.to_string();
                }
                if let Some(bg) = args.get("bgTheme").and_then(|v| v.as_str()) {
                    s.bg_theme = bg.to_string();
                }
                if let Some(bs) = args.get("buttonStyle").and_then(|v| v.as_str()) {
                    s.button_style = bs.to_string();
                }
                if let Some(ge) = args.get("glassEffect").and_then(|v| v.as_str()) {
                    s.glass_effect = ge.to_string();
                }
                persist_settings(&s);
                let payload = serde_json::to_value(&*s).unwrap_or_default();
                Some((
                    true,
                    serde_json::json!({ "applied": true, "theme": s.theme, "bgTheme": s.bg_theme }),
                    Some(ZirkyUiAction {
                        kind: "apply_settings".to_string(),
                        payload,
                    }),
                ))
            }
            "set_accessibility_options" => {
                let mut s = settings_mutex.lock().unwrap();
                if let Some(v) = args.get("uiScale").and_then(|v| v.as_f64()) {
                    s.ui_scale = v.clamp(1.0, 1.4) as f32;
                }
                if let Some(v) = args.get("reduceMotion").and_then(|v| v.as_bool()) {
                    s.reduce_motion = v;
                }
                if let Some(v) = args.get("highContrast").and_then(|v| v.as_bool()) {
                    s.high_contrast = v;
                }
                if let Some(v) = args.get("fontFamily").and_then(|v| v.as_str()) {
                    s.font_family = v.to_string();
                }
                if let Some(v) = args.get("colorblindBadges").and_then(|v| v.as_bool()) {
                    s.colorblind_badges = v;
                }
                persist_settings(&s);
                let payload = serde_json::to_value(&*s).unwrap_or_default();
                Some((
                    true,
                    serde_json::json!({ "applied": true }),
                    Some(ZirkyUiAction {
                        kind: "apply_settings".to_string(),
                        payload,
                    }),
                ))
            }
            "tune_jvm_and_memory" => {
                let mut s = settings_mutex.lock().unwrap();
                if let Some(gb) = args.get("memoryGb").and_then(|v| v.as_u64()) {
                    s.memory_gb = gb.clamp(2, 16) as u32;
                }
                if let Some(jvm) = args.get("customJvmArgs").and_then(|v| v.as_str()) {
                    s.custom_jvm_args = if jvm.trim().is_empty() {
                        None
                    } else {
                        Some(jvm.to_string())
                    };
                }
                persist_settings(&s);
                Some((
                    true,
                    serde_json::json!({ "memoryGb": s.memory_gb, "customJvmArgs": s.custom_jvm_args }),
                    None,
                ))
            }
            _ => None,
        };
        Box::pin(std::future::ready(result))
    });

    run_zirky_chat(&cfg, &messages, &context, exec_local).await
}

fn sanitize_launcher_session_id(raw: &str) -> Option<String> {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(64)
        .collect();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

fn launcher_zirky_sessions_dir() -> std::path::PathBuf {
    crate::paths::mcmanager_dir().join("zirky_sessions")
}

#[tauri::command]
pub async fn zirky_list_sessions() -> Result<Vec<serde_json::Value>, String> {
    let dir = launcher_zirky_sessions_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut sessions: Vec<serde_json::Value> = Vec::new();
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("Failed to read sessions dir: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                sessions.push(val);
            }
        }
    }
    sessions.sort_by(|a, b| {
        let ta = a["updatedAt"].as_i64().unwrap_or(0);
        let tb = b["updatedAt"].as_i64().unwrap_or(0);
        tb.cmp(&ta)
    });
    sessions.truncate(50);
    Ok(sessions)
}

#[tauri::command]
pub async fn zirky_save_session(mut session: serde_json::Value) -> Result<(), String> {
    let raw_id = session["id"].as_str().unwrap_or("");
    let id = sanitize_launcher_session_id(raw_id)
        .ok_or_else(|| "Invalid session id".to_string())?;
    session["id"] = serde_json::json!(id);
    let dir = launcher_zirky_sessions_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create sessions dir: {e}"))?;
    let path = dir.join(format!("{id}.json"));
    let body = serde_json::to_string_pretty(&session)
        .map_err(|e| format!("Failed to serialize session: {e}"))?;
    std::fs::write(&path, body).map_err(|e| format!("Failed to write session: {e}"))?;
    Ok(())
}

#[tauri::command]
pub async fn zirky_delete_session(id: String) -> Result<(), String> {
    let clean = sanitize_launcher_session_id(&id)
        .ok_or_else(|| "Invalid session id".to_string())?;
    let path = launcher_zirky_sessions_dir().join(format!("{clean}.json"));
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    Ok(())
}
