use super::{choose, library::Library, media, worker, AppState, Studio, CANCELLED};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{ipc::Channel, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

pub(super) const WORKER: &str = "xen-voice-worker.exe";
pub(super) const LIBRARIES: [&str; 3] = [
    "onnxruntime.dll",
    "onnxruntime_providers_shared.dll",
    "sherpa-onnx-c-api.dll",
];
const ENGINE: &str = "Piper LJSpeech";
const REVISION: &str = "sherpa-onnx 2.0.3 / piper-phonemize 1.6.1";
const MODEL: &str = "en_US-ljspeech-medium";
const MODEL_HASH: &str = "8ceba58a4b540d4e7e7e24ad079cf0d92762a4fd334e059f12940787c6c37b3d";
const PREVIEW: &str =
    "This is a preview of the local narration voice. Adjust the speaking rate, then listen again.";
const RATE: u32 = 22_050;
const MAX_SECONDS: u32 = 300;
pub(super) const MAX_WAV_BYTES: u64 = RATE as u64 * MAX_SECONDS as u64 * 2 + 44;
const MAX_TEXT: usize = 12_000;

#[derive(Deserialize)]
struct Entry<'a> {
    path: &'a str,
    bytes: u64,
    sha256: &'a str,
}

pub(super) struct VoiceRequest<'a> {
    pub pack: &'a Path,
    pub script: &'a [u8],
    pub rate: u16,
}

pub(super) fn verify_pack(
    pack: &Path,
    destination: Option<(&Path, &Path)>,
    cancel: &AtomicBool,
) -> io::Result<()> {
    verify_manifest(
        include_str!("studio_voice_pack.json"),
        pack,
        destination,
        cancel,
    )
}

pub(super) fn verify_manifest(
    manifest: &str,
    pack: &Path,
    destination: Option<(&Path, &Path)>,
    cancel: &AtomicBool,
) -> io::Result<()> {
    let mut buf = vec![0; 1024 * 1024];
    let _root = worker::directory_lock(pack)?;
    let entries: Vec<Entry<'_>> = serde_json::from_str(manifest)?;
    for entry in entries {
        let source = pack.join(entry.path);
        let _parent = worker::directory_lock(source.parent().unwrap())?;
        let mut file = worker::regular_file(&source, true)?;
        if file.metadata()?.len() != entry.bytes {
            return Err(io::Error::other("The voice pack contains a changed file"));
        }
        let mut copy = if let Some((program, inputs)) = destination {
            let root = if entry.path.starts_with("model/") {
                inputs
            } else {
                program
            };
            let target = root.join(entry.path);
            fs::create_dir_all(target.parent().unwrap())?;
            Some(
                OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(target)?,
            )
        } else {
            None
        };
        let mut digest = Sha256::new();
        loop {
            check_cancel(cancel)?;
            let read = file.read(&mut buf)?;
            if read == 0 {
                break;
            }
            digest.update(&buf[..read]);
            if let Some(target) = copy.as_mut() {
                target.write_all(&buf[..read])?;
            }
        }
        if format!("{:x}", digest.finalize()) != entry.sha256 {
            return Err(io::Error::other(
                "The voice pack failed its integrity check",
            ));
        }
    }
    Ok(())
}

fn check_cancel(cancel: &AtomicBool) -> io::Result<()> {
    if cancel.load(Ordering::Acquire) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, CANCELLED));
    }
    Ok(())
}

pub(super) fn recover(root: &Path) -> io::Result<()> {
    if !root.exists() {
        return Ok(());
    }
    let _root = worker::directory_lock(root)?;
    worker::Broker::recover_voice(root)?;
    worker::clean_owned_jobs(&root.join("packs"), ".voice-install-")?;
    worker::clean_owned_jobs(&root.join("audio"), ".voice-stage-")
}

fn pack(studio: &Studio) -> PathBuf {
    studio.voice_root.join("packs").join("piper-ljspeech-v1")
}

fn segment(script: &str) -> Result<String, String> {
    if script.trim().is_empty() || script.len() > MAX_TEXT || script.contains('\0') {
        return Err("Enter a script within the 12,000-byte limit.".into());
    }
    let normalized = script.replace("\r\n", "\n").replace('\r', "\n");
    let mut parts = Vec::new();
    for paragraph in normalized
        .split("\n\n")
        .filter(|part| !part.trim().is_empty())
    {
        let mut remaining = paragraph.trim();
        while remaining.len() > 1000 {
            let boundary = remaining
                .char_indices()
                .take_while(|(index, _)| *index <= 1000)
                .filter(|(_, ch)| ch.is_whitespace())
                .map(|(index, _)| index)
                .last()
                .filter(|index| *index > 0)
                .ok_or("Break up words longer than the script segment limit.")?;
            parts.push(remaining[..boundary].trim_end());
            remaining = remaining[boundary..].trim_start();
        }
        if !remaining.is_empty() {
            parts.push(remaining);
        }
    }
    if parts.is_empty() || parts.len() > 48 {
        return Err("Use at most 48 narration segments.".into());
    }
    Ok(parts.join("\n\n"))
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VoiceAsset {
    id: Uuid,
    name: String,
    samples: u32,
    sample_rate: u32,
    rate: u16,
    engine: String,
    version: String,
    model: String,
    model_sha256: String,
    sha256: String,
    text_sha256: String,
    segment_ends: Vec<u32>,
    created_unix: u64,
    preview: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VoiceStatus {
    state: &'static str,
    engine: &'static str,
    version: &'static str,
    voice: &'static str,
    assets: Vec<VoiceAsset>,
}

fn assets(studio: &Studio) -> PathBuf {
    studio.voice_root.join("audio")
}

fn ensure(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    worker::directory_lock(path)?;
    Ok(())
}

fn published(studio: &Studio, id: Uuid) -> Option<(PathBuf, VoiceAsset)> {
    let directory = assets(studio).join(id.to_string());
    let _hold = worker::directory_lock(&directory).ok()?;
    let meta = worker::regular_file(&directory.join("asset.json"), true).ok()?;
    if meta.metadata().ok()?.len() > 8192 {
        return None;
    }
    let record: VoiceAsset = serde_json::from_reader(BufReader::new(meta)).ok()?;
    (record.id == id
        && record.sample_rate == RATE
        && (1..=RATE * MAX_SECONDS).contains(&record.samples)
        && record.name == asset_name(id))
    .then_some((directory.join(&record.name), record))
}

pub(super) fn open_preview(studio: &Studio, id: Uuid) -> Option<File> {
    let (path, asset) = published(studio, id)?;
    let file = worker::regular_file(&path, true).ok()?;
    (file.metadata().ok()?.len() == u64::from(asset.samples) * 2 + 44).then_some(file)
}

fn asset_name(id: Uuid) -> String {
    format!("Narration {id}.wav")
}

fn read_wav(path: &Path, cancel: &AtomicBool) -> io::Result<(u32, String)> {
    let mut file = worker::regular_file(path, true)?;
    validate_wav(&mut file, cancel)
}

fn validate_wav(file: &mut File, cancel: &AtomicBool) -> io::Result<(u32, String)> {
    file.seek(SeekFrom::Start(0))?;
    let length = file.metadata()?.len();
    if !(46..=MAX_WAV_BYTES).contains(&length) {
        return Err(io::Error::other("Generated WAV size is invalid"));
    }
    let mut file = BufReader::new(file);
    let mut header = [0u8; 44];
    file.read_exact(&mut header)?;
    let u32_at = |index: usize| u32::from_le_bytes(header[index..index + 4].try_into().unwrap());
    if &header[..4] != b"RIFF"
        || &header[8..16] != b"WAVEfmt "
        || u64::from(u32_at(4)) + 8 != length
        || u32_at(16) != 16
        || &header[20..24] != b"\x01\x00\x01\x00"
        || u32_at(24) != RATE
        || u32_at(28) != RATE * 2
        || &header[32..36] != b"\x02\x00\x10\x00"
        || &header[36..40] != b"data"
        || u64::from(u32_at(40)) + 44 != length
        || u32_at(40) % 2 != 0
    {
        return Err(io::Error::other("Invalid mono PCM16 voice output"));
    }
    let mut digest = Sha256::new();
    digest.update(header);
    let mut buffer = [0u8; 16384];
    let mut remaining = u32_at(40) as usize;
    let mut peak = 0;
    while remaining > 0 {
        check_cancel(cancel)?;
        let size = buffer.len().min(remaining);
        file.read_exact(&mut buffer[..size])?;
        digest.update(&buffer[..size]);
        for sample in buffer[..size].chunks_exact(2) {
            peak = peak.max(i16::from_le_bytes([sample[0], sample[1]]).unsigned_abs());
        }
        remaining -= size;
    }
    if peak < 33 {
        return Err(io::Error::other("Generated voice output is silent"));
    }
    Ok((u32_at(40) / 2, format!("{:x}", digest.finalize())))
}

#[derive(Deserialize)]
struct WorkerReport {
    samples: u32,
    rate: u32,
    segment_ends: Vec<u32>,
}

fn generate(
    studio: &Studio,
    script: &str,
    speed: u16,
    preview: bool,
    cancel: &AtomicBool,
    notify: impl Fn(&'static str),
) -> Result<VoiceAsset, String> {
    if !(75..=125).contains(&speed) {
        return Err("Choose a speaking rate from 75% to 125%.".into());
    }
    let broker = worker::Broker::voice(&studio.voice_root)?;
    let original = if preview { PREVIEW } else { script };
    let segments = segment(original)?;
    let folder = assets(studio);
    ensure(&folder).map_err(voice_io)?;
    let mut count = 0;
    for item in fs::read_dir(&folder).map_err(voice_io)?.take(2049) {
        let name = item.map_err(voice_io)?.file_name();
        count += 1;
        if preview {
            let cached = name
                .to_str()
                .and_then(|name| Uuid::parse_str(name).ok())
                .and_then(|id| published(studio, id))
                .filter(|(_, item)| {
                    item.preview
                        && item.rate == speed
                        && item.model_sha256 == MODEL_HASH
                        && item.version == REVISION
                });
            if let Some((path, asset)) = cached {
                if read_wav(&path, cancel).is_ok_and(|(_, hash)| hash == asset.sha256) {
                    return Ok(asset);
                }
            }
        }
    }
    if count >= 2048 {
        return Err("The local voice history limit was reached.".into());
    }
    let id = Uuid::new_v4();
    let name = asset_name(id);
    let staging = tempfile::Builder::new()
        .prefix(".voice-stage-")
        .tempdir_in(&folder)
        .map_err(voice_io)?;
    let staged_wav = staging.path().join(&name);
    let request = VoiceRequest {
        pack: &pack(studio),
        script: segments.as_bytes(),
        rate: speed,
    };
    let mut report = None;
    notify("Initializing voice");
    broker.execute_voice(&request, &staged_wav, cancel, |line| {
        if line == "XEN-VOICE generation-ready" {
            notify("Generating speech");
        } else if line.len() <= 4096 && line.starts_with('{') {
            report = serde_json::from_str::<WorkerReport>(line).ok();
        }
    })?;
    notify("Validating audio");
    let (samples, sha256) = read_wav(&staged_wav, cancel).map_err(voice_io)?;
    let report = report
        .filter(|value| {
            value.samples == samples
                && value.rate == RATE
                && value.segment_ends.len() == segments.split("\n\n").count()
                && value.segment_ends.last() == Some(&samples)
                && value.segment_ends.first().is_some_and(|first| *first > 0)
                && value.segment_ends.windows(2).all(|pair| pair[0] < pair[1])
        })
        .ok_or("The worker did not confirm all narration segments.")?;
    let asset = VoiceAsset {
        id,
        name,
        samples,
        sample_rate: RATE,
        rate: speed,
        engine: ENGINE.into(),
        version: REVISION.into(),
        model: MODEL.into(),
        model_sha256: MODEL_HASH.into(),
        sha256,
        text_sha256: format!("{:x}", Sha256::digest(original.as_bytes())),
        segment_ends: report.segment_ends,
        created_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        preview,
    };
    if !preview {
        write_file(&staging.path().join("script.txt"), original.as_bytes()).map_err(voice_io)?;
    }
    let metadata =
        serde_json::to_vec(&asset).map_err(|_| "Could not record narration provenance.")?;
    write_file(&staging.path().join("asset.json"), &metadata).map_err(voice_io)?;
    check_cancel(cancel).map_err(voice_io)?;
    fs::rename(staging.path(), folder.join(id.to_string())).map_err(voice_io)?;
    Ok(asset)
}

fn write_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn voice_io(error: io::Error) -> String {
    if error.kind() == io::ErrorKind::Interrupted {
        return CANCELLED.into();
    }
    "XEN could not verify or write the local voice files.".into()
}

#[tauri::command]
pub(crate) async fn studio_voice_status(window: WebviewWindow) -> Result<VoiceStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let pack = pack(&studio);
        let state = if worker::active().is_ok_and(|worker| worker.is_some()) {
            if !pack.exists() {
                "notInstalled"
            } else if verify_pack(&pack, None, &AtomicBool::new(false)).is_ok() {
                "installed"
            } else {
                "corrupted"
            }
        } else {
            "unavailable"
        };
        let mut history = fs::read_dir(assets(&studio))
            .into_iter()
            .flatten()
            .take(2048)
            .filter_map(Result::ok)
            .filter_map(|entry| Uuid::parse_str(entry.file_name().to_str()?).ok())
            .filter_map(|id| published(&studio, id).map(|(_, asset)| asset))
            .filter(|asset| !asset.preview)
            .collect::<Vec<_>>();
        history.sort_unstable_by_key(|asset| std::cmp::Reverse(asset.created_unix));
        history.truncate(40);
        VoiceStatus {
            state,
            engine: ENGINE,
            version: REVISION,
            voice: MODEL,
            assets: history,
        }
    })
    .await
    .map_err(|_| "The local voice status could not be loaded.".into())
}

#[tauri::command]
pub(crate) async fn studio_voice_install(
    window: WebviewWindow,
    operation_id: u32,
) -> Result<bool, String> {
    let (send, recv) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose the XEN local voice pack folder")
        .pick_folder(move |path| {
            let _ = send.send(path);
        });
    let selection = recv
        .await
        .map_err(|_| "The voice pack folder picker closed.")?;
    let Some(selected) = selection else {
        return Ok(false);
    };
    let selected = selected
        .into_path()
        .map_err(|_| "Choose a local voice pack folder.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let app = window.state::<AppState>();
        let work = studio.begin(&app, Some(operation_id))?;
        let path = pack(&studio);
        if path.exists() {
            return Err("A voice pack is already installed.".into());
        }
        if !media::is_local(&selected) {
            return Err("Choose a voice pack on a local drive.".into());
        }
        let selected = dunce::canonicalize(&selected).map_err(voice_io)?;
        let parent = path.parent().unwrap();
        ensure(parent).map_err(voice_io)?;
        let staged = tempfile::Builder::new()
            .prefix(".voice-install-")
            .tempdir_in(parent)
            .map_err(voice_io)?;
        verify_pack(
            &selected,
            Some((staged.path(), staged.path())),
            &work.cancel,
        )
        .map_err(|error| {
            if error.kind() == io::ErrorKind::Interrupted {
                CANCELLED.to_string()
            } else {
                "This folder did not match the pinned XEN voice pack.".to_string()
            }
        })?;
        check_cancel(&work.cancel).map_err(voice_io)?;
        fs::rename(staged.path(), path).map_err(voice_io)?;
        Ok(true)
    })
    .await
    .map_err(|_| "The voice pack verification worker stopped.")?
}

#[tauri::command]
pub(crate) async fn studio_voice_remove(
    window: WebviewWindow,
    operation_id: u32,
) -> Result<bool, String> {
    use tauri_plugin_dialog::MessageDialogButtons;
    let (send, recv) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .message("Remove the downloaded Piper model and runtime?")
        .title("Remove voice pack")
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Remove".into(),
            "Cancel".into(),
        ))
        .show(move |confirmed| {
            let _ = send.send(confirmed);
        });
    if !recv
        .await
        .map_err(|_| "The voice pack confirmation closed.")?
    {
        return Ok(false);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let app = window.state::<AppState>();
        let _work = studio.begin(&app, Some(operation_id))?;
        remove_pack(&studio)?;
        Ok(true)
    })
    .await
    .map_err(|_| "The voice pack removal worker stopped.")?
}

fn remove_pack(studio: &Studio) -> Result<(), String> {
    let path = pack(studio);
    if !path.exists() {
        return Ok(());
    }
    let parent = path.parent().unwrap();
    let _parent = worker::directory_lock(parent).map_err(voice_io)?;
    worker::directory_lock(&path).map_err(voice_io)?;
    let removed = tempfile::Builder::new()
        .prefix(".voice-install-")
        .tempdir_in(parent)
        .map_err(voice_io)?;
    fs::rename(&path, removed.path().join("pack")).map_err(voice_io)?;
    let _removed = removed.keep();
    worker::clean_owned_jobs(parent, ".voice-install-").map_err(voice_io)
}

#[tauri::command]
pub(crate) async fn studio_voice_generate(
    window: WebviewWindow,
    script: String,
    rate: u16,
    preview: bool,
    operation_id: u32,
    status: Channel<&'static str>,
) -> Result<VoiceAsset, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let app = window.state::<AppState>();
        let work = studio.begin(&app, Some(operation_id))?;
        generate(&studio, &script, rate, preview, &work.cancel, |phase| {
            let _ = status.send(phase);
        })
    })
    .await
    .map_err(|_| "The local voice worker stopped.")?
}

#[tauri::command]
pub(crate) async fn studio_voice_register(window: WebviewWindow, id: Uuid) -> Result<Uuid, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let library = window.state::<Library>();
        register(&studio, &library, id)
    })
    .await
    .map_err(|_| "The Library registration worker stopped.")?
}

fn register(studio: &Studio, library: &Library, id: Uuid) -> Result<Uuid, String> {
    let (path, asset) = published(studio, id)
        .filter(|(_, asset)| !asset.preview)
        .ok_or("Generated narration is unavailable.")?;
    let canonical = dunce::canonicalize(&path).map_err(voice_io)?;
    if canonical != path || open_preview(studio, id).is_none() {
        return Err("The generated WAV changed.".into());
    }
    let cancel = AtomicBool::new(false);
    if read_wav(&path, &cancel).map_err(voice_io)?.1 != asset.sha256 {
        return Err("The generated WAV failed its integrity check.".into());
    }
    library.register_generated(&path)
}

#[tauri::command]
pub(crate) async fn studio_voice_save(
    window: WebviewWindow,
    id: Uuid,
    operation_id: u32,
) -> Result<bool, String> {
    let studio = window.state::<Studio>();
    let (path, asset) = published(&studio, id)
        .filter(|(_, asset)| !asset.preview)
        .ok_or("Generated narration is unavailable.")?;
    let dialog = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Save generated narration")
        .set_file_name(&asset.name)
        .add_filter("WAV audio", &["wav"]);
    let Some(output) = choose(dialog, true).await? else {
        return Ok(false);
    };
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let app = window.state::<AppState>();
        let work = studio.begin(&app, Some(operation_id))?;
        let output = media::target(&output, "wav")?;
        let identity = save_wav(&path, &asset, &output, &work.cancel)?;
        let provenance = super::catalog::Output::independent(
            super::catalog::ArtifactKind::Narration, id, asset.sha256.clone(),
        );
        studio.catalog.record_publication(&output, None, provenance, identity);
        Ok(true)
    })
    .await
    .map_err(|_| "The narration save worker stopped.")?
}

fn save_wav(
    path: &Path,
    asset: &VoiceAsset,
    output: &Path,
    cancel: &AtomicBool,
) -> Result<super::FileIdentity, String> {
    let output = media::target(output, "wav")?;
    let _output_parent = worker::directory_lock(output.parent().unwrap()).map_err(voice_io)?;
    let original = worker::regular_file(path, true).map_err(voice_io)?;
    let mut input = BufReader::new(original).take(MAX_WAV_BYTES + 1);
    let mut staged = tempfile::NamedTempFile::new_in(output.parent().unwrap()).map_err(voice_io)?;
    let copied = io::copy(&mut input, staged.as_file_mut()).map_err(voice_io)?;
    let valid = copied <= MAX_WAV_BYTES && {
        let (_, hash) = validate_wav(staged.as_file_mut(), cancel).map_err(voice_io)?;
        hash == asset.sha256
    };
    if !valid {
        return Err("The generated WAV changed before saving.".into());
    }
    staged.as_file().sync_all().map_err(voice_io)?;
    check_cancel(cancel).map_err(voice_io)?;
    let identity = super::FileIdentity::from_file(staged.as_file()).map_err(voice_io)?;
    staged.persist_noclobber(output)
        .map_err(|_| "Choose a new name for this WAV.")?;
    Ok(identity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segmentation_bounds_preserve_text_and_unicode() {
        assert_eq!(
            segment("“Ready?”\r\n\r\n\r\nRené in Montréal.").unwrap(),
            "“Ready?”\n\nRené in Montréal."
        );
        let long = "café ".repeat(230);
        let normalized = segment(&long).unwrap();
        assert_eq!(
            normalized.split_whitespace().collect::<Vec<_>>(),
            long.split_whitespace().collect::<Vec<_>>()
        );
        assert!(normalized.split("\n\n").all(|part| part.len() <= 1000));
        assert!(segment(&"語".repeat(500)).is_err());
        assert!(segment(&"abc\n\n".repeat(49)).is_err());
        assert!(segment("   ").is_err());
        assert!(segment("one\0two").is_err());
    }

    #[test]
    #[ignore = "requires the explicitly staged pinned ARM64 voice pack"]
    fn native_voice_studio_pack_generate_cache_cancel_and_catalog() {
        let owner = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(owner.path()).unwrap();
        let studio = Studio::new(&root);
        let _broker = worker::enable_in_fixture(&root).unwrap();
        let library = Library::new(&root);
        let original_pack = dunce::canonicalize(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../.toolchain/mission-024b/optional-piper-pack"),
        )
        .unwrap();
        let local_pack = pack(&studio);
        ensure(&local_pack).unwrap();
        let cancel = AtomicBool::new(false);
        verify_pack(&original_pack, Some((&local_pack, &local_pack)), &cancel).unwrap();
        verify_pack(&local_pack, None, &cancel).unwrap();
        let preview = generate(&studio, "", 100, true, &cancel, |_| {}).unwrap();
        let cached = generate(&studio, "", 100, true, &cancel, |_| {}).unwrap();
        assert_eq!(preview.id, cached.id);
        assert!(open_preview(&studio, preview.id).is_some());

        let script = "At 7:15, Maya opened the window.\r\n\r\nRené waited for the next sound.";
        let recording = generate(&studio, script, 105, false, &cancel, |_| {}).unwrap();
        let (path, record) = published(&studio, recording.id).unwrap();
        assert_eq!(record.segment_ends.len(), 2);
        assert_eq!(
            read_wav(&path, &cancel).unwrap(),
            (record.samples, record.sha256.clone())
        );
        assert_eq!(
            fs::read(path.parent().unwrap().join("script.txt")).unwrap(),
            script.as_bytes()
        );
        let id = register(&studio, &library, recording.id).unwrap();
        assert_eq!(register(&studio, &library, recording.id).unwrap(), id);
        let exported = root.join("A copy.wav");
        save_wav(&path, &record, &exported, &cancel).unwrap();
        assert_eq!(read_wav(&exported, &cancel).unwrap().1, record.sha256);
        assert!(save_wav(&path, &record, &exported, &cancel).is_err());
        assert_eq!(library.resolve(id).unwrap().0, path);

        let error = generate(&studio, &script.repeat(3), 95, false, &cancel, |phase| {
            if phase == "Generating speech" {
                cancel.store(true, Ordering::Release);
            }
        })
        .err()
        .unwrap();
        assert_eq!(error, CANCELLED);
        assert_eq!(fs::read_dir(assets(&studio)).unwrap().count(), 2);
        fs::write(
            local_pack.join("model/tokens.txt"),
            "changed disposable fixture",
        )
        .unwrap();
        assert!(verify_pack(&local_pack, None, &AtomicBool::new(false)).is_err());
        assert!(open_preview(&studio, recording.id).is_some());
        remove_pack(&studio).unwrap();
        assert!(!local_pack.exists());
        assert!(open_preview(&studio, recording.id).is_some());
        println!(
            "voice_asset_id={id} samples={} sha256={}",
            record.samples, record.sha256
        );
    }
}
