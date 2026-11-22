# Implementation roadmap

Decision proposal · November 21, 2026

| Classification | Capabilities |
| --- | --- |
| BUILD NOW | One app shell with Download preserved. Local import, probe, playback and precise keyboard trim. Versioned project Save/Save As/open/relink, autosave and verified CPU MP4. Windows accessibility test matrix and release recovery. |
| PROTOTYPE FIRST | Scoped WebView2 proxy and exact seeking, local worker OS isolation, NV12 hardware preset gating, mux and history crash injection, multi-track sync and waves. Next editing increment covers split/merge/reorder/remove, crop/rotate/resize/speed/aspect, volume/music/narration/images/titles, intro/outro and caption composition. Prototype validated batch export, Smart Clips, transcription, denoise, ONNX masks and subject tracking before commitment. |
| DEFER | Real-time multi-track effects, timeline interchange, large ML installs, TTS, image/video generation on supported hosts, optional GPT, previewed external analysis and direct publishing. Assisted browser handoff follows verified export. |
| REJECT | Replacing the downloader, requiring AI or an account for local editing, untrusted plugins/checkpoints, arbitrary FFmpeg CLI or filters through IPC, unsupported upload automation, concealed uploads and viral-prediction claims. |

## Mission 008 · Local single-clip editor

Ship one guarded vertical slice. Keep the app-lifetime Download controller and present Studio only after the slice works. Import one user-selected media file through a read-only grant, probe, play it through a scoped proxy, type start/end, save and reopen a versioned project, export one CPU H.264/AAC preset, verify and publish atomically. Use current binaries and avoid extra editor/AI dependencies.

1. Existing queue/history/playlist tests remain green. Switch Download → Studio → Download during a fixture download twice without losing progress, duplicating work or mutating pause state.
2. Keyboard and Narrator complete import → preview → precise in/out → Save As → export. Modal focus and 200% scale pass [accessibility checks](ACCESSIBILITY_REQUIREMENTS.md). Seek/controls remain operable with the network unavailable.
3. Verify exact decoded reference frame boundaries for eight CFR cuts and at least two VFR fixtures against a documented rounding policy. Validate FFprobe codec, dimensions, duration, stream count and full decode. All input files hash-identical after export, failure and cancellation.
4. Save/open restores asset identity, edits and export choices. Trigger missing file, save failure, autosave restore and cancel. Existing destination survives and incomplete export stays unlisted. Check benign rejection at file-grant/IPC boundaries.
5. On the SQ1, report p50/p95 for seeks and export, including full process-tree peak memory. Initial proxy target p95 first frame ≤500 ms after seek on a warmed local 540p fixture. Record misses and defer complex preview if needed.

Later missions independently deliver sequence operations and clip list, then compositing/audio/captions, then Smart Clips plus optional transcription, then assisted publishing. Each needs fixtures, reversible actions, measured accessibility and verified outputs. Direct publishing needs its own policy and security review. [Architecture](MASTER_ARCHITECTURE.md) · [Publishing](PUBLISHING_RESEARCH.md)

## Mission 006 carryover

| Open issue | Decision |
| --- | --- |
| Kill during FFmpeg mux | Release gate for editor write paths. Source has a cancellation fixture, and prior abrupt termination only hit analysis/transfer. Add deterministic checkpoints in a test binary, preserve production 0.1.4. |
| Kill during history commit | Gate durable exports. Verify before/after file move and before/after receipt atomic replace with a test-controlled process. No duplicate history or overwrite and no network on restart. |
| Instagram non-Reel, Pinterest native video | Compatibility follow-ups. Require authorized, confirmed native fixtures before new support claims. |
| TikTok and Reddit restrictions | Source-specific, currently blocked. Revisit only with publicly accessible authorized media under existing guard. |
| Clean Windows ARM64 validation | Public-distribution gate. Separate approved clean account/host, tools, WebView2, playback and storage. |
| Long-run profiling | Release stability gate. Test extended play/seek/render, batch, memory, battery and thermal behavior. Short native cases in this mission do not qualify. |
| OS network/filesystem enforcement | Gate broader untrusted-media processing for public distribution. Prototype restricted local workers with isolated grants and independently exercise benign deny probes. |

Mission 008 has not started.