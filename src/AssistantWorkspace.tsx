import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState, type CSSProperties, type FormEvent, type KeyboardEvent as ReactKeyboardEvent, type PointerEvent as ReactPointerEvent } from "react";

type ToolRun = { tool: string; ok: boolean; summary: string; jobId?: string | null; undoable?: boolean };
type Artifact = { path: string; label: string; kind: string };
type PostDraft = { platform: string; caption: string; hashtags: string; videoPath: string };
type Attachment = { path: string; name: string; kind: string; size: number };
type AttachmentView = Attachment & { preview: string | null };
type ChatMessage = { id: string; role: string; text: string; toolRuns: ToolRun[]; artifacts: Artifact[]; post: PostDraft | null; attachments: Attachment[]; createdAt: number };
type Connector = { id: string; name: string; url: string; enabled: boolean; hasToken: boolean };
type CatalogItem = { name: string; category: string; description: string; url: string; docsUrl: string; tokenHint: string };
type OllamaStatus = { running: boolean; installed: boolean; models: string[]; message: string };
type Provider = {
  id: string; name: string; subtitle: string; description: string; kind: string;
  baseUrl: string; model: string; models: string[]; hasKey: boolean; requiresKey: boolean;
  keyUrl: string | null; available: boolean;
};
type View = {
  enabled: boolean;
  allowDownloads: boolean;
  allowExports: boolean;
  allowBrowserOpen: boolean;
  allowRemoteAi: boolean;
  allowConnectors: boolean;
  hasKey: boolean;
  aiEnabled: boolean;
  selectedProvider: string;
  provider: string;
  providerName: string;
  baseUrl: string;
  model: string;
  providers: Provider[];
  ollama: OllamaStatus;
  connectors: Connector[];
  catalog: CatalogItem[];
  messages: ChatMessage[];
  browser: BrowserState;
  downloadsFolder: string;
  pending: PendingView | null;
  jobs: JobEntry[];
};
type ModelList = { models: string[]; message: string };
type McpTool = { name: string; description: string };
type ConnectorTest = { message: string; tools: McpTool[] };
type ConnectorCall = { message: string; result: string };
type BrowserStep = { key: string; label: string; status: string; detail: string; at: number };
type BrowserState = {
  state: string;
  pendingConfirmation: boolean;
  page: string;
  reelIndex: number;
  reelCount: number;
  currentVideo: string;
  caption: string;
  hashtags: string;
  steps: BrowserStep[];
  message: string;
};
type FacebookPage = { name: string; url: string };
type PreviewAction = {
  action: string; title: string; summary: string; inputs: string[];
  outputFolder: string; outputs: string[]; outputCount: number;
  filesNote: string; estimate: string; undoable: boolean; undoNote: string; warning: string;
};
type PendingView = {
  id: string; createdAt: number; prompt: string; say: string; notes: string[];
  actions: PreviewAction[]; post: PostDraft | null; usedModel: string | null;
};
type JobEntry = {
  id: string; at: number; prompt: string; action: string; actionTitle: string;
  inputs: string[]; outputs: string[]; outputFolder: string; ok: boolean; summary: string;
  undoable: boolean; undoNote: string; undoneAt: number | null; undoSummary: string | null;
};
type LocalPreview =
  | { kind: "post"; prompt: string; post: PostDraft; actions: PreviewAction[] }
  | { kind: "facebook"; prompt: string; actions: PreviewAction[] }
  | { kind: "connector"; prompt: string; connectorId: string; tool: string; args: Record<string, unknown>; actions: PreviewAction[] };

const examplePrompts = [
  "Split the attached video into 5 reels titled \"My Series\" for Facebook",
  "Download a link, then cut it into 30 second episodes for Instagram",
  "Make a season series with S01E01 labels from my video",
];

const IMAGE_EXT = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];
const VIDEO_EXT = ["mp4", "mov", "mkv", "webm", "avi", "m4v", "flv", "wmv"];
const AUDIO_EXT = ["mp3", "wav", "m4a", "aac", "flac", "ogg", "opus"];
const DOC_EXT = ["txt", "md", "json", "csv", "srt", "vtt", "pdf", "doc", "docx"];
const MAX_ATTACHMENTS = 6;

function formatWhen(at: number) {
  try {
    return new Date(at).toLocaleString();
  } catch {
    return String(at);
  }
}

function PreviewActions({ actions }: { actions: PreviewAction[] }) {
  return <ol className="assistant-preview-actions">
    {actions.map((action, index) => <li key={index} className="assistant-preview-action">
      <h3>{index + 1}. {action.title}</h3>
      <p>{action.summary}</p>
      {action.warning && <p className="message error" role="alert">{action.warning}</p>}
      <dl className="assistant-preview-facts">
        <dt>Input</dt>
        <dd>{action.inputs.length > 0 ? action.inputs.join("; ") : "None"}</dd>
        <dt>Output folder</dt>
        <dd>{action.outputFolder || "No folder. This action does not write files."}</dd>
        <dt>Output files</dt>
        <dd>{action.outputs.length > 0
          ? <ul className="assistant-preview-files">{action.outputs.map((file, fileIndex) => <li key={fileIndex}>{file}</li>)}</ul>
          : action.filesNote}</dd>
        <dt>File count</dt>
        <dd>{action.outputCount} {action.outputCount === 1 ? "file" : "files"}{action.outputFolder ? " in " + action.outputFolder : ""}</dd>
        <dt>Estimate</dt>
        <dd>{action.estimate}</dd>
        <dt>Undo</dt>
        <dd>{action.undoable
          ? "Can be undone after it finishes. " + action.undoNote
          : "Cannot be undone. " + action.undoNote}</dd>
      </dl>
    </li>)}
  </ol>;
}

function previewUrl(path: string) {
  try {
    return convertFileSrc(path);
  } catch {
    return "";
  }
}

function formatBytes(size: number) {
  if (size >= 1024 * 1024 * 1024) return (size / (1024 * 1024 * 1024)).toFixed(2) + " GB";
  if (size >= 1024 * 1024) return (size / (1024 * 1024)).toFixed(1) + " MB";
  if (size >= 1024) return Math.max(1, Math.round(size / 1024)) + " KB";
  return size + " B";
}

function kindIcon(kind: string) {
  if (kind === "video") return "🎬";
  if (kind === "image") return "🖼";
  if (kind === "audio") return "♪";
  if (kind === "document") return "▤";
  return "📎";
}

function readSetting(key: string, fallback: boolean) {
  try {
    const value = localStorage.getItem(key);
    return value === null ? fallback : value === "true";
  } catch {
    return fallback;
  }
}

function writeSetting(key: string, value: boolean) {
  try { localStorage.setItem(key, value ? "true" : "false"); } catch { /* ignore */ }
}

function savedFacebookPages(): FacebookPage[] {
  try {
    const raw = localStorage.getItem("xen.post.destinations");
    if (!raw) return [];
    const parsed = JSON.parse(raw) as { accounts?: { facebook?: unknown } };
    const list = parsed?.accounts?.facebook;
    if (!Array.isArray(list)) return [];
    return list
      .filter((item): item is { name: string; url: string } => Boolean(item && typeof item.name === "string" && typeof item.url === "string" && item.name.trim() && item.url.trim()))
      .slice(0, 30)
      .map(item => ({ name: item.name.trim().slice(0, 80), url: item.url.trim().slice(0, 2048) }));
  } catch {
    return [];
  }
}

function readNumber(key: string, fallback: number, min: number, max: number) {
  try {
    const raw = localStorage.getItem(key);
    const value = raw === null ? NaN : Number(raw);
    return Number.isFinite(value) ? Math.min(max, Math.max(min, Math.round(value))) : fallback;
  } catch {
    return fallback;
  }
}

function writeNumber(key: string, value: number) {
  try { localStorage.setItem(key, String(value)); } catch { /* ignore */ }
}

export function AssistantWorkspace({ visible, onNavigate }: { visible: boolean; onNavigate: (destination: "Post") => void }) {
  const [view, setView] = useState<View | null>(null);
  const [tab, setTab] = useState<"chat" | "jobs" | "setup">("chat");
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [smartReframe, setSmartReframe] = useState(false);
  const [reframeBusy, setReframeBusy] = useState(false);
  const [attachments, setAttachments] = useState<AttachmentView[]>([]);
  const [previews, setPreviews] = useState<Record<string, string>>({});
  const [plusOpen, setPlusOpen] = useState(false);
  const [optionsOpen, setOptionsOpen] = useState(false);
  const [sendOnEnter, setSendOnEnter] = useState(() => readSetting("xen.assistant.sendOnEnter", true));
  const [autoPost, setAutoPost] = useState(() => readSetting("xen.assistant.autoPost", false));
  const [setupProvider, setSetupProvider] = useState("freebuff");
  const [setupBase, setSetupBase] = useState("");
  const [setupModel, setSetupModel] = useState("");
  const [setupKey, setSetupKey] = useState("");
  const [setupEnabled, setSetupEnabled] = useState(true);
  const [modelBusy, setModelBusy] = useState("");
  const [connName, setConnName] = useState("");
  const [connUrl, setConnUrl] = useState("");
  const [connToken, setConnToken] = useState("");
  const [editId, setEditId] = useState("");
  const [tests, setTests] = useState<Record<string, ConnectorTest>>({});
  const [toolChoice, setToolChoice] = useState<Record<string, string>>({});
  const [toolArgs, setToolArgs] = useState<Record<string, string>>({});
  const [callResult, setCallResult] = useState<Record<string, string>>({});
  const [connBusy, setConnBusy] = useState("");
  const [pickerBusy, setPickerBusy] = useState(false);
  const [chatSplit, setChatSplit] = useState(() => readNumber("xen.assistant.split", 58, 32, 76));
  const [selectedArtifact, setSelectedArtifact] = useState("");
  const [connDialog, setConnDialog] = useState<CatalogItem | null>(null);
  const [dialogToken, setDialogToken] = useState("");
  const [dialogBusy, setDialogBusy] = useState<"oauth" | "token" | "">("");
  const [dialogTest, setDialogTest] = useState<ConnectorTest | null>(null);
  const [dialogError, setDialogError] = useState("");
  const [browserBusy, setBrowserBusy] = useState<"start" | "confirm" | "cancel" | "">("");
  const [fbOpen, setFbOpen] = useState(false);
  const [fbVideos, setFbVideos] = useState<string[]>([]);
  const [fbCaption, setFbCaption] = useState("");
  const [fbHashtags, setFbHashtags] = useState("");
  const [fbPageChoice, setFbPageChoice] = useState("");
  const [fbPageValue, setFbPageValue] = useState("");
  const [fbPages, setFbPages] = useState<FacebookPage[]>([]);
  const [localPreview, setLocalPreview] = useState<LocalPreview | null>(null);
  const [undoConfirm, setUndoConfirm] = useState("");
  const [undoBusy, setUndoBusy] = useState(false);
  const [clearConfirm, setClearConfirm] = useState(false);
  const [clearBusy, setClearBusy] = useState(false);
  const cancelRestore = useRef<{ text: string; attachments: AttachmentView[] } | null>(null);
  const bottom = useRef<HTMLDivElement>(null);
  const workspaceRef = useRef<HTMLDivElement>(null);

  function providerById(id: string) {
    return view?.providers.find(item => item.id === id);
  }

  function hydrateSetup(next: View, id?: string) {
    const preferred = id ?? (next.selectedProvider !== "auto" && next.selectedProvider !== "builtin" ? next.selectedProvider : "");
    let chosen = preferred && next.providers.some(item => item.id === preferred) ? preferred : "";
    if (!chosen) chosen = next.providers.find(item => item.id === "ollama" && item.models.length > 0)?.id ?? "freebuff";
    const provider = next.providers.find(item => item.id === chosen);
    setSetupProvider(chosen);
    setSetupBase(provider?.baseUrl ?? "");
    setSetupModel(provider?.model ?? provider?.models[0] ?? "");
    setSetupKey("");
    setSetupEnabled(Boolean(next.aiEnabled && next.provider === chosen));
  }

  function adopt(next: View) {
    setView(next);
  }

  async function toggleSmartReframe(enabled: boolean) {
    if (reframeBusy) return;
    setReframeBusy(true);
    setError("");
    try {
      const applied = await invoke<boolean>("smart_reframe_set", { enabled });
      setSmartReframe(applied);
      setNotice(applied
        ? "Smart reframe is on for Studio, captions, clip finder and Assistant reels. Vertical and square follow the subject; wide stays unchanged. Send the request again to update a waiting preview."
        : "Smart reframe is off for all export paths.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setReframeBusy(false);
    }
  }

  useEffect(() => {
    if (!visible) return;
    let live = true;
    setError("");
    setNotice("");
    void invoke<View>("assistant_snapshot")
      .then(next => { if (live) { setView(next); hydrateSetup(next); } })
      .catch((reason: unknown) => { if (live) setError(String(reason)); });
    void invoke<boolean>("smart_reframe_get")
      .then(enabled => { if (live) setSmartReframe(enabled); })
      .catch(() => undefined);
    return () => { live = false; };
  }, [visible]);

  useEffect(() => {
    bottom.current?.scrollIntoView?.({ block: "end" });
  }, [view?.messages.length, busy]);

  function chooseCard(id: string) {
    const nextId = id;
    setSetupProvider(nextId);
    setError("");
    setNotice("");
    if (!view) return;
    if (nextId === "auto" || nextId === "builtin") {
      void pickModel(nextId, "");
      return;
    }
    const provider = view.providers.find(item => item.id === nextId);
    setSetupBase(provider?.baseUrl ?? "");
    setSetupModel(provider?.model ?? provider?.models[0] ?? "");
    setSetupKey("");
    setSetupEnabled(true);
  }

  async function refreshSnapshot() {
    const next = await invoke<View>("assistant_snapshot");
    setView(next);
    return next;
  }

  async function refreshModels() {
    if (modelBusy || !view) return;
    setModelBusy("list");
    setError("");
    setNotice("");
    try {
      const result = await invoke<ModelList>("assistant_list_models", {
        provider: setupProvider,
        baseUrl: setupBase,
        apiKey: setupKey.trim() ? setupKey : null,
      });
      const next = await refreshSnapshot();
      const provider = next.providers.find(item => item.id === setupProvider);
      const models = provider?.models ?? result.models;
      setSetupModel(current => (current && models.includes(current) ? current : (models[0] ?? current)));
      setNotice(result.message);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setModelBusy("");
    }
  }

  async function saveProviderConfig(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_save_config", {
        provider: setupProvider,
        baseUrl: setupBase,
        model: setupModel,
        apiKey: setupKey.trim() ? setupKey : null,
        aiEnabled: setupEnabled,
      });
      setView(next);
      setSetupKey("");
      const provider = next.providers.find(item => item.id === setupProvider);
      setSetupBase(provider?.baseUrl ?? setupBase);
      setSetupModel(provider?.model ?? setupModel);
      setNotice(setupEnabled ? "Saved. New chats will use " + next.providerName + "." : "Saved. The built-in planner stays active until you select a model.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function removeProviderKey() {
    if (busy) return;
    setBusy(true);
    setError("");
    try {
      const next = await invoke<View>("assistant_save_config", {
        provider: setupProvider, baseUrl: setupBase, model: setupModel, apiKey: "", aiEnabled: false,
      });
      setView(next);
      setSetupKey("");
      setNotice("Saved key removed for this provider.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function pickModel(providerId: string, model: string) {
    if (pickerBusy) return;
    setPickerBusy(true);
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_select_model", { provider: providerId, model });
      setView(next);
      if (providerId !== "auto" && providerId !== "builtin") hydrateSetup(next, providerId);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setPickerBusy(false);
    }
  }

  function onPickModel(value: string) {
    if (!value || pickerBusy) return;
    if (value === "auto" || value === "builtin") {
      void pickModel(value, "");
      return;
    }
    const split = value.indexOf("::");
    if (split < 1) return;
    void pickModel(value.slice(0, split), value.slice(split + 2));
  }

  async function attachFiles(mode: "any" | "image" | "video") {
    setPlusOpen(false);
    setError("");
    if (attachments.length >= MAX_ATTACHMENTS) {
      setError("You can attach up to " + MAX_ATTACHMENTS + " files at a time.");
      return;
    }
    try {
      const filters = mode === "image"
        ? [{ name: "Images", extensions: IMAGE_EXT }]
        : mode === "video"
          ? [{ name: "Videos", extensions: VIDEO_EXT }]
          : [{ name: "Media and files", extensions: [...IMAGE_EXT, ...VIDEO_EXT, ...AUDIO_EXT, ...DOC_EXT] }];
      const selected = await open({ multiple: true, title: mode === "image" ? "Attach images" : mode === "video" ? "Attach a video" : "Attach files", filters });
      if (!selected) return;
      const paths = Array.isArray(selected) ? selected : [selected];
      const room = MAX_ATTACHMENTS - attachments.length;
      const picked = paths.slice(0, room);
      if (paths.length > room) setNotice("Only the first " + room + " file(s) were attached.");
      if (picked.length === 0) return;
      const inspected = await invoke<AttachmentView[]>("assistant_inspect_attachments", { paths: picked });
      setAttachments(current => {
        const merged = [...current];
        for (const item of inspected) {
          if (!merged.some(existing => existing.path === item.path)) merged.push(item);
        }
        return merged;
      });
      setPreviews(current => {
        const next = { ...current };
        for (const item of inspected) {
          if (item.preview) next[item.path] = item.preview;
        }
        return next;
      });
    } catch (reason) {
      setError(String(reason));
    }
  }

  function removeAttachment(path: string) {
    setAttachments(current => current.filter(item => item.path !== path));
  }

  async function send(event?: FormEvent<HTMLFormElement>) {
    event?.preventDefault();
    const value = text.trim();
    if ((!value && attachments.length === 0) || busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    setPlusOpen(false);
    setOptionsOpen(false);
    try {
      const paths = attachments.map(item => item.path);
      const next = await invoke<View>("assistant_chat", { text: value, attachments: paths });
      setView(next);
      setSelectedArtifact("");
      if (next.pending) {
        cancelRestore.current = { text: value, attachments };
        setText("");
        setAttachments([]);
        setLocalPreview(null);
        setNotice("Review the preview below. Nothing runs until you click Continue.");
      } else {
        setText("");
        setAttachments([]);
        if (autoPost) {
          const withPost = [...next.messages].reverse().find(message => message.role === "assistant" && message.post);
          if (withPost?.post) requestSendToPost(withPost.post, "Auto-send draft to Post");
        }
      }
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function continuePending() {
    if (busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_continue");
      setView(next);
      cancelRestore.current = null;
      setNotice("Finished. Check the result below, or open the Job log.");
      if (autoPost) {
        const withPost = [...next.messages].reverse().find(message => message.role === "assistant" && message.post);
        if (withPost?.post) requestSendToPost(withPost.post, "Auto-send draft to Post");
      }
    } catch (reason) {
      setError(String(reason));
      try { setView(await invoke<View>("assistant_snapshot")); } catch { /* keep the shown error */ }
    } finally {
      setBusy(false);
    }
  }

  async function cancelPending() {
    if (busy) return;
    setBusy(true);
    setError("");
    try {
      const next = await invoke<View>("assistant_cancel");
      setView(next);
      if (cancelRestore.current) {
        setText(cancelRestore.current.text);
        setAttachments(cancelRestore.current.attachments);
        cancelRestore.current = null;
      }
      setNotice("Canceled. Nothing ran and no files changed.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  function cancelLocalPreview() {
    setLocalPreview(null);
    setNotice("Canceled. Nothing ran and no files changed.");
    setError("");
  }

  async function undoJob(jobId: string) {
    if (undoBusy) return;
    setUndoBusy(true);
    setError("");
    try {
      const next = await invoke<View>("assistant_undo_job", { jobId });
      setView(next);
      setUndoConfirm("");
      const job = next.jobs.find(item => item.id === jobId);
      setNotice(job?.undoSummary ? "Undo: " + job.undoSummary : "Undone.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setUndoBusy(false);
    }
  }

  async function clearJobLog() {
    if (clearBusy) return;
    setClearBusy(true);
    setError("");
    try {
      const next = await invoke<View>("assistant_clear_jobs");
      setView(next);
      setClearConfirm(false);
      setUndoConfirm("");
      setNotice("Cleared the job log.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setClearBusy(false);
    }
  }

  async function openJobFolder(job: JobEntry) {
    setError("");
    if (job.undoneAt) {
      setNotice("This job was undone, so its output folder was removed.");
      return;
    }
    if (!job.outputFolder) {
      setNotice("This job has no output folder to open.");
      return;
    }
    await openPath(job.outputFolder);
  }

  async function logUiAction(prompt: string, action: string, title: string, inputs: string[], ok: boolean, summary: string, undoNote: string) {
    try {
      const next = await invoke<View>("assistant_log_ui_action", {
        prompt, action, title, inputs, outputs: [], ok, summary, undoable: false, undoNote,
      });
      setView(next);
    } catch (reason) {
      setError(String(reason));
    }
  }

  async function newChat() {
    if (busy) return;
    try {
      setView(await invoke<View>("assistant_reset"));
      setAttachments([]);
      setNotice("Started a new chat.");
      setError("");
    } catch (reason) {
      setError(String(reason));
    }
  }

  async function openPath(path: string) {
    setError("");
    try {
      await invoke("assistant_open_path", { path });
    } catch (reason) {
      setError(String(reason));
    }
  }

  async function copyMessage(message: ChatMessage) {
    try {
      await navigator.clipboard.writeText(message.text);
      setNotice("Copied the assistant reply.");
    } catch {
      setError("Could not copy the reply. Select the text and copy it.");
    }
  }

  function openFacebookDialog(message: ChatMessage) {
    const videos = message.artifacts.filter(artifact => artifact.kind === "video").map(artifact => artifact.path);
    if (videos.length === 0 && message.post?.videoPath) videos.push(message.post.videoPath);
    if (videos.length === 0) {
      setError("No reel video is ready in this reply. Make reels or attach a video first.");
      return;
    }
    setFbVideos(videos);
    setFbCaption(message.post?.caption ?? "");
    setFbHashtags(message.post?.hashtags ?? "");
    const pages = savedFacebookPages();
    setFbPages(pages);
    const preferred = pages[0]?.url ?? "";
    setFbPageChoice(preferred);
    setFbPageValue("");
    setFbOpen(true);
    setError("");
    setNotice("");
  }

  async function refreshAfterBrowserError() {
    try {
      setView(await invoke<View>("assistant_snapshot"));
    } catch { /* keep the shown error */ }
  }

  function requestStartFacebookPost() {
    if (browserBusy) return;
    const createPage = fbPageChoice === "__create";
    const customPage = fbPageChoice === "__custom";
    if ((createPage || customPage) && !fbPageValue.trim()) {
      setError(createPage ? "Enter the name of the new Facebook Page." : "Enter a Facebook Page link or name.");
      return;
    }
    const page = createPage || customPage ? fbPageValue.trim() : fbPageChoice || "your current Facebook Page or profile";
    const actions: PreviewAction[] = [{
      action: "publish_facebook",
      title: "Open Chromium and prepare the post",
      summary: `Open Chromium with your Facebook session, upload ${fbVideos.length} reel(s) to ${page} and fill the caption and hashtags. Nothing is published until you click Publish to Facebook in the confirmation step.`,
      inputs: fbVideos.length > 0 ? fbVideos : ["No reel videos chosen"],
      outputFolder: "",
      outputs: [],
      outputCount: 0,
      filesNote: "0 files. This opens Chromium and prepares a post.",
      estimate: "No local files change. A published post is public on Facebook.",
      undoable: false,
      undoNote: "A Post send cannot be undone. XEN cannot remove a published post from Facebook.",
      warning: fbVideos.length === 0 ? "This will fail: No reel videos are ready to post." : "",
    }];
    setError("");
    setNotice("");
    setLocalPreview({ kind: "facebook", prompt: "Post reels with Chromium", actions });
  }

  async function performFacebookStart() {
    if (browserBusy) return;
    const createPage = fbPageChoice === "__create";
    const customPage = fbPageChoice === "__custom";
    if ((createPage || customPage) && !fbPageValue.trim()) {
      setError(createPage ? "Enter the name of the new Facebook Page." : "Enter a Facebook Page link or name.");
      return;
    }
    const page = createPage || customPage ? fbPageValue.trim() : fbPageChoice || null;
    setBrowserBusy("start");
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_facebook_start", {
        videos: fbVideos,
        caption: fbCaption,
        hashtags: fbHashtags,
        page,
        createPage,
      });
      setView(next);
      setFbOpen(false);
      setNotice(next.browser.message);
    } catch (reason) {
      setError(String(reason));
      await refreshAfterBrowserError();
    } finally {
      setBrowserBusy("");
    }
  }

  async function confirmFacebookPost() {
    if (browserBusy) return;
    setBrowserBusy("confirm");
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_facebook_confirm");
      setView(next);
      setNotice(next.browser.message);
    } catch (reason) {
      setError(String(reason));
      await refreshAfterBrowserError();
    } finally {
      setBrowserBusy("");
    }
  }

  async function cancelFacebookPost() {
    if (browserBusy) return;
    setBrowserBusy("cancel");
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_facebook_cancel");
      setView(next);
      setNotice(next.browser.message);
    } catch (reason) {
      setError(String(reason));
      await refreshAfterBrowserError();
    } finally {
      setBrowserBusy("");
    }
  }

  function requestSendToPost(post: PostDraft, prompt?: string) {
    const platforms = ["youtube", "tiktok", "instagram", "facebook", "threads", "x", "snapchat", "linkedin"];
    const platform = platforms.includes(post.platform) ? post.platform : "instagram";
    const actions: PreviewAction[] = [{
      action: "send_to_post",
      title: "Send draft to Post",
      summary: `Open Post with the caption and hashtags for ${platform}. Nothing is published.`,
      inputs: [
        post.videoPath ? "Video: " + post.videoPath : "No video file linked yet",
        "Caption: " + (post.caption || "New video"),
        "Hashtags: " + (post.hashtags || "None"),
      ],
      outputFolder: "",
      outputs: [],
      outputCount: 0,
      filesNote: "0 files. No files change.",
      estimate: "No files change. The draft fills the Post editor.",
      undoable: false,
      undoNote: "A Post send cannot be undone. You can edit or replace the draft in Post.",
      warning: "",
    }];
    setError("");
    setNotice("");
    setLocalPreview({ kind: "post", prompt: prompt ?? "Send the post package to Post", post, actions });
  }

  async function performSendToPost(post: PostDraft, prompt: string) {
    const platforms = ["youtube", "tiktok", "instagram", "facebook", "threads", "x", "snapchat", "linkedin"];
    const platform = platforms.includes(post.platform) ? post.platform : "instagram";
    let drafts: Record<string, { caption: string; hashtags: string; thumbnail: string }> = {};
    try {
      const raw = localStorage.getItem("xen.post.draft");
      const parsed = raw ? JSON.parse(raw) as { drafts?: unknown } : null;
      if (parsed && parsed.drafts && typeof parsed.drafts === "object" && !Array.isArray(parsed.drafts)) {
        drafts = { ...(parsed.drafts as Record<string, { caption: string; hashtags: string; thumbnail: string }>) };
      }
    } catch {
      drafts = {};
    }
    const previous = drafts[platform];
    drafts[platform] = {
      caption: post.caption.slice(0, 63206),
      hashtags: post.hashtags.slice(0, 2000),
      thumbnail: previous?.thumbnail ?? "",
    };
    let ok = true;
    try {
      localStorage.setItem("xen.post.draft", JSON.stringify({ platform, drafts }));
      window.dispatchEvent(new Event("xen-post-draft"));
    } catch {
      ok = false;
    }
    const summary = ok
      ? `Sent the caption and hashtags to Post for ${platform}. Nothing was published.`
      : `The post draft could not be saved. Next step: ${nextStepFor("send_to_post")}`;
    await logUiAction(prompt, "send_to_post", "Send to Post", post.videoPath ? [post.videoPath] : [], ok, summary, "A Post send cannot be undone. Edit the draft or choose a different video in Post if needed.");
    if (ok) {
      setNotice("Draft sent to Post for " + platform + ". Choose the video file there to upload it.");
      setError("");
      onNavigate("Post");
    } else {
      setError(summary);
    }
  }

  function nextStepFor(action: string) {
    if (action === "send_to_post") return "Check that this app can save local data, then try again.";
    if (action === "mcp_call") return "Check the connector in AI and connectors, then try again.";
    return "Check the request and try again.";
  }

  async function continueLocalPreview() {
    if (!localPreview || busy) return;
    const preview = localPreview;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      if (preview.kind === "post") {
        setLocalPreview(null);
        await performSendToPost(preview.post, preview.prompt);
      } else if (preview.kind === "facebook") {
        setLocalPreview(null);
        await performFacebookStart();
      } else {
        const connector = view?.connectors.find(item => item.id === preview.connectorId);
        setLocalPreview(null);
        if (!connector) {
          setError("The connector was not found. Refresh the page and try again.");
        } else {
          await performConnectorRun(connector, preview.tool, preview.args, preview.prompt);
        }
      }
    } finally {
      setBusy(false);
    }
  }

  async function saveConnector(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setConnBusy("save");
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_connector_save", {
        id: editId || null, name: connName, url: connUrl, token: connToken.trim() ? connToken : null,
      });
      adopt(next);
      setConnName(""); setConnUrl(""); setConnToken(""); setEditId("");
      setNotice("Connector saved.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setConnBusy("");
    }
  }

  async function connectorAction(action: "remove" | "toggle" | "test", connector: Connector, enabled?: boolean) {
    setConnBusy(connector.id + action);
    setError("");
    setNotice("");
    try {
      if (action === "remove") {
        adopt(await invoke<View>("assistant_connector_remove", { id: connector.id }));
        setNotice("Connector removed.");
      } else if (action === "toggle") {
        adopt(await invoke<View>("assistant_connector_toggle", { id: connector.id, enabled: Boolean(enabled) }));
      } else {
        const result = await invoke<ConnectorTest>("assistant_connector_test", { id: connector.id });
        setTests(current => ({ ...current, [connector.id]: result }));
        if (result.tools[0]) setToolChoice(current => ({ ...current, [connector.id]: result.tools.some(tool => tool.name === current[connector.id]) ? current[connector.id] : result.tools[0].name }));
        setNotice(result.message);
      }
    } catch (reason) {
      setError(String(reason));
    } finally {
      setConnBusy("");
    }
  }

  function requestRunTool(connector: Connector) {
    const tool = toolChoice[connector.id] ?? tests[connector.id]?.tools[0]?.name ?? "";
    if (!tool) {
      setError("Test this connector first to list its tools.");
      return;
    }
    let args: unknown = {};
    try {
      args = JSON.parse(toolArgs[connector.id] || "{}");
    } catch {
      setError("Tool arguments must be valid JSON, for example {}.");
      return;
    }
    if (!args || typeof args !== "object" || Array.isArray(args)) {
      setError("Tool arguments must be a JSON object.");
      return;
    }
    const parsed = args as Record<string, unknown>;
    const actions: PreviewAction[] = [{
      action: "mcp_call",
      title: "Run connector tool",
      summary: `Call "${tool}" on the connector "${connector.name}".`,
      inputs: [`Connector: ${connector.name}`, `Tool: ${tool}`, `Arguments: ${JSON.stringify(parsed)}`],
      outputFolder: "",
      outputs: [],
      outputCount: 0,
      filesNote: "0 files. This calls a connector, not a local file.",
      estimate: "No local files change. The connector may change data in the connected service.",
      undoable: false,
      undoNote: "A connector call cannot be undone by XEN. Check the connected service if you need to change its data.",
      warning: "",
    }];
    setError("");
    setNotice("");
    setLocalPreview({ kind: "connector", prompt: `Run connector tool ${tool} on ${connector.name}`, connectorId: connector.id, tool, args: parsed, actions });
  }

  async function performConnectorRun(connector: Connector, tool: string, args: Record<string, unknown>, prompt: string) {
    setConnBusy(connector.id + "call");
    setError("");
    try {
      const result = await invoke<ConnectorCall>("assistant_connector_call", { id: connector.id, tool, arguments: args });
      setCallResult(current => ({ ...current, [connector.id]: result.message + "\n\n" + result.result }));
      setNotice(result.message);
      await logUiAction(prompt, "mcp_call", "Run connector tool", [`Connector: ${connector.name}`, `Tool: ${tool}`], true, result.message, "A connector call cannot be undone by XEN. Check the connected service if you need to change its data.");
    } catch (reason) {
      const message = String(reason);
      setError(message);
      const summary = message.replace(/\.\s*$/, "") + ". Next step: " + nextStepFor("mcp_call");
      await logUiAction(prompt, "mcp_call", "Run connector tool", [`Connector: ${connector.name}`, `Tool: ${tool}`], false, summary, "The job failed, so there is nothing to undo.");
    } finally {
      setConnBusy("");
    }
  }

  function useTemplate(item: CatalogItem) {
    setEditId("");
    setConnName(item.name);
    setConnUrl(item.url);
    setConnToken("");
    setNotice(item.tokenHint);
  }

  function updateSplit(value: number) {
    const next = Math.min(76, Math.max(32, Math.round(value)));
    setChatSplit(next);
    writeNumber("xen.assistant.split", next);
  }

  function startSplitDrag(event: ReactPointerEvent<HTMLDivElement>) {
    if (event.button !== 0) return;
    event.preventDefault();
    const rect = workspaceRef.current?.getBoundingClientRect();
    if (!rect || rect.width <= 0) return;
    const move = (moveEvent: PointerEvent) => {
      updateSplit(((moveEvent.clientX - rect.left) / rect.width) * 100);
    };
    const stop = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", stop);
      window.removeEventListener("pointercancel", stop);
      document.body.classList.remove("assistant-resizing");
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", stop);
    window.addEventListener("pointercancel", stop);
    document.body.classList.add("assistant-resizing");
  }

  function onSplitKey(event: ReactKeyboardEvent<HTMLDivElement>) {
    if (event.key === "ArrowLeft") { event.preventDefault(); updateSplit(chatSplit - 4); }
    else if (event.key === "ArrowRight") { event.preventDefault(); updateSplit(chatSplit + 4); }
    else if (event.key === "Home") { event.preventDefault(); updateSplit(32); }
    else if (event.key === "End") { event.preventDefault(); updateSplit(76); }
  }

  async function openLink(url: string) {
    setError("");
    try {
      await invoke("assistant_open_link", { url });
    } catch (reason) {
      setError(String(reason));
    }
  }

  function openConnectorDialog(item: CatalogItem) {
    setEditId("");
    setConnName(item.name);
    setConnUrl(item.url);
    setConnToken("");
    setConnDialog(item);
    setDialogToken("");
    setDialogTest(null);
    setDialogError("");
    setDialogBusy("");
    setError("");
    setNotice(item.tokenHint);
  }

  function closeConnectorDialog() {
    if (dialogBusy !== "") return;
    setConnDialog(null);
    setDialogToken("");
    setDialogTest(null);
    setDialogError("");
  }

  async function testAndShow(id: string) {
    const result = await invoke<ConnectorTest>("assistant_connector_test", { id });
    setTests(current => ({ ...current, [id]: result }));
    if (result.tools[0]) setToolChoice(current => ({ ...current, [id]: result.tools.some(tool => tool.name === current[id]) ? current[id] : result.tools[0].name }));
    setDialogTest(result);
    setNotice(result.message);
  }

  async function signInConnector(connector: Connector) {
    if (connBusy !== "") return;
    setConnBusy(connector.id + "oauth");
    setError("");
    setNotice("Complete the sign-in in your browser. This window waits for the result.");
    try {
      const next = await invoke<View>("assistant_connector_oauth", { id: connector.id, name: connector.name, url: connector.url });
      adopt(next);
      const result = await invoke<ConnectorTest>("assistant_connector_test", { id: connector.id });
      setTests(current => ({ ...current, [connector.id]: result }));
      if (result.tools[0]) setToolChoice(current => ({ ...current, [connector.id]: result.tools.some(tool => tool.name === current[connector.id]) ? current[connector.id] : result.tools[0].name }));
      setNotice(result.message);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setConnBusy("");
    }
  }

  async function connectWithBrowser() {
    if (!connDialog || dialogBusy !== "") return;
    setDialogBusy("oauth");
    setDialogError("");
    setDialogTest(null);
    setError("");
    setNotice("Complete the sign-in in your browser. This window waits for the result.");
    try {
      const targetName = connName.trim() || connDialog.name;
      const targetUrl = connUrl.trim() || connDialog.url;
      const next = await invoke<View>("assistant_connector_oauth", { id: null, name: targetName, url: targetUrl });
      adopt(next);
      const created = [...next.connectors].reverse().find(item => item.name === targetName) ?? next.connectors[next.connectors.length - 1];
      if (created) {
        await testAndShow(created.id);
      } else {
        setNotice("Connector connected.");
      }
    } catch (reason) {
      setDialogError(String(reason));
    } finally {
      setDialogBusy("");
    }
  }

  async function connectWithToken() {
    if (!connDialog || dialogBusy !== "") return;
    if (!dialogToken.trim()) {
      setDialogError("Paste an API token, or use Connect with browser.");
      return;
    }
    setDialogBusy("token");
    setDialogError("");
    setDialogTest(null);
    setError("");
    try {
      const targetName = connName.trim() || connDialog.name;
      const targetUrl = connUrl.trim() || connDialog.url;
      const next = await invoke<View>("assistant_connector_save", { id: null, name: targetName, url: targetUrl, token: dialogToken.trim() });
      adopt(next);
      setDialogToken("");
      setConnToken("");
      const created = [...next.connectors].reverse().find(item => item.name === targetName) ?? next.connectors[next.connectors.length - 1];
      if (created) {
        await testAndShow(created.id);
      } else {
        setNotice("Connector saved.");
      }
    } catch (reason) {
      setDialogError(String(reason));
    } finally {
      setDialogBusy("");
    }
  }

  const artifactEntries = view
    ? view.messages.flatMap(message => message.artifacts.map(artifact => ({ ...artifact, messageId: message.id })))
    : [];
  const activeArtifact = artifactEntries.find(item => item.path === selectedArtifact) ?? artifactEntries[artifactEntries.length - 1] ?? null;
  const latestPostMessage = view ? [...view.messages].reverse().find(message => message.role === "assistant" && message.post) ?? null : null;
  const latestPost = latestPostMessage?.post ?? null;

  const pickerValue = (() => {
    if (!view) return "builtin";
    if (view.selectedProvider === "auto") return "auto";
    if (view.selectedProvider === "builtin") return "builtin";
    return view.selectedProvider + "::" + view.model;
  })();

  const setupInfo = setupProvider === "auto" || setupProvider === "builtin" ? null : providerById(setupProvider);

  return <section className="shell-page assistant-page" aria-labelledby="assistant-heading" hidden={!visible}>
    <div className="assistant-head">
      <div>
        <h1 id="assistant-heading" tabIndex={-1}>XEN Assistant</h1>
        <p className="muted">Your production assistant for this build. Give it a link or a video, tell it what to make, and it runs the local tools for you.</p>
      </div>
      <div className="studio-actions" role="group" aria-label="Assistant tabs">
        <button type="button" className="secondary" aria-pressed={tab === "chat"} onClick={() => setTab("chat")}>Chat</button>
        <button type="button" className="secondary" aria-pressed={tab === "jobs"} onClick={() => setTab("jobs")}>Job log{view && view.jobs.length > 0 ? " (" + view.jobs.length + ")" : ""}</button>
        <button type="button" className="secondary" aria-pressed={tab === "setup"} onClick={() => setTab("setup")}>AI and connectors</button>
      </div>
    </div>

    {view && !view.enabled && <div className="panel shell-info"><p role="alert">The assistant is disabled by the admin. Open Admin → Feature controls to turn it on.</p></div>}
    {error && <p className="message error" role="alert">{error}</p>}
    {notice && <p role="status" className="assistant-notice">{notice}</p>}

    {tab === "chat" && view && view.enabled && <>
      <div className="assistant-statusbar">
        <span className={"assistant-pill " + (view.aiEnabled ? "on" : "")}>
          {view.aiEnabled ? view.providerName + ": " + view.model : "Built-in local planner"}
        </span>
        <label className="assistant-picker-label">Model
          <select className="assistant-model-picker" value={pickerValue} disabled={pickerBusy || busy} onChange={event => onPickModel(event.target.value)} aria-label="Choose chat model">
            <option value="auto">Automatic (use Ollama when installed)</option>
            <option value="builtin">Built-in local planner (no model)</option>
            {view.providers.map(provider => {
              const options = [...provider.models];
              if (provider.model && !options.includes(provider.model)) options.unshift(provider.model);
              const blocked = provider.id === "ollama" ? options.length === 0 : (provider.requiresKey && !provider.hasKey);
              return <optgroup key={provider.id} label={provider.name}>
                {blocked && <option value={provider.id + "::"} disabled>{provider.id === "ollama" ? "No Ollama models detected" : "Add API key in AI and connectors"}</option>}
                {options.map(model => <option key={model} value={provider.id + "::" + model}>{model}</option>)}
              </optgroup>;
            })}
          </select>
        </label>
        <span>Downloads: {view.allowDownloads ? "on" : "off"} · Exports: {view.allowExports ? "on" : "off"} · Browser: {view.allowBrowserOpen ? "on" : "off"}</span>
        <label className="settings-checkbox" title="One shared setting for Studio exports, captions, clip finder and Assistant reels. Vertical and square only; wide stays unchanged.">
          <input type="checkbox" checked={smartReframe} disabled={busy || reframeBusy} onChange={event => void toggleSmartReframe(event.target.checked)} />
          Smart reframe
        </label>
        <button type="button" className="secondary" disabled={busy || view.messages.length === 0} onClick={() => void newChat()}>New chat</button>
      </div>
      <div className="assistant-workspace" ref={workspaceRef} style={{ "--assistant-split": chatSplit + "%" } as CSSProperties}>
      <div className="assistant-chat-pane">
      <div className="assistant-chat" aria-live="polite">
        {view.messages.length === 0 && <div className="assistant-empty">
          <h2>What should we make?</h2>
          <p>Paste a link, attach a file, or type a local video path and say what you want. For example:</p>
          <ul>
            <li>“Download https://… then split it into 5 reels for Facebook”</li>
            <li>“Take "C:\Videos\movie.mp4" and make 30 second episodes titled "My Series"”</li>
            <li>“Split my video into a season with S01E01 labels and 4 episodes per season”</li>
            <li>“Open the Facebook upload page”</li>
            <li>“Split the attached video into 3 reels and post them to Facebook”</li>
          </ul>
          <p className="muted">Default clips are vertical 9:16 MP4s saved under Downloads → XEN Assistant. Models are optional; the built-in planner works with no key.</p>
        </div>}
        {view.messages.map(message => <article key={message.id} className={"assistant-message " + message.role}>
          <header>{message.role === "user" ? "You" : "XEN Assistant"}
            {message.role === "assistant" && <button type="button" className="assistant-copy" onClick={() => void copyMessage(message)}>Copy</button>}
          </header>
          {message.attachments?.length > 0 && <div className="assistant-message-attachments">
            {message.attachments.map((item, index) => <div key={item.path + index} className="assistant-attachment-chip">
              {item.kind === "image" && previews[item.path] && <img src={previews[item.path]} alt={item.name} />}
              <span>{kindIcon(item.kind)} {item.name} <small>{item.kind} · {formatBytes(item.size)}</small></span>
            </div>)}
          </div>}
          {message.text && <p className="assistant-text">{message.text}</p>}
          {message.toolRuns.length > 0 && <div className="assistant-tools">
            {message.toolRuns.map((run, index) => <div key={index} className={"assistant-tool " + (run.ok ? "ok" : "fail")}>
              <span>{run.tool}: {run.summary}</span>
              {run.jobId && run.undoable && !(view.jobs.find(job => job.id === run.jobId)?.undoneAt) && <span className="assistant-tool-undo">
                {undoConfirm === run.jobId ? <>
                  <button type="button" className="primary" disabled={undoBusy} onClick={() => void undoJob(run.jobId as string)}>{undoBusy ? "Undoing…" : "Confirm undo"}</button>
                  <button type="button" className="secondary" disabled={undoBusy} onClick={() => setUndoConfirm("")}>Keep files</button>
                </> : <button type="button" className="secondary" disabled={undoBusy} onClick={() => setUndoConfirm(run.jobId as string)}>Undo</button>}
              </span>}
            </div>)}
          </div>}
          {message.artifacts.length > 0 && <div className="assistant-artifacts">
            {message.artifacts.map((artifact, index) => <div key={index} className={"assistant-artifact" + (activeArtifact?.path === artifact.path ? " selected" : "")}>
              <div className="assistant-artifact-row">
                <span><strong>{kindIcon(artifact.kind)} {artifact.label}</strong><small>{artifact.kind} · {artifact.path}</small></span>
                <div className="studio-actions">
                  <button type="button" className="secondary" onClick={() => setSelectedArtifact(artifact.path)}>Preview</button>
                  <button type="button" className="secondary" onClick={() => void openPath(artifact.path)}>{artifact.kind === "folder" ? "Open folder" : "Show file"}</button>
                </div>
              </div>
            </div>)}
          </div>}
          {message.post && <div className="assistant-post">
            <p><strong>Post package</strong> · {message.post.platform}</p>
            <p>{message.post.caption}</p>
            <p className="muted">{message.post.hashtags}</p>
            <div className="studio-actions">
              <button type="button" className="primary" onClick={() => requestSendToPost(message.post as PostDraft)}>Send to Post</button>
              {message.post.platform === "facebook" && <button type="button" className="secondary" disabled={browserBusy !== "" || view.browser.pendingConfirmation} onClick={() => openFacebookDialog(message)}>Post reels with Chromium</button>}
              {message.post.videoPath && <button type="button" className="secondary" onClick={() => void openPath(message.post!.videoPath)}>Show video file</button>}
            </div>
          </div>}
        </article>)}
        {view.pending && <article className="assistant-message assistant pending-message" data-testid="assistant-pending-message">
          <header>XEN Assistant</header>
          <p>{view.pending.say || "The assistant prepared a preview for this request."}</p>
          <p className="assistant-pending-line">{view.pending.notes.length > 0
            ? "Pending: the answer has a problem to fix before it can run."
            : "Pending: review the preview below, then click Continue or Cancel."}</p>
        </article>}
        {error && <article className="assistant-message assistant failed-line" role="alert"><p>Could not answer: {error}</p></article>}
        {busy && <p className="assistant-working" role="status">Working on your request…</p>}
        <div ref={bottom} />
      </div>
      {view.pending && <div className="assistant-preview-card panel" role="region" aria-label="Action preview">
        <h2>Preview: nothing has run yet</h2>
        <p className="muted">Request: {view.pending.prompt}</p>
        {view.pending.say && <p className="pending-say-note">The reply above is pending your decision.</p>}
        {view.pending.notes.map((note, index) => <p key={index} className="message error" role="alert">{note}</p>)}
        <PreviewActions actions={view.pending.actions} />
        <p className="muted">Continue runs these actions now. Cancel leaves every file and setting unchanged.</p>
        <div className="studio-actions">
          <button type="button" className="primary" disabled={busy} onClick={() => void continuePending()}>{busy ? "Working…" : "Continue"}</button>
          <button type="button" className="secondary" disabled={busy} onClick={() => void cancelPending()}>Cancel</button>
        </div>
      </div>}
      {localPreview && <div className="assistant-preview-card panel" role="region" aria-label="Action preview">
        <h2>Preview: nothing has run yet</h2>
        <p className="muted">Request: {localPreview.prompt}</p>
        <PreviewActions actions={localPreview.actions} />
        <p className="muted">Continue runs this action now. Cancel leaves every file and setting unchanged.</p>
        <div className="studio-actions">
          <button type="button" className="primary" disabled={busy || browserBusy !== "" || connBusy !== ""} onClick={() => void continueLocalPreview()}>{busy || browserBusy !== "" || connBusy !== "" ? "Working…" : "Continue"}</button>
          <button type="button" className="secondary" disabled={busy || browserBusy !== "" || connBusy !== ""} onClick={cancelLocalPreview}>Cancel</button>
        </div>
      </div>}
      {view.browser && view.browser.steps.length > 0 && <div className={"assistant-browser panel" + (view.browser.pendingConfirmation ? " pending" : "")} aria-label="Facebook browser steps">
        <div className="assistant-browser-head">
          <h2>Facebook browser</h2>
          <span className={"assistant-browser-state " + view.browser.state}>{view.browser.state.replaceAll("_", " ")}</span>
        </div>
        <p className="assistant-browser-message" role="status">{view.browser.message}</p>
        {view.browser.page && <p className="muted assistant-browser-page">Page: {view.browser.page}{view.browser.reelCount > 0 ? " · Reel " + view.browser.reelIndex + " of " + view.browser.reelCount : ""}</p>}
        <ol className="assistant-browser-steps">
          {view.browser.steps.map(step => <li key={step.key} className={"assistant-browser-step " + step.status}>
            <strong>{step.label}</strong>
            <span>{step.detail}</span>
          </li>)}
        </ol>
        {view.browser.pendingConfirmation && <div className="assistant-browser-confirm">
          <p><strong>Publishing needs your confirmation.</strong> Nothing is posted until you choose Publish to Facebook.</p>
          <div className="studio-actions">
            <button type="button" className="primary" disabled={browserBusy !== ""} onClick={() => void confirmFacebookPost()}>{browserBusy === "confirm" ? "Publishing…" : "Publish to Facebook"}</button>
            <button type="button" className="secondary" disabled={browserBusy !== ""} onClick={() => void cancelFacebookPost()}>{browserBusy === "cancel" ? "Canceling…" : "Cancel"}</button>
          </div>
        </div>}
      </div>}
      <form className="assistant-composer" onSubmit={event => void send(event)}>
        <label htmlFor="assistant-input">Ask XEN Assistant</label>
        {attachments.length > 0 && <div className="assistant-composer-attachments" aria-label="Attached files">
          {attachments.map(item => <div key={item.path} className="assistant-attachment-chip">
            {item.preview && item.kind === "image" && <img src={item.preview} alt={item.name} />}
            <span>{kindIcon(item.kind)} {item.name} <small>{item.kind} · {formatBytes(item.size)}</small></span>
            <button type="button" className="assistant-chip-remove" aria-label={"Remove " + item.name} disabled={busy} onClick={() => removeAttachment(item.path)}>×</button>
          </div>)}
        </div>}
        <textarea id="assistant-input" value={text} maxLength={8000} disabled={busy} rows={3}
          placeholder="Example: Download https://... then make 5 Facebook reels called Zoo Reel. Attach a file with +."
          onChange={event => setText(event.target.value)}
          onKeyDown={event => {
            if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
            if (sendOnEnter || event.ctrlKey || event.metaKey) {
              event.preventDefault();
              void send();
            }
          }} />
        <div className="assistant-composer-row">
          <div className="assistant-toolbar">
            <div className="assistant-tool">
              <button type="button" className="secondary assistant-plus" aria-label="Attach files" aria-expanded={plusOpen} disabled={busy}
                onClick={() => { setPlusOpen(open => !open); setOptionsOpen(false); }}>+</button>
              {plusOpen && <div className="assistant-popover" role="menu" aria-label="Upload tools">
                <button type="button" role="menuitem" onClick={() => void attachFiles("any")}>📎 Upload files<span>Video, image, audio or document</span></button>
                <button type="button" role="menuitem" onClick={() => void attachFiles("image")}>🖼 Upload image<span>PNG, JPG, WebP, GIF</span></button>
                <button type="button" role="menuitem" onClick={() => void attachFiles("video")}>🎬 Upload video<span>MP4, MOV, MKV, WebM</span></button>
              </div>}
            </div>
            <div className="assistant-tool">
              <button type="button" className="secondary" aria-expanded={optionsOpen} onClick={() => { setOptionsOpen(open => !open); setPlusOpen(false); }}>Send options</button>
              {optionsOpen && <div className="assistant-popover assistant-options" role="group" aria-label="Send options">
                <label className="assistant-check"><input type="checkbox" checked={sendOnEnter} onChange={event => { setSendOnEnter(event.target.checked); writeSetting("xen.assistant.sendOnEnter", event.target.checked); }} /> Send on Enter <small>Off: press Ctrl+Enter to send. Shift+Enter always adds a new line.</small></label>
                <label className="assistant-check"><input type="checkbox" checked={autoPost} onChange={event => { setAutoPost(event.target.checked); writeSetting("xen.assistant.autoPost", event.target.checked); }} /> Auto-send draft to Post <small>Open Post with the caption and hashtags after a reply that has a post package.</small></label>
              </div>}
            </div>
          </div>
          {view.messages.length === 0 && <div className="assistant-chips">
            {examplePrompts.map(prompt => <button key={prompt} type="button" className="secondary" disabled={busy} onClick={() => setText(prompt)}>{prompt}</button>)}
          </div>}
          <button type="submit" className="primary" disabled={busy || (!text.trim() && attachments.length === 0)}>{busy ? "Working…" : "Send"}</button>
        </div>
      </form>
      </div>
      <div className="assistant-splitter" role="separator" aria-orientation="vertical" aria-label="Resize chat and preview"
        aria-valuemin={32} aria-valuemax={76} aria-valuenow={chatSplit} tabIndex={0}
        title="Drag to resize chat and preview. Use arrow keys to adjust."
        onPointerDown={startSplitDrag} onKeyDown={onSplitKey}
        onDoubleClick={() => updateSplit(58)}>
        <span aria-hidden="true">⋮</span>
      </div>
      <aside className="assistant-preview panel" aria-label="Preview">
        <div className="assistant-preview-head">
          <h2>Preview</h2>
          {artifactEntries.length > 1 && <select aria-label="Choose preview" value={activeArtifact?.path ?? ""} onChange={event => setSelectedArtifact(event.target.value)}>
            {artifactEntries.map((item, index) => <option key={item.path + index} value={item.path}>{item.label}</option>)}
          </select>}
        </div>
        {activeArtifact ? <>
          <div className="assistant-preview-stage">
            {activeArtifact.kind === "video" && <video key={activeArtifact.path} controls preload="metadata" src={previewUrl(activeArtifact.path)} aria-label={"Preview of " + activeArtifact.label} />}
            {activeArtifact.kind === "image" && <img key={activeArtifact.path} src={previewUrl(activeArtifact.path)} alt={activeArtifact.label} />}
            {activeArtifact.kind === "audio" && <audio key={activeArtifact.path} controls preload="metadata" src={previewUrl(activeArtifact.path)} aria-label={"Preview of " + activeArtifact.label} />}
            {!["video", "image", "audio"].includes(activeArtifact.kind) && <div className="assistant-preview-empty"><span aria-hidden="true">▤</span><p>{activeArtifact.label} is ready.</p></div>}
          </div>
          <div className="assistant-preview-meta">
            <strong>{kindIcon(activeArtifact.kind)} {activeArtifact.label}</strong>
            <small>{activeArtifact.kind} · {activeArtifact.path}</small>
          </div>
          <div className="studio-actions">
            <button type="button" className="secondary" onClick={() => void openPath(activeArtifact.path)}>{activeArtifact.kind === "folder" ? "Open folder" : "Show file"}</button>
            {artifactEntries.length > 1 && <span className="muted">Use the list in chat to preview another result.</span>}
          </div>
        </> : <div className="assistant-preview-empty">
          <span aria-hidden="true">▶</span>
          <p>No preview yet. Results such as reels, audio or images show here beside the chat. Drag the divider to resize the panes.</p>
        </div>}
        {latestPost && <div className="assistant-post assistant-preview-post">
          <p><strong>Latest post package</strong> · {latestPost.platform}</p>
          <p>{latestPost.caption}</p>
          <p className="muted">{latestPost.hashtags}</p>
          <div className="studio-actions">
            <button type="button" className="primary" onClick={() => requestSendToPost(latestPost)}>Send to Post</button>
            {latestPost.platform === "facebook" && latestPostMessage && <button type="button" className="secondary" disabled={browserBusy !== "" || view.browser.pendingConfirmation} onClick={() => openFacebookDialog(latestPostMessage)}>Post reels with Chromium</button>}
          </div>
        </div>}
      </aside>
      </div>
    </>}

    {tab === "jobs" && view && <>
      <div className="assistant-jobs-head">
        <p className="muted">Every assistant job on this PC, newest first. XEN keeps the latest 100 jobs. Click a job line to open its output folder. Undo asks for one confirm.</p>
        <div className="studio-actions">
          {clearConfirm ? <>
            <button type="button" className="primary" disabled={clearBusy} onClick={() => void clearJobLog()}>{clearBusy ? "Clearing…" : "Confirm clear"}</button>
            <button type="button" className="secondary" disabled={clearBusy} onClick={() => setClearConfirm(false)}>Keep log</button>
          </> : <button type="button" className="secondary" disabled={busy || view.jobs.length === 0} onClick={() => setClearConfirm(true)}>Clear job log</button>}
        </div>
      </div>
      {view.jobs.length === 0
        ? <div className="panel"><p>No jobs yet. Send a request in Chat, check the preview, then click Continue. The finished job appears here.</p></div>
        : <ul className="assistant-jobs">
          {view.jobs.map(job => <li key={job.id} className={"assistant-job " + (job.ok ? "ok" : "fail")}>
            <button type="button" className="assistant-job-main" onClick={() => void openJobFolder(job)} title={job.outputFolder ? "Open output folder: " + job.outputFolder : "This job has no output folder"}>
              <span className="assistant-job-top">
                <strong>{job.actionTitle}</strong>
                <span className={"assistant-job-state " + (job.ok ? "ok" : "fail")}>{job.ok ? "Success" : "Failed"}</span>
                <span className="muted">{formatWhen(job.at)}</span>
              </span>
              <span><b>Prompt:</b> {job.prompt}</span>
              <span><b>Action:</b> {job.action}</span>
              <span><b>Inputs:</b> {job.inputs.length > 0 ? job.inputs.join("; ") : "None"}</span>
              <span><b>Outputs:</b> {job.outputs.length > 0 ? job.outputs.join("; ") : "No files created"}{job.outputFolder ? " · Folder: " + job.outputFolder : ""}</span>
              <span><b>Result:</b> {job.summary}</span>
              {job.undoneAt && <span><b>Undo:</b> {job.undoSummary || "Undone."} ({formatWhen(job.undoneAt)})</span>}
              {!job.undoable && !job.undoneAt && <span className="muted"><b>Undo:</b> Cannot be undone. {job.undoNote}</span>}
            </button>
            {job.undoable && !job.undoneAt && <div className="assistant-job-undo">
              {undoConfirm === job.id ? <>
                <button type="button" className="primary" disabled={undoBusy} onClick={() => void undoJob(job.id)}>{undoBusy ? "Undoing…" : "Confirm undo"}</button>
                <button type="button" className="secondary" disabled={undoBusy} onClick={() => setUndoConfirm("")}>Keep files</button>
              </> : <button type="button" className="secondary" disabled={undoBusy} onClick={() => setUndoConfirm(job.id)}>Undo</button>}
            </div>}
          </li>)}
        </ul>}
    </>}

    {tab === "setup" && view && <>
      <div className="panel admin-panel assistant-setup">
        <h2>Models (optional)</h2>
        <p>The built-in local planner works with no key and no model. Models add freer planning and image understanding. Pick one below, or leave the automatic choice. You can switch models at any time from the picker in Chat.</p>
        <p className="muted">When a model is selected, your prompt and attachment details are sent to that provider. The built-in planner keeps everything on this PC.</p>
        <div className="assistant-provider-grid" role="group" aria-label="Model providers">
          <div className={"assistant-provider-card" + (view.selectedProvider === "auto" ? " active" : "")}>
            <strong>Automatic</strong><small>Best available</small>
            <p>Uses an installed Ollama model when no paid API is set up. Falls back to the built-in planner.</p>
            <span className="muted">{view.provider === "ollama" && view.selectedProvider === "auto" ? "Using Ollama: " + view.model : "Built-in planner is active"}</span>
            <button type="button" className="secondary" disabled={pickerBusy} onClick={() => void pickModel("auto", "")}>Use automatic</button>
          </div>
          <div className={"assistant-provider-card" + (view.selectedProvider === "builtin" ? " active" : "")}>
            <strong>Built-in local planner</strong><small>No key, no model</small>
            <p>Rule-based planner for downloads, reel splits, labels, captions, folder and browser actions. Works offline.</p>
            <span className="muted">Always available</span>
            <button type="button" className="secondary" disabled={pickerBusy} onClick={() => void pickModel("builtin", "")}>Use built-in</button>
          </div>
          {view.providers.map(provider => <div key={provider.id} className={"assistant-provider-card" + (setupProvider === provider.id ? " active" : "")}>
            <strong>{provider.name}</strong><small>{provider.subtitle}</small>
            <p>{provider.description}</p>
            <span className="muted">
              {provider.id === "ollama" ? view.ollama.message : provider.hasKey ? "API key saved" : provider.requiresKey ? "API key needed" : "API key optional"}
              {provider.id !== "ollama" && provider.models.length > 0 ? " · " + provider.models.length + " model(s)" : ""}
            </span>
            <button type="button" className="secondary" onClick={() => chooseCard(provider.id)}>Configure</button>
          </div>)}
        </div>
      </div>

      <div className="panel admin-panel assistant-setup">
        {setupProvider === "ollama" ? <>
          <h2>Ollama (local models)</h2>
          <p>{view.ollama.message}</p>
          <form className="admin-form assistant-form" onSubmit={saveProviderConfig}>
            <label>Base URL<input type="url" value={setupBase || "http://127.0.0.1:11434/v1"} maxLength={300}
              onChange={event => setSetupBase(event.target.value)} /></label>
            <label>Model
              {setupInfo && setupInfo.models.length > 0
                ? <select value={setupModel} onChange={event => setSetupModel(event.target.value)}>
                    {setupInfo.models.map(model => <option key={model} value={model}>{model}</option>)}
                  </select>
                : <input type="text" value={setupModel} maxLength={160} placeholder="Start Ollama, then Load models"
                    onChange={event => setSetupModel(event.target.value)} />}
            </label>
            <p className="muted">Installed models are detected from the local Ollama server. No API key is used. Current status: {view.ollama.running ? "running" : view.ollama.installed ? "installed, not running" : "not found"}.</p>
            <div className="studio-actions">
              <button type="button" className="secondary" disabled={modelBusy !== ""} onClick={() => void refreshModels()}>{modelBusy ? "Checking…" : "Load models"}</button>
              <button type="submit" className="primary" disabled={busy || !setupModel}>Use this Ollama model</button>
            </div>
          </form>
        </> : setupProvider === "auto" || setupProvider === "builtin" ? <>
          <h2>{setupProvider === "auto" ? "Automatic model choice" : "Built-in local planner"}</h2>
          <p>{setupProvider === "auto"
            ? "The assistant checks for Ollama on this PC. If an installed Ollama model is found, it uses that model automatically. Otherwise the built-in planner runs. You can also pick any provider card above."
            : "The built-in planner is always available and needs no API key. It handles downloads, split reels, labels, captions, folder and browser actions."}</p>
        </> : setupInfo && <>
          <h2>{setupInfo.name}</h2>
          <p>{setupInfo.description}</p>
          {setupInfo.id === "ollama" ? null : <>
            <form className="admin-form assistant-form" onSubmit={saveProviderConfig}>
              <label>Base URL<input type="url" value={setupBase} maxLength={300} placeholder={setupInfo.id === "custom" ? "https://example.com/v1" : undefined}
                onChange={event => setSetupBase(event.target.value)} required /></label>
              <label>API key {setupInfo.hasKey ? "(saved with Windows protection)" : setupInfo.requiresKey ? "(required)" : "(optional)"}
                <input type="password" value={setupKey} maxLength={512} autoComplete="off"
                  placeholder={setupInfo.hasKey ? "Leave blank to keep the saved key" : "Paste your API key"}
                  onChange={event => setSetupKey(event.target.value)} /></label>
              {setupInfo.keyUrl && <p className="muted">Create a key at <span className="assistant-url">{setupInfo.keyUrl}</span></p>}
              <label>Model
                {setupInfo.models.length > 0 && <select value={setupInfo.models.includes(setupModel) ? setupModel : ""} onChange={event => { if (event.target.value) setSetupModel(event.target.value); }}>
                  <option value="">Choose from {setupInfo.models.length} loaded model(s)…</option>
                  {setupInfo.models.map(model => <option key={model} value={model}>{model}</option>)}
                </select>}
              </label>
              <label>Or type a model name
                <input type="text" value={setupModel} maxLength={160} placeholder="Model ID"
                  onChange={event => setSetupModel(event.target.value)} />
              </label>
              <label className="assistant-check"><input type="checkbox" checked={setupEnabled} onChange={event => setSetupEnabled(event.target.checked)} /> Use this provider for chats</label>
              <div className="studio-actions">
                <button type="button" className="secondary" disabled={modelBusy !== ""} onClick={() => void refreshModels()}>{modelBusy ? "Loading…" : "Load models"}</button>
                <button type="submit" className="primary" disabled={busy || (setupEnabled && !setupModel.trim())}>Save and use</button>
                {setupInfo.hasKey && <button type="button" className="secondary danger-button" disabled={busy} onClick={() => void removeProviderKey()}>Remove saved key</button>}
              </div>
            </form>
          </>}
        </>}
      </div>

      <div className="panel admin-panel assistant-setup">
        <h2>Connectors and MCP tools</h2>
        <p>Add a remote MCP server with a bearer token. Test it to list tools, then run any tool with JSON arguments. The assistant can also call enabled connectors when a model is active.</p>
        {!view.allowConnectors && <p role="alert">Connectors are disabled by the admin.</p>}
        {view.allowConnectors && <>
          <div className="assistant-catalog">
            {view.catalog.map(item => <div key={item.name} className="assistant-catalog-card">
              <strong>{item.name}</strong><small>{item.category}</small>
              <p>{item.description}</p>
              <small>{item.url}</small>
              <div className="studio-actions">
                <button type="button" className="primary" onClick={() => openConnectorDialog(item)}>Connect {item.name}</button>
                <button type="button" className="secondary" onClick={() => void openLink(item.docsUrl)}>Open page</button>
              </div>
            </div>)}
          </div>
          <form id="assistant-connector-form" className="admin-form assistant-form" onSubmit={saveConnector}>
            <h3>{editId ? "Edit connector" : "Add a connector"}</h3>
            <label>Name<input type="text" value={connName} maxLength={60} required placeholder="WaveSpeedAI"
              onChange={event => setConnName(event.target.value)} /></label>
            <label>MCP server URL<input type="url" value={connUrl} maxLength={500} required placeholder="https://…/mcp"
              onChange={event => setConnUrl(event.target.value)} /></label>
            <label>Token (optional) <input type="password" value={connToken} maxLength={4096} autoComplete="off"
              placeholder={editId ? "Leave blank to keep the saved token" : "Bearer token"}
              onChange={event => setConnToken(event.target.value)} /></label>
            <div className="studio-actions">
              <button type="submit" className="primary" disabled={connBusy !== ""}>Save connector</button>
              {editId && <button type="button" className="secondary" onClick={() => { setEditId(""); setConnName(""); setConnUrl(""); setConnToken(""); }}>Cancel</button>}
            </div>
          </form>
          <h3>Saved connectors</h3>
          {view.connectors.length === 0 && <p className="muted">No connectors yet. Pick a template above or add your own.</p>}
          {view.connectors.map(connector => <div key={connector.id} className="assistant-connector">
            <div className="assistant-connector-head">
              <label className="settings-checkbox"><input type="checkbox" checked={connector.enabled}
                onChange={event => void connectorAction("toggle", connector, event.target.checked)} /> <strong>{connector.name}</strong></label>
              <span className="muted">{connector.hasToken ? "Token saved" : "No token"} · {connector.url}</span>
              <div className="studio-actions">
                <button type="button" className="secondary" disabled={connBusy !== ""}
                  onClick={() => { useTemplate({ name: connector.name, category: "", description: "", url: connector.url, docsUrl: "", tokenHint: "Edit the connector details, then save." }); setEditId(connector.id); document.getElementById("assistant-connector-form")?.scrollIntoView({ block: "center" }); }}>Edit</button>
                <button type="button" className="secondary" disabled={connBusy !== ""} onClick={() => void connectorAction("test", connector)}>{connBusy === connector.id + "test" ? "Testing…" : "Test"}</button>
                <button type="button" className="secondary" disabled={connBusy !== ""} onClick={() => void signInConnector(connector)}>{connBusy === connector.id + "oauth" ? "Waiting for browser…" : "Browser sign-in"}</button>
                <button type="button" className="secondary danger-button" disabled={connBusy !== ""} onClick={() => void connectorAction("remove", connector)}>Remove</button>
              </div>
            </div>
            {tests[connector.id] && <div className="assistant-connector-test">
              <p>{tests[connector.id].message}</p>
              {tests[connector.id].tools.length > 0 && <>
                <label>Tool
                  <select value={toolChoice[connector.id] ?? tests[connector.id].tools[0]?.name ?? ""} onChange={event => setToolChoice(current => ({ ...current, [connector.id]: event.target.value }))}>
                    {tests[connector.id].tools.map(tool => <option key={tool.name} value={tool.name}>{tool.name}</option>)}
                  </select>
                </label>
                <label>Arguments (JSON)
                  <textarea rows={2} value={toolArgs[connector.id] ?? "{}"} onChange={event => setToolArgs(current => ({ ...current, [connector.id]: event.target.value }))} />
                </label>
                <button type="button" className="primary" disabled={connBusy !== ""} onClick={() => requestRunTool(connector)}>{connBusy === connector.id + "call" ? "Running…" : "Run tool"}</button>
                {callResult[connector.id] && <pre className="assistant-result">{callResult[connector.id]}</pre>}
              </>}
            </div>}
          </div>)}
        </>}
      </div>
    </>}

    {fbOpen && <div className="assistant-dialog-backdrop" onMouseDown={event => { if (event.target === event.currentTarget && browserBusy === "") setFbOpen(false); }}>
      <div className="assistant-dialog panel" role="dialog" aria-modal="true" aria-labelledby="assistant-facebook-dialog-title">
        <div className="assistant-dialog-head">
          <h2 id="assistant-facebook-dialog-title">Post reels to Facebook with Chromium</h2>
          <button type="button" className="secondary" aria-label="Close Facebook post setup" disabled={browserBusy !== ""} onClick={() => setFbOpen(false)}>×</button>
        </div>
        <p>XEN opens Chromium with your Facebook session from Settings. It picks or creates the Page, uploads the reel and stops before publishing. Nothing is posted until you confirm.</p>
        <p className="muted assistant-url">Reel(s): {fbVideos.map(path => path.split(/[\\/]/).pop()).join(", ")}</p>
        <label className="assistant-dialog-field">Page
          <select value={fbPageChoice} disabled={browserBusy !== ""} onChange={event => { setFbPageChoice(event.target.value); setFbPageValue(""); }}>
            <option value="">Current Facebook Page or profile</option>
            {fbPages.map(page => <option key={page.url} value={page.url}>{page.name} — {page.url}</option>)}
            <option value="__custom">Other Page link or name…</option>
            <option value="__create">Create a new Page…</option>
          </select>
        </label>
        {(fbPageChoice === "__custom" || fbPageChoice === "__create") && <label className="assistant-dialog-field">
          {fbPageChoice === "__create" ? "New Page name" : "Page link or Page name"}
          <input type="text" value={fbPageValue} maxLength={2048} disabled={browserBusy !== ""}
            placeholder={fbPageChoice === "__create" ? "My New Page" : "https://www.facebook.com/MyPage or My Page"}
            onChange={event => setFbPageValue(event.target.value)} />
        </label>}
        <label className="assistant-dialog-field">Caption
          <textarea rows={3} value={fbCaption} maxLength={60000} disabled={browserBusy !== ""} onChange={event => setFbCaption(event.target.value)} />
        </label>
        <label className="assistant-dialog-field">Hashtags
          <input type="text" value={fbHashtags} maxLength={2000} disabled={browserBusy !== ""} onChange={event => setFbHashtags(event.target.value)} />
        </label>
        <div className="studio-actions">
          <button type="button" className="primary" disabled={browserBusy !== "" || fbVideos.length === 0} onClick={requestStartFacebookPost}>{browserBusy === "start" ? "Opening Chromium…" : "Open Chromium and prepare reel"}</button>
          <button type="button" className="secondary" disabled={browserBusy !== ""} onClick={() => setFbOpen(false)}>Cancel</button>
        </div>
      </div>
    </div>}

    {connDialog && <div className="assistant-dialog-backdrop" onMouseDown={event => { if (event.target === event.currentTarget) closeConnectorDialog(); }}>
      <div className="assistant-dialog panel" role="dialog" aria-modal="true" aria-labelledby="assistant-connector-dialog-title">
        <div className="assistant-dialog-head">
          <h2 id="assistant-connector-dialog-title">Connect {connName.trim() || connDialog.name}</h2>
          <button type="button" className="secondary" aria-label="Close connector setup" disabled={dialogBusy !== ""} onClick={closeConnectorDialog}>×</button>
        </div>
        <p>{connDialog.description}</p>
        <p className="muted assistant-url">{connUrl || connDialog.url}</p>
        {dialogTest ? <>
          <p role="status" className="assistant-notice">{dialogTest.message}</p>
          {dialogTest.tools.length > 0 && <div className="assistant-dialog-tools">
            <strong>Available tools</strong>
            <ul>{dialogTest.tools.map(tool => <li key={tool.name}><code>{tool.name}</code>{tool.description ? " — " + tool.description : ""}</li>)}</ul>
            <p className="muted">The connector is saved and enabled. Close this window, then use Test or Run tool in Saved connectors.</p>
          </div>}
          <div className="studio-actions">
            <button type="button" className="primary" onClick={closeConnectorDialog}>Done</button>
          </div>
        </> : <>
          {dialogError && <p className="message error" role="alert">{dialogError}</p>}
          <label className="assistant-dialog-field">Connector name
            <input type="text" value={connName} maxLength={60} disabled={dialogBusy !== ""} onChange={event => setConnName(event.target.value)} />
          </label>
          <label className="assistant-dialog-field">Connector URL
            <input type="url" value={connUrl} maxLength={500} disabled={dialogBusy !== ""} onChange={event => setConnUrl(event.target.value)} />
          </label>
          <label className="assistant-dialog-field">API token (not needed with browser sign-in)
            <input type="password" value={dialogToken} maxLength={4096} autoComplete="off" disabled={dialogBusy !== ""}
              placeholder="Paste an API token, or use Connect with browser" onChange={event => setDialogToken(event.target.value)} />
          </label>
          <p className="muted">{connDialog.tokenHint}</p>
          <div className="studio-actions">
            <button type="button" className="primary" disabled={dialogBusy !== ""} onClick={() => void connectWithBrowser()}>
              {dialogBusy === "oauth" ? "Waiting for browser sign-in…" : "Connect with browser"}
            </button>
            <button type="button" className="secondary" disabled={dialogBusy !== "" || !dialogToken.trim()} onClick={() => void connectWithToken()}>
              {dialogBusy === "token" ? "Connecting…" : "Save token and test"}
            </button>
            {connDialog.docsUrl && <button type="button" className="secondary" disabled={dialogBusy !== ""} onClick={() => void openLink(connDialog.docsUrl)}>Open page</button>}
            <button type="button" className="secondary" disabled={dialogBusy !== ""} onClick={closeConnectorDialog}>Cancel</button>
          </div>
        </>}
      </div>
    </div>}
  </section>;
}
