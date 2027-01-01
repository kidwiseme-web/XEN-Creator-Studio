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
};

export function OutsideMedia({ onLibraryChanged, onDownloaded }: Props) {
  const [view, setView] = useState<MediaView | null>(null);
  const [provider, setProvider] = useState("openverse");
  const [kind, setKind] = useState("image");
  const [query, setQuery] = useState("");
  const [page, setPage] = useState(1);
  const [data, setData] = useState<ExternalPage | null>(null);
  const [loading, setLoading] = useState(false);
  const [busyId, setBusyId] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [downloaded, setDownloaded] = useState<Record<string, boolean>>({});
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
    if (pageBusy || !current?.ready) return;
    void runSearch(1);
  }

  async function download(result: ExternalResult) {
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
    } catch (reason) {
      setError(errorText(reason));
      await refreshView();
    } finally {
      setBusyId("");
    }
  }

  async function openSource(url: string) {
    if (!url) return;
    try {
      await invoke("assistant_open_link", { url });
    } catch (reason) {
      setError(errorText(reason));
    }
  }

  const providers = view?.providers ?? [];
  const unknownLicense = (result: ExternalResult) => result.licenseName.toLowerCase() === "unknown";

  return <div className="panel outside-media-panel">
    <div className="outside-heading">
      <div>
        <h2>Outside media</h2>
        <p className="muted">Search Pixabay, Pexels, Giphy, Freesound, Openverse and Wikimedia Commons, then download a result into this Asset Library with its author and licence. Openverse and Wikimedia Commons work with no key. Giphy items have an unknown licence and are never marked as free.</p>
      </div>
      {view && <div className="outside-session" role="status" aria-label="Session request count">
        <strong>{view.totalRequests}</strong>
        <span>provider request(s) this session</span>
      </div>}
    </div>

    <form className="outside-search" onSubmit={submit}>
      <label>Provider
        <select value={provider} disabled={pageBusy || busyId !== ""} onChange={event => chooseProvider(event.target.value)} aria-label="Outside media provider">
          {providers.length === 0 && <option value="openverse">Openverse</option>}
          {providers.map(item => <option key={item.id} value={item.id}>{item.name}{item.ready ? "" : " (key needed)"}</option>)}
        </select>
      </label>
      <label>Kind
        <select value={kind} disabled={pageBusy || busyId !== "" || !current} onChange={event => setKind(event.target.value)} aria-label="Media kind">
          {(current?.kinds ?? ["image"]).map(item => <option key={item} value={item}>{KIND_LABEL[item] ?? item}</option>)}
        </select>
      </label>
      <label className="outside-query">Search words
        <input type="search" value={query} maxLength={100} placeholder="rain, sunrise, city loop…" disabled={pageBusy || busyId !== ""}
          onChange={event => setQuery(event.target.value)} />
      </label>
      <button type="submit" className="primary" disabled={pageBusy || busyId !== "" || !current?.ready}>
        {pageBusy ? "Searching…" : "Search outside media"}
      </button>
    </form>

    {current && <div className="outside-provider-info">
      <p><strong>{current.name}:</strong> {current.status}</p>
      <p className="muted">{current.limits} Requests this session: {current.requestsThisSession}. {current.actionHint}</p>
      {!current.ready && <p className="message notice" role="status">This provider needs its own key. Other providers keep working. Add the key in Settings (Outside media), or choose Openverse or Wikimedia Commons.</p>}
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
          {data.results.map(result => <article key={result.provider + result.resultId} className={"outside-card outside-" + result.kind}>
            <div className="outside-thumb">
              {result.thumbnailUrl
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
              {result.licenseUrl && <button type="button" className="link-button" onClick={() => void openSource(result.licenseUrl)}>Open licence page</button>}
              <p className="muted outside-note">{result.licenseNote}</p>
              {result.sourceUrl && <button type="button" className="link-button" onClick={() => void openSource(result.sourceUrl)}>Open source page</button>}
              <div className="asset-actions">
                <button type="button" className="primary" disabled={busyId !== "" || pageBusy} onClick={() => void download(result)}>
                  {busyId === result.resultId ? "Downloading…" : downloaded[result.resultId] ? "Downloaded — Download again" : "Download to library"}
                </button>
              </div>
            </div>
          </article>)}
        </div>}
      <div className="outside-pager">
        <button type="button" className="secondary" disabled={pageBusy || busyId !== "" || data.page <= 1} onClick={() => void runSearch(data.page - 1)}>Previous page</button>
        <span>Page {data.page}</span>
        <button type="button" className="secondary" disabled={pageBusy || busyId !== "" || !data.hasNext} onClick={() => void runSearch(data.page + 1)}>Next page</button>
      </div>
    </>}
    {view && <p className="muted outside-attribution-note">{view.attributionNote}</p>}
  </div>;
}
