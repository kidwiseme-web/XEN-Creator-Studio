import { useEffect, useRef, useState, type ReactNode } from "react";

export type JourneyStep = 1 | 2 | 3 | 4 | 5;
export const JOURNEY: Array<{ step: JourneyStep; title: string; short: string; target: string }> = [
  { step: 1, title: "Find media", short: "Tube and Download", target: "tube-heading" },
  { step: 2, title: "Studio", short: "Source and trim", target: "studio-source-heading" },
  { step: 3, title: "Captions and audio", short: "Text, captions, music, dub", target: "studio-captions-audio-heading" },
  { step: 4, title: "Export", short: "Check and save MP4", target: "studio-export-heading" },
  { step: 5, title: "Library", short: "Asset Library and reuse", target: "asset-library-heading" },
];

export function JourneyBar({ current, onStep }: { current: JourneyStep; onStep: (step: JourneyStep) => void }) {
  const step = JOURNEY[current - 1];
  const next = JOURNEY[current % 5];
  return <nav className="journey-bar" aria-label="Main path">
    <div className="journey-where" role="status" aria-live="polite">
      <span className="journey-kicker">Main path</span>
      <strong data-testid="journey-position">Step {current} of 5: {step.title}</strong>
    </div>
    <ol className="journey-steps">
      {JOURNEY.map(item => <li key={item.step}>
        <button type="button" data-testid={"journey-step-" + item.step} className={"journey-step" + (item.step === current ? " current" : "")}
          aria-current={item.step === current ? "step" : undefined} onClick={() => onStep(item.step)}>
          <span className="journey-num" aria-hidden="true">{item.step}</span><span>{item.title}</span>
        </button>
      </li>)}
    </ol>
    <button type="button" className="primary journey-next" data-testid="journey-next" onClick={() => onStep(next.step)}>
      {current === 5 ? "Next: Start again at Find media →" : "Next: " + next.title + " →"}
    </button>
  </nav>;
}

export const MEDIA_SOURCES = [
  { id: "pixabay", label: "Pixabay" },
  { id: "pexels", label: "Pexels" },
  { id: "giphy", label: "Giphy" },
  { id: "freesound", label: "Freesound" },
  { id: "openverse", label: "Openverse" },
  { id: "wikimedia", label: "Wikimedia Commons" },
];

export function MediaSourceTabs({ first, prefix, active, onPick }: {
  first: { id: string; label: string }; prefix: "tube-source-" | "asset-source-"; active: string; onPick: (id: string) => void;
}) {
  const tabs = [first, ...MEDIA_SOURCES];
  return <div className="source-tabs" role="tablist" aria-label="Media sources">
    {tabs.map(tab => <button key={tab.id} type="button" role="tab" data-testid={prefix + tab.id}
      aria-selected={active === tab.id} className={"source-tab" + (active === tab.id ? " active" : "")}
      onClick={() => onPick(tab.id)}>{tab.label}</button>)}
  </div>;
}

/** One fold for advanced Studio controls. It opens by itself when an advanced value changes. */
export function MoreOptions({ children, signal }: { children: ReactNode; signal: string }) {
  const [open, setOpen] = useState(false);
  const first = useRef(signal);
  useEffect(() => {
    if (signal !== first.current) {
      first.current = signal;
      if (signal && signal !== "{}" && signal !== "0") setOpen(true);
    }
  }, [signal]);
  return <section className="panel studio-more-options" aria-labelledby="studio-more-heading">
    <div className="studio-more-head">
      <h2 id="studio-more-heading" tabIndex={-1}>More options</h2>
      <button type="button" className="secondary" data-testid="studio-more-toggle" aria-expanded={open} aria-controls="studio-more-body" onClick={() => setOpen(value => !value)}>
        {open ? "Hide more options" : "More options"}
      </button>
    </div>
    <p className="muted">Advanced tools: transcription, voice studio, clip finder, highlights and thumbnails. This panel opens by itself when one of these is changed.</p>
    {open && <div id="studio-more-body" className="studio-more-body">{children}</div>}
  </section>;
}
