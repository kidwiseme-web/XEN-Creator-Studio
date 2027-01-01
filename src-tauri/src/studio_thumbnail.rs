//! Thumbnail files made from a video frame or an imported image.
//! Studio and Post both use these commands. Files are saved in the XEN app data folder.

use super::{choose, media, Studio};
use crate::{engine::Tools, process};
use base64::Engine as _;
use serde::Serialize;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Duration,
};
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

const MAX_FRAME_MS: u64 = 12 * 60 * 60 * 1000;
const MAX_IMAGE_BYTES: u64 = 30 * 1024 * 1024;
const PREVIEW_BYTES: u64 = 6 * 1024 * 1024;
const MAX_WIDTH: u32 = 1280;
const MAX_OVERLAY_BYTES: usize = 8 * 1024 * 1024;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Thumbnail {
    path: String,
    preview: String,
    width: Option<u32>,
    height: Option<u32>,
    bytes: u64,
    source: String,
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn file_label(stem: &str, fallback: &str) -> String {
    let clean: String = stem
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
        .take(40)
        .collect();
    if clean.is_empty() {
        fallback.to_string()
    } else {
        clean
    }
}

fn output_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "Could not find the XEN data folder.")?
        .join("thumbnails");
    fs::create_dir_all(&root).map_err(|_| "Could not prepare the thumbnail folder.")?;
    Ok(root)
}

fn preview_data(path: &Path) -> String {
    if fs::metadata(path).map_or(true, |meta| meta.len() > PREVIEW_BYTES) {
        return String::new();
    }
    let Ok(bytes) = fs::read(path) else {
        return String::new();
    };
    let mime = match extension(path).as_str() {
        "png" => "image/png",
        "webp" => "image/webp",
        _ => "image/jpeg",
    };
    format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

fn dimensions(tools: &Tools, file: &Path) -> Option<(u32, u32)> {
    let mut output = String::new();
    let args: Vec<String> = [
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=width,height",
        "-of",
        "csv=p=0:s=x",
    ]
    .iter()
    .map(|part| part.to_string())
    .chain([file.to_string_lossy().into_owned()])
    .collect();
    process::run(
        &tools.root.join("ffprobe.exe"),
        &args,
        &AtomicBool::new(false),
        Some(Duration::from_secs(15)),
        |line| {
            if output.is_empty() {
                output = line.trim().to_string();
            }
        },
    )
    .ok()?;
    let (width, height) = output.split_once('x')?;
    Some((width.trim().parse().ok()?, height.trim().parse().ok()?))
}

fn describe(tools: Option<&Tools>, path: &Path, source: &str) -> Thumbnail {
    let bytes = fs::metadata(path).map_or(0, |meta| meta.len());
    let size = tools.and_then(|tools| dimensions(tools, path));
    Thumbnail {
        path: path.to_string_lossy().into_owned(),
        preview: preview_data(path),
        width: size.map(|value| value.0),
        height: size.map(|value| value.1),
        bytes,
        source: source.to_string(),
    }
}

fn extract_frame(video: &Path, at_us: i64, dest: &Path) -> Result<(), String> {
    if at_us < 0 {
        return Err("Choose a time at or after 0 seconds.".into());
    }
    if !video.is_file() {
        return Err("Choose a video file first.".into());
    }
    let ext = extension(video);
    if !media::EXTENSIONS.contains(&ext.as_str()) {
        return Err(
            "Choose a supported video file (MP4, MOV, MKV, WebM, AVI, MTS or M2TS).".into(),
        );
    }
    let tools = Tools::detect()?;
    let directory = tempfile::tempdir().map_err(|_| "Could not prepare thumbnail storage.")?;
    let temp = directory.path().join("frame.jpg");
    let seconds = format!("{:.3}", at_us as f64 / 1_000_000.0);
    let filter = format!("scale='min({MAX_WIDTH},iw)':-2");
    let args: Vec<String> = [
        "-v", "error", "-nostdin", "-y", "-ss", &seconds, "-i",
    ]
    .iter()
    .map(|part| part.to_string())
    .chain([video.to_string_lossy().into_owned()])
    .chain(
        [
            "-an", "-frames:v", "1", "-vf", &filter, "-q:v", "2", "-f", "image2", "-update", "1",
        ]
        .iter()
        .map(|part| part.to_string()),
    )
    .chain([temp.to_string_lossy().into_owned()])
    .collect();
    process::run(
        &tools.root.join("ffmpeg.exe"),
        &args,
        &AtomicBool::new(false),
        Some(Duration::from_secs(30)),
        |_| {},
    )
    .map_err(|_| {
        "Could not read a frame from this video. Check that the file plays and try another time."
            .to_string()
    })?;
    if fs::metadata(&temp).map_or(true, |meta| meta.len() == 0) {
        return Err("Could not read a frame at that time. Choose a time inside the video.".into());
    }
    fs::copy(&temp, dest).map_err(|_| "Could not save the thumbnail file.")?;
    Ok(())
}

fn convert_image(source: &Path, dest: &Path) -> Result<(), String> {
    let tools = Tools::detect()?;
    let args: Vec<String> = [
        "-v", "error", "-nostdin", "-y", "-i",
    ]
    .iter()
    .map(|part| part.to_string())
    .chain([source.to_string_lossy().into_owned()])
    .chain(
        ["-frames:v", "1", "-q:v", "2", "-f", "image2", "-update", "1"]
            .iter()
            .map(|part| part.to_string()),
    )
    .chain([dest.to_string_lossy().into_owned()])
    .collect();
    process::run(
        &tools.root.join("ffmpeg.exe"),
        &args,
        &AtomicBool::new(false),
        Some(Duration::from_secs(30)),
        |_| {},
    )
    .map_err(|_| "Could not read this image file. Choose a PNG, JPG or WebP image.".to_string())?;
    if fs::metadata(dest).map_or(true, |meta| meta.len() == 0) {
        return Err("Could not read this image file. Choose a PNG, JPG or WebP image.".into());
    }
    Ok(())
}

fn valid_image_magic(source: &Path, ext: &str) -> Result<bool, String> {
    let mut file = fs::File::open(source).map_err(|_| "The image file could not be read.")?;
    let mut head = [0u8; 8];
    let count = file
        .read(&mut head)
        .map_err(|_| "The image file could not be read.")?;
    let head = &head[..count];
    Ok(match ext {
        "png" => head.starts_with(&[0x89, b'P', b'N', b'G']),
        "jpg" | "jpeg" => head.starts_with(&[0xff, 0xd8]),
        _ => false,
    })
}

fn import_image(app: &AppHandle, source: &Path) -> Result<Thumbnail, String> {
    if !source.is_file() {
        return Err("Choose an image file first.".into());
    }
    let ext = extension(source);
    if !media::composition::IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        return Err("Choose a PNG, JPG or WebP image.".into());
    }
    let meta = fs::metadata(source).map_err(|_| "The image file could not be read.")?;
    if meta.len() == 0 || meta.len() > MAX_IMAGE_BYTES {
        return Err("Choose an image file up to 30 MB.".into());
    }
    let root = output_root(app)?;
    let stem = file_label(
        source.file_stem().and_then(|value| value.to_str()).unwrap_or(""),
        "image",
    );
    let dest = if ext == "webp" {
        let dest = root.join(format!("custom-{stem}.jpg"));
        convert_image(source, &dest)?;
        dest
    } else {
        if !valid_image_magic(source, &ext)? {
            return Err("The file is not a valid PNG or JPG image.".into());
        }
        let dest = root.join(format!("custom-{stem}.{ext}"));
        fs::copy(source, &dest).map_err(|_| "Could not save the thumbnail file.")?;
        dest
    };
    let tools = Tools::detect().ok();
    Ok(describe(tools.as_ref(), &dest, "image"))
}

fn frame_thumbnail(app: &AppHandle, source: PathBuf, at_us: i64, time_ms: u64) -> Result<Thumbnail, String> {
    let root = output_root(app)?;
    let stem = file_label(
        source.file_stem().and_then(|value| value.to_str()).unwrap_or(""),
        "video",
    );
    let dest = root.join(format!("{stem}-frame-{time_ms}.jpg"));
    extract_frame(&source, at_us, &dest)?;
    let tools = Tools::detect().ok();
    Ok(describe(tools.as_ref(), &dest, "frame"))
}

fn save_overlay(app: &AppHandle, image: &str, name: &str) -> Result<Thumbnail, String> {
    let encoded = image
        .strip_prefix("data:image/png;base64,")
        .ok_or("The thumbnail preview is not a PNG image.")?;
    if encoded.is_empty() || encoded.len() > MAX_OVERLAY_BYTES / 3 * 4 + 4 {
        return Err("The thumbnail image is too large to save.".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| "The thumbnail preview could not be read.")?;
    if bytes.is_empty()
        || bytes.len() > MAX_OVERLAY_BYTES
        || !bytes.starts_with(&[0x89, b'P', b'N', b'G'])
    {
        return Err("The thumbnail preview could not be read.".into());
    }
    let root = output_root(app)?;
    let stem = file_label(name, "thumbnail");
    let dest = root.join(format!("overlay-{stem}.png"));
    fs::write(&dest, &bytes).map_err(|_| "Could not save the thumbnail file.")?;
    let tools = Tools::detect().ok();
    Ok(describe(tools.as_ref(), &dest, "overlay"))
}

/// Save a thumbnail with a title drawn on it. The image comes from a preview as a PNG data URL.
#[tauri::command]
pub(crate) async fn thumbnail_save_overlay(
    app: AppHandle,
    image: String,
    name: String,
) -> Result<Thumbnail, String> {
    let name: String = name
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
        .take(40)
        .collect();
    tauri::async_runtime::spawn_blocking(move || save_overlay(&app, &image, &name))
        .await
        .map_err(|_| "The thumbnail worker stopped.".to_string())?
}

/// Make a thumbnail from a frame of a video file at an absolute time.
#[tauri::command]
pub(crate) async fn thumbnail_video_frame(
    app: AppHandle,
    video: String,
    time_ms: u64,
) -> Result<Thumbnail, String> {
    if time_ms > MAX_FRAME_MS {
        return Err("Choose a frame time of 12 hours or less.".into());
    }
    let source = PathBuf::from(video);
    tauri::async_runtime::spawn_blocking(move || {
        frame_thumbnail(&app, source, time_ms as i64 * 1000, time_ms)
    })
    .await
    .map_err(|_| "The thumbnail worker stopped.".to_string())?
}

/// Make a thumbnail from the selected Studio clip. The time starts at the clip trim start.
#[tauri::command]
pub(crate) async fn studio_thumbnail_frame(
    app: AppHandle,
    studio: State<'_, Studio>,
    offset_ms: u64,
) -> Result<Thumbnail, String> {
    if offset_ms > MAX_FRAME_MS {
        return Err("Choose a frame time of 12 hours or less.".into());
    }
    let (source, start_us, end_us) = studio.thumbnail_source()?;
    let offset_us = offset_ms as i64 * 1000;
    if offset_us >= end_us - start_us {
        return Err("Choose a time inside the selected clip.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        frame_thumbnail(&app, source, start_us + offset_us, offset_ms)
    })
    .await
    .map_err(|_| "The thumbnail worker stopped.".to_string())?
}

/// Save an image file as a thumbnail in the XEN thumbnail folder.
#[tauri::command]
pub(crate) async fn thumbnail_import_image(
    app: AppHandle,
    path: String,
) -> Result<Thumbnail, String> {
    let source = PathBuf::from(path);
    tauri::async_runtime::spawn_blocking(move || import_image(&app, &source))
        .await
        .map_err(|_| "The thumbnail worker stopped.".to_string())?
}

/// Open a file picker for an image and save the chosen image as a thumbnail.
#[tauri::command]
pub(crate) async fn thumbnail_pick_image(
    window: WebviewWindow,
    app: AppHandle,
) -> Result<Option<Thumbnail>, String> {
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose a thumbnail image")
        .add_filter("Images", media::composition::IMAGE_EXTENSIONS);
    let Some(path) = choose(picker, false).await? else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || import_image(&app, &path))
        .await
        .map_err(|_| "The thumbnail worker stopped.".to_string())?
        .map(Some)
}

/// Open a file picker for a video and return its path. Post uses it to pick a frame.
#[tauri::command]
pub(crate) async fn thumbnail_pick_video(
    window: WebviewWindow,
) -> Result<Option<String>, String> {
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose a video for the thumbnail")
        .add_filter("Video", media::EXTENSIONS);
    Ok(choose(picker, false)
        .await?
        .map(|path| path.to_string_lossy().into_owned()))
}
