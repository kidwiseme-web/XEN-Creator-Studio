use crate::{
    network::{self, Gateway},
    process::{run, CANCELLED},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    ffi::OsStr,
    fs,
    os::windows::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
    process::ExitStatus,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
#[cfg(test)]
use tempfile::TempDir;
use url::Url;
use uuid::Uuid;
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};

const LOCAL_MEDIA_FORMATS: &str =
    "mov,matroska,webm,avi,ogg,mpegts,mpeg,mpegvideo,asf,flv,live_flv,mp3,wav,flac,aac,ac3,aiff";
const LOCAL_FFMPEG_INPUTS: &str =
    "ffmpeg_i:-protocol_whitelist file,pipe -format_whitelist mov,matroska,webm,avi,ogg,mpegts,mpeg,mpegvideo,asf,flv,live_flv,mp3,wav,flac,aac,ac3,aiff";

#[derive(Clone)]
pub(crate) struct Tools {
    pub root: PathBuf,
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
    pub ytdlp: PathBuf,
    pub deno: PathBuf,
    #[cfg(test)]
    allow_fixture: bool,
    pub cookies: Option<PathBuf>,
}

impl Tools {
    pub(crate) fn ffmpeg_path(&self) -> PathBuf {
        self.ffmpeg.clone()
    }

    pub(crate) fn ffprobe_path(&self) -> PathBuf {
        self.ffprobe.clone()
    }

    pub(crate) fn ytdlp_path(&self) -> PathBuf {
        self.ytdlp.clone()
    }
}

impl Tools {
    #[cfg(test)]
    pub(crate) fn fixture() -> Result<Self, String> {
        let mut tools = Self::detect()?;
        tools.allow_fixture = true;
        Ok(tools)
    }

    pub fn detect() -> Result<Self, String> {
        let resolve = |id: &str| {
            crate::tooling::resolve_engine_tool(id)
                .ok_or_else(|| crate::tooling::missing_engine_error(id))
        };
        let ffmpeg = resolve("ffmpeg")?;
        let ffprobe = resolve("ffprobe")?;
        let ytdlp = resolve("yt-dlp")?;
        let deno = resolve("deno")?;
        let root = ffmpeg
            .parent()
            .ok_or("Could not locate the FFmpeg folder.")?
            .canonicalize()
            .map_err(|e| format!("Could not access the media tools folder. {e}"))?;
        Ok(Self {
            root,
            ffmpeg,
            ffprobe,
            ytdlp,
            deno,
            #[cfg(test)]
            allow_fixture: false,
            cookies: None,
        })
    }

    pub(crate) fn with_cookies(mut self, cookies: Option<PathBuf>) -> Self {
        self.cookies = cookies;
        self
    }

    fn gateway(&self, url: &Url) -> Result<Option<Gateway>, String> {
        #[cfg(test)]
        if self.allow_fixture && url.scheme() == "http" && url.host_str() == Some("127.0.0.1") {
            return Ok(None);
        }
        network::validate_public_https(url)?;
        Gateway::start().map(Some)
    }

    fn arguments(&self, gateway: Option<&Gateway>) -> Vec<String> {
        let mut args = strings(&[
            "--ignore-config",
            "--no-plugin-dirs",
            "--no-cache-dir",
            "--no-remote-components",
            "--no-js-runtimes",
            "--downloader",
            "native",
            "--downloader-args",
            LOCAL_FFMPEG_INPUTS,
            "--postprocessor-args",
            LOCAL_FFMPEG_INPUTS,
            "--no-playlist",
            "--playlist-items",
            "1",
            "--no-warnings",
            "--socket-timeout",
            "20",
            "--retries",
            "2",
            "--fragment-retries",
            "2",
            "--retry-sleep",
            "http:exp=1:4",
            "--retry-sleep",
            "fragment:exp=1:4",
            "--abort-on-unavailable-fragments",
            "--no-colors",
            "--encoding",
            "utf-8",
            "--ffmpeg-location",
        ]);
        args.push(self.root.to_string_lossy().into_owned());
        if let Some(cookies) = &self.cookies {
            args.extend([
                "--cookies".into(),
                cookies.to_string_lossy().into_owned(),
            ]);
        }
        if let Some(gateway) = gateway {
            args.extend(["--proxy".into(), gateway.proxy_url()]);
            args.extend([
                "--js-runtimes".into(),
                format!("deno:{}", self.deno.display()),
            ]);
        }
        args
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Media {
    pub(crate) title: String,
    pub(crate) duration: Option<f64>,
    pub(crate) thumbnail: Option<String>,
    pub(crate) platform: String,
    resolutions: Vec<u64>,
    formats: Vec<AvailableFormat>,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
struct AvailableFormat {
    height: Option<u64>,
    container: String,
    video_codec: String,
    audio_codec: String,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Mode {
    Best,
    Mp4,
    Mp3,
    M4a,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Progress {
    phase: &'static str,
    downloaded: Option<u64>,
    total: Option<u64>,
    estimate: bool,
    speed: Option<f64>,
}

#[derive(Debug)]
pub(crate) struct Verified {
    pub path: PathBuf,
    pub title: String,
    pub duration: f64,
    pub container: String,
    pub size: u64,
}

pub(crate) fn validate_url(input: &str) -> Result<Url, String> {
    let input = input.trim();
    if input.len() > 8192 || input.chars().any(char::is_control) {
        return Err("Enter a valid HTTP or HTTPS link.".into());
    }
    let url = Url::parse(input).map_err(|_| "Enter a complete HTTP or HTTPS link.")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Enter an HTTP or HTTPS link without embedded credentials.".into());
    }
    Ok(url)
}

pub(crate) fn analyze(tools: &Tools, input: &str, cancel: &AtomicBool) -> Result<Media, String> {
    let url = validate_url(input)?;
    let gateway = tools.gateway(&url)?;
    let mut args = tools.arguments(gateway.as_ref());
    args.extend(strings(&["--skip-download", "--dump-single-json", "--"]));
    args.push(url.to_string());
    let mut output = String::new();
    run(
        &tools.ytdlp_path(),
        &args,
        cancel,
        Some(Duration::from_secs(100)),
        |line| {
            if line.starts_with('{') {
                output = line.to_owned();
            }
        },
    )
    .map_err(|error| network_error(error, gateway.as_ref()))?;
    let data: Value = serde_json::from_str(&output)
        .map_err(|_| "The site returned unreadable media information.")?;
    // yt-dlp can still return a one-item playlist when analyzing a collection URL.
    let data = if let Some(entries) = data["entries"].as_array() {
        entries.first().ok_or("The link has no available videos.")?
    } else {
        &data
    };
    let title = data["title"]
        .as_str()
        .ok_or("The link has no available video title.")?;
    if data["is_live"].as_bool() == Some(true)
        || data["live_status"].as_str() == Some("is_upcoming")
    {
        return Err("Use a link to a finished recording.".into());
    }
    let mut formats = BTreeSet::new();
    let mut resolutions = BTreeSet::new();
    for format in data["formats"].as_array().into_iter().flatten() {
        let protocol = format["protocol"].as_str();
        if format["has_drm"].as_bool() == Some(true)
            || !matches!(
                protocol,
                Some("https" | "m3u8_native" | "http_dash_segments")
            ) && !(gateway.is_none() && protocol == Some("http"))
        {
            continue;
        }
        let video = format["vcodec"].as_str().unwrap_or("");
        let audio = format["acodec"].as_str().unwrap_or("");
        let height = format["height"]
            .as_u64()
            .filter(|h| (1..=16384).contains(h));
        if video != "none" {
            resolutions.extend(height);
        }
        formats.insert(AvailableFormat {
            height,
            container: format["ext"].as_str().unwrap_or("unknown").into(),
            video_codec: video.into(),
            audio_codec: audio.into(),
        });
    }
    let thumbnail = data["thumbnail"]
        .as_str()
        .and_then(|value| validate_url(value).ok())
        .and_then(|value| gateway.as_ref()?.thumbnail(value));
    Ok(Media {
        title: title.into(),
        duration: data["duration"].as_f64(),
        thumbnail,
        platform: data["extractor"]
            .as_str()
            .filter(|v| *v != "generic")
            .or_else(|| url.host_str())
            .unwrap_or("Website")
            .into(),
        resolutions: resolutions.into_iter().rev().collect(),
        formats: formats.into_iter().rev().collect(),
    })
}

const PLAYLIST_LIMIT: usize = 100;
const PLAYLIST_THUMBNAILS: usize = 4;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Playlist {
    title: String,
    entries: Vec<PlaylistEntry>,
    limit: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaylistEntry {
    title: String,
    duration: Option<f64>,
    url: Option<String>,
    thumbnail: Option<String>,
}

fn youtube_host(url: &Url) -> bool {
    matches!(
        url.host_str(),
        Some("youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com")
    )
}

fn playlist_source(input: &str) -> Result<Url, String> {
    let url = validate_url(input)?;
    network::validate_public_https(&url)?;
    if !youtube_host(&url) || url.path() != "/playlist" {
        return Err("Playlist preview currently supports explicit YouTube playlist links.".into());
    }
    let list = url
        .query_pairs()
        .find(|(name, _)| name == "list")
        .map(|(_, id)| id)
        .filter(|id| {
            (2..=80).contains(&id.len())
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
        .ok_or("The YouTube playlist identifier is missing or invalid.")?;
    let mut target = Url::parse("https://www.youtube.com/playlist").expect("constant URL");
    target.query_pairs_mut().append_pair("list", &list);
    Ok(target)
}

fn playlist_member(item: &Value) -> Option<String> {
    let id = item["id"].as_str()?;
    let title = item["title"]
        .as_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if id.len() != 11
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        || matches!(
            item["availability"].as_str(),
            Some("private" | "needs_auth" | "subscriber_only" | "premium_only")
        )
        || matches!(
            title.as_str(),
            "[private video]" | "[deleted video]" | "private video" | "deleted video"
        )
    {
        return None;
    }
    let source = item["url"]
        .as_str()
        .and_then(|source| validate_url(source).ok());
    if item["ie_key"].as_str() != Some("Youtube")
        && !source.as_ref().is_some_and(|url| {
            youtube_host(url)
                && url.path() == "/watch"
                && url
                    .query_pairs()
                    .any(|(key, value)| key == "v" && value == id)
        })
    {
        return None;
    }
    if source
        .as_ref()
        .is_some_and(|url| !youtube_host(url) || network::validate_public_https(url).is_err())
    {
        return None;
    }
    Some(format!("https://www.youtube.com/watch?v={id}"))
}

fn parse_playlist(
    data: &Value,
    mut thumbnail: impl FnMut(&Value) -> Option<String>,
) -> Result<Playlist, String> {
    let source = data["entries"]
        .as_array()
        .filter(|entries| !entries.is_empty())
        .ok_or("This playlist has no entries available to preview.")?;
    let mut seen = BTreeSet::new();
    let mut remaining_thumbnails = PLAYLIST_THUMBNAILS;
    let mut entries = Vec::new();
    for item in source.iter().take(PLAYLIST_LIMIT) {
        let url = playlist_member(item).filter(|url| seen.insert(url.clone()));
        let image = if url.is_some() && remaining_thumbnails > 0 {
            remaining_thumbnails -= 1;
            thumbnail(item)
        } else {
            None
        };
        entries.push(PlaylistEntry {
            title: item["title"]
                .as_str()
                .unwrap_or("Unavailable entry")
                .chars()
                .take(2048)
                .collect(),
            duration: item["duration"]
                .as_f64()
                .filter(|duration| duration.is_finite() && *duration >= 0.0),
            url,
            thumbnail: image,
        });
    }
    Ok(Playlist {
        title: data["title"]
            .as_str()
            .unwrap_or("YouTube playlist")
            .chars()
            .take(2048)
            .collect(),
        entries,
        limit: PLAYLIST_LIMIT,
    })
}

pub(crate) fn preview_playlist(
    tools: &Tools,
    input: &str,
    cancel: &AtomicBool,
) -> Result<Playlist, String> {
    let source = playlist_source(input)?;
    let gateway = tools.gateway(&source)?.ok_or(network::BLOCKED)?;
    let mut args = tools.arguments(Some(&gateway));
    args.extend(strings(&[
        "--yes-playlist",
        "--flat-playlist",
        "--lazy-playlist",
        "--playlist-items",
    ]));
    args.push(format!("1:{PLAYLIST_LIMIT}"));
    args.extend(strings(&["--skip-download", "--dump-single-json", "--"]));
    args.push(source.to_string());
    let mut output = String::new();
    run(
        &tools.ytdlp_path(),
        &args,
        cancel,
        Some(Duration::from_secs(75)),
        |line| {
            if line.starts_with('{') {
                output = line.to_owned();
            }
        },
    )
    .map_err(|error| network_error(error, Some(&gateway)))?;
    let data: Value = serde_json::from_str(&output)
        .map_err(|_| "The site returned unreadable playlist information.")?;
    parse_playlist(&data, |item| {
        if cancel.load(Ordering::Acquire) {
            return None;
        }
        let image = item["thumbnail"]
            .as_str()
            .or_else(|| item["thumbnails"].as_array()?.last()?["url"].as_str());
        gateway.thumbnail(validate_url(image?).ok()?)
    })
}

#[cfg(test)]
pub(crate) fn download(
    tools: &Tools,
    input: &str,
    mode: Mode,
    height: Option<u32>,
    directory: &Path,
    cancel: &AtomicBool,
    notify: impl Fn(Progress),
) -> Result<Verified, String> {
    download_tracked(
        tools,
        input,
        mode,
        height,
        directory,
        cancel,
        notify,
        |directory| {
            TempDir::with_prefix_in(".xen-", directory).map_err(|error| {
                storage_error("Could not create temporary download storage.", error)
            })
        },
        |_, _| Ok(()),
    )
}

pub(crate) fn download_tracked<S: AsRef<Path>>(
    tools: &Tools,
    input: &str,
    mode: Mode,
    height: Option<u32>,
    directory: &Path,
    cancel: &AtomicBool,
    notify: impl Fn(Progress),
    create_stage: impl FnOnce(&Path) -> Result<S, String>,
    before_publish: impl FnOnce(&Path, &Verified) -> Result<(), String>,
) -> Result<Verified, String> {
    let url = validate_url(input)?;
    let gateway = tools.gateway(&url)?;
    if !crate::is_normal_windows_path(directory) {
        return Err("Choose an existing download folder with a standard Windows path.".into());
    }
    let directory = directory
        .canonicalize()
        .map_err(|e| format!("Could not open the download folder. {e}"))?;
    if !directory.is_dir() {
        return Err("Choose an existing download folder.".into());
    }
    let video_filter = match height {
        Some(height @ 1..=16384) => format!("[height={height}]"),
        Some(_) => return Err("Choose a listed resolution.".into()),
        None => String::new(),
    };
    let staging = create_stage(&directory)?;
    let staging_path = staging.as_ref();
    let mut args = tools.arguments(gateway.as_ref());
    args.extend(strings(&[
        "--newline", "--progress", "--progress-delta", "0.25", "--no-simulate", "--windows-filenames",
        "--progress-template", "download:XEN|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(info.vcodec)s|%(info.acodec)s",
        "--progress-template", "postprocess:XEN_POST",
        "--print", "after_move:XEN_DONE|%(title)j|%(duration)j",
        "--output",
    ]));
    args.push("media.%(ext)s".into());
    args.extend(["--paths".into(), staging_path.display().to_string()]);
    args.push("--format".into());
    let protocol = if gateway.is_some() {
        "[protocol~='^(https|m3u8_native|http_dash_segments)$']"
    } else {
        "[protocol~='^(https?|m3u8_native|http_dash_segments)$']"
    };
    match mode {
        Mode::Best => args.push(format!(
            "bv*{video_filter}{protocol}+ba{protocol}/b{video_filter}{protocol}"
        )),
        Mode::Mp4 => {
            args.push(format!(
                "bv*[ext=mp4]{video_filter}{protocol}+ba[ext=m4a]{protocol}/b[ext=mp4]{video_filter}{protocol}"
            ));
            args.extend(strings(&[
                "--format-sort",
                "vcodec:h264,acodec:aac,res",
                "--merge-output-format",
                "mp4",
            ]));
        }
        Mode::M4a => args.push(format!("ba[ext=m4a]{protocol}/b*[ext=m4a]{protocol}")),
        Mode::Mp3 => {
            args.push(format!("ba{protocol}/b{protocol}"));
            args.extend(strings(&[
                "--extract-audio",
                "--audio-format",
                "mp3",
                "--audio-quality",
                "0",
            ]));
        }
    }
    args.push("--".into());
    args.push(url.to_string());
    let mut completion = None;
    #[cfg(test)]
    let transferring = crate::queue_store::tests::tool_checkpoint("during-download");
    #[cfg(test)]
    crate::queue_store::tests::checkpoint("before-worker", 0);
    run(
        &tools.ytdlp_path(),
        &args,
        cancel,
        None,
        |line| {
            if let Some(value) = line.strip_prefix("XEN_DONE|") {
                completion = value.rsplit_once('|').and_then(|(title, duration)| {
                    let title = serde_json::from_str::<String>(title).ok()?;
                    let duration = serde_json::from_str::<f64>(duration).ok();
                    Some((title, duration))
                });
            } else if line.starts_with("XEN_POST") {
                notify(stage("Processing"));
            } else if let Some(data) = line.strip_prefix("XEN|") {
                let mut fields = data.split('|');
                let downloaded = fields.next().and_then(|s| s.parse().ok());
                #[cfg(test)]
                if downloaded.is_some_and(|bytes| bytes > 0) {
                    crate::queue_store::tests::transferred_bytes();
                }
                let total = fields.next().and_then(|s| s.parse().ok());
                let estimate = fields.next().and_then(|s| s.parse().ok());
                let speed = fields.next().and_then(|s| s.parse().ok());
                let phase = match (fields.next(), fields.next()) {
                    (Some("none"), Some(audio)) if audio != "none" => "Downloading audio",
                    (Some(video), Some("none")) if video != "none" => "Downloading video",
                    _ => "Downloading",
                };
                notify(Progress {
                    phase,
                    downloaded,
                    total: total.or(estimate),
                    estimate: total.is_none() && estimate.is_some(),
                    speed,
                });
            }
        },
    )
    .map_err(|error| network_error(error, gateway.as_ref()))?;
    #[cfg(test)]
    {
        drop(transferring);
        crate::queue_store::tests::checkpoint("worker-exited", 0);
    }
    let (title, expected_duration) =
        completion.ok_or("The download did not produce a completed file.")?;
    notify(stage("Verifying"));
    let staging_metadata = fs::symlink_metadata(staging_path)
        .map_err(|e| format!("Could not inspect temporary download storage. {e}"))?;
    if !staging_metadata.is_dir() || staging_metadata.file_attributes() & 0x400 != 0 {
        return Err("The temporary download path changed. No completed file was saved.".into());
    }
    let mut files = fs::read_dir(staging_path)
        .map_err(|e| format!("Could not read download output. {e}"))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.file_stem() == Some(OsStr::new("media")));
    let file = files
        .next()
        .ok_or("The completed media file was missing.")?;
    let metadata = fs::symlink_metadata(&file)
        .map_err(|e| format!("Could not read the completed file. {e}"))?;
    if files.next().is_some()
        || !metadata.is_file()
        || metadata.file_attributes() & 0x400 != 0
        || metadata.len() == 0
    {
        return Err("The download output was incomplete or unexpected.".into());
    }
    let ext = file
        .extension()
        .and_then(OsStr::to_str)
        .filter(|s| !s.is_empty() && s.len() <= 8 && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        .ok_or("The download returned an invalid file extension.")?;
    if !safe_media_extension(&file) {
        return Err("The download returned an unsupported media file type.".into());
    }
    #[cfg(test)]
    let verifying = crate::queue_store::tests::tool_checkpoint("during-verification");
    let duration = verify(tools, &file, metadata.len(), mode, cancel)?;
    #[cfg(test)]
    drop(verifying);
    if expected_duration.is_some_and(|expected| is_shorter_than_source(duration, expected)) {
        return Err(
            "The downloaded media is shorter than the source. No completed file was saved.".into(),
        );
    }
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    let id = Uuid::new_v4().simple().to_string();
    let path = directory.join(format!("{}-{}.{}", filename(&title), &id[..12], ext));
    let verified = Verified {
        path,
        title,
        duration,
        container: ext.to_owned(),
        size: metadata.len(),
    };
    before_publish(&file, &verified)?;
    #[cfg(test)]
    crate::queue_store::tests::checkpoint("before-publication", 0);
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    move_without_replacing(&file, &verified.path)?;
    #[cfg(test)]
    crate::queue_store::tests::checkpoint("published", 0);
    Ok(verified)
}

pub(crate) fn safe_media_extension(path: &Path) -> bool {
    matches!(
        path.extension().and_then(OsStr::to_str),
        Some(
            "mp4"
                | "m4v"
                | "mov"
                | "webm"
                | "mkv"
                | "avi"
                | "ogv"
                | "ogg"
                | "ts"
                | "m2ts"
                | "mpeg"
                | "mpg"
                | "wmv"
                | "asf"
                | "flv"
                | "3gp"
                | "3g2"
                | "vob"
                | "mp3"
                | "m4a"
        )
    )
}

fn is_shorter_than_source(actual: f64, expected: f64) -> bool {
    actual + (expected / 100.0).clamp(0.75, 5.0) < expected
}

fn verify(
    tools: &Tools,
    file: &Path,
    size: u64,
    mode: Mode,
    cancel: &AtomicBool,
) -> Result<f64, String> {
    let mut args = strings(&[
        "-v", "error", "-protocol_whitelist", "file", "-format_whitelist", LOCAL_MEDIA_FORMATS, "-count_packets", "-show_entries", "stream=codec_type,codec_name,nb_read_packets:stream_disposition=attached_pic:format=format_name,duration", "-of", "json",
    ]);
    args.push(file.display().to_string());
    let mut output = String::new();
    run(
        &tools.ffprobe_path(),
        &args,
        cancel,
        Some(Duration::from_secs(45 + size / (8 * 1024 * 1024))),
        |line| {
            output.push_str(line);
            output.push('\n');
        },
    )?;
    let data: Value = serde_json::from_str(&output)
        .map_err(|_| "FFprobe returned unreadable file information.")?;
    let streams = data["streams"]
        .as_array()
        .ok_or("FFprobe found no media streams.")?;
    let readable = |stream: &Value| {
        stream["codec_name"]
            .as_str()
            .is_some_and(|name| !name.is_empty() && name != "unknown")
            && stream["nb_read_packets"]
                .as_str()
                .and_then(|value| value.parse::<u64>().ok())
                .is_some_and(|count| count > 0)
    };
    let audio = streams
        .iter()
        .find(|s| s["codec_type"] == "audio" && readable(s));
    let video = streams.iter().any(|s| {
        s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1 && readable(s)
    });
    let format = data["format"]["format_name"].as_str().unwrap_or("");
    let ext = file.extension().and_then(OsStr::to_str).unwrap_or("");
    let valid = match mode {
        Mode::Best => video && audio.is_some(),
        Mode::Mp4 => {
            video && audio.is_some() && ext == "mp4" && format.split(',').any(|s| s == "mp4")
        }
        Mode::M4a => {
            !video
                && audio.is_some_and(|s| matches!(s["codec_name"].as_str(), Some("aac" | "alac")))
                && ext == "m4a"
                && format.split(',').any(|s| s == "m4a")
        }
        Mode::Mp3 => {
            !video
                && audio.is_some_and(|s| s["codec_name"] == "mp3")
                && ext == "mp3"
                && format == "mp3"
        }
    };
    if !valid {
        return Err("FFprobe could not confirm the requested audio, video, or container. No completed file was saved.".into());
    }
    data["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|d| d.is_finite() && *d > 0.0)
        .ok_or_else(|| "FFprobe could not confirm a playable duration.".into())
}

fn storage_error(context: &str, error: std::io::Error) -> String {
    use std::io::ErrorKind;
    match error.kind() {
        ErrorKind::StorageFull => {
            "The destination is out of disk space. Choose another folder or free up space.".into()
        }
        ErrorKind::PermissionDenied => {
            format!("{context} Windows denied access. Choose a writable folder.")
        }
        _ => format!("{context} {error}"),
    }
}

pub(crate) fn move_without_replacing(from: &Path, to: &Path) -> Result<(), String> {
    atomic_move(from, to, false)
        .map_err(|error| storage_error("Could not save the verified download.", error))
}

pub(crate) fn atomic_move(from: &Path, to: &Path, replace: bool) -> std::io::Result<()> {
    let wide = |name: &Path| {
        name.as_os_str()
            .encode_wide()
            .chain([0])
            .collect::<Vec<u16>>()
    };
    let flags = MOVEFILE_WRITE_THROUGH
        | if replace {
            MOVEFILE_REPLACE_EXISTING
        } else {
            0
        };
    if unsafe { MoveFileExW(wide(from).as_ptr(), wide(to).as_ptr(), flags) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

fn filename(title: &str) -> String {
    let clean: String = title
        .chars()
        .take(65)
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim_matches([' ', '.']);
    if clean.is_empty() {
        "video".into()
    } else {
        format!("XEN-{clean}")
    }
}

fn stage(phase: &'static str) -> Progress {
    Progress {
        phase,
        downloaded: None,
        total: None,
        estimate: false,
        speed: None,
    }
}

fn network_error(error: String, gateway: Option<&Gateway>) -> String {
    if error != CANCELLED && gateway.is_some_and(Gateway::blocked_request) {
        network::BLOCKED.into()
    } else {
        error
    }
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).into()).collect()
}

pub(crate) fn tool_error(tool: &str, detail: &str, status: ExitStatus) -> String {
    let lower = detail.to_ascii_lowercase();
    let message = if lower.contains("unsupported url") {
        "This website or link is unsupported."
    } else if lower.contains("requested format is not available")
        || lower.contains("no video formats")
    {
        "That format is unavailable. Try Best quality or a different resolution."
    } else if lower.contains("429") || lower.contains("rate-limit") || lower.contains("rate limit")
    {
        "The site is limiting requests. Wait and try again later."
    } else if lower.contains("cookies file") || lower.contains("cookie file")
        || lower.contains("netscape format")
    {
        "The cookies file could not be read. Choose a valid cookies.txt file in Settings, or remove it."
    } else if lower.contains("drm")
        || lower.contains("sign in")
        || lower.contains("private video")
        || lower.contains("authentication is required")
        || lower.contains("requires authentication")
        || lower.contains("age-restricted")
        || lower.contains("cookies-from-browser")
        || lower.contains("--cookies")
        || lower.contains("login required")
        || lower.contains("redirected to the login page")
        || lower.contains("log in to access")
    {
        "The source restricts access to this media. Try a public, unrestricted link. Sign-in-only or age-restricted posts are not supported."
    } else if lower.contains("fragment")
        && (lower.contains("not found") || lower.contains("unavailable"))
    {
        "A required media fragment was unavailable. Retry the download."
    } else if lower.contains("no space left")
        || lower.contains("disk full")
        || lower.contains("not enough space")
    {
        "The destination is out of disk space. Choose another folder or free up space."
    } else if lower.contains("403") || lower.contains("404") || lower.contains("unavailable") {
        "The source denied access or the media is no longer available."
    } else if lower.contains("timed out")
        || lower.contains("unable to download webpage")
        || lower.contains("connection")
    {
        "The media request failed. Check your connection and the link."
    } else {
        ""
    };
    if !message.is_empty() {
        message.into()
    } else if !detail.is_empty() {
        format!(
            "{tool} failed. {}",
            detail.chars().take(500).collect::<String>()
        )
    } else {
        format!("{tool} failed ({status}).")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_public_site_login_and_rate_limits() {
        use std::os::windows::process::ExitStatusExt;
        let failed = ExitStatus::from_raw(1);
        assert_eq!(
            tool_error(
                "yt-dlp",
                "Redirected to the login page. You exceeded the rate-limit.",
                failed
            ),
            "The site is limiting requests. Wait and try again later."
        );
        assert_eq!(
            tool_error("yt-dlp", "Redirected to the login page.", failed),
            "The source restricts access to this media. Try a public, unrestricted link. Sign-in-only or age-restricted posts are not supported."
        );
        assert_eq!(
            tool_error(
                "yt-dlp",
                "ERROR: [facebook] 123: This video is age-restricted and requires authentication. Use --cookies-from-browser or --cookies for the authentication.",
                failed
            ),
            "The source restricts access to this media. Try a public, unrestricted link. Sign-in-only or age-restricted posts are not supported."
        );
    }

    fn integration_env() -> (Tools, String, TempDir) {
        let mut tools = Tools::detect().unwrap();
        tools.allow_fixture = true;
        (
            tools,
            std::env::var("XEN_TEST_ORIGIN").expect("Run scripts/native.ps1 Integration."),
            tempfile::tempdir().unwrap(),
        )
    }

    #[test]
    #[ignore = "requires native media tools and a local DASH server"]
    fn integration_dash() {
        let (tools, origin, output) = integration_env();
        let url = format!("{origin}/xen.mpd");
        let media = analyze(&tools, &url, &AtomicBool::new(false)).unwrap();
        assert_eq!(media.resolutions, [1080, 180]);
        assert!(media
            .formats
            .iter()
            .any(|f| f.video_codec == "none" && f.audio_codec.starts_with("mp4a")));
        assert!(media
            .formats
            .iter()
            .any(|f| f.audio_codec == "none" && f.video_codec.starts_with("avc")));
        let cancel = AtomicBool::new(false);
        let progress_seen = AtomicBool::new(false);
        for mode in [Mode::Best, Mode::Mp4, Mode::Mp3] {
            let result = download(&tools, &url, mode, Some(180), output.path(), &cancel, |p| {
                if p.downloaded.is_some_and(|n| n > 0) {
                    progress_seen.store(true, Ordering::Release);
                }
            })
            .unwrap();
            assert!(result.path.is_file());
            assert!((3.9..4.2).contains(&result.duration), "{result:?}");
            match mode {
                Mode::Best | Mode::Mp4 => assert_eq!(result.container, "mp4"),
                Mode::Mp3 => assert_eq!(result.container, "mp3"),
                Mode::M4a => assert_eq!(result.container, "m4a"),
            }
            println!(
                "FFprobe verified {} at {:.3}s",
                result.container, result.duration
            );
        }
        assert!(progress_seen.load(Ordering::Acquire));
        let high = download(
            &tools,
            &url,
            Mode::Best,
            None,
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap();
        let probe = std::process::Command::new(tools.ffprobe_path())
            .args([
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-show_entries",
                "stream=height",
                "-of",
                "default=nw=1:nk=1",
            ])
            .arg(&high.path)
            .output()
            .unwrap();
        assert!(probe.status.success());
        assert_eq!(String::from_utf8_lossy(&probe.stdout).trim(), "1080");
        assert_eq!(fs::read_dir(output.path()).unwrap().count(), 4);
    }

    #[test]
    #[ignore = "requires native media tools and a local DASH server"]
    fn integration_error_and_cancellation() {
        let (tools, origin, output) = integration_env();
        assert_eq!(
            analyze(
                &tools,
                &format!("{origin}/unsupported"),
                &AtomicBool::new(false)
            )
            .unwrap_err(),
            "This website or link is unsupported."
        );
        assert!(analyze(
            &tools,
            &format!("{origin}/missing"),
            &AtomicBool::new(false)
        )
        .unwrap_err()
        .contains("no longer available"));
        let cancel = AtomicBool::new(false);
        let error = download(
            &tools,
            &format!("{origin}/xen.mpd"),
            Mode::Mp4,
            Some(720),
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap_err();
        assert!(error.contains("format is unavailable"), "{error}");
        let error = download(
            &tools,
            &format!("{origin}/slow/xen.mpd"),
            Mode::Mp4,
            None,
            output.path(),
            &cancel,
            |p| {
                if p.downloaded.is_some_and(|n| n > 0) {
                    cancel.store(true, Ordering::Release);
                }
            },
        )
        .unwrap_err();
        assert_eq!(error, CANCELLED);
        assert_eq!(fs::read_dir(output.path()).unwrap().count(), 0);
    }

    #[test]
    #[ignore = "requires native media tools and a local HTTP server"]
    fn integration_media_and_failures() {
        let (tools, origin, output) = integration_env();
        let cancel = AtomicBool::new(false);
        let combined = format!("{origin}/combined.mp4");
        let first = download(
            &tools,
            &combined,
            Mode::Mp4,
            None,
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap();
        let second = download(
            &tools,
            &combined,
            Mode::Mp4,
            None,
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap();
        assert_ne!(first.path, second.path);
        assert!(!is_shorter_than_source(first.duration, 3.0));
        assert!(is_shorter_than_source(first.duration, 8.0));
        assert_eq!(
            fs::read(first.path).unwrap(),
            fs::read(second.path).unwrap()
        );

        let audio = download(
            &tools,
            &format!("{origin}/audio.m4a"),
            Mode::Mp3,
            None,
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap();
        assert_eq!(audio.container, "mp3");
        let original_audio = download(
            &tools,
            &format!("{origin}/audio.m4a"),
            Mode::M4a,
            None,
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap();
        assert_eq!(original_audio.container, "m4a");
        assert!(original_audio.size > 0);

        let missing = download(
            &tools,
            &format!("{origin}/missing-fragment/xen.mpd"),
            Mode::Mp4,
            Some(180),
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap_err();
        assert!(missing.contains("required media fragment"), "{missing}");
        for name in ["silent.mp4", "broken.mp4", "interrupted/combined.mp4"] {
            assert!(
                download(
                    &tools,
                    &format!("{origin}/{name}"),
                    Mode::Best,
                    None,
                    output.path(),
                    &cancel,
                    |_| {}
                )
                .is_err(),
                "{name}"
            );
        }
        let unsupported_codec = download(
            &tools,
            &format!("{origin}/unknown-codec.mp4"),
            Mode::Best,
            None,
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap_err();
        assert!(
            unsupported_codec.contains("FFprobe could not confirm the requested"),
            "{unsupported_codec}"
        );
        let missing_merger = tempfile::tempdir().unwrap();
        fs::copy(
            tools.ytdlp_path(),
            missing_merger.path().join("yt-dlp.exe"),
        )
        .unwrap();
        let missing_merger_tools = Tools {
            root: missing_merger.path().to_owned(),
            ffmpeg: missing_merger.path().join("ffmpeg.exe"),
            ffprobe: missing_merger.path().join("ffprobe.exe"),
            ytdlp: missing_merger.path().join("yt-dlp.exe"),
            deno: tools.deno.clone(),
            allow_fixture: true,
            cookies: None,
        };
        let merge_error = download(
            &missing_merger_tools,
            &format!("{origin}/xen.mpd"),
            Mode::Mp4,
            Some(180),
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap_err();
        assert!(
            merge_error.to_ascii_lowercase().contains("ffmpeg")
                || merge_error == "The completed media file was missing.",
            "{merge_error}"
        );

        let missing_destination = output.path().join("does-not-exist");
        assert!(download(
            &tools,
            &combined,
            Mode::Best,
            None,
            &missing_destination,
            &cancel,
            |_| {},
        )
        .unwrap_err()
        .contains("download folder"));
        assert_eq!(fs::read_dir(output.path()).unwrap().count(), 4);
    }

    #[test]
    #[ignore = "requires native media tools and a local fixture"]
    fn integration_ffmpeg_failure_and_mux_cancellation() {
        let (tools, origin, output) = integration_env();
        let cancel = AtomicBool::new(false);
        let source = download(
            &tools,
            &format!("{origin}/combined.mp4"),
            Mode::Mp4,
            None,
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap();
        let ffmpeg = tools.ffmpeg_path();
        let staging = TempDir::with_prefix_in(".xen-mux-test-", output.path()).unwrap();
        let mut args = strings(&["-v", "error", "-i"]);
        args.push(source.path.display().to_string());
        args.extend(strings(&["-c", "copy"]));
        let absent = staging.path().join("missing").join("test.mp4");
        args.push(absent.display().to_string());
        assert!(run(
            &ffmpeg,
            &args,
            &cancel,
            Some(Duration::from_secs(15)),
            |_| {}
        )
        .is_err());
        assert!(!absent.exists());

        let path = source.path.display().to_string();
        let partial = staging.path().join("mux.mp4");
        let args = vec![
            "-v".into(),
            "error".into(),
            "-re".into(),
            "-i".into(),
            path.clone(),
            "-i".into(),
            path,
            "-map".into(),
            "0:v:0".into(),
            "-map".into(),
            "1:a:0".into(),
            "-c".into(),
            "copy".into(),
            "-stats_period".into(),
            "0.1".into(),
            "-progress".into(),
            "pipe:1".into(),
            partial.display().to_string(),
        ];
        let result = run(
            &ffmpeg,
            &args,
            &cancel,
            Some(Duration::from_secs(20)),
            |line| {
                if line
                    .strip_prefix("out_time_us=")
                    .and_then(|v| v.parse::<i64>().ok())
                    .is_some_and(|v| v > 0)
                {
                    cancel.store(true, Ordering::Release);
                }
            },
        );
        assert_eq!(result.unwrap_err(), CANCELLED);
        assert!(
            partial.exists(),
            "FFmpeg must open its staging output before cancellation"
        );
        let staging_path = staging.path().to_owned();
        drop(staging);
        assert!(!staging_path.exists());
        assert!(source.path.is_file());
    }

    #[test]
    fn handles_storage_failures_and_never_overwrites_existing_files() {
        use std::io::{Error, ErrorKind};
        assert!(
            storage_error("Saving failed.", Error::from(ErrorKind::StorageFull))
                .contains("disk space")
        );
        assert!(
            storage_error("Saving failed.", Error::from(ErrorKind::PermissionDenied))
                .contains("denied access")
        );
        let location = tempfile::tempdir().unwrap();
        let from = location.path().join("pending.mp4");
        let to = location.path().join("existing.mp4");
        fs::write(&from, b"new").unwrap();
        fs::write(&to, b"old").unwrap();
        assert!(move_without_replacing(&from, &to).is_err());
        assert_eq!(fs::read(&from).unwrap(), b"new");
        assert_eq!(fs::read(&to).unwrap(), b"old");
    }

    #[test]
    fn checks_duration_with_source_rounding_tolerance() {
        assert!(is_shorter_than_source(6.1, 8.0));
        assert!(!is_shorter_than_source(7.8, 8.0));
        assert!(is_shorter_than_source(601.0, 610.0));
    }

    #[test]
    #[ignore = "requires public network access"]
    fn integration_public() {
        let (tools, _, output) = integration_env();
        let url = std::env::var("XEN_TEST_PUBLIC_URL")
            .expect("Run scripts/native.ps1 Integration -Live.");
        let media = analyze(&tools, &url, &AtomicBool::new(false)).unwrap();
        assert!(!media.title.is_empty());
        let cancel = AtomicBool::new(false);
        let result = download(
            &tools,
            &url,
            Mode::Best,
            None,
            output.path(),
            &cancel,
            |_| {},
        )
        .unwrap();
        assert!((7.7..7.9).contains(&result.duration), "{result:?}");
        assert_eq!(
            fs::metadata(&result.path).unwrap().len(),
            834_563,
            "The completed file differs in size from the publisher's listed file."
        );
        println!(
            "FFprobe verified public video plus audio at {:.3}s, container {}",
            result.duration, result.container
        );
    }

    #[test]
    fn rejects_credentials_and_non_web_urls() {
        for invalid in [
            "",
            "--exec",
            "file:///C:/Windows/win.ini",
            "https://u:p@example.org",
            "https://exa\nmple.org",
        ] {
            assert!(validate_url(invalid).is_err(), "{invalid}");
        }
        assert!(validate_url(" https://example.org/file.mp4?x=y ").is_ok());
    }

    #[test]
    fn sanitizes_windows_output_names() {
        assert_eq!(filename("CON"), "XEN-CON");
        assert_eq!(filename(r"C:\folder/../movie?"), "XEN-C__folder_.._movie_");
        assert_eq!(filename(" .. "), "video");
        assert_eq!(filename("Café 雨"), "XEN-Café 雨");
        assert_eq!(filename(&"雨".repeat(500)).chars().count(), 69);
    }
}

#[cfg(test)]
mod playlist_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn accepts_only_explicit_youtube_playlist_targets() {
        let target =
            playlist_source("https://m.youtube.com/playlist?list=PLabc123&tracking=discard")
                .unwrap();
        assert_eq!(
            target.as_str(),
            "https://www.youtube.com/playlist?list=PLabc123"
        );
        for source in [
            "https://youtube.com/watch?v=abc123&list=PLabc",
            "http://youtube.com/playlist?list=PLabc",
            "https://youtube.com.example.org/playlist?list=PLabc",
            "https://youtube.com/playlist?list=bad%20id",
            "https://127.0.0.1/playlist?list=PLabc",
            "https://youtube.com:444/playlist?list=PLabc",
        ] {
            assert!(playlist_source(source).is_err(), "{source}");
        }
    }

    #[test]
    fn preview_caps_entries_and_rejects_unavailable_or_non_youtube_links() {
        let mut entries = vec![
            json!({"id":"00000000001","title":"Available","url":"00000000001","ie_key":"Youtube","duration":9.0}),
            json!({"id":"00000000002","title":"Private video","url":"00000000002","ie_key":"Youtube"}),
            json!({"id":"00000000003","title":"Wrong host","url":"https://127.0.0.1/","ie_key":"Youtube"}),
            json!({"id":"00000000001","title":"Duplicate","url":"00000000001","ie_key":"Youtube"}),
        ];
        for i in 10..140 {
            let id = format!("{i:011}");
            entries.push(json!({"id":id,"title":"Fixture","url":id,"ie_key":"Youtube"}));
        }
        let mut images = 0;
        let playlist = parse_playlist(
            &json!({"title":"Fixture playlist","entries":entries}),
            |_| {
                images += 1;
                None
            },
        )
        .unwrap();
        assert_eq!(playlist.entries.len(), 100);
        assert_eq!(images, 4);
        assert_eq!(
            playlist.entries[0].url.as_deref(),
            Some("https://www.youtube.com/watch?v=00000000001")
        );
        assert_eq!(playlist.entries[0].duration, Some(9.0));
        assert!(playlist.entries[1..4]
            .iter()
            .all(|entry| entry.url.is_none()));
        assert!(parse_playlist(&json!({"entries":[]}), |_| None).is_err());
    }
}
