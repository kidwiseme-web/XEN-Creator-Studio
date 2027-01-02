import { useEffect, useState } from "react";

export type OverlayLayer = {
  id: string;
  kind: string;
  text?: string | null;
  asset?: string | null;
  startMs?: number | null;
  endMs?: number | null;
  position: string;
  ordering: number;
  enabled: boolean;
  opacity: number;
  role: string;
  linked?: boolean;
};

export type OverlayPatch = {
  startMs: number | null;
  endMs: number | null;
  position: string;
  opacity: number;
  enabled?: boolean | null;
};

const positions = [
  ["full", "Full frame"],
  ["center", "Center"],
  ["topLeft", "Top left"],
  ["top", "Top center"],
  ["topRight", "Top right"],
  ["bottomLeft", "Bottom left"],
  ["bottom", "Bottom center"],
  ["bottomRight", "Bottom right"],
];

export function OverlayWorkspace({ overlays, busy, pick, edit, toggle, move, remove, relink }: {
  overlays: OverlayLayer[];
  busy: boolean;
  pick: (role: "overlay" | "titleBackground") => void;
  edit: (id: string, patch: OverlayPatch) => void;
  toggle: (id: string) => void;
  move: (id: string, direction: "up" | "down") => void;
  remove: (id: string) => void;
  relink: (id: string) => void;
}) {
  const [rows, setRows] = useState<Record<string, { start: string; end: string; opacity: string; position: string }>>({});
  useEffect(() => {
    setRows(Object.fromEntries(overlays.map(layer => [layer.id, {
      start: layer.startMs == null ? "" : String(layer.startMs),
      end: layer.endMs == null ? "" : String(layer.endMs),
      opacity: String(layer.opacity),
      position: layer.position,
    }])));
  }, [JSON.stringify(overlays)]);

  const row = (layer: OverlayLayer) => rows[layer.id] ?? {
    start: layer.startMs == null ? "" : String(layer.startMs),
    end: layer.endMs == null ? "" : String(layer.endMs),
    opacity: String(layer.opacity),
    position: layer.position,
  };
  const commit = (layer: OverlayLayer, patch: Partial<{ start: string; end: string; opacity: string; position: string }>) => {
    const next = { ...row(layer), ...patch };
    setRows(current => ({ ...current, [layer.id]: next }));
    const millis = (value: string) => value.trim() === "" ? null : Number(value);
    const start = millis(next.start);
    const end = millis(next.end);
    const opacity = Number(next.opacity);
    if ((start !== null && (!Number.isFinite(start) || start < 0)) ||
        (end !== null && (!Number.isFinite(end) || end < 0)) ||
        !Number.isFinite(opacity) || opacity < 0 || opacity > 100) return;
    edit(layer.id, { startMs: start, endMs: end, position: next.position, opacity: Math.round(opacity) });
  };

  return <section className="panel studio-overlay-layers" aria-labelledby="overlay-layers-heading">
    <div className="studio-panel-head">
      <h2 id="overlay-layers-heading" tabIndex={-1}>Overlay layers</h2>
      <div className="library-actions">
        <button type="button" className="secondary" disabled={busy || overlays.length >= 8} onClick={() => pick("overlay")}>Add image overlay</button>
        <button type="button" className="secondary" disabled={busy || overlays.length >= 8} onClick={() => pick("titleBackground")}>Add title background</button>
      </div>
    </div>
    <p className="muted">Layers apply in order to Studio export, Clip finder, highlight clips and styled captions. Start and end are milliseconds from the project start; leave both blank to show for the whole video.</p>
    {overlays.length === 0
      ? <p>No overlay layers yet. Add an image overlay or a title background.</p>
      : <ol className="overlay-layer-list" aria-label="Overlay layers in render order">
        {overlays.map(layer => {
          const current = row(layer);
          const label = layer.kind === "titleBackground" ? "Title background" : "Image overlay";
          return <li key={layer.id} className={layer.enabled ? "overlay-layer" : "overlay-layer disabled"} data-overlay-id={layer.id}>
            <div className="overlay-layer-head">
              <strong>Layer {layer.ordering + 1} · {label}</strong>
              <span>{layer.text ? "Title: " + layer.text : ""}{layer.text && layer.asset ? " · " : ""}{layer.asset ? "Asset: " + layer.asset : ""}</span>
            </div>
            <label className="overlay-inline"><input type="checkbox" checked={layer.enabled} disabled={busy}
              onChange={() => toggle(layer.id)} /> Visible</label>
            <div className="library-actions">
              <label>Start ms<input type="number" min={0} value={current.start} disabled={busy}
                onChange={event => commit(layer, { start: event.target.value })} aria-label={"Start time for " + label} /></label>
              <label>End ms<input type="number" min={0} value={current.end} disabled={busy}
                onChange={event => commit(layer, { end: event.target.value })} aria-label={"End time for " + label} /></label>
              <label>Opacity %<input type="number" min={0} max={100} value={current.opacity} disabled={busy}
                onChange={event => commit(layer, { opacity: event.target.value })} aria-label={"Opacity for " + label} /></label>
              <label>Position<select value={current.position} disabled={busy}
                onChange={event => commit(layer, { position: event.target.value })} aria-label={"Position for " + label}>
                {positions.map(([value, text]) => <option key={value} value={value}>{text}</option>)}
              </select></label>
            </div>
            <div className="library-actions">
              {layer.asset && layer.linked === false && <button type="button" className="secondary" disabled={busy}
                aria-label={"Locate original image for " + label} onClick={() => relink(layer.id)}>Locate original image</button>}
              <button type="button" className="secondary" disabled={busy || layer.ordering === 0} onClick={() => move(layer.id, "up")}>Move up</button>
              <button type="button" className="secondary" disabled={busy || layer.ordering >= overlays.length - 1} onClick={() => move(layer.id, "down")}>Move down</button>
              <button type="button" className="secondary" disabled={busy} onClick={() => remove(layer.id)}>Delete layer</button>
            </div>
          </li>;
        })}
      </ol>}
  </section>;
}
