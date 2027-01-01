# Windows ARM64 release readiness

Mission 003 prepares XEN 0.1.1 as a portable Windows ARM64 candidate. The supported layout contains the GUI executable, four sibling executables in tools, a portable readme and their license notices. Windows 11 ARM64 and WebView2 are required.

## Dependency inventory

| Dependency | Pinned version and provenance | Bundled executable SHA-256 |
| --- | --- | --- |
| yt-dlp | [2026.10.26 official Windows ARM64 release](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.10.26) | 0066DBAC3C124028E2DCAE2A197FCCEE33CD91F456313D24F7AF89FD54590E98 |
| FFmpeg | [yt-dlp FFmpeg-Builds ARM64 static snapshot](https://github.com/yt-dlp/FFmpeg-Builds), N-128970-g11337618b2-20261116, [FFmpeg source commit](https://github.com/FFmpeg/FFmpeg/tree/11337618b2) | 7AFD6856EA3B276B1EC2C5E4238344FE39F9B4BFCDBBD0E5E2F39D603F2512B2 |
| FFprobe | Same archive and source commit as FFmpeg | F0B9CE64BF5AD0A3E282F941AB8121DEBD084CCE12AC8EE5FB77C9F69DD35FFC |
| Deno | [2.9.8 official Windows ARM64 release](https://github.com/denoland/deno/releases/tag/v2.9.8). Upstream archive SHA-256 b413b92b735b50c198e8fe3b85af1aa50e29d5f72e229aab701d132286e14cef was checked before extraction. | 40D161BC35657CC7432A2E3832290922939CD63FDDD29F66DB2261D291E42478 |
| Rust and Tauri | Rust 1.100.0 MSVC, Tauri 2.12.7, reqwest 0.13.5 with Windows native TLS, Tokio 1.54.1 and other crates pinned in Cargo.lock | Linked into XEN |
| Build-time JavaScript | ARM64 Node.js 24.17.0, npm 12.0.1. Tauri JS API 2.12.5, CLI 2.12.6, dialog 2.8.4, React and React DOM 19.3.1, TypeScript 5.9.3 and Vite 7.3.8 are recorded in package-lock.json. | Frontend built into XEN with bundled Deno for media extraction |

The original yt-dlp and FFmpeg upstream digests and ARM64 headers were checked in Mission 001. Mission 003 reran hashes on the project executables. Media tools and Deno are pinned and manually staged.

On November 21, 2026, npm audit returned zero known advisories. An OSV batch query of 494 crates.io lockfile entries returned six flagged crate versions. The Windows ARM64 Cargo tree contained none of the six. Lockfile-wide findings were chrono 0.4.45 (RUSTSEC-2026-0543), glib 0.18.5 (GHSA-wrw7-89jp-8q8g, RUSTSEC-2024-0429), proc-macro-error 1.0.4 (RUSTSEC-2024-0370), zbus_names 4.3.5 (RUSTSEC-2026-0371), zvariant 5.15.1 (RUSTSEC-2026-0370), and zvariant_derive 5.15.1 (RUSTSEC-2026-0372). Scope is the checked registries and targets. Node/npm, WebView2, Windows, Deno, yt-dlp and FFmpeg binaries need separate vendor advisory tracking.

## Update procedure

1. Review the official yt-dlp, FFmpeg, Deno, Tauri and Windows/WebView2 release notes and advisories. Evaluate yt-dlp and its bundled JavaScript solver together with Deno.
2. Download pinned ARM64 release assets from the official projects. Record exact release URLs, matching upstream digest or signature verification, the executable digests, and license notices. Keep FFmpeg and FFprobe from the same verified build. Recheck the distribution obligations for each version.
3. Review intentional Cargo or npm lockfile changes. Run registry advisory checks and compare findings with the Windows ARM64 build graph. Confirm tools have ARM64 PE headers.
4. Build, package, extract, and rerun network policy, regression, public-media and portable desktop checks. Test the candidate from its extracted directory. Preserve the previous verified version and its checksums before promoting any executable. Reassess public release readiness separately.

XEN has no automatic binary updater. Operating-system process isolation, broader authorized platform fixtures and a second Windows profile or machine remain release gates. See [security audit](SECURITY_AUDIT.md) and [QA report](QA_REPORT.md).

## Validation and release decision

**PARTIALLY VERIFIED.** The optimized Windows ARM64 build, extracted portable package, and promoted project-root launcher passed their observed checks on the Surface. The extracted app used a fresh WebView2 profile and Windows-only PATH with the four local tools, including Deno. It verified downloads without a global downloader, muxer, Python package, or Node dependency in the child app environment. The account, operating system and WebView2 runtime were already installed.

The ZIP SHA-256 is 8EA4AD11D98CE322F9EC5200DD6C4DAB389280E1C00CE0371E46CB1E82B12469. The launcher's SHA-256 is 2304F1F36F883F73E1BD468A2E3E0C67CC3F4111678180B49797D7BA1AC6E4E6. Mission 002 remains available from its preserved executable and ZIP.

The pinned yt-dlp and Deno versions are newer than the patched versions in the recent official notices checked for each project. The FFmpeg security page tracks advisories by release and commit and requires snapshot-specific review on updates. [yt-dlp advisories](https://github.com/yt-dlp/yt-dlp/security/advisories) · [Deno advisories](https://github.com/denoland/deno/security/advisories) · [FFmpeg security](https://ffmpeg.org/security.html)

Use the [platform results](PLATFORM_COMPATIBILITY.md) and [QA report](QA_REPORT.md) for the tested links and remaining playback limits. A separate clean Windows account or machine, physical audio output, and operating-system enforcement of child process network and filesystem policy remain open. The package is validated for the observed local workflows. Public distribution readiness remains open.

## Mission 004 containment and validation scope

This local release uses creation-time Win32 Job Object assignment and a constrained environment for media subprocesses. See the [security design and limits](SECURITY_AUDIT.md). Dependency checks were rerun. npm reported zero advisories. The 494-entry OSV check returned the same six flagged versions recorded above, and the Windows ARM64 Cargo graph included none of them. The pinned media binaries and licenses remain the versions listed in the inventory.

The controlled portability run used the existing Windows 11 ARM64 account with fresh app settings and WebView2 data. It temporarily isolated the original settings and restored their original bytes. The test covered Unicode and spaces in both executable and destination paths, read-only and deleted folders, startup, restart, and shutdown during a download. A clean machine and separate Windows account remain untested.

The Mission 003 0.1.1 executable and ZIP were preserved under .toolchain/mission-003-recovery. Their SHA-256 digests match the previous release record. The new candidate remains a local release-validation artifact. Operating-system network and filesystem enforcement, audible playback, and independent clean-environment validation remain release blockers.

**Final 0.1.2 status is PARTIALLY VERIFIED.** The local ARM64 ZIP and launcher passed optimized build, archive integrity, extracted desktop checks and startup after promotion. Package SHA-256 is 4BEDFD7A5D42E2BBB701855C17FE06022630A6C453AE00CB23E20EE4F35E31DC. The launcher SHA-256 is DDA5733AA29C9F3E48BE322386B845703DF4D2196EE3EB6DFB9B098876D54E3A. See [the final QA record](QA_REPORT.md) for coverage and remaining release blockers.

## Mission 005 local release

**PARTIALLY VERIFIED.** The optimized 0.1.3 build, portable ZIP, extracted desktop application and promoted project launcher passed their checks on the Surface. The queue preserved FIFO, cancellation and verified publishing. The tested scope includes a real public video batch, a live YouTube M4A, history persistence, and a narrow WebView2 layout.

- [0.1.3 Windows ARM64 ZIP](../artifacts/XEN-Media-Downloader-0.1.3-win-arm64.zip) SHA-256 779E9D97434A4E325F7462652ACC32D88DEB05E95DE9B413B45E14BBB844221C
- Launcher SHA-256 83EC26F51121B62D8053E04B4FB13399DFDD49E913A5E153055BA7FA94F5AA3D
- The previous 0.1.2 launcher and ZIP remain in .toolchain/mission-004-recovery with their verified digests.

Playlist preview and expansion are deferred, and pending queue rows are session-only. Clipboard controls were tested without reading real clipboard contents. Larger queue throughput, full WebView2 memory profiling, and operating-system network and filesystem isolation remain open. See the [Mission 005 QA results](QA_REPORT.md).


## Mission 006 local release

**PARTIALLY VERIFIED.** The 0.1.4 optimized build and all four media tools passed native ARM64 PE checks. The nine-entry ZIP extracted successfully, and the app and tool hashes matched the production outputs. The candidate ran from the extracted Unicode path using a Windows-only PATH. The promoted project-root launcher opened a responsive XEN Media Downloader window. Original settings matched their preflight bytes after QA and launcher startup.

- [0.1.4 Windows ARM64 ZIP](../artifacts/XEN-Media-Downloader-0.1.4-win-arm64.zip) SHA-256 12015445D1B28A5A50F9EB422C8589ED357C834488CB8C979BD7BCA7D16E66F8
- Promoted launcher SHA-256 08D2097AB56A13579F9ACF2EC2982D6B754916D28D61DDA7F537959D7B729922
- Preserved 0.1.3 launcher SHA-256 83EC26F51121B62D8053E04B4FB13399DFDD49E913A5E153055BA7FA94F5AA3D
- Preserved 0.1.3 ZIP SHA-256 779E9D97434A4E325F7462652ACC32D88DEB05E95DE9B413B45E14BBB844221C

Both 0.1.3 files remain under .toolchain/mission-005-recovery. Close XEN before restoring the old executable. Preserve a separate copy of settings when rolling back if active 0.1.4 queue data matters. The release was kept local. Independent clean-machine and account checks, audible playback, long-run sampling, exact mux/history crash timing and OS network and filesystem isolation remain open. See the [QA report](QA_REPORT.md) and [compatibility report](PLATFORM_COMPATIBILITY.md).

## Mission 008 local ARM64 release

**PARTIALLY VERIFIED.** The optimized 0.1.5 Studio build passed the critical cross-workspace continuity, actual playback and seeking, save/reopen, verified export and targeted active-download shutdown checks. The nine-entry portable ZIP and all four sibling tools matched the tested native ARM64 build. The project-root launcher was replaced with the verified candidate and opened a responsive XEN window with the original settings bytes intact.

- [0.1.5 Windows ARM64 ZIP](../artifacts/XEN-Media-Downloader-0.1.5-win-arm64.zip) SHA-256 7B821346195201635946828F818C0FA2A7F4C263C7C56DC9E502D16E0998776D
- 0.1.5 promoted launcher SHA-256 7DFA184CB9DBD998EA98AAB4C8FBF8AD9A4CAA61B5EFDC7864966A3042C01BF2
- Preserved 0.1.4 launcher SHA-256 08D2097AB56A13579F9ACF2EC2982D6B754916D28D61DDA7F537959D7B729922
- Preserved 0.1.4 ZIP SHA-256 12015445D1B28A5A50F9EB422C8589ED357C834488CB8C979BD7BCA7D16E66F8

Both 0.1.4 recovery files are in .toolchain/mission-006-recovery. Close XEN before restoring the prior executable. Local release evidence does not establish full accessibility conformance, clean-host compatibility, sustained performance, or system-wide media process isolation. See the [QA report](QA_REPORT.md) for the shutdown retry, live platform limits and coverage.

## Mission 009 local candidate

- Optimized application 0.1.6: src-tauri/target/aarch64-pc-windows-msvc/release/xen-media-downloader.exe. SHA-256 `C818D8BF7BF58C3FA5C1554F72C2AE812A461999EE299D4972EEF472D48B4881`.
- Portable candidate: artifacts/XEN-Media-Downloader-0.1.6-win-arm64.zip. SHA-256 `AE1A64A474E9FB373EE1F0E51A2CB43DF783B6BCFD41D38F86B2CDDA81D06710`.
- Build script verified GUI ARM64 PE and all four native media tool headers. The extraction check verified nine files and exact executable and tool hashes.
- Previous app and ZIP are preserved in .toolchain/mission-008-recovery. The 0.1.5 executable SHA-256 is `7DFA184CB9DBD998EA98AAB4C8FBF8AD9A4CAA61B5EFDC7864966A3042C01BF2`. The ZIP SHA-256 is `7B821346195201635946828F818C0FA2A7F4C263C7C56DC9E502D16E0998776D`.

This is an unsigned local test candidate. Public release requires a separate decision and the distribution, signing and license work described in [commercial readiness](future-product/COMMERCIAL_READINESS.md).

The final extracted candidate passed the cross-workspace workflow, saved and reopened its schema 2 copy, reattached all three originals, and verified the fractional-duration MP4. The project-root launcher was then atomically promoted, rehashed and launched responsively. The original application settings hash remained `5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99`. The recovery artifacts remain separate. The overall mission remains Partially Verified for the accessibility, crash-window and stress limits in QA_REPORT.md.

## Mission 010 candidate controls

0.1.6 baseline and 0.1.5 recovery pairs were checked before source changes. 0.1.6 was copied without replacement under .toolchain/mission-009-recovery. The optimized 0.1.7 images and ZIPs are local test artifacts. Evaluate the final extracted candidate against recovery, actual shutdown and shortcut results, Studio and downloader regression, and the cross-workspace evidence before promotion.

### Mission 010 promoted local build

- Active 0.1.7 executable SHA-256 `E7400979EA504009CB55632071851E545A36496A893EA8A1BF12261DB3C338D5`.
- Portable archive artifacts/XEN-Media-Downloader-0.1.7-win-arm64.zip SHA-256 `69EB6E70EF926707D4C95240102E18014E578FE5EE8DADD51DF50157EA9C136F`.
- The packaging script verified the ARM64 headers of the launcher and each of the four tools. The final extraction matched the expected nine files and binary digests. The root launcher was atomically replaced and opened responsively. Original settings retained SHA-256 `5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99`.
- 0.1.6 is preserved in .toolchain/mission-009-recovery with executable SHA-256 `C818D8BF7BF58C3FA5C1554F72C2AE812A461999EE299D4972EEF472D48B4881` and ZIP SHA-256 `AE1A64A474E9FB373EE1F0E51A2CB43DF783B6BCFD41D38F86B2CDDA81D06710`. The 0.1.5 pair in .toolchain/mission-008-recovery also rehashed correctly.

The local promotion gate passed. Mission 010 overall is Partially Verified. The archive is unsigned and was kept local.

## Mission 011 Windows ARM64 candidate

**PARTIALLY VERIFIED.** The unsigned, local 0.1.8 ZIP was extracted to a Unicode path and the ARM64 binaries and bundled tool hashes were checked. The 0.1.7 launcher was preserved and its recovery copy was verified. Promotion remains pending the verification gaps listed in the QA report.

| Artifact | SHA-256 |
| --- | --- |
| `artifacts/XEN-Media-Downloader-0.1.8-win-arm64.zip` | 91D9020CCB3E377D08BAFB7F9DB5B29118980365F258DCD3A90BC993629C46F5 |
| Extracted 0.1.8 EXE | 78D2B934AA53D270A516443827D4DBDEB319078FFAA080995926F35BDDAE6395 |
| Active 0.1.7 EXE | E7400979EA504009CB55632071851E545A36496A893EA8A1BF12261DB3C338D5 |
| 0.1.7 ZIP and recovery ZIP | 69EB6E70EF926707D4C95240102E18014E578FE5EE8DADD51DF50157EA9C136F |

## Mission 012 development package

**PARTIALLY VERIFIED.** The control is built into an unoptimized Windows ARM64 debug binary and requires the explicit XEN_STUDIO_APPCONTAINER=1 development launch setting. Both compile-time and runtime gates apply. The artifact is local and unsigned. Final promotion remains blocked by the open security and accessibility items in the [engineering backlog](engineering/MASTER_BACKLOG.md).

| Artifact | SHA-256 |
| --- | --- |
| `.toolchain/XEN-Media-Downloader-0.1.8-mission-012-dev-win-arm64.zip` | 52CB6FFEE1CAB77C5AC1D7F6FB7BDE9708703BD879D3C0A72EFB3143741D6A1A |
| 0.1.8 Mission 012 development executable | A97766A53AA6CC32307FC46214E6F12B3CCC42B812AF47F044F0B72EC3A0268B |
| Historical 0.1.8 candidate ZIP | 91D9020CCB3E377D08BAFB7F9DB5B29118980365F258DCD3A90BC993629C46F5 |
| Active 0.1.7 executable and recovery EXE | E7400979EA504009CB55632071851E545A36496A893EA8A1BF12261DB3C338D5 |
| Published-local 0.1.7 ZIP and recovery ZIP | 69EB6E70EF926707D4C95240102E18014E578FE5EE8DADD51DF50157EA9C136F |

The new archive has a distinct filename and the previous 0.1.8 artifact retains its original bytes. Source version metadata remains 0.1.8 during this engineering branch. The archive round-trip verified all nine files and ARM64 PE headers. The project-root launcher remains 0.1.7.


The archived payload passed the actual extracted downloader regression and the isolated Studio active-export replay. Promotion remains pending the open engineering gates. Keep the active launcher and recovery records under their existing artifact identities.

## Mission 013 Windows ARM64 development package

**PARTIALLY VERIFIED.** All three development archives are local and unsigned. Revision 2 includes the final junction cleanup and consolidated Studio status element. The archive round-trip verified nine files and five native ARM64 PE headers. The four bundled executable digests match the pinned inventory above.

| Artifact | SHA-256 |
| --- | --- |
| `.toolchain/XEN-Media-Downloader-0.1.9-mission-013-r2-dev-win-arm64.zip` | 5190B70B11E931D2CF058F893B4C16338E13A75E011B0E6539A680B09D065E67 |
| Revision 2 extracted executable | 4FB5D4B0B85D382199C9CF639D12FE3663874B6BD31733BEBAD1C2039F07F489 |
| `.toolchain/XEN-Media-Downloader-0.1.9-mission-013-dev-win-arm64.zip` | D3326BACB509F3EC9956988CBEC0857B60CEA5C98FD626454C3413134088F68E |
| Revision 1 extracted executable | 0A922B8CCE6849D5CBCD0D5291641747DB61F6477F2F35E63665CE5F1E5B4791 |

The 0.1.7 launcher and 0.1.8 recovery archives retain their identities above. See the [QA report](QA_REPORT.md) for revision-specific results and the [release blockers](engineering/RELEASE_BLOCKERS.md) for promotion criteria.

### Mission 013 revision 3

Revision 3 adds the Studio WebView Ctrl+S binding. It was extracted and nine SHA-256 file digests and five native ARM64 PE headers matched. Revision 1 and revision 2 remain available under their own filenames. The active 0.1.7 launcher remains the release decision.

| Artifact | SHA-256 |
| --- | --- |
| `.toolchain/XEN-Media-Downloader-0.1.9-mission-013-r3-dev-win-arm64.zip` | 3714F3C977FFFD46360B4F73CE163C4070A22791F5CF5BEA60DA2ED6179883EE |
| Revision 3 extracted executable | 570D97BCC24C38A92D9530DBBBDBBA53EA763B430554277A7867ED704A948E78 |

## Mission 014 frozen 0.1.10 candidate

| Artifact | SHA-256 |
| --- | --- |
| `.toolchain/XEN-Media-Downloader-0.1.10-mission-014-dev-win-arm64.zip` | 81D71E6D7246DCF94D97740197A0928A90763347F1C871DC8B2FF769791A650C |
| Extracted 0.1.10 executable | E2C7C99C7C5593859990AA466C2EBD2CD59AAFE5F9009B216CCA377717E1A864 |
| Preserved 0.1.9 revision 3 ZIP | 3714F3C977FFFD46360B4F73CE163C4070A22791F5CF5BEA60DA2ED6179883EE |
| Active 0.1.7 executable | E7400979EA504009CB55632071851E545A36496A893EA8A1BF12261DB3C338D5 |

The local, unsigned archive round-trip checked nine digests and five ARM64 executable headers. Four tool digests match the pinned inventory. The AppContainer and fresh app-data override require the explicit development build. See [exact-candidate QA](QA_REPORT.md) and the [three promotion stages](engineering/RELEASE_BLOCKERS.md).

### Mission 014 decision

**PARTIALLY VERIFIED.** The same frozen 0.1.10 executable completed the Download, composition, simultaneous Studio render, and active shutdown fixtures. Ctrl+E worked in the sampled Studio conditions. Narrator still announced one Save twice, and cancelling during Studio preparation exposed incorrect feedback. Keep 0.1.7 active until the affected local gates are satisfied. Retain 0.1.10 as a local, unsigned development archive. Private-beta and commercial gates are tracked independently. [QA report](QA_REPORT.md) · [Release blockers](engineering/RELEASE_BLOCKERS.md)


## Mission 015 frozen 0.1.11 candidate

| Artifact | SHA-256 |
| --- | --- |
| XEN Media Downloader 0.1.11 development ZIP | F8B1FFEDA80B6CABAB87DFC2952A12FC4DD8FEC022A463D3E558ADE9CE18246D |
| Extracted 0.1.11 executable | A966165A0BA4B39862617506A93DE79C0ACDD75693847228E754ED042B26CA9F |
| Active 0.1.7 executable | E7400979EA504009CB55632071851E545A36496A893EA8A1BF12261DB3C338D5 |
| Preserved 0.1.7 ZIP | 69EB6E70EF926707D4C95240102E18014E578FE5EE8DADD51DF50157EA9C136F |

[Candidate ZIP](../.toolchain/XEN-Media-Downloader-0.1.11-mission-015-dev-win-arm64.zip) · [Nine-file manifest and ARM64 headers](../.toolchain/mission-015-candidate-manifest.json)

**PARTIALLY VERIFIED. Keep 0.1.7 active.** The exact 0.1.11 archive passed core Studio, sampled Narrator Save and simultaneous Download/Studio tests. A pre-journal Download interruption left an unowned-by-recovery stage under the disposable destination. The post-journal replay recovered the interrupted job and preserved completed history. Narrator also repeated the cancellation announcement twice. The local recovery and accessibility issues hold promotion. First-use Windows prompting remains tracked. The continued separate-account, hardware and commercial gates retain their existing scope. [QA evidence](QA_REPORT.md) · [Promotion gates](engineering/RELEASE_BLOCKERS.md)


## Mission 016 frozen 0.1.12 revision 2

**Local decision** Keep 0.1.7 active. Revision 2 repaired the process-loss Download staging defect and passed the native regression suites. Exact candidate runs proved the key Download formats, queue and recovery paths, Studio composition and recovery, and independent concurrent operation. A OneDrive-backed settings write and Studio import failed with Windows error 5. Studio and active Download close passed with local temporary data, and the causes of the denials remain unconfirmed. Three settled Windows Narrator cancellations spoke once each. One earlier sample captured no phrase. Release closure requires resolving the affected environments and proving dependable speech across the relevant focus transitions. Keep both 0.1.12 revisions and the 0.1.11 archive. Revision 1 failed its staging timestamp test on the desktop.

| Artifact | SHA-256 |
| --- | --- |
| Active 0.1.7 executable | `E7400979EA504009CB55632071851E545A36496A893EA8A1BF12261DB3C338D5` |
| 0.1.7 rollback ZIP | `69EB6E70EF926707D4C95240102E18014E578FE5EE8DADD51DF50157EA9C136F` |
| Archived 0.1.11 Mission 015 ZIP | `F8B1FFEDA80B6CABAB87DFC2952A12FC4DD8FEC022A463D3E558ADE9CE18246D` |
| Frozen 0.1.12 revision 2 ZIP | `763488D4827695E5CEC614F3576C6512C0C3EA02D24D48D0D6820287A3D043DA` |
| Frozen 0.1.12 revision 2 executable | `723FBCB0D4DE4D4CEE8E1D1578C8C58BC89E27D9A715575C15FD437DD4094589` |

The ARM64 package was cleanly extracted and verified by manifest. Private-beta and public-release gates remain open, including separate account, hardware, signing, distribution and update work. The owner account used fresh isolated app data. No Windows Firewall exception was granted. [QA details](QA_REPORT.md) · [Frozen manifest](../.toolchain/mission-016-r2-candidate-manifest.json) · [Release blockers](engineering/RELEASE_BLOCKERS.md)


## Mission 017 local launch decision

**Owner's Surface Pro X — qualified and promoted.** The project-root launcher is 0.1.13. The exact frozen executable passed the core Download, Studio, concurrent operation and recovery checks. Expect ordinary, locally available sources and writable local app-data and destination files. The two reproduced settings-lock controls demonstrated safe behavior with short and sustained locks. An older Studio prelaunch denial remains unattributed. The composition and relink passed with the current candidate in the same type of OneDrive-backed test location. The operating system protections and grants stay intact.

The owner directly heard and followed Narrator in XEN. Application traces verified the critical terminal state and focus paths. One exact cancellation Recap sample omitted the phrase. This capture result does not block the local release. Per-action human observations, native accessibility event counts, continuous physical keyboard and touch remain open. Preserve separate-account, independent hardware, first-use behavior, signing and distribution checks for external qualification.

| Artifact | SHA-256 |
| --- | --- |
| Active 0.1.13 executable | `72D643C7C9375BD0A81E29754004E57DAB8B3D09C9D553B0601DD8B2D31DD221` |
| Qualified ARM64 development ZIP | `192927D9F520E3CD7614E1DA87507BE34C4D5C4F92DBE592609AEA5BE514BEAF` |
| Preserved 0.1.7 executable | `E7400979EA504009CB55632071851E545A36496A893EA8A1BF12261DB3C338D5` |
| Preserved 0.1.7 rollback ZIP | `69EB6E70EF926707D4C95240102E18014E578FE5EE8DADD51DF50157EA9C136F` |

The 0.1.7 rollback executable now lives under `.toolchain/mission-017/rollback-0.1.7`. Reference it when rechecking the historic root launcher hash. Rollback replaces the executable after closing XEN and verifying the archived hash. Tool binaries match. The original settings remain in use, with a private backup in LocalAppData. The promoted executable passed its workspace smoke and reopened normally. [Frozen manifest](../.toolchain/mission-017/frozen-manifest.json) · [Local release log](../.toolchain/mission-017/local-release.log) · [QA](QA_REPORT.md)


## Mission 018 development candidate

Active local release remains 0.1.13 with the verified 0.1.7 rollback. Candidate 0.1.14 is a frozen development ZIP with a freshly extracted ARM64 executable. ZIP SHA-256 `842753CC8742B1B67678C22C206B8F28CCB94391AA87AB52FBA647DEED88BEE7`. EXE SHA-256 `9CC7CD052D14E218C6648BF3D5C043563F807934884B5DD6CB79BF3CA6835724`. Retain both versions and their separate evidence. Promotion of 0.1.14 requires a separate decision and explicit authorization under the existing procedure. [Candidate manifest](../.toolchain/mission-018/frozen-manifest.json) · [Mission 018 evidence](QA_REPORT.md)


## Mission 019 local decision and development freeze

0.1.13 remains the active launcher. Exact 0.1.14 automated qualification is verified with the preserved Windows ARM64 artifact and Mission 018 evidence. The owner deferred the supervised workflow and individual Narrator announcements. 0.1.14 promotion remains **AWAITING OWNER VERIFICATION** and explicit authorization. The exact candidates and 0.1.7 rollback remain available locally.

0.1.15 is a frozen local development build with nine verified files and five ARM64 PE headers. ZIP SHA-256 `FD975046004DC55E36CD5589C8807B52D710603A813A9E89F3E78F51E829EBDA`. EXE SHA-256 `DCB35402CCD83313E55950600AE38C7397399956D0690F890877BDC2C60936DD`. Multi-clip media processing requires the existing development AppContainer opt-in. Sequence MP4 export remains open. No public package was published. [Manifest](../.toolchain/mission-019/frozen-manifest.json) · [QA report](QA_REPORT.md)


## Mission 020 Creator Studio development freeze

The qualified 0.1.13 executable remains active. Existing 0.1.14 and 0.1.15 packages and 0.1.7 rollback remain in place. The separately frozen 0.1.16 Windows ARM64 development ZIP retains the Tauri identifier and contains nine hash-verified files, including five ARM64 PE binaries. The 0.1.16 EXE uses the XEN Creator Studio display identity. Use the existing AppContainer development opt-in for sequence export.

ZIP SHA-256 `67DA5F4FFB20B5E9AC05361636EDDDE3EF63FC54AABA9D40C0DB05D3154F141C`. EXE SHA-256 `19ECF828C1F1060A5BDD4CBED505E65FC8B0F08D88560169831ADB9B8C5CFF4D`. Desktop behavior, sampled isolation, sequence recovery, and released artifact preservation were tested locally. Owner verification and promotion authorization remain pending. No public installer or update channel was activated. [Manifest](../.toolchain/mission-020/frozen-manifest.json) · [QA evidence](QA_REPORT.md) · [Windows architecture](engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md)

## Mission 021 promotion

The active release remains 0.1.13. Production promotion requires exact-artifact Download, Studio, security, per-user installation, data compatibility and rollback evidence, plus explicit owner authorization. Keep the signed local tested release workflow and future Authenticode and public distribution requirements distinct.

### Release disposition

| Gate | Mission 021 disposition |
| --- | --- |
| Exact archive, single-clip legacy and multi-clip Studio, Download, formatting and native gates | VERIFIED |
| Separate per-user development installation, shortcuts and version-bound local signed update | VERIFIED |
| Separate development settings, history, rollback, incompatible settings and missing runtime tool | VERIFIED |
| Production-identity setup | PARTIALLY VERIFIED. Branded exact wizard and destination checked. Complete a separate standard-account install and data replay before approval. |
| Human walkthrough, operation-specific Narrator speech and physical interaction | DEFERRED. General Narrator use remains human-observed. |
| Physical disk exhaustion, interruption during installer writes and power loss | NOT TESTED. Simulated insufficient-capacity check and interrupted package transfer passed. |
| Authenticode and production update distribution | DEFERRED. No publisher-trust claim for local updater signatures. |
| Active production promotion | Gated by exact production-identity qualification and explicit owner authorization. The active version remains portable 0.1.13. |

Evidence is under .toolchain/mission-021. The Windows lifecycle runbook carries the executable and installer digests and verification details. Mission 022 remains a roadmap entry.

## Mission 021B

Mission 021B separates personal installation from external distribution. Debug-only app-data selection and release-mode worker feature gating prevented approval of 0.1.17. The hardened local candidate uses 0.1.19. Owner activation is a separate approval.

The exact installed native Help action opened production Updates and displayed the unavailable status. Audio-on preview playback stopped at 0.02 seconds with no HTML media error. Muted playback advanced. The same result reproduced in frozen 0.1.17 using ordinary Windows known-folder paths and a disposable application profile. Independent Windows media playback of the verified MP4 opened the media and stayed at zero in both environments. This establishes a shared playback limitation in the tested environment and leaves its root cause open. Motion preview with mute, file audio, and complete exported audio/video decoding passed. The owner authorization request identifies this limitation. The guarded activation procedure still requires explicit authorization.

## Mission 021C

Local XEN Creator Studio 0.1.19 is activated from the owner-approved frozen installer. The primary Desktop link and Start menu link target the per-user ARM64 executable at C:\Users\frank\AppData\Local\XEN Creator Studio\XEN Creator Studio.exe. The 0.1.13 executable and verified private snapshots remain available for rollback. Production distribution and the production update service are still separate and unavailable. Audio-on preview remains open under XEN-PLAY-001. Authenticode, separate-account qualification, and public updates remain unqualified.

## Mission 022 readiness

| Level | Evidence |
| --- | --- |
| Local activation | 0.1.19 remains owner-approved and installed. Its binary, live settings, prior installer and tested rollback match the frozen record. |
| Development readiness | 0.1.20 builds on Windows ARM64. The Media Library foundation and pre-existing isolated regression suites are available for continued qualification. |
| Release-candidate readiness | Pending exact desktop replay and installer qualification. Keep .toolchain/mission-022/candidate/0.1.20 as the unsigned local build freeze. |
| Public distribution readiness | Pending independent standard-account testing, Authenticode, production update infrastructure, commercial legal review, physical input coverage and action-specific audible accessibility. |
| Production readiness | Pending public release gates and the inherited production requirements. |

0.1.20 setup SHA-256 is F9FDB0119915BCC19E600841CD955A4D64F79B6908A5C3ACF2A96581D5344649. The frozen application SHA-256 is 3C80E3BA04BF48EF5F85F0E7F925D63BE56E524EE4175F590F8E43A581EDA30E. The development installer was packaged separately from the active release.

## Mission 022B decision

Installed 0.1.19 remains locally activated. The separate unsigned Windows ARM64 0.1.21 freeze is development-ready with partial exact desktop qualification. Its native multi-file, catalog migration, bulk tag search, Studio batch, export and completed-history bridge passed. The disposable executable startup preserved 0.1.19 settings and 11 history rows. Actual installer upgrade and rollback, independent standard-account evidence, hardware audio, physical keyboard and touch, operation-specific Narrator, and the remaining production gates remain open. [Exact hashes and evidence](engineering/XEN_MISSION_022B_REPORT.md)

The exact 0.1.21 audio-bearing clip reached eight seconds with the control unmuted. The silent WASAPI check also advanced on the sole Surface endpoint in the same session. The prior failure remains documented as intermittent evidence. Audible output and audio/video synchronization still need verification.

## Mission 022C decision

| Level | State |
| --- | --- |
| Development readiness | 0.1.22 built and frozen for Windows ARM64, with exact disposable catalog and Studio replay. |
| Release-candidate readiness | Partial. Independent installer and rollback, recurring Windows Security attribution, and remaining acceptance evidence are open. |
| Local activation | 0.1.19 remains owner-approved and installed. 0.1.22 promotion is pending the applicable gates and explicit authorization. |
| Public distribution | Open. Authenticode, production updates, commercial review, and applicable hardware and accessibility work remain. |
| Production | Open. The separate production obligations remain in force. |

[Exact hashes, backup and rollback procedures, and remaining evidence](engineering/XEN_MISSION_022C_REPORT.md)

## Mission 022C gallery refinement decision

0.1.23 is the current unsigned development freeze. Exact fresh and copied-profile replays passed the recorded gallery paths. Local activation stays on 0.1.19. Independent installation and rollback were deferred by the owner and remain separate release gates. Historical copies, Windows Security prompt attribution, audible/human accessibility, Authenticode, commercial and production updater gates stay distinct. [Exact hashes and conditions](engineering/XEN_MISSION_022C_GALLERY_REFINEMENT.md)

## Mission 022D

Retain 0.1.23 for development and isolated QA. Release-candidate readiness is partial, local activation remains at 0.1.19, and public distribution and production remain blocked. Prompt attribution, deferred independent NSIS upgrade and rollback, and applicable acceptance, signing, audio, accessibility and production gates remain open. [Five readiness decisions and independent procedure](engineering/XEN_MISSION_022D_REPORT.md)

## Mission 023

Unsigned native ARM64 0.1.24 is the frozen development candidate. Development passed on the Surface Pro X within the measured workload. Release-candidate readiness is partial. The active owner install remains 0.1.19. Public distribution and production are blocked pending installer/recovery qualification, signing, human accessibility and audio, security prompt attribution, production update infrastructure and other retained gates. [Hashes, proof and limits](engineering/XEN_MISSION_023_REPORT.md#y-frozen-arm64-candidate)

## Mission 024

Frozen 0.1.25 is the unsigned Windows ARM64 development candidate for audio production. Development verification passed. Release-candidate qualification remains partial, local activation stays on 0.1.19, and public distribution and production remain blocked. Keep the independent installation, audio, human accessibility, Windows Security attribution, signing, commercial and updater gates. Voice generation awaits separately authorized model qualification. [Candidate and evidence](engineering/XEN_MISSION_024_REPORT.md)

## Mission 024B candidate

0.1.26 is a frozen Windows ARM64 development candidate with Voice Studio, an unsigned NSIS artifact and a separate optional local Piper pack. Exact ordinary and disposable instrumented desktop replays passed. Independent standard-user installer upgrade and rollback, activation, distribution and public production remain governed by the continuing gates. [A–Z evidence](engineering/XEN_MISSION_024B_REPORT.md)

## Mission 026E local qualification

The exact unsigned Windows ARM64 0.1.33 freeze corrects the reproduced Production templates race. Fresh and reused isolated profiles replayed navigation and instantiation. Exact copied-profile startup and restart retained all 11 0.1.19 history rows. A private verified backup includes the active 0.1.19 installation files, app data, shortcuts, NSIS registration and exact 0.1.19 setup. Independent NSIS upgrade and rollback remain blocked in the active Windows session because its registration is shared. Live activation requires successful independent qualification and explicit owner authorization. [Qualification and owner checklist](engineering/XEN_MISSION_026E_REPORT.md)

## Mission 026F installer and portable decision

Use the exact 0.1.33 launcher for controlled portable operation. Keep installed 0.1.19 until independent exact NSIS installation, upgrade and rollback qualify and the owner explicitly authorizes activation. On this Windows 11 Home device, a separately authorized existing standard Windows account is the least resource-intensive local route if its genuine profile and installer boundary pass preflight. Mission 027 engineering readiness is evaluated separately. [026F qualification](engineering/XEN_MISSION_026F_REPORT.md)
