import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useEffectEvent, useRef, useState } from "react";

export type UpdateStatus = {
  installed: string;
  channel: string;
  available: string | null;
  notes: string | null;
  checkedAtMs: number | null;
  enabled: boolean;
  staged: boolean;
};

type Progress = { phase: string; received: number; total: number };
const autoKey = "xen.auto-update-check";
const checkedKey = "xen.update-last-check";
const daily = 86_400_000;

export function UpdatesSettings({ status, onStatus, checkRequest }: {
  status: UpdateStatus | null;
  onStatus: (value: UpdateStatus) => void;
  checkRequest: number;
}) {
  const [automatic, setAutomatic] = useState(() => localStorage.getItem(autoKey) === "true");
  const [lastChecked, setLastChecked] = useState(() => Number(localStorage.getItem(checkedKey)) || 0);
  const [busy, setBusy] = useState<"check" | "download" | "install" | null>(null);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [error, setError] = useState("");
  const [decision, setDecision] = useState(false);
  const locked = useRef(false);

  async function run(action: "check" | "download" | "install") {
    if (!status?.enabled || locked.current) return;
    locked.current = true;
    setBusy(action);
    setProgress(null);
    setError("");
    try {
      if (action === "install") {
        await invoke("update_install");
      } else {
        const channel = new Channel<Progress>();
        channel.onmessage = setProgress;
        onStatus(await invoke<UpdateStatus>("update_" + action, action === "download" ? { progress: channel } : undefined));
      }
    } catch (reason) {
      setError(String(reason));
      const refreshed = await invoke<UpdateStatus>("update_status").catch(() => null);
      if (refreshed) onStatus(refreshed);
    } finally {
      if (action === "check") {
        const checked = Date.now();
        localStorage.setItem(checkedKey, String(checked));
        setLastChecked(checked);
      }
      locked.current = false;
      setBusy(null);
      setProgress(null);
      setDecision(false);
    }
  }

  const check = useEffectEvent(() => { void run("check"); });
  useEffect(() => {
    if (checkRequest > 0) check();
  }, [checkRequest]);
  const enabled = status?.enabled === true;
  useEffect(() => {
    if (enabled && automatic && Date.now() - lastChecked >= daily) check();
  }, [enabled, automatic, lastChecked]);

  return <section className="panel shell-info" aria-labelledby="settings-updates-heading">
    <h2 id="settings-updates-heading" tabIndex={-1}>Updates</h2>
    <p>{status ? "Installed " + status.installed + " · " + status.channel : "Reading the installed version…"}</p>
    {status && !status.enabled && <p>A production update service is not configured for this build.</p>}
    {enabled && <>
      <p>Signed development updates use a local test channel.</p>
      <p>Last checked {lastChecked ? new Date(lastChecked).toLocaleString() : "—"}</p>
      {error && <p role="alert" className="message error">{error}</p>}
      {status?.available && <p><strong>Available {status.available}</strong></p>}
      {status?.notes && <p className="update-notes">{status.notes}</p>}
      <button type="button" className="secondary" disabled={busy !== null} onClick={() => void run("check")}>Check for updates</button>
      {status?.available && !status.staged && <button type="button" className="primary" disabled={busy !== null}
        onClick={() => void run("download")}>Download and verify</button>}
      {busy && <div role="status" aria-live="polite">
        {progress?.phase ?? (busy === "check" ? "Checking for updates…" : busy === "install" ? "Starting verified installer…" : "Connecting…")}
        {progress?.phase === "Downloading" && <progress aria-label="Update download" max={progress.total} value={progress.received} />}
      </div>}
      {!busy && !error && lastChecked > 0 && !status?.available && <p role="status">No update is available.</p>}
      {status?.staged && <p role="status">Package verified and ready to install.</p>}
      {status?.staged && !decision && <button type="button" className="primary" disabled={busy !== null}
        onClick={() => setDecision(true)}>Install and restart</button>}
      {decision && <div className="confirmation">
        <p>XEN will close and reopen to install the verified development update.</p>
        <button type="button" className="primary" disabled={busy !== null} onClick={() => void run("install")}>Confirm restart</button>
        <button type="button" className="secondary" disabled={busy !== null} onClick={() => setDecision(false)}>Keep working</button>
      </div>}
      <label className="settings-checkbox"><input type="checkbox" checked={automatic} onChange={event => {
        const value = event.target.checked;
        localStorage.setItem(autoKey, String(value));
        setAutomatic(value);
      }} /> Check automatically at launch, at most once a day</label>
    </>}
  </section>;
}

export function ProductNotices() {
  return <section className="panel shell-info" aria-labelledby="help-notices">
    <h2 id="help-notices" tabIndex={-1}>Product notices</h2>
    <p>Draft notices for this Windows preview. Public terms require legal review.</p>
    <details><summary>Terms and User Agreement</summary>
      <p>Use XEN for media you are authorized to download, edit, or publish. Follow the rights and site terms that apply to your sources. Keep backups of important projects and media. The bundled tools have separate license notices in the application package.</p>
    </details>
    <details><summary>Security</summary>
      <p>Studio selects source files through the Windows picker and protects the originals. The installed Studio uses a scoped Windows worker. XEN checks rendered MP4 files before publishing them without replacing a file. Recovery journals track unfinished work locally.</p>
    </details>
    <details><summary>Privacy, cookies, and local storage</summary>
      <p>Projects, download history, and application settings stay on this device. Download contacts media services when you request a link analysis or download. Clipboard access only happens when you choose Paste link(s). The desktop app uses local storage for preferences and has no XEN tracking-cookie feature or account service.</p>
    </details>
    <details><summary>Download and installation</summary>
      <p>Use an approved Windows ARM64 package and keep WebView2 available. A portable copy must keep its sibling tools. Use the update controls only in the signed local pilot until a production channel is configured.</p>
    </details>
  </section>;
}
