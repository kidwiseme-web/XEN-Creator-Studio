export type Mode = "best" | "mp4" | "mp3" | "m4a";
export type Phase = "Queued" | "Analyzing" | "Downloading" | "Processing" | "Completed" | "Failed" | "Cancelled" | "Interrupted";
export type Update = { phase: string; downloaded: number | null; total: number | null; estimate?: boolean; speed: number | null };
export type Job = {
  id: string;
  url: string;
  mode: Mode;
  height: number | null;
  destination: string;
  phase: Phase;
  title?: string;
  platform?: string;
  duration?: number | null;
  error?: string;
  progress?: Update;
};

export const MAX_JOBS = 100;
export const CONFIRM_ABOVE = 10;
const transitions: Record<Phase, Phase[]> = {
  Queued: ["Analyzing", "Downloading", "Cancelled"],
  Analyzing: ["Downloading", "Failed", "Cancelled"],
  Downloading: ["Processing", "Completed", "Failed", "Cancelled"],
  Processing: ["Completed", "Failed", "Cancelled"],
  Completed: [],
  Failed: ["Queued"],
  Cancelled: ["Queued"],
  Interrupted: ["Queued"],
};

export function changePhase(job: Job, phase: Phase, patch: Partial<Job> = {}): Job {
  if (phase !== job.phase && !transitions[job.phase].includes(phase)) return job;
  return { ...job, ...patch, phase };
}

export function nextJob(jobs: Job[], running: boolean, busy: boolean) {
  return running && !busy ? jobs.find(job => job.phase === "Queued") : undefined;
}

export function reservesUrl(job: Job) {
  return job.phase === "Queued" || job.phase === "Analyzing" || job.phase === "Downloading" || job.phase === "Processing";
}

export function retryJob(jobs: Job[], id: string) {
  const target = jobs.find(job => job.id === id);
  if (!target || !["Failed", "Cancelled", "Interrupted"].includes(target.phase)) return jobs;
  if (jobs.some(job => job.url === target.url && reservesUrl(job))) return jobs;
  return [...jobs.filter(job => job.id !== id), changePhase(target, "Queued", { error: undefined, progress: undefined })];
}

export function isPlaylistLink(input: string) {
  try {
    const url = new URL(input.trim());
    return url.protocol === "https:" && !url.port && !url.username && !url.password
      && ["youtube.com", "www.youtube.com", "m.youtube.com", "music.youtube.com"].includes(url.hostname)
      && url.pathname === "/playlist";
  } catch {
    return false;
  }
}

export function parseBatch(text: string, existing: Iterable<string>, capacity = MAX_JOBS) {
  const seen = new Set(existing);
  const accepted: string[] = [];
  let invalid = 0;
  let duplicates = 0;
  let overflow = 0;
  for (const line of text.split(/\r\n|\n|\r/)) {
    const input = line.trim();
    if (!input) continue;
    let url: URL;
    try {
      if (input.length > 8192 || /[\u0000-\u0020\u007f]/.test(input) || !/^https:\/\//i.test(input)) throw Error();
      url = new URL(input);
      if (url.protocol !== "https:" || url.port || url.username || url.password) throw Error();
      url.hash = "";
    } catch {
      invalid++;
      continue;
    }
    if (seen.has(url.href)) duplicates++;
    else {
      seen.add(url.href);
      if (accepted.length < capacity) accepted.push(url.href);
      else overflow++;
    }
  }
  return { accepted, invalid, duplicates, overflow };
}
