import json
import statistics
import sys
import wave
from array import array
from pathlib import Path


def read_audio(path, measurement):
    with wave.open(str(path), "rb") as wav:
        rate = wav.getframerate()
        count = wav.getnframes()
        if wav.getnchannels() != 1 or wav.getsampwidth() != 2:
            raise ValueError(f"Expected mono PCM16 in {path}")
        if rate != measurement["rate"] or count != measurement["samples"]:
            raise ValueError(f"WAV and engine disagree on frame count or rate in {path}")
        pcm = array("h")
        pcm.frombytes(wav.readframes(count))
    if len(pcm) != count or count == 0:
        raise ValueError(f"Incomplete PCM in {path}")
    ends = measurement["segment_ends"]
    if ends[-1] != count or any(a >= b for a, b in zip([0, *ends], ends)):
        raise ValueError(f"Invalid segment offsets in {path}")
    threshold = 33
    silent = longest = silence_total = 0
    for sample in pcm:
        if abs(sample) <= threshold:
            silent += 1
            silence_total += 1
            longest = max(silent, longest)
        else:
            silent = 0

    def join_silence(index):
        left = right = index
        while left > 0 and abs(pcm[left - 1]) <= threshold:
            left -= 1
        while right < count and abs(pcm[right]) <= threshold:
            right += 1
        return (right - left) / rate

    peak = max(abs(sample) for sample in pcm)
    return {
        "pcm_peak": peak / 32768,
        "pcm_rail_samples": sum(sample in {-32768, 32767} for sample in pcm),
        "sample_silence_threshold": threshold,
        "sample_silence_fraction": silence_total / count,
        "longest_silent_run_seconds": longest / rate,
        "segment_join_silence_seconds": [join_silence(index) for index in ends[:-1]],
    }


def collect(root):
    rows = []
    failures = []
    for result in sorted(root.glob("benchmark-*/*/result.json")):
        data = json.loads(result.read_text(encoding="utf-8-sig"))
        run = result.parent
        if data["exitCode"] != 0:
            failures.append({"label": data["label"], "exit_code": data["exitCode"]})
            continue
        timings = [json.loads(line) for line in (run / "timing.jsonl").read_text().splitlines() if line.startswith("{")]
        if len(timings) != len(data["wavs"]) or len(timings) != data["requestedTrials"]:
            raise ValueError(f"Incorrect trial count in {run}")
        memory = (run / "memory.json").read_text(encoding="utf-8-sig").strip()
        trace = json.loads(memory) if memory else []
        if trace and isinstance(trace[0], int):
            trace = [trace]
        for timing, wav in zip(timings, sorted(data["wavs"], key=lambda entry: entry["file"])):
            streams = wav["probe"]["streams"]
            if wav["probeExit"] or wav["decodeExit"] or len(streams) != 1:
                raise ValueError(f"Independent decoding failed in {run}")
            stream = streams[0]
            if stream["codec_name"] != "pcm_s16le" or stream["duration_ts"] != timing["samples"]:
                raise ValueError(f"FFprobe and engine disagree in {run}")
            signals = read_audio(run / "audio" / wav["file"], timing)
            rows.append({
                "label": data["label"],
                "engine": data["engine"],
                "runtime": data["runtime"],
                "input": data["input"],
                "text_sha256": data["textSha256"],
                "wav_sha256": wav["sha256"],
                "peak_private_bytes_sampled": max((row[2] for row in trace if row[2] is not None), default=None),
                "cpu_equivalent_cores": timing["cpu_seconds"] / (timing["synth_ms"] / 1000),
                **timing,
                **signals,
            })
    (root / "benchmark-evidence.json").write_text(
        json.dumps({"rows": rows, "failures": failures}, indent=2) + "\n", encoding="utf-8"
    )
    def lane(row):
        label = row["label"]
        if "external-phonemes" in label:
            return "external phonemizer"
        if "lexicon" in label:
            return "lexicon only"
        return "embedded phonemizer"

    groups = sorted({(row["engine"], lane(row), row["input"]) for row in rows})
    for group in groups:
        results = [row for row in rows if (row["engine"], lane(row), row["input"]) == group]
        print(
            f"{group[0]} {group[1]} {group[2]} trials={len(results)} "
            f"median_rtf={statistics.median(row['rtf'] for row in results):.4f} "
            f"max_working_set_mib={max(row['peak_working_set_bytes'] for row in results) / 2**20:.1f}"
        )
    print(f"Failed runs: {failures}")


if __name__ == "__main__":
    collect(Path(sys.argv[1]))
