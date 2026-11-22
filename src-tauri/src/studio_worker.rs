use crate::process::{self, Isolation};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::{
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
    Foundation::LocalFree,
    Security::{
        Authorization::ConvertSidToStringSidW,
        FreeSid,
        Isolation::{CreateAppContainerProfile, DeleteAppContainerProfile},
        PSID,
    },
    Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
        FILE_SHARE_WRITE,
    },
};

static MODE: OnceLock<(bool, Result<Broker, String>)> = OnceLock::new();

pub(super) fn configure(app_data: &Path) -> Option<String> {
    let requested = std::env::var_os("XEN_STUDIO_APPCONTAINER").as_deref() == Some("1".as_ref());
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
        Some((true, Ok(_))) => Some("Development AppContainer enabled"),
        Some((true, Err(_))) => Some("Development AppContainer blocked by recovery"),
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
        None if std::env::var_os("XEN_STUDIO_APPCONTAINER").as_deref() == Some("1".as_ref()) => {
            Err(
                "The isolated Studio worker was requested, but its recovery state is unavailable."
                    .into(),
            )
        }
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

fn directory_lock(path: &Path) -> io::Result<File> {
    let directory = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    let meta = directory.metadata()?;
    if !meta.is_dir()
        || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || dunce::canonicalize(path)? != dunce::simplified(path)
    {
        return Err(io::Error::other("Expected a resolved, ordinary directory"));
    }
    Ok(directory)
}

fn regular_file(path: &Path, single_link: bool) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other("Expected an ordinary file"));
    }
    if single_link {
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        if unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut info) } == 0 {
            return Err(io::Error::last_os_error());
        }
        if info.nNumberOfLinks != 1 {
            return Err(io::Error::other("Worker output has unexpected hard links"));
        }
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

    fn grant(&self, path: &Path, rights: &str) -> io::Result<()> {
        let mut output = null_mut();
        if unsafe { ConvertSidToStringSidW(self.0, &mut output) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let length = (0..)
            .find(|index| unsafe { *output.add(*index) == 0 })
            .unwrap();
        let sid = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(output, length) });
        unsafe { LocalFree(output.cast()) };
        acl(path, &["/grant", &format!("*{sid}:{rights}")])
    }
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

fn copy_file(mut source: File, target: &mut File, cancel: &AtomicBool) -> io::Result<()> {
    let mut buffer = vec![0; 1024 * 1024];
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                process::CANCELLED,
            ));
        }
        let read = source.read(&mut buffer)?;
        if read == 0 {
            return target.sync_all();
        }
        target.write_all(&buffer[..read])?;
    }
}

impl Broker {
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
        next.persist(self.0.join(format!("{}.json", entry.id)))
            .map_err(|e| e.error)?;
        Ok(())
    }

    fn cleanup(&self, entry: &mut Journal) -> io::Result<()> {
        entry.phase = Phase::Cleanup;
        self.journal(entry)?;
        let work = self.0.join(entry.id.to_string());
        match fs::symlink_metadata(&work) {
            Ok(meta)
                if meta.is_dir() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 =>
            {
                fs::remove_dir_all(work)?;
            }
            Ok(_) => return Err(io::Error::other("Unexpected worker staging entry")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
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
                if entry.schema != 1
                    || entry.id != id
                    || id.get_version_num() != 4
                    || !matches!(entry.tool.as_str(), "ffmpeg.exe" | "ffprobe.exe")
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
        let _lock = self
            .lock()
            .map_err(|error| format!("Could not lock Studio worker recovery. {error}"))?;
        let tool = exe
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| matches!(*name, "ffmpeg.exe" | "ffprobe.exe"))
            .ok_or("Unsupported isolated Studio tool.")?;
        let mut entry = Journal {
            schema: 1,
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
        };
        self.journal(&entry)
            .map_err(|error| format!("Could not record Studio worker ownership. {error}"))?;
        #[cfg(test)]
        checkpoint("worker-intent", 0).map_err(|error| error.to_string())?;
        let result = self.execute_owned(&mut entry, exe, args, output, cancel, timeout, lines);
        match self.cleanup(&mut entry) {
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
        cancel: &AtomicBool,
        timeout: Option<Duration>,
        lines: impl FnMut(&str),
    ) -> Result<(), String> {
        let mut prepare = || -> io::Result<_> {
            let sid = Sid::create(entry.id)?;
            entry.phase = Phase::Profile;
            self.journal(entry)?;
            #[cfg(test)]
            checkpoint("worker-profile", 0)?;
            let work = self.0.join(entry.id.to_string());
            fs::create_dir(&work)?;
            let inputs = work.join("inputs");
            let scratch = work.join("scratch");
            fs::create_dir(&inputs)?;
            fs::create_dir(&scratch)?;
            entry.phase = Phase::Staging;
            self.journal(entry)?;
            #[cfg(test)]
            checkpoint("worker-staging", 0)?;
            let tool = work.join(&entry.tool);
            copy_file(
                regular_file(exe, false)?,
                &mut OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(&tool)?,
                cancel,
            )?;
            let mut rewritten = args.to_vec();
            let expected_output = output.map(|path| format!("file:{}", path.to_string_lossy()));
            let staged_output = scratch.join("result");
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
                    let path = inputs.join(format!("{i}.media"));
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
                    let _source_parent = directory_lock(&parent)?;
                    copy_file(
                        regular_file(source, false)?,
                        &mut OpenOptions::new()
                            .create_new(true)
                            .write(true)
                            .open(&path)?,
                        cancel,
                    )?;
                    rewritten[i] = format!("file:{}", path.display());
                } else if arg.starts_with("file:") {
                    if i + 1 != args.len() || Some(arg) != expected_output.as_ref() {
                        return Err(io::Error::other("Unregistered Studio worker file argument"));
                    }
                    rewritten[i] = format!("file:{}", staged_output.display());
                }
            }
            if output.is_some() && args.last() != expected_output.as_ref() {
                return Err(io::Error::other("Unregistered Studio worker output"));
            }
            sid.grant(&work, "(RX)")?;
            sid.grant(&tool, "(RX)")?;
            sid.grant(&inputs, "(OI)(CI)(RX)")?;
            sid.grant(&scratch, "(OI)(CI)(M)")?;
            acl(&scratch, &["/setintegritylevel", "(OI)(CI)L"])?;
            entry.phase = Phase::Grants;
            self.journal(entry)?;
            #[cfg(test)]
            checkpoint("worker-grants", 0)?;
            entry.phase = Phase::Launching;
            self.journal(entry)?;
            #[cfg(test)]
            checkpoint("worker-launching", 0)?;
            Ok((sid, scratch, tool, rewritten, staged_output))
        };
        let (sid, scratch, tool, args, staged_output) = prepare()
            .map_err(|error| format!("Could not prepare the isolated Studio worker. {error}"))?;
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
                    entry.phase = Phase::Running;
                    entry.pid = Some(pid);
                    self.journal(entry).map_err(|error| {
                        format!("Could not record the isolated worker PID. {error}")
                    })
                },
            }),
        )?;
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
                copy_file(
                    regular_file(&staged_output, true)?,
                    copy.as_file_mut(),
                    cancel,
                )?;
                copy.persist_noclobber(destination)
                    .map_err(|error| error.error)?;
                Ok(())
            })();
            result.map_err(|error| format!("The host rejected isolated worker output. {error}"))?;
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
        let entry = Journal {
            schema: 1,
            id,
            tool: "ffmpeg.exe".into(),
            input_arguments: vec![2],
            has_output: false,
            phase: Phase::Grants,
            pid: None,
        };
        broker.journal(&entry).unwrap();
        let _sid = Sid::create(id).unwrap();
        let stage = broker.0.join(id.to_string());
        fs::create_dir(&stage).unwrap();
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
        assert!(cancelled.unwrap_err().contains("cancelled"));
        assert!(!path.exists());
        assert_eq!(fs::read_dir(&broker.0).unwrap().count(), 1);
    }
}
