//! In-daemon Model Context Protocol (MCP) tool server for Zirky AI.
//!
//! Exposes read-only diagnostic tools and guarded remediation tools (with
//! `.bak` backups and rollback journals) over `/api/mcp` for both the local
//! Zirky AI orchestrator and external MCP-compatible agents.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zircon_core::api::modrinth::ModrinthApiClient;
use zircon_core::api::fetch_modrinth_rich_details;

use crate::instance::ServerInstanceManager;
use crate::services::mods::ModManagementService;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolCall {
    pub name: String,
    #[serde(default)]
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolResult {
    pub success: bool,
    pub content: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl McpToolResult {
    pub fn ok(content: Value) -> Self {
        Self {
            success: true,
            content,
            error: None,
        }
    }

    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            success: false,
            content: Value::Null,
            error: Some(msg.into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedCrashReport {
    pub category: String,
    pub exception_type: String,
    pub offending_mods: Vec<String>,
    pub summary: String,
    pub stack_trace_excerpt: String,
    pub crash_file: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RollbackEntry {
    timestamp_unix: u64,
    action: String,
    from: String,
    to: String,
}

pub struct ZirconMcpTools {
    instances: Arc<ServerInstanceManager>,
    #[allow(dead_code)]
    mods: Arc<ModManagementService>,
    #[allow(dead_code)]
    curseforge_api_key: String,
}

impl ZirconMcpTools {
    pub fn new(
        instances: Arc<ServerInstanceManager>,
        mods: Arc<ModManagementService>,
        curseforge_api_key: String,
    ) -> Self {
        Self {
            instances,
            mods,
            curseforge_api_key,
        }
    }

    /// Returns the JSON-Schema catalog of all 8 MCP tools.
    pub fn tool_definitions() -> Vec<McpToolDefinition> {
        vec![
            McpToolDefinition {
                name: "get_crash_summary".into(),
                description: "Reads the latest crash report or server log for an instance and extracts exception type, offending mod IDs, and stack trace excerpt.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": {
                        "instance_id": { "type": "string" }
                    }
                }),
            },
            McpToolDefinition {
                name: "list_instance_mods".into(),
                description: "Lists all enabled (.jar) and disabled (.jar.disabled) mod files for an instance.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": {
                        "instance_id": { "type": "string" }
                    }
                }),
            },
            McpToolDefinition {
                name: "query_modrinth_meta".into(),
                description: "Fetches rich Modrinth metadata and compatible versions for a project slug/ID.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["project_id"],
                    "properties": {
                        "project_id": { "type": "string" },
                        "mc_version": { "type": "string" },
                        "loader": { "type": "string" }
                    }
                }),
            },
            McpToolDefinition {
                name: "toggle_mod_status".into(),
                description: "Enables or disables a mod JAR (.jar <-> .jar.disabled) with rollback journaling.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "file_name", "enabled"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "file_name": { "type": "string" },
                        "enabled": { "type": "boolean" }
                    }
                }),
            },
            McpToolDefinition {
                name: "patch_config_file".into(),
                description: "Safely patches a server config file (creating a .bak backup first).".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "relative_path", "find", "replace"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "relative_path": { "type": "string" },
                        "find": { "type": "string" },
                        "replace": { "type": "string" },
                        "append_if_missing": { "type": "boolean" }
                    }
                }),
            },
            McpToolDefinition {
                name: "verify_server_boot".into(),
                description: "Starts (or checks) an instance and verifies whether it stays alive without crashing within timeout_secs.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "timeout_secs": { "type": "integer", "minimum": 5, "maximum": 90 }
                    }
                }),
            },
            McpToolDefinition {
                name: "search_mod_catalog".into(),
                description: "Searches Modrinth for mods matching a query, Minecraft version, and loader.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["query"],
                    "properties": {
                        "query": { "type": "string" },
                        "mc_version": { "type": "string" },
                        "loader": { "type": "string" },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 25 }
                    }
                }),
            },
            McpToolDefinition {
                name: "validate_mod_set".into(),
                description: "Checks a candidate list of Modrinth project IDs against an instance's Minecraft version and mod loader for missing dependencies or incompatibilities.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "project_ids"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "project_ids": { "type": "array", "items": { "type": "string" } }
                    }
                }),
            },
            McpToolDefinition {
                name: "list_instances".into(),
                description: "Lists all configured Minecraft server instances, their IDs, slugs, versions, loaders, and running status.".into(),
                input_schema: json!({ "type": "object", "properties": {} }),
            },
            McpToolDefinition {
                name: "get_server_status".into(),
                description: "Gets live running state, TPS, MSPT, player count, and online player names for an instance.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": { "instance_id": { "type": "string" } }
                }),
            },
            McpToolDefinition {
                name: "start_server".into(),
                description: "Starts a stopped or sleeping Minecraft server instance.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": { "instance_id": { "type": "string" } }
                }),
            },
            McpToolDefinition {
                name: "stop_server".into(),
                description: "Gracefully stops a running Minecraft server instance.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": { "instance_id": { "type": "string" } }
                }),
            },
            McpToolDefinition {
                name: "send_console_command".into(),
                description: "Sends a Minecraft server console command (e.g. 'say Hello', 'tps', 'save-all') to a running instance.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "command"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "command": { "type": "string" }
                    }
                }),
            },
            McpToolDefinition {
                name: "read_console_logs".into(),
                description: "Reads the last N lines of logs/latest.log for an instance.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "tail_lines": { "type": "integer", "minimum": 10, "maximum": 300 }
                    }
                }),
            },
            McpToolDefinition {
                name: "list_files".into(),
                description: "Lists files and subdirectories inside an instance directory (e.g. '' or 'config' or 'mods').".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "relative_path": { "type": "string" }
                    }
                }),
            },
            McpToolDefinition {
                name: "read_file_snippet".into(),
                description: "Reads a text/config file inside an instance directory (max 250 lines).".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "relative_path"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "relative_path": { "type": "string" },
                        "start_line": { "type": "integer", "minimum": 1 }
                    }
                }),
            },
            McpToolDefinition {
                name: "update_server_properties".into(),
                description: "Updates key=value entries in server.properties (creating a .bak backup first).".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "updates"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "updates": { "type": "object" }
                    }
                }),
            },
            McpToolDefinition {
                name: "clear_session_lock".into(),
                description: "Removes a stale world/session.lock file when the server is stopped.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": { "instance_id": { "type": "string" } }
                }),
            },
            McpToolDefinition {
                name: "rollback_last_change".into(),
                description: "Reverts the most recent guarded file/mod change recorded in zircon_mcp_rollback.json.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": { "instance_id": { "type": "string" } }
                }),
            },
            McpToolDefinition {
                name: "list_players".into(),
                description: "Lists online players, operators (ops.json), whitelist (whitelist.json), and banned players.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id"],
                    "properties": { "instance_id": { "type": "string" } }
                }),
            },
            McpToolDefinition {
                name: "manage_whitelist".into(),
                description: "Adds or removes a player from the instance whitelist (and runs live command if online).".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "action", "username"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "action": { "type": "string", "enum": ["add", "remove"] },
                        "username": { "type": "string" }
                    }
                }),
            },
            McpToolDefinition {
                name: "manage_ops".into(),
                description: "Grants (op) or revokes (deop) operator status for a player.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "action", "username"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "action": { "type": "string", "enum": ["op", "deop"] },
                        "username": { "type": "string" }
                    }
                }),
            },
            McpToolDefinition {
                name: "update_instance_versions".into(),
                description: "Updates an instance's Minecraft version, mod loader (fabric/neoforge/forge/quilt/vanilla), or mod loader version (e.g. upgrading Fabric Loader to 0.19.5+), clearing stale server JARs so the next boot installs the new version.".into(),
                input_schema: json!({
                    "type": "object",
                    "required": ["instance_id", "minecraft_version", "mod_loader"],
                    "properties": {
                        "instance_id": { "type": "string" },
                        "minecraft_version": { "type": "string" },
                        "mod_loader": { "type": "string", "enum": ["fabric", "neoforge", "forge", "quilt", "vanilla"] },
                        "loader_version": { "type": "string" }
                    }
                }),
            },
        ]
    }

    pub async fn execute_tool(&self, call: McpToolCall) -> McpToolResult {
        match call.name.as_str() {
            "get_crash_summary" => self.tool_get_crash_summary(&call.arguments),
            "list_instance_mods" => self.tool_list_instance_mods(&call.arguments),
            "query_modrinth_meta" => self.tool_query_modrinth_meta(&call.arguments).await,
            "toggle_mod_status" => self.tool_toggle_mod_status(&call.arguments),
            "patch_config_file" => self.tool_patch_config_file(&call.arguments),
            "verify_server_boot" => self.tool_verify_server_boot(&call.arguments).await,
            "search_mod_catalog" => self.tool_search_mod_catalog(&call.arguments).await,
            "validate_mod_set" => self.tool_validate_mod_set(&call.arguments).await,
            "list_instances" => self.tool_list_instances(),
            "get_server_status" => self.tool_get_server_status(&call.arguments),
            "start_server" => self.tool_start_server(&call.arguments).await,
            "stop_server" => self.tool_stop_server(&call.arguments).await,
            "send_console_command" => self.tool_send_console_command(&call.arguments).await,
            "read_console_logs" => self.tool_read_console_logs(&call.arguments),
            "list_files" => self.tool_list_files(&call.arguments),
            "read_file_snippet" => self.tool_read_file_snippet(&call.arguments),
            "update_server_properties" => self.tool_update_server_properties(&call.arguments),
            "clear_session_lock" => self.tool_clear_session_lock(&call.arguments),
            "rollback_last_change" => self.tool_rollback_last_change(&call.arguments),
            "list_players" => self.tool_list_players(&call.arguments),
            "manage_whitelist" => self.tool_manage_whitelist(&call.arguments).await,
            "manage_ops" => self.tool_manage_ops(&call.arguments).await,
            "update_instance_versions" => self.tool_update_instance_versions(&call.arguments).await,
            other => McpToolResult::err(format!("Unknown MCP tool: {other}")),
        }
    }

    fn resolve_instance_root(&self, instance_id: &str) -> Result<PathBuf, String> {
        if self.instances.get_instance(instance_id).is_err() {
            return Err(format!("Instance '{instance_id}' not found"));
        }
        Ok(self.instances.instance_dir(instance_id))
    }

    fn resolve_server_workdir(&self, instance_id: &str) -> Result<PathBuf, String> {
        let root = self.resolve_instance_root(instance_id)?;
        let server_sub = root.join("server");
        if server_sub.exists() {
            Ok(server_sub)
        } else {
            Ok(root)
        }
    }

    fn tool_get_crash_summary(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let root = match self.resolve_instance_root(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let workdir = if root.join("server").exists() {
            root.join("server")
        } else {
            root.clone()
        };

        let crash_dir = workdir.join("crash-reports");
        let mut latest_crash: Option<(PathBuf, String)> = None;
        if let Ok(entries) = fs::read_dir(&crash_dir) {
            let mut files: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|x| x.path()))
                .filter(|p| p.is_file())
                .collect();
            files.sort_by(|a, b| {
                let ma = fs::metadata(a).and_then(|m| m.modified()).ok();
                let mb = fs::metadata(b).and_then(|m| m.modified()).ok();
                mb.cmp(&ma)
            });
            if let Some(newest) = files.into_iter().next() {
                if let Ok(text) = fs::read_to_string(&newest) {
                    latest_crash = Some((newest, text));
                }
            }
        }

        let log_path = workdir.join("logs").join("latest.log");
        let log_text = fs::read_to_string(&log_path).unwrap_or_default();

        let (source_file, raw_text) = if let Some((path, text)) = latest_crash {
            (Some(path.file_name().unwrap_or_default().to_string_lossy().to_string()), text)
        } else if !log_text.is_empty() {
            (Some("logs/latest.log".to_string()), log_text)
        } else {
            return McpToolResult::ok(json!({
                "found": false,
                "message": "No crash-reports or logs/latest.log found for this instance."
            }));
        };

        let parsed = parse_crash_text(&raw_text, source_file);
        McpToolResult::ok(json!({
            "found": true,
            "report": parsed,
        }))
    }

    fn tool_list_instance_mods(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let root = match self.resolve_instance_root(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };

        let mut mods = Vec::new();
        for dir in [root.join("mods"), root.join("server").join("mods")] {
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_file() {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().to_string();
                    let enabled = if name.ends_with(".jar") {
                        true
                    } else if name.ends_with(".jar.disabled") {
                        false
                    } else {
                        continue;
                    };
                    let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    mods.push(json!({
                        "fileName": name,
                        "enabled": enabled,
                        "sizeBytes": size_bytes,
                        "directory": dir.file_name().unwrap_or_default().to_string_lossy(),
                    }));
                }
            }
        }
        mods.sort_by(|a, b| a["fileName"].as_str().cmp(&b["fileName"].as_str()));
        McpToolResult::ok(json!({
            "instanceId": instance_id,
            "count": mods.len(),
            "mods": mods,
        }))
    }

    async fn tool_query_modrinth_meta(&self, args: &Value) -> McpToolResult {
        let Some(project_id) = args.get("project_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: project_id");
        };
        let mc_version = args.get("mc_version").and_then(|v| v.as_str());
        let loader = args.get("loader").and_then(|v| v.as_str());

        let client = ModrinthApiClient::new();
        match fetch_modrinth_rich_details(&client, project_id, mc_version, loader).await {
            Ok(details) => {
                let versions = client
                    .list_project_versions(project_id, mc_version, loader)
                    .await
                    .unwrap_or_default();
                let latest_versions: Vec<Value> = versions
                    .into_iter()
                    .take(5)
                    .map(|v| {
                        json!({
                            "id": v.id,
                            "versionNumber": v.version_number,
                            "gameVersions": v.game_versions,
                            "loaders": v.loaders,
                            "dependencies": v.dependencies.len(),
                        })
                    })
                    .collect();
                McpToolResult::ok(json!({
                    "details": details,
                    "compatibleVersions": latest_versions,
                }))
            }
            Err(e) => McpToolResult::err(format!("Modrinth lookup failed for '{project_id}': {e}")),
        }
    }

    fn tool_toggle_mod_status(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(file_name) = args.get("file_name").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: file_name");
        };
        let Some(enabled) = args.get("enabled").and_then(|v| v.as_bool()) else {
            return McpToolResult::err("Missing required argument: enabled");
        };

        if !is_safe_single_filename(file_name) {
            return McpToolResult::err("Invalid mod file_name: path traversal is not allowed");
        }

        let root = match self.resolve_instance_root(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };

        let base_stem = file_name.strip_suffix(".disabled").unwrap_or(file_name);
        if !base_stem.ends_with(".jar") {
            return McpToolResult::err("Target file must be a .jar or .jar.disabled mod");
        }
        let enabled_name = base_stem.to_string();
        let disabled_name = format!("{base_stem}.disabled");

        let candidate_dirs = [root.join("server").join("mods"), root.join("mods")];
        let mut renamed_any = false;
        let mut matched_any = false;
        let mut final_name = if enabled { enabled_name.clone() } else { disabled_name.clone() };

        for dir in candidate_dirs {
            let enabled_path = dir.join(&enabled_name);
            let disabled_path = dir.join(&disabled_name);

            if enabled && disabled_path.exists() {
                if let Err(e) = fs::rename(&disabled_path, &enabled_path) {
                    return McpToolResult::err(format!("Failed to enable mod: {e}"));
                }
                append_rollback_entry(&root, "enable_mod", &disabled_path, &enabled_path);
                renamed_any = true;
                matched_any = true;
                final_name = enabled_name.clone();
            } else if !enabled && enabled_path.exists() {
                if let Err(e) = fs::rename(&enabled_path, &disabled_path) {
                    return McpToolResult::err(format!("Failed to disable mod: {e}"));
                }
                append_rollback_entry(&root, "disable_mod", &enabled_path, &disabled_path);
                renamed_any = true;
                matched_any = true;
                final_name = disabled_name.clone();
            } else if (enabled && enabled_path.exists()) || (!enabled && disabled_path.exists()) {
                matched_any = true;
            }
        }

        if renamed_any {
            return McpToolResult::ok(json!({
                "fileName": final_name,
                "enabled": enabled,
            }));
        }
        if matched_any {
            return McpToolResult::ok(json!({
                "fileName": final_name,
                "enabled": enabled,
                "unchanged": true,
            }));
        }

        McpToolResult::err(format!("Mod file '{file_name}' not found in instance"))
    }

    async fn tool_update_instance_versions(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(mc_version) = args.get("minecraft_version").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: minecraft_version");
        };
        let Some(mod_loader) = args.get("mod_loader").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: mod_loader");
        };
        let loader_version = args.get("loader_version").and_then(|v| v.as_str());

        match self
            .instances
            .update_instance_versions(
                instance_id,
                Some(mc_version),
                Some(mod_loader),
                loader_version,
                None,
            )
            .await
        {
            Ok(summary) => McpToolResult::ok(json!({
                "updated": true,
                "instanceId": instance_id,
                "minecraftVersion": mc_version,
                "modLoader": mod_loader,
                "loaderVersion": loader_version,
                "updatedModsCount": summary.updated_count,
                "incompatibleModsCount": summary.incompatible_count,
                "incompatibleMods": summary.incompatible_mods,
            })),
            Err(e) => McpToolResult::err(format!("Failed to update instance versions: {e}")),
        }
    }

    fn tool_patch_config_file(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(rel_path) = args.get("relative_path").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: relative_path");
        };
        let Some(find) = args.get("find").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: find");
        };
        let Some(replace) = args.get("replace").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: replace");
        };
        let append_if_missing = args
            .get("append_if_missing")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let target = match safe_join_relative(&workdir, rel_path) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        if !is_allowed_config_extension(&target) {
            return McpToolResult::err("Only config/text files (.toml, .json, .json5, .properties, .yml, .yaml, .cfg, .txt) may be patched");
        }
        if !target.exists() {
            return McpToolResult::err(format!("Config file not found: {rel_path}"));
        }

        let original = match fs::read_to_string(&target) {
            Ok(s) => s,
            Err(e) => return McpToolResult::err(format!("Failed to read {rel_path}: {e}")),
        };

        let updated = if original.contains(find) {
            original.replace(find, replace)
        } else if append_if_missing {
            let mut s = original.clone();
            if !s.ends_with('\n') && !s.is_empty() {
                s.push('\n');
            }
            s.push_str(replace);
            s.push('\n');
            s
        } else {
            return McpToolResult::err(format!("Pattern '{find}' not found in {rel_path}"));
        };

        let backup_path = PathBuf::from(format!("{}.bak", target.display()));
        if let Err(e) = fs::write(&backup_path, &original) {
            return McpToolResult::err(format!("Failed to write backup {}: {e}", backup_path.display()));
        }
        if let Err(e) = fs::write(&target, &updated) {
            return McpToolResult::err(format!("Failed to write patched file: {e}"));
        }

        append_rollback_entry(&workdir, "patch_config", &backup_path, &target);
        McpToolResult::ok(json!({
            "patched": rel_path,
            "backup": backup_path.file_name().unwrap_or_default().to_string_lossy(),
        }))
    }

    async fn tool_verify_server_boot(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let timeout_secs = args
            .get("timeout_secs")
            .and_then(|v| v.as_u64())
            .unwrap_or(20)
            .clamp(5, 90);

        if !self.instances.is_running(instance_id) {
            if let Err(e) = self.instances.start_instance(instance_id).await {
                return McpToolResult::err(format!("Failed to start instance: {e}"));
            }
        }

        let start = Instant::now();
        let deadline = Duration::from_secs(timeout_secs);
        tokio::time::sleep(Duration::from_secs(2)).await;

        while start.elapsed() < deadline {
            if !self.instances.is_running(instance_id) {
                return McpToolResult::ok(json!({
                    "booted": false,
                    "running": false,
                    "elapsedSecs": start.elapsed().as_secs(),
                    "message": "Server exited before the verification window elapsed.",
                }));
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }

        McpToolResult::ok(json!({
            "booted": true,
            "running": true,
            "elapsedSecs": start.elapsed().as_secs(),
            "message": "Server stayed online throughout the boot verification window.",
        }))
    }

    async fn tool_search_mod_catalog(&self, args: &Value) -> McpToolResult {
        let Some(query) = args.get("query").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: query");
        };
        let mc_version = args.get("mc_version").and_then(|v| v.as_str());
        let loader = args.get("loader").and_then(|v| v.as_str());
        let limit = args
            .get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(10)
            .clamp(1, 25) as u32;

        let client = ModrinthApiClient::new();
        match client
            .search_mods_with_type(query, mc_version, loader, Some("mod"))
            .await
        {
            Ok(hits_vec) => {
                let total_hits = hits_vec.len();
                let hits: Vec<Value> = hits_vec
                    .into_iter()
                    .take(limit as usize)
                    .map(|h| {
                        json!({
                            "projectId": h.project_id,
                            "slug": h.slug,
                            "title": h.title,
                            "description": h.description,
                            "downloads": h.downloads,
                            "iconUrl": h.icon_url,
                            "categories": h.categories,
                        })
                    })
                    .collect();
                McpToolResult::ok(json!({
                    "totalHits": total_hits,
                    "hits": hits,
                }))
            }
            Err(e) => McpToolResult::err(format!("Modrinth search failed: {e}")),
        }
    }

    async fn tool_validate_mod_set(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(ids) = args.get("project_ids").and_then(|v| v.as_array()) else {
            return McpToolResult::err("Missing required argument: project_ids");
        };
        let Ok(cfg) = self.instances.get_instance(instance_id) else {
            return McpToolResult::err(format!("Instance '{instance_id}' not found"));
        };

        let client = ModrinthApiClient::new();
        let mut results = Vec::new();
        for id_val in ids {
            let Some(pid) = id_val.as_str() else { continue };
            match client
                .list_project_versions(pid, Some(&cfg.minecraft_version), Some(&cfg.loader_type()))
                .await
            {
                Ok(versions) => {
                    let compatible = !versions.is_empty();
                    let required_deps: Vec<String> = versions
                        .first()
                        .map(|v| {
                            v.dependencies
                                .iter()
                                .filter(|d| d.dependency_type == "required")
                                .filter_map(|d| d.project_id.clone())
                                .collect()
                        })
                        .unwrap_or_default();
                    results.push(json!({
                        "projectId": pid,
                        "compatible": compatible,
                        "latestVersion": versions.first().map(|v| &v.version_number),
                        "requiredDependencies": required_deps,
                    }));
                }
                Err(e) => {
                    results.push(json!({
                        "projectId": pid,
                        "compatible": false,
                        "error": e.to_string(),
                    }));
                }
            }
        }

        McpToolResult::ok(json!({
            "instanceId": instance_id,
            "mcVersion": cfg.minecraft_version,
            "loader": cfg.loader_type(),
            "results": results,
        }))
    }

    fn tool_list_instances(&self) -> McpToolResult {
        let telemetry = self.instances.all_instances_telemetry();
        let items: Vec<Value> = self
            .instances
            .list_instances()
            .into_iter()
            .map(|cfg| {
                let t = telemetry.get(&cfg.id);
                json!({
                    "id": cfg.id,
                    "name": cfg.name,
                    "slug": cfg.slug,
                    "minecraftVersion": cfg.minecraft_version,
                    "loader": cfg.loader_type(),
                    "running": self.instances.is_running(&cfg.id),
                    "playerCount": t.map(|x| x.player_count).unwrap_or(0),
                    "tps": t.and_then(|x| x.tps),
                })
            })
            .collect();
        McpToolResult::ok(json!({ "instances": items }))
    }

    fn tool_get_server_status(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Ok(cfg) = self.instances.get_instance(instance_id) else {
            return McpToolResult::err(format!("Instance '{instance_id}' not found"));
        };
        let telemetry = self.instances.all_instances_telemetry();
        let t = telemetry.get(instance_id);
        let online_players = self.instances.get_online_players(instance_id);
        McpToolResult::ok(json!({
            "id": cfg.id,
            "name": cfg.name,
            "slug": cfg.slug,
            "minecraftVersion": cfg.minecraft_version,
            "loader": cfg.loader_type(),
            "running": self.instances.is_running(instance_id),
            "ready": self.instances.is_server_ready(instance_id),
            "tps": t.and_then(|x| x.tps),
            "mspt": t.and_then(|x| x.mspt),
            "onlinePlayers": online_players,
        }))
    }

    async fn tool_start_server(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        if self.instances.is_running(instance_id) {
            return McpToolResult::ok(json!({ "started": true, "alreadyRunning": true }));
        }
        match self.instances.start_instance(instance_id).await {
            Ok(()) => McpToolResult::ok(json!({ "started": true, "instanceId": instance_id })),
            Err(e) => McpToolResult::err(format!("Failed to start server: {e}")),
        }
    }

    async fn tool_stop_server(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        if self.instances.get_instance(instance_id).is_err() {
            return McpToolResult::err(format!("Instance '{instance_id}' not found"));
        }
        self.instances.stop_instance(instance_id).await;
        McpToolResult::ok(json!({ "stopped": true, "instanceId": instance_id }))
    }

    async fn tool_send_console_command(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(command) = args.get("command").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: command");
        };
        let Some(pm) = self.instances.get_process_manager(instance_id) else {
            return McpToolResult::err("Server is not currently running");
        };
        match pm.send_command(command).await {
            Ok(()) => McpToolResult::ok(json!({ "sent": command })),
            Err(e) => McpToolResult::err(format!("Failed to deliver command to server stdin: {e}")),
        }
    }

    fn tool_read_console_logs(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let tail = args
            .get("tail_lines")
            .and_then(|v| v.as_u64())
            .unwrap_or(80)
            .clamp(10, 300) as usize;
        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let log_path = workdir.join("logs").join("latest.log");
        let Ok(content) = fs::read_to_string(&log_path) else {
            return McpToolResult::ok(json!({ "lines": [], "message": "logs/latest.log not found" }));
        };
        let all_lines: Vec<&str> = content.lines().collect();
        let start = all_lines.len().saturating_sub(tail);
        McpToolResult::ok(json!({
            "totalLines": all_lines.len(),
            "lines": all_lines[start..],
        }))
    }

    fn tool_list_files(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let rel = args
            .get("relative_path")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let target = if rel.is_empty() {
            workdir
        } else {
            match safe_join_relative(&workdir, rel) {
                Ok(p) => p,
                Err(e) => return McpToolResult::err(e),
            }
        };
        let Ok(entries) = fs::read_dir(&target) else {
            return McpToolResult::err(format!("Directory not found: {rel}"));
        };
        let mut items = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let meta = entry.metadata().ok();
            items.push(json!({
                "name": name,
                "isDir": meta.as_ref().map(|m| m.is_dir()).unwrap_or(false),
                "sizeBytes": meta.as_ref().map(|m| m.len()).unwrap_or(0),
            }));
        }
        items.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        McpToolResult::ok(json!({ "path": rel, "entries": items }))
    }

    fn tool_read_file_snippet(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(rel) = args.get("relative_path").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: relative_path");
        };
        let start_line = args
            .get("start_line")
            .and_then(|v| v.as_u64())
            .unwrap_or(1)
            .max(1) as usize;
        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let target = match safe_join_relative(&workdir, rel) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        if !is_allowed_config_extension(&target) && !rel.ends_with(".log") {
            return McpToolResult::err("Only text/config/log files can be read via read_file_snippet");
        }
        let Ok(text) = fs::read_to_string(&target) else {
            return McpToolResult::err(format!("Could not read file: {rel}"));
        };
        let lines: Vec<String> = text
            .lines()
            .enumerate()
            .skip(start_line - 1)
            .take(200)
            .map(|(i, l)| format!("{}: {}", i + 1, l))
            .collect();
        McpToolResult::ok(json!({
            "path": rel,
            "startLine": start_line,
            "content": lines.join("\n"),
        }))
    }

    fn tool_update_server_properties(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(updates) = args.get("updates").and_then(|v| v.as_object()) else {
            return McpToolResult::err("Missing required object: updates");
        };
        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let props_path = workdir.join("server.properties");
        let original = fs::read_to_string(&props_path).unwrap_or_default();
        let backup_path = workdir.join("server.properties.bak");
        if props_path.exists() {
            let _ = fs::write(&backup_path, &original);
        }

        let mut lines: Vec<String> = original.lines().map(|l| l.to_string()).collect();
        let mut applied = Vec::new();
        for (k, v) in updates {
            let val_str = match v {
                Value::String(s) => s.clone(),
                Value::Bool(b) => b.to_string(),
                Value::Number(n) => n.to_string(),
                _ => continue,
            };
            let prefix = format!("{k}=");
            let new_line = format!("{k}={val_str}");
            if let Some(existing) = lines.iter_mut().find(|l| l.starts_with(&prefix)) {
                *existing = new_line;
            } else {
                lines.push(new_line);
            }
            applied.push(k.clone());
        }
        let output = format!("{}\n", lines.join("\n"));
        if let Err(e) = fs::write(&props_path, output) {
            return McpToolResult::err(format!("Failed writing server.properties: {e}"));
        }
        append_rollback_entry(&workdir, "update_server_properties", &backup_path, &props_path);
        McpToolResult::ok(json!({ "updatedKeys": applied }))
    }

    fn tool_clear_session_lock(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        if self.instances.is_running(instance_id) {
            return McpToolResult::err("Refusing to remove session.lock while server is running");
        }
        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let lock_path = workdir.join("world").join("session.lock");
        if !lock_path.exists() {
            return McpToolResult::ok(json!({ "removed": false, "message": "No session.lock present" }));
        }
        match fs::remove_file(&lock_path) {
            Ok(()) => McpToolResult::ok(json!({ "removed": true })),
            Err(e) => McpToolResult::err(format!("Failed removing session.lock: {e}")),
        }
    }

    fn tool_rollback_last_change(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let root = match self.resolve_instance_root(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        for base in [root.join("server"), root] {
            let journal_path = base.join("zircon_mcp_rollback.json");
            let Ok(raw) = fs::read_to_string(&journal_path) else { continue };
            let Ok(mut entries) = serde_json::from_str::<Vec<RollbackEntry>>(&raw) else { continue };
            let Some(last) = entries.pop() else { continue };
            let from_p = PathBuf::from(&last.from);
            let to_p = PathBuf::from(&last.to);
            let res = if last.action == "enable_mod" || last.action == "disable_mod" {
                fs::rename(&to_p, &from_p)
            } else {
                fs::copy(&from_p, &to_p).map(|_| ())
            };
            if let Err(e) = res {
                return McpToolResult::err(format!("Rollback failed ({}): {e}", last.action));
            }
            if let Ok(updated) = serde_json::to_string_pretty(&entries) {
                let _ = fs::write(&journal_path, updated);
            }
            return McpToolResult::ok(json!({ "rolledBack": last.action, "restored": last.from }));
        }
        McpToolResult::err("No rollback journal entries found")
    }

    fn tool_list_players(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let read_json_arr = |file: &str| -> Vec<Value> {
            fs::read_to_string(workdir.join(file))
                .ok()
                .and_then(|s| serde_json::from_str::<Vec<Value>>(&s).ok())
                .unwrap_or_default()
        };
        McpToolResult::ok(json!({
            "online": self.instances.get_online_players(instance_id),
            "ops": read_json_arr("ops.json"),
            "whitelist": read_json_arr("whitelist.json"),
            "bannedPlayers": read_json_arr("banned-players.json"),
        }))
    }

    async fn tool_manage_whitelist(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(action) = args.get("action").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: action");
        };
        let Some(username) = args.get("username").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: username");
        };
        if !is_safe_single_filename(username) {
            return McpToolResult::err("Invalid username");
        }
        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let path = workdir.join("whitelist.json");
        let mut list: Vec<Value> = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if action == "add" {
            if !list.iter().any(|x| x["name"].as_str() == Some(username)) {
                list.push(json!({ "uuid": uuid::Uuid::new_v4().to_string(), "name": username }));
            }
            if let Some(pm) = self.instances.get_process_manager(instance_id) {
                let _ = pm.send_command(&format!("whitelist add {username}")).await;
            }
        } else if action == "remove" {
            list.retain(|x| x["name"].as_str() != Some(username));
            if let Some(pm) = self.instances.get_process_manager(instance_id) {
                let _ = pm.send_command(&format!("whitelist remove {username}")).await;
            }
        } else {
            return McpToolResult::err("action must be 'add' or 'remove'");
        }
        let _ = fs::write(&path, serde_json::to_string_pretty(&list).unwrap_or_default());
        McpToolResult::ok(json!({ "action": action, "username": username, "count": list.len() }))
    }

    async fn tool_manage_ops(&self, args: &Value) -> McpToolResult {
        let Some(instance_id) = args.get("instance_id").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: instance_id");
        };
        let Some(action) = args.get("action").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: action");
        };
        let Some(username) = args.get("username").and_then(|v| v.as_str()) else {
            return McpToolResult::err("Missing required argument: username");
        };
        if !is_safe_single_filename(username) {
            return McpToolResult::err("Invalid username");
        }
        let workdir = match self.resolve_server_workdir(instance_id) {
            Ok(p) => p,
            Err(e) => return McpToolResult::err(e),
        };
        let path = workdir.join("ops.json");
        let mut list: Vec<Value> = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if action == "op" {
            if !list.iter().any(|x| x["name"].as_str() == Some(username)) {
                list.push(json!({ "uuid": uuid::Uuid::new_v4().to_string(), "name": username, "level": 4, "bypassesPlayerLimit": false }));
            }
            if let Some(pm) = self.instances.get_process_manager(instance_id) {
                let _ = pm.send_command(&format!("op {username}")).await;
            }
        } else if action == "deop" {
            list.retain(|x| x["name"].as_str() != Some(username));
            if let Some(pm) = self.instances.get_process_manager(instance_id) {
                let _ = pm.send_command(&format!("deop {username}")).await;
            }
        } else {
            return McpToolResult::err("action must be 'op' or 'deop'");
        }
        let _ = fs::write(&path, serde_json::to_string_pretty(&list).unwrap_or_default());
        McpToolResult::ok(json!({ "action": action, "username": username, "count": list.len() }))
    }
}

fn is_safe_single_filename(name: &str) -> bool {
    !name.is_empty()
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
}

fn safe_join_relative(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return Err("Absolute paths are not allowed".into());
    }
    for comp in rel_path.components() {
        match comp {
            Component::Normal(_) => {}
            _ => return Err("Path traversal or invalid path component is not allowed".into()),
        }
    }
    Ok(base.join(rel_path))
}

fn is_allowed_config_extension(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    matches!(
        ext.as_str(),
        "toml" | "json" | "json5" | "properties" | "yml" | "yaml" | "cfg" | "txt"
    )
}

fn append_rollback_entry(root: &Path, action: &str, from: &Path, to: &Path) {
    let journal_path = root.join("zircon_mcp_rollback.json");
    let mut entries: Vec<RollbackEntry> = fs::read_to_string(&journal_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    entries.push(RollbackEntry {
        timestamp_unix: ts,
        action: action.to_string(),
        from: from.to_string_lossy().to_string(),
        to: to.to_string_lossy().to_string(),
    });
    if let Ok(json_str) = serde_json::to_string_pretty(&entries) {
        let _ = fs::write(journal_path, json_str);
    }
}

pub fn parse_crash_text(raw: &str, crash_file: Option<String>) -> ParsedCrashReport {
    let exception_re = Regex::new(r"(?m)([a-zA-Z0-9_.$]+(?:Exception|Error)(?:: [^\r\n]+)?)").unwrap();
    let mod_re = Regex::new(r"(?i)(?:Mod ID:\s*'?([a-z0-9_-]+)'?|Suspected Mods?:\s*([^\r\n]+)|requires mod '([a-z0-9_-]+)')").unwrap();

    let exception_type = exception_re
        .find(raw)
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_else(|| "UnknownException".to_string());

    let mut offending_mods = Vec::new();
    for cap in mod_re.captures_iter(raw) {
        for idx in [1, 2, 3] {
            if let Some(m) = cap.get(idx) {
                let candidate = m.as_str().trim();
                if !candidate.is_empty() && !offending_mods.iter().any(|x| x == candidate) {
                    offending_mods.push(candidate.to_string());
                }
            }
        }
    }

    let lower = raw.to_ascii_lowercase();
    let category = if lower.contains("outofmemoryerror") || lower.contains("java heap space") {
        "OutOfMemory"
    } else if lower.contains("mixinapplyerror") || lower.contains("mixin") {
        "MixinFailure"
    } else if lower.contains("missing") && lower.contains("depend") {
        "MissingDependency"
    } else if lower.contains("unsupportedclassversionerror") {
        "JavaVersionMismatch"
    } else if lower.contains("invalid client") || lower.contains("client-side") {
        "ClientOnlyModOnServer"
    } else {
        "GenericCrashReport"
    }
    .to_string();

    let excerpt_lines: Vec<&str> = raw.lines().take(60).collect();
    let stack_trace_excerpt = excerpt_lines.join("\n");
    let summary = format!(
        "{category}: {exception_type}{}",
        if offending_mods.is_empty() {
            String::new()
        } else {
            format!(" (suspected: {})", offending_mods.join(", "))
        }
    );

    ParsedCrashReport {
        category,
        exception_type,
        offending_mods,
        summary,
        stack_trace_excerpt,
        crash_file,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::console::ConsoleStreamHandler;
    use crate::services::bom::BomService;
    use crate::test_util::temp_dir;

    fn make_tools(dir: &Path) -> (ZirconMcpTools, String) {
        let console = Arc::new(ConsoleStreamHandler::new());
        let instances = Arc::new(ServerInstanceManager::new(dir, console).unwrap());
        let cfg = instances
            .create_instance("McpTest", "1.21.1", "fabric", "0.16.0")
            .unwrap();
        let bom = Arc::new(BomService::new(dir.join("bom.json"), None));
        let mods = Arc::new(ModManagementService::new(bom, dir.to_path_buf(), ""));
        let tools = ZirconMcpTools::new(instances, mods, String::new());
        (tools, cfg.id)
    }

    #[tokio::test]
    async fn toggle_mod_status_creates_journal_and_blocks_traversal() {
        let dir = temp_dir("mcp-toggle");
        let (tools, id) = make_tools(&dir);
        let mod_path = dir.join("instances").join(&id).join("mods").join("sodium.jar");
        fs::write(&mod_path, b"jar-bytes").unwrap();

        let bad = tools
            .execute_tool(McpToolCall {
                name: "toggle_mod_status".into(),
                arguments: json!({
                    "instance_id": id,
                    "file_name": "../evil.jar",
                    "enabled": false
                }),
            })
            .await;
        assert!(!bad.success);

        let off = tools
            .execute_tool(McpToolCall {
                name: "toggle_mod_status".into(),
                arguments: json!({
                    "instance_id": id,
                    "file_name": "sodium.jar",
                    "enabled": false
                }),
            })
            .await;
        assert!(off.success, "{:?}", off.error);
        assert!(dir
            .join("instances")
            .join(&id)
            .join("mods")
            .join("sodium.jar.disabled")
            .exists());
        assert!(dir
            .join("instances")
            .join(&id)
            .join("zircon_mcp_rollback.json")
            .exists());
    }

    #[tokio::test]
    async fn patch_config_file_writes_bak_backup() {
        let dir = temp_dir("mcp-patch");
        let (tools, id) = make_tools(&dir);
        let props_path = dir
            .join("instances")
            .join(&id)
            .join("server")
            .join("server.properties");
        fs::write(&props_path, "max-players=20\nview-distance=10\n").unwrap();

        let res = tools
            .execute_tool(McpToolCall {
                name: "patch_config_file".into(),
                arguments: json!({
                    "instance_id": id,
                    "relative_path": "server.properties",
                    "find": "view-distance=10",
                    "replace": "view-distance=8"
                }),
            })
            .await;
        assert!(res.success, "{:?}", res.error);
        let updated = fs::read_to_string(&props_path).unwrap();
        assert!(updated.contains("view-distance=8"));
        assert!(dir
            .join("instances")
            .join(&id)
            .join("server")
            .join("server.properties.bak")
            .exists());
    }

    #[tokio::test]
    async fn get_crash_summary_parses_latest_crash_report() {
        let dir = temp_dir("mcp-crash");
        let (tools, id) = make_tools(&dir);
        let crash_dir = dir
            .join("instances")
            .join(&id)
            .join("server")
            .join("crash-reports");
        fs::create_dir_all(&crash_dir).unwrap();
        fs::write(
            crash_dir.join("crash-2026-12-14.txt"),
            "---- Minecraft Crash Report ----\norg.spongepowered.asm.mixin.transformer.throwables.MixinApplyError: Mixin failed\nSuspected Mods: lithium\n",
        )
        .unwrap();

        let res = tools
            .execute_tool(McpToolCall {
                name: "get_crash_summary".into(),
                arguments: json!({ "instance_id": id }),
            })
            .await;
        assert!(res.success);
        assert_eq!(res.content["found"], true);
        assert_eq!(res.content["report"]["category"], "MixinFailure");
        assert_eq!(res.content["report"]["offendingMods"][0], "lithium");
    }
}
