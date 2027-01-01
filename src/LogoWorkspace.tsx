import { useState } from "react";
export type LogoSettings = {
  corner: "topLeft" | "topRight" | "bottomLeft" | "bottomRight";
  size: number; opacity: number;
  startMs?: number | null; endMs?: number | null; xPct?: number | null; yPct?: number | null;
};
export type Logo = { name: string; settings: LogoSettings; linked: boolean };

function secondsText(ms?: number | null) {
  return ms === undefined || ms === null ? "" : String(ms / 1000);
}

export function LogoWorkspace({ logo, busy, pick, edit }: {
  logo: Logo | null;
  busy: boolean;
  pick: (relink: boolean) => void;
  edit: (value: LogoSettings | null) => void;
}) {
  const saved = logo?.settings;
  const [position, setPosition] = useState<"corner" | "custom">(saved?.xPct != null && saved?.yPct != null ? "custom" : "corner");
  const [corner, setCorner] = useState<LogoSettings["corner"]>(saved?.corner ?? "topRight");
  const [size, setSize] = useState(saved?.size ?? 18);
  const [opacity, setOpacity] = useState(saved?.opacity ?? 100);
  const [xPct, setXPct] = useState(saved?.xPct != null ? String(saved.xPct) : "50");
  const [yPct, setYPct] = useState(saved?.yPct != null ? String(saved.yPct) : "6");
  const [start, setStart] = useState(secondsText(saved?.startMs));
  const [end, setEnd] = useState(secondsText(saved?.endMs));

  function submit() {
    const milliseconds = (text: string) => text.trim() === "" || !Number.isFinite(Number(text)) ? null : Math.round(Number(text) * 1000);
    edit({
      corner, size, opacity,
      startMs: milliseconds(start),
      endMs: milliseconds(end),
      xPct: position === "custom" ? Math.min(100, Math.max(0, Math.round(Number(xPct)))) : null,
      yPct: position === "custom" ? Math.min(100, Math.max(0, Math.round(Number(yPct)))) : null,
    });
  }

  return <details className="panel studio-caption">
    <summary>Watermark (logo overlay)</summary>
    <button type="button" className="secondary" disabled={busy} onClick={() => pick(Boolean(logo && !logo.linked))}>
      {logo ? logo.linked ? "Replace watermark image" : "Locate original watermark image" : "Choose watermark image"}
    </button>
    {logo && <>
      <p>{logo.name}{logo.linked ? "" : " · Missing source"}</p>
      <form onSubmit={event => {event.preventDefault(); submit();}}>
        <fieldset disabled={busy}>
          <div className="studio-caption-actions">
            <label>Position <select value={position} onChange={event => setPosition(event.target.value as "corner" | "custom")}>
              <option value="corner">Corner</option><option value="custom">Custom position</option>
            </select></label>
            {position === "corner"
              ? <label>Corner <select value={corner} onChange={event => setCorner(event.target.value as LogoSettings["corner"])}>
                  <option value="topLeft">Top left</option><option value="topRight">Top right</option>
                  <option value="bottomLeft">Bottom left</option><option value="bottomRight">Bottom right</option>
                </select></label>
              : <>
                  <label>Left (%) <input type="number" min={0} max={100} value={xPct} onChange={event => setXPct(event.target.value)} required /></label>
                  <label>Top (%) <input type="number" min={0} max={100} value={yPct} onChange={event => setYPct(event.target.value)} required /></label>
                </>}
            <label>Size (%) <input type="number" min={5} max={40} value={size} onChange={event => setSize(Number(event.target.value))} required /></label>
            <label>Opacity (%) <input type="number" min={0} max={100} value={opacity} onChange={event => setOpacity(Number(event.target.value))} required /></label>
            <label>Start (seconds) <input type="number" min={0} step={0.1} placeholder="Whole video" value={start} onChange={event => setStart(event.target.value)} /></label>
            <label>End (seconds) <input type="number" min={0} step={0.1} placeholder="Whole video" value={end} onChange={event => setEnd(event.target.value)} /></label>
          </div>
          <p className="muted">Leave Start and End empty to show the watermark on the whole video.</p>
          <button type="submit" className="primary">Apply watermark settings</button>
          <button type="button" className="secondary" onClick={() => edit(null)}>Remove watermark</button>
        </fieldset>
      </form>
    </>}
  </details>;
}
