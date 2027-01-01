import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type FormEvent } from "react";

type ToolRun = { tool: string; ok: boolean; summary: string };
type Artifact = { path: string; label: string; kind: string };
type PostDraft = { platform: string; caption: string; hashtags: string; videoPath: string };
type ChatMessage = { id: string; role: string; text: string; toolRuns: ToolRun[]; artifacts: Artifact[]; post: PostDraft | null; createdAt: number };
type Connector = { id: string; name: string; url: string; enabled: boolean; hasToken: boolean };
type CatalogItem = { name: string; category: string; description: string; url: string; docsUrl: string; tokenHint: string };
type View = {
  enabled: boolean;
  allowDownloads: boolean;
  allowExports: boolean;
  allowBrowserOpen: boolean;
  allowRemoteAi: boolean;
  allowConnectors: boolean;
  hasKey: boolean;
  aiEnabled: boolean;
  baseUrl: string;
  model: string;
  connectors: Connector[];
  catalog: CatalogItem[];
  messages: ChatMessage[];
  downloadsFolder: string;
};
type McpTool = { name: string; description: string };
type ConnectorTest = { message: string; tools: McpTool[] };
type ConnectorCall = { message: string; result: string };

const examplePrompts = [
  "Split a local video into 5 reels titled \"My Series\" for Facebook",
  "Download a link, then cut it into 30 second episodes for Instagram",
  "Make a season series with S01E01 labels from my video",
];

function previewUrl(path: string) {
  try {
    return convertFileSrc(path);
  } catch {
    return "";
  }
}

export function AssistantWorkspace({ visible, onNavigate }: { visible: boolean; onNavigate: (destination: "Post") => void }) {
  const [view, setView] = useState<View | null>(null);
  const [tab, setTab] = useState<"chat" | "setup">("chat");
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [model, setModel] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [aiEnabled, setAiEnabled] = useState(false);
  const [connName, setConnName] = useState("");
  const [connUrl, setConnUrl] = useState("");
  const [connToken, setConnToken] = useState("");
  const [editId, setEditId] = useState("");
  const [tests, setTests] = useState<Record<string, ConnectorTest>>({});
  const [toolChoice, setToolChoice] = useState<Record<string, string>>({});
  const [toolArgs, setToolArgs] = useState<Record<string, string>>({});
  const [callResult, setCallResult] = useState<Record<string, string>>({});
  const [connBusy, setConnBusy] = useState("");
  const bottom = useRef<HTMLDivElement>(null);

  function adopt(next: View) {
    setView(next);
    setBaseUrl(next.baseUrl);
    setModel(next.model);
    setAiEnabled(next.aiEnabled);
  }

  useEffect(() => {
    if (!visible) return;
    let live = true;
    void invoke<View>("assistant_snapshot")
      .then(next => { if (live) adopt(next); })
      .catch((reason: unknown) => { if (live) setError(String(reason)); });
    return () => { live = false; };
  }, [visible]);

  useEffect(() => {
    bottom.current?.scrollIntoView?.({ block: "end" });
  }, [view?.messages.length, busy]);

  async function send(event?: FormEvent<HTMLFormElement>) {
    event?.preventDefault();
    const value = text.trim();
    if (!value || busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_chat", { text: value });
      adopt(next);
      setText("");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function newChat() {
    if (busy) return;
    try {
      adopt(await invoke<View>("assistant_reset"));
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

  async function saveAi(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const next = await invoke<View>("assistant_save_config", {
        baseUrl, model, apiKey: apiKey.trim() ? apiKey : null, aiEnabled,
      });
      adopt(next);
      setApiKey("");
      setNotice(next.aiEnabled ? "AI endpoint saved. The assistant will use it for new requests." : "AI settings saved. The assistant uses the built-in local planner.");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function clearKey() {
    setBusy(true);
    setError("");
    try {
      const next = await invoke<View>("assistant_save_config", { baseUrl, model, apiKey: "", aiEnabled: false });
      adopt(next);
      setNotice("API key removed.");
    } catch (reason) {
      setError(String(reason));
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
        <span className={"assistant-pill " + (view.aiEnabled ? "on" : "")}>{view.aiEnabled ? "Remote AI: " + view.model : "Built-in local planner"}</span>
        <span>Downloads: {view.allowDownloads ? "on" : "off"} · Exports: {view.allowExports ? "on" : "off"} · Browser: {view.allowBrowserOpen ? "on" : "off"}</span>
        <button type="button" className="secondary" disabled={busy || view.messages.length === 0} onClick={() => void newChat()}>New chat</button>
      </div>
      <div className="assistant-chat" aria-live="polite">
        {view.messages.length === 0 && <div className="assistant-empty">
          <h2>What should we make?</h2>
          <p>Paste a link or a local video path and say what you want. For example:</p>
          <ul>
            <li>“Download https://… then split it into 5 reels for Facebook”</li>
            <li>“Take "C:\Videos\movie.mp4" and make 30 second episodes titled "My Series"”</li>
            <li>“Split my video into a season with S01E01 labels and 4 episodes per season”</li>
            <li>“Open the Facebook upload page”</li>
          </ul>
          <p className="muted">Default clips are vertical 9:16 MP4s saved under Downloads → XEN Assistant.</p>
        </div>}
        {view.messages.map(message => <article key={message.id} className={"assistant-message " + message.role}>
          <header>{message.role === "user" ? "You" : "XEN Assistant"}</header>
          <p className="assistant-text">{message.text}</p>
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
        <textarea id="assistant-input" value={text} maxLength={8000} disabled={busy} rows={3}
          placeholder="Example: Download https://... then make 5 Facebook reels called Zoo Reel"
          onChange={event => setText(event.target.value)}
          onKeyDown={event => { if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) { event.preventDefault(); void send(); } }} />
        <div className="assistant-composer-row">
          <div className="assistant-chips">
            {examplePrompts.map(prompt => <button key={prompt} type="button" className="secondary" disabled={busy} onClick={() => setText(prompt)}>{prompt}</button>)}
          </div>
          <button type="submit" className="primary" disabled={busy || !text.trim()}>{busy ? "Working…" : "Send"}</button>
        </div>
      </form>
    </>}

    {tab === "setup" && view && <>
      <div className="panel admin-panel assistant-setup">
        <h2>AI endpoint (optional)</h2>
        <p>Without an AI endpoint the assistant uses the built-in local planner. It understands download links, local video paths, number of reels, part lengths, labels, platforms and captions. Add an OpenAI-compatible chat completions endpoint to plan freer requests.</p>
        <form className="admin-form assistant-form" onSubmit={saveAi}>
          <label>Base URL<input type="url" value={baseUrl} maxLength={300} placeholder="https://api.openai.com/v1"
            onChange={event => setBaseUrl(event.target.value)} /></label>
          <label>Model<input type="text" value={model} maxLength={120} placeholder="model name"
            onChange={event => setModel(event.target.value)} /></label>
          <label>API key {view.hasKey ? "(saved with Windows protection)" : ""}
            <input type="password" value={apiKey} maxLength={512} autoComplete="off"
              placeholder={view.hasKey ? "Leave blank to keep the saved key" : "Paste your API key"}
              onChange={event => setApiKey(event.target.value)} /></label>
          <label className="settings-checkbox"><input type="checkbox" checked={aiEnabled} onChange={event => setAiEnabled(event.target.checked)} /> Use remote AI for chats (sends prompts to your endpoint)</label>
          <div className="studio-actions">
            <button type="submit" className="primary" disabled={busy}>Save AI settings</button>
            {view.hasKey && <button type="button" className="secondary danger-button" disabled={busy} onClick={() => void clearKey()}>Remove saved key</button>}
          </div>
        </form>
      </div>

      <div className="panel admin-panel assistant-setup">
        <h2>Connectors and MCP tools</h2>
        <p>Add a remote MCP server with a bearer token. Test it to list tools, then run any tool with JSON arguments. The assistant can also call enabled connectors when remote AI is on.</p>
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
