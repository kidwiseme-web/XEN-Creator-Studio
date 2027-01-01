import { invoke } from "@tauri-apps/api/core";
import { useRef, useState } from "react";

const components = {
  download: "Downloader",
  mediaProcessor: "Media processing",
  mediaInspector: "Media inspection",
  transcription: "Transcription",
  speechSynthesis: "Speech synthesis",
  projectData: "Project data",
  artifactCatalog: "Artifact catalog",
  portableProject: "Portable project",
  identity: "Account identity",
  otherWorker: "Other worker",
};

const outcomes = {
  completed: "Completed",
  cancelled: "Canceled",
  timedOut: "Timed out",
  setupFailed: "Could not prepare worker",
  statusUnavailable: "Worker status unavailable",
  outputFailed: "Could not read worker output",
  exitFailed: "Worker reported failure",
  resourceLimit: "Memory limit reached",
  interrupted: "Worker handling interrupted",
  validationFailed: "Validation failed",
  storageFailed: "Could not save data",
};

type Snapshot = {
  applicationVersion: string;
  dropped: number;
  events: {
    sequence: number;
    unixMs: number;
    elapsedMs: number;
    peakJobCommitBytes?: number;
    component: keyof typeof components;
    outcome: keyof typeof outcomes;
  }[];
};

export function WorkerDiagnostics() {
  const [snapshot, setSnapshot] = useState<Snapshot>();
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  const pending = useRef(false);

  async function refresh() {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setMessage("");
    try {
      const result = await invoke<Snapshot>("guardian_worker_snapshot");
      setSnapshot(result);
      setMessage(result.events.length ? "Worker diagnostics refreshed." : "No worker or project data outcomes this session.");
    } catch {
      setMessage("Worker diagnostics are temporarily unavailable. Try again.");
    } finally {
      pending.current = false;
      setBusy(false);
    }
  }

  return <section className="panel shell-info" aria-labelledby="worker-diagnostics-heading">
    <h2 id="worker-diagnostics-heading">Worker diagnostics</h2>
    <details>
      <summary>Recent worker outcomes</summary>
      <p>Shows up to 32 worker and project data outcomes from this session.</p>
      <button type="button" className="secondary" aria-disabled={busy} onClick={() => void refresh()}>
        Refresh worker diagnostics
      </button>
      <p role="status">{message}</p>
      {snapshot && <>
        {snapshot.dropped > 0 && <p>Some outcomes could not be recorded while diagnostics were busy.</p>}
        {snapshot.events.length > 0 && <ul>
          {snapshot.events.map(event => <li key={event.sequence}>
            {components[event.component]} · {outcomes[event.outcome]} · {(event.elapsedMs / 1000).toFixed(2)} s
            {event.peakJobCommitBytes !== undefined && <> · Peak worker commit {(event.peakJobCommitBytes / 1048576).toFixed(1)} MiB</>}
          </li>)}
        </ul>}
      </>}
    </details>
  </section>;
}
