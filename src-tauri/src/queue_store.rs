use crate::{engine, is_normal_windows_path, AppState, Entry, Settings};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io,
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
};
use uuid::Uuid;
use windows_sys::Win32::Storage::FileSystem::{
    FileDispositionInfo, FileRenameInfo, GetFileInformationByHandle, SetFileInformationByHandle,
    BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY,
    FILE_READ_ATTRIBUTES, FILE_RENAME_INFO, FILE_SHARE_READ, FILE_SHARE_WRITE,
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
    #[serde(default)]
    ownership: Option<StageOwnership>,
}

#[derive(Clone, Serialize, Deserialize)]
struct StageOwnership {
    parent: DirectoryIdentity,
    reserved_at: u64,
    directory: Option<DirectoryIdentity>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct DirectoryIdentity {
    volume: u32,
    high: u32,
    low: u32,
    created: u64,
}

pub(crate) struct Stage {
    path: PathBuf,
    _parent: File,
    _directory: File,
}

impl AsRef<Path> for Stage {
    fn as_ref(&self) -> &Path {
        &self.path
    }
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
    pub(crate) fn bytes(&self) -> u64 { self.size }

    pub(crate) fn read(path: &Path) -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other("Expected a regular media file."));
        }
        Self::from_file(&file)
    }

    pub(crate) fn from_file(file: &fs::File) -> std::io::Result<Self> {
        let info = identity(file)?;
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

fn identity(file: &File) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info)
}

fn open_directory(path: &Path, access: u32) -> io::Result<(File, DirectoryIdentity)> {
    let handle = OpenOptions::new()
        .access_mode(FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | access)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let meta = handle.metadata()?;
    if !meta.is_dir() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other("Expected an ordinary download directory."));
    }
    if path.canonicalize()? != path {
        return Err(io::Error::other(
            "The download directory resolved to another location.",
        ));
    }
    let info = identity(&handle)?;
    let stamp = DirectoryIdentity {
        volume: info.dwVolumeSerialNumber,
        high: info.nFileIndexHigh,
        low: info.nFileIndexLow,
        created: meta.creation_time(),
    };
    Ok((handle, stamp))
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

pub(crate) fn ensure_ready(state: &AppState) -> Result<(), String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    if settings.recovery.is_some() {
        return Err("A previous download needs recovery. Reopen XEN before trying again.".into());
    }
    Ok(())
}

pub(crate) fn create_stage(state: &AppState, id: Uuid, directory: &Path) -> Result<Stage, String> {
    let (parent, parent_identity) = open_directory(directory, 0)
        .map_err(|error| format!("Could not secure the download folder. {error}"))?;
    let path = directory.join(format!("{}{}", stage_prefix(id), Uuid::new_v4().simple()));
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        _ => return Err("Could not reserve a unique download staging path.".into()),
    }
    let reserved_at = crate::SystemTime::now()
        .duration_since(crate::UNIX_EPOCH)
        .map_err(|_| "The Windows clock is unavailable.")?
        .as_nanos()
        / 100
        + 116_444_736_000_000_000;
    let intent = Recovery {
        id: id.to_string(),
        staging: path.clone(),
        receipt: None,
        ownership: Some(StageOwnership {
            parent: parent_identity,
            reserved_at: u64::try_from(reserved_at)
                .map_err(|_| "The Windows clock is out of range.")?,
            directory: None,
        }),
    };
    let mut settings = state
        .settings
        .lock()
        .map_err(|_| "Local settings are unavailable.")?;
    if settings.recovery.is_some() {
        return Err("A previous download needs recovery. Reopen XEN before trying again.".into());
    }
    let mut next = settings.clone();
    next.recovery = Some(intent);
    #[cfg(test)]
    tests::checkpoint("before-intent", 0);
    state.save(&next)?;
    *settings = next;
    #[cfg(test)]
    tests::checkpoint("intent-durable", 0);
    #[cfg(test)]
    tests::checkpoint("before-staging", 0);
    if let Err(error) = fs::create_dir(&path) {
        // A colliding entry belongs to someone else, including an empty directory.
        if error.kind() == io::ErrorKind::AlreadyExists {
            let mut next = settings.clone();
            next.recovery = None;
            state.save(&next)?;
            *settings = next;
        }
        return Err(format!(
            "Could not create temporary download storage. {error}"
        ));
    }
    #[cfg(test)]
    tests::checkpoint("staging-created", 0);
    let (handle, directory_identity) = open_directory(&path, 0)
        .map_err(|error| format!("Could not identify temporary download storage. {error}"))?;
    let mut next = settings.clone();
    let ownership = next
        .recovery
        .as_mut()
        .and_then(|record| record.ownership.as_mut())
        .ok_or("The download staging reservation was lost.")?;
    // Exclusive creation is the ownership proof here. Filesystem timestamps can
    // lag the process clock, so they cannot reject a directory we just created.
    ownership.directory = Some(directory_identity);
    state.save(&next)?;
    *settings = next;
    #[cfg(test)]
    tests::checkpoint("staging-bound", 0);
    Ok(Stage {
        path,
        _parent: parent,
        _directory: handle,
    })
}

#[cfg(test)]
pub(crate) fn intent_write_checkpoint(settings: &Settings) {
    if settings.recovery.as_ref().is_some_and(|record| {
        record
            .ownership
            .as_ref()
            .is_some_and(|owner| owner.directory.is_none())
    }) {
        tests::checkpoint("intent-writing", 0);
    }
}

pub(crate) fn record_publish(
    state: &AppState,
    id: Uuid,
    file: &Path,
    verified: &engine::Verified,
) -> Result<(), String> {
    OpenOptions::new()
        .write(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(file)
        .and_then(|file| file.sync_all())
        .map_err(|error| format!("Could not flush the verified download. {error}"))?;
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

fn remove_empty_stage(directory: &File) -> io::Result<()> {
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    if unsafe {
        SetFileInformationByHandle(
            directory.as_raw_handle().cast(),
            FileDispositionInfo,
            (&raw const disposition).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn quarantine_stage(directory: &File, path: &Path) -> io::Result<PathBuf> {
    let target = path.with_file_name(format!(".xen-interrupted-{}", Uuid::new_v4().simple()));
    let name: Vec<u16> = target.as_os_str().encode_wide().chain([0]).collect();
    let offset = std::mem::offset_of!(FILE_RENAME_INFO, FileName);
    let bytes = offset + name.len() * size_of::<u16>();
    // The variable-length Win32 record starts at native alignment.
    let mut buffer = vec![0u64; bytes.div_ceil(size_of::<u64>())];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    unsafe {
        (*info).FileNameLength = ((name.len() - 1) * size_of::<u16>()) as u32;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            (&raw mut (*info).FileName).cast(),
            name.len(),
        );
        if SetFileInformationByHandle(
            directory.as_raw_handle().cast(),
            FileRenameInfo,
            info.cast(),
            bytes as u32,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(target)
}

fn validate_record(record: &Recovery) -> io::Result<()> {
    let valid = is_normal_windows_path(&record.staging)
        && Uuid::parse_str(&record.id).ok().is_some_and(|id| {
            record
                .staging
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.strip_prefix(&stage_prefix(id)).is_some_and(|suffix| {
                        if record.ownership.is_some() {
                            Uuid::try_parse(suffix).is_ok_and(|nonce| {
                                nonce.get_version_num() == 4 && nonce.simple().to_string() == suffix
                            })
                        } else {
                            suffix.len() == 6
                                && suffix.bytes().all(|byte| byte.is_ascii_alphanumeric())
                        }
                    })
                })
        });
    if !valid {
        return Err(io::Error::other(
            "The temporary download path was not recognized.",
        ));
    }
    Ok(())
}

fn stage_parent(record: &Recovery) -> io::Result<File> {
    validate_record(record)?;
    let (parent, stamp) = open_directory(record.staging.parent().unwrap(), 0)?;
    if record
        .ownership
        .as_ref()
        .is_some_and(|owner| stamp != owner.parent)
    {
        return Err(io::Error::other(
            "The download destination directory changed.",
        ));
    }
    Ok(parent)
}

fn reservation_time_matches(created: u64, reserved_at: u64) -> bool {
    // FILETIME units are 100 ns. Compare against a two-second allowance for
    // filesystem timestamp rounding. Path, parent and empty-state checks also apply.
    created.saturating_add(20_000_000) >= reserved_at
}

fn clean_stage(record: &Recovery, interrupted: bool) -> io::Result<Option<String>> {
    let path = &record.staging;
    let (directory, stamp) = match open_directory(path, DELETE) {
        Ok(opened) => opened,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let Some(owner) = record.ownership.as_ref() else {
        return Ok(Some(
            "An older temporary download has no recorded directory identity and was left in place."
                .into(),
        ));
    };
    let entries: Vec<_> = fs::read_dir(path)?.collect::<io::Result<_>>()?;
    match owner.directory.as_ref() {
        Some(expected) if stamp != *expected => {
            return Err(io::Error::other(
                "The download staging directory identity changed.",
            ));
        }
        None if !reservation_time_matches(stamp.created, owner.reserved_at)
            || !entries.is_empty() =>
        {
            return Err(io::Error::other(
                "The unbound staging path is not a new, empty reservation.",
            ));
        }
        _ => {}
    }
    if !entries.is_empty() {
        let known_files = !interrupted
            && entries.iter().all(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| name.starts_with("media."))
                    && fs::symlink_metadata(entry.path()).is_ok_and(|meta| {
                        meta.is_file() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
                    })
            });
        if !known_files {
            let quarantine = quarantine_stage(&directory, path)?;
            return Ok(Some(format!(
                "Interrupted staging was isolated in {}.",
                quarantine.display()
            )));
        }
        for entry in entries {
            fs::remove_file(entry.path())?;
        }
    }
    remove_empty_stage(&directory)?;
    #[cfg(test)]
    tests::checkpoint("cleanup-marked", 0);
    Ok(None)
}

pub(crate) fn settle_download(
    state: &AppState,
    id: Uuid,
    completed: Option<Entry>,
) -> Option<String> {
    let Ok(mut settings) = state.settings.lock() else {
        return Some("Local settings are unavailable.".into());
    };
    let record = settings
        .recovery
        .as_ref()
        .filter(|record| record.id == id.to_string());
    if record.is_none() && completed.is_none() {
        return None;
    }
    #[cfg(test)]
    tests::checkpoint("before-cleanup", 0);
    let cleanup = record.map_or(Ok(None), |record| {
        let _parent = stage_parent(record)?;
        clean_stage(record, false)
    });
    #[cfg(test)]
    tests::checkpoint("after-cleanup", 0);
    let mut next = settings.clone();
    let warning = match cleanup {
        Ok(warning) => {
            next.recovery = None;
            warning
        }
        Err(error) => Some(format!(
            "Temporary download recovery will be retried at startup. {error}"
        )),
    };
    if let Some(entry) = completed {
        finish(&mut next, entry);
        if let Some(record) = next.recovery.as_mut() {
            record.receipt = None;
        }
    }
    match state.save(&next) {
        Ok(()) => {
            *settings = next;
            warning
        }
        Err(error) => Some(error),
    }
}

fn finish(settings: &mut Settings, entry: Entry) {
    settings.queue.retain(|job| job.id != entry.id);
    settings.history.retain(|item| item.id != entry.id);
    settings.history.insert(0, entry);
    settings.history.truncate(100);
}

pub(crate) fn recover(settings: &mut Settings) -> (bool, Option<String>) {
    let mut changed = false;
    let mut warning = None;
    if let Some(mut record) = settings.recovery.take() {
        let result = (|| {
            let _parent = stage_parent(&record)?;
            if let Some(receipt) = &record.receipt {
                let path = &receipt.entry.path;
                if receipt.entry.id == record.id
                    && is_normal_windows_path(path)
                    && path.parent() == record.staging.parent()
                    && engine::safe_media_extension(path)
                    && FileIdentity::read(path).ok().as_ref() == Some(&receipt.file)
                {
                    finish(settings, receipt.entry.clone());
                    changed = true;
                    warning = Some("Recovered a verified completed download.".into());
                    record.receipt = None;
                }
            }
            clean_stage(&record, true)
        })();
        match result {
            Ok(cleanup_warning) => {
                changed = true;
                warning = cleanup_warning.or(warning);
            }
            Err(error) => {
                settings.recovery = Some(record);
                warning = Some(format!(
                    "Download recovery left the staging path untouched. {error}"
                ));
            }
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
pub(crate) mod tests {
    use super::*;
    use crate::load_settings;
    use std::sync::{
        atomic::{AtomicBool, AtomicUsize},
        Arc, Mutex,
    };
    use tempfile::TempDir;

    thread_local! {
        static TOOL: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
        static PID: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    pub(crate) struct ToolCheckpoint;

    impl Drop for ToolCheckpoint {
        fn drop(&mut self) {
            TOOL.set(None);
            PID.set(0);
        }
    }

    pub(crate) fn tool_checkpoint(boundary: &'static str) -> ToolCheckpoint {
        TOOL.set(Some(boundary));
        ToolCheckpoint
    }

    pub(crate) fn observe_tool(pid: u32) {
        if TOOL.get() == Some("during-download") {
            PID.set(pid);
        }
        if TOOL.get() == Some("during-verification") {
            checkpoint("during-verification", pid);
        }
    }

    pub(crate) fn checkpoint(boundary: &str, pid: u32) {
        if std::env::var("XEN_DOWNLOAD_QA_BOUNDARY").as_deref() != Ok(boundary) {
            return;
        }
        let root = PathBuf::from(std::env::var_os("XEN_DOWNLOAD_QA_DIRECTORY").unwrap());
        fs::write(root.join("boundary.pending"), format!("{boundary} {pid}")).unwrap();
        fs::rename(root.join("boundary.pending"), root.join("boundary.txt")).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(30));
        panic!("The controller did not terminate the owned test process.");
    }

    pub(crate) fn transferred_bytes() {
        checkpoint("during-download", PID.get());
    }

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
        let stage = create_stage(&state, id, &destination).unwrap();
        let stage_path = stage.as_ref().to_path_buf();
        let source = stage_path.join("media.mp4");
        fs::write(&source, b"fixture identity").unwrap();
        let path = destination.join("published.mp4");
        let output = engine::Verified {
            path: path.clone(),
            title: "Fixture".into(),
            duration: 1.0,
            container: "mp4".into(),
            size: 16,
        };
        record_publish(&state, id, &source, &output).unwrap();
        engine::move_without_replacing(&source, &path).unwrap();
        drop(stage);

        let (mut loaded, _) = load_settings(&state.settings_file);
        assert!(recover(&mut loaded).0);
        assert!(loaded.queue.is_empty());
        assert_eq!(loaded.history.len(), 1);
        assert_eq!(loaded.history[0].id, id.to_string());
        assert_eq!(fs::read(&path).unwrap(), b"fixture identity");
        assert!(!stage_path.exists());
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
        let stage = create_stage(&state, id, &destination).unwrap();
        let stage_path = stage.as_ref().to_path_buf();
        let source = stage_path.join("media.mp4");
        let path = destination.join("published.mp4");
        fs::write(&source, b"pending").unwrap();
        fs::write(&path, b"another").unwrap();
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
        drop(stage);
        let (mut loaded, _) = load_settings(&state.settings_file);
        assert!(recover(&mut loaded).0);
        assert_eq!(fs::read(&path).unwrap(), b"another");
        assert!(loaded.history.is_empty());
        assert!(loaded.queue[0].phase == Phase::Interrupted);
        assert!(!stage_path.exists());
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
    #[ignore = "child of the Download recovery controller"]
    fn download_recovery_fixture() {
        let root = PathBuf::from(std::env::var_os("XEN_DOWNLOAD_QA_DIRECTORY").unwrap());
        let dest = root.join("Downloads");
        let id = Uuid::parse_str(&fs::read_to_string(root.join("id")).unwrap()).unwrap();
        let state = state(
            &root,
            vec![job(id, &dest, Phase::Downloading, "https://example.org/1")],
        );
        state.save(&state.settings.lock().unwrap()).unwrap();
        let origin = std::env::var("XEN_TEST_ORIGIN").unwrap();
        let boundary = std::env::var("XEN_DOWNLOAD_QA_BOUNDARY").unwrap();
        let route = if boundary == "during-download" {
            "slow/xen.mpd"
        } else {
            "combined.mp4"
        };
        let verified = engine::download_tracked(
            &engine::Tools::fixture().unwrap(),
            &format!("{origin}/{route}"),
            engine::Mode::Mp4,
            None,
            &dest,
            &AtomicBool::new(false),
            |_| {},
            |directory| create_stage(&state, id, directory),
            |file, verified| record_publish(&state, id, file, verified),
        )
        .unwrap();
        assert!(settle_download(&state, id, Some(Entry::from_verified(id, &verified))).is_none());
        checkpoint("receipt-finalized", 0);
    }

    #[test]
    #[ignore = "requires generated media and native ARM64 tools"]
    fn integration_download_recovery_checkpoints() {
        use std::{
            process::{Command, Stdio},
            time::{Duration, Instant},
        };
        use windows_sys::Win32::{
            Foundation::{CloseHandle, WAIT_OBJECT_0, WAIT_TIMEOUT},
            System::Threading::{OpenProcess, WaitForSingleObject},
        };

        let boundaries = [
            "before-intent",
            "intent-writing",
            "intent-durable",
            "before-staging",
            "staging-created",
            "staging-bound",
            "before-worker",
            "during-download",
            "worker-exited",
            "during-verification",
            "before-publication",
            "published",
            "before-cleanup",
            "cleanup-marked",
            "after-cleanup",
            "receipt-finalized",
        ];
        for (index, boundary) in boundaries.into_iter().enumerate() {
            let fixture = TempDir::new().unwrap();
            let root = fixture.path().canonicalize().unwrap();
            let destination = root.join("Downloads");
            fs::create_dir(&destination).unwrap();
            let existing = destination.join("Existing.mp4");
            fs::write(&existing, b"stable original").unwrap();
            let unrelated = destination.join(format!("{}unrelated", stage_prefix(Uuid::new_v4())));
            fs::create_dir(&unrelated).unwrap();
            fs::write(unrelated.join("keep.txt"), b"outside recovery").unwrap();
            let id = Uuid::new_v4();
            fs::write(root.join("id"), id.to_string()).unwrap();
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "queue_store::tests::download_recovery_fixture",
                    "--ignored",
                ])
                .env("XEN_DOWNLOAD_QA_DIRECTORY", &root)
                .env("XEN_DOWNLOAD_QA_BOUNDARY", boundary)
                .env("TMP", &root)
                .env("TEMP", &root)
                .stdin(Stdio::null())
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(40);
            let pid = loop {
                if let Ok(marker) = fs::read_to_string(root.join("boundary.txt")) {
                    let (reached, pid) = marker.split_once(' ').unwrap();
                    assert_eq!(reached, boundary);
                    break pid.parse::<u32>().unwrap();
                }
                assert!(
                    child.try_wait().unwrap().is_none(),
                    "Fixture stopped before {boundary}"
                );
                if Instant::now() >= deadline {
                    child.kill().unwrap();
                    child.wait().unwrap();
                    panic!("Timed out before {boundary}");
                }
                std::thread::sleep(Duration::from_millis(15));
            };
            let tool = (pid > 0).then(|| unsafe { OpenProcess(0x0010_0000, 0, pid) });
            if let Some(tool) = tool {
                assert!(!tool.is_null());
                assert_eq!(unsafe { WaitForSingleObject(tool, 0) }, WAIT_TIMEOUT);
            }
            child.kill().unwrap();
            assert!(!child.wait().unwrap().success());
            if let Some(tool) = tool {
                let status = unsafe { WaitForSingleObject(tool, 5000) };
                unsafe { CloseHandle(tool) };
                assert_eq!(
                    status, WAIT_OBJECT_0,
                    "Owned worker survived host termination"
                );
            }

            let state = state(&root, Vec::new());
            let published = index >= 11;
            let (mut loaded, load_error) = load_settings(&state.settings_file);
            assert!(load_error.is_none());
            recover(&mut loaded);
            state.save(&loaded).unwrap();
            assert!(
                loaded.recovery.is_none(),
                "Recovery at {boundary} retained an owned stage"
            );
            assert_eq!(loaded.history.len(), usize::from(published));
            if published {
                assert!(loaded.queue.is_empty());
                assert_eq!(loaded.history[0].id, id.to_string());
                assert_eq!(
                    fs::metadata(&loaded.history[0].path).unwrap().len(),
                    loaded.history[0].size.unwrap()
                );
            } else {
                assert_eq!(loaded.queue.len(), 1);
                assert!(loaded.queue[0].phase == Phase::Interrupted);
            }
            assert_eq!(fs::read(&existing).unwrap(), b"stable original");
            assert_eq!(
                fs::read(unrelated.join("keep.txt")).unwrap(),
                b"outside recovery"
            );
            assert!(fs::read_dir(&destination).unwrap().all(|entry| {
                !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(&stage_prefix(id))
            }));
            let (mut second, _) = load_settings(&state.settings_file);
            assert!(!recover(&mut second).0);
            assert_eq!(second.history.len(), usize::from(published));
            if boundary == "during-download" {
                *state.settings.lock().unwrap() = second;
                let origin = std::env::var("XEN_TEST_ORIGIN").unwrap();
                let verified = engine::download_tracked(
                    &engine::Tools::fixture().unwrap(),
                    &format!("{origin}/combined.mp4"),
                    engine::Mode::Mp4,
                    None,
                    &destination,
                    &AtomicBool::new(false),
                    |_| {},
                    |directory| create_stage(&state, id, directory),
                    |file, verified| record_publish(&state, id, file, verified),
                )
                .unwrap();
                assert!(
                    settle_download(&state, id, Some(Entry::from_verified(id, &verified)))
                        .is_none()
                );
                let (mut retried, _) = load_settings(&state.settings_file);
                assert!(!recover(&mut retried).0);
                assert!(retried.queue.is_empty());
                assert_eq!(retried.history.len(), 1);
                assert_eq!(retried.history[0].id, id.to_string());
            }
            println!("{boundary}: published={published}, worker={pid}, two restarts passed");
        }
    }

    #[test]
    fn rounded_creation_time_allows_only_an_empty_reserved_directory() {
        let root = TempDir::new().unwrap();
        let destination = root.path().canonicalize().unwrap();
        let state = state(&destination, Vec::new());
        let stage = create_stage(&state, Uuid::new_v4(), &destination).unwrap();
        let path = stage.as_ref().to_path_buf();
        drop(stage);

        let mut settings = state.settings.lock().unwrap().clone();
        let owner = settings
            .recovery
            .as_mut()
            .unwrap()
            .ownership
            .as_mut()
            .unwrap();
        let created = owner.directory.take().unwrap().created;
        owner.reserved_at = created + 20_000_001;
        assert!(recover(&mut settings)
            .1
            .unwrap()
            .contains("not a new, empty reservation"));
        assert!(path.is_dir());
        settings
            .recovery
            .as_mut()
            .unwrap()
            .ownership
            .as_mut()
            .unwrap()
            .reserved_at = created + 150_000;
        fs::write(path.join("keep.txt"), b"unexpected").unwrap();
        assert!(recover(&mut settings)
            .1
            .unwrap()
            .contains("not a new, empty reservation"));
        assert_eq!(fs::read(path.join("keep.txt")).unwrap(), b"unexpected");
        fs::remove_file(path.join("keep.txt")).unwrap();
        assert!(recover(&mut settings).0);
        assert!(!path.exists());
        assert!(settings.recovery.is_none());
    }

    #[test]
    fn substituted_stage_is_left_untouched() {
        let root = TempDir::new().unwrap();
        let destination = root.path().canonicalize().unwrap();
        let state = state(&destination, Vec::new());
        let stage = create_stage(&state, Uuid::new_v4(), &destination).unwrap();
        let path = stage.as_ref().to_path_buf();
        drop(stage);
        fs::rename(&path, destination.join("Original stage")).unwrap();
        fs::create_dir(&path).unwrap();
        fs::write(path.join("keep.txt"), b"unrelated").unwrap();
        let (mut loaded, _) = load_settings(&state.settings_file);
        assert!(recover(&mut loaded).1.unwrap().contains("identity changed"));
        assert!(loaded.recovery.is_some());
        assert_eq!(fs::read(path.join("keep.txt")).unwrap(), b"unrelated");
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
