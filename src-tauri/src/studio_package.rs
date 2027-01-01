//! Video packaging check for the Post page.
//! FFprobe reads the exported video so Post can compare it with platform needs.

use super::{choose, media};
use crate::{engine::Tools, process};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Duration,
};
use tauri::WebviewWindow;
use tauri_plugin_dialog::DialogExt;

const MAX_CHECK_BYTES: u64 = 20 * 1024 * 1024 * 1024;
const READ_ERROR: &str = "Could not read this video file. Check that the file is complete and plays.";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VideoCheck {
    path: String,
    name: String,
    width: u32,
    height: u32,
    duration_ms: u64,
    bytes: u64,
    video_codec: String,
    audio_codec: Option<String>,
}

fn parse_check(path: &Path, output: &str, file_bytes: u64) -> Result<VideoCheck, String> {
    let value: serde_json::Value =
        serde_json::from_str(output.trim()).map_err(|_| READ_ERROR.to_string())?;
    let streams = value["streams"].as_array().ok_or(READ_ERROR)?;
    let video = streams
        .iter()
        .find(|stream| stream["codec_type"] == "video")
        .ok_or("This file has no video track. Choose an exported video.")?;
    let width = video["width"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .filter(|value| *value > 0)
        .ok_or("The video width is not valid.")?;
    let height = video["height"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .filter(|value| *value > 0)
        .ok_or("The video height is not valid.")?;
    // Phone videos can store a rotation. Report the width and height as they play.
    let rotation = video["side_data_list"]
        .as_array()
        .and_then(|list| {
            list.iter()
                .find_map(|item| item["rotation"].as_f64().or_else(|| item["rotation"].as_str().and_then(|text| text.trim().parse().ok())))
        })
        .or_else(|| {
            video["tags"]["rotate"]
                .as_str()
                .and_then(|text| text.trim().parse().ok())
        })
        .unwrap_or(0.0);
    let turn = (rotation.abs().round() as i64) % 180 == 90;
    let (width, height) = if turn { (height, width) } else { (width, height) };
    let seconds = value["format"]["duration"]
        .as_str()
        .and_then(|text| text.parse::<f64>().ok())
        .or_else(|| value["format"]["duration"].as_f64())
        .filter(|value| value.is_finite() && *value > 0.0)
        .ok_or("The video duration is not valid.")?;
    let duration_ms = (seconds * 1000.0).round() as u64;
    let bytes = value["format"]["size"]
        .as_str()
        .and_then(|text| text.parse::<u64>().ok())
        .unwrap_or(file_bytes);
    let video_codec = video["codec_name"].as_str().unwrap_or("unknown").to_string();
    let audio_codec = streams
        .iter()
        .find(|stream| stream["codec_type"] == "audio")
        .and_then(|stream| stream["codec_name"].as_str())
        .map(|value| value.to_string());
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("video")
        .to_string();
    Ok(VideoCheck {
        path: path.to_string_lossy().into_owned(),
        name,
        width,
        height,
        duration_ms,
        bytes,
        video_codec,
        audio_codec,
    })
}

fn inspect(path: &Path) -> Result<VideoCheck, String> {
    if !path.is_file() {
        return Err("Choose an exported video file first.".into());
    }
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !media::EXTENSIONS.contains(&ext.as_str()) {
        return Err(
            "Choose a supported video file (MP4, MOV, MKV, WebM, AVI, MTS or M2TS).".into(),
        );
    }
    let meta = fs::metadata(path).map_err(|_| "The video file could not be read.")?;
    if meta.len() == 0 || meta.len() > MAX_CHECK_BYTES {
        return Err("Choose a video file up to 20 GB.".into());
    }
    let tools = Tools::detect()?;
    let mut output = String::new();
    let args: Vec<String> = [
        "-v",
        "error",
        "-show_entries",
        "stream=codec_type,codec_name,width,height:stream_tags=rotate:stream_side_data=rotation:format=duration,size",
        "-of",
        "json",
    ]
    .iter()
    .map(|part| part.to_string())
    .chain([path.to_string_lossy().into_owned()])
    .collect();
    process::run(
        &tools.root.join("ffprobe.exe"),
        &args,
        &AtomicBool::new(false),
        Some(Duration::from_secs(30)),
        |line| {
            if output.len() < 64 * 1024 {
                output.push_str(line);
                output.push('\n');
            }
        },
    )
    .map_err(|_| READ_ERROR.to_string())?;
    parse_check(path, &output, meta.len())
}

/// Open a file picker for an exported video to check.
#[tauri::command]
pub(crate) async fn post_pick_video(window: WebviewWindow) -> Result<Option<String>, String> {
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Choose the exported video to check")
        .add_filter("Video", media::EXTENSIONS);
    Ok(choose(picker, false)
        .await?
        .map(|path| path.to_string_lossy().into_owned()))
}

/// Check an exported video file against platform needs.
#[tauri::command]
pub(crate) async fn post_check_video(path: String) -> Result<VideoCheck, String> {
    tauri::async_runtime::spawn_blocking(move || inspect(&PathBuf::from(path)))
        .await
        .map_err(|_| "The video check stopped.".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_check_swaps_rotated_phone_video() {
        let json = r#"{"streams":[{"codec_type":"video","codec_name":"h264","width":1920,"height":1080,"side_data_list":[{"rotation":-90}]},{"codec_type":"audio","codec_name":"aac"}],"format":{"duration":"12.500000","size":"2048000"}}"#;
        let check = parse_check(Path::new("C:/videos/reel.mp4"), json, 1).unwrap();
        assert_eq!((check.width, check.height), (1080, 1920));
        assert_eq!(check.duration_ms, 12500);
        assert_eq!(check.bytes, 2048000);
        assert_eq!(check.video_codec, "h264");
        assert_eq!(check.audio_codec.as_deref(), Some("aac"));
        assert_eq!(check.name, "reel.mp4");
    }

    #[test]
    fn video_check_reports_plain_wide_video_and_rejects_bad_files() {
        let json = r#"{"streams":[{"codec_type":"video","codec_name":"vp9","width":1280,"height":720}],"format":{"duration":"3","size":"1024"}}"#;
        let check = parse_check(Path::new("wide.webm"), json, 1).unwrap();
        assert_eq!((check.width, check.height), (1280, 720));
        assert_eq!(check.audio_codec, None);
        assert!(parse_check(Path::new("x.mp4"), "not json", 1).is_err());
        assert!(parse_check(Path::new("x.mp4"), r#"{"streams":[]}"#, 1).is_err());
        assert!(parse_check(
            Path::new("x.mp4"),
            r#"{"streams":[{"codec_type":"video","width":640,"height":360}],"format":{"duration":"0"}}"#,
            1
        )
        .is_err());
    }
}
