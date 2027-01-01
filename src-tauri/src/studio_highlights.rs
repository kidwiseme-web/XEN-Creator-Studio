//! Auto highlight finder: scores local transcript speech and audio energy to
//! suggest the best 15-60 second moments of the selected clip.

use super::*;

const MIN_MS: u64 = 15_000;
const MAX_MS: u64 = 60_000;
const TOP_N: usize = 10;
const MAX_LEVELS: usize = 7_200;
const MAX_SEGMENTS: usize = 5_000;

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TranscriptSegment {
    start_ms: u64,
    end_ms: u64,
    #[serde(default)]
    text: String,
}

#[derive(Serialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HighlightPick {
    start_ms: u64,
    end_ms: u64,
    score: u8,
    first_line: String,
    reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HighlightOutcome {
    status: &'static str,
    picks: Vec<HighlightPick>,
    message: String,
    reason: Option<&'static str>,
    duration_ms: u64,
    keyword: Option<String>,
}

fn empty_outcome(
    reason: &'static str,
    message: impl Into<String>,
    duration_ms: u64,
    keyword: Option<String>,
) -> HighlightOutcome {
    HighlightOutcome {
        status: "empty",
        picks: Vec::new(),
        message: message.into(),
        reason: Some(reason),
        duration_ms,
        keyword,
    }
}

/// True when the text ends a sentence (final punctuation before optional quotes or brackets).
fn sentence_end(text: &str) -> bool {
    let trimmed = text
        .trim_end()
        .trim_end_matches(|ch: char| matches!(ch, '"' | '\'' | '”' | '’' | ')' | ']'));
    trimmed
        .chars()
        .last()
        .is_some_and(|ch| matches!(ch, '.' | '!' | '?' | '…'))
}

/// True when the text has speech words rather than only sound markers such as
/// `[BLANK_AUDIO]`, `[MUSIC]`, `(silence)` or music notes.
fn speech_text(text: &str) -> bool {
    let mut depth = 0_i32;
    let mut outside = String::new();
    for ch in text.chars() {
        match ch {
            '[' | '(' | '{' | '<' => depth += 1,
            ']' | ')' | '}' | '>' => depth = (depth - 1).max(0),
            _ if depth == 0 => outside.push(ch),
            _ => {}
        }
    }
    outside.chars().any(|ch| ch.is_alphanumeric())
}

fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Score a 15-60 second length. Longer ranges near 20-45 s score best.
fn length_score(ms: u64) -> Option<f32> {
    if !(MIN_MS..=MAX_MS).contains(&ms) {
        return None;
    }
    let value = ms as f32;
    if ms < 20_000 {
        Some(60.0 + 40.0 * (value - 15_000.0) / 5_000.0)
    } else if ms <= 45_000 {
        Some(100.0)
    } else {
        Some(100.0 - 30.0 * (value - 45_000.0) / 15_000.0)
    }
}

/// Average loudness score (0-100) for a range from one-second RMS levels in dBFS.
fn loudness_score(levels: &[f32], clip_start_ms: u64, start_ms: u64, end_ms: u64) -> f32 {
    if levels.is_empty() || end_ms <= start_ms {
        return 0.0;
    }
    let first = (start_ms.saturating_sub(clip_start_ms) / 1000) as usize;
    let last = ((end_ms - 1).saturating_sub(clip_start_ms) / 1000) as usize;
    let last = last.min(levels.len() - 1);
    let mut sum = 0.0_f64;
    let mut count = 0_u32;
    for idx in first..=last {
        if let Some(db) = levels.get(idx) {
            let db = if db.is_finite() { *db as f64 } else { -120.0 };
            sum += 10_f64.powf(db / 10.0);
            count += 1;
        }
    }
    if count == 0 {
        return 0.0;
    }
    let avg_db = 10.0 * (sum / count as f64).max(1e-12).log10();
    (((avg_db + 40.0) / 28.0 * 100.0).clamp(0.0, 100.0)) as f32
}

/// Boundary score: both ends on a sentence boundary is best.
fn boundary_score(starts: bool, ends: bool) -> f32 {
    match (starts, ends) {
        (true, true) => 100.0,
        (true, false) | (false, true) => 55.0,
        (false, false) => 15.0,
    }
}

/// One plain reason for a pick, built from the strongest traits.
fn describe(
    density: f32,
    starts_sentence: bool,
    ends_sentence: bool,
    loudness: f32,
    keyword_hit: bool,
) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if density >= 0.75 {
        parts.push("dense speech");
    } else if density >= 0.5 {
        parts.push("steady speech");
    }
    match (starts_sentence, ends_sentence) {
        (true, true) => parts.push("starts and ends on a full sentence"),
        (true, false) => parts.push("starts on a full sentence"),
        (false, true) => parts.push("ends on a full sentence"),
        _ => {}
    }
    if keyword_hit {
        parts.push("matches your keyword");
    } else if loudness >= 65.0 {
        parts.push("strong audio");
    } else if loudness >= 35.0 {
        parts.push("steady audio");
    }
    if parts.is_empty() {
        parts.push("good speech length");
    }
    parts.truncate(3);
    parts.join(", ")
}

fn overlap_fraction(a: (u64, u64), b: (u64, u64)) -> f32 {
    let start = a.0.max(b.0);
    let end = a.1.min(b.1);
    if end <= start {
        return 0.0;
    }
    let shorter = (a.1 - a.0).min(b.1 - b.0).max(1);
    (end - start) as f32 / shorter as f32
}

fn first_line(text: &str) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() > 120 {
        let cut: String = clean.chars().take(117).collect();
        format!("{cut}…")
    } else {
        clean
    }
}

/// Score transcript speech segments against one-second audio energy levels.
/// Segment times and returned picks use source-file milliseconds.
pub(crate) fn evaluate(
    segments: &[TranscriptSegment],
    clip_start_ms: u64,
    clip_end_ms: u64,
    levels: &[f32],
    keyword: Option<&str>,
) -> HighlightOutcome {
    let duration_ms = clip_end_ms.saturating_sub(clip_start_ms);
    let keyword = keyword
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);

    if duration_ms < MIN_MS {
        return empty_outcome(
            "tooShort",
            "This video is too short for a highlight. Each highlight needs 15 to 60 seconds.",
            duration_ms,
            keyword,
        );
    }

    let raw_text = segments
        .iter()
        .take(MAX_SEGMENTS)
        .any(|segment| !segment.text.trim().is_empty() && segment.end_ms > segment.start_ms);
    if !raw_text {
        return empty_outcome(
            "noTranscript",
            "No transcript for this video yet. Make one with the local Whisper pack to find highlights.",
            duration_ms,
            keyword,
        );
    }
    let has_speech = segments
        .iter()
        .take(MAX_SEGMENTS)
        .any(|segment| segment.end_ms > segment.start_ms && speech_text(&segment.text));
    if !has_speech {
        return empty_outcome(
            "noSpeech",
            "The transcript has no speech words, only silence or sound markers. Nothing was found to highlight.",
            duration_ms,
            keyword,
        );
    }

    let mut segs: Vec<TranscriptSegment> = segments
        .iter()
        .take(MAX_SEGMENTS)
        .filter_map(|segment| {
            let text = segment.text.trim();
            if text.is_empty() || segment.end_ms <= segment.start_ms || !speech_text(text) {
                return None;
            }
            let start = segment.start_ms.max(clip_start_ms);
            let end = segment.end_ms.min(clip_end_ms);
            (end > start).then(|| TranscriptSegment {
                start_ms: start,
                end_ms: end,
                text: text.to_string(),
            })
        })
        .collect();
    segs.sort_by_key(|segment| segment.start_ms);
    if segs.is_empty() {
        return empty_outcome(
            "noSpeech",
            "The transcript has no speech inside the selected clip.",
            duration_ms,
            keyword,
        );
    }

    let normalized: Vec<String> = segs.iter().map(|segment| normalize(&segment.text)).collect();
    if let Some(needle) = keyword.as_deref() {
        let needle = normalize(needle);
        if !normalized.iter().any(|text| text.contains(&needle)) {
            return empty_outcome(
                "noKeyword",
                format!(
                    "No highlight matched \"{}\". Try another keyword or leave it empty.",
                    needle
                ),
                duration_ms,
                keyword,
            );
        }
    }

    if levels.is_empty() {
        return empty_outcome(
            "noSpeech",
            "This clip has no sound, so XEN could not find speech highlights.",
            duration_ms,
            keyword,
        );
    }

    let total_speech: u64 = segs
        .iter()
        .map(|segment| segment.end_ms - segment.start_ms)
        .sum();
    if total_speech < MIN_MS {
        return empty_outcome(
            "noSpeech",
            "There is not enough speech for a 15 to 60 second highlight. Make a longer video or check the transcript.",
            duration_ms,
            keyword,
        );
    }

    // Prefix sums of speech time make density checks constant time per candidate.
    let mut prefix = Vec::with_capacity(segs.len() + 1);
    prefix.push(0_u64);
    for segment in &segs {
        prefix.push(prefix.last().copied().unwrap_or(0) + (segment.end_ms - segment.start_ms));
    }
    let count = segs.len();
    let needle = keyword.as_deref().map(normalize);

    let mut candidates: Vec<HighlightPick> = Vec::new();
    let mut scanned = 0_usize;
    'outer: for i in 0..count {
        for j in i..count {
            let start_ms = segs[i].start_ms;
            let end_ms = segs[j].end_ms;
            let length = end_ms.saturating_sub(start_ms);
            if length > MAX_MS {
                break;
            }
            if length < MIN_MS {
                continue;
            }
            scanned += 1;
            if scanned > 40_000 {
                break 'outer;
            }
            if let Some(needle) = needle.as_deref() {
                let mut matched = false;
                for text in normalized.iter().take(j + 1).skip(i) {
                    if text.contains(needle) {
                        matched = true;
                        break;
                    }
                }
                if !matched {
                    // A phrase can also span two segments when the keyword has spaces.
                    let joined = normalized[i..=j].join(" ");
                    if !joined.contains(needle) {
                        continue;
                    }
                }
            }
            let Some(length_part) = length_score(length) else {
                continue;
            };
            let speech = prefix[j + 1] - prefix[i];
            let density = (speech as f32 / length as f32).clamp(0.0, 1.0);
            let starts_sentence = i == 0
                || sentence_end(&segs[i - 1].text)
                || segs[i].start_ms.saturating_sub(segs[i - 1].end_ms) >= 700;
            let ends_sentence = j + 1 == count
                || sentence_end(&segs[j].text)
                || segs[j + 1].start_ms.saturating_sub(segs[j].end_ms) >= 700;
            let density_part = (density / 0.8 * 100.0).clamp(0.0, 100.0);
            let boundary_part = boundary_score(starts_sentence, ends_sentence);
            let loud_part = loudness_score(levels, clip_start_ms, start_ms, end_ms);
            let keyword_part = 100.0;
            let score = (length_part * 0.15
                + density_part * 0.30
                + boundary_part * 0.20
                + loud_part * 0.20
                + keyword_part * 0.15)
                .round()
                .clamp(0.0, 100.0) as u8;
            let reason = describe(
                density,
                starts_sentence,
                ends_sentence,
                loud_part,
                needle.is_some(),
            );
            candidates.push(HighlightPick {
                start_ms,
                end_ms,
                score,
                first_line: first_line(&segs[i].text),
                reason,
            });
        }
    }

    if candidates.is_empty() {
        return empty_outcome(
            "noSpeech",
            "No speech range of 15 to 60 seconds was found. Check that the transcript covers enough of the video.",
            duration_ms,
            keyword,
        );
    }

    candidates.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(a.start_ms.cmp(&b.start_ms))
    });
    let mut picks: Vec<HighlightPick> = Vec::new();
    for candidate in candidates {
        let overlaps = picks.iter().any(|pick| {
            overlap_fraction(
                (pick.start_ms, pick.end_ms),
                (candidate.start_ms, candidate.end_ms),
            ) > 0.2
        });
        if overlaps {
            continue;
        }
        picks.push(candidate);
        if picks.len() == TOP_N {
            break;
        }
    }
    let message = format!(
        "Found {} highlight {} from the local transcript and audio. Accept a pick to add it to Clip finder.",
        picks.len(),
        if picks.len() == 1 { "pick" } else { "picks" }
    );
    HighlightOutcome {
        status: "found",
        picks,
        message,
        reason: None,
        duration_ms,
        keyword,
    }
}

/// Decode one-second RMS loudness levels from the selected clip audio, streaming output.
fn analyze_levels(
    asset: &Asset,
    trim: Trim,
    cancel: &AtomicBool,
    total_ms: u64,
    progress: &Channel<ExportProgress>,
) -> Result<Vec<f32>, String> {
    if FileIdentity::read(&asset.path).ok().as_ref() != Some(&asset.identity) {
        return Err("The original video changed before the highlight search.".into());
    }
    if asset.media.audio_codec.is_none() {
        return Ok(Vec::new());
    }
    let tools = crate::engine::Tools::detect()?;
    let start = format!("{:.3}", trim.start_us as f64 / 1_000_000.0);
    let length = format!("{:.3}", (trim.end_us - trim.start_us) as f64 / 1_000_000.0);
    let filter = "aresample=8000,asetnsamples=n=8000:p=0,astats=metadata=1:reset=1:measure_perchannel=none:measure_overall=RMS_level,ametadata=mode=print:key=lavfi.astats.Overall.RMS_level:file=-";
    let mut args: Vec<String> = [
        "-v",
        "error",
        "-nostdin",
        "-ss",
        &start,
        "-t",
        &length,
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        "wav,mp3,flac,aac,mov,ogg,webm,matroska,avi,mpegts,3gp",
        "-i",
    ]
    .iter()
    .map(|value| value.to_string())
    .collect();
    args.push(format!("file:{}", asset.path.to_string_lossy()));
    args.extend(
        [
            "-map", "0:a:0", "-vn", "-af", filter, "-f", "null", "-",
        ]
        .iter()
        .map(|value| value.to_string()),
    );
    let total_secs = total_ms.div_ceil(1000).max(1) as usize;
    let mut levels: Vec<f32> = Vec::new();
    let mut last_percent = 0_u8;
    let _ = progress.send(ExportProgress {
        phase: "Reading audio energy".into(),
        percent: 0,
    });
    run_worker(
        &tools.root.join("ffmpeg.exe"),
        &args,
        None,
        cancel,
        Some(std::time::Duration::from_secs(1800)),
        |line| {
            let Some(value) = line.strip_prefix("lavfi.astats.Overall.RMS_level=") else {
                return;
            };
            if levels.len() >= MAX_LEVELS {
                return;
            }
            let db = value.trim().parse::<f32>().unwrap_or(f32::NEG_INFINITY);
            levels.push(if db.is_finite() { db.clamp(-120.0, 0.0) } else { -120.0 });
            let seconds = levels.len();
            let percent = ((seconds * 70) / total_secs).min(70) as u8;
            if percent > last_percent {
                last_percent = percent;
                let _ = progress.send(ExportProgress {
                    phase: format!("Reading audio energy · {seconds} of {total_secs} s"),
                    percent,
                });
            }
        },
    )?;
    Ok(levels)
}

/// Find the top 10 highlight picks for the selected clip from a local transcript and audio energy.
#[tauri::command]
pub(crate) async fn studio_highlights_find(
    segments: Vec<TranscriptSegment>,
    keyword: Option<String>,
    operation_id: Option<u32>,
    progress: Channel<ExportProgress>,
    app: AppHandle,
    state: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<HighlightOutcome, String> {
    require_sequence_worker()?;
    let work = studio.begin(state.inner(), operation_id)?;
    let (asset, trim, clip_start_ms, clip_end_ms, source_name) = {
        let session = studio.session()?;
        let clip = session.clip().ok_or("Open a video in Studio first.")?;
        let asset = session
            .asset_for(clip)
            .ok_or_else(|| format!("Locate {} before finding highlights.", clip.source_name))?
            .clone();
        let start = (clip.trim.start_us / 1000).max(0) as u64;
        let end = (clip.trim.end_us / 1000).max(0) as u64;
        (asset, clip.trim, start, end, clip.source_name.clone())
    };
    let duration_ms = clip_end_ms.saturating_sub(clip_start_ms);
    let cancel = Arc::clone(&work.cancel);
    let keyword_clean = keyword
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    tauri::async_runtime::spawn_blocking(move || {
        let outcome = if duration_ms < MIN_MS {
            empty_outcome(
                "tooShort",
                "This video is too short for a highlight. Each highlight needs 15 to 60 seconds.",
                duration_ms,
                keyword_clean.clone(),
            )
        } else if segments
            .iter()
            .all(|segment| segment.text.trim().is_empty() || segment.end_ms <= segment.start_ms)
        {
            empty_outcome(
                "noTranscript",
                "No transcript for this video yet. Make one with the local Whisper pack to find highlights.",
                duration_ms,
                keyword_clean.clone(),
            )
        } else {
            let levels = analyze_levels(&asset, trim, &cancel, duration_ms, &progress)?;
            if cancel.load(Ordering::Acquire) {
                return Err(CANCELLED.to_string());
            }
            let _ = progress.send(ExportProgress {
                phase: "Scoring highlights".into(),
                percent: 80,
            });
            let outcome = evaluate(
                &segments,
                clip_start_ms,
                clip_end_ms,
                &levels,
                keyword_clean.as_deref(),
            );
            let _ = progress.send(ExportProgress {
                phase: "Highlights ready".into(),
                percent: 100,
            });
            outcome
        };
        let identity = app.state::<crate::identity::Identity>();
        let actor = format!(
            "studio ({})",
            crate::identity::signed_in_email(&identity)
                .ok()
                .flatten()
                .unwrap_or_else(|| "local user".into())
        );
        let keyword_note = outcome
            .keyword
            .as_deref()
            .map(|value| format!(" Keyword: {value}."))
            .unwrap_or_default();
        let detail = match outcome.picks.first() {
            Some(top) => format!(
                "Found {} pick(s) for {} (top score {} of 100, {} to {} ms).{}",
                outcome.picks.len(),
                source_name,
                top.score,
                top.start_ms,
                top.end_ms,
                keyword_note
            ),
            None => format!(
                "No picks for {}. Reason: {}. {}{}",
                source_name,
                outcome.reason.unwrap_or("unknown"),
                outcome.message,
                keyword_note
            ),
        };
        crate::admin::audit(&app, &actor, "studio highlights", &detail);
        Ok(outcome)
    })
    .await
    .map_err(|_| "The highlight search stopped unexpectedly.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(start_ms: u64, end_ms: u64, text: &str) -> TranscriptSegment {
        TranscriptSegment {
            start_ms,
            end_ms,
            text: text.to_string(),
        }
    }

    fn levels(seconds: u64, db: f32) -> Vec<f32> {
        vec![db; seconds as usize]
    }

    /// Two sentences of speech followed by a long quiet gap.
    fn sample_segments() -> Vec<TranscriptSegment> {
        let mut rows = Vec::new();
        let mut at = 0_u64;
        for index in 0..12 {
            rows.push(segment(
                at,
                at + 4_000,
                &format!("Sentence number {index} talks about the zoo animals."),
            ));
            at += 5_000;
        }
        rows
    }

    #[test]
    fn picks_keep_length_between_15_and_60_seconds() {
        let segments = sample_segments();
        let outcome = evaluate(
            &segments,
            0,
            120_000,
            &levels(120, -20.0),
            None,
        );
        assert_eq!(outcome.status, "found");
        assert!(!outcome.picks.is_empty());
        for pick in &outcome.picks {
            let length = pick.end_ms - pick.start_ms;
            assert!(length >= MIN_MS, "pick too short: {length}");
            assert!(length <= MAX_MS, "pick too long: {length}");
            assert!(pick.score <= 100);
            assert!(!pick.first_line.is_empty());
            assert!(!pick.reason.is_empty());
        }
        assert_eq!(length_score(14_999), None);
        assert_eq!(length_score(60_001), None);
        assert!(length_score(30_000).unwrap() > length_score(15_000).unwrap());
    }

    #[test]
    fn sentence_boundaries_raise_the_score() {
        let rows = vec![
            segment(0, 10_000, "First sentence ends properly."),
            segment(10_000, 20_000, "second clause without punctuation"),
            segment(20_000, 35_000, "Third part keeps going until the end of the clip."),
            segment(35_000, 50_000, "Another sentence finishes with a stop."),
        ];
        let outcome = evaluate(&rows, 0, 50_000, &levels(50, -20.0), None);
        assert_eq!(outcome.status, "found");
        let best = &outcome.picks[0];
        assert_eq!(best.start_ms, 0);
        assert_eq!(best.end_ms, 35_000);
        assert!(best.reason.contains("starts and ends on a full sentence"), "{}", best.reason);
        assert!(best.score >= 90, "score {}", best.score);

        // Boundary checks: punctuation decides a sentence end, with quotes allowed after it.
        assert!(sentence_end("This sentence is complete."));
        assert!(sentence_end("She asked, \"Is the zoo open?\""));
        assert!(!sentence_end("this clause keeps going without a stop"));
        assert!(boundary_score(true, true) > boundary_score(true, false));
        assert!(boundary_score(true, false) > boundary_score(false, false));
        // A mid-sentence candidate gets a lower boundary score than the top pick.
        let middle = evaluate(&rows, 0, 35_000, &levels(35, -20.0), None);
        let partial = middle
            .picks
            .iter()
            .find(|pick| pick.start_ms == 0 && pick.end_ms == 20_000 || pick.end_ms == 35_000)
            .map(|pick| pick.score)
            .unwrap();
        assert!(partial <= best.score);
    }

    #[test]
    fn dense_speech_scores_higher_than_sparse_speech() {
        let mut dense = Vec::new();
        for index in 0..9 {
            let start = index * 5_000;
            dense.push(segment(
                start,
                start + 4_900,
                &format!("Complete sentence number {index} with a lot of talking."),
            ));
        }
        let mut sparse = Vec::new();
        for index in 0..5 {
            let start = index * 10_000;
            sparse.push(segment(
                start,
                start + 3_200,
                &format!("Complete sentence number {index} with a lot of talking."),
            ));
        }
        let dense_outcome = evaluate(&dense, 0, 45_000, &levels(45, -20.0), None);
        let sparse_outcome = evaluate(&sparse, 0, 45_000, &levels(45, -20.0), None);
        assert_eq!(dense_outcome.status, "found");
        assert_eq!(sparse_outcome.status, "found");
        assert!(
            dense_outcome.picks[0].score > sparse_outcome.picks[0].score,
            "dense {} vs sparse {}",
            dense_outcome.picks[0].score,
            sparse_outcome.picks[0].score
        );
        assert!(dense_outcome.picks[0].reason.contains("dense speech"));
    }

    #[test]
    fn keyword_filters_picks_and_explains_no_match() {
        let segments = vec![
            segment(0, 10_000, "A calm morning at the beach."),
            segment(10_000, 20_000, "The zoo opens its gates for visitors."),
            segment(20_000, 30_000, "The zoo animals rest in the shade."),
        ];
        let outcome = evaluate(&segments, 0, 30_000, &levels(30, -20.0), Some("zoo"));
        assert_eq!(outcome.status, "found");
        assert!(!outcome.picks.is_empty());
        for pick in &outcome.picks {
            let text = segments
                .iter()
                .filter(|row| row.start_ms >= pick.start_ms && row.end_ms <= pick.end_ms)
                .map(|row| row.text.to_lowercase())
                .collect::<Vec<_>>()
                .join(" ");
            assert!(text.contains("zoo"), "pick {} misses the keyword: {text}", pick.start_ms);
            assert!(pick.reason.contains("matches your keyword"));
        }
        let missing = evaluate(&segments, 0, 30_000, &levels(30, -20.0), Some("spaceship"));
        assert_eq!(missing.status, "empty");
        assert_eq!(missing.reason, Some("noKeyword"));
        assert!(missing.message.contains("spaceship"));
    }

    #[test]
    fn empty_results_explain_why() {
        let no_transcript = evaluate(&[], 0, 60_000, &levels(60, -20.0), None);
        assert_eq!(no_transcript.status, "empty");
        assert_eq!(no_transcript.reason, Some("noTranscript"));
        assert!(no_transcript.message.contains("No transcript"));
        assert!(no_transcript.picks.is_empty());

        let too_short = evaluate(&sample_segments(), 0, 10_000, &levels(10, -20.0), None);
        assert_eq!(too_short.status, "empty");
        assert_eq!(too_short.reason, Some("tooShort"));
        assert!(too_short.message.contains("too short"));

        let short_speech = vec![segment(0, 4_000, "A very short line of speech.")];
        let no_speech = evaluate(&short_speech, 0, 30_000, &levels(30, -20.0), None);
        assert_eq!(no_speech.status, "empty");
        assert_eq!(no_speech.reason, Some("noSpeech"));
        assert!(no_speech.message.contains("not enough speech"));

        let silent = evaluate(&sample_segments(), 0, 120_000, &[], None);
        assert_eq!(silent.status, "empty");
        assert_eq!(silent.reason, Some("noSpeech"));
        assert!(silent.message.contains("no sound"));

        let outside = vec![segment(0, 30_000, "Speech that sits before the clip window.")];
        let no_window = evaluate(&outside, 120_000, 180_000, &levels(60, -20.0), None);
        assert_eq!(no_window.status, "empty");
        assert_eq!(no_window.reason, Some("noSpeech"));

        // Whisper sound markers are not speech words and must not produce picks.
        let markers = vec![
            segment(0, 32_000, "[BLANK_AUDIO]"),
            segment(32_000, 64_000, "[MUSIC]"),
            segment(64_000, 96_000, "(silence)"),
        ];
        let marker_outcome = evaluate(&markers, 0, 96_000, &levels(96, -30.0), None);
        assert_eq!(marker_outcome.status, "empty");
        assert_eq!(marker_outcome.reason, Some("noSpeech"));
        assert!(marker_outcome.message.contains("sound markers"));
        assert!(!speech_text("[BLANK_AUDIO]"));
        assert!(!speech_text("♪ ♪"));
        assert!(speech_text("[MUSIC] hello there."));
    }

    #[test]
    fn picks_are_ten_or_fewer_and_do_not_overlap() {
        let mut rows = Vec::new();
        let mut at = 0_u64;
        for index in 0..60 {
            rows.push(segment(
                at,
                at + 4_000,
                &format!("Complete sentence number {index} explains the scene clearly."),
            ));
            at += 5_000;
        }
        let outcome = evaluate(&rows, 0, at, &levels(at / 1000, -20.0), None);
        assert_eq!(outcome.status, "found");
        assert_eq!(outcome.picks.len(), 10);
        for (index, pick) in outcome.picks.iter().enumerate() {
            for earlier in outcome.picks.iter().take(index) {
                assert!(
                    overlap_fraction(
                        (pick.start_ms, pick.end_ms),
                        (earlier.start_ms, earlier.end_ms)
                    ) <= 0.2
                );
            }
            if index > 0 {
                assert!(pick.score <= outcome.picks[index - 1].score);
            }
            assert!(pick.end_ms - pick.start_ms >= MIN_MS);
            assert!(pick.end_ms - pick.start_ms <= MAX_MS);
        }
    }
}
