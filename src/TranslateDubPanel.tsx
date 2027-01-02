import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";

type Speaker = { id: string; label: string; pitchHz: number; rateWps: number; brightnessHz?: number };
type Turn = {
  id: string; speakerId: string; startMs: number; endMs: number;
  pauseBeforeMs: number; pauseAfterMs: number; energyDb: number; pitchHz: number;
  wordsPerSecond: number; brightnessHz?: number; uncertain?: boolean; overlap?: boolean; sourceText: string; translatedText: string; translationState: string;
};
type VoiceChoice = {
  speakerId: string; speakerLabel: string; speakerPitchHz: number; speakerRateWps: number;
  voice: string; voicePath: string; voicePitchHz: number; voiceRateWps: number; speakerBrightnessHz?: number; voiceBrightnessHz?: number; reused?: boolean; reason: string;
};
type Bucket = { label: string; turns: number };
type Timing = {
  turnCount: number; worstOverflowMs: number; stretchedBeyondSmall: number; smallRatio: number;
  maxTempo: number; ratios: number[]; buckets: Bucket[]; clippedTurns: number; note: string;
};
type View = {
  targetLanguage: string; sourceNote: string; speakers: Speaker[]; turns: Turn[];
  translatorProvider: string; translatorEngine: string; translatorModel: string;
  translatorReady: boolean; translatorNow: string;
  piperReady: boolean; piperPath: string; piperVersion: string; piperVoices: string[]; piperVoiceCount: number;
  voiceChoices: VoiceChoice[]; timing: Timing | null;
  dubWav: string; dubWavBytes: number; dubWavSeconds: number;
  captionsSrtPath: string; captionsVttPath: string; captionsSrt: string; captionsVtt: string;
  captionsIncludeLabels: boolean; captionsSrtBytes: number; captionsVttBytes: number;
  originalCaptions: number; hasTranscript: boolean; projectFolder: string; audioTrack: string;
  audioClipId: string | null; note: string;
};
type Progress = { operationId: number; phase: string; done: number; total: number };
type StyledResult = { status: "saved"; folder: string; files: string[]; bytes: number; cues: number } | { status: "cancelled" };
type ExportProgress = { phase: string; percent: number };

let nextOperation = 1;

function TurnRow({ turn, speaker, busy, save }: {
  turn: Turn; speaker: Speaker | undefined; busy: boolean;
  save: (id: string, text: string) => Promise<void>;
}) {
  const [text, setText] = useState(turn.translatedText);
  useEffect(() => { setText(turn.translatedText); }, [turn.translatedText]);
  const label = speaker ? speaker.label : turn.speakerId;
  return <li className="dub-turn" data-testid={"dub-turn-" + turn.id} data-speaker={turn.speakerId}>
    <div className="dub-turn-meta">
      <strong>{label} · {turn.speakerId}</strong>
      {turn.overlap && <span className="dub-state" data-testid={"dub-overlap-" + turn.id}>overlap flagged, not separated</span>}
      {turn.uncertain && !turn.overlap && <span className="dub-state" data-testid={"dub-uncertain-" + turn.id}>uncertain speaker</span>}
      <span>{(turn.startMs / 1000).toFixed(2)}s – {(turn.endMs / 1000).toFixed(2)}s</span>
      <span>pause before {turn.pauseBeforeMs} ms · after {turn.pauseAfterMs} ms</span>
      <span>F0 {turn.pitchHz.toFixed(0)} Hz · brightness {(turn.brightnessHz ?? 0).toFixed(0)} Hz · {turn.energyDb.toFixed(1)} dB · {turn.wordsPerSecond.toFixed(2)} w/s</span>
      <span className="dub-state">{turn.translationState}</span>
    </div>
    <p className="dub-source">{turn.sourceText}</p>
    <label>Translation
      <textarea aria-label={"Translation for turn " + turn.id} value={text} disabled={busy} maxLength={512}
        onChange={event => setText(event.target.value)} rows={2} />
    </label>
    <button type="button" className="secondary" disabled={busy || !text.trim() || text === turn.translatedText}
      onClick={() => void save(turn.id, text)}>Save turn</button>
  </li>;
}

export function TranslateDubPanel({ busy, clipStartMs, clipDurationMs, onRefresh, onStatus }: {
  busy: boolean; clipStartMs: number; clipDurationMs: number;
  onRefresh: () => void; onStatus: (message: string) => void;
}) {
  const [view, setView] = useState<View | null>(null);
  const [language, setLanguage] = useState("Spanish");
  const [includeLabels, setIncludeLabels] = useState(true);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [working, setWorking] = useState("");
  const [progress, setProgress] = useState("");
  const [rename, setRename] = useState<{ id: string; label: string }>({ id: "", label: "" });
  const [merge, setMerge] = useState({ from: "", into: "" });
  const [burn, setBurn] = useState("");
  const operation = useRef<number | null>(null);
  const disabled = busy || Boolean(working);

  async function load() {
    try {
      const value = await invoke<View>("studio_translation_view");
      setView(value);
      if (value.targetLanguage) setLanguage(value.targetLanguage);
      setIncludeLabels(value.captionsIncludeLabels);
      if (value.speakers.length > 1 && !value.speakers.some(item => item.id === merge.from)) {
        setMerge({ from: value.speakers[1].id, into: value.speakers[0].id });
      }
      if (value.speakers.length > 0 && !value.speakers.some(item => item.id === rename.id)) {
        setRename({ id: value.speakers[0].id, label: value.speakers[0].label });
      }
    } catch (reason) { setError(String(reason)); }
  }

  useEffect(() => { void load(); }, [clipStartMs, clipDurationMs]);

  useEffect(() => {
    let stop: (() => void) | undefined;
    let live = true;
    void listen<Progress>("studio-translation-progress", event => {
      if (!live) return;
      const value = event.payload;
      if (operation.current !== null && value.operationId !== operation.current) return;
      setProgress(value.total > 0 ? value.phase + " (" + value.done + "/" + value.total + ")" : value.phase);
    }).then(unlisten => { if (live) stop = unlisten; else unlisten(); }).catch(() => {});
    return () => { live = false; stop?.(); };
  }, []);

  async function run(label: string, action: () => Promise<View>) {
    if (disabled) return;
    setError(""); setNotice(""); setBurn(""); setWorking(label); setProgress(label);
    const id = nextOperation++;
    operation.current = id;
    try {
      const value = await action();
      setView(value);
      onRefresh();
      const summary = value.turns.length + " turn(s), " + value.speakers.length + " speaker(s)";
      const done = label + " finished: " + summary + ".";
      setNotice(done);
      onStatus(done);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setWorking(""); setProgress(""); operation.current = null;
    }
  }

  async function saveTurn(id: string, text: string) {
    setError(""); setWorking("Saving turn");
    try {
      const value = await invoke<View>("studio_translation_edit_turn", { turnId: id, translatedText: text });
      setView(value);
      setNotice("Saved the edited translation for this turn.");
    } catch (reason) { setError(String(reason)); }
    finally { setWorking(""); }
  }

  async function saveSpeaker() {
    if (!rename.id || !rename.label.trim()) return;
    setError(""); setWorking("Renaming speaker");
    try {
      setView(await invoke<View>("studio_translation_rename_speaker", { speakerId: rename.id, label: rename.label }));
      setNotice("Renamed the speaker. The label is stored in the project.");
    } catch (reason) { setError(String(reason)); }
    finally { setWorking(""); }
  }

  async function mergeSpeakers() {
    if (!merge.from || !merge.into || merge.from === merge.into) return;
    setError(""); setWorking("Merging speakers");
    try {
      const value = await invoke<View>("studio_translation_merge_speakers", { from: merge.from, into: merge.into });
      setView(value);
      setNotice("Merged the two speaker ids into one.");
    } catch (reason) { setError(String(reason)); }
    finally { setWorking(""); }
  }

  async function sendLibrary() {
    setError(""); setWorking("Sending files to the library");
    try {
      const [summary, outputs] = await invoke<[string, string[]]>("studio_translation_send_library");
      setNotice(summary + " " + outputs.join(" · "));
      onStatus(summary);
    } catch (reason) { setError(String(reason)); }
    finally { setWorking(""); }
  }

  async function burnCaptions() {
    if (!view || view.turns.length === 0 || disabled) return;
    setError(""); setBurn(""); setWorking("Burning translated captions");
    const operationId = nextOperation++;
    operation.current = operationId;
    try {
      const progressChannel = new Channel<ExportProgress>();
      progressChannel.onmessage = message => {
        setProgress("Burn: " + message.phase + " " + Math.round(message.percent) + "%");
      };
      const segments = view.turns.map(turn => ({
        startMs: turn.startMs, endMs: turn.endMs, text: turn.translatedText, words: [],
      }));
      const result = await invoke<StyledResult | null>("studio_styled_caption_export", {
        segments,
        rangeStartMs: clipStartMs,
        rangeEndMs: clipStartMs + Math.max(1, clipDurationMs),
        formats: ["widescreen"],
        style: {
          preset: "broadcast", motion: "phrase", entrance: "fade", fontSize: 48, bold: false,
          textColor: "#ffffff", legibility: "box", position: "bottom", safeMargin: 8,
          keywords: "", keywordColor: "#ffe14d",
        },
        operationId,
        progress: progressChannel,
      });
      if (result && result.status === "saved") {
        setBurn("Burned captions saved to " + result.folder + ": " + result.files.join(", ") + " (" + result.bytes + " bytes, " + result.cues + " cues).");
        setNotice("Burned translated captions with the existing Styled captions path.");
      } else {
        setNotice("Caption burn cancelled.");
      }
    } catch (reason) { setError(String(reason)); }
    finally { setWorking(""); setProgress(""); operation.current = null; }
  }

  const speakers = view?.speakers ?? [];
  const speakerById = new Map(speakers.map(item => [item.id, item]));
  const hasTurns = (view?.turns.length ?? 0) > 0;
  const hasTranslations = hasTurns && view!.turns.every(turn => turn.translatedText.trim().length > 0);

  return <section className="panel studio-dub-panel" aria-labelledby="studio-dub-heading" data-testid="translate-dub-panel">
    <div className="studio-panel-head">
      <h2 id="studio-dub-heading">Translate &amp; dub</h2>
      <p className="muted">One flow: speaker turns from the existing transcript, per-turn translation, measured-pitch Piper voices, timing fit and translated SRT/VTT captions. Original audio, transcript and captions stay in the project.</p>
    </div>
    <p className="dub-disclaimer" data-testid="dub-disclaimer">{view?.sourceNote || "Speaker turns use pause plus voice-change features (pitch, brightness, energy) from the existing transcript. This is turn detection from voice change, not true diarization; overlap is flagged, not separated, and uncertain turns are marked."}</p>
    <div className="studio-actions dub-controls">
      <label>Translate into <input data-testid="dub-language" value={language} disabled={disabled} maxLength={40} onChange={event => setLanguage(event.target.value)} /></label>
      <label className="settings-checkbox"><input type="checkbox" checked={includeLabels} disabled={disabled} onChange={event => setIncludeLabels(event.target.checked)} /> Speaker labels in captions</label>
    </div>
    <div className="studio-actions dub-buttons">
      <button type="button" className="secondary" data-testid="dub-analyze" disabled={disabled || !view?.hasTranscript}
        onClick={() => void run("Finding speakers", () => invoke<View>("studio_translation_analyze", { operationId: nextOperation++, targetLanguage: language }))}
        title={!view?.hasTranscript ? "Make a transcript and place captions in Studio > Transcription first." : undefined}>1. Find speakers</button>
      <button type="button" className="secondary" data-testid="dub-translate" disabled={disabled || !hasTurns}
        onClick={() => void run("Translating turns", () => invoke<View>("studio_translation_translate", { operationId: nextOperation++, targetLanguage: language }))}>2. Translate turns</button>
      <button type="button" className="secondary" data-testid="dub-captions-only" disabled={disabled || !hasTranslations}
        onClick={() => void run("Writing captions only", () => invoke<View>("studio_translation_captions_only", { operationId: nextOperation++, includeLabels }))}>Captions only</button>
      <button type="button" className="primary" data-testid="dub-run" disabled={disabled || !hasTranslations || !view?.piperReady}
        onClick={() => void run("Dubbing and captions", () => invoke<View>("studio_translation_dub", { operationId: nextOperation++, includeLabels }))}>3. Dub and captions</button>
    </div>
    <div className="dub-status" role="status" aria-live="polite">
      <p><strong>Transcript:</strong> {view?.hasTranscript ? view.originalCaptions + " original caption cue(s) kept" : "No placed transcript yet. Use Studio > Transcription first."}</p>
      <p data-testid="dub-translator"><strong>Translation model:</strong> {view?.translatorNow || (view?.translatorEngine || "not available")} {view?.translatorReady ? "(ready)" : "(not ready: save an OpenAI-compatible API key or start Ollama with a model)"}</p>
      <p data-testid="dub-piper"><strong>Piper:</strong> {view?.piperReady ? "installed" + (view.piperVersion ? " " + view.piperVersion : "") + " · " + view.piperVoiceCount + " installed " + (view?.targetLanguage || language) + " voice(s)" + (view.piperVoices.length ? ": " + view.piperVoices.join(", ") : "") : "not installed. Next step: install Piper and set piper.exe in Settings > Tools, or use Captions only."}</p>
      <p><strong>Project folder:</strong> {view?.projectFolder || "—"}</p>
      {working && <p className="studio-phase-detail" data-testid="dub-progress">{progress || working}…</p>}
    </div>
    {error && <p className="message error" role="alert" data-testid="dub-error">{error}</p>}
    {notice && <p className="message notice" data-testid="dub-notice">{notice}</p>}

    {speakers.length > 0 && <div className="dub-speakers">
      <h3>Speakers (voice-change turns, not true diarization)</h3>
      <ul className="dub-speaker-list">
        {speakers.map(speaker => <li key={speaker.id} data-testid={"dub-speaker-" + speaker.id}>
          <strong>{speaker.id}</strong> “{speaker.label}” · median F0 {speaker.pitchHz.toFixed(0)} Hz · brightness {(speaker.brightnessHz ?? 0).toFixed(0)} Hz · rate {speaker.rateWps.toFixed(2)} w/s
        </li>)}
      </ul>
      <div className="studio-actions">
        <label>Rename speaker
          <select value={rename.id} disabled={disabled} onChange={event => {
            const found = speakers.find(item => item.id === event.target.value);
            setRename({ id: event.target.value, label: found?.label ?? "" });
          }}>{speakers.map(item => <option key={item.id} value={item.id}>{item.id} · {item.label}</option>)}</select>
        </label>
        <label>New label <input value={rename.label} disabled={disabled} maxLength={40} onChange={event => setRename(current => ({ ...current, label: event.target.value }))} /></label>
        <button type="button" className="secondary" data-testid="dub-rename" disabled={disabled || !rename.label.trim()} onClick={() => void saveSpeaker()}>Rename speaker</button>
      </div>
      {speakers.length > 1 && <div className="studio-actions">
        <label>Merge <select value={merge.from} disabled={disabled} onChange={event => setMerge(current => ({ ...current, from: event.target.value }))}>{speakers.map(item => <option key={item.id} value={item.id}>{item.id} · {item.label}</option>)}</select></label>
        <label>into <select value={merge.into} disabled={disabled} onChange={event => setMerge(current => ({ ...current, into: event.target.value }))}>{speakers.map(item => <option key={item.id} value={item.id}>{item.id} · {item.label}</option>)}</select></label>
        <button type="button" className="secondary" data-testid="dub-merge" disabled={disabled || merge.from === merge.into} onClick={() => void mergeSpeakers()}>Merge speakers</button>
      </div>}
    </div>}

    {hasTurns && <div className="dub-turns">
      <h3>Per-turn diff — edit before dubbing ({view!.turns.length} turns)</h3>
      <ol className="dub-turn-list">
        {view!.turns.map(turn => <TurnRow key={turn.id} turn={turn} speaker={speakerById.get(turn.speakerId)} busy={disabled} save={saveTurn} />)}
      </ol>
    </div>}

    {view && view.voiceChoices.length > 0 && <div className="dub-voices">
      <h3>Voice matching (measured pitch and brightness, with reuse noted)</h3>
      <ul>{view.voiceChoices.map(choice => <li key={choice.speakerId} data-testid={"dub-voice-" + choice.speakerId}>
        <strong>{choice.speakerLabel}</strong> → <strong>{choice.voice}</strong> · {choice.reason}
      </li>)}</ul>
    </div>}

    {view?.timing && <div className="dub-timing" data-testid="dub-timing">
      <h3>Timing</h3>
      <p>Worst timing overflow: <strong>{view.timing.worstOverflowMs} ms</strong> · stretched beyond {view.timing.smallRatio.toFixed(2)}x: <strong>{view.timing.stretchedBeyondSmall} of {view.timing.turnCount}</strong> turns · max tempo {view.timing.maxTempo.toFixed(1)}x</p>
      <p>{view.timing.buckets.map(bucket => bucket.label + ": " + bucket.turns).join(" · ")}</p>
      <p className="muted">{view.timing.note}</p>
      {view.note && <p className="message notice">{view.note}</p>}
    </div>}

    {view && (view.dubWav || view.captionsSrtPath) && <div className="dub-outputs" data-testid="dub-outputs">
      <h3>Output files</h3>
      <p>Dubbed audio track: <strong>{view.audioTrack}</strong>{view.dubWav ? " · " + view.dubWav + " (" + view.dubWavBytes + " bytes, " + view.dubWavSeconds.toFixed(2) + " s)" : ""}</p>
      <p>Translated SRT: {view.captionsSrtPath || "—"} ({view.captionsSrtBytes} bytes) · VTT: {view.captionsVttPath || "—"} ({view.captionsVttBytes} bytes)</p>
      <p className="muted">Original-language captions remain available in Studio ({view.originalCaptions} cue(s)).</p>
      <div className="studio-actions">
        <button type="button" className="secondary" data-testid="dub-send-library" disabled={disabled} onClick={() => void sendLibrary()}>Send translated files to library</button>
        <button type="button" className="secondary" data-testid="dub-burn" disabled={disabled || !hasTranslations || clipDurationMs <= 0} onClick={() => void burnCaptions()}>Burn translated captions (Styled captions)</button>
      </div>
      {burn && <p className="message notice" data-testid="dub-burn-result">{burn}</p>}
      {view.captionsSrt && <details><summary>Preview translated SRT</summary><pre data-testid="dub-srt-preview">{view.captionsSrt}</pre></details>}
      {view.captionsVtt && <details><summary>Preview translated VTT</summary><pre data-testid="dub-vtt-preview">{view.captionsVtt}</pre></details>}
    </div>}
  </section>;
}
