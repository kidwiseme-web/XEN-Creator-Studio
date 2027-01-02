use crate::asset_library::{self, Asset};
use crate::assistant::{self, ActionOutcome, PostDraft, PreparedAction, RunCtx};
use crate::studio::{audio, logo, OverlayRole, Studio};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

pub(crate) const ASSET_PREVIEW: &str = "asset_preview";
pub(crate) const ASSET_ADD_TO_PROJECT: &str = "asset_add_to_project";
pub(crate) const ASSET_SEND_MUSIC: &str = "asset_send_music";
pub(crate) const ASSET_SEND_SFX: &str = "asset_send_sfx";
pub(crate) const ASSET_SEND_LOGO: &str = "asset_send_logo";
pub(crate) const ASSET_SEND_OVERLAY: &str = "asset_send_overlay";
pub(crate) const ASSET_SEND_TITLE_BACKGROUND: &str = "asset_send_title_background";
pub(crate) const ASSET_SEND_BACKGROUND: &str = "asset_send_background";
pub(crate) const ASSET_SEND_CLIP: &str = "asset_send_clip";
pub(crate) const ASSET_SAVE_COPY: &str = "asset_save_copy";
pub(crate) const ASSET_SHOW_IN_FOLDER: &str = "asset_show_in_folder";
pub(crate) const POST_PUBLISH: &str = "post_publish";
pub(crate) const EXTERNAL_IMPORT: &str = "external_import";
pub(crate) const TOOL_CHECK: &str = "tool_check";
pub(crate) const TRANSLATE_DUB: &str = "translate_dub";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActionInput {
    pub name: String,
    pub kind: String,
    pub required: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActionSpec {
    pub id: String,
    pub title: String,
    pub description: String,
    pub group: String,
    pub inputs: Vec<ActionInput>,
    pub outputs: Vec<String>,
    pub tags: Vec<String>,
    pub can_preview: bool,
    pub can_undo: bool,
}

fn input(name: &str, kind: &str) -> ActionInput {
    ActionInput { name: name.into(), kind: kind.into(), required: true }
}

fn optional_input(name: &str, kind: &str) -> ActionInput {
    ActionInput { name: name.into(), kind: kind.into(), required: false }
}

fn asset_spec(id: &str, title: &str, description: &str, can_preview: bool, can_undo: bool) -> ActionSpec {
    let mut tags: Vec<String> = vec!["asset".into(), "library".into()];
    for word in id.split('_').chain(title.split_whitespace()) {
        let clean = word.trim_matches(|c: char| !c.is_ascii_alphanumeric()).to_lowercase();
        if !clean.is_empty() && clean != "asset" && !tags.contains(&clean) {
            tags.push(clean);
        }
    }
    ActionSpec {
        id: id.into(),
        title: title.into(),
        description: description.into(),
        group: "Assets".into(),
        inputs: vec![input("assetId", "asset-id")],
        outputs: vec!["Studio project or saved file".into()],
        tags,
        can_preview,
        can_undo,
    }
}

pub(crate) fn action_catalog() -> Vec<ActionSpec> {
    vec![
        asset_spec(ASSET_PREVIEW, "Preview asset", "Play or show an asset from the library.", false, false),
        asset_spec(ASSET_ADD_TO_PROJECT, "Add asset to project", "Add an audio, image or video asset to the shared Studio project using the default role for its kind.", true, true),
        asset_spec(ASSET_SEND_MUSIC, "Use asset as music", "Add an audio asset to the Studio project on the Music track.", true, true),
        asset_spec(ASSET_SEND_SFX, "Use asset as SFX", "Add an audio asset to the Studio project on the Effects track.", true, true),
        asset_spec(ASSET_SEND_LOGO, "Use asset as logo", "Set an image asset as the Studio watermark/logo overlay.", true, true),
        asset_spec(ASSET_SEND_OVERLAY, "Use asset as overlay image", "Add an image asset as a full-frame overlay over the Studio video.", true, true),
        asset_spec(ASSET_SEND_TITLE_BACKGROUND, "Use asset as title background", "Add an image asset as a Studio title background image.", true, true),
        asset_spec(ASSET_SEND_BACKGROUND, "Use asset as background clip", "Insert a video asset as the first Studio clip.", true, true),
        asset_spec(ASSET_SEND_CLIP, "Add asset as clip", "Append a video asset as a Studio clip.", true, true),
        asset_spec(ASSET_SAVE_COPY, "Save a copy of asset", "Copy an asset or Media Library item to Downloads/XEN Assets and verify its SHA-256.", true, true),
        asset_spec(ASSET_SHOW_IN_FOLDER, "Show in folder", "Reveal a Media Library file in File Explorer.", true, false),
        ActionSpec {
            id: EXTERNAL_IMPORT.into(),
            title: "Bring in outside media".into(),
            description: "Search Pixabay, Pexels, Giphy, Freesound, Openverse or Wikimedia Commons and download one result into the Asset Library with its author and licence, then optionally use it in Studio.".into(),
            group: "Assets".into(),
            inputs: vec![input("provider", "provider"), input("query", "search"), optional_input("kind", "kind"), optional_input("role", "role"), optional_input("page", "page"), optional_input("resultIndex", "number")],
            outputs: vec!["Asset Library item".into()],
            tags: vec!["outside".into(), "external".into(), "stock".into(), "media".into(), "search".into(), "download".into(), "pixabay".into(), "pexels".into(), "giphy".into(), "freesound".into(), "openverse".into(), "wikimedia".into(), "commons".into(), "rain".into(), "sunrise".into()],
            can_preview: true,
            can_undo: true,
        },
        ActionSpec {
            id: POST_PUBLISH.into(),
            title: "Publish post".into(),
            description: "Publish a Post draft through a platform connector. If the connector is not built, the action says so and sends nothing.".into(),
            group: "Post".into(),
            inputs: vec![input("platform", "platform"), input("title", "title"), input("description", "description"), input("tags", "tags")],
            outputs: vec!["publish job".into()],
            tags: vec!["post".to_string(), "publish".to_string(), "social".to_string(), "youtube".to_string(), "tiktok".to_string(), "instagram".to_string(), "facebook".to_string()],
            can_preview: true,
            can_undo: true,
        },
        ActionSpec {
            id: "download".into(),
            title: "Download a link".into(),
            description: "Download a video or audio link into the Downloads folder.".into(),
            group: "Assistant".into(),
            inputs: vec![input("url", "url")],
            outputs: vec!["media file".into()],
            tags: vec!["download".to_string(), "url".to_string(), "save".to_string(), "video".to_string(), "audio".to_string()],
            can_preview: true,
            can_undo: true,
        },
        ActionSpec {
            id: "create_reels".into(),
            title: "Split into clips".into(),
            description: "Split a local video into vertical, square or widescreen clips.".into(),
            group: "Assistant".into(),
            inputs: vec![input("input", "video-path"), optional_input("title", "text"), optional_input("formats", "formats"), optional_input("captions", "yes-or-no"), optional_input("output_folder", "folder-path")],
            outputs: vec!["clip files".into()],
            tags: vec!["split".to_string(), "reels".to_string(), "shorts".to_string(), "vertical".to_string(), "export".to_string(), "captions".to_string()],
            can_preview: true,
            can_undo: true,
        },
        ActionSpec {
            id: "open_browser".into(),
            title: "Open upload page".into(),
            description: "Open a platform upload page in the default browser.".into(),
            group: "Assistant".into(),
            inputs: vec![input("platform", "platform")],
            outputs: vec!["browser page opened".into()],
            tags: vec!["browser".to_string(), "upload".to_string(), "platform".to_string(), "open".to_string()],
            can_preview: true,
            can_undo: false,
        },
        ActionSpec {
            id: "open_folder".into(),
            title: "Open folder".into(),
            description: "Open a local folder in File Explorer.".into(),
            group: "Assistant".into(),
            inputs: vec![input("path", "folder-path")],
            outputs: vec!["folder opened".into()],
            tags: vec!["folder".to_string(), "explorer".to_string(), "open".to_string()],
            can_preview: true,
            can_undo: false,
        },
        ActionSpec {
            id: "mcp_call".into(),
            title: "Call connector tool".into(),
            description: "Call a tool on an enabled MCP connector.".into(),
            group: "Assistant".into(),
            inputs: vec![input("connector", "connector"), input("tool", "tool")],
            outputs: vec!["connector result".into()],
            tags: vec!["connector".to_string(), "tool".to_string(), "mcp".to_string(), "call".to_string()],
            can_preview: true,
            can_undo: false,
        },
        ActionSpec {
            id: TOOL_CHECK.into(),
            title: "Check local tools".into(),
            description: "Report which local tools (Ollama, Piper, FFmpeg, FFprobe, Whisper, yt-dlp) are on this PC, with version, path and how each was found. Reads tool output only and changes nothing.".into(),
            group: "System".into(),
            inputs: vec![optional_input("tool", "tool-name")],
            outputs: vec!["Tool snapshot".into()],
            tags: vec!["tools".to_string(), "check".to_string(), "ffmpeg".to_string(), "ffprobe".to_string(), "ollama".to_string(), "whisper".to_string(), "piper".to_string(), "yt-dlp".to_string(), "diagnostics".to_string()],
            can_preview: true,
            can_undo: false,
        },
        ActionSpec {
            id: TRANSLATE_DUB.into(),
            title: "Translate and dub".into(),
            description: "Turn the current Studio transcript into a translated dub and translated SRT/VTT captions. Keeps the original audio, transcript and captions, uses pause plus voice-change speaker turns, measured pitch and brightness Piper voices and a cached per-turn translation the user can edit.".into(),
            group: "Studio".into(),
            inputs: vec![input("language", "language"), optional_input("mode", "mode")],
            outputs: vec!["Dubbed WAV audio track".into(), "Translated SRT captions".into(), "Translated VTT captions".into(), "Studio project change".into()],
            tags: vec!["translate".into(), "translation".into(), "dub".into(), "dubbing".into(), "voice".into(), "captions".into(), "subtitles".into(), "srt".into(), "vtt".into(), "speaker".into(), "spanish".into(), "piper".into(), "ollama".into()],
            can_preview: true,
            can_undo: true,
        },
        ActionSpec {
            id: "publish_facebook".into(),
            title: "Prepare Facebook post".into(),
            description: "Open Chromium with the Facebook session and prepare a post for confirmation.".into(),
            group: "Assistant".into(),
            inputs: vec![input("page", "facebook-page")],
            outputs: vec!["Facebook post prepared".into()],
            tags: vec!["facebook".to_string(), "post".to_string(), "publish".to_string(), "chromium".to_string(), "browser".to_string()],
            can_preview: true,
            can_undo: false,
        },
    ]
}

#[tauri::command]
pub(crate) fn action_registry() -> Vec<ActionSpec> {
    action_catalog()
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProjectClip {
    pub id: String,
    pub name: String,
    pub duration_us: i64,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProjectAudio {
    pub id: String,
    pub name: String,
    pub track: String,
    pub at: u64,
    pub end: u64,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProjectRef {
    pub id: String,
    pub name: String,
    pub role: String,
    pub kind: Option<String>,
    pub text: Option<String>,
    pub asset: Option<String>,
    pub start_ms: Option<u32>,
    pub end_ms: Option<u32>,
    pub position: Option<String>,
    pub ordering: Option<usize>,
    pub enabled: Option<bool>,
    pub opacity: Option<u8>,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProjectPostDraft {
    pub platform: String,
    pub title: String,
    pub description: String,
    pub tags: String,
    pub updated_at: u64,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProjectCaptions {
    pub count: usize,
    pub title: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProjectTranscript {
    pub segments: usize,
    pub text: String,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProjectOutput {
    pub action: String,
    pub title: String,
    pub path: String,
    pub at: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ProjectState {
    pub schema_version: u32,
    pub name: String,
    pub clips: Vec<ProjectClip>,
    pub music: Vec<ProjectAudio>,
    pub logo: Option<ProjectRef>,
    pub overlays: Vec<ProjectRef>,
    pub captions: ProjectCaptions,
    pub transcript: ProjectTranscript,
    pub outputs: Vec<ProjectOutput>,
    pub post_drafts: Vec<ProjectPostDraft>,
    pub updated_at: u64,
}

impl Default for ProjectState {
    fn default() -> Self {
        Self {
            schema_version: 2,
            name: String::new(),
            clips: Vec::new(),
            music: Vec::new(),
            logo: None,
            overlays: Vec::new(),
            captions: ProjectCaptions::default(),
            transcript: ProjectTranscript::default(),
            outputs: Vec::new(),
            post_drafts: Vec::new(),
            updated_at: 0,
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|value| value.as_millis() as u64).unwrap_or(0)
}

fn project_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app.path().app_local_data_dir().map_err(|_| "XEN could not find its local app data folder.")?.join("project-v1");
    fs::create_dir_all(&root).map_err(|_| "XEN could not create its shared project folder.")?;
    Ok(root)
}

fn state_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(project_root(app)?.join("current.json"))
}

fn load_stored(app: &AppHandle) -> ProjectState {
    state_path(app).ok().and_then(|path| fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<ProjectState>(&bytes).ok())
        .unwrap_or_default()
}

fn save_stored(app: &AppHandle, state: &ProjectState) -> Result<(), String> {
    let path = state_path(app)?;
    let bytes = serde_json::to_vec_pretty(state).map_err(|_| "XEN could not save the shared project.")?;
    fs::write(path, bytes).map_err(|_| "XEN could not save the shared project.")?;
    let _ = app.emit("project-state-changed", ());
    Ok(())
}

fn track_name(track: audio::Track) -> &'static str {
    match track {
        audio::Track::Music => "music",
        audio::Track::Effects => "sfx",
        audio::Track::Narration => "narration",
    }
}

pub(crate) fn project_state(app: &AppHandle, studio: &Studio) -> Result<ProjectState, String> {
    let snapshot = studio.action_snapshot()?;
    let stored = load_stored(app);
    let name = if stored.name.trim().is_empty() { snapshot.project_name.clone() } else { stored.name.clone() };
    let state = ProjectState {
        schema_version: 2,
        name,
        clips: snapshot.clips.iter().map(|clip| ProjectClip {
            id: clip.id.to_string(), name: clip.name.clone(), duration_us: clip.duration_us,
        }).collect(),
        music: snapshot.music.iter().map(|audio| ProjectAudio {
            id: audio.id.to_string(), name: audio.name.clone(), track: track_name(audio.track).into(),
            at: audio.at, end: audio.end,
        }).collect(),
        logo: snapshot.logo.as_ref().map(|name| ProjectRef {
            id: "studio-logo".into(), name: name.clone(), role: "logo".into(),
            kind: Some("logo".into()), text: None, asset: Some(name.clone()),
            start_ms: None, end_ms: None, position: None, ordering: None, enabled: Some(true), opacity: None,
        }),
        overlays: snapshot.overlays.iter().map(|overlay| ProjectRef {
            id: overlay.id.to_string(), name: overlay.name.clone(),
            role: match overlay.role { OverlayRole::TitleBackground => "titleBackground".into(), OverlayRole::Overlay => "overlay".into() },
            kind: Some(overlay.kind.clone()),
            text: overlay.text.clone(),
            asset: overlay.asset.clone(),
            start_ms: overlay.start_ms,
            end_ms: overlay.end_ms,
            position: Some(match overlay.position {
                crate::studio::OverlayPosition::Full => "full",
                crate::studio::OverlayPosition::Center => "center",
                crate::studio::OverlayPosition::TopLeft => "topLeft",
                crate::studio::OverlayPosition::Top => "top",
                crate::studio::OverlayPosition::TopRight => "topRight",
                crate::studio::OverlayPosition::BottomLeft => "bottomLeft",
                crate::studio::OverlayPosition::Bottom => "bottom",
                crate::studio::OverlayPosition::BottomRight => "bottomRight",
            }.into()),
            ordering: Some(overlay.ordering),
            enabled: Some(overlay.enabled),
            opacity: Some(overlay.opacity),
        }).collect(),
        captions: ProjectCaptions { count: snapshot.captions, title: snapshot.title.clone() },
        transcript: stored.transcript,
        outputs: stored.outputs,
        post_drafts: stored.post_drafts,
        updated_at: now_ms(),
    };
    if let Ok(path) = state_path(app) {
        if let Ok(bytes) = serde_json::to_vec_pretty(&state) {
            let _ = fs::write(path, bytes);
        }
    }
    Ok(state)
}

#[tauri::command]
pub(crate) fn project_state_get(app: AppHandle, studio: State<'_, Studio>) -> Result<ProjectState, String> {
    project_state(&app, &studio)
}

pub(crate) const POST_PLATFORMS: [&str; 8] = ["youtube", "tiktok", "instagram", "facebook", "threads", "x", "snapchat", "linkedin"];

fn platform_name(platform: &str) -> Option<&'static str> {
    match platform {
        "youtube" => Some("YouTube"),
        "tiktok" => Some("TikTok"),
        "instagram" => Some("Instagram"),
        "facebook" => Some("Facebook"),
        "threads" => Some("Threads"),
        "x" => Some("X"),
        "snapchat" => Some("Snapchat"),
        "linkedin" => Some("LinkedIn"),
        _ => None,
    }
}

#[tauri::command]
pub(crate) fn post_drafts_get(app: AppHandle, studio: State<'_, Studio>) -> Result<ProjectState, String> {
    project_state(&app, &studio)
}

#[tauri::command]
pub(crate) fn post_draft_save(
    platform: String,
    title: String,
    description: String,
    tags: String,
    app: AppHandle,
    studio: State<'_, Studio>,
) -> Result<ProjectState, String> {
    let Some(name) = platform_name(&platform) else {
        return Err("Post drafts support YouTube, TikTok, Instagram and Facebook.".into());
    };
    let _ = name;
    let title: String = title.trim().chars().take(100).collect();
    let description: String = description.chars().take(63206).collect();
    let tags: String = tags.chars().take(2000).collect();
    let mut stored = load_stored(&app);
    if let Some(draft) = stored.post_drafts.iter_mut().find(|draft| draft.platform == platform) {
        draft.title = title;
        draft.description = description;
        draft.tags = tags;
        draft.updated_at = now_ms();
    } else {
        stored.post_drafts.push(ProjectPostDraft {
            platform,
            title,
            description,
            tags,
            updated_at: now_ms(),
        });
    }
    stored.updated_at = now_ms();
    save_stored(&app, &stored)?;
    project_state(&app, &studio)
}

#[tauri::command]
pub(crate) fn project_state_rename(name: String, app: AppHandle, studio: State<'_, Studio>) -> Result<ProjectState, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 120 {
        return Err("Type a project name from 1 to 120 characters.".into());
    }
    let mut stored = load_stored(&app);
    stored.name = trimmed.to_string();
    save_stored(&app, &stored)?;
    project_state(&app, &studio)
}

pub(crate) fn record_transcript(app: &AppHandle, segments: &[crate::studio::transcription::Segment]) {
    let mut stored = load_stored(app);
    stored.transcript = ProjectTranscript {
        segments: segments.len(),
        text: segments.iter().map(|segment| segment.text.trim()).filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" "),
    };
    stored.updated_at = now_ms();
    let _ = save_stored(app, &stored);
}

pub(crate) fn record_outputs(app: &AppHandle, action: &str, title: &str, outputs: &[String]) {
    if outputs.is_empty() { return; }
    let mut stored = load_stored(app);
    for path in outputs {
        if !stored.outputs.iter().any(|item| item.path == *path) {
            stored.outputs.push(ProjectOutput {
                action: action.into(), title: title.into(), path: path.clone(), at: now_ms(),
            });
        }
    }
    if stored.outputs.len() > 50 {
        let keep = stored.outputs.len() - 50;
        stored.outputs.drain(0..keep);
    }
    stored.updated_at = now_ms();
    let _ = save_stored(app, &stored);
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActionPreview {
    pub preview_id: String,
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
    pub preview_url: Option<String>,
    pub project_state: ProjectState,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PendingAction {
    id: String,
    action: String,
    #[serde(default)]
    asset_id: String,
    #[serde(default)]
    library_id: Option<String>,
    #[serde(default)]
    platform: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    tags: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActionConfirmResult {
    pub job_id: String,
    pub action: String,
    pub title: String,
    pub summary: String,
    pub outputs: Vec<String>,
    pub undoable: bool,
    pub project_state: ProjectState,
}

fn action_title(action: &str) -> Result<&'static str, String> {
    match action {
        ASSET_PREVIEW => Ok("Preview asset"),
        ASSET_ADD_TO_PROJECT => Ok("Add asset to project"),
        ASSET_SEND_MUSIC => Ok("Use asset as music"),
        ASSET_SEND_SFX => Ok("Use asset as SFX"),
        ASSET_SEND_LOGO => Ok("Use asset as logo"),
        ASSET_SEND_OVERLAY => Ok("Use asset as overlay image"),
        ASSET_SEND_TITLE_BACKGROUND => Ok("Use asset as title background"),
        ASSET_SEND_BACKGROUND => Ok("Use asset as background clip"),
        ASSET_SEND_CLIP => Ok("Add asset as clip"),
        ASSET_SAVE_COPY => Ok("Save a copy of asset"),
        ASSET_SHOW_IN_FOLDER => Ok("Show in folder"),
        EXTERNAL_IMPORT => Ok("Bring in outside media"),
        TOOL_CHECK => Ok("Check local tools"),
        TRANSLATE_DUB => Ok("Translate and dub"),
        POST_PUBLISH => Ok("Publish post"),
        _ => Err(format!("Unknown action \"{action}\".")),
    }
}

pub(crate) fn describe_asset_action(asset: &Asset, action: &str, studio: &Studio) -> Result<ActionPreview, String> {
    let title = ActionSpec::title_for(action)?;
    let kind = asset.kind.as_str();
    let mut warning = String::new();
    let (summary, outputs, output_folder, undoable, undo_note) = match action {
        ASSET_PREVIEW => {
            if kind == "tool" { warning = "This library item is a built-in tool, not a media file.".into(); }
            (format!("Play or show {} in the Assets tab.", asset.title), Vec::new(), String::new(), false, "Previewing does not change any files or the project.".into())
        }
        ASSET_ADD_TO_PROJECT => {
            match kind {
                "audio" => (format!("Add {} to the shared Studio project on the Music track.", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the audio clip this action adds.".into()),
                "image" => (format!("Add {} to the shared Studio project as a full-frame overlay image.", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the overlay image this action adds.".into()),
                "video" => (format!("Add {} to the shared Studio project as a clip.", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the clip this action adds.".into()),
                _ => return Err("This asset kind cannot be added to a Studio project.".into()),
            }
        }
        ASSET_SEND_MUSIC => {
            if kind != "audio" { return Err("This asset is not audio. Choose an audio asset to use as music.".into()); }
            (format!("Add {} to the Studio project on the Music track at the start of the timeline.", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the music clip this action adds.".into())
        }
        ASSET_SEND_SFX => {
            if kind != "audio" { return Err("This asset is not audio. Choose an audio asset to use as SFX.".into()); }
            (format!("Add {} to the Studio project on the Effects track at the start of the timeline.", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the SFX clip this action adds.".into())
        }
        ASSET_SEND_LOGO => {
            if kind != "image" { return Err("This asset is not an image. Choose an image asset to use as a logo.".into()); }
            (format!("Set {} as the Studio watermark/logo overlay in the top right at 18% size.", asset.title), Vec::new(), "Studio project".into(), true, "Undo restores the previous logo setting.".into())
        }
        ASSET_SEND_OVERLAY => {
            if kind != "image" { return Err("This asset is not an image. Choose an image asset to use as an overlay.".into()); }
            (format!("Add {} as a full-frame transparent overlay over the Studio video.", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the overlay image this action adds.".into())
        }
        ASSET_SEND_TITLE_BACKGROUND => {
            if kind != "image" { return Err("This asset is not an image. Choose an image asset to use as a title background.".into()); }
            (format!("Add {} as a Studio title background image over the title time range (80% opacity).", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the title background image this action adds.".into())
        }
        ASSET_SEND_BACKGROUND => {
            if kind != "video" { return Err("This asset is not a video. Choose a video asset to use as a background clip.".into()); }
            (format!("Insert {} as the first clip in the Studio project.", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the background clip this action adds.".into())
        }
        ASSET_SEND_CLIP => {
            if kind != "video" { return Err("This asset is not a video. Choose a video asset to add as a clip.".into()); }
            (format!("Append {} as a new clip in the Studio project.", asset.title), Vec::new(), "Studio project".into(), true, "Undo removes the clip this action adds.".into())
        }
        ASSET_SHOW_IN_FOLDER => {
            if !asset.external {
                return Err("Show in folder in the library is for outside media downloaded into the Asset Library. Use Save a copy for bundled assets, then Show in folder on the saved copy.".into());
            }
            (format!("Show {} in File Explorer in the Asset Library download folder.", asset.title), vec![asset.title.clone()], "Asset Library · external".into(), false, "Showing a file does not change it or the project.".into())
        }
        ASSET_SAVE_COPY => {
            if kind == "tool" { return Err("This library item is a built-in tool, not a file.".into()); }
            let category = if asset.category.is_empty() { "misc" } else { asset.category.as_str() };
            let file = asset.file.as_deref().and_then(|value| Path::new(value).file_name()).and_then(|value| value.to_str()).unwrap_or("asset");
            let shown = if asset.external {
                let stem = asset.title.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>();
                let ext = Path::new(file).extension().and_then(|value| value.to_str()).unwrap_or("");
                if ext.is_empty() { format!("{stem}.bin") } else { format!("{stem}.{ext}") }
            } else { file.to_string() };
            (format!("Copy {} to Downloads/XEN Assets/{}/{} and verify its SHA-256.", asset.title, category, shown), vec![format!("Downloads/XEN Assets/{category}/{shown}")], format!("Downloads/XEN Assets/{category}"), true, "Undo removes the saved copy this job creates. Other files in the folder stay.".into())
        }
        _ => return Err(format!("Unknown action \"{action}\".")),
    };
    let _ = studio;
    let is_copy = action == ASSET_SAVE_COPY;
    Ok(ActionPreview {
        preview_id: String::new(),
        action: action.into(),
        title: title.into(),
        summary,
        inputs: vec![asset.title.clone(), asset.id.clone()],
        output_folder,
        outputs,
        output_count: if is_copy { 1 } else { 0 },
        files_note: if is_copy { "1 file. Copies the asset to Downloads/XEN Assets and verifies SHA-256.".into() } else { "0 files. This changes the Studio project only.".into() },
        estimate: if is_copy { "Copies 1 file. Existing files are kept; a numbered name is used if needed.".into() } else { "No files are written.".into() },
        undoable,
        undo_note,
        warning,
        preview_url: None,
        project_state: ProjectState::default(),
    })
}

pub(crate) fn library_target(app: &AppHandle, id: &str) -> Result<crate::studio::library::ActionTarget, String> {
    let uuid = Uuid::parse_str(id).map_err(|_| "The Media Library item id is invalid.")?;
    let library = app.state::<crate::studio::library::Library>();
    library.action_target(uuid)
}

pub(crate) fn describe_library_action(
    app: &AppHandle,
    target: &crate::studio::library::ActionTarget,
    action: &str,
    studio: &Studio,
) -> Result<ActionPreview, String> {
    let title = action_title(action)?;
    let kind = target.kind.as_str();
    let (summary, outputs, output_folder, undoable, undo_note) = match action {
        ASSET_PREVIEW => (
            format!("Play or show {} from the Media Library.", target.title),
            Vec::new(), String::new(), false,
            "Previewing does not change any files or the project.".into(),
        ),
        ASSET_ADD_TO_PROJECT => match kind {
            "audio" => (format!("Add {} to the shared Studio project on the Music track.", target.title), Vec::new(), "Studio project".into(), true, "Undo removes the audio clip this action adds.".into()),
            "video" => (format!("Add {} to the shared Studio project as a clip.", target.title), Vec::new(), "Studio project".into(), true, "Undo removes the clip this action adds.".into()),
            _ => return Err("This Media Library item cannot be added to a Studio project.".into()),
        },
        ASSET_SEND_MUSIC => {
            if kind != "audio" { return Err("This Media Library item is not audio. Choose an audio item to use as music.".into()); }
            (format!("Add {} to the Studio project on the Music track at the start of the timeline.", target.title), Vec::new(), "Studio project".into(), true, "Undo removes the music clip this action adds.".into())
        }
        ASSET_SEND_SFX => {
            if kind != "audio" { return Err("This Media Library item is not audio. Choose an audio item to use as SFX.".into()); }
            (format!("Add {} to the Studio project on the Effects track at the start of the timeline.", target.title), Vec::new(), "Studio project".into(), true, "Undo removes the SFX clip this action adds.".into())
        }
        ASSET_SEND_LOGO => {
            if kind != "image" { return Err("This Media Library item is not an image. Choose an image to use as a logo.".into()); }
            (format!("Set {} as the Studio watermark/logo overlay.", target.title), Vec::new(), "Studio project".into(), true, "Undo restores the previous logo setting.".into())
        }
        ASSET_SEND_OVERLAY => {
            if kind != "image" { return Err("This Media Library item is not an image. Choose an image to use as an overlay.".into()); }
            (format!("Add {} as an overlay over the Studio video.", target.title), Vec::new(), "Studio project".into(), true, "Undo removes the overlay image this action adds.".into())
        }
        ASSET_SEND_BACKGROUND => {
            if kind != "video" { return Err("This Media Library item is not a video. Choose a video to use as a background clip.".into()); }
            (format!("Insert {} as the first clip in the Studio project.", target.title), Vec::new(), "Studio project".into(), true, "Undo removes the background clip this action adds.".into())
        }
        ASSET_SEND_CLIP => {
            if kind != "video" { return Err("This Media Library item is not a video. Choose a video to add as a clip.".into()); }
            (format!("Append {} as a new clip in the Studio project.", target.title), Vec::new(), "Studio project".into(), true, "Undo removes the clip this action adds.".into())
        }
        ASSET_SAVE_COPY => {
            let file = target.path.file_name().and_then(|name| name.to_str()).unwrap_or("media");
            (format!("Copy {} to Downloads/XEN Assets/media-library/{} and verify its SHA-256.", target.title, file), vec![format!("Downloads/XEN Assets/media-library/{file}")], "Downloads/XEN Assets/media-library".into(), true, "Undo removes the saved copy this job creates. Other files in the folder stay.".into())
        }
        ASSET_SHOW_IN_FOLDER => (
            format!("Show {} in File Explorer.", target.title),
            Vec::new(), String::new(), false,
            "Showing a file does not change it or the project.".into(),
        ),
        _ => return Err(format!("Unknown Media Library action \"{action}\".")),
    };
    let _ = (app, studio);
    let is_copy = action == ASSET_SAVE_COPY;
    Ok(ActionPreview {
        preview_id: String::new(),
        action: action.into(),
        title: title.into(),
        summary,
        inputs: vec![target.title.clone(), target.id.to_string()],
        output_folder,
        outputs,
        output_count: if is_copy { 1 } else { 0 },
        files_note: if is_copy { "1 file. Copies the item to Downloads/XEN Assets and verifies SHA-256.".into() } else { "0 files. This changes the Studio project only.".into() },
        estimate: if is_copy { "Copies 1 file. Existing files are kept; a numbered name is used if needed.".into() } else { "No files are written.".into() },
        undoable,
        undo_note,
        warning: String::new(),
        preview_url: None,
        project_state: ProjectState::default(),
    })
}

pub(crate) fn dispatch_library_action(
    app: &AppHandle,
    studio: &Studio,
    action: &str,
    target: &crate::studio::library::ActionTarget,
) -> Result<ActionOutcome, String> {
    let kind = target.kind.as_str();
    match action {
        ASSET_PREVIEW => Ok(outcome(format!("Preview ready for {}.", target.title), Vec::new(), None, false, "Preview only.")),
        ASSET_SAVE_COPY => {
            let downloads = app.path().download_dir().map_err(|_| "The Downloads folder is unavailable.")?;
            let library = app.state::<crate::studio::library::Library>();
            let (path, bytes) = library.save_action_copy(target.id, &downloads)?;
            let note = "Undo removes the saved copy this job creates. Other files in the folder stay.";
            let token = save_undo(app, vec![UndoOp::RemoveFile { path: path.to_string_lossy().into_owned() }], note)?;
            Ok(outcome(format!("Saved a verified copy of {} to {} ({} bytes).", target.title, path.display(), bytes), vec![path.to_string_lossy().into_owned()], Some(token), true, note))
        }
        ASSET_SHOW_IN_FOLDER => {
            let canonical = dunce::canonicalize(&target.path).map_err(|_| "This Media Library file was moved or removed.")?;
            app.opener().reveal_item_in_dir(dunce::simplified(&canonical))
                .map_err(|error| format!("Windows could not show the file. {error}"))?;
            Ok(outcome(format!("Showed {} in File Explorer.", target.title), Vec::new(), None, false, "Showing a file does not change it or the project."))
        }
        ASSET_ADD_TO_PROJECT | ASSET_SEND_MUSIC | ASSET_SEND_SFX | ASSET_SEND_LOGO | ASSET_SEND_OVERLAY | ASSET_SEND_BACKGROUND | ASSET_SEND_CLIP => {
            let resolved = if action == ASSET_ADD_TO_PROJECT {
                match kind {
                    "audio" => ASSET_SEND_MUSIC,
                    "image" => ASSET_SEND_OVERLAY,
                    "video" => ASSET_SEND_CLIP,
                    _ => return Err("This Media Library item cannot be added to a Studio project.".into()),
                }
            } else { route_asset_action(action, kind)? };
            let path = target.path.as_path();
            match resolved {
                ASSET_SEND_MUSIC | ASSET_SEND_SFX => {
                    if kind != "audio" { return Err("This Media Library item is not audio.".into()); }
                    let is_music = resolved == ASSET_SEND_MUSIC;
                    let id = studio.action_add_audio_asset(path, if is_music { audio::Track::Music } else { audio::Track::Effects })?;
                    let note = if is_music { "Undo removes the music clip this action adds." } else { "Undo removes the SFX clip this action adds." };
                    let token = save_undo(app, vec![UndoOp::RemoveAudio { id }], note)?;
                    Ok(outcome(format!("Added {} to Studio as {}.", target.title, if is_music { "music" } else { "SFX" }), Vec::new(), Some(token), true, note))
                }
                ASSET_SEND_LOGO => {
                    if kind != "image" { return Err("This Media Library item is not an image.".into()); }
                    let previous = studio.action_add_logo_asset(path)?;
                    let note = "Undo restores the previous Studio logo setting.";
                    let token = save_undo(app, vec![UndoOp::RestoreLogo { logo: previous }], note)?;
                    Ok(outcome(format!("Set {} as the Studio logo.", target.title), Vec::new(), Some(token), true, note))
                }
                ASSET_SEND_OVERLAY => {
                    if kind != "image" { return Err("This Media Library item is not an image.".into()); }
                    let id = studio.action_add_overlay_asset(path, OverlayRole::Overlay)?;
                    let note = "Undo removes the overlay image this action adds.";
                    let token = save_undo(app, vec![UndoOp::RemoveOverlay { id }], note)?;
                    Ok(outcome(format!("Added {} to Studio as an overlay image.", target.title), Vec::new(), Some(token), true, note))
                }
                ASSET_SEND_BACKGROUND | ASSET_SEND_CLIP => {
                    if kind != "video" { return Err("This Media Library item is not a video.".into()); }
                    let at_start = resolved == ASSET_SEND_BACKGROUND;
                    let id = studio.action_add_video_asset(path, at_start)?;
                    let note = if at_start { "Undo removes the background clip this action adds." } else { "Undo removes the clip this action adds." };
                    let token = save_undo(app, vec![UndoOp::RemoveClip { id }], note)?;
                    Ok(outcome(format!("{} {} in Studio.", if at_start { "Inserted" } else { "Appended" }, target.title), Vec::new(), Some(token), true, note))
                }
                _ => Err(format!("Unknown Media Library action \"{action}\".")),
            }
        }
        _ => Err(format!("Unknown Media Library action \"{action}\".")),
    }
}

pub(crate) fn describe_post_publish(
    platform: &str,
    title: Option<&str>,
    description: Option<&str>,
    tags: Option<&str>,
) -> Result<ActionPreview, String> {
    let Some(name) = platform_name(platform) else {
        return Err("Publishing supports YouTube, TikTok, Instagram and Facebook.".into());
    };
    let title_text = title.unwrap_or("").trim();
    let description_text = description.unwrap_or("").trim();
    let tags_text = tags.unwrap_or("").trim();
    if title_text.is_empty() && description_text.is_empty() && tags_text.is_empty() {
        return Err(format!("Write a title, description or tags in the {name} draft before publishing."));
    }
    let warning = format!(
        "The {name} connector is not built in XEN yet. XEN cannot publish to {name} and will send no request. Use the draft text with the {name} upload page."
    );
    Ok(ActionPreview {
        preview_id: String::new(),
        action: POST_PUBLISH.into(),
        title: "Publish post".into(),
        summary: format!("Publish the {name} draft: {} | {} | {}", if title_text.is_empty() { "(no title)" } else { title_text }, description_text, tags_text),
        inputs: vec![name.into(), title_text.into(), description_text.into(), tags_text.into()],
        output_folder: String::new(),
        outputs: Vec::new(),
        output_count: 0,
        files_note: "0 files. Nothing is sent while the platform connector is not built.".into(),
        estimate: "No network request will be sent.".into(),
        undoable: false,
        undo_note: "No publish job runs, so there is nothing to undo.".into(),
        warning,
        preview_url: None,
        project_state: ProjectState::default(),
    })
}

trait ActionSpecTitle {
    fn title_for(action: &str) -> Result<&'static str, String>;
}
impl ActionSpecTitle for ActionSpec {
    fn title_for(action: &str) -> Result<&'static str, String> {
        action_title(action)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum UndoOp {
    RemoveAudio { id: Uuid },
    RemoveOverlay { id: Uuid },
    RemoveClip { id: Uuid },
    RestoreLogo { logo: Option<logo::Logo> },
    RemoveFile { path: String },
    RemoveExternalAsset { id: String },
    RestoreStudioProject { snapshot: String },
    RemoveProjectFiles { paths: Vec<String>, root: String },
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct UndoRecord {
    ops: Vec<UndoOp>,
    summary: String,
}

fn undo_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let root = project_root(app)?.join("undo");
    fs::create_dir_all(&root).map_err(|_| "XEN could not create the action undo folder.")?;
    Ok(root)
}

fn save_undo(app: &AppHandle, ops: Vec<UndoOp>, summary: &str) -> Result<String, String> {
    let token = Uuid::new_v4().to_string();
    let record = UndoRecord { ops, summary: summary.into() };
    let bytes = serde_json::to_vec_pretty(&record).map_err(|_| "XEN could not save the undo record.")?;
    fs::write(undo_dir(app)?.join(format!("{token}.json")), bytes).map_err(|_| "XEN could not save the undo record.".to_string())?;
    Ok(token)
}

pub(crate) fn record_translation_undo(
    app: &AppHandle,
    before_snapshot: String,
    files: Vec<String>,
    root: String,
    note: &str,
) -> Result<String, String> {
    let mut ops = vec![UndoOp::RestoreStudioProject { snapshot: before_snapshot }];
    if !files.is_empty() {
        ops.push(UndoOp::RemoveProjectFiles { paths: files, root });
    }
    save_undo(app, ops, note)
}

pub(crate) fn undo_action(app: &AppHandle, token: &str) -> Result<String, String> {
    if !token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("The undo record is invalid.".into());
    }
    let path = undo_dir(app)?.join(format!("{token}.json"));
    let bytes = fs::read(&path).map_err(|_| "The undo record for this job is no longer available.".to_string())?;
    let record: UndoRecord = serde_json::from_slice(&bytes).map_err(|_| "The undo record could not be read.")?;
    let studio = app.state::<Studio>();
    let mut removed = 0usize;
    for op in &record.ops {
        match op {
            UndoOp::RemoveAudio { id } => { studio.action_remove_audio_clip(*id)?; removed += 1; }
            UndoOp::RemoveOverlay { id } => { studio.action_remove_overlay(*id)?; removed += 1; }
            UndoOp::RemoveClip { id } => { studio.action_remove_clip(*id)?; removed += 1; }
            UndoOp::RestoreLogo { logo } => { studio.action_restore_logo(logo.clone())?; removed += 1; }
            UndoOp::RemoveExternalAsset { id } => {
                if asset_library::remove_external_asset(app, id)? {
                    removed += 1;
                } else {
                    return Err("The downloaded asset is no longer in the Asset Library, so there is nothing to remove.".into());
                }
            }
            UndoOp::RestoreStudioProject { snapshot } => {
                studio.action_restore_project_snapshot(snapshot)?;
                removed += 1;
            }
            UndoOp::RemoveProjectFiles { paths, root } => {
                let root = dunce::canonicalize(root).map_err(|_| "The project folder is no longer available.")?;
                for path in paths {
                    let Ok(canonical) = dunce::canonicalize(&path) else { continue };
                    if canonical.starts_with(&root) && canonical.is_file() {
                        fs::remove_file(&canonical).map_err(|_| "XEN could not remove a translated file.")?;
                        removed += 1;
                    } else if !canonical.starts_with(&root) {
                        return Err("For safety, undo only removes translated files inside the project folder.".into());
                    }
                }
            }
            UndoOp::RemoveFile { path } => {
                let downloads = app.path().download_dir().map_err(|_| "The Downloads folder is unavailable.")?;
                let allowed = downloads.join("XEN Assets");
                let canonical = dunce::canonicalize(path).map_err(|_| "The saved copy was moved or removed.")?;
                if !canonical.starts_with(dunce::canonicalize(&allowed).unwrap_or(allowed)) || !canonical.is_file() {
                    return Err("For safety, undo only removes files saved to Downloads/XEN Assets.".into());
                }
                fs::remove_file(&canonical).map_err(|_| "XEN could not remove the saved copy.")?;
                removed += 1;
            }
        }
    }
    let _ = fs::remove_file(path);
    let _ = app.emit("project-state-changed", ());
    Ok(format!("Removed {removed} Studio change(s) from this job. {}", record.summary))
}

fn outcome(summary: String, outputs: Vec<String>, undo_token: Option<String>, undoable: bool, undo_note: &str) -> ActionOutcome {
    ActionOutcome { summary, outputs, undo_token, undoable, undo_note: undo_note.into() }
}

pub(crate) fn dispatch_asset(app: &AppHandle, studio: &Studio, action: &str, asset_id: &str) -> Result<ActionOutcome, String> {
    let asset = asset_library::resolve_asset(app, asset_id)?;
    if action == ASSET_SHOW_IN_FOLDER {
        if !asset.external {
            return Err("Show in folder in the library is for outside media downloaded into the Asset Library. Use Save a copy for bundled assets, then Show in folder on the saved copy.".into());
        }
        let path = asset_library::asset_path(app, &asset)?;
        app.opener().reveal_item_in_dir(dunce::simplified(&path)).map_err(|error| format!("Windows could not show the file. {error}"))?;
        return Ok(outcome(format!("Showed {} in File Explorer.", asset.title), vec![path.to_string_lossy().to_string()], None, false, "Showing a file does not change it or the project."));
    }
    if action == ASSET_PREVIEW {
        let url = format!("http://xen-preview.localhost/assets/{}", asset.id);
        return Ok(outcome(format!("Preview ready for {} at {url}", asset.title), Vec::new(), None, false, "Preview only."));
    }
    if action == ASSET_SAVE_COPY {
        let saved = asset_library::save_copy(app, &asset)?;
        return Ok(outcome(
            format!("Saved a verified copy of {} to {} ({} bytes).", asset.title, saved.path, saved.bytes),
            vec![saved.path],
            None,
            true,
            "Undo removes the saved copy this job creates. Other files in the folder stay.",
        ));
    }
    let path = asset_library::asset_path(app, &asset)?;
    let kind = asset.kind.as_str();
    let mut resolved = action;
    if action == ASSET_ADD_TO_PROJECT {
        resolved = match kind {
            "audio" => ASSET_SEND_MUSIC,
            "image" => ASSET_SEND_OVERLAY,
            "video" => ASSET_SEND_CLIP,
            _ => return Err("This asset kind cannot be added to a Studio project.".into()),
        };
    }
    match resolved {
        ASSET_SEND_MUSIC | ASSET_SEND_SFX => {
            if kind != "audio" { return Err("This asset is not audio.".into()); }
            let is_music = resolved == ASSET_SEND_MUSIC;
            let id = studio.action_add_audio_asset(&path, if is_music { audio::Track::Music } else { audio::Track::Effects })?;
            let note = if is_music { "Undo removes the music clip this action adds." } else { "Undo removes the SFX clip this action adds." };
            let token = save_undo(app, vec![UndoOp::RemoveAudio { id }], note)?;
            let summary = format!("Added {} to Studio as {}.", asset.title, if is_music { "music" } else { "SFX" });
            Ok(outcome(summary, Vec::new(), Some(token), true, note))
        }
        ASSET_SEND_LOGO => {
            if kind != "image" { return Err("This asset is not an image.".into()); }
            let previous = studio.action_add_logo_asset(&path)?;
            let note = "Undo restores the previous Studio logo setting.";
            let token = save_undo(app, vec![UndoOp::RestoreLogo { logo: previous }], note)?;
            Ok(outcome(format!("Set {} as the Studio logo.", asset.title), Vec::new(), Some(token), true, note))
        }
        ASSET_SEND_OVERLAY | ASSET_SEND_TITLE_BACKGROUND => {
            if kind != "image" { return Err("This asset is not an image.".into()); }
            let title_background = resolved == ASSET_SEND_TITLE_BACKGROUND;
            let role = if title_background { OverlayRole::TitleBackground } else { OverlayRole::Overlay };
            let id = studio.action_add_overlay_asset(&path, role)?;
            let note = if title_background { "Undo removes the title background this action adds." } else { "Undo removes the overlay image this action adds." };
            let token = save_undo(app, vec![UndoOp::RemoveOverlay { id }], note)?;
            let summary = if title_background {
                format!("Set {} as a Studio title background.", asset.title)
            } else {
                format!("Added {} to Studio as an overlay image.", asset.title)
            };
            Ok(outcome(summary, Vec::new(), Some(token), true, note))
        }
        ASSET_SEND_BACKGROUND | ASSET_SEND_CLIP => {
            if kind != "video" { return Err("This asset is not a video.".into()); }
            let at_start = resolved == ASSET_SEND_BACKGROUND;
            let id = studio.action_add_video_asset(&path, at_start)?;
            let note = if at_start { "Undo removes the background clip this action adds." } else { "Undo removes the clip this action adds." };
            let token = save_undo(app, vec![UndoOp::RemoveClip { id }], note)?;
            let summary = if at_start {
                format!("Inserted {} as the first Studio clip.", asset.title)
            } else {
                format!("Appended {} as a Studio clip.", asset.title)
            };
            Ok(outcome(summary, Vec::new(), Some(token), true, note))
        }
        _ => Err(format!("Unknown asset action \"{action}\".")),
    }
}

fn pending_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let root = project_root(app)?.join("pending");
    fs::create_dir_all(&root).map_err(|_| "XEN could not create the action preview folder.")?;
    Ok(root)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn action_preview(
    action_id: String,
    asset_id: Option<String>,
    library_id: Option<String>,
    platform: Option<String>,
    title: Option<String>,
    description: Option<String>,
    tags: Option<String>,
    app: AppHandle,
    studio: State<'_, Studio>,
) -> Result<ActionPreview, String> {
    if action_id == POST_PUBLISH {
        let platform = platform.unwrap_or_default();
        let mut preview = describe_post_publish(&platform, title.as_deref(), description.as_deref(), tags.as_deref())?;
        preview.project_state = project_state(&app, &studio)?;
        let id = Uuid::new_v4().to_string();
        let pending = PendingAction {
            id: id.clone(), action: action_id.clone(), asset_id: String::new(), library_id: None,
            platform: Some(platform), title, description, tags,
        };
        let bytes = serde_json::to_vec_pretty(&pending).map_err(|_| "XEN could not save the action preview.")?;
        fs::write(pending_dir(&app)?.join(format!("{id}.json")), bytes).map_err(|_| "XEN could not save the action preview.".to_string())?;
        preview.preview_id = id;
        return Ok(preview);
    }
    if let Some(target_id) = library_id.filter(|value| !value.is_empty()) {
        let target = library_target(&app, &target_id)?;
        let mut preview = describe_library_action(&app, &target, &action_id, &studio)?;
        if action_id == ASSET_PREVIEW {
            let uuid = Uuid::parse_str(&target_id).map_err(|_| "The Media Library item id is invalid.")?;
            let state_app = app.state::<crate::AppState>();
            let library = app.state::<crate::studio::library::Library>();
            let studio_state = app.state::<Studio>();
            let ready = crate::studio::library::prepare_preview(uuid, state_app.inner(), library.inner(), studio_state.inner()).await?;
            preview.preview_url = Some(ready.url);
            preview.summary = format!("Preview ready for {}.", target.title);
        } else if !matches!(action_id.as_str(), ASSET_SAVE_COPY | ASSET_SHOW_IN_FOLDER) {
            let snapshot = studio.action_snapshot()?;
            if snapshot.clips.is_empty() {
                preview.warning = "Import a video in Studio first. This action needs an open Studio project.".into();
            }
        }
        preview.project_state = project_state(&app, &studio)?;
        let id = Uuid::new_v4().to_string();
        let pending = PendingAction { id: id.clone(), action: action_id, asset_id: String::new(), library_id: Some(target_id), platform: None, title: None, description: None, tags: None };
        let bytes = serde_json::to_vec_pretty(&pending).map_err(|_| "XEN could not save the action preview.")?;
        fs::write(pending_dir(&app)?.join(format!("{id}.json")), bytes).map_err(|_| "XEN could not save the action preview.".to_string())?;
        preview.preview_id = id;
        return Ok(preview);
    }
    let asset = asset_library::resolve_asset(&app, &asset_id.unwrap_or_default())?;
    let mut preview = describe_asset_action(&asset, &action_id, &studio)?;
    if action_id == ASSET_PREVIEW {
        preview.preview_url = Some(format!("http://xen-preview.localhost/assets/{}", asset.id));
    }
    if action_id != ASSET_PREVIEW && action_id != ASSET_SAVE_COPY {
        let snapshot = studio.action_snapshot()?;
        if snapshot.clips.is_empty() {
            preview.warning = "Import a video in Studio first. This action needs an open Studio project.".into();
        }
    }
    preview.project_state = project_state(&app, &studio)?;
    let id = Uuid::new_v4().to_string();
    let pending = PendingAction { id: id.clone(), action: action_id, asset_id: asset.id, library_id: None, platform: None, title: None, description: None, tags: None };
    let bytes = serde_json::to_vec_pretty(&pending).map_err(|_| "XEN could not save the action preview.")?;
    fs::write(pending_dir(&app)?.join(format!("{id}.json")), bytes).map_err(|_| "XEN could not save the action preview.".to_string())?;
    preview.preview_id = id;
    Ok(preview)
}

#[tauri::command]
pub(crate) fn action_confirm(preview_id: String, app: AppHandle) -> Result<ActionConfirmResult, String> {
    if !preview_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("The action preview id is invalid.".into());
    }
    let path = pending_dir(&app)?.join(format!("{preview_id}.json"));
    let bytes = fs::read(&path).map_err(|_| "That action preview has expired. Preview the action again.".to_string())?;
    let _ = fs::remove_file(&path);
    let pending: PendingAction = serde_json::from_slice(&bytes).map_err(|_| "The action preview could not be read.")?;
    let studio = app.state::<Studio>();
    if pending.action == POST_PUBLISH {
        let platform = pending.platform.as_deref().unwrap_or_default();
        let preview = describe_post_publish(platform, pending.title.as_deref(), pending.description.as_deref(), pending.tags.as_deref())?;
        if !preview.warning.is_empty() {
            return Err(preview.warning);
        }
        return Err("The platform connector is not built. XEN sent no request.".into());
    }
    let (preview, result) = if let Some(target_id) = pending.library_id.as_deref().filter(|value| !value.is_empty()) {
        let target = library_target(&app, target_id)?;
        let preview = describe_library_action(&app, &target, &pending.action, &studio)?;
        if !preview.warning.is_empty() {
            let snapshot = studio.action_snapshot()?;
            if snapshot.clips.is_empty() {
                return Err(preview.warning);
            }
        }
        let result = dispatch_library_action(&app, &studio, &pending.action, &target)?;
        (preview, result)
    } else {
        let asset = asset_library::resolve_asset(&app, &pending.asset_id)?;
        let preview = describe_asset_action(&asset, &pending.action, &studio)?;
        if !preview.warning.is_empty() && pending.action != ASSET_PREVIEW && pending.action != ASSET_SAVE_COPY {
            let snapshot = studio.action_snapshot()?;
            if snapshot.clips.is_empty() {
                return Err(preview.warning);
            }
        }
        let result = dispatch_asset(&app, &studio, &pending.action, &pending.asset_id)?;
        (preview, result)
    };
    let outputs = result.outputs;
    record_outputs(&app, &pending.action, &preview.title, &outputs);
    let job_id = assistant::log_action_job(
        &app,
        &pending.action,
        &preview.title,
        preview.inputs.clone(),
        outputs.clone(),
        &preview.output_folder,
        &result.summary,
        result.undoable,
        &result.undo_note,
        result.undo_token,
    )?;
    let state = project_state(&app, &studio)?;
    Ok(ActionConfirmResult {
        job_id,
        action: pending.action,
        title: preview.title,
        summary: result.summary,
        outputs,
        undoable: result.undoable,
        project_state: state,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct RegistryCall {
    pub action: String,
    pub inputs: BTreeMap<String, String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RegistryInput {
    pub name: String,
    pub kind: String,
    pub required: bool,
    pub value: String,
    pub placeholder: String,
}

pub(crate) fn is_project_asset_action(action: &str) -> bool {
    matches!(
        action,
        ASSET_PREVIEW | ASSET_ADD_TO_PROJECT | ASSET_SEND_MUSIC | ASSET_SEND_SFX | ASSET_SEND_LOGO
            | ASSET_SEND_OVERLAY | ASSET_SEND_TITLE_BACKGROUND | ASSET_SEND_BACKGROUND
            | ASSET_SEND_CLIP | ASSET_SAVE_COPY | ASSET_SHOW_IN_FOLDER
    )
}

pub(crate) fn registry_spec(action: &str) -> Result<ActionSpec, String> {
    action_catalog()
        .into_iter()
        .find(|spec| spec.id == action)
        .ok_or_else(|| format!("Unknown action \"{action}\". Choose an action from the registry."))
}

pub(crate) fn command_inputs(
    app: &AppHandle,
    studio: &Studio,
    action_id: &str,
) -> Result<Vec<RegistryInput>, String> {
    let spec = registry_spec(action_id)?;
    let state = project_state(app, studio)?;
    let clip_path = studio.selected_source_path().unwrap_or_default();
    let mut rows = Vec::new();
    for item in &spec.inputs {
        let (value, placeholder) = match (action_id, item.name.as_str()) {
            (TOOL_CHECK, "tool") => ("all".into(), "all, ollama, piper, ffmpeg, ffprobe, whisper or yt-dlp".into()),
            (TRANSLATE_DUB, "language") => ("Spanish".into(), "Language to translate into, for example Spanish".into()),
            (TRANSLATE_DUB, "mode") => ("dub".into(), "dub or captions".into()),
            (POST_PUBLISH, "platform") => (
                state.post_drafts.first().map(|d| d.platform.clone()).unwrap_or_else(|| "youtube".into()),
                "youtube, tiktok, instagram or facebook".into(),
            ),
            (POST_PUBLISH, "title") => (state.post_drafts.first().map(|d| d.title.clone()).unwrap_or_default(), "Post title".into()),
            (POST_PUBLISH, "description") => (state.post_drafts.first().map(|d| d.description.clone()).unwrap_or_default(), "Post description".into()),
            (POST_PUBLISH, "tags") => (state.post_drafts.first().map(|d| d.tags.clone()).unwrap_or_default(), "#tags".into()),
            (_, "assetId") if action_id == ASSET_SEND_MUSIC || action_id == ASSET_SEND_SFX || action_id == ASSET_ADD_TO_PROJECT => (
                state.music.first().map(|m| m.name.clone()).unwrap_or_default(),
                "Asset title, id or tag (Asset Library or Media Library)".into(),
            ),
            (_, "assetId") if action_id == ASSET_SEND_LOGO => (
                state.logo.as_ref().map(|l| l.asset.clone().or_else(|| l.text.clone()).or_else(|| Some(l.name.clone())).unwrap_or_default()).unwrap_or_default(),
                "Image asset title, id or tag".into(),
            ),
            (_, "assetId") if action_id == ASSET_SEND_OVERLAY || action_id == ASSET_SEND_TITLE_BACKGROUND => (
                state.overlays.first().and_then(|o| o.asset.clone().or_else(|| o.text.clone()).or_else(|| Some(o.name.clone()))).unwrap_or_default(),
                "Image asset title, id or tag".into(),
            ),
            (_, "assetId") if action_id == ASSET_SEND_BACKGROUND || action_id == ASSET_SEND_CLIP => (
                state.clips.first().map(|c| c.name.clone()).unwrap_or_default(),
                "Video asset title, id or tag".into(),
            ),
            (_, "assetId") => (
                state.music.first().map(|m| m.name.clone())
                    .or_else(|| state.clips.first().map(|c| c.name.clone()))
                    .unwrap_or_default(),
                "Asset title, id or tag (Asset Library or Media Library)".into(),
            ),
            ("download", "url") => (String::new(), "https://example.com/video".into()),
            ("download", "mode") => ("best".into(), "best, mp4, mp3 or m4a".into()),
            ("download", "folder") => (String::new(), "Optional full folder path".into()),
            ("create_reels", "input") => (clip_path.clone(), "Full path of the source video".into()),
            ("create_reels", "title") => (state.name.clone(), "Title for the clips".into()),
            ("create_reels", "formats") => ("vertical".into(), "vertical, square or widescreen".into()),
            ("create_reels", "captions") => (if state.captions.count > 0 { "yes".into() } else { "no".into() }, "yes to burn the Studio captions into the clip".into()),
            ("create_reels", "output_folder") => (
                app.path().download_dir().map(|d| d.join("XEN Assistant").join("command-exports").to_string_lossy().into_owned()).unwrap_or_default(),
                "Full output folder path".into(),
            ),
            ("open_browser", "platform") => (
                state.post_drafts.first().map(|d| d.platform.clone()).unwrap_or_else(|| "youtube".into()),
                "youtube, tiktok, instagram or facebook".into(),
            ),
            ("open_browser", "page_url") => (String::new(), "Optional upload page URL".into()),
            ("open_folder", "path") => (
                state.outputs.last().and_then(|o| Path::new(&o.path).parent().map(|p| p.to_string_lossy().into_owned())).unwrap_or_default(),
                "Full folder path".into(),
            ),
            ("mcp_call", "connector") => (String::new(), "Connector name".into()),
            ("mcp_call", "tool") => (String::new(), "Tool name".into()),
            ("mcp_call", "arguments") => ("{}".into(), "JSON arguments".into()),
            ("publish_facebook", "page") => (String::new(), "Optional Facebook Page name".into()),
            (EXTERNAL_IMPORT, "provider") => ("openverse".into(), "pixabay, pexels, giphy, freesound, openverse or wikimedia".into()),
            (EXTERNAL_IMPORT, "query") => (String::new(), "Search words, for example rain or sunrise".into()),
            (EXTERNAL_IMPORT, "kind") => ("image".into(), "image, audio or video".into()),
            (EXTERNAL_IMPORT, "role") => ("none".into(), "none, music, sfx, overlay, logo, title_background, background or clip".into()),
            (EXTERNAL_IMPORT, "page") => ("1".into(), "Result page number".into()),
            (EXTERNAL_IMPORT, "resultIndex") => ("1".into(), "Result number on the page".into()),
            (ASSET_SHOW_IN_FOLDER, "assetId") => (
                crate::asset_library::external_assets(app).ok().and_then(|assets| assets.into_iter().next()).map(|asset| asset.title).unwrap_or_default(),
                "Downloaded outside media title or id".into(),
            ),
            _ => (String::new(), String::new()),
        };
        rows.push(RegistryInput { name: item.name.clone(), kind: item.kind.clone(), required: item.required, value, placeholder });
    }
    Ok(rows)
}

pub(crate) fn resolve_registry_target(
    app: &AppHandle,
    query: &str,
) -> Result<RegistryTarget, String> {
    let clean = query.trim().trim_matches('"');
    if clean.is_empty() {
        return Err("Type an asset title, id or tag from Asset Library or Media Library.".into());
    }
    if let Ok(asset) = asset_library::resolve_asset(app, clean) {
        return Ok(RegistryTarget::Asset(asset));
    }
    if let Ok(id) = Uuid::parse_str(clean) {
        if let Ok(target) = library_target(app, clean) {
            let _ = id;
            return Ok(RegistryTarget::Library(target));
        }
    }
    let library = app.state::<crate::studio::library::Library>();
    if let Ok(target) = library.find_action_target(clean) {
        return Ok(RegistryTarget::Library(target));
    }
    Err(format!(
        "No asset matches \"{clean}\". Next step: type the asset title, id or tag from Asset Library or Media Library."
    ))
}

pub(crate) enum RegistryTarget {
    Asset(Asset),
    Library(crate::studio::library::ActionTarget),
}

pub(crate) fn registry_preview(
    app: &AppHandle,
    studio: &Studio,
    action: &str,
    inputs: &BTreeMap<String, String>,
) -> Result<ActionPreview, String> {
    if action == EXTERNAL_IMPORT {
        return crate::external_media::preview_import(app, inputs);
    }
    if action == TRANSLATE_DUB {
        let language = inputs.get("language").map(String::as_str).unwrap_or("Spanish");
        let mode = inputs.get("mode").map(String::as_str).unwrap_or("dub");
        return crate::studio::translation::preview_translation(app, studio, language, mode);
    }
    if action == TOOL_CHECK {
        let filter = inputs.get("tool").map(String::as_str).unwrap_or("all");
        let snapshot = crate::tooling::refresh(app)?;
        let answer = crate::tooling::answer_from(&snapshot, filter)?;
        let spec = registry_spec(action)?;
        return Ok(ActionPreview {
            preview_id: String::new(),
            action: action.into(),
            title: spec.title.clone(),
            summary: answer,
            inputs: vec![format!("tool: {}", if filter.trim().is_empty() { "all" } else { filter.trim() })],
            output_folder: String::new(),
            outputs: Vec::new(),
            output_count: 0,
            files_note: "0 files. This check only reads tool output and changes nothing.".into(),
            estimate: format!("Detection took {} ms.", snapshot.detection_ms),
            undoable: false,
            undo_note: "This check changes nothing, so there is nothing to undo.".into(),
            warning: String::new(),
            preview_url: None,
            project_state: ProjectState::default(),
        });
    }
    if action == POST_PUBLISH {
        return describe_post_publish(
            inputs.get("platform").map(String::as_str).unwrap_or(""),
            inputs.get("title").map(String::as_str),
            inputs.get("description").map(String::as_str),
            inputs.get("tags").map(String::as_str),
        );
    }
    if !is_project_asset_action(action) {
        return Err(format!("Action \"{action}\" is not an asset action."));
    }
    let spec = registry_spec(action)?;
    let query = inputs.get("assetId").map(|v| v.trim()).unwrap_or("");
    if query.is_empty() {
        return Ok(ActionPreview {
            preview_id: String::new(),
            action: action.into(),
            title: spec.title.clone(),
            summary: format!("{} needs an asset.", spec.title),
            inputs: vec!["assetId: (missing)".into()],
            output_folder: String::new(),
            outputs: Vec::new(),
            output_count: 0,
            files_note: "0 files. This step cannot run without an asset.".into(),
            estimate: "Missing required input assetId.".into(),
            undoable: false,
            undo_note: "Nothing runs, so there is nothing to undo.".into(),
            warning: format!(
                "Missing required input \"assetId\" for {}. Next step: type an asset title, id or tag.",
                spec.title
            ),
            preview_url: None,
            project_state: ProjectState::default(),
        });
    }
    let mut preview = match resolve_registry_target(app, query)? {
        RegistryTarget::Asset(asset) => describe_asset_action(&asset, action, studio)?,
        RegistryTarget::Library(target) => describe_library_action(app, &target, action, studio)?,
    };
    if !matches!(action, ASSET_PREVIEW | ASSET_SAVE_COPY | ASSET_SHOW_IN_FOLDER) {
        let snapshot = studio.action_snapshot()?;
        if snapshot.clips.is_empty() {
            preview.warning = "Import a video in Studio first. This action needs an open Studio project.".into();
        }
    }
    Ok(preview)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExternalDownloadResult {
    pub job_id: String,
    pub summary: String,
    pub path: String,
    pub created: bool,
    pub undoable: bool,
    pub undo_note: String,
    pub asset: Asset,
}

pub(crate) fn execute_external_import(app: &AppHandle, studio: &Studio, inputs: &BTreeMap<String, String>) -> Result<ActionOutcome, String> {
    let (imported, role_action, role_text) = crate::external_media::import_from_inputs(app, inputs)?;
    let provider_name = crate::external_media::PROVIDERS
        .iter()
        .find(|id| **id == imported.result.provider)
        .map(|id| match *id {
            "pixabay" => "Pixabay",
            "pexels" => "Pexels",
            "giphy" => "Giphy",
            "freesound" => "Freesound",
            "openverse" => "Openverse",
            _ => "Wikimedia Commons",
        })
        .unwrap_or("outside provider");
    let title = imported.asset.title.clone();
    let mut role_outcome: Option<ActionOutcome> = None;
    if !role_action.is_empty() {
        role_outcome = Some(dispatch_asset(app, studio, &role_action, &imported.asset.id)?);
    }
    let unknown_license = imported.asset.license.eq_ignore_ascii_case("unknown");
    let license_line = if unknown_license {
        format!(" Licence: Unknown. {} did not give a licence, so treat it as unknown, not free.", provider_name)
    } else {
        format!(" Licence: {}.", imported.asset.license)
    };
    let base_summary = if imported.created {
        format!("Downloaded {} from {} into the Asset Library. Author: {}.{}", title, provider_name, imported.asset.author, license_line)
    } else {
        format!("{} from {} is already in the Asset Library. Author: {}.{}", title, provider_name, imported.asset.author, license_line)
    };
    let role_summary = role_outcome.as_ref().map(|role| format!(" {}", role.summary)).unwrap_or_else(|| if role_text.is_empty() { String::new() } else { format!(" {role_text}.") });
    let summary = format!("{base_summary}{role_summary}");
    let mut outputs = Vec::new();
    if imported.created {
        outputs.push(imported.path.clone());
    }
    let mut undo_token: Option<String> = None;
    let mut undoable = false;
    let mut undo_note = String::new();
    if let Some(role) = &role_outcome {
        undo_token = role.undo_token.clone();
        undoable = role.undoable;
        undo_note = role.undo_note.clone();
        if imported.created {
            if let Some(token) = &undo_token {
                let path = undo_dir(app)?.join(format!("{token}.json"));
                let bytes = fs::read(&path).map_err(|_| "XEN could not update the undo record.")?;
                let mut record: UndoRecord = serde_json::from_slice(&bytes).map_err(|_| "XEN could not update the undo record.")?;
                record.ops.insert(0, UndoOp::RemoveExternalAsset { id: imported.asset.id.clone() });
                record.summary = "Undo removes the downloaded asset from the Asset Library and the Studio change this job made.".into();
                fs::write(&path, serde_json::to_vec_pretty(&record).map_err(|_| "XEN could not update the undo record.")?).map_err(|_| "XEN could not update the undo record.".to_string())?;
                undoable = true;
                undo_note = record.summary;
            }
        }
    } else if imported.created {
        let note = "Undo removes the downloaded asset from the Asset Library.";
        undo_token = Some(save_undo(app, vec![UndoOp::RemoveExternalAsset { id: imported.asset.id.clone() }], note)?);
        undoable = true;
        undo_note = note.into();
    } else {
        undo_note = "Already in the Asset Library; nothing new to undo.".into();
    }
    Ok(ActionOutcome { summary, outputs, undo_token, undoable, undo_note })
}

#[tauri::command]
pub(crate) fn external_download(app: AppHandle, result: crate::external_media::ExternalResult) -> Result<ExternalDownloadResult, String> {
    let imported = crate::external_media::download_result(&app, &result)?;
    let provider_name = result.provider_name.clone();
    let unknown = imported.asset.license.eq_ignore_ascii_case("unknown");
    let license_line = if unknown {
        format!(" Licence: Unknown. {} did not give a licence, so treat it as unknown, not free.", provider_name)
    } else {
        format!(" Licence: {}.", imported.asset.license)
    };
    let summary = if imported.created {
        format!("Downloaded {} from {} into the Asset Library. Author: {}.{}", imported.asset.title, provider_name, imported.asset.author, license_line)
    } else {
        format!("{} from {} is already in the Asset Library. Author: {}.{}", imported.asset.title, provider_name, imported.asset.author, license_line)
    };
    let (undoable, undo_note, undo_token) = if imported.created {
        let note = "Undo removes the downloaded asset from the Asset Library.";
        let token = save_undo(&app, vec![UndoOp::RemoveExternalAsset { id: imported.asset.id.clone() }], note)?;
        (true, note.to_string(), Some(token))
    } else {
        (false, "Already in the Asset Library; nothing new to undo.".to_string(), None)
    };
    let outputs = if imported.created { vec![imported.path.clone()] } else { Vec::new() };
    let job_id = assistant::log_action_job(
        &app,
        "external_download",
        "Download to library",
        vec![provider_name, imported.asset.title.clone(), imported.asset.author.clone(), imported.asset.license.clone()],
        outputs,
        "Asset Library · external",
        &summary,
        undoable,
        &undo_note,
        undo_token,
    )?;
    Ok(ExternalDownloadResult { job_id, summary, path: imported.path, created: imported.created, undoable, undo_note, asset: imported.asset })
}

pub(crate) fn dispatch_registry_call(
    app: &AppHandle,
    studio: &Studio,
    action: &str,
    inputs: &BTreeMap<String, String>,
) -> Result<ActionOutcome, String> {
    if action == EXTERNAL_IMPORT {
        return execute_external_import(app, studio, inputs);
    }
    if action == TRANSLATE_DUB {
        let language = inputs.get("language").map(String::as_str).unwrap_or("Spanish");
        let mode = inputs.get("mode").map(String::as_str).unwrap_or("dub");
        return crate::studio::translation::run_translation_action(app, language, mode);
    }
    if action == TOOL_CHECK {
        let filter = inputs.get("tool").map(String::as_str).unwrap_or("all");
        let snapshot = crate::tooling::refresh(app)?;
        let answer = crate::tooling::answer_from(&snapshot, filter)?;
        return Ok(ActionOutcome::plain(answer, Vec::new()));
    }
    if action == POST_PUBLISH {
        let preview = describe_post_publish(
            inputs.get("platform").map(String::as_str).unwrap_or(""),
            inputs.get("title").map(String::as_str),
            inputs.get("description").map(String::as_str),
            inputs.get("tags").map(String::as_str),
        )?;
        return Err(if preview.warning.is_empty() {
            "The platform connector is not built. XEN sent no request.".into()
        } else {
            preview.warning
        });
    }
    if !is_project_asset_action(action) {
        return Err(format!("Unknown asset action \"{action}\"."));
    }
    let spec = registry_spec(action)?;
    let query = inputs.get("assetId").map(|v| v.trim()).unwrap_or("");
    if query.is_empty() {
        return Err(format!(
            "Missing required input \"assetId\" for {}. Next step: type an asset title, id or tag.",
            spec.title
        ));
    }
    match resolve_registry_target(app, query)? {
        RegistryTarget::Asset(asset) => {
            if action == ASSET_SHOW_IN_FOLDER {
                return dispatch_asset(app, studio, ASSET_SHOW_IN_FOLDER, &asset.id);
            }
            let resolved = route_asset_action(action, &asset.kind)?;
            dispatch_asset(app, studio, resolved, &asset.id)
        }
        RegistryTarget::Library(target) => dispatch_library_action(app, studio, action, &target),
    }
}

pub(crate) fn route_asset_action(action: &str, kind: &str) -> Result<&'static str, String> {
    match action {
        ASSET_PREVIEW => Ok(ASSET_PREVIEW),
        ASSET_SAVE_COPY => {
            if kind == "tool" { Err("This library item is a built-in tool, not a file.".into()) } else { Ok(ASSET_SAVE_COPY) }
        }
        ASSET_ADD_TO_PROJECT => match kind {
            "audio" => Ok(ASSET_SEND_MUSIC),
            "image" => Ok(ASSET_SEND_OVERLAY),
            "video" => Ok(ASSET_SEND_CLIP),
            _ => Err("This asset kind cannot be added to a Studio project.".into()),
        },
        ASSET_SEND_MUSIC | ASSET_SEND_SFX => {
            if kind == "audio" { Ok(if action == ASSET_SEND_MUSIC { ASSET_SEND_MUSIC } else { ASSET_SEND_SFX }) }
            else { Err("This asset is not audio.".into()) }
        }
        ASSET_SEND_LOGO | ASSET_SEND_OVERLAY | ASSET_SEND_TITLE_BACKGROUND => {
            if kind == "image" {
                Ok(match action {
                    ASSET_SEND_LOGO => ASSET_SEND_LOGO,
                    ASSET_SEND_OVERLAY => ASSET_SEND_OVERLAY,
                    _ => ASSET_SEND_TITLE_BACKGROUND,
                })
            } else { Err("This asset is not an image.".into()) }
        }
        ASSET_SEND_BACKGROUND | ASSET_SEND_CLIP => {
            if kind == "video" { Ok(if action == ASSET_SEND_BACKGROUND { ASSET_SEND_BACKGROUND } else { ASSET_SEND_CLIP }) }
            else { Err("This asset is not a video.".into()) }
        }
        _ => Err(format!("Unknown asset action \"{action}\".")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_lists_asset_and_assistant_actions_with_metadata() {
        let catalog = action_catalog();
        assert_eq!(catalog.len(), 21);
        let mut ids = std::collections::HashSet::new();
        for spec in &catalog {
            assert!(ids.insert(spec.id.clone()), "duplicate action id {}", spec.id);
            assert!(!spec.title.trim().is_empty());
            assert!(!spec.inputs.is_empty());
            assert!(!spec.outputs.is_empty());
        }
        for id in [ASSET_PREVIEW, ASSET_ADD_TO_PROJECT, ASSET_SEND_MUSIC, ASSET_SEND_SFX, ASSET_SEND_LOGO,
                   ASSET_SEND_OVERLAY, ASSET_SEND_TITLE_BACKGROUND, ASSET_SEND_BACKGROUND, ASSET_SEND_CLIP, ASSET_SAVE_COPY,
                   ASSET_SHOW_IN_FOLDER, POST_PUBLISH, EXTERNAL_IMPORT, TOOL_CHECK, TRANSLATE_DUB,
                   "download", "create_reels", "open_browser", "open_folder", "mcp_call", "publish_facebook"] {
            assert!(ids.contains(id), "missing registry action {id}");
        }
        let music = catalog.iter().find(|spec| spec.id == ASSET_SEND_MUSIC).unwrap();
        assert!(music.can_preview && music.can_undo);
        let preview = catalog.iter().find(|spec| spec.id == ASSET_PREVIEW).unwrap();
        assert!(!preview.can_preview && !preview.can_undo);
    }

    #[test]
    fn dispatcher_routes_actions_only_for_matching_asset_kinds() {
        assert_eq!(route_asset_action(ASSET_ADD_TO_PROJECT, "audio").unwrap(), ASSET_SEND_MUSIC);
        assert_eq!(route_asset_action(ASSET_ADD_TO_PROJECT, "image").unwrap(), ASSET_SEND_OVERLAY);
        assert_eq!(route_asset_action(ASSET_ADD_TO_PROJECT, "video").unwrap(), ASSET_SEND_CLIP);
        assert_eq!(route_asset_action(ASSET_SEND_TITLE_BACKGROUND, "image").unwrap(), ASSET_SEND_TITLE_BACKGROUND);
        assert_eq!(route_asset_action(ASSET_SEND_SFX, "audio").unwrap(), ASSET_SEND_SFX);
        assert_eq!(route_asset_action(ASSET_SEND_BACKGROUND, "video").unwrap(), ASSET_SEND_BACKGROUND);
        assert!(route_asset_action(ASSET_SEND_MUSIC, "image").is_err());
        assert!(route_asset_action(ASSET_SEND_LOGO, "audio").is_err());
        assert!(route_asset_action(ASSET_SEND_CLIP, "image").is_err());
        assert!(route_asset_action(ASSET_SAVE_COPY, "tool").is_err());
        assert!(route_asset_action("missing_action", "audio").is_err());
    }

    #[test]
    fn project_state_defaults_are_stable_for_serde() {
        let state = ProjectState::default();
        let value = serde_json::to_value(&state).unwrap();
        assert_eq!(value["schemaVersion"], 2);
        assert!(value["clips"].as_array().unwrap().is_empty());
        assert!(value["outputs"].as_array().unwrap().is_empty());
        assert!(value["postDrafts"].as_array().unwrap().is_empty());
    }
}

pub(crate) fn dispatch_prepared(
    ctx: &mut RunCtx,
    prepared: &PreparedAction,
    post: Option<&PostDraft>,
) -> Result<ActionOutcome, String> {
    match prepared {
        PreparedAction::Registry { action_id, inputs } => crate::assistant::execute_registry_call(ctx, action_id, inputs),
        PreparedAction::StudioAsset { asset_action, asset_id } => {
            if asset_action == ASSET_SAVE_COPY && !ctx.controls.allow_exports {
                return Err("Exports are disabled for the assistant by the admin.".into());
            }
            let studio = ctx.app.state::<Studio>();
            dispatch_asset(&ctx.app, &studio, asset_action, asset_id)
        }
        PreparedAction::Download { url, mode, folder } => {
            let before = ctx.artifacts.len();
            let summary = assistant::run_download(ctx, url, Some(mode.as_str()), Some(folder.as_str()))?;
            let outputs = ctx.artifacts[before..]
                .iter()
                .filter(|artifact| artifact.kind == "video" || artifact.kind == "audio")
                .map(|artifact| artifact.path.clone())
                .collect();
            Ok(ActionOutcome::plain(summary, outputs))
        }
        PreparedAction::CreateReels { .. } => {
            let (summary, outputs) = assistant::run_prepared_reels(ctx, prepared)?;
            let undoable = !outputs.is_empty();
            Ok(ActionOutcome {
                summary,
                undo_note: if undoable {
                    format!("Undo removes the {} clip file(s) this job made. Other files in the folder stay.", outputs.len())
                } else {
                    "The job failed and made no files, so there is nothing to undo.".into()
                },
                outputs,
                undo_token: None,
                undoable,
            })
        }
        PreparedAction::OpenBrowser { platform, page_url } => {
            assistant::run_open_browser(ctx, platform, page_url.as_deref())
                .map(|summary| ActionOutcome::plain(summary, Vec::new()))
        }
        PreparedAction::OpenFolder { path } => {
            assistant::run_open_folder(ctx, path)
                .map(|summary| ActionOutcome::plain(summary, Vec::new()))
        }
        PreparedAction::McpCall { connector, tool, arguments } => {
            assistant::run_mcp_call(ctx, connector, tool, arguments.as_ref())
                .map(|summary| ActionOutcome::plain(summary, Vec::new()))
        }
        PreparedAction::PublishFacebook { page, create_page } => {
            assistant::run_publish_facebook(ctx, page.as_deref(), *create_page, post)
                .map(|summary| ActionOutcome::plain(summary, Vec::new()))
        }
    }
}
