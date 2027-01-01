import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { shortTime } from "./ClipFinder";

export type TranscriptWord = { startMs: number; endMs: number; text: string };
export type Segment = { startMs: number; endMs: number; text: string; words?: TranscriptWord[] };
export type TranscriptCut = { startMs: number; endMs: number };
export type Transcript = {
  source: string;
  segments: Segment[];
  contestedBoundaries: number;
  untimed: { window: number; proposedStartMs: number; text: string }[];
  timelineOffsetMs: number | null;
  timelineBasis: string | null;
  engine?: string;
  enginePath?: string;
};
export type TranscriptionJob = "Verifying transcription pack" | "Transcribing local media";
type Status = "installed" | "notInstalled" | "corrupt" | "unavailable";
type Input = "file" | "selectedClip" | "originalAudio" | "narration" | "productionMix";

const fillerWords = /\b(?:u+m+|u+h+|e+r+m?|a+h+|h+m+|m+h?m+|you know|i mean)\b[,]?/gi;
const pauseChoices = [500, 800, 1000, 1500, 2000];

/** Remove common filler sounds and phrases from one line of transcript text. */
export function removeFillers(text: string) {
  let removed = 0;
  const cleaned = text
    .replace(fillerWords, () => { removed += 1; return ""; })
    .replace(/\s+([,.!?;:])/g, "$1")
    .replace(/\s{2,}/g, " ")
    .replace(/^[\s,]+/, "")
    .trim();
  return { cleaned: removed > 0 ? cleaned : text, removed };
}

function transcriptText(segments: Segment[]) {
  return segments.map(segment => segment.text.trim()).filter(Boolean).join("\n");
}

export function TranscriptionWorkspace({ visible, busy, hasProject, canPlace, seek, clipStartMs, run, place, cut, pauseCut, addHighlight, announce, onTranscript }: {
  visible: boolean;
  busy: boolean;
  hasProject: boolean;
  canPlace: boolean;
  seek?: (seconds: number) => void;
  clipStartMs: number;
  run: (name: TranscriptionJob, task: (operationId: number) => Promise<void>) => Promise<void>;
  place: (segments: Segment[], timelineOffsetMs: number | null, timelineBasis: string | null) => void;
  cut: (ranges: TranscriptCut[]) => Promise<void>;
  pauseCut: (minPauseMs: number) => Promise<{ cuts: number; removedMs: number } | null>;
  addHighlight: (name: string, startMs: number, endMs: number) => void;
  announce: (message: string) => void;
  onTranscript?: (transcript: Transcript | null) => void;
}) {
  const [status, setStatus] = useState<Status>();
  const [input, setInput] = useState<Input>("file");
  const [transcript, setTranscript] = useState<Transcript>();
  const [progress, setProgress] = useState("");
  const [query, setQuery] = useState("");
  const [notice, setNotice] = useState("");
  const [error, setError] = useState("");
  const [picked, setPicked] = useState<number[]>([]);
  const [pauseMs, setPauseMs] = useState(800);
  useEffect(() => {
    if (!visible || status !== undefined) return;
    let live = true;
    void invoke<Status>("studio_transcription_status").then(result => { if (live) setStatus(result); }).catch(() => {});
    return () => { live = false; };
  }, [visible, status]);

  useEffect(() => {
    onTranscript?.(transcript ?? null);
  }, [transcript, onTranscript]);

  function install() {
    void run("Verifying transcription pack", async operationId => {
      if (await invoke<boolean>("studio_transcription_install", { operationId })) {
        setStatus(await invoke<Status>("studio_transcription_status"));
        announce("Local transcription pack verified.");
      }
    });
  }

  function transcribe() {
    const source = hasProject ? input : "file";
    void run("Transcribing local media", async operationId => {
      const off = await listen<[number, number, number]>("studio-transcription-progress", ({payload: [id, done, total]}) => {
        if (id === operationId) {
          setProgress(total ? `${done} of ${total} recognition windows processed` : "Preparing production audio");
        }
      });
      try {
        const result = source === "file"
          ? await invoke<Transcript | null>("studio_transcribe_file", { operationId })
          : await invoke<Transcript>("studio_transcribe_production", { operationId, source });
        if (result) {
          setTranscript(result);
          setQuery("");
          setPicked([]);
          setNotice("");
          setError("");
          announce("Transcription ready for review.");
        }
      } finally {
        off();
        setProgress("");
      }
    });
  }

  function edit(index: number, text: string) {
    setTranscript(current => current && {
      ...current, segments: current.segments.map((segment, i) => i === index ? { ...segment, text } : segment),
    });
  }

  async function removeAllFillers() {
    if (!transcript) return;
    let localModel = "";
    try {
      const snapshot = await invoke<{ ollamaRunning: boolean; ollamaModel: string }>("tools_snapshot");
      if (snapshot.ollamaRunning && snapshot.ollamaModel) localModel = snapshot.ollamaModel;
    } catch {
      localModel = "";
    }
    if (localModel) {
      try {
        const cleaned: string[] = [];
        const segments = [];
        for (const segment of transcript.segments) {
          if (!segment.text.trim()) {
            segments.push(segment);
            continue;
          }
          const result = await invoke<{ text: string; engine: string; usedModel: boolean }>("caption_cleanup", { text: segment.text });
          if (result.usedModel && result.text.trim()) {
            cleaned.push(result.engine);
            segments.push({ ...segment, text: result.text });
          } else {
            segments.push(segment);
          }
        }
        if (cleaned.length === 0) {
          setNotice("No caption text was changed by the local model.");
          setError("");
          return;
        }
        setTranscript({ ...transcript, segments });
        setNotice(`Cleaned ${cleaned.length} ${cleaned.length === 1 ? "segment" : "segments"} with ${cleaned[0]}. Check the text before adding captions.`);
        setError("");
        return;
      } catch (reason) {
        console.warn("Local caption cleanup failed; using built-in filler removal.", reason);
      }
    }
    // No Ollama: keep the existing no-model filler removal path unchanged.
    let removed = 0;
    let lines = 0;
    const segments = transcript.segments.map(segment => {
      const result = removeFillers(segment.text);
      removed += result.removed;
      if (result.removed > 0) lines += 1;
      return result.removed > 0 ? { ...segment, text: result.cleaned } : segment;
    });
    if (removed === 0) {
      setNotice("No filler words were found in the transcript.");
      setError("");
      return;
    }
    setTranscript({ ...transcript, segments });
    setNotice(`Removed ${removed} filler ${removed === 1 ? "word" : "words"} from ${lines} ${lines === 1 ? "segment" : "segments"}. Check the text before adding captions.`);
    setError("");
  }

  async function copyText(clean: boolean) {
    if (!transcript) return;
    const segments = clean
      ? transcript.segments.map(segment => ({ ...segment, text: removeFillers(segment.text).cleaned }))
      : transcript.segments;
    const text = transcriptText(segments);
    if (!text) {
      setError("There is no transcript text to copy.");
      return;
    }
    try {
      await invoke("write_clipboard", { text });
      setError("");
      setNotice(clean ? "Transcript copied without filler words." : "Transcript copied.");
    } catch (reason) {
      setNotice("");
      setError(String(reason));
    }
  }

  // Transcript times are source times when they come from a local media file (no offset),
  // and clip-relative times when they come from "Selected clip audio".
  const sourceBaseMs = transcript
    ? transcript.timelineOffsetMs === null
      ? 0
      : transcript.source === "Selected clip audio" ? clipStartMs : null
    : null;

  function togglePick(index: number) {
    setPicked(current => current.includes(index) ? current.filter(item => item !== index) : [...current, index]);
    setError("");
  }

  function selectionRange() {
    if (!transcript || sourceBaseMs === null || picked.length === 0) return null;
    const first = Math.min(...picked);
    const last = Math.max(...picked);
    const segments = transcript.segments;
    if (first < 0 || last >= segments.length) return null;
    const startMs = sourceBaseMs + segments[first].startMs;
    const endMs = sourceBaseMs + segments[last].endMs;
    if (endMs <= startMs) return null;
    return {
      first, last, startMs, endMs,
      label: segments[first].text.trim().split(/\s+/).filter(Boolean).slice(0, 5).join(" ").slice(0, 40) || "Transcript clip",
    };
  }

  async function runCut(ranges: TranscriptCut[], message: string) {
    setError("");
    setNotice("");
    try {
      await cut(ranges);
      setPicked([]);
      setNotice(message);
      announce(message);
    } catch (reason) {
      setNotice("");
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  function cutSelected() {
    const selection = selectionRange();
    if (!selection) return;
    const length = ((selection.endMs - selection.startMs) / 1000).toFixed(1);
    void runCut(
      [{ startMs: selection.startMs, endMs: selection.endMs }],
      `Cut ${length} s (segments ${selection.first + 1} to ${selection.last + 1}) from the video. Check the preview.`,
    );
  }

  function makeHighlight() {
    const selection = selectionRange();
    if (!selection) return;
    addHighlight(selection.label, selection.startMs, selection.endMs);
    setError("");
    setNotice(`Selection added to Clip finder: ${shortTime(selection.startMs)} to ${shortTime(selection.endMs)}. Pick the formats there and export.`);
    announce("Selection added to Clip finder as a highlight range.");
  }

  function removeFillersFromVideo() {
    if (!transcript || sourceBaseMs === null) return;
    const ranges: TranscriptCut[] = [];
    let words = 0;
    for (const segment of transcript.segments) {
      const text = segment.text;
      const span = segment.endMs - segment.startMs;
      if (!text.trim() || span <= 0) continue;
      fillerWords.lastIndex = 0;
      let match: RegExpExecArray | null;
      while ((match = fillerWords.exec(text)) !== null) {
        if (!match[0]) { fillerWords.lastIndex += 1; continue; }
        const startMs = sourceBaseMs + segment.startMs + Math.round((match.index / text.length) * span);
        const endMs = sourceBaseMs + segment.startMs + Math.round(((match.index + match[0].length) / text.length) * span);
        if (endMs > startMs) {
          ranges.push({ startMs, endMs });
          words += 1;
        }
      }
    }
    if (!ranges.length) {
      setError("");
      setNotice("No filler words were found in the transcript.");
      return;
    }
    void runCut(ranges, `Removed ${words} filler ${words === 1 ? "word" : "words"} from the video. Check the preview.`);
  }

  async function removePausesFromVideo() {
    if (busy || !hasProject) return;
    setError("");
    setNotice("");
    const result = await pauseCut(pauseMs);
    if (!result) { setNotice(""); return; }
    if (result.cuts === 0) {
      setNotice(`No pauses of ${(pauseMs / 1000).toFixed(1)} s or longer were found.`);
      return;
    }
    setPicked([]);
    const seconds = (result.removedMs / 1000).toFixed(1);
    const message = `Removed ${result.cuts} long ${result.cuts === 1 ? "pause" : "pauses"} (${seconds} s) from the video. Check the preview.`;
    setNotice(message);
    announce(message);
  }

  if (!status || status === "unavailable") return null;
  const needle = query.trim().toLowerCase();
  const rows = transcript
    ? transcript.segments.map((segment, index) => ({ segment, index }))
      .filter(row => !needle || row.segment.text.toLowerCase().includes(needle))
    : [];
  const totalWords = transcript ? transcriptText(transcript.segments).split(/\s+/).filter(Boolean).length : 0;
  const selection = selectionRange();
  const canCut = Boolean(transcript && sourceBaseMs !== null && transcript.segments.length > 0);

  return <details className="panel studio-caption">
    <summary>Transcription</summary>
    <p>Whisper tiny.en · Local English speech recognition</p>
    {status === "notInstalled" && <button type="button" className="secondary" disabled={busy} onClick={install}>Install transcription pack</button>}
    {status === "corrupt" && <p role="alert">The local transcription pack failed verification.</p>}
    {status === "installed" && <div className="studio-caption-actions">
      <label>Transcription source <select value={hasProject ? input : "file"}
        disabled={busy || Boolean(transcript)} onChange={event => setInput(event.target.value as Input)}>
        <option value="file">Local media file</option>
        <option value="selectedClip" disabled={!hasProject}>Selected video clip</option>
        <option value="originalAudio" disabled={!hasProject}>Original production audio</option>
        <option value="narration" disabled={!hasProject}>Narration track</option>
        <option value="productionMix" disabled={!hasProject}>Mixed production audio</option>
      </select></label>
      <button type="button" className="secondary" disabled={busy || Boolean(transcript)} onClick={transcribe}>Transcribe</button>
    </div>}
    <p role="status">{progress}</p>
    {transcript && <>
      <p data-testid="transcript-engine">Engine <strong>{transcript.engine ?? "Bundled Whisper tiny.en (sherpa-onnx)"}</strong>{transcript.enginePath ? ` · ${transcript.enginePath}` : ""}.</p>
      <p>Source <strong>{transcript.source}</strong>. Review the recognized text before adding captions.
        {" "}{transcript.segments.length} {transcript.segments.length === 1 ? "segment" : "segments"} · {totalWords} {totalWords === 1 ? "word" : "words"}.</p>
      {transcript.contestedBoundaries > 0 &&
        <p>{transcript.contestedBoundaries} overlapping recognition results differed. Check the transcript against the original audio.</p>}
      {transcript.untimed.length > 0 && <details>
        <summary>Speech without a usable timestamp ({transcript.untimed.length})</summary>
        <p>Check these lines against the audio and place them manually if applicable.</p>
        <ul>{transcript.untimed.map((item, index) => <li key={index}>{item.text}</li>)}</ul>
      </details>}
      <div className="studio-caption-actions transcript-tools">
        <label>Search transcript <input type="search" value={query} disabled={busy} placeholder="Find a word or phrase"
          onChange={event => setQuery(event.target.value)} /></label>
        <button type="button" className="secondary" disabled={busy} onClick={() => void copyText(false)}>Copy transcript</button>
        <button type="button" className="secondary" disabled={busy} onClick={() => void copyText(true)}>Copy without filler words</button>
        <button type="button" className="secondary" disabled={busy} onClick={() => void removeAllFillers()}>Clean captions (local model when available)</button>
      </div>
      {needle && <p role="status">{rows.length} of {transcript.segments.length} {transcript.segments.length === 1 ? "segment matches" : "segments match"} “{query.trim()}”.</p>}
      {error && <p className="message error" role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {rows.length === 0
        ? <p className="muted">No segment matches this search. Clear the search to see the full transcript.</p>
        : <ol className="studio-transcript-segments">
          {rows.map(({ segment, index }) => <li key={segment.startMs}>
            <label>
              <span className="transcript-pick-head">
                <input type="checkbox" className="transcript-check" checked={picked.includes(index)} disabled={busy}
                  aria-label={"Use segment " + (index + 1) + " in the cut range"} onChange={() => togglePick(index)} />
                Segment {index + 1} · {((segment.startMs + (transcript.timelineOffsetMs ?? 0)) / 1000).toFixed(2)}–{((segment.endMs + (transcript.timelineOffsetMs ?? 0)) / 1000).toFixed(2)} s
              </span>
              <textarea rows={2} value={segment.text} disabled={busy} onChange={event => edit(index, event.target.value)} />
            </label>
            {seek && <button type="button" className="secondary transcript-jump" disabled={busy}
              aria-label={"Jump to segment " + (index + 1) + " at " + ((segment.startMs + (transcript.timelineOffsetMs ?? 0)) / 1000).toFixed(2) + " seconds"}
              onClick={() => seek((segment.startMs + (transcript.timelineOffsetMs ?? 0)) / 1000)}>
              Jump to {((segment.startMs + (transcript.timelineOffsetMs ?? 0)) / 1000).toFixed(2)} s
            </button>}
          </li>)}
        </ol>}
      {transcript.segments.length > 0 && <div className="transcript-cut">
        <h4>Cut from video</h4>
        {!canCut
          ? <p className="muted">Cut actions work with a transcript of the selected video clip or a local media file. This transcript uses production audio times ({transcript.source}). Transcribe the selected clip to cut video by text.</p>
          : <>
            <p className="muted">Tick segments above to set a text range. The range runs from the first ticked segment to the last.</p>
            {selection && <p role="status">Selected segments {selection.first + 1} to {selection.last + 1} · {shortTime(selection.startMs)} to {shortTime(selection.endMs)} · {((selection.endMs - selection.startMs) / 1000).toFixed(1)} s</p>}
            <div className="studio-caption-actions">
              <button type="button" className="primary" disabled={busy || !selection} onClick={cutSelected}>Cut selected range from video</button>
              <button type="button" className="secondary" disabled={busy || !selection} onClick={makeHighlight}>Send selection to Clip finder</button>
              {picked.length > 0 && <button type="button" className="secondary" disabled={busy} onClick={() => setPicked([])}>Clear selection</button>}
            </div>
            <div className="studio-caption-actions">
              <button type="button" className="secondary" disabled={busy} onClick={removeFillersFromVideo}>Remove filler words from video</button>
            </div>
            <p className="muted">Cut actions remove the time from the selected clip and join the remaining parts. Captions and audio keep the old timeline and become stale; check them after a cut. Undo restores one cut. Clip finder exports highlight clips in vertical, square and wide formats.</p>
          </>}
        <div className="studio-caption-actions">
          <label>Long pause
            <select value={pauseMs} disabled={busy} onChange={event => setPauseMs(Number(event.target.value))}>
              {pauseChoices.map(choice => <option key={choice} value={choice}>{(choice / 1000).toFixed(1)} s</option>)}
            </select>
          </label>
          <button type="button" className="secondary" disabled={busy || !hasProject} onClick={() => void removePausesFromVideo()}>Remove long pauses from video</button>
        </div>
        <p className="muted">Pause removal listens to the sound of the selected clip, cuts pauses at or above the chosen length, and keeps about 0.2 s of quiet beside each word. Transcribe to use the text cut actions.</p>
      </div>}
      <div className="studio-caption-actions">
        <button type="button" className="secondary" disabled={busy || !canPlace || transcript.segments.length === 0 || transcript.segments.some(segment => !segment.text.trim())}
          onClick={() => place(transcript.segments, transcript.timelineOffsetMs, transcript.timelineBasis)}>
          {transcript.timelineOffsetMs === null ? "Add captions at playhead" : "Add captions at production times"}
        </button>
        <button type="button" className="secondary" disabled={busy} onClick={() => { setTranscript(undefined); setQuery(""); setPicked([]); setNotice(""); setError(""); }}>Clear transcript</button>
      </div>
    </>}
  </details>;
}
