# XEN Mission 026E release qualification

## A. Executive summary

A lost first click in Production templates reproduced on frozen 0.1.32. A narrow frontend correction preserves the pending user request while the initial Projects catalog read finishes. The 0.1.19 installation remains protected. Local activation is **BLOCKED** by the independent installer upgrade and rollback gate. No activation authorization has been requested or inferred.

## B. Archive and continuity

The [original directive](../missions/MISSION_026E.md) was archived byte for byte. Its SHA-256 is 0D3A27D4F22F531F99BF1EEDF4AC61BBF746C91C1829C4F3D582C5106D49BF1E. Branch codex/xen-mission-026e preserves the incoming worktree, including the 151 pre-existing status entries captured at intake. Stable requirements, defect identifiers and the owner-supplied 4+15 wording gap carry forward. [Intake](../../.toolchain/mission-026e/intake.json) · [Master requirements](XEN_MASTER_PRODUCT_REQUIREMENTS.md)

## C. Installed and frozen integrity

**VERIFIED at intake.** Installed 0.1.19 executable SHA-256 07CF1AA3533E0B2C3C686A252CAAE6B5D1C667FD1FDCFA3C24675A17123A5FAC. Live settings SHA-256 5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99. The 113 historical manifest entries matched at intake. Closeout verified 124 hashes across 12 freezes, including all 11 new entries. The historical 0.1.19 rollback installer and unpackaged executable independently matched their manifest during backup. [Closeout integrity](../../.toolchain/mission-026e/closeout-integrity.json) [Intake integrity](../../.toolchain/mission-026e/intake-integrity.json) · [Historical package manifest](../../.toolchain/mission-021b/candidate/0.1.19/hashes.json)

## D. First-click defect and cause

**VERIFIED on exact 0.1.32.** WebView replay held the result of the real catalog read while issuing a mouse click. The tab selected, but the generic pending-action guard returned before either template read. The list remained empty after the catalog response was released. Clicking a second time loaded the templates. A copied-profile replay independently reproduced an empty list without the controlled hold. The previous production template setting changes and rendering path are unrelated to this scheduling issue. [Controlled receipt](../../.toolchain/mission-026e/desktop-20261127-041456/desktop.json) · [Screenshot](../../.toolchain/mission-026e/desktop-20261127-041456/lost-click-mouse.png) · [Copied-profile observation](../../.toolchain/mission-026e/desktop-20261127-041946/desktop.json)

## E. First-click acceptance

The corrected frontend retains the requested load while the existing Projects action owns the slot. An effect starts that load when the slot is released and the tab is visible. A status message describes the pending read, and template import, duplicate and export stay disabled during loading. There is no timer-based production delay. **VERIFIED** on the exact frozen 0.1.33 executable. The fresh and reused profile replays held the actual catalog response across mouse and keyboard input. All four first clicks showed loading, then populated all six templates after the hold was released. Click-to-list observations were 152 and 31 ms for the fresh sample and 167 and 47 ms for the reused sample. Each replay instantiated Quick Short, returned to Projects and instantiated Rapid Short. The first harness attempts had an invalid instantiation selector. The same frozen executable passed after the selector was corrected. [Fresh profile](../../.toolchain/mission-026e/desktop-20261127-042737/desktop.json) · [Reused profile](../../.toolchain/mission-026e/desktop-20261127-042822/desktop.json) · [Instantiation screenshot](../../.toolchain/mission-026e/desktop-20261127-042822/instantiated-template.png)

## F. Cross-workspace contention

The Studio operation slot covers sequence render, selected preview, voice generation, production recognition and package operations. Independent Download has its own serial job scheduler. Library automatic analysis checks that the shared foreground worker count is zero before starting. Settings and read-only project and artifact views do not require Studio's heavy-work slot. **VERIFIED for the observed contention paths.** On exact 0.1.33, a queued MDN sample began while 12 repeated clips were rendering. The renderer remained in progress after a workspace round trip. Both operations published successfully and the public sample entered only the disposable Download history. Preview, narration, recognition and portable package requests returned the expected Studio busy result during export. Automatic Library analysis deferred with zero items processed. The native multi-file picker imported both synthetic videos. Settings, Guardian and Projects/Artifacts remained reachable, and queued Download cancellation passed. The opt-in loopback engine harness independently exercised recovery boundaries with generated media. Interactive active-close, hardware-level pressure and long-term schedulability remain separate scopes. [Exact contention replay](../../.toolchain/mission-026e/desktop-20261127-043108/desktop.json) · [Workspace screenshot](../../.toolchain/mission-026e/desktop-20261127-043108/resource-qualification.png) · [MDN public sample](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video)

## G. Render preservation

No rendering, worker argument, package, transform, clip identity or publishing code changed in the correction. The 0.1.32 evidence established exact 120-second 12- and 20-clip repeated-source renders, mixed/retrimmed sources, narration/captions, project reopen and audiovisual transfer. Exact 0.1.33 rendered 12 references while Download ran. Independent decoding verified 120.000 seconds at 1920×1080 and 30 fps, with 3,600 video frames and 5,760,000 mono PCM samples at 48 kHz. The concurrent disposable download decoded 150 frames at 960×540 over 5.005 seconds. A second exact render canceled at 1% with no destination publication, all 12 clips retained and a canceled Guardian media outcome. [Media verification](../../.toolchain/mission-026e/contention-media-verification.json) · [Active cancellation](../../.toolchain/mission-026e/desktop-20261127-043442/desktop.json) · [Cancellation screenshot](../../.toolchain/mission-026e/desktop-20261127-043442/native-picker-render-canceled.png) [Inherited render evidence](XEN_MISSION_026D_REPORT.md#k-production-benchmark-ledger)

## H. Resource Intelligence

Keep independent decoder readers, one staged snapshot per exact authorized path, storage guards and the bounded queue. The controlled graph experiment observed 118,673,408 bytes of process private commit for the independent-input graph. Full production peaked at about 432 and 539 MiB of Windows Job Object memory. No system or GPU telemetry is inferred from these counters. [Prior resource receipts](XEN_MISSION_026D_REPORT.md#m-performance-comparison)

## I. Guardian and watchdogs

Existing Job Object containment, AppContainer, bounded diagnostics, operation deadlines, resource classification, interrupted publication recovery and no-overwrite output still apply. All 53 enabled ARM64 regressions passed. The native Download integration harness passed five test groups with generated media over its loopback test lane. The first isolated Download test invocation lacked its fixture server. Running the standard harness corrected the setup. An additional permanent service was unnecessary. [Native regressions](../../.toolchain/mission-026e/native-regressions.log) · [Download integration](../../.toolchain/mission-026e/download-integration-qualified.log) Release Guardian records exact manifests, private verified backup, installer identity, whether the session can isolate registration, and rollback prerequisites. [Policy](GUARDIAN_POLICY.md) · [Recovery worker](../../.toolchain/mission-026e/recovery-worker.log) · [Project write recovery](../../.toolchain/mission-026e/recovery-project.log)

## J. Startup performance

Previous 350/627 and 181/36 ms measurements referred to window detection. The 026D ordinary and instrumented desktop samples distinguished creation of the main window, DOM readiness, and test-observed shell readiness. The timing defect was reproduced by holding a workspace data response after the shell was interactive. 0.1.33 ordinary window detection was 422 ms in the fresh template replay and 693 ms after profile reuse. Instrumented shell detection was 13,289 ms and 2,402 ms, respectively. The latter metric includes debugger connection delay and workload variability. First contentful paint was unavailable from the measured WebView. Historical variance remains a performance follow-up. [026D startup scope](XEN_MISSION_026D_REPORT.md#t-startup-performance)

## K. Existing cloud research

**VERIFIED as consolidated research.** The 026D official-source matrix covers Oracle, Kaggle, Google Colab, Hugging Face, GitHub Actions, Google Cloud, Azure, AWS, Cloudflare, Supabase, and Vercel. It distinguishes ongoing free allowances, qualified account requirements, temporary credits, ephemeral sessions, limited CI, and control-plane services. Eligibility, account access, payment verification and legal permission remain provider-specific. [Research matrix and primary sources](XEN_MISSION_026D_ARCHITECTURE.md#compute-fabric-research)

## L. Provider suitability and actual setup

OCI Ampere A1 is a possible capacity-dependent ARM Linux CPU lab. Kaggle is a bounded interactive research lane. Colab Free restricts distributed worker use. GitHub Actions is CI, and Cloudflare, Supabase and Vercel are possible future coordination or application services. AWS, Azure and Google Cloud free credits are time-limited or have service-specific restrictions. No existing account, provisioned endpoint, credential, synthetic cloud execution, or tested account-level spending control was evidenced. Local execution is sufficient for the tested render path. [Research matrix](XEN_MISSION_026D_ARCHITECTURE.md#compute-fabric-research)

## M. Compute Fabric and cost

Local Windows ARM64 remains the default. Preserve owner-approved CPU/GPU devices and remote workers, trusted worker identity, explicit data classes, scoped credentials, hard spending and storage bounds, quotas, cancellation, expiry, cleanup and independently validated outputs. Surface Pro X, RTX 3080 desktop, Alienware and MacBook are future routing cases subject to separate availability and permission. No cloud setup or private upload occurred. [Compute Fabric](XEN_MISSION_026D_ARCHITECTURE.md#compute-fabric-handoff)

## N. Native pickers and Save As safety

026D exact receipts verify video and cancellation, audio, logo, Save As, package import/export, MP4, native template exchange and source relink. The earlier Desktop fixture arose when a harness wrote a Win32 edit control without committing the application's effective filename. The app took the native default. The harness switched to character input and verified the native filename before confirmation. The synthetic Desktop output was identity-verified and relocated. On exact 0.1.33, native Save As cancellation left the project catalog and disposable destination unchanged. Selecting a synthetic existing file displayed the Windows replacement confirmation, and independent inspection verified the existing bytes. The first dismissal probe could not invoke the confirmation button. The retry dismissed the native prompt and the sentinel again matched byte for byte. The automated check for restored Save As readiness timed out on that retry, leaving that UI transition partially verified. [Exact Save As evidence](../../.toolchain/mission-026e/save-as-safety.json) · [Dismissal replay](../../.toolchain/mission-026e/desktop-20261127-044002/desktop.json) [026D picker evidence](XEN_MISSION_026D_REPORT.md#u-native-picker-qualification)

## O. Existing installation inventory

The quiesced live per-user XEN Creator Studio application consists of nine installed files, including exact executable, uninstaller, tools and licenses. The registered version is 0.1.19. The normal Desktop and Start menu links both match the active executable. The profile contains settings with 11 download history rows, WebView2 data, the prior protected rollback folder and Studio cache/worker directories. The live profile had no Media Library catalog at intake. The backup contains the exact registered uninstall metadata and both shortcuts. [Private inventory receipt](../../.toolchain/mission-026e/backup-receipt.json)

## P. Compatibility analysis

The same product identifier and settings entry format permit loading 0.1.19's configured folder, history and queue in a candidate process. Existing project schemas retain native reauthorization and legacy readers. The live backup contains no newer Library, custom-template or artifact database to exercise forward migrations. Synthetic 026C/D cases cover these feature data types and prior schemas within their specific fixtures. Keep a complete pre-upgrade copy because old binaries can reject or misinterpret newer schema data. Optional local packs remain external recoverable dependencies where installed.

## Q. Backup creation and verification

**VERIFIED.** A private, ACL-protected, cold snapshot captured 299 app-data files, nine installation files, both shortcuts, the registration export and exact 0.1.19 rollback installer. The file inventory hashes matched source, copy and disposable restore. All 18 SQLite files in the restore passed quick_check. A restored 0.1.19 executable loaded all 11 real history rows in a disposable profile. External original media and project documents remain separate dependencies. The exact recorded WebView metrics exceptions are recreatable. [Backup receipt](../../.toolchain/mission-026e/backup-receipt.json) · [Restored executable](../../.toolchain/mission-026e/desktop-20261127-041911/desktop.json)

## R. Exact installer

**PARTIALLY VERIFIED.** Package identity, Authenticode status and exact AppContainer-feature binary are verified through the freeze and receipts. The generated NSIS script reads and writes the product's existing current-user uninstall key and manages the same shortcut namespace. The installed 0.1.19 owns that registration. An alternate destination does not isolate it. Windows Sandbox and Hyper-V are unavailable in the observed session, and no independent Windows ARM64 standard account or machine was authorized. Installer execution, registration, shortcut creation and uninstall remain **BLOCKED** in this session. [Generated installer evidence](../../.toolchain/mission-026e/installer-static.json)

## S. Upgrade and migration

The copied-data desktop replay separately exercises exact installed 0.1.19 data and the corrected development executable. It verifies folder, all history fields, queue, template availability and clean Library state. It does not represent NSIS installation, migration of absent owner databases, or installer-registered state. **VERIFIED for the copied owner data that exists.** The frozen 0.1.33 executable preserved all 11 history entries, the configured folder and the empty queue at first startup and restart. Six built-in templates and an empty Library were verified in the copied profile. [First launch](../../.toolchain/mission-026e/desktop-20261127-042555/desktop.json) · [Restart](../../.toolchain/mission-026e/desktop-20261127-042629/desktop.json)

## T. Rollback and interruption

**PARTIALLY VERIFIED.** 0.1.19 executable, installed tools, shortcuts, settings, history and SQLite backup are verified at rest. The restored executable launched using backup data in a separate app profile. Controlled worker and project interruption tests exercised XEN's application-level recovery. Installer interruption and registration rollback still need the independent lane. With NSIS downgrades disabled, first rehearse preserving newer artifacts, uninstalling the newer registration while retaining its data, and restoring the known 0.1.19 installer with its matching pre-upgrade data and shortcuts. Avoid opening older XEN directly against the newer data.

## U. Local activation readiness

**BLOCKED.** Exact installer upgrade, uninstall and rollback on an independent target are local activation gates because local owner data and the active per-user registration would otherwise be the first live test. Keep installed 0.1.19 protected. Signing, production updater, commercial licensing, and separate hardware qualification also gate broader distribution. Historical startup attribution is an independent follow-up. [Release gates](RELEASE_BLOCKERS.md)

## V. Conditional activation and owner checklist

Once an independent Windows ARM64 test target is made available, verify both setup hashes, run 0.1.19 and restore a representative disposable profile, then rehearse the selected setup, startup, restoration, logical data compatibility, shortcut and uninstall/rollback behavior. Compare source and backup data before and after. Preserve post-upgrade data separately before any rollback. If those release gates pass, present the exact installer hash and backup date and obtain explicit owner approval before replacing the installed application. After approval check standard shortcut launch, application architecture and binary, settings and history, Studio, Library, Projects, keyboard focus and Guardian. **Activation authorization absent.**

## W. Playback and accessibility

Automated keyboard, pointer, accessible controls and normal window close are scoped to the corresponding receipts. Physical keyboard and touch, human-audible Qualcomm Aqstic playback, audiovisual synchronization and operation-specific Narrator output require independent human/device evidence. The previous Windows Security prompt remains unattributed. [Human guide](HUMAN_VERIFICATION_GUIDE.md) · [Playback evidence](XEN_PLAYBACK_INVESTIGATION.md)

## X. Security, signing and distribution

Maintain normal firewall settings, AppContainer, native picker grants, typed capabilities, no credentials in diagnostics, verified output and source preservation. Renderer and installer security scope remain separate. The unsigned NSIS package and unconfigured public update service are unsuitable for public distribution. Commercial voice, model and visual asset review remain separate requirements.

## Y. Selected candidate and recovery artifacts

The reproduced race justified the 0.1.33 freeze. The app PE machine is ARM64. The NSIS wrapper machine is 0x014C and Authenticode reported NotSigned. Executable SHA-256 3D64AA0A82BB5E730A35B791C22CABBED3BB405FBE2C57BDC851CF81249AF38D. Setup SHA-256 8712FAA38E93BD64357B92578DD665B52F177E81AEC939D2441E0044416EA37C. Rollback uses the verified 0.1.19 recovery package and matching pre-upgrade backup. [Candidate manifest](../../.toolchain/mission-026e/candidate/0.1.33/integrity.json) · [Static package receipt](../../.toolchain/mission-026e/candidate-static.json) · [Backup receipt](../../.toolchain/mission-026e/backup-receipt.json)

## Z. Remaining gates and Mission 027 handoff

Track the installer gate under XEN-REL-003/004, physical scope under XEN-A11Y-001/002/003, playback under XEN-PLAY-001 and security prompt attribution under XEN-LIB-004. Maintain commercial, public updater and 4+15 source requirements. Identity planning retains offline functionality, explicit local project association without automatic upload, secure sessions and storage, optional connected services and server-side authorization. Supabase is under research. The sole designated initial administrator requires verified one-time provisioning to an immutable authenticated identity, MFA, reauthentication, RBAC, audit and recoverability. Email alone conveys no privileges. [Identity architecture](XEN_IDENTITY_ADMIN_ARCHITECTURE.md) · [026D handoff](XEN_MISSION_026D_ARCHITECTURE.md#mission-027-handoff)

### Supplemental asset and model continuity evidence

The reissued brief matched the archived 026E mission byte for byte. The 50 retained WebP references and both owner archives match the Asset Registry, and all 11 files in the 0.1.33 freeze match their manifest. The generated installer configuration carries the pinned tools and their licenses. The artwork and optional model packs remain outside the installer. [Continuity receipt](../../.toolchain/mission-026e/resumed-continuity.json) · [Visual audit and registry](XEN_MISSION_026C_ASSET_AUDIT.md)

The exact 0.1.33 app reported both optional packs absent in a clean profile and returned 20 local capability descriptors. Use the existing Studio pack controls to select a verified local Piper or Whisper pack when needed. Earlier voice and recognition qualification documents the pinned files, native worker tests and pending redistribution review. This replay verified missing-pack reporting and read-only capability discovery. It did not run synthesis or recognition. [Exact replay](../../.toolchain/mission-026e/desktop-20261127-074958/desktop.json) · [Voice qualification](XEN_MISSION_024B_REPORT.md) · [Recognition qualification](XEN_MISSION_025_REPORT.md)

The stored rollback manifest still matches its recorded hash. The current session still uses the live 0.1.19 installer registration and exposes neither Windows Sandbox nor Hyper-V management. The existing independent installer gate remains open.
