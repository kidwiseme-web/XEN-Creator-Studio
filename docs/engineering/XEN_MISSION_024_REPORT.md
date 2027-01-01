# Mission 024 qualification report

## A. Executive summary

Mission 024 adds independent narration, music and effects tracks to the Studio video timeline. The audio engine mixes authorized audio and original video sound on a 48 kHz production clock. Benchmarks independently decoded both 120-second workloads and checked audio markers and original source hashes. Neural voice acquisition and qualification remain separate.

## B. Archive and continuity

The two supplied Mission 024 briefs match the [archived instruction](../missions/MISSION_024.md) at SHA-256 `3111B750393C88A676F25D74EAAEE04A15F06CB78E22B5B0AD5622258CE3E48D`. Development used `codex/xen-mission-024`. Keep the 171 inherited requirements and all previously assigned stable IDs. The authoritative 4+15 wording remains outstanding.

## C. Installed and frozen releases

Installed 0.1.19 and frozen 0.1.24 remain protected. The frozen 0.1.24 manifest was revalidated before building. See Y for candidate verification and prior release evidence.

## D. Owner-supplied intelligence

All nine named attachments were inspected read-only. The duplicate PDFs match exactly. The author JSON contains 1,000 records and 814 exact distinct names, and neither licensing nor numeric author claims were established. The ZIP contains eight experimental files. Static inspection found no pretrained weights or functional text-conditioning path. The project preserves general XEN audio attributes and source hashes in the [creative knowledge register](XEN_CREATIVE_KNOWLEDGE_REGISTER.md).

## E. Research and architecture

Retain FFmpeg and the existing verified AppContainer worker. Use source-versus-placement ranges, explicit track gain and 48 kHz sample arithmetic. The [audio architecture](XEN_MISSION_024_ARCHITECTURE.md) records the evaluated DAW, timeline, endpoint and runtime references.

## F. Timeline model

The video program remains the primary duration. The three named independent audio tracks have gain, mute and solo, with a separately controllable original-video audio lane and master gain. Up to 12 audio instances may intentionally overlap. Each instance uses a stable UUID, source identity, source range, production start, gain and two fades. Placement beyond the video program is refused. Import can explicitly trim the source to available time. Later edits that would strand audio beyond the new program are rejected rather than changing the audio silently.

## G. Project persistence and migration

Schemas 1–4 retain their established read and write behavior. Schema 5 commits audio clips and mix settings atomically and is rejected by earlier project readers. Persisted audio uses the source fingerprint and technical metadata. Reopen does not authorize data access by itself. Existing native picker or Catalog UUID authorization and fingerprint matching allow attachment. Native benchmark projects with settings, ranges and order saved and read back identically. The isolated schema-5 round trip rewrote a music placement and exported after reattaching the matching sources. Export planning refused detached sources. Full interactive save/reopen/relink of a schema-5 file remains tracked. [Round-trip evidence](../../.toolchain/mission-024/audio-project-round-trip.log)

## H. Media Library

The existing catalog now accepts explicitly selected WAV, MP3, FLAC, AAC, M4A, OGG and Opus files. Audio metadata uses the same Library storage, tags, favorites, collections, identity checks and duplicate paths. Audio-only rows have no video dimensions or thumbnails. Audio handoff reuses the native catalog resolver, one audio asset at a time. Folder import retains its established video-scanning scope. No personal folders are scanned automatically.
The first frozen desktop run opened the native file picker. Automation could not complete filename entry, so the exact picker selection remains unverified. A separate disposable catalog was populated by the app's native registrar. The exact frozen candidate acquired its approved WAV by Library ID, extracted isolated 48 kHz mono PCM metadata and added it at the start of Narration. The seeded WAV and the fixture catalog matched their recorded SHA-256 values after replay. [First desktop attempt](../../.toolchain/mission-024/desktop-20261125-103013/desktop.json) · [Registrar fixture](../../.toolchain/mission-024/desktop-fixture.log) · [Exact desktop results](../../.toolchain/mission-024/desktop-20261125-103447/desktop.json)

## I. Audio workspace

The Audio tracks panel sits below the video timeline, with proportional placements, a source inspector and a collapsible mix panel. Native menus and existing video-only preview remain in place. Controls use the same Studio history and theme tokens. A separate mixed-preview action renders audition media.
The exact frozen candidate passed fade editing, duplicate and undo/redo. Its accessibility tree exposed the named mix action, and the 650 CSS-pixel test had no document-level horizontal overflow. This did not test physical keyboard/touch, forced colors or action-specific Narrator. [Audio tracks and mixer](../../.toolchain/mission-024/desktop-20261125-103447/studio-audio-mixer.png) · [Decoded waveform](../../.toolchain/mission-024/desktop-20261125-103447/studio-audio-waveform.png) · [Narrow window](../../.toolchain/mission-024/desktop-20261125-103447/studio-audio-narrow.png)

## J. Editing and waveforms

Choose a track and placement, trim source in and out, edit gain or mute, split outside existing fades, duplicate, remove, undo and redo. Source and destination bounds are checked before committing. Waveform jobs isolate decoding and return bounded peak bins. The ARM64 suite checked all seven extension/codec combinations, peak counts, a malformed local fixture and unchanged source bytes.

## K. Original video audio

Original audio is enabled at unity by default and follows the existing normalized video edit. Global original audio gain, mute and solo apply to the mix. Video-only clips provide timed silence. An independent decode verified original mute and music solo in the native round-trip test, with silence before and after the solo track and an active middle window. A separate per-video-instance original gain was deferred.

## L. Mixing and gain

The render combines sample-aligned trim, padding, shared sample rate, delayed starts, converted channel layouts, fades and validated gain. Overlapping tracks sum without normalization. Peak protection uses a latency-compensated limiter with no automatic makeup gain. Peak protection does not measure perceived loudness. Music ducking and loudness normalization were deferred.

## M. Local voice comparison

Retained Kokoro v1.0 `af_heart` and Piper `en_US-ljspeech-medium` for comparison with a shared sherpa-onnx native CPU runtime where supported. The [research table](XEN_MISSION_024_ARCHITECTURE.md#local-speech-synthesis-qualification) distinguishes model, voice, runtime and phonemizer provenance.

## N. Native voice benchmark

**Awaiting owner authorization** for model acquisition. No asset was downloaded or run. No cold/warm latency, peak memory, PCM result, human audition or choice of primary engine is claimed. Use the [fixed ARM64 procedure](XEN_VOICE_ARM64_BENCHMARK.md).

## O. Licensing and acquisition

Prior plan identifies approximately 336 MiB of full Kokoro model and voice files before runtime, and 63,531,379 bytes for the Piper ONNX model alone. Exact release packages, converted checksums, transitive notices and commercial voice rights remain qualification inputs. This candidate includes no speech model, runtime, third-party creative archive, or experimental scripts.

## P. Voice Studio

**Deferred.** A suitable licensed and measured natural local engine is required before Voice Studio controls can ship. This release accepts already recorded narration.

## Q. Narration placement

Narration imports and edits use the sample clock and can anchor to the mapped video playhead. Over-duration sources are rejected unless the user explicitly chooses a shorter placement. Future script-based segmentation, word timing and regeneration remain open.

## R. Preview preparation

The owned mixed preview uses the same timing and gain graph as export and a lower-resolution video encode. It is capped at 120 seconds and 48 MiB. The native benchmark independently decoded its audio. The source-preview worker still prepares one clip on demand. Adaptive prefetch and equivalent before/after boundary latency remain open.
The exact 8-second owned mixed preview reached ready state in 3.437 seconds and its unmuted media clock advanced to 0.259 seconds. This sample establishes media-clock progression and a functional preview path. Continuous playback to the end, human audibility and device-clock A/V sync remain separate. [Exact preview timing](../../.toolchain/mission-024/desktop-20261125-103447/desktop.json)

## S. Endpoint and sync

Existing XEN-PLAY-001 remains intermittent. The app's playback watchdog can stop a stalled mixed preview with retry feedback. Generated exports verified decoded frame and sample counts and spectral windows. These observations establish file-level timing in the exercised fixtures. Independent human-audible output, direct device-clock recurrence, and measured rendered A/V sync remain open.

## T. Thirty- and sixty-second benchmarks

| Fixture | Verified duration | Frames | Decoded samples | Pipeline |
| --- | ---: | ---: | ---: | ---: |
| 3 video sources with original audio and mixed tracks | 30.000 s | 900 | 1,440,000 | 8.930 s |
| 5 video sources with timed narration, music and effects | 30.000 s | 900 | 1,440,000 | 18.173 s |
| 6 video sources with overlapping tracks, trim and fades | 60.000 s | 1,800 | 2,880,000 | 22.571 s |

The generated narration lane is tonal test media. The same controlled audio markers appear across these cases. The final suite also decoded the 30-second mixed preview and independently found the three expected markers. Preview render plus verification took 11.826 seconds.

## U. Twelve- and twenty-clip benchmarks

| Fixture | Verified duration | Frames | Decoded samples | Pipeline |
| --- | ---: | ---: | ---: | ---: |
| 12 distinct sources × 10 seconds | 120.000 s | 3,600 | 5,760,000 | 42.759 s |
| 20 distinct sources × 6 seconds | 120.000 s | 3,600 | 5,760,000 | 66.289 s |
| 5 mixed-format instances | 14.000 s | 420 | 672,000 | 4.056 s |

The long cases include original and silent video sources plus three external tracks, independent gain and two fades per marker. Mixed inputs include 32, 44.1 and 48 kHz, mono and stereo, portrait and landscape, and 24/25/30 fps. Peak mono downmix in the long cases was 6,612/32,768. These are synthetic audio and video workloads. [Final native production log](../../.toolchain/mission-024/studio-final.log)

## V. Independent verification

FFprobe checked codec, rate, dimensions, decoded frame count, duration, audio channel count and sampling rate. Independent FFmpeg decoding verified all video markers in order and manually synthesized audio marker ranges, fades and expected absences. SHA-256 of every generated audio and video source matched. Sampling checked tone windows and decoded peaks. It does not establish live playback drift or voice intelligibility.

## W. Performance and resource observations

In the final native suite, seven one-second formats probed in 717–1,163 ms and produced 125–131 peaks in 704–1,483 ms. Twenty distinct video sources registered their frame clocks in 58 seconds. Samples across the isolated suite observed FFmpeg up to 299.7 MiB private memory, 246.9 MiB working set, 57.28 CPU seconds and 1,608 handles. FFprobe peaked at 28.5 MiB private and 31.0 MiB working set. These are sampled per-process peaks. The test harness does not include the compositor or entire desktop process tree. The earlier and later benchmark times vary with machine contention. No paired before/after speedup estimate is claimed.

Large projects, all concurrency combinations, physical transition latency, long-source waveform resource limits and out-of-process voice benchmarking remain open. Studio preserves serial worker admission and Library background yielding. [Resource sample](../../.toolchain/mission-024/native-audio-resources.ndjson)

## X. Security, cancellation and regression

Aggregate Check, 39 Rust unit tests, 5 Download integration tests, 10 isolated Studio/Library and production tests, isolated recovery, 5 worker lifecycle tests and the AppContainer boundary test passed. Sources were verified before and after mixed rendering. Cancellation, recovery and no-overwrite publication use the existing verified path. Library malformed media and junction handling remained covered. An initial compile needed the standard Duration import. The first desktop native picker attempt timed out in the automation layer. No binary was replaced between exact desktop runs.

The ordinary frozen copy reached its main window in 541 ms and shut down normally. Fourteen ordinary samples showed no listener and no PickerHost. Explicit QA instrumentation showed a loopback WebView2 listener. It supplies no attribution for the historical XEN-LIB-004 prompt. Eleven exact QA samples recorded up to 353.2 MiB aggregate private bytes and 678.2 MiB working set, where shared pages can be counted twice. No Windows networking or audio settings changed.

[Native statuses](../../.toolchain/mission-024/native-status.log) · [Isolated Studio lane](../../.toolchain/mission-024/studio-final.log) · [Native recovery](../../.toolchain/mission-024/native-RecoveryIsolated.log) · [Worker lifecycle](../../.toolchain/mission-024/native-WorkerLifecycle.log) · [Ordinary startup](../../.toolchain/mission-024/desktop-20261125-103447/ordinary-startup.json) · [Instrumented resources](../../.toolchain/mission-024/desktop-20261125-103447/instrumented-resources.ndjson)

## Y. Frozen Windows ARM64 candidate

The unsigned installed-feature 0.1.25 Windows ARM64 executable was frozen once, with architecture PE `0xAA64`. Ten installer, executable and portable-resource hashes matched. The verified 0.1.19 executable and settings are unchanged. A portable exact candidate was used for QA. Development and core native verification passed. Release-candidate qualification remains partial, and public distribution and production remain blocked.

| Frozen artifact | SHA-256 |
| --- | --- |
| Installer | `EFB4307E9EF3658E2C1C44B265E8D79393BB2814B403F8199D0D0521D455534F` |
| ARM64 executable | `8B709D38E27B8904DC46BE220E53FEE51C060E55E0D0BA0C24FFABB0D9F16241` |

[Integrity](../../.toolchain/mission-024/candidate/0.1.25/integrity.json) · [Portable](../../.toolchain/mission-024/candidate/0.1.25/portable/) · [Release notes](../../.toolchain/mission-024/candidate/0.1.25/RELEASE_NOTES.md) · [Recovery](../../.toolchain/mission-024/candidate/0.1.25/RECOVERY.md) · [Exact owner baseline record](../../.toolchain/mission-024/desktop-20261125-103447/replay.json)

## Z. Remaining work and Mission 025

Local activation remains 0.1.19. Independent installer upgrade and rollback remain deferred. XEN-LIB-004 attribution, human-audible output, measured A/V sync, physical touch and keyboard, action-specific Narrator, Authenticode, production updater, commercial review and authoritative 4+15 principles remain open.

The general XEN creative taxonomy, model evidence gates, and native production clock are available for future work. Large-model acquisition, natural local Voice Studio and its production benchmark remain outstanding Mission 024 requirements. Mission 025 implementation has not begun.
