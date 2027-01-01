# Mission 024B voice qualification

Status as of November 25, 2026. Development acquisition and benchmark work are separate from the release gate.

| Area | Evidence and remaining work |
| --- | --- |
| A — Outcome | Frozen 0.1.26 passed native ARM64 integration, exact desktop replay and regressions as a local development candidate. Activation, independent installer qualification and production have separate gates. |
| B — Mission archive | [Exact instructions](../missions/MISSION_024B.md) have SHA-256 `F959D69D699167B9C6D3E048E7C7403ACD611FAE75838BDFF31B0828F15764A6`. Development branch is `codex/xen-mission-024b`. |
| C — Baselines | All 10 files in the frozen 0.1.25 integrity manifest matched. Installed 0.1.19 SHA-256 is `07CF1AA3533E0B2C3C686A252CAAE6B5D1C667FD1FDCFA3C24675A17123A5FAC`. The live settings hash still matched `5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99`. No live Library database was present. |
| D — Technology | Sherpa-ONNX runs ONNX Runtime CPU inference with native Windows ARM64 builds. Kokoro uses a StyleTTS2-derived 82M architecture with a separate stock voice table. Piper LJSpeech is a single-voice VITS model. Windows SAPI provides an installed-voice comparison. Existing XEN Voice reuse awaits a verified source or package in the project boundary. |
| E — Integrity | Five official archives acquired over HTTPS with pinned published sizes and SHA-256 values, totaling 470,711,086 bytes. Acquisition is in `.toolchain/mission-024b/acquisition`. The stage tool rejects link entries, unsafe names, case-folded duplicates, unrecognized executable types, and oversized entries or sets. It publishes after complete verification. Unused executables and the unused Kokoro Chinese dictionary tree are excluded. |
| F — Rights | Original Kokoro weights and the converted Kokoro archive carry Apache-2.0 notices. The converted voice table, accompanying data, and transitive runtime notices require commercial redistribution review. The Piper model card cites the public-domain LJ Speech dataset. The converted weights and eSpeak data require separate rights evaluation. Sherpa 1.x used eSpeak/piper-phonemize. Piper's standalone GPL engine has its own separate terms. |
| G — Host | Surface Pro X, Microsoft SQ1, 8 logical CPUs, 8,090,812,416 bytes physical memory, Windows build 26200, ARM64 host shell. Windows Balanced power scheme and AC indicated by battery status 2 during preflight. |
| H — Architecture | The typed route only runs the pinned Piper worker with staged local inputs inside the creation-time AppContainer and Job Object. Voice uses a separate recovery journal and the existing media executable allowlist remains scoped. |
| I — Registry | The optional pack uses an exact 361-entry manifest and verifies each required input before publish or execution. The UI exposes verified, missing, corrupt and unavailable status plus local install and confirmed removal. |
| J — Benchmarks | [Test plan](XEN_VOICE_ARM64_BENCHMARK.md). The native C++ harness uses fixed model IDs, one CPU thread, bounded UTF-8 paragraphs, monotonic timing, callback timing, and segment sample offsets. FFprobe and FFmpeg independently inspect and decode each WAV. |
| K — Listening | Human scores pending. Use blind labels, loudness-matched copies, and separate ratings for intelligibility, cadence, pauses, pronunciation, missing words, emphasis, consistency, fatigue, and artifacts. |
| L — Engine decision | Sherpa-ONNX 2.0 requires a lexicon or external phonemization where the earlier model relied on eSpeak. Use 1.13.8 for compatibility comparisons. Reject the lexicon-only path after observed omissions. Continue with the current runtime and explicit phonemization as the provisional development lead. |
| M — Voice Studio | Integrated voice panel exposes the available LJSpeech voice, script editor, real rate control, preview, generation, playback, Save WAV, Library registration and placement. |
| N — Script | Bounded native segmentation preserves UTF-8 order, stores the original script, and normalizes a separate worker input. Extended pronunciation controls and listening validation remain open. |
| O — Preview and jobs | The existing Studio job controller supplies serialized generation and cancellation. Preview uses a fixed local sample cached by rate and pinned model identity. The worker reports real phases. |
| P — Validation and provenance | Voice Studio validates the complete PCM payload and sample boundaries before atomic local publication. Provenance includes engine, model, original script hash, segment sample offsets, and WAV hash. Output copies use non-overwrite publication. |
| Q — Media Library | App-owned WAVs register through the existing catalog, with stable identity and duplicate registration protection verified. The existing Library and Studio paths handle playback metadata and placement. |
| R — Timeline | Native playback data and UI handoff reached sample 48,000 in the desktop replay. Voice Studio rejects a narration that exceeds the remaining project before calling existing placement, with the usual mixer and edit controls available afterward. |
| S — 30/60 second | The two-paragraph narration decoded to 33.570 seconds. The 60-second mixed production decoded to 1,800 frames and 2,880,000 audio samples per channel. |
| T — 12/20 clip | Both generated-narration 120-second productions decoded to 3,600 frames and 5,760,000 audio samples per channel. Narration placement, gain and source hashes passed. |
| U — Playback and picker | Keep the intermittent Surface render endpoint issue XEN-PLAY-001 open. Media-clock movement and valid output WAVs do not establish sound from the speakers. Native picker acceptance and physical action-specific Narrator, touch and keyboard remain open. |
| V — Offline and resources | Exact desktop inference completed with the zero-capability voice worker. Library navigation remained responsive during generation. Heavy indexing, downloading and simultaneous export contention require longer dedicated measurement. |
| W — Security | Separate archive integrity from runtime isolation. Preserve prior download/network and media restrictions, and retain XEN-LIB-004 for the historical unattributed Windows Security prompt. No Windows security settings changed. |
| X — Regressions | 0.1.26 passed aggregate Check, 39 Rust unit tests, five download integrations, one AppContainer boundary test, five worker lifecycle tests, four recovery tests and 11 isolated Studio and Library tests. The targeted native Voice Studio and exact frozen desktop lanes passed separately. |
| Y — Release | 0.1.25 remains frozen. Separate 0.1.26 executable, portable folder and unsigned installer are frozen and hashed. Independent standard-user ARM64 installer upgrade and rollback stay deferred. |
| Z — Continuity | Keep XEN-VOICE-001 open for listening, script fidelity across more voices and commercial redistribution. Keep earlier stable requirements and the authoritative 4+15 wording gap. Mission 025 remains outside the current scope. |

## Publisher pins

| Archive | Bytes | SHA-256 |
| --- | ---: | --- |
| Sherpa-ONNX 2.0.3 ARM64 shared MT Release | 29,664,719 | `9a5cf7347efb3850eaeb678706bce867a5442d27be02170b60013c9d1afe7240` |
| Sherpa-ONNX 1.13.8 ARM64 shared MT Release | 23,341,583 | `455ea18dc44aea188b4f7976037dea3d77e3f8d7afe0760f34244a7a0db53c4c` |
| Kokoro multi-lang 1.0 | 349,886,476 | `60703707bc05ccd48d60e1eb723f38b07d6e474795a0b6a588d7220400e0f7a4` |
| Piper LJSpeech medium Sherpa conversion | 67,169,893 | `3dfb4b759d8be032a4903a9538d128b0fda2a06ab1de6cbc2d93a97e2dd83dba` |

Publisher evidence. [Current runtime](https://github.com/k2-fsa/sherpa-onnx/releases/tag/v2.0.3) · [Comparison runtime](https://github.com/k2-fsa/sherpa-onnx/releases/tag/v1.13.8) · [Model assets](https://github.com/k2-fsa/sherpa-onnx/releases/tag/tts-models) · [Phonemization change](https://github.com/k2-fsa/sherpa-onnx/issues/3731) · [Original Kokoro model](https://huggingface.co/hexgrad/Kokoro-82M) · [Original Piper voice card](https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/ljspeech/medium/MODEL_CARD)

## Windows voice control

Microsoft David Desktop used the short original script in an ARM64 PowerShell process calling installed SAPI. COM speech and stream object construction took about 802 ms, and the synchronous speech call took 197 ms. The WAV contained 355,273 mono PCM16 samples at 22,050 Hz, lasting 16.112 seconds, for RTF 0.0122. FFprobe and complete FFmpeg decoding exited successfully. The WAV hash is `F0A7D1A581EC187EF2055244365AAFA9B8F25F52A3B5AC35148AB9C73C11D569`. No subjective score was collected. The WAV and probe JSON are in `.toolchain/mission-024b/windows-sapi-control`.

## Native synthesis results

All trial WAVs below passed a complete independent FFmpeg decode and FFprobe checks for mono PCM16, stream count, sample rate and duration. Zero samples reached the PCM numerical rails. Timings are single-run observations on the recorded Surface Pro X. RTF is synthesis seconds divided by verified WAV duration. Collected storage and process traces, audio hashes, per-segment frame offsets, and signal statistics are in `.toolchain/mission-024b/benchmark-evidence.json` and the associated run directories. Some early comparisons overlapped toolchain work. Treat measured throughput as pilot evidence until repeated in a controlled lane.

| Backend and input | WAV duration | Init | First available audio | Generation | RTF | Peak working set |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Piper, 1.13.8, short | 12.802 s | 3.151 s | 3.875 s | 7.433 s | 0.581 | 220 MiB |
| Kokoro, 1.13.8, short | 10.635 s | 3.441 s | 19.279 s | 54.765 s | 5.150 | 475 MiB |
| Kokoro, 2.0.3 lexicon only, short, **script fidelity failed** | 8.804 s | 3.207 s | 4.109 s | 25.501 s | 2.897 | 512 MiB |
| Piper, 2.0.3 with external phonemes, short | 12.715 s | 4.230 s | 1.566 s | 3.845 s | 0.302 | 211 MiB |
| Kokoro, 2.0.3 with external phonemes, short | 10.825 s | 3.109 s | 13.746 s | 35.773 s | 3.305 | 462 MiB |
| Piper, 1.13.8, two paragraphs | 33.570 s | 3.017 s | 1.495 s | 7.802 s | 0.232 | 290 MiB |
| Piper, 1.13.8, fifteen paragraphs | 276.732 s | 3.212 s | 1.080 s | 92.775 s | 0.335 | 383 MiB |

Kokoro 2.0.3's lexicon-only run reported omitted tokens for both numbers in `7:15`, the common word `opened`, a quoted word, and `Jules`. It produced an 8.804-second file with valid signal, confirming that valid PCM alone cannot qualify script fidelity. Both current-engine runs with explicitly supplied UTF-8-derived phonemes produced output with no such log warnings on the short test. Word-level listening remains open.

Piper on Sherpa 2.0.3 with a separate maintained phonemizer is the provisional product-integration lead on this machine after the current-runtime proof. The locally linked benchmark uses [piper-phonemize v1.6.1](https://github.com/csukuangfj/piper-phonemize/releases/tag/v1.6.1) at commit `5f92f0b`, with an official native static-library archive of 648,415 bytes, SHA-256 `f78fe5a009a6427a487815cc84bf88f34a1efee7d859cdb060785703a6f8b906`. Including this fifth archive, the download used 470,711,086 bytes. The four larger archives accounted for 637,660,569 bytes expanded and supplied 737 staged files totaling 520,523,682 bytes. The benchmark's linked phonemizer carries transitive GPL obligations and remains in development storage. A distribution decision needs the exact model rights, notices, and source-compliance obligations. [Phonemizer license](https://github.com/csukuangfj/piper-phonemize/blob/master/LICENSE.md)

The converted Piper ONNX SHA-256 is `8ceba58a4b540d4e7e7e24ad079cf0d92762a4fd334e059f12940787c6c37b3d` at 63,531,507 bytes. It differs from the original upstream weight file pinned in the preliminary benchmark plan. The Kokoro ONNX SHA-256 is `b40f62b166ac8164b0627ef48a0b358eda0985e272fb03ef5252e7206305da11` at 325,560,556 bytes. Both runtimes shipped the same inspected ARM64 ONNX Runtime DLL, SHA-256 `968d081836cad9af537105f59e34d4997bca2ce6d78ff39d3e47660620e8a642`. Executable and DLL PE headers and file hashes were recorded.

The two-paragraph output contains 740,212 frames at 22,050 Hz, with the first paragraph ending at sample 279,199. The fifteen-paragraph output contains 6,101,949 frames and fifteen strictly increasing segment offsets. Its sampled private-byte maximum was 715,083,776. Measured silence immediately at paragraph boundaries was short, up to 14.4 ms at the chosen quiet threshold. These are unpadded joins, for listening and possible explicit pause editing.

## Isolation and cancellation

The ignored Rust native qualification exercised the actual creation-time Job Object and zero-capability AppContainer runner with Piper 1.13.8. The successful lane emitted 270,247 frames and completed in 7.010 seconds including startup. Cancellation was signaled on the real generation-ready event for a 15-paragraph input. The lane ended after 2.884 seconds total, including initialization. The test confirmed the worker exited, no WAV was present in the canceled staging slot, and the disposable AppContainer profile was deleted. Total lane time is separate from time from cancellation to exit. See `.toolchain/mission-024b/isolated-voice.log`.

## Blind listening rubric

The listening folder contains three randomly labeled WAVs of the same original first paragraph, with one constant gain adjustment per file to target −23 LUFS. Label assignments are stored separately. A listener should compare the spoken text to the original and note time ranges for missing/repeated words, unexpected pauses or distortion. Score naturalness, intelligibility, pronunciation and articulation, cadence and emphasis, tonal consistency, and listening fatigue from 1 to 5. Record the listening device separately. Subjective scores and physical playback verification remain pending.

## Repeated current-runtime trials and exports

Current Piper completed three process-cold short trials plus one warmup and five additional calls on the same model instance. Median RTF was 0.240 for the three cold processes and 0.277 for the five warmed calls. Model initialization in the three cold processes took 3.201–5.632 seconds. The warm lane initialized once in 2.590 seconds. Some trials overlapped other qualification work. On the four-paragraph creator fixture, rate 0.85 produced 75.316 seconds and rate 1.15 produced 61.103 seconds with all four segment offsets. An initial round rejected empty punctuation-only sentence records. The corrected adapter skips empty records, validates nonempty sequences, and rejects paragraphs without pronounceable output. Both corrected WAVs decoded correctly. Further listening and rate-limit verification remain open.

The selected current Piper runtime passed zero-capability AppContainer synthesis and cancellation. It wrote 274,152 mono frames in the successful lane. The canceled process exited 15 ms after the test signaled cancellation and published no WAV. The new AppContainer profile was deleted. Raw evidence is in `.toolchain/mission-024b/isolated-current-voice.log`.

The 33.570-second generated WAV was loaded at sample 864,000 (18 seconds), alongside original video sound, music and effects. Independent video decode verified ordered clip identity. Independent PCM decode measured narration correlation of 1.0000 at that offset and amplitude ratios of 0.4804–0.4806 against the input. The expected ratio is 0.85 × 0.80 × 1/√2 after the mixer and stereo conversion. An initial test incorrectly assumed an unattenuated format conversion. Project serialization round-tripped and all input SHA-256 values matched.

| Production | Duration | Video frames | Decoded audio samples per channel | Export and verification |
| --- | ---: | ---: | ---: | ---: |
| 6 × 10 seconds | 60.000 s | 1,800 | 2,880,000 | 8.545 s |
| 12 × 10 seconds | 120.000 s | 3,600 | 5,760,000 | 16.788 s |
| 20 × 6 seconds | 120.000 s | 3,600 | 5,760,000 | 21.128 s |

All outputs were 1280 × 720 H.264 with AAC stereo at 48 kHz. The disposable native Library registered the full generated WAV and resolved its unchanged file identity. Exact desktop replay on frozen 0.1.25 used a separately cut two-second speech fixture. The corrected disposable catalog included the required video controls. The desktop replay passed the existing Library-to-Studio action, isolated metadata and waveform, fade edit, undo/redo, and mixed-preview readiness in 4.416 seconds. The unmuted media clock reached 0.270 seconds. Physical playback, the native picker and action-specific Narrator remain open. The initial desktop replay stopped because its disposable catalog lacked the video fixtures. Evidence remains in the two `.toolchain/mission-024b/desktop-*` run folders.

The TypeScript production build, Rust format check, aggregate native Check, and 39 ARM64 unit tests passed. Baseline installed 0.1.19 and owner settings hashes still match. The later integration justified a separate 0.1.26 candidate. See the integration and exact replay sections.

## Voice Studio integration

Voice Studio now runs in the existing Studio workspace. The panel reports the verified local pack state, exposes the English (US) LJSpeech voice, supports supported speaking rates, generates a cached voice sample, and accepts a bounded narration script. It publishes validated local WAVs with script and generation provenance. Generated narration can be played, saved without overwrite, registered as a regular Media Library item, or placed at the current sample-clock playhead. When the selection exceeds the remaining project time, the placement action explains the mismatch. The existing mixer and edit controls handle placed narration.

The native integration exercises model integrity, actual generation, cache identity, original script persistence, segment offsets, PCM validation, Library duplicate prevention and opaque identity, WAV Save with exact SHA-256, second save rejection, cancellation, and generated playback access after model removal. Its ARM64 lane passed both tests. The product worker uses a separately recovered AppContainer journal and a pinned 361-entry dependency manifest. The one-model adapter avoids overlapping Studio generation jobs through Studio's existing cancelable work state. It uses files for private script data and suppresses raw worker errors in IPC.

The ARM64 development desktop passed voice selection state, two preview requests with the same cached WAV identifier, generation and correctly timed owned WAV delivery, fresh history, Library handoff, and placement at 48,000 project samples. The accessible tree exposed the expected named controls and the responsive check found no horizontal scrolling at 650 px. This run used a preverified optional pack in the disposable profile. The first computer-use native picker attempt returned an expired continuation and lost the target on recovery. It established no native picker completion or cancellation evidence.

The 0.1.26 executable and unsigned NSIS ARM64 installer are frozen in `.toolchain/mission-024b/candidate/0.1.26`. The executable SHA-256 is `BFBCB44E449C54F6AB9FCF0143378717F92A7467C07145A993067316AF0A9A6E`. The installer SHA-256 is `CDCBCACFD3BB04C74974B493B6ACF2BD158D872328F75DEA219BA8C5597D7072`. Both are present in the [integrity manifest](../../.toolchain/mission-024b/candidate/0.1.26/integrity.json). The release folder includes [release notes](../../.toolchain/mission-024b/candidate/0.1.26/RELEASE_NOTES.md), [recovery](../../.toolchain/mission-024b/candidate/0.1.26/RECOVERY.md), and [optional-model dependencies and terms](../../.toolchain/mission-024b/candidate/0.1.26/MODEL_DEPENDENCIES.md). The portable file listing contains the core executable, four existing media tools and three existing licenses. The local Voice pack is a separate development fixture.

Release classifications distinguish local development qualification from independent installer, owner activation, distribution and production. Commercial model and voice rights review, external dependency notices, Authenticode, independent installer upgrade and rollback, production update infrastructure, subjective listening, human-audible preview, measured A/V sync, full-sequence playback, and physical accessibility remain open. The unresolved historical Windows endpoint and Windows Security attribution have separate backlogs. The optional developer pack supports one engine and one US English voice. Advanced pronunciation edits, additional voices, segment regeneration, preview audio streaming, and longer interactive load qualification require separate evidence.

## Exact 0.1.26 replay

The ordinary replay reached the main window in 868 ms, recorded no endpoints for the XEN process in the sampled snapshot, and closed normally. The first ordinary attempt requested shutdown before the window settled and completed shutdown on the cleanup retry. The repeated run allowed startup to settle. Both used the same executable SHA-256. The instrumented replay used an intentional loopback-only WebView2 QA endpoint. It passed the installed-feature voice route, cache reuse, native catalog identity, placement at sample 48,000, the named accessible control check and the 650 px layout check. It exited normally through Studio. The measured generation action took 10.125 seconds.

The exact frozen desktop delivered a 63,744-sample narration and 133,020-sample cached preview, both at 22,050 Hz. Both decoded independently and matched their provenance WAV hashes. The retained narration script matched its original UTF-8 hash. The replay used a seeded pack in a disposable profile. The installer was built but was not run on the owner account. The exact replay, snapshots and WAV checks are in [the 0.1.26 evidence directory](../../.toolchain/mission-024b/voice-desktop-20261125-211623).

The second exact run verified Library navigation during a longer active generation, then used the visible Cancel operation button. The UI confirmed cancellation in 632 ms, the previously placed clip remained, and the narration history gained no additional WAV. The same frozen binary exited normally. [Cancellation replay](../../.toolchain/mission-024b/voice-desktop-20261125-212003/desktop.json)

The local optional pack recipe reproduced all 361 pinned files with matching SHA-256. An initial recipe run matched the Sherpa DLL in two PowerShell switch rules. The repaired dispatcher selected a single source and passed the full test. Candidate binaries stayed at the recorded digest.

A separate exact replay changed the existing Appearance setting to Light and Dark, opened Voice Studio in each mode, and verified Auto against both emulated Windows color preferences. [Theme evidence](../../.toolchain/mission-024b/voice-desktop-20261125-212413/desktop.json)

All seven final Windows ARM64 regression lanes passed. The isolated Studio run included full format and audio checks, project round-trip, malformed and scoped catalog cases, interruption, and independent decode of the previous mixed export matrix. The generated-narration matrix and the current-engine isolation lane remain separately recorded. [Native status log](../../.toolchain/mission-024b/native-regression-status.log) · [Final Studio log](../../.toolchain/mission-024b/native-final-StudioIsolated.log)