//! Smart reframe: local subject tracking for vertical (9:16) and square (1:1) exports.
//! FFmpeg samples frames at 2 per second on a 96x54 grid. No model, network or paid service is used.

use super::*;
use crate::Tools;
use serde::Serialize;
use std::time::Duration;

pub(super) const SAMPLE_FPS: u32 = 2;
pub(super) const SAMPLE_INTERVAL_MS: u32 = 1000 / SAMPLE_FPS;
pub(super) const OUTPUT_FPS: u32 = 30;
const GRID_W: usize = 96;
const GRID_H: usize = 54;
const FRAME_BYTES: usize = GRID_W * GRID_H * 3;
const MAX_SAMPLES: usize = 20_000;
const EMA_ALPHA: f64 = 0.40;
const DEAD_ZONE_FRACTION: f64 = 0.03;
const MAX_STEP_FRACTION: f64 = 0.14;
const STEP_GAIN: f64 = 0.65;
const MAX_SEGMENTS: usize = 400;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReframePoint {
    pub t_ms: u32,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReframeView {
    pub preset: String,
    pub source_width: u32,
    pub source_height: u32,
    pub crop_width: u32,
    pub crop_height: u32,
    pub clip_start_us: i64,
    pub clip_end_us: i64,
    pub sample_fps: u32,
    pub sample_count: u32,
    pub points: Vec<ReframePoint>,
    pub duration_ms: u32,
    pub first_center: [f64; 2],
    pub last_center: [f64; 2],
    pub movement_px_per_sec: f64,
    pub clamped_frames: u32,
    pub clamped_samples: u32,
    pub subject_inside_samples: u32,
    pub analysis_ms: u64,
}

#[derive(Clone)]
pub(super) struct Cached {
    pub key: String,
    pub view: ReframeView,
}

pub(crate) fn preset_label(preset: ExportPreset) -> &'static str {
    match preset {
        ExportPreset::Vertical => "vertical",
        ExportPreset::Square => "square",
        ExportPreset::Widescreen => "widescreen",
        ExportPreset::Portrait => "portrait",
        ExportPreset::H264Mp4 => "h264Mp4",
    }
}

pub(crate) fn applicable(preset: ExportPreset) -> bool {
    matches!(preset, ExportPreset::Vertical | ExportPreset::Square)
}

pub(super) fn cache_key(clip: &Clip, asset: &Asset, preset: ExportPreset) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}",
        clip.id,
        clip.trim.start_us,
        clip.trim.end_us,
        asset.id,
        asset.media.width,
        asset.media.height,
        preset_label(preset)
    )
}

pub(super) struct PathData {
    pub crop_width: u32,
    pub crop_height: u32,
    pub points: Vec<ReframePoint>,
    pub duration_ms: u32,
    pub first_center: [f64; 2],
    pub last_center: [f64; 2],
    pub movement_px_per_sec: f64,
    pub clamped_frames: u32,
    pub clamped_samples: u32,
    pub subject_inside_samples: u32,
}

/// Size of the crop window in source pixels for a target canvas.
/// The window has the target aspect ratio (rounded to even pixels) and never exceeds the source.
pub(crate) fn crop_window(source: (u32, u32), canvas: (u32, u32)) -> (u32, u32) {
    let (sw, sh, tw, th) = (source.0, source.1, canvas.0, canvas.1);
    if sw < 2 || sh < 2 || tw == 0 || th == 0 {
        return (2, 2);
    }
    let even = |value: f64| -> u32 { ((value.round().max(2.0) as u32) & !1).max(2) };
    if u64::from(sw) * u64::from(th) >= u64::from(sh) * u64::from(tw) {
        let ch = (sh & !1).max(2);
        let cw = even(f64::from(ch) * f64::from(tw) / f64::from(th)).min(sw & !1).max(2);
        (cw, ch)
    } else {
        let cw = (sw & !1).max(2);
        let ch = even(f64::from(cw) * f64::from(th) / f64::from(tw)).min(sh & !1).max(2);
        (cw, ch)
    }
}

fn round_even(value: f64) -> f64 {
    let rounded = value.round() as i32;
    (rounded & !1) as f64
}

fn median_window(desired: &[(f64, f64)], index: usize) -> (f64, f64) {
    let lo = index.saturating_sub(1);
    let hi = (index + 1).min(desired.len() - 1);
    let mut xs: Vec<f64> = (lo..=hi).map(|i| desired[i].0).collect();
    let mut ys: Vec<f64> = (lo..=hi).map(|i| desired[i].1).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (xs[xs.len() / 2], ys[ys.len() / 2])
}

/// Turn per-sample subject centers (normalized 0..1) into a smoothed, clamped crop path in source pixels.
pub(super) fn build_path(
    targets: &[(f64, f64)],
    interval_ms: u32,
    duration_ms: u32,
    source: (u32, u32),
    canvas: (u32, u32),
) -> Result<PathData, String> {
    if targets.is_empty() {
        return Err("Smart reframe found no frames to analyze in this clip. Next step: check the trim range, then try again.".into());
    }
    let (sw, sh) = (source.0 as f64, source.1 as f64);
    let (cw, ch) = crop_window(source, canvas);
    let max_x_raw = (source.0.saturating_sub(cw)) as f64;
    let max_y_raw = (source.1.saturating_sub(ch)) as f64;
    let max_x_even = ((source.0.saturating_sub(cw)) & !1) as f64;
    let max_y_even = ((source.1.saturating_sub(ch)) & !1) as f64;

    let mut desired = Vec::with_capacity(targets.len());
    let mut clamped_samples = 0u32;
    for &(cx, cy) in targets {
        let raw_x = cx.clamp(0.0, 1.0) * sw - cw as f64 / 2.0;
        let raw_y = cy.clamp(0.0, 1.0) * sh - ch as f64 / 2.0;
        let clamped_x = max_x_raw > 0.0 && (raw_x < 0.0 || raw_x > max_x_raw);
        let clamped_y = max_y_raw > 0.0 && (raw_y < 0.0 || raw_y > max_y_raw);
        if clamped_x || clamped_y {
            clamped_samples += 1;
        }
        desired.push((
            raw_x.clamp(0.0, max_x_even),
            raw_y.clamp(0.0, max_y_even),
        ));
    }

    let dead_zone = (cw as f64 * DEAD_ZONE_FRACTION).max(2.0);
    let max_step = (cw as f64 * MAX_STEP_FRACTION).max(2.0);
    let mut points = Vec::with_capacity(desired.len());
    let mut ema = desired[0];
    let mut current = (round_even(desired[0].0).clamp(0.0, max_x_even), round_even(desired[0].1).clamp(0.0, max_y_even));
    for (index, &(target_x, target_y)) in desired.iter().enumerate() {
        if index > 0 {
            let median = median_window(&desired, index);
            let _ = (target_x, target_y);
            ema.0 += EMA_ALPHA * (median.0 - ema.0);
            ema.1 += EMA_ALPHA * (median.1 - ema.1);
            let dx = ema.0 - current.0;
            let dy = ema.1 - current.1;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance > dead_zone {
                let scale = STEP_GAIN.min(max_step / distance);
                current.0 = (current.0 + dx * scale).clamp(0.0, max_x_even);
                current.1 = (current.1 + dy * scale).clamp(0.0, max_y_even);
            }
            current = (
                round_even(current.0).clamp(0.0, max_x_even),
                round_even(current.1).clamp(0.0, max_y_even),
            );
        }
        let t_ms = (index as u32).saturating_mul(interval_ms).min(duration_ms);
        points.push(ReframePoint {
            t_ms,
            x: current.0 as i32,
            y: current.1 as i32,
        });
    }

    let total_ms = duration_ms.max(interval_ms);
    let mut movement = 0.0f64;
    for pair in points.windows(2) {
        let dx = f64::from(pair[1].x - pair[0].x);
        let dy = f64::from(pair[1].y - pair[0].y);
        movement += (dx * dx + dy * dy).sqrt();
    }
    let movement_px_per_sec = movement / (f64::from(total_ms) / 1000.0);

    let frames = (u64::from(total_ms) * u64::from(OUTPUT_FPS) / 1000) as u32;
    let mut clamped_frames = 0u32;
    for frame in 0..frames {
        let t_ms = f64::from(frame) * 1000.0 / f64::from(OUTPUT_FPS);
        let (x, y) = position_at(&points, t_ms);
        let at_x_edge = max_x_even > 0.5 && (x <= 0.5 || x >= max_x_even - 0.5);
        let at_y_edge = max_y_even > 0.5 && (y <= 0.5 || y >= max_y_even - 0.5);
        if at_x_edge || at_y_edge {
            clamped_frames += 1;
        }
    }

    let mut subject_inside_samples = 0u32;
    for (index, &(cx, cy)) in targets.iter().enumerate() {
        let Some(point) = points.get(index) else { break };
        let px = cx.clamp(0.0, 1.0) * sw;
        let py = cy.clamp(0.0, 1.0) * sh;
        let inside_x = px >= f64::from(point.x) - 0.5 && px <= f64::from(point.x) + cw as f64 + 0.5;
        let inside_y = py >= f64::from(point.y) - 0.5 && py <= f64::from(point.y) + ch as f64 + 0.5;
        if inside_x && inside_y {
            subject_inside_samples += 1;
        }
    }

    let center = |point: &ReframePoint| -> [f64; 2] {
        [
            f64::from(point.x) + cw as f64 / 2.0,
            f64::from(point.y) + ch as f64 / 2.0,
        ]
    };
    let first_center = center(&points[0]);
    let last_center = center(points.last().unwrap());
    Ok(PathData {
        crop_width: cw,
        crop_height: ch,
        points,
        duration_ms: total_ms,
        first_center,
        last_center,
        movement_px_per_sec,
        clamped_frames,
        clamped_samples,
        subject_inside_samples,
    })
}

pub(super) fn position_at(points: &[ReframePoint], t_ms: f64) -> (f64, f64) {
    if points.is_empty() {
        return (0.0, 0.0);
    }
    if points.len() == 1 || t_ms <= f64::from(points[0].t_ms) {
        return (f64::from(points[0].x), f64::from(points[0].y));
    }
    for pair in points.windows(2) {
        let start = f64::from(pair[0].t_ms);
        let end = f64::from(pair[1].t_ms);
        if t_ms <= end {
            let span = (end - start).max(1.0);
            let k = ((t_ms - start) / span).clamp(0.0, 1.0);
            return (
                f64::from(pair[0].x) + f64::from(pair[1].x - pair[0].x) * k,
                f64::from(pair[0].y) + f64::from(pair[1].y - pair[0].y) * k,
            );
        }
    }
    let last = points.last().unwrap();
    (f64::from(last.x), f64::from(last.y))
}

fn axis_expression(points: &[ReframePoint], pick: impl Fn(&ReframePoint) -> i32) -> String {
    if points.is_empty() {
        return "0".into();
    }
    let first = pick(&points[0]);
    if points.iter().all(|point| pick(point) == first) {
        return first.to_string();
    }
    let mut series: Vec<(f64, i32)> = points
        .iter()
        .map(|point| (f64::from(point.t_ms) / 1000.0, pick(point)))
        .collect();
    if series.len() > MAX_SEGMENTS + 1 {
        let step = ((series.len() - 1) as f64 / MAX_SEGMENTS as f64).ceil() as usize;
        let step = step.max(1);
        let last = *series.last().unwrap();
        series = series
            .into_iter()
            .enumerate()
            .filter(|(index, _)| index % step == 0)
            .map(|(_, value)| value)
            .collect();
        if series.last().copied() != Some(last) {
            series.push(last);
        }
    }
    let count = series.len();
    let mut expr = series[count - 1].1.to_string();
    for index in (0..count - 1).rev() {
        let (t0, v0) = series[index];
        let (t1, v1) = series[index + 1];
        let span = t1 - t0;
        let segment = if v0 == v1 || span <= 0.0 {
            v0.to_string()
        } else {
            format!("{v0}+({v1}-{v0})*(t-{t0:.3})/{span:.3}")
        };
        expr = format!("if(lt(t\\,{t1:.3})\\,{segment}\\,{expr})");
    }
    let first_time = series[0].0;
    if first_time > 0.0 {
        expr = format!("if(lt(t\\,{first_time:.3})\\,{first}\\,{expr})");
    }
    expr
}

/// FFmpeg crop filter arguments (width, height, x expression, y expression) for a path.
pub(super) fn crop_filter(path: &ReframeView) -> String {
    let x = axis_expression(&path.points, |point| point.x);
    let y = axis_expression(&path.points, |point| point.y);
    format!(
        "crop={}:{}:{}:{}",
        path.crop_width, path.crop_height, x, y
    )
}

fn frame_gray(frame: &[u8]) -> Vec<f32> {
    let mut gray = Vec::with_capacity(GRID_W * GRID_H);
    for pixel in frame.chunks_exact(3) {
        gray.push(0.299 * f32::from(pixel[0]) + 0.587 * f32::from(pixel[1]) + 0.114 * f32::from(pixel[2]));
    }
    gray
}

/// Subject center for one sample (normalized 0..1): motion and skin-tone weighted, with detail as a fallback.
/// The bundled FFmpeg has no face detector filter and no face model is bundled, so the skin-tone weight
/// stands in for faces and the fallback is center when nothing stands out.
fn subject_target(frames: &[Vec<u8>], index: usize) -> (f64, f64) {
    let frame = &frames[index];
    let gray = frame_gray(frame);
    let previous = if index > 0 { Some(frame_gray(&frames[index - 1])) } else { None };
    let area = (GRID_W * GRID_H) as f64;

    let frame_mean = gray.iter().sum::<f32>() / gray.len().max(1) as f32;
    let mut motion_count = 0.0f64;
    let mut motion_mass = 0.0f64;
    let mut motion_x = 0.0f64;
    let mut motion_y = 0.0f64;
    let mut skin_count = 0.0f64;
    let mut skin_x = 0.0f64;
    let mut skin_y = 0.0f64;
    let mut edge_count = 0.0f64;
    let mut edge_mass = 0.0f64;
    let mut edge_x = 0.0f64;
    let mut edge_y = 0.0f64;

    for y in 0..GRID_H {
        for x in 0..GRID_W {
            let i = y * GRID_W + x;
            let pixel = &frame[i * 3..i * 3 + 3];
            let (r, g, b) = (i32::from(pixel[0]), i32::from(pixel[1]), i32::from(pixel[2]));
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            let is_skin = r > 95 && g > 40 && b > 20 && max - min > 15 && (r - g).abs() > 15 && r > g && r > b;
            if is_skin {
                skin_count += 1.0;
                skin_x += x as f64;
                skin_y += y as f64;
            }
            let gx = if x + 1 < GRID_W { (gray[i] - gray[i + 1]).abs() } else { 0.0 };
            let gy = if y + 1 < GRID_H { (gray[i] - gray[i + GRID_W]).abs() } else { 0.0 };
            let edge = gx + gy;
            if edge > 8.0 {
                edge_count += 1.0;
                edge_mass += f64::from(edge);
                edge_x += x as f64 * f64::from(edge);
                edge_y += y as f64 * f64::from(edge);
            }
            if let Some(previous) = &previous {
                let diff = (gray[i] - previous[i]).abs();
                if diff > 10.0 {
                    // Weight changed pixels by how much the current frame stands out: skin, edges and contrast.
                    let contrast = ((gray[i] - frame_mean).abs() / 64.0).min(1.0);
                    let weight = f64::from(diff) * (0.2 + f64::from(contrast) + if is_skin { 2.0 } else { 0.0 } + if edge > 8.0 { 1.0 } else { 0.0 });
                    motion_count += 1.0;
                    motion_mass += weight;
                    motion_x += x as f64 * weight;
                    motion_y += y as f64 * weight;
                }
            }
        }
    }

    let mut weight = 0.0f64;
    let mut sum_x = 0.0f64;
    let mut sum_y = 0.0f64;
    let motion_frac = motion_count / area;
    if motion_frac > 0.004 && motion_mass > 0.0 {
        let w = 0.65 * (motion_frac / 0.05).min(1.0);
        weight += w;
        sum_x += (motion_x / motion_mass) * w;
        sum_y += (motion_y / motion_mass) * w;
    }
    let skin_frac = skin_count / area;
    if (0.002..0.55).contains(&skin_frac) {
        let w = 0.55 * (skin_frac / 0.05).min(1.0);
        weight += w;
        sum_x += (skin_x / skin_count) * w;
        sum_y += (skin_y / skin_count) * w;
    }
    let edge_frac = edge_count / area;
    if edge_mass > 0.0 && edge_frac > 0.01 {
        let w = 0.20 * (edge_frac / 0.15).min(1.0);
        weight += w;
        sum_x += (edge_x / edge_mass) * w;
        sum_y += (edge_y / edge_mass) * w;
    }
    if weight < 0.05 {
        return (0.5, 0.5);
    }
    (
        (sum_x / weight) / (GRID_W - 1) as f64,
        (sum_y / weight) / (GRID_H - 1) as f64,
    )
}

/// Analyze a clip with FFmpeg and return the crop path. Uses only local tools and a temporary raw frame file.
pub(super) fn analyze(
    tools: &Tools,
    asset: &Asset,
    trim: Trim,
    preset: ExportPreset,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(u8),
) -> Result<ReframeView, String> {
    analyze_source(
        tools,
        &asset.path,
        (asset.media.width, asset.media.height),
        Some(format!("0:{}", asset.video_stream())),
        trim,
        preset,
        cancel,
        report,
    )
}

/// Same analysis for any local video file (used by Assistant reels).
pub(crate) fn analyze_file(
    tools: &Tools,
    path: &Path,
    dimensions: (u32, u32),
    start_ms: u64,
    end_ms: u64,
    preset: ExportPreset,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(u8),
) -> Result<ReframeView, String> {
    let trim = Trim {
        start_us: (start_ms as i64) * 1000,
        end_us: (end_ms as i64) * 1000,
    };
    analyze_source(tools, path, dimensions, None, trim, preset, cancel, report)
}

fn analyze_source(
    tools: &Tools,
    path: &Path,
    dimensions: (u32, u32),
    video_map: Option<String>,
    trim: Trim,
    preset: ExportPreset,
    cancel: &AtomicBool,
    report: &mut dyn FnMut(u8),
) -> Result<ReframeView, String> {
    if !applicable(preset) {
        return Err("Smart reframe works only for vertical and square exports.".into());
    }
    let started = std::time::Instant::now();
    let duration_ms = ((trim.end_us - trim.start_us).max(1) / 1000) as u32;
    let max_frames = ((u64::from(duration_ms) * u64::from(SAMPLE_FPS) / 1000) + 2)
        .min(MAX_SAMPLES as u64) as usize;
    let directory = tempfile::tempdir().map_err(|_| "Smart reframe could not prepare temporary storage.")?;
    let output = directory.path().join("samples.rgb");
    let start_s = trim.start_us as f64 / 1_000_000.0;
    let dur_s = (trim.end_us - trim.start_us) as f64 / 1_000_000.0;
    let mut args: Vec<String> = [
        "-hide_banner",
        "-v",
        "error",
        "-nostdin",
        "-xerror",
        "-threads",
        "2",
        "-ss",
        &format!("{start_s:.3}"),
        "-t",
        &format!("{dur_s:.3}"),
    ]
    .iter()
    .map(|value| (*value).to_string())
    .collect();
    args.extend(media::input_args(path));
    args.extend(media::strings(&["-map"]));
    args.push(video_map.unwrap_or_else(|| "0:v:0".into()));
    args.extend(media::strings(&[
        "-an",
        "-vf",
        "fps=2,scale=96:54:flags=bilinear,format=rgb24",
        "-frames:v",
        &max_frames.to_string(),
        "-f",
        "rawvideo",
    ]));
    args.push(media::path_arg(&output));
    if cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    report(5);
    let timeout = Duration::from_secs((dur_s * 30.0).clamp(60.0, 900.0) as u64);
    let run = run_worker(
        &tools.root.join("ffmpeg.exe"),
        &args,
        Some(&output),
        cancel,
        Some(timeout),
        |_| {},
    );
    if let Err(error) = run {
        if error == CANCELLED || cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        return Err(format!(
            "Smart reframe could not analyze the video. {error} Next step: check that the clip plays in Studio, then try again."
        ));
    }
    let bytes = fs::read(&output).map_err(|_| {
        "Smart reframe could not read the sampled frames. Next step: check that the clip plays in Studio, then try again.".to_string()
    })?;
    let frames: Vec<Vec<u8>> = bytes
        .chunks_exact(FRAME_BYTES)
        .take(MAX_SAMPLES)
        .map(|chunk| chunk.to_vec())
        .collect();
    if frames.is_empty() {
        return Err("Smart reframe found no frames to analyze in this clip. Next step: check the trim range, then try again.".into());
    }
    report(60);
    let targets: Vec<(f64, f64)> = (0..frames.len()).map(|index| subject_target(&frames, index)).collect();
    report(80);
    let canvas = preset.size(dimensions);
    let data = build_path(
        &targets,
        SAMPLE_INTERVAL_MS,
        duration_ms,
        dimensions,
        canvas,
    )?;
    let view = ReframeView {
        preset: preset_label(preset).into(),
        source_width: dimensions.0,
        source_height: dimensions.1,
        crop_width: data.crop_width,
        crop_height: data.crop_height,
        clip_start_us: trim.start_us,
        clip_end_us: trim.end_us,
        sample_fps: SAMPLE_FPS,
        sample_count: frames.len() as u32,
        points: data.points,
        duration_ms: data.duration_ms,
        first_center: data.first_center,
        last_center: data.last_center,
        movement_px_per_sec: data.movement_px_per_sec,
        clamped_frames: data.clamped_frames,
        clamped_samples: data.clamped_samples,
        subject_inside_samples: data.subject_inside_samples,
        analysis_ms: started.elapsed().as_millis() as u64,
    };
    report(100);
    Ok(view)
}

/// FFmpeg picture filter for one reframed clip: crop window that follows the path, then fill the target canvas.
pub(crate) fn filter_for(path: &ReframeView, width: u32, height: u32) -> String {
    format!("{},scale={width}:{height}:flags=bicubic,setsar=1", crop_filter(path))
}

/// Expected sample count at 2 per second for a clip range. Used in previews before analysis runs.
pub(crate) fn expected_samples_ms(start_ms: u64, end_ms: u64) -> u32 {
    let duration_ms = end_ms.saturating_sub(start_ms).max(1);
    ((duration_ms * u64::from(SAMPLE_FPS) / 1000).max(1)) as u32
}

/// Clamp a millisecond UI range to the exact asset clock, so a rounded full-clip
/// end (for example 13000 ms for a 12.999999 s asset) snaps to the last frame.
pub(crate) fn clamped_range_us(duration_us: i64, start_ms: u64, end_ms: u64) -> (i64, i64) {
    let end = ((end_ms as i64) * 1000).clamp(0, duration_us.max(0));
    let start = ((start_ms as i64) * 1000).clamp(0, end);
    (start, end)
}

/// One shared "smart reframe: ..." phrase for every audit entry.
pub(crate) fn audit_note(enabled: bool, formats: &[ExportPreset], ran: &[ReframeView]) -> String {
    let mut applicable_formats: Vec<ExportPreset> = Vec::new();
    for preset in formats {
        if applicable(*preset) && !applicable_formats.contains(preset) {
            applicable_formats.push(*preset);
        }
    }
    if applicable_formats.is_empty() {
        if formats.iter().any(|preset| *preset == ExportPreset::Widescreen) {
            return "off (wide stays unchanged)".into();
        }
        if formats.iter().any(|preset| matches!(preset, ExportPreset::H264Mp4 | ExportPreset::Portrait)) {
            return "off (source size export)".into();
        }
        return "off".into();
    }
    if !enabled {
        return "off".into();
    }
    if ran.is_empty() {
        return "on but did not run".into();
    }
    let names: Vec<&str> = applicable_formats.iter().map(|preset| preset_label(*preset)).collect();
    format!("ran for {} ({})", names.join(", "), summary(ran))
}

/// Short plain summary for the export audit line.
pub(crate) fn summary(paths: &[ReframeView]) -> String {
    let samples: u32 = paths.iter().map(|path| path.sample_count).sum();
    let clamped: u32 = paths.iter().map(|path| path.clamped_frames).sum();
    let movement = if paths.is_empty() {
        0.0
    } else {
        paths.iter().map(|path| path.movement_px_per_sec).sum::<f64>() / paths.len() as f64
    };
    let analysis: u64 = paths.iter().map(|path| path.analysis_ms).sum();
    let inside: u32 = paths.iter().map(|path| path.subject_inside_samples).sum();
    let first = paths.first().map(|path| path.first_center).unwrap_or([0.0, 0.0]);
    let last = paths.last().map(|path| path.last_center).unwrap_or([0.0, 0.0]);
    format!(
        "{} clip(s), {samples} samples at 2 per second, crop center ({:.0},{:.0}) to ({:.0},{:.0}) source px, movement {:.1} px/s, {clamped} frames at the frame edge, subject inside crop in {inside}/{samples} samples, analysis {analysis} ms",
        paths.len(),
        first[0],
        first[1],
        last[0],
        last[1],
        movement
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp(start: f64, end: f64, count: usize) -> Vec<(f64, f64)> {
        (0..count)
            .map(|i| {
                let k = i as f64 / (count - 1).max(1) as f64;
                (start + (end - start) * k, 0.5)
            })
            .collect()
    }

    #[test]
    fn crop_geometry_matches_target_aspect_without_black_bars() {
        assert_eq!(crop_window((1072, 720), (1080, 1920)), (404, 720));
        assert_eq!(crop_window((1920, 1080), (1080, 1920)), (608, 1080));
        assert_eq!(crop_window((1920, 1080), (1080, 1080)), (1080, 1080));
        assert_eq!(crop_window((1080, 1920), (1080, 1080)), (1080, 1080));
        assert_eq!(crop_window((1080, 1920), (1080, 1920)), (1080, 1920));
        for &(source, canvas) in &[
            ((1072u32, 720u32), (1080u32, 1920u32)),
            ((1920, 1080), (1080, 1920)),
            ((1920, 1080), (1080, 1080)),
            ((1080, 1920), (1080, 1080)),
            ((1280, 720), (1080, 1080)),
        ] {
            let (cw, ch) = crop_window(source, canvas);
            assert!(cw >= 2 && ch >= 2 && cw <= source.0 && ch <= source.1);
            assert_eq!(cw % 2, 0, "even crop width");
            assert_eq!(ch % 2, 0, "even crop height");
            let source_ratio = f64::from(cw) / f64::from(ch);
            let target_ratio = f64::from(canvas.0) / f64::from(canvas.1);
            assert!(
                (source_ratio - target_ratio).abs() / target_ratio < 0.01,
                "{source:?} -> {canvas:?}: {cw}x{ch} ratio {source_ratio} vs {target_ratio}"
            );
        }
    }

    #[test]
    fn path_is_smoothed_clamped_and_follows_the_subject() {
        // 12 s clip sampled twice per second, subject moving from left to right.
        let targets = ramp(0.05, 0.8, 24);
        let path = build_path(&targets, 500, 12_000, (1072, 720), (1080, 1920)).unwrap();
        assert_eq!(path.crop_width, 404);
        assert_eq!(path.crop_height, 720);
        assert_eq!(path.points.len(), 24);
        let max_x = ((1072 - 404) & !1) as i32;
        for point in &path.points {
            assert!(point.x >= 0 && point.x <= max_x, "x {} outside 0..{max_x}", point.x);
            assert!(point.y >= 0 && point.y <= 0, "y {} outside", point.y);
            assert_eq!(point.x % 2, 0);
        }
        assert_eq!(path.points.first().unwrap().t_ms, 0);
        assert_eq!(path.points.last().unwrap().t_ms, 11_500);
        // Subject moves right, so the crop center moves right without overshooting the raw target.
        assert!(path.last_center[0] > path.first_center[0] + 40.0, "center should move right: {:?} -> {:?}", path.first_center, path.last_center);
        assert!(path.movement_px_per_sec > 1.0, "movement {}", path.movement_px_per_sec);
        // Every step is bounded by the speed limit and stays inside the dead zone or moves smoothly.
        let max_step = (404.0 * MAX_STEP_FRACTION).max(2.0);
        for pair in path.points.windows(2) {
            let dx = f64::from(pair[1].x - pair[0].x);
            let dy = f64::from(pair[1].y - pair[0].y);
            assert!((dx * dx + dy * dy).sqrt() <= max_step + 2.0, "step {} exceeds {max_step}", dx);
        }
        // The subject stays inside the crop window for most samples (it starts centered and is followed).
        assert!(path.subject_inside_samples >= 20, "inside {}/24", path.subject_inside_samples);
        assert!(path.clamped_samples > 0, "subject at the left edge needs clamping at the start");
        assert!(path.clamped_frames > 0, "frames at the left edge should be counted");
    }

    #[test]
    fn path_holds_still_for_tiny_jitter_and_pushes_into_the_edge_when_needed() {
        // Tiny alternating jitter stays inside the dead zone: the path must not jitter.
        let jitter: Vec<(f64, f64)> = (0..20).map(|i| if i % 2 == 0 { (0.500, 0.5) } else { (0.504, 0.5) }).collect();
        let still = build_path(&jitter, 500, 10_000, (1072, 720), (1080, 1920)).unwrap();
        let first = still.points[0].x;
        assert!(still.points.iter().all(|point| point.x == first), "jitter moved the crop: {:?}", still.points);
        assert_eq!(still.movement_px_per_sec, 0.0);

        // Subject at the far right edge: crop clamps to the right bound.
        let right: Vec<(f64, f64)> = (0..10).map(|_| (1.0, 0.5)).collect();
        let edge = build_path(&right, 500, 5_000, (1072, 720), (1080, 1920)).unwrap();
        let max_x = ((1072 - 404) & !1) as i32;
        assert_eq!(edge.points[0].x, max_x);
        assert_eq!(edge.clamped_samples, 10);
        assert!(edge.clamped_frames >= 140, "clamped frames {}", edge.clamped_frames);
        assert_eq!(edge.subject_inside_samples, 10);
        // Wide source keeps full height, so y never moves and y is never clamped.
        assert!(edge.points.iter().all(|point| point.y == 0));

        // Vertical source to square: full width, y follows the subject and clamps at the bottom.
        let vertical: Vec<(f64, f64)> = (0..30).map(|i| if i < 5 { (0.5, 0.1) } else { (0.5, 1.0) }).collect();
        let square = build_path(&vertical, 500, 15_000, (1080, 1920), (1080, 1080)).unwrap();
        assert_eq!(square.crop_width, 1080);
        assert_eq!(square.crop_height, 1080);
        let max_y = ((1920 - 1080) & !1) as i32;
        assert!(square.points.iter().all(|point| point.x == 0));
        assert_eq!(square.points.first().unwrap().y, 0);
        // The dead zone stops just short of the exact bottom edge, never past it.
        assert!(square.points.last().unwrap().y >= 780 && square.points.last().unwrap().y <= max_y, "last y {}", square.points.last().unwrap().y);
        assert!(square.points.iter().all(|point| point.y <= max_y));
        assert_eq!(square.clamped_samples, 30);
    }

    #[test]
    fn smoothing_reduces_sample_to_sample_jitter() {
        let noisy: Vec<(f64, f64)> = (0..24)
            .map(|i| {
                let base = 0.5 + 0.02 * (i as f64);
                let shake = if i % 2 == 0 { -0.06 } else { 0.06 };
                (base + shake, 0.5)
            })
            .collect();
        let path = build_path(&noisy, 500, 12_000, (1072, 720), (1080, 1920)).unwrap();
        let raw_steps: f64 = (0..24)
            .map(|i| {
                let x = (noisy[i].0 * 1072.0 - 202.0).clamp(0.0, 668.0);
                let px = (noisy[i.saturating_sub(1)].0 * 1072.0 - 202.0).clamp(0.0, 668.0);
                if i == 0 { 0.0 } else { (x - px).abs() }
            })
            .sum();
        let smooth_steps: f64 = path
            .points
            .windows(2)
            .map(|pair| f64::from(pair[1].x - pair[0].x).abs())
            .sum();
        assert!(smooth_steps < raw_steps * 0.6, "smooth {smooth_steps} vs raw {raw_steps}");
    }

    #[test]
    fn crop_expressions_are_constant_or_piecewise_linear_and_clamped() {
        let static_path = build_path(&vec![(0.5, 0.5); 4], 500, 2_000, (1072, 720), (1080, 1920)).unwrap();
        let view = ReframeView {
            preset: "vertical".into(),
            source_width: 1072,
            source_height: 720,
            crop_width: static_path.crop_width,
            crop_height: static_path.crop_height,
            clip_start_us: 0,
            clip_end_us: 2_000_000,
            sample_fps: 2,
            sample_count: 4,
            points: static_path.points.clone(),
            duration_ms: 2_000,
            first_center: static_path.first_center,
            last_center: static_path.last_center,
            movement_px_per_sec: 0.0,
            clamped_frames: static_path.clamped_frames,
            clamped_samples: static_path.clamped_samples,
            subject_inside_samples: static_path.subject_inside_samples,
            analysis_ms: 0,
        };
        let filter = crop_filter(&view);
        assert!(filter.starts_with("crop=404:720:334:0"), "{filter}");
        assert!(!filter.contains("if("), "static path should not need an expression: {filter}");

        let moving = build_path(&ramp(0.2, 0.8, 24), 500, 12_000, (1072, 720), (1080, 1920)).unwrap();
        let moving_view = ReframeView {
            preset: "vertical".into(),
            source_width: 1072,
            source_height: 720,
            crop_width: moving.crop_width,
            crop_height: moving.crop_height,
            clip_start_us: 0,
            clip_end_us: 12_000_000,
            sample_fps: 2,
            sample_count: 24,
            points: moving.points.clone(),
            duration_ms: 12_000,
            first_center: moving.first_center,
            last_center: moving.last_center,
            movement_px_per_sec: moving.movement_px_per_sec,
            clamped_frames: moving.clamped_frames,
            clamped_samples: moving.clamped_samples,
            subject_inside_samples: moving.subject_inside_samples,
            analysis_ms: 0,
        };
        let moving_filter = crop_filter(&moving_view);
        assert!(moving_filter.starts_with("crop=404:720:if(lt(t\\,"), "{moving_filter}");
        assert!(moving_filter.ends_with(":0"), "{moving_filter}");
        // Every nested if has escaped commas for the FFmpeg filter graph.
        assert!(!moving_filter.replace("\\,", "").contains("if(lt(t,"), "unescaped comma in {moving_filter}");
    }

    #[test]
    fn subject_target_prefers_moving_bright_object_over_center() {
        let background = |shift: usize| -> Vec<u8> {
            let mut frame = vec![0u8; FRAME_BYTES];
            for y in 6..24 {
                for x in (10 + shift)..(26 + shift) {
                    let i = (y * GRID_W + x) * 3;
                    frame[i] = 230;
                    frame[i + 1] = 190;
                    frame[i + 2] = 160;
                }
            }
            frame
        };
        let frames = vec![background(0), background(20), background(40)];
        let first = subject_target(&frames, 0);
        let moving = subject_target(&frames, 1);
        assert!(moving.0 > first.0 + 0.1, "moving object should pull the center right: {first:?} -> {moving:?}");
        assert!((0.30..0.42).contains(&moving.0), "center should be near the object: {moving:?}");
        let still = subject_target(&frames[..1], 0);
        assert!((0.12..0.28).contains(&still.0), "single frame uses skin/detail at the box: {still:?}");
    }

    #[test]
    fn audit_note_is_shared_and_preserves_off_and_wide_wording() {
        assert_eq!(audit_note(false, &[ExportPreset::Vertical], &[]), "off");
        assert_eq!(audit_note(false, &[ExportPreset::Widescreen], &[]), "off (wide stays unchanged)");
        assert_eq!(audit_note(true, &[ExportPreset::Widescreen], &[]), "off (wide stays unchanged)");
        assert_eq!(audit_note(true, &[ExportPreset::Vertical], &[]), "on but did not run");
        assert!(!applicable(ExportPreset::Widescreen));
        assert!(!applicable(ExportPreset::H264Mp4));
        assert!(applicable(ExportPreset::Vertical));
        assert!(applicable(ExportPreset::Square));
        assert_eq!(expected_samples_ms(0, 6000), 12);
        assert_eq!(expected_samples_ms(4000, 9000), 10);
    }

    #[test]
    fn filter_for_uses_crop_then_target_canvas_and_audit_names_the_preset() {
        let data = build_path(&vec![(0.5, 0.5); 4], 500, 2000, (1072, 720), (1080, 1920)).unwrap();
        let view = ReframeView {
            preset: "vertical".into(),
            source_width: 1072,
            source_height: 720,
            crop_width: data.crop_width,
            crop_height: data.crop_height,
            clip_start_us: 0,
            clip_end_us: 2_000_000,
            sample_fps: 2,
            sample_count: 4,
            points: data.points,
            duration_ms: data.duration_ms,
            first_center: data.first_center,
            last_center: data.last_center,
            movement_px_per_sec: data.movement_px_per_sec,
            clamped_frames: data.clamped_frames,
            clamped_samples: data.clamped_samples,
            subject_inside_samples: data.subject_inside_samples,
            analysis_ms: 0,
        };
        let filter = filter_for(&view, 1080, 1920);
        assert!(filter.starts_with("crop=404:720:"), "{filter}");
        assert!(filter.ends_with(",scale=1080:1920:flags=bicubic,setsar=1"), "{filter}");
        assert_eq!(
            audit_note(true, &[ExportPreset::Vertical], &[view.clone()]),
            format!("ran for vertical ({})", summary(&[view]))
        );
    }
}
