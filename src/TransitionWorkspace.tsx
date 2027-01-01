import { useState } from "react";
import type { Clip } from "./ClipSequence";

type Kind = "toBlack" | "fromBlack" | "dipBlack";
export type Transition = { left: string; right: string; kind: Kind; frames: number };
export type TransitionEdit =
  | { action: "set"; transition: Transition }
  | { action: "remove"; left: string; right: string };

const names: Record<Kind, string> = { toBlack: "Fade to black", fromBlack: "Fade from black", dipBlack: "Dip to black" };

export function TransitionWorkspace({ clips, transitions, busy, edit }: {
  clips: Clip[];
  transitions: Transition[];
  busy: boolean;
  edit: (edit: TransitionEdit) => void;
}) {
  const [boundary, setBoundary] = useState("");
  const [kind, setKind] = useState<Kind>("dipBlack");
  const [frames, setFrames] = useState(12);
  const pairs = clips.slice(1).map((right, index) => ({left: clips[index], right}));
  const pair = pairs.find(({left, right}) => boundary === left.id + ":" + right.id);

  function select(value: string) {
    setBoundary(value);
    const previous = transitions.find(item => value === item.left + ":" + item.right);
    setKind(previous?.kind ?? "dipBlack");
    setFrames(previous?.frames ?? 12);
  }

  return <details className="panel studio-caption">
    <summary>Video transitions</summary>
    {pairs.length > 0 && <form onSubmit={event => {
      event.preventDefault();
      if (pair) edit({action: "set", transition: {left: pair.left.id, right: pair.right.id, kind, frames}});
    }}>
      <fieldset disabled={busy}>
        <label>Clip boundary
          <select value={pair ? boundary : ""} onChange={event => select(event.target.value)}>
            <option value="">Select a boundary</option>
            {pairs.map(({left, right}, index) => <option key={left.id + ":" + right.id} value={left.id + ":" + right.id}>
              {index + 1}. {left.name} → {right.name}
            </option>)}
          </select>
        </label>
        <div className="studio-caption-actions">
          <label>Transition <select value={kind} onChange={event => setKind(event.target.value as Kind)}>
            {Object.entries(names).map(([id, name]) => <option key={id} value={id}>{name}</option>)}
          </select></label>
          <label>Frames per fade <input type="number" min={2} max={30} step={1} value={frames} onChange={event => setFrames(Number(event.target.value))} /></label>
        </div>
        <button type="submit" className="primary" disabled={!pair}>Apply transition</button>
      </fieldset>
    </form>}
    {transitions.length > 0 && <ul>
      {transitions.map(item => {
        const boundary = pairs.find(({left, right}) => left.id === item.left && right.id === item.right);
        const label = boundary ? boundary.left.name + " → " + boundary.right.name : "Edited boundary";
        return <li key={item.left + ":" + item.right}>
          {label} · {names[item.kind]} · {item.frames} frames
          <button type="button" className="secondary" disabled={busy} aria-label={"Remove transition " + label}
            onClick={() => edit({action: "remove", left: item.left, right: item.right})}>Remove</button>
        </li>;
      })}
    </ul>}
  </details>;
}
