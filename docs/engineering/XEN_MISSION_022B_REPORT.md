# XEN Creator Studio Mission 022B

## A. Executive summary

The exact frozen 0.1.20 and 0.1.21 executables completed native Library and Studio replays with generated local footage. 0.1.21 is the separate unsigned ARM64 development freeze. Installed 0.1.19 remains the active local release. Promotion, public distribution, and production readiness remain open.

## B. Original Mission 022 reconciliation

The [79-row completion matrix](XEN_MISSION_022_COMPLETION_MATRIX.md) reconciles the accessible amendment, 022B checklist, architecture, source, and distinct native and desktop evidence. The separate original Mission 022 execution prompt was absent from the available attachments. Its reconciliation remains blocked.

## C. Completed functionality

The 0.1.20 desktop run selected an authorized folder, indexed two real video files including a nested copy, displayed a generated JPEG, matched the exact copy, saved a Library display name, played a video-only preview, and passed the original into Studio. The run trimmed it to six seconds, saved and reopened the native project and exported an independently probed six-second H.264 MP4.

## D. Corrections and remaining features

0.1.21 adds explicitly selected file imports, optional recursion, ordered batch Studio handoff, identity-checked relink, catalog-only removal, bulk tags, cache clearing and reuse, probe-backed details, additional filters, and known duplicate results that distinguish file aliases from byte-identical copies. Details that require probing become available when preview is opened. Collection membership is one collection per item. Context menus, Unicode search, cross-volume hash-backed relink, perceptual matching, full resource qualification, and remaining exact desktop coverage stay tracked.

## E. Windows Security prompt

Historical attribution remains open under XEN-LIB-004. The earlier QA run displayed XEN Creator Studio in a Windows Security prompt, but its triggering socket, PID, address, port, and owner were not captured. A fresh ordinary launch without debugging reproduced neither the prompt nor an inbound listener. The evidence does not identify a specific historical trigger.

## F. Network and firewall observations

The ordinary replay ran the frozen 0.1.20 SHA-256 3C80E3BA04BF48EF5F85F0E7F925D63BE56E524EE4175F590F8E43A581EDA30E from the disposable candidate path logged in .toolchain/mission-022b/firewall-observation.txt. PID 20784 had an empty argument list beyond the executable. Its launching process was PID 18504, which had already exited when the sample was read. The native WebView2 browser was PID 15100, and its Network Service child PID 22496. The active profile was Public with IPv4 internet and no IPv6 traffic. Twenty-eight polling passes targeted the application and its WebView2 descendants; no TCP or UDP endpoint from those processes was captured during idle startup. No matching security or firewall event was available in the historical time window.

The old automated harness reserves a loopback TCP port and requests a WebView2 debugging interface. Its fixture HTTP server listens on 127.0.0.1. The normal Download pipeline uses an ephemeral authenticated IPv4 loopback proxy only for a Download job or analysis. Source verification establishes binding intent, and the idle replay establishes behavior for that sampled period. In the separate exact 0.1.21 sample, app PID 20372 had no sampled listener. WebView2 browser PID 3688 and Network Service PID 10876 had established outbound TCP connections to port 443. No debugger argument was present. In-flight Download and historical trigger attribution require separate evidence. The ordinary [replay script](../../scripts/library-native-replay.ps1) strips debug and test flags. No firewall policy or inbound permission was changed.

## G. Actual media benchmarks

Four generated media files were processed in the ARM64 AppContainer native test. Initial registration and SQLite commit took 79 ms for four actual videos.

| Fixture | Source bytes | SHA-256 (ms) | Probe plus owned proxy (ms) | JPEG (ms) |
| --- | ---: | ---: | ---: | ---: |
| Audio.mkv | 78,245 | 6.221 | 4,749 | 824 |
| Silent.mkv | 19,375 | 1.674 | 4,645 | 988 |
| Debug.mp4 | 53,027 | 5.696 | 4,081 | 1,274 |
| Portrait.mp4 | 173,614 | 13.973 | 4,107 | 1,040 |

These are one-run elapsed times on the Surface Pro X. Probe plus owned proxy includes frame reads, isolated worker startup and transcoding. JPEG time measures a separate worker call. The exact 0.1.21 process displayed its main window in 198–221 ms over the disposable launch samples. An app-only snapshot after the batch import recorded 93,499,392 bytes peak working set and 19.17 process CPU seconds since startup. This excludes the WebView2 and media-worker processes. Full working-set and CPU profiling, UI rendering latency, cancellation and concurrent timing require dedicated measurement.

## H. Synthetic index benchmarks

Original 0.1.20 data stays preserved. 100, 1,000 and 10,000 entries took 43, 324 and 4,065 ms. This measured Windows enumeration, metadata and identities, and one SQLite transaction, with small extension-only synthetic files plus one real source. It did not time probing or thumbnail generation for 10,000 files. The 0.1.21 run, while packaging was active, measured 75, 679 and 10,381 ms for those sizes. Native page and search queries took less than 1, 1 and 8 ms. These timings exclude fixture creation and UI and are not paired regression measurements.

## I. Database integrity

PRAGMA integrity_check returned ok on the exact 0.1.20 desktop catalog with two rows, and on the 0.1.21 four-media benchmark catalog. The 0.1.21 native file-import test verified transaction rollback, repeated import idempotency, continued readability, and metadata preservation after a same-volume relink.

## J. Thumbnail cache

The exact desktop catalog held one 3,470-byte JPEG. The four real-media benchmark held four bounded JPEGs across portrait and landscape footage totaling 3,148 bytes in a 90,112-byte SQLite catalog. 0.1.21 checks cache fingerprint, 32 KiB and JPEG boundaries, with a 1,024-thumbnail cap. Exhaustion and deliberate corrupt cache recovery remain open.

## K. Search and organization

A catalog-only display name was saved through exact 0.1.20 and found after opening a copy of its catalog in exact 0.1.21. The same 0.1.21 desktop run found both multi-imported rows using their common bulk tag and excluded then restored the 12-second result between the 6–10 and 10–30-second bands. 0.1.21 exposes duration bands for 6, 10 and 30 seconds, file type, resolution, orientation, audio, availability, size/name/date sort, and known duplicates. SQLite tests cover underlying registration and rollback. Exhaustive filtering, cache clearing and remaining organization cases are tracked in the matrix.

## L. Studio

0.1.20 native desktop verified one Library clip and AppContainer enabled, then save, reopen, trim and MP4 export. The independently probed MP4 was 320 × 180 H.264, 210,034 bytes and 6.000000 seconds. 0.1.21 uses the existing atomic Studio append path and eight-clip backend constraint. Exact 0.1.21 imported two directly selected media files in selection order, reordered them in Studio, retained the first two when adding a third, saved the sequence, and produced a 718,211-byte verified H.264/AAC MP4. Independent FFprobe measured 64.966667 seconds.

## M. Download

0.1.21 exposes an optional Add to Media Library action for supported video from completed history. The action requires fresh native selection of that specific path. It does not run directory scans or expose pending Download jobs. The exact 0.1.21 desktop replay seeded one completed-history row for a generated video. Its picker refused an adjacent file and accepted the completed entry after explicit selection. Exactly one row was indexed. The independent Download integration and recovery runs exercised verified completion; they were separate from this seeded handoff test.

## N. Source-file integrity

Both original and nested exact 0.1.20 desktop copy retained the preflight SHA-256. The two generated exact 0.1.21 sources also matched their preflight hashes following tagging and Studio import. All four native benchmark sources retained their original SHA-256 after reading, AppContainer proxy generation, and JPEG generation. No owner media collection was searched or accessed, and no files were uploaded.

## O. Security and worker isolation

The Library passes UUIDs through the UI, rechecks directory and file identities before use, rejects non-local or substituted sources, and uses the existing read-only broker. Existing isolated Studio and worker regressions run alongside the Library tests. A native Windows junction fixture was skipped, direct registration through its junction was rejected, and the outside source stayed unchanged. Dedicated symbolic-link, OneDrive placeholder, oversized and damaged-store fixtures remain tracked.

## P. Background jobs and recovery

The Library has a serial cooperative operation, limits on scans and digest reads, bounded subprocesses, and SQLite transactions. The native tests verified rollback, repeated import, and mid-scan cancellation after 25 entries. Retry reached exactly 40 ordinary records without duplication and SQLite integrity remained ok. End-to-end forced termination during a Library operation, cancellation latency, cache regeneration, and concurrent Download/Studio soak remain open.

## Q. Audio

The same Surface Qualcomm Aqstic speakers remained the sole active endpoint. Exact 0.1.21 Library playback of the audio-bearing fixture reached 0:08/0:08 with the player visibly unmuted. This new observation justified a single short repeat of the existing silent shared-mode WASAPI control. All three default roles and the explicitly enumerated endpoint progressed. For the explicit endpoint its clock advanced from 0 to 313,720 at a 384,000 Hz clock frequency, and render padding fell from 47,520 to 7,680 frames. This contrasts with the prior stalled-clock evidence and indicates that the failure did not reproduce in this session. The watchdog did not need to intervene. Audible output, A/V synchronization, recurrence behavior, and operation-specific Narrator acceptance remain open under XEN-PLAY-001. No alternate endpoint or system audio changes were available or used.

## R. Exact frozen desktop replay

0.1.20 ordinary startup, native folder selection, gallery, thumbnail, exact copies, display-name save, video progression, AppContainer Studio handoff, saved project reopen, trim, and export were observed. Exact 0.1.21 separately verified 0.1.20 catalog readability, preservation and search of a previous label, batch selection order, bulk tag search, one duration-filter exclusion/inclusion, preservation of Studio contents and a verified three-clip export. The prior loopback-debug harness result remains separate from both ordinary replays.

## S. Installer and upgrade qualification

The current-user NSIS installer shares the active app’s installation identity. An actual installer upgrade must run under an independent test account or disposable machine to preserve the installed 0.1.19. Windows Sandbox was unavailable. Exact 0.1.21 ordinary startup and exit preserved the 0.1.19 settings SHA-256 5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99 and all 11 history entries in a disposable settings copy. A separate ordinary launch used a copy of the 0.1.20 Library catalog and read its saved label and thumbnail. Installer registration, new shortcuts, and rollback require the isolated setup run.

## T. Active and candidate versions

0.1.19 remains installed. 0.1.20 is the preserved Mission 022 freeze. 0.1.21 is the separate unsigned 022B development candidate.

## U. Exact hashes

- Installed 0.1.19 application SHA-256 07CF1AA3533E0B2C3C686A252CAAE6B5D1C667FD1FDCFA3C24675A17123A5FAC.
- Frozen 0.1.20 application SHA-256 3C80E3BA04BF48EF5F85F0E7F925D63BE56E524EE4175F590F8E43A581EDA30E.
- Frozen 0.1.20 installer SHA-256 F9FDB0119915BCC19E600841CD955A4D64F79B6908A5C3ACF2A96581D5344649.
- Frozen 0.1.21 application SHA-256 8D2821061D626D22F0E1F0EE203F233D226CB2CB032F7DDCA8DA4F8255128693.
- Frozen 0.1.21 installer SHA-256 C34DB632D61E5A1CD2B1163FAE14719F6D17005B1533AD9D56726B9C9FB2F332.

## V. Remaining release blockers

Remaining exact desktop cases and isolated installer upgrade, an independent standard Windows account, audible playback and A/V synchronization, physical keyboard/touch, operation-specific audible Narrator, Authenticode, production update infrastructure, commercial legal review, the original Mission 022 prompt, and authoritative 4+15 principles remain open. [Release readiness](../RELEASE_READINESS.md)

## W. Continuity

All 171 inherited inventory rows, stable issues, roadmap entries, and previous freezes are retained. Future Studio timeline, 12 clips/120 seconds, continuous sequence playback, voice, audio, captions, transcription, transitions, overlays, templates, projects, artifacts, knowledge, skills, bots, workflows, connectors, plugins, authentication, account management, designated Super Admin provisioning and creator automation remain in the inherited roadmap.

## X. Screenshots

- [Functional 0.1.21 Library with the 10–30-second filter](<C:/Users/frank/OneDrive/Documents/Playground/xen-022b-library-0.1.21.jpg>)
- [Functional Library playback](<C:/Users/frank/OneDrive/Documents/Playground/xen-022b-library-preview.jpg>)
- [Exact Studio handoff](<C:/Users/frank/OneDrive/Documents/Playground/xen-022b-library-studio.jpg>)

## Y. Owner promotion recommendation

Keep 0.1.19 installed while replaying the exact 0.1.21 development freeze and closing the qualification and independent account gates.

## Z. Mission 023 readiness

Mission 023 has not started. Keep its requirements in the roadmap. Mission 022B completion and owner release decisions remain pending.

## Owner-selected media procedure

Under a qualified release, use **Add videos** for individually selected files or **Add folder** for a folder you explicitly choose. Set **Include subfolders** before choosing a folder. Indexing records local paths, file identities and catalog metadata. Details and JPEGs are stored in the XEN `media-library.sqlite3` database under local application data. **Cancel operation** stops at the next bounded filesystem or worker checkpoint. Select records and use **Remove selected from Library** to hide them from the catalog and retire their cached thumbnails. Reselect a removed file explicitly to restore its entry. Originals stay in place and content remains local.
