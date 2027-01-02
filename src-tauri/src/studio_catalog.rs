use super::*;
use sha2::{Digest, Sha256};
use tauri_plugin_opener::OpenerExt;

const MAX_ENTRIES: usize = 512;
const MAX_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Entry {
    id: Uuid,
    path: PathBuf,
    identity: FileIdentity,
    name: String,
    description: String,
    favorite: bool,
    created_ms: u64,
    opened_ms: u64,
    modified_ms: u64,
    schema: u32,
    duration_us: i64,
    clips: usize,
    revision: String,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum ArtifactKind {
    #[default]
    Video,
    Narration,
    Captions,
    CaptionsVtt,
    Package,
    Template,
}

impl ArtifactKind {
    fn extension(self) -> &'static str {
        match self {
            Self::Video => "mp4",
            Self::Narration => "wav",
            Self::Captions => "srt",
            Self::CaptionsVtt => "vtt",
            Self::Package => "xenpack",
            Self::Template => "xentpl",
        }
    }

    fn can_open(self) -> bool {
        matches!(self, Self::Video | Self::Narration | Self::Captions | Self::CaptionsVtt)
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct DependencySummary {
    video: usize,
    audio: usize,
    graphics: usize,
}

pub(super) struct Output {
    pub kind: ArtifactKind,
    pub source_id: Option<Uuid>,
    pub dependencies: DependencySummary,
    pub revision: String,
    pub preset: ExportPreset,
}

impl Output {
    pub(super) fn for_project(project: &Project, kind: ArtifactKind) -> Result<Self, String> {
        let dependencies = DependencySummary {
            video: project.clips.len(),
            audio: project.audio.as_ref().map_or(0, |mix| mix.clips.len()),
            graphics: [&project.intro, &project.outro].into_iter().flatten().count()
                + usize::from(project.logo.is_some()),
        };
        Ok(Self { kind, source_id: None, dependencies,
            revision: revision(project)?, preset: project.export_preset })
    }

    pub(super) fn independent(kind: ArtifactKind, source_id: Uuid, revision: String) -> Self {
        Self { kind, source_id: Some(source_id), revision,
            dependencies: DependencySummary::default(), preset: ExportPreset::default() }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Artifact {
    #[serde(default)]
    kind: ArtifactKind,
    #[serde(default)]
    source_id: Option<Uuid>,
    #[serde(default)]
    dependencies: DependencySummary,
    id: Uuid,
    project_id: Option<Uuid>,
    revision: String,
    path: PathBuf,
    identity: FileIdentity,
    name: String,
    created_ms: u64,
    bytes: u64,
    preset: ExportPreset,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Records {
    projects: Vec<Entry>,
    artifacts: Vec<Artifact>,
}

pub(super) struct Catalog {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Catalog {
    pub(super) fn new(root: &Path) -> Self {
        Self { path: root.join("studio-catalog-v1.json"), lock: Mutex::new(()) }
    }

    fn read(&self) -> Result<Records, String> {
        if !self.path.exists() {
            return Ok(Records::default());
        }
        let path = media::local_file(&self.path)?;
        let file = File::open(path).map_err(|_| "Could not read the Production catalog.")?;
        let mut bytes = Vec::new();
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Could not read the Production catalog.")?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("The Production catalog exceeds its storage limit.".into());
        }
        let records: Records = serde_json::from_slice(&bytes)
            .map_err(|_| "The Production catalog could not be validated.")?;
        if records.projects.len() > MAX_ENTRIES || records.artifacts.len() > MAX_ENTRIES {
            return Err("The Production catalog exceeds its entry limit.".into());
        }
        Ok(records)
    }

    fn update<T>(&self, edit: impl FnOnce(&mut Records) -> Result<T, String>) -> Result<T, String> {
        let _guard = self.lock.lock().map_err(|_| "The Production catalog is unavailable.")?;
        let mut records = self.read()?;
        let result = edit(&mut records)?;
        if serde_json::to_vec(&records).map_err(|_| "Could not encode the Production catalog.")?.len() as u64 > MAX_BYTES {
            return Err("The Production catalog exceeds its storage limit.".into());
        }
        write_json(&self.path, &records, self.path.exists())?;
        Ok(result)
    }

    pub(super) fn project(
        &self, path: &Path, identity: &FileIdentity, project: &Project,
        changed: bool, expected: Option<&FileIdentity>,
    ) -> Result<Uuid, String> {
        let now = now_ms();
        let revision = revision(project)?;
        self.update(|records| {
            let existing = records.projects.iter_mut().find(|entry| entry.path == path);
            if let Some(entry) = existing {
                // A native Open of a different file at a reused location starts a new identity.
                if entry.identity != *identity && expected != Some(&entry.identity) {
                    entry.id = Uuid::new_v4();
                    entry.name = name(path);
                    entry.description.clear();
                    entry.favorite = false;
                    entry.created_ms = now;
                    entry.modified_ms = now;
                }
                entry.identity = identity.clone();
                entry.opened_ms = now;
                if changed || entry.revision != revision {
                    entry.modified_ms = now;
                }
                entry.revision = revision;
                entry.duration_us = duration(project);
                entry.clips = project.clips.len();
                entry.schema = project.schema_version;
                Ok(entry.id)
            } else {
                if records.projects.len() >= MAX_ENTRIES {
                    return Err("The Projects catalog is full. Remove a catalog entry to add another.".into());
                }
                let id = Uuid::new_v4();
                records.projects.push(Entry {
                    id, path: path.into(), identity: identity.clone(),
                    name: name(path), description: String::new(), favorite: false,
                    created_ms: now, opened_ms: now, modified_ms: now,
                    schema: project.schema_version, duration_us: duration(project),
                    clips: project.clips.len(), revision,
                });
                Ok(id)
            }
        })
    }

    #[cfg(test)]
    pub(super) fn artifact(
        &self, path: &Path, bytes: u64, location: Option<&Path>,
        revision: String, preset: ExportPreset, identity: FileIdentity,
    ) -> Result<(), String> {
        if bytes != identity.bytes() { return Err("The published file size changed.".into()); }
        self.register(path, location, Output {
            kind: ArtifactKind::Video, source_id: None, dependencies: DependencySummary::default(), revision, preset,
        }, identity)
    }

    pub(super) fn register(
        &self, path: &Path, location: Option<&Path>, output: Output, identity: FileIdentity,
    ) -> Result<(), String> {
        let path = media::target(path, output.kind.extension())?;
        if FileIdentity::read(&path).ok().as_ref() != Some(&identity) {
            return Err("The published file no longer matches its verified identity.".into());
        }
        self.update(|records| {
            if records.artifacts.iter().any(|row| row.path == path && row.identity == identity) {
                return Ok(());
            }
            if records.artifacts.len() >= MAX_ENTRIES {
                return Err("The Artifacts catalog is full. Remove a catalog entry to add another.".into());
            }
            let project_id = records.projects.iter()
                .find(|project| Some(project.path.as_path()) == location)
                .map(|project| project.id);
            records.artifacts.push(Artifact {
                id: Uuid::new_v4(), project_id, revision: output.revision, path: path.clone(),
                kind: output.kind, source_id: output.source_id, dependencies: output.dependencies,
                bytes: identity.bytes(), identity, name: name(&path), created_ms: now_ms(), preset: output.preset,
            });
            Ok(())
        })
    }

    pub(super) fn record_publication(
        &self, path: &Path, location: Option<&Path>, output: Output, identity: FileIdentity,
    ) -> bool {
        let start = std::time::Instant::now();
        let saved = self.register(path, location, output, identity).is_ok();
        guardian::observe_data(DataOperation::Artifact, start,
            if saved { Outcome::Completed } else { Outcome::StorageFailed });
        saved
    }

    pub(super) fn resolve(&self, id: Uuid) -> Result<(PathBuf, FileIdentity), String> {
        let entry = self.read()?.projects.into_iter().find(|entry| entry.id == id)
            .ok_or("The project is no longer in the catalog.")?;
        Ok((entry.path, entry.identity))
    }
}

pub(super) fn name(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

pub(super) fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default().as_millis() as u64
}

fn duration(project: &Project) -> i64 {
    project.clips.iter().map(|clip| clip.trim.end_us - clip.trim.start_us).sum::<i64>()
        + [&project.intro, &project.outro].into_iter().flatten()
            .map(|card| i64::from(card.duration_ms) * 1000).sum::<i64>()
}

pub(super) fn revision(project: &Project) -> Result<String, String> {
    // Legacy files do not persist an internal clip ID until upgraded.
    let bytes = serde_json::to_vec(&project.to_file()).map_err(|_| "Could not identify the project revision.")?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn integrity(path: &Path, identity: &FileIdentity) -> &'static str {
    if !media::is_local(path) || !path.exists() {
        "Unavailable"
    } else if media::local_file(path).is_ok() && FileIdentity::read(path).ok().as_ref() == Some(identity) {
        "Verified identity"
    } else {
        "Changed or inaccessible"
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectRow {
    id: Uuid,
    path: PathBuf,
    name: String,
    description: String,
    favorite: bool,
    created_ms: u64,
    opened_ms: u64,
    modified_ms: u64,
    schema: u32,
    duration_us: i64,
    clips: usize,
    integrity: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArtifactRow {
    id: Uuid,
    kind: ArtifactKind,
    source_id: Option<Uuid>,
    dependencies: DependencySummary,
    path: PathBuf,
    name: String,
    created_ms: u64,
    bytes: u64,
    preset: ExportPreset,
    project_name: Option<String>,
    integrity: &'static str,
    earlier_revision: bool,
}

#[derive(Serialize)]
pub(crate) struct CatalogView {
    projects: Vec<ProjectRow>,
    artifacts: Vec<ArtifactRow>,
}

fn list(catalog: &Catalog) -> Result<CatalogView, String> {
    let records = catalog.read()?;
    let artifacts = records.artifacts.into_iter().map(|row| {
        let project = records.projects.iter().find(|entry| Some(entry.id) == row.project_id);
        ArtifactRow {
            id: row.id, integrity: integrity(&row.path, &row.identity), path: row.path, name: row.name,
            created_ms: row.created_ms, bytes: row.bytes, preset: row.preset,
            kind: row.kind, source_id: row.source_id, dependencies: row.dependencies,
            project_name: project.map(|project| project.name.clone()),
            earlier_revision: project.is_some_and(|project| row.revision != project.revision),
        }
    }).collect();
    let projects = records.projects.into_iter().map(|row| ProjectRow {
        id: row.id, integrity: integrity(&row.path, &row.identity), path: row.path, name: row.name,
        description: row.description, favorite: row.favorite, created_ms: row.created_ms,
        opened_ms: row.opened_ms, modified_ms: row.modified_ms, schema: row.schema,
        duration_us: row.duration_us, clips: row.clips,
    }).collect();
    Ok(CatalogView { projects, artifacts })
}

#[tauri::command]
pub(crate) async fn studio_catalog(studio: State<'_, Studio>) -> Result<CatalogView, String> {
    let catalog = Arc::clone(&studio.catalog);
    tauri::async_runtime::spawn_blocking(move || list(&catalog))
        .await.map_err(|_| "The catalog worker stopped.")?
}

#[tauri::command]
pub(crate) fn studio_catalog_edit(
    studio: State<'_, Studio>, id: Uuid, name: String, description: String, favorite: bool,
) -> Result<(), String> {
    let name = name.trim();
    if !safe_name(name) || description.chars().count() > 500 || description.chars().any(char::is_control) {
        return Err("Enter a valid display name and a description of up to 500 characters.".into());
    }
    studio.catalog.update(|records| {
        let entry = records.projects.iter_mut().find(|entry| entry.id == id)
            .ok_or("The project is no longer in the catalog.")?;
        entry.name = name.into();
        entry.description = description;
        entry.favorite = favorite;
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn studio_catalog_forget(studio: State<'_, Studio>, id: Uuid, artifact: bool) -> Result<(), String> {
    studio.catalog.update(|records| {
        if artifact {
            records.artifacts.retain(|row| row.id != id);
        } else {
            records.projects.retain(|row| row.id != id);
        }
        Ok(())
    })
}

#[tauri::command]
pub(crate) fn studio_artifact_show(
    studio: State<'_, Studio>, app: AppHandle, id: Uuid, reveal: bool,
) -> Result<(), String> {
    let artifact = studio.catalog.read()?.artifacts.into_iter().find(|row| row.id == id)
        .ok_or("The artifact is no longer in the catalog.")?;
    if !reveal && !artifact.kind.can_open() {
        return Err("Locate this file and import it through the corresponding XEN workspace.".into());
    }
    let path = media::target(&artifact.path, artifact.kind.extension())?;
    let path = media::local_file(&path)?;
    if FileIdentity::read(&path).ok().as_ref() != Some(&artifact.identity) {
        return Err("The published file changed. Open the location separately to review it.".into());
    }
    if reveal {
        app.opener().reveal_item_in_dir(path)
    } else {
        app.opener().open_path(path.to_string_lossy(), None::<&str>)
    }.map_err(|_| "Windows could not open the artifact.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_keeps_distinct_copies_and_flags_old_revisions() {
        let directory = tempfile::tempdir().unwrap();
        let catalog = Catalog::new(directory.path());
        assert!(list(&catalog).unwrap().projects.is_empty());
        let path = directory.path().join("Café カット.xenproj");
        let mut project = templates::instantiate(templates::TemplateId::QuickShort);
        let identity = commit_project(&path, &project, None).unwrap();
        let id = catalog.project(&path, &identity, &project, true, None).unwrap();
        let copy = directory.path().join("Copy.xenproj");
        let copy_identity = commit_project(&copy, &project, None).unwrap();
        let copy_id = catalog.project(&copy, &copy_identity, &project, true, None).unwrap();
        assert_ne!(id, copy_id);
        assert_eq!(list(&catalog).unwrap().projects[0].name, "Café カット");
        let output = directory.path().join("published.mp4");
        // Run this registration test downstream of the same success boundary as the renderer.
        fs::write(&output, b"verified test receipt").unwrap();
        for _ in 0..2 {
            catalog.artifact(&output, 21, Some(&path), revision(&project).unwrap(), project.export_preset, FileIdentity::read(&output).unwrap()).unwrap();
        }
        assert_eq!(list(&catalog).unwrap().artifacts.len(), 1);
        assert!(!list(&catalog).unwrap().artifacts[0].earlier_revision);
        project.export_preset = ExportPreset::Square;
        let new_identity = commit_project(&path, &project, Some(&identity)).unwrap();
        assert_eq!(catalog.project(&path, &new_identity, &project, true, Some(&identity)).unwrap(), id);
        assert!(list(&catalog).unwrap().artifacts[0].earlier_revision);
        assert!(read_project(&copy).unwrap().export_preset == ExportPreset::Vertical);
        fs::remove_file(output).unwrap();
        assert_eq!(list(&catalog).unwrap().artifacts[0].integrity, "Unavailable");
    }

    #[cfg(feature = "studio-appcontainer")]
    #[test]
    #[ignore = "Requires authorized synthetic video and local pinned media tools"]
    fn catalog_duplicate_edit_reopen_and_export_both() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let _broker = worker::enable_in_fixture(root).expect("isolated worker");
        let tools = crate::engine::Tools::detect().unwrap();
        let source = root.join("Source.mkv");
        fs::copy(std::env::var_os("XEN_STUDIO_TEST_INPUT").expect("synthetic source"), &source).unwrap();
        let original_bytes = fs::read(&source).unwrap();
        let cancel = AtomicBool::new(false);
        let asset = Arc::new(media::inspect(&source, None, root, &cancel).unwrap());
        let catalog = Catalog::new(root);
        let original = root.join("Original.xenproj");
        let duplicate = root.join("Duplicate.xenproj");
        let mut edited = Project::single(Clip::from_asset(&asset));
        edited.clips[0].trim = asset.snap(Trim {start_us:0,end_us:2_000_000}).unwrap();
        let ident = commit_project(&original, &edited, None).unwrap();
        let original_id = catalog.project(&original, &ident, &edited, true, None).unwrap();
        let dup_ident = commit_project(&duplicate, &edited, None).unwrap();
        let dup_id = catalog.project(&duplicate, &dup_ident, &edited, true, None).unwrap();
        assert_ne!(dup_id, original_id);

        edited.clips[0].trim = asset.snap(Trim {start_us:0,end_us:1_000_000}).unwrap();
        let new_identity = commit_project(&duplicate, &edited, Some(&dup_ident)).unwrap();
        assert_eq!(catalog.project(&duplicate, &new_identity, &edited, true, Some(&dup_ident)).unwrap(), dup_id);
        for (label, project_path, seconds, project_id) in [
            ("Original", original, 2, original_id), ("Duplicate", duplicate, 1, dup_id),
        ] {
            let project = read_project(&project_path).unwrap();
            let clip = &project.clips[0];
            assert!(clip.matches(&asset));
            let path = root.join(format!("{label}.mp4"));
            let mut verified = None;
            let bytes = export_staged(&path, &root.join("export-recovery.json"), &cancel, |staged, remember| {
                media::export_composition(
                    &asset, clip.trim, &path, staged, &cancel, Some(&Composition::default()),
                    &mut |identity: FileIdentity| {
                        remember(identity.clone())?;
                        verified = Some(identity);
                        Ok(())
                    },
                    |_, _| {},
                )
            }).unwrap();
            catalog.artifact(&path, bytes, Some(&project_path), revision(&project).unwrap(),
                project.export_preset, verified.unwrap()).unwrap();
            let probe = std::process::Command::new(tools.ffprobe_path())
                .args(["-v","error","-show_entries","format=duration","-of","csv=p=0"])
                .arg(&path).output().unwrap();
            assert!(probe.status.success());
            let length: f64 = std::str::from_utf8(&probe.stdout).unwrap().trim().parse().unwrap();
            assert!((length - f64::from(seconds)).abs() < 0.08);
            assert!(catalog.read().unwrap().artifacts.into_iter().any(|artifact| {
                artifact.project_id == Some(project_id) && artifact.path == path
            }));
            println!("{label}: {length:.3} s, {bytes} verified bytes");
        }
        assert_eq!(fs::read(&source).unwrap(), original_bytes);
        assert!(list(&catalog).unwrap().artifacts.iter().all(|artifact| {
            artifact.integrity == "Verified identity" && !artifact.earlier_revision
        }));
    }
}
