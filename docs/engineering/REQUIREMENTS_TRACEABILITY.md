# Requirements traceability

| Origin | Recovered evidence and mapped issue |
| --- | --- |
| 001 | Native ARM64 and direct HTTPS baseline in [project state](../../PROJECT_STATE.md). Broader fixtures and audible output map to XEN-PLAT-001 and XEN-A11Y-003. |
| 002 | Fragment abort and verification repairs passed. Full-disk and broader interruption evidence map to XEN-REL-002. |
| 003 | Public HTTPS and guarded proxy passed; downloader tool privileges and distribution map to XEN-SEC-002, XEN-SEC-003 and XEN-DIST-001. |
| 004 | Job Object and exact inherited handles passed; clean host and audible playback map to XEN-REL-003 and XEN-A11Y-003. |
| 005 | Queue and clipboard gaps were later addressed, see XEN-DL-001. Same-user process privileges map to XEN-SEC-002. |
| 006 | Playlist, persistent queue and actual clipboard passed. Exact execution-stage crash tests and longer queue profiling map to XEN-REL-001 and XEN-PERF-001. |
| 007 | Architecture and non-production media experiments. See XEN-SEC-001, XEN-SEC-004, XEN-PLAT-002 and XEN-FUT-001. |
| 008 | Extracted single-clip and cross-workspace fixture passed; remaining accessibility and media resilience map to XEN-A11Y-001/002 and XEN-PERF-001. |
| 009 | Extracted image composition and reattachment passed, XEN-STUDIO-001. Full keyboard and Narrator were partial. Voice and commercial research feed XEN-FUT-001. |
| 010 | Studio process-kill recovery measured, XEN-REL-004. Forced power loss remains XEN-REL-002. Media Library remains planned. |
| 011 | Test-only AppContainer and partial accessibility verified. Release hardening feeds XEN-SEC-001/005 and XEN-A11Y-001/002/003. |
| 012 | Integrated opt-in worker and journal, XEN-SEC-001 and XEN-REL-004. Dependency audit XEN-SEC-003 and XEN-DIST-001. Scheduling decision XEN-JOBS-001. Continuity records and future roadmap XEN-FUT-001. |

Historical evidence comes from local mission records and retained results. Where only earlier release summaries remain, they establish the reported result. Missing raw evidence has no failure classification.

## Mission 013 trace

| Scope | Implementation and validation | Backlog |
| --- | --- | --- |
| File and operation ownership | Windows handle path and file identity, schema 2 journal, real junction/substitution and interrupted grant fixtures | XEN-SEC-005, XEN-REL-004 |
| Containment and exhausted storage | Integrated benign AppContainer probe, capacity preflight, controlled read/write failures | XEN-SEC-001, XEN-SEC-004, XEN-REL-002 |
| Portability and Studio accessibility | Separate test app data and WebView2 storage, persistent progress/error/recovery semantics, conditional focus restoration | XEN-REL-003, XEN-A11Y-001, XEN-A11Y-002 |
| Release and process costs | Revision-specific archive results, native stage timing and repeated media workflows | XEN-DL-001, XEN-STUDIO-001, XEN-PERF-001 |

[Verification record](VERIFICATION_MATRIX.md) · [Open qualification gates](RELEASE_BLOCKERS.md)

## Mission 014 trace

| Requirement | Evidence and ownership |
| --- | --- |
| WebView Export shortcut and Save speech | XEN-A11Y-001/002. Studio shortcut and focus changes, real keyboard injection, Narrator recap and physical protocol. |
| Faster isolated staging under the same grant boundary | XEN-SEC-001/005, XEN-PERF-001. Candidate native broker suite and identical fixture timers. |
| Exact archived replay, account and storage validation | XEN-REL-001/002/003/004, XEN-STUDIO-001, XEN-DL-001. Frozen manifest, then separate clean-account and disposable-VM records. |
| Usability and future requirements | XEN-FUT-001. Desktop audit, complete roadmap and phased plan. |

[Verification matrix](VERIFICATION_MATRIX.md) · [Product execution plan](PRODUCT_EXECUTION_PLAN.md)


## Mission 015 trace

| Requirement | Implementation and test evidence | IDs |
| --- | --- | --- |
| One Save completion per activation with keyboard and pointer | Trace the Save request, its atomic project replacement and the live-region mutation. Deliver successful Save through one added live-region child. Check actual Narrator Speech Recap against the frozen EXE. | XEN-A11Y-001, XEN-A11Y-002 |
| Studio cancellation and owned artifacts | Match the Studio operation ID, return a terminal outcome and clear progress. Test snapshot preparation, active FFmpeg, final verification, next export, and independent Download. | XEN-STUDIO-002, XEN-REL-004, XEN-SEC-005 |
| Local release qualification | Compare all staged and extracted file hashes and run the applicable archived desktop and native lanes. Keep separate evidence for the same Windows account, clean-account work and hardware. | XEN-REL-003, XEN-SEC-001 |

Use the [verification matrix](VERIFICATION_MATRIX.md) and [release dashboard](RELEASE_BLOCKERS.md) for status. The [future roadmap](FUTURE_ROADMAP.md) retains all previously accepted capabilities.


## Mission 016 trace

| Requirement | Implementation and verification | IDs |
| --- | --- | --- |
| Download stage ownership and one durable history result | Record intent before create, bind the path by Windows identity before worker launch, verify and persist a publication receipt, reconcile on repeated restart. | XEN-REL-001, XEN-SEC-005 |
| Exactly one cancellation announcement | Trace the archived input, operation ID, terminal IPC result, visible message and accessibility mutations. Exercise keyed completion additions and the Save regression on the frozen run. | XEN-A11Y-002, XEN-STUDIO-002 |
| Independent Studio and Downloader qualification | Compare exact EXE and package hashes. Recheck the scoped worker and simultaneous operation states. | XEN-REL-003, XEN-SEC-001 |

[Verification results](VERIFICATION_MATRIX.md) · [Promotion gates](RELEASE_BLOCKERS.md)


## Mission 017 trace

| Requirement | Implementation and verification | IDs |
| --- | --- | --- |
| Recover from short Windows locks on settings and worker metadata | Retain the staged data, retry the same atomic replacement within a bounded interval, identify the failed operation, and leave earlier bytes intact on a sustained denial. Preserve write, grant and publication boundaries. | XEN-REL-003, XEN-REL-004, XEN-SEC-005 |
| Keep accessibility evidence attributable | Keep owner-reported general operation, action-specific audible output, application events and focus, and Speech Recap distinct. Evaluate missing automated capture in context. | XEN-A11Y-001, XEN-A11Y-002, XEN-STUDIO-002 |
| Sequence the creator phase without introducing scope into this release | Preserve existing forward requirements and describe prerequisites and acceptance checks in the creator handoff. | XEN-FUT-001 |

[Verification matrix](VERIFICATION_MATRIX.md) · [Creator handoff](CREATOR_EXPERIENCE_NEXT_PHASE.md)


## Mission 018 trace

| Requirement | Verification | IDs |
| --- | --- | --- |
| Accessible import-to-export first slice | Baseline and candidate screenshots, actual picker workflow, placement measurements, width and keyboard checks | XEN-STUDIO-001, XEN-A11Y-001, XEN-A11Y-002 |
| Observable and cancellable verified export | One scoped cancel, one terminal response, one live-region addition, focus restored and no file. Render and decode the successful fixture. | XEN-STUDIO-002, XEN-REL-004 |
| Deferred creator voice and Media Library | Pin model and license data, plan a CPU benchmark, and keep media indexing non-destructive with explicit source grants. | XEN-FUT-001, XEN-JOBS-001 |


## Mission 019 trace

| Requirement | Evidence | IDs |
| --- | --- | --- |
| Qualify exact 0.1.14 with a disposable owner workflow | Hashes and earlier exact automated replay reviewed. Owner walkthrough deferred. | XEN-REL-003, XEN-A11Y-001, XEN-A11Y-002, XEN-A11Y-003 |
| Preserve legacy fields and commit ordered clip metadata | Schema 1 unit check, schema 2 replay, schema 3 ordered round-trip and interrupted commits. | XEN-STUDIO-001, XEN-REL-004 |
| Preserve read-only import and verified export boundaries | Picker, mismatched source rejection, isolated processing, cancellation, and native multi-clip export rejection. | XEN-SEC-001, XEN-SEC-005, XEN-STUDIO-002 |
| Prepare a local comparison without installing speech software | Runtime, license, fixture, timing and listening methodology. [Benchmark](XEN_VOICE_ARM64_BENCHMARK.md) | XEN-FUT-001 |


## Mission 020 trace

| Requirement | Evidence | IDs |
| --- | --- | --- |
| Secure ordered MP4 with independent trims, frame and audio normalization, and no overwrites | Exact three-clip desktop verification and native two/three-clip suites, with source hashes and interrupted publication replay. | XEN-STUDIO-001, XEN-STUDIO-002, XEN-SEC-001, XEN-SEC-005, XEN-REL-004 |
| Preserve Windows interaction and add appearance | Frozen package screenshots, persisted settings, Auto system-state replay and forced-color emulation. | XEN-A11Y-001, XEN-A11Y-002, XEN-A11Y-003 |
| Preserve release and verify the extracted development package | Exact manifest, active version preservation and reproducible replays. | XEN-REL-003 |
| Design secure updates and optional connected services | [Windows architecture](XEN_WINDOWS_INSTALLATION_UPDATES.md) and [identity architecture](XEN_IDENTITY_ADMIN_ARCHITECTURE.md). | XEN-SEC-003, XEN-FUT-001 |

## Mission 021 trace

XEN-REL-003 / XEN-DIST-001 cover exact ARM64 setup and identity, XEN-REL-001/004 cover data and recovery, XEN-SEC-001/003/005 cover required containment and distribution trust, and XEN-A11Y-001/002/003 cover installed presentation and human evidence. The [master product requirements](XEN_MASTER_PRODUCT_REQUIREMENTS.md) preserve future requirements and acceptance dependencies.

## Mission 021C

The 171 existing requirement rows remain stable. Mission 021C maps local installation and rollback to XEN-REL-003/004, installed containment to XEN-SEC-001/005, audio investigation to XEN-PLAY-001 and XEN-STUDIO-001, accessibility to XEN-A11Y-001/002/003, and original principles sourcing to XEN-CONT-001. [Open checks](XEN_021C_OUTSTANDING_VERIFICATION.md)

## Mission 023 Studio trace

XEN-TL-001 to XEN-TL-003 trace through studio_sequence.rs, studio.rs, Timeline.tsx and the Studio workspace. XEN-TL-004 uses studio_media.rs, its owned proxy protocol and the WebView2 transport. XEN-TL-005 and XEN-TL-006 use the native sequence export suite, AppContainer qualification and recovery journals. XEN-TL-007 remains in the master product requirements. [Studio results](XEN_MISSION_023_REPORT.md)

## Mission 024

Trace audio timeline requirements through studio_audio.rs, studio_sequence.rs, studio_sequence_export.rs, AudioWorkspace.tsx and Media Library registration. Trace the mixed production verification and waveform tests through the [A–Z report](XEN_MISSION_024_REPORT.md). Trace owner material provenance and deferred voice through the [knowledge register](XEN_CREATIVE_KNOWLEDGE_REGISTER.md) and [voice plan](XEN_MISSION_024_ARCHITECTURE.md#local-speech-synthesis-qualification).

## Mission 027 infrastructure trace

XEN-INT-027-A covers repository isolation and source integrity. XEN-INT-027-B covers dedicated organization, exact project, zero-cost and management scope. XEN-INT-027-C covers separate native Auth and database authorization. The [consolidated directive](../missions/MISSION_027_CONSOLIDATED.md) and [report](XEN_MISSION_027_REPORT.md) preserve evidence and open gates.

XEN-INT-027B-MIGRATION tracks guarded CLI authentication, one ledger version and idempotence. XEN-INT-027B-LIVE tracks hosted database authorization, end-to-end email and exact native Auth. XEN-INT-027B-FIXTURES tracks independent ignored-test coverage. [027B evidence](XEN_MISSION_027B_CHECKPOINT.md)
