import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";

type Cue = { id: string; startMs: number; endMs: number; text: string };
export type CaptionStyle = "standard" | "highContrast" | "top";
export type CaptionTrack = { stale: boolean; style: CaptionStyle; cues: Cue[] };
export type CaptionEdit =
  | { action: "upsert"; id: string | null; start: number; end: number; text: string }
  | { action: "remove"; id: string }
  | { action: "duplicate"; id: string; at: number }
  | { action: "split"; id: string; at: number; first: string; second: string }
  | { action: "merge"; first: string; second: string }
  | { action: "review" };

export function CaptionWorkspace({ track, time, duration, busy, edit, file, setStyle }: {
  track: CaptionTrack;
  time: number;
  duration: number;
  busy: boolean;
  edit: (value: CaptionEdit) => Promise<boolean>;
  file: (save: boolean) => void;
  setStyle: (style: CaptionStyle) => void;
}) {
  const [id, setId] = useState<string | null>(null);
  const [start, setStart] = useState(0);
  const [end, setEnd] = useState(0);
  const [text, setText] = useState("");
  const [second, setSecond] = useState("");
  const [cleanBusy, setCleanBusy] = useState(false);
  const [cleanNotice, setCleanNotice] = useState("");
  const active = track.cues.find(cue => cue.id === id);
  const next = active && track.cues[track.cues.indexOf(active) + 1];

  function select(cue?: Cue) {
    setId(cue?.id ?? null);
    setStart(cue?.startMs ?? time);
    setEnd(cue?.endMs ?? Math.min(duration, time + 2000));
    setText(cue?.text ?? "");
    setSecond("");
  }

  function apply(value: CaptionEdit) {
    void edit(value).then(saved => { if (saved) select(); });
  }

  async function cleanText() {
    if (!text.trim()) return;
    setCleanBusy(true);
    setCleanNotice("");
    try {
      const result = await invoke<{ text: string; model: string; engine: string; usedModel: boolean }>("caption_cleanup", { text });
      if (result.usedModel) {
        setText(result.text);
        setCleanNotice("Cleaned with " + result.engine + ".");
      } else {
        setCleanNotice("No local Ollama model is running; caption text was not changed.");
      }
    } catch (reason) {
      setCleanNotice(String(reason));
    } finally {
      setCleanBusy(false);
    }
  }

  return <details className="panel studio-caption">
    <summary>Captions</summary>
    <div className="studio-caption-actions">
      <button type="button" className="secondary" disabled={busy || track.cues.length > 0} onClick={() => file(false)}>Import SRT</button>
      <button type="button" className="secondary" disabled={busy || track.stale || !track.cues.length} onClick={() => file(true)}>Export SRT</button>
      <button type="button" className="secondary" disabled={busy || track.stale} onClick={() => select()}>New at playhead</button>
    </div>
    {track.stale && <p role="status">The production timing or audio changed. Check the captions against the edited production before confirming their timing.</p>}
    {track.stale && <button type="button" className="secondary" disabled={busy} onClick={() => apply({action: "review"})}>Confirm caption timing</button>}
    {track.cues.length > 0 && <label>Caption style
      <select value={track.style} onChange={event => setStyle(event.target.value as CaptionStyle)} disabled={busy}>
        <option value="standard">Standard</option>
        <option value="highContrast">High contrast</option>
        <option value="top">Top aligned</option>
      </select>
    </label>}
    <label>Caption
      <select value={active?.id ?? ""} onChange={event => select(track.cues.find(cue => cue.id === event.target.value))}>
        <option value="">New caption</option>
        {track.cues.map(cue => <option key={cue.id} value={cue.id}>{(cue.startMs / 1000).toFixed(3)} s · {cue.text.slice(0, 72)}</option>)}
      </select>
    </label>
    <form onSubmit={event => {
      event.preventDefault();
      apply({action: "upsert", id: active?.id ?? null, start, end, text});
    }}>
      <fieldset disabled={busy || track.stale}>
        <div className="studio-caption-actions">
          <label>Start (ms) <input type="number" min={0} max={duration} step={1} value={start} onChange={event => setStart(Number(event.target.value))} required /></label>
          <label>End (ms) <input type="number" min={0} max={duration} step={1} value={end} onChange={event => setEnd(Number(event.target.value))} required /></label>
        </div>
        <label>Caption text <textarea rows={3} value={text} onChange={event => setText(event.target.value)} required /></label>
        <div className="studio-caption-actions">
          <button type="button" className="secondary" disabled={busy || cleanBusy || !text.trim()} onClick={() => void cleanText()}>{cleanBusy ? "Cleaning…" : "Clean caption text"}</button>
        </div>
        {cleanNotice && <p role="status" data-testid="caption-clean-notice">{cleanNotice}</p>}
        <div className="studio-caption-actions">
          <button type="submit">{active ? "Apply caption edit" : "Add caption"}</button>
          {active && <button type="button" className="secondary" onClick={() => apply({action: "duplicate", id: active.id, at: time})}>Duplicate at playhead</button>}
          {active && next && <button type="button" className="secondary" onClick={() => apply({action: "merge", first: active.id, second: next.id})}>Merge with next</button>}
        </div>
        {active && <details>
          <summary>Split at playhead</summary>
          <label>Text after split <textarea rows={2} value={second} onChange={event => setSecond(event.target.value)} /></label>
          <button type="button" className="secondary" disabled={time <= active.startMs || time >= active.endMs || !text.trim() || !second.trim()}
            onClick={() => apply({action: "split", id: active.id, at: time, first: text, second})}>Split caption</button>
        </details>}
      </fieldset>
    </form>
    {active && <button type="button" className="secondary" disabled={busy} onClick={() => apply({action: "remove", id: active.id})}>Remove caption</button>}
  </details>;
}
