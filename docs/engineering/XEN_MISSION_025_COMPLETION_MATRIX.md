# Mission 025 reconciliation at the start of 025B

The frozen 0.1.27 report and its exact executable receipts establish the baseline. Stable requirement IDs are preserved. More than one obligation can share an ID. [Mission 025 instructions](../missions/MISSION_025.md) · [Mission 025 evidence](XEN_MISSION_025_REPORT.md)

| Stable ID | Requirement | Code or evidence | Status and remaining work | Priority and phase |
| --- | --- | --- | --- | --- |
| XEN-ASR-001 | Native local speech recognition | `studio_transcription.rs`, pinned pack, isolated synthetic speech receipt | Verified English model and native worker. Redistribution and representative accuracy remain open. | P0 025B |
| XEN-ASR-002 | Long-duration and full-production transcription | Single 28-second file in 0.1.27 | Application limit verified. Add segmented file and edited production inputs. | P0 025B |
| XEN-ASR-002 | Accurate timing and boundary handling | Five native timed segments on 16.112-second fixture | Partial. Quantify global timing and boundary errors with known speech. | P0 025B |
| XEN-CAP-001 | Editable captions and sidecar exchange | `studio_captions.rs`, `CaptionWorkspace.tsx` | Verified edit and native SRT validation. Full exchange through the picker remains unverified. | P0 025B |
| XEN-CAP-001 | Caption segmentation | Segments supplied by the pinned engine | Partial. Introduce bounded reviewable caption generation. | P0 025B |
| XEN-CAP-002 | Caption styling | Fixed ASS preset, independently decoded cue pixels | Partial. Configurable styling and position remain open. | P1 025B |
| XEN-CAP-001 | WebVTT | Existing parser supports SRT | Open. | P2 025B or finishing backlog |
| XEN-FIN-001 | Fade and dip | `studio_transitions.rs`, independent frame checks | Verified. Existing timing is preserved. | P0 regression 025B |
| XEN-FIN-001 | Video cross-dissolve | No overlap compositor in the current sequence | Open. Requires duration and audio contract before implementation. | P1 025B assessment |
| XEN-FIN-001 | Audio crossfade | Per-clip fades exist in Studio audio | Partial. Automated transition crossfade remains open. | P1 025B assessment |
| XEN-FIN-002 | General image overlays | Intro/outro image card and full-length corner logo | Partial. General timed image layer remains open. | P1 025B assessment |
| XEN-FIN-002 | Logo overlay | `studio_logo.rs`, isolated positive-pixel test | Verified for one corner logo with relative size and opacity. Picker and relink desktop acceptance remain open. | P1 025B |
| XEN-FIN-002 | Text titles and lower thirds | `studio_captions.rs`, `TitleWorkspace.tsx`, timed native render | Verified for one timed overlay and supported layout positions. | P1 025B |
| XEN-FIN-002 | Closing credits | Existing outro and timed title | Partial. Dedicated credits workflow remains open. | P1 finishing backlog |
| XEN-FIN-003 | Publication formats and safe areas | Native output checks across all three publication dimensions | Verified dimensions. Safe-area guide remains open. | P1 025B |
| XEN-FIN-003 | Thumbnail extraction | Prior Library thumbnail worker | Partial. Composition-frame extraction remains open. | P2 025B or finishing backlog |
| XEN-FIN-004 | Preview and project persistence | Sequence preview/export, project schema 6, exact 0.1.27 replay | Verified for covered flows. Verify production-caption reload, relink and history. | P0 025B |
| XEN-VOICE-007 | Reference audit and timed transcription | 49 rows, 45 distinct decodes, 44 timed results | Partial. Review failed timing case and content flags. | P1 025B |
| XEN-VOICE-007 | Reference naming and curation | Private SHA-256 review manifest | Neutral identifiers verified. Subjective names and redistribution remain unqualified. | P1 025B |
| XEN-FIN-004 | 30-second productions | Baseline audio preview, short finishing tests | Partial. Combined vertical and branded benchmarks remain open. | P0 025B |
| XEN-FIN-004 | 60-second production | Six-clip combined native output | Verified for Mission 025 finishing. Add long-form speech-to-captions evidence. | P0 025B |
| XEN-FIN-004 | 90-second production | No prior matching fixture | Open. | P0 025B |
| XEN-FIN-004 | 120-second productions | Twelve- and twenty-clip outputs independently decoded | Verified for Mission 025 finishing. Add speech-to-captions evidence. | P0 025B |

Installed 0.1.19, the 171 inherited requirements and later obligations, XEN-PLAY-001, XEN-LIB-004 and XEN-CONT-001 remain in force. Independent installer replay, physical verification and distribution rights retain their prior gates.
