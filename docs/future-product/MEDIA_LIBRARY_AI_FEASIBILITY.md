# Media Library analysis feasibility

Research reviewed November 21, 2026. Candidate tooling and deployment estimates require validation against synthetic clips on the ARM64 Surface Pro X. No model or external media service was used.

| Approach | Useful output | Hardware, cost and limits |
| --- | --- | --- |
| Local deterministic metadata | Technical filters, scene candidates, thumbnails, silence cues, exact duplicates and temporal perceptual-hash suggestions | Bundled FFmpeg and FFprobe are already native ARM64. Costs are CPU, I/O and thumbnail storage. Existing media tests do not establish throughput for a 1,000-asset index. Start here. |
| Local speech | Timestamped search with optional transcription confidence | whisper.cpp lists roughly 75 MiB weights for tiny and 142 MiB for base before quantization, and about 273/388 MB working memory in its table. Measure native CPU speed, memory, synchronization and language quality separately. Silence detection can avoid needless inference. |
| Local visual embeddings | Similarity and semantic retrieval over a small number of scene samples | MobileCLIP is a lightweight candidate. Confirm exact exported model and weight size, Swift/PyTorch-to-ONNX conversion if needed, separate license and native ONNX Runtime ARM64 CPU support. Measure memory and startup with the chosen weights. An embedding is not a verified description. |
| Local caption or video model | Short draft descriptions and tags | Larger inference stacks imply a memory and latency cost. Require approval for weights and benchmarks for frame order, ambiguous actions and short videos. No native CPU feasibility assumed for this hardware. |
| Cloud vision or ASR | Optional draft captions, ordered multi-frame reasoning or transcription | Uploads require explicit asset-level consent and a clear retention, region and deletion policy. Vendor cost depends on sampled frames, media minutes, tokens, egress and retries. Security review, vendor terms and quota benchmarks precede any integration. |
| Hybrid | Local filtering and sample extraction, cloud only for explicitly approved high-value assets | Limits transfers and offers offline metadata usefulness. Maintain provider-specific provenance and do not send a path, transcript or sample frame by default. |

Prototype on synthetic clips at 6, 10, 20 and 30 seconds with varied audio. Stage metadata and thumbnails first. Measure cold and warm throughput, peak private memory, wake from cancellation and restart, decode failure recovery and concurrent Studio responsiveness. Compare the same sample grid before profiling native quantized models. Human review must see source frames, timestamps, draft descriptions, confidence and reasons for uncertainty. Use per-field provenance and separate suggested tags from approved tags. Avoid inferring identity or sensitive characteristics from visual matches. Never let a model choose to rename, move, delete or distribute media.

Code and model weights, voice assets and training licenses require separate checks. Pin versions and artifact digests before any future local model download. Track model load and peak memory separately from on-disk size. Evaluate cloud pricing using a reviewed per-job estimate and actual synthetic workload before making a commercial claim.

Primary sources include [whisper.cpp](https://github.com/ggml-org/whisper.cpp), [Apple MobileCLIP](https://github.com/apple/ml-mobileclip), and [ONNX Runtime installation and platform support](https://onnxruntime.ai/docs/install/).
