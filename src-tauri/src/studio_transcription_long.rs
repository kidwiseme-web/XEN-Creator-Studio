use super::{decode_segments, worker, EngineResult, Request, Segment, CANCELLED};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

const HZ: u64 = 16_000;
const CORE: u64 = 24 * HZ;
const CONTEXT: u64 = 2 * HZ;
const BATCH: usize = 8;
pub(super) const MAX_SAMPLES: u64 = 3600 * HZ;

#[derive(Clone, Copy)]
struct Window {
    from: u64,
    through: u64,
    core_from: u64,
    core_through: u64,
}

fn windows(samples: u64) -> impl Iterator<Item = Window> {
    (0..samples).step_by(CORE as usize).map(move |core_from| {
        let core_through = samples.min(core_from + CORE);
        Window {
            from: core_from.saturating_sub(CONTEXT),
            through: samples.min(core_through + CONTEXT),
            core_from,
            core_through,
        }
    })
}

pub(super) fn pcm(path: &Path) -> Result<(File, u64), String> {
    let invalid = |_| "The prepared recognition audio is unavailable or invalid.".to_owned();
    let mut file = File::open(path).map_err(invalid)?;
    let mut header = [0; 44];
    file.read_exact(&mut header).map_err(invalid)?;
    let field = |offset| u32::from_le_bytes(header[offset..offset + 4].try_into().unwrap());
    let bytes = u64::from(field(40));
    if &header[..4] != b"RIFF"
        || &header[8..16] != b"WAVEfmt "
        || field(16) != 16
        || header[20..24] != [1, 0, 1, 0]
        || field(24) != HZ as u32
        || field(28) != 32_000
        || header[32..36] != [2, 0, 16, 0]
        || &header[36..40] != b"data"
        || bytes == 0
        || bytes % 2 != 0
        || file.metadata().map_err(invalid)?.len() != bytes + 44
        || u64::from(field(4)) != bytes + 36
    {
        return Err("The prepared recognition audio failed format validation.".into());
    }
    if bytes / 2 > MAX_SAMPLES {
        return Err("The selected audio exceeds the one-hour Studio processing budget.".into());
    }
    Ok((file, bytes / 2))
}

fn stage(file: &mut File, window: Window, path: &Path) -> io::Result<()> {
    let bytes = ((window.through - window.from) * 2) as u32;
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    output.write_all(b"RIFF")?;
    output.write_all(&(bytes + 36).to_le_bytes())?;
    output.write_all(b"WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x80\x3e\x00\x00\x00\x7d\x00\x00\x02\x00\x10\x00data")?;
    output.write_all(&bytes.to_le_bytes())?;
    file.seek(SeekFrom::Start(44 + window.from * 2))?;
    if io::copy(&mut file.take(u64::from(bytes)), &mut output)? != u64::from(bytes) {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "PCM window was incomplete",
        ));
    }
    Ok(())
}

struct Candidate {
    segment: Segment,
    owned: bool,
    window: usize,
}

fn ms(samples: u64) -> u64 {
    (samples * 1000 + HZ / 2) / HZ
}

fn words(text: &str) -> Vec<String> {
    text.split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn same_observation(prior: &Candidate, candidate: &Candidate) -> bool {
    if prior.window == candidate.window {
        return false;
    }
    let a = &prior.segment;
    let b = &candidate.segment;
    let overlap = a
        .end_ms
        .min(b.end_ms)
        .saturating_sub(a.start_ms.max(b.start_ms));
    let shorter = (a.end_ms - a.start_ms).min(b.end_ms - b.start_ms);
    if overlap * 2 < shorter {
        return false;
    }
    let first = words(&a.text);
    let second = words(&b.text);
    // A context window can omit the opening or closing words of the same utterance.
    // Require temporal agreement and a contiguous match of the entire shorter text.
    first == second || (second.len() >= 3 && first.windows(second.len()).any(|part| part == second))
}

fn repeated_prefix(prior: &Candidate, candidate: &Candidate) -> usize {
    if prior.window == candidate.window {
        return 0;
    }
    let a = &prior.segment;
    let b = &candidate.segment;
    let overlap = a
        .end_ms
        .min(b.end_ms)
        .saturating_sub(a.start_ms.max(b.start_ms));
    if overlap < 350 {
        return 0;
    }
    let first = words(&a.text);
    let second = words(&b.text);
    (4..=first.len().min(second.len()))
        .rev()
        .find(|&len| first[first.len() - len..] == second[..len])
        .unwrap_or(0)
}

fn after_words(text: &str, count: usize) -> &str {
    let mut in_word = false;
    let mut words = 0;
    for (offset, ch) in text.char_indices() {
        if ch.is_alphanumeric() && !in_word {
            if words == count {
                return &text[offset..];
            }
            words += 1;
        }
        in_word = ch.is_alphanumeric();
    }
    ""
}

fn reconcile(mut candidates: Vec<Candidate>) -> (Vec<Segment>, usize) {
    candidates.sort_by_key(|candidate| (!candidate.owned, candidate.segment.start_ms));
    let mut accepted: Vec<Candidate> = Vec::new();
    let mut contested = 0;
    for mut candidate in candidates {
        let index =
            accepted.partition_point(|prior| prior.segment.end_ms <= candidate.segment.start_ms);
        let covering = accepted[index..]
            .iter()
            .take_while(|prior| prior.segment.start_ms < candidate.segment.end_ms);
        if covering
            .clone()
            .any(|prior| same_observation(prior, &candidate))
        {
            continue;
        }
        if let Some(prior) = covering.last() {
            let repeated = repeated_prefix(prior, &candidate);
            if repeated > 0 {
                let remainder = after_words(&candidate.segment.text, repeated);
                if remainder.is_empty() {
                    continue;
                }
                candidate.segment.text = remainder.to_owned();
            } else {
                contested += 1;
                if !candidate.owned {
                    continue;
                }
            }
            candidate.segment.start_ms = prior.segment.end_ms;
            if candidate.segment.start_ms >= candidate.segment.end_ms {
                continue;
            }
        }
        let index =
            accepted.partition_point(|prior| prior.segment.end_ms <= candidate.segment.start_ms);
        accepted.insert(index, candidate);
    }
    (
        accepted
            .into_iter()
            .map(|candidate| candidate.segment)
            .collect(),
        contested,
    )
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Untimed {
    pub(super) window: usize,
    pub(super) proposed_start_ms: u64,
    pub(super) text: String,
}

pub(super) struct Recognition {
    pub(super) segments: Vec<Segment>,
    pub(super) contested_boundaries: usize,
    pub(super) untimed: Vec<Untimed>,
}

fn covered_segments(
    mut result: EngineResult,
    duration: u64,
    offset: u64,
    index: usize,
    untimed: &mut Vec<Untimed>,
) -> Result<Vec<Segment>, String> {
    if result.segment_timestamps.len() != result.segment_durations.len()
        || result.segment_timestamps.len() != result.segment_texts.len()
        || result.segment_texts.len() > 100
    {
        return Err("The recognition engine returned inconsistent segments.".into());
    }
    if let Some(first) = result
        .segment_timestamps
        .iter()
        .position(|start| start.is_finite() && (*start * 1000.0).round() >= duration as f64)
    {
        let tail = result
            .segment_timestamps
            .drain(first..)
            .zip(result.segment_durations.drain(first..))
            .zip(result.segment_texts.drain(first..));
        for ((start, length), text) in tail {
            let start_ms = (start * 1000.0).round();
            if !start.is_finite()
                || start_ms < duration as f64
                || start > 30.0
                || !length.is_finite()
                || length <= 0.0
                || length > 30.0
                || text.len() > 512
            {
                return Err("The recognition engine returned inconsistent window timing.".into());
            }
            if !text.trim().is_empty() {
                untimed.push(Untimed {
                    window: index + 1,
                    proposed_start_ms: offset + start_ms as u64,
                    text: text.trim().to_owned(),
                });
            }
        }
    }
    decode_segments(result, duration)
}

pub(super) fn recognize(
    pack: &Path,
    wav: &Path,
    root: &Path,
    scratch: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(usize, usize),
) -> Result<Recognition, String> {
    let (mut file, samples) = pcm(wav)?;
    let plan: Vec<_> = windows(samples).collect();
    let broker = worker::Broker::voice(root)?;
    let mut observations = Vec::new();
    let mut untimed = Vec::new();
    let mut completed = 0;
    progress(0, plan.len());
    for batch in plan.chunks(BATCH) {
        let dir =
            tempfile::tempdir_in(scratch).map_err(|_| "Could not stage recognition windows.")?;
        let mut paths = Vec::with_capacity(batch.len());
        for (i, window) in batch.iter().enumerate() {
            if cancel.load(Ordering::Acquire) {
                return Err(CANCELLED.into());
            }
            let path = dir.path().join(format!("{i}.wav"));
            stage(&mut file, *window, &path)
                .map_err(|_| "Could not stage a complete recognition window.")?;
            paths.push(path);
        }
        let mut results = Vec::new();
        let mut invalid = false;
        broker.execute_asr(&Request { pack, wavs: &paths }, cancel, |line| {
            if line.starts_with('{') {
                if results.len() == batch.len() || line.len() > 64 * 1024 {
                    invalid = true;
                } else {
                    results.push(serde_json::from_str::<EngineResult>(line));
                }
            }
        })?;
        if invalid || results.len() != batch.len() {
            return Err("The recognition engine returned an incomplete window batch.".into());
        }
        for (result, window) in results.into_iter().zip(batch) {
            let result =
                result.map_err(|_| "The recognition engine returned a malformed window.")?;
            let offset = ms(window.from);
            let duration = ms(window.through) - offset;
            for mut segment in covered_segments(result, duration, offset, completed, &mut untimed)?
            {
                segment.start_ms += offset;
                segment.end_ms += offset;
                let midpoint = (segment.start_ms + segment.end_ms) / 2;
                observations.push(Candidate {
                    window: completed,
                    segment,
                    owned: (ms(window.core_from)..ms(window.core_through)).contains(&midpoint),
                });
            }
            completed += 1;
            progress(completed, plan.len());
        }
    }
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    let (segments, contested_boundaries) = reconcile(observations);
    Ok(Recognition {
        segments,
        contested_boundaries,
        untimed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage_and_context_for_required_lengths() {
        for seconds in [1, 24, 30, 60, 90, 120, 300, 600] {
            let plan: Vec<_> = windows(seconds * HZ).collect();
            assert_eq!(plan[0].from, 0);
            assert_eq!(plan.last().unwrap().through, seconds * HZ);
            assert!(plan.iter().all(|w| w.through - w.from <= 28 * HZ));
            assert!(plan
                .windows(2)
                .all(|pair| pair[0].core_through == pair[1].core_from
                    && pair[0].through > pair[1].from));
        }
    }

    #[test]
    fn removes_overlapping_observations_and_preserves_repeated_speech() {
        let entry = |start_ms, end_ms, text: &str, owned| Candidate {
            segment: Segment {
                start_ms,
                end_ms,
                text: text.into(),
            },
            owned,
            window: usize::from(!owned),
        };
        let (output, contested) = reconcile(vec![
            entry(23_300, 24_100, "Keep going.", true),
            entry(23_400, 24_120, "keep going", false),
            entry(24_300, 25_100, "Keep going.", true),
        ]);
        assert_eq!(contested, 0);
        assert_eq!(output.len(), 2);
        assert_eq!(output[1].start_ms, 24_300);
    }

    #[test]
    #[ignore = "uses the pinned ARM64 pack and authorized synthetic narration"]
    fn native_long_form_timeline_durations() {
        use std::time::Instant;

        let dir = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(dir.path()).unwrap();
        let _broker = worker::enable_in_fixture(&root).unwrap();
        let prior = dunce::canonicalize(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../.toolchain/mission-025"),
        )
        .unwrap();
        let source = fs::read(prior.join("benchmark-narration.wav")).unwrap();
        // Walk the historical fixture's optional RIFF chunks, then copy only a known prefix.
        let mut cursor = 12;
        while &source[cursor..cursor + 4] != b"data" {
            let size =
                u32::from_le_bytes(source[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
            cursor += 8 + size + size % 2;
        }
        let speech = &source[cursor + 8..cursor + 8 + 8 * 32_000];
        let cancel = AtomicBool::new(false);
        let durations: &[u64] = if std::env::var_os("XEN_025B_SCALE_TEST").is_some() {
            &[300, 600]
        } else {
            &[30, 60, 90, 120]
        };
        for &seconds in durations {
            let path = root.join(format!("{seconds}.wav"));
            let bytes = (seconds * 32_000) as u32;
            let mut wave = File::create_new(&path).unwrap();
            wave.write_all(&source[..4]).unwrap();
            wave.write_all(&(bytes + 36).to_le_bytes()).unwrap();
            wave.write_all(&source[8..36]).unwrap();
            wave.write_all(b"data").unwrap();
            wave.write_all(&bytes.to_le_bytes()).unwrap();
            wave.set_len(u64::from(bytes) + 44).unwrap();
            let mut expected = Vec::new();
            for at in std::iter::once(300).chain((20_300..seconds * 1000 - 7900).step_by(24_000)) {
                expected.push(at);
                wave.seek(SeekFrom::Start(44 + at * 32)).unwrap();
                wave.write_all(speech).unwrap();
            }
            drop(wave);
            let before = fs::read(&path).unwrap();
            let clip = root.join(format!("{seconds}.mkv"));
            let tools = crate::engine::Tools::detect().unwrap();
            let status = std::process::Command::new(tools.root.join("ffmpeg.exe"))
                .args([
                    "-nostdin",
                    "-n",
                    "-v",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "color=green:s=160x90:r=30",
                    "-i",
                ])
                .arg(&path)
                .args([
                    "-shortest",
                    "-c:v",
                    "libx264",
                    "-preset",
                    "ultrafast",
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "pcm_s16le",
                ])
                .arg(&clip)
                .status()
                .unwrap();
            assert!(status.success());
            let clip_before = fs::read(&clip).unwrap();
            let asset = crate::studio::media::inspect_source(&clip, None, &root, &cancel).unwrap();
            let trim = asset
                .snap(crate::studio::media::Trim {
                    start_us: 0,
                    end_us: seconds as i64 * 1_000_000,
                })
                .unwrap();
            let mut plan = crate::studio::media::sequence_export::Sequence {
                clips: vec![(std::sync::Arc::new(asset), trim)],
                cards: Default::default(),
                mix: Some(crate::studio::audio::RenderMix {
                    mix: Default::default(),
                    sources: Vec::new(),
                }),
                captions: None,
                preset: Default::default(),
                fades: Vec::new(),
                logo: None,
                redactions: Vec::new(),
                crop: None,
                reframe: None,
                overlays: Vec::new(),
            };
            let production = root.join(format!("{seconds}-production.wav"));
            assert_eq!(
                plan.transcription_pcm(&production, &cancel).unwrap(),
                seconds as i64 * 30
            );
            assert_eq!(pcm(&production).unwrap().1, seconds * HZ);
            if seconds == 30 {
                let canceled = AtomicBool::new(false);
                worker::Broker::voice(&root).unwrap();
                let owned_before = fs::read_dir(&root).unwrap().count();
                let result = std::thread::scope(|threads| {
                    threads.spawn(|| {
                        std::thread::sleep(std::time::Duration::from_millis(800));
                        canceled.store(true, Ordering::Release);
                    });
                    recognize(
                        &prior.join("optional-whisper-pack"),
                        &production,
                        &root,
                        &root,
                        &canceled,
                        |_, _| {},
                    )
                });
                assert!(matches!(result, Err(error) if error == CANCELLED));
                assert_eq!(fs::read_dir(&root).unwrap().count(), owned_before);
                println!("Cancellation returned no partial result and removed the batch staging.");
            }
            let mut progress = Vec::new();
            let started = Instant::now();
            let recognized_result = recognize(
                &prior.join("optional-whisper-pack"),
                &production,
                &root,
                &root,
                &cancel,
                |done, total| progress.push((done, total)),
            )
            .unwrap();
            let Recognition {
                segments,
                contested_boundaries: contested,
                untimed,
            } = recognized_result;
            assert!(untimed.is_empty());
            assert_eq!(fs::read(&path).unwrap(), before);
            assert_eq!(fs::read(&clip).unwrap(), clip_before);
            assert!(segments
                .windows(2)
                .all(|pair| pair[0].end_ms <= pair[1].start_ms));
            assert!(segments.last().unwrap().end_ms <= seconds * 1000);
            assert_eq!(progress.len(), (seconds as usize).div_ceil(24) + 1);
            let recognized: Vec<_> = segments
                .iter()
                .filter(|cue| cue.text.to_lowercase().contains("studio window"))
                .collect();
            println!(
                "{seconds}s: {} windows, {} cues, {} overlaps requiring review, {} of {} repeated markers, {} ms",
                progress.len() - 1, segments.len(), contested, recognized.len(), expected.len(), started.elapsed().as_millis()
            );
            if seconds == 30 {
                for cue in &segments {
                    println!(
                        "Synthetic cue {}–{}: {}",
                        cue.start_ms, cue.end_ms, cue.text
                    );
                }
            }
            let studio = crate::studio::Studio::new(&root);
            let mut project_clip = crate::studio::Clip::from_asset(&plan.clips[0].0);
            project_clip.trim = trim;
            let project = crate::studio::Project::single(project_clip);
            let basis = crate::studio::captions::transcription_basis(&project).unwrap();
            studio.session().unwrap().project = Some(project);
            crate::studio::captions::place_transcript(
                &studio,
                0,
                vec![Segment {
                    start_ms: seconds * 1000 - 100,
                    end_ms: seconds * 1000,
                    text: "Manual correction".into(),
                }],
                None,
            )
            .unwrap();
            let marker_starts: Vec<_> = recognized.iter().map(|cue| cue.start_ms).collect();
            let cue_count = segments.len();
            let mut previous_end = 0;
            let mut largest_gap = (0, 0);
            for cue in &segments {
                if cue.start_ms - previous_end > largest_gap.1 - largest_gap.0 {
                    largest_gap = (previous_end, cue.start_ms);
                }
                previous_end = cue.end_ms;
            }
            let manual_start = seconds * 1000 - 100;
            if manual_start.saturating_sub(previous_end) > largest_gap.1 - largest_gap.0 {
                largest_gap = (previous_end, manual_start);
            }
            let first_center = (segments[0].start_ms + segments[0].end_ms) / 2;
            crate::studio::captions::place_transcript(&studio, 0, segments, Some(&basis)).unwrap();
            let edited = studio.session().unwrap().project.clone().unwrap();
            let save = root.join(format!("{seconds}.xenproj"));
            crate::studio::commit_project(&save, &edited, None).unwrap();
            let reopened = crate::studio::read_project(&save).unwrap();
            assert!(reopened == edited);
            let ass = crate::studio::captions::render_captions(&reopened)
                .unwrap()
                .unwrap();
            assert!(ass.contains("Manual correction"));
            assert_eq!(
                ass.lines()
                    .filter(|line| line.starts_with("Dialogue:"))
                    .count(),
                cue_count + 1
            );
            let mut changed = reopened;
            let mut mix = changed.audio.clone().unwrap_or_default();
            mix.original.mute = true;
            changed.audio = Some(mix);
            assert!(crate::studio::captions::render_captions(&changed).is_err());
            assert_eq!(
                marker_starts.len(),
                expected.len(),
                "Unexpected repeated marker in {seconds}s: {marker_starts:?}"
            );
            if std::env::var_os("XEN_025B_VERIFY_EXPORTS").is_some() {
                plan.captions = Some(ass);
                plan.preset = if seconds == 30 {
                    crate::studio::ExportPreset::Vertical
                } else {
                    crate::studio::ExportPreset::Widescreen
                };
                let published = root.join(format!("{seconds}-captioned.mp4"));
                let staging = root.join(format!("{seconds}-staging.mp4"));
                let export_started = Instant::now();
                let size = plan
                    .export(&published, &staging, &cancel, |_| Ok(()), |_, _| {})
                    .unwrap();
                let elapsed = export_started.elapsed().as_millis();
                let probe = std::process::Command::new(tools.root.join("ffprobe.exe"))
                    .args([
                        "-v",
                        "error",
                        "-count_frames",
                        "-show_entries",
                        "stream=codec_type,width,height,nb_read_frames,sample_rate",
                        "-of",
                        "json",
                    ])
                    .arg(&published)
                    .output()
                    .unwrap();
                assert!(probe.status.success());
                let info: serde_json::Value = serde_json::from_slice(&probe.stdout).unwrap();
                let video = info["streams"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|stream| stream["codec_type"] == "video")
                    .unwrap();
                let frames = video["nb_read_frames"]
                    .as_str()
                    .unwrap()
                    .parse::<u64>()
                    .unwrap();
                assert_eq!(frames, seconds * 30);
                let (width, height) = if seconds == 30 {
                    (1080, 1920)
                } else {
                    (1920, 1080)
                };
                assert_eq!(video["width"], width);
                assert_eq!(video["height"], height);
                let audio = std::process::Command::new(tools.root.join("ffmpeg.exe"))
                    .args(["-v", "error", "-xerror", "-i"])
                    .arg(&published)
                    .args(["-vn", "-ac", "1", "-ar", "48000", "-f", "s16le", "-"])
                    .output()
                    .unwrap();
                assert!(audio.status.success());
                let samples = audio.stdout.len() as u64 / 2;
                assert!(samples.abs_diff(seconds * 48_000) < 1_024);
                let brightness = |at: &str| {
                    let frame = std::process::Command::new(tools.root.join("ffmpeg.exe"))
                        .args(["-v", "error", "-ss", at, "-i"])
                        .arg(&published)
                        .args([
                            "-frames:v",
                            "1",
                            "-vf",
                            "format=rgb24",
                            "-f",
                            "rawvideo",
                            "-",
                        ])
                        .output()
                        .unwrap();
                    assert!(frame.status.success());
                    frame
                        .stdout
                        .chunks_exact(3)
                        .filter(|pixel| pixel.iter().all(|value| *value > 210))
                        .count()
                };
                assert!(largest_gap.1 - largest_gap.0 >= 100);
                let visible = brightness(&format!("{:.3}", first_center as f64 / 1000.0));
                let quiet_time = (largest_gap.0 + largest_gap.1) as f64 / 2000.0;
                let quiet = brightness(&format!("{quiet_time:.3}"));
                assert!(
                    visible > 10 && quiet == 0,
                    "Cue frame pixels {visible}, cue-free frame at {quiet_time:.3}s pixels {quiet}"
                );
                assert_eq!(fs::read(&clip).unwrap(), clip_before);
                println!("{seconds}s independently decoded finishing output: {frames} frames, {samples} mono PCM samples, {}x{}, {visible} cue pixels versus {quiet} in silence, {size} bytes, {elapsed} ms export", video["width"], video["height"]);
            }

            for at in expected {
                assert_eq!(marker_starts.iter().filter(|cue| cue.abs_diff(at) <= 2800).count(), 1,
                    "Expected one marker near {at} ms in the {seconds}s fixture. Marker onsets: {:?}",
                    marker_starts);
            }
        }
    }

    #[test]
    #[ignore = "runs only on the hash-pinned owner reference needing timing review"]
    fn native_reference_037_timing_review() {
        use sha2::{Digest, Sha256};
        let dir = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(dir.path()).unwrap();
        let _broker = worker::enable_in_fixture(&root).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let prior = dunce::canonicalize(repo.join(".toolchain/mission-025")).unwrap();
        let source = prior.join("voice-audit-3l60qa0l/recordings/reference-037.mp3");
        let source_hash = format!("{:x}", Sha256::digest(fs::read(&source).unwrap()));
        assert_eq!(
            source_hash,
            "f27621c5cd2493de07eee8d127327530f8603ec5cb018c7cd1fc46378df65055"
        );
        let wav = root.join("reference.wav");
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
            "-f",
            "wav",
            &output,
        ]
        .map(str::to_owned);
        let cancel = AtomicBool::new(false);
        let tools = crate::engine::Tools::detect().unwrap();
        crate::studio::run_worker(
            &tools.root.join("ffmpeg.exe"),
            &args,
            Some(&wav),
            &cancel,
            Some(std::time::Duration::from_secs(30)),
            |_| {},
        )
        .unwrap();
        let (_, samples) = pcm(&wav).unwrap();
        let pack = prior.join("optional-whisper-pack");
        let mut timing = None;
        let broker = worker::Broker::voice(&root).unwrap();
        broker
            .execute_asr(
                &Request {
                    pack: &pack,
                    wavs: &[wav.clone()],
                },
                &cancel,
                |line| {
                    if line.starts_with('{') && line.len() <= 64 * 1024 {
                        timing = Some(serde_json::from_str::<EngineResult>(line).unwrap());
                    }
                },
            )
            .unwrap();
        let timing = timing.unwrap();
        println!(
            "Reference 037 duration {} ms, starts {:?}, lengths {:?}, {} nonempty texts",
            ms(samples),
            timing.segment_timestamps,
            timing.segment_durations,
            timing
                .segment_texts
                .iter()
                .filter(|text| !text.trim().is_empty())
                .count()
        );
        let outcome = recognize(&pack, &wav, &root, &root, &cancel, |_, _| {});
        let result = match outcome {
            Ok(Recognition {
                segments,
                contested_boundaries: contested,
                untimed,
            }) if !segments.is_empty() => serde_json::json!({
                "entry": 37, "audioSha256": source_hash, "segments": segments,
                "contestedBoundaries": contested, "untimed": untimed, "review": "machine transcript, human timing and content review pending"
            }),
            Ok(_) => {
                serde_json::json!({"entry": 37, "audioSha256": source_hash, "review": "no timed speech"})
            }
            Err(error) => {
                serde_json::json!({"entry": 37, "audioSha256": source_hash, "review": error})
            }
        };
        println!("Reference 037 review outcome: {:?}", result["review"]);
        let output =
            File::create_new(repo.join(".toolchain/mission-025b/reference-037-timing-v2.json"))
                .unwrap();
        serde_json::to_writer_pretty(output, &result).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(fs::read(&source).unwrap())),
            source_hash
        );
    }
}
