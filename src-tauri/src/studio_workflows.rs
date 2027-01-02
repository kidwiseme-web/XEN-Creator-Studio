use super::*;
use crate::asset_library;
use std::collections::{BTreeMap, HashSet};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};

const MAX_WORKFLOWS: usize = 100;
const MAX_ITEMS: usize = 50;

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TrimRule {
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TransitionRule {
    pub after_clip: usize,
    pub kind: transitions::Kind,
    pub frames: u32,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct OverlayRule {
    pub slot: usize,
    pub role: OverlayRole,
    pub position: OverlayPosition,
    pub opacity: u8,
    pub start_ms: Option<u32>,
    pub end_ms: Option<u32>,
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CueRule {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CaptionRule {
    pub style: captions::CaptionStyle,
    pub cues: Vec<CueRule>,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AudioRule {
    pub track: audio::Track,
    pub at_samples: u64,
    #[serde(default)]
    pub start_samples: u64,
    #[serde(default)]
    pub end_samples: Option<u64>,
    pub fade_in_samples: u64,
    pub fade_out_samples: u64,
    pub gain: u16,
    pub mute: bool,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AudioMixRule {
    pub original_gain: u16,
    pub tracks: [audio::Level; 3],
    pub master_gain: u16,
    pub clips: Vec<AudioRule>,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DubRule {
    pub target_language: String,
    pub translator_provider: String,
    pub translator_engine: String,
    pub translator_model: String,
    pub captions_include_labels: bool,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct MediaRule {
    pub key: String,
    pub role: String,
    pub label: String,
    pub path: String,
    pub name: String,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CardRule {
    pub role: String,
    pub name: String,
    pub path: String,
    pub duration_ms: u32,
    pub mode: media::composition::DisplayMode,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Workflow {
    pub schema_version: u32,
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: u64,
    pub updated_at: u64,
    pub last_used: Option<u64>,
    pub run_count: u64,
    pub trim: TrimRule,
    pub splits_ms: Vec<u64>,
    pub export_preset: ExportPreset,
    pub smart_reframe: bool,
    pub crop: Option<redact::Crop>,
    pub redactions: Vec<redact::Region>,
    pub transitions: Vec<TransitionRule>,
    pub title: Option<captions::Title>,
    pub logo: Option<logo::Settings>,
    pub overlays: Vec<OverlayRule>,
    pub captions: Option<CaptionRule>,
    pub audio: Option<AudioMixRule>,
    pub dub: Option<DubRule>,
    #[serde(default)]
    pub media: Vec<MediaRule>,
    #[serde(default)]
    pub intro_card: Option<CardRule>,
    #[serde(default)]
    pub outro_card: Option<CardRule>,
    #[serde(default)]
    pub not_saved: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkflowView {
    workflow: Workflow,
    summary: Vec<String>,
    saved_media: Vec<String>,
    not_saved: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct WorkflowEdit {
    pub name: String,
    pub description: String,
    pub trim_start_ms: u64,
    pub trim_end_ms: u64,
    pub splits_ms: Vec<u64>,
    pub export_preset: ExportPreset,
    pub smart_reframe: bool,
    pub title_text: Option<String>,
    pub caption_style: Option<captions::CaptionStyle>,
    pub music_gain: Option<u16>,
    pub music_fade_in_ms: Option<u64>,
    pub music_fade_out_ms: Option<u64>,
    pub logo_size: Option<u8>,
    pub logo_opacity: Option<u8>,
    pub overlay_opacity: Option<u8>,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn duration_ms(wf: &Workflow) -> u64 {
    wf.trim.end_ms.saturating_sub(wf.trim.start_ms)
}

fn clip_count(wf: &Workflow) -> usize {
    wf.splits_ms.len() + 1
}

fn preset_label(preset: ExportPreset) -> &'static str {
    match preset {
        ExportPreset::H264Mp4 => "H.264 MP4 (source size)",
        ExportPreset::Widescreen => "Widescreen 1920×1080",
        ExportPreset::Vertical => "Vertical 1080×1920",
        ExportPreset::Portrait => "Portrait 1080×1350",
        ExportPreset::Square => "Square 1080×1080",
    }
}

fn position_label(position: OverlayPosition) -> &'static str {
    match position {
        OverlayPosition::Full => "full frame",
        OverlayPosition::Center => "center",
        OverlayPosition::TopLeft => "top left",
        OverlayPosition::Top => "top",
        OverlayPosition::TopRight => "top right",
        OverlayPosition::BottomLeft => "bottom left",
        OverlayPosition::Bottom => "bottom",
        OverlayPosition::BottomRight => "bottom right",
    }
}

fn style_label(style: captions::CaptionStyle) -> &'static str {
    match style {
        captions::CaptionStyle::Standard => "Standard",
        captions::CaptionStyle::HighContrast => "High contrast",
        captions::CaptionStyle::Top => "Top aligned",
    }
}

fn summary_for(wf: &Workflow) -> Vec<String> {
    let mut out = Vec::new();
    out.push(format!("Trim {:.1}–{:.1} s", wf.trim.start_ms as f64 / 1000.0, wf.trim.end_ms as f64 / 1000.0));
    if wf.splits_ms.is_empty() {
        out.push("Single clip".into());
    } else {
        let splits: Vec<String> = wf.splits_ms.iter().map(|ms| format!("{:.1} s", *ms as f64 / 1000.0)).collect();
        out.push(format!("Split at {} ({} clips)", splits.join(", "), clip_count(wf)));
    }
    if wf.smart_reframe {
        out.push("Smart reframe (tracked subject)".into());
    }
    if wf.crop.is_some() {
        out.push("Crop".into());
    }
    if !wf.redactions.is_empty() {
        out.push(format!("Watermark removal ({} region(s))", wf.redactions.len()));
    }
    if !wf.transitions.is_empty() {
        let kinds: Vec<&str> = wf.transitions.iter().map(|t| match t.kind {
            transitions::Kind::ToBlack => "to black",
            transitions::Kind::FromBlack => "from black",
            transitions::Kind::DipBlack => "dip to black",
        }).collect();
        out.push(format!("{} transition(s): {}", wf.transitions.len(), kinds.join(", ")));
    }
    if let Some(title) = &wf.title {
        let text: String = title.text.chars().take(34).collect();
        out.push(format!("Title \"{}\"", text));
    }
    if let Some(logo) = &wf.logo {
        out.push(format!("Logo ({}% size, {}% opacity)", logo.size, logo.opacity));
    }
    let active_overlays: Vec<&OverlayRule> = wf.overlays.iter().filter(|o| o.enabled).collect();
    if !active_overlays.is_empty() {
        let first = active_overlays[0];
        out.push(format!("Image overlay ×{} ({}, {}%)", active_overlays.len(), position_label(first.position), first.opacity));
    } else if !wf.overlays.is_empty() {
        out.push(format!("Image overlay ×{} (disabled)", wf.overlays.len()));
    }
    if let Some(captions) = &wf.captions {
        out.push(format!("Captions: {} style, {} cues, burned in", style_label(captions.style), captions.cues.len()));
    }
    if let Some(audio) = &wf.audio {
        if let Some(music) = audio.clips.iter().find(|c| c.track == audio::Track::Music) {
            out.push(format!(
                "Music bed ({}% gain, {:.1} s fade in / {:.1} s fade out)",
                music.gain,
                music.fade_in_samples as f64 / audio::RATE as f64,
                music.fade_out_samples as f64 / audio::RATE as f64
            ));
        }
        if audio.clips.iter().any(|c| c.track == audio::Track::Narration) {
            out.push("Narration audio track".into());
        }
        if audio.clips.iter().any(|c| c.track == audio::Track::Effects) {
            out.push("Effects audio track".into());
        }
    }
    if let Some(card) = &wf.intro_card {
        out.push(format!("Intro card ({} ms, {})", card.duration_ms, match card.mode { media::composition::DisplayMode::Fit => "fit", media::composition::DisplayMode::Fill => "fill", media::composition::DisplayMode::Center => "center" }));
    }
    if let Some(card) = &wf.outro_card {
        out.push(format!("Outro card ({} ms, {})", card.duration_ms, match card.mode { media::composition::DisplayMode::Fit => "fit", media::composition::DisplayMode::Fill => "fill", media::composition::DisplayMode::Center => "center" }));
    }
    if let Some(dub) = &wf.dub {
        out.push(format!("Dub: {} (settings and narration slot saved)", dub.target_language));
    }
    out.push(format!("Saved media files: {}", wf.media.len()));
    out.push(format!("Export: {}", preset_label(wf.export_preset)));
    out
}

fn clean_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 || name.chars().any(|c| c.is_control()) {
        return Err("Enter a workflow name from 1 to 80 characters.".into());
    }
    Ok(name.to_string())
}

fn clean_description(description: &str) -> Result<String, String> {
    let description = description.trim();
    if description.chars().count() > 300 || description.chars().any(|c| c.is_control() && c != '\n') {
        return Err("Keep the workflow description under 300 characters.".into());
    }
    Ok(description.to_string())
}

fn validate(wf: &Workflow) -> Result<(), String> {
    if wf.schema_version != 1 || wf.id.is_nil() {
        return Err("The saved workflow format is not supported.".into());
    }
    clean_name(&wf.name)?;
    clean_description(&wf.description)?;
    let duration = duration_ms(wf);
    if wf.trim.end_ms <= wf.trim.start_ms || wf.trim.end_ms > 3_600_000 || duration == 0 {
        return Err("The workflow trim range is invalid.".into());
    }
    let mut previous = 0u64;
    if wf.splits_ms.len() > MAX_CLIPS - 1
        || wf.splits_ms.iter().any(|&ms| {
            let bad = ms <= previous || ms >= duration;
            previous = ms;
            bad
        })
    {
        return Err("Workflow split points must be ordered and inside the trim range.".into());
    }
    let boundaries: Vec<u64> = std::iter::once(0).chain(wf.splits_ms.iter().copied()).chain(std::iter::once(duration)).collect();
    let mut seen_transitions = HashSet::new();
    for transition in &wf.transitions {
        if transition.after_clip + 2 >= boundaries.len()
            || !seen_transitions.insert(transition.after_clip)
            || !(2..=30).contains(&transition.frames)
        {
            return Err("A workflow transition does not match a split boundary.".into());
        }
    }
    for index in 0..boundaries.len() - 1 {
        let frames = ((boundaries[index + 1] - boundaries[index]) * 30 + 500) / 1000;
        let mut tail = 0u32;
        let mut head = 0u32;
        for transition in wf.transitions.iter().filter(|t| t.after_clip == index) {
            if matches!(transition.kind, transitions::Kind::ToBlack | transitions::Kind::DipBlack) {
                tail += transition.frames;
            }
            if matches!(transition.kind, transitions::Kind::FromBlack | transitions::Kind::DipBlack) {
                head += transition.frames;
            }
        }
        if u64::from(tail) > frames || u64::from(head) > frames {
            return Err("A transition is longer than its clip.".into());
        }
    }
    if let Some(title) = &wf.title {
        title.validate(duration)?;
    }
    if let Some(captions) = &wf.captions {
        if captions.cues.is_empty() || captions.cues.len() > 500 {
            return Err("A workflow caption track needs 1 to 500 cues.".into());
        }
        let mut prev_end = 0u64;
        let mut text_bytes = 0usize;
        for cue in &captions.cues {
            text_bytes += cue.text.len();
            if cue.start_ms < prev_end || cue.end_ms <= cue.start_ms || cue.end_ms > duration || cue.text.trim().is_empty() {
                return Err("Workflow captions must be ordered, non-empty and inside the trimmed clip.".into());
            }
            prev_end = cue.end_ms;
        }
        if text_bytes > 200_000 {
            return Err("Workflow captions are too large.".into());
        }
    }
    if let Some(logo) = &wf.logo {
        if !logo.valid() {
            return Err("The workflow logo settings are invalid.".into());
        }
    }
    if wf.overlays.len() > 8 || wf.overlays.iter().any(|o| o.opacity > 100 || !redact::valid_time(o.start_ms, o.end_ms)) {
        return Err("The workflow overlay settings are invalid.".into());
    }
    if wf.redactions.len() > redact::MAX_REGIONS || wf.redactions.iter().any(|r| !r.valid()) || wf.crop.as_ref().is_some_and(|c| !c.valid()) {
        return Err("The workflow watermark removal settings are invalid.".into());
    }
    for card in [&wf.intro_card, &wf.outro_card].into_iter().flatten() {
        if card.path.trim().is_empty() || !media::composition::Card::valid_duration(card.duration_ms) {
            return Err("A workflow intro or outro card is invalid.".into());
        }
    }
    for item in &wf.media {
        if item.key.trim().is_empty() || item.path.trim().is_empty() || item.role.trim().is_empty() {
            return Err("A saved workflow media reference is invalid.".into());
        }
    }
    if let Some(audio_rule) = &wf.audio {
        let program = duration * (audio::RATE / 1000);
        if audio_rule.clips.len() > 12
            || audio_rule.original_gain > 100
            || audio_rule.master_gain > 100
            || audio_rule.tracks.iter().any(|l| l.gain > 100)
        {
            return Err("Workflow audio levels must be 0 to 100 percent, with at most 12 clips.".into());
        }
        for clip in &audio_rule.clips {
            let length = program.saturating_sub(clip.at_samples);
            if length == 0 || clip.gain > 100 || clip.fade_in_samples.checked_add(clip.fade_out_samples).is_none_or(|f| f > length) {
                return Err("Workflow audio fades must fit inside the trimmed clip.".into());
            }
            if clip.start_samples >= audio::RATE * 3600 || clip.end_samples.is_some_and(|end| end <= clip.start_samples) {
                return Err("Workflow audio trim start must be before its trim end.".into());
            }
        }
    }
    if let Some(dub) = &wf.dub {
        if dub.target_language.chars().count() > 40 || dub.target_language.trim().is_empty() {
            return Err("The workflow dub language is invalid.".into());
        }
    }
    Ok(())
}

fn capture(name: String, description: String, project: &Project, session: &Session) -> Result<Workflow, String> {
    if project.clips.is_empty() {
        return Err("Open a Studio project with at least one clip before saving a workflow.".into());
    }
    let start_ms = (project.clips[0].trim.start_us.max(0) / 1000) as u64;
    let mut total_us = 0i64;
    let mut splits_ms = Vec::new();
    for (index, clip) in project.clips.iter().enumerate() {
        let length = clip.trim.end_us - clip.trim.start_us;
        if length <= 0 {
            return Err("The project has an invalid clip length.".into());
        }
        total_us += length;
        if index + 1 < project.clips.len() {
            splits_ms.push((total_us / 1000) as u64);
        }
    }
    let end_ms = start_ms.saturating_add((total_us / 1000) as u64);
    let transitions = project.transitions.iter().filter_map(|t| {
        project.clips.windows(2).position(|pair| pair[0].id == t.left && pair[1].id == t.right)
            .map(|after_clip| TransitionRule { after_clip, kind: t.kind, frames: t.frames })
    }).collect();
    let audio = project.audio.as_ref().map(|mix| AudioMixRule {
        original_gain: mix.original.gain,
        tracks: mix.tracks,
        master_gain: mix.master_gain,
        clips: mix.clips.iter().map(|clip| AudioRule {
            track: clip.placement.track,
            at_samples: clip.placement.at,
            start_samples: clip.placement.start,
            end_samples: Some(clip.placement.end),
            fade_in_samples: clip.placement.fade_in,
            fade_out_samples: clip.placement.fade_out,
            gain: clip.placement.gain,
            mute: clip.placement.mute,
        }).collect(),
    });
    let mut media: Vec<MediaRule> = Vec::new();
    let mut not_saved: Vec<String> = Vec::new();
    for (index, clip) in project.clips.iter().enumerate() {
        let label = format!("Source clip {}", index + 1);
        if let Some(asset) = session.asset_for(clip) {
            media.push(MediaRule { key: format!("source:{index}"), role: "source".into(), label, path: asset.path.to_string_lossy().into_owned(), name: clip.source_name.clone() });
        } else { not_saved.push(format!("{label} ({}) — original file is not attached. Open the clip in Studio or relink it in Workflows.", clip.source_name)); }
    }
    if let Some(logo) = project.logo.as_ref() {
        if let Some(image) = session.logo_sources.iter().find(|image| image.identity == logo.identity) {
            media.push(MediaRule { key: "logo".into(), role: "logo".into(), label: "Logo image".into(), path: image.path.to_string_lossy().into_owned(), name: image.path.file_name().and_then(|n| n.to_str()).unwrap_or("logo").to_string() });
        } else { not_saved.push("Logo image — original file is not attached to this project.".into()); }
    }
    for (slot, overlay) in project.overlays.iter().enumerate() {
        if !overlay.enabled { continue; }
        let label = format!("Overlay image {} ({})", slot + 1, position_label(overlay.position));
        if let Some(image) = session.overlay_sources.iter().find(|image| image.identity == overlay.identity) {
            media.push(MediaRule { key: format!("overlay:{slot}"), role: "overlay".into(), label, path: image.path.to_string_lossy().into_owned(), name: overlay.name.clone() });
        } else { not_saved.push(format!("{label} ({}) — original file is not attached to this project.", overlay.name)); }
    }
    if let Some(mix) = project.audio.as_ref() {
        let mut music = 0usize; let mut effects = 0usize;
        for (index, clip) in mix.clips.iter().enumerate() {
            let label = match clip.placement.track {
                audio::Track::Music => { music += 1; if music == 1 { "Music bed".to_string() } else { format!("Music audio {music}") } }
                audio::Track::Narration => "Narration / dub audio".to_string(),
                audio::Track::Effects => { effects += 1; if effects == 1 { "Effects audio".to_string() } else { format!("Effects audio {effects}") } }
            };
            if let Some(asset) = session.audio_assets.iter().find(|asset| asset.source == clip.source) {
                media.push(MediaRule { key: format!("audio:{index}"), role: "audio".into(), label, path: asset.path.to_string_lossy().into_owned(), name: clip.source.name.clone() });
            } else { not_saved.push(format!("{label} ({}) — original file is not attached to this project.", clip.source.name)); }
        }
    }
    let mut card_rules: [Option<CardRule>; 2] = [None, None];
    for (index, role, label, card) in [(0, "intro", "Intro card image", project.intro.as_ref()), (1, "outro", "Outro card image", project.outro.as_ref())] {
        let Some(card) = card else { continue };
        if let Some(image) = session.images[index].as_ref().filter(|image| image.identity == card.identity) {
            media.push(MediaRule { key: format!("card:{role}"), role: role.into(), label: label.into(), path: image.path.to_string_lossy().into_owned(), name: card.name.clone() });
            card_rules[index] = Some(CardRule { role: role.into(), name: card.name.clone(), path: image.path.to_string_lossy().into_owned(), duration_ms: card.duration_ms, mode: card.mode });
        } else { not_saved.push(format!("{label} ({}) — original file is not attached to this project.", card.name)); }
    }
    let [intro_card, outro_card] = card_rules;
    let captions = captions::workflow_snapshot(project).map(|(style, cues)| CaptionRule {
        style,
        cues: cues.into_iter().map(|(start_ms, end_ms, text)| CueRule { start_ms, end_ms, text }).collect(),
    });
    let now = now_ms();
    let workflow = Workflow {
        schema_version: 1,
        id: Uuid::new_v4(),
        name: clean_name(&name)?,
        description: clean_description(&description)?,
        created_at: now,
        updated_at: now,
        last_used: None,
        run_count: 0,
        trim: TrimRule { start_ms, end_ms },
        splits_ms,
        export_preset: project.export_preset,
        smart_reframe: project.smart_reframe,
        crop: project.crop,
        redactions: project.redactions.clone(),
        transitions,
        title: project.title.clone(),
        logo: project.logo.as_ref().map(|logo| logo.settings),
        overlays: project.overlays.iter().enumerate().map(|(slot, overlay)| OverlayRule {
            slot,
            role: overlay.role,
            position: overlay.position,
            opacity: overlay.opacity,
            start_ms: overlay.start_ms,
            end_ms: overlay.end_ms,
            enabled: overlay.enabled,
        }).collect(),
        captions,
        audio,
        dub: project.dub.as_ref().map(|dub| DubRule {
            target_language: dub.target_language.clone(),
            translator_provider: dub.translator_provider.clone(),
            translator_engine: dub.translator_engine.clone(),
            translator_model: dub.translator_model.clone(),
            captions_include_labels: dub.captions_include_labels,
        }),
        media, intro_card, outro_card, not_saved,
    };
    validate(&workflow)?;
    Ok(workflow)
}

fn folder(studio: &Studio, create: bool) -> Result<PathBuf, String> {
    let path = studio.workflows.clone();
    if !media::is_local(&path) {
        return Err("Workflows require local storage.".into());
    }
    if create && !path.exists() {
        fs::create_dir_all(&path).map_err(|_| "Could not create the local workflow folder.")?;
    }
    if path.exists() && !path.is_dir() {
        return Err("The local workflow folder is unavailable.".into());
    }
    Ok(path)
}

fn stored_path(studio: &Studio, id: &str) -> Result<PathBuf, String> {
    let id = Uuid::parse_str(id).map_err(|_| "The workflow id is invalid.".to_string())?;
    Ok(folder(studio, false)?.join(format!("{id}.xenflow")))
}

fn load_path(path: &Path) -> Result<Workflow, String> {
    let workflow: Workflow = read_json(path)?;
    validate(&workflow)?;
    Ok(workflow)
}

fn load_id(studio: &Studio, id: &str) -> Result<Workflow, String> {
    let parsed = Uuid::parse_str(id).map_err(|_| "The workflow id is invalid.".to_string())?;
    let workflow = load_path(&stored_path(studio, id)?)?;
    if workflow.id != parsed {
        return Err("Stored workflow identity does not match.".into());
    }
    Ok(workflow)
}

fn store(studio: &Studio, workflow: &Workflow) -> Result<(), String> {
    validate(workflow)?;
    let root = folder(studio, true)?;
    let path = root.join(format!("{}.xenflow", workflow.id));
    let exists = path.exists();
    if !exists && catalog(studio)?.len() >= MAX_WORKFLOWS {
        return Err("The workflow list is full. Delete a workflow first.".into());
    }
    write_json(&path, workflow, exists)
}

fn catalog(studio: &Studio) -> Result<Vec<Workflow>, String> {
    let root = folder(studio, false)?;
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut workflows = Vec::new();
    for entry in fs::read_dir(&root).map_err(|_| "Could not read the local workflows.")?.take(MAX_WORKFLOWS + 16) {
        let entry = entry.map_err(|_| "Could not read a local workflow entry.")?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "xenflow") {
            if let Ok(workflow) = load_path(&path) {
                workflows.push(workflow);
            }
        }
    }
    workflows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(workflows)
}

fn saved_media_lines(wf: &Workflow) -> Vec<String> {
    wf.media.iter().map(|item| {
        let kind = match item.role.as_str() { "source" => "Source clip", "logo" => "Logo", "overlay" => "Overlay image", "audio" => "Audio", "intro" => "Intro card image", "outro" => "Outro card image", other => other };
        let now = if Path::new(&item.path).is_file() { "" } else { " (missing now)" };
        format!("{kind} — {} — {}{now}", item.label, item.path)
    }).collect()
}

fn view(workflow: &Workflow) -> WorkflowView {
    WorkflowView { summary: summary_for(workflow), saved_media: saved_media_lines(workflow), not_saved: workflow.not_saved.clone(), workflow: workflow.clone() }
}

fn unique_name(studio: &Studio, base: &str) -> Result<String, String> {
    let names: HashSet<String> = catalog(studio)?.into_iter().map(|w| w.name.to_lowercase()).collect();
    if !names.contains(&base.to_lowercase()) {
        return Ok(base.to_string());
    }
    for n in 2..=999 {
        let candidate = format!("{base} ({n})");
        if !names.contains(&candidate.to_lowercase()) {
            return Ok(candidate);
        }
    }
    Err("Could not find an unused workflow name.".into())
}

#[tauri::command]
pub(crate) fn workflow_list(studio: State<'_, Studio>) -> Result<Vec<WorkflowView>, String> {
    Ok(catalog(&studio)?.iter().map(view).collect())
}

#[tauri::command]
pub(crate) fn workflow_save_project(
    name: String,
    description: String,
    studio: State<'_, Studio>,
) -> Result<WorkflowView, String> {
    let mut workflow = {
        let session = studio.session()?;
        let project = session.project.as_ref().ok_or("Open a Studio project before saving a workflow.")?;
        capture(name, description, project, &session)?
    };
    workflow.name = unique_name(&studio, &workflow.name)?;
    store(&studio, &workflow)?;
    Ok(view(&workflow))
}

#[tauri::command]
pub(crate) fn workflow_update(
    id: String,
    edit: WorkflowEdit,
    studio: State<'_, Studio>,
) -> Result<WorkflowView, String> {
    let mut workflow = load_id(&studio, &id)?;
    let name = clean_name(&edit.name)?;
    let duplicate = catalog(&studio)?.into_iter().any(|other| other.id != workflow.id && other.name.eq_ignore_ascii_case(&name));
    if duplicate {
        return Err(format!("A workflow named \"{name}\" already exists."));
    }
    if edit.trim_end_ms <= edit.trim_start_ms || edit.trim_end_ms > 3_600_000 {
        return Err("Enter a trim end after the trim start.".into());
    }
    let duration = edit.trim_end_ms - edit.trim_start_ms;
    let mut previous = 0u64;
    if edit.splits_ms.len() > MAX_CLIPS - 1
        || edit.splits_ms.iter().any(|&ms| {
            let bad = ms <= previous || ms >= duration;
            previous = ms;
            bad
        })
    {
        return Err("Split points must be ordered, in milliseconds, and inside the trimmed clip.".into());
    }
    workflow.name = name;
    workflow.description = clean_description(&edit.description)?;
    workflow.trim = TrimRule { start_ms: edit.trim_start_ms, end_ms: edit.trim_end_ms };
    workflow.splits_ms = edit.splits_ms;
    workflow.export_preset = edit.export_preset;
    workflow.smart_reframe = edit.smart_reframe;
    for transition in &workflow.transitions {
        if transition.after_clip + 2 >= workflow.splits_ms.len() + 2 {
            return Err("A transition no longer matches the new split points.".into());
        }
    }
    if let Some(title) = &mut workflow.title {
        if let Some(text) = edit.title_text {
            let text = text.trim().to_string();
            if text.is_empty() {
                return Err("Title text cannot be empty. Delete the title in Studio and save a new workflow to remove it.".into());
            }
            title.text = text;
        }
    }
    if let Some(captions) = &mut workflow.captions {
        if let Some(style) = edit.caption_style {
            captions.style = style;
        }
    }
    if let Some(gain) = edit.music_gain {
        if gain > 100 {
            return Err("Music gain must be 0 to 100 percent.".into());
        }
        if let Some(audio) = &mut workflow.audio {
            for clip in &mut audio.clips {
                if clip.track == audio::Track::Music {
                    clip.gain = gain;
                }
            }
        }
    }
    let fade_in = edit.music_fade_in_ms.map(|ms| ms.saturating_mul(audio::RATE / 1000));
    let fade_out = edit.music_fade_out_ms.map(|ms| ms.saturating_mul(audio::RATE / 1000));
    if let Some(audio) = &mut workflow.audio {
        for clip in &mut audio.clips {
            if clip.track == audio::Track::Music {
                if let Some(value) = fade_in {
                    clip.fade_in_samples = value;
                }
                if let Some(value) = fade_out {
                    clip.fade_out_samples = value;
                }
            }
        }
    }
    if let Some(logo) = &mut workflow.logo {
        if let Some(size) = edit.logo_size {
            if !(5..=40).contains(&size) {
                return Err("Logo size must be 5 to 40 percent.".into());
            }
            logo.size = size;
        }
        if let Some(opacity) = edit.logo_opacity {
            if opacity > 100 {
                return Err("Logo opacity must be 0 to 100 percent.".into());
            }
            logo.opacity = opacity;
        }
    }
    if let Some(opacity) = edit.overlay_opacity {
        if opacity > 100 {
            return Err("Overlay opacity must be 0 to 100 percent.".into());
        }
        for overlay in &mut workflow.overlays {
            overlay.opacity = opacity;
        }
    }
    workflow.updated_at = now_ms();
    validate(&workflow)?;
    store(&studio, &workflow)?;
    Ok(view(&workflow))
}

#[tauri::command]
pub(crate) fn workflow_rename(id: String, name: String, studio: State<'_, Studio>) -> Result<WorkflowView, String> {
    let mut workflow = load_id(&studio, &id)?;
    let name = clean_name(&name)?;
    if catalog(&studio)?.into_iter().any(|other| other.id != workflow.id && other.name.eq_ignore_ascii_case(&name)) {
        return Err(format!("A workflow named \"{name}\" already exists."));
    }
    workflow.name = name;
    workflow.updated_at = now_ms();
    validate(&workflow)?;
    store(&studio, &workflow)?;
    Ok(view(&workflow))
}

#[tauri::command]
pub(crate) fn workflow_duplicate(id: String, studio: State<'_, Studio>) -> Result<WorkflowView, String> {
    let original = load_id(&studio, &id)?;
    let mut copy = original.clone();
    copy.id = Uuid::new_v4();
    copy.name = unique_name(&studio, &format!("{} copy", original.name))?;
    let now = now_ms();
    copy.created_at = now;
    copy.updated_at = now;
    copy.last_used = None;
    copy.run_count = 0;
    store(&studio, &copy)?;
    Ok(view(&copy))
}

#[tauri::command]
pub(crate) fn workflow_delete(
    id: String,
    studio: State<'_, Studio>,
    batch: State<'_, WorkflowBatch>,
) -> Result<(), String> {
    if batch.is_running_for(&id) {
        return Err("Cancel or finish the running batch before deleting this workflow.".into());
    }
    let path = stored_path(&studio, &id)?;
    if path.exists() {
        fs::remove_file(&path).map_err(|_| "Could not delete the saved workflow.".to_string())?;
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ItemState { Queued, Running, Paused, Done, Failed, Cancelled }

struct QueueItem {
    id: Uuid,
    path: PathBuf,
    name: String,
    state: ItemState,
    stage: String,
    previous_stage: String,
    percent: u8,
    result: String,
    elapsed_ms: u64,
    started_at: Option<Instant>,
    cancel: Arc<AtomicBool>,
}

struct BatchState {
    workflow: Option<Workflow>,
    status: String,
    running: bool,
    paused: bool,
    output: Option<PathBuf>,
    saved_source: Option<PathBuf>,
    media: BTreeMap<String, PathBuf>,
    items: Vec<QueueItem>,
    started_at: Option<Instant>,
    finish_elapsed_ms: u64,
}

impl Default for BatchState {
    fn default() -> Self {
        Self {
            workflow: None,
            status: "idle".into(),
            running: false,
            paused: false,
            output: None,
            saved_source: None,
            media: BTreeMap::new(),
            items: Vec::new(),
            started_at: None,
            finish_elapsed_ms: 0,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct WorkflowBatch {
    state: Arc<Mutex<BatchState>>,
}

impl WorkflowBatch {
    fn is_running_for(&self, id: &str) -> bool {
        let Ok(state) = self.state.lock() else { return false };
        state.running && state.workflow.as_ref().is_some_and(|w| w.id.to_string() == id)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MediaSlotView {
    key: String,
    label: String,
    accepts: &'static str,
    required: bool,
    picked_name: Option<String>,
    path: Option<String>,
    missing: bool,
    missing_line: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchItemView {
    id: Uuid,
    name: String,
    stage: String,
    state: &'static str,
    percent: u8,
    time_ms: u64,
    result: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EstimateView {
    average_ms: Option<u64>,
    remaining_ms: Option<u64>,
    finished: u32,
    note: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchView {
    workflow_id: Option<Uuid>,
    workflow_name: String,
    workflow_summary: Vec<String>,
    saved_media: Vec<String>,
    not_saved: Vec<String>,
    source_missing_line: Option<String>,
    status: String,
    running: bool,
    paused: bool,
    output_folder: Option<String>,
    slots: Vec<MediaSlotView>,
    items: Vec<BatchItemView>,
    estimate: EstimateView,
    elapsed_ms: u64,
}

struct SlotSpec {
    key: String,
    label: String,
    accepts: &'static str,
}

fn slot_specs(wf: &Workflow) -> Vec<SlotSpec> {
    let mut slots = Vec::new();
    if wf.intro_card.is_some() {
        slots.push(SlotSpec { key: "card:intro".into(), label: "Intro card image".into(), accepts: "image" });
    }
    if wf.outro_card.is_some() {
        slots.push(SlotSpec { key: "card:outro".into(), label: "Outro card image".into(), accepts: "image" });
    }
    if wf.logo.is_some() {
        slots.push(SlotSpec { key: "logo".into(), label: "Logo image".into(), accepts: "image" });
    }
    for overlay in wf.overlays.iter().filter(|o| o.enabled) {
        slots.push(SlotSpec {
            key: format!("overlay:{}", overlay.slot),
            label: format!("Overlay image {} ({})", overlay.slot + 1, position_label(overlay.position)),
            accepts: "image",
        });
    }
    if let Some(audio) = &wf.audio {
        let mut music = 0usize;
        let mut effects = 0usize;
        for (index, clip) in audio.clips.iter().enumerate() {
            let label = match clip.track {
                audio::Track::Music => {
                    music += 1;
                    if music == 1 { "Music bed".to_string() } else { format!("Music audio {music}") }
                }
                audio::Track::Narration => "Narration / dub audio".to_string(),
                audio::Track::Effects => {
                    effects += 1;
                    if effects == 1 { "Effects audio".to_string() } else { format!("Effects audio {effects}") }
                }
            };
            slots.push(SlotSpec { key: format!("audio:{index}"), label, accepts: "audio" });
        }
    }
    slots
}

fn format_ms_label(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else {
        format!("{:.1} s", ms as f64 / 1000.0)
    }
}

fn view_state(state: &BatchState) -> BatchView {
    let now = Instant::now();
    let remaining = state.items.iter().filter(|i| matches!(i.state, ItemState::Queued | ItemState::Running | ItemState::Paused)).count() as u64;
    let done_times: Vec<u64> = state.items.iter().filter(|i| i.state == ItemState::Done).map(|i| i.elapsed_ms).collect();
    let average_ms = if done_times.is_empty() { None } else { Some(done_times.iter().sum::<u64>() / done_times.len() as u64) };
    let remaining_ms = average_ms.map(|avg| avg.saturating_mul(remaining));
    let finished = done_times.len() as u32;
    let note = if let (Some(avg), Some(rem)) = (average_ms, remaining_ms) {
        let rem_label = format_ms_label(rem);
        let avg_label = format_ms_label(avg);
        format!(
            "Estimate only: about {rem_label} remaining for {remaining} file(s), from {finished} finished file(s) at about {avg_label} each. Batch runs one file at a time on this machine."
        )
    } else {
        "Estimate not available yet; it appears after the first file finishes. Batch runs one file at a time on this machine.".to_string()
    };
    let elapsed_ms = if state.running {
        state.started_at.map(|s| now.duration_since(s).as_millis() as u64).unwrap_or(0)
    } else {
        state.finish_elapsed_ms
    };
    let workflow = state.workflow.as_ref();
    let saved_media = workflow.map(saved_media_lines).unwrap_or_default();
    let not_saved = workflow.map(|wf| wf.not_saved.clone()).unwrap_or_default();
    let source_missing_line = state.saved_source.as_ref().filter(|path| !path.is_file())
        .map(|path| format!("Saved source clip is missing: {}. Relink it or add another clip.", path.display()));
    let slots = workflow.map(|wf| slot_specs(wf).into_iter().map(|spec| {
        let path = state.media.get(&spec.key);
        let path_string = path.map(|p| p.to_string_lossy().into_owned());
        let picked_name = path.and_then(|p| p.file_name()).and_then(|n| n.to_str()).map(|s| s.to_string());
        let missing = path.is_some_and(|p| !p.is_file());
        let missing_line = if missing { path_string.as_ref().map(|p| format!("Saved file is missing: {p}. Relink it once.")) } else { None };
        MediaSlotView { key: spec.key, label: spec.label, accepts: spec.accepts, required: true, picked_name, path: path_string, missing, missing_line }
    }).collect()).unwrap_or_default();
    let status = if state.running {
        if state.paused { "paused".into() } else { "running".into() }
    } else {
        state.status.clone()
    };
    let items = state.items.iter().map(|item| {
        let live = item.started_at.map(|s| now.duration_since(s).as_millis() as u64).unwrap_or(0);
        BatchItemView {
            id: item.id,
            name: item.name.clone(),
            stage: item.stage.clone(),
            state: match item.state {
                ItemState::Queued => "queued",
                ItemState::Running => "running",
                ItemState::Paused => "paused",
                ItemState::Done => "done",
                ItemState::Failed => "failed",
                ItemState::Cancelled => "cancelled",
            },
            percent: item.percent,
            time_ms: if item.state == ItemState::Running { item.elapsed_ms.saturating_add(live) } else { item.elapsed_ms },
            result: item.result.clone(),
        }
    }).collect();
    BatchView {
        workflow_id: workflow.map(|w| w.id),
        workflow_name: workflow.map(|w| w.name.clone()).unwrap_or_default(),
        workflow_summary: workflow.map(summary_for).unwrap_or_default(),
        saved_media,
        not_saved,
        source_missing_line,
        status,
        running: state.running,
        paused: state.paused,
        output_folder: state.output.as_ref().map(|p| p.to_string_lossy().into_owned()),
        slots,
        items,
        estimate: EstimateView { average_ms, remaining_ms, finished, note },
        elapsed_ms,
    }
}

fn is_video_name(name: &str) -> bool {
    matches!(Path::new(name).extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(),
        Some("mp4" | "mov" | "mkv" | "webm" | "avi" | "ts" | "mts" | "m2ts" | "m4v"))
}

fn is_image_name(name: &str) -> bool {
    matches!(Path::new(name).extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "bmp"))
}

fn add_paths(state: &mut BatchState, paths: &[PathBuf]) -> Result<usize, String> {
    if state.running {
        return Err("Wait for the current batch to finish before adding clips.".into());
    }
    let mut added = 0usize;
    for path in paths {
        if state.items.len() >= MAX_ITEMS {
            return Err(format!("A batch can hold at most {MAX_ITEMS} files."));
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if name.is_empty() || !path.is_file() {
            return Err("Choose an existing local video file.".into());
        }
        if !is_video_name(&name) {
            return Err(format!("\"{name}\" is not a supported video file."));
        }
        if state.items.iter().any(|item| item.path.to_string_lossy().eq_ignore_ascii_case(&path.to_string_lossy())) {
            continue;
        }
        state.items.push(QueueItem {
            id: Uuid::new_v4(),
            path: path.clone(),
            name,
            state: ItemState::Queued,
            stage: "Queued".into(),
            previous_stage: "Queued".into(),
            percent: 0,
            result: String::new(),
            elapsed_ms: 0,
            started_at: None,
            cancel: Arc::new(AtomicBool::new(false)),
        });
        added += 1;
    }
    Ok(added)
}

#[tauri::command]
pub(crate) fn workflow_batch_open(
    id: String,
    studio: State<'_, Studio>,
    batch: State<'_, WorkflowBatch>,
) -> Result<BatchView, String> {
    let workflow = load_id(&studio, &id)?;
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.running {
        return Err("Finish or cancel the current batch before starting another.".into());
    }
    state.workflow = Some(workflow.clone());
    state.status = "idle".into();
    state.paused = false;
    state.output = None;
    state.media.clear();
    state.saved_source = workflow.media.iter().find(|item| item.role == "source").map(|item| PathBuf::from(&item.path));
    for item in &workflow.media {
        if item.role != "source" {
            state.media.insert(item.key.clone(), PathBuf::from(&item.path));
        }
    }
    state.items.clear();
    if let Some(source) = state.saved_source.clone() {
        if source.is_file() {
            let _ = add_paths(&mut state, &[source]);
        }
    }
    state.started_at = None;
    state.finish_elapsed_ms = 0;
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_add_files(
    paths: Vec<String>,
    batch: State<'_, WorkflowBatch>,
) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.workflow.is_none() {
        return Err("Choose a workflow to run first.".into());
    }
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    add_paths(&mut state, &paths)?;
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_add_folder(
    folder: String,
    batch: State<'_, WorkflowBatch>,
) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.workflow.is_none() {
        return Err("Choose a workflow to run first.".into());
    }
    let root = PathBuf::from(&folder);
    if !root.is_dir() {
        return Err("Choose an existing folder of videos.".into());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(&root)
        .map_err(|_| "Could not read the chosen folder.".to_string())?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.is_file() && path.file_name().and_then(|n| n.to_str()).is_some_and(is_video_name))
        .collect();
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    if files.is_empty() {
        return Err("That folder has no supported video files at the top level.".into());
    }
    add_paths(&mut state, &files)?;
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_add_assets(
    ids: Vec<String>,
    app: AppHandle,
    batch: State<'_, WorkflowBatch>,
) -> Result<BatchView, String> {
    let mut paths = Vec::new();
    for id in ids {
        let asset = asset_library::resolve_asset(&app, &id)?;
        if asset.kind != "video" {
            return Err(format!("\"{}\" is not a video asset.", asset.title));
        }
        paths.push(asset_library::asset_path(&app, &asset)?);
    }
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.workflow.is_none() {
        return Err("Choose a workflow to run first.".into());
    }
    add_paths(&mut state, &paths)?;
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_pick_media(
    slot: String,
    path: String,
    studio: State<'_, Studio>,
    batch: State<'_, WorkflowBatch>,
) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.running {
        return Err("Wait for the current batch to finish before changing media.".into());
    }
    let workflow = state.workflow.as_ref().ok_or("Choose a workflow to run first.")?;
    let spec = slot_specs(workflow).into_iter().find(|s| s.key == slot)
        .ok_or("That media slot does not exist in this workflow.")?;
    let path = PathBuf::from(path);
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if !path.is_file() {
        return Err("Choose an existing local file.".into());
    }
    if spec.accepts == "image" && !is_image_name(name) {
        return Err("Choose a PNG, JPEG, WebP or BMP image for this slot.".into());
    }
    if spec.accepts == "audio" && !audio::EXTENSIONS.iter().any(|ext| name.to_ascii_lowercase().ends_with(&format!(".{ext}"))) {
        return Err("Choose WAV, MP3, FLAC, AAC, M4A, OGG or Opus audio for this slot.".into());
    }
    let path_string = path.to_string_lossy().into_owned();
    let mut updated = state.workflow.as_ref().ok_or("Choose a workflow to run first.")?.clone();
    if let Some(entry) = updated.media.iter_mut().find(|item| item.key == slot) {
        entry.path = path_string.clone();
        entry.name = name.to_string();
    } else {
        updated.media.push(MediaRule { key: slot.clone(), role: if spec.accepts == "image" { "overlay".into() } else { "audio".into() }, label: spec.label.clone(), path: path_string, name: name.to_string() });
    }
    updated.updated_at = now_ms();
    store(&studio, &updated)?;
    state.workflow = Some(updated);
    state.media.insert(slot, path);
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_relink_source(
    path: String,
    studio: State<'_, Studio>,
    batch: State<'_, WorkflowBatch>,
) -> Result<BatchView, String> {
    let path = PathBuf::from(path);
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    if !path.is_file() {
        return Err("Choose an existing local video file.".into());
    }
    if !is_video_name(&name) {
        return Err(format!("\"{name}\" is not a supported video file."));
    }
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.running {
        return Err("Wait for the current batch to finish before relinking.".into());
    }
    let mut updated = state.workflow.clone().ok_or("Choose a workflow to run first.")?;
    state.saved_source = Some(path.clone());
    add_paths(&mut state, &[path.clone()])?;
    let path_string = path.to_string_lossy().into_owned();
    if let Some(entry) = updated.media.iter_mut().find(|item| item.role == "source") {
        entry.path = path_string;
        entry.name = name;
    } else {
        updated.media.push(MediaRule { key: "source:0".into(), role: "source".into(), label: "Source clip 1".into(), path: path_string, name });
    }
    updated.updated_at = now_ms();
    store(&studio, &updated)?;
    state.workflow = Some(updated);
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_clear_media(slot: String, batch: State<'_, WorkflowBatch>) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.running {
        return Err("Wait for the current batch to finish before changing media.".into());
    }
    state.media.remove(&slot);
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_set_output(folder: String, batch: State<'_, WorkflowBatch>) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.running {
        return Err("Wait for the current batch to finish before changing the output folder.".into());
    }
    let path = PathBuf::from(&folder);
    if !path.is_dir() {
        return Err("Choose an existing output folder.".into());
    }
    state.output = Some(path);
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_remove_item(id: String, batch: State<'_, WorkflowBatch>) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.running {
        return Err("Wait for the current batch to finish before removing clips.".into());
    }
    let parsed = Uuid::parse_str(&id).map_err(|_| "The queue item id is invalid.".to_string())?;
    state.items.retain(|item| item.id != parsed);
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_pause(batch: State<'_, WorkflowBatch>) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if !state.running {
        return Err("The batch is not running.".into());
    }
    state.paused = true;
    for item in &mut state.items {
        if item.state == ItemState::Running {
            item.elapsed_ms = item.elapsed_ms.saturating_add(item.started_at.map(|s| s.elapsed().as_millis() as u64).unwrap_or(0));
            item.started_at = None;
            item.previous_stage = item.stage.clone();
            item.stage = "Paused".into();
            item.state = ItemState::Paused;
        }
    }
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_resume(batch: State<'_, WorkflowBatch>) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if !state.running {
        return Err("The batch is not running.".into());
    }
    state.paused = false;
    for item in &mut state.items {
        if item.state == ItemState::Paused {
            item.state = ItemState::Running;
            item.started_at = Some(Instant::now());
            item.stage = if item.previous_stage.is_empty() { "Rendering".into() } else { item.previous_stage.clone() };
        }
    }
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_cancel_item(id: String, batch: State<'_, WorkflowBatch>) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    let parsed = Uuid::parse_str(&id).map_err(|_| "The queue item id is invalid.".to_string())?;
    if let Some(item) = state.items.iter_mut().find(|item| item.id == parsed) {
        match item.state {
            ItemState::Queued => {
                item.state = ItemState::Cancelled;
                item.stage = "Cancelled".into();
                item.result = "Cancelled before it started.".into();
            }
            ItemState::Running | ItemState::Paused => {
                item.cancel.store(true, Ordering::Release);
                item.stage = "Cancelling".into();
            }
            _ => {}
        }
    }
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_cancel_rest(batch: State<'_, WorkflowBatch>) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    for item in &mut state.items {
        match item.state {
            ItemState::Queued => {
                item.state = ItemState::Cancelled;
                item.stage = "Cancelled".into();
                item.result = "Cancelled before it started.".into();
            }
            ItemState::Running | ItemState::Paused => {
                item.cancel.store(true, Ordering::Release);
                item.stage = "Cancelling".into();
            }
            _ => {}
        }
    }
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_state(batch: State<'_, WorkflowBatch>) -> Result<BatchView, String> {
    let state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    Ok(view_state(&state))
}

#[tauri::command]
pub(crate) fn workflow_batch_start(
    app: AppHandle,
    studio: State<'_, Studio>,
    batch: State<'_, WorkflowBatch>,
) -> Result<BatchView, String> {
    let mut state = batch.state.lock().map_err(|_| "Workflow batch state is unavailable.")?;
    if state.running {
        return Err("The batch is already running.".into());
    }
    let workflow = state.workflow.clone().ok_or("Choose a workflow to run first.")?;
    if state.items.is_empty() {
        return Err("Add at least one clip before starting the batch.".into());
    }
    let output = state.output.clone().ok_or_else(|| "Choose an output folder before starting the batch.".to_string())?;
    if !output.is_dir() {
        return Err("The output folder is no longer available. Choose it again.".into());
    }
    let missing: Vec<String> = slot_specs(&workflow).into_iter().filter_map(|spec| match state.media.get(&spec.key) {
        None => Some(format!("{} is not set", spec.label)),
        Some(path) if !path.is_file() => Some(format!("Saved file is missing: {} ({}). Relink it once before starting.", spec.label, path.display())),
        _ => None,
    }).collect();
    if !missing.is_empty() {
        return Err(format!("Cannot start: {}.", missing.join("; ")));
    }
    let now = now_ms();
    let mut updated = workflow.clone();
    updated.last_used = Some(now);
    store(&studio, &updated)?;
    state.workflow = Some(updated.clone());
    state.running = true;
    state.paused = false;
    state.status = "running".into();
    state.started_at = Some(Instant::now());
    state.finish_elapsed_ms = 0;
    let mut snapshot = Vec::new();
    for item in &mut state.items {
        item.state = ItemState::Queued;
        item.stage = "Queued".into();
        item.previous_stage = "Queued".into();
        item.percent = 0;
        item.result.clear();
        item.elapsed_ms = 0;
        item.started_at = None;
        item.cancel = Arc::new(AtomicBool::new(false));
        snapshot.push((item.id, item.path.clone(), item.name.clone(), Arc::clone(&item.cancel)));
    }
    let view = view_state(&state);
    let state_arc = Arc::clone(&batch.state);
    drop(state);
    std::thread::spawn(move || {
        run_batch(app, state_arc, updated, snapshot, output);
    });
    Ok(view)
}

fn update_item(state: &Arc<Mutex<BatchState>>, id: Uuid, update: impl FnOnce(&mut QueueItem)) {
    if let Ok(mut locked) = state.lock() {
        if let Some(item) = locked.items.iter_mut().find(|item| item.id == id) {
            update(item);
        }
    }
}

fn stage_update(state: &Arc<Mutex<BatchState>>, id: Uuid, stage: &str, percent: u8) {
    update_item(state, id, |item| {
        if item.state != ItemState::Paused {
            item.stage = stage.to_string();
            item.previous_stage = stage.to_string();
            item.percent = percent.min(100);
        }
    });
}

fn check_control(state: &Arc<Mutex<BatchState>>, id: Uuid, cancel: &AtomicBool) -> Result<(), String> {
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        let paused = {
            let Ok(mut locked) = state.lock() else {
                return Err("Workflow batch state is unavailable.".into());
            };
            let paused = locked.paused;
            if paused {
                if let Some(item) = locked.items.iter_mut().find(|item| item.id == id) {
                    if item.state == ItemState::Running {
                        item.elapsed_ms = item.elapsed_ms.saturating_add(item.started_at.map(|s| s.elapsed().as_millis() as u64).unwrap_or(0));
                        item.started_at = None;
                        item.previous_stage = item.stage.clone();
                        item.stage = "Paused".into();
                        item.state = ItemState::Paused;
                    }
                }
            }
            paused
        };
        if !paused {
            let Ok(mut locked) = state.lock() else {
                return Err("Workflow batch state is unavailable.".into());
            };
            if let Some(item) = locked.items.iter_mut().find(|item| item.id == id) {
                if item.state == ItemState::Paused {
                    item.state = ItemState::Running;
                    item.started_at = Some(Instant::now());
                    if item.stage == "Paused" {
                        item.stage = if item.previous_stage.is_empty() { "Rendering".into() } else { item.previous_stage.clone() };
                    }
                }
            }
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn wait_before_item(state: &Arc<Mutex<BatchState>>, id: Uuid, cancel: &AtomicBool) -> Result<(), String> {
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        {
            let Ok(locked) = state.lock() else {
                return Err("Workflow batch state is unavailable.".into());
            };
            if let Some(item) = locked.items.iter().find(|item| item.id == id) {
                if item.state == ItemState::Cancelled {
                    return Err(CANCELLED.into());
                }
            }
            if !locked.paused {
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn run_batch(
    app: AppHandle,
    state: Arc<Mutex<BatchState>>,
    workflow: Workflow,
    items: Vec<(Uuid, PathBuf, String, Arc<AtomicBool>)>,
    output: PathBuf,
) {
    let studio = app.state::<Studio>();
    let recovery = studio.recovery.clone();
    let cache = studio.preview_cache.clone();
    for (id, path, name, cancel) in items {
        if let Err(_) = wait_before_item(&state, id, &cancel) {
            update_item(&state, id, |item| {
                if item.state != ItemState::Cancelled {
                    item.state = ItemState::Cancelled;
                    item.stage = "Cancelled".into();
                    item.result = "Cancelled before it started.".into();
                }
            });
            continue;
        }
        let started = Instant::now();
        update_item(&state, id, |item| {
            item.state = ItemState::Running;
            item.stage = "Preparing".into();
            item.previous_stage = "Preparing".into();
            item.percent = 0;
            item.result.clear();
            item.started_at = Some(started);
            item.elapsed_ms = 0;
        });
        let result = run_one(&app, &studio, &workflow, &state, id, &path, &name, &cancel, &output, &recovery, &cache);
        let elapsed = started.elapsed().as_millis() as u64;
        match result {
            Ok(line) => {
                update_item(&state, id, |item| {
                    item.state = ItemState::Done;
                    item.stage = "Done".into();
                    item.previous_stage = "Done".into();
                    item.percent = 100;
                    item.result = line;
                    item.elapsed_ms = elapsed;
                    item.started_at = None;
                });
            }
            Err(error) => {
                let cancelled = error == CANCELLED || cancel.load(Ordering::Acquire);
                update_item(&state, id, |item| {
                    if cancelled {
                        item.state = ItemState::Cancelled;
                        item.stage = "Cancelled".into();
                        item.result = "Cancelled. No file was kept for this clip.".into();
                    } else {
                        item.state = ItemState::Failed;
                        item.stage = "Failed".into();
                        item.result = format!("Failed: {}", clean_error(&error, &name));
                    }
                    item.elapsed_ms = elapsed;
                    item.started_at = None;
                });
            }
        }
    }
    if let Ok(mut locked) = state.lock() {
        locked.running = false;
        locked.paused = false;
        locked.status = "finished".into();
        locked.finish_elapsed_ms = locked.started_at.map(|s| s.elapsed().as_millis() as u64).unwrap_or(0);
    }
}

fn clean_error(error: &str, name: &str) -> String {
    let text = error.trim().replace(name, " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ").replace(" :", ":");
    if text.is_empty() {
        "The clip could not be processed.".into()
    } else {
        text.chars().take(500).collect()
    }
}

fn unique_output(output: &Path, workflow_name: &str, source: &Path) -> Result<PathBuf, String> {
    let clean = |value: &str| -> String {
        value.chars().map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '|' | '?' | '*') || c == char::from(92) || c.is_control() { '_' } else { c })
            .collect::<String>().trim().trim_end_matches('.').to_string()
    };
    let wf_name: String = clean(workflow_name).chars().take(60).collect();
    let wf_name = if wf_name.is_empty() { "Workflow".into() } else { wf_name };
    let stem: String = clean(source.file_stem().and_then(|s| s.to_str()).unwrap_or("clip")).chars().take(80).collect();
    let stem = if stem.is_empty() { "clip".into() } else { stem };
    for n in 1..=9999u32 {
        let file = if n == 1 { format!("{wf_name} - {stem}.mp4") } else { format!("{wf_name} - {stem} ({n}).mp4") };
        let dest = output.join(file);
        if fs::symlink_metadata(&dest).is_err() {
            return Ok(dest);
        }
    }
    Err("Could not find an unused output file name. Clear old files from the output folder.".into())
}

fn slot_path(state: &Arc<Mutex<BatchState>>, key: &str) -> Result<PathBuf, String> {
    let locked = state.lock().map_err(|_| "Workflow batch state is unavailable.".to_string())?;
    locked.media.get(key).cloned().ok_or_else(|| format!("Pick the required media ({key}) before starting."))
}

fn run_one(
    app: &AppHandle,
    studio: &Studio,
    wf: &Workflow,
    state: &Arc<Mutex<BatchState>>,
    id: Uuid,
    path: &Path,
    _name: &str,
    cancel: &AtomicBool,
    output: &Path,
    recovery: &Path,
    cache: &Path,
) -> Result<String, String> {
    stage_update(state, id, "Preparing", 0);
    check_control(state, id, cancel)?;
    let asset = Arc::new(media::inspect_source(path, None, cache, cancel)?);
    let need_us = (wf.trim.end_ms as i64) * 1000;
    if asset.media.duration_us < need_us {
        return Err(format!(
            "Clip is too short: {:.1} s; this workflow needs {:.1} s from the trim range.",
            asset.media.duration_us as f64 / 1_000_000.0,
            wf.trim.end_ms as f64 / 1000.0
        ));
    }
    let mut bounds = vec![wf.trim.start_ms];
    bounds.extend(wf.splits_ms.iter().map(|s| wf.trim.start_ms + s));
    bounds.push(wf.trim.end_ms);
    let mut trims = Vec::new();
    for pair in bounds.windows(2) {
        let raw = Trim { start_us: (pair[0] as i64) * 1000, end_us: (pair[1] as i64) * 1000 };
        let snapped = asset.snap(raw).map_err(|_| "The workflow trim and splits do not fit this clip's frame rate.".to_string())?;
        if snapped.end_us <= snapped.start_us {
            return Err("The workflow trim and splits produce an empty segment for this clip.".into());
        }
        trims.push(snapped);
    }
    let mut clips = Vec::new();
    for trim in &trims {
        clips.push(Clip {
            id: Uuid::new_v4(),
            source_name: asset.media.filename.clone(),
            source_identity: asset.identity.clone(),
            trim: *trim,
            duration_us: Some(asset.media.duration_us),
        });
    }
    let transitions: Vec<transitions::Transition> = wf.transitions.iter().filter_map(|rule| {
        if rule.after_clip + 1 < clips.len() {
            Some(transitions::Transition {
                left: clips[rule.after_clip].id,
                right: clips[rule.after_clip + 1].id,
                kind: rule.kind,
                frames: rule.frames,
            })
        } else { None }
    }).collect();
    let mut cards = media::composition::Composition::default();
    let mut intro_card = None;
    let mut outro_card = None;
    for role in ["intro", "outro"] {
        let rule = if role == "intro" { wf.intro_card.as_ref() } else { wf.outro_card.as_ref() };
        let Some(rule) = rule else { continue };
        check_control(state, id, cancel)?;
        let image_path = slot_path(state, &format!("card:{role}"))?;
        let image = Arc::new(media::composition::load_image(&image_path, None, cache, cancel)?);
        let card = media::composition::Card { name: rule.name.clone(), identity: image.identity.clone(), duration_ms: rule.duration_ms, mode: rule.mode };
        if role == "intro" { intro_card = Some(card.clone()); cards.intro = Some((image, card)); }
        else { outro_card = Some(card.clone()); cards.outro = Some((image, card)); }
    }
    let mut project = Project {
        schema_version: 6,
        clips,
        intro: intro_card,
        outro: outro_card,
        export_preset: wf.export_preset,
        audio: None,
        captions: None,
        transitions,
        title: wf.title.clone(),
        logo: None,
        production: None,
        redactions: wf.redactions.clone(),
        crop: wf.crop,
        smart_reframe: wf.smart_reframe,
        overlays: Vec::new(),
        dub: None,
    };
    let program = audio::program_samples(&project);
    let mut audio_assets: Vec<Arc<audio::AudioAsset>> = Vec::new();
    let mut render_mix = None;
    if let Some(rule) = &wf.audio {
        let mut audio_clips = Vec::new();
        for (index, clip_rule) in rule.clips.iter().enumerate() {
            check_control(state, id, cancel)?;
            let audio_path = slot_path(state, &format!("audio:{index}"))?;
            let inspected = Arc::new(audio::inspect(&audio_path, cancel)?);
            let source_duration = inspected.source.duration;
            let start = clip_rule.start_samples.min(source_duration.saturating_sub(1));
            let end = clip_rule.end_samples.unwrap_or(source_duration).min(source_duration);
            if end <= start {
                return Err(format!("Saved audio for slot {} has an empty trim range.", index + 1));
            }
            let at = clip_rule.at_samples.min(program.saturating_sub(1));
            let length = (end - start).min(program.saturating_sub(at));
            if length == 0 {
                return Err(format!("Saved audio for slot {} is empty.", index + 1));
            }
            if clip_rule.fade_in_samples.checked_add(clip_rule.fade_out_samples).is_none_or(|f| f > length) {
                return Err(format!(
                    "The audio picked for slot {} ({:.1} s) is too short for the workflow fades ({:.1} s in, {:.1} s out).",
                    index + 1,
                    length as f64 / audio::RATE as f64,
                    clip_rule.fade_in_samples as f64 / audio::RATE as f64,
                    clip_rule.fade_out_samples as f64 / audio::RATE as f64
                ));
            }
            audio_clips.push(audio::AudioClip {
                id: Uuid::new_v4(),
                source: inspected.source.clone(),
                placement: audio::Placement {
                    track: clip_rule.track,
                    at,
                    start,
                    end: start + length,
                    fade_in: clip_rule.fade_in_samples,
                    fade_out: clip_rule.fade_out_samples,
                    gain: clip_rule.gain,
                    mute: clip_rule.mute,
                },
            });
            audio_assets.push(inspected);
        }
        let mix = audio::Mix {
            original: audio::Level { gain: rule.original_gain, mute: false, solo: false },
            tracks: rule.tracks,
            master_gain: rule.master_gain,
            clips: audio_clips,
        };
        mix.validate(program)?;
        render_mix = Some(audio::sources_for(&mix, &audio_assets)?);
        project.audio = Some(mix);
    }
    check_control(state, id, cancel)?;
    let mut logo_plan = None;
    if let Some(settings) = &wf.logo {
        let logo_path = slot_path(state, "logo")?;
        let image = Arc::new(media::composition::load_image(&logo_path, None, cache, cancel)?);
        let logo_name = logo_path.file_name().and_then(|n| n.to_str()).unwrap_or("logo.png").to_string();
        project.logo = Some(logo::Logo { name: logo_name, identity: image.identity.clone(), settings: settings.clone() });
        logo_plan = Some((image, settings.clone()));
    }
    let mut overlay_images: Vec<Arc<media::composition::Image>> = Vec::new();
    for overlay in wf.overlays.iter().filter(|o| o.enabled) {
        check_control(state, id, cancel)?;
        let overlay_path = slot_path(state, &format!("overlay:{}", overlay.slot))?;
        let image = Arc::new(media::composition::load_image(&overlay_path, None, cache, cancel)?);
        let overlay_name = overlay_path.file_name().and_then(|n| n.to_str()).unwrap_or("overlay.png").to_string();
        project.overlays.push(Overlay {
            id: Uuid::new_v4(),
            name: overlay_name,
            identity: image.identity.clone(),
            role: overlay.role,
            opacity: overlay.opacity,
            start_ms: overlay.start_ms,
            end_ms: overlay.end_ms,
            position: overlay.position,
            enabled: true,
        });
        overlay_images.push(image);
    }
    if let Some(dub) = &wf.dub {
        project.dub = Some(translation::DubProject {
            target_language: dub.target_language.clone(),
            source_note: String::new(),
            speakers: Vec::new(),
            turns: Vec::new(),
            translator_provider: dub.translator_provider.clone(),
            translator_engine: dub.translator_engine.clone(),
            translator_model: dub.translator_model.clone(),
            voice_choices: Vec::new(),
            timing: None,
            dub_wav: String::new(),
            dub_audio_clip_id: None,
            captions_srt_path: String::new(),
            captions_vtt_path: String::new(),
            captions_srt: String::new(),
            captions_vtt: String::new(),
            captions_include_labels: dub.captions_include_labels,
            clipped_note: String::new(),
        });
    }
    if let Some(rule) = &wf.captions {
        let cues: Vec<(u64, u64, String)> = rule.cues.iter().map(|c| (c.start_ms, c.end_ms, c.text.clone())).collect();
        project.captions = Some(captions::workflow_track(&project, rule.style, &cues)?);
    }
    validate_project(&project).map_err(|e| format!("The workflow settings do not fit this clip: {e}"))?;
    let overlays_plan = project.overlays.iter().enumerate().map(|(index, overlay)| {
        let image = Arc::clone(&overlay_images[index]);
        let (start, end) = overlay_timing(&project, overlay);
        let range = match (start, end) {
            (None, None) => None,
            _ => Some((start.unwrap_or(0), end.unwrap_or(u32::MAX))),
        };
        (image, overlay.clone(), range)
    }).collect::<Vec<_>>();
    let mut reframe_views = None;
    if wf.smart_reframe && reframe::applicable(wf.export_preset) {
        stage_update(state, id, "Analyzing Smart reframe", 0);
        let tools = Tools::detect()?;
        let mut views = Vec::with_capacity(trims.len());
        for trim in &trims {
            check_control(state, id, cancel)?;
            let view = reframe::analyze(&tools, &asset, *trim, wf.export_preset, cancel, &mut |pct| {
                let _ = check_control(state, id, cancel);
                stage_update(state, id, "Analyzing Smart reframe", pct);
            })?;
            views.push(view);
        }
        reframe_views = Some(views);
    }
    check_control(state, id, cancel)?;
    let captions_ass = captions::render_captions(&project)?;
    let fades = transitions::plan(&project)?;
    let sequence = media::sequence_export::Sequence {
        clips: trims.iter().map(|trim| (Arc::clone(&asset), *trim)).collect(),
        cards,
        mix: render_mix,
        captions: captions_ass,
        preset: wf.export_preset,
        fades,
        logo: logo_plan,
        overlays: overlays_plan,
        redactions: project.redactions.clone(),
        crop: project.crop,
        reframe: reframe_views,
    };
    let destination = unique_output(output, &wf.name, path)?;
    let report_state = Arc::clone(state);
    let report = move |phase: &str, pct: u8| {
        if check_control(&report_state, id, cancel).is_err() {
            return;
        }
        stage_update(&report_state, id, phase, pct);
    };
    let bytes = super::export_staged(&destination, recovery, cancel, |staging, receipt| {
        sequence.export(&destination, staging, cancel, receipt, report)
    })?;
    let done = media::inspect_source(&destination, None, cache, &AtomicBool::new(false))?;
    let width = done.media.width;
    let height = done.media.height;
    let duration_ms = (done.media.duration_us as f64 / 1000.0).round() as u64;
    let seconds = done.media.duration_us as f64 / 1_000_000.0;
    let file_name = destination.file_name().and_then(|n| n.to_str()).unwrap_or("output.mp4").to_string();
    let title = destination.file_stem().and_then(|s| s.to_str()).unwrap_or("output").to_string();
    let mut line = format!(
        "Saved: {file_name} · {:.2} MB ({bytes} bytes) · {seconds:.3} s · {width}×{height}",
        bytes as f64 / (1024.0 * 1024.0)
    );
    match asset_library::register_workflow_output(app, &destination, &title, &wf.name, width, height, duration_ms, bytes) {
        Ok(_) => line.push_str(" · Added to Asset Library."),
        Err(error) => line.push_str(&format!(" · Asset Library update failed: {error}")),
    }
    if let Ok(mut saved) = load_id(studio, &wf.id.to_string()) {
        saved.run_count = saved.run_count.saturating_add(1);
        saved.last_used = Some(now_ms());
        let _ = store(studio, &saved);
        if let Ok(mut locked) = state.lock() {
            if let Some(current) = &mut locked.workflow {
                if current.id == saved.id {
                    current.run_count = saved.run_count;
                    current.last_used = saved.last_used;
                }
            }
        }
    }
    Ok(line)
}
