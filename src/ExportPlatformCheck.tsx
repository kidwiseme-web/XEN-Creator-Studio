import { rules, durationText, shapeText, sizeText, type PlatformId, type Verdict, type VideoShape } from "./platformChecks";

export function ExportPlatformCheck({ video, verdict, platformId, onPlatformChange }: {
  video: VideoShape;
  verdict: Verdict;
  platformId: PlatformId;
  onPlatformChange: (id: PlatformId) => void;
}) {
  return <section className="panel export-check" aria-labelledby="export-check-heading">
    <div className="export-check-head">
      <h2 id="export-check-heading">Export check</h2>
      <label>Platform
        <select value={platformId} onChange={event => onPlatformChange(event.target.value as PlatformId)}>
          {rules.map(rule => <option key={rule.id} value={rule.id}>{rule.name}</option>)}
        </select>
      </label>
    </div>
    <p className="export-check-meta">Planned export: {video.width} × {video.height} ({shapeText(video.width, video.height)}) · {durationText(video.durationMs)} · about {sizeText(video.bytes)} (estimated from the clip size and export format; the final size is checked in Post after export).</p>
    <div className={verdict.fits ? "platform-warning fits" : "platform-warning warn"} role="status">
      <strong>{verdict.fits ? "Fits " + verdict.name + "." : "Check before export for " + verdict.name + ":"}</strong>
      {!verdict.fits && <ul>
        {verdict.problems.map(problem => <li key={problem}>{problem}</li>)}
      </ul>}
      <p className="export-check-note">{verdict.note}</p>
    </div>
  </section>;
}
