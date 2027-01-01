"""Verify the bundled XEN asset library: hashes, dimensions, audio signal and video streams."""
import hashlib
import json
import subprocess
import sys
import wave
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
LIB = ROOT / "assets" / "library"
MANIFEST = ROOT / "assets" / "library-manifest.json"
FFPROBE = ROOT / "tools" / "ffprobe.exe"


def main() -> int:
    data = json.loads(MANIFEST.read_text(encoding="utf-8"))
    errors = []
    ids = set()
    kinds = {}
    total_bytes = 0
    for asset in data["assets"]:
        aid = asset["id"]
        if aid in ids:
            errors.append(f"duplicate id {aid}")
        ids.add(aid)
        kinds[asset["kind"]] = kinds.get(asset["kind"], 0) + 1
        if asset["kind"] == "tool":
            if not asset.get("toolTarget"):
                errors.append(f"{aid}: missing toolTarget")
            continue
        path = LIB / asset["file"]
        if not path.is_file():
            errors.append(f"{aid}: missing file")
            continue
        blob = path.read_bytes()
        total_bytes += len(blob)
        if hashlib.sha256(blob).hexdigest() != asset["sha256"]:
            errors.append(f"{aid}: hash mismatch")
        if len(blob) != asset["bytes"]:
            errors.append(f"{aid}: size mismatch")
        if asset["kind"] == "image":
            try:
                with Image.open(path) as image:
                    image.load()
                    if image.size != (asset["width"], asset["height"]):
                        errors.append(f"{aid}: wrong image dimensions {image.size}")
                    rgba = np.asarray(image.convert("RGBA"), dtype=np.float32)
                    alpha_std = float(rgba[..., 3].std())
                    sample = rgba[..., :3]
                    # Fully transparent overlays carry their content in the alpha channel.
                    if alpha_std >= 1.0:
                        if float(rgba[..., 3].max()) < 8:
                            errors.append(f"{aid}: empty transparent overlay")
                    else:
                        if float(sample.std()) < 1.0:
                            errors.append(f"{aid}: flat or empty image")
                        if float(sample.mean()) < 1.0 and "black" not in aid:
                            errors.append(f"{aid}: almost black image")
            except Exception as exc:
                errors.append(f"{aid}: image decode failed: {exc}")
        elif asset["kind"] == "audio":
            try:
                with wave.open(str(path), "rb") as wav:
                    frames = wav.getnframes()
                    rate = wav.getframerate()
                    channels = wav.getnchannels()
                    width = wav.getsampwidth()
                    if frames < int(rate * 0.03):
                        errors.append(f"{aid}: audio too short")
                    if abs(int(asset["durationMs"]) - round(frames / rate * 1000)) > 250:
                        errors.append(f"{aid}: audio duration mismatch")
                    raw = wav.readframes(frames)
                if width != 2:
                    errors.append(f"{aid}: unexpected sample width {width}")
                signal = np.frombuffer(raw, dtype="<i2").astype(np.float32) / 32768.0
                if len(signal) == 0 or float(np.sqrt(np.mean(signal * signal))) < 0.005:
                    errors.append(f"{aid}: silent audio")
                if float(np.max(np.abs(signal))) > 1.0:
                    errors.append(f"{aid}: audio clipping")
            except Exception as exc:
                errors.append(f"{aid}: audio check failed: {exc}")
        elif asset["kind"] == "video":
            result = subprocess.run(
                [str(FFPROBE), "-v", "error", "-select_streams", "v:0", "-show_entries",
                 "stream=codec_name,width,height,nb_frames,avg_frame_rate:format=duration", "-of", "json", str(path)],
                capture_output=True, text=True)
            try:
                probe = json.loads(result.stdout)
                stream = probe["streams"][0]
                duration = float(probe["format"]["duration"])
                if stream["codec_name"] != "h264":
                    errors.append(f"{aid}: video codec {stream['codec_name']}")
                if (stream["width"], stream["height"]) != (asset["width"], asset["height"]):
                    errors.append(f"{aid}: video dimensions mismatch")
                if duration < 2.0:
                    errors.append(f"{aid}: video too short")
                frames = int(stream.get("nb_frames") or 0)
                if frames < 30:
                    errors.append(f"{aid}: too few frames")
            except Exception as exc:
                errors.append(f"{aid}: video probe failed: {exc} {result.stderr[:120]}")
    print(json.dumps({
        "manifest_total": data["total"], "checked": len(data["assets"]), "items": len(ids),
        "kinds": kinds, "counts": data["counts"], "bytes": total_bytes,
        "megabytes": round(total_bytes / 1024 / 1024, 1), "errors": len(errors),
    }, indent=2))
    for error in errors[:40]:
        print("ERROR:", error)
    return 1 if errors or len(ids) != data["total"] else 0


if __name__ == "__main__":
    sys.exit(main())
