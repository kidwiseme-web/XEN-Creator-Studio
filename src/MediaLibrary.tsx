import { LIBRARY_DRAG } from "./Timeline";

import { Channel, invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type FormEvent } from "react";

type Details = { durationUs: number; width: number; height: number; videoCodec: string; audioCodec: string | null; fps?: string; container?: string; rotation?: number; audioChannels?: number; audioSampleRate?: number };
type Row = {
  id: string; name: string; label: string; tags: string; collection: string; bytes: number;
  present: boolean; favorite: boolean; details: Details | null; thumbnail: string | null; source?: string; modified?: number; imported?: number; collectionIds:string[];
};
type Collection = { id:string; name:string };
type Analysis = {processed:number; ready:number; failed:number; cancelled:boolean; deferred:boolean};
type Catalog = { folders: Collection[]; collections: Collection[]; rows: Row[]; more: boolean };
type Scan = { visited: number; videos: number; skipped: number; incomplete: boolean };
type Duplicates = { compared: number; names: string[]; aliases: string[]; incomplete: boolean };
type Preview = { url: string; details: Details; thumbnailAvailable: boolean };
type ProjectRef = { id: string; name: string; role: string; kind?: string | null; startMs?: number | null; endMs?: number | null; opacity?: number | null; enabled?: boolean | null; ordering?: number | null };
type ProjectState = { schemaVersion: number; name: string; clips: Array<{ id: string; name: string }>; music: Array<{ id: string; name: string }>; logo: ProjectRef | null; overlays: ProjectRef[]; captions: { count: number }; outputs: Array<{ path: string }>; updatedAt: number };
type ActionPreview = { previewId: string; action: string; title: string; summary: string; inputs: string[]; outputFolder: string; outputs: string[]; outputCount: number; filesNote: string; estimate: string; undoable: boolean; undoNote: string; warning: string; previewUrl?: string | null; projectState: ProjectState };
type ActionConfirmResult = { jobId: string; action: string; title: string; summary: string; outputs: string[]; undoable: boolean; projectState: ProjectState };
const cardActions = (row: Row) => isAudio(row.name)
  ? [["asset_preview", "Preview"], ["asset_send_music", "Send to Studio"], ["asset_send_sfx", "Send to Studio · SFX"], ["asset_add_to_project", "Add to project"], ["asset_save_copy", "Download"], ["asset_show_in_folder", "Show in folder"]]
  : [["asset_preview", "Preview"], ["asset_send_background", "Send to Studio"], ["asset_send_clip", "Send to Studio · clip"], ["asset_add_to_project", "Add to project"], ["asset_save_copy", "Download"], ["asset_show_in_folder", "Show in folder"]];
const pageSize = 80;
const isAudio = (name: string) => /\.(wav|mp3|flac|aac|m4a|ogg|opus)$/i.test(name);
const identityKey=(row:Row)=>[row.id,row.modified,row.bytes].join(":");

function describe(details: Details) {
  const seconds = Math.round(details.durationUs / 100_000) / 10;
  return (seconds ? seconds.toLocaleString(undefined,{maximumFractionDigits:1})+" s" : "Duration unavailable")
    + (details.width ? " · " + details.width + " × " + details.height + " · " + details.videoCodec :
      " · " + details.audioCodec + (details.audioSampleRate ? " · " + details.audioSampleRate + " Hz" : ""));
}

function LibraryPreview({url, name}: {url: string; name: string}) {
  const video = useRef<HTMLVideoElement>(null);
  const [stalled, setStalled] = useState(false);
  useEffect(() => {
    const player = video.current;
    if (!player) return;
    let position = player.currentTime;
    let lastAdvance = performance.now();
    const reset = () => { position = player.currentTime; lastAdvance = performance.now(); };
    const timer = window.setInterval(() => {
      if (player.paused || player.ended || player.seeking || document.hidden || Math.abs(player.currentTime - position) > 0.02) {
        reset();
      } else if (performance.now() - lastAdvance > 4500) {
        player.pause();
        setStalled(true);
      }
    }, 500);
    return () => { window.clearInterval(timer); player.pause(); };
  }, [url]);
  return <>
    <video ref={video} controls preload="metadata" src={url} aria-label={"Preview of " + name}
      onPlay={() => setStalled(false)} />
    {stalled && <p role="status">Preview stopped advancing and was paused. Check the Windows audio output, then press Play to retry.</p>}
  </>;
}

function MediaProperties({details}: {details: Details}) {
  const gcd = (width:number,height:number):number => height ? gcd(height,width % height) : width;
  const factor = gcd(details.width,details.height) || 1;
  return <>{details.width > 0 && <><dt>Aspect ratio</dt><dd>{details.width/factor}:{details.height/factor}</dd>
    <dt>Frame rate</dt><dd>{details.fps ?? "Unknown"}</dd></>}
    <dt>Audio</dt><dd>{details.audioCodec ?? "No audio"}{details.audioChannels ? " · "+details.audioChannels+" channels" : ""}{details.audioSampleRate ? " · "+details.audioSampleRate+" Hz" : ""}</dd>
    {details.container && <><dt>Container</dt><dd>{details.container}</dd></>}
    {details.rotation != null && <><dt>Rotation</dt><dd>{details.rotation}°</dd></>}
  </>;
}

export function MediaLibrary({visible}: {visible: boolean}) {
  const [catalog, setCatalog] = useState<Catalog>({folders:[], collections:[], rows:[], more:false});
  const [search, setSearch] = useState("");
  const [collection, setCollection] = useState("");
  const [favorites, setFavorites] = useState(false);
  const [page, setPage] = useState(0);
  const [revision, setRevision] = useState(0);
  const [selected, setSelected] = useState<Row | null>(null);
  const [metadata, setMetadata] = useState({label:"", tags:"", favorite:false});
  const [preview, setPreview] = useState<Preview | null>(null);
  const [pending, setPending] = useState<ActionPreview | null>(null);
  const [actionBusy, setActionBusy] = useState("");
  const [lastJob, setLastJob] = useState("");
  const [lastUndoable, setLastUndoable] = useState(false);
  const [projectState, setProjectState] = useState<ProjectState | null>(null);
  const [busy, setBusy] = useState<"scan" | "preview" | "duplicates" | "analysis" | null>(null);
  const [error, setError] = useState("");
  const [status, setStatus] = useState("");
  const [duplicates, setDuplicates] = useState<Duplicates | null>(null);
  const [progress, setProgress] = useState<Scan | null>(null);
  const [checked, setChecked] = useState<string[]>([]);
  const [bulkTag, setBulkTag] = useState("");
  const [recursive, setRecursive] = useState(() => localStorage.getItem("xen.library.recursive")!=="false");
  const [duration, setDuration] = useState("");
  const [extension, setExtension] = useState("");
  const [resolution, setResolution] = useState("");
  const [orientation, setOrientation] = useState("");
  const [audio, setAudio] = useState("");
  const [availability, setAvailability] = useState("");
  const [sort, setSort] = useState(() => localStorage.getItem("xen.library.sort")??"");
  useEffect(()=>{localStorage.setItem("xen.library.recursive",String(recursive));localStorage.setItem("xen.library.sort",sort);},[recursive,sort]);
  const [onlyDuplicates, setOnlyDuplicates] = useState(false);
  const [managedCollection, setManagedCollection] = useState("");
  const [collectionName, setCollectionName] = useState("");
  const [analysis, setAnalysis] = useState<Analysis|null>(null);
  const [layout,setLayout]=useState<"grid"|"list">(()=>localStorage.getItem("xen.library.layout")==="list"?"list":"grid");
  const [autoAnalyze,setAutoAnalyze]=useState(()=>localStorage.getItem("xen.library.auto")!=="false");
  const [advanced,setAdvanced]=useState(false);
  const [analyzing,setAnalyzing]=useState(false);
  const [inView,setInView]=useState<Set<string>>(new Set());
  const [autoNotice,setAutoNotice]=useState("");
  const [autoEpoch,setAutoEpoch]=useState(0);
  const gallery=useRef<HTMLUListElement>(null);
  const collectionDialog=useRef<HTMLDialogElement>(null);
  const [collectionsOpen,setCollectionsOpen]=useState(false);
  const autoTried=useRef(new Set<string>());
  const autoTask=useRef<Promise<void>|null>(null);
  const deferredChecks=useRef(0);
  const foreground=useRef(false);
  useEffect(()=>{
    localStorage.setItem("xen.library.layout",layout);
    localStorage.setItem("xen.library.auto",String(autoAnalyze));
  },[layout,autoAnalyze]);



  useEffect(() => {
    if (!visible) return;
    let current = true;
    const timer = window.setTimeout(() => {
      void invoke<Catalog>("library_catalog", {search, favorites, collection, offset:page * pageSize, filter:{
        minUs:duration === "long" ? 30_000_001 : duration === "30" ? 10_000_001 : duration === "10" ? 6_000_001 : null,
        maxUs:duration && duration !== "long" ? Number(duration)*1_000_000 : null,
        extension, minHeight:resolution ? Number(resolution) : null, orientation, audio, availability, sort,duplicates:onlyDuplicates}})
        .then(result => { if (current) {setCatalog(result);setSelected(previous=>result.rows.find(row=>row.id===previous?.id)??previous);} })
        .catch(reason => { if (current) setError(String(reason)); });
    }, 150);
    return () => { current = false; window.clearTimeout(timer); };
  }, [visible, search, favorites, collection, page, revision, duration, extension, resolution, orientation, audio, availability, sort, onlyDuplicates]);

  useEffect(() => {
    if (visible) return;
    setPreview(null);
    void invoke("library_clear_preview").catch(() => {});
  }, [visible]);


  useEffect(() => {
    const surface=gallery.current;
    setInView(new Set());
    if (!surface || !visible) return;
    const observer=new IntersectionObserver(entries => setInView(previous => {
      const next=new Set(previous);
      for(const entry of entries) {
        const id=(entry.target as HTMLElement).dataset.libraryAsset!;
        if (entry.isIntersecting) next.add(id); else next.delete(id);
      }
      return next;
    }), {rootMargin:"0px 0px 80px 0px"});
    surface.querySelectorAll("[data-library-asset]").forEach(row=>observer.observe(row));
    return () => observer.disconnect();
  },[visible,catalog.rows,layout]);

  useEffect(() => {
    if (visible && autoAnalyze) return;
    if (autoTask.current) void invoke("library_cancel").catch(()=>{});
  },[visible,autoAnalyze]);

  useEffect(() => {
    if (!visible || !autoAnalyze || busy || analyzing || deferredChecks.current>=3) return;
    const pending=catalog.rows.filter(row=>inView.has(row.id) && row.present && (!row.details || (!isAudio(row.name) && !row.thumbnail)) &&
      !autoTried.current.has(identityKey(row))).slice(0,2);
    if (!pending.length) return;
    const timer=window.setTimeout(() => {
      if (autoTask.current || foreground.current) return;
      const progress=new Channel<Analysis>();
      setAnalyzing(true);
      const task=invoke<Analysis>("library_analyze",{ids:pending.map(row=>row.id),thumbnail:true,automatic:true,progress})
        .then(result=>{
          if(result.deferred) deferredChecks.current++;
          else deferredChecks.current=0;
          pending.slice(0,result.processed).forEach(row=>autoTried.current.add(identityKey(row)));
          if(result.processed) setRevision(n=>n+1);
          if(result.failed) setAutoNotice("Some visible items could not be processed. Select them to retry.");
          else if(result.deferred && deferredChecks.current>=3) setAutoNotice("Automatic processing paused while XEN is busy. Resume or process selected items when ready.");
        })
        .catch(reason=>{
          pending.forEach(row=>autoTried.current.add(identityKey(row)));
          setAutoNotice("Automatic processing stopped. "+String(reason));
        })
        .finally(()=>{autoTask.current=null;setAnalyzing(false);});
      autoTask.current=task;
    }, deferredChecks.current ? 1400 : 300);
    return () => window.clearTimeout(timer);
  },[visible,autoAnalyze,busy,analyzing,inView,catalog.rows,autoEpoch]);

  async function waitForBackground() {
    foreground.current=true;
    const task=autoTask.current;
    if (task) {
      await invoke("library_cancel");
      await task;
    }
  }

  function resumeAutomatic() {
    deferredChecks.current=0;
    autoTried.current.clear();
    setAutoNotice("");
    setAutoEpoch(n=>n+1);
  }

  async function runLibraryAction(row: Row, actionId: string) {
    if (actionBusy) return;
    setActionBusy(actionId);
    setError("");
    setStatus("");
    setLastJob("");
    setLastUndoable(false);
    try {
      await waitForBackground();
      const result = await invoke<ActionPreview>("action_preview", {
        actionId, assetId: null, libraryId: row.id, platform: null, title: null, description: null, tags: null,
      });
      if (result.projectState) setProjectState(result.projectState);
      if (actionId === "asset_preview" && result.previewUrl) {
        setPreview({ url: result.previewUrl, details: row.details ?? { durationUs: 0, width: 0, height: 0, videoCodec: "", audioCodec: null }, thumbnailAvailable: false });
        setStatus(result.summary);
        setRevision(n => n + 1);
      } else {
        setPending(result);
      }
    } catch (reason) { setError(String(reason)); }
    finally { setActionBusy(""); foreground.current = false; }
  }

  async function confirmLibraryAction() {
    if (!pending || actionBusy) return;
    setActionBusy("confirm");
    setError("");
    try {
      const result = await invoke<ActionConfirmResult>("action_confirm", { previewId: pending.previewId });
      setProjectState(result.projectState);
      setStatus(result.summary);
      setLastJob(result.jobId);
      setLastUndoable(result.undoable);
      setPending(null);
      setRevision(n => n + 1);
    } catch (reason) { setError(String(reason)); }
    finally { setActionBusy(""); foreground.current = false; }
  }

  async function undoLibraryAction() {
    if (!lastJob || actionBusy) return;
    setActionBusy("undo");
    setError("");
    try {
      await invoke("assistant_undo_job", { jobId: lastJob });
      setStatus("Undid the last Media Library action.");
      setLastUndoable(false);
      const state = await invoke<ProjectState>("project_state_get");
      setProjectState(state);
      setRevision(n => n + 1);
    } catch (reason) { setError(String(reason)); }
    finally { setActionBusy(""); }
  }

  function select(row: Row) {
    setSelected(row);
    setDuplicates(null);
    setMetadata({label:row.label,tags:row.tags,favorite:row.favorite});
    setPreview(null);
    setError("");
    void invoke("library_clear_preview").catch(() => {});
  }

  async function scan(rootId: string | null, files = false) {
    setBusy("scan"); setError(""); setProgress(null); setStatus("");
    const channel = new Channel<Scan>();
    channel.onmessage = setProgress;
    try { await waitForBackground();
      const result = files ? await invoke<Scan | null>("library_import_files", {progress:channel})
        : await invoke<Scan | null>("library_scan", {rootId, recursive, progress:channel});
      if (result) {
        setStatus(result.videos + " videos indexed. " + result.skipped + " entries skipped."
          + (result.incomplete ? " Scan incomplete. Existing entries were retained." : ""));
        setPage(0); setRevision(n => n + 1);
      }
    } catch (reason) { setError(String(reason)); }
    finally { foreground.current=false; setBusy(null); setProgress(null); }
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    if (!selected) return;
    setError("");
    try { await waitForBackground();
      await invoke("library_edit", {id:selected.id, ...metadata});
      setStatus("Library details saved.");
      setRevision(n => n + 1);
    } catch (reason) { setError(String(reason)); } finally { foreground.current=false; }
  }

  async function findDuplicates() {
    if (!selected) return;
    setBusy("duplicates"); setDuplicates(null); setError(""); setStatus("");
    try { await waitForBackground(); setDuplicates(await invoke<Duplicates>("library_duplicates", {id:selected.id})); setRevision(n=>n+1); }
    catch (reason) { setError(String(reason)); }
    finally { foreground.current=false; setBusy(null); }
  }





  async function relink() {
    if (!selected) return;
    setBusy("scan"); setError(""); setStatus("");
    try { await waitForBackground();
      if (await invoke<boolean>("library_relink",{id:selected.id})) {
        setPreview(null);
        setSelected(null);
        setStatus("Original video relinked. Select it and read its media details to refresh the catalog.");
        setRevision(n => n + 1);
      }
    } catch (reason) { setError(String(reason)); }
    finally { foreground.current=false; setBusy(null); }
  }

  async function tagSelection(event: FormEvent) {
    event.preventDefault();
    setError("");
    try { await waitForBackground();
      await invoke("library_tag_selected",{ids:checked,tag:bulkTag});
      setBulkTag("");
      setSelected(null);
      setPreview(null);
      void invoke("library_clear_preview").catch(() => {});
      setStatus("Tag added to selected videos.");
      setRevision(n => n + 1);
    } catch (reason) { setError(String(reason)); } finally { foreground.current=false; }
  }


  async function analyze(ids:string[], thumbnail:boolean) {
    setBusy("analysis"); setError(""); setStatus(""); setAnalysis(null);
    const progress = new Channel<Analysis>();
    progress.onmessage = setAnalysis;
    try { await waitForBackground();
      const result = await invoke<Analysis>("library_analyze",{ids,thumbnail,progress});
      setStatus(result.ready+" ready, "+result.failed+" failed."+(result.cancelled ? " Processing stopped. Completed items were retained." : ""));
      setRevision(n=>n+1);
    } catch (reason) { setError(String(reason)); }
    finally { foreground.current=false; setBusy(null); setAnalysis(null); }
  }

  async function changeCollection(action:"create"|"rename"|"delete"|"add"|"remove", ids:string[] = []) {
    setError("");
    try { await waitForBackground();
      const id=await invoke<string>("library_collection",{change:{action,id:managedCollection,name:collectionName,assets:ids}});
      setManagedCollection(id);
      if (action==="delete" && collection===managedCollection) {setCollection("");setPage(0);}
      if (action==="create" || action==="rename") setCollectionName("");
      setStatus(action==="delete" ? "Collection removed. Library records and source files are unchanged." :
        action==="add" || action==="remove" ? "Collection memberships updated." : "Collection saved.");
      setRevision(n=>n+1);
    } catch (reason) { setError(String(reason)); } finally { foreground.current=false; }
  }

  async function remove(ids: string[]) {
    try {await waitForBackground(); await invoke("library_remove", {ids});
      setChecked([]);
      setSelected(null);
      setPreview(null);
      setStatus("Removed from the Library. Source files are unchanged.");
      setPage(0);
      setRevision(n => n + 1);
    } catch (reason) {setError(String(reason));} finally {foreground.current=false;}
  }

  async function clearThumbnails() {
    try {await waitForBackground(); await invoke("library_clear_thumbnails"); autoTried.current.clear();
      setStatus("Thumbnail cache cleared. Select videos to generate thumbnails again.");
      setRevision(n => n + 1);
    } catch (reason) {setError(String(reason));} finally {foreground.current=false;}
  }
  return <section className="shell-page library-workspace" hidden={!visible} aria-labelledby="library-heading">
    <header className="library-heading">
      <h1 id="library-heading" tabIndex={-1}>Media Library</h1>
      <div className="library-actions">
        <button className="primary" disabled={busy !== null} onClick={() => void scan(null,true)}>Add media files</button>
        <button className="secondary" disabled={busy !== null} onClick={() => void scan(null)}>Add folder</button>
        <button className="secondary" onClick={()=>{setCollectionsOpen(true);collectionDialog.current?.showModal();}}>Collections…</button>
      </div>
    </header>
    <details className="library-options"><summary>Library options</summary>
    <label className="library-option"><input type="checkbox" checked={recursive} onChange={e => setRecursive(e.target.checked)} /> Include subfolders</label>
    {catalog.folders.length > 0 && <div className="library-folders" aria-label="Approved folders">
      {catalog.folders.map(folder => <button key={folder.id} className="secondary" disabled={busy !== null}
        onClick={() => void scan(folder.id)}>Rescan {folder.name}</button>)}
    </div>}

    <label className="library-option"><input type="checkbox" checked={autoAnalyze} onChange={e=>{setAutoAnalyze(e.target.checked);resumeAutomatic();}} /> Automatically process visible videos</label>
      <button className="secondary" disabled={busy !== null} onClick={() => void clearThumbnails()}>Clear thumbnail cache</button>
    </details>
    <dialog className="library-collections panel" ref={collectionDialog} onClose={()=>setCollectionsOpen(false)} aria-labelledby="collection-dialog-heading">
      <h2 id="collection-dialog-heading">Manage collections</h2>
      <div className="library-actions">
        <label>Collection name <input value={collectionName} maxLength={100} onChange={e=>setCollectionName(e.target.value)} /></label>
        <button className="secondary" disabled={busy!==null || !collectionName.trim()} onClick={()=>void changeCollection("create")}>Create collection</button>
        <label>Manage collection <select value={managedCollection} onChange={e=>setManagedCollection(e.target.value)}>
          <option value="">Choose a collection</option>
          {catalog.collections.map(group=><option key={group.id} value={group.id}>{group.name}</option>)}
        </select></label>
        <button className="secondary" disabled={busy!==null || !managedCollection || !collectionName.trim()} onClick={()=>void changeCollection("rename")}>Rename collection</button>
        <button className="secondary" disabled={busy!==null || !managedCollection} onClick={()=>void changeCollection("delete")}>Delete collection</button>
      </div>
      <p>Choose a collection here, then select videos to change their memberships.</p>
      {error && <p className="message error" role="alert">{error}</p>}
      {!error && status && <p role="status">{status}</p>}
      <form method="dialog"><button className="secondary">Done</button></form>
    </dialog>
    <div className="library-toolbar">
      <label>Search media<input type="search" value={search} maxLength={128} onChange={e => {setSearch(e.target.value);setPage(0);}} /></label>
      <label>Collection<select value={collection} onChange={e=>{setCollection(e.target.value);setPage(0);}}>
        <option value="">All collections</option>{catalog.collections.map(group=><option key={group.id} value={group.id}>{group.name}</option>)}
      </select></label>
      <button className="secondary" type="button" aria-pressed={favorites} onClick={()=>{setFavorites(!favorites);setPage(0);}}>Favorites</button>
      <button className="secondary" type="button" aria-expanded={advanced} aria-controls="library-advanced" onClick={()=>setAdvanced(!advanced)}>Filters{[duration,extension,resolution,orientation,audio,availability,onlyDuplicates].some(Boolean)?" (active)":""}</button>
      <div className="library-view" aria-label="Gallery view">
        <button className="secondary" type="button" aria-pressed={layout==="grid"} onClick={()=>setLayout("grid")}>Grid</button>
        <button className="secondary" type="button" aria-pressed={layout==="list"} onClick={()=>setLayout("list")}>List</button>
      </div>
    </div>
    <div className="library-filters" id="library-advanced" hidden={!advanced}>
      <label>Duration<select value={duration} onChange={e => {setDuration(e.target.value);setPage(0);}}>
        <option value="">Any duration</option><option value="6">Up to 6 seconds</option>
        <option value="10">Over 6 to 10 seconds</option><option value="30">Over 10 to 30 seconds</option>
        <option value="long">Over 30 seconds</option>
      </select></label>
      <label>File type<select value={extension} onChange={e => {setExtension(e.target.value);setPage(0);}}>
        <option value="">Any file type</option>
        {["mp4","m4v","mov","mkv","webm","avi","mts","m2ts"].map(ext => <option value={ext} key={ext}>{ext.toUpperCase()}</option>)}
      </select></label>
      <label>Resolution<select value={resolution} onChange={e => {setResolution(e.target.value);setPage(0);}}>
        <option value="">Any resolution</option><option value="720">720p or greater</option>
        <option value="1080">1080p or greater</option><option value="2160">2160p or greater</option>
      </select></label>
      <label>Orientation<select value={orientation} onChange={e => {setOrientation(e.target.value);setPage(0);}}>
        <option value="">Any orientation</option><option value="landscape">Landscape</option>
        <option value="portrait">Portrait</option><option value="square">Square</option>
      </select></label>
      <label>Audio<select value={audio} onChange={e => {setAudio(e.target.value);setPage(0);}}>
        <option value="">Any audio</option><option value="yes">With audio</option><option value="no">Without audio</option>
      </select></label>
      <label>Availability<select value={availability} onChange={e => {setAvailability(e.target.value);setPage(0);}}>
        <option value="">All records</option><option value="available">Available</option><option value="missing">Unavailable</option>
      </select></label>
      <label>Sort by<select value={sort} onChange={e => {setSort(e.target.value);setPage(0);}}>
        <option value="">Filename</option><option value="newest">Recently modified</option><option value="size">Largest file</option><option value="duration">Longest duration</option>
        <option value="imported">Recently indexed</option><option value="resolution">Highest resolution</option>
      </select></label>
      <label><input type="checkbox" checked={onlyDuplicates} onChange={e=>{setOnlyDuplicates(e.target.checked);setPage(0);}} /> Known duplicates only</label>
    </div>
    {advanced && <p className="library-filter-note">Duration, resolution and audio filters match videos with measured details.</p>}
    {!collectionsOpen && error && <p className="message error" role="alert">{error}</p>}
    <div className="library-status"><p role="status">{busy === "scan" ? (progress ? progress.videos + " videos found · " + progress.visited + " entries checked" : "Selecting or scanning a folder…")
      : busy === "preview" ? "Preparing preview…" : busy === "duplicates" ? "Comparing exact file contents…" :
        busy === "analysis" ? (analysis ? analysis.processed+" processed · "+analysis.ready+" ready · "+analysis.failed+" failed" : "Reading media…") : analyzing ? "Preparing visible thumbnails…" : autoNotice || status}</p>
    {busy && <button className="secondary" onClick={() => void invoke("library_cancel").catch(e => setError(String(e)))}>Cancel operation</button>}
    {analyzing && <button className="secondary" onClick={()=>setAutoAnalyze(false)}>Pause automatic processing</button>}
    {autoAnalyze && autoNotice && !analyzing && !busy && <button className="secondary" onClick={resumeAutomatic}>Retry automatic processing</button>}
    </div>
    {checked.length > 0 && <div className="library-actions library-selection">
      <span className="muted">Use the action buttons on one card to send it to the shared action registry.</span>
      <button className="secondary" onClick={() => setChecked([])}>Clear selection</button>
      <details className="library-selection-menu"><summary>Selection actions</summary><div className="library-actions">
      <button className="secondary" disabled={busy !== null} onClick={() => void remove(checked)}>Remove selected from Library</button>
      <button className="secondary" disabled={busy!==null || checked.length>40} onClick={()=>void analyze(checked,false)}>Read selected details</button>
      <button className="secondary" disabled={busy!==null || checked.length>40} onClick={()=>void analyze(checked,true)}>Generate selected thumbnails</button>
      {managedCollection && <><button className="secondary" disabled={busy!==null} onClick={()=>void changeCollection("add",checked)}>Add selection to collection</button>
        <button className="secondary" disabled={busy!==null} onClick={()=>void changeCollection("remove",checked)}>Remove selection from collection</button></>}
      <form className="library-actions" onSubmit={event => void tagSelection(event)}>
        <label>Tag selected videos <input value={bulkTag} onChange={event => setBulkTag(event.target.value)} maxLength={100} /></label>
        <button className="secondary" disabled={busy !== null || !bulkTag.trim()}>Add tag</button>
      </form>
      </div></details>
    </div>}
    {projectState && <div className="panel asset-project-state" role="status">
      <strong>Shared project: {projectState.name}</strong>
      <span>{projectState.clips.length} clip(s) · {projectState.music.length} audio · logo {projectState.logo ? projectState.logo.name : "none"} · {projectState.overlays.length} overlay(s) · {projectState.captions.count} caption(s) · {projectState.outputs.length} output(s)</span>
    </div>}
    {lastJob && <div className="library-actions"><span className="muted">Action logged in Assistant ({lastJob.slice(0, 8)}).</span>
      {lastUndoable && <button type="button" className="secondary" disabled={actionBusy !== ""} onClick={() => void undoLibraryAction()}>Undo last action</button>}
    </div>}
    {pending && <div className="panel asset-action-preview" role="dialog" aria-label="Action preview">
      <h2>{pending.title}</h2>
      <p>{pending.summary}</p>
      <p className="muted">Inputs: {pending.inputs.join(" · ")}. Files: {pending.filesNote} {pending.estimate}</p>
      {pending.warning && <p className="message error" role="alert">{pending.warning}</p>}
      <p className="muted">Undo: {pending.undoable ? pending.undoNote : "This action cannot be undone."}</p>
      <div className="library-actions">
        <button type="button" className="primary" disabled={actionBusy !== "" || Boolean(pending.warning)} onClick={() => void confirmLibraryAction()}>
          {actionBusy === "confirm" ? "Working…" : "Continue"}
        </button>
        <button type="button" className="secondary" disabled={actionBusy === "confirm"} onClick={() => setPending(null)}>Cancel</button>
      </div>
    </div>}
    <div className={"library-grid"+(selected?" has-inspector":"")}>
      <div className="panel library-results">
        {catalog.rows.length ? <ul ref={gallery} className={"library-items view-"+layout} aria-label="Indexed media">{catalog.rows.map(row =>
          <li key={row.id} data-library-asset={row.id}>
            <input type="checkbox" aria-label={"Select " + row.name} checked={checked.includes(row.id)} disabled={busy !== null}
              onChange={event => setChecked(ids => event.target.checked ? [...ids,row.id] : ids.filter(id => id !== row.id))} />
            <button className="secondary" disabled={busy !== null} aria-pressed={selected?.id === row.id} onClick={() => select(row)}
              draggable={busy === null && row.present && !isAudio(row.name) &&
                (!checked.includes(row.id) || !catalog.rows.some(item => checked.includes(item.id) && isAudio(item.name)))} onDragStart={event => {
                const ids = checked.includes(row.id) ? checked : [row.id];
                event.dataTransfer.setData(LIBRARY_DRAG, JSON.stringify(ids));
                event.dataTransfer.effectAllowed = "copy";
              }}>
              <span className="library-media-frame" aria-hidden="true">{row.thumbnail && row.present && <img src={row.thumbnail} alt="" loading="lazy" width="192" height="108" />}</span>
              <span className="library-card-label"><strong>{row.label || row.name}</strong>
              {row.label && <span>{row.name}</span>}
              <span>{!row.present ? "Unavailable" : row.details ? describe(row.details) : "Details pending"}</span></span>
            </button>
            <div className="library-card-actions library-actions" role="group" aria-label={"Actions for " + row.name}>
              {cardActions(row).map(([id, label]) => <button key={id} type="button"
                className={id === "asset_send_music" || id === "asset_send_background" ? "primary" : "secondary"}
                disabled={!row.present || busy !== null || actionBusy !== ""}
                onClick={() => void runLibraryAction(row, id)}>{label}</button>)}
            </div>
          </li>)}</ul> : <p>{catalog.folders.length ? "No videos match these filters." : "Add a folder to index videos from this device."}</p>}
        {(page > 0 || catalog.more) && <div className="library-actions">
          <button className="secondary" disabled={page === 0} onClick={() => setPage(page - 1)}>Previous page</button>
          <button className="secondary" disabled={!catalog.more} onClick={() => setPage(page + 1)}>Next page</button>
        </div>}
      </div>
      {selected && <div className="panel shell-info library-detail">
        <header className="library-inspector-header"><h2>{selected.name}</h2><button className="secondary" onClick={()=>{
          setSelected(null);setPreview(null);void invoke("library_clear_preview").catch(()=>{});document.getElementById("library-heading")?.focus();
        }}>Close details</button></header>
        {selected.collectionIds.length>0 && <p>Collections · {catalog.collections.filter(group=>selected.collectionIds.includes(group.id)).map(group=>group.name).join(", ")}</p>}
        {selected.source && <p className="library-source">{selected.source}</p>}
        <dl className="library-properties"><dt>File size</dt><dd>{selected.bytes.toLocaleString()} bytes</dd>
          {selected.modified != null && <><dt>Modified</dt><dd>{new Date(selected.modified*1000).toLocaleString()}</dd></>}
          {selected.imported != null && <><dt>Indexed</dt><dd>{new Date(selected.imported*1000).toLocaleString()}</dd></>}
          {(preview?.details || selected.details) && <MediaProperties details={(preview?.details || selected.details)!} />}
        </dl>
        {preview && visible && <LibraryPreview key={preview.url} url={preview.url} name={selected.name} />}
        {(preview?.details || selected.details) && <p>{describe((preview?.details || selected.details)!)}</p>}
        <div className="library-actions">
          {cardActions(selected).map(([id, label]) => <button key={id} type="button"
            className={id === "asset_send_music" || id === "asset_send_background" ? "primary" : "secondary"}
            disabled={!selected.present || busy !== null || actionBusy !== ""}
            onClick={() => void runLibraryAction(selected, id)}>{label}</button>)}
          <button className="secondary" disabled={busy !== null} onClick={() => void relink()}>Relink</button>
        </div>
        <details className="library-item-actions"><summary>More video actions</summary><div className="library-actions">
          <button className="secondary" disabled={!selected.present || busy!==null} onClick={()=>void analyze([selected.id],false)}>Read media details</button>
          {!isAudio(selected.name) && <button className="secondary" disabled={!selected.present || busy!==null} onClick={()=>void analyze([selected.id],true)}>Generate thumbnail</button>}
          <button className="secondary" disabled={!selected.present || busy!==null} onClick={() => void findDuplicates()}>Find exact copies</button>
          {managedCollection && <><button className="secondary" disabled={busy!==null} onClick={()=>void changeCollection("add",[selected.id])}>Add to collection</button>
            <button className="secondary" disabled={busy!==null} onClick={()=>void changeCollection("remove",[selected.id])}>Remove from collection</button></>}
        </div></details>
        {duplicates && <div role="status">
          <p>{duplicates.names.length} exact matches across {duplicates.compared} compared files.{duplicates.incomplete ? " Some candidates were unavailable or exceeded the comparison budget." : ""}</p>
          {duplicates.aliases.length > 0 && <p>Other paths to the same file: {duplicates.aliases.join(", ")}</p>}
          {duplicates.names.length > 0 && <ul>{duplicates.names.map((name,index) => <li key={name+"-"+index}>{name}</li>)}</ul>}
        </div>}
        <form onSubmit={e => void save(e)}>
          <label>Display name<input value={metadata.label} maxLength={100} onChange={e => setMetadata({...metadata,label:e.target.value})} /></label>
          <label>Tags<input value={metadata.tags} maxLength={100} onChange={e => setMetadata({...metadata,tags:e.target.value})} /></label>
          <label><input type="checkbox" checked={metadata.favorite} onChange={e => setMetadata({...metadata,favorite:e.target.checked})} /> Favorite</label>
          <button className="secondary" disabled={busy !== null}>Save library details</button>
        </form>
      </div>}
    </div>
  </section>;
}
