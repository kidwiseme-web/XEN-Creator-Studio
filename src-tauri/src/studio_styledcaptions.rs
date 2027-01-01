//! Styled captions: burn animated captions into a clip and save SRT and VTT subtitle files.
//! Cues come from the local Whisper transcript. Word timestamps are used when the transcript
//! has them; otherwise the phrase timing is spread over the words. Everything stays local.

use super::clipfinder::label_part;
use super::*;

const MAX_RANGE_MS: u64 = 3_600_000;
const MAX_SEGMENTS: usize = 4000;
const MAX_CUES: usize = 1000;
const MAX_ASS_BYTES: usize = 128 * 1024;
const MAX_WORDS_PER_CUE: usize = 4;
const MAX_CHARS_PER_CUE: usize = 24;
const MAX_CUE_MS: u64 = 2500;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Word {
    start_ms: u64,
    end_ms: u64,
    text: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Segment {
    start_ms: u64,
    end_ms: u64,
    text: String,
    #[serde(default)]
    words: Vec<Word>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum CaptionPreset {
    TikTok,
    Reels,
    Shorts,
    Broadcast,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Motion {
    Words,
    Phrase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Entrance {
    Fade,
    Pop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Legibility {
    Outline,
    Box,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Position {
    Top,
    Middle,
    Bottom,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Style {
    preset: CaptionPreset,
    motion: Motion,
    entrance: Entrance,
    font_size: u32,
    bold: bool,
    text_color: String,
    legibility: Legibility,
    position: Position,
    safe_margin: u32,
    keywords: String,
    keyword_color: String,
}

#[derive(Clone, Debug, PartialEq)]
struct TimedWord {
    start_ms: u64,
    end_ms: u64,
    text: String,
}

#[derive(Clone, Debug, PartialEq)]
struct CueWord {
    start_ms: u64,
    end_ms: u64,
    text: String,
    keyword: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Cue {
    start_ms: u64,
    end_ms: u64,
    words: Vec<CueWord>,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CueWordView {
    start_ms: u64,
    end_ms: u64,
    text: String,
    keyword: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CueView {
    start_ms: u64,
    end_ms: u64,
    text: String,
    words: Vec<CueWordView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CuesView {
    cues: Vec<CueView>,
    clip_length_ms: u64,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub(crate) enum StyledExportResult {
    Saved {
        folder: String,
        files: Vec<String>,
        bytes: u64,
        cues: usize,
    },
    Cancelled,
}

fn preset_name(preset: CaptionPreset) -> &'static str {
    match preset {
        CaptionPreset::TikTok => "TikTok",
        CaptionPreset::Reels => "Reels",
        CaptionPreset::Shorts => "Shorts",
        CaptionPreset::Broadcast => "broadcast",
    }
}

fn preset_label(preset: ExportPreset) -> &'static str {
    match preset {
        ExportPreset::Vertical => "vertical",
        ExportPreset::Square => "square",
        ExportPreset::Widescreen => "widescreen",
        _ => "clip",
    }
}

/// Lower-case a word and drop all punctuation and spaces.
fn normalize(text: &str) -> String {
    text.chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn keyword_list(raw: &str) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for part in raw.split(',') {
        let key = normalize(part);
        if !key.is_empty() && !list.contains(&key) {
            list.push(key);
        }
    }
    list
}

/// Split a segment into words. Given word timestamps win; otherwise the phrase time is spread
/// over the words by their character count.
fn segment_words(segment: &Segment) -> Vec<TimedWord> {
    let (start, end) = (segment.start_ms, segment.end_ms);
    if end <= start {
        return Vec::new();
    }
    let mut given: Vec<TimedWord> = segment
        .words
        .iter()
        .filter(|word| !word.text.trim().is_empty())
        .map(|word| TimedWord {
            start_ms: word.start_ms.clamp(start, end),
            end_ms: word.end_ms.clamp(start, end),
            text: word.text.trim().to_string(),
        })
        .filter(|word| word.end_ms > word.start_ms)
        .collect();
    given.sort_by_key(|word| (word.start_ms, word.end_ms));
    if !given.is_empty() {
        let mut out: Vec<TimedWord> = Vec::new();
        for mut word in given {
            if let Some(previous) = out.last_mut() {
                if word.start_ms < previous.end_ms {
                    if word.start_ms > previous.start_ms + 10 {
                        previous.end_ms = word.start_ms;
                    } else {
                        word.start_ms = previous.end_ms;
                    }
                }
            }
            if word.end_ms > word.start_ms {
                out.push(word);
            }
        }
        return out;
    }
    let tokens: Vec<&str> = segment.text.split_whitespace().collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let weights: Vec<u64> = tokens
        .iter()
        .map(|token| token.chars().count().max(1) as u64)
        .collect();
    let total: u64 = weights.iter().sum();
    let span = end - start;
    let mut out = Vec::new();
    let mut acc = 0u64;
    let mut cursor = start;
    for (index, token) in tokens.iter().enumerate() {
        acc += weights[index];
        let mut word_end = if index + 1 == tokens.len() {
            end
        } else {
            start + span * acc / total
        };
        if word_end <= cursor {
            word_end = (cursor + 1).min(end);
        }
        if word_end <= cursor {
            break;
        }
        out.push(TimedWord {
            start_ms: cursor,
            end_ms: word_end,
            text: (*token).to_string(),
        });
        cursor = word_end;
    }
    out
}

/// Group words into short cues. A cue ends after 4 words, 24 characters, 2.5 seconds,
/// or a sentence end (. ! ?).
fn split_cues(words: Vec<TimedWord>, keywords: &[String]) -> Vec<Cue> {
    let mut groups: Vec<Vec<TimedWord>> = Vec::new();
    let mut current: Vec<TimedWord> = Vec::new();
    let mut chars = 0usize;
    for word in words {
        let word_chars = word.text.chars().count();
        let gap = usize::from(!current.is_empty());
        let too_long = !current.is_empty()
            && (current.len() >= MAX_WORDS_PER_CUE
                || chars + gap + word_chars > MAX_CHARS_PER_CUE
                || word.end_ms.saturating_sub(current[0].start_ms) > MAX_CUE_MS);
        if too_long {
            groups.push(std::mem::take(&mut current));
            chars = 0;
        }
        chars += usize::from(!current.is_empty()) + word_chars;
        let ends_sentence = word
            .text
            .chars()
            .last()
            .is_some_and(|ch| matches!(ch, '.' | '!' | '?'));
        current.push(word);
        if ends_sentence {
            groups.push(std::mem::take(&mut current));
            chars = 0;
        }
    }
    if !current.is_empty() {
        groups.push(current);
    }
    groups
        .into_iter()
        .map(|group| {
            let start = group.first().map_or(0, |word| word.start_ms);
            let end = group
                .last()
                .map_or(start + 1, |word| word.end_ms)
                .max(start + 1);
            let len = group.len();
            let mut words: Vec<CueWord> = Vec::with_capacity(len);
            for (index, word) in group.iter().enumerate() {
                let keyword = !keywords.is_empty()
                    && keywords.iter().any(|key| *key == normalize(&word.text));
                // One word stays on screen until the next word starts, so word-by-word captions
                // never blink off between words.
                let display_end = if index + 1 == len {
                    end
                } else {
                    group[index + 1]
                        .start_ms
                        .max(word.start_ms + 1)
                        .min(end)
                };
                words.push(CueWord {
                    start_ms: word.start_ms,
                    end_ms: display_end,
                    text: word.text.clone(),
                    keyword,
                });
            }
            let text = words
                .iter()
                .map(|word| word.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            Cue {
                start_ms: start,
                end_ms: end,
                words,
                text,
            }
        })
        .collect()
}

/// Build clip-relative cues from source-time transcript segments. Times start at 0 for the clip.
fn build_cues(segments: &[Segment], range_start_ms: u64, range_end_ms: u64, keyword_raw: &str) -> Vec<Cue> {
    if range_end_ms <= range_start_ms {
        return Vec::new();
    }
    let keywords = keyword_list(keyword_raw);
    let mut ordered: Vec<&Segment> = segments
        .iter()
        .filter(|segment| segment.end_ms > range_start_ms && segment.start_ms < range_end_ms)
        .collect();
    ordered.sort_by_key(|segment| segment.start_ms);
    let mut all_words = Vec::new();
    for segment in ordered {
        for mut word in segment_words(segment) {
            if word.end_ms <= range_start_ms || word.start_ms >= range_end_ms {
                continue;
            }
            word.start_ms = word.start_ms.max(range_start_ms);
            word.end_ms = word.end_ms.min(range_end_ms);
            if word.end_ms > word.start_ms {
                all_words.push(word);
            }
        }
    }
    let clip_length = range_end_ms - range_start_ms;
    let mut out: Vec<Cue> = Vec::new();
    let mut previous_end = 0u64;
    for cue in split_cues(all_words, &keywords) {
        let start = cue.start_ms.saturating_sub(range_start_ms).max(previous_end);
        let end = cue.end_ms.saturating_sub(range_start_ms).min(clip_length);
        if end <= start {
            continue;
        }
        let len = cue.words.len();
        let mut words: Vec<CueWord> = cue
            .words
            .into_iter()
            .enumerate()
            .filter_map(|(index, word)| {
                let word_start = word.start_ms.saturating_sub(range_start_ms).max(start);
                let word_end = word.end_ms.saturating_sub(range_start_ms).min(end);
                let word_end = if index + 1 == len {
                    end
                } else {
                    word_end.max(word_start + 1).min(end)
                };
                (word_end > word_start).then_some(CueWord {
                    start_ms: word_start,
                    end_ms: word_end,
                    text: word.text,
                    keyword: word.keyword,
                })
            })
            .collect();
        if words.is_empty() {
            continue;
        }
        if let Some(first) = words.first_mut() {
            first.start_ms = start;
        }
        if let Some(last) = words.last_mut() {
            last.end_ms = end;
        }
        let text = words
            .iter()
            .map(|word| word.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        previous_end = end;
        out.push(Cue {
            start_ms: start,
            end_ms: end,
            words,
            text,
        });
    }
    out
}

fn srt_time(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

fn vtt_time(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

/// SRT subtitle text from the same cues as the burnt captions. Times are clip-relative.
fn build_srt(cues: &[Cue]) -> String {
    let mut output = String::new();
    for (index, cue) in cues.iter().enumerate() {
        output.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            index + 1,
            srt_time(cue.start_ms),
            srt_time(cue.end_ms),
            cue.text
        ));
    }
    output
}

/// WebVTT subtitle text from the same cues as the burnt captions. Times are clip-relative.
fn build_vtt(cues: &[Cue]) -> String {
    let mut output = String::from("WEBVTT\n\n");
    for cue in cues {
        output.push_str(&format!(
            "{} --> {}\n{}\n\n",
            vtt_time(cue.start_ms),
            vtt_time(cue.end_ms),
            cue.text
        ));
    }
    output
}

fn ass_colour(hex: &str, field: &str) -> Result<String, String> {
    let clean = hex.trim();
    let digits = clean
        .strip_prefix('#')
        .ok_or_else(|| format!("{field} must be a hex colour like #ffffff."))?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("{field} must be a hex colour like #ffffff."));
    }
    let red = u8::from_str_radix(&digits[0..2], 16).map_err(|_| format!("{field} must be a hex colour like #ffffff."))?;
    let green = u8::from_str_radix(&digits[2..4], 16).map_err(|_| format!("{field} must be a hex colour like #ffffff."))?;
    let blue = u8::from_str_radix(&digits[4..6], 16).map_err(|_| format!("{field} must be a hex colour like #ffffff."))?;
    Ok(format!("{blue:02X}{green:02X}{red:02X}"))
}

fn validate_style(style: &Style) -> Result<(), String> {
    if !(20..=160).contains(&style.font_size) {
        return Err("Font size must be between 20 and 160.".into());
    }
    if style.safe_margin > 40 {
        return Err("Safe margin must be between 0 and 40 percent of the frame.".into());
    }
    ass_colour(&style.text_color, "Text colour")?;
    ass_colour(&style.keyword_color, "Keyword colour")?;
    if style.keywords.chars().count() > 600 {
        return Err("Keep the keyword list under 600 characters.".into());
    }
    if keyword_list(&style.keywords).len() > 100 {
        return Err("Use 100 keywords or fewer.".into());
    }
    Ok(())
}

fn ass_time(centis: u64) -> String {
    format!(
        "{}:{:02}:{:02}.{:02}",
        centis / 360_000,
        centis / 6000 % 60,
        centis / 100 % 60,
        centis % 100
    )
}

fn ass_escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '\\' => out.push_str("\\\u{200b}"),
            '\n' | '\r' | '\t' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

/// Build the ASS script for one output size. All sizes share the same cues and style.
fn build_ass(cues: &[Cue], style: &Style, dimensions: (u32, u32), clip_ms: u64) -> Result<String, String> {
    validate_style(style)?;
    let (width, height) = dimensions;
    let short = width.min(height).max(1);
    let font_px = ((style.font_size as u64 * short as u64) / 1080).clamp(10, 400) as u32;
    let primary = ass_colour(&style.text_color, "Text colour")?;
    let keyword = ass_colour(&style.keyword_color, "Keyword colour")?;
    let keywords_active = !keyword_list(&style.keywords).is_empty();
    let (border_style, outline_px, outline_colour) = match style.legibility {
        Legibility::Outline => (1u32, (font_px / 12).max(2), "00000000"),
        Legibility::Box => (3u32, (font_px / 5).max(6), "26000000"),
    };
    let align = match style.position {
        Position::Bottom => 2,
        Position::Middle => 5,
        Position::Top => 8,
    };
    let margin_v = style.safe_margin * height / 100;
    let margin_h = style.safe_margin * width / 100;
    let bold = if style.bold { -1 } else { 0 };
    let mut output = String::from(concat!(
        "[Script Info]\nScriptType: v4.00+\n",
        "WrapStyle: 0\nScaledBorderAndShadow: yes\n",
    ));
    output.push_str(&format!("PlayResX: {width}\nPlayResY: {height}\n"));
    output.push_str(&format!(
        "[V4+ Styles]\nFormat: Name,Fontname,Fontsize,PrimaryColour,SecondaryColour,OutlineColour,BackColour,Bold,Italic,Underline,StrikeOut,ScaleX,ScaleY,Spacing,Angle,BorderStyle,Outline,Shadow,Alignment,MarginL,MarginR,MarginV,Encoding\nStyle: Styled,Arial,{font_px},&H00{primary},&H00{primary},&H{outline_colour},&H00000000,{bold},0,0,0,100,100,0,0,{border_style},{outline_px},0,{align},{margin_h},{margin_h},{margin_v},1\n",
    ));
    output.push_str("[Events]\nFormat: Layer,Start,End,Style,Name,MarginL,MarginR,MarginV,Effect,Text\n");
    let entrance = match style.entrance {
        Entrance::Fade => "\\fad(120,80)",
        Entrance::Pop => "\\fscx65\\fscy65\\fad(0,60)\\t(0,150,\\fscx100\\fscy100)",
    };
    let reset = format!("{{\\c&H{primary}&}}");
    let mut dialogue = |start_ms: u64, end_ms: u64, words: &[CueWord]| {
        let start_c = start_ms / 10;
        let limit = clip_ms.div_ceil(10).max(start_c + 1);
        let mut end_c = end_ms.div_ceil(10).min(limit);
        if end_c <= start_c {
            end_c = start_c + 1;
        }
        output.push_str(&format!(
            "Dialogue: 0,{},{},Styled,,0,0,0,,{{{entrance}}}",
            ass_time(start_c),
            ass_time(end_c)
        ));
        for (index, word) in words.iter().enumerate() {
            if index > 0 {
                output.push(' ');
            }
            let text = ass_escape(&word.text);
            if word.keyword && keywords_active {
                output.push_str(&format!("{{\\c&H{keyword}&}}{text}{reset}"));
            } else {
                output.push_str(&text);
            }
        }
        output.push('\n');
    };
    for cue in cues {
        match style.motion {
            Motion::Phrase => dialogue(cue.start_ms, cue.end_ms, &cue.words),
            Motion::Words => {
                for word in &cue.words {
                    dialogue(word.start_ms, word.end_ms, std::slice::from_ref(word));
                }
            }
        }
    }
    if output.len() > MAX_ASS_BYTES {
        return Err("The caption script is too large to burn into this clip. Use a shorter clip range or fewer words.".into());
    }
    Ok(output)
}

#[tauri::command]
pub(crate) fn studio_styled_caption_cues(
    segments: Vec<Segment>,
    range_start_ms: u64,
    range_end_ms: u64,
    keywords: String,
) -> Result<CuesView, String> {
    if segments.len() > MAX_SEGMENTS {
        return Err("The transcript has too many segments for captions.".into());
    }
    if range_end_ms <= range_start_ms {
        return Err("The clip end time must be after the clip start time.".into());
    }
    if range_end_ms - range_start_ms > MAX_RANGE_MS {
        return Err("Keep the clip range at one hour or less.".into());
    }
    if keywords.chars().count() > 600 {
        return Err("Keep the keyword list under 600 characters.".into());
    }
    let cues = build_cues(&segments, range_start_ms, range_end_ms, &keywords);
    Ok(CuesView {
        clip_length_ms: range_end_ms - range_start_ms,
        cues: cues
            .into_iter()
            .map(|cue| CueView {
                start_ms: cue.start_ms,
                end_ms: cue.end_ms,
                text: cue.text,
                words: cue
                    .words
                    .into_iter()
                    .map(|word| CueWordView {
                        start_ms: word.start_ms,
                        end_ms: word.end_ms,
                        text: word.text,
                        keyword: word.keyword,
                    })
                    .collect(),
            })
            .collect(),
    })
}

async fn choose_folder(window: &WebviewWindow) -> Result<Option<PathBuf>, String> {
    let (send, recv) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .file()
        .set_parent(window)
        .set_title("Choose the folder for the captioned clips")
        .pick_folder(move |path| {
            let _ = send.send(path);
        });
    let selection = recv
        .await
        .map_err(|_| "The folder picker closed unexpectedly.")?;
    selection
        .map(|path| {
            path.into_path()
                .map_err(|_| "Choose a local folder for the captioned clips.".to_string())
        })
        .transpose()
}

/// Pick a base name that does not collide with an existing captioned clip or subtitle file.
fn unique_base(folder: &Path, base: &str) -> String {
    let taken = |name: &str| -> bool {
        ["srt", "vtt"]
            .iter()
            .any(|ext| fs::symlink_metadata(folder.join(format!("{name}.{ext}"))).is_ok())
            || ["vertical", "square", "widescreen"]
                .iter()
                .any(|preset| fs::symlink_metadata(folder.join(format!("{name}-{preset}.mp4"))).is_ok())
    };
    if !taken(base) {
        return base.to_string();
    }
    for number in 2..=999 {
        let candidate = format!("{base}-{number}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    base.to_string()
}

fn write_new(path: &Path, content: &str) -> Result<(), String> {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| format!("Could not create {name}. Choose another folder or remove the old file."))?;
    file.write_all(content.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|_| format!("Could not write {name}. Check free disk space and folder permissions."))
}

/// Burn styled captions into one clip range for each chosen format, and save SRT and VTT files
/// from the same cues. Subtitle times start at 00:00 of the clip.
#[tauri::command]
pub(crate) async fn studio_styled_caption_export(
    segments: Vec<Segment>,
    range_start_ms: u64,
    range_end_ms: u64,
    formats: Vec<ExportPreset>,
    style: Style,
    operation_id: Option<u32>,
    progress: Channel<ExportProgress>,
    window: WebviewWindow,
    app: State<'_, AppState>,
    app_handle: AppHandle,
    studio: State<'_, Studio>,
) -> Result<Option<StyledExportResult>, String> {
    let work = studio.begin(&app, operation_id)?;
    let smart_reframe = app.smart_reframe();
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
        return Err("Choose only vertical, square or wide for captioned clips.".into());
    }
    validate_style(&style)?;
    if segments.len() > MAX_SEGMENTS {
        return Err("The transcript has too many segments for captions.".into());
    }
    if range_end_ms <= range_start_ms {
        return Err("The clip end time must be after the clip start time.".into());
    }
    if range_end_ms - range_start_ms > MAX_RANGE_MS {
        return Err("Keep the clip range at one hour or less.".into());
    }
    require_sequence_worker()?;
    let (asset, source_name, trim, effects) = {
        let session = studio.session()?;
        let clip = session
            .clip()
            .ok_or("Import or open a video project first.")?;
        let asset = session
            .asset_for(clip)
            .ok_or_else(|| format!("Locate {} before exporting captioned clips.", clip.source_name))?
            .clone();
        let duration_ms = asset.media.duration_us / 1000;
        if range_end_ms > duration_ms as u64 + 1 {
            return Err("The clip end time is past the end of the video.".into());
        }
        let (start_us, end_us) = reframe::clamped_range_us(asset.media.duration_us, range_start_ms, range_end_ms);
        let trim = asset.snap(Trim { start_us, end_us })?;
        let effects = session.range_effects(trim)?;
        (asset, clip.source_name.clone(), trim, effects)
    };
    let start_ms = (trim.start_us / 1000) as u64;
    let end_ms = (trim.end_us / 1000) as u64;
    let clip_ms = end_ms.saturating_sub(start_ms);
    let cues = build_cues(&segments, start_ms, end_ms, &style.keywords);
    if cues.is_empty() {
        return Err("No speech words were found in this clip range. Widen the clip range or make a new transcript.".into());
    }
    if cues.len() > MAX_CUES {
        return Err("This clip range has too many captions to burn in. Use a shorter range.".into());
    }
    let Some(folder) = choose_folder(&window).await? else {
        return Ok(None);
    };
    if !media::is_local(&folder) || !folder.is_dir() {
        return Err("Choose an existing folder on a local drive for the captioned clips.".into());
    }
    let source_stem = Path::new(&source_name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("video")
        .to_string();
    let label = cues
        .first()
        .map(|cue| {
            cue.text
                .split_whitespace()
                .take(5)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    let base = format!(
        "XEN-{}-{}-captions",
        label_part(&source_stem, "video"),
        label_part(&label, "clip")
    );
    let folder_text = folder.to_string_lossy().into_owned();
    let srt_text = build_srt(&cues);
    let vtt_text = build_vtt(&cues);
    let cue_count = cues.len();
    let format_list = formats
        .iter()
        .map(|preset| preset_label(*preset))
        .collect::<Vec<_>>()
        .join(", ");
    let audit_detail = format!(
        "Exported captioned clip for {source_name} ({start_ms} to {end_ms} ms, {cue_count} cues, preset {}, formats: {format_list}, SRT and VTT, folder: {folder_text}, {})",
        preset_name(style.preset),
        effects.audit_note()
    );
    let audit_formats = formats.clone();
    let cancel = Arc::clone(&work.cancel);
    let recovery = studio.recovery.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let outputs = unique_base(&folder, &base);
        let total = formats.len() + 1;
        let mut files = Vec::new();
        let mut bytes_total = 0u64;
        let mut done = 0usize;
        let mut ran_paths: Vec<reframe::ReframeView> = Vec::new();
        let mut audit_detail = audit_detail;
        let tools = Tools::detect()?;
        for preset in &formats {
            if cancel.load(Ordering::Acquire) {
                return Ok((Some(StyledExportResult::Cancelled), audit_detail));
            }
            let dimensions = preset.size((asset.media.width, asset.media.height));
            let ass = build_ass(&cues, &style, dimensions, clip_ms)?;
            let destination = folder.join(format!("{outputs}-{}.mp4", preset_label(*preset)));
            let stored = destination
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let job_preset = preset_label(*preset).to_string();
            let mut reframe_paths: Vec<reframe::ReframeView> = Vec::new();
            if smart_reframe && reframe::applicable(*preset) {
                let path = reframe::analyze(
                    &tools,
                    &asset,
                    trim,
                    *preset,
                    &cancel,
                    &mut |percent| {
                        let _ = progress.send(ExportProgress {
                            phase: format!("Analyzing smart reframe · captions · {job_preset}"),
                            percent: ((done * 100 + usize::from(percent)) / total).min(99) as u8,
                        });
                    },
                )?;
                ran_paths.push(path.clone());
                reframe_paths.push(path);
            }
            let sequence = media::sequence_export::Sequence {
                clips: vec![(asset.clone(), trim)],
                cards: media::composition::Composition {
                    intro: None,
                    outro: None,
                },
                mix: effects.mix.clone(),
                captions: Some(ass),
                preset: *preset,
                fades: Vec::new(),
                logo: effects.logo.clone(),
                redactions: Vec::new(),
                crop: None,
                reframe: if reframe_paths.is_empty() { None } else { Some(reframe_paths) },
                overlays: effects.overlays.clone(),
            };
            let export = export_staged(&destination, &recovery, &cancel, |staging, receipt| {
                let mut published = |identity: FileIdentity| {
                    receipt(identity)?;
                    Ok(())
                };
                let mut report = |phase: &str, percent: u8| {
                    let overall = ((done * 100 + usize::from(percent)) / total).min(99) as u8;
                    let _ = progress.send(ExportProgress {
                        phase: format!("{phase} · captions · {job_preset}"),
                        percent: overall,
                    });
                };
                sequence.export(&destination, staging, &cancel, &mut published, &mut report)
            });
            match export {
                Ok(bytes) => {
                    done += 1;
                    bytes_total += bytes;
                    files.push(stored);
                }
                Err(error) if error == CANCELLED => {
                    return Ok((Some(StyledExportResult::Cancelled), audit_detail));
                }
                Err(error) => {
                    return Err(if files.is_empty() {
                        error
                    } else {
                        format!(
                            "Saved {} captioned clip(s), then failed on {stored}: {error}",
                            files.len()
                        )
                    });
                }
            }
        }
        if cancel.load(Ordering::Acquire) {
            return Ok((Some(StyledExportResult::Cancelled), audit_detail));
        }
        let _ = progress.send(ExportProgress {
            phase: "Writing SRT and VTT subtitle files".into(),
            percent: 99,
        });
        for (name, content) in [
            (format!("{outputs}.srt"), srt_text.as_str()),
            (format!("{outputs}.vtt"), vtt_text.as_str()),
        ] {
            let path = folder.join(&name);
            write_new(&path, content)?;
            bytes_total += content.len() as u64;
            files.push(name);
        }
        let _ = progress.send(ExportProgress {
            phase: "Captioned clip saved".into(),
            percent: 100,
        });
        let has_applicable = audit_formats.iter().any(|preset| reframe::applicable(*preset));
        if smart_reframe && has_applicable {
            audit_detail.push_str(&format!(
                ", smart reframe: {}",
                reframe::audit_note(smart_reframe, &audit_formats, &ran_paths)
            ));
        }
        audit_detail.push('.');
        Ok((Some(StyledExportResult::Saved {
            folder: folder_text,
            files,
            bytes: bytes_total,
            cues: cue_count,
        }), audit_detail))
    })
    .await
    .map_err(|_| "The captioned clip export worker stopped unexpectedly.")??;
    let (result, audit_detail) = result;
    if let Some(StyledExportResult::Saved { .. }) = &result {
        let identity = app_handle.state::<crate::identity::Identity>();
        let actor = format!(
            "studio ({})",
            crate::identity::signed_in_email(&identity)
                .ok()
                .flatten()
                .unwrap_or_else(|| "local user".into())
        );
        crate::admin::audit(&app_handle, &actor, "studio captions", &audit_detail);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timed(start_ms: u64, end_ms: u64, text: &str) -> TimedWord {
        TimedWord {
            start_ms,
            end_ms,
            text: text.to_string(),
        }
    }

    fn segment(start_ms: u64, end_ms: u64, text: &str, words: Vec<Word>) -> Segment {
        Segment {
            start_ms,
            end_ms,
            text: text.to_string(),
            words,
        }
    }

    fn base_style() -> Style {
        Style {
            preset: CaptionPreset::TikTok,
            motion: Motion::Words,
            entrance: Entrance::Pop,
            font_size: 72,
            bold: true,
            text_color: "#ffffff".into(),
            legibility: Legibility::Outline,
            position: Position::Bottom,
            safe_margin: 22,
            keywords: "letter".into(),
            keyword_color: "#ffe14d".into(),
        }
    }

    #[test]
    fn cue_splitting_breaks_on_word_count_chars_sentence_and_time() {
        let words = vec![
            timed(0, 200, "one"),
            timed(200, 400, "two"),
            timed(400, 600, "three"),
            timed(600, 800, "four"),
            timed(800, 1000, "five"),
            timed(1000, 1200, "six"),
        ];
        let cues = split_cues(words, &[]);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].words.len(), 4);
        assert_eq!(cues[0].text, "one two three four");
        assert_eq!((cues[0].start_ms, cues[0].end_ms), (0, 800));
        assert_eq!(cues[1].text, "five six");

        let words = vec![
            timed(0, 300, "Hello"),
            timed(300, 600, "there."),
            timed(600, 900, "Next"),
            timed(900, 1200, "line"),
        ];
        let cues = split_cues(words, &[]);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "Hello there.");
        assert_eq!(cues[1].text, "Next line");

        // Two long words exceed 24 characters, so they go into separate cues.
        let words = vec![timed(0, 400, "extraordinary"), timed(400, 800, "unbelievable")];
        let cues = split_cues(words, &[]);
        assert_eq!(cues.len(), 2);

        // Words spread over more than 2.5 seconds start a new cue.
        let words = vec![
            timed(0, 1000, "slow"),
            timed(1000, 2000, "long"),
            timed(2000, 3000, "speech"),
        ];
        let cues = split_cues(words, &[]);
        assert_eq!(cues.len(), 2);
    }

    #[test]
    fn phrase_fallback_spreads_segment_time_over_words() {
        let words = segment_words(&segment(1000, 2000, "One two three", vec![]));
        assert_eq!(words.len(), 3);
        assert_eq!(words[0].start_ms, 1000);
        assert_eq!(words.last().unwrap().end_ms, 2000);
        assert!(words.windows(2).all(|pair| pair[0].end_ms == pair[1].start_ms
            && pair[0].end_ms > pair[0].start_ms));
        assert!(segment_words(&segment(1000, 1000, "No time", vec![])).is_empty());
    }

    #[test]
    fn given_word_timestamps_are_used() {
        let words = vec![
            Word { start_ms: 1000, end_ms: 1200, text: "Hi".into() },
            Word { start_ms: 1300, end_ms: 1600, text: "there".into() },
        ];
        let cues = build_cues(&[segment(0, 5000, "ignored text", words)], 0, 5000, "");
        assert_eq!(cues.len(), 1);
        assert_eq!((cues[0].start_ms, cues[0].end_ms), (1000, 1600));
        assert_eq!(cues[0].text, "Hi there");
        assert_eq!(cues[0].words[0].start_ms, 1000);
        assert_eq!(cues[0].words[1].start_ms, 1300);
        // The first word stays on screen until the next word starts.
        assert_eq!(cues[0].words[0].end_ms, 1300);
        assert_eq!(cues[0].words[1].end_ms, 1600);
    }

    #[test]
    fn clip_offset_starts_at_zero_and_drops_outside_words() {
        let segments = vec![
            segment(80_000, 84_000, "Before range words here.", vec![]),
            segment(84_000, 88_000, "Inside the clip range now.", vec![]),
            segment(88_000, 90_000, "After range.", vec![]),
        ];
        let cues = build_cues(&segments, 83_000, 87_000, "");
        assert!(!cues.is_empty());
        assert_eq!(cues[0].start_ms, 0);
        assert!(cues.iter().all(|cue| cue.end_ms <= 4000 && cue.start_ms < 4000));
        assert!(cues.iter().all(|cue| !cue.text.contains("After")));
        assert!(cues.iter().flat_map(|cue| &cue.words).all(|word| word.start_ms < 4000));
        // Cues are ordered and do not overlap.
        assert!(cues.windows(2).all(|pair| pair[0].end_ms <= pair[1].start_ms));
        // Source-time words keep the clip position: the first cue cannot start at 83000.
        assert!(cues.iter().all(|cue| cue.start_ms < 5000));
    }

    #[test]
    fn srt_and_vtt_time_formatting() {
        assert_eq!(srt_time(0), "00:00:00,000");
        assert_eq!(srt_time(3_723_004), "01:02:03,004");
        assert_eq!(srt_time(3_599_999), "00:59:59,999");
        assert_eq!(vtt_time(0), "00:00:00.000");
        assert_eq!(vtt_time(3_723_004), "01:02:03.004");
        assert_eq!(vtt_time(59_999), "00:00:59.999");
    }

    #[test]
    fn srt_and_vtt_use_the_same_cues_and_times() {
        let cues = build_cues(&[segment(0, 1200, "Hello world.", vec![])], 0, 1200, "");
        assert_eq!(cues.len(), 1);
        let srt = build_srt(&cues);
        let vtt = build_vtt(&cues);
        assert_eq!(srt, "1\n00:00:00,000 --> 00:00:01,200\nHello world.\n\n");
        assert!(vtt.starts_with("WEBVTT\n\n"));
        assert_eq!(vtt, "WEBVTT\n\n00:00:00.000 --> 00:00:01.200\nHello world.\n\n");
        // Both subtitle files can be parsed back as valid text.
        assert!(srt.contains("-->"));
        assert_eq!(srt.matches("-->").count(), vtt.matches("-->").count());
    }

    #[test]
    fn keyword_matching_ignores_case_and_punctuation() {
        let keys = keyword_list("ZOO, Don't, wow!");
        assert_eq!(keys, vec!["zoo".to_string(), "dont".to_string(), "wow".to_string()]);
        assert!(keyword_list("  , !! , ").is_empty());

        let source = segment(0, 8000, "Zoo, ZOO! zoology Don't dont wow. Wow?", vec![]);
        let cues = build_cues(&[source.clone()], 0, 8000, "ZOO, Don't, wow!");
        let flags: Vec<(String, bool)> = cues
            .iter()
            .flat_map(|cue| cue.words.iter().map(|word| (word.text.clone(), word.keyword)))
            .collect();
        let lookup = |text: &str| flags.iter().find(|(word, _)| word == text).map(|(_, flag)| *flag);
        assert_eq!(lookup("Zoo,"), Some(true));
        assert_eq!(lookup("ZOO!"), Some(true));
        assert_eq!(lookup("Don't"), Some(true));
        assert_eq!(lookup("dont"), Some(true));
        assert_eq!(lookup("wow."), Some(true));
        assert_eq!(lookup("Wow?"), Some(true));
        assert_eq!(lookup("zoology"), Some(false));

        // With an empty keyword list, keyword colour does nothing.
        let none = build_cues(&[source], 0, 8000, "  , ");
        assert!(none.iter().flat_map(|cue| &cue.words).all(|word| !word.keyword));
    }

    #[test]
    fn ass_script_carries_style_animation_keyword_colour_and_safe_margins() {
        let cues = build_cues(&[segment(0, 2000, "The letter L.", vec![])], 0, 2000, "letter");
        assert_eq!(cues.len(), 1);

        let style = base_style();
        let ass = build_ass(&cues, &style, (1080, 1920), 2000).unwrap();
        assert!(ass.contains("PlayResX: 1080\nPlayResY: 1920"));
        assert!(ass.contains(
            "Style: Styled,Arial,72,&H00FFFFFF,&H00FFFFFF,&H00000000,&H00000000,-1,0,0,0,100,100,0,0,1,6,0,2,237,237,422,1"
        ));
        assert!(ass.contains("&H4DE1FF"));
        assert!(ass.contains("{\\c&H4DE1FF&}letter{\\c&HFFFFFF&}"));
        assert!(ass.contains("\\t(0,150,\\fscx100\\fscy100)"));
        // Word-by-word mode writes one dialogue per word.
        assert_eq!(ass.matches("Dialogue: 0,").count(), 3);

        let mut phrase = style.clone();
        phrase.motion = Motion::Phrase;
        phrase.entrance = Entrance::Fade;
        phrase.legibility = Legibility::Box;
        phrase.position = Position::Top;
        phrase.safe_margin = 10;
        phrase.font_size = 60;
        let ass = build_ass(&cues, &phrase, (1080, 1920), 2000).unwrap();
        assert_eq!(ass.matches("Dialogue: 0,").count(), 1);
        assert!(ass.contains("\\fad(120,80)"));
        // Box legibility uses border style 3, top uses alignment 8, and 10% margins apply.
        assert!(ass.contains(",3,12,0,8,108,108,192,1"));
        // Braces and backslashes in speech text are escaped, not read as ASS tags.
        let tricky = build_cues(&[segment(0, 1000, "code {\\p1} ok", vec![])], 0, 1000, "");
        let ass = build_ass(&tricky, &base_style(), (1080, 1920), 1000).unwrap();
        assert!(ass.contains("\\{\\\u{200b}p1\\}"));
    }

    #[test]
    fn style_validation_rejects_plain_bad_values() {
        let mut style = base_style();
        style.text_color = "white".into();
        assert!(validate_style(&style).unwrap_err().contains("hex colour"));
        style = base_style();
        style.keyword_color = "#12345".into();
        assert!(validate_style(&style).is_err());
        style = base_style();
        style.font_size = 5;
        assert!(validate_style(&style).unwrap_err().contains("Font size"));
        style = base_style();
        style.safe_margin = 60;
        assert!(validate_style(&style).unwrap_err().contains("Safe margin"));
        // Keyword colour is allowed to be empty of keywords; it just does nothing.
        style = base_style();
        style.keywords = String::new();
        assert!(validate_style(&style).is_ok());
        let cues = build_cues(&[segment(0, 1000, "letter", vec![])], 0, 1000, "");
        let ass = build_ass(&cues, &style, (1080, 1920), 1000).unwrap();
        assert!(!ass.contains("&H4DE1FF"));
    }

    #[test]
    fn captions_for_reframed_output_use_the_output_frame_and_safe_margins() {
        let cues = build_cues(&[segment(0, 2000, "Hello world.", vec![])], 0, 2000, "");
        let mut style = base_style();
        style.safe_margin = 5;
        style.position = Position::Bottom;
        let vertical = build_ass(&cues, &style, (1080, 1920), 2000).unwrap();
        assert!(vertical.contains("PlayResX: 1080
PlayResY: 1920"));
        assert!(vertical.contains(",2,54,54,96,1"), "{vertical}");
        let square = build_ass(&cues, &style, (1080, 1080), 2000).unwrap();
        assert!(square.contains("PlayResX: 1080
PlayResY: 1080"));
        assert!(square.contains(",2,54,54,54,1"), "{square}");
    }

    #[test]
    fn styled_caption_smart_reframe_skips_wide_and_off() {
        assert_eq!(reframe::audit_note(false, &[ExportPreset::Vertical], &[]), "off");
        assert_eq!(reframe::audit_note(true, &[ExportPreset::Widescreen], &[]), "off (wide stays unchanged)");
        assert!(!reframe::applicable(ExportPreset::Widescreen));
    }

    #[test]
    fn caption_preset_names_match_the_ui() {
        for (wire, expected) in [
            ("tiktok", CaptionPreset::TikTok),
            ("reels", CaptionPreset::Reels),
            ("shorts", CaptionPreset::Shorts),
            ("broadcast", CaptionPreset::Broadcast),
        ] {
            let parsed: CaptionPreset = serde_json::from_str(&format!("\"{wire}\"")).unwrap();
            assert_eq!(parsed, expected);
        }
    }

    #[test]
    fn full_clip_range_clamps_to_rounded_asset_duration() {
        let (start, end) = reframe::clamped_range_us(12_999_999, 0, 13_000);
        assert_eq!((start, end), (0, 12_999_999));
        let (start, end) = reframe::clamped_range_us(13_000_000, 1_000, 13_000);
        assert_eq!((start, end), (1_000_000, 13_000_000));
    }
}
