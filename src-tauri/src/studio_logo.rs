use super::{choose, media, safe_name, validate_project, AppState, Studio, View, CANCELLED};
use serde::{Deserialize, Serialize};
use std::sync::{atomic::Ordering, Arc};
use tauri::{State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub(super) fn coordinates(self, canvas: (u32, u32)) -> (String, String) {
        let (x, y) = (canvas.0 / 20, canvas.1 / 20);
        let horizontal = match self {
            Self::TopLeft | Self::BottomLeft => x.to_string(),
            Self::TopRight | Self::BottomRight => format!("W-w-{x}"),
        };
        let vertical = match self {
            Self::TopLeft | Self::TopRight => y.to_string(),
            Self::BottomLeft | Self::BottomRight => format!("H-h-{y}"),
        };
        (horizontal, vertical)
    }
}

#[derive(Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Settings {
    pub corner: Corner,
    pub size: u8,
    pub opacity: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_pct: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y_pct: Option<u8>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            corner: Corner::TopRight,
            size: 18,
            opacity: 100,
            start_ms: None,
            end_ms: None,
            x_pct: None,
            y_pct: None,
        }
    }
}

impl Settings {
    pub(crate) fn valid(&self) -> bool {
        (5..=40).contains(&self.size)
            && self.opacity <= 100
            && self.x_pct.is_none_or(|x| x <= 100)
            && self.y_pct.is_none_or(|y| y <= 100)
            && self.x_pct.is_some() == self.y_pct.is_some()
            && super::redact::valid_time(self.start_ms, self.end_ms)
    }

    pub(crate) fn valid_branding(&self) -> bool {
        (5..=40).contains(&self.size)
            && self.opacity <= 100
            && self.x_pct.is_none_or(|x| x <= 100)
            && self.y_pct.is_none_or(|y| y <= 100)
            && self.x_pct.is_some() == self.y_pct.is_some()
    }
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Logo {
    pub name: String,
    pub identity: crate::queue_store::FileIdentity,
    pub settings: Settings,
}

impl Logo {
    pub(super) fn valid(&self) -> bool {
        safe_name(&self.name) && self.settings.valid()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LogoView {
    name: String,
    settings: Settings,
    linked: bool,
}

impl super::Session {
    pub(super) fn logo_asset(&self, logo: &Logo) -> Option<&Arc<media::composition::Image>> {
        self.logo_sources
            .iter()
            .find(|image| image.identity == logo.identity)
    }

    pub(super) fn logo_view(&self) -> Option<LogoView> {
        let logo = self.project.as_ref()?.logo.as_ref()?;
        Some(LogoView {
            name: logo.name.clone(),
            settings: logo.settings,
            linked: self.logo_asset(logo).is_some(),
        })
    }

    pub(super) fn logo_plan(
        &self,
    ) -> Result<Option<(Arc<media::composition::Image>, Settings)>, String> {
        self.project
            .as_ref()
            .and_then(|project| project.logo.as_ref())
            .map(|logo| {
                self.logo_asset(logo)
                    .map(|asset| (asset.clone(), logo.settings))
                    .ok_or("Locate the original logo before rendering.".into())
            })
            .transpose()
    }
}

#[tauri::command]
pub(crate) async fn studio_logo_pick(
    window: WebviewWindow,
    studio: State<'_, Studio>,
    app: State<'_, AppState>,
    relink: bool,
    operation_id: u32,
) -> Result<Option<View>, String> {
    super::require_sequence_worker()?;
    let work = studio.begin(&app, Some(operation_id))?;
    let previous = studio
        .session()?
        .project
        .clone()
        .ok_or("Open a Studio project first.")?;
    let expected = if relink {
        Some(
            previous
                .logo
                .as_ref()
                .ok_or("The project has no logo.")?
                .identity
                .clone(),
        )
    } else {
        None
    };
    let picker = window
        .dialog()
        .file()
        .set_parent(&window)
        .set_title(if relink {
            "Locate original logo"
        } else {
            "Choose a logo image"
        })
        .add_filter("Still images", media::composition::IMAGE_EXTENSIONS);
    let Some(path) = choose(picker, false).await? else {
        return Ok(None);
    };
    let cancel = work.cancel.clone();
    let cache = studio.preview_cache.clone();
    let image = tauri::async_runtime::spawn_blocking(move || {
        media::composition::load_image(&path, expected.as_ref(), &cache, &cancel)
    })
    .await
    .map_err(|_| "The logo worker stopped.")??;
    if work.cancel.load(Ordering::Acquire) {
        return Err(CANCELLED.into());
    }
    let mut session = studio.session()?;
    if session.project.as_ref() != Some(&previous) {
        return Err("The active project changed.".into());
    }
    let logo = Logo {
        name: image
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| safe_name(name))
            .ok_or("Choose a logo with a valid filename.")?
            .to_owned(),
        identity: image.identity.clone(),
        settings: previous
            .logo
            .as_ref()
            .map(|logo| logo.settings)
            .or_else(|| previous.production.as_ref()?.custom.as_ref()?.branding)
            .unwrap_or_default(),
    };
    if !relink {
        let mut next = previous.clone();
        next.logo = Some(logo);
        next.schema_version = next.schema_version.max(6);
        validate_project(&next)?;
        session.project = Some(next);
    }
    session
        .logo_sources
        .retain(|prior| prior.identity != image.identity);
    session.logo_sources.push_front(Arc::new(image));
    session.logo_sources.truncate(8);
    if relink {
        session.composed = None;
    } else {
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(Some(session.view()))
}

#[tauri::command]
pub(crate) fn studio_logo_edit(
    studio: State<'_, Studio>,
    settings: Option<Settings>,
) -> Result<View, String> {
    let mut session = studio.session()?;
    if studio
        .work
        .lock()
        .map_err(|_| "Studio job state is unavailable.")?
        .is_some()
    {
        return Err("Finish the active Studio job before editing the logo.".into());
    }
    let previous = session
        .project
        .clone()
        .ok_or("Open a Studio project first.")?;
    let mut project = previous.clone();
    if let Some(settings) = settings {
        project
            .logo
            .as_mut()
            .ok_or("Choose a logo first.")?
            .settings = settings;
    } else {
        project.logo = None;
    }
    validate_project(&project)?;
    if project != previous {
        session.project = Some(project);
        let selected = session.selected;
        session.record_edit(Some(previous), selected);
    }
    Ok(session.view())
}
