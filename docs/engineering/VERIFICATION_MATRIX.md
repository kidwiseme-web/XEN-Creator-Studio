# Verification matrix

| Requirement | Repeat with | Release evidence |
| --- | --- | --- |
| Default Rust and frontend | `scripts/native.ps1 Test`, `node --test scripts/*.test.mjs` | See Mission 012 results in [QA](../QA_REPORT.md). |
| Durable AppContainer subprocess | `scripts/native.ps1 WorkerLifecycle` | Development ARM64 fixture. |
| Integrated Studio formats, preview and publication | `scripts/native.ps1 StudioIsolated` | Development ARM64 with synthetic CFR/VFR and composition fixtures. |
| Integrated export verification/publish recovery | `scripts/native.ps1 RecoveryIsolated` | Process termination at explicit fixture checkpoints. |
| Filesystem/child/TCP boundary | `scripts/native.ps1 IsolateStudio -Live` | Owned fixture probe on shared Windows launch attributes. |
| Studio duration, handles and exports | `scripts/native.ps1 StudioStability` | Bounded larger fixture. |
| Established Download | `scripts/native.ps1 Integration -Live` plus extracted desktop harness | Mission 011 extracted regression and the latest listed runs in QA. |
| Extracted keyboard, Narrator and touch | Physical Windows input and Speech Recap | Known partial coverage in [accessibility evidence](../xen-studio/MISSION_011_ACCESSIBILITY.md). |
| Release | Unchanged historic hashes and candidate extraction | [Release readiness](../RELEASE_READINESS.md). |


For an opt-in development desktop build, run scripts/native.ps1 BuildIsolated. Launch the staged ARM64 executable with its sibling tools and XEN_STUDIO_APPCONTAINER=1. The Studio status must report “Development AppContainer enabled.” Unset the launch variable and restart to return to the established worker. The historical production binaries are separate. Test-only fault injection is available through WorkerLifecycle and RecoveryIsolated, with synthetic fixtures under .toolchain.


Mission 012 added a real sharing-error retry and the complete named worker and export checkpoint reruns. The path matrix records a passing traversal and hard-link refusal and a blocked live symlink fixture (Windows 1314). The archive-extracted downloader and active Studio shutdown replay passed. The broader gate remains PARTIALLY VERIFIED.

## Mission 013 evidence

| Requirement | Result and evidence |
| --- | --- |
| Integrated Windows worker staging, grant scope and interruption | VERIFIED for the native synthetic fixtures in `.toolchain/mission-013-boundary-fixed.log`. Five passing tests and ten worker checkpoints. |
| Disk and reparse coverage | PARTIALLY VERIFIED. Same log covers real junction cleanup, directory identity substitution, 112 capacity preflight and controlled I/O. |
| Extracted package and fresh Windows app data | VERIFIED on the existing ARM64 account. Nine round-trip digests and five ARM64 headers in `.toolchain/mission-013-r2-manifest.txt`. |
| Physical access and independent host | PARTIALLY VERIFIED. See the revision-specific [QA report](../QA_REPORT.md) and [remaining gates](RELEASE_BLOCKERS.md). |
| Supply-chain graph | VERIFIED for the checked npm and ARM64 Cargo graphs and four pinned tools. Platform and executable advisory mapping remain open. |

Revision 3 extraction and targeted startup, Save shortcut, local Studio export, HTTPS, restart persistence, clipboard and MP3 evidence are linked from the QA report. The full cross-workspace replay and accessibility qualification remain open.

## Mission 014 evidence scope

Track the exact candidate digest in [release readiness](../RELEASE_READINESS.md). The native test binary uses the same source revision and has test-only fixture instrumentation. The extracted application has its own distinct manifest. The [QA report](../QA_REPORT.md) binds desktop claims to the archive. Use the [operator guide](HUMAN_VERIFICATION_GUIDE.md) for separate physical input, audio, clean-account and VM results.

The verified composition and long-media fixture are in Mission 014 runs 1795367128456 and 1795389525695. The long-media process tree captured simultaneous Studio FFmpeg and Download yt-dlp. The UI reported a cross-workspace cancellation label defect, while both cancellation paths preserved verified output and ownership boundaries. Speech Recap still repeated Save in the composition run. See [QA](../QA_REPORT.md).


## Mission 015 0.1.11 exact executable

| Evidence area | Result and scope |
| --- | --- |
| Package integrity | VERIFIED. Nine extracted digests matched staging. Five ARM64 PE headers matched. |
| Narrator Save | VERIFIED for pointer, repeated Ctrl+S, Ctrl+Shift+S and edited Ctrl+S. Each traced action had one IPC request, DOM completion and Speech Recap entry. An additional reopen/save recorded one entry and preserved project bytes. Overall accessibility remains PARTIALLY VERIFIED. |
| Narrator cancellation | FAILED for announcement count. One correct visual terminal result and two Speech Recap entries. Desktop cancellation, retry and process cleanup VERIFIED. |
| Downloader core | VERIFIED for authorized HTTPS MP4/MP3/M4A, clipboard, selective playlist, queue/history, active cancellation by close and Windows shell acceptance. A separate YouTube platform MP4 fixture was blocked. |
| Studio composition and long replay | VERIFIED. Compose, export and full decode, reopen, reattach, save, cancel, retry, and active-export shutdown under fresh same-account app data. |
| Cross-workspace | VERIFIED. Simultaneous Windows FFmpeg and yt-dlp processes with separate outcomes. Studio cancellation preserved the Download and previous verified output. |
| Native isolation and recovery | VERIFIED for sampled process and filesystem boundaries in separately identified native fixtures. Abrupt OS loss is NOT TESTED. |
| Download pre-journal crash recovery | FAILED to quarantine a stage when first interrupted before its durable record. Queue and history stayed consistent. Post-journal stage quarantine and retry VERIFIED. |
| Release | PARTIALLY VERIFIED. Retain 0.1.7 and the frozen candidate. |

[Evidence and measurements](../QA_REPORT.md)


## Mission 016 frozen 0.1.12 revision 2

| Scope | Status | Evidence |
| --- | --- | --- |
| Package | VERIFIED | Nine verified file hashes and five ARM64 PE machine headers. [Manifest](../../.toolchain/mission-016-r2-candidate-manifest.json) |
| Native process recovery | VERIFIED | 16 Download exits, two reloads per checkpoint, filesystem identity guards, one real retry. [Suite](../../.toolchain/mission-016-r2-native-Integration.log) |
| Native Studio and broker | VERIFIED | Five live lifecycle, three isolated recovery and two isolated Studio media tests. [Suite status](../../.toolchain/mission-016-r2-native-status.log) |
| Windows Narrator cancellation and Save | PARTIALLY VERIFIED | Two settled cancellation samples recorded one phrase. The earliest cancellation and one Save during Recap transitions lacked a phrase. Save, Ctrl+S and Save As each produced one settled completion. [Speech Recap](../../.toolchain/mission-016-r2-speech/speech-recap.txt) |
| Concurrent render and cancellation | VERIFIED | Two live process samples and decoded outputs, including a single independent Download completion after isolated Studio cancellation. [Extended results](../../.toolchain/mission-016-qa-1795431998294/composition-results.json) |
| Exact Download | PARTIALLY VERIFIED | Formats, persistence, interruption, retry, clipboard, playlist and shell passed. Active close passed in 2,703 ms with local temporary data. The OneDrive-backed settings-write denial remains unexplained. [Full lane](../../.toolchain/mission-016-r2-download.log) · [MP3](../../.toolchain/mission-016-r2-supplemental.log) · [Local close](../../.toolchain/mission-016-r2-download-close-local.log) |
| Exact Studio composition and restart | VERIFIED with local temporary data | Full source and project round trip, H.264/AAC decode, export retry, source hashes and restart relink. One OneDrive-backed import failed during worker preparation. [Composition results](../../.toolchain/mission-016-r2-local-composition-results.json) |
| Exact Studio process interruption | VERIFIED | Ungraceful end during retry staging. The associated stage and worker state were absent on two fresh starts, and no destination was published. [Recovery log](../../.toolchain/mission-016-r2-studio-recovery.log) |
| Real OS speech and remaining input | PARTIALLY VERIFIED | Third settled cancellation after Verifying, plus successful retry, progress, error and unsaved warning. Early no-phrase sample remains. Physical keyboard continuity, touch and independent audible playback are NOT TESTED. [Recap](../../.toolchain/mission-016-r2-speech/speech-recap.txt) |


## Mission 017 frozen 0.1.13 ARM64

| Scope | Status | Evidence |
| --- | --- | --- |
| Candidate package | VERIFIED | Nine extracted hashes, five ARM64 headers, same sibling tools. [Manifest](../../.toolchain/mission-017/frozen-manifest.json) |
| Settings transactions | APPLICATION-VERIFIED | Both locations passed 24 consecutive saves, an unchanged result under a sustained open handle, and a successful commit after a brief handle was released. [Download](../../.toolchain/mission-017/download-onedrive.log) · [Local replay](../../.toolchain/mission-017/supplemental-local.log) |
| Download core and process recovery | VERIFIED | Formats, queue/history and clipboard persistence, selective enqueue, shell, stage interruption, retry, active closure and two-restart native checkpoints. [QA report](../QA_REPORT.md) |
| General Narrator in XEN | HUMAN-OBSERVED | Owner saw Narrator process XEN content, heard speech and could follow it. [Human guide](HUMAN_VERIFICATION_GUIDE.md) |
| Five Save actions and full composition export | APPLICATION-VERIFIED | Exact visible, IPC, focus and live-region evidence. Browser and native speech recordings are tracked separately. [Trace](../../.toolchain/mission-017/mission-016-qa-1795435465666/studio-accessibility-trace.json) |
| Native Studio and broker | VERIFIED | Scoped token access, write denial, child containment, network restriction, cleanup, recovery and verified media. [Native status](../../.toolchain/mission-017/native-status.log) |
| Same-byte Studio reopen and concurrent work | VERIFIED | Three relinks, isolated worker overlap, terminal counts, full retry and active shutdown followed by restart. [Extended results](../../.toolchain/mission-017/extended-results.json) · [Studio relink](../../.toolchain/mission-017/composition-onedrive-relink.log) |
| Per-action accessibility | PARTIALLY VERIFIED | APPLICATION-VERIFIED Save and shortcuts, export responses and progress, cancellation, alert, unsaved prompt and focus. NARRATOR-RECAP-VERIFIED Ctrl+S and export start. One cancellation absent from Recap, operation-specific audible observation NOT TESTED. [Action trace](../../.toolchain/mission-017/studio-relink-accessibility-trace.json) · [Recap](../../.toolchain/mission-017/speech-recap.txt) |
| Local activation | VERIFIED | Exact root hash, smoke with isolated data, normal reopen and owner settings with 11 preserved history rows. [Activation](../../.toolchain/mission-017/local-release.log) |


## Mission 018 frozen 0.1.14 ARM64

| Scope | Result | Evidence |
| --- | --- | --- |
| Same-device creator comparison | VERIFIED | Desktop screenshots and CSS-pixel evidence for the baseline and candidate under matching conditions. [Audit](UX_PRODUCT_AUDIT.md) |
| Studio import, edit, preview, Save As, export and reopen | VERIFIED | Identical fixture, full H.264/AAC decode, three relinks, source digests, and tested image layout modes. [Exact results](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/composition-results.json) |
| Cancellation and keyboard | VERIFIED for the sampled application path | Ctrl+E, one cancel, no file, accessible status addition, Save focus restored. Trim section and batch entry shortcuts reach the correct targets. [Exact results](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/composition-results.json) |
| Narrator | PARTIALLY VERIFIED | Owner's general human observation carries forward. No new confirmation of operation-specific audible speech. [Guide](HUMAN_VERIFICATION_GUIDE.md) |
| Package | VERIFIED | Exact current manifest, nine bundled hashes, five ARM64 PE headers. [Manifest](../../.toolchain/mission-018/frozen-manifest.json) |
| Windows window and content sizing | VERIFIED on the sampled device | Native normal and maximized windows and 125% WebView content zoom showed Import with zero horizontal overflow. Windows text-size controls, distinct display scales and physical touch were not tested. [Layout results](../../.toolchain/mission-018/layout/mission-016-qa-1795452703641/layout-results.json) |
| Native security and recovery | VERIFIED for the suites run | Isolation, worker lifecycle, integration and recovery passed. ARM64 AppContainer build check passed. Existing formatting differences caused the aggregate Check action to exit 1. [Native results](../../.toolchain/mission-018/native-status.log) |
| Active launcher preservation | VERIFIED | Active 0.1.13 reopened with unchanged settings and 11 owner history entries. 0.1.14 remained a development package. [Preservation log](../../.toolchain/mission-018/preservation.log) |
| Download core, clipboard and MP3 | VERIFIED across exact candidate replays | HTTPS, live MP4/M4A and playlist, queue, recovery, shell and close passed. Initial clipboard checks timed out. The final run passed after one busy-state retry and verified MP3 and clipboard restoration. [Download](../../.toolchain/mission-018/download-local.log) · [Supplemental](../../.toolchain/mission-018/supplemental-local-retry.log) |


## Mission 019 frozen ARM64 packages

| Scope | Status | Evidence |
| --- | --- | --- |
| 0.1.14 automated local criteria | VERIFIED | Candidate digest, packaging, exact Studio and Download, recovery and isolation records reused. [QA](../QA_REPORT.md) |
| 0.1.14 supervised usability and release decision | AWAITING OWNER VERIFICATION | Owner deferred. Mission 017 general Narrator evidence retained. [Walkthrough](HUMAN_VERIFICATION_GUIDE.md) |
| 0.1.15 sequence and recovery | VERIFIED | Two and three clip rows, separate trims for duplicate source, native picker, keyboard reorder and focus, cancellation, non-destructive removal, restart, and relink. [Results](../../.toolchain/mission-019/evidence/sequence-results.json) |
| Existing projects | VERIFIED | Schema 1 migration unit and exact schema 2 composition reopen, Save As and decoded single-clip export. [Results](../../.toolchain/mission-019/evidence/legacy-results.json) |
| Multi-clip MP4 export | NOT TESTED | It is deferred. UI and native rejection passed. |
| ARM64 freeze and isolation | VERIFIED | Nine package digests and five headers, native worker and staged recovery suites. [Manifest](../../.toolchain/mission-019/frozen-manifest.json) · [Native results](../../.toolchain/mission-019/native-status.log) |
| Rust formatting | FAILED | Three recorded, pre-existing formatting differences in untouched `engine.rs`. [Check](../../.toolchain/mission-019/native-Check.log) |
| Voice device benchmarks | NOT TESTED | Standalone execution and listening protocol prepared. [Specification](XEN_VOICE_ARM64_BENCHMARK.md) |
| 0.1.15 Download and active-release preservation | VERIFIED | Direct HTTPS, full MP4 decode, rejection cases, persisted fixture history and unchanged owner settings after reopening 0.1.13. [Download](../../.toolchain/mission-019/download.log) · [Preservation](../../.toolchain/mission-019/preservation.log) |
| Standalone ARM64 compile with AppContainer | VERIFIED | `cargo check` passed on the Windows ARM64 target. [Compile](../../.toolchain/mission-019/native-Compile.log) |


## Mission 020 Windows ARM64 development candidate

| Scope | Status | Evidence |
| --- | --- | --- |
| Ordered MP4 sequence | VERIFIED | Native mixed-format two and three clips. Exact three-row Windows export, 1,080 ordered H.264 frames, AAC, continuous output, source hashes. [Exact replay](../../.toolchain/mission-020/export.log) |
| Source, cancellation and recovery | VERIFIED | Wrong or detached input fail closed, scoped worker, no incomplete published file, protected existing destination, process loss at render and after publication, two restarts. [Recovery](../../.toolchain/mission-020/native-RecoveryIsolated.log) · [Legacy and relink](../../.toolchain/mission-020/legacy.log) |
| Light, Dark and Auto | VERIFIED in WebView2 | All five workspaces, setting persisted across restart, live Auto light/dark emulated, forced colors and 580 CSS px layout. Windows Settings interaction and human speech NOT TESTED. [Evidence](../../.toolchain/mission-020/evidence/appearance-results.json) |
| Identity and native shell | VERIFIED for portable build | Branded executable resource and title bar, native menus and pickers, About and favicon assets. Production shortcut paths and installer rendering DEFERRED. [Assets](XEN_BRAND_ASSETS.md) |
| Download and preserved local data | VERIFIED | Direct HTTPS, full decode, protected destinations and persisted fixture history. Owner settings hash matched after root reopen. [Smoke](../../.toolchain/mission-020/download.log) · [Preservation](../../.toolchain/mission-020/preservation.log) |
| Aggregate Rust formatting | FAILED | Three existing hunks in untouched `engine.rs`. [Check](../../.toolchain/mission-020/native-Check.log) |
| Installer, updater and identity | DEFERRED | Architecture and art are ready for a separate signed pilot. [Windows architecture](XEN_WINDOWS_INSTALLATION_UPDATES.md) · [Identity architecture](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) |

## Mission 021 qualification

Historical results remain attributable to their frozen versions. Record installer, updater, restoration and exact-candidate evidence in the [Windows lifecycle runbook](XEN_WINDOWS_INSTALLATION_UPDATES.md). General Narrator operation was previously HUMAN-OBSERVED. Action-specific speech and physical input remain separate.

On Mission 021, the exact archived 0.1.17 passed Download, multi-clip export and cancellation, legacy single-clip export with relinking, and theme checks. Native Check, Test, Integration, StudioIsolated, RecoveryIsolated, WorkerLifecycle and UpdateStorage passed. The separate installed pilot passed signed upgrade with restart, settings and history preservation, explicit rollback and installed failure checks. The exact production-identity wizard was verified through the proposed install directory. See the Windows lifecycle runbook and retained revision-specific evidence before authorizing activation.

## Mission 021B

Mission 021B outcomes apply only to the exact optimized installed payload and machine recorded in the Windows runbook. Keep installed, native test-binary, same-account, separate-account, and human verification evidence independently attributable.

Mission 021B exact installed Download, production-profile migration, sequence export, legacy composition and appearance replay passed on the owner’s Surface Pro X with isolated Windows known-folder paths. Native qualification actions passed. Keep the remaining physical input, audible announcements and separate-account evidence gaps open.

## Mission 021C installed regression

All four post-activation installed lanes passed against the active installation bytes with an isolated test profile. Download exercised HTTPS, unsafe destination refusal, progress, cancel and preserved history. Studio exercised AppContainer, multi-clip import, muted preview, per-clip trim and ordering, Save, a fully decoded and frame-verified export, cancellation without publication, and a legacy reopen, relink and export. Appearance exercised Light, Dark, restart persistence, emulated Auto, and forced colors. Native Check, Test, Integration, StudioIsolated, RecoveryIsolated, and WorkerLifecycle all passed. The installed app then reopened from the primary shortcut using ordinary Windows paths; the live settings hash matched the activation snapshot, and the WebView process had no test debugging port.

The audio-on stall remains failed. The endpoint clock and controls are documented in the playback investigation. No physical input or audible Narrator claim was added.

## Mission 022

| Scope | Evidence | Remaining |
| --- | --- | --- |
| Windows ARM64 regression | Check, Test, Integration, StudioIsolated, RecoveryIsolated and WorkerLifecycle passed on the development line. | Exact installer replay and separate standard Windows account. |
| Library boundary | Native source identity and change detection, explicit folder approval design, single-operation cancellation and exact digest checks. | Exact native picker and WebView replay, external filesystem and larger-scale qualification. |
| Playback | Video clock stall feedback added in Library. All inherited criteria remain binding. | Audible replay on a known-working output, A/V sync, action-specific accessibility and Studio sequence behavior. |
| Preservation | Exact installed, settings, prior installer and rollback SHA-256 match. | Follow release governance before any future local activation. |

## Mission 022B

See [79 acceptance rows](XEN_MISSION_022_COMPLETION_MATRIX.md) and the [A–Z report](XEN_MISSION_022B_REPORT.md). Exact 0.1.20 native Library playback, AppContainer Studio append, trim, project reopen and verified MP4 passed with source hashes unchanged. The 0.1.21 checks include native resource and media measurements, isolated Studio and worker recovery, and catalog grant, identity and rollback tests. The current production installer and independent Windows account remain separate qualification tracks.

## Mission 022C

Exact 0.1.22 passed multiple collection membership, Unicode search, separate analysis and thumbnail preparation, restart and Studio export in a disposable profile. Native tests verified both older catalog copies, invalid cache markers, stale fingerprints, junction exclusion, active scan cancellation, transaction interruption and two reopens. Legacy client mutations were refused. Retain independent installer, overlap, file format/placeholder and audible accessibility qualifications. [Acceptance and evidence](XEN_MISSION_022_COMPLETION_MATRIX.md)

The owner refinement was measured against the preceding frozen 0.1.22 at the same 1,182 × 820 native window size. See the [comparative screenshot and test record](XEN_MISSION_022C_GALLERY_REFINEMENT.md). Independent installation and downgrade remain deferred at the owner’s direction.

## Mission 023

XEN-TL-001 through XEN-TL-006 have native and exact desktop evidence at distinct layers. Twelve- and twenty-clip outputs independently decoded to 120 seconds, with ordinal markers and PCM checks. Duration-proportional timeline, split, undo, redo, Library drag, one media-clock transition, appearance and narrow layout passed in the exact disposable executable. Independent installer, human measurement and broader concurrency remain open. [Evidence](XEN_MISSION_023_REPORT.md)

## Mission 024

XEN-AUD-001 to XEN-AUD-005 have native audio, project and production evidence. Exact 0.1.25 exercised scoped catalog audio, waveform, editing, a brief mixed media-clock progression and the named accessibility control. XEN-VOICE-001 remains awaiting acquisition authorization. XEN-RESEARCH-001 has a source and provenance register. [Results and open lanes](XEN_MISSION_024_REPORT.md)

## Mission 026 Guardian and Motion evidence

Separate the three Guardian checks, contained process/recovery fixtures, exact desktop replay, idle measurements, isolated original Motion and transition output, release hashes and longer-term human and independent installer acceptance. [A–Z receipts](XEN_MISSION_026_REPORT.md)

## Mission 026B local projects and six productions

The native [A–Z evidence](XEN_MISSION_026B_REPORT.md) reports the six exact frame/sample counts, interrupted save, portable recovery, explicit relink and catalog regressions. Desktop, installer and human observations remain distinct acceptance rows.

## Mission 026C native and desktop qualification

Retain separate evidence for 0.1.31 frozen byte identity, disposable desktop UI, native audiovisual output, archives, and process recovery. Native-picker completion and physical device evidence remain direct human gates. [A–Z report](XEN_MISSION_026C_REPORT.md)

## Mission 026D verification cross-reference

Keep the 026C frozen-release, asset, source-grant, worker recovery, project and accessibility requirements. 026D adds a bounded repeated-source rendering case to XEN-PERF-002 under AppContainer, with independent decoded video and PCM verification, memory telemetry, cancellation and background recovery evidence. Same-account launches, native pickers, independent installation, human accessibility and actual audible playback are separate scopes. [026D evidence and qualification](XEN_MISSION_026D_REPORT.md)

## Mission 027 infrastructure qualification

Use the eight-connection matrix in the [consolidated report](XEN_MISSION_027_REPORT.md#connection-matrix). Local source restoration and pre-amendment native tests have direct evidence. Provider creation, scoped remote writes, connected desktop behavior and live two-account policy enforcement remain open.

Mission 027B adds direct hosted preflight evidence, TLS-verified connection reachability, ordinary and instrumented ARM64 local-mode evidence, and two owned worker fixture regressions. The hosted test gates remain distinct. [A–Z report](XEN_MISSION_027B_REPORT.md)

Mission 027B independently matched the hosted migration ledger and catalog, passed rolled-back two-user RLS assertions and public API denials, built the current ARM64 application, and checked 58 default-lane tests and six additional fixture tests. The current configured desktop lane verified intentional rejection, positive Auth for two hosted users, distinct profile loading, DPAPI resume after restart and online sign-out. Mailbox, authenticator enrollment and physical accessibility remain open. [Current report](XEN_MISSION_027B_REPORT.md)
