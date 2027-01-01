import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type FormEvent } from "react";

type AccountView = {
  configured: boolean;
  device?: boolean;
  state: "local" | "signedOut" | "expired" | "mfaRequired" | "signedIn";
  canResume: boolean;
  email: string | null;
  displayName: string | null;
  mfaEnabled: boolean;
  mfaPending: boolean;
  setupKey: string | null;
  recoveryCode?: string | null;
  notice: string | null;
  expiresInSeconds: number | null;
};

type Action =
  | { kind: "register" | "signIn"; email: string; password: string; remember?: boolean }
  | { kind: "confirmEmail"; email: string; code: string }
  | { kind: "resend" | "requestReset"; email: string }
  | { kind: "resetPassword"; email: string; code: string; password: string }
  | { kind: "saveProfile"; displayName: string }
  | { kind: "verifyMfa"; code: string }
  | { kind: "deleteAccount"; password: string }
  | { kind: "changePassword"; currentPassword: string; newPassword: string }
  | { kind: "resume" | "signOut" | "signOutOtherDevices" | "loadProfile" | "beginMfa" | "cancelMfaEnrollment" };

type Flow = "signIn" | "register" | "confirmEmail" | "requestReset" | "resetPassword";
const flows: Record<Flow, string> = {
  signIn: "Sign in",
  register: "Create account",
  confirmEmail: "Verify email",
  requestReset: "Request password reset",
  resetPassword: "Set a new password",
};

function field(form: FormData, name: string) {
  const value = form.get(name);
  return typeof value === "string" ? value : "";
}

export function AccountSettings() {
  const [view, setView] = useState<AccountView>();
  const [flow, setFlow] = useState<Flow>("signIn");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [recoveryCode, setRecoveryCode] = useState("");
  const [visiblePassword, showPassword] = useState(false);
  const [confirmOthers, setConfirmOthers] = useState(false);
  const [deletePassword, setDeletePassword] = useState("");
  const [deleteConfirm, setDeleteConfirm] = useState(false);
  const [dataConfirm, setDataConfirm] = useState(false);
  const [dataBusy, setDataBusy] = useState(false);
  const [dataMessage, setDataMessage] = useState("");
  const [adminStatus, setAdminStatus] = useState<{ signedIn: boolean; email: string | null; isAdmin: boolean } | null>(null);
  const [adminResetPassword, setAdminResetPassword] = useState("");
  const [adminResetConfirm, setAdminResetConfirm] = useState(false);
  const [adminResetBusy, setAdminResetBusy] = useState(false);
  const [adminResetError, setAdminResetError] = useState("");
  const [adminResetMessage, setAdminResetMessage] = useState("");
  const pending = useRef(false);

  useEffect(() => {
    let live = true;
    void invoke<AccountView>("identity_snapshot")
      .then(next => { if (live) setView(next); })
      .catch(reason => { if (live) setError(String(reason)); });
    return () => { live = false; };
  }, []);

  useEffect(() => {
    if (!view || view.state !== "signedIn" || view.device !== true) {
      setAdminStatus(null);
      return;
    }
    let live = true;
    const refresh = () => {
      void invoke<{ signedIn: boolean; email: string | null; isAdmin: boolean }>("admin_status")
        .then(next => { if (live) setAdminStatus(next); })
        .catch(() => { if (live) setAdminStatus(null); });
    };
    refresh();
    window.addEventListener("xen-identity", refresh);
    return () => {
      live = false;
      window.removeEventListener("xen-identity", refresh);
    };
  }, [view?.state, view?.device, view?.email]);

  useEffect(() => {
    if (!view?.expiresInSeconds || view.state === "expired") return;
    const timer = window.setTimeout(() => {
      void invoke<AccountView>("identity_snapshot").then(setView).catch(() => {});
    }, view.expiresInSeconds * 1000);
    return () => window.clearTimeout(timer);
  }, [view]);

  async function run(action: Action) {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setError("");
    setDataMessage("");
    try {
      const next = await invoke<AccountView>("identity_action", { action });
      setView(next);
      window.dispatchEvent(new Event("xen-identity"));
      setRecoveryCode(next.recoveryCode ?? "");
      if (action.kind === "register") setFlow(next.device ? "signIn" : "confirmEmail");
      if (action.kind === "requestReset") setFlow("resetPassword");
      if (action.kind === "confirmEmail" || action.kind === "resetPassword" || action.kind === "signOut" || action.kind === "deleteAccount") {
        setFlow("signIn");
      }
      if (action.kind === "signIn" || action.kind === "resume") setFlow("signIn");
      if (action.kind === "deleteAccount") {
        setDeletePassword("");
        setDeleteConfirm(false);
      }
    } catch (reason) {
      setError(String(reason));
      try {
        const next = await invoke<AccountView>("identity_snapshot");
        setView(previous => next.mfaPending ? { ...next, setupKey: previous?.setupKey ?? null } : next);
      } catch {
        // Keep the error from the original action.
      }
    } finally {
      pending.current = false;
      setBusy(false);
    }
  }

  async function resetAdminAccess(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (adminResetBusy || !adminResetConfirm || !adminResetPassword) return;
    setAdminResetBusy(true);
    setAdminResetError("");
    setAdminResetMessage("");
    try {
      const next = await invoke<{ email: string }>("admin_reset_access", { password: adminResetPassword });
      setAdminResetPassword("");
      setAdminResetConfirm(false);
      setAdminResetMessage("Admin access reset. " + next.email + " can open the Admin console.");
      setAdminStatus({ signedIn: true, email: next.email, isAdmin: true });
      window.dispatchEvent(new Event("xen-identity"));
    } catch (reason) {
      setAdminResetError(String(reason));
    } finally {
      setAdminResetBusy(false);
    }
  }

  async function deleteLocalData() {
    if (!dataConfirm || dataBusy) return;
    setDataBusy(true);
    setError("");
    setDataMessage("Deleting local app data…");
    try {
      try { localStorage.clear(); } catch { /* Storage may already be unavailable. */ }
      const removed = await invoke<string[]>("privacy_delete_local_data");
      setDataMessage("Local app data deleted (" + removed.length + " items). The app will reload now.");
      window.setTimeout(() => window.location.reload(), 800);
    } catch (reason) {
      setError(String(reason));
      setDataMessage("");
      setDataBusy(false);
    }
  }

  function select(next: Flow) {
    setFlow(next);
    setError("");
    setRecoveryCode("");
    showPassword(false);
  }

  function submit(event: FormEvent<HTMLFormElement>, resend = false) {
    event.preventDefault();
    const form = event.currentTarget;
    const fields = new FormData(form);
    const email = field(fields, "email");
    const password = field(fields, "password");
    const code = field(fields, "code");
    const changingPassword = flow === "register" || flow === "resetPassword";
    if (changingPassword && (Array.from(password).length < 15 || new TextEncoder().encode(password).length > 72)) {
      setError("Use at least 15 characters and no more than 72 UTF-8 bytes.");
      return;
    }
    if (changingPassword && password !== field(fields, "confirmation")) {
      setError("The passwords must match.");
      return;
    }
    if (form.elements.namedItem("password") instanceof HTMLInputElement) {
      (form.elements.namedItem("password") as HTMLInputElement).value = "";
    }
    if (form.elements.namedItem("confirmation") instanceof HTMLInputElement) {
      (form.elements.namedItem("confirmation") as HTMLInputElement).value = "";
    }
    if (form.elements.namedItem("code") instanceof HTMLInputElement) {
      (form.elements.namedItem("code") as HTMLInputElement).value = "";
    }
    showPassword(false);
    if (resend) return void run({ kind: "resend", email });
    switch (flow) {
      case "signIn": return void run({ kind: "signIn", email, password, remember: fields.has("remember") });
      case "register": return void run({ kind: "register", email, password });
      case "confirmEmail": return void run({ kind: "confirmEmail", email, code });
      case "requestReset": return void run({ kind: "requestReset", email });
      case "resetPassword": return void run({ kind: "resetPassword", email, password, code });
    }
  }

  const device = view?.device === true;
  const flowList = device ? (["signIn", "register", "resetPassword"] as Flow[]) : (Object.keys(flows) as Flow[]);
  const activeFlow = device && (flow === "confirmEmail" || flow === "requestReset") ? "signIn" : flow;
  const needsNewPassword = activeFlow === "register" || activeFlow === "resetPassword";
  const needsPassword = activeFlow === "signIn" || needsNewPassword;
  const needsCode = activeFlow === "confirmEmail" || activeFlow === "resetPassword";
  const signedIn = view?.state === "signedIn";
  const showMfa = view?.state === "mfaRequired" || signedIn && !!view.mfaPending;
  const accountAvailable = view?.configured === true || device;

  return <section className="panel shell-info" aria-labelledby="account-settings-heading">
    <h2 id="account-settings-heading" tabIndex={-1}>XEN account</h2>
    <p>{device
      ? "Device account: sign in, create an account, reset your password, sign out or delete your account. This account is stored only on this computer."
      : "Your projects and local tools are available without signing in. Connected services require separate permission."}</p>
    <p role="status">{busy ? "Working on your account request…" : view?.notice}</p>
    {recoveryCode && <div className="account-recovery" role="status">
      <strong>Save your recovery code: <code>{recoveryCode}</code></strong>
      <p>This code is shown only once. Keep it safe. Use it with your email to set a new password if you forget it.</p>
    </div>}
    {error && <p className="message error" role="alert">{error}</p>}
    {!view && !error && <p>Checking account availability…</p>}
    {view?.state === "local" && <p>Local mode. Account actions require a configured XEN development provider or a device account.</p>}
    {accountAvailable && (view?.state === "signedOut" || view?.state === "expired") && <>
      {view?.canResume && <div className="studio-actions">
        <button type="button" className="secondary" disabled={busy} onClick={() => void run({ kind: "resume" })}>Resume saved session</button>
        <button type="button" className="secondary" disabled={busy} onClick={() => void run({ kind: "signOut" })}>Clear saved credentials</button>
      </div>}
      {view?.state === "expired" ? <p>This session has expired. Resume it or clear its credentials.</p> : <>
        <div className="studio-actions" role="group" aria-label="Account actions">
          {flowList.map(option => <button key={option} type="button" className="secondary"
            aria-pressed={activeFlow === option} disabled={busy} onClick={() => select(option)}>{flows[option]}</button>)}
        </div>
        <form key={activeFlow} className="account-form" onSubmit={event => submit(event,
          (event.nativeEvent as SubmitEvent).submitter?.getAttribute("value") === "resend")}>
          <fieldset disabled={busy}>
            <legend>{flows[activeFlow]}</legend>
            <label>Email<input name="email" type="email" autoComplete={activeFlow === "signIn" ? "username" : "email"} maxLength={254} required /></label>
            {device && activeFlow === "register" && <p className="muted">This account stays on this PC. No email is sent. XEN shows a recovery code after you create the account; save it for password reset.</p>}
            {device && activeFlow === "resetPassword" && <p className="muted">Enter the recovery code you saved when you created the account or last reset your password. A new recovery code is shown after the reset.</p>}
            {needsCode && <>
              <label>{device ? "Recovery code" : "Email link or code"}
                <input name="code" autoComplete="one-time-code" spellCheck={false}
                  maxLength={device ? 64 : 4096} placeholder={device ? "XXXX-XXXX-XXXX" : undefined}
                  aria-describedby="account-email-verification-help" required /></label>
              {!device && <p id="account-email-verification-help">Copy the link from the email into this field without opening it, or enter the six-digit code.</p>}
            </>}
            {needsPassword && <>
              <label>{needsNewPassword ? "New password" : "Password"}
                <input name="password" type={visiblePassword ? "text" : "password"}
                  autoComplete={needsNewPassword ? "new-password" : "current-password"}
                  minLength={needsNewPassword ? 15 : undefined} maxLength={1024} aria-describedby={needsNewPassword ? "account-password-rules" : undefined} required />
              </label>
              {needsNewPassword && <p id="account-password-rules">Use at least 15 characters and no more than 72 UTF-8 bytes.</p>}
              {needsNewPassword && <label>Confirm password<input name="confirmation" type={visiblePassword ? "text" : "password"}
                autoComplete="new-password" minLength={15} maxLength={1024} required /></label>}
              <button type="button" className="secondary" aria-pressed={visiblePassword} onClick={() => showPassword(value => !value)}>Show password</button>
            </>}
            {activeFlow === "signIn" && <label className="settings-checkbox"><input type="checkbox" name="remember" /> {device ? "Stay signed in on this computer" : "Remember this session in this profile"}</label>}
            <div className="studio-actions">
              <button type="submit" className="primary">{flows[activeFlow]}</button>
              {activeFlow === "confirmEmail" && <button type="submit" className="secondary" value="resend" formNoValidate>Resend email code</button>}
            </div>
          </fieldset>
        </form>
      </>}
    </>}
    {showMfa && <form className="account-form" onSubmit={event => {
      event.preventDefault();
      const form = event.currentTarget;
      const code = field(new FormData(form), "code");
      form.reset();
      void run({ kind: "verifyMfa", code });
    }}>
      <fieldset disabled={busy}>
        <legend>Authenticator verification</legend>
        {view?.setupKey && <p>Setup key <code>{view.setupKey}</code></p>}
        {view?.mfaPending && !view.setupKey && <p>Cancel setup to request a fresh key if you no longer have it.</p>}
        <label>Authenticator code<input name="code" inputMode="numeric" autoComplete="one-time-code" pattern="[0-9]{6}" maxLength={6} required /></label>
        <div className="studio-actions">
          <button type="submit" className="primary">Verify authenticator code</button>
          {view?.mfaPending && <button type="button" className="secondary" onClick={() => void run({ kind: "cancelMfaEnrollment" })}>Cancel authenticator setup</button>}
        </div>
      </fieldset>
    </form>}
    {signedIn && <>
      <p>Authenticated as {view?.email}{device ? " · Device account" : ""}</p>
      <form className="account-form" onSubmit={event => {
        event.preventDefault();
        void run({ kind: "saveProfile", displayName: field(new FormData(event.currentTarget), "displayName") });
      }}>
        <fieldset disabled={busy}>
          <legend>Account profile</legend>
          <label>Display name<input key={view?.displayName} name="displayName" autoComplete="nickname"
            defaultValue={view?.displayName ?? ""} maxLength={80} /></label>
          <div className="studio-actions">
            <button type="submit" className="primary">Save profile</button>
            <button type="button" className="secondary" onClick={() => void run({ kind: "loadProfile" })}>Load saved profile</button>
          </div>
        </fieldset>
      </form>
      <form className="account-form" onSubmit={event => {
        event.preventDefault();
        const form = event.currentTarget;
        const data = new FormData(form);
        const currentPassword = field(data, "currentPassword");
        const newPassword = field(data, "newPassword");
        const confirm = field(data, "confirmPassword");
        if (newPassword !== confirm) {
          setError("The new password and confirmation do not match.");
          return;
        }
        form.reset();
        void run({ kind: "changePassword", currentPassword, newPassword });
      }}>
        <fieldset disabled={busy}>
          <legend>Change password</legend>
          <label>Current password<input name="currentPassword" type="password" autoComplete="current-password" maxLength={1024} required /></label>
          <label>New password<input name="newPassword" type="password" autoComplete="new-password" minLength={15} maxLength={1024} required /></label>
          <label>Confirm new password<input name="confirmPassword" type="password" autoComplete="new-password" minLength={15} maxLength={1024} required /></label>
          <p className="muted">Use at least 15 characters and no more than 72 UTF-8 bytes.</p>
          <button type="submit" className="primary">Change password</button>
        </fieldset>
      </form>
      {!device && <div className="studio-actions">
        {view?.mfaEnabled ? <p>Authenticator enabled.</p> : !view?.mfaPending &&
          <button type="button" className="secondary" disabled={busy} onClick={() => void run({ kind: "beginMfa" })}>Set up an authenticator</button>}
        <button type="button" className="secondary" disabled={busy} onClick={() => setConfirmOthers(value => !value)}
          aria-expanded={confirmOthers}>Manage other sessions</button>
        {confirmOthers && <button type="button" className="secondary" disabled={busy}
          onClick={() => { setConfirmOthers(false); void run({ kind: "signOutOtherDevices" }); }}>Confirm sign out on other devices</button>}
      </div>}
    </>}
    {signedIn && device && <div className="account-admin" aria-labelledby="account-admin-heading">
      <h3 id="account-admin-heading">Admin access on this PC</h3>
      <p>Admin console access: <strong>{adminStatus ? (adminStatus.isAdmin ? "On" : "Off") : "Checking…"}</strong></p>
      <p>If the admin list is lost or changed, reset it with your device account password. This restores the two owner admin emails and adds your current email. It keeps this device account, its password, recovery code, profile and local data.</p>
      <form className="account-form" onSubmit={resetAdminAccess}>
        <fieldset disabled={busy || adminResetBusy}>
          <label>Current device account password<input type="password" autoComplete="current-password" value={adminResetPassword}
            maxLength={1024} required onChange={event => setAdminResetPassword(event.target.value)} /></label>
          <label className="settings-checkbox"><input type="checkbox" checked={adminResetConfirm}
            onChange={event => setAdminResetConfirm(event.target.checked)} /> I understand this restores the owner admin emails</label>
          <button type="submit" className="secondary" disabled={!adminResetConfirm || !adminResetPassword}>Reset admin access</button>
        </fieldset>
      </form>
      {adminResetError && <p className="message error" role="alert">{adminResetError}</p>}
      {adminResetMessage && <p role="status">{adminResetMessage}</p>}
    </div>}
    {(signedIn || view?.state === "mfaRequired") &&
      <button type="button" className="secondary" disabled={busy} onClick={() => void run({ kind: "signOut" })}>Sign out on this device</button>}

    {signedIn && <div className="account-danger" aria-labelledby="account-delete-heading">
      <h3 id="account-delete-heading">Delete account</h3>
      <p>This deletes your account record{device ? " from this computer" : " and its profile data"}. It does not delete local projects, downloads or exported videos. Use "Delete local app data" below for those app records.</p>
      <form className="account-form" onSubmit={event => {
        event.preventDefault();
        if (!deleteConfirm || !deletePassword) return;
        void run({ kind: "deleteAccount", password: deletePassword });
      }}>
        <fieldset disabled={busy}>
          <label>Current password<input type="password" autoComplete="current-password" value={deletePassword}
            onChange={event => setDeletePassword(event.target.value)} maxLength={1024} required /></label>
          <label className="settings-checkbox"><input type="checkbox" checked={deleteConfirm}
            onChange={event => setDeleteConfirm(event.target.checked)} /> I understand this permanently deletes my account</label>
          <button type="submit" className="primary danger-button" disabled={!deleteConfirm || !deletePassword}>Delete my account</button>
        </fieldset>
      </form>
    </div>}

    <div className="account-danger" aria-labelledby="local-data-delete-heading">
      <h3 id="local-data-delete-heading">Delete local app data</h3>
      <p>Deletes app data on this computer: settings, download history, media-library index, cached previews, thumbnails, transcription files, project drafts and local account credentials. It does not delete downloaded videos, exported videos or original media on your disk, and it cannot be undone. The app reloads after deletion.</p>
      <label className="settings-checkbox"><input type="checkbox" checked={dataConfirm} disabled={dataBusy}
        onChange={event => setDataConfirm(event.target.checked)} /> I understand this deletes local XEN data and signs me out</label>
      <div className="studio-actions">
        <button type="button" className="primary danger-button" disabled={!dataConfirm || dataBusy} onClick={() => void deleteLocalData()}>
          {dataBusy ? "Deleting…" : "Delete local app data"}
        </button>
      </div>
      {dataMessage && <p role="status">{dataMessage}</p>}
    </div>
  </section>;
}
