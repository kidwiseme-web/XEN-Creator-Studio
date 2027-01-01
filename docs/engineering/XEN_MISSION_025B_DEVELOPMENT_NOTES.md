# XEN Creator Studio 0.1.28 development notes

This ARM64 development build adds long-form local English transcription from a file, a selected clip, original production audio, a narration track or the full mix. Studio can add reviewed text as timed captions, preserve existing cues, and require review after source or audio changes. The caption styles are Standard, High contrast and Top aligned. Safe-area guides appear only in composition preview.

## Optional local packs

Recognition uses the same pinned Sherpa-ONNX Whisper tiny.en pack as 0.1.27. Studio verifies the existing optional files before use. The separate Piper pack continues to support local synthetic narration. No recognition or generation pack, reference recording or transcript is included in the development installer. Upstream source and licensing notes are recorded in the architecture and earlier model qualification. Rights to redistribute all assets remain unverified. [Architecture](XEN_MISSION_025B_ARCHITECTURE.md) · [Model provenance](XEN_MISSION_025_REPORT.md#g-speech-recognition-source-licensing-and-acquisition)

## Review and recovery

Use Studio's transcription source selector to recognize the intended audio. Review highlighted boundary conflicts and any text without a usable timestamp against the original. Add the reviewed timed segments at production times or place a standalone file's captions at the playhead. Existing overlapping cues cause the entire placement to be refused. Caption audio and style fields are optional when opening earlier schema 6 projects. Keep a copy of a project before opening and saving it in a different build.

Use the Studio Cancel action to interrupt an active recognition job. After an interrupted application session, reopen Studio normally to allow its existing transcription recovery to reconcile owned staging. Leave existing original files and retained XEN recovery receipts available if recovery requires attention. Treat the one-hour limit as an application resource guard. Tested durations and exact artifact hashes are in the A–Z report. [Qualification](XEN_MISSION_025B_REPORT.md)
