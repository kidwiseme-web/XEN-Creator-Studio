use super::*;
use sha2::{Digest, Sha256};

const MAX_NAMED: usize = 16;
const SNAPSHOT_LIMIT: u64 = PROJECT_LIMIT + 16 * 1024;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Checkpoint {
    id: Uuid,
    label: String,
    created_ms: u64,
    name: String,
    clips: usize,
    latest_save: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Snapshot {
    summary: Checkpoint,
    sha256: String,
    project: String,
}

pub(super) struct History {
    root: PathBuf,
    lock: Mutex<()>,
}

impl History {
    pub(super) fn new(root: &Path) -> Self {
        Self { root: root.join("studio-project-history-v1"), lock: Mutex::new(()) }
    }

    fn directory(&self, project: Uuid, create: bool) -> Result<PathBuf, String> {
        if !media::is_local(&self.root) {
            return Err("Project history requires local application storage.".into());
        }
        if create && !self.root.exists() {
            fs::create_dir(&self.root).map_err(|_| "Could not create project history storage.")?;
        }
        if self.root.exists() && !ordinary_dir(&self.root) {
            return Err("Project history storage is unavailable.".into());
        }
        let path = self.root.join(project.to_string());
        if create && !path.exists() {
            fs::create_dir(&path).map_err(|_| "Could not create this project's history.")?;
        }
        if path.exists() && !ordinary_dir(&path) {
            return Err("This project's history folder is unavailable.".into());
        }
        Ok(path)
    }

    fn names(directory: &Path) -> Result<Vec<Uuid>, String> {
        if !directory.exists() {
            return Ok(Vec::new());
        }
        let mut files = Vec::new();
        for entry in fs::read_dir(directory).map_err(|_| "Could not read project history.")?.take(128) {
            let path = entry.map_err(|_| "Could not read a history entry.")?.path();
            if path.extension().is_some_and(|ext| ext == "json") {
                if let Some(id) = path.file_stem().and_then(|name| name.to_str())
                    .and_then(|name| Uuid::parse_str(name).ok()) {
                    files.push(id);
                }
            }
        }
        if files.len() > MAX_NAMED + 1 {
            return Err("Project history exceeds its checkpoint limit.".into());
        }
        Ok(files)
    }

    pub(super) fn save(
        &self, id: Uuid, label: &str, title: &str, project: &Project, latest_save: bool,
    ) -> Result<(), String> {
        validate_project(project)?;
        let _guard = self.lock.lock().map_err(|_| "Project history is unavailable.")?;
        let at = self.directory(id, true)?;
        if !latest_save && Self::names(&at)?.iter().filter(|id| !id.is_nil()).count() >= MAX_NAMED {
            return Err("This project has reached its 16 named checkpoints.".into());
        }
        let id = if latest_save { Uuid::nil() } else { Uuid::new_v4() };
        let path = at.join(format!("{id}.json"));
        let data = serde_json::to_string(&project.to_file()).map_err(|_| "Could not encode the project version.")?;
        if data.len() as u64 > PROJECT_LIMIT {
            return Err("This project is too large for a checkpoint.".into());
        }
        let sha256 = format!("{:x}", Sha256::digest(data.as_bytes()));
        if latest_save && path.exists() && read(&path, id).is_ok_and(|old| old.sha256 == sha256) {
            return Ok(());
        }
        let snapshot = Snapshot {
            summary: Checkpoint {
                id, label: label.into(), created_ms: catalog::now_ms(), name: title.into(),
                clips: project.clips.len(), latest_save,
            },
            sha256, project: data,
        };
        if serde_json::to_vec(&snapshot).map_err(|_| "Could not encode the checkpoint.")?.len() as u64 > SNAPSHOT_LIMIT {
            return Err("This checkpoint exceeds its storage limit.".into());
        }
        write_json(&path, &snapshot, latest_save && path.exists())
    }
}

fn read(path: &Path, id: Uuid) -> Result<Snapshot, String> {
    let path = media::local_file(path)?;
    let file = File::open(path).map_err(|_| "Could not read the saved checkpoint.")?;
    let mut bytes = Vec::new();
    file.take(SNAPSHOT_LIMIT + 1).read_to_end(&mut bytes)
        .map_err(|_| "Could not read the saved checkpoint.")?;
    if bytes.len() as u64 > SNAPSHOT_LIMIT {
        return Err("The checkpoint exceeds its storage limit.".into());
    }
    let record: Snapshot = serde_json::from_slice(&bytes).map_err(|_| "The checkpoint is invalid.")?;
    if record.summary.id != id || record.summary.latest_save != id.is_nil()
        || record.sha256 != format!("{:x}", Sha256::digest(record.project.as_bytes())) {
        return Err("The checkpoint could not be verified.".into());
    }
    Ok(record)
}

#[tauri::command]
pub(crate) fn studio_history_list(id: Uuid, studio: State<'_, Studio>) -> Result<Vec<Checkpoint>, String> {
    studio.catalog.resolve(id)?;
    let dir = studio.history.directory(id, false)?;
    let mut items = History::names(&dir)?.into_iter()
        .map(|version| read(&dir.join(format!("{version}.json")), version).map(|item| item.summary))
        .collect::<Result<Vec<_>, _>>()?;
    items.sort_by_key(|entry| std::cmp::Reverse(entry.created_ms));
    Ok(items)
}

#[tauri::command]
pub(crate) fn studio_history_checkpoint(
    id: Uuid, label: String, app: State<'_, AppState>, studio: State<'_, Studio>,
) -> Result<(), String> {
    let _work = studio.begin(&app, None)?;
    let label = label.trim();
    if label.is_empty() || label.chars().count() > 80 || label.chars().any(char::is_control) {
        return Err("Enter a checkpoint name of up to 80 characters.".into());
    }
    let (path, identity) = studio.catalog.resolve(id)?;
    let (path, _, project) = selected_project(&path, Some(&identity))?;
    studio.history.save(id, label, &catalog::name(&path), &project, false)
}

#[tauri::command]
pub(crate) async fn studio_history_restore(
    id: Uuid, version: Uuid, window: WebviewWindow, app: State<'_, AppState>, studio: State<'_, Studio>,
) -> Result<Option<bool>, String> {
    let _work = studio.begin(&app, None)?;
    studio.catalog.resolve(id)?;
    let path = studio.history.directory(id, false)?.join(format!("{version}.json"));
    let snapshot = read(&path, version)?;
    let project = sequence::parse_project(snapshot.project.as_bytes())?;
    let picker = window.dialog().file().set_parent(&window)
        .set_title("Restore project as a new copy").set_file_name("Restored project.xenproj")
        .add_filter("XEN project", &["xenproj"]);
    let Some(destination) = choose(picker, true).await? else {
        return Ok(None);
    };
    let destination = media::target(&destination, "xenproj")?;
    let identity = commit_project(&destination, &project, None)?;
    Ok(Some(studio.catalog.project(&destination, &identity, &project, true, None).is_ok()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_keeps_named_version_and_detects_corruption() {
        let folder = tempfile::tempdir().unwrap();
        let history = History::new(folder.path());
        let id = Uuid::new_v4();
        let mut project = templates::instantiate(templates::TemplateId::QuickShort);
        history.save(id, "Last verified save", "Original", &project, true).unwrap();
        history.save(id, "Before edit", "Original", &project, false).unwrap();
        project.export_preset = ExportPreset::Square;
        history.save(id, "Last verified save", "Original", &project, true).unwrap();
        let directory = history.directory(id, false).unwrap();
        let versions = History::names(&directory).unwrap();
        assert_eq!(versions.len(), 2);
        let named = versions.into_iter().find(|id| !id.is_nil()).unwrap();
        let path = directory.join(format!("{named}.json"));
        let saved = read(&path, named).unwrap();
        assert!(sequence::parse_project(saved.project.as_bytes()).unwrap().export_preset == ExportPreset::Vertical);
        let latest = read(&directory.join(format!("{}.json", Uuid::nil())), Uuid::nil()).unwrap();
        assert!(sequence::parse_project(latest.project.as_bytes()).unwrap() == project);
        let mut broken = saved;
        broken.project.push(' ');
        write_json(&path, &broken, true).unwrap();
        assert!(read(&path, named).is_err());
    }
}
