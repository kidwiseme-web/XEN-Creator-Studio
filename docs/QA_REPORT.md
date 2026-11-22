# Mission 002 QA report

Test host is the Surface Pro X running Windows 11 25H2 ARM64. See [platform compatibility](PLATFORM_COMPATIBILITY.md) for source permissions, URLs, and outcomes.

## Confirmed findings and changes

- **Skipped fragments could be reported as complete.** The installed downloader returned exit 0 and produced an MP4 after a synthetic DASH endpoint returned HTTP 404 for a video fragment. With the fix, yt-dlp aborts and exits 1. FFprobe additionally rejects clearly shorter outputs when the source provides a duration. Legitimate rounding and container padding have a tolerance. Mid-stream failures can leave a timestamp gap even when length looks normal, so the fragment abort is the primary check.
- **Progress can restart between tracks.** yt-dlp reports video and audio counters independently. XEN now labels track progress and limits the update rate. The existing progress UI stays responsive while download and conversion run on a Rust worker thread.
- **Authentication errors gave irrelevant instructions.** The Reddit extractor returned an account authentication requirement. The app now reports access-restricted media without passing along the tool's browser-cookie instructions.
- **Concurrent windows can overwrite shared settings.** The prior process used a per-instance settings cache and each instance saved a complete copy. The first Tauri plugin now routes a second launch to the active window.
- **MP4 selection could favor codecs with weaker Windows playback coverage.** Observed AV1 and VP9 MP4 outputs. Explicit MP4 mode now prefers H.264 and AAC at equivalent resolution when present. The packaged Short downloaded with H.264 at 1920px frame height without transcoding video. [Microsoft's Windows codec table](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/supported-codecs)
- **Production tool selection included a workstation fallback.** Release builds now require sibling tools. Debug builds keep the source-tree fallback for development. The local packaging script verifies ARM64 PE headers for the application, yt-dlp, FFmpeg and FFprobe.
- **Verification accepted any detected demuxer.** FFprobe now accepts a list of standalone media demuxers, uses only the file protocol, and requires identified codecs with readable packets. History actions require regular files.

## Security and reliability review

- User URLs pass a length, scheme, host, and credential check, and are passed as a single argument after the option terminator. Programs are launched directly by absolute executable path. Config files, plugin discovery, and remote JavaScript components are disabled. Stored titles are rendered as text. On-disk names are sanitized and length-limited, and an atomic no-replace move prevents conflicts.
- XEN is an interactive local desktop app. Users can point it at local or private HTTP resources. Extractor redirects and uploaded manifests can request additional network locations. XEN does not apply an outbound private-IP policy or DNS rebinding filter. That is a residual boundary if remote or automatic URL intake is added.
- Downloads stage underneath the chosen destination. Cancellation tears down the job and its subprocess tree, then removes staging. A process or machine termination can leave staging behind. Windows folder and tool access use the launching user's permissions.
- The app permits one active download and intentionally supports repeated saves as distinct files. It does not maintain a download queue or resume state across restarts. Network requests have a 20-second socket timeout and bounded retries. Full-file verification has a size-adjusted timeout. Transfers have no total job time limit and can be cancelled.
- Portable media executables are trusted local dependencies. Their Mission 001 release digests were checked at acquisition. Replacing a sibling executable with a different one changes what the app runs. The portable archive carries the media tool licenses and upstream source references.
- The Codex Security managed workbench timed out after 300 seconds during startup. The Mission 002 report reflects a direct local source audit and the named regression tests.

## Build, automated tests, and desktop

**Status on November 21, 2026 — PARTIALLY VERIFIED.**

| Check | Result |
| --- | --- |
| TypeScript and Vite production assets | Passed. |
| Rust format check and Cargo check for ARM64 | Passed. |
| Native unit tests | 3 passed. URL validation, Unicode and long-title handling, and source duration tolerance. |
| Native integration tests | 4 passed. Real 180p and 1080p DASH, separate and combined streams, MP4 and audio-only input, MP3 conversion, duplicate names and identical bytes, unsupported URL, HTTP 404, unavailable resolution, missing audio, invalid container, unavailable merger, invalid destination, an interrupted transfer, cancellation, and the live MDN download. |
| Production build | Optimized `aarch64-pc-windows-msvc` executable built successfully. |
| Portable package | ARM64 PE checks passed for the GUI and all three tools. Extracted and validated all bundled tool hashes. The extracted GUI launched and completed the desktop tests. |
| Windows visuals and native picker | Observed the live desktop window and the native Windows folder dialog. Confirmed Downloads in the picker and verified the dialog returned to the app. Also visually inspected the actual metadata and loaded thumbnail from the running WebView. |
| End-to-end desktop flow | URL input, Analyze, metadata, thumbnail, resolution selection, Download, progress, Cancel, staging cleanup, destination persistence, history, process restart, and duplicate launch all passed. Windows accepted Open file and Show in folder. Media Player opened on a separate native click. The playback inspection approval timed out, so decoded playback and audible sound in the default player remain unverified. |

The first integration run failed on an assertion written for the old generic HTTP 404 text. The next run correctly rejected a missing merger with a completed-file error, which the test had expected to mention FFmpeg explicitly. The adjusted assertions matched the observed safe failures. All four integration cases passed in the final run.

The packaged app downloaded the complete MDN sample and matched its source SHA-256. The separate FFprobe check counted 234 H.264 packets and 335 AAC packets. The packaged app also downloaded the authorized Blender Studio Short and selected H.264 at 1920px frame height. The test restored the user's Downloads destination and kept the verified test entries. A [rendered desktop snapshot](../.toolchain/mission-002-qa-1795250000336/desktop-metadata.png) shows the analyzed YouTube result.

The verified release replaced the project-root launcher and reopened successfully. A digest-matched Mission 001 backup remains in `.toolchain/mission-001-recovery`.

- Launcher SHA-256 `E4A65FF5DEC362D834C267DF49E50F8883914C361190CDF231D7FCFAFAA90883`
- [Portable ARM64 ZIP](../artifacts/XEN-Media-Downloader-0.1.0-win-arm64.zip) SHA-256 `37040E01F6CC7749D1CAB9C13EA50C039928ED69DB23C71114E8998689B3969D`

## Later work

Recommended Mission 003 is to build a rights-cleared corpus for the remaining platforms and complete clean-profile playback and fault testing. Full-disk behavior, ACL denial with an existing folder, hard shutdown during transfer, rejection of otherwise well-formed unsupported codecs, and a muxer failure after FFmpeg starts remain unverified. A persistent download queue is outside the current implementation.

# Mission 003 automated QA

The native Windows ARM64 production candidate is version 0.1.1. The TypeScript production check, Rust formatting and locked ARM64 check passed. Rust unit tests passed 8 of 8, including four network-guard tests. The live native integration run passed 5 of 5.

| Reliability check | Evidence |
| --- | --- |
| Separate and combined media | Real H.264/AAC DASH tracks merged at the selected resolution, direct MP4 passed, and FFmpeg generated verified MP3 output. |
| Interrupted transport and missing fragments | A dropped response body, HTTP 404 and a missing DASH fragment returned errors. The test checked the destination for stray files. |
| Cancellation and cleanup | Cancellation during real bytes transferred and during a running FFmpeg mux terminated the process job. The tests checked staging cleanup and that the known completed file survived. |
| FFmpeg failure | Missing executable and a started FFmpeg process with an unavailable output path both failed. Neither created a completed test output. |
| Storage errors | Simulated StorageFull and PermissionDenied mapped to actionable messages. An actual nonexistent folder failed safely. Full disk and access-denied ACL behavior on a real volume were not exercised. |
| Filename collisions and duplicate saves | A Windows no-replace move preserved the existing file and the staged file on collision. Repeated successful saves had distinct filenames and identical bytes. |
| Invalid and incomplete media | A malformed MP4, a video-only input where both tracks were required, and a truncated response body failed without adding a completed file. |
| Duration | The unit test exercised allowed rounding and rejection of materially shorter media. The public MDN result remained 7.800 seconds and 834,563 bytes. |

The first production compile exposed two code errors in the host conversion and FFprobe result handling. Both were corrected before successful tests. One packaging invocation used Windows PowerShell 5 rather than PowerShell 7 and could not call its three-argument file move. The documented packaging entry point uses PowerShell 7.

The final live integration suite added a synthetically unrecognized video codec inside an otherwise well-formed MP4. The regular download path refused to report a completed file after FFprobe verification. The same suite compared the measured fixture duration against both matching and materially longer source durations. All five integration cases passed again.

## Mission 003 portable desktop and playback

The package script verified ARM64 PE headers for the GUI and all four tools. Extracted executables matched the release build or the project-local tool hashes. The archive included the readme and three license notices.

The successful second desktop run used an empty WebView2 profile, a PATH limited to Windows and System32, and an allowlist of ordinary Windows environment variables. It exercised local-HTTP denial, a public HTTPS redirect, real metadata and thumbnail display, resolution choice, verified public media downloads, duplicate-instance handoff, and restored history across restart. The original destination was restored. Authorized QA media and its verified history entries were retained. No separate Windows account or clean machine was tested.

The initial desktop run opened Windows' interactive “Pick an app” prompt and timed out waiting on the file association. The successful rerun separated optional shell actions from the core tests. Show in folder was then verified from the promoted GUI by observing Explorer in the QA download directory. The playback sample XEN-rabbit320-ff6a4f8f1f86.mp4 is 7.800 seconds with H.264 and AAC. It matched the official MDN sample SHA-256 d0502ba7824940e90424847cd6094c858bab778703e382a0fbb71db533e4ad30 and decoded completely in FFmpeg. Media Player showed the exact 0.1.1 output filename and rendered the video after it was opened from Explorer. Continuous playback was observed on the byte-identical reference file. The system picker limited observation of the full new-file playback timeline. Audible output remains unverified.

- [Passed desktop run log](../.toolchain/mission-003-desktop-rerun.log)
- [Rendered YouTube metadata and thumbnail](../.toolchain/mission-003-qa-1795252196095/desktop-metadata.png)
- [Portable ARM64 ZIP](../artifacts/XEN-Media-Downloader-0.1.1-win-arm64.zip), SHA-256 8EA4AD11D98CE322F9EC5200DD6C4DAB389280E1C00CE0371E46CB1E82B12469
- Promoted launcher SHA-256 2304F1F36F883F73E1BD468A2E3E0C67CC3F4111678180B49797D7BA1AC6E4E6. The promoted version 0.1.1 opened and responded with the original Downloads destination.
- Mission 002 launcher and archive still match their documented SHA-256 checksums.

# Mission 004 Windows ARM64 QA

The first 0.1.2 candidate passed the production PE checks and was exercised from an extracted folder containing spaces and a non-ASCII character. The exact ZIP entries, four bundled tool hashes, 0.1.2 version information, and embedded 32 × 32 icon were checked. The Windows shell icon matched the project ICO pixel for pixel.

| Windows test | Observed result |
| --- | --- |
| Creation-time job membership and cancellation | A native helper started a grandchild. After cancellation its retained process handle signaled, and the scratch directory and ordinary fixture file were removed. The child had the scoped temporary environment and no inherited proxy/Python/app-data variables. |
| App-level network policy | Loopback, private IPv4 and IPv6, IPv4 and IPv6 link-local, and metadata address tunnels were denied by the test gateway. Synthetic DNS answer sets covered changes and mixed private/public answers. A controlled localhost fixture returned a redirect whose target the thumbnail client refused before following. The allowed public MDN redirect proceeded. |
| OS isolation limits | A job member accessed a harmless neighboring test file and a controlled loopback listener using its ordinary Windows account rights. WASAPI, firewall and user security settings were untouched. |
| Fresh settings and profile | The app started with the Windows Downloads default and empty history. It used a fresh WebView2 directory, Windows-only PATH and sibling media tools. The original settings were restored byte for byte after the run. |
| Unicode and space-containing paths | Both the unpacked executable and download folder used spaces and Unicode. The guarded MDN file matched the source and was saved with the expected output template. |
| Read-only and missing output | The app rejected a missing folder and reported a selected folder removed before download. A real, temporary ACL denying file and subdirectory creation blocked staging and left the destination empty. The test ACL was removed afterward. |
| Instance, history, and shutdown | A duplicate process handed off to the active window. Restart preserved the verified history. Closing the window during an active source download cancelled the operation, removed staging, and added no completed history entry. |
| File associations | Open file and Show in folder returned success through the Windows shell from the extracted app. A separate native snapshot succeeded while each shell request was outstanding. |
| Playback | Open file loaded the 0.1.2 MDN clip in Windows Media Player. Its filename was visible. The video advanced while playing and the player returned to its ready state after completion. FFprobe checked 7.800 seconds, 234 H.264 video packets and 335 AAC audio packets. FFmpeg decoded both streams through the end. Audible device output was unverified. |

The first desktop invocation stopped early because CDP did not relay a rejected string's value to the test harness. The wrapper restored the original settings. The corrected harness reran successfully. The observed anonymous Instagram rate-limit message also exposed the raw extractor instructions. XEN now classifies site rate limits and login redirects into app-owned messages. A unit test covers both branches.

On the first full 0.1.2 run, the public YouTube film, Facebook video, Facebook Reel, native X video and MDN download passed. The Shorts request received an access or availability error. The Instagram Reel was redirected to login under an explicit anonymous rate limit. Those observations do not supersede the successes recorded for their Mission 003 runs.

- [Desktop evidence from the first full run](../.toolchain/mission-004-desktop-rerun.log)
- [Rendered YouTube metadata and thumbnail](../.toolchain/mission-004-qa-1795253994125/desktop-metadata.png)

After the final message-classification change, TypeScript/Vite, Rust formatting, and the locked ARM64 Cargo check passed. Fourteen Rust unit and security tests passed, followed by all five live integration tests. npm audit and the Rust advisory scope are recorded in [release readiness](RELEASE_READINESS.md).

A separate Windows WPF playback probe fired MediaEnded for the exact 0.1.2 file and reported both tracks with a 320 × 240 picture. Windows reported whole seconds at the end (7). FFprobe measured the intact source and saved file at 7.800 seconds. The probe was muted, and the visual Media Player check did not establish physical audio output.

### Final Mission 004 artifact

- [Final portable ARM64 ZIP](../artifacts/XEN-Media-Downloader-0.1.2-win-arm64.zip) SHA-256 4BEDFD7A5D42E2BBB701855C17FE06022630A6C453AE00CB23E20EE4F35E31DC
- Promoted 0.1.2 executable SHA-256 DDA5733AA29C9F3E48BE322386B845703DF4D2196EE3EB6DFB9B098876D54E3A
- [Final platform and portability log](../.toolchain/mission-004-final-desktop.log) and [focused final shutdown and shell log](../.toolchain/mission-004-final-core.log)

The full run of the final executable verified YouTube, Shorts, Facebook video, Facebook Reels and native X. It skipped the explicitly rate-limited Instagram fixture. The 1080p shutdown fixture returned a source access error, so the focused run used the already verified 360p format and closed after the staging directory appeared. The focused run confirmed normal exit, staging cleanup, unchanged history for the cancelled operation, responsive shell dispatch, and exact settings restoration. The earlier full run also closed after observing byte transfer on 1080p. The exact final-package MDN file produced Windows MediaEnded with both tracks present.

The root launcher was replaced only after the final checks and reopened with a responsive 0.1.2 native window. The 0.1.1 recovery artifacts were checked again during promotion.

# Mission 005 queue, interface and format QA

| Test | Observed result |
| --- | --- |
| Queue model | Five Node tests passed. Covered FIFO, paused and busy dispatch, allowed state transitions, cancellation, retry at the tail, HTTPS input rules, capacity, and normalized duplicates. |
| Native regression | Fourteen Rust unit and security cases and five integration cases passed. Covered Windows output paths, proxy denial and redirect behavior, nested-job cancellation, verification, filename safety, controlled M4A and MP3, DASH merging, and interrupted output cleanup. |
| TypeScript and Rust checks | Production frontend build, cargo fmt check, and locked ARM64 Cargo check passed. |
| Real batch | One valid duplicate plus one invalid input were excluded. Two authorized MDN entries from GitHub URLs completed with verified MP4 output. A controlled loopback URL was rejected during native analysis. The queue paused after its active item, resumed, and retried a cancelled pending item at the tail. Active cancellation left no staged file or successful history entry. |
| Large input and session cap | The app required confirmation for a proposed 11-link batch. The test backed out and observed an empty queue. The model capped input against the available row count. |
| Completed history | Fresh settings started with Windows Downloads and empty history. Verified history survived restart. The clear confirmation was exercised and the empty list survived another restart. All three completed files remained. Windows accepted Open file and Show in folder. Both desktop runs restored original settings byte for byte. |
| UI and clipboard | Inspected actual desktop screenshots. The 580px layout fit without horizontal overflow. Explicit enabling and disabling showed and hid the paste control, and opting in left the URL field empty. The real clipboard contents were not read during QA. |
| Authorized formats | The redirected MDN download matched the publisher bytes and decoded as H.264 and AAC through the end. Blender's licensed Big Buck Bunny upload displayed a live thumbnail, format choices and multiple resolutions. XEN saved its 30,760,668-byte source M4A. FFprobe found AAC audio only at 634.624 seconds and FFmpeg decoded it through the end. |
| Performance | Four seconds of idle sampling reported 0.000 CPU seconds and 30.9 MiB working set for the XEN host. This sample excludes WebView2 subprocesses and does not establish peak usage. The frontend build reported 75.55 kB gzipped JavaScript and 3.02 kB gzipped CSS. |
| Portable ARM64 | The optimized 0.1.3 executable and all four sibling binaries passed ARM64 PE and extracted hash checks. Desktop QA ran from a Unicode-containing path with a Windows-only PATH and a fresh WebView2 profile. The promoted launcher reopened and responded. |

- [Queue smoke log](../.toolchain/mission-005-desktop.log)
- [Live audio smoke log](../.toolchain/mission-005-audio.log)
- [Batch workspace](../.toolchain/mission-005-qa-1795269283606/batch-queue.png)
- [Narrow layout](../.toolchain/mission-005-qa-1795269283606/narrow-download.png)
- [Analyzed YouTube and format choices](../.toolchain/mission-005-qa-1795269395705/available-formats.png)


# Mission 006 QA · November 21, 2026

## Automated and portable validation

| Check | Result |
| --- | --- |
| Frontend and native compilation | TypeScript, Vite, Rust formatting and locked Windows ARM64 Cargo check passed. npm audit reported zero advisories. |
| Model tests | 7 passed, 0 failed. FIFO, explicit resume, state transitions, cancellation, retry, deduplication, capacity and playlist routing. |
| Native unit/security tests | 21 passed, 0 failed. Eight cases are intentionally ignored by the unit command. Five integration cases ran separately and all passed. Three helper cases are launched by their parent subprocess tests. |
| Native integration | Five passed with a real generated DASH/HTTP fixture or authorized live HTTPS. Includes distinct H.264/AAC stream merge, compatible MP4, MP3, FFmpeg failure, cancellation during mux, partial media failure and public media. |
| Portable smoke test | Extracted ARM64 build used a Unicode path, Windows-only PATH and a fresh WebView2 profile. Checked empty settings, saved folder, single-instance handoff, restart, local HTTP rejection, GitHub redirect, full decode and byte match against the 834,563-byte MDN fixture, opening and revealing the saved file. |
| Live restart and forced termination | Queue and history survived a normal restart. Terminating the portable process during metadata restored the active row as Interrupted and left the following row paused. Termination with a registered transfer isolated its stage. Retrying both rows completed serially. Graceful close during a public transfer removed active staging and preserved history. |
| Persistence failure fixtures | Controlled tests cover persisted Processing (including a mux interruption state), an uncommitted settings write, a verified file already renamed before history commit, an incomplete stage, an existing destination and duplicate recovery. Process-level termination timed inside FFmpeg or the exact history write remains unverified. |
| Live playlist | Blender Studio's [Project Gold](https://www.youtube.com/playlist?list=PLav47HAVZMjnTdm25KnxGkL8e1sPRt8A2) showed seven entries, left the queue empty until a selection, enqueued exactly one selected member, and removed it on request. Tests cover the 100-entry parser bound and unsupported or unavailable members. |
| Real Windows clipboard | Valid HTTPS populated Single link. Unsupported FTP and plain text produced a validation message. Empty clipboard produced the no-text message. Multiline HTTPS switched to Batch links with no automatic queue or history changes. A separate native process held the open clipboard with a window handle, and both the native command and UI returned the busy error. Opt-in and restoration passed. |
| Live audio | Big Buck Bunny produced an AAC-only M4A at 634.624 s and 30,760,668 bytes, and an MP3 at 634.624 s and 19,228,461 bytes. FFprobe confirmed a readable audio track and no video in each. |
| Platforms | Six verified, two blocked and two untested for the ten required categories. Vimeo also blocked. See [platform compatibility](PLATFORM_COMPATIBILITY.md). |

Early desktop harness runs failed when an assertion sampled a stale alert, the clipboard lock had no window owner, the shutdown assertion included an intentionally quarantined folder, or the harness left the Batch links tab open before a Single link check. The affected assertions passed after the harness corrections. The tested release binary stayed the same. Settings restoration returned SHA-256 5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99.

## Windows process-tree measurements

A Toolhelp process-tree snapshot followed the Tauri host and its subtree, with a 200 ms timer plus sampling overhead. Values are sampled CPU time across observed processes, so short-lived processes and the tail after the last sample may be missed. Working sets sum per-process values and can count shared pages more than once. Each memory number is the stage peak. CPU time can exceed wall time when processes run concurrently.

| Scenario | Sampled wall time | Sampled CPU time | Peak working set | Peak private bytes |
| --- | ---: | ---: | ---: | ---: |
| Initial idle | 2.01 s | 0.109 s | 428 MiB | 172 MiB |
| Two public MDN jobs, serial retry | 15.15 s | 10.781 s | 545 MiB | 255 MiB |
| YouTube playlist preview and UI selection | 4.36 s | 1.922 s | 540 MiB | 257 MiB |
| YouTube 360p MP4 download and verification | 8.11 s | 4.766 s | 860 MiB | 544 MiB |
| Facebook standard MP4 download and FFprobe | 5.38 s | 3.156 s | 563 MiB | 259 MiB |
| YouTube source and MP3 conversion | 15.99 s | 16.500 s | 780 MiB | 481 MiB |
| Idle after repeated operations | 3.08 s | 0.047 s | 426 MiB | 155 MiB |
| Normal shutdown and observation | 5.98 s | 0.391 s | 448 MiB | 155 MiB |

The runs observed Tauri, WebView2, conhost, yt-dlp, Deno, FFmpeg and FFprobe. The first zero-process shutdown sample was 3.53 s after the first shutdown sample. The short idle comparison showed no sustained private memory increase. Longer-run growth and throughput at the full queue limit remain unmeasured.

Raw evidence is local under .toolchain/mission-006-qa-1795271643582 and .toolchain/mission-006-qa-1795271939533. Logs are .toolchain/mission-006-desktop.log and .toolchain/mission-006-supplemental-final.log.

# Mission 008 Studio and desktop QA

November 21, 2026 · Optimized Windows ARM64 0.1.5 · Surface Pro X SQ1

## Extracted desktop workflow

The extracted candidate starts from a Unicode path and uses the portable tools. Home, Download, Studio, Settings and Help opened. The native File, Edit, View, Tools, Window and Help menus were present. The isolated run drove actual Windows pickers and verified the same WebView2 instance throughout each workspace change. The original XEN settings hash was restored after testing.

- Queued Blender's authorized Big Buck Bunny and a direct MDN fixture. Switched from Download to Studio while a queue row was active. Imported a read-only Unicode 320 × 180 video, played and paused it, sought five times, set trim boundaries, previewed the selection and saved the project. Returning to Download found both original IDs exactly once in history with no queued replays. Returning to Studio preserved the trim and project name.
- Trim input 1.23–3.77 s aligned to 1.233–3.767 s, with start inclusive and end exclusive. The verified 63,283-byte MP4 had 76 H.264 frames, AAC audio and 2.534 s duration. Each decoded video frame matched the intended synthetic luma sequence (source indices 37–112, within codec quantization tolerance). Full decode completed without error.
- A normal quit and restart preserved download history. Opening the saved Unicode .xenproj and selecting its original source restored the exact trim and a playable preview source. Native storage tests reject damaged JSON and a missing source, and preserve existing files on Save As collisions. Source hashes before and after desktop editing matched.
- A separate native test imported, proxied and exported a silent VFR file at 640 × 360. It also verified refusal to overwrite an existing export and simulated the insufficient-space guard. Playback work covered play, pause, five seeks, mute and restart. Actual speaker output and alternate hardware encoder presets were not evaluated.
- WebView2 exposed accessible names for Trim start, Trim end, Playback position, Preview volume and Export MP4. Tab moved focus between timestamp fields with a visible focus indicator. Enter applied the typed trim, and arrow keys adjusted by one frame. Sampled contrast ratios were 16.66:1 text, 7.50:1 secondary text on panels, 9.03:1 focus and 10.33:1 primary button text. The native file dialogs were driven with desktop input. Full mouse-free dialog traversal, Narrator speech, actual Windows scaling and formal conformance remain open.

Earlier desktop harness attempts failed to locate an owned picker or deliver a media playback gesture. The successful retry used the real pickers and WebView2 user-gesture input and ran against the same candidate.

## Performance

Five WebView2 seek samples were 48, 29, 223, 242 and 223 ms from request through ready state and position confirmation (median 223 ms). This is a short generated fixture, with polling overhead included. The full process tree reached 588 MiB of private bytes and 895 MiB aggregate working set during the combined download/Studio path. The small Studio export stage peaked at 336 MiB private bytes and 761 MiB aggregate working set, including the WebView2 renderer and the save dialog. Toolhelp samples can miss short helpers and shared working-set pages can be counted more than once. Interactive import and export timing includes time waiting on native pickers. The two focused native runs took 3.89 s for import, proxy and verified CFR export plus guards, and 7.58 s for the analogous silent VFR fixture.

Evidence is under .toolchain/mission-008-qa-1795275633618 with studio-results.json, studio-export.png, and process-tree.ndjson, plus .toolchain/mission-008-core.log.


## Mission 008 downloader regressions and automated checks

On the extracted 0.1.5 candidate, the live Studio cross-workspace batch saved the authorized 743,401,692-byte Blender YouTube fixture as 3,840 × 2,160 AV1/AAC MP4, 634.624 s. A later 360p repeat returned an access denial. The separate public regression run verified native media from YouTube Shorts, Facebook standard video, Facebook Reels, Instagram Reels and X. The previously restricted TikTok, Reddit and Vimeo fixtures still returned access restrictions. No credentials were used.

The candidate also passed the public HTTPS redirect fixture with exact known bytes and full decode, loopback HTTP rejection in production, pending queue restart, forced interruption in analysis and transfer, manual retry, history restoration, live playlist selection, all six actual clipboard cases, and native shell open/reveal. The M4A output was 30,760,668 bytes and 634.624 s with AAC only. MP3 and native download cancellation passed the ARM64 media fixture suite. The long desktop suite missed one graceful-close assertion under load. The isolated rerun on the same candidate closed during an active authorized download, removed its staging and preserved history.

Nine Node tests and 26 Rust unit tests passed, with TypeScript, Rust formatting and ARM64 compilation checks green. All five downloader integrations passed when run explicitly. Native Studio integration was run separately on CFR/audio and silent VFR sources. For the latter, cancellation after render progress produced no published file and the isolated stage was removed. Corrupted JSON, missing paths, exhausted space, range limits and refusal to replace an existing output were covered by native tests. The packaged desktop smoke did not exercise every Studio failure scenario.

Download regression evidence is .toolchain/mission-008-download-regression.log and .toolchain/mission-008-active-close.log. The exact public rows are in .toolchain/mission-006-qa-1795275958476/platform-results.json.


After promotion, the native View menu successfully opened Studio from Download. Windows Narrator started its background process, but its setup did not expose a targetable window and spoken output could not be verified in the session. The temporary Narrator processes were gone after the check. The promoted XEN window stayed responsive.
## Mission 009 verification method

Run the native tests and the authorized integration suite using scripts/native.ps1. The extracted-package workflow is in scripts/composition-qa.mjs and runs through scripts/integration.mjs --desktop with XEN_TEST_STUDIO=1, XEN_TEST_COMPOSITION=1 and isolated settings. The harness uses generated Audio.mkv, Silent.mkv, Intro.png, Outro.jpg and Still.webp files from .toolchain/mission-009-fixtures. Picker inputs go through Windows. WebView2 keyboard activation, focus and accessibility tree checks are available inside the harness. The Windows Narrator interaction and actual scaling checks are recorded separately below.

Final native fixtures verified 286 frames over 9.533333 seconds with AAC and 165 frames over 5.5 seconds for the silent VFR source. Color sampling proved the segment changes in preview and export, and the export verifier fully decoded the result. PNG and JPEG were rendered. WebP was loaded and normalized. Synthetic journal interruptions covered preparation, an unverified stage, a verified stage before publication, and a matching file already published. The legacy cancellation fixture exposed an encode that did not report positive timestamp progress. The revised renderer also reads FFmpeg frame progress. The fixture then cancelled successfully, with no partial result published.

### Candidate evidence

The extracted first build completed the critical workflow with an active authorized queue when Studio opened. MP4 output was H.264 plus AAC, 285 decoded video frames over 9.500000 seconds, and 83,049 bytes. FFmpeg decoded the complete export. Two authorized jobs appeared exactly once each in history. Studio retained its trim and card settings across the workspace round trip and source hashes matched. The explicit reboot check restored the Save As copy and reattached the original video, PNG and JPEG through separate pickers. Its normal settings were restored byte for byte.

The initial candidate passed real YouTube (28,523,658 bytes), YouTube Shorts (1,430,397), Facebook videos (57,468,148), Facebook Reels (2,605,755), Instagram Reels (3,194,470) and X (2,939,324). Batch order, paused restart, crash during analysis and transfer, manual retry, clipboard controls and seven-entry live playlist preview also passed. The long run reached both shell commands, then the PowerShell close helper timed out before it returned, which prevented that run from reaching active shutdown. The revised harness separates helper timing from the observed native process exit.

The 45-second 320 x 180 silent VFR fixture completed twelve seeks across three cycles and about 31 seconds of measured play/seek activity. The native host and WebView2 process group accounted for approximately 22.36 CPU-seconds over a 30.25-second sample window, 681 MiB summed working-set peak and 284 MiB private-memory peak. The initial concurrent import/download phase reached 943 MiB summed working set and 616 MiB private memory. The composition preview phase reached 811/384 MiB and the export phase 757/328 MiB. Those phase totals include picker and idle time and shared pages may be counted in more than one process. Five composition seeks took 9 to 219 ms with 200 ms polling. These runs cannot establish long-term leak freedom or high-resolution capacity.

Artifacts and raw evidence are local under .toolchain. The initial composition result is in mission-009-qa-1795279363191/composition-results.json. Reopen and longer playback are in mission-009-qa-1795279628137/composition-results.json. Authorized platform results are in mission-006-qa-1795279808011/platform-results.json. Native core integration had 5 passes. The revised source passed 28 Rust unit checks, 9 JavaScript checks and both native Studio fixture checks.

### Crash windows still open

Unit fixtures exercised startup recovery at staged journal boundaries. Forced application or power loss at every Studio instruction boundary still needs direct testing. Creation of the empty stage precedes its journal commit. A crash there can leave an empty sibling directory with no receipt. An OS power loss between file persistence and directory metadata persistence has no completed test. The file identity precheck on Save leaves a small external concurrent-writer window. Recovery never auto-publishes an identified staged file.


### Windows accessibility and downloader follow-up

The WebView automation exposed named image, duration, display mode, preview and export controls. It verified the visible duration-to-mode focus order, no horizontal overflow at 960, 760 and 580 CSS pixels, inspector collapse, and forced-colors and reduced-motion media features. The final app displayed the composition at the actual Windows 200% baseline and at 175%, where Save As also opened its native dialog. Windows display scale was restored to 200%.

Windows Narrator started and its reading focus was visible on Studio. Tab focused the outro duration field and Narrator commands moved its reading focus to the display-mode label. Narrator was switched off again. This observed interaction covers those controls only. Spoken output and the full Narrator workflow were not captured. The original Save As accelerator did not open the picker in the first run. The release adds a visible Save As button.

The isolated shutdown replay passed with a public transfer active. XEN exited, cleared its active staging directory and had the same history after restart. The prior suite diagnosed a PowerShell helper timeout, which alone cannot establish that the app worker was hung. The isolated audio and shell replay verified an AAC-only M4A at 634.624 seconds and Windows acceptance of Open file and Show in folder. The core real DASH suite verified MP3 conversion. Relevant logs are mission-009-active-close.log, mission-009-audio.log and mission-009-narrator.log under .toolchain.


### Final extracted 0.1.6 release gate

The final optimized build completed the critical workflow using two authorized direct HTTPS endpoints. Source hashes matched before and after. Downloads appeared once each in history. Save As produced a metadata-equivalent copy. After quitting and reopening, the copy preserved image settings and trim and the exact three original sources reattached through their pickers. The final output was 81,600 bytes, 286 H.264 frames, AAC audio and 9.533333 seconds. Full decode passed. The final log is .toolchain/mission-009-final-direct.log, with results and the exported sample under .toolchain/mission-009-qa-1795281094429.

The first final-build attempt exported successfully but its repeat best-quality YouTube request was denied. The final direct-source run avoided another retry of that request. That denial is separate from the six successful real platform checks earlier in Mission 009.

The final build was inspected at the original Windows 200% display scale and a temporary 175%. Increasing Windows text size to 124% kept the action row, trim, and card controls visible and readable. Windows text size was restored to 100%. Most dialogs used keyboard entry. Some controls used WebView-focused key events or a pointer, so a complete physical keyboard-only run remains open. Contrast and reduced motion were checked through WebView emulation.

## Mission 010 evidence

The final native recovery run passed before staging, after intent, after stage creation, during live FFmpeg rendering, after rendering, during full-decode verification, after verified receipt, immediately before the atomic publication call, and after publication before cleanup. The controller terminated owned Windows fixture test processes only. At the two tool checkpoints it verified that the captured worker was live before parent termination and signaled within five seconds afterward. Two recovery opens took 1–22 ms total per case. Repeated startup did not create duplicates. Post-publication bytes and all original fixture bytes were preserved. A genuine OS crash or power failure was outside the test.

Unicode project tests injected an error midway through temporary writing, terminated during a partial write and again after the atomic commit, and checked two reopens per case. The old trim and project survived pre-commit failures. The committed value survived the post-commit kill. Read-only and exclusive-open destinations preserved old bytes and rejected replacement. Missing media left the saved project valid. The same free-space probe refused an intentionally impossible requirement. The test did not fill a real drive or exercise general ACL denial or power loss.

The first 0.1.7 archive completed the critical cross-workspace workflow with two authorized downloads. It retained exact source hashes, reopened the saved copy, and reattached its originals. Its 81,600-byte H.264/AAC export had 286 frames over 9.533333 seconds and passed complete decode. Startup to WebView debugger attachment was 1,716 ms. Five seeks took 218–242 ms in the polling harness. The OS close request showed the dirty-project prompt and Escape preserved edits. During playback XEN exited normally in 4,756 ms. During an active 45-second 720p export it exited normally in 6,894 ms. The sampled FFmpeg descendant was gone and neither an unfinished output nor an active staging directory remained. The restart launched, but the initial post-restart DOM assertion ran before the page mounted. The wait was corrected to tolerate the transient empty view. A normal cleanup close measured 4,061 ms.

Baseline 0.1.6 had an enabled native Save As menu item and working menu selection but its chord did not open the picker with WebView focus. The first 0.1.7 candidate's physical chord also missed from the trim field. Its temporary trace showed trusted Control and Shift events and logical S with both modifiers, with an empty physical code. Save As and Escape in that first run used the File menu for continuation. Its shortcut flags in the generic harness report reflect dialog completion only. Only the separately controlled final physical-chord test can verify the repair.

The revised native tests passed 28 default Rust checks, two interruption scenarios with multiple boundaries, both Studio FFmpeg fixture checks, nine JavaScript checks and five native downloader integration cases. Native core covered real MP4 and MP3 processing, public HTTPS, failure and cancellation. See .toolchain/mission-010-recovery.log, mission-010-integration.log, mission-010-studio-native.log and mission-010-qa-1795285930195/composition-results.json.

### Final physical shortcut, restart and desktop results

The final extracted package opened the actual Save As dialog from Trim start and Playback position on physical Ctrl+Shift+S. The first invocation saved a metadata-identical copy. Escape dismissed the second and produced no file. The final reopened project reattached all originals and rendered a fresh 81,600-byte, 286-frame H.264/AAC MP4 that fully decoded. The source hashes matched. Debugger attachment took 1,248 ms. Staging creation through observed export completion took about 2,696 ms, including polling. See .toolchain/mission-010-qa-1795286750066/composition-results.json.

The exact final binary replayed closing during a live 45-second 720p render. XEN exited with code zero in 5,816 ms, the sampled FFmpeg PID 24740 exited, and the test found neither unpublished output nor stale staging. Relaunch and ready-state check took 6,888 ms. No recovery warning appeared after normal cancellation and the input and project bytes matched. Earlier normal closes took about 1.8–4.3 seconds in measured runs. Exit time includes close-request helper startup. The harness now races native exit against an independent deadline and records helper output separately. Several successful reruns did not reproduce the old timeout's underlying cause. See .toolchain/mission-010-export-restart.log.

The packaged downloader passed authorized direct HTTPS, a licensed YouTube 360p fixture, persistent paused queue, forced termination during analysis and transfer, manual retry, playlist preview, actual clipboard controls, H.264/AAC MP4, native MP3 integration, live AAC M4A, history, Open file and Show in folder. Active-download shutdown was 5,722 ms with stage cleanup and unchanged history. Broad platform results from earlier missions remain historical. See .toolchain/mission-010-downloader.log.

Cross-workspace staging samples saw 753 MiB summed working set and 445 MiB private memory in the concurrent-import phase. The composition preview phase peaked at 803 MiB working set and 390 MiB private. Active export/shutdown peaked at 749 MiB working set and 398 MiB private. The initial downloader idle phase peaked at 480 MiB working set and 205 MiB private. These are sampled process-tree totals on the Windows ARM64 Surface Pro X SQ1, and shared pages can be counted more than once. Picker delays, concurrent build load and polling affect wall-time comparisons.

Narrator was run on the final extracted binary. Its focus visibly moved across the header, skip link, Studio heading and New/Open project buttons. Its own Speech Recap recorded the app-load announcement, the Skip to workspace link and the Studio heading. Those are Narrator's speech strings. Acoustic playback was not captured, and Save/export/error/recovery speech still needs a full pass. Narrator was restored to off. [Microsoft Narrator guide](https://support.microsoft.com/en-us/accessibility/windows/narrator/complete-guide-to-narrator)

Actual Windows 200% and 175% display scale and 124% text were checked on 0.1.7, including Studio entry and native picker visibility. Original 200% scaling and 100% text were restored. The WebView checked 580/760/960 CSS pixels, visible focus, forced colors and reduced motion. Pointer steps and harness-driven focus were used in parts of QA. An uninterrupted physical keyboard-only workflow, full system contrast/motion, and real touch remain unverified.

## Mission 011 Windows ARM64 verification

**PARTIALLY VERIFIED.** Windows 11 25H2 on Surface Pro X. The optimized 0.1.8 candidate ran from an extracted Unicode path. The test-only AppContainer is documented separately in [worker isolation](xen-studio/WINDOWS_ARM64_WORKER_ISOLATION.md), and the assistive technology checks are recorded in [accessibility QA](xen-studio/MISSION_011_ACCESSIBILITY.md).

- Unit and native checks passed. JavaScript 9, Rust 28, offline Studio 2, authorized media integration 5, deterministic recovery suites 2, AppContainer 1, repeated Studio stability 1.
- Three repeats on the 45-second, 1280 × 720 source each imported video and still media, made two atomic saves, reopened the project, previewed the composition, and exported verified H.264/AAC. Import took 12.689, 8.527 and 10.960 seconds. Composition preview took 2.824, 3.793 and 1.905 seconds. Export took 3.505, 5.980 and 3.082 seconds. Host handle count returned to 97 each time, the read-only source reopened exclusively, and temporary preview and export state was cleaned. This sample does not establish a memory trend.
- The extracted candidate completed two queued downloads while switching into Studio and preserving the edit. It imported the video and PNG/JPEG cards, applied trim, played and sought in the composition, saved and made a Save As copy, and produced a full-decode-verified 81,600-byte MP4 with 286 H.264 video frames and AAC. The verified output was 9.533333 seconds. Source digests matched. A replay reopened the saved copy after restart, reattached the video and two stills, and observed the original trim and image settings. The first post-restart attempt hit a native picker automation timeout. The replay entered the project with Tab and Enter and confirmed all three native reattachment dialogs. The automated transition to a new project stalled afterward, so a separate extracted long-playback run starts from a clean session.
- Desktop composition startup was 1.038 seconds and clean Studio shutdown was 3.053 seconds. Observed seek times were 13, 16, 218, 219 and 239 ms. Three process-tree samples with FFmpeg present peaked at 292.02 MiB private memory and 671.33 MiB summed working set, with up to 750 ms cumulative FFmpeg CPU seen. Working sets can count shared pages in multiple processes.
- Extracted downloader passed authorized HTTPS redirect and exact-media checks, rejected HTTP, verified persistent ordered queue and history, recovered interrupted jobs, verified actual Windows clipboard handling, previewed a public playlist with selective enqueue, completed the authorized YouTube MP4 and M4A fixture, and invoked Open file and Show in folder. The separate native fixture verified the MP3 conversion and mux cancellation. Public active-download close completed in 7.760 seconds, removed staging and preserved history.
- Developer commands are `scripts/native.ps1 Test`, `scripts/native.ps1 Integration -Live`, `scripts/native.ps1 Recovery`, `scripts/native.ps1 IsolateStudio -Live` and `scripts/native.ps1 StudioStability`. Extracted reports and process samples are under `.toolchain/mission-011-qa-*`. This record carries no coverage claim for additional platforms, lengthy endurance runs, or a memory leak check beyond the repetitions above.

The clean-session extended run imported the 45-second 720p clip, performed 12 seeks and three 10-second playback intervals in 32.429 seconds, then saved the project and began export. Active export shutdown exited in 5.988 seconds, terminated the observed FFmpeg PID, removed staging and published no unfinished MP4. Restart took 1.976 seconds. The source SHA-256 matched before and after. Summed process-tree peaks during the playback stage were 432.96 MiB private memory and 667.02 MiB working set, and during active export they were 362.41 and 644.92 MiB respectively. The original XEN settings hash was restored after the desktop and manual checks.

To repeat the extracted extended run, set the desktop harness environment variables XEN_DESKTOP_EXE to the extracted executable and XEN_TEST_STUDIO, XEN_TEST_COMPOSITION, XEN_TEST_MISSION011 and XEN_TEST_STUDIO_EXTENDED to 1. Run node scripts/integration.mjs --desktop and complete the native dialogs for the long source, the synthetic project and the export destination. The runner writes JSON results and process samples under .toolchain.

## Mission 012 Windows ARM64

The debug build was staged and independently extracted from the local archive on Windows 11 ARM64. With the explicit AppContainer flag, Studio displayed its development diagnostic. The portable composition run completed two authorized concurrent downloads, native video and image selection, trim, image settings, preview, Save, Save As, restart, and reattachment of all three originals. The verified result was 81,600 bytes, 286 H.264 frames with AAC, 9.533333 seconds, with complete decode and matching source digests.

- Default tests passed 28 Rust and nine JavaScript checks. The gated Studio path passed both native media suites (29.26 seconds on this run). This covers real sources, decoded proxy and composition, and fully verified host publication. The separate Windows probe exercised thumbnail and WebP handling, the shared launch policy and its OS error results.
- Nine deliberately interrupted worker ownership states passed with 19–98 ms for two recovery calls per case. Live worker processes were signaled after forced owner termination. Two compound Studio recovery tests exercised verification, prepublication and postpublication, plus interrupted project replacement. Process termination is the tested fault model.
- The shared ARM64 launcher probe reconfirmed access denied 5 for file/directory policy and existing output, child error 367, and external TCP error 10013. Loopback and local-interface probes timed out with 10060. The same live listeners accepted normal-context control connections before and afterward. No WFP audit rule was captured. The integrated broker separately refused unregistered outputs, existing host outputs and multiply linked output files, and cancelled without a host result.
- Six native 720p cycles completed in 151.50 seconds. Imports took 12.324–18.725 seconds, composition preview 2.331–5.994 seconds, and verified exports 3.249–9.415 seconds. Host handles returned to 97 and inputs reopened exclusively after each cycle. The 45-second silent desktop source completed 12 seeks and three playback intervals in 31.701 seconds. Startup was 1.414 seconds, sampled seeks 14–233 ms and clean close 2.459 seconds. The Rust and desktop timing runs overlapped other work on the same device.
- Windows input showed visible focus and operated the native pickers for import, image selection, save, export, reopen and reattachment. The cross-workspace harness used programmatic focus for some UI actions. Speech Recap recorded actual engine text for Trim start and end with their time-entry description, Intro duration, Intro display mode, Save project, Save As, and Export MP4. Dynamic error, progress and recovery announcements and physically audible output were outside this run. Narrator was restored to Off.

Evidence is in `.toolchain/mission-012-test.log`, `mission-012-workerlifecycle.log`, `mission-012-isolatestudio.log`, `mission-012-studio-isolated-final.log`, `mission-012-studiostability.log`, and the composition and process-tree results under `.toolchain/mission-012-qa-1795316009103`. The tracked [verification matrix](engineering/VERIFICATION_MATRIX.md) lists the reproducible commands.


On equivalent existing Studio fixtures, the established native path finished both tests in 9.47 seconds and the dev-isolated path in 29.26 seconds. Both produced the same 47,940-byte trimmed comparison file. These are single suite times on a shared device. The isolated path copies media and approximately 94 MiB tool binaries and provisions a profile per subprocess. Isolated desktop composition sampling saw 363.55 MiB peak private memory and 659.59 MiB summed working set over the export-labeled phase. Observed FFmpeg CPU time in that phase reached 359.375 ms. Long-playback peaks were 288.68 MiB private memory and 708.34 MiB summed working set. These samples do not demonstrate a memory leak.

The first compound export-recovery controller only initialized one startup broker per Rust test process. Two disposable profiles from separate fixture roots remained. Both were identified and removed with DeleteAppContainerProfile, HRESULT 0. The corrected controller explicitly reconciles each fixture broker twice before the fixture directory is dropped. The rerun passed all nine export boundaries, preserving the published output only in the post-publication case, and both project replacement scenarios.


The final WorkerLifecycle run passed three suites. A held synthetic snapshot caused Windows error 32, preserved the cleanup record, and recovered twice after the handle closed. The test also rejected a traversal path and an unexpected hard link, and Windows returned error 32 when a writer tried to open the source while the read-only handle was held. The symlink fixture was skipped because Windows returned 1314. No Windows privileges were changed.

The first archive-extracted extended run completed 45-second playback and seeking. Its active-export check sampled ACL preparation for three seconds and failed to observe the actual worker. A bounded replay allowed 30 seconds for worker startup and closed while the real AppContainer FFmpeg PID was live. The observed worker exited, the host shut down in 3.679 seconds and restarted in 4.344 seconds, and no incomplete MP4 or active staging remained. Source and saved-project bytes matched. The run that exercised playback measured 32.752 seconds for three playback and seek cycles. An earlier import-picker wait expired before interaction and was replayed. Evidence is in .toolchain/mission-012-active-replay.log and .toolchain/mission-012-qa-1795347066966.

The downloader replay ran from the archive extraction. It passed authorized public HTTPS with exact bytes and full decode, HTTP rejection, single-instance handoff, queue and history at restart, forced interruption in analysis and transfer, manual retry, live playlist selection, actual Windows clipboard behavior, MP4 and M4A, Open file and Show in folder. Active-download close took 4.475 seconds and removed staging while retaining history. The MP3 path passed the native integration suite, which passed all five scenarios. The first downloader assertion had selected a hidden Studio notice. The actual file matched the published digest, and scoping the harness selector to Download resolved the timeout. See .toolchain/mission-012-downloader.log.
