# Mission 026 Guardian and Motion Engine architecture

## Guardian coverage and priority

Guardian starts at the existing worker process boundary. The initial implementation makes the recorded outcomes available under Settings → Worker diagnostics. The same process owner, Job Object, isolation, cleanup, cancellation and error paths remain authoritative. [Windows Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)

| Domain | Existing control and evidence | Coverage decision |
| --- | --- | --- |
| App lifecycle | Tauri close handling, bounded active-worker wait, startup journal reconciliation | Near-term evaluate startup phase receipts. External lifetime supervisor deferred pending a proven deadlock or crash detection need. |
| Process lifecycle | Job Object at launch, restricted handles, cancellation, process status, AppContainer | Immediate typed terminal observations. Existing lifetime controls own intervention. |
| Resources | Worker staging bounds, time limits, process concurrency, render limits | Near-term collect per-job storage pressure where actionable. Hardware sensor polling deferred. |
| Downloads | Public HTTPS proxy, request timeouts, cancellation, paused recovery and publish validation | Observe the child outcome now. Transfer-rate watchdog deferred until legitimate slow sources and suspension are characterized. |
| Playback | Owned preview URLs and WebView2 media error states, prior Surface endpoint investigation | XEN-PLAY-001 remains open. Compare media clock and audio endpoint externally. Restart loops rejected. |
| Recognition | PCM length check, bounded windows, result-count validation, cancellation and startup cleanup | Observe worker outcome. Review warnings and selection of an appropriate speech stem remain semantic concerns. |
| Captions | Checked cue ranges, stale timing basis, validation before publish | Preserve manual decisions and report invalidity separately from styling and deliberate placement. |
| Audio | File identities, sample alignment, bounded waveforms, track levels, mix and output decode | Keep original, narration, music and effects distinct. A silence/clipping detector would need a defined source and use case. |
| Render/export | Isolated FFmpeg, frame progress, independent probe and decode, verify-before-publish, journal | Observe subprocess outcomes. No automatic retries for publishing or ambiguous output. |
| Project/data | Native user selection, SQLite transactions, atomic commits, recovery journals and retained sources | Preserve owned recovery validation. No destructive cleanup of user data. |
| Security/network | Restricted tool arguments, scoped AppContainer files, bound HTTPS proxy, denied unexpected traffic | Existing enforcement remains authoritative. No raw stderr, URLs, paths, transcripts or arguments enter Guardian. |
| Release/supply chain | Pinned tool hashes, frozen manifests, exact replay and unsigned candidate gate | Verify manifests and external gates. A release cannot be inferred from a successful subprocess. |
| Future AI | Optional local model packs and scoped native operations | Apply typed budgets and egress rules to any authorized provider. Keep AI optional. |
| Future MCP | No XEN service or arbitrary shell route | Design project-scoped typed operations, authenticated ownership and bounded jobs. No deployment in Mission 026. |
| Future administration | Prior identity and administration design | Preserve the authority model. Account and deployment operations require separate authorization. |

## Observation, failure classification and recovery

Each attempted shared worker operation may emit one terminal event. The fields are a process-local completion sequence, Unix milliseconds for display or correlation, monotonic elapsed milliseconds, a closed component identifier and a closed outcome identifier. The snapshot includes application version and a contention-drop count. Component mapping allows only known executable basenames. Unknown workers use a fixed fallback. Event sequence is per application session, rather than a project or user identity.

| Observation | Classification | Existing response |
| --- | --- | --- |
| Setup failed | Failed, setup or dependency availability | Return existing setup error. No retry. |
| Completed | Worker completed | Higher-level output, publish, recognition and integrity checks still decide success. |
| Canceled | Expected user or shutdown action | Preserve current cancellation and staging cleanup. |
| Timed out | Existing elapsed deadline exceeded | Existing Job Object cleanup. Cause remains unknown pending diagnosis. |
| Status unavailable | Failed, process status unavailable | Preserve the prior status-check error and cleanup. |
| Output failed | Failed, output reader | Preserve reader error and existing cleanup. |
| Exit failed | Failed, executable or output contract | Existing failure and redacted UI handling. |
| Interrupted | Unknown terminal handling | No restart or deduced root cause. |

The ring is 32 fixed slots. Worker completion and reads use try-lock, so diagnostic contention cannot delay owner cleanup. The oldest record is overwritten on capacity. Contention drops are counted separately. No periodic sampling, dedicated process, persistent files, startup side effect, external collector or auto-retry was introduced. A refresh gesture retrieves one bounded snapshot. The diagnostics interface reports current-session outcomes only. It does not label the whole application healthy or use quiet media as evidence of a stall. Rollback is reverting the observation hook, command and panel on the development branch or using the preserved 0.1.28 artifact. Project formats and settings are unchanged by Guardian.

### Necessity and gaps

The proven gap is that different worker failures reached their initiating UI but had no bounded common record for later inspection. One terminal record closes that gap with a fixed space budget and one attempted lock per operation. Closely spaced completions can drop under contention. The renderer-facing message distinguishes temporarily unavailable diagnostics. An external service, idle polling, retry controller and persistent audit log add complexity without a verified recovery need at this stage. Elevate future recovery logic only with controlled fault injection, a defined cause, a safe idempotent policy and a verification oracle.

Local privacy covers the collection path. Snapshot export, persistent diagnostics, central correlation and role-based event access remain future work. Keep them behind explicit selection if added. Existing Windows Job Object, AppContainer and tool allow-list decisions remain the security boundary. [Security register](SECURITY_REGISTER.md)

## Motion Engine and production timing

Proposed production architecture starts with a typed bounded original scene list, asset identities, deterministic frame evaluation and the existing edit clock. A production render should pass only typed operations and checked media to the existing XEN worker. Existing Studio project, Media Library, audio, captions, decoder verification and publish semantics stay authoritative. The separate experiment drives three original procedural compositions from an integer frame index. The same clock schedules captions and synthesized cues. The experiment is outside the production application and the release resource list. It does not establish compatibility across machines, browser versions, fonts or GPU drivers.

Mission 025B recovered a known marker in four synthetic mixes by selecting narration, while export kept the complete mix. Select speech stems when that is the source of the desired captions. Full-mix analysis remains an explicit choice. Preserve optional caption provenance and existing manual corrections. Keep ducking per relevant bus and verify final channel output independently.

Cross-dissolve and automatic audio crossfade require one duration contract for normalized 30 fps frame indexes and corresponding 48 kHz sample ranges. FFmpeg's documented `xfade` requires matching constant frame rates, pixel formats, resolutions and timebases. `acrossfade` schedules fade length and overlap for audio. A real overlapping transition shortens the timeline by its overlap. Future proof must cover unequal inputs, silent sides, inadequate overlap, narration and caption behavior, previously saved fade/dip projects, published duration, cancellation and rollback. No new transition types were added to production in this increment. [FFmpeg video crossfade](https://ffmpeg.org/ffmpeg-filters.html#xfade) · [FFmpeg audio crossfade](https://ffmpeg.org/ffmpeg-filters.html#acrossfade)

## Future authenticated jobs

An eventual automation surface can expose capability discovery and typed preview, render, progress, cancel, verification and artifact handles. Keep independent scopes for metadata reads, project changes, job submission, cancellation and export. Grant access by project and job owner. Refuse arbitrary arguments, paths, shells and URLs. Bound concurrent work, queue storage and result retrieval. Remote HTTP transport requires its own authorization and deployment review. Separate a future local Codex prototype from a remotely reachable ChatGPT endpoint. A job API does not grant access to user media outside a native or explicitly delegated source grant. [MCP authorization](https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization) · [OpenAI MCP authentication](https://developers.openai.com/plugins/build/auth)
