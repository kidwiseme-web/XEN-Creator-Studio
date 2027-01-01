use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Effect {
    ReadOnly,
    LocalEdit,
    LocalOutput,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Permission {
    LocalCatalog,
    CatalogIdentity,
    ActiveProject,
    NativeSelection,
    NativeDestination,
    UserInput,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Policy {
    Catalog,
    Project,
    Package,
    Worker,
    Diagnostics,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Descriptor {
    id: &'static str,
    version: u32,
    subsystem: &'static str,
    command: &'static str,
    effect: Effect,
    permission: Permission,
    policy: Policy,
    input_contract: &'static str,
    output_contract: &'static str,
    protection: &'static str,
}

macro_rules! capability {
    ($id:literal, $area:literal, $command:literal, $effect:ident, $permission:ident, $policy:ident,
        $inputs:literal, $outputs:literal, $protection:literal) => {
        Descriptor { id: $id, version: 1, subsystem: $area, command: $command,
            effect: Effect::$effect, permission: Permission::$permission, policy: Policy::$policy,
            input_contract: $inputs, output_contract: $outputs, protection: $protection }
    };
}

const CONTRACTS: &[Descriptor] = &[
    capability!("media.library.list", "media", "library_catalog", ReadOnly, LocalCatalog, Catalog,
        "Search query and bounded page", "Visible media records", "On-demand local catalog read"),
    capability!("project.open", "projects", "studio_open", LocalEdit, NativeSelection, Project,
        "Discard confirmation and native project selection", "Studio view or canceled selection", "Existing native picker and file authorization"),
    capability!("project.reopen", "projects", "studio_open_recent", LocalEdit, CatalogIdentity, Project,
        "Known project UUID and discard confirmation", "Studio view", "Verified stored identity and explicit relink rules"),
    capability!("project.save", "projects", "studio_save", LocalOutput, NativeDestination, Project,
        "Save As choice and native destination if required", "Studio view or canceled selection", "Atomic write and latest verified copy"),
    capability!("project.duplicate", "projects", "studio_duplicate", LocalOutput, NativeDestination, Project,
        "Known saved project UUID and new native destination", "Publication and catalog result", "No-overwrite copy"),
    capability!("project.checkpoint", "projects", "studio_history_checkpoint", LocalOutput, CatalogIdentity, Project,
        "Known saved project UUID and checkpoint label", "Result", "Bounded verified checkpoints"),
    capability!("project.package.export", "projects", "studio_package_export", LocalOutput, NativeDestination, Package,
        "Current linked sources and native destination", "Publication or canceled selection", "Typed dependencies, size checks and atomic publication"),
    capability!("project.package.import", "projects", "studio_package_import", LocalOutput, NativeSelection, Package,
        "Native package selection, operation ID and discard confirmation", "Studio view or canceled selection", "Manifest, hash, AppContainer and imported-source receipt"),
    capability!("template.list", "templates", "studio_custom_templates", ReadOnly, LocalCatalog, Catalog,
        "None", "Validated local templates", "Lazy bounded local scan"),
    capability!("template.capture", "templates", "studio_save_as_template", LocalOutput, ActiveProject, Project,
        "Template name and description", "Result", "Typed reusable settings only"),
    capability!("template.instantiate", "templates", "studio_instantiate_custom", LocalEdit, CatalogIdentity, Project,
        "Saved template UUID and discard confirmation", "Independent Studio view", "Validated layout and empty media slots"),
    capability!("template.duplicate", "templates", "studio_duplicate_template", LocalOutput, CatalogIdentity, Project,
        "Saved template UUID", "Result", "New template UUID and no-overwrite publication"),
    capability!("template.exchange", "templates", "studio_template_file", LocalOutput, NativeSelection, Project,
        "Optional template UUID and native selection", "Publication or canceled selection", "Closed settings schema"),
    capability!("studio.render", "studio", "studio_export", LocalOutput, NativeDestination, Worker,
        "Operation ID, progress channel and native output selection", "Verified publication or cancellation", "Verified output and idempotent recovery journal"),
    capability!("studio.captions.file", "studio", "studio_caption_file", LocalOutput, NativeSelection, Project,
        "Import or export choice, operation ID and native selection", "Studio view or canceled selection", "Bounded SRT parser and verified publication"),
    capability!("voice.generate", "voice", "studio_voice_generate", LocalOutput, UserInput, Worker,
        "Text, rate, preview flag and operation ID", "Verified WAV asset", "Optional qualified local model and bounded job"),
    capability!("recognition.local", "recognition", "studio_transcribe_file", LocalEdit, NativeSelection, Worker,
        "Native audio selection and recognition options", "Transcript segments", "Optional qualified local model and bounded job"),
    capability!("artifact.list", "artifacts", "studio_catalog", ReadOnly, LocalCatalog, Catalog,
        "None", "Verified catalog identity and provenance summaries", "Local read without automatic path grants"),
    capability!("artifact.reveal", "artifacts", "studio_artifact_show", LocalEdit, CatalogIdentity, Catalog,
        "Artifact UUID and explicit open or reveal", "Result", "Validated type, identity and user action"),
    capability!("guardian.snapshot", "guardian", "guardian_worker_snapshot", ReadOnly, LocalCatalog, Diagnostics,
        "None", "Up to 32 categorical outcomes", "Nonblocking in-process bounded read"),
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CapabilityRegistry {
    schema_version: u32,
    descriptors: &'static [Descriptor],
}

/// Discovery publishes verified contract metadata. Native handlers retain all execution authority.
#[tauri::command]
pub(crate) fn xen_capabilities() -> CapabilityRegistry {
    CapabilityRegistry { schema_version: 1, descriptors: CONTRACTS }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn descriptors_are_unique_and_bound_to_native_handler_names() {
        let main = include_str!("main.rs");
        let dispatch = main.split(".invoke_handler(tauri::generate_handler![").nth(1).unwrap();
        let mut ids = HashSet::new();
        for row in xen_capabilities().descriptors {
            assert!(ids.insert(row.id));
            assert!(dispatch.contains(&format!("::{},", row.command))
                || dispatch.contains(&format!("            {},", row.command)), "{}", row.command);
            assert!(row.version > 0 && !row.input_contract.is_empty() && !row.output_contract.is_empty());
        }
    }
}
