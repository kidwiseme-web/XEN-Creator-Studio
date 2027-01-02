import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

type ToolView = {
  id: string;
  name: string;
  found: boolean;
  path: string;
  version: string;
  source: string;
  customPathSaved: boolean;
  status: string;
  fix: string;
  running: number | boolean | null;
  models: string[];
};

type ToolsSnapshot = {
  checkedAtMs: number;
  detectionMs: number;
  total: number;
  foundCount: number;
  tools: ToolView[];
  summary: string;
  ffmpegReady: boolean;
  ffprobeReady: boolean;
  whisperReady: boolean;
  piperReady: boolean;
  ytdlpReady: boolean;
  ollamaRunning: boolean;
  ollamaModel: string;
};

function errorText(reason: unknown) {
  if (typeof reason === "string") return reason;
  if (reason && typeof reason === "object" && "message" in reason) return String((reason as { message: unknown }).message);
  return String(reason);
}

export function ToolsSettings() {
  const [snapshot, setSnapshot] = useState<ToolsSnapshot | null>(null);
  const [paths, setPaths] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState("");
  const [notice, setNotice] = useState("");
  const [error, setError] = useState("");

  useEffect(() => {
    let cancelled = false;
    invoke<ToolsSnapshot>("tools_snapshot")
      .then(next => { if (!cancelled) setSnapshot(next); })
      .catch(caught => { if (!cancelled) setError(errorText(caught)); });
    return () => { cancelled = true; };
  }, []);

  async function checkAgain() {
    setBusy("_all");
    setNotice("");
    setError("");
    try {
      const next = await invoke<ToolsSnapshot>("tools_refresh");
      setSnapshot(next);
      setNotice("Local tool check finished in " + next.detectionMs + " ms: " + next.foundCount + " of " + next.total + " tools detected.");
    } catch (caught) {
      setError(errorText(caught));
    } finally {
      setBusy("");
    }
  }

  async function setPath(tool: ToolView) {
    setBusy(tool.id);
    setNotice("");
    setError("");
    try {
      const next = await invoke<ToolsSnapshot>("tools_set_path", { tool: tool.id, path: paths[tool.id] ?? "" });
      setSnapshot(next);
      setPaths(current => ({ ...current, [tool.id]: "" }));
      const updated = next.tools.find(item => item.id === tool.id);
      setNotice(updated?.found ? tool.name + " now uses the saved custom path. It is stored on this PC with Windows DPAPI protection." : (updated?.status ?? tool.name + " path saved."));
    } catch (caught) {
      setError(errorText(caught));
    } finally {
      setBusy("");
    }
  }

  async function clearPath(tool: ToolView) {
    setBusy(tool.id);
    setNotice("");
    setError("");
    try {
      const next = await invoke<ToolsSnapshot>("tools_clear_path", { tool: tool.id });
      setSnapshot(next);
      setNotice(tool.name + " custom path cleared. XEN checks the app tools folder and PATH again.");
    } catch (caught) {
      setError(errorText(caught));
    } finally {
      setBusy("");
    }
  }

  return <div className="panel shell-info tools-settings">
    <h2 id="settings-tools-heading" tabIndex={-1}>Local tools</h2>
    <p>XEN checks the tools it can use on this PC: Ollama, Piper, FFmpeg, FFprobe, Whisper and yt-dlp. A missing tool never blocks the app; it shows a plain line and the next step. Custom paths are stored with the same Windows DPAPI protection as keys, hidden from logs, audit text and previews.</p>
    {!snapshot && !error && <p role="status">Checking local tools…</p>}
    {notice && <p role="status">{notice}</p>}
    {error && <p className="message error" role="alert">{error}</p>}
    {snapshot && <>
      <p role="status" data-testid="tools-summary"><strong>{snapshot.foundCount} of {snapshot.total} tools detected</strong> in {snapshot.detectionMs} ms. {snapshot.summary}</p>
      <div className="studio-actions tube-settings-actions">
        <button type="button" className="secondary" disabled={busy !== ""} onClick={() => void checkAgain()}>{busy === "_all" ? "Checking…" : "Check again"}</button>
      </div>
      {snapshot.tools.map(tool => <div key={tool.id} className="outside-provider-row" data-tool={tool.id}>
        <div className="outside-provider-head">
          <h3>{tool.name}</h3>
          <span className={tool.found ? "outside-ready" : "outside-missing"} data-field="status-label">
            {tool.found ? (tool.id === "ollama" && !tool.running ? "Found, server not running" : "Found") : "Not found"}
          </span>
        </div>
        <p data-field="status">{tool.status}</p>
        {tool.fix && <p className="muted" data-field="fix">{tool.fix}</p>}
        <dl>
          <dt>Status</dt><dd data-field="found">{tool.found ? "found" : "not found"}</dd>
          <dt>Version</dt><dd data-field="version">{tool.version || "—"}</dd>
          <dt>Path</dt><dd data-field="path">{tool.path || "(none)"}</dd>
          <dt>How found</dt><dd data-field="source">{tool.source}{tool.customPathSaved ? " (custom path saved)" : ""}</dd>
          {tool.id === "ollama" && <><dt>Server</dt><dd data-field="running">{tool.running ? "running" : "not running"}</dd><dt>Models</dt><dd data-field="models">{tool.models.length ? tool.models.join(", ") : "none"}</dd></>}
        </dl>
        <div className="input-row">
          <label htmlFor={"tool-path-" + tool.id}>Set path for {tool.name}</label>
          <input id={"tool-path-" + tool.id} type="text" spellCheck={false} autoComplete="off"
            placeholder={tool.source === "custom" ? "Replace saved path" : "Full path to the tool binary"}
            value={paths[tool.id] ?? ""} disabled={busy !== ""}
            onChange={event => setPaths(current => ({ ...current, [tool.id]: event.target.value }))} />
          <button type="button" className="primary" disabled={busy !== ""} onClick={() => void setPath(tool)}>
            {busy === tool.id ? "Checking…" : "Set path"}
          </button>
          {tool.customPathSaved && <button type="button" className="secondary" disabled={busy !== ""} onClick={() => void clearPath(tool)}>Clear path</button>}
        </div>
      </div>)}
    </>}
  </div>;
}
