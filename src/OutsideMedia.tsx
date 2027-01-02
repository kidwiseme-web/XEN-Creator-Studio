import { invoke } from "@tauri-apps/api/core";
import { FormEvent, useEffect, useState } from "react";

type ProviderView = {
  id: string; name: string; needsKey: boolean; keyOptional: boolean; keySaved: boolean;
  noKeyWorks: boolean; ready: boolean; status: string; actionHint: string; signupUrl: string;
  limits: string; kinds: string[]; requestsThisSession: number;
};
type MediaView = { providers: ProviderView[]; totalRequests: number; attributionNote: string };
type ExternalResult = {
  resultId: string; provider: string; providerName: string; kind: string; title: string;
  author: string; licenseName: string; licenseUrl: string; sourceUrl: string;
  licenseNote: string; attribution: string; thumbnailUrl: string; downloadUrl: string;
  width?: number | null; height?: number | null; durationMs?: number | null;
  bytes?: number | null; mime?: string | null; description: string;
};
type ExternalPage = {
  provider: string; providerName: string; query: string; kind: string; page: number;
  pageSize: number; total?: number | null; hasNext: boolean; results: ExternalResult[];
  requestsThisSession: number; totalRequests: number; latencyMs: number; keySaved: boolean;
  noKeyWorks: boolean; attributionNote: string; giphyAttribution: boolean;
};
type DownloadResult = { jobId: string; summary: string; path: string; created: boolean; undoable: boolean; undoNote: string };
type LibraryAsset = { id: string; title: string; kind: string; external?: boolean; provider?: string; sourceUrl?: string };
type LibraryCatalog = { assets: LibraryAsset[] };
type SentAsset = { id: string; title: string; kind: string };
type ActionPreview = { previewId: string; title: string; summary: string; warning: string };
type ActionConfirmResult = { jobId: string; summary: string };

function errorText(reason: unknown) {
  if (typeof reason === "string") return reason;
  if (reason && typeof reason === "object" && "message" in reason) return String((reason as { message: unknown }).message);
  return String(reason);
}
function sizeText(bytes?: number | null) {
  if (!bytes) return "";
  if (bytes >= 1024 ** 2) return (bytes / 1024 ** 2).toFixed(1) + " MB";
  if (bytes >= 1024) return Math.round(bytes / 1024) + " KB";
  return bytes + " B";
}
function durationText(ms?: number | null) {
  if (!ms) return "";
  const seconds = Math.round(ms / 1000);
  return seconds >= 60 ? Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0") : seconds + "s";
}
const KIND_LABEL: Record<string, string> = { image: "Image", audio: "Audio", video: "Video" };

type Props = {
  onLibraryChanged: () => void | Promise<void>;
  onDownloaded: (jobId: string, summary: string, undoable: boolean) => void;
  lockedProvider?: string;
};

export function OutsideMedia({ onLibraryChanged, onDownloaded, lockedProvider }: Props) {
  const [view, setView] = useState<MediaView | null>(null);
  const [provider, setProvider] = useState(lockedProvider ?? "openverse");
  const [kind, setKind] = useState("image");
  const [query, setQuery] = useState("");
  const [page, setPage] = useState(1);
  const [data, setData] = useState<ExternalPage | null>(null);
  const [loading, setLoading] = useState(false);
  const [busyId, setBusyId] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [downloaded, setDownloaded] = useState<Record<string, boolean>>({});
  const [sent, setSent] = useState<Record<string, SentAsset>>({});
  const [previewResult, setPreviewResult] = useState<ExternalResult | null>(null);
  const [pageBusy, setPageBusy] = useState(false);

  async function refreshView() {
    try {
      const next = await invoke<MediaView>("external_media_view");
      setView(next);
      return next;
    } catch (reason) {
      setError(errorText(reason));
      return null;
    }
  }

  useEffect(() => { void refreshView(); }, []);

  useEffect(() => {
    if (lockedProvider) chooseProvider(lockedProvider);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [lockedProvider]);

  const current = view?.providers.find(item => item.id === provider) ?? null;

  function chooseProvider(nextId: string) {
    setProvider(nextId);
    setError("");
    setNotice("");
    setData(null);
    setPage(1);
    const next = view?.providers.find(item => item.id === nextId);
    if (next && next.kinds.length > 0) setKind(next.kinds[0]);
  }

  async function runSearch(targetPage: number, providerId = provider, kindValue = kind, text = query) {
    setError("");
    setNotice("");
    if (!text.trim()) {
      setError("Type search words first. Next step: enter a word like rain or sunrise.");
      return;
    }
    const active = view?.providers.find(item => item.id === providerId);
    if (active && !active.ready) {
      setError(providerKeyLine(active));
      return;
    }
    setPageBusy(true);
    try {
      const result = await invoke<ExternalPage>("external_search", { provider: providerId, query: text, kind: kindValue, page: targetPage });
      setData(result);
      setPage(targetPage);
      setKind(result.kind);
      await refreshView();
    } catch (reason) {
      setData(null);
      setError(errorText(reason));
      await refreshView();
    } finally {
      setPageBusy(false);
    }
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    if (pageBusy || busyId) return;
    if (current && !current.ready) {
      setError(providerKeyLine(current));
      return;
    }
    void runSearch(1);
  }

  function providerKeyLine(item: ProviderView) {
    const where = item.signupUrl ? " Signup: " + item.signupUrl + "." : "";
    return item.name + " needs its own API key. Next step: open the " + item.name + " API key page, get a key, then add it in Settings > Outside media." + where;
  }

  async function openSource(url: string) {
    if (!url) return;
    try {
      await invoke("assistant_open_link", { url });
    } catch (reason) {
      setError(errorText(reason));
    }
  }

  async function findLibraryAsset(result: ExternalResult): Promise<SentAsset | null> {
    try {
      const catalog = await invoke<LibraryCatalog>("asset_library_catalog");
      const match = catalog.assets.find(asset => asset.external && (
        (result.sourceUrl && asset.sourceUrl === result.sourceUrl)
        || (asset.provider === result.provider && asset.title === result.title)
      ));
      if (match) return { id: match.id, title: match.title, kind: match.kind };
    } catch { /* catalog reload below is optional */ }
    return null;
  }

  async function download(result: ExternalResult, sendToLibrary: boolean) {
    if (busyId) return;
    setBusyId(result.resultId);
    setError("");
    setNotice("");
    try {
      const saved = await invoke<DownloadResult>("external_download", { result });
      setDownloaded(map => ({ ...map, [result.resultId]: true }));
      setNotice(saved.summary);
      onDownloaded(saved.jobId, saved.summary, saved.undoable);
      await refreshView();
      await onLibraryChanged();
      if (sendToLibrary) {
        const asset = await findLibraryAsset(result);
        if (asset) {
          setSent(map => ({ ...map, [result.resultId]: asset }));
          setNotice(saved.summary + " Ready to send: choose Add to project or Send to Studio.");
        } else {
          setNotice(saved.summary + " Saved in the asset library. Open Asset Library to use it.");
        }
      }
    } catch (reason) {
      setError(errorText(reason));
      await refreshView();
    } finally {
      setBusyId("");
    }
  }

  async function runAssetAction(result: ExternalResult, actionId: string) {
    const asset = sent[result.resultId];
    if (!asset || busyId) return;
    setBusyId(result.resultId);
    setError("");
    setNotice("");
    try {
      const preview = await invoke<ActionPreview>("action_preview", {
        actionId, assetId: asset.id, libraryId: null, platform: null, title: null, description: null, tags: null,
      });
      if (preview.warning) throw new Error(preview.warning);
      const done = await invoke<ActionConfirmResult>("action_confirm", { previewId: preview.previewId });
      setNotice(done.summary);
    } catch (reason) {
      setError(errorText(reason));
    } finally {
      setBusyId("");
    }
  }

  function studioActionFor(asset: SentAsset) {
    if (asset.kind === "audio") return { id: "asset_send_music", label: "Use as music" };
    if (asset.kind === "video") return { id: "asset_send_clip", label: "Add as clip" };
    return { id: "asset_send_logo", label: "Use as logo" };
  }

  const providers = view?.providers ?? [];
  const unknownLicense = (result: ExternalResult) => result.licenseName.toLowerCase() === "unknown";

  return <div className="panel outside-media-panel">
    <div className="outside-heading">
      <div>
        <h2>{lockedProvider ? (current?.name ?? lockedProvider) : "Outside media"}</h2>
        <p className="muted">Search Pixabay, Pexels, Giphy, Freesound, Openverse and Wikimedia Commons, then download a result into the Asset Library with its author and licence. Openverse and Wikimedia Commons work with no key. Giphy items have an unknown licence and are never marked as free.</p>
      </div>
      {view && <div className="outside-session" role="status" aria-label="Session request count">
        <strong>{view.totalRequests}</strong>
        <span>provider request(s) this session</span>
      </div>}
    </div>

    <form className="outside-search" onSubmit={submit}>
      {!lockedProvider && <label>Provider
        <select value={provider} disabled={pageBusy || busyId !== ""} onChange={event => chooseProvider(event.target.value)} aria-label="Outside media provider">
          {providers.length === 0 && <option value="openverse">Openverse</option>}
          {providers.map(item => <option key={item.id} value={item.id}>{item.name}{item.ready ? "" : " (key needed)"}</option>)}
        </select>
      </label>}
      <label>Kind
        <select value={kind} disabled={pageBusy || busyId !== "" || !current} onChange={event => setKind(event.target.value)} aria-label="Media kind">
          {(current?.kinds ?? ["image"]).map(item => <option key={item} value={item}>{KIND_LABEL[item] ?? item}</option>)}
        </select>
      </label>
      <label className="outside-query">Search words
        <input type="search" value={query} maxLength={100} placeholder="rain, sunrise, city loop…" disabled={pageBusy || busyId !== ""}
          aria-label={(current?.name ?? "Outside media") + " search words"}
          onChange={event => setQuery(event.target.value)} />
      </label>
      <button type="submit" className="primary" disabled={pageBusy || busyId !== "" || !current?.ready}>
        {pageBusy ? "Searching…" : "Search " + (current?.name ?? "outside media")}
      </button>
    </form>

    {current && <div className="outside-provider-info">
      <p><strong>{current.name}:</strong> {current.status}</p>
      <p className="muted">{current.limits} Requests this session: {current.requestsThisSession}. {current.actionHint}</p>
      {!current.ready && <div className="message notice outside-key-line" role="status">
        <p>{providerKeyLine(current)}</p>
        <button type="button" className="secondary" data-testid={"outside-key-link-" + current.id}
          onClick={() => void openSource(current.signupUrl)}>{current.id === "wikimedia" ? "Open Commons API docs" : "Open " + current.name + " API key page"}</button>
      </div>}
    </div>}

    {error && <p className="message error" role="alert">{error}</p>}
    {notice && <p className="message notice" role="status">{notice}</p>}

    {data && <>
      <p className="muted outside-results-meta" role="status">
        {data.providerName} · “{data.query}” · {KIND_LABEL[data.kind] ?? data.kind} · page {data.page}
        {data.total != null ? " · about " + data.total + " result(s)" : ""} · {data.results.length} on this page · {data.latencyMs} ms · requests this session: {data.requestsThisSession} (total {data.totalRequests})
      </p>
      {data.giphyAttribution && <p className="outside-giphy">Powered by GIPHY. Giphy API results keep their licence as Unknown until you check the source page.</p>}
      {data.results.length === 0
        ? <div className="empty">No results on this page. Try different search words or choose another provider.</div>
        : <div className="outside-grid">
          {data.results.map(result => <article key={result.provider + result.resultId} className={"outside-card outside-" + result.kind} data-provider={result.provider}>
            <div className="outside-thumb">
              {result.kind === "video" && result.downloadUrl
                ? <video controls preload="metadata" src={result.downloadUrl} aria-label={"Play " + result.title} />
                : result.kind === "audio" && result.downloadUrl
                  ? <span aria-hidden="true">♫</span>
                  : result.thumbnailUrl
                    ? <img src={result.thumbnailUrl} alt={result.title} loading="lazy" decoding="async" />
                    : <span aria-hidden="true">{result.kind === "audio" ? "♫" : result.kind === "video" ? "▶" : "▣"}</span>}
            </div>
            <div className="outside-body">
              <h3 title={result.title}>{result.title}</h3>
              <p className="outside-facts">
                <span>{KIND_LABEL[result.kind] ?? result.kind}</span>
                {result.width && result.height ? <span>{result.width} × {result.height}</span> : null}
                {result.durationMs ? <span>{durationText(result.durationMs)}</span> : null}
                {result.bytes ? <span>{sizeText(result.bytes)}</span> : null}
              </p>
              <p className="outside-author">By {result.author || "Unknown"} · via {result.providerName}</p>
              <p className={unknownLicense(result) ? "outside-license unknown" : "outside-license"}>
                Licence: <strong>{result.licenseName || "Unknown"}</strong>
                {unknownLicense(result) && " — not free until you check the source page."}
              </p>
              {result.attribution && <p className="muted outside-attribution">{result.attribution}</p>}
              {result.licenseUrl && <button type="button" className="link-button" onClick={() => void openSource(result.licenseUrl)}>Open licence page</button>}
              <p className="muted outside-note">{result.licenseNote}</p>
              {result.sourceUrl && <button type="button" className="link-button" onClick={() => void openSource(result.sourceUrl)}>Open source page</button>}
              {result.kind === "audio" && result.downloadUrl && <audio controls preload="none" src={result.downloadUrl} aria-label={"Play " + result.title} />}
              <div className="asset-actions">
                <button type="button" className="secondary" disabled={busyId !== "" || pageBusy} onClick={() => setPreviewResult(result)}>
                  Preview
                </button>
                <button type="button" className="primary" disabled={busyId !== "" || pageBusy} onClick={() => void download(result, false)}>
                  {busyId === result.resultId ? "Downloading…" : downloaded[result.resultId] ? "Downloaded — Download again" : "Download"}
                </button>
                <button type="button" className="secondary" disabled={busyId !== "" || pageBusy} onClick={() => void download(result, true)}>
                  Send to library
                </button>
              </div>
              {sent[result.resultId] && <div className="outside-send-actions" data-testid={"outside-send-" + result.resultId}>
                <p className="muted">In the Asset Library: {sent[result.resultId].title}</p>
                <div className="asset-actions">
                  <button type="button" className="primary" disabled={busyId !== ""} onClick={() => void runAssetAction(result, "asset_add_to_project")}>Add to project</button>
                  <button type="button" className="secondary" disabled={busyId !== ""} onClick={() => void runAssetAction(result, studioActionFor(sent[result.resultId]).id)}>Send to Studio: {studioActionFor(sent[result.resultId]).label}</button>
                </div>
              </div>}
            </div>
          </article>)}
        </div>}
      <div className="outside-pager">
        <button type="button" className="secondary" disabled={pageBusy || busyId !== "" || data.page <= 1} onClick={() => void runSearch(data.page - 1)}>Previous page</button>
        <span>Page {data.page}</span>
        <button type="button" className="secondary" disabled={pageBusy || busyId !== "" || !data.hasNext} onClick={() => void runSearch(data.page + 1)}>Next page</button>
      </div>
    </>}
    {previewResult && <div className="panel asset-action-preview outside-preview" role="dialog" aria-label="Outside media preview">
      <h2>Preview: {previewResult.title}</h2>
      {previewResult.kind === "audio"
        ? <audio controls autoPlay src={previewResult.downloadUrl || previewResult.thumbnailUrl} aria-label={"Play " + previewResult.title} />
        : previewResult.kind === "video"
          ? <video className="asset-dialog-media" controls autoPlay playsInline src={previewResult.downloadUrl || previewResult.thumbnailUrl} aria-label={"Play " + previewResult.title} />
          : <img className="asset-dialog-media" src={previewResult.downloadUrl || previewResult.thumbnailUrl} alt={previewResult.title} />}
      <p className="muted">{previewResult.description || previewResult.licenseNote}</p>
      <button type="button" className="secondary" onClick={() => setPreviewResult(null)}>Close preview</button>
    </div>}
    {view && <p className="muted outside-attribution-note">{view.attributionNote}</p>}
  </div>;
}
