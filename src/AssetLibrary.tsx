import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useState } from "react";

type Category = { id: string; label: string; description: string };
type Asset = {
  id: string; title: string; category: string; kind: string; file?: string | null;
  mime?: string | null; width?: number | null; height?: number | null; durationMs?: number | null;
  channels?: number | null; bytes: number; sha256: string; tags: string[]; description: string;
  toolTarget?: string | null; license: string; source: string; previewUrl?: string | null;
};
type Catalog = {
  name: string; version: string; license: { name: string; summary: string };
  categories: Category[]; counts: Record<string, number>; total: number; assets: Asset[];
};
type SavedAsset = { id: string; title: string; path: string; bytes: number; verified: boolean };

type Props = { visible: boolean; onOpenTool: (target: string) => void };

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

export function AssetLibrary({ visible, onOpenTool }: Props) {
  const [catalog, setCatalog] = useState<Catalog | null>(null);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [category, setCategory] = useState("all");
  const [search, setSearch] = useState("");
  const [busyId, setBusyId] = useState("");
  const [saved, setSaved] = useState<Record<string, string>>({});

  useEffect(() => {
    if (!visible) return;
    let live = true;
    setError("");
    void invoke<Catalog>("asset_library_catalog").then(value => {
      if (live) setCatalog(value);
    }).catch(reason => {
      if (live) setError(String(reason));
    });
    return () => { live = false; };
  }, [visible]);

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

  async function saveAsset(asset: Asset) {
    if (busyId) return;
    setBusyId(asset.id);
    setError("");
    setNotice("");
    try {
      const result = await invoke<SavedAsset>("asset_library_copy", { id: asset.id });
      if (!result.verified) throw new Error("The saved copy did not pass verification.");
      setSaved(current => ({ ...current, [asset.id]: result.path }));
      setNotice("Saved " + result.title + " to " + result.path + ".");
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

  return <section className="shell-page asset-library-page" aria-labelledby="asset-library-heading" hidden={!visible}>
    <div className="page-heading">
      <div>
        <h1 id="asset-library-heading" tabIndex={-1}>Asset Library</h1>
        <p className="muted">Real bundled images, sounds and video clips for your edits. Preview any item, then save a verified copy to <code>Downloads/XEN Assets</code> for Studio, Post or any other editor.</p>
      </div>
      {catalog && <div className="asset-library-summary" role="status">
        <strong>{catalog.total}</strong>
        <span>items · {catalog.license.name}</span>
      </div>}
    </div>

    {error && <p className="message error" role="alert">{error}</p>}
    {notice && <p className="message notice" role="status">{notice}</p>}

    {!catalog && !error && <p role="status">Loading the asset library…</p>}
    {catalog && <>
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
                  <button type="button" className="primary" disabled={busyId !== "" || !asset.previewUrl}
                    onClick={() => void saveAsset(asset)}>
                    {busyId === asset.id ? "Saving…" : saved[asset.id] ? "Save another copy" : "Save a copy"}
                  </button>
                  {saved[asset.id] && <button type="button" className="secondary" onClick={() => void revealAsset(asset)}>Show file</button>}
                </div>}
              {saved[asset.id] && <p className="asset-saved-path" title={saved[asset.id]}><code>{saved[asset.id]}</code></p>}
            </div>
          </article>)}
        </div>}
      {catalog.license.name && <p className="muted asset-footnote">License: {catalog.license.name}. {catalog.license.summary} Source: original XEN procedural assets. No third-party media files are bundled.</p>}
    </>}
  </section>;
}
