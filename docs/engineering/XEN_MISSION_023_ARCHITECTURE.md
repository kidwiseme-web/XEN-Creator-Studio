# Mission 023 Studio architecture

Reviewed November 25, 2026. Mission 023 builds on the installed 0.1.19 and the frozen 0.1.23 Media Library baseline. The native Studio worker and Download network boundary remain in use.

## Research and decision

| Reference | Evaluated pattern | XEN decision |
| --- | --- | --- |
| [Shotcut manual](https://www.shotcut.org/stockmedia/Shotcut%20User%20Guide.pdf) | Ripple edits, splitting at the playhead, visible rulers, explicit proxy and preview controls. | One magnetic sequence with contiguous intervals and source-preserving edits. |
| [MLT playlist](https://mltframework.org/doxygen/classMlt_1_1Playlist.html) | A cut refers to a producer with an in/out range. Playback and multitrack compositing are separate concerns. | Keep the existing Rust source identity and clip instance model. A full MLT runtime would replace already-verified worker and playback boundaries. |
| [Kdenlive proxy workflow](https://docs.kdenlive.org/en/user_interface/menu/media_menu.html) | A project source has a proxy and may have multiple timeline instances. | Reuse owned source proxies across timeline instances and keep their generation separate from Library indexing. |
| [OpenShot Timeline API](https://www.openshot.org/static/files/libopenshot/classopenshot_1_1Timeline.html) | Timeline frames are assembled from clip instances with position and trimmed range. A command/diff interface can mirror project changes. | Keep a single bounded native edit journal in memory. A new C++ engine would require separate ARM64 builds, license review and worker isolation qualification. |
| [OpenTimelineIO time ranges](https://opentimelineio.readthedocs.io/en/v0.18.1/tutorials/time-ranges.html) | Media availability and clip range are distinct from the range in the parent timeline. | Preserve source-frame bounds in integer microseconds and derive cumulative timeline offsets. OTIO interchange remains future scope. |
| [FFmpeg filters](https://www.ffmpeg.org/ffmpeg-filters.html) and [FFprobe](https://ffmpeg.org/ffprobe.html) | Normalize segment timestamps before concatenation and independently count decoded frames. | Retain the pinned tools, structured arguments and AppContainer. Make exporter changes contingent on actual bounds. |

No new runtime dependency was introduced. XEN continues using the separately reviewed FFmpeg and browser distribution and notices.

## Project and timing

A project is one ordered track. Each clip has a UUID, read-only source identity, display filename, measured duration and exclusive source out-point. Duplicate and split always create a new UUID and keep the authorized original identity. Splitting snaps both adjacent points to the same measured source-frame boundary. Video stream timestamps are converted with integer arithmetic from the source time base, retaining individual boundaries for variable frame rates. Reorder and remove ripple subsequent clips. The timeline uses source duration for preview and pixel geometry. The exporter normalizes to 30 fps and uses 48 kHz stereo when any selected clip contains audio. Per-segment normalization can round source intervals, especially around variable-frame-rate or very short edits. The first clip defines even output dimensions. Intro and outro cards retain their existing controls and export behavior, and clip-sequence transport covers video clips.

The earlier application permits eight items in Rust validation, import and Library handoff. The frontend received the Rust cap and also imposed a separate Library handoff cap. Project schema 3 keeps its eight-clip interpretation. Schema 4 is written when the project grows past eight and keeps the same bounded reference representation, with a twenty-clip ceiling and a one-hour total source-duration budget. Versions 1–3 still open, and the existing single-clip compatibility write path remains. Schema 4 stays explicit when a larger project later shrinks. A prior release rejects schema 4, so keep compatible existing project copies for rollback.

Undo and redo are bounded to 32 in-memory edits. The authorized source pool is bounded independently to 40 distinct files and pruned when older history is retired. Undo retains source access only through a still-owned in-session reference. A new edit clears redo. User-granted image relinking and composition fields remain outside timeline history, and undo does not turn into a general file-opening mechanism. Project save remains atomic. History is session-only.

## Preview and export

Multi-clip registration probes headers and frame clocks without encoding playback proxies. Preparation uses the existing owned private proxy format and AppContainer path. Studio keeps at most three prepared source proxies for its timeline sessions and evicts an unselected cached source when necessary. The player stops at the trim boundary and seeks into the next clip by using the new clip's owned proxy. A first encounter may show preparation progress before playback continues. Exact seamless transitions are a separate acceptance item. The render clock advances the visible playhead. A four-second while-playing stall yields an explicit error. Sequence preview does not add an HTTP listener or change the audio configuration.

The verified export pipeline renders inside the worker, stages into an owned path, verifies streams and complete decode, rechecks original identities, and publishes without overwriting a pre-existing file. AppContainer broker grants and cleanup remain operation-scoped. Worker arguments are assembled from structured paths and numeric timing, and no generated user-authored filter language is executed. The native qualification covers actual clips. Timings remain hardware- and fixture-specific.


## Future audio and product continuity

The next audio design can place stable audio clip IDs and sample offsets on the same timeline origin while keeping source authorization independent of each placement. Evaluate channel layouts, explicit gain, fades, mixing and overdub behavior on the normalized 48 kHz path. Keep original clips, imported music, generated narration and effects as separately authorized inputs. Preserve the output and recovery receipts for mixed renders. Begin with regenerated fixtures and native render verification before evaluating concurrent real-time playback.

The [voice investigation](XEN_VOICE_TECHNOLOGY_RESEARCH.md) and [ARM64 voice benchmarks](XEN_VOICE_ARM64_BENCHMARK.md) retain Kokoro, sherpa-onnx, Piper and XEN Voice research. Require review of runtime, model, voice and commercial asset licenses before distribution. Preserve onboarding, authentication, immutable Super Admin identity, strong MFA, authorization and audited recovery in the [identity architecture](XEN_IDENTITY_ADMIN_ARCHITECTURE.md). The local-first editor remains usable without an account.
