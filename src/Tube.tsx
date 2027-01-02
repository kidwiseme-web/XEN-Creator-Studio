import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { OutsideMedia } from "./OutsideMedia";

const TUBE_CONSOLE_URL = "https://console.cloud.google.com/apis/library/youtube.googleapis.com";

type TubeTab = {
  id: string; label: string; kind: "popular" | "search";
  categoryId: string | null; query: string | null; duration: string | null; note: string;
};
type QuotaView = {
  day: string; searchUsed: number; searchLimit: number; searchRemaining: number;
  unitsUsed: number; unitsLimit: number; unitsRemaining: number; resetsInSeconds: number;
};
type TubeView = { keySaved: boolean; tabs: TubeTab[]; quota: QuotaView; consoleUrl: string; ytdlpAvailable: boolean; ytdlpVersion: string; ytdlpStatus: string };
type TubeVideo = {
  id: string; title: string; channel: string; views: number | null; publishedAt: string;
  durationSeconds: number; thumbnail: string; url: string; embeddable: boolean;
  watchDisabledReason: string | null;
};
type TubePage = {
  videos: TubeVideo[]; nextPageToken: string | null; prevPageToken: string | null;
  mode: string; query: string | null; tab: string | null; note: string; quota: QuotaView;
  latencyMs: number; searchLatencyMs: number | null; detailsLatencyMs: number | null;
  quotaUsed: { searchCalls: number; units: number };
};
type TubeLink = {
  url: string; videoId: string | null; title: string; thumbnail: string | null;
  duration: number | null; platform: string; canWatch: boolean; note: string;
};
type PreviewAction = {
  action: string; title: string; summary: string; inputs: string[];
  outputFolder: string; outputs: string[]; outputCount: number;
  filesNote: string; estimate: string; undoable: boolean; undoNote: string; warning: string;
};
type PendingView = {
  id: string; createdAt: number; prompt: string; say: string; notes: string[];
  actions: PreviewAction[]; usedModel: string | null;
};
type JobEntry = {
  id: string; at: number; prompt: string; action: string; actionTitle: string;
  inputs: string[]; outputs: string[]; outputFolder: string; ok: boolean; summary: string;
  undoable: boolean; undoNote: string; undoneAt: number | null; undoSummary: string | null;
};
type AssistantPreviewView = { pending: PendingView | null; jobs: JobEntry[] };

type YTPlayer = { destroy: () => void; playVideo: () => void };
type YTNamespace = {
  Player: new (element: HTMLElement | string, options: {
    videoId: string;
    playerVars?: Record<string, number | string>;
    events?: {
      onReady?: () => void;
      onStateChange?: (event: { data: number }) => void;
      onError?: (event: { data: number }) => void;
    };
  }) => YTPlayer;
};
declare global {
  interface Window {
    YT?: YTNamespace;
    onYouTubeIframeAPIReady?: () => void;
  }
}

let ytApiPromise: Promise<YTNamespace> | null = null;

function loadYouTubeApi(): Promise<YTNamespace> {
  if (window.YT?.Player) return Promise.resolve(window.YT);
  if (!ytApiPromise) {
    ytApiPromise = new Promise<YTNamespace>((resolve, reject) => {
      let settled = false;
      const finish = (fn: () => void) => {
        if (settled) return;
        settled = true;
        fn();
      };
      const previous = window.onYouTubeIframeAPIReady;
      window.onYouTubeIframeAPIReady = () => {
        if (previous) previous();
        if (window.YT?.Player) finish(() => resolve(window.YT as YTNamespace));
        else finish(() => reject(new Error("The YouTube player script loaded but did not start. Next step: check your internet connection, then try again.")));
      };
      const tag = document.createElement("script");
      tag.src = "https://www.youtube.com/iframe_api";
      tag.async = true;
      tag.onerror = () => {
        ytApiPromise = null;
        finish(() => reject(new Error("The YouTube player script could not load. Next step: check your internet connection, then try again.")));
      };
      document.head.appendChild(tag);
      window.setTimeout(() => {
        if (!window.YT?.Player) {
          ytApiPromise = null;
          finish(() => reject(new Error("The YouTube player took too long to load. Next step: check your internet connection, then try again.")));
        }
      }, 15000);
    });
  }
  return ytApiPromise;
}

function errorText(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

function formatLength(totalSeconds: number) {
  if (!Number.isFinite(totalSeconds) || totalSeconds <= 0) return "Live";
  const whole = Math.floor(totalSeconds);
  const hours = Math.floor(whole / 3600);
  const minutes = Math.floor((whole % 3600) / 60);
  const seconds = String(whole % 60).padStart(2, "0");
  return hours > 0 ? hours + ":" + String(minutes).padStart(2, "0") + ":" + seconds : minutes + ":" + seconds;
}

function compactCount(value: number) {
  if (value >= 1_000_000_000) return (value / 1_000_000_000).toFixed(value >= 10_000_000_000 ? 0 : 1).replace(/\.0$/, "") + "B";
  if (value >= 1_000_000) return (value / 1_000_000).toFixed(value >= 10_000_000 ? 0 : 1).replace(/\.0$/, "") + "M";
  if (value >= 1_000) return (value / 1_000).toFixed(value >= 10_000 ? 0 : 1).replace(/\.0$/, "") + "K";
  return String(value);
}

function formatViews(views: number | null) {
  if (views === null || views === undefined) return "Views hidden";
  return compactCount(views) + (views === 1 ? " view" : " views");
}

function formatPublished(publishedAt: string) {
  if (!publishedAt) return "";
  const at = Date.parse(publishedAt);
  if (Number.isNaN(at)) return "";
  const days = Math.floor((Date.now() - at) / 86_400_000);
  if (days <= 0) return "today";
  if (days === 1) return "1 day ago";
  if (days < 30) return days + " days ago";
  try {
    return new Date(at).toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" });
  } catch {
    return new Date(at).toISOString().slice(0, 10);
  }
}

function formatResets(seconds: number) {
  const safe = Math.max(0, Math.floor(seconds));
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  if (hours > 0) return hours + "h " + minutes + "m";
  return minutes + "m";
}

function playerErrorMessage(code: number) {
  switch (code) {
    case 2:
      return "YouTube rejected this video link. Next step: try another result, or send it to download.";
    case 5:
      return "The YouTube player could not start. Next step: check your internet connection, then try again.";
    case 100:
      return "This video is private or no longer available. Next step: try another result, or send it to download if you have the right to keep it.";
    case 101:
    case 150:
      return "This video is private, age-restricted, or the owner does not allow playback on other sites. Next step: try another result, or send it to download if you have the right to keep it.";
    default:
      return "The YouTube player could not play this video. Next step: try another result, or send it to download if you have the right to keep it.";
  }
}

function Thumb({ src, alt, className }: { src: string | null; alt: string; className?: string }) {
  const [failed, setFailed] = useState(false);
  useEffect(() => { setFailed(false); }, [src]);
  if (!src || failed) return <span className={"tube-thumb-fallback" + (className ? " " + className : "")} aria-hidden="true">▶</span>;
  return <img className={className} src={src} alt={alt} loading="lazy" referrerPolicy="no-referrer" onError={() => setFailed(true)} />;
}

function YouTubePlayer({ videoId, onPlaying, onError }: {
  videoId: string; onPlaying: () => void; onError: (code: number) => void;
}) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const playerRef = useRef<YTPlayer | null>(null);
  const playingRef = useRef(onPlaying);
  const errorRef = useRef(onError);
  playingRef.current = onPlaying;
  errorRef.current = onError;

  useEffect(() => {
    let cancelled = false;
    const host = containerRef.current;
    if (!host) return;
    host.innerHTML = "";
    loadYouTubeApi().then(api => {
      if (cancelled || !containerRef.current) return;
      const mount = document.createElement("div");
      containerRef.current.innerHTML = "";
      containerRef.current.appendChild(mount);
      playerRef.current = new api.Player(mount, {
        videoId,
        playerVars: { autoplay: 1, rel: 0, playsinline: 1 },
        events: {
          onReady: () => {
            try { playerRef.current?.playVideo(); } catch { /* the player reports errors through onError */ }
          },
          onStateChange: event => {
            if (event.data === 1) playingRef.current();
          },
          onError: event => {
            errorRef.current(event.data);
          },
        },
      });
    }).catch(error => {
      if (!cancelled) errorRef.current(-1);
      console.error(errorText(error));
    });
    return () => {
      cancelled = true;
      try { playerRef.current?.destroy(); } catch { /* already gone */ }
      playerRef.current = null;
    };
  }, [videoId]);

  return <div className="tube-player-mount" ref={containerRef} />;
}

const TUBE_SOURCES = [{ id: "youtube", label: "YouTube" }, { id: "pixabay", label: "Pixabay" }, { id: "pexels", label: "Pexels" }, { id: "giphy", label: "Giphy" }, { id: "freesound", label: "Freesound" }, { id: "openverse", label: "Openverse" }, { id: "wikimedia", label: "Wikimedia Commons" }];

export function Tube({ visible, onNavigate }: { visible: boolean; onNavigate: (destination: "Settings") => void }) {
  const [sourceTab, setSourceTab] = useState("youtube");
  const [view, setView] = useState<TubeView | null>(null);
  const [viewError, setViewError] = useState("");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);
  const [page, setPage] = useState<TubePage | null>(null);
  const [source, setSource] = useState<{ kind: "tab"; tabId: string } | { kind: "search"; query: string } | null>(null);
  const [tokens, setTokens] = useState<(string | null)[]>([null]);
  const [pageIndex, setPageIndex] = useState(0);
  const [queryInput, setQueryInput] = useState("");
  const [selected, setSelected] = useState<TubeVideo | null>(null);
  const [playerError, setPlayerError] = useState("");
  const [playerStartedMs, setPlayerStartedMs] = useState<number | null>(null);
  const playerStartRef = useRef<number | null>(null);
  const [preview, setPreview] = useState<PendingView | null>(null);
  const [previewMs, setPreviewMs] = useState<number | null>(null);
  const [previewBusy, setPreviewBusy] = useState(false);
  const [downloadBusy, setDownloadBusy] = useState(false);
  const [downloadNotice, setDownloadNotice] = useState<{ ok: boolean; text: string } | null>(null);
  const [linkInput, setLinkInput] = useState("");
  const [linkLoading, setLinkLoading] = useState(false);
  const [linkError, setLinkError] = useState("");
  const [resolved, setResolved] = useState<TubeLink | null>(null);
  const [setupError, setSetupError] = useState("");
  const previewRef = useRef<HTMLDivElement | null>(null);
  const activeRef = useRef(true);

  async function refreshView() {
    try {
      const next = await invoke<TubeView>("tube_view");
      if (activeRef.current) {
        setView(next);
        setViewError("");
      }
      return next;
    } catch (caught) {
      if (activeRef.current) setViewError(errorText(caught));
      return null;
    }
  }

  useEffect(() => {
    activeRef.current = true;
    if (!visible) return;
    void refreshView();
    return () => { activeRef.current = false; };
  }, [visible]);

  useEffect(() => {
    if (!visible || !view) return;
    if (!view.keySaved) {
      setPage(null);
      setSource(null);
      setSelected(null);
      setErrorsForNoKey();
      return;
    }
    if (source === null && page === null && !loading && !error) {
      void loadSource({ kind: "tab", tabId: "videos" });
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [visible, view?.keySaved]);

  function setErrorsForNoKey() {
    setError("");
    setPlayerError("");
    setDownloadNotice(null);
  }

  function resetPlayerClock() {
    playerStartRef.current = null;
    setPlayerStartedMs(null);
    setPlayerError("");
  }

  async function loadSource(target: { kind: "tab"; tabId: string } | { kind: "search"; query: string }) {
    setError("");
    resetPlayerClock();
    setSelected(null);
    setPage(null);
    setSource(target);
    setTokens([null]);
    setPageIndex(0);
    setLoading(true);
    try {
      const result = target.kind === "tab"
        ? await invoke<TubePage>("tube_category", { tabId: target.tabId, pageToken: null })
        : await invoke<TubePage>("tube_search", { query: target.query, pageToken: null });
      if (!activeRef.current) return;
      setPage(result);
      setView(current => current ? { ...current, quota: result.quota } : current);
    } catch (caught) {
      if (!activeRef.current) return;
      setError(errorText(caught));
      void refreshView();
    } finally {
      if (activeRef.current) setLoading(false);
    }
  }

  async function goToPage(nextIndex: number, token: string | null) {
    if (!source || loading || token === null) return;
    setError("");
    resetPlayerClock();
    setSelected(null);
    setLoading(true);
    try {
      const result = source.kind === "tab"
        ? await invoke<TubePage>("tube_category", { tabId: source.tabId, pageToken: token })
        : await invoke<TubePage>("tube_search", { query: source.query, pageToken: token });
      if (!activeRef.current) return;
      setPage(result);
      setPageIndex(nextIndex);
      setTokens(current => {
        const next = [...current];
        next[nextIndex] = token;
        return next;
      });
      setView(current => current ? { ...current, quota: result.quota } : current);
    } catch (caught) {
      if (!activeRef.current) return;
      setError(errorText(caught));
      void refreshView();
    } finally {
      if (activeRef.current) setLoading(false);
    }
  }

  function watch(video: TubeVideo) {
    setSelected(video);
    setPlayerError(video.watchDisabledReason ?? "");
    setPlayerStartedMs(null);
    playerStartRef.current = video.embeddable && !video.watchDisabledReason ? performance.now() : null;
  }

  function handlePlaying() {
    if (playerStartedMs === null && playerStartRef.current !== null) {
      setPlayerStartedMs(Math.round(performance.now() - playerStartRef.current));
    }
  }

  function handlePlayerError(code: number) {
    if (code === -1) {
      setPlayerError("The YouTube player could not load. Next step: check your internet connection, then try again.");
      return;
    }
    setPlayerError(playerErrorMessage(code));
  }

  async function submitSearch(event: FormEvent) {
    event.preventDefault();
    const query = queryInput.trim();
    if (!query) {
      setError("Type something in the search box first. Next step: enter a word or phrase, then press Search.");
      return;
    }
    if (!view?.keySaved) {
      setError("Add a YouTube Data API key in Settings to search. Next step: open Settings, paste a free YouTube Data API v3 key, then try again. You can still paste a video link below.");
      return;
    }
    await loadSource({ kind: "search", query });
  }

  async function openTab(tab: TubeTab) {
    if (loading) return;
    if (!view?.keySaved) {
      setError("Add a YouTube Data API key in Settings to browse categories. Next step: open Settings, paste a free YouTube Data API v3 key, then try again. You can still paste a video link below.");
      return;
    }
    await loadSource({ kind: "tab", tabId: tab.id });
  }

  async function sendToDownload(url: string, title: string | null) {
    if (!url.trim()) return;
    setError("");
    setDownloadNotice(null);
    setPreviewBusy(true);
    const started = performance.now();
    try {
      const next = await invoke<AssistantPreviewView>("tube_send_to_download", { url, title: title || null });
      if (!activeRef.current) return;
      setPreview(next.pending);
      setPreviewMs(Math.round(performance.now() - started));
      window.requestAnimationFrame(() => previewRef.current?.scrollIntoView({ block: "nearest", behavior: "smooth" }));
    } catch (caught) {
      if (activeRef.current) setError(errorText(caught));
    } finally {
      if (activeRef.current) setPreviewBusy(false);
    }
  }

  async function continueDownload() {
    setDownloadBusy(true);
    setDownloadNotice(null);
    try {
      const next = await invoke<AssistantPreviewView>("assistant_continue");
      if (!activeRef.current) return;
      setPreview(next.pending);
      const job = next.jobs?.[0];
      if (job) {
        const files = job.outputs.length > 0 ? " Saved: " + job.outputs.join(", ") : "";
        const folder = job.outputFolder ? " Output folder: " + job.outputFolder : "";
        setDownloadNotice({ ok: job.ok, text: job.summary + files + folder + " This job is in Assistant → Job log." });
      } else {
        setDownloadNotice({ ok: false, text: "XEN finished but did not return a job entry. Next step: open Assistant → Job log to check." });
      }
    } catch (caught) {
      if (activeRef.current) setDownloadNotice({ ok: false, text: errorText(caught) });
    } finally {
      if (activeRef.current) setDownloadBusy(false);
    }
  }

  async function cancelDownload() {
    setDownloadBusy(true);
    try {
      const next = await invoke<AssistantPreviewView>("assistant_cancel");
      if (!activeRef.current) return;
      setPreview(next.pending);
      setDownloadNotice({ ok: true, text: "Download canceled. Nothing was downloaded." });
    } catch (caught) {
      if (activeRef.current) setDownloadNotice({ ok: false, text: errorText(caught) });
    } finally {
      if (activeRef.current) setDownloadBusy(false);
    }
  }

  async function resolveLink(event: FormEvent) {
    event.preventDefault();
    setLinkError("");
    const url = linkInput.trim();
    if (!url) {
      setLinkError("Paste a link first. Next step: copy a YouTube video address, paste it in the box, then press Resolve link.");
      return;
    }
    setLinkLoading(true);
    setResolved(null);
    try {
      const link = await invoke<TubeLink>("tube_resolve_link", { url });
      if (!activeRef.current) return;
      setResolved(link);
      if (link.canWatch && link.videoId) {
        watch({
          id: link.videoId,
          title: link.title,
          channel: link.platform,
          views: null,
          publishedAt: "",
          durationSeconds: link.duration ? Math.round(link.duration) : 0,
          thumbnail: link.thumbnail ?? ("https://i.ytimg.com/vi/" + link.videoId + "/hqdefault.jpg"),
          url: link.url,
          embeddable: true,
          watchDisabledReason: null,
        });
      } else {
        setSelected(null);
        resetPlayerClock();
      }
    } catch (caught) {
      if (activeRef.current) setLinkError(errorText(caught));
    } finally {
      if (activeRef.current) setLinkLoading(false);
    }
  }

  async function openConsole() {
    setSetupError("");
    try {
      await invoke("assistant_open_link", { url: view?.consoleUrl || TUBE_CONSOLE_URL });
    } catch (caught) {
      setSetupError(errorText(caught));
    }
  }

  const activeTab = source?.kind === "tab" ? source.tabId : "";
  const action = preview?.actions?.[0] ?? null;
  const quota = view?.quota ?? null;

  return <section className="shell-page tube-page" aria-labelledby="tube-heading" hidden={!visible}>
    <div className="tube-header">
      <div>
        <h1 id="tube-heading" tabIndex={-1}>Tube</h1>
        {view && <p className={"message " + (view.ytdlpAvailable ? "notice" : "tube-ytdlp-missing")} role="status">{view.ytdlpStatus}</p>}
        <p className="muted">Search and browse YouTube, watch inside XEN with the YouTube player, and send any result to Download without opening a browser. Watching downloads nothing.</p>
      </div>
    </div>

    <div className="tube-source-tabs" role="tablist" aria-label="Media sources">
      {TUBE_SOURCES.map(tab => <button key={tab.id} type="button" role="tab" data-testid={"tube-source-" + tab.id}
        aria-selected={sourceTab === tab.id} className={sourceTab === tab.id ? "tube-source-tab active" : "tube-source-tab"}
        onClick={() => setSourceTab(tab.id)}>{tab.label}</button>)}
    </div>

    {sourceTab !== "youtube" && <OutsideMedia key={sourceTab} lockedProvider={sourceTab}
      onLibraryChanged={() => {}} onDownloaded={(_jobId, summary) => setDownloadNotice({ ok: true, text: summary })} />}

    {sourceTab === "youtube" && <>
    {viewError && !view && <div className="panel"><p className="message error" role="alert">{viewError} Next step: try again, or restart XEN if this keeps happening.</p>
      <button type="button" className="secondary" onClick={() => void refreshView()}>Try again</button></div>}
    {!view && !viewError && <div className="panel"><p className="muted">Loading Tube…</p></div>}

    {view && <>
      <form className="tube-search" onSubmit={submitSearch} role="search">
        <label htmlFor="tube-search-input">Search YouTube</label>
        <div className="input-row">
          <input id="tube-search-input" type="search" maxLength={200} placeholder="Search YouTube videos" autoComplete="off" spellCheck={false}
            value={queryInput} disabled={loading} onChange={event => setQueryInput(event.target.value)} />
          <button className="primary" type="submit" disabled={loading || !queryInput.trim()}>{loading ? "Loading…" : "Search"}</button>
        </div>
      </form>

      <div className="tube-tabs" role="group" aria-label="YouTube categories">
        {view.tabs.map(tab => <button key={tab.id} type="button" className="tube-tab" aria-pressed={activeTab === tab.id}
          disabled={loading} title={tab.note} onClick={() => void openTab(tab)}>{tab.label}</button>)}
      </div>

      {quota && <p className="tube-quota" role="status">
        Search calls left today: <strong>{quota.searchRemaining}</strong> of {quota.searchLimit} · Quota units left: <strong>{quota.unitsRemaining}</strong> of {quota.unitsLimit} · Resets in {formatResets(quota.resetsInSeconds)} (midnight Pacific, {quota.day}).
      </p>}

      {!view.keySaved && <div className="panel tube-setup" aria-labelledby="tube-setup-heading">
        <h2 id="tube-setup-heading">Set up YouTube search (free)</h2>
        <p>The YouTube Data API key lets the Tube search YouTube and load the Music, Gaming, News and other category tabs. The key is free and needs no billing. It stays on this PC with Windows DPAPI protection and is never shown unmasked. Pasted links work below without a key.</p>
        <ol className="tube-steps">
          <li>Open the Google Cloud console with the button below and sign in with a Google account.</li>
          <li>Create or pick a project, enable <strong>YouTube Data API v3</strong>, then create an API key under Credentials.</li>
          <li>Open Settings in XEN, paste the key into <strong>YouTube Data API key</strong>, and click Save key.</li>
        </ol>
        <div className="studio-actions">
          <button type="button" className="primary" onClick={() => void openConsole()}>Open Google Cloud console</button>
          <button type="button" className="secondary" onClick={() => onNavigate("Settings")}>Open Settings</button>
        </div>
        {setupError && <p className="message error" role="alert">{setupError}</p>}
      </div>}

      <div className="panel tube-paste" aria-labelledby="tube-paste-heading">
        <h2 id="tube-paste-heading">Paste a link</h2>
        <p className="muted">Works without a key or quota. XEN resolves the title and thumbnail, plays YouTube links in the player, and can send the link to Download.</p>
        <form onSubmit={resolveLink}>
          <label htmlFor="tube-link-input">Video link</label>
          <div className="input-row">
            <input id="tube-link-input" type="url" inputMode="url" placeholder="https://www.youtube.com/watch?v=…" autoComplete="off" spellCheck={false}
              value={linkInput} disabled={linkLoading} onChange={event => setLinkInput(event.target.value)} />
            <button className="primary" type="submit" disabled={linkLoading || !linkInput.trim()}>{linkLoading ? "Resolving…" : "Resolve link"}</button>
          </div>
        </form>
        {linkError && <p className="message error" role="alert">{linkError}</p>}
        {resolved && <div className="tube-link-result">
          <Thumb src={resolved.thumbnail} alt="" className="tube-link-thumb" />
          <div className="tube-link-info">
            <strong>{resolved.title}</strong>
            <span className="muted">{resolved.platform}{resolved.duration ? " · " + formatLength(resolved.duration) : ""}</span>
            <span className="muted">{resolved.note}</span>
            <div className="studio-actions">
              {resolved.canWatch && resolved.videoId && <button type="button" className="secondary" onClick={() => {
                if (!resolved.videoId) return;
                watch({
                  id: resolved.videoId, title: resolved.title, channel: resolved.platform, views: null, publishedAt: "",
                  durationSeconds: resolved.duration ? Math.round(resolved.duration) : 0,
                  thumbnail: resolved.thumbnail ?? ("https://i.ytimg.com/vi/" + resolved.videoId + "/hqdefault.jpg"),
                  url: resolved.url, embeddable: true, watchDisabledReason: null,
                });
              }}>Watch here</button>}
              <button type="button" className="primary" disabled={previewBusy} onClick={() => void sendToDownload(resolved.url, resolved.title)}>{previewBusy ? "Preparing preview…" : "Send to download"}</button>
            </div>
          </div>
        </div>}
      </div>

      {preview && action && <div className="assistant-preview-card panel tube-preview" ref={previewRef} role="region" aria-label="Download preview">
        <h2>Download preview</h2>
        <p className="muted">Nothing has downloaded yet. Continue starts the normal XEN download; Cancel leaves every file unchanged.</p>
        <p><strong>{preview.say}</strong></p>
        <div className="tube-preview-details">
          <p><strong>{action.title}</strong></p>
          <p>{action.summary}</p>
          {action.warning && <p className="message error" role="alert">{action.warning}</p>}
          {action.inputs.length > 0 && <p className="muted">Link: {action.inputs.join(", ")}</p>}
          {action.outputFolder && <p className="muted">Output folder: {action.outputFolder}</p>}
          {action.estimate && <p className="muted">{action.estimate}</p>}
          {action.filesNote && <p className="muted">{action.filesNote}</p>}
          {action.undoNote && <p className="muted">{action.undoNote}</p>}
          {previewMs !== null && <p className="tube-player-stat">Preview ready in {previewMs} ms.</p>}
        </div>
        <div className="studio-actions">
          <button type="button" className="primary" disabled={downloadBusy} onClick={() => void continueDownload()}>{downloadBusy ? "Working…" : "Continue"}</button>
          <button type="button" className="secondary" disabled={downloadBusy} onClick={() => void cancelDownload()}>Cancel</button>
        </div>
      </div>}
      {downloadNotice && <p className={"message " + (downloadNotice.ok ? "" : "error")} role={downloadNotice.ok ? "status" : "alert"}>{downloadNotice.text}</p>}

      {error && <div className="message error tube-error" role="alert">
        <p>{error}</p>
        <div className="studio-actions">
          <button type="button" className="secondary" onClick={() => onNavigate("Settings")}>Open Settings</button>
          <button type="button" className="secondary" disabled={loading} onClick={() => { setError(""); if (source) void (source.kind === "tab" ? openTab(view.tabs.find(tab => tab.id === source.tabId) ?? view.tabs[0]) : loadSource(source)); }}>Try again</button>
        </div>
      </div>}

      <div className={"tube-layout" + (selected ? " with-player" : "")}>
        <div className="tube-results-column">
          {loading && <div className="panel"><p className="muted">Loading from YouTube…</p></div>}
          {!loading && page && <>
            <div className="tube-page-info">
              <p><strong>{page.note}</strong></p>
              <p className="muted">{page.videos.length} results · loaded in {page.latencyMs} ms · this page used {page.quotaUsed.searchCalls} search call(s) and {page.quotaUsed.units} quota unit(s).</p>
            </div>
            {page.videos.length === 0
              ? <div className="panel"><p>No results came back. Next step: try another word, or pick a category tab above.</p></div>
              : <div className="tube-grid">
                {page.videos.map(video => <article key={video.id} className={"tube-card" + (selected?.id === video.id ? " selected" : "")}>
                  <button type="button" className="tube-thumb" onClick={() => watch(video)} aria-label={"Play " + video.title + " inside XEN"}>
                    <Thumb src={video.thumbnail} alt="" />
                    <span className="tube-length">{formatLength(video.durationSeconds)}</span>
                  </button>
                  <div className="tube-card-body">
                    <button type="button" className="tube-title" title={video.title} onClick={() => watch(video)}>{video.title}</button>
                    <p className="tube-channel">{video.channel}</p>
                    <p className="tube-meta">{formatViews(video.views)}{video.publishedAt ? " · " + formatPublished(video.publishedAt) : ""}</p>
                    {video.watchDisabledReason && <p className="tube-embed-note">Watching disabled: {video.watchDisabledReason}</p>}
                    <button type="button" className="secondary tube-send" disabled={previewBusy} onClick={() => void sendToDownload(video.url, video.title)}>{previewBusy ? "Preparing preview…" : "Send to download"}</button>
                  </div>
                </article>)}
              </div>}
            <div className="tube-pager" aria-label="Result pages">
              <button type="button" className="secondary" disabled={loading || pageIndex === 0} onClick={() => void goToPage(pageIndex - 1, pageIndex > 0 ? tokens[pageIndex - 1] : null)}>Previous page</button>
              <span className="muted">Page {pageIndex + 1}</span>
              <button type="button" className="secondary" disabled={loading || !page.nextPageToken} onClick={() => void goToPage(pageIndex + 1, page.nextPageToken)}>Next page</button>
            </div>
          </>}
          {!loading && !page && !error && view.keySaved && <div className="panel"><p className="muted">Pick a category tab or search YouTube to see results.</p></div>}
        </div>

        {selected && <aside className="tube-player panel" aria-label="YouTube player">
          <div className="tube-player-head">
            <h2>{selected.title}</h2>
            <p className="muted">Playback is the YouTube player. Watching downloads nothing.</p>
          </div>
          {selected.embeddable && !selected.watchDisabledReason && !playerError
            ? <div className="tube-player-frame"><YouTubePlayer key={selected.id} videoId={selected.id} onPlaying={handlePlaying} onError={handlePlayerError} /></div>
            : <div className="tube-player-blocked" role="status"><p>{selected.watchDisabledReason ?? playerError ?? "Watching is disabled for this result."}</p></div>}
          {playerError && selected.embeddable && !selected.watchDisabledReason && <p className="message error" role="alert">{playerError}</p>}
          {playerStartedMs !== null && <p className="tube-player-stat" role="status">Player started in {playerStartedMs} ms (YouTube PLAYING state).</p>}
          <p className="muted">{selected.channel}{selected.durationSeconds > 0 ? " · " + formatLength(selected.durationSeconds) : ""}</p>
          <div className="studio-actions">
            <button type="button" className="primary" disabled={previewBusy} onClick={() => void sendToDownload(selected.url, selected.title)}>{previewBusy ? "Preparing preview…" : "Send to download"}</button>
          </div>
        </aside>}
      </div>

      <p className="tube-rights muted">Only download videos you have the right to keep: your own videos, videos you have permission to save, or videos whose license allows it.</p>
    </>}
    </>}
  </section>;
}

export function TubeSettings() {
  const [view, setView] = useState<TubeView | null>(null);
  const [keyInput, setKeyInput] = useState("");
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState("");
  const [error, setError] = useState("");

  useEffect(() => {
    let cancelled = false;
    invoke<TubeView>("tube_view").then(next => { if (!cancelled) setView(next); }).catch(caught => { if (!cancelled) setError(errorText(caught)); });
    return () => { cancelled = true; };
  }, []);

  async function saveKey(event: FormEvent) {
    event.preventDefault();
    setNotice("");
    setError("");
    if (!keyInput.trim()) {
      setError("Paste a YouTube Data API key first. Next step: copy the key from Google Cloud and paste it into the box.");
      return;
    }
    setBusy(true);
    try {
      const next = await invoke<TubeView>("tube_save_key", { key: keyInput });
      setView(next);
      setKeyInput("");
      setNotice("Key saved. It is stored on this PC with Windows DPAPI protection and is never shown unmasked.");
    } catch (caught) {
      setError(errorText(caught));
    } finally {
      setBusy(false);
    }
  }

  async function removeKey() {
    setNotice("");
    setError("");
    setBusy(true);
    try {
      const next = await invoke<TubeView>("tube_clear_key");
      setView(next);
      setNotice("Key removed. Tube search and category tabs need a key; pasted links still work.");
    } catch (caught) {
      setError(errorText(caught));
    } finally {
      setBusy(false);
    }
  }

  async function openConsole() {
    setError("");
    try {
      await invoke("assistant_open_link", { url: view?.consoleUrl || TUBE_CONSOLE_URL });
    } catch (caught) {
      setError(errorText(caught));
    }
  }

  return <div className="panel shell-info">
    <h2>Tube: YouTube Data API key</h2>
    <p>Tube search and category tabs use the free YouTube Data API v3. The key is free and needs no billing; it is stored the same way as the assistant AI key (Windows DPAPI, hidden) and is never printed in the log. Pasted links work without a key.</p>
    <p><strong>Status:</strong> {view ? (view.keySaved ? "Key saved (hidden)." : "No key saved.") : "Loading…"}</p>
    <form onSubmit={saveKey}>
      <label htmlFor="tube-key">YouTube Data API key</label>
      <div className="input-row">
        <input id="tube-key" type="password" autoComplete="off" spellCheck={false}
          placeholder={view?.keySaved ? "Paste a new key to replace the saved one" : "AIza…"}
          value={keyInput} disabled={busy} onChange={event => setKeyInput(event.target.value)} />
        <button className="primary" type="submit" disabled={busy}>{busy ? "Saving…" : "Save key"}</button>
      </div>
    </form>
    <div className="studio-actions tube-settings-actions">
      <button type="button" className="secondary" onClick={() => void openConsole()}>Open Google Cloud console</button>
      {view?.keySaved && <button type="button" className="secondary" disabled={busy} onClick={() => void removeKey()}>Remove key</button>}
    </div>
    {view && view.keySaved && <p className="muted">Search calls left today: {view.quota.searchRemaining} of {view.quota.searchLimit} · Quota units left: {view.quota.unitsRemaining} of {view.quota.unitsLimit} · resets at midnight Pacific.</p>}
    {view && <p className={view.ytdlpAvailable ? "muted" : "message error"} role="status">{view.ytdlpStatus}</p>}
    {notice && <p role="status">{notice}</p>}
    {error && <p className="message error" role="alert">{error}</p>}
  </div>;
}
