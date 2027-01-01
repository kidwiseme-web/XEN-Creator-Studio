# XEN creator experience next phase

Scope the next phase around a creator preparing a clip without leaving XEN. Establish a repeatable starting point using a disposable project. Measure completion and time for importing, making a simple edit, saving, reopening, and exporting. Record the keyboard path, naming, focus, progress and error recovery alongside the measurements. Finish release qualification under the [local gate](RELEASE_BLOCKERS.md) before broadening Studio or library behavior.

## 1. Professional desktop workflow

- Establish typography, spacing, alignment, accessible contrast and predictable focus across Download and Studio. Use a consistent command hierarchy for import, editing, Save and export, with clear navigation at narrow widths and high scaling.
- Make empty workspaces actionable. Give active work meaningful phases, an accessible status, Cancel when available, and a recovery action on failure. Keep playback and editing efficient with keyboard access and predictable dialog focus.
- Accept the first slice when the existing Download and Studio workflows pass unchanged, a keyboard operator completes the core journey, and larger text or a narrow window leaves each primary action reachable. Review with the owner before carrying the pattern to secondary tools.

## 2. Studio editing

- Version the project model before adding a multi-clip timeline. Start with clip arrangement, split and trim with deterministic edit boundaries, undo and reopen. Keep the original asset references read-only and preserve existing single-clip projects.
- Add audio controls, then text overlays and captions. Verify timeline timing, audio/video sync, accessible editing controls and export on mixed assets before adding export presets or reusable templates.
- Evaluate Smart Clips after the underlying trim and export workflows are reliable. Verify that suggestions can be inspected and changed before applying them.

## 3. XEN Media Library

- Start with explicit bulk import from local folders, cancellable metadata extraction, generated thumbnails, searchable descriptive display names, and filters. Test the owner's Grok media collection using approved sample files. Preserve original names and bytes. Store names, tags and duplicate candidates as library metadata.
- Use SQLite if measured workload and durability needs justify local indexing. Test interruption, migration, rollback, unavailable folders and rediscovery. Keep thumbnail generation and indexing bounded, and leave unavailable media visible for relinking.
- Verify duplicate detection without automatic file removal. Add drag-and-drop into Studio with equivalent keyboard insertion and durable asset references. Test cache deletion separately from media management.

## 4. Optional intelligence

- Start with local transcription and local media understanding. Check language coverage, caption timing, semantic search result quality and resource usage. Let creators inspect and edit output.
- Evaluate optional cloud AI, XEN Voice, and creator automation after the local baseline is usable. Make cloud transfer opt-in, show which content would be sent, and give creators control over cost, cancellation and review. Creator publishing follows verified local export and explicit owner review.

## Continuity

The [future roadmap](FUTURE_ROADMAP.md) retains security, accessibility, backup and recovery, Windows x64, authenticated updates, licensing, payments, website, customer validation, marketing and launch. Track external readiness separately from the owner's local release. Use the [UX audit](UX_PRODUCT_AUDIT.md), [execution plan](PRODUCT_EXECUTION_PLAN.md), and [master backlog](MASTER_BACKLOG.md) to define the first implementation slice. Mission 017 delivers this handoff as documentation.


## Mission 018 delivered

The first slice reduced the empty Studio chrome, raised the transport, created reachable edit links, and clarified linking and export states. The precise workflow measurements and limits are in the [desktop audit](UX_PRODUCT_AUDIT.md). Preserve this single-clip flow when designing future timeline changes.

The future Media Library retains bulk local import, incremental scanning and recoverable background processing. Keep thumbnails, metadata, duration and format filters, search, collections, tags, display names, optional visual descriptions and transcription, duplicate detection, relinking, and keyboard-equivalent drag-and-drop. Personal Grok assets require a separate approved sample. Store library changes as metadata and preserve the original files. [Future roadmap](FUTURE_ROADMAP.md) · [Voice provider research](XEN_VOICE_TECHNOLOGY_RESEARCH.md)


## Mission 019 handoff

The foundation supports selection, per-clip trim, move, removal and relink with a bound on clip count. The sequence preview can play one selected clip. Preserve source-read protection, legacy project fields and one stable row identity per edit. Schedule ordered export before transitions, multiple audio tracks, voice placement, captions or text overlays. Keep timeline splitting, presets, templates, Smart Clips, and the complete searchable Media Library and Grok approval scope in the existing roadmap. [Sequence decisions](../../DECISIONS.md) · [Voice benchmark](XEN_VOICE_ARM64_BENCHMARK.md)
