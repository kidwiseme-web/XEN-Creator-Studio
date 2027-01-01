# XEN MISSION 021B
## Local Release Qualification, Installation & Production Activation

### PRIMARY DIRECTIVE

Complete the remaining installation and local release qualification requirements from Mission 021.

The owner wants XEN Creator Studio to become their normal, installed Windows desktop application, accessible through one primary Desktop shortcut.

Stop accumulating development candidates without making qualified improvements available to the owner.

This is a focused release qualification and activation mission.

Do not begin Mission 022.

Do not introduce unrelated features.

Do not repeat previously successful investigations without a specific technical reason.

---

# 1. PROJECT BASELINE

Project root:

`C:\Users\frank\OneDrive\Desktop\XEN-Media-Downloader`

Product name:

**XEN Creator Studio**

Internal application identifier:

`local.xen.media-downloader`

Target machine:

Microsoft Surface Pro X — Windows ARM64.

Current active application:

**XEN 0.1.13**

Latest frozen candidate:

**XEN Creator Studio 0.1.17**

Version 0.1.18 was an isolated updater pilot and is not an approved production release.

### Frozen 0.1.17 artifacts

Installer SHA-256:

`AA98B3A4B042534525DDE2FBF293D7D006AAC07F9F3C8753AC8DE4D1178B8854`

Portable ZIP SHA-256:

`5D7DA04C9B44659B8A67222F82A7DA0F2C7F6B1862FFCF88A60CFFF5B0D855E7`

ARM64 executable SHA-256:

`5D515322AA34891D4794F7B3D8B4CE65C0332DFAD8E999745AA689549B4418A1`

Installer location:

`.toolchain/mission-021/candidate/0.1.17/setup.exe`

Verify all relevant hashes before execution.

---

# 2. MANDATORY CONTINUITY

Read `AGENTS.md` and every engineering document required by it.

Pay particular attention to:

- `PROJECT_STATE.md`
- `DECISIONS.md`
- `docs/QA_REPORT.md`
- `docs/RELEASE_READINESS.md`
- `docs/SECURITY_AUDIT.md`
- `docs/PLATFORM_COMPATIBILITY.md`
- `docs/engineering/XEN_MASTER_PRODUCT_REQUIREMENTS.md`
- `docs/engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md`
- `docs/engineering/RELEASE_BLOCKERS.md`
- `docs/engineering/VERIFICATION_MATRIX.md`
- `docs/engineering/SECURITY_REGISTER.md`

Preserve the 171 reconciled requirements and all stable issue identifiers.

Do not silently remove, downgrade, or forget any requirement.

The authoritative definitions of the owner's 4+15 principles remain pending. Do not invent them.

---

# 3. DISTINGUISH LOCAL QUALIFICATION FROM COMMERCIAL RELEASE

The immediate objective is a secure installation for the owner's personal use.

This is not authorization for:

- Public software distribution.
- Commercial launch.
- Production authentication deployment.
- Public update infrastructure.
- Purchasing signing certificates.
- Paid infrastructure.
- Publishing to an application marketplace.

Preserve all commercial release requirements.

Do not confuse a successful local installation with full commercial readiness.

---

# 4. AUDIT THE DEVELOPMENT BUILD PROFILE

Mission 021 reported that the frozen 0.1.17 candidate uses a development build profile.

Investigate this before approving it for normal use.

Inspect:

- Debug-only commands.
- Developer tools.
- Test-only IPC commands.
- Test configuration.
- Environment-variable overrides.
- AppContainer activation.
- Worker security boundaries.
- Filesystem permissions.
- Network permissions.
- Update endpoints.
- Test signing identities.
- Diagnostic logging.
- Recovery mechanisms.
- Embedded credentials or secrets.
- Tauri capability definitions.

Determine whether the development profile introduces security exceptions or exposes functionality inappropriate for normal installed use.

### Mandatory security gate

The installed application must not depend on a manually configured development environment variable to activate required media-processing isolation.

Verify secure AppContainer operation during ordinary application launch.

Do not permit unrestricted fallback when isolation fails.

Do not ship test-only privileged commands.

If 0.1.17 cannot safely satisfy these requirements, create the smallest necessary hardened release candidate using a new, unambiguous version.

Do not reuse the 0.1.18 updater pilot version.

Do not modify existing frozen artifacts.

Explain any required changes and verify the exact replacement candidate.

Avoid creating another version unless technically necessary.

---

# 5. QUALIFY THE EXACT INSTALLER

Mission 021 tested the production-intended installer wizard but canceled before installation.

Complete the remaining qualification.

Use a genuinely isolated standard-user Windows environment where available.

Do not assume that changing the installation directory alone provides complete isolation.

Do not create new Windows accounts, modify system-wide settings, or request elevated privileges without appropriate authorization.

If a separate standard-user environment is unavailable, identify the limitation and determine the safest supported alternative.

Do not misrepresent a same-account test as independent standard-account verification.

### Verify installation

- Installer authenticity and recorded hash.
- Correct application version.
- Correct application name.
- Correct ARM64 application binaries.
- Correct bundled ARM64 runtime tools.
- Per-user installation.
- Application directory.
- Windows registration.
- Desktop shortcut.
- Start menu shortcut.
- Uninstaller registration.
- Application icon.
- Installer branding.
- Runtime dependencies.
- Application startup.
- AppContainer processing.

The NSIS installer wrapper being x86 is not automatically a failure if it correctly installs and launches the verified ARM64 application.

Document the distinction.

---

# 6. VERIFY THE INSTALLED APPLICATION

Test the actual installed application rather than relying exclusively on portable-build evidence.

### Download

Verify:

- Supported HTTPS download.
- Progress reporting.
- Completed output.
- History persistence.
- Destination validation.
- Cancellation.
- Source and destination security.

### Studio

Verify:

- Import multiple clips.
- Individual clip preview.
- Individual trim.
- Reorder clips.
- Save project.
- Reopen project.
- Relink sources.
- Multi-clip export.
- Single-clip export.
- Cancellation.
- Output verification.
- Recovery.
- Source integrity.

Use disposable fixtures.

Verify exported video and audio with FFprobe and complete decoding.

Preserve the existing eight-clip safety limit.

### Appearance

Verify:

- Light.
- Dark.
- Auto.
- Theme persistence.
- Correct application branding.
- Native Windows menus.
- Keyboard shortcuts.
- Settings.
- Help.
- About.
- Local date and time.

Where safely possible, verify an actual Windows appearance change and restore the original system setting.

Do not unnecessarily repeat extensive accessibility investigations.

Preserve the previously established human-observed general Narrator operation.

Keep specific audible announcements, physical keyboard operation, and touch verification pending unless actually observed.

---

# 7. VERIFY PRODUCTION UPDATE BEHAVIOR

The signed updater pilot has already demonstrated:

- Signed upgrade.
- Invalid signature rejection.
- Modified package rejection.
- Architecture validation.
- Version validation.
- Restart.
- Downgrade refusal.
- Explicit rollback.

Preserve this evidence.

For the normal installed application, verify:

- Help → Check for Updates.
- Settings → Updates.
- Correct installed version.
- Honest update-service status.
- Correct update channel.
- No accidental connection to development endpoints.
- No trust in pilot signing identities.
- No execution of arbitrary update packages.
- No misleading latest-version information.

The production update service is not yet configured.

Do not pretend it is operational.

Do not deploy public infrastructure during this mission.

---

# 8. BACKUP AND MIGRATION

Prepare a complete, verified backup of the owner's existing XEN application state.

The current active portable executable is:

`C:\Users\frank\OneDrive\Desktop\XEN-Media-Downloader\XEN Media Downloader.exe`

Inspect actual data locations before migration.

Preserve:

- Existing settings.
- All 11 Download history entries, plus any legitimately added since Mission 021.
- Download destinations.
- User preferences.
- Existing projects.
- Recovery data.
- Source media.
- Existing release artifacts.

Create the backup in an appropriate secure local directory outside synchronized folders.

Record:

- Backup location.
- File inventory.
- Relevant hashes.
- Original application version.
- Migration procedure.
- Restoration procedure.

Verify backup integrity.

Test migration using copied data before modifying live application state.

Do not copy unnecessary personal files.

Do not overwrite original project files.

Prevent concurrent application versions from corrupting shared state.

---

# 9. PROMOTION DECISION

Once qualification passes, present a concise owner authorization request.

Include:

- Exact version proposed for installation.
- Exact installer hash.
- Installation directory.
- Security qualification result.
- Backup location.
- Migration result.
- Desktop shortcut plan.
- Rollback procedure.
- Remaining noncritical limitations.

The owner's agreement to begin Mission 021B authorizes qualification work, not unconditional replacement of the active application.

Obtain explicit approval before migrating live data or replacing the active installation.

Do not require the owner to repeat previously established product decisions.

Do not invent unnecessary release blockers.

If a genuine security or data-integrity blocker remains, explain it clearly.

---

# 10. ACTIVATE THE QUALIFIED RELEASE

After explicit owner authorization:

1. Verify the backup.
2. Safely close the existing XEN application.
3. Install the qualified release.
4. Migrate existing application data.
5. Verify settings and history.
6. Verify application startup.
7. Verify secure media-processing isolation.
8. Verify Download.
9. Verify Studio.
10. Verify the Updates interface.
11. Verify application branding.
12. Establish the primary Desktop shortcut.
13. Verify the Start menu entry.
14. Verify Windows installed-app registration.
15. Verify rollback availability.

Preferred installation location:

`C:\Users\frank\AppData\Local\XEN Creator Studio`

Use the supported installation location if different and document why.

The normal application must launch without requiring Codex, PowerShell, development scripts, or manual environment-variable configuration.

---

# 11. ONE PRIMARY DESKTOP SHORTCUT

Create or establish one normal production shortcut named:

**XEN Creator Studio**

Verify:

- Correct executable target.
- Correct working directory.
- Correct icon.
- Correct application version.
- Normal startup.
- Secure runtime configuration.

The shortcut should continue working across future compatible application updates.

Inspect existing development shortcuts.

Retire unnecessary development shortcuts only after verifying the production shortcut and receiving authorization where removal is required.

Do not delete historical release artifacts.

Do not modify unrelated Desktop shortcuts.

Do not force taskbar pinning through unsupported Windows mechanisms.

---

# 12. RELEASE RETENTION AND ROLLBACK

Preserve:

- The newly approved active release.
- The previously working 0.1.13 release.
- The 0.1.7 historical rollback.
- Frozen 0.1.14.
- Frozen 0.1.15.
- Frozen 0.1.16.
- Frozen 0.1.17.
- Isolated 0.1.18 updater pilot evidence.
- Any necessary hardened replacement candidate.
- Engineering evidence.
- Verified data backups.

Historical versions do not need visible Desktop shortcuts.

Document how to restore the previous working application if activation fails.

Do not automatically downgrade incompatible project or application data.

Do not delete historical releases during this mission.

---

# 13. LAUNCH XEN FOR THE OWNER

After successful activation, launch the installed application using the normal Desktop shortcut.

Leave XEN Creator Studio available for the owner to use.

Provide concise instructions for:

- Importing videos.
- Trimming.
- Reordering.
- Exporting.
- Saving projects.
- Changing appearance.
- Checking for updates.

Do not make mission completion dependent on an immediate owner-operated walkthrough.

Record outstanding human verification accurately.

---

# 14. PRESERVE THE COMPLETE PRODUCT ROADMAP

Do not lose any previously approved requirements.

Maintain the complete master product requirements inventory.

Preserve:

- Media Library.
- Bulk media import.
- Non-destructive organization.
- Thumbnails.
- Search.
- AI descriptions.
- Duplicate detection.
- Advanced timeline.
- Larger clip sequences.
- Continuous playback.
- Audio tracks.
- Natural voice generation.
- Captions.
- Transcription.
- Transitions.
- Templates.
- Projects.
- Artifacts.
- Knowledge.
- Code.
- Bots.
- Skills.
- Workflows.
- Connectors.
- Plugins.
- Creator automation.
- Commercial distribution.

### Account and administration continuity

Preserve:

- Sign up.
- Sign in.
- Sign out.
- Email verification.
- Password reset.
- Profile management.
- Account management.
- MFA.
- Session management.
- Account recovery.
- Global administrative controls.
- User management.
- Roles and permissions.
- Security management.
- Billing and licensing.
- Release management.
- Platform operations.
- Support management.
- Auditing.

Designated sole initial Super Admin identity:

`maksimumgreenelectronics@gmail.com`

Never grant administrative privileges based solely on an email match.

Require verified ownership, strong MFA, secure one-time provisioning, immutable identity, server-side authorization, and audited privileged operations.

Preserve local-first application functionality without mandatory accounts.

Do not implement these deferred systems during Mission 021B.

---

# 15. PREPARE MISSION 022

The next development mission is the XEN Media Library.

Prepare a concise implementation readiness record covering:

- Existing media import architecture.
- Local database options.
- Non-destructive indexing.
- Thumbnail generation.
- Metadata extraction.
- Search.
- Collections.
- Tags.
- Duplicate detection.
- Studio integration.
- ARM64 resource constraints.
- Privacy and filesystem security.
- Incremental scanning.
- Cancellation.
- Large-library performance.

Do not implement the Media Library yet.

Do not access the owner's actual video collection without explicit authorization.

The owner will provide its location when needed.

---

# 16. ENGINEERING RECORDS

Update all applicable engineering documents.

At minimum:

- `PROJECT_STATE.md`
- `DECISIONS.md`
- `README.md`
- `docs/QA_REPORT.md`
- `docs/RELEASE_READINESS.md`
- `docs/SECURITY_AUDIT.md`
- `docs/engineering/XEN_MASTER_PRODUCT_REQUIREMENTS.md`
- `docs/engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md`
- `docs/engineering/VERIFICATION_MATRIX.md`
- `docs/engineering/SECURITY_REGISTER.md`
- `docs/engineering/RELEASE_BLOCKERS.md`
- `docs/engineering/MASTER_BACKLOG.md`
- `docs/engineering/FUTURE_ROADMAP.md`

Record the exact active version and installation location.

Preserve all previous mission evidence.

Run aggregate Check and applicable regression tests.

Do not reintroduce formatting debt.

---

# 17. REQUIRED FINAL REPORT

Return:

**A. Executive summary**

**B. Development profile security audit**

**C. Exact installer qualification**

**D. Installed application security**

**E. Download verification**

**F. Studio and multi-clip verification**

**G. Appearance and native menu verification**

**H. Production update behavior**

**I. Backup and migration verification**

**J. Owner authorization status**

**K. Active application version**

**L. Desktop and Start menu shortcut paths**

**M. Rollback availability**

**N. Engineering check results**

**O. Outstanding limitations**

**P. Master requirements continuity**

**Q. Mission 022 readiness**

Use accurate statuses:

- VERIFIED
- PARTIALLY VERIFIED
- FAILED
- NOT TESTED
- DEFERRED
- AWAITING OWNER AUTHORIZATION

Provide actual evidence and exact hashes.

Do not fabricate verification.

Do not conceal failures.

Do not claim commercial readiness.

Do not begin Mission 022.

---

# FINAL EXECUTION STANDARD

Qualify the actual installer.

Verify the installed application's security.

Protect existing user data.

Preserve all working functionality.

Obtain activation authorization.

Establish one normal XEN Creator Studio shortcut.

Preserve rollback.

Launch the approved application.

Maintain complete engineering continuity.

Prepare the Media Library phase.

**Qualify. Protect. Install. Verify. Activate. Preserve. Stop.**