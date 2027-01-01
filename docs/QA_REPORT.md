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

## Mission 013 Windows ARM64 qualification

**PARTIALLY VERIFIED.** Native Surface Pro X, Windows 11 25H2 build 26200.9457. Each extracted run used fresh XEN app data and a fresh WebView2 profile under the existing Windows account. XEN 0.1.7 remains the active version. Each archive revision has its own identity. [Release hashes](RELEASE_READINESS.md) · [Open gates](engineering/RELEASE_BLOCKERS.md)

### Native boundary and recovery

- Five broker tests passed in `.toolchain/mission-013-boundary-fixed.log`. AppContainer and job membership were observed through the production broker launch route with a synthetic worker probe. Approved snapshot read and scratch write succeeded. Other file access returned Windows error 5. Child launch returned 367. External TCP returned 10013. Live loopback and interface listeners accepted both controls, and worker attempts timed out with 10060. No WFP event attribution was available.
- The real synthetic junction initially exposed Win32 error 5 during generic scratch cleanup. Removing the junction itself fixed the failure and left the target intact. The native suite also passed hardlink refusal, traversal, long Unicode paths, staging substitution, no-clobber, and a writer-held input returning 32. Protected symlink creation failed with 1314.
- Capacity preflight returned 112 with an impossible request. A read-only destination handle returned 5 and the injected read fault returned 30. No test filled a physical volume.
- Ten worker interruption checkpoints include profile creation, staging, partial and complete grants, launch preparation, active worker, stage transfer and cleanup. Two recovery attempts per checkpoint completed in 26–136 ms. Two host export/project recovery tests passed in `.toolchain/mission-013-native-final.log`. The export suite stopped real processes around staging, rendering, verification and publication. Two recoveries took 13–33 ms. Only the published checkpoint retained a complete output. Interrupted project writes preserved the old valid version or the committed version.

### Native performance and endurance

The two identical Studio native fixtures ran three times per mode. Under concurrent machine activity, isolated times were 59.21, 76.38 and 72.10 seconds. Established times were 18.92, 16.60 and 26.86 seconds. The medians were 72.10 and 18.92 seconds. Earlier isolated pre-change samples were 40.80, 34.29 and 31.78 seconds on the same device. Load and run order limit the comparison. No speedup is established.

Five principal broker per-call medians were permissions 518 ms, tool copy 303 ms, startup 257 ms, media and exit 242 ms, and cleanup 77 ms. Profile creation was 59 ms, staging 31 ms, source validation 2 ms, source copying 4 ms, prelaunch journal 26 ms and host transfer 40 ms. See `.toolchain/mission-013-native-final.log`. These timings include different worker actions and sample counts.

Eight 45-second 720p cycles alternated MP4 with stream-copy MKV. Each cycle imported, saved, reopened, previewed, exported and checked cleanup. Import 15.09–25.66 s, composition preview 4.74–6.48 s, export 6.09–14.71 s. The host had 100 handles after each cycle. This suite used the established worker path and finished in 285.64 s. [Fixture source](../src-tauri/src/studio_stability_qa.rs)

### Extracted desktop results

- Revision 1 fresh composition startup took 3.22 s and normal Studio shutdown 2.54 s. Import, trim, Fit/Fill/Center controls, intro/outro, preview, Save, Save As, reopen, reattachment and a verified export passed. Native dialogs were completed with Windows desktop input. Five sampled seeks took 10–234 ms. The decoded export contained 286 H.264 frames and 447 AAC frames, 9.533 s total. Five fixture source digests were preserved. Two Downloads completed while Studio was in use. `.toolchain/mission-013-qa-1795348256100/composition-results.json`
- Revision 1 tree sampling observed 630.4 MiB peak working set during concurrent import (527 samples) and 386.9 MiB peak private bytes during preview (113 samples). Matching-PID CPU counters averaged 0.58 and 0.84 core equivalents for those windows. Export capture includes time at the picker. These are process-tree samples and do not establish a leak or exclusive FFmpeg usage.
- Revision 2 imported and played the 45-second 720p sample and completed the seek exercise in 32.58 s. Startup was 2.02 s. Closing during a real FFmpeg render took 3.83 s and stopped the worker. No partial output or host staging survived. Restart took 6.58 s and showed no pending recovery. Original-media digest checked. `.toolchain/mission-013-qa-1795349456644/composition-results.json`
- Revision 2 authorized HTTPS, MP4 including live YouTube, persisted queue and history, analysis/download recovery, live selective playlist, M4A, cancellation, Open file and Show in folder passed. First clipboard attempt hit the hidden Studio alert via a global query. The Download-specific test selector was corrected. `.toolchain/mission-013-r2-downloader.log`
- Nine queue/time JS tests and 28 Rust tests passed. Test-only binary profiling and fault fixtures run under separate commands.

### Physical input and Narrator

The mixed desktop run used DOM focus for several workflow transitions and Windows key injection in actual native dialogs. Save As accepted the proposed project copy name and Return. After restart, Tab, Tab, Return moved from the focused Studio heading to Open project. Type and Return opened the copy, and Return on each prefilled picker reattached the video and two images. The export picker accepted Alt+N, the MP4 name and Return after the dialog was activated. Pointer activation and synthetic focus leave continuous physical keyboard coverage open.

Revision 1 Narrator Speech Recap recorded the Studio region, Save project and Save As buttons, and “Project saved” twice after one save. That finding led to revision 2's single persistent status element. Reading focus was visible on Save project. Original Narrator state was restored to Off. Independent audio, complete dynamic progress/error/recovery speech and physical touch remain open. Revision 1 reported device pixel ratio 2 and passed emulated 960/760/580 CSS widths with forced colors and reduced motion. [Historical native accessibility observations](xen-studio/MISSION_011_ACCESSIBILITY.md)

### Final candidate and accessibility rechecks

- Revision 3 Ctrl+S opened the native Save dialog after import and created `Keyboard Save.xenproj`. Ctrl+Shift+S opened Save As and Escape preserved the original. Ctrl+E produced no picker in the sampled WebView focus state. The Export MP4 button and native picker saved an 8.001 s H.264/AAC output with 240 video frames and 376 audio frames. The archive's tools probed and fully decoded it. `.toolchain/mission-013-r3-export.json`
- Revision 3 fresh Download startup passed HTTPS MP4, history restart, real clipboard copy/restore and MP3. The MP3 was audio only, 7.767 s and 209,263 bytes. It used the short authorized fixture after the original revision 2 public MP3 request returned a source access denial. The first revision 2 clipboard test had a hidden-alert selector failure. The corrected selector passed on both subsequent revisions. `.toolchain/mission-013-r3-supplemental.log`
- Revision 2 Narrator Speech Recap confirmed Studio region, Trim start/end names and values, Apply trim, malformed input error, export dialog, rendering, verification and verified-output announcement. It confirmed the unsaved-close dialog title, focused Save changes and the discard warning. Escape kept the project open and returned focus to the Studio heading. Narrator repeated the Save confirmation after one Save with the consolidated status. Revision 1 accessibility tree confirmed intro/outro duration and display mode names. Speech for those controls and recovery, independent audio, and continuous physical keyboard-only operation remain open.
- Revision 2 Studio was observed at native 175% and 200% scaling, with larger Windows text, Aquatic contrast and animations off. The original 200% scale, minimum text size, no contrast theme, animation effects on and Narrator off were restored. Width assertions used WebView emulation. Physical touch and a full native narrow-window workflow remain open.
- The mixed revision 1 concurrency case started with an active Download when entering Studio. Both job IDs were recorded exactly once and the composition model and source hashes survived. Timing did not establish Download activity throughout rendering, and the entire scenario remains to be replayed on revision 3.
- Test-only timers across three completed publications measured host verification plus durable receipt at a median of 2.36 s (1.91–2.78 s), and no-clobber publication at 1.87 ms (1.39–3.52 ms). Seven runs of two fixtures covered the performance samples and stage attribution across both worker routes. Five native live Download integration tests passed, including MP3 from the DASH fixture. The worker's ten recovery checkpoints spanned 26–136 ms for two recoveries. `.toolchain/mission-013-host-timing.log` · `.toolchain/mission-013-live-native.log`

## Mission 014 exact-candidate qualification

**Candidate fingerprint** `E2C7C99C7C5593859990AA466C2EBD2CD59AAFE5F9009B216CCA377717E1A864`. The desktop wrapper checks the extracted executable before each run. Native Rust test binaries use the same broker source and include test-only instrumentation. [Archive manifest and release record](RELEASE_READINESS.md)

### Native security and recovery

Five broker tests and two host recovery tests passed. Positive and negative fixture results, reparse and junction disposition and external versus local TCP codes are in the [security audit](SECURITY_AUDIT.md). Windows protected symlink creation returned 1314. Native lifecycle tested interrupted profile creation, staging, partially applied grants, worker launch, active rendering, transfer and cleanup. Host recovery exercised staging through final publication and interrupted project writes. No physical system disk was filled and no physical power loss was simulated.

### Isolation performance

Both samples used the same synthetic Studio cases, tools, Surface ARM64 device and XEN broker opt-in. Three paired fixture runs per implementation, serial within each run, measured the following. Other desktop and build work overlapped some samples and run order was fixed.

| Measurement | Mission 013 implementation | Mission 014 implementation |
| --- | --- | --- |
| End-to-end two-fixture run, seconds | 36.17 median, 33.75–45.00 | 33.19 median, 32.45–38.64 |
| Permission stage, 102 worker calls each | 243.55 ms median, 198.46–1757.18 ms | 86.18 ms median, 52.50–962.92 ms |
| Tool copying | 164.94 ms median | 231.77 ms median |
| Source validation and copy | 0.87 and 2.01 ms medians | 0.98 and 2.39 ms medians |
| Worker startup and media/exit | 206.36 and 149.59 ms medians | 190.96 and 173.71 ms medians |
| Cleanup | 40.77 ms median | 47.82 ms median |

Candidate host verification plus durable receipt had a 1628.34 ms median (1406.79–2283.90 ms) and publication 2.81 ms (1.44–3.64 ms) across nine completed publishes. Grant median fell about 65%. The total median fell about 8% with overlapping ranges. These data support a substantial reduction in the measured grant stage. Tool copying remains material and per-job copying preserves tool and job lifetime separation.

### Desktop test scope

The preserved revision 3 baseline reproduced Ctrl+E leaving the picker closed after import with Export visibly enabled. The Mission 014 source routes Ctrl+E through existing Studio export, guarded by workspace, text input, modal state and in-flight readiness. Save focus and status changes follow the observed duplicate announcement from Mission 013. Only actual Speech Recap can establish the result. The first final-candidate composition attempt reached Save and stopped on a Windows profile sampler sharing violation. The harness retries the sampler control writes. Candidate bytes are held fixed.

### Unavailable environments

The owner previously approved fresh isolated app data under the existing account. No standard QA account or disposable volume was available for use without additional setup. The [human verification guide](engineering/HUMAN_VERIFICATION_GUIDE.md) contains independent instructions and result fields for physical keyboard, touch, speech, clean standard account and VM storage verification. [Release blockers](engineering/RELEASE_BLOCKERS.md)

### Frozen composition and desktop accessibility

The replay of the extracted 0.1.10 executable in run 1795367128456 imported and reattached video, intro and outro from the native pickers, tested Fit, Fill and Center, applied separate image durations, trimmed, previewed, sought, saved, used Save As and reopened. Output was 9.533 s and 81,600 bytes, with 286 H.264 frames and 447 AAC frames. FFmpeg decoded the full file. Both Download job IDs appeared exactly once and all five fixture digests remained intact. Startup took 1.73 s, normal Studio close 1.52 s and sampled seeks 216–234 ms. The CDP widths were 960, 760 and 580 CSS pixels with forced colors and reduced motion emulated. The run recorded separate screenshots and actual OS-input observations.

The archived 0.1.9 R3 Ctrl+E failed with an attached clip and Export enabled. In 0.1.10, injected Ctrl+E opened a native Export picker from the heading, the Save As button and the playback range. Escape dismissed each picker. With the trim caret in an attached clip, the chord opened no picker and preserved the caret. It also opened no picker in an empty Studio. The tests used keyboard injection, pointer placement and programmatic focus at documented points.

Narrator Speech Recap read the intro/outro duration labels, their values 3 and 4.033, and Fit and Center. One activation of the focused Save button retained visible focus but produced two “Project saved” entries. This is a failed duplicate-announcement repair on the frozen candidate. Completion was still available visually and in speech. Narrator returned to Off. Physical keyboard and touch, independently audible output, and complete current-candidate speech coverage remain open. See the run's manual-accessibility.txt for the recorded sequence.

The first long-media attempt expired while the native picker was pending. The retry uses the same frozen bytes.

### Final long-media and concurrent-render replay

Run 1795389525695 reopened a copy of the synthetic long project, relinked the unchanged 45-second 720p clip, and completed 32.13 s of playback and seeking. Windows process-tree sampling showed the isolated Studio FFmpeg and yt-dlp at the same time. The verified 17,290,212-byte Studio output and the authorized Download both fully decoded. The queue produced one history entry, the saved project bytes and original clip hash matched, and the owned broker folder contained only owner.lock after completion.

The Cancel action during the Rendering phase published no MP4 and removed host staging. The app reported “Could not prepare the isolated Studio worker. Download cancelled.” and temporarily retained a “Cancelling Studio operation…” notice. This stopped working operations safely and exposed a misleading Studio cancellation message. A separate closure after the harness observed live FFmpeg took 3.37 s. The worker exited, unpublished output and staging stayed absent, and the candidate started again in 2.71 s with no pending recovery notice.

The previous long-media retry wrote the temporary project under the native picker's default name. The project was verified as synthetic, moved to its test evidence directory, and a copy was used for this final run. The candidate executable remained the same for all attempts.

### Download and clipboard retry

The first Download run passed public HTTPS MP4, persisted queue and history, interrupted analysis and transfer recovery, manual retry, and playlist preview and selective enqueue. An external clipboard sequence change made the fixture stop and preserve the new clipboard contents. A QA helper pipe error aborted that run. The same executable passed the complete clipboard and MP3 supplemental suite in run 1795389472876. MP3 converted 7.767 s to one audio-only track. The harness now observes early clipboard helper exit without an unhandled pipe event.

The full Download rerun against the same executable passed in run 1795389768578. It verified public HTTPS, YouTube MP4, live AAC-only M4A, all real Windows clipboard cases, playlist selection, persisted queue and history, interrupted jobs and manual retry, both Windows shell actions, and a 4.13 s close during active Download with staging cleaned. The same archive's supplemental run verified MP3. JavaScript unit tests passed 9/9 and Rust unit tests 28/28. Native broker and host recovery suites passed 5/5 and 2/2 respectively.

No development candidate was promoted. Original settings and preservation hashes matched and Mission 014 retained the responsive 0.1.7 launcher. The released archive's existing behavior remains independent of the opt-in debug broker. Keep the Narrator duplication and Studio cancellation feedback in the local qualification queue. The human-account, independent device, disposable storage, physical input and external provenance requirements remain open where applicable.


## Mission 015 frozen Windows ARM64 qualification

The 0.1.11 ZIP SHA-256 is `F8B1FFEDA80B6CABAB87DFC2952A12FC4DD8FEC022A463D3E558ADE9CE18246D`. The extracted EXE SHA-256 is `A966165A0BA4B39862617506A93DE79C0ACDD75693847228E754ED042B26CA9F`. All nine file hashes match staging. All five EXEs have ARM64 PE machine `0xAA64`. The desktop test launcher checks the executable hash before each lane and uses fresh app data and WebView2 storage under the existing Windows account. Native test executables are recorded independently. [Bundle manifest](../.toolchain/mission-015-candidate-manifest.json)

### Narrator and Studio composition

Archived 0.1.10 reproduced two “Project saved.” entries from one trusted Save click, one successful native IPC request and one DOM completion update with the Save button still focused. The project write timestamp advanced in a separate controlled replay. Windows emitted a burst of two rename notifications and one change notification for the atomic replacement. Source review found one call through the project commit path. An additions-only completion trial recorded one speech entry. The browser-to-Narrator event provider was not independently identified. [Baseline trace](../.toolchain/mission-015-baseline-trace/save-trace.json) · [Baseline Speech Recap observations](../.toolchain/mission-015-baseline-trace/speech-recap.txt)

Exact 0.1.11 recorded one spoken completion each for a pointer Save, a repeated Ctrl+S on the Save button, Ctrl+Shift+S to a new file, and Ctrl+S after editing the trim start to 1.2 seconds with focus in that field. Each produced one native Save request, successful response and DOM completion insertion. The edited project persisted 1,200,000 µs. The separate Save As button workflow preserved the project model. Narrator also read the invalid trim error, the unsaved-close dialog and loss warning, and Rendering, Verifying and the successful export. Ctrl+E from the Studio heading opened one export picker. The trim-field check opened none. UI input was injected. The trim edit and some focus states were prepared programmatically. Physical keyboard continuity and independent audible media playback remain unverified. [Candidate Speech Recap observations](../.toolchain/mission-015-qa-1795391404323/narrator-speech-recap.txt) · [Candidate IPC trace](../.toolchain/mission-015-qa-1795391404323/narrator-save-trace.json)

Studio-only replay passed import, trim, both image cards, Fit/Fill/Center, composition playback and seeks, Save, Save As, restart, reopen and reattachment of all three sources. The 81,600-byte 9.533333 s export decoded completely with 286 H.264 frames and 447 AAC frames. Source hashes matched. Startup to WebView attachment took 938 ms. Five seeks took 7–231 ms. Shutdown before reopening was 1,958 ms. CDP reported no page overflow at 960, 760 and 580 CSS pixels and checked emulated forced colors and reduced motion. The initial combined lane encountered the Windows Security network-access prompt on the native picker. The isolated Studio-only run proceeded without granting network access. [Composition log](../.toolchain/mission-015-composition.log) · [Measurements](../.toolchain/mission-015-qa-1795391404323/composition-results.json)

### Native security and recovery

Five live native ARM64 broker tests, three isolated recovery tests, two native Studio media tests, 28 ordinary Rust unit tests and four native Downloader integration tests passed. AppContainer allowed the scoped read and scratch write. Unauthorized writes and sibling/state reads returned 5, child creation 367, and external HTTPS 10013. The fixture's local TCP and loopback attempts timed out with 10060 while the unenclosed control connected. Junction cleanup, no-overwrite, retention on a sharing violation, process termination and repeated recovery passed. Windows symlink creation lacked privilege (1314). These native tests used benign owned fixtures. [Worker log](../.toolchain/mission-015-native-WorkerLifecycle.log) · [Native recovery log](../.toolchain/mission-015-native-RecoveryIsolated.log) · [Suite status](../.toolchain/mission-015-native-status.log)

Studio cancellation uses a distinct terminal result, scoped operation ID and stale-progress guard. The previous snapshot and transfer error context embedded the Downloader cancellation message. The UI could write a late cancellation acknowledgement into its terminal notice. The native suites verified cancellation before worker launch, after FFmpeg output began, and during final verification before publication. The verified publication boundary kept only already-published output, and representative process interruption preserved the original source and complete old or new project. [Native Studio media log](../.toolchain/mission-015-native-StudioIsolated.log)

### Download recovery gap observed on frozen 0.1.11

The first transfer interruption left a `.xen-job-*` directory and an unfinished settings temp file. Queue recovered as interrupted, and previously verified history was preserved. The harness had observed staging existence before the durable ownership record. The stage was outside the persisted recovery record at restart and remained on disk. This is evidence of a pre-journal recovery gap on this replay. A post-journal replay exercises the existing quarantine path separately. Preserve the isolated residue as evidence and avoid broad cleanup without ownership proof. Track this under XEN-REL-001. [Pre-journal replay](../.toolchain/mission-015-download-prejournal.log)


### Exact-candidate long Studio and cross-workspace runs

The saved long project reopened and saved again with byte-identical content. A 45-second 1280 × 720 source completed the play/seek exercise in 31,801 ms. A Windows process sample recorded isolated FFmpeg PID 20520 and yt-dlp PID 20464 at the same time. Both results fully decoded. The 17,290,212-byte Studio output was separate from the Download history.

After the successful export, cancellation at rendering startup returned “Export cancelled.” with the busy panel and error clear. A second cancellation was issued while isolated FFmpeg PID 4308 and yt-dlp PID 23324 were both alive. FFmpeg exited, the Studio operation returned to idle, the export destination was absent, and the Download still decoded and had exactly one history entry for its ID. The retry rendered and decoded successfully. An active-export shutdown took 3,230 ms, ended FFmpeg PID 10916 and published no output. Restart took 2,305 ms and found no pending Studio recovery. The original long source and the project bytes were checked. The isolated worker directory contained only its owner lock after the normal and cancelled concurrent runs. [Extended log](../.toolchain/mission-015-extended.log) · [Run results](../.toolchain/mission-015-qa-1795392104127/composition-results.json)


### Final Download format, playlist, recovery, and shell replay

The exact frozen executable verified an authorized HTTPS redirect to an 834,563-byte MP4 with exact bytes and full H.264/AAC decode (7.800 s). MP3 conversion produced one MP3 audio stream (7.766667 s, 209,263 bytes). Live M4A from the authorized Big Buck Bunny fixture produced AAC audio only (634.624 s, 30,760,668 bytes). The separate platform MP4 item was denied by YouTube. “Project Gold” exposed seven playlist items and enqueued only the one selected. Clipboard tests included opt-in, valid and invalid text, empty, multiline, busy, and original clipboard restoration. The queue and history persisted across restart. The durable-stage crash replay quarantined the recorded stage. Retrying both interrupted jobs completed and retained one result per job. Closing during an active public Download took 4,125 ms, cancelled the worker, removed staging and preserved history. Open file and Show in folder were accepted by the Windows shell. Independent audible playback from the association remains outside this evidence. [Download log](../.toolchain/mission-015-download.log) · [Supplemental log](../.toolchain/mission-015-supplemental.log) · [Platform result](../.toolchain/mission-015-qa-1795392419801/platform-results.json)

### Final direct Narrator repro and preservation

A separate exact-candidate launch opened and reattached the long project. One Save activation produced one speech entry and byte-identical project content. Ctrl+E with the Save button focused opened one picker. A single pointer cancellation produced one visible “Export cancelled.” result, cleared progress and restored controls. Speech Recap repeated “Export cancelled.” twice. The remaining repeat came through the cancellation notice path, which still replaces text in the atomic operation status region. Its native accessibility event count was not instrumented. No output, host receipt or Studio worker staging remained. [Direct Speech Recap](../.toolchain/mission-015-narrator-cancel/speech-recap.txt)

All 25 historical release and recovery hashes matched. The candidate ZIP and its nine extracted hashes were rechecked. The active 0.1.7 launcher was reopened. The original settings SHA-256 was 5A74FF1295B6B14D957E259CE0D4954AEDA4206D0211EC73C81763F8353A8B99. No Studio AppContainer profile remained, and Narrator was off. [Preservation log](../.toolchain/mission-015-preservation.log)


## Mission 016 native and frozen-candidate qualification

The 0.1.12 development ZIP SHA-256 is 1BAEDFCA21032FE129E174E5234D869219E96A33E8D1D2004DFCF09D77793782. Its extracted executable SHA-256 is CF5811826BB3420834590200DB1ED8CE35B97628723C0195FB89374B092D4E46. All nine hashes matched staging. The executable and four bundled native tools have PE machine 0xAA64. Tools and license hashes match Mission 015. [Frozen manifest](../.toolchain/mission-016-candidate-manifest.json)

### Download ordering and controlled interruption

The 0.1.11 path created an external staging directory before the settings rename made it discoverable at startup. Mission 016 writes a specific reservation, creates the stage exclusively, records its identity, and then launches the worker. The verified receipt precedes publication. Cleanup completes before finalizing the journal and queue/history state. A sharing violation or unexpected directory identity retains the journal and produces an explicit warning.

Run scripts/native.ps1 with -Action Integration on ARM64. Five tests passed. The Download controller killed its own process at 16 checkpoints, verified two reloads at each, and performed a real retry using the same job ID. Bound staging, existing output and an unrelated directory were checked. The first 11 checkpoints had no published job. The five checkpoints at or after publication produced exactly one history entry. Live yt-dlp and FFprobe descendants were observed during transfer and verification. Neither outlived its host. The native unit test also refused a substituted stage and preserved its contents. The tests bracket Windows mkdir and publish calls. Interruption inside either kernel call and abrupt device power loss remain untested. [Native integration log](../.toolchain/mission-016-integration.log)

### Archived Narrator diagnosis

On verified 0.1.11, each of two injected Cancel clicks sent one scoped request, received one accepted cancellation and one cancelled export reply, and showed one terminal banner with the progress panel cleared. The atomic status received one completion update per action. In Speech Recap the Export-button case was read once, while Ctrl+E from the Save button followed by Cancel was read twice after focus returned. The trace isolates the observed duplicate to speech delivery of the atomic live-region update in that context. Native accessibility provider events were not counted. 0.1.12 routes terminal messages through uniquely keyed children of the persistent additions live region, keeping the operation status for progress. [Baseline event trace](../.toolchain/mission-016-baseline-trace/cancel-events.json) · [Speech Recap observations](../.toolchain/mission-016-baseline-trace/speech-recap.txt)


### Revision 2 Windows timestamp correction and direct speech observations

Revision 1 Desktop Download reported that a directory immediately created by XEN predated the reservation. The next command correctly refused to replace the remaining recovery entry, so the format lane could not finish. Revision 2 binds identity after exclusive mkdir without a wall-clock gate. The timestamp is only a secondary check for the empty, unbound recovery window and allows filesystem rounding of up to two seconds. A unit fixture covers the allowance, an older directory and a nonempty directory. Both revisions are retained. Revision 1 passes do not count toward revision 2. [Revision 1 desktop failure](../.toolchain/mission-016-download.log)

Revision 2 ZIP SHA-256 763488D4827695E5CEC614F3576C6512C0C3EA02D24D48D0D6820287A3D043DA. EXE SHA-256 723FBCB0D4DE4D4CEE8E1D1578C8C58BC89E27D9A715575C15FD437DD4094589. All nine extracted digests and five ARM64 PE headers matched. Native revision 2 source passed 30 unit tests, five integration tests including all 16 interruption checkpoints, five live worker lifecycle tests, three isolated recovery tests and two Studio media tests. [Revision 2 manifest](../.toolchain/mission-016-r2-candidate-manifest.json) · [Native suite status](../.toolchain/mission-016-r2-native-status.log) · [Exact checkpoint results](../.toolchain/mission-016-r2-native-Integration.log)

The normal frozen revision 2 launch completed Save, Ctrl+S and Ctrl+Shift+S with one recorded completion in the settled samples. All three project files had identical bytes. Three cancellations from the former failing Save focus returned the visible UI to idle, left no file at any requested path, and restored controls. Two samples with time for speech to settle each recorded one cancellation. The first sample opened Recap promptly and captured no cancellation speech. One Save clicked immediately on re-entering XEN from Recap similarly had a banner and no newly captured phrase. The omitted speech is evidence, and the precise effect of Narrator focus/timing remains unconfirmed. [Candidate Speech Recap](../.toolchain/mission-016-r2-speech/speech-recap.txt)


### Exact revision 2 desktop results

The full Download lane passed the HTTPS redirect, exact MP4 bytes and full decode, live YouTube MP4, M4A with an AAC audio stream, queue and history persistence, a seven-item playlist with selective enqueue, Windows clipboard restoration, and shell activation. Real forced termination first interrupted analysis and then interrupted a job after its stage was bound. Both jobs retried through the actual queue. The subsequent active-close probe stopped on `Could not save local settings. Access is denied. (os error 5)` before stage creation. The separate Supplemental lane passed MP3 decode and Windows clipboard. [Download log](../.toolchain/mission-016-r2-download.log) · [Supplemental log](../.toolchain/mission-016-r2-supplemental.log)

The extended run observed isolated FFmpeg and yt-dlp together and fully decoded both results. During a second overlap, cancelling Studio ended its worker and left no output. The Download still decoded and created exactly one history record. The two cancellations had two distinct operation IDs, one matching cancelled reply each, one terminal DOM insertion each and no stale progress. Save after cancellation preserved project bytes. The long retry picker was answered near the end of the harness timeout and the host was forcibly terminated during staging. Two isolated restarts removed the recorded stage and worker state without publishing the interrupted video. [Cross-workspace results](../.toolchain/mission-016-qa-1795431998294/composition-results.json) · [Extended log](../.toolchain/mission-016-r2-extended.log) · [Studio recovery](../.toolchain/mission-016-r2-studio-recovery.log)

A separate composition attempt in the OneDrive-backed test directory failed during isolated worker preparation with Windows error 5. A repeat with fresh user-local temporary data and identical candidate bytes passed import, trim, preview and seeking, image modes, Save, Save As, H.264/AAC export, restart, project reopen and reattachment of video and both stills. Source hashes stayed constant. FFprobe counted 286 H.264 frames and 447 AAC frames in the 9.533333-second, 81,600-byte result. The test did a full decode. The different results warrant diagnosing the Windows error, and do not establish that OneDrive caused it. [First composition log](../.toolchain/mission-016-r2-composition.log) · [Local composition log](../.toolchain/mission-016-r2-composition-local.log) · [Results JSON](../.toolchain/mission-016-r2-local-composition-results.json)

On the same successful composition run, Speech Recap recorded one cancellation after Rendering and Verifying were read. The requested cancelled file was absent. Ctrl+E retried the same project, published a fully decodable output and recorded one export completion. Narrator also recorded the invalid trim error and the unsaved-close warning. Keep editing preserved the project and the fixture's draft was restored. The earlier no-phrase cancellation and Save remain in the record. [Speech Recap observations](../.toolchain/mission-016-r2-speech/speech-recap.txt)


The targeted Download retry using local temporary app data closed an active public transfer in 2,703 ms, removed staging and preserved history across restart. Open file and Show in folder were accepted by the Windows shell. The full lane's original Windows error remains in the log. All 27 historical hashes and both candidate ZIPs and their extracted contents revalidated. The original 0.1.7 process reopened and the unchanged owner settings held 11 history records. No matching development AppContainer registration or active Narrator process remained. [Targeted close log](../.toolchain/mission-016-r2-download-close-local.log) · [Preservation evidence](../.toolchain/mission-016-preservation.log)

Reproduce from the checkout with the ARM64 native script actions Test, Integration, WorkerLifecycle, RecoveryIsolated and StudioIsolated. For exact desktop evidence, use the hash-checking wrapper `.toolchain/mission-016-r2-desktop.ps1` with its Download, Supplemental, Extended, or Composition mode. Set `XEN_TEST_DESKTOP_ROOT` to a disposable local directory to repeat the non-synced comparison, and set `XEN_TEST_COMPOSITION_STUDIO_ONLY=1` and `XEN_TEST_COMPOSITION_A11Y=1` for the composition and manual Recap path. Follow the native picker requests in the isolated run directory. Recheck Speech Recap after each terminal state settles.


## Mission 017 Windows compatibility and exact ARM64 candidate

### Filesystem diagnosis

The 0.1.12 revision 2 application completed 24 consecutive atomic settings updates under a fresh OneDrive-backed QA profile. A later run error reproduced Windows 5 during the M4A command, after public HTTPS transfer, interrupted-stage recovery and retry, playlist, clipboard and platform MP4 had passed. The old message exposed a settings-write error but did not identify create, write, flush or replace.

On this NTFS device (Windows build 26200), the archived Studio source and the two failed app-data directories opened as ordinary items at the time of inspection. They had no cloud placeholder state or reparse tag. OneDrive and its Desktop ancestor had cloud reparse tags. Both sandbox fixture directories inherited a deny for deleting children and matched a full-control allow for the user. Unlocked replacement still passed in both roots. The actual owner AppData and the user-local test fixture had no matching deny in this sample. No OneDrive process appeared in the probe's process snapshot. Defender's filtered query returned no matching CFA records. These observations are current metadata, with no retained historical handle owner or filter trace.

The matching CreateFile access probe succeeded for file and directory read and for opening both disposable directories for READ_CONTROL, WRITE_DAC and FILE_READ_ATTRIBUTES. The native MoveFileExW replacement with its production flags returned 5 when a fixture reader held the destination open both with and without delete sharing. The old destination was byte-for-byte intact and the staged file remained. The unlocked control succeeded in both locations. The holder was part of the control. Its identity cannot be attributed to the historical incidents. The 0.1.13 candidate host ran under the same SID as the unelevated test account.

The archived Studio access denial came from host preparation before the worker launch, which encompasses project-local journal replacement, read-only input and tool copies and operation-specific grants. Its exact syscall and holder were unmeasured. Revision 0.1.13 identifies the failed phase. A frozen candidate import, image handling and full composition export under the OneDrive-backed fixture succeeded. There is no evidence that OneDrive, Controlled Folder Access, or the AppContainer caused either observed code 5. [Filesystem probe](../.toolchain/mission-017/filesystem-probe.json) · [Probe script](../.toolchain/mission-017/filesystem-probe.ps1) · [Exact process identity](../.toolchain/mission-017/process-identity.json) · [0.1.12 error replay](../.toolchain/mission-016-r2-download-mission-017-onedrive.log)

### Frozen candidate and recovery

0.1.13 is the frozen Mission 017 ARM64 candidate. ZIP SHA-256 192927D9F520E3CD7614E1DA87507BE34C4D5C4F92DBE592609AEA5BE514BEAF. EXE SHA-256 72D643C7C9375BD0A81E29754004E57DAB8B3D09C9D553B0601DD8B2D31DD221. Nine extracted files and five ARM64 PE headers were verified. Sibling executable tools match the active launcher's tools. Metadata-only retry is bounded at 310 ms cumulative wait and never applies to media output publication. Native tests covered real replacement contention, all 16 Download interruption checkpoints with two recoveries each, the Studio worker, media and isolation recovery. [Candidate manifest](../.toolchain/mission-017/frozen-manifest.json) · [Native status](../.toolchain/mission-017/native-status.log)

The exact candidate completed 24 settings replacements in each of the two locations. In both, a sustained destination lock produced the explicit replacement error while stored and in-memory values stayed intact. Releasing a short-lived lock allowed the same operation to succeed. Exact Download replay passed public HTTPS and complete MP4 decode, live platform MP4 and M4A, clipboard, selective playlist enqueue, queue and history persistence, analysis and bound-stage termination and retry, and active clean close. Active close took 2,278 ms and removed the stage. The Windows shell accepted both Open file and Show in folder. The local supplemental mode verified MP3 conversion and clipboard. [Download](../.toolchain/mission-017/download-onedrive.log) · [Supplemental](../.toolchain/mission-017/supplemental-local.log)

### Narrator evidence

**HUMAN-OBSERVED — GENERAL NARRATOR OPERATION CONFIRMED.** The owner saw Narrator and its reading activity in XEN, heard the speech and could follow it. The owner did not provide per-action observations. The exact 0.1.13 composition trace recorded five saves (initial Save, Save As, pointer Save, Ctrl+S and Ctrl+Shift+S), each with one successful command response, one visible confirmation and one live-region addition. At the addition, focus was on Save As for the button-driven Save As and on Save for the other sampled cases. A successful verified export generated one terminal command reply and one terminal live-region insertion. The test used injected input and observed browser DOM accessibility behavior. [Studio trace](../.toolchain/mission-017/mission-016-qa-1795435465666/studio-accessibility-trace.json)

The first instrumented Studio lane encountered a Windows Firewall prompt near the Recap capture. No exception was granted. The listener sample at that point showed only the isolated WebView2 debugger bound to 127.0.0.1. It does not establish what previously triggered the prompt. The harness close timed out, so retain this outcome alongside the successful import, composition and Save evidence. [Studio log](../.toolchain/mission-017/composition-onedrive.log) · [Listener sample](../.toolchain/mission-017/listener-sample.json)


### Completed Studio, cross-workspace and local release replay

The extended replay of exact 0.1.13 used fresh local app data. It sampled FFmpeg PID 18400 and yt-dlp PID 6752 simultaneously, decoded both results, and later cancelled isolated FFmpeg PID 17244 while Download PID 19148 stayed active. The second Download decoded and left one history item. Startup and active cancellation each had one request, one terminal result and one live-region insertion. Save after cancellation preserved the test project. The long export retry fully decoded. An active-export shutdown exited normally in 4,604 ms, worker PID 8876 ended, the interrupted export did not publish, and the app restarted in 3,184 ms without pending recovery. The long fixture's source and saved project hashes were checked. The earlier Extended attempt used an incomplete QA flag set and timed out at its native picker. [Completed replay](../.toolchain/mission-017/extended-local-replay.log) · [Original attempt](../.toolchain/mission-017/extended-local.log) · [Results](../.toolchain/mission-017/extended-results.json)

A separate same-byte run reopened the OneDrive-backed saved composition and relinked its video and both images. Fit, Fill and Center were exercised, then the original settings were restored. A combined synthetic mode-change test sent a second click before the draft settled. Repeating Center separately confirmed it applied. The original project, Save As copy and keyboard copy matched at SHA-256 23440C83807E63D941448969F8BA67FF0701F088565903D6865C32DD4ABDBAE6. [Relink log](../.toolchain/mission-017/composition-onedrive-relink.log) · [Relink results](../.toolchain/mission-017/mission-016-qa-1795449386150/composition-results.json)

The relink session captured one Ctrl+S completion in Speech Recap and the beginning of one Ctrl+E export. Browser test instrumentation activated Cancel at Verifying, recording one cancel request, one accepted reply, one cancelled export response, one visible terminal result and one live-region addition, then restored Save focus. The target was absent. Recap did not show a cancellation entry in this sample. The trim error produced one alert change from Apply trim and an actual normal-close request displayed one named and described unsaved dialog focused on Save changes. Keep editing preserved the project and returned focus to Studio. Native accessibility event counts and independent audible observations of these specific actions were not recorded. [Cancellation trace](../.toolchain/mission-017/cancellation-verifying.json) · [Error and close trace](../.toolchain/mission-017/studio-relink-accessibility-trace.json) · [Speech Recap](../.toolchain/mission-017/speech-recap.txt)

Local release 0.1.13 replaced only the root executable. All bundled tool binaries already matched. The 0.1.7 executable, ZIP and historical archive hashes were verified before replacement. The owner settings retained their original hash and 11 history items. The promoted executable passed an isolated post-promotion Download HTTPS analysis and opened Studio with Import video enabled. The normal launcher was reopened on the owner profile with its settings hash unchanged. The Computer Use capture could not target the normal window after two attempts. The smoke replay used the promoted root executable with isolated data and loopback instrumentation. No public package was published. [Local release log](../.toolchain/mission-017/local-release.log) · [Promoted executable smoke](../.toolchain/mission-017/promoted-smoke.log)

Reproduce native results with `scripts/native.ps1` and its Test, Integration, WorkerLifecycle, StudioIsolated and RecoveryIsolated actions. The exact desktop wrapper `.toolchain/mission-017/desktop-replay.ps1` checks the candidate hash. Use Download for the OneDrive-backed profile and Supplemental or Extended with -Local for disposable local data. Point `XEN_TEST_COMPOSITION_REOPEN` at the saved synthetic composition run for the relink replay. Run `.toolchain/mission-017/filesystem-probe.ps1` with the project root to reproduce the controlled native replacement and metadata observations.


## Mission 018 creator workflow

The source build passed TypeScript and the frontend build. The frozen Windows ARM64 package contains nine verified files and five ARM64 PE binaries. ZIP SHA-256 842753CC8742B1B67678C22C206B8F28CCB94391AA87AB52FBA647DEED88BEE7. EXE SHA-256 9CC7CD052D14E218C6648BF3D5C043563F807934884B5DD6CB79BF3CA6835724. [Manifest](../.toolchain/mission-018/frozen-manifest.json)

Baseline 0.1.13 and candidate 0.1.14 completed the same Windows test flow with two HTTPS downloads, a real native file-picker sequence, preview and trim, all image layout modes, Save As, and all three relinks after restarting. The 9.533333-second result contains 286 H.264 frames and 447 AAC frames and fully decoded. The fixture source hashes were unchanged. The candidate retained one terminal cancel request, matching response, and live-region insertion, published no cancelled output, and returned keyboard focus to Save. The first replay's synthetic Ctrl+E key encoding was invalid. A Windows-injected Ctrl+E supplied that activation, and the harness key format was corrected for future runs. [Baseline log](../.toolchain/mission-018/baseline.log) · [Candidate log](../.toolchain/mission-018/candidate.log) · [Exact results](../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/composition-results.json)

At the device's existing WebView scale (devicePixelRatio 2.02), the Import button rose 208 CSS px, the playback scrubber rose 133 CSS px, and the first trim field rose 133 CSS px. Trim is now reachable via a near-top link. Enter focuses its heading and the next Tab focuses Trim start. Add batch links focuses the batch input. Compose and export also exercised WebView widths 960, 760 and 580, with forced-colors and reduced-motion emulation. [Screenshot comparisons](engineering/UX_PRODUCT_AUDIT.md)

**HUMAN-OBSERVED — GENERAL NARRATOR OPERATION CONFIRMED** carries forward from the owner's direct observation in Mission 017. Mission 018 confirms accessible names, keyboard navigation, status semantics, visible feedback, and cancellation focus in the application. New operation-specific audible speech and physical keyboard or touch sessions remain untested. [Human verification guide](engineering/HUMAN_VERIFICATION_GUIDE.md)

The normal Windows window measured 1,169 × 763 CSS px and the native maximized window 1,426 × 862. Import stayed visible with zero horizontal overflow in both and in maximized 125% WebView content zoom. The Import target grew from approximately 40 to 50 CSS pixels at 125%. The Windows text-size control, a second display scale, and physical touch were not tested. [Layout measurements](../.toolchain/mission-018/layout/mission-016-qa-1795452703641/layout-results.json) · [125% screenshot](../.toolchain/mission-018/layout/mission-016-qa-1795452703641/studio-maximized-125-percent-webview.png)

The frozen candidate passed direct HTTPS redirect and full decode, live YouTube MP4 and AAC M4A, selective enqueue from seven playlist entries, paused queue and verified history after restart, interrupted analysis and journaled staging recovery, retries, shell actions, and shutdown during an active download in 3,849 ms. Windows local settings passed 24 verified replacement writes. Both initial Download runs exited 1 after the clipboard assertion timed out. The diagnostic replay observed the app calling out a busy clipboard immediately after the test helper replaced the contents and confirmed a later native read matched the intended invalid sample. [Download replay](../.toolchain/mission-018/download-local.log) · [Clipboard diagnostic](../.toolchain/mission-018/supplemental-local-diagnostic.log)

Native Test, Integration, WorkerLifecycle, RecoveryIsolated, StudioIsolated and the ARM64 AppContainer compile check passed. Integration covered 16 interruption checkpoints with two restarts. The aggregate Check action stopped on pre-existing Rust formatting differences in untouched files. [Native results](../.toolchain/mission-018/native-status.log) · [Formatting output](../.toolchain/mission-018/native-Check.log)

The final supplemental replay exited 0 on the same frozen executable. One user-equivalent Paste retry after the Windows busy message passed the invalid-scheme case. Valid, plain text, empty, multiline, deliberately busy, opt-in and original-clipboard restore checks also passed. MP3 conversion produced a single verified MP3 stream, 7.766667 seconds and 209,263 bytes. The normal 0.1.13 executable reopened and the owner settings hash remained unchanged. [Successful supplemental replay](../.toolchain/mission-018/supplemental-local-retry.log) · [Preservation log](../.toolchain/mission-018/preservation.log)


## Mission 019 local qualification and multi-clip development

Rechecked the 0.1.13 launcher and package, 0.1.14 ZIP and extracted executable. The 0.1.14 archive matched all nine file digests and five ARM64 PE headers. Reused Mission 018's exact automated Studio import, playback, trim, Save and Save As, reopen, export and cancel, Download and clipboard replays, plus the native recovery and AppContainer suites. Owner verification is deferred. General audible Narrator operation remains human-observed from Mission 017. No promotion was authorized. [Owner walkthrough](engineering/HUMAN_VERIFICATION_GUIDE.md) · [0.1.14 manifest](../.toolchain/mission-018/frozen-manifest.json)

The 0.1.15 sequence replay finished with exit 0 on the extracted AppContainer-enabled build. Windows multi-select added the 8-second video and 44.966-second clip. A duplicate of the first source got its own row and trim. Keyboard Enter moved the third row earlier, retained focus on that row's move button, and the WebView accessibility tree exposed the updated name. The resulting three-clip total was 54.966 seconds after trim. The saved file contained schema 3, the ordered clip IDs, and no source path. The first run passed the editing steps and stopped after forced restart when the harness tried to activate Studio before React mounted. The rerun added a readiness wait. The application and package stayed the same. [Sequence results](../.toolchain/mission-019/evidence/sequence-results.json) · [Sequence screenshot](../.toolchain/mission-019/evidence/02-reordered-sequence.png) · [First replay](../.toolchain/mission-019/sequence-before-mount-wait.log) · [Passing replay](../.toolchain/mission-019/sequence.log)

The real Cancel action stopped an active import of a long fixture without changing the committed sequence. Removing a duplicate only affected the draft. A forced process exit with that draft reopened the prior three-clip commit. The restored project had no active source grants, refused a mismatched selection, and reattached both matching originals independently. The duplicate reference shared one verified attachment while keeping its separate trim. All three test source hashes and the committed project hash matched after the replay. Multi-clip export was disabled in the interface and rejected by the native command.

A separate replay opened the exact Mission 018 schema 2 fixture, checked trim and image timing and layout metadata, relinked the video and both images through the picker, and saved a schema 2 copy with identical metadata. The original project and disposable input copy retained their original bytes. The resulting 81,600-byte MP4 fully decoded and contained 286 H.264 frames and 447 AAC frames over 9.533333 seconds. The schema 1 migration passed the unit test. [Legacy results](../.toolchain/mission-019/evidence/legacy-results.json) · [Legacy replay](../.toolchain/mission-019/legacy.log)

Native Test passed 32, Integration passed 5, WorkerLifecycle passed 5, RecoveryIsolated passed 3, and StudioIsolated passed 2. The project atomic-save recovery cases now exercise schema 3. The aggregate Check command failed rustfmt. The pre-edit and Mission 018 outputs both contain exactly the same remaining `engine.rs` hunks at lines 18, 464 and 791. They are formatting-only changes to an import, a closure and a flag expression. The changed Studio files were formatted. This is a recorded baseline, with the gate still failing. [Baseline](../.toolchain/mission-019/rustfmt-before.log) · [Current check](../.toolchain/mission-019/native-Check.log) · [Native status](../.toolchain/mission-019/native-status.log)


The exact 0.1.15 Download smoke rejected local HTTP, missing and removed destinations, and a read-only destination. A public HTTPS redirect produced the expected 834,563-byte MP4 with a complete H.264 and AAC decode. Restart restored the isolated destination and verified history. The separate ARM64 Cargo compile check with AppContainer enabled passed. The active executable reopened after all three successful desktop replays with the owner settings hash unchanged. [Download smoke](../.toolchain/mission-019/download.log) · [ARM64 compile](../.toolchain/mission-019/native-Compile.log) · [Preservation](../.toolchain/mission-019/preservation.log)

Reproduce with `pwsh -NoProfile -File scripts/native.ps1 BuildIsolated` and the Mission 019 freeze script. From the project root, `pwsh -NoProfile -File .toolchain/mission-019/desktop-replay.ps1 Sequence` runs the test against the extracted byte-checked candidate and prints the requested native picker steps. `Legacy` and `Download` run the remaining replays. Use fresh temporary app data and the prepared disposable fixtures. The replay wrapper normally closes the root executable and restores it at exit. [Sequence and legacy checks](../scripts/sequence-qa.mjs)


## Mission 020 Creator Studio

The extracted 0.1.16 Windows ARM64 development candidate exported a three-row red, blue, red sequence with a duplicate source, per-clip trim, and mixed source dimensions, clocks, and audio. The native picker chose the two originals. The WebView tested playback, trimming, keyboard reorder in both directions, Save, and two separate native export destinations. The 36-second, 301,836-byte MP4 contained exactly 1,080 H.264 frames and 1,688 decoded AAC frames. The replay checked the color of every frame and checked tone, intentional silence and resumed tone by decoding audio. It fully decoded both streams. The second export cancelled with no output. The two source hashes and saved project hash matched. The focused replay passed after raising the Node PCM capture buffer and adding an enabled-state wait before Play. Earlier failures were a playback timing assertion, the PCM helper hitting its buffer limit, and an unattended picker timeout. The package did not change between attempts. [Results](../.toolchain/mission-020/evidence/sequence-export-results.json) · [Fixture MP4](../.toolchain/mission-020/evidence/Ordered%20sequence.mp4) · [Passing replay](../.toolchain/mission-020/export.log)

The isolated native sequence case processed two and three rows, checked exact output order for 180 frames, and checked audio in every tenth of a second away from codec joins. It also verified no overwrites and cancellation during verification. Isolated recovery interrupted a sequence while rendering and after publication. The worker ended with the first interruption. Recovery preserved the completed MP4 from the second interruption, protected original bytes and was idempotent across two restarts. [Native Studio](../.toolchain/mission-020/native-StudioIsolated.log) · [Native recovery](../.toolchain/mission-020/native-RecoveryIsolated.log)

The exact schema 2 replay relinked the video and both still images, saved a metadata-identical copy, and fully decoded the 9.533333-second legacy export. The same replay reopened the saved schema 3 sequence in fresh app data, attempted export before relinking, and selected the wrong source. The native command rejected the detached sequence before opening a destination, and the UI remained disabled after the mismatched relink. [Legacy results](../.toolchain/mission-020/evidence/legacy-results.json) · [Missing-source screenshot](../.toolchain/mission-020/evidence/sequence-relink-error.png) · [Replay](../.toolchain/mission-020/legacy.log)

The branding appeared in Windows title and native picker icons and in the desktop shell. The embedded executable icon and version resource were read back, and the ICO contains 16, 24, 32, 48, 64 and 256 pixel entries. The NSIS art is 150 × 57 and 164 × 314. The exact build switched between Light and Dark, persisted Dark after restart, and defaulted to Auto using WebView2's Windows preference. WebView emulation exercised live Auto color changes, 580-pixel layout, forced colors and reduced motion. The host's theme preference stayed in place. Native menu and dialog colors stay system-managed. File, Edit, View, Tools, Window and Help were visible. Human Narrator, a production shortcut install, and OS-level theme and high contrast changes were not exercised. [Appearance results](../.toolchain/mission-020/evidence/appearance-results.json) · [Icon verification](../.toolchain/mission-020/evidence/branding-assets.json)

The exact Download smoke passed public HTTPS, full decode, missing and denied destinations, local HTTP rejection, and restart of the test history. Test, Integration, WorkerLifecycle, RecoveryIsolated and StudioIsolated passed. The aggregate Check command fails on the same three pre-existing `engine.rs` format differences captured before this mission. [Download](../.toolchain/mission-020/download.log) · [Native status](../.toolchain/mission-020/native-status.log) · [Format baseline](../.toolchain/mission-020/rustfmt-before.log)

Run the native Windows ARM64 builds from the project root through `scripts/native.ps1 BuildIsolated`. The Mission 020 freeze script verifies the previous sibling tools and extracts into a fresh folder. Run `pwsh -NoProfile -File .toolchain/mission-020/desktop-replay.ps1 Export` for the exact sequence with the printed native picker requests. `Appearance` and `Download` require no picker input. `Legacy` accepts the optional `XEN_TEST_MISSION020_SAVED_SEQUENCE` path to a disposable project produced by Export for the detached and wrong-source checks.

## Mission 021 evidence

The frozen 0.1.16 preview ran with AppContainer, disposable app data and disposable media. The approved portable executable was preserved. Per-operation audible Narrator announcements, physical keyboard and touch inputs require separate evidence. See the [verification matrix](engineering/VERIFICATION_MATRIX.md).

Mission 021 exact-artifact outcomes are recorded in [the Windows lifecycle runbook](engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md). The production-identity installer was previewed and the distinct installed ARM64 pilot passed the signed upgrade, restart, migration and rollback lanes. Unit Test reported 32 passing and 18 intentionally ignored; the selected ignored suites were run through separate native actions.

## Mission 021B

Run installed Mission 021B QA only against the frozen optimized installer with a disposable known-folder profile and a recorded exact payload hash. The release binary audit, test outputs, and installation notes are recorded under .toolchain/mission-021b.

Exact 0.1.19 installer, Download, Studio, migration, appearance and native worker results are recorded in the [Mission 021B lifecycle qualification](engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md). Activation is a separate owner approval.

## Mission 021C installed regression

All four post-activation installed lanes passed against the active installation bytes with an isolated test profile. Download exercised HTTPS, unsafe destination refusal, progress, cancel and preserved history. Studio exercised AppContainer, multi-clip import, muted preview, per-clip trim and ordering, Save, a fully decoded and frame-verified export, cancellation without publication, and a legacy reopen, relink and export. Appearance exercised Light, Dark, restart persistence, emulated Auto, and forced colors. Native Check, Test, Integration, StudioIsolated, RecoveryIsolated, and WorkerLifecycle all passed. The installed app then reopened from the primary shortcut using ordinary Windows paths; the live settings hash matched the activation snapshot, and the WebView process had no test debugging port.

The audio-on stall remains failed. The endpoint clock and controls are documented in the playback investigation. No physical input or audible Narrator claim was added.

## Mission 022 development verification

Windows ARM64 Check, Test, Integration, StudioIsolated, RecoveryIsolated and WorkerLifecycle passed. Results include 34 default Rust tests, five integration and Download recovery tests, three isolated Studio tests, four isolated recovery tests and five lifecycle tests. The two new catalog tests exercised exact digests, cancellation checks, Windows file identity and unchanged-path source replacement rejection. The pre-existing suites exercised staged Download publication, isolation, media export, sequence order, interrupted Studio publication and worker cleanup. [Media Library scope and limits](engineering/XEN_MEDIA_LIBRARY_READINESS.md)

The additional isolated native Library case passed app-owned proxy and bounded JPEG generation and scanned 10,000 generated assets in 4,065 ms. See the [measurements and scope](engineering/XEN_MEDIA_LIBRARY_READINESS.md). Windows Security blocked the controlled desktop replay at a permission prompt. Inbound access stayed blocked. [XEN-LIB-004](engineering/MASTER_BACKLOG.md)

## Mission 022B

Exact 0.1.20 ran ordinarily with a disposable Windows profile and no debugging flags. It indexed two videos from a native picker, showed thumbnail and exact-copy detection, saved a display name, played video-only, imported into isolated Studio, trimmed to six seconds, reopened the project and produced a verified 320 × 180 H.264 MP4. Both source hashes stayed equal to preflight. 0.1.21 passed Aggregate Check, 35 default Rust tests, five scoped Studio tests, Download integration, four isolated recovery tests, and worker lifecycle. [Evidence and benchmarks](engineering/XEN_MISSION_022B_REPORT.md)

The completed-history fixture accepted only the selected completed asset and refused its adjacent file in the exact 0.1.21 desktop run. SQLite integrity was ok, and both generated source hashes were unchanged. A separate .21 run preserved selection order, reordered and appended into Studio, and exported a 64.966667-second H.264/AAC sequence. See the [exact playback follow-up](engineering/XEN_PLAYBACK_INVESTIGATION.md) for the recovered render clock observation and remaining audible checks.

A dedicated native Library test cancelled after 25 entries, retried to exactly 40 records, skipped a junction and refused direct file import through it. The generated source outside the approved tree retained the same bytes, and SQLite integrity returned ok.

## Mission 022C

Aggregate Check and all native regression lanes passed, including 38 default tests in the first aggregate test run, seven isolated Studio and Library tests, Download integration, isolated recovery, worker lifecycle, and AppContainer scope. Two additional native checks verified actual predecessor catalog copies and an independent reader during an open transaction. Exact 0.1.22 reopened a migrated catalog and displayed one asset in two collections after normal restart. Three source IDs went to AppContainer Studio, saved as a project, and produced an independently probed 64.966667-second H.264/AAC MP4. [Report and screenshots](engineering/XEN_MISSION_022C_REPORT.md)

## Mission 022C gallery refinement

Exact 0.1.23 ordinary fresh catalog initialization, native import, automatic metadata/JPEG with no playback proxy, Grid/List, disclosure controls, Unicode membership preservation and the same-size screenshot comparison passed. Aggregate Check, 39 default tests, isolated Studio/Library and Download integration, isolated recovery, worker lifecycle, and AppContainer scope passed. [Refinement evidence](engineering/XEN_MISSION_022C_GALLERY_REFINEMENT.md)

## Mission 022D

The ten-file 0.1.23 integrity inventory, installed 0.1.19 settings and executable, fixture isolation and the 022C archive were checked again. The [consolidated evidence](engineering/XEN_MISSION_022D_REPORT.md) records the startup comparison, earlier actual-media versus synthetic timings, a new unmuted media-clock observation and remaining independent lanes.

## Mission 023

The twelve- and twenty-clip 720p workloads decoded to 3,600 frames with the expected marker order, AAC output and unchanged source hashes. The exact 0.1.24 desktop replay verified timeline geometry and edits, Library drag, an actual transition, themes and narrow layout. See the [A–Z report](engineering/XEN_MISSION_023_REPORT.md) for regressions, screenshots and limits.

## Mission 024

Native tests verified all seven audio file formats, 30-, 60- and 120-second mixes, decoded markers, source identity, project reattachment, muted-original and solo playback in output, and the existing lifecycle checks. Exact 0.1.25 audio timeline testing passed with a native-registered disposable catalog. Native desktop picker completion remains open. [Evidence](engineering/XEN_MISSION_024_REPORT.md)
