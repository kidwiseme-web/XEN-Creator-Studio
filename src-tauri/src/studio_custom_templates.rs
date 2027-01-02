use super::*;

const MAX_TEMPLATES: usize = 128;
const SCHEMA: u32 = 1;

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Layout {
    pub id: Uuid,
    pub name: String,
    pub frames: Vec<i64>,
    pub branding: Option<logo::Settings>,
}

impl Layout {
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.id.is_nil() || !safe_name(&self.name) || self.name.chars().count() > 80
            || self.frames.is_empty() || self.frames.len() > MAX_CLIPS
            || self.frames.iter().any(|frames| !(1..=108_000).contains(frames))
            || self.frames.iter().sum::<i64>() > 108_000
            || self.branding.is_some_and(|brand| !brand.valid_branding())
        {
            return Err("The template layout is invalid.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Template {
    schema: u32,
    revision: u32,
    layout: Layout,
    description: String,
    format: ExportPreset,
    caption_style: captions::CaptionStyle,
    original: audio::Level,
    tracks: [audio::Level; 3],
    master_gain: u16,
}

impl Template {
    fn validate(&self) -> Result<(), String> {
        self.layout.validate()?;
        if self.schema != SCHEMA || self.revision != 1 || self.description.chars().count() > 500
            || self.description.chars().any(char::is_control) {
            return Err("The template schema or description is invalid.".into());
        }
        self.mix().validate(0)
    }

    fn mix(&self) -> audio::Mix {
        audio::Mix { original: self.original, tracks: self.tracks, master_gain: self.master_gain, clips: Vec::new() }
    }

    fn capture(project: &Project, name: String, description: String) -> Result<Self, String> {
        let name = name.trim().to_owned();
        let frames = project.clips.iter().map(|clip| media::composition::video_frames(clip.trim)).collect();
        let mix = project.audio.clone().unwrap_or_default();
        let template = Self {
            schema: SCHEMA, revision: 1,
            layout: Layout { id: Uuid::new_v4(), name, frames, branding: project.logo.as_ref().map(|logo| logo.settings) },
            description, format: project.export_preset, caption_style: captions::preferred_style(project),
            original: mix.original, tracks: mix.tracks, master_gain: mix.master_gain,
        };
        template.validate()?;
        Ok(template)
    }

    fn instantiate(&self) -> Result<Project, String> {
        self.validate()?;
        let project = Project {
            schema_version: 8, clips: Vec::new(), intro: None, outro: None,
            export_preset: self.format, audio: Some(self.mix()), captions: None,
            transitions: Vec::new(), title: None, logo: None,
            redactions: Vec::new(), crop: None, smart_reframe: false,
            overlays: Vec::new(),
            dub: None,
            production: Some(templates::Production {
                template: templates::TemplateId::Custom, version: self.revision,
                allow_variance: false, caption_style: self.caption_style, custom: Some(self.layout.clone()),
            }),
        };
        validate_project(&project)?;
        Ok(project)
    }
}

fn folder(studio: &Studio, create: bool) -> Result<PathBuf, String> {
    let path = studio.custom_templates.clone();
    if !media::is_local(&path) { return Err("Templates require local storage.".into()); }
    if create && !path.exists() {
        fs::create_dir(&path).map_err(|_| "Could not create the local template folder.")?;
    }
    if path.exists() && !ordinary_dir(&path) {
        return Err("The local template folder is unavailable.".into());
    }
    Ok(path)
}

fn load(path: &Path) -> Result<Template, String> {
    let path = media::local_file(path)?;
    let template: Template = read_json(&path)?;
    template.validate()?;
    Ok(template)
}

fn saved(studio: &Studio, id: Uuid) -> Result<Template, String> {
    let template = load(&folder(studio, false)?.join(format!("{id}.xentpl")))?;
    if template.layout.id != id { return Err("Stored template identity does not match.".into()); }
    Ok(template)
}

fn catalog(studio: &Studio) -> Result<Vec<Template>, String> {
    let root = folder(studio, false)?;
    if !root.exists() { return Ok(Vec::new()); }
    let entries = fs::read_dir(&root).map_err(|_| "Could not read the local templates.")?;
    let mut templates = Vec::new();
    for entry in entries.take(MAX_TEMPLATES + 16) {
        let entry = entry.map_err(|_| "Could not read a local template entry.")?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "xentpl") {
            let id = path.file_stem().and_then(|name| name.to_str())
                .and_then(|id| Uuid::parse_str(id).ok()).ok_or("Invalid stored template name.")?;
            templates.push(saved(studio, id)?);
        }
    }
    templates.sort_by(|left, right| left.layout.name.to_lowercase().cmp(&right.layout.name.to_lowercase()));
    Ok(templates)
}

fn store(studio: &Studio, template: &Template) -> Result<(), String> {
    template.validate()?;
    if catalog(studio)?.len() >= MAX_TEMPLATES {
        return Err("The local template catalog is full.".into());
    }
    let path = folder(studio, true)?.join(format!("{}.xentpl", template.layout.id));
    write_json(&path, template, false)
}

#[tauri::command]
pub(crate) fn studio_custom_templates(studio: State<'_, Studio>) -> Result<Vec<Template>, String> {
    catalog(&studio)
}

#[tauri::command]
pub(crate) fn studio_save_as_template(
    name: String, description: String, studio: State<'_, Studio>, app: State<'_, AppState>,
) -> Result<(), String> {
    let _work = studio.begin(&app, None)?;
    let project = studio.session()?.project.clone().ok_or("Open a project before making a template.")?;
    store(&studio, &Template::capture(&project, name, description)?)
}

#[tauri::command]
pub(crate) fn studio_instantiate_custom(
    id: Uuid, discard: bool, studio: State<'_, Studio>, app: State<'_, AppState>,
) -> Result<View, String> {
    require_sequence_worker()?;
    let _work = studio.begin(&app, None)?;
    let project = saved(&studio, id)?.instantiate()?;
    let mut session = studio.session()?;
    session.can_replace(discard)?;
    *session = Session { project: Some(project), dirty: true, ..Session::default() };
    Ok(session.view())
}

#[tauri::command]
pub(crate) fn studio_duplicate_template(
    id: Uuid, studio: State<'_, Studio>, app: State<'_, AppState>,
) -> Result<(), String> {
    let _work = studio.begin(&app, None)?;
    let mut template = saved(&studio, id)?;
    template.layout.id = Uuid::new_v4();
    template.layout.name = format!("{} copy", template.layout.name.chars().take(75).collect::<String>());
    store(&studio, &template)
}

#[tauri::command]
pub(crate) async fn studio_template_file(
    id: Option<Uuid>, window: WebviewWindow, studio: State<'_, Studio>, app: State<'_, AppState>,
) -> Result<bool, String> {
    let _work = studio.begin(&app, None)?;
    let picker = window.dialog().file().set_parent(&window)
        .add_filter("XEN production template", &["xentpl"]);
    if let Some(id) = id {
        let template = saved(&studio, id)?;
        let picker = picker.set_title("Export production template").set_file_name("Production template.xentpl");
        let Some(path) = choose(picker, true).await? else { return Ok(false) };
        let path = media::target(&path, "xentpl")?;
        let serialized = serde_json::to_vec(&template).map_err(|_| "Could not encode the template.")?;
        use sha2::{Digest, Sha256};
        let provenance = catalog::Output::independent(catalog::ArtifactKind::Template, id,
            format!("{:x}", Sha256::digest(&serialized)));
        let folder = path.parent().ok_or("Choose a template destination folder.")?;
        let mut staged = tempfile::NamedTempFile::new_in(folder).map_err(|_| "Could not stage the template.")?;
        staged.write_all(&serialized).and_then(|_| staged.as_file().sync_all())
            .map_err(|_| "Could not write the template.")?;
        let identity = FileIdentity::from_file(staged.as_file()).map_err(|_| "Could not verify the staged template.")?;
        staged.persist_noclobber(&path).map_err(|_| "Choose a new template name.")?;
        studio.catalog.record_publication(&path, None, provenance, identity);
    } else {
        let Some(path) = choose(picker.set_title("Import production template"), false).await? else { return Ok(false) };
        let template = load(&media::target(&path, "xentpl")?)?;
        store(&studio, &template)?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_round_trip_contains_settings_and_excludes_source_addresses_and_text() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("private-source.mp4");
        fs::write(&file, b"synthetic test").unwrap();
        let clip = Clip { id: Uuid::new_v4(), source_name: "private-source.mp4".into(),
            source_identity: FileIdentity::read(&file).unwrap(),
            trim: Trim { start_us: 0, end_us: 2_000_000 }, duration_us: Some(2_000_000) };
        let mut project = Project::single(clip);
        project.schema_version = 6;
        project.export_preset = ExportPreset::Square;
        project.logo = Some(logo::Logo { name: "owner-private-logo.webp".into(),
            identity: FileIdentity::read(&file).unwrap(), settings: logo::Settings::default() });
        let template = Template::capture(&project, "Café production".into(), "Reusable mix".into()).unwrap();
        let data = serde_json::to_vec(&template).unwrap();
        let text = String::from_utf8(data.clone()).unwrap();
        assert!(!text.contains("private-source") && !text.contains("private-logo") && !text.contains("sourceIdentity"));
        let path = dir.path().join("export.xentpl");
        write_json(&path, &template, false).unwrap();
        let restored = load(&path).unwrap();
        let mut initialized = restored.instantiate().unwrap();
        assert!(initialized.clips.is_empty() && initialized.logo.is_none());
        assert!(initialized.export_preset == ExportPreset::Square);
        initialized.export_preset = ExportPreset::Vertical;
        assert!(restored.instantiate().unwrap().export_preset == ExportPreset::Square);
        let json = text.strip_suffix('}').unwrap().to_owned() + ",\"privateText\":\"omit\"}";
        assert!(serde_json::from_str::<Template>(&json).is_err());
    }
}
