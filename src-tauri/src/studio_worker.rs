use crate::process::{self, Isolation};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, Ordering},
        OnceLock,
    },
    time::Duration,
};
use uuid::Uuid;
use windows_sys::Win32::{
    Foundation::{LocalFree, ERROR_DISK_FULL},
    Security::{
        Authorization::{
            GetSecurityInfo, SetEntriesInAclW, SetSecurityInfo, EXPLICIT_ACCESS_W, GRANT_ACCESS,
            SE_FILE_OBJECT, TRUSTEE_IS_SID, TRUSTEE_IS_UNKNOWN,
        },
        FreeSid,
        Isolation::{CreateAppContainerProfile, DeleteAppContainerProfile},
        DACL_SECURITY_INFORMATION, PSID, SUB_CONTAINERS_AND_OBJECTS_INHERIT,
    },
    Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetFileInformationByHandle, GetFinalPathNameByHandleW,
        BY_HANDLE_FILE_INFORMATION, DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_EXECUTE,
        FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_READ_ATTRIBUTES, FILE_SHARE_READ,
        FILE_SHARE_WRITE, READ_CONTROL, WRITE_DAC,
    },
};

static MODE: OnceLock<(bool, Result<Broker, String>)> = OnceLock::new();

fn requested() -> bool {
    cfg!(all(feature = "installed", not(test)))
        || std::env::var_os("XEN_STUDIO_APPCONTAINER").as_deref() == Some("1".as_ref())
}

pub(super) fn configure(app_data: &Path) -> Option<String> {
    let requested = requested();
    let (_, broker) = MODE.get_or_init(|| {
        let result = Broker::open(&app_data.join("studio-worker-v1"))
            .and_then(|broker| {
                broker.recover()?;
                Ok(broker)
            })
            .map_err(|error| error.to_string());
        (requested, result)
    });
    match broker {
        Ok(_) => None,
        Err(error) => Some(format!("Studio worker recovery needs attention. {error}")),
    }
}

pub(super) fn diagnostic() -> Option<&'static str> {
    match MODE.get() {
        Some((true, Ok(_))) if cfg!(feature = "installed") => Some("AppContainer enabled"),
        Some((true, Ok(_))) => Some("Development AppContainer enabled"),
        Some((true, Err(_))) => Some("AppContainer blocked by recovery"),
        _ => None,
    }
}

pub(super) fn active() -> Result<Option<Broker>, String> {
    #[cfg(test)]
    if let Some(broker) = TEST_BROKER.with_borrow(Clone::clone) {
        return Ok(Some(broker));
    }
    match MODE.get() {
        Some((true, result)) => result
            .as_ref()
            .map(|broker| Some(broker.clone()))
            .map_err(|error| format!("The isolated Studio worker is unavailable. {error}")),
        None if requested() => Err(
            "The isolated Studio worker was requested, but its recovery state is unavailable."
                .into(),
        ),
        _ => Ok(None),
    }
}

#[derive(Clone)]
pub(super) struct Broker(PathBuf);

#[cfg(test)]
thread_local! {
    static TEST_BROKER: std::cell::RefCell<Option<Broker>> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
pub(super) struct TestBroker;
#[cfg(test)]
impl Drop for TestBroker {
    fn drop(&mut self) {
        TEST_BROKER.replace(None);
    }
}
#[cfg(test)]
pub(super) fn recover_fixture(root: &Path) {
    if std::env::var_os("XEN_TEST_INTEGRATED_WORKER").is_none() {
        return;
    }
    let broker = Broker::open(&root.join("studio-worker-v1")).unwrap();
    broker.recover().unwrap();
    broker.recover().unwrap();
    assert_eq!(fs::read_dir(&broker.0).unwrap().count(), 1);
}

#[cfg(test)]
pub(super) fn enable_in_fixture(root: &Path) -> Option<TestBroker> {
    if std::env::var_os("XEN_TEST_INTEGRATED_WORKER").is_none() {
        return None;
    }
    let broker = Broker::open(&root.join("studio-worker-v1")).unwrap();
    assert!(TEST_BROKER.replace(Some(broker)).is_none());
    Some(TestBroker)
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    schema: u8,
    id: Uuid,
    tool: String,
    input_arguments: Vec<usize>,
    has_output: bool,
    phase: Phase,
    pid: Option<u32>,
    #[serde(default)]
    staging_identity: Option<FileStamp>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Intent,
    Profile,
    Staging,
    Grants,
    Launching,
    Running,
    WorkerComplete,
    Transferred,
    Cleanup,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct FileStamp {
    volume: u32,
    index_high: u32,
    index_low: u32,
}

fn handle_info(file: &File) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info)
}

fn stamp(file: &File) -> io::Result<FileStamp> {
    let info = handle_info(file)?;
    Ok(FileStamp {
        volume: info.dwVolumeSerialNumber,
        index_high: info.nFileIndexHigh,
        index_low: info.nFileIndexLow,
    })
}

fn validate_handle_path(file: &File, requested: &Path) -> io::Result<()> {
    let handle = file.as_raw_handle().cast();
    let length = unsafe { GetFinalPathNameByHandleW(handle, null_mut(), 0, 0) };
    if length == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut buffer = vec![0; length as usize];
    let used = unsafe { GetFinalPathNameByHandleW(handle, buffer.as_mut_ptr(), length, 0) };
    if used == 0 {
        return Err(io::Error::last_os_error());
    }
    if used >= length {
        return Err(io::Error::other("Studio path changed while opening"));
    }
    let opened = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..used as usize]));
    if dunce::simplified(&opened) != dunce::simplified(requested) {
        return Err(io::Error::other(
            "Studio path resolved to a different location",
        ));
    }
    Ok(())
}

fn remove_staging(work: &Path, expected: Option<FileStamp>, legacy: bool) -> io::Result<()> {
    let directory = match directory_lock(work) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    match expected {
        Some(identity) if identity != stamp(&directory)? => {
            return Err(io::Error::other(
                "Studio staging directory identity changed",
            ));
        }
        None if legacy || fs::read_dir(work)?.next().is_some() => {
            return Err(io::Error::other("Studio staging has no recorded identity"));
        }
        _ => {}
    }
    clear_staging_children(work, 0)?;
    drop(directory);
    // The final call is deliberately nonrecursive after releasing the handle.
    fs::remove_dir(work)
}

pub(super) fn clean_owned_jobs(root: &Path, prefix: &str) -> io::Result<()> {
    let _root = match directory_lock(root) {
        Ok(root) => root,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name();
        if name
            .to_str()
            .and_then(|name| name.strip_prefix(prefix))
            .is_some_and(|suffix| {
                suffix.len() == 6 && suffix.bytes().all(|ch| ch.is_ascii_alphanumeric())
            })
        {
            let path = entry.path();
            let handle = directory_lock(&path)?;
            clear_staging_children(&path, 0)?;
            drop(handle);
            fs::remove_dir(path)?;
        }
    }
    Ok(())
}

fn clear_staging_children(directory: &Path, depth: usize) -> io::Result<()> {
    if depth > 128 {
        return Err(io::Error::other(
            "Studio staging cleanup reached its directory depth limit",
        ));
    }
    for item in fs::read_dir(directory)? {
        let path = item?.path();
        let attributes = fs::symlink_metadata(&path)?.file_attributes();
        if attributes & FILE_ATTRIBUTE_DIRECTORY == 0 {
            fs::remove_file(path)?;
            continue;
        }
        if attributes & FILE_ATTRIBUTE_REPARSE_POINT == 0 {
            let child = directory_lock(&path)?;
            clear_staging_children(&path, depth + 1)?;
            drop(child);
        }
        // Remove an empty directory or the reparse entry itself. Never enumerate
        // through a junction or directory symbolic link.
        fs::remove_dir(path)?;
    }
    Ok(())
}

pub(super) fn directory_lock(path: &Path) -> io::Result<File> {
    let directory = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    let meta = directory.metadata()?;
    if !meta.is_dir() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other("Expected a resolved, ordinary directory"));
    }
    validate_handle_path(&directory, path)?;
    Ok(directory)
}

pub(super) fn regular_file(path: &Path, single_link: bool) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other("Expected an ordinary file"));
    }
    validate_handle_path(&file, path)?;
    if single_link && handle_info(&file)?.nNumberOfLinks != 1 {
        return Err(io::Error::other("Worker output has unexpected hard links"));
    }
    Ok(file)
}

fn profile_name(id: Uuid) -> Vec<u16> {
    format!("XenStudioDev.{}", id.simple())
        .encode_utf16()
        .chain([0])
        .collect()
}

fn delete_profile(id: Uuid) -> io::Result<()> {
    let result = unsafe { DeleteAppContainerProfile(profile_name(id).as_ptr()) };
    match result as u32 {
        0 | 0x8007_0002 | 0x8007_0490 => Ok(()),
        _ => Err(io::Error::other(format!(
            "DeleteAppContainerProfile returned {result:#010x}"
        ))),
    }
}

struct Sid(PSID);

impl Sid {
    fn create(id: Uuid) -> io::Result<Self> {
        let name = profile_name(id);
        let mut sid = null_mut();
        let result = unsafe {
            CreateAppContainerProfile(
                name.as_ptr(),
                name.as_ptr(),
                name.as_ptr(),
                null(),
                0,
                &mut sid,
            )
        };
        if result != 0 || sid.is_null() {
            return Err(io::Error::other(format!(
                "CreateAppContainerProfile returned {result:#010x}"
            )));
        }
        Ok(Self(sid))
    }

    fn grant(&self, file: &File, permissions: u32, inheritance: u32) -> io::Result<()> {
        let handle = file.as_raw_handle();
        let mut descriptor = LocalAllocation(null_mut());
        let mut existing = null_mut();
        win32(unsafe {
            GetSecurityInfo(
                handle,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                &mut existing,
                null_mut(),
                &mut descriptor.0,
            )
        })?;
        // A null DACL would already grant everyone access. Reject it before launch.
        if existing.is_null() {
            return Err(io::Error::other("Studio staging has no discretionary ACL"));
        }
        let mut entry = EXPLICIT_ACCESS_W {
            grfAccessPermissions: permissions,
            grfAccessMode: GRANT_ACCESS,
            grfInheritance: inheritance,
            ..Default::default()
        };
        entry.Trustee.TrusteeForm = TRUSTEE_IS_SID;
        entry.Trustee.TrusteeType = TRUSTEE_IS_UNKNOWN;
        entry.Trustee.ptstrName = self.0.cast();
        let mut updated = null_mut();
        let result = unsafe { SetEntriesInAclW(1, &entry, existing, &mut updated) };
        let _updated = LocalAllocation(updated.cast());
        win32(result)?;
        if updated.is_null() {
            return Err(io::Error::other("Windows returned no updated staging ACL"));
        }
        win32(unsafe {
            SetSecurityInfo(
                handle,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                null_mut(),
                null_mut(),
                updated,
                null(),
            )
        })
    }
}

struct LocalAllocation(*mut std::ffi::c_void);

impl Drop for LocalAllocation {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

fn win32(code: u32) -> io::Result<()> {
    match code {
        0 => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

fn grant_target(path: &Path, directory: bool) -> io::Result<File> {
    let file = OpenOptions::new()
        .access_mode(READ_CONTROL | WRITE_DAC | FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    let metadata = file.metadata()?;
    if metadata.is_dir() != directory
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || (!directory && handle_info(&file)?.nNumberOfLinks != 1)
    {
        return Err(io::Error::other("Unexpected Studio stage grant target"));
    }
    validate_handle_path(&file, path)?;
    Ok(file)
}

impl Drop for Sid {
    fn drop(&mut self) {
        unsafe { FreeSid(self.0) };
    }
}

fn acl(path: &Path, args: &[&str]) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    let system = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Windows system folder is unavailable"))?;
    let result = std::process::Command::new(system.join("System32/icacls.exe"))
        .creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW)
        .arg(path)
        .args(args)
        .output()?;
    if !result.status.success() {
        return Err(io::Error::other(format!(
            "Windows ACL operation failed ({})",
            result.status
        )));
    }
    Ok(())
}

#[derive(Debug)]
struct WorkerCancelled;

impl std::fmt::Display for WorkerCancelled {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(super::CANCELLED)
    }
}

impl std::error::Error for WorkerCancelled {}

fn worker_io_error(context: &str, error: io::Error) -> String {
    if error
        .get_ref()
        .is_some_and(|source| source.is::<WorkerCancelled>())
    {
        return super::CANCELLED.into();
    }
    format!("{context} {error}")
}

fn copy_file(
    mut source: impl Read,
    target: &mut impl Write,
    cancel: &AtomicBool,
) -> io::Result<()> {
    let mut buffer = vec![0; 1024 * 1024];
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, WorkerCancelled));
        }
        let read = source.read(&mut buffer)?;
        if read == 0 {
            // Snapshots are disposable and read only by a subsequent live worker.
            return Ok(());
        }
        target.write_all(&buffer[..read])?;
    }
}

fn require_space(path: &Path, bytes: u64) -> io::Result<()> {
    let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut available = 0;
    if unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut available, null_mut(), null_mut()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    if available < bytes {
        return Err(io::Error::from_raw_os_error(ERROR_DISK_FULL as i32));
    }
    Ok(())
}

fn copy_snapshot(source: File, target: &Path, cancel: &AtomicBool) -> io::Result<()> {
    let parent = target
        .parent()
        .ok_or_else(|| io::Error::other("Missing snapshot directory"))?;
    require_space(parent, source.metadata()?.len())?;
    let mut output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(target)?;
    copy_file(source, &mut output, cancel)
}

#[cfg(test)]
pub(super) struct Timing {
    active: bool,
    checkpoint: std::time::Instant,
}

#[cfg(test)]
impl Timing {
    pub(super) fn new() -> Self {
        Self {
            active: std::env::var_os("XEN_STUDIO_PROFILE").is_some(),
            checkpoint: std::time::Instant::now(),
        }
    }

    pub(super) fn mark(&mut self, phase: &str) {
        if self.active {
            let now = std::time::Instant::now();
            println!(
                "XEN-TIMING {phase}={:.3}",
                (now - self.checkpoint).as_secs_f64() * 1_000.0
            );
            self.checkpoint = now;
        }
    }
}

impl Broker {
    pub(super) fn recover_voice(root: &Path) -> io::Result<()> {
        let path = root.join("worker");
        if path.exists() {
            Self::open(&path)?.recover()?;
        }
        Ok(())
    }

    pub(super) fn voice(root: &Path) -> Result<Self, String> {
        active()?.ok_or("Voice Studio requires the isolated Studio worker.")?;
        let broker = Self::open(&root.join("worker"))
            .map_err(|_| "Could not open local voice working storage.")?;
        broker
            .recover()
            .map_err(|_| "The previous local voice job needs recovery.")?;
        Ok(broker)
    }

    fn open(path: &Path) -> io::Result<Self> {
        let parent = dunce::canonicalize(
            path.parent()
                .ok_or_else(|| io::Error::other("No worker parent"))?,
        )?;
        let _parent = directory_lock(&parent)?;
        let path = parent.join(
            path.file_name()
                .ok_or_else(|| io::Error::other("No worker root name"))?,
        );
        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
        directory_lock(&path)?;
        Ok(Self(path))
    }

    fn lock(&self) -> io::Result<(File, File)> {
        let directory = directory_lock(&self.0)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(self.0.join("owner.lock"))?;
        if lock.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other("Unexpected worker owner lock"));
        }
        Ok((directory, lock))
    }

    fn journal(&self, entry: &Journal) -> io::Result<()> {
        let mut next = tempfile::NamedTempFile::new_in(&self.0)?;
        serde_json::to_writer(next.as_file_mut(), entry)?;
        next.as_file().sync_all()?;
        let destination = self.0.join(format!("{}.json", entry.id));
        let mut next = Some(next);
        crate::retry_metadata_replace(|| {
            match next
                .take()
                .expect("a pending journal file")
                .persist(&destination)
            {
                Ok(_) => Ok(()),
                Err(error) => {
                    next = Some(error.file);
                    Err(error.error)
                }
            }
        })?;
        Ok(())
    }

    fn cleanup(&self, entry: &mut Journal) -> io::Result<()> {
        entry.phase = Phase::Cleanup;
        self.journal(entry)?;
        let work = self.0.join(entry.id.to_string());
        remove_staging(&work, entry.staging_identity, entry.schema == 1)?;
        #[cfg(test)]
        checkpoint("worker-revoked", 0)?;
        delete_profile(entry.id)?;
        #[cfg(test)]
        checkpoint("worker-profile-deleted", 0)?;
        fs::remove_file(self.0.join(format!("{}.json", entry.id)))
    }

    fn recover(&self) -> io::Result<()> {
        let _lock = self.lock()?;
        let mut failed = Vec::new();
        for item in fs::read_dir(&self.0)? {
            let path = item?.path();
            let Some(id) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| Uuid::parse_str(s).ok())
            else {
                continue;
            };
            if path.file_name().and_then(|name| name.to_str())
                != Some(format!("{id}.json").as_str())
            {
                continue;
            }
            let result = (|| -> io::Result<()> {
                let file = regular_file(&path, true)?;
                if file.metadata()?.len() > 4096 {
                    return Err(io::Error::other("Oversized worker journal"));
                }
                let mut entry: Journal = serde_json::from_reader(file)?;
                if !matches!(entry.schema, 1 | 2)
                    || entry.id != id
                    || id.get_version_num() != 4
                    || !matches!(
                        entry.tool.as_str(),
                        "ffmpeg.exe"
                            | "ffprobe.exe"
                            | super::voice::WORKER
                            | super::transcription::WORKER
                    )
                {
                    return Err(io::Error::other("Unrecognized Studio worker journal"));
                }
                self.cleanup(&mut entry)
            })();
            if let Err(error) = result {
                failed.push(format!("{id}: {error}"));
            }
        }
        if failed.is_empty() {
            Ok(())
        } else {
            Err(io::Error::other(failed.join(", ")))
        }
    }

    pub(super) fn execute(
        &self,
        exe: &Path,
        args: &[String],
        output: Option<&Path>,
        cancel: &AtomicBool,
        timeout: Option<Duration>,
        lines: impl FnMut(&str),
    ) -> Result<(), String> {
        let tool = exe
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| matches!(*name, "ffmpeg.exe" | "ffprobe.exe"))
            .ok_or("Unsupported isolated Studio tool.")?;
        self.execute_job(
            tool, exe, args, output, None, None, None, cancel, timeout, lines,
        )
    }

    pub(super) fn execute_captioned(
        &self,
        exe: &Path,
        args: &[String],
        output: &Path,
        ass: &str,
        cancel: &AtomicBool,
        timeout: Duration,
        lines: impl FnMut(&str),
    ) -> Result<(), String> {
        if exe.file_name().and_then(|name| name.to_str()) != Some("ffmpeg.exe")
            || ass.len() > 128 * 1024
        {
            return Err("Invalid isolated caption render request.".into());
        }
        self.execute_job(
            "ffmpeg.exe",
            exe,
            args,
            Some(output),
            None,
            Some(ass),
            None,
            cancel,
            Some(timeout),
            lines,
        )
    }

    pub(super) fn execute_voice(
        &self,
        request: &super::voice::VoiceRequest<'_>,
        output: &Path,
        cancel: &AtomicBool,
        lines: impl FnMut(&str),
    ) -> Result<(), String> {
        self.execute_job(
            super::voice::WORKER,
            &request.pack.join(super::voice::WORKER),
            &[],
            Some(output),
            Some(request),
            None,
            None,
            cancel,
            Some(Duration::from_secs(360)),
            lines,
        )
        .map_err(|error| {
            if cancel.load(Ordering::Acquire) || error == super::CANCELLED {
                super::CANCELLED.to_owned()
            } else {
                "Local voice generation failed. Verify the voice pack and retry with a shorter script.".into()
            }
        })
    }

    pub(super) fn execute_asr(
        &self,
        request: &super::transcription::Request<'_>,
        cancel: &AtomicBool,
        lines: impl FnMut(&str),
    ) -> Result<(), String> {
        self.execute_job(
            super::transcription::WORKER,
            &request.pack.join(super::transcription::WORKER),
            &[],
            None,
            None,
            None,
            Some(request),
            cancel,
            Some(Duration::from_secs(120 + 20 * request.wavs.len() as u64)),
            lines,
        )
        .map_err(|_| {
            if cancel.load(Ordering::Acquire) {
                super::CANCELLED.into()
            } else {
                "Local transcription failed. Verify the model pack and source audio.".into()
            }
        })
    }

    fn execute_job(
        &self,
        tool: &str,
        exe: &Path,
        args: &[String],
        output: Option<&Path>,
        voice: Option<&super::voice::VoiceRequest<'_>>,
        ass: Option<&str>,
        asr: Option<&super::transcription::Request<'_>>,
        cancel: &AtomicBool,
        timeout: Option<Duration>,
        lines: impl FnMut(&str),
    ) -> Result<(), String> {
        let _lock = self
            .lock()
            .map_err(|error| format!("Could not lock Studio worker recovery. {error}"))?;
        let mut entry = Journal {
            schema: 2,
            id: Uuid::new_v4(),
            tool: tool.into(),
            input_arguments: args
                .windows(2)
                .enumerate()
                .filter_map(|(index, pair)| (pair[0] == "-i").then_some(index + 1))
                .collect(),
            has_output: output.is_some(),
            phase: Phase::Intent,
            pid: None,
            staging_identity: None,
        };
        self.journal(&entry)
            .map_err(|error| format!("Could not record Studio worker ownership. {error}"))?;
        #[cfg(test)]
        checkpoint("worker-intent", 0).map_err(|error| error.to_string())?;
        let result = self.execute_owned(
            &mut entry, exe, args, output, voice, ass, asr, cancel, timeout, lines,
        );
        #[cfg(test)]
        let mut timing = Timing::new();
        let cleanup = self.cleanup(&mut entry);
        #[cfg(test)]
        timing.mark("cleanup");
        match cleanup {
            Ok(()) => result,
            Err(error) => Err(format!(
                "Studio worker cleanup will be retried on restart. {} {error}",
                result.err().unwrap_or_default()
            )),
        }
    }

    fn execute_owned(
        &self,
        entry: &mut Journal,
        exe: &Path,
        args: &[String],
        output: Option<&Path>,
        voice: Option<&super::voice::VoiceRequest<'_>>,
        ass: Option<&str>,
        asr: Option<&super::transcription::Request<'_>>,
        cancel: &AtomicBool,
        timeout: Option<Duration>,
        lines: impl FnMut(&str),
    ) -> Result<(), String> {
        #[cfg(test)]
        let mut timing = Timing::new();
        let mut action = "Create isolated worker profile";
        let mut prepare = || -> io::Result<_> {
            let sid = Sid::create(entry.id)?;
            entry.phase = Phase::Profile;
            action = "Persist worker profile";
            self.journal(entry)?;
            #[cfg(test)]
            checkpoint("worker-profile", 0)?;
            #[cfg(test)]
            timing.mark("profile");
            let work = self.0.join(entry.id.to_string());
            action = "Create isolated worker directory";
            fs::create_dir(&work)?;
            action = "Open and check worker directory identity";
            let work_handle = directory_lock(&work)?;
            entry.staging_identity = Some(stamp(&work_handle)?);
            action = "Persist worker directory identity";
            self.journal(entry)?;
            let inputs = work.join("inputs");
            let scratch = work.join("scratch");
            action = "Create worker input and scratch directories";
            fs::create_dir(&inputs)?;
            fs::create_dir(&scratch)?;
            entry.phase = Phase::Staging;
            action = "Persist worker staging";
            self.journal(entry)?;
            #[cfg(test)]
            checkpoint("worker-staging", 0)?;
            let tool = work.join(&entry.tool);
            #[cfg(test)]
            timing.mark("staging");
            action = "Open bundled worker executable";
            if let Some(voice) = voice {
                super::voice::verify_pack(voice.pack, Some((&work, &inputs)), cancel)?;
            } else if let Some(asr) = asr {
                super::transcription::verify(asr.pack, Some((&work, &inputs)), cancel)?;
                if !(1..=64).contains(&asr.wavs.len()) {
                    return Err(io::Error::other("Invalid transcription input count"));
                }
                for (index, wav) in asr.wavs.iter().enumerate() {
                    let wav = regular_file(wav, true)?;
                    if wav.metadata()?.len() > 900_000 {
                        return Err(io::Error::other("Transcription input is too large"));
                    }
                    copy_snapshot(wav, &inputs.join(format!("source-{index:03}.wav")), cancel)?;
                }
            } else {
                let bundled = regular_file(exe, false)?;
                action = "Copy worker executable into staging";
                copy_snapshot(bundled, &tool, cancel)?;
            }
            #[cfg(test)]
            timing.mark("tool-copy");
            if let Some(ass) = ass {
                fs::write(inputs.join("captions.ass"), ass.as_bytes())?;
            }
            let mut rewritten = args.to_vec();
            let expected_output = output.map(|path| format!("file:{}", path.to_string_lossy()));
            let mut staged_output = scratch.join("result");
            let mut snapshots = std::collections::HashMap::<&Path, String>::new();
            for (i, arg) in args.iter().enumerate() {
                let is_input = i > 0 && args[i - 1] == "-i";
                if is_input {
                    let source = Path::new(arg.strip_prefix("file:").ok_or_else(|| {
                        io::Error::other("Studio worker input must be a local file")
                    })?);
                    if !super::media::is_local(source) {
                        return Err(io::Error::other(
                            "Studio worker input must be on a local drive",
                        ));
                    }
                    if let Some(staged) = snapshots.get(source) {
                        rewritten[i] = staged.clone();
                        continue;
                    }
                    let path = inputs.join(format!("{i}.media"));
                    action = "Resolve source directory";
                    let parent = dunce::canonicalize(
                        source
                            .parent()
                            .ok_or_else(|| io::Error::other("Missing source parent"))?,
                    )?;
                    if parent != dunce::simplified(source.parent().unwrap()) {
                        return Err(io::Error::other(
                            "Studio worker input parent was redirected",
                        ));
                    }
                    action = "Open source directory";
                    let _source_parent = directory_lock(&parent)?;
                    action = "Open source media";
                    let handle = regular_file(source, false)?;
                    #[cfg(test)]
                    timing.mark("source-validation");
                    action = "Check temporary space for source media";
                    let size = handle.metadata()?.len();
                    super::media::free_space(&inputs, size.saturating_add(64 * 1024 * 1024))
                        .map_err(io::Error::other)?;
                    action = "Copy source media into staging";
                    copy_snapshot(handle, &path, cancel)?;
                    #[cfg(test)]
                    timing.mark("source-copy");
                    let staged = format!("file:{}", path.display());
                    snapshots.insert(source, staged.clone());
                    rewritten[i] = staged;
                } else if arg.starts_with("file:") {
                    if i + 1 != args.len() || Some(arg) != expected_output.as_ref() {
                        return Err(io::Error::other("Unregistered Studio worker file argument"));
                    }
                    rewritten[i] = format!("file:{}", staged_output.display());
                }
            }
            if let Some(voice) = voice {
                let script = inputs.join("script.txt");
                fs::write(&script, voice.script)?;
                let output_dir = scratch.join("speech");
                staged_output = output_dir.join("1.wav");
                rewritten = vec![
                    "piper".into(),
                    inputs.join("model").to_string_lossy().into_owned(),
                    script.to_string_lossy().into_owned(),
                    output_dir.to_string_lossy().into_owned(),
                    "1".into(),
                    format!("{:.2}", f64::from(voice.rate) / 100.0),
                ];
            } else if let Some(asr) = asr {
                rewritten = super::transcription::Request::args(&inputs, asr.wavs.len());
            } else if output.is_some() && args.last() != expected_output.as_ref() {
                return Err(io::Error::other("Unregistered Studio worker output"));
            }
            let read_execute = FILE_GENERIC_READ | FILE_GENERIC_EXECUTE;
            action = "Open worker directory for the scoped grant";
            let work_grant = grant_target(&work, true)?;
            if stamp(&work_grant)? != stamp(&work_handle)? {
                return Err(io::Error::other(
                    "Studio staging changed before permissions",
                ));
            }
            action = "Grant access to the isolated worker directory";
            sid.grant(&work_grant, read_execute, 0)?;
            #[cfg(test)]
            checkpoint("worker-partial-grant", 0)?;
            action = "Grant access to the staged worker executable";
            sid.grant(&grant_target(&tool, false)?, read_execute, 0)?;
            if voice.is_some() {
                for name in super::voice::LIBRARIES {
                    sid.grant(&grant_target(&work.join(name), false)?, read_execute, 0)?;
                }
            }
            if asr.is_some() {
                for library in super::transcription::LIBRARIES {
                    sid.grant(&grant_target(&work.join(library), false)?, read_execute, 0)?;
                }
            }
            action = "Grant read access to the staged inputs";
            sid.grant(
                &grant_target(&inputs, true)?,
                read_execute,
                SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            )?;
            action = "Grant access to isolated scratch";
            sid.grant(
                &grant_target(&scratch, true)?,
                read_execute | FILE_GENERIC_WRITE | DELETE,
                SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            )?;
            action = "Set the scratch integrity level";
            acl(&scratch, &["/setintegritylevel", "(OI)(CI)L"])?;
            #[cfg(test)]
            timing.mark("permissions");
            entry.phase = Phase::Grants;
            action = "Persist worker grants";
            self.journal(entry)?;
            #[cfg(test)]
            checkpoint("worker-grants", 0)?;
            entry.phase = Phase::Launching;
            action = "Persist the worker launch intent";
            self.journal(entry)?;
            #[cfg(test)]
            checkpoint("worker-launching", 0)?;
            Ok((sid, scratch, tool, rewritten, staged_output))
        };
        let prepared = prepare();
        let (sid, scratch, tool, args, staged_output) = prepared.map_err(|error| {
            worker_io_error(
                &format!("Could not prepare the isolated Studio worker. {action}."),
                error,
            )
        })?;
        #[cfg(test)]
        timing.mark("prelaunch-journal");
        process::run_with(
            &tool,
            &args,
            cancel,
            timeout,
            lines,
            Some(Isolation {
                sid: sid.0,
                scratch: &scratch,
                launched: &mut |pid| {
                    #[cfg(test)]
                    timing.mark("startup");
                    entry.phase = Phase::Running;
                    entry.pid = Some(pid);
                    self.journal(entry).map_err(|error| {
                        format!("Could not record the isolated worker PID. {error}")
                    })
                },
            }),
        )
        .map_err(|error| {
            if error == process::CANCELLED {
                super::CANCELLED.into()
            } else {
                error
            }
        })?;
        #[cfg(test)]
        timing.mark("media-and-exit");
        entry.phase = Phase::WorkerComplete;
        self.journal(entry).map_err(|error| error.to_string())?;
        if let Some(destination) = output {
            let result = (|| -> io::Result<()> {
                let _scratch = directory_lock(&scratch)?;
                let parent = destination
                    .parent()
                    .ok_or_else(|| io::Error::other("No host staging parent"))?;
                let _host = directory_lock(dunce::simplified(parent))?;
                let mut copy = tempfile::NamedTempFile::new_in(parent)?;
                let isolated_output = regular_file(&staged_output, true)?;
                let _voice_output = if voice.is_some() {
                    Some(directory_lock(staged_output.parent().unwrap())?)
                } else {
                    None
                };
                let bytes = isolated_output.metadata()?.len();
                if voice.is_some() && bytes > super::voice::MAX_WAV_BYTES {
                    return Err(io::Error::other("Voice output exceeded its byte limit"));
                }
                require_space(parent, bytes)?;
                copy_file(isolated_output, copy.as_file_mut(), cancel)?;
                copy.as_file().sync_all()?;
                copy.persist_noclobber(destination)
                    .map_err(|error| error.error)?;
                Ok(())
            })();
            result.map_err(|error| {
                worker_io_error("The host rejected isolated worker output.", error)
            })?;
            #[cfg(test)]
            timing.mark("transfer");
            entry.phase = Phase::Transferred;
            self.journal(entry).map_err(|error| error.to_string())?;
        }
        Ok(())
    }
}

#[cfg(test)]
fn checkpoint(name: &str, pid: u32) -> io::Result<()> {
    super::recovery_qa::checkpoint(name, pid).map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        process::{Command, Stdio},
        time::Instant,
    };

    fn tools(name: &str) -> PathBuf {
        dunce::canonicalize(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../tools")
                .join(name),
        )
        .unwrap()
    }

    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(dir.path()).unwrap();
        let input = root.join("Owned test clip.mkv");
        fs::copy(std::env::var_os("XEN_LIFECYCLE_FIXTURES").unwrap(), &input).unwrap();
        (dir, root, input)
    }

    fn render(input: &Path, output: &Path, realtime: bool) -> Vec<String> {
        let mut args = vec!["-nostdin", "-n", "-v", "error"];
        if realtime {
            args.push("-re");
        }
        args.extend(["-protocol_whitelist", "file", "-i"]);
        let mut args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        args.push(format!("file:{}", input.display()));
        args.extend(
            [
                "-t",
                "2",
                "-c:v",
                "libx264",
                "-c:a",
                "aac",
                "-threads",
                "2",
                "-progress",
                "pipe:1",
                "-f",
                "mp4",
            ]
            .into_iter()
            .map(str::to_owned),
        );
        args.push(format!("file:{}", output.display()));
        args
    }

    #[test]
    #[ignore = "requires synthetic local ARM64 input and tools"]
    fn worker_fixture() {
        let root = PathBuf::from(std::env::var_os("XEN_STUDIO_QA_DIRECTORY").unwrap());
        let broker = Broker::open(&root.join("broker")).unwrap();
        let input = root.join("Owned test clip.mkv");
        let output = root.join("Owned result.mp4");
        let tool = super::super::recovery_qa::tool_checkpoint("worker-started");
        let result = broker.execute(
            &tools("ffmpeg.exe"),
            &render(&input, &output, true),
            Some(&output),
            &AtomicBool::new(false),
            Some(Duration::from_secs(15)),
            |line| {
                if line.starts_with("frame=") {
                    let work = fs::read_dir(&broker.0)
                        .unwrap()
                        .flatten()
                        .map(|item| item.path())
                        .find(|path| path.extension().is_some_and(|ext| ext == "json"))
                        .unwrap();
                    let entry: Journal =
                        serde_json::from_reader(File::open(work).unwrap()).unwrap();
                    checkpoint("worker-active-rendering", entry.pid.unwrap()).unwrap();
                }
            },
        );
        drop(tool);
        result.unwrap();
    }

    #[test]
    #[ignore = "terminates only owned fixture processes at durable worker boundaries"]
    fn worker_interruption_reconciles() {
        for boundary in [
            "worker-intent",
            "worker-profile",
            "worker-staging",
            "worker-partial-grant",
            "worker-grants",
            "worker-launching",
            "worker-started",
            "worker-active-rendering",
            "worker-revoked",
            "worker-profile-deleted",
        ] {
            let (_dir, root, input) = fixture();
            let preserved = root.join("Unrelated sentinel.txt");
            fs::write(&preserved, b"preserve").unwrap();
            let before = fs::read(&input).unwrap();
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "studio::worker::tests::worker_fixture",
                    "--ignored",
                    "--nocapture",
                ])
                .env("XEN_STUDIO_QA_DIRECTORY", &root)
                .env("XEN_STUDIO_QA_BOUNDARY", boundary)
                .stdin(Stdio::null())
                .spawn()
                .unwrap();
            let pid = super::super::recovery_qa::until_boundary(&root, &mut child, boundary);
            super::super::recovery_qa::terminate(child, pid);
            let broker = Broker::open(&root.join("broker")).unwrap();
            let result = root.join("Owned result.mp4");
            let before_recovery = fs::read(&result).ok();
            let published_to_host_stage =
                matches!(boundary, "worker-revoked" | "worker-profile-deleted");
            assert_eq!(before_recovery.is_some(), published_to_host_stage);
            let start = Instant::now();
            broker.recover().unwrap();
            broker.recover().unwrap();
            assert_eq!(fs::read(&result).ok(), before_recovery);
            assert_eq!(fs::read(&input).unwrap(), before);
            assert_eq!(fs::read(&preserved).unwrap(), b"preserve");
            assert_eq!(fs::read_dir(&broker.0).unwrap().count(), 1);
            println!("{boundary}: worker_pid={pid}, two_recoveries_ms={}, host_stage={published_to_host_stage}", start.elapsed().as_millis());
        }
    }

    #[test]
    #[ignore = "holds a synthetic file open to force a recoverable cleanup error"]
    fn worker_cleanup_retries_after_sharing_violation() {
        let (_dir, root, input) = fixture();
        let broker = Broker::open(&root.join("broker")).unwrap();
        let id = Uuid::new_v4();
        let mut entry = Journal {
            schema: 2,
            id,
            tool: "ffmpeg.exe".into(),
            input_arguments: vec![2],
            has_output: false,
            phase: Phase::Grants,
            pid: None,
            staging_identity: None,
        };
        broker.journal(&entry).unwrap();
        let _sid = Sid::create(id).unwrap();
        let stage = broker.0.join(id.to_string());
        fs::create_dir(&stage).unwrap();
        entry.staging_identity = Some(stamp(&directory_lock(&stage).unwrap()).unwrap());
        broker.journal(&entry).unwrap();
        let snapshot = stage.join("snapshot");
        fs::copy(&input, &snapshot).unwrap();
        let held = regular_file(&snapshot, true).unwrap();
        let error = broker.recover().unwrap_err();
        let journal = broker.0.join(format!("{id}.json"));
        assert!(journal.is_file());
        assert!(snapshot.is_file());
        println!("cleanup retained a receipt: {error}");
        drop(held);
        broker.recover().unwrap();
        broker.recover().unwrap();
        assert!(!stage.exists() && !journal.exists());
        assert!(input.is_file());
    }

    #[test]
    #[ignore = "requires a synthetic video and native ARM64 tools"]
    fn worker_broker_media_and_refusals() {
        let (_dir, root, input) = fixture();
        let broker = Broker::open(&root.join("broker")).unwrap();
        let before = fs::read(&input).unwrap();
        let cancel = AtomicBool::new(false);
        let output = root.join("Owned result.mp4");
        let args = render(&input, &output, false);
        let start = Instant::now();
        broker
            .execute(
                &tools("ffmpeg.exe"),
                &args,
                Some(&output),
                &cancel,
                Some(Duration::from_secs(20)),
                |_| {},
            )
            .unwrap();
        println!(
            "isolated_render_and_transfer_ms={}",
            start.elapsed().as_millis()
        );
        let verified = fs::read(&output).unwrap();
        assert!(!verified.is_empty());
        let decode = [
            "-v",
            "error",
            "-xerror",
            "-nostdin",
            "-protocol_whitelist",
            "file",
            "-i",
            &format!("file:{}", output.display()),
            "-f",
            "null",
            "-",
        ]
        .map(str::to_owned);
        broker
            .execute(
                &tools("ffmpeg.exe"),
                &decode,
                None,
                &cancel,
                Some(Duration::from_secs(20)),
                |_| {},
            )
            .unwrap();
        assert!(broker
            .execute(
                &tools("ffmpeg.exe"),
                &args,
                Some(&output),
                &cancel,
                Some(Duration::from_secs(20)),
                |_| {}
            )
            .unwrap_err()
            .contains("host rejected"));
        let undeclared = broker
            .execute(
                &tools("ffmpeg.exe"),
                &args,
                None,
                &cancel,
                Some(Duration::from_secs(20)),
                |_| {},
            )
            .unwrap_err();
        assert!(undeclared.contains("Unregistered"));
        assert_eq!(fs::read(&output).unwrap(), verified);
        assert_eq!(fs::read(&input).unwrap(), before);
        let child = root.join("nested");
        fs::create_dir(&child).unwrap();
        let traversing = child.join("..").join(input.file_name().unwrap());
        let traversal = render(&traversing, &output, false);
        assert!(broker
            .execute(
                &tools("ffmpeg.exe"),
                &traversal,
                Some(&output),
                &cancel,
                Some(Duration::from_secs(20)),
                |_| {}
            )
            .unwrap_err()
            .contains("local drive"));

        let held = regular_file(&input, false).unwrap();
        let write_error = OpenOptions::new().write(true).open(&input).unwrap_err();
        assert_eq!(write_error.raw_os_error(), Some(32));
        drop(held);

        let symlink = root.join("Linked source.mkv");
        match std::os::windows::fs::symlink_file(&input, &symlink) {
            Ok(()) => assert!(regular_file(&symlink, false).is_err()),
            Err(error) if error.raw_os_error() == Some(1314) => {
                println!("reparse fixture skipped: Windows symlink privilege unavailable (1314)");
            }
            Err(error) => panic!("Could not create the synthetic reparse fixture: {error}"),
        }
        let another = root.join("Linked result.mp4");
        fs::hard_link(&output, &another).unwrap();
        assert!(regular_file(&output, true)
            .unwrap_err()
            .to_string()
            .contains("hard links"));
        assert_eq!(fs::read_dir(&broker.0).unwrap().count(), 1);

        let path = root.join("Cancelled result.mp4");
        let live = render(&input, &path, true);
        let prep_cancel = AtomicBool::new(true);
        let cancelled_before_launch = broker.execute(
            &tools("ffmpeg.exe"),
            &live,
            Some(&path),
            &prep_cancel,
            Some(Duration::from_secs(15)),
            |_| panic!("A worker produced output after preparation was cancelled"),
        );
        assert_eq!(
            cancelled_before_launch.unwrap_err(),
            super::super::CANCELLED
        );
        assert!(!path.exists());
        assert_eq!(fs::read_dir(&broker.0).unwrap().count(), 1);

        let cancelled = broker.execute(
            &tools("ffmpeg.exe"),
            &live,
            Some(&path),
            &cancel,
            Some(Duration::from_secs(15)),
            |line| {
                if line.starts_with("frame=") {
                    cancel.store(true, Ordering::Release);
                }
            },
        );
        assert_eq!(cancelled.unwrap_err(), super::super::CANCELLED);
        assert!(!path.exists());
        assert_eq!(fs::read_dir(&broker.0).unwrap().count(), 1);
    }

    #[test]
    #[ignore = "uses the native probe through the integrated broker"]
    fn worker_integrated_access_denied() {
        use super::super::isolation_qa::network_fixture;
        let (_dir, root, input) = fixture();
        for name in ["input", "staging", "private", "published"] {
            fs::create_dir(root.join(name)).unwrap();
        }
        for name in ["input/clip.mkv", "private/unapproved.mkv"] {
            fs::copy(&input, root.join(name)).unwrap();
        }
        for name in [
            "private/unrelated.txt",
            "private/settings.json",
            "published/Keep.mp4",
        ] {
            fs::write(root.join(name), b"protected fixture").unwrap();
        }
        // This fixture uses the production routing, journal, ACLs and spawn code.
        // Only the executable contents are substituted with the owned access probe.
        let owned_probe = root.join("ffmpeg.exe");
        fs::copy(std::env::var_os("XEN_QA_PROBE_EXE").unwrap(), &owned_probe).unwrap();
        let broker = Broker::open(&root.join("broker")).unwrap();
        let (network, loopback, local) = network_fixture();
        let addr =
            |a: Option<std::net::SocketAddr>| a.map_or("-".into(), |value| value.to_string());
        let args = vec![
            root.display().to_string(),
            loopback.local_addr().unwrap().to_string(),
            addr(network.local_interface),
            addr(network.public_https),
        ];
        let mut results = std::collections::BTreeMap::new();
        let mut capture = |line: &str| {
            if let Some((key, code)) = line
                .strip_prefix("XEN-QA ")
                .and_then(|line| line.split_once('='))
            {
                results.insert(key.to_owned(), code.parse::<u32>().unwrap());
            }
        };
        let cancel = AtomicBool::new(false);
        process::run(
            &owned_probe,
            &args,
            &cancel,
            Some(Duration::from_secs(20)),
            &mut capture,
        )
        .unwrap();
        drop(capture);
        let baseline = std::mem::take(&mut results);
        println!("integrated controls: {baseline:?}");
        let local = local.expect("current interface fixture");
        for listener in [&loopback, &local] {
            listener.set_nonblocking(true).unwrap();
            listener.accept().expect("control TCP listener accepted");
        }
        let mut routed = args;
        routed.extend(["-i".to_owned(), format!("file:{}", input.display())]);
        broker
            .execute(
                &owned_probe,
                &routed,
                None,
                &cancel,
                Some(Duration::from_secs(20)),
                |line| {
                    if let Some((key, code)) = line
                        .strip_prefix("XEN-QA ")
                        .and_then(|line| line.split_once('='))
                    {
                        results.insert(key.to_owned(), code.parse::<u32>().unwrap());
                    }
                },
            )
            .unwrap();
        println!("integrated AppContainer: {results:?}");
        for key in [
            "approved_read",
            "approved_write",
            "unrelated_read",
            "unrelated_write",
            "unapproved_media",
            "protected_state",
            "staging_sibling",
            "existing_output",
            "approved_source_write",
            "child_launch",
            "loopback",
            "local_tcp",
        ] {
            assert_eq!(baseline[key], 0, "{key}");
        }
        for key in [
            "unrelated_read",
            "unrelated_write",
            "unapproved_media",
            "protected_state",
            "staging_sibling",
            "existing_output",
            "approved_source_write",
        ] {
            assert_eq!(results[key], 5, "{key}");
        }
        for key in ["loopback", "local_tcp"] {
            assert!(matches!(results[key], 10013 | 10060), "{key}");
        }
        if network.public_https.is_some() {
            assert_eq!(baseline["external_https"], 0);
            assert_eq!(results["external_https"], 10013);
        } else {
            assert!(
                std::env::var_os("XEN_ISOLATION_PUBLIC_CONTROL").is_none(),
                "external control did not resolve"
            );
        }
        assert_eq!(results["child_launch"], 367);
        assert_eq!(results["appcontainer"], 1);
        assert_eq!(results["in_job"], 1);
        assert_eq!(results["approved_read"], 0);
        assert_eq!(results["approved_write"], 0);
        for listener in [&loopback, &local] {
            assert_eq!(
                listener.accept().unwrap_err().kind(),
                io::ErrorKind::WouldBlock
            );
            let _normal = std::net::TcpStream::connect_timeout(
                &listener.local_addr().unwrap(),
                Duration::from_secs(2),
            )
            .unwrap();
            listener.accept().unwrap();
        }
        assert_eq!(
            fs::read(root.join("published/Keep.mp4")).unwrap(),
            b"protected fixture"
        );
        assert_eq!(fs::read_dir(&broker.0).unwrap().count(), 1);
    }

    #[test]
    #[ignore = "creates owned NTFS fixtures and uses real capacity checks"]
    fn worker_filesystem_boundaries() {
        let (_dir, root, input) = fixture();
        let broker = Broker::open(&root.join("broker")).unwrap();
        let mut entry = Journal {
            schema: 2,
            id: Uuid::new_v4(),
            tool: "ffmpeg.exe".into(),
            input_arguments: vec![],
            has_output: false,
            phase: Phase::Grants,
            pid: None,
            staging_identity: None,
        };
        let stage = broker.0.join(entry.id.to_string());
        let moved = root.join("moved");
        let unrelated = root.join("unrelated");
        fs::create_dir(&stage).unwrap();
        entry.staging_identity = Some(stamp(&directory_lock(&stage).unwrap()).unwrap());
        broker.journal(&entry).unwrap();
        fs::rename(&stage, &moved).unwrap();
        fs::create_dir(&stage).unwrap();
        fs::write(stage.join("preserve"), b"other owner").unwrap();
        assert!(broker
            .recover()
            .unwrap_err()
            .to_string()
            .contains("identity changed"));
        fs::rename(&stage, &unrelated).unwrap();
        assert_eq!(
            fs::read(unrelated.join("preserve")).unwrap(),
            b"other owner"
        );
        fs::rename(&moved, &stage).unwrap();

        let junction = stage.join("junction");
        let shell = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let created = Command::new(shell)
            .args(["-NoProfile", "-NonInteractive", "-Command",
                "New-Item -ItemType Junction -Path $env:XEN_FIXTURE_LINK -Target $env:XEN_FIXTURE_TARGET -ErrorAction Stop | Out-Null"])
            .env("XEN_FIXTURE_LINK", &junction)
            .env("XEN_FIXTURE_TARGET", &unrelated)
            .output()
            .unwrap();
        assert!(
            created.status.success(),
            "owned junction fixture: {}",
            String::from_utf8_lossy(&created.stderr)
        );
        assert!(directory_lock(&junction).is_err());
        assert!(regular_file(&junction.join("preserve"), false).is_err());
        broker.recover().unwrap();
        assert!(!stage.exists());
        assert_eq!(
            fs::read(unrelated.join("preserve")).unwrap(),
            b"other owner"
        );

        let mut path = root.clone();
        while path.as_os_str().encode_wide().count() < 270 {
            path.push("資料-12345678901234567890");
        }
        fs::create_dir_all(&path).unwrap();
        let long = path.join("雨.mkv");
        fs::copy(&input, &long).unwrap();
        let canonical = dunce::canonicalize(&long).unwrap();
        assert!(regular_file(&canonical, false).is_ok(), "{canonical:?}");
        assert_eq!(
            require_space(&root, u64::MAX).unwrap_err().raw_os_error(),
            Some(112)
        );
        let cancel = AtomicBool::new(false);
        let mut readonly = File::open(&input).unwrap();
        assert_eq!(
            copy_file(io::Cursor::new(b"replacement"), &mut readonly, &cancel)
                .unwrap_err()
                .raw_os_error(),
            Some(5)
        );
        let empty_read_fault = std::io::repeat(0).take(0).chain(ReadFault);
        assert_eq!(
            copy_file(empty_read_fault, &mut io::sink(), &cancel)
                .unwrap_err()
                .raw_os_error(),
            Some(30)
        );
        println!(
            "junction/identity/Unicode/long-path passed, capacity 112, write 5, injected read 30"
        );
    }

    struct ReadFault;
    impl Read for ReadFault {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::from_raw_os_error(30))
        }
    }
}
