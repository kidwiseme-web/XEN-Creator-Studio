# XEN Creator Studio Mission 022C qualification report

## A. Executive summary

Mission 022C separates local registration, metadata, thumbnail generation, exact hashes and owned playback proxies. It adds persistent many-to-many collection organization and Unicode-aware substring search. Independent installer upgrade and rollback are still a release gate. The active 0.1.19 installation remains protected.

## B. Permanent mission archive

The [mission index](../missions/MISSION_INDEX.md) and AGENTS.md describe the continuity workflow. Available instructions were copied into the repository and checked against their attachment SHA-256. The controlling Mission 022C archive is byte-identical to the attachment. Historical decisions remain available.

## C. Reconciliation

The [completion matrix](XEN_MISSION_022_COMPLETION_MATRIX.md) keeps 79 old IDs and adds 23 scoped 022C IDs. All 171 inherited inventory rows are retained. Mission 022C controls execution. The verbatim original standalone 022 prompt and the owner's exact 4+15 wording remain historically unavailable.

## D. Versions

Installed 0.1.19 matched its executable, installer, settings and rollback baselines. The 0.1.20 and 0.1.21 freezes remain separate. Genuine processing and schema changes use 0.1.22 on `codex/xen-mission-022c`.

## E. Architecture

Read the [architecture, research decisions, and security threat model](XEN_MISSION_022C_ARCHITECTURE.md). The Library remains local-first. Playback still uses an owned verified proxy, and Studio still computes its frame timeline. One Library operation runs at once.

## F. Processing separation

Select videos and use **Read selected details** or **Read media details** to populate measured metadata without opening preview. **Generate selected thumbnails** decodes a single frame through the isolated worker. The user can cancel. Video without a trustworthy header duration displays an unavailable duration. Pending rows remain visible without metadata filters.

## G. Database migration and integrity

Actual disposable 0.1.20 and 0.1.21 catalog copies migrated to schema 1. The first retained two sources and one JPEG; the second retained four sources, one JPEG, and two tagged rows. SQLite integrity returned ok. The source databases were hash-verified unchanged. Native tests also preserved assignments, labels, favorites and existing import dates, left unknown historical import dates unset, rejected legacy mutation, and recovered from a transactional migration conflict.

## H. Collection memberships

The new collection and membership tables support create, rename, delete, filter, and assign or unassign one or more selected assets. A native regression assigned two collections to one asset, searched and filtered, renamed one collection, removed the membership and reopened with the original collection intact. Exact 0.1.22 assigned Café clips and 短編レビュー to the same video and showed both memberships after normal restart. Collection deletion cascades to membership metadata.

## I. Tags, favorites and names

Existing tags, bulk add, favorites, and catalog display name behavior remain. The migration test retained a favorite and a descriptive name, and the copied 0.1.21 catalog retained tagged rows. Dedicated global tag rename and bulk remove remain open.

## J. Unicode, filters and sort

Native tests exercised a decomposed accented search against a composed uppercase filename, Japanese characters, and bound SQL-like strings. The application normalizes to NFC and lowercases Unicode. Exact 0.1.22 found the migrated clip when searching the collection using decomposed Café. Complete locale-specific case-fold behavior and near-match ranking remain open. Duration, dimensions, orientation and audio use extracted values. Sorting keeps a deterministic name/ID tie-break and adds duration, indexed date and resolution.

## K. Import and scan

The existing native pickers and exact-file authorization remain. Unreadable nested branches are treated as incomplete rather than canceling readable branches. The native fixture test canceled after 25 records, committed only the completed portion, and retried to exactly 40 rows with no duplicates. Availability across disconnected devices, special-case paths, and full format coverage require further work.

## L. Thumbnails

The native benchmark produced real bounded JPEGs for landscape, portrait and square media. Same-identity cache lookup succeeded, stale lookup failed, and a marker-only invalid image was rejected. The cache retains at most 1,024 items and atomically evicts excess. Exact 0.1.22 generated two new JPEGs and reused the pre-existing valid JPEG. The catalog held three thumbnails totaling 4,168 bytes after shutdown and displayed them after restart. Full exhaustion and visual-quality validation remain open.

## M. Duplicate detection

Fingerprint-keyed SHA-256 reuse avoids repeatedly reading unchanged validated files. Aliases and separate exact copies retain distinct labels. The exact 0.1.22 desktop found the same separately stored exact copy on two consecutive controls, with the two validated digests stored in SQLite. Near-duplicate inference is deferred. Mixed-case, hard-link and hashing interruption cases remain open for comprehensive exact replay.

## N. Missing sources and relinking

Existing same-volume relink rejects an unrelated file and preserves validated identity and organization. Full disconnected-volume and hash-backed cross-volume relinking remain open.

## O. Security

The native test skipped a Windows junction and refused direct import through it. Unrelated outside fixture bytes remained unchanged. The existing AppContainer broker provides operation-scoped read-only grants. The policy and test matrix retain OneDrive placeholders, symbolic links, long paths, source substitution, corrupt media, ACL, and malformed metadata gaps. The owner's collection was outside the test scope.

## P. Crash recovery

A native child was terminated while a SQLite write transaction was open. Two subsequent opens showed one previously committed row with SQLite integrity ok. Migration conflict and cancel/retry tests are separate evidence. This does not establish outcomes for power loss or for every worker-stage process-exit checkpoint.

## Q. Concurrency

An independent catalog reader returned the committed view while a separate transaction held an uncommitted record. It saw the new record after commit. This sample took 21 ms for the read. Full exact overlap of active Download, Studio export, and Library analysis remains open.

## R. Controlled performance

| Actual generated video | FFprobe header | Direct one-frame JPEG | Header, timeline and owned playback proxy |
| --- | ---: | ---: | ---: |
| 6 s landscape, silent | 721 ms | 770 ms | 3,060 ms |
| 10 s portrait, audio | 767 ms | 759 ms | 3,144 ms |
| 30 s square, silent | 699 ms | 748 ms | 3,408 ms |

Each row used the same source in both stages on the Surface Pro X. The paired comparison was one native run with separate stages, not a multi-run comparison between versions. All three original source SHA-256 values stayed unchanged. New JPEGs used 3,532, 2,116 and 2,692 bytes. Earlier 0.1.20 and 0.1.21 synthetic timing is preserved. The 0.1.22 native run recorded 68, 765 and 6,983 ms from 100 to 10,000 rows with page/search under 1, 1 and 7 ms. These were not controlled paired synthetic regression tests. Ordinary launches reached their main window in 222 ms for the disposable 0.1.19 settings copy and 703 ms for the separate copied catalog. Reopening that same catalog profile took 230 ms. These are individual launch samples rather than an OS cold-start distribution. One post-analysis process-tree sample had XEN at 39 MiB and six WebView2 processes at 454.2 MiB combined. Shared pages can be counted more than once. The sample missed temporary media workers and cannot establish peak or total private memory.

## S. Studio and Download

The existing isolated Studio export and Download regression lanes use representative generated fixtures. 0.1.21 exact prior evidence includes completed-history refusal of a neighboring file and three-clip Library-to-Studio export. Keep the eight-clip limit and new owner-approved future twelve-clip requirement distinct. Exact 0.1.22 analyzed metadata for three restored sources before opening playback, generated thumbnails, sent their IDs to AppContainer Studio in selection order and saved a project. Independent FFprobe confirmed the exact desktop export at 64.966667 seconds, 726,045 bytes, 320 × 180 H.264 video and AAC audio. Source hashes remained unchanged. Exact 0.1.22 combined live Download and Library handoff remains open.

## T. Playback

The 022B unmuted audio-bearing video clock and the progressing native Surface WASAPI control remain the newest ear-independent audio evidence. Audible output, sync and intermittency remain open. This mission did not change Windows audio settings or claim the prior render stall was resolved.

## U. Windows Security and network

XEN-LIB-004 recurred on the exact ordinary 0.1.22 launch while debugging was disabled. A Windows Security dialog named XEN Creator Studio and covered the candidate. It disappeared without this session granting access. XEN PID 16056 had parent PID 1156. The subsequent Public-profile sample observed WebView2 PID 18944 with established outbound TCP/443 and no listening socket for XEN or its captured descendants. The PickerHost was no longer present and neither event query returned a matching event. The warm relaunch also showed no prompt. The triggering listener and original attribution remain unestablished. Exact active Download sampling remains separately tracked.

## V. Experience and accessibility

0.1.22 adds keyboard-reachable contextual actions and persistent sorting and recursion controls, with a corrected narrow selection checkbox column. Exact desktop Dark and Light renders and Auto following the current Windows appearance were observed with the native Windows menu visible. [Light collection/search screenshot](<C:/Users/frank/OneDrive/Documents/Playground/xen-022c-library-light.jpg>) · [Exact staged metadata and thumbnails](<C:/Users/frank/OneDrive/Documents/Playground/xen-022c-staged-library.jpg>) · [Memberships after restart](<C:/Users/frank/OneDrive/Documents/Playground/xen-022c-library-restart.jpg>). Narrow window sizes, forced colors, physical keyboard, touch and action-specific audible Narrator remain open.

## W. Independent installer qualification

Windows Home has no Windows Sandbox on this machine. The read-only account inventory showed two enabled non-administrative local accounts, with ownership and suitability unconfirmed. No approved ARM64 VM or second machine was available. The [QA-account and installation procedure](XEN_MISSION_022C_ARCHITECTURE.md#reusable-installer-qualification) identifies the owner action and isolation boundary.

## X. Upgrade and rollback

Native catalog migration and logical legacy writer refusal passed. Exact 0.1.22 left all 11 copied 0.1.19 history rows and the exact settings SHA-256 unchanged. The exact desktop migrated an independent copy of the 0.1.21 catalog and reopened it normally. Actual per-user NSIS upgrade, registered shortcuts, uninstaller, and restoration of a compatible profile backup must be tested in the QA-only account. An upgraded catalog requires a pre-migration backup for downgrade. 0.1.19 remains the active local version.

## Y. Candidate and promotion

Keep 0.1.19 installed. The unsigned 0.1.22 installer, native ARM64 PE payload, portable tool bundle and notices passed the integrity manifest. The executable-only replay passed the cases above. Independent installer upgrade and rollback, and qualification of the repeated security prompt, still block promotion.

- Installer SHA-256 `53D7D3E1EFC21852D81B6B0BAD614766F66C5EA9E78F2FAC1DE612FD063338D2`
- ARM64 executable SHA-256 `36EEBF020EDCE6861E250D0BEF605FA926A128E9016EC295C90E20C626D545B1`
- Installer path `.toolchain/mission-022c/candidate/0.1.22/setup.exe`
- Portable payload `.toolchain/mission-022c/candidate/0.1.22/portable`
- Integrity manifest `.toolchain/mission-022c/candidate/0.1.22/integrity.json`

## Z. Outstanding and next phase

Remaining items include the exact environment and installer gates, targeted crash checkpoints, concurrency/resource profiling, format and file-path matrices, audio and A/V, physical input, Narrator, signing, production updates, commercial legal review and the exact 4+15 wording. P3 and Mission 023 remain deferred.

## Owner-directed gallery refinement

0.1.23 is the separate development freeze for the gallery and background processing follow-up. The [refinement report](XEN_MISSION_022C_GALLERY_REFINEMENT.md) records the exact new hashes, fresh and copied-profile evidence, equal-size before and after captures, and remaining gates.
