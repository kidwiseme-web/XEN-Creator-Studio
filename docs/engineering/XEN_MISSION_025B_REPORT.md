# Mission 025B qualification

## A. Executive summary

XEN now prepares file and edited-production audio for local English recognition across bounded windows. The native duration suite verified caption creation beyond the previous 28-second limit. Later sections distinguish the measured synthetic workload, exact desktop replay and remaining release acceptance.

## B. Archive and continuity

The exact instructions were archived before implementation. SHA-256 `CB5781FAA2D77CF1273F9DBFE2AE4786A90BB6CEE96849E8390F47C3BB34DE9D`. The 171 inherited requirements and later stable IDs remain. The owner's authoritative 4+15 wording stays under XEN-CONT-001. [Instructions](../missions/MISSION_025B.md) · [Requirements](XEN_MASTER_PRODUCT_REQUIREMENTS.md)

## C. Installed and frozen release integrity

**VERIFIED at intake.** The installed 0.1.19 binary and settings and every listed 0.1.27 artifact matched their prior hashes. All development activity used a separate repository lane and disposable app profiles. No owner profile, installer registration, prior archive or model catalog was changed.

## D. Previous mission reconciliation

**VERIFIED.** The baseline matrix records source and evidence for the existing features, the previous 28-second cap, and the open caption style, transitions, graphics, preview, curation and benchmark obligations. [Mission 025 reconciliation](XEN_MISSION_025_COMPLETION_MATRIX.md)

## E. Root cause

**VERIFIED.** XEN 0.1.27 extracted at most 28.010 seconds, expected a 44-byte normalized WAV header and rejected byte counts above 28 seconds. That was the application input limit. The model retains its approximately 30-second context and the broker retains its original per-window byte cap. [Whisper audio frontend](https://raw.githubusercontent.com/openai/whisper/main/whisper/audio.py) · [Architecture](XEN_MISSION_025B_ARCHITECTURE.md)

## F. Long-form recognition

**VERIFIED for the measured synthetic durations.** The existing pinned ARM64 Sherpa-ONNX worker accepts batches of up to eight short WAVs. XEN verifies one JSON record per argument and uses the AppContainer job already used by 0.1.27. No model or runtime download was needed. [Pinned CLI](https://raw.githubusercontent.com/k2-fsa/sherpa-onnx/v2.0.3/sherpa-onnx/csrc/sherpa-onnx-offline.cc)

## G. Audio preparation and windows

**VERIFIED for the measured production graph cases.** Input PCM is validated for RIFF length, mono 16-bit little-endian samples and 16 kHz rate. The audio-only sequence renderer checks sample count against normalized project frames. A window has a 24-second core and up to two seconds of context per side. The temporary full PCM file uses the existing one-hour Studio budget. Eight windows are staged at once. Quiet samples are retained.

## H. Boundaries and timing

**PARTIALLY VERIFIED.** The first 30-second stress fixture duplicated a phrase crossing a recognition window. The overlap reconciler now matches a time-overlapping repeated prefix of at least four words against the preceding suffix and retains the continuation. It keeps intentional repetitions at distinct intervals. All expected repeated markers were recovered exactly once in the revised 30/60/90/120-second fixtures. The longer cases had two other conflicts per run, surfaced for review. This is segment-level timing.

The 30-second controlled script used two repetitions of an 18-word passage. Treating 7:15 and 715 as the same token and ignoring punctuation and case, the output had four substitutions across 36 reference words, giving 11.1% WER for this fixture. The two first-segment starts were 300 ms before the inserted audio offsets. This measures synthetic placement and recognition, not representative speech, word alignment or device playback.

## I. Full-production transcription

**PARTIALLY VERIFIED.** Native commands support the default local-file input, the selected video clip, original production audio, narration and the mixed production. The source is explicit. The graph applies trims, offsets, silence and existing mix semantics without encoding video. Exact desktop and full-duration evidence appear below. Clips or image cards that the project cannot resolve can still require relinking before the project audio workflow runs. The edited mix met the known marker check in two multi-clip fixtures. In four, the selected narration stem recovered the marker while export retained the mixed audio. This is a measured recognition-quality limitation for the full mix. Caption placement is limited to 500 cues per project track.

## J. Automatic editable captions

**VERIFIED in the synthetic native cases.** All four durations generated editable captions at validated times. Placement appended a checked batch to an existing manually corrected cue, saved and reopened the resulting project and kept the manual correction. The optional audio fingerprint blocks placement from an out-of-date draft and marks a placed track for review after audio changes. Existing schema 6 readers in this development branch accept older caption tracks. A strict older executable can reject new schema 6 tracks carrying optional audio or style metadata.

## K. Styling, readability and interchange

**PARTIALLY VERIFIED.** The Studio caption control adds Standard, High contrast and Top aligned. Rendered preview and MP4 use the same typed ASS style definition. Existing SRT stays UTF-8 with cue validation. User-defined styling, dedicated presentation resegmentation, WebVTT and broad typography review remain open.

## L. Reference archive

**VERIFIED.** The original archive supplied in the earlier turn retains SHA-256 `05CCB3CD42D4201726E4ECED1E8C919A9A1864E953E355149B2E94BFBFFB5AAC`. Its prior private receipts contain 49 entries, two invalid tiny files, two duplicate entries and 45 distinct complete decodes. The separately named archive mentioned in the instructions was not present at the prior attachment location. The hash-matched original and its receipts supplied continuity.

## M. Reference 037

**PARTIALLY VERIFIED.** On an 18.364-second decoded recording, the pinned worker returned ten nonempty text segments. Its final proposed onset of 19 seconds reproduced the previous validation failure. Nine segments now retain valid clipped times. One text segment remains deliberately unplaced for review. This case still requires listening and content review.

## N. Voice curation

**PARTIALLY VERIFIED.** The new private review queue joins 45 neutral, hash-derived IDs with decode, duration, channel and signal evidence. Three local machine classifications have potential transcript review flags, including the original timing case. These are triage flags, including possible spoken promotion, contact information, punctuation or repeated language. Subjective voice names and suitability require genuine listening. Commercial rights remain unverified. No reference contents ship with the application. [Curation script](../../scripts/voice-qualification/xen-025b-curate.py)

## O. Existing generative voice

The existing optional Piper generation and media registration remain the supported local speech-generation lane. Kokoro remains research. The exact replay below exercises Piper as a synthetic narration source. [Prior synthesis verification](XEN_MISSION_024B_REPORT.md)

## P. Transitions and audio crossfades

**PARTIALLY VERIFIED.** Existing fade and dip transitions preserve total duration and their verified timing semantics. The audio mixer has manual source fades. Video cross-dissolve and an automatic corresponding audio crossfade remain open and require explicit overlap semantics covering project timing and captions.

## Q. Logos, overlays and guides

Existing titles, lower thirds, intro/outro image cards and a corner logo retain their prior capabilities. The new generic action and title guides follow the decoded raster at 5% and 10% margins in composition preview. They are display-only. Dedicated closing credits, multi-layer image graphics, platform masks and composition-frame thumbnail extraction remain open.

## R. Thirty-, sixty- and ninety-second production

**VERIFIED for controlled publication outputs.** Independent decoding verified a 30-second 1080×1920 MP4, and 60- and 90-second 1920×1080 MP4s. Those files produced 900, 1,800 and 2,700 decoded frames and 1,440,000, 2,880,000 and 4,320,000 mono 48 kHz samples. The 30-second fixture overlaps boundary speech. The separate matrix verified three and five distinct clips at 30 seconds in vertical format, six at 60 seconds and nine at 90 seconds. Both vertical cases included generated narration, a full mix, automatic captions, a title and branding.

## S. Twelve- and twenty-clip 120-second production

Mission 025 independently decoded the existing 12- and 20-clip finishing runs. Mission 025B added a separate 120-second native audio-to-caption run using a controlled source. Its independently decoded 1920×1080 MP4 carried 3,600 frames and 5,760,000 mono samples. Mission 025B also verified automatic captions and independently decoded outputs for the 12- and 20-clip productions. Each retained the exact 120-second duration, 3,600 frames and 5,760,000 decoded PCM samples. Source hashes matched after all six compositions.

## T. Five- and ten-minute recognition

**VERIFIED on synthetic inputs.** At five minutes, 13 windows yielded 26 cues and all 13 expected repeated markers in 111.832 seconds. At ten minutes, 25 windows yielded 50 cues and all 25 markers in 112.929 seconds. Both jobs exercised multiple worker batches with two boundary conflicts flagged for review. These controlled runs do not extend the product accuracy qualification beyond the measured fixtures. The one-hour guard remains a resource budget.

## U. Independent output checks

The duration test checks exact PCM sample counts before ASR, caption order, source byte identity, persistence and burn-in script content. All four publication outputs independently decoded at the exact expected frame and sample counts. Full-resolution frame sampling found visible bright caption pixels during cues and none in the corresponding cue-free frames. Initial downsampled probes understated thin glyph pixels, so the final detector operated on the decoded raster.

## V. Resource and performance

The native proof records elapsed recognition time for each duration. Windows can reuse one loaded model per worker batch. CPU, peak memory and thermal data were not captured in the first run. Fixture evidence establishes tested throughput only.

## W. Native picker, playback and accessibility

Native picker acceptance remains distinct from disposable Library fixture replay. Historical automation could click Add to Studio as selection state changed. The replay waits for the enabled button before firing the action. The earlier 0.1.25 replay did open a native file dialog and failed at automated filename entry. The 0.1.26 replay lost its continuation handle. The current native picker is parented to the Studio window and still waits for its file-selection callback. The current Library replay establishes a separate enabled-button timing issue. The available evidence leaves historical picker completion and cancellation unverified. Narrator, physical keyboard/touch, human-audible playback and measured device A/V synchronization remain separate gates under the existing requirements.

## X. Security, interruption and regression

The media pipeline uses local authorized sources, file identity checks, the existing process and filesystem boundary, bounded PCM and hash-pinned model staging. Invalid recognition data does not become a timed cue. The staged project uses temporary source and batch directories, with the existing transcription startup recovery. The isolated active recognition cancellation returned no partial result and removed its batch staging. Twenty ARM64 Studio regression checks passed. Independent boundary replay and XEN-LIB-004 remain open at their prior scope.

## Y. Candidate

See the artifact and exact executable receipts below. Development readiness is distinct from local activation, public distribution and production readiness.

## Z. Outstanding gates and architectural handoff

Independent ARM64 installation, upgrade and rollback remain deferred. Physical playback, action-level Narrator and input, native picker acceptance, rights, Authenticode, commercial legal review, production updates and 4+15 wording remain open. The engineering handoff preserves stable project identities, audio provenance and private model and transcript separation. Mission 026 has not started. [Architectural handoff](XEN_MISSION_025B_ARCHITECTURE.md#handoff-for-a-future-authorization)

## Execution receipts

The private review queue joins the verified archive records by hash. Reference 037 has nine timed segments and one unplaced line. The private source material and machine text stay in the development lane. [Voice review manifest](../../.toolchain/mission-025b/reference-review.json) · [Reference 037 private timing receipt](../../.toolchain/mission-025b/reference-037-timing-v2.json)

[long-form-qualified.log](../../.toolchain/mission-025b/long-form-qualified.log)

- 60s: 3 windows, 6 cues, 2 overlaps requiring review, 3 of 3 repeated markers, 16931 ms
- 90s: 4 windows, 8 cues, 2 overlaps requiring review, 4 of 4 repeated markers, 22834 ms
- 120s: 5 windows, 10 cues, 2 overlaps requiring review, 5 of 5 repeated markers, 24413 ms
- test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 86 filtered out; finished in 137.91s

[long-form-exports-verified.log](../../.toolchain/mission-025b/long-form-exports-verified.log)

- Cancellation returned no partial result and removed the batch staging.
- 30s: 2 windows, 4 cues, 0 overlaps requiring review, 2 of 2 repeated markers, 30908 ms
- 30s independently decoded finishing output: 900 frames, 1440000 mono PCM samples, 1080x1920, 2318 cue pixels versus 0 in silence, 522566 bytes, 25721 ms export
- 60s: 3 windows, 6 cues, 2 overlaps requiring review, 3 of 3 repeated markers, 34426 ms
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 89 filtered out; finished in 115.61s

[long-form-scale.log](../../.toolchain/mission-025b/long-form-scale.log)

- 300s: 13 windows, 26 cues, 2 overlaps requiring review, 13 of 13 repeated markers, 111832 ms
- 600s: 25 windows, 50 cues, 2 overlaps requiring review, 25 of 25 repeated markers, 112929 ms
- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 89 filtered out; finished in 240.30s

[long-form-exports-raster.log](../../.toolchain/mission-025b/long-form-exports-raster.log)

- Cancellation returned no partial result and removed the batch staging.
- 30s: 2 windows, 4 cues, 0 overlaps requiring review, 2 of 2 repeated markers, 20369 ms
- 30s independently decoded finishing output: 900 frames, 1440000 mono PCM samples, 1080x1920, 50512 cue pixels versus 0 in silence, 522566 bytes, 21482 ms export
- 60s: 3 windows, 6 cues, 2 overlaps requiring review, 3 of 3 repeated markers, 30328 ms
- 60s independently decoded finishing output: 1800 frames, 2880000 mono PCM samples, 1920x1080, 14986 cue pixels versus 0 in silence, 819261 bytes, 26172 ms export
- 90s: 4 windows, 8 cues, 2 overlaps requiring review, 4 of 4 repeated markers, 26869 ms
- 90s independently decoded finishing output: 2700 frames, 4320000 mono PCM samples, 1920x1080, 14986 cue pixels versus 0 in silence, 1146078 bytes, 33406 ms export
- 120s: 5 windows, 10 cues, 2 overlaps requiring review, 5 of 5 repeated markers, 32360 ms
- 120s independently decoded finishing output: 3600 frames, 5760000 mono PCM samples, 1920x1080, 14986 cue pixels versus 0 in silence, 1472741 bytes, 34954 ms export
- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 89 filtered out; finished in 300.34s

[automatic-production-final.log](../../.toolchain/mission-025b/automatic-production-final.log)

- Production A: the mixed synthetic control did not preserve the known speech marker.
- Production A: 3 automatic captions, 39543 ms recognition using the narration stem
- A: 3 requested, 3 verified segments, 30.000s, 900 frames, 1440000 PCM samples, 1080x1920, 721468 bytes, render 17218 ms, pipeline 20119 ms
- Production B: 3 automatic captions, 24541 ms recognition using the edited mix
- B: 5 requested, 5 verified segments, 30.000s, 900 frames, 1440000 PCM samples, 1080x1920, 760009 bytes, render 9519 ms, pipeline 12632 ms
- Production C: the mixed synthetic control did not preserve the known speech marker.
- Production C: 4 automatic captions, 47205 ms recognition using the narration stem
- C: 6 requested, 6 verified segments, 60.000s, 1800 frames, 2880000 PCM samples, 1280x720, 982156 bytes, render 12231 ms, pipeline 16699 ms
- Production D: the mixed synthetic control did not preserve the known speech marker.
- Production D: 5 automatic captions, 58339 ms recognition using the narration stem
- D: 9 requested, 9 verified segments, 90.000s, 2700 frames, 4320000 PCM samples, 1280x720, 1581172 bytes, render 25201 ms, pipeline 31980 ms
- Production E: the mixed synthetic control did not preserve the known speech marker.
- Production E: 6 automatic captions, 50838 ms recognition using the narration stem
- E: 12 requested, 12 verified segments, 120.000s, 3600 frames, 5760000 PCM samples, 1280x720, 1933818 bytes, render 12744 ms, pipeline 15956 ms
- Production F: 6 automatic captions, 20495 ms recognition using the edited mix
- F: 20 requested, 20 verified segments, 120.000s, 3600 frames, 5760000 PCM samples, 1280x720, 2004050 bytes, render 12856 ms, pipeline 16580 ms
- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 89 filtered out; finished in 509.17s

[studio-regressions.log](../../.toolchain/mission-025b/studio-regressions.log)

- test result: ok. 20 passed; 0 failed; 36 ignored; 0 measured; 34 filtered out; finished in 3.10s

**VERIFIED development artifact.** Frozen 0.1.28 is native ARM64. The NSIS setup is unsigned and was never installed. [Integrity](../../.toolchain/mission-025b/candidate/0.1.28/integrity.json)

- `setup.exe` SHA-256 `4DD3C34B925E75E74FCC1EB46A7FD273CD27BC713A9420C5F405970708415B4A`
- `XEN Creator Studio.exe` SHA-256 `9B6F4A9E76CCF603BF6B69B94F49EB954ED1CEA7255FBE903268A1E7B0F6B131`

The exact executable completed ordinary startup in 536 ms with no sampled listener and closed normally. The disposable desktop replay transcribed an eight-second narration lane in 9649 ms, corrected and placed its captions, changed the presentation preset, and confirmed guide alignment over the decoded 202×360 vertical proxy.
[Desktop evidence](../../.toolchain/mission-025b/desktop-20261126-044457/desktop.json) · [Reviewed transcript screenshot](../../.toolchain/mission-025b/desktop-20261126-044457/transcript-review.png) · [Preview guide screenshot](../../.toolchain/mission-025b/desktop-20261126-044457/production-captions-and-guides.png)
