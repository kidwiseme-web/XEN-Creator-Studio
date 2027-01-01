use super::*;
use std::sync::Arc;

const FPS: i64 = 30;
const SAMPLES_PER_FRAME: i64 = 1600;
const SAMPLE_RATE: u32 = 48_000;

pub(in crate::studio) struct Sequence {
    pub clips: Vec<(Arc<Asset>, Trim)>,
    pub cards: composition::Composition,
    pub mix: Option<crate::studio::audio::RenderMix>,
    pub captions: Option<String>,
    pub preset: crate::studio::ExportPreset,
    pub fades: Vec<(u32, u32)>,
    pub logo: Option<(Arc<composition::Image>, crate::studio::logo::Settings)>,
    pub overlays: Vec<(Arc<composition::Image>, crate::studio::Overlay, Option<(u32, u32)>)>,
    pub redactions: Vec<crate::studio::redact::Region>,
    pub crop: Option<crate::studio::redact::Crop>,
    pub reframe: Option<Vec<crate::studio::reframe::ReframeView>>,
}

impl Sequence {
    pub(in crate::studio) fn export(
        &self,
        destination: &Path,
        staging: &Path,
        cancel: &AtomicBool,
        before_publish: impl FnOnce(FileIdentity) -> Result<(), String>,
        mut report: impl FnMut(&str, u8),
    ) -> Result<u64, String> {
        super::super::require_sequence_worker()?;
        if fs::symlink_metadata(destination).is_ok() {
            return Err("That destination already exists. Choose a new file name.".into());
        }
        let (args, output) = self.arguments(staging, false, false)?;
        if !self.sources_unchanged() {
            return Err("An original source changed. Relink the original before exporting.".into());
        }
        let tools = Tools::detect()?;
        report("Rendering", 0);
        #[cfg(test)]
        let rendering = super::super::recovery_qa::tool_checkpoint("export-rendering");
        let mut last = 0;
        crate::studio::run_caption_render(
            &tools.root.join("ffmpeg.exe"),
            &args,
            staging,
            self.captions.as_deref(),
            cancel,
            Duration::from_secs(3600),
            |line| {
                if let Some(frame) = line
                    .strip_prefix("frame=")
                    .and_then(|n| n.trim().parse::<i64>().ok())
                {
                    let percent = (frame.saturating_mul(100) / output.frames).clamp(0, 99) as u8;
                    if percent > last {
                        last = percent;
                        report("Rendering", percent);
                    }
                }
            },
        )?;
        #[cfg(test)]
        {
            drop(rendering);
            super::super::recovery_qa::checkpoint("export-rendered", 0)?;
        }
        report("Verifying", 99);
        let bytes = output.verify(&tools, staging, cancel)?;
        if !self.sources_unchanged() {
            return Err("An original source changed before export finished.".into());
        }
        finalize_export(staging, destination, cancel, before_publish)?;
        Ok(bytes)
    }

    fn sources_unchanged(&self) -> bool {
        self.clips.iter().all(|(asset, _)| {
            FileIdentity::read(&asset.path).ok().as_ref() == Some(&asset.identity)
        }) && self.cards.originals_unchanged()
            && self.logo.as_ref().is_none_or(|(image, _)| {
                FileIdentity::read(&image.path).ok().as_ref() == Some(&image.identity)
            })
            && self.overlays.iter().all(|(image, _, _)| {
                FileIdentity::read(&image.path).ok().as_ref() == Some(&image.identity)
            })
            && self
                .mix
                .as_ref()
                .is_none_or(crate::studio::audio::RenderMix::unchanged)
    }

    pub(in crate::studio) fn preview(
        &self,
        cache: &Path,
        cancel: &AtomicBool,
    ) -> Result<composition::Preview, String> {
        super::super::require_sequence_worker()?;
        if !super::super::ordinary_dir(cache) || !self.sources_unchanged() {
            return Err(
                "The preview cache or one of the authorized sources is unavailable.".into(),
            );
        }
        let dir = tempfile::Builder::new()
            .prefix("xen-preview-")
            .tempdir_in(cache)
            .map_err(|_| "Could not create the mixed preview cache.")?;
        let path = dir.path().join("preview.mp4");
        let (args, output) = self.arguments(&path, true, false)?;
        if output.frames > 120 * FPS {
            return Err("Mixed preview supports up to two minutes. The full mix remains available for verified export.".into());
        }
        let tools = Tools::detect()?;
        crate::studio::run_caption_render(
            &tools.root.join("ffmpeg.exe"),
            &args,
            &path,
            self.captions.as_deref(),
            cancel,
            Duration::from_secs(180),
            |_| {},
        )?;
        if output.verify(&tools, &path, cancel)? >= PREVIEW_LIMIT || !self.sources_unchanged() {
            return Err(
                "The mixed preview exceeded its cache budget or an original changed.".into(),
            );
        }
        Ok(composition::Preview {
            id: Uuid::new_v4(),
            path,
            _dir: dir,
            segments: vec![composition::Segment {
                name: "Mixed production",
                start_us: 0,
                end_us: output.frames * 1_000_000 / FPS,
            }],
        })
    }

    pub(in crate::studio) fn transcription_pcm(
        &self,
        staging: &Path,
        cancel: &AtomicBool,
    ) -> Result<i64, String> {
        super::super::require_sequence_worker()?;
        if !self.sources_unchanged() {
            return Err("An original changed before transcription.".into());
        }
        let (args, output) = self.arguments(staging, false, true)?;
        let tools = Tools::detect()?;
        super::super::run_worker(
            &tools.root.join("ffmpeg.exe"),
            &args,
            Some(staging),
            cancel,
            Some(Duration::from_secs(600)),
            |_| {},
        )?;
        if !self.sources_unchanged() {
            return Err("An original changed during transcription.".into());
        }
        Ok(output.frames)
    }

    fn arguments(
        &self,
        staging: &Path,
        preview: bool,
        audio_only: bool,
    ) -> Result<(Vec<String>, Output), String> {
        let (first, _) = self.clips.first().ok_or("Choose at least two clips.")?;
        let (width, height) = self.preset.size((first.media.width, first.media.height));
        let scale = if preview {
            (640.0 / f64::from(width))
                .min(360.0 / f64::from(height))
                .min(1.0)
        } else {
            1.0
        };
        let dimensions = (
            ((f64::from(width) * scale) as u32 & !1).max(2),
            ((f64::from(height) * scale) as u32 & !1).max(2),
        );
        let audio = audio_only
            || self.mix.is_some()
            || self.clips.iter().any(|(asset, _)| asset.audio.is_some());
        let mut args = strings(&[
            "-hide_banner",
            "-v",
            "error",
            "-nostdin",
            "-n",
            "-xerror",
            "-filter_complex_threads",
            "2",
            "-copyts",
        ]);
        // Limit queued frames separately from decoder, encoder and staging allocations.
        // A 384-frame ceiling leaves headroom for the 20 supported inputs and guards
        // against a repeat of the unbounded concat queue. It is not a byte limit.
        args.extend(strings(&["-filter_buffered_frames", "384"]));
        let mut count = 0;
        let mut graph = Vec::new();
        let mut labels = String::new();
        let mut frames = 0;
        if let Some((image, card)) = &self.cards.intro {
            if audio_only {
                let id = 0;
                let card_frames = card.frames();
                frames += card_frames;
                graph.push(format!(
                    "{}[a{id}]",
                    silence(card_frames * SAMPLES_PER_FRAME)
                ));
                labels.push_str(&format!("[a{id}]"));
            } else {
                frames += add_card(
                    &mut args,
                    &mut graph,
                    &mut labels,
                    &mut count,
                    0,
                    image,
                    card,
                    dimensions,
                    audio,
                );
            }
        }
        for (index, (asset, trim)) in self.clips.iter().enumerate() {
            if asset.snap(*trim)? != *trim {
                return Err("A trim range no longer matches the original video frames.".into());
            }
            // A shared decoded stream can fill every inactive concat branch at once.
            // Independent readers let concat pull each clip in sequence. The broker
            // maps repeated paths to a single immutable staged file.
            let input = count;
            count += 1;
            args.extend(strings(&["-threads", "2"]));
            #[cfg(test)]
            if super::super::recovery_qa::armed_tool() {
                args.push("-re".into());
            }
            args.extend(input_args(&asset.path));
            let id = index + 1;
            let start_frame = asset.clock.nearest(trim.start_us);
            let end_frame = asset.clock.nearest(trim.end_us);
            let clip_frames = composition::video_frames(*trim);
            frames += clip_frames;
            if !audio_only {
                let (w, h) = dimensions;
                let video = asset.video;
                let (head, tail) = self.fades.get(index).copied().unwrap_or_default();
                if i64::from(head + tail) > clip_frames {
                    return Err("A transition no longer fits the normalized clip.".into());
                }
                let mut fade = String::new();
                if head > 0 {
                    fade.push_str(&format!(",fade=t=in:s=0:n={}", head - 1));
                }
                if tail > 0 {
                    fade.push_str(&format!(
                        ",fade=t=out:s={}:n={}",
                        clip_frames - i64::from(tail),
                        tail - 1
                    ));
                }
                let picture = match self
                    .reframe
                    .as_ref()
                    .filter(|_| crate::studio::reframe::applicable(self.preset))
                    .and_then(|paths| paths.get(index))
                {
                    Some(path) => crate::studio::reframe::filter_for(path, w, h),
                    None => format!(
                        "scale={w}:{h}:force_original_aspect_ratio=decrease:force_divisible_by=2,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1"
                    ),
                };
                graph.push(format!(
                "[{input}:{video}]trim=start_frame={start_frame}:end_frame={end_frame},setpts=PTS-STARTPTS,fps={FPS}:start_time=0,tpad=stop_mode=clone:stop={clip_frames},trim=end_frame={clip_frames},{picture},format=yuv420p,settb=1/{FPS},setpts=N{fade}[v{id}]",
            ));
                labels.push_str(&format!("[v{id}]"));
            }
            if audio {
                let samples = clip_frames * SAMPLES_PER_FRAME;
                match asset.audio {
                    Some(stream) => {
                        let start = seconds(asset.clock.origin + trim.start_us);
                        let end = seconds(asset.clock.origin + trim.end_us);
                        graph.push(format!("[{input}:{stream}]atrim=start={start}:end={end},asetpts=PTS-({start})/TB,aresample={SAMPLE_RATE}:async=1:first_pts=0,aformat=sample_rates={SAMPLE_RATE}:channel_layouts=stereo[aud{id}]"));
                        graph.push(format!("{}[sil{id}]", silence(samples)));
                        graph.push(format!("[sil{id}][aud{id}]amix=inputs=2:duration=first:normalize=0,atrim=end_sample={samples},asetpts=N/SR/TB[a{id}]"));
                    }
                    None => graph.push(format!("{}[a{id}]", silence(samples))),
                }
                labels.push_str(&format!("[a{id}]"));
            }
        }
        if let Some((image, card)) = &self.cards.outro {
            if audio_only {
                let id = self.clips.len() + 1;
                let card_frames = card.frames();
                frames += card_frames;
                graph.push(format!(
                    "{}[a{id}]",
                    silence(card_frames * SAMPLES_PER_FRAME)
                ));
                labels.push_str(&format!("[a{id}]"));
            } else {
                frames += add_card(
                    &mut args,
                    &mut graph,
                    &mut labels,
                    &mut count,
                    self.clips.len() + 1,
                    image,
                    card,
                    dimensions,
                    audio,
                );
            }
        }
        if frames > MAX_TIME / 1_000_000 * FPS {
            return Err("The normalized sequence is longer than the one-hour export limit.".into());
        }
        let segments = self.clips.len()
            + usize::from(self.cards.intro.is_some())
            + usize::from(self.cards.outro.is_some());
        if audio_only {
            graph.push(format!("{labels}concat=n={segments}:v=0:a=1[joined_audio]"));
            let samples = frames * SAMPLES_PER_FRAME;
            if let Some(mix) = &self.mix {
                mix.add_graph(&mut args, &mut graph, count, samples)?;
            } else {
                graph.push(format!("[joined_audio]apad=whole_len={samples},atrim=end_sample={samples},asetpts=N/SR/TB[a]"));
            }
            args.extend(strings(&[
                "-filter_complex",
                &graph.join(";"),
                "-map",
                "[a]",
                "-vn",
                "-ac",
                "1",
                "-ar",
                "16000",
                "-c:a",
                "pcm_s16le",
                "-fflags",
                "+bitexact",
                "-flags:a",
                "+bitexact",
                "-map_metadata",
                "-1",
                "-map_chapters",
                "-1",
                "-f",
                "wav",
            ]));
            args.push(path_arg(staging));
            return Ok((
                args,
                Output {
                    dimensions,
                    frames,
                    audio,
                },
            ));
        }
        let audio_label = if audio { "[joined_audio]" } else { "" };
        graph.push(format!(
            "{labels}concat=n={segments}:v=1:a={}[joined_video]{audio_label}",
            u8::from(audio)
        ));
        let finish = if self.captions.is_some() {
            format!(",{}", crate::studio::captions::ASS_FILTER)
        } else {
            String::new()
        };
        let mut video_input = "[joined_video]".to_string();
        if let Some(crop) = &self.crop {
            if !crop.is_identity() {
                graph.push(format!(
                    "{video_input}{}[cropped]",
                    crate::studio::redact::crop_filter(crop, dimensions)
                ));
                video_input = "[cropped]".to_string();
            }
        }
        for (index, region) in self.redactions.iter().enumerate() {
            let (w, h) = (i64::from(dimensions.0), i64::from(dimensions.1));
            let x = (w * i64::from(region.x) / 100) & !1;
            let y = (h * i64::from(region.y) / 100) & !1;
            let rw = ((w * i64::from(region.width) / 100) & !1).max(2).min(w - x);
            let rh = ((h * i64::from(region.height) / 100) & !1).max(2).min(h - y);
            let enable = crate::studio::redact::enable_expression(region.start_ms, region.end_ms);
            use crate::studio::redact::Mode;
            match region.mode {
                Mode::Cover => {
                    let color = region.color.as_deref().unwrap_or("#000000");
                    graph.push(format!(
                        "{video_input}drawbox=x={x}:y={y}:w={rw}:h={rh}:color=0x{}:t=fill{enable}[clean{index}]",
                        &color[1..]
                    ));
                }
                Mode::Blur => {
                    graph.push(format!("{video_input}split[main{index}][part{index}]"));
                    graph.push(format!(
                        "[part{index}]crop={rw}:{rh}:{x}:{y},gblur=sigma=18:steps=2[blur{index}]"
                    ));
                    graph.push(format!(
                        "[main{index}][blur{index}]overlay=x={x}:y={y}{enable}[clean{index}]"
                    ));
                }
                Mode::Pixelate => {
                    graph.push(format!("{video_input}split[main{index}][part{index}]"));
                    graph.push(format!(
                        "[part{index}]crop={rw}:{rh}:{x}:{y},pixelize=w=24:h=24[mosaic{index}]"
                    ));
                    graph.push(format!(
                        "[main{index}][mosaic{index}]overlay=x={x}:y={y}{enable}[clean{index}]"
                    ));
                }
            }
            video_input = format!("[clean{index}]");
        }
        if let Some((logo, settings)) = &self.logo {
            let index = count;
            count += 1;
            composition::append_card_input(&mut args, logo);
            let (x, y) = match (settings.x_pct, settings.y_pct) {
                (Some(px), Some(py)) => (
                    format!("(W-w)*{px}/100"),
                    format!("(H-h)*{py}/100"),
                ),
                _ => settings.corner.coordinates(dimensions),
            };
            let bound = (dimensions.0.min(dimensions.1) * u32::from(settings.size) / 100).max(2);
            let opacity = f64::from(settings.opacity) / 100.0;
            let enable = crate::studio::redact::enable_expression(settings.start_ms, settings.end_ms);
            graph.push(format!("[{index}:v]scale={bound}:{bound}:force_original_aspect_ratio=decrease,format=rgba,colorchannelmixer=aa={opacity:.2}[brand]"));
            graph.push(format!(
                "{video_input}[brand]overlay=x={x}:y={y}:eof_action=repeat{enable}[branded]"
            ));
            video_input = "[branded]".to_string();
        }
        for (index, (image, overlay, range)) in self.overlays.iter().enumerate() {
            if !overlay.enabled { continue; }
            let input = count;
            count += 1;
            composition::append_card_input(&mut args, image);
            let opacity = f64::from(overlay.opacity) / 100.0;
            let enable = range.map_or_else(String::new, |(start, end)| {
                crate::studio::redact::enable_expression(Some(start), Some(end))
            });
            let margin_x = (dimensions.0 / 20).max(2);
            let margin_y = (dimensions.1 / 20).max(2);
            let (bound, x, y) = match overlay.position {
                crate::studio::OverlayPosition::Full => (
                    format!("{}:{}", dimensions.0, dimensions.1),
                    "(W-w)/2".to_string(), "(H-h)/2".to_string(),
                ),
                crate::studio::OverlayPosition::Center => {
                    let bound = (dimensions.0.min(dimensions.1) * 40 / 100).max(2);
                    (format!("{bound}:{bound}"), "(W-w)/2".to_string(), "(H-h)/2".to_string())
                }
                position => {
                    let bound = (dimensions.0.min(dimensions.1) * 25 / 100).max(2);
                    let (x, y) = match position {
                        crate::studio::OverlayPosition::TopLeft => (margin_x.to_string(), margin_y.to_string()),
                        crate::studio::OverlayPosition::Top => ("(W-w)/2".to_string(), margin_y.to_string()),
                        crate::studio::OverlayPosition::TopRight => (format!("W-w-{margin_x}"), margin_y.to_string()),
                        crate::studio::OverlayPosition::BottomLeft => (margin_x.to_string(), format!("H-h-{margin_y}")),
                        crate::studio::OverlayPosition::Bottom => ("(W-w)/2".to_string(), format!("H-h-{margin_y}")),
                        crate::studio::OverlayPosition::BottomRight => (format!("W-w-{margin_x}"), format!("H-h-{margin_y}")),
                        _ => unreachable!(),
                    };
                    (format!("{bound}:{bound}"), x, y)
                }
            };
            graph.push(format!(
                "[{input}:v]scale={bound}:force_original_aspect_ratio=decrease,format=rgba,colorchannelmixer=aa={opacity:.2}[ov{index}]"
            ));
            graph.push(format!(
                "{video_input}[ov{index}]overlay=x={x}:y={y}:eof_action=repeat{enable}[overlaid{index}]"
            ));
            video_input = format!("[overlaid{index}]");
        }
        graph.push(format!("{video_input}settb=1/{FPS},setpts=N{finish}[v]"));
        if audio {
            let samples = frames * SAMPLES_PER_FRAME;
            if let Some(mix) = &self.mix {
                mix.add_graph(&mut args, &mut graph, count, samples)?;
            } else {
                graph.push(format!("[joined_audio]apad=whole_len={samples},atrim=end_sample={samples},asetpts=N/SR/TB[a]"));
            }
        }
        args.extend(strings(&[
            "-filter_complex",
            &graph.join(";"),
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
            if preview { "ultrafast" } else { "veryfast" },
            "-crf",
            if preview { "31" } else { "21" },
            "-pix_fmt",
            "yuv420p",
            "-fps_mode",
            "cfr",
            "-r",
            "30",
            "-enc_time_base:v",
            "1/30",
            "-video_track_timescale",
            "90000",
            "-movflags",
            "+faststart",
        ]));
        if audio {
            args.extend(strings(&["-map", "[a]", "-c:a", "aac", "-b:a", "192k"]));
        }
        if preview {
            args.extend(strings(&["-g", "15", "-fs", &PREVIEW_LIMIT.to_string()]));
        }
        args.extend(strings(&["-progress", "pipe:1", "-nostats", "-f", "mp4"]));
        args.push(path_arg(staging));
        Ok((
            args,
            Output {
                dimensions,
                frames,
                audio,
            },
        ))
    }
}

fn silence(samples: i64) -> String {
    format!("anullsrc=r={SAMPLE_RATE}:cl=stereo,atrim=end_sample={samples},asetpts=N/SR/TB")
}

fn add_card(
    args: &mut Vec<String>,
    graph: &mut Vec<String>,
    labels: &mut String,
    count: &mut usize,
    id: usize,
    image: &composition::Image,
    card: &composition::Card,
    dimensions: (u32, u32),
    audio: bool,
) -> i64 {
    let input = *count;
    *count += 1;
    composition::append_card_input(args, image);
    let frames = card.frames();
    let filter = composition::card_filter(card.mode, dimensions, dimensions, frames);
    graph.push(format!("[{input}:v]{filter}[v{id}]"));
    labels.push_str(&format!("[v{id}]"));
    if audio {
        graph.push(format!("{}[a{id}]", silence(frames * SAMPLES_PER_FRAME)));
        labels.push_str(&format!("[a{id}]"));
    }
    frames
}

struct Output {
    dimensions: (u32, u32),
    frames: i64,
    audio: bool,
}

impl Output {
    fn verify(&self, tools: &Tools, path: &Path, cancel: &AtomicBool) -> Result<u64, String> {
        let bytes = fs::metadata(path)
            .map_err(|_| "The rendered MP4 is missing.")?
            .len();
        let data = probe(tools, path, &["-count_packets", "-show_entries",
            "stream=codec_type,codec_name,width,height,nb_read_packets,avg_frame_rate,sample_rate,channels,duration,start_time:format=format_name,duration"], cancel)?;
        let streams = data["streams"]
            .as_array()
            .ok_or("The rendered MP4 has no streams.")?;
        let duration = self.frames as f64 / FPS as f64;
        let close = |entry: &Value, field, wanted: f64| {
            entry[field]
                .as_str()
                .and_then(|value| value.parse::<f64>().ok())
                .is_some_and(|actual| (actual - wanted).abs() <= 0.035)
        };
        let (w, h) = self.dimensions;
        let valid_video = streams.first().is_some_and(|v| {
            v["codec_type"] == "video"
                && v["codec_name"] == "h264"
                && v["width"] == w
                && v["height"] == h
                && v["avg_frame_rate"] == "30/1"
                && v["nb_read_packets"]
                    .as_str()
                    .and_then(|n| n.parse::<i64>().ok())
                    == Some(self.frames)
                && close(v, "start_time", 0.0)
                && close(v, "duration", duration)
        });
        let valid_audio = streams.get(1).is_some_and(|a| {
            a["codec_type"] == "audio"
                && a["codec_name"] == "aac"
                && a["sample_rate"] == "48000"
                && a["channels"] == 2
                && a["nb_read_packets"]
                    .as_str()
                    .and_then(|n| n.parse::<i64>().ok())
                    .is_some_and(|n| n > 0)
                && close(a, "start_time", 0.0)
                && close(a, "duration", duration)
        });
        if bytes == 0
            || !valid_video
            || (self.audio && !valid_audio)
            || streams.len() != 1 + usize::from(self.audio)
            || !close(&data["format"], "duration", duration)
            || !data["format"]["format_name"]
                .as_str()
                .is_some_and(|formats| formats.split(',').any(|f| f == "mp4"))
        {
            return Err("The rendered MP4 does not match the sequence's frame count, duration, or audio layout.".into());
        }
        decode_output(tools, path, cancel)?;
        Ok(bytes)
    }
}

#[cfg(all(test, debug_assertions, feature = "studio-appcontainer"))]
mod tests {
    use super::*;
    use crate::studio::{
        commit_project, export_staged, read_project, validate_project, worker, Clip, ClipAction,
        Project, Session,
    };
    use std::process::{Command, Stdio};

    fn ff(tools: &Tools, args: &[&str]) -> Vec<u8> {
        let output = Command::new(tools.root.join("ffmpeg.exe"))
            .args(["-v", "error", "-nostdin"])
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    }

    #[test]
    #[ignore = "requires Windows ARM64 tools and AppContainer"]
    fn native_studio_sequence_order_audio_and_cancellation() {
        let root = tempfile::tempdir().unwrap();
        let cache = root.path();
        let _worker = worker::enable_in_fixture(cache).expect("test broker");
        let tools = Tools::detect().unwrap();
        let red = cache.join("Red.mkv");
        let blue = cache.join("Blue.mkv");
        ff(
            &tools,
            &[
                "-f",
                "lavfi",
                "-i",
                "color=red:s=320x180:r=24:d=2",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=44100:duration=2",
                "-c:v",
                "ffv1",
                "-threads:v",
                "1",
                "-c:a",
                "pcm_s16le",
                red.to_str().unwrap(),
            ],
        );
        ff(
            &tools,
            &[
                "-f",
                "lavfi",
                "-i",
                "color=blue:s=160x120:r=25:d=3",
                "-c:v",
                "ffv1",
                "-threads:v",
                "1",
                blue.to_str().unwrap(),
            ],
        );
        let original = [fs::read(&red).unwrap(), fs::read(&blue).unwrap()];
        let cancel = AtomicBool::new(false);
        let red_asset = Arc::new(inspect(&red, None, cache, &cancel).unwrap());
        let blue_asset = Arc::new(inspect(&blue, None, cache, &cancel).unwrap());
        let mut edit_session = Session {
            project: Some(Project::single(Clip::from_asset(&red_asset))),
            assets: vec![Arc::clone(&red_asset)],
            ..Session::default()
        };
        let first = edit_session.clip().unwrap().id;
        edit_session
            .edit_sequence(first, ClipAction::Split, None, Some(1_013_001))
            .unwrap();
        let right = edit_session.clip().unwrap().id;
        let split = edit_session.project.as_ref().unwrap();
        assert_eq!(split.clips[0].trim.end_us, 1_000_000);
        assert_eq!(split.clips[1].trim.start_us, 1_000_000);
        assert_eq!(
            edit_session.view().sequence_duration_us,
            red_asset.media.duration_us
        );
        edit_session.restore_edit(false).unwrap();
        assert_eq!(edit_session.clip().unwrap().id, first);
        edit_session.restore_edit(true).unwrap();
        assert_eq!(edit_session.clip().unwrap().id, right);
        assert!(edit_session
            .edit_sequence(right, ClipAction::Split, None, Some(1_000_000))
            .is_err());
        println!("Native split snapped both sides to one frame. Undo and redo preserved identities and duration.");

        let trimmed = red_asset
            .snap(Trim {
                start_us: 500_000,
                end_us: 1_500_000,
            })
            .unwrap();
        let journal = cache.join("studio-export-recovery.json");
        let run = |sequence: &Sequence, name: &str, report: &mut dyn FnMut(&str, u8)| {
            let out = cache.join(name);
            export_staged(&out, &journal, &cancel, |stage, receipt| {
                sequence.export(&out, stage, &cancel, receipt, report)
            })
            .map(|_| out)
        };
        let mut sequence = Sequence {
            captions: None,
            preset: Default::default(),
            fades: Vec::new(),
            logo: None,
            redactions: Vec::new(),
            crop: None,
            reframe: None,
            clips: vec![
                (blue_asset.clone(), blue_asset.full()),
                (red_asset.clone(), trimmed),
            ],
            cards: composition::Composition::default(),
            mix: None,
            overlays: Vec::new(),
        };
        let first = run(&sequence, "Two.mp4", &mut |_, _| {}).unwrap();
        let existing = fs::read(&first).unwrap();
        assert!(run(&sequence, "Two.mp4", &mut |_, _| {})
            .unwrap_err()
            .contains("already exists"));
        assert_eq!(fs::read(&first).unwrap(), existing);
        sequence.clips.push((red_asset.clone(), red_asset.full()));
        sequence.clips.rotate_right(1);
        let three = run(&sequence, "Three.mp4", &mut |_, _| {}).unwrap();

        let pixels = ff(
            &tools,
            &[
                "-i",
                three.to_str().unwrap(),
                "-vf",
                "crop=2:2:158:88,scale=1:1,format=rgb24",
                "-fps_mode",
                "passthrough",
                "-f",
                "rawvideo",
                "-",
            ],
        );
        assert_eq!(pixels.len(), 180 * 3);
        for (index, rgb) in pixels.chunks_exact(3).enumerate() {
            let is_blue = (60..150).contains(&index);
            assert!(
                if is_blue {
                    rgb[2] > 225 && rgb[0] < 30
                } else {
                    rgb[0] > 225 && rgb[2] < 30
                },
                "Frame {index}: {rgb:?}"
            );
        }
        let pcm = ff(
            &tools,
            &[
                "-i",
                three.to_str().unwrap(),
                "-vn",
                "-ac",
                "1",
                "-c:a",
                "pcm_s16le",
                "-f",
                "s16le",
                "-",
            ],
        );
        let samples = pcm
            .chunks_exact(2)
            .map(|p| i16::from_le_bytes([p[0], p[1]]).unsigned_abs() as usize)
            .collect::<Vec<_>>();
        assert!((288_000..289_024).contains(&samples.len()));
        // Check every tenth of a second away from a codec join.
        for chunk in 0..60 {
            if matches!(chunk, 0 | 19 | 20 | 49 | 50 | 59) {
                continue;
            }
            let average = samples[chunk * 4800..(chunk + 1) * 4800]
                .iter()
                .sum::<usize>()
                / 4800;
            assert!(
                if (20..50).contains(&chunk) {
                    average < 6
                } else {
                    average > 500
                },
                "Audio slot {chunk}: {average}"
            );
        }
        let error = run(&sequence, "Cancelled.mp4", &mut |phase, _| {
            if phase == "Verifying" {
                cancel.store(true, Ordering::Release);
            }
        })
        .unwrap_err();
        assert_eq!(error, super::super::super::CANCELLED);
        assert!(!cache.join("Cancelled.mp4").exists());
        assert!(!journal.exists());

        cancel.store(false, Ordering::Release);
        let exhausted = cache.join("Resource exhaustion.mp4");
        let previous = crate::guardian::guardian_worker_snapshot().unwrap().latest_id();
        let error = export_staged(&exhausted, &journal, &cancel, |stage, _| {
            let (mut args, _) = sequence.arguments(stage, false, false)?;
            let limit = args.iter().position(|arg| arg == "-filter_buffered_frames").unwrap();
            args[limit + 1] = "1".into();
            crate::studio::run_caption_render(
                &tools.root.join("ffmpeg.exe"), &args, stage, None, &cancel,
                Duration::from_secs(30), |_| {},
            )?;
            Err("The bounded exhaustion fixture unexpectedly completed.".into())
        }).unwrap_err();
        assert!(error.contains("reached a memory limit"), "{error}");
        assert!(crate::guardian::guardian_worker_snapshot().unwrap()
            .contains_outcome_after(previous, crate::guardian::Outcome::ResourceLimit));
        assert!(!exhausted.exists());
        assert!(!journal.exists());
        run(&sequence, "After resource failure.mp4", &mut |_, _| {}).unwrap();
        assert!(!fs::read_dir(cache).unwrap().flatten().any(|entry| entry
            .file_name()
            .to_string_lossy()
            .starts_with(".xen-studio-stage-")));
        assert_eq!(
            [fs::read(&red).unwrap(), fs::read(&blue).unwrap()],
            original
        );
    }
    #[test]
    #[ignore = "benchmarks isolated production with pinned Windows ARM64 tools"]
    fn native_studio_timeline_production_matrix() {
        use sha2::{Digest, Sha256};
        use std::time::Instant;

        let root = tempfile::tempdir().unwrap();
        let folder = root.path();
        let _broker = worker::enable_in_fixture(folder).expect("isolated worker");
        let tools = Tools::detect().unwrap();
        let cancel = AtomicBool::new(false);
        let mut inputs = Vec::new();
        let mut assets = Vec::new();
        let mut markers = Vec::<[u8; 3]>::new();
        let mut registered = 0;
        for index in 0..20u8 {
            let path = folder.join(format!("Timeline {index:02}.mp4"));
            let (resolution, fps) = match index {
                17 => ("360x640", 24),
                18 => ("640x360", 25),
                _ => ("1280x720", 30),
            };
            let rgb = [
                32 + (index % 5) * 46,
                32 + (index / 5) * 57,
                64 + (index % 3) * 60,
            ];
            let marker = format!(
                "color=0x{:02x}{:02x}{:02x}:s={resolution}:r={fps}:d=10",
                rgb[0], rgb[1], rgb[2]
            );
            let tone = format!(
                "sine=frequency={}:sample_rate=44100:duration=10",
                320 + u16::from(index) * 23
            );
            let mut args = vec!["-f", "lavfi", "-i", &marker];
            if index % 2 == 0 {
                args.extend(["-f", "lavfi", "-i", &tone, "-c:a", "aac"]);
            }
            args.extend([
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-threads:v",
                "2",
                "-pix_fmt",
                "yuv420p",
                path.to_str().unwrap(),
            ]);
            ff(&tools, &args);
            let pixel = ff(
                &tools,
                &[
                    "-i",
                    path.to_str().unwrap(),
                    "-frames:v",
                    "1",
                    "-vf",
                    "scale=1:1,format=rgb24",
                    "-f",
                    "rawvideo",
                    "-",
                ],
            );
            markers.push(pixel.try_into().expect("one RGB pixel"));
            let start = Instant::now();
            let asset = inspect_source(&path, None, folder, &cancel).unwrap();
            registered += start.elapsed().as_millis();
            assert!(!asset.has_preview());
            assert!((9_999_000..=10_001_000).contains(&asset.media.duration_us));
            inputs.push((path.clone(), Sha256::digest(fs::read(path).unwrap())));
            assets.push(Arc::new(asset));
        }
        println!(
            "20 distinct authorized sources registered in {registered} ms, zero preview proxies"
        );

        let narration = std::env::var_os("XEN_GENERATED_NARRATION_FIXTURE").map(PathBuf::from);
        let mut audio_fixture = (narration.is_some()
            || std::env::var_os("XEN_AUDIO_MATRIX").is_some())
        .then(|| crate::studio::audio::AudioFixture::new(folder, &tools, &cancel));
        let narration_reference = narration.as_ref().map(|path| {
            let duration = audio_fixture
                .as_mut()
                .unwrap()
                .add_generated_narration(path, &cancel);
            let mono_48k = ff(
                &tools,
                &[
                    "-xerror",
                    "-i",
                    path.to_str().unwrap(),
                    "-vn",
                    "-ar",
                    "48000",
                    "-ac",
                    "1",
                    "-c:a",
                    "pcm_s16le",
                    "-f",
                    "s16le",
                    "-",
                ],
            );
            assert!((mono_48k.len() as u64 / 2).abs_diff(duration) <= 2);
            (duration, mono_48k)
        });
        let automatic = std::env::var_os("XEN_ASR_PRODUCTION_MATRIX").is_some();
        let finish = automatic || std::env::var_os("XEN_FINISHING_MATRIX").is_some();
        let branding = finish.then(|| {
            let path = folder.join("Brand control.png");
            ff(
                &tools,
                &[
                    "-f",
                    "lavfi",
                    "-i",
                    "color=lime:s=80x80",
                    "-frames:v",
                    "1",
                    "-update",
                    "1",
                    path.to_str().unwrap(),
                ],
            );
            let digest = Sha256::digest(fs::read(&path).unwrap());
            let asset = Arc::new(composition::load_image(&path, None, folder, &cancel).unwrap());
            let settings = crate::studio::logo::Settings {
                corner: crate::studio::logo::Corner::TopLeft,
                size: 15,
                opacity: 100,
                ..Default::default()
            };
            (asset, settings, digest)
        });
        let cases = [
            ("A", 3, 10),
            ("B", 5, 6),
            ("C", 6, 10),
            ("baseline-eight", 8, 10),
            ("D", 9, 10),
            ("E", 12, 10),
            ("F", 20, 6),
            ("G", 0, 0),
        ];
        let template_matrix = std::env::var_os("XEN_TEMPLATE_PRODUCTION_MATRIX").is_some();
        let journal = folder.join("studio-export-recovery.json");
        let reliability = std::env::var_os("XEN_TEST_SEQUENCE_RELIABILITY").is_some();
        for (label, count, seconds) in cases {
            if reliability && !matches!(label, "E" | "G") {
                continue;
            }
            let template = if template_matrix {
                let Some(index) = "ABCDEF".chars().position(|id| label.len() == 1 && label.starts_with(id)) else { continue; };
                Some(crate::studio::templates::TemplateId::ALL[index])
            } else { None };
            if automatic && !matches!(label, "A" | "B" | "C" | "D" | "E" | "F") {
                continue;
            }
            if !template_matrix && !automatic && narration_reference.is_some() && !matches!(label, "C" | "E" | "F") {
                continue;
            }
            let items: Vec<(usize, i64, i64)> = if label == "G" {
                vec![(17, 1, 3), (18, 2, 7), (0, 0, 2), (0, 2, 4), (17, 4, 7)]
            } else {
                (0..count).map(|index| (index, 0, seconds)).collect()
            };
            let clips = items
                .iter()
                .map(|&(index, start, end)| {
                    let asset = &assets[index];
                    let trim = asset
                        .snap(Trim {
                            start_us: start * 1_000_000,
                            end_us: (end * 1_000_000).min(asset.media.duration_us),
                        })
                        .unwrap();
                    (Arc::clone(asset), trim)
                })
                .collect::<Vec<_>>();
            let mut project = template.map(crate::studio::templates::instantiate)
                .unwrap_or_else(|| Project::single(Clip::from_asset(&clips[0].0)));
            project.clips = clips
                .iter()
                .map(|(asset, trim)| {
                    let mut clip = Clip::from_asset(asset);
                    clip.trim = *trim;
                    clip
                })
                .collect();
            project.upgrade_capacity();
            if template_matrix { assert!(crate::studio::templates::export_allowed(&project)); }
            if let Some(fixture) = &audio_fixture {
                project.schema_version = project.schema_version.max(5);
                project.audio = Some(fixture.render.mix.clone());
            }
            if let Some((logo, settings, _)) = &branding {
                crate::studio::captions::add_finishing_fixture(&mut project);
                project.logo = Some(crate::studio::logo::Logo {
                    name: "Brand control.png".into(),
                    identity: logo.identity.clone(),
                    settings: *settings,
                });
                project
                    .transitions
                    .push(crate::studio::transitions::Transition {
                        left: project.clips[0].id,
                        right: project.clips[1].id,
                        kind: crate::studio::transitions::Kind::DipBlack,
                        frames: 8,
                    });
            }
            if automatic && matches!(label, "A" | "B") {
                project.export_preset = crate::studio::ExportPreset::Vertical;
            }
            let mut sequence = Sequence {
                captions: crate::studio::captions::render_captions(&project).unwrap(),
                preset: project.export_preset,
                fades: crate::studio::transitions::plan(&project).unwrap(),
                logo: branding
                    .as_ref()
                    .map(|(logo, settings, _)| (logo.clone(), *settings)),
                redactions: Vec::new(),
                crop: None,
                reframe: None,
                clips,
                cards: composition::Composition::default(),
                mix: audio_fixture
                    .as_ref()
                    .map(|fixture| crate::studio::audio::RenderMix {
                        mix: fixture.render.mix.clone(),
                        sources: fixture.render.sources.clone(),
                    }),
                overlays: Vec::new(),
            };
            if automatic {
                let wav = folder.join(format!("{label}-production.wav"));
                let expected: i64 = items.iter().map(|(_, start, end)| end - start).sum();
                assert_eq!(
                    sequence.transcription_pcm(&wav, &cancel).unwrap(),
                    expected * FPS
                );
                let started = Instant::now();
                let mut segments = crate::studio::transcription::recognize_production_fixture(
                    folder, &wav, &cancel,
                )
                .unwrap();
                let expected_marker = |cues: &[crate::studio::transcription::Segment]| {
                    cues.iter().any(|cue| {
                        cue.start_ms < 26_000
                            && cue.end_ms > 17_500
                            && cue.text.to_lowercase().contains("thursday")
                    })
                };
                let source = if expected_marker(&segments) {
                    "edited mix"
                } else {
                    println!("Production {label}: the mixed synthetic control did not preserve the known speech marker.");
                    let mix = sequence.mix.take().unwrap();
                    let mut narration = crate::studio::audio::RenderMix {
                        mix: mix.mix.clone(),
                        sources: mix.sources.clone(),
                    };
                    narration.mix.original.mute = true;
                    narration.mix.clips.retain(|clip| {
                        clip.placement.track == crate::studio::audio::Track::Narration
                    });
                    sequence.mix = Some(narration);
                    let stem = folder.join(format!("{label}-narration.wav"));
                    assert_eq!(
                        sequence.transcription_pcm(&stem, &cancel).unwrap(),
                        expected * FPS
                    );
                    sequence.mix = Some(mix);
                    segments = crate::studio::transcription::recognize_production_fixture(
                        folder, &stem, &cancel,
                    )
                    .unwrap();
                    assert!(
                        expected_marker(&segments),
                        "The narration stem lost the known marker in {label}"
                    );
                    "narration stem"
                };
                let cue_count = segments.len();
                project.captions = None;
                let identity = crate::studio::captions::transcription_basis(&project).unwrap();
                let studio = crate::studio::Studio::new(folder);
                studio.session().unwrap().project = Some(project);
                crate::studio::captions::place_transcript(&studio, 0, segments, Some(&identity))
                    .unwrap();
                project = studio.session().unwrap().project.clone().unwrap();
                sequence.captions = crate::studio::captions::render_captions(&project).unwrap();
                println!("Production {label}: {cue_count} automatic captions, {} ms recognition using the {source}", started.elapsed().as_millis());
            }
            validate_project(&project).unwrap();
            let project_path = folder.join(format!("{label}.xenproj"));
            commit_project(&project_path, &project, None).unwrap();
            assert!(read_project(&project_path).unwrap() == project);
            let destination = folder.join(format!("{label}.mp4"));
            let started = Instant::now();
            let mut verifying_at = None;
            let bytes = export_staged(&destination, &journal, &cancel, |staging, receipt| {
                sequence.export(&destination, staging, &cancel, receipt, |stage, _| {
                    if stage == "Verifying" {
                        verifying_at = Some(started.elapsed().as_millis());
                    }
                })
            })
            .unwrap_or_else(|error| panic!("Benchmark {label}: {error}"));
            let elapsed = started.elapsed();
            let probe = Command::new(tools.root.join("ffprobe.exe"))
                .args([
                    "-v",
                    "error",
                    "-count_frames",
                    "-show_streams",
                    "-show_format",
                    "-of",
                    "json",
                ])
                .arg(&destination)
                .output()
                .unwrap();
            assert!(probe.status.success());
            let json: serde_json::Value = serde_json::from_slice(&probe.stdout).unwrap();
            let video = &json["streams"][0];
            let audio = &json["streams"][1];
            let expected_seconds: i64 = items.iter().map(|(_, start, end)| end - start).sum();
            let frames = expected_seconds * FPS;
            assert_eq!(video["codec_name"], "h264");
            assert_eq!(video["avg_frame_rate"], "30/1");
            assert_eq!(video["nb_read_frames"], frames.to_string());
            let first_media = &sequence.clips[0].0.media;
            let (output_width, output_height) = sequence
                .preset
                .size((first_media.width, first_media.height));
            assert_eq!(video["width"], output_width);
            assert_eq!(video["height"], output_height);
            assert_eq!(audio["codec_name"], "aac");
            assert_eq!(audio["sample_rate"], "48000");
            assert_eq!(audio["channels"], 2);
            let actual: f64 = json["format"]["duration"]
                .as_str()
                .unwrap()
                .parse()
                .unwrap();
            assert!((actual - expected_seconds as f64).abs() <= 0.034);
            let dims = (
                video["width"].as_u64().unwrap(),
                video["height"].as_u64().unwrap(),
            );
            let crop = format!(
                "crop=2:2:{}:{},scale=1:1,format=rgb24",
                dims.0 / 2 - 1,
                dims.1 / 2 - 1
            );
            let pixels = ff(
                &tools,
                &[
                    "-xerror",
                    "-i",
                    destination.to_str().unwrap(),
                    "-vf",
                    &crop,
                    "-fps_mode",
                    "passthrough",
                    "-f",
                    "rawvideo",
                    "-",
                ],
            );
            assert_eq!(pixels.len(), frames as usize * 3);
            let pcm = ff(
                &tools,
                &[
                    "-xerror",
                    "-i",
                    destination.to_str().unwrap(),
                    "-vn",
                    "-ac",
                    "1",
                    "-c:a",
                    "pcm_s16le",
                    "-f",
                    "s16le",
                    "-",
                ],
            );
            let audio_samples = pcm.len() / 2;
            assert!((expected_seconds as usize * 48_000
                ..expected_seconds as usize * 48_000 + 1024)
                .contains(&audio_samples));
            let mut offset = 0;
            for (slot_index, &(index, begin, end)) in items.iter().enumerate() {
                let length = (end - begin) as usize;
                for (frame, pixel) in pixels[offset * 90..(offset + length) * 90]
                    .chunks_exact(3)
                    .enumerate()
                {
                    if finish
                        && ((slot_index == 0 && frame >= length * 30 - 8)
                            || (slot_index == 1 && frame < 8))
                    {
                        if (slot_index == 0 && frame == length * 30 - 1)
                            || (slot_index == 1 && frame == 0)
                        {
                            assert!(
                                pixel.iter().all(|value| *value < 15),
                                "Expected dip boundary black in {label}"
                            );
                        }
                        continue;
                    }
                    assert!(
                        pixel
                            .iter()
                            .zip(markers[index])
                            .all(|(channel, expected)| channel.abs_diff(expected) < 16),
                        "Incorrect marker in {label} at segment {offset}: {pixel:?}, expected {:?}",
                        markers[index]
                    );
                }
                let slot = (offset * 48_000 + 4000) * 2;
                let sample_magnitude = pcm[slot..slot + 8000]
                    .chunks_exact(2)
                    .map(|sample| {
                        usize::from(i16::from_le_bytes([sample[0], sample[1]]).unsigned_abs())
                    })
                    .sum::<usize>()
                    / 4000;
                let overlaps_narration = narration_reference.as_ref().is_some_and(|(length, _)| {
                    offset >= 18 && (offset - 18) as u64 * 48_000 < *length
                });
                if overlaps_narration || (audio_fixture.is_some() && offset < 7) {
                    offset += length;
                    continue;
                }
                assert!(
                    if index % 2 == 0 {
                        sample_magnitude > 400
                    } else {
                        sample_magnitude < 10
                    },
                    "Unexpected sound level in {label} at {offset}: {sample_magnitude}"
                );
                offset += length;
            }
            if let Some(fixture) = &audio_fixture {
                fixture.verify_signal(&pcm);
                if let Some((_, reference)) = &narration_reference {
                    // Across all three cases, 18.25–19.75 seconds has no clip audio or fixture tones.
                    let pcm16 = |pair: &[u8]| f64::from(i16::from_le_bytes([pair[0], pair[1]]));
                    let a = 12_000;
                    let b = 84_000;
                    let offset = 18 * 48_000;
                    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
                    for (source, output) in reference[a * 2..b * 2]
                        .chunks_exact(2)
                        .zip(pcm[(offset + a) * 2..(offset + b) * 2].chunks_exact(2))
                    {
                        let x = pcm16(source);
                        let y = pcm16(output);
                        xy += x * y;
                        xx += x * x;
                        yy += y * y;
                    }
                    let correlation = xy / f64::sqrt(xx * yy);
                    let level = f64::sqrt(yy / xx);
                    let expected_level = 0.85 * 0.80 * std::f64::consts::FRAC_1_SQRT_2;
                    assert!(correlation > 0.98 && (level - expected_level).abs() < 0.025,
                        "Narration placement/gain at 18s: correlation={correlation:.4}, level={level:.4}");
                    println!("Generated narration at 18s: correlation={correlation:.4}, level={level:.4}");
                }
                if label == "A" {
                    let before = Instant::now();
                    let preview = sequence.preview(folder, &cancel).unwrap();
                    let preview_pcm = ff(
                        &tools,
                        &[
                            "-xerror",
                            "-i",
                            preview.path.to_str().unwrap(),
                            "-vn",
                            "-ac",
                            "1",
                            "-c:a",
                            "pcm_s16le",
                            "-f",
                            "s16le",
                            "-",
                        ],
                    );
                    assert_eq!(preview_pcm.len(), pcm.len());
                    fixture.verify_signal(&preview_pcm);
                    println!(
                        "Mixed 30-second owned preview and independent audio verification: {} ms",
                        before.elapsed().as_millis()
                    );
                }
            }
            if let Some((logo, _, before)) = &branding {
                assert_eq!(&Sha256::digest(fs::read(&logo.path).unwrap()), before);
                let filter = format!(
                    "crop=2:2:{}:{},scale=1:1,format=rgb24",
                    dims.0 / 20 + 12,
                    dims.1 / 20 + 12
                );
                let pixel = ff(
                    &tools,
                    &[
                        "-ss",
                        "0.1",
                        "-i",
                        destination.to_str().unwrap(),
                        "-frames:v",
                        "1",
                        "-vf",
                        &filter,
                        "-f",
                        "rawvideo",
                        "-",
                    ],
                );
                assert_eq!(pixel.len(), 3);
                assert!(pixel[1] > 210 && pixel[0] < 50);
            }
            println!("{label}: {count} requested, {} verified segments, {actual:.3}s, {frames} frames, {audio_samples} PCM samples, {}x{}, {bytes} bytes, render {} ms, pipeline {} ms",
                items.len(), dims.0, dims.1, verifying_at.unwrap(), elapsed.as_millis());
        }
        if let Some(fixture) = &audio_fixture {
            fixture.verify_sources();
        }
        for (path, before) in inputs {
            assert_eq!(Sha256::digest(fs::read(path).unwrap()), before);
        }
        assert!(!journal.exists());
        assert!(assets.iter().all(|asset| !asset.has_preview()));
        println!("All source SHA-256 values matched. Export generated no source proxies.");
    }
}
