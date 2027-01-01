# XEN Media Downloader

Read AGENTS.md, PROJECT_STATE.md, DECISIONS.md, and README.md before editing. Use this existing project directory and keep changes within the current mission.

Target native Windows ARM64 with Tauri 2, React, and TypeScript. Keep runtime traffic limited to user-requested media and thumbnails. Support authorized public media. Preserve restrictions on DRM, access control, credentials, and telemetry.

Use structured subprocess arguments and verified output. Keep native dependencies local where possible. Obtain explicit approval before administrator-level or system-wide changes. Record actual test results and remaining work in PROJECT_STATE.md.

For Mission 002 context, also read docs/QA_REPORT.md and docs/PLATFORM_COMPATIBILITY.md. Preserve the installed working executable before building a replacement. Run native.ps1 Production to build a separate release, and promote it only after verification. Verify downloaded output before recording success, and record access restrictions and untested platforms explicitly.


For Mission 003 and later, read docs/SECURITY_AUDIT.md and docs/RELEASE_READINESS.md. Keep the public HTTPS guard on for production jobs and keep localhost HTTP confined to the Rust fixture build. Keep yt-dlp, FFmpeg, FFprobe, and Deno in the portable tools directory and verify versions, hashes, architecture, and licenses before updating them. Preserve the Mission 002 executable under .toolchain/mission-002-recovery and its original ZIP.

For Mission 004 and later, keep creation-time Job Object assignment and the explicit inherited handle/environment boundary in the Windows subprocess runner. Keep process lifecycle, proxy enforcement, and OS network/filesystem isolation distinct in findings. Preserve the verified 0.1.1 executable and ZIP under .toolchain/mission-003-recovery. When testing fresh settings, close the current XEN instance, and verify that the original settings file is restored byte for byte.

For Mission 005 and later, keep queue dispatch serial and preserve the native operation cancellation, public HTTPS proxy, verified-output publishing, and creation-time Windows Job Object assignment. Network and filesystem sandbox limits remain documented in the security audit. Keep clipboard reads user-initiated and keep history clearing separate from media files. Preserve the verified 0.1.2 executable and ZIP under .toolchain/mission-004-recovery.


For Mission 006 and later, preserve the verified 0.1.3 launcher and ZIP under .toolchain/mission-005-recovery. Keep recovered queues paused and avoid source access at startup. Retain the same atomic commit for queue and verified history. Scope playlist preview to bounded metadata and enqueue only explicitly selected rows. Preserve the tested media publication, subprocess, and proxy protections. Record exact current platform outcomes alongside historical evidence.


For Mission 007 and later, preserve the verified 0.1.4 launcher and ZIP in .toolchain/mission-006-recovery. Read docs/xen-studio/MASTER_ARCHITECTURE.md, IMPLEMENTATION_ROADMAP.md and SECURITY_THREAT_MODEL.md before Studio changes. Keep local editing independent of AI and accounts. Protect original media and preserve the download controller across workspace changes. Treat provider uploads, model activation and new worker capabilities as separate opt-in boundaries. Carry forward the release gates for real OS isolation, ARM64 validation and crash recovery.


For Mission 008 and later, keep Studio and Download work alive across workspace switches. Keep Studio import and destinations behind native user selection. Restrict the WebView to generated-preview IDs, preserve read-only media grants, use typed frame boundaries, and require full output verification before a no-overwrite publish. Promote a Studio candidate only after testing the actual extracted application and cross-workspace continuity. Preserve the verified 0.1.4 release in .toolchain/mission-006-recovery.

## Mission 009 continuity

Keep the verified 0.1.5 recovery executable and ZIP in .toolchain/mission-008-recovery. Promote a candidate only after the extracted copy passes the Download-to-Studio composition workflow and critical release checks documented in the QA report. Keep selected sources read-only, verify media and file identity before publication, and retain explicit per-source reattachment after reopening a project. Review docs/future-product/ before proposing voice, naming, website, payments or distribution.

The verified project-root launcher after Mission 009 is 0.1.6. Keep the 0.1.5 fallback separate. The final candidate, raw QA run identifiers, and checked hashes are in docs/RELEASE_READINESS.md. Use the same isolated settings procedure for portable regression work.

## Mission 010 continuity

Preserve the verified 0.1.6 executable and archive in .toolchain/mission-009-recovery and the 0.1.5 pair in .toolchain/mission-008-recovery. Run the ARM64 fixture termination harness with scripts/native.ps1 Recovery. Keep fault selection compiled exclusively into Rust test binaries. Do not put fault controls in release configuration or IPC. The 0.1.7 candidate gate requires proof from an extracted copy, including physical Save As keys, Studio recovery, shutdown, and cross-workspace behavior.

The active project-root launcher is now 0.1.7. The final release and both recovery pairs were hash-checked. The requested Media Library work remains design research. Keep a future library opt-in and separate from the current editor and downloader.

## Mission 011 continuity

The project-root launcher is 0.1.7. The extracted 0.1.8 Windows ARM64 candidate is for local QA. Use `scripts/native.ps1 IsolateStudio -Live` for the full test-only offline Studio AppContainer checks and `scripts/native.ps1 StudioStability` for the 720p repeat suite. See [worker isolation](docs/xen-studio/WINDOWS_ARM64_WORKER_ISOLATION.md) for the verified test boundary and remaining production controls.

## Mission 012 engineering continuity

Before changing code, read the [master backlog](docs/engineering/MASTER_BACKLOG.md), [requirements traceability](docs/engineering/REQUIREMENTS_TRACEABILITY.md), [security register](docs/engineering/SECURITY_REGISTER.md), [verification matrix](docs/engineering/VERIFICATION_MATRIX.md), [research register](docs/engineering/RESEARCH_REGISTER.md), [architecture decisions](docs/engineering/ARCHITECTURE_DECISIONS.md), and [future roadmap](docs/engineering/FUTURE_ROADMAP.md), alongside the project, architecture, QA, security and release records above. Reconcile every mission against the backlog and preserve stable IDs, evidence links, unresolved requirements and historical results. Record the exact tested version and build. Keep the root launcher and historical packages until their replacement passes the release gates.

## Mission 013 continuation

Keep the checked-in 0.1.7 launcher and all earlier recovery bytes intact. XEN 0.1.9 revision 3 is an unpromoted ARM64 debug candidate. The development broker and isolated QA app-data override both require the debug feature. Before promotion, reconcile the [release gates](docs/engineering/RELEASE_BLOCKERS.md) with the [verification matrix](docs/engineering/VERIFICATION_MATRIX.md). Mission 013 used fresh app data and WebView2 storage under the owner's existing Windows account.

## Mission 014 continuation

Use [the staged release gates](docs/engineering/RELEASE_BLOCKERS.md), [human verification guide](docs/engineering/HUMAN_VERIFICATION_GUIDE.md), [UX product audit](docs/engineering/UX_PRODUCT_AUDIT.md), and [product execution plan](docs/engineering/PRODUCT_EXECUTION_PLAN.md) alongside the authoritative engineering records. Pin the exact frozen executable for a full release replay. Keep 0.1.7 active until its applicable local gates pass. Preserve all earlier archives.


## Mission 015 continuation

Keep 0.1.7 active and retain the exact 0.1.11 Mission 015 archive. Reproduce and resolve XEN-REL-001 with the disposable pre-journal Download fixture before local promotion. Verify one Narrator cancellation announcement under XEN-A11Y-002 and XEN-STUDIO-002. Keep evidence for same-account desktop traces, synthetic ARM64 suites, separate-account QA and independent hardware distinct. Read the [QA report](docs/QA_REPORT.md), [release decision](docs/RELEASE_READINESS.md) and [stable backlog](docs/engineering/MASTER_BACKLOG.md) before changing gates.


## Mission 016 continuation

Keep 0.1.7 active and preserve both frozen 0.1.12 revisions. XEN-REL-001 has passed ARM64 process-loss and exact desktop staging recovery. Rerun the one-per-action Windows Narrator checks for XEN-A11Y-002 and XEN-STUDIO-002. Diagnose the configuration write and isolated import access denials from the OneDrive-backed QA directory. Use the verified current [release assessment](docs/RELEASE_READINESS.md), [QA record](docs/QA_REPORT.md), and [product execution plan](docs/engineering/PRODUCT_EXECUTION_PLAN.md) when resuming qualification.


## Mission 017 continuation

Carry forward the owner's direct confirmation of audible, followable Narrator output in XEN. Keep operation-specific owner observations, application event counts, native accessibility observations and Speech Recap separate. An absent Recap entry alone does not block local use. Preserve the process-loss recovery protocol, keep the worker permission boundary, and trace Windows access denials at the failed operation without changing OS protections. Use [release readiness](docs/RELEASE_READINESS.md) and the [creator experience handoff](docs/engineering/CREATOR_EXPERIENCE_NEXT_PHASE.md) for the next mission.


The active local launcher is 0.1.13 after Mission 017. Verify its hashes and the 0.1.7 rollback locations in the release record. Preserve the release evidence and the independent external gates. Mission 018 was not started.


## Mission 018 continuation

Keep the active 0.1.13 launcher, rollback and exact frozen 0.1.14 development candidate. Preserve the measured creator workflow, existing security boundaries and the distinction between the owner's general audible Narrator observation and operation-level evidence. Consult the [desktop audit](docs/engineering/UX_PRODUCT_AUDIT.md) and [future XEN Voice evaluation](docs/engineering/XEN_VOICE_TECHNOLOGY_RESEARCH.md) before extending the creator roadmap.


## Mission 020 continuity

Preserve 0.1.13 and the frozen 0.1.14, 0.1.15 and 0.1.16 files. XEN Creator Studio is the display identity. Keep the original application identifier, local metadata and tool trust requirements. Multi-clip export must stay on the scoped worker path and publish only after strict verification. Check the release, installer and administration designs before evolving connected services. Do not treat the deferred owner walkthrough as passed.

## Product requirements continuity

Read and maintain docs/engineering/XEN_MASTER_PRODUCT_REQUIREMENTS.md in each future Codex session. Preserve stable IDs, documented engineering principles and evidence. Reconcile the 4+15 principles if their authoritative source becomes available.

## Permanent mission inheritance

Preserve every applicable prior requirement, security boundary, acceptance criterion, architectural decision, unresolved defect, and verification obligation until the owner expressly supersedes it. A later prompt's omission leaves the inherited requirement in force. Keep all 171 pre-Mission-022 requirements and append newly identified obligations by stable ID. For every failure record its reproduction, status, investigated hypotheses, risk, corrective action, acceptance, verification procedure and assigned phase.

Preserve installed 0.1.19 and all frozen rollback artifacts. Mission 022 authorizes separate Media Library development and local disposable qualification. Carry forward the playback criteria in the master inventory for Studio and Library and track the Surface audio investigation independently under XEN-PLAY-001. Assess watchdogs against observed failure modes and bound retries and resource use. Record local activation, development, release-candidate, public distribution, and production readiness separately.

## Mission 022B continuation

Use the [Mission 022 completion matrix](docs/engineering/XEN_MISSION_022_COMPLETION_MATRIX.md) and [022B evidence report](docs/engineering/XEN_MISSION_022B_REPORT.md). Keep installed 0.1.19 and both development freezes available by exact SHA-256. Keep ordinary frozen launch evidence separate from the debugger-enabled harness. Preserve the 171 stable inventory rows, owner-supplied principles requirement and future Super Admin provisioning decisions. Keep Mission 023 outside this scope.

## Permanent mission workflow

1. Read the [mission index](docs/missions/MISSION_INDEX.md).
2. Read [project state](PROJECT_STATE.md).
3. Read the [master requirements](docs/engineering/XEN_MASTER_PRODUCT_REQUIREMENTS.md).
4. Read the current controlling mission.
5. Review relevant [decisions](DECISIONS.md).
6. Reconcile the [outstanding defects](docs/engineering/MASTER_BACKLOG.md).
7. Execute the authorized work.
8. Record test and artifact evidence.
9. Update requirements and decisions, recording any supersession.
10. Archive the completed mission report and link it from the index.
11. Identify the next approved execution phase.

Mission 022C consolidates the Media Library scope and supersedes the old execution blocker for the unavailable original Mission 022 prompt. Preserve that historical fact and the separate owner 4+15 wording gap.

## Mission 022D

Read the [controlling instruction](docs/missions/MISSION_022D.md) and [qualification report](docs/engineering/XEN_MISSION_022D_REPORT.md). Preserve installed 0.1.19 and frozen 0.1.23 with earlier freezes, owner data and rollback copies. XEN-LIB-004 attribution and independently registered installer upgrade and rollback stay open. Use a separate Windows ARM64 session for installer replay. [Mission 023 planning](docs/engineering/XEN_MISSION_023_HANDOFF.md) requires separate implementation authorization.

## Mission 023

Read the [archived direction](docs/missions/MISSION_023.md) and [Studio architecture](docs/engineering/XEN_MISSION_023_ARCHITECTURE.md). Keep installed 0.1.19 and prior freezes. Preserve sequence export verification, native source grants, project schemas 1–4 and the Library handoff. Mission 024 requires separate implementation authorization.

## Mission 024

Read the [archived instructions](docs/missions/MISSION_024.md), [audio architecture](docs/engineering/XEN_MISSION_024_ARCHITECTURE.md) and [creative knowledge register](docs/engineering/XEN_CREATIVE_KNOWLEDGE_REGISTER.md). Preserve the installed 0.1.19, earlier freezes, AppContainer, typed audio sample bounds and legacy project readers. Model downloads require separate approval when large. Treat attachment code as research only. Mission 025 requires separate authorization.

## Mission 024B

Read the [exact instructions](docs/missions/MISSION_024B.md) and [A–Z status](docs/engineering/XEN_MISSION_024B_REPORT.md). Preserve exact installed 0.1.19, frozen 0.1.25 and 0.1.26, and prior recovery artifacts. Keep optional voice runtime and model files outside the core package, preserve the existing AppContainer and the typed voice input boundary, and guard private script retention. Preserve the pending native picker, human and independent installer checks. Mission 025 needs separate authorization.

## Guardian and performance continuity

Apply the [permanent Guardian policy](docs/engineering/GUARDIAN_POLICY.md) to new and changed subsystems. Keep observation bounded and separate from enforcement, report unknown failure causes as unknown, and preserve process containment and user authority. Record comparable performance and end-to-end correctness receipts before candidate promotion. Preserve the latest verified project, native file authorization and all frozen releases. Read the [026B architecture](docs/engineering/XEN_MISSION_026B_ARCHITECTURE.md) before modifying project storage, templates or artifacts.

## Infrastructure continuity

Before implementing or qualifying an external connection, consult the [infrastructure and connection registry](docs/engineering/INFRASTRUCTURE_REGISTRY.md). Verify the specific authorized target and cost boundary first. Keep credentials and private receipts local. Mission 027 retains its [checkpoint](docs/engineering/XEN_MISSION_027_CHECKPOINT.md) and [controlling amendment](docs/missions/MISSION_027_AMENDMENT.md).

## Release 0.2.0 continuity

XEN Creator Studio 0.2.0 is public on `kidwiseme-web/XEN-Creator-Studio` at tag `v0.2.0` with a GitHub Release. 0.2.0 adds assistant Facebook Page Reels posting through Chromium with one confirmation per reel, admin console guards (native admin checks for signed-in admin accounts, device account transfer and password-confirmed local reset), and the second admin email.

Known limits: live Facebook publishing was not tested with a real account, and Facebook page selectors may need work. A Netscape `cookies.txt` file is needed in Settings. The built-in planner is rule-based. There is no undo or dry run for Facebook posting. One device account per PC. Windows only. Legal pages are drafts not reviewed by an attorney.

Keep these release assets and test numbers accurate: `XEN-Creator-Studio-0.2.0-windows-arm64.zip` (246,453,003 bytes, SHA-256 `E4712E168959CC7E6BE98182E889819D8232500186852F6B4CD89855FCC09DD1`), exe SHA-256 `8BFA664E596B7A0B98071D0C279885CAC39AD5E80BDBDC760566825B72E6DF39`, native ARM64 tests 101 passed, 0 failed, 49 ignored. The x64 0.2.0 assets were rebuilt from main commit `773cd73`: x64 zip 295,166,543 bytes, SHA-256 `E829EEBE75D84467AC5FBD92B7B01A65505B60D05B29E7C48EA27995A0869ACE`, x64 exe SHA-256 `BB5D5F32499B4F5B1510D7434AA821B30C2FB2EA65420F0E47205FEEB67DCD5B`.

## Release 0.3.0 continuity

XEN Creator Studio 0.3.0 adds the Auto highlight finder in Studio next to Clip finder (`src/HighlightFinder.tsx`, `src-tauri/src/studio_highlights.rs`, command `studio_highlights_find`). It reads the local transcript from the Whisper pack and the audio energy of the selected clip. FFmpeg streams one-second RMS levels, so the whole audio is never loaded in memory. Candidate ranges of 15 to 60 seconds are scored out of 100 on length, speech density, sentence start and end, average loudness and optional keyword match. The top 10 non-overlapping picks show start and end time, score, first line of speech and a plain reason. Play preview jumps there in the player; Accept adds the pick to Clip finder as an editable range, and it exports vertical, square or wide like a manual range. Progress and Cancel are shown. A missing transcript is reported in plain words with a Make transcript button. Empty results say why: no transcript, too short, no speech or keyword not found. Whisper sound markers such as [BLANK_AUDIO] are ignored as no speech. Each run writes an admin audit entry (`studio highlights`). Version 0.3.0 is set in package.json, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, HomePage and README.

Known limits: the list shows up to 10 picks, but a short clip can have fewer non-overlapping scored moments (6 picks on a 3:15 clip). Studio imports videos up to one hour and previews up to 48 MiB, so longer or larger files cannot be opened. The transcript is not persisted between sessions; make one when asked. Whisper tiny.en is English only. Scoring is rule-based and the keyword is a simple text match. No cloud service, paid API or credits are used.

Checks for 0.3.0: `npx tsc --noEmit` passed. Native ARM64 tests passed: 107 passed, 0 failed, 49 ignored (6 new highlight tests cover length, sentence boundaries, speech density, keyword match and no match, empty reasons and top-10 non-overlap). Release assets (Windows ARM64): `XEN-Creator-Studio-0.3.0-windows-arm64.zip` (246,502,799 bytes, SHA-256 `26F858C3CBF66F69BFA683C3640A11055D2BABD4F8B3CAFA6622A1FF1DD3A5D5`; exe SHA-256 `D7776E45DF2AE0FB77DC18250EBBB008C0377CEE219F6DB3830B7FD891CF5565`), setup SHA-256 `49E42565CF403566A2E5871192ED31E99D2099430A44E0AA04093ADD198E4B73`, MSI SHA-256 `C0804E0271CF3A3B8732233F3C1590F1093BFBCA434C32FDC82980F5F172B65A`. Keep the release assets and hashes in PROJECT_STATE.md accurate.

## Release 0.4.0 continuity

XEN Creator Studio 0.4.0 adds styled animated captions and subtitle files in Studio (`src/StyledCaptions.tsx`, `src-tauri/src/studio_styledcaptions.rs`, commands `studio_styled_caption_cues` and `studio_styled_caption_export`). The Caption styles panel sits between Auto highlight finder and Clip finder. Presets: TikTok, Reels, Shorts, broadcast. Motion: word by word or phrase pop-in, with short fade or pop. Look controls: font size, bold, text colour, outline or box, position (top, middle, bottom), safe margin, keyword list and keyword colour (case-insensitive, punctuation-insensitive; empty list turns keyword colour off with a plain message). Cues come from the local Whisper transcript: word timestamps when present, else phrase timings spread over words. Preview uses the same native cues as export and draws captions over the Studio player. Export burns captions into an MP4 at vertical, square or wide size and writes matching SRT and VTT files with times starting at 00:00 of the clip range. No transcript gives one message and a Make transcript button. Each export writes an audit entry `studio captions`. Version 0.4.0 is set in package.json, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, HomePage and README.

Known limits: the bundled Whisper tiny.en pack returns no word timestamps, so live captions use phrase timings spread over words; the word-timestamp path is ready and unit-tested. SRT/VTT always hold phrase cues, also with word-by-word burnt captions. Preview covers the Studio preview frame, not only the letterboxed picture area. One clip range per export; one SRT and one VTT plus one MP4 per chosen format. Captions, music, text and logo overlays are still not added inside Clip finder. Studio imports videos up to one hour and previews up to 48 MiB. Everything stays local and free.

Checks for 0.4.0: `npx tsc --noEmit` passed. Native ARM64 tests passed: 116 passed, 0 failed, 49 ignored (9 new tests cover cue splitting, SRT and VTT time formatting, clip offset, keyword matching, word timestamps, phrase fallback, ASS style/animation/safe margins and style validation). Release assets for 0.4.0: `XEN-Creator-Studio-0.4.0-windows-x64.zip` (295,307,041 bytes, SHA-256 `3527F015563C5447CB50F8319F6EDF554CAAA6E6621BD2E4BB38C39D0DEC0581`; exe SHA-256 `F3E829DD8E5FC87AAD57EB9975077043C0165DA1F44B957B4C1B41515C7D5E8A`), setup `XEN-Creator-Studio-0.4.0-windows-x64-setup.exe` (238,660,869 bytes, SHA-256 `DB9B488D068BCCC5C05C0C86B46E8681ED009DA013BC46064EB4804944D8C5A6`), MSI `XEN-Creator-Studio-0.4.0-windows-x64.msi` (295,121,276 bytes, SHA-256 `251DA7EFB26818FDC9B85B0245F0EFFB4651D7378BFE11BE987A469E6E5D7BF1`) Keep the release assets and hashes in PROJECT_STATE.md accurate.

## Release 0.5.0 continuity

XEN Creator Studio 0.5.0 adds the Assistant safety pass: dry-run preview before any action, one-confirm undo for jobs that created files, a local job log, and truthful failures. Code: `src-tauri/src/assistant.rs` (`build_preview`, `PreparedAction`, `PendingFile`, `JobEntry`, `assistant_continue`, `assistant_cancel`, `assistant_undo_job`, `assistant_clear_jobs`, `assistant_log_ui_action`; pending plan in `assistant-v1/pending-plan.json`, job log in `assistant-v1/jobs.json`, newest first, cap 100), `src/AssistantWorkspace.tsx` (preview card with Continue/Cancel, Job log tab with Undo/confirm/Clear/open folder, Undo in chat results, previews for Send to Post, Open Chromium and Run connector tool), `src/style.css`, command list in `src-tauri/src/main.rs`. Before Continue the preview only reads; it does not create folders. Cancel deletes the pending plan and touches nothing else. Prepared clip names are fixed at preview and used at run. Undo removes only the job's recorded files, removes the output folder only when empty, marks the job undone and writes an `assistant undo` audit entry. Downloads, Post sends, browser and folder opens and connector calls are not undoable and the preview and log say so. Success is logged only when the engine command returned success; failures have a reason and a Next step. Version 0.5.0 is set in package.json, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, HomePage and README.

Known limits in 0.5.0: a download preview cannot show the file name, size or length before download; a split after a download in one request lists clip names only after the download finishes; each pending preview covers one plan and a new request replaces the older pending preview; the job log and undo history are local files in `assistant-v1` and capped at 100; square/widescreen splits, real Facebook publish through Chromium and the direct connector Run tool preview were not run live in 0.5.0; the x64 build was compiled and packaged but not installed or run. The assistant planner stays local and offline; no paid service.

Checks for 0.5.0: `npx tsc --noEmit` passed. Native ARM64 tests passed: 119 passed, 0 failed, 49 ignored (3 new tests cover preview builder, undo file list and job log). Release assets for 0.5.0: ARM64: `XEN-Creator-Studio-0.5.0-windows-arm64.zip` (246,681,138 bytes, SHA-256 `5790E570EAE9721DE516C0DCDECAC6F3F2A3BCE70C18E25495F2C079EA4BD192`; exe SHA-256 `F09F55D72EBD6D43CC5DEFF1D75561FB723729CA5D32A9E9A2D719F014D9AE72`), setup `XEN-Creator-Studio-0.5.0-windows-arm64-setup.exe` (198,845,910 bytes, SHA-256 `8B4A73B405E5E9EC1F52D513048BE127A14AA285251A175E4447BFD412C65495`), MSI `XEN-Creator-Studio-0.5.0-windows-arm64.msi` (246,845,820 bytes, SHA-256 `031B94958FDD7D1E18AFDA55850D72C61746E2AD297244EC1625A54B8D784738`). x64: `XEN-Creator-Studio-0.5.0-windows-x64.zip` (295,419,439 bytes, SHA-256 `1075E8BECDE76B03A400FC4697FC5B957F8F8509E70B42AF86258C37341CECC6`; exe SHA-256 `D06C62573EA238699CB07C916E1EA78E169D66FC76B011BE78CC9FA63CABCFF1`), setup `XEN-Creator-Studio-0.5.0-windows-x64-setup.exe` (238,776,448 bytes, SHA-256 `AA188EE741E0982AB4B95FC6018DD32FEABCEC782C8B4D93DDC36B32E50155B2`), MSI `XEN-Creator-Studio-0.5.0-windows-x64.msi` (295,231,868 bytes, SHA-256 `A69837DB51FC6876E439B70513366C3153AF3D02A02D0D33886C2E6916905C48`). Keep the release assets and hashes in PROJECT_STATE.md accurate.

## Release 0.6.0 continuity

XEN Creator Studio 0.6.0 adds Smart reframe for vertical and square exports. Core: `src-tauri/src/studio_reframe.rs` (FFmpeg-only frame sampling at 2 per second, skin-tone/motion/detail subject center, median-3 + EMA smoothing with dead zone and step limit, bounds clamping, crop geometry, piecewise-linear crop expressions, 6 tests), `studio_reframe_set` / `studio_reframe_analyze` commands, `Sequence.reframe` filter branch in `studio_sequence_export.rs`, Clip finder option and audit lines in `studio.rs` and `studio_clipfinder.rs`, Studio panel and guide in `src/StudioWorkspace.tsx`, Clip finder checkbox in `src/ClipFinder.tsx`, styles in `src/style.css`. Version 0.6.0 is set in package.json, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, HomePage and README.

Live numbers on ARM64 0.6.0: 2 samples/s (120/min); analysis 1.0-1.5 s on 12.0 s clips (5.0-7.5 s per minute of source; decode-only 0.38 s). Real clip `test-source.mp4`: crop center (528,360) to (514,360), 2.5 px/s, 0 clamped frames, subject inside 24/24 samples. Moving-target clip: crop center (208,360) to (774,360), 47.2 px/s, 0 clamped frames, inside 24/24; output 1080x1920 had the full skin box in frame at 0, 6 and 11.5 s and 0.0% near-black pixels. Square 1080x1080, wide 1920x1080 unchanged and audit `off (wide stays unchanged)`. Cancel stopped a 195.3 s analysis in 544 ms. Native ARM64 tests: 125 passed, 0 failed, 49 ignored.

Known limits in 0.6.0: no face detection or face model (bundled FFmpeg has no face/saliency filter; skin-tone + motion + detail weighting stands in); Styled captions export, Assistant reels and composition preview are not wired for smart reframe; Clip finder smart reframe was not run live; x64 was built and packaged but not run; guide geometry checked in DOM, not by screenshot. Do not claim face detection or that every export path uses the moving crop. Release assets: ARM64: `XEN-Creator-Studio-0.6.0-windows-arm64.zip` (246,732,866 bytes, SHA-256 `F7A37035FFB99C75132C97C6774DA8C6D5BF9061829EE97CCF762A48291F5A9D`; exe SHA-256 `79FA7C5704BA28582A27CF36432FC61DEA70EC8238EFF9C5086B1376710061EC`), setup `XEN-Creator-Studio-0.6.0-windows-arm64-setup.exe` (198,799,025 bytes, SHA-256 `CE9C553A77F64B15F93E9F64A23232D64AF408B4D6CB5F983A0AA8BEB10ED132`), MSI `XEN-Creator-Studio-0.6.0-windows-arm64.msi` (246,899,068 bytes, SHA-256 `309933B311AC6879FFDDB311CDD9E9211163B5A2DE2ED867FBE13004CDBD3958`); x64: `XEN-Creator-Studio-0.6.0-windows-x64.zip` (295,463,912 bytes, SHA-256 `6E86BC423D9E1FDB0E6DC5A8616B46E8C93D356A81D6D52F5209D0FBA9B59B70`; exe SHA-256 `BC2421E61EE477966B88355BA9424497D15F7734497370E5A44988E160CCCCF8`), setup `XEN-Creator-Studio-0.6.0-windows-x64-setup.exe` (238,761,865 bytes, SHA-256 `A8B302C09CA74E680B1AD0C395BEA86A240BE3FF13E82A04E980809280B7D0A8`), MSI `XEN-Creator-Studio-0.6.0-windows-x64.msi` (295,281,020 bytes, SHA-256 `B51B947E62B7EB80CD68AC2AE1036AC607A03FBBDC835A901ACC1F210584677D`). Keep hashes accurate in PROJECT_STATE.md.

## Release 0.7.0 continuity

XEN Creator Studio 0.7.0 adds the Tube, stage 1: a Tube tab in the side panel (`src/Tube.tsx`, `src-tauri/src/tube.rs`) that searches and browses YouTube with the free YouTube Data API v3 and a key pasted in Settings. The key is stored under `tube-youtube-api-key` in the same DPAPI secret map as assistant AI keys (`assistant-v1/secrets.dpapi`) through `assistant::app_secret_get` / `assistant::app_secret_set`; it is returned only as a saved flag, never printed, and API error text redacts it. Tabs in order: Music, Videos, Gaming, News, Sports, Podcasts, Learning, Shorts, Movies. Most-popular tabs call `videos.list?chart=mostPopular&videoCategoryId=` with fixed ids 10, 22, 20, 25, 17, 27, 30; Podcasts and Shorts use `search.list` (`podcast` + long, `#shorts` + short) and say so in the UI because YouTube has no such chart category. Do not fake YouTube's private home feed.

Quota facts: `search.list` uses 1 call from its own 100 calls/day Search Queries bucket; all `videos.list` calls use 1 unit from the shared 10,000 units/day bucket; both reset at midnight US Pacific (DST-aware, pure Rust). A search page (12 results, region US, hl en) costs 1 search call + 1 quota unit; a category page costs 1 quota unit; Podcasts/Shorts search tabs cost 1 search call + 1 quota unit. The local ledger is `tube-v1/quota.json` and the panel shows search calls left, units left and reset time. Result grid shows thumbnail, title, channel, view count, published date and length with paging. Clicking a result plays it in YouTube's IFrame player beside the grid; UI says playback is the YouTube player and watching downloads nothing. Non-embeddable, non-public or missing-status results still show with watching disabled and download offered. "Send to download" calls `tube_send_to_download` -> `assistant::preview_tube_download`, using the normal preview, normal output folder `Downloads\XEN Assistant\downloads` and normal Assistant Job log (`Tube: download "..."`). The Paste a link box resolves via `engine::analyze` with no key, shows title/thumbnail, plays YouTube links, and sends to download. No-key panel has 3 Google Cloud steps, console and Settings buttons; never blank or fake. Errors are plain with a next step. Rights note included: downloads are only for content the user has the right to keep.

Checks for 0.7.0: `npx tsc --noEmit` passed. Native ARM64 tests: 135 passed, 0 failed, 49 ignored (10 new Tube tests). Live installed ARM64: no-key setup panel and 9 tabs; pasted link `jNQXAC9IVRw` resolved in 8,700 ms, IFrame PLAYING in 2,569 ms (1,655 ms second run), download preview in 1,283 ms, Continue 8,186 ms, output 474,396 bytes, normal Job log entry `Tube: download "Me at the zoo"`; invalid key saved hidden and produced the plain key-rejected error with 1 quota unit used, then key removal restored setup and paste path. No real YouTube Data API key was available, so successful live search/category results, their latency, live paging and real 101/150 player errors were not tested live; they are covered by unit tests and the live invalid-key API check only. x64 was built and packaged but not run. Profile restored to the 36-line audit baseline, `tube-v1` removed, test download deleted, app running normally.

Still open: a small face model for Smart reframe (none bundled, no model added); Smart reframe not yet wired into Styled captions export, Assistant reels or the composition preview; Gap D audio cleanup remains open.

Release 0.7.0 assets are recorded in PROJECT_STATE.md and the GitHub release notes; keep those byte counts and SHA-256 hashes accurate.

## Release 0.8.0 continuity — Smart reframe in every export path

XEN Creator Studio 0.8.0 makes Smart reframe one shared setting and one shared crop path. `Settings.smart_reframe` (`smart_reframe_get`/`smart_reframe_set` in `src-tauri/src/main.rs`; Studio `studio_reframe_set` writes it) is read by Studio, Styled captions, Clip finder and Assistant. All paths call `src-tauri/src/studio_reframe.rs` (`analyze_file`, `filter_for`, `audit_note`, `summary`, `clamped_range_us`) and use the same audit words (`smart reframe: ran for vertical (...)` / `off (wide stays unchanged)` / `off`). Styled captions (`studio_styledcaptions.rs`) reframe vertical/square captions on the reframed frame inside safe margins and skip wide/off; Assistant (`assistant.rs`) carries the setting through preview and both reel render paths, naming it in preview (`Smart reframe: on (subject follows, N samples at 2 per second).`); composition preview (`StudioWorkspace.tsx`) shows the crop guide and a one-line `studio-reframe-note`; Clip finder (`ClipFinder.tsx`) uses the shared controlled checkbox. Live testing also fixed the TikTok preset wire name (`tiktok` lowercase), clamped rounded full-clip ranges to the asset clock, and raised the audit detail cap from 400 to 800 characters.

Live on installed ARM64 0.8.0 (exe SHA-256 `5F55A3F55AB9DE521C89FC09729CCA36A38CBDD5DA8EE516A8F30EEADEF9EDF3`), input `moving-subject.mp4` 1280x720 13.0 s 193,566 bytes: shared analysis 26 samples, crop center (208,360) to (1038,360), 63.9 px/s, 0 frames clamped, subject inside 26/26. Styled captions vertical 1080x1920 437,422 bytes, 13.0 s, near-black 0.194% avg, caption text x 388-689 y 1433-1497 inside the 22% safe margin, wall 16,497 ms, audit full phrase; Assistant 2 reels of 6.5 s 1080x1920 121,240 + 100,570 bytes, near-black 0.0%, wall 8,966 ms, preview named 26 samples, audit `2 clip(s), 26 samples ...`; Clip finder vertical full range 1080x1920 297,605 bytes, 13.0 s, near-black 0.0%, wall 15,316 ms, audit full phrase. Wide Styled captions 1920x1080 429,028 bytes kept the old audit line; Smart off vertical 1080x1920 405,448 bytes fit-and-pad (near-black 68.171%) kept the old audit line. Composition preview note and guide verified. `npx tsc --noEmit` passed; native ARM64 tests 143 passed, 0 failed, 49 ignored (8 new). Profile restored to 40-line audit baseline, `tube-v1` present, test output deleted, app running normally.

Still open: Tube live search and category results wait on a valid YouTube Data API v3 key from Frank; Gap D audio cleanup is next; no face model was added; x64 was built and packaged but not installed or run.

Release assets for 0.8.0: ARM64 zip 246,813,839 bytes SHA-256 `8726646E69F787DBCFB291C54677F35C783EAF0727F19378E26C269C88D5B8C3`; setup 198,925,045 bytes SHA-256 `5A95641EA2167B58A78A73C2E93B73356A06256A373FD803565620E913C81CD0`; MSI 246,980,988 bytes SHA-256 `30E54EEC0640F9EAA11A379DB30C501679D7C82C5A9259ADB54B261FC581065F`. x64 zip 295,574,482 bytes SHA-256 `2C4F42B6BC4032545707E79F7336687A410323ABE2AEBE247A47DB11663FA403`; setup 238,881,460 bytes SHA-256 `38BD8B961C9136EF9090CEAA415D8967083726B48047ECA54855DBE675A5D0DF`; MSI 295,383,420 bytes SHA-256 `16307C7B3F815CC1ED000B2878B544CB6DE6DF0E11E5E5855A169A1BE5359BA8`. Keep hashes in PROJECT_STATE.md accurate.

## 0.9.0 shared action layer notes (January 1, 2027)

- All new cross-tab actions go through `src-tauri/src/studio_actions.rs`. Add the action to `action_catalog`, route it in the dispatcher, and expose a preview description. Do not add a second ad-hoc action path.
- Asset writes and project mutations must keep the preview -> confirm -> job log -> undo flow. Project mutations store a small undo record under `project-v1/undo`; Assistant job undo calls `studio_actions::undo_action` when a job has an undo token.
- Shared project state lives in `project-v1/current.json` and is read/written through `project_state_get` / `project_state_rename`; project fields are derived from live Studio state. Emit `project-state-changed` after mutations and keep `project_state_get` read-only (no event loop).
- Studio `Project.overlays` entries use `OverlayRole::Overlay` (full-frame overlay) or `TitleBackground` (full-frame over the title range). `Studio::action_*` helpers hold the session mutations; they require an open project.
- Assistant asset intents are intentionally a small closed set for 0.9.0 and run before any model call. The full Assistant director remains scheduled for 0.11.0.
- Studio's shared project panel listens to `project-state-changed` and reloads when Studio view state changes, so direct Studio edits and asset actions both show current values. Save a copy previews report 1 file; project-only action previews report 0 files.
- Version is 0.9.0 in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.lock` and `README.md`.

## 0.10.0 one layer everywhere notes (January 1, 2027)

- Shared export effects live in `Session::range_effects(trim)` (`src-tauri/src/studio.rs`). Clip finder (`studio_clipfinder.rs`, also used for highlight clips) and Styled captions (`studio_styledcaptions.rs`) must use its `logo`, `overlays` and `mix` in their `Sequence` and append the `shared effects: ...` audit phrase. Do not copy or rebuild overlay/logo/audio planning inside another export path.
- Overlay layers are `Overlay` in `studio_sequence.rs` with `OverlayPosition`, `start_ms`, `end_ms`, `enabled` and opacity. `studio_snapshot.overlays` exposes id, kind, text, asset, startMs, endMs, position, ordering, enabled, opacity. `src/OverlayWorkspace.tsx` owns add, reorder, timing/opacity edit, toggle and delete; all changes go through `studio_overlay_*` commands and are recorded in shared project state (`schema_version` 2). Do not hard-code 80% title background opacity again.
- Media Library cards use the shared action registry only (`studio_actions.rs`): `action_preview`/`action_confirm` with `libraryId` for Preview (video and audio), Add to project, kind sends, Save a copy, Show in folder and `assistant_undo_job` / `Undo last action`. Audio preview serves the original file through `xen-preview` with MIME by extension; video preview serves the prepared video. Do not add a second library action path.
- Post drafts are `ProjectPostDraft` entries in shared project state (`post_drafts_get`, `post_draft_save`) with separate title, description and tags. `post_publish` is a registry action: preview names the draft and states plainly when the platform connector is not built; confirm returns the plain error and sends no request. Never fake a publish job or undo for a platform without a connector.
- Version is 0.10.0 in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.lock`, `README.md`, `src/HomePage.tsx` and `.toolchain/mission-055/package.ps1`.


## 0.11.0 one command bar, one assistant, one action layer notes (January 1, 2027)

- The command bar is `src/CommandBar.tsx`, mounted once in the shell header in `src/main.tsx`, so Ctrl+K works in every workspace without AI. It uses `action_registry`, `command_inputs`, `command_preview`, `command_confirm` and `assistant_undo_job`. The bar must only render actions from the registry, only show engine outcomes, and keep the `Command bar Ctrl+K` hint visible. Styles live under the `/* 0.11.0 command bar */` block in `src/style.css`.
- Keep the registry at 18 actions. `ActionSpec.tags` feeds command bar filtering. `create_reels` has optional `title`, `formats`, `captions` and `output_folder`; `captions=yes` burns Studio caption cues through an ASS file written by `write_command_captions_ass` and removed after export. The summary says `with Studio captions burned in`.
- `PlanAction::Registry { action_id, inputs, captions }` and `PreparedAction::Registry { action_id, inputs }` are the single registry execution path for both front doors. `studio_actions::prepare_registry_call` / `execute_registry_call` (via `assistant.rs`) handle registry preview and dispatch; do not add a second command-bar-only path. `studio_actions::resolve_registry_target` checks Asset Library (title/id/tag) then Media Library (`Library::find_action_target` by name/label/id).
- `local_registry_plan` in `assistant.rs` runs before `local_asset_plan` and before any model call, so the offline Assistant reaches the full registry. It reads shared project state for defaults: selected Studio clip (`Studio::selected_source_path`) for `create_reels`, last output folder for `open_folder`, Post draft text for `post_publish`. When adding a new registry action or phrase, extend `local_registry_plan`, keep action ids unique, and verify the full 18-action coverage.
- Multi-step runs: `continue_impl` executes steps in order, writes a job entry per step, and saves successful runs as `JobRun` groups in `assistant-v1/runs.json`. `assistant_undo_job` on any job in a group undoes all jobs in reverse (undo tokens for Studio changes, file/folder cleanup for exports and saved copies). On failure in a multi-step run, stop immediately, roll back earlier successful steps in reverse, mark their jobs rolled back, log the failing step with `Step N of M (title) failed` and next step, and save no group. Single-step behavior stays unchanged.
- Hide no failures: a failed `command_confirm` or `assistant_continue` must return the plain error and must not claim success, output or undo. `post_publish` still sends no request and has no connector; keep that honest limit.
- Version is 0.11.0 in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.lock`, `README.md`, `src/HomePage.tsx` and `.toolchain/mission-055/package.ps1`.


## 0.12.0 outside media notes (January 1, 2027)

- Providers live in `src-tauri/src/external_media.rs` (one adapter each: Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons). Use only official APIs; Wikimedia through `commons.wikimedia.org/w/api.php` with the descriptive `XENCreatorStudio/0.12` User-Agent and a retry for `cirrussearch-too-busy-error`. Never scrape and never invent a licence: missing licence is stored as `Unknown` and shown as not free (Giphy API gives no per-GIF licence).
- Keys use `assistant::app_secret_set/get` (Windows DPAPI, `assistant-v1/secrets.dpapi`) with names `external-key-{provider}`; Openverse token is optional, Freesound needs a key (API has no anonymous search), Wikimedia needs none. Plain status/error text only; never print, log, audit or preview key values. Commands: `external_media_view`, `external_save_key`, `external_clear_key`, `external_search`, `external_download`.
- Downloaded assets are Asset Library assets with `external: true`, stored in profile `asset-library-v1/external/files/` with `index.json`; Asset fields `provider`, `author`, `licenseUrl`, `sourceUrl`, `licenseNote`, `attribution`, `providerId`, `fetchedAt` are serde-default. `asset_library_catalog/resolve_asset/asset_path/preview/asset_library_copy` merge external assets; `remove_external_asset` powers `UndoOp::RemoveExternalAsset`. The bundled manifest still has 330 items; the Outside Media category is added when external items exist.
- Keep the registry at 20 actions (0.13.0 added `tool_check`). `external_import` inputs: `provider`, `query`, optional `kind`, `role`, `page`, `resultIndex`. It goes through the same `registry_preview`/`dispatch_registry_call` and `command_preview`/`command_confirm` path; `local_registry_plan` maps provider phrases (`add a music track from Pixabay about rain`, `find a sunrise photo from Pexels as an overlay`) with no model and no key. Role actions are applied in the same job with a combined undo ticket (download removal + Studio change). `asset_show_in_folder` handles external Asset Library files; bundled assets use Save a copy first.
- Errors must stay plain and honest: provider key missing/wrong, HTTP 429 quota with Retry-After when given, Wikimedia busy, no results, and unsupported kinds (Pixabay/Pexels API has images/videos only; Giphy GIFs only; Freesound audio only). A failed confirm/continue logs the plain error and never claims success. Session request count is per provider and total in `external_media_view`.
- Freesound downloads use official preview URLs (originals need OAuth2). Giphy licence is `Unknown`; keep `Powered by GIPHY` attribution visible for Giphy results. Openverse audio results may point at Freesound previews and keep Openverse's licence/author/source fields.
- Version is 0.12.0 in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.lock`, `README.md`, `src/HomePage.tsx` and `.toolchain/mission-055/package.ps1`. Live 0.12.0 facts: 151 native tests passed / 0 failed / 49 ignored; ARM64 hashes zip `4293AFF7A95537A1A61C4A9A89D76EAA82928024D8C38839253944B53536F46C`, setup `C49E19CBBC6DCEE44D45A8ED7E4B902AFED862EE9D448FD5C823EE4F21DA2D17`, msi `E63D6E8A42B88FB33421382FC8327265BBDF7C5E03A1F27F98EF51B390CAD2B9`. x64 0.12.0 hashes: zip `D5B72E5D739705FE10AED12347147568B001BC0E5CDC4C9678BBED687B28B1FC` (296,041,987 bytes), setup `3CEB7790A8BEE61D5C99820A2C9D6166C2314ADAE539394601F3C0FF69A144FA` (239,312,546 bytes), msi `F7859E503CEC0B79151AA2ACA7076CE8ADA8B0F1C660CD4DE54B5CDF38438FE4` (295,854,460 bytes).

## 0.13.0 — local tools snapshot (January 1, 2027)

- `src-tauri/src/tooling.rs` is the single source of truth for local tools: Ollama, Piper, FFmpeg, FFprobe, Whisper and yt-dlp. Do not add a second detection path in Assistant, Tube or Studio; read the snapshot (`tooling::refresh` / cached `tools_snapshot`) instead.
- Detection must stay non-blocking and plain: missing tools return found=false, a plain status line and a next step; never refuse to start the app or fail late in an export. FFmpeg gate runs before the export job starts (`tooling::require_ffmpeg`).
- Custom tool paths live in the assistant DPAPI secret map as `tool-path-{id}` (same store as keys). Audit lines name only the tool, never the path string. A saved wrong path must say so in one plain line and must not break other tools; Clear path returns to bundled/PATH detection.
- Keep the registry at **20 actions**. `tool_check` (`Check local tools`, group System, optional input `tool`) has preview and confirm with no destructive effect (0 files, undoable=false) and is reachable from Ctrl+K and offline Assistant phrases such as `what tools do I have` / `is ffmpeg ready`. Its answer is built from the snapshot only (`tooling::answer`).
- `engine::Tools` stores explicit `ffmpeg`, `ffprobe`, `ytdlp`, `deno` paths from `tooling::resolve_engine_tool`; use `tools.ffmpeg_path()` / `ffprobe_path()` / `ytdlp_path()` instead of `tools.root.join(...)`. Never reintroduce all-or-nothing folder detection.
- Bundled tiny.en is still the transcription default. Transcript results carry `engine` and `enginePath`; local whisper-cli (with a ggml model beside it) is the fallback when the bundled pack is missing, fails, or finds no speech, and must be named. Do not claim Piper speech works; Piper is not wired and the status must say so.
- Running local Ollama is used for Assistant wording (including the builtin fallback when Ollama is running) and caption cleanup (`caption_cleanup` / Tools/Transcription UI), and the result must name the model. Without Ollama keep the old no-model paths unchanged. Do not break 0.12.0 provider paths or DPAPI key storage.
- Tube shows yt-dlp availability/version/path; URL link downloading is still not built in 0.13.0.
- Version is 0.13.0 in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.lock`, `README.md`, `src/HomePage.tsx` and `.toolchain/mission-055/package.ps1`. Live 0.13.0 facts: 157 native tests passed / 0 failed / 49 ignored; ARM64 hashes zip `61A289DCACB2AC62293FF456CD8E084D12E7A0A890CAE29C30AAD745227B6093`, setup `BFD47BE4BD71B56FC8D888D13F807BC99F136F64FF85B4E16A16BF043836B840`, msi `5045AFDBB0C55026BEE9331DB9584744D4066F11505B17ABE02F3C9B0BCAAD11`; x64 hashes zip `520917FA4ED41C99C1CCE798607245C16380484D72893FE0B43E7FC4703D8BBB`, setup `406320C371A3B99E11EBAF1E4AC5CDDA129D2B6057A25A8329731AAE2F17CB47`, msi `D15495A6E280FDB918539E9349FCEFB127233BD715E735E33B4D955C8DE5EEFF`.
