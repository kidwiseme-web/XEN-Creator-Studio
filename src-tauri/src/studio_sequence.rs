use super::*;

pub(super) const MAX_CLIPS: usize = 20;
const LEGACY_CLIP_LIMIT: usize = 8;
const MAX_DURATION_US: i64 = 3_600_000_000;

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Clip {
    pub id: Uuid,
    pub source_name: String,
    pub source_identity: FileIdentity,
    pub trim: Trim,
    pub duration_us: Option<i64>,
}

impl Clip {
    pub fn from_asset(asset: &Asset) -> Self {
        Self {
            id: Uuid::new_v4(),
            source_name: asset.media.filename.clone(),
            source_identity: asset.identity.clone(),
            trim: asset.full(),
            duration_us: Some(asset.media.duration_us),
        }
    }

    pub fn matches(&self, asset: &Asset) -> bool {
        self.source_identity == asset.identity
            && self
                .duration_us
                .is_none_or(|duration| duration == asset.media.duration_us)
            && asset.snap(self.trim).ok() == Some(self.trim)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum OverlayRole {
    Overlay,
    TitleBackground,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum OverlayPosition {
    Full,
    Center,
    TopLeft,
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Default for OverlayPosition {
    fn default() -> Self { Self::Full }
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Overlay {
    pub id: Uuid,
    pub name: String,
    pub identity: FileIdentity,
    #[serde(default = "default_overlay_role")]
    pub role: OverlayRole,
    #[serde(default = "default_overlay_opacity")]
    pub opacity: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u32>,
    #[serde(default)]
    pub position: OverlayPosition,
    #[serde(default = "default_overlay_enabled")]
    pub enabled: bool,
}

fn default_overlay_role() -> OverlayRole { OverlayRole::Overlay }
fn default_overlay_opacity() -> u8 { 100 }
fn default_overlay_enabled() -> bool { true }

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Project {
    pub schema_version: u32,
    pub clips: Vec<Clip>,
    pub intro: Option<Card>,
    pub outro: Option<Card>,
    pub export_preset: ExportPreset,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<audio::Mix>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions: Option<captions::Track>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<transitions::Transition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<captions::Title>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<logo::Logo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub production: Option<templates::Production>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub redactions: Vec<redact::Region>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<redact::Crop>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub smart_reframe: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overlays: Vec<Overlay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dub: Option<translation::DubProject>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LegacyProject {
    schema_version: u32,
    source_name: String,
    source_identity: FileIdentity,
    trim: Trim,
    #[serde(default)]
    intro: Option<Card>,
    #[serde(default)]
    outro: Option<Card>,
    #[serde(default)]
    export_preset: ExportPreset,
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
enum ProjectFile {
    Sequence(Project),
    Legacy(LegacyProject),
}

impl Project {
    pub fn upgrade_capacity(&mut self) {
        if self.schema_version < 4 && self.clips.len() > LEGACY_CLIP_LIMIT {
            self.schema_version = 4;
        }
    }

    pub fn single(clip: Clip) -> Self {
        Self {
            schema_version: 3,
            clips: vec![clip],
            intro: None,
            outro: None,
            export_preset: ExportPreset::default(),
            audio: None,
            captions: None,
            transitions: Vec::new(),
            title: None,
            logo: None,
            production: None,
            redactions: Vec::new(),
            crop: None,
            smart_reframe: false,
            overlays: Vec::new(),
            dub: None,
        }
    }

    pub fn to_file(&self) -> impl Serialize {
        if let [clip] = self.clips.as_slice() {
            if self.schema_version >= 4 {
                return ProjectFile::Sequence(self.clone());
            }
            return ProjectFile::Legacy(LegacyProject {
                schema_version: 2,
                source_name: clip.source_name.clone(),
                source_identity: clip.source_identity.clone(),
                trim: clip.trim,
                intro: self.intro.clone(),
                outro: self.outro.clone(),
                export_preset: self.export_preset,
            });
        }
        ProjectFile::Sequence(self.clone())
    }
}

impl ProjectFile {
    pub fn into_project(self) -> Result<Project, String> {
        let project = match self {
            Self::Sequence(project) => project,
            Self::Legacy(legacy) => {
                if !matches!(legacy.schema_version, 1 | 2)
                    || (legacy.schema_version == 1
                        && (legacy.intro.is_some() || legacy.outro.is_some()))
                {
                    return Err("This project version is not supported by XEN.".into());
                }
                Project {
                    schema_version: 3,
                    clips: vec![Clip {
                        id: Uuid::new_v4(),
                        source_name: legacy.source_name,
                        source_identity: legacy.source_identity,
                        trim: legacy.trim,
                        duration_us: None,
                    }],
                    intro: legacy.intro,
                    outro: legacy.outro,
                    export_preset: legacy.export_preset,
                    audio: None,
                    captions: None,
                    transitions: Vec::new(),
                    title: None,
                    logo: None,
                    production: None,
                    redactions: Vec::new(),
                    crop: None,
                    smart_reframe: false,
                    overlays: Vec::new(),
                    dub: None,
                }
            }
        };
        validate_project(&project)?;
        Ok(project)
    }
}

pub(super) fn read_project(path: &Path) -> Result<Project, String> {
    read_json::<ProjectFile>(path)?.into_project()
}

pub(super) fn parse_project(bytes: &[u8]) -> Result<Project, String> {
    if bytes.len() as u64 > PROJECT_LIMIT {
        return Err("The project exceeds its size limit.".into());
    }
    serde_json::from_slice::<ProjectFile>(bytes)
        .map_err(|_| "The project could not be validated.")?.into_project()
}

pub(super) fn validate_project(project: &Project) -> Result<(), String> {
    if !matches!(project.schema_version, 3..=8)
        || ((project.schema_version >= 7) != project.production.is_some())
        || ((project.schema_version == 8) != project.production.as_ref().is_some_and(|plan| plan.custom.is_some()))
        || (project.schema_version < 5 && project.audio.is_some())
        || (project.schema_version == 5 && project.audio.is_none())
        || (project.schema_version < 6
            && (project.logo.is_some()
                || project.title.is_some()
                || project.captions.is_some()
                || !project.transitions.is_empty()
                || !project.redactions.is_empty()
                || project.crop.is_some()
                || project.export_preset != ExportPreset::H264Mp4))
    {
        return Err("This project version is not supported by XEN.".into());
    }
    if [&project.intro, &project.outro]
        .into_iter()
        .flatten()
        .any(|card| !safe_name(&card.name) || !Card::valid_duration(card.duration_ms))
    {
        return Err("The project contains an invalid image or duration.".into());
    }
    let limit = if project.schema_version == 3 {
        LEGACY_CLIP_LIMIT
    } else {
        MAX_CLIPS
    };
    if let Some(production) = &project.production {
        production.validate()?;
    }
    if (project.clips.is_empty() && project.production.is_none()) || project.clips.len() > limit {
        return Err(format!(
            "A Studio project must have between 1 and {limit} clips."
        ));
    }
    let mut ids = std::collections::HashSet::new();
    let mut duration = 0;
    for clip in &project.clips {
        let end = clip.trim.end_us;
        if clip.id.is_nil()
            || !ids.insert(clip.id)
            || !safe_name(&clip.source_name)
            || clip.trim.start_us < 0
            || end <= clip.trim.start_us
            || end > MAX_DURATION_US
            || clip
                .duration_us
                .is_some_and(|duration| duration < end || duration > MAX_DURATION_US)
        {
            return Err("The project contains an invalid clip reference or trim range.".into());
        }
        duration += end - clip.trim.start_us;
    }
    duration += [&project.intro, &project.outro]
        .into_iter()
        .flatten()
        .map(|card| i64::from(card.duration_ms) * 1000)
        .sum::<i64>();
    if project.schema_version >= 4 && duration > MAX_DURATION_US {
        return Err("The project exceeds the one-hour sequence limit.".into());
    }
    if let Some(mix) = &project.audio {
        mix.validate(audio::program_samples(project))?;
    }
    if project.logo.as_ref().is_some_and(|logo| !logo.valid()) {
        return Err("The project has invalid logo settings.".into());
    }
    let mut overlay_ids = std::collections::HashSet::new();
    if project.overlays.len() > 8
        || project.overlays.iter().any(|overlay| {
            overlay.id.is_nil()
                || !overlay_ids.insert(overlay.id)
                || !safe_name(&overlay.name)
                || overlay.opacity > 100
                || !redact::valid_time(overlay.start_ms, overlay.end_ms)
        })
    {
        return Err("The project contains an invalid overlay image.".into());
    }
    if project.redactions.len() > redact::MAX_REGIONS
        || project.redactions.iter().any(|region| !region.valid())
        || project.crop.as_ref().is_some_and(|crop| !crop.valid())
    {
        return Err("The project has invalid watermark removal settings.".into());
    }
    transitions::validate(&project.transitions)?;
    if let Some(title) = &project.title {
        title.validate(3_600_000)?;
    }
    if let Some(captions) = &project.captions {
        captions.validate(project)?;
    }
    if let Some(dub) = &project.dub {
        dub.validate()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_round_trips_order_and_duplicate_sources() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("Source.mp4");
        fs::write(&source, b"source fixture").unwrap();
        let identity = FileIdentity::read(&source).unwrap();
        let clip = |name: &str, end_us| Clip {
            id: Uuid::new_v4(),
            source_name: name.into(),
            source_identity: identity.clone(),
            trim: Trim {
                start_us: 0,
                end_us,
            },
            duration_us: Some(5_000_000),
        };
        let first = clip("First.mp4", 1_000_000);
        let second = clip("Second.mp4", 2_000_000);
        let third = clip("First.mp4", 3_000_000);
        let mut project = Project::single(first.clone());
        project.clips.extend([second.clone(), third.clone()]);
        let mut session = Session {
            project: Some(project),
            ..Default::default()
        };
        session
            .edit_sequence(third.id, ClipAction::Select, None, None)
            .unwrap();
        session
            .edit_sequence(third.id, ClipAction::MoveEarlier, None, None)
            .unwrap();
        assert_eq!(session.clip().unwrap().id, third.id);
        assert_eq!(session.view().sequence_duration_us, 6_000_000);
        let path = root.path().join("Sequence.xenproj");
        commit_project(&path, session.project.as_ref().unwrap(), None).unwrap();
        let saved = read_project(&path).unwrap();
        assert_eq!(
            saved.clips.iter().map(|clip| clip.id).collect::<Vec<_>>(),
            [first.id, third.id, second.id]
        );
        assert!(saved.clips[0].source_identity == saved.clips[1].source_identity);
        assert!(session.view().clips.iter().all(|clip| !clip.linked));
        session
            .edit_sequence(third.id, ClipAction::Remove, None, None)
            .unwrap();
        assert_eq!(session.clip().unwrap().id, second.id);
        assert_eq!(session.view().sequence_duration_us, 3_000_000);
        assert_eq!(fs::read(source).unwrap(), b"source fixture");

        let mut invalid = saved.clone();
        invalid.clips[1].id = invalid.clips[0].id;
        assert!(validate_project(&invalid)
            .unwrap_err()
            .contains("invalid clip"));
        let mut future = serde_json::to_value(saved).unwrap();
        future["schemaVersion"] = serde_json::json!(99);
        write_json(&path, &future, true).unwrap();
        assert!(read_project(&path).err().unwrap().contains("not supported"));
    }
}
