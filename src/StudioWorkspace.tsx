import { SafeAreaGuide, safePlatforms, type SafePlatform } from "./SafeAreaGuide";
import { CleanupWorkspace, type Crop as CleanupCrop, type Region as CleanupRegion } from "./CleanupWorkspace";
import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useImperativeHandle, useMemo, useRef, useState, type FormEvent, type Ref } from "react";
import { displayTime, parseTime } from "./studio-time";
import { ClipSequence, type Clip, type ClipAction } from "./ClipSequence";
import { Timeline } from "./Timeline";
import { LogoWorkspace, type Logo, type LogoSettings } from "./LogoWorkspace";
import { TitleWorkspace, type Title } from "./TitleWorkspace";
import { TransitionWorkspace, type Transition, type TransitionEdit } from "./TransitionWorkspace";
import { TranscriptionWorkspace, type Segment as TranscriptSegment, type Transcript, type TranscriptCut, type TranscriptionJob } from "./TranscriptionWorkspace";
import { TranslateDubPanel } from "./TranslateDubPanel";
import { ClipFinder } from "./ClipFinder";
import { HighlightFinder } from "./HighlightFinder";
import { DEFAULT_STYLED_CAPTIONS, StyledCaptionOverlay, StyledCaptions, captionRange, transcriptBaseMs, useStyledCues, type StyledCaptionConfig } from "./StyledCaptions";
import { ExportPlatformCheck } from "./ExportPlatformCheck";
import { checkPlatform, estimateExport, type PlatformId } from "./platformChecks";
import { CaptionWorkspace, type CaptionEdit, type CaptionTrack, type CaptionStyle } from "./CaptionWorkspace";
import { VoiceStudio, type VoiceAsset, type VoiceJob } from "./VoiceStudio";
import type { ProductionTemplate, TemplateId } from "./ProjectsWorkspace";
import { AudioWorkspace, type AudioView, type AudioEdit, type Track } from "./AudioWorkspace";
import { ImageCardEditor, type Card, type Slot, type CardSettings, type Composition } from "./ImageCardEditor";
import { ThumbnailComposer, ThumbnailOutput, type Thumbnail } from "./ThumbnailTool";
import { OverlayWorkspace, type OverlayLayer, type OverlayPatch } from "./OverlayWorkspace";
import { MoreOptions } from "./journey";


type ReframePoint = { tMs: number; x: number; y: number };
type ReframeView = {
  preset: string; sourceWidth: number; sourceHeight: number; cropWidth: number; cropHeight: number;
  clipStartUs: number; clipEndUs: number; sampleFps: number; sampleCount: number; points: ReframePoint[];
  durationMs: number; firstCenter: [number, number]; lastCenter: [number, number];
  movementPxPerSec: number; clampedFrames: number; clampedSamples: number; subjectInsideSamples: number; analysisMs: number;
};
/** Measured on the ARM64 development machine; the UI shows a rough seconds estimate from this. */
export const REFRAME_SECONDS_PER_MINUTE = 3;

export function reframeCropAt(reframe: ReframeView, timeMs: number) {
  const t = Math.max(0, Math.min(reframe.durationMs, timeMs));
  const points = reframe.points;
  if (!points.length) return { x: 0, y: 0 };
  if (points.length === 1 || t <= points[0].tMs) return { x: points[0].x, y: points[0].y };
  for (let index = 1; index < points.length; index += 1) {
    const previous = points[index - 1];
    const next = points[index];
    if (t <= next.tMs) {
      const span = Math.max(1, next.tMs - previous.tMs);
      const k = Math.max(0, Math.min(1, (t - previous.tMs) / span));
      return { x: previous.x + (next.x - previous.x) * k, y: previous.y + (next.y - previous.y) * k };
    }
  }
  const last = points[points.length - 1];
  return { x: last.x, y: last.y };
}

function ReframeGuide({ reframe, timeMs }: { reframe: ReframeView; timeMs: number }) {
  const position = reframeCropAt(reframe, timeMs);
  return <svg className="studio-reframe-guide" viewBox={"0 0 " + reframe.sourceWidth + " " + reframe.sourceHeight} preserveAspectRatio="none" aria-hidden="true" focusable="false">
    <rect x={position.x} y={position.y} width={reframe.cropWidth} height={reframe.cropHeight}
      vectorEffect="non-scaling-stroke" />
  </svg>;
}

type Media = {
  filename: string; durationUs: number; width: number; height: number; fps: string;
  videoCodec: string; audioCodec: string | null; bytes: number;
};
type Trim = { startUs: number; endUs: number };
type View = {
  production?: { template: ProductionTemplate; clipFrames: number[]; plannedFrames: number[]; matchesPlan: boolean; allowVariance: boolean } | null;
  clips: Clip[]; selectedClipId: string | null; sequenceDurationUs: number;
  sequenceImportAvailable: boolean; clipLimit: number; canExport: boolean; canUndo: boolean; canRedo: boolean; audio: AudioView | null;
  captions: CaptionTrack | null;
  transitions: Transition[];
  title: Title | null;
  overlays?: OverlayLayer[];
  dub?: unknown;
  logo: Logo | null;
  redactions: CleanupRegion[];
  crop: CleanupCrop | null;
  exportPreset: "h264Mp4" | "widescreen" | "vertical" | "portrait" | "square";
  smartReframe: boolean; reframe: ReframeView | null;
  projectName: string; sourceName: string | null; hasLocation: boolean; dirty: boolean;
  media: Media | null; trim: Trim | null; previewUrl: string | null;
  intro: Card | null; outro: Card | null; composition: Composition | null; recoveryNotice: string | null;
  workerDiagnostic?: string | null;
  catalogNotice?: string | null;
  packageBytes?: number | null;
};
type Job = VoiceJob | TranscriptionJob | "Finding highlights" | "Making transcript" | "Exporting captioned clips" | "Removing long pauses" | "Exporting highlight clips" | "Importing captions" | "Saving captions" | "Importing video" | "Exporting project package" | "Importing project package" | "Opening project" | "Saving project" | "Exporting MP4" | "Analyzing smart reframe" | "Importing image" | "Preparing composition preview" | "Preparing clip preview" | "Importing audio" | "Reading waveform";
type Replacement = "new" | "import" | "open" | "exit" | "import-package" | { recentId: string } | { templateId: TemplateId } | { customId: string };

export type StudioStatus = { name: string; save: string; activity: string };
export type StudioCommands = { newFromTemplate: (id: TemplateId) => void; newFromCustom: (id: string) => void; openRecent: (id: string) => void; run: (command: string) => void; openPanel: (panel: "translate" | "captions") => void; addLibraryClips: (ids: string[]) => void; addLibraryAudio: (id: string) => void; addDownload: (downloadId: string) => void };

const empty: View = {
  clips: [], selectedClipId: null, sequenceDurationUs: 0, sequenceImportAvailable: false, clipLimit: 0, canExport: false, canUndo: false, canRedo: false, audio: null,
  exportPreset: "h264Mp4", smartReframe: false, reframe: null, captions: null, transitions: [], title: null, overlays: [], logo: null, redactions: [], crop: null, projectName: "Untitled project", sourceName: null, hasLocation: false, dirty: false,
  media: null, trim: null, previewUrl: null, intro: null, outro: null, composition: null, recoveryNotice: null,
};

const exportPhaseHelp: Record<string, string> = {
  "Exporting MP4": "Choose where to save the MP4.",
  Rendering: "Creating the MP4 from your edit.",
  Verifying: "Checking the rendered file before saving it.",
  "Cancelling Studio operation…": "Stopping the worker and clearing the unfinished export.",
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
  const [notice, setNotice] = useState<{ text: string; id: number } | null>(null);
  const [studioTranscript, setStudioTranscript] = useState<Transcript | null>(null);
  const [captionConfig, setCaptionConfig] = useState<StyledCaptionConfig>(DEFAULT_STYLED_CAPTIONS);
  const [captionStart, setCaptionStart] = useState("");
  const [captionEnd, setCaptionEnd] = useState("");
  const [sharedProject, setSharedProject] = useState<{
    name: string; clips: Array<{ id: string; name: string; durationUs: number }>;
    music: Array<{ id: string; name: string; track: string }>;
    logo: { id: string; name: string; role: string } | null;
    overlays: Array<{ id: string; name: string; role: string; kind?: string | null; text?: string | null; asset?: string | null; startMs?: number | null; endMs?: number | null; position?: string | null; ordering?: number | null; enabled?: boolean | null; opacity?: number | null }>;
    captions: { count: number; title?: string | null };
    transcript: { segments: number; text: string };
    outputs: Array<{ action: string; title: string; path: string; at: number }>;
  } | null>(null);
  const [sharedName, setSharedName] = useState("");
  const [sharedBusy, setSharedBusy] = useState(false);
  const [workflowDialog, setWorkflowDialog] = useState(false);
  const [workflowName, setWorkflowName] = useState("");
  const [workflowDescription, setWorkflowDescription] = useState("");
  const [workflowBusy, setWorkflowBusy] = useState(false);
  const [workflowError, setWorkflowError] = useState("");
  const sharedViewKey = [
    view.projectName, view.sourceName,
    view.clips.map(clip => clip.id + ":" + clip.name + ":" + clip.endUs).join(","),
    JSON.stringify(view.audio?.mix.clips.map(clip => clip.id) ?? []),
    view.logo?.name ?? "",
    view.captions?.cues.length ?? 0,
    JSON.stringify(view.title ?? null),
    JSON.stringify(view.overlays ?? []),
  ].join("|");

  useEffect(() => {
    if (!visible) return;
    let live = true;
    let unlisten: (() => void) | undefined;
    const load = () => {
      void invoke<NonNullable<typeof sharedProject>>("project_state_get").then(value => {
        if (!live) return;
        setSharedProject(value);
        setSharedName(value.name);
      }).catch(() => {});
    };
    load();
    void import("@tauri-apps/api/event").then(({ listen }) => listen("project-state-changed", load).then(stop => {
      if (live) unlisten = stop; else stop();
    })).catch(() => {});
    return () => { live = false; unlisten?.(); };
  }, [visible, sharedViewKey]);

  async function renameSharedProject() {
    if (sharedBusy || !sharedName.trim()) return;
    setSharedBusy(true);
    try {
      const value = await invoke<NonNullable<typeof sharedProject>>("project_state_rename", { name: sharedName });
      setSharedProject(value);
      setSharedName(value.name);
      announce("Renamed the shared project to " + value.name + ".");
    } catch (reason) {
      setError(String(reason));
    } finally {
      setSharedBusy(false);
    }
  }

  useEffect(() => {
    setStudioTranscript(null);
  }, [view.selectedClipId, view.sourceName, view.projectName]);
  const noticeSequence = useRef(0);
  const [cancelling, setCancelling] = useState(false);
  const [exportPlatform, setExportPlatform] = useState<PlatformId>("youtube");
  const [exportConfirm, setExportConfirm] = useState<{ name: string; problems: string[] } | null>(null);
  const jobSequence = useRef(0);
  const activeJob = useRef<{ id: number; cancelling: boolean } | null>(null);
  const [pending, setPending] = useState<Replacement | null>(null);
  const dialog = useRef<HTMLDialogElement>(null);
  const video = useRef<HTMLVideoElement>(null);
  const busy = useRef(false);
  const workspace = useRef<HTMLElement>(null);
  const restoreFocus = useRef<HTMLElement | null>(null);
  const rangeStop = useRef<number | null>(null);
  const [playing, setPlaying] = useState(false);
  const [compositionMode, setCompositionMode] = useState(false);
  const [ready, setReady] = useState(false);
  const [position, setPosition] = useState(0);
  const [timelinePosition, setTimelinePosition] = useState(0);
  const [sequencePlaying, setSequencePlaying] = useState(false);
  const sequenceRun = useRef(false);
  const pendingSequence = useRef<{clipId: string; sourceTime: number} | null>(null);
  const [volume, setVolume] = useState(1);
  const [mute, setMute] = useState(false);
  const dirtyDraft = view.trim !== null && (draft.start !== displayTime(view.trim.startUs) || draft.end !== displayTime(view.trim.endUs));
  const dirty = view.dirty || dirtyDraft;
  const [thumb, setThumb] = useState<Thumbnail | null>(null);
  const [thumbTime, setThumbTime] = useState("0");
  const [thumbError, setThumbError] = useState("");
  const [thumbBusy, setThumbBusy] = useState(false);
  const [showSafeAreas, setShowSafeAreas] = useState(false);
  const [safePlatform, setSafePlatform] = useState<SafePlatform>("shorts");
  const production = view.production;
  const hasClips = view.clips.length > 0;
  const hasProject = view.sourceName !== null || Boolean(production);
  const hasAsset = view.media !== null;
  const isSequence = view.clips.length > 1;
  const hasMix = view.audio?.active ?? false;
  const canExport = view.canExport;
  const exportDurationUs = view.sequenceDurationUs > 0 ? view.sequenceDurationUs : view.trim ? view.trim.endUs - view.trim.startUs : 0;
  const exportVideo = useMemo(() => view.media && canExport
    ? estimateExport({ bytes: view.media.bytes, durationUs: view.media.durationUs, width: view.media.width, height: view.media.height }, view.exportPreset, exportDurationUs)
    : null, [view.media, view.exportPreset, exportDurationUs, canExport]);
  const exportVerdict = useMemo(() => exportVideo ? checkPlatform(exportPlatform, exportVideo) : null, [exportVideo, exportPlatform]);
  const missingClips = view.clips.filter(clip => !clip.linked).length;
  const missingAudio = view.audio?.mix.clips.filter(clip => !view.audio?.linked.includes(clip.id)).length ?? 0;
  const missingLogo = Boolean(view.logo && !view.logo.linked);
  const missingOverlays = (view.overlays ?? []).filter(layer => layer.asset && layer.linked === false).length;
  const unattached = Boolean((view.intro && !view.intro.imageUrl) || (view.outro && !view.outro.imageUrl));
  const composition = compositionMode ? view.composition : null;
  const playbackUrl = composition?.url ?? view.previewUrl;
  const missingImages = ([["intro", view.intro], ["outro", view.outro]] as const)
    .filter(([, card]) => card && !card.imageUrl).map(([slot]) => slot);
  const hasEditor = view.media !== null && view.trim !== null;
  const durationUs = composition?.segments.at(-1)?.endUs ?? view.media?.durationUs ?? 0;
  const clipStartMs = view.trim ? Math.round(view.trim.startUs / 1000) : 0;
  const clipDurationMs = view.trim ? Math.round((view.trim.endUs - view.trim.startUs) / 1000) : Math.round((view.media?.durationUs ?? 0) / 1000);
  const clipKey = (view.selectedClipId ?? "") + "|" + (view.sourceName ?? "") + "|" + view.projectName;
  const captionBaseMs = transcriptBaseMs(studioTranscript, clipStartMs);
  const captionParsedRange = captionRange(captionStart, captionEnd, clipStartMs, clipDurationMs);
  const captionPreviewRange = "error" in captionParsedRange ? { startMs: clipStartMs, endMs: clipStartMs + clipDurationMs } : captionParsedRange;
  const { cues: styledCues, error: styledCuesError } = useStyledCues(studioTranscript, captionBaseMs, captionPreviewRange.startMs, captionPreviewRange.endMs, captionConfig.keywords, clipKey);

  useEffect(() => {
    setCaptionStart("");
    setCaptionEnd("");
  }, [clipKey]);

  const selectedTimelineStart = view.clips.slice(0, Math.max(0, view.clips.findIndex(clip => clip.id === view.selectedClipId)))
    .reduce((time, clip) => time + clip.trimmedDurationUs, 0);

  function adopt(next: View, preserveTrimDraft = false) {
    if (!pendingSequence.current) {
      const index = next.clips.findIndex(clip => clip.id === next.selectedClipId);
      const start = next.clips.slice(0, Math.max(0, index)).reduce((time, clip) => time + clip.trimmedDurationUs, 0);
      const clip = next.clips[index];
      if (next.selectedClipId !== view.selectedClipId || start !== selectedTimelineStart ||
          next.trim?.startUs !== view.trim?.startUs || next.trim?.endUs !== view.trim?.endUs) {
        const sourceTime = Math.round((video.current?.currentTime ?? 0) * 1_000_000);
        const offset = next.selectedClipId === view.selectedClipId && clip
          ? Math.max(0, Math.min(clip.trimmedDurationUs, sourceTime - clip.startUs)) : 0;
        setTimelinePosition(start + offset);
      }
    }
    if (next.previewUrl !== view.previewUrl || (compositionMode && next.composition?.url !== view.composition?.url)) {
      rangeStop.current = null;
      setPosition(0);
      setPlaying(false);
      setReady(false);
    }
    if (next.previewUrl && next.previewUrl === view.previewUrl && next.selectedClipId !== view.selectedClipId) {
      const player = video.current;
      if (player && ready) {
        player.pause();
        player.currentTime = 0;
      }
      rangeStop.current = null;
      setPlaying(false);
      setPosition(0);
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
    setThumb(null);
    setThumbError("");
    setThumbTime("0");
  }, [view.selectedClipId, view.sourceName]);

  useEffect(() => {
    void invoke("studio_menu_state", { hasProject, hasAsset, canExport, busy: job !== null }).catch(() => {});
  }, [hasProject, hasAsset, canExport, job]);

  useEffect(() => {
    onStatus({
      name: view.projectName,
      save: !hasProject ? "No media" : dirty ? "Unsaved changes" : "Saved",
      activity: progress ? progress.phase + (progress.phase === "Rendering" ? " " + progress.percent + "%" : "") : job ?? "Ready",
    });
  }, [onStatus, view.projectName, hasProject, dirty, job, progress]);

  useEffect(() => {
    if (!visible) stopSequence();
  }, [visible]);

  useEffect(() => {
    if (!video.current) return;
    video.current.volume = volume;
    video.current.muted = mute;
  }, [playbackUrl, volume, mute]);

  useEffect(() => {
    if (!playing) return;
    let frame: number;
    let lastProgress = performance.now();
    let lastPosition = -1;
    function check() {
      const player = video.current;
      if (!player || player.paused) return;
      if (rangeStop.current !== null && player.currentTime >= rangeStop.current) {
        player.pause();
        player.currentTime = Math.max(0, rangeStop.current - 0.001);
        rangeStop.current = null;
        return;
      }
      if (sequenceRun.current || (compositionMode && hasMix)) {
        if (player.currentTime !== lastPosition || player.seeking || document.hidden) {
          lastPosition = player.currentTime;
          lastProgress = performance.now();
        } else if (performance.now() - lastProgress > 4000) {
          stopSequence();
          setError("Preview stopped advancing. Check the Windows audio output and press Play to retry.");
          return;
        }
        const selected = view.clips.find(clip => clip.id === view.selectedClipId);
        if (selected && Math.round(player.currentTime * 1_000_000) >= selected.endUs) timelineFrame(player);
      }
      frame = requestAnimationFrame(check);
    }
    frame = requestAnimationFrame(check);
    return () => cancelAnimationFrame(frame);
  }, [playing, view.selectedClipId, playbackUrl, compositionMode, hasMix]);

  useEffect(() => {
    if (pending && !dialog.current?.open) dialog.current?.showModal();
    if (!pending && dialog.current?.open) dialog.current.close();
  }, [pending]);

  useEffect(() => {
    if (job) return;
    const previous = restoreFocus.current;
    restoreFocus.current = null;
    if (!visible || !previous || document.activeElement !== document.body) return;
    const target = previous.isConnected && !previous.matches(":disabled") && !previous.closest("dialog:not([open])")
      ? previous : workspace.current?.querySelector<HTMLElement>("#studio-heading");
    target?.focus({ preventScroll: true });
  }, [job, visible]);

  function announce(text: string) { setNotice({ text, id: ++noticeSequence.current }); }

  function fail(reason: unknown) { setError(reason instanceof Error ? reason.message : String(reason)); }

  async function withJob(label: Job, run: (operationId: number) => Promise<void>, onFailure?: () => void) {
    if (busy.current) return;
    busy.current = true;
    setError("");
    setNotice(null);
    const operation = { id: ++jobSequence.current, cancelling: false };
    activeJob.current = operation;
    const focused = document.activeElement;
    restoreFocus.current = focused instanceof HTMLElement && workspace.current?.contains(focused) ? focused : null;
    setJob(label);
    try {
      await run(operation.id);
    } catch (reason) {
      onFailure?.();
      if (reason === "Studio operation cancelled.") announce(reason);
      else fail(reason);
    } finally {
      activeJob.current = null;
      setCancelling(false);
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
      announce("Trim aligned to video frames: " + displayTime(exact.startUs) + " to " + displayTime(exact.endUs) + ".");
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
    setNotice(null);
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
      announce("Project saved.");
      saved = true;
    });
    return saved;
  }

  async function replace(action: Replacement, discard: boolean) {
    if (action === "exit") {
      await invoke("studio_exit", { discard }).catch(fail);
      return;
    }
    await withJob(action === "import" ? "Importing video" : action === "import-package" ? "Importing project package" : "Opening project", async operationId => {
      const result = action === "import"
        ? await invoke<View | null>("studio_import", { relink: false, discard, operationId })
        : action === "import-package"
          ? await invoke<View | null>("studio_package_import", { discard, operationId })
          : typeof action === "object"
          ? "recentId" in action
            ? await invoke<View>("studio_open_recent", { id: action.recentId, discard })
            : "customId" in action
              ? await invoke<View>("studio_instantiate_custom", { id: action.customId, discard })
              : await invoke<View>("studio_new_from_template", { id: action.templateId, discard })
          : await invoke<View | null>(action === "new" ? "studio_new" : "studio_open", { discard });
      if (result) {
        adopt(result);
        if (action === "import-package") announce("Portable project imported.");
      }
    });
  }

  function request(action: Replacement) {
    stopSequence();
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

  function addClips() {
    if (!view.sequenceImportAvailable || view.clips.length >= view.clipLimit) return;
    void withJob("Importing video", async operationId => {
      await verifyDraft();
      const result = await invoke<View | null>("studio_add_clips", { operationId });
      if (result) {
        adopt(result);
        announce("Video clips added.");
      }
    });
  }

  function editSequence(clip: Clip, action: ClipAction, before: string | null = null, splitUs?: number) {
    if (action === "select") {
      const index = view.clips.findIndex(row => row.id === clip.id);
      seekTimeline(view.clips.slice(0, Math.max(0, index)).reduce((time, row) => time + row.trimmedDurationUs, 0));
      return;
    }
    stopSequence();
    void changeTrim(async () => {
      await verifyDraft();
      const next = await invoke<View>("studio_edit_sequence", { clipId: clip.id, action, before, splitUs });
      adopt(next);
      if (action === "remove") {
        announce("Clip removed from the sequence.");
        requestAnimationFrame(() => document.getElementById("studio-sequence-heading")?.focus());
      } else if (action === "duplicate" || action === "split") {
        announce(action === "duplicate" ? "Clip duplicated." : "Clip split at the nearest video frame.");
      } else {
        announce("Clip moved to position " + (next.clips.findIndex(row => row.id === clip.id) + 1) + ".");
      }
    });
  }

  function attach() {
    void withJob("Importing video", async operationId => {
      const result = await invoke<View | null>("studio_import", { relink: true, discard: false, operationId });
      if (result) adopt(result);
    });
  }


  function switchPlayer(value: boolean) {
    stopSequence();
    if (value === compositionMode) return;
    video.current?.pause();
    rangeStop.current = null;
    setPlaying(false);
    setReady(false);
    setPosition(0);
    setCompositionMode(value);
  }

  function chooseCard(slot: Slot, relink: boolean) {
    void withJob("Importing image", async operationId => {
      const next = await invoke<View | null>("studio_card_pick", { slot, relink, operationId });
      if (next) adopt(next, true);
    });
  }

  function editCard(slot: Slot, settings: CardSettings | null) {
    void changeTrim(async () => {
      adopt(await invoke<View>("studio_card_edit", { slot, settings }), true);
      announce(settings ? "Image settings applied." : "Image removed.");
    });
  }

  function openComposition() {
    void withJob("Preparing composition preview", async operationId => {
      await verifyDraft();
      const next = await invoke<View>("studio_composition_preview", { operationId });
      adopt(next);
      switchPlayer(true);
      announce("Composition preview ready.");
    });
  }

  function exportPackage() {
    void withJob("Exporting project package", async operationId => {
      await verifyDraft();
      if (await invoke<boolean>("studio_package_export", { operationId })) {
        announce("Portable project package saved.");
      }
    });
  }

  function exportClip(force = false) {
    stopSequence();
    if (!canExport || unattached || missingLogo || missingOverlays > 0) return;
    if (!force && exportVerdict && !exportVerdict.fits) {
      setExportConfirm({ name: exportVerdict.name, problems: exportVerdict.problems });
      announce("Export check has warnings for " + exportVerdict.name + ". Choose Export anyway to export.");
      return;
    }
    setExportConfirm(null);
    void withJob("Exporting MP4", async operationId => {
      await verifyDraft();
      const channel = new Channel<{ phase: string; percent: number }>();
      channel.onmessage = value => {
        if (activeJob.current?.id === operationId) setProgress(value);
      };
      const result = await invoke<
        { status: "saved"; filename: string; bytes: number; cataloged: boolean } | { status: "cancelled" } | null
      >("studio_export", { progress: channel, operationId });
      if (result?.status === "cancelled") announce("Export cancelled.");
      if (result?.status === "saved") {
        announce("Verified MP4 saved: " + result.filename + " · " + size(result.bytes) + "." +
          (result.cataloged ? "" : " The Artifacts catalog could not be updated."));
      }
    });
  }

  function cancel() {
    const operation = activeJob.current;
    if (!operation || operation.cancelling) return;
    operation.cancelling = true;
    setCancelling(true);
    const reset = () => {
      operation.cancelling = false;
      setCancelling(false);
    };
    void invoke<boolean>("studio_cancel", { operationId: operation.id }).then(accepted => {
      if (activeJob.current === operation && !accepted) reset();
    }).catch(reason => {
      if (activeJob.current !== operation) return;
      reset();
      fail(reason);
    });
  }

  function seek(seconds: number) {
    if (!video.current || !ready) return;
    if (sequenceRun.current) stopSequence();
    rangeStop.current = null;
    video.current.currentTime = Math.min(video.current.duration, Math.max(0, seconds));
    setPosition(video.current.currentTime);
  }

  function playRange(startSeconds: number, endSeconds: number) {
    if (!video.current || !ready || compositionMode) return;
    if (sequenceRun.current) stopSequence();
    rangeStop.current = endSeconds;
    video.current.currentTime = Math.max(0, startSeconds);
    setPosition(video.current.currentTime);
    if (video.current.paused) void video.current.play().catch(fail);
  }

  function play() {
    if (!video.current) return;
    if (sequenceRun.current) stopSequence();
    else if (video.current.paused) void video.current.play().catch(fail);
    else video.current.pause();
  }

  function playTrim() {
    stopSequence();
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

  function stopSequence(reset = false) {
    sequenceRun.current = false;
    setSequencePlaying(false);
    pendingSequence.current = null;
    video.current?.pause();
    if (reset) {
      rangeStop.current = null;
      setTimelinePosition(0);
    }
  }

  function settleTimeline(player: HTMLVideoElement, clipId: string | null) {
    const target = pendingSequence.current;
    if (!target || target.clipId !== clipId || player.readyState < HTMLMediaElement.HAVE_METADATA) return;
    pendingSequence.current = null;
    player.currentTime = Math.min(player.duration, target.sourceTime);
    setPosition(player.currentTime);
    if (sequenceRun.current) void player.play().catch(reason => { stopSequence(); fail(reason); });
  }

  useEffect(() => {
    if (ready && !compositionMode && video.current) settleTimeline(video.current, view.selectedClipId);
  }, [ready, compositionMode, view.selectedClipId, job]);

  function seekTimeline(time: number, continuePlaying = false) {
    if (busy.current || view.clips.length === 0) return;
    const nextPosition = Math.max(0, Math.min(view.sequenceDurationUs, time));
    let start = 0;
    const target = view.clips.find((clip, index) => {
      if (nextPosition < start + clip.trimmedDurationUs || index === view.clips.length - 1) return true;
      start += clip.trimmedDurationUs;
      return false;
    });
    if (!target) return;
    sequenceRun.current = continuePlaying;
    setSequencePlaying(continuePlaying);
    video.current?.pause();
    rangeStop.current = null;
    setCompositionMode(false);
    setTimelinePosition(nextPosition);
    pendingSequence.current = {
      clipId: target.id,
      sourceTime: Math.min(target.endUs - 1, target.startUs + nextPosition - start) / 1_000_000,
    };
    if (ready && !compositionMode && target.id === view.selectedClipId && video.current) {
      settleTimeline(video.current, target.id);
      return;
    }
    void withJob("Preparing clip preview", async operationId => {
      await verifyDraft();
      let next = target.id === view.selectedClipId ? await invoke<View>("studio_snapshot") :
        await invoke<View>("studio_edit_sequence", { clipId: target.id, action: "select" });
      if (!next.media) {
        adopt(next);
        stopSequence();
        announce("Locate the original video to play this timeline position.");
        return;
      }
      if (!next.previewUrl) {
        adopt(next);
        next = await invoke<View>("studio_prepare_preview", { clipId: target.id, operationId });
      }
      adopt(next);
    }, () => stopSequence());
  }

  function toggleSequence() {
    if (sequenceRun.current) {
      stopSequence();
      return;
    }
    seekTimeline(timelinePosition >= view.sequenceDurationUs ? 0 : timelinePosition, true);
  }

  function timelineFrame(player: HTMLVideoElement, ended = false) {
    setPosition(player.currentTime);
    const clip = view.clips.find(row => row.id === view.selectedClipId);
    if (!clip || compositionMode) return;
    const now = Math.round(player.currentTime * 1_000_000);
    const total = selectedTimelineStart + Math.min(clip.trimmedDurationUs, Math.max(0, now - clip.startUs));
    setTimelinePosition(total);
    if (!sequenceRun.current || pendingSequence.current || (!ended && now < clip.endUs)) return;
    player.pause();
    const end = selectedTimelineStart + clip.trimmedDurationUs;
    if (end >= view.sequenceDurationUs) {
      setTimelinePosition(view.sequenceDurationUs);
      stopSequence();
    } else {
      seekTimeline(end, true);
    }
  }

  function prepareSelectedPreview() {
    if (!view.selectedClipId) return;
    const clipId = view.selectedClipId;
    void withJob("Preparing clip preview", async operationId => {
      const next = await invoke<View>("studio_prepare_preview", { clipId, operationId });
      adopt(next, true);
    });
  }

  function timelineHistory(redo: boolean) {
    stopSequence();
    void changeTrim(async () => {
      await verifyDraft();
      const next = await invoke<View>("studio_timeline_history", { redo });
      adopt(next);
      announce(redo ? "Timeline edit redone." : "Timeline edit undone.");
    });
  }

  function audioPlayhead() {
    let remaining = timelinePosition;
    let samples = view.audio?.introSamples ?? 0;
    for (const clip of view.clips) {
      const frameSamples = Math.max(1, Math.round(clip.trimmedDurationUs * 30 / 1_000_000)) * 1600;
      if (remaining < clip.trimmedDurationUs) return samples + Math.min(frameSamples, Math.round(remaining * 48000 / 1_000_000));
      samples += frameSamples;
      remaining -= clip.trimmedDurationUs;
    }
    return samples;
  }

  function pickAudio(track: Track, at: number, relink: string | null, fit: boolean, libraryId?: string) {
    void withJob("Importing audio", async operationId => {
      await verifyDraft();
      const next = await invoke<View | null>("studio_audio_pick", {track, at, relink, fit, libraryId, operationId});
      if (next) {
        adopt(next);
        announce(relink ? "Original audio linked." : "Audio added to the timeline.");
      }
    });
  }

  function addGeneratedNarration(asset: VoiceAsset) {
    const at = audioPlayhead();
    void withJob("Importing audio", async operationId => {
      await verifyDraft();
      const libraryId = await invoke<string>("studio_voice_register", { id: asset.id });
      const next = await invoke<View | null>("studio_audio_pick", {
        track: "narration", at, relink: null, fit: false, libraryId, operationId,
      });
      if (next) {
        adopt(next);
        announce("Narration added at the playhead.");
      }
    });
  }

  async function editCaption(edit: CaptionEdit) {
    let saved = false;
    await changeTrim(async () => {
      await verifyDraft();
      adopt(await invoke<View>("studio_caption_edit", {edit}));
      announce("Caption track updated.");
      saved = true;
    });
    return saved;
  }

  function captionFile(save: boolean) {
    void withJob(save ? "Saving captions" : "Importing captions", async operationId => {
      await verifyDraft();
      const next = await invoke<View | null>("studio_caption_file", {export: save, operationId});
      if (next) {
        adopt(next);
        announce(save ? "SRT saved." : "SRT captions imported.");
      }
    });
  }

  function setCaptionStyle(style: CaptionStyle) {
    void changeTrim(async () => {
      adopt(await invoke<View>("studio_caption_style", { style }));
      announce("Caption style updated.");
    });
  }

  function placeTranscript(segments: TranscriptSegment[], timelineOffsetMs: number | null, timelineBasis: string | null) {
    void changeTrim(async () => {
      await verifyDraft();
      const offsetMs = timelineOffsetMs ?? Math.round(audioPlayhead() / 48);
      adopt(await invoke<View>("studio_transcription_place", {offsetMs, segments, timelineBasis}));
      announce("Transcript placed on the caption track.");
    });
  }

  async function cutTranscript(ranges: TranscriptCut[]) {
    if (busy.current) return;
    stopSequence();
    busy.current = true;
    setError("");
    setNotice(null);
    try {
      await verifyDraft();
      adopt(await invoke<View>("studio_transcript_cut", { ranges }));
      announce("Cut applied at the nearest video frames. Check captions and audio timing.");
    } catch (reason) {
      fail(reason);
      throw reason;
    } finally {
      busy.current = false;
    }
  }

  function addHighlightFromTranscript(name: string, startMs: number, endMs: number) {
    window.dispatchEvent(new CustomEvent("xen-clipfinder-add", { detail: { name, startMs, endMs } }));
  }

  async function pauseCut(minPauseMs: number) {
    const box: { value: { cuts: number; removedMs: number } | null } = { value: null };
    await withJob("Removing long pauses", async operationId => {
      await verifyDraft();
      const next = await invoke<{ view: View; cuts: number; removedMs: number }>("studio_pause_cut", { minPauseMs, keepMs: 200, operationId });
      adopt(next.view);
      box.value = { cuts: next.cuts, removedMs: next.removedMs };
    });
    return box.value;
  }

  async function setSmartReframe(enabled: boolean) {
    if (busy.current) return;
    let next: View | null = null;
    await changeTrim(async () => {
      next = await invoke<View>("studio_reframe_set", { enabled });
      adopt(next);
    });
    const applied = next as View | null;
    if (enabled && applied && applied.smartReframe && applied.reframe === null && applied.sequenceImportAvailable
        && (applied.exportPreset === "vertical" || applied.exportPreset === "square") && applied.clips.length > 0) {
      runReframeAnalysis();
    }
  }

  function runReframeAnalysis() {
    if (busy.current) return;
    void withJob("Analyzing smart reframe", async operationId => {
      const channel = new Channel<{ phase: string; percent: number }>();
      channel.onmessage = value => setProgress(value);
      const next = await invoke<View>("studio_reframe_analyze", { progress: channel, operationId });
      adopt(next);
      if (next.reframe) {
        announce("Smart reframe ready: " + next.reframe.sampleCount + " samples, crop moves "
          + next.reframe.movementPxPerSec.toFixed(1) + " px per second, "
          + next.reframe.clampedFrames + " frames at the frame edge.");
      }
    });
  }

  function changeFormat(preset: View["exportPreset"]) {
    setExportConfirm(null);
    void changeTrim(async () => {
      await verifyDraft();
      adopt(await invoke<View>("studio_set_production_format", {preset}));
      announce("Production format updated.");
    });
  }

  function chooseLogo(relink: boolean) {
    void withJob("Importing image", async operationId => {
      await verifyDraft();
      const result = await invoke<View | null>("studio_logo_pick", {relink, operationId});
      if (result) { adopt(result); announce("Logo linked."); }
    });
  }

  function editLogo(settings: LogoSettings | null) {
    void changeTrim(async () => {
      await verifyDraft();
      adopt(await invoke<View>("studio_logo_edit", {settings}));
      announce("Logo overlay updated.");
    });
  }

  function editCleanup(regions: CleanupRegion[], crop: CleanupCrop | null) {
    void changeTrim(async () => {
      await verifyDraft();
      adopt(await invoke<View>("studio_redaction_edit", {regions, crop}));
      announce("Watermark cleanup updated.");
    });
  }

  async function overlayPick(role: "overlay" | "titleBackground", relink: string | null = null) {
    if (job !== null) return;
    try {
      const next = await invoke<View | null>("studio_overlay_pick", { role, relink, operationId: null });
      if (next) {
        adopt(next, true);
        if (relink) announce("Original overlay image linked.");
      }
    } catch (reason) { setError(String(reason)); }
  }
  async function overlayRelink(id: string) {
    await overlayPick("overlay", id);
  }
  async function overlayEdit(id: string, patch: OverlayPatch) {
    if (job !== null) return;
    try {
      adopt(await invoke<View>("studio_overlay_edit", { id, startMs: patch.startMs, endMs: patch.endMs, position: patch.position, opacity: patch.opacity, enabled: patch.enabled ?? null }), true);
    } catch (reason) { setError(String(reason)); }
  }
  async function overlayToggle(id: string) {
    if (job !== null) return;
    try { adopt(await invoke<View>("studio_overlay_toggle", { id }), true); }
    catch (reason) { setError(String(reason)); }
  }
  async function overlayMove(id: string, direction: "up" | "down") {
    if (job !== null) return;
    try { adopt(await invoke<View>("studio_overlay_move", { id, direction }), true); }
    catch (reason) { setError(String(reason)); }
  }
  async function overlayRemove(id: string) {
    if (job !== null) return;
    try { adopt(await invoke<View>("studio_overlay_delete", { id }), true); }
    catch (reason) { setError(String(reason)); }
  }
  function editTitle(title: Title | null) {
    void changeTrim(async () => {
      await verifyDraft();
      adopt(await invoke<View>("studio_title_edit", {title}));
      announce("Text overlay updated.");
    });
  }

  function editTransition(edit: TransitionEdit) {
    void changeTrim(async () => {
      await verifyDraft();
      adopt(await invoke<View>("studio_transition_edit", {edit}));
      announce("Video transition updated.");
    });
  }

  function editAudio(edit: AudioEdit) {
    stopSequence();
    void changeTrim(async () => {
      await verifyDraft();
      adopt(await invoke<View>("studio_audio_edit", {edit}));
      announce("Audio updated.");
    });
  }

  async function readWaveform(clipId: string) {
    let peaks: number[] | undefined;
    await withJob("Reading waveform", async operationId => {
      peaks = await invoke<number[]>("studio_audio_waveform", {clipId, operationId});
    });
    return peaks;
  }

  function addLibraryClips(ids: string[]) {
    stopSequence();
    void withJob("Importing video", async operationId => {
      await verifyDraft();
      const result = await invoke<View>("studio_add_library_clips", {ids, operationId});
      adopt(result);
      announce(ids.length === 1 ? "Library clip added." : ids.length + " Library clips added.");
    });
  }

  function addDownload(downloadId: string) {
    stopSequence();
    void withJob("Importing video", async operationId => {
      await verifyDraft();
      const result = await invoke<View>("studio_add_download", { downloadId, operationId });
      adopt(result);
      announce("Downloaded video added to Studio.");
    });
  }

  async function makeThumbnailFrame(fromPlayhead: boolean) {
    setThumbError("");
    let offsetMs: number;
    if (fromPlayhead) {
      const offsetUs = Math.max(0, Math.round(position * 1_000_000) - selectedTimelineStart);
      offsetMs = Math.round(offsetUs / 1000);
    } else {
      try {
        const us = parseTime(thumbTime);
        offsetMs = Math.round(us / 1000);
      } catch (reason) {
        setThumbError(reason instanceof Error ? reason.message : String(reason));
        return;
      }
    }
    setThumbBusy(true);
    try {
      const result = await invoke<Thumbnail>("studio_thumbnail_frame", { offsetMs });
      setThumb(result);
    } catch (reason) {
      setThumbError(String(reason));
    } finally {
      setThumbBusy(false);
    }
  }

  async function chooseThumbnailImage() {
    setThumbError("");
    setThumbBusy(true);
    try {
      const result = await invoke<Thumbnail | null>("thumbnail_pick_image");
      if (result) setThumb(result);
    } catch (reason) {
      setThumbError(String(reason));
    } finally {
      setThumbBusy(false);
    }
  }

  function mediaInfo() {
    if (!hasProject) return;
    showInspector(true);
    requestAnimationFrame(() => document.getElementById("studio-inspector-heading")?.focus());
  }

  useImperativeHandle(ref, () => ({
    openRecent(id) { request({ recentId: id }); },
    newFromTemplate(id) { request({ templateId: id }); },
    newFromCustom(id) { request({ customId: id }); },
    addLibraryClips,
    addDownload,
    addLibraryAudio(id) { pickAudio("narration", 0, null, false, id); },
    openPanel(panel) {
      requestAnimationFrame(() => requestAnimationFrame(() => {
        if (panel === "translate") {
          const node = document.querySelector<HTMLElement>('[data-testid="translate-dub-panel"]');
          if (node) { node.scrollIntoView({ block: "start" }); node.querySelector<HTMLElement>("h2")?.focus({ preventScroll: true }); }
          return;
        }
        const details = document.querySelector<HTMLDetailsElement>('[data-testid="styled-captions-panel"]');
        if (details) {
          details.open = true;
          details.scrollIntoView({ block: "start" });
          details.querySelector<HTMLElement>("summary")?.focus({ preventScroll: true });
        } else {
          document.getElementById("studio-heading")?.focus();
        }
      }));
    },
    run(command) {
      switch (command) {
        case "new": case "open": case "exit": case "import-package": request(command); break;
        case "import":
          if (isSequence || (hasProject && view.sequenceImportAvailable)) addClips();
          else request("import");
          break;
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

  const captionTime = Math.round(compositionMode ? position * 1000 : audioPlayhead() / 48);
  const caption = view.captions?.stale ? undefined
    : view.captions?.cues.find(cue => cue.startMs <= captionTime && captionTime < cue.endMs);
  const phase = cancelling ? "Cancelling Studio operation…" : progress?.phase ?? job;
  const phaseDetail = job === "Exporting MP4" && phase ? exportPhaseHelp[phase] : undefined;
  const percent = !cancelling && phase === "Rendering" ? progress?.percent : undefined;

  const sequence = hasProject ? <ClipSequence clips={view.clips} selected={view.selectedClipId}
          durationUs={view.sequenceDurationUs} canAdd={view.sequenceImportAvailable} limit={view.clipLimit}
          busy={job !== null} add={addClips} edit={editSequence} /> : null;

  return <section ref={workspace} className="studio-page shell-page" aria-labelledby="studio-heading" hidden={!visible}>
    <div className="studio-title">
      <div className="studio-title-copy">
        <h1 id="studio-heading" tabIndex={-1}>Studio</h1>
        {view.sourceName && <p className="studio-source" title={view.sourceName}>{view.sourceName}</p>}
      </div>
      <div className="studio-actions studio-project-actions" role="group" aria-label="Project commands">
        {hasProject && <button className="secondary" disabled={job !== null} onClick={() => request("new")}>New project</button>}
        <button className="secondary" disabled={job !== null} onClick={() => request("open")}>Open project</button>
        {hasProject && <>
          <button className="secondary" aria-disabled={job !== null || undefined} onClick={() => void save()}>Save</button>
          <button className="secondary" aria-disabled={job !== null || undefined} onClick={() => void save(true)}>Save As</button>
          <button type="button" className="secondary" data-testid="studio-save-workflow" disabled={job !== null} onClick={() => {
            setWorkflowName((view.projectName && view.projectName !== "Untitled project" ? view.projectName + " workflow" : "My workflow").slice(0, 80));
            setWorkflowDescription("");
            setWorkflowError("");
            setWorkflowDialog(true);
          }}>Save as workflow</button>
          {view.packageBytes != null && <button type="button" className="secondary" disabled={job !== null} onClick={exportPackage}>
            Save portable package (about {size(view.packageBytes)})
          </button>}
          <button className="primary" data-export disabled={job !== null || !canExport || unattached || missingLogo || missingOverlays > 0}
            aria-describedby={isSequence && missingClips > 0 ? "studio-sequence-export" : undefined} onClick={() => exportClip()}>Export MP4</button>
        </>}
      </div>
    </div>
    {workflowDialog && hasProject && <div className="panel studio-workflow-dialog" role="dialog" aria-labelledby="save-workflow-title">
      <h2 id="save-workflow-title">Save as workflow</h2>
      <p className="muted">Saves the whole effect stack as a named preset: trim and splits, reframe, crop, transitions, title, logo, overlay, intro and outro cards, captions, audio mix with trim start, dub settings and export preset. It also stores references to the project media: source clip, logo, overlay images, cards, music bed and narration audio. Run on files uses those saved files. If a saved file moves, relink it once.</p>
      <form onSubmit={async event => {
        event.preventDefault();
        if (workflowBusy || !workflowName.trim()) return;
        setWorkflowBusy(true);
        setWorkflowError("");
        try {
          const result = await invoke<{ workflow: { name: string }; savedMedia: string[]; notSaved: string[] }>("workflow_save_project", { name: workflowName, description: workflowDescription });
          setWorkflowDialog(false);
          announce("Saved workflow \"" + result.workflow.name + "\". Saved media files: " + result.savedMedia.length + ". Could not be saved: " + result.notSaved.length + ". Open Workflows to see the plain list or run it on files.");
        } catch (reason) {
          setWorkflowError(String(reason));
        } finally {
          setWorkflowBusy(false);
        }
      }}>
        <label>Workflow name <input data-testid="studio-workflow-name" value={workflowName} maxLength={80} disabled={workflowBusy} onChange={event => setWorkflowName(event.target.value)} /></label>
        <label>Description (optional) <input value={workflowDescription} maxLength={300} disabled={workflowBusy} onChange={event => setWorkflowDescription(event.target.value)} /></label>
        {workflowError && <p className="message error" role="alert">{workflowError}</p>}
        <div className="studio-actions">
          <button type="submit" className="primary" data-testid="studio-save-workflow-confirm" disabled={workflowBusy || !workflowName.trim()}>{workflowBusy ? "Saving…" : "Save workflow"}</button>
          <button type="button" className="secondary" disabled={workflowBusy} onClick={() => setWorkflowDialog(false)}>Cancel</button>
        </div>
      </form>
    </div>}
    {hasProject && sharedProject && <div className="panel studio-shared-project" role="status">
      <strong>Shared project state — {sharedProject.name}</strong>
      <div className="studio-actions">
        <label>Project name <input value={sharedName} maxLength={120} disabled={sharedBusy || job !== null}
          onChange={event => setSharedName(event.target.value)} /></label>
        <button type="button" className="secondary" disabled={sharedBusy || job !== null || !sharedName.trim()} onClick={() => void renameSharedProject()}>Rename project</button>
      </div>
      <p>{sharedProject.clips.length} clip(s){sharedProject.clips.length > 0 ? " (" + sharedProject.clips.map(clip => clip.name).join(", ") + ")" : ""} · music/SFX: {sharedProject.music.length > 0 ? sharedProject.music.map(item => item.name + " [" + item.track + "]").join(", ") : "none"} · logo: {sharedProject.logo?.name ?? "none"} · overlays: {sharedProject.overlays.length > 0 ? sharedProject.overlays.map(item => item.name + " [" + (item.kind ?? item.role) + (item.startMs != null || item.endMs != null ? " " + (item.startMs ?? 0) + "-" + (item.endMs ?? 0) + "ms" : "") + " " + (item.opacity ?? 100) + "%]").join(", ") : "none"} · captions: {sharedProject.captions.count} · transcript: {sharedProject.transcript.segments} segment(s) · outputs: {sharedProject.outputs.length}</p>
      {sharedProject.outputs.length > 0 && <p className="muted">Latest output: {sharedProject.outputs[sharedProject.outputs.length - 1].path}</p>}
    </div>}
    {hasClips && <details className="panel production-catalog">
      <summary>Save as template</summary>
      <p>Saves clip lengths, production format, caption style, audio levels and logo placement. The new template starts with empty media slots.</p>
      <form className="production-filters" onSubmit={event => {
        event.preventDefault();
        const form = event.currentTarget;
        const values = new FormData(form);
        void changeTrim(async () => {
          await verifyDraft();
          await invoke("studio_save_as_template", { name: values.get("name"), description: values.get("description") });
          form.reset();
          announce("Custom template saved in Projects.");
        });
      }}>
        <label>Template name<input name="name" required maxLength={80} /></label>
        <label>Description<input name="description" maxLength={500} /></label>
        <button type="submit" className="secondary" disabled={job !== null}>Save template</button>
      </form>
    </details>}
    {production && <section className="panel production-catalog" aria-labelledby="studio-production-heading">
      <h2 id="studio-production-heading">{production.template.name}</h2>
      <p>{production.template.slots} clips · {(production.plannedFrames.reduce((sum, frames) => sum + frames, 0) / 30).toFixed(2)} seconds planned.</p>
      <details open={!production.matchesPlan}>
        <summary>Clip plan</summary>
        <ol>
          {Array.from({ length: Math.max(production.template.slots, production.clipFrames.length) }, (_, index) => {
            const frames = production.clipFrames[index];
            const planned = production.plannedFrames[index];
            return <li key={index}>{view.clips[index]?.name ?? "Awaiting video"} · {frames === undefined
              ? ((planned ?? 0) / 30).toFixed(2) + " s target"
              : (frames / 30).toFixed(2) + " s" + (planned === undefined ? " · Extra clip" :
                frames !== planned ? " · " + (planned / 30).toFixed(2) + " s target" : "")}</li>;
          })}
        </ol>
      </details>
      {!production.matchesPlan && <label className="settings-checkbox">
        <input type="checkbox" checked={production.allowVariance} disabled={job !== null}
          onChange={event => {
            const allow = event.target.checked;
            void changeTrim(async () => {
              await verifyDraft();
              adopt(await invoke<View>("studio_template_variance", { allow }));
            });
          }} />
        Use my current clip count and timing for export
      </label>}
      <button type="button" className="secondary" disabled={job !== null || !view.sequenceImportAvailable || view.clips.length >= view.clipLimit}
        onClick={addClips}>Add video to the clip plan</button>
    </section>}
    {hasEditor && <nav className="studio-workflow" aria-label="Studio sections">
      <a href="#studio-source-heading">1 Source</a>
      <a href="#studio-trim-step-heading" data-studio-section="trim">2 Trim</a>
      <a href="#studio-frame-heading">3 Frame &amp; shape</a>
      <a href="#studio-look-heading">4 Look</a>
      <a href="#studio-text-heading">5 Text &amp; captions</a>
      <a href="#studio-audio-heading">6 Audio &amp; music</a>
      <a href="#studio-export-heading">7 Export</a>
      <a href="#studio-more-heading">More options</a>
    </nav>}
    {isSequence && missingClips > 0 && <p className="studio-relink-note" id="studio-sequence-export">
      Locate {missingClips === 1 ? "the missing clip" : missingClips + " missing clips"} before exporting.
      {" "}<a href="#studio-sequence-heading">Go to clip sequence</a>
    </p>}
    {unattached && <p className="studio-relink-note">
      Relink the {missingImages.join(" and ")} {missingImages.length === 1 ? "image" : "images"} to export.
      {" "}<a href="#studio-images-heading">Go to intro &amp; outro</a>
    </p>}
    {(missingAudio > 0 || missingLogo || missingOverlays > 0) && <p className="studio-relink-note">
      {missingAudio > 0 && <>Locate {missingAudio} {missingAudio === 1 ? "audio source" : "audio sources"} in Audio tracks. </>}
      {missingLogo && "Locate the original logo in Logo overlay. "}
      {missingOverlays > 0 && <>Locate {missingOverlays} missing overlay {missingOverlays === 1 ? "image" : "images"} in Overlay layers.</>}
    </p>}
    {view.catalogNotice && <p className="message notice" role="status">{view.catalogNotice}</p>}
    {view.workerDiagnostic && <p className="studio-worker-note">{view.workerDiagnostic}</p>}
    <p className={view.recoveryNotice ? "message notice" : "studio-speech"} role="status" aria-atomic="true" tabIndex={view.recoveryNotice ? 0 : undefined}>{view.recoveryNotice}</p>
    <p className={error ? "message error" : "studio-speech"} role="alert" aria-atomic="true" tabIndex={error ? 0 : undefined}>{error}</p>
    <p className="studio-speech" role="status" aria-atomic="true">{phase}</p>
    {/* Announce each completion as a node addition. Narrator can repeat replaced status text. */}
    <div className="studio-speech" aria-live="polite" aria-relevant="additions">
      {notice && <span key={notice.id}>{notice.text}</span>}
    </div>
    {notice && <p className={"message studio-notice " + (notice.text.includes("cancelled") ? "neutral" : "notice")} aria-hidden="true">{notice.text}</p>}
    {exportConfirm && <div className="panel platform-warning warn export-confirm" role="alert">
      <strong>Export check has warnings for {exportConfirm.name}:</strong>
      <ul>
        {exportConfirm.problems.map(problem => <li key={problem}>{problem}</li>)}
      </ul>
      <div className="post-actions">
        <button type="button" className="primary" disabled={job !== null} onClick={() => exportClip(true)}>Export anyway</button>
        <button type="button" className="secondary" onClick={() => setExportConfirm(null)}>Cancel</button>
      </div>
    </div>}
    {job && <div className="studio-operation panel">
      <div>
        <div className="studio-progress-title"><strong>{phase}</strong>
          {percent !== undefined && <span aria-hidden="true">{Math.round(percent)}%</span>}
        </div>
        {phaseDetail && <p className="studio-phase-detail">{phaseDetail}</p>}
        <progress aria-label={phase ?? job} max={100} value={percent} />
      </div>
      {(job === "Transcribing local media" || job === "Verifying transcription pack" || job === "Finding highlights" || job === "Making transcript" || job === "Exporting captioned clips" || job === "Removing long pauses" || job === "Generating voice" || job === "Verifying voice pack" || job === "Importing video" || job === "Importing audio" || job === "Reading waveform" || job === "Exporting MP4" || job === "Analyzing smart reframe" || job === "Exporting highlight clips" || job === "Exporting project package" || job === "Importing project package" || job === "Importing image" || (job === "Preparing composition preview" || job === "Preparing clip preview")) && <button className="secondary" aria-disabled={cancelling || undefined} onClick={cancel}>Cancel operation</button>}
    </div>}
    <div className="studio-steps">
      <section className="studio-step panel" aria-labelledby="studio-source-heading">
        <div className="studio-step-head"><span className="studio-step-num" aria-hidden="true">1</span><div><h2 id="studio-source-heading" tabIndex={-1}>Source</h2><p className="muted">Start here: import the video, preview it, and choose clips.</p></div></div>
    <Timeline clips={view.clips} selected={view.selectedClipId} position={timelinePosition} limit={view.clipLimit}
      busy={job !== null} playing={sequencePlaying} canUndo={view.canUndo} canRedo={view.canRedo}
      seek={seekTimeline} toggle={toggleSequence} stop={() => stopSequence(true)}
      edit={editSequence} history={timelineHistory} addLibrary={addLibraryClips} />
    <div className={"studio-layout" + (isSequence ? " studio-multi" : "") + (inspector && hasProject ? "" : " inspector-collapsed")}>
      {isSequence && sequence}
      <div className="studio-edit">
        <section className="panel studio-preview" aria-labelledby="preview-heading">
          <div className="studio-panel-head">
            <h2 id="preview-heading" tabIndex={-1}>{playbackUrl || hasAsset ? "Preview" : hasClips ? "Reconnect source video" : "Start with a video"}</h2>
            {hasProject && <button className="secondary" aria-expanded={inspector} aria-controls="studio-inspector" onClick={() => showInspector(!inspector)}>
              {inspector ? "Hide inspector" : "Show inspector"}
            </button>}
          </div>

          {(hasMix || Boolean(view.logo) || Boolean(view.title) || view.transitions.length > 0 || view.exportPreset !== "h264Mp4" || view.redactions.length > 0 || Boolean(view.crop) || Boolean(view.dub) || (view.overlays ?? []).length > 0 || Boolean(view.captions?.cues.length && !view.captions.stale) || (view.media && !isSequence && (view.intro || view.outro))) && <div className="studio-transport">
            <button className="secondary" disabled={job !== null || compositionMode || unattached || ((hasMix || (view.overlays ?? []).length > 0) && !view.canExport)}
              onClick={openComposition}>{hasMix ? "Prepare mixed preview" : "Preview composition"}</button>
            {compositionMode && <button className="secondary" onClick={() => switchPlayer(false)}>Back to source preview</button>}
          </div>}
          {composition && <div className="studio-transport" aria-label="Composition segments">
            {composition.segments.map(segment => <button key={segment.name} className="secondary" disabled={!ready}
              onClick={() => seek(segment.startUs / 1_000_000)} aria-label={"Seek to " + segment.name}>
              {segment.name} · {displayTime(segment.startUs)}
            </button>)}
          </div>}
          {playbackUrl ? <>
            <div className="studio-preview-frame">
            <video key={playbackUrl} ref={video} src={playbackUrl} aria-label={compositionMode ? (hasMix ? "Mixed production preview" : "Composition preview") : "Imported video preview"} playsInline preload="metadata"
              onLoadedMetadata={event => {setReady(true); settleTimeline(event.currentTarget, view.selectedClipId);}}
              onPlay={() => setPlaying(true)} onPause={() => setPlaying(false)}
              onEnded={event => {setPlaying(false); timelineFrame(event.currentTarget, true);}}
              onTimeUpdate={event => timelineFrame(event.currentTarget)}
              onError={() => { stopSequence(); setReady(false); setError("Windows could not play this generated preview."); }} />
              {ready && !compositionMode && view.smartReframe && view.reframe && view.trim
                && view.reframe.clipStartUs === view.trim.startUs && view.reframe.clipEndUs === view.trim.endUs
                && position * 1_000_000 >= view.trim.startUs && position * 1_000_000 <= view.trim.endUs && <ReframeGuide
                  reframe={view.reframe} timeMs={Math.round(position * 1000 - view.reframe.clipStartUs / 1000)} />}
              {ready && compositionMode && view.smartReframe && view.reframe && <ReframeGuide
                reframe={view.reframe} timeMs={Math.max(0, Math.min(view.reframe.durationMs, Math.round(position * 1000 - view.reframe.clipStartUs / 1000)))} />}
              {ready && compositionMode && showSafeAreas && <SafeAreaGuide key={playbackUrl} video={video} platform={safePlatform} />}
              {ready && !compositionMode && caption && <p className={"studio-caption-text " + (view.captions?.style ?? "standard")}>{caption.text}</p>}
              {ready && !compositionMode && view.title && view.title.startMs <= captionTime && captionTime < view.title.endMs &&
                <p className={"studio-overlay-title " + view.title.position}>{view.title.text}</p>}
              {ready && !compositionMode && studioTranscript && captionBaseMs !== null && styledCues.length > 0 &&
                <StyledCaptionOverlay config={captionConfig} cues={styledCues} rangeStartMs={captionPreviewRange.startMs} rangeEndMs={captionPreviewRange.endMs}
                  position={position} playing={playing} getTime={() => video.current?.currentTime ?? position} />}
            </div>
            {compositionMode && view.smartReframe && <p className="studio-reframe-status studio-reframe-note" role="status">Smart reframe is on: the export will follow the subject{view.reframe ? ", and the yellow guide shows the crop path." : ". Analyze this clip to see the crop path guide."}</p>}
            <div className="studio-transport">
              <button className="secondary" disabled={!ready} onClick={play}>{playing ? "Pause" : "Play"}</button>
              <button className="secondary" disabled={!ready} onClick={() => seek(0)}>Restart</button>
              <button className="secondary" disabled={!ready} onClick={() => setMute(!mute)}>{mute ? "Unmute" : "Mute"}</button>
              {compositionMode && <button type="button" className="secondary" aria-pressed={showSafeAreas}
                onClick={() => setShowSafeAreas(value => !value)}>Safe-area guides</button>}
              {compositionMode && showSafeAreas && <label>Guide for <select value={safePlatform} onChange={event => setSafePlatform(event.target.value as SafePlatform)}>
                {safePlatforms.map(platform => <option key={platform.id} value={platform.id}>{platform.label}</option>)}
              </select></label>}
              <label>Volume<input aria-label="Preview volume" type="range" min={0} max={1} step={0.05} value={volume}
                onChange={event => setVolume(Number(event.target.value))} /></label>
            </div>
            <label className="studio-position">Playback position
              <input type="range" min={0} max={durationUs / 1_000_000} step={0.001} value={position}
                aria-valuetext={displayTime(Math.round(position * 1_000_000))} disabled={!ready}
                onChange={event => seek(Number(event.target.value))} />
            </label>
            <p className="studio-time">{displayTime(Math.round(position * 1_000_000))} / {displayTime(durationUs)}</p>
          </> : hasAsset ? <div className="studio-empty">
            <p>Generate a preview for this clip when you need to see it.</p>
            <button className="primary" disabled={job !== null} onClick={prepareSelectedPreview}>Prepare preview</button>
          </div> : <div className="studio-empty">
            <p>{hasClips ? isSequence && !view.sequenceImportAvailable
              ? "Restart this development build with the isolated Studio worker enabled to locate and preview clips."
              : "Locate the original video to restore the preview and continue editing."
              : "Choose a local video to preview, trim, and export. Your original stays unchanged."}</p>
            <button className="primary" disabled={job !== null || (isSequence && !view.sequenceImportAvailable)}
              onClick={hasClips ? attach : view.production ? addClips : () => request("import")}>
              {hasClips ? "Relink source video" : "Import video"}
            </button>
            {!hasProject && view.sequenceImportAvailable &&
              <button className="secondary" disabled={job !== null} onClick={addClips}>Import multiple videos</button>}
            {!hasProject && <span className="studio-import-shortcut"><kbd>Ctrl</kbd> + <kbd>I</kbd></span>}
          </div>}
        </section>
        {!isSequence && sequence}

      </div>
      <aside className="panel studio-inspector" id="studio-inspector" hidden={!inspector || !hasProject} aria-labelledby="studio-inspector-heading">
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
          {!isSequence && <button className="secondary" disabled={job !== null} onClick={() => request("import")}>Replace video</button>}
        </> : <p className="muted">{hasProject ? "Source not attached." : "No video imported."}</p>}
      </aside>
    </div>

      </section>
      <section className="studio-step panel" aria-labelledby="studio-trim-step-heading">
        <div className="studio-step-head"><span className="studio-step-num" aria-hidden="true">2</span><div><h2 id="studio-trim-step-heading" tabIndex={-1}>Trim</h2><p className="muted">Set the start and end of the selected clip.</p></div></div>
        {view.media && view.trim && <form className="panel studio-trim" aria-labelledby="trim-heading" onSubmit={submitTrim}>
          <div className="studio-panel-head"><h2 id="trim-heading" tabIndex={-1}>Trim</h2>
            <p className="studio-selection">Selected <strong>{displayTime(view.trim.endUs - view.trim.startUs)}</strong></p>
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

      </section>
      <section className="studio-step panel" aria-labelledby="studio-frame-heading">
        <div className="studio-step-head"><span className="studio-step-num" aria-hidden="true">3</span><div><h2 id="studio-frame-heading" tabIndex={-1}>Frame and shape</h2><p className="muted">Choose the output shape, smart reframe, crop and watermark cleanup.</p></div></div>
    {hasProject && view.sequenceImportAvailable && <label className="panel studio-format">Production format
      <select value={view.exportPreset} disabled={job !== null} onChange={event => changeFormat(event.target.value as View["exportPreset"])}>
        <option value="h264Mp4">Match first clip (source size)</option>
        <option value="widescreen">YouTube, X, LinkedIn · 16:9 · 1920 × 1080</option>
        <option value="vertical">Shorts, TikTok, Reels, Snapchat · 9:16 · 1080 × 1920</option>
        <option value="portrait">Instagram feed · 4:5 · 1080 × 1350</option>
        <option value="square">Square post · 1:1 · 1080 × 1080</option>
      </select>
    </label>}
    {hasProject && view.sequenceImportAvailable && (view.exportPreset === "vertical" || view.exportPreset === "square") && (() => {
      const label = view.exportPreset === "vertical" ? "9:16" : "1:1";
      const seconds = Math.max(1, Math.ceil(((clipDurationMs > 0 ? clipDurationMs : 1000) / 60000) * REFRAME_SECONDS_PER_MINUTE + 0.4));
      const samples = Math.max(1, Math.round(clipDurationMs / 1000 * 2));
      return <div className="panel studio-reframe-panel">
        <label className="settings-checkbox">
          <input type="checkbox" checked={view.smartReframe} disabled={job !== null}
            onChange={event => void setSmartReframe(event.target.checked)} />
          Smart reframe
        </label>
        <p className="studio-reframe-help">Smart reframe follows the subject with a moving {label} crop window instead of a fixed center crop, so the subject stays in frame. It samples 2 frames per second (about {samples} samples for this clip) and takes about {seconds} s per clip. A thin guide on the preview shows the crop window. Vertical and square exports fill the frame with no black bars; wide stays unchanged.</p>
        {view.smartReframe && view.reframe && <p className="studio-reframe-status">Ready: {view.reframe.sampleCount} samples at 2 per second, crop center ({view.reframe.firstCenter[0].toFixed(0)}, {view.reframe.firstCenter[1].toFixed(0)}) to ({view.reframe.lastCenter[0].toFixed(0)}, {view.reframe.lastCenter[1].toFixed(0)}) source px, movement {view.reframe.movementPxPerSec.toFixed(1)} px/s, {view.reframe.clampedFrames} frames at the frame edge, subject inside crop in {view.reframe.subjectInsideSamples}/{view.reframe.sampleCount} samples. Analysis took {(view.reframe.analysisMs / 1000).toFixed(1)} s.</p>}
        {view.smartReframe && !view.reframe && <p className="studio-reframe-status">Smart reframe is on. This clip has no analysis yet. <button type="button" className="secondary" disabled={job !== null} onClick={runReframeAnalysis}>Analyze this clip</button></p>}
      </div>;
    })()}
    {hasProject && view.sequenceImportAvailable &&
      <CleanupWorkspace key={"cleanup:" + JSON.stringify(view.redactions) + JSON.stringify(view.crop)} regions={view.redactions} crop={view.crop} busy={job !== null} apply={editCleanup} />}
      </section>
      <section className="studio-step panel" aria-labelledby="studio-look-heading">
        <div className="studio-step-head"><span className="studio-step-num" aria-hidden="true">4</span><div><h2 id="studio-look-heading" tabIndex={-1}>Look</h2><p className="muted">Transitions, overlays, logo and intro and outro cards.</p></div></div>
    {view.sequenceImportAvailable && (view.clips.length > 1 || view.transitions.length > 0) &&
      <TransitionWorkspace clips={view.clips} transitions={view.transitions} busy={job !== null} edit={editTransition} />}
    {hasProject && view.sequenceImportAvailable &&
      <OverlayWorkspace overlays={view.overlays ?? []} busy={job !== null}
        pick={overlayPick} edit={overlayEdit} toggle={overlayToggle} move={overlayMove} remove={overlayRemove} relink={id => { void overlayRelink(id); }} />}
    {hasProject && view.sequenceImportAvailable &&
      <LogoWorkspace key={"logo:" + JSON.stringify(view.logo)} logo={view.logo} busy={job !== null} pick={chooseLogo} edit={editLogo} />}
        {hasProject && <section className="studio-images" aria-labelledby="studio-images-heading">
          <h2 id="studio-images-heading" tabIndex={-1}>Intro &amp; outro</h2>
          <div className="studio-image-cards">
            {(["intro", "outro"] as const).map(slot => <ImageCardEditor key={slot} slot={slot} card={view[slot]}
              disabled={job !== null || (isSequence && !view.sequenceImportAvailable)} pick={relink => chooseCard(slot, relink)}
              apply={settings => editCard(slot, settings)} remove={() => editCard(slot, null)} />)}
          </div>
        </section>}
      </section>
      <div className="studio-step-pair" id="studio-captions-audio-heading" tabIndex={-1}>
      <section className="studio-step panel" aria-labelledby="studio-text-heading">
        <div className="studio-step-head"><span className="studio-step-num" aria-hidden="true">5</span><div><h2 id="studio-text-heading" tabIndex={-1}>Text and captions</h2><p className="muted">Title, captions and styled caption burn-in.</p></div></div>
    {hasProject && view.sequenceImportAvailable &&
      <TitleWorkspace key={"title:" + JSON.stringify(view.title)} title={view.title} time={captionTime}
        duration={Math.floor((view.audio?.programSamples ?? 0) / 48)} busy={job !== null} edit={editTitle} />}
    {view.captions && <CaptionWorkspace key={view.clips[0]?.id} track={view.captions} time={captionTime}
      duration={Math.floor((view.audio?.programSamples ?? 0) / 48)} busy={job !== null}
      edit={editCaption} file={captionFile} setStyle={setCaptionStyle} />}
    <StyledCaptions busy={job !== null} hasEditor={hasEditor}
      sourceName={view.sourceName} clipStartMs={clipStartMs} durationMs={clipDurationMs} clipKey={clipKey}
      transcript={studioTranscript} onTranscriptReady={setStudioTranscript}
      config={captionConfig} onConfigChange={setCaptionConfig}
      startText={captionStart} endText={captionEnd} onStartChange={setCaptionStart} onEndChange={setCaptionEnd}
      cues={styledCues} cuesError={styledCuesError}
      run={withJob} announce={announce} reportProgress={setProgress} />
      </section>
      <section className="studio-step panel" aria-labelledby="studio-audio-heading">
        <div className="studio-step-head"><span className="studio-step-num" aria-hidden="true">6</span><div><h2 id="studio-audio-heading" tabIndex={-1}>Audio and music</h2><p className="muted">Music bed, narration, dub settings and generated voice.</p></div></div>
    {view.audio && view.sequenceImportAvailable && <AudioWorkspace audio={view.audio} busy={job !== null}
      playhead={audioPlayhead()} edit={editAudio} pick={pickAudio} waveform={readWaveform} />}
    <TranslateDubPanel busy={job !== null} clipStartMs={clipStartMs} clipDurationMs={clipDurationMs}
      onRefresh={() => void invoke<View>("studio_snapshot").then(next => setView(next)).catch(() => {})}
      onStatus={announce} />
      </section>
      </div>
      <section className="studio-step panel studio-step-export" aria-labelledby="studio-export-heading">
        <div className="studio-step-head"><span className="studio-step-num" aria-hidden="true">7</span><div><h2 id="studio-export-heading" tabIndex={-1}>Export</h2><p className="muted">Check the shape and size for your platform, then export the MP4.</p></div></div>
    {canExport && exportVideo && exportVerdict && <ExportPlatformCheck video={exportVideo} verdict={exportVerdict}
      platformId={exportPlatform} onPlatformChange={id => { setExportPlatform(id); setExportConfirm(null); }} />}
        <div className="studio-actions">
          <button type="button" className="primary" data-testid="studio-export-step" disabled={job !== null || !canExport || unattached || missingLogo || missingOverlays > 0} onClick={() => exportClip()}>Export MP4</button>
          <span className="muted">The MP4 is saved to your output folder and added to the Asset Library.</span>
        </div>
      </section>
      <MoreOptions signal={String(studioTranscript ? 1 : 0) + (thumb ? "t" : "") + String(view.clips.length) + String(view.selectedClipId ?? "") + String(view.captions?.cues.length ?? 0)}>
        {hasEditor && <section className="panel studio-thumbnail" aria-labelledby="thumbnail-heading">
          <div className="studio-panel-head"><h2 id="thumbnail-heading" tabIndex={-1}>Thumbnail</h2>
            <p className="muted">Use a frame from this video or import an image. Copy the path and choose that file when you upload.</p>
          </div>
          <div className="studio-time-fields">
            <div>
              <label htmlFor="thumbnail-time">Frame time in this clip</label>
              <input id="thumbnail-time" inputMode="decimal" value={thumbTime} disabled={job !== null || thumbBusy}
                onChange={event => { setThumbTime(event.target.value); setThumbError(""); }} />
            </div>
          </div>
          <p className="muted">Enter seconds or hours:minutes:seconds. The time starts at the trim start of the selected clip.</p>
          <div className="studio-actions">
            <button className="primary" type="button" disabled={job !== null || thumbBusy} onClick={() => void makeThumbnailFrame(false)}>{thumbBusy ? "Making thumbnail…" : "Use this frame"}</button>
            <button className="secondary" type="button" disabled={!ready || compositionMode || job !== null || thumbBusy} onClick={() => void makeThumbnailFrame(true)}>Use current frame</button>
            <button className="secondary" type="button" disabled={job !== null || thumbBusy} onClick={() => void chooseThumbnailImage()}>Import image…</button>
          </div>
          {thumbError && <p className="message error" role="alert">{thumbError}</p>}
          <ThumbnailOutput thumbnail={thumb} busy={thumbBusy || job !== null} />
          {thumb && <ThumbnailComposer thumbnail={thumb} busy={thumbBusy || job !== null} onSaved={result => {
            setThumb(result);
            setThumbError("");
            announce("Thumbnail with title saved. Copy the new path for the upload page.");
          }} />}
        </section>}

    <ClipFinder busy={job !== null} hasEditor={hasEditor}
      projectName={view.projectName} sourceName={view.sourceName}
      durationMs={Math.round((view.media?.durationUs ?? 0) / 1000)}
      position={compositionMode ? null : position} seek={ready && !compositionMode ? seek : undefined}
      run={withJob} announce={announce} reportProgress={setProgress}
      smartReframe={view.smartReframe} onSmartReframeChange={enabled => { void setSmartReframe(enabled); }} />
    <HighlightFinder busy={job !== null} hasEditor={hasEditor}
      sourceName={view.sourceName}
      clipStartMs={clipStartMs}
      durationMs={clipDurationMs}
      clipKey={clipKey}
      transcript={studioTranscript}
      onTranscriptReady={setStudioTranscript}
      seek={ready && !compositionMode ? seek : undefined}
      playRange={ready && !compositionMode ? playRange : undefined}
      run={withJob} announce={announce} reportProgress={setProgress} />
    <TranscriptionWorkspace visible={visible} busy={job !== null}
      hasProject={hasProject} canPlace={Boolean(view.captions && !view.captions.stale)}
      seek={ready && !compositionMode ? seek : undefined}
      clipStartMs={view.trim ? Math.round(view.trim.startUs / 1000) : 0}
      run={withJob} place={placeTranscript} cut={cutTranscript} pauseCut={pauseCut} addHighlight={addHighlightFromTranscript} announce={announce}
      onTranscript={setStudioTranscript} />
    <VoiceStudio busy={job !== null} visible={visible} canPlace={view.audio !== null && canExport}
      remainingSamples={Math.max(0, (view.audio?.programSamples ?? 0) - audioPlayhead())}
      run={withJob} announce={announce} addToTimeline={addGeneratedNarration}
      reportPhase={phase => setProgress({ phase, percent: 0 })} />
      </MoreOptions>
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
