import { Channel, invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useEffectEvent, useRef, useState, type FormEvent } from "react";
import { createRoot } from "react-dom/client";
import { changePhase, CONFIRM_ABOVE, isPlaylistLink, MAX_JOBS, nextJob, parseBatch, reservesUrl, retryJob, type Job, type Mode, type Phase, type Update } from "./queue";
import { listen } from "@tauri-apps/api/event";
import { version as buildVersion } from "../package.json";
import { WorkerDiagnostics } from "./WorkerDiagnostics";
import { AccountSettings } from "./AccountSettings";
import { ProductNotices, UpdatesSettings, type UpdateStatus } from "./UpdatesSettings";
import { LIBRARY_DRAG, readLibraryDrag } from "./Timeline";
import { StudioWorkspace, type StudioCommands, type StudioStatus } from "./StudioWorkspace";
import { AppearanceSettings, LocalClock, useAppearance } from "./appearance";
import { MediaLibrary } from "./MediaLibrary";
import { ProjectsWorkspace } from "./ProjectsWorkspace";
import { PostWorkspace } from "./PostWorkspace";
import { HomePage, type HomeRoute } from "./HomePage";
import { AdminWorkspace } from "./AdminWorkspace";
import { AssistantWorkspace } from "./AssistantWorkspace";
import { Tube, TubeSettings } from "./Tube";
import { ExternalMediaSettings } from "./ExternalMediaSettings";
import { ToolsSettings } from "./ToolsSettings";
import { AssetLibrary } from "./AssetLibrary";
import { WorkflowsWorkspace } from "./WorkflowsWorkspace";
import { JourneyBar, type JourneyStep } from "./journey";
import { CommandBar } from "./CommandBar";
import "./style.css";
import "./asset-legal.css";
import "./outside-media.css";

type Workspace = "Home" | "Download" | "Tube" | "Post" | "Projects" | "Studio" | "Workflows" | "Media Library" | "Asset Library" | "Assistant" | "Admin" | "Settings" | "Help";
const baseDestinations: [Workspace, string][] = [
  ["Home", "⌂"], ["Tube", "▶"], ["Download", "↓"], ["Studio", "▣"], ["Workflows", "⇉"], ["Asset Library", "◈"], ["Media Library", "▦"], ["Projects", "▤"], ["Post", "↗"], ["Assistant", "✦"], ["Settings", "⚙"], ["Help", "?"],
];
const headings: Record<Workspace, string> = {
  Home: "home-heading", Download: "download-heading", Tube: "tube-heading", Post: "post-heading", Projects: "projects-heading", Studio: "studio-heading", Workflows: "workflows-heading", "Media Library": "library-heading",
  "Asset Library": "asset-library-heading", Assistant: "assistant-heading", Admin: "admin-heading", Settings: "settings-heading", Help: "help-heading",
};


type Format = {
  height: number | null;
  container: string;
  videoCodec: string;
  audioCodec: string;
};
type Media = {
  title: string;
  platform: string;
  duration: number | null;
  thumbnail: string | null;
  resolutions: number[];
  formats: Format[];
};
type Entry = { id: string; title: string; path: string; duration: number; container: string; completedAt: number; size?: number | null };
type Snapshot = { folder: string; history: Entry[]; warning: string | null; queue: Job[] };
type Playlist = { title: string; limit: number; entries: {
  title: string; duration: number | null; url: string | null; thumbnail: string | null;
}[] };
type Completed = { entry: Entry; warning: string | null };
const modes: { value: Mode; label: string; description: string }[] = [
  { value: "best", label: "Best quality", description: "Video + audio" },
  { value: "mp4", label: "Best compatibility", description: "MP4 · prefers H.264/AAC" },
  { value: "mp3", label: "MP3 audio", description: "Convert to MP3" },
  { value: "m4a", label: "M4A audio", description: "Save the original M4A stream" },
];

const waiting: Update = { phase: "Connecting", downloaded: null, total: null, speed: null };
const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

function duration(seconds: number | null) {
  if (seconds === null || !Number.isFinite(seconds) || seconds < 0) return "Unknown duration";
  const whole = Math.floor(seconds);
  const hours = Math.floor(whole / 3600);
  const minutes = Math.floor(whole / 60) % 60;
  return (hours ? hours + ":" + String(minutes).padStart(2, "0") : String(minutes))
    + ":" + String(whole % 60).padStart(2, "0");
}

function bytes(value: number) {
  if (value >= 1024 ** 3) return (value / 1024 ** 3).toFixed(1) + " GB";
  if (value >= 1024 ** 2) return (value / 1024 ** 2).toFixed(1) + " MB";
  if (value >= 1024) return (value / 1024).toFixed(1) + " KB";
  return value + " B";
}

function supportsM4a(media: Media) {
  return media.formats.some(format => format.container === "m4a" &&
    (format.videoCodec === "none" || !format.height) &&
    (!format.audioCodec || /^(mp4a|aac|alac|unknown)/i.test(format.audioCodec)));
}

function resolutions(media: Media, mode: Mode) {
  if (mode === "mp3" || mode === "m4a") return [];
  if (mode === "best") return media.resolutions;
  return media.resolutions.filter(height =>
    media.formats.some(format => format.height === height && format.container === "mp4" && format.videoCodec !== "none"));
}

function progressDetails(update: Update) {
  const percent = update.total && update.downloaded !== null
    ? Math.min(100, Math.round(100 * update.downloaded / update.total))
    : undefined;
  return <>
    <progress aria-label={update.phase + " progress"} max={100} value={percent} />
    <div className="progress-data">
      {update.downloaded !== null && <span>{bytes(update.downloaded)}{update.total ? (update.estimate ? " / about " : " / ") + bytes(update.total) : ""}</span>}
      {percent !== undefined && <span>{update.estimate ? "About " : ""}{percent}%</span>}
      {update.speed !== null && <span>{bytes(update.speed)}/s</span>}
    </div>
  </>;
}

function App() {
  const appearance = useAppearance();
  const [updateStatus, setUpdateStatus] = useState<UpdateStatus | null>(null);
  const [updateCheckRequest, setUpdateCheckRequest] = useState(0);
  const version = updateStatus?.installed ?? buildVersion;
  useEffect(() => {
    void invoke<UpdateStatus>("update_status").then(setUpdateStatus).catch(() => {});
  }, []);
  const [tab, setTab] = useState<"single" | "batch">("single");
  const [url, setUrl] = useState("");
  const [text, setText] = useState("");
  const [media, setMedia] = useState<Media | null>(null);
  const [playlist, setPlaylist] = useState<Playlist | null>(null);
  const [selected, setSelected] = useState<string[]>([]);
  const [confirmPlaylist, setConfirmPlaylist] = useState(false);
  const [mode, setMode] = useState<Mode>("best");
  const [batchMode, setBatchMode] = useState<Mode>("best");
  const [height, setHeight] = useState("");
  const [folder, setFolder] = useState("");
  const [history, setHistory] = useState<Entry[]>([]);
  const [jobs, setJobs] = useState<Job[]>([]);
  const durableJobs = useRef<Job[]>([]);
  const queueWrites = useRef(Promise.resolve());
  const [activeProgress, setActiveProgress] = useState<Update | null>(null);
  const [running, setRunning] = useState(false);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [analyzing, setAnalyzing] = useState(false);
  const [selectingFolder, setSelectingFolder] = useState(false);
  const [cookiesFile, setCookiesFile] = useState("");
  const [selectingCookies, setSelectingCookies] = useState(false);
  const [cookieNotice, setCookieNotice] = useState("");
  const [cookieError, setCookieError] = useState("");
  const [cancelling, setCancelling] = useState(false);
  const [clipboard, setClipboard] = useState(() => localStorage.getItem("xen.clipboard") === "enabled");
  const [confirmBatch, setConfirmBatch] = useState(false);
  const [confirmClear, setConfirmClear] = useState(false);
  const [clearing, setClearing] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [batchNote, setBatchNote] = useState("");
  const [thumbnailFailed, setThumbnailFailed] = useState(false);
  const work = useRef<{ id: string; cancelled: boolean } | null>(null);
  const pending = jobs.filter(job => job.phase === "Queued").length;
  const active = jobs.find(job => job.id === activeId);
  const busy = analyzing || activeId !== null || clearing;


  const [workspace, setWorkspace] = useState<Workspace>("Home");
  const [studioStep, setStudioStep] = useState<JourneyStep>(2);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(() => {
    try { return localStorage.getItem("xen.shell.sidebarCollapsed") === "true"; } catch { return false; }
  });
  const [isAdmin, setIsAdmin] = useState(false);
  function toggleSidebar() {
    setSidebarCollapsed(current => {
      const next = !current;
      try { localStorage.setItem("xen.shell.sidebarCollapsed", next ? "true" : "false"); } catch { /* ignore */ }
      return next;
    });
  }
  const destinations: [Workspace, string][] = isAdmin
    ? [...baseDestinations.slice(0, 9), ["Admin", "⛨"], ...baseDestinations.slice(9)]
    : baseDestinations;
  const [homeRoute, setHomeRoute] = useState<HomeRoute>("landing");
  const [assetTabRequest, setAssetTabRequest] = useState<{ tab: string; key: number } | null>(null);
  const [studioStatus, setStudioStatus] = useState<StudioStatus>({ name: "Untitled project", save: "No media", activity: "Ready" });
  const studioCommands = useRef<StudioCommands>(null);
  const overflow = useRef<HTMLDetailsElement>(null);
  const focusTarget = useRef<string | null>(null);

  function openHome(route: HomeRoute) {
    setHomeRoute(route);
    setWorkspace("Home");
  }

  function goJourneyStep(step: JourneyStep) {
    if (step === 1) { navigate("Tube", "tube-heading"); return; }
    if (step === 5) { navigate("Asset Library", "asset-library-heading"); return; }
    setStudioStep(step);
    navigate("Studio", step === 3 ? "studio-captions-audio-heading" : step === 4 ? "studio-export-heading" : "studio-source-heading");
    if (step === 3) requestAnimationFrame(() => studioCommands.current?.openPanel("captions"));
  }
  const journeyStep: JourneyStep = workspace === "Studio" ? studioStep
    : workspace === "Asset Library" || workspace === "Media Library" || workspace === "Post" ? 5
    : workspace === "Projects" || workspace === "Workflows" || workspace === "Assistant" ? 2 : 1;

  function navigate(destination: Workspace, inPage?: string) {
    const target = inPage ?? headings[destination];
    if (destination === "Home" && !inPage) setHomeRoute("landing");
    if (destination === workspace) {
      document.getElementById(target)?.focus();
      return;
    }
    focusTarget.current = target;
    setWorkspace(destination);
  }

  useEffect(() => {
    if (focusTarget.current) {
      document.getElementById(focusTarget.current)?.focus();
      focusTarget.current = null;
    }
  }, [workspace]);

  useEffect(() => {
    let live = true;
    const refresh = () => {
      void invoke<{ isAdmin: boolean }>("admin_status")
        .then(value => { if (live) setIsAdmin(value.isAdmin); })
        .catch(() => { if (live) setIsAdmin(false); });
    };
    refresh();
    window.addEventListener("xen-identity", refresh);
    window.addEventListener("focus", refresh);
    return () => {
      live = false;
      window.removeEventListener("xen-identity", refresh);
      window.removeEventListener("focus", refresh);
    };
  }, [workspace, homeRoute]);

  useEffect(() => {
    if (!isAdmin && workspace === "Admin") setWorkspace("Home");
  }, [isAdmin, workspace]);

  function dispatch(command: string) {
    if (overflow.current) overflow.current.open = false;
    const workspaceCommand = destinations.find(([destination]) => destination.toLowerCase() === command);
    if (workspaceCommand) {
      navigate(workspaceCommand[0]);
    } else if (command === "updates") {
      navigate("Settings", "settings-updates-heading");
      setUpdateCheckRequest(value => value + 1);
    } else if (command === "privacy") {
      openHome("privacy");
    } else if (command === "about") {
      openHome("about");
    } else if (command === "shortcuts") {
      navigate("Help", "help-shortcuts");
    } else {
      if (command !== "exit" || studioStatus.save === "Unsaved changes") navigate("Studio");
      studioCommands.current?.run(command);
    }
  }

  const onStudioShortcut = useEffectEvent((event: KeyboardEvent) => {
    if (workspace !== "Studio" || !event.ctrlKey || event.altKey ||
        event.metaKey || event.isComposing || document.querySelector("dialog[open]")) return;
    const key = event.key.toLowerCase();
    let command: "save" | "save-as" | "export";
    if (key === "s") {
      command = event.shiftKey ? "save-as" : "save";
    } else if (key === "e" && !event.shiftKey) {
      if (event.target instanceof HTMLElement && (event.target.isContentEditable ||
          event.target.matches('textarea, input:not([type="range"]):not([type="checkbox"]):not([type="radio"])'))) return;
      command = "export";
    } else {
      return;
    }
    event.preventDefault();
    if (!event.repeat) studioCommands.current?.run(command);
  });

  useEffect(() => {
    function handleShortcut(event: KeyboardEvent) { onStudioShortcut(event); }
    window.addEventListener("keydown", handleShortcut, true);
    return () => window.removeEventListener("keydown", handleShortcut, true);
  }, []);
  const onNativeMenu = useEffectEvent((command: string) => dispatch(command));
  useEffect(() => {
    const menu = listen<string>("xen-menu", event => onNativeMenu(event.payload));
    const close = listen("xen-close-request", () => onNativeMenu("exit"));
    return () => {
      void menu.then(unlisten => unlisten());
      void close.then(unlisten => unlisten());
    };
  }, []);

  function updateClipboard(value: boolean) {
    setClipboard(value);
    localStorage.setItem("xen.clipboard", value ? "enabled" : "disabled");
  }

  useEffect(() => {
    invoke<string | null>("cookies_file").then(value => setCookiesFile(value ?? "")).catch(() => {});
  }, []);

  useEffect(() => {
    invoke<Snapshot>("snapshot").then((state) => {
      durableJobs.current = state.queue;
      setJobs(state.queue);
      setFolder(state.folder);
      setHistory(state.history);
      if (state.warning) setNotice(state.warning);
    }).catch((reason: unknown) => setError(String(reason)));
  }, []);

  const saveJobs = useCallback((change: (current: Job[]) => Job[]) => {
    const result = queueWrites.current.then(async () => {
      const next = change(durableJobs.current);
      if (next === durableJobs.current) return false;
      await invoke("save_queue", { jobs: next });
      durableJobs.current = next;
      setJobs(next);
      return true;
    }).catch((reason: unknown) => {
      setRunning(false);
      setError(String(reason));
      return false;
    });
    queueWrites.current = result.then(() => undefined);
    return result;
  }, []);

  const runJob = useCallback(async (queued: Job, analyzed?: Media) => {
    if (work.current) return;
    let job = queued;
    const token = { id: job.id, cancelled: false };
    work.current = token;
    setActiveId(job.id);
    setNotice("");
    setError("");
    function update(phase: Phase, patch: Partial<Job> = {}) {
      return saveJobs(current => current.map(item => item.id === job.id ? changePhase(item, phase, patch) : item));
    }

    try {
      const began = await saveJobs(current => {
        const pending = current.find(item => item.id === queued.id && item.phase === "Queued");
        if (!pending) return current;
        job = pending;
        return current.map(item => item === pending ? changePhase(item, analyzed ? "Downloading" : "Analyzing") : item);
      });
      if (!began) return;
      if (token.cancelled) {
        await update("Cancelled");
        return;
      }
      const found = analyzed ?? await invoke<Media>("analyze", { url: job.url, operationId: job.id });
      if (token.cancelled) {
        await update("Cancelled");
        return;
      }
      const metadata = { title: found.title, platform: found.platform, duration: found.duration };
      if (!await update("Downloading", metadata)) return;
      if (token.cancelled) {
        await update("Cancelled");
        return;
      }
      setActiveProgress(waiting);
      if (job.mode === "m4a" && !supportsM4a(found)) {
        throw Error("This source does not offer an M4A audio stream.");
      }
      if (job.height !== null && !resolutions(found, job.mode).includes(job.height)) {
        throw Error("The selected resolution is unavailable for this output.");
      }

      const progress = new Channel<Update>();
      let processingRecorded = false;
      progress.onmessage = message => {
        if (work.current !== token) return;
        setActiveProgress(message);
        if (!processingRecorded && !message.phase.startsWith("Downloading")) {
          processingRecorded = true;
          void update("Processing");
        }
      };
      const result = await invoke<Completed>("download", {
        url: job.url, mode: job.mode, height: job.height, progress,
        operationId: job.id, destination: job.destination,
      });
      await saveJobs(current => current.filter(item => item.id !== job.id));
      setHistory(current => [result.entry, ...current].slice(0, 100));
      setNotice(result.warning ? "File verified and saved. " + result.warning : "Download verified and saved.");
    } catch (reason) {
      const raw = reason instanceof Error ? reason.message : String(reason);
      if (token.cancelled || raw === "Download cancelled.") {
        await update("Cancelled");
        setNotice("Download cancelled.");
      } else {
        const message = explainError(raw);
        await update("Failed", { error: message });
        setError(message);
      }
    } finally {
      work.current = null;
      setActiveId(null);
      setActiveProgress(null);
      setCancelling(false);
    }
  }, [saveJobs, cookiesFile]);

  useEffect(() => {
    const job = nextJob(jobs, running, busy || selectingFolder || !!work.current);
    if (job) void runJob(job);
    else if (running && !busy && !pending) setRunning(false);
  }, [jobs, running, busy, selectingFolder, pending, runJob]);

  function editUrl(value: string) {
    setUrl(value);
    setMedia(null);
    setPlaylist(null);
    setSelected([]);
    setConfirmPlaylist(false);
    setHeight("");
    setError("");
    setNotice("");
  }

  async function analyze(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || work.current || !url.trim()) return;
    const token = { id: crypto.randomUUID(), cancelled: false };
    work.current = token;
    setAnalyzing(true);
    setMedia(null);
    setPlaylist(null);
    setSelected([]);
    setConfirmPlaylist(false);
    setThumbnailFailed(false);
    setError("");
    setNotice("");
    try {
      if (isPlaylistLink(url)) {
        setPlaylist(await invoke<Playlist>("preview_playlist", { url, operationId: token.id }));
        return;
      }
      const found = await invoke<Media>("analyze", { url, operationId: token.id });
      setMedia(found);
      setHeight("");
      setMode(current => current === "m4a" && !supportsM4a(found) ? "best" : current);
    } catch (reason) {
      setError(explainError(reason));
    } finally {
      work.current = null;
      setAnalyzing(false);
    }
  }

  function explainError(reason: unknown) {
    const message = reason instanceof Error ? reason.message : String(reason);
    if (cookiesFile && /restricts access|sign-in-only|cookies file/i.test(message)) {
      return "The sign-in in the cookies file is missing or expired. Refresh the cookies file in Settings, then try again.";
    }
    return message;
  }

  async function chooseFolder() {
    if (selectingFolder) return;
    setSelectingFolder(true);
    try {
      const selected = await open({ directory: true, multiple: false, title: "Choose a download folder", defaultPath: folder || undefined });
      if (typeof selected === "string") {
        setFolder(await invoke<string>("set_folder", { folder: selected }));
        setError("");
      }
    } catch (reason) {
      setError(String(reason));
    } finally {
      setSelectingFolder(false);
    }
  }

  async function chooseCookies() {
    if (selectingCookies) return;
    setSelectingCookies(true);
    setCookieNotice("");
    setCookieError("");
    try {
      const selected = await open({ multiple: false, title: "Choose cookies file", filters: [{ name: "Cookies text file", extensions: ["txt"] }] });
      if (typeof selected === "string") {
        const saved = await invoke<string | null>("set_cookies_file", { path: selected });
        setCookiesFile(saved ?? "");
        setCookieNotice("Cookies file saved. XEN uses it for links that need a sign-in.");
      }
    } catch (reason) {
      setCookieError(String(reason));
    } finally {
      setSelectingCookies(false);
    }
  }

  async function clearCookies() {
    setCookieNotice("");
    setCookieError("");
    try {
      await invoke("set_cookies_file", { path: null });
      setCookiesFile("");
      setCookieNotice("Cookies file removed.");
    } catch (reason) {
      setCookieError(String(reason));
    }
  }

  function reserved(jobs: Job[]) {
    return jobs.filter(reservesUrl).map(job => job.url);
  }

  async function addBatch(confirmed: boolean) {
    const result = parseBatch(text, reserved(jobs), MAX_JOBS - jobs.length);
    setBatchNote([
      result.invalid ? result.invalid + " invalid link(s)" : "",
      result.duplicates ? result.duplicates + " duplicate(s)" : "",
      result.overflow ? result.overflow + " over the queue limit" : "",
    ].filter(Boolean).join(" · "));
    if (!result.accepted.length) return;
    if (result.accepted.length > CONFIRM_ABOVE && !confirmed) {
      setConfirmBatch(true);
      return;
    }
    const additions = result.accepted.map(link => ({
      id: crypto.randomUUID(), url: link, mode: batchMode, height: null, destination: folder, phase: "Queued" as const,
    }));
    if (!await saveJobs(current => [...current, ...additions])) return;
    setText("");
    setConfirmBatch(false);
    setNotice(additions.length + (additions.length === 1 ? " link added to the queue." : " links added to the queue."));
  }

  async function addPlaylist(confirmed: boolean) {
    const result = parseBatch(selected.join("\n"), reserved(durableJobs.current), MAX_JOBS - durableJobs.current.length);
    if (!result.accepted.length) {
      setError("No selected links fit in the queue or they are already queued.");
      return;
    }
    if (result.accepted.length > CONFIRM_ABOVE && !confirmed) {
      setConfirmPlaylist(true);
      return;
    }
    const wanted = new Set(result.accepted);
    const additions: Job[] = (playlist?.entries ?? []).flatMap(entry => entry.url && wanted.has(entry.url)
      ? [{ id: crypto.randomUUID(), url: entry.url, title: entry.title, duration: entry.duration,
          platform: "YouTube", mode: batchMode, height: null, destination: folder, phase: "Queued" }] : []);
    if (!await saveJobs(current => [...current, ...additions])) return;
    setSelected([]);
    setConfirmPlaylist(false);
    setNotice(additions.length + " playlist entries added. Use Start / resume to run them.");
  }

  async function download(startNow: boolean) {
    if (busy || work.current || selectingFolder || !media || !folder) return;
    const parsed = parseBatch(url, reserved(jobs), MAX_JOBS - jobs.length);
    if (!parsed.accepted.length) {
      setError(parsed.duplicates ? "This link is already in the queue." :
        parsed.overflow ? "Remove a job before adding another." : "Enter a valid public HTTPS link.");
      return;
    }
    const job: Job = {
      id: crypto.randomUUID(), url: parsed.accepted[0], mode, height: height ? Number(height) : null,
      destination: folder, phase: "Queued", title: media.title, platform: media.platform, duration: media.duration,
    };
    if (!await saveJobs(current => [...current, job])) return;
    if (startNow) void runJob(job, media);
    else setNotice("Link added to the queue.");
  }

  async function cancel(id: string) {
    const token = work.current;
    if (!token || token.id !== id) {
      await saveJobs(current => current.map(job => job.id === id && job.phase === "Queued"
        ? changePhase(job, "Cancelled") : job));
      return;
    }
    if (token.cancelled) return;
    token.cancelled = true;
    setCancelling(true);
    try {
      for (let attempt = 0; attempt < 6 && work.current === token; attempt++) {
        if (await invoke<boolean>("cancel_download", { operationId: id })) break;
        await new Promise(resolve => window.setTimeout(resolve, 75));
      }
    } catch (reason) {
      token.cancelled = false;
      setCancelling(false);
      setError(String(reason));
    }
  }

  async function paste() {
    try {
      const content = await invoke<string>("read_clipboard");
      const parsed = parseBatch(content, []);
      if (!parsed.accepted.length) {
        setError("The clipboard contains no valid HTTPS links.");
        return;
      }
      if (tab === "single" && parsed.accepted.length === 1) editUrl(parsed.accepted[0]);
      else {
        setTab("batch");
        setConfirmBatch(false);
        setText(current => [current, ...parsed.accepted].filter(Boolean).join("\n"));
        setError("");
      }
    } catch (reason) {
      setError(String(reason));
    }
  }

  async function openDownload(id: string, reveal: boolean) {
    try {
      await invoke("open_download", { id, reveal });
      setError("");
    } catch (reason) {
      setError(String(reason));
    }
  }

  async function clearHistory() {
    if (work.current || clearing) return;
    setClearing(true);
    try {
      await invoke("clear_history");
      setHistory([]);
      setConfirmClear(false);
      setNotice("Completed history cleared.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setClearing(false);
    }
  }

  return (
    <>

      <header className="masthead shell-header">
        <div className="shell-identity">
          <div className="brand"><img src="/brand/app-icon.svg" alt="" width="36" height="36" />
            <span><strong>XEN</strong><small>Creator Studio</small></span></div>
          <button type="button" className="secondary shell-sidebar-toggle" aria-controls="shell-nav"
            aria-expanded={!sidebarCollapsed} aria-label={sidebarCollapsed ? "Expand side panel" : "Collapse side panel"}
            title={sidebarCollapsed ? "Expand side panel" : "Collapse side panel"} onClick={toggleSidebar}>
            <span aria-hidden="true">{sidebarCollapsed ? "»" : "«"}</span>
          </button>
          <span className="shell-context">
            <strong>{workspace}</strong>
            {workspace === "Studio" && <span title={studioStatus.name}>{studioStatus.name} · {studioStatus.save}</span>}
          </span>
          <a className="skip-link" href={"#" + headings[workspace]}>Skip to workspace</a>
        </div>
        <div className="shell-header-actions">
          <CommandBar />
          <button className="secondary" onClick={() => navigate("Settings")}>Settings</button>
          <details ref={overflow}>
            <summary aria-label="More commands">⋯</summary>
            <div className="shell-overflow">
              <button className="secondary" onClick={() => dispatch("new")}>New project</button>
              <button className="secondary" onClick={() => dispatch("open")}>Open project</button>
              <button className="secondary" onClick={() => dispatch("shortcuts")}>Keyboard shortcuts</button>
              <button className="secondary" onClick={() => dispatch("exit")}>Exit XEN</button>
            </div>
          </details>
        </div>
      </header>
      <JourneyBar current={journeyStep} onStep={goJourneyStep} />
      <div className={"shell-frame" + (sidebarCollapsed ? " sidebar-collapsed" : "")}>
        <nav id="shell-nav" className="shell-nav" aria-label="Workspaces">
          {destinations.map(([destination, icon]) => <button key={destination} type="button" data-workspace={destination}
            title={destination} aria-label={destination}
            aria-current={workspace === destination ? "page" : undefined} onClick={() => navigate(destination)}
            onDragOver={event => {
              if (destination === "Studio" && event.dataTransfer.types.includes(LIBRARY_DRAG)) {
                event.preventDefault();
                event.dataTransfer.dropEffect = "copy";

              }
            }}
            onDrop={event => {
              if (destination !== "Studio" || !event.dataTransfer.types.includes(LIBRARY_DRAG)) return;
              event.preventDefault();
              const ids = readLibraryDrag(event.dataTransfer);
              if (ids) {
                navigate("Studio");
                studioCommands.current?.addLibraryClips(ids);
              }
            }}>
            <span className="nav-icon" aria-hidden="true">{icon}</span><span className="nav-label">{destination}</span>
          </button>)}
        </nav>
        <div className="shell-content">
          <HomePage visible={workspace === "Home"} version={version} route={homeRoute}
            onRoute={route => setHomeRoute(route)}
            onEnter={(destination, target) => {
              if (destination === "Studio") setStudioStep(target === "studio-captions-audio-heading" ? 3 : target === "studio-export-heading" ? 4 : 2);
              if (destination === "Asset Library" && target?.startsWith("asset-source-")) {
                setAssetTabRequest({ tab: target.slice("asset-source-".length), key: Date.now() });
                navigate("Asset Library", "asset-library-heading");
                return;
              }
              navigate(destination, target);
              if (destination === "Studio" && target === "studio-dub-heading") requestAnimationFrame(() => studioCommands.current?.openPanel("translate"));
              if (destination === "Studio" && (target === "styled-captions-heading" || target === "studio-captions-audio-heading")) requestAnimationFrame(() => studioCommands.current?.openPanel("captions"));
            }} />
          <section className="shell-page" aria-labelledby="settings-heading" hidden={workspace !== "Settings"}>
            <h1 id="settings-heading" tabIndex={-1}>Settings</h1>
            <div className="panel shell-info"><AppearanceSettings {...appearance} /></div>
            <div className="panel shell-info"><h2>Download folder</h2>
              <p>{folder || "Loading download folder…"}</p>
              <button className="secondary" disabled={busy || selectingFolder} onClick={chooseFolder}>Choose download folder</button>
            </div>
            <div className="panel shell-info"><h2 id="cookies-heading" tabIndex={-1}>Sign-in cookies (optional)</h2>
              <p>Some posts, such as age-restricted Facebook videos, need a signed-in session. Choose a cookies.txt file in Netscape format, exported from your normal browser with a cookies export extension while signed in to that site. See the COOKIES.md help file in the docs folder for the steps. The file stays on this PC. XEN passes it only to yt-dlp.</p>
              <p title={cookiesFile}>{cookiesFile || "No cookies file selected."}</p>
              <div className="studio-actions">
                <button className="secondary" disabled={selectingCookies} onClick={() => void chooseCookies()}>{cookiesFile ? "Change cookies file" : "Choose cookies file"}</button>
                {cookiesFile && <button className="secondary" disabled={selectingCookies} onClick={() => void clearCookies()}>Remove cookies file</button>}
              </div>
              {cookieNotice && <p role="status">{cookieNotice}</p>}
              {cookieError && <p className="message error" role="alert">{cookieError}</p>}
            </div>
            <div className="panel shell-info"><h2>Clipboard</h2><p>Show the Paste link(s) button in Download.</p>
              <label className="settings-checkbox"><input type="checkbox" checked={clipboard} onChange={event => updateClipboard(event.target.checked)} /> Enable clipboard shortcut</label>
            </div>
            <TubeSettings />
            <ExternalMediaSettings />
            <ToolsSettings />
            {workspace === "Settings" && <AccountSettings />}
            <WorkerDiagnostics />
            <UpdatesSettings status={updateStatus} onStatus={setUpdateStatus} checkRequest={updateCheckRequest} />
          </section>
          <section className="shell-page" aria-labelledby="help-heading" hidden={workspace !== "Help"}>
            <h1 id="help-heading" tabIndex={-1}>Help</h1>
            <div className="panel shell-info" id="help-start" tabIndex={-1}><h2>Getting started</h2>
              <p>In Download, paste an authorized public link and choose Analyze. In Studio, import a video, play it, set the trim start and end, and export an MP4.</p>
              <p>Save a project to reuse its boundaries. After reopening a project, choose its original video when asked.</p>
            </div>
            <div className="panel shell-info" id="help-shortcuts" tabIndex={-1}><h2>Keyboard shortcuts</h2>
              <p><kbd>Ctrl</kbd> + <kbd>N</kbd> New project · <kbd>Ctrl</kbd> + <kbd>I</kbd> Import video · <kbd>Ctrl</kbd> + <kbd>O</kbd> Open project</p>
              <p><kbd>Ctrl</kbd> + <kbd>S</kbd> Save · <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>S</kbd> Save As · <kbd>Ctrl</kbd> + <kbd>E</kbd> Export</p>
              <p><kbd>Ctrl</kbd> + <kbd>K</kbd> Open or close the command bar. It works in every workspace and lists every action in the registry.</p>
              <p>In a trim field, use the Up and Down arrow keys to move by one frame. Use Tab to reach playback and export controls.</p>
            </div>
            <div className="panel shell-info" id="help-privacy" tabIndex={-1}><h2>Privacy</h2>
              <p>Studio uses local videos and keeps the originals read-only. Download connects when you analyze or download a link. The clipboard shortcut reads the clipboard when you choose Paste link(s).</p>
            </div>
            <div className="panel shell-info" id="help-about" tabIndex={-1}><h2>About XEN Creator Studio</h2>
              <img className="brand-lockup" src={"/brand/xen-horizontal-" + appearance.theme + ".svg"} alt="" />
              <p>Version {version} · Windows ARM64 · Tauri and FFmpeg</p>
            </div>
            <ProductNotices />
          </section>
          <MediaLibrary visible={workspace === "Media Library"} />
          <ProjectsWorkspace visible={workspace === "Projects"}
            onOpen={id => {
              navigate("Studio");
              if (id) studioCommands.current?.openRecent(id);
              else studioCommands.current?.run("open");
            }}
            onNew={() => { navigate("Studio"); studioCommands.current?.run("new"); }}
            onTemplate={id => { navigate("Studio"); studioCommands.current?.newFromTemplate(id); }}
            onCustomTemplate={id => { navigate("Studio"); studioCommands.current?.newFromCustom(id); }}
            onImportPackage={() => { navigate("Studio"); studioCommands.current?.run("import-package"); }} />
          <PostWorkspace visible={workspace === "Post"} />
          <AssetLibrary visible={workspace === "Asset Library"} openSource={assetTabRequest} onOpenTool={target => {
            if (target === "Legal Checklist") { openHome("legal"); return; }
            if (target === "Account and Data") { openHome("account"); return; }
            const known = Object.prototype.hasOwnProperty.call(headings, target) && target !== "Admin" && target !== "Home" ? target as Workspace : "Studio";
            navigate(known);
          }} />
          <Tube visible={workspace === "Tube"} onNavigate={destination => navigate(destination)} />
          <AssistantWorkspace visible={workspace === "Assistant"} onNavigate={destination => navigate(destination)} />
          <AdminWorkspace visible={workspace === "Admin"} />
          <StudioWorkspace ref={studioCommands} visible={workspace === "Studio"} onStatus={setStudioStatus} />
          <WorkflowsWorkspace visible={workspace === "Workflows"} onNavigate={destination => navigate(destination)} />
          <main hidden={workspace !== "Download"} aria-labelledby="download-heading">
        <div className="page-heading">
          <h1 id="download-heading" tabIndex={-1}>Download media</h1>
          <div className="folder">
            <div className="folder-text"><strong>Save to</strong><span title={folder}>{folder || "Loading download folder…"}</span></div>
            <button className="secondary" disabled={busy || selectingFolder} onClick={chooseFolder}>Change folder</button>
          </div>
        </div>
        {error && <div className="message error error-actions" role="alert"><span>{error}</span>{error.startsWith("The sign-in in the cookies file") && <button type="button" className="secondary" onClick={() => navigate("Settings", "cookies-heading")}>Refresh cookies file</button>}</div>}
        {notice && <p className="message notice" role="status">{notice}</p>}

        <div className="workspace">
          <div className="intake-column">
            <section className="intake panel" aria-label="Add media">
              <div className="intake-switch" role="group" aria-label="Link entry mode">
                <button type="button" aria-pressed={tab === "single"} onClick={() => setTab("single")}>Single link</button>
                <button type="button" aria-pressed={tab === "batch"} onClick={() => setTab("batch")}>Batch links</button>
              </div>
              {tab === "single" ? <form onSubmit={analyze}>
                <label htmlFor="url">Video link</label>
                <div className="input-row">
                  <input id="url" type="text" inputMode="url" placeholder="https://…" aria-describedby="download-link-help" autoComplete="off" spellCheck={false}
                    value={url} disabled={busy} onChange={(event) => editUrl(event.target.value)} />
                  <button className="primary" type="submit" disabled={busy || !url.trim()}>{analyzing ? "Analyzing…" : isPlaylistLink(url) ? "Preview playlist" : "Analyze"}</button>
                </div>
                <p id="download-link-help" className="inline-note">Use a public HTTPS link you have permission to download.</p>
              </form> : <form onSubmit={(event) => { event.preventDefault(); addBatch(false); }}>
                <label htmlFor="batch">One HTTPS link per line</label>
                <textarea id="batch" maxLength={500000} value={text} placeholder={"https://…\nhttps://…"} spellCheck={false}
                  onChange={event => { setText(event.target.value); setConfirmBatch(false); setBatchNote(""); }} />
                <div className="download-row">
                  <label className="quality">Batch output
                    <select value={batchMode} onChange={event => { setBatchMode(event.target.value as Mode); setConfirmBatch(false); }}>
                      {modes.map(option => <option key={option.value} value={option.value}>
                        {option.label}{option.value === "m4a" ? " when available" : ""}
                      </option>)}
                    </select>
                  </label>
                  <button type="submit" className="primary" disabled={!text.trim() || !folder || confirmBatch}>Add to queue</button>
                </div>
                {batchNote && <p className="inline-note" role="status">{batchNote}</p>}
                {confirmBatch && <div className="confirmation">
                  <p>Add {parseBatch(text, reserved(jobs), MAX_JOBS - jobs.length).accepted.length} links to this session?</p>
                  <button type="button" className="primary" onClick={() => addBatch(true)}>Confirm batch</button>
                  <button type="button" className="secondary" onClick={() => setConfirmBatch(false)}>Back</button>
                </div>}
              </form>}
              <div className="clipboard">
                <label><input type="checkbox" checked={clipboard} onChange={event => {
                  setClipboard(event.target.checked);
                  localStorage.setItem("xen.clipboard", event.target.checked ? "enabled" : "disabled");
                }} /> Clipboard shortcut</label>
                {clipboard && <button type="button" className="secondary" onClick={paste} disabled={tab === "single" && busy}>Paste link(s)</button>}
              </div>
            </section>

            {playlist && tab === "single" && <section className="result playlist" aria-label="Playlist preview">
              <h2>{playlist.title}</h2>
              <p className="inline-note">{playlist.entries.length} entries shown · Preview limit {playlist.limit}</p>
              <ul className="playlist-list">
                {playlist.entries.map((entry, index) => <li key={index}>
                  <label>
                    <input type="checkbox" disabled={!entry.url} checked={!!entry.url && selected.includes(entry.url)}
                      onChange={event => {
                        const link = entry.url;
                        if (!link) return;
                        setConfirmPlaylist(false);
                        setSelected(current => event.target.checked ? [...current, link] : current.filter(item => item !== link));
                      }} />
                    {entry.thumbnail && <img src={entry.thumbnail} alt="" />}
                    <span><strong>{entry.title}</strong><small>{entry.url ? duration(entry.duration) : "Unavailable"}</small></span>
                  </label>
                </li>)}
              </ul>
              <div className="download-row">
                <label className="quality">Playlist output
                  <select value={batchMode} onChange={event => { setBatchMode(event.target.value as Mode); setConfirmPlaylist(false); }}>
                    {modes.map(option => <option key={option.value} value={option.value}>{option.label}{option.value === "m4a" ? " when available" : ""}</option>)}
                  </select>
                </label>
                <button className="primary" disabled={!selected.length || !folder || confirmPlaylist}
                  onClick={() => void addPlaylist(false)}>Add selected ({selected.length})</button>
              </div>
              {confirmPlaylist && <div className="confirmation">
                <p>Add the selected playlist entries to the queue?</p>
                <button className="primary" onClick={() => void addPlaylist(true)}>Confirm selection</button>
                <button className="secondary" onClick={() => setConfirmPlaylist(false)}>Back</button>
              </div>}
            </section>}

            {media && tab === "single" && <section className="result" aria-label="Media and download options">
              <div className="media">
                <div className="thumbnail">
                  {media.thumbnail && !thumbnailFailed
                    ? <img src={media.thumbnail} alt="" referrerPolicy="no-referrer" onError={() => setThumbnailFailed(true)} />
                    : <span aria-hidden="true">▶</span>}
                </div>
                <div className="media-heading">
                  <div className="media-label">{media.platform} <span>•</span> {duration(media.duration)}</div>
                  <h2>{media.title}</h2>
                </div>
              </div>
              <details className="formats">
                <summary>Available formats ({media.formats.length})</summary>
                {media.formats.length > 0 && <div className="format-scroll">
                  <table><thead><tr><th>Resolution</th><th>Container</th><th>Video</th><th>Audio</th></tr></thead>
                    <tbody>{media.formats.map(format => <tr key={JSON.stringify(format)}>
                      <td>{format.height ? format.height + "p" : "—"}</td><td>{format.container.toUpperCase()}</td>
                      <td>{format.videoCodec || "—"}</td><td>{format.audioCodec || "—"}</td>
                    </tr>)}</tbody>
                  </table>
                </div>}
              </details>
              <fieldset disabled={busy}>
                <legend>Output</legend>
                <div className="modes">
                  {modes.filter(option => option.value !== "m4a" || supportsM4a(media)).map(option => <label className="mode" key={option.value}>
                    <input type="radio" name="mode" value={option.value} checked={mode === option.value}
                      onChange={() => { setMode(option.value); setHeight(""); }} />
                    <span><strong>{option.label}</strong><small>{option.description}</small></span>
                  </label>)}
                </div>
                <div className="download-row">
                  <label className="quality" htmlFor="resolution">Resolution
                    <select id="resolution" value={height} onChange={event => setHeight(event.target.value)} disabled={mode === "mp3" || mode === "m4a"}>
                      <option value="">Best available</option>
                      {resolutions(media, mode).map(value => <option key={value} value={value}>{value}p</option>)}
                    </select>
                  </label>
                  <div className="download-actions">
                    <button className="secondary" onClick={() => download(false)} disabled={!folder || selectingFolder}>Add to queue</button>
                    <button className="primary" onClick={() => download(true)} disabled={!folder || selectingFolder} title={mode === "mp3" || mode === "m4a" ? "Download audio" : "Download video"}>
                      Download
                    </button>
                  </div>
                </div>
              </fieldset>
            </section>}
          </div>

          <section className="manager panel" aria-labelledby="manager-heading">
            <div className="section-heading">
              <div><h2 id="manager-heading">Download manager</h2><span className="muted">{pending} queued</span></div>
              {running
                ? <button className="secondary" onClick={() => setRunning(false)}>Pause queue</button>
                : <button className="secondary" disabled={!pending || clearing} onClick={() => setRunning(true)}>Start / resume</button>}
            </div>
            {active && pending > 0 && <p className="queue-help">{running ? "Running one job at a time." : "Queue paused. The active job can finish."}</p>}
            {jobs.length ? <ul className="jobs">{jobs.map(job => <li key={job.id} className="job" data-phase={job.phase}>
              <div className="job-head">
                <strong title={job.url}>{job.title || new URL(job.url).hostname}</strong>
                <span className="status" role={job.id === activeId ? "status" : undefined}>{cancelling && activeId === job.id ? "Cancelling…" : job.phase}</span>
              </div>
              <small className="muted">{[job.platform, job.duration == null ? "" : duration(job.duration), modes.find(item => item.value === job.mode)?.label, job.height ? job.height + "p" : ""].filter(Boolean).join(" · ")}</small>
              <small className="destination" title={job.destination}>{job.destination}</small>
              {job.id === activeId && activeProgress && <div className="progress-box">
                <div className="phase">{activeProgress.phase}</div>
                {activeProgress.phase.startsWith("Downloading") ? progressDetails(activeProgress)
                  : <progress aria-label={activeProgress.phase} />}
              </div>}
              {job.error && <p className="job-error">{job.error}</p>}
              <div className="job-actions">
                {job.phase === "Queued" && <select aria-label={"Output for " + (job.title || job.url)} value={job.mode}
                  onChange={event => void saveJobs(current => current.map(item => item.id === job.id
                    ? { ...item, mode: event.target.value as Mode, height: null } : item))}>
                  {modes.map(option => <option key={option.value} value={option.value}>{option.label}</option>)}
                </select>}
                {reservesUrl(job) && <button className="secondary" disabled={cancelling && activeId === job.id}
                  onClick={() => void cancel(job.id)}>{job.phase === "Queued" ? "Cancel queued" : "Cancel"}</button>}
                {["Failed", "Cancelled", "Interrupted"].includes(job.phase) && <button className="secondary" onClick={async () => {
                  if (await saveJobs(current => retryJob(current, job.id))) setNotice("Retry added to the end of the queue.");
                }}>Retry</button>}
                {activeId !== job.id && <button className="secondary" onClick={() => void saveJobs(current => current.filter(item => item.id !== job.id))}>Remove</button>}
              </div>
            </li>)}</ul> : <div className="empty queue-empty">
              <p>No queued downloads.</p>
              <button className="secondary" onClick={() => {
                setTab("batch");
                requestAnimationFrame(() => document.getElementById("batch")?.focus());
              }}>Add batch links</button>
            </div>}
          </section>
        </div>

        <section className="history" aria-labelledby="history-heading">
          <div className="section-heading">
            <h2 id="history-heading">Completed downloads</h2>
            {history.length > 0 && <button className="secondary" disabled={busy} onClick={() => setConfirmClear(true)}>Clear completed history</button>}
          </div>
          {confirmClear && <div className="confirmation">
            <p>Clear the completed list? Downloaded files stay on disk.</p>
            <button className="primary" disabled={busy} onClick={() => void clearHistory()}>Clear history</button>
            <button className="secondary" onClick={() => setConfirmClear(false)}>Back</button>
          </div>}
          {history.length ? <ul>{history.map(entry => <li key={entry.id}>
            <span className="file-type">{entry.container.toUpperCase()}</span>
            <div className="entry-info"><strong title={entry.path}>{entry.title}</strong>
              <span>{duration(entry.duration)} · {dateFormat.format(new Date(entry.completedAt * 1000))}{entry.size != null ? " · " + bytes(entry.size) : ""}</span>
              <span title={entry.path}>{entry.path}</span>
            </div>
            <div className="actions">
              <button className="secondary" onClick={() => void openDownload(entry.id, false)}>Open file</button>
              <button className="secondary" onClick={() => void openDownload(entry.id, true)}>Show in folder</button>
              {/\.(mp4|m4v|mov|mkv|webm|avi|mts|m2ts)$/i.test(entry.path) && <>
                <button className="secondary" onClick={() => { setError(""); navigate("Studio"); studioCommands.current?.addDownload(entry.id); }}>Edit in Studio</button>
                <button className="secondary" onClick={() => {
                  const progress = new Channel<unknown>();
                  void invoke<{videos:number;skipped:number}|null>("library_import_files", {downloadId:entry.id,progress})
                    .then(result => {if (result?.videos) navigate("Media Library"); else if (result?.skipped) setError("Choose the completed video shown in Download history.");})
                    .catch(reason => setError(String(reason)));
                }}>Add to Media Library</button>
              </>}
            </div>
          </li>)}</ul> : <div className="empty">No completed downloads yet. Verified files appear here with options to open them.</div>}
        </section>
      </main>
        </div>
      </div>
      <footer className="shell-footer" aria-label="Application status">
        <span>{active ? active.phase + " · " + (active.title ?? "Download") : pending ? pending + " queued" : "Downloads idle"}</span>
        <span>Studio · {studioStatus.activity}</span>
        <button className="footer-link" type="button" onClick={() => openHome("privacy")}>Privacy</button>
        <button className="footer-link" type="button" onClick={() => openHome("terms")}>Terms</button>
        <button className="footer-link" type="button" onClick={() => openHome("legal")}>Legal checklist</button>
        <button className="footer-link" type="button" onClick={() => openHome("account")}>Account</button>
        <button className="footer-link" type="button" onClick={() => openHome("about")}>About</button>
        <LocalClock />
        <span className="shell-version">XEN {version}</span>
      </footer>
    </>
  );
}

createRoot(document.getElementById("root")!).render(<App />);

