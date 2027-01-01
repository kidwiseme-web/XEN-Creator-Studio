use super::*;
use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::time::Duration;
use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

pub(super) const RATE: u64 = 48_000;
const MAX_SAMPLES: u64 = RATE * 3600;
const MAX_CLIPS: usize = 12;
pub(super) const EXTENSIONS: &[&str] = &["wav", "mp3", "flac", "aac", "m4a", "ogg", "opus"];
const FORMATS: &str = "wav,mp3,flac,aac,mov,ogg";

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Track {
    Narration,
    Music,
    Effects,
}

impl Track {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Narration => 0,
            Self::Music => 1,
            Self::Effects => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Level {
    pub gain: u16,
    pub mute: bool,
    pub solo: bool,
}
impl Default for Level {
    fn default() -> Self {
        Self {
            gain: 100,
            mute: false,
            solo: false,
        }
    }
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Source {
    pub(super) name: String,
    pub(super) identity: FileIdentity,
    pub duration: u64,
    codec: String,
    sample_rate: u32,
    channels: u8,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct AudioClip {
    pub id: Uuid,
    pub source: Source,
    pub placement: Placement,
}

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Placement {
    pub track: Track,
    pub at: u64,
    pub start: u64,
    pub end: u64,
    pub fade_in: u64,
    pub fade_out: u64,
    pub gain: u16,
    pub mute: bool,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Mix {
    pub original: Level,
    pub tracks: [Level; 3],
    pub master_gain: u16,
    pub clips: Vec<AudioClip>,
}
impl Default for Mix {
    fn default() -> Self {
        Self {
            original: Level::default(),
            tracks: [Level::default(); 3],
            master_gain: 100,
            clips: Vec::new(),
        }
    }
}

pub(super) struct AudioAsset {
    pub source: Source,
    pub path: PathBuf,
    stream: u64,
    _read: File,
}

pub(super) fn program_samples(project: &Project) -> u64 {
    let video_frames = project
        .clips
        .iter()
        .map(|clip| media::composition::video_frames(clip.trim))
        .sum::<i64>();
    let cards = [&project.intro, &project.outro]
        .into_iter()
        .flatten()
        .map(Card::frames)
        .sum::<i64>();
    (video_frames + cards).max(0) as u64 * (RATE / 30)
}

impl Mix {
    pub(super) fn validate(&self, duration: u64) -> Result<(), String> {
        if self.clips.len() > MAX_CLIPS
            || self.master_gain > 100
            || self
                .tracks
                .iter()
                .chain([&self.original])
                .any(|level| level.gain > 100)
        {
            return Err("Use at most 12 audio clips and levels from 0 to 100 percent.".into());
        }
        let mut ids = std::collections::HashSet::new();
        for clip in &self.clips {
            let p = clip.placement;
            let source = &clip.source;
            let length = p.end.saturating_sub(p.start);
            if clip.id.is_nil()
                || !ids.insert(clip.id)
                || !safe_name(&source.name)
                || source.duration > MAX_SAMPLES
                || source.codec.is_empty()
                || source.codec.len() > 40
                || !(8_000..=192_000).contains(&source.sample_rate)
                || !(1..=8).contains(&source.channels)
                || p.end > source.duration
                || length == 0
                || p.at.checked_add(length).is_none_or(|end| end > duration)
                || p.fade_in
                    .checked_add(p.fade_out)
                    .is_none_or(|fades| fades > length)
                || p.gain > 100
            {
                return Err("Audio trims and fades must fit the source and the placement must fit the video production.".into());
            }
        }
        Ok(())
    }

    fn solo_active(&self) -> bool {
        self.original.solo || self.tracks.iter().any(|track| track.solo)
    }

    pub(super) fn original_gain(&self) -> u16 {
        if self.original.mute || (self.solo_active() && !self.original.solo) {
            0
        } else {
            self.original.gain
        }
    }
}

fn input(path: &Path) -> Vec<String> {
    let mut args = [
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        FORMATS,
        "-i",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(format!("file:{}", path.to_string_lossy()));
    args
}

pub(super) fn inspect(path: &Path, cancel: &AtomicBool) -> Result<AudioAsset, String> {
    let path = media::local_file(path)?;
    if !path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            EXTENSIONS
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(ext))
        })
    {
        return Err("Choose WAV, MP3, FLAC, AAC, M4A, OGG or Opus audio.".into());
    }
    let read = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&path)
        .map_err(|_| "Could not open the audio source read-only.")?;
    let length = read
        .metadata()
        .map_err(|_| "Could not read audio source size.")?
        .len();
    if length == 0 || length > 1024 * 1024 * 1024 {
        return Err("Choose a nonempty audio file no larger than 1 GiB.".into());
    }
    let identity =
        FileIdentity::from_file(&read).map_err(|_| "Could not identify the audio source.")?;
    let tools = crate::engine::Tools::detect()?;
    let mut args = vec!["-v".into(), "error".into()];
    args.extend(input(&path));
    args.extend(
        [
            "-select_streams",
            "a:0",
            "-show_entries",
            "stream=index,codec_name,sample_rate,channels,duration:format=duration",
            "-of",
            "json",
        ]
        .map(str::to_owned),
    );
    let mut data = String::new();
    let mut oversized = false;
    run_worker(
        &tools.root.join("ffprobe.exe"),
        &args,
        None,
        cancel,
        Some(Duration::from_secs(20)),
        |line| {
            if data.len().saturating_add(line.len()) <= 8192 {
                data.push_str(line);
            } else {
                oversized = true;
            }
        },
    )?;
    if oversized {
        return Err("Audio metadata exceeded its limit.".into());
    }
    let probe: serde_json::Value =
        serde_json::from_str(&data).map_err(|_| "Could not read audio metadata.")?;
    let stream = &probe["streams"][0];
    let seconds = stream["duration"]
        .as_str()
        .or_else(|| probe["format"]["duration"].as_str())
        .and_then(|duration| duration.parse::<f64>().ok())
        .filter(|value| (0.001..=3600.0).contains(value))
        .ok_or("Select an audio source with a supported duration up to one hour.")?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| safe_name(name))
        .ok_or("Choose a valid audio filename.")?;
    let codec = stream["codec_name"]
        .as_str()
        .filter(|name| !name.is_empty() && name.len() <= 40)
        .ok_or("Unknown audio codec.")?;
    let sample_rate = stream["sample_rate"]
        .as_str()
        .and_then(|rate| rate.parse::<u32>().ok())
        .filter(|value| (8_000..=192_000).contains(value))
        .ok_or("Unsupported audio sample rate.")?;
    let channels = stream["channels"]
        .as_u64()
        .filter(|value| (1..=8).contains(value))
        .ok_or("Unsupported audio channels.")? as u8;
    let stream_index = stream["index"]
        .as_u64()
        .ok_or("No audio stream was found.")?;
    Ok(AudioAsset {
        source: Source {
            name: name.into(),
            identity,
            duration: (seconds * RATE as f64).round() as u64,
            codec: codec.into(),
            sample_rate,
            channels,
        },
        path,
        stream: stream_index,
        _read: read,
    })
}

#[derive(Clone)]
pub(super) struct RenderMix {
    pub mix: Mix,
    pub sources: Vec<Arc<AudioAsset>>,
}

impl RenderMix {
    pub(super) fn unchanged(&self) -> bool {
        self.sources.iter().all(|asset| {
            FileIdentity::read(&asset.path).ok().as_ref() == Some(&asset.source.identity)
        })
    }

    pub(super) fn add_graph(
        &self,
        args: &mut Vec<String>,
        graph: &mut Vec<String>,
        first_input: usize,
        samples: i64,
    ) -> Result<(), String> {
        let mut opened = Vec::<&AudioAsset>::new();
        let mut labels = String::from("[original]");
        graph.push(format!("[joined_audio]apad=whole_len={samples},atrim=end_sample={samples},asetpts=N/SR/TB,volume={}/100[original]", self.mix.original_gain()));
        let mut count = 1;
        for (index, clip) in self.mix.clips.iter().enumerate() {
            let p = clip.placement;
            let track = self.mix.tracks[p.track.index()];
            let asset = self
                .sources
                .iter()
                .find(|asset| asset.source == clip.source)
                .ok_or("Relink all audio sources before exporting.")?;
            if p.mute
                || track.mute
                || (self.mix.solo_active() && !track.solo)
                || p.gain == 0
                || track.gain == 0
            {
                continue;
            }
            let input_index = match opened.iter().position(|prior| prior.source == asset.source) {
                Some(index) => index,
                None => {
                    args.extend(input(&asset.path));
                    opened.push(asset);
                    opened.len() - 1
                }
            };
            let input_index = first_input + input_index;
            let stream = asset.stream;
            let len = p.end - p.start;
            let start = p.start;
            let end = p.end;
            let at = p.at;
            let clip_gain = u32::from(p.gain) * u32::from(track.gain);
            let mut filters = format!("[{input_index}:{stream}]aresample={RATE},aformat=sample_rates={RATE}:channel_layouts=stereo,atrim=start_sample={start}:end_sample={end},asetpts=N/SR/TB,volume={clip_gain}/10000");
            if p.fade_in != 0 {
                filters.push_str(&format!(",afade=t=in:ss=0:ns={}", p.fade_in));
            }
            if p.fade_out != 0 {
                filters.push_str(&format!(
                    ",afade=t=out:ss={}:ns={}",
                    len - p.fade_out,
                    p.fade_out
                ));
            }
            filters.push_str(&format!(",adelay={at}S:all=1[ext{index}]"));
            graph.push(filters);
            labels.push_str(&format!("[ext{index}]"));
            count += 1;
        }
        // Float-domain unity sum. Reserve a small peak margin before AAC; no automatic normalization.
        graph.push(format!("{labels}amix=inputs={count}:duration=first:dropout_transition=0:normalize=0,volume={}/100,alimiter=limit=0.95:attack=5:release=50:level=0:latency=1,apad=whole_len={samples},atrim=end_sample={samples},asetpts=N/SR/TB[a]", self.mix.master_gain));
        Ok(())
    }
}

pub(super) fn sources_for(mix: &Mix, assets: &[Arc<AudioAsset>]) -> Result<RenderMix, String> {
    let mut sources = Vec::new();
    for clip in &mix.clips {
        if sources
            .iter()
            .any(|asset: &Arc<AudioAsset>| asset.source == clip.source)
        {
            continue;
        }
        let asset = assets
            .iter()
            .find(|asset| asset.source == clip.source)
            .ok_or_else(|| {
                format!(
                    "Locate {} before exporting the audio mix.",
                    clip.source.name
                )
            })?;
        sources.push(Arc::clone(asset));
    }
    Ok(RenderMix {
        mix: mix.clone(),
        sources,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AudioView {
    pub mix: Mix,
    pub linked: Vec<Uuid>,
    pub program_samples: u64,
    pub intro_samples: u64,
    pub active: bool,
}

#[tauri::command]
pub(crate) async fn studio_audio_pick(
    track: Track,
    at: u64,
    relink: Option<Uuid>,
    fit: bool,
    library_id: Option<Uuid>,
    operation_id: Option<u32>,
    window: WebviewWindow,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
    library: State<'_, library::Library>,
) -> Result<Option<View>, String> {
    require_sequence_worker()?;
    let work = studio.begin(&app, operation_id)?;
    let (path, expected, hold) = if let Some(id) = library_id {
        if relink.is_some() {
            return Err("Use the native picker to relink the original audio.".into());
        }
        let (path, identity, hold) = library.resolve(id)?;
        (path, Some(identity), Some(hold))
    } else {
        let picker = window
            .dialog()
            .file()
            .set_parent(&window)
            .set_title(if relink.is_some() {
                "Locate original audio"
            } else {
                "Import audio"
            })
            .add_filter("Audio", EXTENSIONS);
        let Some(path) = choose(picker, false).await? else {
            return Ok(None);
        };
        (path, None, None)
    };
    let cancel = Arc::clone(&work.cancel);
    let asset = tauri::async_runtime::spawn_blocking(move || {
        let _hold = hold;
        let asset = inspect(&path, &cancel)?;
        if expected.is_some_and(|identity| asset.source.identity != identity) {
            return Err("The authorized Library audio changed.".into());
        }
        Ok::<_, String>(asset)
    })
    .await
    .map_err(|_| "The audio worker stopped unexpectedly.")??;
    let mut session = studio.session()?;
    if work.cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    let previous = session.project.clone().ok_or("Open a project first.")?;
    let mut next = previous.clone();
    if let Some(id) = relink {
        if !next.audio.as_ref().is_some_and(|mix| {
            mix.clips
                .iter()
                .any(|clip| clip.id == id && clip.source == asset.source)
        }) {
            return Err("The file does not match the original audio identity and metadata.".into());
        }
    } else {
        let remaining = program_samples(&next).saturating_sub(at);
        let end = if fit {
            asset.source.duration.min(remaining)
        } else {
            asset.source.duration
        };
        if at
            .checked_add(end)
            .is_none_or(|end| end > program_samples(&next))
        {
            return Err("The source does not fit from this position. Import earlier, then trim and move it, or choose a shorter source.".into());
        }
        next.schema_version = next.schema_version.max(5);
        next.audio
            .get_or_insert_with(Mix::default)
            .clips
            .push(AudioClip {
                id: Uuid::new_v4(),
                source: asset.source.clone(),
                placement: Placement {
                    track,
                    at,
                    start: 0,
                    end,
                    fade_in: 0,
                    fade_out: 0,
                    gain: 100,
                    mute: false,
                },
            });
        validate_project(&next)?;
    }
    if !session
        .audio_assets
        .iter()
        .any(|existing| existing.source == asset.source)
    {
        session.audio_assets.push(Arc::new(asset));
    }
    if relink.is_none() {
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(Some(session.view()))
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum AudioEdit {
    Settings {
        original: Level,
        tracks: [Level; 3],
        master: u16,
    },
    Edit {
        id: Uuid,
        placement: Placement,
    },
    Duplicate {
        id: Uuid,
    },
    Remove {
        id: Uuid,
    },
    Split {
        id: Uuid,
        at: u64,
    },
}

#[tauri::command]
pub(crate) fn studio_audio_edit(
    edit: AudioEdit,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<View, String> {
    require_sequence_worker()?;
    let _work = studio.begin(&app, None)?;
    let mut session = studio.session()?;
    let previous = session.project.clone().ok_or("Open a project first.")?;
    let mut next = previous.clone();
    next.schema_version = next.schema_version.max(5);
    let mix = next.audio.get_or_insert_with(Mix::default);
    let locate = |mix: &Mix, id| {
        mix.clips
            .iter()
            .position(|clip| clip.id == id)
            .ok_or("This audio clip is no longer in the project.")
    };
    match edit {
        AudioEdit::Settings {
            original,
            tracks,
            master,
        } => {
            mix.original = original;
            mix.tracks = tracks;
            mix.master_gain = master;
        }
        AudioEdit::Edit { id, placement } => {
            let index = locate(mix, id)?;
            mix.clips[index].placement = placement;
        }
        AudioEdit::Remove { id } => {
            let index = locate(mix, id)?;
            mix.clips.remove(index);
        }
        AudioEdit::Duplicate { id } => {
            let index = locate(mix, id)?;
            let mut clip = mix.clips[index].clone();
            clip.id = Uuid::new_v4();
            mix.clips.insert(index + 1, clip);
        }
        AudioEdit::Split { id, at } => {
            let index = locate(mix, id)?;
            let mut right = mix.clips[index].clone();
            let p = &mut mix.clips[index].placement;
            let offset = at
                .checked_sub(p.at)
                .filter(|offset| *offset > 0 && *offset < p.end - p.start)
                .ok_or("Place the playhead inside the audio clip.")?;
            if offset < p.fade_in || p.end - p.start - offset < p.fade_out {
                return Err("Choose a split outside the existing fades.".into());
            }
            let split = p.start + offset;
            p.end = split;
            p.fade_out = 0;
            right.id = Uuid::new_v4();
            right.placement.at = at;
            right.placement.start = split;
            right.placement.fade_in = 0;
            mix.clips.insert(index + 1, right);
        }
    }
    validate_project(&next)?;
    if next != previous {
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[tauri::command]
pub(crate) async fn studio_audio_waveform(
    clip_id: Uuid,
    operation_id: Option<u32>,
    app: State<'_, AppState>,
    studio: State<'_, Studio>,
) -> Result<Vec<f32>, String> {
    require_sequence_worker()?;
    let work = studio.begin(&app, operation_id)?;
    let asset = {
        let session = studio.session()?;
        let clip = session
            .project
            .as_ref()
            .and_then(|project| project.audio.as_ref())
            .and_then(|mix| mix.clips.iter().find(|clip| clip.id == clip_id))
            .ok_or("Select an audio clip first.")?;
        session
            .audio_assets
            .iter()
            .find(|asset| asset.source == clip.source)
            .cloned()
            .ok_or("Locate the original audio first.")?
    };
    let cancel = Arc::clone(&work.cancel);
    tauri::async_runtime::spawn_blocking(move || waveform(&asset, &cancel))
        .await
        .map_err(|_| "The waveform worker stopped unexpectedly.")?
}

fn waveform(asset: &AudioAsset, cancel: &AtomicBool) -> Result<Vec<f32>, String> {
    if FileIdentity::read(&asset.path).ok().as_ref() != Some(&asset.source.identity) {
        return Err("The original audio changed.".into());
    }
    let tools = crate::engine::Tools::detect()?;
    let mut args = vec!["-v".into(), "error".into(), "-nostdin".into()];
    args.extend(input(&asset.path));
    let samples_per_bin = (asset.source.duration / 6).div_ceil(192).max(64);
    args.extend(["-map".into(), format!("0:{}", asset.stream), "-af".into(),
        format!("aresample=8000,asetnsamples=n={samples_per_bin}:p=0,astats=metadata=1:reset=1:measure_perchannel=none:measure_overall=Peak_level,ametadata=mode=print:key=lavfi.astats.Overall.Peak_level:file=-"),
        "-f".into(), "null".into(), "-".into()]);
    let mut peaks = Vec::new();
    run_worker(
        &tools.root.join("ffmpeg.exe"),
        &args,
        None,
        cancel,
        Some(Duration::from_secs(30)),
        |line| {
            if peaks.len() < 200 {
                if let Some(db) = line
                    .strip_prefix("lavfi.astats.Overall.Peak_level=")
                    .and_then(|value| value.parse::<f32>().ok())
                {
                    peaks.push(10.0_f32.powf(db / 20.0).clamp(0.0, 1.0));
                }
            }
        },
    )?;
    if peaks.is_empty() {
        return Err("No waveform data was decoded.".into());
    }
    Ok(peaks)
}

#[cfg(all(test, feature = "studio-appcontainer"))]
pub(super) struct AudioFixture {
    pub render: RenderMix,
    hashes: Vec<[u8; 32]>,
}

#[cfg(all(test, feature = "studio-appcontainer"))]
impl AudioFixture {
    pub(super) fn new(folder: &Path, tools: &crate::engine::Tools, cancel: &AtomicBool) -> Self {
        use sha2::{Digest, Sha256};
        let mut mix = Mix::default();
        mix.original.gain = 80;
        let mut sources = Vec::new();
        let mut hashes = Vec::new();
        for (index, (track, frequency, rate)) in [
            (Track::Narration, 1100, 44100),
            (Track::Music, 1500, 48000),
            (Track::Effects, 1900, 32000),
        ]
        .into_iter()
        .enumerate()
        {
            let path = folder.join(format!("Audio marker {index}.wav"));
            let signal = format!("sine=frequency={frequency}:duration=4:sample_rate={rate}");
            let status = std::process::Command::new(tools.root.join("ffmpeg.exe"))
                .args([
                    "-v",
                    "error",
                    "-nostdin",
                    "-f",
                    "lavfi",
                    "-i",
                    &signal,
                    "-ac",
                    if index == 1 { "2" } else { "1" },
                    "-c:a",
                    "pcm_s16le",
                ])
                .arg(&path)
                .status()
                .unwrap();
            assert!(status.success());
            hashes.push(Sha256::digest(fs::read(&path).unwrap()).into());
            let asset = Arc::new(inspect(&path, cancel).unwrap());
            assert_eq!(asset.source.sample_rate, rate);
            assert_eq!(asset.source.duration, 4 * RATE);
            assert!(!waveform(&asset, cancel).unwrap().is_empty());
            mix.tracks[index].gain = [85, 60, 45][index];
            mix.clips.push(AudioClip {
                id: Uuid::new_v4(),
                source: asset.source.clone(),
                placement: Placement {
                    track,
                    at: (index as u64 + 1) * RATE,
                    start: RATE / 4,
                    end: 15 * RATE / 4,
                    fade_in: RATE / 5,
                    fade_out: RATE / 5,
                    gain: 80,
                    mute: false,
                },
            });
            sources.push(asset);
        }
        Self {
            render: RenderMix { mix, sources },
            hashes,
        }
    }

    pub(super) fn add_generated_narration(&mut self, path: &Path, cancel: &AtomicBool) -> u64 {
        use sha2::{Digest, Sha256};
        let path = dunce::canonicalize(path).unwrap();
        let hash = Sha256::digest(fs::read(&path).unwrap()).into();
        let asset = Arc::new(inspect(&path, cancel).unwrap());
        assert_eq!(asset.source.codec, "pcm_s16le");
        assert_eq!(asset.source.channels, 1);
        assert_eq!(asset.source.sample_rate, 22_050);
        assert!((8 * RATE..42 * RATE).contains(&asset.source.duration));
        assert!(waveform(&asset, cancel)
            .unwrap()
            .iter()
            .any(|peak| *peak > 0.1));
        let end = asset.source.duration;
        self.render.mix.clips.push(AudioClip {
            id: Uuid::new_v4(),
            source: asset.source.clone(),
            placement: Placement {
                track: Track::Narration,
                at: 18 * RATE,
                start: 0,
                end,
                fade_in: RATE / 5,
                fade_out: RATE / 5,
                gain: 80,
                mute: false,
            },
        });
        self.render.sources.push(asset);
        self.hashes.push(hash);
        end
    }

    pub(super) fn verify_sources(&self) {
        use sha2::{Digest, Sha256};
        for (asset, original) in self.render.sources.iter().zip(&self.hashes) {
            let current: [u8; 32] = Sha256::digest(fs::read(&asset.path).unwrap()).into();
            assert_eq!(&current, original);
        }
    }

    pub(super) fn verify_signal(&self, pcm: &[u8]) {
        let level = |seconds: f64, frequency: f64| {
            let start = (seconds * RATE as f64).round() as usize * 2;
            let mut sine = 0.0;
            let mut cosine = 0.0;
            for (index, sample) in pcm[start..start + 4800 * 2].chunks_exact(2).enumerate() {
                let phase = std::f64::consts::TAU * frequency * index as f64 / RATE as f64;
                let value = f64::from(i16::from_le_bytes([sample[0], sample[1]]));
                sine += value * phase.sin();
                cosine += value * phase.cos();
            }
            sine.hypot(cosine) / 2400.0
        };
        for (index, frequency) in [1100.0, 1500.0, 1900.0].into_iter().enumerate() {
            let starts = 1.0 + index as f64;
            let fade = level(starts, frequency);
            let middle = level(starts + 0.6, frequency);
            let before = level(starts - 0.20, frequency);
            let after = level(starts + 3.6, frequency);
            assert!(middle > 250.0 && fade < middle * 0.5 && before < middle * 0.08 && after < middle * 0.08,
                "Marker {frequency}: before {before:.2}, fade {fade:.2}, steady {middle:.2}, after {after:.2}");
            println!("marker {frequency} Hz at {starts:.1}s: before {before:.2}, fade {fade:.2}, steady {middle:.2}, after {after:.2}");
        }
        let peak = pcm
            .chunks_exact(2)
            .map(|sample| i16::from_le_bytes([sample[0], sample[1]]).unsigned_abs())
            .max()
            .unwrap();
        assert!(peak < i16::MAX as u16);
        println!("Decoded mono downmix peak: {peak}/32768");
    }
}

pub(super) fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            EXTENSIONS
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(ext))
        })
}
pub(super) fn library_metadata(
    path: &Path,
    bytes: u64,
    cancel: &AtomicBool,
) -> Result<Media, String> {
    let asset = inspect(path, cancel)?;
    let source = asset.source;
    Ok(Media {
        filename: source.name,
        duration_us: (source.duration * 1_000_000 / RATE) as i64,
        width: 0,
        height: 0,
        fps: String::new(),
        video_codec: String::new(),
        audio_codec: Some(source.codec),
        bytes,
        container: path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_owned),
        audio_channels: Some(u64::from(source.channels)),
        audio_sample_rate: Some(source.sample_rate),
        rotation: None,
    })
}

#[cfg(all(test, feature = "studio-appcontainer"))]
#[test]
#[ignore = "requires native ARM64 AppContainer and pinned FFmpeg"]
fn native_studio_audio_formats_and_peaks() {
    let temp = tempfile::tempdir().unwrap();
    let _isolated = worker::enable_in_fixture(temp.path()).expect("enable only in the native test");
    let tools = crate::engine::Tools::detect().unwrap();
    let cancel = AtomicBool::new(false);
    for (extension, codec) in [
        ("wav", "pcm_s16le"),
        ("mp3", "libmp3lame"),
        ("flac", "flac"),
        ("aac", "aac"),
        ("m4a", "aac"),
        ("ogg", "libvorbis"),
        ("opus", "libopus"),
    ] {
        let path = temp.path().join(format!("Fixture.{extension}"));
        let status = std::process::Command::new(tools.root.join("ffmpeg.exe"))
            .args([
                "-v",
                "error",
                "-nostdin",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=875:duration=1",
                "-c:a",
                codec,
            ])
            .arg(&path)
            .status()
            .unwrap();
        assert!(status.success(), "{extension} fixture generation");
        let original = fs::read(&path).unwrap();
        let t = std::time::Instant::now();
        let asset =
            inspect(&path, &cancel).unwrap_or_else(|error| panic!("{extension} import: {error}"));
        let probe_ms = t.elapsed().as_millis();
        let t = std::time::Instant::now();
        let peaks = waveform(&asset, &cancel)
            .unwrap_or_else(|error| panic!("{extension} waveform: {error}"));
        assert!((38_000..55_000).contains(&asset.source.duration));
        assert!(peaks.iter().any(|peak| *peak > 0.05 && *peak < 0.4));
        assert!(peaks.len() <= 200);
        assert_eq!(fs::read(&path).unwrap(), original);
        println!(
            "{extension}: {}, {} Hz, {} channels, probe {probe_ms} ms, {} waveform peaks in {} ms",
            asset.source.codec,
            asset.source.sample_rate,
            asset.source.channels,
            peaks.len(),
            t.elapsed().as_millis()
        );
    }
    let broken = temp.path().join("Invalid.wav");
    fs::write(&broken, "invalid disposable metadata").unwrap();
    assert!(inspect(&broken, &cancel).is_err());
}

#[cfg(all(test, feature = "studio-appcontainer"))]
#[test]
#[ignore = "requires native ARM64 AppContainer and pinned FFmpeg"]
fn native_studio_audio_project_round_trip_and_muted_original() {
    use sha2::{Digest, Sha256};

    let root = tempfile::tempdir().unwrap();
    let folder = root.path();
    let _worker = worker::enable_in_fixture(folder).expect("isolated audio project replay");
    let tools = crate::engine::Tools::detect().unwrap();
    let cancel = AtomicBool::new(false);
    let video_path = folder.join("Original video.mkv");
    fs::copy(
        std::env::var_os("XEN_STUDIO_TEST_INPUT").unwrap(),
        &video_path,
    )
    .unwrap();
    let video_hash = Sha256::digest(fs::read(&video_path).unwrap());
    let source = media::inspect_source(&video_path, None, folder, &cancel).unwrap();
    let mut project = Project::single(Clip::from_asset(&source));
    let fixture = AudioFixture::new(folder, &tools, &cancel);
    project.schema_version = 5;
    project.audio = Some(fixture.render.mix.clone());
    let saved_path = folder.join("Music mix.xenproj");
    commit_project(&saved_path, &project, None).unwrap();

    let mut reopened = read_project(&saved_path).unwrap();
    assert!(reopened == project);
    let mix = reopened.audio.as_mut().unwrap();
    assert!(sources_for(mix, &[]).is_err());
    let relinked = fixture
        .render
        .sources
        .iter()
        .map(|asset| {
            let selected = Arc::new(inspect(&asset.path, &cancel).unwrap());
            assert!(selected.source == asset.source);
            selected
        })
        .collect::<Vec<_>>();
    mix.original.mute = true;
    mix.tracks[Track::Music.index()].solo = true;
    mix.clips[1].placement.at += RATE / 4;
    validate_project(&reopened).unwrap();
    let render = media::sequence_export::Sequence {
        captions: None,
        preset: Default::default(),
        fades: Vec::new(),
        logo: None,
        redactions: Vec::new(),
        crop: None,
        reframe: None,
        clips: vec![(Arc::new(source), reopened.clips[0].trim)],
        cards: Composition::default(),
        mix: Some(sources_for(reopened.audio.as_ref().unwrap(), &relinked).unwrap()),
        overlays: Vec::new(),
    };
    let destination = folder.join("Verified mix.mp4");
    let journal = folder.join("studio-export-recovery.json");
    export_staged(&destination, &journal, &cancel, |stage, publish| {
        render.export(&destination, stage, &cancel, publish, |_, _| {})
    })
    .unwrap();
    let decode = std::process::Command::new(tools.root.join("ffmpeg.exe"))
        .args([
            "-v",
            "error",
            "-xerror",
            "-nostdin",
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
        ])
        .output()
        .unwrap();
    assert!(decode.status.success());
    let pcm = decode
        .stdout
        .chunks_exact(2)
        .map(|sample| i16::from_le_bytes([sample[0], sample[1]]).unsigned_abs())
        .collect::<Vec<_>>();
    let peak = |from: usize, to: usize| *pcm[from..to].iter().max().unwrap();
    assert!(peak(0, 48_000) < 10);
    assert!(peak(140_000, 160_000) > 500);
    assert!(peak(310_000, 330_000) < 10);
    assert!(!journal.exists());
    assert_eq!(Sha256::digest(fs::read(&video_path).unwrap()), video_hash);
    fixture.verify_sources();
    println!("Schema 5 saved and reopened, detached source grants refused, authorized sources reattached, changed music placement exported. Original mute and music solo verified by three decoded windows. All source hashes matched.");
}
