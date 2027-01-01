import { invoke } from "@tauri-apps/api/core";
import { FormEvent, useEffect, useState } from "react";

type ProviderView = {
  id: string; name: string; needsKey: boolean; keyOptional: boolean; keySaved: boolean;
  noKeyWorks: boolean; ready: boolean; status: string; actionHint: string; signupUrl: string;
  limits: string; kinds: string[]; requestsThisSession: number;
};
type MediaView = { providers: ProviderView[]; totalRequests: number; attributionNote: string };

function errorText(reason: unknown) {
  if (typeof reason === "string") return reason;
  if (reason && typeof reason === "object" && "message" in reason) return String((reason as { message: unknown }).message);
  return String(reason);
}

export function ExternalMediaSettings() {
  const [view, setView] = useState<MediaView | null>(null);
  const [keys, setKeys] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState("");
  const [notice, setNotice] = useState("");
  const [error, setError] = useState("");

  useEffect(() => {
    let cancelled = false;
    invoke<MediaView>("external_media_view").then(next => { if (!cancelled) setView(next); }).catch(caught => { if (!cancelled) setError(errorText(caught)); });
    return () => { cancelled = true; };
  }, []);

  async function saveKey(event: FormEvent, provider: ProviderView) {
    event.preventDefault();
    setNotice("");
    setError("");
    const value = (keys[provider.id] ?? "").trim();
    if (!value) {
      setError("Paste the key first. Next step: copy the key from the provider site, paste it into the box, then choose Save key.");
      return;
    }
    setBusy(provider.id);
    try {
      const next = await invoke<MediaView>("external_save_key", { provider: provider.id, key: value });
      setView(next);
      setKeys(current => ({ ...current, [provider.id]: "" }));
      setNotice(provider.name + " key saved. It is stored on this PC with Windows DPAPI protection and is never shown unmasked or written to logs.");
    } catch (caught) {
      setError(errorText(caught));
    } finally {
      setBusy("");
    }
  }

  async function clearKey(provider: ProviderView) {
    setNotice("");
    setError("");
    setBusy(provider.id);
    try {
      const next = await invoke<MediaView>("external_clear_key", { provider: provider.id });
      setView(next);
      setNotice(provider.name + " key removed." + (provider.noKeyWorks ? " Search still works without a key." : " Search for this provider needs a key."));
    } catch (caught) {
      setError(errorText(caught));
    } finally {
      setBusy("");
    }
  }

  async function openSite(url: string) {
    setError("");
    try {
      await invoke("assistant_open_link", { url });
    } catch (caught) {
      setError(errorText(caught));
    }
  }

  return <div className="panel shell-info outside-settings">
    <h2>Outside media: provider keys</h2>
    <p>Outside media search uses each provider's official API. Keys are stored the same way as the YouTube key and AI key (Windows DPAPI, hidden), never in plain text and never in logs, audit text or previews. Missing keys stay out of the way: the other providers keep working, and Openverse and Wikimedia Commons work with no key.</p>
    {notice && <p role="status">{notice}</p>}
    {error && <p className="message error" role="alert">{error}</p>}
    {view && <p className="muted" role="status">Provider requests this session: <strong>{view.totalRequests}</strong>.</p>}
    {!view && !error && <p role="status">Loading outside media providers…</p>}
    {view?.providers.map(provider => <div key={provider.id} className="outside-provider-row">
      <div className="outside-provider-head">
        <h3>{provider.name}</h3>
        <span className={provider.ready ? "outside-ready" : "outside-missing"}>
          {provider.keySaved ? "Key saved (hidden)" : provider.noKeyWorks ? "No key needed" : provider.keyOptional ? "No optional token saved — works without one" : "No key saved — key needed"}
        </span>
      </div>
      <p>{provider.status}</p>
      <p className="muted">{provider.limits} {provider.actionHint}</p>
      <p className="muted">Kinds: {provider.kinds.join(", ")} · requests this session: {provider.requestsThisSession}</p>
      {(provider.needsKey || provider.keyOptional) && <form onSubmit={event => void saveKey(event, provider)}>
        <label htmlFor={"external-key-" + provider.id}>{provider.keyOptional ? "Optional " + provider.name + " API token" : provider.name + " API key"}</label>
        <div className="input-row">
          <input id={"external-key-" + provider.id} type="password" autoComplete="off" spellCheck={false}
            placeholder={provider.keySaved ? "Paste a new key to replace the saved one" : provider.keyOptional ? "Optional token" : provider.name + " key"}
            value={keys[provider.id] ?? ""} disabled={busy !== ""} onChange={event => setKeys(current => ({ ...current, [provider.id]: event.target.value }))} />
          <button className="primary" type="submit" disabled={busy !== ""}>{busy === provider.id ? "Saving…" : "Save key"}</button>
        </div>
      </form>}
      <div className="studio-actions tube-settings-actions">
        <button type="button" className="secondary" onClick={() => void openSite(provider.signupUrl)}>{provider.id === "wikimedia" ? "Open Commons API docs" : provider.keyOptional ? "Open Openverse API docs" : "Open " + provider.name + " API key page"}</button>
        {provider.keySaved && <button type="button" className="secondary" disabled={busy !== ""} onClick={() => void clearKey(provider)}>Remove key</button>}
      </div>
    </div>)}
  </div>;
}
