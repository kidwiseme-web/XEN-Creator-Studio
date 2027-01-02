import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type FormEvent } from "react";

type Project = {
  id: string; name: string; description: string; path: string; favorite: boolean;
  createdMs: number; openedMs: number; modifiedMs: number; schema: number;
  durationUs: number; clips: number; integrity: string;
};
type Artifact = {
  id: string; name: string; path: string; createdMs: number; bytes: number;
  preset: keyof typeof formats; projectName: string | null; integrity: string; earlierRevision: boolean;
  kind: keyof typeof artifactKinds; dependencies: { video: number; audio: number; graphics: number };
};
type Catalog = { projects: Project[]; artifacts: Artifact[] };
type Checkpoint = { id: string; label: string; name: string; clips: number; createdMs: number; latestSave: boolean };
export type TemplateId = "quickShort" | "rapidShort" | "oneMinuteStory" | "extendedStory" |
  "cinematicProduction" | "rapidCinematicProduction";
export type ProductionTemplate = {
  id: TemplateId; version: number; name: string; slots: number; secondsPerSlot: number;
  preset: keyof typeof formats; tracks: string[]; titles: boolean; branding: boolean;
};
type CustomTemplate = {
  layout: { id: string; name: string; frames: number[]; branding: object | null };
  description: string; format: keyof typeof formats; revision: number;
};
type Props = {
  visible: boolean;
  onOpen: (id?: string) => void;
  onNew: () => void;
  onTemplate: (id: TemplateId) => void;
  onImportPackage: () => void;
  onCustomTemplate: (id: string) => void;
};
const formats = { h264Mp4: "Source dimensions", widescreen: "16:9", vertical: "9:16", portrait: "4:5", square: "1:1" };

const artifactKinds = { video: "MP4", narration: "WAV", captions: "SRT", captionsVtt: "VTT", package: "Portable project", template: "Production template" };

function time(ms: number) {
  return new Date(ms).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
}

export function ProjectsWorkspace({ visible, onOpen, onNew, onTemplate, onImportPackage, onCustomTemplate }: Props) {
  const [catalog, setCatalog] = useState<Catalog>();
  const [history, setHistory] = useState<{ projectId: string; entries: Checkpoint[] }>();
  const [tab, setTab] = useState<"projects" | "artifacts" | "templates">("projects");
  const [templates, setTemplates] = useState<ProductionTemplate[]>();
  const [customTemplates, setCustomTemplates] = useState<CustomTemplate[]>();
  const [search, setSearch] = useState("");
  const [favorites, setFavorites] = useState(false);
  const [artifactKind, setArtifactKind] = useState("all");
  const [order, setOrder] = useState("opened");
  const [busy, setBusy] = useState(false);
  const [templatesRequested, setTemplatesRequested] = useState(false);
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const pending = useRef(false);

  async function run(action: () => Promise<string | void>, refresh = true) {
    if (pending.current) return;
    pending.current = true;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const status = await action();
      if (refresh) setCatalog(await invoke<Catalog>("studio_catalog"));
      if (status) setMessage(status);
    } catch (reason) {
      setError(String(reason));
    } finally {
      pending.current = false;
      setBusy(false);
    }
  }

  useEffect(() => {
    if (!visible) return;
    if (tab === "templates") setTemplatesRequested(true);
    else void run(async () => {});
  }, [visible]);

  useEffect(() => {
    if (!visible || tab !== "templates" || !templatesRequested || busy || pending.current) return;
    setTemplatesRequested(false);
    void run(async () => {
      const [builtIn, custom] = await Promise.all([
        templates ? Promise.resolve(templates) : invoke<ProductionTemplate[]>("studio_templates"),
        invoke<CustomTemplate[]>("studio_custom_templates"),
      ]);
      setTemplates(builtIn);
      setCustomTemplates(custom);
    }, false);
  }, [visible, tab, templatesRequested, busy]);

  function showTemplates() {
    setTab("templates");
    setTemplatesRequested(true);
  }

  function templateFile(id?: string) {
    void run(async () => {
      if (await invoke<boolean>("studio_template_file", { id })) {
        if (!id) setCustomTemplates(await invoke<CustomTemplate[]>("studio_custom_templates"));
        return id ? "Template exported." : "Template imported.";
      }
    }, false);
  }

  function duplicateTemplate(id: string) {
    void run(async () => {
      await invoke("studio_duplicate_template", { id });
      setCustomTemplates(await invoke<CustomTemplate[]>("studio_custom_templates"));
      return "Template copy saved.";
    }, false);
  }

  const query = search.trim().toLocaleLowerCase();
  const matches = (...values: (string | null)[]) =>
    values.some(value => value?.toLocaleLowerCase().includes(query));
  const projects = catalog?.projects.filter(row => (!favorites || row.favorite) &&
    matches(row.name, row.description, row.path)).sort((a, b) =>
      order === "name" ? a.name.localeCompare(b.name) :
      order === "modified" ? b.modifiedMs - a.modifiedMs : b.openedMs - a.openedMs);
  const artifacts = catalog?.artifacts.filter(row => (artifactKind === "all" || artifactKind === row.kind) &&
    matches(row.name, row.projectName, row.path))
    .sort((a, b) => b.createdMs - a.createdMs);

  function edit(event: FormEvent<HTMLFormElement>, id: string) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    void run(async () => {
      await invoke("studio_catalog_edit", {
        id, name: data.get("name"), description: data.get("description"), favorite: data.has("favorite"),
      });
      return "Project details saved.";
    });
  }

  function duplicate(id: string) {
    void run(async () => {
      const result = await invoke<boolean | null>("studio_duplicate", { id });
      if (result !== null) return result ? "Project copy saved." : "Copy saved. Open it to add it to Projects.";
    });
  }

  async function refreshHistory(projectId: string) {
    setHistory({ projectId, entries: await invoke<Checkpoint[]>("studio_history_list", { id: projectId }) });
  }

  function saveCheckpoint(event: FormEvent<HTMLFormElement>, id: string) {
    event.preventDefault();
    const form = event.currentTarget;
    const label = new FormData(form).get("checkpoint");
    void run(async () => {
      await invoke("studio_history_checkpoint", { id, label });
      await refreshHistory(id);
      form.reset();
      return "Checkpoint saved.";
    }, false);
  }

  function restore(id: string, version: string) {
    void run(async () => {
      const result = await invoke<boolean | null>("studio_history_restore", { id, version });
      if (result !== null) return result ? "Restored as a new project." : "Restored copy saved. Open it to add it to Projects.";
    });
  }

  function forget(id: string, artifact: boolean) {
    void run(async () => {
      await invoke("studio_catalog_forget", { id, artifact });
      document.getElementById("projects-search")?.focus();
      return "Removed from the catalog. The file is still on disk.";
    });
  }

  return <section className="shell-page" aria-labelledby="projects-heading" hidden={!visible}>
    <div className="page-heading">
      <h1 id="projects-heading" tabIndex={-1}>Projects</h1>
      <div className="production-actions" aria-label="Project commands" role="group">
        <button type="button" className="primary" onClick={onNew}>New project</button>
        <button type="button" className="secondary" onClick={() => onOpen()}>Open project</button>
        <button type="button" className="secondary" onClick={onImportPackage}>Import portable project</button>
      </div>
    </div>
    <div className="panel production-catalog">
      <div className="production-actions" role="group" aria-label="Catalog view">
        <button className="secondary" type="button" aria-pressed={tab === "projects"}
          onClick={() => { setTab("projects"); setSearch(""); }}>Recent projects</button>
        <button className="secondary" type="button" aria-pressed={tab === "artifacts"}
          onClick={() => { setTab("artifacts"); setSearch(""); }}>Exported artifacts</button>
        <button className="secondary" type="button" aria-pressed={tab === "templates"} onClick={showTemplates}>Production templates</button>
        {tab !== "templates" && <button className="secondary" type="button" aria-disabled={busy}
          onClick={() => void run(async () => "Catalog refreshed.")}>Refresh catalog</button>}
      </div>
      {tab === "templates" && <div className="production-filters">
        <label>Search templates<input type="search" value={search} onChange={event => setSearch(event.target.value)} /></label>
        <button type="button" className="secondary" disabled={busy || templatesRequested} onClick={() => templateFile()}>Import template</button>
        {(templatesRequested || busy && !templates) && <p role="status">Loading templates…</p>}
      </div>}
      {tab !== "templates" && <div className="production-filters">
        <label>{tab === "projects" ? "Search projects" : "Search artifacts"}
          <input id="projects-search" type="search" value={search} onChange={event => setSearch(event.target.value)} />
        </label>
        {tab === "artifacts" && <label>Artifact type<select value={artifactKind}
          onChange={event => setArtifactKind(event.target.value)}>
          <option value="all">All types</option>
          {Object.entries(artifactKinds).map(([kind, title]) => <option key={kind} value={kind}>{title}</option>)}
        </select></label>}
        {tab === "projects" && <>
          <label>Sort by <select value={order} onChange={event => setOrder(event.target.value)}>
            <option value="opened">Recently opened</option><option value="modified">Recently saved</option>
            <option value="name">Name</option>
          </select></label>
          <label className="settings-checkbox"><input type="checkbox" checked={favorites}
            onChange={event => setFavorites(event.target.checked)} /> Favorites only</label>
        </>}
      </div>}
      <p className={message ? "message notice" : "studio-speech"} role="status">{message}</p>
      {error && <p className="message error" role="alert">{error}</p>}
      {!catalog && busy && <p>Loading catalog…</p>}
      {tab === "templates" && templates && <ul className="production-list">
        {templates.filter(template => matches(template.name)).map(template => <li key={template.id} className="production-row">
          <div><h2>{template.name}</h2>
            <p>{template.slots} × {template.secondsPerSlot} s · {template.slots * template.secondsPerSlot} seconds · {formats[template.preset]}</p>
            <p>{[...template.tracks, "Captions", ...(template.titles ? ["Titles"] : []), ...(template.branding ? ["Branding"] : [])].join(" · ")}</p>
          </div>
          <button type="button" className="primary" aria-label={"Create from " + template.name}
            onClick={() => onTemplate(template.id)}>Create project</button>
        </li>)}
      </ul>}
      {tab === "templates" && customTemplates && <section aria-labelledby="custom-template-heading">
        <h2 id="custom-template-heading">My templates</h2>
        {!customTemplates.length && <p>Save the settings from a Studio project to create a custom template.</p>}
        <ul className="production-list">
          {customTemplates.filter(template => matches(template.layout.name, template.description)).map(template =>
            <li className="production-row" key={template.layout.id}>
              <div><h3>{template.layout.name}</h3>{template.description && <p>{template.description}</p>}
                <p>{template.layout.frames.length} clips · {formats[template.format]} · Version {template.revision}</p>
              </div>
              <div className="production-actions">
                <button className="primary" type="button" aria-label={"Create from " + template.layout.name}
                  onClick={() => onCustomTemplate(template.layout.id)}>Create project</button>
                <button className="secondary" type="button" disabled={busy || templatesRequested} onClick={() => duplicateTemplate(template.layout.id)}>Duplicate template</button>
                <button className="secondary" type="button" disabled={busy || templatesRequested} onClick={() => templateFile(template.layout.id)}>Export template</button>
              </div>
            </li>)}
        </ul>
      </section>}
      {tab === "projects" && projects && (projects.length ? <ul className="production-list">
        {projects.map(row => <li key={row.id} className="production-row">
          <div>
            <h2>{row.name}{row.favorite && <span aria-label="Favorite"> ★</span>}</h2>
            {row.description && <p>{row.description}</p>}
            <p>{row.clips} {row.clips === 1 ? "clip" : "clips"} · {(row.durationUs / 1_000_000).toFixed(2)} s · {row.integrity}</p>
          </div>
          <div className="production-actions">
            <button type="button" className="secondary" disabled={busy || row.integrity !== "Verified identity"}
              onClick={() => onOpen(row.id)} aria-label={"Open in Studio, " + row.name}>Open in Studio</button>
            <button type="button" className="secondary" disabled={busy || row.integrity !== "Verified identity"}
              onClick={() => duplicate(row.id)} aria-label={"Duplicate, " + row.name}>Duplicate</button>
          </div>
          <details><summary>Details and organization for {row.name}</summary>
            <p className="production-location">{row.path}</p>
            <p>Schema {row.schema} · Added {time(row.createdMs)} · Last saved or changed {time(row.modifiedMs)}</p>
            <p>Last opened {time(row.openedMs)}. Studio shows source relinking status when you open the project.</p>
            <form className="production-filters" onSubmit={event => edit(event, row.id)}>
              <label>Display name<input name="name" defaultValue={row.name} maxLength={255} required /></label>
              <label>Description<input name="description" defaultValue={row.description} maxLength={500} /></label>
              <label className="settings-checkbox"><input type="checkbox" name="favorite" defaultChecked={row.favorite} /> Favorite</label>
              <button type="submit" className="secondary" disabled={busy}>Save details</button>
              <button type="button" className="secondary" disabled={busy} onClick={() => forget(row.id, false)}>Remove from catalog</button>
            </form>
            <button type="button" className="secondary" disabled={busy}
              onClick={() => void run(() => refreshHistory(row.id), false)}>Show version history</button>
            {history?.projectId === row.id && <section aria-label={"Version history for " + row.name}>
              <p>Restore writes a new copy. The current project stays on disk.</p>
              {history.entries.length ? <ul>{history.entries.map(entry => <li key={entry.id}>
                {entry.label} · {time(entry.createdMs)} · {entry.clips} clips{" "}
                <button type="button" className="secondary" disabled={busy}
                  aria-label={"Restore a copy of " + entry.label} onClick={() => restore(row.id, entry.id)}>Restore copy</button>
              </li>)}</ul> : <p>No checkpoints have been saved.</p>}
              <form className="production-filters" onSubmit={event => saveCheckpoint(event, row.id)}>
                <label>Checkpoint name<input name="checkpoint" maxLength={80} required /></label>
                <button type="submit" className="secondary" disabled={busy || row.integrity !== "Verified identity"}>Checkpoint the saved project</button>
              </form>
            </section>}
          </details>
        </li>)}
      </ul> : <p>{query || favorites ? "No projects match these filters." : "Open or save a Studio project to add it here."}</p>)}
      {tab === "artifacts" && artifacts && (artifacts.length ? <ul className="production-list">
        {artifacts.map(row => <li key={row.id} className="production-row">
          <div>
            <h2>{row.name}</h2>
            <p>{artifactKinds[row.kind]}{row.kind === "video" ? " · " + formats[row.preset] : ""} · {(row.bytes / 1_048_576).toFixed(2)} MiB · {row.integrity}</p>
            <p>{row.projectName ?? "No catalog project"}{row.earlierRevision && " · Earlier project revision"}</p>
          </div>
          <div className="production-actions">
            {row.kind !== "package" && row.kind !== "template" &&
              <button type="button" className="secondary" disabled={busy || row.integrity !== "Verified identity"}
                onClick={() => void run(() => invoke("studio_artifact_show", { id: row.id, reveal: false }), false)}>Open {artifactKinds[row.kind]}</button>}
            <button type="button" className="secondary" disabled={busy || row.integrity !== "Verified identity"}
              onClick={() => void run(() => invoke("studio_artifact_show", { id: row.id, reveal: true }), false)}>Show in folder</button>
          </div>
          <details><summary>Details for {row.name}</summary>
            <p>Exported {time(row.createdMs)}</p><p className="production-location">{row.path}</p>
            {(row.dependencies.video + row.dependencies.audio + row.dependencies.graphics > 0) &&
              <p>Source references: {row.dependencies.video} video · {row.dependencies.audio} audio · {row.dependencies.graphics} graphics</p>}
            <button type="button" className="secondary" disabled={busy} onClick={() => forget(row.id, true)}>Remove from catalog</button>
          </details>
        </li>)}
      </ul> : <p>{query || artifactKind !== "all" ? "No artifacts match your filters." : "Verified Studio exports appear here."}</p>)}
    </div>
  </section>;
}
