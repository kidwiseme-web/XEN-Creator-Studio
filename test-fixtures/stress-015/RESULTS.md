# XEN Creator Studio 0.15.0 stress results (many-speaker handling)

Stress set: `test-fixtures/stress-015/truth.json` and the matching `*.mp4` files.
Each clip is a real VoxConverse v0.3 test recording (CC BY 4.0, source URL in `truth.json`), trimmed to a 29 s or 20 s window, with RTTM truth from `pyannote/voxconverse` converted to seconds inside the window. The MP4 container holds a gray 320x180 video and 16 kHz mono audio. No audio was sent to a paid service; all runs were local on the installed ARM64 0.15.0 build.

Constructed parts (stated here as required):
- `08_music_under_speech`: real 3-speaker speech (`fyqoe`, 20 s) mixed with a locally made 3-sine chord bed (110 + 165 + 220 Hz) from FFmpeg `aevalsrc`. No music file was downloaded.
- `09_room_noise_c`: real 3-speaker speech (`iabca`, 29 s) with locally made pink noise (amplitude 0.006) from FFmpeg `anoisesrc`.
- Early 20 s/29 s windows that the bundled Whisper tiny.en rejected with "The engine returned invalid caption data." (`04_six_speakers`, `06_crosstalk_b`, `09_room_noise`, `09_room_noise_b`) stay in `truth.json` for the record but are excluded from the scored set. Replacement windows were used for 04, 06 and 09. This engine rejection is an existing bug, not fixed in 0.15.0.

Active scored set: 9 clips (3, 4, 5 and 6 speakers; two real crosstalk clips; rapid interjections; music bed; room noise). At least one clip per category is present.

How to measure: `python test-fixtures/stress-015/evaluate.py <result-dir>`. Results are saved in `.toolchain/mission-057/baseline/` (installed 0.14.0) and `.toolchain/mission-057/after/` (installed 0.15.0). Speaker count is predicted speakers from the turns. A truth speaker maps to the predicted speaker with the largest overlap; `merged pairs` counts truth-speaker pairs that map to the same predicted speaker. Boundary F1 is one-to-one matching of all truth segment starts/ends against turn starts/ends within 0.5 s (micro over all clips). Overlap wrong = truth overlap segments whose best predicted turn covers at least half of the segment and is not flagged as overlap; flagged = the same coverage with the overlap flag set.

## Before and after by clip

| Clip | Truth spk | 0.14 spk (miss/extra, merged pairs) | 0.15 spk (miss/extra, merged pairs) | Truth segs | 0.14 turns | 0.15 turns | 0.14 boundary F1 | 0.15 boundary F1 | Overlap wrong 0.14 -> 0.15 | Overlap flagged 0.14 -> 0.15 |
|---|---:|---|---|---:|---:|---:|---:|---:|---|---|
| 01_three_speakers | 3 | 2 (1/0, 3) | 5 (0/2, 1) | 16 | 5 | 19 | 0.286 | 0.543 | 6 -> 4 | 0 -> 0 of 8 |
| 02_four_speakers | 4 | 4 (0/0, 3) | 5 (0/1, 2) | 21 | 19 | 21 | 0.700 | 0.690 | 14 -> 14 | 0 -> 0 of 17 |
| 03_five_speakers | 5 | 1 (4/0, 6) | 4 (1/0, 3) | 19 | 6 | 8 | 0.280 | 0.407 | 5 -> 5 | 0 -> 0 of 13 |
| 04_six_speakers_b | 6 | 2 (4/0, 1) | 3 (3/0, 1) | 9 | 3 | 5 | 0.333 | 0.571 | 4 -> 4 | 0 -> 0 of 6 |
| 05_crosstalk_a | 6 | 2 (4/0, 10) | 4 (2/0, 10) | 15 | 2 | 6 | 0.176 | 0.381 | 5 -> 5 | 0 -> 0 of 13 |
| 06_crosstalk_b2 | 6 | 3 (3/0, 6) | 3 (3/0, 7) | 12 | 11 | 17 | 0.478 | 0.621 | 7 -> 5 | 0 -> 1 of 10 |
| 07_rapid_interjections | 4 | 6 (0/2, 3) | 4 (0/0, 3) | 18 | 14 | 18 | 0.688 | 0.694 | 13 -> 7 | 0 -> 6 of 14 |
| 08_music_under_speech | 3 | 1 (2/0, 3) | 1 (2/0, 3) | 5 | 12 | 12 | 0.529 | 0.529 | 3 -> 3 | 0 -> 0 of 5 |
| 09_room_noise_c | 3 | 2 (1/0, 3) | 4 (0/2, 1) | 16 | 5 | 19 | 0.333 | 0.514 | 6 -> 4 | 0 -> 0 of 8 |

Totals:
- Speaker count exact: 1 of 9 clips in 0.14 -> 1 of 9 in 0.15. Total missed speakers 23 -> 11; total extra 2 -> 4. On 5- and 6-speaker clips the count is closer but not exact.
- Turn boundary F1 (0.5 s): 0.466 -> 0.566; precision 0.630 -> 0.580; recall 0.370 -> 0.553.
- Truth overlap segments wrongly covered by one unflagged turn: 63 of 94 -> 51 of 94; flagged overlap segments 0 -> 7. Most overlap is still not detected.
- Uncertain turns are marked in 0.15 (01: 5, 02: 5, 03: 2, 04: 1, 06: 3, 07: 11, 09: 4; 0 in baseline because the field did not exist).

## Voice matching

Live test on installed ARM64 0.15.0, clip `01_three_speakers`, 5 Spanish Piper voices installed (davefx, sharvard, carlfm, ald, claude), real Ollama llama3.2:3b translation, 19 turns, 29.00 s dub WAV (2,784,044 bytes), 1078-byte SRT, 1038-byte VTT. Run through both the Assistant flow (`assistant_chat` -> `assistant_continue`) and the Command bar flow (`command_preview` + `command_confirm` for `translate_dub`); both used the new speakers, labeled "turn detection from voice change, not true diarization; overlap flagged, not separated".

| Speaker | Measured F0 / brightness / rate | Voice chosen (F0) | Reused? | Reason recorded |
|---|---|---|---|---|
| S1 | 219 Hz / 971 Hz / 2.10 w/s | es_MX-claude-high (184 Hz) | no | nearest unused combined score, gap 35 Hz |
| S2 | 270 Hz / 1369 Hz / 2.68 w/s | es_MX-claude-high (184 Hz) | yes | every unused voice scored worse, lowest combined score reused |
| S3 | 147 Hz / 840 Hz / 3.30 w/s | es_ES-davefx-medium (116 Hz) | no | nearest unused combined score, gap 31 Hz |
| S4 | 186 Hz / 1491 Hz / 2.50 w/s | es_MX-claude-high (184 Hz) | yes | lowest combined score; reused |
| S5 | 340 Hz / 1077 Hz / 4.00 w/s | es_MX-claude-high (184 Hz) | yes | lowest combined score; reused |

0.14 baseline on the same 3-speaker clip merged the speakers to 2 (F0 252 and 222 Hz), and with 0.14's distinct-voice rule and only two Spanish voices a 3+ speaker dub could not assign one different voice per speaker. The 0.14 clean two-speaker evidence still stands: the 198 Hz speaker was given the 116 Hz voice when the closer 125 Hz voice was taken. 0.15 adds brightness and rate to the score, adds a reuse penalty (0.90) and records the reason when it reuses; it never silently gives a far voice when a closer unused voice wins the combined score. It does still reuse a voice when every unused voice is farther on the combined score, as shown above.

## What still breaks (honest)
- Voice-change turn detection is not true diarization. Overlapping voices (crosstalk clips 05, 06) are rarely flagged (0 and 1 flagged truth segments) and are often split into separate turns for one speaker in the transcript.
- 5- and 6-speaker clips are still undercounted (5 -> 4, 6 -> 3, 6 -> 4, 6 -> 3). Only a real diarization model with a redistributable licence can reliably pass the 5-speaker clip; none is bundled in 0.15.0.
- Background music (`08_music_under_speech`) still gives 1 speaker and 12 turns from 5 truth segments; the chord bed dominates the pitch/brightness features.
- Extra speakers appear on 01, 02 and 09 (over-splitting); 07 matches the truth speaker count and segment count but still merges pairs.
- Bundled Whisper tiny.en still rejects some valid clips with "The engine returned invalid caption data."
- Timing still trims 7 turns and stretches 10 of 19 turns beyond 1.15x on the 19-turn stress dub (worst remainder 18 ms in the final Assistant run).
