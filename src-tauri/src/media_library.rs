use super::{media, require_sequence_worker, Asset, FileIdentity, Studio};
use crate::AppState;
use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::Read,
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    os::windows::io::AsRawHandle,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{ipc::Channel, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;
use windows_sys::Win32::Storage::FileSystem::{
    GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

const MAX_ENTRIES: u32 = 50_000;
const MAX_ASSETS: i64 = 50_000;
const MAX_DEPTH: usize = 24;
const PAGE: i64 = 80;
const REPARSE_OR_OFFLINE: u32 = 0x400 | 0x1000 | 0x0040_0000 | 0x0004_0000;

pub(crate) struct Library {
    database: PathBuf,
    active: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    preview: Mutex<Option<Arc<Asset>>>,
    audio_preview: Mutex<Option<(Uuid, PathBuf)>>,
}

#[derive(Clone)]
pub(crate) struct ActionTarget {
    pub id: Uuid,
    pub title: String,
    pub name: String,
    pub kind: String,
    pub path: PathBuf,
}

impl Library {
    pub(crate) fn action_target(&self, id: Uuid) -> Result<ActionTarget, String> {
        let (path, _, _hold) = self.resolve(id)?;
        let db = database(&self.database)?;
        let row: Option<(String, String)> = db
            .query_row(
                "SELECT name,label FROM assets WHERE id=?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(storage)?;
        let (name, label) = row.ok_or("This Media Library item is no longer in the library.")?;
        let kind = if super::audio::is_audio(&path) { "audio".to_string() } else { "video".to_string() };
        let title = if label.trim().is_empty() { name.clone() } else { label };
        Ok(ActionTarget { id, title, name, kind, path })
    }

    pub(crate) fn find_action_target(&self, query: &str) -> Result<ActionTarget, String> {
        let clean = query.trim();
        if clean.is_empty() {
            return Err("Type a Media Library item title or id.".into());
        }
        let db = database(&self.database)?;
        let lower = clean.to_lowercase();
        let like = format!("%{lower}%");
        let row: Option<(String, String, String)> = db
            .query_row(
                "SELECT id,name,label FROM assets WHERE lower(name)=?1 OR lower(label)=?1 OR lower(name) LIKE ?2 OR lower(label) LIKE ?2 ORDER BY CASE WHEN lower(name)=?1 OR lower(label)=?1 THEN 0 ELSE 1 END, name LIMIT 1",
                params![lower, like],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(storage)?;
        let Some((id, _, _)) = row else {
            return Err(format!("No Media Library item matches \"{clean}\"."));
        };
        let uuid = Uuid::parse_str(&id).map_err(|_| "The Media Library item id is invalid.")?;
        self.action_target(uuid)
    }

    pub(crate) fn save_action_copy(
        &self,
        id: Uuid,
        downloads: &Path,
    ) -> Result<(PathBuf, u64), String> {
        let target = self.action_target(id)?;
        let folder = downloads.join("XEN Assets").join("media-library");
        fs::create_dir_all(&folder).map_err(io_error)?;
        let original = target
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .ok_or("This Media Library item has no valid filename.")?;
        let stem = Path::new(original)
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("media");
        let extension = Path::new(original)
            .extension()
            .and_then(|name| name.to_str())
            .map(|ext| format!(".{ext}"))
            .unwrap_or_default();
        let mut destination = folder.join(original);
        let mut number = 2;
        while destination.exists() {
            destination = folder.join(format!("{stem}-{number}{extension}"));
            number += 1;
        }
        let bytes = fs::copy(&target.path, &destination).map_err(io_error)?;
        let digest = |path: &Path| -> Result<[u8; 32], String> {
            let mut file = File::open(path).map_err(io_error)?;
            let mut hash = Sha256::new();
            let mut buffer = [0u8; 64 * 1024];
            loop {
                let read = file.read(&mut buffer).map_err(io_error)?;
                if read == 0 { break; }
                hash.update(&buffer[..read]);
            }
            Ok(hash.finalize().into())
        };
        if digest(&target.path)? != digest(&destination)? {
            let _ = fs::remove_file(&destination);
            return Err("The saved copy did not match the original file.".into());
        }
        Ok((destination, bytes))
    }

    pub(crate) fn new(root: &Path) -> Self {
        Self {
            database: root.join("media-library.sqlite3"),
            active: Arc::default(),
            preview: Mutex::new(None),
            audio_preview: Mutex::new(None),
        }
    }

    pub(crate) fn cancel(&self) {
        if let Ok(guard) = self.active.lock() {
            if let Some(cancel) = guard.as_ref() {
                cancel.store(true, Ordering::Release);
            }
        }
    }

    fn begin(&self) -> Result<Operation, String> {
        let mut active = self
            .active
            .lock()
            .map_err(|_| "Library state is unavailable.")?;
        if active.is_some() {
            return Err("Another library operation is running.".into());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        *active = Some(cancel.clone());
        Ok(Operation {
            active: self.active.clone(),
            cancel,
        })
    }

    #[cfg(all(
        feature = "studio-appcontainer",
        any(debug_assertions, feature = "installed")
    ))]
    pub(super) fn register_generated(&self, path: &Path) -> Result<Uuid, String> {
        let mut db = database(&self.database)?;
        let tx = db.transaction().map_err(storage)?;
        register_file(&tx, path)?;
        let id: String = tx
            .query_row(
                "SELECT id FROM assets WHERE path=?1",
                [path
                    .to_str()
                    .ok_or("The generated WAV path is unsupported.")?],
                |row| row.get(0),
            )
            .map_err(storage)?;
        let id = Uuid::parse_str(&id).map_err(|_| "Invalid generated media identity.")?;
        tx.commit().map_err(storage)?;
        Ok(id)
    }

    pub(super) fn open_preview(&self, id: Uuid) -> Option<(File, &'static str)> {
        if let Ok(preview) = self.preview.lock() {
            if let Some(asset) = preview.as_ref().filter(|asset| asset.id == id) {
                if let Ok(file) = File::open(&asset.preview) {
                    return Some((file, "video/mp4"));
                }
            }
        }
        let audio = self.audio_preview.lock().ok()?;
        let (stored_id, path) = audio.as_ref().filter(|(stored, _)| *stored == id)?;
        let _ = stored_id;
        let file = File::open(path).ok()?;
        let mime = match path.extension().and_then(|ext| ext.to_str()).map(str::to_ascii_lowercase).as_deref() {
            Some("wav") => "audio/wav",
            Some("mp3") => "audio/mpeg",
            Some("flac") => "audio/flac",
            Some("m4a") | Some("aac") => "audio/mp4",
            Some("ogg") | Some("opus") => "audio/ogg",
            _ => "application/octet-stream",
        };
        Some((file, mime))
    }

    pub(super) fn resolve(&self, id: Uuid) -> Result<(PathBuf, FileIdentity, File), String> {
        let db = database(&self.database)?;
        let (path, root, root_stamp, stored, single): (String, String, String, String, bool) = db
            .query_row("SELECT a.path,r.path,r.stamp,a.stamp,EXISTS(SELECT 1 FROM file_roots WHERE id=r.id) FROM assets a JOIN roots r ON r.id=a.root_id WHERE a.id=?1 AND a.present=1 AND NOT EXISTS(SELECT 1 FROM removed WHERE path=a.path)",
                [id.to_string()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
            .optional().map_err(storage)?
            .ok_or("This video is unavailable. Rescan its folder.")?;
        let root = PathBuf::from(root);
        let scope = if single {
            root.parent()
                .ok_or("The local source folder is unavailable.")?
        } else {
            &root
        };
        let anchor = open_directory(scope)?;
        if directory_stamp(&anchor)? != root_stamp {
            return Err("The library folder changed. Select the folder again.".into());
        }
        let path = PathBuf::from(path);
        let canonical = media::local_file(&path)?;
        if canonical != path || (single && canonical != root) || !canonical.starts_with(scope) {
            return Err("The source no longer resolves to its approved library location.".into());
        }
        let hold = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&canonical)
            .map_err(io_error)?;
        let attributes = hold.metadata().map_err(io_error)?.file_attributes();
        if attributes & REPARSE_OR_OFFLINE != 0 || !hold.metadata().map_err(io_error)?.is_file() {
            return Err("This source is offline or uses a filesystem link.".into());
        }
        let actual = FileIdentity::from_file(&hold).map_err(io_error)?;
        if stamp(&actual)? != stored {
            return Err("The source changed since indexing. Rescan before using it.".into());
        }
        Ok((canonical, actual, hold))
    }
}

struct Operation {
    active: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    cancel: Arc<AtomicBool>,
}

impl Drop for Operation {
    fn drop(&mut self) {
        if let Ok(mut active) = self.active.lock() {
            *active = None;
        }
    }
}

fn storage(_: rusqlite::Error) -> String {
    "The local media catalog could not be read or updated.".into()
}

fn io_error(_: std::io::Error) -> String {
    "The approved library location could not be read.".into()
}

fn database(path: &Path) -> Result<Connection, String> {
    fs::create_dir_all(path.parent().ok_or("Library folder unavailable.")?).map_err(io_error)?;
    match fs::symlink_metadata(path) {
        Ok(info) if !info.is_file() || info.file_attributes() & REPARSE_OR_OFFLINE != 0 => {
            return Err("The media catalog must be an ordinary local file.".into());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(error)),
    }
    let mut db = Connection::open(path).map_err(storage)?;
    db.busy_timeout(Duration::from_millis(350))
        .map_err(storage)?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA trusted_schema=OFF;")
        .map_err(storage)?;
    use rusqlite::functions::FunctionFlags;
    let flags = FunctionFlags::SQLITE_UTF8
        | FunctionFlags::SQLITE_DETERMINISTIC
        | FunctionFlags::SQLITE_INNOCUOUS;
    db.create_scalar_function("xen_fold", 1, flags, |ctx| {
        Ok(fold_search(&ctx.get::<String>(0)?))
    })
    .map_err(storage)?;
    db.create_scalar_function("xen_catalog_v1", 0, flags, |_| Ok(1))
        .map_err(storage)?;
    migrate_catalog(&mut db)?;
    Ok(db)
}

const LEGACY_CATALOG_SCHEMA: &str="CREATE TABLE IF NOT EXISTS roots (\n           id TEXT PRIMARY KEY, path TEXT UNIQUE NOT NULL, name TEXT NOT NULL, stamp TEXT NOT NULL\n         );\n         CREATE TABLE IF NOT EXISTS assets (\n           id TEXT PRIMARY KEY, root_id TEXT NOT NULL REFERENCES roots(id), path TEXT NOT NULL,\n           name TEXT NOT NULL, bytes INTEGER NOT NULL, stamp TEXT NOT NULL,\n           seen TEXT NOT NULL, present INTEGER NOT NULL, favorite INTEGER NOT NULL DEFAULT 0,\n           label TEXT NOT NULL DEFAULT '', tags TEXT NOT NULL DEFAULT '',\n           collection TEXT NOT NULL DEFAULT '', details TEXT,\n           UNIQUE(root_id,path)\n         );\n         CREATE INDEX IF NOT EXISTS asset_order ON assets(name COLLATE NOCASE,id);\n         CREATE INDEX IF NOT EXISTS asset_root ON assets(root_id,seen);\n         CREATE INDEX IF NOT EXISTS asset_size ON assets(bytes,present);\n         CREATE TABLE IF NOT EXISTS thumbnails (\n           asset_id TEXT PRIMARY KEY REFERENCES assets(id), stamp TEXT NOT NULL, jpeg BLOB NOT NULL\n         );\n         CREATE TABLE IF NOT EXISTS file_roots (id TEXT PRIMARY KEY REFERENCES roots(id));\n         CREATE TABLE IF NOT EXISTS removed (path TEXT PRIMARY KEY);\n         CREATE INDEX IF NOT EXISTS asset_path ON assets(path);\n         CREATE TABLE IF NOT EXISTS import_dates (id TEXT PRIMARY KEY REFERENCES assets(id), added INTEGER NOT NULL);\n         CREATE TRIGGER IF NOT EXISTS asset_imported AFTER INSERT ON assets BEGIN\n           INSERT INTO import_dates(id,added) VALUES(new.id,unixepoch()); END;\n         CREATE TABLE IF NOT EXISTS duplicate_matches (asset_id TEXT NOT NULL REFERENCES assets(id), peer TEXT NOT NULL REFERENCES assets(id), stamp TEXT NOT NULL, peer_stamp TEXT NOT NULL, kind TEXT NOT NULL, PRIMARY KEY(asset_id,peer));\n         CREATE INDEX IF NOT EXISTS duplicate_peer ON duplicate_matches(peer);";

fn fold_search(value: &str) -> String {
    use windows_sys::Win32::Globalization::{NormalizationC, NormalizeString};
    let lowered = value.to_lowercase();
    let wide: Vec<u16> = lowered.encode_utf16().collect();
    let Ok(len) = i32::try_from(wide.len()) else {
        return lowered;
    };
    if len == 0 {
        return lowered;
    }
    let estimate =
        unsafe { NormalizeString(NormalizationC, wide.as_ptr(), len, std::ptr::null_mut(), 0) };
    if estimate <= 0 || estimate > 65536 {
        return lowered;
    }
    let mut out = vec![0u16; estimate as usize];
    let count = unsafe {
        NormalizeString(
            NormalizationC,
            wide.as_ptr(),
            len,
            out.as_mut_ptr(),
            estimate,
        )
    };
    if count > 0 {
        String::from_utf16_lossy(&out[..count as usize])
    } else {
        lowered
    }
}

fn migrate_catalog(db: &mut Connection) -> Result<(), String> {
    let version: u32 = db
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(storage)?;
    if version == 1 {
        return Ok(());
    }
    if version != 0 {
        return Err("The Library database belongs to a newer version of XEN. Restore a compatible backup before opening it.".into());
    }
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(storage)?;
    let version: u32 = tx
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(storage)?;
    if version == 1 {
        return tx.commit().map_err(storage);
    }
    if version != 0 {
        return Err("The Library database belongs to a newer version of XEN.".into());
    }
    tx.execute_batch(LEGACY_CATALOG_SCHEMA).map_err(storage)?;
    tx.execute_batch(
        "CREATE TABLE collections (
           id TEXT PRIMARY KEY, name TEXT NOT NULL, name_key TEXT NOT NULL UNIQUE
         );
         CREATE TABLE collection_assets (
           collection_id TEXT NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
           asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
           PRIMARY KEY(collection_id,asset_id)
         );
         CREATE INDEX collection_asset_lookup ON collection_assets(asset_id,collection_id);
         CREATE TABLE content_hashes (asset_id TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
           stamp TEXT NOT NULL, sha256 BLOB NOT NULL CHECK(length(sha256)=32));
         INSERT OR IGNORE INTO collections(id,name,name_key)
           SELECT lower(hex(randomblob(16))), TRIM(collection), xen_fold(TRIM(collection))
           FROM assets WHERE TRIM(collection)<>''
           ORDER BY name COLLATE NOCASE,id;
         INSERT INTO collection_assets(collection_id,asset_id)
           SELECT c.id,a.id FROM assets a JOIN collections c ON c.name_key=xen_fold(TRIM(a.collection))
           WHERE TRIM(a.collection)<>'';"
    ).map_err(storage)?;
    for table in [
        "roots",
        "assets",
        "thumbnails",
        "file_roots",
        "removed",
        "import_dates",
        "duplicate_matches",
        "collections",
        "collection_assets",
        "content_hashes",
    ] {
        for action in ["INSERT", "UPDATE", "DELETE"] {
            // The frozen 0.1.20/0.1.21 binaries do not register this function.
            // Their writes must fail rather than bypassing the new relational state.
            tx.execute_batch(&format!(
                "CREATE TRIGGER guard_{table}_{action} BEFORE {action} ON {table}
                 WHEN xen_catalog_v1()<>1 BEGIN SELECT RAISE(ABORT,'Incompatible catalog writer'); END;"
            )).map_err(storage)?;
        }
    }
    tx.pragma_update(None, "user_version", 1).map_err(storage)?;
    tx.commit().map_err(storage)
}

fn stamp(identity: &FileIdentity) -> Result<String, String> {
    serde_json::to_string(identity).map_err(|_| "Could not record media identity.".into())
}

fn directory_stamp(file: &File) -> Result<String, String> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle().cast(), &mut info) } == 0 {
        return Err(io_error(std::io::Error::last_os_error()));
    }
    Ok(format!(
        "{}:{}:{}:{}:{}",
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
        info.ftCreationTime.dwHighDateTime,
        info.ftCreationTime.dwLowDateTime
    ))
}

fn open_directory(path: &Path) -> Result<File, String> {
    if !media::is_local(path) {
        return Err("Choose a folder stored on a local drive.".into());
    }
    let file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(io_error)?;
    let attributes = file.metadata().map_err(io_error)?;
    if !attributes.is_dir()
        || attributes.file_attributes() & REPARSE_OR_OFFLINE != 0
        || dunce::canonicalize(path).map_err(io_error)? != path
    {
        return Err("Choose an ordinary local folder without filesystem links.".into());
    }
    Ok(file)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Folder {
    id: String,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Row {
    id: String,
    name: String,
    label: String,
    tags: String,
    collection: String,
    bytes: i64,
    present: bool,
    favorite: bool,
    details: Option<media::Media>,
    thumbnail: Option<String>,
    source: String,
    imported: Option<i64>,
    modified: Option<i64>,
    collection_ids: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Catalog {
    folders: Vec<Folder>,
    collections: Vec<Folder>,
    rows: Vec<Row>,
    more: bool,
}

#[derive(Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct CatalogFilter {
    min_us: Option<i64>,
    max_us: Option<i64>,
    extension: Option<String>,
    min_height: Option<u32>,
    orientation: Option<String>,
    audio: Option<String>,
    availability: Option<String>,
    sort: Option<String>,
    duplicates: bool,
}

#[tauri::command]
pub(crate) async fn library_catalog(
    search: String,
    favorites: bool,
    collection: String,
    offset: u32,
    filter: Option<CatalogFilter>,
    library: State<'_, Library>,
) -> Result<Catalog, String> {
    let database_path = library.database.clone();
    tauri::async_runtime::spawn_blocking(move || {
        catalog_snapshot(
            &database_path,
            search,
            favorites,
            collection,
            offset,
            filter,
        )
    })
    .await
    .map_err(|_| "The Library query stopped.")?
}

fn catalog_snapshot(
    path: &Path,
    search: String,
    favorites: bool,
    collection: String,
    offset: u32,
    filter: Option<CatalogFilter>,
) -> Result<Catalog, String> {
    let db = database(path)?;
    let mut folders = db
        .prepare("SELECT id,name FROM roots WHERE NOT EXISTS(SELECT 1 FROM file_roots WHERE id=roots.id) ORDER BY name COLLATE NOCASE,id")
        .map_err(storage)?;
    let folders = folders
        .query_map([], |r| {
            Ok(Folder {
                id: r.get(0)?,
                name: r.get(1)?,
            })
        })
        .map_err(storage)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(storage)?;
    let mut group_query = db
        .prepare("SELECT id,name FROM collections ORDER BY name_key,id")
        .map_err(storage)?;
    let collections = group_query
        .query_map([], |r| {
            Ok(Folder {
                id: r.get(0)?,
                name: r.get(1)?,
            })
        })
        .map_err(storage)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(storage)?;
    let query = fold_search(&search.chars().take(128).collect::<String>());
    let filter = filter.unwrap_or_default();
    let query_str = |value: Option<String>| {
        value
            .unwrap_or_default()
            .chars()
            .take(16)
            .collect::<String>()
    };
    let mut stmt = db
        .prepare(
            "WITH items AS (
              SELECT assets.*, CASE WHEN json_valid(details) THEN details ELSE NULL END AS info,
                CASE WHEN json_valid(stamp) THEN
                 ((json_extract(stamp,'$.modified_high') << 32) | json_extract(stamp,'$.modified_low')) / 10000000 - 11644473600
                END AS modified
              FROM assets WHERE NOT EXISTS(SELECT 1 FROM removed WHERE path=assets.path)
            )
            SELECT id,name,label,tags,collection,bytes,present,favorite,info,
              (SELECT jpeg FROM thumbnails WHERE asset_id=items.id AND stamp=items.stamp),path,
              (SELECT added FROM import_dates WHERE id=items.id),modified,
              (SELECT GROUP_CONCAT(collection_id) FROM collection_assets WHERE asset_id=items.id)
            FROM items WHERE (?2=0 OR favorite=1) AND (?3='' OR EXISTS(SELECT 1 FROM collection_assets WHERE asset_id=items.id AND collection_id=?3))
             AND (?1='' OR INSTR(xen_fold(name || ' ' || label || ' ' || tags),?1)>0 OR EXISTS (
               SELECT 1 FROM collection_assets ca JOIN collections c ON c.id=ca.collection_id WHERE ca.asset_id=items.id AND INSTR(c.name_key,?1)>0))
             AND (?6 IS NULL OR json_extract(info,'$.durationUs')>=?6)
             AND (?7 IS NULL OR (json_extract(info,'$.durationUs')>0 AND json_extract(info,'$.durationUs')<=?7))
             AND (?8='' OR SUBSTR(LOWER(name),-LENGTH(?8)-1)='.'||?8)
             AND (?9 IS NULL OR MIN(json_extract(info,'$.width'),json_extract(info,'$.height'))>=?9)
             AND (?10='' OR CASE
                WHEN json_extract(info,'$.width')>json_extract(info,'$.height') THEN 'landscape'
                WHEN json_extract(info,'$.width')<json_extract(info,'$.height') THEN 'portrait'
                WHEN info IS NOT NULL THEN 'square' END=?10)
             AND (?11='' OR (info IS NOT NULL AND (json_extract(info,'$.audioCodec') IS NOT NULL)=(?11='yes')))
             AND (?12='' OR present=(?12='available'))
             AND (?14=0 OR (present=1 AND EXISTS(SELECT 1 FROM duplicate_matches d JOIN assets other ON
               (d.asset_id=items.id AND d.stamp=items.stamp AND other.id=d.peer AND other.stamp=d.peer_stamp) OR
               (d.peer=items.id AND d.peer_stamp=items.stamp AND other.id=d.asset_id AND other.stamp=d.stamp)
               WHERE other.present=1 AND NOT EXISTS(SELECT 1 FROM removed WHERE path=other.path))))
             ORDER BY CASE WHEN ?13='newest' THEN modified END DESC,
              CASE WHEN ?13='size' THEN bytes END DESC,
              CASE WHEN ?13='duration' THEN NULLIF(json_extract(info,'$.durationUs'),0) END DESC,
              CASE WHEN ?13='imported' THEN (SELECT added FROM import_dates WHERE id=items.id) END DESC,
              CASE WHEN ?13='resolution' THEN json_extract(info,'$.width')*json_extract(info,'$.height') END DESC,
              name COLLATE NOCASE,id LIMIT ?4 OFFSET ?5",
        )
        .map_err(storage)?;
    let mut rows = stmt
        .query_map(
            params![
                query,
                favorites,
                collection,
                PAGE + 1,
                offset.min(MAX_ASSETS as u32),
                filter.min_us,
                filter.max_us,
                query_str(filter.extension).to_ascii_lowercase(),
                filter.min_height,
                query_str(filter.orientation),
                query_str(filter.audio),
                query_str(filter.availability),
                query_str(filter.sort),
                filter.duplicates,
            ],
            |r| {
                let details: Option<String> = r.get(8)?;
                Ok(Row {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    label: r.get(2)?,
                    tags: r.get(3)?,
                    collection: r.get(4)?,
                    bytes: r.get(5)?,
                    present: r.get(6)?,
                    favorite: r.get(7)?,
                    source: r.get(10)?,
                    imported: r.get(11)?,
                    modified: r.get(12)?,
                    collection_ids: r
                        .get::<_, Option<String>>(13)?
                        .map(|ids| ids.split(',').map(str::to_owned).collect())
                        .unwrap_or_default(),
                    details: details.and_then(|value| serde_json::from_str(&value).ok()),
                    thumbnail: r
                        .get::<_, Option<Vec<u8>>>(9)?
                        .filter(|bytes| valid_thumbnail(bytes))
                        .map(|bytes| format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes))),
                })
            },
        )
        .map_err(storage)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(storage)?;
    let more = rows.len() > PAGE as usize;
    rows.truncate(PAGE as usize);
    Ok(Catalog {
        folders,
        collections,
        rows,
        more,
    })
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Scan {
    visited: u32,
    videos: u32,
    skipped: u32,
    incomplete: bool,
}

struct ScanContext<'a> {
    db: &'a Connection,
    root_id: &'a str,
    scan_id: &'a str,
    cancel: &'a AtomicBool,
    deadline: Instant,
    progress: &'a Channel<Scan>,
    result: Scan,
    total: i64,
    recursive: bool,
}

impl ScanContext<'_> {
    fn walk(&mut self, folder: &Path, depth: usize) -> Result<(), String> {
        let _hold = match open_directory(folder) {
            Ok(hold) => hold,
            Err(_) if depth > 0 => {
                self.skip();
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        let entries = match fs::read_dir(folder) {
            Ok(entries) => entries,
            Err(_) if depth > 0 => {
                self.skip();
                return Ok(());
            }
            Err(error) => return Err(io_error(error)),
        };
        for entry in entries {
            if self.cancel.load(Ordering::Acquire)
                || Instant::now() >= self.deadline
                || self.result.visited >= MAX_ENTRIES
            {
                self.result.incomplete = true;
                break;
            }
            self.result.visited += 1;
            let Ok(entry) = entry else {
                self.skip();
                continue;
            };
            let path = entry.path();
            let Ok(info) = fs::symlink_metadata(&path) else {
                self.skip();
                continue;
            };
            if info.file_attributes() & REPARSE_OR_OFFLINE != 0 {
                self.skip();
                continue;
            }
            if info.is_dir() {
                if !self.recursive {
                    continue;
                }
                if depth < MAX_DEPTH && dunce::canonicalize(&path).ok().as_ref() == Some(&path) {
                    self.walk(&path, depth + 1)?;
                } else {
                    self.skip();
                }
                continue;
            }
            if !info.is_file()
                || !path
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|ext| {
                        media::EXTENSIONS
                            .iter()
                            .any(|candidate| candidate.eq_ignore_ascii_case(ext))
                    })
            {
                continue;
            }
            let (Some(filename), Some(full)) =
                (entry.file_name().to_str().map(str::to_owned), path.to_str())
            else {
                self.skip();
                continue;
            };
            let Ok(identity) = FileIdentity::read(&path) else {
                self.skip();
                continue;
            };
            let known: bool = self
                .db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM assets WHERE path=?1)",
                    [full],
                    |r| r.get(0),
                )
                .map_err(storage)?;
            if !known && self.total >= MAX_ASSETS {
                self.skip();
                continue;
            }
            self.db
                .execute(
                    "INSERT INTO assets(id,root_id,path,name,bytes,stamp,seen,present)
                 SELECT ?1,?2,?3,?4,?5,?6,?7,1 WHERE NOT EXISTS(SELECT 1 FROM assets WHERE path=?3)
                 UNION ALL SELECT id,root_id,path,?4,?5,?6,?7,1 FROM assets WHERE path=?3 AND (root_id=?2 OR root_id IN (SELECT id FROM file_roots))
                 ON CONFLICT(id) DO UPDATE SET name=excluded.name,bytes=excluded.bytes,
                    details=CASE WHEN assets.stamp=excluded.stamp THEN assets.details ELSE NULL END,
                    stamp=excluded.stamp,seen=excluded.seen,present=1",
                    params![
                        Uuid::new_v4().to_string(),
                        self.root_id,
                        full,
                        filename,
                        i64::try_from(info.len()).unwrap_or(i64::MAX),
                        stamp(&identity)?,
                        self.scan_id
                    ],
                )
                .map_err(storage)?;
            if !known {
                self.total += 1;
            }
            self.result.videos += 1;
            if self.result.videos % 25 == 0 {
                let _ = self.progress.send(self.result.clone());
            }
        }
        Ok(())
    }

    fn skip(&mut self) {
        self.result.skipped += 1;
        self.result.incomplete = true;
    }
}

#[tauri::command]
pub(crate) async fn library_scan(
    root_id: Option<Uuid>,
    recursive: Option<bool>,
    progress: Channel<Scan>,
    window: WebviewWindow,
    app: State<'_, AppState>,
    library: State<'_, Library>,
) -> Result<Option<Scan>, String> {
    let worker = app.begin_work()?;
    let operation = library.begin()?;
    let chosen = if root_id.is_none() {
        let (send, read) = tokio::sync::oneshot::channel();
        window
            .dialog()
            .file()
            .set_parent(&window)
            .set_title("Choose a media library folder")
            .pick_folder(move |folder| {
                let _ = send.send(folder);
            });
        let Some(folder) = read
            .await
            .map_err(|_| "The native folder picker closed unexpectedly.")?
        else {
            return Ok(None);
        };
        Some(
            folder
                .into_path()
                .map_err(|_| "Choose an ordinary local folder.")?,
        )
    } else {
        None
    };
    let path = library.database.clone();
    let recursive = recursive.unwrap_or(true);
    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        let mut db = database(&path)?;
        let (id, folder, registered): (String, PathBuf, Option<String>) =
            if let Some(chosen) = chosen {
                let absolute = dunce::canonicalize(&chosen).map_err(io_error)?;
                if absolute != chosen {
                    return Err("Choose the actual folder rather than a link.".into());
                }
                let approved = open_directory(&absolute)?;
                let folder_stamp = directory_stamp(&approved)?;
                let path = absolute.to_str().ok_or("The folder name is unsupported.")?;
                let name = absolute
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(path);
                let existing: Option<String> = db
                    .query_row("SELECT id FROM roots WHERE path=?1", [path], |r| r.get(0))
                    .optional()
                    .map_err(storage)?;
                let id = existing.unwrap_or_else(|| Uuid::new_v4().to_string());
                db.execute(
                    "INSERT INTO roots(id,path,name,stamp) VALUES(?1,?2,?3,?4)
                ON CONFLICT(path) DO UPDATE SET stamp=excluded.stamp,name=excluded.name",
                    params![id, path, name, folder_stamp],
                )
                .map_err(storage)?;
                (id, absolute, Some(folder_stamp))
            } else {
                let id = root_id.ok_or("Choose a folder first.")?.to_string();
                let (path, stored): (String, String) = db
                    .query_row("SELECT path,stamp FROM roots WHERE id=?1 AND NOT EXISTS(SELECT 1 FROM file_roots WHERE id=?1)", [&id], |r| {
                        Ok((r.get(0)?, r.get(1)?))
                    })
                    .optional()
                    .map_err(storage)?
                    .ok_or("The folder was not indexed.")?;
                (id, PathBuf::from(path), Some(stored))
            };
        let anchor = open_directory(&folder)?;
        if registered.as_deref() != Some(&directory_stamp(&anchor)?) {
            return Err("The library folder changed. Select it again to approve it.".into());
        }
        let scan_id = Uuid::new_v4().to_string();
        let total = db
            .query_row("SELECT COUNT(*) FROM assets", [], |r| r.get(0))
            .map_err(storage)?;
        let transaction = db.transaction().map_err(storage)?;
        let mut scan = ScanContext {
            db: &transaction,
            root_id: &id,
            scan_id: &scan_id,
            cancel: &operation.cancel,
            deadline: Instant::now() + Duration::from_secs(120),
            progress: &progress,
            result: Scan {
                visited: 0,
                videos: 0,
                skipped: 0,
                incomplete: false,
            },
            total,
            recursive,
        };
        scan.walk(&folder, 0)?;
        let mut result = scan.result;
        result.incomplete |= operation.cancel.load(Ordering::Acquire);
        if !result.incomplete {
            transaction
                .execute(
                    "UPDATE assets SET present=0 WHERE root_id=?1 AND seen<>?2 AND (?3 OR INSTR(SUBSTR(path,LENGTH(?4)+1),CHAR(92))=0)",
                    params![id, scan_id, recursive, format!("{}\\", folder.to_string_lossy().trim_end_matches('\\'))],
                )
                .map_err(storage)?;
        }
        transaction.commit().map_err(storage)?;
        let _ = progress.send(result.clone());
        Ok(Some(result))
    })
    .await
    .map_err(|_| "The library indexing worker stopped.")?
}

fn register_file(db: &Connection, chosen: &Path) -> Result<(), String> {
    let path = media::local_file(chosen)?;
    if path != chosen
        || !path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| {
                media::EXTENSIONS
                    .iter()
                    .chain(super::audio::EXTENSIONS)
                    .any(|allowed| allowed.eq_ignore_ascii_case(ext))
            })
    {
        return Err("Choose an ordinary supported video without links.".into());
    }
    let parent = path.parent().ok_or("The video folder was not found.")?;
    let anchor = open_directory(parent)?;
    let source = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&path)
        .map_err(io_error)?;
    let info = source.metadata().map_err(io_error)?;
    if !info.is_file() || info.file_attributes() & REPARSE_OR_OFFLINE != 0 {
        return Err("The source is offline or uses a filesystem link.".into());
    }
    let identity = stamp(&FileIdentity::from_file(&source).map_err(io_error)?)?;
    let path = path.to_str().ok_or("The video path is unsupported.")?;
    let name = chosen
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("The filename is unsupported.")?;
    let bytes = i64::try_from(info.len()).map_err(|_| "The source is too large.")?;
    let changed = db
        .execute(
            "UPDATE assets SET present=1,bytes=?2,
          details=CASE WHEN stamp=?3 THEN details ELSE NULL END,stamp=?3 WHERE path=?1",
            params![path, bytes, identity],
        )
        .map_err(storage)?;
    if changed != 0 {
        db.execute(
            "UPDATE roots SET stamp=?2 WHERE path=?1 AND id IN (SELECT id FROM file_roots)",
            params![path, directory_stamp(&anchor)?],
        )
        .map_err(storage)?;
        db.execute("DELETE FROM removed WHERE path=?1", [path])
            .map_err(storage)?;
        return Ok(());
    }
    let count: i64 = db
        .query_row("SELECT COUNT(*) FROM assets", [], |r| r.get(0))
        .map_err(storage)?;
    if count >= MAX_ASSETS {
        return Err("The Media Library entry limit was reached.".into());
    }
    let root = Uuid::new_v4().to_string();
    db.execute(
        "INSERT INTO roots(id,path,name,stamp) VALUES(?1,?2,?3,?4)",
        params![root, path, name, directory_stamp(&anchor)?],
    )
    .map_err(storage)?;
    db.execute("INSERT INTO file_roots(id) VALUES(?1)", [&root])
        .map_err(storage)?;
    db.execute(
        "INSERT INTO assets(id,root_id,path,name,bytes,stamp,seen,present)
         VALUES(?1,?2,?3,?4,?5,?6,'explicit',1)",
        params![
            Uuid::new_v4().to_string(),
            root,
            path,
            name,
            bytes,
            identity
        ],
    )
    .map_err(storage)?;
    Ok(())
}

#[tauri::command]
pub(crate) async fn library_import_files(
    download_id: Option<String>,
    window: WebviewWindow,
    app: State<'_, AppState>,
    library: State<'_, Library>,
    progress: Channel<Scan>,
) -> Result<Option<Scan>, String> {
    let worker = app.begin_work()?;
    let operation = library.begin()?;
    let (send, receive) = tokio::sync::oneshot::channel();

    let expected = if let Some(id) = download_id {
        let settings = app
            .settings
            .lock()
            .map_err(|_| "Local settings are unavailable.")?;
        let entry = settings
            .history
            .iter()
            .find(|entry| entry.id == id)
            .ok_or("The completed download is no longer in history.")?;
        Some(entry.path.clone())
    } else {
        None
    };
    let mut picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose videos for the Media Library")
        .add_filter("Video", media::EXTENSIONS)
        .add_filter("Audio", super::audio::EXTENSIONS);
    if let Some(path) = expected.as_ref() {
        let parent = path.parent().ok_or("The download folder is unavailable.")?;
        let local = open_directory(parent)?;
        drop(local);
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("The downloaded video is unavailable.")?;
        picker = picker.set_directory(parent).set_file_name(name);
        picker.pick_file(move |file| {
            let _ = send.send(file.map(|file| vec![file]));
        });
    } else {
        picker.pick_files(move |files| {
            let _ = send.send(files);
        });
    }
    let Some(files) = receive
        .await
        .map_err(|_| "The native file picker closed unexpectedly.")?
    else {
        return Ok(None);
    };
    if files.len() > 256 {
        return Err("Choose up to 256 files at a time.".into());
    }
    let path = library.database.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        let mut db = database(&path)?;
        let mut tx = db.transaction().map_err(storage)?;
        let mut result = Scan {
            visited: 0,
            videos: 0,
            skipped: 0,
            incomplete: false,
        };
        let deadline = Instant::now() + Duration::from_secs(30);
        for file in files {
            if operation.cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
                result.incomplete = true;
                break;
            }
            result.visited += 1;
            let mut insert = tx.savepoint().map_err(storage)?;
            match file
                .into_path()
                .map_err(|_| "Choose a local video.".to_owned())
                .and_then(|path| {
                    if expected.as_ref().is_some_and(|source| source != &path) {
                        return Err("Select the completed video shown in Download history.".into());
                    }
                    register_file(&insert, &path)
                }) {
                Ok(()) => {
                    insert.commit().map_err(storage)?;
                    result.videos += 1;
                }
                Err(_) => {
                    insert.rollback().map_err(storage)?;
                    result.skipped += 1;
                }
            }
            let _ = progress.send(result.clone());
        }
        tx.commit().map_err(storage)?;
        Ok(Some(result))
    })
    .await
    .map_err(|_| "The file import worker stopped.")?
}

fn relink_source(db: &Connection, id: Uuid, chosen: &Path) -> Result<(), String> {
    let (old_path, identity): (String,String) = db.query_row(
        "SELECT path,stamp FROM assets WHERE id=?1 AND NOT EXISTS(SELECT 1 FROM removed WHERE path=assets.path)",
        [id.to_string()], |row| Ok((row.get(0)?,row.get(1)?)),
    ).optional().map_err(storage)?.ok_or("This Library record is unavailable.")?;
    let canonical = media::local_file(chosen)?;
    if canonical != chosen {
        return Err("Choose the original video without filesystem links.".into());
    }
    let parent = canonical
        .parent()
        .ok_or("The file folder is unavailable.")?;
    let anchor = open_directory(parent)?;
    let file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(&canonical)
        .map_err(io_error)?;
    let info = file.metadata().map_err(io_error)?;
    if !info.is_file()
        || info.file_attributes() & REPARSE_OR_OFFLINE != 0
        || stamp(&FileIdentity::from_file(&file).map_err(io_error)?)? != identity
    {
        return Err("The selected file does not match the indexed source identity.".into());
    }
    if !chosen
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            media::EXTENSIONS
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(ext))
        })
    {
        return Err("Choose the original source with a supported video extension.".into());
    }
    let path = chosen.to_str().ok_or("The source path is unsupported.")?;
    let name = chosen
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("The filename is unsupported.")?;
    let exists: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM assets WHERE path=?1 AND id<>?2)",
            params![path, id.to_string()],
            |r| r.get(0),
        )
        .map_err(storage)?;
    if exists {
        return Err("This path belongs to another Library record.".into());
    }
    let root = Uuid::new_v4().to_string();
    db.execute("INSERT INTO roots(id,path,name,stamp) VALUES(?1,?2,?3,?4) ON CONFLICT(path) DO UPDATE SET stamp=excluded.stamp",
        params![root,path,name,directory_stamp(&anchor)?]).map_err(storage)?;
    let root: String = db
        .query_row("SELECT id FROM roots WHERE path=?1", [path], |r| r.get(0))
        .map_err(storage)?;
    db.execute("INSERT OR IGNORE INTO file_roots(id) VALUES(?1)", [&root])
        .map_err(storage)?;
    db.execute(
        "UPDATE assets SET root_id=?2,path=?3,name=?4,present=1,details=NULL WHERE id=?1",
        params![id.to_string(), root, path, name],
    )
    .map_err(storage)?;
    db.execute("DELETE FROM thumbnails WHERE asset_id=?1", [id.to_string()])
        .map_err(storage)?;
    db.execute("DELETE FROM removed WHERE path=?1", [path])
        .map_err(storage)?;
    if old_path != path {
        db.execute("DELETE FROM file_roots WHERE id IN (SELECT id FROM roots WHERE path=?1) AND id NOT IN (SELECT root_id FROM assets)", [&old_path]).map_err(storage)?;
        db.execute(
            "DELETE FROM roots WHERE path=?1 AND id NOT IN (SELECT root_id FROM assets)",
            [&old_path],
        )
        .map_err(storage)?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn library_relink(
    id: Uuid,
    window: WebviewWindow,
    app: State<'_, AppState>,
    library: State<'_, Library>,
) -> Result<bool, String> {
    let worker = app.begin_work()?;
    let operation = library.begin()?;
    let (send, receive) = tokio::sync::oneshot::channel();
    window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Relink the original video")
        .add_filter("Video", media::EXTENSIONS)
        .add_filter("Audio", super::audio::EXTENSIONS)
        .pick_file(move |file| {
            let _ = send.send(file);
        });
    let Some(file) = receive
        .await
        .map_err(|_| "The native file picker closed unexpectedly.")?
    else {
        return Ok(false);
    };
    let chosen = file.into_path().map_err(|_| "Choose a local video.")?;
    let path = library.database.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        if operation.cancel.load(Ordering::Acquire) {
            return Ok(false);
        }
        let mut db = database(&path)?;
        let transaction = db.transaction().map_err(storage)?;
        relink_source(&transaction, id, &chosen)?;
        transaction.commit().map_err(storage)?;
        Ok(true)
    })
    .await
    .map_err(|_| "The Library relink operation stopped.")?
}

#[tauri::command]
pub(crate) fn library_tag_selected(
    ids: Vec<Uuid>,
    tag: String,
    library: State<'_, Library>,
) -> Result<(), String> {
    let tag = tag.trim();
    if !(1..=256).contains(&ids.len())
        || tag.is_empty()
        || tag.chars().count() > 100
        || tag.contains(',')
        || tag.chars().any(char::is_control)
    {
        return Err(
            "Choose up to 256 records and enter one tag of up to 100 characters without commas."
                .into(),
        );
    }
    let _operation = library.begin()?;
    let mut db = database(&library.database)?;
    let transaction = db.transaction().map_err(storage)?;
    for id in ids {
        let previous: String = transaction.query_row(
            "SELECT tags FROM assets WHERE id=?1 AND NOT EXISTS(SELECT 1 FROM removed WHERE path=assets.path)",
            [id.to_string()], |row| row.get(0),
        ).optional().map_err(storage)?.ok_or("A selected Library record is unavailable.")?;
        if previous
            .split(',')
            .any(|value| value.trim().to_lowercase() == tag.to_lowercase())
        {
            continue;
        }
        let updated = if previous.is_empty() {
            tag.to_owned()
        } else {
            format!("{previous}, {tag}")
        };
        if updated.chars().count() > 100 {
            return Err("A selected record would exceed the 100-character tag limit.".into());
        }
        transaction
            .execute(
                "UPDATE assets SET tags=?2 WHERE id=?1",
                params![id.to_string(), updated],
            )
            .map_err(storage)?;
    }
    transaction.commit().map_err(storage)
}

#[tauri::command]
pub(crate) fn library_remove(ids: Vec<Uuid>, library: State<'_, Library>) -> Result<(), String> {
    if !(1..=256).contains(&ids.len()) {
        return Err("Select up to 256 library records.".into());
    }
    let _operation = library.begin()?;
    let mut db = database(&library.database)?;
    let transaction = db.transaction().map_err(storage)?;
    for id in ids {
        transaction
            .execute(
                "INSERT OR IGNORE INTO removed(path) SELECT path FROM assets WHERE id=?1",
                [id.to_string()],
            )
            .map_err(storage)?;
        transaction.execute("DELETE FROM thumbnails WHERE asset_id IN (SELECT a.id FROM assets a JOIN removed r ON r.path=a.path)", []).map_err(storage)?;
    }
    transaction.commit().map_err(storage)?;
    library_clear_preview(library);
    Ok(())
}

#[tauri::command]
pub(crate) fn library_clear_thumbnails(library: State<'_, Library>) -> Result<(), String> {
    let _operation = library.begin()?;
    database(&library.database)?
        .execute("DELETE FROM thumbnails", [])
        .map_err(storage)?;
    Ok(())
}

#[tauri::command]
pub(crate) fn library_cancel(library: State<'_, Library>) {
    library.cancel();
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", tag = "action")]
pub(crate) enum CollectionChange {
    Create { name: String },
    Rename { id: String, name: String },
    Delete { id: String },
    Add { id: String, assets: Vec<Uuid> },
    Remove { id: String, assets: Vec<Uuid> },
}

fn change_collection(db: &mut Connection, change: CollectionChange) -> Result<String, String> {
    let tx = db.transaction().map_err(storage)?;
    let name_parts = |raw: String| -> Result<(String, String), String> {
        let clean = raw.trim();
        if clean.is_empty() || clean.chars().count() > 100 || clean.chars().any(char::is_control) {
            return Err("Enter a collection name of 1 to 100 characters.".into());
        }
        Ok((clean.to_owned(), fold_search(clean)))
    };
    let key_available = |key: &str, id: &str| -> Result<(), String> {
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM collections WHERE name_key=?1 AND id<>?2)",
                params![key, id],
                |r| r.get(0),
            )
            .map_err(storage)?;
        if exists {
            return Err("A collection already has that name.".into());
        }
        Ok(())
    };
    let id = match change {
        CollectionChange::Create { name } => {
            let (name, key) = name_parts(name)?;
            let id = Uuid::new_v4().simple().to_string();
            key_available(&key, &id)?;
            let count: i64 = tx
                .query_row("SELECT COUNT(*) FROM collections", [], |r| r.get(0))
                .map_err(storage)?;
            if count >= 512 {
                return Err("The Library supports up to 512 collections.".into());
            }
            tx.execute(
                "INSERT INTO collections(id,name,name_key) VALUES(?1,?2,?3)",
                params![id, name, key],
            )
            .map_err(storage)?;
            id
        }
        CollectionChange::Rename { id, name } => {
            let (name, key) = name_parts(name)?;
            key_available(&key, &id)?;
            if tx
                .execute(
                    "UPDATE collections SET name=?2,name_key=?3 WHERE id=?1",
                    params![id, name, key],
                )
                .map_err(storage)?
                != 1
            {
                return Err("The collection is no longer available.".into());
            }
            id
        }
        CollectionChange::Delete { id } => {
            tx.execute("DELETE FROM collections WHERE id=?1", [&id])
                .map_err(storage)?;
            String::new()
        }
        CollectionChange::Add { id, assets } => {
            if !(1..=256).contains(&assets.len()) {
                return Err("Select up to 256 Library items.".into());
            }
            for asset in assets {
                tx.execute("INSERT OR IGNORE INTO collection_assets(collection_id,asset_id)
                 SELECT ?1,id FROM assets WHERE id=?2 AND NOT EXISTS(SELECT 1 FROM removed WHERE path=assets.path)",
                 params![id,asset.to_string()]).map_err(storage)?;
            }
            id
        }
        CollectionChange::Remove { id, assets } => {
            if !(1..=256).contains(&assets.len()) {
                return Err("Select up to 256 Library items.".into());
            }
            for asset in assets {
                tx.execute(
                    "DELETE FROM collection_assets WHERE collection_id=?1 AND asset_id=?2",
                    params![id, asset.to_string()],
                )
                .map_err(storage)?;
            }
            id
        }
    };
    tx.commit().map_err(storage)?;
    Ok(id)
}

#[tauri::command]
pub(crate) fn library_collection(
    change: CollectionChange,
    library: State<'_, Library>,
) -> Result<String, String> {
    let _operation = library.begin()?;
    change_collection(&mut database(&library.database)?, change)
}

#[tauri::command]
pub(crate) fn library_edit(
    id: Uuid,
    label: String,
    tags: String,
    favorite: bool,
    library: State<'_, Library>,
) -> Result<(), String> {
    let bound = |value: String| value.trim().chars().take(100).collect::<String>();
    database(&library.database)?
        .execute(
            "UPDATE assets SET label=?2,tags=?3,favorite=?4 WHERE id=?1",
            params![id.to_string(), bound(label), bound(tags), favorite],
        )
        .map_err(storage)?;
    Ok(())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AnalysisProgress {
    processed: usize,
    ready: usize,
    failed: usize,
    cancelled: bool,
    deferred: bool,
}

#[tauri::command]
pub(crate) async fn library_analyze(
    ids: Vec<Uuid>,
    thumbnail: bool,
    automatic: Option<bool>,
    progress: Channel<AnalysisProgress>,
    app: State<'_, AppState>,
    library: State<'_, Library>,
) -> Result<AnalysisProgress, String> {
    require_sequence_worker()?;
    if !(1..=40).contains(&ids.len()) {
        return Err("Choose up to 40 videos to process at once.".into());
    }
    let automatic = automatic.unwrap_or(false);
    let worker = if automatic {
        if app
            .workers
            .compare_exchange(0, 1, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Ok(AnalysisProgress {
                processed: 0,
                ready: 0,
                failed: 0,
                cancelled: false,
                deferred: true,
            });
        }
        let worker = crate::Worker(Arc::clone(&app.workers));
        if app.shutdown.load(Ordering::SeqCst) {
            return Err("XEN is closing.".into());
        }
        worker
    } else {
        app.begin_work()?
    };
    let operation = library.begin()?;
    let path = library.database.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let worker = worker;
        let catalog = Library {
            database: path,
            active: operation.active.clone(),
            preview: Mutex::new(None),
            audio_preview: Mutex::new(None),
        };
        let db = database(&catalog.database)?;
        let mut result = AnalysisProgress {
            processed: 0,
            ready: 0,
            failed: 0,
            cancelled: false,
            deferred: false,
        };
        let deadline = Instant::now() + Duration::from_secs(90);
        for id in ids {
            if operation.cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
                result.cancelled = true;
                break;
            }
            let Ok((source, fingerprint, hold)) = catalog.resolve(id) else {
                result.processed += 1;
                result.failed += 1;
                let _ = progress.send(result.clone());
                continue;
            };
            let bytes = hold.metadata().map_err(io_error)?.len();
            let key = id.to_string();
            let stamp = stamp(&fingerprint)?;
            if automatic && worker.0.load(Ordering::Acquire) > 1 {
                result.deferred = true;
                break;
            }
            let analysis = if super::audio::is_audio(&source) {
                super::audio::library_metadata(&source, bytes, &operation.cancel)
                    .map(|meta| (meta, None))
            } else {
                media::library_metadata(&source, bytes, &operation.cancel)
                    .map(|(meta, stream)| (meta, Some(stream)))
            };
            if operation.cancel.load(Ordering::Acquire) {
                result.cancelled = true;
                break;
            }
            result.processed += 1;
            match analysis {
                Ok((details, stream)) => {
                    let json = serde_json::to_string(&details)
                        .map_err(|_| "Could not store media details.")?;
                    db.execute(
                        "UPDATE assets SET details=?2 WHERE id=?1 AND stamp=?3",
                        params![key, json, stamp],
                    )
                    .map_err(storage)?;
                    if let Some(stream) = stream {
                        if thumbnail && !has_thumbnail(&db, &key, &stamp)? {
                            match media::library_thumbnail_stream(
                                &source,
                                &format!("0:{stream}"),
                                &operation.cancel,
                            ) {
                                Ok(jpeg) if !operation.cancel.load(Ordering::Acquire) => {
                                    save_thumbnail(&db, &key, &stamp, &jpeg)?;
                                }
                                _ if operation.cancel.load(Ordering::Acquire) => {
                                    result.cancelled = true;
                                    break;
                                }
                                _ => {
                                    result.failed += 1;
                                    let _ = progress.send(result.clone());
                                    continue;
                                }
                            }
                        }
                    }
                    result.ready += 1;
                }
                Err(_) => result.failed += 1,
            }
            let _ = progress.send(result.clone());
        }
        Ok(result)
    })
    .await
    .map_err(|_| "The Library analysis worker stopped.")?
}

fn has_thumbnail(db: &Connection, id: &str, stamp: &str) -> Result<bool, String> {
    let cached: Option<Vec<u8>> = db
        .query_row(
            "SELECT jpeg FROM thumbnails WHERE asset_id=?1 AND stamp=?2 AND length(jpeg)<=32768",
            params![id, stamp],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage)?;
    Ok(cached.as_deref().is_some_and(valid_thumbnail))
}

fn save_thumbnail(db: &Connection, id: &str, stamp: &str, bytes: &[u8]) -> Result<(), String> {
    if !valid_thumbnail(bytes) {
        return Err("The worker returned an invalid thumbnail.".into());
    }
    let mut command = db
        .prepare(
            "INSERT INTO thumbnails(asset_id,stamp,jpeg) VALUES(?1,?2,?3)
         ON CONFLICT(asset_id) DO UPDATE SET stamp=excluded.stamp,jpeg=excluded.jpeg",
        )
        .map_err(storage)?;
    let guard = db.unchecked_transaction().map_err(storage)?;
    command
        .execute(params![id, stamp, bytes])
        .map_err(storage)?;
    guard
        .execute(
            "DELETE FROM thumbnails WHERE asset_id IN (
        SELECT t.asset_id FROM thumbnails t JOIN assets a ON a.id=t.asset_id
        WHERE t.asset_id<>?1 ORDER BY (t.stamp=a.stamp AND a.present=1),t.rowid LIMIT
        MAX(0,(SELECT COUNT(*) FROM thumbnails)-1024))",
            [id],
        )
        .map_err(storage)?;
    guard.commit().map_err(storage)
}

fn valid_thumbnail(data: &[u8]) -> bool {
    if data.len() > 32768 || !data.starts_with(&[0xff, 0xd8]) || !data.ends_with(&[0xff, 0xd9]) {
        return false;
    }
    let mut pos = 2;
    let mut frame = false;
    while pos + 4 <= data.len() && data[pos] == 0xff {
        let marker = data[pos + 1];
        let length = usize::from(u16::from_be_bytes([data[pos + 2], data[pos + 3]]));
        if length < 2 || pos + 2 + length > data.len() {
            return false;
        }
        if marker == 0xda {
            return frame && pos + 2 + length < data.len() - 2;
        }
        if matches!(marker, 0xc0 | 0xc1 | 0xc2) && length >= 8 {
            let h = u16::from_be_bytes([data[pos + 5], data[pos + 6]]);
            let w = u16::from_be_bytes([data[pos + 7], data[pos + 8]]);
            frame = (1..=192).contains(&w) && (1..=108).contains(&h);
        }
        pos += 2 + length;
    }
    false
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Preview {
    pub(crate) url: String,
    pub(crate) details: media::Media,
    pub(crate) thumbnail_available: bool,
}

#[tauri::command]
pub(crate) async fn library_preview(
    id: Uuid,
    app: State<'_, AppState>,
    library: State<'_, Library>,
    studio: State<'_, Studio>,
) -> Result<Preview, String> {
    prepare_preview(id, &app, &library, &studio).await
}

pub(crate) async fn prepare_preview(
    id: Uuid,
    app: &AppState,
    library: &Library,
    studio: &Studio,
) -> Result<Preview, String> {
    require_sequence_worker()?;
    let worker = app.begin_work()?;
    let operation = library.begin()?;
    let (path, identity, hold) = library.resolve(id)?;
    let cache = studio.preview_cache.clone();
    let cancel = operation.cancel.clone();
    let identity_stamp = stamp(&identity)?;
    let database_path = library.database.clone();
    if super::audio::is_audio(&path) {
        let bytes = std::fs::metadata(&path).map_err(|_| "Could not measure the audio file.")?.len();
        let metadata = super::audio::library_metadata(&path, bytes, &cancel)?;
        if cancel.load(Ordering::Acquire) {
            return Err("Preview cancelled.".into());
        }
        {
            let db = database(&database_path)?;
            let key = id.to_string();
            let details = serde_json::to_string(&metadata).map_err(|_| "Could not record preview details.")?;
            db.execute("UPDATE assets SET details=?2 WHERE id=?1 AND stamp=?3", params![key, details, identity_stamp]).map_err(storage)?;
        }
        drop(hold);
        let thumbnail_available = {
            let db = database(&database_path)?;
            has_thumbnail(&db, &id.to_string(), &identity_stamp)?
        };
        *library.preview.lock().map_err(|_| "Library preview state is unavailable.")? = None;
        *library.audio_preview.lock().map_err(|_| "Library preview state is unavailable.")? = Some((id, path));
        let _ = worker;
        return Ok(Preview { url: format!("http://xen-preview.localhost/{id}"), details: metadata, thumbnail_available });
    }
    let (asset, thumbnail_available) = tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        let _hold = hold;
        let asset = media::inspect(&path, Some(&identity), &cache, &cancel)?;
        if cancel.load(Ordering::Acquire) {
            return Err("Preview cancelled.".into());
        }
        let db = database(&database_path)?;
        let key = id.to_string();
        let details =
            serde_json::to_string(&asset.media).map_err(|_| "Could not record preview details.")?;
        db.execute(
            "UPDATE assets SET details=?2 WHERE id=?1 AND stamp=?3",
            params![key, details, identity_stamp],
        )
        .map_err(storage)?;
        let thumbnail = has_thumbnail(&db, &key, &identity_stamp)?;
        Ok::<_, String>((asset, thumbnail))
    })
    .await
    .map_err(|_| "The Library preview worker stopped.")??;
    if operation.cancel.load(Ordering::Acquire) {
        return Err("Preview cancelled.".into());
    }
    let response = Preview {
        url: format!("http://xen-preview.localhost/{}", asset.id),
        details: asset.media.clone(),
        thumbnail_available,
    };
    *library
        .preview
        .lock()
        .map_err(|_| "Library preview state is unavailable.")? = Some(Arc::new(asset));
    if let Ok(mut audio) = library.audio_preview.lock() {
        *audio = None;
    }
    Ok(response)
}

#[tauri::command]
pub(crate) fn library_clear_preview(library: State<'_, Library>) {
    if let Ok(mut preview) = library.preview.lock() {
        *preview = None;
    }
    if let Ok(mut preview) = library.audio_preview.lock() {
        *preview = None;
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Duplicates {
    compared: usize,
    names: Vec<String>,
    aliases: Vec<String>,
    incomplete: bool,
}

fn digest(
    mut file: File,
    byte_limit: u64,
    cancel: &AtomicBool,
    deadline: Instant,
) -> Result<[u8; 32], String> {
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    let mut received = 0;
    loop {
        if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
            return Err("File comparison stopped before completion.".into());
        }
        let length = file.read(&mut buffer).map_err(io_error)?;
        if length == 0 {
            break;
        }
        received += length as u64;
        if received > byte_limit {
            return Err("File size changed during comparison.".into());
        }
        hash.update(&buffer[..length]);
    }
    if received != byte_limit {
        return Err("File size changed during comparison.".into());
    }
    Ok(hash.finalize().into())
}

fn cached_digest(
    db: &Connection,
    id: &str,
    stamp: &str,
    file: File,
    size: u64,
    cancel: &AtomicBool,
    deadline: Instant,
) -> Result<[u8; 32], String> {
    let cached:Option<Vec<u8>>=db.query_row(
        "SELECT sha256 FROM content_hashes WHERE asset_id=?1 AND stamp=?2 AND length(sha256)=32",
        params![id,stamp], |row|row.get(0),
    ).optional().map_err(storage)?;
    if let Some(bytes) = cached.and_then(|value| value.try_into().ok()) {
        return Ok(bytes);
    }
    let result = digest(file, size, cancel, deadline)?;
    if !cancel.load(Ordering::Acquire) {
        db.execute(
            "INSERT INTO content_hashes(asset_id,stamp,sha256) VALUES(?1,?2,?3)
            ON CONFLICT(asset_id) DO UPDATE SET stamp=excluded.stamp,sha256=excluded.sha256",
            params![id, stamp, result.as_slice()],
        )
        .map_err(storage)?;
    }
    Ok(result)
}

#[tauri::command]
pub(crate) async fn library_duplicates(
    id: Uuid,
    app: State<'_, AppState>,
    library: State<'_, Library>,
) -> Result<Duplicates, String> {
    const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
    const MAX_READ_BYTES: u64 = 512 * 1024 * 1024;
    let worker = app.begin_work()?;
    let operation = library.begin()?;
    let path = library.database.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        let catalog = Library { database: path, active: operation.active.clone(), preview: Mutex::new(None), audio_preview: Mutex::new(None) };
        let (_, reference_identity, file) = catalog.resolve(id)?;
        let size = file.metadata().map_err(io_error)?.len();
        if size == 0 || size > MAX_FILE_BYTES { return Err("Exact comparison supports files up to 64 MiB.".into()); }
        let limit = (MAX_READ_BYTES / size - 1).min(32) as usize;
        let mut db = database(&catalog.database)?;
        let mut statement = db.prepare("SELECT id,name FROM assets WHERE present=1 AND bytes=?1 AND id<>?2 AND NOT EXISTS(SELECT 1 FROM removed WHERE path=assets.path) ORDER BY id LIMIT ?3")
            .map_err(storage)?;
        let candidates = statement.query_map(params![size as i64, id.to_string(), limit as i64 + 1], |r|
            Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?))).map_err(storage)?
            .collect::<Result<Vec<_>, _>>().map_err(storage)?;
        let deadline = Instant::now() + Duration::from_secs(25);
        let reference_stamp = stamp(&reference_identity)?;
        let reference = cached_digest(&db,&id.to_string(),&reference_stamp,file,size,&operation.cancel,deadline)?;

        let mut pairs=Vec::new();
        let mut result = Duplicates{compared:0,names:Vec::new(),aliases:Vec::new(),incomplete:candidates.len()>limit};
        for (peer,name) in candidates.into_iter().take(limit) {
            if operation.cancel.load(Ordering::Acquire) || Instant::now()>=deadline { result.incomplete=true; break; }
            let candidate = Uuid::parse_str(&peer).ok().and_then(|id| catalog.resolve(id).ok());
            let Some((_,identity,file)) = candidate else {result.incomplete=true; continue};
            if identity == reference_identity {
                result.aliases.push(name);
                pairs.push((peer, stamp(&identity)?, "alias"));
                continue;
            }
            match cached_digest(&db,&peer,&stamp(&identity)?,file,size,&operation.cancel,deadline) {
                Ok(hash) => { result.compared += 1; if hash == reference {
                    result.names.push(name); pairs.push((peer,stamp(&identity)?,"exact"));
                } }
                Err(_) => result.incomplete = true,
            }
        }
        if !operation.cancel.load(Ordering::Acquire) {
            drop(statement);
            let tx = db.transaction().map_err(storage)?;
            for (peer, peer_stamp, kind) in pairs {
                tx.execute("INSERT OR REPLACE INTO duplicate_matches(asset_id,peer,stamp,peer_stamp,kind)
                    SELECT ?1,?2,?3,?4,?5 WHERE (SELECT COUNT(*) FROM duplicate_matches)<32768
                    OR EXISTS(SELECT 1 FROM duplicate_matches WHERE asset_id=?1 AND peer=?2)",
                    params![id.to_string(),peer,reference_stamp,peer_stamp,kind]).map_err(storage)?;
            }
            tx.commit().map_err(storage)?;
        }
        Ok(result)

    }).await.map_err(|_|"The file comparison worker stopped.")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_migrates_preserves_memberships_and_rejects_legacy_writers() {
        for legacy_has_import_dates in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let file = temp.path().join("media-library.sqlite3");
            let legacy = Connection::open(&file).unwrap();
            legacy.execute_batch(LEGACY_CATALOG_SCHEMA).unwrap();
            legacy
                .execute(
                    "INSERT INTO roots VALUES('root','fixture','Fixture','identity')",
                    [],
                )
                .unwrap();
            let asset = Uuid::new_v4();
            legacy.execute("INSERT INTO assets(id,root_id,path,name,bytes,stamp,seen,present,favorite,label,tags,collection)
                VALUES(?1,'root','fixture/clip','雨 ÉTÉ.mp4',15,'{}','1',1,1,'Keepsake','Tag','Café')",[asset.to_string()]).unwrap();
            if !legacy_has_import_dates {
                legacy
                    .execute_batch("DROP TRIGGER asset_imported; DROP TABLE import_dates;")
                    .unwrap();
            }
            let mut db = database(&file).unwrap();
            let groups: i64 = db
                .query_row("SELECT COUNT(*) FROM collection_assets", [], |r| r.get(0))
                .unwrap();
            assert_eq!(groups, 1);
            let date: i64 = db
                .query_row("SELECT COUNT(*) FROM import_dates", [], |r| r.get(0))
                .unwrap();
            assert_eq!(date, i64::from(legacy_has_import_dates));
            assert!(legacy
                .execute("UPDATE assets SET label='old overwrite'", [])
                .is_err());
            let group = change_collection(
                &mut db,
                CollectionChange::Create {
                    name: "再生 Clips".into(),
                },
            )
            .unwrap();
            change_collection(
                &mut db,
                CollectionChange::Add {
                    id: group.clone(),
                    assets: vec![asset],
                },
            )
            .unwrap();
            let visible = catalog_snapshot(
                &file,
                "e\u{301}te\u{301}".into(),
                true,
                group.clone(),
                0,
                None,
            )
            .unwrap();
            assert_eq!(visible.rows.len(), 1);
            assert_eq!(visible.rows[0].label, "Keepsake");
            assert_eq!(visible.rows[0].collection_ids.len(), 2);
            let sql_like = "Tag'); DROP TABLE assets; --";
            db.execute("UPDATE assets SET tags=?1", [sql_like]).unwrap();
            assert_eq!(
                catalog_snapshot(&file, sql_like.into(), false, String::new(), 0, None)
                    .unwrap()
                    .rows
                    .len(),
                1
            );
            change_collection(
                &mut db,
                CollectionChange::Rename {
                    id: group.clone(),
                    name: "Clips revisados".into(),
                },
            )
            .unwrap();
            assert_eq!(
                catalog_snapshot(&file, "revisados".into(), false, String::new(), 0, None)
                    .unwrap()
                    .rows
                    .len(),
                1
            );
            change_collection(
                &mut db,
                CollectionChange::Remove {
                    id: group.clone(),
                    assets: vec![asset],
                },
            )
            .unwrap();
            assert!(
                catalog_snapshot(&file, String::new(), false, group.clone(), 0, None)
                    .unwrap()
                    .rows
                    .is_empty()
            );
            change_collection(&mut db, CollectionChange::Delete { id: group }).unwrap();
            let reopened =
                catalog_snapshot(&file, String::new(), true, String::new(), 0, None).unwrap();
            assert_eq!(reopened.rows[0].collection_ids.len(), 1);
            assert_eq!(reopened.collections[0].name, "Café");
            assert_eq!(
                db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
                    .unwrap(),
                "ok"
            );
        }
    }

    #[test]
    #[ignore = "requires verified disposable 0.1.20 and 0.1.21 catalogs"]
    fn migrate_actual_prior_catalog_copies() {
        for key in ["XEN_LEGACY_020_DB", "XEN_LEGACY_021_DB"] {
            let path = PathBuf::from(std::env::var_os(key).unwrap());
            let old = Connection::open(&path).unwrap();
            let records = old
                .query_row("SELECT COUNT(*) FROM assets", [], |r| r.get::<_, i64>(0))
                .unwrap();
            let images = old
                .query_row("SELECT COUNT(*) FROM thumbnails", [], |r| {
                    r.get::<_, i64>(0)
                })
                .unwrap();
            let tags = old
                .query_row("SELECT COUNT(*) FROM assets WHERE tags<>''", [], |r| {
                    r.get::<_, i64>(0)
                })
                .unwrap();
            let db = database(&path).unwrap();
            assert_eq!(
                db.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                    .unwrap(),
                1
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM assets", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                records
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM thumbnails", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                images
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM assets WHERE tags<>''", [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                tags
            );
            assert_eq!(
                db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
                    .unwrap(),
                "ok"
            );
            assert!(old.execute("DELETE FROM thumbnails", []).is_err());
            println!("{key}: preserved {records} sources, {images} thumbnails, {tags} tagged rows; integrity ok, legacy write refused");
        }
    }

    #[test]
    fn browsing_reads_committed_rows_while_a_catalog_batch_runs() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("media-library.sqlite3");
        let mut writer = database(&path).unwrap();
        writer
            .execute(
                "INSERT INTO roots VALUES('root','fixture','Fixture','identity')",
                [],
            )
            .unwrap();
        let tx = writer.transaction().unwrap();
        tx.execute(
            "INSERT INTO assets(id,root_id,path,name,bytes,stamp,seen,present)
            VALUES('asset','root','fixture/clip','clip.mp4',10,'{}','1',1)",
            [],
        )
        .unwrap();
        let start = Instant::now();
        assert!(
            catalog_snapshot(&path, String::new(), false, String::new(), 0, None)
                .unwrap()
                .rows
                .is_empty()
        );
        let elapsed = start.elapsed();
        tx.commit().unwrap();
        assert_eq!(
            catalog_snapshot(&path, "clip".into(), false, String::new(), 0, None)
                .unwrap()
                .rows
                .len(),
            1
        );
        println!(
            "Catalog browse during open write: {} us; committed result visible after publication",
            elapsed.as_micros()
        );
    }

    #[test]
    fn migration_failure_leaves_unmigrated_version() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("media-library.sqlite3");
        let db = Connection::open(&file).unwrap();
        db.execute("CREATE TABLE collection_assets (sentinel TEXT)", [])
            .unwrap();
        assert!(database(&file).is_err());
        assert_eq!(
            db.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            0
        );
        assert!(db.prepare("SELECT * FROM collections").is_err());
        db.execute("DROP TABLE collection_assets", []).unwrap();
        assert!(database(&file).is_ok());
    }

    #[test]
    #[ignore = "child process for an interrupted catalog transaction"]
    fn library_crash_child() {
        let root = PathBuf::from(std::env::var_os("XEN_CRASH_FIXTURE").unwrap());
        let mut db = database(&root.join("media-library.sqlite3")).unwrap();
        let tx = db.transaction().unwrap();
        tx.execute("UPDATE assets SET label='uncommitted'", [])
            .unwrap();
        fs::write(root.join("checkpoint"), "transaction open").unwrap();
        std::thread::sleep(Duration::from_secs(30));
        panic!("controller did not terminate the fixture");
    }

    #[test]
    fn catalog_reopens_twice_after_process_termination_during_write() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("media-library.sqlite3");
        let db = database(&path).unwrap();
        db.execute(
            "INSERT INTO roots VALUES('root','fixture','Fixture','identity')",
            [],
        )
        .unwrap();
        db.execute(
            "INSERT INTO assets(id,root_id,path,name,bytes,stamp,seen,present,label)
           VALUES('asset','root','fixture/clip','fixture.mp4',20,'{}','1',1,'committed')",
            [],
        )
        .unwrap();
        drop(db);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "studio::library::tests::library_crash_child",
            ])
            .env("XEN_CRASH_FIXTURE", temp.path())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(8);
        while !temp.path().join("checkpoint").exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(temp.path().join("checkpoint").exists());
        for _ in 0..2 {
            let db = database(&path).unwrap();
            assert_eq!(
                db.query_row("SELECT label FROM assets", [], |r| r.get::<_, String>(0))
                    .unwrap(),
                "committed"
            );
            assert_eq!(
                db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
                    .unwrap(),
                "ok"
            );
            assert_eq!(
                db.query_row("SELECT COUNT(*) FROM assets", [], |r| r.get::<_, i64>(0))
                    .unwrap(),
                1
            );
        }
    }

    #[cfg(feature = "studio-appcontainer")]
    #[test]
    #[ignore = "requires isolated ARM64 media worker and generated clips"]
    fn native_studio_library_staged_processing_benchmark() {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let proxies = root.join("proxies");
        fs::create_dir(&proxies).unwrap();
        let tools = crate::engine::Tools::detect().unwrap();
        let cases = [
            ("six.mp4", "6", "320x180", false),
            ("ten.mp4", "10", "180x320", true),
            ("thirty.mp4", "30", "240x240", false),
        ];
        for (name, seconds, size, audio) in cases {
            let mut command = std::process::Command::new(tools.root.join("ffmpeg.exe"));
            command.args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                &format!("testsrc2=duration={seconds}:size={size}:rate=24"),
            ]);
            if audio {
                command.args([
                    "-f",
                    "lavfi",
                    "-i",
                    &format!("sine=frequency=440:duration={seconds}"),
                    "-c:a",
                    "aac",
                ]);
            }
            assert!(command
                .args([
                    "-c:v",
                    "libx264",
                    "-threads",
                    "1",
                    "-preset",
                    "ultrafast",
                    "-pix_fmt",
                    "yuv420p"
                ])
                .arg(root.join(name))
                .status()
                .unwrap()
                .success());
        }
        let _broker = super::super::worker::enable_in_fixture(&root);
        let cancel = AtomicBool::new(false);
        let db = database(&root.join("media-library.sqlite3")).unwrap();
        for (name, seconds, _, audio) in cases {
            let path = root.join(name);
            let bytes = fs::metadata(&path).unwrap().len();
            let identity = FileIdentity::read(&path).unwrap();
            let before = digest(
                File::open(&path).unwrap(),
                bytes,
                &cancel,
                Instant::now() + Duration::from_secs(5),
            )
            .unwrap();
            register_file(&db, &path).unwrap();
            let elapsed = Instant::now();
            let (media, stream) = media::library_metadata(&path, bytes, &cancel).unwrap();
            let probe_ms = elapsed.elapsed().as_millis();
            assert_eq!(media.audio_codec.is_some(), audio);
            let expected = seconds.parse::<i64>().unwrap() * 1_000_000;
            assert!((media.duration_us - expected).abs() < 100_000);
            assert!(fs::read_dir(&proxies).unwrap().next().is_none());
            let elapsed = Instant::now();
            let jpeg =
                media::library_thumbnail_stream(&path, &format!("0:{stream}"), &cancel).unwrap();
            assert!(valid_thumbnail(&jpeg));
            let jpeg_ms = elapsed.elapsed().as_millis();
            let id: String = db
                .query_row(
                    "SELECT id FROM assets WHERE path=?1",
                    [path.to_str().unwrap()],
                    |r| r.get(0),
                )
                .unwrap();
            let fingerprint = stamp(&identity).unwrap();
            assert!(save_thumbnail(&db, &id, &fingerprint, &[0xff, 0xd8, 0xff, 0xd9]).is_err());
            save_thumbnail(&db, &id, &fingerprint, &jpeg).unwrap();
            assert!(has_thumbnail(&db, &id, &fingerprint).unwrap());
            assert!(!has_thumbnail(&db, &id, "stale").unwrap());
            let elapsed = Instant::now();
            let asset = media::inspect(&path, Some(&identity), &proxies, &cancel).unwrap();
            let proxy_ms = elapsed.elapsed().as_millis();
            let proxy_bytes = fs::metadata(&asset.preview).unwrap().len();
            assert_eq!(
                digest(
                    File::open(&path).unwrap(),
                    bytes,
                    &cancel,
                    Instant::now() + Duration::from_secs(5)
                )
                .unwrap(),
                before
            );
            println!("{name} source={bytes}: header={probe_ms} ms direct JPEG={jpeg_ms} ms/{} bytes, full owned proxy={proxy_ms} ms/{proxy_bytes} bytes",jpeg.len());
        }
    }

    #[cfg(feature = "studio-appcontainer")]
    #[test]
    #[ignore = "requires the ARM64 AppContainer worker"]
    fn native_studio_library_containers_and_invalid_media() {
        let tmp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let tools = crate::engine::Tools::detect().unwrap();
        let ffmpeg = tools.root.join("ffmpeg.exe");
        let codec_cases = [
            ("Café mov.mov", "libx264", "yuv420p", "mov"),
            ("短編 webm.webm", "libsvtav1", "yuv420p", "webm"),
            ("Bracket [a] & avi.avi", "mpeg4", "yuv420p", "avi"),
        ];
        for (name, codec, pixel_format, _) in codec_cases {
            let result = std::process::Command::new(&ffmpeg)
                .args([
                    "-v",
                    "error",
                    "-nostdin",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=duration=2:size=160x90:rate=24",
                    "-c:v",
                    codec,
                    "-pix_fmt",
                    pixel_format,
                    "-threads",
                    "1",
                ])
                .arg(root.join(name))
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
        }
        let broker = super::super::worker::enable_in_fixture(&root);
        let cancel = AtomicBool::new(false);
        let db = database(&root.join("media-library.sqlite3")).unwrap();
        for (name, _, _, format) in codec_cases {
            let path = root.join(name);
            register_file(&db, &path).unwrap();
            let before = fs::read(&path).unwrap();
            let (info, stream) =
                media::library_metadata(&path, before.len() as u64, &cancel).unwrap();
            assert!(info
                .container
                .as_deref()
                .unwrap()
                .split(',')
                .any(|candidate| candidate == format));
            assert_eq!((info.width, info.height), (160, 90));
            let jpeg =
                media::library_thumbnail_stream(&path, &format!("0:{stream}"), &cancel).unwrap();
            assert!(valid_thumbnail(&jpeg));
            assert_eq!(fs::read(&path).unwrap(), before);
            println!(
                "{format}: isolated metadata and {}-byte JPEG verified",
                jpeg.len()
            );
        }
        let malformed = root.join("malformed.mp4");
        fs::write(&malformed, b"disposable non-media payload").unwrap();
        let first = fs::read(root.join(codec_cases[0].0)).unwrap();
        let truncated = root.join("truncated.mov");
        fs::write(&truncated, &first[..64]).unwrap();
        for candidate in [&malformed, &truncated] {
            let before = fs::read(candidate).unwrap();
            assert!(media::library_metadata(candidate, before.len() as u64, &cancel).is_err());
            assert_eq!(fs::read(candidate).unwrap(), before);
        }
        cancel.store(true, Ordering::Release);
        assert!(
            media::library_metadata(&root.join(codec_cases[0].0), first.len() as u64, &cancel)
                .is_err()
        );
        drop(broker);
    }

    #[test]
    fn catalog_persists_identity_and_rejects_changed_files() {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let directory = root.join("fixture");
        fs::create_dir(&directory).unwrap();
        let file = directory.join("雨.mp4");
        fs::write(&file, b"fixture bytes").unwrap();
        let library = Library::new(&root);
        let db = database(&library.database).unwrap();
        let parent = open_directory(&directory).unwrap();
        db.execute(
            "INSERT INTO roots VALUES('r',?1,'Fixture',?2)",
            params![
                directory.to_str().unwrap(),
                directory_stamp(&parent).unwrap()
            ],
        )
        .unwrap();
        let operation = library.begin().unwrap();
        assert!(library.begin().is_err());
        let progress = Channel::new(|_| Ok(()));
        let mut scan = ScanContext {
            db: &db,
            root_id: "r",
            scan_id: "scan",
            cancel: &operation.cancel,
            deadline: Instant::now() + Duration::from_secs(1),
            progress: &progress,
            result: Scan {
                visited: 0,
                videos: 0,
                skipped: 0,
                incomplete: false,
            },
            total: 0,
            recursive: true,
        };
        scan.walk(&directory, 0).unwrap();
        assert_eq!(scan.result.videos, 1);
        let id: String = db
            .query_row("SELECT id FROM assets", [], |row| row.get(0))
            .unwrap();
        let id = Uuid::parse_str(&id).unwrap();
        drop(db);
        assert!(library.resolve(id).is_ok());
        fs::write(&file, b"unapproved changed bytes").unwrap();
        assert!(library.resolve(id).is_err());
        library.cancel();
        assert!(operation.cancel.load(Ordering::Acquire));
        drop(operation);
        assert!(library.begin().is_ok());
    }

    #[cfg(feature = "studio-appcontainer")]
    #[test]
    #[ignore = "requires the isolated ARM64 worker and generated Studio fixture"]
    fn native_studio_library_preview_and_index_scale() {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let directory = root.join("fixture");
        let cache = root.join("proxy");
        fs::create_dir(&directory).unwrap();
        fs::create_dir(&cache).unwrap();
        let source = directory.join("preview.mkv");
        fs::copy(std::env::var_os("XEN_STUDIO_TEST_INPUT").unwrap(), &source).unwrap();
        let original = FileIdentity::read(&source).unwrap();
        let _broker = super::super::worker::enable_in_fixture(&root);
        let mut db = database(&root.join("media-library.sqlite3")).unwrap();
        let parent = open_directory(&directory).unwrap();
        db.execute(
            "INSERT INTO roots VALUES('r',?1,'Fixture',?2)",
            params![
                directory.to_str().unwrap(),
                directory_stamp(&parent).unwrap()
            ],
        )
        .unwrap();
        let cancel = AtomicBool::new(false);
        let progress = Channel::new(|_| Ok(()));
        let mut count = 1;
        for expected in [100, 1000, 10_000] {
            for number in count..expected {
                fs::write(
                    directory.join(format!("catalog-{number:05}.mp4")),
                    b"catalog fixture",
                )
                .unwrap();
            }
            let started = Instant::now();
            let transaction = db.transaction().unwrap();
            let mut scan = ScanContext {
                db: &transaction,
                root_id: "r",
                scan_id: "fixture",
                cancel: &cancel,
                deadline: started + Duration::from_secs(120),
                progress: &progress,
                result: Scan {
                    visited: 0,
                    videos: 0,
                    skipped: 0,
                    incomplete: false,
                },
                total: if count == 1 { 0 } else { count },
                recursive: true,
            };
            scan.walk(&directory, 0).unwrap();
            assert!(!scan.result.incomplete);
            assert_eq!(i64::from(scan.result.videos), expected);
            transaction.commit().unwrap();
            let scan_ms = started.elapsed().as_millis();
            let search = Instant::now();
            let row_count: i64 = db.query_row(
                "SELECT COUNT(*) FROM (SELECT id FROM assets ORDER BY name COLLATE NOCASE,id LIMIT ?1)",
                [PAGE], |row| row.get(0)
            ).unwrap();
            assert_eq!(row_count, PAGE);
            let matches: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM assets WHERE INSTR(LOWER(name), ?1)>0",
                    [format!("catalog-{:05}.mp4", expected - 1)],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(matches, 1);
            println!(
                "{expected} assets indexed in {scan_ms} ms; page and search in {} ms",
                search.elapsed().as_millis()
            );
            count = expected;
        }
        let library = Library::new(&root);
        let id = db
            .query_row("SELECT id FROM assets WHERE name='preview.mkv'", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap();
        let (path, identity, _hold) = library.resolve(Uuid::parse_str(&id).unwrap()).unwrap();
        let asset = media::inspect(&path, Some(&identity), &cache, &cancel).unwrap();
        let jpeg = media::library_thumbnail(&asset.preview, &cancel).unwrap();
        assert!(jpeg.len() <= 32 * 1024);
        assert!(jpeg.starts_with(&[0xff, 0xd8]));
        assert!(FileIdentity::read(&path).unwrap() == original);
        println!("Isolated Library probe, owned proxy and bounded JPEG passed.");
    }

    #[cfg(feature = "studio-appcontainer")]
    #[test]
    #[ignore = "requires generated local footage and the AppContainer worker"]
    fn native_studio_library_real_media_benchmark() {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let cache = root.join("proxies");
        fs::create_dir(&cache).unwrap();
        let fixtures = PathBuf::from(std::env::var_os("XEN_STUDIO_TEST_FIXTURE").unwrap());
        let mut db = database(&root.join("media-library.sqlite3")).unwrap();
        let mut paths = ["Audio.mkv", "Silent.mkv", "Debug.mp4"]
            .into_iter()
            .map(|name| {
                let file = root.join(name);
                fs::copy(fixtures.join(name), &file).unwrap();
                file
            })
            .collect::<Vec<_>>();
        let portrait = root.join("Portrait.mp4");
        let tools = crate::engine::Tools::detect().unwrap();
        let generated = std::process::Command::new(tools.root.join("ffmpeg.exe"))
            .args([
                "-v",
                "error",
                "-nostdin",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=duration=6:size=180x320:rate=24",
                "-c:v",
                "libx264",
                "-threads",
                "1",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&portrait)
            .status()
            .unwrap();
        assert!(generated.success());
        paths.push(portrait);
        let _broker = super::super::worker::enable_in_fixture(&root);
        let cancel = AtomicBool::new(false);
        let started = Instant::now();
        let tx = db.transaction().unwrap();
        for path in &paths {
            register_file(&tx, path).unwrap();
        }
        tx.commit().unwrap();
        println!(
            "Indexed {} actual videos in {} ms",
            paths.len(),
            started.elapsed().as_millis()
        );
        let library = Library::new(&root);
        let mut jpg_total = 0;
        for path in &paths {
            let id: String = db
                .query_row(
                    "SELECT id FROM assets WHERE path=?1",
                    [path.to_str().unwrap()],
                    |row| row.get(0),
                )
                .unwrap();
            let id = Uuid::parse_str(&id).unwrap();
            let (path, original, _hold) = library.resolve(id).unwrap();
            let bytes = fs::metadata(&path).unwrap().len();
            let start = Instant::now();
            let hash = digest(
                File::open(&path).unwrap(),
                bytes,
                &cancel,
                start + Duration::from_secs(5),
            )
            .unwrap();
            let hash_us = start.elapsed().as_micros();
            let start = Instant::now();
            let asset = media::inspect(&path, Some(&original), &cache, &cancel).unwrap();
            let inspect = start.elapsed().as_millis();
            let start = Instant::now();
            let jpg = media::library_thumbnail(&asset.preview, &cancel).unwrap();
            let thumb = start.elapsed().as_millis();
            let filename = path.file_name().unwrap().to_string_lossy();
            match filename.as_ref() {
                "Audio.mkv" => {
                    assert!(asset.media.audio_codec.is_some());
                    assert!(asset.media.audio_channels.unwrap_or_default() > 0);
                    assert!(asset.media.audio_sample_rate.unwrap_or_default() > 0);
                }
                "Silent.mkv" => assert!(asset.media.audio_codec.is_none()),
                "Portrait.mp4" => assert!(asset.media.width < asset.media.height),
                _ => {}
            }
            assert!(asset.media.container.is_some());
            assert!(jpg.len() <= 32768);
            assert!(jpg.starts_with(&[0xff, 0xd8]) && jpg.ends_with(&[0xff, 0xd9]));
            jpg_total += jpg.len();
            db.execute(
                "INSERT INTO thumbnails(asset_id,stamp,jpeg) VALUES(?1,?2,?3)",
                params![id.to_string(), stamp(&original).unwrap(), jpg],
            )
            .unwrap();
            let after = digest(
                File::open(&path).unwrap(),
                bytes,
                &cancel,
                Instant::now() + Duration::from_secs(5),
            )
            .unwrap();
            assert_eq!(after, hash);
            println!("{filename} source={bytes} bytes; SHA-256 {hash_us} us; probe and owned preview {inspect} ms; thumbnail {thumb} ms");
        }
        let count: i64 = db
            .query_row("SELECT SUM(LENGTH(jpeg)) FROM thumbnails", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, jpg_total as i64);
        let healthy: String = db
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(healthy, "ok");
        println!(
            "SQLite bytes={} cached JPEG bytes={jpg_total}, all source SHA-256 hashes unchanged",
            fs::metadata(&library.database).unwrap().len()
        );
    }

    #[cfg(feature = "studio-appcontainer")]
    #[test]
    #[ignore = "requires a generated Windows junction fixture"]
    fn native_studio_library_junction_and_mid_scan_cancel() {
        let root = dunce::canonicalize(std::env::var_os("XEN_LIBRARY_TEST_TREE").unwrap()).unwrap();
        let approved = root.join("approved");
        let outside = root.join("outside").join("private.mp4");
        let original = fs::read(&outside).unwrap();
        let mut db = database(&root.join("library-safety.sqlite3")).unwrap();
        let anchor = open_directory(&approved).unwrap();
        db.execute(
            "INSERT INTO roots(id,path,name,stamp) VALUES('r',?1,'Fixture',?2)",
            params![
                approved.to_str().unwrap(),
                directory_stamp(&anchor).unwrap()
            ],
        )
        .unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let after_progress = Arc::clone(&cancel);
        let notices = Channel::new(move |_| {
            after_progress.store(true, Ordering::Release);
            Ok(())
        });
        let tx = db.transaction().unwrap();
        let start = Instant::now();
        let mut scan = ScanContext {
            db: &tx,
            root_id: "r",
            scan_id: "interrupted",
            cancel: &cancel,
            deadline: start + Duration::from_secs(5),
            progress: &notices,
            result: Scan {
                visited: 0,
                videos: 0,
                skipped: 0,
                incomplete: false,
            },
            total: 0,
            recursive: true,
        };
        scan.walk(&approved, 0).unwrap();
        assert_eq!(scan.result.videos, 25);
        assert!(scan.result.incomplete);
        tx.commit().unwrap();
        let after_cancel: i64 = db
            .query_row("SELECT COUNT(*) FROM assets", [], |r| r.get(0))
            .unwrap();
        assert_eq!(after_cancel, 25);
        cancel.store(false, Ordering::Release);
        let progress = Channel::new(|_| Ok(()));
        let tx = db.transaction().unwrap();
        let mut scan = ScanContext {
            db: &tx,
            root_id: "r",
            scan_id: "retry",
            cancel: &cancel,
            deadline: Instant::now() + Duration::from_secs(5),
            progress: &progress,
            result: Scan {
                visited: 0,
                videos: 0,
                skipped: 0,
                incomplete: false,
            },
            total: 25,
            recursive: true,
        };
        scan.walk(&approved, 0).unwrap();
        assert_eq!(scan.result.videos, 40);
        assert_eq!(scan.result.skipped, 1);
        tx.commit().unwrap();
        let final_count: i64 = db
            .query_row("SELECT COUNT(*) FROM assets", [], |r| r.get(0))
            .unwrap();
        assert_eq!(final_count, 40);
        let outside_rows: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM assets WHERE name='private.mp4'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(outside_rows, 0);
        assert!(register_file(&db, &approved.join("link").join("private.mp4")).is_err());
        assert_eq!(fs::read(&outside).unwrap(), original);
        let integrity: String = db
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
        println!("Cancellation committed 25 completed rows. A retry indexed exactly 40 ordinary fixtures and skipped the junction. Outside source unchanged.");
    }

    #[test]
    fn scoped_file_import_repeats_and_relinks_without_touching_sources() {
        let tmp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let input = root.join("picked.mp4");
        let neighbor = root.join("neighbor.mp4");
        let moved = root.join("moved.mp4");
        fs::write(&input, b"picked bytes").unwrap();
        fs::write(&neighbor, b"other bytes!").unwrap();
        let library = Library::new(&root);
        let mut db = database(&library.database).unwrap();
        let tx = db.transaction().unwrap();
        register_file(&tx, &input).unwrap();
        register_file(&tx, &input).unwrap();
        tx.commit().unwrap();
        let (id, count): (String, i64) = db
            .query_row("SELECT MIN(id),COUNT(*) FROM assets", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(count, 1);
        let id = Uuid::parse_str(&id).unwrap();
        assert!(library.resolve(id).unwrap().0 == input);
        assert!(relink_source(&db, id, &neighbor).is_err());
        db.execute(
            "UPDATE assets SET label='A label', favorite=1 WHERE id=?1",
            [id.to_string()],
        )
        .unwrap();
        fs::rename(&input, &moved).unwrap();
        assert!(library.resolve(id).is_err());
        let tx = db.transaction().unwrap();
        relink_source(&tx, id, &moved).unwrap();
        tx.commit().unwrap();
        assert!(library.resolve(id).unwrap().0 == moved);
        assert_eq!(fs::read(&moved).unwrap(), b"picked bytes");
        assert_eq!(fs::read(&neighbor).unwrap(), b"other bytes!");
        let label: String = db
            .query_row(
                "SELECT label FROM assets WHERE id=?1",
                [id.to_string()],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(label, "A label");
        db.execute(
            "INSERT INTO removed(path) VALUES(?1)",
            [moved.to_str().unwrap()],
        )
        .unwrap();
        assert!(library.resolve(id).is_err());
        assert_eq!(fs::read(&moved).unwrap(), b"picked bytes");
        let tx = db.transaction().unwrap();
        register_file(&tx, &moved).unwrap();
        tx.rollback().unwrap();
        assert!(library.resolve(id).is_err());
        let tx = db.transaction().unwrap();
        register_file(&tx, &moved).unwrap();
        tx.commit().unwrap();
        assert!(library.resolve(id).is_ok());
        let integrity: String = db
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
    }

    #[test]
    fn exact_digest_observes_limit_and_cancellation() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        use std::io::Write;
        write!(file, "fixture").unwrap();
        let open = || File::open(file.path()).unwrap();
        let no = AtomicBool::new(false);
        let yes = AtomicBool::new(true);
        let deadline = Instant::now() + Duration::from_secs(2);
        assert_eq!(
            digest(open(), 7, &no, deadline).unwrap(),
            Sha256::digest(b"fixture").as_slice()
        );
        assert!(digest(open(), 4, &no, deadline).is_err());
        assert!(digest(open(), 7, &yes, deadline).is_err());
    }
}

#[cfg(test)]
#[test]
#[ignore = "prepares explicitly authorized disposable desktop QA data"]
fn mission024_register_audio_desktop_fixture() {
    let folder = PathBuf::from(std::env::var_os("XEN_024_QA_FIXTURE_DIR").unwrap());
    assert!(folder.starts_with(std::env::temp_dir()));
    assert!(folder
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap()
        .starts_with("XEN-024-Seed-"));
    let wav = folder.join("Narration Tone.wav");
    let path = folder.join("media-library.sqlite3");
    let catalog = database(&path).unwrap();
    register_file(&catalog, &wav).unwrap();
    let (id, name): (String, String) = catalog
        .query_row(
            "SELECT id,name FROM assets WHERE path=?1",
            [wav.to_str().unwrap()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    let fixture = Library {
        database: path,
        active: Arc::new(Mutex::new(None)),
        preview: Mutex::new(None),
        audio_preview: Mutex::new(None),
    };
    assert_eq!(name, "Narration Tone.wav");
    assert_eq!(
        fixture.resolve(Uuid::parse_str(&id).unwrap()).unwrap().0,
        wav
    );
}
