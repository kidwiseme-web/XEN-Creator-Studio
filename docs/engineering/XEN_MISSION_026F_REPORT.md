# Mission 026F A–Z qualification report

## A. Executive summary

**Decision C and Decision D.** Independent exact-installer qualification is deferred because this host has no available authorized isolated Windows ARM64 installation environment. Exact 0.1.33 is qualified for controlled portable use under its launcher and dedicated profile. Installed 0.1.19 remains the active installed release. Engineering is ready to proceed to Mission 027 under separate direction. Local activation remains blocked.

## B. Requirements continuity

Archived the complete directive before implementation on codex/xen-mission-026f. Archive SHA-256 DA2EA8B64B91D1FA16FC5957BF89F90CD6C2F8AC7AA9EF3C96CE63A5B2E5C336. Captured the incoming worktree without changing owner edits. Retained stable requirements, existing defect IDs, the owner-supplied artwork and creative research, and the unresolved authoritative 4+15 wording. [Mission](../missions/MISSION_026F.md) · [Master requirements](XEN_MASTER_PRODUCT_REQUIREMENTS.md) · [Intake receipt](../../.toolchain/mission-026f/intake.json)

## C. Mission 026E reconciliation

The tracked 0.1.32 Production templates first-click loss reproduced when the Projects catalog request held the shared action slot. 0.1.33 preserves the pending template request and displays loading. Fresh and reused mouse and keyboard activation and template instantiation passed. The exact candidate rendered concurrently with a Download operation, deferred automatic Library work and refused competing Studio work. Native media and export pickers passed. Save As cancellation and existing-file integrity passed, while readiness after dismissing the overwrite prompt remains partially verified. Copied-data migration and restart retained 11 owner history rows. The 0.1.19 backup was actually restored into disposable data and its executable launched. Exact registered NSIS upgrade/rollback remains deferred. Startup samples measure window detection and instrumented readiness separately. Cloud research exists without an integrated provider. [026E report](XEN_MISSION_026E_REPORT.md) · [Reconciled receipts](../../.toolchain/mission-026f/reconciled-evidence.json)

## D. Installed and candidate integrity

**VERIFIED.** At intake, all 124 frozen manifest rows matched, as did the separately recorded historical 0.1.19 rollback artifacts and the private rollback manifest. The installed executable hash is 07CF1AA3533E0B2C3C686A252CAAE6B5D1C667FD1FDCFA3C24675A17123A5FAC. Live settings hash is 5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99. The installed files, registration and Desktop shortcut matched before and after the ordinary portable replay. [Intake integrity](../../.toolchain/mission-026f/intake-integrity.json) · [Ordinary launch receipt](../../.toolchain/mission-026f/portable-ordinary.json)

## E. Surface Pro X inventory

**VERIFIED from read-only Windows inventory.** Windows 11 Home 25H2, build 26200, runs ARM64 on a Microsoft SQ1 with eight logical processors. Nominal 8 GB RAM produced 7.53 GiB reported physical memory and 0.90 GiB available at the sample. Commit was 22.17 GiB of 30.54 GiB. Local storage had about 116.45 GiB available. WMI showed an active hypervisor and VirtualMachinePlatform enabled. Its firmware virtualization and SLAT properties were false. These WMI flags do not establish physical incompatibility when a hypervisor is already active. Hyper-V management, Sandbox and the searched third-party VM commands were unavailable. The inventory used the unelevated token. [Environment receipt](../../.toolchain/mission-026f/environment.json)

## F. Windows ARM64 virtualization

Microsoft documents Windows-on-Arm guests on supported ARM64 Hyper-V configurations and provides official ARM64 ISO guidance. Host edition, supported firmware, ARM64 guest image, licensing, storage, memory and WebView2 need independent checks. x64 application emulation and Windows containers do not establish a native ARM64 Windows desktop guest. [Windows on Arm VM FAQ](https://learn.microsoft.com/en-us/windows/arm/faq) · [ARM64 ISO guidance](https://learn.microsoft.com/en-us/windows/arm/iso) · [Windows 11 requirements](https://learn.microsoft.com/en-us/windows/whats-new/windows-11-requirements) · [WebView2 deployment](https://learn.microsoft.com/microsoft-edge/webview2/concepts/distribution)

## G. Windows Sandbox

**UNSUPPORTED on the installed Home edition.** Microsoft supports ARM64 Sandbox from Windows 11 22H2 on eligible editions. A supported Sandbox can isolate registry and app data and may support upgrade and rollback within one session if the required WebView2 runtime is available. Closing Sandbox discards state, which limits multi-session persistence tests. No feature change, download, license acquisition or test execution occurred. [Sandbox prerequisites](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-install) · [Supported editions and lifecycle](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-sandbox/windows-sandbox-overview)

## H. Hyper-V

**UNSUPPORTED on Home for the full Hyper-V role.** Microsoft lists Windows 11 Pro or Enterprise for Hyper-V. The running hypervisor and VirtualMachinePlatform are not evidence of an available desktop guest management environment. A Windows 11 guest has a 4 GB RAM and 64 GB storage minimum. The measured host memory headroom also makes a same-machine guest impractical for a bounded test at the sample. A future eligible machine requires licensed official ARM64 media, correctly sized resources, and a standard-user desktop with WebView2. [Hyper-V requirements](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/get-started/install-hyper-v) · [Guest preparation](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/get-started/create-a-virtual-machine-in-hyper-v)

## I. Separate standard account

**TECHNICALLY POSSIBLE and unqualified.** Windows maps each signed-in user's profile hive to HKCU, and the current-user installer takes the per-user LocalAppData and shortcut paths. An owner-approved existing local standard account with a different SID and real desktop sign-in can isolate these paths for this particular installer. Before using it, verify the disposable account's registry and both shortcut targets, the actual profile root, preinstalled WebView2 and no shared registration or redirected folders. Use synthetic data and a normal standard-user token. If no separate existing account is available, account creation requires separate authorization. [Windows user profiles](https://learn.microsoft.com/en-us/windows/win32/shell/about-user-profiles) · [Windows account management](https://support.microsoft.com/en-us/windows/security/identity-signin/manage-user-accounts-in-windows)

## J. Exact installer registration

The generated NSIS configuration sets currentUser and RequestExecutionLevel user, with a default installation in the current user's LocalAppData. It reads and writes the product uninstall registration under HKCU and manages product-named Desktop and Start menu shortcuts, with app data under the shared bundle ID local.xen.media-downloader. Selecting a different install path in this same account leaves the registration and shortcut collision in place. The known rollback procedure accounts for the downgrade restriction. No frozen installer was changed or executed. [NSIS evidence](../../.toolchain/mission-026e/installer-static.json)

## K. Remote Windows ARM64

GitHub provides ephemeral Windows ARM64 workflow runners. Those can support CI, including a future bounded synthetic automated installation probe, subject to repository access, workflow policies and allowance. No authorized private runner, persistent interactive ARM64 desktop or independent operator acceptance lane was evident. Azure documents Windows on Arm desktop VM setup and relevant licensing. No authorized Azure subscription, verified hard-zero spend or available provisioned VM was supplied. Neither is qualified for the full desktop, standard-account, installer and rollback scope here. [GitHub Windows ARM64 runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) · [Runner limits](https://docs.github.com/en/actions/reference/limits) · [Azure Windows on Arm VM](https://learn.microsoft.com/en-us/windows/arm/create-arm-vm)

## L. Cloud and zero-cost continuity

The 026D/026E research covers Oracle, Kaggle, Colab, Hugging Face, GitHub, Azure, Google Cloud, AWS, Cloudflare, Supabase and Vercel. Oracle's researched free ARM Linux VM and the notebook services provide different operating environments. Temporary credit, free CI and catalog promises do not establish a no-cost persistent Windows ARM64 desktop. Preserve potential services for future local-first Compute Fabric work. No account, billing, provisioning or owner-data transfer occurred. [Existing provider research](XEN_MISSION_026D_ARCHITECTURE.md#compute-fabric-research)

## M. Isolation feasibility matrix

| Option | Status | Scope and requirement |
| --- | --- | --- |
| Same-account alternate destination | UNSUITABLE | Same product registration, shortcut names and account profile. |
| Windows Sandbox | UNSUPPORTED here | Requires an eligible Windows edition. ARM64 disposable desktop may qualify with runtime and full in-session test; closing discards state. |
| Local Hyper-V guest | UNSUPPORTED here, RESOURCE CONSTRAINED | Eligible host edition, licensed official ARM64 guest, administration, disk and sufficient independent host RAM required. |
| Separate Windows standard account | TECHNICALLY POSSIBLE | Separate SID, HKCU, known folders and desktop; actual boundaries and activation rollback require direct qualification. |
| Authorized separate ARM64 machine | BLOCKED by availability | A licensed clean account, WebView2 and verified disposable profile are prerequisites. |
| GitHub Actions Windows ARM64 | CI ONLY IN THIS SCOPE | Ephemeral workflow VM can add automation evidence; account, publication, allowance and workflow authorizations remain separate. |
| Azure Windows on Arm | COST AND AUTHORIZATION UNVERIFIED | Native desktop possible with eligible subscription, image, license, quota and verified budget; no existing target. |
| Research ARM Linux and notebooks | UNSUITABLE for NSIS | Retain separate Compute Fabric roles. |
| 0.1.33 portable launcher | VERIFIED for controlled use | Dedicated local data and exact executable. Installer registration tests remain deferred. |

## N. Conditional installer test

**DEFERRED.** When an authorized independent ARM64 Windows desktop exists, verify the retained 0.1.19 and 0.1.33 setup hashes. In the isolated standard-account session, record its SID, HKCU registration, shortcuts and known folders, then install 0.1.19 with synthetic settings and history. Upgrade to 0.1.33, verify binary, tools, data, native functionality, shortcuts and restart. Preserve post-upgrade data separately, exercise uninstall and restore the 0.1.19 installer with its matching pre-upgrade profile. Verify restored state independently. [Existing rollback and activation plan](XEN_MISSION_026E_REPORT.md#t-rollback-and-interruption)

## O. Portable execution readiness

**VERIFIED on this host.** The untouched unsigned ARM64 0.1.33 portable executable opened directly through the launcher with its adjacent tools and the installed AppContainer feature. The no-debugger first launch and restart closed normally. The final launcher was rerun after adding full directory inventory and local drive validation. The sample launch-to-window timings were 6.88 s, 5.61 s and 5.83 s, including launcher checks. These times do not measure complete interactive readiness. [Ordinary replay](../../.toolchain/mission-026f/portable-ordinary.json) · [Final launcher replay](../../.toolchain/mission-026f/final-launch.json)

## P. Portable data isolation

**VERIFIED for the tested paths.** The launcher redirects per-process home, app-data, temp and WebView2 paths. A child calls the native Windows Known Folder API and checks LocalAppData, Roaming AppData and Downloads before launching XEN. Real startup wrote worker state and recovered a synthetic queue entry in its portable settings file. That entry and file hash persisted across restart. Running WebView2 processes used the dedicated data directory. Exact 026E isolated functional replays independently show actual Library, project/artifact catalog and package data paths, plus a verified Download inside the disposable profile. These are application data boundaries within the same Windows account. The native picker grants explicitly selected media and destinations. [Ordinary replay](../../.toolchain/mission-026f/portable-ordinary.json) · [Reconciled actual catalog paths](../../.toolchain/mission-026f/reconciled-evidence.json)

## Q. Portable launcher

Use the project-hosted, version-pinned launcher. A fresh qualification profile and the persistent owner workspace are separate choices. The owner procedure uses PowerShell 7 and the regular executable, with no debug server flags, administrator requirement or installer execution. Leave the installed shortcut in place. [Portable instructions](XEN_MISSION_026F_PORTABLE.md) · [Launcher](../../scripts/launch-portable-0.1.33.ps1)

## R. Optional models

**VERIFIED for availability reporting.** Clean exact 0.1.33 reported both packs absent and exposed the local capability registry. The retained voice and recognition manifests were hashed in 026E. Prior tests verified fixture-specific behavior with pinned Piper/Sherpa and Whisper packs. Use the existing pack selection controls with verified local files. Each profile owns its configuration and caches. Keep writable state separate. The portable package includes media tools and licenses, with no optional model binaries. [Exact clean profile](../../.toolchain/mission-026e/desktop-20261127-074958/desktop.json) · [Voice evidence](XEN_MISSION_024B_REPORT.md) · [Recognition evidence](XEN_MISSION_025_REPORT.md)

## S. Portable functional qualification

The ordinary launcher proved startup, restart, queue recovery and normal shutdown. Separate exact-binary QA receipts establish Download, Library, Studio, Projects, built-in and custom templates, Artifacts, Settings, Guardian, media selection, timeline duplication, project save/reopen, portable package, representative rendering, cancellation and persistence. 026E exact contention exported 120 seconds and independently decoded 3,600 frames and 5,760,000 mono samples. Actual 0.1.32 and 0.1.33 evidence is attributed separately in the earlier reports. In a separate 026F exact-app replay, native pickers imported a custom template, reopened a saved project, reauthorized video, audio and logo, and saved a new project copy. Independent decoding confirmed 600 frames and 960,000 samples with PCM matching 026D. [Native project replay](../../.toolchain/mission-026f/desktop-20261127-081035/desktop.json) · [Reopened-project screenshot](../../.toolchain/mission-026f/desktop-20261127-081035/native-picker-reopened-render.png) · [Media verification](../../.toolchain/mission-026f/project-media.json) The separate 026F desktop QA replay passed focused navigation through all seven workspaces, Help, AppContainer status, and fresh isolated Library, Projects and Templates. [Workspace replay](../../.toolchain/mission-026f/desktop-20261127-080754/desktop.json) · [Help screenshot](../../.toolchain/mission-026f/desktop-20261127-080754/help.png) [Qualification receipts](../../.toolchain/mission-026f/reconciled-evidence.json) · [Contention screenshot](../../.toolchain/mission-026e/desktop-20261127-043108/resource-qualification.png) · [Template screenshot](../../.toolchain/mission-026e/desktop-20261127-042822/instantiated-template.png)

## T. Cross-instance resource safety

**VERIFIED for duplicate-launch refusal and existing process scope.** The launcher holds a Windows session mutex, refuses known open XEN processes and uses the built-in identifier-based singleton as a second boundary. The installer and portable copy share the identifier. Process-local scheduling is not global across Windows sessions. Keep installed XEN closed throughout portable work and avoid concurrent heavy jobs across accounts. Distinct downloads, broker directories and recovery data reduce collisions. Choose separate external output paths intentionally. Concurrent heavy production across sessions was outside the bounded test.

## U. Guardian and watchdogs

**VERIFIED within measured scopes.** The same installed-feature program initializes the worker directory inside the portable profile. Existing deadline, cancellation, process containment, bounded filter queue, staging-capacity checks, no-overwrite publication, interrupted save and restart controls remain active. The portable launcher verified exact bytes and the actual no-debugger queue recovery persisted. 026E exact cancellation stopped the 12-clip render at 1% without publication. Its scoped native suites verified worker interruption, durable project writes and Download recovery. No separate monitoring service was introduced. [Guardian policy](GUARDIAN_POLICY.md) · [Exact active cancellation](../../.toolchain/mission-026e/desktop-20261127-043442/desktop.json) · [Native recovery evidence](../../.toolchain/mission-026f/reconciled-evidence.json)

## V. Security and privacy

No debugger arguments or TCP listeners were observed for the ordinary app or its matching WebView2 processes in the two startup samples. The launcher checks the full portable file inventory and pinned checksums, requires an ordinary local profile and preserves normal native grants. The installed registration and shortcut were rechecked. User-approved downloads or explicit external destinations retain their ordinary behavior. No Windows security configuration, release signing, cloud credential, owner media upload or live profile migration was involved.

## W. Historical release gates

Keep XEN-REL-003/004 for exact independent installer upgrade and rollback, XEN-LIB-004 for the historical Windows Security prompt, XEN-PLAY-001 for human audio and synchronization, and the physical accessibility gates for real Narrator, keyboard and touch. Preserve Save As post-dismissal readiness follow-up and fresh-profile startup attribution. Authenticode, commercial rights, public update service and public distribution remain separately gated. [Release blockers](RELEASE_BLOCKERS.md) · [Playback investigation](XEN_PLAYBACK_INVESTIGATION.md) · [Human verification](HUMAN_VERIFICATION_GUIDE.md)

## X. Final candidate and recovery

Retain unsigned 0.1.33. Executable SHA-256 3D64AA0A82BB5E730A35B791C22CABBED3BB405FBE2C57BDC851CF81249AF38D. Setup SHA-256 8712FAA38E93BD64357B92578DD665B52F177E81AEC939D2441E0044416EA37C. Historical 0.1.19 setup SHA-256 AE3A7A09262B10F1A006A556BEBADDD1B938C94C0A303ECF8C864286AA4F9752. Keep its exact private backup and matching pre-upgrade data together. The 50 reference assets and two owner archives retain recorded qualification and hashes from the 026E reconciliation. [0.1.33 manifest](../../.toolchain/mission-026e/candidate/0.1.33/integrity.json) · [Rollback receipt](../../.toolchain/mission-026e/backup-receipt.json) · [Asset integrity](../../.toolchain/mission-026e/resumed-continuity.json)

## Y. Final operational decision

**Decision C.** Defer exact registered installer upgrade, interruption, uninstallation and rollback until a verified isolated Windows ARM64 desktop is available. A separate standard account is the least resource-intensive local candidate where available and authorized. **Decision D.** The exact 0.1.33 portable launcher is qualified as an interim controlled-use option on this host. Live activation remains blocked and requires separate explicit approval after the installer gates pass. Keep 0.1.19 installed. [Final decision receipt](../../.toolchain/mission-026f/disposition.json)

## Z. Mission 027 readiness and handoff

**READY FOR SEPARATELY AUTHORIZED DEVELOPMENT.** The frozen release and protected data remain intact. Identity work can use disposable profiles. Preserve account-free local production and explicit consent before association or transfer of local projects and media. Future scope includes sign-up, sign-in and sign-out, email verification, accounts and profiles, password reset, recovery, session management and revocation, MFA, credential storage and optional connected services. Keep local ownership distinct from remote subject IDs. A candidate provider such as Supabase requires a separate technical and privacy pilot. Use native browser-based PKCE, OS-protected credential storage and server-side authorization. Future Compute Fabric actions require separate user grants. Sole initial Super Admin stays designated as maksimumgreenelectronics@gmail.com, subject to verified one-time provisioning to an immutable subject, strong MFA, scoped roles, reauthentication, audit and secure recovery. Email text grants no authority or local file access. Mission 027 remains unstarted. [Identity and administration architecture](XEN_IDENTITY_ADMIN_ARCHITECTURE.md)


