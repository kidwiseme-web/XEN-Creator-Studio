# XEN click check 2026 (0.15.0 first, then 0.16.0)

Date: January 2, 2027. Machine: the installed Windows ARM64 tablet app.

Part 1 was done on the installed 0.15.0 app. The saved screen audit is `.toolchain/mission-057/click-audit-015.json` (version read from the running app: `Version 0.15.0`). It opened every workspace and read the visible tabs, panels, dialogs and buttons. Live clicks from the 0.14 and 0.15 jobs cover the flows marked "live". Where a row was not clicked again in 0.15, it says so. Part 2 was implemented in 0.16.0 and checked again on the installed 0.16.0 build (see the second table).

## Part 1 - installed 0.15.0

| Feature Frank asked for | Page and tab where it lives on screen (0.15.0) | What was clicked or read | Result |
| --- | --- | --- | --- |
| Media panel (Tube) with search and organising | Tube workspace, side panel | Opened Tube. DOM showed YouTube setup text and link box only. No provider tabs, no category results without a YouTube key. | FAIL for outside media (six providers absent from Tube); YouTube no-key setup and paste-link path are present |
| Six outside providers: Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons | Asset Library > scroll below the asset grid > Outside media panel | Read the panel and provider select. All six exist, but they are below the grid and not visible on entry. Tube has no link to them. | FAIL on screen (buried below the asset grid; not in Tube) |
| Assistant | Assistant workspace > Chat, Job log, AI | Sent "what tools do I have" and "check my local tools". First shows a preview and runs with Continue; second is not recognised (`check my local tools` gives no job). Read Chat, Job log, AI tabs. | Partial: real local tool job works from chat with no AI; phrasing must be "what tools do I have" / "what tools are installed". Job log is present. |
| Translate and dub with speaker turns, voices, captions | Studio workspace > Translate / dub panel; Assistant via "translate this into Spanish and dub it"; Command bar `translate_dub` | 0.15 live on the 3-speaker stress clip with 5 installed Spanish Piper voices: Analyze, Translate, Dub, captions. Produced 29.00 s WAV (2,784,044 bytes), SRT and VTT; voice reasons recorded. | PASS on the tested 3-speaker clip. Still voice-change turn detection, not diarization. Overlap is mostly missed. |
| Captions and SRT/VTT, burn-in | Studio > Captions, Styled captions, Translate / dub panel | 0.14 live: SRT/VTT 5 cues, burn-in 1,408,726 bytes 1920x1080 with 14 cues. 0.15 translation path writes SRT/VTT; burn-in uses the same Styled captions path (not re-clicked on 0.15). | PASS (live on 0.14, same path in 0.15; burn-in not re-clicked in 0.15) |
| Assets with Download / Send to / Add actions | Asset Library > item actions; Send to Library result actions | 0.14/0.15 Asset Library Preview, Use, Add to project, Save a copy, Show in folder, Undo. 0.16 adds Download and Send to library with Add to project / Send to Studio after download. | PASS for existing Asset Library actions; outside media had no Download/Send action before 0.16 |
| Tools detection | Settings > Tools; Assistant local tool check | 0.16 live run on installed app returned "Local tools on this PC: 4 of 6 detected in 6607 ms" (Ollama 0.40.26, FFmpeg, FFprobe, yt-dlp found; Piper and Whisper not found via the restored profile paths). | PASS with plain missing-tool lines |
| One-app flow from finding media to a finished file | Home > Find media -> Tube -> Download -> Asset Library -> Studio -> export | 0.14 live: Openverse audio -> Studio Music -> export 358,705 bytes MP4, cataloged. 0.16 live: Openverse image downloaded (154,914 bytes), Send to Studio set the Studio logo on an imported clip. | PASS for download-to-Studio flow; outside media entry point was missing from Home/Tube in 0.15 |
| Settings > Outside media keys | Settings workspace > Outside media | Read all six provider key rows and saved links. | PASS (key rows present) |
| Ctrl+K command bar | Global command bar | 0.14 live `translate_dub` preview/confirm and `external_import`; 0.15 command path unchanged. | PASS on tested commands |
| Post queue and per-platform drafts | Post workspace > platform buttons, Preview publish, Save to post queue | Read 8 platform buttons, Facebook page fields, thumbnail/video controls, Preview publish, Save to post queue. Live Post export was checked in 0.14. | PASS (present; not every platform button clicked again in 0.15) |
| Smart reframe | Studio > Smart reframe toggle / Clip finder / caption export | Read control and code path; live Smart reframe export was tested in 0.14. | PASS (live on 0.14; not re-clicked in 0.15) |
| Auto highlights | Studio > Auto highlight finder next to Clip finder | Read the control and panel entry. | PASS (present; not clicked in the 0.15 audit) |
| Speaker badges (0.15.0) | Studio > Translate / dub and transcript turns | 0.15 live translation run showed speaker ids S1...S5, rename and uncertainty/overlap flags in turn data; badges were read in data, not clicked one by one in the UI. | PARTIAL (data present; visual badge click not repeated) |
| Admin | Not in the side navigation of this local profile | Looked for Admin in the nav; absent for this profile. | N/A for this profile (no Admin screen entry) |
| Help | Help workspace > four details sections | Opened the four sections. | PASS (present) |
| Home | Home workspace > hero, Features, How it works, Download, FAQ, footer | Read all buttons. No "Find media" entry. | FAIL for Find media in 0.15 (fixed in 0.16) |

Dead or unreachable items recorded in 0.15:
- Six outside providers were only a panel below the Asset Library grid. They were not in Tube and Home had no path to them.
- Tube was YouTube-only and showed the no-key setup text.
- "check my local tools" is not a recognised Assistant phrase; "what tools do I have" works.
- Admin is not shown for the local profile.
- Outside media had no Download or Send to library button in 0.15.

## Part 2 - installed 0.16.0 short check

Checked on the installed ARM64 0.16.0 build after rebuild/reinstall (evidence `.toolchain/mission-057/after/check016.json`, `.toolchain/mission-057/after/providers-016.json`, `.toolchain/mission-057/after/openverse-ui.json`, `.toolchain/mission-057/after/wikimedia-ui.json`).

| Check | Where on screen | Result |
| --- | --- | --- |
| Find media on Home | Home > top nav, hero button, footer button (`home-find-media`) | PASS: clicking hero button opens Tube with the source row at the top |
| Six providers in Tube | Tube > source row: YouTube, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons | PASS: 7 tabs visible at the top |
| Provider tabs in Asset Library | Asset Library > top tab strip: Library, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia | PASS: 7 tabs visible at the top |
| Missing key line | Tube > Pixabay / Pexels / Giphy / Freesound tab | PASS: one plain line, signup link button, search disabled, 0 requests made |
| Openverse search and download (no key) | Tube > Openverse tab | PASS: search "rain" 510 ms click-to-results, 20 results, meta 374 ms; downloaded item `rain` 154,914 bytes into Asset Library |
| Wikimedia search and download (no key) | Tube > Wikimedia Commons tab | PASS: search "bridge" 2,268 ms click-to-results, 20 results; downloaded `Bridge and deck of Gullbritt.jpg` 7,297,384 bytes |
| Send to library actions | Result card > Send to library | PASS: Openverse actions Add to project / Send to Studio: Use as logo in 201 ms; Wikimedia actions appeared in 1,034 ms |
| Send to Studio | Studio with clip 08_music_under_speech.mp4 open | PASS: notice "Set rain as the Studio logo.", project logo set to `ext-openverse-fae0c9638ed8cb81.jpg` |
| Assistant with no AI | Assistant > Chat | PASS: "what tools do I have" previews `tool_check`; Continue reports 4 of 6 tools detected locally |

## Part 3 - installed 0.17.0 Home click check

Date: January 2, 2027. Installed ARM64 0.17.0 build, fresh restored profile, starting on Home (`Version 0.17.0` read on screen). Evidence: `.toolchain/mission-057/after/home-017-clicks.json`, `.toolchain/mission-057/home-017-state2.json`, `.toolchain/mission-057/after/home-017-captions-open.json`.

Home shows 8 tiles, a numbered 4-step flow, live state lines, and "You are here". Each tile and each flow step was clicked from Home; after each click the app returned to Home before the next click.

| Home item | Lands on page and tab | Result |
| --- | --- | --- |
| Tile: Find media | Tube > YouTube tab, top source row with 7 tabs (YouTube, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons) | PASS |
| Tile: My library | Asset Library > Library tab, top strip with 7 tabs (Library + 6 providers) | PASS |
| Tile: Studio | Studio workspace > Studio heading and timeline/import area | PASS |
| Tile: Assistant | Assistant workspace > Assistant heading (Chat/Job log/AI) | PASS |
| Tile: Translate and dub | Studio workspace > Translate & dub panel visible at top (panel top 9 px in 763 px viewport) | PASS |
| Tile: Captions and burn-in | Studio workspace. With no project open, lands on Studio heading/import. With a project open, opens the Caption styles details panel (open true, top 0), summary focused | PASS with project; Studio page only on clean profile |
| Tile: Tools detection | Settings workspace > Local tools heading focused (`settings-tools-heading`) | PASS |
| Tile: Settings | Settings workspace > Settings heading focused (`settings-heading`) | PASS |
| Flow step 1: Find media | Tube > YouTube tab, 7 source tabs visible | PASS |
| Flow step 2: Send to library | Asset Library > Openverse tab selected (`asset-source-openverse`), top strip visible with Search, Download, Send to library | PASS |
| Flow step 3: Add to a project | Asset Library > Library tab selected (`asset-source-library`), Add to project buttons visible | PASS |
| Flow step 4: Produce in Studio | Studio workspace > Studio heading | PASS |

Live state lines on Home after data loaded (restored profile):
- Find media: "7 tabs: YouTube + 6 providers. Openverse and Wikimedia Commons ready now. Pixabay, Pexels, Giphy, Freesound need a key. YouTube key saved."
- My library: "330 assets, 0 from outside providers. Top strip: Library + 6 provider tabs."
- Studio: "Project timeline, trim, clip finder, highlights and export. Open Studio to import a video." After importing a clip: "1 clip(s) in Untitled project. 0 caption cue(s), 0 output(s)."
- Assistant: "Chat and Job log ready. Local planner needs no AI. Ollama running with llama3.2:3b."
- Translate and dub: "Translation: Ollama llama3.2:3b. Piper not found. Turn detection from voice change, not diarization."
- Captions and burn-in: "Styled caption burn-in and SRT/VTT. Bundled Whisper tiny.en; FFmpeg ready. 0 cue(s) in current project."
- Tools detection: "4 of 6 tools detected in 5099 ms. Missing: Piper, Whisper. Found: Ollama, FFmpeg, FFprobe, yt-dlp."
- Settings: "Outside media keys saved: 0 of 4. YouTube key saved. Download folder, cookies, appearance and updates live here."
- Flow status on clean profile: "You are here: Step 1 of 4 — Find media." After importing a clip: "You are here: Step 4 of 4 — Produce in Studio."

Home screenshot and visible area without scrolling:
- Screenshot: `.toolchain/mission-057/home-017.png` (CDP screenshot, 1169 x 763 viewport).
- Without scrolling: all 8 cards are visible (card rows top 525 to bottom 701), plus the Start here heading and One-app flow heading/status.
- The 4 numbered flow step buttons sit at top 756 and bottom 806, so 43 px of scroll shows them completely. The whole Home dashboard (heading, 8 cards, flow heading, 4 steps) fits in 806 px, about 1.06 screens at this viewport. Full page scroll height is 3597 px because the landing sections, download links and footer follow below.

## Part 4 - installed 0.18.0 Studio, Stacked proof (January 2, 2027)

Installed Windows ARM64 app read `Version 0.18.0`. Project: "Stacked proof" (`Stacked proof.xenproj`, 8,850 bytes) made from `test-fixtures/stress-015/01_three_speakers.mp4`. Evidence files: `.toolchain/mission-058/step1.json` (trim and split), `click-studio-a.json` (50-step effect pass), `click-studio-captions-fix.json` (9 steps), `click-studio-preview.json` (12 entries), `click-studio-b.json` (6 steps), `reopen-before-relink.json` (reopen state), `export-probe.json` (export facts).

Reopen after close: the project came back with 3 clips (0-6 s, 6-12 s, 12-18 s), trim 29 s to 18 s, vertical format, smart reframe on, cleanup crop and 1 redaction, 1 transition, title, logo, 1 overlay, 4 highContrast caption cues, music with fades/mix, and the dub audio clip. All media links were unlinked after reopen by design: export was disabled, note said "Locate 3 missing clips..." plus audio, logo and overlay notes. Relinked through the UI pickers: source from `test-fixtures/stress-015/01_three_speakers.mp4`, music bed, logo, overlay ("Locate original overlay image") and a regenerated dub `01-three-speakers-spanish-dub-3.wav` (pick the original generated file). After relink: `canExport true`, `dirty false`.

| Effect control (Studio) | Before | After (clicked) | Result |
| --- | --- | --- | --- |
| Trim (stack build) | Source 29.000000 s, 1 clip | Trim 29 s to 18.000000 s applied: clip 0-18 s | PASS (`step1.json`) |
| Split at playhead (twice, stack build) | 1 clip 0-18 s | Split at 6 s and 12 s: 3 clips 0-6000000, 6000000-12000000, 12000000-18000000 us; middle clip selected | PASS (`step1.json`) |
| Production format select | vertical | square -> vertical | PASS (preset changed, 3 clips kept) |
| Smart reframe checkbox | true | false -> true | PASS |
| Analyze this clip (Smart reframe) | No reframe result | 12 samples, 772 ms; export later recorded vertical, 3 clips, 36 samples at 2 per second, 2469 ms | PASS |
| Cleanup: Add cover area | redactions 1, domAreas 1 | domAreas 2 | PASS |
| Cleanup: Apply cleanup | redactions 1 | redactions 2 | PASS |
| Cleanup: Clear cleanup | redactions 2 | redactions 0, crop null | PASS |
| Undo / Redo / Undo cleanup | redactions 0 | 0 -> 1 -> 2 -> 1 restored | PASS |
| Text overlay: edit + Apply | Existing title | Title text changed and applied; restored to "STACKED PROOF 0.18" (top, 500-4500 ms) | PASS |
| Remove text overlay + Undo | title set | title null -> restored | PASS |
| Watermark size + Apply watermark settings | size 20, bottomRight, opacity 95 | size 22 -> 20; logo linked true | PASS |
| Remove watermark + Undo | logo set | logo null, linkedAudio 2 kept -> restored | PASS |
| Overlay Visible checkbox | on | off -> on | PASS |
| Overlay opacity | 90 | 80 -> 90 | PASS |
| Overlay position | bottomLeft | topRight -> bottomLeft | PASS |
| Overlay start | 500 ms | 700 ms -> 500 ms | PASS |
| Overlay Delete layer + Undo | 1 layer | 0 layers -> 1 layer, linked true | PASS |
| Overlay relink button ("Locate original image") | layer unlinked, export blocked | "Locate original overlay image" picker, original overlay-banner.png; layer linked true, export enabled | PASS (tested during relink and again in pass B) |
| Caption style select | highContrast | top -> highContrast | PASS |
| Captions: Confirm caption timing | stale true after dub | stale false; 4 cues, highContrast | PASS |
| Caption edit first cue + Apply | "And then I got some stuff." | "And then I got some stuff.!"; restored to original | PASS |
| Caption Duplicate at playhead + Undo | 4 cues | 5 cues -> 4 cues | PASS in caption pass (A step returned 4 only because captions were stale before Confirm timing; fixed, then passed) |
| Caption Remove + Undo | 4 cues | 3 cues -> 4 cues | PASS |
| Audio: select music clip + Read waveform | Music clip present | Inspector true, waveform true | PASS |
| Audio fade out | 2.5 s | 2.0 s (96000 us) -> restored 2.5 s | PASS |
| Audio Mix: original gain | 45% | 40% -> 45% applied | PASS |
| Video transitions: boundary select + Apply | No transition | Fade to black, 10 frames at boundary 1 to 2 | PASS |
| Video transitions: Remove then Apply again | 1 transition | 0 -> 1 (kept in stack) | PASS |
| Preview transport: Prepare preview | No video | Source preview video present; message "Dubbing and captions finished: 5 turn(s), 2 speaker(s)." | PASS |
| Preview Play | paused true, t 0 | paused false, t 0.67 s | PASS |
| Preview Mute | muted false | muted true; button became Unmute | PASS (preview has no Stop control; controls are Play/Pause, Restart, Mute/Unmute, volume, position) |
| Preview Restart | t 1.78 s | t 0.65 s | PASS |
| Prepare mixed preview | No composition | Composition ["Mixed production", 0, 18000000]; message "Composition preview ready."; buttons Play, Restart, Unmute, Safe-area guides, segment seek, Stop sequence | PASS |
| Back to source preview | Mixed composition shown | Source preview shown | PASS |
| Translate & dub: Find speakers | 2 speakers, 5 turns | 2 speakers, 5 turns | PASS |
| Translate & dub: Translate turns | 5 turns | 5 of 5 translated (Ollama llama3.2:3b, 53.4 s), SRT 231 bytes, VTT 229 bytes | PASS |
| Translate & dub: edit turn 1 + Save turn | translated turn "Y luego yo" | Edit kept; Save turn disabled because text equals saved turn | PASS as disabled state (no dead button; no state damage) |
| Translate & dub: Captions only | SRT 231 / VTT 229 bytes | SRT 231 / VTT 229 bytes written | PASS |
| Translate & dub: Dub and captions | 5 turns translated | Narration WAV 01-three-speakers-spanish-dub-3.wav, 1,728,044 bytes, 18 s, 5 voice(s), linkedAudio 2, audio clips music-bed.wav + dub-3.wav | PASS |
| Save project | dirty true | dirty false, message "Project saved." | PASS |
| Export MP4 (after caption confirm + save) | canExport true | Saved Stacked proof.mp4, message "Verified MP4 saved: Stacked proof.mp4 · 0.55 MB." | PASS |

Export facts (`.toolchain/mission-058/export-probe.json`): duration 18.000000 s; 1080 x 1920; 30/1 fps, 540 frames; H.264; AAC stereo 48 kHz, 845 frames, 18 s; 552,540 bytes; bitrate 245,573 bit/s; SHA-256 `6CF5EAABBA4B917FDD83CEEE235C93089E0CB953D4D313E3CC986B2E0E0CFCF8`.

Burned-in caption frames inspected in `.toolchain/mission-058/frames/`: at 1.0 s title "STACKED PROOF 0.18", redaction top-left, logo bottom-right, overlay banner bottom-left; at 7.5 s high-contrast caption "And then I got some stuff." with logo and overlay; at 11.5 s caption "No."; at 15.0 s logo and overlay remain. Studio screenshots: `.toolchain/mission-058/studio-stacked-title.png` (2.0 s mixed preview with title, redaction, logo, overlay), `studio-stacked-caption.png` (7.5 s caption), `exported-playing.png` (exported Stacked proof.mp4 playing in Studio at 8.48 s, source 1080 x 1920, 30 fps, 17.999999 s, 0.55 MB).

## Part 5 - second full click check of Home, Tube and Asset Library on installed 0.18.0 (January 2, 2027)

Done on the installed ARM64 0.18.0 app after the Studio checks, to catch shared-state regressions. Evidence: `.toolchain/mission-058/check-hta2.json` (full) and `short-click-018.json` (short repeat). Version read on Home: `Version 0.18.0`.

| Area | Clicked or read | Result |
| --- | --- | --- |
| Home tiles (8) | find-media -> Tube (youtube tab, 7 tabs); library -> Asset Library (Library tab); studio -> Studio; assistant -> Assistant; translate -> Studio; captions -> Studio; tools -> Settings; settings -> Settings | PASS, 8 of 8 landed on the expected workspace/heading |
| Home flow steps (4) | Step 1 Tube; Step 2 Asset Library Openverse; Step 3 Asset Library Library; Step 4 Studio | PASS, 4 of 4; status "You are here: Step 4 of 4 — Produce in Studio." |
| Home live state lines | 8 of 8 filled: 7 tabs ready/key summary; 330 assets, 0 outside; project 1 clip in Stacked proof; Ollama running; Piper ready; Whisper tiny.en + FFmpeg ready; 5 of 6 tools detected in 7463 ms (Whisper missing; Ollama, Piper, FFmpeg, FFprobe, yt-dlp found); 0 of 4 outside keys, YouTube key saved | PASS |
| Tube tabs (7) | YouTube, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons | PASS. 4 keyed providers show key line and disabled search, 0 request. Openverse and Wikimedia ready. |
| Tube Openverse live search | Query "rain" | PASS: 20 results, meta "Openverse · rain · Image · page 1 · about 240 result(s) · 20 on this page · 286 ms · requests this session: 1"; cards have Open licence page, Open source page, Preview, Download, Send to library |
| Asset Library tabs (7) | Library, Openverse, Wikimedia, Pixabay, Pexels, Giphy, Freesound | PASS. Library: 330 cards, 300 Add to project buttons; keyed providers show key line; Openverse/Wikimedia ready. |
| Asset Library Openverse live search | Query "rain" | PASS: 20 results, meta "Openverse · rain · Image · page 1 · about 240 result(s) · 20 on this page · 166 ms · requests this session: 2"; same card buttons |
| Short repeat on 0.18.0 | Home version, tiles find-media/library/studio/assistant, Tube 7 tabs + Openverse ready, Asset Library Library 330 cards + Openverse "Search Openverse" + Wikimedia "Search Wikimedia Commons" | PASS (`.toolchain/mission-058/short-click-018.json`) |

No regression found in Home, Tube or Asset Library. Note for test automation: the first provider mount can wait several seconds while Windows secret reads or the asset catalog hold the app main thread; wait for the provider-info panel and an enabled `Search <Provider>` button before clicking.

## Part 6 - global click check on installed 0.19.0 (January 2, 2027)

Done on the installed Windows ARM64 0.19.0 build (exe FileVersion 0.19.0, Home version 0.19.0) with the live workflow profile. Evidence: `.toolchain/mission-058/check-hta-019.json`, `check-studio-a-019.json`, `check-studio-b-019.json`, `live-019/result.json`, `live-019/live.log`.

### Where each 0.19 feature lives

| Feature Frank asked for | Page / tab / control |
| --- | --- |
| Save a Studio project stack as a workflow | Studio page > project commands row at the top > "Save as workflow" (enabled while a project is open and no job is running) > dialog name/description > "Save workflow" |
| See saved workflows, effects held, last used, run count | Left navigation > Workflows page > workflow cards |
| Run on files, Edit, Duplicate, Rename, Delete | Workflows page > each workflow card row buttons; Edit/Rename/Delete open inline forms with Save and Cancel |
| Pick a workflow and add clips | Workflows > Run on files panel > Clips > Add files (file picker "Add clips to the batch") / Add folder (folder picker "Add videos from a folder") / Add from Asset Library (picker with Search and Add) |
| Output folder | Workflows > Run on files panel > Clips > Choose output folder |
| Media picked again per run | Workflows > Run on files panel > Media for this run > Pick/Change, Clear |
| Queue rows: name, stage, percent, time so far, result | Workflows > Run on files panel > Queue table |
| Pause / resume / cancel one / cancel rest / remove queued | Workflows > Run on files panel > Queue > Start batch, Pause, Resume, Cancel rest; row Cancel; row Remove (when stopped) |
| Honest estimate | Workflows > Run on files panel > Queue > estimate line (labelled "Estimate only" after one finished file) |
| Output files in Asset Library | Asset Library page > Library tab > cards with provider "XEN Workflow" (xen-workflow, category external) |
| Back to list / open other pages | Workflows > Run on files panel header > Back to workflows; Workflows header > Open Studio, Open Asset Library |

### Click results

| Area | Clicked or read | Result |
| --- | --- | --- |
| Home (8 tiles) | find-media, library, studio, assistant, translate, captions, tools, settings | PASS 8 of 8 landed on Tube, Asset Library, Studio, Assistant, Studio, Studio, Settings, Settings as labelled |
| Home flow (4 steps) | Steps 1-4 | PASS 4 of 4: Tube, Asset Library Openverse, Asset Library Library, Studio |
| Home version | Version line | PASS "Version 0.19.0", "Installed 0.19.0" |
| Tube tabs (7) | youtube, pixabay, pexels, giphy, freesound, openverse, wikimedia | PASS; 4 keyed providers show plain key line and disabled search, 0 request; Openverse search "rain" 20 results in 268 ms; Wikimedia ready |
| Asset Library tabs (7) | library, openverse, wikimedia, pixabay, pexels, giphy, freesound | PASS; Library 333 cards, 303 Add to project; keyed providers plain key line; Openverse search "rain" 20 results in 157 ms |
| Studio controls (50 steps) | format select, smart reframe, Analyze, cleanup add/apply/clear, Undo/Redo, title edit/apply/remove/undo, watermark size/apply/remove/undo, overlay visibility/opacity/position/start/delete/undo, caption style/edit/duplicate/undo, audio waveform/fade edits/mix, transition apply/remove/apply, preview Play/Mute/Stop/Restart, Prepare mixed preview, Back to source preview, Save project | PASS; all state changes recorded in `check-studio-a-019.json`; preview has no Stop control (same as 0.18), Play/Pause, Restart, Mute and slider were exercised |
| Studio "Save as workflow" | Button, dialog name, description, Save workflow, Cancel | PASS saved "Stacked proof workflow"; Cancel tested by form logic in inline dialogs; the saved card showed full summary |
| Workflows card rows | Run on files, Edit, Duplicate, Rename, Delete, Save name, Cancel rename, Cancel edit, Save workflow, Cancel delete, Delete workflow | PASS; Duplicate made copy; rename cancel/save; edit cancel/save (title COPY EDIT CHECK); delete cancel/confirm; original stayed |
| Run on files: clip sources | Add files x3, Add from Asset Library (40 video assets, search 40 -> 0 -> 40), Add folder (14 clips), Close asset picker | PASS |
| Run on files: setup | Choose output folder, Pick/Change x4 slots, Clear (Logo) then Pick again, Remove (queued Asset Library item) | PASS; queue 4 -> 3, all 4 slots picked with names logo.png, overlay-banner.png, music-bed.wav, 01-three-speakers-spanish-dub-3.wav |
| Run on files: queue | Start batch, Pause (stage Paused, time froze at 6,626 ms and 5% for 2.5 s), Resume, Cancel queued (03_five_speakers), Cancel rest, Back to workflows | PASS; after Cancel rest all 3 cancelled and no extra file written |
| Run on files: results and estimate | Queue result lines; estimate line after first done | PASS; 07_rapid 551,354 B, 01_three_speakers 552,540 B, too-short failed with plain line; estimate "Estimate only: about 46.1 s remaining for 2 file(s), from 1 finished file(s) at about 23.0 s each. Batch runs one file at a time on this machine." |
| Overwrite rule | Re-ran 07_rapid into same folder | PASS wrote "Stacked proof workflow - 07_rapid_interjections (2).mp4", kept first file |
| Workflows header links | Open Asset Library, Open Studio, left nav Workflows | PASS landed on Asset Library, Studio, Workflows respectively |
| Asset Library update | Library tab after runs | PASS 330 -> 333 cards; 3 new external assets provider xen-workflow (label "XEN Workflow"), 1080x1920, 18,000 ms |
| Translate & dub pass | Find speakers, Translate turns, edit turn + Save turn, Captions only, Dub and captions, Save project | PASS on 0.19.0: panel open; Find speakers, Translate turns, Captions only, Dub and captions and Save project clicked; state stayed 2 speakers, 5 turns, 5 translated, SRT 231 B, VTT 229 B, narration WAV 1,728,044 B / 18 s; Save turn was disabled because turn 1 text was unchanged (same as 0.18), recorded as disabled not dead; piperReady was false in this profile view, so no new speech synthesis is claimed |

No dead button found in Home, Tube, Asset Library, Studio or Workflows. Disabled buttons are state-based: keyed provider search with missing key, Save turn with unchanged text, workflow Start batch before media/output are set, Remove only for queued items when stopped, and Cancel/Pause only while running.

## Part 7 - installed 0.20.0 (saved workflow media, cards, trim, Relink)

Date: January 2, 2027. Installed ARM64 app, `Version 0.20.0`. Evidence: `.toolchain/mission-060/check-hta-020.json`, `final-click-020.json`, `workflow-rows.json`, `result.json`, `result3.json`, `click-relink.json`, `source-relink.json`, `assistant-snap-020.json`. Every button below was clicked on the installed app unless the row says read only.

| Page / area | Control | What was clicked or read | Result |
| --- | --- | --- | --- |
| Home | 8 tiles | All 8 tiles clicked, each opened its workspace | PASS; Home version line reads Version 0.20.0 |
| Global nav | 12 destinations | Home, Download, Tube, Post, Projects, Studio, Workflows, Media Library, Asset Library, Assistant, Settings, Help | PASS; each became active and showed its heading (`final-click-020.json`) |
| Tube | 7 tabs | YouTube, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons | PASS; Openverse search "rain" returned 20 results in 286 ms; Freesound shows key line and Search Freesound disabled (key missing) |
| Asset Library | 7 tabs | Library, Openverse, Wikimedia Commons, Pixabay, Pexels, Giphy, Freesound | PASS; Library 337 cards, 307 Add to project; Openverse search 20 results in 211 ms; Freesound key line shown |
| Studio | Save as workflow | Saved `Stacked saved 020` with cards, trim, logo, overlay, music, narration | PASS; notice "Saved media files: 9. Could not be saved: 0." |
| Workflows | Save, Edit, Duplicate, Rename, Delete | Duplicate made `Stacked saved 020 copy`; Rename saved `Temp 020 rename`; Edit opened the settings form and Cancel edit closed it; Delete confirmed and removed the temp copy | PASS; original `Stacked saved 020` stayed, card list back to 2 (`workflow-rows.json`) |
| Workflows | Run on files | Opened `Stacked saved 020` run panel | PASS; 6 slots prefilled (intro-card.png, outro-card.png, logo.png, overlay-banner.png, music-bed.wav, 01-three-speakers-spanish-dub-3.wav), source clip auto-queued, no picking |
| Workflows | Missing file + Relink | Renamed saved intro-card.png, opened run panel, clicked Relink, picked intro-card-moved.png | PASS; one missing line named the file, Start blocked, Relink cleared it, Start enabled, new path persisted |
| Workflows | Missing source clip + Relink source clip | Renamed saved 01_three_speakers.mp4, opened run panel, clicked Relink source clip, picked moved-source.mp4 | PASS; line "Saved source clip is missing: ... Relink it or add another clip.", queue item added, line cleared |
| Workflows | Start batch, Pause, Resume | Started 4-item queue, clicked Pause, waited 2.2 s, clicked Resume | PASS; paused at 10,970 ms / 5 percent with time frozen, resumed and finished 07_rapid and failed 10_too_short |
| Workflows | Cancel one | Clicked row Cancel on queued 02_four_speakers | PASS; "Cancelled before it started." |
| Workflows | Cancel rest | Clicked Cancel rest while 03_five_speakers ran | PASS; 03 cancelled, "No file was kept for this clip.", queue finished, only 2 output files |
| Workflows | Failed-file line | 10_too_short_live.mp4 | PASS; "Failed: Clip is too short: 8.0 s; this workflow needs 18.0 s from the trim range." one space |
| Asset Library | Workflow output titles | Read new cards after runs | PASS; `Stacked saved 020 - 01_three_speakers` and `Stacked saved 020 - 07_rapid_interjections` show the workflow name once; old 0.19 entries still duplicate it |
| Assistant | Chat "what tools do I have" | Invoked via `assistant_chat`, read `assistant_snapshot.pending.say` | PASS captured: "Local tools on this PC: 4 of 6 detected in 6732 ms"; Piper and Whisper missing; transcript stayed pending |

No dead button found in Home, Tube, Asset Library, Studio or Workflows on installed 0.20.0. Disabled controls are state-based: Freesound search with missing key, Start batch before media/output are set or while a saved file is missing, Remove/Cancel only for queued items, Save turn with unchanged text, and Cancel/Pause only while running. x64 0.20.0 was not launched live.

## Part 8 - before and after map for 0.21.0 (nothing removed)

Date: January 2, 2027. Before = installed 0.20.0 layout. After = 0.21.0 layout. Every feature below still exists in 0.21.0. Nothing was removed.

| Page / area | Before 0.20.0 | After 0.21.0 |
| --- | --- | --- |
| Global shell | Header, command bar, Settings, overflow commands, 12 workspace buttons in order Home, Download, Tube, Post, Projects, Studio, Workflows, Media Library, Asset Library, Assistant, Settings, Help | Same header, command bar, Settings, overflow and all 12 workspace buttons, reordered along the work path: Home, Tube, Download, Studio, Workflows, Asset Library, Media Library, Projects, Post, Assistant, Settings, Help. A main path strip is added under the header on every page with Step X of 5 and one Next button. |
| Home | Banner, home nav, account buttons, hero, 8 start tiles, 4-step One-app flow, sponsor slot, features, How it works, Download free, FAQ, footer, all policy/account/legal pages | Same banner, nav, account, hero, all 8 tiles, sponsor, features, How it works, download cards, FAQ, footer and all policy/account/legal pages. The flow is now 5 steps matching the main path: Find media -> Studio -> Captions and audio -> Export -> Library, with the same page links. |
| Tube | 7 tabs YouTube, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons; YouTube search, paste link, player, categories, send to Download; outside media search, preview, Download, Send to library, Add to project, Send to Studio | Same 7 tabs and all YouTube and outside media controls. Tabs now use the one shared source-tab component and style. Provider order and names match Asset Library. Result cards are the shared OutsideMedia card in both pages. Buttons use the same words: Download, Send to library, Send to Studio. |
| Download | Single link, Batch links, playlist preview, output modes, resolution, folder, clipboard paste, queue, Start/resume, Pause queue, Cancel queued/Cancel, Retry, Remove, completed history, Open file, Show in folder, Edit in Studio | All kept. The job button now reads Download on every page; audio/video wording is in its title. Journey strip marks Step 1. |
| Studio | Preview, Timeline, Trim, Clip sequence, Inspector, Production format, Smart reframe, Clip finder, Highlight finder, Transcription, Captions track, Styled captions, Translate and dub, Audio tracks, Voice Studio, Title, Transition, Overlay layers, Logo, Cleanup (crop/redaction), Thumbnail, Intro & outro, Export check, Export MP4, Save, Save As, Save as workflow, Save portable package, Save as template, Media information | All kept. Controls are grouped in seven numbered panels in work order: 1 Source (Timeline, Preview, Clip sequence, Inspector), 2 Trim, 3 Frame and shape (Production format, Smart reframe, Cleanup crop/redaction), 4 Look (Transitions, Overlays, Logo, Intro and outro), 5 Text and captions (Title, Captions track, Styled captions), 6 Audio and music (Audio tracks, Translate and dub), 7 Export (platform check and Export MP4). Advanced controls sit in one More options fold: Thumbnail, Clip finder, Highlight finder, Transcription, Voice Studio. More options opens by itself when one of those values changes. Header project commands, workflow dialog, templates and shared project strip stay. |
| Asset Library | Summary, 7 tabs Library, Openverse, Wikimedia, Pixabay, Pexels, Giphy, Freesound; shared project strip; action preview with Undo; asset grid categories/search, Preview, Add to project, Send actions, Save a copy, Show in folder; tool cards; OutsideMedia provider panel; licence footnote | All kept. Tabs now use the shared source-tab component in the same order as Tube providers: Library, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons. Send actions read Send to Studio (with the role after a dot when there are two); Save a copy reads Download. Empty search copy now says what to do first. |
| Media Library | Folders, search and filters, stats, media cards, preview details, card actions, Relink, empty folder message | All kept. Card actions use the shared words Send to Studio, Download and Relink. Empty message tells the user to add a folder first. |
| Workflows | Saved workflow cards, saved media list, Save, Edit, Duplicate, Rename, Delete, Run on files, missing/Relink, Relink source clip, queue, Pause, Resume, Cancel one, Cancel rest, output folder, estimate | Unchanged from 0.20.0; journey strip marks Step 2 as production support. |
| Projects | Templates, new/open/import, custom templates | Unchanged. |
| Post | Platform drafts, saved pages, preview, post queue, exports | Unchanged; journey strip marks Step 5. |
| Assistant | Chat, Job Log, AI tabs, composer, attachments, preview card, tools check, connector settings | All kept. A pending reply now also appears as a normal assistant message in the chat list with one plain pending line. Errors show one plain failed line in the list. |
| Settings / Help / Admin / policy pages | All settings sections, key rows, tools, updates, help, notices, account, legal pages | Unchanged. |
| Main actions across pages | Download, Send to Studio, Send to library, Relink, Save had different names in places (Save a copy, Use as.../Add as clip, Locate source/audio/logo/image, Save project, Download video) | Same words now used for the same action: Download, Send to Studio, Send to library, Relink, Save. Result card buttons stay in the fixed order Preview, Add to project, Send to Studio, Download, Show in folder, shown in the same right-hand action row of each card. Page top-right still holds the page primary action (Studio Save and Export, Download folder, Asset Library summary). |

## Part 9 - installed 0.21.0 global click check in the new order

Date: January 2, 2027. Installed ARM64 app, `Version 0.21.0`. Evidence: `.toolchain/mission-061/journey-021.json`, `check-hta-021.json`, `workflow-rows.json`, `studio-import.json`, `expo.json`, `result.json` (workflow run), `live.log`. Rows list what was clicked on 0.21.0. Rows marked "0.20.0 live, unchanged" were clicked in Part 7 and their handlers were not changed in 0.21.0.

| Page / area | Control or tab | What happened on 0.21.0 | Result |
| --- | --- | --- | --- |
| Global header | Nav 12 workspaces in new order | Clicked Home, Tube, Download, Studio, Workflows, Asset Library, Media Library, Projects, Post, Assistant, Settings, Help | PASS; each became active and showed its heading |
| Global header | Main path strip | Read Step X of 5 on every page; clicked steps 1 to 5 and Next from Tube to Studio to Captions and audio | PASS; Step 1 Tube, Step 2 Studio, Step 3 Studio captions and audio, Step 4 Studio Export, Step 5 Asset Library; Next matched each step |
| Home | 8 start tiles | Clicked all 8 tiles | PASS; landed Tube, Asset Library, Studio, Assistant, Studio dub, Studio captions, Settings Tools, Settings |
| Home | 5-step flow | Clicked steps 1 to 5 | PASS; landed Tube, Studio, Studio captions, Studio Export, Asset Library; flow shows Step X of 5 |
| Tube | 7 tabs in new shared strip | Clicked YouTube, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons | PASS; active tab changed each time; 7 visible tabs; Freesound Search disabled with its key line; other provider searches enabled |
| Tube | Openverse search and result card | Typed "rain", clicked Search Openverse | PASS; 20 results in 394 ms; result buttons Preview, Download, Send to library in the same order as Asset Library |
| Asset Library | 7 tabs in new shared strip | Clicked Library, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons | PASS; active tab changed each time; Library 338 cards, 308 Add to project; Freesound key line shown |
| Asset Library | Openverse search and result card | Typed "rain", clicked Search Openverse | PASS; 20 results in 168 ms; same result buttons as Tube |
| Asset Library | Asset card actions | Read visible action buttons on Library cards: Preview, Add to project, Send to Studio, Download, Show in folder | PASS present; action handlers are the 0.20.0 live-tested handlers, labels changed only |
| Download | Single link, Batch links, queue and history controls | Page opened in new nav order; buttons present with label Download | Present; handler code unchanged from 0.20.0 live rows in Part 7; not every Download button re-clicked in 0.21.0 |
| Studio | 7 group headings | Read in DOM order after project import | PASS; Source, Trim, Frame and shape, Look, Text and captions, Audio and music, Export |
| Studio | More options button | Clicked More options, then Hide more options; imported project auto-opened the fold | PASS; body appeared on click; auto-opened when clips changed; Thumbnail, Clip finder, Highlight finder, Transcription, Voice Studio inside |
| Studio | Source step: Relink source video, Open project, New project, Import video | Opened project, tried Relink source on a changed copy, then New project, Import video, picked `01_three_speakers.mp4` | PASS for Open, New, Import; Relink correctly refused a file whose project identity differs; Studio relink of the same moved fixture was live-tested in 0.20.0 Part 7 |
| Studio | Trim, Frame and shape, Look, Text and captions, Audio and music controls | Rendered with the imported clip; Trim form, Production format, Cleanup, Transition, Overlay, Logo, Intro and outro, Title, Captions, Audio tracks and Translate and dub present | Present; deeper controls were live-tested in 0.20.0 Part 7 and the components were moved unchanged into the new groups |
| Studio | Export panel button Export MP4 | Clicked the new panel Export MP4 button; save dialog opened; saved | PASS; notice "Verified MP4 saved: XEN clip.mp4 · 0.7 MB."; file 700,164 B, 29.000 s, 29 frames, 1 fps, 320x180, H.264 + AAC stereo 48 kHz |
| Workflows | Saved workflow `Stacked saved 020` card | Clicked Run on files; all 6 saved slots prefilled; saved source auto-queued; chose output folder; clicked Start; waited Done | PASS; output 612,349 B, 20.000 s, 600 frames, 30 fps, 1080x1920, H.264 + AAC stereo 48 kHz; no media picking |
| Workflows | Duplicate, Rename, Save name, Edit, Cancel edit, Delete, Delete workflow | Clicked on a copy of `Stacked saved 020`; Duplicate made `Stacked saved 020 copy`; Rename saved `Temp 020 rename`; Edit opened settings; Cancel edit closed; Delete removed copy | PASS; original card stayed, list back to 2 cards |
| Workflows | Pause, Resume, Cancel one, Cancel rest, Relink, Relink source clip | Unchanged from 0.20.0; rows in Part 7 | PASS in 0.20.0 live run; handlers untouched in 0.21.0 |
| Assistant | Chat "what tools do I have" | Invoked via assistant_chat and opened Assistant | PASS; pending message appeared as a normal chat message: "I checked the local tools on this PC. Local tools on this PC: 4 of 6 detected in 6732 ms." with one pending line; cancelled after check |
| Media Library, Projects, Post, Settings, Help, Admin | Pages, tabs and controls | Opened Media Library, Projects, Post, Settings, Help; read headings and existing controls | Present; handlers unchanged from 0.20.0. Admin is hidden for this local profile |

No dead button found in the 0.21.0 checks. Disabled controls are state-based: Freesound search with missing key, Export while a project has no source, Relink source with a file that does not match the project identity, Cancel/Pause only while running, and Start batch before output and media are ready. Studio export of a fresh project kept the dialog default file name `XEN clip.mp4`; the proof copy was moved to `.toolchain/mission-061/output/Studio 021 export.mp4`. x64 0.21.0 was not launched live.
