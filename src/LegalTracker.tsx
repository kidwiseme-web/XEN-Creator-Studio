import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

type Acceptance = { id: string; document: string; policyVersion: string; appVersion: string; acceptedAt: number; note: string };
type PrivacyRequest = { id: string; kind: string; status: string; note: string; createdAt: number; updatedAt: number };
type LegalStatus = {
  policyVersion: string; appVersion: string; lawyerReviewed: boolean; notice: string;
  storagePath: string; acceptances: Acceptance[]; requests: PrivacyRequest[]; checklist: Record<string, boolean>;
};

type ChecklistItem = { id: string; title: string; detail: string };
type ChecklistGroup = { id: string; title: string; lead: string; items: ChecklistItem[] };

const CHECKLIST: ChecklistGroup[] = [
  {
    id: "assumptions", title: "Jurisdiction assumptions to confirm", lead: "These are working assumptions in the drafts, not legal conclusions. Counsel must confirm or replace each one.",
    items: [
      { id: "assume-us-base", title: "Operator base and governing law", detail: "Assume the publisher operates from the United States. The Terms choose the state where the operator has its principal place of business, but no state, entity name or address is filled in yet. Confirm the forum and whether mandatory consumer law in a user's country overrides it." },
      { id: "assume-free", title: "App remains free", detail: "Assume no purchase price, subscription or paid tier. The Refund Policy says there is nothing to refund. If a paid service or donation changes the flow, counsel must rewrite the payment, tax and refund sections." },
      { id: "assume-local-account", title: "Local-first account and data", detail: "Assume the default build keeps a device account and all media locally. Hosted Supabase identity is used only when configured. Confirm the actual deployed processors, regions and retention." },
      { id: "assume-markets", title: "Target markets and age limits", detail: "Assume US distribution first, with EEA, UK, Canada and Australia considered. The drafts use 13+ generally and 16+ where required in the EEA/UK. Confirm children's-data, parental-consent and age-gate duties for each market." },
      { id: "assume-assets", title: "Bundled media ownership", detail: "Assume all bundled images, sounds and videos are original XEN procedural assets, and third-party executables remain under their own licenses. Confirm rights, attribution and trademark or publicity review before any third-party media is added." },
      { id: "assume-no-sale", title: "No sale of personal data", detail: "Assume the app has no advertising identifiers, analytics SDKs or data sales. Confirm update checks, crash reports and any future telemetry do not change this." },
    ],
  },
  {
    id: "questions", title: "Open questions for counsel", lead: "Answer these before publishing or selling the app. Each answer may change more than one policy page.",
    items: [
      { id: "q-entity", title: "Who is the legal entity and how are they reached?", detail: "Legal name, registered address, support email, privacy contact, EU/UK representative if needed, and a private security-reporting channel." },
      { id: "q-law", title: "Which law, forum and dispute process apply?", detail: "Decide governing law, venue, whether arbitration is used at all, any opt-out, small-claims carve-out, and class-action wording." },
      { id: "q-processors", title: "Which third parties process data?", detail: "List every identity, hosting, update, download or AI provider. Confirm contracts, data locations, sub-processors and transfer safeguards such as standard contractual clauses." },
      { id: "q-data-map", title: "What data actually leaves the device?", detail: "Confirm each network feature: link analysis, downloads, Ollama local calls, cloud AI providers, MCP connectors, update checks and GitHub issues. Map purpose, retention and deletion." },
      { id: "q-age", title: "Minimum age and children's data", detail: "Decide minimum age, parental consent, age assurance and how a child account or request is detected and deleted." },
      { id: "q-rights", title: "Privacy rights process and deadlines", detail: "Define intake, identity verification, permitted request types, response deadlines by jurisdiction, appeals and regulator notice. The drafts say 30 days, which may not match every law." },
      { id: "q-assets", title: "Media asset license and attribution", detail: "Approve the XEN Original Asset License wording, any attribution, model or property releases, and rules for user-generated templates." },
      { id: "q-liability", title: "Warranty, liability and indemnity", detail: "Check disclaimers, liability cap (drafts use USD 100), indemnity, and consumer rights that cannot be limited in each market." },
      { id: "q-takedown", title: "Copyright and abuse reporting", detail: "Add a DMCA or other takedown contact and agent if required, plus abuse-report handling and law-enforcement request process." },
    ],
  },
  {
    id: "confirm", title: "Places in the policy pages that need confirmation", lead: "These sections exist as drafts. Mark each one only after counsel confirms the wording.",
    items: [
      { id: "c-processors", title: "Privacy Policy §4 Sharing and processors", detail: "Confirm the processor names, roles, contract terms and whether any data is sold or shared for advertising (drafts say no)." },
      { id: "c-retention", title: "Privacy Policy §5 Retention", detail: "Replace open-ended wording with concrete retention periods for account, backup, audit and support records." },
      { id: "c-security", title: "Privacy Policy §6 Security", detail: "Confirm the security description matches the build, including local DPAPI-protected credentials and transport security." },
      { id: "c-rights", title: "Privacy Policy §7 Rights and choices", detail: "Confirm access, correction, deletion, portability, restriction, objection and appeal rights by jurisdiction, plus the CPRA notice at collection." },
      { id: "c-children", title: "Privacy Policy §8 Children", detail: "Confirm the age threshold and deletion process in each market." },
      { id: "c-transfers", title: "Privacy Policy §9 International transfers", detail: "Confirm whether account services are hosted outside the user's country and which transfer mechanism applies." },
      { id: "c-cookies", title: "Cookie Policy §1 and §4", detail: "Confirm the list of local storage keys used in the app and GitHub's own cookies on the project and release pages." },
      { id: "c-terms-law", title: "Terms of Service §10 Dispute resolution and governing law", detail: "Confirm the state, venue, arbitration position, opt-out and consumer forum rules." },
      { id: "c-acceptable", title: "Acceptable Use Policy §2 and §4", detail: "Confirm platform-rule language, anti-circumvention wording and enforcement steps." },
      { id: "c-refund", title: "Refund and Free Software Policy", detail: "Confirm no-payment and donation language, and the rules if a paid tier is added later." },
      { id: "c-contact", title: "Contact and Support", detail: "Confirm the public issue tracker is the right channel and add a private channel for security and privacy requests if required." },
      { id: "c-asset-license", title: "Media asset license and manifest", detail: "Confirm the XEN Original Asset License, the bundled asset list and the absence of third-party media files." },
    ],
  },
];

const DOCS = [
  ["all", "All policies together"], ["terms", "Terms of Service"], ["privacy", "Privacy Policy"], ["cookies", "Cookie Policy"],
  ["acceptable", "Acceptable Use Policy"], ["refund", "Refund and Free Software Policy"],
] as const;
const REQUEST_KINDS = [
  ["access", "Access my data"], ["deletion", "Delete my data"], ["correction", "Correct my data"],
  ["portability", "Export my data"], ["objection", "Object to processing"], ["other", "Other privacy question"],
] as const;
const REQUEST_STATUSES = [["open", "Open"], ["in_progress", "In progress"], ["completed", "Completed"], ["declined", "Declined"]] as const;

function formatDate(ms: number) {
  return new Date(ms).toLocaleString();
}

export function LegalTracker() {
  const [status, setStatus] = useState<LegalStatus | null>(null);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [acceptDoc, setAcceptDoc] = useState<string>("all");
  const [acceptNote, setAcceptNote] = useState("");
  const [requestKind, setRequestKind] = useState("access");
  const [requestNote, setRequestNote] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let live = true;
    void invoke<LegalStatus>("legal_status").then(value => { if (live) setStatus(value); })
      .catch(reason => { if (live) setError(String(reason)); });
    return () => { live = false; };
  }, []);

  async function run(action: () => Promise<LegalStatus>, message: string) {
    if (busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const next = await action();
      setStatus(next);
      setNotice(message);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setBusy(false);
    }
  }

  async function toggleItem(id: string, checked: boolean) {
    await run(() => invoke<LegalStatus>("legal_checklist_toggle", { itemId: id, checked }), checked ? "Checklist item marked reviewed." : "Checklist item cleared.");
  }

  async function acceptPolicy() {
    await run(() => invoke<LegalStatus>("legal_accept", { document: acceptDoc, note: acceptNote }), "Policy acceptance recorded on this device.");
    setAcceptNote("");
  }

  async function createRequest() {
    await run(() => invoke<LegalStatus>("legal_privacy_request_create", { kind: requestKind, note: requestNote }), "Privacy request added to your local tracker.");
    setRequestNote("");
  }

  async function updateRequest(id: string, next: string) {
    await run(() => invoke<LegalStatus>("legal_privacy_request_update", { id, statusValue: next }), "Privacy request status updated.");
  }

  async function deleteRequest(id: string) {
    await run(() => invoke<LegalStatus>("legal_privacy_request_delete", { id }), "Privacy request removed from this device.");
  }

  if (!status) return <p role="status">Loading the legal checklist…</p>;

  const checkedCount = CHECKLIST.flatMap(group => group.items).filter(item => status.checklist[item.id]).length;
  const totalItems = CHECKLIST.flatMap(group => group.items).length;

  return <div className="legal-tracker">
    <p className="legal-note" role="note"><strong>Not lawyer-reviewed.</strong> {status.notice} Policy draft version {status.policyVersion}. This tracker is a working aid stored only on this computer at <code>{status.storagePath}</code>.</p>
    {error && <p className="message error" role="alert">{error}</p>}
    {notice && <p className="message notice" role="status">{notice}</p>}

    <section className="panel legal-tracker-section" aria-labelledby="legal-checklist-heading">
      <h3 id="legal-checklist-heading">Attorney review checklist</h3>
      <p className="muted">{checkedCount} of {totalItems} items marked reviewed. These marks are local work notes, not a legal opinion or approval.</p>
      {CHECKLIST.map(group => <div key={group.id} className="legal-checklist-group">
        <h4>{group.title}</h4>
        <p className="muted">{group.lead}</p>
        <ul className="legal-checklist">
          {group.items.map(item => <li key={item.id} className={status.checklist[item.id] ? "legal-check done" : "legal-check"}>
            <label>
              <input type="checkbox" checked={Boolean(status.checklist[item.id])} disabled={busy}
                onChange={event => void toggleItem(item.id, event.target.checked)} />
              <span><strong>{item.title}</strong><small>{item.detail}</small></span>
            </label>
          </li>)}
        </ul>
      </div>)}
    </section>

    <section className="panel legal-tracker-section" aria-labelledby="legal-acceptance-heading">
      <h3 id="legal-acceptance-heading">Policy acceptance tracking</h3>
      <p className="muted">Record when you or a reviewer accept the current draft on this device. Each record stores the document, policy version, app version and local time. No extra identity data is collected.</p>
      <div className="legal-form-row">
        <label>Document
          <select value={acceptDoc} disabled={busy} onChange={event => setAcceptDoc(event.target.value)}>
            {DOCS.map(([value, label]) => <option key={value} value={value}>{label}</option>)}
          </select>
        </label>
        <label className="legal-grow">Note (optional)
          <input type="text" value={acceptNote} maxLength={400} disabled={busy} placeholder="For example: read before publishing 0.2.0"
            onChange={event => setAcceptNote(event.target.value)} />
        </label>
        <button type="button" className="primary" disabled={busy} onClick={() => void acceptPolicy()}>Record acceptance</button>
      </div>
      {status.acceptances.length === 0
        ? <p className="muted">No policy acceptance recorded yet.</p>
        : <ul className="legal-record-list">
          {status.acceptances.slice().reverse().map(item => <li key={item.id}>
            <span><strong>{DOCS.find(doc => doc[0] === item.document)?.[1] ?? item.document}</strong> · policy {item.policyVersion} · app {item.appVersion}</span>
            <small>{formatDate(item.acceptedAt)}{item.note ? " · " + item.note : ""}</small>
          </li>)}
        </ul>}
      {status.acceptances.length > 0 && <button type="button" className="secondary danger-button" disabled={busy}
        onClick={() => void run(() => invoke<LegalStatus>("legal_acceptance_clear"), "All local acceptance records were cleared.")}>Clear acceptance records</button>}
    </section>

    <section className="panel legal-tracker-section" aria-labelledby="legal-requests-heading">
      <h3 id="legal-requests-heading">Privacy request tracker</h3>
      <p className="muted">Track privacy requests you send or receive while the app is a draft. This local list does not send anything to a server. If you send a request through the public issue tracker, do not include passwords, cookies files, identity documents or private video links.</p>
      <div className="legal-form-row">
        <label>Request type
          <select value={requestKind} disabled={busy} onChange={event => setRequestKind(event.target.value)}>
            {REQUEST_KINDS.map(([value, label]) => <option key={value} value={value}>{label}</option>)}
          </select>
        </label>
        <label className="legal-grow">Details (optional)
          <input type="text" value={requestNote} maxLength={1000} disabled={busy} placeholder="For example: local device account on this PC"
            onChange={event => setRequestNote(event.target.value)} />
        </label>
        <button type="button" className="primary" disabled={busy} onClick={() => void createRequest()}>Add request</button>
      </div>
      {status.requests.length === 0
        ? <p className="muted">No privacy requests tracked yet.</p>
        : <ul className="legal-request-list">
          {status.requests.map(item => <li key={item.id}>
            <div>
              <strong>{REQUEST_KINDS.find(kind => kind[0] === item.kind)?.[1] ?? item.kind}</strong>
              <small>Created {formatDate(item.createdAt)} · Updated {formatDate(item.updatedAt)}</small>
              {item.note && <p>{item.note}</p>}
            </div>
            <div className="legal-request-actions">
              <select aria-label="Request status" value={item.status} disabled={busy} onChange={event => void updateRequest(item.id, event.target.value)}>
                {REQUEST_STATUSES.map(([value, label]) => <option key={value} value={value}>{label}</option>)}
              </select>
              <button type="button" className="secondary danger-button" disabled={busy} onClick={() => void deleteRequest(item.id)}>Delete</button>
            </div>
          </li>)}
        </ul>}
    </section>
  </div>;
}
