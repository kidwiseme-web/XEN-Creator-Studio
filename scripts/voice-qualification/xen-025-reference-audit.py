import hashlib
import json
import re
import stat
import sys
import tempfile
from pathlib import Path, PurePosixPath
from zipfile import ZipFile


def inspect(source, root):
    with source.open("rb") as stream:
        archive_hash = hashlib.file_digest(stream, "sha256").hexdigest()
    folder = Path(tempfile.mkdtemp(prefix="voice-audit-", dir=root))
    staged = folder / "recordings"
    staged.mkdir()
    entries = []
    unique = {}
    names = set()
    with ZipFile(source) as archive:
        members = archive.infolist()
        if len(members) > 500 or sum(item.file_size for item in members) > 128 * 1024**2:
            raise ValueError("Archive exceeds reference audit limits")
        for index, member in enumerate(members, 1):
            raw = member.orig_filename
            path = PurePosixPath(raw)
            kind = stat.S_IFMT(member.external_attr >> 16)
            fingerprint = raw.casefold()
            row = {"entry": index, "filename": raw, "bytes": member.file_size}
            entries.append(row)
            if (len(path.parts) != 1 or path.name != raw or chr(92) in raw or ":" in raw
                    or any(ord(ch) < 32 for ch in raw) or kind not in {0, stat.S_IFREG}
                    or member.external_attr & 0x400 or member.flag_bits & 1
                    or path.suffix.casefold() != ".mp3" or raw.endswith((".", " "))
                    or re.fullmatch(r"(?i:con|prn|aux|nul|com[0-9]|lpt[0-9])", raw.split(".")[0])):
                row["status"] = "unsafe or unsupported member"
                continue
            if fingerprint in names:
                row["filenameCollision"] = True
            names.add(fingerprint)
            if member.file_size > 16 * 1024**2 or member.file_size > 200 * max(member.compress_size, 1):
                row["status"] = "member exceeds bounds"
                continue
            with archive.open(member) as stream:
                content = stream.read(member.file_size + 1)
            if len(content) != member.file_size:
                raise ValueError("Expanded member length mismatch")
            digest = hashlib.sha256(content).hexdigest()
            row["sha256"] = digest
            row["rights"] = "unverified"
            row["transcription"] = "pending qualified local recognition"
            if len(content) < 128:
                row["status"] = "too short to be a valid recording"
                continue
            if digest in unique:
                row["duplicateOf"] = unique[digest]
                row["status"] = "exact duplicate"
                continue
            if not (content.startswith(b"ID3") or content[0] == 0xFF and content[1] & 0xE0 == 0xE0):
                row["status"] = "unrecognized MP3 framing"
                continue
            unique[digest] = index
            filename = f"reference-{index:03}.mp3"
            (staged / filename).write_bytes(content)
            row["staged"] = filename
            row["status"] = "awaiting isolated full decode"
    with source.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != archive_hash:
            raise ValueError("Original archive changed during audit")
    (folder / "inventory.json").write_text(
        json.dumps({"archiveSha256": archive_hash, "entries": entries}, indent=2, ensure_ascii=False),
        encoding="utf-8",
    )
    print(f"{len(entries)} entries, {len(unique)} distinct MP3 candidates, {folder}")


if __name__ == "__main__":
    inspect(Path(sys.argv[1]), Path(sys.argv[2]))
