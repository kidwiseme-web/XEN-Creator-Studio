# Mission 025B checkpoint

The controlling attachment is archived as `docs/missions/MISSION_025B.md` with SHA-256 `CB5781FAA2D77CF1273F9DBFE2AE4786A90BB6CEE96849E8390F47C3BB34DE9D`. Work is on `codex/xen-mission-025b`. The frozen 0.1.27 manifest and installed 0.1.19 executable and settings hashes matched at intake. All 171 inherited rows remain. [Baseline reconciliation](XEN_MISSION_025_COMPLETION_MATRIX.md)

The first implementation is in `studio_transcription_long.rs`, `studio_transcription.rs`, `studio_sequence_export.rs`, `studio_captions.rs` and the Studio React components. It reuses the pinned English model and existing AppContainer. It stages bounded 16 kHz mono PCM windows with sample-indexed offsets and retains the existing one-hour Studio resource budget. Production audio uses the renderer's existing mix graph with video disabled. Caption placement preserves existing cues and validates the transcript's production audio and clip basis. A changed production audio basis makes previously placed production captions require review.

The first two native unit checks passed. Frontend TypeScript and Vite passed before the safe-area guide addition. Later checks are in `.toolchain/mission-025b`. The first native end-to-end run exercises 30, 60, 90 and 120 seconds using the original synthetic Mission 025 narration. The 30-second proof reported three instances of a marker that occurred twice. Treat this as an open boundary defect, even if the marker-by-marker assertion passes. Inspect synthetic timing and text, tighten the test to require exact multiplicity, and rerun the isolated worker. No 025B candidate has been frozen.

The existing voice evidence was reconciled against SHA-256 `05CCB3CD42D4201726E4ECED1E8C919A9A1864E953E355149B2E94BFBFFB5AAC`. The private comparison queue is in `.toolchain/mission-025b/reference-review.json`. It uses neutral labels and flags for review. Entry 37 needs a separate isolated runtime timing diagnosis. Keep all owner recordings and recognition output out of source and candidate files.

Remaining work includes stronger boundary reconciliation and accuracy measurements, exact production caption and safe-area replay, cancellation and recovery, the outstanding finishing and accessibility gates, the A–Z report and the Mission 026 architectural handoff. Mission 026 implementation has no authorization under this mission.

## Latest verified checkpoint

The boundary repair passed all four isolated tests in `.toolchain/mission-025b/long-form-qualified.log`. Native 30, 60, 90 and 120-second recognition produced expected marker counts of 2, 3, 4 and 5. The tests saved and reopened the caption track, retained a manual cue and detected a subsequent audio change. Reference 037 now has nine timed segments and one unplaced text in the private `reference-037-timing-v2.json`; listening review remains open. The original archive was not touched.

Source version 0.1.28 is assigned for the separate development lane. An optimized installed-feature build is running under `.toolchain/mission-025b/xen-025b-package.ps1`. It is provisional until the exact native desktop replay, new render/cancellation evidence and manifest checks succeed. Source code, voice reference review and logs are in the repository or ignored Mission 025B lane. The replay uses `xen-025b-desktop.ps1` with isolated AppData and both optional packs from the prior mission. Existing releases and owner data retain their previous gate.

## Frozen candidate and remaining verification

The exact-test 0.1.28 desktop replay passed. The application executable and unsigned NSIS setup were frozen under `.toolchain/mission-025b/candidate/0.1.28` and every listed SHA-256 matched. The model packs remained optional development data. Ordinary startup and normal close, the 8-second narration-to-caption workflow and the composited vertical preset and safe-area guides passed. The installed 0.1.19 executable and settings matched the baseline.

The five- and ten-minute synthetic evaluations passed with all 13 and 25 controlled speech markers. Twenty Studio regressions and active recognition cancellation passed. The 30-second decoded vertical export passed cue-pixel, frame and audio-sample checks. A fixed-time subtitle sample and a 160×90 bright-pixel probe failed to establish the longer caption raster evidence. The separate publication-size rerun writes `long-form-exports-publication.log`. The six requested multitrack composition cases run through the existing ARM64 production harness with `XEN_ASR_PRODUCTION_MATRIX=1` and the short synthetic narration. The initial full mix failed its exact speech marker check; the revised controlled harness explicitly records when captions use the narration stem. Its log is `automatic-production-qualified.log`. There is no need for another candidate solely for the remaining evidence.

## Production verification complete

The publication-size raster test passed independent video and audio decoding at 30, 60, 90 and 120 seconds. All six requested multi-clip compositions passed. Two created captions from the full mix and four used the verified narration stem after the full mix missed the known marker. Full export audio stayed mixed. Source identities and hashes passed. See the A–Z report for the remaining gates and exact development freeze. Mission 026 remains outside implementation scope.
