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
