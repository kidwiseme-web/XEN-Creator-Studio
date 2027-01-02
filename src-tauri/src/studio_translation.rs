//! 0.15.0 translation and dubbing: pause plus voice-change speaker turns,
//! data-driven speaker grouping with uncertain and overlap flags, pitch plus
//! timbre Piper voice matching, timing fit and translated captions.

use super::{audio, run_worker, AppState, Project, Studio};
use crate::assistant::{self, ActionOutcome, TranslationBackend};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::AtomicBool,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;

const MAX_TEXT: usize = 512;
const MAX_TURNS: usize = 400;
const MAX_SPEAKERS: usize = 8;
const MAX_VOICES: usize = 24;
pub(crate) const SMALL_RATIO: f64 = 1.15;
pub(crate) const MAX_TEMPO: f64 = 1.6;
const TURN_RATE: u32 = 16_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DubSpeaker {
    pub id: String,
    pub label: String,
    pub pitch_hz: f64,
    pub rate_wps: f64,
    #[serde(default)]
    pub brightness_hz: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DubTurn {
    pub id: Uuid,
    pub speaker_id: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub pause_before_ms: u64,
    pub pause_after_ms: u64,
    pub energy_db: f64,
    pub pitch_hz: f64,
    pub words_per_second: f64,
    #[serde(default)]
    pub brightness_hz: f64,
    #[serde(default)]
    pub uncertain: bool,
    #[serde(default)]
    pub overlap: bool,
    pub source_text: String,
    pub translated_text: String,
    #[serde(default)]
    pub translation_state: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct VoiceChoice {
    pub speaker_id: String,
    pub speaker_label: String,
    pub speaker_pitch_hz: f64,
    pub speaker_rate_wps: f64,
    pub voice: String,
    pub voice_path: String,
    pub voice_pitch_hz: f64,
    pub voice_rate_wps: f64,
    #[serde(default)]
    pub speaker_brightness_hz: f64,
    #[serde(default)]
    pub voice_brightness_hz: f64,
    #[serde(default)]
    pub reused: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RatioBucket {
    pub label: String,
    pub turns: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TimingReport {
    pub turn_count: usize,
    pub worst_overflow_ms: u64,
    pub stretched_beyond_small: usize,
    pub small_ratio: f64,
    pub max_tempo: f64,
    pub ratios: Vec<f64>,
    pub buckets: Vec<RatioBucket>,
    pub clipped_turns: usize,
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub(crate) struct DubProject {
    pub target_language: String,
    pub source_note: String,
    pub speakers: Vec<DubSpeaker>,
    pub turns: Vec<DubTurn>,
    pub translator_provider: String,
    pub translator_engine: String,
    pub translator_model: String,
    pub voice_choices: Vec<VoiceChoice>,
    pub timing: Option<TimingReport>,
    pub dub_wav: String,
    pub dub_audio_clip_id: Option<Uuid>,
    pub captions_srt_path: String,
    pub captions_vtt_path: String,
    pub captions_srt: String,
    pub captions_vtt: String,
    pub captions_include_labels: bool,
    pub clipped_note: String,
}

impl DubProject {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.target_language.chars().count() > 40
            || self.turns.len() > MAX_TURNS
            || self.speakers.len() > MAX_SPEAKERS
        {
            return Err("The translation project data is too large.".into());
        }
        let ids: HashSet<&str> = self.speakers.iter().map(|item| item.id.as_str()).collect();
        if ids.len() != self.speakers.len() {
            return Err("The translation project has duplicate speakers.".into());
        }
        let mut turn_ids = HashSet::new();
        for turn in &self.turns {
            if turn.id.is_nil()
                || !turn_ids.insert(turn.id)
                || turn.end_ms <= turn.start_ms
                || turn.start_ms > 3_600_000
                || turn.source_text.len() > MAX_TEXT
                || turn.translated_text.len() > MAX_TEXT
                || !ids.contains(turn.speaker_id.as_str())
            {
                return Err("The translation project has an invalid turn.".into());
            }
        }
        if !self.dub_wav.is_empty() && self.dub_wav.chars().count() > 900 {
            return Err("The translation audio path is too long.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranslationProgress {
    pub operation_id: u32,
    pub phase: String,
    pub done: usize,
    pub total: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranslationView {
    pub target_language: String,
    pub source_note: String,
    pub speakers: Vec<DubSpeaker>,
    pub turns: Vec<DubTurn>,
    pub translator_provider: String,
    pub translator_engine: String,
    pub translator_model: String,
    pub translator_ready: bool,
    pub translator_now: String,
    pub piper_ready: bool,
    pub piper_path: String,
    pub piper_version: String,
    pub piper_voices: Vec<String>,
    pub piper_voice_count: usize,
    pub voice_choices: Vec<VoiceChoice>,
    pub timing: Option<TimingReport>,
    pub dub_wav: String,
    pub dub_wav_bytes: u64,
    pub dub_wav_seconds: f64,
    pub captions_srt_path: String,
    pub captions_vtt_path: String,
    pub captions_srt: String,
    pub captions_vtt: String,
    pub captions_include_labels: bool,
    pub captions_srt_bytes: u64,
    pub captions_vtt_bytes: u64,
    pub original_captions: usize,
    pub has_transcript: bool,
    pub project_folder: String,
    pub audio_track: String,
    pub audio_clip_id: Option<Uuid>,
    pub note: String,
}

fn now_ts() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

fn safe_slug(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 40 {
            break;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() { "project".into() } else { trimmed.to_string() }
}

pub(crate) fn language_code(language: &str) -> Option<&'static str> {
    let clean = language.trim().to_lowercase();
    let code = clean.split(|c: char| c == '-' || c == '_' || c == ' ').next().unwrap_or("");
    let table = [
        ("spanish", "es"), ("español", "es"), ("espanol", "es"), ("es", "es"),
        ("english", "en"), ("inglés", "en"), ("ingles", "en"), ("en", "en"),
        ("french", "fr"), ("français", "fr"), ("francais", "fr"), ("fr", "fr"),
        ("german", "de"), ("deutsch", "de"), ("de", "de"),
        ("italian", "it"), ("italiano", "it"), ("it", "it"),
        ("portuguese", "pt"), ("português", "pt"), ("portugues", "pt"), ("pt", "pt"),
        ("dutch", "nl"), ("nederlands", "nl"), ("nl", "nl"),
        ("russian", "ru"), ("ru", "ru"),
        ("chinese", "zh"), ("mandarin", "zh"), ("zh", "zh"),
        ("japanese", "ja"), ("ja", "ja"),
        ("korean", "ko"), ("ko", "ko"),
        ("polish", "pl"), ("pl", "pl"),
        ("turkish", "tr"), ("tr", "tr"),
        ("arabic", "ar"), ("ar", "ar"),
        ("hindi", "hi"), ("hi", "hi"),
        ("ukrainian", "uk"), ("uk", "uk"),
        ("czech", "cs"), ("cs", "cs"),
        ("swedish", "sv"), ("sv", "sv"),
        ("danish", "da"), ("da", "da"),
        ("norwegian", "no"), ("no", "no"),
        ("finnish", "fi"), ("fi", "fi"),
        ("greek", "el"), ("el", "el"),
        ("hebrew", "he"), ("he", "he"),
        ("romanian", "ro"), ("ro", "ro"),
        ("hungarian", "hu"), ("hu", "hu"),
        ("vietnamese", "vi"), ("vi", "vi"),
    ];
    table.iter().find(|(name, _)| *name == clean || *name == code).map(|(_, code)| *code)
}

fn language_label(language: &str) -> String {
    let trimmed = language.trim();
    if trimmed.is_empty() { "Spanish".into() } else { trimmed.chars().take(40).collect() }
}

fn clean_language(language: &str) -> Result<(String, &'static str), String> {
    let label = language_label(language);
    if label.chars().any(|ch| ch.is_control()) || label.chars().count() > 40 {
        return Err("Type a language name from 1 to 40 characters.".into());
    }
    let code = language_code(&label).ok_or_else(|| {
        format!(
            "XEN does not have a language code for \"{label}\". Next step: type the language name, for example Spanish, English, French or German. Nothing changed."
        )
    })?;
    Ok((label, code))
}

fn emit_progress(app: &AppHandle, operation_id: u32, phase: &str, done: usize, total: usize) {
    let _ = app.emit("studio-translation-progress", TranslationProgress {
        operation_id,
        phase: phase.into(),
        done,
        total,
    });
}

fn current_project(studio: &Studio) -> Result<Project, String> {
    studio
        .session()?
        .project
        .clone()
        .ok_or_else(|| "Open a Studio project with a video and transcript first. Nothing changed.".into())
}

fn project_folder(app: &AppHandle, studio: &Studio) -> Result<PathBuf, String> {
    let session = studio.session()?;
    let folder = session
        .location
        .as_ref()
        .and_then(|location| location.path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| {
            app.path()
                .app_local_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join("studio-translation-projects")
        });
    fs::create_dir_all(&folder).map_err(|_| "XEN could not open the project folder.".to_string())?;
    Ok(folder)
}

fn unique_output(folder: &Path, stem: &str, ext: &str) -> PathBuf {
    let base = format!("{}-{}", safe_slug(stem), safe_slug(ext));
    for index in 1..=999u32 {
        let name = if index == 1 {
            format!("{stem}.{ext}")
        } else {
            format!("{stem}-{index}.{ext}")
        };
        let path = folder.join(name);
        if !path.exists() {
            let _ = base;
            return path;
        }
    }
    folder.join(format!("{stem}-{}.{}", now_ts(), ext))
}

fn write_new(path: &Path, content: &[u8]) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|_| format!("Could not create {}. Choose another folder or remove the old file.", path.display()))?;
    file.write_all(content)
        .and_then(|_| file.sync_all())
        .map_err(|_| format!("Could not write {}. Check free disk space and folder permissions.", path.display()))
}

fn write_wav(path: &Path, samples: &[i16], rate: u32) -> Result<(), String> {
    let data_bytes = (samples.len() * 2) as u64;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_bytes) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_bytes as u32).to_le_bytes());
    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|_| format!("Could not create {}.", path.display()))?;
    file.write_all(&out).and_then(|_| file.sync_all()).map_err(|_| format!("Could not write {}.", path.display()))
}

fn wav_duration_ms(samples: usize, rate: u32) -> u64 {
    if rate == 0 { 0 } else { (samples as u64 * 1000) / rate as u64 }
}

fn pcm_i16(bytes: &[u8]) -> Vec<i16> {
    bytes.chunks_exact(2).map(|pair| i16::from_le_bytes([pair[0], pair[1]])).collect()
}

fn ffmpeg_decode(
    tools: &crate::engine::Tools,
    args: &[String],
    output: &Path,
    timeout: Duration,
) -> Result<(), String> {
    let cancel = AtomicBool::new(false);
    let lines = std::sync::Mutex::new(Vec::<String>::new());
    run_worker(&tools.ffmpeg_path(), args, Some(output), &cancel, Some(timeout), |line| {
        if let Ok(mut guard) = lines.lock() {
            if guard.len() < 8 && !line.trim().is_empty() {
                guard.push(line.trim().chars().take(300).collect());
            }
        }
    })?;
    if !output.is_file() || fs::metadata(output).map(|meta| meta.len()).unwrap_or(0) == 0 {
        let detail = lines.lock().ok().and_then(|guard| guard.last().cloned()).unwrap_or_default();
        return Err(if detail.is_empty() {
            "FFmpeg returned no audio for the translation step.".into()
        } else {
            format!("FFmpeg returned no audio for the translation step: {detail}")
        });
    }
    Ok(())
}

fn decode_to_pcm(
    tools: &crate::engine::Tools,
    input: &Path,
    rate: u32,
    work: &Path,
    name: &str,
) -> Result<Vec<i16>, String> {
    let out = work.join(format!("{name}.pcm"));
    let args = vec![
        "-nostdin".into(), "-v".into(), "error".into(), "-y".into(),
        "-i".into(), format!("file:{}", input.display()),
        "-vn".into(), "-ac".into(), "1".into(), "-ar".into(), rate.to_string(),
        "-f".into(), "s16le".into(), format!("file:{}", out.display()),
    ];
    ffmpeg_decode(tools, &args, &out, Duration::from_secs(120))?;
    let bytes = fs::read(&out).map_err(|_| "Could not read decoded audio.".to_string())?;
    Ok(pcm_i16(&bytes))
}

fn extract_timeline_pcm(
    studio: &Studio,
    project: &Project,
    work: &Path,
) -> Result<Vec<i16>, String> {
    let tools = crate::engine::Tools::detect()?;
    let session = studio.session()?;
    let mut pcm = Vec::new();
    let mut add_silence = |ms: u64, pcm: &mut Vec<i16>| {
        let samples = (ms * TURN_RATE as u64 / 1000) as usize;
        pcm.extend(std::iter::repeat_n(0i16, samples));
    };
    if let Some(card) = &project.intro {
        add_silence(card.frames() as u64 * 1000 / 30, &mut pcm);
    }
    for (index, clip) in project.clips.iter().enumerate() {
        let asset = session
            .asset_for(clip)
            .ok_or_else(|| format!("Locate {} before translating it.", clip.source_name))?;
        let start = clip.trim.start_us.max(0) as f64 / 1_000_000.0;
        let length = (clip.trim.end_us - clip.trim.start_us).max(1) as f64 / 1_000_000.0;
        let out = work.join(format!("clip-{index}.pcm"));
        let args = vec![
            "-nostdin".into(), "-v".into(), "error".into(), "-y".into(),
            "-ss".into(), format!("{start:.3}"), "-t".into(), format!("{length:.3}"),
            "-i".into(), format!("file:{}", asset.path.display()),
            "-vn".into(), "-ac".into(), "1".into(), "-ar".into(), TURN_RATE.to_string(),
            "-f".into(), "s16le".into(), format!("file:{}", out.display()),
        ];
        ffmpeg_decode(&tools, &args, &out, Duration::from_secs(300))?;
        let bytes = fs::read(&out).map_err(|_| "Could not read source audio for speaker analysis.".to_string())?;
        pcm.extend(pcm_i16(&bytes));
    }
    if let Some(card) = &project.outro {
        add_silence(card.frames() as u64 * 1000 / 30, &mut pcm);
    }
    if pcm.is_empty() {
        return Err("The project has no audio to analyze for speakers.".into());
    }
    Ok(pcm)
}

fn rms_db(samples: &[i16]) -> f64 {
    if samples.is_empty() { return -90.0; }
    let sum: f64 = samples.iter().map(|s| {
        let v = *s as f64 / 32768.0;
        v * v
    }).sum();
    let rms = (sum / samples.len() as f64).sqrt();
    if rms <= 1e-9 { -90.0 } else { 20.0 * rms.log10() }
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn median(mut values: Vec<f64>) -> f64 {
    if values.is_empty() { return 0.0; }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let mid = values.len() / 2;
    if values.len() % 2 == 0 { (values[mid - 1] + values[mid]) / 2.0 } else { values[mid] }
}

#[derive(Clone, Copy, Default)]
struct PitchDetail {
    pitch: f64,
    confidence: f64,
    dual_fraction: f64,
}

/// Pitch, autocorrelation confidence and the share of voiced frames with a
/// second strong pitch peak (an overlap cue). No model is used.
fn measure_pitch_detail(samples: &[i16], rate: u32) -> PitchDetail {
    let rate = rate as f64;
    let frame = ((rate * 0.040) as usize).max(160);
    let hop = ((rate * 0.020) as usize).max(80);
    let min_lag = ((rate / 400.0) as usize).max(2);
    let max_lag = ((rate / 60.0) as usize).max(min_lag + 1);
    if samples.len() < frame {
        return PitchDetail::default();
    }
    let mut values = Vec::new();
    let mut conf_sum = 0.0;
    let mut voiced = 0usize;
    let mut dual = 0usize;
    let mut offset = 0usize;
    while offset + frame <= samples.len() && values.len() < 4000 {
        let frame_samples = &samples[offset..offset + frame];
        let energy = rms_db(frame_samples);
        if energy > -45.0 {
            let mean = frame_samples.iter().map(|v| *v as f64).sum::<f64>() / frame as f64;
            let centered: Vec<f64> = frame_samples.iter().map(|v| *v as f64 - mean).collect();
            let energy0: f64 = centered.iter().map(|v| v * v).sum();
            if energy0 > 1.0 {
                let mut best_lag = 0usize;
                let mut best = 0.0f64;
                let mut second = 0.0f64;
                let upper = max_lag.min(frame / 2);
                let mut norms = Vec::with_capacity(upper.saturating_sub(min_lag) + 1);
                for lag in min_lag..=upper {
                    let mut num = 0.0;
                    let mut den = 0.0;
                    for index in 0..(frame - lag) {
                        num += centered[index] * centered[index + lag];
                        den += centered[index + lag] * centered[index + lag];
                    }
                    let norm = if den > 1.0 { num / (energy0 * den).sqrt() } else { 0.0 };
                    norms.push(norm);
                    if norm > best {
                        best = norm;
                        best_lag = lag;
                    }
                }
                if best > 0.32 && best_lag > 0 {
                    for (offset_lag, norm) in norms.iter().enumerate() {
                        let lag = min_lag + offset_lag;
                        let near = (best_lag as f64 * 0.55) as usize..=(best_lag as f64 * 1.45) as usize;
                        if near.contains(&lag) && lag.abs_diff(best_lag) >= (best_lag / 6).max(1) {
                            if *norm > second { second = *norm; }
                        }
                    }
                    voiced += 1;
                    conf_sum += best;
                    if best > 0.42 && second > 0.74 * best && second > 0.30 {
                        dual += 1;
                    }
                    let hz = rate / best_lag as f64;
                    if (60.0..=400.0).contains(&hz) {
                        values.push(hz);
                    }
                }
            }
        }
        offset += hop;
    }
    PitchDetail {
        pitch: median(values),
        confidence: if voiced > 0 { conf_sum / voiced as f64 } else { 0.0 },
        dual_fraction: if voiced > 0 { dual as f64 / voiced as f64 } else { 0.0 },
    }
}

/// Median F0 across voiced frames, measured by autocorrelation. No model is used.
fn measure_pitch_hz(samples: &[i16], rate: u32) -> f64 {
    measure_pitch_detail(samples, rate).pitch
}

/// Spectral centroid brightness from band energies (100 Hz to 3.8 kHz).
/// This second feature separates voices with similar pitch.
fn measure_brightness_hz(samples: &[i16], rate: u32) -> f64 {
    let rate = rate as f64;
    let frame = ((rate * 0.040) as usize).max(160);
    let hop = ((rate * 0.040) as usize).max(80);
    if samples.len() < frame {
        return 0.0;
    }
    let bands: Vec<f64> = (0..=18).map(|index| 100.0 + index as f64 * 200.0).filter(|hz| *hz < rate / 2.0).collect();
    if bands.is_empty() {
        return 0.0;
    }
    let mut sum_weighted = 0.0;
    let mut sum_power = 0.0;
    let mut offset = 0usize;
    let mut frames = 0usize;
    while offset + frame <= samples.len() && frames < 2000 {
        let body = &samples[offset..offset + frame];
        if rms_db(body) > -45.0 {
            for band in &bands {
                let step = 2.0 * std::f64::consts::PI * band / rate;
                let mut re = 0.0;
                let mut im = 0.0;
                for (index, sample) in body.iter().enumerate() {
                    let angle = step * index as f64;
                    let value = *sample as f64;
                    re += value * angle.cos();
                    im -= value * angle.sin();
                }
                let power = re * re + im * im;
                sum_weighted += band * power;
                sum_power += power;
            }
            frames += 1;
        }
        offset += hop;
    }
    if sum_power > 1.0 && frames > 0 { sum_weighted / sum_power } else { 0.0 }
}

fn slice_ms(pcm: &[i16], start_ms: u64, end_ms: u64, rate: u32) -> &[i16] {
    let start = ((start_ms as u128 * rate as u128) / 1000).min(pcm.len() as u128) as usize;
    let end = ((end_ms as u128 * rate as u128) / 1000).min(pcm.len() as u128) as usize;
    if end <= start { &[] } else { &pcm[start..end] }
}

fn word_count(text: &str) -> usize {
    text.split_whitespace().filter(|word| word.chars().any(|ch| ch.is_alphanumeric())).count()
}

#[derive(Clone, Copy, Default)]
struct VoiceFeature {
    pitch: f64,
    brightness: f64,
    energy: f64,
    confidence: f64,
    dual: f64,
}

fn voice_feature(pcm: &[i16], start_ms: u64, end_ms: u64) -> VoiceFeature {
    let body = slice_ms(pcm, start_ms, end_ms, TURN_RATE);
    if body.is_empty() {
        return VoiceFeature { energy: -90.0, ..Default::default() };
    }
    let detail = measure_pitch_detail(body, TURN_RATE);
    VoiceFeature {
        pitch: detail.pitch,
        brightness: measure_brightness_hz(body, TURN_RATE),
        energy: rms_db(body),
        confidence: detail.confidence,
        dual: detail.dual_fraction,
    }
}

fn change_score(left: &VoiceFeature, right: &VoiceFeature) -> f64 {
    let mut score = 0.0;
    if left.pitch > 0.0 && right.pitch > 0.0 {
        let semitones = (left.pitch / right.pitch).ln().abs() / std::f64::consts::LN_2;
        score += semitones / 0.16;
    } else if (left.pitch > 0.0) != (right.pitch > 0.0) {
        score += 0.8;
    }
    if left.brightness > 0.0 && right.brightness > 0.0 {
        score += ((left.brightness - right.brightness).abs() / (0.5 * (left.brightness + right.brightness) + 150.0)) / 0.28;
    }
    score += (left.energy - right.energy).abs() / 6.0 * 0.4;
    if left.energy < -48.0 || right.energy < -48.0 {
        score += 1.2;
    }
    score
}

fn split_cue_text(text: &str, spans: &[(u64, u64)]) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if spans.is_empty() {
        return Vec::new();
    }
    if words.is_empty() {
        return vec![String::new(); spans.len()];
    }
    if spans.len() == 1 || words.len() < spans.len() * 2 {
        return vec![text.trim().to_string()];
    }
    let total_start = spans[0].0;
    let total_end = spans[spans.len() - 1].1;
    let total = total_end.saturating_sub(total_start).max(1) as f64;
    let mut result = Vec::new();
    let mut cursor = 0usize;
    for (index, (_, end)) in spans.iter().enumerate() {
        let remaining = spans.len() - index - 1;
        let fraction = (*end - total_start) as f64 / total;
        let mut end_index = (words.len() as f64 * fraction).round() as usize;
        end_index = end_index.min(words.len().saturating_sub(remaining)).max(cursor);
        result.push(words[cursor..end_index].join(" "));
        cursor = end_index;
    }
    if cursor < words.len() {
        if let Some(last) = result.last_mut() {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(&words[cursor..].join(" "));
        }
    }
    result
}

/// Split one transcript cue when voice character changes inside continuous
/// speech or when the audio has an internal pause. Uses short windows and
/// compares smoothed left/right voice features so a single noisy window does
/// not create a boundary.
fn split_cue_audio(pcm: &[i16], start_ms: u64, end_ms: u64, text: &str) -> Vec<(u64, u64, String, VoiceFeature)> {
    let duration = end_ms.saturating_sub(start_ms);
    if duration <= 600 || word_count(text) < 3 {
        return vec![(start_ms, end_ms, text.to_string(), voice_feature(pcm, start_ms, end_ms))];
    }
    let win = 400u64;
    let hop = 200u64;
    let mut times = Vec::new();
    let mut features = Vec::new();
    let mut pos = start_ms;
    while pos + win <= end_ms {
        times.push(pos + win / 2);
        features.push(voice_feature(pcm, pos, pos + win));
        pos += hop;
    }
    if features.len() < 5 {
        return vec![(start_ms, end_ms, text.to_string(), voice_feature(pcm, start_ms, end_ms))];
    }
    let mut peaks: Vec<(usize, f64)> = Vec::new();
    for index in 2..features.len().saturating_sub(2) {
        let left = &features[index - 2..=index];
        let right = &features[index + 1..=index + 2.min(features.len() - index - 1)];
        let mean_pitch = |slice: &[VoiceFeature]| {
            let values: Vec<f64> = slice.iter().filter(|item| item.pitch > 0.0).map(|item| item.pitch).collect();
            if values.is_empty() { 0.0 } else { values.iter().sum::<f64>() / values.len() as f64 }
        };
        let mean_b = |slice: &[VoiceFeature]| {
            let values: Vec<f64> = slice.iter().filter(|item| item.brightness > 0.0).map(|item| item.brightness).collect();
            if values.is_empty() { 0.0 } else { values.iter().sum::<f64>() / values.len() as f64 }
        };
        let mean_e = |slice: &[VoiceFeature]| slice.iter().map(|item| item.energy).sum::<f64>() / slice.len() as f64;
        let lp = mean_pitch(left); let rp = mean_pitch(right);
        let lb = mean_b(left); let rb = mean_b(right);
        let le = mean_e(left); let re = mean_e(right);
        let (pitch_st, bright_rel) = if lp > 0.0 && rp > 0.0 {
            ((lp / rp).ln().abs() / std::f64::consts::LN_2, (lb - rb).abs() / (0.5 * (lb + rb) + 200.0))
        } else { (0.0, 0.0) };
        let energy_step = (le - re).abs();
        // Require a real voice-character change: pitch movement, or brightness
        // plus some pitch movement. Energy alone never splits a voice.
        let voice_change = pitch_st >= 0.18 || (pitch_st >= 0.08 && bright_rel >= 0.42);
        let silence_dip = features[index].energy < -44.0 && features[index - 1].energy > -38.0 && features[index + 1].energy > -38.0;
        if silence_dip {
            peaks.push((index, 3.0));
        } else if voice_change {
            let score = pitch_st / 0.20 + bright_rel / 0.38 + energy_step / 12.0 * 0.5;
            if score >= 1.45 {
                peaks.push((index, score));
            }
        }
    }
    peaks.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));
    let mut boundaries: Vec<u64> = Vec::new();
    for (index, _) in peaks {
        if boundaries.len() >= 5 { break; }
        let boundary = times[index];
        if boundary < start_ms + 700 || boundary + 700 > end_ms { continue; }
        if boundaries.iter().any(|value| value.abs_diff(boundary) < 700) { continue; }
        boundaries.push(boundary);
    }
    boundaries.sort_unstable();
    if boundaries.is_empty() {
        return vec![(start_ms, end_ms, text.to_string(), voice_feature(pcm, start_ms, end_ms))];
    }
    let mut spans: Vec<(u64, u64)> = Vec::new();
    let mut cursor = start_ms;
    for boundary in &boundaries {
        spans.push((cursor, *boundary));
        cursor = *boundary;
    }
    spans.push((cursor, end_ms));
    let texts = split_cue_text(text, &spans);
    if texts.len() == 1 {
        return vec![(start_ms, end_ms, text.to_string(), voice_feature(pcm, start_ms, end_ms))];
    }
    let mut result = Vec::new();
    for ((seg_start, seg_end), seg_text) in spans.into_iter().zip(texts.into_iter()) {
        if seg_text.trim().is_empty() { continue; }
        result.push((seg_start, seg_end, seg_text, voice_feature(pcm, seg_start, seg_end)));
    }
    if result.is_empty() {
        vec![(start_ms, end_ms, text.to_string(), voice_feature(pcm, start_ms, end_ms))]
    } else {
        result
    }
}

fn analyze_turns(project: &Project, pcm: &[i16], target_language: &str, code: &str) -> Result<(Vec<DubSpeaker>, Vec<DubTurn>), String> {
    let cues = project
        .captions
        .as_ref()
        .map(|track| track.cues.clone())
        .ok_or_else(|| "Make a transcript first: Studio > Transcription > Make transcript and place captions, then try translation. Nothing changed.".to_string())?;
    if cues.is_empty() {
        return Err("Make a transcript first: Studio > Transcription > Make transcript and place captions, then try translation. Nothing changed.".into());
    }
    if cues.len() > MAX_TURNS {
        return Err("This transcript has more than 400 turns. Split it or use a shorter clip first. Nothing changed.".into());
    }
    let duration_ms = wav_duration_ms(pcm.len(), TURN_RATE);
    struct RawTurn {
        start_ms: u64,
        end_ms: u64,
        energy_db: f64,
        pitch_hz: f64,
        brightness_hz: f64,
        confidence: f64,
        overlap: bool,
        wps: f64,
        text: String,
    }
    let mut raw: Vec<RawTurn> = Vec::new();
    for cue in cues.iter() {
        let start_ms = cue.start_ms.min(duration_ms);
        let end_ms = cue.end_ms.min(duration_ms);
        if end_ms <= start_ms { continue; }
        let body = slice_ms(pcm, start_ms, end_ms, TURN_RATE);
        if body.is_empty() { continue; }
        if rms_db(body) <= -60.0 { continue; }
        let text = cue.text.trim().chars().take(MAX_TEXT).collect::<String>();
        if text.is_empty() { continue; }
        for (seg_start, seg_end, seg_text, feat) in split_cue_audio(pcm, start_ms, end_ms, &text) {
            if seg_text.trim().is_empty() || seg_end <= seg_start { continue; }
            if raw.len() >= MAX_TURNS + 200 { break; }
            let seconds = (seg_end - seg_start) as f64 / 1000.0;
            let wps = if seconds > 0.0 { word_count(&seg_text) as f64 / seconds } else { 0.0 };
            raw.push(RawTurn {
                start_ms: seg_start,
                end_ms: seg_end,
                energy_db: feat.energy,
                pitch_hz: feat.pitch,
                brightness_hz: feat.brightness,
                confidence: feat.confidence,
                overlap: feat.dual >= 0.30 && (seg_end - seg_start) >= 400,
                wps,
                text: seg_text,
            });
        }
    }
    if raw.is_empty() {
        return Err("The transcript has no audible speech to analyze for speakers. Nothing changed.".into());
    }
    raw.sort_by_key(|item| item.start_ms);
    // Speaker grouping: fixed threshold rule on pitch, brightness and energy.
    // Weak matches become uncertain instead of being forced into a neighbour.
    struct Centroid { id: String, pitch: f64, brightness: f64, energy: f64, weight: f64 }
    const CREATE_SCORE: f64 = 0.95;
    const UNCERTAIN_SCORE: f64 = 0.65;
    let mut centroids: Vec<Centroid> = Vec::new();
    let mut assigned: Vec<String> = Vec::new();
    let mut uncertain_flags: Vec<bool> = Vec::new();
    for item in raw.iter() {
        let mut best: Option<(usize, f64)> = None;
        for (ci, centroid) in centroids.iter().enumerate() {
            let pitch_gap = if item.pitch_hz > 0.0 && centroid.pitch > 0.0 {
                (item.pitch_hz / centroid.pitch).ln().abs() / std::f64::consts::LN_2
            } else { 0.35 };
            let bright_gap = if item.brightness_hz > 0.0 && centroid.brightness > 0.0 {
                (item.brightness_hz - centroid.brightness).abs() / (0.5 * (item.brightness_hz + centroid.brightness) + 150.0)
            } else { 0.20 };
            let energy_gap = (item.energy_db - centroid.energy).abs() / 8.0;
            let score = pitch_gap * 2.2 + bright_gap * 1.4 + energy_gap * 0.35;
            if best.is_none_or(|(_, value)| score < value) { best = Some((ci, score)); }
        }
        let allow_new = !item.overlap && centroids.len() < MAX_SPEAKERS;
        let chosen = match best {
            Some((ci, score)) if score <= CREATE_SCORE || !allow_new => {
                if !item.overlap {
                    let centroid = &mut centroids[ci];
                    let weight = centroid.weight + 1.0;
                    if item.pitch_hz > 0.0 { centroid.pitch = (centroid.pitch * centroid.weight + item.pitch_hz) / weight; }
                    if item.brightness_hz > 0.0 { centroid.brightness = (centroid.brightness * centroid.weight + item.brightness_hz) / weight; }
                    centroid.energy = (centroid.energy * centroid.weight + item.energy_db) / weight;
                    centroid.weight = weight;
                }
                let uncertain = item.confidence < 0.28 || item.pitch_hz <= 0.0 || (item.end_ms - item.start_ms) < 300 || score > UNCERTAIN_SCORE;
                uncertain_flags.push(uncertain);
                ci
            }
            _ => {
                let ci = centroids.len();
                centroids.push(Centroid {
                    id: format!("S{}", ci + 1),
                    pitch: item.pitch_hz,
                    brightness: item.brightness_hz,
                    energy: item.energy_db,
                    weight: 1.0,
                });
                uncertain_flags.push(item.confidence < 0.32 || item.pitch_hz <= 0.0 || (item.end_ms - item.start_ms) < 350);
                ci
            }
        };
        assigned.push(centroids[chosen].id.clone());
    }
    let mut speaker_pitches: HashMap<String, Vec<f64>> = HashMap::new();
    let mut speaker_rates: HashMap<String, Vec<f64>> = HashMap::new();
    let mut speaker_brightness: HashMap<String, Vec<f64>> = HashMap::new();
    let mut speaker_order = Vec::new();
    for (index, item) in raw.iter().enumerate() {
        let id = assigned[index].clone();
        if !speaker_order.contains(&id) { speaker_order.push(id.clone()); }
        if item.pitch_hz > 0.0 { speaker_pitches.entry(id.clone()).or_default().push(item.pitch_hz); }
        if item.brightness_hz > 0.0 { speaker_brightness.entry(id.clone()).or_default().push(item.brightness_hz); }
        if !item.overlap { speaker_rates.entry(id).or_default().push(item.wps); }
    }
    let speakers: Vec<DubSpeaker> = speaker_order
        .iter()
        .map(|id| DubSpeaker {
            id: id.clone(),
            label: id.clone(),
            pitch_hz: round3(median(speaker_pitches.get(id).cloned().unwrap_or_default())),
            rate_wps: round3({
                let values = speaker_rates.get(id).cloned().unwrap_or_default();
                if values.is_empty() { 0.0 } else { values.iter().sum::<f64>() / values.len() as f64 }
            }),
            brightness_hz: round3(median(speaker_brightness.get(id).cloned().unwrap_or_default())),
        })
        .collect();
    let _ = (target_language, code);
    let mut turns = Vec::new();
    for (index, item) in raw.iter().enumerate() {
        let pause_before_ms = if index == 0 { item.start_ms } else { item.start_ms.saturating_sub(raw[index - 1].end_ms) };
        let next_start = raw.get(index + 1).map(|next| next.start_ms).unwrap_or(duration_ms);
        let pause_after_ms = next_start.saturating_sub(item.end_ms);
        turns.push(DubTurn {
            id: Uuid::new_v4(),
            speaker_id: assigned[index].clone(),
            start_ms: item.start_ms,
            end_ms: item.end_ms,
            pause_before_ms,
            pause_after_ms,
            energy_db: round3(item.energy_db),
            pitch_hz: round3(item.pitch_hz),
            words_per_second: round3(item.wps),
            brightness_hz: round3(item.brightness_hz),
            uncertain: uncertain_flags[index],
            overlap: item.overlap,
            source_text: item.text.clone(),
            translated_text: String::new(),
            translation_state: "none".into(),
        });
    }
    Ok((speakers, turns))
}

fn snapshot_translations(old: Option<&DubProject>, target: &str) -> HashMap<(u64, u64, String), (String, String)> {
    let mut map = HashMap::new();
    if let Some(old) = old {
        if old.target_language.eq_ignore_ascii_case(target) {
            for turn in &old.turns {
                if !turn.translated_text.trim().is_empty() {
                    map.insert(
                        (turn.start_ms, turn.end_ms, turn.source_text.clone()),
                        (turn.translated_text.clone(), turn.translation_state.clone()),
                    );
                }
            }
        }
    }
    map
}

fn translator_for(app: &AppHandle) -> Result<(Option<TranslationBackend>, crate::tooling::ToolsSnapshot), String> {
    let snapshot = crate::tooling::refresh(app)?;
    let backend = assistant::translation_backend(app, &snapshot);
    Ok((backend, snapshot))
}

fn analyze_inner(
    app: &AppHandle,
    studio: &Studio,
    target_language: &str,
    operation_id: u32,
) -> Result<TranslationView, String> {
    let (language, code) = clean_language(target_language)?;
    let previous = current_project(studio)?;
    emit_progress(app, operation_id, "Finding speakers from the transcript", 0, 1);
    let work = std::env::temp_dir().join(format!("xen-dub-analyze-{}", Uuid::new_v4()));
    fs::create_dir_all(&work).map_err(|_| "Could not create temporary audio storage.".to_string())?;
    let pcm_result = extract_timeline_pcm(studio, &previous, &work);
    let _ = fs::remove_dir_all(&work);
    let pcm = pcm_result?;
    let (mut speakers, mut turns) = analyze_turns(&previous, &pcm, &language, code)?;
    // Preserve custom speaker labels when ids still exist.
    if let Some(old) = previous.dub.as_ref() {
        for speaker in &mut speakers {
            if let Some(found) = old.speakers.iter().find(|item| item.id == speaker.id) {
                if !found.label.trim().is_empty() {
                    speaker.label = found.label.clone();
                }
            }
        }
    }
    let cache = snapshot_translations(previous.dub.as_ref(), &language);
    for turn in &mut turns {
        if let Some((text, state)) = cache.get(&(turn.start_ms, turn.end_ms, turn.source_text.clone())) {
            turn.translated_text = text.clone();
            turn.translation_state = if state == "translated" { "cached".into() } else { state.clone() };
        }
    }
    let mut dub = previous.dub.clone().unwrap_or_default();
    dub.target_language = language.clone();
    dub.source_note = "Speaker turns use pause plus voice-change features (pitch, brightness, energy) from the existing transcript. This is turn detection from voice change, not true diarization; overlap is flagged, not separated, and uncertain turns are marked.".into();
    dub.speakers = speakers;
    dub.turns = turns;
    if dub.turns.is_empty() {
        return Err("The transcript has no usable turns. Nothing changed.".into());
    }
    let (clip_id, _) = studio.action_translation_apply(app, None, dub.clone())?;
    let _ = clip_id;
    emit_progress(app, operation_id, "Speaker turns ready", 1, 1);
    build_view(app, studio)
}

fn backend_missing_line() -> String {
    "No translation model is available: save an OpenAI-compatible API key in Assistant settings, or start Ollama with an installed model, then try again. Nothing changed.".into()
}

fn piper_missing_line() -> String {
    "Piper is not installed, so XEN cannot make a dub. Next step: install Piper and set piper.exe in Settings > Tools, or choose Captions only. Nothing changed.".into()
}

fn piper_voices_dir_scan(binary: &Path) -> Vec<PathBuf> {
    let parent = binary.parent().unwrap_or(Path::new("."));
    let mut dirs = vec![parent.to_path_buf(), parent.join("piper-voices"), parent.join("voices")];
    if let Some(grand) = parent.parent() {
        dirs.push(grand.join("piper-voices"));
        dirs.push(grand.join("voices"));
    }
    dirs
}

fn installed_voices(binary: &Path, code: &str) -> Vec<(String, PathBuf)> {
    let mut rows: Vec<(String, PathBuf)> = Vec::new();
    let mut seen = HashSet::new();
    for dir in piper_voices_dir_scan(binary) {
        let Ok(entries) = fs::read_dir(&dir) else { continue; };
        let mut paths: Vec<PathBuf> = entries.filter_map(|entry| entry.ok().map(|item| item.path())).collect();
        paths.sort();
        for path in paths {
            if path.extension().and_then(|ext| ext.to_str()) != Some("onnx") { continue; }
            let stem = path.file_stem().and_then(|value| value.to_str()).unwrap_or("").to_string();
            if stem.is_empty() || stem.len() > 80 { continue; }
            let config = PathBuf::from(format!("{}.json", path.display()));
            if !config.is_file() { continue; }
            if !seen.insert(stem.to_lowercase()) { continue; }
            let mut matches = stem.to_lowercase().starts_with(&format!("{code}_"));
            if !matches {
                if let Ok(body) = fs::read_to_string(&config) {
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&body) {
                        if let Some(voice) = value.pointer("/espeak/voice").and_then(|item| item.as_str()) {
                            matches = voice.to_lowercase() == code || voice.to_lowercase().starts_with(&format!("{code}-"));
                        }
                    }
                }
            }
            if matches {
                rows.push((stem, path));
            }
            if rows.len() >= MAX_VOICES { break; }
        }
        if rows.len() >= MAX_VOICES { break; }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn probe_text(code: &str) -> &'static str {
    match code {
        "es" => "Hola, esta es una voz de prueba para medir la velocidad.",
        "en" => "Hello, this is a voice test for measuring speed.",
        "fr" => "Bonjour, ceci est une voix de test pour mesurer la vitesse.",
        "de" => "Hallo, dies ist eine Teststimme zur Messung der Geschwindigkeit.",
        "it" => "Ciao, questa è una voce di prova per misurare la velocità.",
        "pt" => "Olá, esta é uma voz de teste para medir a velocidade.",
        _ => "This is a voice test for measuring speed.",
    }
}

fn synthesize_piper(binary: &Path, model: &Path, text: &str, out: &Path) -> Result<(), String> {
    if text.trim().is_empty() { return Err("There is no translated text to speak for this turn.".into()); }
    let mut command = Command::new(binary);
    command
        .arg("--model").arg(model)
        .arg("--output_file").arg(out)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if let Some(parent) = binary.parent() { command.current_dir(parent); }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command.spawn().map_err(|error| format!("Piper could not start at {}. {error}", binary.display()))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
        let _ = stdin.write_all(b"\n");
    }
    let output = child.wait_with_output().map_err(|error| format!("Piper did not finish. {error}"))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        let line = detail.lines().rev().find(|line| !line.trim().is_empty()).unwrap_or("unknown error");
        return Err(format!("Piper could not speak this turn: {}.", line.chars().take(220).collect::<String>()));
    }
    if !out.is_file() || fs::metadata(out).map(|meta| meta.len()).unwrap_or(0) < 46 {
        return Err("Piper wrote no audio for this turn.".into());
    }
    Ok(())
}

fn voice_profile(
    tools: &crate::engine::Tools,
    binary: &Path,
    voice_name: &str,
    model: &Path,
    code: &str,
    work: &Path,
    index: usize,
) -> Result<(f64, f64, f64), String> {
    let wav = work.join(format!("probe-{index}-voice.wav"));
    synthesize_piper(binary, model, probe_text(code), &wav)?;
    let pcm = decode_to_pcm(tools, &wav, TURN_RATE, work, &format!("probe-{index}"))?;
    let duration_ms = wav_duration_ms(pcm.len(), TURN_RATE);
    if duration_ms == 0 {
        return Err(format!("The installed voice {voice_name} returned no audio."));
    }
    let pitch = measure_pitch_hz(&pcm, TURN_RATE);
    let rate = word_count(probe_text(code)) as f64 / (duration_ms as f64 / 1000.0);
    let brightness = measure_brightness_hz(&pcm, TURN_RATE);
    Ok((round3(pitch), round3(rate), round3(brightness)))
}

fn choose_voices(
    tools: &crate::engine::Tools,
    binary: &Path,
    language: &str,
    code: &str,
    speakers: &[DubSpeaker],
    work: &Path,
) -> Result<Vec<(VoiceChoice, PathBuf)>, String> {
    let voices = installed_voices(binary, code);
    if voices.is_empty() {
        return Err(format!(
            "Piper is installed, but no {language} voices are installed. Next step: put at least one {code}_*.onnx voice file with its .onnx.json beside piper.exe or in its piper-voices folder, or choose Captions only. Nothing changed."
        ));
    }
    let mut profiles = Vec::new();
    for (index, (name, path)) in voices.iter().enumerate() {
        match voice_profile(tools, binary, name, path, code, work, index) {
            Ok((pitch, rate, brightness)) => profiles.push((name.clone(), path.clone(), pitch, rate, brightness)),
            Err(error) => return Err(format!("{error} Nothing changed.")),
        }
    }
    const REUSE_PENALTY: f64 = 0.90;
    let mut used = HashSet::new();
    let mut choices = Vec::new();
    for speaker in speakers {
        let mut best: Option<(usize, f64)> = None;
        for (index, (_, _, pitch, rate, brightness)) in profiles.iter().enumerate() {
            let pitch_gap = if speaker.pitch_hz > 0.0 && *pitch > 0.0 {
                (speaker.pitch_hz - pitch).abs()
            } else { 80.0 };
            let bright_gap = if speaker.brightness_hz > 0.0 && *brightness > 0.0 {
                (speaker.brightness_hz - brightness).abs() / (0.5 * (speaker.brightness_hz + brightness) + 150.0)
            } else { 0.20 };
            let rate_gap = if speaker.rate_wps > 0.0 { (speaker.rate_wps - rate).abs() } else { 1.0 };
            let reuse = if used.contains(&index) { REUSE_PENALTY } else { 0.0 };
            let score = pitch_gap / 25.0 + bright_gap / 0.30 + rate_gap / 1.5 + reuse;
            if best.is_none_or(|(_, value)| score < value) { best = Some((index, score)); }
        }
        let Some((index, _)) = best else {
            return Err("Not enough different installed Piper voices for these speakers. Nothing changed.".into());
        };
        let reused = used.contains(&index);
        used.insert(index);
        let (name, path, pitch, rate, brightness) = profiles[index].clone();
        let pitch_gap = (speaker.pitch_hz - pitch).abs();
        let rate_gap = (speaker.rate_wps - rate).abs();
        let bright_gap = if speaker.brightness_hz > 0.0 && brightness > 0.0 {
            (speaker.brightness_hz - brightness).abs() / (0.5 * (speaker.brightness_hz + brightness) + 150.0)
        } else { 0.20 };
        let reason = if reused {
            format!(
                "Speaker {} median F0 {:.0} Hz, brightness {:.0} Hz and rate {:.2} words/s; every unused installed {} voice scored worse, so the lowest combined score reused {} (pitch gap {:.0} Hz, brightness gap {:.0}%, rate gap {:.2} w/s).",
                speaker.label, speaker.pitch_hz, speaker.brightness_hz, speaker.rate_wps, language, name, pitch_gap, bright_gap * 100.0, rate_gap
            )
        } else {
            format!(
                "Speaker {} median F0 {:.0} Hz, brightness {:.0} Hz and rate {:.2} words/s; nearest unused installed {} voice {} measured {:.0} Hz, brightness {:.0} Hz and {:.2} words/s (pitch gap {:.0} Hz, brightness gap {:.0}%, rate gap {:.2} w/s).",
                speaker.label, speaker.pitch_hz, speaker.brightness_hz, speaker.rate_wps, language, name, pitch, brightness, rate, pitch_gap, bright_gap * 100.0, rate_gap
            )
        };
        choices.push((VoiceChoice {
            speaker_id: speaker.id.clone(),
            speaker_label: speaker.label.clone(),
            speaker_pitch_hz: speaker.pitch_hz,
            speaker_rate_wps: speaker.rate_wps,
            speaker_brightness_hz: speaker.brightness_hz,
            voice: name,
            voice_path: path.to_string_lossy().into_owned(),
            voice_pitch_hz: pitch,
            voice_rate_wps: rate,
            voice_brightness_hz: brightness,
            reused,
            reason,
        }, path));
    }
    Ok(choices)
}

#[derive(Clone, Debug, Default)]
struct StretchStats {
    ratios: Vec<f64>,
    overflows: Vec<u64>,
}

fn stretch_ratio(original_ms: u64, window_ms: u64) -> f64 {
    if window_ms == 0 || original_ms <= window_ms { 1.0 } else { original_ms as f64 / window_ms as f64 }
}

fn timing_report(stats: &StretchStats, turn_count: usize) -> TimingReport {
    let beyond = stats.ratios.iter().filter(|ratio| **ratio > SMALL_RATIO).count();
    let worst = stats.overflows.iter().copied().max().unwrap_or(0);
    let clipped = stats.overflows.iter().filter(|value| **value > 0).count();
    let mut none = 0usize;
    let mut slight = 0usize;
    let mut moderate = 0usize;
    let mut strong = 0usize;
    for ratio in &stats.ratios {
        if *ratio <= 1.02 { none += 1; }
        else if *ratio <= 1.10 { slight += 1; }
        else if *ratio <= 1.25 { moderate += 1; }
        else { strong += 1; }
    }
    TimingReport {
        turn_count,
        worst_overflow_ms: worst,
        stretched_beyond_small: beyond,
        small_ratio: SMALL_RATIO,
        max_tempo: MAX_TEMPO,
        ratios: stats.ratios.iter().map(|value| (value * 1000.0).round() / 1000.0).collect(),
        buckets: vec![
            RatioBucket { label: "no stretch (1.00)".into(), turns: none },
            RatioBucket { label: "slight (1.02-1.10)".into(), turns: slight },
            RatioBucket { label: "moderate (1.10-1.25)".into(), turns: moderate },
            RatioBucket { label: "strong (over 1.25)".into(), turns: strong },
        ],
        clipped_turns: clipped,
        note: format!(
            "Each turn is placed at its original start. Turns longer than their window are sped up with FFmpeg atempo up to {MAX_TEMPO:.1}x; a turn that still cannot fit is trimmed at the window end so it never runs into the next speaker. Worst overflow is the largest trimmed remainder."
        ),
    }
}

fn build_captions(dub: &DubProject, include_labels: bool) -> (String, String) {
    let mut srt = String::new();
    let mut vtt = String::from("WEBVTT\n\n");
    let labels: HashMap<&str, &str> = dub.speakers.iter().map(|item| (item.id.as_str(), item.label.as_str())).collect();
    for (index, turn) in dub.turns.iter().enumerate() {
        let text = turn.translated_text.trim();
        if text.is_empty() { continue; }
        let body = if include_labels {
            let label = labels.get(turn.speaker_id.as_str()).copied().unwrap_or(turn.speaker_id.as_str());
            format!("{label}: {text}")
        } else { text.to_string() };
        srt.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            index + 1,
            srt_time(turn.start_ms),
            srt_time(turn.end_ms),
            body
        ));
        vtt.push_str(&format!(
            "{} --> {}\n{}\n\n",
            vtt_time(turn.start_ms),
            vtt_time(turn.end_ms),
            body
        ));
    }
    (srt, vtt)
}

fn srt_time(ms: u64) -> String {
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

fn vtt_time(ms: u64) -> String {
    format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

fn clean_translation(raw: &str) -> String {
    let mut text = raw.trim().to_string();
    for prefix in ["Translation:", "Translated text:", "Spanish:", "English:"] {
        if text.to_lowercase().starts_with(&prefix.to_lowercase()) {
            text = text[prefix.len()..].trim().to_string();
        }
    }
    if text.len() >= 2 && ((text.starts_with('"') && text.ends_with('"')) || (text.starts_with('\'') && text.ends_with('\''))) {
        text = text[1..text.len() - 1].trim().to_string();
    }
    text.chars().take(MAX_TEXT).collect::<String>()
}

fn translate_one(backend: &TranslationBackend, language: &str, previous: &str, current: &str, next: &str, speaker: &str) -> Result<String, String> {
    let prompt = format!(
        "Translate one subtitle turn into {language}. Use the neighbouring turns only as context. Do not merge turns, drop turns, add notes or add quotes. Keep the speaker's meaning and tone. Return only the translation of THIS turn.\n\nPrevious turn: {previous}\nThis turn ({speaker}): {current}\nNext turn: {next}"
    );
    let raw = match backend.kind.as_str() {
        "ollama" => {
            let client = reqwest::blocking::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .no_proxy()
                .timeout(Duration::from_secs(180))
                .build()
                .map_err(|_| "The local model client could not start.".to_string())?;
            let body = serde_json::json!({
                "model": backend.model,
                "stream": false,
                "options": { "temperature": 0.1 },
                "messages": [
                    { "role": "system", "content": "You are a careful subtitle translator. Return only the translated turn." },
                    { "role": "user", "content": prompt }
                ]
            });
            let response = client
                .post("http://127.0.0.1:11434/api/chat")
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(serde_json::to_vec(&body).map_err(|_| "The translation request could not be encoded.".to_string())?)
                .send()
                .map_err(|error| format!("Ollama could not be reached for translation. Open Ollama and try again. {error}"))?;
            if !response.status().is_success() {
                return Err(format!("Ollama returned HTTP {} for translation. Check that the model is running.", response.status().as_u16()));
            }
            let body = response.text().map_err(|_| "Ollama sent an unexpected translation reply.".to_string())?;
            let value: serde_json::Value = serde_json::from_str(&body).map_err(|_| "Ollama sent an unexpected translation reply.".to_string())?;
            if let Some(error) = value.get("error").and_then(|item| item.as_str()) {
                return Err(format!("Ollama returned an error: {}", error.chars().take(220).collect::<String>()));
            }
            value.pointer("/message/content").and_then(|item| item.as_str()).unwrap_or("").to_string()
        }
        _ => {
            let key = backend.key.as_deref().ok_or("The configured OpenAI-compatible endpoint has no saved key.")?;
            let client = reqwest::blocking::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(120))
                .build()
                .map_err(|_| "The translation endpoint client could not start.".to_string())?;
            let endpoint = format!("{}/chat/completions", backend.base_url.trim_end_matches('/'));
            let body = serde_json::json!({
                "model": backend.model,
                "temperature": 0.1,
                "messages": [
                    { "role": "system", "content": "You are a careful subtitle translator. Return only the translated turn." },
                    { "role": "user", "content": prompt }
                ]
            });
            let response = client
                .post(&endpoint)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", key.trim()))
                .body(serde_json::to_vec(&body).map_err(|_| "The translation request could not be encoded.".to_string())?)
                .send()
                .map_err(|error| format!("The translation endpoint could not be reached. {error}"))?;
            if !response.status().is_success() {
                return Err(format!("The translation endpoint returned HTTP {}. Check the API key, model and base URL.", response.status().as_u16()));
            }
            let body = response.text().map_err(|_| "The translation endpoint sent an unexpected reply.".to_string())?;
            let value: serde_json::Value = serde_json::from_str(&body).map_err(|_| "The translation endpoint sent an unexpected reply.".to_string())?;
            value.pointer("/choices/0/message/content").and_then(|item| item.as_str()).unwrap_or("").to_string()
        }
    };
    let cleaned = clean_translation(&raw);
    if cleaned.is_empty() {
        return Err("The translation model returned an empty turn. Nothing changed.".into());
    }
    Ok(cleaned)
}

fn translate_turns(
    app: &AppHandle,
    project: &Project,
    target_language: &str,
    operation_id: u32,
) -> Result<(Vec<DubTurn>, String, String, String, usize, usize), String> {
    let (language, _) = clean_language(target_language)?;
    let mut dub = project.dub.clone().ok_or_else(|| "Find speakers first: Studio > Translate & Dub > Find speakers. Nothing changed.".to_string())?;
    if dub.turns.is_empty() {
        return Err("Find speakers first: Studio > Translate & Dub > Find speakers. Nothing changed.".into());
    }
    let mut turns = dub.turns.clone();
    let need: Vec<usize> = turns.iter().enumerate().filter(|(_, turn)| turn.translated_text.trim().is_empty()).map(|(index, _)| index).collect();
    let (backend, _) = translator_for(app)?;
    let cached_count = turns.len() - need.len();
    let pending_count = need.len();
    if !need.is_empty() {
        let Some(ref backend) = backend else {
            return Err(backend_missing_line());
        };
        let labels: HashMap<&str, &str> = dub.speakers.iter().map(|item| (item.id.as_str(), item.label.as_str())).collect();
        let total = need.len();
        let mut done = 0usize;
        for index in need {
            let turn = &turns[index];
            let previous = turns.get(index.wrapping_sub(1)).map(|item| item.source_text.as_str()).unwrap_or("");
            let next = turns.get(index + 1).map(|item| item.source_text.as_str()).unwrap_or("");
            let label = labels.get(turn.speaker_id.as_str()).copied().unwrap_or(turn.speaker_id.as_str());
            emit_progress(app, operation_id, &format!("Translating turn {} of {} into {}", done + 1, total, language), done, total);
            let translated = translate_one(backend, &language, previous, &turn.source_text, next, label)?;
            let target = &mut turns[index];
            target.translated_text = translated;
            target.translation_state = "translated".into();
            done += 1;
        }
    }
    if pending_count == 0 {
        for turn in &mut turns {
            if !turn.translated_text.trim().is_empty() && turn.translation_state != "edited" {
                turn.translation_state = "cached".into();
            }
        }
    }
    let engine = backend.as_ref().map(|item| item.engine.clone()).unwrap_or_else(|| dub.translator_engine.clone());
    let provider = backend.as_ref().map(|item| item.provider.clone()).unwrap_or_else(|| dub.translator_provider.clone());
    let model = backend.as_ref().map(|item| item.model.clone()).unwrap_or_else(|| dub.translator_model.clone());
    dub.target_language = language.clone();
    dub.turns = turns.clone();
    dub.translator_provider = provider.clone();
    dub.translator_engine = engine.clone();
    dub.translator_model = model.clone();
    Ok((turns, provider, engine, model, cached_count, pending_count))
}

fn translate_inner(app: &AppHandle, studio: &Studio, target_language: &str, operation_id: u32) -> Result<TranslationView, String> {
    let (language, _) = clean_language(target_language)?;
    let project = current_project(studio)?;
    if project.dub.is_none() || project.dub.as_ref().is_some_and(|dub| dub.turns.is_empty()) {
        analyze_inner(app, studio, &language, operation_id)?;
    }
    let project = current_project(studio)?;
    let old = project.dub.clone().ok_or("Find speakers first. Nothing changed.")?;
    let mut work_project = project.clone();
    if let Some(dub) = work_project.dub.as_mut() {
        if !old.target_language.eq_ignore_ascii_case(&language) {
            for turn in &mut dub.turns {
                turn.translated_text.clear();
                turn.translation_state = "none".into();
            }
        }
    }
    let (turns, provider, engine, model, cached, _) = translate_turns(app, &work_project, &language, operation_id)?;
    let mut dub = old;
    dub.target_language = language;
    dub.turns = turns;
    dub.translator_provider = provider;
    dub.translator_engine = engine;
    dub.translator_model = model;
    let _ = cached;
    studio.action_translation_apply(app, None, dub)?;
    build_view(app, studio)
}

fn ensure_translation_ready(project: &Project) -> Result<DubProject, String> {
    let dub = project.dub.clone().ok_or_else(|| "Find speakers and translate first. Nothing changed.".to_string())?;
    if dub.turns.is_empty() {
        return Err("Find speakers first. Nothing changed.".into());
    }
    if dub.turns.iter().any(|turn| turn.translated_text.trim().is_empty()) {
        return Err("Translate every turn before dubbing. Nothing changed.".into());
    }
    Ok(dub)
}

fn captions_inner(
    app: &AppHandle,
    studio: &Studio,
    include_labels: bool,
    operation_id: u32,
) -> Result<TranslationView, String> {
    let project = current_project(studio)?;
    let mut dub = ensure_translation_ready(&project)?;
    emit_progress(app, operation_id, "Writing translated SRT and VTT captions", 0, 1);
    let folder = project_folder(app, studio)?;
    let stem = format!("{}", safe_slug(&project_name(&project)));
    let language = safe_slug(&dub.target_language);
    let (srt, vtt) = build_captions(&dub, include_labels);
    let srt_path = unique_output(&folder, &format!("{stem}-{language}"), "srt");
    let vtt_path = unique_output(&folder, &format!("{stem}-{language}"), "vtt");
    write_new(&srt_path, srt.as_bytes())?;
    write_new(&vtt_path, vtt.as_bytes())?;
    dub.captions_srt_path = srt_path.to_string_lossy().into_owned();
    dub.captions_vtt_path = vtt_path.to_string_lossy().into_owned();
    dub.captions_srt = srt;
    dub.captions_vtt = vtt;
    dub.captions_include_labels = include_labels;
    studio.action_translation_apply(app, None, dub)?;
    emit_progress(app, operation_id, "Captions ready", 1, 1);
    build_view(app, studio)
}

fn project_name(project: &Project) -> String {
    project
        .clips
        .first()
        .map(|clip| Path::new(&clip.source_name).file_stem().and_then(|value| value.to_str()).unwrap_or("project").to_string())
        .unwrap_or_else(|| "project".into())
}

fn dub_inner(
    app: &AppHandle,
    studio: &Studio,
    include_labels: bool,
    operation_id: u32,
) -> Result<TranslationView, String> {
    let project = current_project(studio)?;
    let mut dub = ensure_translation_ready(&project)?;
    let snapshot = crate::tooling::refresh(app)?;
    let piper = snapshot.tool("piper").filter(|tool| tool.found).map(|tool| tool.path.clone()).ok_or_else(piper_missing_line)?;
    let binary = PathBuf::from(&piper);
    let (language, code) = clean_language(&dub.target_language)?;
    let work = std::env::temp_dir().join(format!("xen-dub-{}", Uuid::new_v4()));
    fs::create_dir_all(&work).map_err(|_| "Could not create temporary dub storage.".to_string())?;
    let outcome = (|| -> Result<(DubProject, PathBuf, Vec<String>), String> {
        let tools = crate::engine::Tools::detect()?;
        emit_progress(app, operation_id, "Matching installed Piper voices by measured pitch", 0, dub.speakers.len().max(1));
        let choices = choose_voices(&tools, &binary, &language, code, &dub.speakers, &work)?;
        let voice_map: HashMap<String, (String, PathBuf)> = choices
            .iter()
            .map(|(choice, path)| (choice.speaker_id.clone(), (choice.voice.clone(), path.clone())))
            .collect();
        dub.voice_choices = choices.into_iter().map(|(choice, _)| choice).collect();
        // Synthesize and fit every turn.
        let mut total_samples = {
            let pcm_len = {
                let temp = work.join("duration");
                let _ = temp;
                0usize
            };
            let _ = pcm_len;
            audio::program_samples(&project) as usize
        };
        if total_samples == 0 {
            let duration_ms = project.clips.iter().map(|clip| ((clip.trim.end_us - clip.trim.start_us).max(0) as u64) / 1000).sum::<u64>();
            total_samples = (duration_ms * audio::RATE / 1000) as usize;
        }
        let mut timeline = vec![0i16; total_samples];
        let mut stats = StretchStats::default();
        let total = dub.turns.len();
        for (index, turn) in dub.turns.iter_mut().enumerate() {
            let (_, model_path) = voice_map
                .get(&turn.speaker_id)
                .ok_or("A speaker has no matched Piper voice. Nothing changed.")?;
            emit_progress(app, operation_id, &format!("Synthesizing turn {} of {}", index + 1, total), index, total);
            let raw_wav = work.join(format!("turn-{index}-raw.wav"));
            synthesize_piper(&binary, model_path, &turn.translated_text, &raw_wav)?;
            let raw_pcm = decode_to_pcm(&tools, &raw_wav, audio::RATE as u32, &work, &format!("turn-{index}-raw"))?;
            let original_ms = wav_duration_ms(raw_pcm.len(), audio::RATE as u32);
            let window_ms = turn.end_ms.saturating_sub(turn.start_ms).max(1);
            let ratio = stretch_ratio(original_ms, window_ms);
            stats.ratios.push(ratio);
            let mut fitted = raw_pcm;
            if ratio > 1.02 {
                let tempo = ratio.min(MAX_TEMPO);
                let pcm_path = work.join(format!("turn-{index}-fit.pcm"));
                let filter = format!("atempo={tempo:.6}");
                let args = vec![
                    "-nostdin".into(), "-v".into(), "error".into(), "-y".into(),
                    "-i".into(), format!("file:{}", raw_wav.display()),
                    "-filter:a".into(), filter,
                    "-ac".into(), "1".into(), "-ar".into(), audio::RATE.to_string(),
                    "-f".into(), "s16le".into(), format!("file:{}", pcm_path.display()),
                ];
                ffmpeg_decode(&tools, &args, &pcm_path, Duration::from_secs(120))?;
                let bytes = fs::read(&pcm_path).map_err(|_| "Could not read the stretched dub turn.".to_string())?;
                fitted = pcm_i16(&bytes);
            }
            let fitted_ms = wav_duration_ms(fitted.len(), audio::RATE as u32);
            let overflow = fitted_ms.saturating_sub(window_ms);
            stats.overflows.push(overflow);
            let start_sample = ((turn.start_ms as u128 * audio::RATE as u128) / 1000) as usize;
            let window_samples = ((window_ms as u128 * audio::RATE as u128) / 1000) as usize;
            let take = fitted.len().min(window_samples);
            if start_sample < timeline.len() && take > 0 {
                let end = (start_sample + take).min(timeline.len());
                let count = end.saturating_sub(start_sample);
                for offset in 0..count {
                    let value = timeline[start_sample + offset] as i32 + fitted[offset] as i32;
                    timeline[start_sample + offset] = value.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
                }
            }
            if overflow > 0 {
                turn.translation_state = "translated".into();
            }
        }
        emit_progress(app, operation_id, "Writing the dubbed audio track", total, total);
        let report = timing_report(&stats, total);
        let folder = project_folder(app, studio)?;
        let stem = safe_slug(&project_name(&project));
        let wav_path = unique_output(&folder, &format!("{stem}-{}-dub", safe_slug(&dub.target_language)), "wav");
        write_wav(&wav_path, &timeline, audio::RATE as u32)?;
        let dub_seconds = timeline.len() as f64 / audio::RATE as f64;
        let _ = dub_seconds;
        let (srt, vtt) = build_captions(&dub, include_labels);
        let srt_path = unique_output(&folder, &format!("{stem}-{}", safe_slug(&dub.target_language)), "srt");
        let vtt_path = unique_output(&folder, &format!("{stem}-{}", safe_slug(&dub.target_language)), "vtt");
        write_new(&srt_path, srt.as_bytes())?;
        write_new(&vtt_path, vtt.as_bytes())?;
        dub.timing = Some(report);
        dub.dub_wav = wav_path.to_string_lossy().into_owned();
        dub.captions_srt_path = srt_path.to_string_lossy().into_owned();
        dub.captions_vtt_path = vtt_path.to_string_lossy().into_owned();
        dub.captions_srt = srt;
        dub.captions_vtt = vtt;
        dub.captions_include_labels = include_labels;
        dub.clipped_note = if dub.timing.as_ref().is_some_and(|timing| timing.worst_overflow_ms > 0) {
            "At least one turn still ran past its original window after stretching; its tail is trimmed at the turn end so it never overlaps the next speaker.".into()
        } else { String::new() };
        let files = vec![
            dub.dub_wav.clone(),
            dub.captions_srt_path.clone(),
            dub.captions_vtt_path.clone(),
        ];
        Ok((dub, wav_path, files))
    })();
    let _ = fs::remove_dir_all(&work);
    let (dub, wav_path, _files) = outcome?;
    let (clip_id, _) = studio.action_translation_apply(app, Some(&wav_path), dub.clone())?;
    let mut final_dub = dub;
    if let Some(id) = clip_id {
        final_dub.dub_audio_clip_id = Some(id);
        let _ = studio.action_translation_update_only(final_dub);
    }
    emit_progress(app, operation_id, "Dub and captions ready", 1, 1);
    build_view(app, studio)
}

fn build_view(app: &AppHandle, studio: &Studio) -> Result<TranslationView, String> {
    let project = current_project(studio)?;
    let snapshot = crate::tooling::cached(app).ok();
    let piper = snapshot.as_ref().and_then(|item| item.tool("piper"));
    let piper_ready = piper.is_some_and(|tool| tool.found);
    let piper_path = piper.map(|tool| tool.path.clone()).unwrap_or_default();
    let piper_version = piper.map(|tool| tool.version.clone()).unwrap_or_default();
    let backend = snapshot.as_ref().and_then(|item| assistant::translation_backend(app, item));
    let translator_now = backend.as_ref().map(|item| item.engine.clone()).unwrap_or_default();
    let dub = project.dub.clone().unwrap_or_default();
    let effective_language = if dub.target_language.trim().is_empty() { "Spanish".to_string() } else { dub.target_language.clone() };
    let voices = if piper_ready {
        language_code(&effective_language)
            .map(|code| installed_voices(Path::new(&piper_path), code).into_iter().map(|(name, _)| name).collect())
            .unwrap_or_default()
    } else { Vec::new() };
    let folder = project_folder(app, studio)?;
    let wav_path = if dub.dub_wav.is_empty() { PathBuf::new() } else { PathBuf::from(&dub.dub_wav) };
    let wav_bytes = if !wav_path.as_os_str().is_empty() { fs::metadata(&wav_path).map(|meta| meta.len()).unwrap_or(0) } else { 0 };
    let wav_seconds = if wav_bytes > 44 { (wav_bytes - 44) as f64 / (audio::RATE as f64 * 2.0) } else { 0.0 };
    let srt_bytes = if dub.captions_srt_path.is_empty() { 0 } else { fs::metadata(&dub.captions_srt_path).map(|meta| meta.len()).unwrap_or(0) };
    let vtt_bytes = if dub.captions_vtt_path.is_empty() { 0 } else { fs::metadata(&dub.captions_vtt_path).map(|meta| meta.len()).unwrap_or(0) };
    let original_captions = project.captions.as_ref().map(|track| track.cues.len()).unwrap_or(0);
    Ok(TranslationView {
        target_language: effective_language,
        source_note: if dub.source_note.is_empty() {
            "Speaker turns use pause plus voice-change features (pitch, brightness, energy) from the existing transcript. This is turn detection from voice change, not true diarization; overlap is flagged, not separated, and uncertain turns are marked.".into()
        } else { dub.source_note.clone() },
        speakers: dub.speakers.clone(),
        turns: dub.turns.clone(),
        translator_provider: dub.translator_provider.clone(),
        translator_engine: dub.translator_engine.clone(),
        translator_model: dub.translator_model.clone(),
        translator_ready: backend.is_some(),
        translator_now,
        piper_ready,
        piper_path,
        piper_version,
        piper_voice_count: voices.len(),
        piper_voices: voices,
        voice_choices: dub.voice_choices.clone(),
        timing: dub.timing.clone(),
        dub_wav: dub.dub_wav.clone(),
        dub_wav_bytes: wav_bytes,
        dub_wav_seconds: wav_seconds,
        captions_srt_path: dub.captions_srt_path.clone(),
        captions_vtt_path: dub.captions_vtt_path.clone(),
        captions_srt: dub.captions_srt.clone(),
        captions_vtt: dub.captions_vtt.clone(),
        captions_include_labels: dub.captions_include_labels,
        captions_srt_bytes: srt_bytes,
        captions_vtt_bytes: vtt_bytes,
        original_captions,
        has_transcript: original_captions > 0,
        project_folder: folder.to_string_lossy().into_owned(),
        audio_track: "Narration (dub)".into(),
        audio_clip_id: dub.dub_audio_clip_id,
        note: dub.clipped_note.clone(),
    })
}

fn preflight(app: &AppHandle, studio: &Studio, target_language: &str, mode: &str) -> Result<(TranslationBackend, crate::tooling::ToolsSnapshot), String> {
    let _ = clean_language(target_language)?;
    let project = current_project(studio)?;
    let has_captions = project.captions.as_ref().is_some_and(|track| !track.cues.is_empty());
    if !has_captions {
        return Err("Make a transcript first: Studio > Transcription > Make transcript and place captions, then try translation. Nothing changed.".into());
    }
    let (backend, snapshot) = translator_for(app)?;
    let backend = backend.ok_or_else(backend_missing_line)?;
    if mode == "dub" {
        let piper = snapshot.tool("piper").filter(|tool| tool.found).map(|tool| tool.path.clone());
        let Some(piper) = piper else {
            return Err(piper_missing_line());
        };
        let (_, code) = clean_language(target_language)?;
        if installed_voices(Path::new(&piper), code).is_empty() {
            return Err(format!(
                "Piper is installed, but no {target_language} voices are installed. Next step: put at least one {code}_*.onnx voice with its .onnx.json beside piper.exe or in its piper-voices folder, or choose Captions only. Nothing changed."
            ));
        }
    }
    Ok((backend, snapshot))
}

#[tauri::command]
pub(crate) fn studio_translation_view(app: AppHandle, studio: State<'_, Studio>) -> Result<TranslationView, String> {
    build_view(&app, &studio)
}

#[tauri::command]
pub(crate) async fn studio_translation_analyze(
    app: AppHandle,
    operation_id: u32,
    target_language: String,
) -> Result<TranslationView, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = handle.state::<AppState>();
        let studio = handle.state::<Studio>();
        let _work = studio.begin(&state, Some(operation_id))?;
        analyze_inner(&handle, &studio, &target_language, operation_id)
    })
    .await
    .map_err(|_| "The translation analysis worker stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub(crate) async fn studio_translation_translate(
    app: AppHandle,
    operation_id: u32,
    target_language: String,
) -> Result<TranslationView, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = handle.state::<AppState>();
        let studio = handle.state::<Studio>();
        let _work = studio.begin(&state, Some(operation_id))?;
        translate_inner(&handle, &studio, &target_language, operation_id)
    })
    .await
    .map_err(|_| "The translation worker stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub(crate) fn studio_translation_edit_turn(
    app: AppHandle,
    studio: State<'_, Studio>,
    turn_id: Uuid,
    translated_text: String,
) -> Result<TranslationView, String> {
    let mut project = current_project(&studio)?;
    let mut dub = project.dub.clone().ok_or("Find speakers first.")?;
    let clean = translated_text.trim().to_string();
    if clean.is_empty() || clean.chars().count() > MAX_TEXT || clean.contains('\0') {
        return Err("Type a translation from 1 to 512 characters.".into());
    }
    let turn = dub.turns.iter_mut().find(|turn| turn.id == turn_id).ok_or("This turn is no longer in the project.")?;
    turn.translated_text = clean;
    turn.translation_state = "edited".into();
    dub.timing = None;
    dub.clipped_note.clear();
    project.dub = Some(dub);
    studio.action_translation_apply(&app, None, project.dub.clone().unwrap())?;
    build_view(&app, &studio)
}

#[tauri::command]
pub(crate) fn studio_translation_rename_speaker(
    app: AppHandle,
    studio: State<'_, Studio>,
    speaker_id: String,
    label: String,
) -> Result<TranslationView, String> {
    let mut project = current_project(&studio)?;
    let mut dub = project.dub.clone().ok_or("Find speakers first.")?;
    let clean = label.trim().chars().take(40).collect::<String>();
    if clean.is_empty() || clean.chars().any(|ch| ch.is_control()) {
        return Err("Type a speaker name from 1 to 40 characters.".into());
    }
    let speaker = dub.speakers.iter_mut().find(|item| item.id == speaker_id).ok_or("This speaker is no longer in the project.")?;
    speaker.label = clean;
    dub.captions_srt.clear();
    dub.captions_vtt.clear();
    project.dub = Some(dub);
    studio.action_translation_apply(&app, None, project.dub.clone().unwrap())?;
    build_view(&app, &studio)
}

#[tauri::command]
pub(crate) fn studio_translation_merge_speakers(
    app: AppHandle,
    studio: State<'_, Studio>,
    from: String,
    into: String,
) -> Result<TranslationView, String> {
    if from == into {
        return Err("Choose two different speakers to merge.".into());
    }
    let mut project = current_project(&studio)?;
    let mut dub = project.dub.clone().ok_or("Find speakers first.")?;
    if !dub.speakers.iter().any(|item| item.id == from) || !dub.speakers.iter().any(|item| item.id == into) {
        return Err("Choose two speakers from the current project.".into());
    }
    for turn in &mut dub.turns {
        if turn.speaker_id == from { turn.speaker_id = into.clone(); }
    }
    // Renumber to keep stable S1..N ids after the merge.
    let old_speakers = dub.speakers.clone();
    let mut kept: Vec<DubSpeaker> = Vec::new();
    for speaker in old_speakers {
        if speaker.id == from { continue; }
        if !kept.iter().any(|item| item.id == speaker.id) {
            kept.push(speaker);
        }
    }
    let mut mapping = HashMap::new();
    for (index, speaker) in kept.iter_mut().enumerate() {
        let old = speaker.id.clone();
        let new_id = format!("S{}", index + 1);
        if old != new_id && old != into {
            // id changes only when a middle speaker was removed
        }
        mapping.insert(old.clone(), new_id.clone());
        speaker.id = new_id;
        if speaker.label == old { speaker.label = speaker.id.clone(); }
    }
    for turn in &mut dub.turns {
        if let Some(new_id) = mapping.get(&turn.speaker_id) {
            turn.speaker_id = new_id.clone();
        }
    }
    dub.speakers = kept;
    dub.voice_choices.clear();
    dub.timing = None;
    dub.captions_srt.clear();
    dub.captions_vtt.clear();
    project.dub = Some(dub);
    studio.action_translation_apply(&app, None, project.dub.clone().unwrap())?;
    build_view(&app, &studio)
}

#[tauri::command]
pub(crate) async fn studio_translation_dub(
    app: AppHandle,
    operation_id: u32,
    include_labels: bool,
) -> Result<TranslationView, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = handle.state::<AppState>();
        let studio = handle.state::<Studio>();
        let _work = studio.begin(&state, Some(operation_id))?;
        dub_inner(&handle, &studio, include_labels, operation_id)
    })
    .await
    .map_err(|_| "The dubbing worker stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub(crate) async fn studio_translation_captions_only(
    app: AppHandle,
    operation_id: u32,
    include_labels: bool,
) -> Result<TranslationView, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = handle.state::<AppState>();
        let studio = handle.state::<Studio>();
        let _work = studio.begin(&state, Some(operation_id))?;
        captions_inner(&handle, &studio, include_labels, operation_id)
    })
    .await
    .map_err(|_| "The caption writer stopped unexpectedly.".to_string())?
}

#[tauri::command]
pub(crate) async fn studio_translation_send_library(app: AppHandle) -> Result<(String, Vec<String>), String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let studio = handle.state::<Studio>();
        let project = current_project(&studio)?;
        let dub = project.dub.clone().ok_or("Run translation and captions first.")?;
        let mut outputs = Vec::new();
        let mut notes = Vec::new();
        if !dub.captions_srt_path.is_empty() && Path::new(&dub.captions_srt_path).is_file() {
            let path = PathBuf::from(&dub.captions_srt_path);
            let identity = super::FileIdentity::read(&path).map_err(|_| "The SRT file is unavailable.")?;
            let output = super::catalog::Output::for_project(&project, super::catalog::ArtifactKind::Captions)?;
            let location = studio.session()?.location.as_ref().map(|item| item.path.clone());
            studio.catalog.register(&path, location.as_deref(), output, identity)?;
            outputs.push(dub.captions_srt_path.clone());
            notes.push("SRT registered in Studio Artifacts".to_string());
        }
        if !dub.captions_vtt_path.is_empty() && Path::new(&dub.captions_vtt_path).is_file() {
            let path = PathBuf::from(&dub.captions_vtt_path);
            let identity = super::FileIdentity::read(&path).map_err(|_| "The VTT file is unavailable.")?;
            let output = super::catalog::Output::for_project(&project, super::catalog::ArtifactKind::CaptionsVtt)?;
            let location = studio.session()?.location.as_ref().map(|item| item.path.clone());
            studio.catalog.register(&path, location.as_deref(), output, identity)?;
            outputs.push(dub.captions_vtt_path.clone());
            notes.push("VTT registered in Studio Artifacts".to_string());
        }
        if !dub.dub_wav.is_empty() && Path::new(&dub.dub_wav).is_file() {
            #[cfg(all(feature = "studio-appcontainer", any(debug_assertions, feature = "installed")))]
            {
                let library = handle.state::<super::library::Library>();
                let path = PathBuf::from(&dub.dub_wav);
                let id = library.register_generated(&path)?;
                outputs.push(dub.dub_wav.clone());
                notes.push(format!("Dubbed audio registered in Media Library ({id})"));
            }
            #[cfg(not(all(feature = "studio-appcontainer", any(debug_assertions, feature = "installed"))))]
            {
                outputs.push(dub.dub_wav.clone());
            }
        }
        if outputs.is_empty() {
            return Err("There are no translated files to send to the library yet.".into());
        }
        Ok((format!("Sent {} translated file(s) to the library. {}", outputs.len(), notes.join("; ")), outputs))
    })
    .await
    .map_err(|_| "The library worker stopped unexpectedly.".to_string())?
}

fn run_action_inner(app: &AppHandle, language: &str, mode: &str) -> Result<ActionOutcome, String> {
    let studio = app.state::<Studio>();
    let studio = &*studio;
    let mode = match mode.trim().to_lowercase().as_str() {
        "" | "dub" | "translate and dub" | "translate" => "dub",
        "captions" | "captions only" | "caption" | "subtitles" => "captions",
        other => return Err(format!("Unknown translation mode \"{other}\". Use dub or captions. Nothing changed.")),
    };
    if mode == "dub" { crate::tooling::require_ffmpeg(app)?; }
    let (backend, snapshot) = preflight(app, studio, language, mode)?;
    let before = studio.action_project_snapshot()?;
    let _ = snapshot;
    let outcome = (|| -> Result<ActionOutcome, String> {
    emit_progress(app, 0, "Finding speakers from the transcript", 0, 1);
    let _ = analyze_inner(app, studio, language, 0)?;
    let project = current_project(studio)?;
    let old = project.dub.clone().ok_or("Find speakers first.")?;
    let mut dub = old.clone();
    if !old.target_language.eq_ignore_ascii_case(&language.trim()) {
        for turn in &mut dub.turns { turn.translated_text.clear(); turn.translation_state = "none".into(); }
    }
    let (turns, provider, engine, model, cached, _) = translate_turns(app, &project, language, 0)?;
    dub.target_language = language_label(language);
    dub.turns = turns;
    dub.translator_provider = provider;
    dub.translator_engine = engine.clone();
    dub.translator_model = model.clone();
    // Apply translated state before captions/dub.
    studio.action_translation_update_only(dub.clone())?;
    let view = if mode == "captions" {
        captions_inner(app, studio, true, 0)?
    } else {
        dub_inner(app, studio, true, 0)?
    };
    let project = current_project(studio)?;
    let final_dub = project.dub.clone().unwrap_or(dub);
    let files: Vec<String> = [final_dub.dub_wav.clone(), final_dub.captions_srt_path.clone(), final_dub.captions_vtt_path.clone()]
        .into_iter().filter(|path| !path.is_empty() && Path::new(path).is_file()).collect();
    let folder = project_folder(app, studio)?;
    let mut outputs = files.clone();
    if !folder.to_string_lossy().is_empty() { outputs.push(folder.to_string_lossy().into_owned()); }
    let speakers = view.speakers.len();
    let turns_count = view.turns.len();
    let timing = view.timing.as_ref();
    let mut summary = format!(
        "Translated {turns_count} turn(s) into {} with {engine} ({cached} cached). Speakers: {speakers} (turn detection from voice change, not true diarization; overlap flagged, not separated). Original audio and captions kept.",
        view.target_language
    );
    if mode == "dub" {
        if let Some(timing) = timing {
            summary.push_str(&format!(
                " Dubbed audio: {} bytes, {:.2} s, {} voice(s), worst timing overflow {} ms, {} of {} turns stretched beyond {:.2}x.",
                view.dub_wav_bytes, view.dub_wav_seconds, view.voice_choices.len(), timing.worst_overflow_ms,
                timing.stretched_beyond_small, timing.turn_count, timing.small_ratio
            ));
        }
        if !view.note.is_empty() { summary.push_str(&format!(" {}", view.note)); }
    } else {
        summary.push_str(" Captions only: no dub audio was made.");
    }
    summary.push_str(&format!(" Files: {} SRT, {} VTT{}.", view.captions_srt_bytes, view.captions_vtt_bytes, if view.dub_wav.is_empty() { "" } else { ", dubbed WAV" }));
    if cached == turns_count && turns_count > 0 {
        summary.push_str(" All turns came from the translation cache in this project.");
    }
    let note = "Undo restores the Studio project to its earlier state and removes the translated files this job made. Original audio and captions stay untouched.";
    let token = crate::studio_actions::record_translation_undo(app, before.clone(), files, folder.to_string_lossy().into_owned(), note)?;
    Ok(ActionOutcome {
        summary,
        outputs,
        undo_token: Some(token),
        undoable: true,
        undo_note: note.into(),
    })
    })();
    if let Err(error) = &outcome {
        // A failed job must look exactly like nothing happened.
        let old_paths = before_dub_paths(&before);
        if let Ok(current) = current_project(studio) {
            let new_paths = project_dub_paths(&current);
            for path in new_paths.difference(&old_paths) {
                let candidate = Path::new(path);
                let inside = project_folder(app, studio).ok().is_some_and(|folder| {
                    let folder = dunce::canonicalize(&folder).unwrap_or(folder);
                    dunce::canonicalize(candidate.parent().unwrap_or(Path::new(".")))
                        .map(|parent| parent == folder)
                        .unwrap_or(false)
                });
                if inside && candidate.is_file() {
                    let _ = fs::remove_file(candidate);
                }
            }
        }
        let _ = studio.action_restore_project_snapshot(&before);
        let _ = error;
    }
    outcome
}

fn before_dub_paths(snapshot: &str) -> HashSet<String> {
    serde_json::from_str::<Option<Project>>(snapshot)
        .ok()
        .flatten()
        .map(|project| project_dub_paths(&project))
        .unwrap_or_default()
}

fn project_dub_paths(project: &Project) -> HashSet<String> {
    project
        .dub
        .as_ref()
        .map(|dub| {
            [dub.dub_wav.clone(), dub.captions_srt_path.clone(), dub.captions_vtt_path.clone()]
                .into_iter()
                .filter(|path| !path.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn run_translation_action(app: &AppHandle, language: &str, mode: &str) -> Result<ActionOutcome, String> {
    run_action_inner(app, language, mode)
}

pub(crate) fn preview_translation(app: &AppHandle, studio: &Studio, language: &str, mode: &str) -> Result<crate::studio_actions::ActionPreview, String> {
    let mode_clean = match mode.trim().to_lowercase().as_str() {
        "" | "dub" | "translate and dub" | "translate" => "dub",
        "captions" | "captions only" | "caption" | "subtitles" => "captions",
        other => return Err(format!("Unknown translation mode \"{other}\". Use dub or captions.")),
    };
    let (language, code) = clean_language(language)?;
    let project = current_project(studio)?;
    let cues = project.captions.as_ref().map(|track| track.cues.len()).unwrap_or(0);
    if cues == 0 {
        return Ok(crate::studio_actions::ActionPreview {
            preview_id: String::new(),
            action: "translate_dub".into(),
            title: "Translate and dub".into(),
            summary: "Translate and dub needs a placed transcript first.".into(),
            inputs: vec![format!("language: {language}"), format!("mode: {mode_clean}")],
            output_folder: String::new(),
            outputs: Vec::new(),
            output_count: 0,
            files_note: "0 files. Nothing changes until captions exist.".into(),
            estimate: "Make a transcript in Studio > Transcription first.".into(),
            undoable: false,
            undo_note: "Nothing runs, so there is nothing to undo.".into(),
            warning: "Make a transcript first: Studio > Transcription > Make transcript and place captions, then try translation. Nothing changed.".into(),
            preview_url: None,
            project_state: Default::default(),
        });
    }
    let snapshot = crate::tooling::refresh(app)?;
    let backend = assistant::translation_backend(app, &snapshot);
    let piper = snapshot.tool("piper").filter(|tool| tool.found);
    let voices = piper
        .map(|tool| installed_voices(Path::new(&tool.path), code))
        .unwrap_or_default();
    let folder = project_folder(app, studio)?;
    let mut warnings = Vec::new();
    if backend.is_none() { warnings.push(backend_missing_line()); }
    if mode_clean == "dub" {
        if let Some(tool) = piper {
            if voices.len() < 1 {
                warnings.push(format!("Piper is installed, but no {language} voices are installed. Install one {code}_*.onnx voice with its .onnx.json beside piper.exe or choose Captions only."));
            }
        } else {
            warnings.push(piper_missing_line());
        }
    }
    let mut outputs = vec![
        format!("{}-{}.srt", safe_slug(&project_name(&project)), safe_slug(&language)),
        format!("{}-{}.vtt", safe_slug(&project_name(&project)), safe_slug(&language)),
    ];
    if mode_clean == "dub" {
        outputs.insert(0, format!("{}-{}-dub.wav", safe_slug(&project_name(&project)), safe_slug(&language)));
    }
    let engine = backend.as_ref().map(|item| format!("{} · {}", item.provider_name(), item.model)).unwrap_or_else(|| "No model".into());
    let summary = format!(
        "Translate {cues} transcript cue(s) into {language} turn by turn with {engine} and {}.",
        if mode_clean == "dub" {
            format!("dub with {} installed Piper {language} voice(s) using measured pitch", voices.len())
        } else { "write translated SRT and VTT captions without changing audio".into() }
    );
    Ok(crate::studio_actions::ActionPreview {
        preview_id: String::new(),
        action: "translate_dub".into(),
        title: "Translate and dub".into(),
        summary,
        inputs: vec![format!("language: {language}"), format!("mode: {mode_clean}")],
        output_folder: folder.to_string_lossy().into_owned(),
        outputs,
        output_count: if mode_clean == "dub" { 4 } else { 2 },
        files_note: if mode_clean == "dub" {
            "4 items: 1 dubbed WAV audio track, translated SRT, translated VTT and 1 Studio project change. Original audio, transcript and captions stay."
        } else {
            "2 files: translated SRT and VTT. No audio is made in captions-only mode."
        }.into(),
        estimate: "Adds one Narration (dub) clip to the project and keeps original captions available.".into(),
        undoable: warnings.is_empty(),
        undo_note: "Undo restores the Studio project to its earlier state and removes the translated files this job made. Original audio and captions stay untouched.".into(),
        warning: warnings.join(" "),
        preview_url: None,
        project_state: Default::default(),
    })
}

impl TranslationBackend {
    fn provider_name(&self) -> &str {
        &self.provider
    }
}

pub(crate) fn translation_burn_note() -> &'static str {
    "Use the existing Styled captions path with the translated turns. It burns captions and writes SRT and VTT from the same cues; the original-language caption track in Studio stays unchanged."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_names_map_to_voice_prefixes() {
        assert_eq!(language_code("Spanish"), Some("es"));
        assert_eq!(language_code("español"), Some("es"));
        assert_eq!(language_code("English"), Some("en"));
        assert_eq!(language_code("French"), Some("fr"));
        assert_eq!(language_code("Klingon"), None);
    }

    #[test]
    fn srt_and_vtt_keep_turns_and_optional_speaker_labels() {
        let mut dub = DubProject::default();
        dub.speakers = vec![ DubSpeaker { id: "S1".into(), label: "Ana".into(), pitch_hz: 180.0, rate_wps: 2.0, brightness_hz: 900.0 } ];
        dub.turns = vec![
            DubTurn { id: Uuid::new_v4(), speaker_id: "S1".into(), start_ms: 0, end_ms: 1500, pause_before_ms: 0, pause_after_ms: 500, energy_db: -20.0, pitch_hz: 180.0, words_per_second: 2.0, brightness_hz: 900.0, uncertain: false, overlap: false, source_text: "Hola".into(), translated_text: "Hello".into(), translation_state: "translated".into() },
            DubTurn { id: Uuid::new_v4(), speaker_id: "S1".into(), start_ms: 2000, end_ms: 3500, pause_before_ms: 500, pause_after_ms: 0, energy_db: -21.0, pitch_hz: 180.0, words_per_second: 2.0, brightness_hz: 900.0, uncertain: false, overlap: false, source_text: "Adiós".into(), translated_text: "Goodbye".into(), translation_state: "translated".into() },
        ];
        let (srt, vtt) = build_captions(&dub, true);
        assert_eq!(srt.matches(" --> ").count(), 2);
        assert!(srt.contains("Ana: Hello"));
        assert!(srt.contains("00:00:02,000 --> 00:00:03,500"));
        assert!(vtt.starts_with("WEBVTT"));
        assert!(vtt.contains("00:00:02.000 --> 00:00:03.500"));
        let (srt_plain, _) = build_captions(&dub, false);
        assert!(srt_plain.contains("\nHello\n"));
        assert!(!srt_plain.contains("Ana:"));
    }

    #[test]
    fn stretch_ratio_and_timing_report_count_small_and_worst() {
        assert_eq!(stretch_ratio(800, 1000), 1.0);
        assert!((stretch_ratio(1400, 1000) - 1.4).abs() < 0.0001);
        let stats = StretchStats { ratios: vec![1.0, 1.2, 1.35], overflows: vec![0, 0, 120] };
        let report = timing_report(&stats, 3);
        assert_eq!(report.worst_overflow_ms, 120);
        assert_eq!(report.stretched_beyond_small, 2);
        assert_eq!(report.clipped_turns, 1);
        assert_eq!(report.buckets.iter().map(|b| b.turns).sum::<usize>(), 3);
    }

    #[test]
    fn pitch_measure_finds_synthetic_tone() {
        let rate = TURN_RATE;
        let mut samples = Vec::new();
        for n in 0..(rate as usize / 2) {
            let t = n as f64 / rate as f64;
            samples.push((12000.0 * (2.0 * std::f64::consts::PI * 150.0 * t).sin()) as i16);
        }
        let hz = measure_pitch_hz(&samples, rate);
        assert!((hz - 150.0).abs() < 8.0, "measured {hz}");
    }

    #[test]
    fn voice_change_splits_continuous_speech_without_a_pause() {
        let rate = TURN_RATE;
        let mut samples = Vec::new();
        for n in 0..(rate as usize * 24 / 10) {
            let t = n as f64 / rate as f64;
            let f = if n < rate as usize * 12 / 10 { 120.0 } else { 230.0 };
            let value = (2.0 * std::f64::consts::PI * f * t).sin()
                + 0.4 * (4.0 * std::f64::consts::PI * f * t).sin();
            samples.push((9000.0 * value) as i16);
        }
        let pieces = split_cue_audio(&samples, 0, 2400, "one two three four five six seven eight");
        assert!(pieces.len() >= 2, "expected a split, got {}", pieces.len());
        assert!(pieces.iter().any(|piece| piece.0 >= 900 && piece.0 <= 1500), "boundary not near 1.2 s: {:?}", pieces.iter().map(|p| p.0).collect::<Vec<_>>());
        let joined = pieces.iter().map(|p| p.2.clone()).collect::<Vec<_>>().join(" ");
        assert_eq!(joined.split_whitespace().count(), 8);
    }

    #[test]
    fn split_text_keeps_every_word_in_order() {
        let text = "one two three four five six seven eight nine ten";
        let spans = [(0u64, 1000u64), (1000, 2200), (2200, 3000)];
        let parts = split_cue_text(text, &spans);
        assert_eq!(parts.join(" ").split_whitespace().collect::<Vec<_>>(), text.split_whitespace().collect::<Vec<_>>());
        assert!(parts.iter().all(|part| !part.trim().is_empty()));
    }
}
