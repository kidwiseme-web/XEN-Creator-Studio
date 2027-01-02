//! XEN Assistant: a production assistant that can work with local tools.
//! It plans with the built-in local planner, or with a user-configured OpenAI-compatible model.
//! Every tool action runs on the local machine and is recorded in the admin audit log.

use crate::admin::{self, Controls};
use crate::browser;
use crate::studio::{reframe, ExportPreset};
use crate::{engine, process, queue_store, AppState, Entry};
use base64::{engine::general_purpose::{STANDARD as BASE64, URL_SAFE_NO_PAD}, Engine as _};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{ErrorKind, Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    ptr,
    sync::{
        atomic::AtomicBool,
        Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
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
const MAX_ATTACHMENTS: usize = 6;
const MAX_JOBS: usize = 100;
const MAX_ATTACHMENT_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;
const OLLAMA_TAGS_URL: &str = "http://127.0.0.1:11434/api/tags";
const OLLAMA_BASE_URL: &str = "http://127.0.0.1:11434/v1";
const FREEBUFF_BASE_URL: &str = "https://api.freebuff.page/v1";
const CLAUDE_BASE_URL: &str = "https://api.anthropic.com/v1";
const CHATGPT_BASE_URL: &str = "https://api.openai.com/v1";

pub(crate) struct Assistant {
    pub(crate) lock: Mutex<()>,
    pub(crate) browser: Mutex<Option<PendingBrowserPost>>,
}

pub(crate) struct PendingBrowserPost {
    session: browser::ChromiumSession,
    videos: Vec<String>,
    index: usize,
    caption: String,
    hashtags: String,
    page: String,
    state: browser::BrowserState,
}

impl Assistant {
    pub(crate) fn new() -> Self {
        Self { lock: Mutex::new(()), browser: Mutex::new(None) }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Profile {
    base_url: String,
    model: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Config {
    provider: String,
    base_url: String,
    model: String,
    ai_enabled: bool,
    profiles: HashMap<String, Profile>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            provider: "auto".into(),
            base_url: String::new(),
            model: String::new(),
            ai_enabled: false,
            profiles: HashMap::new(),
        }
    }
}

struct ProviderPreset {
    id: &'static str,
    name: &'static str,
    subtitle: &'static str,
    description: &'static str,
    kind: &'static str,
    base_url: &'static str,
    requires_key: bool,
    key_url: Option<&'static str>,
}

fn provider_presets() -> Vec<ProviderPreset> {
    vec![
        ProviderPreset {
            id: "builtin",
            name: "Built-in local planner",
            subtitle: "No key, no model",
            description: "Rule-based planner for downloads, reel splits, labels, captions, folder and browser actions. Works offline.",
            kind: "builtin",
            base_url: "",
            requires_key: false,
            key_url: None,
        },
        ProviderPreset {
            id: "freebuff",
            name: "FreeBuff API",
            subtitle: "OpenAI-compatible gateway",
            description: "Use a FreeBuff Developer API key with the OpenAI-compatible model gateway.",
            kind: "openai",
            base_url: FREEBUFF_BASE_URL,
            requires_key: true,
            key_url: Some("https://freebuff.com/account/api"),
        },
        ProviderPreset {
            id: "claude",
            name: "Cloud (Claude API)",
            subtitle: "Anthropic cloud",
            description: "Use an Anthropic API key with Claude models.",
            kind: "anthropic",
            base_url: CLAUDE_BASE_URL,
            requires_key: true,
            key_url: Some("https://console.anthropic.com/settings/keys"),
        },
        ProviderPreset {
            id: "chatgpt",
            name: "ChatGPT (OpenAI API)",
            subtitle: "OpenAI cloud",
            description: "Use an OpenAI API key with ChatGPT models.",
            kind: "openai",
            base_url: CHATGPT_BASE_URL,
            requires_key: true,
            key_url: Some("https://platform.openai.com/api-keys"),
        },
        ProviderPreset {
            id: "ollama",
            name: "Ollama (local models)",
            subtitle: "Detected on this PC",
            description: "Use models already installed in Ollama on this computer. No API key is needed.",
            kind: "ollama",
            base_url: OLLAMA_BASE_URL,
            requires_key: false,
            key_url: None,
        },
        ProviderPreset {
            id: "custom",
            name: "Custom endpoint",
            subtitle: "Any OpenAI-compatible API",
            description: "Connect any OpenAI-compatible chat endpoint. HTTPS is required except for localhost.",
            kind: "openai",
            base_url: "",
            requires_key: false,
            key_url: None,
        },
    ]
}

fn preset_for(id: &str) -> Option<ProviderPreset> {
    provider_presets().into_iter().find(|preset| preset.id == id)
}

#[derive(Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OllamaStatus {
    pub running: bool,
    pub installed: bool,
    pub models: Vec<String>,
    pub message: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProviderView {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub description: String,
    pub kind: String,
    pub base_url: String,
    pub model: String,
    pub models: Vec<String>,
    pub has_key: bool,
    pub requires_key: bool,
    pub key_url: Option<String>,
    pub available: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Attachment {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub size: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttachmentView {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub size: u64,
    pub preview: Option<String>,
}

fn empty_attachment() -> Vec<Attachment> {
    Vec::new()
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

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ToolRun {
    pub tool: String,
    pub ok: bool,
    pub summary: String,
    #[serde(default)]
    pub job_id: Option<String>,
    #[serde(default)]
    pub undoable: bool,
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
    #[serde(default = "empty_attachment")]
    pub attachments: Vec<Attachment>,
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
    pub selected_provider: String,
    pub provider: String,
    pub provider_name: String,
    pub base_url: String,
    pub model: String,
    pub providers: Vec<ProviderView>,
    pub ollama: OllamaStatus,
    pub connectors: Vec<ConnectorView>,
    pub catalog: Vec<CatalogItem>,
    pub messages: Vec<ChatMessage>,
    pub browser: browser::BrowserState,
    pub downloads_folder: String,
    pub pending: Option<PendingView>,
    pub jobs: Vec<JobEntry>,
}

#[derive(Clone, Deserialize, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase", default)]
struct Plan {
    say: String,
    actions: Vec<PlanAction>,
    post: Option<PostDraft>,
}

#[derive(Clone, Deserialize, Debug, Serialize)]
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
        captions: Option<bool>,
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
    PublishFacebook {
        page: Option<String>,
        create_page: Option<bool>,
    },
    UseAsset {
        name: String,
        asset_id: String,
        title: String,
        kind: String,
    },
    Registry {
        action_id: String,
        inputs: BTreeMap<String, String>,
        #[serde(default)]
        captions: Option<bool>,
    },
}


#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ActionOutcome {
    pub summary: String,
    pub outputs: Vec<String>,
    pub undo_token: Option<String>,
    pub undoable: bool,
    pub undo_note: String,
}

impl ActionOutcome {
    pub(crate) fn plain(summary: String, outputs: Vec<String>) -> Self {
        Self { summary, outputs, undo_token: None, undoable: false, undo_note: String::new() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct PreviewAction {
    pub action: String,
    pub title: String,
    pub summary: String,
    pub inputs: Vec<String>,
    pub output_folder: String,
    pub outputs: Vec<String>,
    pub output_count: usize,
    pub files_note: String,
    pub estimate: String,
    pub undoable: bool,
    pub undo_note: String,
    pub warning: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct PlannedClip {
    path: String,
    label: String,
    format: String,
    start_ms: u64,
    end_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", rename_all_fields = "camelCase", deny_unknown_fields)]
pub(crate) enum PreparedAction {
    Download {
        url: String,
        mode: String,
        folder: String,
    },
    CreateReels {
        input: String,
        title: String,
        style: String,
        start_number: u32,
        start_season: u32,
        per_season: u32,
        count: Option<u32>,
        part_seconds: Option<f64>,
        formats: Vec<String>,
        smart_reframe: bool,
        folder: String,
        outputs: Vec<PlannedClip>,
        fail_reason: Option<String>,
        dynamic: bool,
        captions: bool,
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
    PublishFacebook {
        page: Option<String>,
        create_page: bool,
    },
    StudioAsset {
        asset_action: String,
        asset_id: String,
    },
    Registry {
        action_id: String,
        inputs: BTreeMap<String, String>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct PendingFile {
    id: String,
    created_at: u64,
    prompt: String,
    say: String,
    post: Option<PostDraft>,
    attachments: Vec<Attachment>,
    used_model: Option<String>,
    planning_runs: Vec<ToolRun>,
    preview: Vec<PreviewAction>,
    actions: Vec<PreparedAction>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingView {
    pub id: String,
    pub created_at: u64,
    pub prompt: String,
    pub say: String,
    pub notes: Vec<String>,
    pub actions: Vec<PreviewAction>,
    pub post: Option<PostDraft>,
    pub used_model: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct JobEntry {
    pub id: String,
    pub at: u64,
    pub prompt: String,
    pub action: String,
    pub action_title: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub output_folder: String,
    pub ok: bool,
    pub summary: String,
    pub undoable: bool,
    pub undo_note: String,
    pub undone_at: Option<u64>,
    pub undo_summary: Option<String>,
    #[serde(default)]
    pub undo_token: Option<String>,
}

struct PreviewEnv {
    downloads_dir: PathBuf,
    last_video: Option<String>,
    recent_videos: Vec<String>,
    allow_downloads: bool,
    allow_exports: bool,
    allow_browser_open: bool,
    allow_connectors: bool,
    smart_reframe: bool,
}

struct PreparedPlan {
    preview: Vec<PreviewAction>,
    actions: Vec<PreparedAction>,
}

fn fmt_len(seconds: f64) -> String {
    let total = seconds.max(0.0);
    let minutes = (total / 60.0).floor() as u64;
    let rest = total - minutes as f64 * 60.0;
    format!("{}:{:04.1}", minutes, rest)
}

fn set_fail(warning: &mut String, message: impl Into<String>) {
    if warning.is_empty() {
        *warning = format!("This will fail: {}", message.into());
    }
}

fn download_preview_warning(env: &PreviewEnv, url: &str, mode: &str, folder: &str) -> String {
    let mut warning = String::new();
    if !env.allow_downloads {
        set_fail(&mut warning, "Downloads are disabled for the assistant by the admin.");
    } else if let Err(error) = engine::validate_url(url) {
        set_fail(&mut warning, error);
    }
    if warning.is_empty() && !matches!(mode, "best" | "mp4" | "mp3" | "m4a") {
        set_fail(&mut warning, format!("Unknown download mode \"{mode}\". Use best, mp4, mp3 or m4a."));
    }
    if warning.is_empty() && !folder.trim().is_empty() {
        let path = PathBuf::from(folder);
        if !crate::is_normal_windows_path(&path) {
            set_fail(&mut warning, "Choose a full folder path on a local drive.");
        } else if path.exists() && !path.is_dir() {
            set_fail(&mut warning, "The output path is a file, not a folder.");
        }
    }
    warning
}

fn reframe_preview_note(smart_reframe: bool, formats: &[String], planned: &[PlannedClip]) -> String {
    let applicable = formats.iter().any(|format| matches!(format.as_str(), "vertical" | "square"));
    if !smart_reframe {
        return "Smart reframe: off.".into();
    }
    if !applicable {
        return "Smart reframe: on (wide stays unchanged).".into();
    }
    let samples: u32 = planned
        .iter()
        .filter(|clip| matches!(clip.format.as_str(), "vertical" | "square"))
        .map(|clip| {
            reframe::expected_samples_ms(clip.start_ms, clip.end_ms)
        })
        .sum();
    if samples == 0 {
        "Smart reframe: on (subject follows; sample count is set when the clip length is known).".into()
    } else {
        format!("Smart reframe: on (subject follows, {samples} samples at 2 per second).")
    }
}

fn preview_from_action_preview(preview: crate::studio_actions::ActionPreview) -> PreviewAction {
    PreviewAction {
        action: preview.action,
        title: preview.title,
        summary: preview.summary,
        inputs: preview.inputs,
        output_folder: preview.output_folder,
        outputs: preview.outputs,
        output_count: preview.output_count,
        files_note: preview.files_note,
        estimate: preview.estimate,
        undoable: preview.undoable,
        undo_note: preview.undo_note,
        warning: preview.warning,
    }
}

fn registry_warning_preview(action: &str, title: &str, message: &str) -> PreviewAction {
    PreviewAction {
        action: action.into(),
        title: title.into(),
        summary: format!("{} cannot run yet: {message}", title),
        inputs: Vec::new(),
        output_folder: String::new(),
        outputs: Vec::new(),
        output_count: 0,
        files_note: "0 files. This step cannot run yet.".into(),
        estimate: "Fix the input or setting named in this warning, then preview again.".into(),
        undoable: false,
        undo_note: "Nothing runs, so there is nothing to undo.".into(),
        warning: message.into(),
    }
}

fn plan_action_for_registry(action: &str, inputs: &BTreeMap<String, String>) -> Result<PlanAction, String> {
    let get = |name: &str| inputs.get(name).map(|value| value.trim().to_string()).filter(|value| !value.is_empty());
    match action {
        "download" => Ok(PlanAction::Download {
            url: get("url").ok_or("Missing required input \"url\" for Download a link.")?,
            mode: get("mode"),
            folder: get("folder"),
        }),
        "create_reels" => {
            let formats = get("formats").map(|raw| {
                raw.split(',').map(|item| item.trim().to_lowercase()).filter(|item| !item.is_empty()).collect::<Vec<_>>()
            });
            let count = get("count").and_then(|value| value.parse::<u32>().ok());
            let part_seconds = get("part_seconds").and_then(|value| value.parse::<f64>().ok());
            Ok(PlanAction::CreateReels {
                input: Some(get("input").ok_or("Missing required input \"input\" for Split into clips.")?),
                title: get("title"),
                count,
                part_seconds,
                style: get("style").or_else(|| Some("reel".into())),
                start_number: get("start_number").and_then(|v| v.parse::<u32>().ok()),
                start_season: get("start_season").and_then(|v| v.parse::<u32>().ok()),
                episodes_per_season: get("episodes_per_season").and_then(|v| v.parse::<u32>().ok()),
                formats,
                output_folder: get("output_folder"),
                captions: get("captions").map(|v| matches!(v.to_lowercase().as_str(), "yes" | "true" | "on" | "1")),
            })
        }
        "open_browser" => Ok(PlanAction::OpenBrowser {
            platform: get("platform").unwrap_or_else(|| "youtube".into()),
            page_url: get("page_url"),
        }),
        "open_folder" => Ok(PlanAction::OpenFolder {
            path: get("path").ok_or("Missing required input \"path\" for Open folder.")?,
        }),
        "mcp_call" => {
            let arguments = match get("arguments") {
                Some(raw) => Some(serde_json::from_str::<Value>(&raw).map_err(|_| "The arguments input must be valid JSON, for example {\"query\":\"x\"}.")?),
                None => None,
            };
            Ok(PlanAction::McpCall {
                connector: get("connector").ok_or("Missing required input \"connector\" for Call connector tool.")?,
                tool: get("tool").ok_or("Missing required input \"tool\" for Call connector tool.")?,
                arguments,
            })
        }
        "publish_facebook" => Ok(PlanAction::PublishFacebook {
            page: get("page"),
            create_page: get("create_page").map(|v| matches!(v.to_lowercase().as_str(), "yes" | "true" | "on" | "1")),
        }),
        _ => Err(format!("Action \"{action}\" is not an Assistant action.")),
    }
}

pub(crate) fn preview_env_for_app(app: &AppHandle, smart_reframe: bool) -> PreviewEnv {
    let controls = admin::controls(app);
    PreviewEnv {
        downloads_dir: downloads_root(app).map(|root| root.join("XEN Assistant")).unwrap_or_else(|_| PathBuf::from(".")),
        last_video: None,
        recent_videos: Vec::new(),
        allow_downloads: controls.allow_downloads,
        allow_exports: controls.allow_exports,
        allow_browser_open: controls.allow_browser_open,
        allow_connectors: controls.allow_connectors,
        smart_reframe,
    }
}

pub(crate) fn prepare_registry_call(
    app: &AppHandle,
    action: &str,
    inputs: &BTreeMap<String, String>,
) -> Result<(PreviewAction, PreparedAction), String> {
    let spec = crate::studio_actions::registry_spec(action)?;
    let studio = app.state::<crate::studio::Studio>();
    if crate::studio_actions::is_project_asset_action(action) || action == crate::studio_actions::POST_PUBLISH || action == crate::studio_actions::EXTERNAL_IMPORT || action == crate::studio_actions::TOOL_CHECK || action == crate::studio_actions::TRANSLATE_DUB {
        match crate::studio_actions::registry_preview(app, &studio, action, inputs) {
            Ok(preview) => Ok((preview_from_action_preview(preview), PreparedAction::Registry { action_id: action.into(), inputs: inputs.clone() })),
            Err(error) => Ok((registry_warning_preview(action, &spec.title, &error), PreparedAction::Registry { action_id: action.into(), inputs: inputs.clone() })),
        }
    } else {
        let mapped = match plan_action_for_registry(action, inputs) {
            Ok(mapped) => mapped,
            Err(error) => return Ok((registry_warning_preview(action, &spec.title, &error), PreparedAction::Registry { action_id: action.into(), inputs: inputs.clone() })),
        };
        let smart_reframe = app.state::<AppState>().smart_reframe();
        let env = preview_env_for_app(app, smart_reframe);
        let tools = engine::Tools::detect();
        let probe = |path: &Path| -> Result<f64, String> {
            match &tools {
                Ok(tools) => probe_duration(tools, path),
                Err(error) => Err(error.clone()),
            }
        };
        let plan = Plan { say: String::new(), actions: vec![mapped], post: None };
        let prepared = build_preview(&plan, &env, &probe, None);
        let preview = prepared.preview.into_iter().next().unwrap_or_else(|| registry_warning_preview(action, &spec.title, "The action preview could not be built."));
        let action_item = prepared.actions.into_iter().next().unwrap_or_else(|| PreparedAction::Registry { action_id: action.into(), inputs: inputs.clone() });
        Ok((preview, action_item))
    }
}

pub(crate) fn execute_registry_call(
    ctx: &mut RunCtx,
    action: &str,
    inputs: &BTreeMap<String, String>,
) -> Result<ActionOutcome, String> {
    if crate::studio_actions::is_project_asset_action(action) || action == crate::studio_actions::POST_PUBLISH || action == crate::studio_actions::EXTERNAL_IMPORT || action == crate::studio_actions::TOOL_CHECK || action == crate::studio_actions::TRANSLATE_DUB {
        let studio = ctx.app.state::<crate::studio::Studio>();
        return crate::studio_actions::dispatch_registry_call(&ctx.app, &studio, action, inputs);
    }
    let mapped = plan_action_for_registry(action, inputs)?;
    let smart_reframe = ctx.app.state::<AppState>().smart_reframe();
    let env = PreviewEnv {
        downloads_dir: downloads_root(&ctx.app)?.join("XEN Assistant"),
        last_video: ctx.last_video.clone(),
        recent_videos: ctx.recent_videos.clone(),
        allow_downloads: ctx.controls.allow_downloads,
        allow_exports: ctx.controls.allow_exports,
        allow_browser_open: ctx.controls.allow_browser_open,
        allow_connectors: ctx.controls.allow_connectors,
        smart_reframe,
    };
    let tools = engine::Tools::detect();
    let probe = |path: &Path| -> Result<f64, String> {
        match &tools {
            Ok(tools) => probe_duration(tools, path),
            Err(error) => Err(error.clone()),
        }
    };
    let plan = Plan { say: String::new(), actions: vec![mapped], post: None };
    let prepared = build_preview(&plan, &env, &probe, None);
    let Some(first) = prepared.actions.into_iter().next() else {
        let warning = prepared.preview.into_iter().next().map(|item| item.warning).filter(|warning| !warning.is_empty());
        return Err(warning.unwrap_or_else(|| "The action could not be prepared. Check its inputs and try again.".into()));
    };
    crate::studio_actions::dispatch_prepared(ctx, &first, None)
}

fn build_preview(plan: &Plan, env: &PreviewEnv, probe: &dyn Fn(&Path) -> Result<f64, String>, app: Option<&AppHandle>) -> PreparedPlan {
    let mut preview: Vec<PreviewAction> = Vec::new();
    let mut actions: Vec<PreparedAction> = Vec::new();
    let mut last_video = env.last_video.clone();
    let mut made_reels: Vec<String> = Vec::new();
    let mut recent_videos = env.recent_videos.clone();
    let mut after_download = false;
    for action in &plan.actions {
        match action {
            PlanAction::Download { url, mode, folder } => {
                let mode_value = mode.clone().unwrap_or_else(|| "best".into());
                let requested_folder = folder.as_deref().map(str::trim).unwrap_or("");
                let folder_path = if requested_folder.is_empty() {
                    env.downloads_dir.join("downloads")
                } else {
                    PathBuf::from(requested_folder)
                };
                let folder_text = folder_path.to_string_lossy().into_owned();
                let warning = download_preview_warning(env, url, &mode_value, requested_folder);
                preview.push(PreviewAction {
                    action: "download".into(),
                    title: "Download media".into(),
                    summary: format!("Download the link in {mode_value} mode into {folder_text}."),
                    inputs: vec![url.clone()],
                    output_folder: folder_text.clone(),
                    outputs: Vec::new(),
                    output_count: 1,
                    files_note: "1 file. The site sets the file name, so XEN cannot show it before the download.".into(),
                    estimate: "Size and length come from the site. XEN does not know them before the download.".into(),
                    undoable: false,
                    undo_note: "A download cannot be undone. If you do not want the file, delete it yourself.".into(),
                    warning,
                });
                actions.push(PreparedAction::Download { url: url.clone(), mode: mode_value, folder: folder_text });
                after_download = true;
                last_video = None;
            }
            PlanAction::CreateReels { input, title, count, part_seconds, style, start_number, start_season, episodes_per_season, formats, output_folder, captions } => {
                let raw = input.clone().unwrap_or_default();
                let wants_last = raw.trim().is_empty() || raw.trim() == "@last";
                let input_text = if wants_last { last_video.clone() } else { Some(raw.clone()) };
                let dynamic = wants_last && input_text.is_none() && after_download;
                let mut warning = String::new();
                if !env.allow_exports {
                    set_fail(&mut warning, "Exports are disabled for the assistant by the admin.");
                }
                if warning.is_empty() {
                    if let Some(app) = app {
                        if let Ok(snapshot) = crate::tooling::cached(app) {
                            if !snapshot.ffmpeg_ready {
                                let detail = snapshot
                                    .tool("ffmpeg")
                                    .map(|tool| if tool.fix.is_empty() { tool.status.clone() } else { format!("{} {}", tool.status, tool.fix) })
                                    .unwrap_or_else(|| "FFmpeg was not found.".into());
                                set_fail(&mut warning, &format!("Export needs FFmpeg. {detail}"));
                            }
                        }
                    }
                }
                let style_value = style.clone().unwrap_or_else(|| "reel".into());
                if warning.is_empty() && !matches!(style_value.as_str(), "reel" | "episode" | "part" | "movie" | "season") {
                    set_fail(&mut warning, "Unknown label style. Use reel, episode, part, movie or season.");
                }
                let start_number_value = start_number.unwrap_or(1).clamp(1, 9999);
                let start_season_value = start_season.unwrap_or(1).clamp(1, 99);
                let per_season_value = episodes_per_season.unwrap_or(10).clamp(1, 500);
                let mut chosen_formats = formats.clone().unwrap_or_else(|| vec!["vertical".into()]);
                if chosen_formats.is_empty() {
                    chosen_formats.push("vertical".into());
                }
                for format in &chosen_formats {
                    if warning.is_empty() && !matches!(format.as_str(), "vertical" | "square" | "widescreen") {
                        set_fail(&mut warning, "Formats must be vertical, square or widescreen.");
                    }
                }
                chosen_formats.sort();
                chosen_formats.dedup();
                let title_text = title.clone().unwrap_or_default();
                let input_path = input_text.as_ref().map(|value| PathBuf::from(value.trim().trim_matches('"')));
                if input_path.is_none() && !dynamic {
                    set_fail(&mut warning, "There is no downloaded or local video to split yet. Attach a video or give its full path.");
                }
                if warning.is_empty() {
                    if let Some(path) = &input_path {
                        if !crate::is_normal_windows_path(path) || !path.is_file() {
                            set_fail(&mut warning, "The input video was not found. Give a full local file path.");
                        }
                    }
                }
                let display_title = if title_text.trim().is_empty() {
                    input_path.as_ref().and_then(|path| path.file_stem()).and_then(|value| value.to_str()).unwrap_or("Video").to_string()
                } else {
                    title_text.trim().chars().take(60).collect()
                };
                let safe_title = safe_part(&display_title, "XEN-Assistant", 32);
                let requested_output = output_folder.as_deref().map(str::trim).filter(|value| !value.is_empty());
                let folder_path = match requested_output {
                    Some(raw_folder) => {
                        let path = PathBuf::from(raw_folder);
                        if warning.is_empty() && !crate::is_normal_windows_path(&path) {
                            set_fail(&mut warning, "Choose a full output folder path on a local drive.");
                        } else if warning.is_empty() && path.exists() && !path.is_dir() {
                            set_fail(&mut warning, "The output path is a file, not a folder.");
                        }
                        path
                    }
                    None => unique_folder(&env.downloads_dir, &format!("{safe_title}-{}", &Uuid::new_v4().simple().to_string()[..4])),
                };
                let folder_text = folder_path.to_string_lossy().into_owned();
                if dynamic {
                    let count_text = count.map(|value| value.to_string()).unwrap_or_else(|| "several".into());
                    preview.push(PreviewAction {
                        action: "create_reels".into(),
                        title: "Split into clips".into(),
                        summary: format!("Split the downloaded video into {count_text} numbered {style_value} clips in {folder_text}. {}", reframe_preview_note(env.smart_reframe, &chosen_formats, &[])),
                        inputs: vec!["The video from the download above".into()],
                        output_folder: folder_text,
                        outputs: Vec::new(),
                        output_count: 0,
                        files_note: "The clip count and file names are set after the download finishes. XEN lists them in the job log then.".into(),
                        estimate: "Length and size are known after the download.".into(),
                        undoable: true,
                        undo_note: "Undo removes only the clip files this job creates. Other files in the folder stay.".into(),
                        warning: warning.clone(),
                    });
                    actions.push(PreparedAction::CreateReels {
                        input: String::new(), title: display_title, style: style_value, start_number: start_number_value,
                        start_season: start_season_value, per_season: per_season_value, count: *count,
                        part_seconds: *part_seconds, formats: chosen_formats, smart_reframe: env.smart_reframe, folder: String::new(),
                        outputs: Vec::new(), fail_reason: None, dynamic: true, captions: captions.unwrap_or(false),
                    });
                    after_download = false;
                    continue;
                }
                let mut planned: Vec<PlannedClip> = Vec::new();
                let mut estimate = "Clip length is not known before the input video can be read.".to_string();
                if warning.is_empty() {
                    if let Some(path) = &input_path {
                        match probe(path) {
                            Ok(duration_s) => {
                                let duration_ms = (duration_s * 1000.0).round().max(1.0) as u64;
                                match segment_parts(duration_ms, *count, *part_seconds) {
                                    Ok(parts) => {
                                        if chosen_formats.len() > 3 || parts.len() * chosen_formats.len() > 100 {
                                            set_fail(&mut warning, "Keep the total output count at 100 clips or fewer.");
                                        } else {
                                            for (index, (start_ms, end_ms)) in parts.iter().enumerate() {
                                                let label = part_label(&display_title, &style_value, index, start_number_value, start_season_value, per_season_value);
                                                for format in &chosen_formats {
                                                    let stem = path.file_stem().and_then(|value| value.to_str()).unwrap_or("video");
                                                    let file_name = format!(
                                                        "XEN-{}-{}-{}.mp4",
                                                        safe_part(stem, "video", 30),
                                                        safe_part(&label, &format!("clip-{}", index + 1), 36),
                                                        format
                                                    );
                                                    let destination = unique_file(&folder_path, &file_name);
                                                    planned.push(PlannedClip {
                                                        path: destination.to_string_lossy().into_owned(),
                                                        label: label.clone(),
                                                        format: format.clone(),
                                                        start_ms: *start_ms,
                                                        end_ms: *end_ms,
                                                    });
                                                }
                                            }
                                            let total_seconds = parts.iter().map(|(start, end)| (end - start) as f64 / 1000.0).sum::<f64>() * chosen_formats.len() as f64;
                                            estimate = format!("{} clip(s) · total length about {} · file size not estimated.", planned.len(), fmt_len(total_seconds));
                                        }
                                    }
                                    Err(error) => set_fail(&mut warning, error),
                                }
                            }
                            Err(error) => set_fail(&mut warning, format!("XEN could not read the input video length. {error}")),
                        }
                    }
                }
                if !warning.is_empty() {
                    planned.clear();
                }
                let fail_reason = if warning.is_empty() { None } else { Some(warning.trim_start_matches("This will fail: ").to_string()) };
                let outputs: Vec<String> = planned.iter().map(|clip| clip.path.clone()).collect();
                let files_note = if planned.is_empty() {
                    "No file names can be listed because the input video cannot be read.".to_string()
                } else {
                    format!("{} file(s), one MP4 for each clip and format.", planned.len())
                };
                let undo_ok = warning.is_empty() && !planned.is_empty();
                let undo_note = if undo_ok {
                    "Undo removes only the clip files this job creates. Other files in the folder stay.".to_string()
                } else {
                    "Nothing is created if the job fails. A failed job has nothing to undo.".to_string()
                };
                let input_label = input_path.as_ref().map(|path| path.to_string_lossy().into_owned()).unwrap_or_else(|| "the video".into());
                let mut preview_summary = if planned.is_empty() {
                    format!("Split {} into clips in {} at {} size.", input_label, folder_text, chosen_formats.join(", "))
                } else {
                    format!("Split {} into {} clip(s) in {} at {} size.", input_label, planned.len(), folder_text, chosen_formats.join(", "))
                };
                preview_summary.push(' ');
                preview_summary.push_str(&reframe_preview_note(env.smart_reframe, &chosen_formats, &planned));
                preview.push(PreviewAction {
                    action: "create_reels".into(),
                    title: "Split into clips".into(),
                    summary: preview_summary,
                    inputs: vec![input_path.as_ref().map(|path| path.to_string_lossy().into_owned()).unwrap_or_else(|| "Missing input".into())],
                    output_folder: folder_text.clone(),
                    outputs: outputs.clone(),
                    output_count: planned.len(),
                    files_note,
                    estimate,
                    undoable: undo_ok,
                    undo_note,
                    warning: warning.clone(),
                });
                let first_output = planned.first().map(|clip| clip.path.clone());
                actions.push(PreparedAction::CreateReels {
                    input: input_path.map(|path| path.to_string_lossy().into_owned()).unwrap_or_default(),
                    title: display_title, style: style_value, start_number: start_number_value,
                    start_season: start_season_value, per_season: per_season_value, count: *count,
                    part_seconds: *part_seconds, formats: chosen_formats, smart_reframe: env.smart_reframe, folder: folder_text,
                    outputs: planned, fail_reason, dynamic: false, captions: captions.unwrap_or(false),
                });
                after_download = false;
                if let Some(first) = first_output {
                    last_video = Some(first);
                    made_reels = outputs.clone();
                    recent_videos = outputs;
                }
            }
            PlanAction::OpenBrowser { platform, page_url } => {
                let mut warning = String::new();
                if !env.allow_browser_open {
                    set_fail(&mut warning, "Opening browser pages is disabled for the assistant by the admin.");
                }
                let target = match crate::post_destination_url(platform, page_url.as_deref()) {
                    Ok(url) => url,
                    Err(error) => {
                        set_fail(&mut warning, error);
                        String::new()
                    }
                };
                preview.push(PreviewAction {
                    action: "open_browser".into(),
                    title: "Open upload page".into(),
                    summary: if target.is_empty() {
                        format!("Open the {platform} upload page in your default browser.")
                    } else {
                        format!("Open this page in your default browser: {target}")
                    },
                    inputs: if target.is_empty() { vec![platform.clone()] } else { vec![target.clone()] },
                    output_folder: String::new(),
                    outputs: Vec::new(),
                    output_count: 0,
                    files_note: "0 files. This opens a browser page only.".into(),
                    estimate: "No files change.".into(),
                    undoable: false,
                    undo_note: "Opening a browser page cannot be undone. Close the browser tab if you do not need it.".into(),
                    warning,
                });
                actions.push(PreparedAction::OpenBrowser { platform: platform.clone(), page_url: page_url.clone() });
            }
            PlanAction::OpenFolder { path } => {
                let path_text = path.trim().trim_matches('"').to_string();
                let mut warning = String::new();
                let folder = PathBuf::from(&path_text);
                if !crate::is_normal_windows_path(&folder) || !folder.is_dir() {
                    set_fail(&mut warning, "That folder was not found.");
                }
                preview.push(PreviewAction {
                    action: "open_folder".into(),
                    title: "Open folder".into(),
                    summary: format!("Open this folder in File Explorer: {path_text}"),
                    inputs: vec![path_text.clone()],
                    output_folder: String::new(),
                    outputs: Vec::new(),
                    output_count: 0,
                    files_note: "0 files. This opens a folder window only.".into(),
                    estimate: "No files change.".into(),
                    undoable: false,
                    undo_note: "Opening a folder cannot be undone. It does not change files.".into(),
                    warning,
                });
                actions.push(PreparedAction::OpenFolder { path: path_text });
            }
            PlanAction::McpCall { connector, tool, arguments } => {
                let mut warning = String::new();
                if !env.allow_connectors {
                    set_fail(&mut warning, "Connectors are disabled by the admin.");
                }
                let mut inputs = vec![format!("Connector: {connector}"), format!("Tool: {tool}")];
                if let Some(args) = arguments {
                    inputs.push(format!("Arguments: {}", serde_json::to_string(args).unwrap_or_default()));
                }
                preview.push(PreviewAction {
                    action: "mcp_call".into(),
                    title: "Run connector tool".into(),
                    summary: format!("Run the connector tool \"{tool}\" on \"{connector}\"."),
                    inputs,
                    output_folder: String::new(),
                    outputs: Vec::new(),
                    output_count: 0,
                    files_note: "0 files. This calls a connector, not a local file.".into(),
                    estimate: "No local files change. The connector may change data in the connected service.".into(),
                    undoable: false,
                    undo_note: "A connector call cannot be undone by XEN. Check the connected service if you need to change its data.".into(),
                    warning,
                });
                actions.push(PreparedAction::McpCall { connector: connector.clone(), tool: tool.clone(), arguments: arguments.clone() });
            }
            PlanAction::PublishFacebook { page, create_page } => {
                let mut videos: Vec<String> = Vec::new();
                for path in made_reels.iter().chain(recent_videos.iter()) {
                    if valid_video_path(path) && !videos.contains(path) {
                        videos.push(path.clone());
                    }
                    if videos.len() >= 20 {
                        break;
                    }
                }
                let mut warning = String::new();
                if !env.allow_browser_open {
                    set_fail(&mut warning, "Opening browser pages is disabled for the assistant by the admin.");
                }
                if videos.is_empty() {
                    set_fail(&mut warning, "No reels or videos are ready to post. Make reels or attach a video first.");
                }
                preview.push(PreviewAction {
                    action: "publish_facebook".into(),
                    title: "Prepare Facebook post".into(),
                    summary: format!(
                        "Open Chromium and upload {} reel(s) to Facebook, then fill the caption and hashtags. Nothing is published until you click Publish to Facebook in the confirmation step.",
                        videos.len()
                    ),
                    inputs: if videos.is_empty() { vec!["No reel videos found".into()] } else { videos.clone() },
                    output_folder: String::new(),
                    outputs: Vec::new(),
                    output_count: 0,
                    files_note: "0 files. This opens the browser and prepares a post.".into(),
                    estimate: "No local files change. A published post is public on Facebook.".into(),
                    undoable: false,
                    undo_note: "A Post send cannot be undone. XEN cannot remove a published post from Facebook.".into(),
                    warning,
                });
                actions.push(PreparedAction::PublishFacebook { page: page.clone(), create_page: create_page.unwrap_or(false) });
            }
            PlanAction::Registry { action_id, inputs, captions } => {
                let spec = crate::studio_actions::registry_spec(action_id).ok();
                let title = spec.as_ref().map(|item| item.title.clone()).unwrap_or_else(|| action_id.clone());
                let mut call_inputs = inputs.clone();
                if let Some(captions) = captions {
                    call_inputs.insert("captions".into(), if *captions { "yes".into() } else { "no".into() });
                }
                if let Some(handle) = app {
                    match prepare_registry_call(handle, action_id, &call_inputs) {
                        Ok((item_preview, item_action)) => {
                            preview.push(item_preview);
                            actions.push(item_action);
                        }
                        Err(error) => {
                            preview.push(registry_warning_preview(action_id, &title, &error));
                            actions.push(PreparedAction::Registry { action_id: action_id.clone(), inputs: call_inputs });
                        }
                    }
                } else {
                    preview.push(registry_warning_preview(action_id, &title, "The registry action needs the app to preview."));
                    actions.push(PreparedAction::Registry { action_id: action_id.clone(), inputs: call_inputs });
                }
            }
            PlanAction::UseAsset { name, asset_id, title, kind } => {
                let mut warning = String::new();
                if let Err(error) = crate::studio_actions::route_asset_action(name, kind) {
                    set_fail(&mut warning, error);
                }
                let (label, summary, undo_note) = match name.as_str() {
                    "asset_send_music" => ("Use as music", format!("Add {} to the Studio project on the Music track.", title), "Undo removes the music clip this action adds.".to_string()),
                    "asset_send_sfx" => ("Use as SFX", format!("Add {} to the Studio project on the Effects track.", title), "Undo removes the SFX clip this action adds.".to_string()),
                    "asset_send_logo" => ("Use as logo", format!("Set {} as the Studio watermark/logo overlay.", title), "Undo restores the previous Studio logo setting.".to_string()),
                    "asset_send_overlay" => ("Use as overlay image", format!("Add {} as a full-screen overlay over the Studio video.", title), "Undo removes the overlay image this action adds.".to_string()),
                    "asset_send_title_background" => ("Use as title background", format!("Add {} as a Studio title background image.", title), "Undo removes the title background image this action adds.".to_string()),
                    "asset_send_background" => ("Use as background clip", format!("Insert {} as the first Studio clip.", title), "Undo removes the background clip this action adds.".to_string()),
                    "asset_send_clip" => ("Add as clip", format!("Append {} as a Studio clip.", title), "Undo removes the clip this action adds.".to_string()),
                    "asset_save_copy" => ("Save a copy", format!("Copy {} to Downloads/XEN Assets.", title), "Undo removes the saved copy this job creates.".to_string()),
                    _ => ("Use asset", format!("Use {} in Studio.", title), "Undo removes the Studio change.".to_string()),
                };
                preview.push(PreviewAction {
                    action: name.clone(),
                    title: label.into(),
                    summary,
                    inputs: vec![title.clone()],
                    output_folder: "Studio project".into(),
                    outputs: Vec::new(),
                    output_count: 0,
                    files_note: "0 files. This changes the Studio project only.".into(),
                    estimate: "No files are written.".into(),
                    undoable: warning.is_empty(),
                    undo_note,
                    warning,
                });
                actions.push(PreparedAction::StudioAsset { asset_action: name.clone(), asset_id: asset_id.clone() });
            }
        }
    }
    PreparedPlan { preview, actions }
}

fn pending_path(root: &Path) -> PathBuf {
    root.join("pending-plan.json")
}

fn load_pending(root: &Path) -> Option<PendingFile> {
    let bytes = fs::read(pending_path(root)).ok()?;
    if bytes.len() > 4 * 1024 * 1024 {
        return None;
    }
    serde_json::from_slice::<PendingFile>(&bytes).ok().filter(|pending| !pending.id.is_empty() && !pending.actions.is_empty() && pending.actions.len() == pending.preview.len())
}

fn save_pending(root: &Path, pending: &PendingFile) -> Result<(), String> {
    write_json(&pending_path(root), pending)
}

fn clear_pending(root: &Path) {
    let _ = fs::remove_file(pending_path(root));
}

fn pending_view(pending: &PendingFile) -> PendingView {
    PendingView {
        id: pending.id.clone(),
        created_at: pending.created_at,
        prompt: pending.prompt.clone(),
        say: pending.say.clone(),
        notes: pending.planning_runs.iter().map(|run| format!("{}: {}", run.tool, run.summary)).collect(),
        actions: pending.preview.clone(),
        post: pending.post.clone(),
        used_model: pending.used_model.clone(),
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct JobRun {
    id: String,
    job_ids: Vec<String>,
    undone_at: Option<u64>,
}

fn runs_path(root: &Path) -> PathBuf {
    root.join("runs.json")
}

fn load_runs(root: &Path) -> Vec<JobRun> {
    let mut runs: Vec<JobRun> = read_json(&runs_path(root));
    runs.truncate(MAX_JOBS);
    runs
}

fn save_runs(root: &Path, runs: &[JobRun]) -> Result<(), String> {
    write_json(&runs_path(root), &runs.to_vec())
}

fn jobs_path(root: &Path) -> PathBuf {
    root.join("jobs.json")
}

fn load_jobs(root: &Path) -> Vec<JobEntry> {
    let mut jobs: Vec<JobEntry> = read_json(&jobs_path(root));
    jobs.truncate(MAX_JOBS);
    jobs
}

fn save_jobs(root: &Path, jobs: &[JobEntry]) -> Result<(), String> {
    write_json(&jobs_path(root), &jobs)
}

fn append_job(jobs: &mut Vec<JobEntry>, entry: JobEntry) {
    jobs.insert(0, entry);
    if jobs.len() > MAX_JOBS {
        jobs.truncate(MAX_JOBS);
    }
}

fn record_job(root: &Path, job: JobEntry) -> Result<(), String> {
    let mut jobs = load_jobs(root);
    append_job(&mut jobs, job);
    save_jobs(root, &jobs)
}

fn next_step_for(action: &str) -> &'static str {
    match action {
        "download" => "Check the link and your internet connection, then try again.",
        "create_reels" => "Check that the input video exists on this PC, then send the request again.",
        "open_browser" => "Check the browser and the admin feature controls, then try again.",
        "open_folder" => "Check that the folder exists under Downloads, then try again.",
        "mcp_call" => "Check the connector in AI and connectors, then try again.",
        "publish_facebook" => "Check the reel files and your Facebook sign-in, then try again.",
        "send_to_post" => "Check that this app can save local data, then try again.",
        _ => "Check the request and try again.",
    }
}

fn failure_summary(action: &str, error: &str) -> String {
    let reason = error.trim().trim_end_matches('.');
    format!("{reason}. Next step: {}", next_step_for(action))
}

fn job_undo_targets(job: &JobEntry) -> Result<Vec<PathBuf>, String> {
    if job.undone_at.is_some() {
        return Err("This job was already undone.".into());
    }
    if !job.ok {
        return Err("This job failed, so it made no files to undo.".into());
    }
    if !job.undoable {
        return Err(if job.undo_note.trim().is_empty() {
            "This job cannot be undone.".into()
        } else {
            format!("This job cannot be undone. {}", job.undo_note)
        });
    }
    if job.outputs.is_empty() {
        return Err("This job has no listed files to undo.".into());
    }
    let mut targets = Vec::new();
    for raw in &job.outputs {
        let path = PathBuf::from(raw.trim().trim_matches('"'));
        if !crate::is_normal_windows_path(&path) {
            continue;
        }
        if path.symlink_metadata().map(|meta| meta.file_type().is_file()).unwrap_or(false) {
            targets.push(path);
        }
    }
    Ok(targets)
}

fn undo_job_files(job: &mut JobEntry) -> Result<String, String> {
    let targets = job_undo_targets(job)?;
    let total = job.outputs.len();
    let mut removed = 0usize;
    for path in &targets {
        match fs::remove_file(path) {
            Ok(()) => removed += 1,
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(format!("XEN could not remove {}. {error} Next step: Close the file if it is open in another app, then try again.", path.display())),
        }
    }
    let missing = total.saturating_sub(removed);
    let mut summary = if removed == 0 {
        "Nothing to remove. The files from this job are already gone.".to_string()
    } else {
        format!("Removed {removed} file(s) this job created.")
    };
    if removed > 0 && missing > 0 {
        summary.push_str(&format!(" {missing} file(s) were already gone."));
    }
    if removed > 0 && !job.output_folder.trim().is_empty() {
        let folder = PathBuf::from(job.output_folder.trim());
        if crate::is_normal_windows_path(&folder) && fs::remove_dir(&folder).is_ok() {
            summary.push_str(" Removed the empty output folder.");
        }
    }
    job.undone_at = Some(now_ms());
    job.undo_summary = Some(summary.clone());
    Ok(summary)
}

fn ass_time_ms(ms: u64) -> String {
    let centis = ms / 10;
    format!("{}:{:02}:{:02}.{:02}", centis / 360_000, (centis / 6000) % 60, (centis / 100) % 60, centis % 100)
}

fn write_command_captions_ass(
    cues: &[(u64, u64, String)],
    clip_start_ms: u64,
    clip_end_ms: u64,
    folder: &Path,
) -> Result<Option<PathBuf>, String> {
    let duration = clip_end_ms.saturating_sub(clip_start_ms);
    let mut events = String::new();
    for (start, end, text) in cues {
        if *end <= clip_start_ms || *start >= clip_end_ms {
            continue;
        }
        let local_start = start.saturating_sub(clip_start_ms).min(duration);
        let local_end = end.saturating_sub(clip_start_ms).min(duration);
        if local_end <= local_start {
            continue;
        }
        let clean = text.replace(['\r', '\n'], " ").replace('{', "(").replace('}', ")").trim().to_string();
        if clean.is_empty() {
            continue;
        }
        events.push_str(&format!(
            "Dialogue: 0,{},{},Captions,,0,0,0,,{}\n",
            ass_time_ms(local_start), ass_time_ms(local_end), clean
        ));
    }
    if events.is_empty() {
        return Ok(None);
    }
    let script = format!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: 1080\nPlayResY: 1920\nWrapStyle: 2\nScaledBorderAndShadow: yes\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\nStyle: Captions,Arial,72,&H00FFFFFF,&H00FFFFFF,&H00101010,&H80000000,1,0,0,0,100,100,0,0,1,3,0,2,40,40,160,1\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n{}",
        events
    );
    let path = folder.join(format!("xen-command-captions-{}.ass", &Uuid::new_v4().simple().to_string()[..8]));
    fs::write(&path, script).map_err(|_| "XEN could not write the temporary caption file.".to_string())?;
    Ok(Some(path))
}

pub(crate) fn run_prepared_reels(ctx: &mut RunCtx, prepared: &PreparedAction) -> Result<(String, Vec<String>), String> {
    if !ctx.controls.allow_exports {
        return Err("Exports are disabled for the assistant by the admin.".into());
    }
    let PreparedAction::CreateReels { input, title, style, start_number, start_season, per_season, count, part_seconds, formats, smart_reframe, folder, outputs, fail_reason, dynamic, captions } = prepared else {
        return Err("Wrong action type.".into());
    };
    if let Some(reason) = fail_reason {
        return Err(reason.clone());
    }
    if *dynamic {
        let action = PlanAction::CreateReels {
            input: if input.trim().is_empty() { None } else { Some(input.clone()) },
            title: Some(title.clone()),
            count: *count,
            part_seconds: *part_seconds,
            style: Some(style.clone()),
            start_number: Some(*start_number),
            start_season: Some(*start_season),
            episodes_per_season: Some(*per_season),
            formats: Some(formats.clone()),
            output_folder: None,
            captions: Some(*captions),
        };
        let before = ctx.artifacts.len();
        let summary = run_create_reels(ctx, &action, *smart_reframe)?;
        let mut created = Vec::new();
        for artifact in &ctx.artifacts[before..] {
            if artifact.kind == "video" || artifact.kind == "audio" {
                created.push(artifact.path.clone());
            }
        }
        return Ok((summary, created));
    }
    if outputs.is_empty() {
        return Err("The split plan has no clip files. Send the request again to get a new preview.".into());
    }
    let input_path = PathBuf::from(input.trim().trim_matches('"'));
    if !crate::is_normal_windows_path(&input_path) || !input_path.is_file() {
        return Err("The input video was not found. Give a full local file path.".into());
    }
    let input_path = dunce::canonicalize(&input_path).map_err(|_| "The input video could not be opened.".to_string())?;
    let folder_path = PathBuf::from(folder);
    if !crate::is_normal_windows_path(&folder_path) || (folder_path.exists() && !folder_path.is_dir()) {
        return Err("Choose a full output folder path on a local drive.".into());
    }
    fs::create_dir_all(&folder_path).map_err(|_| "XEN could not create the output folder.".to_string())?;
    for clip in outputs {
        let dest = PathBuf::from(&clip.path);
        if fs::symlink_metadata(&dest).is_ok() {
            return Err(format!(
                "A file named {} already exists in {}. Send the request again to get new file names.",
                dest.file_name().and_then(|value| value.to_str()).unwrap_or("clip.mp4"),
                folder_path.to_string_lossy()
            ));
        }
    }
    let caption_cues = if *captions {
        let studio = ctx.app.state::<crate::studio::Studio>();
        let cues = studio.caption_cues_for_command()?;
        if cues.is_empty() {
            return Err("This project has no Studio captions. Add captions in Studio, or set captions to no, then try again.".into());
        }
        cues
    } else {
        Vec::new()
    };
    let tools = engine::Tools::detect()?;
    let ffmpeg = tools.ffmpeg_path();
    let cancel = AtomicBool::new(false);
    let folder_text = folder_path.to_string_lossy().into_owned();
    let formats_for_audit: Vec<ExportPreset> = formats.iter().map(|format| reel_preset(format)).collect();
    let needs_reframe = *smart_reframe
        && formats_for_audit.iter().any(|preset| reframe::applicable(*preset));
    let source_dimensions = if needs_reframe {
        Some(probe_video_dimensions(&tools, &input_path)?)
    } else {
        None
    };
    let mut ran_paths: Vec<reframe::ReframeView> = Vec::new();
    let mut created: Vec<PathBuf> = Vec::new();
    for clip in outputs {
        let dest = PathBuf::from(&clip.path);
        let file_name = dest.file_name().and_then(|value| value.to_str()).unwrap_or("clip.mp4").to_string();
        let size = match clip.format.as_str() {
            "square" => ("1080", "1080"),
            "widescreen" => ("1920", "1080"),
            _ => ("1080", "1920"),
        };
        let preset = reel_preset(&clip.format);
        let mut filter = if *smart_reframe && reframe::applicable(preset) {
            let path = reframe::analyze_file(
                &tools,
                &input_path,
                source_dimensions.unwrap_or((1920, 1080)),
                clip.start_ms,
                clip.end_ms,
                preset,
                &cancel,
                &mut |_| {},
            )?;
            let filter = reframe::filter_for(&path, size.0.parse().unwrap_or(1080), size.1.parse().unwrap_or(1920));
            ran_paths.push(path);
            filter
        } else {
            format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black", w = size.0, h = size.1)
        };
        let mut caption_file: Option<PathBuf> = None;
        if *captions {
            if let Some(path) = write_command_captions_ass(&caption_cues, clip.start_ms, clip.end_ms, &folder_path)? {
                let escaped = path.to_string_lossy().replace('\\', "/").replace(':', "\\:");
                filter.push_str(&format!(",ass=filename='{}'", escaped));
                caption_file = Some(path);
            }
        }
        let args: Vec<String> = vec![
            "-hide_banner".into(),
            "-nostdin".into(),
            "-y".into(),
            "-ss".into(),
            format!("{:.3}", clip.start_ms as f64 / 1000.0),
            "-i".into(),
            input_path.to_string_lossy().into_owned(),
            "-t".into(),
            format!("{:.3}", clip.end_ms.saturating_sub(clip.start_ms) as f64 / 1000.0),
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
            dest.to_string_lossy().into_owned(),
        ];
        let outcome = process::run(&ffmpeg, &args, &cancel, Some(Duration::from_secs(1800)), |_| {})
            .map_err(|error| format!("FFmpeg could not render {file_name}. {error}"))
            .and_then(|_| {
                let ok = fs::metadata(&dest).map(|meta| meta.len() > 0).unwrap_or(false)
                    && probe_duration(&tools, &dest).map(|value| value > 0.0).unwrap_or(false);
                if ok {
                    Ok(())
                } else {
                    Err(format!("The rendered clip {file_name} did not pass the file check."))
                }
            });
        if let Some(path) = caption_file {
            let _ = fs::remove_file(path);
        }
        if let Err(error) = outcome {
            let _ = fs::remove_file(&dest);
            for path in &created {
                let _ = fs::remove_file(path);
            }
            let _ = fs::remove_dir(&folder_path);
            return Err(error);
        }
        created.push(dest);
    }
    let mut saved = Vec::new();
    for clip in outputs {
        ctx.artifacts.push(Artifact { path: clip.path.clone(), label: clip.label.clone(), kind: "video".into() });
        saved.push(clip.path.clone());
    }
    ctx.artifacts.insert(0, Artifact { path: folder_text.clone(), label: "Output folder".into(), kind: "folder".into() });
    if let Some(video) = saved.first() {
        ctx.last_video = Some(video.clone());
    }
    ctx.made_reels = saved.clone();
    let mut summary = format!("Created {} verified clip(s) in {}{}.", saved.len(), folder_text, if *captions { " with Studio captions burned in" } else { "" });
    if *smart_reframe && formats_for_audit.iter().any(|preset| reframe::applicable(*preset)) {
        summary.push_str(&format!(
            " smart reframe: {}.",
            reframe::audit_note(*smart_reframe, &formats_for_audit, &ran_paths)
        ));
    }
    Ok((summary, saved))
}

fn execute_prepared(ctx: &mut RunCtx, prepared: &PreparedAction, post: Option<&PostDraft>) -> Result<ActionOutcome, String> {
    if matches!(prepared, PreparedAction::CreateReels { .. }) {
        crate::tooling::require_ffmpeg(&ctx.app)?;
    }
    crate::studio_actions::dispatch_prepared(ctx, prepared, post)
}

fn recent_videos_from(conversation: &Conversation) -> Vec<String> {
    conversation
        .messages
        .iter()
        .rev()
        .filter(|message| message.role == "assistant")
        .find_map(|message| {
            let videos: Vec<String> = message.artifacts.iter().filter(|artifact| artifact.kind == "video").map(|artifact| artifact.path.clone()).collect();
            if videos.is_empty() {
                return None;
            }
            let folder = message.artifacts.iter().find(|artifact| artifact.kind == "folder").map(|artifact| artifact.path.clone());
            let picked: Vec<String> = match folder {
                Some(folder) => videos.into_iter().filter(|path| Path::new(path).parent().is_some_and(|parent| parent.to_string_lossy() == folder)).collect(),
                None => videos,
            };
            if picked.is_empty() { None } else { Some(picked) }
        })
        .unwrap_or_default()
}

fn finish_post(post: &mut Option<PostDraft>, text: &str, ctx: &RunCtx) {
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
            draft.caption = "New video\n\nWatch the full series. Follow for more.".into();
        }
        if draft.hashtags.trim().is_empty() {
            draft.hashtags = make_hashtags(&draft.caption, &draft.platform);
        }
    }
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

fn browser_state_path(root: &Path) -> PathBuf {
    root.join("browser-state.json")
}

fn save_browser_state(root: &Path, state: &browser::BrowserState) {
    let _ = write_json(&browser_state_path(root), state);
}

fn current_browser_state(app: &AppHandle, root: &Path) -> browser::BrowserState {
    let mut state: browser::BrowserState = read_json(&browser_state_path(root));
    if state.pending_confirmation {
        let waiting = app
            .state::<Assistant>()
            .browser
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false);
        if !waiting {
            state.pending_confirmation = false;
            state.state = "failed".into();
            state.message = "The Facebook browser session ended before publishing. Start again.".into();
            save_browser_state(root, &state);
        }
    }
    state
}

fn audit_browser(app: &AppHandle, label: &str, detail: &str) {
    let actor = format!("assistant ({})", actor_email(app));
    admin::audit(app, &actor, "assistant browser", &format!("{label}: {detail}"));
}

fn browser_step(app: &AppHandle, root: &Path, state: &mut browser::BrowserState, key: &str, label: &str, status: &str, detail: &str) {
    state.step(key, label, status, detail);
    save_browser_state(root, state);
    audit_browser(app, label, detail);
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

/// Read a saved secret from the assistant DPAPI secret map (same store as AI keys).
pub(crate) fn app_secret_get(app: &AppHandle, name: &str) -> Option<String> {
    let root = assistant_root(app).ok()?;
    read_secret_map(&root)
        .get(name)
        .filter(|value| !value.is_empty())
        .cloned()
}

/// Save or remove a secret in the assistant DPAPI secret map (same store as AI keys).
pub(crate) fn app_secret_set(app: &AppHandle, name: &str, value: Option<&str>) -> Result<(), String> {
    let root = assistant_root(app)?;
    let mut secrets = read_secret_map(&root);
    match value {
        Some(secret) if !secret.is_empty() => {
            secrets.insert(name.to_string(), secret.to_string());
        }
        _ => {
            secrets.remove(name);
        }
    }
    write_secret_map(&root, &secrets)
}

fn provider_key_name(provider: &str) -> String {
    format!("ai-key-{provider}")
}

fn get_provider_key(root: &Path, provider: &str) -> Option<String> {
    let secrets = read_secret_map(root);
    secrets
        .get(&provider_key_name(provider))
        .filter(|key| !key.is_empty())
        .cloned()
}

fn migrate_legacy_secrets(root: &Path, config: &Config) {
    if !matches!(config.provider.as_str(), "freebuff" | "claude" | "chatgpt" | "custom") {
        return;
    }
    if get_provider_key(root, &config.provider).is_some() {
        return;
    }
    let mut secrets = read_secret_map(root);
    if let Some(legacy) = secrets.remove("ai-key").filter(|key| !key.is_empty()) {
        secrets.insert(provider_key_name(&config.provider), legacy);
        let _ = write_secret_map(root, &secrets);
    }
}

fn infer_provider(base_url: &str) -> &'static str {
    let lower = base_url.to_lowercase();
    if lower.contains("freebuff.page") {
        "freebuff"
    } else if lower.contains("anthropic.com") {
        "claude"
    } else if lower.contains("openai.com") {
        "chatgpt"
    } else if lower.contains("localhost:11434") || lower.contains("127.0.0.1:11434") {
        "ollama"
    } else {
        "custom"
    }
}

fn normalize_config(mut config: Config) -> Config {
    config.provider = config.provider.trim().to_lowercase();
    if config.provider.is_empty() {
        config.provider = "auto".into();
    }
    if config.provider == "auto" && config.ai_enabled && !config.base_url.trim().is_empty() {
        let inferred = infer_provider(&config.base_url);
        if inferred != "custom" || !config.model.trim().is_empty() {
            config.provider = inferred.to_string();
            config.profiles.entry(config.provider.clone()).or_insert_with(|| Profile {
                base_url: config.base_url.clone(),
                model: config.model.clone(),
            });
        }
    }
    if !matches!(config.provider.as_str(), "auto" | "builtin") {
        if config.profiles.get(&config.provider).map(|profile| profile.base_url.is_empty() && profile.model.is_empty()).unwrap_or(true) {
            config.profiles.insert(
                config.provider.clone(),
                Profile { base_url: config.base_url.clone(), model: config.model.clone() },
            );
        }
    }
    config
}

fn validate_ai_base_url(provider: &str, raw: &str) -> Result<String, String> {
    if matches!(provider, "builtin" | "auto") {
        return Err("The built-in planner and automatic mode have no API endpoint.".into());
    }
    let preset = preset_for(provider).ok_or("Unknown AI provider.")?;
    let mut value = raw.trim().trim_end_matches('/').to_string();
    if value.is_empty() {
        value = preset.base_url.to_string();
    }
    if value.len() > 300 {
        return Err("The AI endpoint address is too long.".into());
    }
    if value.is_empty() {
        return Ok(value);
    }
    let parsed = Url::parse(&value).map_err(|_| "Enter a complete endpoint address.")?;
    let host = parsed.host_str().ok_or("The endpoint address has no host.")?;
    let loopback = matches!(host, "localhost" | "127.0.0.1" | "::1");
    if !(parsed.scheme() == "https" || (parsed.scheme() == "http" && loopback))
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err("Use an https endpoint (localhost http is allowed for local models). Do not add a query or login in the URL.".into());
    }
    if provider == "ollama" && !loopback {
        return Err("Ollama must use a localhost address on this computer.".into());
    }
    Ok(value)
}

fn parse_ollama_tags(body: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let mut models: Vec<String> = Vec::new();
    if let Some(items) = value.get("models").and_then(Value::as_array) {
        for item in items {
            let name = item
                .get("name")
                .or_else(|| item.get("model"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if !name.is_empty() && name.len() <= 120 && !models.iter().any(|item| item == name) {
                models.push(name.to_string());
            }
            if models.len() >= 100 {
                break;
            }
        }
    }
    models
}

fn ollama_installed() -> bool {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join("Programs").join("Ollama").join("ollama.exe"));
    }
    if let Some(program_files) = std::env::var_os("ProgramFiles") {
        candidates.push(PathBuf::from(program_files).join("Ollama").join("ollama.exe"));
    }
    if let Some(program_files) = std::env::var_os("ProgramFiles(x86)") {
        candidates.push(PathBuf::from(program_files).join("Ollama").join("ollama.exe"));
    }
    candidates.iter().any(|path| path.is_file())
}

fn detect_ollama() -> OllamaStatus {
    let installed = ollama_installed();
    let client = match reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .timeout(Duration::from_millis(1500))
        .build()
    {
        Ok(client) => client,
        Err(_) => {
            return OllamaStatus {
                running: false,
                installed,
                models: Vec::new(),
                message: "Ollama could not be checked on this computer.".into(),
            }
        }
    };
    match client.get(OLLAMA_TAGS_URL).send() {
        Ok(response) if response.status().is_success() => {
            let body = response.text().unwrap_or_default();
            let models = parse_ollama_tags(&body);
            let message = if models.is_empty() {
                "Ollama is running, but no models are installed yet. Run: ollama pull llama3.2".to_string()
            } else {
                format!("Ollama is running with {} installed model(s).", models.len())
            };
            OllamaStatus { running: true, installed: true, models, message }
        }
        _ => {
            let message = if installed {
                "Ollama is installed on this PC, but its local server is not running. Open Ollama, then Refresh.".to_string()
            } else {
                "No Ollama server was found on this PC. Install Ollama or choose another provider.".to_string()
            };
            OllamaStatus { running: false, installed, models: Vec::new(), message }
        }
    }
}

fn model_cache_path(root: &Path) -> PathBuf {
    root.join("models.json")
}

fn load_model_cache(root: &Path) -> HashMap<String, Vec<String>> {
    read_json::<HashMap<String, Vec<String>>>(&model_cache_path(root))
}

fn save_model_cache_entry(root: &Path, provider: &str, mut models: Vec<String>) -> Result<(), String> {
    models.retain(|model| !model.trim().is_empty() && model.len() <= 160 && !model.contains(['\r', '\n']));
    models.sort();
    models.dedup();
    models.truncate(200);
    let mut cache = load_model_cache(root);
    cache.insert(provider.to_string(), models);
    write_json(&model_cache_path(root), &cache)
}

fn parse_openai_models(body: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let mut models: Vec<String> = Vec::new();
    let items = value.get("data").and_then(Value::as_array).or_else(|| value.get("models").and_then(Value::as_array));
    if let Some(items) = items {
        for item in items {
            let id = item
                .get("id")
                .and_then(Value::as_str)
                .or_else(|| item.get("name").and_then(Value::as_str))
                .or_else(|| item.as_str())
                .unwrap_or("")
                .trim();
            if !id.is_empty() && id.len() <= 160 && !id.contains(['\r', '\n']) && !models.iter().any(|item| item == id) {
                models.push(id.to_string());
            }
            if models.len() >= 200 {
                break;
            }
        }
    }
    models
}

fn read_limited_response(response: reqwest::blocking::Response, label: &str) -> Result<String, String> {
    use std::io::Read;
    let mut limited = response.take(512 * 1024 + 1);
    let mut bytes = Vec::new();
    limited.read_to_end(&mut bytes).map_err(|_| format!("The {label} reply could not be read."))?;
    if bytes.len() > 512 * 1024 {
        return Err(format!("The {label} reply was too large."));
    }
    String::from_utf8(bytes).map_err(|_| format!("The {label} reply could not be read."))
}

fn fetch_provider_models(provider: &str, base_url: &str, key: Option<&str>, ollama: &OllamaStatus) -> Result<Vec<String>, String> {
    let preset = preset_for(provider).ok_or("Unknown AI provider.")?;
    if provider == "ollama" {
        if ollama.models.is_empty() {
            return Err(ollama.message.clone());
        }
        return Ok(ollama.models.clone());
    }
    if base_url.is_empty() {
        return Err("Enter the API base URL first.".into());
    }
    if preset.requires_key && key.map(|value| value.trim().is_empty()).unwrap_or(true) {
        return Err(format!("Add an API key for {} first.", preset.name));
    }
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_| "The network client could not start.".to_string())?;
    let url = if preset.kind == "anthropic" {
        format!("{}/models?limit=100", base_url.trim_end_matches('/'))
    } else {
        format!("{}/models", base_url.trim_end_matches('/'))
    };
    let mut request = client.get(&url).header(reqwest::header::ACCEPT, "application/json");
    if preset.kind == "anthropic" {
        if let Some(key) = key {
            request = request.header("x-api-key", key.trim());
        }
        request = request.header("anthropic-version", "2023-06-01");
    } else if let Some(key) = key {
        if !key.trim().is_empty() {
            request = request.header(reqwest::header::AUTHORIZATION, format!("Bearer {}", key.trim()));
        }
    }
    let response = request.send().map_err(|error| format!("The model list could not be loaded. {error}"))?;
    let status = response.status();
    let body = read_limited_response(response, "model list")?;
    if !status.is_success() {
        return Err(format!("The provider returned HTTP {}. Check the API key and base URL.", status.as_u16()));
    }
    let models = parse_openai_models(&body);
    if models.is_empty() {
        return Err("The provider returned no models. You can still type a model name by hand.".into());
    }
    Ok(models)
}

struct ResolvedModel {
    provider: String,
    provider_name: String,
    kind: String,
    base_url: String,
    model: String,
    key: Option<String>,
}

/// Model used for 0.14 translation: configured OpenAI-compatible key first, then local Ollama.
#[derive(Clone)]
pub(crate) struct TranslationBackend {
    pub(crate) provider: String,
    pub(crate) kind: String,
    pub(crate) base_url: String,
    pub(crate) model: String,
    pub(crate) key: Option<String>,
    pub(crate) engine: String,
}

pub(crate) fn translation_backend(
    app: &AppHandle,
    snapshot: &crate::tooling::ToolsSnapshot,
) -> Option<TranslationBackend> {
    let root = assistant_root(app).ok()?;
    let config = normalize_config(load_config(&root));
    let mut providers: Vec<String> = Vec::new();
    providers.push(config.provider.clone());
    for name in ["custom", "freebuff", "chatgpt"] {
        if !providers.iter().any(|item| item == name) {
            providers.push(name.to_string());
        }
    }
    for provider in providers {
        let Some(preset) = preset_for(&provider) else { continue };
        if preset.kind != "openai" {
            continue;
        }
        let Some(key) = get_provider_key(&root, &provider) else { continue };
        if key.trim().is_empty() {
            continue;
        }
        let (saved_base, saved_model) = profile_base(&config, &provider);
        let base = if saved_base.trim().is_empty() {
            preset.base_url.to_string()
        } else {
            saved_base.trim_end_matches('/').to_string()
        };
        let model = if saved_model.trim().is_empty() && config.provider == provider {
            config.model.trim().to_string()
        } else {
            saved_model.trim().to_string()
        };
        if base.is_empty() || model.is_empty() {
            continue;
        }
        let engine = format!("{} · {}", preset.name, model);
        return Some(TranslationBackend {
            provider,
            kind: "openai".into(),
            base_url: base,
            model,
            key: Some(key),
            engine,
        });
    }
    if snapshot.ollama_running && !snapshot.ollama_model.trim().is_empty() {
        let model = snapshot.ollama_model.clone();
        return Some(TranslationBackend {
            provider: "ollama".into(),
            kind: "ollama".into(),
            base_url: "http://127.0.0.1:11434".into(),
            model: model.clone(),
            key: None,
            engine: format!("Ollama · {model}"),
        });
    }
    None
}

fn profile_base(config: &Config, provider: &str) -> (String, String) {
    let preset = preset_for(provider);
    let default_base = preset.as_ref().map(|item| item.base_url.to_string()).unwrap_or_default();
    let profile = config.profiles.get(provider);
    let base = profile
        .map(|item| item.base_url.trim().trim_end_matches('/').to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            if config.provider == provider && !config.base_url.trim().is_empty() {
                config.base_url.trim().trim_end_matches('/').to_string()
            } else {
                default_base
            }
        });
    let model = profile
        .map(|item| item.model.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| if config.provider == provider { config.model.trim().to_string() } else { String::new() });
    (base, model)
}

fn resolve_active_model(root: &Path, config: &Config, ollama: &OllamaStatus) -> Option<ResolvedModel> {
    let provider = config.provider.as_str();
    if provider == "builtin" {
        if !ollama.running {
            return None;
        }
        let model = ollama.models.first()?.clone();
        return Some(ResolvedModel {
            provider: "ollama".into(),
            provider_name: "Ollama (local)".into(),
            kind: "ollama".into(),
            base_url: OLLAMA_BASE_URL.into(),
            model,
            key: None,
        });
    }
    if provider == "auto" {
        let model = ollama.models.first()?.clone();
        return Some(ResolvedModel {
            provider: "ollama".into(),
            provider_name: "Ollama (auto)".into(),
            kind: "ollama".into(),
            base_url: OLLAMA_BASE_URL.into(),
            model,
            key: None,
        });
    }
    let preset = preset_for(provider)?;
    if !config.ai_enabled {
        return None;
    }
    if provider == "ollama" {
        let (base, saved_model) = profile_base(config, provider);
        let model = if !saved_model.is_empty() { saved_model } else { ollama.models.first().cloned().unwrap_or_default() };
        if !ollama.running || !ollama.models.iter().any(|item| item == &model) {
            return None;
        }
        return Some(ResolvedModel {
            provider: "ollama".into(),
            provider_name: preset.name.into(),
            kind: preset.kind.into(),
            base_url: if base.is_empty() { OLLAMA_BASE_URL.into() } else { base },
            model,
            key: None,
        });
    }
    let (base, model) = profile_base(config, provider);
    if base.is_empty() || model.is_empty() {
        return None;
    }
    let key = get_provider_key(root, provider);
    if preset.requires_key && key.is_none() {
        return None;
    }
    Some(ResolvedModel {
        provider: provider.to_string(),
        provider_name: preset.name.into(),
        kind: preset.kind.into(),
        base_url: base,
        model,
        key,
    })
}

fn provider_views(root: &Path, config: &Config, ollama: &OllamaStatus, cache: &HashMap<String, Vec<String>>) -> Vec<ProviderView> {
    provider_presets()
        .into_iter()
        .filter(|preset| preset.id != "builtin")
        .map(|preset| {
            let (base, model) = profile_base(config, preset.id);
            let key = get_provider_key(root, preset.id);
            let models = if preset.id == "ollama" {
                ollama.models.clone()
            } else {
                cache.get(preset.id).cloned().unwrap_or_default()
            };
            let has_key = key.is_some();
            let base_ok = if preset.id == "ollama" { true } else { !base.is_empty() };
            let key_ok = !preset.requires_key || has_key;
            let available = if preset.id == "ollama" { !ollama.models.is_empty() } else { base_ok && key_ok && !model.is_empty() };
            ProviderView {
                id: preset.id.into(),
                name: preset.name.into(),
                subtitle: preset.subtitle.into(),
                description: preset.description.into(),
                kind: preset.kind.into(),
                base_url: base,
                model,
                models,
                has_key,
                requires_key: preset.requires_key,
                key_url: preset.key_url.map(str::to_string),
                available,
            }
        })
        .collect()
}

fn inspect_attachment(path: &str, with_preview: bool) -> Result<AttachmentView, String> {
    let input = PathBuf::from(path.trim().trim_matches('"'));
    if !crate::is_normal_windows_path(&input) || !input.is_file() {
        return Err("An attached file was not found. Choose a local file.".into());
    }
    let canonical = dunce::canonicalize(&input).map_err(|_| "An attached file could not be opened.".to_string())?;
    let meta = fs::metadata(&canonical).map_err(|_| "An attached file could not be read.".to_string())?;
    if !meta.is_file() || meta.len() > MAX_ATTACHMENT_BYTES {
        return Err("Attachments must be files no larger than 4 GB.".into());
    }
    let name = canonical.file_name().and_then(|value| value.to_str()).unwrap_or("file").chars().take(160).collect::<String>();
    let ext = canonical.extension().and_then(|value| value.to_str()).unwrap_or("").to_lowercase();
    let kind = match ext.as_str() {
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" | "flv" | "wmv" | "ts" => "video",
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => "image",
        "mp3" | "wav" | "m4a" | "aac" | "flac" | "ogg" | "opus" => "audio",
        "txt" | "md" | "json" | "csv" | "srt" | "vtt" | "pdf" | "doc" | "docx" => "document",
        _ => "file",
    };
    let preview = if with_preview && kind == "image" && meta.len() <= MAX_IMAGE_BYTES {
        fs::read(&canonical).ok().map(|bytes| {
            let mime = match ext.as_str() {
                "png" => "image/png",
                "jpg" | "jpeg" => "image/jpeg",
                "webp" => "image/webp",
                "gif" => "image/gif",
                "bmp" => "image/bmp",
                _ => "image/png",
            };
            format!("data:{mime};base64,{}", BASE64.encode(bytes))
        })
    } else {
        None
    };
    Ok(AttachmentView {
        path: canonical.to_string_lossy().into_owned(),
        name,
        kind: kind.into(),
        size: meta.len(),
        preview,
    })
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
    let config = normalize_config(load_config(root));
    migrate_legacy_secrets(root, &config);
    let cache = load_model_cache(root);
    let ollama = detect_ollama();
    let active = if controls.allow_remote_ai { resolve_active_model(root, &config, &ollama) } else { None };
    let has_key = matches!(config.provider.as_str(), "freebuff" | "claude" | "chatgpt" | "custom")
        && get_provider_key(root, &config.provider).is_some();
    let downloads = downloads_root(app)?.join("XEN Assistant");
    let conversation: Conversation = read_json(&root.join("conversation.json"));
    let provider_name = active
        .as_ref()
        .map(|model| model.provider_name.clone())
        .unwrap_or_else(|| "Built-in local planner".into());
    Ok(AssistantView {
        enabled: controls.assistant_enabled,
        allow_downloads: controls.allow_downloads,
        allow_exports: controls.allow_exports,
        allow_browser_open: controls.allow_browser_open,
        allow_remote_ai: controls.allow_remote_ai,
        allow_connectors: controls.allow_connectors,
        has_key,
        ai_enabled: active.is_some(),
        selected_provider: config.provider.clone(),
        provider: active.as_ref().map(|model| model.provider.clone()).unwrap_or_else(|| "builtin".into()),
        provider_name,
        base_url: active.as_ref().map(|model| model.base_url.clone()).unwrap_or_else(|| config.base_url.clone()),
        model: active.as_ref().map(|model| model.model.clone()).unwrap_or_else(|| config.model.clone()),
        providers: provider_views(root, &config, &ollama, &cache),
        ollama,
        connectors: connector_view(root),
        catalog: catalog(),
        messages: conversation.messages,
        browser: current_browser_state(app, root),
        downloads_folder: downloads.to_string_lossy().into_owned(),
        pending: load_pending(root).map(|pending| pending_view(&pending)),
        jobs: load_jobs(root),
    })
}

/// Build the normal download preview for a link sent from the Tube panel.
/// It stores the same pending plan the Assistant uses, so Continue logs the
/// normal Job log entry and downloads into the normal Assistant output folder.
pub(crate) fn preview_tube_download(app: &AppHandle, url: &str, title: Option<&str>) -> Result<AssistantView, String> {
    let root = assistant_root(app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    let controls = admin::controls(app);
    if !controls.assistant_enabled {
        return Err("The assistant is disabled by the admin.".into());
    }
    let url = url.trim();
    engine::validate_url(url)?;
    let label = title.unwrap_or("").trim();
    let prompt = if label.is_empty() {
        format!("Tube: download {url}")
    } else {
        format!("Tube: download \"{}\"", label.chars().take(140).collect::<String>())
    };
    let plan = Plan {
        say: "Review the download preview below. Nothing downloads until you click Continue.".into(),
        actions: vec![PlanAction::Download { url: url.to_string(), mode: None, folder: None }],
        post: None,
    };
    let conversation: Conversation = read_json(&root.join("conversation.json"));
    let downloads_dir = downloads_root(app)?.join("XEN Assistant");
    let env = PreviewEnv {
        downloads_dir,
        last_video: None,
        recent_videos: recent_videos_from(&conversation),
        allow_downloads: controls.allow_downloads,
        allow_exports: controls.allow_exports,
        allow_browser_open: controls.allow_browser_open,
        allow_connectors: controls.allow_connectors,
        smart_reframe: app.state::<crate::AppState>().smart_reframe(),
    };
    let tools = engine::Tools::detect();
    let probe = |path: &Path| -> Result<f64, String> {
        match &tools {
            Ok(tools) => probe_duration(tools, path),
            Err(error) => Err(error.clone()),
        }
    };
    let prepared = build_preview(&plan, &env, &probe, Some(app));
    let pending = PendingFile {
        id: Uuid::new_v4().to_string(),
        created_at: now_ms(),
        prompt,
        say: plan.say.clone(),
        post: None,
        attachments: Vec::new(),
        used_model: None,
        planning_runs: Vec::new(),
        preview: prepared.preview,
        actions: prepared.actions,
    };
    save_pending(&root, &pending)?;
    build_view(app, &root)
}

#[tauri::command]
pub(crate) fn assistant_snapshot(app: AppHandle) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_reset(app: AppHandle) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    clear_pending(&root);
    write_json(&root.join("conversation.json"), &Conversation::default())?;
    build_view(&app, &root)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelList {
    pub models: Vec<String>,
    pub message: String,
}

#[tauri::command]
pub(crate) fn assistant_save_config(
    app: AppHandle,
    provider: String,
    base_url: String,
    model: String,
    api_key: Option<String>,
    ai_enabled: bool,
) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let provider = provider.trim().to_lowercase();
    let controls = admin::controls(&app);
    let mut config = normalize_config(load_config(&root));
    migrate_legacy_secrets(&root, &config);
    if provider == "auto" || provider == "builtin" {
        config.provider = provider.clone();
        config.ai_enabled = false;
        write_json(&root.join("config.json"), &config)?;
        audit_actor(&app, "assistant", if provider == "builtin" { "Selected the built-in local planner" } else { "Selected automatic model detection" });
        return build_view(&app, &root);
    }
    if !controls.allow_remote_ai {
        return Err("AI model endpoints are disabled by the admin.".into());
    }
    let preset = preset_for(&provider).ok_or("Unknown AI provider.")?;
    let base_url = validate_ai_base_url(&provider, &base_url)?;
    if provider == "custom" && base_url.is_empty() {
        return Err("Enter the API base URL for the custom endpoint.".into());
    }
    let model = model.trim().to_string();
    if model.chars().count() > 160 || model.contains(['\r', '\n', '\t']) {
        return Err("Check the model name.".into());
    }
    let mut secrets = read_secret_map(&root);
    let key_name = provider_key_name(&provider);
    match api_key {
        Some(key) if key.trim().is_empty() => {
            secrets.remove(&key_name);
        }
        Some(key) => {
            if key.len() > 512 || key.contains(['\r', '\n']) {
                return Err("The API key is not valid.".into());
            }
            secrets.insert(key_name.clone(), key.trim().to_string());
        }
        None => {}
    }
    write_secret_map(&root, &secrets)?;
    let has_key = secrets.get(&key_name).is_some_and(|key| !key.is_empty());
    if ai_enabled && model.is_empty() {
        return Err(if provider == "ollama" { "Choose an installed Ollama model.".into() } else { "Choose a model or type its name.".into() });
    }
    if ai_enabled && preset.requires_key && !has_key {
        return Err(format!("Add an API key for {} before enabling this provider.", preset.name));
    }
    if ai_enabled && base_url.is_empty() {
        return Err("Enter the API base URL.".into());
    }
    config.provider = provider.clone();
    config.base_url = base_url.clone();
    config.model = model.clone();
    config.ai_enabled = ai_enabled;
    config.profiles.insert(provider.clone(), Profile { base_url, model });
    write_json(&root.join("config.json"), &config)?;
    audit_actor(&app, "assistant", &format!("Saved assistant AI settings: {}", preset.name));
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_list_models(
    app: AppHandle,
    provider: String,
    base_url: Option<String>,
    api_key: Option<String>,
) -> Result<ModelList, String> {
    let root = assistant_root(&app)?;
    let controls = admin::controls(&app);
    let provider = provider.trim().to_lowercase();
    let preset = preset_for(&provider).ok_or("Unknown AI provider.")?;
    if matches!(provider.as_str(), "builtin" | "auto") {
        return Err("Choose a model provider first.".into());
    }
    if provider != "ollama" && !controls.allow_remote_ai {
        return Err("AI model endpoints are disabled by the admin.".into());
    }
    let ollama = detect_ollama();
    if provider == "ollama" {
        let models = ollama.models.clone();
        if models.is_empty() {
            return Err(ollama.message);
        }
        let _ = save_model_cache_entry(&root, &provider, models.clone());
        return Ok(ModelList { message: format!("Found {} Ollama model(s).", models.len()), models });
    }
    let config = normalize_config(load_config(&root));
    migrate_legacy_secrets(&root, &config);
    let (saved_base, _) = profile_base(&config, &provider);
    let raw_base = base_url.unwrap_or_default();
    let base = if raw_base.trim().is_empty() { validate_ai_base_url(&provider, &saved_base)? } else { validate_ai_base_url(&provider, &raw_base)? };
    if base.is_empty() {
        return Err("Enter the API base URL first.".into());
    }
    let key = match api_key {
        Some(value) if !value.trim().is_empty() => {
            if value.len() > 512 || value.contains(['\r', '\n']) {
                return Err("The API key is not valid.".into());
            }
            Some(value.trim().to_string())
        }
        _ => get_provider_key(&root, &provider),
    };
    let models = fetch_provider_models(&provider, &base, key.as_deref(), &ollama)?;
    save_model_cache_entry(&root, &provider, models.clone())?;
    audit_actor(&app, "assistant", &format!("Loaded {} model(s) from {}", models.len(), preset.name));
    Ok(ModelList { message: format!("Found {} model(s) from {}.", models.len(), preset.name), models })
}

#[tauri::command]
pub(crate) fn assistant_select_model(app: AppHandle, provider: String, model: String) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let provider = provider.trim().to_lowercase();
    let model = model.trim().to_string();
    let controls = admin::controls(&app);
    let mut config = normalize_config(load_config(&root));
    migrate_legacy_secrets(&root, &config);
    if provider == "builtin" || provider == "auto" {
        config.provider = provider.clone();
        config.ai_enabled = false;
        write_json(&root.join("config.json"), &config)?;
        audit_actor(&app, "assistant", if provider == "builtin" { "Switched chat to the built-in local planner" } else { "Switched chat to automatic model detection" });
        return build_view(&app, &root);
    }
    if !controls.allow_remote_ai {
        return Err("AI model endpoints are disabled by the admin.".into());
    }
    let preset = preset_for(&provider).ok_or("Unknown AI provider.")?;
    if provider == "ollama" {
        let ollama = detect_ollama();
        if model.is_empty() || !ollama.models.iter().any(|item| item == &model) {
            return Err("That Ollama model is not detected. Open Ollama and refresh models.".into());
        }
        let (base, _) = profile_base(&config, &provider);
        let base = if base.is_empty() { OLLAMA_BASE_URL.to_string() } else { validate_ai_base_url(&provider, &base)? };
        config.provider = provider.clone();
        config.base_url = base.clone();
        config.model = model.clone();
        config.ai_enabled = true;
        config.profiles.insert(provider, Profile { base_url: base, model });
        write_json(&root.join("config.json"), &config)?;
        audit_actor(&app, "assistant", "Switched chat to an Ollama model");
        return build_view(&app, &root);
    }
    if preset.requires_key && get_provider_key(&root, &provider).is_none() {
        return Err(format!("Add an API key for {} in AI and connectors first.", preset.name));
    }
    if model.is_empty() || model.chars().count() > 160 || model.contains(['\r', '\n']) {
        return Err("Choose a model first.".into());
    }
    let (base, _) = profile_base(&config, &provider);
    let base = validate_ai_base_url(&provider, &base)?;
    if base.is_empty() {
        return Err("Enter the API base URL in AI and connectors first.".into());
    }
    config.provider = provider.clone();
    config.base_url = base.clone();
    config.model = model.clone();
    config.ai_enabled = true;
    config.profiles.insert(provider.clone(), Profile { base_url: base, model });
    write_json(&root.join("config.json"), &config)?;
    audit_actor(&app, "assistant", &format!("Switched chat model provider to {}", preset.name));
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_inspect_attachments(app: AppHandle, paths: Vec<String>) -> Result<Vec<AttachmentView>, String> {
    let controls = admin::controls(&app);
    if !controls.assistant_enabled {
        return Err("The assistant is disabled by the admin.".into());
    }
    if paths.len() > MAX_ATTACHMENTS {
        return Err(format!("Attach up to {MAX_ATTACHMENTS} files at a time."));
    }
    let mut out: Vec<AttachmentView> = Vec::new();
    for path in paths {
        let view = inspect_attachment(&path, true)?;
        if !out.iter().any(|item| item.path == view.path) {
            out.push(view);
        }
    }
    Ok(out)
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
    let name = validate_connector_name(&name)?;
    let url = valid_mcp_url(&url)?;
    let mut token = token;
    if let Some(value) = token.as_deref() {
        if !value.trim().is_empty() {
            validate_connector_token(value)?;
        }
    }
    if token.as_deref().is_some_and(|value| value.trim().is_empty()) {
        token = Some(String::new());
    }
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
    if let Some(token) = token {
        let mut secrets = read_secret_map(&root);
        if token.trim().is_empty() {
            secrets.remove(&connector_id);
        } else {
            secrets.insert(connector_id.clone(), token.trim().to_string());
        }
        write_secret_map(&root, &secrets)?;
    }
    write_json(&root.join("connectors.json"), &connectors)?;
    audit_actor(&app, "assistant", &format!("Saved connector {name}"));
    build_view(&app, &root)
}

fn validate_connector_name(value: &str) -> Result<String, String> {
    let name = value.trim().to_string();
    if name.is_empty() || name.chars().count() > 60 || name.contains(['\r', '\n']) {
        return Err("Enter a connector name of 60 characters or fewer.".into());
    }
    Ok(name)
}

fn validate_connector_token(value: &str) -> Result<(), String> {
    if value.trim().len() > 4096 || value.contains(['\r', '\n']) {
        return Err("The connector token is not valid.".into());
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn assistant_connector_remove(app: AppHandle, id: String) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    if !admin::controls(&app).allow_connectors {
        return Err("Connectors are disabled by the admin.".into());
    }
    let mut connectors = load_connectors(&root);
    let removed = connectors.iter().find(|row| row.id == id).map(|row| row.name.clone());
    connectors.retain(|row| row.id != id);
    write_json(&root.join("connectors.json"), &connectors)?;
    let mut secrets = read_secret_map(&root);
    if secrets.remove(&id).is_some() {
        write_secret_map(&root, &secrets)?;
    }
    if let Some(name) = removed {
        audit_actor(&app, "assistant", &format!("Removed connector {name}"));
    }
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_connector_toggle(app: AppHandle, id: String, enabled: bool) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    if !admin::controls(&app).allow_connectors {
        return Err("Connectors are disabled by the admin.".into());
    }
    let mut connectors = load_connectors(&root);
    let mut changed = None;
    for row in &mut connectors {
        if row.id == id {
            row.enabled = enabled;
            changed = Some(row.name.clone());
        }
    }
    write_json(&root.join("connectors.json"), &connectors)?;
    if let Some(name) = changed {
        audit_actor(&app, "assistant", &format!("{} connector {name}", if enabled { "Enabled" } else { "Disabled" }));
    }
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

fn parse_sse_json(text: &str, request_id: Option<u64>) -> Option<Value> {
    let mut events: Vec<Value> = Vec::new();
    let mut data_lines: Vec<&str> = Vec::new();
    let flush = |lines: &mut Vec<&str>, events: &mut Vec<Value>| {
        if lines.is_empty() {
            return;
        }
        let joined = lines.join("\n");
        lines.clear();
        let trimmed = joined.trim();
        if trimmed.is_empty() || trimmed == "[DONE]" {
            return;
        }
        if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
            if let Some(items) = value.as_array() {
                events.extend(items.iter().cloned());
            } else {
                events.push(value);
            }
        }
    };
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            flush(&mut data_lines, &mut events);
        } else if let Some(data) = line.trim_start().strip_prefix("data:") {
            data_lines.push(data.trim_start());
        }
    }
    flush(&mut data_lines, &mut events);
    if let Some(id) = request_id {
        if let Some(found) = events.iter().find(|value| value.get("id").and_then(Value::as_u64) == Some(id)) {
            return Some(found.clone());
        }
    }
    events.into_iter().last()
}

fn parse_resource_metadata(header: &str) -> Option<String> {
    let lowered = header.to_lowercase();
    let start = lowered.find("resource_metadata=")? + "resource_metadata=".len();
    let rest = header.get(start..)?;
    if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped.find('"')?;
        Some(stripped[..end].to_string())
    } else {
        Some(rest.split([',', ' ', ';']).next()?.trim().to_string())
    }
}

fn protected_resource_candidates(mcp_url: &str) -> Vec<String> {
    let Ok(url) = Url::parse(mcp_url) else { return Vec::new(); };
    let origin = url.origin().ascii_serialization();
    let path = url.path().trim_end_matches('/');
    let mut out = Vec::new();
    if !path.is_empty() {
        out.push(format!("{origin}/.well-known/oauth-protected-resource{path}"));
    }
    out.push(format!("{origin}/.well-known/oauth-protected-resource"));
    out
}

fn authorization_server_candidates(issuer: &str) -> Vec<String> {
    let Ok(url) = Url::parse(issuer) else { return Vec::new(); };
    let origin = url.origin().ascii_serialization();
    let path = url.path().trim_end_matches('/');
    let mut out = Vec::new();
    if !path.is_empty() {
        out.push(format!("{origin}/.well-known/oauth-authorization-server{path}"));
    }
    out.push(format!("{origin}/.well-known/oauth-authorization-server"));
    out.push(format!("{origin}/.well-known/openid-configuration"));
    out
}

fn public_endpoint(raw: &str, label: &str) -> Result<String, String> {
    let url = Url::parse(raw.trim()).map_err(|_| format!("The {label} address is not valid."))?;
    let host = url.host_str().ok_or_else(|| format!("The {label} address has no host."))?;
    let loopback = matches!(host, "localhost" | "127.0.0.1" | "::1");
    if !(url.scheme() == "https" || (url.scheme() == "http" && loopback))
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(format!("The {label} address must start with https:// (localhost http is allowed for local tools)."));
    }
    Ok(url.to_string())
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn http_get_json(client: &reqwest::blocking::Client, url: &str, label: &str) -> Result<Value, String> {
    let response = client
        .get(url)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .map_err(|error| format!("The {label} could not be reached. {error}"))?;
    let status = response.status();
    let body = read_limited_response(response, label)?;
    if !status.is_success() {
        return Err(format!("The {label} returned HTTP {}.", status.as_u16()));
    }
    serde_json::from_str(&body).map_err(|_| format!("The {label} sent an unexpected reply."))
}

fn html_escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn oauth_flow(app: &AppHandle, mcp_url: &str) -> Result<String, String> {
    let client = http_client()?;
    let probe = client
        .post(mcp_url)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .header(reqwest::header::ACCEPT, "application/json, text/event-stream")
        .body(serde_json::to_vec(&json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": { "name": "XEN Creator Studio", "version": env!("CARGO_PKG_VERSION") } }
        })).map_err(|_| "The sign-in request could not be encoded.".to_string())?)
        .send()
        .map_err(|error| format!("The connector could not be reached. {error}"))?;
    let status = probe.status();
    let challenge = probe.headers().get(reqwest::header::WWW_AUTHENTICATE).and_then(|value| value.to_str().ok()).map(str::to_string);
    let _ = read_limited_response(probe, "connector sign-in probe");
    if status.is_success() {
        return Err("This connector does not ask for a browser sign-in. Add an API token instead.".into());
    }
    if status != reqwest::StatusCode::UNAUTHORIZED {
        return Err(format!("The connector sign-in check returned HTTP {}.", status.as_u16()));
    }
    let mut resource_docs: Vec<String> = Vec::new();
    if let Some(header) = challenge.as_deref() {
        if let Some(metadata) = parse_resource_metadata(header) {
            resource_docs.push(public_endpoint(&metadata, "sign-in metadata")?);
        }
    }
    resource_docs.extend(protected_resource_candidates(mcp_url));
    let mut resource_metadata = None;
    let mut last_error = "The connector did not publish sign-in details.".to_string();
    for url in resource_docs {
        match http_get_json(&client, &url, "connector sign-in metadata") {
            Ok(value) => { resource_metadata = Some(value); break; }
            Err(error) => last_error = error,
        }
    }
    let resource_metadata = resource_metadata.ok_or_else(|| last_error.clone())?;
    let issuer = resource_metadata
        .get("authorization_servers")
        .and_then(Value::as_array)
        .and_then(|list| list.first())
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| Url::parse(mcp_url).ok().map(|url| url.origin().ascii_serialization()))
        .ok_or("The connector did not name a sign-in server.")?;
    let issuer = public_endpoint(&issuer, "sign-in server")?;
    let mut auth_metadata = None;
    for url in authorization_server_candidates(&issuer) {
        match http_get_json(&client, &url, "sign-in server metadata") {
            Ok(value) => { auth_metadata = Some(value); break; }
            Err(error) => last_error = error,
        }
    }
    let auth_metadata = auth_metadata.ok_or_else(|| last_error.clone())?;
    let endpoint = |key: &str| -> Result<String, String> {
        let raw = auth_metadata.get(key).and_then(Value::as_str).ok_or_else(|| format!("The connector sign-in server did not provide {key}."))?;
        public_endpoint(raw, "sign-in server")
    };
    let authorization_endpoint = endpoint("authorization_endpoint")?;
    let token_endpoint = endpoint("token_endpoint")?;
    let registration_endpoint = auth_metadata.get("registration_endpoint").and_then(Value::as_str).map(|raw| public_endpoint(raw, "sign-in registration")).transpose()?;
    let registration_endpoint = registration_endpoint.ok_or("This connector does not offer browser sign-in. Add an API token instead.")?;

    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|_| "XEN could not open a local sign-in port.".to_string())?;
    let port = listener.local_addr().map_err(|_| "XEN could not read the local sign-in port.".to_string())?.port();
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");
    let registration = client
        .post(&registration_endpoint)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .header(reqwest::header::ACCEPT, "application/json")
        .body(serde_json::to_vec(&json!({
            "client_name": "XEN Creator Studio",
            "redirect_uris": [redirect_uri],
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"],
            "token_endpoint_auth_method": "none",
            "software_id": "xen-creator-studio",
            "software_version": env!("CARGO_PKG_VERSION")
        })).map_err(|_| "The sign-in request could not be encoded.".to_string())?)
        .send()
        .map_err(|error| format!("The connector sign-in registration failed. {error}"))?;
    let reg_status = registration.status();
    let reg_body = read_limited_response(registration, "sign-in registration")?;
    if !reg_status.is_success() {
        return Err(format!("The connector sign-in registration returned HTTP {}.", reg_status.as_u16()));
    }
    let reg_value: Value = serde_json::from_str(&reg_body).map_err(|_| "The connector sign-in registration sent an unexpected reply.".to_string())?;
    let client_id = reg_value.get("client_id").and_then(Value::as_str).filter(|value| !value.is_empty()).ok_or("The connector sign-in registration did not return a client ID.")?.to_string();
    let client_secret = reg_value.get("client_secret").and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_string);

    let verifier = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let challenge_value = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = Uuid::new_v4().simple().to_string();
    let mut auth_url = Url::parse(&authorization_endpoint).map_err(|_| "The connector sign-in address is not valid.".to_string())?;
    auth_url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("code_challenge", &challenge_value)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &state)
        .append_pair("resource", mcp_url);
    listener.set_nonblocking(true).map_err(|_| "XEN could not listen for the browser sign-in.".to_string())?;
    app.opener()
        .open_url(auth_url.to_string(), None::<&str>)
        .map_err(|error| format!("Windows could not open the browser for sign-in. {error}"))?;

    let deadline = Instant::now() + Duration::from_secs(180);
    let code = loop {
        if Instant::now() > deadline {
            return Err("The browser sign-in timed out. Try again.".into());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let mut buffer = [0u8; 8192];
                let count = stream.read(&mut buffer).unwrap_or(0);
                let request = String::from_utf8_lossy(&buffer[..count]);
                let first = request.lines().next().unwrap_or("");
                let target = first.split_whitespace().nth(1).unwrap_or("");
                let Ok(target_url) = Url::parse(&format!("http://127.0.0.1{target}")) else { continue; };
                if target_url.path() != "/callback" {
                    let body = "<html><body><p>Not found.</p></body></html>";
                    let _ = write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
                    let _ = stream.flush();
                    continue;
                }
                let params: HashMap<String, String> = target_url.query_pairs().into_owned().collect();
                let state_ok = params.get("state").is_some_and(|value| value == &state);
                let error = params.get("error").cloned();
                let code = params.get("code").cloned();
                let message = if let Some(error) = &error {
                    format!("Sign-in failed: {error}. You can close this window.")
                } else if !state_ok {
                    "Sign-in failed: the security check did not match. You can close this window.".to_string()
                } else if code.is_some() {
                    "Sign-in complete. You can close this window and return to XEN.".to_string()
                } else {
                    "Sign-in failed: the page did not return a code. You can close this window.".to_string()
                };
                let page = format!("<!doctype html><html><head><meta charset=\"utf-8\"><title>XEN Connector Sign-in</title></head><body style=\"font-family:system-ui,sans-serif;padding:32px;background:#0d1525;color:#eff3fb\"><h1>XEN Creator Studio</h1><p>{}</p></body></html>", html_escape(&message));
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", page.len(), page);
                let _ = stream.flush();
                if let Some(error) = error {
                    return Err(format!("Browser sign-in failed: {error}"));
                }
                if !state_ok {
                    return Err("Browser sign-in failed because the security check did not match. Try again.".into());
                }
                match code {
                    Some(value) => break value,
                    None => return Err("The sign-in page did not return a code. Try again.".into()),
                }
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(150)),
            Err(_) => return Err("The local sign-in listener stopped. Try again.".into()),
        }
    };
    let mut pairs: Vec<(&str, String)> = vec![
        ("grant_type", "authorization_code".into()),
        ("code", code),
        ("redirect_uri", redirect_uri),
        ("client_id", client_id.clone()),
        ("code_verifier", verifier),
        ("resource", mcp_url.to_string()),
    ];
    if let Some(secret) = &client_secret {
        pairs.push(("client_secret", secret.clone()));
    }
    let form = url::form_urlencoded::Serializer::new(String::new()).extend_pairs(pairs.iter().map(|(key, value)| (*key, value.as_str()))).finish();
    let exchanged = client
        .post(&token_endpoint)
        .header(reqwest::header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(reqwest::header::ACCEPT, "application/json")
        .body(form)
        .send()
        .map_err(|error| format!("The sign-in token request failed. {error}"))?;
    let token_status = exchanged.status();
    let token_body = read_limited_response(exchanged, "sign-in token")?;
    if !token_status.is_success() {
        return Err(format!("The connector sign-in token request returned HTTP {}.", token_status.as_u16()));
    }
    let token: Value = serde_json::from_str(&token_body).map_err(|_| "The sign-in token reply was not valid.".to_string())?;
    let access_token = token.get("access_token").and_then(Value::as_str).filter(|value| !value.is_empty()).ok_or("The sign-in did not return an access token.")?.to_string();
    let expires_at = token.get("expires_in").and_then(Value::as_u64).map(|seconds| now_secs().saturating_add(seconds));
    let bundle = json!({
        "kind": "oauth",
        "access_token": access_token,
        "refresh_token": token.get("refresh_token").and_then(Value::as_str),
        "client_id": client_id,
        "client_secret": client_secret,
        "token_endpoint": token_endpoint,
        "expires_at": expires_at,
        "resource": mcp_url,
    });
    Ok(bundle.to_string())
}

struct McpSession {
    url: String,
    token: Option<String>,
    session: Option<String>,
    protocol_version: Option<String>,
    client: reqwest::blocking::Client,
}

impl McpSession {
    fn new(url: &str, token: Option<String>) -> Result<Self, String> {
        valid_mcp_url(url)?;
        Ok(Self { url: url.to_string(), token, session: None, protocol_version: None, client: http_client()? })
    }

    fn post(&mut self, body: Value, expect_body: bool) -> Result<Option<Value>, String> {
        let request_id = body.get("id").and_then(Value::as_u64);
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
        if let Some(version) = &self.protocol_version {
            request = request.header("mcp-protocol-version", version.clone());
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
        let text = read_limited_response(response, "connector")?;
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err("The connector needs a sign-in. Open AI and connectors and connect it with the browser or add a token.".into());
        }
        if !status.is_success() {
            return Err(format!("The connector returned HTTP {}.", status.as_u16()));
        }
        if !expect_body || text.trim().is_empty() {
            return Ok(None);
        }
        let value = if content_type.contains("text/event-stream") || text.trim_start().starts_with("event:") || text.trim_start().starts_with("data:") {
            parse_sse_json(&text, request_id).ok_or("The connector sent an unexpected stream reply.")?
        } else {
            let parsed: Value = serde_json::from_str(&text).map_err(|_| "The connector sent an unexpected reply.".to_string())?;
            if let Some(id) = request_id {
                if let Some(items) = parsed.as_array() {
                    items.iter().find(|item| item.get("id").and_then(Value::as_u64) == Some(id)).cloned().ok_or("The connector sent an unexpected reply.")?
                } else {
                    parsed
                }
            } else {
                parsed
            }
        };
        if let Some(error) = value.get("error") {
            let message = error.get("message").and_then(Value::as_str).unwrap_or("The connector returned an error.");
            return Err(message.to_string());
        }
        Ok(Some(value))
    }

    fn initialize(&mut self) -> Result<(), String> {
        self.protocol_version = None;
        self.session = None;
        let reply = self.post(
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
        )?.ok_or("The connector did not answer the initialize request.")?;
        let negotiated = reply.pointer("/result/protocolVersion").and_then(Value::as_str).unwrap_or("2025-03-26");
        if !negotiated.starts_with("2025-") && !negotiated.starts_with("2024-") {
            return Err("The connector uses an unsupported MCP protocol version.".into());
        }
        self.protocol_version = Some(negotiated.to_string());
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
        let tool = tool.trim();
        if tool.is_empty() || tool.chars().count() > 128 || tool.chars().any(char::is_control) {
            return Err("Enter a valid connector tool name.".into());
        }
        self.initialize()?;
        let mut result = self
            .post(
                json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": tool, "arguments": arguments } }),
                true,
            )?
            .ok_or("The connector did not return a result.")?;
        if let Some(true) = result.pointer("/result/isError").and_then(Value::as_bool) {
            let text = result.pointer("/result/content").map(compact_mcp_content).unwrap_or_default();
            return Err(if text.is_empty() { "The connector tool failed.".into() } else { text });
        }
        Ok(result.get_mut("result").map(Value::take).unwrap_or(Value::Null))
    }
}

fn compact_mcp_content(content: &Value) -> String {
    let mut text = String::new();
    let items = content
        .as_array()
        .or_else(|| content.get("content").and_then(Value::as_array));
    if let Some(items) = items {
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

fn refresh_connector_token(root: &Path, id: &str, bundle: &mut Value) -> Option<String> {
    let current = bundle.get("access_token").and_then(Value::as_str).unwrap_or("").to_string();
    let expires_at = bundle.get("expires_at").and_then(Value::as_u64).unwrap_or(u64::MAX);
    if !current.is_empty() && now_secs().saturating_add(60) < expires_at {
        return Some(current);
    }
    let refresh = bundle.get("refresh_token").and_then(Value::as_str)?.to_string();
    let client_id = bundle.get("client_id").and_then(Value::as_str)?.to_string();
    let endpoint = public_endpoint(bundle.get("token_endpoint").and_then(Value::as_str)?, "sign-in server").ok()?;
    let mut pairs: Vec<(&str, String)> = vec![
        ("grant_type", "refresh_token".into()),
        ("refresh_token", refresh),
        ("client_id", client_id),
    ];
    if let Some(secret) = bundle.get("client_secret").and_then(Value::as_str) {
        pairs.push(("client_secret", secret.to_string()));
    }
    if let Some(resource) = bundle.get("resource").and_then(Value::as_str) {
        pairs.push(("resource", resource.to_string()));
    }
    let form = url::form_urlencoded::Serializer::new(String::new()).extend_pairs(pairs.iter().map(|(key, value)| (*key, value.as_str()))).finish();
    let client = http_client().ok()?;
    let response = client
        .post(&endpoint)
        .header(reqwest::header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .header(reqwest::header::ACCEPT, "application/json")
        .body(form)
        .send()
        .ok()?;
    if !response.status().is_success() {
        return if current.is_empty() { None } else { Some(current) };
    }
    let body = read_limited_response(response, "connector token refresh").ok()?;
    let token: Value = serde_json::from_str(&body).ok()?;
    let access = token.get("access_token").and_then(Value::as_str).filter(|value| !value.is_empty())?.to_string();
    bundle["access_token"] = json!(access);
    if let Some(next_refresh) = token.get("refresh_token").and_then(Value::as_str) {
        bundle["refresh_token"] = json!(next_refresh);
    }
    if let Some(seconds) = token.get("expires_in").and_then(Value::as_u64) {
        bundle["expires_at"] = json!(now_secs().saturating_add(seconds));
    }
    let mut secrets = read_secret_map(root);
    secrets.insert(id.to_string(), bundle.to_string());
    let _ = write_secret_map(root, &secrets);
    Some(access)
}

fn connector_token(root: &Path, id: &str) -> Option<String> {
    let raw = read_secret_map(root).remove(id)?;
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') {
        return Some(raw);
    }
    let mut bundle: Value = serde_json::from_str(trimmed).ok()?;
    refresh_connector_token(root, id, &mut bundle)
}

fn test_connector(root: &Path, id: &str) -> Result<ConnectorTest, String> {
    let connector = load_connectors(root).into_iter().find(|row| row.id == id).ok_or("Connector not found.")?;
    if !connector.enabled {
        return Err("Enable this connector before testing it.".into());
    }
    let mut session = McpSession::new(&connector.url, connector_token(root, id))?;
    let tools = session.list_tools()?;
    Ok(ConnectorTest {
        message: format!("Connected. {} tool(s) are available.", tools.len()),
        tools,
    })
}

#[tauri::command]
pub(crate) fn assistant_open_link(app: AppHandle, url: String) -> Result<(), String> {
    let url = public_endpoint(&url, "link")?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| format!("Windows could not open the browser. {error}"))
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
pub(crate) async fn assistant_connector_oauth(
    app: AppHandle,
    id: Option<String>,
    name: String,
    url: String,
) -> Result<AssistantView, String> {
    let worker = app.clone();
    tauri::async_runtime::spawn_blocking(move || connector_oauth_blocking(&worker, id.as_deref(), &name, &url))
        .await
        .map_err(|_| "The browser sign-in task stopped.".to_string())?
}

fn connector_oauth_blocking(app: &AppHandle, id: Option<&str>, name: &str, url: &str) -> Result<AssistantView, String> {
    let root = assistant_root(app)?;
    if !admin::controls(app).allow_connectors {
        return Err("Connectors are disabled by the admin.".into());
    }
    let name = validate_connector_name(name)?;
    let url = valid_mcp_url(url)?;
    let bundle = oauth_flow(app, &url)?;
    let mut connectors = load_connectors(&root);
    let existing = id.and_then(|value| connectors.iter().position(|row| row.id == value));
    let (connector_id, connector_name) = if let Some(index) = existing {
        connectors[index].name = name.clone();
        connectors[index].url = url.clone();
        connectors[index].enabled = true;
        (connectors[index].id.clone(), name.clone())
    } else {
        if connectors.len() >= 20 {
            return Err("You can add up to 20 connectors.".into());
        }
        let new_id = Uuid::new_v4().to_string();
        connectors.push(Connector { id: new_id.clone(), name: name.clone(), url: url.clone(), enabled: true });
        (new_id, name.clone())
    };
    let mut secrets = read_secret_map(&root);
    secrets.insert(connector_id, bundle);
    write_secret_map(&root, &secrets)?;
    write_json(&root.join("connectors.json"), &connectors)?;
    audit_actor(app, "assistant", &format!("Connected connector {connector_name} with browser sign-in"));
    build_view(app, &root)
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
    if !connector.enabled {
        return Err("Enable this connector before running its tools.".into());
    }
    let tool = tool.trim().to_string();
    if tool.is_empty() || tool.chars().count() > 128 || tool.chars().any(char::is_control) {
        return Err("Enter a valid connector tool name.".into());
    }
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
    let ffprobe = tools.ffprobe_path();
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

fn probe_video_dimensions(tools: &engine::Tools, input: &Path) -> Result<(u32, u32), String> {
    let ffprobe = tools.ffprobe_path();
    let args: Vec<String> = [
        "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height",
        "-of", "default=nw=1:nk=1", &input.to_string_lossy(),
    ]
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
    .map_err(|error| format!("Could not read the video size. {error}"))?;
    let mut numbers = output
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok());
    match (numbers.next(), numbers.next()) {
        (Some(width), Some(height)) if width > 0 && height > 0 => Ok((width, height)),
        _ => Err("The video size could not be read.".into()),
    }
}

fn reel_preset(format: &str) -> ExportPreset {
    match format {
        "square" => ExportPreset::Square,
        "widescreen" => ExportPreset::Widescreen,
        _ => ExportPreset::Vertical,
    }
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

fn extract_page_hint(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    for marker in ["page name:", "page:", "as page ", "to page "] {
        if let Some(index) = lower.find(marker) {
            let rest = text[index + marker.len()..].trim_start_matches([' ', ':', '-']);
            if let Some(stripped) = rest.strip_prefix('"') {
                if let Some(end) = stripped.find('"') {
                    let value = stripped[..end].trim();
                    if !value.is_empty() {
                        return Some(value.chars().take(200).collect());
                    }
                }
            }
            let value = rest
                .split([',', '\n'])
                .next()
                .unwrap_or("")
                .split(" then ")
                .next()
                .unwrap_or("")
                .trim()
                .trim_matches('"');
            if !value.is_empty() && value.len() <= 300 {
                return Some(value.to_string());
            }
        }
    }
    None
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

fn local_asset_plan(app: &AppHandle, text: &str) -> Option<Plan> {
    let lower = text.to_lowercase();
    let (action, cut) = if let Some(pos) = lower.rfind(" as music") {
        (Some(crate::studio_actions::ASSET_SEND_MUSIC), pos)
    } else if let Some(pos) = lower.rfind(" as sfx") {
        (Some(crate::studio_actions::ASSET_SEND_SFX), pos)
    } else if let Some(pos) = lower.rfind(" as logo") {
        (Some(crate::studio_actions::ASSET_SEND_LOGO), pos)
    } else if let Some(pos) = lower.rfind(" as overlay") {
        (Some(crate::studio_actions::ASSET_SEND_OVERLAY), pos)
    } else if let Some(pos) = lower.rfind(" as title background") {
        (Some(crate::studio_actions::ASSET_SEND_TITLE_BACKGROUND), pos)
    } else if let Some(pos) = lower.rfind(" as background") {
        (Some(crate::studio_actions::ASSET_SEND_BACKGROUND), pos)
    } else if let Some(pos) = lower.rfind(" on this clip") {
        (None, pos)
    } else {
        return None;
    };
    let mut query = text[..cut].trim();
    let mut verb_found = false;
    for verb in ["add ", "use ", "put ", "set ", "send ", "place "] {
        if query.to_lowercase().starts_with(verb) {
            query = query[verb.len()..].trim();
            verb_found = true;
            break;
        }
    }
    if !verb_found || query.is_empty() {
        return None;
    }
    let asset = match crate::asset_library::resolve_asset(app, query) {
        Ok(asset) => asset,
        Err(error) => return Some(Plan { say: error, actions: Vec::new(), post: None }),
    };
    let action_id = match action {
        Some(id) => id,
        None => match asset.kind.as_str() {
            "audio" => crate::studio_actions::ASSET_SEND_MUSIC,
            "image" => crate::studio_actions::ASSET_SEND_OVERLAY,
            "video" => crate::studio_actions::ASSET_SEND_CLIP,
            _ => return Some(Plan { say: "That asset is a built-in tool, not a media file I can place on a clip.".into(), actions: Vec::new(), post: None }),
        },
    };
    if let Err(error) = crate::studio_actions::route_asset_action(action_id, &asset.kind) {
        return Some(Plan { say: error, actions: Vec::new(), post: None });
    }
    let say = format!("I found {} ({}). I will use it with the {} action after you confirm the preview.", asset.title, asset.id, action_id.replace('_', " "));
    Some(Plan {
        say,
        actions: vec![PlanAction::UseAsset {
            name: action_id.into(),
            asset_id: asset.id.clone(),
            title: asset.title.clone(),
            kind: asset.kind.clone(),
        }],
        post: None,
    })
}

fn registry_asset_query(app: &AppHandle, studio: &crate::studio::Studio, raw: &str) -> String {
    let clean = raw.trim().trim_matches(|c: char| matches!(c, '"' | '\'' | '.' | ',' | ';' | ' '));
    if clean.is_empty() {
        return String::new();
    }
    match crate::studio_actions::resolve_registry_target(app, clean) {
        Ok(crate::studio_actions::RegistryTarget::Asset(asset)) => asset.title,
        Ok(crate::studio_actions::RegistryTarget::Library(target)) => target.id.to_string(),
        Err(_) => clean.to_string(),
    }
}

fn registry_clause_asset(text: &str, lower: &str, marker: &str, verbs: &[&str]) -> Option<(usize, String)> {
    let marker_pos = lower.find(marker)?;
    let prefix = &lower[..marker_pos];
    let mut best: Option<(usize, usize)> = None;
    for verb in verbs {
        if let Some(index) = prefix.rfind(verb) {
            if best.is_none_or(|(best_index, _)| index > best_index) {
                best = Some((index, verb.len()));
            }
        }
    }
    let (verb_index, verb_len) = best?;
    let start = verb_index + verb_len;
    let raw = text.get(start..marker_pos)?.trim();
    let mut query = raw.trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | '.' | ';' | ' '));
    for article in ["the ", "a ", "an "] {
        if let Some(stripped) = query.strip_prefix(article) {
            query = stripped.trim();
        }
    }
    if query.is_empty() {
        None
    } else {
        Some((verb_index, query.to_string()))
    }
}

fn registry_number_before(text: &str, needle: &str) -> Option<u32> {
    let lower = text.to_lowercase();
    let pos = lower.find(needle)?;
    let before = lower[..pos].split_whitespace().last()?;
    before.parse::<u32>().ok()
}

fn add_step(found: &mut Vec<(usize, String, BTreeMap<String, String>)>, position: usize, action: &str, inputs: BTreeMap<String, String>) {
    if !found.iter().any(|(_, existing, _)| existing == action) {
        found.push((position, action.to_string(), inputs));
    }
}

fn tool_check_filter(lower: &str) -> Option<String> {
    let asks_all = lower.contains("what tools")
        || lower.contains("which tools")
        || lower.contains("tools do i have")
        || lower.contains("tools are installed")
        || lower.contains("tool check")
        || lower.contains("check tools")
        || lower.contains("check local tools")
        || lower.contains("check my tools")
        || lower.contains("tool_check");
    if asks_all {
        return Some("all".into());
    }
    let candidates = [
        ("ollama", "ollama"),
        ("piper", "piper"),
        ("ffmpeg", "ffmpeg"),
        ("ffprobe", "ffprobe"),
        ("whisper", "whisper"),
        ("yt-dlp", "yt-dlp"),
        ("ytdlp", "yt-dlp"),
    ];
    let diagnostic = lower.contains("ready")
        || lower.contains("installed")
        || lower.contains("present")
        || lower.contains("available")
        || lower.contains("running")
        || lower.contains("version")
        || lower.starts_with("check ")
        || lower.contains("do i have")
        || lower.contains("is there")
        || lower.contains("is my");
    if !diagnostic {
        return None;
    }
    candidates
        .iter()
        .find(|(word, _)| lower.contains(word))
        .map(|(_, id)| (*id).to_string())
}

fn translation_request(text: &str, lower: &str) -> Option<(Option<String>, String)> {
    let mentions = lower.contains("translate")
        || (lower.contains("dub") && (lower.contains("caption") || lower.contains("subtitle") || lower.contains("voice") || lower.contains("audio")));
    if !mentions {
        return None;
    }
    let captions_only = lower.contains("captions only")
        || lower.contains("captions-only")
        || lower.contains("caption only")
        || lower.contains("no dub")
        || lower.contains("without dubbing")
        || lower.contains("without a dub")
        || (lower.contains("caption") && !lower.contains("dub") && !lower.contains("translate into"));
    let mode = if captions_only { "captions".to_string() } else { "dub".to_string() };
    let languages = [
        ("Spanish", "es"), ("English", "en"), ("French", "fr"), ("German", "de"),
        ("Italian", "it"), ("Portuguese", "pt"), ("Dutch", "nl"), ("Russian", "ru"),
        ("Chinese", "zh"), ("Japanese", "ja"), ("Korean", "ko"), ("Polish", "pl"),
        ("Turkish", "tr"), ("Arabic", "ar"), ("Hindi", "hi"), ("Ukrainian", "uk"),
        ("Czech", "cs"), ("Swedish", "sv"), ("Norwegian", "no"), ("Danish", "da"),
        ("Finnish", "fi"), ("Greek", "el"), ("Hebrew", "he"), ("Romanian", "ro"),
        ("Hungarian", "hu"), ("Vietnamese", "vi"),
    ];
    let mut found: Option<(usize, String)> = None;
    for (name, _) in languages {
        let needle = name.to_lowercase();
        if let Some(pos) = lower.find(&needle) {
            let before = &lower[..pos];
            let preferred = before.ends_with("into ") || before.ends_with("to ") || before.ends_with("in ") || before.ends_with("as ");
            let score = if preferred { 0 } else { 1 };
            if found.as_ref().is_none_or(|(best, _)| score < *best) {
                found = Some((score, name.to_string()));
            }
        }
    }
    if found.is_none() {
        for marker in [" into ", " to ", " in "] {
            if let Some(pos) = lower.find(marker) {
                let rest = &text[pos + marker.len()..];
                let token = rest.split_whitespace().next().unwrap_or("").trim_matches(|c: char| !c.is_alphabetic());
                if !token.is_empty() && token.len() <= 24 && !["dub", "captions", "caption", "it", "this", "that", "the"].contains(&token.to_lowercase().as_str()) {
                    let mut chars = token.chars();
                    if let Some(first) = chars.next() {
                        found = Some((2, format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase())));
                    }
                }
            }
        }
    }
    Some((found.map(|(_, name)| name), mode))
}

fn local_registry_plan(app: &AppHandle, text: &str) -> Option<Plan> {
    let studio = app.state::<crate::studio::Studio>();
    let state = crate::studio_actions::project_state(app, &studio).ok()?;
    let lower = text.to_lowercase();
    if let Some((language, mode)) = translation_request(text, &lower) {
        let Some(language) = language else {
            return Some(Plan {
                say: "Which language should I translate into? For example: translate this into Spanish and dub it.".into(),
                actions: Vec::new(),
                post: None,
            });
        };
        let mut inputs = BTreeMap::new();
        inputs.insert("language".into(), language.clone());
        inputs.insert("mode".into(), mode.clone());
        let preview = crate::studio::translation::preview_translation(app, &studio, &language, &mode).ok();
        let say = match preview {
            Some(preview) if !preview.warning.is_empty() => format!("I can translate this into {language} in {mode} mode, but not yet: {}", preview.warning),
            Some(preview) => format!("I will translate the Studio project into {language} in {mode} mode. {} Confirm the preview to run it.", preview.summary),
            None => format!("I will translate the Studio project into {language} in {mode} mode. Confirm the preview to run it."),
        };
        return Some(Plan {
            say,
            actions: vec![PlanAction::Registry {
                action_id: crate::studio_actions::TRANSLATE_DUB.into(),
                inputs,
                captions: None,
            }],
            post: None,
        });
    }
    if let Some(filter) = tool_check_filter(&lower) {
        let mut inputs = BTreeMap::new();
        inputs.insert("tool".into(), filter.clone());
        let answer = crate::tooling::answer(app, &filter)
            .unwrap_or_else(|error| format!("The local tool check failed: {error}"));
        return Some(Plan {
            say: format!("I checked the local tools on this PC.

{answer}"),
            actions: vec![PlanAction::Registry {
                action_id: crate::studio_actions::TOOL_CHECK.into(),
                inputs,
                captions: None,
            }],
            post: None,
        });
    }
    let mut found: Vec<(usize, String, BTreeMap<String, String>)> = Vec::new();

    // Asset clauses. First marker wins per clause; each action is added once.
    let asset_markers: [(&str, &[&str]); 9] = [
        (" as a title background", &["asset_send_title_background"]),
        (" as title background", &["asset_send_title_background"]),
        (" as a background clip", &["asset_send_background"]),
        (" as background clip", &["asset_send_background"]),
        (" as an overlay", &["asset_send_overlay"]),
        (" as overlay", &["asset_send_overlay"]),
        (" as a logo", &["asset_send_logo"]),
        (" as logo", &["asset_send_logo"]),
        (" as watermark", &["asset_send_logo"]),
    ];
    let verbs = ["move ", "add ", "use ", "put ", "send ", "place ", "set ", "save a copy of "];
    let mentions_provider = |value: &str| {
        let clean = value.to_lowercase();
        ["pixabay", "pexels", "giphy", "freesound", "openverse", "wikimedia"].iter().any(|name| clean.contains(name))
    };
    for (marker, actions) in asset_markers {
        if let Some((pos, query)) = registry_clause_asset(text, &lower, marker, &verbs) {
            if mentions_provider(&query) {
                continue;
            }
            let action = actions[0];
            if !found.iter().any(|(_, existing, _)| existing == action) {
                let mut inputs = BTreeMap::new();
                inputs.insert("assetId".into(), registry_asset_query(app, &studio, &query));
                add_step(&mut found, pos, action, inputs);
            }
        }
    }
    // "as sfx", "to music", "to project", "as a clip"
    for (markers, action) in [
        (vec![" as an sfx", " as sfx", " as sound effect", " as an effect", " to sfx", " on effects"], "asset_send_sfx"),
        (vec![" to the music", " to music", " as music", " on music", " to the music track"], "asset_send_music"),
        (vec![" to the studio project", " to the project", " to shared project", " to project"], "asset_add_to_project"),
        (vec![" as a new clip", " as a clip", " as clip"], "asset_send_clip"),
    ] {
        if found.iter().any(|(_, existing, _)| existing == action) {
            continue;
        }
        for marker in markers {
            if let Some((pos, query)) = registry_clause_asset(text, &lower, marker, &verbs) {
                if mentions_provider(&query) {
                    continue;
                }
                let mut inputs = BTreeMap::new();
                inputs.insert("assetId".into(), registry_asset_query(app, &studio, &query));
                add_step(&mut found, pos, action, inputs);
                break;
            }
        }
    }
    // Save a copy
    if !found.iter().any(|(_, existing, _)| existing == "asset_save_copy") {
        for marker in ["save a copy of ", "save copy of "] {
            if let Some(pos) = lower.find(marker) {
                let rest = text.get(pos + marker.len()..).unwrap_or("").trim();
                let query = rest.split([',', ';', '\n']).next().unwrap_or("").trim();
                let query = query.split(" and ").next().unwrap_or(query).trim();
                if !query.is_empty() {
                    let mut inputs = BTreeMap::new();
                    inputs.insert("assetId".into(), registry_asset_query(app, &studio, query));
                    add_step(&mut found, pos, "asset_save_copy", inputs);
                    break;
                }
            }
        }
    }
    // Show in folder for a Media Library item
    if !found.iter().any(|(_, existing, _)| existing == "asset_show_in_folder") {
        if let Some((pos, query)) = registry_clause_asset(text, &lower, " in folder", &["show ", "reveal "]) {
            let mut inputs = BTreeMap::new();
            inputs.insert("assetId".into(), registry_asset_query(app, &studio, &query));
            add_step(&mut found, pos, "asset_show_in_folder", inputs);
        }
    }
    // Preview an asset
    if !found.iter().any(|(_, existing, _)| existing == "asset_preview") {
        if let Some(pos) = lower.find("preview asset ") {
            let rest = text.get(pos + "preview asset ".len()..).unwrap_or("").trim();
            let query = rest.split([',', ';', '.', '\n']).next().unwrap_or("").trim();
            if !query.is_empty() {
                let mut inputs = BTreeMap::new();
                inputs.insert("assetId".into(), registry_asset_query(app, &studio, query));
                add_step(&mut found, pos, "asset_preview", inputs);
            }
        }
    }

    // Outside media: search a provider and bring the result into the Asset Library.
    if !found.iter().any(|(_, existing, _)| existing == crate::studio_actions::EXTERNAL_IMPORT) {
        let aliases: [(&str, &str); 7] = [
            ("pixabay", "pixabay"),
            ("pexels", "pexels"),
            ("giphy", "giphy"),
            ("freesound", "freesound"),
            ("openverse", "openverse"),
            ("wikimedia commons", "wikimedia"),
            ("wikimedia", "wikimedia"),
        ];
        let chosen = aliases
            .iter()
            .filter_map(|(alias, id)| lower.find(alias).map(|position| (position, *alias, *id)))
            .min_by_key(|(position, _, _)| *position);
        if let Some((provider_pos, alias, provider)) = chosen {
            let after_start = provider_pos + alias.len();
            let text_after = text.get(after_start..).unwrap_or("");
            let lower_after = lower.get(after_start..).unwrap_or("");
            let clean_query = |raw: &str| -> String {
                let mut value = raw.trim().to_string();
                for (marker, _) in [(" as an overlay", ""), (" as overlay", ""), (" as a title background", ""), (" as title background", ""), (" as a logo", ""), (" as logo", ""), (" as a background clip", ""), (" as background clip", ""), (" as a clip", ""), (" as clip", ""), (" as sfx", ""), (" as an sfx", ""), (" as music", ""), (" to music", ""), (" to project", ""), (" to the project", ""), (" to studio", ""), (" into the library", ""), (" to the library", ""), (" in the library", "")] {
                    if let Some(position) = value.to_lowercase().find(marker) {
                        value = value[..position].trim().to_string();
                    }
                }
                value.split([',', ';', '.', '\n']).next().unwrap_or("").trim().to_string()
            };
            let mut query = String::new();
            if let Some(position) = lower_after.find(" about ") {
                query = clean_query(text_after.get(position + 7..).unwrap_or(""));
            } else if let Some(position) = lower_after.find(" for ") {
                query = clean_query(text_after.get(position + 5..).unwrap_or(""));
            }
            if query.is_empty() {
                let before = text.get(..provider_pos).unwrap_or("").trim();
                let mut segment = before.rsplit(" and ").next().unwrap_or(before).trim().to_string();
                if segment.to_lowercase().ends_with(" from") {
                    segment = segment[..segment.len() - 5].trim().to_string();
                }
                let lower_segment = segment.to_lowercase();
                for verb in ["search for ", "search ", "find ", "add ", "get ", "download ", "bring in ", "bring ", "use ", "grab ", "take ", "pick ", "show "] {
                    if lower_segment.starts_with(verb) {
                        segment = segment[verb.len()..].trim().to_string();
                        break;
                    }
                }
                for article in ["the ", "a ", "an "] {
                    if segment.to_lowercase().starts_with(article) {
                        segment = segment[article.len()..].trim().to_string();
                    }
                }
                for media in ["photo", "image", "picture", "video", "clip", "gif", "music track", "music", "track", "song", "audio", "sound effect", "sfx", "sound"] {
                    let lower_seg = segment.to_lowercase();
                    if lower_seg.ends_with(&format!(" {media}")) {
                        segment = segment[..segment.len() - media.len() - 1].trim().to_string();
                        break;
                    }
                }
                for media in ["music track", "music", "track", "song", "audio", "sound effect", "sfx", "sound", "photo", "image", "picture", "video", "clip", "gif"] {
                    let lower_seg = segment.to_lowercase();
                    if lower_seg.starts_with(&format!("{media} ")) {
                        segment = segment[media.len() + 1..].trim().to_string();
                        break;
                    }
                }
                query = clean_query(&segment);
            }
            if !query.is_empty() && query.chars().count() <= 100 {
                let role = if lower.contains("as a title background") || lower.contains("as title background") {
                    "title_background"
                } else if lower.contains("as an overlay") || lower.contains("as overlay") {
                    "overlay"
                } else if lower.contains("as a logo") || lower.contains("as logo") {
                    "logo"
                } else if lower.contains("as a background clip") || lower.contains("as background clip") {
                    "background"
                } else if lower.contains("as a clip") || lower.contains("as clip") {
                    "clip"
                } else if lower.contains("sound effect") || lower.contains(" as sfx") || lower.contains(" as an sfx") {
                    "sfx"
                } else if lower.contains("music") || lower.contains("song") || lower.contains(" track") || lower.contains("audio") {
                    "music"
                } else {
                    "none"
                };
                let kind = if lower.contains("music") || lower.contains("audio") || lower.contains("song") || lower.contains("track") || lower.contains("sound") || lower.contains("sfx") {
                    "audio"
                } else if lower.contains("video") || lower.contains("clip") || lower.contains("footage") {
                    "video"
                } else if lower.contains("photo") || lower.contains("picture") || lower.contains("image") || lower.contains("gif") {
                    "image"
                } else if provider == "freesound" {
                    "audio"
                } else {
                    "image"
                };
                let mut inputs = BTreeMap::new();
                inputs.insert("provider".into(), provider.to_string());
                inputs.insert("query".into(), query);
                inputs.insert("kind".into(), kind.to_string());
                inputs.insert("role".into(), role.to_string());
                inputs.insert("page".into(), "1".into());
                inputs.insert("resultIndex".into(), "1".into());
                add_step(&mut found, provider_pos, crate::studio_actions::EXTERNAL_IMPORT, inputs);
            }
        }
    }

    // Download
    let urls = extract_urls(text);
    if let Some(url) = urls.first() {
        if lower.contains("download") {
            let pos = lower.find("download").unwrap_or(0);
            let mut inputs = BTreeMap::new();
            inputs.insert("url".into(), url.clone());
            if lower.contains("mp3") || lower.contains("audio only") {
                inputs.insert("mode".into(), "mp3".into());
            } else if lower.contains("m4a") {
                inputs.insert("mode".into(), "m4a".into());
            } else {
                inputs.insert("mode".into(), "best".into());
            }
            add_step(&mut found, pos, "download", inputs);
        }
    }

    // Split/export clips, including vertical clips with captions
    let wants_export = lower.contains("export") || lower.contains("split ") || lower.contains("make ") || lower.contains("create ");
    let wants_clip = lower.contains("clip") || lower.contains("reel") || lower.contains("short");
    if wants_export && wants_clip {
        let pos = ["export", "split", "make", "create"].iter().filter_map(|word| lower.find(word)).min().unwrap_or(0);
        let local_paths = extract_local_paths(text);
        let input_path = local_paths.first().cloned()
            .or_else(|| studio.selected_source_path())
            .unwrap_or_default();
        let mut inputs = BTreeMap::new();
        inputs.insert("input".into(), input_path);
        let format = if lower.contains("square") {
            "square"
        } else if lower.contains("widescreen") || lower.contains("wide ") || lower.contains("16:9") {
            "widescreen"
        } else {
            "vertical"
        };
        inputs.insert("formats".into(), format.into());
        if lower.contains("vertical") || lower.contains("reel") || lower.contains("short") {
            inputs.insert("count".into(), "1".into());
            if let Some(count) = registry_number_before(text, "reel").or_else(|| registry_number_before(text, "clip")) {
                inputs.insert("count".into(), count.to_string());
            }
        }
        if lower.contains("caption") {
            inputs.insert("captions".into(), "yes".into());
        }
        if let Some(title) = extract_title(text) {
            inputs.insert("title".into(), title);
        }
        add_step(&mut found, pos, "create_reels", inputs);
    }

    // Open upload page
    let platform_word = ["youtube", "tiktok", "instagram", "facebook"].iter().find(|name| lower.contains(**name)).copied();
    let wants_browser = lower.contains("upload page") || lower.contains("open browser") || (lower.starts_with("open ") && platform_word.is_some());
    if wants_browser {
        let pos = lower.find("open").unwrap_or(0);
        let mut inputs = BTreeMap::new();
        inputs.insert("platform".into(), platform_word.unwrap_or("youtube").into());
        add_step(&mut found, pos, "open_browser", inputs);
    }

    // Open folder
    if lower.contains("open folder") || lower.contains("open the folder") {
        let pos = lower.find("open folder").or_else(|| lower.find("open the folder")).unwrap_or(0);
        let path = extract_local_paths(text).first().cloned().unwrap_or_else(|| {
            state.outputs.last().and_then(|output| Path::new(&output.path).parent().map(|p| p.to_string_lossy().into_owned())).unwrap_or_default()
        });
        let mut inputs = BTreeMap::new();
        inputs.insert("path".into(), path);
        add_step(&mut found, pos, "open_folder", inputs);
    }

    // Connector tool
    if lower.contains("call connector") || lower.contains("connector tool") || lower.contains("call tool ") {
        let pos = lower.find("call ").unwrap_or(0);
        let mut connector = String::new();
        let mut tool = String::new();
        if let Some(index) = lower.find("connector ") {
            let rest = text.get(index + "connector ".len()..).unwrap_or("");
            connector = rest.split_whitespace().next().unwrap_or("").trim_matches(|c: char| matches!(c, ',' | '.' | '"')).to_string();
        }
        if let Some(index) = lower.find("tool ") {
            let rest = text.get(index + "tool ".len()..).unwrap_or("");
            tool = rest.split_whitespace().next().unwrap_or("").trim_matches(|c: char| matches!(c, ',' | '.' | '"')).to_string();
        }
        let mut inputs = BTreeMap::new();
        inputs.insert("connector".into(), connector);
        inputs.insert("tool".into(), tool);
        inputs.insert("arguments".into(), "{}".into());
        add_step(&mut found, pos, "mcp_call", inputs);
    }

    // Post publish (draft through registry) or prepare Facebook post (old browser action)
    let wants_post_publish = lower.contains("publish");
    let wants_facebook_prepare = lower.contains("prepare") && lower.contains("facebook");
    if wants_post_publish && !wants_facebook_prepare {
        let platform = platform_word.unwrap_or("youtube");
        let pos = lower.find("publish").unwrap_or(0);
        let draft = state.post_drafts.iter().find(|draft| draft.platform == platform);
        let mut inputs = BTreeMap::new();
        inputs.insert("platform".into(), platform.into());
        inputs.insert("title".into(), draft.map(|d| d.title.clone()).unwrap_or_default());
        inputs.insert("description".into(), draft.map(|d| d.description.clone()).unwrap_or_default());
        inputs.insert("tags".into(), draft.map(|d| d.tags.clone()).unwrap_or_default());
        add_step(&mut found, pos, "post_publish", inputs);
    } else if wants_facebook_prepare {
        let pos = lower.find("prepare").unwrap_or(0);
        let mut inputs = BTreeMap::new();
        if let Some(page) = extract_page_hint(text) {
            inputs.insert("page".into(), page);
        }
        add_step(&mut found, pos, "publish_facebook", inputs);
    }

    if found.is_empty() {
        return None;
    }
    found.sort_by_key(|(position, _, _)| *position);
    found.dedup_by(|a, b| a.1 == b.1);
    let titles: Vec<String> = found.iter().filter_map(|(_, action, _)| {
        crate::studio_actions::registry_spec(action).ok().map(|spec| spec.title)
    }).collect();
    let actions: Vec<PlanAction> = found.into_iter().map(|(_, action, inputs)| {
        let captions = inputs.get("captions").map(|value| matches!(value.to_lowercase().as_str(), "yes" | "true" | "on" | "1"));
        PlanAction::Registry { action_id: action, inputs, captions }
    }).collect();
    Some(Plan {
        say: format!("I found {} registry step(s): {}. Review the preview, then click Continue.", actions.len(), titles.join(", ")),
        actions,
        post: None,
    })
}

fn local_plan(text: &str, attachments: &[Attachment]) -> Plan {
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

    let local_file = paths.first().cloned().or_else(|| {
        attachments.iter().find(|item| item.kind == "video").map(|item| item.path.clone())
    });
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
    let wants_browser = lower.contains("open browser") || lower.contains("open facebook") || lower.contains("open instagram") || lower.contains("open tiktok") || lower.contains("open youtube") || lower.contains("open the upload page") || lower.contains("upload page");
    let wants_publish = !wants_browser
        && lower.contains("facebook")
        && (lower.contains("post ") || lower.contains("post them") || lower.contains("post the") || lower.contains("publish") || lower.contains("upload"));
    let mut say = if !urls.is_empty() && wants_download {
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
                captions: None,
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
                captions: None,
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

    if wants_publish {
        let create_page = lower.contains("create a page") || lower.contains("create new page") || lower.contains("new page");
        actions.push(PlanAction::PublishFacebook {
            page: extract_page_hint(text),
            create_page: create_page.then_some(true),
        });
        if say.starts_with("I can work with links") {
            say = if create_page {
                "I will open Chromium, create a new Facebook Page, and prepare your reels for your confirmation before publishing.".into()
            } else {
                "I will open Chromium with your Facebook session and prepare your reels for your confirmation before publishing.".into()
            };
        } else {
            say.push_str(" I will open Chromium and prepare the post for your confirmation before publishing.");
        }
    }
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
The user may attach images, videos, audio or documents. Use the local path of an attached video as the create_reels input when the user asks to split it. Use image attachments as visual context.\n\
Reply ONLY with valid JSON in this shape:\n\
{\"say\":\"short friendly message\",\"actions\":[...],\"post\":{\"platform\":\"instagram|facebook|tiktok|youtube|threads|x|snapchat|linkedin\",\"caption\":\"...\",\"hashtags\":\"#tag1 #tag2\",\"videoPath\":\"\"}}\n\
Allowed actions:\n\
{\"action\":\"download\",\"url\":\"https://...\",\"mode\":\"best|mp4|mp3|m4a\",\"folder\":\"optional folder\"}\n\
{\"action\":\"create_reels\",\"input\":\"local file path, or @last for the file downloaded by the previous action\",\"title\":\"series or movie title\",\"count\":3,\"partSeconds\":null,\"style\":\"reel|episode|part|movie|season\",\"startNumber\":1,\"startSeason\":1,\"episodesPerSeason\":10,\"formats\":[\"vertical\"],\"outputFolder\":\"optional folder\"}\n\
{\"action\":\"open_browser\",\"platform\":\"facebook\",\"pageUrl\":null}\n\
{\"action\":\"open_folder\",\"path\":\"folder path\"}\n\
{\"action\":\"mcp_call\",\"connector\":\"connector name or id\",\"tool\":\"tool name\",\"arguments\":{}}\n\
{\"action\":\"publish_facebook\",\"page\":\"Page name or Page link (optional)\",\"createPage\":false}\n\
Rules: use max 5 actions. Use only these tools. For a download then split, use download first and create_reels with input \"@last\". Choose count OR partSeconds, not both. Default format is vertical. Do not claim an action happened before it runs. Put a caption and hashtags in post when clips or media are produced. publish_facebook opens Chromium with the user's Facebook session, picks or creates the Page, uploads the reels and stops for the user's confirmation before publishing. Never say a reel was published before the user confirms. Never ask for passwords or payment details.\n"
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

fn attachment_images(attachments: &[Attachment]) -> Vec<(String, String)> {
    let mut images: Vec<(String, String)> = Vec::new();
    for item in attachments.iter().filter(|item| item.kind == "image").take(4) {
        let path = Path::new(&item.path);
        let Ok(meta) = fs::metadata(path) else {
            continue;
        };
        if meta.len() > MAX_IMAGE_BYTES {
            continue;
        }
        let Ok(bytes) = fs::read(path) else {
            continue;
        };
        let ext = path.extension().and_then(|value| value.to_str()).unwrap_or("").to_lowercase();
        let mime = match ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            "gif" => "image/gif",
            "bmp" => "image/bmp",
            _ => "image/png",
        };
        images.push((mime.to_string(), BASE64.encode(bytes)));
    }
    images
}

fn build_user_content(ctx: &RunCtx, text: &str, history: &[ChatMessage], attachments: &[Attachment]) -> String {
    let mut transcript = String::new();
    for message in history.iter().rev().take(8).collect::<Vec<_>>().into_iter().rev() {
        transcript.push_str(&format!("{}: {}\n", message.role, message.text.chars().take(700).collect::<String>()));
    }
    let mut content = format!("Conversation so far:\n{transcript}\nUser request: {text}");
    if !attachments.is_empty() {
        content.push_str("\nAttachments:\n");
        for item in attachments {
            content.push_str(&format!("- {} ({}, {} bytes): {}\n", item.name, item.kind, item.size, item.path));
        }
    }
    if let Some(last) = &ctx.last_video {
        content.push_str(&format!("Last video artifact: {last}\n"));
    }
    content
}

fn parse_openai_reply(body: &str) -> Result<String, String> {
    let reply: Value = serde_json::from_str(body).map_err(|_| "The AI endpoint sent an unexpected reply.".to_string())?;
    if let Some(message) = reply.pointer("/error/message").and_then(Value::as_str) {
        return Err(format!("The AI provider returned an error: {}", message.chars().take(240).collect::<String>()));
    }
    reply
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "The AI endpoint returned no message content.".to_string())
}

fn parse_anthropic_reply(body: &str) -> Result<String, String> {
    let reply: Value = serde_json::from_str(body).map_err(|_| "The AI endpoint sent an unexpected reply.".to_string())?;
    if let Some(message) = reply.pointer("/error/message").and_then(Value::as_str) {
        return Err(format!("The AI provider returned an error: {}", message.chars().take(240).collect::<String>()));
    }
    let parts = reply.get("content").and_then(Value::as_array).ok_or("The AI endpoint returned no message content.")?;
    let mut text = String::new();
    for part in parts {
        if part.get("type").and_then(Value::as_str) == Some("text") {
            if let Some(value) = part.get("text").and_then(Value::as_str) {
                text.push_str(value);
            }
        }
    }
    if text.trim().is_empty() {
        Err("The AI endpoint returned no message content.".into())
    } else {
        Ok(text)
    }
}

fn parse_ollama_reply(body: &str) -> Result<String, String> {
    let reply: Value = serde_json::from_str(body).map_err(|_| "Ollama sent an unexpected reply.".to_string())?;
    if let Some(message) = reply.get("error").and_then(Value::as_str) {
        return Err(format!("Ollama returned an error: {}", message.chars().take(240).collect::<String>()));
    }
    reply
        .pointer("/message/content")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "Ollama returned no message content.".to_string())
}

fn call_model(ctx: &RunCtx, active: &ResolvedModel, text: &str, history: &[ChatMessage], attachments: &[Attachment]) -> Result<Plan, String> {
    let mut builder = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(if active.kind == "ollama" { 240 } else { 120 }));
    if active.kind == "ollama" {
        builder = builder.no_proxy();
    }
    let client = builder
        .build()
        .map_err(|_| "The AI network client could not start.".to_string())?;
    let user_content = build_user_content(ctx, text, history, attachments);
    let images = attachment_images(attachments);
    let reply_text = if active.kind == "ollama" {
        let base = active.base_url.trim_end_matches('/').trim_end_matches("/v1");
        let endpoint = format!("{base}/api/chat");
        let mut user_message = json!({ "role": "user", "content": user_content });
        if !images.is_empty() {
            user_message["images"] = json!(images.iter().map(|(_, data)| data.clone()).collect::<Vec<_>>());
        }
        let body = json!({
            "model": active.model,
            "stream": false,
            "format": "json",
            "options": { "temperature": 0.2 },
            "messages": [
                { "role": "system", "content": system_prompt(ctx) },
                user_message
            ]
        });
        let response = client
            .post(&endpoint)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(serde_json::to_vec(&body).map_err(|_| "The AI request could not be encoded.".to_string())?)
            .send()
            .map_err(|error| format!("Ollama could not be reached. Open Ollama and try again. {error}"))?;
        let status = response.status();
        let text_body = read_limited_response(response, "Ollama")?;
        if !status.is_success() {
            return Err(format!("Ollama returned HTTP {}. Check that the model is installed and running.", status.as_u16()));
        }
        parse_ollama_reply(&text_body)?
    } else if active.kind == "anthropic" {
        let key = active.key.as_deref().ok_or("An Anthropic API key is required.")?;
        let endpoint = format!("{}/messages", active.base_url.trim_end_matches('/'));
        let mut parts: Vec<Value> = vec![json!({ "type": "text", "text": user_content })];
        for (mime, data) in &images {
            parts.push(json!({
                "type": "image",
                "source": { "type": "base64", "media_type": mime, "data": data }
            }));
        }
        let body = json!({
            "model": active.model,
            "max_tokens": 2000,
            "temperature": 0.2,
            "system": system_prompt(ctx),
            "messages": [{ "role": "user", "content": parts }]
        });
        let response = client
            .post(&endpoint)
            .header("x-api-key", key.trim())
            .header("anthropic-version", "2023-06-01")
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(serde_json::to_vec(&body).map_err(|_| "The AI request could not be encoded.".to_string())?)
            .send()
            .map_err(|error| format!("The AI endpoint could not be reached. {error}"))?;
        let status = response.status();
        let text_body = read_limited_response(response, "AI")?;
        if !status.is_success() {
            return Err(format!("The AI endpoint returned HTTP {}. Check the API key, model and base URL.", status.as_u16()));
        }
        parse_anthropic_reply(&text_body)?
    } else {
        let endpoint = format!("{}/chat/completions", active.base_url.trim_end_matches('/'));
        let content = if images.is_empty() {
            json!(user_content)
        } else {
            let mut parts: Vec<Value> = vec![json!({ "type": "text", "text": user_content })];
            for (mime, data) in &images {
                parts.push(json!({
                    "type": "image_url",
                    "image_url": { "url": format!("data:{mime};base64,{data}") }
                }));
            }
            Value::Array(parts)
        };
        let body = json!({
            "model": active.model,
            "temperature": 0.2,
            "messages": [
                { "role": "system", "content": system_prompt(ctx) },
                { "role": "user", "content": content }
            ]
        });
        let mut request = client
            .post(&endpoint)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(serde_json::to_vec(&body).map_err(|_| "The AI request could not be encoded.".to_string())?);
        if let Some(key) = &active.key {
            request = request.header(reqwest::header::AUTHORIZATION, format!("Bearer {}", key.trim()));
        }
        let response = request.send().map_err(|error| format!("The AI endpoint could not be reached. {error}"))?;
        let status = response.status();
        let text_body = read_limited_response(response, "AI")?;
        if !status.is_success() {
            return Err(format!("The AI endpoint returned HTTP {}. Check the API key, model and base URL.", status.as_u16()));
        }
        parse_openai_reply(&text_body)?
    };
    parse_ai_plan(&reply_text)
}

pub(crate) struct RunCtx {
    pub(crate) app: AppHandle,
    pub(crate) actor: String,
    pub(crate) controls: Controls,
    pub(crate) artifacts: Vec<Artifact>,
    pub(crate) last_video: Option<String>,
    pub(crate) made_reels: Vec<String>,
    pub(crate) recent_videos: Vec<String>,
    pub(crate) downloads_display: String,
    pub(crate) connector_tools: Vec<(String, String, String)>,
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

pub(crate) fn run_download(ctx: &mut RunCtx, url: &str, mode_name: Option<&str>, folder: Option<&str>) -> Result<String, String> {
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

fn run_create_reels(ctx: &mut RunCtx, action_args: &PlanAction, smart_reframe: bool) -> Result<String, String> {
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
        captions: _,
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
    let ffmpeg = tools.ffmpeg_path();
    let source_stem = input_path.file_stem().and_then(|value| value.to_str()).unwrap_or("video");
    let cancel = AtomicBool::new(false);
    let formats_for_audit: Vec<ExportPreset> = chosen_formats.iter().map(|format| reel_preset(format)).collect();
    let needs_reframe = smart_reframe
        && formats_for_audit.iter().any(|preset| reframe::applicable(*preset));
    let source_dimensions = if needs_reframe {
        Some(probe_video_dimensions(&tools, &input_path)?)
    } else {
        None
    };
    let mut ran_paths: Vec<reframe::ReframeView> = Vec::new();
    let mut saved: Vec<String> = Vec::new();
    for (index, (start_ms, end_ms)) in parts.iter().enumerate() {
        let label = part_label(&display_title, &style, index, start_number, start_season, per_season);
        for format in &chosen_formats {
            let size = match format.as_str() {
                "square" => ("1080", "1080"),
                "widescreen" => ("1920", "1080"),
                _ => ("1080", "1920"),
            };
            let preset = reel_preset(format);
            let filter = if smart_reframe && reframe::applicable(preset) {
                let path = reframe::analyze_file(
                    &tools,
                    &input_path,
                    source_dimensions.unwrap_or((1920, 1080)),
                    *start_ms,
                    *end_ms,
                    preset,
                    &cancel,
                    &mut |_| {},
                )?;
                let filter = reframe::filter_for(&path, size.0.parse().unwrap_or(1080), size.1.parse().unwrap_or(1920));
                ran_paths.push(path);
                filter
            } else {
                format!(
                    "scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:color=black",
                    w = size.0,
                    h = size.1
                )
            };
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
    ctx.made_reels = saved.clone();
    let mut summary = format!("Created {} verified clip(s) in {}.", saved.len(), folder_text);
    if smart_reframe && formats_for_audit.iter().any(|preset| reframe::applicable(*preset)) {
        summary.push_str(&format!(
            " smart reframe: {}.",
            reframe::audit_note(smart_reframe, &formats_for_audit, &ran_paths)
        ));
    }
    Ok(summary)
}

pub(crate) fn run_open_browser(ctx: &RunCtx, platform: &str, page_url: Option<&str>) -> Result<String, String> {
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

pub(crate) fn run_open_folder(ctx: &RunCtx, path: &str) -> Result<String, String> {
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

pub(crate) fn run_mcp_call(ctx: &RunCtx, connector_query: &str, tool: &str, arguments: Option<&Value>) -> Result<String, String> {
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

fn video_file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("reel.mp4")
        .chars()
        .take(100)
        .collect()
}

fn valid_video_path(path: &str) -> bool {
    let file = Path::new(path.trim().trim_matches('"'));
    if !crate::is_normal_windows_path(file) || !file.is_file() {
        return false;
    }
    let ext = file.extension().and_then(|value| value.to_str()).unwrap_or("").to_lowercase();
    matches!(ext.as_str(), "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" | "flv" | "wmv")
}

fn compose_post_text(caption: &str, hashtags: &str) -> String {
    let caption = caption.trim();
    let hashtags = hashtags.trim();
    if caption.is_empty() { hashtags.to_string() }
    else if hashtags.is_empty() { caption.to_string() }
    else { format!("{caption}\n\n{hashtags}") }
}

fn fail_browser_step(app: &AppHandle, root: &Path, state: &mut browser::BrowserState, key: &str, label: &str, detail: &str) -> String {
    state.pending_confirmation = false;
    state.state = "failed".into();
    state.message = detail.to_string();
    browser_step(app, root, state, key, label, "failed", detail);
    detail.to_string()
}

fn prepare_pending_reel(app: &AppHandle, root: &Path, pending: &mut PendingBrowserPost) -> Result<(), String> {
    let video = pending.videos.get(pending.index).cloned().ok_or("No reel video is left to upload.")?;
    let name = video_file_name(&video);
    let reel_number = pending.index + 1;
    let total = pending.videos.len();
    pending.state.reel_index = reel_number;
    pending.state.current_video = video.clone();
    pending.state.pending_confirmation = false;
    pending.state.state = "preparing".into();
    pending.state.message = format!("Uploading reel {reel_number} of {total}...");
    pending.state.step("upload", "Upload reel", "running", &format!("Uploading \"{name}\" to Facebook..."));
    save_browser_state(root, &pending.state);
    if let Err(error) = pending.session.upload_reel(Path::new(&video)) {
        let detail = format!("Could not upload \"{name}\". {error}");
        return Err(fail_browser_step(app, root, &mut pending.state, "upload", "Upload reel", &detail));
    }
    browser_step(app, root, &mut pending.state, "upload", "Upload reel", "done", &format!("Uploaded \"{name}\" to Facebook."));
    let caption_text = compose_post_text(&pending.caption, &pending.hashtags);
    pending.state.step("caption", "Reel caption", "running", "Filling the caption and hashtags.");
    save_browser_state(root, &pending.state);
    if let Err(error) = pending.session.fill_caption(&caption_text) {
        let detail = format!("Could not fill the reel caption. {error}");
        return Err(fail_browser_step(app, root, &mut pending.state, "caption", "Reel caption", &detail));
    }
    browser_step(app, root, &mut pending.state, "caption", "Reel caption", "done", "Filled the caption and hashtags.");
    if let Err(error) = pending.session.publish_ready() {
        let detail = format!("The Facebook Post button is not ready. {error}");
        return Err(fail_browser_step(app, root, &mut pending.state, "confirm", "Confirm before publishing", &detail));
    }
    let page_label = if pending.page.trim().is_empty() { "Facebook" } else { pending.page.trim() };
    let detail = format!("Reel {reel_number} of {total} is ready on {page_label}. Confirm to publish.");
    pending.state.pending_confirmation = true;
    pending.state.state = "awaiting_confirmation".into();
    pending.state.message = detail.clone();
    browser_step(app, root, &mut pending.state, "confirm", "Confirm before publishing", "waiting", &detail);
    Ok(())
}

fn start_facebook_post_blocking(app: &AppHandle, videos: Vec<String>, caption: String, hashtags: String, page: Option<String>, create_page: bool) -> Result<browser::BrowserState, String> {
    let controls = admin::controls(app);
    if !controls.assistant_enabled {
        return Err("The assistant is disabled by the admin.".into());
    }
    if !controls.allow_browser_open {
        return Err("Opening browser pages is disabled for the assistant by the admin.".into());
    }
    let mut clean_videos: Vec<String> = Vec::new();
    for raw in videos {
        let path = raw.trim().trim_matches('"').to_string();
        if valid_video_path(&path) && !clean_videos.contains(&path) {
            clean_videos.push(path);
        }
        if clean_videos.len() >= 20 {
            break;
        }
    }
    if clean_videos.is_empty() {
        return Err("No reels or videos are ready to post. Make reels or attach a video first.".into());
    }
    let root = assistant_root(app)?;
    {
        let assistant = app.state::<Assistant>();
        let guard = assistant.browser.lock().map_err(|_| "The Facebook browser state is unavailable.".to_string())?;
        if guard.is_some() {
            return Err("Finish or cancel the current Facebook post first.".into());
        }
    }
    let clean_caption = caption.trim().chars().take(60000).collect::<String>();
    let caption_text = if clean_caption.is_empty() { "New reel\n\nWatch the full series. Follow for more.".to_string() } else { clean_caption };
    let clean_hashtags = hashtags.trim().chars().take(2000).collect::<String>();
    let hashtag_text = if clean_hashtags.is_empty() { make_hashtags(&caption_text, "facebook") } else { clean_hashtags };
    let page_name = page.as_deref().map(str::trim).filter(|value| !value.is_empty()).map(|value| value.chars().take(300).collect::<String>());
    let page_label = if create_page { page_name.clone().unwrap_or_else(|| "New Facebook Page".into()) } else { page_name.clone().unwrap_or_else(|| "Current Facebook Page or profile".into()) };
    let mut state = browser::BrowserState {
        state: "preparing".into(),
        reel_count: clean_videos.len(),
        page: page_label.clone(),
        caption: caption_text.clone(),
        hashtags: hashtag_text.clone(),
        message: "Opening Chromium...".into(),
        ..browser::BrowserState::default()
    };
    save_browser_state(&root, &state);
    state.step("open", "Open Chromium", "running", "Starting Chromium...");
    save_browser_state(&root, &state);
    let cookies_path = app.state::<AppState>().cookies();
    let cookies = match browser::read_facebook_cookies(cookies_path.as_deref()) {
        Ok(cookies) => cookies,
        Err(error) => {
            let detail = fail_browser_step(app, &root, &mut state, "open", "Open Chromium", &error);
            return Err(detail);
        }
    };
    let profile = root.join("chromium-profile");
    let mut session = match browser::ChromiumSession::launch(&profile) {
        Ok(session) => session,
        Err(error) => {
            let detail = fail_browser_step(app, &root, &mut state, "open", "Open Chromium", &error);
            return Err(detail);
        }
    };
    let open_detail = if cookies.is_empty() {
        "Opened Chromium with its saved Facebook profile.".to_string()
    } else {
        format!("Opened Chromium and loaded {} saved Facebook cookie(s).", cookies.len())
    };
    browser_step(app, &root, &mut state, "open", "Open Chromium", "done", &open_detail);
    state.step("session", "Facebook session", "running", "Checking the Facebook session in Chromium.");
    save_browser_state(&root, &state);
    let imported = match session.open_with_session(&cookies) {
        Ok(imported) => imported,
        Err(error) => {
            let detail = fail_browser_step(app, &root, &mut state, "session", "Facebook session", &error);
            return Err(detail);
        }
    };
    let session_detail = if imported > 0 {
        "Confirmed a signed-in Facebook session with the cookies from Settings."
    } else {
        "Confirmed a signed-in Facebook session in Chromium."
    };
    browser_step(app, &root, &mut state, "session", "Facebook session", "done", session_detail);
    state.step("page", if create_page { "Create a Page" } else { "Pick a Page" }, "running", if create_page { "Opening Facebook Page creation." } else { "Opening the Facebook Page composer." });
    save_browser_state(&root, &state);
    let page_detail = match session.prepare_page(page_name.as_deref(), create_page) {
        Ok(detail) => detail,
        Err(error) => {
            let label = if create_page { "Create a Page" } else { "Pick a Page" };
            let detail = fail_browser_step(app, &root, &mut state, "page", label, &error);
            return Err(detail);
        }
    };
    browser_step(app, &root, &mut state, "page", if create_page { "Create a Page" } else { "Pick a Page" }, "done", &page_detail);
    state.page = page_label;
    let mut pending = PendingBrowserPost {
        session,
        videos: clean_videos,
        index: 0,
        caption: caption_text,
        hashtags: hashtag_text,
        page: state.page.clone(),
        state,
    };
    if let Err(error) = prepare_pending_reel(app, &root, &mut pending) {
        return Err(error);
    }
    let final_state = pending.state.clone();
    let assistant = app.state::<Assistant>();
    let mut guard = assistant.browser.lock().map_err(|_| "The Facebook browser state is unavailable.".to_string())?;
    *guard = Some(pending);
    drop(guard);
    save_browser_state(&root, &final_state);
    Ok(final_state)
}

fn confirm_facebook_blocking(app: &AppHandle) -> Result<AssistantView, String> {
    let controls = admin::controls(app);
    if !controls.assistant_enabled {
        return Err("The assistant is disabled by the admin.".into());
    }
    if !controls.allow_browser_open {
        return Err("Opening browser pages is disabled for the assistant by the admin.".into());
    }
    let root = assistant_root(app)?;
    let assistant = app.state::<Assistant>();
    let mut guard = assistant.browser.lock().map_err(|_| "The Facebook browser state is unavailable.".to_string())?;
    let mut pending = guard.take().ok_or("There is no Facebook post waiting for confirmation.")?;
    pending.state.pending_confirmation = false;
    let reel_number = pending.index + 1;
    let total = pending.videos.len();
    let page_label = pending.page.clone();
    browser_step(app, &root, &mut pending.state, "confirm", "Confirm before publishing", "done", &format!("Confirmed reel {reel_number} of {total} for publishing."));
    pending.state.state = "publishing".into();
    let publishing_detail = format!("Publishing reel {reel_number} of {total} to {page_label}...");
    pending.state.message = publishing_detail.clone();
    pending.state.step("publish", "Publish reel", "running", &publishing_detail);
    save_browser_state(&root, &pending.state);
    if let Err(error) = pending.session.publish() {
        let detail = format!("Facebook did not publish reel {reel_number} of {total}. {error}");
        fail_browser_step(app, &root, &mut pending.state, "publish", "Publish reel", &detail);
        drop(pending);
        drop(guard);
        return build_view(app, &root);
    }
    let published_detail = format!("Published reel {reel_number} of {total} to {page_label}.");
    browser_step(app, &root, &mut pending.state, "publish", "Publish reel", "done", &published_detail);
    pending.index += 1;
    if pending.index < pending.videos.len() {
        if let Err(_error) = prepare_pending_reel(app, &root, &mut pending) {
            drop(pending);
            drop(guard);
            return build_view(app, &root);
        }
        *guard = Some(pending);
        drop(guard);
        return build_view(app, &root);
    }
    let done_detail = format!("Posted {total} reel(s) to {page_label}.");
    browser_step(app, &root, &mut pending.state, "done", "Finished browser post", "done", &done_detail);
    pending.state.pending_confirmation = false;
    pending.state.state = "done".into();
    pending.state.message = done_detail;
    pending.state.current_video.clear();
    save_browser_state(&root, &pending.state);
    drop(pending);
    drop(guard);
    build_view(app, &root)
}

fn cancel_facebook_blocking(app: &AppHandle) -> Result<AssistantView, String> {
    let root = assistant_root(app)?;
    let assistant = app.state::<Assistant>();
    let mut guard = assistant.browser.lock().map_err(|_| "The Facebook browser state is unavailable.".to_string())?;
    let mut pending = guard.take().ok_or("There is no Facebook post waiting for confirmation.")?;
    let detail = if pending.index > 0 {
        "Canceled the remaining reels before publishing. Closed Chromium."
    } else {
        "Canceled before publishing. Closed Chromium."
    };
    pending.state.pending_confirmation = false;
    pending.state.state = "canceled".into();
    pending.state.message = detail.to_string();
    pending.state.current_video.clear();
    browser_step(app, &root, &mut pending.state, "cancel", "Cancel browser post", "done", detail);
    drop(pending);
    drop(guard);
    build_view(app, &root)
}

pub(crate) fn run_publish_facebook(ctx: &RunCtx, page: Option<&str>, create_page: bool, post: Option<&PostDraft>) -> Result<String, String> {
    if !ctx.controls.allow_browser_open {
        return Err("Opening browser pages is disabled for the assistant by the admin.".into());
    }
    let mut videos: Vec<String> = Vec::new();
    for path in ctx.made_reels.iter().chain(ctx.artifacts.iter().filter(|artifact| artifact.kind == "video").map(|artifact| &artifact.path)).chain(ctx.recent_videos.iter()) {
        if valid_video_path(path) && !videos.contains(path) {
            videos.push(path.clone());
        }
        if videos.len() >= 20 {
            break;
        }
    }
    if videos.is_empty() {
        return Err("No reels or videos are ready to post. Make reels or attach a video first.".into());
    }
    let caption = post.map(|draft| draft.caption.trim().to_string()).filter(|value| !value.is_empty()).unwrap_or_else(|| "New reel\n\nWatch the full series. Follow for more.".into());
    let hashtags = post.map(|draft| draft.hashtags.trim().to_string()).filter(|value| !value.is_empty()).unwrap_or_else(|| make_hashtags(&caption, "facebook"));
    let state = start_facebook_post_blocking(&ctx.app, videos.clone(), caption, hashtags, page.map(str::to_string), create_page)?;
    Ok(format!("{} ({} reel(s) ready). Waiting for your confirmation before publishing.", state.message, videos.len()))
}

fn continue_impl(app: &AppHandle) -> Result<AssistantView, String> {
    let root = assistant_root(app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    let controls = admin::controls(app);
    if !controls.assistant_enabled {
        return Err("The assistant is disabled by the admin.".into());
    }
    let pending = load_pending(&root).ok_or("There is no preview waiting. Send your request again.")?;
    clear_pending(&root);
    let mut conversation: Conversation = read_json(&root.join("conversation.json"));
    let actor = format!("assistant ({})", actor_email(app));
    let downloads_display = downloads_root(app)?.join("XEN Assistant").to_string_lossy().into_owned();
    let recent_videos = recent_videos_from(&conversation);
    let mut ctx = RunCtx {
        app: app.clone(),
        actor,
        controls,
        artifacts: Vec::new(),
        last_video: pending.attachments.iter().find(|item| item.kind == "video").map(|item| item.path.clone()),
        made_reels: Vec::new(),
        recent_videos,
        downloads_display,
        connector_tools: Vec::new(),
    };
    let user_message = ChatMessage {
        id: Uuid::new_v4().to_string(),
        role: "user".into(),
        text: pending.prompt.clone(),
        tool_runs: Vec::new(),
        artifacts: Vec::new(),
        post: None,
        attachments: pending.attachments.clone(),
        created_at: pending.created_at,
    };
    conversation.messages.push(user_message);
    let mut jobs = load_jobs(&root);
    let mut runs: Vec<ToolRun> = pending.planning_runs.clone();
    let mut summaries: Vec<String> = Vec::new();
    let multi = pending.actions.len() > 1;
    let mut step_job_ids: Vec<String> = Vec::new();
    let mut failed_multi = false;
    for (index, prepared) in pending.actions.iter().enumerate() {
        let meta = pending.preview.get(index).cloned().unwrap_or_default();
        let step_no = index + 1;
        let total_steps = pending.actions.len();
        let result = execute_prepared(&mut ctx, prepared, pending.post.as_ref());
        match result {
            Ok(outcome) => {
                let undoable = outcome.undoable && (!outcome.outputs.is_empty() || outcome.undo_token.is_some());
                let job = JobEntry {
                    id: Uuid::new_v4().to_string(),
                    at: now_ms(),
                    prompt: pending.prompt.clone(),
                    action: meta.action.clone(),
                    action_title: meta.title.clone(),
                    inputs: meta.inputs.clone(),
                    outputs: outcome.outputs.clone(),
                    output_folder: meta.output_folder.clone(),
                    ok: true,
                    summary: outcome.summary.clone(),
                    undoable,
                    undo_note: outcome.undo_note,
                    undone_at: None,
                    undo_summary: None,
                    undo_token: outcome.undo_token,
                };
                append_job(&mut jobs, job.clone());
                let _ = save_jobs(&root, &jobs);
                step_job_ids.push(job.id.clone());
                if !job.outputs.is_empty() {
                    crate::studio_actions::record_outputs(&ctx.app, &job.action, &job.action_title, &job.outputs);
                }
                ctx.audit(&job.action, &outcome.summary);
                summaries.push(outcome.summary.clone());
                runs.push(ToolRun { tool: job.action.clone(), ok: true, summary: outcome.summary, job_id: Some(job.id.clone()), undoable });
            }
            Err(error) => {
                let base = failure_summary(&meta.action, &error);
                let mut rolled_back = 0usize;
                if multi {
                    for prior_id in step_job_ids.iter().rev() {
                        if let Some(job_index) = jobs.iter().position(|job| &job.id == prior_id) {
                            let mut prior = jobs[job_index].clone();
                            if prior.ok && prior.undone_at.is_none() {
                                let undo_result = if let Some(token) = prior.undo_token.clone() {
                                    crate::studio_actions::undo_action(&ctx.app, &token)
                                } else {
                                    undo_job_files(&mut prior)
                                };
                                if let Ok(done) = undo_result {
                                    prior.undone_at = Some(now_ms());
                                    prior.undo_summary = Some(format!("Rolled back because step {step_no} failed. {done}"));
                                    jobs[job_index] = prior;
                                    rolled_back += 1;
                                }
                            }
                        }
                    }
                    let _ = save_jobs(&root, &jobs);
                }
                let summary = if multi {
                    format!(
                        "Step {step_no} of {total_steps} ({}) failed: {base} Earlier steps in this run were rolled back ({rolled_back} step(s)), so no partial output remains.",
                        meta.title
                    )
                } else {
                    base
                };
                let job = JobEntry {
                    id: Uuid::new_v4().to_string(),
                    at: now_ms(),
                    prompt: pending.prompt.clone(),
                    action: meta.action.clone(),
                    action_title: meta.title.clone(),
                    inputs: meta.inputs.clone(),
                    outputs: Vec::new(),
                    output_folder: String::new(),
                    ok: false,
                    summary: summary.clone(),
                    undoable: false,
                    undo_note: "The job failed and made no changes, so there is nothing to undo.".into(),
                    undone_at: None,
                    undo_summary: None,
                    undo_token: None,
                };
                append_job(&mut jobs, job.clone());
                let _ = save_jobs(&root, &jobs);
                ctx.audit(&job.action, &format!("failed: {summary}"));
                summaries.push(summary.clone());
                runs.push(ToolRun { tool: job.action.clone(), ok: false, summary, job_id: Some(job.id.clone()), undoable: false });
                if multi {
                    failed_multi = true;
                    break;
                }
            }
        }
    }
    if multi && !failed_multi && !step_job_ids.is_empty() {
        let mut saved_runs = load_runs(&root);
        saved_runs.push(JobRun { id: Uuid::new_v4().to_string(), job_ids: step_job_ids, undone_at: None });
        if saved_runs.len() > MAX_JOBS {
            let keep = saved_runs.len() - MAX_JOBS;
            saved_runs.drain(0..keep);
        }
        let _ = save_runs(&root, &saved_runs);
    }
    let mut post = pending.post.clone();
    finish_post(&mut post, &pending.prompt, &ctx);
    let mut reply = pending.say.trim().to_string();
    if reply.is_empty() {
        reply = "Done.".into();
    }
    if !summaries.is_empty() {
        reply.push_str("\n\n");
        reply.push_str(&summaries.join("\n"));
        if let Some(model) = &pending.used_model {
            reply.push_str(&format!("\n\n(Planned with {model}.)"));
        }
    } else if let Some(model) = &pending.used_model {
        reply.push_str(&format!("\n\n(Planned with {model}.)"));
    }
    let assistant_message = ChatMessage {
        id: Uuid::new_v4().to_string(),
        role: "assistant".into(),
        text: reply,
        tool_runs: runs,
        artifacts: ctx.artifacts.clone(),
        post,
        attachments: Vec::new(),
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

fn chat_impl(app: &AppHandle, text: &str, attachment_paths: &[String]) -> Result<AssistantView, String> {
    let root = assistant_root(app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    let controls = admin::controls(app);
    if !controls.assistant_enabled {
        return Err("The assistant is disabled by the admin.".into());
    }
    if attachment_paths.len() > MAX_ATTACHMENTS {
        return Err(format!("Attach up to {MAX_ATTACHMENTS} files at a time."));
    }
    let mut attachments: Vec<Attachment> = Vec::new();
    for path in attachment_paths {
        let inspected = inspect_attachment(path, false)?;
        if !attachments.iter().any(|item| item.path == inspected.path) {
            attachments.push(Attachment { path: inspected.path, name: inspected.name, kind: inspected.kind, size: inspected.size });
        }
    }
    let raw_text = text.trim();
    if raw_text.chars().count() > MAX_TEXT {
        return Err("Keep the request to 8000 characters or fewer.".into());
    }
    if raw_text.is_empty() && attachments.is_empty() {
        return Err("Type a request or attach a file first.".into());
    }
    let text = if raw_text.is_empty() { "Use the attached file." } else { raw_text };
    let config = normalize_config(load_config(&root));
    migrate_legacy_secrets(&root, &config);
    let ollama = if matches!(config.provider.as_str(), "auto" | "ollama" | "builtin") { detect_ollama() } else { OllamaStatus::default() };
    let active = resolve_active_model(&root, &config, &ollama);
    let conversation: Conversation = read_json(&root.join("conversation.json"));
    let recent_videos = recent_videos_from(&conversation);
    let downloads_display = downloads_root(app)?.join("XEN Assistant").to_string_lossy().into_owned();
    let actor = format!("assistant ({})", actor_email(app));
    let mut ctx = RunCtx {
        app: app.clone(),
        actor,
        controls,
        artifacts: Vec::new(),
        last_video: attachments.iter().find(|item| item.kind == "video").map(|item| item.path.clone()),
        made_reels: Vec::new(),
        recent_videos,
        downloads_display,
        connector_tools: Vec::new(),
    };
    let use_model = ctx.controls.allow_remote_ai && active.is_some();
    if ctx.controls.allow_connectors && use_model {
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
    let mut used_model: Option<String> = None;
    let mut planning_runs: Vec<ToolRun> = Vec::new();
    let mut plan = if let Some(registry_plan) = local_registry_plan(app, text) {
        registry_plan
    } else if let Some(asset_plan) = local_asset_plan(app, text) {
        asset_plan
    } else if use_model {
        let model = active.as_ref().expect("active model checked");
        match call_model(&ctx, model, text, &conversation.messages, &attachments) {
            Ok(plan) => {
                used_model = Some(format!("{} · {}", model.provider_name, model.model));
                plan
            }
            Err(error) => {
                planning_runs.push(ToolRun {
                    tool: "model".into(),
                    ok: false,
                    summary: format!("{error} Used the built-in planner instead."),
                    job_id: None,
                    undoable: false,
                });
                local_plan(text, &attachments)
            }
        }
    } else {
        local_plan(text, &attachments)
    };
    if plan.actions.iter().any(|action| matches!(action, PlanAction::PublishFacebook { .. })) {
        let previous = conversation
            .messages
            .iter()
            .rev()
            .filter(|message| message.role == "assistant")
            .find_map(|message| message.post.as_ref().filter(|draft| draft.platform == "facebook" && !draft.caption.trim().is_empty()).cloned());
        match plan.post.as_mut() {
            Some(draft) => {
                draft.platform = "facebook".into();
                if draft.caption.trim().is_empty() {
                    if let Some(previous) = previous {
                        *draft = previous;
                    }
                }
            }
            None => {
                plan.post = previous;
            }
        }
    }
    if plan.actions.len() > MAX_ACTIONS {
        plan.actions.truncate(MAX_ACTIONS);
    }
    finish_post(&mut plan.post, text, &ctx);
    if plan.actions.is_empty() {
        let mut conversation = conversation;
        let user_message = ChatMessage {
            id: Uuid::new_v4().to_string(),
            role: "user".into(),
            text: text.to_string(),
            tool_runs: Vec::new(),
            artifacts: Vec::new(),
            post: None,
            attachments: attachments.clone(),
            created_at: now_ms(),
        };
        conversation.messages.push(user_message);
        let mut reply = plan.say.trim().to_string();
        if reply.is_empty() {
            reply = "Done.".into();
        }
        if let Some(model) = &used_model {
            reply.push_str(&format!("\n\n(Planned with {model}.)"));
        }
        let assistant_message = ChatMessage {
            id: Uuid::new_v4().to_string(),
            role: "assistant".into(),
            text: reply,
            tool_runs: planning_runs,
            artifacts: Vec::new(),
            post: plan.post,
            attachments: Vec::new(),
            created_at: now_ms(),
        };
        conversation.messages.push(assistant_message);
        if conversation.messages.len() > MAX_MESSAGES {
            let keep = conversation.messages.len() - MAX_MESSAGES;
            conversation.messages.drain(0..keep);
        }
        write_json(&root.join("conversation.json"), &conversation)?;
        return build_view(app, &root);
    }
    let env = PreviewEnv {
        downloads_dir: downloads_root(app)?.join("XEN Assistant"),
        last_video: ctx.last_video.clone(),
        recent_videos: ctx.recent_videos.clone(),
        allow_downloads: ctx.controls.allow_downloads,
        allow_exports: ctx.controls.allow_exports,
        allow_browser_open: ctx.controls.allow_browser_open,
        allow_connectors: ctx.controls.allow_connectors,
        smart_reframe: app.state::<crate::AppState>().smart_reframe(),
    };
    let tools = engine::Tools::detect();
    let probe = |path: &Path| -> Result<f64, String> {
        match &tools {
            Ok(tools) => probe_duration(tools, path),
            Err(error) => Err(error.clone()),
        }
    };
    let prepared = build_preview(&plan, &env, &probe, Some(app));
    let pending = PendingFile {
        id: Uuid::new_v4().to_string(),
        created_at: now_ms(),
        prompt: text.to_string(),
        say: plan.say.clone(),
        post: plan.post.clone(),
        attachments,
        used_model,
        planning_runs,
        preview: prepared.preview,
        actions: prepared.actions,
    };
    save_pending(&root, &pending)?;
    build_view(app, &root)
}

#[tauri::command]
pub(crate) async fn assistant_continue(app: AppHandle) -> Result<AssistantView, String> {
    tauri::async_runtime::spawn_blocking(move || continue_impl(&app))
        .await
        .map_err(|_| "The assistant stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub(crate) fn assistant_cancel(app: AppHandle) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    clear_pending(&root);
    build_view(&app, &root)
}

fn undo_one_job(app: &AppHandle, jobs: &mut [JobEntry], index: usize) -> Result<String, String> {
    let mut job = jobs[index].clone();
    if job.undone_at.is_some() {
        return Err("This job was already undone.".into());
    }
    if !job.ok {
        return Err("This job failed, so it made no files to undo.".into());
    }
    let summary = if let Some(token) = job.undo_token.clone() {
        let summary = crate::studio_actions::undo_action(app, &token)?;
        job.undone_at = Some(now_ms());
        job.undo_summary = Some(summary.clone());
        summary
    } else {
        undo_job_files(&mut job)?
    };
    jobs[index] = job;
    Ok(summary)
}

#[tauri::command]
pub(crate) fn assistant_undo_job(app: AppHandle, job_id: String) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    let mut jobs = load_jobs(&root);
    let mut saved_runs = load_runs(&root);
    let actor = format!("assistant ({})", actor_email(&app));
    if let Some(run_index) = saved_runs.iter().position(|run| run.job_ids.iter().any(|id| id == &job_id)) {
        if saved_runs[run_index].undone_at.is_some() {
            return Err("This plan run was already undone.".into());
        }
        let ids = saved_runs[run_index].job_ids.clone();
        let mut parts: Vec<String> = Vec::new();
        for id in ids.iter().rev() {
            if let Some(index) = jobs.iter().position(|job| &job.id == id) {
                if jobs[index].undone_at.is_none() {
                    let summary = undo_one_job(&app, &mut jobs, index)?;
                    parts.push(summary);
                }
            }
        }
        let summary = if parts.is_empty() {
            "Nothing to undo. This plan run made no changes.".to_string()
        } else {
            format!("Undid the whole plan run ({} step(s)). {}", parts.len(), parts.join(" "))
        };
        saved_runs[run_index].undone_at = Some(now_ms());
        save_jobs(&root, &jobs)?;
        save_runs(&root, &saved_runs)?;
        admin::audit(&app, &actor, "assistant undo", &format!("Undid plan run {} ({} job(s)): {summary}", saved_runs[run_index].id, parts.len()));
        return build_view(&app, &root);
    }
    let index = jobs.iter().position(|job| job.id == job_id).ok_or("That job is not in the job log. Refresh the log and try again.")?;
    let action = jobs[index].action.clone();
    let job_ref = jobs[index].id.clone();
    let summary = undo_one_job(&app, &mut jobs, index)?;
    save_jobs(&root, &jobs)?;
    admin::audit(&app, &actor, "assistant undo", &format!("Undid job {} ({action}): {summary}", job_ref));
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_clear_jobs(app: AppHandle) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    save_jobs(&root, &[])?;
    let actor = format!("assistant ({})", actor_email(&app));
    admin::audit(&app, &actor, "assistant clear jobs", "Cleared the assistant job log.");
    build_view(&app, &root)
}

#[tauri::command]
pub(crate) fn assistant_log_ui_action(
    app: AppHandle,
    prompt: String,
    action: String,
    title: String,
    inputs: Option<Vec<String>>,
    outputs: Option<Vec<String>>,
    ok: bool,
    summary: String,
    undoable: bool,
    undo_note: String,
) -> Result<AssistantView, String> {
    let root = assistant_root(&app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    let job = JobEntry {
        id: Uuid::new_v4().to_string(),
        at: now_ms(),
        prompt,
        action: action.clone(),
        action_title: title,
        inputs: inputs.unwrap_or_default(),
        outputs: outputs.unwrap_or_default(),
        output_folder: String::new(),
        ok,
        summary: summary.clone(),
        undoable,
        undo_note,
        undone_at: None,
        undo_summary: None,
        undo_token: None,
    };
    record_job(&root, job)?;
    let actor = format!("assistant ({})", actor_email(&app));
    admin::audit(&app, &actor, "assistant ui action", &format!("{action}: {}", summary.chars().take(300).collect::<String>()));
    build_view(&app, &root)
}

pub(crate) fn log_action_job(
    app: &AppHandle,
    action: &str,
    title: &str,
    inputs: Vec<String>,
    outputs: Vec<String>,
    output_folder: &str,
    summary: &str,
    undoable: bool,
    undo_note: &str,
    undo_token: Option<String>,
) -> Result<String, String> {
    let root = assistant_root(app)?;
    let assistant = app.state::<Assistant>();
    let _guard = assistant.lock.lock().map_err(|_| "The assistant is busy.".to_string())?;
    let job = JobEntry {
        id: Uuid::new_v4().to_string(),
        at: now_ms(),
        prompt: format!("{title}: {summary}"),
        action: action.into(),
        action_title: title.into(),
        inputs,
        outputs,
        output_folder: output_folder.into(),
        ok: true,
        summary: summary.into(),
        undoable,
        undo_note: undo_note.into(),
        undone_at: None,
        undo_summary: None,
        undo_token,
    };
    let id = job.id.clone();
    record_job(&root, job)?;
    let actor = format!("assistant ({})", actor_email(app));
    admin::audit(app, &actor, "assistant action", &format!("{action}: {}", summary.chars().take(300).collect::<String>()));
    Ok(id)
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommandPending {
    preview: PreviewAction,
    prepared: PreparedAction,
}

fn command_pending_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let root = assistant_root(app)?.join("command-pending");
    fs::create_dir_all(&root).map_err(|_| "XEN could not create the command preview folder.".to_string())?;
    Ok(root)
}

fn command_run_ctx(app: &AppHandle) -> Result<RunCtx, String> {
    let controls = admin::controls(app);
    let actor = format!("command bar ({})", actor_email(app));
    let downloads_display = downloads_root(app)?.join("XEN Assistant").to_string_lossy().into_owned();
    Ok(RunCtx {
        app: app.clone(),
        actor,
        controls,
        artifacts: Vec::new(),
        last_video: None,
        made_reels: Vec::new(),
        recent_videos: Vec::new(),
        downloads_display,
        connector_tools: Vec::new(),
    })
}

#[tauri::command]
pub(crate) fn command_inputs(
    app: AppHandle,
    studio: tauri::State<'_, crate::studio::Studio>,
    action_id: String,
) -> Result<Vec<crate::studio_actions::RegistryInput>, String> {
    crate::studio_actions::command_inputs(&app, &studio, &action_id)
}

#[tauri::command]
pub(crate) fn command_preview(
    app: AppHandle,
    studio: tauri::State<'_, crate::studio::Studio>,
    action_id: String,
    inputs: Option<BTreeMap<String, String>>,
) -> Result<crate::studio_actions::ActionPreview, String> {
    let inputs = inputs.unwrap_or_default();
    let _spec = crate::studio_actions::registry_spec(&action_id)?;
    let (preview, prepared) = prepare_registry_call(&app, &action_id, &inputs)?;
    let id = Uuid::new_v4().to_string();
    let pending = CommandPending { preview: preview.clone(), prepared };
    let bytes = serde_json::to_vec_pretty(&pending).map_err(|_| "XEN could not save the command preview.")?;
    fs::write(command_pending_dir(&app)?.join(format!("{id}.json")), bytes).map_err(|_| "XEN could not save the command preview.")?;
    let state = crate::studio_actions::project_state(&app, &studio)?;
    Ok(crate::studio_actions::ActionPreview {
        preview_id: id,
        action: preview.action,
        title: preview.title,
        summary: preview.summary,
        inputs: preview.inputs,
        output_folder: preview.output_folder,
        outputs: preview.outputs,
        output_count: preview.output_count,
        files_note: preview.files_note,
        estimate: preview.estimate,
        undoable: preview.undoable,
        undo_note: preview.undo_note,
        warning: preview.warning,
        preview_url: None,
        project_state: state,
    })
}

fn command_confirm_impl(app: &AppHandle, preview_id: &str) -> Result<crate::studio_actions::ActionConfirmResult, String> {
    if preview_id.is_empty() || !preview_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("The command preview id is invalid.".into());
    }
    let path = command_pending_dir(app)?.join(format!("{preview_id}.json"));
    let bytes = fs::read(&path).map_err(|_| "That command preview has expired. Preview the action again.".to_string())?;
    let _ = fs::remove_file(&path);
    let pending: CommandPending = serde_json::from_slice(&bytes).map_err(|_| "The command preview could not be read.")?;
    let mut ctx = command_run_ctx(app)?;
    match execute_prepared(&mut ctx, &pending.prepared, None) {
        Ok(outcome) => {
            let outputs = outcome.outputs.clone();
            let undoable = outcome.undoable && (!outputs.is_empty() || outcome.undo_token.is_some());
            let undo_note = if outcome.undo_note.trim().is_empty() {
                if undoable { "Undo reverses this action.".to_string() } else { "This action cannot be undone.".to_string() }
            } else { outcome.undo_note.clone() };
            crate::studio_actions::record_outputs(app, &pending.preview.action, &pending.preview.title, &outputs);
            let job_id = log_action_job(
                app,
                &pending.preview.action,
                &pending.preview.title,
                pending.preview.inputs.clone(),
                outputs.clone(),
                &pending.preview.output_folder,
                &outcome.summary,
                undoable,
                &undo_note,
                outcome.undo_token.clone(),
            )?;
            let studio = app.state::<crate::studio::Studio>();
            let state = crate::studio_actions::project_state(app, &studio)?;
            Ok(crate::studio_actions::ActionConfirmResult {
                job_id,
                action: pending.preview.action,
                title: pending.preview.title,
                summary: outcome.summary,
                outputs,
                undoable,
                project_state: state,
            })
        }
        Err(error) => {
            let summary = failure_summary(&pending.preview.action, &error);
            let job = JobEntry {
                id: Uuid::new_v4().to_string(),
                at: now_ms(),
                prompt: format!("{}: {}", pending.preview.title, summary),
                action: pending.preview.action.clone(),
                action_title: pending.preview.title.clone(),
                inputs: pending.preview.inputs.clone(),
                outputs: Vec::new(),
                output_folder: String::new(),
                ok: false,
                summary: summary.clone(),
                undoable: false,
                undo_note: "The action failed and made no changes, so there is nothing to undo.".into(),
                undone_at: None,
                undo_summary: None,
                undo_token: None,
            };
            let _ = record_job(&assistant_root(app)?, job);
            ctx.audit(&pending.preview.action, &format!("failed: {summary}"));
            Err(summary)
        }
    }
}

#[tauri::command]
pub(crate) async fn command_confirm(
    app: AppHandle,
    preview_id: String,
) -> Result<crate::studio_actions::ActionConfirmResult, String> {
    tauri::async_runtime::spawn_blocking(move || command_confirm_impl(&app, &preview_id))
        .await
        .map_err(|_| "The command stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub(crate) async fn assistant_chat(app: AppHandle, text: String, attachments: Option<Vec<String>>) -> Result<AssistantView, String> {
    let paths = attachments.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || chat_impl(&app, &text, &paths))
        .await
        .map_err(|_| "The assistant stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub(crate) async fn assistant_facebook_start(
    app: AppHandle,
    videos: Vec<String>,
    caption: String,
    hashtags: String,
    page: Option<String>,
    create_page: bool,
) -> Result<AssistantView, String> {
    let worker = app.clone();
    let videos_for_log = videos.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let root = assistant_root(&worker)?;
        match start_facebook_post_blocking(&worker, videos, caption, hashtags, page, create_page) {
            Ok(state) => {
                let job = JobEntry {
                    id: Uuid::new_v4().to_string(),
                    at: now_ms(),
                    prompt: "Post reels with Chromium".into(),
                    action: "publish_facebook".into(),
                    action_title: "Prepare Facebook post".into(),
                    inputs: videos_for_log,
                    outputs: Vec::new(),
                    output_folder: String::new(),
                    ok: true,
                    summary: format!("{} Nothing is published until you confirm in the Facebook browser panel.", state.message),
                    undoable: false,
                    undo_note: "A Post send cannot be undone. XEN cannot remove a published post from Facebook.".into(),
                    undone_at: None,
                    undo_summary: None,
                    undo_token: None,
                };
                let _ = record_job(&root, job);
                build_view(&worker, &root)
            }
            Err(error) => {
                let summary = failure_summary("publish_facebook", &error);
                let job = JobEntry {
                    id: Uuid::new_v4().to_string(),
                    at: now_ms(),
                    prompt: "Post reels with Chromium".into(),
                    action: "publish_facebook".into(),
                    action_title: "Prepare Facebook post".into(),
                    inputs: videos_for_log,
                    outputs: Vec::new(),
                    output_folder: String::new(),
                    ok: false,
                    summary: summary.clone(),
                    undoable: false,
                    undo_note: "The job failed, so it made no post to undo.".into(),
                    undone_at: None,
                    undo_summary: None,
                    undo_token: None,
                };
                let _ = record_job(&root, job);
                let actor = format!("assistant ({})", actor_email(&worker));
                admin::audit(&worker, &actor, "assistant tool", &format!("publish_facebook: failed: {summary}"));
                Err(summary)
            }
        }
    })
    .await
    .map_err(|_| "The Facebook browser task stopped.".to_string())?
}

#[tauri::command]
pub(crate) async fn assistant_facebook_confirm(app: AppHandle) -> Result<AssistantView, String> {
    let worker = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let result = confirm_facebook_blocking(&worker);
        if let Ok(root) = assistant_root(&worker) {
            let actor = format!("assistant ({})", actor_email(&worker));
            match &result {
                Ok(view) => {
                    let ok = view.browser.state != "failed";
                    let summary = if view.browser.message.trim().is_empty() {
                        if ok {
                            "Finished the Facebook post.".to_string()
                        } else {
                            "Facebook did not publish the reel. Next step: Check your Facebook sign-in, then try again.".to_string()
                        }
                    } else {
                        view.browser.message.clone()
                    };
                    let job = JobEntry {
                        id: Uuid::new_v4().to_string(),
                        at: now_ms(),
                        prompt: "Publish reel to Facebook".into(),
                        action: "publish_facebook".into(),
                        action_title: "Publish reel to Facebook".into(),
                        inputs: if view.browser.current_video.trim().is_empty() {
                            if view.browser.page.trim().is_empty() { Vec::new() } else { vec![view.browser.page.clone()] }
                        } else {
                            vec![view.browser.current_video.clone()]
                        },
                        outputs: Vec::new(),
                        output_folder: String::new(),
                        ok,
                        summary: summary.clone(),
                        undoable: false,
                        undo_note: "A Post send cannot be undone. XEN cannot remove a published post from Facebook.".into(),
                        undone_at: None,
                        undo_summary: None,
                        undo_token: None,
                    };
                    let _ = record_job(&root, job);
                    admin::audit(&worker, &actor, "assistant tool", &format!("publish_facebook: {summary}"));
                }
                Err(error) => {
                    let summary = failure_summary("publish_facebook", error);
                    let job = JobEntry {
                        id: Uuid::new_v4().to_string(),
                        at: now_ms(),
                        prompt: "Publish reel to Facebook".into(),
                        action: "publish_facebook".into(),
                        action_title: "Publish reel to Facebook".into(),
                        inputs: Vec::new(),
                        outputs: Vec::new(),
                        output_folder: String::new(),
                        ok: false,
                        summary: summary.clone(),
                        undoable: false,
                        undo_note: "The job failed, so it made no post to undo.".into(),
                        undone_at: None,
                        undo_summary: None,
                        undo_token: None,
                    };
                    let _ = record_job(&root, job);
                    admin::audit(&worker, &actor, "assistant tool", &format!("publish_facebook: failed: {summary}"));
                }
            }
        }
        result
    })
    .await
    .map_err(|_| "The Facebook publish task stopped.".to_string())?
}

#[tauri::command]
pub(crate) async fn assistant_facebook_cancel(app: AppHandle) -> Result<AssistantView, String> {
    let worker = app.clone();
    tauri::async_runtime::spawn_blocking(move || cancel_facebook_blocking(&worker))
        .await
        .map_err(|_| "The Facebook cancel task stopped.".to_string())?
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
        let plan = local_plan("Split \"C:\\no-such-file.mp4\" into 5 reels titled \"Zoo Reel\" for Facebook", &[]);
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
        let plan = local_plan("make 30 second episodes from \"C:\\no-such-file.mp4\" season 2 with 4 episodes per season", &[]);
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

    #[test]
    fn ollama_tags_and_model_lists_parse() {
        let tags = parse_ollama_tags(r#"{"models":[{"name":"llama3.2:latest"},{"model":"qwen2.5:7b"},{"name":"llama3.2:latest"}]}"#);
        assert_eq!(tags, vec!["llama3.2:latest".to_string(), "qwen2.5:7b".to_string()]);
        let openai = parse_openai_models(r#"{"data":[{"id":"gpt-4.1"},{"id":"gpt-4o-mini"}]}"#);
        assert_eq!(openai, vec!["gpt-4.1".to_string(), "gpt-4o-mini".to_string()]);
        let anthropic = parse_openai_models(r#"{"data":[{"id":"claude-sonnet-4-5","type":"model"}]}"#);
        assert_eq!(anthropic, vec!["claude-sonnet-4-5".to_string()]);
    }

    #[test]
    fn provider_url_rules_and_presets() {
        assert_eq!(validate_ai_base_url("freebuff", "").unwrap(), FREEBUFF_BASE_URL);
        assert_eq!(validate_ai_base_url("claude", "").unwrap(), CLAUDE_BASE_URL);
        assert_eq!(validate_ai_base_url("chatgpt", "").unwrap(), CHATGPT_BASE_URL);
        assert_alias();
        assert!(validate_ai_base_url("custom", "http://example.com/v1").is_err());
        assert!(validate_ai_base_url("custom", "http://127.0.0.1:8080/v1").is_ok());
        assert!(validate_ai_base_url("ollama", "https://example.com/v1").is_err());
        assert!(validate_ai_base_url("ollama", "http://127.0.0.1:11434/v1").is_ok());
        assert!(validate_ai_base_url("chatgpt", "https://user:pass@api.openai.com/v1").is_err());
        assert!(validate_ai_base_url("builtin", "https://example.com").is_err());
    }

    fn assert_alias() {
        assert_eq!(preset_for("freebuff").unwrap().base_url, FREEBUFF_BASE_URL);
        assert!(preset_for("builtin").is_some());
        assert!(preset_for("missing").is_none());
    }

    #[test]
    fn local_planner_uses_attached_video() {
        let attachments = vec![Attachment {
            path: "C:\\no-such-file.mp4".into(),
            name: "no-such-file.mp4".into(),
            kind: "video".into(),
            size: 10,
        }];
        let plan = local_plan("Split the attached video into 3 reels titled \"Trip\" for Facebook", &attachments);
        assert_eq!(plan.actions.len(), 1);
        match &plan.actions[0] {
            PlanAction::CreateReels { input, count, title, .. } => {
                assert_eq!(input.as_deref(), Some("C:\\no-such-file.mp4"));
                assert_eq!(*count, Some(3));
                assert_eq!(title.as_deref(), Some("Trip"));
            }
            other => panic!("unexpected action {other:?}"),
        }
        assert_eq!(plan.post.unwrap().platform, "facebook");
    }

    #[test]
    fn local_planner_adds_facebook_publish_only_when_asked_to_post() {
        let plan = local_plan("Split the attached video into 2 reels titled \"Trip\" for Facebook and post them to Facebook", &[]);
        assert!(plan.actions.iter().any(|action| matches!(action, PlanAction::PublishFacebook { .. })));
        assert!(plan.say.contains("confirmation before publishing"));
        let draft_plan = local_plan("Split the attached video into 3 reels titled \"Trip\" for Facebook", &[]);
        assert!(!draft_plan.actions.iter().any(|action| matches!(action, PlanAction::PublishFacebook { .. })));
        let open_plan = local_plan("Open the Facebook upload page", &[]);
        assert!(!open_plan.actions.iter().any(|action| matches!(action, PlanAction::PublishFacebook { .. })));
        let page_plan = local_plan("Post the reels to Facebook Page: https://www.facebook.com/ZooPage", &[]);
        match page_plan.actions.iter().find(|action| matches!(action, PlanAction::PublishFacebook { .. })) {
            Some(PlanAction::PublishFacebook { page, create_page }) => {
                assert_eq!(page.as_deref(), Some("https://www.facebook.com/ZooPage"));
                assert_ne!(*create_page, Some(true));
            }
            other => panic!("unexpected action {other:?}"),
        }
        let create_plan = local_plan("Create a new page named \"Zoo Reels\" and post the reels to Facebook Page: Zoo Reels", &[]);
        match create_plan.actions.iter().find(|action| matches!(action, PlanAction::PublishFacebook { .. })) {
            Some(PlanAction::PublishFacebook { page, create_page }) => {
                assert_eq!(page.as_deref(), Some("Zoo Reels"));
                assert_eq!(*create_page, Some(true));
            }
            other => panic!("unexpected action {other:?}"),
        }
    }

    #[test]
    fn connector_sse_and_oauth_helpers_parse() {
        let sse = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\"}\n\ndata: {\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"tools\":[]}}\n\n";
        let picked = parse_sse_json(sse, Some(2)).unwrap();
        assert!(picked.pointer("/result/tools").is_some());
        let header = "Bearer resource_metadata=\"https://mcp.example/.well-known/oauth-protected-resource/mcp\", error=\"invalid_token\"";
        assert_eq!(parse_resource_metadata(header).unwrap(), "https://mcp.example/.well-known/oauth-protected-resource/mcp");
        assert_eq!(protected_resource_candidates("https://mcp.example/mcp"), vec![
            "https://mcp.example/.well-known/oauth-protected-resource/mcp".to_string(),
            "https://mcp.example/.well-known/oauth-protected-resource".to_string(),
        ]);
        assert_eq!(authorization_server_candidates("https://auth.example").first().unwrap(), "https://auth.example/.well-known/oauth-authorization-server");
        assert!(public_endpoint("https://auth.example/token", "test").is_ok());
        assert!(public_endpoint("http://127.0.0.1:8080/token", "test").is_ok());
        assert!(public_endpoint("http://auth.example/token", "test").is_err());
        assert_eq!(html_escape("<a&b>"), "&lt;a&amp;b&gt;");
        let result = json!({ "content": [{ "type": "text", "text": "hello" }, { "type": "text", "text": "world" }] });
        assert_eq!(compact_mcp_content(&result), "hello\nworld");
        assert_eq!(compact_mcp_content(&result["content"]), "hello\nworld");
    }

    #[test]
    fn provider_replies_parse() {
        assert_eq!(parse_openai_reply(r#"{"choices":[{"message":{"content":"ok"}}]}"#).unwrap(), "ok");
        assert_eq!(parse_anthropic_reply(r#"{"content":[{"type":"text","text":"ok"}]}"#).unwrap(), "ok");
        assert_eq!(parse_ollama_reply(r#"{"message":{"content":"ok"}}"#).unwrap(), "ok");
        assert!(parse_openai_reply(r#"{"error":{"message":"bad key"}}"#).unwrap_err().contains("bad key"));
        assert!(parse_anthropic_reply(r#"{"content":[]}"#).is_err());
        assert!(parse_ollama_reply(r#"{"error":"model missing"}"#).unwrap_err().contains("model missing"));
    }

    #[test]
    fn preview_builder_lists_inputs_outputs_and_undo_rules() {
        let dir = std::env::temp_dir().join(format!("xen-assistant-preview-{}", Uuid::new_v4().simple()));
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("sample.mp4");
        fs::write(&input, b"not a real video").unwrap();
        let downloads = dir.join("Downloads");
        let env = PreviewEnv {
            downloads_dir: downloads.clone(),
            last_video: Some(input.to_string_lossy().into_owned()),
            recent_videos: Vec::new(),
            allow_downloads: true,
            allow_exports: true,
            allow_browser_open: true,
            allow_connectors: true,
            smart_reframe: false,
        };
        let plan = Plan {
            say: "I will split it.".into(),
            actions: vec![PlanAction::CreateReels {
                input: Some(input.to_string_lossy().into_owned()),
                title: Some("Zoo".into()),
                count: Some(3),
                part_seconds: None,
                style: Some("reel".into()),
                start_number: None,
                start_season: None,
                episodes_per_season: None,
                formats: Some(vec!["vertical".into()]),
                output_folder: None,
                captions: None,
            }],
            post: None,
        };
        let prepared = build_preview(&plan, &env, &|_| Ok(12.0), None);
        assert_eq!(prepared.actions.len(), 1);
        assert_eq!(prepared.preview.len(), 1);
        let p = &prepared.preview[0];
        assert_eq!(p.action, "create_reels");
        assert_eq!(p.output_count, 3);
        assert_eq!(p.outputs.len(), 3);
        assert!(p.outputs.iter().all(|path| path.ends_with("-vertical.mp4") && path.contains("Zoo")));
        assert!(p.output_folder.contains("Downloads"));
        assert!(p.files_note.contains("3 file(s)"));
        assert!(p.estimate.contains("0:12.0"));
        assert!(p.undoable);
        assert!(p.warning.is_empty());
        assert!(!downloads.exists(), "a preview must not create folders before Continue");
        match &prepared.actions[0] {
            PreparedAction::CreateReels { folder, outputs, dynamic, fail_reason, .. } => {
                assert_eq!(outputs.len(), 3);
                assert_eq!(folder, &p.output_folder);
                assert!(!dynamic);
                assert!(fail_reason.is_none());
            }
            other => panic!("unexpected prepared action {other:?}"),
        }

        let download_plan = Plan {
            say: String::new(),
            actions: vec![PlanAction::Download { url: "https://example.com/v.mp4".into(), mode: Some("best".into()), folder: None }],
            post: None,
        };
        let download_preview = build_preview(&download_plan, &env, &|_| Err("no probe".into()), None);
        assert_eq!(download_preview.preview[0].action, "download");
        assert!(!download_preview.preview[0].undoable);
        assert!(download_preview.preview[0].undo_note.contains("cannot be undone"));
        assert!(download_preview.preview[0].files_note.contains("cannot show it"));
        assert!(download_preview.preview[0].warning.is_empty());

        let publish_plan = Plan {
            say: String::new(),
            actions: vec![PlanAction::PublishFacebook { page: None, create_page: None }],
            post: None,
        };
        let publish_preview = build_preview(&publish_plan, &env, &|_| Err("no probe".into()), None);
        assert_eq!(publish_preview.preview[0].action, "publish_facebook");
        assert!(!publish_preview.preview[0].undoable);
        assert!(publish_preview.preview[0].undo_note.contains("cannot be undone"));
        assert!(publish_preview.preview[0].warning.contains("No reels or videos"));

        let missing_plan = Plan {
            say: String::new(),
            actions: vec![PlanAction::CreateReels {
                input: Some(dir.join("missing.mp4").to_string_lossy().into_owned()),
                title: Some("Missing".into()),
                count: Some(2),
                part_seconds: None,
                style: Some("reel".into()),
                start_number: None,
                start_season: None,
                episodes_per_season: None,
                formats: Some(vec!["vertical".into()]),
                output_folder: None,
                captions: None,
            }],
            post: None,
        };
        let missing_preview = build_preview(&missing_plan, &env, &|_| Ok(5.0), None);
        assert!(missing_preview.preview[0].warning.starts_with("This will fail:"));
        assert!(!missing_preview.preview[0].undoable);
        assert!(missing_preview.preview[0].outputs.is_empty());
        match &missing_preview.actions[0] {
            PreparedAction::CreateReels { fail_reason, .. } => assert!(fail_reason.as_deref().unwrap_or("").contains("not found")),
            other => panic!("unexpected prepared action {other:?}"),
        }
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn undo_removes_only_files_the_job_created() {
        let dir = std::env::temp_dir().join(format!("xen-assistant-undo-{}", Uuid::new_v4().simple()));
        let folder = dir.join("out");
        fs::create_dir_all(&folder).unwrap();
        let first = folder.join("clip-1.mp4");
        let second = folder.join("clip-2.mp4");
        let sibling = folder.join("keep-me.mp4");
        fs::write(&first, b"one").unwrap();
        fs::write(&second, b"two").unwrap();
        fs::write(&sibling, b"keep").unwrap();
        let mut job = JobEntry {
            id: "job-undo-1".into(),
            at: 1,
            prompt: "Split it".into(),
            action: "create_reels".into(),
            action_title: "Split into clips".into(),
            inputs: vec!["input.mp4".into()],
            outputs: vec![first.to_string_lossy().into_owned(), second.to_string_lossy().into_owned(), folder.join("already-gone.mp4").to_string_lossy().into_owned()],
            output_folder: folder.to_string_lossy().into_owned(),
            ok: true,
            summary: "Created 2 clips".into(),
            undoable: true,
            undo_note: "Undo removes only the clip files this job creates.".into(),
            undone_at: None,
            undo_summary: None,
            undo_token: None,
        };
        let targets = job_undo_targets(&job).unwrap();
        assert_eq!(targets.len(), 2);
        let summary = undo_job_files(&mut job).unwrap();
        assert!(summary.contains("Removed 2 file(s)"));
        assert!(summary.contains("1 file(s) were already gone."));
        assert!(!first.exists() && !second.exists());
        assert!(sibling.exists(), "a file the job did not create must stay");
        assert!(folder.exists(), "a folder that still holds other files must stay");
        assert!(job.undone_at.is_some());
        assert!(undo_job_files(&mut job).unwrap_err().contains("already undone"));

        let mut download = JobEntry {
            id: "job-undo-2".into(),
            outputs: vec![sibling.to_string_lossy().into_owned()],
            output_folder: folder.to_string_lossy().into_owned(),
            ok: true,
            undoable: false,
            undo_note: "A download cannot be undone.".into(),
            ..Default::default()
        };
        let error = job_undo_targets(&download).unwrap_err();
        assert!(error.contains("cannot be undone"));
        assert!(download_undo_keeps_file(&mut download, &sibling));

        let own_folder = dir.join("own");
        fs::create_dir_all(&own_folder).unwrap();
        let only = own_folder.join("clip-3.mp4");
        fs::write(&only, b"three").unwrap();
        let mut own_job = JobEntry {
            outputs: vec![only.to_string_lossy().into_owned()],
            output_folder: own_folder.to_string_lossy().into_owned(),
            ok: true,
            undoable: true,
            ..Default::default()
        };
        let own_summary = undo_job_files(&mut own_job).unwrap();
        assert!(own_summary.contains("Removed the empty output folder."));
        assert!(!only.exists() && !own_folder.exists());
        assert!(sibling.exists());
        fs::remove_dir_all(&dir).ok();
    }

    fn download_undo_keeps_file(job: &mut JobEntry, path: &Path) -> bool {
        let removed = undo_job_files(job);
        removed.is_err() && path.exists()
    }

    #[test]
    fn job_log_caps_keeps_newest_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("xen-assistant-jobs-{}", Uuid::new_v4().simple()));
        let root = dir.join("assistant");
        let mut jobs: Vec<JobEntry> = Vec::new();
        for index in 0..(MAX_JOBS as u64 + 5) {
            append_job(&mut jobs, JobEntry {
                id: format!("job-{index}"),
                at: index,
                prompt: format!("prompt {index}"),
                action: "download".into(),
                action_title: "Download media".into(),
                inputs: vec!["https://example.com/v.mp4".into()],
                ok: true,
                summary: "Downloaded.".into(),
                undo_note: "A download cannot be undone.".into(),
                ..Default::default()
            });
        }
        assert_eq!(jobs.len(), MAX_JOBS);
        assert_eq!(jobs[0].id, format!("job-{}", MAX_JOBS as u64 + 4));
        assert_eq!(jobs.last().unwrap().id, "job-5");
        save_jobs(&root, &jobs).unwrap();
        let loaded = load_jobs(&root);
        assert_eq!(loaded.len(), MAX_JOBS);
        assert_eq!(loaded[0].id, jobs[0].id);
        assert_eq!(loaded[0].prompt, jobs[0].prompt);
        save_jobs(&root, &[]).unwrap();
        assert!(load_jobs(&root).is_empty());
        let failed = JobEntry {
            ok: false,
            summary: failure_summary("create_reels", "The input video was not found."),
            undoable: false,
            undo_note: "The job failed and made no files, so there is nothing to undo.".into(),
            ..Default::default()
        };
        assert!(failed.summary.starts_with("The input video was not found."));
        assert!(failed.summary.contains("Next step: Check that the input video exists"));
        assert!(failure_summary("download", "The link is not valid.").contains("Check the link"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn preview_names_shared_smart_reframe_setting_and_sample_count() {
        assert_eq!(reframe_preview_note(false, &["vertical".into()], &[]), "Smart reframe: off.");
        assert_eq!(reframe_preview_note(true, &["widescreen".into()], &[]), "Smart reframe: on (wide stays unchanged).");
        let dir = std::env::temp_dir().join(format!("xen-assistant-reframe-{}", Uuid::new_v4().simple()));
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("moving.mp4");
        fs::write(&input, b"not a real video").unwrap();
        let env = PreviewEnv {
            downloads_dir: dir.join("Downloads"),
            last_video: Some(input.to_string_lossy().into_owned()),
            recent_videos: Vec::new(),
            allow_downloads: true,
            allow_exports: true,
            allow_browser_open: true,
            allow_connectors: true,
            smart_reframe: true,
        };
        let plan = Plan {
            say: "I will split it.".into(),
            actions: vec![PlanAction::CreateReels {
                input: Some(input.to_string_lossy().into_owned()),
                title: Some("Moving".into()),
                count: Some(1),
                part_seconds: None,
                style: Some("reel".into()),
                start_number: None,
                start_season: None,
                episodes_per_season: None,
                formats: Some(vec!["vertical".into()]),
                output_folder: None,
                captions: None,
            }],
            post: None,
        };
        let prepared = build_preview(&plan, &env, &|_| Ok(6.0), None);
        assert!(prepared.preview[0].summary.contains("Smart reframe: on (subject follows, 12 samples at 2 per second)."), "{}", prepared.preview[0].summary);
        match &prepared.actions[0] {
            PreparedAction::CreateReels { smart_reframe, .. } => assert!(*smart_reframe),
            other => panic!("unexpected prepared action {other:?}"),
        }
    }
}
