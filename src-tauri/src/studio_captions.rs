use super::{audio, choose, media, validate_project, AppState, Project, Studio, View, CANCELLED};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fmt::Write as _,
    fs::File,
    io::{Read, Write},
    sync::atomic::Ordering,
};
use tauri::{State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

const MAX_CUES: usize = 500;
const MAX_TEXT: usize = 24 * 1024;
const MAX_FILE: u64 = 128 * 1024;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Cue {
    pub(super) id: Uuid,
    pub(super) start_ms: u64,
    pub(super) end_ms: u64,
    pub(super) text: String,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Track {
    basis: [u8; 32],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    audio_basis: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    style: Option<CaptionStyle>,
    pub(super) cues: Vec<Cue>,
}

#[derive(Clone, Copy, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum CaptionStyle {
    #[default]
    Standard,
    HighContrast,
    Top,
}

impl CaptionStyle {
    fn ass(self) -> &'static str {
        match self {
            Self::Standard => "Style: Captions,Arial,22,&H00FFFFFF,&H00FFFFFF,&H00101010,&H80101010,0,0,0,0,100,100,0,0,1,2,0,2,30,30,23,1\n",
            Self::HighContrast => "Style: Captions,Arial,25,&H00FFFFFF,&H00FFFFFF,&H20000000,&H20000000,1,0,0,0,100,100,0,0,3,4,0,2,30,30,23,1\n",
            Self::Top => "Style: Captions,Arial,22,&H00FFFFFF,&H00FFFFFF,&H00101010,&H80101010,0,0,0,0,100,100,0,0,1,2,0,8,30,30,23,1\n",
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct CaptionView {
    stale: bool,
    style: CaptionStyle,
    cues: Vec<Cue>,
}

fn basis(project: &Project) -> [u8; 32] {
    let mut hash = Sha256::new();
    for clip in &project.clips {
        hash.update(clip.id.as_bytes());
        hash.update(clip.trim.start_us.to_le_bytes());
        hash.update(clip.trim.end_us.to_le_bytes());
    }
    for card in [&project.intro, &project.outro] {
        hash.update(card.as_ref().map_or(0, |card| card.frames()).to_le_bytes());
    }
    hash.finalize().into()
}

pub(super) fn transcription_basis(project: &Project) -> Result<String, String> {
    let audio = serde_json::to_vec(&(&project.audio, &project.clips))
        .map_err(|_| "Could not record the production audio identity.")?;
    let mut hash = Sha256::new();
    hash.update(basis(project));
    hash.update(audio);
    Ok(format!("{:x}", hash.finalize()))
}

fn duration_ms(project: &Project) -> u64 {
    audio::program_samples(project) / (audio::RATE / 1000)
}

pub(super) fn preferred_style(project: &Project) -> CaptionStyle {
    project.captions.as_ref().map(|track| track.style.unwrap_or_default())
        .or_else(|| project.production.as_ref().map(|production| production.caption_style))
        .unwrap_or_default()
}

pub(super) fn view(project: &Project) -> CaptionView {
    match &project.captions {
        Some(track) => CaptionView {
            stale: !track.current(project),
            style: track.style.unwrap_or_default(),
            cues: track.cues.clone(),
        },
        None => CaptionView {
            stale: false,
            style: project.production.as_ref().map_or_default(|production| production.caption_style),
            cues: Vec::new(),
        },
    }
}

pub(super) fn refresh_portable_basis(project: &mut Project) -> Result<(), String> {
    let basis = transcription_basis(project)?;
    if let Some(track) = &mut project.captions {
        if track.audio_basis.is_some() {
            track.audio_basis = Some(basis);
        }
    }
    Ok(())
}

impl Track {
    pub(crate) fn cue_count(&self) -> usize { self.cues.len() }
    pub(super) fn current(&self, project: &Project) -> bool {
        self.basis == basis(project)
            && self.audio_basis.as_ref().is_none_or(|expected| {
                transcription_basis(project)
                    .as_ref()
                    .is_ok_and(|actual| actual == expected)
            })
    }

    pub(super) fn validate(&self, project: &Project) -> Result<(), String> {
        if self.audio_basis.as_deref().is_some_and(|hash| {
            hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit())
        }) {
            return Err("Caption audio identity is invalid.".into());
        }
        let current = self.current(project);
        validate(
            &self.cues,
            if current {
                duration_ms(project)
            } else {
                3_600_000
            },
        )
    }
}

fn validate(cues: &[Cue], limit: u64) -> Result<(), String> {
    if cues.is_empty() || cues.len() > MAX_CUES {
        return Err("A caption track requires 1 to 500 cues.".into());
    }
    let mut ids = HashSet::new();
    let mut previous = 0;
    let mut text_bytes = 0;
    for cue in cues {
        text_bytes += cue.text.len();
        if cue.id.is_nil()
            || !ids.insert(cue.id)
            || cue.end_ms <= cue.start_ms
            || cue.start_ms < previous
            || cue.end_ms > limit
        {
            return Err(
                "Caption ranges must be ordered, within the production and free of overlaps."
                    .into(),
            );
        }
        if text_bytes > MAX_TEXT
            || cue.text.len() > 512
            || cue.text.lines().count() > 4
            || cue.text.lines().any(|line| line.trim().is_empty())
            || cue.text.trim().is_empty()
            || cue.text.contains("-->")
            || cue
                .text
                .chars()
                .any(|ch| ch.is_control() && ch != '\n' && ch != '\t')
        {
            return Err("Each caption requires up to four nonempty lines of plain text within the project text limit.".into());
        }
        previous = cue.end_ms;
    }
    Ok(())
}

fn timestamp(value: &str) -> Option<u64> {
    let (clock, ms) = value.split_once(',')?;
    let mut fields = clock.split(':');
    let hours = fields.next()?;
    let minutes = fields.next()?;
    let seconds = fields.next()?;
    if fields.next().is_some()
        || hours.len() != 2
        || minutes.len() != 2
        || seconds.len() != 2
        || ms.len() != 3
    {
        return None;
    }
    fn digits(text: &str) -> Option<u64> {
        if !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        text.parse().ok()
    }
    let (hours, minutes, seconds, ms) = (
        digits(hours)?,
        digits(minutes)?,
        digits(seconds)?,
        digits(ms)?,
    );
    (minutes < 60 && seconds < 60).then_some((hours * 3600 + minutes * 60 + seconds) * 1000 + ms)
}

fn parse(text: &str, limit: u64) -> Result<Vec<Cue>, String> {
    let text = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut cues = Vec::new();
    let mut block = Vec::new();
    for line in text.lines().chain([""]) {
        if !line.trim().is_empty() {
            if block.len() >= 6 || line.len() > 512 {
                return Err("SRT cue exceeds the supported line limit.".into());
            }
            block.push(line);
            continue;
        }
        if block.is_empty() {
            continue;
        }
        let [index, range, words @ ..] = block.as_slice() else {
            return Err("An SRT cue is missing its index or time range.".into());
        };
        if index.trim().parse::<u32>().is_err() || cues.len() == MAX_CUES {
            return Err("Invalid SRT cue index or count.".into());
        }
        let Some((start_ms, end_ms)) = range
            .split_once("-->")
            .and_then(|(start, end)| Some((timestamp(start.trim())?, timestamp(end.trim())?)))
        else {
            return Err("Invalid SRT timestamp. Use HH:MM:SS,mmm.".into());
        };
        cues.push(Cue {
            id: Uuid::new_v4(),
            start_ms,
            end_ms,
            text: words.join("\n"),
        });
        block.clear();
    }
    validate(&cues, limit)?;
    Ok(cues)
}

fn format_time(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

fn srt(cues: &[Cue]) -> String {
    let mut output = String::new();
    for (index, cue) in cues.iter().enumerate() {
        writeln!(
            output,
            "{}\n{} --> {}\n{}\n",
            index + 1,
            format_time(cue.start_ms),
            format_time(cue.end_ms),
            cue.text
        )
        .expect("formatting a string cannot fail");
    }
    output
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum Edit {
    Upsert {
        id: Option<Uuid>,
        start: u64,
        end: u64,
        text: String,
    },
    Remove {
        id: Uuid,
    },
    Duplicate {
        id: Uuid,
        at: u64,
    },
    Split {
        id: Uuid,
        at: u64,
        first: String,
        second: String,
    },
    Merge {
        first: Uuid,
        second: Uuid,
    },
    Review,
}

fn apply(
    studio: &Studio,
    keep_previous_basis: bool,
    track_audio: bool,
    edit: impl FnOnce(&Project, &mut Vec<Cue>) -> Result<(), String>,
) -> Result<View, String> {
    let mut session = studio.session()?;
    if studio
        .work
        .lock()
        .map_err(|_| "Studio job state is unavailable.")?
        .is_some()
    {
        return Err("Finish the active Studio job before editing captions.".into());
    }
    let previous = session
        .project
        .clone()
        .ok_or("Open a project before editing captions.")?;
    let mut next = previous.clone();
    let mut cues = next
        .captions
        .take()
        .map_or_else(Vec::new, |track| track.cues);
    edit(&previous, &mut cues)?;
    cues.sort_unstable_by_key(|cue| cue.start_ms);
    if !cues.is_empty() {
        let previous_track = previous.captions.as_ref();
        let audio_basis = if keep_previous_basis {
            previous_track.and_then(|track| track.audio_basis.clone())
        } else if track_audio || previous_track.is_some_and(|track| track.audio_basis.is_some()) {
            Some(transcription_basis(&next)?)
        } else {
            None
        };
        let anchor = if keep_previous_basis {
            previous.captions.as_ref().map(|track| track.basis)
        } else {
            None
        };
        next.captions = Some(Track {
            basis: anchor.unwrap_or_else(|| basis(&next)),
            audio_basis,
            style: previous_track.and_then(|track| track.style)
                .or_else(|| previous.production.as_ref().map(|production| production.caption_style)),
            cues,
        });
        next.schema_version = next.schema_version.max(6);
    }
    validate_project(&next)?;
    if next != previous {
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_caption_edit(studio: State<'_, Studio>, edit: Edit) -> Result<View, String> {
    apply(
        &studio,
        matches!(&edit, Edit::Remove { .. }),
        false,
        |project, cues| {
            let find = |cues: &[Cue], id| {
                cues.iter()
                    .position(|cue| cue.id == id)
                    .ok_or("Caption not found.")
            };
            if !matches!(&edit, Edit::Review | Edit::Remove { .. })
                && project
                    .captions
                    .as_ref()
                    .is_some_and(|track| !track.current(project))
            {
                return Err("Review and confirm the caption timing after the video edit.".into());
            }
            match edit {
                Edit::Upsert {
                    id,
                    start,
                    end,
                    text,
                } => {
                    let cue = Cue {
                        id: id.unwrap_or_else(Uuid::new_v4),
                        start_ms: start,
                        end_ms: end,
                        text: text.replace("\r\n", "\n").trim().to_owned(),
                    };
                    if let Some(id) = id {
                        let index = find(cues, id)?;
                        cues[index] = cue;
                    } else {
                        cues.push(cue);
                    }
                }
                Edit::Remove { id } => {
                    let index = find(cues, id)?;
                    cues.remove(index);
                }
                Edit::Duplicate { id, at } => {
                    let source = &cues[find(cues, id)?];
                    let end = at
                        .checked_add(source.end_ms - source.start_ms)
                        .ok_or("Invalid duplicate timing.")?;
                    cues.push(Cue {
                        id: Uuid::new_v4(),
                        start_ms: at,
                        end_ms: end,
                        text: source.text.clone(),
                    });
                }
                Edit::Split {
                    id,
                    at,
                    first,
                    second,
                } => {
                    let index = find(cues, id)?;
                    let cue = &mut cues[index];
                    if at <= cue.start_ms || at >= cue.end_ms {
                        return Err("Place the split within the caption.".into());
                    }
                    let following = Cue {
                        id: Uuid::new_v4(),
                        start_ms: at,
                        end_ms: cue.end_ms,
                        text: second,
                    };
                    cue.end_ms = at;
                    cue.text = first;
                    cues.push(following);
                }
                Edit::Merge { first, second } => {
                    let (a, b) = (find(cues, first)?, find(cues, second)?);
                    if b != a + 1 || cues[b].start_ms - cues[a].end_ms > 1000 {
                        return Err(
                            "Choose adjacent captions separated by at most one second.".into()
                        );
                    }
                    let following = cues.remove(b);
                    cues[a].end_ms = following.end_ms;
                    cues[a].text.push('\n');
                    cues[a].text.push_str(&following.text);
                }
                Edit::Review => {}
            }
            Ok(())
        },
    )
}

#[tauri::command]
pub(crate) fn studio_caption_style(
    studio: State<'_, Studio>,
    style: CaptionStyle,
) -> Result<View, String> {
    let mut session = studio.session()?;
    if studio
        .work
        .lock()
        .map_err(|_| "Studio job state is unavailable.")?
        .is_some()
    {
        return Err("Finish the active Studio job before changing caption style.".into());
    }
    let previous = session.project.clone().ok_or("Open a project first.")?;
    let mut next = previous.clone();
    let track = next
        .captions
        .as_mut()
        .ok_or("Add captions before choosing a style.")?;
    track.style = (style != CaptionStyle::Standard).then_some(style);
    if next != previous {
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[tauri::command]
pub(crate) async fn studio_caption_file(
    window: WebviewWindow,
    studio: State<'_, Studio>,
    app: State<'_, AppState>,
    export: bool,
    operation_id: u32,
) -> Result<Option<View>, String> {
    let work = studio.begin(&app, Some(operation_id))?;
    let project = studio
        .session()?
        .project
        .clone()
        .ok_or("Open a Studio project first.")?;
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("SubRip subtitles", &["srt"])
        .set_title(if export {
            "Save captions as SRT"
        } else {
            "Import captions from SRT"
        });
    let Some(path) = choose(picker, export).await? else {
        return Ok(None);
    };
    if work.cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    if export {
        let track = project
            .captions
            .as_ref()
            .filter(|track| track.current(&project))
            .ok_or("Review the current caption track before exporting it.")?;
        let path = media::target(&path, "srt")?;
        let mut output = tempfile::NamedTempFile::new_in(path.parent().unwrap())
            .map_err(|_| "Could not stage SRT output.")?;
        output
            .write_all(srt(&track.cues).as_bytes())
            .and_then(|_| output.as_file().sync_all())
            .map_err(|_| "Could not write SRT output.")?;
        let identity = super::FileIdentity::from_file(output.as_file())
            .map_err(|_| "Could not identify the verified SRT.")?;
        output.persist_noclobber(&path)
            .map_err(|_| "Could not publish the SRT. Choose a new file name.")?;
        let mut session = studio.session()?;
        let location = session.location.as_ref().map(|location| location.path.as_path());
        let provenance = super::catalog::Output::for_project(&project, super::catalog::ArtifactKind::Captions)?;
        if studio.catalog.register(&path, location, provenance, identity).is_err() {
            session.catalog_notice = Some("SRT saved. The Artifacts catalog could not be updated.".into());
        }
        return Ok(Some(session.view()));
    }
    let path = media::local_file(&path)?;
    if !path
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case("srt"))
    {
        return Err("Choose a local SRT file.".into());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_FILE + 1).read_to_end(&mut bytes))
        .map_err(|_| "Could not read the SRT file.")?;
    if bytes.len() as u64 > MAX_FILE {
        return Err("SRT file exceeds 128 KiB.".into());
    }
    let cues = parse(
        std::str::from_utf8(&bytes).map_err(|_| "Save the SRT file as UTF-8.")?,
        duration_ms(&project),
    )?;
    drop(work);
    apply(&studio, false, false, |current, existing| {
        if current != &project || !existing.is_empty() {
            return Err("Remove the existing caption track before importing a replacement.".into());
        }
        *existing = cues;
        Ok(())
    })
    .map(Some)
}

#[cfg(all(
    feature = "studio-appcontainer",
    any(debug_assertions, feature = "installed")
))]
pub(super) fn place_transcript(
    studio: &Studio,
    at: u64,
    segments: Vec<super::transcription::Segment>,
    timeline_basis: Option<&str>,
) -> Result<View, String> {
    if segments.is_empty() || segments.len() > MAX_CUES {
        return Err("Choose a transcription with up to 500 captions before placing it.".into());
    }
    apply(studio, false, timeline_basis.is_some(), |project, cues| {
        if project
            .captions
            .as_ref()
            .is_some_and(|track| !track.current(project))
        {
            return Err("Review the existing caption timing before adding more captions.".into());
        }
        if let Some(expected) = timeline_basis {
            if transcription_basis(project)? != expected {
                return Err("The production timeline or audio mix changed. Transcribe it again before adding captions.".into());
            }
        }
        for segment in segments {
            cues.push(Cue {
                id: Uuid::new_v4(),
                start_ms: at
                    .checked_add(segment.start_ms)
                    .ok_or("Invalid caption start")?,
                end_ms: at
                    .checked_add(segment.end_ms)
                    .ok_or("Invalid caption end")?,
                text: segment.text,
            });
        }
        Ok(())
    })
}

pub(super) fn workflow_snapshot(project: &Project) -> Option<(CaptionStyle, Vec<(u64, u64, String)>)> {
    project.captions.as_ref().map(|track| {
        (
            track.style.unwrap_or_default(),
            track.cues.iter().map(|cue| (cue.start_ms, cue.end_ms, cue.text.clone())).collect(),
        )
    })
}

pub(super) fn workflow_track(project: &Project, style: CaptionStyle, cues: &[(u64, u64, String)]) -> Result<Track, String> {
    let cues: Vec<Cue> = cues
        .iter()
        .map(|(start_ms, end_ms, text)| Cue {
            id: Uuid::new_v4(),
            start_ms: *start_ms,
            end_ms: *end_ms,
            text: text.clone(),
        })
        .collect();
    validate(&cues, duration_ms(project))?;
    Ok(Track {
        basis: basis(project),
        audio_basis: None,
        style: Some(style),
        cues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_preserves_unicode_and_multiline() {
        let input = "\u{feff}1\r\n00:00:00,120 --> 00:00:01,220\r\nCafé\r\n短編\r\n\r\n";
        let cues = parse(input, 1250).unwrap();
        let replay = parse(&srt(&cues), 1250).unwrap();
        assert_eq!(
            (
                replay[0].start_ms,
                replay[0].end_ms,
                replay[0].text.as_str()
            ),
            (120, 1220, "Café\n短編")
        );
        assert!(parse(input, 1200).is_err());
        assert!(parse(&format!("{input}{input}"), 1250).is_err());
        assert!(parse("1\n00:00:60,000 --> 00:01:02,000\nHello", 90_000).is_err());
    }
}

pub(super) const ASS_FILTER: &str = "ass=../../inputs/captions.ass";

pub(super) fn render_captions(project: &Project) -> Result<Option<String>, String> {
    if project.captions.is_none() && project.title.is_none() {
        return Ok(None);
    }
    let mut cues: &[Cue] = &[];
    if let Some(track) = &project.captions {
        if !track.current(project) {
            return Err("Review the caption timing before rendering the project.".into());
        }
        track.validate(project)?;
        cues = &track.cues;
    }
    if let Some(title) = &project.title {
        title.validate(duration_ms(project))?;
    }
    let style = project
        .captions
        .as_ref()
        .and_then(|track| track.style)
        .unwrap_or_default();
    Ok(Some(ass(cues, project.title.as_ref(), style)))
}

fn ass(cues: &[Cue], title: Option<&Title>, style: CaptionStyle) -> String {
    let mut output = String::from(concat!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: 640\nPlayResY: 360\nWrapStyle: 0\nScaledBorderAndShadow: yes\n",
        "[V4+ Styles]\n",
        "Format: Name,Fontname,Fontsize,PrimaryColour,SecondaryColour,OutlineColour,BackColour,Bold,Italic,Underline,StrikeOut,ScaleX,ScaleY,Spacing,Angle,BorderStyle,Outline,Shadow,Alignment,MarginL,MarginR,MarginV,Encoding\n",
    ));
    output.push_str(style.ass());
    output.push_str(concat!(
        "Style: Top,Arial,31,&H00FFFFFF,&H00FFFFFF,&H00101010,&H80101010,1,0,0,0,100,100,0,0,1,2,0,8,35,35,30,1\n",
        "Style: Center,Arial,36,&H00FFFFFF,&H00FFFFFF,&H00101010,&H80101010,1,0,0,0,100,100,0,0,1,2,0,5,35,35,25,1\n",
        "Style: LowerThird,Arial,28,&H00FFFFFF,&H00FFFFFF,&H00101010,&H80101010,1,0,0,0,100,100,0,0,1,2,0,1,45,35,68,1\n",
        "[Events]\nFormat: Layer,Start,End,Style,Name,MarginL,MarginR,MarginV,Effect,Text\n"
    ));
    let time = |centis: u64| {
        format!(
            "{}:{:02}:{:02}.{:02}",
            centis / 360_000,
            centis / 6000 % 60,
            centis / 100 % 60,
            centis % 100
        )
    };
    let mut dialogue = |layer, start: u64, end: u64, style, text: &str| {
        write!(
            output,
            "Dialogue: {layer},{},{},{style},,0,0,0,,",
            time(start / 10),
            time(end.div_ceil(10))
        )
        .expect("formatting a string cannot fail");
        for ch in text.chars() {
            match ch {
                '\n' => output.push_str("\\N"),
                '{' => output.push_str("\\{"),
                '}' => output.push_str("\\}"),
                '\\' => output.push_str("\\\u{200b}"),
                '\t' => output.push(' '),
                _ => output.push(ch),
            }
        }
        output.push('\n');
    };
    for cue in cues {
        dialogue(0, cue.start_ms, cue.end_ms, "Captions", &cue.text);
    }
    if let Some(title) = title {
        let style = match title.position {
            TitlePosition::Top => "Top",
            TitlePosition::Center => "Center",
            TitlePosition::LowerThird => "LowerThird",
        };
        dialogue(1, title.start_ms, title.end_ms, style, &title.text);
    }
    output
}

#[cfg(test)]
#[test]
fn ass_encodes_cue_text_without_override_sequences() {
    let cues = parse(
        "1\n00:00:00,120 --> 00:00:01,220\n{\\p1} café\nLine two",
        2000,
    )
    .unwrap();
    let script = ass(&cues, None, CaptionStyle::Standard);
    assert!(script.ends_with("\\{\\\u{200b}p1\\} café\\NLine two\n"));
}

#[cfg(all(test, feature = "studio-appcontainer"))]
#[test]
#[ignore = "requires native ARM64 AppContainer and the existing bundled FFmpeg"]
fn native_studio_caption_burn_frame_and_project_roundtrip() {
    use std::{
        fs,
        process::Command,
        sync::{atomic::AtomicBool, Arc},
    };
    let root = tempfile::tempdir().unwrap();
    let folder = dunce::canonicalize(root.path()).unwrap();
    let _worker = super::worker::enable_in_fixture(&folder).unwrap();
    let source = folder.join("caption-control.mp4");
    let tools = crate::engine::Tools::detect().unwrap();
    let ffmpeg = tools.ffmpeg_path();
    assert!(Command::new(&ffmpeg)
        .args([
            "-nostdin",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=black:s=640x360:r=30:d=2",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&source)
        .status()
        .unwrap()
        .success());
    let bytes = fs::read(&source).unwrap();
    let cancel = AtomicBool::new(false);
    let asset = Arc::new(media::inspect_source(&source, None, &folder, &cancel).unwrap());
    let mut project = Project::single(super::sequence::Clip::from_asset(&asset));
    let text = "1\n00:00:00,500 --> 00:00:01,500\nXEN caption check";
    project.schema_version = 6;
    project.captions = Some(Track {
        audio_basis: None,
        style: None,
        basis: basis(&project),
        cues: parse(text, 2000).unwrap(),
    });
    project.title = Some(Title {
        start_ms: 1000,
        end_ms: 1450,
        position: TitlePosition::Top,
        text: "A timed title".into(),
    });
    let saved = folder.join("caption-control.xenproj");
    super::commit_project(&saved, &project, None).unwrap();
    let reopened = super::sequence::read_project(&saved).unwrap();
    assert!(project == reopened);
    let mut trimmed = reopened.clone();
    trimmed.clips[0].trim.end_us = 400_000;
    assert!(validate_project(&trimmed).is_ok());
    assert!(view(&trimmed).stale);
    assert!(render_captions(&trimmed).is_err());
    let seq = media::sequence_export::Sequence {
        clips: vec![(asset.clone(), asset.full())],
        cards: Default::default(),
        mix: None,
        captions: render_captions(&reopened).unwrap(),
        preset: Default::default(),
        fades: Vec::new(),
        logo: None,
        redactions: Vec::new(),
        crop: None,
        reframe: None,
        overlays: Vec::new(),
    };
    let preview = seq.preview(&folder, &cancel).unwrap();
    let output = Command::new(&ffmpeg)
        .args(["-nostdin", "-v", "error", "-xerror", "-i"])
        .arg(&preview.path)
        .args([
            "-map", "0:v:0", "-c:v", "rawvideo", "-pix_fmt", "gray", "-f", "rawvideo", "-",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    let frames: Vec<_> = output.stdout.chunks_exact(640 * 360).collect();
    assert_eq!(frames.len(), 60);
    let bright = |index: usize| frames[index].iter().filter(|&&pixel| pixel > 170).count();
    assert_eq!(bright(5), 0);
    assert!(
        bright(30) > 300,
        "caption was not visible in the rendered frame"
    );
    assert_eq!(bright(53), 0);
    assert_eq!(
        frames[20][..640 * 130].iter().filter(|&&p| p > 170).count(),
        0
    );
    assert!(frames[37][..640 * 130].iter().filter(|&&p| p > 170).count() > 250);
    assert_eq!(fs::read(&source).unwrap(), bytes);
    println!(
        "captioned preview decoded 60 frames, {} bright glyph pixels, source unchanged",
        bright(30)
    );
}

#[cfg(all(test, feature = "studio-appcontainer"))]
#[test]
#[ignore = "decodes only staged Mission 025 owner-supplied references"]
fn native_studio_reference_voice_technical_audit() {
    use std::{fs, path::PathBuf, sync::atomic::AtomicBool, time::Duration};
    let root = dunce::canonicalize(std::env::var_os("XEN_025_REFERENCE_AUDIT").unwrap()).unwrap();
    let mission = dunce::canonicalize(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.toolchain/mission-025"),
    )
    .unwrap();
    assert_eq!(root.parent(), Some(mission.as_path()));
    assert!(root
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("voice-audit-"));
    let broker = tempfile::tempdir().unwrap();
    let _worker = super::worker::enable_in_fixture(broker.path()).unwrap();
    let tools = crate::engine::Tools::detect().unwrap();
    let cancel = AtomicBool::new(false);
    let inventory: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("inventory.json")).unwrap()).unwrap();
    let mut results = Vec::new();
    let mut decoded = 0;
    for item in inventory["entries"].as_array().unwrap() {
        let Some(name) = item["staged"].as_str() else {
            continue;
        };
        let index = item["entry"].as_u64().unwrap();
        assert_eq!(name, format!("reference-{index:03}.mp3"));
        let path = root.join("recordings").join(name);
        let hash = format!("{:x}", Sha256::digest(fs::read(&path).unwrap()));
        assert_eq!(hash, item["sha256"].as_str().unwrap());
        let input = format!("file:{}", path.display());
        let mut metadata = String::new();
        let probe = ["-v", "error", "-protocol_whitelist", "file", "-f", "mp3", "-show_entries",
            "format=duration,bit_rate,format_name:stream=codec_name,codec_type,sample_rate,channels,bit_rate",
            "-of", "json", "-i", input.as_str()].map(str::to_owned);
        let inspected = super::run_worker(
            &tools.ffprobe_path(),
            &probe,
            None,
            &cancel,
            Some(Duration::from_secs(20)),
            |line| {
                if metadata.len() + line.len() < 16 * 1024 {
                    metadata.push_str(line);
                }
            },
        );
        let data = serde_json::from_str::<serde_json::Value>(&metadata).ok();
        let valid = inspected.is_ok()
            && data.as_ref().is_some_and(|data| {
                data["streams"]
                    .as_array()
                    .is_some_and(|streams| streams.len() == 1 && streams[0]["codec_name"] == "mp3")
                    && data["format"]["duration"]
                        .as_str()
                        .and_then(|text| text.parse::<f64>().ok())
                        .is_some_and(|seconds| seconds > 0.0 && seconds <= 180.0)
            });
        let mut stats = std::collections::BTreeMap::new();
        let decode_ok = valid && {
            let args = [
                "-nostdin",
                "-v",
                "error",
                "-xerror",
                "-protocol_whitelist",
                "file,pipe",
                "-f",
                "mp3",
                "-i",
                input.as_str(),
                "-map",
                "0:a:0",
                "-af",
                "ebur128=metadata=1,astats=metadata=1:reset=0,ametadata=print:file=-",
                "-f",
                "null",
                "-",
            ]
            .map(str::to_owned);
            super::run_worker(
                &tools.ffmpeg_path(),
                &args,
                None,
                &cancel,
                Some(Duration::from_secs(30)),
                |line| {
                    if line.starts_with("lavfi.r128.I=")
                        || line.starts_with("lavfi.astats.Overall.Peak_level=")
                        || line.starts_with("lavfi.astats.Overall.RMS_level=")
                    {
                        let (key, value) = line.split_once('=').unwrap();
                        stats.insert(key.to_owned(), value.to_owned());
                    }
                },
            )
            .is_ok()
        };
        decoded += usize::from(decode_ok);
        results.push(serde_json::json!({
            "entry": index, "sha256": hash, "metadata": data, "completeDecode": decode_ok,
            "signal": stats, "rights": "unverified", "acousticReview": "human listening pending"
        }));
        assert_eq!(
            format!("{:x}", Sha256::digest(fs::read(&path).unwrap())),
            hash
        );
    }
    let path = root.join("technical-audit.json");
    let file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .unwrap();
    serde_json::to_writer_pretty(file, &results).unwrap();
    assert!(decoded > 0);
    println!(
        "{} distinct staged references audited, {decoded} complete decodes",
        results.len()
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TitlePosition {
    Top,
    Center,
    LowerThird,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Title {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub position: TitlePosition,
}

impl Title {
    pub(super) fn validate(&self, limit: u64) -> Result<(), String> {
        validate(
            &[Cue {
                id: Uuid::from_u128(1),
                start_ms: self.start_ms,
                end_ms: self.end_ms,
                text: self.text.clone(),
            }],
            limit,
        )
    }
}

#[tauri::command]
pub(crate) fn studio_title_edit(
    studio: State<'_, Studio>,
    title: Option<Title>,
) -> Result<View, String> {
    super::require_sequence_worker()?;
    let mut session = studio.session()?;
    if studio
        .work
        .lock()
        .map_err(|_| "Studio job state is unavailable.")?
        .is_some()
    {
        return Err("Finish the active Studio job before editing titles.".into());
    }
    let previous = session
        .project
        .clone()
        .ok_or("Open a Studio project before adding a title.")?;
    if let Some(title) = &title {
        title.validate(duration_ms(&previous))?;
    }
    let mut next = previous.clone();
    next.title = title;
    if next.title.is_some() {
        next.schema_version = next.schema_version.max(6);
    }
    validate_project(&next)?;
    if next != previous {
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[cfg(all(test, feature = "studio-appcontainer"))]
pub(super) fn fixture_bind_to_audio(project: &mut Project) {
    let hash = transcription_basis(project).unwrap();
    project.captions.as_mut().unwrap().audio_basis = Some(hash);
}

#[cfg(all(test, feature = "studio-appcontainer"))]
pub(super) fn add_finishing_fixture(project: &mut Project) {
    project.schema_version = project.schema_version.max(6);
    project.captions = Some(Track {
        audio_basis: None,
        style: None,
        basis: basis(project),
        cues: parse(
            "1\n00:00:00,700 --> 00:00:01,600\nVerified narration",
            duration_ms(project),
        )
        .unwrap(),
    });
    project.title = Some(Title {
        start_ms: 1850,
        end_ms: 3650,
        position: TitlePosition::Top,
        text: "Production finish".into(),
    });
}
