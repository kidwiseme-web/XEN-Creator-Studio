import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState, type FormEvent } from "react";

type Workflow = {
  id: string; name: string; description: string; createdAt: number; updatedAt: number;
  lastUsed: number | null; runCount: number;
  trim: { startMs: number; endMs: number }; splitsMs: number[]; exportPreset: string; smartReframe: boolean;
  title: { text: string } | null;
  captions: { style: string } | null;
  logo: { size: number; opacity: number } | null;
  overlays: Array<{ opacity: number }>;
  audio: { clips: Array<{ track: string; gain: number; fadeInSamples: number; fadeOutSamples: number }> } | null;
};
type WorkflowView = { workflow: Workflow; summary: string[]; savedMedia: string[]; notSaved: string[] };
type BatchItem = { id: string; name: string; stage: string; state: string; percent: number; timeMs: number; result: string };
type BatchSlot = { key: string; label: string; accepts: string; required: boolean; pickedName: string | null; path: string | null; missing: boolean; missingLine: string | null };
type Batch = {
  workflowId: string | null; workflowName: string; workflowSummary: string[];
  savedMedia: string[]; notSaved: string[]; sourceMissingLine: string | null;
  status: string; running: boolean; paused: boolean; outputFolder: string | null;
  slots: BatchSlot[]; items: BatchItem[];
  estimate: { averageMs: number | null; remainingMs: number | null; finished: number; note: string };
  elapsedMs: number;
};
type CatalogAsset = { id: string; title: string; kind: string; external?: boolean };
type Catalog = { assets: CatalogAsset[] };

type EditState = {
  name: string; description: string; trimStartMs: string; trimEndMs: string; splitsMs: string;
  exportPreset: string; smartReframe: boolean; titleText: string; captionStyle: string;
  musicGain: string; musicFadeInMs: string; musicFadeOutMs: string;
  logoSize: string; logoOpacity: string; overlayOpacity: string;
};

const videoFilters = [{ name: "Video", extensions: ["mp4", "mov", "mkv", "webm", "avi", "ts", "mts", "m2ts", "m4v"] }];
const imageFilters = [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "bmp"] }];
const audioFilters = [{ name: "Audio", extensions: ["wav", "mp3", "flac", "aac", "m4a", "ogg", "opus"] }];

function clock(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) ms = 0;
  if (ms < 1000) return ms + " ms";
  if (ms < 60000) return (ms / 1000).toFixed(1) + " s";
  return Math.floor(ms / 60000) + " min " + Math.round((ms % 60000) / 1000) + " s";
}

function editFrom(workflow: Workflow): EditState {
  const music = workflow.audio?.clips.find(clip => clip.track === "music");
  return {
    name: workflow.name,
    description: workflow.description,
    trimStartMs: String(workflow.trim.startMs),
    trimEndMs: String(workflow.trim.endMs),
    splitsMs: workflow.splitsMs.join(", "),
    exportPreset: workflow.exportPreset,
    smartReframe: workflow.smartReframe,
    titleText: workflow.title?.text ?? "",
    captionStyle: workflow.captions?.style ?? "standard",
    musicGain: music ? String(music.gain) : "",
    musicFadeInMs: music ? String(Math.round(music.fadeInSamples / 48)) : "",
    musicFadeOutMs: music ? String(Math.round(music.fadeOutSamples / 48)) : "",
    logoSize: workflow.logo ? String(workflow.logo.size) : "",
    logoOpacity: workflow.logo ? String(workflow.logo.opacity) : "",
    overlayOpacity: workflow.overlays.length ? String(workflow.overlays[0].opacity) : "",
  };
}

export function WorkflowsWorkspace({ visible, onNavigate }: { visible: boolean; onNavigate: (destination: "Studio" | "Asset Library") => void }) {
  const [list, setList] = useState<WorkflowView[]>([]);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [edit, setEdit] = useState<EditState | null>(null);
  const [renamingId, setRenamingId] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState("");
  const [deletingId, setDeletingId] = useState<string | null>(null);
  const [run, setRun] = useState<Batch | null>(null);
  const [runOpen, setRunOpen] = useState(false);
  const [assetPicker, setAssetPicker] = useState(false);
  const [assets, setAssets] = useState<CatalogAsset[]>([]);
  const [assetSearch, setAssetSearch] = useState("");
  const wasRunning = useRef(false);

  async function refresh() {
    try {
      setList(await invoke<WorkflowView[]>("workflow_list"));
    } catch (reason) {
      setError(String(reason));
    }
  }

  useEffect(() => {
    if (visible) void refresh();
  }, [visible]);

  useEffect(() => {
    if (!visible || !runOpen) return;
    let live = true;
    const load = () => {
      void invoke<Batch>("workflow_batch_state").then(state => {
        if (!live) return;
        const previous = wasRunning.current;
        setRun(state);
        wasRunning.current = state.running;
        if (previous && !state.running) void refresh();
      }).catch(() => {});
    };
    load();
    const timer = window.setInterval(load, 400);
    return () => { live = false; window.clearInterval(timer); };
  }, [visible, runOpen]);

  function fail(reason: unknown) {
    setError(reason instanceof Error ? reason.message : String(reason));
  }

  function succeed(text: string) {
    setError("");
    setNotice(text);
  }

  async function runOnFiles(workflowId: string) {
    setError("");
    try {
      const state = await invoke<Batch>("workflow_batch_open", { id: workflowId });
      setRun(state);
      wasRunning.current = state.running;
      setRunOpen(true);
      setNotice("");
    } catch (reason) { fail(reason); }
  }

  async function addFiles() {
    try {
      const picked = await open({ multiple: true, title: "Add clips to the batch", filters: videoFilters });
      if (!picked) return;
      const paths = Array.isArray(picked) ? picked : [picked];
      setRun(await invoke<Batch>("workflow_batch_add_files", { paths }));
    } catch (reason) { fail(reason); }
  }

  async function addFolder() {
    try {
      const picked = await open({ directory: true, multiple: false, title: "Add videos from a folder" });
      if (!picked || Array.isArray(picked)) return;
      setRun(await invoke<Batch>("workflow_batch_add_folder", { folder: picked }));
    } catch (reason) { fail(reason); }
  }

  async function chooseOutput() {
    try {
      const picked = await open({ directory: true, multiple: false, title: "Choose the output folder" });
      if (!picked || Array.isArray(picked)) return;
      setRun(await invoke<Batch>("workflow_batch_set_output", { folder: picked }));
    } catch (reason) { fail(reason); }
  }

  async function pickMedia(slot: BatchSlot) {
    try {
      const picked = await open({
        multiple: false,
        title: slot.label,
        filters: slot.accepts === "image" ? imageFilters : audioFilters,
      });
      if (!picked || Array.isArray(picked)) return;
      setRun(await invoke<Batch>("workflow_batch_pick_media", { slot: slot.key, path: picked }));
    } catch (reason) { fail(reason); }
  }

  async function relinkSource() {
    try {
      const picked = await open({ multiple: false, title: "Relink saved source clip", filters: videoFilters });
      if (!picked || Array.isArray(picked)) return;
      setRun(await invoke<Batch>("workflow_batch_relink_source", { path: picked }));
    } catch (reason) { fail(reason); }
  }

  async function clearMedia(slot: BatchSlot) {
    try { setRun(await invoke<Batch>("workflow_batch_clear_media", { slot: slot.key })); }
    catch (reason) { fail(reason); }
  }

  async function openAssetPicker() {
    setError("");
    try {
      const catalog = await invoke<Catalog>("asset_library_catalog");
      setAssets(catalog.assets.filter(asset => asset.kind === "video"));
      setAssetSearch("");
      setAssetPicker(true);
    } catch (reason) { fail(reason); }
  }

  async function addLibraryAsset(asset: CatalogAsset) {
    try {
      setRun(await invoke<Batch>("workflow_batch_add_assets", { ids: [asset.id] }));
      setNotice("Added " + asset.title + " from the Asset Library.");
    } catch (reason) { fail(reason); }
  }

  async function startBatch() {
    setError("");
    try {
      const state = await invoke<Batch>("workflow_batch_start");
      setRun(state);
      wasRunning.current = state.running;
    } catch (reason) { fail(reason); }
  }

  async function duplicate(workflowId: string) {
    setBusy(true);
    try {
      await invoke<WorkflowView>("workflow_duplicate", { id: workflowId });
      succeed("Workflow duplicated.");
      await refresh();
    } catch (reason) { fail(reason); } finally { setBusy(false); }
  }

  async function submitRename(event: FormEvent) {
    event.preventDefault();
    if (!renamingId) return;
    setBusy(true);
    try {
      await invoke<WorkflowView>("workflow_rename", { id: renamingId, name: renameValue });
      setRenamingId(null);
      succeed("Workflow renamed.");
      await refresh();
    } catch (reason) { fail(reason); } finally { setBusy(false); }
  }

  async function remove(workflowId: string) {
    setBusy(true);
    try {
      await invoke("workflow_delete", { id: workflowId });
      setDeletingId(null);
      succeed("Workflow deleted.");
      await refresh();
    } catch (reason) { fail(reason); } finally { setBusy(false); }
  }

  async function submitEdit(event: FormEvent) {
    event.preventDefault();
    if (!edit || !editingId) return;
    const numberOrNull = (value: string) => value.trim() === "" ? null : Number(value);
    const payload = {
      name: edit.name,
      description: edit.description,
      trimStartMs: Number(edit.trimStartMs),
      trimEndMs: Number(edit.trimEndMs),
      splitsMs: edit.splitsMs.split(",").map(part => part.trim()).filter(Boolean).map(Number),
      exportPreset: edit.exportPreset,
      smartReframe: edit.smartReframe,
      titleText: edit.titleText.trim() === "" ? null : edit.titleText,
      captionStyle: edit.captionStyle || null,
      musicGain: numberOrNull(edit.musicGain),
      musicFadeInMs: numberOrNull(edit.musicFadeInMs),
      musicFadeOutMs: numberOrNull(edit.musicFadeOutMs),
      logoSize: numberOrNull(edit.logoSize),
      logoOpacity: numberOrNull(edit.logoOpacity),
      overlayOpacity: numberOrNull(edit.overlayOpacity),
    };
    if (!Number.isFinite(payload.trimStartMs) || !Number.isFinite(payload.trimEndMs) || payload.splitsMs.some(value => !Number.isFinite(value))) {
      setError("Trim and split values must be numbers in milliseconds.");
      return;
    }
    setBusy(true);
    try {
      await invoke<WorkflowView>("workflow_update", { id: editingId, edit: payload });
      setEditingId(null);
      setEdit(null);
      succeed("Workflow updated.");
      await refresh();
    } catch (reason) { fail(reason); } finally { setBusy(false); }
  }

  const missingSlots = run ? run.slots.filter(slot => !slot.pickedName || slot.missing).map(slot => slot.label) : [];
  const canStart = Boolean(run && !run.running && run.items.length > 0 && run.outputFolder && missingSlots.length === 0);
  const activeCount = run ? run.items.filter(item => ["queued", "running", "paused"].includes(item.state)).length : 0;

  if (runOpen && run) {
    return <section className="shell-page workflows-page" aria-labelledby="workflows-heading" hidden={!visible}>
      <div className="workflows-head">
        <div>
          <h1 id="workflows-heading" tabIndex={-1}>Workflows · Run on files</h1>
          <p className="studio-source">{run.workflowName}</p>
        </div>
        <div className="studio-actions">
          <button type="button" className="secondary" onClick={() => { setRunOpen(false); setAssetPicker(false); void refresh(); }}>Back to workflows</button>
        </div>
      </div>
      {error && <p className="message error" role="alert">{error}</p>}
      {notice && <p className="message notice" role="status">{notice}</p>}
      <div className="panel workflows-run-panel">
        <h2>Saved effects</h2>
        <ul className="workflow-summary">{run.workflowSummary.map(line => <li key={line}>{line}</li>)}</ul>
        <p className="muted">This workflow keeps its settings and saved media files. The list below shows what was saved from the Studio project.</p>
        {run.savedMedia.length > 0 && <div className="workflow-saved-media"><strong>Saved media</strong><ul>{run.savedMedia.map(line => <li key={line}>{line}</li>)}</ul></div>}
        {run.savedMedia.length === 0 && <p className="muted">No media files were saved in this workflow. This is an older workflow or one saved without attached files; pick the media below once to relink.</p>}
        {run.notSaved.length > 0 && <div className="workflow-saved-media" role="status"><strong>Could not be saved</strong><ul>{run.notSaved.map(line => <li key={line}>{line}</li>)}</ul></div>}
      </div>
      <div className="panel workflows-run-panel">
        <h2>Clips</h2>
        <div className="studio-actions">
          <button type="button" className="secondary" disabled={run.running} onClick={() => void addFiles()}>Add files</button>
          <button type="button" className="secondary" disabled={run.running} onClick={() => void addFolder()}>Add folder</button>
          <button type="button" className="secondary" disabled={run.running} onClick={() => void openAssetPicker()}>Add from Asset Library</button>
        </div>
        {assetPicker && <div className="workflow-asset-picker panel">
          <strong>Video assets in the Asset Library</strong>
          <label>Search <input value={assetSearch} onChange={event => setAssetSearch(event.target.value)} placeholder="Filter by title" /></label>
          <div className="workflow-asset-list">
            {assets.filter(asset => asset.title.toLowerCase().includes(assetSearch.toLowerCase())).slice(0, 40).map(asset =>
              <div key={asset.id} className="workflow-asset-item">
                <span>{asset.title}</span>
                <button type="button" className="secondary" disabled={run.running} onClick={() => void addLibraryAsset(asset)}>Add</button>
              </div>)}
            {assets.length === 0 && <p className="muted">No video assets are in the Asset Library yet.</p>}
          </div>
          <button type="button" className="secondary" onClick={() => setAssetPicker(false)}>Close asset picker</button>
        </div>}
        <div className="workflows-folder-row">
          <div><strong>Output folder</strong><span title={run.outputFolder ?? ""}>{run.outputFolder || "No output folder picked yet."}</span></div>
          <button type="button" className="secondary" disabled={run.running} onClick={() => void chooseOutput()}>Choose output folder</button>
        </div>
        {run.sourceMissingLine && <div role="alert" className="message error"><p>{run.sourceMissingLine}</p><button type="button" className="secondary" disabled={run.running} onClick={() => void relinkSource()}>Relink source clip</button></div>}
        <p className="muted">Each finished file is written as “workflow name - source name.mp4”. If that name exists, a number is added; nothing is overwritten.</p>
      </div>
      <div className="panel workflows-run-panel">
        <h2>Media for this run</h2>
        <p className="muted">Saved media from your Studio project is filled in here. Pick a file only when you want to change or relink it.</p>
        {run.slots.length === 0 && <p className="muted">This workflow has no cards, logo, overlay or audio slots.</p>}
        <div className="workflow-slots">
          {run.slots.map(slot => <div key={slot.key} className="workflow-slot" data-testid={"workflow-slot-" + slot.key}>
            <div><strong>{slot.label}</strong><span title={slot.path ?? ""}>{slot.missing ? "Missing: " + slot.path : slot.pickedName || "Not picked"}</span>
              {slot.missingLine && <span role="alert">{slot.missingLine}</span>}</div>
            <div className="studio-actions">
              <button type="button" className="secondary" disabled={run.running} onClick={() => void pickMedia(slot)}>{slot.missing ? "Relink" : slot.pickedName ? "Change" : "Pick"}</button>
              {slot.pickedName && <button type="button" className="secondary" disabled={run.running} onClick={() => void clearMedia(slot)}>Clear</button>}
            </div>
          </div>)}
        </div>
      </div>
      <div className="panel workflows-run-panel">
        <h2>Queue</h2>
        <div className="studio-actions">
          {canStart && <button type="button" className="primary" data-testid="workflow-start" onClick={() => void startBatch()}>Start batch</button>}
          {run.running && !run.paused && <button type="button" className="secondary" data-testid="workflow-pause" onClick={() => void invoke<Batch>("workflow_batch_pause").then(setRun).catch(fail)}>Pause</button>}
          {run.running && run.paused && <button type="button" className="primary" data-testid="workflow-resume" onClick={() => void invoke<Batch>("workflow_batch_resume").then(setRun).catch(fail)}>Resume</button>}
          {run.running && activeCount > 0 && <button type="button" className="secondary" data-testid="workflow-cancel-rest" onClick={() => void invoke<Batch>("workflow_batch_cancel_rest").then(setRun).catch(fail)}>Cancel rest</button>}
          <span className="workflow-status" data-testid="workflow-status">Status: {run.status} · {clock(run.elapsedMs)} elapsed</span>
        </div>
        {!run.running && run.items.length > 0 && !canStart && <p className="muted" role="status">
          {missingSlots.length > 0 ? "Pick or relink the required media before starting: " + missingSlots.join(", ") + "." : !run.outputFolder ? "Choose an output folder before starting." : "The batch is ready when the items and media are set."}
        </p>}
        {run.running && run.paused && <p className="message notice" role="status">Paused. The current file is held at its stage and the next file will not start until you choose Resume.</p>}
        <p className="workflow-estimate" data-testid="workflow-estimate" role="status">{run.estimate.note}</p>
        {run.items.length === 0
          ? <p className="muted">No clips added yet. Use Add files, Add folder, or Add from Asset Library.</p>
          : <div className="workflow-table-wrap"><table className="workflow-table" aria-label="Batch queue">
            <thead><tr><th>Clip</th><th>Stage</th><th>Percent</th><th>Time so far</th><th>Result</th><th>Action</th></tr></thead>
            <tbody>
              {run.items.map(item => <tr key={item.id} data-testid={"workflow-item-" + item.id} data-state={item.state}>
                <td>{item.name}</td>
                <td>{item.stage}</td>
                <td>{item.percent}%</td>
                <td>{clock(item.timeMs)}</td>
                <td className={item.state === "failed" ? "workflow-failed" : ""}>{item.result || (item.state === "queued" ? "Waiting" : "")}</td>
                <td>
                  {["queued", "running", "paused"].includes(item.state) && <button type="button" className="secondary"
                    onClick={() => void invoke<Batch>("workflow_batch_cancel_item", { id: item.id }).then(setRun).catch(fail)}>Cancel</button>}
                  {!run.running && item.state === "queued" && <button type="button" className="secondary" onClick={() => void invoke<Batch>("workflow_batch_remove_item", { id: item.id }).then(setRun).catch(fail)}>Remove</button>}
                </td>
              </tr>)}
            </tbody>
          </table></div>}
      </div>
    </section>;
  }

  return <section className="shell-page workflows-page" aria-labelledby="workflows-heading" hidden={!visible}>
    <div className="workflows-head">
      <div>
        <h1 id="workflows-heading" tabIndex={-1}>Workflows</h1>
        <p className="muted">Saved Studio effect stacks. A workflow holds settings only, never media. Pick one and run it on many clips.</p>
      </div>
      <div className="studio-actions">
        <button type="button" className="secondary" onClick={() => onNavigate("Studio")}>Open Studio</button>
        <button type="button" className="secondary" onClick={() => onNavigate("Asset Library")}>Open Asset Library</button>
      </div>
    </div>
    {error && <p className="message error" role="alert">{error}</p>}
    {notice && <p className="message notice" role="status">{notice}</p>}
    {list.length === 0
      ? <div className="panel workflows-empty">
        <h2>No saved workflows yet</h2>
        <p>Open a Studio project with the stack you want, choose <strong>Save as workflow</strong> in the Studio project commands, then come back here to run it on files.</p>
        <button type="button" className="primary" onClick={() => onNavigate("Studio")}>Go to Studio</button>
      </div>
      : <div className="workflow-list">
        {list.map(({ workflow, summary, savedMedia, notSaved }) => <article key={workflow.id} className="panel workflow-card" data-testid={"workflow-row-" + workflow.id}>
          <div className="workflow-card-head">
            <div>
              <h2>{workflow.name}</h2>
              {workflow.description && <p className="muted">{workflow.description}</p>}
            </div>
            <div className="studio-actions workflow-row-actions" role="group" aria-label={"Actions for " + workflow.name}>
              <button type="button" className="primary" data-testid={"workflow-run-" + workflow.id} onClick={() => void runOnFiles(workflow.id)}>Run on files</button>
              <button type="button" className="secondary" onClick={() => {
                setEditingId(editingId === workflow.id ? null : workflow.id);
                setEdit(editFrom(workflow));
                setRenamingId(null); setDeletingId(null); setError("");
              }}>Edit</button>
              <button type="button" className="secondary" disabled={busy} onClick={() => void duplicate(workflow.id)}>Duplicate</button>
              <button type="button" className="secondary" onClick={() => {
                setRenamingId(workflow.id); setRenameValue(workflow.name);
                setEditingId(null); setDeletingId(null); setError("");
              }}>Rename</button>
              <button type="button" className="secondary" onClick={() => {
                setDeletingId(workflow.id); setEditingId(null); setRenamingId(null); setError("");
              }}>Delete</button>
            </div>
          </div>
          <ul className="workflow-summary">{summary.map(line => <li key={line}>{line}</li>)}</ul>
          <p className="workflow-meta">Last used: <strong>{workflow.lastUsed ? new Date(workflow.lastUsed).toLocaleString() : "Never"}</strong> · Clips run: <strong>{workflow.runCount}</strong></p>
          {savedMedia.length > 0 && <div className="workflow-saved-media"><strong>Saved media</strong><ul>{savedMedia.map(line => <li key={line}>{line}</li>)}</ul></div>}
          {savedMedia.length === 0 && <p className="muted">No media files saved in this older workflow. Pick them once on the Run on files page.</p>}
          {notSaved.length > 0 && <div className="workflow-saved-media"><strong>Could not be saved</strong><ul>{notSaved.map(line => <li key={line}>{line}</li>)}</ul></div>}
          {renamingId === workflow.id && <form className="workflow-inline-form" onSubmit={submitRename}>
            <label>Workflow name <input value={renameValue} maxLength={80} autoFocus onChange={event => setRenameValue(event.target.value)} /></label>
            <div className="studio-actions">
              <button type="submit" className="primary" disabled={busy || !renameValue.trim()}>Save name</button>
              <button type="button" className="secondary" onClick={() => setRenamingId(null)}>Cancel rename</button>
            </div>
          </form>}
          {deletingId === workflow.id && <div className="workflow-inline-form" role="alertdialog" aria-label={"Delete " + workflow.name}>
            <p><strong>Delete “{workflow.name}”?</strong> Finished output files and the Asset Library copies stay. This only removes the saved workflow.</p>
            <div className="studio-actions">
              <button type="button" className="primary" disabled={busy} onClick={() => void remove(workflow.id)}>Delete workflow</button>
              <button type="button" className="secondary" onClick={() => setDeletingId(null)}>Cancel delete</button>
            </div>
          </div>}
          {editingId === workflow.id && edit && <form className="workflow-edit-form" onSubmit={submitEdit}>
            <h3>Edit workflow settings</h3>
            <div className="workflow-edit-grid">
              <label>Name <input value={edit.name} maxLength={80} onChange={event => setEdit({ ...edit, name: event.target.value })} /></label>
              <label>Description <input value={edit.description} maxLength={300} onChange={event => setEdit({ ...edit, description: event.target.value })} /></label>
              <label>Trim start (ms) <input type="number" min="0" value={edit.trimStartMs} onChange={event => setEdit({ ...edit, trimStartMs: event.target.value })} /></label>
              <label>Trim end (ms) <input type="number" min="0" value={edit.trimEndMs} onChange={event => setEdit({ ...edit, trimEndMs: event.target.value })} /></label>
              <label>Split points (ms, comma separated) <input value={edit.splitsMs} onChange={event => setEdit({ ...edit, splitsMs: event.target.value })} /></label>
              <label>Export preset <select value={edit.exportPreset} onChange={event => setEdit({ ...edit, exportPreset: event.target.value })}>
                <option value="h264Mp4">H.264 MP4 (source size)</option>
                <option value="widescreen">Widescreen 1920×1080</option>
                <option value="vertical">Vertical 1080×1920</option>
                <option value="portrait">Portrait 1080×1350</option>
                <option value="square">Square 1080×1080</option>
              </select></label>
              <label className="settings-checkbox"><input type="checkbox" checked={edit.smartReframe} onChange={event => setEdit({ ...edit, smartReframe: event.target.checked })} /> Smart reframe</label>
              {workflow.title && <label>Title text <input value={edit.titleText} maxLength={120} onChange={event => setEdit({ ...edit, titleText: event.target.value })} /></label>}
              {workflow.captions && <label>Caption style <select value={edit.captionStyle} onChange={event => setEdit({ ...edit, captionStyle: event.target.value })}>
                <option value="standard">Standard</option>
                <option value="highContrast">High contrast</option>
                <option value="top">Top aligned</option>
              </select></label>}
              {workflow.audio?.clips.some(clip => clip.track === "music") && <>
                <label>Music gain (%) <input type="number" min="0" max="100" value={edit.musicGain} onChange={event => setEdit({ ...edit, musicGain: event.target.value })} /></label>
                <label>Music fade in (ms) <input type="number" min="0" value={edit.musicFadeInMs} onChange={event => setEdit({ ...edit, musicFadeInMs: event.target.value })} /></label>
                <label>Music fade out (ms) <input type="number" min="0" value={edit.musicFadeOutMs} onChange={event => setEdit({ ...edit, musicFadeOutMs: event.target.value })} /></label>
              </>}
              {workflow.logo && <>
                <label>Logo size (%) <input type="number" min="5" max="40" value={edit.logoSize} onChange={event => setEdit({ ...edit, logoSize: event.target.value })} /></label>
                <label>Logo opacity (%) <input type="number" min="0" max="100" value={edit.logoOpacity} onChange={event => setEdit({ ...edit, logoOpacity: event.target.value })} /></label>
              </>}
              {workflow.overlays.length > 0 && <label>Overlay opacity (%) <input type="number" min="0" max="100" value={edit.overlayOpacity} onChange={event => setEdit({ ...edit, overlayOpacity: event.target.value })} /></label>}
            </div>
            <p className="muted">Saved media files stay with the workflow. Changing the trim or split points updates what the workflow cuts from every new clip.</p>
            <div className="studio-actions">
              <button type="submit" className="primary" disabled={busy}>Save workflow</button>
              <button type="button" className="secondary" onClick={() => { setEditingId(null); setEdit(null); }}>Cancel edit</button>
            </div>
          </form>}
        </article>)}
      </div>}
  </section>;
}
