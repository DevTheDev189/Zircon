//! Constructs the Axum application: public routes, JWT-protected admin routes,
//! the WebSocket console streamer, static SPA assets and the SPA fallback.
//!
//! Port of `com.mcmanager.server.web.JavalinApp`.

use std::fmt;
use std::sync::Arc;

use axum::extract::{ConnectInfo, DefaultBodyLimit, FromRequestParts, Request};
use axum::http::{header, StatusCode};
use axum::middleware;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post};
use axum::Router;
use tower_http::trace::TraceLayer;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use crate::auth::jwt;
use crate::auth::sessions::SessionRegistry;
use crate::config::ConfigService;
use crate::instance::ServerInstanceManager;
use crate::process::console::ConsoleStreamHandler;
use crate::process::manager::MinecraftProcessManager;
use crate::services::backup::BackupService;
use crate::services::bom::BomService;
use crate::services::import::ServerImportService;
use crate::services::mods::ModManagementService;
use crate::services::packs::PackManagementService;
use crate::services::resolver::ModServiceResolver;
use crate::tickets::JoinTicketManager;

use super::auth::require_auth;
use super::controllers::{
    auth_controller, backup_controller, bom_controller, branding_controller, console_controller,
    file_controller, import_controller, instance_controller, mod_controller,
    pack_controller, player_controller, stats_controller, system_controller, version_controller,
};
use super::rate_limit::FixedWindowLimiter;

/// Shared application state handed to every handler.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<ConfigService>,
    pub auth: Arc<crate::auth::auth_service::AuthService>,
    pub invites: Arc<crate::auth::invites::InviteRegistry>,
    pub instances: Arc<ServerInstanceManager>,
    pub console: Arc<ConsoleStreamHandler>,
    pub process_manager: Arc<MinecraftProcessManager>,
    pub backup: Arc<BackupService>,
    pub bom: Arc<BomService>,
    pub mods: Arc<ModManagementService>,
    pub packs: PackManagementService,
    pub resolver: Arc<ModServiceResolver>,
    pub import_service: Arc<ServerImportService>,
    pub versions: Arc<crate::services::versions::VersionService>,
    pub tickets: Arc<JoinTicketManager>,
    pub curseforge_api_key: String,
    /// Server-level Ed25519 key for signing per-instance BOMs; shares the pin
    /// launchers TOFU on via the legacy `/bom` endpoint.
    pub signing_key: Option<Arc<ed25519_dalek::SigningKey>>,
    /// Server-side session registry (sign-out / password-change revocation).
    pub sessions: Arc<SessionRegistry>,
    /// Fixed-window limiter for authentication endpoints.
    pub login_limiter: Arc<FixedWindowLimiter>,
    /// Fixed-window limiter for the public join-intent endpoint, keyed by real
    /// client IP so a single attacker cannot fill the ticket store and block
    /// legitimate player joins.
    pub join_intent_limiter: Arc<FixedWindowLimiter>,
    /// Append-only audit log for sensitive administrative actions.
    pub audit: Arc<crate::audit::AuditLogger>,
    /// Warm headless preview session manager for interactive viewport streaming.
    pub preview_sessions: Arc<crate::services::preview_session::WarmSessionManager>,
}

/// The client IP for rate limiting and other per-source decisions.
///
/// Every remote connection reaches the admin web server through the TCP
/// multiplexer, which terminates on loopback — so the direct peer address is
/// `127.0.0.1` even for internet clients. The multiplexer injects the real
/// client IP via the `X-Zircon-Real-IP` header; because the web server binds
/// loopback-only, only that trusted proxy can set the header, so it is honored
/// **only** when the direct peer is loopback. Any other caller (a LAN client
/// that reached the panel directly) is keyed by its real peer address, and a
/// request with no peer information falls back to `127.0.0.1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RealIp(pub IpAddr);

#[axum::async_trait]
impl<S> FromRequestParts<S> for RealIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        let direct = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip());
        let ip = match direct {
            Some(peer) if peer.is_loopback() => parts
                .headers
                .get("x-zircon-real-ip")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(peer),
            Some(peer) => peer,
            None => IpAddr::V4(Ipv4Addr::LOCALHOST),
        };
        Ok(RealIp(ip))
    }
}

/// Errors mapped to HTTP responses.
#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    /// Authentication endpoints rate-limited (too many attempts).
    TooManyRequests(String),
    Internal(String),
    /// Provider/upstream failures (Modrinth/CurseForge/install steps).
    BadGateway(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::BadRequest(m)
            | ApiError::Unauthorized(m)
            | ApiError::Forbidden(m)
            | ApiError::NotFound(m)
            | ApiError::Conflict(m)
            | ApiError::TooManyRequests(m)
            | ApiError::Internal(m)
            | ApiError::BadGateway(m) => write!(f, "{m}"),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            ApiError::Unauthorized(m) => (StatusCode::UNAUTHORIZED, m),
            ApiError::Forbidden(m) => (StatusCode::FORBIDDEN, m),
            ApiError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            ApiError::Conflict(m) => (StatusCode::CONFLICT, m),
            ApiError::TooManyRequests(m) => (StatusCode::TOO_MANY_REQUESTS, m),
            ApiError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
            ApiError::BadGateway(m) => (StatusCode::BAD_GATEWAY, m),
        };
        (status, message).into_response()
    }
}

impl From<std::io::Error> for ApiError {
    fn from(e: std::io::Error) -> Self {
        ApiError::Internal(e.to_string())
    }
}

impl From<crate::instance::InstanceError> for ApiError {
    fn from(e: crate::instance::InstanceError) -> Self {
        match e {
            crate::instance::InstanceError::NotFound(m) => ApiError::NotFound(m),
            crate::instance::InstanceError::Conflict(m) => ApiError::Conflict(m),
            crate::instance::InstanceError::Invalid(m) => ApiError::BadRequest(m),
            crate::instance::InstanceError::Io(e) => ApiError::Internal(e.to_string()),
        }
    }
}

impl From<crate::services::mods::ModError> for ApiError {
    fn from(e: crate::services::mods::ModError) -> Self {
        match e {
            crate::services::mods::ModError::Invalid(m) => ApiError::BadRequest(m),
            crate::services::mods::ModError::Io(e) => ApiError::Internal(e.to_string()),
            crate::services::mods::ModError::Api(m) => ApiError::BadGateway(m),
        }
    }
}

impl From<crate::services::packs::PackError> for ApiError {
    fn from(e: crate::services::packs::PackError) -> Self {
        match e {
            crate::services::packs::PackError::Invalid(m) => ApiError::BadRequest(m),
            crate::services::packs::PackError::Io(e) => ApiError::Internal(e.to_string()),
            crate::services::packs::PackError::Api(m) => ApiError::BadGateway(m),
        }
    }
}

impl From<crate::services::backup::BackupError> for ApiError {
    fn from(e: crate::services::backup::BackupError) -> Self {
        match e {
            crate::services::backup::BackupError::NotFound(m) => ApiError::NotFound(m),
            crate::services::backup::BackupError::Invalid(m) => ApiError::BadRequest(m),
            crate::services::backup::BackupError::Io(e) => ApiError::Internal(e.to_string()),
        }
    }
}

/// Builds the full Axum router.
///
/// NOTE ON ROUTE SYNTAX: axum's docs describe `{param}` segments, but the
/// resolved `matchit 0.7.3` (axum's router) implements the older `:param`
/// syntax — `{param}` routes silently 404. Keep all dynamic segments in
/// `:param` form (`:id`, `:filename`, ...).
pub fn router(state: AppState) -> Router {
    // ----------------------------------------------------------------------
    // Public API (no admin token required)
    // ----------------------------------------------------------------------
    let public_api = Router::new()
        .route("/api/auth/login", post(auth_controller::login))
        .route("/api/auth/invite/:token", get(auth_controller::get_invite_info))
        .route("/api/auth/invite/:token/accept", post(auth_controller::accept_invite))
        .route(
            "/api/join-intent",
            post(instance_controller::register_join_intent),
        )
        .route(
            "/api/instances/:id/join-intent",
            post(instance_controller::register_join_intent_by_port),
        )
        // Path-based port/slug routing for HTTPS reverse proxies: the launcher's
        // base URL may carry the instance port or slug as a path segment, so the
        // wakeup / join-intent endpoints resolve :port first before body fallback.
        .route("/:port/api/wakeup", post(config_routes::wakeup_server_by_port))
        .route(
            "/:port/api/join-intent",
            post(instance_controller::register_join_intent_by_port),
        )
        .route("/api/wakeup", post(config_routes::wakeup_server))
        .route("/pack.mrpack", get(instance_controller::download_active_mrpack))
        .route("/api/instances/:id/pack.mrpack", get(instance_controller::download_instance_mrpack));

    // ----------------------------------------------------------------------
    // Protected admin API
    // ----------------------------------------------------------------------
    let protected_api = Router::new()
        // Auth
        .route("/api/auth/me", get(auth_controller::me))
        .route("/api/auth/profile", post(auth_controller::profile))
        .route(
            "/api/auth/change-password",
            post(auth_controller::change_password),
        )
        .route("/api/auth/logout", post(auth_controller::logout))
        .route("/api/auth/2fa/setup", post(auth_controller::setup_2fa))
        .route("/api/auth/2fa/enable", post(auth_controller::enable_2fa))
        .route("/api/auth/2fa/disable", post(auth_controller::disable_2fa))
        // Multi-user management & invite provisioning (Owner only)
        .route(
            "/api/users",
            get(auth_controller::list_users).post(auth_controller::create_user),
        )
        .route(
            "/api/users/:username",
            patch(auth_controller::update_user).delete(auth_controller::delete_user),
        )
        .route(
            "/api/users/invites",
            get(auth_controller::list_invites).post(auth_controller::create_invite),
        )
        .route(
            "/api/users/invites/:token",
            delete(auth_controller::revoke_invite),
        )
        // System self-update
        .route(
            "/api/system/update/check",
            get(system_controller::check_update),
        )
        .route(
            "/api/system/update/apply",
            post(system_controller::apply_update),
        )
        .route(
            "/api/system/autostart",
            get(system_controller::get_autostart).post(system_controller::set_autostart),
        )
        // Versions & Loader resolution
        .route(
            "/api/versions/minecraft",
            get(version_controller::get_minecraft_versions),
        )
        .route(
            "/api/versions/loaders",
            get(version_controller::get_loader_versions),
        )
        // Stats
        .route("/api/stats", get(stats_controller::stats))
        // Legacy single-server endpoints (serve the active instance's data)
        .route("/api/mods", get(mod_controller::list_mods))
        .route("/api/mods/upload", post(mod_controller::upload_mod))
        .route(
            "/api/mods/upload-server",
            post(mod_controller::upload_server_mod),
        )
        .route(
            "/api/mods/:filename",
            delete(mod_controller::remove_mod),
        )
        .route(
            "/api/mods/:filename/side",
            patch(mod_controller::set_mod_side),
        )
        .route("/api/mods/search", get(mod_controller::search_mods))
        .route("/api/mods/details", get(mod_controller::mod_rich_details))
        .route(
            "/api/mods/modrinth/versions",
            get(mod_controller::modrinth_versions),
        )
        .route(
            "/api/mods/curseforge/files",
            get(mod_controller::curseforge_files),
        )
        .route("/api/mods/install", post(mod_controller::install_mod))
        .route("/api/mods/export/share-code", get(mod_controller::export_share_code))
        .route("/api/mods/export/markdown", get(mod_controller::export_markdown))
        .route("/api/mods/import", post(mod_controller::import_setup))
        .route("/api/mods/snapshots", get(mod_controller::list_snapshots).post(mod_controller::create_snapshot))
        .route("/api/mods/snapshots/:filename", delete(mod_controller::delete_snapshot))
        .route("/api/mods/snapshots/:filename/restore", post(mod_controller::restore_snapshot))
        .route("/api/players/online", get(player_controller::online))
        .route(
            "/api/players/whitelist",
            get(player_controller::get_whitelist).post(player_controller::add_whitelist),
        )
        .route(
            "/api/players/whitelist/:name",
            delete(player_controller::remove_whitelist),
        )
        .route(
            "/api/players/bans",
            get(player_controller::get_bans).post(player_controller::add_ban),
        )
        .route(
            "/api/players/bans/:name",
            delete(player_controller::remove_ban),
        )
        .route(
            "/api/players/ops",
            get(player_controller::get_ops).post(player_controller::add_op),
        )
        .route(
            "/api/players/ops/:name",
            delete(player_controller::remove_op),
        )
        .route("/api/players/kick", post(player_controller::kick))
        .route("/api/players/command", post(player_controller::run_command))
        .route(
            "/api/config",
            get(config_routes::get_config)
                .post(config_routes::update_config)
                .put(config_routes::update_config)
                .patch(config_routes::update_config),
        )
        .route(
            "/api/settings",
            get(config_routes::get_config)
                .post(config_routes::update_config)
                .put(config_routes::update_config)
                .patch(config_routes::update_config),
        )
        .route("/api/status", get(config_routes::get_status))
        .route("/api/server/start", post(config_routes::start_server))
        .route("/api/server/stop", post(config_routes::stop_server))
        .route("/api/mcp/tools", get(mcp_list_tools))
        .route("/api/mcp", post(mcp_dispatch))
        .route("/api/ai/models", post(ai_list_models))
        .route("/api/ai/chat", post(ai_chat))
        .route("/api/ai/chat/stream", post(ai_chat_stream))
        .route("/api/ai/sessions", get(ai_list_sessions).post(ai_save_session))
        .route("/api/ai/sessions/:id", delete(ai_delete_session))
        // Multi-instance API
        .route(
            "/api/instances/import/analyze",
            post(import_controller::analyze_import).layer(DefaultBodyLimit::disable()),
        )
        .route(
            "/api/instances/import/commit",
            post(import_controller::commit_import),
        )
        .route(
            "/api/instances/import/:import_id",
            delete(import_controller::cancel_import),
        )
        .route(
            "/api/instances",
            get(instance_controller::list_instances).post(instance_controller::create_instance),
        )
        .route(
            "/api/instances/:id",
            get(instance_controller::get_instance)
                .patch(instance_controller::update_instance)
                .put(instance_controller::update_instance)
                .post(instance_controller::update_instance)
                .delete(instance_controller::delete_instance),
        )
        .route(
            "/api/instances/:id/start",
            post(instance_controller::start_instance),
        )
        .route(
            "/api/instances/:id/clone",
            post(instance_controller::clone_instance),
        )
        .route(
            "/api/instances/:id/stop",
            post(instance_controller::stop_instance),
        )
        .route(
            "/api/instances/:id/restart",
            post(instance_controller::restart_instance),
        )
        .route(
            "/api/instances/:id/crash-analysis",
            get(instance_controller::get_crash_analysis),
        )
        .route(
            "/api/instances/:id/crash-fix",
            post(instance_controller::apply_crash_fix),
        )
        .route(
            "/api/instances/:id/eula",
            get(instance_controller::get_eula).post(instance_controller::accept_eula),
        )
        .route(
            "/api/instances/:id/server-properties",
            get(instance_controller::get_server_properties)
                .post(instance_controller::save_server_properties)
                .put(instance_controller::save_server_properties),
        )
        .route(
            "/api/instances/:id/settings",
            get(instance_controller::get_instance)
                .patch(instance_controller::update_instance)
                .put(instance_controller::update_instance)
                .post(instance_controller::update_instance),
        )
        .route(
            "/api/instances/:id/players/online",
            get(instance_controller::online_players),
        )
        .route(
            "/api/instances/:id/players/history",
            get(instance_controller::player_history),
        )
        .route(
            "/api/instances/:id/players/whitelist",
            get(instance_controller::get_whitelist).post(instance_controller::add_whitelist),
        )
        .route(
            "/api/instances/:id/players/whitelist/:name",
            delete(instance_controller::remove_whitelist),
        )
        .route(
            "/api/instances/:id/players/ops",
            get(instance_controller::get_ops).post(instance_controller::add_op),
        )
        .route(
            "/api/instances/:id/players/ops/:name",
            delete(instance_controller::remove_op),
        )
        .route(
            "/api/instances/:id/players/bans",
            get(instance_controller::get_bans).post(instance_controller::add_ban),
        )
        .route(
            "/api/instances/:id/players/bans/:name",
            delete(instance_controller::remove_ban),
        )
        .route(
            "/api/instances/:id/players/kick",
            post(instance_controller::kick_player),
        )
        .route(
            "/api/instances/:id/bom",
            get(instance_controller::get_instance_bom),
        )
        .route(
            "/api/instances/:id/mods",
            get(instance_controller::list_mods),
        )
        .route(
            "/api/instances/:id/mods/upload",
            post(instance_controller::upload_mod),
        )
        .route(
            "/api/instances/:id/mods/upload-server",
            post(instance_controller::upload_server_mod),
        )
        .route(
            "/api/instances/:id/mods/:filename",
            delete(instance_controller::remove_mod),
        )
        .route(
            "/api/instances/:id/mods/:filename/side",
            patch(instance_controller::set_mod_side),
        )
        .route(
            "/api/instances/:id/mods/search",
            get(instance_controller::search_mods),
        )
        .route(
            "/api/instances/:id/mods/details",
            get(mod_controller::mod_rich_details),
        )
        .route(
            "/api/instances/:id/mods/modrinth/versions",
            get(instance_controller::modrinth_versions),
        )
        .route(
            "/api/instances/:id/mods/curseforge/files",
            get(instance_controller::curseforge_files),
        )
        .route(
            "/api/instances/:id/mods/install",
            post(instance_controller::install_mod),
        )
        .route("/api/instances/:id/mods/bulk-delete", post(instance_controller::bulk_delete_mods))
        .route("/api/instances/:id/mods/enable", post(instance_controller::enable_mods))
        .route("/api/instances/:id/mods/disable", post(instance_controller::disable_mods))
        .route("/api/instances/:id/mods/export/share-code", get(instance_controller::export_instance_share_code))
        .route("/api/instances/:id/mods/export/markdown", get(instance_controller::export_instance_markdown))
        .route("/api/instances/:id/mods/export/mrpack", get(instance_controller::download_instance_mrpack))
        .route("/api/instances/:id/mods/import", post(instance_controller::import_instance_setup))
        .route("/api/instances/:id/mods/snapshots", get(instance_controller::list_instance_snapshots).post(instance_controller::create_instance_snapshot))
        .route("/api/instances/:id/mods/snapshots/:filename", delete(instance_controller::delete_instance_snapshot))
        .route("/api/instances/:id/mods/snapshots/:filename/restore", post(instance_controller::restore_instance_snapshot))
        .route("/api/instances/:id/terrain-mods", get(instance_controller::list_instance_terrain_mods))
        .route("/api/instances/:id/preview-seed", post(instance_controller::preview_instance_seed))
        .route("/api/instances/:id/pregenerate", post(instance_controller::pregenerate_instance_world))
        .route("/api/instances/:id/world-map/regions", get(instance_controller::list_world_map_regions))
        .route("/api/instances/:id/world-map/tile", get(instance_controller::get_world_map_tile))
        .route("/api/instances/:id/world-map/boot-and-explore", post(instance_controller::boot_and_explore_instance))
        .route("/api/instances/:id/world-map/generate-area", post(instance_controller::generate_world_map_area))
        .route("/api/instances/:id/world-map/session/ensure", post(instance_controller::ensure_world_map_session))
        .route("/api/instances/:id/world-map/session/stream-viewport", post(instance_controller::stream_world_map_viewport))
        .route("/api/instances/:id/world-map/session/stop", post(instance_controller::stop_world_map_session))
        .route("/api/instances/:id/world-map/reset-world-seed", post(instance_controller::reset_world_seed))
        .route(
            "/api/instances/:id/modpacks/install",
            post(instance_controller::install_modpack),
        )
        .route(
            "/api/instances/:id/shaderpacks",
            get(instance_controller::list_shaderpacks),
        )
        .route(
            "/api/instances/:id/shaderpacks/upload",
            post(instance_controller::upload_shaderpack),
        )
        .route(
            "/api/instances/:id/shaderpacks/install",
            post(instance_controller::install_shaderpack),
        )
        .route(
            "/api/instances/:id/shaderpacks/:filename",
            delete(instance_controller::remove_shaderpack),
        )
        .route(
            "/api/instances/:id/resourcepacks",
            get(instance_controller::list_resourcepacks),
        )
        .route(
            "/api/instances/:id/resourcepacks/upload",
            post(instance_controller::upload_resourcepack),
        )
        .route(
            "/api/instances/:id/resourcepacks/install",
            post(instance_controller::install_resourcepack),
        )
        .route(
            "/api/instances/:id/resourcepacks/:filename",
            delete(instance_controller::remove_resourcepack),
        )
        .route(
            "/api/instances/:id/resourcepacks/server-pack",
            get(instance_controller::get_server_resourcepack)
                .post(instance_controller::set_server_resourcepack),
        )
        .route(
            "/api/instances/:id/backups",
            get(backup_controller::list_backups).post(backup_controller::create_backup),
        )
        .route(
            "/api/instances/:id/backups/retention",
            post(backup_controller::set_retention),
        )
        .route(
            "/api/instances/:id/backups/:backup_id/restore",
            post(backup_controller::restore_backup),
        )
        // File Manager & Editor API
        .route(
            "/api/instances/:id/files",
            get(file_controller::list_files),
        )
        .route(
            "/api/instances/:id/files/download",
            get(file_controller::download_file),
        )
        .route(
            "/api/instances/:id/files/content",
            get(file_controller::get_file_content).put(file_controller::save_file_content),
        )
        .route(
            "/api/instances/:id/files/create",
            post(file_controller::create_file_or_dir),
        )
        .route(
            "/api/instances/:id/files/delete",
            post(file_controller::delete_file),
        )
        .route(
            "/api/instances/:id/files/copy",
            post(file_controller::copy_file),
        )
        .route(
            "/api/instances/:id/files/move",
            post(file_controller::move_file),
        )
        .route(
            "/api/instances/:id/files/upload",
            post(file_controller::upload_file).layer(DefaultBodyLimit::disable()),
        )
        .route(
            "/api/instances/:id/files/sync-toggle",
            post(file_controller::toggle_config_sync),
        )
        // Branding API
        .route(
            "/api/instances/:id/branding",
            get(branding_controller::get_branding),
        )
        .route(
            "/api/instances/:id/branding/icon",
            post(branding_controller::upload_icon)
                .delete(branding_controller::delete_icon)
                .layer(DefaultBodyLimit::disable()),
        )
        .route(
            "/api/instances/:id/branding/banner",
            post(branding_controller::upload_banner)
                .delete(branding_controller::delete_banner)
                .layer(DefaultBodyLimit::disable()),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    // The console WebSocket authenticates with its first message (browsers
    // cannot set headers on the handshake, and a ?token= URL would leak into
    // logs), so it is deliberately NOT covered by the header-auth middleware.
    let console_router = Router::new()
        .route("/api/console", get(console_controller::console_ws))
        .route(
            "/api/instances/:id/console",
            get(console_controller::instance_console_ws),
        );

    // ----------------------------------------------------------------------
    // Client-facing legacy endpoints (public, outside /api)
    // ----------------------------------------------------------------------
    let client_routes = Router::new()
        .route("/status", get(config_routes::client_status))
        .route("/bom", get(bom_controller::get_bom))
        .route("/files/mods/:filename", get(mod_controller::download_mod))
        .route(
            "/files/configs/*path",
            get(file_controller::download_config),
        )
        .route(
            "/files/shaderpacks/:filename",
            get(pack_controller::download_shaderpack),
        )
        .route(
            "/files/resourcepacks/:filename",
            get(pack_controller::download_resourcepack),
        )
        .route(
            "/files/branding/icon",
            get(branding_controller::download_icon),
        )
        .route(
            "/files/branding/banner",
            get(branding_controller::download_banner),
        )
        // Path-based port routing: HTTPS reverse proxies cannot carry a port in
        // the Host header (e.g. https://domain.net), so instance ports are
        // encoded as the first path segment instead.
        .route("/:port/status", get(config_routes::client_status_by_port))
        .route("/:port/bom", get(bom_controller::get_bom_by_port))
        .route(
            "/:port/files/mods/:filename",
            get(mod_controller::download_mod_by_port),
        )
        .route(
            "/:port/files/configs/*path",
            get(file_controller::download_config_by_port),
        )
        .route(
            "/:port/files/shaderpacks/:filename",
            get(pack_controller::download_shaderpack_by_port),
        )
        .route(
            "/:port/files/resourcepacks/:filename",
            get(pack_controller::download_resourcepack_by_port),
        )
        .route(
            "/:port/files/branding/icon",
            get(branding_controller::download_icon_by_port),
        )
        .route(
            "/:port/files/branding/banner",
            get(branding_controller::download_banner_by_port),
        )
        .route(
            "/api/instances/:id/branding/icon",
            get(branding_controller::download_icon_by_port),
        )
        .route(
            "/api/instances/:id/branding/banner",
            get(branding_controller::download_banner_by_port),
        );

    #[cfg(feature = "cloud")]
    let internal_api = Router::new()
        .nest("/api/internal", crate::cloud::create_internal_router());
    #[cfg(not(feature = "cloud"))]
    let internal_api: Router<AppState> = Router::new();

    let is_cloud = state.config.get_config().cloud.is_enabled();

    let mut router = Router::new()
        .merge(public_api)
        .merge(protected_api)
        .merge(console_router)
        .merge(client_routes)
        .merge(internal_api);

    if !is_cloud {
        router = router
            .route("/", get(spa_index))
            .fallback(spa_fallback);
    } else {
        router = router.fallback(|| async {
            (
                axum::http::StatusCode::NOT_FOUND,
                axum::Json(serde_json::json!({
                    "error": "Not Found",
                    "daemon": "Zircon Cloud Node Daemon (Headless)"
                })),
            )
        });
    }

    router
        .layer(TraceLayer::new_for_http())
        .layer(DefaultBodyLimit::max(512 * 1024 * 1024))
        .with_state(state)
}

/// Serves the bundled admin SPA (`index.html`).
async fn spa_index() -> impl IntoResponse {
    spa_response("/index.html")
}

/// Lists available models from OpenRouter, OpenAI, Anthropic, or local Ollama.
async fn ai_list_models(
    axum::Json(payload): axum::Json<serde_json::Value>,
) -> Result<axum::Json<serde_json::Value>, ApiError> {
    let mut provider = payload["provider"]
        .as_str()
        .unwrap_or("openrouter")
        .trim()
        .to_ascii_lowercase();
    let api_key = payload["apiKey"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if api_key.as_deref().is_some_and(|k| k.starts_with("sk-or-")) && provider == "openai" {
        provider = "openrouter".to_string();
    }
    let custom_base = payload["baseUrl"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter(|s| !(provider == "openrouter" && s.contains("api.openai.com")))
        .map(|s| s.trim_end_matches('/').to_string());

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| ApiError::Internal(format!("HTTP client error: {e}")))?;

    let mut models: Vec<serde_json::Value> = Vec::new();
    match provider.as_str() {
        "openrouter" => {
            let base = custom_base.unwrap_or_else(|| "https://openrouter.ai/api/v1".to_string());
            let resp = client
                .get(format!("{base}/models"))
                .send()
                .await
                .map_err(|e| ApiError::BadGateway(format!("OpenRouter request failed: {e}")))?;
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| ApiError::BadGateway(format!("Invalid OpenRouter JSON: {e}")))?;
            models.push(serde_json::json!({
                "id": "openrouter/auto",
                "name": "OpenRouter Auto (Best Available)",
                "contextLength": null,
                "isFree": false,
                "promptPrice": null
            }));
            if let Some(arr) = val["data"].as_array() {
                for item in arr.iter().take(400) {
                    if let Some(id) = item["id"].as_str() {
                        let name = item["name"].as_str().unwrap_or(id);
                        let context_length = item["context_length"].as_u64();
                        let prompt_price = item["pricing"]["prompt"].as_str();
                        let completion_price = item["pricing"]["completion"].as_str();
                        let is_free = id.ends_with(":free")
                            || (prompt_price == Some("0") && completion_price == Some("0"));
                        models.push(serde_json::json!({
                            "id": id,
                            "name": name,
                            "contextLength": context_length,
                            "isFree": is_free,
                            "promptPrice": prompt_price
                        }));
                    }
                }
            }
        }
        "ollama" => {
            let base = custom_base.unwrap_or_else(|| "http://127.0.0.1:11434".to_string());
            let root = base.strip_suffix("/v1").unwrap_or(&base);
            let resp = client
                .get(format!("{root}/api/tags"))
                .send()
                .await
                .map_err(|e| ApiError::BadGateway(format!("Ollama unreachable: {e}")))?;
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| ApiError::BadGateway(format!("Invalid Ollama JSON: {e}")))?;
            if let Some(arr) = val["models"].as_array() {
                for item in arr {
                    if let Some(name) = item["name"].as_str() {
                        models.push(serde_json::json!({ "id": name, "name": name }));
                    }
                }
            }
        }
        "lmstudio" => {
            let base = custom_base.unwrap_or_else(|| "http://127.0.0.1:1234/v1".to_string());
            let resp = client
                .get(format!("{base}/models"))
                .send()
                .await
                .map_err(|e| ApiError::BadGateway(format!("LM Studio unreachable: {e}")))?;
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| ApiError::BadGateway(format!("Invalid LM Studio JSON: {e}")))?;
            if let Some(arr) = val["data"].as_array() {
                for item in arr {
                    if let Some(id) = item["id"].as_str() {
                        models.push(serde_json::json!({ "id": id, "name": id }));
                    }
                }
            }
        }
        _ => {
            let key = api_key.ok_or_else(|| ApiError::BadRequest("OpenAI API key required to list models".into()))?;
            let base = custom_base.unwrap_or_else(|| "https://api.openai.com/v1".to_string());
            let resp = client
                .get(format!("{base}/models"))
                .header("Authorization", format!("Bearer {key}"))
                .send()
                .await
                .map_err(|e| ApiError::BadGateway(format!("OpenAI request failed: {e}")))?;
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| ApiError::BadGateway(format!("Invalid OpenAI JSON: {e}")))?;
            if let Some(arr) = val["data"].as_array() {
                for item in arr {
                    if let Some(id) = item["id"].as_str() {
                        let lower = id.to_ascii_lowercase();
                        if (lower.starts_with("gpt-") || lower.starts_with("o1") || lower.starts_with("o3") || lower.starts_with("o4") || lower.contains("codex"))
                            && !lower.contains("realtime")
                            && !lower.contains("audio")
                            && !lower.contains("tts")
                        {
                            models.push(serde_json::json!({ "id": id, "name": id }));
                        }
                    }
                }
            }
        }
    }

    Ok(axum::Json(serde_json::json!({ "models": models })))
}

struct PreparedAiChat {
    provider: String,
    api_key: Option<String>,
    model: String,
    endpoint: String,
    tools: crate::ai::ZirconMcpTools,
    tool_defs: Vec<serde_json::Value>,
    messages: Vec<serde_json::Value>,
    approved_calls: Vec<(String, serde_json::Value)>,
}

fn is_call_approved(
    _approved: &[(String, serde_json::Value)],
    _name: &str,
    _args: &serde_json::Value,
) -> bool {
    // Explicitly approved calls are executed upfront before the model loop starts,
    // so new high-impact tool calls generated during the loop must always pause for approval.
    false
}

fn format_approval_summary(name: &str, args: &serde_json::Value) -> String {
    match name {
        "stop_server" => format!(
            "Stop server instance {}",
            args["instance_id"].as_str().unwrap_or("")
        ),
        "update_instance_versions" => format!(
            "Update {} to MC {} ({}{})",
            args["instance_id"].as_str().unwrap_or("instance"),
            args["minecraft_version"].as_str().unwrap_or("?"),
            args["mod_loader"].as_str().unwrap_or("?"),
            args["loader_version"]
                .as_str()
                .map(|v| format!(" {v}"))
                .unwrap_or_default()
        ),
        "send_console_command" => format!(
            "Run console command: {}",
            args["command"].as_str().unwrap_or("")
        ),
        "manage_ops" => format!(
            "{} player {}",
            args["action"].as_str().unwrap_or("op"),
            args["username"].as_str().unwrap_or("")
        ),
        "manage_whitelist" => format!(
            "Whitelist {}: {}",
            args["action"].as_str().unwrap_or("update"),
            args["username"].as_str().unwrap_or("")
        ),
        "update_server_properties" => "Update server.properties settings".to_string(),
        "rollback_last_change" => "Rollback last recorded mod/config change".to_string(),
        "install_mod" => format!(
            "Install Modrinth mod '{}' on {}",
            args["project_id"].as_str().unwrap_or("?"),
            args["instance_id"].as_str().unwrap_or("instance")
        ),
        "remove_mod" => format!(
            "Back up and remove {} mod(s) from {}",
            args["filenames"].as_array().map(|a| a.len()).unwrap_or(0),
            args["instance_id"].as_str().unwrap_or("instance")
        ),
        "update_mods_batch" => format!(
            "Back up old JARs and update {} mod(s) on {}{}",
            args["updates"].as_array().map(|a| a.len()).unwrap_or(0),
            args["instance_id"].as_str().unwrap_or("instance"),
            args["target_mc_version"]
                .as_str()
                .map(|v| format!(" to MC {v}"))
                .unwrap_or_default()
        ),
        "write_instance_file" => format!(
            "Write file {} on {}",
            args["relative_path"].as_str().unwrap_or("?"),
            args["instance_id"].as_str().unwrap_or("instance")
        ),
        "delete_instance_file" => format!(
            "Back up and delete {} on {}",
            args["relative_path"].as_str().unwrap_or("?"),
            args["instance_id"].as_str().unwrap_or("instance")
        ),
        _ => format!("Execute {name}"),
    }
}

fn prepare_ai_chat(
    state: &AppState,
    payload: &serde_json::Value,
) -> Result<PreparedAiChat, ApiError> {
    let mut provider = payload["provider"]
        .as_str()
        .unwrap_or("openrouter")
        .trim()
        .to_ascii_lowercase();
    let api_key = payload["apiKey"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if api_key.as_deref().is_some_and(|k| k.starts_with("sk-or-")) && provider == "openai" {
        provider = "openrouter".to_string();
    }
    let custom_base = payload["baseUrl"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter(|s| !(provider == "openrouter" && s.contains("api.openai.com")))
        .map(|s| s.trim_end_matches('/').to_string());
    let model = payload["model"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(match provider.as_str() {
            "openai" => "gpt-4o-mini",
            "lmstudio" => "local-model",
            "ollama" => "llama3.2",
            _ => "openrouter/auto",
        })
        .to_string();
    let instance_id = payload["instanceId"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let base_url = match provider.as_str() {
        "openai" => custom_base.unwrap_or_else(|| "https://api.openai.com/v1".to_string()),
        "lmstudio" => custom_base.unwrap_or_else(|| "http://127.0.0.1:1234/v1".to_string()),
        "ollama" => custom_base.unwrap_or_else(|| "http://127.0.0.1:11434/v1".to_string()),
        _ => custom_base.unwrap_or_else(|| "https://openrouter.ai/api/v1".to_string()),
    };

    if matches!(provider.as_str(), "openrouter" | "openai") && api_key.is_none() {
        return Err(ApiError::BadRequest(format!(
            "An API key is required for {provider}. Configure it in App Settings -> Zirky AI."
        )));
    }

    let tools = crate::ai::ZirconMcpTools::new(
        state.instances.clone(),
        state.mods.clone(),
        state.curseforge_api_key.clone(),
    );
    let tool_defs: Vec<serde_json::Value> = crate::ai::ZirconMcpTools::tool_definitions()
        .into_iter()
        .map(|t| {
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.input_schema,
                }
            })
        })
        .collect();

    let ctx_note = instance_id
        .map(|id| format!(" Currently selected server instanceId: '{id}'."))
        .unwrap_or_default();
    let mut messages = vec![serde_json::json!({
        "role": "system",
        "content": format!(
            "You are Zirky, an autonomous Minecraft Server Manager assistant inside Zircon. Zircon lets admins configure both Server-Side and Client-Side mods on an instance (each mod has a side: 'server', 'client', or 'both'): 'server'-only mods run strictly on the server, while any mods marked as 'client' or 'both' are included in the server's Bill of Materials manifest and automatically downloaded to players' local mods folders by Zircon Launcher when they join. For fast diagnostics, prefer `diagnose_instance` (one-shot config, crash, and mod summary) and `resolve_mod_updates` (batch SHA-1 Modrinth lookup instead of guessing slugs one by one). You can install, update, or remove mods (`install_mod`, `update_mods_batch`, `remove_mod`), change mod sides (`set_mod_side`), write/delete instance files (`write_instance_file`, `delete_instance_file`), and upgrade Minecraft/loader versions (`update_instance_versions`). High-impact write tools pause for user approval automatically. When you want the user to pick between distinct paths or fixes, call `present_options` with up to 4 clickable options instead of asking them to type a choice. CRITICAL: Work continuously and autonomously until the task is completely finished and verified. NEVER output a status update like 'Let me check...' or 'Disabling them now:' and stop without calling a tool — emit all needed tool calls directly, inspect their results, apply fixes, and verify before giving your final summary.{ctx_note}"
        )
    })];
    if let Some(arr) = payload["messages"].as_array() {
        for m in arr {
            if let (Some(role), Some(content)) = (m["role"].as_str(), m["content"].as_str()) {
                messages.push(serde_json::json!({ "role": role, "content": content }));
            }
        }
    }

    let mut approved_calls = Vec::new();
    if let Some(arr) = payload["approvedCalls"].as_array() {
        for item in arr {
            if let Some(tool) = item["tool"].as_str() {
                approved_calls.push((tool.to_string(), item["arguments"].clone()));
            }
        }
    }

    Ok(PreparedAiChat {
        provider,
        api_key,
        model,
        endpoint: format!("{base_url}/chat/completions"),
        tools,
        tool_defs,
        messages,
        approved_calls,
    })
}

/// Proxies Zirky AI chat to OpenRouter, OpenAI, LM Studio, or Ollama with an
/// autonomous MCP tool-calling loop (up to 4 iterations).
async fn ai_chat(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::Json(payload): axum::Json<serde_json::Value>,
) -> Result<axum::Json<serde_json::Value>, ApiError> {
    let mut ctx = prepare_ai_chat(&state, &payload)?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|e| ApiError::Internal(format!("HTTP client error: {e}")))?;

    let mut tool_events: Vec<serde_json::Value> = Vec::new();

    if !ctx.approved_calls.is_empty() {
        let mut synth_tool_calls = Vec::new();
        let mut synth_tool_results = Vec::new();
        for (idx, (tool_name, tool_args)) in ctx.approved_calls.iter().enumerate() {
            let call_id = format!("approved_call_{idx}");
            synth_tool_calls.push(serde_json::json!({
                "id": call_id,
                "type": "function",
                "function": {
                    "name": tool_name,
                    "arguments": serde_json::to_string(tool_args).unwrap_or_else(|_| "{}".to_string()),
                }
            }));
            let result = ctx
                .tools
                .execute_tool(crate::ai::McpToolCall {
                    name: tool_name.clone(),
                    arguments: tool_args.clone(),
                })
                .await;
            tool_events.push(serde_json::json!({
                "tool": tool_name,
                "success": result.success,
                "summary": if result.success { "Executed" } else { result.error.as_deref().unwrap_or("Failed") },
            }));
            let tool_json = serde_json::to_string(&result).unwrap_or_default();
            synth_tool_results.push(serde_json::json!({
                "role": "tool",
                "tool_call_id": call_id,
                "content": tool_json,
            }));
        }
        ctx.messages.push(serde_json::json!({
            "role": "assistant",
            "content": serde_json::Value::Null,
            "tool_calls": synth_tool_calls,
        }));
        ctx.messages.extend(synth_tool_results);
    }

    for _ in 0..16 {
        let mut req = client.post(&ctx.endpoint).json(&serde_json::json!({
            "model": ctx.model,
            "messages": ctx.messages,
            "tools": ctx.tool_defs,
        }));
        if let Some(ref key) = ctx.api_key {
            req = req.bearer_auth(key);
        }
        if ctx.provider == "openrouter" {
            req = req
                .header("HTTP-Referer", "https://zirconmc.net")
                .header("X-Title", "Zircon Server Manager");
        }

        let resp = req
            .send()
            .await
            .map_err(|e| ApiError::BadGateway(format!("AI provider request failed: {e}")))?;
        let status = resp.status();
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ApiError::BadGateway(format!("Invalid AI response JSON: {e}")))?;
        if !status.is_success() {
            let err_msg = body["error"]["message"]
                .as_str()
                .unwrap_or("AI provider returned an error");
            tracing::warn!(
                provider = %ctx.provider,
                endpoint = %ctx.endpoint,
                model = %ctx.model,
                status = %status,
                error = %err_msg,
                "Zirky AI upstream request failed"
            );
            return Err(ApiError::BadGateway(format!("{err_msg} (HTTP {status})")));
        }

        let msg = &body["choices"][0]["message"];
        if let Some(calls) = msg["tool_calls"].as_array().filter(|c| !c.is_empty()) {
            ctx.messages.push(msg.clone());
            for call in calls {
                let call_id = call["id"].as_str().unwrap_or("call_0");
                let name = call["function"]["name"].as_str().unwrap_or_default().to_string();
                let raw_args = call["function"]["arguments"].as_str().unwrap_or("{}");
                let arguments = serde_json::from_str::<serde_json::Value>(raw_args)
                    .unwrap_or_else(|_| serde_json::json!({}));

                let result = ctx
                    .tools
                    .execute_tool(crate::ai::McpToolCall {
                        name: name.clone(),
                        arguments,
                    })
                    .await;
                tool_events.push(serde_json::json!({
                    "tool": name,
                    "success": result.success,
                    "summary": if result.success { "Executed" } else { result.error.as_deref().unwrap_or("Failed") },
                }));
                let tool_text = serde_json::to_string(&result).unwrap_or_default();
                ctx.messages.push(serde_json::json!({
                    "role": "tool",
                    "tool_call_id": call_id,
                    "content": tool_text,
                }));
            }
            continue;
        }

        let reply = msg["content"]
            .as_str()
            .unwrap_or("Done.")
            .to_string();
        return Ok(axum::Json(serde_json::json!({
            "reply": reply,
            "toolEvents": tool_events,
        })));
    }

    Ok(axum::Json(serde_json::json!({
        "reply": "Reached tool-call limit while inspecting your server.",
        "toolEvents": tool_events,
    })))
}

/// Streams Zirky AI chat token-by-token over SSE, executing MCP tool calls between turns.
async fn ai_chat_stream(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::Json(payload): axum::Json<serde_json::Value>,
) -> Result<Sse<impl tokio_stream::Stream<Item = Result<Event, std::convert::Infallible>>>, ApiError> {
    let mut ctx = prepare_ai_chat(&state, &payload)?;
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| ApiError::Internal(format!("HTTP client error: {e}")))?;

    let (tx, rx) = tokio::sync::mpsc::channel::<Result<Event, std::convert::Infallible>>(64);

    tokio::spawn(async move {
        let send_err = |tx: &tokio::sync::mpsc::Sender<Result<Event, std::convert::Infallible>>, msg: String| {
            let tx = tx.clone();
            async move {
                let _ = tx
                    .send(Ok(Event::default()
                        .event("error")
                        .data(serde_json::json!({ "error": msg }).to_string())))
                    .await;
            }
        };

        let mut has_streamed_text = false;

        if !ctx.approved_calls.is_empty() {
            let mut synth_tool_calls = Vec::new();
            let mut synth_tool_results = Vec::new();
            for (idx, (tool_name, tool_args)) in ctx.approved_calls.iter().enumerate() {
                let call_id = format!("approved_call_{idx}");
                synth_tool_calls.push(serde_json::json!({
                    "id": call_id,
                    "type": "function",
                    "function": {
                        "name": tool_name,
                        "arguments": serde_json::to_string(tool_args).unwrap_or_else(|_| "{}".to_string()),
                    }
                }));
                let result = ctx
                    .tools
                    .execute_tool(crate::ai::McpToolCall {
                        name: tool_name.clone(),
                        arguments: tool_args.clone(),
                    })
                    .await;
                let ev_json = serde_json::json!({
                    "tool": tool_name,
                    "success": result.success,
                    "summary": if result.success { "Executed" } else { result.error.as_deref().unwrap_or("Failed") },
                });
                let _ = tx.send(Ok(Event::default().event("tool").data(ev_json.to_string()))).await;
                let tool_json = serde_json::to_string(&result).unwrap_or_default();
                synth_tool_results.push(serde_json::json!({
                    "role": "tool",
                    "tool_call_id": call_id,
                    "content": tool_json,
                }));
            }
            ctx.messages.push(serde_json::json!({
                "role": "assistant",
                "content": serde_json::Value::Null,
                "tool_calls": synth_tool_calls,
            }));
            ctx.messages.extend(synth_tool_results);
        }

        for turn in 0..17 {
            let allow_tools = turn < 16;
            let mut body_json = serde_json::json!({
                "model": ctx.model,
                "messages": ctx.messages,
                "stream": true,
            });
            if allow_tools {
                body_json["tools"] = serde_json::json!(ctx.tool_defs);
            }
            let mut req = client.post(&ctx.endpoint).json(&body_json);
            if let Some(ref key) = ctx.api_key {
                req = req.bearer_auth(key);
            }
            if ctx.provider == "openrouter" {
                req = req
                    .header("HTTP-Referer", "https://zirconmc.net")
                    .header("X-Title", "Zircon Server Manager");
            }

            let mut resp = match req.send().await {
                Ok(r) => r,
                Err(e) => {
                    send_err(&tx, format!("AI provider request failed: {e}")).await;
                    return;
                }
            };

            let status = resp.status();
            if !status.is_success() {
                let body_text = resp.text().await.unwrap_or_default();
                let parsed = serde_json::from_str::<serde_json::Value>(&body_text).ok();
                let err_msg = parsed
                    .as_ref()
                    .and_then(|v| v["error"]["message"].as_str())
                    .unwrap_or("AI provider returned an error");
                tracing::warn!(
                    provider = %ctx.provider,
                    endpoint = %ctx.endpoint,
                    model = %ctx.model,
                    status = %status,
                    error = %err_msg,
                    "Zirky AI streaming upstream request failed"
                );
                send_err(&tx, format!("{err_msg} (HTTP {status})")).await;
                return;
            }

            #[derive(Default)]
            struct AccCall {
                id: String,
                name: String,
                arguments: String,
            }
            let mut acc_calls: std::collections::BTreeMap<usize, AccCall> =
                std::collections::BTreeMap::new();
            let mut buffer = String::new();
            let mut turn_text = String::new();
            let mut turn_started_text = false;

            loop {
                match resp.chunk().await {
                    Ok(Some(bytes)) => {
                        buffer.push_str(&String::from_utf8_lossy(&bytes));
                        while let Some(pos) = buffer.find('\n') {
                            let line = buffer[..pos].trim_end_matches('\r').to_string();
                            buffer.drain(..=pos);
                            let Some(data) = line.strip_prefix("data:") else {
                                continue;
                            };
                            let data = data.trim();
                            if data == "[DONE]" || data.is_empty() {
                                continue;
                            }
                            let Ok(val) = serde_json::from_str::<serde_json::Value>(data) else {
                                continue;
                            };
                            let delta = &val["choices"][0]["delta"];
                            if let Some(reasoning) = delta["reasoning"]
                                .as_str()
                                .or_else(|| delta["reasoning_content"].as_str())
                                .filter(|s| !s.is_empty())
                            {
                                let _ = tx
                                    .send(Ok(Event::default()
                                        .event("thinking")
                                        .data(serde_json::json!({ "text": reasoning }).to_string())))
                                    .await;
                            }
                            if let Some(text) = delta["content"].as_str().filter(|s| !s.is_empty()) {
                                if !turn_started_text {
                                    turn_started_text = true;
                                    let _ = tx
                                        .send(Ok(Event::default()
                                            .event("phase")
                                            .data(serde_json::json!({ "phase": "output" }).to_string())))
                                        .await;
                                    if has_streamed_text {
                                        let _ = tx
                                            .send(Ok(Event::default()
                                                .event("token")
                                                .data(serde_json::json!({ "text": "\n\n" }).to_string())))
                                            .await;
                                    }
                                    has_streamed_text = true;
                                }
                                turn_text.push_str(text);
                                let _ = tx
                                    .send(Ok(Event::default()
                                        .event("token")
                                        .data(serde_json::json!({ "text": text }).to_string())))
                                    .await;
                            }
                            if let Some(tcs) = delta["tool_calls"].as_array() {
                                for tc in tcs {
                                    let idx = tc["index"].as_u64().unwrap_or(0) as usize;
                                    let entry = acc_calls.entry(idx).or_default();
                                    if let Some(id) = tc["id"].as_str() {
                                        entry.id.push_str(id);
                                    }
                                    if let Some(name) = tc["function"]["name"].as_str() {
                                        entry.name.push_str(name);
                                    }
                                    if let Some(args) = tc["function"]["arguments"].as_str() {
                                        entry.arguments.push_str(args);
                                    }
                                }
                            }
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        send_err(&tx, format!("Stream interrupted: {e}")).await;
                        return;
                    }
                }
            }

            if acc_calls.is_empty() || !allow_tools {
                let _ = tx.send(Ok(Event::default().event("done").data("{}"))).await;
                return;
            }

            let _ = tx
                .send(Ok(Event::default()
                    .event("phase")
                    .data(serde_json::json!({ "phase": "tools" }).to_string())))
                .await;

            let tool_calls_json: Vec<serde_json::Value> = acc_calls
                .values()
                .map(|c| {
                    serde_json::json!({
                        "id": if c.id.is_empty() { "call_0" } else { &c.id },
                        "type": "function",
                        "function": {
                            "name": c.name,
                            "arguments": if c.arguments.is_empty() { "{}" } else { &c.arguments },
                        }
                    })
                })
                .collect();
            ctx.messages.push(serde_json::json!({
                "role": "assistant",
                "content": if turn_text.is_empty() { serde_json::Value::Null } else { serde_json::json!(turn_text) },
                "tool_calls": tool_calls_json,
            }));

            for c in acc_calls.values() {
                let call_id = if c.id.is_empty() { "call_0" } else { c.id.as_str() };
                let arguments = serde_json::from_str::<serde_json::Value>(&c.arguments)
                    .unwrap_or_else(|_| serde_json::json!({}));

                if c.name == "present_options" {
                    let question = arguments["question"]
                        .as_str()
                        .unwrap_or("Choose an option:")
                        .to_string();
                    let options: Vec<serde_json::Value> = arguments["options"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .take(4)
                                .filter_map(|o| {
                                    let label = o["label"].as_str()?.trim();
                                    let value = o["value"].as_str().unwrap_or(label).trim();
                                    if label.is_empty() {
                                        None
                                    } else {
                                        Some(serde_json::json!({ "label": label, "value": value }))
                                    }
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let _ = tx
                        .send(Ok(Event::default()
                            .event("options")
                            .data(serde_json::json!({ "question": question, "options": options }).to_string())))
                        .await;
                    let _ = tx.send(Ok(Event::default().event("done").data("{}"))).await;
                    return;
                }

                if crate::ai::ZirconMcpTools::tool_requires_approval(&c.name)
                    && !is_call_approved(&ctx.approved_calls, &c.name, &arguments)
                {
                    let summary = format_approval_summary(&c.name, &arguments);
                    let _ = tx
                        .send(Ok(Event::default()
                            .event("approval")
                            .data(
                                serde_json::json!({
                                    "id": call_id,
                                    "tool": c.name,
                                    "summary": summary,
                                    "arguments": arguments,
                                })
                                .to_string(),
                            )))
                        .await;
                    let _ = tx.send(Ok(Event::default().event("done").data("{}"))).await;
                    return;
                }

                let result = ctx
                    .tools
                    .execute_tool(crate::ai::McpToolCall {
                        name: c.name.clone(),
                        arguments,
                    })
                    .await;
                let ev_json = serde_json::json!({
                    "tool": c.name,
                    "success": result.success,
                    "summary": if result.success { "Executed" } else { result.error.as_deref().unwrap_or("Failed") },
                });
                let _ = tx
                    .send(Ok(Event::default().event("tool").data(ev_json.to_string())))
                    .await;
                let tool_text = serde_json::to_string(&result).unwrap_or_default();
                ctx.messages.push(serde_json::json!({
                    "role": "tool",
                    "tool_call_id": call_id,
                    "content": tool_text,
                }));
            }
        }

        let _ = tx.send(Ok(Event::default().event("done").data("{}"))).await;
    });

    Ok(Sse::new(tokio_stream::wrappers::ReceiverStream::new(rx))
        .keep_alive(KeepAlive::default()))
}

fn sanitize_session_id(raw: &str) -> Option<String> {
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

fn zirky_sessions_dir(state: &AppState) -> std::path::PathBuf {
    state.config.data_dir.join("zirky").join("sessions")
}

/// Lists saved Zirky chat sessions from `<data_dir>/zirky/sessions/*.json`, newest first.
async fn ai_list_sessions(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<axum::Json<serde_json::Value>, ApiError> {
    let dir = zirky_sessions_dir(&state);
    if !dir.exists() {
        return Ok(axum::Json(serde_json::json!({ "sessions": [] })));
    }
    let mut sessions: Vec<serde_json::Value> = Vec::new();
    let entries = std::fs::read_dir(&dir)
        .map_err(|e| ApiError::Internal(format!("Failed to read sessions dir: {e}")))?;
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
    Ok(axum::Json(serde_json::json!({ "sessions": sessions })))
}

/// Persists a Zirky chat session JSON file to `<data_dir>/zirky/sessions/<id>.json`.
async fn ai_save_session(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::Json(mut payload): axum::Json<serde_json::Value>,
) -> Result<axum::Json<serde_json::Value>, ApiError> {
    let raw_id = payload["id"].as_str().unwrap_or("");
    let id = sanitize_session_id(raw_id)
        .ok_or_else(|| ApiError::BadRequest("Invalid session id".to_string()))?;
    payload["id"] = serde_json::json!(id);

    let dir = zirky_sessions_dir(&state);
    std::fs::create_dir_all(&dir)
        .map_err(|e| ApiError::Internal(format!("Failed to create sessions dir: {e}")))?;
    let path = dir.join(format!("{id}.json"));
    let serialized = serde_json::to_string_pretty(&payload)
        .map_err(|e| ApiError::Internal(format!("Failed to serialize session: {e}")))?;
    std::fs::write(&path, serialized)
        .map_err(|e| ApiError::Internal(format!("Failed to write session: {e}")))?;

    Ok(axum::Json(serde_json::json!({ "ok": true, "id": id })))
}

/// Deletes a saved Zirky chat session from disk.
async fn ai_delete_session(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::extract::Path(raw_id): axum::extract::Path<String>,
) -> Result<axum::Json<serde_json::Value>, ApiError> {
    let id = sanitize_session_id(&raw_id)
        .ok_or_else(|| ApiError::BadRequest("Invalid session id".to_string()))?;
    let path = zirky_sessions_dir(&state).join(format!("{id}.json"));
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    Ok(axum::Json(serde_json::json!({ "ok": true })))
}

/// Lists all available Zirky MCP tools and their JSON schemas.
async fn mcp_list_tools() -> impl IntoResponse {
    axum::Json(serde_json::json!({
        "tools": crate::ai::ZirconMcpTools::tool_definitions()
    }))
}

/// Executes an MCP tool call (supports both JSON-RPC 2.0 and direct `{ name, arguments }`).
async fn mcp_dispatch(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::Json(payload): axum::Json<serde_json::Value>,
) -> impl IntoResponse {
    let tools = crate::ai::ZirconMcpTools::new(
        state.instances.clone(),
        state.mods.clone(),
        state.curseforge_api_key.clone(),
    );

    if let Some(method) = payload.get("method").and_then(|v| v.as_str()) {
        let id = payload.get("id").cloned().unwrap_or(serde_json::Value::Null);
        match method {
            "tools/list" => {
                return axum::Json(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "tools": crate::ai::ZirconMcpTools::tool_definitions()
                    }
                }));
            }
            "tools/call" => {
                let params = payload.get("params").cloned().unwrap_or(serde_json::Value::Null);
                let name = params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let arguments = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or(serde_json::json!({}));
                let res = tools
                    .execute_tool(crate::ai::McpToolCall { name, arguments })
                    .await;
                return axum::Json(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": res
                }));
            }
            other => {
                return axum::Json(serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": {
                        "code": -32601,
                        "message": format!("Unknown JSON-RPC method: {other}")
                    }
                }));
            }
        }
    }

    match serde_json::from_value::<crate::ai::McpToolCall>(payload) {
        Ok(call) => axum::Json(serde_json::to_value(tools.execute_tool(call).await).unwrap_or_default()),
        Err(e) => axum::Json(serde_json::to_value(crate::ai::McpToolResult::err(format!("Invalid MCP payload: {e}"))).unwrap_or_default()),
    }
}

/// SPA fallback: serve the requested static asset when it exists (JS, CSS,
/// SVG, HTML), otherwise `index.html` for unknown non-API GETs (deep links).
/// API paths return 404.
async fn spa_fallback(
    axum::extract::State(state): axum::extract::State<AppState>,
    request: Request,
) -> impl IntoResponse {
    if request.method() == axum::http::Method::GET && !request.uri().path().starts_with("/api/") {
        let path = request.uri().path();
        // Serve real assets (js/css/svg/html) before falling back to the SPA
        // shell, so the browser never receives index.html for a script request.
        if static_file(path).is_some() {
            return spa_response(path).into_response();
        }
        // Public Share/Invite Web Landing Page for `GET /:slug`
        let trimmed = path.trim_matches('/');
        if !trimmed.is_empty() && !trimmed.contains('/') {
            let host = request
                .headers()
                .get(header::HOST)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("localhost:25565");
            if let Some(html) = config_routes::render_slug_invite_html(&state, trimmed, host) {
                return (
                    [
                        (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                        (header::CACHE_CONTROL, "no-cache, must-revalidate"),
                        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                        (header::REFERRER_POLICY, "no-referrer"),
                        (header::CONTENT_SECURITY_POLICY, SPA_CSP),
                    ],
                    html,
                )
                    .into_response();
            }
        }
        return spa_response("/index.html").into_response();
    }
    (StatusCode::NOT_FOUND, "Not found").into_response()
}

fn spa_response(path: &str) -> Response {
    match static_file(path) {
        Some((content_type, content)) => {
            let cache_control = if path.starts_with("/assets/") {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache, must-revalidate"
            };
            (
                [
                    (header::CONTENT_TYPE, content_type),
                    (header::CACHE_CONTROL, cache_control),
                    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                    (header::X_FRAME_OPTIONS, "DENY"),
                    (header::REFERRER_POLICY, "no-referrer"),
                    (header::CONTENT_SECURITY_POLICY, SPA_CSP),
                ],
                content,
            )
                .into_response()
        }
        None => (StatusCode::NOT_FOUND, "Not found").into_response(),
    }
}

/// Content-Security-Policy for the embedded SPA. The dashboard is fully
/// pre-compiled: Vue's runtime-only build is vendored locally, the template is
/// compiled to a render function at build time (no `unsafe-eval`), and the
/// Tailwind utilities are generated into `styles.css` at build time (no CDN
/// JIT, no `unsafe-inline` scripts). Only same-origin scripts may run; inline
/// styles remain allowed for Vue's dynamic style bindings.
const SPA_CSP: &str = "default-src 'self'; \
    script-src 'self'; \
    style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: blob: https:; \
    font-src 'self' data:; \
    connect-src 'self' ws: wss:; \
    frame-ancestors 'none'; \
    base-uri 'self'; \
    form-action 'self'; \
    object-src 'none'";

// Embedded static assets for the admin SPA (generated from `crates/zircon-server/ui/dist/`).
include!(concat!(env!("OUT_DIR"), "/embedded_web_assets.rs"));

/// Issues a JWT for `username` and registers the session so it can be revoked
/// server-side on sign-out or password change.
pub fn issue_token(state: &AppState, username: &str) -> String {
    let token = jwt::generate_token(username);
    if let Some(claims) = jwt::decode_claims(&token) {
        state.sessions.register(&claims.jti, username, claims.exp);
    }
    token
}

use super::config_routes;

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;

    async fn real_ip(peer: Option<IpAddr>, header: Option<&str>) -> IpAddr {
        let mut request = Request::builder()
            .uri("/")
            .body(Body::empty())
            .expect("request");
        if let Some(header) = header {
            request
                .headers_mut()
                .insert("x-zircon-real-ip", header.parse().expect("header value"));
        }
        if let Some(ip) = peer {
            request
                .extensions_mut()
                .insert(ConnectInfo(SocketAddr::new(ip, 12345)));
        }
        let (mut parts, _) = request.into_parts();
        RealIp::from_request_parts(&mut parts, &())
            .await
            .expect("infallible")
            .0
    }

    #[tokio::test]
    async fn trusts_x_real_ip_only_from_loopback_peers() {
        // The multiplexer path: loopback peer + real IP header -> header wins.
        let via_proxy = "203.0.113.7".parse::<IpAddr>().unwrap();
        assert_eq!(
            via_proxy,
            real_ip(Some("127.0.0.1".parse().unwrap()), Some("203.0.113.7")).await
        );
        assert_eq!(
            via_proxy,
            real_ip(Some("::1".parse().unwrap()), Some("203.0.113.7")).await
        );

        // A non-loopback peer (direct LAN client) is keyed by its real address;
        // a spoofed header is ignored.
        let lan = "192.168.1.50".parse::<IpAddr>().unwrap();
        assert_eq!(lan, real_ip(Some(lan), Some("203.0.113.7")).await);

        // Loopback peer without a header falls back to the peer address.
        assert_eq!(
            "127.0.0.1".parse::<IpAddr>().unwrap(),
            real_ip(Some("127.0.0.1".parse().unwrap()), None).await
        );

        // A malformed header is ignored.
        assert_eq!(
            "127.0.0.1".parse::<IpAddr>().unwrap(),
            real_ip(Some("127.0.0.1".parse().unwrap()), Some("not-an-ip")).await
        );

        // No peer information at all (e.g. unit-test oneshot requests) falls
        // back to loopback.
        assert_eq!(
            "127.0.0.1".parse::<IpAddr>().unwrap(),
            real_ip(None, None).await
        );
    }

    #[test]
    fn spa_csp_is_zero_eval_and_self_only() {
        // Phase 4 hardening: the dashboard is pre-compiled and self-hosted, so
        // the CSP must not allow any external origin, inline scripts, or
        // unsafe-eval — an XSS can no longer escalate to arbitrary code.
        assert!(
            !SPA_CSP.contains("unsafe-eval"),
            "CSP must not allow unsafe-eval: {SPA_CSP}"
        );
        // Inline styles stay allowed (Vue's style bindings); inline *scripts*
        // must not be. Check the script-src directive specifically.
        let script_src = SPA_CSP
            .split(';')
            .find(|d| d.trim_start().starts_with("script-src"))
            .expect("script-src directive");
        assert!(
            !script_src.contains("unsafe-inline"),
            "script-src must not allow inline scripts: {script_src}"
        );
        assert!(SPA_CSP.contains("script-src 'self'"), "CSP: {SPA_CSP}");
        assert!(
            !SPA_CSP.contains("https://") && !SPA_CSP.contains("http://"),
            "CSP must not whitelist external origins: {SPA_CSP}"
        );
        assert!(SPA_CSP.contains("object-src 'none'"), "CSP: {SPA_CSP}");
        assert!(SPA_CSP.contains("frame-ancestors 'none'"), "CSP: {SPA_CSP}");
    }

    #[test]
    fn spa_assets_are_self_contained() {
        // No CDN fetches may remain: the Vite-compiled page must load only
        // same-origin scripts and styles when ui/dist is built.
        if let Some((mime, bytes)) = static_file("/index.html") {
            assert!(mime.starts_with("text/html"));
            let index = std::str::from_utf8(bytes).expect("utf-8 index.html");
            assert!(
                !index.contains("https://"),
                "CDN script in index.html: {index}"
            );
            assert!(
                static_file("/zircon-icon.svg").is_some(),
                "zircon-icon.svg must be embedded"
            );
        }
    }

    #[test]
    fn approved_calls_never_auto_approve_subsequent_model_calls() {
        let approved = vec![(
            "update_mods_batch".to_string(),
            serde_json::json!({ "instance_id": "79ecd7e8", "updates": [1, 2] }),
        )];
        // Once executed upfront, any new call emitted by the LLM inside the loop
        // must pause for approval again (both same args and mutated args).
        assert!(!is_call_approved(
            &approved,
            "update_mods_batch",
            &serde_json::json!({ "instance_id": "79ecd7e8", "updates": [1, 2] })
        ));
        assert!(!is_call_approved(
            &approved,
            "update_mods_batch",
            &serde_json::json!({ "instance_id": "79ecd7e8", "updates": [99] })
        ));
        assert!(!is_call_approved(
            &approved,
            "delete_instance_file",
            &serde_json::json!({ "relative_path": "world/level.dat" })
        ));
    }

    #[test]
    fn approval_summary_formats_update_mods_batch() {
        let summary = format_approval_summary(
            "update_mods_batch",
            &serde_json::json!({
                "instance_id": "79ecd7e8",
                "target_mc_version": "26.3",
                "updates": ["a", "b", "c"]
            }),
        );
        assert_eq!(summary, "Back up old JARs and update 3 mod(s) on 79ecd7e8 to MC 26.3");
    }
}
