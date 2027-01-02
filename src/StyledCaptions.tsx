import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { CSSProperties, ReactElement } from "react";
import { parseSeconds, shortTime } from "./ClipFinder";
import type { Transcript } from "./TranscriptionWorkspace";

export type CaptionPresetId = "tiktok" | "reels" | "shorts" | "broadcast";
export type CaptionMotion = "words" | "phrase";
export type CaptionEntrance = "fade" | "pop";
export type CaptionLegibility = "outline" | "box";
export type CaptionPosition = "top" | "middle" | "bottom";

export type StyledCaptionConfig = {
  preset: CaptionPresetId;
  motion: CaptionMotion;
  entrance: CaptionEntrance;
  fontSize: number;
  bold: boolean;
  textColor: string;
  legibility: CaptionLegibility;
  position: CaptionPosition;
  safeMargin: number;
  keywords: string;
  keywordColor: string;
};

type PresetLook = Omit<StyledCaptionConfig, "preset" | "keywords">;

/** Presets tuned for vertical short video, plus a plain style for normal video. */
export const CAPTION_PRESETS: { id: CaptionPresetId; label: string; description: string; look: PresetLook }[] = [
  {
    id: "tiktok",
    label: "TikTok",
    description: "Bold white words, black outline, word by word pop near the bottom.",
    look: { motion: "words", entrance: "pop", fontSize: 78, bold: true, textColor: "#ffffff", legibility: "outline", position: "bottom", safeMargin: 22, keywordColor: "#ffe14d" },
  },
  {
    id: "reels",
    label: "Reels",
    description: "White phrase in a dark box, short fade, phrase by phrase.",
    look: { motion: "phrase", entrance: "fade", fontSize: 66, bold: true, textColor: "#ffffff", legibility: "box", position: "bottom", safeMargin: 24, keywordColor: "#7df9ff" },
  },
  {
    id: "shorts",
    label: "Shorts",
    description: "Big bold white words in the middle, black outline, word by word pop.",
    look: { motion: "words", entrance: "pop", fontSize: 86, bold: true, textColor: "#ffffff", legibility: "outline", position: "middle", safeMargin: 16, keywordColor: "#ff6b8b" },
  },
  {
    id: "broadcast",
    label: "Broadcast",
    description: "Plain white text on a dark box at the bottom, phrase by phrase with a short fade.",
    look: { motion: "phrase", entrance: "fade", fontSize: 48, bold: false, textColor: "#ffffff", legibility: "box", position: "bottom", safeMargin: 8, keywordColor: "#ffe14d" },
  },
];

export const DEFAULT_STYLED_CAPTIONS: StyledCaptionConfig = {
  preset: "tiktok",
  keywords: "",
  ...CAPTION_PRESETS[0].look,
};

export function applyCaptionPreset(config: StyledCaptionConfig, id: CaptionPresetId): StyledCaptionConfig {
  const preset = CAPTION_PRESETS.find(item => item.id === id) ?? CAPTION_PRESETS[0];
  return { ...preset.look, preset: preset.id, keywords: config.keywords };
}

/** Split the keyword list the same way the native code does: lower case, letters and digits only. */
export function cleanKeywords(raw: string): string[] {
  const seen: string[] = [];
  for (const part of raw.split(",")) {
    const key = part.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
    if (key && !seen.includes(key)) seen.push(key);
  }
  return seen;
}

/** Transcript times are source times for a local file, and clip-relative for "Selected clip audio". */
export function transcriptBaseMs(transcript: Transcript | null, clipStartMs: number): number | null {
  if (!transcript) return null;
  if (transcript.timelineOffsetMs === null) return 0;
  if (transcript.source === "Selected clip audio") return clipStartMs;
  return null;
}

type NativeWord = { startMs: number; endMs: number; text: string };
type NativeSegment = { startMs: number; endMs: number; text: string; words: NativeWord[] };

export function nativeCaptionSegments(transcript: Transcript, baseMs: number): NativeSegment[] {
  return transcript.segments.map(segment => ({
    startMs: Math.round(segment.startMs + baseMs),
    endMs: Math.round(segment.endMs + baseMs),
    text: segment.text,
    words: (segment.words ?? []).map(word => ({
      startMs: Math.round(word.startMs + baseMs),
      endMs: Math.round(word.endMs + baseMs),
      text: word.text,
    })),
  }));
}

export type CaptionRange = { startMs: number; endMs: number };

/** Clip range in source times. Empty fields mean the full selected clip. */
export function captionRange(startText: string, endText: string, clipStartMs: number, durationMs: number): CaptionRange | { error: string } {
  const min = Math.max(0, clipStartMs);
  const max = min + Math.max(0, durationMs);
  const startMs = startText.trim() === "" ? min : parseSeconds(startText);
  const endMs = endText.trim() === "" ? max : parseSeconds(endText);
  if (startMs === null || endMs === null) {
    return { error: "Enter the clip range in seconds or as m:ss, for example 1:20.5." };
  }
  if (endMs <= startMs) {
    return { error: "The clip end time must be after the clip start time." };
  }
  if (startMs < min - 500 || endMs > max + 500) {
    return { error: "Choose a range inside the selected clip (" + shortTime(min) + " to " + shortTime(max) + ")." };
  }
  return { startMs: Math.max(min, startMs), endMs: Math.min(max, endMs) };
}

export type StyledCueWord = { startMs: number; endMs: number; text: string; keyword: boolean };
export type StyledCue = { startMs: number; endMs: number; text: string; words: StyledCueWord[] };

/** Ask the native code for the caption cues of a clip range. Preview and export share these cues. */
export function useStyledCues(transcript: Transcript | null, baseMs: number | null, rangeStartMs: number, rangeEndMs: number, keywords: string, clipKey: string) {
  const [cues, setCues] = useState<StyledCue[]>([]);
  const [error, setError] = useState("");
  useEffect(() => {
    if (!transcript || baseMs === null || rangeEndMs <= rangeStartMs) {
      setCues([]);
      setError("");
      return;
    }
    let live = true;
    const segments = nativeCaptionSegments(transcript, baseMs);
    void invoke<{ cues: StyledCue[]; clipLengthMs: number }>("studio_styled_caption_cues", {
      segments, rangeStartMs, rangeEndMs, keywords,
    }).then(result => {
      if (!live) return;
      setCues(result.cues);
      setError("");
    }).catch(reason => {
      if (!live) return;
      setCues([]);
      setError(String(reason));
    });
    return () => { live = false; };
  }, [transcript, baseMs, rangeStartMs, rangeEndMs, keywords, clipKey]);
  return { cues, error };
}

/** Live caption overlay drawn over the Studio video preview. */
export function StyledCaptionOverlay({ config, cues, rangeStartMs, rangeEndMs, position, playing, getTime }: {
  config: StyledCaptionConfig;
  cues: StyledCue[];
  rangeStartMs: number;
  rangeEndMs: number;
  position: number;
  playing: boolean;
  getTime: () => number;
}) {
  const rootRef = useRef<HTMLDivElement>(null);
  const getTimeRef = useRef(getTime);
  getTimeRef.current = getTime;
  const [box, setBox] = useState({ width: 0, height: 0 });
  const [liveMs, setLiveMs] = useState<number | null>(null);

  useLayoutEffect(() => {
    const element = rootRef.current;
    if (!element) return;
    const update = () => setBox({ width: element.clientWidth, height: element.clientHeight });
    update();
    const observer = new ResizeObserver(update);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!playing) {
      setLiveMs(null);
      return;
    }
    let live = true;
    let frame = 0;
    const tick = () => {
      if (!live) return;
      setLiveMs(Math.round(getTimeRef.current() * 1000));
      frame = requestAnimationFrame(tick);
    };
    tick();
    return () => { live = false; cancelAnimationFrame(frame); };
  }, [playing, cues, rangeStartMs]);

  const nowMs = liveMs ?? Math.round(position * 1000);
  const clipTime = nowMs - rangeStartMs;
  const length = rangeEndMs - rangeStartMs;
  let content: ReactElement | null = null;
  if (box.width > 0 && box.height > 0 && clipTime >= 0 && clipTime < length) {
    const cue = cues.find(item => item.startMs <= clipTime && clipTime < item.endMs);
    if (cue && cue.words.length > 0) {
      let words: StyledCueWord[] = cue.words;
      let animKey = "phrase-" + cue.startMs;
      if (config.motion === "words") {
        const current = cue.words.find(word => word.startMs <= clipTime && clipTime < word.endMs)
          ?? (clipTime >= cue.endMs ? cue.words[cue.words.length - 1] : undefined);
        if (!current) {
          words = [];
        } else {
          words = [current];
          animKey = "word-" + cue.startMs + "-" + current.startMs;
        }
      }
      if (words.length > 0) {
        const fontPx = Math.max(10, config.fontSize * Math.min(box.width, box.height) / 1080);
        const safeX = box.width * config.safeMargin / 100;
        const safeY = box.height * config.safeMargin / 100;
        const outlinePx = Math.max(1.5, fontPx / 12);
        const keywordsActive = cleanKeywords(config.keywords).length > 0;
        const place: CSSProperties = config.position === "top"
          ? { top: safeY }
          : config.position === "middle"
            ? { top: "50%", transform: "translateY(-50%)" }
            : { bottom: safeY };
        const look: CSSProperties = config.legibility === "outline"
          ? { WebkitTextStroke: outlinePx + "px #000", paintOrder: "stroke fill" }
          : { background: "rgba(0, 0, 0, 0.85)", padding: (fontPx * 0.16) + "px " + (fontPx * 0.34) + "px" };
        content = <div className="styled-caption-place" style={{ position: "absolute", left: safeX, right: safeX, display: "flex", justifyContent: "center", ...place }}>
          <span key={animKey}
            className={"styled-caption-text entrance-" + config.entrance + (config.legibility === "box" ? " box" : " outline")}
            style={{ fontFamily: "Arial, sans-serif", fontSize: fontPx, lineHeight: 1.18, fontWeight: config.bold ? 800 : 500,
              color: config.textColor, textAlign: "center", whiteSpace: "pre-wrap", overflowWrap: "anywhere", maxWidth: "100%", ...look }}>
            {words.map((word, index) => <span key={index} style={word.keyword && keywordsActive ? { color: config.keywordColor } : undefined}>
              {(index > 0 ? " " : "") + word.text}
            </span>)}
          </span>
        </div>;
      }
    }
  }
  return <div ref={rootRef} className="styled-caption-layer" aria-hidden="true">{content}</div>;
}

type StyledExport = { status: "saved"; folder: string; files: string[]; bytes: number; cues: number } | { status: "cancelled" };

const CAPTION_FORMATS = [
  { id: "vertical", label: "Vertical · 9:16 · 1080 × 1920" },
  { id: "square", label: "Square · 1:1 · 1080 × 1080" },
  { id: "widescreen", label: "Wide · 16:9 · 1920 × 1080" },
] as const;
type CaptionFormatId = (typeof CAPTION_FORMATS)[number]["id"];

/**
 * Caption styles panel: presets and look controls for animated captions, a live preview over the
 * Studio player, and export of burnt captions plus SRT and VTT subtitle files.
 */
export function StyledCaptions({ busy, hasEditor, sourceName, clipStartMs, durationMs, clipKey, transcript, onTranscriptReady,
  config, onConfigChange, startText, endText, onStartChange, onEndChange, cues, cuesError, run, announce, reportProgress }: {
  busy: boolean;
  hasEditor: boolean;
  sourceName: string | null;
  clipStartMs: number;
  durationMs: number;
  clipKey: string;
  transcript: Transcript | null;
  onTranscriptReady: (transcript: Transcript) => void;
  config: StyledCaptionConfig;
  onConfigChange: (config: StyledCaptionConfig) => void;
  startText: string;
  endText: string;
  onStartChange: (value: string) => void;
  onEndChange: (value: string) => void;
  cues: StyledCue[];
  cuesError: string;
  run: (name: "Exporting captioned clips" | "Making transcript", task: (operationId: number) => Promise<void>, onFailure?: () => void) => Promise<void>;
  announce: (message: string) => void;
  reportProgress: (value: { phase: string; percent: number }) => void;
}) {
  const [formats, setFormats] = useState<Record<CaptionFormatId, boolean>>({ vertical: true, square: false, widescreen: false });
  const [error, setError] = useState("");
  const [status, setStatus] = useState("");
  const [result, setResult] = useState<StyledExport | null>(null);

  useEffect(() => {
    setResult(null);
    setError("");
    setStatus("");
  }, [clipKey]);

  if (!hasEditor) return null;

  const baseMs = transcriptBaseMs(transcript, clipStartMs);
  const usable = transcript !== null && baseMs !== null;
  const range = captionRange(startText, endText, clipStartMs, durationMs);
  const rangeError = "error" in range ? range.error : "";
  const keywords = cleanKeywords(config.keywords);
  const chosen = CAPTION_FORMATS.filter(option => formats[option.id]).map(option => option.id);

  function set<K extends keyof StyledCaptionConfig>(key: K, value: StyledCaptionConfig[K]) {
    onConfigChange({ ...config, [key]: value });
  }

  function makeTranscript() {
    setError("");
    setStatus("");
    void run("Making transcript", async operationId => {
      const off = await listen<[number, number, number]>("studio-transcription-progress", ({ payload: [id, done, total] }) => {
        if (id !== operationId) return;
        reportProgress({
          phase: total ? "Making transcript · " + done + " of " + total + " windows" : "Preparing audio for transcription",
          percent: total ? Math.min(95, Math.round((done / total) * 100)) : 2,
        });
      });
      try {
        const created = await invoke<Transcript>("studio_transcribe_production", { operationId, source: "selectedClip" });
        onTranscriptReady(created);
        announce("Transcript ready. Captions show in the preview.");
      } finally {
        off();
      }
    });
  }

  function exportCaptions() {
    if (busy) return;
    if (!usable || !transcript || baseMs === null) {
      setError("Make a transcript first. XEN needs the local Whisper transcript to time captions.");
      return;
    }
    if (rangeError) {
      setError(rangeError);
      return;
    }
    if (!chosen.length) {
      setError("Choose at least one format: vertical, square or wide.");
      return;
    }
    if (!cues.length) {
      setError("No speech words were found in this clip range. Widen the clip range or make a new transcript.");
      return;
    }
    const clipRange = range as CaptionRange;
    const segments = nativeCaptionSegments(transcript, baseMs);
    const style = {
      preset: config.preset, motion: config.motion, entrance: config.entrance, fontSize: config.fontSize,
      bold: config.bold, textColor: config.textColor, legibility: config.legibility,
      position: config.position, safeMargin: config.safeMargin, keywords: config.keywords, keywordColor: config.keywordColor,
    };
    setError("");
    setStatus("");
    setResult(null);
    void run("Exporting captioned clips", async operationId => {
      const channel = new Channel<{ phase: string; percent: number }>();
      channel.onmessage = value => reportProgress(value);
      const outcome = await invoke<StyledExport | null>("studio_styled_caption_export", {
        segments, rangeStartMs: clipRange.startMs, rangeEndMs: clipRange.endMs,
        formats: chosen, style, operationId, progress: channel,
      });
      if (outcome?.status === "saved") {
        setResult(outcome);
        announce("Captioned clip and subtitle files saved.");
      }
    });
  }

  const savedMp4 = result?.status === "saved" ? result.files.filter(name => name.endsWith(".mp4")).length : 0;

  return <details className="panel studio-caption styled-captions" data-testid="styled-captions-panel">
    <summary id="styled-captions-heading" tabIndex={-1}>Caption styles (animated captions + SRT/VTT)</summary>
    <p>XEN burns styled animated captions into a clip and saves SRT and VTT subtitle files from the same cues. Timings come from the local Whisper transcript. Everything runs on this PC; no cloud service is used.</p>
    <p className="muted">Clip: <strong>{sourceName ?? "selected clip"}</strong>{durationMs > 0 ? " · length " + shortTime(durationMs) : ""}</p>
    {!usable
      ? <div className="highlight-missing">
        <p>No transcript for this video yet. XEN needs a transcript from the local Whisper pack to time the captions.</p>
        {transcript && baseMs === null && <p>This transcript uses production audio times, not the selected video clip. Make a new transcript of the selected video clip to time captions.</p>}
        <button type="button" className="primary" disabled={busy || durationMs <= 0} onClick={makeTranscript}>
          {busy ? "Working…" : "Make transcript"}
        </button>
      </div>
      : <>
        <fieldset className="styled-presets" disabled={busy}>
          <legend>Preset</legend>
          <div className="styled-preset-list">
            {CAPTION_PRESETS.map(preset => <label key={preset.id} className={"styled-preset" + (config.preset === preset.id ? " active" : "")}>
              <input type="radio" name="styled-caption-preset" checked={config.preset === preset.id}
                onChange={() => onConfigChange(applyCaptionPreset(config, preset.id))} />
              <span><strong>{preset.label}</strong><small>{preset.description}</small></span>
            </label>)}
          </div>
        </fieldset>
        <div className="styled-controls">
          <label>Motion
            <select value={config.motion} disabled={busy} onChange={event => set("motion", event.target.value as CaptionMotion)}>
              <option value="words">Word by word</option>
              <option value="phrase">Phrase pop-in</option>
            </select>
          </label>
          <label>Entrance
            <select value={config.entrance} disabled={busy} onChange={event => set("entrance", event.target.value as CaptionEntrance)}>
              <option value="fade">Short fade</option>
              <option value="pop">Pop</option>
            </select>
          </label>
          <label>Font size
            <input type="number" min={20} max={160} step={2} value={config.fontSize} disabled={busy}
              onChange={event => set("fontSize", Math.max(20, Math.min(160, Math.round(Number(event.target.value) || 20))))} />
          </label>
          <label className="settings-checkbox styled-check">
            <input type="checkbox" checked={config.bold} disabled={busy} onChange={event => set("bold", event.target.checked)} />
            Bold
          </label>
          <label>Text colour
            <input type="color" value={config.textColor} disabled={busy} onChange={event => set("textColor", event.target.value)} />
          </label>
          <label>Legibility
            <select value={config.legibility} disabled={busy} onChange={event => set("legibility", event.target.value as CaptionLegibility)}>
              <option value="outline">Outline</option>
              <option value="box">Box</option>
            </select>
          </label>
          <label>Position
            <select value={config.position} disabled={busy} onChange={event => set("position", event.target.value as CaptionPosition)}>
              <option value="top">Top</option>
              <option value="middle">Middle</option>
              <option value="bottom">Bottom</option>
            </select>
          </label>
          <label>Safe margin
            <span className="styled-range-row">
              <input type="range" min={0} max={30} step={1} value={config.safeMargin} disabled={busy}
                aria-label="Safe margin percent" onChange={event => set("safeMargin", Number(event.target.value))} />
              <span>{config.safeMargin}%</span>
            </span>
          </label>
        </div>
        <p className="muted">Font size is in pixels at a 1080 wide or tall frame and scales with each export size. The safe margin keeps text inside the safe zone of 9:16 video.</p>
        <div className="styled-controls">
          <label>Keywords (comma separated)
            <input type="text" value={config.keywords} maxLength={400} disabled={busy} placeholder="For example: letter, sign, welcome"
              onChange={event => set("keywords", event.target.value)} />
          </label>
          <label>Keyword colour
            <input type="color" value={config.keywordColor} disabled={busy} onChange={event => set("keywordColor", event.target.value)} />
          </label>
        </div>
        {keywords.length === 0
          ? <p className="muted" role="status">Keyword colour is off. Add one or more keywords to use it.</p>
          : <p className="muted" role="status">Keyword colour applies to {keywords.length} {keywords.length === 1 ? "word" : "words"}: {keywords.slice(0, 8).join(", ")}{keywords.length > 8 ? "…" : ""}. Matching ignores capital letters and punctuation.</p>}
        <div className="studio-caption-actions styled-range">
          <label>Clip start
            <input type="text" value={startText} disabled={busy} placeholder={shortTime(clipStartMs)}
              onChange={event => onStartChange(event.target.value)} />
          </label>
          <label>Clip end
            <input type="text" value={endText} disabled={busy} placeholder={shortTime(clipStartMs + durationMs)}
              onChange={event => onEndChange(event.target.value)} />
          </label>
          <button type="button" className="secondary" disabled={busy || (!startText && !endText)}
            onClick={() => { onStartChange(""); onEndChange(""); }}>Use full clip</button>
        </div>
        {rangeError
          ? <p className="message error" role="alert">{rangeError}</p>
          : <p className="muted" role="status">Captioned range: {shortTime((range as CaptionRange).startMs)} to {shortTime((range as CaptionRange).endMs)} · {(((range as CaptionRange).endMs - (range as CaptionRange).startMs) / 1000).toFixed(1)} s. Subtitle times start at 0:00 of this range.</p>}
        {cuesError && <p className="message error" role="alert">{cuesError}</p>}
        {!rangeError && !cuesError && cues.length === 0 &&
          <p className="message neutral" role="status">No speech words were found in this clip range. Widen the clip range or make a new transcript.</p>}
        <fieldset className="clip-finder-formats" disabled={busy}>
          <legend>Export formats</legend>
          {CAPTION_FORMATS.map(option => <label key={option.id} className="settings-checkbox">
            <input type="checkbox" checked={formats[option.id]} onChange={event => {
              setFormats(current => ({ ...current, [option.id]: event.target.checked }));
              setError("");
            }} />
            {option.label}
          </label>)}
        </fieldset>
        <div className="studio-caption-actions">
          <button type="button" className="primary" disabled={busy || !usable || Boolean(rangeError) || cues.length === 0 || chosen.length === 0}
            onClick={exportCaptions}>
            {busy ? "Working…" : "Export captioned clip"}
          </button>
        </div>
        <p className="muted">XEN asks for an output folder, burns the captions into one MP4 per chosen format with the shared Studio project overlays, logo and audio bed, and saves SRT and VTT subtitle files from the same cues. Existing files are never replaced; XEN adds a number to the name instead. The cues count: {cues.length}.</p>
      </>}
    {error && <p className="message error" role="alert">{error}</p>}
    {status && <p role="status">{status}</p>}
    {result?.status === "saved" &&
      <p role="status">Saved {savedMp4} captioned {savedMp4 === 1 ? "clip" : "clips"} and SRT and VTT subtitle files in {result.folder}: {result.files.join(", ")}. {result.cues} cues.</p>}
    <p className="muted">With no keywords the keyword colour does nothing. Caption preview appears over the Studio player when the playhead is on speech inside the chosen range.</p>
  </details>;
}
