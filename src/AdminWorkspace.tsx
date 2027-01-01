import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, type FormEvent } from "react";

type Controls = {
  assistantEnabled: boolean;
  allowDownloads: boolean;
  allowExports: boolean;
  allowBrowserOpen: boolean;
  allowRemoteAi: boolean;
  allowConnectors: boolean;
};
type AuditEntry = { at: number; actor: string; action: string; detail: string };
type Stats = {
  signedInEmail: string | null;
  adminCount: number;
  downloads: number;
  queue: number;
  historyEntries: number;
  identityMode: string;
  localDataFolder: string;
  appVersion: string;
  platform: string;
};
type Snapshot = {
  email: string;
  admins: string[];
  controls: Controls;
  audit: AuditEntry[];
  stats: Stats;
};
type AdminAction =
  | { kind: "addAdmin"; email: string }
  | { kind: "removeAdmin"; email: string }
  | { kind: "setControl"; control: keyof Controls; value: boolean }
  | { kind: "clearAudit" }
  | { kind: "openDataFolder" };

type Tab = "overview" | "admins" | "controls" | "audit";

const controlRows: { key: keyof Controls; label: string; detail: string }[] = [
  { key: "assistantEnabled", label: "Enable XEN Assistant", detail: "Show the Assistant workspace and accept chat requests." },
  { key: "allowDownloads", label: "Allow assistant downloads", detail: "Let the assistant download media from links the user gives it." },
  { key: "allowExports", label: "Allow assistant exports", detail: "Let the assistant split videos and render Shorts or Reels." },
  { key: "allowBrowserOpen", label: "Allow opening browser pages", detail: "Let the assistant open supported platform upload pages in the browser." },
  { key: "allowRemoteAi", label: "Allow remote AI endpoint", detail: "Allow the assistant to send prompts to the user's configured AI endpoint." },
  { key: "allowConnectors", label: "Allow connectors and MCP tools", detail: "Allow adding and calling MCP connectors." },
];

export function AdminWorkspace({ visible }: { visible: boolean }) {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [tab, setTab] = useState<Tab>("overview");
  const [newAdmin, setNewAdmin] = useState("");
  const [notice, setNotice] = useState("");
  const [confirmClear, setConfirmClear] = useState(false);

  async function load() {
    try {
      const next = await invoke<Snapshot>("admin_snapshot");
      setSnapshot(next);
      setError("");
    } catch (reason) {
      setSnapshot(null);
      setError(String(reason));
    }
  }

  useEffect(() => {
    if (!visible) return;
    let live = true;
    const refresh = () => {
      void invoke<Snapshot>("admin_snapshot")
        .then(next => { if (live) { setSnapshot(next); setError(""); } })
        .catch((reason: unknown) => { if (live) { setSnapshot(null); setError(String(reason)); } });
    };
    refresh();
    window.addEventListener("xen-identity", refresh);
    return () => { live = false; window.removeEventListener("xen-identity", refresh); };
  }, [visible]);

  async function act(action: AdminAction, message: string) {
    if (busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const next = await invoke<Snapshot>("admin_action", { action });
      setSnapshot(next);
      setNotice(message);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  function addAdmin(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const email = newAdmin.trim();
    if (!email) return;
    void act({ kind: "addAdmin", email }, "Admin added: " + email).then(() => setNewAdmin(""));
  }

  return <section className="shell-page admin-page" aria-labelledby="admin-heading" hidden={!visible}>
    <h1 id="admin-heading" tabIndex={-1}>Admin console</h1>
    {!snapshot && !error && <p>Checking admin access…</p>}
    {error && <div className="panel shell-info"><p role="alert" className="message error">{error}</p>
      {!snapshot && <p>Only signed-in accounts on the admin list can open this console. Sign in from Home → Account and data with an admin email.</p>}
    </div>}
    {snapshot && <>
      <p className="muted">Signed in as <strong>{snapshot.email}</strong>. Admin actions are recorded in the audit log.</p>
      <div className="studio-actions admin-tabs" role="tablist" aria-label="Admin tabs">
        {(["overview", "admins", "controls", "audit"] as Tab[]).map(item => <button key={item} type="button"
          role="tab" aria-selected={tab === item} aria-pressed={tab === item} className="secondary" onClick={() => setTab(item)}>
          {item === "overview" ? "Overview" : item === "admins" ? "Admins" : item === "controls" ? "Feature controls" : "Audit log"}
        </button>)}
      </div>
      {notice && <p role="status" className="admin-notice">{notice}</p>}

      {tab === "overview" && <div className="admin-grid">
        <div className="panel admin-card"><h2>Users and access</h2>
          <p><strong>{snapshot.stats.adminCount}</strong> admin email(s)</p>
          <p>Signed-in account: {snapshot.stats.signedInEmail ?? "None"}</p>
          <p>Account mode: {snapshot.stats.identityMode}</p>
        </div>
        <div className="panel admin-card"><h2>Download history</h2>
          <p><strong>{snapshot.stats.downloads}</strong> completed item(s)</p>
          <p><strong>{snapshot.stats.queue}</strong> queued item(s)</p>
        </div>
        <div className="panel admin-card"><h2>Application</h2>
          <p>Version <strong>{snapshot.stats.appVersion}</strong> · {snapshot.stats.platform}</p>
          <p className="admin-path">{snapshot.stats.localDataFolder}</p>
          <button type="button" className="secondary" disabled={busy} onClick={() => void act({ kind: "openDataFolder" }, "Opened the local app data folder.")}>Open app data folder</button>
        </div>
        <div className="panel admin-card"><h2>Assistant status</h2>
          <p><strong>{snapshot.controls.assistantEnabled ? "Enabled" : "Disabled"}</strong></p>
          <p>{controlRows.filter(row => snapshot.controls[row.key]).length} of {controlRows.length} assistant permissions are on.</p>
        </div>
      </div>}

      {tab === "admins" && <div className="panel admin-panel">
        <h2>Admin accounts</h2>
        <p>Only these emails can open the Admin console. The signed-in account email is checked by the native app on every admin command.</p>
        <ul className="admin-list">
          {snapshot.admins.map(email => <li key={email}>
            <span>{email}{email === snapshot.email ? " (you)" : ""}</span>
            {email !== snapshot.email && <button type="button" className="secondary" disabled={busy}
              onClick={() => void act({ kind: "removeAdmin", email }, "Removed admin " + email)}>Remove</button>}
          </li>)}
        </ul>
        <form className="admin-form" onSubmit={addAdmin}>
          <label>Add an admin email
            <input type="email" value={newAdmin} maxLength={254} required placeholder="name@example.com"
              onChange={event => setNewAdmin(event.target.value)} />
          </label>
          <button type="submit" className="primary" disabled={busy || !newAdmin.trim()}>Add admin</button>
        </form>
      </div>}

      {tab === "controls" && <div className="panel admin-panel">
        <h2>Feature controls</h2>
        <p>These switches control the assistant and connected tools for everyone on this computer. Changes save immediately.</p>
        <div className="admin-controls">
          {controlRows.map(row => <label key={row.key} className="admin-control">
            <input type="checkbox" checked={snapshot.controls[row.key]} disabled={busy}
              onChange={event => void act({ kind: "setControl", control: row.key, value: event.target.checked }, row.label + " turned " + (event.target.checked ? "on" : "off") + ".")} />
            <span><strong>{row.label}</strong><small>{row.detail}</small></span>
          </label>)}
        </div>
      </div>}

      {tab === "audit" && <div className="panel admin-panel">
        <h2>Audit log</h2>
        <p>Newest admin and assistant tool actions on this computer. Latest 100 entries are shown.</p>
        {snapshot.audit.length === 0 && <p>No admin or assistant actions recorded yet.</p>}
        {snapshot.audit.length > 0 && <div className="admin-audit">
          {snapshot.audit.map((entry, index) => <div key={entry.at + "-" + index} className="admin-audit-row">
            <time>{new Date(entry.at).toLocaleString()}</time>
            <strong>{entry.action}</strong>
            <span>{entry.actor}</span>
            <span>{entry.detail}</span>
          </div>)}
        </div>}
        <div className="studio-actions">
          {!confirmClear ? <button type="button" className="secondary danger-button" disabled={busy || snapshot.audit.length === 0}
            onClick={() => setConfirmClear(true)}>Clear audit log</button> :
            <><button type="button" className="secondary danger-button" disabled={busy}
              onClick={() => { setConfirmClear(false); void act({ kind: "clearAudit" }, "Audit log cleared."); }}>Confirm clear audit log</button>
            <button type="button" className="secondary" onClick={() => setConfirmClear(false)}>Cancel</button></>}
        </div>
      </div>}
    </>}
  </section>;
}
