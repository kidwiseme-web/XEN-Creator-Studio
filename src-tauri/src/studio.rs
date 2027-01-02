#[path = "media_library.rs"]
pub(crate) mod library;

#[cfg(all(
    feature = "studio-appcontainer",
    any(debug_assertions, feature = "installed")
))]
#[path = "studio_worker.rs"]
mod worker;

#[cfg(all(
    feature = "studio-appcontainer",
    any(debug_assertions, feature = "installed")
))]
#[path = "studio_voice.rs"]
pub(crate) mod voice;

#[cfg(all(
    feature = "studio-appcontainer",
    any(debug_assertions, feature = "installed")
))]
#[path = "studio_transcription.rs"]
pub(crate) mod transcription;

const CANCELLED: &str = "Studio operation cancelled.";

fn run_worker(
    exe: &Path,
    args: &[String],
    output: Option<&Path>,
    cancel: &AtomicBool,
    timeout: Option<std::time::Duration>,
    lines: impl FnMut(&str),
) -> Result<(), String> {
    #[cfg(all(
        feature = "studio-appcontainer",
        any(debug_assertions, feature = "installed")
    ))]
    if let Some(broker) = worker::active()? {
        return broker.execute(exe, args, output, cancel, timeout, lines);
    }
    let _ = output;
    process::run(exe, args, cancel, timeout, lines).map_err(|error| {
        if error == process::CANCELLED {
            CANCELLED.into()
        } else {
            error
        }
    })
}

fn run_caption_render(
    exe: &Path,
    args: &[String],
    output: &Path,
    ass: Option<&str>,
    cancel: &AtomicBool,
    timeout: std::time::Duration,
    lines: impl FnMut(&str),
) -> Result<(), String> {
    if let Some(ass) = ass {
        #[cfg(all(
            feature = "studio-appcontainer",
            any(debug_assertions, feature = "installed")
        ))]
        if let Some(worker) = worker::active()? {
            return worker.execute_captioned(exe, args, output, ass, cancel, timeout, lines);
        }
        let _ = ass;
        return Err("Burned-in captions require the isolated Studio worker.".into());
    }
    run_worker(exe, args, Some(output), cancel, Some(timeout), lines)
}

use crate::{admin, guardian::{self, DataOperation, Outcome}, process, queue_store::FileIdentity, AppState, Tools, Worker};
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

const PROJECT_LIMIT: u64 = 160 * 1024;
#[path = "studio_sequence.rs"]
mod sequence;
#[path = "studio_catalog.rs"]
pub(crate) mod catalog;
#[path = "studio_history.rs"]
pub(crate) mod history;
#[path = "studio_portability.rs"]
pub(crate) mod portability;
#[path = "studio_templates.rs"]
pub(crate) mod templates;
#[path = "studio_custom_templates.rs"]
pub(crate) mod custom_templates;
#[path = "studio_workflows.rs"]
pub(crate) mod workflows;
pub(crate) use sequence::{Overlay, OverlayPosition, OverlayRole};
use sequence::{read_project, validate_project, Clip, Project, MAX_CLIPS};
#[path = "studio_audio.rs"]
pub(crate) mod audio;
#[path = "studio_captions.rs"]
pub(crate) mod captions;
#[path = "studio_translation.rs"]
pub(crate) mod translation;
#[path = "studio_logo.rs"]
pub(crate) mod logo;
#[path = "studio_redact.rs"]
pub(crate) mod redact;
#[path = "studio_transitions.rs"]
pub(crate) mod transitions;
#[path = "studio_reframe.rs"]
pub(crate) mod reframe;
#[path = "studio_thumbnail.rs"]
pub(crate) mod thumbnail;
#[path = "studio_package.rs"]
pub(crate) mod package;
#[path = "studio_clipfinder.rs"]
pub(crate) mod clipfinder;
#[path = "studio_highlights.rs"]
pub(crate) mod highlights;
#[path = "studio_styledcaptions.rs"]
pub(crate) mod styledcaptions;
#[path = "studio_textedit.rs"]
pub(crate) mod textedit;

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

struct Location {
    path: PathBuf,
    identity: FileIdentity,
}

#[derive(Default)]
struct Session {
    location: Option<Location>,
    project: Option<Project>,
    saved: Option<Project>,
    undo: std::collections::VecDeque<TimelineEdit>,
    redo: std::collections::VecDeque<TimelineEdit>,
    assets: Vec<Arc<Asset>>,
    audio_assets: Vec<Arc<audio::AudioAsset>>,
    selected: usize,
    images: [Option<Arc<Image>>; 2],
    logo_sources: std::collections::VecDeque<Arc<Image>>,
    overlay_sources: Vec<Arc<Image>>,
    composed: Option<Preview>,
    reframe: Option<reframe::Cached>,
    recovery_notice: Option<String>,
    catalog_notice: Option<String>,
    dirty: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct View {
    project_name: String,
    production: Option<templates::ProductionView>,
    clips: Vec<ClipView>,
    selected_clip_id: Option<Uuid>,
    sequence_duration_us: i64,
    sequence_import_available: bool,
    can_export: bool,
    clip_limit: usize,
    can_undo: bool,
    audio: Option<audio::AudioView>,
    captions: Option<captions::CaptionView>,
    transitions: Vec<transitions::Transition>,
    title: Option<captions::Title>,
    overlays: Vec<OverlayView>,
    logo: Option<logo::LogoView>,
    redactions: Vec<redact::Region>,
    crop: Option<redact::Crop>,
    export_preset: ExportPreset,
    smart_reframe: bool,
    reframe: Option<reframe::ReframeView>,
    can_redo: bool,
    source_name: Option<String>,
    has_location: bool,
    dirty: bool,
    media: Option<Media>,
    trim: Option<Trim>,
    preview_url: Option<String>,
    intro: Option<CardView>,
    outro: Option<CardView>,
    composition: Option<CompositionView>,
    #[cfg(all(
        feature = "studio-appcontainer",
        any(debug_assertions, feature = "installed")
    ))]
    worker_diagnostic: Option<&'static str>,
    recovery_notice: Option<String>,
    catalog_notice: Option<String>,
    package_bytes: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClipView {
    id: Uuid,
    name: String,
    duration_us: Option<i64>,
    trimmed_duration_us: i64,
    start_us: i64,
    end_us: i64,
    linked: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OverlayView {
    pub id: Uuid,
    pub kind: String,
    pub text: Option<String>,
    pub asset: Option<String>,
    pub start_ms: Option<u32>,
    pub end_ms: Option<u32>,
    pub position: OverlayPosition,
    pub ordering: usize,
    pub enabled: bool,
    pub opacity: u8,
    pub role: OverlayRole,
    pub linked: bool,
}

pub(crate) fn overlay_timing(project: &Project, overlay: &Overlay) -> (Option<u32>, Option<u32>) {
    match overlay.role {
        OverlayRole::TitleBackground
            if overlay.start_ms.is_none() && overlay.end_ms.is_none() =>
        {
            project
                .title
                .as_ref()
                .map(|title| (Some(title.start_ms as u32), Some(title.end_ms as u32)))
                .unwrap_or((None, None))
        }
        _ => (overlay.start_ms, overlay.end_ms),
    }
}

fn shift_time_range(
    start: Option<u32>,
    end: Option<u32>,
    offset_ms: u32,
    duration_ms: u32,
) -> Option<Option<(u32, u32)>> {
    if start.is_none() && end.is_none() {
        return Some(None);
    }
    let range_end = offset_ms.saturating_add(duration_ms);
    let s = start.unwrap_or(0);
    let e = end.unwrap_or(range_end);
    if e <= offset_ms || s >= range_end {
        return None;
    }
    let ns = s.saturating_sub(offset_ms).min(duration_ms);
    let ne = e.saturating_sub(offset_ms).min(duration_ms);
    if ne <= ns { None } else { Some(Some((ns, ne))) }
}

pub(crate) struct RangeEffects {
    pub logo: Option<(Arc<Image>, logo::Settings)>,
    pub overlays: Vec<(Arc<Image>, Overlay, Option<(u32, u32)>)>,
    pub mix: Option<audio::RenderMix>,
    pub overlay_count: usize,
    pub audio_count: usize,
}

impl RangeEffects {
    pub(crate) fn audit_note(&self) -> String {
        format!(
            "shared effects: {} overlay layer(s), logo: {}, {} audio clip(s)",
            self.overlay_count,
            if self.logo.is_some() { "yes" } else { "no" },
            self.audio_count
        )
    }
}

impl Session {
    pub(crate) fn overlay_views(&self) -> Vec<OverlayView> {
        let Some(project) = self.project.as_ref() else { return Vec::new(); };
        project
            .overlays
            .iter()
            .enumerate()
            .map(|(ordering, overlay)| {
                let (start_ms, end_ms) = overlay_timing(project, overlay);
                let title_background = overlay.role == OverlayRole::TitleBackground;
                OverlayView {
                    id: overlay.id,
                    kind: if title_background { "titleBackground".into() } else { "image".into() },
                    text: if title_background {
                        project.title.as_ref().map(|title| title.text.clone())
                    } else { None },
                    asset: Some(overlay.name.clone()),
                    start_ms,
                    end_ms,
                    position: overlay.position,
                    ordering,
                    enabled: overlay.enabled,
                    opacity: overlay.opacity,
                    role: overlay.role,
                    linked: self.overlay_sources.iter().any(|image| image.identity == overlay.identity),
                }
            })
            .collect()
    }

    pub(crate) fn range_effects(&self, trim: Trim) -> Result<RangeEffects, String> {
        let project = self.project.as_ref().ok_or("Import a video first.")?;
        let clip_index = self.selected.min(project.clips.len().saturating_sub(1));
        let selected = project.clips.get(clip_index).ok_or("Import a video first.")?;
        let mut offset_ms = project.intro.as_ref().map_or(0, |card| u64::from(card.duration_ms));
        for clip in &project.clips[..clip_index] {
            offset_ms += ((clip.trim.end_us - clip.trim.start_us).max(0) as u64) / 1000;
        }
        offset_ms += ((trim.start_us - selected.trim.start_us).max(0) as u64) / 1000;
        let duration_ms = (((trim.end_us - trim.start_us).max(0) as u64) / 1000).max(1) as u32;
        let offset = offset_ms.min(u64::from(u32::MAX)) as u32;
        let frames = media::composition::video_frames(trim).max(1) as u64;
        let offset_samples = offset_ms * (audio::RATE as u64 / 1000);
        let duration_samples = frames * (audio::RATE as u64 / 30);
        let range_end_samples = offset_samples.saturating_add(duration_samples);

        let mut overlays = Vec::new();
        for overlay in &project.overlays {
            if !overlay.enabled { continue; }
            let (base_start, base_end) = overlay_timing(project, overlay);
            let Some(shifted) = shift_time_range(base_start, base_end, offset, duration_ms) else { continue; };
            let image = self
                .overlay_sources
                .iter()
                .find(|image| image.identity == overlay.identity)
                .cloned()
                .ok_or_else(|| format!("Locate {} before rendering.", overlay.name))?;
            let mut applied = overlay.clone();
            applied.start_ms = shifted.map(|(start, _)| start);
            applied.end_ms = shifted.map(|(_, end)| end);
            overlays.push((image, applied, shifted));
        }

        let logo = match self.logo_plan()? {
            Some((image, mut settings)) => {
                if let Some(shifted) = shift_time_range(settings.start_ms, settings.end_ms, offset, duration_ms) {
                    let (start, end) = match shifted {
                        Some((start, end)) => (Some(start), Some(end)),
                        None => (None, None),
                    };
                    settings.start_ms = start;
                    settings.end_ms = end;
                    Some((image, settings))
                } else { None }
            }
            None => None,
        };

        let mix = match project.audio.as_ref() {
            Some(original) => {
                let mut adjusted = original.clone();
                let mut clips = Vec::new();
                for clip in &original.clips {
                    let p = clip.placement;
                    let len = p.end.saturating_sub(p.start);
                    let clip_start = p.at;
                    let clip_end = p.at.saturating_add(len);
                    let start = clip_start.max(offset_samples);
                    let end = clip_end.min(range_end_samples);
                    if end <= start { continue; }
                    let mut next = p;
                    let cut_start = start - clip_start;
                    let cut_end = clip_end - end;
                    next.start = p.start + cut_start;
                    next.end = p.end.saturating_sub(cut_end);
                    next.at = start - offset_samples;
                    let new_len = next.end.saturating_sub(next.start);
                    next.fade_in = p.fade_in.saturating_sub(cut_start).min(new_len);
                    next.fade_out = p.fade_out.saturating_sub(cut_end).min(new_len);
                    clips.push(audio::AudioClip {
                        id: clip.id,
                        source: clip.source.clone(),
                        placement: next,
                    });
                }
                adjusted.clips = clips;
                Some(audio::sources_for(&adjusted, &self.audio_assets)?)
            }
            None => None,
        };
        let overlay_count = overlays.len();
        let audio_count = mix.as_ref().map_or(0, |mix| mix.mix.clips.len());
        Ok(RangeEffects { logo, overlays, mix, overlay_count, audio_count })
    }

    fn clip(&self) -> Option<&Clip> {
        self.project.as_ref()?.clips.get(self.selected)
    }

    fn asset_for(&self, clip: &Clip) -> Option<&Arc<Asset>> {
        self.assets.iter().find(|asset| clip.matches(asset))
    }

    fn asset(&self) -> Option<&Arc<Asset>> {
        self.asset_for(self.clip()?)
    }

    fn is_sequence(&self) -> bool {
        self.project
            .as_ref()
            .is_some_and(|project| project.clips.len() > 1)
    }

    fn view(&self) -> View {
        let asset = self.asset();
        let clips = self
            .project
            .as_ref()
            .map_or(&[][..], |project| &project.clips[..]);
        View {
            production: self.project.as_ref().and_then(templates::view),
            clips: clips
                .iter()
                .map(|clip| ClipView {
                    id: clip.id,
                    name: clip.source_name.clone(),
                    duration_us: clip
                        .duration_us
                        .or_else(|| self.asset_for(clip).map(|asset| asset.media.duration_us)),
                    trimmed_duration_us: clip.trim.end_us - clip.trim.start_us,
                    start_us: clip.trim.start_us,
                    end_us: clip.trim.end_us,
                    linked: self.asset_for(clip).is_some(),
                })
                .collect(),
            selected_clip_id: self.clip().map(|clip| clip.id),
            sequence_duration_us: clips
                .iter()
                .map(|clip| clip.trim.end_us - clip.trim.start_us)
                .sum(),
            sequence_import_available: require_sequence_worker().is_ok(),
            can_export: !clips.is_empty()
                && self.project.as_ref().is_some_and(templates::export_allowed)
                && clips.iter().all(|clip| self.asset_for(clip).is_some())
                && (!self.is_sequence() || require_sequence_worker().is_ok())
                && self.composition().is_ok()
                && self
                    .project
                    .as_ref()
                    .and_then(|project| project.audio.as_ref())
                    .is_none_or(|mix| {
                        require_sequence_worker().is_ok()
                            && audio::sources_for(mix, &self.audio_assets).is_ok()
                    })
                && self.project.as_ref().is_none_or(|project| {
                    project.overlays.iter().all(|overlay| {
                        self.overlay_sources
                            .iter()
                            .any(|image| image.identity == overlay.identity)
                    })
                }),
            clip_limit: MAX_CLIPS,
            can_undo: !self.undo.is_empty(),
            audio: self.project.as_ref().map(|project| {
                let mix = project.audio.clone().unwrap_or_default();
                let linked = mix
                    .clips
                    .iter()
                    .filter(|clip| {
                        self.audio_assets
                            .iter()
                            .any(|asset| asset.source == clip.source)
                    })
                    .map(|clip| clip.id)
                    .collect();
                audio::AudioView {
                    mix,
                    linked,
                    program_samples: audio::program_samples(project),
                    active: project.audio.is_some(),
                    intro_samples: project
                        .intro
                        .as_ref()
                        .map_or(0, |card| card.frames() as u64 * (audio::RATE / 30)),
                }
            }),
            can_redo: !self.redo.is_empty(),
            captions: self.project.as_ref().map(captions::view),
            title: self
                .project
                .as_ref()
                .and_then(|project| project.title.clone()),
            overlays: self.overlay_views(),
            logo: self.logo_view(),
            redactions: self
                .project
                .as_ref()
                .map(|project| project.redactions.clone())
                .unwrap_or_default(),
            crop: self.project.as_ref().and_then(|project| project.crop),
            transitions: self
                .project
                .as_ref()
                .map_or_else(Vec::new, |project| project.transitions.clone()),
            export_preset: self
                .project
                .as_ref()
                .map_or(ExportPreset::H264Mp4, |project| project.export_preset),
            smart_reframe: self
                .project
                .as_ref()
                .is_some_and(|project| project.smart_reframe),
            reframe: self
                .project
                .as_ref()
                .filter(|project| project.smart_reframe)
                .and_then(|_| self.current_reframe()),

            project_name: self
                .location
                .as_ref()
                .and_then(|location| location.path.file_stem())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Untitled project".into()),
            source_name: self.clip().map(|clip| clip.source_name.clone()),
            has_location: self.location.is_some(),
            dirty: self.dirty,
            intro: self.card_view(Slot::Intro),
            outro: self.card_view(Slot::Outro),
            composition: self.composed.as_ref().map(|preview| CompositionView {
                url: format!("http://xen-preview.localhost/{}", preview.id),
                segments: preview.segments.clone(),
            }),
            recovery_notice: self.recovery_notice.clone(),
            catalog_notice: self.catalog_notice.clone(),
            package_bytes: if require_sequence_worker().is_ok() { portability::estimate(self) } else { None },
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            worker_diagnostic: worker::diagnostic(),
            media: asset.map(|asset| asset.media.clone()),
            trim: self.clip().map(|clip| clip.trim),
            preview_url: asset
                .filter(|asset| asset.has_preview())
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
        let previous = self.project.clone().ok_or("Import a video first.")?;
        if previous.clips[self.selected].trim != trim {
            let mut project = previous.clone();
            project.clips[self.selected].trim = trim;
            validate_project(&project)?;
            self.project = Some(project);
            self.record_edit(Some(previous), self.selected);
        }
        Ok(())
    }
}

fn require_sequence_worker() -> Result<(), String> {
    #[cfg(all(
        feature = "studio-appcontainer",
        any(debug_assertions, feature = "installed")
    ))]
    if worker::active()?.is_some() {
        return Ok(());
    }
    Err("Multi-clip media requires the isolated Studio worker. Start the ARM64 development build with AppContainer enabled.".into())
}

pub(crate) struct Studio {
    session: Mutex<Session>,
    work: Mutex<Option<ActiveWork>>,
    allow_close: AtomicBool,
    draft_dirty: AtomicBool,
    recovery: PathBuf,
    preview_cache: PathBuf,
    catalog: Arc<catalog::Catalog>,
    history: history::History,
    portable_root: PathBuf,
    custom_templates: PathBuf,
    workflows: PathBuf,
    #[cfg(all(
        feature = "studio-appcontainer",
        any(debug_assertions, feature = "installed")
    ))]
    voice_root: PathBuf,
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
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            if let Some(worker_error) = worker::configure(root) {
                recovery_notice = Some(match recovery_notice {
                    Some(notice) => format!("{notice} {worker_error}"),
                    None => worker_error,
                });
            }
        }
        #[cfg(all(
            feature = "studio-appcontainer",
            any(debug_assertions, feature = "installed")
        ))]
        if let Err(error) = voice::recover(&root.join("voice-studio-v1"))
            .and_then(|_| transcription::recover(&root.join("transcription-v1")))
        {
            let notice = format!("Voice Studio recovery needs attention. {error}");
            recovery_notice = Some(
                recovery_notice
                    .map_or_else(|| notice.clone(), |existing| format!("{existing} {notice}")),
            );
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
            catalog: Arc::new(catalog::Catalog::new(root)),
            history: history::History::new(root),
            portable_root: root.join("studio-package-imports-v1"),
            custom_templates: root.join("studio-custom-templates-v1"),
            workflows: root.join("studio-workflows-v1"),
            #[cfg(all(
                feature = "studio-appcontainer",
                any(debug_assertions, feature = "installed")
            ))]
            voice_root: root.join("voice-studio-v1"),
        }
    }

    fn session(&self) -> Result<MutexGuard<'_, Session>, String> {
        self.session
            .lock()
            .map_err(|_| "Studio project state is unavailable.".into())
    }

    /// Source video path and trim bounds of the selected clip, for thumbnails.
    pub(super) fn thumbnail_source(&self) -> Result<(PathBuf, i64, i64), String> {
        let session = self.session()?;
        let clip = session
            .clip()
            .ok_or("Open a video in Studio first.".to_string())?;
        let asset = session
            .asset_for(clip)
            .ok_or("Locate the original video before you make a thumbnail.".to_string())?;
        Ok((asset.path.clone(), clip.trim.start_us, clip.trim.end_us))
    }

    fn begin<'a>(&'a self, app: &AppState, id: Option<u32>) -> Result<Work<'a>, String> {
        let worker = app.begin_work()?;
        let mut state = self
            .work
            .lock()
            .map_err(|_| "Studio job state is unavailable.")?;
        if state.is_some() {
            return Err("Studio is already working on a file.".into());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        *state = Some(ActiveWork {
            id,
            cancel: Arc::clone(&cancel),
        });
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
        self.cancel_work(None)
    }

    fn cancel_work(&self, id: Option<u32>) -> bool {
        self.work.lock().ok().is_some_and(|work| {
            work.as_ref()
                .filter(|work| id.is_none() || work.id == id)
                .is_some_and(|work| {
                    work.cancel.store(true, Ordering::Release);
                    true
                })
        })
    }

    pub(crate) fn protect_close(&self) -> bool {
        !self.allow_close.swap(false, Ordering::AcqRel)
            && (self.draft_dirty.load(Ordering::Acquire)
                || self.session.lock().is_ok_and(|session| session.dirty))
    }
}

struct ActiveWork {
    id: Option<u32>,
    cancel: Arc<AtomicBool>,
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

pub(crate) fn ordinary_dir(path: &Path) -> bool {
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

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ExportPreset {
    #[default]
    H264Mp4,
    Widescreen,
    Vertical,
    Portrait,
    Square,
}

impl ExportPreset {
    pub(super) fn size(self, source: (u32, u32)) -> (u32, u32) {
        match self {
            Self::H264Mp4 => source,
            Self::Widescreen => (1920, 1080),
            Self::Vertical => (1080, 1920),
            Self::Portrait => (1080, 1350),
            Self::Square => (1080, 1080),
        }
    }
}

#[tauri::command]
pub(crate) fn studio_set_production_format(
    studio: State<'_, Studio>,
    preset: ExportPreset,
) -> Result<View, String> {
    let mut session = studio.session()?;
    if studio
        .work
        .lock()
        .map_err(|_| "Studio work state is unavailable.")?
        .is_some()
    {
        return Err("Finish the active Studio job first.".into());
    }
    if preset != ExportPreset::H264Mp4 {
        require_sequence_worker()?;
    }
    let previous = session
        .project
        .clone()
        .ok_or("Open a Studio project first.")?;
    if previous.export_preset != preset {
        let mut next = previous.clone();
        next.export_preset = preset;
        if preset != ExportPreset::H264Mp4 {
            next.schema_version = next.schema_version.max(6);
        }
        validate_project(&next)?;
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_reframe_set(
    enabled: bool,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    app.set_smart_reframe(enabled)?;
    let mut session = studio.session()?;
    if studio
        .work
        .lock()
        .map_err(|_| "Studio work state is unavailable.")?
        .is_some()
    {
        return Err("Finish the active Studio job first.".into());
    }
    let previous = session
        .project
        .clone()
        .ok_or("Open a Studio project first.")?;
    if previous.smart_reframe != enabled {
        let mut next = previous.clone();
        next.smart_reframe = enabled;
        validate_project(&next)?;
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[tauri::command]
pub(crate) async fn studio_reframe_analyze(
    operation_id: Option<u32>,
    progress: Channel<ExportProgress>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let work = studio.begin(&app, operation_id)?;
    let (asset, trim, preset, key) = {
        let session = studio.session()?;
        let project = session
            .project
            .as_ref()
            .ok_or("Open a Studio project first.")?;
        if !reframe::applicable(project.export_preset) {
            return Err("Choose vertical or square production format first.".into());
        }
        let clip = session
            .clip()
            .ok_or("Import or open a video project first.")?
            .clone();
        let asset = session
            .asset_for(&clip)
            .ok_or_else(|| format!("Locate {} before analyzing smart reframe.", clip.source_name))?
            .clone();
        let trim = clip.trim;
        let preset = project.export_preset;
        let key = reframe::cache_key(&clip, &asset, preset);
        (asset, trim, preset, key)
    };
    let cancel = Arc::clone(&work.cancel);
    let view = tauri::async_runtime::spawn_blocking(move || -> Result<reframe::ReframeView, String> {
        let tools = Tools::detect()?;
        let _ = progress.send(ExportProgress {
            phase: "Analyzing smart reframe".into(),
            percent: 5,
        });
        reframe::analyze(&tools, &asset, trim, preset, &cancel, &mut |percent| {
            let _ = progress.send(ExportProgress {
                phase: "Analyzing smart reframe".into(),
                percent,
            });
        })
    })
    .await
    .map_err(|_| "The smart reframe worker stopped unexpectedly.")??;
    let mut session = studio.session()?;
    session.reframe = Some(reframe::Cached { key, view });
    Ok(session.view())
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

    fn current_reframe(&self) -> Option<reframe::ReframeView> {
        let project = self.project.as_ref()?;
        if !reframe::applicable(project.export_preset) {
            return None;
        }
        let clip = self.clip()?;
        let asset = self.asset_for(clip)?;
        let cached = self.reframe.as_ref()?;
        if cached.key == reframe::cache_key(clip, asset, project.export_preset) {
            Some(cached.view.clone())
        } else {
            None
        }
    }

    fn sequence_plan(&self) -> Result<media::sequence_export::Sequence, String> {
        require_sequence_worker()?;
        let project = self.project.as_ref().ok_or("Open a project first.")?;
        let clips = project
            .clips
            .iter()
            .map(|clip| {
                let asset = self
                    .asset_for(clip)
                    .ok_or_else(|| format!("Locate {} before rendering.", clip.source_name))?;
                Ok((asset.clone(), clip.trim))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mix = project
            .audio
            .as_ref()
            .map(|mix| audio::sources_for(mix, &self.audio_assets))
            .transpose()?;
        Ok(media::sequence_export::Sequence {
            clips,
            cards: self.composition()?,
            mix,
            captions: captions::render_captions(project)?,
            preset: project.export_preset,
            fades: transitions::plan(project)?,
            logo: self.logo_plan()?,
            overlays: self.overlay_plan()?,
            redactions: project.redactions.clone(),
            crop: project.crop,
            reframe: None,
        })
    }

    fn overlay_plan(
        &self,
    ) -> Result<Vec<(Arc<Image>, Overlay, Option<(u32, u32)>)>, String> {
        let project = self.project.as_ref().ok_or("Import a video first.")?;
        project
            .overlays
            .iter()
            .filter(|overlay| overlay.enabled)
            .map(|overlay| {
                let image = self
                    .overlay_sources
                    .iter()
                    .find(|image| image.identity == overlay.identity)
                    .cloned()
                    .ok_or_else(|| format!("Locate {} before rendering.", overlay.name))?;
                let (start, end) = overlay_timing(project, overlay);
                let range = match (start, end) {
                    (None, None) => None,
                    _ => Some((start.unwrap_or(0), end.unwrap_or(u32::MAX))),
                };
                Ok((image, overlay.clone(), range))
            })
            .collect()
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
    operation_id: Option<u32>,
    slot: Slot,
    relink: bool,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    let work = studio.begin(&app, operation_id)?;
    let saved = {
        let session = studio.session()?;
        let project = session
            .project
            .as_ref()
            .ok_or("Import or open a video project first.")?;
        if session.is_sequence() {
            require_sequence_worker()?;
        }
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
        let mut project = session
            .project
            .clone()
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
        validate_project(&project)?;
        session.project = Some(project);
        session.dirty = session.project != session.saved;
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
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    let mut project = session.project.clone().ok_or("Open a project first.")?;
    let card = project.card_mut(slot);
    if let Some(settings) = settings.as_ref() {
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
    }
    validate_project(&project)?;
    if settings.is_none() {
        session.images[slot.index()] = None;
    }
    session.project = Some(project);
    session.dirty = session.project != session.saved;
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
    operation_id: Option<u32>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let work = studio.begin(&app, operation_id)?;
    let mixed = {
        let session = studio.session()?;
        if session.composed.is_some() {
            return Ok(session.view());
        }
        session
            .project
            .as_ref()
            .filter(|project| {
                project.audio.is_some()
                    || project.logo.is_some()
                    || !project.overlays.is_empty()
                    || project.title.is_some()
                    || project.captions.is_some()
                    || !project.transitions.is_empty()
                    || project.export_preset != ExportPreset::H264Mp4
                    || !project.redactions.is_empty()
                    || project.crop.is_some()
                    || project.smart_reframe
                    || project.dub.is_some()
            })
            .map(|_| session.sequence_plan())
            .transpose()?
    };
    if let Some(plan) = mixed {
        let cancel = Arc::clone(&work.cancel);
        let cache = studio.preview_cache.clone();
        let preview = tauri::async_runtime::spawn_blocking(move || plan.preview(&cache, &cancel))
            .await
            .map_err(|_| "The mixed preview worker stopped unexpectedly.")??;
        let mut session = studio.session()?;
        if work.cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        session.composed = Some(preview);
        return Ok(session.view());
    }
    let (asset, trim, composition) = {
        let session = studio.session()?;
        if session.is_sequence() {
            return Err("Composition preview is available for single-clip projects. Select a clip to preview it.".into());
        }
        if session.composed.is_some() {
            return Ok(session.view());
        }
        (
            session
                .asset()
                .cloned()
                .ok_or("Locate the source video first.")?,
            session.clip().ok_or("Open a project first.")?.trim,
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
pub(crate) async fn studio_overlay_pick(
    window: WebviewWindow,
    studio: State<'_, Studio>,
    app: State<'_, AppState>,
    operation_id: Option<u32>,
    role: Option<OverlayRole>,
    relink: Option<Uuid>,
) -> Result<Option<View>, String> {
    require_sequence_worker()?;
    let work = studio.begin(&app, operation_id)?;
    let previous = studio
        .session()?
        .project
        .clone()
        .ok_or("Open a Studio project first.")?;
    let (title, expected) = if let Some(id) = relink {
        let overlay = previous
            .overlays
            .iter()
            .find(|overlay| overlay.id == id)
            .ok_or("The project has no such overlay.")?;
        let title = match overlay.role {
            OverlayRole::TitleBackground => "Locate original title background image",
            OverlayRole::Overlay => "Locate original overlay image",
        };
        (title, Some((overlay.identity.clone(), overlay.role)))
    } else {
        let role = role.unwrap_or(OverlayRole::Overlay);
        (match role {
            OverlayRole::TitleBackground => "Choose a title background image",
            OverlayRole::Overlay => "Choose an overlay image",
        }, None)
    };
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(title)
        .add_filter("Still images", media::composition::IMAGE_EXTENSIONS);
    let Some(path) = choose(picker, false).await? else {
        return Ok(None);
    };
    if work.cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    if let Some((identity, _)) = expected {
        let cancel = work.cancel.clone();
        let cache = studio.preview_cache.clone();
        let image = tauri::async_runtime::spawn_blocking(move || {
            media::composition::load_image(&path, Some(&identity), &cache, &cancel)
        })
        .await
        .map_err(|_| "The overlay worker stopped.")??;
        if work.cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        let mut session = studio.session()?;
        if session.project.as_ref() != Some(&previous) {
            return Err("The active project changed.".into());
        }
        session
            .overlay_sources
            .retain(|prior| prior.identity != image.identity);
        session.overlay_sources.push(Arc::new(image));
        session.composed = None;
        return Ok(Some(session.view()));
    }
    let role = role.unwrap_or(OverlayRole::Overlay);
    studio.action_add_overlay_asset(&path, role)?;
    Ok(Some(studio.session()?.view()))
}

#[tauri::command]
pub(crate) fn studio_overlay_edit(
    studio: State<'_, Studio>,
    id: Uuid,
    start_ms: Option<u32>,
    end_ms: Option<u32>,
    position: Option<OverlayPosition>,
    opacity: Option<u8>,
    enabled: Option<bool>,
) -> Result<View, String> {
    if !redact::valid_time(start_ms, end_ms) {
        return Err("The overlay end time must be after its start time.".into());
    }
    if opacity.is_some_and(|value| value > 100) {
        return Err("Overlay opacity must be from 0 to 100 percent.".into());
    }
    let mut session = studio.session()?;
    let previous = session.project.clone().ok_or("Open a Studio project first.")?;
    let mut next = previous.clone();
    let overlay = next
        .overlays
        .iter_mut()
        .find(|overlay| overlay.id == id)
        .ok_or("That overlay layer is no longer in the project.")?;
    overlay.start_ms = start_ms;
    overlay.end_ms = end_ms;
    if let Some(position) = position { overlay.position = position; }
    if let Some(opacity) = opacity { overlay.opacity = opacity; }
    if let Some(enabled) = enabled { overlay.enabled = enabled; }
    validate_project(&next)?;
    if next != previous {
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_overlay_toggle(studio: State<'_, Studio>, id: Uuid) -> Result<View, String> {
    let mut session = studio.session()?;
    let previous = session.project.clone().ok_or("Open a Studio project first.")?;
    let mut next = previous.clone();
    let overlay = next
        .overlays
        .iter_mut()
        .find(|overlay| overlay.id == id)
        .ok_or("That overlay layer is no longer in the project.")?;
    overlay.enabled = !overlay.enabled;
    validate_project(&next)?;
    session.project = Some(next);
    let selected = session.selected;
    session.record_edit(Some(previous), selected);
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_overlay_move(
    studio: State<'_, Studio>,
    id: Uuid,
    direction: String,
) -> Result<View, String> {
    let mut session = studio.session()?;
    let previous = session.project.clone().ok_or("Open a Studio project first.")?;
    let mut next = previous.clone();
    let index = next
        .overlays
        .iter()
        .position(|overlay| overlay.id == id)
        .ok_or("That overlay layer is no longer in the project.")?;
    let target = match direction.as_str() {
        "up" if index > 0 => index - 1,
        "down" if index + 1 < next.overlays.len() => index + 1,
        "up" | "down" => return Ok(session.view()),
        _ => return Err("Choose up or down to reorder overlay layers.".into()),
    };
    next.overlays.swap(index, target);
    validate_project(&next)?;
    session.project = Some(next);
    let selected = session.selected;
    session.record_edit(Some(previous), selected);
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_overlay_delete(studio: State<'_, Studio>, id: Uuid) -> Result<View, String> {
    studio.action_remove_overlay(id)?;
    Ok(studio.session()?.view())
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
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    session.can_replace(discard)?;
    *session = Session::default();
    Ok(session.view())
}

#[tauri::command]
pub(crate) async fn studio_import(
    operation_id: Option<u32>,
    relink: bool,
    discard: bool,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    let work = studio.begin(&app, operation_id)?;
    let clip = {
        let session = studio.session()?;
        if relink {
            if session.is_sequence() {
                require_sequence_worker()?;
            }
            Some(
                session
                    .clip()
                    .cloned()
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
    if let Some(saved) = &clip {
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
    let expected = clip.as_ref().map(|clip| clip.source_identity.clone());
    let lazy = relink && studio.session()?.is_sequence();
    let cache = studio.preview_cache.clone();
    let asset = tauri::async_runtime::spawn_blocking(move || {
        if lazy {
            media::inspect_source(&path, expected.as_ref(), &cache, &cancel)
        } else {
            media::inspect(&path, expected.as_ref(), &cache, &cancel)
        }
    })
    .await
    .map_err(|_| "The video import worker stopped unexpectedly.")??;
    let mut session = studio.session()?;
    if work.cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    if let Some(saved) = clip {
        if !saved.matches(&asset) {
            return Err("The saved trim or duration does not match the source video.".into());
        }
        let clips = &mut session
            .project
            .as_mut()
            .expect("relink requires a project")
            .clips;
        for clip in clips.iter_mut().filter(|clip| clip.matches(&asset)) {
            clip.duration_us = Some(asset.media.duration_us);
        }
        if let Some(saved) = &mut session.saved {
            for clip in saved.clips.iter_mut().filter(|clip| clip.matches(&asset)) {
                clip.duration_us = Some(asset.media.duration_us);
            }
        }
        session.assets.retain(|old| old.identity != asset.identity);
        session.composed = None;
    } else if let Some(previous) = session.project.as_ref()
        .filter(|project| project.production.is_some() && project.clips.is_empty()).cloned() {
        let mut project = previous.clone();
        project.clips.push(Clip::from_asset(&asset));
        validate_project(&project)?;
        session.project = Some(project);
        session.record_edit(Some(previous), 0);
    } else {
        let project = Project::single(Clip::from_asset(&asset));
        validate_project(&project)?;
        *session = Session {
            project: Some(project),
            dirty: true,
            ..Session::default()
        };
    }
    session.assets.push(Arc::new(asset));
    Ok(Some(session.view()))
}

#[tauri::command]
pub(crate) async fn studio_add_clips(
    operation_id: Option<u32>,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    require_sequence_worker()?;
    let work = studio.begin(&app, operation_id)?;
    let remaining = {
        let session = studio.session()?;
        MAX_CLIPS
            - session
                .project
                .as_ref()
                .map_or(0, |project| project.clips.len())
    };
    if remaining == 0 {
        return Err(format!(
            "Studio supports up to {MAX_CLIPS} clips per project."
        ));
    }
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Add video clips")
        .add_filter("Video", media::EXTENSIONS);
    let (send, read) = tokio::sync::oneshot::channel();
    picker.pick_files(move |files| {
        let _ = send.send(files);
    });
    let Some(files) = read
        .await
        .map_err(|_| "The file picker closed unexpectedly.")?
    else {
        return Ok(None);
    };
    if files.is_empty() {
        return Ok(None);
    }
    if files.len() > remaining {
        return Err(format!(
            "Choose at most {remaining} more clips for this project."
        ));
    }
    let paths: Vec<PathBuf> = files
        .into_iter()
        .map(|file| {
            file.into_path()
                .map_err(|_| "Use the picker to select local videos.")
        })
        .collect::<Result<_, _>>()?;
    append_clips(
        paths.into_iter().map(|path| (path, None, None)).collect(),
        &studio,
        &work,
    )
    .await
}

#[tauri::command]
pub(crate) async fn studio_add_library_clips(
    ids: Vec<Uuid>,
    operation_id: Option<u32>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
    library: State<'_, library::Library>,
) -> Result<Option<View>, String> {
    require_sequence_worker()?;
    let work = studio.begin(&app, operation_id)?;
    let remaining = MAX_CLIPS
        - studio
            .session()?
            .project
            .as_ref()
            .map_or(0, |project| project.clips.len());
    if ids.is_empty() || ids.len() > remaining {
        return Err(format!("Choose between one and {remaining} available Studio clips (maximum {MAX_CLIPS} per project)."));
    }
    let paths = ids
        .into_iter()
        .map(|id| {
            library
                .resolve(id)
                .map(|(path, identity, hold)| (path, Some(identity), Some(hold)))
        })
        .collect::<Result<Vec<_>, _>>()?;
    append_clips(paths, &studio, &work).await
}

#[tauri::command]
pub(crate) async fn studio_add_download(
    download_id: String,
    operation_id: Option<u32>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    require_sequence_worker()?;
    let path = {
        let settings = app
            .settings
            .lock()
            .map_err(|_| "Local settings are unavailable.")?;
        settings
            .history
            .iter()
            .find(|entry| entry.id == download_id)
            .map(|entry| entry.path.clone())
            .ok_or("This download is no longer in history. Add it from the Media Library instead.")?
    };
    let work = studio.begin(&app, operation_id)?;
    append_clips(vec![(path, None, None)], &studio, &work).await
}

async fn append_clips(
    paths: Vec<(PathBuf, Option<FileIdentity>, Option<File>)>,
    studio: &Studio,
    work: &Work<'_>,
) -> Result<Option<View>, String> {
    let cache = studio.preview_cache.clone();
    let cancel = Arc::clone(&work.cancel);
    let existing = studio.session()?.assets.clone();
    let imported = tauri::async_runtime::spawn_blocking(move || {
        let mut imported: Vec<Arc<Asset>> = Vec::with_capacity(paths.len());
        for (path, expected, _hold) in &paths {
            if cancel.load(Ordering::Acquire) {
                return Err(CANCELLED.into());
            }
            let path = media::local_file(path)?;
            let identity =
                FileIdentity::read(&path).map_err(|_| "Could not identify the selected video.")?;
            if expected
                .as_ref()
                .is_some_and(|expected| expected != &identity)
            {
                return Err("The selected Library video changed before import.".into());
            }
            let asset = match imported
                .iter()
                .chain(&existing)
                .find(|asset| asset.path == path && asset.identity == identity)
            {
                Some(asset) => Arc::clone(asset),
                None => Arc::new(media::inspect_source(
                    &path,
                    Some(&identity),
                    &cache,
                    &cancel,
                )?),
            };
            imported.push(asset);
        }
        Ok::<_, String>(imported)
    })
    .await
    .map_err(|_| "The video import worker stopped unexpectedly.")??;

    let mut session = studio.session()?;
    if work.cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    let previous = session.project.clone();
    let previous_selected = session.selected;
    let mut clips = imported.iter().map(|asset| Clip::from_asset(asset));
    let mut project = match &session.project {
        Some(project) => project.clone(),
        None => Project::single(clips.next().ok_or("Choose at least one video.")?),
    };
    let selected = if session.project.is_some() {
        project.clips.len()
    } else {
        0
    };
    project.clips.extend(clips);
    project.upgrade_capacity();
    validate_project(&project)?;
    for asset in imported {
        if !session
            .assets
            .iter()
            .any(|old| old.identity == asset.identity)
        {
            session.assets.push(asset);
        }
    }
    session.project = Some(project);
    session.selected = selected;
    session.record_edit(previous, previous_selected);
    Ok(Some(session.view()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ClipAction {
    Select,
    MoveEarlier,
    MoveLater,
    MoveBefore,
    Remove,
    Duplicate,
    Split,
}

#[tauri::command]
pub(crate) fn studio_edit_sequence(
    clip_id: Uuid,
    action: ClipAction,
    before: Option<Uuid>,
    split_us: Option<i64>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    session.edit_sequence(clip_id, action, before, split_us)?;
    Ok(session.view())
}

impl Session {
    fn edit_sequence(
        &mut self,
        clip_id: Uuid,
        action: ClipAction,
        before: Option<Uuid>,
        split_us: Option<i64>,
    ) -> Result<(), String> {
        let previous_project = self.project.clone().ok_or("Import a video first.")?;
        let mut next = previous_project.clone();
        let clips = &mut next.clips;
        let index = clips
            .iter()
            .position(|clip| clip.id == clip_id)
            .ok_or("This clip is no longer in the project.")?;
        let previous = clips[self.selected].id;
        let mut selected_id = previous;
        match action {
            ClipAction::Select => {
                if self.selected != index {
                    self.selected = index;
                    self.composed = None;
                }
                return Ok(());
            }
            ClipAction::MoveEarlier if index > 0 => clips.swap(index, index - 1),
            ClipAction::MoveLater if index + 1 < clips.len() => clips.swap(index, index + 1),
            ClipAction::MoveBefore => {
                if before == Some(clip_id) {
                    return Ok(());
                }
                let clip = clips.remove(index);
                let target = match before {
                    Some(target) => clips
                        .iter()
                        .position(|row| row.id == target)
                        .ok_or("The target clip is no longer in the project.")?,
                    None => clips.len(),
                };
                clips.insert(target, clip);
                selected_id = clip_id;
            }
            ClipAction::Remove if clips.len() > 1 => {
                clips.remove(index);
            }
            ClipAction::Duplicate if clips.len() < MAX_CLIPS => {
                let mut copy = clips[index].clone();
                copy.id = Uuid::new_v4();
                selected_id = copy.id;
                clips.insert(index + 1, copy);
            }
            ClipAction::Split if clips.len() < MAX_CLIPS => {
                let original = &clips[index];
                let asset = self
                    .asset_for(original)
                    .ok_or("Locate the source video before splitting.")?;
                let trim = original.trim;
                let at = split_us
                    .filter(|time| trim.start_us < *time && *time < trim.end_us)
                    .ok_or("Place the playhead inside the selected clip.")?;
                let left = asset.snap(Trim {
                    start_us: trim.start_us,
                    end_us: at,
                })?;
                let right = asset.snap(Trim {
                    start_us: at,
                    end_us: trim.end_us,
                })?;
                let mut second = original.clone();
                second.id = Uuid::new_v4();
                second.trim = right;
                selected_id = second.id;
                clips[index].trim = left;
                clips.insert(index + 1, second);
            }
            _ => {
                return Err(
                    "This edit is unavailable at the current position or sequence capacity.".into(),
                )
            }
        }
        if next.clips == previous_project.clips {
            return Ok(());
        }
        next.upgrade_capacity();
        validate_project(&next)?;
        let selected = next
            .clips
            .iter()
            .position(|clip| clip.id == selected_id)
            .unwrap_or_else(|| index.min(next.clips.len() - 1));
        let previous_selected = self.selected;
        self.project = Some(next);
        self.selected = selected;
        self.record_edit(Some(previous_project), previous_selected);
        Ok(())
    }
}

const EDIT_HISTORY_LIMIT: usize = 32;
const RETAINED_SOURCE_LIMIT: usize = MAX_CLIPS * 2;
const STUDIO_PROXY_LIMIT: usize = 3;

struct TimelineEdit {
    project: Option<Project>,
    selected: usize,
}

impl Session {
    fn record_edit(&mut self, project: Option<Project>, selected: usize) {
        self.undo.push_back(TimelineEdit { project, selected });
        if self.undo.len() > EDIT_HISTORY_LIMIT {
            self.undo.pop_front();
        }
        self.redo.clear();
        self.finish_edit();
    }

    fn finish_edit(&mut self) {
        self.dirty = self.project != self.saved;
        self.composed = None;
        self.audio_assets.retain(|asset| {
            self.project
                .iter()
                .chain(
                    self.undo
                        .iter()
                        .chain(&self.redo)
                        .filter_map(|edit| edit.project.as_ref()),
                )
                .filter_map(|project| project.audio.as_ref())
                .any(|mix| mix.clips.iter().any(|clip| clip.source == asset.source))
        });
        if self.audio_assets.len() > 24 {
            self.undo.clear();
            self.redo.clear();
            self.audio_assets.retain(|asset| {
                self.project
                    .as_ref()
                    .and_then(|project| project.audio.as_ref())
                    .is_some_and(|mix| mix.clips.iter().any(|clip| clip.source == asset.source))
            });
        }
        loop {
            let referenced = |asset: &Asset| {
                self.project
                    .iter()
                    .chain(
                        self.undo
                            .iter()
                            .chain(&self.redo)
                            .filter_map(|edit| edit.project.as_ref()),
                    )
                    .any(|project| project.clips.iter().any(|clip| clip.matches(asset)))
            };
            self.assets.retain(|asset| referenced(asset));
            if self.assets.len() <= RETAINED_SOURCE_LIMIT {
                break;
            }
            if self.undo.pop_front().is_none() {
                self.redo.pop_front();
            }
        }
    }

    fn restore_edit(&mut self, redo: bool) -> Result<(), String> {
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let target = from
            .pop_back()
            .ok_or("There is no timeline edit to restore.")?;
        // Composition edits remain outside timeline history. Retain the current
        // settings whenever an undo operation keeps a timeline project open.
        let mut project = target.project;
        if let (Some(current), Some(restored)) = (&self.project, &mut project) {
            restored.intro = current.intro.clone();
            restored.outro = current.outro.clone();
        }
        if let Some(restored) = &project {
            if let Err(error) = validate_project(restored) {
                from.push_back(TimelineEdit {
                    project,
                    selected: target.selected,
                });
                return Err(error);
            }
        }
        to.push_back(TimelineEdit {
            project: self.project.take(),
            selected: self.selected,
        });
        self.project = project;
        self.selected = target.selected;
        self.finish_edit();
        Ok(())
    }
}

#[tauri::command]
pub(crate) fn studio_timeline_history(
    redo: bool,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    session.restore_edit(redo)?;
    Ok(session.view())
}

#[tauri::command]
pub(crate) async fn studio_prepare_preview(
    clip_id: Uuid,
    operation_id: Option<u32>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let work = studio.begin(&app, operation_id)?;
    let asset = {
        let session = studio.session()?;
        let clip = session
            .clip()
            .filter(|clip| clip.id == clip_id)
            .ok_or("Select the clip before preparing its preview.")?;
        let asset = session
            .asset_for(clip)
            .ok_or("Locate the original video before previewing.")?;
        if asset.has_preview() {
            return Ok(session.view());
        }
        let mut cached = session
            .assets
            .iter()
            .filter(|candidate| candidate.has_preview());
        if cached.clone().count() >= STUDIO_PROXY_LIMIT {
            if let Some(old) = cached.find(|candidate| candidate.id != asset.id) {
                old.evict_preview();
                if old.has_preview() {
                    return Err(
                        "The preview cache is busy. Retry when playback has stopped.".into(),
                    );
                }
            }
        }
        Arc::clone(asset)
    };
    let cancel = Arc::clone(&work.cancel);
    tauri::async_runtime::spawn_blocking(move || asset.prepare_preview(&cancel))
        .await
        .map_err(|_| "The preview worker stopped unexpectedly.")??;
    Ok(studio.session()?.view())
}

#[tauri::command]
pub(crate) async fn studio_open(
    discard: bool,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    let work = studio.begin(&app, None)?;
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
    portability::reopen(&studio, path, None, Arc::clone(&work.cancel)).await.map(Some)
}

fn selected_project(path: &Path, expected: Option<&FileIdentity>) -> Result<(PathBuf, FileIdentity, Project), String> {
    let path = media::local_file(path)?;
    let identity = FileIdentity::read(&path).map_err(|_| "Could not identify the selected project.")?;
    if expected.is_some_and(|expected| *expected != identity) {
        return Err("This project has changed. Use Open project to review the file.".into());
    }
    let project = read_project(&path)?;
    if FileIdentity::read(&path).ok().as_ref() != Some(&identity) {
        return Err("The project changed while it was being read.".into());
    }
    Ok((path, identity, project))
}

fn open_project(studio: &Studio, path: &Path, expected: Option<&FileIdentity>) -> Result<View, String> {
    let (path, identity, mut project) = selected_project(path, expected)?;
    let catalog_notice = studio.catalog.project(&path, &identity, &project, false, None)
        .err().map(|_| "Project opened. The Projects catalog could not be updated.".into());
    let mut session = studio.session()?;
    // An already granted source can remain attached. A project loaded from disk
    // never authorizes opening a media path on its own.
    let assets = session
        .assets
        .iter()
        .filter(|asset| project.clips.iter().any(|clip| clip.matches(asset)))
        .cloned()
        .collect();
    for clip in &mut project.clips {
        if let Some(asset) = session.asset_for(clip) {
            clip.duration_us = Some(asset.media.duration_us);
        }
    }
    *session = Session {
        location: Some(Location { path, identity }),
        saved: Some(project.clone()),
        project: Some(project),
        assets,
        catalog_notice,
        ..Session::default()
    };
    Ok(session.view())
}

#[tauri::command]
pub(crate) async fn studio_open_recent(
    id: Uuid, discard: bool, app: State<'_, AppState>, studio: State<'_, Studio>,
) -> Result<View, String> {
    let work = studio.begin(&app, None)?;
    studio.session()?.can_replace(discard)?;
    let (path, identity) = studio.catalog.resolve(id)?;
    portability::reopen(&studio, path, Some(identity), Arc::clone(&work.cancel)).await
}

#[tauri::command]
pub(crate) async fn studio_duplicate(
    id: Uuid, window: WebviewWindow, app: State<'_, AppState>, studio: State<'_, Studio>,
) -> Result<Option<bool>, String> {
    let _work = studio.begin(&app, None)?;
    let (path, identity) = studio.catalog.resolve(id)?;
    let (_, _, project) = selected_project(&path, Some(&identity))?;
    let picker = window.dialog().file().set_parent(&window)
        .set_title("Duplicate saved project").set_file_name("Project copy.xenproj")
        .add_filter("XEN project", &["xenproj"]);
    let Some(destination) = choose(picker, true).await? else {
        return Ok(None);
    };
    let destination = media::target(&destination, "xenproj")?;
    let written = commit_project(&destination, &project, None)?;
    Ok(Some(studio.catalog.project(&destination, &written, &project, true, None).is_ok()))
}

#[tauri::command]
pub(crate) async fn studio_save(
    save_as: bool,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    let _work = studio.begin(&app, None)?;
    let (project, location) = {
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
    let identity = commit_project(&path, &project, expected.as_ref())?;
    let catalog_notice = match studio.catalog.project(&path, &identity, &project, true, expected.as_ref()) {
        Ok(id) => studio.history.save(id, "Last verified save", &catalog::name(&path), &project, true)
            .err().map(|_| "Project saved. The recovery copy could not be updated.".into()),
        Err(_) => Some("Project saved. The Projects catalog could not be updated.".into()),
    };
    let mut session = studio.session()?;
    session.catalog_notice = catalog_notice;
    session.saved = Some(project.clone());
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
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    let aligned = session
        .asset()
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
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    let trim = session.clip().ok_or("Import a video first.")?.trim;
    let aligned = session
        .asset()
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
#[serde(tag = "status", rename_all = "camelCase")]
pub(crate) enum ExportResult {
    Saved { filename: String, bytes: u64, cataloged: bool },
    Cancelled,
}

fn commit_project(
    path: &Path,
    project: &Project,
    expected: Option<&FileIdentity>,
) -> Result<FileIdentity, String> {
    let start = std::time::Instant::now();
    if let Err(error) = validate_project(project) {
        guardian::observe_data(DataOperation::Project, start, Outcome::ValidationFailed);
        return Err(error);
    }
    let write = write_json_checked(path, &project.to_file(), expected.is_some(), || {
        if expected.is_some_and(|identity| FileIdentity::read(path).ok().as_ref() != Some(identity))
        {
            return Err(std::io::Error::other(
                "The project changed on disk. Use Save As to create a new copy.",
            ));
        }
        Ok(())
    });
    if let Err(error) = write {
        guardian::observe_data(DataOperation::Project, start, Outcome::StorageFailed);
        return Err(error);
    }
    #[cfg(test)]
    recovery_qa::checkpoint("project-committed", 0)?;
    let result = FileIdentity::read(path)
        .map_err(|_| "The project was written but its file identity could not be verified.".into());
    guardian::observe_data(DataOperation::Project, start, if result.is_ok() { Outcome::Completed } else { Outcome::StatusUnavailable });
    result
}

enum ExportPlan {
    Single(Arc<Asset>, Trim, Composition),
    Sequence(media::sequence_export::Sequence),
}

#[cfg(test)]
fn export_to(
    asset: &Asset,
    trim: Trim,
    composition: &Composition,
    path: &Path,
    recovery: &Path,
    cancel: &AtomicBool,
    report: impl FnMut(&str, u8),
) -> Result<u64, String> {
    export_staged(path, recovery, cancel, |staging, receipt| {
        media::export_composition(
            asset,
            trim,
            path,
            staging,
            cancel,
            Some(composition),
            receipt,
            report,
        )
    })
}

fn export_staged(
    path: &Path,
    recovery: &Path,
    cancel: &AtomicBool,
    render: impl FnOnce(
        &Path,
        &mut dyn FnMut(FileIdentity) -> Result<(), String>,
    ) -> Result<u64, String>,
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
        return Err(CANCELLED.into());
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
        render(&rendering, &mut |identity| {
            journal.verified = Some(identity);
            write_json(recovery, &journal, true)
        })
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
    operation_id: Option<u32>,
    progress: Channel<ExportProgress>,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<ExportResult>, String> {
    crate::tooling::require_ffmpeg(&window.app_handle())?;
    let work = studio.begin(&app, operation_id)?;
    let (plan, location, provenance, reframe_preset, reframe_on) = {
        let session = studio.session()?;
        let project = session
            .project
            .as_ref()
            .ok_or("Import or locate a source video before exporting.")?;
        if !templates::export_allowed(project) {
            return Err("Fill the template clip plan or explicitly accept the current clip count and timing.".into());
        }
        let composition = session.composition()?;
        let plan = if session.is_sequence()
            || project.audio.is_some()
            || project.logo.is_some()
            || !project.overlays.is_empty()
            || project.title.is_some()
            || project.captions.is_some()
            || !project.transitions.is_empty()
            || project.export_preset != ExportPreset::H264Mp4
            || !project.redactions.is_empty()
            || project.crop.is_some()
            || project.smart_reframe
            || project.dub.is_some()
        {
            ExportPlan::Sequence(session.sequence_plan()?)
        } else {
            ExportPlan::Single(
                session
                    .asset()
                    .cloned()
                    .ok_or("Import or locate a source video before exporting.")?,
                session.clip().ok_or("No trim range is selected.")?.trim,
                composition,
            )
        };
        (plan, session.location.as_ref().map(|location| location.path.clone()),
         catalog::Output::for_project(project, catalog::ArtifactKind::Video)?,
         project.export_preset,
         project.smart_reframe && reframe::applicable(project.export_preset))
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
    let output_path = path.to_string_lossy().into_owned();
    let cancel = Arc::clone(&work.cancel);
    let recovery = studio.recovery.clone();
    let catalog = Arc::clone(&studio.catalog);
    let audit_app = window.app_handle().clone();
    let identity = audit_app.state::<crate::identity::Identity>();
    let actor = format!(
        "studio ({})",
        crate::identity::signed_in_email(&identity)
            .ok()
            .flatten()
            .unwrap_or_else(|| "local user".into())
    );
    tauri::async_runtime::spawn_blocking(move || {
        let report = |phase: &str, percent| {
            let _ = progress.send(ExportProgress {
                phase: phase.into(),
                percent,
            });
        };
        let mut plan = plan;
        let mut audit_reframe = reframe::audit_note(reframe_on, &[reframe_preset], &[]);
        if reframe_on {
            if let ExportPlan::Sequence(sequence) = &mut plan {
                let tools = Tools::detect()?;
                let total = sequence.clips.len().max(1);
                let mut paths = Vec::with_capacity(sequence.clips.len());
                for (index, (asset, trim)) in sequence.clips.iter().enumerate() {
                    let path = reframe::analyze(
                        &tools,
                        asset,
                        *trim,
                        reframe_preset,
                        &cancel,
                        &mut |percent| {
                            report(
                                "Smart reframe analysis",
                                ((index * 100 + usize::from(percent)) / total) as u8,
                            );
                        },
                    )?;
                    paths.push(path);
                }
                audit_reframe = reframe::audit_note(true, &[reframe_preset], &paths);
                sequence.reframe = Some(paths);
            }
        }
        let mut verified = None;
        let result = export_staged(&path, &recovery, &cancel, |staging, receipt| {
            let mut published_identity = |identity: FileIdentity| {
                receipt(identity.clone())?;
                verified = Some(identity);
                Ok(())
            };
            match &plan {
                ExportPlan::Single(asset, trim, composition) => media::export_composition(
                    asset, *trim, &path, staging, &cancel, Some(composition), &mut published_identity, report,
                ),
                ExportPlan::Sequence(sequence) => {
                    sequence.export(&path, staging, &cancel, &mut published_identity, report)
                }
            }
        });
        let bytes = match result {
            Ok(bytes) => bytes,
            Err(error) if error == CANCELLED => {
                admin::audit(
                    &audit_app,
                    &actor,
                    "studio export",
                    &format!(
                        "Cancelled MP4 export ({}, smart reframe: {audit_reframe}).",
                        reframe::preset_label(reframe_preset)
                    ),
                );
                return Ok(Some(ExportResult::Cancelled));
            }
            Err(error) => {
                admin::audit(
                    &audit_app,
                    &actor,
                    "studio export",
                    &format!(
                        "Failed MP4 export ({}, smart reframe: {audit_reframe}): {error}",
                        reframe::preset_label(reframe_preset)
                    ),
                );
                return Err(error);
            }
        };
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let start = std::time::Instant::now();
        let cataloged = verified.is_some_and(|identity| {
            catalog.register(&path, location.as_deref(), provenance, identity).is_ok()
        });
        guardian::observe_data(DataOperation::Artifact, start, if cataloged { Outcome::Completed } else { Outcome::StorageFailed });
        admin::audit(
            &audit_app,
            &actor,
            "studio export",
            &format!(
                "Exported {filename} ({}, smart reframe: {audit_reframe}).",
                reframe::preset_label(reframe_preset)
            ),
        );
        crate::studio_actions::record_outputs(&audit_app, "studio_export", "Studio MP4 export", &[output_path]);
        Ok(Some(ExportResult::Saved { filename, bytes, cataloged }))
    })
    .await
    .map_err(|_| "The export worker stopped unexpectedly.")?
}

#[tauri::command]
pub(crate) fn studio_cancel(operation_id: u32, studio: State<'_, Studio>) -> bool {
    studio.cancel_work(Some(operation_id))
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
            .asset()
            .filter(|asset| asset.id == id && asset.has_preview())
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
    let opened = opened.or_else(|| {
        app.state::<library::Library>().open_preview(id)
    });
    #[cfg(all(
        feature = "studio-appcontainer",
        any(debug_assertions, feature = "installed")
    ))]
    let opened =
        opened.or_else(|| voice::open_preview(&studio, id).map(|file| (file, "audio/wav")));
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActionClip {
    pub id: Uuid,
    pub name: String,
    pub duration_us: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActionAudio {
    pub id: Uuid,
    pub name: String,
    pub track: audio::Track,
    pub at: u64,
    pub end: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActionOverlay {
    pub id: Uuid,
    pub name: String,
    pub role: OverlayRole,
    pub kind: String,
    pub text: Option<String>,
    pub asset: Option<String>,
    pub start_ms: Option<u32>,
    pub end_ms: Option<u32>,
    pub position: OverlayPosition,
    pub ordering: usize,
    pub enabled: bool,
    pub opacity: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActionSnapshot {
    pub project_name: String,
    pub clips: Vec<ActionClip>,
    pub music: Vec<ActionAudio>,
    pub logo: Option<String>,
    pub overlays: Vec<ActionOverlay>,
    pub captions: usize,
    pub title: Option<String>,
}

impl Studio {
    pub(crate) fn selected_source_path(&self) -> Option<String> {
        let session = self.session().ok()?;
        let clip = session.clip()?;
        let asset = session.asset_for(clip)?;
        Some(asset.path.to_string_lossy().into_owned())
    }

    pub(crate) fn caption_cues_for_command(&self) -> Result<Vec<(u64, u64, String)>, String> {
        let session = self.session()?;
        let project = session.project.as_ref().ok_or("Open a Studio project first.")?;
        Ok(project.captions.as_ref().map(|track| {
            track.cues.iter().map(|cue| (cue.start_ms, cue.end_ms, cue.text.clone())).collect()
        }).unwrap_or_default())
    }

    pub(crate) fn action_snapshot(&self) -> Result<ActionSnapshot, String> {
        let session = self.session()?;
        let project = session.project.as_ref();
        let clips = project.map_or_else(Vec::new, |project| {
            project.clips.iter().map(|clip| ActionClip {
                id: clip.id,
                name: clip.source_name.clone(),
                duration_us: clip.trim.end_us - clip.trim.start_us,
            }).collect()
        });
        let music = project.and_then(|project| project.audio.as_ref()).map_or_else(Vec::new, |mix| {
            mix.clips.iter().map(|clip| ActionAudio {
                id: clip.id,
                name: clip.source.name.clone(),
                track: clip.placement.track,
                at: clip.placement.at,
                end: clip.placement.end,
            }).collect()
        });
        let overlays = project.map_or_else(Vec::new, |project| {
            project.overlays.iter().enumerate().map(|(ordering, overlay)| {
                let (start_ms, end_ms) = overlay_timing(project, overlay);
                let title_background = overlay.role == OverlayRole::TitleBackground;
                ActionOverlay {
                    id: overlay.id,
                    name: overlay.name.clone(),
                    role: overlay.role,
                    kind: if title_background { "titleBackground".into() } else { "image".into() },
                    text: if title_background { project.title.as_ref().map(|title| title.text.clone()) } else { None },
                    asset: Some(overlay.name.clone()),
                    start_ms,
                    end_ms,
                    position: overlay.position,
                    ordering,
                    enabled: overlay.enabled,
                    opacity: overlay.opacity,
                }
            }).collect()
        });
        Ok(ActionSnapshot {
            project_name: session.location.as_ref()
                .and_then(|location| location.path.file_stem())
                .and_then(|name| name.to_str())
                .map(str::to_owned)
                .unwrap_or_else(|| "Untitled project".into()),
            clips,
            music,
            logo: project.and_then(|project| project.logo.as_ref()).map(|logo| logo.name.clone()),
            overlays,
            captions: project.and_then(|project| project.captions.as_ref()).map_or(0, |captions| captions.cue_count()),
            title: project.and_then(|project| project.title.as_ref()).map(|title| title.text.clone()),
        })
    }

    pub(crate) fn action_add_audio_asset(&self, path: &Path, track: audio::Track) -> Result<Uuid, String> {
        if !audio::EXTENSIONS.iter().any(|ext| {
            path.extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case(ext))
        }) {
            return Err("Choose a supported audio file.".into());
        }
        let cancel = AtomicBool::new(false);
        let asset = audio::inspect(path, &cancel)?;
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        let mut next = previous.clone();
        let total = audio::program_samples(&next);
        if total == 0 {
            return Err("Import a video before adding audio.".into());
        }
        if next.audio.as_ref().is_some_and(|mix| mix.clips.len() >= 12) {
            return Err("Studio supports up to 12 audio clips per project.".into());
        }
        let end = asset.source.duration.min(total);
        let id = Uuid::new_v4();
        next.schema_version = next.schema_version.max(5);
        next.audio.get_or_insert_with(audio::Mix::default).clips.push(audio::AudioClip {
            id,
            source: asset.source.clone(),
            placement: audio::Placement { track, at: 0, start: 0, end, fade_in: 0, fade_out: 0, gain: 100, mute: false },
        });
        validate_project(&next)?;
        if !session.audio_assets.iter().any(|existing| existing.source == asset.source) {
            session.audio_assets.push(Arc::new(asset));
        }
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
        Ok(id)
    }

    pub(crate) fn action_project_snapshot(&self) -> Result<String, String> {
        let session = self.session()?;
        serde_json::to_string(&session.project).map_err(|_| "Could not save the Studio project snapshot.".into())
    }

    pub(crate) fn action_restore_project_snapshot(&self, snapshot: &str) -> Result<(), String> {
        let restored: Option<Project> = serde_json::from_str(snapshot)
            .map_err(|_| "The Studio undo snapshot could not be read.".to_string())?;
        if let Some(project) = &restored {
            validate_project(project)?;
        }
        let mut session = self.session()?;
        session.project = restored;
        let len = session.project.as_ref().map_or(0, |project| project.clips.len());
        session.selected = session.selected.min(len.saturating_sub(1));
        session.finish_edit();
        Ok(())
    }

    /// Apply a translation project state without adding a timeline undo step.
    pub(crate) fn action_translation_update_only(&self, dub: translation::DubProject) -> Result<(), String> {
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        let mut next = previous;
        next.dub = Some(dub);
        validate_project(&next)?;
        session.project = Some(next);
        session.finish_edit();
        Ok(())
    }

    /// Apply a translation state, optionally adding the dubbed WAV on the Narration track.
    /// Returns the new audio clip id and the previous project JSON snapshot.
    pub(crate) fn action_translation_apply(
        &self,
        _app: &AppHandle,
        audio_path: Option<&Path>,
        mut dub: translation::DubProject,
    ) -> Result<(Option<Uuid>, String), String> {
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        let previous_json = serde_json::to_string(&previous)
            .map_err(|_| "Could not save the Studio project snapshot.".to_string())?;
        let mut next = previous.clone();
        let mut clip_id = None;
        if let Some(path) = audio_path {
            if !audio::EXTENSIONS.iter().any(|ext| {
                path.extension().and_then(|value| value.to_str()).is_some_and(|value| value.eq_ignore_ascii_case(ext))
            }) {
                return Err("The dubbed audio has an unsupported format.".into());
            }
            let cancel = AtomicBool::new(false);
            let asset = audio::inspect(path, &cancel)?;
            let total = audio::program_samples(&next);
            if total == 0 {
                return Err("Import a video before adding the dub track.".into());
            }
            let mut mix = next.audio.clone().unwrap_or_default();
            // Re-dubbing replaces only the previous dub clip on the Narration track.
            if let Some(old_id) = previous.dub.as_ref().and_then(|old| old.dub_audio_clip_id) {
                mix.clips.retain(|clip| clip.id != old_id);
            }
            if mix.clips.len() >= 12 {
                return Err("Studio supports up to 12 audio clips per project. Remove one audio clip before adding a dub.".into());
            }
            let id = Uuid::new_v4();
            let end = asset.source.duration.min(total);
            mix.clips.push(audio::AudioClip {
                id,
                source: asset.source.clone(),
                placement: audio::Placement { track: audio::Track::Narration, at: 0, start: 0, end, fade_in: 0, fade_out: 0, gain: 100, mute: false },
            });
            next.audio = Some(mix);
            next.schema_version = next.schema_version.max(5);
            if !session.audio_assets.iter().any(|existing| existing.source == asset.source) {
                session.audio_assets.push(Arc::new(asset));
            }
            clip_id = Some(id);
            dub.dub_audio_clip_id = Some(id);
        } else {
            let existing = previous
                .dub
                .as_ref()
                .and_then(|old| old.dub_audio_clip_id)
                .filter(|id| previous.audio.as_ref().is_some_and(|mix| mix.clips.iter().any(|clip| clip.id == *id)));
            dub.dub_audio_clip_id = existing;
        }
        next.dub = Some(dub);
        validate_project(&next)?;
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
        Ok((clip_id, previous_json))
    }

    pub(crate) fn action_add_logo_asset(&self, path: &Path) -> Result<Option<logo::Logo>, String> {
        let cancel = AtomicBool::new(false);
        let image = media::composition::load_image(path, None, &self.preview_cache, &cancel)?;
        let name = image.path.file_name().and_then(|name| name.to_str()).filter(|name| safe_name(name))
            .ok_or("Choose an image with a valid filename.")?.to_owned();
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        let mut next = previous.clone();
        let old_logo = previous.logo.clone();
        next.schema_version = next.schema_version.max(6);
        next.logo = Some(logo::Logo {
            name,
            identity: image.identity.clone(),
            settings: previous.logo.as_ref().map(|logo| logo.settings).unwrap_or_default(),
        });
        validate_project(&next)?;
        session.project = Some(next);
        session.logo_sources.retain(|prior| prior.identity != image.identity);
        session.logo_sources.push_front(Arc::new(image));
        session.logo_sources.truncate(8);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
        Ok(old_logo)
    }

    pub(crate) fn action_add_overlay_asset(&self, path: &Path, role: OverlayRole) -> Result<Uuid, String> {
        let cancel = AtomicBool::new(false);
        let image = media::composition::load_image(path, None, &self.preview_cache, &cancel)?;
        let name = image.path.file_name().and_then(|name| name.to_str()).filter(|name| safe_name(name))
            .ok_or("Choose an image with a valid filename.")?.to_owned();
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        if previous.overlays.len() >= 8 {
            return Err("Studio supports up to 8 overlay images per project.".into());
        }
        let mut next = previous.clone();
        let id = Uuid::new_v4();
        let title_range = previous.title.as_ref().map(|title| (title.start_ms as u32, title.end_ms as u32));
        next.overlays.push(Overlay {
            id,
            name,
            identity: image.identity.clone(),
            role,
            opacity: match role { OverlayRole::TitleBackground => 80, OverlayRole::Overlay => 100 },
            start_ms: if role == OverlayRole::TitleBackground { title_range.map(|(start, _)| start) } else { None },
            end_ms: if role == OverlayRole::TitleBackground { title_range.map(|(_, end)| end) } else { None },
            position: OverlayPosition::Full,
            enabled: true,
        });
        validate_project(&next)?;
        session.project = Some(next);
        session.overlay_sources.retain(|prior| prior.identity != image.identity);
        session.overlay_sources.push(Arc::new(image));
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
        Ok(id)
    }

    pub(crate) fn action_add_video_asset(&self, path: &Path, at_start: bool) -> Result<Uuid, String> {
        let cancel = AtomicBool::new(false);
        let asset = media::inspect_source(path, None, &self.preview_cache, &cancel)?;
        let mut session = self.session()?;
        let previous = session.project.clone();
        let selected = session.selected;
        let clip = Clip::from_asset(&asset);
        let id = clip.id;
        let project = match previous.clone() {
            Some(project) => {
                if project.clips.len() >= MAX_CLIPS {
                    return Err(format!("Studio supports up to {MAX_CLIPS} clips per project."));
                }
                let mut project = project;
                if at_start { project.clips.insert(0, clip); } else { project.clips.push(clip); }
                project.upgrade_capacity();
                project
            }
            None => Project::single(clip),
        };
        validate_project(&project)?;
        if !session.assets.iter().any(|old| old.identity == asset.identity) {
            session.assets.push(Arc::new(asset));
        }
        session.project = Some(project);
        session.selected = if at_start { 0 } else { selected };
        session.record_edit(previous, selected);
        Ok(id)
    }

    pub(crate) fn action_remove_audio_clip(&self, id: Uuid) -> Result<(), String> {
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        let mut next = previous.clone();
        if let Some(mix) = next.audio.as_mut() {
            mix.clips.retain(|clip| clip.id != id);
            if mix.clips.is_empty() {
                next.audio = None;
                if next.schema_version == 5 {
                    next.schema_version = 4;
                }
            }
        }
        validate_project(&next)?;
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
        Ok(())
    }

    pub(crate) fn action_remove_overlay(&self, id: Uuid) -> Result<(), String> {
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        let mut next = previous.clone();
        next.overlays.retain(|overlay| overlay.id != id);
        validate_project(&next)?;
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
        Ok(())
    }

    pub(crate) fn action_remove_clip(&self, id: Uuid) -> Result<(), String> {
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        let mut next = previous.clone();
        next.clips.retain(|clip| clip.id != id);
        if next.clips.is_empty() && next.production.is_none() {
            session.project = None;
            session.assets.clear();
        } else {
            validate_project(&next)?;
            let len = next.clips.len();
            session.project = Some(next);
            session.selected = session.selected.min(len.saturating_sub(1));
        }
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
        Ok(())
    }

    pub(crate) fn action_restore_logo(&self, previous_logo: Option<logo::Logo>) -> Result<(), String> {
        let mut session = self.session()?;
        let previous = session.project.clone().ok_or("Open a Studio project first.")?;
        let mut next = previous.clone();
        if let Some(logo) = &previous_logo {
            if session.logo_asset(logo).is_none() {
                return Err("The previous logo image is no longer loaded. Use Undo in Studio.".into());
            }
        }
        next.logo = previous_logo;
        validate_project(&next)?;
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
        Ok(())
    }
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
        let path = root.path().join("Legacy.xenproj");
        write_json(&path, &legacy, false).unwrap();
        let project = read_project(&path).unwrap();
        assert!(project.intro.is_none() && project.outro.is_none());
        let upgraded = serde_json::to_value(project.to_file()).unwrap();
        assert_eq!(upgraded["exportPreset"], "h264Mp4");
        assert_eq!(upgraded["trim"]["endUs"], 3_500_000);
    }
    #[test]
    fn project_storage_rejects_corruption_and_preserves_existing_files() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("Test project.xenproj");
        fs::write(&path, b"{invalid").unwrap();
        assert!(read_project(&path).is_err());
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

#[cfg(feature = "release-pilot")]
pub(crate) fn update_storage(path: &Path, bytes: u64) -> Result<(), String> {
    media::free_space(path, bytes)
}

#[cfg(all(test, feature = "release-pilot"))]
#[test]
fn update_storage_rejects_insufficient_capacity() {
    let fixture = tempfile::tempdir().unwrap();
    assert!(update_storage(fixture.path(), 0).is_ok());
    assert!(update_storage(fixture.path(), u64::MAX)
        .unwrap_err()
        .contains("Not enough space"));
    assert_eq!(fs::read_dir(fixture.path()).unwrap().count(), 0);
}
