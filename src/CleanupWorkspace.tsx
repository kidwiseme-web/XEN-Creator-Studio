import { useState } from "react";

export type CleanupMode = "blur" | "pixelate" | "cover";
export type Region = {
  id: string; x: number; y: number; width: number; height: number; mode: CleanupMode;
  color?: string | null; startMs?: number | null; endMs?: number | null;
};
export type Crop = { top: number; right: number; bottom: number; left: number };

type Draft = { id: string; x: string; y: string; width: string; height: string; mode: CleanupMode; color: string; start: string; end: string };

function newId() {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) return crypto.randomUUID();
  return "xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx".replace(/[xy]/g, c => {
    const r = Math.floor(Math.random() * 16);
    return (c === "x" ? r : (r & 0x3) | 0x8).toString(16);
  });
}

function secondsText(ms?: number | null) {
  return ms === undefined || ms === null ? "" : String(ms / 1000);
}

function toDraft(region: Region): Draft {
  return {
    id: region.id, x: String(region.x), y: String(region.y), width: String(region.width), height: String(region.height),
    mode: region.mode, color: region.color ?? "#000000", start: secondsText(region.startMs), end: secondsText(region.endMs),
  };
}

const blank = (): Draft => ({ id: newId(), x: "70", y: "5", width: "25", height: "15", mode: "blur", color: "#000000", start: "", end: "" });

const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, Math.round(Number.isFinite(value) ? value : min)));

export function CleanupWorkspace({ regions, crop, busy, apply }: {
  regions: Region[];
  crop: Crop | null;
  busy: boolean;
  apply: (regions: Region[], crop: Crop | null) => void;
}) {
  const [list, setList] = useState<Draft[]>(() => regions.map(toDraft));
  const [top, setTop] = useState(String(crop?.top ?? 0));
  const [right, setRight] = useState(String(crop?.right ?? 0));
  const [bottom, setBottom] = useState(String(crop?.bottom ?? 0));
  const [left, setLeft] = useState(String(crop?.left ?? 0));

  function update(id: string, change: Partial<Draft>) {
    setList(current => current.map(item => item.id === id ? { ...item, ...change } : item));
  }

  function submit() {
    const milliseconds = (text: string) => text.trim() === "" || !Number.isFinite(Number(text)) ? null : Math.round(Number(text) * 1000);
    const cleaned: Region[] = list.map(item => ({
      id: item.id,
      x: clamp(Number(item.x), 0, 99),
      y: clamp(Number(item.y), 0, 99),
      width: clamp(Number(item.width), 1, 100),
      height: clamp(Number(item.height), 1, 100),
      mode: item.mode,
      color: item.mode === "cover" ? (/^#[0-9a-fA-F]{6}$/.test(item.color) ? item.color : "#000000") : null,
      startMs: milliseconds(item.start),
      endMs: milliseconds(item.end),
    }));
    const nextCrop = { top: clamp(Number(top), 0, 45), right: clamp(Number(right), 0, 45), bottom: clamp(Number(bottom), 0, 45), left: clamp(Number(left), 0, 45) };
    const identity = !nextCrop.top && !nextCrop.right && !nextCrop.bottom && !nextCrop.left;
    apply(cleaned, identity ? null : nextCrop);
  }

  return <details className="panel studio-caption">
    <summary>Watermark removal &amp; cleanup</summary>
    <p className="muted">Use these tools on your own videos, or where you have permission. Choose a box and blur, pixelate or cover it. Crop edges away to remove a border watermark. Coordinates are a percentage of the video frame.</p>
    <fieldset disabled={busy}>
      {list.map((item, index) => <div className="cleanup-region" key={item.id}>
        <strong>Area {index + 1}</strong>
        <div className="studio-caption-actions">
          <label>Tool <select value={item.mode} onChange={event => update(item.id, {mode: event.target.value as CleanupMode})}>
            <option value="blur">Blur</option><option value="pixelate">Pixelate</option><option value="cover">Solid cover</option>
          </select></label>
          {item.mode === "cover" && <label>Cover color <input type="color" value={item.color} onChange={event => update(item.id, {color: event.target.value})} /></label>}
          <label>Left (%) <input type="number" min={0} max={99} value={item.x} onChange={event => update(item.id, {x: event.target.value})} required /></label>
          <label>Top (%) <input type="number" min={0} max={99} value={item.y} onChange={event => update(item.id, {y: event.target.value})} required /></label>
          <label>Width (%) <input type="number" min={1} max={100} value={item.width} onChange={event => update(item.id, {width: event.target.value})} required /></label>
          <label>Height (%) <input type="number" min={1} max={100} value={item.height} onChange={event => update(item.id, {height: event.target.value})} required /></label>
          <label>Start (seconds) <input type="number" min={0} step={0.1} placeholder="Whole video" value={item.start} onChange={event => update(item.id, {start: event.target.value})} /></label>
          <label>End (seconds) <input type="number" min={0} step={0.1} placeholder="Whole video" value={item.end} onChange={event => update(item.id, {end: event.target.value})} /></label>
        </div>
        <button type="button" className="secondary" onClick={() => setList(current => current.filter(entry => entry.id !== item.id))}>Remove area {index + 1}</button>
      </div>)}
      <div className="studio-caption-actions">
        <button type="button" className="secondary" disabled={list.length >= 8} onClick={() => setList(current => [...current, blank()])}>Add cover area</button>
      </div>
      <strong>Crop edges</strong>
      <div className="studio-caption-actions">
        <label>Top (%) <input type="number" min={0} max={45} value={top} onChange={event => setTop(event.target.value)} required /></label>
        <label>Right (%) <input type="number" min={0} max={45} value={right} onChange={event => setRight(event.target.value)} required /></label>
        <label>Bottom (%) <input type="number" min={0} max={45} value={bottom} onChange={event => setBottom(event.target.value)} required /></label>
        <label>Left (%) <input type="number" min={0} max={45} value={left} onChange={event => setLeft(event.target.value)} required /></label>
      </div>
      <p className="muted">Crop cuts the edges away, then fits the rest back to the chosen video format. Use "Preview composition" to see the result before export.</p>
      <div className="studio-caption-actions">
        <button type="button" className="primary" onClick={submit}>Apply cleanup</button>
        <button type="button" className="secondary" onClick={() => apply([], null)}>Clear cleanup</button>
      </div>
    </fieldset>
  </details>;
}
