//! Local tool detection: one snapshot of what is really installed on this PC.
//! Detection never blocks the app; missing tools return a plain line and a fix.

use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};

pub(crate) const TOOL_IDS: [&str; 6] = ["ollama", "piper", "ffmpeg", "ffprobe", "whisper", "yt-dlp"];

#[derive(Default)]
pub(crate) struct ToolCache(Mutex<Option<ToolsSnapshot>>);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ToolView {
    pub id: String,
    pub name: String,
    pub found: bool,
    pub path: String,
    pub version: String,
    /// "bundled", "PATH", "custom" or "none".
    pub source: String,
    pub custom_path_saved: bool,
    pub status: String,
    pub fix: String,
    pub running: Option<bool>,
    pub models: Vec<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ToolsSnapshot {
    pub checked_at_ms: u64,
    pub detection_ms: u64,
    pub total: usize,
    pub found_count: usize,
    pub tools: Vec<ToolView>,
    pub summary: String,
    pub ffmpeg_ready: bool,
    pub ffprobe_ready: bool,
    pub whisper_ready: bool,
    pub piper_ready: bool,
    pub ytdlp_ready: bool,
    pub ollama_running: bool,
    pub ollama_model: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CaptionCleanup {
    pub text: String,
    pub model: String,
    pub engine: String,
    pub used_model: bool,
}

impl ToolsSnapshot {
    pub(crate) fn tool(&self, id: &str) -> Option<&ToolView> {
        self.tools.iter().find(|tool| tool.id == id)
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

fn tool_name(id: &str) -> &'static str {
    match id {
        "ollama" => "Ollama",
        "piper" => "Piper",
        "ffmpeg" => "FFmpeg",
        "ffprobe" => "FFprobe",
        "whisper" => "Whisper",
        "yt-dlp" => "yt-dlp",
        "deno" => "Deno",
        _ => "Tool",
    }
}

fn path_names(id: &str) -> &'static [&'static str] {
    match id {
        "ollama" => &["ollama.exe", "ollama"],
        "piper" => &["piper.exe", "piper"],
        "ffmpeg" => &["ffmpeg.exe", "ffmpeg"],
        "ffprobe" => &["ffprobe.exe", "ffprobe"],
        "whisper" => &["whisper-cli.exe", "whisper-cli", "whisper.exe", "whisper"],
        "yt-dlp" => &["yt-dlp.exe", "yt-dlp"],
        "deno" => &["deno.exe", "deno"],
        _ => &[],
    }
}

fn bundled_names(id: &str) -> &'static [&'static str] {
    match id {
        "ollama" => &["ollama.exe"],
        "piper" => &["piper.exe"],
        "ffmpeg" => &["ffmpeg.exe"],
        "ffprobe" => &["ffprobe.exe"],
        "whisper" => &["whisper-cli.exe", "whisper.exe"],
        "yt-dlp" => &["yt-dlp.exe"],
        "deno" => &["deno.exe"],
        _ => &[],
    }
}

fn default_fix(id: &str) -> String {
    match id {
        "ollama" => "Next step: install Ollama from https://ollama.com, start it, then press Check again.".into(),
        "piper" => "Next step: install Piper, add piper.exe to PATH or set its path in Settings > Tools. Piper is used for translated dubs; install at least two voices for two speakers.".into(),
        "ffmpeg" => "Next step: place ffmpeg.exe in the tools folder beside the app, add it to PATH, or set its path in Settings > Tools.".into(),
        "ffprobe" => "Next step: place ffprobe.exe in the tools folder beside the app, add it to PATH, or set its path in Settings > Tools.".into(),
        "whisper" => "Next step: install whisper.cpp (whisper-cli.exe), add it to PATH, or set its path in Settings > Tools. Bundled tiny.en remains the default.".into(),
        "yt-dlp" => "Next step: place yt-dlp.exe in the tools folder beside the app, add it to PATH, or set its path in Settings > Tools. URL import in Tube is unavailable until then.".into(),
        _ => "Next step: install the tool or set its path in Settings > Tools.".into(),
    }
}

pub(crate) fn custom_path_key(id: &str) -> String {
    format!("tool-path-{id}")
}

fn custom_paths() -> &'static Mutex<HashMap<String, String>> {
    static PATHS: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    PATHS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn set_custom_global(map: HashMap<String, String>) {
    if let Ok(mut guard) = custom_paths().lock() {
        *guard = map;
    }
}

fn custom_global(id: &str) -> Option<String> {
    custom_paths()
        .lock()
        .ok()
        .and_then(|guard| guard.get(id).cloned())
        .filter(|value| !value.trim().is_empty())
}

fn read_custom_paths(app: &AppHandle) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for id in TOOL_IDS {
        if let Some(value) = crate::assistant::app_secret_get(app, &custom_path_key(id)) {
            let value = value.trim().to_string();
            if !value.is_empty() {
                map.insert(id.to_string(), value);
            }
        }
    }
    map
}

/// Load saved custom paths at startup so the media engine can use them too.
pub(crate) fn prime(app: &AppHandle) {
    set_custom_global(read_custom_paths(app));
}

fn bundled_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("tools"));
        }
    }
    if (cfg!(debug_assertions) && !cfg!(feature = "installed")) || cfg!(test) {
        dirs.push(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("tools"),
        );
    }
    dirs
}

fn path_dirs() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|value| std::env::split_paths(&value).collect())
        .unwrap_or_default()
}

fn probe_output(path: &Path, args: &[&str]) -> Option<String> {
    let mut command = Command::new(path);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().ok()?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    let text = text.trim().to_string();
    if text.is_empty() {
        return None;
    }
    Some(text.chars().take(16_000).collect())
}

fn token_after_version(line: &str) -> String {
    let lower = line.to_lowercase();
    let Some(index) = lower.find("version") else {
        return String::new();
    };
    let rest = line[index + "version".len()..]
        .trim_start_matches(|c: char| c == ':' || c.is_whitespace())
        .trim_start_matches("is ")
        .trim_start_matches("is:");
    rest.split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(|c: char| matches!(c, ',' | ';' | ')' | '('))
        .chars()
        .take(80)
        .collect()
}

/// Parse the version string from the tool's own output.
pub(crate) fn parse_version(id: &str, output: &str) -> (String, bool) {
    let first = output.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("");
    match id {
        "ffmpeg" | "ffprobe" => {
            let expected = if id == "ffmpeg" { "ffmpeg version" } else { "ffprobe version" };
            let valid = output.to_lowercase().contains(expected);
            (if valid { token_after_version(first) } else { String::new() }, valid)
        }
        "ollama" => {
            let valid = output.to_lowercase().contains("ollama");
            let line = output
                .lines()
                .find(|line| line.to_lowercase().contains("version"))
                .unwrap_or(first);
            (if valid { token_after_version(line) } else { String::new() }, valid)
        }
        "yt-dlp" => {
            let version = first.trim();
            let valid = output.to_lowercase().contains("yt-dlp")
                || (!version.is_empty()
                    && version.len() <= 64
                    && version.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
                    && version.chars().any(|c| c.is_ascii_digit()));
            (if valid { version.chars().take(80).collect() } else { String::new() }, valid)
        }
        "piper" => {
            let lower = output.to_lowercase();
            let valid = lower.contains("piper") || lower.contains("usage:");
            let version = first
                .strip_prefix("piper ")
                .and_then(|rest| rest.split_whitespace().next())
                .filter(|token| token.chars().next().is_some_and(|c| c.is_ascii_digit()))
                .unwrap_or("")
                .chars()
                .take(40)
                .collect::<String>();
            (version, valid)
        }
        "whisper" => {
            let lower = output.to_lowercase();
            let valid = lower.contains("whisper") && (lower.contains("usage") || lower.contains("whisper.cpp") || lower.contains("whisper-cli") || lower.contains("main:"));
            let line = output
                .lines()
                .find(|line| line.to_lowercase().contains("version"))
                .unwrap_or("");
            (if valid && !line.is_empty() { token_after_version(line) } else { String::new() }, valid)
        }
        _ => (String::new(), false),
    }
}

fn probe_args(id: &str) -> &'static [&'static str] {
    match id {
        "ffmpeg" | "ffprobe" => &["-version"],
        "ollama" => &["--version"],
        "yt-dlp" => &["--version"],
        "piper" => &["--version"],
        "whisper" => &["--help"],
        _ => &[],
    }
}

struct Probe {
    version: String,
    valid: bool,
}

fn probe_tool(id: &str, path: &Path) -> Probe {
    let Some(output) = probe_output(path, probe_args(id)) else {
        return Probe { version: String::new(), valid: false };
    };
    let (version, valid) = parse_version(id, &output);
    Probe { version, valid }
}

fn find_candidate(_id: &str, dirs: &[PathBuf], names: &[&str]) -> Option<PathBuf> {
    for dir in dirs {
        for name in names {
            let path = dir.join(name);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

fn auto_tool(id: &str, root_dirs: &[PathBuf], env_dirs: &[PathBuf]) -> (Option<PathBuf>, String) {
    if let Some(path) = find_candidate(id, root_dirs, bundled_names(id)) {
        // A bundled binary is preferred, but it must answer as the expected tool.
        if probe_tool(id, &path).valid {
            return (Some(path), "bundled".into());
        }
    }
    if let Some(path) = find_candidate(id, env_dirs, path_names(id)) {
        if probe_tool(id, &path).valid {
            return (Some(path), "PATH".into());
        }
    }
    (None, "none".into())
}

fn probe_ollama_running() -> (bool, Vec<String>) {
    let client = match reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .timeout(Duration::from_millis(1500))
        .build()
    {
        Ok(client) => client,
        Err(_) => return (false, Vec::new()),
    };
    let Ok(response) = client.get("http://127.0.0.1:11434/api/tags").send() else {
        return (false, Vec::new());
    };
    if !response.status().is_success() {
        return (false, Vec::new());
    }
    let Ok(body) = response.text() else {
        return (false, Vec::new());
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&body) else {
        return (true, Vec::new());
    };
    let mut models = Vec::new();
    if let Some(items) = value.get("models").and_then(serde_json::Value::as_array) {
        for item in items {
            let name = item
                .get("name")
                .or_else(|| item.get("model"))
                .and_then(serde_json::Value::as_str)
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
    (true, models)
}

fn detect_one(
    id: &str,
    custom: Option<&str>,
    root_dirs: &[PathBuf],
    env_dirs: &[PathBuf],
) -> ToolView {
    let name = tool_name(id).to_string();
    let custom_saved = custom.is_some();
    let resolved: Result<(PathBuf, String), String> = if let Some(raw) = custom {
        let clean = raw.trim().trim_matches('"');
        let path = PathBuf::from(clean);
        if !path.is_file() {
            Err(format!(
                "Saved custom path for {name} is wrong: {clean} was not found."
            ))
        } else {
            let probe = probe_tool(id, &path);
            if !probe.valid {
                Err(format!(
                    "Saved custom path for {name} is wrong: {clean} did not answer as {name}."
                ))
            } else {
                Ok((path, "custom".into()))
            }
        }
    } else {
        match auto_tool(id, root_dirs, env_dirs) {
            (Some(path), source) => Ok((path, source)),
            (None, _) => Err(format!(
                "{name} was not found in the app tools folder, PATH or a custom path."
            )),
        }
    };

    let (path, source, version, status, fix, running, models) = match resolved {
        Err(message) => {
            let fix = default_fix(id);
            (String::new(), if custom_saved { "custom".into() } else { "none".into() }, String::new(), message, fix, None, Vec::new())
        }
        Ok((path, source)) => {
            let probe = probe_tool(id, &path);
            let version = if probe.version.is_empty() {
                "not reported by the tool".to_string()
            } else {
                probe.version
            };
            let shown = path.to_string_lossy().into_owned();
            let base = if version == "not reported by the tool" {
                format!("{name} is present at {shown} ({source}); the tool did not print a version.")
            } else {
                format!("{name} {version} is present at {shown} ({source}).")
            };
            let mut fix = String::new();
            let mut running = None;
            let mut models = Vec::new();
            let status = match id {
                "ollama" => {
                    let (is_running, found_models) = probe_ollama_running();
                    running = Some(is_running);
                    models = found_models;
                    if !is_running {
                        fix = "Next step: open Ollama, then press Check again.".into();
                        format!("{base} Its local server is not running.")
                    } else if models.is_empty() {
                        fix = "Next step: run: ollama pull llama3.2".into();
                        format!("{base} The local server is running, but no models are installed yet.")
                    } else {
                        format!(
                            "{base} The local server is running with {} model(s): {}. XEN uses {} for Assistant wording and caption cleanup.",
                            models.len(),
                            models.join(", "),
                            models[0]
                        )
                    }
                }
                "piper" => {
                    format!("{base} Piper is used for translated dubs (pitch-matched voices); install at least two voices for two speakers.")
                }
                "whisper" => {
                    format!("{base} XEN uses it when bundled tiny.en cannot cover the audio; bundled tiny.en stays the default.")
                }
                "yt-dlp" => {
                    format!("{base} URL import in Tube is available and uses this version.")
                }
                _ => base,
            };
            (shown, source, version, status, fix, running, models)
        }
    };
    ToolView {
        id: id.to_string(),
        name,
        found: !path.is_empty(),
        path,
        version,
        source,
        custom_path_saved: custom_saved,
        status,
        fix,
        running,
        models,
    }
}

fn detect_with(
    custom: &HashMap<String, String>,
    root_dirs: &[PathBuf],
    env_dirs: &[PathBuf],
) -> ToolsSnapshot {
    let started = Instant::now();
    let tools: Vec<ToolView> = TOOL_IDS
        .iter()
        .map(|id| detect_one(id, custom.get(*id).map(String::as_str), root_dirs, env_dirs))
        .collect();
    let detection_ms = started.elapsed().as_millis() as u64;
    let total = tools.len();
    let found_count = tools.iter().filter(|tool| tool.found).count();
    let found: Vec<String> = tools
        .iter()
        .filter(|tool| tool.found)
        .map(|tool| {
            if tool.version == "not reported by the tool" || tool.version.is_empty() {
                format!("{} (present)", tool.name)
            } else {
                format!("{} {}", tool.name, tool.version)
            }
        })
        .collect();
    let missing: Vec<String> = tools
        .iter()
        .filter(|tool| !tool.found)
        .map(|tool| tool.name.clone())
        .collect();
    let summary = format!(
        "{} of {} local tools detected in {} ms: {}. Missing: {}.",
        found_count,
        total,
        detection_ms,
        if found.is_empty() { "none".into() } else { found.join(", ") },
        if missing.is_empty() { "none".into() } else { missing.join(", ") }
    );
    let ffmpeg_ready = tools.iter().any(|tool| tool.id == "ffmpeg" && tool.found);
    let ffprobe_ready = tools.iter().any(|tool| tool.id == "ffprobe" && tool.found);
    let whisper_ready = tools.iter().any(|tool| tool.id == "whisper" && tool.found);
    let piper_ready = tools.iter().any(|tool| tool.id == "piper" && tool.found);
    let ytdlp_ready = tools.iter().any(|tool| tool.id == "yt-dlp" && tool.found);
    let ollama = tools.iter().find(|tool| tool.id == "ollama");
    let ollama_running = ollama.and_then(|tool| tool.running).unwrap_or(false);
    let ollama_model = ollama.and_then(|tool| tool.models.first().cloned()).unwrap_or_default();
    ToolsSnapshot {
        checked_at_ms: now_ms(),
        detection_ms,
        total,
        found_count,
        tools,
        summary,
        ffmpeg_ready,
        ffprobe_ready,
        whisper_ready,
        piper_ready,
        ytdlp_ready,
        ollama_running,
        ollama_model,
    }
}

/// Run a fresh detection using saved custom paths from the DPAPI store.
pub(crate) fn refresh(app: &AppHandle) -> Result<ToolsSnapshot, String> {
    let custom = read_custom_paths(app);
    set_custom_global(custom.clone());
    let snapshot = detect_with(&custom, &bundled_dirs(), &path_dirs());
    if let Ok(mut cache) = app.state::<ToolCache>().0.lock() {
        *cache = Some(snapshot.clone());
    }
    Ok(snapshot)
}

/// Read the cached snapshot, detecting once when no snapshot exists yet.
pub(crate) fn cached(app: &AppHandle) -> Result<ToolsSnapshot, String> {
    if let Ok(cache) = app.state::<ToolCache>().0.lock() {
        if let Some(snapshot) = cache.as_ref() {
            return Ok(snapshot.clone());
        }
    }
    refresh(app)
}

/// Resolve one tool for the media engine. A saved but wrong custom path blocks
/// auto fallback so the app never silently runs a different binary than Settings says.
pub(crate) fn resolve_engine_tool(id: &str) -> Option<PathBuf> {
    if let Some(raw) = custom_global(id) {
        let path = PathBuf::from(raw.trim().trim_matches('"'));
        return path.is_file().then_some(path);
    }
    let roots = bundled_dirs();
    if let Some(path) = find_candidate(id, &roots, bundled_names(id)) {
        return Some(path);
    }
    find_candidate(id, &path_dirs(), path_names(id))
}

pub(crate) fn missing_engine_error(id: &str) -> String {
    format!("{} was not found. {}", tool_name(id), default_fix(id))
}

/// Resolve Whisper model file beside a local whisper.cpp binary when one exists.
pub(crate) fn whisper_model_for(binary: &Path) -> Option<PathBuf> {
    let parent = binary.parent()?;
    let mut dirs = vec![parent.to_path_buf(), parent.join("models")];
    if let Some(grand) = parent.parent() {
        dirs.push(grand.join("models"));
    }
    for dir in dirs {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|value| value.to_str()) else { continue };
            let lower = name.to_lowercase();
            if path.is_file() && lower.ends_with(".bin") && lower.starts_with("ggml-") {
                return Some(path);
            }
        }
    }
    None
}

fn filter_tool<'a>(snapshot: &'a ToolsSnapshot, filter: &str) -> Result<Option<&'a ToolView>, String> {
    let value = filter.trim().to_lowercase();
    if value.is_empty() || value == "all" || value == "any" {
        return Ok(None);
    }
    let wanted = match value.as_str() {
        "whisper.cpp" | "whisper-cli" | "whisper cpp" => "whisper",
        "ffmpeg.exe" => "ffmpeg",
        "ffprobe.exe" => "ffprobe",
        "ytdlp" | "yt dlp" | "yt-dlp.exe" => "yt-dlp",
        "ollama.exe" => "ollama",
        "piper.exe" => "piper",
        other => other,
    };
    snapshot
        .tool(wanted)
        .map(Some)
        .ok_or_else(|| format!("Unknown tool \"{filter}\". Choose ollama, piper, ffmpeg, ffprobe, whisper or yt-dlp."))
}

/// Plain answer built only from the snapshot.
pub(crate) fn answer_from(snapshot: &ToolsSnapshot, filter: &str) -> Result<String, String> {
    let line = |tool: &ToolView| {
        let mut text = format!("- {}: {}", tool.name, tool.status);
        if !tool.fix.is_empty() {
            text.push(' ');
            text.push_str(&tool.fix);
        }
        text
    };
    if let Some(tool) = filter_tool(snapshot, filter)? {
        return Ok(format!(
            "{} ({} of {} tools detected, checked in {} ms)\n{}",
            if tool.found { "Ready" } else { "Not available" },
            snapshot.found_count,
            snapshot.total,
            snapshot.detection_ms,
            line(tool)
        ));
    }
    let mut lines = vec![format!(
        "Local tools on this PC: {} of {} detected in {} ms.",
        snapshot.found_count, snapshot.total, snapshot.detection_ms
    )];
    for tool in &snapshot.tools {
        lines.push(line(tool));
    }
    if snapshot.found_count == snapshot.total {
        lines.push("All listed tools are present.".into());
    }
    Ok(lines.join("\n"))
}

/// Stop an export before the job starts when FFmpeg is missing.
pub(crate) fn require_ffmpeg(app: &AppHandle) -> Result<ToolsSnapshot, String> {
    let snapshot = refresh(app)?;
    if snapshot.ffmpeg_ready {
        return Ok(snapshot);
    }
    let tool = snapshot.tool("ffmpeg");
    let detail = tool
        .map(|tool| if tool.fix.is_empty() { tool.status.clone() } else { format!("{} {}", tool.status, tool.fix) })
        .unwrap_or_else(|| default_fix("ffmpeg"));
    Err(format!("Export stopped before the job started. {detail}"))
}

pub(crate) fn answer(app: &AppHandle, filter: &str) -> Result<String, String> {
    let snapshot = refresh(app)?;
    answer_from(&snapshot, filter)
}

#[tauri::command]
pub(crate) fn tools_snapshot(app: AppHandle) -> Result<ToolsSnapshot, String> {
    cached(&app)
}

#[tauri::command]
pub(crate) fn tools_refresh(app: AppHandle) -> Result<ToolsSnapshot, String> {
    refresh(&app)
}

#[tauri::command]
pub(crate) fn tools_set_path(
    app: AppHandle,
    tool: String,
    path: String,
) -> Result<ToolsSnapshot, String> {
    let id = tool.trim().to_lowercase();
    if !TOOL_IDS.contains(&id.as_str()) {
        return Err("Choose one of the listed tools: ollama, piper, ffmpeg, ffprobe, whisper or yt-dlp.".into());
    }
    let clean = path.trim().trim_matches('"').to_string();
    if clean.is_empty() {
        return Err("Type the full path to the tool binary, for example C:\\Tools\\ffmpeg.exe.".into());
    }
    if clean.chars().count() > 500 || clean.chars().any(char::is_control) {
        return Err("Use a path of 500 characters or fewer with no control characters.".into());
    }
    crate::assistant::app_secret_set(&app, &custom_path_key(&id), Some(&clean))?;
    if let Ok(mut guard) = custom_paths().lock() {
        guard.insert(id.clone(), clean);
    }
    crate::admin::audit(
        &app,
        "Tools",
        "custom tool path saved",
        &format!("Custom path for {} saved in Windows DPAPI storage.", tool_name(&id)),
    );
    refresh(&app)
}

#[tauri::command]
pub(crate) fn tools_clear_path(app: AppHandle, tool: String) -> Result<ToolsSnapshot, String> {
    let id = tool.trim().to_lowercase();
    if !TOOL_IDS.contains(&id.as_str()) {
        return Err("Choose one of the listed tools: ollama, piper, ffmpeg, ffprobe, whisper or yt-dlp.".into());
    }
    crate::assistant::app_secret_set(&app, &custom_path_key(&id), None)?;
    if let Ok(mut guard) = custom_paths().lock() {
        guard.remove(&id);
    }
    crate::admin::audit(
        &app,
        "Tools",
        "custom tool path removed",
        &format!("Custom path for {} removed from Windows DPAPI storage.", tool_name(&id)),
    );
    refresh(&app)
}

/// Clean up caption or transcript text with the running local Ollama model.
/// Without Ollama the text is returned unchanged and the caller keeps its old path.
#[tauri::command]
pub(crate) fn caption_cleanup(app: AppHandle, text: String) -> Result<CaptionCleanup, String> {
    let original = text.clone();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("There is no caption text to clean up.".into());
    }
    if trimmed.chars().count() > 8000 {
        return Err("Keep caption text to 8000 characters or fewer for local model clean-up.".into());
    }
    let snapshot = refresh(&app)?;
    let model = if snapshot.ollama_running { snapshot.ollama_model.clone() } else { String::new() };
    if model.is_empty() {
        return Ok(CaptionCleanup {
            text: original,
            model: String::new(),
            engine: "none".into(),
            used_model: false,
        });
    }
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|_| "The local model client could not start.".to_string())?;
    let body = serde_json::json!({
        "model": model,
        "stream": false,
        "options": { "temperature": 0.1 },
        "messages": [
            { "role": "system", "content": "Clean up this caption text. Fix spelling, punctuation and filler words, keep the speaker's meaning and language, and keep line breaks short. Return only the cleaned text with no notes." },
            { "role": "user", "content": trimmed }
        ]
    });
    let response = client
        .post("http://127.0.0.1:11434/api/chat")
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(serde_json::to_vec(&body).map_err(|_| "The local model request could not be encoded.".to_string())?)
        .send()
        .map_err(|error| format!("Ollama could not be reached. Open Ollama and try again. {error}"))?;
    if !response.status().is_success() {
        return Err(format!("Ollama returned HTTP {}. Check that the model is installed and running.", response.status().as_u16()));
    }
    let body = response
        .text()
        .map_err(|_| "Ollama sent an unexpected reply.".to_string())?;
    let reply: serde_json::Value = serde_json::from_str(&body)
        .map_err(|_| "Ollama sent an unexpected reply.".to_string())?;
    if let Some(error) = reply.get("error").and_then(serde_json::Value::as_str) {
        return Err(format!("Ollama returned an error: {}", error.chars().take(240).collect::<String>()));
    }
    let cleaned = reply
        .pointer("/message/content")
        .and_then(serde_json::Value::as_str)
        .map(|value| value.trim().trim_matches('"').trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or("Ollama returned no cleaned caption text.")?;
    let cleaned: String = cleaned.chars().take(8000).collect();
    Ok(CaptionCleanup {
        text: cleaned,
        model: model.clone(),
        engine: format!("Ollama · {model}"),
        used_model: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_versions_from_tool_output() {
        let (ffmpeg, ok) = parse_version(
            "ffmpeg",
            "ffmpeg version N-128970-g11337618b2-20261116 Copyright (c) 2000-2026 the FFmpeg developers\r\nbuilt with clang",
        );
        assert!(ok);
        assert_eq!(ffmpeg, "N-128970-g11337618b2-20261116");
        let (ffprobe, ok) = parse_version("ffprobe", "ffprobe version 7.1.1 Copyright");
        assert!(ok);
        assert_eq!(ffprobe, "7.1.1");
        let (ollama, ok) = parse_version("ollama", "ollama version is 0.40.26");
        assert!(ok);
        assert_eq!(ollama, "0.40.26");
        let (ytdlp, ok) = parse_version("yt-dlp", "2026.12.12\n");
        assert!(ok);
        assert_eq!(ytdlp, "2026.12.12");
        let (_, ok) = parse_version("ffmpeg", "usage: notepad");
        assert!(!ok);
    }

    #[test]
    fn bad_custom_path_is_plain_and_does_not_block_others() {
        let mut custom = HashMap::new();
        custom.insert("piper".into(), "C:\\XEN Missing\\piper.exe".into());
        let root = tempfile::tempdir().unwrap();
        let env = tempfile::tempdir().unwrap();
        let snapshot = detect_with(&custom, &[root.path().to_path_buf()], &[env.path().to_path_buf()]);
        let piper = snapshot.tool("piper").unwrap();
        assert!(!piper.found);
        assert!(piper.custom_path_saved);
        assert_eq!(piper.source, "custom");
        assert!(piper.status.contains("Saved custom path for Piper is wrong"));
        assert!(piper.status.contains("was not found"));
        assert!(piper.fix.starts_with("Next step:"));
        assert_eq!(snapshot.total, 6);
        let answer = answer_from(&snapshot, "piper").unwrap();
        assert!(answer.contains("Not available"));
        assert!(answer.contains("Saved custom path for Piper is wrong"));
    }

    #[test]
    fn answer_filters_one_tool_and_lists_all() {
        let root = tempfile::tempdir().unwrap();
        let env = tempfile::tempdir().unwrap();
        let snapshot = detect_with(&HashMap::new(), &[root.path().to_path_buf()], &[env.path().to_path_buf()]);
        let all = answer_from(&snapshot, "all").unwrap();
        assert!(all.contains("0 of 6 detected"));
        assert!(all.contains("- Ollama:"));
        assert!(all.contains("- Piper:"));
        assert!(all.contains("- FFmpeg:"));
        assert!(all.contains("- FFprobe:"));
        assert!(all.contains("- Whisper:"));
        assert!(all.contains("- yt-dlp:"));
        let ffmpeg = answer_from(&snapshot, "ffmpeg").unwrap();
        assert!(ffmpeg.contains("FFmpeg"));
        assert!(!ffmpeg.contains("Piper"));
        assert!(answer_from(&snapshot, "unknown-tool").is_err());
    }

    #[test]
    fn piper_status_never_claims_speech_works() {
        let root = tempfile::tempdir().unwrap();
        let env = tempfile::tempdir().unwrap();
        let snapshot = detect_with(&HashMap::new(), &[root.path().to_path_buf()], &[env.path().to_path_buf()]);
        let piper = snapshot.tool("piper").unwrap();
        let combined = format!("{} {}", piper.status, piper.fix);
        assert!(combined.contains("Piper is used for translated dubs"));
        assert!(!combined.to_lowercase().contains("speech works"));
    }

    #[test]
    fn snapshot_is_camel_case_for_the_ui() {
        let root = tempfile::tempdir().unwrap();
        let env = tempfile::tempdir().unwrap();
        let snapshot = detect_with(&HashMap::new(), &[root.path().to_path_buf()], &[env.path().to_path_buf()]);
        let value = serde_json::to_value(&snapshot).unwrap();
        assert!(value.get("foundCount").is_some());
        assert!(value.get("detectionMs").is_some());
        assert!(value.get("ffmpegReady").is_some());
        assert!(value["tools"][0].get("customPathSaved").is_some());
    }
}
