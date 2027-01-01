//! Transcript actions: cut time ranges (from a selected transcript range, filler words or
//! long pauses) out of the selected clip, keeping the surrounding video as clips.

use super::*;

const MAX_CUTS: usize = 500;
const SILENCE_DB: f32 = -40.0;
const BIN_MS: u64 = 20;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CutRange {
    start_ms: u64,
    end_ms: u64,
}

#[tauri::command]
pub(crate) fn studio_transcript_cut(
    ranges: Vec<CutRange>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    session.cut_selected_ranges(&ranges)?;
    Ok(session.view())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PauseCutResult {
    view: View,
    cuts: usize,
    removed_ms: u64,
}

#[tauri::command]
pub(crate) async fn studio_pause_cut(
    min_pause_ms: u64,
    keep_ms: u64,
    operation_id: Option<u32>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<PauseCutResult, String> {
    require_sequence_worker()?;
    if !(200..=10_000).contains(&min_pause_ms) {
        return Err("Choose a pause length from 0.2 to 10 seconds.".into());
    }
    if keep_ms > 1_000 {
        return Err("Keep at most one second of silence beside the speech.".into());
    }
    let work = studio.begin(&app, operation_id)?;
    let (clip_id, asset, trim) = {
        let session = studio.session()?;
        let clip = session.clip().ok_or("Select a clip first.")?;
        let asset = session
            .asset_for(clip)
            .cloned()
            .ok_or("Locate the source video before removing pauses.")?;
        (clip.id, asset, clip.trim)
    };
    let cancel = Arc::clone(&work.cancel);
    let ranges = tauri::async_runtime::spawn_blocking(move || {
        detect_pauses(&asset, trim, min_pause_ms, keep_ms, &cancel)
    })
    .await
    .map_err(|_| "The pause check stopped unexpectedly.")??;
    let mut session = studio.session()?;
    if session.clip().is_none_or(|clip| clip.id != clip_id) {
        return Err("The selected clip changed. Run the pause check again.".into());
    }
    if ranges.is_empty() {
        return Ok(PauseCutResult {
            view: session.view(),
            cuts: 0,
            removed_ms: 0,
        });
    }
    let removed_ms: u64 = ranges.iter().map(|r| r.end_ms - r.start_ms).sum();
    let cuts = ranges.len();
    session.cut_selected_ranges(&ranges)?;
    Ok(PauseCutResult {
        view: session.view(),
        cuts,
        removed_ms,
    })
}

fn detect_pauses(
    asset: &Asset,
    trim: Trim,
    min_pause_ms: u64,
    keep_ms: u64,
    cancel: &AtomicBool,
) -> Result<Vec<CutRange>, String> {
    if FileIdentity::read(&asset.path).ok().as_ref() != Some(&asset.identity) {
        return Err("The original video changed before the pause check.".into());
    }
    if asset.media.audio_codec.is_none() {
        return Err("This clip has no sound, so pauses cannot be found.".into());
    }
    let tools = crate::engine::Tools::detect()?;
    let start = format!("{:.3}", trim.start_us as f64 / 1_000_000.0);
    let length = format!("{:.3}", (trim.end_us - trim.start_us) as f64 / 1_000_000.0);
    let filter = "aresample=16000,asetnsamples=n=320:p=0,astats=metadata=1:reset=1:measure_perchannel=none:measure_overall=Peak_level,ametadata=mode=print:key=lavfi.astats.Overall.Peak_level:file=-";
    let mut args: Vec<String> = [
        "-v", "error", "-nostdin", "-ss", &start, "-t", &length, "-protocol_whitelist", "file",
        "-format_whitelist", "wav,mp3,flac,aac,mov,ogg,webm,matroska,avi,mpegts,3gp", "-i",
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
    let mut levels: Vec<f32> = Vec::new();
    run_worker(
        &tools.root.join("ffmpeg.exe"),
        &args,
        None,
        cancel,
        Some(std::time::Duration::from_secs(600)),
        |line| {
            if let Some(db) = line
                .strip_prefix("lavfi.astats.Overall.Peak_level=")
                .and_then(|value| value.trim().parse::<f32>().ok())
            {
                levels.push(db);
            }
        },
    )?;
    pause_ranges_from_levels(&levels, trim, min_pause_ms, keep_ms)
}

/// Turn 20 ms peak levels (dB) of the selected trim into cut ranges in source time.
fn pause_ranges_from_levels(
    levels: &[f32],
    trim: Trim,
    min_pause_ms: u64,
    keep_ms: u64,
) -> Result<Vec<CutRange>, String> {
    if levels.is_empty() {
        return Err("No audio was decoded from the selected clip.".into());
    }
    let loud = |db: &f32| db.is_finite() && *db > SILENCE_DB;
    if !levels.iter().any(loud) {
        return Err("No speech was found in the clip's sound, so there are no pauses to remove.".into());
    }
    let total_ms = levels.len() as u64 * BIN_MS;
    let base_ms = (trim.start_us / 1000) as u64;
    let mut ranges: Vec<CutRange> = Vec::new();
    let mut index = 0usize;
    while index < levels.len() {
        if loud(&levels[index]) {
            index += 1;
            continue;
        }
        let start_bin = index;
        while index < levels.len() && !loud(&levels[index]) {
            index += 1;
        }
        let silence_start = start_bin as u64 * BIN_MS;
        let silence_end = index as u64 * BIN_MS;
        if silence_end - silence_start < min_pause_ms {
            continue;
        }
        let (cut_start, cut_end) = if start_bin == 0 {
            (0, silence_end.saturating_sub(keep_ms))
        } else if index == levels.len() {
            (silence_start + keep_ms, total_ms)
        } else {
            (silence_start + keep_ms, silence_end.saturating_sub(keep_ms))
        };
        if cut_end > cut_start && cut_end - cut_start >= 80 {
            ranges.push(CutRange {
                start_ms: base_ms + cut_start,
                end_ms: base_ms + cut_end,
            });
        }
    }
    Ok(ranges)
}

/// Merge overlapping or touching cut ranges that are already inside one clip's trim.
fn merge_cuts(cuts: &mut Vec<(i64, i64)>) {
    cuts.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::with_capacity(cuts.len());
    for &(start, end) in cuts.iter() {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    *cuts = merged;
}

/// Keep the parts of `start..end` that are outside the merged cut ranges.
fn kept_pieces(start: i64, end: i64, cuts: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut pieces = Vec::new();
    let mut cursor = start;
    for &(cut_start, cut_end) in cuts {
        if cut_start > cursor {
            pieces.push((cursor, cut_start.min(end)));
        }
        cursor = cursor.max(cut_end);
        if cursor >= end {
            break;
        }
    }
    if cursor < end {
        pieces.push((cursor, end));
    }
    pieces
}

impl Session {
    fn cut_selected_ranges(&mut self, ranges: &[CutRange]) -> Result<(), String> {
        let previous_project = self.project.clone().ok_or("Import a video first.")?;
        if ranges.is_empty() {
            return Err("Select at least one transcript range to cut.".into());
        }
        if ranges.len() > MAX_CUTS {
            return Err(format!(
                "Cut {MAX_CUTS} ranges or fewer at once, then cut again."
            ));
        }
        let index = self.selected;
        let clip = previous_project
            .clips
            .get(index)
            .cloned()
            .ok_or("Select a clip to cut.")?;
        let asset = self
            .asset_for(&clip)
            .cloned()
            .ok_or("Locate the source video before cutting.")?;
        let trim = clip.trim;
        let boundary = |time_us: i64| -> Result<i64, String> {
            if time_us <= trim.start_us {
                return Ok(trim.start_us);
            }
            if time_us >= trim.end_us {
                return Ok(trim.end_us);
            }
            Ok(asset
                .snap(Trim {
                    start_us: trim.start_us,
                    end_us: time_us,
                })?
                .end_us)
        };
        let mut cuts: Vec<(i64, i64)> = Vec::new();
        for (number, range) in ranges.iter().enumerate() {
            let position = number + 1;
            if range.end_ms <= range.start_ms {
                return Err(format!(
                    "Cut {position}: the end time must be after the start time."
                ));
            }
            let raw_start = (range.start_ms as i128) * 1000;
            let raw_end = (range.end_ms as i128) * 1000;
            if raw_end <= trim.start_us as i128 || raw_start >= trim.end_us as i128 {
                continue;
            }
            let start_us = raw_start.clamp(trim.start_us as i128, trim.end_us as i128) as i64;
            let end_us = raw_end.clamp(trim.start_us as i128, trim.end_us as i128) as i64;
            let snapped_start = boundary(start_us)?;
            let snapped_end = boundary(end_us)?;
            if snapped_start < snapped_end {
                cuts.push((snapped_start, snapped_end));
            }
        }
        if cuts.is_empty() {
            return Err("Nothing to cut: this range is outside the selected clip.".into());
        }
        merge_cuts(&mut cuts);
        let kept = kept_pieces(trim.start_us, trim.end_us, &cuts);
        let mut next = previous_project.clone();
        let total_clips = previous_project.clips.len() - 1 + kept.len();
        if total_clips > MAX_CLIPS {
            return Err(format!(
                "This cut would make more than {MAX_CLIPS} clips. Remove some clips or cut fewer ranges at once."
            ));
        }
        let mut new_index = index;
        if kept.is_empty() {
            if previous_project.clips.len() <= 1 {
                return Err(
                    "Keep at least one frame of the video. A project needs one clip or more."
                        .into(),
                );
            }
            next.clips.remove(index);
            next.transitions
                .retain(|item| item.left != clip.id && item.right != clip.id);
            new_index = index.min(next.clips.len() - 1);
        } else {
            let mut pieces = Vec::with_capacity(kept.len());
            for (piece_index, (start_us, end_us)) in kept.into_iter().enumerate() {
                let mut piece = clip.clone();
                piece.trim = Trim { start_us, end_us };
                if piece_index > 0 {
                    piece.id = Uuid::new_v4();
                }
                pieces.push(piece);
            }
            if pieces.len() > 1 {
                next.transitions
                    .retain(|item| item.left != clip.id && item.right != clip.id);
            }
            next.clips.splice(index..=index, pieces);
        }
        next.upgrade_capacity();
        validate_project(&next)?;
        let previous_selected = self.selected;
        self.project = Some(next);
        self.selected = new_index;
        self.record_edit(Some(previous_project), previous_selected);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_cuts_merge_and_keep_outer_pieces() {
        let mut cuts = vec![(2_000_000, 4_000_000), (3_500_000, 6_000_000), (8_000_000, 9_000_000)];
        merge_cuts(&mut cuts);
        assert_eq!(cuts, vec![(2_000_000, 6_000_000), (8_000_000, 9_000_000)]);
        assert_eq!(
            kept_pieces(0, 10_000_000, &cuts),
            vec![(0, 2_000_000), (6_000_000, 8_000_000), (9_000_000, 10_000_000)]
        );
    }

    #[test]
    fn pauses_are_found_from_sound_levels() {
        // 1.5 s speech, 3 s silence, 1 s speech, 2 s silence, 0.8 s speech.
        let levels: Vec<f32> = std::iter::repeat(-12.0_f32)
            .take(75)
            .chain(std::iter::repeat(f32::NEG_INFINITY).take(150))
            .chain(std::iter::repeat(-15.0_f32).take(50))
            .chain(std::iter::repeat(-80.0_f32).take(100))
            .chain(std::iter::repeat(-10.0_f32).take(40))
            .collect();
        let trim = Trim { start_us: 2_000_000, end_us: 17_300_000 };
        let ranges = pause_ranges_from_levels(&levels, trim, 800, 200).unwrap();
        assert_eq!(
            ranges.iter().map(|r| (r.start_ms, r.end_ms)).collect::<Vec<_>>(),
            vec![(3_700, 6_300), (7_700, 9_300)]
        );
        // Leading and trailing silence keep a margin beside the speech.
        let edges: Vec<f32> = std::iter::repeat(-90.0_f32)
            .take(100)
            .chain(std::iter::repeat(-12.0_f32).take(100))
            .chain(std::iter::repeat(-90.0_f32).take(100))
            .collect();
        let ranges = pause_ranges_from_levels(&edges, trim, 800, 200).unwrap();
        assert_eq!(
            ranges.iter().map(|r| (r.start_ms, r.end_ms)).collect::<Vec<_>>(),
            vec![(2_000, 3_800), (6_200, 8_000)]
        );
        // Short gaps are kept, and a silent clip has no speech to keep.
        let short: Vec<f32> = std::iter::repeat(-12.0_f32)
            .take(40)
            .chain(std::iter::repeat(-90.0_f32).take(20))
            .chain(std::iter::repeat(-12.0_f32).take(40))
            .collect();
        assert!(pause_ranges_from_levels(&short, trim, 800, 200).unwrap().is_empty());
        let silent = vec![-90.0_f32; 100];
        assert!(pause_ranges_from_levels(&silent, trim, 800, 200).is_err());
    }

    #[test]
    fn cuts_at_the_edges_leave_one_side_or_nothing() {
        let mut cuts = vec![(0, 2_000_000)];
        merge_cuts(&mut cuts);
        assert_eq!(kept_pieces(0, 5_000_000, &cuts), vec![(2_000_000, 5_000_000)]);
        let mut cuts = vec![(3_000_000, 5_000_000)];
        merge_cuts(&mut cuts);
        assert_eq!(kept_pieces(0, 5_000_000, &cuts), vec![(0, 3_000_000)]);
        let mut cuts = vec![(0, 5_000_000)];
        merge_cuts(&mut cuts);
        assert!(kept_pieces(0, 5_000_000, &cuts).is_empty());
        let mut cuts = vec![(1_000_000, 2_000_000), (2_000_000, 3_000_000)];
        merge_cuts(&mut cuts);
        assert_eq!(cuts, vec![(1_000_000, 3_000_000)]);
    }
}
