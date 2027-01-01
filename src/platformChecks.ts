export type PlatformId = "youtube" | "tiktok" | "instagram" | "facebook" | "threads" | "x" | "snapchat" | "linkedin";

export type VideoCheck = {
  path: string;
  name: string;
  width: number;
  height: number;
  durationMs: number;
  bytes: number;
  videoCodec: string;
  audioCodec: string | null;
};

export type Rule = {
  id: PlatformId;
  name: string;
  minMs: number;
  maxMs: number;
  maxBytes: number;
  minBytes?: number;
  vertical: boolean;
  note: string;
};

// Common limits checked in December 2026. Platform rules change, so show them as guidance.
export const rules: Rule[] = [
  { id: "youtube", name: "YouTube", minMs: 1000, maxMs: 12 * 3600 * 1000, maxBytes: 256 * 1024 ** 3, vertical: false, note: "Shorts need square or vertical video, up to 3 minutes. Unverified accounts can upload up to 15 minutes." },
  { id: "tiktok", name: "TikTok", minMs: 3000, maxMs: 60 * 60 * 1000, maxBytes: 10 * 1024 ** 3, vertical: false, note: "9:16 vertical fills the screen. Some accounts allow shorter videos only." },
  { id: "instagram", name: "Instagram Reels", minMs: 3000, maxMs: 20 * 60 * 1000, maxBytes: 4 * 1024 ** 3, vertical: true, note: "9:16 vertical is recommended. Over 3 minutes is not recommended for new audiences." },
  { id: "facebook", name: "Facebook", minMs: 1000, maxMs: 240 * 60 * 1000, maxBytes: 4 * 1024 ** 3, vertical: false, note: "Reels fill the player with 9:16 vertical video. Pages can post long videos." },
  { id: "threads", name: "Threads", minMs: 1000, maxMs: 5 * 60 * 1000, maxBytes: 1024 ** 3, vertical: false, note: "Up to 5 minutes. 9:16 vertical is recommended." },
  { id: "x", name: "X", minMs: 500, maxMs: 140 * 1000, maxBytes: 512 * 1024 ** 2, vertical: false, note: "Without a subscription: up to 140 seconds and 512 MB. Premium accounts can post longer videos." },
  { id: "snapchat", name: "Snapchat Spotlight", minMs: 5000, maxMs: 5 * 60 * 1000, maxBytes: 1024 ** 3, vertical: true, note: "Vertical video, 5 seconds or longer." },
  { id: "linkedin", name: "LinkedIn", minMs: 3000, maxMs: 15 * 60 * 1000, minBytes: 75 * 1024, maxBytes: 5 * 1024 ** 3, vertical: false, note: "3 seconds to 15 minutes on a desktop." },
];

export type VideoShape = Pick<VideoCheck, "width" | "height" | "durationMs" | "bytes">;

export type Verdict = { id: PlatformId; name: string; fits: boolean; problems: string[]; note: string };

export function durationText(ms: number) {
  const total = Math.round(ms / 1000);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  return hours > 0 ? `${hours}:${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}` : `${minutes}:${String(seconds).padStart(2, "0")}`;
}

export function sizeText(bytes: number) {
  if (bytes >= 1024 ** 3) return (bytes / 1024 ** 3).toFixed(2) + " GB";
  if (bytes >= 1024 ** 2) return (bytes / 1024 ** 2).toFixed(1) + " MB";
  if (bytes >= 1024) return Math.round(bytes / 1024) + " KB";
  return bytes + " bytes";
}

export function shapeText(width: number, height: number) {
  const ratio = width / height;
  if (ratio <= 0.62) return "vertical 9:16";
  if (ratio < 0.95) return "portrait";
  if (ratio <= 1.05) return "square";
  return "wide 16:9";
}

function checkRule(rule: Rule, video: VideoShape): Verdict {
  const ratio = video.width / video.height;
  const problems: string[] = [];
  if (video.durationMs < rule.minMs) problems.push(`Too short: ${durationText(video.durationMs)}. The minimum is ${durationText(rule.minMs)}.`);
  if (video.durationMs > rule.maxMs) problems.push(`Too long: ${durationText(video.durationMs)}. The limit is ${durationText(rule.maxMs)}.`);
  if (video.bytes > rule.maxBytes) problems.push(`File is ${sizeText(video.bytes)}. The limit is ${sizeText(rule.maxBytes)}.`);
  if (rule.minBytes && video.bytes < rule.minBytes) problems.push(`File is ${sizeText(video.bytes)}. The minimum is ${sizeText(rule.minBytes)}.`);
  if (rule.vertical && ratio > 0.7) problems.push(`This video is ${shapeText(video.width, video.height)} (${video.width} × ${video.height}). Export a 9:16 vertical video in Studio for this platform.`);
  const note = rule.id === "youtube" && ratio <= 1.05 && video.durationMs <= 180000 ? "This vertical or square video is under 3 minutes, so it can post as a YouTube Short." : rule.note;
  return { id: rule.id, name: rule.name, fits: problems.length === 0, problems, note };
}

export function checkVideo(video: VideoCheck): Verdict[] {
  return rules.map(rule => checkRule(rule, video));
}

export function checkPlatform(id: PlatformId, video: VideoShape): Verdict {
  const rule = rules.find(item => item.id === id) ?? rules[0];
  return checkRule(rule, video);
}

const presetSizes: Record<string, [number, number] | null> = {
  h264Mp4: null,
  widescreen: [1920, 1080],
  vertical: [1080, 1920],
  portrait: [1080, 1350],
  square: [1080, 1080],
};

/** Estimate the export shape, duration and file size from the selected clip and the export preset. */
export function estimateExport(media: { bytes: number; durationUs: number; width: number; height: number }, preset: string, durationUs: number): VideoShape | null {
  if (!media.width || !media.height || !media.durationUs || durationUs <= 0) return null;
  const fixed = presetSizes[preset] ?? null;
  const width = fixed ? fixed[0] : media.width;
  const height = fixed ? fixed[1] : media.height;
  const seconds = durationUs / 1_000_000;
  const sourceSeconds = media.durationUs / 1_000_000;
  const pixelRatio = fixed ? (width * height) / (media.width * media.height) : 1;
  const bytes = Math.max(0, Math.round(media.bytes * (seconds / sourceSeconds) * pixelRatio));
  return { width, height, durationMs: Math.round(seconds * 1000), bytes };
}
