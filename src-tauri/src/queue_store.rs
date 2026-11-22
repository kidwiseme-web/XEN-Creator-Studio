use crate::{engine, is_normal_windows_path, AppState, Entry, Settings};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    os::windows::{fs::MetadataExt, io::AsRawHandle},
    path::{Path, PathBuf},
};
use uuid::Uuid;
use windows_sys::Win32::Storage::FileSystem::{
    GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) enum Phase {
    Queued,
    Analyzing,
    Downloading,
    Processing,
    Failed,
    Cancelled,
    Interrupted,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Job {
    pub(crate) id: String,
    url: String,
    mode: engine::Mode,
    height: Option<u32>,
    destination: PathBuf,
    phase: Phase,
    title: Option<String>,
    platform: Option<String>,
    duration: Option<f64>,
    error: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Recovery {
    id: String,
    staging: PathBuf,
    receipt: Option<Receipt>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Receipt {
    entry: Entry,
    file: FileIdentity,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct FileIdentity {
    volume: u32,
    high: u32,
    low: u32,
    modified_high: u32,
    modified_low: u32,
    size: u64,
}

impl FileIdentity {
    pub(crate) fn read(path: &Path) -> std::io::Result<Self> {
        let metadata = fs::symlink_metadata(path)?;
        if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 {
            return Err(std::io::Error::other("Expected a regular media file."));
        }
        let file = fs::File::open(path)?;
        Self::from_file(&file)
    }

    pub(crate) fn from_file(file: &fs::File) -> std::io::Result<Self> {
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        if unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut info) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self {
            volume: info.dwVolumeSerialNumber,
            high: info.nFileIndexHigh,
            low: info.nFileIndexLow,
            modified_high: info.ftLastWriteTime.dwHighDateTime,
            modified_low: info.ftLastWriteTime.dwLowDateTime,
            size: (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow),
        })
    }
}

impl Phase {
    fn active(self) -> bool {
        matches!(self, Self::Analyzing | Self::Downloading | Self::Processing)
    }
}

pub(crate) fn validate(jobs: &mut [Job]) -> Result<(), String> {
    if jobs.len() > 100 {
        return Err("The queue is limited to 100 jobs.".into());
    }
    let mut ids = HashSet::new();
    let mut urls = HashSet::new();
    for job in jobs {
        let mut url = engine::validate_url(&job.url)?;
        if url.scheme() != "https"
            || url.port().is_some()
            || !is_normal_windows_path(&job.destination)
            || !job
                .height
                .is_none_or(|height| (1..=16384).contains(&height))
            || Uuid::parse_str(&job.id)
                .map(|id| id.to_string())
                .ok()
                .as_ref()
                != Some(&job.id)
            || !ids.insert(job.id.clone())
        {
            return Err("The queue contains an invalid link, destination, or job.".into());
        }
        url.set_fragment(None);
        if (job.phase == Phase::Queued || job.phase.active()) && !urls.insert(url) {
            return Err("This link is already pending in the queue.".into());
        }
        for label in [&mut job.title, &mut job.platform, &mut job.error]
            .into_iter()
            .flatten()
        {
            *label = label.chars().take(2048).collect();
        }
    }
    Ok(())
}

pub(crate) fn stage_prefix(id: Uuid) -> String {
    format!(".xen-job-{}-", id.simple())
}

pub(crate) fn record_stage(state: &AppState, id: Uuid, path: &Path) -> Result<(), String> {
    let mut settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    if settings.recovery.is_some() {
        return Err("A previous download needs recovery. Reopen XEN before trying again.".into());
    }
    let mut next = settings.clone();
    next.recovery = Some(Recovery {
        id: id.to_string(),
        staging: path.into(),
        receipt: None,
    });
    state.save(&next)?;
    *settings = next;
    Ok(())
}

pub(crate) fn record_publish(
    state: &AppState,
    id: Uuid,
    file: &Path,
    verified: &engine::Verified,
) -> Result<(), String> {
    let identity = FileIdentity::read(file)
        .map_err(|e| format!("Could not identify the verified temporary file. {e}"))?;
    let mut settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    let mut next = settings.clone();
    let recovery = next
        .recovery
        .as_mut()
        .filter(|record| record.id == id.to_string())
        .ok_or("The download recovery record was lost.")?;
    if file.parent() != Some(recovery.staging.as_path()) || identity.size != verified.size {
        return Err("The verified temporary file changed before publishing.".into());
    }
    recovery.receipt = Some(Receipt {
        entry: Entry::from_verified(id, verified),
        file: identity,
    });
    state.save(&next)?;
    *settings = next;
    Ok(())
}

pub(crate) fn forget_failed(state: &AppState, id: Uuid) {
    if let Ok(mut settings) = state.settings.lock() {
        if settings
            .recovery
            .as_ref()
            .is_some_and(|record| record.id == id.to_string())
        {
            let mut next = settings.clone();
            next.recovery = None;
            if state.save(&next).is_ok() {
                *settings = next;
            }
        }
    }
}

pub(crate) fn finish(settings: &mut Settings, entry: Entry) {
    settings.queue.retain(|job| job.id != entry.id);
    settings.history.retain(|item| item.id != entry.id);
    settings.history.insert(0, entry);
    settings.history.truncate(100);
    settings.recovery = None;
}

pub(crate) fn recover(settings: &mut Settings) -> (bool, Option<String>) {
    let mut changed = false;
    let mut warning = None;
    if let Some(record) = settings.recovery.take() {
        changed = true;
        let staging = &record.staging;
        let valid_stage = is_normal_windows_path(staging)
            && Uuid::parse_str(&record.id).ok().is_some_and(|id| {
                staging
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        name.strip_prefix(&stage_prefix(id)).is_some_and(|suffix| {
                            suffix.len() == 6
                                && suffix.bytes().all(|byte| byte.is_ascii_alphanumeric())
                        })
                    })
            });
        if valid_stage {
            if let Some(receipt) = record.receipt {
                let path = &receipt.entry.path;
                if receipt.entry.id == record.id
                    && is_normal_windows_path(path)
                    && path.parent() == staging.parent()
                    && engine::safe_media_extension(path)
                    && FileIdentity::read(path).ok().as_ref() == Some(&receipt.file)
                {
                    finish(settings, receipt.entry);
                    warning = Some("Recovered a verified completed download.".into());
                }
            }
            if let Ok(metadata) = fs::symlink_metadata(staging) {
                if metadata.is_dir() && metadata.file_attributes() & 0x400 == 0 {
                    let quarantine = staging
                        .with_file_name(format!(".xen-interrupted-{}", Uuid::new_v4().simple()));
                    if engine::move_without_replacing(staging, &quarantine).is_ok() {
                        warning = Some(format!(
                            "Interrupted staging was isolated in {}.",
                            quarantine.display()
                        ));
                    } else {
                        warning = Some("Interrupted staging could not be isolated. Review the selected download folder.".into());
                    }
                } else {
                    warning = Some("An unexpected temporary path was left untouched.".into());
                }
            }
        } else {
            warning = Some("An unrecognized temporary path was left untouched.".into());
        }
    }
    let completed: HashSet<_> = settings
        .history
        .iter()
        .map(|entry| entry.id.as_str())
        .collect();
    let before = settings.queue.len();
    settings
        .queue
        .retain(|job| !completed.contains(job.id.as_str()));
    changed |= settings.queue.len() != before;
    for job in &mut settings.queue {
        if job.phase.active() {
            changed = true;
            job.phase = Phase::Interrupted;
            job.error =
                Some("Interrupted before completion. Retry to start a fresh download.".into());
        }
    }
    (changed, warning)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::load_settings;
    use std::sync::{
        atomic::{AtomicBool, AtomicUsize},
        Arc, Mutex,
    };
    use tempfile::TempDir;

    fn job(id: Uuid, destination: &Path, phase: Phase, url: &str) -> Job {
        Job {
            id: id.to_string(),
            url: url.into(),
            mode: engine::Mode::Mp4,
            height: Some(360),
            destination: destination.into(),
            phase,
            title: Some("Preserved title".into()),
            platform: Some("Fixture".into()),
            duration: Some(12.0),
            error: None,
        }
    }

    fn state(root: &Path, jobs: Vec<Job>) -> AppState {
        AppState {
            settings_file: root.join("settings.json"),
            default_folder: root.into(),
            settings: Mutex::new(Settings {
                queue: jobs,
                ..Settings::default()
            }),
            active: Arc::new(Mutex::new(None)),
            load_warning: None,
            shutdown: Arc::new(AtomicBool::new(false)),
            workers: Arc::new(AtomicUsize::new(0)),
        }
    }

    #[test]
    fn reloads_pending_metadata_and_each_interrupted_phase_in_order() {
        let root = TempDir::new().unwrap();
        let phases = [
            Phase::Queued,
            Phase::Analyzing,
            Phase::Downloading,
            Phase::Processing,
            Phase::Cancelled,
        ];
        let jobs: Vec<_> = phases
            .into_iter()
            .enumerate()
            .map(|(index, phase)| {
                job(
                    Uuid::new_v4(),
                    root.path(),
                    phase,
                    &format!("https://example.org/{index}"),
                )
            })
            .collect();
        let expected: Vec<_> = jobs.iter().map(|job| job.id.clone()).collect();
        let state = state(root.path(), jobs);
        state.save(&state.settings.lock().unwrap()).unwrap();
        let (mut loaded, _) = load_settings(&state.settings_file);
        assert!(recover(&mut loaded).0);
        assert_eq!(
            loaded
                .queue
                .iter()
                .map(|job| job.id.clone())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(loaded.queue[0].phase == Phase::Queued);
        assert!(loaded.queue[1..4]
            .iter()
            .all(|job| job.phase == Phase::Interrupted));
        assert!(loaded.queue[4].phase == Phase::Cancelled);
        assert_eq!(loaded.queue[0].height, Some(360));
        assert_eq!(loaded.queue[0].title.as_deref(), Some("Preserved title"));
        assert_eq!(loaded.queue[0].destination, root.path());
        state.save(&loaded).unwrap();
        assert!(!recover(&mut load_settings(&state.settings_file).0).0);
    }

    #[test]
    fn publication_recovers_verified_identity_exactly_once() {
        let root = TempDir::new().unwrap();
        let destination = root.path().canonicalize().unwrap();
        let id = Uuid::new_v4();
        let state = state(
            &destination,
            vec![job(
                id,
                &destination,
                Phase::Processing,
                "https://example.org/1",
            )],
        );
        let stage = TempDir::with_prefix_in(stage_prefix(id), &destination)
            .unwrap()
            .keep();
        let source = stage.join("media.mp4");
        fs::write(&source, b"fixture identity").unwrap();
        let path = destination.join("published.mp4");
        let output = engine::Verified {
            path: path.clone(),
            title: "Fixture".into(),
            duration: 1.0,
            container: "mp4".into(),
            size: 16,
        };
        record_stage(&state, id, &stage).unwrap();
        record_publish(&state, id, &source, &output).unwrap();
        engine::move_without_replacing(&source, &path).unwrap();

        let (mut loaded, _) = load_settings(&state.settings_file);
        assert!(recover(&mut loaded).0);
        assert!(loaded.queue.is_empty());
        assert_eq!(loaded.history.len(), 1);
        assert_eq!(loaded.history[0].id, id.to_string());
        assert_eq!(fs::read(&path).unwrap(), b"fixture identity");
        assert!(!stage.exists());
        state.save(&loaded).unwrap();
        let (mut loaded, _) = load_settings(&state.settings_file);
        assert!(!recover(&mut loaded).0);
        assert_eq!(loaded.history.len(), 1);
    }

    #[test]
    fn unfinished_publication_quarantines_only_its_stage_and_keeps_existing_files() {
        let root = TempDir::new().unwrap();
        let destination = root.path().canonicalize().unwrap();
        let id = Uuid::new_v4();
        let state = state(
            &destination,
            vec![job(
                id,
                &destination,
                Phase::Processing,
                "https://example.org/1",
            )],
        );
        let stage = TempDir::with_prefix_in(stage_prefix(id), &destination)
            .unwrap()
            .keep();
        let source = stage.join("media.mp4");
        let path = destination.join("published.mp4");
        fs::write(&source, b"pending").unwrap();
        fs::write(&path, b"another").unwrap();
        record_stage(&state, id, &stage).unwrap();
        record_publish(
            &state,
            id,
            &source,
            &engine::Verified {
                path: path.clone(),
                title: "Fixture".into(),
                duration: 1.0,
                container: "mp4".into(),
                size: 7,
            },
        )
        .unwrap();
        assert!(engine::move_without_replacing(&source, &path).is_err());
        let (mut loaded, _) = load_settings(&state.settings_file);
        assert!(recover(&mut loaded).0);
        assert_eq!(fs::read(&path).unwrap(), b"another");
        assert!(loaded.history.is_empty());
        assert!(loaded.queue[0].phase == Phase::Interrupted);
        assert!(!stage.exists());
        assert!(fs::read_dir(&destination).unwrap().any(|file| file
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".xen-interrupted-")));
    }

    #[test]
    fn unfinished_settings_write_keeps_last_committed_queue_and_legacy_history() {
        let root = TempDir::new().unwrap();
        let state = state(
            root.path(),
            vec![job(
                Uuid::new_v4(),
                root.path(),
                Phase::Queued,
                "https://example.org/1",
            )],
        );
        state.save(&state.settings.lock().unwrap()).unwrap();
        let scratch = tempfile::NamedTempFile::new_in(root.path()).unwrap();
        fs::write(scratch.path(), b"incomplete temp snapshot").unwrap();
        assert_eq!(load_settings(&state.settings_file).0.queue.len(), 1);
        let legacy: Settings = serde_json::from_str(r#"{"folder":null,"history":[]}"#).unwrap();
        assert!(legacy.queue.is_empty());
        assert!(legacy.recovery.is_none());
    }

    #[test]
    fn duplicate_normalized_jobs_and_device_destinations_are_refused() {
        let mut jobs = [
            job(
                Uuid::new_v4(),
                Path::new("C:\\Downloads"),
                Phase::Queued,
                "https://example.org/v#one",
            ),
            job(
                Uuid::new_v4(),
                Path::new("C:\\Downloads"),
                Phase::Queued,
                "https://EXAMPLE.org/v#two",
            ),
        ];
        assert!(validate(&mut jobs).unwrap_err().contains("already pending"));
        jobs[1].phase = Phase::Interrupted;
        assert!(validate(&mut jobs).is_ok());
        jobs[1].destination = r"\\.\PhysicalDrive0".into();
        assert!(validate(&mut jobs).is_err());
    }
}
