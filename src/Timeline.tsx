import { useEffect, useRef, useState, type DragEvent, type KeyboardEvent } from "react";
import { displayTime } from "./studio-time";
import type { Clip, ClipAction } from "./ClipSequence";

export const LIBRARY_DRAG = "application/x-xen-library-clips";
const CLIP_DRAG = "application/x-xen-timeline-clip";

export function readLibraryDrag(transfer: DataTransfer): string[] | null {
  if (!transfer.types.includes(LIBRARY_DRAG)) return null;
  try {
    const ids: unknown = JSON.parse(transfer.getData(LIBRARY_DRAG));
    if (Array.isArray(ids) && ids.length > 0 && ids.length <= 80 &&
        ids.every(id => typeof id === "string" && /^[0-9a-f-]{36}$/i.test(id))) return ids;
  } catch { return null; }
  return null;
}

export function Timeline({ clips, selected, position, busy, playing, canUndo, canRedo, limit,
  seek, toggle, stop, edit, history, addLibrary }: {
  clips: Clip[]; selected: string | null; position: number; busy: boolean; playing: boolean;
  canUndo: boolean; canRedo: boolean; limit: number;
  seek: (time: number) => void; toggle: () => void; stop: () => void;
  edit: (clip: Clip, action: ClipAction, before?: string | null, splitUs?: number) => void;
  history: (redo: boolean) => void; addLibrary: (ids: string[]) => void;
}) {
  const [zoom, setZoom] = useState(1);
  const [width, setWidth] = useState(0);
  const [dropTarget, setDropTarget] = useState<string | null>(null);
  const scroller = useRef<HTMLDivElement>(null);
  const drag = useRef<string | null>(null);
  let duration = 0;
  const segments = clips.map(clip => {
    const start = duration;
    duration += clip.trimmedDurationUs;
    return { clip, start, end: duration };
  });
  const active = segments.find(segment => segment.clip.id === selected);
  const percent = (time: number) => duration ? 100 * time / duration : 0;
  const rulerWidth = Math.max(width, Math.min(width * zoom, 65536));
  const ticks = duration > 0 ? [0, 1, 2, 3, 4].map(index => Math.round(duration * index / 4)) : [0];
  const splitAllowed = Boolean(active?.clip.linked && position > active.start && position < active.end && clips.length < limit);

  useEffect(() => {
    const node = scroller.current;
    if (!node) return;
    const observer = new ResizeObserver(([entry]) => setWidth(entry.contentRect.width));
    observer.observe(node);
    return () => observer.disconnect();
  }, []);

  function split() {
    if (active && splitAllowed) edit(active.clip, "split", null, active.clip.startUs + position - active.start);
  }

  function key(event: KeyboardEvent<HTMLDivElement>) {
    const target = event.target;
    if (busy || !(target instanceof HTMLElement) || /INPUT|TEXTAREA|SELECT/.test(target.tagName)) return;
    const modified = event.ctrlKey && !event.altKey && !event.metaKey;
    if (modified && event.key.toLowerCase() === "z") {
      event.preventDefault();
      if (event.shiftKey ? canRedo : canUndo) history(event.shiftKey);
    } else if (!event.ctrlKey && !event.altKey && !event.metaKey && event.key.toLowerCase() === "s" && splitAllowed) {
      event.preventDefault();
      split();
    } else if (!event.ctrlKey && !event.altKey && !event.metaKey && event.key === "Delete" && active && clips.length > 1) {
      event.preventDefault();
      edit(active.clip, "remove");
    }
  }

  function allowDrop(event: DragEvent, id: string) {
    if (busy || (!event.dataTransfer.types.includes(CLIP_DRAG) && !event.dataTransfer.types.includes(LIBRARY_DRAG))) return;
    event.preventDefault();
    event.stopPropagation();
    event.dataTransfer.dropEffect = event.dataTransfer.types.includes(CLIP_DRAG) ? "move" : "copy";
    setDropTarget(id);
  }

  function drop(event: DragEvent, before: string | null) {
    if (busy) return;
    event.preventDefault();
    event.stopPropagation();
    setDropTarget(null);
    if (drag.current) {
      const clip = clips.find(row => row.id === drag.current);
      drag.current = null;
      if (clip) edit(clip, "moveBefore", before);
      return;
    }
    const ids = readLibraryDrag(event.dataTransfer);
    if (ids) addLibrary(ids);
  }

  return <section className="panel studio-timeline" aria-labelledby="studio-timeline-heading">
    <div className="studio-panel-head">
      <div><h2 id="studio-timeline-heading" tabIndex={-1}>Timeline</h2>
        <p className="timeline-clock">{displayTime(Math.min(position, duration))} / {displayTime(duration)}</p></div>
      <div className="timeline-tools" role="group" aria-label="Timeline zoom">
        <button className="secondary" disabled={zoom <= 1} aria-label="Zoom out timeline" onClick={() => setZoom(value => value / 2)}>−</button>
        <button className="secondary" disabled={zoom >= 16} aria-label="Zoom in timeline" onClick={() => setZoom(value => value * 2)}>+</button>
        <button className="secondary" onClick={() => {setZoom(1); if (scroller.current) scroller.current.scrollLeft = 0;}}>Fit</button>
      </div>
    </div>
    <div onKeyDown={key}>
      <div className="timeline-tools timeline-editing" role="group" aria-label="Timeline commands">
        <button className="primary" disabled={busy || !duration} onClick={toggle}>{playing ? "Pause sequence" : "Play sequence"}</button>
        <button className="secondary" disabled={!duration} onClick={stop}>Stop sequence</button>
        <button className="secondary" disabled={busy || !canUndo} aria-keyshortcuts="Control+Z" onClick={() => history(false)}>Undo</button>
        <button className="secondary" disabled={busy || !canRedo} aria-keyshortcuts="Control+Shift+Z" onClick={() => history(true)}>Redo</button>
        <button className="secondary" disabled={busy || !splitAllowed} aria-keyshortcuts="S" onClick={split}>Split at playhead</button>
        <button className="secondary" disabled={busy || !active || clips.length >= limit}
          onClick={() => active && edit(active.clip, "duplicate")}>Duplicate clip</button>
      </div>
      <div className="timeline-scroll" ref={scroller}>
        <div className="timeline-track" style={{width: rulerWidth || "100%"}}>
          <div className="timeline-ruler" aria-hidden="true">{ticks.map((tick, index) =>
            <span key={index} style={{left: percent(tick) + "%"}}>{displayTime(tick)}</span>)}</div>
          <input className="timeline-scrub" type="range" aria-label="Sequence playhead"
            aria-valuetext={displayTime(Math.min(position, duration))} min={0} max={duration || 1}
            step={1} value={Math.min(position, duration)} disabled={busy || !duration}
            onChange={event => seek(Number(event.target.value))}
            onKeyDown={event => {
              const steps: Record<string, number> = {ArrowLeft: -33333, ArrowRight: 33333, ArrowDown: -33333, ArrowUp: 33333};
              if (event.key in steps) {
                event.preventDefault();
                seek(Math.min(duration, Math.max(0, position + steps[event.key])));
              }
            }} />
          <div className="timeline-clips" onDragOver={event => allowDrop(event, "end")} onDrop={event => drop(event, null)}
            onDragLeave={event => {if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setDropTarget(null);}}>
            {segments.map(({clip, start, end}, index) =>
              <button key={clip.id} type="button" className={"timeline-clip" + (dropTarget === clip.id ? " timeline-drop-target" : "")}
                style={{left: percent(start) + "%", width: percent(end - start) + "%"}}
                title={clip.name + " · " + displayTime(end - start)}
                aria-label={clip.name + ", timeline clip " + (index + 1) + ", " + displayTime(end - start) + (clip.linked ? "" : ", source missing")}
                aria-pressed={selected === clip.id} disabled={busy} draggable={!busy}
                onClick={() => seek(start)} onDragStart={event => {
                  drag.current = clip.id;
                  event.dataTransfer.setData(CLIP_DRAG, clip.id);
                  event.dataTransfer.effectAllowed = "move";
                }} onDragEnd={() => {drag.current = null; setDropTarget(null);}}
                onDragOver={event => allowDrop(event, clip.id)}
                onDrop={event => {
                  if (event.dataTransfer.types.includes(LIBRARY_DRAG)) { drop(event, null); return; }
                  const rect = event.currentTarget.getBoundingClientRect();
                  drop(event, event.clientX < rect.left + rect.width / 2 ? clip.id : segments[index + 1]?.clip.id ?? null);
                }}>
                <strong>{index + 1}. {clip.name}</strong>
                <span>{displayTime(end - start)}{clip.linked ? "" : " · Missing"}</span>
              </button>)}
            {!clips.length && <p>Import video or drop a Media Library asset here.</p>}
            {duration > 0 && <div className="timeline-playhead" aria-hidden="true" style={{left: percent(position) + "%"}} />}
          </div>
        </div>
      </div>
      {clips.length > 0 && <div className={"timeline-append" + (dropTarget === "end" ? " timeline-drop-target" : "")}
        onDragOver={event => allowDrop(event, "end")} onDragLeave={() => setDropTarget(null)}
        onDrop={event => drop(event, null)}>Drop here to append</div>}
    </div>
  </section>;
}

