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
