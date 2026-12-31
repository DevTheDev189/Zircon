//! Agentic Zirky Chat engine with tool calling across launcher settings and
//! remote Zircon Server MCP tools.

use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{AiProvider, ZirkyAiConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyChatContext {
    pub app: Option<String>,
    pub active_view: Option<String>,
    pub instance_id: Option<String>,
    pub instance_name: Option<String>,
    pub server_url: Option<String>,
    pub server_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyToolEvent {
    pub tool: String,
    pub success: bool,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyUiAction {
    pub kind: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyOptionItem {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyOptionsPrompt {
    pub question: String,
    pub options: Vec<ZirkyOptionItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyPendingApproval {
    pub id: String,
    pub tool: String,
    pub summary: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyApprovedCall {
    pub tool: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZirkyChatResponse {
    pub reply: String,
    pub tool_events: Vec<ZirkyToolEvent>,
    pub ui_actions: Vec<ZirkyUiAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_options: Option<ZirkyOptionsPrompt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_approval: Option<ZirkyPendingApproval>,
}

#[derive(Debug, Clone)]
pub struct ToolSchema {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

pub type LocalToolExecutor<'a> = Box<
    dyn FnMut(
            String,
            Value,
        ) -> Pin<Box<dyn Future<Output = Option<(bool, Value, Option<ZirkyUiAction>)>> + Send + 'a>>
        + Send
        + 'a,
>;

pub fn launcher_tool_schemas() -> Vec<ToolSchema> {
    vec![
        ToolSchema {
            name: "get_launcher_settings".into(),
            description: "Reads current Zircon Launcher theme, memory, GPU, and accessibility settings.".into(),
            input_schema: json!({ "type": "object", "properties": {} }),
        },
        ToolSchema {
            name: "get_system_specs".into(),
            description: "Reads host total RAM (GB) and CPU core count.".into(),
            input_schema: json!({ "type": "object", "properties": {} }),
        },
        ToolSchema {
            name: "set_theme_appearance".into(),
            description: "Changes Zircon Launcher's visual theme, background preset, button style, or glass effect live.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "theme": {
                        "type": "string",
                        "enum": ["zircon-cyan", "amethyst-purple", "emerald-green", "redstone-crimson", "blaze-amber", "diamond-blue", "obsidian-slate"]
                    },
                    "bgTheme": {
                        "type": "string",
                        "enum": ["deep-void", "oled-black", "abyssal-navy", "carbon-slate", "royal-obsidian", "emerald-shadow"]
                    },
                    "buttonStyle": { "type": "string", "enum": ["rounded", "pill", "sharp"] },
                    "glassEffect": { "type": "string", "enum": ["standard", "frosted", "solid"] }
                }
            }),
        },
        ToolSchema {
            name: "set_accessibility_options".into(),
            description: "Updates UI scale, reduceMotion, highContrast, fontFamily, or colorblindBadges.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "uiScale": { "type": "number", "minimum": 1.0, "maximum": 1.4 },
                    "reduceMotion": { "type": "boolean" },
                    "highContrast": { "type": "boolean" },
                    "fontFamily": { "type": "string", "enum": ["default", "open-dyslexic", "lexend"] },
                    "colorblindBadges": { "type": "boolean" }
                }
            }),
        },
        ToolSchema {
            name: "tune_jvm_and_memory".into(),
            description: "Updates allocated Minecraft RAM (GB, 2-16) and optional custom JVM flags.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "memoryGb": { "type": "integer", "minimum": 2, "maximum": 16 },
                    "customJvmArgs": { "type": "string" }
                }
            }),
        },
        ToolSchema {
            name: "list_offline_instances".into(),
            description: "Lists all local singleplayer/offline Minecraft instances with ID, name, MC version, loader, and mod count.".into(),
            input_schema: json!({ "type": "object", "properties": {} }),
        },
        ToolSchema {
            name: "get_offline_instance_details".into(),
            description: "Gets full configuration details for a specific offline instance.".into(),
            input_schema: json!({
                "type": "object",
                "properties": { "instance_id": { "type": "string" } },
                "required": ["instance_id"]
            }),
        },
        ToolSchema {
            name: "create_offline_instance".into(),
            description: "Creates a new local offline/singleplayer Minecraft instance.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "mc_version": { "type": "string" },
                    "loader_type": { "type": "string", "enum": ["vanilla", "fabric", "forge", "neoforge", "quilt"] },
                    "loader_version": { "type": "string" }
                },
                "required": ["name", "mc_version", "loader_type"]
            }),
        },
        ToolSchema {
            name: "update_offline_instance".into(),
            description: "Updates an offline instance's name, Minecraft version, loader type/version, or Java args.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "name": { "type": "string" },
                    "mc_version": { "type": "string" },
                    "loader_type": { "type": "string" },
                    "loader_version": { "type": "string" },
                    "java_args": { "type": "string" }
                },
                "required": ["instance_id"]
            }),
        },
        ToolSchema {
            name: "list_offline_mods".into(),
            description: "Lists all enabled and disabled mods in an offline instance's mods folder.".into(),
            input_schema: json!({
                "type": "object",
                "properties": { "instance_id": { "type": "string" } },
                "required": ["instance_id"]
            }),
        },
        ToolSchema {
            name: "search_offline_modrinth".into(),
            description: "Searches Modrinth for mods compatible with an offline instance's Minecraft version and mod loader.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "query": { "type": "string" }
                },
                "required": ["instance_id", "query"]
            }),
        },
        ToolSchema {
            name: "install_offline_mod".into(),
            description: "Downloads and installs a Modrinth mod into an offline instance's mods folder.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "project_id": { "type": "string" },
                    "version_id": { "type": "string" }
                },
                "required": ["instance_id", "project_id"]
            }),
        },
        ToolSchema {
            name: "toggle_offline_mod".into(),
            description: "Enables or disables a mod in an offline instance (renaming .jar <-> .jar.disabled).".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "filename": { "type": "string" },
                    "enabled": { "type": "boolean" }
                },
                "required": ["instance_id", "filename", "enabled"]
            }),
        },
        ToolSchema {
            name: "remove_offline_mod".into(),
            description: "Removes a mod JAR from an offline instance's mods folder.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "filename": { "type": "string" }
                },
                "required": ["instance_id", "filename"]
            }),
        },
        ToolSchema {
            name: "read_offline_crash_logs".into(),
            description: "Reads the newest crash report and latest.log tail for an offline instance to diagnose launch errors.".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "lines": { "type": "integer", "minimum": 10, "maximum": 250 }
                },
                "required": ["instance_id"]
            }),
        },
        ToolSchema {
            name: "list_offline_files".into(),
            description: "Lists files and folders inside an offline instance directory (e.g. config, logs, saves).".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "subpath": { "type": "string" }
                },
                "required": ["instance_id"]
            }),
        },
        ToolSchema {
            name: "read_offline_file".into(),
            description: "Reads a text or config file inside an offline instance (e.g. options.txt, config/sodium-options.json).".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "path": { "type": "string" }
                },
                "required": ["instance_id", "path"]
            }),
        },
        ToolSchema {
            name: "write_offline_file".into(),
            description: "Writes or updates a text/config file inside an offline instance (sandboxed to the instance directory).".into(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "instance_id": { "type": "string" },
                    "path": { "type": "string" },
                    "content": { "type": "string" }
                },
                "required": ["instance_id", "path", "content"]
            }),
        },
        ToolSchema {
            name: "launch_offline_instance".into(),
            description: "Launches an offline/singleplayer Minecraft instance in Zircon Launcher.".into(),
            input_schema: json!({
                "type": "object",
                "properties": { "instance_id": { "type": "string" } },
                "required": ["instance_id"]
            }),
        },
        ToolSchema {
            name: "present_options".into(),
            description: "Presents up to 4 clickable choice buttons to the user in the Zirky UI when you need them to choose between distinct next steps or fixes.".into(),
            input_schema: json!({
                "type": "object",
                "required": ["question", "options"],
                "properties": {
                    "question": { "type": "string" },
                    "options": {
                        "type": "array",
                        "minItems": 1,
                        "maxItems": 4,
                        "items": {
                            "type": "object",
                            "required": ["label", "value"],
                            "properties": {
                                "label": { "type": "string" },
                                "value": { "type": "string" }
                            }
                        }
                    }
                }
            }),
        },
    ]
}

pub fn launcher_tool_requires_approval(name: &str) -> bool {
    matches!(
        name,
        "update_offline_instance"
            | "remove_offline_mod"
            | "write_offline_file"
            | "launch_offline_instance"
    )
}

pub async fn run_zirky_chat(
    cfg: &ZirkyAiConfig,
    messages: &[ZirkyChatMessage],
    context: &ZirkyChatContext,
    approved_calls: &[ZirkyApprovedCall],
    mut exec_local: LocalToolExecutor<'_>,
) -> Result<ZirkyChatResponse, String> {
    let provider = AiProvider::from_str_lossy(&cfg.provider);
    let api_key = cfg
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if provider.requires_api_key() && api_key.is_none() {
        return Err(format!(
            "No auth configured for {}. Sign in or add an API key in Settings -> Zirky AI.",
            provider.as_str()
        ));
    }

    let model = cfg
        .model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| provider.default_model());
    let base_url = cfg
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| provider.default_base_url())
        .trim_end_matches('/');

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    let mut tools = launcher_tool_schemas();
    let server_mcp = match (
        context.server_url.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        context.server_token.as_deref().map(str::trim).filter(|s| !s.is_empty()),
    ) {
        (Some(url), Some(tok)) => Some((url.trim_end_matches('/').to_string(), tok.to_string())),
        _ => None,
    };

    if let Some((ref srv_url, ref srv_tok)) = server_mcp {
        if let Ok(resp) = client
            .get(format!("{srv_url}/api/mcp/tools"))
            .header("Authorization", format!("Bearer {srv_tok}"))
            .send()
            .await
        {
            if let Ok(val) = resp.json::<Value>().await {
                if let Some(arr) = val["tools"].as_array() {
                    for t in arr {
                        if let (Some(name), Some(desc)) =
                            (t["name"].as_str(), t["description"].as_str())
                        {
                            tools.push(ToolSchema {
                                name: name.to_string(),
                                description: desc.to_string(),
                                input_schema: t["inputSchema"].clone(),
                            });
                        }
                    }
                }
            }
        }
    }

    let system_prompt = build_system_prompt(context);
    let mut tool_events = Vec::new();
    let mut ui_actions = Vec::new();

    // OpenAI-compatible tool-calling loop (OpenRouter, OpenAI, LM Studio, Ollama)
    let mut oai_msgs: Vec<Value> = vec![json!({ "role": "system", "content": system_prompt })];
    for m in messages {
        if m.role == "user" || m.role == "assistant" {
            oai_msgs.push(json!({ "role": m.role, "content": m.content }));
        }
    }

    // Execute explicitly approved calls immediately before calling the model,
    // so the model sees the real tool result and cannot loop on re-approval.
    if !approved_calls.is_empty() {
        let mut synth_tool_calls = Vec::new();
        let mut synth_tool_results = Vec::new();
        for (idx, approved) in approved_calls.iter().enumerate() {
            let call_id = format!("approved_call_{idx}");
            synth_tool_calls.push(json!({
                "id": call_id,
                "type": "function",
                "function": {
                    "name": approved.tool,
                    "arguments": serde_json::to_string(&approved.arguments).unwrap_or_else(|_| "{}".to_string()),
                }
            }));
            let (ok, output) = execute_any_tool(
                &client,
                &approved.tool,
                approved.arguments.clone(),
                &mut exec_local,
                &server_mcp,
                &mut ui_actions,
            )
            .await;
            tool_events.push(ZirkyToolEvent {
                tool: approved.tool.clone(),
                success: ok,
                summary: summarize_value(&output),
            });
            synth_tool_results.push(json!({
                "role": "tool",
                "tool_call_id": call_id,
                "content": serde_json::to_string(&output).unwrap_or_default(),
            }));
        }
        oai_msgs.push(json!({
            "role": "assistant",
            "content": Value::Null,
            "tool_calls": synth_tool_calls,
        }));
        oai_msgs.extend(synth_tool_results);
    }
    let oai_tools: Vec<Value> = tools
        .iter()
        .map(|t| {
            json!({
                "type": "function",
                "function": {
                    "name": t.name,
                    "description": t.description,
                    "parameters": t.input_schema,
                }
            })
        })
        .collect();

    for _step in 0..16 {
        let mut body = json!({
            "model": model,
            "temperature": 0.25,
            "messages": oai_msgs,
        });
        if !oai_tools.is_empty() {
            body["tools"] = json!(oai_tools);
        }

        let mut req = client
            .post(format!("{base_url}/chat/completions"))
            .header("content-type", "application/json");
        if let Some(key) = api_key {
            req = req.header("Authorization", format!("Bearer {key}"));
        }
        if provider == AiProvider::OpenRouter {
            req = req
                .header("HTTP-Referer", "https://zircon.local")
                .header("X-Title", "Zircon");
        }

        let resp = req
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("{} request failed: {e}", provider.as_str()))?;
        let status = resp.status();
        let val: Value = resp
            .json()
            .await
            .map_err(|e| format!("Invalid {} JSON: {e}", provider.as_str()))?;
        if !status.is_success() {
            return Err(format!("{} error ({status}): {val}", provider.as_str()));
        }

        let msg = &val["choices"][0]["message"];
        let tool_calls = msg["tool_calls"].as_array().cloned().unwrap_or_default();
        if tool_calls.is_empty() {
            let reply = msg["content"].as_str().unwrap_or("").to_string();
            return Ok(ZirkyChatResponse {
                reply,
                tool_events,
                ui_actions,
                pending_options: None,
                pending_approval: None,
            });
        }

        oai_msgs.push(msg.clone());
        for tc in tool_calls {
            let id = tc["id"].as_str().unwrap_or_default().to_string();
            let name = tc["function"]["name"].as_str().unwrap_or_default().to_string();
            let args_str = tc["function"]["arguments"].as_str().unwrap_or("{}");
            let args: Value = serde_json::from_str(args_str).unwrap_or_else(|_| json!({}));

            if name == "present_options" {
                let question = args["question"]
                    .as_str()
                    .unwrap_or("Choose an option:")
                    .to_string();
                let options: Vec<ZirkyOptionItem> = args["options"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .take(4)
                            .filter_map(|o| {
                                let label = o["label"].as_str()?.trim().to_string();
                                let value = o["value"].as_str().unwrap_or(&label).trim().to_string();
                                if label.is_empty() {
                                    None
                                } else {
                                    Some(ZirkyOptionItem { label, value })
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let reply = msg["content"].as_str().unwrap_or("").to_string();
                return Ok(ZirkyChatResponse {
                    reply,
                    tool_events,
                    ui_actions,
                    pending_options: Some(ZirkyOptionsPrompt { question, options }),
                    pending_approval: None,
                });
            }

            // Explicitly approved calls are executed upfront before the loop starts,
            // so any new approval-required call emitted by the model must pause for approval.
            if launcher_tool_requires_approval(&name) {
                let reply = msg["content"].as_str().unwrap_or("").to_string();
                let summary = format!("Execute {name}");
                return Ok(ZirkyChatResponse {
                    reply,
                    tool_events,
                    ui_actions,
                    pending_options: None,
                    pending_approval: Some(ZirkyPendingApproval {
                        id,
                        tool: name,
                        summary,
                        arguments: args,
                    }),
                });
            }

            let (ok, output) =
                execute_any_tool(&client, &name, args, &mut exec_local, &server_mcp, &mut ui_actions).await;
            tool_events.push(ZirkyToolEvent {
                tool: name,
                success: ok,
                summary: summarize_value(&output),
            });
            oai_msgs.push(json!({
                "role": "tool",
                "tool_call_id": id,
                "content": serde_json::to_string(&output).unwrap_or_default(),
            }));
        }
    }

    Ok(ZirkyChatResponse {
        reply: "Reached maximum tool steps for this turn.".to_string(),
        tool_events,
        ui_actions,
        pending_options: None,
        pending_approval: None,
    })
}

async fn execute_any_tool(
    client: &reqwest::Client,
    name: &str,
    args: Value,
    exec_local: &mut LocalToolExecutor<'_>,
    server_mcp: &Option<(String, String)>,
    ui_actions: &mut Vec<ZirkyUiAction>,
) -> (bool, Value) {
    if let Some((ok, val, maybe_ui)) = exec_local(name.to_string(), args.clone()).await {
        if let Some(act) = maybe_ui {
            ui_actions.push(act);
        }
        return (ok, val);
    }
    if let Some((srv_url, srv_tok)) = server_mcp {
        let resp = client
            .post(format!("{srv_url}/api/mcp"))
            .header("Authorization", format!("Bearer {srv_tok}"))
            .json(&json!({ "name": name, "arguments": args }))
            .send()
            .await;
        match resp {
            Ok(r) => match r.json::<Value>().await {
                Ok(v) => {
                    let ok = v["success"].as_bool().unwrap_or(false);
                    if ok {
                        return (true, v["content"].clone());
                    }
                    return (false, json!({ "error": v["error"].as_str().unwrap_or("MCP error") }));
                }
                Err(e) => return (false, json!({ "error": format!("Invalid MCP JSON: {e}") })),
            },
            Err(e) => return (false, json!({ "error": format!("MCP call failed: {e}") })),
        }
    }
    (
        false,
        json!({ "error": format!("Tool '{name}' requires an active server connection") }),
    )
}

fn build_system_prompt(context: &ZirkyChatContext) -> String {
    let mut parts = vec![
        "You are Zirky, the built-in AI assistant and SRE inside Zircon (Minecraft Launcher & Server Manager).".to_string(),
        "Zircon Server Manager supports configuring both Server-Side and Client-Side mods on an instance (side: 'server', 'client', or 'both'): 'server'-only mods stay on the server, while any mods marked as 'client' or 'both' are published in the server's Bill of Materials manifest and automatically downloaded into players' local mods folders by Zircon Launcher when they join.".to_string(),
        "Be concise, friendly, and action-oriented. Work continuously and autonomously until the user's request is completely finished and verified — never stop after saying 'Let me check...' without calling a tool. Use your tools whenever the user asks you to inspect, diagnose, edit configs/files, manage mods/players, or change launcher themes/settings.".to_string(),
        "Before destructive actions (like deleting files or wiping data), confirm with the user unless they explicitly asked you to do it now.".to_string(),
    ];
    if let Some(app) = &context.app {
        parts.push(format!("Current app: {app}."));
    }
    if let Some(view) = &context.active_view {
        parts.push(format!("Active view/tab: {view}."));
    }
    if let (Some(id), Some(name)) = (&context.instance_id, &context.instance_name) {
        parts.push(format!("Active server instance: '{name}' (instance_id: '{id}')."));
    } else if let Some(id) = &context.instance_id {
        parts.push(format!("Active server instance_id: '{id}'."));
    }
    parts.join(" ")
}

fn summarize_value(v: &Value) -> String {
    let s = serde_json::to_string(v).unwrap_or_default();
    if s.chars().count() > 140 {
        let truncated: String = s.chars().take(140).collect();
        format!("{truncated}...")
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_approval_gates_destructive_tools() {
        assert!(launcher_tool_requires_approval("update_offline_instance"));
        assert!(launcher_tool_requires_approval("remove_offline_mod"));
        assert!(launcher_tool_requires_approval("write_offline_file"));
        assert!(launcher_tool_requires_approval("launch_offline_instance"));
        assert!(!launcher_tool_requires_approval("list_offline_instances"));
        assert!(!launcher_tool_requires_approval("present_options"));
    }

    #[test]
    fn summarize_value_handles_multibyte_utf8_safely() {
        let payload = json!({ "msg": "—✓".repeat(90) });
        let summary = summarize_value(&payload);
        assert!(summary.ends_with("..."));
        assert!(summary.chars().count() <= 143);
    }

    #[test]
    fn approved_call_struct_roundtrips_json() {
        let call = ZirkyApprovedCall {
            tool: "update_mods_batch".to_string(),
            arguments: json!({ "instance_id": "abc123", "updates": ["modA", "modB"] }),
        };
        let encoded = serde_json::to_string(&call).expect("serialize");
        let decoded: ZirkyApprovedCall = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.tool, "update_mods_batch");
        assert_eq!(decoded.arguments["instance_id"], "abc123");
    }
}
