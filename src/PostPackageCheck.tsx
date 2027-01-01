import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { checkVideo, durationText, shapeText, sizeText, type PlatformId, type VideoCheck } from "./platformChecks";

export function PostPackageCheck({ platformId, onCheck }: { platformId?: PlatformId; onCheck?: (check: VideoCheck | null) => void }) {
  const [check, setCheck] = useState<VideoCheck | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  function update(next: VideoCheck | null) {
    setCheck(next);
    onCheck?.(next);
  }

  async function choose() {
    setError("");
    try {
      const path = await invoke<string | null>("post_pick_video");
      if (!path) return;
      setBusy(true);
      const result = await invoke<VideoCheck>("post_check_video", { path });
      update(result);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  const verdicts = check ? checkVideo(check) : [];
  const fits = verdicts.filter(item => item.fits).length;

  return <section className="panel post-package" aria-labelledby="post-package-heading">
    <h2 id="post-package-heading">Video check</h2>
    <p className="post-tags">Choose the video you exported from Studio. XEN reads its shape, length and size, then checks it against the chosen platform and all other platform limits. Platform rules change, so check the platform help page before you post.</p>
    <div className="post-actions">
      <button type="button" className="secondary" disabled={busy} onClick={() => void choose()}>{busy ? "Checking video…" : check ? "Choose another video…" : "Choose exported video…"}</button>
      {check && <button type="button" className="secondary" disabled={busy} onClick={() => { update(null); setError(""); }}>Clear check</button>}
    </div>
    {error && <p className="message error" role="alert">{error}</p>}
    {check && <>
      <p className="post-package-meta"><strong title={check.path}>{check.name}</strong> · {check.width} × {check.height} ({shapeText(check.width, check.height)}) · {durationText(check.durationMs)} · {sizeText(check.bytes)} · {check.videoCodec}{check.audioCodec ? " + " + check.audioCodec : " · no audio"}</p>
      <p className={fits === verdicts.length ? "post-counter" : "post-counter over"} role="status">{fits === verdicts.length ? "Fits all " + verdicts.length + " platform checks." : "Fits " + fits + " of " + verdicts.length + " platform checks. Read the notes below."}</p>
      <ul className="post-package-list" aria-label="Platform checks">
        {verdicts.map(item => <li key={item.id} className={(item.fits ? "post-package-row fits" : "post-package-row warn") + (item.id === platformId ? " chosen" : "")}>
          <div className="post-package-head">
            <strong>{item.name}{item.id === platformId ? " · chosen platform" : ""}</strong>
            <span>{item.fits ? "Fits" : "Check"}</span>
          </div>
          {item.problems.map(problem => <p key={problem} className="post-package-problem">{problem}</p>)}
          <p className="post-package-note">{item.note}</p>
        </li>)}
      </ul>
    </>}
  </section>;
}
