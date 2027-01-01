//! Clip finder: export marked highlight ranges from the selected clip as separate clips
//! in vertical, square and wide formats.

use super::*;
use crate::{admin, Tools};

const MAX_HIGHLIGHTS: usize = 100;
const MAX_RANGE_MS: u64 = 3_600_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct HighlightRange {
    #[serde(default)]
    name: String,
    start_ms: u64,
    end_ms: u64,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub(crate) enum ClipExportResult {
    Saved {
        folder: String,
        files: Vec<String>,
        bytes: u64,
    },
    Cancelled,
}

fn preset_label(preset: ExportPreset) -> &'static str {
    match preset {
        ExportPreset::Vertical => "vertical",
        ExportPreset::Square => "square",
        ExportPreset::Widescreen => "widescreen",
        _ => "clip",
    }
}

/// Keep a short file-name-safe part. Spaces become dashes; other symbols are dropped.
pub(super) fn label_part(input: &str, fallback: &str) -> String {
    let mut clean = String::new();
    for ch in input.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            clean.push(ch);
        } else if ch.is_whitespace() {
            clean.push('-');
        }
        if clean.len() >= 32 {
            break;
        }
    }
    let clean = clean.trim_matches('-').to_string();
    if clean.is_empty() {
        fallback.to_string()
    } else {
        clean
    }
}

fn clip_filename(source_stem: &str, label: &str, index: usize, preset: ExportPreset) -> String {
    let fallback = format!("highlight-{}", index + 1);
    format!(
        "XEN-{}-{}-{}.mp4",
        label_part(source_stem, "video"),
        label_part(label, &fallback),
        preset_label(preset)
    )
}

/// Pick a file name that does not exist yet. Existing files are never replaced.
fn unique_destination(folder: &Path, name: &str) -> PathBuf {
    let first = folder.join(name);
    if fs::symlink_metadata(&first).is_err() {
        return first;
    }
    let stem = name.strip_suffix(".mp4").unwrap_or(name);
    for n in 2..=999 {
        let candidate = folder.join(format!("{stem}-{n}.mp4"));
        if fs::symlink_metadata(&candidate).is_err() {
            return candidate;
        }
    }
    first
}

/// Check the highlight ranges and align them to video frames of the selected source.
fn prepare_ranges(asset: &Asset, ranges: &[HighlightRange]) -> Result<Vec<(String, Trim)>, String> {
    if ranges.is_empty() {
        return Err("Add at least one highlight range first.".into());
    }
    if ranges.len() > MAX_HIGHLIGHTS {
        return Err(format!(
            "Add {MAX_HIGHLIGHTS} clip ranges or fewer, then export again."
        ));
    }
    let duration_ms = asset.media.duration_us / 1000;
    ranges
        .iter()
        .enumerate()
        .map(|(index, range)| {
            let number = index + 1;
            if range.end_ms <= range.start_ms {
                return Err(format!(
                    "Highlight {number}: the end time must be after the start time."
                ));
            }
            if range.end_ms - range.start_ms > MAX_RANGE_MS {
                return Err(format!(
                    "Highlight {number}: keep each highlight at one hour or less."
                ));
            }
            if range.end_ms > duration_ms as u64 + 1 {
                return Err(format!(
                    "Highlight {number}: the end time is past the end of the video."
                ));
            }
            let trim = asset.snap(Trim {
                start_us: (range.start_ms as i64) * 1000,
                end_us: (range.end_ms as i64) * 1000,
            })?;
            Ok((label_part(&range.name, &format!("highlight-{number}")), trim))
        })
        .collect()
}

async fn choose_folder(window: &WebviewWindow) -> Result<Option<PathBuf>, String> {
    let (send, recv) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .file()
        .set_parent(window)
        .set_title("Choose the folder for the highlight clips")
        .pick_folder(move |path| {
            let _ = send.send(path);
        });
    let selection = recv
        .await
        .map_err(|_| "The folder picker closed unexpectedly.")?;
    selection
        .map(|path| {
            path.into_path()
                .map_err(|_| "Choose a local folder for the highlight clips.".to_string())
        })
        .transpose()
}

/// Export each marked highlight range from the selected clip as its own MP4 in each chosen format.
#[tauri::command]
pub(crate) async fn studio_clip_export(
    ranges: Vec<HighlightRange>,
    formats: Vec<ExportPreset>,
    smart_reframe: Option<bool>,
    operation_id: Option<u32>,
    progress: Channel<ExportProgress>,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Option<ClipExportResult>, String> {
    let smart_reframe = smart_reframe.unwrap_or(false);
    let work = studio.begin(&app, operation_id)?;
    if formats.is_empty() {
        return Err("Choose at least one format: vertical, square or wide.".into());
    }
    if formats.len() > 3
        || formats.iter().any(|preset| {
            !matches!(
                preset,
                ExportPreset::Vertical | ExportPreset::Square | ExportPreset::Widescreen
            )
        })
    {
        return Err("Choose only vertical, square or wide for highlight clips.".into());
    }
    require_sequence_worker()?;
    let (asset, source_name, highlights) = {
        let session = studio.session()?;
        let clip = session
            .clip()
            .ok_or("Import or open a video project first.")?;
        let asset = session
            .asset_for(clip)
            .ok_or_else(|| format!("Locate {} before exporting highlights.", clip.source_name))?
            .clone();
        let highlights = prepare_ranges(&asset, &ranges)?;
        (asset, clip.source_name.clone(), highlights)
    };
    let Some(folder) = choose_folder(&window).await? else {
        return Ok(None);
    };
    if !media::is_local(&folder) || !folder.is_dir() {
        return Err("Choose an existing folder on a local drive for the highlight clips.".into());
    }
    let source_stem = Path::new(&source_name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("video")
        .to_string();
    let folder_text = folder.to_string_lossy().into_owned();
    let audit_folder = folder_text.clone();
    let audit_app = window.app_handle().clone();
    let identity = audit_app.state::<crate::identity::Identity>();
    let actor = format!(
        "studio ({})",
        crate::identity::signed_in_email(&identity)
            .ok()
            .flatten()
            .unwrap_or_else(|| "local user".into())
    );
    let cancel = Arc::clone(&work.cancel);
    let recovery = studio.recovery.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let total = (highlights.len() * formats.len()).max(1);
        let mut files = Vec::new();
        let mut bytes_total = 0u64;
        let mut done = 0usize;
        let mut ran_paths: Vec<reframe::ReframeView> = Vec::new();
        let audit_note = |ran: &[reframe::ReframeView]| -> String {
            if !smart_reframe {
                return "off".into();
            }
            let names: Vec<&str> = formats
                .iter()
                .filter(|preset| reframe::applicable(**preset))
                .map(|preset| preset_label(*preset))
                .collect();
            if names.is_empty() {
                "off (wide stays unchanged)".into()
            } else if ran.is_empty() {
                "on but did not run".into()
            } else {
                format!("ran for {} ({})", names.join(", "), reframe::summary(ran))
            }
        };
        let audit = |outcome: &str, ran: &[reframe::ReframeView]| {
            admin::audit(
                &audit_app,
                &actor,
                "studio clip export",
                &format!("{outcome}; smart reframe: {}; folder: {audit_folder}.", audit_note(ran)),
            );
        };
        let tools = Tools::detect()?;
        for (index, (label, trim)) in highlights.iter().enumerate() {
            for preset in &formats {
                if cancel.load(Ordering::Acquire) {
                    audit("Cancelled highlight clip export", &ran_paths);
                    return Ok(Some(ClipExportResult::Cancelled));
                }
                let destination = unique_destination(
                    &folder,
                    &clip_filename(&source_stem, label, index, *preset),
                );
                let stored = destination
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let job_label = format!("{label} · {}", preset_label(*preset));
                let mut sequence = media::sequence_export::Sequence {
                    clips: vec![(asset.clone(), *trim)],
                    cards: media::composition::Composition {
                        intro: None,
                        outro: None,
                    },
                    mix: None,
                    captions: None,
                    preset: *preset,
                    fades: Vec::new(),
                    logo: None,
                    redactions: Vec::new(),
                    crop: None,
                    reframe: None,
                };
                if smart_reframe && reframe::applicable(*preset) {
                    let analysis = reframe::analyze(
                        &tools,
                        &asset,
                        *trim,
                        *preset,
                        &cancel,
                        &mut |percent| {
                            let overall = ((done * 100 + usize::from(percent)) / total).min(99) as u8;
                            let _ = progress.send(ExportProgress {
                                phase: format!("Analyzing smart reframe · {job_label}"),
                                percent: overall,
                            });
                        },
                    );
                    match analysis {
                        Ok(path) => {
                            ran_paths.push(path.clone());
                            sequence.reframe = Some(vec![path]);
                        }
                        Err(error) => {
                            if error == CANCELLED {
                                audit("Cancelled highlight clip export", &ran_paths);
                                return Ok(Some(ClipExportResult::Cancelled));
                            }
                            audit("Failed highlight clip export", &ran_paths);
                            return Err(error);
                        }
                    }
                }
                let result = export_staged(&destination, &recovery, &cancel, |staging, receipt| {
                    let mut published = |identity: FileIdentity| {
                        receipt(identity)?;
                        Ok(())
                    };
                    let mut report = |phase: &str, percent: u8| {
                        let overall = ((done * 100 + usize::from(percent)) / total).min(99) as u8;
                        let _ = progress.send(ExportProgress {
                            phase: format!("{phase} · {job_label}"),
                            percent: overall,
                        });
                    };
                    sequence.export(&destination, staging, &cancel, &mut published, &mut report)
                });
                match result {
                    Ok(bytes) => {
                        done += 1;
                        bytes_total += bytes;
                        files.push(stored);
                    }
                    Err(error) if error == CANCELLED => {
                        audit("Cancelled highlight clip export", &ran_paths);
                        return Ok(Some(ClipExportResult::Cancelled));
                    }
                    Err(error) => {
                        audit("Failed highlight clip export", &ran_paths);
                        if files.is_empty() {
                            return Err(error);
                        }
                        return Err(format!(
                            "Saved {} clip(s), then failed on {stored}: {error}",
                            files.len()
                        ));
                    }
                }
            }
        }
        let _ = progress.send(ExportProgress {
            phase: "Highlight clips saved".into(),
            percent: 100,
        });
        audit(
            &format!("Exported {} highlight clip(s) ({})", files.len(), files.join(", ")),
            &ran_paths,
        );
        Ok(Some(ClipExportResult::Saved {
            folder: folder_text,
            files,
            bytes: bytes_total,
        }))
    })
    .await
    .map_err(|_| "The highlight export worker stopped unexpectedly.")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_names_are_safe_and_readable() {
        assert_eq!(label_part("  My best: moment!  ", "x"), "My-best-moment");
        assert_eq!(label_part("***", "highlight-2"), "highlight-2");
        assert_eq!(
            clip_filename("My Video", "Opening Hook", 0, ExportPreset::Vertical),
            "XEN-My-Video-Opening-Hook-vertical.mp4"
        );
        assert_eq!(
            clip_filename("clip", "", 2, ExportPreset::Square),
            "XEN-clip-highlight-3-square.mp4"
        );
        assert_eq!(
            clip_filename("clip", "x", 0, ExportPreset::Widescreen),
            "XEN-clip-x-widescreen.mp4"
        );
    }

    #[test]
    fn existing_clip_files_are_never_replaced() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path();
        let first = unique_destination(folder, "XEN-a-b-vertical.mp4");
        assert_eq!(first.file_name().unwrap(), "XEN-a-b-vertical.mp4");
        fs::write(&first, b"first").unwrap();
        let second = unique_destination(folder, "XEN-a-b-vertical.mp4");
        assert_eq!(second.file_name().unwrap(), "XEN-a-b-vertical-2.mp4");
        fs::write(&second, b"second").unwrap();
        let third = unique_destination(folder, "XEN-a-b-vertical.mp4");
        assert_eq!(third.file_name().unwrap(), "XEN-a-b-vertical-3.mp4");
        assert_eq!(fs::read(&first).unwrap(), b"first");
    }
}
