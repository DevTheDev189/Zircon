//! Single-use invite token registry for multi-user provisioning (`invites.json`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};

use super::auth_service::UserRole;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserInvite {
    pub token: String,
    pub role: UserRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_instances: Option<Vec<String>>,
    pub created_by: String,
    pub created_at: i64,
    pub expires_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used_at: Option<i64>,
}

impl UserInvite {
    pub fn is_expired(&self, now: i64) -> bool {
        self.expires_at <= now
    }

    pub fn is_available(&self, now: i64) -> bool {
        self.used_by.is_none() && !self.is_expired(now)
    }
}

pub struct InviteRegistry {
    invites_file: PathBuf,
    invites: Mutex<BTreeMap<String, UserInvite>>,
}

impl InviteRegistry {
    pub fn initialize(data_dir: &Path) -> std::io::Result<Self> {
        let invites_file = data_dir.join("invites.json");
        let invites = if invites_file.is_file() {
            let raw = fs::read_to_string(&invites_file)?;
            serde_json::from_str::<BTreeMap<String, UserInvite>>(&raw).unwrap_or_default()
        } else {
            BTreeMap::new()
        };
        Ok(Self {
            invites_file,
            invites: Mutex::new(invites),
        })
    }

    pub fn create_invite(
        &self,
        created_by: &str,
        role: UserRole,
        allowed_instances: Option<Vec<String>>,
        ttl_hours: i64,
    ) -> Result<UserInvite, String> {
        let mut raw_bytes = [0u8; 18];
        OsRng.fill_bytes(&mut raw_bytes);
        let token = hex::encode(raw_bytes);
        let now = chrono::Utc::now().timestamp();
        let ttl_secs = ttl_hours.clamp(1, 24 * 30) * 3600;
        let invite = UserInvite {
            token: token.clone(),
            role,
            allowed_instances: allowed_instances.map(|list| {
                list.into_iter()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }),
            created_by: created_by.to_string(),
            created_at: now,
            expires_at: now + ttl_secs,
            used_by: None,
            used_at: None,
        };
        self.invites.lock().unwrap().insert(token, invite.clone());
        self.save().map_err(|e| e.to_string())?;
        Ok(invite)
    }

    pub fn get_invite(&self, token: &str) -> Option<UserInvite> {
        self.invites.lock().unwrap().get(token.trim()).cloned()
    }

    pub fn list_invites(&self) -> Vec<UserInvite> {
        let mut list: Vec<UserInvite> = self.invites.lock().unwrap().values().cloned().collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list
    }

    pub fn mark_used(&self, token: &str, username: &str) -> Result<(), String> {
        let mut invites = self.invites.lock().unwrap();
        let invite = invites
            .get_mut(token.trim())
            .ok_or_else(|| "Invite token not found".to_string())?;
        if invite.used_by.is_some() {
            return Err("Invite has already been used".to_string());
        }
        invite.used_by = Some(username.to_string());
        invite.used_at = Some(chrono::Utc::now().timestamp());
        drop(invites);
        self.save().map_err(|e| e.to_string())
    }

    pub fn revoke_invite(&self, token: &str) -> Result<bool, String> {
        let removed = self.invites.lock().unwrap().remove(token.trim()).is_some();
        if removed {
            self.save().map_err(|e| e.to_string())?;
        }
        Ok(removed)
    }

    fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.invites_file.parent() {
            fs::create_dir_all(parent)?;
        }
        let invites = self.invites.lock().unwrap();
        let json = serde_json::to_string_pretty(&*invites).map_err(std::io::Error::other)?;
        fs::write(&self.invites_file, json)
    }
}
