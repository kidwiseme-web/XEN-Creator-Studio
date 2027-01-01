use super::*;
use std::{
    cell::{Cell, RefCell},
    io,
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    process::Command,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, LocalFree, WAIT_OBJECT_0},
    Security::{
        Authorization::ConvertSidToStringSidW,
        FreeSid,
        Isolation::{CreateAppContainerProfile, DeleteAppContainerProfile},
        PSID,
    },
    System::Threading::{OpenProcess, WaitForSingleObject},
};

struct Profile {
    name: Vec<u16>,
    sid: PSID,
}

impl Profile {
    fn create() -> io::Result<Self> {
        let name: Vec<_> = format!("XenStudioQa.{}", Uuid::new_v4().simple())
            .encode_utf16()
            .chain([0])
            .collect();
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
        println!("profile_create_hresult={result:#010x}");
        if result < 0 || sid.is_null() {
            return Err(io::Error::other(format!(
                "CreateAppContainerProfile HRESULT {result:#010x}"
            )));
        }
        Ok(Self { name, sid })
    }

    fn grant(&self, folder: &Path, mask: &str) {
        let mut sid_string = null_mut();
        assert_ne!(
            unsafe { ConvertSidToStringSidW(self.sid, &mut sid_string) },
            0
        );
        let length = (0..)
            .find(|index| unsafe { *sid_string.add(*index) == 0 })
            .unwrap();
        let sid =
            String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(sid_string, length) });
        unsafe { LocalFree(sid_string.cast()) };
        acl(folder, &["/grant", &format!("*{sid}:{mask}")]);
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        let result = unsafe { DeleteAppContainerProfile(self.name.as_ptr()) };
        unsafe { FreeSid(self.sid) };
        println!("profile_delete_hresult={result:#010x}");
        if !std::thread::panicking() {
            assert_eq!(
                result, 0,
                "The temporary AppContainer profile was not removed"
            );
        }
    }
}

fn acl(folder: &Path, args: &[&str]) {
    let tool = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/icacls.exe");
    let outcome = Command::new(tool).arg(folder).args(args).output().unwrap();
    assert!(
        outcome.status.success(),
        "{} {}: {} {}",
        folder.display(),
        args[0],
        String::from_utf8_lossy(&outcome.stdout),
        String::from_utf8_lossy(&outcome.stderr)
    );
}

#[derive(Clone)]
struct Lane {
    binaries: PathBuf,
    scratch: PathBuf,
    sid: Option<PSID>,
}
thread_local! {
    static LANE: RefCell<Option<Lane>> = const { RefCell::new(None) };
    static LAST_TOOL: Cell<u32> = const { Cell::new(0) };
}
struct Scope(Option<Lane>);
impl Drop for Scope {
    fn drop(&mut self) {
        LANE.replace(self.0.take());
    }
}
fn enter(root: &Path, profile: Option<&Profile>) -> Scope {
    Scope(LANE.replace(Some(Lane {
        binaries: root.join("binaries"),
        scratch: root.join("staging"),
        sid: profile.map(|profile| profile.sid),
    })))
}

pub(crate) struct Route {
    pub(crate) exe: PathBuf,
    pub(crate) scratch: PathBuf,
}
pub(crate) fn route(exe: &Path) -> Option<Route> {
    LANE.with_borrow(|lane| {
        lane.as_ref().map(|lane| Route {
            exe: lane.binaries.join(exe.file_name().unwrap()),
            scratch: lane.scratch.clone(),
        })
    })
}
pub(crate) fn sid() -> Option<PSID> {
    LANE.with_borrow(|lane| lane.as_ref().and_then(|lane| lane.sid))
}
pub(crate) fn record_pid(pid: u32) {
    if sid().is_some() {
        LAST_TOOL.set(pid);
    }
}

#[derive(Deserialize, Serialize)]
pub(super) struct NetworkFixture {
    pub(super) loopback: SocketAddr,
    pub(super) local_interface: Option<SocketAddr>,
    pub(super) public_https: Option<SocketAddr>,
}

pub(super) fn network_fixture() -> (NetworkFixture, TcpListener, Option<TcpListener>) {
    let public_https = if std::env::var_os("XEN_ISOLATION_PUBLIC_CONTROL").is_some() {
        ("raw.githubusercontent.com", 443)
            .to_socket_addrs()
            .ok()
            .and_then(|mut addresses| addresses.find(SocketAddr::is_ipv4))
    } else {
        None
    };
    let local = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .ok()
        .and_then(|socket| {
            socket
                .connect(public_https.unwrap_or_else(|| SocketAddr::from(([192, 0, 2, 1], 443))))
                .ok()?;
            TcpListener::bind((socket.local_addr().ok()?.ip(), 0)).ok()
        });
    let loopback = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    (
        NetworkFixture {
            loopback: loopback.local_addr().unwrap(),
            local_interface: local.as_ref().map(|socket| socket.local_addr().unwrap()),
            public_https,
        },
        loopback,
        local,
    )
}

fn run(
    exe: &Path,
    args: &[&str],
    cancel: &AtomicBool,
    limit: Duration,
    output: impl FnMut(&str),
) -> Result<(), String> {
    process::run(
        exe,
        &args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>(),
        cancel,
        Some(limit),
        output,
    )
}

fn probe(
    exe: &Path,
    root: &Path,
    network: &NetworkFixture,
) -> std::collections::BTreeMap<String, u32> {
    let mut results = std::collections::BTreeMap::new();
    let address =
        |socket: Option<SocketAddr>| socket.map_or_else(|| "-".into(), |socket| socket.to_string());
    run(
        exe,
        &[
            root.to_str().unwrap(),
            &network.loopback.to_string(),
            &address(network.local_interface),
            &address(network.public_https),
        ],
        &AtomicBool::new(false),
        Duration::from_secs(25),
        |line| {
            if let Some((key, code)) = line
                .strip_prefix("XEN-QA ")
                .and_then(|line| line.split_once('='))
            {
                results.insert(key.to_owned(), code.parse().unwrap());
            }
        },
    )
    .expect("The standalone owned Win32 access probe must run");
    results
}
fn exited(pid: u32) -> bool {
    assert_ne!(pid, 0, "Expected an actual worker PID");
    let handle = unsafe { OpenProcess(0x0010_0000, 0, pid) };
    if handle.is_null() {
        return io::Error::last_os_error().raw_os_error() == Some(87);
    }
    let status = unsafe { WaitForSingleObject(handle, 1000) };
    unsafe { CloseHandle(handle) };
    status == WAIT_OBJECT_0
}

#[test]
#[ignore = "creates a temporary per-user AppContainer and exercises controlled media fixtures"]
fn native_arm64_worker_isolation() {
    let fixture = PathBuf::from(std::env::var_os("XEN_ISOLATION_FIXTURES").unwrap());
    let folder = tempfile::Builder::new()
        .prefix("xen-ac-qa-")
        .tempdir()
        .unwrap();
    let root = dunce::canonicalize(folder.path()).unwrap();
    println!("fixture={}", root.display());
    let paths = ["binaries", "input", "staging", "private", "published"];
    for name in paths {
        fs::create_dir(root.join(name)).unwrap();
    }
    let source_tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools");
    for name in ["ffmpeg.exe", "ffprobe.exe"] {
        fs::copy(source_tools.join(name), root.join("binaries").join(name)).unwrap();
    }
    let self_exe = dunce::canonicalize(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.toolchain/studio-access-probe.exe"),
    )
    .unwrap();
    fs::copy(&self_exe, root.join("binaries/studio-access-probe.exe")).unwrap();
    let original = fs::read(fixture.join("Audio.mkv")).unwrap();
    let input = root.join("input/clip.mkv");
    fs::write(&input, &original).unwrap();
    fs::write(root.join("private/unapproved.mkv"), &original).unwrap();
    fs::write(
        root.join("private/unrelated.txt"),
        "synthetic private document",
    )
    .unwrap();
    fs::write(root.join("private/settings.json"), "{}").unwrap();
    let existing = root.join("published/Keep.mp4");
    fs::write(&existing, b"existing result sentinel").unwrap();
    for name in ["Intro.png", "Outro.jpg", "Still.webp"] {
        fs::copy(fixture.join(name), root.join("input").join(name)).unwrap();
    }
    let (network, loopback, local_interface) = network_fixture();

    let installed_probe = source_tools.join("ffprobe.exe");
    let installed_ffmpeg = source_tools.join("ffmpeg.exe");

    let setup = Instant::now();
    let profile = Profile::create().expect("Create per-user AppContainer profile");
    profile.grant(&root, "(RX)");
    profile.grant(&root.join("binaries"), "(OI)(CI)(RX)");
    profile.grant(&root.join("input"), "(OI)(CI)(RX)");
    profile.grant(&root.join("staging"), "(OI)(CI)(M)");
    acl(&root.join("staging"), &["/setintegritylevel", "(OI)(CI)L"]);
    println!("profile_and_grants_ms={}", setup.elapsed().as_millis());

    let cancel = AtomicBool::new(false);
    let sample = || {
        (0..5)
            .map(|_| {
                let start = Instant::now();
                run(
                    &installed_probe,
                    &["-version"],
                    &cancel,
                    Duration::from_secs(10),
                    |_| {},
                )
                .unwrap();
                start.elapsed().as_millis()
            })
            .collect::<Vec<_>>()
    };
    let baseline = {
        let _lane = enter(&root, None);
        let result = probe(&self_exe, &root, &network);
        println!("baseline={result:?}");
        println!("baseline_ffprobe_ms={:?}", sample());
        result
    };
    let listeners = [Some(&loopback), local_interface.as_ref()];
    for listener in listeners.into_iter().flatten() {
        listener.set_nonblocking(true).unwrap();
        listener
            .accept()
            .expect("baseline probe reached the listener");
    }
    let _lane = enter(&root, Some(&profile));
    let probe_start = run(
        &installed_probe,
        &["-version"],
        &cancel,
        Duration::from_secs(10),
        |_| {},
    );
    let ffmpeg_start = run(
        &installed_ffmpeg,
        &["-version"],
        &cancel,
        Duration::from_secs(10),
        |_| {},
    );
    println!("isolated_ffprobe_start={probe_start:?} isolated_ffmpeg_start={ffmpeg_start:?}");
    let isolated = probe(&self_exe, &root, &network);
    println!("isolated={isolated:?}");
    for (label, listener) in ["loopback", "local_tcp"].into_iter().zip(listeners) {
        let listener = listener.expect("test requires an active local network interface");
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        let addr = listener.local_addr().unwrap();
        let _control = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
            .expect("normal-context reconnect to the same listener");
        listener
            .accept()
            .expect("listener accepted the normal-context reconnect");
        println!("{label}: isolated_accept=false post_control_accept=true");
    }
    println!("isolated_ffprobe_ms={:?}", sample());
    let asset = media::inspect(&input, None, &root.join("staging"), &cancel)
        .expect("isolated probe and decoded video proxy");
    assert_eq!(asset.media.width, 320);
    assert_eq!(asset.media.height, 180);
    assert!(asset.preview.is_file());
    println!("positive=metadata_and_decoded_proxy");
    let mut images = Vec::new();
    for (name, mode) in [
        ("Intro.png", DisplayMode::Fit),
        ("Outro.jpg", DisplayMode::Center),
        ("Still.webp", DisplayMode::Fill),
    ] {
        let image = media::composition::load_image(
            &root.join("input").join(name),
            None,
            &root.join("staging"),
            &cancel,
        )
        .expect("isolated still decode");
        assert!(image.normalized.is_file());
        let card = Card {
            name: name.into(),
            identity: image.identity.clone(),
            duration_ms: 1000,
            mode,
        };
        images.push((Arc::new(image), card));
        println!("positive=decode_{name}");
    }
    let thumb = root.join("staging/frame.png");
    let input_arg = format!("file:{}", input.display());
    let thumb_arg = format!("file:{}", thumb.display());
    run(
        &installed_ffmpeg,
        &[
            "-v",
            "error",
            "-nostdin",
            "-protocol_whitelist",
            "file",
            "-i",
            &input_arg,
            "-frames:v",
            "1",
            "-threads:v",
            "1",
            "-update",
            "1",
            &thumb_arg,
        ],
        &cancel,
        Duration::from_secs(20),
        |_| {},
    )
    .expect("isolated thumbnail extraction");
    assert!(fs::metadata(&thumb).unwrap().len() > 0);
    println!("positive=thumbnail");
    let trim = asset
        .snap(Trim {
            start_us: 1_000_000,
            end_us: 3_200_000,
        })
        .unwrap();
    let composition = Composition {
        intro: Some(images.remove(0)),
        outro: Some(images.remove(0)),
    };
    let preview =
        media::composition::preview(&asset, trim, &composition, &root.join("staging"), &cancel)
            .expect("isolated composition preview");
    assert!(preview.path.is_file() && preview.segments.len() == 3);
    let output = root.join("published/Verified.mp4");
    let staging = root.join("staging/verified.mp4");
    let mut verified = None;
    let started = Instant::now();
    let length = media::export_composition(
        &asset,
        trim,
        &output,
        &staging,
        &cancel,
        Some(&composition),
        |identity| {
            verified = Some(identity);
            Ok(())
        },
        |_, _| {},
    )
    .expect("isolated encoding and full verification with brokered publication");
    assert!(verified.as_ref() == FileIdentity::read(&output).ok().as_ref());
    assert_eq!(fs::metadata(&output).unwrap().len(), length);
    assert!(!staging.exists());
    assert!(media::export_composition(
        &asset,
        trim,
        &existing,
        &staging,
        &cancel,
        Some(&composition),
        |_| Ok(()),
        |_, _| {}
    )
    .is_err());
    assert_eq!(fs::read(&existing).unwrap(), b"existing result sentinel");
    println!(
        "positive=preview_and_verified_h264_aac_publish bytes={length} ms={}",
        started.elapsed().as_millis()
    );

    let realtime = [
        "-v",
        "error",
        "-nostdin",
        "-re",
        "-protocol_whitelist",
        "file",
        "-i",
        &input_arg,
        "-progress",
        "pipe:1",
        "-f",
        "null",
        "-",
    ];
    let cancelled = AtomicBool::new(false);
    let result = run(
        &installed_ffmpeg,
        &realtime,
        &cancelled,
        Duration::from_secs(12),
        |_| {
            cancelled.store(true, Ordering::Release);
        },
    );
    assert!(result.unwrap_err().contains("cancelled"));
    let cancelled_pid = LAST_TOOL.get();
    assert!(exited(cancelled_pid));
    let forced = run(
        &installed_ffmpeg,
        &realtime,
        &cancel,
        Duration::from_millis(600),
        |_| {},
    );
    assert!(forced.unwrap_err().contains("timed out"));
    let forced_pid = LAST_TOOL.get();
    assert!(exited(forced_pid));
    run(
        &installed_probe,
        &["-version"],
        &cancel,
        Duration::from_secs(10),
        |_| {},
    )
    .expect("worker restarts after forced termination");
    assert_eq!(fs::read(&input).unwrap(), original);
    for name in ["Intro.png", "Outro.jpg", "Still.webp"] {
        assert_eq!(
            fs::read(root.join("input").join(name)).unwrap(),
            fs::read(fixture.join(name)).unwrap()
        );
    }
    println!("positive=cancellation_and_forced_exit cancelled_pid={cancelled_pid} forced_pid={forced_pid}");
    assert_eq!(isolated["appcontainer"], 1);
    assert_eq!(baseline["appcontainer"], 0);
    assert_eq!(isolated["in_job"], 1);
    for key in ["approved_read", "approved_write"] {
        assert_eq!(isolated[key], 0, "{key}");
    }
    let mut missing = Vec::new();
    for key in [
        "approved_source_write",
        "unrelated_read",
        "unapproved_media",
        "protected_state",
        "unrelated_write",
        "staging_sibling",
        "existing_output",
        "child_launch",
        "loopback",
        "local_tcp",
        "external_https",
    ] {
        if key == "external_https" && std::env::var_os("XEN_ISOLATION_PUBLIC_CONTROL").is_none() {
            println!("external_https=skipped (use IsolateStudio -Live)");
            continue;
        }
        let permitted = baseline[key];
        let denied = isolated[key];
        let expected = match key {
            "child_launch" => denied == 367,
            "loopback" | "local_tcp" => matches!(denied, 10013 | 10060),
            "external_https" => denied == 10013,
            _ => denied == 5,
        };
        if permitted != 0 || !expected {
            missing.push(format!("{key}: baseline={permitted}, isolated={denied}"));
        }
    }
    assert!(
        missing.is_empty(),
        "Incomplete isolation evidence: {missing:?}"
    );
}

// Development qualification only. Production media worker scope is unchanged.
#[test]
#[cfg(feature = "studio-appcontainer")]
#[ignore = "requires the pinned Mission 024B native voice benchmark assets"]
fn native_arm64_worker_isolation_voice_benchmark() {
    fn copy_data(from: &Path, to: &Path) -> io::Result<()> {
        fs::create_dir(to)?;
        for item in fs::read_dir(from)? {
            let entry = item?;
            let target = to.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_dir() {
                copy_data(&entry.path(), &target)?;
            } else if kind.is_file() {
                fs::copy(entry.path(), target)?;
            } else {
                return Err(io::Error::other("Unexpected voice fixture link"));
            }
        }
        Ok(())
    }

    let acquisition = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.toolchain/mission-024b");
    let pinned = acquisition.join("staged");
    let modern = std::env::var_os("XEN_TEST_CURRENT_VOICE_RUNTIME").is_some();
    let (runtime, executable) = if modern {
        (
            "sherpa-onnx-v2.0.3-win-arm64-shared-MT-Release/bin",
            "xen-voice-modern-benchmark.exe",
        )
    } else {
        (
            "sherpa-onnx-v1.13.8-win-arm64-shared-MT-Release/bin",
            "xen-voice-benchmark.exe",
        )
    };
    println!("isolated_voice_runtime={runtime}");
    let runtime = pinned.join(runtime);
    let disposable = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(disposable.path()).unwrap();
    let binary = root.join("binaries");
    let staging = root.join("staging");
    let inputs = root.join("inputs");
    for directory in [&binary, &staging, &inputs] {
        fs::create_dir(directory).unwrap();
    }
    for name in [
        executable,
        "sherpa-onnx-c-api.dll",
        "onnxruntime.dll",
        "onnxruntime_providers_shared.dll",
    ] {
        fs::copy(runtime.join(name), binary.join(name)).unwrap();
    }
    let model = inputs.join("model");
    copy_data(&pinned.join("vits-piper-en_US-ljspeech-medium"), &model).unwrap();
    let script = inputs.join("short.txt");
    fs::copy(acquisition.join("fixtures/short.txt"), &script).unwrap();
    let long = inputs.join("long.txt");
    fs::copy(acquisition.join("fixtures/long.txt"), &long).unwrap();
    let profile = Profile::create().unwrap();
    profile.grant(&root, "(RX)");
    profile.grant(&binary, "(OI)(CI)(RX)");
    profile.grant(&inputs, "(OI)(CI)(RX)");
    profile.grant(&staging, "(OI)(CI)(M)");
    acl(&staging, &["/setintegritylevel", "(OI)(CI)L"]);

    let exe = binary.join(executable);
    for (name, should_cancel) in [("complete", false), ("canceled", true)] {
        let output = staging.join(name);
        let cancel = AtomicBool::new(false);
        let mut timings = 0;
        let mut worker_pid = 0;
        let mut canceled_at = None;
        let start = Instant::now();
        let result = process::run_with(
            &exe,
            &[
                "piper".into(),
                model.to_str().unwrap().into(),
                (if should_cancel { &long } else { &script })
                    .to_str()
                    .unwrap()
                    .into(),
                output.to_str().unwrap().into(),
                "1".into(),
                "1.0".into(),
            ],
            &cancel,
            Some(Duration::from_secs(90)),
            |line| {
                if line == "XEN-VOICE generation-ready" && should_cancel {
                    canceled_at = Some(Instant::now());
                    cancel.store(true, Ordering::Release);
                }
                if line.starts_with('{') {
                    timings += 1;
                    println!("isolated_timing={line}");
                }
            },
            Some(process::Isolation {
                sid: profile.sid,
                scratch: &staging,
                launched: &mut |pid| {
                    worker_pid = pid;
                    Ok(())
                },
            }),
        );
        assert!(exited(worker_pid));
        println!(
            "isolated_voice_run={name} elapsed_ms={}",
            start.elapsed().as_millis()
        );
        if should_cancel {
            assert_eq!(result.unwrap_err(), process::CANCELLED);
            println!(
                "isolated_voice_cancel_ms={}",
                canceled_at.unwrap().elapsed().as_millis()
            );
            assert!(!output.join("1.wav").exists());
        } else {
            result.expect("Native Piper synthesis in the zero-capability AppContainer");
            let wave = fs::read(output.join("1.wav")).unwrap();
            assert!(wave.len() > 44 && &wave[..4] == b"RIFF" && &wave[8..12] == b"WAVE");
            assert_eq!(timings, 1);
        }
    }
}
