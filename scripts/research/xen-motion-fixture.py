"""Isolated original XEN motion fixture. It has no production imports."""

import argparse
from array import array
import ctypes
from ctypes import wintypes
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import tempfile
import threading
import time

import PIL
from PIL import Image, ImageDraw, ImageFont


WIDTH, HEIGHT, FPS = 360, 640, 30
FRAMES = 900
SCENES = (
    ("Frame the idea", "A clear focal point", "Keep one element in focus.", "#87f5ce"),
    ("Move with intent", "A continuous camera", "Move from one idea to the next.", "#ffb887"),
    ("Match the beat", "One production clock", "Align the cut, caption, and cue.", "#b8b3ff"),
)


def fonts():
    folder = Path(os.environ["WINDIR"]) / "Fonts"
    return {
        "title": ImageFont.truetype(str(folder / "segoeuib.ttf"), 33),
        "body": ImageFont.truetype(str(folder / "segoeui.ttf"), 17),
        "label": ImageFont.truetype(str(folder / "segoeuib.ttf"), 12),
    }


def scene(index, position, pack):
    title, deck, _, accent = SCENES[index]
    image = Image.new("RGB", (WIDTH, HEIGHT), "#0b141b")
    draw = ImageDraw.Draw(image)
    for x in range(18, WIDTH, 27):
        draw.line((x, 178, x, 489), fill="#152630")
    for y in range(185, 490, 27):
        draw.line((18, y, 342, y), fill="#152630")
    draw.text((23, 31), "XEN MOTION ENGINE", font=pack["label"], fill=accent)
    draw.line((23, 59, 337, 59), fill="#38545e")
    draw.text((23, 84), title, font=pack["title"], fill="#f1f5f4")
    draw.text((24, 135), deck, font=pack["body"], fill="#acc2c9")
    ease = position * position * (3 - 2 * position)
    camera_x, camera_y = (ease - 0.5) * 62, math.sin(position * math.pi) * 26
    cx, cy = 180 + camera_x, 325 - camera_y
    for ring in range(3):
        radius = 37 + ring * 25 + ease * 13
        draw.ellipse((cx - radius, cy - radius, cx + radius, cy + radius),
                     outline="#41616a" if ring < 2 else "#273e48", width=1)
    if index == 0:
        radius = 23 + 12 * ease
        draw.ellipse((cx - radius, cy - radius, cx + radius, cy + radius), fill=accent)
    elif index == 1:
        points = []
        for point in range(7):
            x = 43 + 45 * point
            y = 323 + math.sin(point * 0.68 - position * 5.5) * (36 + ease * 19)
            points.append((x, y))
        draw.line(points, fill=accent, width=3)
        for x, y in points:
            draw.ellipse((x - 4, y - 4, x + 4, y + 4), fill=accent)
    else:
        for bar in range(11):
            height = 15 + abs(math.sin(bar * 0.58 + position * 9)) * 89
            x = 63 + bar * 22
            draw.rounded_rectangle((x, cy - height, x + 9, cy + height), 4, fill=accent)
    draw.text((24, 500), f"0{index + 1}  /  03", font=pack["label"], fill=accent)
    draw.line((24, 526, 336, 526), fill="#38545e")
    draw.line((24, 526, 24 + round(312 * ease), 526), fill=accent, width=2)
    return image


def frame_at(number, pack):
    index, local = divmod(number, 300)
    frame = scene(index, local / 299, pack)
    if index < 2 and local >= 282:
        frame = Image.blend(frame, scene(index + 1, 0, pack), (local - 282) / 18)
    text = SCENES[index][2]
    draw = ImageDraw.Draw(frame)
    draw.rounded_rectangle((22, 545, 338, 588), radius=8, fill="#111c24")
    draw.text((180, 566), text, fill="#fff5e9", font=pack["body"], anchor="mm")
    return frame


def verify(ffmpeg, ffprobe, media):
    probe = subprocess.run(
        [ffprobe, "-v", "error", "-count_frames", "-show_streams", "-show_format",
         "-of", "json", str(media)], capture_output=True, check=True, timeout=70,
    )
    info = json.loads(probe.stdout)
    video, audio = info["streams"]
    assert (video["width"], video["height"], int(video["nb_read_frames"])) == (1080, 1920, FRAMES)
    assert abs(float(info["format"]["duration"]) - 30) <= 0.034
    assert audio["sample_rate"] == "48000"
    decoded = subprocess.run(
        [ffmpeg, "-nostdin", "-v", "error", "-xerror", "-i", str(media),
         "-map", "0:v", "-map", "0:a", "-f", "null", "-"],
        capture_output=True, check=True, timeout=80,
    )
    assert not decoded.stderr
    assert float(video["start_time"]) == float(audio["start_time"]) == 0
    sound = subprocess.run(
        [ffmpeg, "-nostdin", "-v", "error", "-xerror", "-i", str(media),
         "-map", "0:a", "-ac", "1", "-ar", "48000", "-f", "s16le", "-"],
        capture_output=True, check=True, timeout=45,
    )
    pcm = array("h", sound.stdout)
    assert abs(len(pcm) - 30 * 48_000) < 1024
    onsets = []
    for seconds in (0, 10, 20):
        begin = seconds * 48_000
        first = next(i for i, sample in enumerate(pcm[begin:begin + 3000]) if abs(sample) > 600)
        onsets.append(round(first / 48, 2))
    return {"frames": FRAMES, "durationSeconds": float(info["format"]["duration"]),
            "width": video["width"], "height": video["height"], "audioHz": 48_000,
            "pcmSamples": len(pcm), "cueThresholdOnsetMsAfterSceneCut": onsets}


def windows_counters(handle):
    class ProcessMemory(ctypes.Structure):
        _fields_ = [("cb", wintypes.DWORD), ("page_faults", wintypes.DWORD)] + [
            (name, ctypes.c_size_t) for name in ("peak_working_set", "working_set",
                "peak_paged", "paged", "peak_nonpaged", "nonpaged", "pagefile", "peak_pagefile")
        ]
    handle = wintypes.HANDLE(handle)
    memory = ProcessMemory()
    memory.cb = ctypes.sizeof(memory)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    peak = memory.peak_working_set if psapi.GetProcessMemoryInfo(handle, ctypes.byref(memory), memory.cb) else None
    times = [wintypes.FILETIME() for _ in range(4)]
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    total = None
    if kernel.GetProcessTimes(handle, *(ctypes.byref(value) for value in times)):
        total = round(sum((t.dwHighDateTime << 32) + t.dwLowDateTime for t in times[2:]) / 10_000_000, 3)
    return {"peakWorkingSetBytes": peak, "cpuSeconds": total}


def render(args):
    ffmpeg = str(Path(args.ffmpeg).resolve(strict=True))
    ffprobe = str(Path(args.ffprobe).resolve(strict=True))
    output = Path(args.output).resolve()
    assert output.is_dir()
    target = output / "three-principles.mp4"
    receipt = output / "motion-evidence.json"
    if target.exists() or receipt.exists():
        raise FileExistsError("Use a fresh evidence folder.")
    pack = fonts()
    with tempfile.TemporaryDirectory(prefix=".motion-", dir=output) as work:
        stage = Path(work) / "render.mp4"
        audio = (
            "aevalsrc=0.10*sin(2*PI*220*t)*(1-exp(-mod(t\\,10)*28))*"
            "exp(-mod(t\\,10)*4):s=48000:d=30"
        )
        command = [
            ffmpeg, "-nostdin", "-n", "-v", "error", "-xerror", "-f", "rawvideo", "-pixel_format",
            "rgb24", "-video_size", f"{WIDTH}x{HEIGHT}", "-framerate", str(FPS), "-i", "pipe:0",
            "-f", "lavfi", "-i", audio, "-filter_threads", "2", "-vf", "scale=1080:1920:flags=bicubic",
            "-c:v", "libx264", "-threads:v", "2", "-preset", "ultrafast", "-crf", "22",
            "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k", "-shortest",
            "-map_metadata", "-1", "-movflags", "+faststart", str(stage),
        ]
        started, cpu_start = time.monotonic(), time.process_time()
        hash_stream = hashlib.sha256()
        with open(Path(work) / "encoder.log", "xb") as errors:
            child = subprocess.Popen(command, stdin=subprocess.PIPE, stderr=errors)
            deadline = threading.Timer(180, lambda: child.kill() if child.poll() is None else None)
            deadline.start()
            try:
                for number in range(FRAMES):
                    if number == args.cancel_after:
                        print(json.dumps({"outcome": "canceled", "submittedFrames": number, "published": False}))
                        return
                    raw = frame_at(number, pack).tobytes()
                    hash_stream.update(raw)
                    child.stdin.write(raw)
                    if (number + 1) % 150 == 0:
                        print(f"{number + 1}/{FRAMES} frames submitted", flush=True)
                child.stdin.close()
                if child.wait(timeout=35):
                    errors.flush()
                    raise RuntimeError((Path(work) / "encoder.log").read_text()[:1000])
            finally:
                deadline.cancel()
                if child.poll() is None:
                    child.kill()
                    child.wait(timeout=10)
                try:
                    child.stdin.close()
                except BrokenPipeError:
                    pass
        elapsed = time.monotonic() - started
        facts = verify(ffmpeg, ffprobe, stage)
        with stage.open("rb") as file:
            output_hash = hashlib.file_digest(file, "sha256").hexdigest()
        facts.update(
            renderSeconds=round(elapsed, 3), framesPerSecond=round(FRAMES / elapsed, 2),
            pythonCpuSeconds=round(time.process_time() - cpu_start, 3),
            inputRaster=[WIDTH, HEIGHT], inputFrameSha256=hash_stream.hexdigest(),
            bytes=stage.stat().st_size, pillow=PIL.__version__,
            outputSha256=output_hash,
            encoder=windows_counters(int(child._handle)),
            renderer=windows_counters(-1),
        )
        stage.rename(target)
        with receipt.open("x", encoding="utf-8") as result:
            json.dump(facts, result, indent=2)
        frame_at(420, pack).save(output / "scene-preview.png")
        print(json.dumps(facts))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for key in ("ffmpeg", "ffprobe", "output"):
        parser.add_argument(f"--{key}", required=True)
    parser.add_argument("--cancel-after", type=int, choices=range(FRAMES))
    render(parser.parse_args())
