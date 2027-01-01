# Mission 022D consolidation and release qualification

## A. Executive summary

The Media Library is ready for continued development and evaluation on frozen ARM64 0.1.23. The installed owner release remains 0.1.19. Release promotion and production qualification remain open. This mission changes continuity and qualification records only. It leaves the Media Library architecture and frozen binaries intact.

## B. Active and frozen integrity

The installed 0.1.19 executable SHA-256 is `07CF1AA3533E0B2C3C686A252CAAE6B5D1C667FD1FDCFA3C24675A17123A5FAC`. The owner settings SHA-256 is `5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99`. The baseline checks bracketed the test runs. The live profile contained no Media Library SQLite database. Earlier rollback locations remain in the [activation record](XEN_021C_RELEASE_RECORD.md).

The ten files in the frozen 0.1.23 integrity inventory matched. Its installer SHA-256 is `ED71C8D3E1923AAD605D7384D814E64E26FE1369EF25FC7949134B9C037F2C8A`. Its ARM64 executable SHA-256 is `6D74E6C276CB3A483B0D715C796448F5963F3C17B5E8698ACF1BFBC1FA85C791`. The freeze is under `.toolchain/mission-022c-refinement/candidate/0.1.23`. Its portable payload is the executable, four tools and three notices. The install package remains unsigned. The 0.1.20, 0.1.21 and 0.1.22 installer and executable pairs also matched their six recorded hashes. Earlier freezes and backups are retained in their original locations.

## C. Continuity and fixture isolation

Mission 022D is archived byte for byte with SHA-256 `D613EDF79F255D3F1A67E7AC2A17925CACE1ADF84E9B239D0983C789EE74ABA6`. The archived consolidated 022C text matches its source attachment at `E3E65AA83FAF8B4E622A9610A7F9F0F8904D3418515E8D2BCA95689E6FDB6BE7`. The 171 inherited stable requirements, 79 earlier Library IDs and 26 022C IDs remain in the original records. The original standalone 022 execution prompt and the authoritative owner wording of 4+15 remain unavailable. [Mission archive](../missions/MISSION_INDEX.md) · [Master inventory](XEN_MASTER_PRODUCT_REQUIREMENTS.md) · [Completion matrix](XEN_MISSION_022_COMPLETION_MATRIX.md)

A read-only query of the recorded disposable screenshot catalog confirmed Café clips and 短編レビュー. The recorded fixture catalog stayed unchanged when copied for replay. The verified frozen inventory contains no seeded catalog or QA media. The previous exact fresh-workspace check found zero rows across the seven core tables before import, and the payload bytes still match. English remains the default with `lang="en"`. Existing canonical-equivalent Unicode search and original international names remain supported. [Profile and package evidence](XEN_MISSION_022C_GALLERY_REFINEMENT.md)

## D. Media Library acceptance

| Scope | Consolidated state | Evidence and remaining checks |
| --- | --- | --- |
| Single and multiple-file import | Verified in distinct exact replay lanes | The 0.1.21 native picker indexed two generated files. Exact 0.1.23 single-file import automatically produced details and a JPEG. The native picker scopes both paths. |
| Folder import, recursion, rescan | Partially verified | Prior scoped folder selection and recursive indexing passed. Changes since the last scan, unavailable branches, cancellation and retry have native coverage. Exact long paths, case aliases, ACL and removable-source scenarios remain. |
| Metadata and thumbnails | Verified for the exercised paths | Separate FFprobe and bounded single-frame JPEG through AppContainer. Exact 0.1.23 automatically processed an imported video and generated a JPEG with zero proxies. Other media and concurrency cases remain tracked. |
| Multiple memberships and Unicode | Verified for the exercised paths | Native membership lifecycle and migration, exact assignment and reopen, and exact composed/decomposed search passed. Broader locale coverage remains open. |
| Tags, favorites, display names | Partially verified | Exact tags and display names survived catalog replay. Favorites have native migration coverage. Dedicated bulk tag rename/remove and expanded exact preference continuity remain open. |
| Search, filters and sorting | Partially verified | Basic Unicode search and the exact control surface passed. Combined duration, date, resolution and availability across representative rows remains open. |
| Duplicate detection | Partially verified | Exact byte-copy detection and cache reuse passed. Retain same-size mismatch, hard-link and changed-source coverage separately. |
| Missing originals and relink | Partially verified | Native identity-matched same-volume relink and replacement refusal passed. Hash-backed cross-volume relink, exact UI relink, cloud placeholders and aliases remain separate open checks. |
| Grid, List and preferences | Partially verified | Both layouts rendered and the collection dialog restored trigger focus on Escape. Persistent defaults and view selection are implemented. Narrow and forced-colors, physical input and Narrator remain separate. |
| Cache, cancel and crash recovery | Partially verified | Stamped JPEG and hash entries, transactional eviction, corruption rejection at the tested layer, SQLite process-loss reopen, interrupted scan retry. Exact cache limit stress, operation-specific process-loss and measured cancel-to-idle remain open. |
| Concurrent operations | Partially verified | Browse/search during a writer returned committed state. Automatic work yields to foreground work. Combined active Download, export and analysis resource matrix remains open. |
| Studio and Download | Partially verified | Exact Library-to-Studio isolated export passed with three clips and unchanged sources. Prior exact completion-history handoff and native Download integration passed. Exact combined active lanes remain open. |
| Source integrity and security | Partially verified | Opaque IDs, native consent, source fingerprint checks, AppContainer and source SHA-256 preservation in exercised paths. Retain format and path expansion, exact Download networking and Windows prompt attribution as separate checks. |

## E. Windows Security investigation

A pre-launch sampler validated executable and tool hashes, recorded process IDs, parent IDs, paths, SHA-256, observed command lines and creation times, and sampled TCP/UDP tables through shutdown. Use the process records for parent IDs. The launch metadata in the first trace records the tracing shell in its parent field even in the Node-spawned arm. The Windows network category was Public. The standard-user WMI process trace subscriptions returned Call cancelled or Access denied. Post-run Security filtering for 5152–5159 and Windows Firewall filtering for 2004–2006 and 2033 returned no matching events. Polling can miss short-lived processes and endpoints. The sample window did not include an active authorized Download operation.

## F. Network and process evidence

| Scenario | Verified observation |
| --- | --- |
| Ordinary fresh startup | Exact 0.1.23 with separate user folders and WebView2 storage. Main window observed in 1,367 ms, including instrumentation overhead. Outbound TCP/443 was associated with a WebView2 utility child. No listener or bound UDP endpoint was observed in 20 snapshots. Normal close exited 0. Catalog remained absent while the app stayed in Download. |
| Ordinary copied startup | Exact candidate with a copy of the known disposable Library database and fresh WebView2 storage. Window observed in 448 ms. Twenty snapshots recorded no related endpoint. Normal close exited 0. |
| QA startup comparator | The startup portion of the existing desktop test pattern was reproduced in a dedicated harness. A Node process reserved a loopback port, closed the reservation, and launched exact 0.1.23 with explicit WebView2 debug flags. WebView2 PID 23184 listened on 127.0.0.1:62011. No externally bound socket was observed. The app closed after a normal request. The wrapper did not obtain a numeric exit code. The existing integration fixture server and unrelated full regression suite were outside this comparison. |
| Ordinary Library navigation attempt | The exact copied-profile window and its Media Library control were observed. Input targeting and subsequent window capture did not confirm a completed navigation. The first close request was rejected. A later normal close of the path- and hash-verified disposable process completed. No listener was sampled. |
| QA Library and playback | Loopback-only test instrumentation loaded the four copied QA rows. The Media Library loaded in 326 ms including harness polling. A temporary FFmpeg process was observed during explicit preview preparation. WebView2 PID 21072 owned the loopback listener on 127.0.0.1:64640 and outbound HTTPS. No external listener or bound UDP endpoint was sampled. The normal close request was accepted and exit was observed, with the numeric exit status unavailable. |

No PickerHost process or correlated firewall or Security event was captured in these runs. The visual observation was incomplete across scenarios, so the evidence cannot establish absence at every moment. The earlier ordinary copied-profile recurrences on 0.1.22 and 0.1.23 remain the positive prompt evidence. A transient application or WebView2 listener, retained prompt state, and a different process or administrative event remain hypotheses. The recorded outbound HTTPS is insufficient for inbound-prompt attribution. The app's authenticated Download listener is separately gated by the job path and binds IPv4 loopback. Ordinary launch stripped process-scoped QA flags. No firewall exception, permission grant, AppContainer change or system security change was made. A future independently authorized diagnostic should correlate the prompt with the active process, local binding and Windows event at appearance. This report gives no recommendation to enable extra auditing or alter rules on the owner system.

[Idle trace](../../.toolchain/mission-022d/idle-startup.ndjson) · [Ordinary workspace attempt](../../.toolchain/mission-022d/ordinary-workspace-attempt.ndjson) · [QA workspace trace](../../.toolchain/mission-022d/qa-workspace.ndjson) · [Prior exact prompt observations](XEN_MISSION_022C_GALLERY_REFINEMENT.md)

## G. Remaining application defects and verification

XEN-LIB-004 remains an intermittent security UX blocker with an unconfirmed cause. XEN-PLAY-001 remains intermittent with prior native evidence. This mission identified no demonstrated application code defect requiring a new version. Incomplete acceptance cases in the table above remain open. The stable backlog continues to distinguish functional, security and human verification gates. [Backlog](MASTER_BACKLOG.md) · [Security register](SECURITY_REGISTER.md)

## H. Performance

The same-size 1,182 × 820 comparison moved the gallery approximately 344 pixels up, increasing fully visible media cards from one to four. Automatic details and JPEG creation without a proxy remain verified in the identical 0.1.23 executable. The previous controlled native measurements cover generated videos and are single paired runs on this Surface Pro X.

| Actual video | Header | Direct JPEG | Explicit owned proxy including header and timing |
| --- | ---: | ---: | ---: |
| 6 s landscape | 721 ms | 770 ms | 3,060 ms |
| 10 s portrait with audio | 767 ms | 759 ms | 3,144 ms |
| 30 s square | 699 ms | 748 ms | 3,408 ms |

Four actual generated videos registered in 51 ms in a separate native run. The synthetic 100, 1,000 and 10,000-row stages recorded 68, 765 and 6,983 ms to register, and page/search timings of under 1, 1 and 7 ms respectively. Cancellation committed 25 completed rows, then retry indexed exactly 40 while skipping a junction. These observations establish behavior. Cancel-to-idle distribution, transcode peaks and isolated per-stage CPU remain open. The 022D QA replay sampled aggregate private memory up to 243.2 MiB and aggregate working set up to 559.2 MiB for the matched app tree, excluding the Node harness. It observed transient FFmpeg in the process scan, but the resource samples missed that worker. These figures describe sampled app and WebView2 memory. They cannot establish worker peaks. Earlier point-in-time resource evidence was 39 MiB XEN working set plus 454.2 MiB across six WebView2 processes after analysis, with shared pages potentially counted more than once. [Control logs and methods](XEN_MISSION_022C_REPORT.md#r-controlled-performance) · [Gallery measurements](XEN_MISSION_022C_GALLERY_REFINEMENT.md)

## I. Audio

XEN-PLAY-001 remains open. Preserve the prior stall with 48,000 frames queued on the Surface render endpoint. The later native WASAPI control advanced 0 to 313,720 on its 384 kHz clock while padding fell, and the exact 022B unmuted video advanced to the end.

The 022D loopback-only QA playback check selected the disposable AAC-bearing Creator audio.mkv from the copied catalog. Explicit preview took 4,046 ms to reach media metadata. The 8-second player was unmuted at volume 1, and currentTime advanced from 0 to 1.123166 seconds before the harness paused it. This verifies brief media-clock progression only. Audible output, synchronization, full-duration playback in this pass and proof of permanent resolution remain open. [Playback measurement](../../.toolchain/mission-022d/library-probe.json) · [Historical native audio investigation](XEN_PLAYBACK_INVESTIGATION.md)

## J. Reusable independent installer qualification

Deferred at the owner's direction. Use a separate owner-approved standard-user account on a Windows ARM64 machine or an equivalent isolated Windows ARM64 session. Use its own current-user registration, Desktop, Start menu, app data and WebView2 state. The owner controls credentials.

1. Confirm the session and paths are independent of the active installation. Verify the approved 0.1.19 installer SHA-256 `AE3A7A09262B10F1A006A556BEBADDD1B938C94C0A303ECF8C864286AA4F9752`, the frozen 0.1.23 installer and its ARM64 payload. Record version and hash before any install.
2. In a fresh QA profile, capture the 0.1.23 clean-install registration, native shell and shortcut targets, tools and notices, ordinary launch, empty Library, source authorization and AppContainer checks. Uninstall it in QA, then initialize a separate clean QA state or restore the QA baseline snapshot.
3. Install approved 0.1.19 in QA. Populate generated settings, Download history and a Studio project. With XEN closed, save and hash the compatible profile and source backup. Where applicable, stage a verified older catalog copy for a separate migration subcase.
4. Upgrade using the exact frozen installer in the QA environment. Verify per-user registration, Desktop and Start shortcuts, correct version and executable path, uninstaller, settings/history, project reopening, catalog migration and source integrity. Check ordinary startup and shutdown and record profile paths and hashes.
5. Close XEN and retain the migrated profile as evidence. Uninstall the QA candidate if required to downgrade, reinstall the approved artifact, and restore the compatible pre-upgrade profile with XEN closed. Verify startup, registrations, shortcuts, tools, settings, projects, old catalog where applicable, and outputs. Record what was restored and verify the untouched owner baseline independently. [Detailed installer matrix](XEN_MISSION_022C_ARCHITECTURE.md#reusable-installer-qualification)

## K. Candidate decision

| Readiness level | State |
| --- | --- |
| Development | Verified baseline for continued development and isolated replay on 0.1.23. |
| Release candidate | Partial. Prompt attribution, independent installation and remaining exact acceptance evidence are open. |
| Local activation | 0.1.19 remains installed and approved. 0.1.23 activation remains deferred. |
| Public distribution | Blocked pending release qualification, Authenticode, commercial review and production update obligations. |
| Production | Blocked. Preserve external hardware, accessibility, signing, update and operational gates. |

Retain frozen 0.1.23. A new version requires a demonstrated code defect and an authorized targeted change. Keep the historical freezes, settings, recovery and rollback copies. [Release readiness](../RELEASE_READINESS.md)

## L. Mission 023 architecture and execution readiness

Preparation is complete. The eight-clip limit is enforced in Rust project validation and shared with import and the UI. The native timeline, worker budgets and export strategy require separate capacity evidence before the limit changes. The twelve-clip, 120-second acceptance plan defines order, trim and split, accessible reordering, continuous playback, responsive preview, verification, cancellation, recovery and source integrity. Mission 023 implementation has not begun. [Studio handoff](XEN_MISSION_023_HANDOFF.md)

## M. Owner actions

No immediate action is needed. When revisiting release qualification, provide an approved independent Windows ARM64 standard-user session for the installer procedure and arrange the audible playback, A/V sync, keyboard/touch and operation-specific Narrator checks. Supply the authoritative 4+15 wording when available. Authorize Mission 023 separately when ready. If the prompt appears again on an ordinary launch, preserve its time and visible app name if safe and leave inbound permission ungranted.
