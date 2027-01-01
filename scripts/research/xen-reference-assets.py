"""Inventory and fully decode the two owner-supplied WebP reference sets."""
import argparse
import hashlib
import io
import json
import re
import stat
import tempfile
import unicodedata
import zipfile
from collections import Counter
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps

MAX_ARCHIVE = 8 * 1024 * 1024
MAX_ENTRY = 2 * 1024 * 1024
MAX_TOTAL = 16 * 1024 * 1024
MAX_PIXELS = 16_000_000
SAFE_NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")
WEBSITE_CATEGORIES = ("portfolio", "application", "restaurant", "dashboard",
                      "blog", "documentation", "ecommerce", "agency",
                      "link-in-bio", "email")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def archive_entries(archive):
    entries = archive.infolist()
    if not 1 <= len(entries) <= 64 or sum(i.file_size for i in entries) > MAX_TOTAL:
        raise ValueError("Archive exceeds entry or expanded-size limit")
    seen = set()
    for entry in entries:
        path = entry.orig_filename
        parts = path.split("/")
        key = unicodedata.normalize("NFC", path).casefold()
        mode = entry.external_attr >> 16
        dos_attrs = entry.external_attr & 0xFFFF
        if (len(parts) < 2 or not all(SAFE_NAME.fullmatch(part) for part in parts)
                or any(part.endswith(".") or part.split(".")[0].upper()
                       in {"CON", "PRN", "AUX", "NUL", *[f"{stem}{i}" for stem in ("COM", "LPT") for i in range(1, 10)]}
                       for part in parts)
                or key in seen or path != entry.filename or entry.is_dir()
                or stat.S_IFMT(mode) not in {0, stat.S_IFREG}
                or dos_attrs & 0x400 or entry.flag_bits & 1
                or entry.compress_type not in {zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED}
                or not 1 <= entry.file_size <= MAX_ENTRY
                or entry.compress_size < 1
                or entry.file_size > 120 * entry.compress_size
                or not parts[-1].lower().endswith(".webp")):
            raise ValueError(f"Disallowed archive entry {path!r}")
        seen.add(key)
    return entries


def classification(entry, group):
    filename = entry.filename.rsplit("/", 1)[-1]
    if group == "automation":
        category = entry.filename.split("/")[-2]
        if category not in {"bots", "skills", "workflows"}:
            raise ValueError(f"Unexpected automation category {category}")
        slug = filename.removesuffix(".webp")
        if not slug.startswith(category.removesuffix("s") + "-"):
            raise ValueError(f"Filename does not match category {filename}")
        return category, slug, slug.split("-", 2)[-1].replace("-", " ").title(), None
    match = re.fullmatch(r"t(0[1-9]|10)-([a-z0-9-]+)\.webp", filename)
    if not match:
        raise ValueError(f"Unexpected website filename {filename}")
    category = WEBSITE_CATEGORIES[int(match[1]) - 1]
    return "websites", "website-" + match[1] + "-" + match[2], match[2].replace("-", " ").title(), category


def decode(raw):
    if (not raw.startswith(b"RIFF") or raw[8:12] != b"WEBP"
            or int.from_bytes(raw[4:8], "little") + 8 != len(raw)):
        raise ValueError("Invalid WebP signature")
    with Image.open(io.BytesIO(raw), formats=["WEBP"]) as source:
        if source.width * source.height > MAX_PIXELS or source.n_frames != 1:
            raise ValueError("Unsupported image dimensions or animation")
        source.load()
        rgba = source.convert("RGBA")
        gray = rgba.convert("L").resize((9, 8), Image.Resampling.LANCZOS)
        values = gray.tobytes()
        fingerprint = 0
        for y in range(8):
            for x in range(8):
                fingerprint = (fingerprint << 1) | (values[9*y+x] > values[9*y+x+1])
        metadata = {
            "width": source.width, "height": source.height,
            "aspectRatio": round(source.width / source.height, 6),
            "mode": source.mode, "transparency": rgba.getchannel("A").getextrema()[0] < 255,
            "iccProfileSha256": digest(source.info["icc_profile"]) if source.info.get("icc_profile") else None,
            "completeDecode": True,
        }
        return rgba, metadata, fingerprint


def inspect(path, group, root):
    if not path.is_file() or path.stat().st_size > MAX_ARCHIVE:
        raise ValueError("Archive exceeds compressed-size limit or is unavailable")
    data = path.read_bytes()
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        entries = archive_entries(archive)
        rows = []
        for entry in entries:
            category, slug, label, website_category = classification(entry, group)
            with archive.open(entry) as stream:
                raw = stream.read(MAX_ENTRY + 1)
            if len(raw) != entry.file_size:
                raise ValueError(f"Unexpected expanded size for {entry.filename}")
            image, metadata, fingerprint = decode(raw)
            key = f"xen-reference.{category}.{slug}"
            relative = Path("originals") / category / Path(entry.filename).name
            target = root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as copy:
                copy.write(raw)
            row = {
                "id": key, "displayName": label, "category": category,
                "websiteCategory": website_category, "originalArchive": path.name,
                "originalPath": entry.filename, "originalFilename": Path(entry.filename).name,
                "currentFilename": target.name, "location": relative.as_posix(),
                "format": "webp", "bytes": len(raw), "compressedBytes": entry.compress_size,
                "sha256": digest(raw), "dhash64": f"{fingerprint:016x}", **metadata,
                "role": "ownerReference", "templateId": None,
                "intendedUsage": "future gallery presentation reference",
                "ownershipStatus": "ownerSupplied", "licensingStatus": "redistributionUnverified",
                "qualification": "technicalDecodePassed", "releaseEligible": False,
            }
            image.thumbnail((274, 152), Image.Resampling.LANCZOS)
            rows.append((row, image))
    return {
        "name": path.name, "sha256": digest(data), "archiveBytes": len(data),
        "entries": len(entries), "expandedBytes": sum(entry.file_size for entry in entries),
    }, rows


def contact_sheet(root, category, entries):
    font = ImageFont.load_default(size=14)
    cell_width, cell_height = 286, 180
    canvas = Image.new("RGB", (cell_width*4, cell_height*((len(entries)+3)//4)), "#121b29")
    draw = ImageDraw.Draw(canvas)
    for position, (row, image) in enumerate(entries):
        x = (position % 4) * cell_width
        y = (position // 4) * cell_height
        preview = ImageOps.contain(image, (cell_width - 12, cell_height - 28))
        canvas.paste(preview, (x + (cell_width - preview.width)//2, y + 4), preview)
        draw.text((x + 7, y + cell_height - 23), row["originalFilename"], fill="white", font=font)
    canvas.save(root / f"contact-{category}.png")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--automation", required=True, type=Path)
    parser.add_argument("--websites", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    if output.exists():
        raise FileExistsError(output)
    with tempfile.TemporaryDirectory(prefix=".xen-audit-", dir=output.parent) as scratch:
        root = Path(scratch) / "qualified"
        root.mkdir()
        archives = []
        entries = []
        for source, group in [(args.automation, "automation"), (args.websites, "websites")]:
            archive, rows = inspect(source, group, root)
            archives.append(archive)
            entries.extend(rows)
        ids = [row["id"] for row, _ in entries]
        if len(ids) != len(set(ids)):
            raise ValueError("Asset identifiers must be unique")
        exact = Counter(row["sha256"] for row, _ in entries)
        categories = Counter(row["category"] for row, _ in entries)
        near = []
        for index, (left, _) in enumerate(entries):
            left["exactDuplicate"] = exact[left["sha256"]] > 1
            for right, _ in entries[index+1:]:
                distance = (int(left["dhash64"], 16) ^ int(right["dhash64"], 16)).bit_count()
                if distance <= 5:
                    near.append({"left": left["id"], "right": right["id"], "distance": distance})
        for category in categories:
            contact_sheet(root, category, [(row, image) for row, image in entries if row["category"] == category])
        registry = {
            "schemaVersion": 1, "archives": archives, "assetCount": len(entries),
            "categories": dict(categories), "nearDuplicateCandidates": near,
            "assets": [row for row, _ in entries],
        }
        (root / "asset-registry.json").write_text(json.dumps(registry, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        root.rename(output)
    print(json.dumps({"categories": dict(categories), "archives": archives,
                      "duplicateEntries": sum(n for n in exact.values() if n > 1),
                      "nearDuplicateCandidates": len(near)}))


if __name__ == "__main__":
    main()
