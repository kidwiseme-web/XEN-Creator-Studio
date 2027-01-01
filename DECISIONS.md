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

## Mission 013

- Journal schema 2 binds a staging directory's Windows file identity before any permissions are granted. A missing identity or a changed directory keeps the journal pending. An existing unbound schema 1 directory requires review.
- The broker validates final file and directory paths through open handles. Cleanup uses ordinary directory handles and deletes a junction entry without following its target.
- Disposable worker copies skip synchronous flushing. Host transfer and durable journal/publication retain their existing completion rules. Keep workers ephemeral and their grants operation-scoped.
- Use fresh test app data and WebView2 storage under the current Windows account. Keep the clean-account gate open and the development broker opt-in.

The follow-up revision routes Ctrl+S and Ctrl+Shift+S through a shared Studio WebView handler. The native menu and visible controls continue to use the existing Studio commands.

## Mission 014

- Keep the existing native menu. Route Ctrl+E through the Studio WebView only when a text field, modal and text composition do not own the key. The existing export routine still enforces readiness and an in-flight guard.
- Keep Save and Save As focused while busy. A persistent live region carries status and the visible notice supplies the visual equivalent. Preserve error and recovery messages.
- Apply a merged DACL directly to reparse-checked owned staging handles. Preserve separate work, tool, input and scratch permissions, keep the scratch integrity label, and retain per-task validated copies. Reusing an executable with persistent AppContainer access would widen its lifetime and needs a separate identity/cache design.
- Evaluate local development, private beta and public commercial promotion independently. Keep releases tied to one exact archived executable.


## Mission 015 Studio completion and cancellation

Publish each successful Save as a newly added child of a mounted, polite live region. Keep the visible confirmation and persistent project Save state. Keep operation progress in its existing status region. In the archived baseline, one trusted click, one native Save request and one DOM completion update produced two Narrator entries. The additions-only trial yielded one entry on the same archived executable. This localizes the observed duplication to the accessibility delivery path. The trial did not identify which WebView2 or Narrator event produced the extra entry.

Studio export reports a tagged result after the native operation returns. A cancellation request carries the Studio operation ID. Only progress and acknowledgements for the active operation may update the pending UI. Preserve a distinct Studio cancellation signal through snapshot preparation, tool execution and output transfer. Cleanup failures remain actionable errors with recovery evidence. The no-clobber publication boundary and the Download cancellation state retain their existing behavior.

See the [QA report](docs/QA_REPORT.md) for native and archived-executable evidence and the [release assessment](docs/RELEASE_READINESS.md) for the promotion decision.


## Mission 016 Download ownership and Studio announcements

Persist Download intent before creating the same-volume staging directory. The native host generates a fresh random directory name for each attempt and records the selected parent identity and reservation time. It creates the directory exclusively and binds the actual directory identity before launching the worker. Recovery resolves only the recorded directory. An unbound reservation can be reclaimed only when the exact path in the same verified parent is new and empty. Bound staging requires matching Windows identity. An unexpected path, reparse point, or failed quarantine is left in place with an explicit warning. Legacy records without a staged-directory identity can recover a verified final file by exact identity and leave older staging for review.

The completed file is flushed before saving its verified identity receipt. Final publication uses a no-overwrite Windows move. The retained receipt permits restart to recover an already-published result even after the owned empty stage has been removed. A durable settings update commits both the queue change and history once. Recovery pauses interrupted jobs. A remaining recovery record prevents a retry from overwriting it.

Give Studio completion notices a unique child in a persistent, polite additions region. Keep progress in its own status, and keep one visible notice. The archived replay produced a single cancelled native result and one atomic status text replacement. Narrator repeated the phrase when Save regained focus. The underlying platform notification was not separately instrumented. The same additions mechanism serves Save and cancellation.


## Mission 017 Windows metadata and accessibility evidence

Use bounded repetition of the same atomic metadata replace when Windows reports access denied, sharing violation, or lock violation. Retain the prepared temporary file for the attempt and return the failed operation and OS error if the lock persists. The settings and worker ownership records retain their original data and publication rules. Media publication continues to use the existing no-overwrite path. Studio worker preparation reports the failing phase while keeping its existing check, cancellation, identity and grant behavior.

An open destination independently produced error 5 for the exact settings replacement API in both storage locations. This establishes a mechanism. It does not identify the historical process or the checkpoint responsible for either Mission 016 denial.

Record the owner report as human-observed general Narrator operation. Keep direct operation-specific speech separate from application state, focus and Recap evidence. A missing Recap entry alone does not establish a confirmed defect or block an otherwise qualified local build. [QA and qualification](docs/QA_REPORT.md)


## Mission 018 creator workflow and future voice

Improve the current import-to-export path within the existing React and CSS architecture. Keep the source and project control model, destructive-change confirmation, verified publication, and native file grants. Use explicit focus destinations for the editing sections and keep accessible live-region identities and their cancellation semantics.

The initial voice deployment candidate is a vetted Kokoro stock-voice bundle behind a native Windows ARM64 sherpa-onnx worker. Treat runtime, weights, conversion, and voice assets as separately licensed dependencies. Prototype only after a scoped milestone authorizes it. Keep optional cloud consent and creator voice generation separate from Narrator. [Creator audit](docs/engineering/UX_PRODUCT_AUDIT.md) · [Voice research](docs/engineering/XEN_VOICE_TECHNOLOGY_RESEARCH.md)


## Mission 019 sequence format and worker boundary

Read schema 1 and 2 projects into a single-clip session with their original trim and existing intro/outro settings. Continue writing schema 2 for a single clip. Write schema 3 for an ordered sequence with stable clip IDs, typed frame boundaries, source identities and duration metadata. A project stores no source path and grants no permission on open. Each native picker selection is verified. Two rows may reference one authorized source and retain separate trims.

Batch inspection uses the existing opt-in AppContainer broker and commits the sequence only after the whole selection passes. Only the selected clip's generated preview ID is served. Require the isolated worker for batch import and relink of a multi-clip project. Keep verified single-clip export available. A future sequence export needs an operation-owned grant set for all inputs, normalized video and audio clocks with silence for clips without audio, exact ordered output validation, cancellation and existing verified publication. [QA evidence](docs/QA_REPORT.md)


## Mission 020 ordered export and desktop identity

Normalize ordered clips onto the first clip's even output canvas using aspect-preserving fit and padding. Every clip uses frame-aligned trims and a common 30 fps clock. When any clip contains audio, PCM is normalized to stereo at 48 kHz with an exact sample length per segment and deliberate silence for clips without sound. Intro and outro honor existing image layout modes and duration. Duplicate references reuse an input snapshot and keep separate trims.

Require the existing development AppContainer broker. Stage only attached, verified sources. Recheck file identities, verify the MP4 and full decode, then sync and write the existing verified receipt before a no-replace move. Keep schema 1 and 2 loading, schema 2 single-clip saves, and the existing single-clip encoder path. Keep account design, signed distribution and installation outside the qualified portable runtime.

Use XEN Creator Studio as the visible name. Keep `local.xen.media-downloader` as application identity. Auto follows WebView2's system color preference. Light and Dark override the content only. Preserve the native menu, dialogs and accessible Windows visual settings. [Brand assets](docs/engineering/XEN_BRAND_ASSETS.md)

## Mission 021 Windows distribution and recovery

Keep the production application identifier and require AppContainer in installed builds. Test NSIS and Tauri updater operations under a distinct pilot identifier, independent install directory and ephemeral local update-signing key. Use the official updater for signature verification and installation and bound the local transport. Preserve portable rollback and require explicit owner approval before production promotion.

## Mission 021B

Version 0.1.19 enables the Windows process security capabilities and child-process restriction by the AppContainer feature in the optimized release profile. Preserve original production identity, the established media and rollback boundaries, and a disabled production update service. Isolate qualification through the Windows known-folder environment of the QA child processes.

## Mission 021C

Use the approved exact 0.1.19 installer with an explicit per-user destination. NSIS had remembered the disposable qualification path. Preserve the frozen executables, close idle XEN normally, and split durable backup verification from volatile WebView2 shutdown activity. The reproducible audio render stall requires endpoint evidence before proposing system or app changes.

## Mission 022C

Keep metadata, thumbnail generation and preview separate, preserve AppContainer and verified owned-proxy playback, and maintain collection memberships in versioned SQLite. Bind Unicode search text, honor canonical-equivalent filenames as search values, and retain exact native path authorization separately. Older releases must restore a compatible catalog backup before writing. [Engineering decisions](docs/engineering/XEN_MISSION_022C_ARCHITECTURE.md)

## Mission 022D

Retain frozen 0.1.23 and installed 0.1.19. Keep ordinary endpoint, QA loopback and Windows Security attribution evidence separate. Treat independent installer replay as a release gate in a separate Windows ARM64 standard-user session. [Decision and evidence](docs/engineering/XEN_MISSION_022D_REPORT.md)

## Mission 023

Preserve schema 1–3 read compatibility, use schema 4 for larger projects, keep source grants and prepare source proxies on demand. Retain the single isolated sequence exporter after measured qualification. Keep Mission 024 outside the implementation scope. [Architecture and decisions](docs/engineering/XEN_MISSION_023_ARCHITECTURE.md)

## Mission 024

Audio uses schema 5 with fixed initial tracks and integer 48 kHz timing. Retain independent audio identity, shared catalog registration, bounded preview/waveform jobs and verified mixed publication. Keep speech acquisition, model rights, human audio qualification and future automation separate. [Architecture](docs/engineering/XEN_MISSION_024_ARCHITECTURE.md)

## Mission 024B

Use exact publisher hashes and a data-only model allowlist for development acquisition. Keep Sherpa-ONNX 1.13.8 as a comparison lane because 2.0 moved phonemization outside inference. Qualify the maintained runtime path on actual names and numeric phrases before choosing a production default. Keep inference isolated and model distribution separate. [Evidence](docs/engineering/XEN_MISSION_024B_REPORT.md)

## Mission 025 composition decisions

- **D-025-01** Persist finishing settings in project schema 6 only when used. Anchor captions to clip identities and trims so edits make caption revalidation visible.
- **D-025-02** Render preview and final output from typed finishing options through the existing isolated compositor. Use a generated ASS document for text, approved staged image bytes for logos, and frame-indexed dip and fade without shortening the audio timeline.
- **D-025-03** Use an optional pinned English Whisper tiny.en int8 pack and native Sherpa-ONNX for the bounded first local recognition lane. Keep the pack, owner reference collection and transcripts outside installable artifacts.

## Mission 025B engineering decisions

- **D-025B-01** Keep the hash-pinned local Sherpa-ONNX runtime and use bounded overlapping PCM windows. Source and project clocks are restored using exact integer sample offsets.
- **D-025B-02** Transcribe a native audio-only graph derived from Studio's production renderer. Preserve existing cues when adding generated captions. Carry the optional project audio fingerprint with responses and accepted caption tracks.
- **D-025B-03** Keep owner reference material, machine transcripts and unconfirmed timing in the private development lane. Preserve all release and deployment gates. [Architecture](docs/engineering/XEN_MISSION_025B_ARCHITECTURE.md)

## Mission 026 engineering decisions

- **D-026-01** Begin with observation only at the shared worker boundary. Preserve Windows Job Object and AppContainer ownership, timeout, cancellation and existing recovery.
- **D-026-02** Keep diagnostics typed, local, bounded and manual-refresh. Use no idle poller and never collect freeform subprocess output in Guardian.
- **D-026-03** Preserve the existing project and editor clock. Validate original Motion concepts and normalized crossfades in disposable fixtures before any production integration. [Architecture](docs/engineering/XEN_MISSION_026_ARCHITECTURE.md)

## Mission 026B project management

Studio remains the composition authority. The local catalog assigns stable IDs to verified paths. Checkpoint restores and duplicates publish separately. The closed portable format uses app-owned staging and exact source hashes. Guardian observes typed terminal events in its existing bounded ring. [Architecture](docs/engineering/XEN_MISSION_026B_ARCHITECTURE.md)

## Mission 026C production decisions

Extend the current portable container with typed dependency maps and import-owned source receipts. Keep separate custom template settings from private production content. Register verified output families in the existing artifact catalog with exact identities. Keep the capability table descriptive and the asset registry offline for reserved local references. [Architecture](docs/engineering/XEN_MISSION_026C_ARCHITECTURE.md)

## Mission 027 dedicated infrastructure decision

Use the fixed development targets in the [registry](docs/engineering/INFRASTRUCTURE_REGISTRY.md). Preserve original Git history locally and publish only a verified source-only root into the verified private repository. Require a zero-cost Supabase project quote and a project-scoped connection before DDL. Preserve separate engineering transport, application identity and database policy verification.

Use Supabase's migration runner for the exact XEN development project, keeping DDL and history in one transaction. Mission 027B's raw dashboard SQL is limited to inspection. [Qualification and recovery](docs/engineering/XEN_MISSION_027B_CHECKPOINT.md)
