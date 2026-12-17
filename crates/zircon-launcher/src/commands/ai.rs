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
    approved_calls: Option<Vec<crate::ai::chat::ZirkyApprovedCall>>,
) -> Result<ZirkyChatResponse, String> {
    let cfg = resolve_effective_ai_config(&state, None, None).await;
    let settings_mutex = &state.settings;
    let offline_mgr = &state.offline;
    let modrinth_api = &state.modrinth;

    let exec_local: LocalToolExecutor<'_> = Box::new(move |name, args| {
        Box::pin(async move {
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
                "list_offline_instances" => {
                    let list: Vec<serde_json::Value> = offline_mgr
                        .list()
                        .into_iter()
                        .map(|inst| {
                            let mod_count = offline_mgr.list_mods(&inst).len();
                            serde_json::json!({
                                "id": inst.id,
                                "name": inst.name,
                                "minecraftVersion": inst.minecraft_version,
                                "loader": inst.mod_loader.r#type,
                                "loaderVersion": inst.mod_loader.version,
                                "modCount": mod_count,
                            })
                        })
                        .collect();
                    Some((true, serde_json::json!({ "instances": list }), None))
                }
                "get_offline_instance_details" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    match offline_mgr.load(id) {
                        Some(inst) => Some((true, serde_json::to_value(&inst).unwrap_or_default(), None)),
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                    }
                }
                "create_offline_instance" => {
                    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("New Instance");
                    let mc_ver = args.get("mc_version").and_then(|v| v.as_str()).unwrap_or("1.21.4");
                    let loader = args.get("loader_type").and_then(|v| v.as_str()).unwrap_or("fabric");
                    let loader_ver = args.get("loader_version").and_then(|v| v.as_str()).unwrap_or("");
                    match offline_mgr.create(name, mc_ver, loader, loader_ver) {
                        Ok(inst) => Some((true, serde_json::to_value(&inst).unwrap_or_default(), None)),
                        Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                    }
                }
                "update_offline_instance" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    match offline_mgr.load(id) {
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                        Some(mut inst) => {
                            if let Some(n) = args.get("name").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
                                inst.name = n.trim().to_string();
                            }
                            if let Some(mc) = args.get("mc_version").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
                                inst.minecraft_version = mc.trim().to_string();
                            }
                            if let Some(lt) = args.get("loader_type").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
                                inst.mod_loader.r#type = lt.trim().to_lowercase();
                            }
                            if let Some(lv) = args.get("loader_version").and_then(|v| v.as_str()) {
                                inst.mod_loader.version = lv.trim().to_string();
                            }
                            if let Some(ja) = args.get("java_args").and_then(|v| v.as_str()) {
                                inst.java_args = ja.to_string();
                            }
                            match offline_mgr.save(&inst) {
                                Ok(()) => Some((true, serde_json::to_value(&inst).unwrap_or_default(), None)),
                                Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                            }
                        }
                    }
                }
                "list_offline_mods" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    match offline_mgr.load(id) {
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                        Some(inst) => {
                            let mods: Vec<serde_json::Value> = offline_mgr
                                .list_mods(&inst)
                                .into_iter()
                                .filter_map(|p| {
                                    let fname = p.file_name()?.to_string_lossy().to_string();
                                    let enabled = !fname.ends_with(".disabled");
                                    Some(serde_json::json!({ "filename": fname, "enabled": enabled }))
                                })
                                .collect();
                            Some((true, serde_json::json!({ "mods": mods }), None))
                        }
                    }
                }
                "search_offline_modrinth" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
                    match offline_mgr.load(id) {
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                        Some(inst) => {
                            let loader = if inst.mod_loader.r#type.eq_ignore_ascii_case("vanilla") {
                                None
                            } else {
                                Some(inst.mod_loader.r#type.as_str())
                            };
                            match modrinth_api
                                .search_mods_with_type(query, Some(&inst.minecraft_version), loader, Some("mod"))
                                .await
                            {
                                Ok(hits) => {
                                    let trimmed: Vec<serde_json::Value> = hits
                                        .into_iter()
                                        .take(10)
                                        .map(|h| {
                                            serde_json::json!({
                                                "projectId": h.project_id,
                                                "slug": h.slug,
                                                "title": h.title,
                                                "description": h.description,
                                                "downloads": h.downloads,
                                            })
                                        })
                                        .collect();
                                    Some((true, serde_json::json!({ "results": trimmed }), None))
                                }
                                Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                            }
                        }
                    }
                }
                "install_offline_mod" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    let project_id = args.get("project_id").and_then(|v| v.as_str()).unwrap_or("");
                    let version_id = args.get("version_id").and_then(|v| v.as_str());
                    match offline_mgr.load(id) {
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                        Some(inst) => {
                            let loader = if inst.mod_loader.r#type.eq_ignore_ascii_case("vanilla") {
                                None
                            } else {
                                Some(inst.mod_loader.r#type.as_str())
                            };
                            match modrinth_api
                                .list_project_versions(project_id, Some(&inst.minecraft_version), loader)
                                .await
                            {
                                Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                                Ok(versions) => {
                                    let picked = version_id
                                        .and_then(|vid| versions.iter().find(|v| v.id == vid))
                                        .or_else(|| versions.first());
                                    let Some(ver) = picked else {
                                        return Some((
                                            false,
                                            serde_json::json!({ "error": format!("No compatible version found for MC {} ({})", inst.minecraft_version, inst.mod_loader.r#type) }),
                                            None,
                                        ));
                                    };
                                    let Some(file) = ver.files.iter().find(|f| f.primary).or_else(|| ver.files.first()) else {
                                        return Some((false, serde_json::json!({ "error": "Mod version has no downloadable files" }), None));
                                    };
                                    let mods_dir = offline_mgr.mods_dir(&inst);
                                    let _ = std::fs::create_dir_all(&mods_dir);
                                    match reqwest::get(&file.url).await {
                                        Ok(resp) => match resp.bytes().await {
                                            Ok(bytes) => {
                                                let dest = mods_dir.join(&file.filename);
                                                match std::fs::write(&dest, &bytes) {
                                                    Ok(()) => Some((
                                                        true,
                                                        serde_json::json!({ "installed": file.filename, "version": ver.version_number }),
                                                        None,
                                                    )),
                                                    Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                                                }
                                            }
                                            Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                                        },
                                        Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                                    }
                                }
                            }
                        }
                    }
                }
                "toggle_offline_mod" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    let filename = args.get("filename").and_then(|v| v.as_str()).unwrap_or("");
                    let enabled = args.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true);
                    match offline_mgr.load(id) {
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                        Some(inst) => match offline_mgr.set_mod_enabled(&inst, filename, enabled) {
                            Ok(()) => Some((true, serde_json::json!({ "filename": filename, "enabled": enabled }), None)),
                            Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                        },
                    }
                }
                "remove_offline_mod" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    let filename = args.get("filename").and_then(|v| v.as_str()).unwrap_or("");
                    match offline_mgr.load(id) {
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                        Some(inst) => match offline_mgr.delete_mod(&inst, filename) {
                            Ok(()) => Some((true, serde_json::json!({ "removed": filename }), None)),
                            Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                        },
                    }
                }
                "read_offline_crash_logs" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    let max_lines = args.get("lines").and_then(|v| v.as_u64()).unwrap_or(100).clamp(10, 250) as usize;
                    match offline_mgr.load(id) {
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                        Some(_inst) => {
                            let inst_dir = offline_mgr.instance_dir(id);
                            let mut latest_crash: Option<serde_json::Value> = None;
                            let crash_dir = inst_dir.join("crash-reports");
                            if crash_dir.is_dir() {
                                if let Ok(entries) = std::fs::read_dir(&crash_dir) {
                                    let mut files: Vec<_> = entries
                                        .flatten()
                                        .filter(|e| e.path().is_file())
                                        .collect();
                                    files.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
                                    if let Some(newest) = files.last() {
                                        if let Ok(raw) = std::fs::read_to_string(newest.path()) {
                                            let snippet: String = raw.lines().take(max_lines).collect::<Vec<_>>().join("\n");
                                            latest_crash = Some(serde_json::json!({
                                                "file": newest.file_name().to_string_lossy(),
                                                "content": snippet,
                                            }));
                                        }
                                    }
                                }
                            }
                            let mut latest_log: Option<String> = None;
                            let log_path = inst_dir.join("logs").join("latest.log");
                            if log_path.is_file() {
                                if let Ok(raw) = std::fs::read_to_string(&log_path) {
                                    let lines: Vec<&str> = raw.lines().collect();
                                    let start = lines.len().saturating_sub(max_lines);
                                    latest_log = Some(lines[start..].join("\n"));
                                }
                            }
                            Some((
                                true,
                                serde_json::json!({
                                    "crashReport": latest_crash,
                                    "latestLogTail": latest_log,
                                }),
                                None,
                            ))
                        }
                    }
                }
                "list_offline_files" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    let subpath = args.get("subpath").and_then(|v| v.as_str()).unwrap_or("");
                    let inst_dir = offline_mgr.instance_dir(id);
                    if !inst_dir.exists() {
                        Some((false, serde_json::json!({ "error": "Offline instance not found" }), None))
                    } else {
                        match safe_resolve_offline_path(&inst_dir, subpath) {
                            Err(e) => Some((false, serde_json::json!({ "error": e }), None)),
                            Ok(target) => {
                                let mut items = Vec::new();
                                if let Ok(entries) = std::fs::read_dir(&target) {
                                    for entry in entries.flatten().take(150) {
                                        let meta = entry.metadata().ok();
                                        items.push(serde_json::json!({
                                            "name": entry.file_name().to_string_lossy(),
                                            "isDir": meta.as_ref().map(|m| m.is_dir()).unwrap_or(false),
                                            "size": meta.as_ref().map(|m| m.len()).unwrap_or(0),
                                        }));
                                    }
                                }
                                Some((true, serde_json::json!({ "entries": items }), None))
                            }
                        }
                    }
                }
                "read_offline_file" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                    let inst_dir = offline_mgr.instance_dir(id);
                    match safe_resolve_offline_path(&inst_dir, rel) {
                        Err(e) => Some((false, serde_json::json!({ "error": e }), None)),
                        Ok(target) => match std::fs::read_to_string(&target) {
                            Ok(raw) => {
                                let snippet: String = raw.lines().take(200).collect::<Vec<_>>().join("\n");
                                Some((true, serde_json::json!({ "path": rel, "content": snippet }), None))
                            }
                            Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                        },
                    }
                }
                "write_offline_file" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                    let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
                    let lower = rel.to_ascii_lowercase();
                    if lower.ends_with(".jar") || lower.ends_with(".exe") || lower.ends_with(".dll") {
                        Some((false, serde_json::json!({ "error": "Refusing to overwrite binary files" }), None))
                    } else {
                        let inst_dir = offline_mgr.instance_dir(id);
                        match safe_resolve_offline_path(&inst_dir, rel) {
                            Err(e) => Some((false, serde_json::json!({ "error": e }), None)),
                            Ok(target) => {
                                if let Some(parent) = target.parent() {
                                    let _ = std::fs::create_dir_all(parent);
                                }
                                match std::fs::write(&target, content) {
                                    Ok(()) => Some((true, serde_json::json!({ "written": rel, "bytes": content.len() }), None)),
                                    Err(e) => Some((false, serde_json::json!({ "error": e.to_string() }), None)),
                                }
                            }
                        }
                    }
                }
                "launch_offline_instance" => {
                    let id = args.get("instance_id").and_then(|v| v.as_str()).unwrap_or("");
                    match offline_mgr.load(id) {
                        None => Some((false, serde_json::json!({ "error": "Offline instance not found" }), None)),
                        Some(inst) => Some((
                            true,
                            serde_json::json!({ "launching": true, "instanceId": inst.id, "name": inst.name }),
                            Some(ZirkyUiAction {
                                kind: "launch_offline_instance".to_string(),
                                payload: serde_json::json!({ "instanceId": inst.id, "name": inst.name }),
                            }),
                        )),
                    }
                }
                _ => None,
            };
            result
        })
    });

    let approved = approved_calls.unwrap_or_default();
    run_zirky_chat(&cfg, &messages, &context, &approved, exec_local).await
}

fn safe_resolve_offline_path(instance_dir: &std::path::Path, rel: &str) -> Result<std::path::PathBuf, String> {
    let trimmed = rel.trim().trim_start_matches(['/', '\\']);
    let rel_path = std::path::Path::new(trimmed);
    for comp in rel_path.components() {
        match comp {
            std::path::Component::ParentDir
            | std::path::Component::RootDir
            | std::path::Component::Prefix(_) => {
                return Err("Invalid path: traversal outside instance directory is not allowed".to_string());
            }
            _ => {}
        }
    }
    Ok(if trimmed.is_empty() {
        instance_dir.to_path_buf()
    } else {
        instance_dir.join(rel_path)
    })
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
