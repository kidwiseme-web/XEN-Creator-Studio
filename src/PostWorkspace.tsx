import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useRef, useState } from "react";
import { ThumbnailComposer, ThumbnailOutput, type Thumbnail } from "./ThumbnailTool";
import { PostPackageCheck } from "./PostPackageCheck";
import { checkPlatform, type VideoCheck } from "./platformChecks";

type PlatformId = "youtube" | "tiktok" | "instagram" | "facebook" | "threads" | "x" | "snapchat" | "linkedin";
type Platform = {
  id: PlatformId;
  name: string;
  action: string;
  limit: number | null;
  hint: string;
};

const platforms: Platform[] = [
  { id: "youtube", name: "YouTube / Shorts", action: "Open YouTube Studio", limit: 5000, hint: "Long videos and Shorts both upload in YouTube Studio. Shorts are vertical 9:16; add #Shorts in the title or caption." },
  { id: "tiktok", name: "TikTok", action: "Open TikTok upload", limit: 2200, hint: "Vertical video. Hashtags help discovery." },
  { id: "instagram", name: "Instagram Reels", action: "Open Instagram", limit: 2200, hint: "Vertical 9:16. Put hashtags at the end." },
  { id: "facebook", name: "Facebook", action: "Open Facebook upload", limit: 63206, hint: "Long videos and Reels both upload on Facebook. Pick the Page to post as an Account under step 3." },
  { id: "threads", name: "Threads", action: "Open Threads", limit: 500, hint: "Short text post with video." },
  { id: "x", name: "X", action: "Open X composer", limit: 280, hint: "Short post. Keep it under 280 characters." },
  { id: "snapchat", name: "Snapchat", action: "Open Snapchat Web", limit: null, hint: "Snapchat Web has no caption field. Use hashtags as topics." },
  { id: "linkedin", name: "LinkedIn", action: "Open LinkedIn", limit: 3000, hint: "Video post. Keep the caption clear and short." },
];

const draftKey = "xen.post.draft";
const destinationsKey = "xen.post.destinations";
const queueKey = "xen.post.queue";
const MAX_QUEUE = 100;
const MAX_DESTINATIONS = 30;
// Facebook allows the longest caption: 63,206 characters.
const MAX_CAPTION = 63206;
const MAX_HASHTAGS = 2000;
const MAX_PATH = 2048;
const MAX_TITLE = 100;
type DraftContent = { title: string; caption: string; hashtags: string; thumbnail: string };
type SharedPostDraft = { platform: string; title: string; description: string; tags: string; updatedAt: number };
type SharedProjectState = { name: string; postDrafts?: SharedPostDraft[] };
type PostPublishPreview = { title: string; summary: string; warning: string; previewId: string };
type DraftState = { platform: PlatformId; drafts: Record<PlatformId, DraftContent> };
type Destination = { id: string; name: string; url: string };
type DestinationState = { accounts: Partial<Record<PlatformId, Destination[]>>; selected: Partial<Record<PlatformId, string>> };
type CookieStatus = { state: "ok" | "expired" | "signedOut" | "missing" | "unreadable"; detail: string };
type QueueItem = {
  id: string;
  platform: PlatformId;
  destinationId: string;
  destinationName: string;
  destinationUrl: string;
  caption: string;
  hashtags: string;
  thumbnail: string;
  scheduledFor: string;
  createdAt: string;
  done: boolean;
};

function isPlatform(value: unknown): value is PlatformId {
  return typeof value === "string" && platforms.some(item => item.id === value);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return Boolean(value) && typeof value === "object" && !Array.isArray(value);
}

function text(value: unknown, max: number) {
  return typeof value === "string" ? value.slice(0, max) : "";
}

function readJson(key: string): unknown {
  try {
    const raw = localStorage.getItem(key);
    return raw ? JSON.parse(raw) : null;
  } catch {
    // Ignore damaged local data and start clean.
    return null;
  }
}

function store(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Saving local Post data is optional.
  }
}

function emptyContent(): DraftContent {
  return { title: "", caption: "", hashtags: "", thumbnail: "" };
}

function cleanContent(value: unknown): DraftContent {
  const row = isRecord(value) ? value : {};
  return {
    title: text(row.title, MAX_TITLE),
    caption: text(row.caption, MAX_CAPTION),
    hashtags: text(row.hashtags, MAX_HASHTAGS),
    thumbnail: text(row.thumbnail, MAX_PATH),
  };
}

function blankDrafts(): Record<PlatformId, DraftContent> {
  return Object.fromEntries(platforms.map(item => [item.id, emptyContent()])) as Record<PlatformId, DraftContent>;
}

function loadDraft(): DraftState {
  const drafts = blankDrafts();
  const value = readJson(draftKey);
  const row = isRecord(value) ? value : {};
  const selected: PlatformId = isPlatform(row.platform) ? row.platform : "youtube";
  if (isRecord(row.drafts)) {
    for (const item of platforms) {
      if (row.drafts[item.id] !== undefined) drafts[item.id] = cleanContent(row.drafts[item.id]);
    }
  } else {
    // Builds before 0.1.42 saved one shared draft. Keep it on the shown platform.
    const legacy = cleanContent(row);
    if (legacy.caption || legacy.hashtags || legacy.thumbnail) drafts[selected] = legacy;
  }
  return { platform: selected, drafts };
}

function cleanQueueItem(value: unknown): QueueItem | null {
  if (!isRecord(value) || typeof value.id !== "string" || !isPlatform(value.platform)) return null;
  const caption = text(value.caption, MAX_CAPTION);
  const hashtags = text(value.hashtags, MAX_HASHTAGS);
  if (!caption.trim() && !hashtags.trim()) return null;
  return {
    id: value.id.slice(0, 64),
    platform: value.platform,
    destinationId: text(value.destinationId, 64),
    destinationName: text(value.destinationName, 80),
    destinationUrl: text(value.destinationUrl, MAX_PATH),
    caption,
    hashtags,
    thumbnail: text(value.thumbnail, MAX_PATH),
    scheduledFor: text(value.scheduledFor, 32),
    createdAt: text(value.createdAt, 32),
    done: value.done === true,
  };
}

function loadQueue(): QueueItem[] {
  const value = readJson(queueKey);
  if (!Array.isArray(value)) return [];
  const items: QueueItem[] = [];
  for (const raw of value) {
    const item = cleanQueueItem(raw);
    if (item) items.push(item);
    if (items.length >= MAX_QUEUE) break;
  }
  return items;
}

function loadDestinations(): DestinationState {
  const state: DestinationState = { accounts: {}, selected: {} };
  const value = readJson(destinationsKey);
  if (!isRecord(value)) return state;
  const accounts = isRecord(value.accounts) ? value.accounts : {};
  const selected = isRecord(value.selected) ? value.selected : {};
  for (const platform of platforms) {
    const list = accounts[platform.id];
    if (!Array.isArray(list)) continue;
    const clean: Destination[] = [];
    for (const raw of list) {
      if (!isRecord(raw) || typeof raw.id !== "string" || typeof raw.name !== "string") continue;
      const name = raw.name.trim().slice(0, 60);
      const url = text(raw.url, MAX_PATH).trim();
      if (!name || (url && linkProblem(url))) continue;
      clean.push({ id: raw.id.slice(0, 64), name, url });
      if (clean.length >= MAX_DESTINATIONS) break;
    }
    state.accounts[platform.id] = clean;
    const choice = selected[platform.id];
    if (typeof choice === "string" && clean.some(item => item.id === choice)) state.selected[platform.id] = choice;
  }
  return state;
}

function newId() {
  return typeof crypto.randomUUID === "function" ? crypto.randomUUID() : Date.now().toString(36) + Math.random().toString(36).slice(2);
}

export function cleanHashtags(input: string) {
  const seen = new Set<string>();
  const tags: string[] = [];
  for (const part of input.split(/[\s,]+/)) {
    const tag = part.replace(/^#+/, "").replace(/[^\p{L}\p{N}_]/gu, "");
    if (!tag) continue;
    const key = tag.toLowerCase();
    if (seen.has(key)) continue;
    seen.add(key);
    tags.push("#" + tag);
  }
  return tags;
}

function postText(caption: string, tags: string[]) {
  return [caption, tags.join(" ")].filter(Boolean).join("\n\n");
}

function linkProblem(value: string) {
  const text = value.trim();
  if (!text) return "";
  if (text.length > 2048) return "The link is too long.";
  try {
    const url = new URL(text);
    if (url.protocol !== "https:") return "The link must start with https://.";
    if (url.username || url.password) return "Remove the user name and password from the link.";
  } catch {
    return "Enter a complete link that starts with https://.";
  }
  return "";
}

export function PostWorkspace({ visible }: { visible: boolean }) {
  const [draftState, setDraftState] = useState<DraftState>(loadDraft);
  const [queue, setQueue] = useState<QueueItem[]>(loadQueue);
  const [schedule, setSchedule] = useState("");
  const [queueEditId, setQueueEditId] = useState("");
  const [queueBusy, setQueueBusy] = useState("");
  const [now, setNow] = useState(() => Date.now());
  const [destinations, setDestinations] = useState<DestinationState>(loadDestinations);
  const [destName, setDestName] = useState("");
  const [destUrl, setDestUrl] = useState("");
  const [destError, setDestError] = useState("");
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [cookieStatus, setCookieStatus] = useState<CookieStatus | null>(null);
  const [cookieError, setCookieError] = useState("");
  const [checkingCookies, setCheckingCookies] = useState(false);
  const [thumbVideo, setThumbVideo] = useState("");
  const [thumbTime, setThumbTime] = useState("1");
  const [thumb, setThumb] = useState<Thumbnail | null>(null);
  const [thumbBusy, setThumbBusy] = useState(false);
  const [thumbError, setThumbError] = useState("");
  const [thumbNotice, setThumbNotice] = useState("");
  const [videoCheck, setVideoCheck] = useState<VideoCheck | null>(null);
  const [hydrated, setHydrated] = useState(false);
  const [draftStatus, setDraftStatus] = useState("");
  const [publishPreview, setPublishPreview] = useState<PostPublishPreview | null>(null);
  const [publishBusy, setPublishBusy] = useState(false);
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => { mounted.current = false; };
  }, []);
  useEffect(() => { store(draftKey, draftState); }, [draftState]);
  useEffect(() => { store(destinationsKey, destinations); }, [destinations]);
  useEffect(() => { store(queueKey, queue); }, [queue]);
  useEffect(() => {
    const reload = () => { setDraftState(loadDraft()); setQueue(loadQueue()); };
    window.addEventListener("xen-post-draft", reload);
    return () => window.removeEventListener("xen-post-draft", reload);
  }, []);
  useEffect(() => {
    if (!visible) return;
    let live = true;
    void invoke<SharedProjectState>("post_drafts_get").then(state => {
      if (!live) return;
      const shared = state.postDrafts ?? [];
      if (shared.length) {
        setDraftState(current => {
          const drafts = { ...current.drafts };
          for (const item of shared) {
            if (!isPlatform(item.platform)) continue;
            drafts[item.platform] = {
              ...(drafts[item.platform] ?? emptyContent()),
              title: text(item.title, MAX_TITLE),
              caption: text(item.description, MAX_CAPTION),
              hashtags: text(item.tags, MAX_HASHTAGS),
            };
          }
          return { ...current, drafts };
        });
      }
      setHydrated(true);
    }).catch(() => { if (live) setHydrated(true); });
    return () => { live = false; };
  }, [visible]);

  useEffect(() => {
    if (!hydrated || !visible) return;
    const current = draftState.drafts[draftState.platform] ?? emptyContent();
    const timer = window.setTimeout(() => {
      void invoke("post_draft_save", {
        platform: draftState.platform, title: current.title,
        description: current.caption, tags: current.hashtags,
      }).then(() => { if (mounted.current) setDraftStatus("Saved the " + (platforms.find(item => item.id === draftState.platform)?.name ?? draftState.platform) + " draft to the shared project."); })
        .catch(reason => { if (mounted.current) setError(String(reason)); });
    }, 500);
    return () => window.clearTimeout(timer);
  }, [draftState, hydrated, visible]);
  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 30000);
    return () => window.clearInterval(timer);
  }, []);

  const platform = platforms.find(item => item.id === draftState.platform) ?? platforms[0];
  const draft = draftState.drafts[platform.id] ?? emptyContent();
  const accounts = destinations.accounts[platform.id] ?? [];
  const destination = accounts.find(item => item.id === destinations.selected[platform.id]);
  const tags = useMemo(() => cleanHashtags(draft.hashtags), [draft.hashtags]);
  const caption = draft.caption.trim();
  const fullText = postText(caption, tags);
  const length = (caption + (caption && tags.length ? "\n\n" : "") + tags.join(" ")).length;
  const over = platform.limit !== null && length > platform.limit;
  const videoVerdict = videoCheck ? checkPlatform(platform.id, videoCheck) : null;
  const dueItems = queue.filter(item => !item.done && item.scheduledFor && new Date(item.scheduledFor).getTime() <= now);

  function setContent(patch: Partial<DraftContent>) {
    setDraftState(current => ({
      ...current,
      drafts: {
        ...current.drafts,
        [current.platform]: { ...(current.drafts[current.platform] ?? emptyContent()), ...patch },
      },
    }));
  }

  function queueFullText(item: Pick<QueueItem, "caption" | "hashtags">) {
    return postText(item.caption.trim(), cleanHashtags(item.hashtags));
  }

  async function saveDraftNow() {
    setError("");
    try {
      await invoke("post_draft_save", {
        platform: platform.id, title: draft.title, description: draft.caption, tags: draft.hashtags,
      });
      setDraftStatus("Saved the " + platform.name + " draft to the shared project.");
    } catch (reason) { setError(String(reason)); }
  }

  async function previewPublish() {
    if (publishBusy) return;
    setPublishBusy(true);
    setError("");
    try {
      const result = await invoke<PostPublishPreview>("action_preview", {
        actionId: "post_publish", assetId: null, libraryId: null,
        platform: platform.id, title: draft.title, description: draft.caption, tags: draft.hashtags,
      });
      setPublishPreview(result);
    } catch (reason) { setError(String(reason)); }
    finally { setPublishBusy(false); }
  }

  async function checkFacebookCookies() {
    setCheckingCookies(true);
    setCookieError("");
    try {
      const result = await invoke<CookieStatus>("post_facebook_cookie_status");
      if (mounted.current) setCookieStatus(result);
    } catch (reason) {
      if (mounted.current) {
        setCookieStatus(null);
        setCookieError(String(reason));
      }
    } finally {
      if (mounted.current) setCheckingCookies(false);
    }
  }

  useEffect(() => {
    if (visible && platform.id === "facebook") void checkFacebookCookies();
  }, [visible, platform.id]);

  function select(next: PlatformId) {
    setDraftState(current => ({ ...current, platform: next }));
    setQueueEditId("");
    setSchedule("");
    setMessage("");
    setError("");
    setDestError("");
  }

  function saveToQueue() {
    if (!fullText) {
      setError("Write a caption or hashtags before saving to the post queue.");
      return;
    }
    if (over) {
      setError("The text is too long for " + platform.name + ". Shorten it before saving.");
      return;
    }
    const fields = {
      destinationId: destination?.id ?? "",
      destinationName: destination?.name ?? "Default " + platform.name + " page",
      destinationUrl: destination?.url ?? "",
      caption: draft.caption,
      hashtags: draft.hashtags,
      thumbnail: draft.thumbnail,
      scheduledFor: schedule,
    };
    if (queueEditId) {
      setQueue(current => current.map(item => item.id === queueEditId ? { ...item, ...fields } : item));
      setError("");
      setMessage("Saved post updated in the queue.");
      return;
    }
    if (queue.length >= MAX_QUEUE) {
      setError("The post queue is full. Remove a saved post first.");
      return;
    }
    const id = newId();
    setQueue(current => [{ ...fields, id, platform: platform.id, createdAt: new Date().toISOString(), done: false }, ...current]);
    setQueueEditId(id);
    setError("");
    setMessage("Saved to the post queue for " + platform.name + ".");
  }

  function loadQueueItem(item: QueueItem) {
    setDraftState(current => ({
      platform: item.platform,
      drafts: {
        ...current.drafts,
        [item.platform]: { ...(current.drafts[item.platform] ?? emptyContent()), caption: item.caption, hashtags: item.hashtags, thumbnail: item.thumbnail },
      },
    }));
    setDestinations(current => {
      const list = current.accounts[item.platform] ?? [];
      const match = list.find(entry => entry.id === item.destinationId);
      return { ...current, selected: { ...current.selected, [item.platform]: match ? match.id : "" } };
    });
    setSchedule(item.scheduledFor);
    setQueueEditId(item.id);
    setError("");
    setDestError("");
    setMessage("Loaded saved post for " + platformName(item.platform) + ". Change it, then save it again or use the queue buttons.");
  }

  async function copyQueueItem(item: QueueItem) {
    const text = queueFullText(item);
    if (!text) return;
    setQueueBusy(item.id);
    try {
      await invoke("write_clipboard", { text });
      if (mounted.current) {
        setError("");
        setMessage("Caption and hashtags for " + item.destinationName + " copied.");
      }
    } catch (reason) {
      if (mounted.current) setError(String(reason));
    } finally {
      if (mounted.current) setQueueBusy("");
    }
  }

  async function openQueueItem(item: QueueItem) {
    setQueueBusy(item.id);
    try {
      await invoke<string>("post_open_page", { platform: item.platform, url: item.destinationUrl || null });
      if (mounted.current) {
        setError("");
        setMessage(item.destinationName + " opened in your browser. Copy the post text and choose the video file.");
      }
    } catch (reason) {
      if (mounted.current) {
        setMessage("");
        setError(String(reason));
      }
    } finally {
      if (mounted.current) setQueueBusy("");
    }
  }

  function toggleQueueDone(item: QueueItem) {
    setQueue(current => current.map(entry => entry.id === item.id ? { ...entry, done: !entry.done } : entry));
    setMessage(item.done ? "Saved post moved back to open." : "Saved post marked as posted.");
  }

  function removeQueueItem(item: QueueItem) {
    setQueue(current => current.filter(entry => entry.id !== item.id));
    if (queueEditId === item.id) setQueueEditId("");
    setMessage("Saved post removed from the queue.");
  }

  function platformName(id: PlatformId) {
    return platforms.find(item => item.id === id)?.name ?? id;
  }

  function chooseDestination(id: string) {
    setDestinations(current => ({
      ...current,
      selected: { ...current.selected, [platform.id]: id },
    }));
    setMessage("");
  }

  function addDestination() {
    const name = destName.trim();
    const url = destUrl.trim();
    if (!name) {
      setDestError("Enter a name for the page or channel.");
      return;
    }
    if (name.length > 60) {
      setDestError("Use a shorter name (60 characters or less).");
      return;
    }
    const problem = linkProblem(url);
    if (problem) {
      setDestError(problem);
      return;
    }
    if (accounts.some(item => item.name.toLowerCase() === name.toLowerCase())) {
      setDestError("A page or channel with this name already exists for " + platform.name + ".");
      return;
    }
    if (accounts.length >= MAX_DESTINATIONS) {
      setDestError("You can save up to " + MAX_DESTINATIONS + " pages or channels for each platform.");
      return;
    }
    const id = newId();
    setDestinations(current => ({
      accounts: { ...current.accounts, [platform.id]: [...(current.accounts[platform.id] ?? []), { id, name, url }] },
      selected: { ...current.selected, [platform.id]: id },
    }));
    setDestName("");
    setDestUrl("");
    setDestError("");
    setMessage(name + " added. XEN opens this page when you choose it.");
  }

  function removeDestination() {
    if (!destination) return;
    setDestinations(current => ({
      accounts: { ...current.accounts, [platform.id]: (current.accounts[platform.id] ?? []).filter(item => item.id !== destination.id) },
      selected: { ...current.selected, [platform.id]: "" },
    }));
    setMessage(destination.name + " removed from " + platform.name + ".");
  }

  async function copyText() {
    if (!fullText) return;
    setBusy(true);
    try {
      await invoke("write_clipboard", { text: fullText });
      if (mounted.current) {
        setError("");
        setMessage("Caption and hashtags copied. Paste them in the platform page.");
      }
    } catch (reason) {
      if (mounted.current) {
        setMessage("");
        setError(String(reason));
      }
    } finally {
      if (mounted.current) setBusy(false);
    }
  }

  async function chooseThumbVideo() {
    setThumbError("");
    setThumbNotice("");
    try {
      const path = await invoke<string | null>("thumbnail_pick_video");
      if (path && mounted.current) setThumbVideo(path);
    } catch (reason) {
      if (mounted.current) setThumbError(String(reason));
    }
  }

  async function makeThumbFrame() {
    if (!thumbVideo) {
      setThumbError("Choose a video file first.");
      return;
    }
    const seconds = Number(thumbTime.trim());
    if (!Number.isFinite(seconds) || seconds < 0) {
      setThumbError("Enter the frame time in seconds, for example 1.5.");
      return;
    }
    if (seconds > 43200) {
      setThumbError("Choose a frame time of 12 hours or less.");
      return;
    }
    setThumbBusy(true);
    setThumbError("");
    setThumbNotice("");
    try {
      const result = await invoke<Thumbnail>("thumbnail_video_frame", { video: thumbVideo, timeMs: Math.round(seconds * 1000) });
      if (mounted.current) {
        setThumb(result);
        setContent({ thumbnail: result.path });
        setThumbNotice("Frame saved. Copy the path and choose that file in the upload page.");
      }
    } catch (reason) {
      if (mounted.current) setThumbError(String(reason));
    } finally {
      if (mounted.current) setThumbBusy(false);
    }
  }

  async function chooseThumbImage() {
    setThumbBusy(true);
    setThumbError("");
    setThumbNotice("");
    try {
      const result = await invoke<Thumbnail | null>("thumbnail_pick_image");
      if (result && mounted.current) {
        setThumb(result);
        setContent({ thumbnail: result.path });
        setThumbNotice("Image saved. Copy the path and choose that file in the upload page.");
      }
    } catch (reason) {
      if (mounted.current) setThumbError(String(reason));
    } finally {
      if (mounted.current) setThumbBusy(false);
    }
  }

  async function openPage() {
    setBusy(true);
    try {
      await invoke<string>("post_open_page", { platform: platform.id, url: destination?.url || null });
      if (mounted.current) {
        setError("");
        setMessage((destination ? destination.name : platform.name) + " opened in your browser. Sign in there, choose the video file and upload it.");
      }
    } catch (reason) {
      if (mounted.current) {
        setMessage("");
        setError(String(reason));
      }
    } finally {
      if (mounted.current) setBusy(false);
    }
  }

  return <section className="shell-page post-page" aria-labelledby="post-heading" hidden={!visible}>
    <div className="page-heading">
      <h1 id="post-heading" tabIndex={-1}>Post</h1>
    </div>
    <p className="post-intro muted">Pick the platform and the page or channel, write a title, description and tags, copy them, then open the upload page in your browser. You choose the video file and upload it there. Each platform keeps its own draft in the shared project state, and you can save posts to the local post queue with a reminder time.</p>
    {error && <p className="message error" role="alert">{error}</p>}
    {message && <p className="message notice" role="status">{message}</p>}
    <div className="post-layout">
      <div className="post-column">
        <section className="panel post-platforms" aria-labelledby="post-platform-heading">
          <h2 id="post-platform-heading">1. Pick a platform</h2>
          <div className="post-platform-grid" role="group" aria-label="Platform">
            {platforms.map(item => <button key={item.id} type="button" className="post-platform"
              aria-pressed={item.id === platform.id} onClick={() => select(item.id)}>
              <strong>{item.name}</strong>
              <small>{item.limit === null ? "No caption field" : item.limit.toLocaleString() + " characters"}</small>
            </button>)}
          </div>
          <p className="post-hint" role="note">{platform.name}: {platform.hint}</p>
          {platform.id === "facebook" && <div className="post-facebook" aria-labelledby="facebook-helper-heading">
            <h3 id="facebook-helper-heading">Facebook upload helper</h3>
            <ol>
              <li>Export a cookies.txt file from your normal browser with a cookies export extension (see COOKIES.md in the docs folder), then choose it in Settings. Check the cookies file for a Facebook sign-in here.</li>
              <li>Pick the Facebook Page under step 3, or add it with the Page link.</li>
              <li>Open the Facebook upload page and sign in there if the browser asks.</li>
              <li>Copy the caption, then paste it and choose the video file in Facebook.</li>
            </ol>
            <div className="post-actions">
              <button type="button" className="secondary" disabled={checkingCookies} onClick={() => void checkFacebookCookies()}>{checkingCookies ? "Checking cookies…" : "Check Facebook sign-in"}</button>
            </div>
            {cookieStatus && <p className={"post-cookie-status " + cookieStatus.state} role="status">{cookieStatus.detail}</p>}
            {cookieError && <p className="message error" role="alert">{cookieError}</p>}
            <p className="post-note muted">The Sign-in cookies file is used for downloads, for this check, and by XEN Assistant when it opens Chromium with your Facebook session. Use Post reels with Chromium in Assistant to pick or create a Page, upload the reel, and confirm before publishing.</p>
          </div>}
        </section>
        <section className="panel post-platforms" aria-labelledby="post-destination-heading">
          <h2 id="post-destination-heading">3. Post to a page or channel</h2>
          <p className="post-tags">{platform.id === "facebook"
            ? "One Facebook login can manage several Pages. Add each Page with its own name and link, then pick the Page to post as. XEN opens the link for the Page you pick."
            : platform.id === "youtube"
              ? "One Google account can own several YouTube channels. Add each channel with its own name and link, for example https://studio.youtube.com/channel/UC…/videos/upload, then pick the channel to post to."
              : "Optional. Add your pages or channels for " + platform.name + " with a name and link. XEN opens the link for the one you pick."}</p>
          <ul className="post-destinations" aria-label={"Pages or channels for " + platform.name}>
            <li><button type="button" className="post-destination" aria-pressed={!destination} onClick={() => chooseDestination("")}>
              <strong>Default {platform.name} page</strong>
              <small>Uses the standard {platform.name} upload page</small>
            </button></li>
            {accounts.map(item => <li key={item.id}><button type="button" className="post-destination" aria-pressed={destination?.id === item.id} onClick={() => chooseDestination(item.id)}>
              <strong>{item.name}</strong>
              <small>{item.url || "Uses the default " + platform.name + " upload page"}</small>
            </button></li>)}
          </ul>
          <form className="post-destination-form" onSubmit={event => { event.preventDefault(); addDestination(); }}>
            <label className="post-field">Page or channel name
              <input type="text" value={destName} maxLength={60} placeholder={platform.id === "facebook" ? "My Facebook Page" : platform.id === "youtube" ? "My YouTube channel" : "My page or channel"}
                onChange={event => { setDestName(event.target.value); setDestError(""); }} />
            </label>
            <label className="post-field">Page or channel link (optional)
              <input type="text" value={destUrl} maxLength={2048} placeholder={platform.id === "facebook" ? "https://www.facebook.com/YourPage" : platform.id === "youtube" ? "https://studio.youtube.com/channel/UC…/videos/upload" : "https://…"}
                onChange={event => { setDestUrl(event.target.value); setDestError(""); }} />
            </label>
            <div className="post-actions">
              <button type="submit" className="secondary" disabled={!destName.trim()}>Add page or channel</button>
              {destination && <button type="button" className="secondary" onClick={removeDestination}>Remove {destination.name}</button>}
            </div>
            {destError && <p className="message error" role="alert">{destError}</p>}
          </form>
          <p className="post-note muted">XEN checks that the link is an https page or channel link on that platform's own website before it opens it. Redirect, share and login links are refused.</p>
        </section>
        <section className="panel post-platforms post-thumbnail" aria-labelledby="post-thumbnail-heading">
          <h2 id="post-thumbnail-heading">Thumbnail (optional)</h2>
          <p className="post-tags">Use a frame from a video or an image file. Copy the thumbnail path, then choose that file in the upload page.</p>
          <div className="post-actions">
            <button type="button" className="secondary" disabled={thumbBusy} onClick={() => void chooseThumbVideo()}>Choose video…</button>
            {thumbVideo && <span className="post-video-path" title={thumbVideo}>{thumbVideo.split(/[\\/]/).pop()}</span>}
          </div>
          <label className="post-field">Frame time in seconds
            <input type="text" inputMode="decimal" value={thumbTime} disabled={thumbBusy}
              onChange={event => { setThumbTime(event.target.value); setThumbError(""); }} />
          </label>
          <div className="post-actions">
            <button type="button" className="secondary" disabled={thumbBusy || !thumbVideo} onClick={() => void makeThumbFrame()}>{thumbBusy ? "Making thumbnail…" : "Use this frame"}</button>
            <button type="button" className="secondary" disabled={thumbBusy} onClick={() => void chooseThumbImage()}>Choose image…</button>
          </div>
          {thumbError && <p className="message error" role="alert">{thumbError}</p>}
          {thumbNotice && <p role="status">{thumbNotice}</p>}
          <ThumbnailOutput thumbnail={thumb} pathOverride={draft.thumbnail} busy={thumbBusy} />
          {thumb && <ThumbnailComposer thumbnail={thumb} busy={thumbBusy} onSaved={result => {
            setThumb(result);
            setContent({ thumbnail: result.path });
            setThumbError("");
            setThumbNotice("Thumbnail with title saved. Copy the path and choose that file in the upload page.");
          }} />}
        </section>
        <PostPackageCheck platformId={platform.id} onCheck={setVideoCheck} />
      </div>
      <section className="panel post-composer" aria-labelledby="post-compose-heading">
        <h2 id="post-compose-heading">2. Write your post</h2>
        <p className="post-tags" role="status">Posting as: <strong>{destination ? destination.name : "Default " + platform.name + " page"}</strong></p>
        {videoVerdict && <div className={videoVerdict.fits ? "platform-warning fits" : "platform-warning warn"} role="status">
          <strong>{videoVerdict.fits ? "Video fits " + platform.name + "." : "Video check for " + platform.name + ":"}</strong>
          {!videoVerdict.fits && <ul>
            {videoVerdict.problems.map(problem => <li key={problem}>{problem}</li>)}
          </ul>}
          <p className="export-check-note">{videoVerdict.note}</p>
        </div>}
        <label className="post-field">Title
          <input type="text" value={draft.title} maxLength={MAX_TITLE} placeholder={"Write the title for " + platform.name + "..."}
            onChange={event => { setContent({ title: event.target.value }); setMessage(""); setDraftStatus(""); }} />
        </label>
        <label className="post-field">Description
          <textarea rows={5} value={draft.caption} placeholder={"Write the description for " + platform.name + "..."}
            onChange={event => { setContent({ caption: event.target.value }); setMessage(""); setDraftStatus(""); }} />
        </label>
        <label className="post-field">Tags
          <input type="text" value={draft.hashtags} placeholder="#shorts #travel #howto"
            onChange={event => { setContent({ hashtags: event.target.value }); setMessage(""); setDraftStatus(""); }} />
        </label>
        <p className="post-tags">{tags.length ? "Hashtags used: " + tags.join(" ") : "Add hashtags with or without the # sign. Duplicates are removed."}</p>
        <p className={over ? "post-counter over" : "post-counter"} role="status">
          {length.toLocaleString()} characters{platform.limit !== null ? " of " + platform.limit.toLocaleString() : " (no set limit)"}
          {over ? " · Remove " + (length - platform.limit!).toLocaleString() + " characters to fit " + platform.name + "." : platform.limit !== null ? " · Fits " + platform.name + "." : ""}
        </p>
        <div className="post-preview" aria-label="Post preview">
          <h3>Post text</h3>
          <p>{fullText || "Your caption and hashtags will appear here."}</p>
        </div>
        <div className="post-actions">
          <button type="button" className="primary" disabled={busy || !fullText} onClick={() => void copyText()}>Copy caption + hashtags</button>
          <button type="button" className="secondary" disabled={busy} onClick={() => void openPage()}>{platform.action}{destination ? " for " + destination.name : ""}</button>
        </div>
        <div className="post-actions">
          <button type="button" className="secondary" onClick={() => void saveDraftNow()}>Save {platform.name} draft to shared project</button>
          <button type="button" className="secondary" disabled={publishBusy || (!draft.title.trim() && !draft.caption.trim() && !draft.hashtags.trim())} onClick={() => void previewPublish()}>
            {publishBusy ? "Checking connector..." : "Preview publish with XEN"}
          </button>
        </div>
        {draftStatus && <p role="status">{draftStatus}</p>}
        {publishPreview && <div className="panel asset-action-preview" role="dialog" aria-label="Publish preview">
          <h3>{publishPreview.title}</h3>
          <p>{publishPreview.summary}</p>
          {publishPreview.warning && <p className="message error" role="alert">{publishPreview.warning}</p>}
          <p className="muted">No job runs and no request is sent while the platform connector is not built.</p>
          <button type="button" className="secondary" onClick={() => setPublishPreview(null)}>Close</button>
        </div>}
        <label className="post-field">Remind me to post (optional)
          <input type="datetime-local" value={schedule} onChange={event => { setSchedule(event.target.value); setMessage(""); }} />
        </label>
        <div className="post-actions">
          <button type="button" className="secondary" disabled={!fullText} onClick={() => saveToQueue()}>{queueEditId ? "Update saved post" : "Save to post queue"}</button>
          {queueEditId && <button type="button" className="secondary" onClick={() => { setQueueEditId(""); setSchedule(""); setMessage("Editing a new post."); }}>Start new saved post</button>}
        </div>
        <p className="post-note muted">The page opens in your default browser. Sign in there and choose the video file. For Facebook Reels, XEN Assistant can open Chromium with your session, prepare the upload, and ask for your confirmation before publishing.</p>
      </section>
    </div>
    <section className="panel post-queue" aria-labelledby="post-queue-heading">
      <h2 id="post-queue-heading">Post queue</h2>
      <p className="post-tags">Saved post drafts stay on this computer. Load one to edit it, then copy the text and open the upload page. A reminder time shows a notice here when it is due.</p>
      {dueItems.length > 0 && <p className="message notice" role="status">{dueItems.length} saved {dueItems.length === 1 ? "post is" : "posts are"} due to post now.</p>}
      {queue.length === 0
        ? <p className="post-tags">No saved posts yet. Write a post and choose Save to post queue.</p>
        : <ul className="post-queue-list" aria-label="Saved posts">
          {queue.map(item => {
            const scheduled = item.scheduledFor ? new Date(item.scheduledFor) : null;
            const due = !item.done && scheduled !== null && scheduled.getTime() <= now;
            const itemPlatform = platforms.find(entry => entry.id === item.platform);
            const itemText = queueFullText(item);
            return <li key={item.id} className={(item.done ? "post-queue-item done" : "post-queue-item") + (queueEditId === item.id ? " editing" : "")}>
              <div className="post-queue-head">
                <strong>{itemPlatform?.name ?? item.platform} · {item.destinationName}</strong>
                <span className={due ? "post-queue-when due" : "post-queue-when"}>
                  {item.done ? "Posted" : due ? "Due now" : scheduled ? "Reminder: " + scheduled.toLocaleString() : "No reminder"}
                </span>
              </div>
              <p className="post-queue-text">{itemText || "No caption text."}</p>
              {item.thumbnail && <p className="post-queue-thumb" title={item.thumbnail}>Thumbnail: {item.thumbnail.split(/[\\/]/).pop()}</p>}
              <div className="post-actions">
                <button type="button" className="secondary" onClick={() => loadQueueItem(item)}>Load</button>
                <button type="button" className="secondary" disabled={queueBusy === item.id || !itemText} onClick={() => void copyQueueItem(item)}>Copy text</button>
                <button type="button" className="secondary" disabled={queueBusy === item.id} onClick={() => void openQueueItem(item)}>{itemPlatform?.action ?? "Open upload page"}</button>
                <button type="button" className="secondary" onClick={() => toggleQueueDone(item)}>{item.done ? "Move back to open" : "Mark as posted"}</button>
                <button type="button" className="secondary" onClick={() => removeQueueItem(item)}>Remove</button>
              </div>
            </li>;
          })}
        </ul>}
    </section>
  </section>;
}
