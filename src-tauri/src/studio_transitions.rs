use super::{sequence::Clip, validate_project, Project, Studio, View};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use tauri::State;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Kind {
    ToBlack,
    FromBlack,
    DipBlack,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Transition {
    pub left: Uuid,
    pub right: Uuid,
    pub kind: Kind,
    pub frames: u32,
}

pub(super) fn validate(items: &[Transition]) -> Result<(), String> {
    let mut boundaries = HashSet::new();
    if items.len() > 19
        || items.iter().any(|item| {
            item.left.is_nil()
                || item.right.is_nil()
                || item.left == item.right
                || !(2..=30).contains(&item.frames)
                || !boundaries.insert((item.left, item.right))
        })
    {
        return Err("Invalid video transition settings.".into());
    }
    Ok(())
}

fn frames(clip: &Clip) -> i64 {
    ((clip.trim.end_us - clip.trim.start_us) * 30 + 500_000) / 1_000_000
}

pub(super) fn plan(project: &Project) -> Result<Vec<(u32, u32)>, String> {
    let mut effects = vec![(0, 0); project.clips.len()];
    for item in &project.transitions {
        let index = project.clips.windows(2).position(|pair| pair[0].id == item.left && pair[1].id == item.right)
            .ok_or("An edited video boundary has a transition. Remove or update that transition before rendering.")?;
        if matches!(item.kind, Kind::ToBlack | Kind::DipBlack) {
            effects[index].1 = item.frames;
        }
        if matches!(item.kind, Kind::FromBlack | Kind::DipBlack) {
            effects[index + 1].0 = item.frames;
        }
    }
    if effects
        .iter()
        .zip(&project.clips)
        .any(|(&(head, tail), clip)| i64::from(head + tail) > frames(clip))
    {
        return Err(
            "A transition exceeds its clip duration. Shorten the fade or extend the clip.".into(),
        );
    }
    Ok(effects)
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum Edit {
    Set { transition: Transition },
    Remove { left: Uuid, right: Uuid },
}

#[tauri::command]
pub(crate) fn studio_transition_edit(
    studio: State<'_, Studio>,
    edit: Edit,
) -> Result<View, String> {
    super::require_sequence_worker()?;
    let mut session = studio.session()?;
    if studio
        .work
        .lock()
        .map_err(|_| "Studio job state is unavailable.")?
        .is_some()
    {
        return Err("Finish the active Studio job before editing transitions.".into());
    }
    let previous = session
        .project
        .clone()
        .ok_or("Open a Studio project first.")?;
    let mut next = previous.clone();
    match edit {
        Edit::Set { transition } => {
            if !next
                .clips
                .windows(2)
                .any(|pair| pair[0].id == transition.left && pair[1].id == transition.right)
            {
                return Err("Select a current video boundary.".into());
            }
            next.transitions
                .retain(|item| item.left != transition.left || item.right != transition.right);
            next.transitions.push(transition);
            validate(&next.transitions)?;
            plan(&next)?;
            next.schema_version = next.schema_version.max(6);
        }
        Edit::Remove { left, right } => next
            .transitions
            .retain(|item| item.left != left || item.right != right),
    }
    validate_project(&next)?;
    if next != previous {
        session.project = Some(next);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[cfg(all(test, feature = "studio-appcontainer"))]
#[test]
#[ignore = "requires native ARM64 isolated Studio exports"]
fn native_studio_fades_and_publication_formats() {
    use std::{
        fs,
        process::Command,
        sync::{atomic::AtomicBool, Arc},
    };
    let root = tempfile::tempdir().unwrap();
    let folder = dunce::canonicalize(root.path()).unwrap();
    let _worker = super::worker::enable_in_fixture(&folder).unwrap();
    let tools = crate::engine::Tools::detect().unwrap();
    let ffmpeg = tools.root.join("ffmpeg.exe");
    let source = folder.join("red.mp4");
    assert!(Command::new(&ffmpeg)
        .args([
            "-nostdin",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=red:s=320x180:r=30:d=1",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&source)
        .status()
        .unwrap()
        .success());
    let original = fs::read(&source).unwrap();
    let cancel = AtomicBool::new(false);
    let asset = Arc::new(super::media::inspect_source(&source, None, &folder, &cancel).unwrap());
    let clip = Clip::from_asset(&asset);
    let mut project = Project::single(clip.clone());
    project.clips.push(Clip::from_asset(&asset));
    project.schema_version = 6;
    project.transitions.push(Transition {
        left: clip.id,
        right: project.clips[1].id,
        kind: Kind::DipBlack,
        frames: 8,
    });
    let image_path = folder.join("brand.png");
    assert!(Command::new(&ffmpeg)
        .args([
            "-nostdin",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=lime:s=100x60",
            "-frames:v",
            "1",
            "-update",
            "1",
        ])
        .arg(&image_path)
        .status()
        .unwrap()
        .success());
    let image_bytes = fs::read(&image_path).unwrap();
    let logo = Arc::new(
        super::media::composition::load_image(&image_path, None, &folder, &cancel).unwrap(),
    );
    let settings = super::logo::Settings {
        corner: super::logo::Corner::TopLeft,
        size: 18,
        opacity: 100,
        ..Default::default()
    };
    let fades = plan(&project).unwrap();
    assert_eq!(fades, [(0, 8), (8, 0)]);
    let mut reordered = project.clone();
    reordered.clips.swap(0, 1);
    assert!(plan(&reordered).is_err());
    for (name, preset, size) in [
        ("horizontal", super::ExportPreset::Widescreen, (1920, 1080)),
        ("vertical", super::ExportPreset::Vertical, (1080, 1920)),
        ("square", super::ExportPreset::Square, (1080, 1080)),
    ] {
        let sequence = super::media::sequence_export::Sequence {
            clips: vec![(asset.clone(), asset.full()), (asset.clone(), asset.full())],
            cards: Default::default(),
            mix: None,
            captions: None,
            preset,
            fades: fades.clone(),
            logo: Some((logo.clone(), settings)),
            redactions: Vec::new(),
            crop: None,
            reframe: None,
            overlays: Vec::new(),
        };
        let destination = folder.join(format!("{name}.mp4"));
        let journal = folder.join("voice-free-render-journal.json");
        super::export_staged(&destination, &journal, &cancel, |stage, receipt| {
            sequence.export(&destination, stage, &cancel, receipt, |_, _| {})
        })
        .unwrap();
        let frames = Command::new(&ffmpeg)
            .args(["-v", "error", "-nostdin", "-xerror", "-i"])
            .arg(&destination)
            .args([
                "-vf",
                "crop=2:2,scale=1:1,format=rgb24",
                "-f",
                "rawvideo",
                "-",
            ])
            .output()
            .unwrap();
        assert!(frames.status.success());
        let brightness = |frame: usize| frames.stdout[frame * 3];
        assert_eq!(frames.stdout.len(), 60 * 3);
        assert!(brightness(5) > 220 && brightness(26) < brightness(5));
        assert!(brightness(29) < 20 && brightness(30) < 20 && brightness(52) > 220);
        let filter = format!(
            "crop=2:2:{}:{},scale=1:1,format=rgb24",
            size.0 / 20 + 10,
            size.1 / 20 + 10
        );
        let logo_pixel = Command::new(&ffmpeg)
            .args(["-v", "error", "-nostdin", "-ss", "0.2", "-i"])
            .arg(&destination)
            .args(["-frames:v", "1", "-vf", &filter, "-f", "rawvideo", "-"])
            .output()
            .unwrap();
        assert!(logo_pixel.status.success() && logo_pixel.stdout.len() == 3);
        assert!(logo_pixel.stdout[1] > 210 && logo_pixel.stdout[0] < 50);
        println!(
            "{name}: {}x{}, 60 independently decoded frames, fade frames verified",
            size.0, size.1
        );
    }
    assert_eq!(fs::read(source).unwrap(), original);
    assert_eq!(fs::read(image_path).unwrap(), image_bytes);
}
