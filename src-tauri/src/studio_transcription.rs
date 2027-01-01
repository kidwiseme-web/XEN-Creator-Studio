use super::{
    captions, choose, media, run_worker, voice, worker, AppState, Studio, View, CANCELLED,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri::{Emitter, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

pub(super) const WORKER: &str = "sherpa-onnx-offline.exe";
pub(super) const LIBRARIES: [&str; 2] = ["onnxruntime.dll", "onnxruntime_providers_shared.dll"];
const ENCODER: &str = "tiny.en-encoder.int8.onnx";
const DECODER: &str = "tiny.en-decoder.int8.onnx";
const TOKENS: &str = "tiny.en-tokens.txt";
#[path = "studio_transcription_long.rs"]
mod long_form;

pub(super) struct Request<'a> {
    pub pack: &'a Path,
    pub wavs: &'a [PathBuf],
}

impl Request<'_> {
    pub(super) fn args(inputs: &Path, count: usize) -> Vec<String> {
        let model = inputs.join("model");
        let mut args = vec![
            "--num-threads=1".into(),
            "--provider=cpu".into(),
            "--whisper-language=en".into(),
            "--whisper-enable-segment-timestamps=true".into(),
            format!("--whisper-encoder={}", model.join(ENCODER).display()),
            format!("--whisper-decoder={}", model.join(DECODER).display()),
            format!("--tokens={}", model.join(TOKENS).display()),
        ];
        args.extend((0..count).map(|i| {
            inputs
                .join(format!("source-{i:03}.wav"))
                .to_string_lossy()
                .into_owned()
        }));
        args
    }
}

pub(super) fn recover(root: &Path) -> std::io::Result<()> {
    if !root.exists() {
        return Ok(());
    }
    let _lock = worker::directory_lock(root)?;
    worker::Broker::recover_voice(root)?;
    worker::clean_owned_jobs(root, ".asr-source-")?;
    worker::clean_owned_jobs(root, ".asr-install-")
}

fn root(studio: &Studio) -> PathBuf {
    studio.voice_root.with_file_name("transcription-v1")
}

fn pack(studio: &Studio) -> PathBuf {
    root(studio).join("whisper-tiny-en")
}

pub(super) fn verify(
    pack: &Path,
    dest: Option<(&Path, &Path)>,
    cancel: &AtomicBool,
) -> std::io::Result<()> {
    voice::verify_manifest(include_str!("studio_asr_pack.json"), pack, dest, cancel)
}

#[tauri::command]
pub(crate) async fn studio_transcription_status(
    window: WebviewWindow,
) -> Result<&'static str, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        if worker::active().ok().flatten().is_none() {
            "unavailable"
        } else if !pack(&studio).exists() {
            "notInstalled"
        } else if verify(&pack(&studio), None, &AtomicBool::new(false)).is_ok() {
            "installed"
        } else {
            "corrupt"
        }
    })
    .await
    .map_err(|_| "The transcription status check stopped.".into())
}

#[tauri::command]
pub(crate) async fn studio_transcription_install(
    window: WebviewWindow,
    operation_id: u32,
) -> Result<bool, String> {
    let (send, recv) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose the XEN transcription pack folder")
        .pick_folder(move |path| {
            let _ = send.send(path);
        });
    let Some(picked) = recv.await.map_err(|_| "The folder picker closed.")? else {
        return Ok(false);
    };
    let path = picked
        .into_path()
        .map_err(|_| "Choose a local transcription pack.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let app = window.state::<AppState>();
        let work = studio.begin(&app, Some(operation_id))?;
        let dest = pack(&studio);
        if dest.exists() || !media::is_local(&path) {
            return Err("Choose a local folder for a new transcription installation.".into());
        }
        let source =
            dunce::canonicalize(path).map_err(|_| "The selected folder is unavailable.")?;
        let parent = dest.parent().unwrap();
        fs::create_dir_all(parent).map_err(|_| "Could not open XEN transcription storage.")?;
        let _parent =
            worker::directory_lock(parent).map_err(|_| "Transcription storage was redirected.")?;
        let temp = tempfile::Builder::new()
            .prefix(".asr-install-")
            .tempdir_in(parent)
            .map_err(|_| "Could not stage the transcription pack.")?;
        verify(&source, Some((temp.path(), temp.path())), &work.cancel).map_err(|_| {
            if work.cancel.load(Ordering::Acquire) {
                CANCELLED
            } else {
                "This folder failed the pinned transcription pack verification."
            }
        })?;
        if work.cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        fs::rename(temp.path(), dest)
            .map_err(|_| "Could not publish the verified transcription pack.")?;
        Ok(true)
    })
    .await
    .map_err(|_| "The transcription pack check stopped.")?
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Segment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Transcript {
    source: String,
    segments: Vec<Segment>,
    untimed: Vec<long_form::Untimed>,
    contested_boundaries: usize,
    timeline_offset_ms: Option<u64>,
    timeline_basis: Option<String>,
    engine: String,
    engine_path: String,
}

#[derive(Deserialize)]
struct EngineResult {
    segment_timestamps: Vec<f64>,
    segment_durations: Vec<f64>,
    segment_texts: Vec<String>,
}

#[cfg(test)]
fn recognize(
    pack: &Path,
    wav: &Path,
    root: &Path,
    duration_ms: u64,
    cancel: &AtomicBool,
) -> Result<Vec<Segment>, String> {
    let broker = worker::Broker::voice(root)?;
    let mut parsed = None;
    let wavs = [wav.to_owned()];
    broker.execute_asr(&Request { pack, wavs: &wavs }, cancel, |line| {
        if line.starts_with('{') && line.len() <= 64 * 1024 {
            parsed = serde_json::from_str::<EngineResult>(line).ok();
        }
    })?;
    decode_segments(
        parsed.ok_or("The engine returned no timestamped speech.")?,
        duration_ms,
    )
}

fn decode_segments(result: EngineResult, duration_ms: u64) -> Result<Vec<Segment>, String> {
    if result.segment_timestamps.len() != result.segment_durations.len()
        || result.segment_texts.len() != result.segment_timestamps.len()
        || result.segment_texts.len() > 100
    {
        return Err("The engine returned invalid speech segments.".into());
    }
    let mut segments = Vec::new();
    let mut last_end = 0;
    for ((start, duration), text) in result
        .segment_timestamps
        .into_iter()
        .zip(result.segment_durations)
        .zip(result.segment_texts)
    {
        let text = text.trim().to_owned();
        if text.is_empty() {
            continue;
        }
        if !start.is_finite()
            || !duration.is_finite()
            || start < 0.0
            || duration <= 0.0
            || start > 30.0
            || duration > 30.0
            || text.len() > 512
        {
            return Err("The engine returned invalid caption data.".into());
        }
        let start_ms = ((start * 1000.0).round() as u64).max(last_end);
        let end_ms = (((start + duration) * 1000.0).round() as u64).min(duration_ms);
        if start_ms >= end_ms {
            return Err("A recognized segment falls outside the source range.".into());
        }
        last_end = end_ms;
        segments.push(Segment {
            start_ms,
            end_ms,
            text,
        });
    }
    Ok(segments)
}

#[tauri::command]
pub(crate) async fn studio_transcribe_file(
    window: WebviewWindow,
    operation_id: u32,
) -> Result<Option<Transcript>, String> {
    let chooser = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose a local audio or video file to transcribe")
        .add_filter(
            "Media",
            &[
                "wav", "mp3", "m4a", "aac", "ogg", "opus", "flac", "mp4", "mkv", "mov", "webm",
            ],
        );
    let Some(path) = choose(chooser, false).await? else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let app = window.state::<AppState>();
        let work = studio.begin(&app, Some(operation_id))?;
        let source = media::local_file(&path)?;
        let identity =
            super::FileIdentity::read(&source).map_err(|_| "The original media is unavailable.")?;
        let name = source
            .file_name()
            .ok_or("Media name is unavailable.")?
            .to_string_lossy()
            .into_owned();
        if !super::audio::is_audio(&source)
            && !source
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    media::EXTENSIONS
                        .iter()
                        .any(|allowed| allowed.eq_ignore_ascii_case(ext))
                })
        {
            return Err("Choose a supported local audio or video file.".into());
        }
        let root = root(&studio);
        if !pack(&studio).exists() && crate::tooling::resolve_engine_tool("whisper").is_none() {
            return Err("Install and verify the local transcription pack first, or set a local whisper-cli.exe path in Settings > Tools.".into());
        }
        let _root = worker::directory_lock(&root)
            .map_err(|_| "The transcription folder is unavailable.")?;
        let temp = tempfile::Builder::new()
            .prefix(".asr-source-")
            .tempdir_in(&root)
            .map_err(|_| "Could not stage transcription audio.")?;
        let wav = temp.path().join("source.wav");
        let input = format!("file:{}", source.display());
        let output = format!("file:{}", wav.display());
        let args = [
            "-nostdin",
            "-n",
            "-v",
            "error",
            "-xerror",
            "-protocol_whitelist",
            "file",
            "-format_whitelist",
            "mov,matroska,webm,avi,mpegts,wav,mp3,flac,aac,ogg",
            "-i",
            &input,
            "-map",
            "0:a:0",
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-c:a",
            "pcm_s16le",
            "-fflags",
            "+bitexact",
            "-flags:a",
            "+bitexact",
            "-map_metadata",
            "-1",
            "-t",
            "3600.010",
            "-f",
            "wav",
            &output,
        ]
        .map(str::to_owned);
        let tools = crate::engine::Tools::detect()?;
        run_worker(
            &tools.ffmpeg_path(),
            &args,
            Some(&wav),
            &work.cancel,
            Some(Duration::from_secs(600)),
            |_| {},
        )?;
        if super::FileIdentity::read(&source).ok().as_ref() != Some(&identity) {
            return Err("The original media changed while preparing recognition audio.".into());
        }
        finish_recognition(
            &window,
            &studio,
            &wav,
            temp.path(),
            &work.cancel,
            operation_id,
            name,
            None,
            None,
        )
        .map(Some)
    })
    .await
    .map_err(|_| "The local speech recognition worker stopped.")?
}

fn parse_whisper_cpp_json(body: &str, duration_ms: u64) -> Result<Vec<Segment>, String> {
    let value: serde_json::Value = serde_json::from_str(body)
        .map_err(|_| "Local Whisper returned invalid JSON.".to_string())?;
    let items = value
        .get("transcription")
        .and_then(serde_json::Value::as_array)
        .ok_or("Local Whisper returned no transcript segments.")?;
    let mut segments = Vec::new();
    for item in items {
        let text = item.get("text").and_then(serde_json::Value::as_str).unwrap_or("").trim();
        if text.is_empty() {
            continue;
        }
        let offsets = item.get("offsets");
        let from = offsets.and_then(|value| value.get("from")).and_then(serde_json::Value::as_u64);
        let to = offsets.and_then(|value| value.get("to")).and_then(serde_json::Value::as_u64);
        let (start_ms, end_ms) = match (from, to) {
            (Some(start), Some(end)) => (start, end),
            _ => {
                let parse_stamp = |key: &str| -> Option<u64> {
                    let raw = item.get("timestamps")?.get(key)?.as_str()?;
                    let mut parts = raw.split([':', ',', '.']);
                    let h: u64 = parts.next()?.parse().ok()?;
                    let m: u64 = parts.next()?.parse().ok()?;
                    let s: u64 = parts.next()?.parse().ok()?;
                    let ms: u64 = parts.next().unwrap_or("0").parse().unwrap_or(0);
                    Some((h * 3600 + m * 60 + s) * 1000 + ms)
                };
                match (parse_stamp("from"), parse_stamp("to")) {
                    (Some(start), Some(end)) => (start, end),
                    _ => continue,
                }
            }
        };
        if end_ms <= start_ms {
            continue;
        }
        let (start_ms, end_ms) = if duration_ms > 0 {
            (start_ms.min(duration_ms), end_ms.min(duration_ms))
        } else {
            (start_ms, end_ms)
        };
        if end_ms <= start_ms {
            continue;
        }
        let text: String = text.chars().take(500).collect();
        segments.push(Segment { start_ms, end_ms, text });
        if segments.len() >= 500 {
            break;
        }
    }
    if segments.is_empty() {
        return Err("Local Whisper found no timestamped speech in this input.".into());
    }
    Ok(segments)
}

fn recognize_local_whisper(
    wav: &Path,
    scratch: &Path,
    cancel: &AtomicBool,
) -> Result<(Vec<Segment>, String, String), String> {
    let binary = crate::tooling::resolve_engine_tool("whisper")
        .ok_or("No local Whisper binary was found.")?;
    let model = crate::tooling::whisper_model_for(&binary).ok_or_else(|| {
        format!(
            "Local Whisper was found at {} but no ggml model file was found beside it. Next step: place a ggml-*.bin model beside whisper-cli.exe.",
            binary.display()
        )
    })?;
    let prefix = scratch.join("xen-whisper-result");
    let args: Vec<String> = [
        "-m".to_string(),
        model.to_string_lossy().into_owned(),
        "-f".to_string(),
        wav.to_string_lossy().into_owned(),
        "-l".to_string(),
        "auto".to_string(),
        "-oj".to_string(),
        "-of".to_string(),
        prefix.to_string_lossy().into_owned(),
    ]
    .into_iter()
    .collect();
    crate::process::run(&binary, &args, cancel, Some(Duration::from_secs(600)), |_| {})
        .map_err(|error| format!("Local Whisper could not finish. {error}"))?;
    let json_path = scratch.join("xen-whisper-result.json");
    let body = fs::read_to_string(&json_path)
        .map_err(|_| "Local Whisper did not write a transcript result file.".to_string())?;
    let duration_ms = long_form::pcm(wav)
        .map(|(_, samples)| samples * 1000 / 16000)
        .unwrap_or(0);
    let segments = parse_whisper_cpp_json(&body, duration_ms)?;
    let engine = "Local Whisper (whisper-cli)".to_string();
    Ok((segments, engine, binary.to_string_lossy().into_owned()))
}

/// Run bundled tiny.en; this stays the default path.
fn bundled_recognition(
    window: &WebviewWindow,
    studio: &Studio,
    wav: &Path,
    scratch: &Path,
    cancel: &AtomicBool,
    operation_id: u32,
) -> Result<long_form::Recognition, String> {
    long_form::recognize(
        &pack(studio),
        wav,
        &root(studio),
        scratch,
        cancel,
        |done, total| {
            let _ = window.emit("studio-transcription-progress", (operation_id, done, total));
        },
    )
}

fn finish_recognition(
    window: &WebviewWindow,
    studio: &Studio,
    wav: &Path,
    scratch: &Path,
    cancel: &AtomicBool,
    operation_id: u32,
    source: String,
    timeline_offset_ms: Option<u64>,
    timeline_basis: Option<String>,
) -> Result<Transcript, String> {
    let bundled = if pack(studio).exists() {
        Some(bundled_recognition(window, studio, wav, scratch, cancel, operation_id))
    } else {
        None
    };
    let bundled_ok = match &bundled {
        Some(Ok(recognition)) => !recognition.segments.is_empty() || !recognition.untimed.is_empty(),
        _ => false,
    };
    if bundled_ok {
        let recognition = bundled.expect("checked").expect("checked");
        return Ok(Transcript {
            source,
            segments: recognition.segments,
            untimed: recognition.untimed,
            contested_boundaries: recognition.contested_boundaries,
            timeline_offset_ms,
            timeline_basis,
            engine: "Bundled Whisper tiny.en (sherpa-onnx)".into(),
            engine_path: pack(studio).to_string_lossy().into_owned(),
        });
    }
    // Bundled tiny.en is the default. When its pack is missing, it fails, or it
    // finds no speech, use a local Whisper binary if one is present.
    if crate::tooling::resolve_engine_tool("whisper").is_some() {
        let (segments, engine, engine_path) = recognize_local_whisper(wav, scratch, cancel)?;
        return Ok(Transcript {
            source,
            segments,
            untimed: Vec::new(),
            contested_boundaries: 0,
            timeline_offset_ms,
            timeline_basis,
            engine,
            engine_path,
        });
    }
    match bundled {
        Some(Ok(_)) => Err("The engine found no timestamped speech in this input.".into()),
        Some(Err(error)) => Err(error),
        None => Err("The local transcription pack is not installed, and no local Whisper binary was found. Next step: install the transcription pack or set a whisper-cli.exe path in Settings > Tools.".into()),
    }
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ProductionInput {
    SelectedClip,
    OriginalAudio,
    Narration,
    ProductionMix,
}

#[tauri::command]
pub(crate) async fn studio_transcribe_production(
    window: WebviewWindow,
    operation_id: u32,
    source: ProductionInput,
) -> Result<Transcript, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let studio = window.state::<Studio>();
        let app = window.state::<AppState>();
        let work = studio.begin(&app, Some(operation_id))?;
        if !pack(&studio).exists() {
            return Err("Install and verify the local transcription pack first.".into());
        }
        let (plan, offset, name, basis) = {
            let session = studio.session()?;
            let project = session
                .project
                .as_ref()
                .ok_or("Open a Studio project first.")?;
            let mut offset = 0;
            let mix = project.audio.clone().unwrap_or_default();
            let mut cards = session.composition()?;
            let mut clips = Vec::new();
            for clip in &project.clips {
                if source == ProductionInput::SelectedClip
                    && session.clip().is_none_or(|selected| selected.id != clip.id)
                {
                    offset += media::composition::video_frames(clip.trim);
                    continue;
                }
                let asset = session
                    .asset_for(clip)
                    .ok_or_else(|| format!("Locate {} before transcribing.", clip.source_name))?;
                clips.push((asset.clone(), clip.trim));
                if source == ProductionInput::SelectedClip {
                    break;
                }
            }
            let (mix, name) = match source {
                ProductionInput::SelectedClip => {
                    offset += cards.intro.as_ref().map_or(0, |(_, card)| card.frames());
                    cards = Default::default();
                    (None, "Selected clip audio")
                }
                ProductionInput::OriginalAudio => {
                    let mut original = super::audio::Mix::default();
                    original.original.gain = mix.original_gain();
                    original.master_gain = mix.master_gain;
                    (Some(original), "Original production audio")
                }
                ProductionInput::Narration => {
                    let mut narration = mix;
                    let narration_solo = narration.tracks[0].solo;
                    if (narration.original.solo
                        || narration.tracks[1..].iter().any(|track| track.solo))
                        && !narration_solo
                    {
                        narration.tracks[0].mute = true;
                    }
                    narration.original.mute = true;
                    narration.original.solo = false;
                    narration
                        .clips
                        .retain(|clip| clip.placement.track == super::audio::Track::Narration);
                    for level in &mut narration.tracks[1..] {
                        level.solo = false;
                    }
                    (Some(narration), "Narration track")
                }
                ProductionInput::ProductionMix => (Some(mix), "Mixed production audio"),
            };
            let mix = mix
                .as_ref()
                .map(|mix| super::audio::sources_for(mix, &session.audio_assets))
                .transpose()?;
            (
                media::sequence_export::Sequence {
                    clips,
                    cards,
                    mix,
                    captions: None,
                    preset: Default::default(),
                    fades: Vec::new(),
                    logo: None,
                    redactions: Vec::new(),
                    crop: None,
                    reframe: None,
                    overlays: Vec::new(),
                },
                (offset as u64 * 1000 + 15) / 30,
                name.to_owned(),
                captions::transcription_basis(project)?,
            )
        };
        let root = root(&studio);
        let _root = worker::directory_lock(&root)
            .map_err(|_| "The transcription folder is unavailable.")?;
        let temp = tempfile::Builder::new()
            .prefix(".asr-source-")
            .tempdir_in(&root)
            .map_err(|_| "Could not stage production audio.")?;
        let wav = temp.path().join("production.wav");
        let _ = window.emit(
            "studio-transcription-progress",
            (operation_id, 0usize, 0usize),
        );
        let frames = plan.transcription_pcm(&wav, &work.cancel)?;
        let (_, samples) = long_form::pcm(&wav)?;
        if (samples * 30).abs_diff(frames as u64 * 16_000) > 30 {
            return Err("Prepared recognition audio does not match the edited timeline.".into());
        }
        finish_recognition(
            &window,
            &studio,
            &wav,
            temp.path(),
            &work.cancel,
            operation_id,
            name,
            Some(offset),
            Some(basis),
        )
    })
    .await
    .map_err(|_| "The production recognition worker stopped.")?
}

#[tauri::command]
pub(crate) fn studio_transcription_place(
    app: tauri::AppHandle,
    studio: tauri::State<'_, Studio>,
    offset_ms: u64,
    segments: Vec<Segment>,
    timeline_basis: Option<String>,
) -> Result<View, String> {
    let view = captions::place_transcript(&studio, offset_ms, segments.clone(), timeline_basis.as_deref())?;
    crate::studio_actions::record_transcript(&app, &segments);
    Ok(view)
}

#[cfg(test)]
#[test]
fn parses_local_whisper_json_segments() {
    let body = r#"{"transcription":[{"offsets":{"from":500,"to":1750},"text":" Hello there. "},{"offsets":{"from":1800,"to":2600},"text":"  "},{"timestamps":{"from":"00:00:03,000","to":"00:00:04,250"},"text":"Second line."}]}"#;
    let segments = parse_whisper_cpp_json(body, 5000).unwrap();
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].start_ms, 500);
    assert_eq!(segments[0].end_ms, 1750);
    assert_eq!(segments[0].text, "Hello there.");
    assert_eq!(segments[1].start_ms, 3000);
    assert_eq!(segments[1].end_ms, 4250);
    assert!(parse_whisper_cpp_json("{}", 5000).is_err());
}

#[cfg(test)]
#[test]
#[ignore = "requires the staged verified Whisper pack"]
fn native_studio_whisper_timestamps_in_appcontainer() {
    let root = tempfile::tempdir().unwrap();
    let folder = dunce::canonicalize(root.path()).unwrap();
    let _broker = worker::enable_in_fixture(&folder).unwrap();
    let files = dunce::canonicalize(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.toolchain/mission-025"),
    )
    .unwrap();
    let cancel = AtomicBool::new(false);
    let result = recognize(
        &files.join("optional-whisper-pack"),
        &files.join("benchmark-narration.wav"),
        &folder,
        16_112,
        &cancel,
    )
    .unwrap();
    assert!(result.len() >= 3 && result[0].start_ms < 1_000);
    assert!(result
        .iter()
        .any(|segment| segment.text.contains("studio window")));
    assert!(result.last().unwrap().end_ms < 16_113);
    println!(
        "{} native isolated Whisper segments, final end {} ms",
        result.len(),
        result.last().unwrap().end_ms
    );
}

#[cfg(test)]
#[test]
#[ignore = "transcribes only the hash-verified local Mission 025 reference subset"]
fn native_studio_transcribe_reference_collection() {
    use sha2::{Digest, Sha256};
    use std::io;
    let mission = dunce::canonicalize(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.toolchain/mission-025"),
    )
    .unwrap();
    let audit = dunce::canonicalize(std::env::var_os("XEN_025_REFERENCE_AUDIT").unwrap()).unwrap();
    assert_eq!(audit.parent(), Some(mission.as_path()));
    assert!(audit
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("voice-audit-"));
    let temp = tempfile::tempdir().unwrap();
    let working = dunce::canonicalize(temp.path()).unwrap();
    let _worker = worker::enable_in_fixture(&working).unwrap();
    let cancel = AtomicBool::new(false);
    let tools = crate::engine::Tools::detect().unwrap();
    let inventory: serde_json::Value =
        serde_json::from_slice(&fs::read(audit.join("inventory.json")).unwrap()).unwrap();
    let inspected: serde_json::Value =
        serde_json::from_slice(&fs::read(audit.join("technical-audit.json")).unwrap()).unwrap();
    let mut inputs = Vec::new();
    let mut rows = Vec::new();
    let mut media_ms = Vec::new();
    for record in inventory["entries"].as_array().unwrap() {
        let Some(safe_name) = record["staged"].as_str() else {
            continue;
        };
        let entry = record["entry"].as_u64().unwrap();
        assert_eq!(safe_name, format!("reference-{entry:03}.mp3"));
        if !inspected
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["entry"] == entry && item["completeDecode"] == true)
        {
            continue;
        }
        let source = audit.join("recordings").join(safe_name);
        let hash = format!("{:x}", Sha256::digest(fs::read(&source).unwrap()));
        assert_eq!(record["sha256"].as_str().unwrap(), hash);
        let wav = working.join(format!("reference-{entry:03}.wav"));
        let input = format!("file:{}", source.display());
        let output = format!("file:{}", wav.display());
        let args = [
            "-nostdin",
            "-n",
            "-v",
            "error",
            "-xerror",
            "-protocol_whitelist",
            "file",
            "-f",
            "mp3",
            "-i",
            &input,
            "-map",
            "0:a:0",
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-c:a",
            "pcm_s16le",
            "-fflags",
            "+bitexact",
            "-flags:a",
            "+bitexact",
            "-map_metadata",
            "-1",
            "-t",
            "28.010",
            "-f",
            "wav",
            &output,
        ]
        .map(str::to_owned);
        run_worker(
            &tools.ffmpeg_path(),
            &args,
            Some(&wav),
            &cancel,
            Some(Duration::from_secs(30)),
            |_| {},
        )
        .unwrap();
        let bytes = fs::read(&wav).unwrap();
        assert_eq!(&bytes[36..40], b"data");
        assert!((45..=896_044).contains(&bytes.len()));
        media_ms.push((bytes.len() as u64 - 44) / 32);
        inputs.push(wav);
        rows.push(serde_json::json!({
            "entry": entry, "audioSha256": hash, "languageModel": "English",
            "rights": "unverified", "review": "machine transcript, human review pending"
        }));
    }
    let mut lines = Vec::new();
    let broker = worker::Broker::voice(&working).unwrap();
    broker
        .execute_asr(
            &Request {
                pack: &mission.join("optional-whisper-pack"),
                wavs: &inputs,
            },
            &cancel,
            |line| {
                if line.starts_with('{') && line.len() <= 64 * 1024 {
                    lines.push(serde_json::from_str::<EngineResult>(line));
                }
            },
        )
        .unwrap();
    assert_eq!(rows.len(), 45);
    assert_eq!(rows.len(), lines.len());
    for (n, (result, row)) in lines.into_iter().zip(rows.iter_mut()).enumerate() {
        // The pinned CLI emits one stdout JSON result per input in argument order.
        let segments = result
            .map_err(io::Error::other)
            .ok()
            .and_then(|result| decode_segments(result, media_ms[n]).ok());
        if let Some(segments) = segments {
            row["segments"] = serde_json::to_value(segments).unwrap();
        } else {
            row["review"] = "segment validation failed, human review required".into();
        }
    }
    let mut output = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(audit.join("local-transcripts.json"))
        .unwrap();
    serde_json::to_writer_pretty(&mut output, &rows).unwrap();
    output.sync_all().unwrap();
    let timed = rows
        .iter()
        .filter(|item| {
            item["segments"]
                .as_array()
                .is_some_and(|segments| !segments.is_empty())
        })
        .count();
    assert!(timed > 0);
    println!(
        "{} verified source items submitted locally; {timed} produced usable timed segments",
        rows.len()
    );
}

#[cfg(test)]
pub(super) fn recognize_production_fixture(
    folder: &Path,
    wav: &Path,
    cancel: &AtomicBool,
) -> Result<Vec<Segment>, String> {
    let pack = dunce::canonicalize(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.toolchain/mission-025/optional-whisper-pack"),
    )
    .map_err(|error| error.to_string())?;
    let recognition = long_form::recognize(&pack, wav, folder, folder, cancel, |_, _| {})?;
    println!(
        "Production recognition review flags: {} overlaps, {} without usable timestamps",
        recognition.contested_boundaries,
        recognition.untimed.len()
    );
    Ok(recognition.segments)
}
