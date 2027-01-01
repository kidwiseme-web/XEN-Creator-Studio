# XEN Mission 025 qualification

## A. Executive summary

**PARTIALLY VERIFIED.** Studio gained editable timed captions, SRT exchange, rendered captions and titles, video fades, logo placement and publication dimensions. Local English speech recognition ran in the native isolated worker. This report separates engineering and release evidence from physical Windows and owner review.

## B. Mission archive and continuity

**VERIFIED.** The controlling attachment was archived before implementation. Its SHA-256 is `E13A692C68B1003EF44AD3AFB921ADC85D9DB322C26911648F405ABD08BB29DA`. The 171 original rows and subsequent stable requirements remain active. The authoritative 4+15 wording stays open under XEN-CONT-001. [Mission archive](../missions/MISSION_025.md) · [Requirements](XEN_MASTER_PRODUCT_REQUIREMENTS.md)

## C. Installed and frozen release integrity

**VERIFIED.** The frozen 0.1.24, 0.1.25 and 0.1.26 manifests each had 10 listed files. All 30 entries matched their recorded SHA-256. Installed 0.1.19 and its settings retained their SHA-256 on disposable desktop replay. The live catalog path in the installed profile was absent before and after that replay. No installer was invoked.

| File | SHA-256 |
| --- | --- |
| Installed 0.1.19 | `07CF1AA3533E0B2C3C686A252CAAE6B5D1C667FD1FDCFA3C24675A17123A5FAC` |
| Installed profile settings | `5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99` |
| Frozen 0.1.26 executable | `BFBCB44E449C54F6AB9FCF0143378717F92A7467C07145A993067316AF0A9A6E` |
| Frozen 0.1.26 NSIS installer | `CDCBCACFD3BB04C74974B493B6ACF2BD158D872328F75DEA219BA8C5597D7072` |

## D. Voice archive audit

**VERIFIED.** The supplied 19,296,451-byte ZIP has SHA-256 `05CCB3CD42D4201726E4ECED1E8C919A9A1864E953E355149B2E94BFBFFB5AAC`. It declared 49 MP3 entries and 19,497,592 expanded bytes. Bounded extraction accepted 45 distinct files into neutral numbered paths, identified two byte-identical duplicates and rejected two entries of zero and one byte. All 45 decoded completely in the isolated worker. The recordings run 5.512–25.626 seconds each and total 760.058 seconds. Each uses 44.1 kHz audio. Integrated loudness, peak and RMS were measured. The decoded peak measurements were below 0 dBFS. Original names and archive bytes were preserved.

## E. Private transcript and curation records

**PARTIALLY VERIFIED.** The private inventory links the neutral entry numbers to original names and hashes. The complete isolated batch took 627.23 seconds and submitted all 45 distinct approved recordings. It produced validated timed segments for 44. One result failed the segment timing or text checks and requires human review. The local-only reference manifest joins technical measurements and transcript disposition by SHA-256. Retention for local reference is based on a complete decode and uniqueness. Duplicates and unusable files remain identified by disposition in the inventory. Archive labels are unverified. Listening, identity, performance style, pronunciation and reuse rights remain open. Reference audio and transcription evidence stay in the disposable development lane. [Archive audit script](../../scripts/voice-qualification/xen-025-reference-audit.py)

## F. Existing voice synthesis

**PARTIALLY VERIFIED.** Mission 024B remains the controlling evidence for optional Piper synthesis, Kokoro research, voice rights and the earlier exact desktop replay. Mission 025 reused the existing verified generated narration fixture where noted. Kokoro has no newly approved integration. [Voice qualification](XEN_MISSION_024B_REPORT.md)

## G. Speech recognition source, licensing and acquisition

**VERIFIED for local development.** Whisper tiny.en int8 used three files from the immutable publisher conversion at revision `d026532c022fa99fd789d6b32446a1df7b6bfc43`. The acquisition totaled 103,627,191 bytes. The optional pack contains six pinned files, including the native Sherpa-ONNX CLI and ONNX Runtime dependencies. The worker verifies the manifest before use. The upstream Whisper project carries MIT terms. Redistributing the conversion and transitive binaries requires separate review. [Model publisher](https://huggingface.co/csukuangfj/sherpa-onnx-whisper-tiny.en/tree/d026532c022fa99fd789d6b32446a1df7b6bfc43) · [ARM64 runtime](https://k2-fsa.github.io/sherpa/onnx/install/windows/generated/download/windows_arm64.html) · [Upstream license](https://github.com/openai/whisper/blob/main/LICENSE) · [Pack manifest](../../src-tauri/src/studio_asr_pack.json)

## H. ARM64 recognition measurements

**VERIFIED for one synthetic English fixture.** On a 16.112-second 16 kHz SAPI fixture, one CPU thread took 2.598 seconds for inference with timestamps disabled and 3.931 seconds with segment timestamps enabled. The timed inference real-time factor was 0.244. The timestamped native app worker took 12.68 and 12.84 seconds for the full isolated path in two trials. It returned five segments ending at 15.280 seconds. Differences included punctuation and numeric rendering. Neither the fixture nor automated checks establish representative word error rate.

## I. Transcription workspace

**PARTIALLY VERIFIED.** Studio shows and verifies the optional pack, accepts a local audio or video source with an audio stream up to 28 seconds, and offers editable text per timed segment. Reviewed segments can be placed at the playhead as captions. Longer recognition, multilingual packs, recognition directly from selected clips or full mixes, word timestamps and separate transcript exchange remain open.

## J. Caption model and editing

**VERIFIED in native and covered desktop paths.** A caption has a stable ID, integer millisecond bounds and bounded plain Unicode text. Editing includes add, remove, split, merge and duplicate. The caption lane rejects overlaps and has project history. Changed timeline timing makes existing cues stale and requires review before output.

## K. Subtitle exchange

**PARTIALLY VERIFIED.** SRT exchange uses UTF-8 and handles BOM and CRLF. The native path validates complete cues, times and displayable text, and sidecar writing uses a no-overwrite path. WebVTT is open. Native picker acceptance remains a separate gate.

## L. Caption styling

**PARTIALLY VERIFIED.** The isolated graph burned the preset lower-screen style only during the caption interval. Independent decode found 1,689 bright glyph pixels during the tested cue and verified their absence outside it. A separate typed layer rendered the title. User-selectable caption styles and positions remain open.

## M. Transitions

**VERIFIED for the implemented kinds.** Each adjacent boundary can fade out, fade in or dip to black over a supported number of frames. Changes preserve clip identities and output length. Missing adjacency requires correction before rendering. Cross-dissolve and audio crossfade remain open.

## N. Audio and transition timing

**PARTIALLY VERIFIED.** The fade effect operates on frame positions and the shared audio graph retains full clip timing. The format proof independently decoded 60 frames for each two-second output. The long matrix independently verified the expected narration placement and gain at 18 seconds and correlation of 1.0000 to four decimals. Human-audible synchronization and device playback remain open.

## O. Text overlay

**VERIFIED in native rendering.** A timed single text overlay supports top, center and lower-third placement. The test used the same isolated title and caption render lane, timed title rendering and reopened project composition. Dedicated credits and multiple title layers remain open.

## P. Image overlay

**VERIFIED in native rendering.** One logo layer supports four corners, 5–40% scale and 0–100% opacity. Studio authorizes and stages the selected still source through the existing image pipeline. The project records identity and requires a verified relink after reopening. Native pixel tests verified placement. General timed graphics layers remain open.

## Q. Production formats

**VERIFIED for output sizes.** Match First Clip remains available. Native tests verified 1920×1080, 1080×1920 and 1080×1080 renders against the decoded output. Framing fits within the selected canvas. Safe-area guides and thumbnail extraction remain open.

## R. Composition preview and migration

**VERIFIED for covered native paths.** Preview and MP4 share the finishing render path. Schema 6 stores final format, titles, logo, transitions and captions while versions 1–5 retain their existing readers. The native caption and title fixture reopened its saved document, rendered and independently verified the result. Captions require review if their basis no longer matches.

## S. Thirty- and sixty-second evidence

**PARTIALLY VERIFIED.** The combined 60-second render produced 1,800 independently decoded frames and 2,880,000 PCM samples. Render took 10.327 seconds and the measured export pipeline took 14.289 seconds. Earlier 30-second mixed-preview evidence belongs to the baseline mission. A full 30-second finishing benchmark remains open.

## T. Twelve- and twenty-clip evidence

**VERIFIED.** The 12- and 20-clip projects each produced 120.000 seconds, 3,600 independently decoded frames and 5,760,000 PCM samples at 1280×720. Render and pipeline times were 21.486 and 28.270 seconds for 12 clips, and 22.679 and 30.181 seconds for 20. The projects combined captions, a title, a logo, a dip and generated narration. Image and video source hashes matched. These were shared-machine runs.

## U. Independent output verification

**VERIFIED for the short tests.** The native test decoder independently checked dimensions, frame count, cue pixels, title position, logo pixels, transition boundaries and source byte identity. Generated MP4 and preview stagers continued to use the existing probe and publication path. Additional combined evidence appears below.

## V. Performance and resources

**PARTIALLY VERIFIED.** Recognition results include measured ARM64 runtime and optional model footprint. Recordings and clips used disposable storage. Extended power, thermal, peak memory, model comparison and dense interactive playback benchmarks remain open.

## W. Desktop and accessibility

**PARTIALLY VERIFIED.** See the exact desktop evidence below. Native file picker acceptance, spoken Narrator behavior, physical keyboard/touch, human-audible output and measured physical A/V synchronization remain open. The previous Surface endpoint investigation remains tracked under XEN-PLAY-001.

## X. Security, recovery and regression

**PARTIALLY VERIFIED.** Model and DLL identities are pinned. The AppContainer receives controlled paths and bounded job inputs. Captions and title strings travel through a generated subtitle file. Logos reuse the verified still-image broker. Recognition staging has a separate recovery lane. The controlled QA archive, audio and transcripts stay outside the live profile and release resources. The previous security prompt remains unattributed under XEN-LIB-004. The native sequence cancellation, sharing-violation cleanup and ten interruption-boundary recovery replays passed. Inherited native voice generation, caching, cancellation and Library registration passed again. Device and installer acceptance remain separate.

## Y. ARM64 candidate

The packaging and exact executable results appear below. Development, candidate, local activation, public distribution and production readiness remain distinct.

## Z. Remaining gates and next mission

**DEFERRED.** Independent ARM64 installer replay, upgrade and rollback remain deferred. Native pickers, physical accessibility and Narrator, human listening, full-sequence playback and synchronization, commercial voice and transitive redistribution rights, Authenticode, update infrastructure, historical security prompt attribution, legal review and authoritative 4+15 wording remain open. Mission 026 has not started.

## Execution receipts

The local recordings and transcript contents remain in the private development lane. The links here contain qualification receipts or synthetic Studio material.

- [Private reference review manifest](../../.toolchain/mission-025/voice-audit-3l60qa0l/reference-review.json) joins the measurements and recognition status by hash. The separate local transcript receipt contains the recognized text.

[studio-regressions.log](../../.toolchain/mission-025/studio-regressions.log)

- test result: ok. 18 passed; 0 failed; 34 ignored; 0 measured; 34 filtered out; finished in 2.05s

[native_studio_sequence_order_audio_and_cancellation.log](../../.toolchain/mission-025/native_studio_sequence_order_audio_and_cancellation.log)

- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 85 filtered out; finished in 20.42s

[worker_cleanup_retries_after_sharing_violation.log](../../.toolchain/mission-025/worker_cleanup_retries_after_sharing_violation.log)

- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 85 filtered out; finished in 0.25s

[worker_interruption_reconciles.log](../../.toolchain/mission-025/worker_interruption_reconciles.log)

- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 85 filtered out; finished in 12.91s

[voice-continuity.log](../../.toolchain/mission-025/voice-continuity.log)

- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 85 filtered out; finished in 132.95s

[production-finishing-direct.log](../../.toolchain/mission-025/production-finishing-direct.log)

- C: 6 requested, 6 verified segments, 60.000s, 1800 frames, 2880000 PCM samples, 1280x720, 1226083 bytes, render 10327 ms, pipeline 14289 ms
- E: 12 requested, 12 verified segments, 120.000s, 3600 frames, 5760000 PCM samples, 1280x720, 2147004 bytes, render 21486 ms, pipeline 28270 ms
- F: 20 requested, 20 verified segments, 120.000s, 3600 frames, 5760000 PCM samples, 1280x720, 2293105 bytes, render 22679 ms, pipeline 30181 ms
- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 85 filtered out; finished in 215.59s

[production-finishing-verified.log](../../.toolchain/mission-025/production-finishing-verified.log)

- C: 6 requested, 6 verified segments, 60.000s, 1800 frames, 2880000 PCM samples, 1280x720, 1226083 bytes, render 12543 ms, pipeline 16935 ms
- E: 12 requested, 12 verified segments, 120.000s, 3600 frames, 5760000 PCM samples, 1280x720, 2147004 bytes, render 20028 ms, pipeline 27495 ms
- F: 20 requested, 20 verified segments, 120.000s, 3600 frames, 5760000 PCM samples, 1280x720, 2293105 bytes, render 19848 ms, pipeline 26002 ms
- test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 85 filtered out; finished in 199.39s

**VERIFIED artifact identity.** Frozen 0.1.27 is the unsigned ARM64 development candidate. Every manifest entry matched independently. [Integrity manifest](../../.toolchain/mission-025/candidate/0.1.27/integrity.json) · [Development notes](XEN_MISSION_025_DEVELOPMENT_NOTES.md)

- `setup.exe` SHA-256 `EA5235559866B2D2BBD75B4D14ACD3E1B8AEEAB683EE7CCB15B7D4976DD51D74`
- `XEN Creator Studio.exe` SHA-256 `D5B9FA4BB3FB19BEA4CD98B78C30F5B782F1EE042A21478B7A25C2A967507CDB`

**Exact executable desktop result passed.** [Desktop assertions](../../.toolchain/mission-025/voice-desktop-20261126-040012/desktop.json) · [Isolated profile and ordinary startup](../../.toolchain/mission-025/voice-desktop-20261126-040012/replay.json)
- edited caption and exact project cue state
- native caption and title composition in the vertical viewport
- verified optional transcription pack status
- [vertical-caption-preview.png](../../.toolchain/mission-025/voice-desktop-20261126-040012/vertical-caption-preview.png)
