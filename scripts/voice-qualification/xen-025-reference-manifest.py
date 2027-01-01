"""Join private XEN recording audit receipts by content hash."""

import json
import sys
from pathlib import Path


def load(root, filename):
    return json.loads((root / filename).read_text(encoding="utf-8-sig"))


def main():
    root = Path(sys.argv[1]).resolve(strict=True)
    measurements = load(root, "technical-audit.json")
    transcript_path = root / "local-transcripts.json"
    transcripts = load(root, transcript_path.name) if transcript_path.exists() else []
    by_hash = {item["audioSha256"].lower(): item for item in transcripts}
    records = []
    for measurement in measurements:
        entry = measurement["entry"]
        digest = measurement["sha256"]
        transcript = by_hash.get(digest.lower())
        records.append(
            {
                "entry": entry,
                "reviewName": f"Reference {entry:03}",
                "sha256": digest,
                "disposition": "retain as a distinct, completely decoded local reference",
                "durationSeconds": float(measurement["metadata"]["format"]["duration"]),
                "signal": measurement["signal"],
                "transcriptReview": transcript.get("review") if transcript else "pending",
                "timedSegmentCount": len(transcript.get("segments") or []) if transcript else 0,
                "observedLanguage": "unverified",
                "humanListening": "pending",
                "redistribution": "unverified",
            }
        )
    if len({record["sha256"] for record in records}) != len(records):
        raise ValueError("Technical audit contains repeated recording identities")
    output = root / "reference-review.json"
    output.write_text(json.dumps(records, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{len(records)} private reference entries registered")
    print(f"{len(by_hash)} have a local recognition result keyed by content hash")
    print(f"{sum(item['timedSegmentCount'] > 0 for item in records)} have validated timed segments")


if __name__ == "__main__":
    main()
