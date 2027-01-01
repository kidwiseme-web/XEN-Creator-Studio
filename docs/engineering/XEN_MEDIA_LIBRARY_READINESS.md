# XEN Media Library readiness

Mission 022 remains queued. The current Studio broker validates paths and file identity, grants read-only access per operation, creates bounded app-owned snapshots, and serves generated preview IDs. Project files keep clip identity and trim metadata. A catalog entry would need an explicit picker selection or an equivalent scoped grant before Studio can read its source.

## Foundation

| Area | First implementation and qualification |
| --- | --- |
| Catalog | Compare a file-backed prototype for small fixtures with a native SQLite database for transactional migrations and indexed paging. Keep the catalog on the local app volume. Evaluate rollback journaling and WAL against the ARM64 workload before selecting either. |
| Discovery | User chooses files or a root explicitly. Enumerate in bounded cancellable batches. Add or update catalog rows without changing original paths, contents or metadata. Treat reparse points, offline files and inaccessible folders explicitly. |
| Metadata and thumbnails | Use vetted isolated FFprobe and FFmpeg routes with scoped read-only grants, time and byte limits, and a disk-bounded thumbnail cache. Serve app-owned preview IDs. Test malformed inputs and cancellation before publication. |
| Search and organization | Use indexed normalized names and metadata, paged queries, and library-only display names, tags and collections. Evaluate SQLite FTS5 when the supported build and feature set are pinned. Keep AI descriptions and transcription opt-in and out of the foundation. |
| Identity and duplicates | Use scoped Windows file identity and size for candidates, then verify content hashes lazily where needed. Preserve originals, aliases and separate catalog records until the user chooses an organization action. |
| Studio integration | Route selected catalog items through the existing identity checks and operation-scoped grants. A missing or moved file must require verified relinking. Preserve saved project schemas and eight-clip limit. |
| Incremental scan and recovery | Persist batches and changed-file fingerprints. Restart incomplete scans without duplicate rows, report missing sources, and defer filesystem watchers until the scanner has repeatable semantics. |
| Resource limits | Exercise Surface Pro X cold and warm startup, 100/1,000/10,000-item inventory and search, cache caps, peak working set, CPU, disk growth, time to first results, foreground usability and mid-scan cancellation. Set measured acceptance thresholds before rollout. |
| Privacy and permissions | Keep local-first operation account-free. Do not enumerate outside the selected root, traverse reparse points implicitly, upload catalog data, or grant generic filesystem permissions. Qualify ACL and OneDrive cases with synthetic media. |

Primary storage references: [SQLite transaction modes](https://www.sqlite.org/wal.html) and [FTS5](https://www.sqlite.org/fts5.html). The owner’s personal collection remains outside test scope pending explicit authorization.

## Mission 021C

Mission 021C preserves the Media Library scope. Keep metadata, thumbnails and non-destructive indexing independent of device playback health. When a preview workflow is later authorized, track its audible acceptance under XEN-PLAY-001. Mission 022 implementation remains deferred.

## Mission 022 development

The continuity amendment authorizes the separate 0.1.20 development line. The preceding sections describe the readiness assessment before implementation. The catalog is local, uses bundled SQLite and stores metadata, authorized folder paths, and compressed thumbnails in the application data directory. SQLite transactions and an 80-result page protect consistency and bound results. Search covers names, display names, tags and collections. The current case-insensitive query relies on SQLite's built-in case handling. Bulk scale and Unicode search remain open.

A native folder picker approves a canonical local directory and records its Windows identity. Scans skip directory links and offline entries, preserve missing or previously indexed entries on incomplete scans, and never change source files. Studio handoff and preview recheck the source identity and reuse scoped read-only worker access. Preview proxies are disposable. Display name, tags, collection and favorite edits apply to the catalog. Exact copy lookup uses SHA-256 within a visible comparison budget. No background scanner runs automatically.

| Area | Bound or recovery decision | Outstanding coverage |
| --- | --- | --- |
| Indexing and background jobs | One scan, preview or compare operation at a time. Controlled cancellation, bounded traversal, 50,000 entries and assets, 24 levels, and a 120-second scan budget checked between filesystem operations. User can rescan. | Measure 100, 1,000 and 10,000 assets, cancellation and restart on Surface. A blocked filesystem call is outside the cooperative timer. |
| Database and recovery | Local SQLite transactions, short busy timeout, paged results, and upsert by folder and path. Preserve prior entries if a scan is incomplete. | Qualify crash and corruption handling at scale. Evaluate chunking and indexed Unicode search. |
| Thumbnails and resource use | On demand through the isolated worker. Each JPEG is bounded to 32 KiB and the cache to 1,024 pictures. Preview uses the existing bounded proxy. | Measure cache churn, disk, memory, CPU and long-running foreground responsiveness. |
| Preview | While visible and playing, a stalled clock triggers pause and an explicit Play retry after roughly 4.5 seconds. No external restart or automatic mute. | Exercise true audible playback on a working endpoint and the inherited playback criteria. |
| Workers, downloads and export | Retain existing process deadlines, process-tree ownership, validated staged output and recovery. | Keep prior independent hard-kill, power-loss and production qualification requirements. |
| Startup and shutdown | Initialize on demand and use existing task lifecycle. Signal active library work on shutdown and retire preview assets. | Measure cold/warm startup, blocked native I/O and shutdown during work. |
| Future integrations | Keep providers, automated watchers, transcription and AI deferred to roadmap decisions. Require a justified timeout and bounded retry before enabling background work. | Preserve [the existing roadmap](../future-product/XEN_MEDIA_LIBRARY_ARCHITECTURE.md). |

The alternate audio endpoint remains unavailable. The independent [playback investigation](XEN_PLAYBACK_INVESTIGATION.md) carries the native render-clock and full-buffer evidence, exact root-cause unknowns, and outstanding acceptance criteria. Preserve the existing same-account test allowance and independent standard-account gate.

### Synthetic ARM64 measurements

The native AppContainer run indexed 100, 1,000 and 10,000 generated entries in 43 ms, 324 ms and 4,065 ms respectively. A page and single match query together took less than 1 ms, 1 ms and 8 ms. Timings include the SQLite transaction, filesystem enumeration and identity reads. Fixture creation, application startup, UI rendering and thumbnail extraction are outside the scan timings. The same run verified isolated metadata inspection, an app-owned preview proxy, a JPEG within 32 KiB and preservation of the media file identity. These are preliminary single-machine measurements. Keep sustained CPU, working set, interactive scan cancellation and broader filesystem validation open.
