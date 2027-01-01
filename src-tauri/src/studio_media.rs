#[path = "studio_composition.rs"]
pub(super) mod composition;

#[path = "studio_sequence_export.rs"]
pub(super) mod sequence_export;

use crate::{
    engine::{move_without_replacing, Tools},
    queue_store::FileIdentity,
};
use serde::Serialize;
use serde_json::Value;
use std::{
    ffi::OsStr,
    fs::{self, File, OpenOptions},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
    },
    path::{Component, Path, PathBuf, Prefix},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tempfile::TempDir;
use uuid::Uuid;
use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, FILE_SHARE_READ,
};

const FORMATS: &str = "mov,matroska,webm,avi,mpegts";
pub(super) const EXTENSIONS: &[&str] = &["mp4", "m4v", "mov", "mkv", "webm", "avi", "mts", "m2ts"];
pub(super) const PREVIEW_LIMIT: u64 = 48 * 1024 * 1024;
const FRAME_LIMIT: usize = 216_000;
const MAX_TIME: i64 = 3_600_000_000;
const MAX_SOURCE: u64 = 8 * 1024 * 1024 * 1024;

#[derive(Clone, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Media {
    pub filename: String,
    pub duration_us: i64,
    pub width: u32,
    pub height: u32,
    pub fps: String,
    pub video_codec: String,
    pub audio_codec: Option<String>,
    pub bytes: u64,
    pub container: Option<String>,
    pub audio_channels: Option<u64>,
    pub audio_sample_rate: Option<u32>,
    pub rotation: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Trim {
    pub start_us: i64,
    pub end_us: i64,
}

pub(super) struct Asset {
    pub id: Uuid,
    pub path: PathBuf,
    pub identity: FileIdentity,
    pub media: Media,
    pub preview: PathBuf,
    _preview_dir: TempDir,
    preview_ready: AtomicBool,
    _source: File,
    clock: Timeline,
    video: u64,
    audio: Option<u64>,
}

pub(super) struct Timeline {
    pub origin: i64,
    pub boundaries: Vec<i64>,
}

impl Timeline {
    pub fn snap(&self, trim: Trim) -> Result<Trim, String> {
        let end = self.duration();
        if trim.start_us < 0 || trim.end_us > end || trim.start_us >= trim.end_us {
            return Err("Enter a start before the end, within the video duration.".into());
        }
        let aligned = Trim {
            start_us: self.boundaries[self.nearest(trim.start_us)],
            end_us: self.boundaries[self.nearest(trim.end_us)],
        };
        if aligned.start_us >= aligned.end_us {
            return Err("Select at least one complete video frame.".into());
        }
        Ok(aligned)
    }

    fn duration(&self) -> i64 {
        *self.boundaries.last().expect("validated timeline")
    }

    fn nearest(&self, time: i64) -> usize {
        let right = self
            .boundaries
            .partition_point(|&candidate| candidate < time);
        if right > 0
            && (right == self.boundaries.len()
                || time - self.boundaries[right - 1] <= self.boundaries[right] - time)
        {
            right - 1
        } else {
            right
        }
    }

    pub fn step(&self, trim: Trim, end: bool, forward: bool) -> Trim {
        let start = self.nearest(trim.start_us);
        let finish = self.nearest(trim.end_us);
        let shift = |index: usize| {
            if forward {
                index + 1
            } else {
                index.saturating_sub(1)
            }
        };
        if end {
            Trim {
                end_us: self.boundaries[shift(finish).clamp(start + 1, self.boundaries.len() - 1)],
                ..trim
            }
        } else {
            Trim {
                start_us: self.boundaries[shift(start).min(finish - 1)],
                ..trim
            }
        }
    }
}

impl Asset {
    pub(super) fn video_stream(&self) -> u64 {
        self.video
    }

    pub fn snap(&self, trim: Trim) -> Result<Trim, String> {
        self.clock.snap(trim)
    }
    pub fn step(&self, trim: Trim, end: bool, forward: bool) -> Trim {
        self.clock.step(trim, end, forward)
    }
    pub fn full(&self) -> Trim {
        Trim {
            start_us: 0,
            end_us: self.clock.duration(),
        }
    }
}

pub(super) fn is_local(path: &Path) -> bool {
    if !crate::is_normal_windows_path(path) {
        return false;
    }
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    let (Prefix::Disk(drive) | Prefix::VerbatimDisk(drive)) = prefix.kind() else {
        return false;
    };
    let root = [u16::from(drive), 58, 92, 0];
    // Removable, fixed, optical and RAM drives. Reject network mappings and unknown drives.
    matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3 | 5 | 6)
}

pub(super) fn local_file(path: &Path) -> Result<PathBuf, String> {
    if !is_local(path) {
        return Err("Choose a file on a local drive.".into());
    }
    let metadata =
        fs::symlink_metadata(path).map_err(|_| "The selected file is missing or unreadable.")?;
    if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 {
        return Err("Choose a regular file stored on this device.".into());
    }
    let resolved = dunce::canonicalize(path).map_err(|_| "Could not resolve the selected file.")?;
    if !is_local(&resolved) {
        return Err("The selected file resolves outside a local drive.".into());
    }
    Ok(resolved)
}

pub(super) fn target(path: &Path, extension: &str) -> Result<PathBuf, String> {
    if !is_local(path)
        || !path
            .extension()
            .and_then(OsStr::to_str)
            .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
    {
        return Err(format!("Choose a local .{extension} file."));
    }
    let name = path.file_name().ok_or("Choose a file name.")?;
    let parent = dunce::canonicalize(path.parent().ok_or("Choose an existing folder.")?)
        .map_err(|_| "The destination folder is unavailable.")?;
    if !is_local(&parent) || !parent.is_dir() {
        return Err("Choose a destination folder on a local drive.".into());
    }
    Ok(parent.join(name))
}

pub(super) fn path_arg(path: &Path) -> String {
    format!("file:{}", path.to_string_lossy())
}

pub(super) fn input_args(path: &Path) -> Vec<String> {
    strings(&[
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        FORMATS,
        "-i",
    ])
    .into_iter()
    .chain([path_arg(path)])
    .collect()
}

pub(super) fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).into()).collect()
}

fn probe(
    tools: &Tools,
    path: &Path,
    options: &[&str],
    cancel: &AtomicBool,
) -> Result<Value, String> {
    probe_limited(tools, path, options, cancel, Duration::from_secs(180))
}

fn probe_limited(
    tools: &Tools,
    path: &Path,
    options: &[&str],
    cancel: &AtomicBool,
    timeout: Duration,
) -> Result<Value, String> {
    let mut args = strings(&["-v", "error", "-threads", "2"]);
    args.extend(input_args(path));
    args.extend(strings(options));
    args.extend(strings(&["-of", "json"]));
    let mut payload = String::new();
    let mut oversized = false;
    crate::studio::run_worker(
        &tools.root.join("ffprobe.exe"),
        &args,
        None,
        cancel,
        Some(timeout),
        |line| {
            if payload.len() + line.len() < 512 * 1024 {
                payload.push_str(line);
            } else {
                oversized = true;
            }
        },
    )?;
    if oversized {
        return Err("The media description exceeds Studio's limit.".into());
    }
    serde_json::from_str(&payload).map_err(|_| "Could not read the video information.".into())
}

fn ratio(value: &str) -> Option<(i64, i64)> {
    let (num, den) = value.split_once('/')?;
    let (num, den) = (num.parse::<i64>().ok()?, den.parse::<i64>().ok()?);
    (num > 0 && den > 0).then_some((num, den))
}

fn to_us(value: i64, time_base: (i64, i64)) -> Option<i64> {
    i64::try_from(i128::from(value) * i128::from(time_base.0) * 1_000_000 / i128::from(time_base.1))
        .ok()
}

fn build_timeline(
    frames: &[(i64, Option<i64>)],
    time_base: (i64, i64),
    fallback_us: i64,
) -> Result<Timeline, String> {
    let first = frames
        .first()
        .ok_or("The source contains no readable video frames.")?;
    let origin = to_us(first.0, time_base).ok_or("Invalid video timestamps.")?;
    if origin.unsigned_abs() > 86_400_000_000 {
        return Err("The video timestamp origin exceeds Studio's limit.".into());
    }
    let mut boundaries = Vec::with_capacity(frames.len() + 1);
    for &(timestamp, _) in frames {
        let value = to_us(timestamp, time_base)
            .and_then(|value| value.checked_sub(origin))
            .filter(|&value| (0..MAX_TIME).contains(&value))
            .ok_or("The video timeline exceeds Studio's one-hour limit.")?;
        if boundaries.last().is_some_and(|&last| value <= last) {
            return Err("Studio requires increasing, distinct video frame timestamps.".into());
        }
        boundaries.push(value);
    }
    let last = boundaries[boundaries.len() - 1];
    let length = frames
        .last()
        .and_then(|frame| frame.1)
        .and_then(|value| to_us(value, time_base))
        .filter(|&value| value > 0)
        .unwrap_or_else(|| {
            if boundaries.len() > 1 {
                last - boundaries[boundaries.len() - 2]
            } else {
                fallback_us
            }
        });
    let finish = last
        .checked_add(length)
        .filter(|&value| value > last && value <= MAX_TIME)
        .ok_or("The video duration is invalid or longer than one hour.")?;
    boundaries.push(finish);
    Ok(Timeline { origin, boundaries })
}

fn read_frames(
    tools: &Tools,
    path: &Path,
    video: u64,
    time_base: (i64, i64),
    fallback_us: i64,
    cancel: &AtomicBool,
) -> Result<Timeline, String> {
    let mut args = strings(&["-v", "error", "-threads", "2"]);
    args.extend(input_args(path));
    args.extend(strings(&[
        "-select_streams",
        &video.to_string(),
        "-show_frames",
        "-show_entries",
        "frame=best_effort_timestamp,duration,pkt_duration",
        "-of",
        "compact=p=0:nk=0",
    ]));
    let mut frames = Vec::new();
    let mut invalid = false;
    crate::studio::run_worker(
        &tools.root.join("ffprobe.exe"),
        &args,
        None,
        cancel,
        Some(Duration::from_secs(180)),
        |line| {
            let mut stamp = None;
            let mut duration = None;
            let mut found = false;
            for (field, value) in line.split('|').filter_map(|item| item.split_once('=')) {
                match field {
                    "best_effort_timestamp" => {
                        found = true;
                        stamp = value.parse().ok();
                    }
                    "duration" | "pkt_duration" => {
                        if let Ok(value) = value.parse() {
                            duration = Some(value);
                        }
                    }
                    _ => {}
                }
            }
            if found {
                match stamp {
                    Some(stamp) if frames.len() < FRAME_LIMIT => frames.push((stamp, duration)),
                    _ => invalid = true,
                }
            }
        },
    )?;
    if invalid {
        return Err("The video has insufficient timestamps or more than 216,000 frames.".into());
    }
    build_timeline(&frames, time_base, fallback_us)
}

struct Header {
    details: Media,
    video_index: u64,
    audio_index: Option<u64>,
    time_base: (i64, i64),
    fallback_us: i64,
}

fn read_header(
    tools: &Tools,
    path: &Path,
    bytes: u64,
    cancel: &AtomicBool,
    timeout: Duration,
) -> Result<Header, String> {
    let info = probe_limited(tools, path, &["-show_entries",
        "stream=index,codec_type,codec_name,width,height,time_base,avg_frame_rate,channels,sample_rate:stream_disposition=attached_pic:stream_side_data=rotation:format=duration,format_name"], cancel, timeout)
        .map_err(|err| if err == super::CANCELLED { err } else { format!("Could not read the selected video. {err}") })?;
    let formats = info["format"]["format_name"].as_str().unwrap_or("");
    if formats
        .split(',')
        .all(|format| !FORMATS.split(',').any(|allowed| allowed == format))
    {
        return Err("The selected file uses an unsupported video container.".into());
    }
    let streams = info["streams"]
        .as_array()
        .ok_or("The file contains no supported video.")?;
    let video = streams
        .iter()
        .find(|stream| {
            stream["codec_type"] == "video" && stream["disposition"]["attached_pic"] != 1
        })
        .ok_or("The file contains no video track.")?;
    let audio = streams
        .iter()
        .find(|stream| stream["codec_type"] == "audio");
    let video_index = video["index"]
        .as_u64()
        .ok_or("Missing video stream index.")?;
    let audio_index = audio.and_then(|stream| stream["index"].as_u64());
    let dimensions = |key: &str| {
        video[key]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| (2..=4096).contains(n))
    };
    let (mut width, mut height) = (
        dimensions("width").ok_or("Unsupported video width.")?,
        dimensions("height").ok_or("Unsupported video height.")?,
    );
    if u64::from(width) * u64::from(height) > 4096 * 2160 {
        return Err("This video exceeds Studio's resolution limit.".into());
    }
    let rotation = video["side_data_list"]
        .as_array()
        .and_then(|items| items.iter().find_map(|item| item["rotation"].as_i64()))
        .unwrap_or(0);
    if rotation.rem_euclid(180) == 90 {
        std::mem::swap(&mut width, &mut height);
    }
    let time_base = video["time_base"]
        .as_str()
        .and_then(ratio)
        .ok_or("The video has no reliable time base.")?;
    let raw_fps = video["avg_frame_rate"].as_str().and_then(ratio);
    let fps = raw_fps
        .map(|(n, d)| format!("{:.3}", n as f64 / d as f64))
        .unwrap_or_else(|| "Variable / unknown".into());
    let fallback_us = raw_fps
        .and_then(|(n, d)| to_us(1, (d, n)))
        .filter(|&value| value > 0)
        .unwrap_or(33_333);
    let duration = info["format"]["duration"]
        .as_str()
        .and_then(|raw| raw.parse::<f64>().ok());
    if duration.is_some_and(|n| n > 3_601.0) {
        return Err("Studio currently imports videos up to one hour.".into());
    }

    let media = Media {
        filename: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        duration_us: duration
            .and_then(|seconds| {
                (seconds.is_finite() && seconds > 0.0)
                    .then_some((seconds * 1_000_000.0).round() as i64)
            })
            .unwrap_or(0),
        width,
        height,
        fps,
        video_codec: video["codec_name"]
            .as_str()
            .unwrap_or("Unknown")
            .to_string(),
        audio_codec: audio.map(|stream| {
            stream["codec_name"]
                .as_str()
                .unwrap_or("Unknown")
                .to_string()
        }),
        bytes,
        container: Some(formats.to_owned()),
        audio_channels: audio.and_then(|stream| stream["channels"].as_u64()),
        audio_sample_rate: audio.and_then(|stream| stream["sample_rate"].as_str()?.parse().ok()),
        rotation: Some(rotation),
    };

    Ok(Header {
        details: media,
        video_index,
        audio_index,
        time_base,
        fallback_us,
    })
}

pub(super) fn library_metadata(
    path: &Path,
    bytes: u64,
    cancel: &AtomicBool,
) -> Result<(Media, u64), String> {
    if bytes == 0 || bytes > MAX_SOURCE {
        return Err("Choose a nonempty video no larger than 8 GiB.".into());
    }
    let header = read_header(
        &Tools::detect()?,
        path,
        bytes,
        cancel,
        Duration::from_secs(15),
    )?;
    Ok((header.details, header.video_index))
}

pub(super) fn inspect(
    path: &Path,
    identity: Option<&FileIdentity>,
    cache: &Path,
    cancel: &AtomicBool,
) -> Result<Asset, String> {
    let asset = inspect_source(path, identity, cache, cancel)?;
    asset.prepare_preview(cancel)?;
    Ok(asset)
}

pub(super) fn inspect_source(
    path: &Path,
    identity: Option<&FileIdentity>,
    cache: &Path,
    cancel: &AtomicBool,
) -> Result<Asset, String> {
    let path = local_file(path)?;
    if !path.extension().and_then(OsStr::to_str).is_some_and(|ext| {
        EXTENSIONS
            .iter()
            .any(|allowed| ext.eq_ignore_ascii_case(allowed))
    }) {
        return Err(
            "Studio supports MP4, MOV, MKV, WebM, AVI and supported transport-stream video.".into(),
        );
    }
    let source = OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(&path)
        .map_err(|_| "Could not open the video read-only. Close an application that is changing it and retry.")?;
    let fingerprint =
        FileIdentity::from_file(&source).map_err(|_| "Could not identify the source video.")?;
    if identity.is_some_and(|expected| expected != &fingerprint) {
        return Err(
            "The selected file has changed or differs from the original project source.".into(),
        );
    }
    let bytes = source
        .metadata()
        .map_err(|_| "Could not measure the selected file.")?
        .len();
    if bytes == 0 || bytes > MAX_SOURCE {
        return Err("Choose a nonempty video no larger than 8 GiB.".into());
    }
    let tools = Tools::detect()?;
    let Header {
        details: mut media,
        video_index,
        audio_index,
        time_base,
        fallback_us,
    } = read_header(&tools, &path, bytes, cancel, Duration::from_secs(180))?;
    let clock = read_frames(&tools, &path, video_index, time_base, fallback_us, cancel)?;
    if !super::ordinary_dir(cache) {
        return Err("The private preview cache is unavailable.".into());
    }
    let preview_dir = tempfile::Builder::new()
        .prefix("xen-preview-")
        .tempdir_in(cache)
        .map_err(|_| "Could not create the private preview folder.")?;
    let preview = preview_dir.path().join("preview.mp4");
    media.duration_us = clock.duration();
    Ok(Asset {
        id: Uuid::new_v4(),
        path,
        identity: fingerprint,
        media,
        video: video_index,
        audio: audio_index,
        preview,
        _preview_dir: preview_dir,
        preview_ready: AtomicBool::new(false),
        _source: source,
        clock,
    })
}

impl Asset {
    fn prepare_preview_file(&self, cancel: &AtomicBool) -> Result<(), String> {
        let tools = Tools::detect()?;
        if FileIdentity::read(&self.path).ok().as_ref() != Some(&self.identity) {
            return Err("The original video changed. Locate it again before previewing.".into());
        }
        let (width, height) = (self.media.width, self.media.height);
        let scale = (960.0 / f64::from(width))
            .min(540.0 / f64::from(height))
            .min(1.0);
        let preview_dims = (
            (f64::from(width) * scale) as u32 & !1,
            (f64::from(height) * scale) as u32 & !1,
        );
        let preview_dims = (preview_dims.0.max(2), preview_dims.1.max(2));
        let plan = Render {
            asset: self,
            trim: self.full(),
            dimensions: preview_dims,
            preview: true,
            path: &self.preview,
            composition: None,
        };
        plan.encode(&tools, cancel, |_| {})?;
        if fs::metadata(&self.preview)
            .map_err(|_| "Preview generation produced no file.")?
            .len()
            >= PREVIEW_LIMIT
        {
            return Err("The preview exceeds Studio's 48 MiB limit. Try a shorter source.".into());
        }
        plan.verify(&tools, cancel, false)?;
        Ok(())
    }

    pub fn has_preview(&self) -> bool {
        self.preview_ready.load(Ordering::Acquire)
    }

    pub fn prepare_preview(&self, cancel: &AtomicBool) -> Result<(), String> {
        if self.has_preview() {
            return Ok(());
        }
        let result = self.prepare_preview_file(cancel);
        if result.is_ok() {
            self.preview_ready.store(true, Ordering::Release);
        } else {
            let _ = fs::remove_file(&self.preview);
        }
        result
    }

    pub fn evict_preview(&self) {
        if self.has_preview() && fs::remove_file(&self.preview).is_ok() {
            self.preview_ready.store(false, Ordering::Release);
        }
    }
}

#[cfg(all(test, feature = "studio-appcontainer"))]
pub(super) fn library_thumbnail(path: &Path, cancel: &AtomicBool) -> Result<Vec<u8>, String> {
    library_thumbnail_stream(path, "0:v:0", cancel)
}

pub(super) fn library_thumbnail_stream(
    path: &Path,
    stream: &str,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    const LIMIT: u64 = 32 * 1024;
    let tools = Tools::detect()?;
    let directory = tempfile::tempdir().map_err(|_| "Could not prepare thumbnail storage.")?;
    let output = directory.path().join("thumbnail.jpg");
    let mut args = strings(&["-v", "error", "-nostdin", "-threads", "1"]);
    args.extend(input_args(path));
    args.extend(strings(&[
        "-map",
        stream,
        "-an",
        "-frames:v",
        "1",
        "-vf",
        "scale=192:108:force_original_aspect_ratio=decrease",
        "-q:v",
        "5",
        "-f",
        "image2",
        "-update",
        "1",
    ]));
    args.push(path_arg(&output));
    crate::studio::run_worker(
        &tools.root.join("ffmpeg.exe"),
        &args,
        Some(&output),
        cancel,
        Some(Duration::from_secs(15)),
        |_| {},
    )?;
    use std::io::Read;
    let mut bytes = Vec::new();
    File::open(output)
        .map_err(|_| "Thumbnail was not generated.")?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Thumbnail could not be read.")?;
    if bytes.len() as u64 > LIMIT
        || !bytes.starts_with(&[0xff, 0xd8])
        || !bytes.ends_with(&[0xff, 0xd9])
    {
        return Err("The thumbnail was invalid or exceeded its storage limit.".into());
    }
    Ok(bytes)
}

fn seconds(us: i64) -> String {
    format!("{:.6}", us as f64 / 1_000_000.0)
}

struct Render<'a> {
    asset: &'a Asset,
    trim: Trim,
    dimensions: (u32, u32),
    preview: bool,
    path: &'a Path,
    composition: Option<&'a composition::Composition>,
}

impl Render<'_> {
    fn indices(&self) -> (usize, usize) {
        (
            self.asset.clock.nearest(self.trim.start_us),
            self.asset.clock.nearest(self.trim.end_us),
        )
    }

    fn duration_us(&self) -> i64 {
        self.composition
            .map_or(self.trim.end_us - self.trim.start_us, |composition| {
                composition.duration(self.trim)
            })
    }

    fn encode(
        &self,
        tools: &Tools,
        cancel: &AtomicBool,
        mut progress: impl FnMut(u8),
    ) -> Result<(), String> {
        let (first, last) = self.indices();
        let frames = self
            .composition
            .map_or((last - first) as i64, |plan| plan.frames(self.trim));
        let (width, height) = self.dimensions;
        let video = format!("[0:{}]trim=start_frame={first}:end_frame={last},setpts=PTS-STARTPTS,scale={width}:{height},setsar=1[v]", self.asset.video);
        let mut graph = video;
        if let Some(audio) = self.asset.audio {
            let start = seconds(self.asset.clock.origin + self.trim.start_us);
            let end = seconds(self.asset.clock.origin + self.trim.end_us);
            let duration = seconds(self.duration_us());
            graph.push_str(&format!(";[0:{audio}]atrim=start={start}:end={end},asetpts=PTS-({start})/TB,aresample=48000:async=1:first_pts=0[audio];anullsrc=r=48000:cl=stereo,atrim=duration={duration}[silence];[silence][audio]amix=inputs=2:duration=first:normalize=0[a]"));
        }
        let mut args = strings(&[
            "-hide_banner",
            "-v",
            "error",
            "-nostdin",
            "-n",
            "-xerror",
            "-filter_complex_threads",
            "2",
            "-threads",
            "3",
            "-copyts",
        ]);
        #[cfg(test)]
        if super::recovery_qa::armed_tool() {
            args.push("-re".into());
        }
        args.extend(input_args(&self.asset.path));
        if let Some(composition) = self.composition {
            graph = composition.graph(self, &mut args);
        }
        args.extend(strings(&[
            "-filter_complex",
            &graph,
            "-map",
            "[v]",
            "-map_metadata",
            "-1",
            "-map_chapters",
            "-1",
            "-c:v",
            "libx264",
            "-threads:v",
            "3",
            "-preset",
            "veryfast",
            "-crf",
            if self.preview { "27" } else { "21" },
            "-pix_fmt",
            "yuv420p",
            "-fps_mode",
            if self.composition.is_some() {
                "cfr"
            } else {
                "passthrough"
            },
            "-enc_time_base:v",
            if self.composition.is_some() {
                "1/30"
            } else {
                "1/1000000"
            },
            "-video_track_timescale",
            if self.composition.is_some() {
                "90000"
            } else {
                "1000000"
            },
            "-movflags",
            "+faststart",
        ]));
        if self.composition.is_some() {
            args.extend(strings(&["-r", "30"]));
        }
        if self.preview {
            args.extend(strings(&["-g", "15", "-fs", &PREVIEW_LIMIT.to_string()]));
        }
        if self.asset.audio.is_some() {
            args.extend(strings(&[
                "-map",
                "[a]",
                "-c:a",
                "aac",
                "-b:a",
                if self.preview { "96k" } else { "192k" },
            ]));
        }
        args.extend(strings(&["-progress", "pipe:1", "-nostats", "-f", "mp4"]));
        args.push(path_arg(self.path));
        let mut previous = 0;
        crate::studio::run_worker(
            &tools.root.join("ffmpeg.exe"),
            &args,
            Some(self.path),
            cancel,
            Some(Duration::from_secs(3600)),
            |line| {
                let percent = line
                    .strip_prefix("frame=")
                    .and_then(|raw| raw.trim().parse::<i64>().ok())
                    .map(|value| value.saturating_mul(100) / frames.max(1))
                    .or_else(|| {
                        line.strip_prefix("out_time_us=")
                            .and_then(|raw| raw.trim().parse::<i64>().ok())
                            .map(|value| value.saturating_mul(100) / self.duration_us())
                    });
                if let Some(percent) = percent {
                    let p = percent.clamp(0, 99) as u8;
                    if p > previous {
                        previous = p;
                        progress(p);
                    }
                }
            },
        )
    }

    fn verify(&self, tools: &Tools, cancel: &AtomicBool, decode: bool) -> Result<u64, String> {
        let bytes = fs::metadata(self.path)
            .map_err(|_| "No rendered media file was created.")?
            .len();
        if bytes == 0 {
            return Err("The rendered file is empty.".into());
        }
        let info = probe(tools, self.path, &["-count_packets", "-show_entries",
            "stream=codec_type,codec_name,width,height,nb_read_packets,avg_frame_rate:format=format_name,duration"], cancel)?;
        let streams = info["streams"]
            .as_array()
            .ok_or("The rendered file has no streams.")?;
        let packets = |stream: &Value| {
            stream["nb_read_packets"]
                .as_str()
                .and_then(|n| n.parse::<usize>().ok())
                .unwrap_or(0)
        };
        let (start, end) = self.indices();
        let frame_count = self.composition.map_or(end - start, |composition| {
            composition.frames(self.trim) as usize
        });
        let (width, height) = self.dimensions;
        let videos: Vec<_> = streams
            .iter()
            .filter(|stream| stream["codec_type"] == "video")
            .collect();
        let audio: Vec<_> = streams
            .iter()
            .filter(|stream| stream["codec_type"] == "audio")
            .collect();
        if !matches!(videos.as_slice(), [video] if video["codec_name"] == "h264" && video["width"] == width && video["height"] == height && packets(video) == frame_count && (self.composition.is_none() || video["avg_frame_rate"] == "30/1"))
            || match audio.as_slice() {
                [track] if self.asset.audio.is_some() => {
                    track["codec_name"] != "aac" || packets(track) == 0
                }
                [] => self.asset.audio.is_some(),
                _ => true,
            }
        {
            return Err(
                "The rendered file does not match the requested video frames or audio tracks."
                    .into(),
            );
        }
        let duration = info["format"]["duration"]
            .as_str()
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite())
            .ok_or("Could not verify the rendered duration.")?;
        let last_interval = self.asset.clock.boundaries[end] - self.asset.clock.boundaries[end - 1];
        let tolerance = if self.composition.is_some() {
            0.045
        } else {
            (last_interval + 45_000).max(70_000) as f64 / 1_000_000.0
        };
        if !info["format"]["format_name"]
            .as_str()
            .is_some_and(|raw| raw.split(',').any(|f| f == "mp4"))
            || (duration - self.duration_us() as f64 / 1_000_000.0).abs() > tolerance
        {
            return Err("The rendered MP4 duration does not match the selected video.".into());
        }
        if decode {
            decode_output(tools, self.path, cancel)?;
        }
        Ok(bytes)
    }
}

fn decode_output(tools: &Tools, path: &Path, cancel: &AtomicBool) -> Result<(), String> {
    let mut args = strings(&[
        "-v",
        "error",
        "-nostdin",
        "-xerror",
        "-err_detect",
        "explode",
        "-threads",
        "3",
    ]);
    #[cfg(test)]
    let _probe = super::recovery_qa::tool_checkpoint("export-verifying");
    #[cfg(test)]
    if super::recovery_qa::armed_tool() {
        args.push("-re".into());
    }
    args.extend(input_args(path));
    args.extend(strings(&[
        "-map", "0:v:0", "-map", "0:a:0?", "-f", "null", "-",
    ]));
    crate::studio::run_worker(
        &tools.root.join("ffmpeg.exe"),
        &args,
        None,
        cancel,
        Some(Duration::from_secs(3600)),
        |_| {},
    )?;
    Ok(())
}

pub(super) fn free_space(path: &Path, needed: u64) -> Result<(), String> {
    let path: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    if unsafe {
        GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err("Could not check available destination storage.".into());
    }
    if free < needed {
        return Err("Not enough space at the selected output location.".into());
    }
    Ok(())
}

pub(super) fn export_composition(
    asset: &Asset,
    trim: Trim,
    destination: &Path,
    staging: &Path,
    cancel: &AtomicBool,
    composition: Option<&composition::Composition>,
    before_publish: impl FnOnce(FileIdentity) -> Result<(), String>,
    mut report: impl FnMut(&str, u8),
) -> Result<u64, String> {
    if fs::symlink_metadata(destination).is_ok() {
        return Err("That destination already exists. Choose a new file name.".into());
    }
    let tools = Tools::detect()?;
    let plan = Render {
        asset,
        trim,
        dimensions: (asset.media.width & !1, asset.media.height & !1),
        preview: false,
        path: staging,
        composition: composition.filter(|plan| plan.has_cards()),
    };
    report("Rendering", 0);
    #[cfg(test)]
    let render = super::recovery_qa::tool_checkpoint("export-rendering");
    plan.encode(&tools, cancel, |p| report("Rendering", p))?;
    #[cfg(test)]
    {
        drop(render);
        super::recovery_qa::checkpoint("export-rendered", 0)?;
    }
    report("Verifying", 99);
    let bytes = plan.verify(&tools, cancel, true)?;
    if FileIdentity::read(&asset.path).ok().as_ref() != Some(&asset.identity)
        || composition.is_some_and(|plan| !plan.originals_unchanged())
    {
        return Err("An original source changed before export finished.".into());
    }
    finalize_export(staging, destination, cancel, before_publish)?;
    Ok(bytes)
}

fn finalize_export(
    staging: &Path,
    destination: &Path,
    cancel: &AtomicBool,
    before_publish: impl FnOnce(FileIdentity) -> Result<(), String>,
) -> Result<(), String> {
    #[cfg(all(test, windows, debug_assertions, feature = "studio-appcontainer"))]
    let mut timing = super::worker::Timing::new();
    OpenOptions::new()
        .write(true)
        .open(staging)
        .and_then(|file| file.sync_all())
        .map_err(|_| "Could not flush the verified export to disk.")?;
    if cancel.load(Ordering::Acquire) {
        return Err(super::CANCELLED.into());
    }
    let identity =
        FileIdentity::read(staging).map_err(|_| "Could not identify the verified staged file.")?;
    before_publish(identity)?;
    #[cfg(all(test, windows, debug_assertions, feature = "studio-appcontainer"))]
    timing.mark("host-verification-and-receipt");
    #[cfg(test)]
    super::recovery_qa::checkpoint("export-verified", 0)?;
    if cancel.load(Ordering::Acquire) {
        return Err(super::CANCELLED.into());
    }
    #[cfg(test)]
    super::recovery_qa::checkpoint("export-publishing", 0)?;
    #[cfg(all(test, windows, debug_assertions, feature = "studio-appcontainer"))]
    let mut timing = super::worker::Timing::new();
    move_without_replacing(staging, destination)?;
    #[cfg(all(test, windows, debug_assertions, feature = "studio-appcontainer"))]
    timing.mark("host-publication");
    #[cfg(test)]
    super::recovery_qa::checkpoint("export-published", 0)?;
    Ok(())
}

#[cfg(test)]
pub(super) fn export(
    asset: &Asset,
    trim: Trim,
    destination: &Path,
    staging: &Path,
    cancel: &AtomicBool,
    report: impl FnMut(&str, u8),
) -> Result<u64, String> {
    export_composition(
        asset,
        trim,
        destination,
        staging,
        cancel,
        None,
        |_| Ok(()),
        report,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vfr_uses_presentation_timestamps_and_keeps_one_frame_minimum() {
        let clock = build_timeline(
            &[(200, Some(40)), (240, Some(60)), (300, Some(30))],
            (1, 1000),
            40_000,
        )
        .unwrap();
        assert_eq!(clock.origin, 200_000);
        assert_eq!(clock.boundaries, [0, 40_000, 100_000, 130_000]);
        let trim = clock
            .snap(Trim {
                start_us: 20_001,
                end_us: 96_000,
            })
            .unwrap();
        assert_eq!(
            trim,
            Trim {
                start_us: 40_000,
                end_us: 100_000
            }
        );
        assert_eq!(clock.step(trim, false, true), trim);
        assert_eq!(clock.step(trim, true, true).end_us, 130_000);
        assert!(clock
            .snap(Trim {
                start_us: 39_000,
                end_us: 42_000
            })
            .is_err());
    }

    #[test]
    fn unsafe_or_absent_timeline_bounds_fail() {
        assert!(build_timeline(&[(1, None), (1, None)], (1, 1000), 1).is_err());
        assert!(build_timeline(&[], (1, 1000), 1).is_err());
        assert!(build_timeline(&[(1, None), (3_600_001, None)], (1, 1000), 1).is_err());
    }

    #[test]
    #[ignore = "requires the local Mission 009 fixtures and bundled ARM64 media tools"]
    fn native_studio_image_composition() {
        use composition::{load_image, Card, Composition, DisplayMode};
        let fixture = PathBuf::from(std::env::var_os("XEN_STUDIO_TEST_FIXTURE").unwrap());
        let temp = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);
        #[cfg(all(
            feature = "studio-appcontainer",
            any(debug_assertions, feature = "installed")
        ))]
        let _broker = crate::studio::worker::enable_in_fixture(temp.path());
        let intro_path = fixture.join("Intro.png");
        let outro_path = fixture.join("Outro.jpg");
        let image = |path: &Path, duration_ms, mode| {
            let image = std::sync::Arc::new(load_image(path, None, temp.path(), &cancel).unwrap());
            let card = Card {
                name: path.file_name().unwrap().to_string_lossy().into_owned(),
                identity: image.identity.clone(),
                duration_ms,
                mode,
            };
            (image, card)
        };
        let _webp = image(&fixture.join("Still.webp"), 500, DisplayMode::Fill);
        for (clip, has_audio) in [("Audio.mkv", true), ("Silent.mkv", false)] {
            let source = fixture.join(clip);
            let asset = inspect(&source, None, temp.path(), &cancel).unwrap();
            assert_eq!(asset.audio.is_some(), has_audio);
            let trim = asset
                .snap(Trim {
                    start_us: 1_000_000,
                    end_us: 3_500_000,
                })
                .unwrap();
            let plan = Composition {
                intro: Some(image(&intro_path, 3_000, DisplayMode::Fit)),
                outro: has_audio.then(|| image(&outro_path, 4_033, DisplayMode::Center)),
            };
            let preview = composition::preview(&asset, trim, &plan, temp.path(), &cancel).unwrap();
            assert_eq!(preview.segments[0].end_us, 3_000_000);
            assert_eq!(preview.segments.last().unwrap().end_us, plan.duration(trim));
            let staging = temp.path().join("render.mp4");
            let destination = temp.path().join(format!("{clip}.mp4"));
            let mut receipt = None;
            export_composition(
                &asset,
                trim,
                &destination,
                &staging,
                &cancel,
                Some(&plan),
                |identity| {
                    receipt = Some(identity);
                    Ok(())
                },
                |_, _| {},
            )
            .unwrap();
            assert!(receipt.as_ref() == FileIdentity::read(&destination).ok().as_ref());
            assert!(!staging.exists());
            assert!(plan.originals_unchanged());
            let ffmpeg = Tools::detect().unwrap().root.join("ffmpeg.exe");
            for output in [&preview.path, &destination] {
                let frames = std::process::Command::new(&ffmpeg)
                    .args(["-v", "error", "-i"])
                    .arg(output)
                    .args([
                        "-map",
                        "0:v:0",
                        "-vf",
                        "crop=2:2:(iw-2)/2:(ih-2)/2,format=rgb24",
                        "-f",
                        "rawvideo",
                        "-pix_fmt",
                        "rgb24",
                        "-",
                    ])
                    .output()
                    .unwrap();
                assert!(frames.status.success());
                assert_eq!(frames.stdout.len() as i64 / 12, plan.frames(trim));
                let red = &frames.stdout[89 * 12..][..3];
                assert!(red[0] > 190 && red[1] < 35 && red[2] < 35);
                let clip = &frames.stdout[90 * 12..][..3];
                assert!(clip[1] > 65 && clip[0] < 35 && clip[2] < 35);
                if has_audio {
                    let offset = (preview.segments[1].end_us * 30 / 1_000_000) as usize * 12;
                    let blue = &frames.stdout[offset..][..3];
                    assert!(blue[2] > 190 && blue[0] < 35 && blue[1] < 35);
                }
            }
            println!(
                "{clip}: {} frames, {} us, audio={has_audio}",
                plan.frames(trim),
                plan.duration(trim)
            );
        }
    }
    #[test]
    #[ignore = "requires an authorized local video fixture and bundled ARM64 media tools"]
    fn native_studio_import_and_verified_export() {
        let input = PathBuf::from(std::env::var_os("XEN_STUDIO_TEST_INPUT").unwrap());
        let directory = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);
        #[cfg(all(
            feature = "studio-appcontainer",
            any(debug_assertions, feature = "installed")
        ))]
        let _broker = crate::studio::worker::enable_in_fixture(directory.path());
        let source = FileIdentity::read(&input).unwrap();
        let asset =
            inspect(&input, None, directory.path(), &cancel).expect("native import and proxy");
        let trim = asset
            .snap(Trim {
                start_us: 1_230_000,
                end_us: 3_770_000,
            })
            .unwrap();
        let destination = directory.path().join("Verified clip.mp4");
        let staging = directory.path().join("part.mp4");
        let bytes = export(&asset, trim, &destination, &staging, &cancel, |_, _| {})
            .expect("native encode, full decode, and publish");
        assert_eq!(fs::metadata(&destination).unwrap().len(), bytes);
        assert!(bytes > 0);
        assert!(
            export(&asset, trim, &destination, &staging, &cancel, |_, _| {})
                .unwrap_err()
                .contains("already exists")
        );
        assert!(free_space(directory.path(), u64::MAX)
            .unwrap_err()
            .contains("Not enough space"));
        assert!(FileIdentity::read(&input).unwrap() == source);
        let interrupted = tempfile::Builder::new()
            .prefix("test-studio-stage-")
            .tempdir_in(directory.path())
            .unwrap();
        let partial = interrupted.path().join("render.mp4");
        let cancelled_output = directory.path().join("Cancelled clip.mp4");
        let stopped = export(
            &asset,
            asset.full(),
            &cancelled_output,
            &partial,
            &cancel,
            |phase, percent| {
                if phase == "Rendering" && percent > 0 {
                    cancel.store(true, Ordering::Release);
                }
            },
        );
        assert!(stopped.unwrap_err().contains("cancelled"));
        assert!(!cancelled_output.exists());
        interrupted.close().unwrap();
        assert!(!partial.exists());
        assert!(FileIdentity::read(&input).unwrap() == source);

        println!(
            "Verified {} bytes, trim {:?}, source dimensions {} × {}",
            bytes, trim, asset.media.width, asset.media.height
        );
    }
}
