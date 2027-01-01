"""Generate a local qualitative-review queue from the verified Mission 025 receipts."""

import hashlib
import json
from pathlib import Path
import re
import sys


def load(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def sha256(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def content_flags(segments):
    if not segments:
        return ["missing or invalid timing"]
    text = " ".join(cue["text"] for cue in segments)
    flags = []
    if re.search(r"https?://|www\.|\bsubscribe\b|\bfollow me\b|\bpromo code\b|\bvisit our\b", text, re.I):
        flags.append("possible promotional copy or spoken web address")
    if re.search(r"[\w.+-]+@[\w.-]+\.[a-z]{2,}|\b(?:call|phone|email|contact)\s+(?:me|us|at)\b", text, re.I):
        flags.append("possible contact information")
    if re.search(r"\b([a-z]{3,})(?:[, .]+\1){2,}\b", text, re.I):
        flags.append("possible repeated-word recognition")
    if not re.search(r"[.!?]$", segments[-1]["text"].strip()):
        flags.append("last sentence boundary needs review")
    return flags


def main():
    archive, evidence, output = map(Path, sys.argv[1:4])
    inventory = load(evidence / "inventory.json")
    if len(inventory["entries"]) != 49 or sha256(archive) != inventory["archiveSha256"].lower():
        raise ValueError("Original archive identity changed")
    measurements = load(evidence / "technical-audit.json")
    transcripts = {row["audioSha256"].lower(): row for row in load(evidence / "local-transcripts.json")}
    if len(measurements) != 45 or len(transcripts) != 45:
        raise ValueError("Existing batch evidence is incomplete")
    rows = []
    for audit in measurements:
        name = f"XEN Reference {audit['entry']:03}"
        digest = audit["sha256"].lower()
        segments = transcripts[digest].get("segments")
        flags = content_flags(segments)
        rows.append({
            "entry": audit["entry"],
            "id": f"xen-ref-{digest[:16]}",
            "displayName": name,
            "sha256": digest,
            "technical": {
                "completeDecode": audit["completeDecode"],
                "durationSeconds": float(audit["metadata"]["format"]["duration"]),
                "streams": audit["metadata"]["streams"],
                "signal": audit["signal"],
            },
            "disposition": "requires transcript review" if flags else "requires listening review",
            "machineContentFlags": flags,
            "listening": "pending",
            "rights": "unverified",
        })
    if len({row["id"] for row in rows}) != len(rows):
        raise ValueError("Reference identifier collision")
    output.write_text(json.dumps({
        "archiveSha256": inventory["archiveSha256"],
        "originalInventory": str(evidence / "inventory.json"),
        "originalTranscripts": str(evidence / "local-transcripts.json"),
        "entries": rows,
    }, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{len(rows)} distinct references, {sum(bool(row['machineContentFlags']) for row in rows)} with review flags")


if __name__ == "__main__":
    main()
