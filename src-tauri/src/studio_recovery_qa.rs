use super::*;
use std::{
    cell::Cell,
    os::windows::fs::OpenOptionsExt,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::Threading::{OpenProcess, WaitForSingleObject},
};

thread_local! { static TOOL: Cell<Option<&'static str>> = const { Cell::new(None) }; }

pub(super) struct ToolCheckpoint;

impl Drop for ToolCheckpoint {
    fn drop(&mut self) {
        TOOL.set(None);
    }
}

pub(super) fn tool_checkpoint(name: &'static str) -> ToolCheckpoint {
    TOOL.set(Some(name));
    ToolCheckpoint
}

pub(super) fn armed_tool() -> bool {
    TOOL.get().is_some_and(is_checkpoint)
}

pub(crate) fn after_tool_spawn(pid: u32) -> Result<(), String> {
    if let Some(name) = TOOL.get() {
        checkpoint(name, pid)?;
    }
    Ok(())
}

fn is_checkpoint(name: &str) -> bool {
    std::env::var("XEN_STUDIO_QA_BOUNDARY").as_deref() == Ok(name)
}

pub(super) fn checkpoint(name: &str, pid: u32) -> Result<(), String> {
    if !is_checkpoint(name) {
        return Ok(());
    }
    let root = PathBuf::from(std::env::var_os("XEN_STUDIO_QA_DIRECTORY").unwrap());
    let marker = root.join("boundary.txt");
    fs::write(root.join("boundary.pending"), format!("{name} {pid}")).unwrap();
    fs::rename(root.join("boundary.pending"), marker).unwrap();
    if std::env::var("XEN_STUDIO_QA_MODE").as_deref() == Ok("error") {
        return Err(format!("Controlled failure at {name}."));
    }
    // The controller terminates this exact child at the recorded boundary.
    thread::sleep(Duration::from_secs(45));
    Err(format!(
        "Controller did not terminate the fixture at {name}."
    ))
}

fn project(asset: &Asset, end_us: i64) -> Project {
    let mut clip = Clip::from_asset(asset);
    clip.trim = Trim {
        start_us: 0,
        end_us,
    };
    let mut second = clip.clone();
    second.id = Uuid::new_v4();
    let mut project = Project::single(clip);
    project.clips.push(second);
    project
}

#[test]
#[ignore = "subprocess for the deterministic Studio test controller"]
fn fixture_process() {
    let root = PathBuf::from(std::env::var_os("XEN_STUDIO_QA_DIRECTORY").unwrap());
    #[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
    let _broker = super::worker::enable_in_fixture(&root);
    let boundary = std::env::var("XEN_STUDIO_QA_BOUNDARY").unwrap();
    let cancel = AtomicBool::new(false);
    let input = root.join("Original clip.mkv");
    let asset = media::inspect(&input, None, &root, &cancel).unwrap();
    let cancel_in_verification = boundary == "cancel-in-verification";
    let result = if boundary.starts_with("project-") {
        commit_project(
            &root.join("Projet 雨.xenproj"),
            &project(&asset, 1_700_000),
            FileIdentity::read(&root.join("Projet 雨.xenproj"))
                .ok()
                .as_ref(),
        )
        .map(|_| ())
    } else if std::env::var_os("XEN_STUDIO_QA_SEQUENCE").is_some() {
        let trim = asset.full();
        let asset = Arc::new(asset);
        let sequence = media::sequence_export::Sequence {
            captions: None,
            preset: Default::default(),
            fades: Vec::new(),
            logo: None,
            redactions: Vec::new(),
            crop: None,
            reframe: None,
            clips: vec![(asset.clone(), trim), (asset, trim)],
            cards: Composition::default(),
            mix: None,
            overlays: Vec::new(),
        };
        let destination = root.join("Result.mp4");
        export_staged(
            &destination,
            &root.join("studio-export-recovery.json"),
            &cancel,
            |stage, receipt| sequence.export(&destination, stage, &cancel, receipt, |_, _| {}),
        )
        .map(|_| ())
    } else {
        export_to(
            &asset,
            asset.full(),
            &Composition::default(),
            &root.join("Result.mp4"),
            &root.join("studio-export-recovery.json"),
            &cancel,
            |phase, _| {
                if cancel_in_verification && phase == "Verifying" {
                    cancel.store(true, Ordering::Release);
                }
            },
        )
        .map(|_| ())
    };
    if cancel_in_verification {
        assert_eq!(result.unwrap_err(), CANCELLED);
        assert!(!root.join("Result.mp4").exists());
        assert!(!root.join("studio-export-recovery.json").exists());
        assert!(!fs::read_dir(&root)
            .unwrap()
            .flatten()
            .any(|entry| { entry.file_name().to_string_lossy().starts_with(STAGE) }));
    } else {
        assert!(result.unwrap_err().contains("Controlled failure"));
    }
}

fn controller(root: &Path, boundary: &str, expect_error: bool) -> Child {
    controller_for(root, boundary, expect_error, false)
}

fn controller_for(root: &Path, boundary: &str, expect_error: bool, sequence: bool) -> Child {
    let mut command = Command::new(std::env::current_exe().unwrap());
    if sequence {
        command.env("XEN_STUDIO_QA_SEQUENCE", "1");
    }
    command
        .args([
            "--exact",
            "studio::recovery_qa::fixture_process",
            "--ignored",
        ])
        .env("XEN_STUDIO_QA_DIRECTORY", root)
        .env("XEN_STUDIO_QA_BOUNDARY", boundary)
        .env(
            "XEN_STUDIO_QA_MODE",
            if expect_error { "error" } else { "terminate" },
        )
        .stdin(Stdio::null())
        .spawn()
        .unwrap()
}

pub(super) fn until_boundary(root: &Path, child: &mut Child, boundary: &str) -> u32 {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Ok(marker) = fs::read_to_string(root.join("boundary.txt")) {
            let (stage, pid) = marker.split_once(' ').unwrap();
            assert_eq!(stage, boundary);
            return pid.parse().unwrap();
        }
        if child.try_wait().unwrap().is_some() {
            panic!("Fixture exited before {boundary}");
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("Fixture did not reach {boundary}");
        }
        thread::sleep(Duration::from_millis(15));
    }
}

pub(super) fn terminate(mut child: Child, tool_pid: u32) {
    // SYNCHRONIZE is sufficient. No tool is terminated directly by this controller.
    let tool = (tool_pid != 0).then(|| unsafe { OpenProcess(0x0010_0000, 0, tool_pid) });
    if let Some(tool) = tool {
        assert!(
            !tool.is_null(),
            "The fixture's media tool PID was unavailable."
        );
        assert_eq!(
            unsafe { WaitForSingleObject(tool, 0) },
            WAIT_TIMEOUT,
            "The fixture's media tool must still be active at interruption."
        );
    }
    child.kill().unwrap();
    assert!(!child.wait().unwrap().success());
    if let Some(tool) = tool {
        let status = unsafe { WaitForSingleObject(tool, 5000) };
        unsafe { CloseHandle(tool) };
        assert_eq!(
            status, WAIT_OBJECT_0,
            "The fixture's media tool remained running."
        );
    }
}

fn fixture() -> (tempfile::TempDir, PathBuf, Vec<u8>) {
    let input = PathBuf::from(std::env::var_os("XEN_STUDIO_TEST_INPUT").unwrap());
    let original = fs::read(input).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(dir.path()).unwrap();
    fs::write(root.join("Original clip.mkv"), &original).unwrap();
    (dir, root, original)
}

#[test]
#[ignore = "requires generated local media and installed ARM64 tools"]
fn process_termination_recovers_at_export_boundaries() {
    for boundary in [
        "export-before-stage",
        "export-intent",
        "export-staged",
        "export-rendering",
        "export-rendered",
        "export-verifying",
        "export-verified",
        "export-publishing",
        "export-published",
    ] {
        let (_dir, root, original) = fixture();
        fs::write(
            root.join("Existing valid.mp4"),
            b"unrelated completed output",
        )
        .unwrap();
        let mut child = controller(&root, boundary, false);
        let tool_pid = until_boundary(&root, &mut child, boundary);
        terminate(child, tool_pid);
        #[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
        super::worker::recover_fixture(&root);
        let output = root.join("Result.mp4");
        let published = boundary == "export-published";
        let journal = root.join("studio-export-recovery.json");
        let before_recovery = output.exists().then(|| fs::read(&output).unwrap());
        assert_eq!(before_recovery.is_some(), published);
        let started = Instant::now();
        let notice = Studio::new(&root)
            .session()
            .unwrap()
            .recovery_notice
            .clone();
        assert_eq!(notice.is_none(), boundary == "export-before-stage");
        if let Some(notice) = notice {
            assert_eq!(notice.contains("already published"), published);
            assert!(root.join("studio-export-recovery-last.json").is_file());
        }
        assert!(Studio::new(&root)
            .session()
            .unwrap()
            .recovery_notice
            .is_none());
        assert!(!journal.exists());
        let files = fs::read_dir(&root).unwrap().flatten().collect::<Vec<_>>();
        assert!(!files
            .iter()
            .any(|entry| entry.file_name().to_string_lossy().starts_with(STAGE)));
        assert!(
            files
                .iter()
                .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "mp4"))
                .count()
                == if published { 2 } else { 1 }
        );
        assert_eq!(
            fs::read(root.join("Existing valid.mp4")).unwrap(),
            b"unrelated completed output"
        );
        assert_eq!(fs::read(root.join("Original clip.mkv")).unwrap(), original);
        assert_eq!(
            output.exists().then(|| fs::read(output).unwrap()),
            before_recovery
        );
        println!(
            "{boundary}: published={published}, tool_pid={tool_pid}, two recoveries={}ms",
            started.elapsed().as_millis()
        );
    }
}

#[test]
#[ignore = "requires generated local media and installed ARM64 tools"]
fn cancellation_during_verification_cleans_unpublished_output() {
    let (_dir, root, original) = fixture();
    assert!(controller(&root, "cancel-in-verification", false)
        .wait()
        .unwrap()
        .success());
    assert_eq!(fs::read(root.join("Original clip.mkv")).unwrap(), original);
    assert!(Studio::new(&root)
        .session()
        .unwrap()
        .recovery_notice
        .is_none());
}

#[test]
#[ignore = "requires generated local media and installed ARM64 tools"]
fn project_commit_preserves_old_or_new_valid_data() {
    for (boundary, controlled, expected) in [
        ("project-writing", true, 1_500_000),
        ("project-writing", false, 1_500_000),
        ("project-committed", false, 1_700_000),
    ] {
        let (_dir, root, original) = fixture();
        let file = root.join("Projet 雨.xenproj");
        let cancel = AtomicBool::new(false);
        let asset = media::inspect(&root.join("Original clip.mkv"), None, &root, &cancel).unwrap();
        let old = project(&asset, 1_500_000);
        commit_project(&file, &old, None).unwrap();

        let mut child = controller(&root, boundary, controlled);
        let pid = until_boundary(&root, &mut child, boundary);
        if controlled {
            assert!(child.wait().unwrap().success());
            let scratch = fs::read_dir(&root)
                .unwrap()
                .flatten()
                .filter(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".xen-save-")
                })
                .count();
            assert_eq!(scratch, 0);
        } else {
            terminate(child, pid);
        }
        for _ in 0..2 {
            let _restart = Studio::new(&root);
            let read = read_project(&file).unwrap();
            validate_project(&read).unwrap();
            assert_eq!(read.clips.len(), 2);
            assert!(read.clips.iter().all(|clip| clip.trim.end_us == expected));
        }

        let original_project = fs::read(&file).unwrap();
        let identity = FileIdentity::read(&file).unwrap();
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&file)
            .unwrap();
        assert!(commit_project(&file, &project(&asset, 1_900_000), Some(&identity)).is_err());
        drop(locked);
        assert_eq!(fs::read(&file).unwrap(), original_project);
        let mut read_only = fs::metadata(&file).unwrap().permissions();
        read_only.set_readonly(true);
        fs::set_permissions(&file, read_only.clone()).unwrap();
        let refused = commit_project(&file, &project(&asset, 1_900_000), Some(&identity));
        read_only.set_readonly(false);
        fs::set_permissions(&file, read_only).unwrap();
        assert!(refused.is_err());
        assert_eq!(fs::read(&file).unwrap(), original_project);
        assert!(media::free_space(&root, u64::MAX).is_err());
        drop(asset);
        assert_eq!(fs::read(root.join("Original clip.mkv")).unwrap(), original);
        fs::remove_file(root.join("Original clip.mkv")).unwrap();
        assert!(validate_project(&read_json(&file).unwrap()).is_ok());
        println!("{boundary}: controlled={controlled}, retained trim end {expected}");
    }
}

#[cfg(all(debug_assertions, feature = "studio-appcontainer"))]
#[test]
#[ignore = "requires isolated Windows ARM64 tools"]
fn sequence_interruption_recovers_before_and_after_publication() {
    for (boundary, published) in [("export-rendering", false), ("export-published", true)] {
        let (_dir, root, original) = fixture();
        let mut child = controller_for(&root, boundary, false, true);
        let pid = until_boundary(&root, &mut child, boundary);
        terminate(child, pid);
        super::worker::recover_fixture(&root);
        let output = root.join("Result.mp4");
        let bytes = fs::read(&output).ok();
        assert_eq!(bytes.is_some(), published);
        let session = Studio::new(&root);
        assert!(session.session().unwrap().recovery_notice.is_some());
        assert!(Studio::new(&root)
            .session()
            .unwrap()
            .recovery_notice
            .is_none());
        assert!(!root.join("studio-export-recovery.json").exists());
        assert_eq!(fs::read(&output).ok(), bytes);
        assert_eq!(fs::read(root.join("Original clip.mkv")).unwrap(), original);
        println!("sequence {boundary}: published={published}, worker={pid}, two restarts passed");
    }
}
