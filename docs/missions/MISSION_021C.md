# XEN CREATOR STUDIO
# MISSION 021C — LOCAL ACTIVATION, ROOT-CAUSE INVESTIGATION AND RELEASE STABILIZATION

## 1. OWNER AUTHORIZATION

Activate 0.1.19.

I authorize the controlled local activation of the exact verified XEN Creator Studio 0.1.19 installer, acknowledging the currently documented audio-on preview limitation.

This authorization applies exclusively to local installation and activation on this machine.

It does not authorize public distribution, production deployment, external publishing, or the removal of existing recovery artifacts.

## 2. MANDATORY PROJECT CONTINUITY

Before performing any operations, read and reconcile all existing authoritative XEN project documentation, including:

- Master product requirements.
- All 171 existing requirements and stable identifiers.
- AGENTS.md and applicable agent instructions.
- Master development plans.
- Architecture documentation.
- Security documentation.
- Project state.
- Decision logs.
- Previous mission reports.
- Outstanding issues and technical debt.
- Test inventories.
- Release qualification records.
- Windows installation and update runbook.
- Media Library readiness documentation.
- Mission 021B evidence and artifacts.
- Backup and migration documentation.

Do not overwrite, forget, silently remove, reinterpret, or weaken previously established requirements.

Maintain complete continuity across missions and future Codex sessions.

All previously identified failures, limitations, deferred requirements, and unverified claims must remain tracked until resolved through evidence.

## 3. EXACT RELEASE ACTIVATION

Activate the exact frozen 0.1.19 installer qualified during Mission 021B.

Expected installer:

.toolchain/mission-021b/candidate/0.1.19/setup.exe

Expected SHA-256:

AE3A7A09262B10F1A006A556BEBADDD1B938C94C0A303ECF8C864286AA4F9752

Expected installed ARM64 executable SHA-256:

07CF1AA3533E0B2C3C686A252CAAE6B5D1C667FD1FDCFA3C24675A17123A5FAC

Independently verify the installer hash before execution.

Do not substitute a newly compiled installer or silently modify the frozen release.

If any artifact fails verification, stop the activation and investigate.

## 4. LIVE PROFILE PROTECTION

Before closing or replacing the running 0.1.13 application:

- Inspect the current live application state.
- Identify active downloads, exports, projects, or background operations.
- Prevent interruption of active user work.
- Create a fresh, consistent backup of the live application profile.
- Preserve all history entries.
- Preserve Studio projects.
- Preserve settings and preferences.
- Preserve application databases.
- Preserve user-created content.
- Preserve relevant configuration and recovery information.
- Verify backup integrity.
- Record file counts and hashes.
- Document any volatile files that cannot be consistently captured.
- Verify available storage.
- Verify the rollback procedure.

Do not assume the previously created backup remains current.

Preserve the previous backup as an independent recovery point.

Never delete user data as part of installation, migration, or rollback.

## 5. CONTROLLED INSTALLATION

Perform the authorized per-user installation.

Verify:

- Correct installation directory.
- Correct executable architecture.
- Correct executable hash.
- Correct application registration.
- Correct bundled media tools.
- Correct uninstaller registration.
- Correct Desktop shortcut.
- Correct Start menu shortcut.
- Correct application name and branding.
- Correct version reporting.
- Correct application launch behavior.
- No unnecessary elevation.
- No unauthorized system modifications.
- No development-only configuration.
- No debug data override.
- No pilot update configuration.
- No test fault controls in the production release.

The primary Desktop shortcut must target:

C:\Users\frank\AppData\Local\XEN Creator Studio\XEN Creator Studio.exe

Preserve the frozen portable 0.1.13 release as a rollback artifact.

Prevent accidental launch of obsolete versions through outdated primary shortcuts.

## 6. LIVE MIGRATION VERIFICATION

Launch the installed 0.1.19 application against the authorized live profile.

Verify that all existing user data remains available.

Compare pre-activation and post-activation state.

Verify:

- Download history.
- Existing Studio projects.
- Application settings.
- Theme preferences.
- Saved paths.
- Existing media references.
- Database integrity.
- Project reopening.
- Legacy compatibility.
- Relinking functionality.
- Data persistence across application restart.

Investigate every unexpected discrepancy.

If significant data loss, corruption, migration failure, or security regression occurs, stop and initiate the documented recovery procedure.

Do not declare migration successful based solely on application startup.

## 7. AUDIO-ON PREVIEW ROOT-CAUSE INVESTIGATION

This is a mandatory engineering investigation.

Mission 021B established that audio-on preview stalled in:

- Installed XEN Creator Studio 0.1.19.
- Frozen XEN Creator Studio 0.1.17.
- An independent Windows playback test.

Muted preview advanced successfully.

Exported video and audio decoded completely.

These observations suggest a possible shared environmental or playback-stack issue, but they do not establish the root cause.

Do not prematurely classify the problem as a Windows issue.

Conduct an evidence-driven investigation covering applicable areas:

### Hardware and operating environment

- Windows version and build.
- ARM64 architecture.
- Available audio endpoints.
- Default playback device.
- Audio endpoint availability.
- Device driver versions.
- Windows Audio services.
- Windows Audio Endpoint Builder.
- Audio device state.
- Audio format compatibility.
- Hardware acceleration behavior.
- Relevant Windows event logs.
- Relevant application and media-runtime logs.

### Media playback architecture

- WebView2 runtime.
- HTML media playback behavior.
- Media Foundation.
- Audio clock synchronization.
- Video clock synchronization.
- Audio and video pipeline coordination.
- Playback state transitions.
- Audio initialization.
- Audio endpoint negotiation.
- Media decoding.
- Codec compatibility.
- Threading and asynchronous execution.
- Buffering.
- Deadlocks and blocked operations.
- Worker communication.
- Playback cancellation and recovery.

### Security and isolation

Investigate whether any of the following affect playback:

- AppContainer capabilities.
- Process isolation.
- Audio endpoint access.
- Windows brokered media access.
- Worker restrictions.
- Interprocess communication.
- Release configuration differences.

Do not weaken AppContainer isolation merely to make playback work.

Do not introduce broad permissions or unnecessary privileges.

### Independent reproduction

Develop controlled, minimal reproduction cases.

Where practical, compare:

- Native Windows playback.
- Minimal WebView2 playback.
- Independent local media playback.
- Audio-only playback.
- Video-only playback.
- Combined audio and video playback.
- Muted playback.
- Multiple supported codecs.
- Multiple sample rates.
- Multiple audio channel configurations.
- Different playback endpoints, if available.

Use controlled test media with known characteristics.

Determine whether the failure is reproducible outside XEN and under which conditions.

## 8. AUTHORITATIVE TECHNICAL RESEARCH

Research current, relevant, authoritative technical sources.

Prioritize:

- Microsoft Windows documentation.
- Microsoft WebView2 documentation.
- Windows Media Foundation documentation.
- Windows ARM64 documentation.
- Microsoft audio architecture documentation.
- Relevant official GitHub repositories.
- Relevant upstream issue trackers.
- Official documentation for existing XEN dependencies.

Identify documented limitations, known defects, compatible solutions, and established engineering practices.

Record sources, publication dates where available, findings, and relevance.

Do not invent research results.

Do not introduce dependencies simply because they are available.

Evaluate every proposed dependency for:

- Security.
- Licensing.
- ARM64 compatibility.
- Maintenance.
- Performance.
- Reliability.
- Integration complexity.
- Long-term sustainability.

## 9. ROOT-CAUSE RESOLUTION

Where evidence identifies a correctable XEN defect, implement the smallest reliable architectural correction.

Where evidence identifies an environmental issue, document the precise cause and investigate safe remediation.

Do not make uncontrolled changes to:

- Windows system services.
- Device drivers.
- Registry settings.
- Security policies.
- System-wide audio configuration.
- Operating system permissions.

Request authorization before significant system-level modifications.

Do not modify the frozen 0.1.19 release artifact.

If application code changes are necessary, use a separate development candidate with a new version.

Preserve the currently activated working release.

Test proposed fixes independently before requesting activation of a replacement version.

Do not create an artificial workaround that conceals the underlying problem.

If the root cause cannot be established, document:

- Confirmed observations.
- Reproduction conditions.
- Investigated hypotheses.
- Eliminated hypotheses.
- Remaining hypotheses.
- Missing evidence.
- Required next experiments.
- External dependencies or blockers.

Keep the issue open.

## 10. PLAYBACK ACCEPTANCE CRITERIA

Audio-on preview must eventually support:

- Reliable playback startup.
- Continuous video progression.
- Audible audio output on an available functioning endpoint.
- Correct audio/video synchronization.
- Pause.
- Resume.
- Seeking.
- Timeline scrubbing.
- Clip transitions.
- Multiple-clip sequences.
- Trimmed playback.
- Volume adjustment.
- Mute and unmute.
- Playback cancellation.
- Recovery from playback errors.
- Repeated playback without resource leakage.
- Safe application shutdown during playback.

Verify behavior using measurable evidence.

A successful export is not sufficient evidence of successful preview playback.

Muted playback is not sufficient evidence of successful audio-on playback.

Do not mark this requirement complete until the appropriate acceptance criteria have been verified.

## 11. FULL INSTALLED APPLICATION REGRESSION

After activation, perform a comprehensive installed-application regression.

Cover applicable existing functionality:

- Application startup.
- Application shutdown.
- Restart.
- Download engine.
- Download progress.
- Cancellation.
- Destination validation.
- Staging cleanup.
- Download history.
- Media integrity.
- Studio import.
- Multiple-clip sequences.
- Timeline ordering.
- Trimming.
- Preview.
- Save.
- Project reopening.
- Relinking.
- Video export.
- Audio export.
- Export cancellation.
- Theme selection.
- Theme persistence.
- Native menus.
- Local clock.
- Settings.
- Update-service status.
- Error handling.
- Recovery.
- Worker lifecycle.
- AppContainer isolation.
- Resource cleanup.
- User-data persistence.

Run applicable existing engineering checks, including Rust tests, integration tests, security checks, isolation tests, recovery tests, and aggregate checks.

Investigate failures rather than bypassing them.

## 12. SECURITY AND RELEASE INTEGRITY

Preserve all previously established security boundaries.

Reverify:

- Least-privilege execution.
- AppContainer isolation.
- Worker restrictions.
- Input validation.
- Path validation.
- Download destination protection.
- Temporary-file handling.
- Process lifecycle management.
- Error handling.
- Resource cleanup.
- Dependency integrity.
- Bundled tool integrity.
- Release configuration integrity.

Do not disable protections to make tests pass.

Do not expose private profile data, credentials, personal files, or secrets in logs, repositories, screenshots, or external services.

Maintain a documented distinction between:

- Local activation readiness.
- Development readiness.
- Release-candidate readiness.
- Public distribution readiness.
- Production readiness.

The unsigned Authenticode status remains an outstanding public-distribution requirement.

Do not misrepresent an unsigned local installer as a fully qualified public release.

## 13. OUTSTANDING VERIFICATION REQUIREMENTS

Preserve and investigate all remaining Mission 021B limitations:

- Audio-on preview.
- Independent standard-account testing.
- Action-specific audible Narrator announcements.
- Physical keyboard verification.
- Physical touch verification.
- Authenticode signing.
- Production update-service availability.
- Authoritative 4+15 principles.

Where a test requires physical interaction, unavailable hardware, another Windows account, or owner participation, provide a precise verification procedure.

Do not fabricate physical testing.

Do not create unnecessary Windows accounts or alter account security without authorization.

Track each outstanding requirement individually with:

- Stable requirement identifier.
- Current status.
- Evidence.
- Risk.
- Blocking conditions.
- Proposed resolution.
- Acceptance criteria.
- Required verification.

## 14. AUTHORITATIVE 4+15 PRINCIPLES

The authoritative wording of the established 4+15 principles remains pending.

Search existing authorized project documentation for the original authoritative wording.

Do not invent, reconstruct, approximate, or substitute generic engineering principles and present them as the original 4+15.

If the authoritative wording cannot be located, explicitly preserve this as an unresolved owner-supplied requirement.

Existing security, quality, architecture, and operational safeguards remain mandatory.

## 15. LONG-TERM PLATFORM REQUIREMENT PRESERVATION

Preserve all previously established future XEN capabilities and requirements.

These include, where applicable:

- Local-first application usability.
- Media Library.
- Secure authentication.
- Sign-in and sign-out.
- Account registration.
- Account and profile management.
- Password reset.
- Secure session management.
- Administrative controls.
- User management.
- Platform operations management.
- Role-based access control.
- Permission management.
- Audit logging.
- Secure super-administrator bootstrap.
- Future platform integrations.
- Production update infrastructure.
- Background operations and scheduling where justified.
- Monitoring.
- Recovery.
- Security auditing.
- Performance optimization.
- Accessibility.
- Long-term maintainability.

The intended initial super-administrator account remains:

maksimumgreenelectronics@gmail.com

Never grant administrative privileges solely because a submitted email address matches this address.

Require verified ownership, secure one-time bootstrap, appropriate MFA, server-side authorization, and auditability when the authentication architecture is implemented.

Do not prematurely implement these future capabilities during Mission 021C.

Preserve their requirements, dependencies, architectural implications, and planned implementation stages.

## 16. MISSION 022 — MEDIA LIBRARY READINESS

The existing Media Library readiness record must remain preserved.

Review it for dependencies affected by Mission 021C.

Update readiness documentation where new evidence justifies changes.

Do not begin Media Library implementation during this mission.

Do not expand scope into unrelated features.

The purpose of Mission 021C is activation, stabilization, root-cause investigation, regression verification, and release integrity.

Mission 022 requires a separate authorization and execution prompt.

## 17. DOCUMENTATION AND CONTINUITY

Update all applicable authoritative project records.

Maintain:

- Project state.
- Mission history.
- Decision logs.
- Requirement traceability.
- Release records.
- Installation records.
- Backup manifests.
- Migration evidence.
- Security verification.
- Regression results.
- Audio investigation findings.
- Root-cause evidence.
- Outstanding issue register.
- Recovery procedures.
- Media Library readiness.

Every newly discovered defect must be tracked.

Every failed test must have an explanation and disposition.

Every unverified claim must remain explicitly unverified.

Do not silently close outstanding items.

Do not remove existing requirements to improve completion statistics.

## 18. FINAL MISSION REPORT

Provide a comprehensive Mission 021C report containing:

A. Executive summary.

B. Exact installer verification.

C. Previous application shutdown status.

D. Fresh live-profile backup and integrity evidence.

E. Installation results.

F. Active application version and executable path.

G. Installed executable architecture and hash.

H. Desktop and Start menu shortcut verification.

I. Live-profile migration and reconciliation.

J. Download regression results.

K. Studio regression results.

L. Audio-on preview investigation.

M. Confirmed root cause, if established.

N. Implemented corrections, if any.

O. Security and AppContainer verification.

P. Engineering test results.

Q. Accessibility verification.

R. Remaining blockers and limitations.

S. Rollback readiness.

T. Requirement traceability and preservation of all 171 existing requirements.

U. Status of the authoritative 4+15 principles.

V. Mission 022 readiness.

W. Recommended next mission.

For each item, use an accurate status:

- VERIFIED.
- PARTIALLY VERIFIED.
- FAILED.
- BLOCKED.
- NOT TESTED.
- DEFERRED.
- NOT APPLICABLE.

Support conclusions with actual evidence.

Do not report unsupported success.

## 19. EXECUTION AUTHORITY

You are authorized to proceed with:

- Exact verified 0.1.19 local activation.
- Safe live-profile backup.
- Controlled migration.
- Installed application verification.
- Local diagnostic investigation.
- Authoritative technical research.
- Controlled reproduction testing.
- Appropriate development-only corrective work.
- Regression testing.
- Documentation updates.
- Preservation of release and recovery artifacts.

You are not authorized to:

- Publicly distribute XEN.
- Deploy production services.
- Remove recovery artifacts.
- Delete user data.
- Weaken security boundaries.
- Perform significant unauthorized system modifications.
- Activate a different release without approval.
- Begin Mission 022 implementation.
- Invent the authoritative 4+15 principles.

Proceed autonomously within the authorized scope.

Do not stop unnecessarily for routine technical decisions.

Where a genuine blocker requires owner involvement, provide the exact reason, evidence, available options, and recommended action.

Research, investigate, execute, verify, document, and preserve.

XEN must continue evolving into a reliable, secure, professional-grade product rather than accumulating features on an unstable foundation.

BEGIN MISSION 021C NOW.