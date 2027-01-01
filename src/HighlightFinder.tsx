import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { shortTime } from "./ClipFinder";
import type { Segment as TranscriptSegment, Transcript } from "./TranscriptionWorkspace";

type HighlightPick = {
  startMs: number;
  endMs: number;
  score: number;
  firstLine: string;
  reason: string;
};

type HighlightOutcome = {
  status: "found" | "empty";
  picks: HighlightPick[];
  message: string;
  reason: string | null;
  durationMs: number;
  keyword: string | null;
};

/**
 * Auto highlight finder. Reads the local transcript and the audio energy of the selected clip,
 * then suggests up to 10 moments of 15 to 60 seconds. Accepted picks go to Clip finder.
 */
export function HighlightFinder({ busy, hasEditor, sourceName, clipStartMs, durationMs, clipKey, transcript, onTranscriptReady, seek, playRange, run, announce, reportProgress }: {
  busy: boolean;
  hasEditor: boolean;
  sourceName: string | null;
  clipStartMs: number;
  durationMs: number;
  clipKey: string;
  transcript: Transcript | null;
  onTranscriptReady: (transcript: Transcript) => void;
  seek?: (seconds: number) => void;
  playRange?: (startSeconds: number, endSeconds: number) => void;
  run: (name: "Finding highlights", task: (operationId: number) => Promise<void>) => Promise<void>;
  announce: (message: string) => void;
  reportProgress: (value: { phase: string; percent: number }) => void;
}) {
  const [keyword, setKeyword] = useState("");
  const [result, setResult] = useState<HighlightOutcome | null>(null);
  const [accepted, setAccepted] = useState<string[]>([]);
  const [notice, setNotice] = useState("");

  useEffect(() => {
    setResult(null);
    setAccepted([]);
    setNotice("");
  }, [clipKey]);

  if (!hasEditor) return null;

  // Transcript times are source-file times for a local file (no offset),
  // and clip-relative times for "Selected clip audio".
  const baseMs = transcript
    ? transcript.timelineOffsetMs === null
      ? 0
      : transcript.source === "Selected clip audio" ? clipStartMs : null
    : null;
  const usable = transcript && baseMs !== null && transcript.segments.length > 0;

  async function findWith(operationId: number, segments: TranscriptSegment[], base: number) {
    const channel = new Channel<{ phase: string; percent: number }>();
    channel.onmessage = value => reportProgress(value);
    const outcome = await invoke<HighlightOutcome>("studio_highlights_find", {
      segments: segments.map(segment => ({
        startMs: Math.round(segment.startMs + base),
        endMs: Math.round(segment.endMs + base),
        text: segment.text,
      })),
      keyword: keyword.trim() || null,
      operationId,
      progress: channel,
    });
    setResult(outcome);
    setAccepted([]);
    setNotice("");
    announce(outcome.status === "found"
      ? `Found ${outcome.picks.length} highlight ${outcome.picks.length === 1 ? "pick" : "picks"}. Accept a pick to add it to Clip finder.`
      : outcome.message);
  }

  function find() {
    if (!transcript || baseMs === null) return;
    const segments = transcript.segments;
    const base = baseMs;
    void run("Finding highlights", operationId => findWith(operationId, segments, base));
  }

  function makeAndFind() {
    void run("Finding highlights", async operationId => {
      const off = await listen<[number, number, number]>("studio-transcription-progress", ({ payload: [id, done, total] }) => {
        if (id !== operationId) return;
        reportProgress({
          phase: total ? `Making transcript · ${done} of ${total} windows` : "Preparing audio for transcription",
          percent: total ? Math.min(50, Math.round((done / total) * 50)) : 2,
        });
      });
      try {
        const created = await invoke<Transcript>("studio_transcribe_production", { operationId, source: "selectedClip" });
        onTranscriptReady(created);
        const base = created.timelineOffsetMs === null ? 0 : clipStartMs;
        await findWith(operationId, created.segments, base);
      } finally {
        off();
      }
    });
  }

  function accept(pick: HighlightPick, index: number) {
    const id = pick.startMs + "-" + pick.endMs;
    const label = pick.firstLine.split(/\s+/).filter(Boolean).slice(0, 5).join(" ").slice(0, 40) || "Highlight " + (index + 1);
    window.dispatchEvent(new CustomEvent("xen-clipfinder-add", { detail: { name: label, startMs: pick.startMs, endMs: pick.endMs } }));
    setAccepted(current => current.includes(id) ? current : [...current, id]);
    setNotice(`Pick #${index + 1} added to Clip finder: ${shortTime(pick.startMs)} to ${shortTime(pick.endMs)}. Pick formats and export there.`);
    announce("Highlight pick added to Clip finder.");
  }

  return <details className="panel studio-caption highlight-finder">
    <summary>Auto highlight finder</summary>
    <p>XEN reads the local transcript of this clip and its audio energy, then finds the best moments that last 15 to 60 seconds. Accept a pick to add it to Clip finder, then export it with the shared Studio project overlays, logo and audio bed. Everything runs on this PC; no cloud service is used.</p>
    <p className="muted">Clip: <strong>{sourceName ?? "selected clip"}</strong>{durationMs > 0 ? " · length " + shortTime(durationMs) : ""}</p>
    <div className="studio-caption-actions clip-finder-form">
      <label>Keyword (optional)
        <input type="text" value={keyword} maxLength={60} disabled={busy} placeholder="For example: zoo"
          onChange={event => setKeyword(event.target.value)} />
      </label>
    </div>
    {usable
      ? <div className="studio-caption-actions">
        <button type="button" className="primary" disabled={busy || durationMs <= 0} onClick={find}>
          {busy ? "Working…" : "Find highlights"}
        </button>
      </div>
      : <div className="highlight-missing">
        <p>No transcript for this video yet. XEN needs a transcript from the local Whisper pack to find highlights.</p>
        <button type="button" className="primary" disabled={busy || durationMs <= 0} onClick={makeAndFind}>
          Make transcript and find highlights
        </button>
      </div>}
    {result?.status === "empty" && <p className="message neutral" role="status">{result.message}</p>}
    {result?.status === "found" && <>
      <p role="status">{result.message}</p>
      <ol className="highlight-picks" aria-label="Highlight picks">
        {result.picks.map((pick, index) => {
          const id = pick.startMs + "-" + pick.endMs;
          const isAccepted = accepted.includes(id);
          return <li key={id} className="highlight-pick">
            <div className="highlight-pick-head">
              <strong>#{index + 1} · Score {pick.score}/100</strong>
              <span>{shortTime(pick.startMs)} to {shortTime(pick.endMs)} · {((pick.endMs - pick.startMs) / 1000).toFixed(1)} s</span>
            </div>
            <p className="highlight-pick-line">{pick.firstLine}</p>
            <p className="highlight-pick-reason">{pick.reason}</p>
            <div className="post-actions">
              <button type="button" className="secondary" disabled={busy || (!playRange && !seek)}
                onClick={() => playRange ? playRange(pick.startMs / 1000, pick.endMs / 1000) : seek?.(pick.startMs / 1000)}>
                Play preview
              </button>
              <button type="button" className="primary" disabled={busy || isAccepted} onClick={() => accept(pick, index)}>
                {isAccepted ? "Added to Clip finder" : "Accept"}
              </button>
            </div>
          </li>;
        })}
      </ol>
    </>}
    {notice && <p role="status">{notice}</p>}
    <p className="muted">Scores use length (15 to 60 seconds), speech density, sentence boundaries, average loudness and the optional keyword. Accepted picks are editable ranges in Clip finder, and export the same way as manual ranges.</p>
  </details>;
}
