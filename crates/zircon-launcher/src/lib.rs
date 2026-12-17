//! Zircon companion launcher.
//!
//! Pure-Rust port of the Java `client-launcher` Gradle module. Phase 4 delivers
//! the client-side launch pipeline: Microsoft OAuth PKCE authentication, the
//! vanilla/loader classpath and asset resolver, Java runtime provisioning, the
//! game process runner and the mod/pack sync engines. Phase 5 adds the Tauri v2
//! shell (`commands.rs`) and the Vue 3 frontend under `ui/` on top of this
//! library.

pub mod ai;
pub mod auth;
pub mod commands;
pub mod discord_rpc;
pub mod error;
pub mod launch;
pub mod logging;
pub mod modpack;
pub mod model;

pub mod offline;
pub mod pack_selection;
pub mod paths;
pub mod servers;
pub mod settings;
pub mod skin;
pub mod status;
pub mod sync;
pub mod worlds;
pub mod export;
pub mod coop;
pub mod skin_ai;
pub mod snapshots;
pub mod telemetry;
pub mod migration;
pub mod split_screen;
pub mod mission_control;
pub mod lan_discovery;
pub mod onedrive_sync;
pub mod keybinds;


/// Boots the Tauri application: registers the plugins, manages the shared
/// launcher state and exposes every IPC command from [`commands`].
///
/// Logging goes to stderr; set `RUST_LOG` (e.g. `RUST_LOG=debug`) for more
/// verbose output when running from a terminal. Every event is also mirrored
/// into an in-memory ring buffer for the Settings tab's debug log viewer.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use tracing_subscriber::prelude::*;
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with(tracing_subscriber::fmt::layer())
        .with(logging::InMemoryLogLayer)
        .init();
    tauri::Builder::default()
        .manage(commands::LauncherState::new())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            tracing::info!("Secondary instance launched with args: {:?}", argv);
            use tauri::Manager;
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
            for arg in argv {
                if arg.starts_with("zircon://") {
                    if let Ok(url) = url::Url::parse(&arg) {
                        handle_incoming_deep_link(app, &url);
                    }
                }
            }
        }))
        .setup(|app| {
            #[cfg(desktop)]
            {
                use tauri::menu::{Menu, MenuItem};
                use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

                if let Some(icon) = app.default_window_icon() {
                    let handle = app.handle().clone();
                    let show_i = MenuItem::with_id(&handle, "show", "Show Zircon", true, None::<&str>)?;
                    let quit_i = MenuItem::with_id(&handle, "quit", "Quit", true, None::<&str>)?;
                    let menu = Menu::with_items(&handle, &[&show_i, &quit_i])?;

                    let tray_handle = handle.clone();
                    let _tray = TrayIconBuilder::new()
                        .icon(icon.clone())
                        .menu(&menu)
                        .show_menu_on_left_click(false)
                        .tooltip("Zircon Launcher")
                        .on_menu_event(move |app_handle: &tauri::AppHandle, event| match event.id.as_ref() {
                            "show" => {
                                use tauri::Manager;
                                if let Some(win) = app_handle.get_webview_window("main") {
                                    let _ = win.unminimize();
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                }
                            }
                            "quit" => {
                                app_handle.exit(0);
                            }
                            _ => {}
                        })
                        .on_tray_icon_event(move |_tray: &tauri::tray::TrayIcon, event| {
                            if let TrayIconEvent::Click {
                                button: MouseButton::Left,
                                button_state: MouseButtonState::Up,
                                ..
                            } = event
                            {
                                use tauri::Manager;
                                if let Some(win) = tray_handle.get_webview_window("main") {
                                    let _ = win.unminimize();
                                    let _ = win.show();
                                    let _ = win.set_focus();
                                }
                            }
                        })
                        .build(app)?;
                }

                use tauri_plugin_deep_link::DeepLinkExt;
                if let Err(err) = app.deep_link().register_all() {
                    tracing::warn!("Failed to register deep link schemes via register_all: {err}");
                }
                let _ = app.deep_link().register("zircon");
                tracing::info!("Registered zircon:// deep-link protocol handler");
                let handle = app.handle().clone();
                app.deep_link().on_open_url(move |event| {
                    for url in event.urls() {
                        handle_incoming_deep_link(&handle, &url);
                    }
                });
                if let Ok(Some(urls)) = app.deep_link().get_current() {
                    for url in urls {
                        handle_incoming_deep_link(&app.handle(), &url);
                    }
                }
            }

            let lan_engine = crate::lan_discovery::LanDiscoveryEngine::start(app.handle().clone());
            use tauri::Manager;
            let state = app.state::<commands::LauncherState>();
            state.telemetry.start(app.handle().clone());
            crate::telemetry::spawn_heartbeat_loop();
            // Asynchronously audit installed JDKs on boot for available security patches
            tauri::async_runtime::spawn(async move {
                crate::launch::java::check_and_mark_all_cached_jdk_updates().await;
            });
            let lan_slot = state.lan_discovery.clone();
            tauri::async_runtime::spawn(async move {
                *lan_slot.lock().await = Some(lan_engine);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::login_microsoft,
            commands::get_cached_session,
            commands::get_session,
            commands::logout,
            commands::list_accounts,
            commands::switch_account,
            commands::remove_account,
            commands::load_saved_servers,

            commands::save_server_list,
            commands::server_status,
            commands::probe_server,
            commands::delete_saved_server,
            commands::launch_server,
            commands::respond_shader_choice,
            commands::stop_game,
            commands::get_game_status,
            commands::list_offline_instances,
            commands::create_offline_instance,
            commands::update_offline_instance,
            commands::clone_offline_instance,
            commands::delete_offline_instance,
            commands::get_offline_instance_dir,
            commands::scan_installed_launchers,
            commands::import_discovered_instances,
            commands::open_instance_folder,
            commands::install_modrinth_modpack,
            commands::inspect_local_modpack,
            commands::import_local_mrpack,
            commands::import_mrpack_from_url,
            commands::export_offline_instance_mrpack,
            commands::export_to_zircon_server,
            commands::export_server_instance_to_zip,
            commands::export_instance_setup,
            commands::preview_import_setup,
            commands::apply_import_setup,
            commands::create_instance_mod_snapshot,
            commands::list_instance_mod_snapshots,
            commands::restore_instance_mod_snapshot,
            commands::delete_instance_mod_snapshot,
            commands::audit_instance_mods,
            commands::repair_instance_mods,
            commands::list_instance_worlds,
            commands::get_world_seed_radar_preview,
            commands::get_instance_world_region_tile,
            commands::backup_instance_world,
            commands::list_instance_world_backups,
            commands::restore_instance_world_backup,
            commands::delete_instance_world_backup,
            commands::get_cloud_sync_status,
            commands::list_cloud_backups,
            commands::trigger_cloud_backup,
            commands::restore_from_cloud_backup,
            commands::list_instance_screenshots,
            commands::delete_instance_screenshot,
            commands::get_instance_artwork,
            commands::start_coop_session,
            commands::stop_coop_session,
            commands::get_coop_session_status,
            commands::resolve_coop_code,
            commands::coop_preflight,
            commands::coop_sync_mods,
            commands::launch_offline_instance,

            // Global Keybind Library & Sync
            commands::list_keybind_profiles,
            commands::get_keybind_profile,
            commands::save_keybind_profile,
            commands::delete_keybind_profile,
            commands::extract_instance_keybinds,
            commands::extract_options_file_keybinds,
            commands::apply_keybind_profile_to_instance,

            // Offline mod management
            commands::list_offline_mods,
            commands::add_offline_mod,
            commands::delete_offline_mod,
            commands::set_offline_mod_enabled, // toggle enable/disable
            commands::get_active_skin,
            commands::get_skin_head_icon,
            commands::save_skin,
            commands::set_active_skin_variant,
            commands::remove_skin,
            commands::get_skin_history,
            commands::get_bundled_skins,
            commands::save_bundled_skin,
            commands::fetch_mojang_skin,
            commands::fetch_mojang_skin_active,
            commands::fetch_mojang_skin_preview,
            commands::fetch_skin_by_username,
            commands::fetch_community_skins,
            commands::fetch_skin_by_url,
            commands::save_skin_bytes,
            commands::activate_history_skin,
            commands::delete_history_skin,
            commands::rename_skin,
            commands::upload_skin_to_mojang,
            commands::get_user_capes,
            commands::set_active_cape,
            commands::unequip_cape,
            commands::get_skin_ai_status,
            commands::start_skin_ai_download,
            commands::cancel_skin_ai_download,
            commands::delete_skin_ai_model,
            commands::generate_skin_batch,
            commands::list_instance_packs,
            commands::list_instance_packs_detailed,
            commands::open_external_url,
            commands::open_browser_url,
            commands::add_local_pack,
            commands::import_instance_pack,
            commands::import_instance_pack_bytes,
            commands::remove_local_pack,
            commands::set_active_shaderpack,
            commands::set_active_resourcepacks,
            commands::set_server_pack_decisions,
            commands::get_server_pack_decisions,
            commands::toggle_resourcepack,
            commands::import_offline_mod_file,
            commands::import_offline_mod_bytes,
            commands::get_server_instance_mods,
            commands::add_server_mod_file,
            commands::add_server_mod_bytes,
            commands::set_server_mod_enabled,
            commands::delete_server_mod,
            commands::install_server_modrinth_mod,
            commands::search_mods,
            commands::get_mod_rich_details,
            commands::list_mod_versions,
            commands::install_modrinth_pack,
            commands::search_modrinth,
            commands::list_modrinth_versions,
            commands::install_modrinth_mod,
            commands::check_mod_dependencies,
            commands::install_mod_with_dependencies,
            commands::check_instance_mod_updates,
            commands::update_instance_mods,
            commands::rollback_mod_update,
            commands::list_minecraft_versions,

            commands::get_minecraft_versions,
            commands::list_loader_types,
            commands::get_loader_versions,
            commands::get_launcher_metadata,
            commands::get_settings,
            commands::get_sandbox_status,
            commands::get_system_ram_info,
            commands::get_gpu_info,
            commands::save_settings,
            commands::show_main_window,
            commands::save_ui_snapshot,
            commands::get_launcher_version,
            commands::log_debug_message,
            commands::get_launcher_logs,
            commands::clear_launcher_logs,
            commands::get_last_instance_log,
            commands::clear_last_instance_log,
            commands::check_game_crash,
            commands::execute_crash_remediation,
            commands::launch_couch_coop_session,
            commands::stop_couch_coop_session,
            commands::get_couch_coop_status,
            commands::get_couch_coop_screen_resolution,
            commands::get_mission_control_telemetry,
            commands::get_gamepad_telemetry,
            commands::get_discovered_lan_servers,
            commands::broadcast_lan_beacon,
            commands::zirky_get_config,
            commands::zirky_save_config,
            commands::zirky_list_models,
            commands::zirky_connect_openrouter,
            commands::zirky_diagnose_crash,
            commands::zirky_architect_modpack,
            commands::zirky_chat,
            commands::zirky_list_sessions,
            commands::zirky_save_session,
            commands::zirky_delete_session,
            commands::trigger_telemetry_heartbeat,
            commands::get_telemetry_sample_payload,
            commands::delete_telemetry_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Zircon launcher");
}

/// Parses and dispatches incoming `zircon://` protocol deep links.
fn handle_incoming_deep_link(handle: &tauri::AppHandle, url: &url::Url) {
    use tauri::Emitter;
    tracing::info!("Processing deep link: {}", url);
    if url.scheme() != "zircon" {
        return;
    }

    let mut join_code: Option<String> = None;
    let mut server_address: Option<String> = None;
    let mut server_name: Option<String> = None;
    let mut modpack_id: Option<String> = None;

    for (k, v) in url.query_pairs() {
        match k.as_ref() {
            "code" | "join_code" | "coop" => {
                if !v.trim().is_empty() {
                    join_code = Some(v.trim().to_uppercase());
                }
            }
            "server" | "address" | "host" => {
                if !v.trim().is_empty() {
                    server_address = Some(v.trim().to_string());
                }
            }
            "name" => {
                if !v.trim().is_empty() {
                    server_name = Some(v.trim().to_string());
                }
            }
            "pack" | "recipe" | "modpack" => {
                if !v.trim().is_empty() {
                    modpack_id = Some(v.trim().to_string());
                }
            }
            _ => {}
        }
    }

    if url.host_str() == Some("server") && (url.path() == "/add" || url.path().starts_with("/add")) {
        let name = server_name.unwrap_or_else(|| "Zircon Cloud Server".to_string());
        let address = server_address.unwrap_or_default();
        if !address.is_empty() {
            let payload = serde_json::json!({
                "name": name,
                "address": address
            });
            let _ = handle.emit("deep-link-add-server", payload);
            let _ = handle.emit("deep-link-join", &address);
        }
        return;
    }

    if join_code.is_none() && server_address.is_none() {
        let raw_val = if url.host_str() == Some("join") {
            url.path().trim_start_matches('/').to_string()
        } else if let Some(host) = url.host_str() {
            host.to_string()
        } else {
            url.path().trim_start_matches('/').to_string()
        };
        let trimmed = raw_val.trim();
        if !trimmed.is_empty() {
            if trimmed.to_uppercase().starts_with("ZK-") || (trimmed.len() == 6 && trimmed.chars().all(|c| c.is_ascii_alphanumeric())) {
                join_code = Some(trimmed.to_uppercase());
            } else {
                server_address = Some(trimmed.to_string());
            }
        }
    }

    let join_type = if join_code.is_some() {
        "coopCode"
    } else {
        "directServer"
    };

    let payload = serde_json::json!({
        "rawUrl": url.to_string(),
        "joinType": join_type,
        "joinCode": join_code,
        "serverAddress": server_address,
        "serverName": server_name,
        "modpackId": modpack_id,
    });

    tracing::info!("Emitting deep-link-join-request: {:?}", payload);
    let _ = handle.emit("deep-link-join-request", &payload);

    if let Some(ref addr) = server_address {
        let _ = handle.emit("deep-link-join", addr);
    } else if let Some(ref code) = join_code {
        let _ = handle.emit("deep-link-join", code);
    }
}

