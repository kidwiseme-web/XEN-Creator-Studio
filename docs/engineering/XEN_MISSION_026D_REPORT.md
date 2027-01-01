# Mission 026D A–Z qualification report

## A. Executive summary

**VERIFIED** for the tested long repeated-source rendering path. On Windows ARM64, the isolated 12- and 20-clip Widescreen outputs each decoded to 3,600 video frames and 5,760,000 mono PCM samples. The graph isolates each timeline occurrence while keeping one authorized disk snapshot for shared sources. The optimized package is an unsigned development increment. Local activation remains a separate decision.

## B. Requirements and continuity

The [archived Mission 026D directive](../missions/MISSION_026D.md) is the current scope. Work remains on codex/xen-mission-026d. Earlier production functions, security and open gates are carried forward through the [master backlog](MASTER_BACKLOG.md) and [verification matrix](VERIFICATION_MATRIX.md). All 50 reference images and both owner archives matched their existing hashes. The [026C audit](XEN_MISSION_026C_ASSET_AUDIT.md) retains their categories, source mappings and release scope. [Hash check](../../.toolchain/mission-026d/visual-integrity.json) No new visual assets, capability execution or identity features were introduced.

## C. Installed and frozen release integrity

**VERIFIED.** The installed 0.1.19 executable and live settings match the prior SHA-256 baselines. All 113 entries in eleven frozen integrity manifests verified, including the 102 historical entries and all 11 candidate entries. [Read-only integrity receipt](../../.toolchain/mission-026d/integrity-recheck.json)

## D. Original allocation failure

**VERIFIED** as a historical production failure, with a controlled reconstruction of the graph pressure. On 0.1.31 the AppContainer FFmpeg run returned an allocation error before publication. The exact fixture was previously discarded. The controlled reconstruction used a 370,277-byte synthetic 320×240 H.264 source, 30 fps, 12 ten-second branches scaled and padded to 1920×1080, pinned FFmpeg N-128970-g11337618b2-20261116 and a null output. The shared-graph run was terminated intentionally when its sampled private commit crossed the bounded stop. [026C production failure](../../.toolchain/mission-026c/audiovisual-production-final.log) · [Controlled command and results](../../.toolchain/mission-026d/graph-ab/receipt.json)

## E. Root cause

The A/B held the filter nodes, source bytes and normalized test output constant. Reusing one FFmpeg input stream caused decoded data to fan out across the branches while concat consumed clips in sequence. Allocation pressure came from that shared-input execution. The A/B did not measure exact FFmpeg queue/link ownership. The historic failed render included encoding, audio and graphics. The minimal diagnostic isolate excluded those.

## F. Rendering architecture

Use independent read positions for each occurrence of an authorized clip, with the same FFmpeg decoding/normalization/publication architecture. Serialize one staged snapshot per exact source path per worker job. Per-clip seeks, scaling, format, audio, ordering and source identity checks continue through the existing pipeline. Direct FFmpeg guard aborts on excessive queued frames. Pre-rendered segment concatenation could reduce some codec pressure further, at the cost of additional storage, intermediate publication and feature regression risk. No segment storage was added. [Decision and limits](XEN_MISSION_026D_ARCHITECTURE.md#local-rendering-and-resource-controls)

## G. Repeated-source correctness

**VERIFIED** for the selected native cases. The portable package recorded one video source for repeated clip occurrences. Reopen recovered attachments from its verified receipts. The two guarded long repeated cases retained 30 fps normalization and independent decode counts and yielded the same PCM digest. This checks their rendered audio content equality, with separate visual-order marker evidence where available.

## H. Resource Intelligence

A bounded Guardian ring stores typed, session-only results and optional Windows Job Object peak memory. The explicit refresh preserves control focus. Diagnostic fields carry no media names, paths or raw stderr. Process A/B counters measured private commit and working set. Production test job peaks include worker allocations during the operation and exclude unrelated desktop processes. CPU/GPU/VRAM attribution, thermal data and system-wide memory history were not obtained. [Windows definition](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_extended_limit_information)

## I. Preflight and scheduling

**PARTIALLY VERIFIED.** Existing clip, frame, duration and worker capability bounds remain. Input staging checks real bytes for each unique source plus 64 MiB headroom. Package and output destinations retain their existing guards. One active Studio operation and broker lock remain in effect. Download is independently serial. A unified scheduler, empirical system-commit admission threshold, prioritization and storage time prediction remain open.

## J. Memory, storage and worker watchdogs

The sequence FFmpeg guard limits queued frames to 384. This is an operational frame limit and cannot express a guaranteed byte ceiling. A typed terminal error drives the existing failed-publication and cleanup paths. Job creation-time assignment, cancellation, deadlines, journal validation and source identity checks are preserved. The bounded filesystem test exercised actual NTFS capacity and reported the expected capacity, access and simulated file-read classifications. Sustained cross-workspace memory pressure and actual I/O device exhaustion remain open.

## K. Production benchmark ledger

| Benchmark | Scope | Outcome |
| --- | --- | --- |
| A | 12 distinct paths with distinct Windows file identities, 10 seconds each | VERIFIED. 3,600 frames and 5,760,000 PCM samples |
| B | 12 references to one authorized video, 10 seconds each | VERIFIED. 3,600 frames and 5,760,000 PCM samples |
| C | 20 references to one authorized video, 6 seconds each | VERIFIED. 3,600 frames and 5,760,000 PCM samples |
| D | Mixed repeated and distinct sources | VERIFIED. Five independently verified segments, 420 frames and 672,000 PCM samples |
| E | Repeated source with varied trims | VERIFIED. Marker order and exact per-clip trim tests passed in the five-segment production |
| F | Narration, music, effects, captions, title, logo, graphic cards and transition | VERIFIED. 900 frames and 1,440,000 PCM samples before and after package reopen, identical PCM digest |
| G | Save and reopen | VERIFIED. The exact app reopened the two-clip plain project in a fresh profile, reauthorized video/audio/logo, and rendered 600 frames and 960,000 matching PCM samples |
| H | Package, reopen, restore bindings and render | VERIFIED. Guarded B/C tested through full portable reopen |
| I | Concurrent heavyweight work | PARTIALLY VERIFIED. The exact app returned the expected busy result for a competing preview during export. Download-plus-render throughput remains unmeasured |
| J | Cancel without publication or source changes | VERIFIED. The frozen app canceled a 12-clip repeated-source 1080p export at 1% rendering progress. The destination stayed absent, Guardian recorded cancellation and all 12 timeline clips remained |
| K | Bounded exhaustion and retry | VERIFIED. The test-only one-frame ceiling returned a typed memory failure. No output or journal remained and a normal retry published |

[Guarded repeated](../../.toolchain/mission-026d/guarded-repeated.log) · [Guarded distinct](../../.toolchain/mission-026d/guarded-distinct.log) · [Mixed sequence](../../.toolchain/mission-026d/sequence-mixed.log) · [Finishing](../../.toolchain/mission-026d/guarded-finishing.log) · [Cancellation and bounded exhaustion](../../.toolchain/mission-026d/sequence-cancel.log) · [Exact active-render cancellation](../../.toolchain/mission-026d/desktop-20261127-035727/desktop.json) · [Cancellation screenshot](../../.toolchain/mission-026d/desktop-20261127-035727/native-picker-render-canceled.png)

## L. Independent media verification

Headless pinned FFprobe counted actual decoded frames at the expected dimensions. A separate FFmpeg invocation verified decoded mono 48 kHz samples and SHA-256. XEN also verified the staged output before no-overwrite publication. Source and package dependencies were compared byte-for-byte. The exact frozen executable also produced a 20-second, two-clip MP4 from one selected video. Independent decoding confirmed 600 H.264 frames at 30 fps and 960,000 mono 48 kHz PCM samples. Physical listening and perceived synchronization remain separate gates. [Exact output verification](../../.toolchain/mission-026d/exact-media-verification.json) · [Reopened render verification](../../.toolchain/mission-026d/exact-reopened-media.json) · [Reopened-project desktop replay](../../.toolchain/mission-026d/desktop-20261127-035910/desktop.json)

## M. Performance comparison

| Case | Time | Peak memory |
| --- | ---: | ---: |
| Shared-stream controlled isolate | 3.42 s to bounded stop | 1,632,788,480 bytes sampled private commit |
| Independent-stream controlled isolate | 7.08 s to completion | 118,673,408 bytes private commit |
| 12 repeated guarded 1080p production | 70.109 s render plus internal verification | 452,579,328 bytes peak media Job Object memory |
| 20 repeated guarded 1080p production | 72.318 s render plus internal verification | 565,596,160 bytes peak media Job Object memory |
| 12 distinct guarded 1080p production | 59.529 s render plus internal verification | 452,812,800 bytes peak media Job Object memory |
| 20 distinct guarded 1080p production | 45.235 s render plus internal verification | 566,403,072 bytes peak media Job Object memory |

Process and Job Object metrics use distinct APIs. The guarded repeated measurements overlapped optimized compilation on this host and serve as qualification observations. They are not dedicated battery, thermal or throughput comparisons. Fixture-specific package/reopen timings are in the [native receipt](../../.toolchain/mission-026d/guarded-repeated.log).

## N. Cloud research

**VERIFIED** as current documentation review. Eleven providers are recorded with published allowances, caveats and applicability. Availability, prices, eligibility and terms require recheck before any future pilot. [Official-source matrix](XEN_MISSION_026D_ARCHITECTURE.md#compute-fabric-research)

## O. Oracle

**PARTIALLY VERIFIED.** OCI A1 is a possible synthetic ARM Linux lab subject to region and capacity. Oracle currently documents 1,500 OCPU-hours and 9,000 GB-hours per month, equivalent to 2 OCPUs and 12 GB. No VM, GPU or Windows AppContainer worker was qualified. [Oracle limits](https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm)

## P. Kaggle, Colab and other hosts

**PARTIALLY VERIFIED.** The interactive notebook lanes and the CI, control plane, database and temporary trial lanes are documented. Colab Free excludes distributed workers. No provider was qualified for native sustained production. [Kaggle](https://www.kaggle.com/docs/notebooks) · [Colab](https://research.google.com/colaboratory/faq.html) · [Other providers](XEN_MISSION_026D_ARCHITECTURE.md#compute-fabric-research)

## Q. Compute Fabric

Local Windows ARM64 is the only eligible execution path. The documented future registry makes capability, architecture, trust, capacity, retention, load and cost explicit. Remote dispatch requires consent and verifiable data and worker scope. [Compute Fabric handoff](XEN_MISSION_026D_ARCHITECTURE.md#compute-fabric-handoff)

## R. Conditional setup

**NOT REQUIRED.** Local correction addresses the reproduced failure. No hosted account, remote runner, storage, credentials, service registration or trial was created. No cost was incurred.

## S. Cloud privacy, budget and quota

Future routing requires a hard zero-cost decision across compute, storage and egress and explicit authorization for an approved data class. A pilot should use synthetic media with separately verified signed artifacts and cleanup. Remote trust, quota errors and interruption remain design obligations. [Threat model](../xen-studio/SECURITY_THREAT_MODEL.md#mission-026d-sequence-and-remote-compute-boundaries)

## T. Startup performance

The historical 350/627 ms and 181/36 ms observations measured window detection. Fresh profile creation, WebView engine cache, process scheduling and timing granularity can all shift the result. Current methodology times process launch to the native window with ordinary flags. Desktop QA also observes navigation, paint when available, and a working frontend under a loopback-only debugger. This distinguishes the metrics. On the Surface Pro X, all 16 launches in two comparison series closed normally. The runner measures the main window at a 60 ms polling interval.

| Build | First launch on fresh app and WebView data | Three reused-profile samples, median and range |
| --- | ---: | ---: |
| 0.1.29 | 163 ms | 129 ms, 116–212 ms |
| 0.1.30 | 1,166 ms | 213 ms, 141–318 ms |
| 0.1.31 | 227 ms | 124 ms, 107–181 ms |
| 0.1.32 | 677 ms | 280 ms, 133–304 ms |

The first fresh launch was the newer build in each series. These samples reproduce a first-run gap and differ from the earlier reused-profile ordering. Disk, WebView engine and machine caches remain shared. Rendering benchmarks were also running. The phased 0.1.32 QA run measured DOMContentLoaded at 734.4 ms and automated detection of the app shell 4,453 ms after spawn. First contentful paint was unavailable. That automation figure includes connection overhead. A causal trace that also measures input and workspace readiness remains open. [Historical profile series](../../.toolchain/mission-026d/historical-profile-startup.json) · [Current profile series](../../.toolchain/mission-026d/reused-profile-startup.json) · [Instrumented desktop](../../.toolchain/mission-026d/desktop-20261127-013400/desktop.json)

## U. Native picker qualification

**VERIFIED** for the tested exact executable. Native Win32 dialogs handled video cancellation and selection, WAV and PNG import, plain project Save As, portable package save/import, custom template export/import, and MP4 output selection. A fresh disposable app profile accepted the exported template and reopened the saved plain project with source reauthorization required. The source profile refused to overwrite its existing template. [Output and exchange actions](../../.toolchain/mission-026d/desktop-20261127-014621/desktop.json) · [Separate-profile import and reopen](../../.toolchain/mission-026d/desktop-20261127-014939/desktop.json) · [Imported template](../../.toolchain/mission-026d/desktop-20261127-014939/native-picker-template.png) · [Reopened project](../../.toolchain/mission-026d/desktop-20261127-014939/native-picker-reopened-project.png)

Initial UI Automation could not reliably discover or invoke the controls. A later probe used the default Desktop destination during Save As. The synthetic Untitled.xenproj was content-verified and moved into the disposable fixture directory with its SHA-256 intact. The corrected driver verified the native filename before confirming. Opening Production templates immediately on entering Projects could also leave its list empty while the initial catalog request was pending. Opening the tab again loaded the list. The timing defect remains open. [Fixture relocation](../../.toolchain/mission-026d/native-picker-fixture-relocation.json) · [Template list timing evidence](../../.toolchain/mission-026d/desktop-20261127-014341/desktop-failure.png)

## V. Installer and activation

**DEFERRED.** The exact installer is separate from the live registration. The same-account disposable profile supports app-level qualification. Windows Sandbox and Hyper-V management commands were unavailable in the observed session. No independent standard account or authorized second machine was available. Installer upgrade, shortcut, rollback, uninstallation, migration and production activation remain open. [Activation, backup and rollback procedure](XEN_MISSION_026D_ARCHITECTURE.md#activation-and-rollback)

## W. Guardian and global watchdog

AppContainer and Win32 Job Object ownership remain the actual enforcement boundaries. Guardian exposes local resource observations. Device availability, system pressure, worker identity, budget and cross-workspace contention are documented as broader control responsibilities. Hardware telemetry absent from Windows qualification is left unreported.

## X. Security, accessibility, recovery and regression

TypeScript and Vite passed, and the default native lane passed 53 tests with 49 opt-in tests. The existing default build retains least privilege, native selection, typed commands, no-overwrite publication and protected owner files. AppContainer local media, paired ordinary controls, isolated voice generation/cancel, worker crash reconciliation, NTFS boundary checks and durable project writes passed. The first isolation and worker lifecycle invocations omitted fixture environment paths and stopped at setup. Both passed after the existing synthetic fixtures were supplied. External HTTPS was outside this controlled lane. Existing Light, Dark, Auto, native commands and motion behavior remain under continuity gates. [AppContainer](../../.toolchain/mission-026d/worker-isolation-qualified.log) · [Worker recovery](../../.toolchain/mission-026d/worker-recovery-qualified.log) · [Project recovery](../../.toolchain/mission-026d/project-recovery-qualified.log) · [NTFS boundaries](../../.toolchain/mission-026d/worker-filesystem-qualified.log) Exact desktop checks are scoped by their receipt. Physical keyboard, touch, Narrator and audible/synchronized Qualcomm Aqstic playback remain open, as does attribution of the historical Windows Security prompt. [Default native lane](../../.toolchain/mission-026d/native-regressions.log) · [Playback history](XEN_PLAYBACK_INVESTIGATION.md)

## Y. ARM64 development freeze

**VERIFIED.** The exact optimized 0.1.32 executable reports PE machine 0xAA64 (ARM64), and the isolated desktop replay matched its frozen digest. Ordinary launch reached its window in 649 ms and closed normally. No endpoint owned by the main process was observed at the sample. The replay verified six template choices, real Media Library import, timing override, portable sizing, custom capture, typed capability metadata and focus/order on diagnostic refresh. The executable SHA-256 is 8EB1A9B6E5326CEEC9B75F9C2C1C0DD1B4A34D884DFA9262785F418BA1DD21DC. Windows Authenticode reported NotSigned for setup. The setup SHA-256 is 69F104F54B9325384663F6AD8B77DDBD718BFA110A021E5BACBFD02A4E2B3642. Setup execution is an independent gate. [Exact-byte receipt](../../.toolchain/mission-026d/desktop-20261127-013400/replay.json) · [Desktop actions](../../.toolchain/mission-026d/desktop-20261127-013400/desktop.json) · [Desktop screenshot](../../.toolchain/mission-026d/desktop-20261127-013400/production-templates.png) · [Freeze manifest](../../.toolchain/mission-026d/candidate/0.1.32/integrity.json)

## Z. Release disposition and handoff

Go for the native render correction and development qualification in the recorded scope. Independent Windows installer, physical accessibility, playback, startup attribution, cross-workspace resource pressure, the template-tab timing defect, public release and owner activation gates remain open. Scope for identity, optional connected services and verified one-time Super Admin provisioning is preserved in the [Mission 027 handoff](XEN_MISSION_026D_ARCHITECTURE.md#mission-027-handoff). Missions 027–029 remain unstarted.
