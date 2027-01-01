import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type FormEvent } from "react";

type AccountView = {
  configured: boolean;
  state: "local" | "signedOut" | "expired" | "mfaRequired" | "signedIn";
  canResume: boolean;
  email: string | null;
  displayName: string | null;
  mfaEnabled: boolean;
  mfaPending: boolean;
  setupKey: string | null;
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
  const [visiblePassword, showPassword] = useState(false);
  const [confirmOthers, setConfirmOthers] = useState(false);
  const pending = useRef(false);

  useEffect(() => {
    let live = true;
    void invoke<AccountView>("identity_snapshot")
      .then(next => { if (live) setView(next); })
      .catch(reason => { if (live) setError(String(reason)); });
    return () => { live = false; };
  }, []);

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
    try {
      const next = await invoke<AccountView>("identity_action", { action });
      setView(next);
      if (action.kind === "register") setFlow("confirmEmail");
      if (action.kind === "requestReset") setFlow("resetPassword");
      if (action.kind === "confirmEmail" || action.kind === "resetPassword" || action.kind === "signOut") setFlow("signIn");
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

  function select(next: Flow) {
    setFlow(next);
    setError("");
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

  const needsNewPassword = flow === "register" || flow === "resetPassword";
  const needsPassword = flow === "signIn" || needsNewPassword;
  const needsCode = flow === "confirmEmail" || flow === "resetPassword";
  const signedIn = view?.state === "signedIn";
  const showMfa = view?.state === "mfaRequired" || signedIn && !!view.mfaPending;

  return <section className="panel shell-info" aria-labelledby="account-settings-heading">
    <h2 id="account-settings-heading">XEN account</h2>
    <p>Your projects and local tools are available without signing in. Connected services require separate permission.</p>
    <p role="status">{busy ? "Working on your account request…" : view?.notice}</p>
    {error && <p className="message error" role="alert">{error}</p>}
    {!view && !error && <p>Checking account availability…</p>}
    {view?.state === "local" && <p>Local mode. Account actions require a configured XEN development provider.</p>}
    {view?.configured && (view.state === "signedOut" || view.state === "expired") && <>
      {view.canResume && <div className="studio-actions">
        <button type="button" className="secondary" disabled={busy} onClick={() => void run({kind:"resume"})}>Resume saved session</button>
        <button type="button" className="secondary" disabled={busy} onClick={() => void run({kind:"signOut"})}>Clear saved credentials</button>
      </div>}
      {view.state === "expired" ? <p>This session has expired. Resume it or clear its credentials.</p> : <>
        <div className="studio-actions" role="group" aria-label="Account actions">
          {(Object.keys(flows) as Flow[]).map(option => <button key={option} type="button" className="secondary"
            aria-pressed={flow === option} disabled={busy} onClick={() => select(option)}>{flows[option]}</button>)}
        </div>
        <form key={flow} className="account-form" onSubmit={event => submit(event,
          (event.nativeEvent as SubmitEvent).submitter?.getAttribute("value") === "resend")}>
          <fieldset disabled={busy}>
            <legend>{flows[flow]}</legend>
            <label>Email<input name="email" type="email" autoComplete={flow === "signIn" ? "username" : "email"} maxLength={254} required /></label>
            {needsCode && <>
              <label>Email link or code<input name="code" autoComplete="one-time-code" spellCheck={false}
                maxLength={4096} aria-describedby="account-email-verification-help" required /></label>
              <p id="account-email-verification-help">Copy the link from the email into this field without opening it, or enter the six-digit code.</p>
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
            {flow === "signIn" && <label className="settings-checkbox"><input type="checkbox" name="remember" /> Remember this session in this profile</label>}
            <div className="studio-actions">
              <button type="submit" className="primary">{flows[flow]}</button>
              {flow === "confirmEmail" && <button type="submit" className="secondary" value="resend" formNoValidate>Resend email code</button>}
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
      void run({kind:"verifyMfa", code});
    }}>
      <fieldset disabled={busy}>
        <legend>Authenticator verification</legend>
        {view?.setupKey && <p>Setup key <code>{view.setupKey}</code></p>}
        {view?.mfaPending && !view.setupKey && <p>Cancel setup to request a fresh key if you no longer have it.</p>}
        <label>Authenticator code<input name="code" inputMode="numeric" autoComplete="one-time-code" pattern="[0-9]{6}" maxLength={6} required /></label>
        <div className="studio-actions">
          <button type="submit" className="primary">Verify authenticator code</button>
          {view?.mfaPending && <button type="button" className="secondary" onClick={() => void run({kind:"cancelMfaEnrollment"})}>Cancel authenticator setup</button>}
        </div>
      </fieldset>
    </form>}
    {signedIn && <>
      <p>Authenticated as {view?.email}</p>
      <form className="account-form" onSubmit={event => {
        event.preventDefault();
        void run({kind:"saveProfile", displayName:field(new FormData(event.currentTarget), "displayName")});
      }}>
        <fieldset disabled={busy}>
          <legend>Account profile</legend>
          <label>Display name<input key={view?.displayName} name="displayName" autoComplete="nickname"
            defaultValue={view?.displayName ?? ""} maxLength={80} /></label>
          <div className="studio-actions">
            <button type="submit" className="primary">Save profile</button>
            <button type="button" className="secondary" onClick={() => void run({kind:"loadProfile"})}>Load saved profile</button>
          </div>
        </fieldset>
      </form>
      <div className="studio-actions">
        {view?.mfaEnabled ? <p>Authenticator enabled.</p> : !view?.mfaPending &&
          <button type="button" className="secondary" disabled={busy} onClick={() => void run({kind:"beginMfa"})}>Set up an authenticator</button>}
        <button type="button" className="secondary" disabled={busy} onClick={() => setConfirmOthers(value => !value)}
          aria-expanded={confirmOthers}>Manage other sessions</button>
        {confirmOthers && <button type="button" className="secondary" disabled={busy}
          onClick={() => { setConfirmOthers(false); void run({kind:"signOutOtherDevices"}); }}>Confirm sign out on other devices</button>}
      </div>
    </>}
    {(signedIn || view?.state === "mfaRequired") &&
      <button type="button" className="secondary" disabled={busy} onClick={() => void run({kind:"signOut"})}>Sign out on this device</button>}
  </section>;
}
