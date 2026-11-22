#![cfg_attr(not(test), windows_subsystem = "windows")]

mod engine;
mod network;
mod process;
mod queue_store;
mod studio;
mod studio_menu;

use engine::{Media, Mode, Progress, Tools};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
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
    fn begin_work(&self) -> Result<Worker, String> {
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
        let write = || -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(parent)?;
            let mut file = tempfile::NamedTempFile::new_in(parent)?;
            serde_json::to_writer(&mut file, settings)?;
            file.flush()?;
            file.as_file().sync_all()?;
            file.persist(&self.settings_file)?;
            Ok(())
        };
        write().map_err(|e| format!("Could not save local settings. {e}"))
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
async fn analyze(
    url: String,
    operation_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Media, String> {
    engine::validate_url(&url)?;
    let (worker, operation) = state.begin_operation(operation_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        engine::analyze(&Tools::detect()?, &url, &operation.cancelled)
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
    let (worker, operation) = state.begin_operation(operation_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        engine::preview_playlist(&Tools::detect()?, &url, &operation.cancelled)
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

    let result = tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let result = (|| {
            engine::download_tracked(
                &Tools::detect()?,
                &url,
                mode,
                height,
                &folder,
                &operation.cancelled,
                |update| {
                    let _ = progress.send(update);
                },
                &queue_store::stage_prefix(id),
                |path| queue_store::record_stage(&state, id, path),
                |path, verified| queue_store::record_publish(&state, id, path, verified),
            )
        })();
        if result.is_err() {
            queue_store::forget_failed(&state, id);
        }
        (worker, operation, result)
    })
    .await;
    let (_worker, _operation, verified) =
        result.map_err(|e| format!("The download stopped unexpectedly. {e}"))?;
    let verified = verified?;
    let entry = Entry::from_verified(id, &verified);
    let mut settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    queue_store::finish(&mut settings, entry.clone());
    let warning = state.save(&settings).err();
    Ok(Completed { entry, warning })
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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let settings_file = app.path().app_local_data_dir()?.join("settings.json");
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
            let root = app.path().app_local_data_dir()?;
            app.manage(studio::Studio::new(&root));
            studio_menu::install(app.handle())?;
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("xen-preview", |context, request, responder| {
            let app = context.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                responder.respond(studio::preview(&app, request))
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
            snapshot,
            save_queue,
            set_folder,
            analyze,
            preview_playlist,
            download,
            cancel_download,
            clear_history,
            read_clipboard,
            open_download,
            studio::studio_snapshot,
            studio::studio_draft_dirty,
            studio::studio_new,
            studio::studio_import,
            studio::studio_open,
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
