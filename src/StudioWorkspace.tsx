import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useImperativeHandle, useRef, useState, type FormEvent, type Ref } from "react";
import { displayTime, parseTime } from "./studio-time";
import { ImageCardEditor, type Card, type Slot, type CardSettings, type Composition } from "./ImageCardEditor";

type Media = {
  filename: string; durationUs: number; width: number; height: number; fps: string;
  videoCodec: string; audioCodec: string | null; bytes: number;
};
type Trim = { startUs: number; endUs: number };
type View = {
  projectName: string; sourceName: string | null; hasLocation: boolean; dirty: boolean;
  media: Media | null; trim: Trim | null; previewUrl: string | null;
  intro: Card | null; outro: Card | null; composition: Composition | null; recoveryNotice: string | null;
  workerDiagnostic?: string | null;
};
type Job = "Importing video" | "Opening project" | "Saving project" | "Exporting MP4" | "Importing image" | "Preparing composition preview";
type Replacement = "new" | "import" | "open" | "exit";

export type StudioStatus = { name: string; save: string; activity: string };
export type StudioCommands = { run: (command: string) => void };

const empty: View = {
  projectName: "Untitled project", sourceName: null, hasLocation: false, dirty: false,
  media: null, trim: null, previewUrl: null, intro: null, outro: null, composition: null, recoveryNotice: null,
};

const size = (bytes: number) => new Intl.NumberFormat(undefined, {
  style: "unit", unit: "megabyte", maximumFractionDigits: 2,
}).format(bytes / 1_000_000);

export function StudioWorkspace({ ref, visible, onStatus }: {
  ref: Ref<StudioCommands>; visible: boolean; onStatus: (status: StudioStatus) => void;
}) {
  const [view, setView] = useState<View>(empty);
  const [draft, setDraft] = useState({ start: "", end: "" });
  const [job, setJob] = useState<Job | null>(null);
  const [progress, setProgress] = useState<{ phase: string; percent: number } | null>(null);
  const [inspector, showInspector] = useState(true);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [pending, setPending] = useState<Replacement | null>(null);
  const dialog = useRef<HTMLDialogElement>(null);
  const video = useRef<HTMLVideoElement>(null);
  const busy = useRef(false);
  const rangeStop = useRef<number | null>(null);
  const [playing, setPlaying] = useState(false);
  const [compositionMode, setCompositionMode] = useState(false);
  const [ready, setReady] = useState(false);
  const [position, setPosition] = useState(0);
  const [volume, setVolume] = useState(1);
  const [mute, setMute] = useState(false);
  const dirtyDraft = view.trim !== null && (draft.start !== displayTime(view.trim.startUs) || draft.end !== displayTime(view.trim.endUs));
  const dirty = view.dirty || dirtyDraft;
  const hasProject = view.sourceName !== null;
  const hasAsset = view.media !== null;
  const unattached = Boolean((view.intro && !view.intro.imageUrl) || (view.outro && !view.outro.imageUrl));
  const composition = compositionMode ? view.composition : null;
  const playbackUrl = composition?.url ?? view.previewUrl;
  const durationUs = composition?.segments.at(-1)?.endUs ?? view.media?.durationUs ?? 0;

  function adopt(next: View, preserveTrimDraft = false) {
    if (next.previewUrl !== view.previewUrl || (compositionMode && next.composition?.url !== view.composition?.url)) {
      rangeStop.current = null;
      setPosition(0);
      setPlaying(false);
      setReady(false);
    }
    if (!next.composition) setCompositionMode(false);
    setView(next);
    if (!preserveTrimDraft) setDraft(next.trim ? { start: displayTime(next.trim.startUs), end: displayTime(next.trim.endUs) } : { start: "", end: "" });
  }

  useEffect(() => {
    let live = true;
    void invoke<View>("studio_snapshot").then(state => { if (live) setView(state); })
      .catch(reason => { if (live) setError(String(reason)); });
    return () => { live = false; };
  }, []);

  useEffect(() => {
    void invoke("studio_draft_dirty", { dirty: dirtyDraft }).catch(() => {});
  }, [dirtyDraft]);

  useEffect(() => {
    void invoke("studio_menu_state", { hasProject, hasAsset, busy: job !== null }).catch(() => {});
  }, [hasProject, hasAsset, job]);

  useEffect(() => {
    onStatus({
      name: view.projectName,
      save: !hasProject ? "No media" : dirty ? "Unsaved changes" : "Saved",
      activity: progress ? progress.phase + (progress.phase === "Rendering" ? " " + progress.percent + "%" : "") : job ?? "Ready",
    });
  }, [onStatus, view.projectName, hasProject, dirty, job, progress]);

  useEffect(() => {
    if (!visible) video.current?.pause();
  }, [visible]);

  useEffect(() => {
    if (!video.current) return;
    video.current.volume = volume;
    video.current.muted = mute;
  }, [playbackUrl, volume, mute]);

  useEffect(() => {
    if (!playing) return;
    let frame: number;
    function check() {
      const player = video.current;
      if (!player || player.paused) return;
      if (rangeStop.current !== null && player.currentTime >= rangeStop.current) {
        player.pause();
        player.currentTime = Math.max(0, rangeStop.current - 0.001);
        rangeStop.current = null;
        return;
      }
      frame = requestAnimationFrame(check);
    }
    frame = requestAnimationFrame(check);
    return () => cancelAnimationFrame(frame);
  }, [playing]);

  useEffect(() => {
    if (pending && !dialog.current?.open) dialog.current?.showModal();
    if (!pending && dialog.current?.open) dialog.current.close();
  }, [pending]);

  function fail(reason: unknown) { setError(reason instanceof Error ? reason.message : String(reason)); }

  async function withJob(label: Job, run: () => Promise<void>) {
    if (busy.current) return;
    busy.current = true;
    setError("");
    setNotice("");
    setJob(label);
    try { await run(); } catch (reason) { fail(reason); }
    finally {
      busy.current = false;
      setProgress(null);
      setJob(null);
    }
  }

  async function apply(trim: Trim) {
    const next = await invoke<View>("studio_trim", { trim });
    adopt(next);
    const exact = next.trim!;
    if (exact.startUs !== trim.startUs || exact.endUs !== trim.endUs) {
      setNotice("Trim aligned to video frames: " + displayTime(exact.startUs) + " to " + displayTime(exact.endUs) + ".");
    }
    return exact;
  }

  function draftValues(): Trim {
    return { startUs: parseTime(draft.start), endUs: parseTime(draft.end) };
  }

  async function changeTrim(run: () => Promise<void>) {
    if (busy.current) return;
    busy.current = true;
    setError("");
    setNotice("");
    try { await run(); } catch (reason) { fail(reason); }
    finally { busy.current = false; }
  }

  function verifyDraft() {
    if (!dirtyDraft) return Promise.resolve(view.trim);
    return apply(draftValues());
  }

  async function save(saveAs = false): Promise<boolean> {
    if (!hasProject) return false;
    let saved = false;
    await withJob("Saving project", async () => {
      await verifyDraft();
      const result = await invoke<View | null>("studio_save", { saveAs });
      if (!result) return;
      adopt(result);
      setNotice("Project saved.");
      saved = true;
    });
    return saved;
  }

  async function replace(action: Replacement, discard: boolean) {
    if (action === "exit") {
      await invoke("studio_exit", { discard }).catch(fail);
      return;
    }
    await withJob(action === "import" ? "Importing video" : "Opening project", async () => {
      const result = action === "import"
        ? await invoke<View | null>("studio_import", { relink: false, discard })
        : await invoke<View | null>(action === "new" ? "studio_new" : "studio_open", { discard });
      if (result) adopt(result);
    });
  }

  function request(action: Replacement) {
    if (busy.current && action !== "exit") return;
    if (dirty) setPending(action);
    else void replace(action, false);
  }

  async function finishReplacement(choice: "save" | "discard") {
    const action = pending;
    if (!action) return;
    setPending(null);
    if (choice === "save" && !(await save())) return;
    await replace(action, choice === "discard");
  }

  function attach() {
    void withJob("Importing video", async () => {
      const result = await invoke<View | null>("studio_import", { relink: true, discard: false });
      if (result) adopt(result);
    });
  }


  function switchPlayer(value: boolean) {
    if (value === compositionMode) return;
    video.current?.pause();
    rangeStop.current = null;
    setPlaying(false);
    setReady(false);
    setPosition(0);
    setCompositionMode(value);
  }

  function chooseCard(slot: Slot, relink: boolean) {
    void withJob("Importing image", async () => {
      const next = await invoke<View | null>("studio_card_pick", { slot, relink });
      if (next) adopt(next, true);
    });
  }

  function editCard(slot: Slot, settings: CardSettings | null) {
    void changeTrim(async () => {
      adopt(await invoke<View>("studio_card_edit", { slot, settings }), true);
      setNotice(settings ? "Image settings applied." : "Image removed.");
    });
  }

  function openComposition() {
    void withJob("Preparing composition preview", async () => {
      await verifyDraft();
      const next = await invoke<View>("studio_composition_preview");
      adopt(next);
      switchPlayer(true);
      setNotice("Composition preview ready.");
    });
  }

  function exportClip() {
    if (!hasAsset || unattached) return;
    void withJob("Exporting MP4", async () => {
      await verifyDraft();
      const channel = new Channel<{ phase: string; percent: number }>();
      channel.onmessage = setProgress;
      const result = await invoke<{ filename: string; bytes: number } | null>("studio_export", { progress: channel });
      if (result) setNotice("Verified MP4 saved: " + result.filename + " · " + size(result.bytes) + ".");
    });
  }

  function cancel() {
    void invoke<boolean>("studio_cancel").then(cancelled => {
      if (cancelled) setNotice("Cancelling Studio operation…");
    }).catch(fail);
  }

  function seek(seconds: number) {
    if (!video.current || !ready) return;
    rangeStop.current = null;
    video.current.currentTime = Math.min(video.current.duration, Math.max(0, seconds));
    setPosition(video.current.currentTime);
  }

  function play() {
    if (!video.current) return;
    if (video.current.paused) void video.current.play().catch(fail);
    else video.current.pause();
  }

  function playTrim() {
    void changeTrim(async () => {
      const trim = await verifyDraft();
      const player = video.current;
      if (!trim || !player || !ready) return;
      rangeStop.current = trim.endUs / 1_000_000;
      player.currentTime = trim.startUs / 1_000_000;
      await player.play();
    });
  }

  function fromPlayhead(end: boolean) {
    if (!view.trim || !ready || compositionMode) return;
    const us = Math.round((video.current?.currentTime ?? position) * 1_000_000);
    const limit = view.media?.durationUs ?? 0;
    const value = Math.min(limit, Math.max(0, us));
    const current = view.trim;
    void changeTrim(async () => {
      await apply(end ? { ...current, endUs: value } : { ...current, startUs: value });
    });
  }

  function nudge(end: boolean, forward: boolean) {
    void changeTrim(async () => {
      await verifyDraft();
      adopt(await invoke<View>("studio_step", { end, forward }));
    });
  }

  function mediaInfo() {
    showInspector(true);
    requestAnimationFrame(() => document.getElementById("studio-inspector-heading")?.focus());
  }

  useImperativeHandle(ref, () => ({
    run(command) {
      switch (command) {
        case "new": case "import": case "open": case "exit": request(command); break;
        case "save": void save(); break;
        case "save-as": void save(true); break;
        case "export": exportClip(); break;
        case "inspector": showInspector(current => !current); break;
        case "media-info": mediaInfo(); break;
        case "trim-start": fromPlayhead(false); break;
        case "trim-end": fromPlayhead(true); break;
      }
    },
  }));

  const submitTrim = (event: FormEvent) => {
    event.preventDefault();
    void changeTrim(async () => { await apply(draftValues()); });
  };

  return <section className="studio-page shell-page" aria-labelledby="studio-heading" hidden={!visible}>
    <div className="studio-title">
      <div><h1 id="studio-heading" tabIndex={-1}>Studio</h1><p className="muted">{view.sourceName ?? "Import a video to begin."}</p></div>
      <div className="studio-actions">
        <button className="secondary" disabled={job !== null} onClick={() => request("new")}>New project</button>
        <button className="secondary" disabled={job !== null} onClick={() => request("open")}>Open project</button>
        <button className="secondary" disabled={job !== null || !hasProject} onClick={() => void save()}>Save project</button>
        <button className="secondary" disabled={job !== null || !hasProject} onClick={() => void save(true)}>Save As</button>
        <button className="primary" disabled={job !== null || !hasAsset || unattached} onClick={exportClip}>Export MP4</button>
      </div>
    </div>
    {view.workerDiagnostic && <p className="message notice" role="status">{view.workerDiagnostic}</p>}
    {view.recoveryNotice && <p className="message notice" role="status" aria-atomic="true" tabIndex={0}>{view.recoveryNotice}</p>}
    {error && <p className="message error" role="alert" tabIndex={0}>{error}</p>}
    {notice && <p className="message notice studio-notice" role="status">{notice}</p>}
    {job && <div className="studio-operation panel">
      <div><strong role="status">{progress?.phase ?? job}</strong>
        <progress aria-label={progress?.phase ?? job} max={100} value={progress?.percent} />
      </div>
      {(job === "Importing video" || job === "Exporting MP4" || job === "Importing image" || job === "Preparing composition preview") && <button className="secondary" onClick={cancel}>Cancel operation</button>}
    </div>}
    <div className={"studio-layout" + (inspector ? "" : " inspector-collapsed")}>
      <div className="studio-edit">
        <section className="panel studio-preview" aria-labelledby="preview-heading">
          <div className="studio-panel-head">
            <h2 id="preview-heading">Preview</h2>
            <button className="secondary" aria-expanded={inspector} aria-controls="studio-inspector" onClick={() => showInspector(!inspector)}>
              {inspector ? "Hide inspector" : "Show inspector"}
            </button>
          </div>

          {view.media && (view.intro || view.outro) && <div className="studio-transport">
            <button className="secondary" disabled={job !== null || compositionMode || unattached}
              onClick={openComposition}>Preview composition</button>
            {compositionMode && <button className="secondary" onClick={() => switchPlayer(false)}>Back to source preview</button>}
          </div>}
          {composition && <div className="studio-transport" aria-label="Composition segments">
            {composition.segments.map(segment => <button key={segment.name} className="secondary" disabled={!ready}
              onClick={() => seek(segment.startUs / 1_000_000)} aria-label={"Seek to " + segment.name}>
              {segment.name} · {displayTime(segment.startUs)}
            </button>)}
          </div>}
          {playbackUrl ? <>
            <video key={playbackUrl} ref={video} src={playbackUrl} aria-label={compositionMode ? "Composition preview" : "Imported video preview"} playsInline preload="metadata"
              onLoadedMetadata={() => setReady(true)} onPlay={() => setPlaying(true)} onPause={() => setPlaying(false)}
              onEnded={() => setPlaying(false)} onTimeUpdate={event => setPosition(event.currentTarget.currentTime)}
              onError={() => { setReady(false); setError("Windows could not play this generated preview."); }} />
            <div className="studio-transport">
              <button className="secondary" disabled={!ready} onClick={play}>{playing ? "Pause" : "Play"}</button>
              <button className="secondary" disabled={!ready} onClick={() => seek(0)}>Restart</button>
              <button className="secondary" disabled={!ready} onClick={() => setMute(!mute)}>{mute ? "Unmute" : "Mute"}</button>
              <label>Volume<input aria-label="Preview volume" type="range" min={0} max={1} step={0.05} value={volume}
                onChange={event => setVolume(Number(event.target.value))} /></label>
            </div>
            <label className="studio-position">Playback position
              <input type="range" min={0} max={durationUs / 1_000_000} step={0.001} value={position}
                aria-valuetext={displayTime(Math.round(position * 1_000_000))} disabled={!ready}
                onChange={event => seek(Number(event.target.value))} />
            </label>
            <p className="studio-time">{displayTime(Math.round(position * 1_000_000))} / {displayTime(durationUs)}</p>
          </> : <div className="studio-empty">
            <p>{hasProject ? "Locate the original source to restore this project's preview." : "Choose a local video. Studio keeps the original read-only."}</p>
            <button className="primary" disabled={job !== null} onClick={hasProject ? attach : () => request("import")}>
              {hasProject ? "Locate source video" : "Import video"}
            </button>
          </div>}
        </section>
        {view.media && view.trim && <form className="panel studio-trim" aria-labelledby="trim-heading" onSubmit={submitTrim}>
          <div className="studio-panel-head"><h2 id="trim-heading">Trim</h2>
            <p className="muted">Selected {displayTime(view.trim.endUs - view.trim.startUs)}</p>
          </div>
          <p id="studio-trim-format" className="muted">Enter seconds or hours:minutes:seconds. Applied times snap to the nearest video frame.</p>
          <div className="studio-time-fields">
            {([["start", "Trim start"], ["end", "Trim end"]] as const).map(([edge, label]) => <div key={edge}>
              <label htmlFor={"trim-" + edge}>{label}</label>
              <input id={"trim-" + edge} aria-describedby="studio-trim-format" inputMode="decimal" value={draft[edge]}
                disabled={job !== null} onChange={event => setDraft({ ...draft, [edge]: event.target.value })}
                onKeyDown={event => {
                  if (event.key === "ArrowUp" || event.key === "ArrowDown") {
                    event.preventDefault();
                    nudge(edge === "end", event.key === "ArrowUp");
                  }
                }} />
            </div>)}
          </div>
          <div className="studio-actions">
            <button className="primary" disabled={job !== null || !dirtyDraft} type="submit">Apply trim</button>
            <button className="secondary" disabled={!ready || job !== null || compositionMode} type="button" onClick={playTrim}>Play selection</button>
            <button className="secondary" disabled={!ready || job !== null || compositionMode} type="button" onClick={() => fromPlayhead(false)}>Start at playhead</button>
            <button className="secondary" disabled={!ready || job !== null || compositionMode} type="button" onClick={() => fromPlayhead(true)}>End at playhead</button>
            <button className="secondary" disabled={job !== null} type="button" onClick={() => void changeTrim(async () => { await apply({ startUs: 0, endUs: view.media!.durationUs }); })}>Reset trim</button>
          </div>
        </form>}

        {hasProject && <div className="studio-image-cards" aria-label="Intro and outro images">
          {(["intro", "outro"] as const).map(slot => <ImageCardEditor key={slot} slot={slot} card={view[slot]}
            disabled={job !== null} pick={relink => chooseCard(slot, relink)}
            apply={settings => editCard(slot, settings)} remove={() => editCard(slot, null)} />)}
        </div>}
      </div>
      <aside className="panel studio-inspector" id="studio-inspector" hidden={!inspector} aria-labelledby="studio-inspector-heading">
        <h2 id="studio-inspector-heading" tabIndex={-1}>Media information</h2>
        {view.media ? <>
          <dl>
            <dt>Source</dt><dd>{view.media.filename}</dd>
            <dt>Duration</dt><dd>{displayTime(view.media.durationUs)}</dd>
            <dt>Resolution</dt><dd>{view.media.width} × {view.media.height}</dd>
            <dt>Average frame rate</dt><dd>{view.media.fps}</dd>
            <dt>Video codec</dt><dd>{view.media.videoCodec}</dd>
            <dt>Audio codec</dt><dd>{view.media.audioCodec ?? "No audio"}</dd>
            <dt>File size</dt><dd>{size(view.media.bytes)}</dd>
          </dl>
          <button className="secondary" disabled={job !== null} onClick={() => request("import")}>Replace video</button>
        </> : <p className="muted">{hasProject ? "Source not attached." : "No video imported."}</p>}
      </aside>
    </div>
    <dialog ref={dialog} className="studio-confirm" aria-labelledby="studio-dialog-title" aria-describedby="studio-dialog-details" onCancel={event => { event.preventDefault(); setPending(null); }}>
      <h2 id="studio-dialog-title">Save changes to {view.projectName}?</h2>
      <p id="studio-dialog-details">Your unsaved project edits will be lost if you discard them.</p>
      <div className="studio-actions">
        <button className="primary" disabled={job !== null} onClick={() => void finishReplacement("save")}>Save changes</button>
        <button className="secondary" onClick={() => void finishReplacement("discard")}>Discard changes</button>
        <button className="secondary" autoFocus onClick={() => setPending(null)}>Keep editing</button>
      </div>
    </dialog>
  </section>;
}
