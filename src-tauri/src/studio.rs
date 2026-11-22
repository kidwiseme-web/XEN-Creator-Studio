#[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
#[path = "studio_worker.rs"]
mod worker;

fn run_worker(
    exe: &Path,
    args: &[String],
    output: Option<&Path>,
    cancel: &AtomicBool,
    timeout: Option<std::time::Duration>,
    lines: impl FnMut(&str),
) -> Result<(), String> {
    #[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
    if let Some(broker) = worker::active()? {
        return broker.execute(exe, args, output, cancel, timeout, lines);
    }
    let _ = output;
    process::run(exe, args, cancel, timeout, lines)
}

use crate::{process, queue_store::FileIdentity, AppState, Worker};
#[path = "studio_media.rs"]
mod media;

use media::composition::{
    Card, Composition, DisplayMode, Image, Preview, Segment, DEFAULT_DURATION_MS, IMAGE_EXTENSIONS,
};
use media::{Asset, Media, Trim};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard,
    },
};
use tauri::{
    http::{Request, Response, StatusCode},
    ipc::Channel,
    AppHandle, Manager, State, WebviewWindow,
};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
use uuid::Uuid;

const PROJECT_LIMIT: u64 = 16 * 1024;
const RANGE_LIMIT: u64 = 1024 * 1024;
#[cfg(test)]
#[path = "studio_isolation_qa.rs"]
pub(crate) mod isolation_qa;
#[cfg(test)]
#[path = "studio_recovery_qa.rs"]
pub(crate) mod recovery_qa;
#[cfg(test)]
#[path = "studio_stability_qa.rs"]
mod stability_qa;

const STAGE: &str = ".xen-studio-stage-";

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Project {
    schema_version: u32,
    source_name: String,
    source_identity: FileIdentity,
    trim: Trim,
    #[serde(default)]
    intro: Option<Card>,
    #[serde(default)]
    outro: Option<Card>,
    #[serde(default)]
    export_preset: ExportPreset,
}

struct Location {
    path: PathBuf,
    identity: FileIdentity,
}

#[derive(Default)]
struct Session {
    location: Option<Location>,
    project: Option<Project>,
    asset: Option<Arc<Asset>>,
    images: [Option<Arc<Image>>; 2],
    composed: Option<Preview>,
    recovery_notice: Option<String>,
    dirty: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct View {
    project_name: String,
    source_name: Option<String>,
    has_location: bool,
    dirty: bool,
    media: Option<Media>,
    trim: Option<Trim>,
    preview_url: Option<String>,
    intro: Option<CardView>,
    outro: Option<CardView>,
    composition: Option<CompositionView>,
    #[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
    worker_diagnostic: Option<&'static str>,
    recovery_notice: Option<String>,
}

impl Session {
    fn view(&self) -> View {
        View {
            project_name: self
                .location
                .as_ref()
                .and_then(|location| location.path.file_stem())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Untitled project".into()),
            source_name: self
                .project
                .as_ref()
                .map(|project| project.source_name.clone()),
            has_location: self.location.is_some(),
            dirty: self.dirty,
            intro: self.card_view(Slot::Intro),
            outro: self.card_view(Slot::Outro),
            composition: self.composed.as_ref().map(|preview| CompositionView {
                url: format!("http://xen-preview.localhost/{}", preview.id),
                segments: preview.segments.clone(),
            }),
            recovery_notice: self.recovery_notice.clone(),
            #[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
            worker_diagnostic: worker::diagnostic(),
            media: self.asset.as_ref().map(|asset| asset.media.clone()),
            trim: self.project.as_ref().map(|project| project.trim),
            preview_url: self
                .asset
                .as_ref()
                .map(|asset| format!("http://xen-preview.localhost/{}", asset.id)),
        }
    }

    fn can_replace(&self, discard: bool) -> Result<(), String> {
        if self.dirty && !discard {
            Err("Save or discard the current project first.".into())
        } else {
            Ok(())
        }
    }

    fn set_trim(&mut self, trim: Trim) -> Result<(), String> {
        let project = self.project.as_mut().ok_or("Import a video first.")?;
        if project.trim != trim {
            self.dirty = true;
            self.composed = None;
        }
        project.trim = trim;
        Ok(())
    }
}

pub(crate) struct Studio {
    session: Mutex<Session>,
    work: Mutex<Option<Arc<AtomicBool>>>,
    allow_close: AtomicBool,
    draft_dirty: AtomicBool,
    recovery: PathBuf,
    preview_cache: PathBuf,
}

impl Studio {
    pub(crate) fn new(root: &Path) -> Self {
        let preview_cache = root.join("studio-previews");
        let recovery = root.join("studio-export-recovery.json");
        let mut recovery_notice = None;
        if media::is_local(root) {
            let _ = fs::create_dir_all(&preview_cache);
            clean_previews(&preview_cache);
            recovery_notice = recover_and_record(&recovery);
            #[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
            if let Some(worker_error) = worker::configure(root) {
                recovery_notice = Some(match recovery_notice {
                    Some(notice) => format!("{notice} {worker_error}"),
                    None => worker_error,
                });
            }
        }
        Self {
            session: Mutex::new(Session {
                recovery_notice,
                ..Session::default()
            }),
            work: Mutex::new(None),
            allow_close: AtomicBool::new(false),
            draft_dirty: AtomicBool::new(false),
            recovery,
            preview_cache,
        }
    }

    fn session(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.session
            .lock()
            .map_err(|_| "Studio project state is unavailable.".into())
    }

    fn begin<'a>(&'a self, app: &AppState) -> Result<Work<'a>, String> {
        let worker = app.begin_work()?;
        let mut state = self
            .work
            .lock()
            .map_err(|_| "Studio job state is unavailable.")?;
        if state.is_some() {
            return Err("Studio is already working on a file.".into());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        *state = Some(Arc::clone(&cancel));
        if app.shutdown.load(Ordering::SeqCst) {
            *state = None;
            return Err("XEN is closing.".into());
        }
        Ok(Work {
            studio: self,
            cancel,
            _worker: worker,
        })
    }

    pub(crate) fn cancel(&self) -> bool {
        self.work
            .lock()
            .ok()
            .and_then(|work| work.as_ref().cloned())
            .is_some_and(|cancel| {
                cancel.store(true, Ordering::Release);
                true
            })
    }

    pub(crate) fn protect_close(&self) -> bool {
        !self.allow_close.swap(false, Ordering::AcqRel)
            && (self.draft_dirty.load(Ordering::Acquire)
                || self.session.lock().is_ok_and(|session| session.dirty))
    }
}

struct Work<'a> {
    studio: &'a Studio,
    cancel: Arc<AtomicBool>,
    _worker: Worker,
}
impl Drop for Work<'_> {
    fn drop(&mut self) {
        if let Ok(mut slot) = self.studio.work.lock() {
            *slot = None;
        }
    }
}

async fn choose(
    builder: FileDialogBuilder<tauri::Wry>,
    save: bool,
) -> Result<Option<PathBuf>, String> {
    let (send, read) = tokio::sync::oneshot::channel();
    let callback = move |file| {
        let _ = send.send(file);
    };
    if save {
        builder.save_file(callback);
    } else {
        builder.pick_file(callback);
    }
    read.await
        .map_err(|_| "The file picker closed unexpectedly.")?
        .map(|file| {
            file.into_path()
                .map_err(|_| "Use the picker to select a local file.".to_string())
        })
        .transpose()
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(PROJECT_LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|_| "The selected project file is missing or unreadable.")?;
    if bytes.len() as u64 > PROJECT_LIMIT {
        return Err("The project file exceeds Studio's size limit.".into());
    }
    serde_json::from_slice(&bytes)
        .map_err(|_| "The project file is damaged or uses an unsupported format.".into())
}

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name.encode_utf16().count() <= 255
        && !name
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '/' | '\\' | ':'))
}

fn validate_project(project: &Project) -> Result<(), String> {
    if !matches!(project.schema_version, 1 | 2)
        || (project.schema_version == 1 && (project.intro.is_some() || project.outro.is_some()))
    {
        return Err("This project version is not supported by XEN.".into());
    }
    if [&project.intro, &project.outro]
        .into_iter()
        .flatten()
        .any(|card| !safe_name(&card.name) || !Card::valid_duration(card.duration_ms))
    {
        return Err("The project contains an invalid image or duration.".into());
    }
    if !safe_name(&project.source_name)
        || project.trim.start_us < 0
        || project.trim.end_us <= project.trim.start_us
        || project.trim.end_us > 3_600_000_000
    {
        return Err("The project contains an invalid source reference or trim range.".into());
    }
    Ok(())
}

fn write_json(path: &Path, value: &impl Serialize, overwrite: bool) -> Result<(), String> {
    write_json_checked(path, value, overwrite, || Ok(()))
}

fn write_json_checked(
    path: &Path,
    value: &impl Serialize,
    overwrite: bool,
    before_replace: impl FnOnce() -> std::io::Result<()>,
) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or("Choose a file inside an existing folder.")?;
    let write = || -> std::io::Result<()> {
        let mut file = tempfile::Builder::new()
            .prefix(".xen-save-")
            .tempfile_in(parent)?;
        let bytes = serde_json::to_vec(value)?;
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("xenproj"))
        {
            let middle = bytes.len() / 2;
            file.write_all(&bytes[..middle])?;
            #[cfg(test)]
            recovery_qa::checkpoint("project-writing", 0).map_err(std::io::Error::other)?;
            file.write_all(&bytes[middle..])?;
        } else {
            file.write_all(&bytes)?;
        }
        file.flush()?;
        file.as_file().sync_all()?;
        before_replace()?;
        if overwrite {
            file.persist(path)?;
        } else {
            file.persist_noclobber(path)?;
        }
        Ok(())
    };
    write().map_err(|error| format!("Could not save the file. {error}"))
}

fn is_stage_name(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix).is_some_and(|suffix| {
        suffix.len() == 6 && suffix.bytes().all(|byte| byte.is_ascii_alphanumeric())
    })
}

fn ordinary_dir(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|info| info.is_dir() && info.file_attributes() & 0x400 == 0)
}

fn clean_previews(directory: &Path) {
    if !ordinary_dir(directory) {
        return;
    }
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|name| is_stage_name(name, "xen-preview-"))
                && ordinary_dir(&entry.path())
            {
                let preview = entry.path().join("preview.mp4");
                if fs::symlink_metadata(&preview)
                    .is_ok_and(|info| info.is_file() && info.file_attributes() & 0x400 == 0)
                {
                    let _ = fs::remove_file(preview);
                }
                let normalized = entry.path().join("preview.png");
                if fs::symlink_metadata(&normalized)
                    .is_ok_and(|info| info.is_file() && info.file_attributes() & 0x400 == 0)
                {
                    let _ = fs::remove_file(normalized);
                }
                let _ = fs::remove_dir(entry.path());
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExportRecovery {
    stage: PathBuf,
    #[serde(default)]
    destination: Option<PathBuf>,
    #[serde(default)]
    verified: Option<FileIdentity>,
}

fn recover_and_record(recovery: &Path) -> Option<String> {
    let message = recover_export(recovery)?;
    let record = recovery.with_file_name("studio-export-recovery-last.json");
    if let Err(error) = write_json(&record, &serde_json::json!({ "message": &message }), true) {
        return Some(format!(
            "{message} The local recovery log could not be written. {error}"
        ));
    }
    Some(message)
}

fn recover_export(recovery: &Path) -> Option<String> {
    if !recovery.exists() || !media::is_local(recovery) {
        return None;
    }
    let Ok(journal) = read_json::<ExportRecovery>(recovery) else {
        return Some("An export recovery record could not be read. Review your export folder before retrying.".into());
    };
    let stage = journal.stage;
    let valid_stage = media::is_local(&stage)
        && stage
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                is_stage_name(name, STAGE)
                    || name.strip_prefix(STAGE).is_some_and(|id| {
                        id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
                    })
            });
    if !valid_stage {
        return Some("An unfamiliar export staging path was left untouched.".into());
    }
    let published = journal
        .destination
        .as_ref()
        .zip(journal.verified.as_ref())
        .is_some_and(|(destination, identity)| {
            media::is_local(destination)
                && destination.parent() == stage.parent()
                && destination
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("mp4"))
                && FileIdentity::read(destination).ok().as_ref() == Some(identity)
        });
    if stage.exists() {
        if !ordinary_dir(&stage) || dunce::canonicalize(&stage).ok().as_ref() != Some(&stage) {
            return Some("An unfamiliar export staging directory was left untouched.".into());
        }
        let valid_contents = fs::read_dir(&stage).is_ok_and(|mut entries| match entries.next() {
            None => true,
            Some(Ok(entry)) => {
                entry.file_name() == "render.mp4"
                    && entries.next().is_none()
                    && fs::symlink_metadata(entry.path())
                        .is_ok_and(|meta| meta.is_file() && meta.file_attributes() & 0x400 == 0)
            }
            _ => false,
        });
        if !valid_contents {
            return Some("Unexpected files in Studio staging were left untouched. Review the export folder before retrying.".into());
        }
        if fs::remove_dir(&stage).is_err() {
            let quarantine = stage.with_file_name(format!(
                ".xen-studio-interrupted-{}",
                Uuid::new_v4().simple()
            ));
            if crate::engine::move_without_replacing(&stage, &quarantine).is_err() {
                return Some("Interrupted export staging could not be isolated. Review the selected output folder before retrying.".into());
            }
        }
    }
    if fs::remove_file(recovery).is_err() {
        return Some(
            "Studio could not clear its recovery record. Review the export folder before retrying."
                .into(),
        );
    }
    Some(if published {
        "The previous verified export was already published. XEN kept the completed file.".into()
    } else {
        "The previous export was interrupted. Any remaining stage was isolated. Review the project and export again when ready.".into()
    })
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Slot {
    Intro,
    Outro,
}

impl Slot {
    fn index(self) -> usize {
        match self {
            Self::Intro => 0,
            Self::Outro => 1,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Intro => "intro",
            Self::Outro => "outro",
        }
    }
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum ExportPreset {
    #[default]
    H264Mp4,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CardView {
    name: String,
    duration_ms: u32,
    mode: DisplayMode,
    image_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CompositionView {
    url: String,
    segments: Vec<Segment>,
}

impl Project {
    fn card(&self, slot: Slot) -> &Option<Card> {
        match slot {
            Slot::Intro => &self.intro,
            Slot::Outro => &self.outro,
        }
    }

    fn card_mut(&mut self, slot: Slot) -> &mut Option<Card> {
        match slot {
            Slot::Intro => &mut self.intro,
            Slot::Outro => &mut self.outro,
        }
    }
}

impl Session {
    fn card_view(&self, slot: Slot) -> Option<CardView> {
        let card = self.project.as_ref()?.card(slot).as_ref()?;
        Some(CardView {
            name: card.name.clone(),
            duration_ms: card.duration_ms,
            mode: card.mode,
            image_url: self.images[slot.index()]
                .as_ref()
                .map(|image| format!("http://xen-preview.localhost/{}", image.id)),
        })
    }

    fn composition(&self) -> Result<Composition, String> {
        let project = self.project.as_ref().ok_or("Import a video first.")?;
        let load = |slot: Slot| {
            project
                .card(slot)
                .as_ref()
                .map(|card| {
                    self.images[slot.index()]
                        .clone()
                        .map(|image| (image, card.clone()))
                        .ok_or_else(|| {
                            format!(
                                "Locate the original {} image before continuing.",
                                slot.name()
                            )
                        })
                })
                .transpose()
        };
        Ok(Composition {
            intro: load(Slot::Intro)?,
            outro: load(Slot::Outro)?,
        })
    }
}

#[tauri::command]
pub(crate) async fn studio_card_pick(
    slot: Slot,
    relink: bool,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    let work = studio.begin(&app)?;
    let saved = {
        let session = studio.session()?;
        let project = session
            .project
            .as_ref()
            .ok_or("Import or open a video project first.")?;
        if relink {
            Some(
                project
                    .card(slot)
                    .clone()
                    .ok_or("There is no saved image to locate.")?,
            )
        } else {
            None
        }
    };
    let mut picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(format!(
            "{} {} image",
            if relink { "Locate" } else { "Choose" },
            slot.name()
        ))
        .add_filter("Still images", IMAGE_EXTENSIONS);
    if let Some(card) = &saved {
        picker = picker.set_file_name(&card.name);
        if let Some(parent) = studio
            .session()?
            .location
            .as_ref()
            .and_then(|location| location.path.parent())
        {
            picker = picker.set_directory(parent);
        }
    }
    let Some(path) = choose(picker, false).await? else {
        return Ok(None);
    };
    let expected = saved.as_ref().map(|card| card.identity.clone());
    let cancel = Arc::clone(&work.cancel);
    let cache = studio.preview_cache.clone();
    let image = tauri::async_runtime::spawn_blocking(move || {
        media::composition::load_image(&path, expected.as_ref(), &cache, &cancel)
    })
    .await
    .map_err(|_| "The image worker stopped unexpectedly.")??;
    let mut session = studio.session()?;
    if !relink {
        let project = session
            .project
            .as_mut()
            .ok_or("Import or open a project first.")?;
        let target = project.card_mut(slot);
        let (duration_ms, mode) = target
            .as_ref()
            .map(|card| (card.duration_ms, card.mode))
            .unwrap_or((DEFAULT_DURATION_MS, DisplayMode::Fit));
        let name = image
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| safe_name(name))
            .ok_or("Choose an image with a valid filename.")?;
        *target = Some(Card {
            name: name.into(),
            identity: image.identity.clone(),
            duration_ms,
            mode,
        });
        session.dirty = true;
    }
    session.images[slot.index()] = Some(Arc::new(image));
    session.composed = None;
    Ok(Some(session.view()))
}

#[tauri::command]
pub(crate) fn studio_card_edit(
    slot: Slot,
    settings: Option<CardSettings>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let _work = studio.begin(&app)?;
    let mut session = studio.session()?;
    let project = session.project.as_mut().ok_or("Open a project first.")?;
    let card = project.card_mut(slot);
    if let Some(settings) = settings {
        if !Card::valid_duration(settings.duration_ms) {
            return Err("Set the image duration between 0.1 and 30 seconds.".into());
        }
        let card = card.as_mut().ok_or("Add an image first.")?;
        if card.duration_ms == settings.duration_ms && card.mode == settings.mode {
            return Ok(session.view());
        }
        card.duration_ms = settings.duration_ms;
        card.mode = settings.mode;
    } else {
        if card.take().is_none() {
            return Ok(session.view());
        }
        session.images[slot.index()] = None;
    }
    session.dirty = true;
    session.composed = None;
    Ok(session.view())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CardSettings {
    duration_ms: u32,
    mode: DisplayMode,
}

#[tauri::command]
pub(crate) async fn studio_composition_preview(
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let work = studio.begin(&app)?;
    let (asset, trim, composition) = {
        let session = studio.session()?;
        if session.composed.is_some() {
            return Ok(session.view());
        }
        (
            session
                .asset
                .clone()
                .ok_or("Locate the source video first.")?,
            session
                .project
                .as_ref()
                .ok_or("Open a project first.")?
                .trim,
            session.composition()?,
        )
    };
    if !composition.has_cards() {
        return Err("Add an intro or outro image first.".into());
    }
    let cancel = Arc::clone(&work.cancel);
    let cache = studio.preview_cache.clone();
    let preview = tauri::async_runtime::spawn_blocking(move || {
        media::composition::preview(&asset, trim, &composition, &cache, &cancel)
    })
    .await
    .map_err(|_| "The preview worker stopped unexpectedly.")??;
    let mut session = studio.session()?;
    session.composed = Some(preview);
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_draft_dirty(dirty: bool, studio: State<'_, Studio>) {
    studio.draft_dirty.store(dirty, Ordering::Release);
}
#[tauri::command]
pub(crate) fn studio_snapshot(studio: State<'_, Studio>) -> Result<View, String> {
    Ok(studio.session()?.view())
}

#[tauri::command]
pub(crate) fn studio_new(
    discard: bool,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let _work = studio.begin(&app)?;
    let mut session = studio.session()?;
    session.can_replace(discard)?;
    *session = Session::default();
    Ok(session.view())
}

#[tauri::command]
pub(crate) async fn studio_import(
    relink: bool,
    discard: bool,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    let work = studio.begin(&app)?;
    let project = {
        let session = studio.session()?;
        if relink {
            Some(
                session
                    .project
                    .clone()
                    .ok_or("Open a project before locating its source.")?,
            )
        } else {
            session.can_replace(discard)?;
            None
        }
    };
    let mut picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(if relink {
            "Locate source video"
        } else {
            "Import video"
        })
        .add_filter("Video", media::EXTENSIONS);
    if let Some(saved) = &project {
        picker = picker.set_file_name(&saved.source_name);
        if let Some(location) = &studio.session()?.location {
            if let Some(parent) = location.path.parent() {
                picker = picker.set_directory(parent);
            }
        }
    }
    let Some(path) = choose(picker, false).await? else {
        return Ok(None);
    };
    let cancel = Arc::clone(&work.cancel);
    let expected = project.as_ref().map(|p| p.source_identity.clone());
    let cache = studio.preview_cache.clone();
    let asset = tauri::async_runtime::spawn_blocking(move || {
        media::inspect(&path, expected.as_ref(), &cache, &cancel)
    })
    .await
    .map_err(|_| "The video import worker stopped unexpectedly.")??;
    let mut session = studio.session()?;
    if let Some(saved) = project {
        if asset.snap(saved.trim)? != saved.trim {
            return Err("The saved trim boundaries do not match the source frames.".into());
        }
    } else {
        *session = Session {
            project: Some(Project {
                schema_version: 2,
                source_name: asset.media.filename.clone(),
                source_identity: asset.identity.clone(),
                trim: asset.full(),
                intro: None,
                outro: None,
                export_preset: ExportPreset::default(),
            }),
            dirty: true,
            ..Session::default()
        };
    }
    session.asset = Some(Arc::new(asset));
    Ok(Some(session.view()))
}

#[tauri::command]
pub(crate) async fn studio_open(
    discard: bool,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    let _work = studio.begin(&app)?;
    studio.session()?.can_replace(discard)?;
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Open XEN project")
        .add_filter("XEN project", &["xenproj"]);
    let Some(path) = choose(picker, false).await? else {
        return Ok(None);
    };
    let path = media::target(&path, "xenproj")?;
    let path = media::local_file(&path)?;
    let identity =
        FileIdentity::read(&path).map_err(|_| "Could not identify the selected project.")?;
    let project: Project = read_json(&path)?;
    validate_project(&project)?;
    let mut session = studio.session()?;
    // An already granted source can remain attached. A project loaded from disk
    // never authorizes opening a media path on its own.
    let asset = session
        .asset
        .as_ref()
        .filter(|asset| asset.identity == project.source_identity)
        .filter(|asset| asset.snap(project.trim).ok() == Some(project.trim))
        .cloned();
    *session = Session {
        location: Some(Location { path, identity }),
        project: Some(project),
        asset,
        ..Session::default()
    };
    Ok(Some(session.view()))
}

#[tauri::command]
pub(crate) async fn studio_save(
    save_as: bool,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    let _work = studio.begin(&app)?;
    let (mut project, location) = {
        let session = studio.session()?;
        let project = session
            .project
            .clone()
            .ok_or("Import a video before saving a project.")?;
        let location = session
            .location
            .as_ref()
            .map(|location| (location.path.clone(), location.identity.clone()));
        (project, location)
    };
    let (path, expected) = match (location, save_as) {
        (Some((path, identity)), false) => {
            if FileIdentity::read(&path).ok().as_ref() != Some(&identity) {
                return Err(
                    "The project on disk has changed. Use Save As to create a new copy.".into(),
                );
            }
            (path, Some(identity))
        }
        _ => {
            let picker = window
                .dialog()
                .file()
                .set_parent(&window)
                .set_title("Save XEN project")
                .set_file_name("Untitled.xenproj")
                .add_filter("XEN project", &["xenproj"]);
            let Some(path) = choose(picker, true).await? else {
                return Ok(None);
            };
            (media::target(&path, "xenproj")?, None)
        }
    };
    project.schema_version = 2;
    let identity = commit_project(&path, &project, expected.as_ref())?;
    let mut session = studio.session()?;
    session.project = Some(project);
    session.location = Some(Location { path, identity });
    session.dirty = false;
    Ok(Some(session.view()))
}

#[tauri::command]
pub(crate) fn studio_trim(
    trim: Trim,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let _work = studio.begin(&app)?;
    let mut session = studio.session()?;
    let aligned = session
        .asset
        .as_ref()
        .ok_or("Import or locate a source video first.")?
        .snap(trim)?;
    session.set_trim(aligned)?;
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_step(
    end: bool,
    forward: bool,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let _work = studio.begin(&app)?;
    let mut session = studio.session()?;
    let trim = session
        .project
        .as_ref()
        .ok_or("Import a video first.")?
        .trim;
    let aligned = session
        .asset
        .as_ref()
        .ok_or("Locate the project source first.")?
        .step(trim, end, forward);
    session.set_trim(aligned)?;
    Ok(session.view())
}

#[derive(Clone, Serialize)]
pub(crate) struct ExportProgress {
    phase: String,
    percent: u8,
}
#[derive(Serialize)]
pub(crate) struct ExportResult {
    filename: String,
    bytes: u64,
}

fn commit_project(
    path: &Path,
    project: &Project,
    expected: Option<&FileIdentity>,
) -> Result<FileIdentity, String> {
    validate_project(project)?;
    write_json_checked(path, project, expected.is_some(), || {
        if expected.is_some_and(|identity| FileIdentity::read(path).ok().as_ref() != Some(identity))
        {
            return Err(std::io::Error::other(
                "The project changed on disk. Use Save As to create a new copy.",
            ));
        }
        Ok(())
    })?;
    #[cfg(test)]
    recovery_qa::checkpoint("project-committed", 0)?;
    FileIdentity::read(path)
        .map_err(|_| "The project was written but its file identity could not be verified.".into())
}

fn export_to(
    asset: &Asset,
    trim: Trim,
    composition: &Composition,
    path: &Path,
    recovery: &Path,
    cancel: &AtomicBool,
    report: impl FnMut(&str, u8),
) -> Result<u64, String> {
    if recovery.exists() {
        let _ = recover_and_record(recovery);
    }
    if recovery.exists() {
        return Err("A previous Studio export needs recovery before you can export again.".into());
    }
    let parent = path.parent().ok_or("Choose a destination folder.")?;
    media::free_space(parent, 64 * 1024 * 1024)?;
    if cancel.load(Ordering::Acquire) {
        return Err(process::CANCELLED.into());
    }
    #[cfg(test)]
    recovery_qa::checkpoint("export-before-stage", 0)?;
    let stage = parent.join(format!("{STAGE}{}", Uuid::new_v4().simple()));
    let mut journal = ExportRecovery {
        stage: stage.clone(),
        destination: Some(path.into()),
        verified: None,
    };
    write_json(recovery, &journal, false)?;
    #[cfg(test)]
    recovery_qa::checkpoint("export-intent", 0)?;
    if let Err(error) = fs::create_dir(&stage) {
        let _ = fs::remove_file(recovery);
        return Err(format!(
            "Could not create an export staging folder. {error}"
        ));
    }
    let rendering = stage.join("render.mp4");
    let result = (|| {
        #[cfg(test)]
        recovery_qa::checkpoint("export-staged", 0)?;
        media::export_composition(
            asset,
            trim,
            path,
            &rendering,
            cancel,
            Some(composition),
            |identity| {
                journal.verified = Some(identity);
                write_json(recovery, &journal, true)
            },
            report,
        )
    })();
    // The final output is already outside the staging directory after publication.
    // Only the file and directory allocated for this render are eligible for removal.
    let _ = fs::remove_file(&rendering);
    if fs::remove_dir(&stage).is_ok() {
        let _ = fs::remove_file(recovery);
    }
    result
}
#[tauri::command]
pub(crate) async fn studio_export(
    progress: Channel<ExportProgress>,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<ExportResult>, String> {
    let work = studio.begin(&app)?;
    let (asset, trim, composition) = {
        let session = studio.session()?;
        (
            session
                .asset
                .clone()
                .ok_or("Import or locate a source video before exporting.")?,
            session
                .project
                .as_ref()
                .ok_or("No trim range is selected.")?
                .trim,
            session.composition()?,
        )
    };
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Export verified MP4")
        .set_file_name("XEN clip.mp4")
        .add_filter("MP4 video", &["mp4"]);
    let Some(path) = choose(picker, true).await? else {
        return Ok(None);
    };
    let path = media::target(&path, "mp4")?;
    let cancel = Arc::clone(&work.cancel);
    let recovery = studio.recovery.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let result = export_to(
            &asset,
            trim,
            &composition,
            &path,
            &recovery,
            &cancel,
            |phase, percent| {
                let _ = progress.send(ExportProgress {
                    phase: phase.into(),
                    percent,
                });
            },
        );
        let bytes = result.map_err(|error| {
            if error == process::CANCELLED {
                "Studio export cancelled.".to_string()
            } else {
                error
            }
        })?;
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Ok(Some(ExportResult { filename, bytes }))
    })
    .await
    .map_err(|_| "The export worker stopped unexpectedly.")?
}

#[tauri::command]
pub(crate) fn studio_cancel(studio: State<'_, Studio>) -> bool {
    studio.cancel()
}

#[tauri::command]
pub(crate) fn studio_exit(
    discard: bool,
    window: WebviewWindow,
    studio: State<'_, Studio>,
) -> Result<(), String> {
    studio.session()?.can_replace(discard)?;
    studio.allow_close.store(true, Ordering::Release);
    window.close().map_err(|_| "Could not close XEN.".into())
}

fn range(value: &str, size: u64) -> Option<(u64, u64)> {
    if size == 0 {
        return None;
    }
    let (start, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    if start.is_empty() {
        let count: u64 = end.parse().ok()?;
        return (count > 0).then(|| (size.saturating_sub(count.min(RANGE_LIMIT)), size - 1));
    }
    let start: u64 = start.parse().ok()?;
    let end = if end.is_empty() {
        size - 1
    } else {
        end.parse::<u64>().ok()?.min(size - 1)
    };
    if start >= size || end < start {
        return None;
    }
    Some((start, end.min(start.saturating_add(RANGE_LIMIT - 1))))
}

pub(crate) fn preview(app: &AppHandle, request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let reply = |status| {
        Response::builder()
            .status(status)
            .header("Cache-Control", "no-store")
            .body(Vec::new())
            .expect("valid preview response")
    };
    if request.method() != "GET" && request.method() != "HEAD" {
        return reply(StatusCode::METHOD_NOT_ALLOWED);
    }
    if request.uri().query().is_some() {
        return reply(StatusCode::NOT_FOUND);
    }
    let Some(id) = request
        .uri()
        .path()
        .strip_prefix('/')
        .filter(|id| id.len() == 36)
        .and_then(|id| Uuid::parse_str(id).ok())
    else {
        return reply(StatusCode::NOT_FOUND);
    };
    let studio = app.state::<Studio>();
    let opened = studio.session().ok().and_then(|session| {
        let source = session
            .asset
            .as_ref()
            .filter(|asset| asset.id == id)
            .map(|asset| (&asset.preview, "video/mp4"));
        let composed = session
            .composed
            .as_ref()
            .filter(|preview| preview.id == id)
            .map(|preview| (&preview.path, "video/mp4"));
        let image = session
            .images
            .iter()
            .flatten()
            .find(|image| image.id == id)
            .map(|image| (&image.normalized, "image/png"));
        let (path, content_type) = source.or(composed).or(image)?;
        File::open(path).ok().map(|file| (file, content_type))
    });
    let Some((mut file, content_type)) = opened else {
        return reply(StatusCode::NOT_FOUND);
    };
    let Ok(size) = file.metadata().map(|meta| meta.len()) else {
        return reply(StatusCode::NOT_FOUND);
    };
    if size == 0 || size >= media::PREVIEW_LIMIT {
        return reply(StatusCode::NOT_FOUND);
    }
    let response = Response::builder()
        .header("Content-Type", content_type)
        .header("Accept-Ranges", "bytes")
        .header("Cache-Control", "no-store")
        .header("X-Content-Type-Options", "nosniff");
    if request.method() == "HEAD" {
        return response
            .header("Content-Length", size)
            .body(Vec::new())
            .expect("valid preview headers");
    }
    let selected = request.headers().get("range");
    let (response, start, end) = match selected {
        Some(header) => match header.to_str().ok().and_then(|value| range(value, size)) {
            Some((start, end)) => (
                response
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header("Content-Range", format!("bytes {start}-{end}/{size}")),
                start,
                end,
            ),
            None => {
                return response
                    .status(StatusCode::RANGE_NOT_SATISFIABLE)
                    .header("Content-Range", format!("bytes */{size}"))
                    .body(Vec::new())
                    .expect("valid preview range")
            }
        },
        None => (response, 0, size - 1),
    };
    let count = end + 1 - start;
    let mut content = vec![0; count as usize];
    if file
        .seek(SeekFrom::Start(start))
        .and_then(|_| file.read_exact(&mut content))
        .is_err()
    {
        return reply(StatusCode::INTERNAL_SERVER_ERROR);
    }
    response
        .header("Content-Length", count)
        .body(content)
        .expect("valid preview payload")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_ranges_are_bounded_and_reject_multiple_or_invalid_requests() {
        assert_eq!(range("bytes=4-7", 10), Some((4, 7)));
        assert_eq!(range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(range("bytes=0-", 2_000_000), Some((0, RANGE_LIMIT - 1)));
        for wrong in [
            "bytes=-0",
            "bytes=99-",
            "bytes=0-1,4-5",
            "bytes=7-6",
            "invalid",
        ] {
            assert_eq!(range(wrong, 10), None, "{wrong}");
        }
    }

    #[test]
    fn project_names_do_not_grant_filesystem_paths() {
        assert!(safe_name("My video 雨.mp4"));
        for name in [
            "../clip.mov",
            "C:\\clip.mov",
            "file:stream",
            "..",
            "bad\nname",
        ] {
            assert!(!safe_name(name));
        }
    }

    #[test]
    fn export_recovery_only_retains_completed_output_with_a_matching_receipt() {
        let root = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(root.path()).unwrap();
        let journal = root.join("recovery.json");
        let destination = root.join("Result.mp4");
        for (has_stage_file, has_receipt, publish) in [
            (false, false, false),
            (true, false, false),
            (true, true, false),
            (true, true, true),
        ] {
            let stage = tempfile::Builder::new()
                .prefix(STAGE)
                .tempdir_in(&root)
                .unwrap()
                .keep();
            let render = stage.join("render.mp4");
            if has_stage_file {
                fs::write(&render, b"test payload").unwrap();
            }
            let verified = has_receipt.then(|| FileIdentity::read(&render).unwrap());
            write_json(
                &journal,
                &ExportRecovery {
                    stage: stage.clone(),
                    destination: Some(destination.clone()),
                    verified,
                },
                false,
            )
            .unwrap();
            if publish {
                crate::engine::move_without_replacing(&render, &destination).unwrap();
            }
            let notice = recover_export(&journal).unwrap();
            assert_eq!(notice.contains("already published"), publish);
            assert!(!stage.exists());
            assert!(!journal.exists());
            assert_eq!(destination.exists(), publish);
            if publish {
                assert_eq!(fs::read(&destination).unwrap(), b"test payload");
            }
        }
        let quarantined = fs::read_dir(&root)
            .unwrap()
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".xen-studio-interrupted-")
            })
            .collect::<Vec<_>>();
        assert_eq!(quarantined.len(), 2);
        for entry in quarantined {
            assert_eq!(
                fs::read(entry.path().join("render.mp4")).unwrap(),
                b"test payload"
            );
        }
    }
    #[test]
    fn legacy_project_defaults_cards_and_preset_and_can_upgrade() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("Old.mp4");
        fs::write(&source, b"source identity fixture").unwrap();
        let identity = FileIdentity::read(&source).unwrap();
        let legacy = serde_json::json!({
            "schemaVersion": 1, "sourceName": "Old.mp4", "sourceIdentity": identity,
            "trim": {"startUs": 1000000, "endUs": 3500000}
        });
        let mut project: Project = serde_json::from_value(legacy).unwrap();
        validate_project(&project).unwrap();
        assert!(project.intro.is_none() && project.outro.is_none());
        project.schema_version = 2;
        validate_project(&project).unwrap();
        let upgraded = serde_json::to_value(project).unwrap();
        assert_eq!(upgraded["exportPreset"], "h264Mp4");
        assert_eq!(upgraded["trim"]["endUs"], 3_500_000);
    }
    #[test]
    fn project_storage_rejects_corruption_and_preserves_existing_files() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("Test project.xenproj");
        fs::write(&path, b"{invalid").unwrap();
        assert!(read_json::<Project>(&path).is_err());
        let fixture = serde_json::json!({"schemaVersion": 1});
        assert!(write_json(&path, &fixture, false).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"{invalid");
        write_json(&path, &fixture, true).unwrap();
        assert_eq!(read_json::<serde_json::Value>(&path).unwrap(), fixture);
        assert!(media::local_file(&root.path().join("missing.mp4"))
            .unwrap_err()
            .contains("missing"));
        assert!(!ordinary_dir(&path));
    }
}
