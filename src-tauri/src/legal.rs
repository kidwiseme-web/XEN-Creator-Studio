use crate::admin;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

pub(crate) const POLICY_VERSION: &str = "2027-01-01-draft";
const MAX_REQUESTS: usize = 200;
const MAX_ACCEPTANCES: usize = 100;
const MAX_NOTE: usize = 2000;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Acceptance {
    pub id: String,
    pub document: String,
    pub policy_version: String,
    pub app_version: String,
    pub accepted_at: u64,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PrivacyRequest {
    pub id: String,
    pub kind: String,
    pub status: String,
    #[serde(default)]
    pub note: String,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredState {
    #[serde(default)]
    acceptances: Vec<Acceptance>,
    #[serde(default)]
    requests: Vec<PrivacyRequest>,
    #[serde(default)]
    checklist: BTreeMap<String, bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LegalStatus {
    policy_version: String,
    app_version: String,
    lawyer_reviewed: bool,
    notice: String,
    storage_path: String,
    acceptances: Vec<Acceptance>,
    requests: Vec<PrivacyRequest>,
    checklist: BTreeMap<String, bool>,
}

fn legal_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "The local app data folder is unavailable.".to_string())?
        .join("legal-v1");
    fs::create_dir_all(&root).map_err(|_| "The legal tracker folder could not be created.".to_string())?;
    Ok(root)
}

fn state_file(root: &Path) -> PathBuf {
    root.join("state.json")
}

fn load(root: &Path) -> StoredState {
    let path = state_file(root);
    let Ok(bytes) = fs::read(&path) else {
        return StoredState::default();
    };
    if bytes.len() > 2 * 1024 * 1024 {
        return StoredState::default();
    }
    serde_json::from_slice(&bytes).unwrap_or_default()
}

fn save(root: &Path, state: &StoredState) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(state).map_err(|_| "The legal tracker data could not be prepared.".to_string())?;
    let path = state_file(root);
    let temp = root.join(format!("state-{}.tmp", Uuid::new_v4()));
    fs::write(&temp, json).map_err(|_| "The legal tracker data could not be saved.".to_string())?;
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    fs::rename(&temp, &path).map_err(|_| "The legal tracker data could not be saved.".to_string())?;
    Ok(())
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn clean_note(note: &str) -> Result<String, String> {
    let trimmed = note.trim();
    if trimmed.chars().count() > MAX_NOTE {
        return Err(format!("Keep notes under {MAX_NOTE} characters."));
    }
    if trimmed.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        return Err("The note contains unsupported characters.".into());
    }
    Ok(trimmed.to_string())
}

fn valid_document(document: &str) -> bool {
    matches!(document, "all" | "terms" | "privacy" | "cookies" | "acceptable" | "refund")
}

fn valid_kind(kind: &str) -> bool {
    matches!(kind, "access" | "deletion" | "correction" | "portability" | "objection" | "other")
}

fn valid_status(status: &str) -> bool {
    matches!(status, "open" | "in_progress" | "completed" | "declined")
}

fn valid_checklist_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn status(root: &Path) -> Result<LegalStatus, String> {
    let state = load(root);
    Ok(LegalStatus {
        policy_version: POLICY_VERSION.into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        lawyer_reviewed: false,
        notice: "These policy pages and checklist are drafts. They have not been reviewed by a licensed attorney and are not legal advice.".into(),
        storage_path: dunce::simplified(&state_file(root)).to_string_lossy().to_string(),
        acceptances: state.acceptances,
        requests: state.requests,
        checklist: state.checklist,
    })
}

#[tauri::command]
pub(crate) fn legal_status(app: AppHandle) -> Result<LegalStatus, String> {
    status(&legal_root(&app)?)
}

#[tauri::command]
pub(crate) fn legal_accept(app: AppHandle, document: String, note: Option<String>) -> Result<LegalStatus, String> {
    let document = document.trim().to_lowercase();
    if !valid_document(&document) {
        return Err("Choose a policy document to record acceptance for.".into());
    }
    let root = legal_root(&app)?;
    let mut state = load(&root);
    state.acceptances.push(Acceptance {
        id: Uuid::new_v4().to_string(),
        document: document.clone(),
        policy_version: POLICY_VERSION.into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        accepted_at: now_ms(),
        note: clean_note(note.as_deref().unwrap_or(""))?,
    });
    if state.acceptances.len() > MAX_ACCEPTANCES {
        let remove = state.acceptances.len() - MAX_ACCEPTANCES;
        state.acceptances.drain(0..remove);
    }
    save(&root, &state)?;
    admin::audit(&app, "legal", "Recorded policy acceptance", &format!("Document: {document}"));
    status(&root)
}

#[tauri::command]
pub(crate) fn legal_acceptance_clear(app: AppHandle) -> Result<LegalStatus, String> {
    let root = legal_root(&app)?;
    let mut state = load(&root);
    state.acceptances.clear();
    save(&root, &state)?;
    admin::audit(&app, "legal", "Cleared policy acceptances", "Removed local acceptance records");
    status(&root)
}

#[tauri::command]
pub(crate) fn legal_checklist_toggle(app: AppHandle, item_id: String, checked: bool) -> Result<LegalStatus, String> {
    let item_id = item_id.trim().to_lowercase();
    if !valid_checklist_id(&item_id) {
        return Err("The checklist item is invalid.".into());
    }
    let root = legal_root(&app)?;
    let mut state = load(&root);
    if checked {
        state.checklist.insert(item_id, true);
    } else {
        state.checklist.remove(&item_id);
    }
    save(&root, &state)?;
    status(&root)
}

#[tauri::command]
pub(crate) fn legal_privacy_request_create(app: AppHandle, kind: String, note: Option<String>) -> Result<LegalStatus, String> {
    let kind = kind.trim().to_lowercase();
    if !valid_kind(&kind) {
        return Err("Choose a valid privacy request type.".into());
    }
    let root = legal_root(&app)?;
    let mut state = load(&root);
    if state.requests.len() >= MAX_REQUESTS {
        return Err("The local privacy request list is full. Mark old requests completed or delete them.".into());
    }
    let now = now_ms();
    state.requests.insert(
        0,
        PrivacyRequest {
            id: Uuid::new_v4().to_string(),
            kind: kind.clone(),
            status: "open".into(),
            note: clean_note(note.as_deref().unwrap_or(""))?,
            created_at: now,
            updated_at: now,
        },
    );
    save(&root, &state)?;
    admin::audit(&app, "legal", "Created local privacy request", &format!("Type: {kind}"));
    status(&root)
}

#[tauri::command]
pub(crate) fn legal_privacy_request_update(app: AppHandle, id: String, status_value: String, note: Option<String>) -> Result<LegalStatus, String> {
    let status_value = status_value.trim().to_lowercase().replace('-', "_");
    if !valid_status(&status_value) {
        return Err("Choose a valid request status.".into());
    }
    let root = legal_root(&app)?;
    let mut state = load(&root);
    let request = state
        .requests
        .iter_mut()
        .find(|request| request.id == id)
        .ok_or("That privacy request was not found.")?;
    request.status = status_value.clone();
    request.updated_at = now_ms();
    if let Some(note) = note {
        request.note = clean_note(&note)?;
    }
    save(&root, &state)?;
    admin::audit(&app, "legal", "Updated local privacy request", &format!("Status: {status_value}"));
    status(&root)
}

#[tauri::command]
pub(crate) fn legal_privacy_request_delete(app: AppHandle, id: String) -> Result<LegalStatus, String> {
    let root = legal_root(&app)?;
    let mut state = load(&root);
    let before = state.requests.len();
    state.requests.retain(|request| request.id != id);
    if state.requests.len() == before {
        return Err("That privacy request was not found.".into());
    }
    save(&root, &state)?;
    admin::audit(&app, "legal", "Deleted local privacy request", "Removed one local request record");
    status(&root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance_checklist_and_privacy_requests_persist_and_validate() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let mut state = load(root);
        state.acceptances.push(Acceptance {
            id: Uuid::new_v4().to_string(),
            document: "all".into(),
            policy_version: POLICY_VERSION.into(),
            app_version: "test".into(),
            accepted_at: now_ms(),
            note: "read".into(),
        });
        state.checklist.insert("entity-name".into(), true);
        state.requests.push(PrivacyRequest {
            id: Uuid::new_v4().to_string(),
            kind: "access".into(),
            status: "open".into(),
            note: "local data".into(),
            created_at: now_ms(),
            updated_at: now_ms(),
        });
        save(root, &state).unwrap();
        let loaded = load(root);
        assert_eq!(loaded.acceptances.len(), 1);
        assert_eq!(loaded.checklist.get("entity-name"), Some(&true));
        assert_eq!(loaded.requests[0].kind, "access");
        let text = fs::read_to_string(state_file(root)).unwrap();
        assert!(text.contains("policyVersion"));
        for bad in ["terms; drop", "javascript", ""] {
            assert!(!valid_document(bad));
        }
        for bad in ["delete-everything", "", "DROP"] {
            assert!(!valid_kind(bad));
        }
        for bad in ["../x", "UPPER", "a b", ""] {
            assert!(!valid_checklist_id(bad));
        }
        assert!(valid_status("in_progress"));
        assert!(!valid_status("finished"));
        assert!(clean_note(&"x".repeat(MAX_NOTE + 1)).is_err());
    }
}
