use serde::Serialize;
use tauri::{AppHandle, State};

#[derive(Default)]
pub(crate) struct Updates {
    #[cfg(feature = "release-pilot")]
    inner: tokio::sync::Mutex<pilot::Pending>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Status {
    installed: String,
    channel: &'static str,
    available: Option<String>,
    notes: Option<String>,
    checked_at_ms: Option<u128>,
    staged: bool,
    enabled: bool,
}

#[tauri::command]
pub(crate) async fn update_status(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> Result<Status, String> {
    #[cfg(feature = "release-pilot")]
    if pilot::enabled(&app) {
        let pending = updates
            .inner
            .try_lock()
            .map_err(|_| "An update operation is in progress.")?;
        return Ok(pending.status(&app));
    }
    let _ = updates;
    Ok(Status {
        installed: app.package_info().version.to_string(),
        channel: "Local release",
        available: None,
        notes: None,
        checked_at_ms: None,
        staged: false,
        enabled: false,
    })
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Progress {
    phase: &'static str,
    received: usize,
    total: usize,
}

#[tauri::command]
pub(crate) async fn update_check(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> Result<Status, String> {
    #[cfg(feature = "release-pilot")]
    if pilot::enabled(&app) {
        let mut pending = updates
            .inner
            .try_lock()
            .map_err(|_| "An update operation is in progress.")?;
        pending.check(&app).await?;
        return Ok(pending.status(&app));
    }
    let _ = (app, updates);
    Err("A production update service is not configured.".into())
}

#[tauri::command]
pub(crate) async fn update_download(
    app: AppHandle,
    updates: State<'_, Updates>,
    progress: tauri::ipc::Channel<Progress>,
) -> Result<Status, String> {
    #[cfg(feature = "release-pilot")]
    if pilot::enabled(&app) {
        let mut pending = updates
            .inner
            .try_lock()
            .map_err(|_| "An update operation is in progress.")?;
        pending.download(&app, progress).await?;
        return Ok(pending.status(&app));
    }
    let _ = (app, updates, progress);
    Err("A production update service is not configured.".into())
}

#[tauri::command]
pub(crate) async fn update_install(
    app: AppHandle,
    updates: State<'_, Updates>,
    state: State<'_, crate::AppState>,
    studio: State<'_, crate::studio::Studio>,
) -> Result<(), String> {
    #[cfg(feature = "release-pilot")]
    if pilot::enabled(&app) {
        return pilot::install(&app, &updates, &state, &studio).await;
    }
    let _ = (app, updates, state, studio);
    Err("A production update service is not configured.".into())
}

#[cfg(feature = "release-pilot")]
mod pilot {
    use super::*;
    use std::{
        sync::atomic::Ordering,
        time::{Duration, SystemTime, UNIX_EPOCH},
    };
    use tauri::Manager;
    use tauri_plugin_updater::{Update, UpdaterExt};
    use url::Url;

    const ENDPOINT: &str = "http://127.0.0.1:48721/";
    const TARGET: &str = "windows-aarch64-nsis";
    const META_LIMIT: usize = 64 * 1024;
    const ARTIFACT_LIMIT: usize = 256 * 1024 * 1024;
    const PUBKEY: Option<&str> = option_env!("XEN_PILOT_PUBLIC_KEY");

    pub(super) fn enabled(app: &AppHandle) -> bool {
        cfg!(target_arch = "aarch64")
            && app.config().identifier == "local.xen.media-downloader.pilot"
            && PUBKEY.is_some_and(|key| !key.trim().is_empty())
    }

    fn client() -> Result<reqwest::Client, String> {
        reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(90))
            .build()
            .map_err(|_| "Could not initialize the local update connection.".into())
    }

    fn allowed_artifact(url: &Url) -> bool {
        url.scheme() == "http"
            && url.host_str() == Some("127.0.0.1")
            && url.port() == Some(48721)
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
            && url.path() == "/setup.exe"
    }

    async fn read_bounded(
        mut response: reqwest::Response,
        max: usize,
        progress: impl Fn(usize, usize),
    ) -> Result<Vec<u8>, String> {
        let total = response
            .content_length()
            .and_then(|length| usize::try_from(length).ok())
            .filter(|length| *length > 0 && *length <= max)
            .ok_or("The update server returned an invalid content length.")?;
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| "The update download was interrupted.")?
        {
            if bytes.len() + chunk.len() > total {
                return Err("The update response exceeded its declared size.".into());
            }
            bytes.extend_from_slice(&chunk);
            progress(bytes.len(), total);
        }
        if bytes.len() != total {
            return Err("The update download ended before all bytes arrived.".into());
        }
        Ok(bytes)
    }

    #[derive(Default)]
    pub(super) struct Pending {
        pub(super) checked: Option<u128>,
        update: Option<Update>,
        bytes: Option<Vec<u8>>,
    }

    impl Pending {
        pub(super) fn status(&self, app: &AppHandle) -> Status {
            Status {
                installed: app.package_info().version.to_string(),
                channel: "Signed local pilot",
                available: self.update.as_ref().map(|u| u.version.clone()),
                notes: self.update.as_ref().and_then(|u| u.body.clone()),
                checked_at_ms: self.checked,
                staged: self.bytes.is_some(),
                enabled: true,
            }
        }

        pub(super) async fn check(&mut self, app: &AppHandle) -> Result<(), String> {
            self.update = None;
            self.bytes = None;
            self.checked = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .map(|time| time.as_millis());
            let endpoint = Url::parse(ENDPOINT).expect("fixed pilot endpoint");
            let response = client()?
                .get(endpoint.join("manifest.json").expect("fixed manifest path"))
                .send()
                .await
                .map_err(|_| "The local update pilot is unreachable.")?;
            if response.status() == reqwest::StatusCode::NO_CONTENT {
                return Ok(());
            }
            let response = response
                .error_for_status()
                .map_err(|_| "The update service returned an error.")?;
            let bytes = read_bounded(response, META_LIMIT, |_, _| {}).await?;
            let metadata: serde_json::Value =
                serde_json::from_slice(&bytes).map_err(|_| "Invalid update metadata.")?;
            if metadata["platforms"].get(TARGET).is_none() {
                return Err("No Windows ARM64 NSIS package was announced.".into());
            }
            let updater = app
                .updater_builder()
                .target(TARGET)
                .endpoints(vec![endpoint])
                .map_err(|err| err.to_string())?
                .pubkey(PUBKEY.expect("enabled pilot has a key"))
                .build()
                .map_err(|err| err.to_string())?;
            let update = updater
                .restore_update(metadata)
                .map_err(|err| format!("Invalid update metadata. {err}"))?;
            if let Some(update) = update {
                if !allowed_artifact(&update.download_url) {
                    return Err("The announced package is outside the local pilot endpoint.".into());
                }
                self.update = Some(update);
            }
            Ok(())
        }

        pub(super) async fn download(
            &mut self,
            app: &AppHandle,
            channel: tauri::ipc::Channel<Progress>,
        ) -> Result<(), String> {
            self.bytes = None;
            let update = self
                .update
                .as_ref()
                .ok_or("Check for an available update first.")?;
            let directory = app
                .path()
                .app_local_data_dir()
                .map_err(|_| "The pilot data folder is unavailable.")?;
            std::fs::create_dir_all(&directory)
                .map_err(|_| "Could not prepare the pilot data folder.")?;
            crate::studio::update_storage(&directory, 512 * 1024 * 1024)?;
            let response = client()?
                .get(update.download_url.clone())
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(|_| "The update package could not be retrieved.")?;
            let bytes = read_bounded(response, ARTIFACT_LIMIT, |received, total| {
                let _ = channel.send(Progress {
                    phase: "Downloading",
                    received,
                    total,
                });
            })
            .await?;
            let total = bytes.len();
            let _ = channel.send(Progress {
                phase: "Verifying",
                received: total,
                total,
            });
            update
                .verify(&bytes)
                .map_err(|err| format!("Update signature verification failed. {err}"))?;
            self.bytes = Some(bytes);
            Ok(())
        }
    }

    pub(super) async fn install(
        app: &AppHandle,
        updates: &Updates,
        state: &crate::AppState,
        studio: &crate::studio::Studio,
    ) -> Result<(), String> {
        let permitted = app
            .path()
            .local_data_dir()
            .map_err(|_| "Could not find the local installation.")?
            .join("XEN Creator Studio Development")
            .join("XEN Creator Studio.exe");
        let executable =
            std::env::current_exe().map_err(|_| "Could not identify the current executable.")?;
        if !matches!((dunce::canonicalize(&permitted), dunce::canonicalize(&executable)), (Ok(expected), Ok(found)) if expected == found)
        {
            return Err("Launch the installed development pilot before applying an update.".into());
        }
        let pending = updates
            .inner
            .try_lock()
            .map_err(|_| "An update operation is in progress.")?;
        let update = pending
            .update
            .as_ref()
            .ok_or("No checked update is available.")?;
        let bytes = pending
            .bytes
            .as_ref()
            .ok_or("Download and verify the update first.")?;
        if studio.protect_close() {
            return Err("Save or discard the Studio edits before updating.".into());
        }
        if state.shutdown.swap(true, Ordering::SeqCst) {
            return Err("The application is already closing.".into());
        }
        if state.workers.load(Ordering::SeqCst) != 0 {
            state.shutdown.store(false, Ordering::SeqCst);
            return Err("Let active Download and Studio jobs finish before updating.".into());
        }
        let result = update
            .install(bytes)
            .map_err(|err| format!("Could not start the verified installer. {err}"));
        state.shutdown.store(false, Ordering::SeqCst);
        result
    }
}
