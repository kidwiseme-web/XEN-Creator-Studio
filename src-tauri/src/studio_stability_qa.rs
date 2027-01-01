use super::*;
use std::{os::windows::fs::OpenOptionsExt, time::Instant};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessHandleCount};

fn handles() -> u32 {
    let mut count = 0;
    assert_ne!(
        unsafe { GetProcessHandleCount(GetCurrentProcess(), &mut count) },
        0
    );
    count
}

#[test]
#[ignore = "requires synthetic ARM64 media fixtures"]
fn repeated_studio_work() {
    let input_fixture = PathBuf::from(std::env::var_os("XEN_STABILITY_VIDEO").unwrap());
    let image_fixture =
        PathBuf::from(std::env::var_os("XEN_ISOLATION_FIXTURES").unwrap()).join("Intro.png");
    let folder = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(folder.path()).unwrap();
    let input = root.join("Long clip.mp4");
    let image = root.join("Still.png");
    fs::copy(input_fixture, &input).unwrap();
    fs::copy(image_fixture, &image).unwrap();
    let mkv = root.join("Long clip.mkv");
    let ffmpeg = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/ffmpeg.exe");
    let result = std::process::Command::new(ffmpeg)
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(&input)
        .args(["-map", "0", "-c", "copy", "-f", "matroska"])
        .arg(&mkv)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let inputs = [&input, &mkv];
    let still = FileIdentity::read(&image).unwrap();
    let cache = root.join("preview-cache");
    fs::create_dir(&cache).unwrap();
    let recovery = root.join("studio-export-recovery.json");
    let cancel = AtomicBool::new(false);
    let mut samples = Vec::new();
    for cycle in 1..=8 {
        let input = inputs[(cycle - 1) % inputs.len()];
        let source = FileIdentity::read(input).unwrap();
        let started = Instant::now();
        let asset = media::inspect(input, Some(&source), &cache, &cancel).unwrap();
        let open_ms = started.elapsed().as_millis();
        assert!(asset.media.duration_us >= 40_000_000);
        assert_eq!((asset.media.width, asset.media.height), (1280, 720));
        let imported =
            media::composition::load_image(&image, Some(&still), &cache, &cancel).unwrap();
        let card = Card {
            name: "Still.png".into(),
            identity: still.clone(),
            duration_ms: 1033,
            mode: [DisplayMode::Fit, DisplayMode::Fill, DisplayMode::Center][(cycle - 1) % 3],
        };
        let composition = Composition {
            intro: Some((Arc::new(imported), card.clone())),
            outro: None,
        };
        let trim = asset
            .snap(Trim {
                start_us: 12_000_000,
                end_us: 20_000_000,
            })
            .unwrap();
        let mut clip = Clip::from_asset(&asset);
        clip.trim = trim;
        let mut project = Project::single(clip);
        project.intro = Some(card);
        let project_file = root.join(format!("Cycle {cycle} project.xenproj"));
        let saved = commit_project(&project_file, &project, None).unwrap();
        project.clips[0].trim = asset
            .snap(Trim {
                start_us: 12_000_000,
                end_us: 20_733_333,
            })
            .unwrap();
        commit_project(&project_file, &project, Some(&saved)).unwrap();
        let read = read_project(&project_file).unwrap();
        validate_project(&read).unwrap();
        let saved_trim = read.clips[0].trim;
        assert_eq!(saved_trim, project.clips[0].trim);
        let preview_started = Instant::now();
        let preview =
            media::composition::preview(&asset, saved_trim, &composition, &cache, &cancel).unwrap();
        let preview_ms = preview_started.elapsed().as_millis();
        assert_eq!(preview.segments.len(), 2);
        let output = root.join(format!("Cycle {cycle} export.mp4"));
        let export_started = Instant::now();
        let length = export_to(
            &asset,
            saved_trim,
            &composition,
            &output,
            &recovery,
            &cancel,
            |_, _| {},
        )
        .unwrap();
        let export_ms = export_started.elapsed().as_millis();
        assert_eq!(fs::metadata(&output).unwrap().len(), length);
        assert!(!recovery.exists());
        drop(preview);
        drop(composition);
        drop(asset);
        assert_eq!(fs::read_dir(&cache).unwrap().count(), 0);
        for original in [input, &image] {
            assert!(fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(original)
                .is_ok());
        }
        assert!(FileIdentity::read(input).unwrap() == source);
        assert!(FileIdentity::read(&image).unwrap() == still);
        let count = handles();
        samples.push(count);
        assert!((Studio::new(&root).session().unwrap().recovery_notice).is_none());
        println!("cycle={cycle} format={} import_ms={open_ms} composition_preview_ms={preview_ms} export_ms={export_ms} bytes={length} host_handles_after={count}", input.extension().unwrap().to_string_lossy());
    }
    assert!(
        samples.iter().all(|count| *count <= samples[0] + 4),
        "unexpected handle growth {samples:?}"
    );
}
