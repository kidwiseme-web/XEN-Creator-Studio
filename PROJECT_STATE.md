# Mission 001 project state

Completed on November 21, 2026.

## Project and host

- Project directory is `C:\Users\frank\OneDrive\Desktop\XEN-Media-Downloader`.
- The native GUI executable is `XEN Media Downloader.exe` at the project root. Its PE machine and subsystem were verified as ARM64 (0xAA64) and Windows GUI.
- Microsoft Surface Pro X with Microsoft SQ1, eight logical CPUs, approximately 8 GB RAM, and approximately 248 GiB free on C: at inspection.
- Windows 11 25H2 build 26200.9457 on ARM64. WebView2 and ARM64 Node.js v24.17.0 with npm 12.0.1 were already installed.
- With approval, Visual Studio Build Tools 2022 v17.14.45, ARM64 MSVC, and Windows 11 SDK 10.0.26100 were installed. The installer returned 0 and vswhere confirmed the requested components.
- Rust 1.100.0 for `aarch64-pc-windows-msvc` was installed under `.toolchain` with no persistent PATH changes.
- yt-dlp 2026.10.26, FFmpeg and FFprobe N-128970-g11337618b2-20261116 installed under `tools`. Release SHA-256 digests, ARM64 PE headers, and actual launches were verified.
- Tauri 2.12.7, React 19.3.1, TypeScript 5.9.3, and Vite 7.3.8 are recorded in the lockfiles.

## Implemented

Analyze links and show source-provided title, duration, thumbnail, resolutions, and formats. Download best-quality video with audio, select compatible MP4 output, or convert to MP3. The native engine handles FFmpeg merging, live progress and speed, cancellation, FFprobe verification, staging cleanup, and non-overwriting publication. The desktop app includes destination selection, local history, and Open file and Show in folder actions.

## Verification

- TypeScript and Vite production build passed. Tauri debug build passed for `aarch64-pc-windows-msvc`. The executable launched on the Surface and exposed a responsive XEN Media Downloader window. The documented Build command also passed on a repeat run after closing the first test window. The root executable matched the fresh build and reopened successfully.
- Two native unit tests passed for URL validation and Windows filename handling.
- Three real native integration tests passed. The local FFmpeg-generated DASH fixture advertised distinct H.264 and AAC tracks, and yt-dlp merged them into MP4 in Best and MP4 modes. FFprobe verified both 4.017-second MP4s and a 4.017-second MP3. The error test covered unsupported content, HTTP failure, unavailable resolution, cancellation during transfer, and staging cleanup.
- The live integration downloaded the complete MDN rabbit320.mp4 test asset. FFprobe verified its H.264 video, AAC audio, and 7.800-second duration. Its 834,563-byte size matched the published source.
- A temporary localhost WebView2 test instance exercised the rendered desktop UI and real native IPC. Analyze, Download video, verification notice, alternate destination, history reload, and Show in folder passed. The saved MP4 matched the public SHA-256 `d0502ba7824940e90424847cd6094c858bab778703e382a0fbb71db533e4ad30`. A second FFprobe check counted 234 H.264 video packets and 335 AAC audio packets. The persisted Windows settings file contained the verified history entry and the restored download folder. The test output remains in the project-local `.toolchain` directory.
- yt-dlp extracted 61 formats and a 635-second duration from Blender's public Big Buck Bunny YouTube upload during a separate metadata-only check.

## Issues and remaining checks

- The initial DASH run failed because the test fixture wrote its segments outside the HTTP server's fixture directory. Its corrected rerun passed all three integration cases.
- Wikimedia returned HTTP 429 and the W3C host returned a 403 challenge during public-media preflight. Mozilla's published sample passed.
- The Windows screenshot tool reported "window is not a usable app window". The live WebView test covered app behavior. The OS picker interaction and Open file playback remain unverified.
- Downloads from YouTube and the other named social platforms remain to be tested with authorized links. Extractor availability may vary by source and media. The project has a local debug executable for Mission 001.

# Mission 002

Mission 002 adds required-fragment failure, source-duration verification, track-aware progress, restricted FFprobe demuxers, clearer authentication errors, and single-instance settings protection. It introduces a separate production build and portable ARM64 ZIP. The Mission 001 executable was preserved under `.toolchain/mission-001-recovery` and hash-checked.

Platform results and the full QA record are in [PLATFORM_COMPATIBILITY](docs/PLATFORM_COMPATIBILITY.md) and [QA_REPORT](docs/QA_REPORT.md).


Final status on November 21, 2026 is **PARTIALLY VERIFIED**. The optimized Windows ARM64 build and portable archive passed packaging and desktop QA. The project-root executable now matches the QA-tested extract and launched successfully. Three unit tests and four real integration tests passed, along with TypeScript and Rust checks. Verified real outputs include the Blender YouTube film, Blender Studio Short, NASA's X-linked audio, and the MDN sample. See the platform report for untested platforms and Reddit's authentication failure. The Mission 001 recovery executable remains available.


# Mission 003

Completed November 21, 2026. Overall status is **PARTIALLY VERIFIED**. XEN 0.1.1 was built for Windows ARM64, verified as an extracted portable package, and promoted to the project-root launcher after hash comparison and desktop QA. The root GUI reopened and showed the restored Downloads destination.

Production accepts public HTTPS on port 443. A per-job proxy checks address policy, DNS and redirected destinations for yt-dlp and thumbnails. FFmpeg performs local processing and FFprobe verifies staged files. Bundled ARM64 Deno handles the packaged YouTube solver. The proxy does not enforce operating-system isolation for child tools.

Eight unit tests, five integration tests, TypeScript, Cargo format/check, production build and controlled desktop QA passed. Verified fixtures include YouTube, Shorts, native Facebook video, Facebook Reels, Instagram Reels, native X video and the redirected MDN sample. TikTok refused the test IP and Reddit required authentication. Regular Instagram video and Pinterest are untested.

The Mission 002 executable and ZIP are retained. The executable in .toolchain/mission-002-recovery matches SHA-256 E4A65FF5DEC362D834C267DF49E50F8883914C361190CDF231D7FCFAFAA90883. The new package is artifacts/XEN-Media-Downloader-0.1.1-win-arm64.zip.

See the [security audit](docs/SECURITY_AUDIT.md), [release readiness](docs/RELEASE_READINESS.md), [platform results](docs/PLATFORM_COMPATIBILITY.md), and [QA report](docs/QA_REPORT.md). Recommended Mission 004 is OS-level child process containment, a clean Windows ARM64 account or VM, remaining authorized fixtures, and direct audio-output verification. Mission 004 has not started.

# Mission 004

Completed on November 21, 2026. Overall status is **PARTIALLY VERIFIED**. XEN 0.1.2 was built, packaged, tested while extracted, and promoted to the native Windows ARM64 launcher. The last working 0.1.1 launcher and ZIP are preserved with their original digests in .toolchain/mission-003-recovery.

Media tools join a Windows Job Object at creation. XEN passes only required I/O handles, uses a scoped temporary environment, and cancels native work on app close. The HTTPS proxy remains the application network boundary. Windows still permits ordinary same-user file and socket access to a job member. See the [security audit](docs/SECURITY_AUDIT.md) for the evaluated Windows isolation options.

The package passed fresh settings and empty history, the Windows Downloads default, Unicode and spaces in paths, read-only and deleted destinations, history across restart, closure during active staging, and Windows shell actions. The original user settings were restored byte for byte. Windows Media Player rendered the authorized sample, Windows playback reported completion, and FFmpeg decoded H.264 and AAC. Audible device output and a separate Windows account or machine remain unverified.

Final checks passed for TypeScript, Rust, fourteen unit/security tests, five live integration tests, and the optimized build. The final package reverified YouTube, Shorts, Facebook video, Facebook Reels and native X. The Instagram fixture was rate-limited in the first run and was omitted from the final replay.

See the [QA report](docs/QA_REPORT.md) and [release readiness](docs/RELEASE_READINESS.md). Recommended Mission 005 is a brokered, independently tested Windows network/filesystem boundary and playback validation on a separate approved ARM64 account or machine, including audible output.

# Mission 005

Completed November 21, 2026. Overall status is **PARTIALLY VERIFIED**. XEN 0.1.3 was built, packaged, verified from an extracted copy, and promoted to the active Windows ARM64 launcher. The 0.1.2 executable and ZIP were preserved and hash-checked in .toolchain/mission-004-recovery.

XEN now has a responsive dark desktop workspace, an opt-in clipboard shortcut, a serial batch queue and a completed download manager. It supports automatic analysis before each queued download, per-job selections, pausing between jobs, cancellation, removal, retry, sizes, and confirmed history clearing. Audio options include MP3 and source M4A. MP4 compatibility mode prioritizes H.264/AAC. The native process and output controls remain active.

Five queue model tests, fourteen Rust unit and security tests, five live integration cases, TypeScript and Rust checks, and the optimized 0.1.3 build passed. Extracted-app QA verified real public downloads, serial queue control and cancellation, responsive layout, shell actions, history persistence, and file-preserving history clearing. The licensed YouTube fixture displayed live thumbnail, formats and resolutions and delivered a complete AAC M4A.

Playlist preview and expansion are deferred. In-flight and pending rows are session-only. The clipboard controls passed without reading real clipboard contents. OS-level network and filesystem isolation remain open. Recommended Mission 006 is bounded playlist preview and selection, queue recovery across restart, and full WebView2 process-tree profiling with larger queues.

See the [QA report](docs/QA_REPORT.md) and [release-readiness record](docs/RELEASE_READINESS.md).


# Mission 006

Completed November 21, 2026. Overall status is **PARTIALLY VERIFIED**. The optimized Windows ARM64 0.1.4 launcher was promoted and reopened successfully on the Surface. The 0.1.4 portable ZIP is in artifacts. The verified 0.1.3 launcher and archive were preserved in .toolchain/mission-005-recovery and hash-checked again at promotion.

Queue rows persist in local settings and reopen paused with their links, order, formats, preferred heights, destinations and available metadata. An interrupted job can be removed or manually retried. The native publication receipt recovers an already published verified file by identity and avoids duplicate history. Live interruption tests covered metadata extraction and registered transfer. Mux/processing, a failed history/settings write and publication crash windows were covered by controlled fixtures and native integration.

The public Project Gold YouTube playlist preview showed seven entries and added only the selected member. Preview is limited to explicit YouTube playlists and up to 100 entries. The real Windows clipboard passed valid, unsupported, plain-text, empty, multiline and busy cases. Fresh-profile QA restored the original settings bytes and clipboard.

Current media results are six verified native categories, two restricted attempts and two categories without authorized native fixtures. Vimeo required login. Live media results and full process-tree measurements are in docs/PLATFORM_COMPATIBILITY.md and docs/QA_REPORT.md. Keep the same native access policies when investigating other sources.

Priorities for Mission 007 are repeatable forced-termination tests during FFmpeg mux and publication, authorized native Instagram feed and Pinterest video fixtures, and validation on a clean ARM64 Windows account with long-run resource and OS isolation checks.

# Mission 007

Completed November 21, 2026. Overall status is **PARTIALLY VERIFIED**. Mission 007 was research, source audit and isolated media tests. The 0.1.4 launcher, production source, native tools and package remain intact. The 0.1.4 executable and ZIP were copied and hash-checked in .toolchain/mission-006-recovery. Seven frontend and 21 existing native unit tests passed. Five integration cases and three subprocess helper functions are excluded from the native unit runner.

The bundled ARM64 tools matched 76 decoded frames in a lossless trim, combined two edits and image cards, rendered an SRT cue, verified H.264/AAC and detected known scene/silence events. A 30-second 1080p CPU encode passed in 23.491 seconds FFmpeg wall time. Driver-specific Qualcomm Media Foundation hardware encoding passed with explicit NV12 in 5.379 seconds and full decode verified both streams. D3D11 decode and 540p proxy generation also passed.

The proposed Studio architecture uses versioned non-destructive projects, an app-lifetime Download controller, scoped local media grants, a serial native render lane and verified export. Optional AI starts with offline analysis. No model was installed. Public release still needs clean ARM64 and OS isolation verification, plus exact recovery tests during mux and history commit. Authorized standard Instagram and Pinterest fixtures remain open and TikTok/Reddit access results carry forward.

Start with the [Studio architecture](docs/xen-studio/MASTER_ARCHITECTURE.md), [benchmarks](docs/xen-studio/PROOF_OF_CONCEPT_RESULTS.md) and [roadmap](docs/xen-studio/IMPLEMENTATION_ROADMAP.md). Mission 008 has not started.


# Mission 008

Completed November 21, 2026. Overall status is **PARTIALLY VERIFIED**. XEN 0.1.5 was built for Windows ARM64, tested from an extracted package and promoted to the active launcher. The verified 0.1.4 launcher and archive are retained and hash-checked in .toolchain/mission-006-recovery. Original application settings matched their pre-QA digest after testing and startup.

Studio implements a local single-clip workflow with native file selection, a scoped playback proxy, frame-aligned trim, atomic versioned project files, explicit source reattachment and verified CPU MP4 export. The shell provides Home, Download, Studio, Settings and Help. A real authorized download queue continued during import, playback, precise trim and save. Both jobs completed once, and Studio state survived navigation and project reopening after restart. The 76-frame desktop clip passed full decode, H.264/AAC and exact fixture-frame alignment.

Nine frontend and 26 native unit tests passed. Five downloader integration cases and both CFR/VFR native Studio fixture runs passed. Native tests covered storage, output collisions, cancellation, and malformed or missing project data. Live packaged downloader tests passed playlist selection, clipboard, queue recovery, shell opening/reveal and M4A. YouTube succeeded during the Studio cross-workspace run and later returned a source access denial for another format attempt. A targeted active-download shutdown rerun passed after the first long suite missed its graceful-close assertion.

Remaining items include more WebView2 codec and long-duration tests, full keyboard/Narrator and Windows scaling validation, exact export publication-crash recovery, and OS filesystem/network enforcement. Prior external platform limitations carry forward. See [QA](docs/QA_REPORT.md), [release](docs/RELEASE_READINESS.md), and [architecture](docs/xen-studio/MASTER_ARCHITECTURE.md). Recommended Mission 009 is Studio reliability and accessibility before widening the editor scope. Mission 009 has not started.

## Mission 009 candidate

The 0.1.6 source adds image intros and outros, shared composition timing, schema 2 project metadata with schema 1 loading, and checked export recovery. Release and verification details are in [QA report](docs/QA_REPORT.md) and [release readiness](docs/RELEASE_READINESS.md). The 0.1.5 recovery app and ZIP were copied and rehashed before candidate creation.

### Mission 009 disposition

The verified 0.1.6 launcher is installed at the project root and opened responsively. The final ARM64 portable run verified full image composition and export with two direct authorized jobs, Save As, explicit relinking after restart, and 286 H.264 frames over 9.533333 seconds. Normal application settings were restored before promotion. Overall status is Partially Verified due to unfinished end-to-end Narrator and physical keyboard coverage, production-scale performance testing, and forced interruption at every Studio boundary. See the release and QA reports before beginning additional work.

## Mission 010 engineering

The 0.1.7 source journals export intent before allocating a stage, records the latest recovery action, guards project replacement with another identity check after flushing the sibling temporary file, and ignores repeat close requests once shutdown begins. Related tests terminate owned ARM64 fixture subprocesses and examine recovery twice. The visible Save As command remains available. The keyboard accelerator now also has a Studio-scoped WebView route based on the logical key value. See [Mission 010 QA](docs/QA_REPORT.md) and [release readiness](docs/RELEASE_READINESS.md) for the release disposition.

### Mission 010 disposition

Overall status is **PARTIALLY VERIFIED**. The final ARM64 0.1.7 executable was atomically promoted and launched with the original settings. The deterministic recovery tests passed, final-package Ctrl+Shift+S opened both real Save As dialogs, final-package 286-frame export passed, and active export shutdown/restart cancelled FFmpeg without publishing or changing source/project bytes. The earlier 0.1.7 build passed the complete cross-workspace run and downloader suite. It differed from the promoted build in the physical-code check for Save As. The 0.1.6 and 0.1.5 recovery pairs remain verified.

Remaining work includes a fully physical keyboard-only pass, wider Narrator announcements and audible output, real touch/high-contrast coverage, forced power-loss durability, and independent Windows worker confinement. A focused future implementation is a clean-account AppContainer prototype for offline Studio workers. [Mission 010 QA](docs/QA_REPORT.md) · [release](docs/RELEASE_READINESS.md) · [future Media Library architecture](docs/future-product/XEN_MEDIA_LIBRARY_ARCHITECTURE.md)

## Mission 011

0.1.8 is an unsigned local Windows ARM64 candidate. 0.1.7 remains the active and recoverable launcher. Studio recovery notices now persist separately as focusable live status, errors accept focus, and the unsaved dialog exposes its descriptive text to assistive technology. Offline AppContainer execution met its synthetic fixture checks in the native harness. The AppContainer lifecycle is test-only while production grant and crash cleanup work remains.

## Mission 012 development work

The historical 0.1.7 launcher and unpromoted 0.1.8 ZIP retain their original identities. Studio source adds a debug-only feature, studio-appcontainer, with an explicit XEN_STUDIO_APPCONTAINER=1 launch opt-in and a visible Studio status. The broker owns read-only input copies, per-command AppContainer profiles, staging and a durable lifecycle journal. It hands results to the established host verification and publication policy. The new [engineering backlog](docs/engineering/MASTER_BACKLOG.md) tracks historical and current release gates and deferred work.


The development package passed extracted Windows ARM64 workflow and active-shutdown checks. Overall status is PARTIALLY VERIFIED. The 0.1.7 launcher stays active. Remaining gates include complete uninterrupted physical keyboard coverage, dynamic Narrator announcements, independent ARM64 and real power-loss checks. Mission 012 established a local Git engineering baseline for future reconciliation.

## Mission 013

XEN 0.1.7 remains active. The local 0.1.9 revision 3 candidate adds handle-based path checks, identity-bound staging recovery, scoped space checks and persistent Studio status updates. All three 0.1.9 archives are preserved with distinct names. See [release hashes](docs/RELEASE_READINESS.md), [QA evidence](docs/QA_REPORT.md) and the [promotion gates](docs/engineering/RELEASE_BLOCKERS.md). Separate Windows account, independent hardware and accessibility qualification remain open.

## Mission 014

0.1.10 is a frozen Windows ARM64 debug candidate. It uses a Studio-only Ctrl+E handler, keeps Save focus through its busy state, and applies operation-local ACLs with checked handles. Review [candidate hashes](docs/RELEASE_READINESS.md), [current QA](docs/QA_REPORT.md), [release blockers](docs/engineering/RELEASE_BLOCKERS.md) and [product sequencing](docs/engineering/PRODUCT_EXECUTION_PLAN.md). The account and hardware gates are independent.

Mission 014 disposition remains partially verified. The final archive passed the core frozen-candidate and simultaneous-render fixtures. The duplicate Narrator announcement still reproduces, and the cancellation text defect is recorded as XEN-STUDIO-002. Keep the 0.1.7 launcher active and replay the relevant fixtures after the next repair.


## Mission 015

The preserved root launcher remains 0.1.7. The frozen Mission 015 Windows ARM64 development archive is 0.1.11. The tested Studio completion and cancellation repairs are in the candidate. Its exact desktop suite recorded single Save speech in four contexts, full composition decode, source reattachment, active Studio cancellation alongside a real Download, successful retry, and safe active-export shutdown.

The release decision remains non-promotion. A process interruption at Download stage allocation before the durable ownership record left an isolated staging directory. Restart correctly retained completed history and marked the job interrupted. Post-journal recovery quarantined the stage and allowed a successful retry. Track the pre-journal gap as XEN-REL-001. A final Narrator sample still repeated the cancellation announcement twice even though the visible operation reached one correct terminal state. Track cancellation speech in XEN-A11Y-002 and XEN-STUDIO-002. The initial combined test also encountered the Windows Security network-access prompt. The Studio-only and extended runs completed without granting an exception. Physical-keyboard continuity, touch, independent audible playback, separate standard account and separate hardware remain open. [QA](docs/QA_REPORT.md) · [Release decision](docs/RELEASE_READINESS.md) · [Product roadmap](docs/engineering/FUTURE_ROADMAP.md)


## Mission 016

The working launcher remains 0.1.7. Development revision 2 of 0.1.12 is frozen for Windows ARM64. Download staging now journals a unique intent before allocation and binds its identity before use. The revision 2 native suite passed 16 forced process exits with two recovery loads each. The desktop replay recovered the durable stage and retried two interrupted jobs. XEN-REL-001's Mission 015 defect has a verified repair on the tested ARM64 filesystem. Abrupt device and volume failures remain tracked independently.

Frozen revision 2 produced one cancellation request, reply and DOM insertion per operation in the concurrent run. Two settled Windows Narrator samples each recorded one cancellation and the earliest sample recorded no cancellation. XEN-A11Y-002 and XEN-STUDIO-002 remain open for consistent speech delivery. Revision 1 is archived after a native timestamp mismatch surfaced in the desktop workflow. The [release assessment](docs/RELEASE_READINESS.md), [QA evidence](docs/QA_REPORT.md) and [product roadmap](docs/engineering/FUTURE_ROADMAP.md) carry the qualification and future scope forward.


## Mission 017

The project-root launcher is the qualified frozen 0.1.13 for the owner's Surface Pro X. Its local Download and Studio smoke passed, and all 11 existing history entries and the owner's settings hash were preserved. Keep the 0.1.7 executable and archive available for rollback.

Bounded atomic metadata replacement covers a demonstrated Windows open-handle failure mechanism. The exact candidate passed held-file controls, safely closed active jobs, and completed Studio import and relinking in the OneDrive-backed fixture. The historical Studio denial's precise cause remains open. The owner confirmed general audible Narrator operation. Operation-level application, Speech Recap and human observations remain separate. External distribution gates and deferred requirements remain open. [Release decision](docs/RELEASE_READINESS.md) · [QA results](docs/QA_REPORT.md) · [Creator handoff](docs/engineering/CREATOR_EXPERIENCE_NEXT_PHASE.md)


## Mission 018

The owner launcher remains 0.1.13. Frozen development candidate 0.1.14 implements the first creator workflow slice across Studio and the shared Windows shell. It improves import, relinking, editing navigation, preview height, phase communication and Download empty states. Before-and-after measurements and screenshots are in the [desktop audit](docs/engineering/UX_PRODUCT_AUDIT.md).

The XEN Voice research records a future local-first provider architecture and evaluation plan. The Media Library stays in the roadmap, including safe reattachment and non-destructive indexing of approved Grok collections. [Release status](docs/RELEASE_READINESS.md) · [Voice research](docs/engineering/XEN_VOICE_TECHNOLOGY_RESEARCH.md)


## Mission 019

Active local XEN remains 0.1.13. The exact frozen 0.1.14 passed the automated qualification review using Mission 018 evidence. The owner deferred the supervised walkthrough, and release promotion awaits owner verification and authorization.

Development branch `codex/xen-mission-019` adds an ordered, non-destructive Studio sequence of up to eight clips in 0.1.15. The sequence saves and reopens with per-clip trims and scoped relink. Selected-clip preview uses the existing AppContainer worker when enabled. Sequence export remains deferred. [Release readiness](docs/RELEASE_READINESS.md) · [QA evidence](docs/QA_REPORT.md)


## Mission 020

The 0.1.13 launcher remains active. Preserve frozen 0.1.14 and 0.1.15 and the 0.1.7 rollback. The 0.1.16 Windows ARM64 development build adopts the XEN Creator Studio display name, maintains the original app identifier, and adds isolated ordered MP4 export and persistent Light, Dark and Auto appearance. The branch is `codex/xen-mission-020`. [QA](docs/QA_REPORT.md) · [Release](docs/RELEASE_READINESS.md)

## Mission 021 release lifecycle

The owner baseline remains portable 0.1.13. The frozen 0.1.16 experience was opened with required AppContainer and disposable data. Human feedback remains open. The new code targets 0.1.17, with 0.1.18 reserved for a separately identified update pilot. See docs/engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md for the runbook and docs/engineering/XEN_MASTER_PRODUCT_REQUIREMENTS.md for future work.

## Mission 021B

Mission 021B created the optimized ARM64 0.1.19 candidate to remove the development profile from the local release path. The confirmed active application remains repository-root portable 0.1.13 pending exact installed qualification and explicit owner activation. Keep previous freezes and the isolated 0.1.18 pilot.

## Mission 021C

Local XEN Creator Studio 0.1.19 is activated from the owner-approved frozen installer. The primary Desktop link and Start menu link target the per-user ARM64 executable at C:\Users\frank\AppData\Local\XEN Creator Studio\XEN Creator Studio.exe. The 0.1.13 executable and verified private snapshots remain available for rollback. Production distribution and the production update service are still separate and unavailable.

## Mission 022 amendment

Installed 0.1.19 remains the local owner release. Its executable, settings, previous installer and portable rollback match their frozen baseline hashes. Development 0.1.20 adds the local Media Library and Studio handoff. Its unsigned ARM64 artifacts are frozen under .toolchain/mission-022/candidate/0.1.20. The separate full execution prompt is pending. [Scope and qualification](docs/engineering/XEN_MEDIA_LIBRARY_READINESS.md)

## Mission 022B

Installed 0.1.19 remains the active local release. Exact 0.1.20 ordinary Library and Studio replay succeeded in the same-account disposable profile. 0.1.21 adds explicitly scoped files, optional recursion, ordered batch handoff, relink, catalog-only removal, bulk tags, cache maintenance and additional metadata filters. [022B report](docs/engineering/XEN_MISSION_022B_REPORT.md)

## Mission 022C

0.1.19 remains the installed local release. Unsigned 0.1.22 is frozen on the separate Mission 022C development branch and has partial exact desktop qualification. It adds independent isolated metadata and thumbnails, normalized multiple collection memberships, Unicode search, safer SQLite migration and a bounded hash/cache path. See the [mission archive](docs/missions/MISSION_INDEX.md), [evidence report](docs/engineering/XEN_MISSION_022C_REPORT.md), and [completion matrix](docs/engineering/XEN_MISSION_022_COMPLETION_MATRIX.md).

The gallery refinement continues Mission 022C in frozen 0.1.23. Its compact Grid/List layout and visible-file processing were verified locally. The owner deferred independent installer upgrade and rollback. Preserve the exact earlier 0.1.22 freeze and installed 0.1.19. [Refinement and screenshot evidence](docs/engineering/XEN_MISSION_022C_GALLERY_REFINEMENT.md)

## Mission 022D

0.1.19 remains installed with unchanged live settings. 0.1.23 is the verified frozen Media Library development baseline. Exact prompt attribution remains open after bounded fresh, copied and QA startup comparisons. The owner deferred independent installer replay. The Mission 023 plan is ready for review and implementation requires separate authorization. [Evidence](docs/engineering/XEN_MISSION_022D_REPORT.md) · [Studio handoff](docs/engineering/XEN_MISSION_023_HANDOFF.md)

## Mission 023

Installed 0.1.19 remains unchanged. Frozen unsigned ARM64 0.1.24 implements the one-track Studio timeline, twenty-clip capacity, native split and history, and lazy owned preview. The 12- and 20-clip workload produced separately decoded 120-second exports. Native regression lanes and the exact disposable desktop timeline replay passed. [Full qualification](docs/engineering/XEN_MISSION_023_REPORT.md) · [Architecture](docs/engineering/XEN_MISSION_023_ARCHITECTURE.md)

## Mission 024

Installed 0.1.19 and prior freezes remain protected. Unsigned ARM64 0.1.25 adds native audio tracks, source-authorized audio Library handoff, sample-based mixing and bounded waveform and preview. Both 120-second productions passed independent decode. Exact desktop editing and mixed preview passed with a native-registered disposable fixture. Neural voice assets await separate authorization and qualification. [A–Z evidence](docs/engineering/XEN_MISSION_024_REPORT.md)

## Mission 024B voice development

The original instructions are archived and the voice qualification branch is `codex/xen-mission-024b`. Preserve installed 0.1.19, frozen 0.1.25 and the live profile. Development model assets and generated fixtures stay in `.toolchain/mission-024b`. [A–Z evidence and outstanding gates](docs/engineering/XEN_MISSION_024B_REPORT.md).

### Mission 024B integrated candidate

Frozen 0.1.26 passed the exact seeded desktop workflow for local speech generation, preview cache, durable audio provenance, native Library registration and placement. The installed 0.1.19 and frozen 0.1.25 hashes matched their records. Development voice assets are optional and separate. Independent installer, native picker, human playback and listening, accessibility, redistribution and production gates remain open. [A–Z report](docs/engineering/XEN_MISSION_024B_REPORT.md) · [Integrity](.toolchain/mission-024b/candidate/0.1.26/integrity.json)

## Mission 025 production finishing

The exact instructions and 171 original requirements are preserved. The working branch is `codex/xen-mission-025`. Installed 0.1.19 and frozen 0.1.26 remain protected. Studio adds schema 6 production settings, native local recognition, captions, transitions, title and logo layers and publication formats. Owner reference recordings and the optional recognition pack are separate local development data. Frozen 0.1.27 is the unsigned ARM64 development candidate. Its exact executable passed isolated Windows startup and Studio caption, title and vertical preview replay. The 60- and 120-second native production runs passed independent decoding. Installer upgrade and rollback remain deferred. See the [A–Z report](docs/engineering/XEN_MISSION_025_REPORT.md) and [candidate integrity](.toolchain/mission-025/candidate/0.1.27/integrity.json) for measured and outstanding gates.

## Mission 025B long-form transcription

Work is on `codex/xen-mission-025b`. The archived mission, 171 inherited requirements, installed 0.1.19 and frozen 0.1.27 remain intact. The implementation uses the existing isolated native audio and recognition workers. Frozen 0.1.28 is the unsigned ARM64 development candidate. Exact disposable desktop replay verified reviewed narration captions, caption styling and vertical safe-area guides. Independent installer qualification remains deferred. See the [execution checkpoint](docs/engineering/XEN_MISSION_025B_CHECKPOINT.md), [baseline reconciliation](docs/engineering/XEN_MISSION_025_COMPLETION_MATRIX.md) and [architecture](docs/engineering/XEN_MISSION_025B_ARCHITECTURE.md) for current evidence and remaining work.

## Mission 026 Guardian and Motion Engine

Mission 026 preserves installed 0.1.19 and the frozen 0.1.27 and 0.1.28 artifacts. The development branch is `codex/xen-mission-026`. Guardian adds read-only, current-session outcomes at the existing Windows worker boundary. Original Motion and crossfade experiments are isolated from the production app. Frozen unsigned ARM64 0.1.29 passed an exact desktop replay and all ten artifact hashes matched. Surface Pro X startup timing varied across both builds. Six alternating-order pairs left the cause unresolved. [Candidate manifest](.toolchain/mission-026/candidate/0.1.29/integrity.json) The earlier accessibility, audio endpoint, installer and licensing gates remain in force. [Qualification report](docs/engineering/XEN_MISSION_026_REPORT.md) · [Coverage and architecture](docs/engineering/XEN_MISSION_026_ARCHITECTURE.md)

## Mission 026B Projects, templates and artifacts

Mission 026B is archived by SHA-256 and work is on the separate branch codex/xen-mission-026b. Installed 0.1.19 with its settings and all 30 manifest entries across 0.1.27, 0.1.28 and 0.1.29 matched recorded hashes. The Projects and verified MP4 catalog are wired to Studio. Six built-in production templates have a versioned clip-plan implementation. Integrated verification and qualification remain in progress. [Completion matrix](docs/engineering/XEN_MISSION_026B_COMPLETION_MATRIX.md) · [Execution checkpoint](docs/engineering/XEN_MISSION_026B_CHECKPOINT.md)

## Mission 026B frozen development candidate

Frozen unsigned ARM64 0.1.30 passed fresh and populated disposable desktop replays. All 91 entries across the nine available frozen manifests matched, and the installed 0.1.19 executable and settings retained their recorded hashes. The 51 default ARM64 tests, six independent production outputs, linked-source duplicate export, package round trip and recovery checks passed. Video-only portability, fixed built-in templates and MP4 artifacts are the current scope. The report records scoped qualifications and incomplete physical and production gates. Mission 027 remains unstarted. [A–Z report](docs/engineering/XEN_MISSION_026B_REPORT.md) · [Candidate manifest](.toolchain/mission-026b/candidate/0.1.30/integrity.json)

## Mission 026C

Work is on codex/xen-mission-026c. Installed 0.1.19 and all 91 entries in the nine candidate manifests matched at intake. Both supplied ZIPs yielded 50 verified WebPs. The references stay outside runtime packaging. [Execution checkpoint](docs/engineering/XEN_MISSION_026C_CHECKPOINT.md) · [Visual audit](docs/engineering/XEN_MISSION_026C_ASSET_AUDIT.md)

## Mission 026C frozen development candidate

Unsigned ARM64 0.1.31 is frozen. Both passing isolated desktop replays match its executable bytes. The installed executable and live settings, both source archives, both original Motion outputs and all 102 entries across ten frozen manifests verified at closeout. Custom templates, typed artifacts, capability discovery and v2 audiovisual packaging are implemented. Five 30/30/60/120/120-second portable productions passed independent decoding across qualifying source shapes. Repeated-source 12-clip FFmpeg allocation failure remains open as XEN-PERF-002. Installed 0.1.19 remains active. [A–Z report](docs/engineering/XEN_MISSION_026C_REPORT.md) · [Development manifest](.toolchain/mission-026c/candidate/0.1.31/integrity.json)

## Mission 026D

The archived directive and current branch work are recorded in the [026D checkpoint](docs/engineering/XEN_MISSION_026D_CHECKPOINT.md). Installed 0.1.19 and the frozen 0.1.31 baseline remain protected. The controlled graph comparison isolated repeated-input fan-out as the leading memory cause. ARM64 development, recovery and exact desktop qualification are tracked separately.

Unsigned ARM64 0.1.32 is frozen. Exact desktop and native picker replays passed in disposable profiles. Independent verification passed for both long repeated-source cases and the frozen application's two-clip export. Installed 0.1.19 and live settings match their recorded digests. Independent installation, activation, physical accessibility, device playback, startup attribution and cross-workspace load remain open. [A–Z report](docs/engineering/XEN_MISSION_026D_REPORT.md) · [Candidate manifest](.toolchain/mission-026d/candidate/0.1.32/integrity.json)

## Mission 026E preliminary qualification

Archived Mission 026E. Installed 0.1.19 and the 113 frozen artifact hashes verified at intake. A cold, private backup and disposable 0.1.19 restore passed. The exact 0.1.32 Production templates first-click race reproduced. A narrow frontend fix justifies unsigned ARM64 0.1.33 development qualification. The independent installer registration and rollback gate is still blocked. [Checkpoint](docs/engineering/XEN_MISSION_026E_CHECKPOINT.md) · [A–Z report](docs/engineering/XEN_MISSION_026E_REPORT.md)

Mission 026E froze unsigned ARM64 0.1.33 and verified the first-click correction in fresh and reused profiles. The copied-data candidate migration and restart retained all 11 history rows, and the exact 0.1.19 restore launched normally on a disposable profile. All 124 artifact hashes verified. Local activation is blocked at XEN-REL-003/004 due to shared NSIS registration. [A–Z report](docs/engineering/XEN_MISSION_026E_REPORT.md) · [Freeze](.toolchain/mission-026e/candidate/0.1.33/integrity.json)

## Mission 026F

Independent NSIS upgrade and rollback remain deferred. Windows 11 Home and the current-user registration rule out supported local Sandbox, full Hyper-V and a same-account alternate-destination test. The exact 0.1.33 portable launcher passed with an isolated local profile and no debugger flags. Installed 0.1.19 and rollback bytes remain protected. Mission 027 is ready for separately authorized development. [A–Z report](docs/engineering/XEN_MISSION_026F_REPORT.md) · [Portable instructions](docs/engineering/XEN_MISSION_026F_PORTABLE.md)

## Mission 027 identity and infrastructure

The original directive and infrastructure amendment are archived. The local account implementation and native tests are checkpointed. GitHub and Supabase account discovery succeeded, with neither dedicated XEN target qualified. The GitHub CLI credential is invalid, and the Supabase CLI reported no platform access token. The installed 0.1.19 and qualified portable 0.1.33 were preserved. [Checkpoint](docs/engineering/XEN_MISSION_027_CHECKPOINT.md) · [Infrastructure registry](docs/engineering/INFRASTRUCTURE_REGISTRY.md)

## Mission 027 consolidated authorization

The authorized targets are private GitHub `quickcastitapp/xen-creator-studio` and a new Free Supabase organization named `XEN Creator Studio` with development project `xen-creator-studio-dev`. Related names grant no scope. The audited 96-file source-only root was restored locally and all file digests matched. External provisioning requires provider sign-in. The identity candidate remains gated. [Current qualification report](docs/engineering/XEN_MISSION_027_REPORT.md)

Mission 027 browser provisioning created the dedicated private GitHub repository and separate Free Supabase organization. The audited source snapshot is staged locally, and the development project form is prepared with default RLS and explicit grants. Source transfer and actual database provisioning remain open. [Evidence](docs/engineering/XEN_MISSION_027_REPORT.md#browser-provisioning-follow-up)

The audited GitHub main root was pushed and verified. Draft PR #1 contains the ARM64-tested token checks and locally verified profile migration. The exact Free Supabase project answered a read-only dashboard query. Its hosted migration and exact desktop tests remain open. [Mission 027 evidence](docs/engineering/XEN_MISSION_027_REPORT.md#live-read-only-development-verification)

## Mission 027B

Hosted migration preflight passed on the dedicated Free project. The supported migration runner's atomic history behavior is reflected in the migration and existing draft review. Two earlier ignored worker regressions passed with a new synthetic fixture. Hosted writes and exact live Auth qualification remain pending. [Checkpoint](docs/engineering/XEN_MISSION_027B_CHECKPOINT.md) · [Fixture reconciliation](docs/engineering/XEN_MISSION_027B_IGNORED_TESTS.md)

Mission 027B migration recovery verified native PowerShell 7.7.0 and found a pinned-CLI display parser defect. The exact hosted history and schema were still empty. The JSON-based migration guard passed disposable CLI and PostgreSQL qualification. [Recovery checkpoint](docs/engineering/XEN_MISSION_027B_CHECKPOINT.md#migration-history-correction)

Mission 027B hosted migration is applied and independently verified. Hosted catalog, RLS and anonymous API denial passed. A reviewed password-validation and provider-link fix passed the frontend build and 58 native ARM64 tests. Six additional fixture tests passed. Draft #1 contains the fixes and remains unmerged. The exact ARM64 debug app passed hosted sign-in for both test members, profile isolation, DPAPI restart and vault cleanup on sign-out. Mailbox, actual MFA enrollment and release gates remain open. Installed 0.1.19 and frozen 0.1.33 were preserved. [Current report](docs/engineering/XEN_MISSION_027B_REPORT.md)

## Mission 036 capability review and local build update

XEN 0.1.42 adds per-platform Post drafts and a local Post queue with optional reminder time, load, copy, open upload page, mark as posted and remove. Download check passed for a public YouTube video and a public non-YouTube MP4 website in the app. Research and connector limits are in [XEN_CAPABILITY_GAPS_2026.md](docs/engineering/XEN_CAPABILITY_GAPS_2026.md). Frontend build, 67 native tests and the ARM64 build passed. The 0.1.42 candidate is in `.toolchain/mission-036/candidate/0.1.42/portable/`. The local installed app at `%LOCALAPPDATA%\XEN Creator Studio` was updated from the verified candidate; the previous 0.1.19 files are backed up in `.toolchain/installed-0.1.19-backup/`. Next open gaps: clip finder, transcript editing actions, per-platform packaging checks, thumbnail text preview, and optional direct publishing connectors after demand is proven.

## Mission 037 next-level upgrade: packaging check, thumbnail title overlay, transcript tools

XEN 0.1.43 adds three features from the 0.1.42 gap list. Post now has a video check: choose an exported video and FFprobe reads its shape, length, file size and codecs, then XEN checks it against common limits for YouTube, TikTok, Instagram Reels, Facebook, Threads, X, Snapchat Spotlight and LinkedIn; phone rotation is respected. Thumbnail tools in Studio and Post now draw a title on the thumbnail (bottom, center or top; yellow or white), show YouTube feed-size previews (360 × 203 and 168 × 94) and save the result as a new PNG (`thumbnail_save_overlay`). Studio transcription now has search, jump to segment time, copy transcript, copy without filler words, and remove filler words from the transcript text before adding captions. Research update and new sources are in [XEN_CAPABILITY_GAPS_2026.md](docs/engineering/XEN_CAPABILITY_GAPS_2026.md).

Checks: `npm run build` passed. Native ARM64 tests passed: 69 passed, 0 failed, 49 ignored (two new `studio::package` parse tests). Release build passed and the 0.1.43 candidate is in `.toolchain/mission-037/candidate/0.1.43/portable/` with `integrity.json`; exe SHA-256 `03E73FFCFFCCD0137DC89D3F27853447A77E36024C4BEA14254DFDB83341400E`; tool hashes unchanged. The installed local app at `%LOCALAPPDATA%\XEN Creator Studio` was updated from the verified candidate and the installed exe hash matches.

App check on installed 0.1.43: footer shows 0.1.43. Post video check on `XEN-flower-2b15e7d088c2.mp4` (960 × 540, 0:05, 1.1 MB, h264 + aac) showed "Fits 6 of 8 platform checks" and warned Instagram Reels and Snapchat Spotlight about the wide shape. Post thumbnail from frame at 1 s (320 × 240), title "Zoo in 19 seconds" drawn on the preview and feed previews, saved as `overlay-XEN-Meatthezoo-a0c2e9487626-frame-1000.png` (PNG 320 × 240 RGBA) and shown as "Title overlay". Studio transcript tools were built and type-checked but not run in the app, because the local Whisper transcription pack is not installed. Still open: clip finder, transcript cut that removes words or fillers from the video itself, long-pause removal, separate per-platform title and description fields, and optional direct publishing connectors after demand is proven.

## Mission 038 Studio clip finder: highlight ranges to vertical, square and wide clips

XEN 0.1.44 adds a Clip finder panel to Studio (`src/ClipFinder.tsx`, native `studio::clipfinder::studio_clip_export`). The user marks up to 12 named highlight ranges in the selected clip, by typing start and end times or using Start at playhead and End at playhead. Ranges are saved per project name in local storage, can be jumped to in the preview, and removed. The user picks formats (Vertical 9:16 · 1080 × 1920, Square 1:1 · 1080 × 1080, Wide 16:9 · 1920 × 1080) and an output folder. XEN renders each range × format as its own verified MP4 through the existing sequence export worker, frame-snaps the ranges, never replaces existing files (adds a number to the name), supports cancellation, and lists the saved file names. Clips use the picture and sound of the selected clip only; captions, music, text and logo overlays are not added.

Checks: `npm run build` passed. Native ARM64 tests passed: 71 passed, 0 failed, 49 ignored (two new clip finder tests for safe clip names and non-replacing output names). Release build passed. Candidate is in `.toolchain/mission-038/candidate/0.1.44/portable/` with `integrity.json`; exe SHA-256 `207C35871D2C0329F1CA40BF86B8C959BC19E18727D5353663877DE79F43DE4A`; tool hashes unchanged. The installed local app at `%LOCALAPPDATA%\XEN Creator Studio` was updated from the verified candidate and the installed exe hash matches.

App check on installed 0.1.44: footer shows 0.1.44. Imported `XEN-Me at the zoo-a0c2e9487626.webm` (18.9 s) as an Untitled Studio project. Marked two ranges, "Opening" 0:00.5–0:03.0 and "Big reveal" 0:10.0–0:12.5, chose all three formats, and exported to `.toolchain/mission-038/out`. The app reported "Saved 6 highlight clips" and wrote six MP4 files. FFprobe on all six: H.264 video at 30 fps plus AAC audio; vertical 1080 × 1920, square 1080 × 1080, widescreen 1920 × 1080; durations 2.47–2.53 s (74–76 frames, frame-snapped). Output names use the source file stem, for example `XEN-XEN-Me-at-the-zoo-a0c2e9487626-Opening-vertical.mp4`. Still open: transcript cut that removes words or fillers from the video itself, long-pause removal, separate per-platform title and description fields, and optional direct publishing connectors after demand is proven.


## Mission 039 Studio transcript actions: text cut, filler words, clip handoff, pause removal

XEN 0.1.45 adds transcript actions to Studio (`src/TranscriptionWorkspace.tsx`, `src-tauri/src/studio_textedit.rs`). Search the transcript and jump the preview to a segment (already present in 0.1.43); tick transcript segments to set a text range from the first ticked segment to the last; cut the selected range from the video (native `studio_transcript_cut`); send the text range to Clip finder as a new highlight range; remove filler words from the video (the transcript text is matched, and each match is cut from the video at an approximate time proportional to its character offset in the segment); and remove long pauses from the video (`studio_pause_cut`). Cut actions operate on the selected clip's source time and snap the cut ranges to video frames; the cut clip is replaced by the kept parts (first keeps the clip id, the rest get new ids), transitions on the clip are dropped, and one edit history entry is recorded so Undo restores one cut. Cut actions are disabled for source "Selected clip audio" transcripts when the clip has a trim start, and for production-audio transcripts, with a message. Long pause removal decodes the selected clip trim audio through FFmpeg astats (16 kHz, 20 ms bins, -40 dBFS threshold), cuts pauses at or above the chosen length (0.5, 0.8, 1.0, 1.5 or 2.0 s; default 0.8 s), keeps 0.2 s of quiet on each side, and also cuts long leading or trailing silence; it reports the count and removed time, or a notice when no pause is found. Captions and audio tracks keep the old timeline and are marked stale after a cut.

Checks: `npm run build` passed. Native ARM64 tests passed: 74 passed, 0 failed, 49 ignored (three new `studio::textedit` tests: cut merge and kept pieces, cuts at the edges, pause detection from sound levels). Release build passed. Candidate is in `.toolchain/mission-039/candidate/0.1.45/portable/` with `integrity.json`; exe SHA-256 `8445E9FA0A0020722C42962B34F958D0FAE01166139A5A9D28D53E0C80F2C0CE`; tool hashes unchanged. The installed local app at `%LOCALAPPDATA%\XEN Creator Studio` was updated from the verified candidate and the installed exe hash matches.

App check on installed 0.1.45: footer shows 0.1.45. Transcribed `XEN-Me at the zoo-a0c2e9487626.webm` (4 segments, 33 words) with the local Whisper pack. Search and jump to a phrase showed matches and moved the preview. Ticked segments 3 and 4 and used "Send selection to Clip finder": it added the range and opened Clip finder. "Cut selected range from video" removed 5.6 s: the 18.934 s clip became two clips, 13.333 s and 0.067 s (timeline 13.4 s), with the notice "Cut 5.6 s (segments 3 to 4) from the video. Check the preview."; Undo restored one 18.934 s clip. After adding ", um," to segment 2 text, "Remove filler words from video" removed 1 word (0.33 s): the clip became 5.333 s and 13.267 s. Test clip `.toolchain/mission-039/gap-test/zoo-gap.mp4` (21.933 s, 3 s of black and silence in the middle) was transcribed; "Remove long pauses from video" at 0.8 s reported "Removed 1 long pause (2.7 s) from the video. Check the preview.", the timeline went from 21.933 s to 19.267 s, and the clip split into 5.200 s and 14.067 s. On a clip with no long silence the button reported "No pauses of 0.8 s or longer were found." Final build also verified the segment checkbox row layout. Still open: separate per-platform title and description fields, optional direct publishing connectors after demand is proven, and clip finder extras (automatic highlight suggestions, captions/music/text/logo on highlight clips).


## Mission 040 per-platform export checks before export and in Post

XEN 0.1.46 adds shared platform rules in `src/platformChecks.ts` (moved from `PostPackageCheck.tsx`): platform checks for YouTube, TikTok, Instagram Reels, Facebook, Threads, X, Snapchat Spotlight and LinkedIn compare video shape (9:16 vertical where needed), duration and file size. Studio now has an "Export check" panel (`src/ExportPlatformCheck.tsx`) for the selected clip or clip sequence: it shows the chosen platform, the planned export size and shape from the Production format preset, the duration, and an estimated file size from the clip bitrate and export format (the final size is checked in Post after export). It warns when the aspect, duration or estimated size does not fit the chosen platform. Export MP4 and the Export menu command stop at a warning: the app announces the warning and shows an "Export anyway" and "Cancel" box before any save dialog or render starts. Choosing another platform or format clears the warning state. Post now marks the chosen platform in the Video check list and shows a warning (or a fit note) for the chosen platform in the write-post column, updating when the platform changes or the check is cleared.

Checks: `npx tsc --noEmit` passed. Native ARM64 tests passed: 74 passed, 0 failed, 49 ignored (unchanged; frontend-only change). Release build passed. Candidate is in `.toolchain/mission-040/candidate/0.1.46/portable/` with `integrity.json`; exe SHA-256 `7335BC4DDBB631D0195F2A1D7EECED73CCDBCDCFED49D6E11717D566C0FAD14A` (see integrity.json); tool hashes unchanged. The installed local app at `%LOCALAPPDATA%\XEN Creator Studio` was updated from the verified candidate and the installed exe hash matches.

App check on installed 0.1.46: imported `.toolchain/mission-039/gap-test/zoo-gap.mp4` (21.9 s, 320 × 240, wide 16:9). Studio Export check for YouTube: "Fits YouTube." For Instagram Reels: "Check before export for Instagram Reels: This video is wide 16:9 (320 × 240). Export a 9:16 vertical video in Studio for this platform." Clicking Export MP4 did not open the save dialog; it announced "Export check has warnings for Instagram Reels. Choose Export anyway to export." and showed the warning box with "Export anyway" and "Cancel". Export anyway opened the "Export verified MP4" save dialog (then cancelled). Setting Production format to Shorts, TikTok, Reels, Snapchat · 9:16 · 1080 × 1920 changed the check to "Fits Instagram Reels." with planned export 1080 × 1920 (vertical 9:16), 0:22, about 18.7 MB estimated. In Post, checking zoo-gap.mp4 showed "Fits 6 of 8 platform checks" with YouTube marked as the chosen platform and "Video fits YouTube / Shorts." in the write-post column; picking Instagram Reels marked that row as the chosen platform and showed "Video check for Instagram Reels: This video is wide 16:9 (320 × 240). Export a 9:16 vertical video in Studio for this platform." Not run in the app: duration and file-size warnings (the same rule code runs in the existing Post check) and a full export to confirm the saved file size. The Studio file size is an estimate from the selected clip bitrate and the export format, not a measured render.


## Mission 041 Post drafts and queue cleanup

Reviewed the 0.1.42 Post local storage and queue code in `src/PostWorkspace.tsx` and simplified it without changing the storage keys or data shape. One `readJson` helper and one `store` helper now cover drafts, pages/channels and the queue; `isRecord` and a capped `text` helper replace repeated type and length checks. The draft loader uses one compact branch for the pre-0.1.42 single shared draft instead of the old `draftAliases` function. Queue items use one `cleanQueueItem` function, pages/channels reuse the form's `linkProblem` link rule instead of a second URL test, and the save-to-queue action builds the shared fields once for new and updated posts. Post text assembly and id generation now each have one helper, and the queue and page limits are named constants. Review also found and fixed a defect: drafts and queue items were sliced to 10,000 caption characters on reload, but Facebook allows 63,206, so long Facebook captions were cut; the caption cap is now 63,206 and applies in drafts and the queue. The pre-0.1.42 draft migration is kept.

Checks: `npx tsc --noEmit` passed. Native ARM64 tests passed: 74 passed, 0 failed, 49 ignored (unchanged; frontend-only change). Release build passed. Candidate is in `.toolchain/mission-041/candidate/0.1.47/portable/` with `integrity.json`; exe SHA-256 `49CA77BB9109BB88B561850E2D312DA89213D92A6B19A95C94ED1FE7E5F889A3`; tool hashes unchanged. The installed local app at `%LOCALAPPDATA%\XEN Creator Studio` was updated from the verified candidate and the installed exe hash matches.

App check on installed 0.1.46 data and 0.1.47 build: Post opened with the saved Instagram Reels selection and empty draft from the earlier session. Typed "Queue test 0.1.47" as caption, chose Save to post queue ("Saved to the post queue for Instagram Reels."), closed the app, and started 0.1.47 again. The caption draft, selected platform and the saved queue item were all restored from local storage. Then removed the test queue item and cleared the test caption. Not run in the app: loading a 63,206-character caption, a pre-0.1.42 legacy draft, or damaged local storage data.


## Mission 042 Post page and channel link rule check

Checked the page/channel link rules in the installed 0.1.47 app (no 0.1.41 build is installed). On the Post page with Facebook chosen, added "Redirect test" with the link `https://www.facebook.com/share/1AbCdEfGhIjkLmNo/`. The form accepted and saved it ("Redirect test added. XEN opens this page when you choose it."). Choosing "Open Facebook upload for Redirect test" showed "This link is not a page, channel or upload link for this platform. Remove redirect, login or share links." and did not open the browser. Then added "Zoo Page" with `https://www.facebook.com/MyPage`; it was accepted, selected, and "Open Facebook upload for Zoo Page" opened the page in the browser ("Zoo Page opened in your browser."). Both test entries were then removed from Post and the platform selection was set back to Instagram Reels. Finding: the add form only checks https and login data in the link; the redirect, login and share link rule runs in the native open command, so a bad link can be saved but is refused before the browser opens.


## Mission 043 Home landing page, legal pages, device account, local data deletion, Shorts series splitter and new GitHub repo

XEN 0.1.48 adds four areas. (1) Studio Clip finder has a Long video to Shorts series panel (`src/ClipFinder.tsx`): split a long video, movie or episode into numbered parts by fixed part length or by number of parts; label styles Episode, Part, Reel, Movie and Season + episode (`S01E01`); optional series or movie title; start number/season and episodes per season; generated ranges replace the current clip list and every label can be edited inline before export. The existing clip export renders each part as its own verified MP4. The native highlight limit rose from 12 to 100 (`MAX_HIGHLIGHTS`, `src-tauri/src/studio_clipfinder.rs`). (2) Home is a new workspace and the default landing page (`src/HomePage.tsx`), reachable at any time from the side panel Home button. It has header tabs that scroll to sections, hero, simple sponsor notice, features, how it works, free download section, FAQ, full footer and version. Footer tabs open full in-app pages: Privacy Policy, Terms of Service, Cookie Policy, Acceptable Use Policy, Refund and Free Software Policy, Contact, About and Account. These legal pages are detailed drafts with an explicit notice that they were not reviewed by a licensed attorney. Download buttons open the GitHub release asset through the native `open_external_link` command, which only allows `https://github.com/kidwiseme-web/XEN-Creator-Studio...` links. macOS and Linux are marked "Not available yet" because the code base is Windows-only. (3) Account and data (`src/AccountSettings.tsx`, `src-tauri/src/identity.rs`): when no hosted identity provider is configured, a device account is stored at `identity-v1/device-account.json` with salted iterated SHA-256 password and recovery-code hashes, optional hashed session token and DPAPI vault `local://device-account`. Flows: create account (one-time recovery code), sign in with optional stay signed in, resume on restart, sign out, reset password with recovery code (new code shown), save/load profile, delete account with current password. The hosted provider path also gained DeleteAccount. `privacy_delete_local_data` (`clear_local_data` in `src-tauri/src/main.rs`) removes only app-owned entries (settings, media library, worker data, previews, transcription, thumbnails, identity, Facebook cookies), refuses symlinks, and keeps downloaded, exported and source media. (4) New public repo `kidwiseme-web/XEN-Creator-Studio` holds the 0.1.48 source and release; existing repos were not changed. README added.

Checks: `npx tsc --noEmit` passed. Native ARM64 tests passed: 77 passed, 0 failed, 49 ignored, including new tests for device account register/sign in/reset/delete, local data deletion scope, and external link allow-list. Release build passed twice. Final candidate is in `.toolchain/mission-043/candidate/0.1.48/portable/` with `integrity.json`; exe SHA-256 `4B951DA37FEAC9083737C0BEFF59B69220A4CF9F973C31C4BEAB90CE700A7321`; tool hashes unchanged. Installed local app at `%LOCALAPPDATA%\XEN Creator Studio` updated from the verified candidate and the installed exe hash matches.

App checks on installed 0.1.48: Home opens as the default workspace with 0.1.48 in header, footer and status bar. Footer Privacy Policy opened the full policy page; Contact and About opened their pages; Account opened Your account and data. Device account: created test account `creator.test@example.com` (recovery code shown), signed in with stay signed in, closed and restarted the app and it resumed signed in, opened Studio from Continue to production, signed out, reset the password with the recovery code (new code shown), signed in with the new password, deleted the account (identity folder empty afterward), and removed the test leftover. Landing hero changed to Continue to production and back to the signed-in view after returning Home. Series splitter: imported `.toolchain/mission-039/gap-test/zoo-gap.mp4` (0:21.9), set title "Zoo Movie", label style Season + episode, 2 episodes per season, 4 parts; generated `Zoo Movie S01E01`, `S01E02`, `S02E01`, `S02E02` with 5.5 s parts, renamed the first label to `Zoo Movie - Opening (S01E01)` inline, exported vertical only to `.toolchain/mission-043/export-test`; app reported "Saved 4 highlight clips" and FFprobe showed 1080 x 1920 vertical MP4s of 5.47 to 5.53 s each with matching names. Fixed a duplicate back-to-home bar on the Account page found during the check, rebuilt and verified a single bar, and restarted the app on the new build. Not run live: Delete local app data (would erase the user's real projects, settings and history; covered by native unit test only), the download buttons end to end in the app, and the Terms, Cookies, Acceptable and Refund tabs beyond the shared legal page renderer (Privacy Policy was opened live). Limits: macOS and Linux builds are not published because the code is Windows-only; legal pages are drafts and not reviewed by a lawyer; device accounts are local to one PC and do not sync; no email is sent for password reset.


## Mission 044 Admin console and XEN Assistant

XEN 0.1.49 adds the Admin console and XEN Assistant. Admin backend is `src-tauri/src/admin.rs`; UI is `src/AdminWorkspace.tsx`, shown in the sidebar only when `admin_status` reports the signed-in account email is on the admin list. Default admins are `kidwise.me@gmail.com` and `maksimumgreenelectronics@gmail.com`; admins are stored in `%LOCALAPPDATA%/local.xen.media-downloader/admin-v1/admins.json` with six Controls (assistantEnabled, allowDownloads, allowExports, allowBrowserOpen, allowRemoteAi, allowConnectors). Every admin command checks the signed-in email natively; non-admins get an error. Audit log `admin-v1/audit.jsonl` stores latest 500 entries (UI shows 100); admin actions and assistant tool actions are recorded. Tabs: Overview (account mode, download/queue counts, version, data folder, assistant status), Admins (add/remove email), Feature controls (switches save immediately), Audit log (view, clear). `identity.rs` gained `Action::ChangePassword` for device and provider accounts and `signed_in_email`; AccountSettings has a Change password form.

XEN Assistant backend is `src-tauri/src/assistant.rs`; UI is `src/AssistantWorkspace.tsx` with Chat and AI and connectors tabs. Local planner understands download URLs, local video paths, reel/episode/part/movie/season styles, counts, part seconds/minutes, start number/season, episodes per season, platform names, titles in quotes; it can plan `download` (reuses engine download_tracked + queue settle), `create_reels` (direct FFmpeg split and scale/pad to 1080x1920 vertical, 1080x1080 or 1920x1080 with libx264+aac, ffprobe verification; outputs under `Downloads/XEN Assistant/<Title>-xxxx`), `open_browser` (only known platform upload URLs), `open_folder` (restricted), and `mcp_call`. Optional OpenAI-compatible `/chat/completions` endpoint (HTTPS, or HTTP on localhost) uses a DPAPI-protected API key in `assistant-v1/secrets.dpapi`; remote MCP connectors (HTTP/SSE initialize, tools/list, tools/call) use DPAPI-protected bearer tokens. Static connector templates: WaveSpeedAI, Notion, Linear, Supabase, GitHub. Assistant chat persists in `assistant-v1/conversation.json`. Tauri assetProtocol enabled with scope `$DOWNLOAD/XEN Assistant/**` and CSP updated so local previews play. Live previews use `convertFileSrc`; "Send to Post" writes `xen.post.draft` for the platform and opens Post with the draft loaded.

Seeded a device account for `kidwise.me@gmail.com` in real app data `identity-v1/device-account.json` with a generated temporary password and recovery code (kept outside the repo in `.toolchain/mission-044/`, not committed). The app was left signed in with stay signed in, so Admin is visible after restart; password can be changed in Home → Account and data → Change password.

Checks: `npx tsc --noEmit` passed. Native ARM64 tests passed: 84 passed, 0 failed, 49 ignored (new admin tests, assistant local planner/parse/part-label tests). Release build passed. Final candidate in `.toolchain/mission-044/candidate/0.1.49/portable/` with `integrity.json`; exe SHA-256 `8A44C0759B3D7715A9091D8A366AE3B68BB5B090E83750C91571C61C056F226C`; zip `XEN-Creator-Studio-0.1.49-windows-arm64.zip` size 161,729,460, SHA-256 `3DACAF05B583B76807F086136EBC0C292FDE63EF625AC42FA4D27EBBF6E60E8E`. Installed app at `%LOCALAPPDATA%\XEN Creator Studio` updated from the verified candidate and the installed exe hash matches.

App checks on installed 0.1.49: signed in as seeded admin; sidebar showed Admin; Overview showed 2 admin emails, 6/6 assistant permissions, version 0.1.49. Admins tab listed both default emails (signed-in email has no Remove button). Feature controls toggle "Enable XEN Assistant" off then on, and Audit log showed both entries with actor email. Assistant Chat: prompt to split `.toolchain/mission-039/gap-test/zoo-gap.mp4` into 4 reels titled "Zoo Reel" for Facebook created 4 verified vertical clips in 9 s under `Downloads/XEN Assistant/Zoo-Reel-9f02`; video preview rendered live with duration 0:05; "Send to Post" opened Post with Facebook selected and caption/hashtags loaded. AI and connectors tab rendered templates and forms. Restarted the installed build and it resumed signed in with Admin visible; fixed checkbox layout and duplicate "Reel Reel" label in part labels (`Zoo Reel 2`). Left the test clips and Facebook draft on disk for inspection (can be deleted).

Limits: device accounts allow one account per PC, so admin access is tied to the signed-in device account email; the second admin email works after switching the device account or on provider/multi-account builds. The built-in planner is rule-based, not a trained model; remote AI planning and live cloud MCP connector calls were not tested because no API key or connector token was available. Browser opening sends platform upload pages to the default browser; full Chromium automation (signing in, creating pages, auto-uploading/posting) is not implemented. No video transcripts are sent to the assistant. macOS and Linux builds are not published; legal pages remain drafts not reviewed by an attorney.

## Mission 045 Optional model providers, Ollama detection, attachments and send options

XEN 0.1.50 extends XEN Assistant so models are optional additions and the built-in local planner remains complete without any key or model. Providers: Built-in local planner, Automatic (uses the first installed Ollama model when the local server is running, otherwise the built-in planner, default), FreeBuff API (`https://api.freebuff.page/v1`, OpenAI-compatible), Cloud (Claude API, `https://api.anthropic.com/v1`), ChatGPT (OpenAI API, `https://api.openai.com/v1`), Ollama (`http://127.0.0.1:11434`, native `/api/chat` with `format: json` and optional images) and Custom OpenAI-compatible endpoint (HTTPS, or localhost HTTP). Each provider has its own DPAPI-protected key in `assistant-v1/secrets.dpapi` (`ai-key-<provider>`), its own base URL and model profile in `assistant-v1/config.json`, and a model list cache in `assistant-v1/models.json`. `assistant_list_models` fetches `/models` (Claude `/models?limit=100` with `x-api-key` and `anthropic-version`), `assistant_select_model` switches the active model from the Chat picker, and `assistant_inspect_attachments` validates attachments. Ollama models are detected from `/api/tags` (1500 ms timeout, no proxy) and from installed `ollama.exe` locations. Chat falls back to the built-in planner when a model call fails and records the failed `model` tool run. URLs reject non-HTTPS except localhost, credentials, queries and fragments; model-list and reply bodies are capped at 512 KB; keys are never returned in views or written to the audit log. Config defaults to automatic; admin `allowRemoteAi` gates model listing, selection, saving and use, and the assistant shows the built-in planner while disabled.

Chat UI has a model picker with Automatic, Built-in and grouped provider models (keyless paid providers show a disabled hint), plus button with upload tools (files, image, video) opening the native dialog, attachment chips with image previews and remove, max 6 attachments, and send with attachments and empty text. Attachments accept video, image, audio and document files up to 4 GB; built-in planner uses the first attached video as input; image attachments up to 4 (8 MB each) are sent to OpenAI-compatible, Claude and Ollama models. Send options persist in localStorage: Send on Enter (default on; off uses Ctrl+Enter and Shift+Enter adds a newline) and Auto-send draft to Post (opens Post with the draft after a reply with a post package). Assistant replies have a Copy button. AI and connectors tab has provider cards with status, Configure forms, base URL, key field, Load models, model select/manual model, Use this provider for chats, Save and use, and Remove saved key. README and PROJECT_STATE updated; version bumped to 0.1.50 in package, Cargo, tauri.conf, HomePage, README and main.rs.

Checks: `npx tsc --noEmit` passed. Native ARM64 tests passed on final source: 88 passed, 0 failed, 49 ignored (new tests for provider URL rules/presets, Ollama tag/model-list parsing, provider reply parsing, local planner using attached video). Final release build passed; candidate in `.toolchain/mission-045/candidate/0.1.50/portable/` with `integrity.json`; exe SHA-256 `12380ECF7E20AE4D9EFCF39DB24C31198E4C008A61F0DD2096AAD3D285EE459B`; zip `XEN-Creator-Studio-0.1.50-windows-arm64.zip` size 161,807,023, SHA-256 `D0BC51BF4B6A05A7F090021BF019E36083EA07D3319753A28AF9A8AFB717C5CD`; installed exe hash matched candidate. Left installed app signed in as admin, Assistant on Automatic with real Ollama detected (4 installed models: llama3.2:3b, phi4-mini:latest, qwen3:4b, qwen3:latest); test provider config/keys, test conversation and test clips folder were removed afterward.

Live checks on installed 0.1.50: With real Ollama running, startup showed "Ollama (auto): llama3.2:3b", picker listed all 4 Ollama models, selecting qwen3:4b switched status, selecting llama3.2:3b and sending a greeting returned a real Ollama reply "(Planned with Ollama (local models) · llama3.2:3b.)" while qwen3:4b exceeded the original 120 s timeout and fell back to the built-in planner (Ollama timeout later raised to 240 s; qwen3:4b was not retested on the final build). Plus → Upload video attached `.toolchain/mission-039/gap-test/zoo-gap.mp4` (710 KB) with chip; Built-in planner then split the attached video into 2 verified clips in `Downloads/XEN Assistant/Gap-Test-0cf3` (test folder later removed), preview played and a Post package appeared. Plus → Upload image attached `.toolchain/mission-045/test-image.png` with thumbnail. Local mock server (`.toolchain/mission-045/mock_ai.py`, OpenAI/Anthropic formats) tested: ChatGPT card loaded 2 models, saved `test-chatgpt-key` in Windows protection, chat returned mock reply for gpt-4.1, image attachment was sent as `image_url` and mock confirmed it; Cloud (Claude API) card loaded 2 models, saved `test-claude-key`, chat returned mock Claude reply for claude-haiku-4-5; FreeBuff card loaded 2 models, saved `test-freebuff-key`, saved as active provider; its mock chat request used Bearer auth without logging the key; auto-send draft to Post toggled on opened Post with Facebook, caption "Auto post caption" and hashtags "#auto #test". Error checks: non-HTTPS base URL rejected, missing FreeBuff key gave "Add an API key for FreeBuff API first.", missing-key paid providers disabled in picker. Admin: Overview showed version 0.1.50 and 6/6 permissions, Audit log listed model loads/saves/switches and reel actions with no key values. Admin Feature controls remote AI off made Chat show Built-in local planner and selecting an Ollama model showed "AI model endpoints are disabled by the admin."; toggling it back on restored "Ollama (auto): llama3.2:3b" and cleared the stale error.

Limits: Paid cloud providers (FreeBuff, Claude, ChatGPT) were tested against a local mock server in their request formats, not with live paid accounts because no API keys were available. Real Ollama was tested with llama3.2:3b on this PC (CPU only, slow); qwen3:4b timed out at 120 s in the earlier build, and the final 240 s timeout was not tested with qwen3:4b. Ollama model quality depends on the installed model. Live cloud MCP connectors remain untested because no token was available. Browser opening still sends platform upload pages to the default browser; automatic uploading/posting is not implemented. A test Facebook draft ("Auto post caption") from the auto-send check remains in the local Post draft. macOS and Linux builds are not published; legal pages remain drafts not reviewed by an attorney.

## Mission 046 UI sidebar collapse, resizable Assistant chat and preview, real MCP connectors and OAuth

XEN 0.1.51 adds a collapse/expand control to the main side panel (`src/main.tsx`). The header button toggles a 58 px icon rail and stores the choice in `xen.shell.sidebarCollapsed`. Navigation buttons keep their labels for screen readers. The Assistant chat view now shows Chat and Preview side by side (`src/AssistantWorkspace.tsx`). A separator between them is draggable and supports arrow keys; the split is stored in `xen.assistant.split` (default 58, range 32 to 76). Preview shows the latest artifact, with a picker when there are more, and plays video and audio in the preview stage. Message artifact rows are compact buttons.

Connectors now use a real MCP session. Fixed the inverted `isError` check (`Some(true)` is now an error), added protocol version tracking and the `mcp-protocol-version` header on follow-up requests, 512 KB response cap, clear sign-in messages on 401/403, JSON-RPC batch and SSE matching by request id, tool name checks, and session reset on initialize. Added OAuth 2.1 browser sign-in: protected-resource and authorization-server metadata, dynamic client registration, loopback redirect, PKCE S256, state, `resource`, system browser launch, token exchange and refresh. Tokens are stored in the DPAPI-protected secret store. New commands `assistant_connector_oauth` and `assistant_open_link` are registered; link opening allows only HTTPS and localhost HTTP. Catalog cards open a setup dialog with Connect with browser, Save token and test, and Open page. Saved rows have Edit, Test, Browser sign-in and Remove. Test and tool calls reject disabled connectors, and the UI now selects the first tool after a dialog test so Run tool works immediately. Tool output is shown as text instead of the raw JSON wrapper.

Checks: `npx tsc --noEmit` passed. Native ARM64 tests passed: 89 passed, 0 failed, 49 ignored (including SSE, OAuth helper and compact tool output checks). Release build passed. Candidate is in `.toolchain/mission-046/candidate/0.1.51/portable/`; exe SHA-256 `34591753F097B751FA621030A943CB5ADFFE75248A3040F46124439F040D8B37`. The installed local app at `%LOCALAPPDATA%\XEN Creator Studio` was updated from the verified candidate and the installed exe hash matches. Release zip `.toolchain/mission-046/XEN-Creator-Studio-0.1.51-windows-arm64.zip` (161,845,751 bytes) SHA-256 `68801C792062A3E6A3EAF24D41173D289A351B5394D61128132F1048E8E7EF47`.

Live checks on installed 0.1.51: Collapse side panel changed the sidebar to an icon rail (Expand side panel shown) and expanded back. Assistant split started at 44 after the earlier live drag test, then dragged and persisted through restart; final value 59 after reset. With real Ollama `llama3.2:3b`, attached `.toolchain/mission-039/gap-test/zoo-gap.mp4`, split into 2 reels for Instagram, and Preview played Reel 2. Local mock MCP/OAuth server on 127.0.0.1:8798 tested: Connect Notion dialog edited to a mock URL, Connect with browser completed 401 probe, protected-resource metadata, authorization-server metadata, registration, PKCE authorize, token exchange and authenticated MCP initialize, notifications/initialized and tools/list; dialog showed "Connected. 3 tool(s) are available" with tools echo, stream_echo and fail. Supabase dialog tested with manual token `manual-token-123`: Save token and test showed the same 3 tools. Run tool on echo with `{}` returned `echo: {}`; with `{"msg":"hi"}` returned `echo: {"msg": "hi"}`; stream_echo over SSE returned `echo: {"msg": "hi"}`; fail returned the error "Mock tool failed as requested."; unchecked connector Run tool showed "Enable this connector before running its tools."; Remove removed both test connectors. Test connectors, conversation and downloaded test folder were removed afterward. Mock server stopped.

Limits: Real cloud MCP connectors (Notion, Linear, Supabase, GitHub, WaveSpeedAI) were not tested with live accounts because no tokens were available. OAuth and token flows were tested end to end against the local mock server, not against those live services. Paid AI providers remain untested on live accounts. The local Post draft from earlier auto-send tests may still contain test captions. macOS and Linux builds are not published; legal pages remain drafts not reviewed by an attorney.
