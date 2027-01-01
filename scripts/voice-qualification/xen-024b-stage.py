import hashlib
import json
import re
import shutil
import struct
import sys
import tarfile
import tempfile
from pathlib import Path


PACKS = {
    "sherpa-onnx-v1.13.8-win-arm64-shared-MT-Release": (
        23341583,
        "455ea18dc44aea188b4f7976037dea3d77e3f8d7afe0760f34244a7a0db53c4c",
    ),
    "sherpa-onnx-v2.0.3-win-arm64-shared-MT-Release": (
        29664719,
        "9a5cf7347efb3850eaeb678706bce867a5442d27be02170b60013c9d1afe7240",
    ),
    "vits-piper-en_US-ljspeech-medium": (
        67169893,
        "3dfb4b759d8be032a4903a9538d128b0fda2a06ab1de6cbc2d93a97e2dd83dba",
    ),
    "kokoro-multi-lang-v1_0": (
        349886476,
        "60703707bc05ccd48d60e1eb723f38b07d6e474795a0b6a588d7220400e0f7a4",
    ),
}

RUNTIME_FILES = {
    "bin/onnxruntime.dll",
    "bin/onnxruntime_providers_shared.dll",
    "bin/sherpa-onnx-offline-tts.exe",
    "include/sherpa-onnx/c-api/c-api.h",
    "lib/sherpa-onnx-c-api.dll",
    "lib/sherpa-onnx-c-api.lib",
}
DATA_SUFFIXES = {".onnx", ".bin", ".txt", ".fst", ".json", ".md", ".utf8", ".dict"}
MAX_EXPANDED = 3 * 1024**3


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def pe_machine(path):
    with path.open("rb") as stream:
        if stream.read(2) != b"MZ":
            raise ValueError(f"Invalid PE {path}")
        stream.seek(60)
        stream.seek(struct.unpack("<I", stream.read(4))[0])
        if stream.read(4) != b"PE\x00\x00":
            raise ValueError(f"Invalid PE signature {path}")
        machine = struct.unpack("<H", stream.read(2))[0]
        if machine != 0xAA64:
            raise ValueError(f"Unexpected machine {machine:#x} in {path}")
        return f"{machine:#06x}"


def safe_parts(name):
    parts = name.split("/")
    for part in parts:
        if not re.fullmatch(r"[A-Za-z0-9_!][A-Za-z0-9_. +@!\-]*", part) or part.endswith((".", " ")):
            raise ValueError(f"Unsafe member name {name!r}")
        if re.fullmatch(r"(?i:con|prn|aux|nul|com[0-9]|lpt[0-9])", part.split(".")[0]):
            raise ValueError(f"Windows device name {name!r}")
    return parts


def stage(root):
    final = root / "staged"
    if final.exists():
        raise FileExistsError(final)
    staging = Path(tempfile.mkdtemp(prefix="staging-", dir=root))
    evidence = {"archives": [], "files": []}
    expanded = 0
    for pack, (size, expected) in PACKS.items():
        archive = root / "acquisition" / (pack + ".tar.bz2")
        if archive.stat().st_size != size or digest(archive) != expected:
            raise ValueError(f"Archive integrity mismatch {pack}")
        record = {"name": archive.name, "bytes": size, "sha256": expected}
        record["excluded"] = []
        evidence["archives"].append(record)
        initial = expanded
        seen = set()
        with tarfile.open(archive, "r|bz2") as bundle:
            for member in bundle:
                parts = safe_parts(member.name.rstrip("/"))
                key = "/".join(parts).casefold()
                if parts[0] != pack or key in seen or not (member.isfile() or member.isdir()):
                    raise ValueError(f"Unexpected member {member.name!r}")
                seen.add(key)
                expanded += member.size
                if expanded > MAX_EXPANDED or len(seen) > 4096:
                    raise ValueError("Expanded archive limit exceeded")
                if member.isdir():
                    continue
                relative = "/".join(parts[1:])
                output = staging.joinpath(*parts)
                if pack.startswith("sherpa-"):
                    if relative not in RUNTIME_FILES:
                        continue
                elif pack.startswith("kokoro-") and parts[1] == "dict":
                    record["excluded"].append(relative)
                    continue
                elif output.suffix.lower() in {".exe", ".dll", ".bat", ".cmd", ".ps1", ".msi", ".com", ".py", ".js", ".sh"}:
                    raise ValueError(f"Executable in model pack {relative!r}")
                elif parts[1] != "espeak-ng-data" and output.suffix.lower() not in DATA_SUFFIXES:
                    if output.name.lower() not in {"license", "copying", "notice", "readme", "model_card"}:
                        raise ValueError(f"Unexpected model member {relative!r}")
                output.parent.mkdir(parents=True, exist_ok=True)
                with bundle.extractfile(member) as source, output.open("xb") as target:
                    shutil.copyfileobj(source, target, length=1024 * 1024)
                asset = {
                    "path": output.relative_to(staging).as_posix(),
                    "bytes": member.size,
                    "sha256": digest(output),
                }
                if output.suffix in {".dll", ".exe"}:
                    asset["pe_machine"] = pe_machine(output)
                evidence["files"].append(asset)
        record["expanded_bytes"] = expanded - initial
    (staging / "integrity.json").write_text(json.dumps(evidence, indent=2), encoding="utf-8")
    staging.rename(final)
    print(json.dumps(evidence["archives"], indent=2))
    print(f"Verified staged files: {len(evidence['files'])}")


if __name__ == "__main__":
    stage(Path(sys.argv[1]).resolve(strict=True))
