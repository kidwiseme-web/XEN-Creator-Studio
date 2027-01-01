use crate::guardian::{Outcome, WorkerObservation};
use std::{
    ffi::c_void,
    io::{BufRead, BufReader, Read},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::JobObjects::{
        CreateJobObjectW, JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    },
};

#[path = "process_windows.rs"]
mod windows;

pub(crate) const CANCELLED: &str = "Download cancelled.";
const MAX_LINE: usize = 16 * 1024 * 1024;
const POLL: Duration = Duration::from_millis(75);

struct Job(HANDLE);

impl Job {
    fn new() -> std::io::Result<Self> {
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if handle.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = Self(handle);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                std::mem::size_of_val(&limits) as u32,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }

    fn peak_commit_bytes(&self) -> Option<u64> {
        let mut information = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        let ok = unsafe {
            QueryInformationJobObject(
                self.0,
                JobObjectExtendedLimitInformation,
                (&mut information as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                std::mem::size_of_val(&information) as u32,
                std::ptr::null_mut(),
            )
        };
        (ok != 0).then_some(information.PeakJobMemoryUsed as u64)
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

pub(crate) fn run(
    exe: &Path,
    args: &[String],
    cancelled: &AtomicBool,
    timeout: Option<Duration>,
    line_handler: impl FnMut(&str),
) -> Result<(), String> {
    run_with(exe, args, cancelled, timeout, line_handler, None)
}

#[cfg(feature = "studio-appcontainer")]
pub(crate) struct Isolation<'a> {
    pub sid: windows_sys::Win32::Security::PSID,
    pub scratch: &'a Path,
    pub launched: &'a mut dyn FnMut(u32) -> Result<(), String>,
}

pub(crate) fn run_with(
    exe: &Path,
    args: &[String],
    cancelled: &AtomicBool,
    timeout: Option<Duration>,
    mut line_handler: impl FnMut(&str),
    #[cfg(feature = "studio-appcontainer")] mut isolation: Option<Isolation<'_>>,
    #[cfg(not(feature = "studio-appcontainer"))] _isolation: Option<()>,
) -> Result<(), String> {
    let mut observation = WorkerObservation::start(exe);
    if cancelled.load(Ordering::Acquire) {
        observation.outcome = Outcome::Cancelled;
        return Err(CANCELLED.into());
    }
    #[cfg(test)]
    let route = crate::studio::isolation_qa::route(exe);
    #[cfg(test)]
    let exe = route.as_ref().map_or(exe, |route| route.exe.as_path());
    let label = exe.file_stem().unwrap_or_default().to_string_lossy();
    let job = Job::new().map_err(|e| format!("Could not create the Windows process job. {e}"))?;
    let mut temporary = tempfile::Builder::new();
    temporary.prefix("xen-tool-");
    let scratch_root: Option<&Path> = None;
    #[cfg(test)]
    let scratch_root = route
        .as_ref()
        .map(|route| route.scratch.as_path())
        .or(scratch_root);
    #[cfg(feature = "studio-appcontainer")]
    let scratch_root = isolation.as_ref().map(|plan| plan.scratch).or(scratch_root);
    let scratch = match scratch_root {
        Some(root) => temporary.tempdir_in(root),
        None => temporary.tempdir(),
    };
    let scratch = scratch.map_err(|e| format!("Could not create temporary tool storage. {e}"))?;
    let cwd = scratch
        .path()
        .canonicalize()
        .map_err(|e| format!("Could not open temporary tool storage. {e}"))?;
    let sid: Option<windows_sys::Win32::Security::PSID> = None;
    #[cfg(test)]
    let sid = crate::studio::isolation_qa::sid().or(sid);
    #[cfg(feature = "studio-appcontainer")]
    let sid = isolation.as_ref().map(|plan| plan.sid).or(sid);
    let (child, stdout, stderr) = windows::spawn(exe, args, &cwd, job.0, sid)
        .map_err(|e| format!("Could not start {label} inside the Windows process job. {e}"))?;
    #[cfg(feature = "studio-appcontainer")]
    if let Some(plan) = isolation.as_mut() {
        if let Err(error) = (plan.launched)(child.id()) {
            drop(job);
            child.wait();
            return Err(error);
        }
    }
    #[cfg(test)]
    {
        crate::queue_store::tests::observe_tool(child.id());
        crate::studio::recovery_qa::after_tool_spawn(child.id())?;
        crate::studio::isolation_qa::record_pid(child.id());
    }
    observation.outcome = Outcome::Interrupted;
    let (sender, receiver) = mpsc::sync_channel::<String>(16);
    let output = thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let mut bytes = Vec::new();
            let count = reader
                .by_ref()
                .take(MAX_LINE as u64 + 1)
                .read_until(b'\n', &mut bytes)?;
            if count == 0 {
                return Ok::<(), std::io::Error>(());
            }
            if count > MAX_LINE {
                return Err(std::io::Error::other(
                    "Tool output exceeded the supported size.",
                ));
            }
            if sender
                .send(String::from_utf8_lossy(&bytes).trim_end().to_owned())
                .is_err()
            {
                return Ok(());
            }
        }
    });
    let errors = thread::spawn(move || {
        let mut last = Vec::new();
        let mut line = Vec::new();
        let mut found_error = false;
        let mut memory_failed = false;
        for byte in BufReader::new(stderr).bytes().map_while(Result::ok) {
            if byte == b'\n' {
                memory_failed |= media_memory_error(&line);
                if line.starts_with(b"ERROR:") || (!found_error && !line.is_empty()) {
                    found_error |= line.starts_with(b"ERROR:");
                    std::mem::swap(&mut last, &mut line);
                }
                line.clear();
            } else if line.len() < 4096 {
                line.push(byte);
            }
        }
        memory_failed |= media_memory_error(&line);
        let detail = if line.starts_with(b"ERROR:") || (!found_error && !line.is_empty()) {
            line
        } else {
            last
        };
        (detail, memory_failed)
    });
    let start = Instant::now();
    let result = loop {
        if cancelled.load(Ordering::Acquire) {
            observation.outcome = Outcome::Cancelled;
            break Err(CANCELLED.to_string());
        }
        if timeout.is_some_and(|limit| start.elapsed() >= limit) {
            observation.outcome = Outcome::TimedOut;
            break Err(format!(
                "{label} timed out. Check your connection and retry."
            ));
        }
        if let Ok(line) = receiver.recv_timeout(POLL) {
            line_handler(&line);
        }
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => {
                if output.is_finished() {
                    thread::sleep(POLL);
                }
            }
            Err(error) => {
                observation.outcome = Outcome::StatusUnavailable;
                break Err(format!("Could not check {label} status. {error}"));
            }
        }
    };
    observation.peak_job_commit_bytes = job.peak_commit_bytes();
    drop(job);
    child.wait();
    if result.is_ok() {
        for line in &receiver {
            line_handler(&line);
        }
    }
    drop(receiver);
    if result.is_ok() {
        observation.outcome = Outcome::OutputFailed;
    }
    let output = output.join().map_err(|_| "Could not read tool output.")?;
    let (errors, memory_failed) = errors
        .join()
        .map_err(|_| "Could not read tool diagnostics.")?;
    let status = result?;
    output.map_err(|e| format!("Could not read {label} output. {e}"))?;
    if status.success() && (label != "ffprobe" || errors.is_empty()) {
        observation.outcome = Outcome::Completed;
        return Ok(());
    }
    if label == "ffmpeg" && memory_failed {
        observation.outcome = Outcome::ResourceLimit;
        return Err("Media processing reached a memory limit. Close other heavy tasks or reduce the export resolution, then retry.".into());
    }
    observation.outcome = Outcome::ExitFailed;
    let detail = String::from_utf8_lossy(&errors);
    Err(super::engine::tool_error(&label, detail.trim(), status))
}

fn media_memory_error(line: &[u8]) -> bool {
    let message = String::from_utf8_lossy(line);
    message.contains("Exhausted frame queue capacity") || message.contains("Cannot allocate memory")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::Write,
        net::{TcpListener, TcpStream},
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        path::PathBuf,
        process::{Command, Stdio},
    };
    use windows_sys::Win32::{
        Foundation::WAIT_OBJECT_0,
        Storage::FileSystem::SYNCHRONIZE,
        System::Threading::{OpenProcess, WaitForSingleObject},
    };

    fn fixture(name: &str) -> Vec<String> {
        vec![
            "--ignored".into(),
            "--exact".into(),
            format!("process::tests::{name}"),
            "--nocapture".into(),
        ]
    }

    #[test]
    #[ignore = "subprocess fixture"]
    fn nested_parent() {
        let scratch = std::env::current_dir().unwrap();
        assert_eq!(
            std::env::temp_dir().canonicalize().unwrap(),
            scratch.canonicalize().unwrap()
        );
        assert!(std::env::var_os("HTTP_PROXY").is_none());
        assert!(std::env::var_os("PYTHONPATH").is_none());
        assert!(std::env::var_os("APPDATA").is_none());
        fs::write("fixture.txt", b"ordinary temporary file").unwrap();
        println!("SCRATCH={}", scratch.display());
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(fixture("nested_child"))
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let _ = child.wait();
    }

    #[test]
    #[ignore = "subprocess fixture"]
    fn nested_child() {
        println!("CHILD={}", std::process::id());
        thread::sleep(Duration::from_secs(30));
    }

    #[test]
    fn guardian_observes_the_existing_deadline_without_reporting_contents() {
        let deadline = Duration::from_millis(350);
        let before = crate::guardian::guardian_worker_snapshot()
            .unwrap()
            .latest_id();
        let mut scratch = None;
        let result = run(
            &std::env::current_exe().unwrap(),
            &fixture("nested_parent"),
            &AtomicBool::new(false),
            Some(deadline),
            |line| {
                if let Some(path) = line.strip_prefix("SCRATCH=") {
                    scratch = Some(PathBuf::from(path));
                }
            },
        );
        assert!(result.unwrap_err().contains("timed out"));
        if let Some(path) = scratch {
            assert!(!path.exists());
        }
        let snapshot = crate::guardian::guardian_worker_snapshot().unwrap();
        assert!(snapshot.contains_outcome_after(before, Outcome::TimedOut));
    }

    #[test]
    fn cancels_nested_process_and_cleans_scratch() {
        let cancelled = AtomicBool::new(false);
        let mut scratch = None;
        let mut descendant = None;
        let result = run(
            &std::env::current_exe().unwrap(),
            &fixture("nested_parent"),
            &cancelled,
            Some(Duration::from_secs(10)),
            |line| {
                if let Some(path) = line.strip_prefix("SCRATCH=") {
                    scratch = Some(PathBuf::from(path));
                }
                if let Some(pid) = line.strip_prefix("CHILD=") {
                    let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid.parse().unwrap()) };
                    assert!(!handle.is_null());
                    descendant = Some(unsafe { OwnedHandle::from_raw_handle(handle.cast()) });
                    cancelled.store(true, Ordering::Release);
                }
            },
        );
        assert_eq!(result.unwrap_err(), CANCELLED);
        let descendant = descendant.unwrap();
        assert_eq!(
            unsafe { WaitForSingleObject(descendant.as_raw_handle().cast(), 5000) },
            WAIT_OBJECT_0,
            "descendant is still running"
        );
        assert!(!scratch.unwrap().exists());
    }

    #[test]
    #[ignore = "subprocess fixture"]
    fn ordinary_job_access() {
        let config = std::env::current_dir().unwrap().join("fixture.txt");
        let (port, read_path) = fs::read_to_string(config)
            .unwrap()
            .split_once('\n')
            .map(|(port, path)| (port.parse::<u16>().unwrap(), PathBuf::from(path)))
            .unwrap();
        let data = fs::read(read_path).unwrap();
        TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
            Duration::from_secs(2),
        )
        .unwrap()
        .write_all(&data)
        .unwrap();
    }

    #[test]
    fn job_preserves_ordinary_same_user_file_and_loopback_access() {
        let root = tempfile::tempdir().unwrap();
        let work = root.path().join("scratch with space");
        fs::create_dir(&work).unwrap();
        let fixture_file = root.path().join("neighbor.txt");
        fs::write(&fixture_file, "ordinary local fixture").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        fs::write(
            work.join("fixture.txt"),
            format!(
                "{}\n{}",
                listener.local_addr().unwrap().port(),
                fixture_file.display()
            ),
        )
        .unwrap();
        let job = Job::new().unwrap();
        let (child, _stdout, _stderr) = windows::spawn(
            &std::env::current_exe().unwrap(),
            &fixture("ordinary_job_access"),
            &work,
            job.0,
            None,
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(6);
        let (mut connection, _) = loop {
            match listener.accept() {
                Ok(pair) => break pair,
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(25));
                }
                Err(error) => panic!("local fixture failed: {error}"),
            }
        };
        connection
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let mut text = String::new();
        connection.read_to_string(&mut text).unwrap();
        assert_eq!(text, "ordinary local fixture");
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            assert!(Instant::now() < deadline, "local fixture did not exit");
            thread::sleep(Duration::from_millis(25));
        };
        assert!(status.success());
    }
}
