use super::*;
use serde::Deserialize;
use std::sync::Arc;

pub(crate) const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp"];
pub(crate) const DEFAULT_DURATION_MS: u32 = 3000;
const IMAGE_LIMIT: u64 = 20 * 1024 * 1024;
const IMAGE_DEMUXERS: &str = "png_pipe,jpeg_pipe,webp_pipe";
const FPS: i64 = 30;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum DisplayMode {
    Fit,
    Fill,
    Center,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Card {
    pub name: String,
    pub identity: FileIdentity,
    pub duration_ms: u32,
    pub mode: DisplayMode,
}

impl Card {
    pub fn valid_duration(duration_ms: u32) -> bool {
        (100..=30_000).contains(&duration_ms)
    }
    pub(in crate::studio) fn frames(&self) -> i64 {
        (i64::from(self.duration_ms) * FPS + 500) / 1000
    }
}

pub(crate) struct Image {
    pub id: Uuid,
    pub path: PathBuf,
    pub identity: FileIdentity,
    pub normalized: PathBuf,
    _dir: TempDir,
    _source: File,
}

fn still_input(path: &Path, formats: &str) -> Vec<String> {
    let mut args = strings(&[
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        formats,
        "-i",
    ]);
    args.push(path_arg(path));
    args
}

pub(crate) fn load_image(
    path: &Path,
    expected: Option<&FileIdentity>,
    cache: &Path,
    cancel: &AtomicBool,
) -> Result<Image, String> {
    let path = local_file(path)?;
    let extension = path
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    if !IMAGE_EXTENSIONS.contains(&extension.as_str()) {
        return Err("Choose a PNG, JPEG, or WebP still image.".into());
    }
    let source = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&path)
        .map_err(|_| "Could not open the image read-only.")?;
    let length = source
        .metadata()
        .map_err(|_| "Could not measure the image.")?
        .len();
    if length == 0 || length > IMAGE_LIMIT {
        return Err("Choose a nonempty image of at most 20 MiB.".into());
    }
    let identity = FileIdentity::from_file(&source).map_err(|_| "Could not identify the image.")?;
    if expected.is_some_and(|wanted| wanted != &identity) {
        return Err("The selected file does not match the saved image identity.".into());
    }
    let tools = Tools::detect()?;
    let mut args = strings(&["-v", "error", "-max_alloc", "67108864", "-threads", "1"]);
    args.extend(still_input(&path, IMAGE_DEMUXERS));
    args.extend(strings(&[
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=codec_name,width,height",
        "-of",
        "csv=p=0",
    ]));
    let mut header = String::new();
    crate::studio::run_worker(
        &tools.root.join("ffprobe.exe"),
        &args,
        None,
        cancel,
        Some(Duration::from_secs(15)),
        |line| {
            if header.is_empty() && line.len() < 128 {
                header.push_str(line);
            }
        },
    )
    .map_err(|error| format!("Could not inspect the selected image. {error}"))?;
    let max = 4096;
    let mut fields = header.split(',');
    let codec = fields.next();
    let width = fields
        .next()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let height = fields
        .next()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    if !matches!(codec, Some("png" | "mjpeg" | "webp"))
        || !(1..=max).contains(&width)
        || !(1..=max).contains(&height)
        || width * height > 12_000_000
    {
        return Err(
            "Choose a supported still with no side over 4096 pixels and at most 12 megapixels."
                .into(),
        );
    }
    if !super::super::ordinary_dir(cache) {
        return Err("The private preview cache is unavailable.".into());
    }
    let dir = tempfile::Builder::new()
        .prefix("xen-preview-")
        .tempdir_in(cache)
        .map_err(|_| "Could not create temporary image storage.")?;
    let normalized = dir.path().join("preview.png");
    let mut args = strings(&[
        "-v",
        "error",
        "-nostdin",
        "-xerror",
        "-n",
        "-max_alloc",
        "67108864",
        "-threads",
        "1",
    ]);
    args.extend(still_input(&path, IMAGE_DEMUXERS));
    args.extend(strings(&[
        "-map",
        "0:v:0",
        "-frames:v",
        "1",
        "-an",
        "-map_metadata",
        "-1",
        "-pix_fmt",
        "rgba",
        "-c:v",
        "png",
        "-threads:v",
        "1",
        "-f",
        "image2",
        "-update",
        "1",
    ]));
    args.push(path_arg(&normalized));
    crate::studio::run_worker(
        &tools.root.join("ffmpeg.exe"),
        &args,
        Some(&normalized),
        cancel,
        Some(Duration::from_secs(30)),
        |_| {},
    )
    .map_err(|error| format!("Could not decode the selected still image. {error}"))?;
    if !fs::metadata(&normalized).is_ok_and(|report| (1..=IMAGE_LIMIT).contains(&report.len())) {
        return Err("The decoded image exceeds the Studio preview limit.".into());
    }
    Ok(Image {
        id: Uuid::new_v4(),
        path,
        identity,
        normalized,
        _dir: dir,
        _source: source,
    })
}

#[derive(Clone, Default)]
pub(in crate::studio) struct Composition {
    pub intro: Option<(Arc<Image>, Card)>,
    pub outro: Option<(Arc<Image>, Card)>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Segment {
    pub name: &'static str,
    pub start_us: i64,
    pub end_us: i64,
}

fn microseconds(frames: i64) -> i64 {
    (frames * 1_000_000 + FPS / 2) / FPS
}
pub(in crate::studio) fn video_frames(trim: Trim) -> i64 {
    ((trim.end_us - trim.start_us) * FPS + 500_000)
        .div_euclid(1_000_000)
        .max(1)
}

pub(super) fn append_card_input(args: &mut Vec<String>, image: &Image) {
    args.extend(strings(&[
        "-framerate",
        "30",
        "-f",
        "image2",
        "-pattern_type",
        "none",
    ]));
    args.extend(still_input(&image.normalized, "image2"));
}

pub(super) fn card_filter(
    mode: DisplayMode,
    canvas: (u32, u32),
    dimensions: (u32, u32),
    frames: i64,
) -> String {
    let (canvas_w, canvas_h) = canvas;
    let (width, height) = dimensions;
    let repeat = frames - 1;
    let geometry = match mode {
        DisplayMode::Fit => format!("scale={canvas_w}:{canvas_h}:force_original_aspect_ratio=decrease,pad={canvas_w}:{canvas_h}:(ow-iw)/2:(oh-ih)/2"),
        DisplayMode::Fill => format!("scale={canvas_w}:{canvas_h}:force_original_aspect_ratio=increase,crop={canvas_w}:{canvas_h}"),
        DisplayMode::Center => format!("crop=min(iw\\,{canvas_w}):min(ih\\,{canvas_h}),pad={canvas_w}:{canvas_h}:(ow-iw)/2:(oh-ih)/2"),
    };
    format!("loop=loop={repeat}:size=1:start=0,setpts=N/(30*TB),format=rgba,{geometry},scale={width}:{height},setsar=1,format=yuv420p")
}

impl Composition {
    pub fn has_cards(&self) -> bool {
        self.intro.is_some() || self.outro.is_some()
    }

    pub fn segments(&self, trim: Trim) -> Vec<Segment> {
        let mut last = 0;
        let mut segments = Vec::new();
        let mut add = |name, frames| {
            let start_us = microseconds(last);
            last += frames;
            segments.push(Segment {
                name,
                start_us,
                end_us: microseconds(last),
            });
        };
        if let Some((_, card)) = &self.intro {
            add("Intro", card.frames());
        }
        add("Video", video_frames(trim));
        if let Some((_, card)) = &self.outro {
            add("Outro", card.frames());
        }
        segments
    }

    pub fn frames(&self, trim: Trim) -> i64 {
        video_frames(trim)
            + self.intro.as_ref().map_or(0, |(_, card)| card.frames())
            + self.outro.as_ref().map_or(0, |(_, card)| card.frames())
    }

    pub fn duration(&self, trim: Trim) -> i64 {
        microseconds(self.frames(trim))
    }

    pub fn originals_unchanged(&self) -> bool {
        [&self.intro, &self.outro]
            .into_iter()
            .flatten()
            .all(|(image, _)| {
                FileIdentity::read(&image.path).ok().as_ref() == Some(&image.identity)
            })
    }

    pub(super) fn graph(&self, render: &Render<'_>, args: &mut Vec<String>) -> String {
        let asset = render.asset;
        let (width, height) = render.dimensions;
        let (canvas_w, canvas_h) = (asset.media.width & !1, asset.media.height & !1);
        let (first, end) = render.indices();
        let frames = video_frames(render.trim);
        let audio = asset.audio;
        let mut graph = format!("[0:{}]trim=start_frame={first}:end_frame={end},setpts=PTS-STARTPTS,fps=30:start_time=0,tpad=stop_mode=clone:stop_duration=1,trim=end_frame={frames},scale={width}:{height},setsar=1,format=yuv420p[v0]", asset.video);
        if let Some(index) = audio {
            let start = seconds(asset.clock.origin + render.trim.start_us);
            let end = seconds(asset.clock.origin + render.trim.end_us);
            let length = seconds(microseconds(frames));
            graph.push_str(&format!(";[0:{index}]atrim=start={start}:end={end},asetpts=PTS-({start})/TB,aresample=48000:async=1:first_pts=0[audio];anullsrc=r=48000:cl=stereo:d={length}[silence];[silence][audio]amix=inputs=2:duration=first:normalize=0[a0]"));
        }
        let mut labels = String::new();
        let mut input = 1;
        for (number, card) in [(0, &self.intro), (1, &self.outro)] {
            if number == 1 {
                labels.push_str("[v0]");
                if audio.is_some() {
                    labels.push_str("[a0]");
                }
            }
            let Some((image, card)) = card else {
                continue;
            };
            append_card_input(args, image);
            let count = card.frames();
            let filter = card_filter(card.mode, (canvas_w, canvas_h), (width, height), count);
            graph.push_str(&format!(";[{input}:v]{filter}[v{input}]"));
            labels.push_str(&format!("[v{input}]"));
            if audio.is_some() {
                graph.push_str(&format!(
                    ";anullsrc=r=48000:cl=stereo:d={},asetpts=PTS-STARTPTS[a{input}]",
                    seconds(microseconds(count))
                ));
                labels.push_str(&format!("[a{input}]"));
            }
            input += 1;
        }
        graph.push_str(&format!(
            ";{labels}concat=n={input}:v=1:a={}[sequence]{};[sequence]settb=1/30,setpts=N[v]",
            u8::from(audio.is_some()),
            if audio.is_some() { "[a]" } else { "" }
        ));
        graph
    }
}

pub(crate) struct Preview {
    pub id: Uuid,
    pub path: PathBuf,
    pub segments: Vec<Segment>,
    pub(super) _dir: TempDir,
}

pub(in crate::studio) fn preview(
    asset: &Asset,
    trim: Trim,
    composition: &Composition,
    cache: &Path,
    cancel: &AtomicBool,
) -> Result<Preview, String> {
    if !super::super::ordinary_dir(cache) {
        return Err("The private preview cache is unavailable.".into());
    }
    let dir = tempfile::Builder::new()
        .prefix("xen-preview-")
        .tempdir_in(cache)
        .map_err(|_| "Could not create the composition preview folder.")?;
    let path = dir.path().join("preview.mp4");
    let source = (asset.media.width, asset.media.height);
    let scale = (960.0 / f64::from(source.0))
        .min(540.0 / f64::from(source.1))
        .min(1.0);
    let dimensions = (
        ((f64::from(source.0) * scale) as u32 & !1).max(2),
        ((f64::from(source.1) * scale) as u32 & !1).max(2),
    );
    let tools = Tools::detect()?;
    let render = Render {
        asset,
        trim,
        dimensions,
        preview: true,
        path: &path,
        composition: Some(composition),
    };
    render.encode(&tools, cancel, |_| {})?;
    if !fs::metadata(&path).is_ok_and(|file| file.len() < PREVIEW_LIMIT) {
        return Err("The composition preview exceeds the 48 MiB limit.".into());
    }
    render.verify(&tools, cancel, false)?;
    Ok(Preview {
        id: Uuid::new_v4(),
        path,
        segments: composition.segments(trim),
        _dir: dir,
    })
}
