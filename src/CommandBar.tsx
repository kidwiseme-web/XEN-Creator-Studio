import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useRef, useState } from "react";

type ActionInput = { name: string; kind: string; required: boolean };
type ActionSpec = {
  id: string; title: string; description: string; group: string;
  inputs: ActionInput[]; outputs: string[]; tags: string[];
  canPreview: boolean; canUndo: boolean;
};
type RegistryInput = { name: string; kind: string; required: boolean; value: string; placeholder: string };
type ProjectState = { name: string; clips: unknown[]; music: unknown[]; logo: unknown | null; overlays: unknown[]; captions: { count: number }; outputs: Array<{ path: string }> };
type ActionPreview = {
  previewId: string; action: string; title: string; summary: string; inputs: string[];
  outputFolder: string; outputs: string[]; outputCount: number; filesNote: string; estimate: string;
  undoable: boolean; undoNote: string; warning: string; projectState: ProjectState;
};
type ActionConfirmResult = {
  jobId: string; action: string; title: string; summary: string; outputs: string[];
  undoable: boolean; projectState: ProjectState;
};

export function CommandBar() {
  const [open, setOpen] = useState(false);
  const [actions, setActions] = useState<ActionSpec[]>([]);
  const [loadError, setLoadError] = useState("");
  const [search, setSearch] = useState("");
  const [selectedId, setSelectedId] = useState("");
  const [inputs, setInputs] = useState<RegistryInput[]>([]);
  const [values, setValues] = useState<Record<string, string>>({});
  const [preview, setPreview] = useState<ActionPreview | null>(null);
  const [confirmResult, setConfirmResult] = useState<ActionConfirmResult | null>(null);
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === "k") {
        event.preventDefault();
        event.stopPropagation();
        setOpen(current => {
          const next = !current;
          if (next) {
            setPreview(null);
            setConfirmResult(null);
            setError("");
            setStatus("");
          }
          return next;
        });
      } else if (event.key === "Escape") {
        setOpen(current => current ? (event.preventDefault(), false) : false);
      }
    }
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  useEffect(() => {
    if (!open) return;
    setLoadError("");
    void invoke<ActionSpec[]>("action_registry")
      .then(list => { setActions(list); if (!selectedId && list.length) setSelectedId(list[0].id); })
      .catch(reason => setLoadError(String(reason)));
    window.setTimeout(() => inputRef.current?.focus(), 0);
  }, [open, selectedId]);

  useEffect(() => {
    if (!open || !selectedId) return;
    let live = true;
    setPreview(null);
    setConfirmResult(null);
    setError("");
    setStatus("");
    void invoke<RegistryInput[]>("command_inputs", { actionId: selectedId })
      .then(rows => {
        if (!live) return;
        setInputs(rows);
        const next: Record<string, string> = {};
        for (const row of rows) next[row.name] = row.value;
        setValues(next);
      })
      .catch(reason => { if (live) setError(String(reason)); });
    return () => { live = false; };
  }, [open, selectedId]);

  const selected = actions.find(action => action.id === selectedId) ?? null;
  const filtered = useMemo(() => {
    const needle = search.trim().toLowerCase();
    if (!needle) return actions;
    const words = needle.split(/\s+/);
    return actions.filter(action => {
      const haystack = [
        action.id, action.title, action.description, action.group,
        ...action.inputs.map(input => input.name), ...action.inputs.map(input => input.kind),
        ...action.outputs, ...(action.tags ?? []),
      ].join(" ").toLowerCase();
      return words.every(word => haystack.includes(word));
    });
  }, [actions, search]);

  function choose(id: string) {
    setSelectedId(id);
    setSearch("");
  }

  async function runPreview() {
    if (!selected || busy) return;
    setBusy(true); setError(""); setStatus(""); setConfirmResult(null); setPreview(null);
    try {
      const result = await invoke<ActionPreview>("command_preview", { actionId: selected.id, inputs: values });
      setPreview(result);
      setStatus("Preview ready. Nothing runs until you click Confirm.");
    } catch (reason) {
      setError(String(reason));
    } finally { setBusy(false); }
  }

  async function runConfirm() {
    if (!preview || busy) return;
    setBusy(true); setError(""); setStatus("");
    try {
      const result = await invoke<ActionConfirmResult>("command_confirm", { previewId: preview.previewId });
      setConfirmResult(result);
      setPreview(null);
      setStatus(result.summary);
    } catch (reason) {
      setError(String(reason));
      setPreview(null);
    } finally { setBusy(false); }
  }

  async function undoLast() {
    if (!confirmResult || busy) return;
    setBusy(true); setError(""); setStatus("");
    try {
      await invoke("assistant_undo_job", { jobId: confirmResult.jobId });
      setStatus("Undid the last command action.");
      setConfirmResult(null);
    } catch (reason) {
      setError(String(reason));
    } finally { setBusy(false); }
  }

  return <>
    <button type="button" className="secondary command-bar-hint" aria-label="Open the command bar" title="Command bar (Ctrl+K)"
      onClick={() => setOpen(true)}>
      Command bar <kbd>Ctrl</kbd>+<kbd>K</kbd>
    </button>
    {open && <div className="command-backdrop" role="presentation" onMouseDown={event => { if (event.target === event.currentTarget) setOpen(false); }}>
      <section className="command-bar" role="dialog" aria-modal="true" aria-label="Command bar">
        <header className="command-head">
          <strong>Command bar</strong>
          <span className="command-shortcut"><kbd>Ctrl</kbd> + <kbd>K</kbd> opens or closes this bar. <kbd>Esc</kbd> closes it.</span>
          <button type="button" className="secondary" onClick={() => setOpen(false)} aria-label="Close command bar">Close</button>
        </header>
        <label className="command-search">Search actions
          <input ref={inputRef} type="search" value={search} onChange={event => setSearch(event.target.value)}
            placeholder="Filter by action id, title, input name or tag" aria-label="Filter actions by id, title, input name or tag"
            onKeyDown={event => { if (event.key === "Enter" && filtered.length === 1) { event.preventDefault(); choose(filtered[0].id); } }} />
        </label>
        {loadError && <p className="message error" role="alert">{loadError}</p>}
        <div className="command-body">
          <div className="command-list" role="listbox" aria-label="Registry actions">
            <p className="command-count">{filtered.length} of {actions.length} registry actions</p>
            {filtered.map(action => <button key={action.id} type="button" role="option" aria-selected={action.id === selectedId}
              className={"command-item" + (action.id === selectedId ? " selected" : "")} onClick={() => choose(action.id)}>
              <span><strong>{action.title}</strong><small>{action.id} · {action.group}</small></span>
              <span className="command-tags">{(action.tags ?? []).slice(0, 3).join(" · ")}</span>
            </button>)}
            {!filtered.length && !loadError && <p className="command-empty">No registry action matches. The command bar never invents an action.</p>}
          </div>
          <div className="command-detail">
            {selected ? <>
              <h2>{selected.title}</h2>
              <p className="command-id">{selected.id} · {selected.group}</p>
              <p>{selected.description}</p>
              <div className="command-inputs">
                {inputs.map(row => <label key={row.name}>{row.name}{row.required ? "" : " (optional)"}
                  <input type={row.kind === "title" || row.kind === "text" ? "text" : "text"} value={values[row.name] ?? ""}
                    placeholder={row.placeholder || row.kind} onChange={event => setValues(current => ({ ...current, [row.name]: event.target.value }))} />
                  <small>{row.kind}</small>
                </label>)}
                {!inputs.length && <p className="command-empty">This action has no inputs.</p>}
              </div>
              <div className="command-actions">
                <button type="button" className="primary" onClick={() => void runPreview()} disabled={busy}>{busy ? "Working…" : "Preview action"}</button>
              </div>
              {preview && <div className="command-preview" aria-live="polite">
                <h3>Preview: {preview.title}</h3>
                <p>{preview.summary}</p>
                {preview.warning && <p className="message error" role="alert">{preview.warning}</p>}
                <dl>
                  <dt>Inputs</dt><dd>{preview.inputs.join(" · ") || "None"}</dd>
                  <dt>Files</dt><dd>{preview.filesNote}</dd>
                  <dt>Estimate</dt><dd>{preview.estimate}</dd>
                  <dt>Output folder</dt><dd>{preview.outputFolder || "None"}</dd>
                  <dt>Undo</dt><dd>{preview.undoable ? "Can be undone after it finishes. " + preview.undoNote : "Cannot be undone. " + preview.undoNote}</dd>
                </dl>
                {preview.outputs.length > 0 && <ul>{preview.outputs.map((file, index) => <li key={index}>{file}</li>)}</ul>}
                <div className="command-actions">
                  <button type="button" className="primary" onClick={() => void runConfirm()} disabled={busy}>Confirm and run</button>
                  <button type="button" className="secondary" onClick={() => { setPreview(null); setStatus(""); }} disabled={busy}>Cancel</button>
                </div>
              </div>}
              {confirmResult && <div className="command-result" aria-live="polite">
                <h3>{confirmResult.title}</h3>
                <p>{confirmResult.summary}</p>
                {confirmResult.outputs.length > 0 && <ul>{confirmResult.outputs.map((file, index) => <li key={index}>{file}</li>)}</ul>}
                <p>Job log entry: {confirmResult.jobId}</p>
                {confirmResult.undoable && <button type="button" className="secondary" onClick={() => void undoLast()} disabled={busy}>Undo this action</button>}
              </div>}
              {status && <p className="message" role="status">{status}</p>}
              {error && <p className="message error" role="alert">{error}</p>}
            </> : <p className="command-empty">Choose an action from the registry.</p>}
          </div>
        </div>
      </section>
    </div>}
  </>;
}
