//! Admin auth endpoints with TOTP 2FA, HttpOnly session cookies, per-user rate
//! limiting and audit logging.
//!
//! Port of the auth routes in `com.mcmanager.server.web.JavalinApp`.

use std::net::IpAddr;

use axum::extract::{Path, State};
use axum::Json;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::Deserialize;
use totp_rs::{Algorithm, Secret, TOTP};

use crate::auth::auth_service::UserRole;
use crate::web::app::{issue_token, ApiError, AppState, RealIp};
use crate::web::auth::CurrentUser;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    #[serde(default, alias = "totpCode")]
    pub totp_code: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordRequest {
    pub username: String,
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileUpdateRequest {
    pub current_username: String,
    pub new_username: Option<String>,
    pub current_password: String,
    pub new_password: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotpEnableRequest {
    pub code: String,
}

/// Rate-limit key. Buckets are per `real client IP + username`. The real IP is
/// forwarded by the TCP multiplexer (`X-Real-IP`; trusted only from loopback),
/// so a brute-forcer spraying failed attempts against `admin` from one address
/// can only lock out that address — never the administrator's own. Unknown-
/// username probes still get an IP-scoped bucket.
fn limiter_key(username: &str, ip: IpAddr) -> String {
    let u = username.trim().to_lowercase();
    if !u.is_empty() {
        format!("ip:{ip}:user:{u}")
    } else {
        format!("ip:{ip}:user:unknown")
    }
}

fn rate_limited(state: &AppState, key: &str) -> Result<(), ApiError> {
    match state.login_limiter.check(key) {
        Ok(()) => Ok(()),
        Err(retry_after) => Err(ApiError::TooManyRequests(format!(
            "Too many login attempts. Retry in {retry_after}s."
        ))),
    }
}

/// Builds the HttpOnly, SameSite=Strict, Secure session cookie carrying `token`.
fn session_cookie(token: String) -> Cookie<'static> {
    let mut cookie = Cookie::new("zircon_session", token);
    cookie.set_http_only(true);
    cookie.set_same_site(SameSite::Strict);
    cookie.set_secure(true);
    cookie.set_path("/");
    cookie
}

/// POST /api/auth/login
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    ip: RealIp,
    Json(body): Json<LoginRequest>,
) -> Result<(CookieJar, Json<serde_json::Value>), ApiError> {
    let key = limiter_key(&body.username, ip.0);
    rate_limited(&state, &key)?;

    if !state.auth.authenticate(&body.username, &body.password) {
        state
            .audit
            .log(&body.username, "LOGIN_FAILED", "Invalid credentials");
        return Err(ApiError::Unauthorized(
            "Invalid username or password".to_string(),
        ));
    }

    let user = state
        .auth
        .get_user(&body.username)
        .ok_or_else(|| ApiError::Unauthorized("User record not found".to_string()))?;

    // TOTP 2FA: when enabled, a valid code is mandatory even with the right
    // password.
    if user.totp_enabled {
        let code = body.totp_code.as_deref().unwrap_or("");
        if !user.verify_totp(code) {
            state
                .audit
                .log(&body.username, "LOGIN_FAILED", "Invalid TOTP code");
            return Err(ApiError::Unauthorized(
                "Invalid TOTP two-factor code".to_string(),
            ));
        }
    }

    state.login_limiter.reset(&key);
    let token = issue_token(&state, &body.username);
    state.audit.log(
        &body.username,
        "LOGIN_SUCCESS",
        "Authenticated successfully",
    );

    let updated_jar = jar.add(session_cookie(token.clone()));
    Ok((
        updated_jar,
        Json(serde_json::json!({
            "token": token,
            "username": user.username,
            "role": user.role,
            "allowedInstances": user.allowed_instances,
            "totpEnabled": user.totp_enabled,
            "mustChangePassword": user.must_change_password,
        })),
    ))
}

/// POST /api/auth/logout — revokes the presented session server-side and clears
/// the session cookie so the browser doesn't keep replaying a dead token.
pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
    user: CurrentUser,
) -> Result<(CookieJar, Json<serde_json::Value>), ApiError> {
    state.sessions.revoke(&user.jti, &user.username, user.exp);
    state
        .audit
        .log(&user.username, "LOGOUT", "Session terminated");
    let updated_jar = jar.remove(Cookie::from("zircon_session"));
    Ok((updated_jar, Json(serde_json::json!({ "ok": true }))))
}

/// GET /api/auth/me — current user profile (username + icon + 2FA state).
pub async fn me(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<Json<serde_json::Value>, ApiError> {
    let profile = state
        .auth
        .get_user(&user.username)
        .ok_or_else(|| ApiError::NotFound("User not found".to_string()))?;
    Ok(Json(serde_json::json!({
        "username": profile.username,
        "icon": profile.icon,
        "totpEnabled": profile.totp_enabled,
        "role": profile.role,
        "allowedInstances": profile.allowed_instances,
        "mustChangePassword": profile.must_change_password,
    })))
}

/// POST /api/auth/2fa/setup — generates a new TOTP secret + QR URI. The secret
/// is stored but not yet enforced until `enable` confirms a live code.
pub async fn setup_2fa(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<Json<serde_json::Value>, ApiError> {
    let secret = Secret::generate_secret();
    let secret_encoded = secret.to_encoded().to_string();
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret.to_bytes().unwrap(),
        Some("Zircon Server".to_string()),
        user.username.clone(),
    )
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let url = totp.get_url();
    state
        .auth
        .set_totp(&user.username, Some(secret_encoded.clone()), false)
        .map_err(ApiError::Internal)?;

    Ok(Json(serde_json::json!({
        "secret": secret_encoded,
        "qrUrl": url
    })))
}

/// POST /api/auth/2fa/enable — verifies a code against the pending secret and
/// only then activates 2FA for the account.
pub async fn enable_2fa(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(body): Json<TotpEnableRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let profile = state
        .auth
        .get_user(&user.username)
        .ok_or_else(|| ApiError::NotFound("User not found".to_string()))?;

    let Some(secret) = &profile.totp_secret else {
        return Err(ApiError::BadRequest(
            "2FA not initialized. Run setup first.".to_string(),
        ));
    };

    let Ok(secret_bytes) = Secret::Encoded(secret.clone()).to_bytes() else {
        return Err(ApiError::Internal("Invalid secret format".to_string()));
    };

    let Ok(totp) = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret_bytes,
        Some("Zircon Server".to_string()),
        user.username.clone(),
    ) else {
        return Err(ApiError::Internal("Failed to build TOTP".to_string()));
    };

    if !totp.check_current(&body.code).unwrap_or(false) {
        return Err(ApiError::Unauthorized(
            "Invalid confirmation code".to_string(),
        ));
    }

    state
        .auth
        .set_totp(&user.username, Some(secret.clone()), true)
        .map_err(ApiError::Internal)?;
    state.audit.log(
        &user.username,
        "2FA_ENABLED",
        "Two-factor authentication activated",
    );

    Ok(Json(serde_json::json!({ "ok": true, "totpEnabled": true })))
}

/// POST /api/auth/2fa/disable
pub async fn disable_2fa(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<Json<serde_json::Value>, ApiError> {
    state
        .auth
        .set_totp(&user.username, None, false)
        .map_err(ApiError::Internal)?;
    state.audit.log(
        &user.username,
        "2FA_DISABLED",
        "Two-factor authentication disabled",
    );
    Ok(Json(
        serde_json::json!({ "ok": true, "totpEnabled": false }),
    ))
}

/// POST /api/auth/change-password — a successful change revokes every existing
/// session (including the caller's) and mints a fresh token + cookie. The
/// target account is taken from the authenticated JWT subject, never from the
/// request body, so an authenticated user cannot act on another account.
pub async fn change_password(
    State(state): State<AppState>,
    jar: CookieJar,
    user: CurrentUser,
    ip: RealIp,
    Json(body): Json<ChangePasswordRequest>,
) -> Result<(CookieJar, Json<serde_json::Value>), ApiError> {
    if body.username.trim() != user.username {
        return Err(ApiError::Unauthorized(
            "Cannot change credentials for another user account.".to_string(),
        ));
    }
    if body.current_password.is_empty() || body.new_password.is_empty() {
        return Err(ApiError::BadRequest("All fields are required".to_string()));
    }
    let key = limiter_key(&user.username, ip.0);
    rate_limited(&state, &key)?;

    match state
        .auth
        .change_password(&user.username, &body.current_password, &body.new_password)
    {
        Ok(true) => {
            state.login_limiter.reset(&key);
            state.sessions.revoke_user(&user.username);
            state.audit.log(
                &user.username,
                "PASSWORD_CHANGED",
                "Password successfully changed; all existing sessions revoked",
            );
            let token = issue_token(&state, &user.username);
            Ok((
                jar.add(session_cookie(token.clone())),
                Json(serde_json::json!({ "ok": true, "token": token })),
            ))
        }
        Ok(false) => Err(ApiError::Unauthorized(
            "Invalid current password".to_string(),
        )),
        Err(e) => Err(ApiError::BadRequest(e)),
    }
}

/// POST /api/auth/profile — atomic profile update (rename / change password /
/// change icon). The target account is bound to the authenticated JWT subject:
/// the body's `currentUsername` must match, so one admin cannot modify another
/// admin's account. Changing the password revokes every session and mints a
/// fresh token (returned so the UI keeps working).
pub async fn profile(
    State(state): State<AppState>,
    jar: CookieJar,
    user: CurrentUser,
    Json(body): Json<ProfileUpdateRequest>,
) -> Result<(CookieJar, Json<serde_json::Value>), ApiError> {
    if body.current_username.trim() != user.username {
        return Err(ApiError::Unauthorized(
            "Cannot modify profile data for another user account.".to_string(),
        ));
    }
    if body.current_password.is_empty() {
        return Err(ApiError::BadRequest(
            "Current password is required".to_string(),
        ));
    }
    match state.auth.update_profile(
        &user.username,
        body.new_username.as_deref(),
        &body.current_password,
        body.new_password.as_deref(),
        body.icon.as_deref(),
    ) {
        Ok(true) => {
            let mut jar = jar;
            let mut response = serde_json::json!({ "ok": true });
            let target = body
                .new_username
                .as_deref()
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .unwrap_or(&user.username);

            state.audit.log(
                &user.username,
                "PROFILE_UPDATED",
                &format!("Target profile updated: {target}"),
            );

            if body.new_password.as_deref().is_some_and(|p| !p.is_empty()) {
                state.sessions.revoke_user(target);
                let token = issue_token(&state, target);
                jar = jar.add(session_cookie(token.clone()));
                response["token"] = serde_json::json!(token);
            }
            Ok((jar, Json(response)))
        }
        Ok(false) => Err(ApiError::Unauthorized("Invalid credentials".to_string())),
        Err(e) => Err(ApiError::BadRequest(e)),
    }
}

fn require_owner(state: &AppState, user: &CurrentUser) -> Result<(), ApiError> {
    let profile = state
        .auth
        .get_user(&user.username)
        .ok_or_else(|| ApiError::Unauthorized("Account not found".to_string()))?;
    if !profile.role.is_owner() {
        return Err(ApiError::Forbidden(
            "Owner role is required to manage users and invites.".to_string(),
        ));
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub role: UserRole,
    #[serde(default)]
    pub allowed_instances: Option<Vec<String>>,
    #[serde(default)]
    pub must_change_password: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserRequest {
    pub role: Option<UserRole>,
    pub allowed_instances: Option<Option<Vec<String>>>,
    pub disabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInviteRequest {
    #[serde(default)]
    pub role: UserRole,
    #[serde(default)]
    pub allowed_instances: Option<Vec<String>>,
    #[serde(default = "default_invite_ttl")]
    pub ttl_hours: i64,
}

fn default_invite_ttl() -> i64 {
    24
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptInviteRequest {
    pub username: String,
    pub password: String,
}

fn user_summary(p: &crate::auth::auth_service::UserProfile) -> serde_json::Value {
    serde_json::json!({
        "username": p.username,
        "icon": p.icon,
        "role": p.role,
        "allowedInstances": p.allowed_instances,
        "totpEnabled": p.totp_enabled,
        "disabled": p.disabled,
        "mustChangePassword": p.must_change_password,
        "createdAt": p.created_at,
    })
}

/// GET /api/users — lists all user profiles (Owner only).
pub async fn list_users(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<Json<serde_json::Value>, ApiError> {
    require_owner(&state, &user)?;
    let users: Vec<serde_json::Value> = state.auth.list_users().iter().map(user_summary).collect();
    Ok(Json(serde_json::json!({ "users": users })))
}

/// POST /api/users — directly creates a user account (Owner only).
pub async fn create_user(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(body): Json<CreateUserRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    require_owner(&state, &user)?;
    let created = state
        .auth
        .create_user(
            &body.username,
            &body.password,
            body.role,
            body.allowed_instances,
            body.must_change_password.unwrap_or(true),
        )
        .map_err(ApiError::BadRequest)?;
    state.audit.log(
        &user.username,
        "USER_CREATED",
        &format!("Created user '{}' with role {:?}", created.username, created.role),
    );
    Ok(Json(serde_json::json!({ "user": user_summary(&created) })))
}

/// PATCH /api/users/:username — updates role, instance scope, or disabled flag (Owner only).
pub async fn update_user(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(target): Path<String>,
    Json(body): Json<UpdateUserRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    require_owner(&state, &user)?;
    let updated = state
        .auth
        .update_user_access(&target, body.role, body.allowed_instances, body.disabled)
        .map_err(ApiError::BadRequest)?;
    state.sessions.revoke_user(&target);
    state.audit.log(
        &user.username,
        "USER_UPDATED",
        &format!(
            "Updated user '{}': role={:?}, disabled={}",
            updated.username, updated.role, updated.disabled
        ),
    );
    Ok(Json(serde_json::json!({ "user": user_summary(&updated) })))
}

/// DELETE /api/users/:username — removes a user account and revokes sessions (Owner only).
pub async fn delete_user(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(target): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    require_owner(&state, &user)?;
    if target == user.username {
        return Err(ApiError::BadRequest(
            "You cannot delete your own currently signed-in account.".to_string(),
        ));
    }
    state
        .auth
        .delete_user(&target)
        .map_err(ApiError::BadRequest)?;
    state.sessions.revoke_user(&target);
    state.audit.log(
        &user.username,
        "USER_DELETED",
        &format!("Deleted user '{target}'"),
    );
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// GET /api/users/invites — lists pending and redeemed invites (Owner only).
pub async fn list_invites(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<Json<serde_json::Value>, ApiError> {
    require_owner(&state, &user)?;
    Ok(Json(serde_json::json!({
        "invites": state.invites.list_invites(),
    })))
}

/// POST /api/users/invites — creates a single-use expiring invite link (Owner only).
pub async fn create_invite(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(body): Json<CreateInviteRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    require_owner(&state, &user)?;
    let invite = state
        .invites
        .create_invite(
            &user.username,
            body.role,
            body.allowed_instances,
            body.ttl_hours,
        )
        .map_err(ApiError::BadRequest)?;
    state.audit.log(
        &user.username,
        "INVITE_CREATED",
        &format!("Created {:?} invite expiring at {}", invite.role, invite.expires_at),
    );
    Ok(Json(serde_json::json!({ "invite": invite })))
}

/// DELETE /api/users/invites/:token — revokes an invite (Owner only).
pub async fn revoke_invite(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(token): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    require_owner(&state, &user)?;
    let removed = state
        .invites
        .revoke_invite(&token)
        .map_err(ApiError::Internal)?;
    if !removed {
        return Err(ApiError::NotFound("Invite not found".to_string()));
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

/// GET /api/auth/invite/:token — public metadata for an invite link.
pub async fn get_invite_info(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let invite = state
        .invites
        .get_invite(&token)
        .ok_or_else(|| ApiError::NotFound("Invite link not found or revoked.".to_string()))?;
    let now = chrono::Utc::now().timestamp();
    if invite.used_by.is_some() {
        return Err(ApiError::Conflict("This invite link has already been used.".to_string()));
    }
    if invite.is_expired(now) {
        return Err(ApiError::BadRequest("This invite link has expired.".to_string()));
    }
    Ok(Json(serde_json::json!({
        "valid": true,
        "role": invite.role,
        "allowedInstances": invite.allowed_instances,
        "expiresAt": invite.expires_at,
    })))
}

/// POST /api/auth/invite/:token/accept — redeems an invite to create a new account and sign in.
pub async fn accept_invite(
    State(state): State<AppState>,
    jar: CookieJar,
    Path(token): Path<String>,
    Json(body): Json<AcceptInviteRequest>,
) -> Result<(CookieJar, Json<serde_json::Value>), ApiError> {
    let invite = state
        .invites
        .get_invite(&token)
        .ok_or_else(|| ApiError::NotFound("Invite link not found or revoked.".to_string()))?;
    let now = chrono::Utc::now().timestamp();
    if invite.used_by.is_some() {
        return Err(ApiError::Conflict("This invite link has already been used.".to_string()));
    }
    if invite.is_expired(now) {
        return Err(ApiError::BadRequest("This invite link has expired.".to_string()));
    }

    let created = state
        .auth
        .create_user(
            &body.username,
            &body.password,
            invite.role,
            invite.allowed_instances.clone(),
            false,
        )
        .map_err(ApiError::BadRequest)?;

    state
        .invites
        .mark_used(&token, &created.username)
        .map_err(ApiError::Internal)?;

    let jwt = issue_token(&state, &created.username);
    state.audit.log(
        &created.username,
        "INVITE_ACCEPTED",
        &format!("Joined via invite with role {:?}", created.role),
    );
    let updated_jar = jar.add(session_cookie(jwt.clone()));
    Ok((
        updated_jar,
        Json(serde_json::json!({
            "token": jwt,
            "username": created.username,
            "role": created.role,
            "allowedInstances": created.allowed_instances,
            "totpEnabled": created.totp_enabled,
        })),
    ))
}
