import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState, type FormEvent } from "react";

type ToolRun = { tool: string; ok: boolean; summary: string };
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
  downloadsFolder: string;
};
type ModelList = { models: string[]; message: string };
type McpTool = { name: string; description: string };
type ConnectorTest = { message: string; tools: McpTool[] };
type ConnectorCall = { message: string; result: string };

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

export function AssistantWorkspace({ visible, onNavigate }: { visible: boolean; onNavigate: (destination: "Post") => void }) {
  const [view, setView] = useState<View | null>(null);
  const [tab, setTab] = useState<"chat" | "setup">("chat");
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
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
  const bottom = useRef<HTMLDivElement>(null);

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

  useEffect(() => {
    if (!visible) return;
    let live = true;
    setError("");
    setNotice("");
    void invoke<View>("assistant_snapshot")
      .then(next => { if (live) { setView(next); hydrateSetup(next); } })
      .catch((reason: unknown) => { if (live) setError(String(reason)); });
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
      setText("");
      setAttachments([]);
      if (autoPost) {
        const withPost = [...next.messages].reverse().find(message => message.role === "assistant" && message.post);
        if (withPost?.post) sendToPost(withPost.post);
      }
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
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

  function sendToPost(post: PostDraft) {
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
    try {
      localStorage.setItem("xen.post.draft", JSON.stringify({ platform, drafts }));
      window.dispatchEvent(new Event("xen-post-draft"));
      setNotice("Draft sent to Post for " + platform + ". Choose the video file there to upload it.");
      setError("");
      onNavigate("Post");
    } catch {
      setError("The post draft could not be saved.");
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
        if (result.tools[0]) setToolChoice(current => ({ ...current, [connector.id]: current[connector.id] || result.tools[0].name }));
        setNotice(result.message);
      }
    } catch (reason) {
      setError(String(reason));
    } finally {
      setConnBusy("");
    }
  }

  async function runTool(connector: Connector) {
    const tool = toolChoice[connector.id];
    if (!tool) return;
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
    setConnBusy(connector.id + "call");
    setError("");
    try {
      const result = await invoke<ConnectorCall>("assistant_connector_call", { id: connector.id, tool, arguments: args });
      setCallResult(current => ({ ...current, [connector.id]: result.message + "\n\n" + result.result }));
      setNotice(result.message);
    } catch (reason) {
      setError(String(reason));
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
        <button type="button" className="secondary" disabled={busy || view.messages.length === 0} onClick={() => void newChat()}>New chat</button>
      </div>
      <div className="assistant-chat" aria-live="polite">
        {view.messages.length === 0 && <div className="assistant-empty">
          <h2>What should we make?</h2>
          <p>Paste a link, attach a file, or type a local video path and say what you want. For example:</p>
          <ul>
            <li>“Download https://… then split it into 5 reels for Facebook”</li>
            <li>“Take "C:\Videos\movie.mp4" and make 30 second episodes titled "My Series"”</li>
            <li>“Split my video into a season with S01E01 labels and 4 episodes per season”</li>
            <li>“Open the Facebook upload page”</li>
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
            {message.toolRuns.map((run, index) => <span key={index} className={"assistant-tool " + (run.ok ? "ok" : "fail")}>{run.tool}: {run.summary}</span>)}
          </div>}
          {message.artifacts.length > 0 && <div className="assistant-artifacts">
            {message.artifacts.map((artifact, index) => <div key={index} className="assistant-artifact">
              {artifact.kind === "video" && <video controls preload="metadata" src={previewUrl(artifact.path)} />}
              {artifact.kind === "audio" && <audio controls preload="metadata" src={previewUrl(artifact.path)} />}
              <div className="assistant-artifact-row">
                <span><strong>{artifact.label}</strong><small>{artifact.path}</small></span>
                <button type="button" className="secondary" onClick={() => void openPath(artifact.path)}>{artifact.kind === "folder" ? "Open folder" : "Show file"}</button>
              </div>
            </div>)}
          </div>}
          {message.post && <div className="assistant-post">
            <p><strong>Post package</strong> · {message.post.platform}</p>
            <p>{message.post.caption}</p>
            <p className="muted">{message.post.hashtags}</p>
            <button type="button" className="primary" onClick={() => sendToPost(message.post as PostDraft)}>Send to Post</button>
            {message.post.videoPath && <button type="button" className="secondary" onClick={() => void openPath(message.post!.videoPath)}>Show video file</button>}
          </div>}
        </article>)}
        {busy && <p className="assistant-working" role="status">Working on your request…</p>}
        <div ref={bottom} />
      </div>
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
              <button type="button" className="secondary" onClick={() => useTemplate(item)}>Use {item.name}</button>
            </div>)}
          </div>
          <form className="admin-form assistant-form" onSubmit={saveConnector}>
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
                  onClick={() => { setEditId(connector.id); setConnName(connector.name); setConnUrl(connector.url); setConnToken(""); }}>Edit</button>
                <button type="button" className="secondary" disabled={connBusy !== ""} onClick={() => void connectorAction("test", connector)}>{connBusy === connector.id + "test" ? "Testing…" : "Test"}</button>
                <button type="button" className="secondary danger-button" disabled={connBusy !== ""} onClick={() => void connectorAction("remove", connector)}>Remove</button>
              </div>
            </div>
            {tests[connector.id] && <div className="assistant-connector-test">
              <p>{tests[connector.id].message}</p>
              {tests[connector.id].tools.length > 0 && <>
                <label>Tool
                  <select value={toolChoice[connector.id] ?? ""} onChange={event => setToolChoice(current => ({ ...current, [connector.id]: event.target.value }))}>
                    {tests[connector.id].tools.map(tool => <option key={tool.name} value={tool.name}>{tool.name}</option>)}
                  </select>
                </label>
                <label>Arguments (JSON)
                  <textarea rows={2} value={toolArgs[connector.id] ?? "{}"} onChange={event => setToolArgs(current => ({ ...current, [connector.id]: event.target.value }))} />
                </label>
                <button type="button" className="primary" disabled={connBusy !== ""} onClick={() => void runTool(connector)}>{connBusy === connector.id + "call" ? "Running…" : "Run tool"}</button>
                {callResult[connector.id] && <pre className="assistant-result">{callResult[connector.id]}</pre>}
              </>}
            </div>}
          </div>)}
        </>}
      </div>
    </>}
  </section>;
}
