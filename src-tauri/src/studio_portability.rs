use super::*;
use sha2::{Digest, Sha256};

const MAGIC: &[u8; 8] = b"XENPKG01";
const MAX_MANIFEST: usize = 512 * 1024;
const MAX_ASSET: u64 = 512 * 1024 * 1024;
const MAX_TOTAL: u64 = 2 * 1024 * 1024 * 1024;
const COPY_BUFFER: usize = 128 * 1024;
const RESERVE: u64 = 64 * 1024 * 1024;

const MAX_DEPENDENCIES: usize = MAX_CLIPS + 12 + 3;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Kind {
    #[default]
    Video,
    Audio,
    Graphic,
}

impl Kind {
    fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Video => media::EXTENSIONS,
            Self::Audio => audio::EXTENSIONS,
            Self::Graphic => IMAGE_EXTENSIONS,
        }
    }

    fn limit(self) -> u64 {
        match self {
            Self::Graphic => 20 * 1024 * 1024,
            Self::Video | Self::Audio => MAX_ASSET,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Manifest {
    version: u32,
    #[serde(default)]
    package_id: Option<Uuid>,
    #[serde(default)]
    created_ms: Option<u64>,
    project: String,
    clips: Vec<usize>,
    #[serde(default)]
    audio: Vec<usize>,
    #[serde(default)]
    graphics: [Option<usize>; 3],
    assets: Vec<PackedAsset>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PackedAsset {
    #[serde(default)]
    kind: Kind,
    extension: String,
    bytes: u64,
    sha256: String,
}

fn fail() -> String {
    "The package manifest or media content could not be validated.".into()
}

impl Manifest {
    fn validate(&self) -> Result<(Project, u64), String> {
        let project = sequence::parse_project(self.project.as_bytes())?;
        let graphics = [project.intro.is_some(), project.outro.is_some(), project.logo.is_some()];
        let legacy = self.version == 1 && self.audio.is_empty()
            && self.graphics.iter().all(Option::is_none)
            && self.package_id.is_none() && self.created_ms.is_none();
        let current = self.version == 2 && self.package_id.is_some_and(|id| !id.is_nil())
            && self.created_ms.is_some_and(|time| time > 0);
        if !(legacy || current) || project.clips.is_empty()
            || self.assets.is_empty() || self.assets.len() > MAX_DEPENDENCIES
            || self.clips.len() != project.clips.len()
            || self.audio.len() != project.audio.as_ref().map_or(0, |mix| mix.clips.len())
            || self.graphics.iter().zip(graphics).any(|(index, required)| index.is_some() != required) {
            return Err(fail());
        }

        let mut referenced = vec![false; self.assets.len()];
        for (expected, index) in self.clips.iter().map(|index| (Kind::Video, *index))
            .chain(self.audio.iter().map(|index| (Kind::Audio, *index)))
            .chain(self.graphics.iter().flatten().map(|index| (Kind::Graphic, *index))) {
            if self.assets.get(index).is_none_or(|asset| asset.kind != expected) {
                return Err(fail());
            }
            referenced[index] = true;
        }

        let mut total = 0;
        for (asset, referenced) in self.assets.iter().zip(referenced) {
            if !referenced || !asset.kind.extensions().contains(&asset.extension.as_str())
                || !(1..=asset.kind.limit()).contains(&asset.bytes)
                || asset.sha256.len() != 64
                || !asset.sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err(fail());
            }
            total += asset.bytes;
            if total > MAX_TOTAL {
                return Err(fail());
            }
        }
        Ok((project, total))
    }
}

#[derive(Clone)]
struct Source {
    path: PathBuf,
    identity: FileIdentity,
    kind: Kind,
}

impl Source {
    fn new(path: &Path, identity: &FileIdentity, kind: Kind) -> Self {
        Self { path: path.into(), identity: identity.clone(), kind }
    }
}

struct Plan {
    sources: Vec<Source>,
    clips: Vec<usize>,
    audio: Vec<usize>,
    graphics: [Option<usize>; 3],
    bytes: u64,
}

impl Plan {
    fn new() -> Self {
        Self { sources: Vec::new(), clips: Vec::new(), audio: Vec::new(), graphics: [None; 3], bytes: 0 }
    }

    fn add(&mut self, source: Source) -> Result<usize, String> {
        if let Some(index) = self.sources.iter().position(|known| {
            known.identity == source.identity && known.kind == source.kind
        }) {
            return Ok(index);
        }
        let bytes = source.identity.bytes();
        if !(1..=source.kind.limit()).contains(&bytes) || self.bytes + bytes > MAX_TOTAL {
            return Err("Package dependencies exceed the supported file or 2 GiB total limit.".into());
        }
        self.bytes += bytes;
        let index = self.sources.len();
        self.sources.push(source);
        Ok(index)
    }

    fn discover(session: &Session) -> Result<Self, String> {
        let project = session.project.as_ref().ok_or("Open a project before packaging it.")?;
        if project.clips.is_empty() {
            return Err("Add a source video before packaging this project.".into());
        }
        let mut plan = Self::new();
        for clip in &project.clips {
            let asset = session.asset_for(clip).ok_or("Relink every source video before packaging.")?;
            let index = plan.add(Source::new(&asset.path, &asset.identity, Kind::Video))?;
            plan.clips.push(index);
        }
        for clip in project.audio.iter().flat_map(|mix| &mix.clips) {
            let asset = session.audio_assets.iter().find(|asset| asset.source == clip.source)
                .ok_or("Relink all narration, music and sound effect sources before packaging.")?;
            let index = plan.add(Source::new(&asset.path, &asset.source.identity, Kind::Audio))?;
            plan.audio.push(index);
        }
        for (slot, card) in [&project.intro, &project.outro].into_iter().enumerate() {
            if let Some(card) = card {
                let asset = session.images[slot].as_ref().filter(|asset| asset.identity == card.identity)
                    .ok_or("Relink the intro or outro image before packaging.")?;
                plan.graphics[slot] = Some(plan.add(Source::new(&asset.path, &asset.identity, Kind::Graphic))?);
            }
        }
        if let Some(logo) = &project.logo {
            let asset = session.logo_asset(logo).ok_or("Relink the logo before packaging.")?;
            plan.graphics[2] = Some(plan.add(Source::new(&asset.path, &asset.identity, Kind::Graphic))?);
        }
        Ok(plan)
    }
}

pub(super) fn estimate(session: &Session) -> Option<u64> {
    Plan::discover(session).ok().map(|plan| plan.bytes)
}

fn transfer(
    source: &mut impl Read, mut destination: Option<&mut File>, bytes: u64, cancel: &AtomicBool,
) -> Result<String, String> {
    let mut buffer = vec![0; COPY_BUFFER];
    let mut hash = Sha256::new();
    let mut remaining = bytes;
    while remaining > 0 {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        let count = remaining.min(buffer.len() as u64) as usize;
        let chunk = &mut buffer[..count];
        source.read_exact(chunk).map_err(|_| "Could not read all of the package media.")?;
        hash.update(&*chunk);
        if let Some(file) = destination.as_deref_mut() {
            file.write_all(chunk).map_err(|_| "Could not write package media.")?;
        }
        remaining -= count as u64;
    }
    Ok(format!("{:x}", hash.finalize()))
}

fn open_verified(path: &Path, expected: Option<&FileIdentity>) -> Result<File, String> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ};
    let path = media::local_file(path)?;
    let file = fs::OpenOptions::new().read(true)
        .share_mode(FILE_SHARE_READ).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path).map_err(|_| "Could not secure a read-only handle for the file.")?;
    let info = file.metadata().map_err(|_| "Could not verify the file.")?;
    if !info.is_file() || info.file_attributes() & 0x400 != 0
        || expected.is_some_and(|expected| FileIdentity::from_file(&file).ok().as_ref() != Some(expected)) {
        return Err("A source no longer matches its authorized identity.".into());
    }
    Ok(file)
}

fn prepare(project: &Project, plan: Plan, cancel: &AtomicBool)
    -> Result<(Manifest, Vec<File>), String> {
    let mut files = Vec::with_capacity(plan.sources.len());
    let mut entries = Vec::with_capacity(plan.sources.len());
    for source in plan.sources {
        let extension = source.path.extension().and_then(|name| name.to_str())
            .map(str::to_ascii_lowercase).ok_or_else(fail)?;
        if !source.kind.extensions().contains(&extension.as_str()) {
            return Err(fail());
        }
        let mut file = open_verified(&source.path, Some(&source.identity))?;
        let bytes = source.identity.bytes();
        let sha256 = transfer(&mut file, None, bytes, cancel)?;
        file.rewind().map_err(|_| "Could not reread verified package media.")?;
        files.push(file);
        entries.push(PackedAsset { kind: source.kind, extension, bytes, sha256 });
    }
    let project = serde_json::to_string(&project.to_file()).map_err(|_| "Could not encode the project.")?;
    let manifest = Manifest {
        version: 2, package_id: Some(Uuid::new_v4()), created_ms: Some(catalog::now_ms()),
        project, clips: plan.clips, audio: plan.audio, graphics: plan.graphics, assets: entries,
    };
    manifest.validate()?;
    Ok((manifest, files))
}

fn publish(
    path: &Path, manifest: &Manifest, mut sources: Vec<File>, cancel: &AtomicBool,
) -> Result<FileIdentity, String> {
    let (_, total) = manifest.validate()?;
    if manifest.assets.len() != sources.len() {
        return Err(fail());
    }
    let bytes = serde_json::to_vec(manifest).map_err(|_| "Could not encode the package.")?;
    if bytes.len() > MAX_MANIFEST {
        return Err(fail());
    }
    let parent = path.parent().ok_or("Choose an existing destination folder.")?;
    media::free_space(parent, total + bytes.len() as u64 + RESERVE)?;
    let mut staged = tempfile::Builder::new().prefix(".xen-pack-").tempfile_in(parent)
        .map_err(|_| "Could not stage the project package.")?;
    staged.write_all(MAGIC)
        .and_then(|_| staged.write_all(&(bytes.len() as u32).to_le_bytes()))
        .and_then(|_| staged.write_all(&bytes))
        .map_err(|_| "Could not write the project package header.")?;
    for (file, entry) in sources.iter_mut().zip(&manifest.assets) {
        if transfer(file, Some(staged.as_file_mut()), entry.bytes, cancel)? != entry.sha256 {
            return Err("Source content changed during package creation.".into());
        }
    }
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    staged.as_file().sync_all().map_err(|_| "Could not verify the staged write.")?;
    let identity = FileIdentity::from_file(staged.as_file()).map_err(|_| "Could not verify the staged package identity.")?;
    staged.persist_noclobber(path).map_err(|_| "Could not publish the package without overwriting a file.")?;
    Ok(identity)
}

fn header(file: &mut File) -> Result<(Manifest, Project, u64), String> {
    let bytes = file.metadata().map_err(|_| "Could not identify package size.")?.len();
    if !(12..=MAX_TOTAL + MAX_MANIFEST as u64 + 12).contains(&bytes) {
        return Err(fail());
    }
    let mut header = [0; 12];
    file.read_exact(&mut header).map_err(|_| fail())?;
    let size = u32::from_le_bytes(header[8..].try_into().expect("four header bytes")) as usize;
    if &header[..8] != MAGIC || !(1..=MAX_MANIFEST).contains(&size) {
        return Err(fail());
    }
    let mut manifest = vec![0; size];
    file.read_exact(&mut manifest).map_err(|_| fail())?;
    let manifest: Manifest = serde_json::from_slice(&manifest).map_err(|_| fail())?;
    let (project, total) = manifest.validate()?;
    if bytes != 12 + size as u64 + total {
        return Err(fail());
    }
    Ok((manifest, project, total))
}

fn recover_staging(root: &Path) {
    let Ok(entries) = fs::read_dir(root) else { return };
    for entry in entries.take(512).flatten() {
        let path = entry.path();
        if !is_stage_name(&entry.file_name().to_string_lossy(), ".xen-import-") || !ordinary_dir(&path) {
            continue;
        }
        let Ok(files) = fs::read_dir(&path) else { continue };
        let files = files.take(MAX_DEPENDENCIES + 4).collect::<std::io::Result<Vec<_>>>();
        let Ok(files) = files else { continue };
        if files.len() > MAX_DEPENDENCIES + 3 || !files.iter().all(|entry| {
            let file = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let known = name == "Imported project.xenproj" || name == RECEIPT || is_stage_name(&name, ".xen-save-")
                || (name.starts_with("source-") && name.get(7..9).is_some_and(|id| id.bytes().all(|ch| ch.is_ascii_digit()))
                    && name.get(9..10) == Some(".")
                    && file.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| [Kind::Video, Kind::Audio, Kind::Graphic].iter().any(|kind| kind.extensions().contains(&ext))));
            known && fs::symlink_metadata(&file).is_ok_and(|info| info.is_file() && info.file_attributes() & 0x400 == 0)
        }) { continue; }
        for entry in files { let _ = fs::remove_file(entry.path()); }
        let _ = fs::remove_dir(path);
    }
}

fn unpack(
    file: &mut File, root: &Path, cache: &Path, cancel: &AtomicBool,
) -> Result<(PathBuf, FileIdentity, Project), String> {
    let start = std::time::Instant::now();
    let (manifest, mut project, total) = match header(file) {
        Ok(header) => header,
        Err(error) => {
            guardian::observe_data(DataOperation::Portable, start, Outcome::ValidationFailed);
            return Err(error);
        }
    };
    if !media::is_local(root) {
        return Err("Package import requires local application storage.".into());
    }
    if !root.exists() {
        fs::create_dir(root).map_err(|_| "Could not create package import storage.")?;
    }
    if !ordinary_dir(root) {
        return Err("Package import storage is unavailable.".into());
    }
    recover_staging(root);
    media::free_space(root, total + RESERVE)?;
    let stage = tempfile::Builder::new().prefix(".xen-import-").tempdir_in(root)
        .map_err(|_| "Could not stage the package import.")?;
    let captions_current = project.captions.as_ref().is_some_and(|track| track.current(&project));
    let mut bindings = Vec::with_capacity(manifest.assets.len());
    for (index, entry) in manifest.assets.iter().enumerate() {
        let name = format!("source-{:02}.{}", index + 1, entry.extension);
        let path = stage.path().join(&name);
        let mut out = fs::OpenOptions::new().write(true).create_new(true).open(&path)
            .map_err(|_| "Could not stage package media.")?;
        if transfer(file, Some(&mut out), entry.bytes, cancel)? != entry.sha256 {
            guardian::observe_data(DataOperation::Portable, start, Outcome::ValidationFailed);
            return Err("Package media failed its SHA-256 integrity check.".into());
        }
        out.sync_all().map_err(|_| "Could not flush package media.")?;
        drop(out);
        let identity = FileIdentity::read(&path).map_err(|_| fail())?;
        bindings.push(Binding { name: name.clone(), identity, kind: entry.kind });
        match entry.kind {
            Kind::Video => {
                let asset = media::inspect_source(&path, None, cache, cancel)?;
                for (clip, _) in project.clips.iter_mut().zip(&manifest.clips).filter(|(_, mapped)| **mapped == index) {
                    clip.source_name = name.clone();
                    clip.source_identity = asset.identity.clone();
                    if !clip.matches(&asset) {
                        return Err("Package video timing differs from the project reference.".into());
                    }
                    clip.duration_us = Some(asset.media.duration_us);
                }
            }
            Kind::Audio => {
                let asset = audio::inspect(&path, cancel)?;
                let clips = &mut project.audio.as_mut().ok_or_else(fail)?.clips;
                for (clip, _) in clips.iter_mut().zip(&manifest.audio).filter(|(_, mapped)| **mapped == index) {
                    let mut expected = clip.source.clone();
                    expected.name = asset.source.name.clone();
                    expected.identity = asset.source.identity.clone();
                    if expected != asset.source {
                        return Err("Package audio properties differ from the project reference.".into());
                    }
                    clip.source = asset.source.clone();
                }
            }
            Kind::Graphic => {
                let image = media::composition::load_image(&path, None, cache, cancel)?;
                for (slot, card) in [&mut project.intro, &mut project.outro].into_iter().enumerate() {
                    if manifest.graphics[slot] == Some(index) {
                        let card = card.as_mut().ok_or_else(fail)?;
                        card.name = name.clone();
                        card.identity = image.identity.clone();
                    }
                }
                if manifest.graphics[2] == Some(index) {
                    let logo = project.logo.as_mut().ok_or_else(fail)?;
                    logo.name = name.clone();
                    logo.identity = image.identity.clone();
                }
            }
        }
    }
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    if captions_current { captions::refresh_portable_basis(&mut project)?; }
    let file_name = "Imported project.xenproj";
    let identity = commit_project(&stage.path().join(file_name), &project, None)?;
    write_json(&stage.path().join(RECEIPT), &bindings, false)?;
    let final_dir = root.join(format!("Project {}", Uuid::new_v4()));
    fs::rename(stage.path(), &final_dir).map_err(|_| "Could not publish the verified imported project.")?;
    guardian::observe_data(DataOperation::Portable, start, Outcome::Completed);
    Ok((final_dir.join(file_name), identity, project))
}

#[tauri::command]
pub(crate) async fn studio_package_export(
    operation_id: u32, window: WebviewWindow, app: State<'_, AppState>, studio: State<'_, Studio>,
) -> Result<bool, String> {
    require_sequence_worker()?;
    let work = studio.begin(&app, Some(operation_id))?;
    let (project, plan, location) = {
        let session = studio.session()?;
        let project = session.project.clone().ok_or("Open a project before packaging it.")?;
        let plan = Plan::discover(&session)?;
        (project, plan, session.location.as_ref().map(|location| location.path.clone()))
    };
    let picker = window.dialog().file().set_parent(&window).set_title("Save portable project package")
        .set_file_name("XEN project.xenpack").add_filter("XEN portable project", &["xenpack"]);
    let Some(path) = choose(picker, true).await? else { return Ok(false) };
    let path = media::target(&path, "xenpack")?;
    let cancel = Arc::clone(&work.cancel);
    let catalog = Arc::clone(&studio.catalog);
    tauri::async_runtime::spawn_blocking(move || {
        let (manifest, files) = prepare(&project, plan, &cancel)?;
        let mut provenance = catalog::Output::for_project(&project, catalog::ArtifactKind::Package)?;
        provenance.source_id = manifest.package_id;
        let identity = publish(&path, &manifest, files, &cancel)?;
        catalog.record_publication(&path, location.as_deref(), provenance, identity);
        Ok(true)
    }).await.map_err(|_| "The package export worker stopped.")?
}

const RECEIPT: &str = "package-sources.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    name: String,
    identity: FileIdentity,
    kind: Kind,
}

fn owned_receipt(root: &Path, project: &Path) -> Option<PathBuf> {
    let folder = project.parent()?;
    let id = folder.file_name()?.to_str()?.strip_prefix("Project ")?;
    Uuid::parse_str(id).ok()?;
    if folder.parent()? != root || !ordinary_dir(root) || !ordinary_dir(folder)
        || project.file_name()?.to_str()? != "Imported project.xenproj" {
        return None;
    }
    Some(folder.join(RECEIPT))
}

pub(super) async fn reopen(
    studio: &Studio, path: PathBuf, expected: Option<FileIdentity>, cancel: Arc<AtomicBool>,
) -> Result<View, String> {
    let (project_path, identity, project) = selected_project(&path, expected.as_ref())?;
    let media = if let Some(receipt) = owned_receipt(&studio.portable_root, &project_path) {
        let folder = project_path.parent().ok_or_else(fail)?.to_path_buf();
        let cache = studio.preview_cache.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let receipt = media::local_file(&receipt)?;
            let rows: Vec<Binding> = read_json(&receipt)?;
            attach_imported(&project, &folder, &cache, &cancel, &rows)
        }).await.map_err(|_| "The portable project worker stopped.")?.ok()
    } else {
        None
    };
    let mut view = open_project(studio, &project_path, Some(&identity))?;
    if let Some(assets) = media {
        let mut session = studio.session()?;
        session.assets.extend(assets.video);
        session.audio_assets = assets.audio;
        session.images = assets.images;
        session.logo_sources.extend(assets.logo);
        view = session.view();
    }
    Ok(view)
}

#[derive(Default)]
struct ImportedMedia {
    video: Vec<Arc<Asset>>,
    audio: Vec<Arc<audio::AudioAsset>>,
    images: [Option<Arc<Image>>; 2],
    logo: Option<Arc<Image>>,
}

fn attach_imported(project: &Project, folder: &Path, cache: &Path, cancel: &AtomicBool, bindings: &[Binding])
    -> Result<ImportedMedia, String> {
    if bindings.len() > MAX_DEPENDENCIES {
        return Err(fail());
    }
    let authorized = |name: &str, identity: &FileIdentity, kind: Kind| -> Result<PathBuf, String> {
        if safe_name(name) && bindings.iter().any(|binding| binding.name == name
            && binding.identity == *identity && binding.kind == kind) {
            Ok(folder.join(name))
        } else {
            Err("Relink media added after package import through the Studio picker.".into())
        }
    };
    let mut media_assets = ImportedMedia::default();
    for clip in &project.clips {
        if !media_assets.video.iter().any(|asset| clip.matches(asset)) {
            media_assets.video.push(Arc::new(media::inspect_source(
                &authorized(&clip.source_name, &clip.source_identity, Kind::Video)?, Some(&clip.source_identity), cache, cancel,
            )?));
        }
    }
    for clip in project.audio.iter().flat_map(|mix| &mix.clips) {
        if !media_assets.audio.iter().any(|asset| asset.source == clip.source) {
            let path = authorized(&clip.source.name, &clip.source.identity, Kind::Audio)?;
            let asset = audio::inspect(&path, cancel)?;
            if asset.source != clip.source {
                return Err("The imported audio identity changed.".into());
            }
            media_assets.audio.push(Arc::new(asset));
        }
    }
    for (slot, card) in [&project.intro, &project.outro].into_iter().enumerate() {
        if let Some(card) = card {
            media_assets.images[slot] = Some(Arc::new(media::composition::load_image(
                &authorized(&card.name, &card.identity, Kind::Graphic)?, Some(&card.identity), cache, cancel,
            )?));
        }
    }
    if let Some(logo) = &project.logo {
        media_assets.logo = Some(Arc::new(media::composition::load_image(
            &authorized(&logo.name, &logo.identity, Kind::Graphic)?, Some(&logo.identity), cache, cancel,
        )?));
    }
    Ok(media_assets)
}

#[tauri::command]
pub(crate) async fn studio_package_import(
    operation_id: u32, discard: bool, window: WebviewWindow, app: State<'_, AppState>, studio: State<'_, Studio>,
) -> Result<Option<View>, String> {
    require_sequence_worker()?;
    let work = studio.begin(&app, Some(operation_id))?;
    studio.session()?.can_replace(discard)?;
    let picker = window.dialog().file().set_parent(&window).set_title("Import portable XEN project")
        .add_filter("XEN portable project", &["xenpack"]);
    let Some(path) = choose(picker, false).await? else { return Ok(None) };
    let path = media::target(&path, "xenpack")?;
    let root = studio.portable_root.clone();
    let cache = studio.preview_cache.clone();
    let cancel = Arc::clone(&work.cancel);
    let transfer_cancel = Arc::clone(&cancel);
    let (path, identity, _) = tauri::async_runtime::spawn_blocking(move || {
        unpack(&mut open_verified(&path, None)?, &root, &cache, &transfer_cancel)
    }).await.map_err(|_| "The package import worker stopped.")??;
    reopen(&studio, path, Some(identity), cancel).await.map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_truncated_and_oversized_package_headers_without_unpacking() {
        let mut file = tempfile::tempfile().unwrap();
        file.write_all(MAGIC).unwrap();
        file.write_all(&((MAX_MANIFEST as u32) + 1).to_le_bytes()).unwrap();
        file.rewind().unwrap();
        assert!(header(&mut file).is_err());
        file.set_len(9).unwrap();
        file.rewind().unwrap();
        assert!(header(&mut file).is_err());
    }

    #[cfg(feature = "studio-appcontainer")]
    #[test]
    #[ignore = "Requires the local pinned Windows media tools and isolated worker fixture"]
    fn portable_package_round_trips_and_renders_with_verified_links() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let _broker = worker::enable_in_fixture(root).expect("isolated worker");
        let tools = crate::engine::Tools::detect().unwrap();
        let source = root.join("Original.mp4");
        let status = std::process::Command::new(tools.root.join("ffmpeg.exe"))
            .args(["-hide_banner", "-loglevel", "error", "-f", "lavfi", "-i",
                "color=teal:s=320x240:r=30:d=2", "-c:v", "libx264", "-pix_fmt", "yuv420p"])
            .arg(&source).status().unwrap();
        assert!(status.success());
        let original = fs::read(&source).unwrap();
        let cancel = AtomicBool::new(false);
        let asset = Arc::new(media::inspect_source(&source, None, root, &cancel).unwrap());
        let project = Project::single(Clip::from_asset(&asset));
        let mut plan = Plan::new();
        let idx = plan.add(Source::new(&asset.path, &asset.identity, Kind::Video)).unwrap();
        plan.clips.push(idx);
        let (manifest, files) = prepare(&project, plan, &cancel).unwrap();
        let package = root.join("Production.xenpack");
        let mut legacy = serde_json::to_value(&manifest).unwrap();
        let fields = legacy.as_object_mut().unwrap();
        fields.insert("version".into(), 1.into());
        for field in ["packageId", "createdMs", "audio", "graphics"] { fields.remove(field); }
        fields.get_mut("assets").unwrap().as_array_mut().unwrap()[0]
            .as_object_mut().unwrap().remove("kind");
        let description = serde_json::to_vec(&legacy).unwrap();
        let mut legacy_file = File::create(&package).unwrap();
        legacy_file.write_all(MAGIC).unwrap();
        legacy_file.write_all(&(description.len() as u32).to_le_bytes()).unwrap();
        legacy_file.write_all(&description).unwrap();
        for mut file in files { std::io::copy(&mut file, &mut legacy_file).unwrap(); }
        drop(legacy_file);
        let imports = root.join("Imports");
        fs::create_dir(&imports).unwrap();
        let interrupted = tempfile::Builder::new().prefix(".xen-import-").tempdir_in(&imports).unwrap().keep();
        fs::write(interrupted.join("source-01.mp4"), b"incomplete").unwrap();
        let mut input = open_verified(&package, None).unwrap();
        let (path, identity, loaded) = unpack(&mut input, &imports, root, &cancel).unwrap();
        assert!(!interrupted.exists());
        assert!(FileIdentity::read(&path).unwrap() == identity);
        assert_eq!(read_project(&path).unwrap().clips[0].trim, loaded.clips[0].trim);
        let copied = path.parent().unwrap().join(&loaded.clips[0].source_name);
        assert_eq!(fs::read(&copied).unwrap(), original);
        assert_eq!(fs::read(&source).unwrap(), original);
        let attached = media::inspect_source(&copied, Some(&loaded.clips[0].source_identity), root, &cancel).unwrap();
        assert!(loaded.clips[0].matches(&attached));
        let output = root.join("Reopened render.mp4");
        export_to(&attached, loaded.clips[0].trim, &Composition::default(), &output, &root.join("export.json"), &cancel, |_, _| {}).unwrap();
        let decoded = std::process::Command::new(tools.root.join("ffprobe.exe"))
            .args(["-v", "error", "-count_frames", "-select_streams", "v:0",
                "-show_entries", "stream=nb_read_frames", "-of", "csv=p=0"])
            .arg(output).output().unwrap();
        assert!(decoded.status.success());
        assert_eq!(String::from_utf8(decoded.stdout).unwrap().trim(), "60");

        input.rewind().unwrap();
        cancel.store(true, Ordering::Release);
        assert!(unpack(&mut input, &imports, root, &cancel).is_err());
        assert_eq!(fs::read_dir(&imports).unwrap().count(), 1);
    }

    #[cfg(feature = "studio-appcontainer")]
    #[test]
    #[ignore = "Requires pinned media tools and Windows AppContainer"]
    fn audiovisual_package_rebinds_audio_graphics_and_renders_the_same_frames() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let _broker = worker::enable_in_fixture(root).expect("isolated worker");
        let tools = crate::engine::Tools::detect().unwrap();
        let run = |args: &[&str], destination: &Path| {
            assert!(std::process::Command::new(tools.root.join("ffmpeg.exe"))
                .args(["-hide_banner", "-loglevel", "error"]).args(args).arg(destination)
                .status().unwrap().success());
        };
        let video = root.join("video.mp4");
        let wav = root.join("narration.wav");
        let png = root.join("branding.png");
        run(&["-f", "lavfi", "-i", "color=teal:s=320x240:r=30:d=12",
              "-c:v", "libx264", "-pix_fmt", "yuv420p"], &video);
        run(&["-f", "lavfi", "-i", "sine=frequency=450:sample_rate=48000:duration=1",
              "-c:a", "pcm_s16le"], &wav);
        run(&["-f", "lavfi", "-i", "color=orange:s=100x100", "-frames:v", "1", "-update", "1"], &png);
        let original = [&video, &wav, &png].map(|path| fs::read(path).unwrap());
        let cancel = AtomicBool::new(false);
        let source = Arc::new(media::inspect_source(&video, None, root, &cancel).unwrap());
        let voice = Arc::new(audio::inspect(&wav, &cancel).unwrap());
        let branding = Arc::new(media::composition::load_image(&png, None, root, &cancel).unwrap());
        let card = Card { name: "branding.png".into(), identity: branding.identity.clone(),
            duration_ms: 500, mode: DisplayMode::Fit };
        let mode = std::env::var("XEN_026C_PACKAGE_MATRIX").ok();
        let full = mode.is_some();
        let cases = [
            ("A", templates::TemplateId::QuickShort, 3, 10, false),
            ("B", templates::TemplateId::RapidShort, 5, 6, false),
            ("C", templates::TemplateId::OneMinuteStory, 6, 10, false),
            ("D", templates::TemplateId::CinematicProduction, 12, 10, false),
            ("E", templates::TemplateId::RapidCinematicProduction, 20, 6, false),
            ("cards", templates::TemplateId::QuickShort, 3, 10, true),
        ];
        for (label, template, count, seconds, cards) in cases {
            if full == cards || (matches!(mode.as_deref(), Some("long" | "repeat")) && !matches!(label, "D" | "E")) { continue; }
            let case = root.join(label);
            fs::create_dir(&case).unwrap();
            let repeated = mode.as_deref() == Some("repeat");
            let inputs = if matches!(label, "D" | "E") && !repeated {
                (0..count).map(|index| {
                    let path = case.join(format!("source-qa-{index:02}.mp4"));
                    fs::copy(&video, &path).unwrap();
                    Arc::new(media::inspect_source(&path, None, root, &cancel).unwrap())
                }).collect::<Vec<_>>()
            } else {
                vec![source.clone()]
            };
            let mut project = templates::instantiate(template);
            project.clips = (0..count as usize).map(|index| {
                let asset = &inputs[index % inputs.len()];
                let mut clip = Clip::from_asset(asset);
                clip.trim = asset.snap(Trim { start_us: 0, end_us: seconds * 1_000_000 }).unwrap();
                clip
            }).collect();
            if cards {
                project.clips[2].trim = source.snap(Trim { start_us: 0, end_us: 9_000_000 }).unwrap();
                project.production.as_mut().unwrap().allow_variance = true;
                project.intro = Some(card.clone());
                project.outro = Some(card.clone());
            } else {
                assert!(templates::export_allowed(&project));
            }
            project.logo = Some(logo::Logo { name: "branding.png".into(), identity: branding.identity.clone(), settings: logo::Settings::default() });
        let mix = project.audio.as_mut().unwrap();
        for (track, at) in [(audio::Track::Narration, 48_000), (audio::Track::Music, 96_000), (audio::Track::Effects, 144_000)] {
            mix.clips.push(audio::AudioClip {
                id: Uuid::new_v4(), source: voice.source.clone(),
                placement: audio::Placement { track, at, start:0, end:24_000, fade_in:0, fade_out:0, gain:70, mute:false },
            });
        }
        captions::add_finishing_fixture(&mut project);
        captions::fixture_bind_to_audio(&mut project);
        project.transitions.push(transitions::Transition { left: project.clips[0].id,
            right: project.clips[1].id, kind: transitions::Kind::DipBlack, frames: 8 });
        let mut original_session = Session {
            project: Some(project.clone()), assets: inputs.clone(),
            audio_assets: vec![voice.clone()], images: if cards { [Some(branding.clone()), Some(branding.clone())] } else { [None, None] },
            ..Session::default()
        };
        original_session.logo_sources.push_back(branding.clone());
        if cards || label == "A" {
            let saved_audio = std::mem::take(&mut original_session.audio_assets);
            assert!(Plan::discover(&original_session).is_err());
            original_session.audio_assets = saved_audio;
            let (pending, pending_sources) = prepare(&project, Plan::discover(&original_session).unwrap(), &cancel).unwrap();
            let canceled = AtomicBool::new(true);
            assert!(publish(&case.join("canceled.xenpack"), &pending, pending_sources, &canceled).is_err());
            assert_eq!(fs::read_dir(&case).unwrap().count(), 0);
        }
        let started = std::time::Instant::now();
        let plan = Plan::discover(&original_session).unwrap();
        assert_eq!(plan.sources.len(), inputs.len() + 2);
        let expected_bytes = original[0].len() * inputs.len() + original[1].len() + original[2].len();
        assert_eq!(plan.bytes, expected_bytes as u64);
        let (manifest, files) = prepare(&project, plan, &cancel).unwrap();
        let package = case.join("audiovisual.xenpack");
        publish(&package, &manifest, files, &cancel).unwrap();
        let packaged_ms = started.elapsed().as_millis();
        let imports = case.join("imports");
        let (path, identity, imported) = unpack(&mut open_verified(&package, None).unwrap(), &imports, root, &cancel).unwrap();
        assert!(FileIdentity::read(&path).unwrap() == identity);
        assert!(imported.captions.as_ref().unwrap().current(&imported));
        let receipt = owned_receipt(&imports, &path).unwrap();
        let bindings: Vec<Binding> = read_json(&receipt).unwrap();
        let attached = attach_imported(&read_project(&path).unwrap(), path.parent().unwrap(), root, &cancel, &bindings).unwrap();
        let mut imported_session = Session { project: Some(imported.clone()), assets: attached.video,
            audio_assets: attached.audio, images: attached.images, ..Session::default() };
        imported_session.logo_sources.extend(attached.logo);
        for (index, packed) in bindings.iter().enumerate() {
            let original_index = if index < inputs.len() { 0 } else { index - inputs.len() + 1 };
            assert_eq!(fs::read(path.parent().unwrap().join(&packed.name)).unwrap(), original[original_index]);
        }

        let imported_ms = started.elapsed().as_millis() - packaged_ms;
        let duration = count * seconds;
        let frames = duration * 30;
        let samples = (duration * 48_000) as usize;
        let dimensions = if project.export_preset == ExportPreset::Vertical { "1080,1920" } else { "1920,1080" };
        let mut receipts = Vec::new();
        for (phase, session) in [("before", original_session), ("after", imported_session)] {
            let sequence = session.sequence_plan().unwrap();
            if full && phase == "before" { continue; }
            let output = case.join(format!("{phase}.mp4"));
            let previous = crate::guardian::guardian_worker_snapshot().unwrap().latest_id();
            let render = std::time::Instant::now();
            export_staged(&output, &case.join("render-recovery.json"), &cancel, |stage, receipt| {
                sequence.export(&output, stage, &cancel, receipt, |_, _| {})
            }).unwrap();
            let render_ms = render.elapsed().as_millis();
            let peak_commit = crate::guardian::guardian_worker_snapshot().unwrap()
                .peak_media_commit_after(previous).expect("Windows job peak commit");
            assert!(peak_commit > 0);
            println!("{label} {phase}: render and verification {render_ms} ms; peak media job commit {peak_commit} bytes");
            let probe = std::process::Command::new(tools.root.join("ffprobe.exe"))
                .args(["-v", "error", "-count_frames", "-select_streams", "v:0",
                    "-show_entries", "stream=width,height,nb_read_frames", "-of", "csv=p=0"])
                .arg(&output).output().unwrap();
            assert!(probe.status.success());
            assert_eq!(String::from_utf8(probe.stdout).unwrap().trim(), format!("{dimensions},{frames}"));
            let audio = std::process::Command::new(tools.root.join("ffmpeg.exe"))
                .args(["-v", "error", "-xerror", "-i"]).arg(&output)
                .args(["-vn", "-ac", "1", "-ar", "48000", "-c:a", "pcm_s16le", "-f", "s16le", "-"]).output().unwrap();
            assert!(audio.status.success());
            assert_eq!(audio.stdout.len() / 2, samples);
            let digest = format!("{:x}", Sha256::digest(&audio.stdout));
            println!("{label} {phase}: {count} clips, {frames} video frames, {samples} PCM samples. Package {packaged_ms} ms, import/reopen {imported_ms} ms. Audio SHA-256 {digest}");
            receipts.push(digest);
        }
        if !full {
            assert_eq!(receipts[0], receipts[1]);
        }
        assert_eq!([&video,&wav,&png].map(|path| fs::read(path).unwrap()), original);
        }
    }
}
