# Security register

| Risk | Control and evidence | Remaining proof |
| --- | --- | --- |
| XEN-SEC-001 · Untrusted offline media | Development AppContainer with zero explicit capabilities, detached launch, child restriction, and job ownership. Selected files are copied from read-only handles and grants apply to owned snapshots only. | Clean profile, production lifecycle sign-off, and Windows Filtering Platform attribution for local timeouts. |
| XEN-SEC-002 · Downloader process authority | Authenticated public HTTPS proxy, pinned destinations, restricted FFmpeg protocols, job and stdio containment. | Separate OS-enforced network and file policy for yt-dlp/Deno. |
| XEN-SEC-003 · Tool supply chain | Offline package hashes and ARM64 headers, registry advisory checks, manual updates. | Runtime hash/signature verification, advisory-to-FFmpeg-build ancestry, and signed rollback. |
| XEN-SEC-004 · Storage exhaustion | Existing input sizes/decode limits, Windows job cancellation, owned work tree cleanup. | Hard storage quota for a faulty worker, real exhausted-volume test. |
| XEN-SEC-005 · Host publication authority | Broker rewrites trusted Studio file arguments into private staging. Host opens result without following the final reparse target and refuses hard links and overwrite. Existing export ledger verifies and publishes. | Independent Windows filesystem and race validation before release. |
| XEN-REL-004 · Crash ownership | Before resources are created, write a UUID-bound journal in the app-data store. Windows closes each owning Job Object on host termination. Startup derives the working tree and temporary profile from the exact journal ID. | Actual power-loss testing and orphan retry under injected cleanup/storage failures. |

Authoritative historical record is [SECURITY_AUDIT.md](../SECURITY_AUDIT.md).

## Mission 013 security disposition

XEN-SEC-001 has independent Windows job/token evidence inside the integrated worker and scoped TCP observations. Keep WFP rule attribution and clean-account replay open. XEN-SEC-005 has real junction, staging substitution and long Unicode path results. Keep protected symlink creation and the broader destination race matrix open. XEN-SEC-004 retains quota and disposable-volume fault validation. XEN-REL-004 has idempotent process interruption coverage, including partially applied grants. Resource identity mismatch preserves the ownership record for retry. XEN-SEC-003 retains launch-time provenance and authenticated update requirements. [Detailed results](../SECURITY_AUDIT.md)

## Mission 014 security disposition

XEN-SEC-001/005 gained reparse-checked handle grants and passing synthetic worker denies, no-clobber and junction checks. Shared immutable tool access remains a proposal and requires a lifetime, immutability and substitution design. XEN-SEC-004 and XEN-REL-002 retain disposable-volume and power-loss requirements. XEN-SEC-003 retains authenticated runtime identity and distribution verification. [Mission security audit](../SECURITY_AUDIT.md)

## Mission 021 signed local update boundary

Production identity is preserved. The test updater requires exact target, exact loopback URL, size limits, signature bound to new version and consent before invoking the installer. Production release metadata trust, HTTPS, signer custody and Authenticode remain commercial work.

## Mission 021B

Keep XEN-SEC-001 and XEN-SEC-005 attribution to the exact optimized installed binary and the AppContainer test suite. Check Windows child-process restriction, no network capabilities, scoped source grants, and fail-closed recovery. Production has no pilot key, loopback endpoint or public update transport.

## Mission 021C

Mission 021C validated installed integrity, ordinary AppContainer startup and copied-profile migration boundaries for XEN-SEC-001, XEN-SEC-003 and XEN-SEC-005. The native audio investigation makes no security or privilege changes.

## Mission 022 catalog boundary

The Library uses native folder selection, rechecks the canonical folder's Windows identity and each file's fingerprint, and passes only opaque catalog IDs through the Studio renderer. SQL statements bind input parameters. SQLite lives under the local app-data directory, with trusted schema disabled. Media continues through scoped read-only AppContainer operations and owned preview files. Personal collections and remote folders were outside QA scope. Catalog junction, offline and corrupt-store qualification remains tracked under XEN-LIB-003.

The locked rusqlite 0.43.0 and libsqlite3-sys 0.40.0 bundle SQLite 3.54.1. That local source version is later than the fixes in the checked SQLite and RustSec records. A complete dependency scan remains a release gate. [SQLite advisory notes](https://www.sqlite.org/cves.html) · [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0459)

## Mission 022B boundary evidence

A native folder selection and Studio handoff ran through the exact 0.1.20 executable with the AppContainer badge present. The 0.1.21 file registration and relink work preserves opaque IDs and rechecks a scoped Windows file identity. Catalog mutations and cache clearing use bound statements. Hashing identified the exact byte copy without changing either source. Pressing Add to Media Library on a completed Download routes to a native picker for the known completed path. No permission change or directory scan follows merely from Download completion.

Historical Windows Security attribution remains XEN-LIB-004. During ordinary 0.1.20 startup, no listener was observed and neither security event stream identified the earlier trigger. See the [report](XEN_MISSION_022B_REPORT.md) for process and profile details.

## Mission 022C

Header and single-frame reads use existing authorized operation-scoped AppContainer grants. SQLite migration uses bound parameters, transactional state, old-writer guards, and an integrity-verified rollback test. Thumbnail validation checks segment lengths and dimensions before exposing data URLs. Exact launch re-exposed XEN-LIB-004 without debug flags. The subsequent sample saw no inbound listener and did not attribute the trigger. [Threat model](XEN_MISSION_022C_ARCHITECTURE.md)

Automatic visible-file work in 0.1.23 uses the same native catalog ID validation, AppContainer, cache validation and finite worker controls. A real empty disposable catalog and the portable/resource manifest verified fixture isolation. [Security and profile evidence](XEN_MISSION_022C_GALLERY_REFINEMENT.md)

## Mission 022D

XEN-LIB-004 remains unattributed. Ordinary exact idle samples showed no listening socket. The dedicated QA comparator produced a loopback WebView2 listener, with no evidence that it caused the earlier prompt. Standard-user process event subscriptions were unavailable and queried event IDs returned no matches. Retain the prior exact copied-profile recurrences. [Process and network trace summary](XEN_MISSION_022D_REPORT.md#f-network-and-process-evidence)

## Mission 023

XEN-LIB-004 remains open. Exact ordinary startup did not reveal a listener in the sampled window. The instrumented test explicitly exposed a loopback-only diagnostic listener. Existing AppContainer controls, source integrity, typed edit commands and verified no-overwrite publication passed their applicable regression lanes. [Evidence](XEN_MISSION_023_REPORT.md#v-security-and-windows-prompt)

## Mission 024

Ordinary frozen 0.1.25 sampling showed no listening endpoint. The explicitly instrumented QA launch had an intentional WebView2 loopback listener. Keep XEN-LIB-004 unattributed. Source grants, bounded audio metadata and derivative jobs, AppContainer, identity checks and verified no-overwrite export remain in use. [Audio threat model](XEN_MISSION_024_ARCHITECTURE.md#security-and-recovery)

## Mission 024B

Voice benchmark packs and executable fixtures stay in development-owned storage. The only XEN process-boundary change is a test-only route using an existing no-capability AppContainer. A production voice route requires separately verified input scoping, output bounds, and durable cancellation cleanup. [Voice record](XEN_MISSION_024B_REPORT.md)

## Mission 025 local media processing

The broker verifies all optional ASR pack hashes and stages bounded inputs for a fixed native ARM64 worker. Subtitle and title text remain data in a generated subtitle file. Logo inputs use the existing still-image verification path. Archive fixtures and transcript results stay in the private development lane. Host sandbox and commercial rights qualifications remain separate release gates. See the [Mission 025 report](XEN_MISSION_025_REPORT.md) for evidence and outstanding checks.

## Mission 025B transcribed production boundary

The selected file and production timeline use existing user media grants and isolated FFmpeg. Staged PCM windows have an exact format and size budget. The current pinned worker returns structured segment data. Missing or malformed batches fail the job. Out-of-source timing yields unplaced text for review. Existing project captions remain untouched when placement validation fails. XEN-LIB-004, independent installer qualification and external distribution gates retain their status. [Architecture and limits](XEN_MISSION_025B_ARCHITECTURE.md)

## Mission 026 local worker observations

A closed-field 32-entry session ring records worker outcomes from the existing Windows process boundary. Collection contention drops an event while preserving process cleanup. No path, argument, raw diagnostic, transcript, secret or external transmission enters the diagnostic model. No runtime dependencies were added and upstream research scripts were not run. [Threat boundaries and rollback](XEN_MISSION_026_ARCHITECTURE.md#observation-failure-classification-and-recovery)

## Mission 026B project and portable data

Validate external project and portable input before publication. Use native local selection and fixed paths for extracted items. Bind artifact catalog records to the verified file identity, and track diagnostics using categorical values only. [Trust boundaries and verification](XEN_MISSION_026B_ARCHITECTURE.md#threat-model-and-release-gates)

## Mission 026C typed package boundaries

Validate indexed dependency kinds and Windows identities before reusing import-owned sources. Keep imported packages and templates incapable of specifying output paths or invoking code. Retain source integrity, package and manifest bounds, native selections, AppContainer and redacted diagnostics. [Architecture](XEN_MISSION_026C_ARCHITECTURE.md)

## Mission 027 infrastructure scope

XEN-INT-027-A tracks authorized GitHub identity, private visibility and audited source-only transfer. XEN-INT-027-B tracks independent Supabase identity, zero-cost quota and scoped engineering access. XEN-INT-027-C tracks native credential handling, live session lifecycle and server authorization. Existing unrelated services are explicitly outside scope. [Verification evidence](XEN_MISSION_027_REPORT.md)

XEN-INT-027B-MIGRATION awaits an authenticated exact-target migration and matched ledger. XEN-INT-027B-LIVE awaits real hosted authorization and desktop Auth. Native wrong-project configuration rejection and migration driver/ledger atomicity are covered by the new draft. [Security and verification evidence](XEN_MISSION_027B_REPORT.md)

XEN-INT-027B-MIGRATION is verified and closed. XEN-INT-027B-LIVE records hosted catalog, effective RLS using synthetic claims, and anonymous Data API denial. Provider-issued desktop sign-in, profile separation, refresh after restart and online sign-out passed. Mailbox and actual MFA enrollment remain open. The provider-link parser pins the exact origin and purpose and discards user-supplied redirect destinations. [Current report](XEN_MISSION_027B_REPORT.md)

The 027B public Rust advisory scan checked 505 crates.io lockfile entries. Six matching versions were absent from the Windows ARM64 installed normal/build graph. The remaining package, cookie 0.18.2, has a Unix fork condition and the published advisory excludes Windows. Preserve the receipt and reassess these findings if platform support changes. [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0594.html)
