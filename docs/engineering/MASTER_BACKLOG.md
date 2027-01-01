# XEN master engineering backlog

Status applies to the acceptance criterion in each row. The [QA report](../QA_REPORT.md) keeps historical observations. Use [traceability](REQUIREMENTS_TRACEABILITY.md) to find the originating requirement and [verification](VERIFICATION_MATRIX.md) for the latest run. Update an existing ID when evidence changes.

| ID | Origin | Severity / priority | Status | Dependency and issue | Acceptance / verification | Evidence and next action |
| --- | --- | --- | --- | --- | --- | --- |
| XEN-SEC-001 | 003–004, 007, 010–012 | High / P0 | IN PROGRESS | Offline Studio AppContainer depends on a protected local store, Windows ACLs, and kill-on-close jobs | Verify scoped reads/writes, offline TCP, host-only publication, and confirmed cleanup on a clean ARM64 profile | [Mission 011](../xen-studio/WINDOWS_ARM64_WORKER_ISOLATION.md), [security register](SECURITY_REGISTER.md). Keep gated until release evidence. |
| XEN-SEC-002 | 003–004, 006 | High / P0 | OPEN | Downloader needs network by design. Current CONNECT gateway is an application boundary | Define a separate Windows egress/file model, verify authorized extraction and fail closed against synthetic denied destinations | [Security audit](../SECURITY_AUDIT.md). Design a distinct network broker before changes. |
| XEN-SEC-003 | 003, 007, 012 | High / P1 | OPEN | Tools ship pinned and hash-checked at packaging. Runtime substitution and advisory ancestry are unverified | Validate exact executable identity at launch and validate a signed update/rollback path | [Release inventory](../RELEASE_READINESS.md). Establish authenticated manifest and clean-host checks. |
| XEN-SEC-004 | 007, 009–012 | High / P1 | OPEN | Bound worker storage and resource use on the app-data volume | Demonstrate tested disk/resource limits and bounded cleanup with large fixtures on separate storage | [Threat model](../xen-studio/SECURITY_THREAT_MODEL.md). Measure copy overhead and plan a quota-backed volume. |
| XEN-SEC-005 | 012 | High / P1 | OPEN | Broker validation depends on local filesystem semantics and user-approved paths | Clean-profile replay for path aliases, reparse metadata, hard links, destination identity, and same-volume no-overwrite | [Security register](SECURITY_REGISTER.md). Extend filesystem fixture matrix. |
| XEN-REL-001 | 001–006, 015–016 | High / P1 | VERIFIED | Download staging and queue/history recovery after process interruption | Durable reservation before staging, verified identity before worker launch, idempotent reload before and after publication and history commit | [Mission 016 QA](../QA_REPORT.md). Kernel-call interiors and device power loss remain outside this result. |
| XEN-REL-002 | 008–012 | High / P1 | OPEN | Power loss, full disk and intermittent storage failure | Disposable VM or volume tests prove intact original/project, no incomplete publication, recovery retry and rollback | [QA](../QA_REPORT.md). Process termination and simulated exhaustion are separate evidence. |
| XEN-REL-003 | 004, 006, 008–012 | High / P0 | OPEN | Clean ARM64 profile / independent machine and extracted promotion gate | End-to-end Windows ARM64 regression, signed/versioned artifacts when applicable, preserved baseline, settings/profile isolation | [Release readiness](../RELEASE_READINESS.md). Arrange independent verification. |
| XEN-REL-004 | 010–012 | High / P1 | IN PROGRESS | AppContainer journal, source snapshots and host export ledger | Process interruption at all worker/host boundaries, idempotent recovery, source preservation, failure retention | [Verification](VERIFICATION_MATRIX.md). Add OS power-loss and disk-failure evidence before promotion. |
| XEN-A11Y-001 | 007–012 | High / P1 | OPEN | Continuous keyboard-only Studio and native dialog focus | From launch through all Studio operations, only OS keyboard input. Record focus after every native dialog and close decision | [Mission 011 accessibility](../xen-studio/MISSION_011_ACCESSIBILITY.md). Retain partial evidence and complete missing sequence. |
| XEN-A11Y-002 | 007–012 | High / P1 | OPEN | Narrator coverage and audible output | Capture Speech Recap and separately verify actual audio for trim/cards, saves, progress, errors and recovery | [Accessibility requirements](../xen-studio/ACCESSIBILITY_REQUIREMENTS.md). Run real screen-reader session with the complete synthetic project. |
| XEN-A11Y-003 | 004, 008–012 | Medium / P2 | OPEN | Physical touch and independent audible playback on Windows | Test real tap, scrub, scroll and touch targets. Confirm actual audio output with authorized media | [Mission 011 accessibility](../xen-studio/MISSION_011_ACCESSIBILITY.md). Verify on a touch device with an operator. |
| XEN-PERF-001 | 006–012 | Medium / P1 | IN PROGRESS | Bounded stress, large queue and WebView2 processing | Repeat equivalent multi-format runs, profile private bytes/CPU/handles and report p50/p95 startup, seek, render and cleanup. Avoid leak claims from working-set variation | [QA](../QA_REPORT.md). Increase fixture diversity and review copy costs. |
| XEN-PLAT-001 | 001–011 | Medium / P2 | BLOCKED | Some external sources require auth, rate limit, or lack authorized fixtures | Verify only authorized public URLs without credentials or access-control bypass. Distinguish restriction from defect | [Platform compatibility](../PLATFORM_COMPATIBILITY.md). Obtain approved Instagram feed/Pinterest fixtures and revisit restrictions as service permits. |
| XEN-PLAT-002 | 007, 012 | Medium / P2 | DEFERRED | Windows x64, driver matrix, additional WebView2 media | Test native installer and offline/online operation on supported OS and GPU combinations | [ARM64 feasibility](../xen-studio/ARM64_FEASIBILITY.md). Plan a second-host test and x64 build only when scheduled. |
| XEN-DIST-001 | 003, 007, 009–012 | High / P1 | OPEN | Licensing, signed distribution, privacy and ownership records | Pin provenance and source offers, complete license/privacy review, verify update/rollback and signing before public distribution | [Commercial readiness](../future-product/COMMERCIAL_READINESS.md). Resolve tool licensing and advisories before beta. |
| XEN-STUDIO-001 | 008–011 | High / P0 | VERIFIED | Existing single-clip composition, exact frame timing, no overwrite and reattachment | Actual Mission 011 extracted build produced fully decoded H.264/AAC and restored all originals. Release-specific revalidation is separate | [Mission 011 QA](../QA_REPORT.md). Preserve this verified historical baseline. |
| XEN-DL-001 | 001–006, 008–011 | High / P0 | VERIFIED | Historical Download core, persistence, formats and shell actions | Mission 011 extracted plus native suite passed the critical fixtures | [Mission 011 QA](../QA_REPORT.md). Re-run against each release candidate. |
| XEN-JOBS-001 | 006, 012 | Medium / P2 | DEFERRED | Formal background jobs need an approved concrete workload | Start with foreground in-process work plus durable queue recovery, then add scheduling only against a demonstrated need | [Architecture decisions](ARCHITECTURE_DECISIONS.md). Carry explicit user start and cancellation forward. |
| XEN-STUDIO-002 | 014 | Medium / P2 | OPEN | Cancellation during isolated preparation uses a Download message and can retain a stale in-progress notice | Cancel before worker launch and during active render. Show one Studio cancellation outcome, return to idle and leave no partial output | [Mission 014 QA](../QA_REPORT.md). Normalize cancellation at the Studio boundary and test a second run after cancellation. |
| XEN-FUT-001 | 007, 009–012 | Product / P3 | DEFERRED | Future Studio, Library, Voice, AI, integrations and commercial work | Each future mission gets scoped acceptance criteria, consent and security gates before implementation | [Future roadmap](FUTURE_ROADMAP.md). Preserve project scope. |

## Mission 013 evidence reconciliation

The table above retains all existing statuses. XEN-SEC-001, XEN-SEC-005 and XEN-REL-004 gained native evidence for integrated scope, directory identity, junction cleanup and interruption after the first grant. XEN-SEC-004 and XEN-REL-002 gained bounded capacity and I/O error checks. XEN-REL-003 remains open after same-account fresh app-data QA. XEN-A11Y-001 through 003 retain their acceptance criteria after partial input and Speech Recap evidence. XEN-PERF-001 remains in progress. Historical Download and Studio verifications retain their original scope. [Mission 013 QA](../QA_REPORT.md) · [Promotion gates](RELEASE_BLOCKERS.md)

## Mission 014 reconciliation

Preserved all established issue IDs and their canonical statuses. XEN-A11Y-001/002 have bounded implementation changes and require the exact-candidate checks recorded in QA. XEN-SEC-001/005 and XEN-REL-004 retain the synthetic broker and process recovery evidence. XEN-REL-003 remains the exact candidate, account and hardware gate. XEN-PERF-001 gains stage-specific comparison. XEN-FUT-001 includes the reconciled future inventory and seven value-ordered phases. The [release dashboard](RELEASE_BLOCKERS.md) classifies every row by applicable distribution stage.


## Mission 015 reconciliation

XEN-A11Y-002 gained five passing, counted Save speech cases on frozen 0.1.11. The direct cancellation announcement repeated twice. Audible playback and other accessibility coverage stay open. XEN-STUDIO-002 gained exact-candidate terminal UI, worker cleanup, overlap and retry results, including native cancellation at final verification. XEN-REL-001 remains a local blocker after pre-journal stage residue. Durable post-journal recovery passed. XEN-REL-003 retains clean-account and hardware requirements. XEN-SEC-001 retains the first-use Windows prompt and security deployment scope. Preserve the backlog IDs and future inventory. [Mission 015 QA](../QA_REPORT.md) · [Release gates](RELEASE_BLOCKERS.md)


## Mission 016 reconciliation

- XEN-REL-001 has a verified repair on the tested Windows ARM64 filesystem. Revision 2 native runs exercised 16 process interruptions and two reloads at each checkpoint. Exact desktop recovery and job retry also passed. Retain the issue ID and process-loss evidence alongside the separate XEN-REL-002 OS and volume-loss work.
- XEN-A11Y-002 and XEN-STUDIO-002 remain open. Revision 2's counted operation, DOM and two settled Speech Recap cases passed. The earlier cancellation and a Save around a Recap transition lacked a recorded phrase. Native accessibility event counts and continuous physical input remain open.
- XEN-REL-003 retains the exact release-gate results and separate account/hardware checks. XEN-SEC-001 retains the clean-account first-use and external deployment scope. [Quality evidence](../QA_REPORT.md) · [Release blockers](RELEASE_BLOCKERS.md)


## Mission 017 accessibility evidence

XEN-A11Y-002 now includes **HUMAN-OBSERVED — GENERAL NARRATOR OPERATION CONFIRMED** for the owner's Surface Pro X. The owner saw Narrator operate and heard and followed XEN interface narration. Operation-specific owner observations and external qualification remain open. Capture loss alone carries no local blocker. XEN-STUDIO-002 retains the cancellation state, scoped worker, focus, and specific speech acceptance checks. XEN-REL-001 retains its Mission 016 recovery boundary and regressions. [Human verification](HUMAN_VERIFICATION_GUIDE.md) · [Release gate](RELEASE_BLOCKERS.md)


XEN-REL-003 cleared the owner's local same-archive gate for 0.1.13. Keep its independent standard-account and hardware work open. XEN-SEC-001/005 retain deployment and compatibility testing beyond the exercised worker and path boundaries, including first-use prompt attribution. XEN-REL-004 retains abrupt OS-loss coverage. [Release readiness](../RELEASE_READINESS.md)


## Mission 018 reconciliation

XEN-STUDIO-001 and XEN-STUDIO-002 gained exact 0.1.14 creator-path, relink, export, terminal state and keyboard focus evidence. XEN-A11Y-001/002/003 retain the outstanding operator and input requirements. XEN-REL-003 retains promotion and external qualification scope. XEN-FUT-001 now includes a scoped native stock-voice benchmark, optional transcription track, and future provider interface with artifact and consent provenance. No voice engine work is scheduled within this mission. [User experience audit](UX_PRODUCT_AUDIT.md) · [Voice evaluation](XEN_VOICE_TECHNOLOGY_RESEARCH.md)


## Mission 019 reconciliation

XEN-STUDIO-001 gains an ordered sequence, per-clip trim, keyboard move and removal, duplicate references, scoped relink and atomic schema 3 persistence. XEN-STUDIO-002 retains sequence preview and export normalization as future work and preserves verified single-clip export. XEN-REL-003 and XEN-A11Y-001/002/003 retain the deferred owner-run 0.1.14 qualification and release decision. XEN-FUT-001 gains a pinned Surface Pro X stock-voice benchmark specification. Media Library, timeline, platform and distribution requirements remain in the roadmap.


## Mission 020 reconciliation

XEN-STUDIO-001/002 gain isolated ordered sequence MP4 export and retain continuous preview and advanced timeline editing as future work. XEN-SEC-001/005 and XEN-REL-004 retain external worker, filesystem and OS-loss gates and add exact sequence and simulated process-loss evidence. XEN-REL-003 and XEN-A11Y-001/002/003 retain owner qualification and additional accessibility coverage. XEN-SEC-003 gains a signed update and rollback architecture. XEN-FUT-001 retains approved fixtures, local voice, Media Library and connector work.

## Mission 021 continuity

See the [master product requirements](XEN_MASTER_PRODUCT_REQUIREMENTS.md) for phase, ownership, source and verification of new requirements. Preserve existing XEN-SEC, XEN-REL, XEN-A11Y, XEN-PERF, XEN-PLAT, XEN-DIST, XEN-STUDIO, XEN-DL, XEN-JOBS and XEN-FUT IDs and open acceptance gates.

## Mission 021B

The local 0.1.19 qualification feeds XEN-REL-003 and XEN-SEC-001/005. Preserve external, physical input and Narrator evidence gaps. All prior issues retain their stable IDs.

Follow up XEN-STUDIO-001 on the shared audio-on preview stall, reproduced in 0.1.17, 0.1.19, and independent Windows media playback. Preserve the separate installed export audio and muted playback evidence.

## Mission 021C

Track XEN-PLAY-001 for the sole active Surface render endpoint stall and XEN-CONT-001 for authoritative owner-supplied 4+15 text. Existing stable IDs and unresolved security, accessibility and external-distribution gates remain intact. [Outstanding verification](XEN_021C_OUTSTANDING_VERIFICATION.md)

## Mission 022

| ID | Reproduction and hypotheses | Risk and status | Corrective action, acceptance and phase |
| --- | --- | --- | --- |
| XEN-LIB-002 | Search accented case variants and measure queries with 100, 1,000 and 10,000 generated assets. Current case folding and substring search are limited by built-in SQLite behavior. Scan metadata I/O and rollback journaling may dominate writes. | Medium. Open qualification and search capability. | In Library qualification, benchmark startup, scan, search, cancellation, cache churn and recovery. Verify Unicode case matching against a representative fixture and record measured budgets before rollout. |
| XEN-LIB-003 | Select disposable ordinary, reparse, offline and unreadable fixtures and interrupt a large scan. Cooperative deadlines run between filesystem calls. Conservative skipping can retain a stale row until a clean scan. | Medium. Open extended filesystem qualification. | In Library qualification, exercise transient and permanent failure paths, verify stale sources remain unusable, then assess transaction chunking and the need for additional I/O isolation. |
| XEN-PLAY-001 | The native Windows probe isolated the observed stall to the sole active Surface render endpoint, with a full buffer and stalled render clock. Driver, firmware and physical causes remain open. | High for audio-enabled creator work. Surface root cause and audible acceptance remain open. | Run differential playback on a known-working alternate output when available, verify the inherited audio and preview acceptance, and keep application-facing stall feedback bounded. Separate audio investigation. |
| XEN-CONT-004 | Mission 022 attachment provides the continuity amendment. The separate full execution prompt was absent from accessible attachments. | Qualification scope pending. | Reconcile the authoritative execution prompt against the implemented foundation and inherited requirements when supplied. Mission 022. |

| XEN-LIB-004 | A Windows Security firewall permission dialog appeared over the disposable 0.1.20 replay. It also covered the subsequent ordinary launch with WebView2 debugging disabled. The dialog process did not expose a targetable window. The initial debugging run and a retained prompt are plausible contributors. | Medium. Native UI replay blocked. Inbound network access remains blocked. | Continue exact desktop qualification after the dialog is dismissed with Cancel. Verify folder consent, no outside-root access, preview, cancellation, metadata and restart, then Studio handoff. During release qualification trace the listener and prompt attribution if it recurs on a direct, fresh launch. |

## Mission 022B

XEN-LIB-004 no longer blocks an ordinary 0.1.20 launch. The exact frozen desktop replay used generated sources and completed video-only preview, Library-to-Studio handoff, save, reopen and verified export. Historical attribution remains open. The read-only sample on the Public profile found zero listener endpoints among the idle app and observed WebView2 children and no matching events. Hypotheses still include debugging, a retained prompt, the historical test environment, or another process. On recurrence, capture the PID, listener and firewall event at the moment of display, preferably without debugging. Do not grant inbound access.

| ID | Status and reproduction evidence | Risk and hypotheses | Corrective action, verification and phase |
| --- | --- | --- | --- |
| XEN-LIB-005 | 0.1.21 adds local file imports, ordered batch handoff, richer filters, cache maintenance and relink. Matrix lists exact coverage gaps. | Medium. UI path and representative resource usage can differ from native tests. | Complete exact desktop replay, controlled fault and hardware runs in 022B qualification. |
| XEN-LIB-006 | Actual 0.1.21 installation and registry-backed upgrade remain unverified on a distinct account. Candidate and active NSIS application identities match. | High for promotion. An in-place test could alter active registration and shortcuts. | Run the exact installer and rollback under an independent standard account or disposable machine with no active owner install. Verify retained settings, history, projects and recovery artifacts. Release-candidate qualification. |
| XEN-LIB-007 | Record-level collection, lazy metadata and verified duplicate filters are implemented and bounded. Context menus, Unicode case folding and cross-volume hash-backed relinking require more design and verification. | Medium. User expectations can exceed current scope. | Verify current behavior with fixtures and complete or formally defer each requirement in the 022B matrix before a promotion decision. |

| XEN-LIB-008 | Exact 0.1.21 at 1,182 × 820 rendered the row selection checkbox in a disproportionately wide grid column. | Low. Selection still works. The existing generic workspace input width likely contributes. | Constrain only Library row checkbox layout in a later candidate, measure at narrow and standard widths, and verify keyboard focus and instructions. 022B follow-up. |

## Mission 022C

XEN-LIB-004 recurred over ordinary exact 0.1.22 startup. The independent Public-profile socket and firewall queries supplied no listening endpoint or matching event. Treat a transient local broker or unrelated application trigger as hypotheses only. Risk is medium for local qualification while the attribution and cause remain open. On another recurrence, sample at appearance, correlate PID lineage, endpoint and firewall event, and continue with no inbound permission. [022C report](XEN_MISSION_022C_REPORT.md)

XEN-LIB-006 remains blocked on an explicitly approved independent standard account or compatible disposable ARM64 machine. Same-account settings and catalog replay passed. The exact installer, Windows registration, and real rollback remain open. [Qualification procedure](XEN_MISSION_022C_ARCHITECTURE.md#reusable-installer-qualification)

XEN-LIB-009 tracks residual Library stage crash and concurrency coverage. Database process termination, observed committed-reader behavior and sample resource measurements passed. Peak WebView/worker usage plus overlapping heavy Studio/Download and Library tasks require a controlled run with cancellation and recovery checkpoints. Severity medium until resource and durability expectations can be set. [Completion matrix](XEN_MISSION_022_COMPLETION_MATRIX.md)

XEN-LIB-004 also recurred on the ordinary frozen 0.1.23 copied-profile launch. The fresh-profile replay did not reproduce it. The subsequent process snapshot showed outbound WebView2 TCP/443 and no XEN listener or matching firewall event. Keep the original attribution hypotheses open and capture the active socket if it recurs. [New evidence](XEN_MISSION_022C_GALLERY_REFINEMENT.md)

## Mission 022D

XEN-LIB-004 and XEN-PLAY-001 remain open. Preserve the earlier reproduced symptoms, new bounded evidence, and incomplete checks in the [consolidation report](XEN_MISSION_022D_REPORT.md). Independent installer replay remains deferred. XEN-CONT-001 still awaits authoritative owner 4+15 wording. [Studio handoff preparation](XEN_MISSION_023_HANDOFF.md) leaves implementation pending a separate mission.

## Mission 023

Retain XEN-LIB-004, XEN-PLAY-001, independent ARM64 installer and human accessibility release gates. The Studio timeline accepts twenty instances within its measured workload. Continuous playback crossed a clip boundary in the exact preview. Keep full-sequence continuity, audio/synchronization, representative concurrent work, 1080p and longer loads and timeline input as separately tracked verification. Mission 024 implementation requires separate direction. [A–Z status](XEN_MISSION_023_REPORT.md)

## Mission 024

Keep XEN-PLAY-001, XEN-LIB-004, independent ARM64 installation and rollback, full-sequence playback and human verification open. Track native desktop picker coverage, representative concurrency and prefetch separately from the verified audio engine. XEN-VOICE-001 requires separate model authorization, human listening and license qualification. Mission 025 has not begun. [Audio evidence](XEN_MISSION_024_REPORT.md)

## Mission 024B

Keep XEN-VOICE-001 open for native runtime and transitive license qualification, product integration, and blind listening. Track remaining gates under XEN-VOICE-002 through XEN-VOICE-006. Preserve XEN-PLAY-001, XEN-LIB-004, XEN-CONT-001, and independent installer and human verification. [Voice status](XEN_MISSION_024B_REPORT.md)

## Mission 026 observation and production overlap

Retain XEN-PLAY-001, XEN-LIB-004, XEN-CONT-001, independent installer and rollback, human accessibility and playback, and private voice rights and timing gates. XEN-FIN-001 requires production cross-dissolve and audio crossfade alignment in the shared timeline. The isolated FFmpeg fixture is feasibility evidence. XEN-GUARD-001/002 require selective coverage around demonstrated failures. [A–Z evidence](XEN_MISSION_026_REPORT.md)

## Mission 026B project and production work

The stable [completion matrix](XEN_MISSION_026B_COMPLETION_MATRIX.md) records the Projects, templates, portability, artifacts, performance and acceptance requirements. Preserve XEN-LIB-004, XEN-PLAY-001, XEN-CONT-001 and the independently deferred release gates.

## Mission 026C production foundations

See the [completion matrix](XEN_MISSION_026C_COMPLETION_MATRIX.md) for native package, template, artifact and asset qualification. Carry forward external path reattachment, the independent installer, physical accessibility and playback scope, first-run attribution and pending public visual redistribution decisions.

## XEN-PERF-002 repeated-source render memory

**HISTORICAL 0.1.31 FAILURE.** Mission 026C reproduced an FFmpeg allocation failure on the Surface Pro X after reopening a 12-clip widescreen, 120-second project with repeated references to a single authorized video. Three-, five- and six-clip repeated-source packages rendered successfully. The media process failed during rendering, before successful output publication. Current filter graph source inspection confirms that repeated file identities share a single input feeding several trim/scale branches. The allocation failure may involve simultaneous branch buffering. No process-memory profile isolated the cause. [Run evidence](../../.toolchain/mission-026c/audiovisual-production-final.log)

Keep package source deduplication and worker protection. Future renderer qualification should compare repeated and distinct file identities at 12 and 20 clips, account for memory and normalized frames, and preserve output ordering, captions, mix, cancellation and atomic publication. Maintain the existing candidate and record the repeated-source limitation in its development qualification.

## Mission 026D production reliability

XEN-PERF-002 has a verified local correction for the tested 12- and 20-clip, 120-second Windows ARM64 Widescreen path. The historic 0.1.31 allocation failure and frozen bytes remain in evidence. Both guarded repeated-source reference cases decoded at expected duration and had matching PCM content. Resource exhaustion coverage for other presets, concurrent cross-workspace work, independent installer qualification, XEN-LIB-004 and physical accessibility remain governed by their existing gates. [026D checkpoint](XEN_MISSION_026D_CHECKPOINT.md)

**VERIFIED IN FROZEN 0.1.33 — Production templates first-click timing.** Opening Projects and immediately selecting Production templates could leave the list empty while the initial catalog request held the action slot. Selecting the tab again populated the list. Exact native cross-profile template exchange passed. [026D picker evidence](XEN_MISSION_026D_REPORT.md#u-native-picker-qualification)

## Mission 027 dedicated infrastructure

- **XEN-INT-027-A** awaits provider authentication for the dedicated private GitHub target. The source manifest and local restore passed. Remote privacy, write scope, source transfer and independent download remain open.
- **XEN-INT-027-B** awaits provider authentication for the dedicated Free Supabase organization. Verify the specific project quote and test project-scoped MCP or CLI after provisioning.
- **XEN-INT-027-C** remains blocked on B. Qualify provider identity, account lifecycle, native session/MFA and database cross-account enforcement before connected release. [Report](XEN_MISSION_027_REPORT.md)

XEN-INT-027B-MIGRATION is awaiting direct owner credential entry in the guarded migration lane. XEN-INT-027B-LIVE is blocked on migration and real provider qualification. XEN-INT-027B-FIXTURES preserves the remaining exact regression lanes. [027B report](XEN_MISSION_027B_REPORT.md)
