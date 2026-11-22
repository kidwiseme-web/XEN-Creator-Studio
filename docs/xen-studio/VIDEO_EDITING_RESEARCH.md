# Video editing, project and preview design

Research · November 21, 2026

## Timing and projects

Use integer ticks with a documented rational project time base. Preserve source PTS and stream time bases. Edit intervals use inclusive start and exclusive end. For CFR, display frame indexes. For VFR, snap from actual timestamps and keep export fps independent. Include interleave, edit lists, nonzero start PTS and resampled audio in tests.

Proposed .xenproj v1 JSON fields include schemaVersion, projectId, revision, canvas, project time base and export fps, assets, tracks, clips, transforms, captions, mix and export settings. Use stable IDs and bounded lists and values. Asset entries carry relative paths where portable, optional absolute hints and fingerprints. Canonicalize against the project root and require new grants outside it. Show missing or mismatched assets and require explicit relink. Open ahead-of-version files read-only. Never auto-save over them.

Save and Save As use atomic replacement. Autosave is a bounded independent recovery copy by project ID and revision. A single-writer revision check detects external modification. Implement bounded undo/redo through semantic commands, preserving asset references. Coalesce repeated slider steps and invalidate redo on a new command.

## Timeline and preview

Start with a linear DOM clip list and precision inspector. Map the same commands to a virtualized multi-track timeline later. Canvas may draw waveform peaks and thumbnails. DOM controls support selection, split, reorder and timestamp entry. Cache peak windows by asset fingerprint. Prefer one preview clock and single-source playback initially. Generate H.264/AAC faststart proxies at 540p/720p with frequent keyframes when needed. Preserve crop, rotation and timing. Use a read-only route scoped to imported or generated IDs with bounded ranges. Test seeking, range reads, drift, frame stepping, revision changes and cancellation before considering multi-track real-time preview.

## Render and verify

Compile a typed timeline into FFmpeg graphs. Normalize timestamps, SAR, pixel formats, color and audio layout. Compose via trim/setpts, atrim/asetpts, concat, crop/scale/transpose, speed/atempo, bounded image/text placement and audio mix. Use generated controlled text files or caption sidecars. Validate codec, filter and stream enums. Start with CPU H.264/AAC. Test hardware capability by device/driver/preset before defaults. Queue a project snapshot, preflight disk and limits, use owned same-volume staging and cancel via the worker Job Object. Verify existence, usable streams, duration, codec, container, size and resolution, and fully decode the initial preset before no-overwrite publication. Preserve the source and reconcile interrupted publication by identity.

Use external timeline and composition formats only when interoperability warrants it. See [FFmpeg filters](https://ffmpeg.org/ffmpeg-filters.html), [OpenTimelineIO](https://github.com/AcademySoftwareFoundation/OpenTimelineIO) and [Tauri asset protocol scope](https://v2.tauri.app/reference/config/#assetprotocolconfig).