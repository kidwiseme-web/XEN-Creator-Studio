# Smart Clips research

Research · November 21, 2026

Begin with optional local scene and silence detection. Extract bounded mono PCM and low-resolution frames. Derive speech activity, RMS/loudness and boundaries. If optional transcription is present, retain segment and word timestamps with confidence. Propose windows for 15, 30, 45, 60 seconds and custom lengths. Prefer complete phrases, distinct topics and clean beginnings/endings. Detect overlap in source time (start with IoU 0.60) and later use transcript similarity or perceptual frame hashes for repeated content. Map suggestions back to actual PTS. Store evidence, model revision and source identity. Show exact start, end and duration, rationale and confidence. Users can preview, adjust, reject, add to timeline or export approved clips. Keep manual clipping available with every optional engine off.

Start vertical presets with manual crop position, safe areas and an optional center crop. Prototype subject tracking with consented test media and evaluate cuts, occlusions, multiple subjects and crop motion. Do not use identity recognition. Allow easy overrides and caption review. Treat ranking as editorial support. Check platform durations in the [publishing research](PUBLISHING_RESEARCH.md).

## Benchmark

Build a versioned, authorized 12-video set spanning speech, pauses, scene changes, changing speakers, music, screen content, low SNR and no-highlight controls. Record source, license and hash. Two annotators mark relevance, acceptable intervals, sentence completion and natural boundaries. Hold out at least four videos, freeze thresholds, and compare fixed windows, FFmpeg rules, and rules plus transcription. Report per-genre results, disagreement, median/p95 timing and memory on SQ1.

| Metric | Initial test gate |
| --- | --- |
| Relevance | At least 60% human-approved top three on held-out videos and improvement over fixed windows. |
| Boundaries | Median and p95 distance to acceptable human intervals. Export and frame-stepped preview agree within one output frame on deterministic fixtures. |
| Complete sentence and naturalness | At least 80% for speech suggestions. Report speech-free cases separately. |
| Duration and duplicates | All approved exports meet chosen duration limits. Fewer than 10% near duplicates. |
| Resources | Measure real-time factor, peak worker and process-tree memory, and preview responsiveness during cancel. |

The generated proof checked scene/silence timestamps. Editorial quality remains unmeasured. See [proofs of concept](PROOF_OF_CONCEPT_RESULTS.md), [PySceneDetect](https://github.com/Breakthrough/PySceneDetect) and [whisper.cpp](https://github.com/ggml-org/whisper.cpp).