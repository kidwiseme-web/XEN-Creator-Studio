# Mission 026B A–Z engineering qualification

## A. Executive summary

Projects, built-in production templates, checkpoint history, portable video projects, and verified MP4 artifacts are integrated into the local Studio architecture. The 51 default native tests, separate package round trip, interrupted project save and six production cases passed. Release validation is development-only. Sections below separate standalone native evidence from exact desktop acceptance.

## B. Archive and inherited requirements

Archived [Mission 026B](../missions/MISSION_026B.md) by SHA-256 `1933A7D9618ADBA913045092805595E3A1B3B682AC4EBB94D1423A350D42837D` on branch `codex/xen-mission-026b`. All 171 inherited requirement rows and the later IDs remain. The authoritative 4+15 wording remains outstanding.

## C. Protected releases

The installed 0.1.19 executable and settings matched their recorded hashes at intake. All ten entries for each of frozen 0.1.27, 0.1.28 and 0.1.29 matched. No installer activation, owner project fixture, Windows account, or production publication was part of this work. [0.1.29 integrity](../../.toolchain/mission-026/candidate/0.1.29/integrity.json)

## D. Original Mission 026 scope

Guardian, startup, project integrity and research were explicit in Mission 026. The professional dashboard, production templates and artifact workspace are expanded product scope in 026B. The matrix records implementation, evidence, status, priority and the next assigned phase. [Completion matrix](XEN_MISSION_026B_COMPLETION_MATRIX.md)

## E. Project architecture

Existing Studio serialization remains the composition authority. A typed schema 7 adds the template origin and timing override with compatibility readers for earlier projects. The app keeps UUIDs for catalog entries and retains identity across a verified save. External file rename and cross-profile catalog migration remain open. [Project schema and trust boundaries](XEN_MISSION_026B_ARCHITECTURE.md)

## F. Projects dashboard

The list shows explicit native open/save activity, favorite state, description, duration, clip count, recency, file identity and location. Search and sorting use real catalog records. Catalog-only removal leaves the file available on disk. Native Unicode persistence is verified. The seeded desktop replay checked populated Unicode project search and metadata editing.

## G. Duplication

The native copy uses the existing no-overwrite save routine and allocates a new catalog identity. Sources stay linked by reference. The original and the copy serialize independently. The native catalog regression modified and saved one file while verifying the copy preserved its prior format. A separate isolated test duplicated, edited, saved, reopened and exported both project versions. The original decoded at 2.000 seconds and 47,925 bytes. The edited copy decoded at 1.000 second and 21,958 bytes. Both published identities and project associations were verified, and the source bytes remained unchanged. The native Save As picker remains an independent desktop gate. [Duplicate export](../../.toolchain/mission-026b/duplicate-export.log)

## H. Project versions and recovery

Each verified manual save refreshes one bounded recovery copy when the composition changes. Up to 16 named checkpoints are retained per project. A restore revalidates and writes a new file. Native tests checked corruption detection, historical content across later saves and process termination before and after atomic save publication. Recovery of uncommitted edits and power-loss qualification remain open. [Interrupted save](../../.toolchain/mission-026b/interrupted-project-save.log)

## I. Portability

The existing linked project preserves configuration and source identities. Portable .xenpack v1 includes linked video sources and inline project settings. It is bounded and uncompressed with numbered asset entries, a strict manifest, fresh read-only handles and per-asset SHA-256. Native round-trip testing recovered an abandoned import staging folder, published into app-owned storage, reopened the copied source and independently decoded a 60-frame render. An already canceled transfer left no staged or extra published import. Separate narration, audio, logos and image card packaging remain pending. [Native package round trip](../../.toolchain/mission-026b/package-round-trip.log)

## J. Missing sources

Existing per-source identity checks and explicit Windows selection remain in force. Studio reports unlinked video, audio, logo and intro/outro media and keeps their saved references for relink. Unavailable assets do not authorize an automatic search. Native package qualification verified the new copy’s identity and relink. Full native-picker acceptance and end-to-end per-category export remain open.

## K. Template model

A versioned built-in plan persists clip order, expected frame counts, format, starting caption style and mix levels. It uses the existing editor and renderer. A count or timing mismatch requires trim or the explicit choice to export the current edit. The timeline does not silently pad or shorten user files. [Template schema](XEN_MISSION_026B_ARCHITECTURE.md#template-and-presets)

## L. Initial templates

Quick Short and Rapid Short are vertical. One-Minute Story, Extended Story, Cinematic Production and Rapid Cinematic Production are widescreen. The plans require 3, 5, 6, 9, 12 and 20 slots respectively and expose their target duration and suggested production roles.

## M. Instantiation and custom templates

The native test created, saved, reopened and independently mutated all six built-ins. The qualification matrix filled them with synthetic clips and rendered the normal production path. Arbitrary template import and reusable user-authored template export remain pending.

## N. Branding, captions, voice, audio and export

Templates set a supported format and captions style, initialize actual audio mix levels, and identify title and logo roles. Current Studio controls continue to edit captions, authorized logos, title, transitions, and mix. Independent custom branding and voice preset catalogs remain open. The voice model stays optional. Passing with a staged synthetic narration fixture does not expand commercial redistribution rights.

## O. Artifact lifecycle

The registry binds the exact verified staged identity to the published output and records it only after successful publication. It tracks missing or changed files and previous project revisions. Registration failures are separately reported while the verified output remains on disk. Non-MP4 registries and recovery after the publication/catalog boundary remain open.

## P. Artifact browsing and provenance

The Projects artifact view supports search, creation order, format, integrity, project association, path, open, reveal and catalog-only removal. The digest represents the rendered composition revision. No transcript or script text is copied into diagnostics. Native catalog tests verified deduplication, changed provenance and missing status. The seeded artifact workspace passed identity and project-association checks. Native file launch and GUI publication acceptance remain separate.

## Q. Guardian coverage

Guardian remains a permanent architectural requirement. The coverage matrix identifies the binding protections for all existing and future surfaces. Authentication, administration and automation are design-stage rows. [Permanent policy](GUARDIAN_POLICY.md)

## R. Watchdogs and diagnostics

The shared fixed ring covers bounded project save, artifact registration and portable package validation alongside existing worker outcomes. The schema carries only categorical data and elapsed time. No new polling, retries or listener are required. Native tests passed deadline, diagnostic contention, nested cancellation and recovery cases. [ARM64 regressions](../../.toolchain/mission-026b/native-regressions.log)

## S. Startup variability

Mission 026 observed medians of 400 and 480.5 ms across six alternating pairs. Different pairs changed direction. Guardian’s preallocated static ring and manual snapshot have no startup-owned catalog or worker scan. The new catalog objects keep paths in memory until invoked. That narrows the examined Guardian startup hypotheses. It does not establish a cause for the difference between builds. Measure ordinary window readiness separately from browser startup timing.

## T. Performance regression governance

The permanent policy defines comparable builds, repeat samples, accuracy and privacy gates, CPU/memory scope, exact hashes, and documentation for significant variance. Startup, UI and production-path measurements are independent signals. [Performance policy](GUARDIAN_POLICY.md#permanent-performance-gate)

## U. Motion Engine

The verified original Motion prototype, two identical renders, cancellation, and separate crossfade experiment remain as research. Production overlap still requires a shared frames/samples policy, caption anchors, and validation across heterogeneous sources. No new portable engine, dependency or script execution surface was added. [Motion evidence](XEN_MISSION_026_REPORT.md#p-motion-engine)

## V. Independent production verification

The matrix instantiated each actual built-in before assigning authorized, generated fixture video. It verified exact output dimensions, decoded frames, stereo AAC at 48 kHz, decoded PCM count, marker ordering, mixed audio levels, narration match and unchanged source SHA-256. The source is synthetic. Human playback remains a separate qualification. The first test invocation stopped because the fixture did not set the AppContainer enable flag. A corrected isolated invocation completed all six rows. [Native production matrix](../../.toolchain/mission-026b/templates-production-isolated.log)

| Template | Clips | Runtime | Frames | PCM samples per channel | Resolution | Verify/publish pipeline |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| Quick Short | 3 | 30 s | 900 | 1,440,000 | 1080×1920 | 15.630 s |
| Rapid Short | 5 | 30 s | 900 | 1,440,000 | 1080×1920 | 20.609 s |
| One-Minute Story | 6 | 60 s | 1,800 | 2,880,000 | 1920×1080 | 38.630 s |
| Extended Story | 9 | 90 s | 2,700 | 4,320,000 | 1920×1080 | 56.398 s |
| Cinematic Production | 12 | 120 s | 3,600 | 5,760,000 | 1920×1080 | 93.001 s |
| Rapid Cinematic Production | 20 | 120 s | 3,600 | 5,760,000 | 1920×1080 | 66.796 s |

## W. Picker, playback and accessibility

Light, Dark, Auto, and the existing native menus remain. The desktop replay uses an isolated WebView2 and disposable catalog, with an ordinary launch checked separately. Physical keyboard, touch, completion of native pickers, action-specific Narrator, audible playback, and device A/V remain outstanding. [Human verification](HUMAN_VERIFICATION_GUIDE.md)

## X. Security and privacy

Selecting a project grants access to that file. Referenced external assets require their own authorization. The package cannot nominate extraction paths, executable entries or commands. URI dispatch, model and worker restrictions stay in place. AppContainer is required for package probing. Owner data is excluded from all fixtures, which use separate profiles. Historical Windows security prompt attribution remains unresolved under XEN-LIB-004.

## Y. ARM64 candidate

0.1.30 is the frozen unsigned ARM64 development candidate. Both desktop replays matched its executable hash. See the closeout receipts for artifact hashes and benchmarks. Independent activation gates remain open.

## Z. Remaining gates and handoff

The project and artifact implementation is suitable for continuing local engineering and isolated validation. Self-contained audio and graphics, user templates, broader provenance and complete desktop workflows remain outstanding. Separate-session installer upgrade/rollback, native picker, Narrator, physical accessibility, playback, signing, model licensing, public update service and commercialization remain release gates. The architectural handoff preserves local access without an account and requires explicit ownership, permission and consent for future transfer. Mission 027 was not started. [Architecture handoff](XEN_MISSION_026B_ARCHITECTURE.md#authentication-handoff)

## Closeout receipts

- The unsigned native ARM64 0.1.30 executable passed the clean desktop replay. It verified six accessible template choices, a real isolated Media Library import, correct Quick Short presets, explicit duration variance, package size estimate and Guardian refresh focus. Ordinary startup reached a window in 521 ms and closed normally. The isolated WebView2 reported 301.6 ms to DOMContentLoaded. First contentful paint was unavailable. The automation detected UI at 3,288 ms, which includes harness overhead. [Native replay](../../.toolchain/mission-026b/desktop-20261126-111147/replay.json) · [Templates screenshot](../../.toolchain/mission-026b/desktop-20261126-111147/production-templates.png) · [Studio clip plan screenshot](../../.toolchain/mission-026b/desktop-20261126-111147/studio-clip-plan.png)
- The separately seeded, exact frozen desktop replay verified case-insensitive Unicode search, project display name editing, a verified artifact and its project association, and loading a schema-2 project with explicit relink status. The project and artifact were synthetic fixtures in disposable app data. [Replay checks](../../.toolchain/mission-026b/desktop-20261126-111418/desktop.json) · [Exact frozen identity](../../.toolchain/mission-026b/desktop-20261126-111418/replay.json) · [Projects screenshot](../../.toolchain/mission-026b/desktop-20261126-111418/projects-unicode.png) · [Artifacts screenshot](../../.toolchain/mission-026b/desktop-20261126-111418/artifact-catalog.png)
- The 11-entry frozen manifest rehashed byte for byte. The tested executable is `F8205881DE833B8A5D419192FEAD874A612ACA755E25C5EEDF37A36F51961894`. Setup is `F6D9B8E02788CF38CB0DEF30ECC937EEFEC19D77A6D44CDBE2F0F4212281D926`. Windows reported the setup unsigned, and it was never launched. [Manifest](../../.toolchain/mission-026b/candidate/0.1.30/integrity.json) · [Build receipt](../../.toolchain/mission-026b/package.log)
- Rehashed installed 0.1.19 and its live settings. All 91 entries across the nine available frozen manifests from 0.1.22 through 0.1.30 matched. Both preserved original Motion outputs still matched their identical recorded hash. [Historical integrity](../../.toolchain/mission-026b/historical-integrity.json) Checked that the live profile gained no project catalog, history directory or imported package. Source hashes remained unchanged in the native production tests.
- The standalone ARM64 AppContainer test passed with generated local media. It exercised allowed probe, thumbnail and preview publication, denied out-of-scope fixture access and forced-exit cleanup. The external network check remained outside this run. The exact worker-interruption replay passed after providing its required synthetic fixture path. [Worker isolation](../../.toolchain/mission-026b/worker-isolation.log) · [Interrupted worker](../../.toolchain/mission-026b/interrupted-worker-qualified.log)

### Four alternating ordinary pairs

Every process closed normally. The main app process had no network endpoint at the sample. The ranges include scheduling and filesystem variation, profile creation was fresh for each run, the harness polled the main window every 60 ms, and the CPU and memory samples exclude WebView2 children. The candidate's two runs when it launched first took 865 and 2,277 ms. When it launched second, its runs took 316 and 389 ms. The 0.1.29 runs varied less in this sample. This establishes a measured startup difference with an unresolved cause. Full readiness, WebView2 paint and cold-system timing remain unmeasured. [Raw Surface Pro X comparison](../../.toolchain/mission-026b/balanced-ordinary-launch.json)

| Metric, median (range) | Frozen 0.1.29 | Frozen 0.1.30 |
| --- | ---: | ---: |
| Window ready (ms) | 350.0 (207.0–490.0) | 627.0 (316.0–2277.0) |
| Normal close (ms) | 567.5 (474.0–624.0) | 641.0 (638.0–693.0) |
| Idle CPU in 3 s (ms) | 0.0 (0.0–15.6) | 15.6 (15.6–15.6) |
| Main process working set (MiB) | 33.2 (31.5–34.3) | 34.1 (33.0–34.3) |

### Reused-profile follow-up

A separate sequence alternated four launch pairs. The first pair opened new profiles and reached the window in 667 ms for 0.1.29 and 644 ms for 0.1.30. Each build then reused its own application and WebView2 data for three further pairs. Median window time was 181 ms (44–195) for 0.1.29 and 36 ms (31–128) for 0.1.30. All eight processes closed normally. The smaller reused-profile times and reversal of the initial median difference show that the measured difference is sensitive to launch conditions. These samples leave the cause of the 2,277 ms fresh-profile outlier and the original 0.1.28-to-0.1.29 difference unresolved. [Raw reused-profile runs](../../.toolchain/mission-026b/warm-profile-launch.json)
