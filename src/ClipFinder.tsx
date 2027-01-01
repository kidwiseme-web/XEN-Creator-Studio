import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";

type ClipJob = "Exporting highlight clips";
type Highlight = { id: string; name: string; startMs: number; endMs: number };
type ClipExport = { status: "saved"; folder: string; files: string[]; bytes: number } | { status: "cancelled" } | null;

const formatOptions = [
  { id: "vertical", label: "Vertical · 9:16 · 1080 × 1920", short: "vertical" },
  { id: "square", label: "Square · 1:1 · 1080 × 1080", short: "square" },
  { id: "widescreen", label: "Wide · 16:9 · 1920 × 1080", short: "widescreen" },
] as const;
type FormatId = (typeof formatOptions)[number]["id"];
const MAX_RANGES = 100;
const SERIES_STYLES = [
  { id: "episode", label: "Episode 1, Episode 2, …" },
  { id: "part", label: "Part 1, Part 2, …" },
  { id: "reel", label: "Reel 1, Reel 2, …" },
  { id: "movie", label: "Movie 1, Movie 2, …" },
  { id: "season", label: "Season + episode (S01E01, …)" },
] as const;
type SeriesStyle = (typeof SERIES_STYLES)[number]["id"];

function pad2(value: number) {
  return String(value).padStart(2, "0");
}

function seriesLabel(style: SeriesStyle, base: string, index: number, start: number, season: number, perSeason: number) {
  const title = base.trim() ? base.trim() + " " : "";
  if (style === "season") {
    return title + "S" + pad2(season + Math.floor(index / perSeason)) + "E" + pad2(index % perSeason + 1);
  }
  const word = style === "episode" ? "Episode" : style === "part" ? "Part" : style === "reel" ? "Reel" : "Movie";
  return title + word + " " + (start + index);
}

function seriesParts(startMs: number, endMs: number, mode: "length" | "count", lengthMs: number, count: number, maxParts: number) {
  const total = endMs - startMs;
  if (total < 500) return { error: "The video is too short to split into parts." };
  const parts: { startMs: number; endMs: number }[] = [];
  if (mode === "count") {
    if (count > Math.floor(total / 500)) return { error: "Choose fewer parts. Each part needs at least 0.5 seconds." };
    for (let index = 0; index < count; index += 1) {
      const partStart = startMs + Math.round(total * index / count);
      const partEnd = startMs + Math.round(total * (index + 1) / count);
      if (partEnd > partStart) parts.push({ startMs: partStart, endMs: partEnd });
    }
  } else {
    if (lengthMs < 1000) return { error: "Enter a part length of at least 1 second." };
    if (lengthMs > 3_600_000) return { error: "Keep each part at one hour or less." };
    for (let cursor = startMs; cursor < endMs; cursor += lengthMs) {
      parts.push({ startMs: cursor, endMs: Math.min(endMs, cursor + lengthMs) });
      if (parts.length > maxParts) return { error: "This video needs more than " + maxParts + " parts at that length. Use a longer part length." };
    }
    const last = parts[parts.length - 1];
    if (parts.length > 1 && last.endMs - last.startMs < 500) {
      parts[parts.length - 2].endMs = last.endMs;
      parts.pop();
    }
  }
  if (parts.length > maxParts) return { error: "Use " + maxParts + " parts or fewer." };
  return { parts };
}

function storageKey(project: string) {
  return "xen.clipfinder.ranges.v1:" + project.slice(0, 80);
}

function cleanRange(value: unknown, maxMs: number): Highlight | null {
  if (!value || typeof value !== "object") return null;
  const row = value as Partial<Highlight>;
  const startMs = Math.round(Number(row.startMs));
  const endMs = Math.round(Number(row.endMs));
  if (typeof row.id !== "string" || !row.id) return null;
  if (!Number.isFinite(startMs) || !Number.isFinite(endMs) || startMs < 0 || endMs <= startMs) return null;
  if (maxMs > 0 && endMs > maxMs + 500) return null;
  return {
    id: row.id.slice(0, 64),
    name: typeof row.name === "string" ? row.name.trim().slice(0, 40) : "",
    startMs,
    endMs,
  };
}

function loadRanges(project: string, maxMs: number): Highlight[] {
  try {
    const raw = localStorage.getItem(storageKey(project));
    if (!raw) return [];
    const value = JSON.parse(raw) as unknown;
    if (!Array.isArray(value)) return [];
    return value.map(item => cleanRange(item, maxMs)).filter((item): item is Highlight => item !== null).slice(0, MAX_RANGES);
  } catch {
    return [];
  }
}

/** Parse "12.5", "1:05" or "0:01:05" into milliseconds. */
export function parseSeconds(text: string): number | null {
  const parts = text.trim().split(":");
  if (parts.length < 1 || parts.length > 3) return null;
  let total = 0;
  for (let index = 0; index < parts.length; index += 1) {
    const part = parts[index].trim();
    if (!/^\d+(?:[.,]\d+)?$/.test(part)) return null;
    const number = Number(part.replace(",", "."));
    if (!Number.isFinite(number)) return null;
    if (index > 0 && number >= 60) return null;
    total = total * 60 + number;
  }
  return Math.round(total * 1000);
}

export function shortTime(ms: number) {
  const total = Math.max(0, ms) / 1000;
  const minutes = Math.floor(total / 60);
  const seconds = total - minutes * 60;
  return minutes + ":" + seconds.toFixed(1).padStart(4, "0");
}

function newId() {
  return typeof crypto.randomUUID === "function" ? crypto.randomUUID() : Date.now().toString(36) + Math.random().toString(36).slice(2);
}

export function ClipFinder({ busy, hasEditor, projectName, sourceName, durationMs, position, seek, run, announce, reportProgress, smartReframe, onSmartReframeChange }: {
  busy: boolean;
  hasEditor: boolean;
  projectName: string;
  sourceName: string | null;
  durationMs: number;
  position: number | null;
  seek?: (seconds: number) => void;
  run: (name: ClipJob, task: (operationId: number) => Promise<void>) => Promise<void>;
  announce: (message: string) => void;
  reportProgress: (value: { phase: string; percent: number }) => void;
  smartReframe: boolean;
  onSmartReframeChange?: (enabled: boolean) => void;
}) {
  const projectRef = useRef(projectName);
  const panelRef = useRef<HTMLDetailsElement>(null);
  const [ranges, setRanges] = useState<Highlight[]>(() => loadRanges(projectName, durationMs));
  const [name, setName] = useState("");
  const [start, setStart] = useState("");
  const [end, setEnd] = useState("");
  const [formats, setFormats] = useState<Record<FormatId, boolean>>({ vertical: true, square: true, widescreen: false });
  const [seriesTitle, setSeriesTitle] = useState("");
  const [seriesStyle, setSeriesStyle] = useState<SeriesStyle>("episode");
  const [seriesNumber, setSeriesNumber] = useState("1");
  const [seriesSeason, setSeriesSeason] = useState("1");
  const [seriesPerSeason, setSeriesPerSeason] = useState("10");
  const [seriesMode, setSeriesMode] = useState<"length" | "count">("length");
  const [seriesLength, setSeriesLength] = useState("60");
  const [seriesCount, setSeriesCount] = useState("5");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [last, setLast] = useState<ClipExport>(null);

  useEffect(() => {
    if (projectRef.current === projectName) return;
    projectRef.current = projectName;
    setRanges(loadRanges(projectName, durationMs));
    setName("");
    setStart("");
    setEnd("");
    setError("");
    setNotice("");
    setLast(null);
  }, [projectName, durationMs]);

  useEffect(() => {
    if (projectRef.current !== projectName) return;
    try {
      localStorage.setItem(storageKey(projectName), JSON.stringify(ranges));
    } catch {
      // Saving highlights is optional.
    }
  }, [ranges, projectName]);

  useEffect(() => {
    function receive(event: Event) {
      const detail = (event as CustomEvent<{ name?: string; startMs?: number; endMs?: number }>).detail;
      const panel = panelRef.current;
      if (!hasEditor || !panel || !detail) return;
      const startMs = Math.max(0, Math.round(Number(detail.startMs)));
      const endMs = Math.round(Number(detail.endMs));
      if (!Number.isFinite(startMs) || !Number.isFinite(endMs) || endMs <= startMs) return;
      panel.open = true;
      if (durationMs > 0 && endMs > durationMs + 500) {
        setError("The transcript range is past the end of the video.");
        setNotice("");
        return;
      }
      if (ranges.length >= MAX_RANGES) {
        setError("You can mark up to " + MAX_RANGES + " highlight ranges in one project.");
        setNotice("");
        return;
      }
      const range: Highlight = { id: newId(), name: typeof detail.name === "string" ? detail.name.trim().slice(0, 40) : "", startMs, endMs };
      setRanges([...ranges, range]);
      setError("");
      setNotice("Highlight " + (ranges.length + 1) + " added from the transcript: " + shortTime(startMs) + " to " + shortTime(endMs) + ".");
      panel.scrollIntoView?.({ block: "nearest" });
    }
    window.addEventListener("xen-clipfinder-add", receive);
    return () => window.removeEventListener("xen-clipfinder-add", receive);
  }, [durationMs, hasEditor, ranges]);

  if (!hasEditor) return null;

  const sourceLimitMs = durationMs > 0 ? durationMs : 0;
  const chosen = formatOptions.filter(option => formats[option.id]);
  const totalClips = ranges.length * chosen.length;

  function addRange() {
    setError("");
    setNotice("");
    const startMs = parseSeconds(start);
    const endMs = parseSeconds(end);
    if (startMs === null || endMs === null) {
      setError("Enter a start and end time in seconds, for example 12.5 or 1:05.");
      return;
    }
    if (endMs <= startMs) {
      setError("The end time must be after the start time.");
      return;
    }
    if (sourceLimitMs > 0 && endMs > sourceLimitMs + 500) {
      setError("The end time is past the end of the video (" + shortTime(sourceLimitMs) + ").");
      return;
    }
    if (ranges.length >= MAX_RANGES) {
      setError("You can mark up to " + MAX_RANGES + " highlight ranges in one project.");
      return;
    }
    const range: Highlight = { id: newId(), name: name.trim().slice(0, 40), startMs, endMs };
    setRanges(current => [...current, range]);
    setName("");
    setStart("");
    setEnd("");
    setNotice("Highlight " + (ranges.length + 1) + " added: " + shortTime(startMs) + " to " + shortTime(endMs) + ".");
  }

  function removeRange(id: string) {
    setRanges(current => current.filter(range => range.id !== id));
    setError("");
    setNotice("Highlight range removed.");
  }

  function renameRange(id: string, value: string) {
    setRanges(current => current.map(range => range.id === id ? { ...range, name: value.slice(0, 40) } : range));
  }

  function generateSeries() {
    setError("");
    setNotice("");
    if (sourceLimitMs <= 0) {
      setError("Import a local video first, then split it into a series.");
      return;
    }
    const start = Number(seriesNumber);
    const season = Number(seriesSeason);
    const perSeason = Number(seriesPerSeason);
    if (seriesStyle !== "season" && (!Number.isInteger(start) || start < 1 || start > 9999)) {
      setError("Enter a start number from 1 to 9999.");
      return;
    }
    if (seriesStyle === "season" && (!Number.isInteger(season) || season < 1 || season > 999 || !Number.isInteger(perSeason) || perSeason < 1 || perSeason > 100)) {
      setError("Enter a start season from 1 to 999 and episodes per season from 1 to 100.");
      return;
    }
    let parts: { startMs: number; endMs: number }[] = [];
    if (seriesMode === "length") {
      const lengthMs = parseSeconds(seriesLength);
      if (lengthMs === null) {
        setError("Enter a part length in seconds, for example 60 or 1:30.");
        return;
      }
      const result = seriesParts(0, sourceLimitMs, "length", lengthMs, 0, MAX_RANGES);
      if ("error" in result) {
        setError(result.error ?? "The series could not be built.");
        return;
      }
      parts = result.parts ?? [];
    } else {
      const count = Number(seriesCount);
      if (!Number.isInteger(count) || count < 1 || count > MAX_RANGES) {
        setError("Enter a number of parts from 1 to " + MAX_RANGES + ".");
        return;
      }
      const result = seriesParts(0, sourceLimitMs, "count", 0, count, MAX_RANGES);
      if ("error" in result) {
        setError(result.error ?? "The series could not be built.");
        return;
      }
      parts = result.parts ?? [];
    }
    const generated: Highlight[] = parts.map((part, index) => ({
      id: newId(),
      name: seriesLabel(seriesStyle, seriesTitle, index,
        seriesStyle === "season" ? 1 : start,
        seriesStyle === "season" ? season : 1,
        seriesStyle === "season" ? perSeason : 1),
      startMs: part.startMs,
      endMs: part.endMs,
    }));
    setRanges(generated);
    setError("");
    setNotice("Generated " + generated.length + " numbered " + (generated.length === 1 ? "part" : "parts")
      + " from the video. Edit any label below, then export. This replaces the current clip list.");
  }

  function resetRanges() {
    setRanges([]);
    setError("");
    setNotice("Clip list cleared.");
  }

  function toggleFormat(id: FormatId, checked: boolean) {
    setFormats(current => ({ ...current, [id]: checked }));
    setError("");
  }

  function exportClips() {
    if (busy) return;
    if (!ranges.length) {
      setError("Add at least one highlight range first.");
      return;
    }
    if (!chosen.length) {
      setError("Choose at least one format: vertical, square or wide.");
      return;
    }
    setError("");
    setNotice("");
    setLast(null);
    void run("Exporting highlight clips", async operationId => {
      const channel = new Channel<{ phase: string; percent: number }>();
      channel.onmessage = value => reportProgress(value);
      const result = await invoke<ClipExport>("studio_clip_export", {
        ranges: ranges.map(range => ({ name: range.name, startMs: range.startMs, endMs: range.endMs })),
        formats: chosen.map(option => option.id),
        smartReframe,
        progress: channel,
        operationId,
      });
      if (result?.status === "cancelled") announce("Highlight export cancelled.");
      if (result?.status === "saved") {
        setLast(result);
        announce("Saved " + result.files.length + " highlight " + (result.files.length === 1 ? "clip" : "clips") + " to " + result.folder + ".");
      }
    });
  }

  return <details ref={panelRef} className="panel studio-caption clip-finder">
    <summary>Clip finder</summary>
    <p>Mark highlight ranges in this video. Each range exports as its own MP4 in the formats you pick. The clips use the picture and sound of the selected clip and burn in the shared Studio project overlays, logo and audio bed (music/SFX). Captions are not added.</p>
    <p className="muted">Source: <strong>{sourceName ?? "selected clip"}</strong>{sourceLimitMs > 0 ? " · length " + shortTime(sourceLimitMs) : ""}. {ranges.length} of {MAX_RANGES} ranges marked.</p>
    <div className="studio-caption-actions clip-finder-form">
      <label>Highlight name (optional)
        <input type="text" value={name} maxLength={40} disabled={busy} placeholder="For example: Opening hook"
          onChange={event => { setName(event.target.value); setError(""); }} />
      </label>
      <label>Start
        <input type="text" inputMode="decimal" value={start} disabled={busy} placeholder="seconds or m:ss"
          onChange={event => { setStart(event.target.value); setError(""); }} />
      </label>
      <label>End
        <input type="text" inputMode="decimal" value={end} disabled={busy} placeholder="seconds or m:ss"
          onChange={event => { setEnd(event.target.value); setError(""); }} />
      </label>
    </div>
    {position !== null && <div className="studio-caption-actions">
      <button type="button" className="secondary" disabled={busy} onClick={() => { setStart(position.toFixed(2)); setError(""); }}>Start at playhead</button>
      <button type="button" className="secondary" disabled={busy} onClick={() => { setEnd(position.toFixed(2)); setError(""); }}>End at playhead</button>
      <button type="button" className="secondary" disabled={busy} onClick={() => { seek?.(parseSeconds(start) !== null ? (parseSeconds(start) as number) / 1000 : 0); }}>
        Go to start
      </button>
    </div>}
    <div className="studio-caption-actions">
      <button type="button" className="primary" disabled={busy || !start.trim() || !end.trim()} onClick={addRange}>Add highlight range</button>
    </div>
    {error && <p className="message error" role="alert">{error}</p>}
    {notice && <p role="status">{notice}</p>}
    <section className="clip-finder-series" aria-labelledby="clip-series-heading">
      <h3 id="clip-series-heading">Long video to Shorts series</h3>
      <p>Split this video into numbered parts. Choose a fixed part length or a number of parts. Names fill in as Episode, Part, Reel, Movie or season and episode labels. You can edit every label before export.</p>
      <div className="clip-finder-form clip-finder-series-grid">
        <label>Series or movie title (optional)
          <input type="text" value={seriesTitle} disabled={busy} maxLength={32} placeholder="For example: Zoo Movie"
            onChange={event => { setSeriesTitle(event.target.value); setError(""); }} />
        </label>
        <label>Label style
          <select value={seriesStyle} disabled={busy} onChange={event => { setSeriesStyle(event.target.value as SeriesStyle); setError(""); }}>
            {SERIES_STYLES.map(option => <option key={option.id} value={option.id}>{option.label}</option>)}
          </select>
        </label>
        {seriesStyle === "season" ? <>
          <label>Start season
            <input type="number" min={1} max={999} value={seriesSeason} disabled={busy}
              onChange={event => { setSeriesSeason(event.target.value); setError(""); }} />
          </label>
          <label>Episodes per season
            <input type="number" min={1} max={100} value={seriesPerSeason} disabled={busy}
              onChange={event => { setSeriesPerSeason(event.target.value); setError(""); }} />
          </label>
        </> : <label>Start number
          <input type="number" min={1} max={9999} value={seriesNumber} disabled={busy}
            onChange={event => { setSeriesNumber(event.target.value); setError(""); }} />
        </label>}
        <label>Split by
          <select value={seriesMode} disabled={busy} onChange={event => { setSeriesMode(event.target.value as "length" | "count"); setError(""); }}>
            <option value="length">Fixed part length</option>
            <option value="count">Number of parts</option>
          </select>
        </label>
        {seriesMode === "length" ? <label>Part length (seconds or m:ss)
          <input type="text" inputMode="decimal" value={seriesLength} disabled={busy} placeholder="60"
            onChange={event => { setSeriesLength(event.target.value); setError(""); }} />
        </label> : <label>Number of parts
          <input type="number" min={1} max={MAX_RANGES} value={seriesCount} disabled={busy}
            onChange={event => { setSeriesCount(event.target.value); setError(""); }} />
        </label>}
      </div>
      <div className="studio-caption-actions">
        <button type="button" className="primary" disabled={busy || sourceLimitMs <= 0} onClick={generateSeries}>Generate numbered parts</button>
        {ranges.length > 0 && <button type="button" className="secondary" disabled={busy} onClick={resetRanges}>Clear clip list</button>}
      </div>
    </section>
    {ranges.length > 0
      ? <ol className="clip-finder-list" aria-label="Clip ranges">
        {ranges.map((range, index) => <li key={range.id} className="clip-finder-item">
          <div className="clip-finder-item-head">
            <strong>{range.name || "Highlight " + (index + 1)}</strong>
            <span>{shortTime(range.startMs)} to {shortTime(range.endMs)} · {((range.endMs - range.startMs) / 1000).toFixed(1)} s</span>
          </div>
          <label className="clip-finder-rename">Label
            <input type="text" value={range.name} maxLength={40} disabled={busy} placeholder={"Highlight " + (index + 1)}
              onChange={event => renameRange(range.id, event.target.value)} />
          </label>
          <div className="post-actions">
            {seek && <button type="button" className="secondary" disabled={busy} onClick={() => seek(range.startMs / 1000)}>Go to start</button>}
            <button type="button" className="secondary" disabled={busy} onClick={() => removeRange(range.id)}>Remove</button>
          </div>
        </li>)}
      </ol>
      : <p className="muted">No clip ranges yet. Add a highlight above, or use the series splitter to create numbered parts from the full video.</p>}
    <fieldset className="clip-finder-formats" disabled={busy}>
      <legend>Export formats</legend>
      {formatOptions.map(option => <label key={option.id} className="settings-checkbox">
        <input type="checkbox" checked={formats[option.id]} onChange={event => toggleFormat(option.id, event.target.checked)} />
        {option.label}
      </label>)}
    </fieldset>
    {(() => {
      const applicable = chosen.filter(option => option.id === "vertical" || option.id === "square");
      const seconds = ranges.reduce((sum, range) => sum + (range.endMs - range.startMs) / 60000, 0) * Math.max(1, applicable.length);
      const estimate = Math.max(1, Math.ceil(seconds * 3 + 0.4));
      const samplesPerClip = Math.max(1, Math.round((ranges.reduce((sum, range) => sum + (range.endMs - range.startMs), 0) / Math.max(1, ranges.length)) / 1000 * 2));
      return <>
        <label className="settings-checkbox">
          <input type="checkbox" checked={smartReframe} disabled={busy} onChange={event => onSmartReframeChange?.(event.target.checked)} />
          Smart reframe
        </label>
        <p className="muted">Smart reframe follows the subject with a moving crop window for vertical and square clips instead of a fixed center crop, so the subject stays in frame. It samples 2 frames per second (about {samplesPerClip} samples per clip) and takes about {estimate} s for this list. Progress shows during export; Cancel operation stops it. Wide clips stay unchanged.</p>
      </>;
    })()}
    <div className="studio-caption-actions">
      <button type="button" className="primary" disabled={busy || totalClips === 0} onClick={exportClips}>
        {busy ? "Working…" : "Export " + totalClips + " highlight " + (totalClips === 1 ? "clip" : "clips")}
      </button>
    </div>
    <p className="muted">XEN asks for an output folder, then saves each clip as a verified MP4. Existing files are never replaced; XEN adds a number to the name instead.</p>
    {last?.status === "saved" && <div className="clip-finder-result" role="status">
      <p>Saved {last.files.length} {last.files.length === 1 ? "clip" : "clips"} ({(last.bytes / (1024 * 1024)).toFixed(1)} MB) to <strong>{last.folder}</strong>.</p>
      <ul>{last.files.map(file => <li key={file}>{file}</li>)}</ul>
    </div>}
  </details>;
}
