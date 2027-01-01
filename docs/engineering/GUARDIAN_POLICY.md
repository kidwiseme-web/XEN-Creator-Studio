# Permanent Guardian coverage and regression policy

Each subsystem owns its operation-specific deadline, bounds, cancellation and recovery. Guardian observes validated outcomes and preserves the enforcement boundary. Fixed local session storage never performs recovery or blocks the worker. Every new subsystem must record its capability, trust boundary, validation contract, cancellation and limits, evidence, operations owner, and failure/recovery treatment. Existing protective decisions and unresolved tests are carried forward from the [Mission 026 inventory](XEN_MISSION_026_ARCHITECTURE.md).

| Subsystem | Main risks and safeguards | Diagnosis and verification | Requirement |
| --- | --- | --- | --- |
| App lifecycle | Prevent worker leakage at close. Use existing close and queue recovery rather than a separate supervisor. | Ordinary open/close sampled. Whole-process watchdog deferred. | XEN-GUARD-001 |
| Download | Typed transfer work, proxy restrictions, bounded progress/cancel and verify-before-publish. | Shared terminal worker outcomes and prior queue/recovery record. | XEN-GUARD-002 |
| Media Library | Keep ingest and SQLite bounded. Preserve user ownership, cancellation and transaction reconciliation. | Prior native Library matrix. Surface audio and historical prompt still open. | XEN-GUARD-001 |
| Inspection and thumbnails | Use verified isolated workers, capped frame/metadata work, existing cancellation and owned cache. | Media inspection exact replay from Mission 026. Thumbnail coverage follows Library evidence. | XEN-GUARD-002 |
| Preview and playback | Match owned preview IDs and byte ranges. Separate decoder success from device playback and audio endpoint. | Prior recovery tests. Human playback and device A/V remain open. | XEN-PLAY-001 |
| Studio and timeline | Validate edit operations, ordered clip IDs and timing before updating local state. Preserve history and source grants. | ARM64 timeline regression lanes plus templates matrix. | XEN-PROJ-005 |
| Audio mixing | Typed samples, duration, source identities, gain bounds, cancellation and render verification. | Existing test audio markers and independent decode. | XEN-TPL-002 |
| Voice and speech recognition | Optional verified packs, bounded initialization and inference, placement controls and typed progress/cancellation. | Prior qualified Piper and 025B native worker lanes. Recognition accuracy and rights gates remain. | XEN-GUARD-002 |
| Captions and transitions | Validate timing, stale provenance and project source. Frame normalization and safe filter argument construction stay native. | Prior finishing lanes. Overlapping transition remains research. | XEN-TPL-001 |
| Motion Engine | Keep original experiment isolated. Bound program frames and asset inputs. Prevent arbitrary code in product rendering. | Prior byte-identical 30-second experiment and controlled cancel. | XEN-MOTION-001 |
| Rendering | AppContainer, Job Object, independent output checks and atomic no-overwrite publication. | Staging/journal recovery plus exact decoded outputs. | XEN-GUARD-002 |
| Project persistence | Typed schemas, identity check, atomic writes, named and latest-save snapshots. Return error on a failed write or checkpoint. | Local project data terminal observations and history tests. | XEN-PROJ-003 |
| Project import and export | Native grants, bounded package parser, hash, content validation, staging and cancellation. | Portable validation outcomes. Reparse and interrupted import remain distinct gates. | XEN-PROJ-004 |
| Templates | Versioned typed built-ins, clip count/length and existing editor capabilities. No auto-launch of workers on template choice. | ARM64 native validation and independent render matrix. | XEN-TPL-001 |
| Artifact registry | Accept verified publications only, bind exact file identity before recording, cap local catalog. | Typed catalog outcome and local identity validation. | XEN-ART-001 |
| Model management | Check runtime/model availability and identity. No automatic model download or remote scripts. | Worker receipts and existing optional-pack qualification. | XEN-GUARD-001 |
| Updates | Preserve signed metadata validation and owner authority to stage/apply. | Prior unsigned development gate, independent production update infrastructure pending. | XEN-GUARD-001 |
| Future Authentication and Administration | Require immutable identity, scoped access, audited privileged actions and secure recovery. | Architecture only. Server-side authorization and enforcement tests required. | XEN-INT-001 |
| Future Bots, Skills, Plugins and Connectors | Explicit permission and capability scope, input limits, isolated execution, deadlines and revocation. | Architecture only. Require deny-path and authorized-flow evidence. | XEN-INT-001 |
| Future Workflows, Scheduled operations and External providers | Bounded retries, recoverable ownership state, audience and egress controls and explicit cancel. | Architecture only. Require per-operation resource and privacy proof. | XEN-INT-001 |
| Future Creative Intelligence | Typed production suggestions, source authorization and visible review before execution. | Architecture only. No generated code or publication authority by implication. | XEN-INT-001 |

## Permanent performance gate

Record exact artifact hash, device and OS, fixture digest, cache/profile differences, startup order, process boundaries, sample count, median, range and failures. Compare similar workloads with an alternating build order when practical. Measure window creation separately from paint, frontend readiness and workspace readiness. Run ordinary startup separately from loopback instrumentation. Report memory process scope and Windows endpoint sampling limits. For editor, Library, preview, model, rendering, save/import, templates, artifact registration and recovery, retain fixture-specific elapsed time and correctness receipts. A measured deviation calls for a focused replay or explanation before promotion. An isolated sample is insufficient to ascribe cause. No universal limit is implied by a single Surface run. Fix regressions without relaxing integrity, permission checks or accessibility.

The [0.1.28 versus 0.1.29 measurements](XEN_MISSION_026_REPORT.md#alternating-launch-order-follow-up) are the first startup baseline. Native Guardian uses static ring initialization and the prior Settings view invokes it on demand. Source evidence identifies no startup scan or listener from Guardian. It cannot distinguish Windows scheduling, cache or WebView2 variability. Separately record fresh ordinary startup and instrumented browser timings for new qualification work.

## Mission 026C protections

The [026C architecture](XEN_MISSION_026C_ARCHITECTURE.md#guardian-and-boundaries) adds package dependency maps and source receipts, bounded private-data-free templates, typed artifact publication, and local visual and capability registries. Keep file, type, size and identity checks at the native decision boundary. The package import receipt can reconnect its validated local dependency, while project edits and external references retain explicit user authorization. Use deadlines for existing media workers and cancellation points for large copies. Keep pure validation and static registry lookup free of timers and background work. Preserve both ordinary and instrumented startup evidence and distinguish window creation, interactive use and physical playback.

## Mission 027 infrastructure verification

Use the [infrastructure registry](INFRASTRUCTURE_REGISTRY.md) before implementing or qualifying connected subsystems. Engineering operations and application identity have separate verification boundaries. Require exact target identity, scoped access, redacted receipts and bounded recovery. Treat wrong targets, unverified billing and incomplete writes as closed gates. The desktop identity path observes native outcomes through the existing Guardian. The registry records which safeguards and recovery paths still require live evidence.

## Permanent external resource authorization

Verify resource identity, purpose, project relationship, environment, owner authorization, scope, classification, financial exposure, security controls and recovery before any external write, reuse or deletion. Keep observed discovery results distinct from authority. Use only the exact registered target. Ambiguous identity or financial exposure closes the gate. [Infrastructure registry](INFRASTRUCTURE_REGISTRY.md)

Mission 027B adds exact development-host enforcement and verifies the redacted local identity outcome. The migration route checks the expected SHA-256, certificate, project reference and history. On an uncertain write, inspect the ledger and catalog before retrying. [027B evidence](XEN_MISSION_027B_REPORT.md)

The guarded Mission 027B migration lane validates successful CLI exit, structured stdout, exact one-version history and a matching migration-only dry run independently. Status stderr cannot approve or reject a migration. An uncertain write requires exact ledger and catalog reconciliation before retry. [Verified recovery](XEN_MISSION_027B_CHECKPOINT.md#migration-history-correction)

The 027B hosted ledger and catalog now match the guarded migration receipt. The scoped rollback test and anonymous API denials corroborate database enforcement. Configured ARM64 desktop rejection generated a redacted Guardian event. Hosted sign-in, saved session resume and current-device sign-out also passed in the current ARM64 build. Guardian export after positive Auth, live enrollment and disruption observation remain open. [Guardian and watchdog evidence](XEN_MISSION_027B_CHECKPOINT.md#hosted-migration-and-identity-continuation)
