import { useState } from "react";

export type Title = { startMs: number; endMs: number; text: string; position: "top" | "center" | "lowerThird" };

export function TitleWorkspace({ title, duration, time, busy, edit }: {
  title: Title | null;
  duration: number;
  time: number;
  busy: boolean;
  edit: (title: Title | null) => void;
}) {
  const [draft, setDraft] = useState<Title>(title ?? {startMs: 0, endMs: Math.min(duration, 3000), text: "", position: "center"});
  return <details className="panel studio-caption">
    <summary>Text overlay</summary>
    <form onSubmit={event => {event.preventDefault(); edit(draft);}}>
      <fieldset disabled={busy}>
        <label>Overlay text <textarea rows={2} value={draft.text} onChange={event => setDraft({...draft, text: event.target.value})} required /></label>
        <div className="studio-caption-actions">
          <label>Start (ms) <input type="number" min={0} max={duration} value={draft.startMs} onChange={event => setDraft({...draft, startMs: Number(event.target.value)})} required /></label>
          <label>End (ms) <input type="number" min={1} max={duration} value={draft.endMs} onChange={event => setDraft({...draft, endMs: Number(event.target.value)})} required /></label>
          <label>Position <select value={draft.position} onChange={event => setDraft({...draft, position: event.target.value as Title["position"]})}>
            <option value="top">Top</option><option value="center">Center</option><option value="lowerThird">Lower third</option>
          </select></label>
        </div>
        <div className="studio-caption-actions">
          <button type="button" className="secondary" onClick={() => setDraft({...draft, startMs: time, endMs: Math.min(duration, time + 3000)})}>Set time from playhead</button>
          <button type="submit" className="primary">Apply text overlay</button>
          {title && <button type="button" className="secondary" onClick={() => edit(null)}>Remove text overlay</button>}
        </div>
      </fieldset>
    </form>
  </details>;
}
