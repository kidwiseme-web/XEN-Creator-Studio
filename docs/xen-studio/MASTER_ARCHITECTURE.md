# XEN Studio architecture

Research snapshot · November 21, 2026 · Windows ARM64 · Downloader 0.1.4

Keep one Tauri application and use the bundled ARM64 FFmpeg and FFprobe as the first Studio rendering engine. Add typed project and export boundaries in Rust. Keep editing useful offline with AI disabled. Start with import, preview, keyboard trim, project save/reopen and verified MP4 export. See [requirements](PRODUCT_REQUIREMENTS.md), [editing research](VIDEO_EDITING_RESEARCH.md) and [implementation gates](IMPLEMENTATION_ROADMAP.md).

| Existing code | Reuse | Boundary or change |
| --- | --- | --- |
| [Native IPC and state](../../src-tauri/src/main.rs#L182) | Local settings, folder picker, user-facing errors, single-instance policy | Projects have an independent schema and lifecycle. Explicit import grants and asset IDs replace frontend paths. |
| [React workspace](../../src/main.tsx#L81) and [queue model](../../src/queue.ts) | Intake, manager, history, dark style, queued downloads | Dispatch lives inside App. Move its controller or provider above navigation. Unmounting Download must never stop, restart or duplicate a job. |
| [Download engine](../../src-tauri/src/engine.rs#L465) | Typed progress, operation IDs, bounded parsing, staging and no-overwrite publish | Build a separate render command builder and validation policy. Download duration and source streams do not describe timeline exports. |
| [Process runner](../../src-tauri/src/process.rs#L59), [Win32 lifecycle](../../src-tauri/src/process_windows.rs#L105) and [proxy](../../src-tauri/src/network.rs#L132) | Structured argv, reduced environment, Job Object, public HTTPS checks | Studio workers require zero network. Add OS enforcement through a separately tested worker policy. |
| [Queue persistence](../../src-tauri/src/queue_store.rs#L132) | Atomic replace and verified-publication receipt | Studio uses versioned project JSON, independent autosave and a render receipt scoped to the chosen destination and project revision. |

Historical decisions about accepting HTTP and session-only queues were superseded. Production accepts public HTTPS and finds required tools beside the executable. The missing-tools message also names the development project, but that fallback is debug-only. README says MP4 requires compatible streams. The implementation and Mission 006 permit FFprobe-verified VP9 MP4, so Windows player compatibility must be stated separately. The engine verifies packet readability. Full decode was additional QA coverage for selected fixtures. Production has no Studio project, in-app media playback, AI or publishing service.

```mermaid
flowchart LR
  UI[React workspaces] --> IPC[Typed Tauri commands]
  IPC --> D[Existing download controller]
  IPC --> P[Project and asset grants]
  P --> C[Scoped local preview cache]
  P --> R[Serial render scheduler]
  R --> W[Local FFmpeg and FFprobe]
  W --> V[Verify then publish]
  P -. explicit request .-> A[Optional analysis worker]
  V -. explicit user approval .-> U[Future publish broker]
```

React owns selection, focus and presentation. Rust owns file grants, project commits, IPC validation and job transitions. Preserve the serial download lane. Initially allow one expensive local worker, yield analysis for playback, and coordinate heavy download postprocessing. Render an immutable project revision. Protect originals, bound resource use, and keep any upload behind explicit authorizations. See [security](SECURITY_THREAT_MODEL.md) and [privacy](PRIVACY_AND_LEGAL_REQUIREMENTS.md).

## Mission 008 implementation

Studio is integrated into the existing native application. A v1 .xenproj stores a source basename, Windows file identity and a selected range in integer microseconds. It never carries an executable command or an automatically followed media path. Reattachment after a restart is explicit. Save and Save As write atomically, with overwrite protection for a new path and an identity check for normal Save.

FFprobe indexes decoded presentation timestamps. Studio aligns to the nearest real boundary, presents the applied interval, and renders exact start-inclusive/end-exclusive frames by re-encoding. An internal WebView2 protocol accepts one active opaque preview ID and serves only a generated temporary H.264/AAC MP4. The Rust worker keeps the source read-only, invokes pinned tools without a shell, and stages output beside the requested destination. It verifies H.264, source-shaped dimensions, exact video packet count, optional AAC, duration and full decode before a no-overwrite rename.

The first slice is single-clip and CPU-first. Hardware encoding remains device-specific research. Multi-track editing, autosave and AI are outside this release. See [navigation](NAVIGATION_AND_WORKSPACES.md) and [current QA](../QA_REPORT.md).

## Mission 009 composition

A schema 2 project keeps a frame-aligned video trim, up to two independently timed stills, display modes and a fixed export preset. Schema 1 defaults absent cards and the export preset. A saved path grants no media access. A local read-only grant binds each native picker selection to its file identity. A normalized private cache serves preview data only to active asset IDs.

Composition uses bounded still frames, a 30 fps video-only encoder clock and an AAC sample clock when the video has sound. Image cards use silence where needed. Fit letterboxes, Fill crops and Center uses the card's original scale centered against the output canvas. Preview and export share the graph and timeline with different resolution and quality settings. Export validates stream layout, duration, frame/packet count, complete decoding and source identity before the verified-stage receipt and no-replace move.
