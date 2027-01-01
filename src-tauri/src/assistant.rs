//! XEN Assistant: a production assistant that can work with local tools.
//! It plans with the built-in local planner, or with a user-configured OpenAI-compatible model.
//! Every tool action runs on the local machine and is recorded in the admin audit log.

use crate::admin::{self, Controls};
use crate::{engine, process, queue_store, AppState, Entry};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    ptr,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;
use url::Url;
use uuid::Uuid;
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    },
};

const MAX_MESSAGES: usize = 60;
const MAX_TEXT: usize = 8000;
const MAX_ACTIONS: usize = 8;

pub(crate) struct Assistant {
    pub(crate) lock: Mutex<()>,
}

impl Assistant {
    pub(crate) fn new() -> Self {
        Self { lock: Mutex::new(()) }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Config {
    base_url: String,
    model: String,
    ai_enabled: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { base_url: String::new(), model: String::new(), ai_enabled: false }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connector {
    id: String,
    name: String,
    url: String,
    #[serde(default = "default_true")]
    enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConnectorView {
    pub id: String,
    pub name: String,
    pub url: String,
    pub enabled: bool,
    pub has_token: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogItem {
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub url: &'static str,
    pub docs_url: &'static str,
    pub token_hint: &'static str,
}

fn catalog() -> Vec<CatalogItem> {
    vec![
        CatalogItem {
            name: "WaveSpeedAI",
            category: "AI media",
            description: "Unified MCP connector for image, video, audio and text models.",
            url: "https://api.wavespeed.ai/mcp",
            docs_url: "https://wavespeed.ai",
            token_hint: "Paste your WaveSpeedAI API key as the token.",
        },
        CatalogItem {
            name: "Notion",
            category: "Docs and planning",
            description: "Read and write pages and databases through the Notion MCP server.",
            url: "https://mcp.notion.com/mcp",
            docs_url: "https://developers.notion.com/docs/mcp",
            token_hint: "Paste a Notion integration token or OAuth access token.",
        },
        CatalogItem {
            name: "Linear",
            category: "Tasks",
            description: "Search, create and update issues in Linear.",
            url: "https://mcp.linear.app/mcp",
            docs_url: "https://linear.app/docs/mcp",
            token_hint: "Paste a Linear API key or OAuth access token.",
        },
        CatalogItem {
            name: "Supabase",
            category: "Database",
            description: "Query projects and databases through the Supabase MCP server.",
            url: "https://mcp.supabase.com/mcp",
            docs_url: "https://supabase.com/docs/guides/getting-started/mcp",
            token_hint: "Paste a Supabase personal access token.",
        },
        CatalogItem {
            name: "GitHub",
            category: "Code",
            description: "Use repositories, issues and pull requests through the GitHub MCP server.",
            url: "https://api.githubcopilot.com/mcp/",
            docs_url: "https://docs.github.com/en/copilot/how-tos/context/model-context-protocol",
            token_hint: "Paste a GitHub fine-grained personal access token.",
        },
    ]
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct PostDraft {
    pub platform: String,
    pub caption: String,
    pub hashtags: String,
    pub video_path: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ToolRun {
    pub tool: String,
    pub ok: bool,
    pub summary: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Artifact {
    pub path: String,
    pub label: String,
    pub kind: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChatMessage {
    pub id: String,
    pub role: String,
    pub text: String,
    #[serde(default)]
    pub tool_runs: Vec<ToolRun>,
    #[serde(default)]
    pub artifacts: Vec<Artifact>,
    #[serde(default)]
    pub post: Option<PostDraft>,
    pub created_at: u64,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Conversation {
    #[serde(default)]
    messages: Vec<ChatMessage>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssistantView {
    pub enabled: bool,
    pub allow_downloads: bool,
    pub allow_exports: bool,
    pub allow_browser_open: bool,
    pub allow_remote_ai: bool,
    pub allow_connectors: bool,
    pub has_key: bool,
    pub ai_enabled: bool,
    pub base_url: String,
    pub model: String,
    pub connectors: Vec<ConnectorView>,
    pub catalog: Vec<CatalogItem>,
    pub messages: Vec<ChatMessage>,
    pub downloads_folder: String,
}

#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
struct Plan {
    say: String,
    actions: Vec<PlanAction>,
    post: Option<PostDraft>,
}

#[derive(Deserialize, Debug)]
#[serde(tag = "action", rename_all = "snake_case", rename_all_fields = "camelCase", deny_unknown_fields)]
enum PlanAction {
    Download {
        url: String,
        mode: Option<String>,
        folder: Option<String>,
    },
    CreateReels {
        input: Option<String>,
        title: Option<String>,
        count: Option<u32>,
        part_seconds: Option<f64>,
        style: Option<String>,
        start_number: Option<u32>,
        start_season: Option<u32>,
        episodes_per_season: Option<u32>,
        formats: Option<Vec<String>>,
        output_folder: Option<String>,
    },
    OpenBrowser {
        platform: String,
        page_url: Option<String>,
    },
    OpenFolder {
        path: String,
    },
    McpCall {
        connector: String,
        tool: String,
        arguments: Option<Value>,
    },
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|value| value.as_millis() as u64).unwrap_or(0)
}

fn assistant_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app.path().app_local_data_dir().map_err(|_| "XEN could not find its local app data folder.")?;
    Ok(root.join("assistant-v1"))
}

fn downloads_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().download_dir().map_err(|_| "XEN could not find the Downloads folder.".into())
}

fn read_json<T: for<'a> Deserialize<'a> + Default>(path: &Path) -> T {
    match fs::read(path) {
        Ok(bytes) if bytes.len() <= 2 * 1024 * 1024 => serde_json::from_slice(&bytes).unwrap_or_default(),
        _ => T::default(),
    }
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| "XEN could not open its assistant data folder.")?;
    }
    let bytes = serde_json::to_vec_pretty(value).map_err(|_| "XEN could not save assistant data.")?;
    fs::write(path, bytes).map_err(|_| "XEN could not save assistant data.".into())
}

fn load_config(root: &Path) -> Config {
    read_json::<Config>(&root.join("config.json"))
}

fn load_connectors(root: &Path) -> Vec<Connector> {
    let rows: Vec<Connector> = read_json(&root.join("connectors.json"));
    rows.into_iter().take(20).collect()
}

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr().cast_mut() }
}

fn dpapi(data: &[u8], encrypt: bool) -> Result<Vec<u8>, String> {
    let input = blob(data);
    let entropy = blob(b"XEN assistant secrets v1");
    let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: ptr::null_mut() };
    let success = unsafe {
        if encrypt {
            CryptProtectData(&input, ptr::null(), &entropy, ptr::null(), ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        } else {
            CryptUnprotectData(&input, ptr::null_mut(), &entropy, ptr::null(), ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        }
    };
    if success == 0 || output.pbData.is_null() {
        return Err("Windows could not access the protected assistant secret.".into());
    }
    let bytes = unsafe { std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize) };
    let result = bytes.to_vec();
    for byte in bytes {
        unsafe { ptr::write_volatile(byte, 0) };
    }
    unsafe { LocalFree(output.pbData.cast()) };
    Ok(result)
}

fn secret_path(root: &Path) -> PathBuf {
    root.join("secrets.dpapi")
}

fn read_secret_map(root: &Path) -> HashMap<String, String> {
    let Ok(bytes) = fs::read(secret_path(root)) else {
        return HashMap::new();
    };
    if bytes.is_empty() || bytes.len() > 256 * 1024 {
        return HashMap::new();
    }
    let Ok(plain) = dpapi(&bytes, false) else {
        return HashMap::new();
    };
    serde_json::from_slice(&plain).unwrap_or_default()
}

fn write_secret_map(root: &Path, map: &HashMap<String, String>) -> Result<(), String> {
    if map.is_empty() {
        let _ = fs::remove_file(secret_path(root));
        return Ok(());
    }
    fs::create_dir_all(root).map_err(|_| "XEN could not open its assistant data folder.")?;
    let plain = serde_json::to_vec(map).map_err(|_| "XEN could not save the assistant secret.")?;
    let sealed = dpapi(&plain, true)?;
    fs::write(secret_path(root), sealed).map_err(|_| "XEN could not save the assistant secret.".into())
}

fn get_key(root: &Path) -> Option<String> {
    read_secret_map(root).remove("ai-key").filter(|key| !key.is_empty())
}

fn connector_view(root: &Path) -> Vec<ConnectorView> {
    let secrets = read_secret_map(root);
    load_connectors(root)
        .into_iter()
        .map(|connector| ConnectorView {
            has_token: secrets.get(&connector.id).is_some_and(|token| !token.is_empty()),
            id: connector.id,
            name: connector.name,
            url: connector.url,
            enabled: connector.enabled,
        })
        .collect()
}

fn build_view(app: &AppHandle, root: &Path) -> Result<AssistantView, String> {
    let controls = admin::controls(app);
    let config = load_config(root);
    let has_key = get_key(root).is_some();
    let downloads = downloads_root(app)?.join("XEN Assistant");
    let conversation: Conversation = read_json(&root.join("conversation.json"));
    Ok(AssistantView {
        enabled: controls.assistant_enabled,
        allow_downloads: controls.allow_downloads,
        allow_exports: controls.allow_exports,
        allow_browser_open: controls.allow_browser_open,
        allow_remote_ai: controls.allow_remote_ai,
        allow_connectors: controls.allow_connectors,
        has_key,
        ai_enabled: config.ai_enabled && has_key,
        base_url: config.base_url,
        model: config.model,
        connectors: connector_view(root),
        catalog: catalog(),
        messages: conversation.messages,
        downloads_folder: downloads.to_string_lossy().into_owned(),
    })
}

#[tauri::command]
pub(crate) fn assistant_snapshot(app: AppHandle) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_reset(app: AppHandle) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    write_json(&root.join("conversation.json"), &Conversation::default())?;
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_save_config(
    app: AppHandle,
    base_url: String,
    model: String,
    api_key: Option<String>,
    ai_enabled: bool,
) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let base_url = base_url.trim().trim_end_matches('/').to_string();
    let model = model.trim().to_string();
    if base_url.len() > 300 || model.len() > 120 || model.contains(['\r', '\n']) {
        return Err("Check the AI endpoint and model name.".into());
    }
    if !base_url.is_empty() {
        let parsed = Url::parse(&base_url).map_err(|_| "Enter a complete https API address.")?;
        let host = parsed.host_str().unwrap_or("");
        let loopback = matches!(host, "localhost" | "127.0.0.1" | "::1");
        if !(parsed.scheme() == "https" || (parsed.scheme() == "http" && loopback)) || !parsed.username().is_empty() {
            return Err("The AI API address must use https (localhost http is allowed for local models).".into());
        }
    }
    let mut secrets = read_secret_map(&root);
    match api_key {
        Some(key) if key.trim().is_empty() => {
            secrets.remove("ai-key");
        }
        Some(key) => {
            if key.len() > 512 || key.contains(['\r', '\n']) {
                return Err("The API key is not valid.".into());
            }
            secrets.insert("ai-key".into(), key.trim().to_string());
        }
        None => {}
    }
    write_secret_map(&root, &secrets)?;
    let has_key = secrets.get("ai-key").is_some_and(|key| !key.is_empty());
    if ai_enabled && (!has_key || base_url.is_empty() || model.is_empty()) {
        return Err("Add an API key, a base URL and a model name before enabling remote AI.".into());
    }
    write_json(&root.join("config.json"), &Config { base_url, model, ai_enabled: ai_enabled && has_key })?;
    audit_actor(&app, "assistant", "Saved assistant AI settings");
    build_view(&app, &root)
}

fn actor_email(app: &AppHandle) -> String {
    let identity = app.state::<crate::identity::Identity>();
    crate::identity::signed_in_email(&identity)
        .ok()
        .flatten()
        .unwrap_or_else(|| "local user".into())
}

fn audit_actor(app: &AppHandle, actor: &str, detail: &str) {
    let label = if actor == "assistant" {
        format!("assistant ({})", actor_email(app))
    } else {
        actor.to_string()
    };
    admin::audit(app, &label, "assistant", detail);
}

fn valid_mcp_url(value: &str) -> Result<String, String> {
    let url = Url::parse(value.trim()).map_err(|_| "Enter a complete connector URL.".to_string())?;
    let host = url.host_str().ok_or("The connector URL has no host.")?;
    let loopback = matches!(host, "localhost" | "127.0.0.1" | "::1");
    if !(url.scheme() == "https" || (url.scheme() == "http" && loopback))
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("The connector URL must start with https:// (localhost http is allowed for local tools).".into());
    }
    Ok(url.to_string())
}

fn valid_connector(url: &str) -> bool {
    valid_mcp_url(url).is_ok()
}

#[tauri::command]
pub(crate) fn assistant_connector_save(
    app: AppHandle,
    id: Option<String>,
    name: String,
    url: String,
    token: Option<String>,
) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let controls = admin::controls(&app);
    if !controls.allow_connectors {
        return Err("Connectors are disabled by the admin.".into());
    }
    let name = name.trim().to_string();
    if name.is_empty() || name.chars().count() > 60 || name.contains(['\r', '\n']) {
        return Err("Enter a connector name of 60 characters or fewer.".into());
    }
    let url = valid_mcp_url(&url)?;
    let mut connectors = load_connectors(&root);
    let existing = id.as_deref().and_then(|value| connectors.iter().position(|row| row.id == value));
    let connector_id = if let Some(index) = existing {
        connectors[index].name = name.clone();
        connectors[index].url = url.clone();
        connectors[index].id.clone()
    } else {
        if connectors.len() >= 20 {
            return Err("You can add up to 20 connectors.".into());
        }
        let new_id = Uuid::new_v4().to_string();
        connectors.push(Connector { id: new_id.clone(), name: name.clone(), url: url.clone(), enabled: true });
        new_id
    };
    write_json(&root.join("connectors.json"), &connectors)?;
    if let Some(token) = token {
        let mut secrets = read_secret_map(&root);
        if token.trim().is_empty() {
            secrets.remove(&connector_id);
        } else {
            if token.len() > 4096 || token.contains(['\r', '\n']) {
                return Err("The connector token is not valid.".into());
            }
            secrets.insert(connector_id, token.trim().to_string());
        }
        write_secret_map(&root, &secrets)?;
    }
    audit_actor(&app, "assistant", &format!("Saved connector {name}"));
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_connector_remove(app: AppHandle, id: String) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let mut connectors = load_connectors(&root);
    connectors.retain(|row| row.id != id);
    write_json(&root.join("connectors.json"), &connectors)?;
    let mut secrets = read_secret_map(&root);
    if secrets.remove(&id).is_some() {
        write_secret_map(&root, &secrets)?;
    }
    audit_actor(&app, "assistant", "Removed a connector");
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_connector_toggle(app: AppHandle, id: String, enabled: bool) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let mut connectors = load_connectors(&root);
    for row in &mut connectors {
        if row.id == id {
            row.enabled = enabled;
        }
    }
    write_json(&root.join("connectors.json"), &connectors)?;
    build_view(&app, &root)
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct McpToolInfo {
    pub name: String,
    pub description: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConnectorTest {
    pub message: String,
    pub tools: Vec<McpToolInfo>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConnectorCall {
    pub message: String,
    pub result: String,
}

fn http_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|_| "The network client could not start.".into())
}

fn parse_sse_json(text: &str) -> Option<Value> {
    let mut found = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(data) = line.strip_prefix("data:") {
            let data = data.trim();
            if data.is_empty() || data == "[DONE]" {
                continue;
            }
            if let Ok(value) = serde_json::from_str::<Value>(data) {
                found = Some(value);
            }
        }
    }
    found
}

struct McpSession {
    url: String,
    token: Option<String>,
    session: Option<String>,
    client: reqwest::blocking::Client,
}

impl McpSession {
    fn new(url: &str, token: Option<String>) -> Result<Self, String> {
        valid_mcp_url(url)?;
        Ok(Self { url: url.to_string(), token, session: None, client: http_client()? })
    }

    fn post(&mut self, body: Value, expect_body: bool) -> Result<Option<Value>, String> {
        let mut request = self
            .client
            .post(&self.url)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header(reqwest::header::ACCEPT, "application/json, text/event-stream")
            .body(serde_json::to_vec(&body).map_err(|_| "The connector request could not be encoded.".to_string())?);
        if let Some(token) = &self.token {
            request = request.header(reqwest::header::AUTHORIZATION, format!("Bearer {token}"));
        }
        if let Some(session) = &self.session {
            request = request.header("mcp-session-id", session.clone());
        }
        let response = request.send().map_err(|error| format!("The connector could not be reached. {error}"))?;
        let status = response.status();
        if let Some(session) = response.headers().get("mcp-session-id").and_then(|value| value.to_str().ok()) {
            self.session = Some(session.to_string());
        }
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_string();
        let text = response.text().map_err(|_| "The connector reply could not be read.".to_string())?;
        if !status.is_success() {
            return Err(format!("The connector returned HTTP {}.", status.as_u16()));
        }
        if !expect_body || text.trim().is_empty() {
            return Ok(None);
        }
        let value = if content_type.contains("text/event-stream") || text.trim_start().starts_with("event:") || text.trim_start().starts_with("data:") {
            parse_sse_json(&text).ok_or("The connector sent an unexpected stream reply.")?
        } else {
            serde_json::from_str::<Value>(&text).map_err(|_| "The connector sent an unexpected reply.".to_string())?
        };
        if let Some(error) = value.get("error") {
            let message = error.get("message").and_then(Value::as_str).unwrap_or("The connector returned an error.");
            return Err(message.to_string());
        }
        Ok(Some(value))
    }

    fn initialize(&mut self) -> Result<(), String> {
        self.post(
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-03-26",
                    "capabilities": {},
                    "clientInfo": { "name": "XEN Creator Studio", "version": env!("CARGO_PKG_VERSION") }
                }
            }),
            true,
        )?;
        let _ = self.post(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }), false);
        Ok(())
    }

    fn list_tools(&mut self) -> Result<Vec<McpToolInfo>, String> {
        self.initialize()?;
        let reply = self
            .post(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }), true)?
            .ok_or("The connector did not return a tool list.")?;
        let tools = reply.pointer("/result/tools").and_then(Value::as_array).ok_or("The connector did not return a tool list.")?;
        Ok(tools
            .iter()
            .filter_map(|tool| {
                let name = tool.get("name").and_then(Value::as_str)?.to_string();
                let description = tool.get("description").and_then(Value::as_str).unwrap_or("").chars().take(300).collect();
                Some(McpToolInfo { name, description })
            })
            .take(80)
            .collect())
    }

    fn call_tool(&mut self, tool: &str, arguments: Value) -> Result<Value, String> {
        self.initialize()?;
        let mut result = self
            .post(
                json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": tool, "arguments": arguments } }),
                true,
            )?
            .ok_or("The connector did not return a result.")?;
        if let Some(false) = result.pointer("/result/isError").and_then(Value::as_bool) {
            let text = result.pointer("/result/content").map(compact_mcp_content).unwrap_or_default();
            return Err(if text.is_empty() { "The connector tool failed.".into() } else { text });
        }
        Ok(result.get_mut("result").map(Value::take).unwrap_or(Value::Null))
    }
}

fn compact_mcp_content(content: &Value) -> String {
    let mut text = String::new();
    if let Some(items) = content.as_array() {
        for item in items {
            if let Some(value) = item.get("text").and_then(Value::as_str) {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(value);
            } else if let Some(value) = item.get("resource").and_then(|resource| resource.get("text")).and_then(Value::as_str) {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(value);
            }
        }
    }
    text
}

fn connector_token(root: &Path, id: &str) -> Option<String> {
    read_secret_map(root).remove(id)
}

fn test_connector(root: &Path, id: &str) -> Result<ConnectorTest, String> {
    let connector = load_connectors(root).into_iter().find(|row| row.id == id).ok_or("Connector not found.")?;
    let mut session = McpSession::new(&connector.url, connector_token(root, id))?;
    let tools = session.list_tools()?;
    Ok(ConnectorTest {
        message: format!("Connected. {} tool(s) are available.", tools.len()),
        tools,
    })
}

#[tauri::command]
pub(crate) fn assistant_connector_test(app: AppHandle, id: String) -> Result<ConnectorTest, String> {
    let root = assistant_root(&app)?;
    let controls = admin::controls(&app);
    if !controls.allow_connectors {
        return Err("Connectors are disabled by the admin.".into());
    }
    let result = test_connector(&root, &id)?;
    audit_actor(&app, "assistant", &format!("Tested connector: {}", result.message));
    Ok(result)
}

#[tauri::command]
pub(crate) fn assistant_connector_call(
    app: AppHandle,
    id: String,
    tool: String,
    arguments: Option<Value>,
) -> Result<ConnectorCall, String> {
    let root = assistant_root(&app)?;
    let controls = admin::controls(&app);
    if !controls.allow_connectors {
        return Err("Connectors are disabled by the admin.".into());
    }
    let connector = load_connectors(&root).into_iter().find(|row| row.id == id).ok_or("Connector not found.")?;
    let arguments = arguments.unwrap_or_else(|| json!({}));
    if !arguments.is_object() {
        return Err("Connector arguments must be a JSON object.".into());
    }
    let mut session = McpSession::new(&connector.url, connector_token(&root, &id))?;
    let result = session.call_tool(&tool, arguments)?;
    let text = compact_mcp_content(&result);
    let result_text = if text.is_empty() {
        serde_json::to_string(&result).unwrap_or_default()
    } else {
        text
    };
    let short: String = result_text.chars().take(20000).collect();
    audit_actor(&app, "assistant", &format!("Called connector {} tool {}", connector.name, tool));
    Ok(ConnectorCall {
        message: format!("{} ran {}.", connector.name, tool),
        result: short,
    })
}

fn platform_label(platform: &str) -> Option<&'static str> {
    match platform {
        "youtube" => Some("youtube"),
        "tiktok" => Some("tiktok"),
        "instagram" => Some("instagram"),
        "facebook" => Some("facebook"),
        "threads" => Some("threads"),
        "x" => Some("x"),
        "snapchat" => Some("snapchat"),
        "linkedin" => Some("linkedin"),
        _ => None,
    }
}

fn detect_platform(text: &str) -> &'static str {
    let lower = text.to_lowercase();
    if lower.contains("facebook") {
        "facebook"
    } else if lower.contains("instagram") || lower.contains(" ig ") {
        "instagram"
    } else if lower.contains("tiktok") || lower.contains("tik tok") {
        "tiktok"
    } else if lower.contains("youtube") || lower.contains("shorts") {
        "youtube"
    } else if lower.contains("threads") {
        "threads"
    } else if lower.contains("linkedin") {
        "linkedin"
    } else if lower.contains("snapchat") {
        "snapchat"
    } else {
        "instagram"
    }
}

fn safe_part(input: &str, fallback: &str, max: usize) -> String {
    let mut clean = String::new();
    for ch in input.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            clean.push(ch);
        } else if ch.is_whitespace() {
            clean.push('-');
        }
        if clean.len() >= max {
            break;
        }
    }
    let clean = clean.trim_matches('-').to_string();
    if clean.is_empty() {
        fallback.to_string()
    } else {
        clean
    }
}

fn unique_file(folder: &Path, name: &str) -> PathBuf {
    let first = folder.join(name);
    if fs::symlink_metadata(&first).is_err() {
        return first;
    }
    let stem = name.strip_suffix(".mp4").unwrap_or(name);
    for n in 2..=999 {
        let candidate = folder.join(format!("{stem}-{n}.mp4"));
        if fs::symlink_metadata(&candidate).is_err() {
            return candidate;
        }
    }
    first
}

fn unique_folder(parent: &Path, name: &str) -> PathBuf {
    let first = parent.join(name);
    if fs::symlink_metadata(&first).is_err() {
        return first;
    }
    for n in 2..=999 {
        let candidate = parent.join(format!("{name}-{n}"));
        if fs::symlink_metadata(&candidate).is_err() {
            return candidate;
        }
    }
    first
}

fn probe_duration(tools: &engine::Tools, input: &Path) -> Result<f64, String> {
    let ffprobe = tools.root.join("ffprobe.exe");
    let args: Vec<String> = ["-v", "error", "-show_entries", "format=duration", "-of", "default=nw=1:nk=1", &input.to_string_lossy()]
        .iter()
        .map(|value| value.to_string())
        .collect();
    let mut output = String::new();
    let cancel = AtomicBool::new(false);
    process::run(&ffprobe, &args, &cancel, Some(Duration::from_secs(60)), |line| {
        if !output.is_empty() {
            output.push('\n');
        }
        output.push_str(line);
    })
    .map_err(|error| format!("Could not read the video duration. {error}"))?;
    output
        .lines()
        .find_map(|line| line.trim().parse::<f64>().ok())
        .filter(|value| *value > 0.0 && value.is_finite())
        .ok_or("The video duration could not be read.".into())
}

fn segment_parts(duration_ms: u64, count: Option<u32>, part_seconds: Option<f64>) -> Result<Vec<(u64, u64)>, String> {
    let mut parts = Vec::new();
    if let Some(seconds) = part_seconds {
        if !seconds.is_finite() || !(1.0..=3600.0).contains(&seconds) {
            return Err("Enter a part length from 1 second to 1 hour.".into());
        }
        let length = (seconds * 1000.0).round() as u64;
        let mut cursor = 0u64;
        while cursor < duration_ms {
            let end = (cursor + length).min(duration_ms);
            if end > cursor {
                parts.push((cursor, end));
            }
            cursor += length;
            if parts.len() > 100 {
                return Err("The video needs more than 100 parts at that length. Use a longer part length.".into());
            }
        }
        return Ok(parts);
    }
    let count = count.unwrap_or(3).clamp(1, 100);
    for index in 0..count {
        let start = duration_ms * index as u64 / count as u64;
        let end = duration_ms * (index as u64 + 1) / count as u64;
        if end > start {
            parts.push((start, end));
        }
    }
    if parts.is_empty() {
        return Err("The video is too short to split.".into());
    }
    Ok(parts)
}

fn part_label(title: &str, style: &str, index: usize, start_number: u32, start_season: u32, per_season: u32) -> String {
    let base = if title.trim().is_empty() { "Video".to_string() } else { title.trim().to_string() };
    let label = match style {
        "movie" => "Movie",
        "part" => "Part",
        "episode" => "Episode",
        _ => "Reel",
    };
    let number = start_number + index as u32;
    let already_named = base
        .split_whitespace()
        .last()
        .map(|word| word.trim_matches(|ch: char| !ch.is_ascii_alphanumeric()).eq_ignore_ascii_case(label))
        .unwrap_or(false);
    match style {
        "season" => {
            let season = start_season + (index as u32 / per_season.max(1));
            let episode = index as u32 % per_season.max(1) + 1;
            format!("{base} S{season:02}E{episode:02}")
        }
        _ if already_named => format!("{base} {number}"),
        _ => format!("{base} {label} {number}"),
    }
}

fn make_hashtags(title: &str, platform: &str) -> String {
    let mut tags: Vec<String> = Vec::new();
    for word in title.split(|ch: char| !ch.is_alphanumeric()) {
        let word = word.to_lowercase();
        if word.len() >= 3 && !tags.iter().any(|tag| tag == &word) {
            tags.push(word);
        }
        if tags.len() >= 4 {
            break;
        }
    }
    for tag in ["shorts", "reels", "video"] {
        if !tags.iter().any(|item| item == tag) {
            tags.push(tag.to_string());
        }
    }
    if platform == "facebook" && !tags.iter().any(|tag| tag == "facebook") {
        tags.push("facebook".into());
    }
    tags.iter().map(|tag| format!("#{tag}")).collect::<Vec<_>>().join(" ")
}

fn make_post(platform: &str, title: &str, video_path: &str) -> PostDraft {
    let platform = platform_label(platform).unwrap_or("instagram");
    let title = if title.trim().is_empty() { "New video" } else { title.trim() };
    PostDraft {
        platform: platform.to_string(),
        caption: format!("{title}\n\nWatch the full series. Follow for more."),
        hashtags: make_hashtags(title, platform),
        video_path: video_path.to_string(),
    }
}

fn extract_urls(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| word.trim_matches(|ch: char| matches!(ch, '"' | '\'' | ',' | ';' | ')' | '(' | ']' | '[')))
        .filter(|word| word.starts_with("https://") || word.starts_with("http://"))
        .map(|word| word.to_string())
        .collect()
}

fn extract_local_paths(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (index, part) in text.split('"').enumerate() {
        if index % 2 == 1 {
            let candidate = part.trim();
            if candidate.len() > 3 && (candidate.contains(":\\") || candidate.contains(":/") || candidate.starts_with("\\\\")) {
                found.push(candidate.to_string());
            }
        }
    }
    for raw in text.split_whitespace() {
        let candidate = raw
            .trim_matches(|ch: char| matches!(ch, '"' | '\'' | ',' | ';' | ')' | '('))
            .trim_end_matches('.');
        if candidate.len() > 3
            && (candidate.contains(":\\") || candidate.contains(":/") || candidate.starts_with("\\\\"))
            && !found.iter().any(|item| item == candidate)
        {
            found.push(candidate.to_string());
        }
    }
    found
}

fn extract_title(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    for keyword in ["titled", "called", "named"] {
        if let Some(index) = lower.find(keyword) {
            let rest = text[index + keyword.len()..].trim_start_matches([' ', ':', '-']);
            if let Some(stripped) = rest.strip_prefix('"') {
                if let Some(end) = stripped.find('"') {
                    let value = stripped[..end].trim();
                    if !value.is_empty() {
                        return Some(value.chars().take(60).collect());
                    }
                }
            }
            let value = rest.split([',', '.', '\n']).next().unwrap_or("").trim().trim_matches('"');
            if !value.is_empty() && value.len() <= 60 {
                return Some(value.to_string());
            }
        }
    }
    None
}

fn word_number(word: &str) -> Option<u32> {
    match word {
        "one" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        _ => None,
    }
}

fn token_number(token: &str) -> Option<u32> {
    token.trim_matches(|ch: char| !ch.is_ascii_alphanumeric()).parse::<u32>().ok().or_else(|| word_number(token))
}

fn local_plan(text: &str) -> Plan {
    let lower = text.to_lowercase();
    let words: Vec<String> = text
        .split_whitespace()
        .map(|word| word.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != 's' && ch != '-').to_lowercase())
        .filter(|word| !word.is_empty())
        .collect();
    let urls = extract_urls(text);
    let paths = extract_local_paths(text);
    let reels_words = ["reel", "reels", "short", "shorts", "episode", "episodes", "part", "parts", "split", "series", "movie", "movies", "season", "vertical", "clip", "clips"];
    let wants_reels = reels_words.iter().any(|word| lower.contains(word));
    let wants_download = lower.contains("download") || lower.contains("save") || !urls.is_empty();
    let style = if lower.contains("season") {
        "season"
    } else if lower.contains("movie") {
        "movie"
    } else if lower.contains("part") {
        "part"
    } else if lower.contains("episode") || lower.contains("series") {
        "episode"
    } else {
        "reel"
    };

    let mut count: Option<u32> = None;
    let mut part_seconds: Option<f64> = None;
    let mut start_number: Option<u32> = None;
    let mut start_season: Option<u32> = None;
    let mut per_season: Option<u32> = None;
    for (index, word) in words.iter().enumerate() {
        let previous = index.checked_sub(1).and_then(|i| words.get(i)).map(String::as_str).unwrap_or("");
        let next = words.get(index + 1).map(String::as_str).unwrap_or("");
        let after = words.get(index + 2).map(String::as_str).unwrap_or("");
        if previous == "season" {
            if let Some(value) = token_number(word) {
                start_season = Some(value);
            }
        }
        if (next == "episode" || next == "episodes") && after == "per" {
            if let Some(value) = token_number(word) {
                per_season = Some(value);
            }
        }
        if let Some(value) = token_number(word) {
            if matches!(next, "reel" | "reels" | "short" | "shorts" | "part" | "parts" | "episode" | "episodes" | "movie" | "movies" | "clip" | "clips") {
                count = Some(value);
            }
            if matches!(next, "second" | "seconds" | "sec" | "secs") {
                part_seconds = Some(value as f64);
            }
            if matches!(next, "minute" | "minutes" | "min") {
                part_seconds = Some(value as f64 * 60.0);
            }
            if previous == "into" && count.is_none() {
                count = Some(value);
            }
            if next == "starting" && after == "at" {
                start_number = Some(value);
            }
        }
        if let Some(digits) = word.strip_suffix('s') {
            if let Ok(value) = digits.parse::<u32>() {
                if value >= 1 && value <= 3600 && part_seconds.is_none() {
                    part_seconds = Some(value as f64);
                }
            }
        }
    }

    let local_file = paths.first().cloned();
    let title = extract_title(text).or_else(|| {
        local_file.as_ref().map(|path| {
            Path::new(path)
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or("Video")
                .to_string()
        })
    });
    let platform = detect_platform(text);
    let mut actions = Vec::new();
    let wants_browser = lower.contains("open browser") || lower.contains("open facebook") || lower.contains("open instagram") || lower.contains("open tiktok") || lower.contains("open youtube") || lower.contains("open the upload page");
    let say = if !urls.is_empty() && wants_download {
        let mode = if lower.contains("mp3") || lower.contains("audio only") {
            "mp3"
        } else if lower.contains("m4a") {
            "m4a"
        } else if lower.contains("mp4") {
            "mp4"
        } else {
            "best"
        };
        actions.push(PlanAction::Download { url: urls[0].clone(), mode: Some(mode.into()), folder: None });
        if wants_reels {
            actions.push(PlanAction::CreateReels {
                input: None,
                title: title.clone(),
                count: if part_seconds.is_some() { None } else { Some(count.unwrap_or(3)) },
                part_seconds,
                style: Some(style.into()),
                start_number,
                start_season,
                episodes_per_season: per_season,
                formats: Some(vec!["vertical".into()]),
                output_folder: None,
            });
        }
        format!("On it. I will download the link{} and report back.", if wants_reels { ", split it into numbered reels" } else { "" })
    } else if let Some(ref input) = local_file {
        if wants_reels || lower.contains("make") || lower.contains("create") || lower.contains("convert") || lower.contains("cut") {
            actions.push(PlanAction::CreateReels {
                input: Some(input.clone()),
                title: title.clone(),
                count: if part_seconds.is_some() { None } else { Some(count.unwrap_or(3)) },
                part_seconds,
                style: Some(style.into()),
                start_number,
                start_season,
                episodes_per_season: per_season,
                formats: Some(vec!["vertical".into()]),
                output_folder: None,
            });
            format!("On it. I will turn the video into {}numbered {} clips and show the previews here.", if let Some(seconds) = part_seconds { format!("{seconds:.0}-second ") } else { format!("{} ", count.unwrap_or(3)) }, style)
        } else {
            "I found the video file. Tell me how many reels or what part length you want, for example: split it into 5 reels.".into()
        }
    } else if wants_browser {
        actions.push(PlanAction::OpenBrowser { platform: platform.into(), page_url: None });
        format!("I will open the {platform} upload page in your browser.")
    } else {
        "I can work with links and local videos. Try: Download https://example.com/video then split it into 5 reels for Facebook. Or paste a local video path and say: split it into 3 episodes titled \"My Series\".".into()
    };

    let video = local_file.unwrap_or_default();
    let post = if actions.iter().any(|action| matches!(action, PlanAction::CreateReels { .. } | PlanAction::Download { .. })) {
        Some(make_post(platform, title.as_deref().unwrap_or("New video"), &video))
    } else {
        None
    };
    Plan { say, actions, post }
}

fn parse_ai_plan(content: &str) -> Result<Plan, String> {
    let mut text = content.trim();
    if let Some(rest) = text.strip_prefix("```") {
        text = rest.trim_start_matches("json").trim_start_matches("JSON").trim();
        if let Some(end) = text.rfind("```") {
            text = &text[..end];
        }
    }
    let start = text.find('{').ok_or("The AI reply did not contain a JSON plan.")?;
    let end = text.rfind('}').ok_or("The AI reply did not contain a JSON plan.")?;
    if end <= start {
        return Err("The AI reply did not contain a JSON plan.".into());
    }
    serde_json::from_str::<Plan>(&text[start..=end]).map_err(|error| format!("The AI plan could not be read: {error}"))
}

fn system_prompt(ctx: &RunCtx) -> String {
    let mut prompt = String::from(
        "You are XEN Assistant, the production assistant inside XEN Creator Studio on Windows.\n\
You help the user download media they have rights to use, cut long videos or movies into numbered Shorts and Reels, prepare captions, and send finished clips to Post.\n\
Reply ONLY with valid JSON in this shape:\n\
{\"say\":\"short friendly message\",\"actions\":[...],\"post\":{\"platform\":\"instagram|facebook|tiktok|youtube|threads|x|snapchat|linkedin\",\"caption\":\"...\",\"hashtags\":\"#tag1 #tag2\",\"videoPath\":\"\"}}\n\
Allowed actions:\n\
{\"action\":\"download\",\"url\":\"https://...\",\"mode\":\"best|mp4|mp3|m4a\",\"folder\":\"optional folder\"}\n\
{\"action\":\"create_reels\",\"input\":\"local file path, or @last for the file downloaded by the previous action\",\"title\":\"series or movie title\",\"count\":3,\"partSeconds\":null,\"style\":\"reel|episode|part|movie|season\",\"startNumber\":1,\"startSeason\":1,\"episodesPerSeason\":10,\"formats\":[\"vertical\"],\"outputFolder\":\"optional folder\"}\n\
{\"action\":\"open_browser\",\"platform\":\"facebook\",\"pageUrl\":null}\n\
{\"action\":\"open_folder\",\"path\":\"folder path\"}\n\
{\"action\":\"mcp_call\",\"connector\":\"connector name or id\",\"tool\":\"tool name\",\"arguments\":{}}\n\
Rules: use max 5 actions. Use only these tools. For a download then split, use download first and create_reels with input \"@last\". Choose count OR partSeconds, not both. Default format is vertical. Do not claim an action happened before it runs. Put a caption and hashtags in post when clips or media are produced. Never ask for passwords or payment details.\n"
    );
    prompt.push_str(&format!(
        "Context: Downloads folder is {}. Default output folder is {}/<job>.\n",
        ctx.downloads_display,
        ctx.downloads_display
    ));
    if let Some(last) = &ctx.last_video {
        prompt.push_str(&format!("Last video artifact: {last}\n"));
    }
    if !ctx.connector_tools.is_empty() {
        prompt.push_str("Connected MCP tools available with mcp_call:\n");
        for (connector, tool, description) in &ctx.connector_tools {
            prompt.push_str(&format!("- connector \"{connector}\", tool \"{tool}\": {}\n", description.chars().take(120).collect::<String>()));
        }
    }
    prompt
}

fn call_remote_ai(ctx: &RunCtx, config: &Config, key: &str, text: &str, history: &[ChatMessage]) -> Result<Plan, String> {
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|_| "The AI network client could not start.".to_string())?;
    let mut transcript = String::new();
    for message in history.iter().rev().take(8).collect::<Vec<_>>().into_iter().rev() {
        transcript.push_str(&format!("{}: {}\n", message.role, message.text.chars().take(700).collect::<String>()));
    }
    let user_content = format!("Conversation so far:\n{transcript}\nUser request: {text}");
    let endpoint = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let body = json!({
        "model": config.model,
        "temperature": 0.2,
        "messages": [
            { "role": "system", "content": system_prompt(ctx) },
            { "role": "user", "content": user_content }
        ]
    });
    let response = client
        .post(&endpoint)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {key}"))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(serde_json::to_vec(&body).map_err(|_| "The AI request could not be encoded.".to_string())?)
        .send()
        .map_err(|error| format!("The AI endpoint could not be reached. {error}"))?;
    let status = response.status();
    let text_body = response.text().map_err(|_| "The AI reply could not be read.".to_string())?;
    if text_body.len() > 512 * 1024 {
        return Err("The AI reply was too large.".into());
    }
    if !status.is_success() {
        return Err(format!("The AI endpoint returned HTTP {}. Check the API key, model and base URL.", status.as_u16()));
    }
    let reply: Value = serde_json::from_str(&text_body).map_err(|_| "The AI endpoint sent an unexpected reply.".to_string())?;
    let content = reply
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .ok_or("The AI endpoint returned no message content.")?;
    parse_ai_plan(content)
}

struct RunCtx {
    app: AppHandle,
    actor: String,
    controls: Controls,
    artifacts: Vec<Artifact>,
    runs: Vec<ToolRun>,
    last_video: Option<String>,
    downloads_display: String,
    connector_tools: Vec<(String, String, String)>,
}

impl RunCtx {
    fn audit(&self, action: &str, detail: &str) {
        admin::audit(&self.app, &self.actor, "assistant tool", &format!("{action}: {detail}"));
    }
}

fn resolve_folder(ctx: &RunCtx, requested: Option<&str>, default_sub: &str) -> Result<PathBuf, String> {
    if let Some(raw) = requested.map(str::trim).filter(|value| !value.is_empty()) {
        let path = PathBuf::from(raw);
        if !crate::is_normal_windows_path(&path) {
            return Err("Choose a full folder path on a local drive.".into());
        }
        if path.exists() && !path.is_dir() {
            return Err("The output path is a file, not a folder.".into());
        }
        fs::create_dir_all(&path).map_err(|_| "XEN could not create the output folder.".to_string())?;
        return Ok(path);
    }
    let base = downloads_root(&ctx.app)?.join("XEN Assistant").join(default_sub);
    fs::create_dir_all(&base).map_err(|_| "XEN could not create the assistant output folder.".to_string())?;
    Ok(base)
}

fn run_download(ctx: &mut RunCtx, url: &str, mode_name: Option<&str>, folder: Option<&str>) -> Result<String, String> {
    if !ctx.controls.allow_downloads {
        return Err("Downloads are disabled for the assistant by the admin.".into());
    }
    engine::validate_url(url)?;
    let mode = match mode_name.unwrap_or("best") {
        "mp3" => engine::Mode::Mp3,
        "m4a" => engine::Mode::M4a,
        "mp4" => engine::Mode::Mp4,
        "best" => engine::Mode::Best,
        _ => return Err("Unknown download mode.".into()),
    };
    let folder = resolve_folder(ctx, folder, "downloads")?;
    let app = ctx.app.clone();
    let state = app.state::<AppState>();
    let worker = state.begin_work()?;
    queue_store::ensure_ready(&state)?;
    let id = Uuid::new_v4();
    let cancel = AtomicBool::new(false);
    let tools = engine::Tools::detect()?.with_cookies(state.cookies());
    let result = engine::download_tracked(
        &tools,
        url,
        mode,
        None,
        &folder,
        &cancel,
        |_| {},
        |directory| queue_store::create_stage(&state, id, directory),
        |path, verified| queue_store::record_publish(&state, id, path, verified),
    );
    let verified = match result {
        Ok(verified) => verified,
        Err(error) => {
            let _ = queue_store::settle_download(&state, id, None);
            drop(worker);
            return Err(error);
        }
    };
    let entry = Entry::from_verified(id, &verified);
    let warning = queue_store::settle_download(&state, id, Some(entry));
    drop(worker);
    let path = verified.path.to_string_lossy().into_owned();
    let audio = matches!(mode, engine::Mode::Mp3 | engine::Mode::M4a);
    ctx.artifacts.push(Artifact {
        path: path.clone(),
        label: verified.title.clone(),
        kind: if audio { "audio".into() } else { "video".into() },
    });
    if !audio {
        ctx.last_video = Some(path.clone());
    }
    let mut summary = format!("Downloaded \"{}\" to {}.", verified.title, path);
    if let Some(warning) = warning {
        summary.push(' ');
        summary.push_str(&warning);
    }
    Ok(summary)
}

fn run_create_reels(ctx: &mut RunCtx, action_args: &PlanAction) -> Result<String, String> {
    if !ctx.controls.allow_exports {
        return Err("Exports are disabled for the assistant by the admin.".into());
    }
    let PlanAction::CreateReels {
        input,
        title,
        count,
        part_seconds,
        style,
        start_number,
        start_season,
        episodes_per_season,
        formats,
        output_folder,
    } = action_args
    else {
        return Err("Wrong action type.".into());
    };
    let raw_input = input.clone().unwrap_or_default();
    let input_text = if raw_input.trim().is_empty() || raw_input.trim() == "@last" {
        ctx.last_video.clone().ok_or("There is no downloaded or local video to split yet.")?
    } else {
        raw_input
    };
    let input_path = PathBuf::from(input_text.trim().trim_matches('"'));
    if !crate::is_normal_windows_path(&input_path) || !input_path.is_file() {
        return Err("The input video was not found. Give a full local file path.".into());
    }
    let input_path = dunce::canonicalize(&input_path).map_err(|_| "The input video could not be opened.".to_string())?;
    let tools = engine::Tools::detect()?;
    let duration_s = probe_duration(&tools, &input_path)?;
    let duration_ms = (duration_s * 1000.0).round().max(1.0) as u64;
    let parts = segment_parts(duration_ms, *count, *part_seconds)?;
    let title = title.clone().unwrap_or_default();
    let display_title = if title.trim().is_empty() {
        input_path.file_stem().and_then(|value| value.to_str()).unwrap_or("Video").to_string()
    } else {
        title.trim().chars().take(60).collect()
    };
    let style = style.clone().unwrap_or_else(|| "reel".into());
    if !matches!(style.as_str(), "reel" | "episode" | "part" | "movie" | "season") {
        return Err("Unknown label style.".into());
    }
    let start_number = start_number.unwrap_or(1).clamp(1, 9999);
    let start_season = start_season.unwrap_or(1).clamp(1, 99);
    let per_season = episodes_per_season.unwrap_or(10).clamp(1, 500);
    let mut chosen_formats: Vec<String> = formats.clone().unwrap_or_else(|| vec!["vertical".into()]);
    if chosen_formats.is_empty() {
        chosen_formats.push("vertical".into());
    }
    for format in &chosen_formats {
        if !matches!(format.as_str(), "vertical" | "square" | "widescreen") {
            return Err("Formats must be vertical, square or widescreen.".into());
        }
    }
    chosen_formats.sort();
    chosen_formats.dedup();
    if chosen_formats.len() > 3 || parts.len() * chosen_formats.len() > 100 {
        return Err("Keep the total output count at 100 clips or fewer.".into());
    }
    let safe_title = safe_part(&display_title, "XEN-Assistant", 32);
    let folder = match output_folder.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        Some(raw) => {
            let path = PathBuf::from(raw);
            if !crate::is_normal_windows_path(&path) {
                return Err("Choose a full output folder path on a local drive.".into());
            }
            if path.exists() && !path.is_dir() {
                return Err("The output path is a file, not a folder.".into());
            }
            fs::create_dir_all(&path).map_err(|_| "XEN could not create the output folder.".to_string())?;
            path
        }
        None => {
            let base = downloads_root(&ctx.app)?.join("XEN Assistant");
            fs::create_dir_all(&base).map_err(|_| "XEN could not create the assistant output folder.".to_string())?;
            unique_folder(&base, &format!("{safe_title}-{}", &Uuid::new_v4().simple().to_string()[..4]))
        }
    };
    fs::create_dir_all(&folder).map_err(|_| "XEN could not create the output folder.".to_string())?;
    let ffmpeg = tools.root.join("ffmpeg.exe");
    let source_stem = input_path.file_stem().and_then(|value| value.to_str()).unwrap_or("video");
    let cancel = AtomicBool::new(false);
    let mut saved: Vec<String> = Vec::new();
    for (index, (start_ms, end_ms)) in parts.iter().enumerate() {
        let label = part_label(&display_title, &style, index, start_number, start_season, per_season);
        for format in &chosen_formats {
            let size = match format.as_str() {
                "square" => ("1080", "1080"),
                "widescreen" => ("1920", "1080"),
                _ => ("1080", "1920"),
            };
            let filter = format!(
                "scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black",
                w = size.0,
                h = size.1
            );
            let file_name = format!(
                "XEN-{}-{}-{}.mp4",
                safe_part(source_stem, "video", 30),
                safe_part(&label, &format!("clip-{}", index + 1), 36),
                format
            );
            let destination = unique_file(&folder, &file_name);
            let args: Vec<String> = vec![
                "-hide_banner".into(),
                "-nostdin".into(),
                "-y".into(),
                "-ss".into(),
                format!("{:.3}", *start_ms as f64 / 1000.0),
                "-i".into(),
                input_path.to_string_lossy().into_owned(),
                "-t".into(),
                format!("{:.3}", (*end_ms - *start_ms) as f64 / 1000.0),
                "-vf".into(),
                filter,
                "-r".into(),
                "30".into(),
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "veryfast".into(),
                "-crf".into(),
                "23".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                "-c:a".into(),
                "aac".into(),
                "-b:a".into(),
                "128k".into(),
                "-movflags".into(),
                "+faststart".into(),
                destination.to_string_lossy().into_owned(),
            ];
            if let Err(error) = process::run(&ffmpeg, &args, &cancel, Some(Duration::from_secs(1800)), |_| {}) {
                let _ = fs::remove_file(&destination);
                return Err(format!("FFmpeg could not render {file_name}. {error}"));
            }
            let ok = fs::metadata(&destination).map(|meta| meta.len() > 0).unwrap_or(false)
                && probe_duration(&tools, &destination).map(|value| value > 0.0).unwrap_or(false);
            if !ok {
                let _ = fs::remove_file(&destination);
                return Err(format!("The rendered clip {file_name} did not pass the file check."));
            }
            let path = destination.to_string_lossy().into_owned();
            ctx.artifacts.push(Artifact { path: path.clone(), label: label.clone(), kind: "video".into() });
            saved.push(path);
        }
    }
    let folder_text = folder.to_string_lossy().into_owned();
    ctx.artifacts.insert(0, Artifact { path: folder_text.clone(), label: "Output folder".into(), kind: "folder".into() });
    if let Some(video) = saved.first() {
        ctx.last_video = Some(video.clone());
    }
    Ok(format!("Created {} verified clip(s) in {}.", saved.len(), folder_text))
}

fn run_open_browser(ctx: &RunCtx, platform: &str, page_url: Option<&str>) -> Result<String, String> {
    if !ctx.controls.allow_browser_open {
        return Err("Opening browser pages is disabled for the assistant by the admin.".into());
    }
    let target = crate::post_destination_url(platform, page_url)?;
    ctx.app
        .opener()
        .open_url(target.clone(), None::<&str>)
        .map_err(|error| format!("Windows could not open the browser. {error}"))?;
    Ok(format!("Opened {} in your browser.", target))
}

fn run_open_folder(ctx: &RunCtx, path: &str) -> Result<String, String> {
    let folder = PathBuf::from(path.trim().trim_matches('"'));
    if !crate::is_normal_windows_path(&folder) || !folder.is_dir() {
        return Err("That folder was not found.".into());
    }
    let canonical = dunce::canonicalize(&folder).map_err(|_| "The folder could not be opened.".to_string())?;
    let downloads = dunce::canonicalize(downloads_root(&ctx.app)?).unwrap_or_else(|_| downloads_root(&ctx.app).unwrap_or_default());
    let allowed = canonical.starts_with(&downloads)
        || ctx.artifacts.iter().any(|artifact| {
            Path::new(&artifact.path)
                .parent()
                .and_then(|parent| dunce::canonicalize(parent).ok())
                .is_some_and(|parent| parent == canonical)
        });
    if !allowed {
        return Err("For safety, the assistant opens only folders under Downloads or folders it created for you.".into());
    }
    ctx.app
        .opener()
        .open_path(canonical.to_string_lossy(), None::<&str>)
        .map_err(|error| format!("Windows could not open the folder. {error}"))?;
    Ok(format!("Opened folder {}.", canonical.to_string_lossy()))
}

fn run_mcp_call(ctx: &RunCtx, connector_query: &str, tool: &str, arguments: Option<&Value>) -> Result<String, String> {
    if !ctx.controls.allow_connectors {
        return Err("Connectors are disabled by the admin.".into());
    }
    let root = assistant_root(&ctx.app)?;
    let query = connector_query.trim().to_lowercase();
    let connector = load_connectors(&root)
        .into_iter()
        .find(|row| row.enabled && (row.id == connector_query || row.name.to_lowercase() == query || row.name.to_lowercase().contains(&query)))
        .ok_or("The connector was not found or is disabled.")?;
    let mut session = McpSession::new(&connector.url, connector_token(&root, &connector.id))?;
    let result = session.call_tool(tool, arguments.cloned().unwrap_or_else(|| json!({})))?;
    let text = compact_mcp_content(&result);
    let text = if text.is_empty() { serde_json::to_string(&result).unwrap_or_default() } else { text };
    Ok(format!("{} returned: {}", connector.name, text.chars().take(3000).collect::<String>()))
}

fn execute_action(ctx: &mut RunCtx, action: &PlanAction) -> ToolRun {
    let name = match action {
        PlanAction::Download { .. } => "download",
        PlanAction::CreateReels { .. } => "create_reels",
        PlanAction::OpenBrowser { .. } => "open_browser",
        PlanAction::OpenFolder { .. } => "open_folder",
        PlanAction::McpCall { .. } => "mcp_call",
    };
    let result = match action {
        PlanAction::Download { url, mode, folder } => run_download(ctx, url, mode.as_deref(), folder.as_deref()),
        PlanAction::CreateReels { .. } => run_create_reels(ctx, action),
        PlanAction::OpenBrowser { platform, page_url } => run_open_browser(ctx, platform, page_url.as_deref()),
        PlanAction::OpenFolder { path } => run_open_folder(ctx, path),
        PlanAction::McpCall { connector, tool, arguments } => run_mcp_call(ctx, connector, tool, arguments.as_ref()),
    };
    match result {
        Ok(summary) => {
            ctx.audit(name, &summary);
            ToolRun { tool: name.into(), ok: true, summary }
        }
        Err(error) => {
            ctx.audit(name, &format!("failed: {error}"));
            ToolRun { tool: name.into(), ok: false, summary: error }
        }
    }
}

fn chat_impl(app: &AppHandle, text: &str) -> Result<AssistantView, String> {
    let root = assistant_root(app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    let controls = admin::controls(app);
    if !controls.assistant_enabled {
        return Err("The assistant is disabled by the admin.".into());
    }
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_TEXT {
        return Err("Type a request first (8000 characters or fewer).".into());
    }
    let config = load_config(&root);
    let key = get_key(&root);
    let mut conversation: Conversation = read_json(&root.join("conversation.json"));
    let user_message = ChatMessage {
        id: Uuid::new_v4().to_string(),
        role: "user".into(),
        text: text.to_string(),
        tool_runs: Vec::new(),
        artifacts: Vec::new(),
        post: None,
        created_at: now_ms(),
    };
    conversation.messages.push(user_message);
    let downloads_display = downloads_root(app)?.join("XEN Assistant").to_string_lossy().into_owned();
    let actor = format!("assistant ({})", actor_email(app));
    let mut ctx = RunCtx {
        app: app.clone(),
        actor,
        controls,
        artifacts: Vec::new(),
        runs: Vec::new(),
        last_video: None,
        downloads_display,
        connector_tools: Vec::new(),
    };
    if ctx.controls.allow_connectors && ctx.controls.allow_remote_ai && config.ai_enabled && key.is_some() && !config.base_url.is_empty() && !config.model.is_empty() {
        for connector in load_connectors(&root).into_iter().filter(|row| row.enabled).take(5) {
            if let Ok(mut session) = McpSession::new(&connector.url, connector_token(&root, &connector.id)) {
                if let Ok(tools) = session.list_tools() {
                    for tool in tools.into_iter().take(30) {
                        ctx.connector_tools.push((connector.name.clone(), tool.name, tool.description));
                    }
                }
            }
        }
    }
    let mut used_remote = false;
    let mut plan = if ctx.controls.allow_remote_ai && config.ai_enabled {
        if let Some(key) = key.as_deref() {
            if !config.base_url.is_empty() && !config.model.is_empty() {
                match call_remote_ai(&ctx, &config, key, text, &conversation.messages) {
                    Ok(plan) => {
                        used_remote = true;
                        plan
                    }
                    Err(error) => {
                        ctx.runs.push(ToolRun { tool: "remote_ai".into(), ok: false, summary: error });
                        local_plan(text)
                    }
                }
            } else {
                local_plan(text)
            }
        } else {
            local_plan(text)
        }
    } else {
        local_plan(text)
    };
    if plan.actions.len() > MAX_ACTIONS {
        plan.actions.truncate(MAX_ACTIONS);
    }
    let mut summaries: Vec<String> = Vec::new();
    for action in &plan.actions {
        let run = execute_action(&mut ctx, action);
        summaries.push(run.summary.clone());
        ctx.runs.push(run);
    }
    let mut reply = plan.say.trim().to_string();
    if reply.is_empty() {
        reply = if summaries.is_empty() { "Done.".into() } else { "Done.".into() };
    }
    if !summaries.is_empty() {
        reply.push_str("\n\n");
        reply.push_str(&summaries.join("\n"));
        if used_remote {
            reply.push_str("\n\n(Planned with your configured AI endpoint.)");
        }
    } else if !used_remote && plan.actions.is_empty() {
        reply = plan.say;
    }
    let mut post = plan.post;
    if post.is_none() && !ctx.artifacts.iter().any(|artifact| artifact.kind == "video") {
        // no post draft for non-media actions
    }
    if let Some(draft) = post.as_mut() {
        if draft.platform.is_empty() {
            draft.platform = detect_platform(text).to_string();
        }
        if draft.video_path.is_empty() {
            draft.video_path = ctx
                .last_video
                .clone()
                .or_else(|| ctx.artifacts.iter().find(|artifact| artifact.kind == "video").map(|artifact| artifact.path.clone()))
                .unwrap_or_default();
        }
        if draft.caption.trim().is_empty() {
            draft.caption = format!("New video\n\nWatch the full series. Follow for more.");
        }
        if draft.hashtags.trim().is_empty() {
            draft.hashtags = make_hashtags(&draft.caption, &draft.platform);
        }
    }
    let assistant_message = ChatMessage {
        id: Uuid::new_v4().to_string(),
        role: "assistant".into(),
        text: reply,
        tool_runs: ctx.runs.clone(),
        artifacts: ctx.artifacts.clone(),
        post,
        created_at: now_ms(),
    };
    conversation.messages.push(assistant_message);
    if conversation.messages.len() > MAX_MESSAGES {
        let keep = conversation.messages.len() - MAX_MESSAGES;
        conversation.messages.drain(0..keep);
    }
    write_json(&root.join("conversation.json"), &conversation)?;
    build_view(app, &root)
}

#[tauri::command]
pub(crate) async fn assistant_chat(app: AppHandle, text: String) -> Result<AssistantView, String> {
    tauri::async_runtime::spawn_blocking(move || chat_impl(&app, &text))
        .await
        .map_err(|_| "The assistant stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub(crate) async fn assistant_open_path(app: AppHandle, path: String) -> Result<(), String> {
    let input = PathBuf::from(path.trim().trim_matches('"'));
    if !crate::is_normal_windows_path(&input) || !input.exists() {
        return Err("The file or folder was not found.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let canonical = dunce::canonicalize(&input).map_err(|_| "The file or folder could not be opened.".to_string())?;
        if canonical.is_dir() {
            app.opener()
                .open_path(canonical.to_string_lossy(), None::<&str>)
                .map_err(|error| format!("Windows could not open the folder. {error}"))
        } else {
            app.opener()
                .reveal_item_in_dir(canonical)
                .map_err(|error| format!("Windows could not show the file. {error}"))
        }
    })
    .await
    .map_err(|_| "The Windows shell action stopped unexpectedly.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_planner_understands_numbered_reels() {
        let plan = local_plan("Split \"C:\\no-such-file.mp4\" into 5 reels titled \"Zoo Reel\" for Facebook");
        assert_eq!(plan.actions.len(), 1);
        match &plan.actions[0] {
            PlanAction::CreateReels { count, style, title, .. } => {
                assert_eq!(*count, Some(5));
                assert_eq!(style.as_deref(), Some("reel"));
                assert_eq!(title.as_deref(), Some("Zoo Reel"));
            }
            other => panic!("unexpected action {other:?}"),
        }
        assert_eq!(plan.post.as_ref().unwrap().platform, "facebook");
    }

    #[test]
    fn local_planner_understands_seconds_and_season_labels() {
        let plan = local_plan("make 30 second episodes from \"C:\\no-such-file.mp4\" season 2 with 4 episodes per season");
        match &plan.actions[0] {
            PlanAction::CreateReels { part_seconds, style, start_season, episodes_per_season, .. } => {
                assert_eq!(*part_seconds, Some(30.0));
                assert_eq!(style.as_deref(), Some("season"));
                assert_eq!(*start_season, Some(2));
                assert_eq!(*episodes_per_season, Some(4));
            }
            other => panic!("unexpected action {other:?}"),
        }
    }

    #[test]
    fn part_labels_are_numbered_and_ordered() {
        assert_eq!(part_label("Zoo", "reel", 0, 1, 1, 10), "Zoo Reel 1");
        assert_eq!(part_label("Zoo", "movie", 1, 2, 1, 10), "Zoo Movie 3");
        assert_eq!(part_label("Zoo", "season", 0, 1, 1, 2), "Zoo S01E01");
        assert_eq!(part_label("Zoo", "season", 2, 1, 1, 2), "Zoo S02E01");
        assert_eq!(part_label("Zoo", "episode", 2, 5, 1, 10), "Zoo Episode 7");
        assert_eq!(part_label("Zoo Reel", "reel", 1, 1, 1, 10), "Zoo Reel 2");
    }

    #[test]
    fn segments_split_by_count_or_length() {
        let count = segment_parts(21_900, Some(4), None).unwrap();
        assert_eq!(count.len(), 4);
        assert_eq!(count[0].0, 0);
        assert_eq!(count.last().unwrap().1, 21_900);
        let length = segment_parts(21_900, None, Some(10.0)).unwrap();
        assert_eq!(length.len(), 3);
        assert_eq!(length[2].1, 21_900);
        assert!(segment_parts(21_900, None, Some(0.5)).is_err());
    }

    #[test]
    fn ai_plan_parser_accepts_fenced_json() {
        let plan = parse_ai_plan("```json\n{\"say\":\"Ready\",\"actions\":[{\"action\":\"download\",\"url\":\"https://example.com/a\",\"mode\":\"best\"}]}\n```").unwrap();
        assert_eq!(plan.say, "Ready");
        assert_eq!(plan.actions.len(), 1);
    }
}
