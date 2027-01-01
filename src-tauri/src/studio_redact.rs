use super::*;

pub(crate) const MAX_REGIONS: usize = 8;
const MAX_TIME_MS: u32 = 3_600_000;

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Mode {
    Blur,
    Pixelate,
    Cover,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Region {
    pub id: Uuid,
    pub x: u8,
    pub y: u8,
    pub width: u8,
    pub height: u8,
    pub mode: Mode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Crop {
    pub top: u8,
    pub right: u8,
    pub bottom: u8,
    pub left: u8,
}

pub(crate) fn valid_color(color: &str) -> bool {
    color.len() == 7 && color.starts_with('#') && color[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

pub(crate) fn valid_time(start: Option<u32>, end: Option<u32>) -> bool {
    match (start, end) {
        (Some(a), Some(b)) => a < b && b <= MAX_TIME_MS,
        (Some(a), None) | (None, Some(a)) => a <= MAX_TIME_MS,
        (None, None) => true,
    }
}

impl Region {
    pub(crate) fn valid(&self) -> bool {
        !self.id.is_nil()
            && self.width >= 1
            && self.height >= 1
            && u16::from(self.x) + u16::from(self.width) <= 100
            && u16::from(self.y) + u16::from(self.height) <= 100
            && self.color.as_deref().is_none_or(valid_color)
            && valid_time(self.start_ms, self.end_ms)
    }
}

impl Crop {
    pub(crate) fn valid(&self) -> bool {
        self.top <= 45
            && self.bottom <= 45
            && self.left <= 45
            && self.right <= 45
            && u16::from(self.left) + u16::from(self.right) <= 80
            && u16::from(self.top) + u16::from(self.bottom) <= 80
    }

    pub(crate) fn is_identity(&self) -> bool {
        self.top == 0 && self.right == 0 && self.bottom == 0 && self.left == 0
    }
}

pub(crate) fn enable_expression(start: Option<u32>, end: Option<u32>) -> String {
    let seconds = |ms: u32| format!("{:.3}", f64::from(ms) / 1000.0);
    match (start, end) {
        (None, None) => String::new(),
        (Some(a), Some(b)) => format!(":enable='between(t,{},{})'", seconds(a), seconds(b)),
        (Some(a), None) => format!(":enable='gte(t,{})'", seconds(a)),
        (None, Some(b)) => format!(":enable='lt(t,{})'", seconds(b)),
    }
}

pub(crate) fn crop_filter(crop: &Crop, dimensions: (u32, u32)) -> String {
    let (w, h) = (i64::from(dimensions.0), i64::from(dimensions.1));
    let left = w * i64::from(crop.left) / 100;
    let top = h * i64::from(crop.top) / 100;
    let width = ((w * i64::from(100 - crop.left - crop.right) / 100) & !1).max(2).min(w);
    let height = ((h * i64::from(100 - crop.top - crop.bottom) / 100) & !1).max(2).min(h);
    format!("crop={width}:{height}:{left}:{top},scale={w}:{h},setsar=1")
}

#[tauri::command]
pub(crate) fn studio_redaction_edit(
    studio: State<'_, Studio>,
    regions: Vec<Region>,
    crop: Option<Crop>,
) -> Result<View, String> {
    let mut session = studio.session()?;
    if studio
        .work
        .lock()
        .map_err(|_| "Studio job state is unavailable.")?
        .is_some()
    {
        return Err("Finish the active Studio job before changing cleanup settings.".into());
    }
    let previous = session
        .project
        .clone()
        .ok_or("Open a Studio project first.")?;
    let mut project = previous.clone();
    project.redactions = regions;
    project.crop = crop.filter(|crop| !crop.is_identity());
    if !project.redactions.is_empty() || project.crop.is_some() {
        project.schema_version = project.schema_version.max(6);
    }
    validate_project(&project)?;
    if project != previous {
        session.project = Some(project);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(mode: Mode) -> Region {
        Region {
            id: Uuid::new_v4(),
            x: 70,
            y: 5,
            width: 25,
            height: 15,
            mode,
            color: Some("#000000".into()),
            start_ms: None,
            end_ms: None,
        }
    }

    #[test]
    fn regions_and_crops_validate_bounds() {
        assert!(region(Mode::Blur).valid());
        let mut bad = region(Mode::Cover);
        bad.x = 80;
        assert!(!bad.valid());
        let mut bad_color = region(Mode::Cover);
        bad_color.color = Some("#12345".into());
        assert!(!bad_color.valid());
        let mut bad_time = region(Mode::Pixelate);
        bad_time.start_ms = Some(2000);
        bad_time.end_ms = Some(1000);
        assert!(!bad_time.valid());
        assert!(Crop { top: 10, right: 10, bottom: 0, left: 0 }.valid());
        assert!(!Crop { top: 45, right: 0, bottom: 45, left: 0 }.valid());
        assert!(Crop { top: 0, right: 0, bottom: 0, left: 0 }.is_identity());
    }

    #[test]
    fn cleanup_filters_have_expected_expressions() {
        assert_eq!(enable_expression(None, None), "");
        assert_eq!(
            enable_expression(Some(500), Some(1500)),
            ":enable='between(t,0.500,1.500)'"
        );
        assert_eq!(enable_expression(Some(250), None), ":enable='gte(t,0.250)'");
        assert_eq!(enable_expression(None, Some(2000)), ":enable='lt(t,2.000)'");
        assert_eq!(
            crop_filter(&Crop { top: 10, right: 10, bottom: 0, left: 0 }, (1920, 1080)),
            "crop=1728:972:0:108,scale=1920:1080,setsar=1"
        );
    }

    #[test]
    fn project_with_cleanup_requires_supported_schema() {
        let file = tempfile::tempdir().unwrap();
        let source = file.path().join("Source.mp4");
        fs::write(&source, b"source fixture").unwrap();
        let identity = FileIdentity::read(&source).unwrap();
        let clip = Clip {
            id: Uuid::new_v4(),
            source_name: "Source.mp4".into(),
            source_identity: identity,
            trim: Trim { start_us: 0, end_us: 1_000_000 },
            duration_us: Some(1_000_000),
        };
        let mut project = Project::single(clip);
        project.redactions.push(region(Mode::Blur));
        assert!(validate_project(&project).is_err());
        project.schema_version = 6;
        assert!(validate_project(&project).is_ok());
        project.redactions.push(region(Mode::Cover));
        project.crop = Some(Crop { top: 5, right: 0, bottom: 0, left: 5 });
        assert!(validate_project(&project).is_ok());
    }
}
