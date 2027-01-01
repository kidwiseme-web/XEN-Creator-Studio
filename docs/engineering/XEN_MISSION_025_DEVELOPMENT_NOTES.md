# XEN Creator Studio 0.1.27 development notes

Studio can edit timed captions, import or save a UTF-8 SRT file, and burn captions into MP4. The composition can include an adjacent-clip fade or dip, one timed title, one verified still logo and a publication canvas. The composition preview uses the same finishing pipeline as export. Project schema 6 stores finishing settings.

## Optional local English recognition

The development pack is a local-only dependency. It is separate from the application and installer. The pack prepared for this mission is in `.toolchain/mission-025/optional-whisper-pack`. Choose its folder through Studio → Transcription → Install transcription pack. XEN verifies the six files against its embedded manifest before use. Once installed, choose a supported local file with an audio stream of up to 28 seconds, review the resulting segments and place them on an empty caption track at the playhead. Placement must fit within the project duration.

The pinned conversion and runtime references appear in the qualification report. The upstream Whisper license is MIT. The conversion, Sherpa-ONNX, ONNX Runtime and other bundled components retain their own terms. Distribution of the optional pack and of owner media is a separate qualification. [Qualification report](XEN_MISSION_025_REPORT.md)

## Project and output recovery

Keep source media and a pre-edit project copy when moving between candidates. A saved project that uses finishing features may require schema 6 support. After reopening, use Studio's existing relink controls for source clips and **Locate original logo** for a missing logo. Choose the identical source bytes. If clipping or reordering changes caption timing, review the displayed cues and confirm their timing before rendering or saving a sidecar.

Use the active operation's Cancel action for interrupted preview, export or recognition. Reopen Studio normally to allow its journal recovery to finish. The recognition lane has its own temporary storage. Leave existing user inputs and recovery records available if the application reports that recovery needs attention.

The current format choices use fit-within framing. The available transition kinds preserve timeline length. Caption display uses a fixed preset. WebVTT, additional transition types, user-defined caption styles and broader recognition remain open.
