# Mission 023 qualification report

## A. Executive summary

Mission 023 implements a non-destructive, duration-proportional timeline and extends the native isolated sequence pipeline to twenty clips. The primary twelve-clip and twenty-clip production cases independently decoded to 120.000 seconds, 3,600 frames and 5,760,000 audio samples on Surface Pro X. Install and public-release gates remain separate.

## B. Mission and requirements

The [archived mission](../missions/MISSION_023.md) matches its original attachment at SHA-256 `57B7CBAE7C5F4694BCF4C47DAC2E5C83D6DB1B787FEE0E61B9CE4F2F57A7C0C0`. Work used `codex/xen-mission-023` with inherited changes preserved. The [master inventory](XEN_MASTER_PRODUCT_REQUIREMENTS.md) retains all 171 inherited rows and adds XEN-TL-001 through XEN-TL-007. Existing Library IDs and defects remain. Owner text for 4+15 is outstanding.

## C. Active and candidate versions

Installed 0.1.19, frozen 0.1.20–0.1.23, and their existing recovery procedures remain protected. The new candidate is 0.1.24. See Y for candidate status and checksums.

## D. Research and architecture

Shotcut, Kdenlive, MLT, OpenShot, OpenTimelineIO, and FFmpeg informed the timeline and capacity model. XEN retains the existing native worker and exporter with no new runtime libraries. [Research and decisions](XEN_MISSION_023_ARCHITECTURE.md)

## E. Eight-clip limit

The previous restriction lived in Rust import, Library handoff, native project validation, the snapshot contract and one hardcoded Library UI check. The underlying graph already represented ordered variable-length clips and deduplicated repeated input identities. More inputs increase decoder work, handle count and graph size. Batch preview generation was a separate source of latency. The new implementation registers sources before generating previews.

## F. Capacity and limitations

Schema 4 permits twenty clip instances on one ordered sequence and caps total source duration at one hour, including optional cards. The tested 20-instance workload used 20 distinct source identities, a 120-second 720p output and mixed input rates and dimensions in its last rows. The one-hour validation ceiling is not a performance qualification. Longer and higher-resolution workloads remain untested.

## G. Timeline data model

Clip UUIDs identify editable instances. Read-only file fingerprints identify sources. Native validates trim bounds against decoded source-frame time. Integer microseconds are added to compute contiguous track offsets. Exports use a 30 fps normalized time base. The same file can appear several times and share its proxy.

## H. Schema and compatibility

Schemas 1 and 2 open as existing single-clip projects. Schema 3 keeps its legacy eight-clip bound and order. Expanding beyond eight writes schema 4. The existing compatibility write path remains for single clips in older schemas. Schema 4 stays explicit after shrinking. Older executables may open their own projects and reject schema 4. The native 9-, 12- and 20-clip samples atomically saved and reopened with matching IDs, ranges and order. Original project data was not used.

## I. Studio interface

Studio retains its native Windows menus, preview, clip list, inspector, composition controls and export commands. The functional timeline adds a ruler, proportional clip widths, zoom and Fit, scrubber, global position, source state, audition controls and timeline edit controls. Native picker and Library remain available.
The exact 0.1.24 replay opened a copied disposable catalog, added a clip by opaque Library drag, used the selection button for a second clip, and checked duration-proportional geometry, zoom and Fit. It snapped a split, restored the left and right clip identities through undo/redo, and reordered by drag. The exact native command refused oversized and missing-ID batches without changing the project. A twelve-instance Library batch succeeded, and its timeline was visible in all three themes. At a 650 CSS-pixel viewport there was no document-level horizontal overflow. The WebView accessibility tree exposed a named Sequence playhead slider. These are instrumented test actions. Physical input, forced colors and audible Narrator remain separate.

[Dark timeline](../../.toolchain/mission-023/desktop-20261125-061157/studio-timeline-dark.png) · [Light timeline](../../.toolchain/mission-023/desktop-20261125-061157/studio-timeline-light.png) · [Narrow view](../../.toolchain/mission-023/desktop-20261125-061157/studio-timeline-narrow.png) · [Exact desktop checks](../../.toolchain/mission-023/desktop-20261125-061157/desktop.json)

## J. Timeline editing

An ordered magnetic sequence defines reorder, trim and delete. Later clips move to fill changes in length. A user can select from the timeline or clip list, remove an instance, duplicate, reorder or split with the underlying native editor. Delete on the timeline affects a clip instance.

## K. Trim and split

Source frame boundaries are measured by FFprobe. Trims snap to the nearest measured boundary. Adjacent split ranges meet at a single valid source boundary and preserve total source duration. The existing clip ID stays with the left segment and a new ID identifies the right. Endpoint splits are refused. VFR retains source timestamps and uses existing per-segment 30 fps export rounding.

## L. Drag and drop

The timeline reorders by opaque clip UUID and before-target UUID. Library drag on the Studio navigation target adds authorized asset IDs through the native resolver. Existing buttons provide keyboard paths. File paths and ordinary external file drops do not confer authorization. Native import remains the file-picker path.

## M. Undo and redo

History is in memory and limited to 32 timeline changes and at most 40 retained sources. Restore reuses still-owned source references and validated project data. Divergent edits clear redo, save state is compared against the last saved project, and reopening resets session history. Composition cards retain their separate workflow.

## N. Continuous preview

Playback seeks to the selected clip's source in-point, follows actual WebView2 playback time, stops at its out-point and continues through the next authorized clip. A cold transition can pause for proxy generation, with a visible preparation stage. The exact app crossed from an unmuted audio-bearing clip to a silent clip, then paused after the second media clock advanced. The measured 3.129 seconds includes the final 0.6 seconds of the first clip, preparation, test polling and the observed second-clip progression. Resume, full-project end-to-end playback and seamless audio continuity remain separately tracked. A visible four-second playback stall stops the sequence and displays an error. Intro and outro cards keep the existing composition preview and export workflow. The clip transport covers the video sequence.

## O. Audio and sync

Exports retained audible-range PCM energy in generated tone intervals and silence in silent slots. Output independently decoded as AAC, 48 kHz stereo. Media-clock progression is distinct from Surface endpoint audibility, long-session recurrence and measured A/V sync. Keep XEN-PLAY-001 and human acceptance open.

## P. Proxies and cache

All twenty benchmark source registrations completed without a proxy. Studio prepares a verified owned proxy when needed. A source can share one proxy across its clip instances. The timeline keeps at most three prepared source proxies, each below the existing 48 MiB bound. The selected-source protocol exposes only a verified owned proxy. Library analysis and thumbnails continue to use separate scoped work.

## Q. Twelve clips

Twelve distinct 10-second 1280 × 720 clips rendered and verified in 83.807 seconds including 76.451 seconds of rendering. Independent video decoding checked every marker frame and the order of all twelve clips. Output contained 3,600 H.264 frames and 5,760,000 decoded PCM samples. Source hashes matched.

## R. Production matrix

| Case | Sequence | Verified duration | Decoded frames | Render | Pipeline |
| --- | --- | ---: | ---: | ---: | ---: |
| A | 3 × 10 s | 30.000 s | 900 | 4.852 s | 8.157 s |
| B | 5 × 6 s | 30.000 s | 900 | 5.185 s | 8.313 s |
| C | 6 × 10 s | 60.000 s | 1,800 | 18.253 s | 21.804 s |
| Baseline | 8 × 10 s | 80.000 s | 2,400 | 40.352 s | 44.802 s |
| D | 9 × 10 s | 90.000 s | 2,700 | 35.244 s | 40.028 s |
| E | 12 × 10 s | 120.000 s | 3,600 | 76.451 s | 83.807 s |
| F | 20 × 6 s | 120.000 s | 3,600 | 67.750 s | 79.923 s |
| G | Mixed 5-instance portrait output | 14.000 s | 420 | 2.094 s | 5.885 s |

Mixed input used 24, 25 and 30 fps, landscape and portrait, audio and silent intervals, trims and repeated contiguous source ranges. The fixture's static per-source colors identify segments. Those color checks alone do not independently distinguish individual offsets within a constant-color source.

## S. Output verification

Native export performed stream checks and complete decode before no-overwrite publication. A distinct verifier used pinned FFprobe with frame counting and FFmpeg decoding of full video and PCM. The harness checked duration within one 30 fps frame, resolution, normalized frame rate, codec, channels, sample rate, RGB markers in order, and tone versus silence. The 120-second outputs measured exactly 120.000 seconds at container precision. The benchmark verified all twenty SHA-256 identities before and after export. [Raw matrix](../../.toolchain/mission-023/production-matrix.log)

## T. Performance and resource consumption

The twenty-source frame-clock registrations totaled 56.853 seconds across the production matrix. Generation time was excluded. The sample recorded up to 301.4 MiB private memory and 283.9 MiB working set for an FFmpeg process, with up to 1,508 handles. FFprobe peaked at 28.4 MiB private and 30.9 MiB working set. Native production worker samples did not include the app WebView tree. The exact instrumented desktop run sampled 346.3 MiB aggregate private memory and 693.4 MiB aggregate working set across the app, WebView2 and observed workers. Shared pages can inflate the aggregate working set. The WebView UI became reachable in 1.514 seconds, the Library drag import completed in 1.570 seconds, and the first owned preview was ready in 1.940 seconds. Times are individual runs on generated clips, with ordinary machine contention. Repeated percentile measurements, 1080p and longer tests remain open. [Worker sample](../../.toolchain/mission-023/production-matrix-media-resources.ndjson)

## U. Library and Download

The native Library resolver and Download-to-Library handoff remain unchanged. Native file and opaque Library IDs converge at Studio registration. Failed validation is atomic for a batch. Exact overlapping Download, Library analysis, preview and export remain separate concurrency cases. Library background work still yields to foreground work.

## V. Security and Windows prompt

AppContainer remains required for multi-clip work. Native paths, typed IPC, source identity, render and cache grants and no-overwrite publication remain in force. No app network listener was added. XEN-LIB-004 remains unattributed. [Updated threat model](../xen-studio/SECURITY_THREAT_MODEL.md)
An ordinary exact copied-profile launch reached its normal window in 230 ms and closed normally. Fourteen socket samples showed outbound WebView2 HTTPS and no listening socket or bound UDP endpoint. The instrumented run exposed its intentional loopback listener on `127.0.0.1:64788`. Neither run sampled PickerHost. Previous positive prompt evidence remains, with no triggering process or socket attributed. No Windows security settings changed. [Ordinary startup](../../.toolchain/mission-023/desktop-20261125-061157/ordinary-startup.json) · [Instrumented trace](../../.toolchain/mission-023/desktop-20261125-061157/instrumented-resources.ndjson)

## W. Recovery and watchdogs

Existing bounded native worker deadlines, cancellation and export receipts are retained. Project JSON commits atomically. The original media remains read-only. Normal ordinary shutdown passed. The instrumented wrapper observed that the candidate exited but did not record its shutdown exit code. Session history is volatile by design and does not autosave unsaved timeline edits after interruption. Recovery evidence distinguishes project-save replacement, render, verification, publication, and shutdown.

## X. Regressions

Aggregate Check, 39 default Rust tests, five Download integration tests, applicable isolated recovery tests, five worker lifecycle tests, an AppContainer boundary test, and eight isolated Studio/Library regressions passed. The isolated sequence regression verified source-frame split, undo, redo, ordered audio, no-overwrite and cancellation during verification. Recovery replay verified project save interruption and unpublished/published sequence recovery across two restarts. The boundary test exercised file, child-process and local network controls. The live external HTTPS arm was outside that run.

The first production test compile lacked imports and the first benchmark invocation omitted the existing test-only AppContainer flag. The corrected benchmark passed. One early Studio/Library run lacked its disposable junction fixture. Its failed log remains beside the independently logged eight-test replay that passed. The first exact desktop harness did not recognize string-valued native IPC rejection details. The corrected harness passed against the same frozen executable. All historical 022D results remain intact. No candidate replacement occurred during desktop qualification. A CSS trailing blank line was removed in source after freezing. The frontend rebuild matched the embedded frontend asset hashes byte for byte.

[Native statuses](../../.toolchain/mission-023/native-status.log) · [Corrected Studio/Library replay](../../.toolchain/mission-023/native-StudioIsolated-Replay.log) · [Isolated recovery](../../.toolchain/mission-023/native-RecoveryIsolated.log) · [Worker lifecycle](../../.toolchain/mission-023/native-WorkerLifecycle.log) · [AppContainer boundary](../../.toolchain/mission-023/native-IsolateStudio.log)

## Y. Frozen ARM64 candidate

The single unsigned 0.1.24 freeze matches Windows ARM64 PE `0xAA64`, uses the installed feature, and carries the pinned portable tools and notices. All ten recorded hashes matched. The exact executable used for both desktop lanes matched the package SHA-256. 0.1.19 executable and settings hashes were unchanged and the owner profile still had no Library catalog. The copied QA source catalog also retained its hash.

| Frozen artifact | SHA-256 |
| --- | --- |
| Installer | `DEF83941FB06DC3C82BD5876E67C78FE635B9E1A1E88A4C4B260B97E1C9D99B0` |
| ARM64 executable | `738247B03C2B5860C3A0C1BB4AB42EEB8AA0F23C98AF12FDBC0A678D2F38E2BB` |

[Installer](../../.toolchain/mission-023/candidate/0.1.24/setup.exe) · [Portable payload](../../.toolchain/mission-023/candidate/0.1.24/portable/) · [Integrity](../../.toolchain/mission-023/candidate/0.1.24/integrity.json) · [Release notes](../../.toolchain/mission-023/candidate/0.1.24/RELEASE_NOTES.md) · [Recovery](../../.toolchain/mission-023/candidate/0.1.24/RECOVERY.md) · [Exact replay identity](../../.toolchain/mission-023/desktop-20261125-061157/replay.json)

## Z. Readiness and Mission 024

Development readiness passed on this ARM64 baseline. The release-candidate phase remains partial pending human inputs, broader simultaneous work and independently registered installer qualification. Public distribution and production are blocked. The export UI retains the verified native destination, status, cancel and completion controls. Output-folder reveal and more presets were left outside the candidate. Local activation stays on 0.1.19. Independent NSIS fresh install, upgrade, registration and rollback are deferred at the owner's direction. Windows Security prompt attribution, audible playback and measured sync, human Narrator and input checks, Authenticode, production update infrastructure, commercial review and the authoritative 4+15 text remain open.

The Studio model establishes source and clip identities, integer timing, isolated staged processing, and edit history for future audio work. Multitrack audio, generated narration, music, gain/fades, captions, overlays, templates, account and administration capabilities remain in the [master requirements](XEN_MASTER_PRODUCT_REQUIREMENTS.md) and [roadmap](FUTURE_ROADMAP.md). Mission 024 implementation requires separate authorization.
