# XEN release blockers

Mission 017 qualification. The [master backlog](MASTER_BACKLOG.md) owns issue status and acceptance criteria. The [verification matrix](VERIFICATION_MATRIX.md) records which archived bytes were exercised. A row can affect several stages.

**Active** XEN 0.1.13, qualified for local Windows ARM64 use. **Rollback** XEN 0.1.7. The 0.1.12 revisions remain archived. The debug AppContainer remains opt-in. [Versions and hashes](../RELEASE_READINESS.md)

- **Local development** requires safe use on the owner's existing machine, with critical workflows, data integrity and compatible storage verified. Evaluate demonstrated accessibility impact using owner observations, application events, focus and speech evidence. An inconclusive Recap sample alone does not block promotion.
- **Private beta** additionally requires known-install behavior, supported-device and operator accessibility evidence, controlled-test distribution, and rollback.
- **Public commercial** additionally requires supported platforms, audited provenance and licensing, authenticated installation and update, privacy review, support, and commercial readiness.

| Backlog and current severity | Applies to | Affected feature and evidence | Next action and exit criterion |
| --- | --- | --- | --- |
| XEN-SEC-001 · P0 · in progress | Local for the opt-in broker, private, public | Launch the ARM64 broker and run the scoped access fixture. Native containment has bounded evidence. The archived desktop produced a Windows Firewall prompt on import. | Security QA must verify integrated denies, no extra permission requirement, cleanup, and clean-account behavior for the supported distribution. |
| XEN-SEC-002 · P0 · open | Private, public | Download uses a guarded public-HTTPS broker. Audit worker authority and negotiated destinations. | Design separate OS egress and file controls. Verify authorized fixture success and rejected forbidden destinations. Keep the existing local boundary. |
| XEN-SEC-003 · P1 · open | Private, public | Compare packaged tool hashes and exact advisories. Runtime identity and rollback remain open. | Pin authenticated manifests and verify binary identity on launch. Check clean-host updates and rollbacks. |
| XEN-SEC-004 · P1 · open | Local if storage errors cause loss, private, public | Exhaustion preflight and synthetic I/O failures are tested. Worker storage has no hard quota. | Platform QA uses a disposable capped volume and verifies ownership, cleanup, and preserved source. |
| XEN-SEC-005 · P1 · open | Local, private, public | Use ordinary, junction, hardlink, long Unicode, substitution and existing-output fixtures on the broker. | Verify checked handle identity, valid output and no overwrite. Extend supported-filesystem and destination-race cases. |
| XEN-REL-001 · P1 · verified | Cleared for the tested process-loss scenario | Revision 2 verified durable reservation, owned staging, both sides of publication and history commit, repeated recovery and real retry. | Preserve the 16-checkpoint replay. Device and volume failure remain in XEN-REL-002. |
| XEN-REL-002 · P1 · open | Private, public | Host process interruption and injected space checks are available. Sudden power loss and volume faults remain open. | Run the disposable-VM matrix, recover twice at each step and verify source/project/output bytes. |
| XEN-REL-003 · P0 · open for external qualification | Verified local ARM64, open private and public | Frozen 0.1.13 verified Download, Studio, concurrent work, restart and rollback. The promoted root passed both workspace smoke paths. | Repeat on a clean standard account and a separate device for external qualification. |
| XEN-REL-004 · P1 · in progress | Local for process cleanup, private and public for OS loss | Kill the worker at journal and grant checkpoints and check preserved receipts on cleanup failure. | Repeat process and host ownership tests. Verify offline power-loss cleanup in the disposable VM before external distribution. |
| XEN-A11Y-001 · P1 · open | Local, private, public | Ctrl+E, dialog focus, and full keyboard path. The guarded shortcut passed three injected Windows focus cases. Physical keyboard coverage remains open. | Verify supported focus states and release-critical shortcuts. Record a continuous physical keyboard run for external qualification. |
| XEN-A11Y-002 · P1 · open | Local, private, public | Revision 2 twice recorded one cancellation in the former failing Save-focus context. One cancellation and one Save around Speech Recap transitions produced no captured phrase. | Repeat one-per-action Speech Recap with controlled focus and capture timing. Finish remaining focus, recovery and audio checks using the human guide. |
| XEN-A11Y-003 · P2 · open | Private, public | Real touch and independent audible playback are not yet established. | Touch operator tests tap, scrub and scroll with no pointer or programmatic focus. |
| XEN-PERF-001 · P1 · in progress | Local for responsiveness and bounded recovery, private, public | Rerun the same isolated Studio fixtures and compare stage costs. | Measure repeated identical runs and include long playback and startup. Qualify a supported performance envelope. |
| XEN-PLAT-001 · P2 · blocked | Private, public when the platform is advertised | Some service paths reject or limit public access. | Use authorized fixtures and record access restrictions. Do not advertise unverified sources. |
| XEN-PLAT-002 · P2 · deferred | Private and public when that platform is supported | Windows x64 and broader WebView2/GPU matrix. | Build and verify a signed native installer with supported devices. |
| XEN-DIST-001 · P1 · open | Private for controlled deployment, public for commercial | Runtime licenses, privacy, ownership, update and signing readiness. | Verify license obligations, authenticated downloads, rollback and support with release ownership. |
| XEN-STUDIO-001 · P0 · historical pass | Local, private, public candidate replay | Import, trim, composition, save, reattach and verified render. | Re-run core workflow and cancellation against the frozen candidate. |
| XEN-DL-001 · P0 · historical pass | Local, private, public candidate replay | Authorized formats, history, queue and shell paths. | Re-run live authorized and controlled fixtures against the frozen candidate. |
| XEN-JOBS-001 · P2 · deferred | Blocks future background workloads where required | Formal background job ownership depends on concrete Library or batch work. | Scope recovery and limits with an approved workload before introducing scheduling. |
| XEN-STUDIO-002 · P2 · open | Local, private, public usability | Frozen 0.1.11 returned idle with “Export cancelled.” at render startup and during active FFmpeg alongside a Download. Native final verification cancellation passed. | Retain the terminal UI and worker checks. Deliver one Narrator cancellation announcement per terminal outcome. |
| XEN-FUT-001 · P3 · deferred | Public only for relevant commercial commitments | Future creator and distribution work remains planned. | Follow the product plan and declare supported features from evidence. |

[Human verification guide](HUMAN_VERIFICATION_GUIDE.md) · [Security register](SECURITY_REGISTER.md) · [Product execution plan](PRODUCT_EXECUTION_PLAN.md)


### Mission 016 local decision

Keep the 0.1.7 launcher. XEN-A11Y-002 and XEN-STUDIO-002 retain the speech consistency requirement. XEN-REL-003 retains the exact desktop qualification gap. Under the OneDrive-backed fixture, the Download active-close attempt reported a settings-write denial and a separate Studio import reported an isolated worker preparation denial. Local temporary data passed Studio and active Download close. Preserve both environments and diagnose the failing Windows operations before promotion. [Qualification](../RELEASE_READINESS.md) · [Evidence](../QA_REPORT.md)


### Mission 017 local decision

Local use passed for frozen 0.1.13 on the owner's existing Surface Pro X. Both filesystem environments passed the tested workflows or controls. Keep the older unexplained Studio denial as compatibility follow-up and the instrumented firewall prompt as an external first-use check. XEN-A11Y-002 retains operation-specific evidence and external operator coverage. The owner's general observation and the exact candidate's app traces support local use. An absent Recap phrase alone carries no local block. [Release assessment](../RELEASE_READINESS.md) · [QA](../QA_REPORT.md)

## Mission 021B

The 0.1.17 development profile does not qualify for ordinary launch. For the 0.1.19 personal installation, evaluate the tested same-account isolation on its actual results. Keep separate-account and independent-device checks attached to external/private and later public qualification. Activation requires the owner’s distinct authorization.

The exact installed native Help action opened production Updates and displayed the unavailable status. Audio-on preview playback stopped at 0.02 seconds with no HTML media error. Muted playback advanced. The same result reproduced in frozen 0.1.17 using ordinary Windows known-folder paths and a disposable application profile. Independent Windows media playback of the verified MP4 opened the media and stayed at zero in both environments. This establishes a shared playback limitation in the tested environment and leaves its root cause open. Motion preview with mute, file audio, and complete exported audio/video decoding passed. The owner authorization request identifies this limitation. The guarded activation procedure still requires explicit authorization.

## Mission 021C

Owner-approved personal activation is complete for the exact 0.1.19 package. XEN-PLAY-001 remains open for a working alternate endpoint and complete playback acceptance. Authenticode, external standard-account and human accessibility controls remain open independently of local activation. [Outstanding verification](XEN_021C_OUTSTANDING_VERIFICATION.md)

## Mission 027 infrastructure and identity

XEN-INT-027-B/C gate connected development until Free eligibility, exact development identity, actual migration, RLS and native Auth tests are verified. An original preserved local build does not qualify Mission 027 identity. Candidate 0.1.34 is pending applicable verification. Signing, separate Windows ARM64 installer qualification, rollback, and physical accessibility gates remain in force. [Current report](XEN_MISSION_027_REPORT.md)

Mission 027B remains on hold for live mail, MFA, recovery, expanded session failure coverage, independent installer, signing, and physical accessibility. Positive native Auth, DPAPI restart and sign-out passed. The hosted migration, hosted RLS with synthetic sessions, and anonymous API denial passed. No 0.1.34 package was produced. [Qualification report](XEN_MISSION_027B_REPORT.md)
