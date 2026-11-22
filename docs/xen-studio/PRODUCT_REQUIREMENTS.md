# Product requirements

Research · November 21, 2026

XEN serves users creating clips from media they own or may use. The core loop is Download or Import → Inspect → Edit → Preview → Export → Verify. Download remains the first-run action. Studio imports chosen local files or completed downloads by identity. AI Tools and Publish appear when they have useful shipping capabilities.

| Outcome | Stage | Acceptance |
| --- | --- | --- |
| Download and organize | Baseline | Queues, playlists, clipboard, retry, destination and history survive workspace switches and restart according to their existing semantics. |
| Inspect and manually clip | First Studio slice | Read-only import, media facts, playable preview, typed start/end and verified export. The workflow works offline and by keyboard. |
| Reopen and recover | First Studio slice | Save, Save As, atomic commit, autosave recovery and relink. A missing source never silently substitutes another file. |
| Edit a sequence | Next slice | Split, reorder, remove, merge, per-clip volume and undo/redo. Audio and video remain aligned. |
| Compose and convert | Later | Aspect ratio, resize, crop, rotate, speed, music, narration, image cards, titles, captions, intros/outros, short-form presets and batch export. Each output obeys its selected preset. |
| Find highlights | Optional | Review timestamped suggestions, adjust, reject, add to timeline or export approved clips. Manual editing remains available. |
| Prepare and publish | After export | Produce media, metadata and captions. Open official upload workflows. Direct publishing requires separate review and approval per transfer. |

Plan recoverable states for missing assets, invalid input, cancel, failed verification and insufficient disk. Show progress with an accessible name, meaningful stage and actionable errors. Measure resource use on the 8 GiB class target. See [accessibility](ACCESSIBILITY_REQUIREMENTS.md).