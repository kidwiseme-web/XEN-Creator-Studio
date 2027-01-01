import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

export type Thumbnail = {
  path: string;
  preview: string;
  width: number | null;
  height: number | null;
  bytes: number;
  source: string;
};

function sizeText(bytes: number) {
  if (bytes >= 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + " MB";
  if (bytes >= 1024) return Math.round(bytes / 1024) + " KB";
  return bytes + " bytes";
}

function sourceLabel(source: string) {
  if (source === "image") return "Custom image";
  if (source === "overlay") return "Title overlay";
  return "Video frame";
}

function fileName(path: string) {
  return path.split(/[\\/]/).pop() ?? "";
}

export function ThumbnailOutput({ thumbnail, pathOverride, busy }: {
  thumbnail: Thumbnail | null;
  pathOverride?: string;
  busy?: boolean;
}) {
  const [notice, setNotice] = useState("");
  const [error, setError] = useState("");
  const path = thumbnail?.path ?? pathOverride ?? "";
  if (!path && !thumbnail) return null;

  async function copyPath() {
    if (!path) return;
    setNotice("");
    setError("");
    try {
      await invoke("write_clipboard", { text: path });
      setNotice("Thumbnail path copied. Paste it in the upload page when it asks for a thumbnail file.");
    } catch (reason) {
      setError(String(reason));
    }
  }

  return <div className="thumbnail-output">
    {thumbnail?.preview && <img className="thumbnail-preview" src={thumbnail.preview} alt="Thumbnail preview" />}
    <div className="thumbnail-details">
      {thumbnail && <p className="thumbnail-meta">
        {sourceLabel(thumbnail.source)}
        {thumbnail.width && thumbnail.height ? ` · ${thumbnail.width} × ${thumbnail.height}` : ""}
        {thumbnail.bytes ? ` · ${sizeText(thumbnail.bytes)}` : ""}
      </p>}
      <label className="post-field thumbnail-path">Thumbnail file
        <input type="text" readOnly value={path} aria-label="Thumbnail file path" onFocus={event => event.currentTarget.select()} />
      </label>
      <div className="post-actions">
        <button type="button" className="secondary" disabled={busy || !path} onClick={() => void copyPath()}>Copy thumbnail path</button>
      </div>
      {notice && <p role="status">{notice}</p>}
      {error && <p className="message error" role="alert">{error}</p>}
    </div>
  </div>;
}

type OverlayPosition = "bottom" | "center" | "top";
type OverlayColor = "yellow" | "white";

function wrapText(context: CanvasRenderingContext2D, text: string, maxWidth: number) {
  const words = text.split(/\s+/).filter(Boolean);
  const lines: string[] = [];
  let line = "";
  for (const word of words) {
    const next = line ? line + " " + word : word;
    if (line && context.measureText(next).width > maxWidth) {
      lines.push(line);
      line = word;
    } else {
      line = next;
    }
  }
  if (line) lines.push(line);
  return lines;
}

function drawOverlay(board: HTMLCanvasElement, image: HTMLImageElement, title: string, position: OverlayPosition, color: OverlayColor) {
  const width = Math.min(1280, image.naturalWidth || 1280);
  const height = Math.max(1, Math.round(width * (image.naturalHeight || 720) / (image.naturalWidth || 1280)));
  board.width = width;
  board.height = height;
  const context = board.getContext("2d");
  if (!context) return;
  context.drawImage(image, 0, 0, width, height);
  const text = title.trim().replace(/\s+/g, " ").slice(0, 80);
  if (!text) return;
  const maxWidth = width * 0.9;
  const family = '"Segoe UI", Arial, sans-serif';
  let size = Math.round(width / 12);
  let lines: string[] = [];
  for (; size >= 26; size -= 4) {
    context.font = `800 ${size}px ${family}`;
    lines = wrapText(context, text, maxWidth);
    if (lines.length <= 3) break;
  }
  const lineHeight = Math.round(size * 1.15);
  const margin = Math.max(18, Math.round(height * 0.06));
  const block = lines.length * lineHeight;
  let top = position === "top" ? margin : position === "center" ? Math.round((height - block) / 2) : height - margin - block;
  top = Math.max(0, Math.min(height - block, top));
  context.textAlign = "center";
  context.textBaseline = "top";
  context.lineJoin = "round";
  context.lineWidth = Math.max(4, Math.round(size / 6));
  context.strokeStyle = "rgba(0, 0, 0, .92)";
  context.fillStyle = color === "white" ? "#ffffff" : "#ffe14d";
  context.shadowColor = "rgba(0, 0, 0, .6)";
  context.shadowBlur = Math.round(size / 4);
  context.shadowOffsetY = Math.max(2, Math.round(size / 16));
  lines.forEach((line, index) => {
    const y = top + index * lineHeight;
    context.strokeText(line, width / 2, y, maxWidth);
    context.fillText(line, width / 2, y, maxWidth);
  });
}

/** Draw a title on the thumbnail and save it as a new PNG file next to the other thumbnails. */
export function ThumbnailComposer({ thumbnail, busy, onSaved }: {
  thumbnail: Thumbnail | null;
  busy?: boolean;
  onSaved: (thumbnail: Thumbnail) => void;
}) {
  const [baseSource, setBaseSource] = useState(thumbnail?.preview ?? "");
  const [loaded, setLoaded] = useState<HTMLImageElement | null>(null);
  const [title, setTitle] = useState("");
  const [position, setPosition] = useState<OverlayPosition>("bottom");
  const [color, setColor] = useState<OverlayColor>("yellow");
  const [preview, setPreview] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    const path = thumbnail?.path ?? "";
    if (thumbnail?.preview && !fileName(path).startsWith("overlay-")) {
      setBaseSource(thumbnail.preview);
    }
  }, [thumbnail?.path, thumbnail?.preview]);

  useEffect(() => {
    setLoaded(null);
    setPreview("");
    setError("");
    if (!baseSource) return;
    let live = true;
    const element = new Image();
    element.onload = () => { if (live) setLoaded(element); };
    element.onerror = () => { if (live) setError("The thumbnail preview could not be loaded."); };
    element.src = baseSource;
    return () => { live = false; };
  }, [baseSource]);

  useEffect(() => {
    if (!loaded) return;
    const board = document.createElement("canvas");
    try {
      drawOverlay(board, loaded, title, position, color);
      setPreview(board.toDataURL("image/png"));
    } catch {
      setError("Could not draw the title on this thumbnail. Try a smaller image.");
    }
  }, [loaded, title, position, color]);

  if (!thumbnail) return null;
  if (!thumbnail.preview) return <p className="muted">This thumbnail is too large to preview. Import a smaller image to add a title.</p>;

  async function save() {
    if (!preview) return;
    setSaving(true);
    setError("");
    setNotice("");
    try {
      const stem = fileName(thumbnail!.path).replace(/\.[^.]+$/, "") || "thumbnail";
      const result = await invoke<Thumbnail>("thumbnail_save_overlay", { image: preview, name: stem });
      setNotice("Thumbnail with title saved.");
      onSaved(result);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setSaving(false);
    }
  }

  return <details className="panel thumb-composer">
    <summary>Title on thumbnail and feed preview</summary>
    <label className="post-field">Title text (up to 80 characters)
      <input type="text" value={title} maxLength={80} disabled={saving || busy}
        placeholder="Add a short, clear title"
        onChange={event => { setTitle(event.target.value); setNotice(""); }} />
    </label>
    <div className="studio-caption-actions">
      <label>Position <select value={position} disabled={saving || busy} onChange={event => setPosition(event.target.value as OverlayPosition)}>
        <option value="bottom">Bottom</option><option value="center">Center</option><option value="top">Top</option>
      </select></label>
      <label>Color <select value={color} disabled={saving || busy} onChange={event => setColor(event.target.value as OverlayColor)}>
        <option value="yellow">Yellow</option><option value="white">White</option>
      </select></label>
    </div>
    {preview && <img className="thumb-composer-preview" src={preview} alt="Thumbnail with title preview" />}
    {preview && <div className="thumb-feed-previews" aria-label="Feed size previews">
      <figure>
        <img src={preview} alt="Feed preview at large thumbnail size" width={360} height={203} />
        <figcaption>Feed · 360 × 203</figcaption>
      </figure>
      <figure>
        <img src={preview} alt="Feed preview at small thumbnail size" width={168} height={94} />
        <figcaption>Side · 168 × 94</figcaption>
      </figure>
    </div>}
    <div className="post-actions">
      <button type="button" className="secondary" disabled={saving || busy || !preview || !title.trim()} onClick={() => void save()}>
        {saving ? "Saving thumbnail…" : "Save thumbnail with title"}
      </button>
    </div>
    {error && <p className="message error" role="alert">{error}</p>}
    {notice && <p role="status">{notice}</p>}
  </details>;
}
