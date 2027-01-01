# XEN Media Downloader

XEN is a native Windows ARM64 desktop app for downloading authorized public media and editing local video clips. It uses Tauri 2, Rust, React, and TypeScript. Site availability varies with yt-dlp extractor support and the source's access rules.

## Build and run on this Surface

```powershell
Set-Location 'C:\Users\frank\OneDrive\Desktop\XEN-Media-Downloader'
pwsh -NoProfile -File .\scripts\native.ps1 Build
Start-Process '.\src-tauri\target\aarch64-pc-windows-msvc\debug\xen-media-downloader.exe'
```

The development EXE can find the tools directory from this project. Put all four executables in a tools folder beside a moved EXE. The build command only creates the root launcher if none exists. Close XEN before running a build that shares the same application ID.

## Prepare a development machine

1. Install ARM64 Node.js and npm from [Node.js](https://nodejs.org/en/download). Windows 11 supplies WebView2. See [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/).
2. Install [Microsoft C++ Build Tools](https://learn.microsoft.com/en-us/cpp/overview/acquire-msvc) with Desktop development with C++, the ARM64/ARM64EC C++ toolset, and the Windows 11 SDK. This step requires administrator privileges.
3. Install stable Rust for `aarch64-pc-windows-msvc` with [rustup](https://rustup.rs/). The build script uses the project-local install under `.toolchain` on this Surface.
4. In the project's `tools` directory, place `yt-dlp.exe` (renamed from `yt-dlp_arm64.exe` in [yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases)) and `ffmpeg.exe` and `ffprobe.exe` from the same ARM64 static archive in [yt-dlp FFmpeg builds](https://github.com/yt-dlp/FFmpeg-Builds/releases). Add deno.exe from the Windows ARM64 archive in [Deno releases](https://github.com/denoland/deno/releases/tag/v2.9.8). Use the pinned versions in the release-readiness report and check upstream digests before executing binaries.
5. Run `npm.cmd ci --no-audit --no-fund` from the project root to reproduce the JavaScript dependencies.

```powershell
pwsh -NoProfile -File .\scripts\native.ps1 Dev
pwsh -NoProfile -File .\scripts\native.ps1 Test
pwsh -NoProfile -File .\scripts\native.ps1 Integration
pwsh -NoProfile -File .\scripts\native.ps1 Integration -Live
```

The Rust integration test build generates and consumes local test fixtures with separate H.264 and AAC DASH streams. Production rejects local sources. The live option also downloads MDN's [public rabbit320.mp4 tutorial sample](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Accessibility/Multimedia). See PROJECT_STATE.md for observed results.

## Download media

Paste a video link and select **Analyze**. The app displays the metadata and formats supplied by yt-dlp. Choose **Best quality**, **MP4 video**, or **MP3 audio**. Select a listed resolution or leave **Best available** selected. MP4 requires compatible streams. Some direct file links supply limited metadata.

Set the destination with **Change folder**. After transfer and processing, FFprobe checks the file before XEN saves it and records a history entry. Use **Open file**, **Show in folder**, or **Cancel** during the relevant stage. The app stores the chosen folder and up to 100 verified history entries in Windows local app data.

YouTube, Facebook, Instagram, TikTok, X, Reddit, Pinterest, and other sites depend on their current yt-dlp extractors and the individual link. For YouTube JavaScript challenges, XEN uses bundled Deno and the packaged yt-dlp components. Use links for content you own or have permission to download.

## Production build and portable ARM64 package

```powershell
pwsh -NoProfile -File .\scripts\native.ps1 Check
pwsh -NoProfile -File .\scripts\native.ps1 Production
pwsh -NoProfile -File .\scripts\package.ps1
```

Production builds write to the Cargo release target. The packaging script checks native PE architecture, then assembles the portable zip in `artifacts`. Extract the whole archive before opening the app. Keep `tools` alongside the executable. See [platform compatibility](docs/PLATFORM_COMPATIBILITY.md) and [QA results](docs/QA_REPORT.md).

When testing a release, set XEN_DESKTOP_EXE to the extracted executable and run node scripts/integration.mjs --desktop. The runner uses a separate WebView2 profile, a Windows-only PATH and a temporary loopback debugger. Close the running XEN instance before setting XEN_TEST_FRESH_SETTINGS=1 to exercise empty app settings. Fresh-settings QA restores the original settings file and keeps the test downloads under .toolchain. For the Mission 006 queue and platform run, also set XEN_TEST_MISSION006=1, XEN_TEST_CORE_ONLY=1, and XEN_TEST_PLAYLIST_URL to the authorized YouTube playlist listed in the QA report. For the focused Windows clipboard and MP3 run, set XEN_TEST_MISSION006_SUPPLEMENTAL=1 with the Mission 006 and core flags.

The project-root launcher is the locally tested 0.1.5 release. Its [portable ARM64 archive](artifacts/XEN-Media-Downloader-0.1.5-win-arm64.zip) has SHA-256 7B821346195201635946828F818C0FA2A7F4C263C7C56DC9E502D16E0998776D. The verified 0.1.4 executable and ZIP are retained in .toolchain/mission-006-recovery. Close XEN before restoring a recovery executable.

Production accepts public HTTPS on port 443. The network guard blocks local, private and link-local destinations. Windows Job Objects manage media subprocess lifetime and cancellation, and a normal close gives jobs time to remove staging. Refer to the [security audit](docs/SECURITY_AUDIT.md) for enforcement scope and the [release-readiness report](docs/RELEASE_READINESS.md) for checksums, runtime requirements and verification limits.

## Download manager

Paste one authorized link under **Single link**, select **Analyze**, choose an output and resolution, then download immediately or add that selection to the queue. **Best quality** uses the best supported streams. **Best compatibility** creates MP4 and prefers H.264/AAC. MP3 converts the source audio. M4A saves an offered M4A audio stream without re-encoding.

Under **Batch links**, enter one HTTPS URL per line, choose a default output, and add the links. The locally saved queue holds up to 100 rows. Adding more than 10 new links at once needs confirmation. The queue filters invalid and duplicate URLs. Change pending output modes in the manager and select **Start / resume**. Each job analyzes its source before downloading. **Pause queue** leaves the current job running. **Cancel** stops the active job or cancels the selected pending item. Retry moves an interrupted, failed or cancelled job to the tail. After reopening XEN, queued work stays paused until you select Start / resume.

Enable **Clipboard shortcut** to reveal **Paste link(s)**. The button copies eligible links into the form for review. Disable the checkbox to hide it. Completed downloads persist across restart and offer **Open file** and **Show in folder**. Clearing completed history requires confirmation and preserves downloaded files. The queue saves job order, link, output, quality, destination and available metadata. A shutdown during work leaves interrupted jobs available for manual retry.


Paste an explicit YouTube playlist URL under **Single link** and select **Preview playlist**. XEN shows up to 100 entries, including duration and thumbnails when available. Select individual videos and choose **Add selected**. Selecting more than 10 new links requires confirmation. Unavailable entries are disabled. Other playlists can be added as individual authorized video links.


## XEN Studio research

Mission 007 evaluated Studio against the 0.1.4 downloader and preserved a separate byte-checked recovery copy in .toolchain/mission-006-recovery and tested editing primitives with generated media. The first Studio workflow is available in 0.1.5.

- [Architecture and product requirements](docs/xen-studio/MASTER_ARCHITECTURE.md)
- [Desktop design](docs/xen-studio/UX_DESIGN_SYSTEM.md) and [accessibility criteria](docs/xen-studio/ACCESSIBILITY_REQUIREMENTS.md)
- [Repository evaluation](docs/xen-studio/OPEN_SOURCE_EVALUATION.md) and [optional AI](docs/xen-studio/AI_ENGINE_RESEARCH.md)
- [How to export a cookies.txt file](docs/COOKIES.md)
- [Surface Pro X tests](docs/xen-studio/PROOF_OF_CONCEPT_RESULTS.md) and [threat model](docs/xen-studio/SECURITY_THREAT_MODEL.md)
- [Publishing research](docs/xen-studio/PUBLISHING_RESEARCH.md) and [implementation roadmap](docs/xen-studio/IMPLEMENTATION_ROADMAP.md)


## Edit a single clip in Studio

Open **Studio**, choose **Import video** and select a local video. Use Play, Pause, Restart, Playback position, and the volume controls in the preview. Set the trim start and end with seconds or hours:minutes:seconds. Apply trim aligns the selection to real frame boundaries. Use the Up and Down keys in either field to move by one frame.

Save the project as a .xenproj file. **Open project** restores its trim. If the source is not attached, choose **Locate source video** and select the original. **Export MP4** writes a verified H.264 clip with AAC audio when present. Choose a new output filename. The original remains read-only and finished output appears only after a full decode and media checks.

This release supports one video at a time, up to one hour, 216,000 frames, 8 GiB and 4,096 pixels on either dimension, subject to the preview size limit. Supported containers include MP4, MOV, MKV, WebM, AVI and selected transport streams. Local aliases and cloud-only files may be unsuitable. See [workspace and shortcut behavior](docs/xen-studio/NAVIGATION_AND_WORKSPACES.md) and [current QA evidence](docs/QA_REPORT.md).

## Studio image composition in 0.1.6

Import a local video, set the trim, and add optional Intro and Outro cards. PNG, JPEG and WebP stills are accepted. Choose 0.1 to 30 seconds and select Fit, Fill or Center, then apply the card settings. Generate Preview composition to play or seek by segment. Return to the source preview to adjust trim from the playhead.

Save or Save As stores a local .xenproj. On reopen, locate each original through its picker. Export MP4 writes a new H.264 file and includes AAC when the source has audio. For output size, preserve the source display dimensions at even pixel boundaries. Studio generates a lower-resolution private playback copy. See the [release report](docs/RELEASE_READINESS.md) for the launcher's current status.

## Studio recovery and shortcuts in 0.1.7

Use Ctrl+Shift+S from Studio to open the native Save As dialog. The visible Save As button and File menu command remain available. If an interrupted export needs attention, Studio leaves a local recovery notice. Retry is manual. The original committed .xenproj remains usable when an interrupted save never reached replacement. See the [QA report](docs/QA_REPORT.md) for recovery boundaries and the reproducible ARM64 fixture commands.


## XEN Creator Studio 0.1.16 development candidate

The branded ARM64 development archive contains the existing Download workspace and adds ordered multi-clip MP4 export in Studio. Enable the existing AppContainer development opt-in before using sequences. Import clips, select and trim each, arrange the order, and export to a new name. In Settings, choose Light, Dark, or Auto. The 0.1.13 root launcher continues to be the active installation. [Development package and replay](docs/RELEASE_READINESS.md) · [Help and notices](docs/engineering/XEN_LEGAL_AND_PRODUCT_DRAFTS.md)

## Windows installer and update pilot

XEN Creator Studio uses a per-user ARM64 NSIS installer. The local development updater has a distinct identity and package-signing key. See [installation, migration and recovery](docs/engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md) and the [master requirements](docs/engineering/XEN_MASTER_PRODUCT_REQUIREMENTS.md).

## Mission 021B

The local ARM64 release candidate is XEN Creator Studio 0.1.19. Normal installed launch uses the signed-off Desktop shortcut after activation. See the [Windows lifecycle runbook](docs/engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md) for the active build, hashes, backup, and qualification.

### Using the installed Studio

Open **XEN Creator Studio** from the primary Desktop shortcut after activation. In **Studio**, import one or more videos, select a clip, set the trim boundaries, and choose **Apply trim**. Use **Move earlier** or **Move later** to arrange the sequence. **Save project** creates a .xenproj file. **Export MP4** renders a verified output to a new destination. Choose **Light**, **Dark**, or **Auto (Windows)** in Settings. The native **Help → Check for Updates** command opens the local release status.

## Mission 021C

The current local release is 0.1.19. Open XEN Creator Studio from the primary Desktop shortcut. [Activation and recovery record](docs/engineering/XEN_WINDOWS_INSTALLATION_UPDATES.md) · [Preview audio limitation](docs/engineering/XEN_PLAYBACK_INVESTIGATION.md)

## Projects and production templates

Projects lists previously opened and saved Studio projects. Change a catalog display name or use Favorites to organize it. Duplicate or restore a checkpoint to create a separate editable file. Studio still uses the native Open, Save and Relink dialogs.

The six production templates create actual clip plans and preset output format, caption style and mix levels. Add authorized Library or local media. Trim clips to the target plan or explicitly accept the existing timing.

Verified Studio MP4 exports appear under Exported artifacts. Save a portable package for a project with linked videos and inline settings. Use a linked .xenproj when separate audio, logos or image cards are needed. [Project and package documentation](docs/engineering/XEN_MISSION_026B_ARCHITECTURE.md)
