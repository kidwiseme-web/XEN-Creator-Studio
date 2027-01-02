import { displayTime } from "./studio-time";

export type Clip = {
  id: string;
  name: string;
  durationUs: number | null;
  trimmedDurationUs: number;
  startUs: number;
  endUs: number;
  linked: boolean;
};

export type ClipAction = "select" | "moveEarlier" | "moveLater" | "moveBefore" | "remove" | "duplicate" | "split";

export function ClipSequence({ clips, selected, durationUs, canAdd, limit, busy, add, edit }: {
  clips: Clip[];
  selected: string | null;
  durationUs: number;
  canAdd: boolean;
  limit: number;
  busy: boolean;
  add: () => void;
  edit: (clip: Clip, action: ClipAction) => void;
}) {
  return <section className="panel studio-sequence" aria-labelledby="studio-sequence-heading">
    <div className="studio-panel-head">
      <div>
        <h2 id="studio-sequence-heading" tabIndex={-1}>Clip sequence</h2>
        <p>{clips.length} {clips.length === 1 ? "clip" : "clips"} · {displayTime(durationUs)} total after trim</p>
      </div>
      {canAdd && <button className="secondary" disabled={busy || clips.length >= limit} onClick={add}>Add video clips</button>}
    </div>
    {canAdd && clips.length >= limit && <p className="muted">This project has reached the {limit}-clip limit.</p>}
    <ol className="studio-clip-list">
      {clips.map((clip, index) => {
        const earlier = busy || index === 0;
        const later = busy || index === clips.length - 1;
        return <li className="studio-clip-row" key={clip.id}>
          <button type="button" className="secondary studio-clip-select" disabled={busy}
            aria-pressed={clip.id === selected} aria-label={clip.name + ", clip " + (index + 1)}
            aria-describedby={"clip-info-" + clip.id} onClick={() => edit(clip, "select")}>
            <span title={clip.name}>{clip.name}</span>
          </button>
          <span className="studio-clip-info" id={"clip-info-" + clip.id}>
            {clip.durationUs === null ? displayTime(clip.trimmedDurationUs) + " selected" :
              clip.durationUs === clip.trimmedDurationUs ? displayTime(clip.durationUs) :
                displayTime(clip.trimmedDurationUs) + " of " + displayTime(clip.durationUs)}
            {!clip.linked && " · Relink source"}
          </span>
          {clips.length > 1 && <div className="studio-clip-actions">
            <button className="secondary" aria-disabled={earlier} aria-label={"Move clip " + (index + 1) + " earlier"}
              onClick={() => { if (!earlier) edit(clip, "moveEarlier"); }}>Move earlier</button>
            <button className="secondary" aria-disabled={later} aria-label={"Move clip " + (index + 1) + " later"}
              onClick={() => { if (!later) edit(clip, "moveLater"); }}>Move later</button>
            <button className="secondary" disabled={busy} aria-label={"Remove clip " + (index + 1) + " from sequence"}
              onClick={() => edit(clip, "remove")}>Remove</button>
          </div>}
        </li>;
      })}
    </ol>
  </section>;
}
