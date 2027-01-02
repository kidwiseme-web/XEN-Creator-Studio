#![cfg_attr(not(test), windows_subsystem = "windows")]

mod engine;
mod network;
mod guardian;
mod identity;
mod admin;
mod assistant;
mod studio_actions;
mod browser;
mod asset_library;
mod legal;
mod process;
mod queue_store;
mod studio;
mod tube;
mod external_media;
mod tooling;
mod capabilities;
mod studio_menu;

use engine::{Media, Mode, Progress, Tools};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    os::windows::fs::MetadataExt,
    path::{Component, Path, PathBuf, Prefix},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{ipc::Channel, AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: String,
    title: String,
    path: PathBuf,
    duration: f64,
    container: String,
    completed_at: u64,
    #[serde(default)]
    size: Option<u64>,
}

impl Entry {
    fn from_verified(id: Uuid, verified: &engine::Verified) -> Self {
        Self {
            id: id.to_string(),
            title: verified.title.clone(),
            path: verified.path.clone(),
            duration: verified.duration,
            container: verified.container.clone(),
            size: Some(verified.size),
            completed_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        }
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    folder: Option<PathBuf>,
    history: Vec<Entry>,
    #[serde(default)]
    queue: Vec<queue_store::Job>,
    #[serde(default)]
    recovery: Option<queue_store::Recovery>,
    #[serde(default)]
    cookies: Option<PathBuf>,
    #[serde(default)]
    smart_reframe: bool,
}

#[derive(Serialize)]
struct Snapshot {
    folder: PathBuf,
    history: Vec<Entry>,
    warning: Option<String>,
    queue: Vec<queue_store::Job>,
}

#[derive(Serialize)]
struct Completed {
    entry: Entry,
    warning: Option<String>,
}

struct AppState {
    settings_file: PathBuf,
    default_folder: PathBuf,
    settings: Mutex<Settings>,
    active: Arc<Mutex<Option<ActiveOperation>>>,
    load_warning: Option<String>,
    shutdown: Arc<AtomicBool>,
    workers: Arc<AtomicUsize>,
}

struct ActiveOperation {
    id: Option<String>,
    cancelled: Arc<AtomicBool>,
}

struct OperationGuard {
    active: Arc<Mutex<Option<ActiveOperation>>>,
    cancelled: Arc<AtomicBool>,
}

impl Drop for OperationGuard {
    fn drop(&mut self) {
        if let Ok(mut active) = self.active.lock() {
            *active = None;
        }
    }
}

struct Worker(Arc<AtomicUsize>);

impl Drop for Worker {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl AppState {
    pub(crate) fn begin_work(&self) -> Result<Worker, String> {
        self.workers.fetch_add(1, Ordering::SeqCst);
        let worker = Worker(Arc::clone(&self.workers));
        if self.shutdown.load(Ordering::SeqCst) {
            return Err("XEN is closing.".into());
        }
        Ok(worker)
    }

    fn begin_operation(&self, id: Option<String>) -> Result<(Worker, OperationGuard), String> {
        let worker = self.begin_work()?;
        let mut active = self
            .active
            .lock()
            .map_err(|_| "Download state is unavailable.")?;
        if self.shutdown.load(Ordering::SeqCst) {
            return Err("XEN is closing.".into());
        }
        if active.is_some() {
            return Err("Another media operation is already in progress.".into());
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        *active = Some(ActiveOperation {
            id,
            cancelled: Arc::clone(&cancelled),
        });
        Ok((
            worker,
            OperationGuard {
                active: Arc::clone(&self.active),
                cancelled,
            },
        ))
    }

    fn save(&self, settings: &Settings) -> Result<(), String> {
        let parent = self
            .settings_file
            .parent()
            .ok_or("Could not find the app data folder.")?;
        fn save_error(action: &str, error: impl std::fmt::Display) -> String {
            format!("Could not save local settings. {action}: {error}")
        }
        fs::create_dir_all(parent).map_err(|error| save_error("Open app-data directory", error))?;
        let mut file = tempfile::NamedTempFile::new_in(parent)
            .map_err(|error| save_error("Create temporary settings file", error))?;
        serde_json::to_writer(&mut file, settings)
            .map_err(|error| save_error("Write temporary settings file", error))?;
        file.flush()
            .and_then(|_| file.as_file().sync_all())
            .map_err(|error| save_error("Flush temporary settings file", error))?;
        #[cfg(test)]
        queue_store::intent_write_checkpoint(settings);
        let temporary = file.into_temp_path();
        retry_metadata_replace(|| engine::atomic_move(&temporary, &self.settings_file, true))
            .map_err(|error| save_error("Replace settings file", error))
    }

    fn folder(&self) -> Result<PathBuf, String> {
        let settings = self
            .settings
            .lock()
            .map_err(|_| "Local settings are unavailable.")?;
        Ok(settings
            .folder
            .as_ref()
            .unwrap_or(&self.default_folder)
            .clone())
    }

    pub(crate) fn smart_reframe(&self) -> bool {
        self.settings
            .lock()
            .map(|settings| settings.smart_reframe)
            .unwrap_or(false)
    }

    pub(crate) fn set_smart_reframe(&self, enabled: bool) -> Result<(), String> {
        let mut settings = self
            .settings
            .lock()
            .map_err(|_| "Local settings are unavailable.")?;
        if settings.smart_reframe == enabled {
            return Ok(());
        }
        let mut next = settings.clone();
        next.smart_reframe = enabled;
        self.save(&next)?;
        *settings = next;
        Ok(())
    }

    pub(crate) fn cookies(&self) -> Option<PathBuf> {
        self.settings
            .lock()
            .ok()
            .and_then(|settings| settings.cookies.clone())
    }
}

/// Retry a same-directory metadata replacement if a Windows handle briefly blocks it.
fn retry_metadata_replace(mut replace: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    use windows_sys::Win32::Foundation::{
        ERROR_ACCESS_DENIED, ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION,
    };

    for delay in [10, 20, 40, 80, 160] {
        match replace() {
            Err(error)
                if error.raw_os_error().is_some_and(|code| {
                    matches!(
                        code as u32,
                        ERROR_ACCESS_DENIED | ERROR_LOCK_VIOLATION | ERROR_SHARING_VIOLATION
                    )
                }) =>
            {
                std::thread::sleep(Duration::from_millis(delay))
            }
            result => return result,
        }
    }
    replace()
}

#[cfg(test)]
#[test]
fn metadata_replacement_retries_a_real_open_target() {
    use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt};
    use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("next.json");
    let destination = directory.path().join("settings.json");
    fs::write(&source, b"new").unwrap();
    fs::write(&destination, b"old").unwrap();
    let mut reader = Some(
        OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&destination)
            .unwrap(),
    );
    let mut attempts = 0;
    retry_metadata_replace(|| {
        attempts += 1;
        let result = engine::atomic_move(&source, &destination, true);
        if attempts == 1 {
            assert!(result.is_err());
            assert_eq!(fs::read(&destination).unwrap(), b"old");
            drop(reader.take());
        }
        result
    })
    .unwrap();
    assert_eq!(attempts, 2);
    assert_eq!(fs::read(&destination).unwrap(), b"new");
    assert!(!source.exists());
}

#[tauri::command]
fn snapshot(state: State<AppState>) -> Result<Snapshot, String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    Ok(Snapshot {
        folder: settings
            .folder
            .as_ref()
            .unwrap_or(&state.default_folder)
            .clone(),
        history: settings.history.clone(),
        warning: state.load_warning.clone(),
        queue: settings.queue.clone(),
    })
}

#[tauri::command]
fn save_queue(mut jobs: Vec<queue_store::Job>, state: State<AppState>) -> Result<(), String> {
    queue_store::validate(&mut jobs)?;
    let mut settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    jobs.retain(|job| !settings.history.iter().any(|entry| entry.id == job.id));
    let mut next = settings.clone();
    next.queue = jobs;
    state.save(&next)?;
    *settings = next;
    Ok(())
}

#[tauri::command]
fn smart_reframe_get(state: State<AppState>) -> Result<bool, String> {
    Ok(state.smart_reframe())
}

#[tauri::command]
fn smart_reframe_set(enabled: bool, state: State<AppState>) -> Result<bool, String> {
    state.set_smart_reframe(enabled)?;
    Ok(enabled)
}

#[tauri::command]
fn set_folder(folder: PathBuf, state: State<AppState>) -> Result<PathBuf, String> {
    if !is_normal_windows_path(&folder) || !folder.is_dir() {
        return Err("Choose an existing download folder.".into());
    }
    let mut settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    let mut next = settings.clone();
    next.folder = Some(folder.clone());
    state.save(&next)?;
    *settings = next;
    Ok(folder)
}

#[tauri::command]
fn cookies_file(state: State<AppState>) -> Result<Option<PathBuf>, String> {
    Ok(state.cookies())
}

fn validate_cookies_file(path: &Path) -> Result<PathBuf, String> {
    if !is_normal_windows_path(path) || !path.is_file() {
        return Err("Choose an existing cookies text file.".into());
    }
    let metadata = fs::metadata(path).map_err(|_| "The cookies file could not be read.")?;
    if metadata.len() == 0 || metadata.len() > 512 * 1024 {
        return Err("The cookies file must be between 1 byte and 512 KB.".into());
    }
    let bytes = fs::read(path).map_err(|_| "The cookies file could not be read.")?;
    if !bytes.contains(&b'\t') {
        return Err(
            "This does not look like a Netscape cookies.txt file. Export cookies as a .txt file and try again."
                .into(),
        );
    }
    Ok(dunce::simplified(path).to_path_buf())
}

#[tauri::command]
fn set_cookies_file(path: Option<PathBuf>, state: State<AppState>) -> Result<Option<PathBuf>, String> {
    let next = match path {
        Some(path) => Some(validate_cookies_file(&path)?),
        None => None,
    };
    let mut settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    let mut updated = settings.clone();
    updated.cookies = next.clone();
    state.save(&updated)?;
    *settings = updated;
    Ok(next)
}

#[tauri::command]
async fn analyze(
    url: String,
    operation_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Media, String> {
    engine::validate_url(&url)?;
    let cookies = state.cookies();
    let (worker, operation) = state.begin_operation(operation_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        engine::analyze(
            &Tools::detect()?.with_cookies(cookies),
            &url,
            &operation.cancelled,
        )
    })
    .await
    .map_err(|e| format!("Could not analyze the link. {e}"))?
}

#[tauri::command]
async fn preview_playlist(
    url: String,
    operation_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<engine::Playlist, String> {
    let cookies = state.cookies();
    let (worker, operation) = state.begin_operation(operation_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        engine::preview_playlist(
            &Tools::detect()?.with_cookies(cookies),
            &url,
            &operation.cancelled,
        )
    })
    .await
    .map_err(|error| format!("Could not preview the playlist. {error}"))?
}

#[tauri::command]
async fn download(
    url: String,
    mode: Mode,
    height: Option<u32>,
    progress: Channel<Progress>,
    operation_id: Option<String>,
    destination: Option<PathBuf>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Completed, String> {
    engine::validate_url(&url)?;
    let folder = match destination {
        Some(folder) => folder,
        None => state.folder()?,
    };
    let id = operation_id
        .as_deref()
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| "The job identifier is invalid.")?
        .unwrap_or_else(Uuid::new_v4);
    let (worker, operation) = state.begin_operation(operation_id)?;

    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        let state = app.state::<AppState>();
        queue_store::ensure_ready(&state)?;
        let cookies = state.cookies();
        let result = (|| {
            engine::download_tracked(
                &Tools::detect()?.with_cookies(cookies),
                &url,
                mode,
                height,
                &folder,
                &operation.cancelled,
                |update| {
                    let _ = progress.send(update);
                },
                |directory| queue_store::create_stage(&state, id, directory),
                |path, verified| queue_store::record_publish(&state, id, path, verified),
            )
        })();
        let result = result.map(|verified| Entry::from_verified(id, &verified));
        let warning = queue_store::settle_download(&state, id, result.as_ref().ok().cloned());
        result
            .map(|entry| Completed {
                entry,
                warning: warning.clone(),
            })
            .map_err(|error| match warning {
                Some(warning) => format!("{error} {warning}"),
                None => error,
            })
    })
    .await
    .map_err(|e| format!("The download stopped unexpectedly. {e}"))?
}

#[tauri::command]
fn cancel_download(operation_id: Option<String>, state: State<AppState>) -> Result<bool, String> {
    let active = state
        .active
        .lock()
        .map_err(|_| "Download state is unavailable.")?;
    Ok(active
        .as_ref()
        .filter(|job| job.id == operation_id)
        .is_some_and(|job| {
            job.cancelled.store(true, Ordering::Release);
            true
        }))
}

#[tauri::command]
fn clear_history(state: State<AppState>) -> Result<(), String> {
    let mut settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    let mut next = settings.clone();
    next.history.clear();
    state.save(&next)?;
    *settings = next;
    Ok(())
}

#[tauri::command]
fn read_clipboard() -> Result<String, String> {
    use windows_sys::Win32::System::{
        DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard},
        Memory::{GlobalLock, GlobalSize, GlobalUnlock},
    };
    const UNICODE_TEXT: u32 = 13;
    const MAX_BYTES: usize = 512 * 1024;
    if unsafe { OpenClipboard(std::ptr::null_mut()) } == 0 {
        return Err("The clipboard is busy. Try again.".into());
    }
    let result = (|| {
        let handle = unsafe { GetClipboardData(UNICODE_TEXT) };
        if handle.is_null() {
            return Err("The clipboard does not contain text.".into());
        }
        let size = unsafe { GlobalSize(handle) };
        if !(2..=MAX_BYTES).contains(&size) {
            return Err("The clipboard text is empty or too large.".into());
        }
        let pointer = unsafe { GlobalLock(handle) }.cast::<u16>();
        if pointer.is_null() {
            return Err("Could not read the clipboard.".into());
        }
        let units = unsafe { std::slice::from_raw_parts(pointer, size / 2) };
        let text = String::from_utf16_lossy(
            &units[..units
                .iter()
                .position(|&unit| unit == 0)
                .unwrap_or(units.len())],
        );
        unsafe { GlobalUnlock(handle) };
        Ok(text)
    })();
    unsafe { CloseClipboard() };
    result
}

#[tauri::command]
fn write_clipboard(text: String) -> Result<(), String> {
    use windows_sys::Win32::{
        Foundation::GlobalFree,
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
            Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE},
        },
    };
    const UNICODE_TEXT: u32 = 13;
    const MAX_CHARS: usize = 32 * 1024;
    if text.is_empty() || text.chars().count() > MAX_CHARS {
        return Err("The caption is empty or too long to copy.".into());
    }
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * 2;
    if unsafe { OpenClipboard(std::ptr::null_mut()) } == 0 {
        return Err("The clipboard is busy. Try again.".into());
    }
    let result = (|| {
        if unsafe { EmptyClipboard() } == 0 {
            return Err("Could not clear the clipboard.".into());
        }
        let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes) };
        if handle.is_null() {
            return Err("Could not prepare the clipboard text.".into());
        }
        let pointer = unsafe { GlobalLock(handle) }.cast::<u16>();
        if pointer.is_null() {
            unsafe { GlobalFree(handle) };
            return Err("Could not write the clipboard text.".into());
        }
        unsafe {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), pointer, wide.len());
            GlobalUnlock(handle);
        }
        if unsafe { SetClipboardData(UNICODE_TEXT, handle) }.is_null() {
            unsafe { GlobalFree(handle) };
            return Err("Could not copy the text.".into());
        }
        Ok(())
    })();
    unsafe { CloseClipboard() };
    result
}

pub(crate) const POST_PAGES: [(&str, &str); 8] = [
    ("youtube", "https://studio.youtube.com/"),
    ("tiktok", "https://www.tiktok.com/tiktokstudio/upload"),
    ("instagram", "https://www.instagram.com/"),
    ("facebook", "https://www.facebook.com/reels/create"),
    ("threads", "https://www.threads.com/"),
    ("x", "https://x.com/compose/post"),
    ("snapchat", "https://my.snapchat.com/"),
    ("linkedin", "https://www.linkedin.com/feed/?shareActive=true"),
];

pub(crate) const POST_HOSTS: [(&str, &[&str]); 8] = [
    ("youtube", &["studio.youtube.com", "www.youtube.com", "youtube.com", "m.youtube.com"]),
    ("tiktok", &["www.tiktok.com", "tiktok.com"]),
    ("instagram", &["www.instagram.com", "instagram.com"]),
    ("facebook", &["www.facebook.com", "facebook.com", "m.facebook.com"]),
    ("threads", &["www.threads.com", "threads.com", "www.threads.net", "threads.net"]),
    ("x", &["x.com", "www.x.com", "twitter.com", "www.twitter.com", "mobile.twitter.com"]),
    ("snapchat", &["my.snapchat.com", "web.snapchat.com", "www.snapchat.com", "snapchat.com"]),
    ("linkedin", &["www.linkedin.com", "linkedin.com"]),
];

pub(crate) fn post_page_url(platform: &str) -> Result<&'static str, String> {
    POST_PAGES
        .iter()
        .find(|(id, _)| *id == platform)
        .map(|(_, url)| *url)
        .ok_or_else(|| "Choose a supported platform.".into())
}

fn post_segment_ok(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | '@'))
}

fn post_alias_ok(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(ch) if ch.is_ascii_alphanumeric())
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
}

fn post_handle_path(segments: &[&str], reserved: &[&str]) -> bool {
    let Some(first) = segments.first() else {
        return false;
    };
    let Some(handle) = first.strip_prefix('@') else {
        return false;
    };
    post_alias_ok(handle) && !reserved.contains(&handle.to_ascii_lowercase().as_str())
}

fn post_first_not_reserved(segments: &[&str], reserved: &[&str]) -> bool {
    let Some(first) = segments.first() else {
        return false;
    };
    let lower = first.to_ascii_lowercase();
    post_alias_ok(first) && !reserved.contains(&lower.as_str())
}

const FACEBOOK_RESERVED: &[&str] = &[
    "l.php", "sharer", "sharer.php", "dialog", "login", "login.php", "logout.php", "r.php",
    "away.php", "redirect", "home.php", "plugins", "connect", "oauth", "settings",
    "notifications", "messages", "bookmarks", "search", "hashtag", "share", "tr", "help",
    "policies", "privacy", "terms", "groups", "events", "marketplace", "watch", "gaming",
    "fundraisers", "ads", "business", "legal", "about", "photo.php", "story.php",
    "permalink.php", "reel", "reels", "videos", "video", "stories", "story", "photos",
    "photo", "people",
];
const INSTAGRAM_RESERVED: &[&str] = &[
    "accounts", "direct", "explore", "reels", "reel", "stories", "story", "p", "tv", "share",
    "sharearticle", "about", "developer", "legal", "session", "oauth", "challenge", "web",
    "api", "graphql", "emails", "press", "blog", "help", "privacy", "terms", "directory",
    "locations", "tags", "nametag", "camera", "create",
];
const X_RESERVED: &[&str] = &[
    "home", "explore", "notifications", "messages", "i", "settings", "search", "share",
    "intent", "login", "logout", "signup", "tos", "privacy", "account", "compose", "jobs",
    "hashtag", "about", "download", "help", "terms", "communities", "lists", "bookmarks",
];
const THREADS_RESERVED: &[&str] = &[
    "search", "login", "settings", "notifications", "messages", "intents", "share", "about",
    "privacy", "terms", "help", "activity", "insights",
];

/// Checks that the URL path is a page, channel, profile or upload path for the platform.
/// Redirect, share, login and dialog paths are not allowed.
fn post_path_allowed(platform: &str, host: &str, path: &str) -> bool {
    let Some(rest) = path.strip_prefix('/') else {
        return false;
    };
    let trimmed = rest.trim_end_matches('/');
    if trimmed.is_empty() {
        return matches!(
            (platform, host),
            ("youtube", "studio.youtube.com")
                | ("snapchat", "my.snapchat.com" | "web.snapchat.com")
        );
    }
    if trimmed.contains("//")
        || trimmed.contains('\\')
        || trimmed.contains('%')
        || trimmed.contains("..")
    {
        return false;
    }
    let segments: Vec<&str> = trimmed.split('/').collect();
    if segments.iter().any(|segment| !post_segment_ok(segment)) {
        return false;
    }
    match platform {
        "youtube" => match segments[0] {
            "channel" => {
                segments.iter().skip(1).all(|segment| post_segment_ok(segment))
                    && segments.get(1).is_some_and(|id| {
                        id.starts_with("UC")
                            && id.len() >= 10
                            && id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
                    })
            }
            "c" | "user" => segments.get(1).is_some_and(|name| post_alias_ok(name)),
            first => post_handle_path(&segments, &[])
                || (first.starts_with('@') && segments.get(1).is_none()),
        },
        "tiktok" => {
            post_handle_path(&segments, &[])
                || segments[0] == "tiktokstudio"
        }
        "instagram" => post_first_not_reserved(&segments, INSTAGRAM_RESERVED),
        "facebook" => {
            let first = segments[0].to_ascii_lowercase();
            if first == "profile.php" {
                return segments.len() == 1;
            }
            if first == "pages" {
                return segments.len() >= 3
                    && segments.last().is_some_and(|value| {
                        value.chars().all(|ch| ch.is_ascii_digit()) && !value.is_empty()
                    });
            }
            post_first_not_reserved(&segments, FACEBOOK_RESERVED) && !first.ends_with(".php")
        }
        "threads" => post_handle_path(&segments, THREADS_RESERVED),
        "x" => {
            segments.len() == 2 && segments[0] == "compose" && segments[1] == "post"
                || post_first_not_reserved(&segments, X_RESERVED)
        }
        "snapchat" => {
            post_handle_path(&segments, &[])
                || (segments.len() == 2 && segments[0] == "add" && post_alias_ok(segments[1]))
        }
        "linkedin" => {
            (segments.len() == 1 && segments[0] == "feed")
                || (matches!(segments[0], "company" | "in" | "school" | "showcase")
                    && segments.len() >= 2
                    && segments[1..].iter().all(|segment| post_segment_ok(segment)))
        }
        _ => false,
    }
}

/// Returns the default page for a platform, or the user's own page/channel link
/// after checking the host and the path. Redirect links, query strings and
/// fragments are removed so the link cannot send the browser to another site.
pub(crate) fn post_destination_url(platform: &str, custom: Option<&str>) -> Result<String, String> {
    let default = post_page_url(platform)?;
    let Some(input) = custom.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(default.into());
    };
    if input.len() > 2048 || input.chars().any(char::is_control) {
        return Err("Enter a valid page or channel link.".into());
    }
    let mut url = url::Url::parse(input)
        .map_err(|_| "Enter a complete page or channel link that starts with https://.")?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some_and(|port| port != 443)
    {
        return Err("Use an https link from the platform's own website.".into());
    }
    let host = url
        .host_str()
        .ok_or("Enter a complete page or channel link that starts with https://.")?
        .to_ascii_lowercase();
    let hosts = POST_HOSTS
        .iter()
        .find(|(id, _)| *id == platform)
        .map(|(_, hosts)| *hosts)
        .ok_or("Choose a supported platform.")?;
    if !hosts.contains(&host.as_str()) {
        return Err("This link is not from that platform. Use a link from the platform's own website.".into());
    }
    let path = url.path().to_string();
    if !post_path_allowed(platform, &host, &path) {
        return Err("This link is not a page, channel or upload link for this platform. Remove redirect, login or share links.".into());
    }
    // Facebook numeric Pages use profile.php?id=<digits>. Only that one numeric id may be present.
    let bad_link = "This link is not a page, channel or upload link for this platform. Remove redirect, login or share links.";
    let profile_page = platform == "facebook" && path.trim_end_matches('/') == "/profile.php";
    let profile_id = if profile_page {
        let mut id = None;
        for (name, value) in url.query_pairs() {
            if name != "id"
                || id.is_some()
                || value.is_empty()
                || !value.chars().all(|ch| ch.is_ascii_digit())
            {
                return Err(bad_link.into());
            }
            id = Some(value.into_owned());
        }
        id
    } else {
        None
    };
    if profile_page && profile_id.is_none() {
        return Err(bad_link.into());
    }
    url.set_query(None);
    url.set_fragment(None);
    if let Some(id) = profile_id {
        url.set_query(Some(&format!("id={id}")));
    }
    Ok(url.to_string())
}

fn external_link_allowed(input: &str) -> bool {
    let Ok(url) = url::Url::parse(input) else {
        return false;
    };
    url.scheme() == "https"
        && url.host_str() == Some("github.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && (url.path().starts_with("/kidwiseme-web/XEN-Creator-Studio")
            || url.path().starts_with("/kidwiseme-web/XEN-Creator-Studio/"))
}

const LOCAL_DATA_FILES: &[&str] = &[
    "settings.json",
    "media-library.sqlite3",
    "media-library.sqlite3-wal",
    "media-library.sqlite3-shm",
    "studio-worker-v1",
    "studio-previews",
    "transcription-v1",
    "thumbnails",
    "identity-v1",
    "facebook-cookies.txt",
    "admin-v1",
    "assistant-v1",
];

/// Remove XEN-owned local app data. Downloaded media, exports and source files in
/// other folders are not touched, and symlinks are never followed.
fn clear_local_data(root: &Path) -> Result<Vec<String>, String> {
    let mut removed = Vec::new();
    for name in LOCAL_DATA_FILES {
        let path = root.join(name);
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Err("XEN could not read local app data.".into()),
        };
        if meta.file_type().is_symlink() {
            return Err("XEN stopped local data deletion because a data entry is a link.".into());
        }
        if meta.is_dir() {
            fs::remove_dir_all(&path).map_err(|_| format!("XEN could not delete {name}."))?;
        } else {
            fs::remove_file(&path).map_err(|_| format!("XEN could not delete {name}."))?;
        }
        removed.push((*name).to_string());
    }
    Ok(removed)
}

#[tauri::command]
fn privacy_delete_local_data(app: AppHandle) -> Result<Vec<String>, String> {
    let root = app.path().app_local_data_dir().map_err(|_| "XEN could not find its local app data folder.")?;
    clear_local_data(&root)
}

#[tauri::command]
async fn open_external_link(url: String, app: AppHandle) -> Result<(), String> {
    if !external_link_allowed(&url) {
        return Err("XEN can open only the official XEN Creator Studio project links.".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| format!("Windows could not open the browser. {e}"))
}

#[tauri::command]
async fn post_open_page(
    platform: String,
    url: Option<String>,
    app: AppHandle,
) -> Result<String, String> {
    let target = post_destination_url(&platform, url.as_deref())?;
    app.opener()
        .open_url(target.clone(), None::<&str>)
        .map_err(|e| format!("Windows could not open the browser. {e}"))?;
    Ok(target)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FacebookCookieStatus {
    state: &'static str,
    detail: String,
    user_id: Option<String>,
    expires_at: Option<u64>,
}

/// Offline check of a Netscape cookies.txt file for a Facebook login.
pub(crate) fn facebook_cookie_status(path: Option<&Path>) -> FacebookCookieStatus {
    let status = |state, detail: String, user_id, expires_at| FacebookCookieStatus {
        state,
        detail,
        user_id,
        expires_at,
    };
    let Some(path) = path else {
        return status(
            "missing",
            "No cookies file is selected. Choose a cookies.txt file in Settings, then check again."
                .into(),
            None,
            None,
        );
    };
    let Ok(text) = fs::read_to_string(path) else {
        return status(
            "unreadable",
            "The cookies file could not be read. Choose the cookies file again in Settings.".into(),
            None,
            None,
        );
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut user: Option<String> = None;
    let mut xs_alive: Option<u64> = None;
    let mut xs_expired: Option<u64> = None;
    for line in text.lines() {
        let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
        if line.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        let domain = parts.next().unwrap_or("");
        let _subdomains = parts.next();
        let _path = parts.next();
        let _secure = parts.next();
        let expiry = parts
            .next()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(0);
        let name = parts.next().unwrap_or("");
        let value = parts.next().unwrap_or("");
        let domain = domain.trim_start_matches('.').to_ascii_lowercase();
        if !(domain == "facebook.com" || domain.ends_with(".facebook.com")) {
            continue;
        }
        if name == "c_user" && !value.is_empty() {
            user = Some(value.to_string());
        } else if name == "xs" && !value.is_empty() {
            if expiry > 0 && expiry <= now {
                xs_expired = Some(expiry);
            } else {
                xs_alive = Some(expiry);
            }
        }
    }
    match (user, xs_alive, xs_expired) {
        (None, _, _) => status(
            "signedOut",
            "The cookies file has no Facebook login. Export fresh cookies while signed in to Facebook."
                .into(),
            None,
            None,
        ),
        (Some(_), None, Some(_expired_at)) => status(
            "expired",
            "The Facebook sign-in in the cookies file has expired. Export fresh cookies and choose them in Settings."
                .into(),
            None,
            None,
        ),
        (Some(user), alive, _) => {
            let detail = match alive {
                Some(expiry) if expiry > 0 => format!(
                    "The cookies file has a Facebook login for user ID {user}. The sign-in cookie is valid for about {} more day(s).",
                    (expiry.saturating_sub(now)) / 86400
                ),
                _ => format!(
                    "The cookies file has a Facebook login for user ID {user}. The sign-in cookie has no expiry date."
                ),
            };
            status("ok", detail, Some(user), alive.filter(|value| *value > 0))
        }
    }
}

#[tauri::command]
fn post_facebook_cookie_status(state: State<AppState>) -> Result<FacebookCookieStatus, String> {
    Ok(facebook_cookie_status(state.cookies().as_deref()))
}

#[tauri::command]
async fn open_download(
    id: String,
    reveal: bool,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    let path = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?
        .history
        .iter()
        .find(|entry| entry.id == id)
        .map(|entry| entry.path.clone())
        .ok_or("This download is no longer in history.")?;
    tauri::async_runtime::spawn_blocking(move || {
        if !is_normal_windows_path(&path) || !engine::safe_media_extension(&path) {
            return Err("The history entry has an invalid media path.".into());
        }
        let metadata = fs::symlink_metadata(&path)
            .map_err(|_| "The downloaded file has been moved or removed.")?;
        if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 {
            return Err("The history entry no longer points to a regular media file.".into());
        }
        let path = dunce::simplified(&path);
        let result = if reveal {
            app.opener().reveal_item_in_dir(path)
        } else {
            // A file association can activate a COM shell handler or show a chooser.
            // Give it an STA on a worker so the app remains responsive.
            use windows_sys::Win32::System::Com::{
                CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
            };
            let initialized = unsafe {
                CoInitializeEx(
                    std::ptr::null(),
                    (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
                )
            };
            if initialized < 0 {
                return Err(format!(
                    "Could not prepare Windows file associations (0x{initialized:08X})."
                ));
            }
            let result = app.opener().open_path(path.to_string_lossy(), None::<&str>);
            unsafe { CoUninitialize() };
            result
        };
        result.map_err(|e| format!("Windows could not open the download. {e}"))
    })
    .await
    .map_err(|e| format!("The Windows shell action stopped unexpectedly. {e}"))?
}

fn is_normal_windows_path(path: &Path) -> bool {
    let mut components = path.components();
    path.is_absolute()
        && matches!(
            components.next(),
            Some(Component::Prefix(prefix)) if matches!(
                prefix.kind(),
                Prefix::Disk(_) | Prefix::VerbatimDisk(_) | Prefix::UNC(_, _) | Prefix::VerbatimUNC(_, _)
            )
        )
        && components.all(|component| match component {
            Component::Normal(part) => !part.to_string_lossy().contains([':', '/', '\\']),
            Component::RootDir => true,
            _ => false,
        })
}

fn load_settings(path: &Path) -> (Settings, Option<String>) {
    match fs::read(path) {
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(settings) => (settings, None),
            Err(_) => (
                Settings::default(),
                Some("Local settings could not be read. Default settings are in use.".into()),
            ),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (Settings::default(), None),
        Err(error) => (
            Settings::default(),
            Some(format!("Local settings could not be opened. {error}")),
        ),
    }
}

mod updates;

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "release-pilot")]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let root = app.path().app_local_data_dir()?;
            #[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
            let root = match std::env::var_os("XEN_DEV_APP_DATA_DIR") {
                Some(path) => {
                    let path = PathBuf::from(path);
                    if !is_normal_windows_path(&path) || !studio::ordinary_dir(&path) {
                        return Err(
                            "XEN_DEV_APP_DATA_DIR must be an existing ordinary local directory"
                                .into(),
                        );
                    }
                    dunce::canonicalize(path)?
                }
                None => root,
            };
            let settings_file = root.join("settings.json");
            let default_folder = app.path().download_dir()?;
            let (mut settings, load_warning) = load_settings(&settings_file);
            let (recovered, recovery_warning) = queue_store::recover(&mut settings);
            let mut state = AppState {
                settings_file,
                default_folder,
                settings: Mutex::new(settings),
                active: Arc::new(Mutex::new(None)),
                load_warning: load_warning.or(recovery_warning),
                shutdown: Arc::new(AtomicBool::new(false)),
                workers: Arc::new(AtomicUsize::new(0)),
            };
            if recovered {
                let result = state.save(&state.settings.lock().expect("settings just initialized"));
                if let Err(error) = result {
                    state.load_warning = Some(error);
                }
            }
            app.manage(state);
            app.manage(identity::Identity::new(root.clone()));
            app.manage(assistant::Assistant::new());
            app.manage(updates::Updates::default());
            app.manage(studio::Studio::new(&root));
            app.manage(studio::workflows::WorkflowBatch::default());
            app.manage(studio::library::Library::new(&root));
            app.manage(tooling::ToolCache::default());
            tooling::prime(app.handle());
            studio_menu::install(app.handle())?;
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("xen-preview", |context, request, responder| {
            let app = context.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let response = if request.uri().path().starts_with("/assets/") {
                    asset_library::preview(&app, request)
                } else {
                    studio::preview(&app, request)
                };
                responder.respond(response)
            });
        })
        .on_menu_event(|app, event| studio_menu::run(app, event.id().as_ref()))
        .on_window_event(|window, event| {
            let tauri::WindowEvent::CloseRequested { api, .. } = event else {
                return;
            };
            let state = window.state::<AppState>();
            if state.shutdown.load(Ordering::SeqCst) {
                api.prevent_close();
                return;
            }
            let studio = window.state::<studio::Studio>();
            if studio.protect_close() {
                api.prevent_close();
                let _ = window.emit("xen-close-request", ());
                return;
            }
            state.shutdown.store(true, Ordering::SeqCst);
            studio.cancel();
            window.state::<studio::library::Library>().cancel();
            if let Ok(active) = state.active.lock() {
                if let Some(cancel) = active.as_ref() {
                    cancel.cancelled.store(true, Ordering::Release);
                }
            }
            if state.workers.load(Ordering::SeqCst) != 0 {
                api.prevent_close();
                let workers = Arc::clone(&state.workers);
                let app = window.app_handle().clone();
                std::thread::spawn(move || {
                    let deadline = Instant::now() + Duration::from_secs(8);
                    while workers.load(Ordering::SeqCst) != 0 && Instant::now() < deadline {
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    app.exit(0);
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            capabilities::xen_capabilities,
            snapshot,
            guardian::guardian_worker_snapshot,
            identity::identity_snapshot,
            identity::identity_action,
            admin::admin_status,
            admin::admin_snapshot,
            admin::admin_action,
            admin::admin_transfer_access,
            admin::admin_reset_access,
            asset_library::asset_library_catalog,
            asset_library::asset_library_copy,
            asset_library::asset_library_reveal,
            external_media::external_media_view,
            external_media::external_save_key,
            external_media::external_clear_key,
            external_media::external_search,
            studio_actions::external_download,
            legal::legal_status,
            legal::legal_accept,
            legal::legal_acceptance_clear,
            legal::legal_checklist_toggle,
            legal::legal_privacy_request_create,
            legal::legal_privacy_request_update,
            legal::legal_privacy_request_delete,
            assistant::assistant_snapshot,
            assistant::assistant_chat,
            assistant::assistant_continue,
            assistant::assistant_cancel,
            assistant::assistant_undo_job,
            assistant::assistant_clear_jobs,
            assistant::assistant_log_ui_action,
            assistant::assistant_reset,
            assistant::assistant_save_config,
            assistant::assistant_list_models,
            assistant::assistant_select_model,
            assistant::assistant_inspect_attachments,
            assistant::assistant_open_path,
            assistant::assistant_connector_save,
            assistant::assistant_connector_oauth,
            assistant::assistant_open_link,
            assistant::assistant_connector_remove,
            assistant::assistant_connector_toggle,
            assistant::assistant_connector_test,
            assistant::assistant_connector_call,
            assistant::assistant_facebook_start,
            assistant::assistant_facebook_confirm,
            assistant::assistant_facebook_cancel,
            tube::tube_view,
            tube::tube_search,
            tube::tube_category,
            tube::tube_resolve_link,
            tube::tube_send_to_download,
            tube::tube_save_key,
            tube::tube_clear_key,
            updates::update_status,
            updates::update_check,
            updates::update_download,
            updates::update_install,
            save_queue,
            set_folder,
            analyze,
            preview_playlist,
            download,
            cancel_download,
            clear_history,
            read_clipboard,
            write_clipboard,
            cookies_file,
            set_cookies_file,
            post_facebook_cookie_status,
            post_open_page,
            open_external_link,
            privacy_delete_local_data,
            open_download,
            studio::studio_snapshot,
            studio_actions::action_registry,
            studio_actions::action_preview,
            studio_actions::action_confirm,
            assistant::command_inputs,
            assistant::command_preview,
            assistant::command_confirm,
            tooling::tools_snapshot,
            tooling::tools_refresh,
            tooling::tools_set_path,
            tooling::tools_clear_path,
            tooling::caption_cleanup,
            studio_actions::project_state_get,
            studio_actions::project_state_rename,
            studio_actions::post_drafts_get,
            studio_actions::post_draft_save,
            studio::studio_draft_dirty,
            studio::studio_new,
            studio::templates::studio_templates,
            studio::custom_templates::studio_custom_templates,
            studio::custom_templates::studio_save_as_template,
            studio::custom_templates::studio_instantiate_custom,
            studio::custom_templates::studio_duplicate_template,
            studio::custom_templates::studio_template_file,
            studio::workflows::workflow_list,
            studio::workflows::workflow_save_project,
            studio::workflows::workflow_update,
            studio::workflows::workflow_rename,
            studio::workflows::workflow_duplicate,
            studio::workflows::workflow_delete,
            studio::workflows::workflow_batch_open,
            studio::workflows::workflow_batch_add_files,
            studio::workflows::workflow_batch_add_folder,
            studio::workflows::workflow_batch_add_assets,
            studio::workflows::workflow_batch_pick_media,
            studio::workflows::workflow_batch_relink_source,
            studio::workflows::workflow_batch_clear_media,
            studio::workflows::workflow_batch_set_output,
            studio::workflows::workflow_batch_remove_item,
            studio::workflows::workflow_batch_start,
            studio::workflows::workflow_batch_pause,
            studio::workflows::workflow_batch_resume,
            studio::workflows::workflow_batch_cancel_item,
            studio::workflows::workflow_batch_cancel_rest,
            studio::workflows::workflow_batch_state,
            studio::templates::studio_new_from_template,
            studio::templates::studio_template_variance,
            studio::studio_import,
            studio::studio_add_clips,
            studio::studio_add_library_clips,
            studio::studio_add_download,
            studio::thumbnail::thumbnail_video_frame,
            studio::thumbnail::thumbnail_import_image,
            studio::thumbnail::thumbnail_pick_image,
            studio::thumbnail::thumbnail_pick_video,
            studio::thumbnail::studio_thumbnail_frame,
            studio::thumbnail::thumbnail_save_overlay,
            studio::package::post_pick_video,
            studio::package::post_check_video,
            studio::clipfinder::studio_clip_export,
            studio::highlights::studio_highlights_find,
            studio::styledcaptions::studio_styled_caption_cues,
            studio::styledcaptions::studio_styled_caption_export,
            studio::textedit::studio_transcript_cut,
            studio::textedit::studio_pause_cut,
            studio::library::library_catalog,
            studio::library::library_scan,
            studio::library::library_cancel,
            studio::library::library_edit,
            studio::library::library_collection,
            studio::library::library_import_files,
            studio::library::library_remove,
            studio::library::library_relink,
            studio::library::library_tag_selected,
            studio::library::library_clear_thumbnails,
            studio::library::library_preview,
            studio::library::library_analyze,
            studio::library::library_duplicates,
            studio::library::library_clear_preview,
            studio::studio_edit_sequence,
            studio::studio_timeline_history,
            studio::studio_prepare_preview,
            studio::audio::studio_audio_pick,
            studio::audio::studio_audio_edit,
            studio::audio::studio_audio_waveform,
            studio::captions::studio_caption_edit,
            studio::captions::studio_caption_style,
            studio::captions::studio_title_edit,
            studio::logo::studio_logo_pick,
            studio::logo::studio_logo_edit,
            studio::studio_overlay_pick,
            studio::studio_overlay_edit,
            studio::studio_overlay_toggle,
            studio::studio_overlay_move,
            studio::studio_overlay_delete,
            studio::redact::studio_redaction_edit,
            studio::captions::studio_caption_file,
            studio::translation::studio_translation_view,
            studio::translation::studio_translation_analyze,
            studio::translation::studio_translation_translate,
            studio::translation::studio_translation_edit_turn,
            studio::translation::studio_translation_rename_speaker,
            studio::translation::studio_translation_merge_speakers,
            studio::translation::studio_translation_dub,
            studio::translation::studio_translation_captions_only,
            studio::translation::studio_translation_send_library,
            studio::studio_set_production_format,
            studio::studio_reframe_set,
            studio::studio_reframe_analyze,
            smart_reframe_get,
            smart_reframe_set,
            studio::transitions::studio_transition_edit,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::transcription::studio_transcription_status,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::transcription::studio_transcription_install,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::transcription::studio_transcribe_file,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::transcription::studio_transcribe_production,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::transcription::studio_transcription_place,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::voice::studio_voice_status,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::voice::studio_voice_install,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::voice::studio_voice_remove,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::voice::studio_voice_generate,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::voice::studio_voice_register,
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            studio::voice::studio_voice_save,
            studio::studio_open,
            studio::studio_open_recent,
            studio::studio_duplicate,
            studio::portability::studio_package_export,
            studio::portability::studio_package_import,
            studio::history::studio_history_list,
            studio::history::studio_history_checkpoint,
            studio::history::studio_history_restore,
            studio::catalog::studio_catalog,
            studio::catalog::studio_catalog_edit,
            studio::catalog::studio_catalog_forget,
            studio::catalog::studio_artifact_show,
            studio::studio_save,
            studio::studio_trim,
            studio::studio_step,
            studio::studio_export,
            studio::studio_card_pick,
            studio::studio_card_edit,
            studio::studio_composition_preview,
            studio::studio_cancel,
            studio::studio_exit,
            studio_menu::studio_menu_state
        ])
        .run(tauri::generate_context!())
        .expect("XEN Media Downloader could not start");
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn smart_reframe_is_one_shared_saved_setting() {
        let directory = tempfile::tempdir().unwrap();
        let settings_file = directory.path().join("settings.json");
        let state = AppState {
            settings_file: settings_file.clone(),
            default_folder: directory.path().into(),
            settings: Mutex::new(Settings::default()),
            active: Arc::new(Mutex::new(None)),
            load_warning: None,
            shutdown: Arc::new(AtomicBool::new(false)),
            workers: Arc::new(AtomicUsize::new(0)),
        };
        assert!(!state.smart_reframe());
        state.set_smart_reframe(true).unwrap();
        assert!(state.smart_reframe());
        assert!(load_settings(&settings_file).0.smart_reframe);
        state.set_smart_reframe(false).unwrap();
        assert!(!state.smart_reframe());
        assert!(!load_settings(&settings_file).0.smart_reframe);
    }

    #[test]
    fn post_destinations_only_allow_the_platform_own_https_sites() {
        assert_eq!(
            post_destination_url("facebook", None).unwrap(),
            "https://www.facebook.com/reels/create"
        );
        assert_eq!(
            post_destination_url("facebook", Some("https://www.facebook.com/MyPage/reels/create"))
                .unwrap(),
            "https://www.facebook.com/MyPage/reels/create"
        );
        assert_eq!(
            post_destination_url("youtube", Some("https://studio.youtube.com/channel/UC1234567890/videos/upload"))
                .unwrap(),
            "https://studio.youtube.com/channel/UC1234567890/videos/upload"
        );
        for bad in [
            "http://www.facebook.com/page",
            "javascript:alert(1)",
            "https://www.facebook.com.evil.example/page",
            "https://evil.example/?www.facebook.com",
            "https://user:pass@www.facebook.com/page",
            "https://www.facebook.com:8443/page",
            "https://business.facebook.com/latest/home",
            "https://accounts.snapchat.com/accounts/login",
        ] {
            assert!(post_destination_url("facebook", Some(bad)).is_err(), "{bad}");
        }
        assert!(post_destination_url("facebook", Some("https://www.youtube.com/@page")).is_err());
        assert!(post_destination_url("unknown", None).is_err());
    }

    #[test]
    fn post_destinations_allow_page_and_channel_links() {
        for (platform, url) in [
            ("facebook", "https://www.facebook.com/MyPage"),
            ("facebook", "https://m.facebook.com/MyPage/reels/create"),
            ("facebook", "https://www.facebook.com/profile.php?id=100012345678"),
            ("facebook", "https://www.facebook.com/pages/My-Page/123456789"),
            ("youtube", "https://www.youtube.com/@MyChannel"),
            ("youtube", "https://studio.youtube.com/channel/UC1234567890"),
            ("tiktok", "https://www.tiktok.com/@mychannel"),
            ("tiktok", "https://www.tiktok.com/tiktokstudio/upload"),
            ("instagram", "https://www.instagram.com/my.channel"),
            ("threads", "https://www.threads.com/@mychannel"),
            ("x", "https://x.com/mychannel"),
            ("x", "https://twitter.com/mychannel"),
            ("snapchat", "https://www.snapchat.com/@mychannel"),
            ("linkedin", "https://www.linkedin.com/company/my-company"),
            ("linkedin", "https://www.linkedin.com/in/name"),
            ("linkedin", "https://www.linkedin.com/feed/"),
        ] {
            assert!(post_destination_url(platform, Some(url)).is_ok(), "{platform} {url}");
        }
        assert_eq!(
            post_destination_url("facebook", Some("https://www.facebook.com/profile.php?id=100012345678"))
                .unwrap(),
            "https://www.facebook.com/profile.php?id=100012345678"
        );
    }

    #[test]
    fn post_destinations_strip_queries_and_reject_redirect_links() {
        // Query strings and fragments are removed so a page link cannot redirect elsewhere.
        assert_eq!(
            post_destination_url("facebook", Some("https://www.facebook.com/MyPage?next=https://evil.example/#x"))
                .unwrap(),
            "https://www.facebook.com/MyPage"
        );
        assert_eq!(
            post_destination_url("youtube", Some("https://www.youtube.com/@MyChannel?si=abc"))
                .unwrap(),
            "https://www.youtube.com/@MyChannel"
        );
        assert_eq!(
            post_destination_url("linkedin", Some("https://www.linkedin.com/company/name/?trk=abc"))
                .unwrap(),
            "https://www.linkedin.com/company/name/"
        );
        for (platform, bad) in [
            ("facebook", "https://www.facebook.com/l.php?u=https://evil.example"),
            ("facebook", "https://www.facebook.com/l.php"),
            ("facebook", "https://www.facebook.com/sharer/sharer.php?u=https://evil.example"),
            ("facebook", "https://www.facebook.com/sharer.php?u=https://evil.example"),
            ("facebook", "https://www.facebook.com/dialog/share?app_id=1&href=https://evil.example"),
            ("facebook", "https://www.facebook.com/login.php?next=https://evil.example"),
            ("facebook", "https://www.facebook.com/logout.php?next=https://evil.example"),
            ("facebook", "https://www.facebook.com/r.php?u=https://evil.example"),
            ("facebook", "https://www.facebook.com/away.php?to=https://evil.example"),
            ("facebook", "https://www.facebook.com/redirect?url=https://evil.example"),
            ("facebook", "https://www.facebook.com/MyPage/..%2f..%2fl.php"),
            ("facebook", "https://www.facebook.com/%6c.php?u=https://evil.example"),
            ("facebook", "https://www.facebook.com//evil.example"),
            ("facebook", "https://www.facebook.com/profile.php?next=https://evil.example"),
            ("facebook", "https://www.facebook.com/profile.php?id=1&next=https://evil.example"),
            ("facebook", "https://www.facebook.com/profile.php?id=../evil"),
            ("facebook", "https://www.facebook.com/MyPage.php?next=x"),
            ("facebook", "https://www.facebook.com/photo.php?fbid=1"),
            ("youtube", "https://www.youtube.com/redirect?q=https://evil.example"),
            ("youtube", "https://www.youtube.com/attribution_link?u=https://evil.example"),
            ("youtube", "https://studio.youtube.com/channel/UC123"),
            ("youtube", "https://www.youtube.com/playlist?list=PL1"),
            ("tiktok", "https://www.tiktok.com/link/v2?url=https://evil.example"),
            ("tiktok", "https://www.tiktok.com/foryou"),
            ("instagram", "https://www.instagram.com/share/_abc?url=https://evil.example"),
            ("instagram", "https://www.instagram.com/accounts/login/?next=https://evil.example"),
            ("instagram", "https://www.instagram.com/direct/inbox/"),
            ("threads", "https://www.threads.com/login?next=https://evil.example"),
            ("threads", "https://www.threads.com/intents/post?url=https://evil.example"),
            ("x", "https://x.com/intent/post?text=https://evil.example"),
            ("x", "https://twitter.com/intent/tweet?url=https://evil.example"),
            ("x", "https://x.com/i/flow/login?next=https://evil.example"),
            ("x", "https://x.com/share?url=https://evil.example"),
            ("snapchat", "https://accounts.snapchat.com/login"),
            ("snapchat", "https://www.snapchat.com/discover"),
            ("linkedin", "https://www.linkedin.com/redir/redirect?url=https://evil.example"),
            ("linkedin", "https://www.linkedin.com/feed/update/urn:li:activity:1"),
            ("linkedin", "https://www.linkedin.com/shareArticle?url=https://evil.example"),
        ] {
            assert!(post_destination_url(platform, Some(bad)).is_err(), "{platform} {bad}");
        }
    }

    #[test]
    fn local_data_delete_removes_only_xen_owned_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("settings.json"), b"{}").unwrap();
        fs::write(root.join("media-library.sqlite3"), b"db").unwrap();
        fs::write(root.join("facebook-cookies.txt"), b"cookies").unwrap();
        fs::write(root.join("keep-my-video.mp4"), b"user file").unwrap();
        fs::create_dir(root.join("studio-previews")).unwrap();
        fs::write(root.join("studio-previews").join("preview.bin"), b"x").unwrap();
        fs::create_dir(root.join("identity-v1")).unwrap();
        fs::write(root.join("identity-v1").join("device-account.json"), b"{}").unwrap();
        let removed = clear_local_data(root).unwrap();
        assert!(removed.contains(&"settings.json".to_string()));
        assert!(removed.contains(&"identity-v1".to_string()));
        assert!(!root.join("settings.json").exists());
        assert!(!root.join("media-library.sqlite3").exists());
        assert!(!root.join("facebook-cookies.txt").exists());
        assert!(!root.join("studio-previews").exists());
        assert!(!root.join("identity-v1").exists());
        assert!(root.join("keep-my-video.mp4").exists());
        assert!(clear_local_data(root).unwrap().is_empty());
    }

    #[test]
    fn external_links_allow_only_the_xen_project() {
        for good in [
            "https://github.com/kidwiseme-web/XEN-Creator-Studio",
            "https://github.com/kidwiseme-web/XEN-Creator-Studio/releases/latest/download/XEN-Creator-Studio-0.1.51-windows-arm64.zip",
            "https://github.com/kidwiseme-web/XEN-Creator-Studio/issues",
        ] {
            assert!(external_link_allowed(good), "{good}");
        }
        for bad in [
            "http://github.com/kidwiseme-web/XEN-Creator-Studio",
            "https://github.com/kidwiseme-web/XEN-Creator-Studio?x=1",
            "https://github.com/kidwiseme-web/XEN-Creator-Studio#x",
            "https://github.com/other/XEN-Creator-Studio",
            "https://github.com.evil.example/kidwiseme-web/XEN-Creator-Studio",
            "https://user:pass@github.com/kidwiseme-web/XEN-Creator-Studio",
            "javascript:alert(1)",
            "file:///C:/Windows/win.ini",
        ] {
            assert!(!external_link_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn facebook_cookie_status_reads_login_and_expiry() {
        let directory = tempfile::tempdir().unwrap();
        let future = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() + 86400;
        let good = directory.path().join("good.txt");
        fs::write(
            &good,
            format!("# Netscape HTTP Cookie File\n#HttpOnly_.facebook.com\tTRUE\t/\tTRUE\t{future}\tc_user\t10001\n#HttpOnly_.facebook.com\tTRUE\t/\tTRUE\t{future}\txs\tabc\n"),
        )
        .unwrap();
        let ok = facebook_cookie_status(Some(&good));
        assert_eq!(ok.state, "ok");
        assert_eq!(ok.user_id.as_deref(), Some("10001"));
        let expired = directory.path().join("expired.txt");
        fs::write(
            &expired,
            "# Netscape HTTP Cookie File\n.facebook.com\tTRUE\t/\tTRUE\t1000\tc_user\t10001\n#HttpOnly_.facebook.com\tTRUE\t/\tTRUE\t1000\txs\tabc\n",
        )
        .unwrap();
        assert_eq!(facebook_cookie_status(Some(&expired)).state, "expired");
        let signed_out = directory.path().join("out.txt");
        fs::write(&signed_out, "# Netscape HTTP Cookie File\n.facebook.com\tTRUE\t/\tTRUE\t0\tdatr\tabc\n").unwrap();
        assert_eq!(facebook_cookie_status(Some(&signed_out)).state, "signedOut");
        assert_eq!(facebook_cookie_status(None).state, "missing");
        assert_eq!(
            facebook_cookie_status(Some(&directory.path().join("none.txt"))).state,
            "unreadable"
        );
    }

    #[test]
    fn cookies_file_must_be_a_small_netscape_text_file() {
        let directory = tempfile::tempdir().unwrap();
        let good = directory.path().join("cookies.txt");
        fs::write(&good, "# Netscape HTTP Cookie File\n.facebook.com\tTRUE\t/\tTRUE\t0\tc_user\t1\n").unwrap();
        assert_eq!(validate_cookies_file(&good).unwrap(), dunce::simplified(&good));
        let bad = directory.path().join("bad.txt");
        fs::write(&bad, "not a cookies file").unwrap();
        assert!(validate_cookies_file(&bad).is_err());
        let empty = directory.path().join("empty.txt");
        fs::write(&empty, "").unwrap();
        assert!(validate_cookies_file(&empty).is_err());
        assert!(validate_cookies_file(&directory.path().join("missing.txt")).is_err());
    }

    #[test]
    fn post_pages_are_fixed_https_links_for_supported_platforms() {
        for (id, url) in POST_PAGES {
            assert_eq!(post_page_url(id).unwrap(), url);
            let parsed = url::Url::parse(url).unwrap();
            assert_eq!(parsed.scheme(), "https", "{id}");
            assert!(parsed.host_str().is_some_and(|host| host.ends_with(".com")), "{id}");
        }
        assert!(post_page_url("https://evil.example/").is_err());
        assert!(post_page_url("").is_err());
        assert_eq!(POST_PAGES.len(), 8);
    }

    #[test]
    fn output_paths_allow_windows_drive_and_share_paths() {
        assert!(is_normal_windows_path(Path::new(
            r"C:\folder with spaces\雨"
        )));
        assert!(is_normal_windows_path(Path::new(
            r"\\?\C:\folder with spaces\雨"
        )));
        assert!(is_normal_windows_path(Path::new(
            r"\\server\share\family photos"
        )));
    }

    #[test]
    fn rejects_device_stream_and_traversal_paths() {
        for path in [
            r"\\.\PhysicalDrive0",
            r"\\?\GLOBALROOT\Device\HarddiskVolume1\movie.mp4",
            r"C:\data\file.mp4:alternate",
            r"C:\data\..\elsewhere",
            r"..\relative",
        ] {
            assert!(!is_normal_windows_path(Path::new(path)), "{path}");
        }
    }
}
