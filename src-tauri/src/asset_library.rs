use crate::admin;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Component, Path, PathBuf},
};
use tauri::http::{Request, Response, StatusCode};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

const RANGE_LIMIT: u64 = 8 * 1024 * 1024;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Category {
    pub id: String,
    pub label: String,
    pub description: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Asset {
    pub id: String,
    pub title: String,
    pub category: String,
    pub kind: String,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub mime: Option<String>,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub duration_ms: Option<u64>,
    #[serde(default)]
    pub channels: Option<u32>,
    #[serde(default)]
    pub bytes: u64,
    pub sha256: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tool_target: Option<String>,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub license_url: String,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub license_note: String,
    #[serde(default)]
    pub attribution: String,
    #[serde(default)]
    pub external: bool,
    #[serde(default)]
    pub provider_id: String,
    #[serde(default)]
    pub fetched_at: u64,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Manifest {
    pub schema_version: u32,
    pub name: String,
    pub version: String,
    pub license: License,
    pub categories: Vec<Category>,
    pub counts: BTreeMap<String, u32>,
    pub total: u32,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct License {
    pub name: String,
    pub summary: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogAsset {
    #[serde(flatten)]
    asset: Asset,
    preview_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Catalog {
    name: String,
    version: String,
    license: License,
    categories: Vec<Category>,
    counts: BTreeMap<String, u32>,
    total: u32,
    assets: Vec<CatalogAsset>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavedAsset {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) path: String,
    pub(crate) bytes: u64,
    pub(crate) verified: bool,
}

fn manifest_candidates(app: &AppHandle) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(dir) = std::env::var("XEN_ASSET_LIBRARY_DIR") {
        out.push(PathBuf::from(dir).join("library-manifest.json"));
    }
    if let Ok(resource) = app.path().resource_dir() {
        out.push(resource.join("assets").join("library-manifest.json"));
        out.push(resource.join("library-manifest.json"));
        out.push(resource.join("assets").join("library").join("library-manifest.json"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join("assets").join("library-manifest.json"));
            out.push(dir.join("assets").join("resources").join("library-manifest.json"));
            out.push(dir.join("..").join("Resources").join("assets").join("library-manifest.json"));
            out.push(dir.join("..").join("Resources").join("library-manifest.json"));
        }
    }
    out.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("assets").join("library-manifest.json"));
    out
}

fn library_paths(app: &AppHandle) -> Result<(PathBuf, PathBuf), String> {
    for manifest in manifest_candidates(app) {
        if manifest.is_file() {
            let parent = manifest
                .parent()
                .ok_or("The asset library folder is invalid.")?
                .to_path_buf();
            // The manifest sits at assets/library-manifest.json and files live in assets/library/.
            // Some bundles place the manifest inside the library folder itself.
            let root = if parent.join("library").is_dir() { parent.join("library") } else { parent };
            return Ok((root, manifest));
        }
    }
    Err("The bundled asset library was not found. Reinstall the app or restore the assets folder.".into())
}

fn load_manifest(manifest_path: &Path) -> Result<Manifest, String> {
    let bytes = fs::read(manifest_path).map_err(|_| "The asset library index could not be read.".to_string())?;
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("The asset library index is too large.".into());
    }
    let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|_| "The asset library index is damaged.".to_string())?;
    if manifest.schema_version != 1 || manifest.assets.is_empty() {
        return Err("The asset library index has an unsupported format.".into());
    }
    Ok(manifest)
}

fn safe_relative(value: &str) -> Result<PathBuf, String> {
    let path = Path::new(value);
    if path.as_os_str().is_empty() || path.is_absolute() {
        return Err("The asset path is invalid.".into());
    }
    let mut clean = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(name) => clean.push(name),
            _ => return Err("The asset path is invalid.".into()),
        }
    }
    Ok(clean)
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 96
        && value.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn asset_file(root: &Path, asset: &Asset) -> Result<PathBuf, String> {
    let rel = safe_relative(asset.file.as_deref().ok_or("This library item has no downloadable file.")?)?;
    let path = root.join(rel);
    let canonical_root = dunce::canonicalize(root).map_err(|_| "The asset library folder is unavailable.".to_string())?;
    let canonical_file = dunce::canonicalize(&path).map_err(|_| "This asset file is missing from the library.".to_string())?;
    if !canonical_file.starts_with(&canonical_root) || !canonical_file.is_file() {
        return Err("This asset file is outside the library.".into());
    }
    Ok(canonical_file)
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|_| "The asset file could not be opened.".to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|_| "The asset file could not be read.".to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub(crate) fn external_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "XEN could not find its local app data folder.".to_string())?
        .join("asset-library-v1")
        .join("external");
    Ok(root)
}

pub(crate) fn external_files_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(external_root(app)?.join("files"))
}

fn external_index_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(external_root(app)?.join("index.json"))
}

fn load_external_index(app: &AppHandle) -> Vec<Asset> {
    let Ok(path) = external_index_path(app) else { return Vec::new() };
    let Ok(bytes) = fs::read(path) else { return Vec::new() };
    if bytes.len() > 16 * 1024 * 1024 {
        return Vec::new();
    }
    let mut assets: Vec<Asset> = serde_json::from_slice(&bytes).unwrap_or_default();
    for asset in &mut assets {
        asset.external = true;
        asset.category = "external".into();
    }
    assets
}

fn save_external_index(app: &AppHandle, assets: &[Asset]) -> Result<(), String> {
    let root = external_root(app)?;
    fs::create_dir_all(&root).map_err(|_| "The downloaded asset index folder could not be created. Next step: check folder access.".to_string())?;
    let path = external_index_path(app)?;
    let bytes = serde_json::to_vec_pretty(assets).map_err(|_| "The downloaded asset index could not be written.".to_string())?;
    let temp = root.join("index.json.part");
    fs::write(&temp, &bytes).map_err(|_| "The downloaded asset index could not be written. Next step: check disk space.".to_string())?;
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    fs::rename(&temp, &path).map_err(|_| "The downloaded asset index could not be saved. Next step: try again.".to_string())?;
    Ok(())
}

pub(crate) fn external_assets(app: &AppHandle) -> Result<Vec<Asset>, String> {
    Ok(load_external_index(app))
}

pub(crate) fn find_external_asset(app: &AppHandle, id: &str) -> Result<Option<Asset>, String> {
    Ok(load_external_index(app).into_iter().find(|asset| asset.id == id))
}

pub(crate) fn save_external_asset(app: &AppHandle, asset: &Asset) -> Result<(), String> {
    if !valid_id(&asset.id) || asset.kind == "tool" {
        return Err("The downloaded asset id is invalid.".into());
    }
    let mut assets = load_external_index(app);
    assets.retain(|item| item.id != asset.id);
    assets.insert(0, asset.clone());
    save_external_index(app, &assets)
}

pub(crate) fn register_workflow_output(
    app: &AppHandle,
    source: &Path,
    title: &str,
    workflow: &str,
    width: u32,
    height: u32,
    duration_ms: u64,
    bytes: u64,
) -> Result<String, String> {
    let files = external_files_dir(app)?;
    fs::create_dir_all(&files).map_err(|_| "The asset library folder could not be created.".to_string())?;
    let id = format!("xen-workflow-{}", uuid::Uuid::new_v4().simple());
    let name = format!("{id}.mp4");
    let destination = files.join(&name);
    fs::copy(source, &destination).map_err(|_| "The finished file could not be copied into the asset library.".to_string())?;
    let sha256 = sha256_file(&destination)?;
    let asset = Asset {
        id: id.clone(),
        title: title.chars().take(140).collect(),
        category: "external".into(),
        kind: "video".into(),
        file: Some(name),
        mime: Some("video/mp4".into()),
        width: Some(width),
        height: Some(height),
        duration_ms: Some(duration_ms),
        channels: Some(2),
        bytes,
        sha256,
        tags: vec!["xen workflow".into(), workflow.chars().take(80).collect(), "created".into()],
        description: format!("Created by the saved workflow \"{}\" in XEN Creator Studio.", workflow.chars().take(80).collect::<String>()),
        tool_target: None,
        license: "XEN Created".into(),
        source: "XEN Creator Studio workflow".into(),
        provider: "xen-workflow".into(),
        author: "XEN Creator Studio".into(),
        license_url: String::new(),
        source_url: String::new(),
        license_note: "Created locally by a saved workflow. No third-party media licence applies to this output.".into(),
        attribution: "Created with XEN Creator Studio".into(),
        external: true,
        provider_id: id.clone(),
        fetched_at: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0),
    };
    save_external_asset(app, &asset)?;
    Ok(id)
}

pub(crate) fn remove_external_asset(app: &AppHandle, id: &str) -> Result<bool, String> {
    let mut assets = load_external_index(app);
    let before = assets.len();
    let mut removed_file = None;
    assets.retain(|item| {
        if item.id == id {
            removed_file = item.file.clone();
            false
        } else {
            true
        }
    });
    if assets.len() == before {
        return Ok(false);
    }
    save_external_index(app, &assets)?;
    if let Some(file) = removed_file {
        if let Ok(root) = external_root(app) {
            if let Some(name) = Path::new(&file).file_name().and_then(|n| n.to_str()) {
                let path = root.join("files").join(name);
                if path.is_file() {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
    Ok(true)
}

pub(crate) fn external_asset_path(app: &AppHandle, asset: &Asset) -> Result<PathBuf, String> {
    let root = dunce::canonicalize(external_files_dir(app)?)
        .map_err(|_| "The downloaded asset file was moved or removed.".to_string())?;
    let file = asset.file.as_deref().ok_or("The downloaded asset has no file.")?;
    let name = Path::new(file)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("The downloaded asset file name is invalid.")?;
    let path = root.join(name);
    let canonical = dunce::canonicalize(&path).map_err(|_| "The downloaded asset file was moved or removed.".to_string())?;
    if !canonical.starts_with(&root) || !canonical.is_file() {
        return Err("The downloaded asset file is outside the library folder.".into());
    }
    Ok(dunce::simplified(&canonical).to_path_buf())
}

fn asset_preview_url(asset: &Asset) -> Option<String> {
    if asset.kind == "tool" {
        None
    } else {
        Some(format!("http://xen-preview.localhost/assets/{}", asset.id))
    }
}

#[tauri::command]
pub(crate) fn asset_library_catalog(app: AppHandle) -> Result<Catalog, String> {
    let (root, manifest_path) = library_paths(&app)?;
    let manifest = load_manifest(&manifest_path)?;
    let mut assets: Vec<CatalogAsset> = manifest
        .assets
        .into_iter()
        .map(|asset| {
            let preview_url = if asset.kind == "tool" {
                None
            } else {
                asset_file(&root, &asset).ok().map(|_| format!("http://xen-preview.localhost/assets/{}", asset.id))
            };
            CatalogAsset { asset, preview_url }
        })
        .collect();
    let external = load_external_index(&app);
    let external_count = external.len() as u32;
    if external_count > 0 {
        for asset in &external {
            if asset_file_for_preview(&app, asset).is_ok() {
                assets.push(CatalogAsset { asset: asset.clone(), preview_url: asset_preview_url(asset) });
            }
        }
    }
    let mut categories = manifest.categories;
    let mut counts = manifest.counts;
    if external_count > 0 {
        if !categories.iter().any(|category| category.id == "external") {
            categories.push(Category {
                id: "external".into(),
                label: "Outside Media".into(),
                description: "Assets downloaded from Pixabay, Pexels, Giphy, Freesound, Openverse and Wikimedia Commons, with stored author and licence details.".into(),
            });
        }
        counts.insert("external".into(), external_count);
        for asset in &external {
            if let Some(value) = counts.get_mut(&asset.kind) {
                *value = value.saturating_add(1);
            }
        }
    }
    Ok(Catalog {
        name: manifest.name,
        version: manifest.version,
        license: manifest.license,
        categories,
        counts,
        total: manifest.total.saturating_add(external_count),
        assets,
    })
}

fn asset_file_for_preview(app: &AppHandle, asset: &Asset) -> Result<PathBuf, String> {
    if asset.external {
        external_asset_path(app, asset)
    } else {
        Err("not external".into())
    }
}

fn copy_asset(root: &Path, asset: &Asset, downloads: &Path) -> Result<(PathBuf, u64), String> {
    if asset.kind == "tool" {
        return Err("This library item is a built-in tool, not a file.".into());
    }
    let source = asset_file(root, asset)?;
    copy_asset_from(&source, asset, downloads)
}

fn copy_external_asset(app: &AppHandle, asset: &Asset, downloads: &Path) -> Result<(PathBuf, u64), String> {
    if asset.kind == "tool" {
        return Err("This library item is a built-in tool, not a file.".into());
    }
    let source = external_asset_path(app, asset)?;
    copy_asset_from(&source, asset, downloads)
}

fn copy_asset_from(source: &Path, asset: &Asset, downloads: &Path) -> Result<(PathBuf, u64), String> {
    let source = source.to_path_buf();
    let digest = sha256_file(&source)?;
    if !digest.eq_ignore_ascii_case(&asset.sha256) {
        return Err("Asset verification failed. The file does not match the library index.".into());
    }
    let category = if valid_id(&asset.category) { asset.category.as_str() } else { "misc" };
    let folder = downloads.join("XEN Assets").join(category);
    fs::create_dir_all(&folder).map_err(|_| "The XEN Assets folder could not be created.".to_string())?;
    let name = source.file_name().and_then(|n| n.to_str()).ok_or("The asset file name is invalid.")?;
    let ext = Path::new(name).extension().and_then(|n| n.to_str()).unwrap_or("");
    let stem = if asset.external {
        let mut slug = String::new();
        for ch in asset.title.chars() {
            if ch.is_ascii_alphanumeric() {
                slug.push(ch.to_ascii_lowercase());
            } else if !slug.ends_with('-') && !slug.is_empty() {
                slug.push('-');
            }
            if slug.len() >= 48 {
                break;
            }
        }
        let slug = slug.trim_matches('-').to_string();
        if slug.is_empty() { asset.id.clone() } else { slug }
    } else {
        Path::new(name).file_stem().and_then(|n| n.to_str()).unwrap_or("asset").to_string()
    };
    let mut destination = folder.join(if ext.is_empty() { stem.clone() } else { format!("{stem}.{ext}") });
    let mut counter = 2;
    while destination.exists() {
        let candidate = if ext.is_empty() { format!("{stem}-{counter}") } else { format!("{stem}-{counter}.{ext}") };
        destination = folder.join(candidate);
        counter += 1;
        if counter > 9999 {
            return Err("Could not choose a free file name in XEN Assets.".into());
        }
    }
    fs::copy(&source, &destination).map_err(|_| "The asset could not be saved. Check disk space and folder access.".to_string())?;
    let copied = sha256_file(&destination)?;
    if !copied.eq_ignore_ascii_case(&asset.sha256) {
        let _ = fs::remove_file(&destination);
        return Err("The saved copy failed verification and was removed.".into());
    }
    let bytes = fs::metadata(&destination).map(|m| m.len()).unwrap_or(0);
    Ok((dunce::simplified(&destination).to_path_buf(), bytes))
}

fn manifest_for(app: &AppHandle) -> Result<(PathBuf, Manifest), String> {
    let (root, manifest_path) = library_paths(app)?;
    let manifest = load_manifest(&manifest_path)?;
    Ok((root, manifest))
}

pub(crate) fn resolve_asset(app: &AppHandle, query: &str) -> Result<Asset, String> {
    let (_, manifest) = manifest_for(app)?;
    let needle = query.trim().trim_matches(|c| matches!(c, '"' | '\'' | '.' | ',')).to_lowercase();
    if needle.is_empty() {
        return Err("Name an asset from the library.".into());
    }
    let mut all = manifest.assets;
    all.extend(load_external_index(app));
    if let Some(asset) = all.iter().find(|asset| asset.id.eq_ignore_ascii_case(&needle)) {
        return Ok(asset.clone());
    }
    if let Some(asset) = all.iter().find(|asset| asset.title.to_lowercase() == needle) {
        return Ok(asset.clone());
    }
    let mut matches: Vec<&Asset> = all.iter().filter(|asset| {
        asset.title.to_lowercase().contains(&needle)
            || asset.id.to_lowercase().contains(&needle)
            || asset.author.to_lowercase().contains(&needle)
            || asset.provider.to_lowercase() == needle
            || asset.tags.iter().any(|tag| tag.to_lowercase() == needle || tag.to_lowercase().contains(&needle))
    }).collect();
    if matches.is_empty() {
        // Try the longest phrase from the query that matches an asset title or tag.
        let words: Vec<&str> = needle.split_whitespace().collect();
        for size in (2..=words.len()).rev() {
            for start in 0..=(words.len() - size) {
                let phrase = words[start..start + size].join(" ");
                if let Some(asset) = all.iter().find(|asset| {
                    asset.title.to_lowercase() == phrase
                        || asset.tags.iter().any(|tag| tag.to_lowercase() == phrase)
                }) {
                    return Ok(asset.clone());
                }
            }
        }
        return Err(format!("No asset in the library matches \"{query}\"."));
    }
    matches.sort_by_key(|asset| {
        let title = asset.title.to_lowercase();
        (usize::from(title != needle), title.len())
    });
    Ok(matches[0].clone())
}

pub(crate) fn asset_path(app: &AppHandle, asset: &Asset) -> Result<PathBuf, String> {
    if asset.external {
        return external_asset_path(app, asset);
    }
    let (root, _) = manifest_for(app)?;
    asset_file(&root, asset)
}

pub(crate) fn save_copy(app: &AppHandle, asset: &Asset) -> Result<SavedAsset, String> {
    let downloads = app.path().download_dir().map_err(|_| "The Downloads folder is unavailable.".to_string())?;
    let (path, bytes) = if asset.external {
        copy_external_asset(app, asset, &downloads)?
    } else {
        let (root, _) = manifest_for(app)?;
        copy_asset(&root, asset, &downloads)?
    };
    Ok(SavedAsset { id: asset.id.clone(), title: asset.title.clone(), path: path.to_string_lossy().to_string(), bytes, verified: true })
}

#[tauri::command]
pub(crate) fn asset_library_copy(app: AppHandle, id: String) -> Result<SavedAsset, String> {
    if !valid_id(&id) {
        return Err("The asset id is invalid.".into());
    }
    let (root, manifest_path) = library_paths(&app)?;
    let manifest = load_manifest(&manifest_path)?;
    let mut all = manifest.assets;
    all.extend(load_external_index(&app));
    let asset = all
        .into_iter()
        .find(|asset| asset.id == id)
        .ok_or("That asset is not in the library.")?;
    let downloads = app.path().download_dir().map_err(|_| "The Downloads folder is unavailable.".to_string())?;
    let (path, bytes) = if asset.external {
        copy_external_asset(&app, &asset, &downloads)?
    } else {
        copy_asset(&root, &asset, &downloads)?
    };
    let display = path.to_string_lossy().to_string();
    admin::audit(&app, "asset-library", "Saved asset", &format!("Saved {} to Downloads/XEN Assets", asset.title));
    Ok(SavedAsset { id: asset.id, title: asset.title, path: display, bytes, verified: true })
}

#[tauri::command]
pub(crate) fn asset_library_reveal(app: AppHandle, path: String) -> Result<(), String> {
    let target = PathBuf::from(path.trim().trim_matches('"'));
    let downloads = dunce::canonicalize(app.path().download_dir().map_err(|_| "The Downloads folder is unavailable.".to_string())?)
        .map_err(|_| "The Downloads folder is unavailable.".to_string())?;
    let canonical = dunce::canonicalize(&target).map_err(|_| "The saved asset file was moved or removed.".to_string())?;
    let assets = downloads.join("XEN Assets");
    let allowed = dunce::canonicalize(&assets).map(|dir| canonical.starts_with(dir)).unwrap_or(false) && canonical.is_file();
    if !allowed {
        return Err("For safety, only files saved to Downloads/XEN Assets can be revealed.".into());
    }
    app.opener()
        .reveal_item_in_dir(dunce::simplified(&canonical))
        .map_err(|error| format!("Windows could not show the file. {error}"))
}

fn range(value: &str, size: u64) -> Option<(u64, u64)> {
    if size == 0 {
        return None;
    }
    let (start, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    let (start, end) = if start.is_empty() {
        let count: u64 = end.parse().ok()?;
        (size.saturating_sub(count.min(RANGE_LIMIT)), size - 1)
    } else {
        let start: u64 = start.parse().ok()?;
        let end = if end.is_empty() { size - 1 } else { end.parse::<u64>().ok()?.min(size - 1) };
        (start, end)
    };
    if start >= size || end < start {
        return None;
    }
    Some((start, end.min(start.saturating_add(RANGE_LIMIT - 1))))
}

/// Serves bundled asset files through the existing `xen-preview://` protocol.
pub(crate) fn preview(app: &AppHandle, request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let reply = |status| {
        Response::builder()
            .status(status)
            .header("Cache-Control", "no-store")
            .body(Vec::new())
            .expect("valid asset response")
    };
    if request.method() != "GET" && request.method() != "HEAD" {
        return reply(StatusCode::METHOD_NOT_ALLOWED);
    }
    if request.uri().query().is_some() {
        return reply(StatusCode::NOT_FOUND);
    }
    let Some(id) = request.uri().path().strip_prefix("/assets/").filter(|id| valid_id(id)) else {
        return reply(StatusCode::NOT_FOUND);
    };
    let bundled = library_paths(app).ok().and_then(|(root, manifest_path)| load_manifest(&manifest_path).ok().map(|manifest| (root, manifest)));
    let found: Option<(Asset, PathBuf)> = bundled
        .as_ref()
        .and_then(|(root, manifest)| manifest.assets.iter().find(|asset| asset.id == id && asset.kind != "tool").and_then(|asset| asset_file(root, asset).ok().map(|path| (asset.clone(), path))))
        .or_else(|| {
            load_external_index(app)
                .into_iter()
                .find(|asset| asset.id == id && asset.kind != "tool")
                .and_then(|asset| external_asset_path(app, &asset).ok().map(|path| (asset, path)))
        });
    let Some((asset, path)) = found else {
        return reply(StatusCode::NOT_FOUND);
    };
    let Ok(mut file) = File::open(&path) else {
        return reply(StatusCode::NOT_FOUND);
    };
    let Ok(size) = file.metadata().map(|meta| meta.len()) else {
        return reply(StatusCode::NOT_FOUND);
    };
    if size == 0 || size > 256 * 1024 * 1024 {
        return reply(StatusCode::NOT_FOUND);
    }
    let content_type = asset.mime.as_deref().unwrap_or("application/octet-stream");
    let response = Response::builder()
        .header("Content-Type", content_type)
        .header("Accept-Ranges", "bytes")
        .header("Cache-Control", "no-store")
        .header("X-Content-Type-Options", "nosniff");
    if request.method() == "HEAD" {
        return response.header("Content-Length", size).body(Vec::new()).expect("valid asset headers");
    }
    let selected = request.headers().get("range");
    let (response, start, end) = match selected {
        Some(header) => match header.to_str().ok().and_then(|value| range(value, size)) {
            Some((start, end)) => (
                response
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header("Content-Range", format!("bytes {start}-{end}/{size}")),
                start,
                end,
            ),
            None => {
                return response
                    .status(StatusCode::RANGE_NOT_SATISFIABLE)
                    .header("Content-Range", format!("bytes */{size}"))
                    .body(Vec::new())
                    .expect("valid asset range")
            }
        },
        None => (response, 0, size - 1),
    };
    let count = end + 1 - start;
    let mut content = vec![0; count as usize];
    if file
        .seek(SeekFrom::Start(start))
        .and_then(|_| file.read_exact(&mut content))
        .is_err()
    {
        return reply(StatusCode::INTERNAL_SERVER_ERROR);
    }
    response
        .header("Content-Length", count)
        .body(content)
        .expect("valid asset payload")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_paths() -> (PathBuf, PathBuf) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("assets").join("library");
        let manifest = root.parent().unwrap().join("library-manifest.json");
        (root, manifest)
    }

    #[test]
    fn manifest_root_resolves_library_subfolder() {
        let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("assets");
        let manifest = assets.join("library-manifest.json");
        let parent = manifest.parent().unwrap();
        let root = if parent.join("library").is_dir() { parent.join("library") } else { parent.to_path_buf() };
        let data = load_manifest(&manifest).unwrap();
        let image = data.assets.iter().find(|asset| asset.kind == "image").unwrap();
        assert!(asset_file(&root, image).is_ok());
    }

    #[test]
    fn bundled_library_is_complete_and_every_file_matches_its_hash() {
        let (root, manifest_path) = repo_paths();
        let manifest = load_manifest(&manifest_path).expect("library manifest exists");
        assert!(manifest.total >= 300, "expected a large library, got {}", manifest.total);
        assert_eq!(manifest.total as usize, manifest.assets.len());
        let mut ids = std::collections::HashSet::new();
        let mut kinds = BTreeMap::new();
        for asset in &manifest.assets {
            assert!(ids.insert(asset.id.clone()), "duplicate asset id {}", asset.id);
            *kinds.entry(asset.kind.clone()).or_insert(0u32) += 1;
            if asset.kind == "tool" {
                assert!(asset.tool_target.is_some());
                continue;
            }
            let path = asset_file(&root, asset).expect("asset file exists inside the library");
            assert_eq!(sha256_file(&path).unwrap(), asset.sha256, "hash mismatch for {}", asset.id);
            assert_eq!(fs::metadata(&path).unwrap().len(), asset.bytes, "size mismatch for {}", asset.id);
        }
        assert!(kinds.get("image").copied().unwrap_or(0) >= 150);
        assert!(kinds.get("audio").copied().unwrap_or(0) >= 90);
        assert!(kinds.get("video").copied().unwrap_or(0) >= 35);
        assert!(kinds.get("tool").copied().unwrap_or(0) >= 25);
        for needed in ["backgrounds", "textures", "overlays", "shapes", "chroma-green", "chroma-blue", "video-backgrounds", "sound-effects", "music-loops", "ambience", "transitions", "tools"] {
            assert!(manifest.counts.get(needed).copied().unwrap_or(0) > 0, "missing category {needed}");
        }
    }

    #[test]
    fn copy_verifies_hash_and_never_overwrites_an_existing_file() {
        let (root, manifest_path) = repo_paths();
        let manifest = load_manifest(&manifest_path).unwrap();
        let asset = manifest.assets.iter().find(|asset| asset.kind == "image").unwrap();
        let temp = tempfile::tempdir().unwrap();
        let (first, _) = copy_asset(&root, asset, temp.path()).unwrap();
        let (second, _) = copy_asset(&root, asset, temp.path()).unwrap();
        assert_ne!(first, second);
        assert!(first.exists() && second.exists());
        let mut broken = asset.clone();
        broken.sha256 = "0".repeat(64);
        assert!(copy_asset(&root, &broken, temp.path()).is_err());
        let mut tool = asset.clone();
        tool.kind = "tool".into();
        assert!(copy_asset(&root, &tool, temp.path()).is_err());
    }

    #[test]
    fn paths_and_ids_reject_traversal_and_media_ranges_are_bounded() {
        for bad in ["../secret", "/absolute", "a/../../b", ""] {
            assert!(safe_relative(bad).is_err(), "{bad}");
        }
        for bad in ["../x", "UPPER", "a b", "a/b", ""] {
            assert!(!valid_id(bad), "{bad}");
        }
        assert_eq!(range("bytes=4-7", 10), Some((4, 7)));
        assert_eq!(range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(range("bytes=0-", 20_000_000), Some((0, RANGE_LIMIT - 1)));
        assert_eq!(range("bytes=9-2", 10), None);
        assert_eq!(range("bytes=20-", 10), None);
    }
}
