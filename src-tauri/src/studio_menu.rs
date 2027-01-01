use tauri::{
    menu::{Menu, MenuItem, Submenu},
    AppHandle, Emitter, Manager, State,
};

pub(crate) struct StudioMenu {
    pub save: MenuItem<tauri::Wry>,
    pub save_as: MenuItem<tauri::Wry>,
    pub export: MenuItem<tauri::Wry>,
    pub start: MenuItem<tauri::Wry>,
    pub end: MenuItem<tauri::Wry>,
    pub info: MenuItem<tauri::Wry>,
}

pub(crate) fn install(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, label: &str, enabled: bool, key: Option<&str>| {
        MenuItem::with_id(app, id, label, enabled, key)
    };
    let new = item("new", "&New Project", true, Some("Ctrl+N"))?;
    let import = item("import", "&Import Video…", true, Some("Ctrl+I"))?;
    let open = item("open", "&Open Project…", true, Some("Ctrl+O"))?;
    let save = item("save", "&Save Project", false, Some("Ctrl+S"))?;
    let save_as = item("save-as", "Save Project &As…", false, Some("Ctrl+Shift+S"))?;
    let export = item("export", "&Export MP4…", false, Some("Ctrl+E"))?;
    let exit = item("exit", "E&xit", true, None)?;
    let file = Submenu::with_items(
        app,
        "&File",
        true,
        &[&new, &import, &open, &save, &save_as, &export, &exit],
    )?;

    let start = item("trim-start", "Set Trim &Start to Playhead", false, None)?;
    let end = item("trim-end", "Set Trim &End to Playhead", false, None)?;
    let edit = Submenu::with_items(app, "&Edit", true, &[&start, &end])?;

    let home = item("home", "&Home", true, None)?;
    let download = item("download", "&Download", true, None)?;
    let studio = item("studio", "&Studio", true, None)?;
    let inspector = item("inspector", "Toggle &Inspector", true, None)?;
    let view = Submenu::with_items(app, "&View", true, &[&home, &download, &studio, &inspector])?;

    let info = item("media-info", "&Media Information", false, None)?;
    let settings = item("settings", "&Settings", true, None)?;
    let tools = Submenu::with_items(app, "&Tools", true, &[&info, &settings])?;

    let minimize = item("minimize", "Mi&nimize", true, None)?;
    let maximize = item("maximize", "&Maximize or Restore", true, None)?;
    let window = Submenu::with_items(app, "&Window", true, &[&minimize, &maximize])?;

    let getting_started = item("help", "&Getting Started", true, None)?;
    let shortcuts = item("shortcuts", "&Keyboard Shortcuts", true, None)?;
    let privacy = item("privacy", "&Privacy Information", true, None)?;
    let about = item("about", "&About", true, None)?;
    let updates = item("updates", "Check for &Updates", true, None)?;
    let help = Submenu::with_items(
        app,
        "&Help",
        true,
        &[&getting_started, &shortcuts, &privacy, &updates, &about],
    )?;
    app.set_menu(Menu::with_items(
        app,
        &[&file, &edit, &view, &tools, &window, &help],
    )?)?;
    app.manage(StudioMenu {
        save,
        save_as,
        export,
        start,
        end,
        info,
    });
    Ok(())
}

pub(crate) fn run(app: &AppHandle, command: &str) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    match command {
        "exit" => {
            let _ = window.close();
        }
        "minimize" => {
            let _ = window.minimize();
        }
        "maximize" => {
            if window.is_maximized().unwrap_or(false) {
                let _ = window.unmaximize();
            } else {
                let _ = window.maximize();
            }
        }
        command => {
            let _ = window.emit("xen-menu", command);
        }
    }
}

#[tauri::command]
pub(crate) fn studio_menu_state(
    has_project: bool,
    has_asset: bool,
    can_export: Option<bool>,
    busy: bool,
    menu: State<'_, StudioMenu>,
) {
    for item in [&menu.save, &menu.save_as] {
        let _ = item.set_enabled(has_project && !busy);
    }
    let _ = menu
        .export
        .set_enabled(can_export.unwrap_or(has_asset) && !busy);
    for item in [&menu.start, &menu.end, &menu.info] {
        let _ = item.set_enabled(has_asset && !busy);
    }
}
