# Optional AI engine research

Research · November 21, 2026

Use a Rust-owned adapter boundary with capabilities, version, dry-run compatibility, bounded input/output, cancellation, explicit network permissions, clear resource estimate, provenance, and structured errors. A local worker receives a selected asset or derived PCM and can return only typed suggestions, timestamps, masks or a candidate media asset. Users approve edits. Keep project playback, manual clipping, composition and export usable offline with all engines disabled.

Manifest entries pin publisher, source, license, version, SHA-256, expected size, target ABI, data format and hardware requirements. Install only after explicit approval of size and rights, verify exact bytes against a signed catalog, activate atomically and retain rollback. Use a private versioned per-user store and restrict worker access. Bound job time, memory, threads, input dimensions and concurrency. Remove model bytes and caches through explicit actions and report disk reclaimed. Prefer simple tensor data formats from trusted origins, reject executable serialization, arbitrary plugins, model tool calls and prompt-based commands. Require network indication and payload preview for each future external transfer.

| Capability | Decision on the SQ1 Surface |
| --- | --- |
| Scene/silence detection and basic audio enhancement | Build with bundled FFmpeg. Scene/silence timestamps verified here. EBU R128 loudness, high-pass and FFT noise reduction are available, with separate quality and clipping tests needed. |
| Speech and captions | Prototype whisper.cpp tiny/base via CPU. Upstream estimates 75/142 MiB disk and roughly 273/388 MB memory for base models by size. Windows ARM64 compilation and word timestamps need test, including timestamp drift and low-confidence tokens. Manual SRT/VTT remains usable. |
| Voice | Defer Piper until versioned voice rights, native ARM64 runtime and pronunciation/accessibility tests. No voice cloning planned. |
| Image enhancement, background removal and tracking | Start with deterministic crop/resize/thumbnail/poster and overlays. Prototype a small licensed ONNX model offline on CPU. GPU backend availability and speed still unknown. |
| Image generation | Defer. SD-Turbo or lightweight quantized SD via stable-diffusion.cpp could be compared on a different suitable machine. FLUX.1 schnell can be evaluated by license on a supported GPU. FLUX.1 dev rights differ. Multi-GB weights and constrained free RAM make them a poor default on this Surface. |
| Video generation | Defer Wan and LTX. Vendor GPU examples and multi-GB installs are mismatched to this GPU and RAM. No inference result has been measured here. |
| External engines / GPT | Future adapter only. Explicit provider, account, intended audience/data, input selection, costs, rights and approval. Keep credentials in an OS-backed vault and output treated as untrusted. |

No models or third-party frameworks were installed. See [repository evaluation](OPEN_SOURCE_EVALUATION.md), [Whisper resource data](https://github.com/ggml-org/whisper.cpp#memory-usage), [FFmpeg filters](https://ffmpeg.org/ffmpeg-filters.html) and [ONNX Runtime DirectML](https://onnxruntime.ai/docs/execution-providers/DirectML-ExecutionProvider.html).