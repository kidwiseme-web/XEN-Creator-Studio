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
