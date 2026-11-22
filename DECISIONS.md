# Architecture decisions

## Native Windows ARM64

Tauri 2 hosts the React and TypeScript interface in WebView2. Rust owns the filesystem and process operations. Mission 001 targets `aarch64-pc-windows-msvc` and builds a debug EXE. One Cargo job and disabled debug symbols reduce pressure on the 8 GB Surface.

## Media processing

yt-dlp extracts metadata and chooses streams. Best quality follows yt-dlp format ordering. MP4 prefers MP4 video and M4A audio when tracks are separate. Audio mode extracts and converts with FFmpeg. All three native tools came from upstream Windows ARM64 releases whose SHA-256 digests were verified.

The backend accepts HTTP and HTTPS links without embedded credentials, disables external yt-dlp configurations and plugins, and passes the URL as a structured process argument after the option terminator. The app exposes no credential extraction, DRM handling, updates, or remote scripting components. Network traffic is limited to media sources and associated assets. A Windows Job Object owns the media process tree and closes on cancellation or shutdown. One download runs at a time per app instance.

Each download stages in a unique directory within the destination. FFprobe verifies readable packets in the expected streams, media duration, and the requested container. This integrity check scans packets. An atomic Windows move with a no-replace destination publishes the verified file. The staging directory is removed after normal completion or cancellation.

## Local history

A settings JSON file under Windows local app data records the destination and up to 100 completed entries. A temporary file is used to atomically replace settings. Open and reveal commands use history IDs.

## Mission 002 reliability and packaging

Abort on unavailable media fragments. Use bounded retry backoff and a source-duration check when metadata permits. Label per-stream progress and prefer H.264 and AAC in MP4 mode when equally suitable at the selected resolution. Avoid transcoding video. The first Tauri plugin prevents overlapping instances from overwriting settings.

Restrict FFprobe to standalone media demuxers and recognized codecs. HTTP and HTTPS intake still supports local media servers. Extractors own their redirects and dependent requests. Treat URLs and tools according to this interactive desktop trust boundary.

Release builds resolve media tools beside the executable. The portable ARM64 ZIP packages those tools with source references and licenses. Production builds write to a separate target directory so a working launcher can be retained until the candidate passes QA.


## Mission 003 network policy and tool isolation

The public HTTPS guard supersedes the HTTP/HTTPS intake and direct thumbnail loading used by earlier missions. All public extraction and download jobs use an authenticated local CONNECT gateway that checks the full DNS answer set and connects to a pinned permitted address. Rust fetches thumbnails through that gateway and gives WebView2 capped image data. FFmpeg and FFprobe handle staged files with restricted protocols and demuxers. Local HTTP exists only in the compiled test harness.

Bundle ARM64 Deno for the packaged YouTube solver. Disable remote components and inherit neither proxy overrides nor Python search paths. The gateway and tool-level restrictions are the portable operating mode. Operating-system enforcement of tool egress and filesystem access remains a release follow-up.

## Mission 004 Windows tool lifecycle

Provide the job and pipe handle list at process creation, using the documented Win32 creation attributes. That ordering contains descendants that launch immediately. Keep tool arguments separate and use a narrowly populated environment and scratch directory. Windows job membership governs lifecycle while the authenticated CONNECT proxy governs application-routed media requests. Choose a separate isolation design before claiming OS network or filesystem containment.

Normal window closure cancels analysis and download work and lets process and staging cleanup finish within a bounded interval. File association and reveal work run separately from the UI and release the settings lock before Windows is called. The shell receives a standard path when its length and syntax permit.

## Mission 005 queue and format decisions

Keep a single FIFO queue in the desktop session. Starting the queue runs one analysis and download at a time. Pause prevents dispatch of the next pending job. Native cancellation still stops the active tool tree when requested. A scoped operation ID prevents a late cancellation from reaching a different job. Queue rows capture their mode, optional resolution, and destination. Retries reanalyze source metadata and join the tail. URLs are normalized for duplicate checks among pending and active jobs. Strip fragments and retain query strings.

Completed downloads are separate from pending work and retain their existing local settings format. New entries include final verified size. Older entries remain readable and omit that size. Clearing completed history only updates settings. Pending, failed, and cancelled queue rows are session-only.

Best quality uses the best supported streams and a verified supported container. MP4 compatibility mode prioritizes H.264 and AAC and preserves a requested resolution. MP3 conversion remains available. M4A selects a source M4A stream and FFprobe verifies an audio-only M4A file with AAC or ALAC. The clipboard shortcut requires opt-in and a separate button press. The imported URLs remain local until the user analyzes or starts a job.

The upstream yt-dlp documentation describes bounded item selection and flat playlist inspection. Flat entries can omit metadata and require per-extractor handling of transparent results and entry URLs. A complete playlist preview needs a separate guarded metadata operation, bounded enumeration and per-entry validation. Mission 005 retains one job per submitted URL and defers playlist preview and expansion. [yt-dlp video selection and playlist options](https://github.com/yt-dlp/yt-dlp#video-selection)


## Mission 006 durable queue and bounded playlists

- Store the ordered queue, destination, format, quality, metadata and recovery record in the existing local settings JSON. The native mutex and temporary file replacement commit queue and verified history together. Legacy settings load with an empty queue. The renderer serializes writes before acknowledging changes or dispatching new jobs.
- Persist the isolated staging directory before transfer. After FFprobe verifies the output, write the proposed publication receipt with Windows volume and file identity, modification time and size. Publish without overwriting any existing file. On startup, reconcile a matching receipt into history once and quarantine a recognized leftover stage by renaming it. Interrupted jobs remain paused, and retry starts a new transfer.
- Limit preview to explicit YouTube playlist links, 100 flat entries and 75 seconds. Check the canonical playlist and member URLs, keep the production proxy, and bound thumbnail requests. Require manual selection and confirmation when more than ten accepted links would be added. Use the existing persistent queue and its 100-row capacity.


## Mission 007 research decisions

Retain Tauri, React and Rust. The first Studio candidate uses the existing ARM64 FFmpeg/FFprobe toolchain and a small typed timeline. Use integer rational timestamps, versioned portable project references, explicit file grants, independent autosave and immutable revisions for render jobs. Move download ownership above page routing before adding navigation.

Choose CPU H.264/AAC as the predictable baseline. Device-check explicit NV12 before offering hardware export. Prefer a scoped, seekable proxy to a second media stack and validate WebView2 behavior before adding multi-track playback. Reuse verified publish patterns, then add full decode, expected timeline metadata and an independent render receipt.

Keep scene/silence analysis local and Smart Clips explainable. Prototype lightweight speech processing separately. Direct publishing remains a future separate authorization broker. Evaluate AppContainer for a no-network local worker, and do not change the existing portable public HTTPS transport while prototyping. See [the Studio blueprint](docs/xen-studio/MASTER_ARCHITECTURE.md).


## Mission 008 implementation decisions

Use one app shell and keep both workspaces mounted. Download dispatch stays above navigation, with a separate native Studio lane and shared bounded shutdown accounting. Use native pickers for all new paths. Project files are inert, bounded, versioned JSON and retain only source basename, fingerprint and trim boundaries. Use an explicit Locate action on reopening if the asset is absent.

Index presentation timestamps in integer microseconds. Snap entry to actual video frame boundaries with an end-exclusive range. Use generated H.264/AAC preview behind a single-asset virtual protocol. Render CPU MP4 with the same local FFmpeg toolset. Gate publication on expected streams, video frames, resolution and duration, full decode and original identity. Keep no-replace publishing and stage recovery separate from download history. No new runtime dependencies were added.

## Mission 009 decisions

- Use one composition graph for preview and export. Round card durations and the frame-aligned selection to the nearest 30 fps frame for a project with images. Keep the original variable cadence for exports without cards.
- Store names, identities, trim, card settings and the built-in MP4 preset in schema 2. Require separate native-picker authorization per source after reopen.
- Journal the destination and stage identity after staging verification and before publication. On startup retain confirmed files and isolate incomplete stages for review. Retry stays user-controlled.
- Keep the voice, product identity and commercial tracks in [future-product](docs/future-product/). Any model download, cloning, account, rename, website deployment, payment integration or public distribution requires a separate decision.

The 30 fps composition uses a 90 kHz MP4 video timescale so each frame has exactly 3000 ticks, including compositions that end on a fractional second. Short-render progress can advance from FFmpeg frame counters or elapsed timestamp reports. Keep Save As reachable as a labeled control in the Studio action row.

## Mission 010 decisions

- Persist verified export intent before creating its staging directory. Keep old journals readable and reject unfamiliar stage contents. Retain one local recovery receipt with a human-readable disposition. No recovery path publishes an incomplete stage.
- Keep schema 2 unchanged. Flush a sibling temporary file and recheck the existing project's identity immediately before atomic replacement. Save As is exclusive creation. A forced kill during temporary writing may leave an identifiable .xen-save- file without displacing the committed project.
- Keep the Windows File menu registration and add a renderer path for Ctrl+Shift+S while Studio has focus. Actual WebView2 key tracing showed an empty physical code with a delivered logical key. Repeat and open Studio modal behavior use the existing busy and modal controls.
- Keep shutdown cancellation on the host, gate repeat close requests once shutdown is committed, and distinguish application exit from the PowerShell close helper's return. The application worker drain has an eight-second bound. QA observes the exit independently.

The Media Library research recommends a local metadata-only prototype with stable logical UUIDs, local SQLite search, read-only source grants, indexed display names, and a separate reviewed rename transaction. Optional analysis and cloud providers remain future decisions.

## Mission 011 decision

Choose **B, partially compatible for release**. The scoped AppContainer prototype can execute the bundled offline ARM64 media tools with zero capabilities and the existing job and handle containment. Keep the release worker runtime on the established path until crash-safe per-source grants, brokered staging and profile ownership have an extracted-build regression record. The downloader requires a separate network threat model. [Implementation and results](docs/xen-studio/WINDOWS_ARM64_WORKER_ISOLATION.md)

## Mission 012 decisions

Use copied, validated source snapshots and AppContainer package-SID ACLs scoped to a local broker tree. This avoids editing original file ACLs and makes grant revocation a deletion of operation-owned resources. Keep the opt-in debug-only and fail closed. Keep existing Studio export verification and its durable publication receipt authoritative. Keep local in-process jobs and persistent receipts for approved workloads. See [architecture decisions](docs/engineering/ARCHITECTURE_DECISIONS.md) and [master backlog](docs/engineering/MASTER_BACKLOG.md).
