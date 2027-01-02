import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useState } from "react";
import { OutsideMedia } from "./OutsideMedia";

type Category = { id: string; label: string; description: string };
type Asset = {
  id: string; title: string; category: string; kind: string; file?: string | null;
  mime?: string | null; width?: number | null; height?: number | null; durationMs?: number | null;
  channels?: number | null; bytes: number; sha256: string; tags: string[]; description: string;
  toolTarget?: string | null; license: string; source: string; previewUrl?: string | null;
  provider?: string; author?: string; licenseUrl?: string; sourceUrl?: string;
  licenseNote?: string; attribution?: string; external?: boolean; providerId?: string; fetchedAt?: number;
};
type Catalog = {
  name: string; version: string; license: { name: string; summary: string };
  categories: Category[]; counts: Record<string, number>; total: number; assets: Asset[];
};
type ProjectRef = { id: string; name: string; role: string };
type ProjectState = {
  schemaVersion: number; name: string;
  clips: Array<{ id: string; name: string; durationUs: number }>;
  music: Array<{ id: string; name: string; track: string; at: number; end: number }>;
  logo: ProjectRef | null;
  overlays: ProjectRef[];
  captions: { count: number; title?: string | null };
  transcript: { segments: number; text: string };
  outputs: Array<{ action: string; title: string; path: string; at: number }>;
  updatedAt: number;
};
type ActionPreview = {
  previewId: string; action: string; title: string; summary: string; inputs: string[];
  outputFolder: string; outputs: string[]; outputCount: number; filesNote: string; estimate: string;
  undoable: boolean; undoNote: string; warning: string; projectState: ProjectState;
};
type ActionConfirmResult = {
  jobId: string; action: string; title: string; summary: string; outputs: string[];
  undoable: boolean; projectState: ProjectState;
};
type Props = { visible: boolean; onOpenTool: (target: string) => void; openSource?: { tab: string; key: number } | null };

function sizeText(bytes: number) {
  if (bytes >= 1024 ** 2) return (bytes / 1024 ** 2).toFixed(1) + " MB";
  if (bytes >= 1024) return Math.round(bytes / 1024) + " KB";
  return bytes + " B";
}
function durationText(ms: number | null | undefined) {
  if (!ms) return "";
  const seconds = Math.round(ms / 1000);
  return seconds >= 60 ? Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0") : seconds + "s";
}
function kindActions(asset: Asset): Array<{ id: string; label: string; primary?: boolean }> {
  if (asset.kind === "audio") return [
    { id: "asset_send_music", label: "Use as music", primary: true },
    { id: "asset_send_sfx", label: "Use as SFX" },
  ];
  if (asset.kind === "image") return [
    { id: "asset_send_logo", label: "Use as logo", primary: true },
    { id: "asset_send_overlay", label: "Use as overlay" },
    { id: "asset_send_title_background", label: "Use as title background" },
  ];
  if (asset.kind === "video") return [
    { id: "asset_send_background", label: "Use as background", primary: true },
    { id: "asset_send_clip", label: "Add as clip" },
  ];
  return [];
}

const SOURCE_TABS = [{ id: "library", label: "Library" }, { id: "pixabay", label: "Pixabay" }, { id: "pexels", label: "Pexels" }, { id: "giphy", label: "Giphy" }, { id: "freesound", label: "Freesound" }, { id: "openverse", label: "Openverse" }, { id: "wikimedia", label: "Wikimedia" }];

export function AssetLibrary({ visible, onOpenTool, openSource }: Props) {
  const [catalog, setCatalog] = useState<Catalog | null>(null);
  const [sourceTab, setSourceTab] = useState("library");
  useEffect(() => {
    if (openSource?.tab && SOURCE_TABS.some(tab => tab.id === openSource.tab)) setSourceTab(openSource.tab);
  }, [openSource]);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [category, setCategory] = useState("all");
  const [search, setSearch] = useState("");
  const [busyId, setBusyId] = useState("");
  const [saved, setSaved] = useState<Record<string, string>>({});
  const [projectState, setProjectState] = useState<ProjectState | null>(null);
  const [pending, setPending] = useState<ActionPreview | null>(null);
  const [previewAsset, setPreviewAsset] = useState<Asset | null>(null);
  const [lastJob, setLastJob] = useState("");
  const [undoBusy, setUndoBusy] = useState(false);

  async function reloadCatalog() {
    try {
      const value = await invoke<Catalog>("asset_library_catalog");
      setCatalog(value);
    } catch (reason) {
      setError(String(reason));
    }
  }

  useEffect(() => {
    if (!visible) return;
    let live = true;
    setError("");
    invoke<Catalog>("asset_library_catalog").then(value => {
      if (live) setCatalog(value);
    }).catch(reason => {
      if (live) setError(String(reason));
    });
    invoke<ProjectState>("project_state_get").then(value => {
      if (live) setProjectState(value);
    }).catch(() => {});
    return () => { live = false; };
  }, [visible]);

  async function undoLast() {
    if (!lastJob || undoBusy) return;
    setUndoBusy(true);
    setError("");
    try {
      await invoke("assistant_undo_job", { jobId: lastJob });
      setNotice("Last action undone.");
      setLastJob("");
      setSaved({});
      await reloadCatalog();
      try {
        const state = await invoke<ProjectState>("project_state_get");
        setProjectState(state);
      } catch { /* project state reload is optional */ }
    } catch (reason) {
      setError(String(reason));
    } finally {
      setUndoBusy(false);
    }
  }

  const filtered = useMemo(() => {
    if (!catalog) return [];
    const needle = search.trim().toLowerCase();
    return catalog.assets.filter(asset => {
      if (category !== "all" && asset.category !== category) return false;
      if (!needle) return true;
      return asset.title.toLowerCase().includes(needle)
        || asset.id.includes(needle)
        || asset.tags.some(tag => tag.toLowerCase().includes(needle))
        || asset.description.toLowerCase().includes(needle)
        || asset.category.includes(needle);
    });
  }, [catalog, category, search]);

  const activeCategory = catalog?.categories.find(item => item.id === category);
  const categoryLabel = (id: string) => catalog?.categories.find(item => item.id === id)?.label ?? id;

  async function startAction(asset: Asset, actionId: string) {
    if (busyId) return;
    setBusyId(asset.id);
    setError("");
    setNotice("");
    setLastJob("");
    try {
      const result = await invoke<ActionPreview>("action_preview", { actionId, assetId: asset.id, libraryId: null, platform: null, title: null, description: null, tags: null });
      setPending(result);
      if (result.projectState) setProjectState(result.projectState);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusyId("");
    }
  }

  async function confirmAction() {
    if (!pending || busyId) return;
    setBusyId("confirm");
    setError("");
    try {
      const result = await invoke<ActionConfirmResult>("action_confirm", { previewId: pending.previewId });
      setProjectState(result.projectState);
      setNotice(result.summary);
      setLastJob(result.jobId);
      if (result.action === "asset_save_copy" && result.outputs[0]) {
        const assetId = pending.inputs[1];
        if (assetId) setSaved(current => ({ ...current, [assetId]: result.outputs[0] }));
      }
      setPending(null);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusyId("");
    }
  }

  async function revealAsset(asset: Asset) {
    const path = saved[asset.id];
    if (!path) return;
    setError("");
    try {
      await invoke("asset_library_reveal", { path });
    } catch (reason) {
      setError(String(reason));
    }
  }

  const mediaAssets = catalog ? catalog.assets.filter(asset => asset.kind !== "tool").length : 0;
  const toolAssets = catalog ? catalog.assets.filter(asset => asset.kind === "tool").length : 0;

  return <section className="shell-page asset-library-page" aria-labelledby="asset-library-heading" hidden={!visible}>
    <div className="page-heading">
      <div>
        <h1 id="asset-library-heading" tabIndex={-1}>Asset Library</h1>
        <p className="muted">Real bundled images, sounds and video clips for your edits. Preview any item, add it to the shared Studio project, send it to Studio, or save a verified copy to <code>Downloads/XEN Assets</code>.</p>
      </div>
      {catalog && <div className="asset-library-summary" role="status">
        <strong>{catalog.total}</strong>
        <span>items · {catalog.license.name}</span>
      </div>}
    </div>

    {error && <p className="message error" role="alert">{error}</p>}
    {notice && <p className="message notice" role="status">{notice} {lastJob && <span className="muted">Job logged in Assistant ({lastJob.slice(0, 8)}). <button type="button" className="secondary" disabled={undoBusy} onClick={() => void undoLast()}>{undoBusy ? "Undoing…" : "Undo last action"}</button></span>}</p>}

    <div className="asset-source-tabs" role="tablist" aria-label="Asset Library sources">
      {SOURCE_TABS.map(tab => <button key={tab.id} type="button" role="tab" data-testid={"asset-source-" + tab.id}
        aria-selected={sourceTab === tab.id} className={sourceTab === tab.id ? "asset-source-tab active" : "asset-source-tab"}
        onClick={() => setSourceTab(tab.id)}>{tab.label}</button>)}
    </div>
    {projectState && <div className="panel asset-project-state" role="status">
      <strong>Shared project: {projectState.name}</strong>
      <span>{projectState.clips.length} clip(s) · {projectState.music.length} audio · logo {projectState.logo ? projectState.logo.name : "none"} · {projectState.overlays.length} overlay(s) · {projectState.captions.count} caption(s) · transcript {projectState.transcript.segments} segment(s) · {projectState.outputs.length} output(s)</span>
      <span className="muted">{mediaAssets} media assets with use actions · {toolAssets} tools open in Studio</span>
    </div>}

    {sourceTab !== "library" && <OutsideMedia key={sourceTab} lockedProvider={sourceTab} onLibraryChanged={reloadCatalog} onDownloaded={(jobId, summary, undoable) => { setNotice(summary); setLastJob(undoable ? jobId : ""); setPending(null); }} />}
    {pending && <div className="panel asset-action-preview" role="dialog" aria-label="Action preview">
      <h2>{pending.title}</h2>
      <p>{pending.summary}</p>
      <p className="muted">Inputs: {pending.inputs.join(" · ")}. Files: {pending.filesNote} {pending.estimate}</p>
      {pending.warning && <p className="message error" role="alert">{pending.warning}</p>}
      <p className="muted">Undo: {pending.undoable ? pending.undoNote : "This action cannot be undone."}</p>
      <div className="asset-actions">
        <button type="button" className="primary" disabled={busyId !== "" || Boolean(pending.warning)} onClick={() => void confirmAction()}>
          {busyId === "confirm" ? "Working…" : "Continue"}
        </button>
        <button type="button" className="secondary" disabled={busyId === "confirm"} onClick={() => setPending(null)}>Cancel</button>
      </div>
    </div>}

    {previewAsset && <div className="panel asset-action-preview" role="dialog" aria-label="Asset preview">
      <h2>Preview: {previewAsset.title}</h2>
      {previewAsset.kind === "image" && previewAsset.previewUrl && <img className="asset-dialog-media" src={previewAsset.previewUrl} alt={previewAsset.title} />}
      {previewAsset.kind === "audio" && previewAsset.previewUrl && <audio controls autoPlay src={previewAsset.previewUrl} aria-label={"Play " + previewAsset.title} />}
      {previewAsset.kind === "video" && previewAsset.previewUrl && <video className="asset-dialog-media" controls autoPlay playsInline src={previewAsset.previewUrl} aria-label={"Play " + previewAsset.title} />}
      <p className="muted">{previewAsset.description}</p>
      <button type="button" className="secondary" onClick={() => setPreviewAsset(null)}>Close preview</button>
    </div>}

    {sourceTab === "library" && !catalog && !error && <p role="status">Loading the asset library…</p>}
    {sourceTab === "library" && catalog && <>
      <div className="asset-library-toolbar panel">
        <label className="asset-search">Search assets
          <input type="search" value={search} placeholder="Try green screen, whoosh, lower third, loop…" maxLength={100}
            onChange={event => setSearch(event.target.value)} />
        </label>
        <p className="muted asset-license">{catalog.license.summary} Every file is verified with SHA-256 when saved.</p>
      </div>

      <div className="asset-category-tabs" role="tablist" aria-label="Asset categories">
        <button type="button" role="tab" aria-selected={category === "all"} className={category === "all" ? "asset-tab active" : "asset-tab"} onClick={() => setCategory("all")}>
          All <span>{catalog.total}</span>
        </button>
        {catalog.categories.map(item => <button key={item.id} type="button" role="tab" aria-selected={category === item.id}
          className={category === item.id ? "asset-tab active" : "asset-tab"} onClick={() => setCategory(item.id)}>
          {item.label} <span>{catalog.counts[item.id] ?? 0}</span>
        </button>)}
      </div>

      <p className="muted asset-category-note">
        {activeCategory ? activeCategory.description : "All categories."} Showing {filtered.length} of {catalog.total} items.
        {search.trim() && <> Search: “{search.trim()}”.</>}
      </p>

      {filtered.length === 0
        ? <div className="empty">No assets match this search. Clear the search or choose another category.</div>
        : <div className="asset-grid">
          {filtered.map(asset => <article key={asset.id} className={"asset-card asset-" + asset.kind}>
            <div className="asset-preview">
              {asset.kind === "image" && asset.previewUrl && <img src={asset.previewUrl} alt={asset.title} loading="lazy" decoding="async" />}
              {asset.kind === "audio" && asset.previewUrl && <div className="asset-audio"><span aria-hidden="true">♫</span><audio controls preload="none" src={asset.previewUrl} aria-label={"Play " + asset.title} /></div>}
              {asset.kind === "video" && asset.previewUrl && <video controls preload="none" muted playsInline src={asset.previewUrl} aria-label={"Play " + asset.title} />}
              {asset.kind === "tool" && <div className="asset-tool-mark"><span aria-hidden="true">⚙</span><strong>Built-in tool</strong></div>}
            </div>
            <div className="asset-body">
              <div className="asset-title-row">
                <h3>{asset.title}</h3>
                <span className="asset-badge">{categoryLabel(asset.category)}</span>
              </div>
              <p>{asset.description}</p>
              {asset.external && <div className="asset-outside-meta">
                <p><strong>From {asset.provider === "wikimedia" ? "Wikimedia Commons" : asset.provider === "giphy" ? "Giphy" : asset.provider === "pexels" ? "Pexels" : asset.provider === "pixabay" ? "Pixabay" : asset.provider === "freesound" ? "Freesound" : asset.provider === "xen-workflow" ? "XEN Workflow" : "Openverse"}</strong> · By {asset.author || "Unknown"} · Licence: <strong>{asset.license || "Unknown"}</strong>{asset.license?.toLowerCase() === "unknown" ? " (not free until you check the source page)" : ""}</p>
                {asset.licenseNote && <p className="muted">{asset.licenseNote}</p>}
                <p className="asset-outside-links">
                  {asset.licenseUrl && <button type="button" className="link-button" onClick={() => void invoke("assistant_open_link", { url: asset.licenseUrl }).catch(reason => setError(String(reason)))}>Licence page</button>}
                  {asset.sourceUrl && <button type="button" className="link-button" onClick={() => void invoke("assistant_open_link", { url: asset.sourceUrl }).catch(reason => setError(String(reason)))}>Source page</button>}
                </p>
                {asset.attribution && <p className="muted">{asset.attribution}</p>}
              </div>}
              <p className="asset-meta">
                {asset.kind !== "tool" && <>
                  {asset.width && asset.height ? asset.width + " × " + asset.height + " · " : ""}
                  {asset.kind === "audio" && asset.durationMs ? durationText(asset.durationMs) + " · " : ""}
                  {asset.kind === "video" && asset.durationMs ? durationText(asset.durationMs) + " · " : ""}
                  {sizeText(asset.bytes)} · {asset.mime}
                </>}
                {asset.kind === "tool" && asset.toolTarget}
              </p>
              {asset.kind === "tool"
                ? <div className="asset-actions">
                  <button type="button" className="primary" onClick={() => onOpenTool(asset.toolTarget ?? "Studio")}>Open tool</button>
                </div>
                : <div className="asset-actions">
                  <button type="button" className="secondary" disabled={busyId !== "" || !asset.previewUrl} onClick={() => setPreviewAsset(asset)}>Preview</button>
                  <button type="button" className="secondary" disabled={busyId !== ""} onClick={() => void startAction(asset, "asset_add_to_project")}>Add to project</button>
                  {kindActions(asset).map(item => <button key={item.id} type="button" className={item.primary ? "primary" : "secondary"} disabled={busyId !== ""}
                    onClick={() => void startAction(asset, item.id)}>{item.label}</button>)}
                  <button type="button" className="secondary" disabled={busyId !== "" || !asset.previewUrl}
                    onClick={() => void startAction(asset, "asset_save_copy")}>Save a copy</button>
                  {asset.external && <button type="button" className="secondary" disabled={busyId !== "" || !asset.previewUrl}
                    onClick={() => void startAction(asset, "asset_show_in_folder")}>Show in folder</button>}
                  {saved[asset.id] && <button type="button" className="secondary" onClick={() => void revealAsset(asset)}>Show in folder</button>}
                </div>}
              {saved[asset.id] && <p className="asset-saved-path" title={saved[asset.id]}><code>{saved[asset.id]}</code></p>}
            </div>
          </article>)}
        </div>}
      {catalog.license.name && <p className="muted asset-footnote">Bundled license: {catalog.license.name}. {catalog.license.summary} Bundled assets are original XEN procedural assets. Outside media downloaded from providers keeps its own stored author, licence name, licence URL, source page URL and licence note; if a provider gives no licence, the item says Unknown and is not treated as free.</p>}
    </>}
  </section>;
}
