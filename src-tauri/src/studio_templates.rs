use super::*;

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TemplateId {
    QuickShort,
    RapidShort,
    OneMinuteStory,
    ExtendedStory,
    CinematicProduction,
    RapidCinematicProduction,
    Custom,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Production {
    pub template: TemplateId,
    pub version: u32,
    pub allow_variance: bool,
    pub caption_style: captions::CaptionStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<custom_templates::Layout>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Template {
    id: TemplateId,
    version: u32,
    name: String,
    slots: usize,
    seconds_per_slot: u32,
    preset: ExportPreset,
    tracks: &'static [&'static str],
    titles: bool,
    branding: bool,
}

impl TemplateId {
    pub(super) const ALL: [Self; 6] = [
        Self::QuickShort, Self::RapidShort, Self::OneMinuteStory,
        Self::ExtendedStory, Self::CinematicProduction, Self::RapidCinematicProduction,
    ];

    fn definition(self) -> Template {
        let (name, slots, seconds_per_slot, preset, tracks, titles, branding) = match self {
            Self::QuickShort => ("Quick Short", 3, 10, ExportPreset::Vertical, &["Narration"][..], false, true),
            Self::RapidShort => ("Rapid Short", 5, 6, ExportPreset::Vertical, &["Narration"][..], false, true),
            Self::OneMinuteStory => ("One-Minute Story", 6, 10, ExportPreset::Widescreen, &["Narration", "Music"][..], true, false),
            Self::ExtendedStory => ("Extended Story", 9, 10, ExportPreset::Widescreen, &["Narration", "Music", "Effects"][..], false, true),
            Self::CinematicProduction => ("Cinematic Production", 12, 10, ExportPreset::Widescreen, &["Narration", "Music", "Effects"][..], true, true),
            Self::RapidCinematicProduction => ("Rapid Cinematic Production", 20, 6, ExportPreset::Widescreen, &["Narration", "Music", "Effects"][..], true, true),
            Self::Custom => ("Custom", 0, 0, ExportPreset::H264Mp4, &[][..], false, false),
        };
        Template { id: self, version: 1, name: name.into(), slots, seconds_per_slot, preset, tracks, titles, branding }
    }
}

impl Production {
    pub(super) fn validate(&self) -> Result<(), String> {
        match (&self.custom, self.template) {
            (Some(layout), TemplateId::Custom) => layout.validate()?,
            (None, id) if id != TemplateId::Custom => {},
            _ => return Err("This project has an invalid template layout.".into()),
        }
        if self.version != self.template.definition().version {
            return Err("This production template version is unsupported.".into());
        }
        Ok(())
    }
}

pub(super) fn instantiate(id: TemplateId) -> Project {
    let template = id.definition();
    let mut audio = audio::Mix::default();
    audio.original.gain = 55;
    audio.tracks[audio::Track::Music.index()].gain = 30;
    audio.tracks[audio::Track::Effects.index()].gain = 50;
    Project {
        schema_version: 7,
        clips: Vec::new(),
        intro: None,
        outro: None,
        export_preset: template.preset,
        audio: Some(audio),
        captions: None,
        transitions: Vec::new(),
        title: None,
        logo: None,
        redactions: Vec::new(),
        crop: None,
        smart_reframe: false,
            overlays: Vec::new(),
            dub: None,
        production: Some(Production {
            template: id, version: template.version, allow_variance: false, custom: None,
            caption_style: if template.preset == ExportPreset::Vertical {
                captions::CaptionStyle::HighContrast
            } else {
                captions::CaptionStyle::Standard
            },
        }),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProductionView {
    template: Template,
    clip_frames: Vec<i64>,
    planned_frames: Vec<i64>,
    allow_variance: bool,
    matches_plan: bool,
}

pub(super) fn view(project: &Project) -> Option<ProductionView> {
    let production = project.production.as_ref()?;
    let mut template = production.template.definition();
    let planned_frames = if let Some(custom) = &production.custom {
        template.name = custom.name.clone();
        template.slots = custom.frames.len();
        template.preset = project.export_preset;
        template.branding = custom.branding.is_some();
        custom.frames.clone()
    } else {
        vec![i64::from(template.seconds_per_slot) * 30; template.slots]
    };
    let clip_frames: Vec<_> = project.clips.iter()
        .map(|clip| media::composition::video_frames(clip.trim)).collect();
    let matches_plan = clip_frames == planned_frames;
    Some(ProductionView { template, clip_frames, planned_frames, allow_variance: production.allow_variance, matches_plan })
}

pub(super) fn export_allowed(project: &Project) -> bool {
    view(project).is_none_or(|view| view.matches_plan || view.allow_variance)
}

#[tauri::command]
pub(crate) fn studio_templates() -> Vec<Template> {
    TemplateId::ALL.into_iter().map(TemplateId::definition).collect()
}

#[tauri::command]
pub(crate) fn studio_new_from_template(
    id: TemplateId, discard: bool, app: State<'_, AppState>, studio: State<'_, Studio>,
) -> Result<View, String> {
    require_sequence_worker()?;
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    session.can_replace(discard)?;
    let project = instantiate(id);
    validate_project(&project)?;
    *session = Session { project: Some(project), dirty: true, ..Session::default() };
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_template_variance(
    allow: bool, app: State<'_, AppState>, studio: State<'_, Studio>,
) -> Result<View, String> {
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    let previous = session.project.clone().ok_or("Open a templated project first.")?;
    let mut project = previous.clone();
    let production = project.production.as_mut().ok_or("This project has no template clip plan.")?;
    if production.allow_variance != allow {
        production.allow_variance = allow;
        session.project = Some(project);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_templates_have_exact_plans_and_round_trip_into_independent_projects() {
        let root = tempfile::tempdir().unwrap();
        let expected = [(3, 10), (5, 6), (6, 10), (9, 10), (12, 10), (20, 6)];
        for (id, (slots, seconds)) in TemplateId::ALL.into_iter().zip(expected) {
            let project = instantiate(id);
            let view = view(&project).unwrap();
            assert_eq!((view.template.slots, view.template.seconds_per_slot), (slots, seconds));
            assert!(!export_allowed(&project));
            let path = root.path().join(format!("{slots}.xenproj"));
            commit_project(&path, &project, None).unwrap();
            let mut loaded = read_project(&path).unwrap();
            assert!(loaded == project);
            loaded.production.as_mut().unwrap().allow_variance = true;
            assert!(export_allowed(&loaded));
            assert!(!export_allowed(&project));
            loaded.production.as_mut().unwrap().version = 2;
            assert!(validate_project(&loaded).is_err());
        }
    }
}
