//! Admin only controls for XEN Creator Studio.
//! Admin access is tied to the signed-in account email and checked on the native side.

use crate::identity::{self, Identity};
use crate::AppState;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

pub(crate) const DEFAULT_ADMINS: [&str; 2] = [
    "kidwise.me@gmail.com",
    "maksimumgreenelectronics@gmail.com",
];
const MAX_ADMINS: usize = 20;
const MAX_AUDIT: usize = 500;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Controls {
    pub assistant_enabled: bool,
    pub allow_downloads: bool,
    pub allow_exports: bool,
    pub allow_browser_open: bool,
    pub allow_remote_ai: bool,
    pub allow_connectors: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            assistant_enabled: true,
            allow_downloads: true,
            allow_exports: true,
            allow_browser_open: true,
            allow_remote_ai: true,
            allow_connectors: true,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminFile {
    admins: Vec<String>,
    #[serde(default)]
    controls: Controls,
}

impl Default for AdminFile {
    fn default() -> Self {
        Self {
            admins: DEFAULT_ADMINS.iter().map(|email| email.to_string()).collect(),
            controls: Controls::default(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AuditEntry {
    pub at: u64,
    pub actor: String,
    pub action: String,
    pub detail: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminStatus {
    pub signed_in: bool,
    pub email: Option<String>,
    pub is_admin: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminStats {
    pub signed_in_email: Option<String>,
    pub admin_count: usize,
    pub downloads: usize,
    pub queue: usize,
    pub history_entries: usize,
    pub identity_mode: String,
    pub local_data_folder: String,
    pub app_version: String,
    pub platform: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminSnapshot {
    pub email: String,
    pub admins: Vec<String>,
    pub controls: Controls,
    pub audit: Vec<AuditEntry>,
    pub stats: AdminStats,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub(crate) enum AdminAction {
    AddAdmin { email: String },
    RemoveAdmin { email: String },
    SetControl { control: String, value: bool },
    ClearAudit,
    OpenDataFolder,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

fn admin_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "XEN could not find its local app data folder.")?;
    Ok(root.join("admin-v1"))
}

fn valid_email(value: &str) -> Result<String, String> {
    let value = value.trim().to_ascii_lowercase();
    if value.is_empty()
        || value.len() > 254
        || value.contains(|ch: char| ch.is_control() || ch.is_whitespace())
        || !value
            .split_once('@')
            .is_some_and(|(name, host)| !name.is_empty() && !host.is_empty() && !host.contains('@'))
    {
        return Err("Enter a complete email address.".into());
    }
    Ok(value)
}

fn load_file(root: &Path) -> AdminFile {
    let path = root.join("admins.json");
    let Ok(bytes) = fs::read(&path) else {
        return AdminFile::default();
    };
    let mut file: AdminFile = serde_json::from_slice(&bytes).unwrap_or_default();
    file.admins = file
        .admins
        .into_iter()
        .filter_map(|email| valid_email(&email).ok())
        .collect();
    file
}

/// Restore both owner emails and keep the signed-in device account usable.
fn reset_admins(file: &mut AdminFile, current: &str) -> Result<(), String> {
    let current = valid_email(current)?;
    let mut admins: Vec<String> = DEFAULT_ADMINS.iter().map(|email| email.to_string()).collect();
    if !admins.iter().any(|email| email == &current) {
        admins.push(current);
    }
    file.admins = admins;
    Ok(())
}

/// Move the signed-in admin to a new email without dropping the owner list.
fn transfer_admins(file: &mut AdminFile, current: &str, new_email: &str) -> Result<(), String> {
    let current = valid_email(current)?;
    let new_email = valid_email(new_email)?;
    if current == new_email {
        return Err("This is already the signed-in admin email.".into());
    }
    if !file.admins.iter().any(|email| email == &new_email) {
        if file.admins.len() >= MAX_ADMINS {
            return Err("This admin list is full. Remove an admin first.".into());
        }
        file.admins.push(new_email.clone());
    }
    if !DEFAULT_ADMINS.contains(&current.as_str()) {
        file.admins.retain(|email| email != &current);
    }
    if file.admins.is_empty() {
        file.admins.push(new_email);
    }
    Ok(())
}

fn save_file(root: &Path, file: &AdminFile) -> Result<(), String> {
    fs::create_dir_all(root).map_err(|_| "XEN could not create the admin data folder.")?;
    let bytes = serde_json::to_vec_pretty(&AdminFile {
        controls: file.controls.clone(),
        ..file.clone()
    })
    .map_err(|_| "XEN could not save admin settings.")?;
    fs::write(root.join("admins.json"), bytes).map_err(|_| "XEN could not save admin settings.".into())
}

pub(crate) fn controls(app: &AppHandle) -> Controls {
    admin_root(app)
        .ok()
        .map(|root| load_file(&root).controls)
        .unwrap_or_default()
}

fn audit_path(root: &Path) -> PathBuf {
    root.join("audit.jsonl")
}

pub(crate) fn audit(app: &AppHandle, actor: &str, action: &str, detail: &str) {
    let Ok(root) = admin_root(app) else { return };
    if fs::create_dir_all(&root).is_err() {
        return;
    }
    let entry = AuditEntry {
        at: now_ms(),
        actor: actor.to_string(),
        action: action.to_string(),
        detail: detail.chars().take(800).collect(),
    };
    let Ok(line) = serde_json::to_string(&entry) else { return };
    let path = audit_path(&root);
    let mut lines: Vec<String> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .map(|line| line.to_string())
        .collect();
    lines.push(line);
    if lines.len() > MAX_AUDIT {
        let keep = lines.len() - MAX_AUDIT;
        lines.drain(0..keep);
    }
    let _ = fs::write(&path, lines.join("\n") + "\n");
}

pub(crate) fn read_audit(root: &Path) -> Vec<AuditEntry> {
    fs::read_to_string(audit_path(root))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str::<AuditEntry>(line).ok())
        .collect()
}

fn is_admin_email(root: &Path, email: &str) -> bool {
    let email = email.trim().to_ascii_lowercase();
    load_file(root).admins.iter().any(|admin| admin == &email)
}

#[tauri::command]
pub(crate) fn admin_status(app: AppHandle, identity: State<'_, Identity>) -> Result<AdminStatus, String> {
    let root = admin_root(&app)?;
    let email = identity::signed_in_email(&identity)?;
    let is_admin = email
        .as_deref()
        .is_some_and(|email| is_admin_email(&root, email));
    Ok(AdminStatus {
        signed_in: email.is_some(),
        email,
        is_admin,
    })
}

fn snapshot_for(app: &AppHandle, state: &AppState, email: String, root: &Path) -> Result<AdminSnapshot, String> {
    let file = load_file(root);
    let (downloads, queue, history_entries) = state
        .settings
        .lock()
        .map(|settings| (settings.history.len(), settings.queue.len(), settings.history.len()))
        .map_err(|_| "Local settings are unavailable.")?;
    let app_root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "XEN could not find its local app data folder.")?;
    let identity_mode = if app_root.join("identity-v1").join("provider.json").is_file() {
        "Hosted account provider".to_string()
    } else if app_root.join("identity-v1").join("device-account.json").is_file() {
        "Device account on this PC".to_string()
    } else {
        "No account created".to_string()
    };
    let mut audit = read_audit(root);
    audit.reverse();
    audit.truncate(100);
    Ok(AdminSnapshot {
        email: email.clone(),
        admins: file.admins.clone(),
        controls: file.controls.clone(),
        audit,
        stats: AdminStats {
            signed_in_email: Some(email),
            admin_count: file.admins.len(),
            downloads,
            queue,
            history_entries,
            identity_mode,
            local_data_folder: app_root.to_string_lossy().into_owned(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            platform: "Windows ARM64".to_string(),
        },
    })
}

#[tauri::command]
pub(crate) fn admin_snapshot(
    app: AppHandle,
    identity: State<'_, Identity>,
    state: State<'_, AppState>,
) -> Result<AdminSnapshot, String> {
    let root = admin_root(&app)?;
    let email = identity::signed_in_email(&identity)?
        .ok_or("Sign in with an admin account to open the admin console.")?;
    if !is_admin_email(&root, &email) {
        return Err("Admin access only. This account is not an admin.".into());
    }
    snapshot_for(&app, &state, email, &root)
}

#[tauri::command]
pub(crate) fn admin_action(
    app: AppHandle,
    identity: State<'_, Identity>,
    state: State<'_, AppState>,
    action: AdminAction,
) -> Result<AdminSnapshot, String> {
    let root = admin_root(&app)?;
    let email = identity::signed_in_email(&identity)?
        .ok_or("Sign in with an admin account to open the admin console.")?;
    if !is_admin_email(&root, &email) {
        return Err("Admin access only. This account is not an admin.".into());
    }
    let mut file = load_file(&root);
    let detail = match action {
        AdminAction::AddAdmin { email: new_email } => {
            let new_email = valid_email(&new_email)?;
            if !file.admins.iter().any(|admin| admin == &new_email) {
                if file.admins.len() >= MAX_ADMINS {
                    return Err("This admin list is full. Remove an admin first.".into());
                }
                file.admins.push(new_email.clone());
            }
            format!("Added admin {new_email}")
        }
        AdminAction::RemoveAdmin { email: removed } => {
            let removed = valid_email(&removed)?;
            if removed == email {
                return Err("You cannot remove the admin account you are signed in with.".into());
            }
            if file.admins.len() <= 1 {
                return Err("Keep at least one admin.".into());
            }
            if !file.admins.iter().any(|admin| admin == &removed) {
                return Err("That email is not in the admin list.".into());
            }
            file.admins.retain(|admin| admin != &removed);
            format!("Removed admin {removed}")
        }
        AdminAction::SetControl { control, value } => {
            match control.as_str() {
                "assistantEnabled" => file.controls.assistant_enabled = value,
                "allowDownloads" => file.controls.allow_downloads = value,
                "allowExports" => file.controls.allow_exports = value,
                "allowBrowserOpen" => file.controls.allow_browser_open = value,
                "allowRemoteAi" => file.controls.allow_remote_ai = value,
                "allowConnectors" => file.controls.allow_connectors = value,
                _ => return Err("Unknown admin control.".into()),
            }
            format!("Set {control} to {value}")
        }
        AdminAction::ClearAudit => {
            let _ = fs::remove_file(audit_path(&root));
            "Cleared the audit log".to_string()
        }
        AdminAction::OpenDataFolder => {
            let root_dir = app
                .path()
                .app_local_data_dir()
                .map_err(|_| "XEN could not find its local app data folder.")?;
            app.opener()
                .open_path(root_dir.to_string_lossy(), None::<&str>)
                .map_err(|error| format!("Windows could not open the app data folder. {error}"))?;
            "Opened the app data folder".to_string()
        }
    };
    save_file(&root, &file)?;
    if !matches!(action_name(&detail), "Cleared the audit log") {
        audit(&app, &email, "admin", &detail);
    }
    snapshot_for(&app, &state, email, &root)
}

/// Change the email on this PC's signed-in device account. Only an admin can transfer it.
#[tauri::command]
pub(crate) fn admin_transfer_access(
    app: AppHandle,
    identity: State<'_, Identity>,
    state: State<'_, AppState>,
    email: String,
    password: String,
) -> Result<AdminSnapshot, String> {
    let root = admin_root(&app)?;
    let current = identity::signed_in_email(&identity)?
        .ok_or("Sign in with an admin account to open the admin console.")?;
    if !is_admin_email(&root, &current) {
        return Err("Admin access only. This account is not an admin.".into());
    }
    let new_email = valid_email(&email)?;
    if new_email == valid_email(&current)? {
        return Err("This is already the signed-in admin email.".into());
    }
    let verified = identity::verify_device_password(&identity, &password)?;
    if !verified.eq_ignore_ascii_case(&current) {
        return Err("The signed-in account does not match this device account.".into());
    }
    let mut file = load_file(&root);
    let original = file.clone();
    transfer_admins(&mut file, &current, &new_email)?;
    save_file(&root, &file)?;
    let changed = match identity::change_device_email(&identity, &password, &new_email) {
        Ok(changed) => changed,
        Err(error) => {
            let _ = save_file(&root, &original);
            return Err(error);
        }
    };
    audit(
        &app,
        &changed,
        "admin",
        &format!("Transferred device account email from {current} to {changed}"),
    );
    snapshot_for(&app, &state, changed, &root)
}

/// Local recovery for the device account owner: re-check the password and restore the admin list.
/// This command is separate from admin commands because it must work when the account is locked out.
#[tauri::command]
pub(crate) fn admin_reset_access(
    app: AppHandle,
    identity: State<'_, Identity>,
    state: State<'_, AppState>,
    password: String,
) -> Result<AdminSnapshot, String> {
    let root = admin_root(&app)?;
    let current = identity::signed_in_email(&identity)?
        .ok_or("Sign in with your device account first.")?;
    let verified = identity::verify_device_password(&identity, &password)?;
    if !verified.eq_ignore_ascii_case(&current) {
        return Err("Sign in with your device account first.".into());
    }
    let mut file = load_file(&root);
    reset_admins(&mut file, &verified)?;
    save_file(&root, &file)?;
    audit(
        &app,
        &verified,
        "admin",
        &format!("Reset admin access for {verified}"),
    );
    snapshot_for(&app, &state, verified, &root)
}

fn action_name(detail: &str) -> &str {
    detail
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_admins_are_the_two_owner_emails() {
        let file = AdminFile::default();
        assert_eq!(file.admins, vec!["kidwise.me@gmail.com", "maksimumgreenelectronics@gmail.com"]);
        assert!(is_admin_email_for(&file, "KIDWISE.ME@gmail.com"));
        assert!(!is_admin_email_for(&file, "someone@example.com"));
    }

    fn is_admin_email_for(file: &AdminFile, email: &str) -> bool {
        file.admins.iter().any(|admin| admin == &email.trim().to_ascii_lowercase())
    }

    #[test]
    fn admin_file_respects_saved_list_and_preserves_controls() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path()).unwrap();
        let partial = serde_json::json!({ "admins": ["extra@example.com"], "controls": { "assistantEnabled": false } });
        fs::write(dir.path().join("admins.json"), serde_json::to_vec(&partial).unwrap()).unwrap();
        let file = load_file(dir.path());
        assert_eq!(file.admins, vec!["extra@example.com"]);
        assert!(!file.controls.assistant_enabled);
        assert!(file.controls.allow_downloads);
    }

    #[test]
    fn reset_restores_owners_and_keeps_the_current_email() {
        let mut file = AdminFile {
            admins: vec!["other@example.com".to_string()],
            controls: Controls { allow_connectors: false, ..Controls::default() },
        };
        reset_admins(&mut file, "New.Owner@Example.com").unwrap();
        assert_eq!(
            file.admins,
            vec![
                "kidwise.me@gmail.com",
                "maksimumgreenelectronics@gmail.com",
                "new.owner@example.com",
            ]
        );
        assert!(!file.controls.allow_connectors);
        assert!(file.controls.allow_exports);
    }

    #[test]
    fn transfer_adds_target_keeps_owner_defaults_and_drops_non_owner_old_email() {
        let mut file = AdminFile::default();
        transfer_admins(&mut file, "kidwise.me@gmail.com", "new.admin@example.com").unwrap();
        assert!(file.admins.contains(&"kidwise.me@gmail.com".to_string()));
        assert!(file.admins.contains(&"maksimumgreenelectronics@gmail.com".to_string()));
        assert!(file.admins.contains(&"new.admin@example.com".to_string()));

        let mut custom = AdminFile {
            admins: vec!["old.admin@example.com".to_string(), "extra@example.com".to_string()],
            controls: Controls::default(),
        };
        transfer_admins(&mut custom, "old.admin@example.com", "new.admin@example.com").unwrap();
        assert!(!custom.admins.contains(&"old.admin@example.com".to_string()));
        assert!(custom.admins.contains(&"extra@example.com".to_string()));
        assert!(custom.admins.contains(&"new.admin@example.com".to_string()));
        assert!(transfer_admins(&mut custom, "new.admin@example.com", "NEW.ADMIN@example.com").is_err());
    }
}
