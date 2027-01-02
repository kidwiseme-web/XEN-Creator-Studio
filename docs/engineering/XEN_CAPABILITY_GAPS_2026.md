# XEN capability review and next upgrades

Date: December 31, 2026. Scope: XEN Creator Studio 0.1.46.

## Download check

- YouTube public video (`Me at the zoo`): analyzed in the app and downloaded as WebM with verified output.
- Other public website (`interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4`): analyzed and downloaded as MP4 in the app.
- YouTube downloads use yt-dlp with the bundled Deno solver. Other websites use yt-dlp extractors or the generic extractor. Some sites need a sign-in cookies file or block cloud and proxy addresses. Vimeo returned "web client only works when logged-in" in the check. This is a site rule, not an XEN limit.

## What the market offers (research summary)

| Group | Examples | Strengths beyond XEN |
| --- | --- | --- |
| Editing | CapCut, Canva Video, Clipchamp | Templates, stock media, effects, background removal, AI help |
| Transcript editing | Descript | Edit video by editing words, remove filler words, shared projects |
| Repurposing | Opus Clip, VEED, Riverside | AI clip finding, short clips, reframing, calendars, publishing |
| Distribution | Buffer, Later, Metricool, Publer, Repurpose.io | Cross-account calendar, direct or assisted publishing, captions, analytics |
| Download tools | 4K Video Downloader, Stacher | Simple download GUIs; yt-dlp core is similar or wider |

XEN already has local downloads, a real timeline Studio, production format presets, safe-area guides, templates, captions and transcript tools, voice tools, portable project packages, redaction, watermark and Post helpers. Its main advantages are local-first privacy, no account needed, and one app from download to edit to post.

## What XEN was missing and what this build adds

Closed in 0.1.42:
- Separate caption, hashtag and thumbnail draft for each platform. Before, one draft was shared across platforms.
- Local post queue with saved per-platform posts, destination, thumbnail, optional reminder time, due notice, load, copy, open upload page, mark as posted and remove.
- Tools check: license-free local stock is not added on purpose; XEN does not fetch extra media on its own.

Closed in 0.1.43:
- Post video check: choose an exported video and XEN reads its shape, length, file size and codecs with FFprobe, then checks it against common limits for YouTube, TikTok, Instagram Reels, Facebook, Threads, X, Snapchat Spotlight and LinkedIn. It shows fit or check notes per platform. Phone rotation is respected.
- Thumbnail title overlay and feed previews: draw a title on the thumbnail (bottom, center or top; yellow or white), see it at YouTube feed sizes (360 × 203 and 168 × 94), and save the result as a new PNG.
- Transcript tools: search the transcript, jump the preview to a segment, copy the transcript, copy it without filler words, and remove common filler words or sounds from the transcript text before adding captions. This changes caption text only; it does not cut the video.
- Research update (December 2026): tools such as Descript, VEED, Opus Clip and Riverside lead with transcript-based editing, automatic clip finding, filler and pause removal, auto-reframing, captions and scheduling. XEN now covers transcript search, cleaner transcript text and platform packaging locally, without an account or cloud upload.

Closed in 0.1.44:
- Studio clip finder: mark up to 12 named highlight ranges in the selected clip (typed times or Start/End at playhead), pick vertical, square and wide formats, choose an output folder, and get one verified MP4 per range and format. Ranges stay saved per project name. Existing files are never replaced. Clips use the selected clip's picture and sound only; captions, music, text and logo overlays are not added.

Closed in 0.1.45:
- Transcript actions in Studio: search the transcript and jump to a phrase, tick a text range of segments and cut it from the video, send a text range to Clip finder, remove filler words from the video, and remove long pauses from the video with audio silence detection (pause length 0.5–2.0 s, keeps 0.2 s of quiet on each side). Cuts are frame-snapped, join the remaining parts, and one Undo restores a cut. Captions and audio tracks become stale after a cut. Cut actions need a transcript that maps to the selected clip; production-audio transcripts cannot cut the video.

Closed in 0.1.46:
- Per-platform export checks before export and in Post: Studio has an Export check panel for the chosen platform (planned aspect and resolution from the Production format, duration, and an estimated file size). Export MP4 stops with a warning and an Export anyway step when the chosen platform does not fit. Post marks the chosen platform in the video check list and shows the warning (or fit note) for the chosen platform in the write-post column. Warnings cover aspect, duration and file size. The Studio file size is an estimate; Post checks the real exported file.

Still open, in priority order:
1. Save title and description separately from captions for each platform.
2. Direct publishing connectors, only after demand is proven.
3. Clip finder extras: music, text or logo overlays on highlight clips, and adding the project caption track inside Clip finder. Automatic highlight suggestions are done in 0.3.0 (see Gap A below). Styled animated captions with SRT and VTT on a clip range are done in 0.4.0 (see Gap C below).
4. Assistant extras: download file name and size before the download, clip names when a split follows a download, a live real-account Facebook publish test, and preview for the direct connector Run tool (all other assistant actions are previewed and logged; see Gap D below).

## Direct upload connectors and limits

| Platform | Route | Limits to expect |
| --- | --- | --- |
| YouTube | YouTube Data API `videos.insert` | OAuth, Google Cloud project, default quota about 100 uploads per day; more needs an audit |
| TikTok | Content Posting API | OAuth; unaudited clients are private-only and limited to 5 users per 24 hours; an audit is needed |
| Instagram | Meta Content Publishing API | Professional accounts only; about 50 posts per 24 hours; Meta app review |
| Facebook Reels | Meta Reels Publishing API | Pages only, not personal profiles; app review; about 30 posts per 24 hours |
| X | X API media upload and post create | OAuth; video limits depend on the account level |
| LinkedIn | Posts and Videos API | OAuth; `w_member_social` or `w_organization_social`; app permissions |
| Snapchat | Public Profile API | Allowlist only; Stories and Spotlights, with an approval step |

Recommendation: keep browser-assisted upload with prepared text and files as the default. Add direct publishing first for YouTube and one Meta destination only if users ask for it. Each connector needs its own OAuth app, token storage, upload status handling and policy upkeep.

## Sources

- YouTube quota and compliance audits: https://developers.google.com/youtube/data/guides/quota_and_compliance_audits
- TikTok Content Posting API: https://developers.tiktok.com/products/content-posting-api
- Instagram content publishing: https://developers.facebook.com/documentation/instagram-platform/content-publishing
- Facebook Reels publishing: https://developers.facebook.com/documentation/video-api/guides/reels-publishing
- X media upload: https://docs.x.com/x-api/media/introduction
- LinkedIn posts API: https://learn.microsoft.com/en-us/linkedin/marketing/community-management/shares/posts-api
- Snap Public Profile API: https://developers.snap.com/marketing-api/Public-Profile-API/GetStarted
- Later scheduler: https://later.com/social-media-scheduler
- Descript features: https://www.descript.com/features
- Opus Clip calendar: https://www.opus.pro/calendar
- VEED Clips: https://support.veed.io/en/articles/11652474-how-to-use-our-clips-feature
- Riverside editor overview: https://support.riverside.com/hc/en-us/articles/16673658517277-Riverside-editor-Overview
- X media limits: https://docs.x.com/x-api/media/quickstart/best-practices
- TikTok media requirements: https://developers.tiktok.com/docs/en/content-posting-api-media-requirements
- LinkedIn video requirements: https://www.linkedin.com/help/linkedin/answer/a7174587
- Social video specs 2026: https://hellorecast.com/resources/social-media-video-specs
- Social video length limits 2026: https://postmovo.com/blog/social-media-video-length-limits

## Gap A: auto highlight suggestions — done in 0.3.0

DONE (January 1, 2027). XEN 0.3.0 adds the Auto highlight finder in Studio, next to Clip finder. It reads the local transcript from the Whisper pack and the audio energy of the selected clip (FFmpeg streams one-second RMS levels; the whole audio is never loaded in memory). Each candidate range of 15 to 60 seconds is scored out of 100: length (15 points), speech density (30), sentence start and end (20), average loudness (20) and optional keyword match (15). The top 10 non-overlapping picks show start and end time, score out of 100, the first line of speech and a plain reason. Play preview jumps to the pick and plays it. Accept adds the pick to Clip finder as an editable range, and it exports vertical, square or wide like a manual range. Progress and Cancel are shown. Missing transcripts are reported in plain words with a Make transcript button. Empty runs say why: no transcript, too short, no speech or keyword not found. Whisper sound markers such as [BLANK_AUDIO] and [MUSIC] are ignored as no speech. Each run writes an admin audit entry.

Run numbers on the installed 0.3.0 app (KIDWISE ASL SIGNING A-Z.mp4, 3:15.3, 195.3 s, in Downloads): 9 recognition windows, 6 picks (fewer than 10 because the 3:15 clip has 6 non-overlapping scored moments). Scores and ranges: #1 99/100 1:23.1 to 1:46.0 (22.9 s); #2 98/100 0:00.0 to 0:21.0 (21.0 s); #3 98/100 0:18.3 to 0:48.0 (29.7 s); #4 98/100 0:42.7 to 1:17.0 (34.3 s); #5 98/100 1:46.0 to 2:29.0 (43.0 s); #6 98/100 2:22.0 to 2:59.0 (37.0 s). Play preview jumped to 1:23.1 and played; Accept added 1:23.1 to 1:46.0 to Clip finder; export made one vertical MP4 (1080x1920, 22.93 s, h264 + AAC, mean volume -13.0 dB). A keyword run with "zebra" reported no match with 0 picks. The admin audit log recorded the run: action `studio highlights`, actor `studio (local user)`, detail "Found 6 pick(s) for KIDWISE ASL SIGNING A-Z.mp4 (top score 99 of 100, 83100 to 106000 ms)." On a silent 6:41 screen recording the earlier 0.3.0 candidate made 8 fake picks from `[BLANK_AUDIO]` markers; the scoring now ignores sound markers and reports no speech (covered by a unit test).

Still open for highlights: applying captions, music, text or logo overlays to highlight clips; automatic suggestions without a transcript; persisting the transcript between sessions; and handling sources longer than one hour or previews over 48 MiB.

## Gap C: animated captions and subtitle files — done in 0.4.0

DONE (January 1, 2027). XEN 0.4.0 adds the Caption styles panel in Studio between Auto highlight finder and Clip finder. Presets are TikTok, Reels, Shorts and broadcast. Motion is word by word or phrase pop-in with a short fade or pop. Look controls are font size, bold, text colour, outline or box, position (top, middle, bottom) and safe margins in percent of the frame. A comma-separated keyword list and keyword colour paint matching words; matching ignores capital letters and punctuation, and an empty list turns keyword colour off with a plain message. Timings come from the local Whisper transcript: word timestamps when present, otherwise phrase timings spread over the words. The captions show live over the Studio player before export using the same cues as export. Export burns the captions into the MP4 at vertical, square or wide size and saves SRT and VTT files from the same cues; subtitle times start at 00:00 of the clip range. Missing transcripts get one message and a Make transcript button. Each export writes an admin audit entry `studio captions`.

Run numbers on the installed 0.4.0 app (KIDWISE ASL SIGNING A-Z.mp4, 3:15.3, 195.3 s): transcript 9 windows, 149 cues; the Whisper tiny.en pack gave no word timestamps, so phrase timings were used. Preview at 83.6 s: TikTok word "the" at 18.78 px with outline, bottom 57.2 px, pop; Reels phrase "This is the sign" at 15.89 px on a dark box, bottom 62.4 px, fade; Shorts word "sign" at 20.70 px in the middle, outline, pop; Broadcast phrase at 11.56 px weight 500 on a dark box, bottom 20.8 px, fade. Keyword "letter, sign" with colour #00ff00 painted " letter" green in "for the letter L." at 83.94 s; empty list showed "Keyword colour is off. Add one or more keywords to use it." Export of range 1:20.0 to 1:32.0 (12.0 s) with Reels and vertical only: before clip (no style) 1,024,848 bytes; captioned clip 1,106,323 bytes (1080x1920, 30 fps, h264 + AAC, 12.000 s), SRT 459 bytes and VTT 449 bytes with 9 matching cues starting at 00:00:03.100 (source 83.1 s) and ending at 00:00:12.000. Frame at 4.2 s: changed caption box (334, 1404) to (742, 1447), inside the 24% safe margins (left 30.9%, right 31.2%, bottom 24.6%), 2,347 keyword green pixels after and 0 before. Bundled ffmpeg read both subtitle files with exit 0. Native ARM64 tests: 116 passed, 0 failed, 49 ignored (9 new caption tests).

Still open for captions: word-level timestamps from the bundled Whisper pack; preview over the exact letterboxed video area; importing SRT/VTT into the styled caption panel; word-level cues inside SRT and VTT when word-by-word motion is used; and applying captions, music, text or logo overlays inside Clip finder.

## Gap D: assistant safety pass — done in 0.5.0

DONE (January 1, 2027). XEN 0.5.0 adds a dry-run preview, undo and a local job log to the Assistant. Before any assistant action runs (download, split to reels, open upload page, open folder, connector call, prepare Facebook post, Send to Post, Run connector tool), the Assistant panel shows a plain preview: input, output folder, every output file name (or a plain note when the site sets the name), file count, length or size estimate when cheap, and whether undo is possible. Actions run only after Continue; Cancel leaves files, conversation and logs untouched. Every finished job that created files can be undone from the chat result and from the Job log after one confirm; undo removes only the files that job created, removes its output folder only when empty, marks the job line and writes an `assistant undo` audit entry. Downloads, Post sends, browser and folder opens and connector calls are marked as not undoable in the preview and the log. The Job log tab lists time, prompt, action, inputs, outputs and result for every job, newest first, keeps the latest 100, opens the output folder from a job line, and has a Clear button. Success is recorded only when the engine command returned success; failures show the reason and a Next step. The planner stays local and offline; no paid service was added; no capability was removed.

Run numbers on the installed ARM64 0.5.0 app: test clip `test-source.mp4` (12.0 s cut from `KIDWISE ASL SIGNING A-Z.mp4`). Preview for "Split ... into 2 reels titled Safety Test" listed output folder `Downloads\XEN Assistant\Safety-Test-8447`, two exact MP4 names, file count 2, estimate "2 clip(s) · total length about 0:12.0 · file size not estimated.", undo allowed; no folder and no job existed before Continue. Cancel restored the prompt and left 0 files and 2 jobs unchanged. Continue for "Final Check" created 478,057-byte and 270,271-byte clips (both 1080x1920, 30 fps, h264 + AAC, 6.000 s). Undo from the chat result and from the job log removed both files and the empty output folder, left the pre-existing `Zoo-Reel-9f02` folder alone, and wrote audit entries `assistant undo`. A forced missing-input split showed "This will fail: The input video was not found..." in the preview, failed for real, and appeared in the Job log as Failed with "The input video was not found. Give a full local file path. Next step: Check that the input video exists on this PC, then send the request again."; the log listed both jobs. Clear job log needed a confirm, emptied the list and wrote `assistant clear jobs`. Download preview showed the folder, the unknown-name note and "A download cannot be undone."; Send to Post preview showed the draft target, no file changes and "A Post send cannot be undone." Native ARM64 tests: 119 passed, 0 failed, 49 ignored (3 new tests for preview builder, undo file list and job log). One x64 and ARM64 build each were produced; the x64 build was not run.

Still open for the assistant: the file name, size and length of a download before it runs; clip names for a split that follows a download in the same request; a live Chromium publish run against a real Facebook account; live testing of the direct connector Run tool preview; and square or wide split formats live. Each preview handles one pending plan; a new request replaces an older pending preview.

## Gap E: smart reframe — done in 0.6.0

DONE (January 1, 2027). XEN 0.6.0 adds Smart reframe for vertical (9:16) and square (1:1) Studio exports and Clip finder ranges. The clip is analyzed locally with the bundled FFmpeg only: frames are sampled at 2 per second on a fixed grid (120 samples per minute), and each sample gets a subject center from a motion, skin-tone and detail weighted centroid (no face detector is included because the bundled FFmpeg has no facedetect or saliency filter, and no face model was added so there is no new download or dependency). Centers are smoothed into one path (median of 3, exponential smoothing, dead zone, step limit), rounded to even pixels and clamped inside the source bounds at every sample. Vertical and square exports use a moving crop window that fills the frame with no black bars; wide and all Smart reframe off exports keep the old scale-and-pad filter. The Studio panel shows Smart reframe on/off, a plain line with sample count and time estimate, a progress phase and Cancel; the single-clip preview shows a thin crop guide; each export audit line says whether smart reframe ran with its numbers.

Run numbers on the installed ARM64 0.6.0 app (test clips 12.0 s, 1072x720): 24 samples = 120 per minute; analysis 1.0-1.5 s = 5.0-7.5 s per minute of source (FFmpeg decode-only 0.38 s = 1.9 s per minute). Real clip `test-source.mp4`: vertical crop center (528,360) to (514,360), movement 2.5 px/s, 0 frames clamped, subject inside crop in 24/24 samples; square crop center unchanged at (528,360), 0.0 px/s, inside 24/24. Moving-target clip (`moving-subject.mp4`): crop center (208,360) to (774,360), 47.2 px/s, 0 frames clamped, inside 24/24; exported 1080x1920 output kept the full 280x300 skin-tone subject in frame at 0, 6 and 11.5 s (skin centroid x 516, 596, 592; near-black 0.0%). Wide export stayed 1920x1080 with audit `smart reframe: off (wide stays unchanged)`. Cancel stopped a 195.3 s analysis in 544 ms. Native ARM64 tests: 125 passed, 0 failed, 49 ignored (6 new reframe tests).

Still open for smart reframe: face detection (a small optional face model would add download size and needs a separate approval step; no size is paid now because none is added), wiring smart reframe into Styled captions export, Assistant reels and the composition preview, live Clip finder testing, x64 runtime test, and visual polish of the crop guide.

## Release 0.2.0 (January 1, 2027)

Version 0.2.0 is public at tag `v0.2.0` on `kidwiseme-web/XEN-Creator-Studio`. It adds assistant Facebook Page Reels posting through Chromium with one confirmation per reel, admin console guards (native admin checks for signed-in admin accounts, device account transfer and password-confirmed local reset), and the second admin email. It also includes the 330-item bundled asset library and the Attorney Review Checklist and local privacy tracker.

Known limits in 0.2.0: live Facebook publishing was not tested with a real account, and Facebook's page selectors may need work. A Netscape `cookies.txt` file is needed in Settings. The built-in planner is rule-based. There is no undo or dry run for Facebook posting. One device account per PC. Windows only. Legal pages are drafts not reviewed by an attorney.

Still open for Facebook posting: a live test with a real Facebook account and Page, selector upkeep, and a dry-run or undo option if users ask for it.

## Release 0.7.0 continuity — the Tube, stage 1

XEN Creator Studio 0.7.0 adds a Tube tab in the side panel (`src/Tube.tsx`, `src-tauri/src/tube.rs`) for watching YouTube inside XEN and sending results straight to the normal downloader. It has a search box and nine category tabs in order: Music, Videos, Gaming, News, Sports, Podcasts, Learning, Shorts, Movies. Most-popular tabs use fixed YouTube category ids via `videos.list?chart=mostPopular&videoCategoryId=` (Music 10, Videos 22, Gaming 20, News 25, Sports 17, Learning 27, Movies 30). Podcasts (`podcast`, long) and Shorts (`#shorts`, short) use `search.list` and say so plainly because YouTube has no most-popular podcast or Shorts category in the Data API. YouTube's private home feed is not copied or faked.

Search and category browsing use the free YouTube Data API v3 with a key pasted in Settings and stored with Windows DPAPI protection in the assistant secret map (`tube-youtube-api-key`); it is never printed, never shown unmasked and redacted from API errors. Quota: `search.list` has its own 100 calls/day bucket; all other calls share 10,000 units/day; both reset at midnight US Pacific. A search page (12 results) costs 1 search call + 1 quota unit; a category page costs 1 quota unit; Podcasts/Shorts search tabs cost 1 search call + 1 quota unit. The panel shows search calls left today, units left and reset time; the local ledger is `tube-v1/quota.json`.

The grid shows thumbnail, title, channel, view count, published date and length, with Previous/Next paging. Clicking a result plays it in YouTube's IFrame player beside the grid; UI says playback is the YouTube player and watching downloads nothing. Results that cannot be embedded (or are non-public/missing status) still appear with watching disabled and download still offered. Player errors and API errors use plain words with a next step. "Send to download" on cards and in the player uses the normal Assistant download preview, the normal output folder (`Downloads\XEN Assistant\downloads`) and the normal Job log entry (`Tube: download "..."`). The Paste a link box works without a key: it resolves title, thumbnail and duration with the existing yt-dlp analyze path, plays YouTube links and sends to download. With no key the Tube opens a plain setup panel with what the key is for, that it is free and needs no billing, 3 Google Cloud steps, a console button and a Settings button, plus the working paste-link box; never blank, never fake results. A plain note says downloads are only for content the user has the right to keep. No paid service, no new cloud dependency and no server of ours were added.

Live numbers on installed ARM64 0.7.0: Tube tab and no-key setup panel (9 tabs, 3 steps, both buttons); pasted link `jNQXAC9IVRw` resolved in 8,700 ms, IFrame PLAYING in 2,569 ms (1,655 ms second run after key removal); Send to download preview 1,283 ms (UI 1,265 ms), Continue 8,186 ms, file `XEN-Me at the zoo-9aaebb5e0404.webm` 474,396 bytes, normal Job log entry `Tube: download "Me at the zoo"` ok true; invalid key saved hidden through Settings, live YouTube API returned key rejected (plain message with Open Settings/Try again) and quota units went 10,000 to 9,999 for one category attempt; no key in DOM, audit or DPAPI file; key removal restored setup and paste path. Native ARM64 tests: 135 passed, 0 failed, 49 ignored (10 new Tube tests). `npx tsc --noEmit` passed. Profile restored to 36-line audit baseline, `tube-v1` removed, test download deleted, app running normally.

Not tested live: successful live search with real results and search latency; successful live category results and category latency; live Podcasts/Shorts/Movies tabs and paging; real player error codes 101/150. No real YouTube Data API key was available on this PC at build time; those paths rest on unit tests and the live invalid-key API check. x64 was built and packaged but not run.

Still open after 0.7.0: a small face model for Smart reframe (no face detector is bundled, no model was added); Smart reframe is not yet wired into the Styled captions export, Assistant reels or the composition preview; Gap D audio cleanup remains open.

## Release 0.8.0 continuity — Smart reframe in every export path

XEN Creator Studio 0.8.0 completes Smart reframe wiring across the export paths that 0.7.0 left open. One saved setting (`Settings.smart_reframe`, commands `smart_reframe_get`/`smart_reframe_set`) and one shared crop/audit implementation (`src-tauri/src/studio_reframe.rs`: `analyze_file`, `filter_for`, `audit_note`, `summary`, `clamped_range_us`) now drive Studio export, Styled captions export, Clip finder and Assistant reels. Styled captions analyze each vertical/square preset and append the shared audit phrase; wide and off keep the old scale-and-pad filter and audit line. Assistant previews name the setting (`Smart reframe: on (subject follows, N samples at 2 per second).`). Composition preview shows the shared crop guide and a one-line note that the export will follow the subject. No face model or new dependency was added.

Live numbers on installed ARM64 0.8.0, input `moving-subject.mp4` (1280x720, 13.0 s, 193,566 bytes; shared analysis 26 samples, crop center (208,360) to (1038,360), 63.9 px/s, 0 frames clamped, subject inside 26/26 samples): Styled captions vertical 1080x1920, 437,422 bytes, 13.0 s, near-black 0.194% average, caption text x 388-689 y 1433-1497 inside the 22% safe margin, export wall 16,497 ms, audit detail 439 chars with full smart reframe stats; Assistant preview named 26 samples, two 6.5 s vertical reels 121,240 + 100,570 bytes at 1080x1920, near-black 0.0%, wall 8,966 ms, audit `smart reframe: ran for vertical (2 clip(s), 26 samples ...)`; Clip finder vertical full range 1080x1920, 297,605 bytes, 13.0 s, near-black 0.0%, wall 15,316 ms, audit full smart reframe stats. Wide Styled captions kept 1920x1080 and the old audit line without a smart phrase; Smart off vertical kept 1080x1920 fit-and-pad (near-black 68.171%) and the old audit line. Native ARM64 tests: 143 passed, 0 failed, 49 ignored (8 new tests). `npx tsc --noEmit` passed. Also fixed live-found 0.7.0 issues: TikTok preset wire name mismatch, full-clip range rounding at 12.999999 s, and audit detail truncation at 400 chars (now 800).

Still open: Tube live search and category results still wait on a valid YouTube Data API v3 key from Frank; gap D audio cleanup is next; a small optional face model was not added; x64 was built and packaged but not run; square and wide live coverage was limited to unit tests plus the wide Styled captions regression.

## Release 0.9.0 continuity - shared action layer, usable assets, shared project state

DONE (January 1, 2027). XEN Creator Studio 0.9.0 starts the structural fix: one Rust action layer (`src-tauri/src/studio_actions.rs`) with one registry of 16 typed actions (10 asset actions plus the 6 existing Assistant actions) and one dispatcher. Each registry entry has an id, plain English title, inputs, outputs, preview flag and undo flag. Asset actions are Preview, Add to project, Use as music, Use as SFX, Use as logo, Use as overlay image, Use as title background, Use as background clip, Add as clip and Save a copy. Project mutations write undo records; file-writing Save a copy uses the verified SHA-256 copy path; every confirmed action writes a normal Assistant job log entry. Shared project state (`project-v1/current.json`) carries name, clips, music/SFX, logo, overlays, captions, transcript and outputs, derived from live Studio state. Studio shows a Shared project state panel with rename; mutations emit `project-state-changed`. The Assistant offline planner resolves an asset by name, tag or id through a small closed intent set ("add <asset> as music", "use <asset> as logo", "put <asset> on this clip", plus SFX/overlay/title background/background). Closed asset intents run before any model call, so they do not wait for Ollama. The full Assistant director remains 0.11.0 work.

Live test on the installed ARM64 0.9.0 app (exe 19,887,104 bytes, SHA-256 `D7CA2A9CFC38EFC0FA875E2A5AC3F4FF68ACD0B8042D7D8A1B65C82407D1A70C`): registry returned 16 actions; catalog returned 330 assets (160 image, 100 audio, 40 video, 30 tool). Imported `moving-subject.mp4`. Assets UI: Preview opened the Preview dialog; Use as music added Click Soft to Studio Music track; Use as logo set Midnight Aurora Gradient (logo linked true in `studio_snapshot`); Use as overlay added Sunset Ember Gradient; Use as title background added Deep Ocean Gradient at 80% opacity role; Add as clip appended Green Screen Video 01; Add to project on audio added Click Deep to Music. Save a copy wrote `Downloads/XEN Assets/sound-effects/sfx-01-click-soft-2.wav` (5,336 bytes), added one output to shared state, and revealed Show in folder. Assistant chat: "add Click Bright as sfx" previewed Use as SFX, Continue added it to Effects track, job log recorded `asset_send_sfx`, Undo removed only that SFX; "use Midnight Aurora Gradient as logo" previewed and set the logo; "put Sunset Ember Gradient on this clip" previewed and added an overlay. Studio's Shared project state panel showed 2 clips, 2 music/SFX, logo, 3 overlays (1 title background + 2 overlays), and 1 output with the saved path. Studio rename changed the shared project name to "0.9.0 Live Project". Two live-found issues were fixed before the final build: Studio's Shared project panel now refreshes when Studio view state changes (for example after import), and Save a copy preview now says 1 file is copied instead of 0 files. `npx tsc --noEmit` passed; native ARM64 tests 146 passed, 0 failed, 49 ignored (3 new studio_actions tests). Final rebuilt ARM64 exe 19,889,152 bytes, SHA-256 `E3B5ECD61FC41A4E39137AB5E8F0585A309EF0FD910BAFF5C19B1B13EA13DC92`, installed from the final setup and smoke-tested: import refreshed the Studio Shared project panel immediately, Save a copy preview reported 1 file, and a closed Assistant asset intent ("use Midnight Aurora Gradient as logo") returned its preview in 313 ms with automatic Ollama selected before any model call.

Before and after numbers:
- Assets with only 2 actions (Save a copy / Show file): 330 before -> 0 after. 300 media assets now have 5-6 real actions each (audio 100: Preview, Add to project, Use as music, Use as SFX, Save a copy [Show in folder after save]; image 160: Preview, Add to project, Use as logo, Use as overlay, Use as title background, Save a copy; video 40: Preview, Add to project, Use as background, Add as clip, Save a copy). 30 tool assets keep one real Open tool action.
- Assets with working use actions: 0 before -> 300 after (all audio, image and video assets).
- Project writes that actually changed Studio state: 0 cross-tab asset writes before -> 7/7 project-writing action types (9/9 live runs) changed live Studio state; 1/1 undo removed its own SFX clip; 1/1 shared rename changed the project name; 1/1 Save a copy wrote and verified a file and recorded its output.
- Dead stub buttons remaining: 2 disabled Home placeholder buttons before -> 0 known dead buttons after. Source scan found only busy/validation disabled states; the two disabled macOS/Linux buttons were replaced with plain status text.

### Tab audit for 0.9.0

| Tab | What works now | Still half wired or missing |
| --- | --- | --- |
| Home | Version 0.9.0, local download links, OS status text; all buttons act or are plain text. | No in-app update check or installer download management; download links are release links, not a live GitHub latest check. |
| Download | Analyze, formats, queue, history, pause/resume, open file and show in folder. | Playlist preview only for explicit YouTube playlists; site cookies/sign-in needed for some sources; scheduling and per-source batch presets missing. |
| Tube | Paste-link watch and Send to download work without a key; 9 category tabs and IFrame player; quota ledger; plain no-key setup. | Live search and category results still need a YouTube Data API v3 key; Podcasts/Shorts use search; no personal YouTube feed or subscriptions. |
| Post | Per-platform drafts with separate title, description and tags saved in shared project state for YouTube, TikTok, Instagram and Facebook (plus Threads, X, Snapchat, LinkedIn captions); registry `post_publish` action with preview, plain not-built warning and no request. | Direct publishing connectors are not built for any platform; no job or undo runs because no request is sent; Facebook browser posting still needs cookies and a live real-account test. |
| Projects | Recent projects, templates, portable project packages, exported artifacts, new/open project. | No cloud sync, multi-user collaboration or automatic backup/restore; package import/export paths are local only. |
| Studio | Imports, timeline, trim/split, audio mix, captions, transcript, highlights, clip finder, reframe, overlays, title background, logo, composition preview and export; shared project state panel with rename; receives asset actions; overlay layer editor (add image/title background, timing, opacity, 9 positions, visible toggle, move up/down, delete) with layer list in `studio_snapshot`; shared overlays/logo/audio bed burned into Clip finder, highlight and styled captions exports. | Auto highlight finder needs clips of 15 to 60 seconds; voice pack remains optional; x64 runtime not tested. |
| Media Library | Local import, collections, tags, thumbnails, search, grid/list; card actions now on the shared action registry: Preview (video and audio), Add to project, kind sends (music/SFX for audio, background/clip for video), Save a copy, Show in folder, plus Undo last action. | No bulk multi-select actions; no duplicate detection or automatic Downloads indexing. |
| Asset Library | 300 media cards with Preview, Add to project, kind use actions, Save a copy and Show in folder; 30 tool cards with Open tool; action preview/confirm/undo/job log; shared project summary. | No multi-select or batch actions; no per-asset user tags/favorites; tool cards intentionally have no Preview/Save copy; Show in folder appears only after a saved copy. |
| Assistant | Chat, closed asset intents through the shared registry, preview/Continue, job log/Undo, 6 existing actions, model picker, connectors, Facebook post setup, Smart reframe setting. | Full Assistant director (chat driving every Studio tool/panel) is 0.11.0; closed asset intents only cover the listed phrases; download filename/size preview unknown for arbitrary sites; clip names after download+split unknown; connector Run tool preview still missing; live real-account Facebook publish not tested; general model planning can still be slow when Ollama is selected. |
| Settings | Account, legal, downloads folder, cookies, keys (DPAPI), admin/feature controls, appearance, diagnostics. | YouTube Data API key is not present on this PC; Facebook cookies/sign-in needed for live posting; some source sign-ins cannot be automated. |
| Help | Static help, legal drafts, account/data and about links; no dead buttons. | Help content is static and not searchable; contextual next-step links depend on the error path that raised them. |
| Admin / Account and Data / Legal Checklist | Local admin console, feature controls, audit log, device account and local data deletion, legal acceptance tracker. | Legal pages are drafts not reviewed by an attorney; account is local-device only; audit log is local; no organization-wide admin. |



## Mission 057 / Release 0.10.0: one layer everywhere (January 1, 2027)

XEN Creator Studio 0.10.0 makes Clip finder, highlight clips and styled captions exports read the shared project state and burn in the same overlays, logo and music/SFX bed as Studio export. It also finishes the overlay layer editor, moves Media Library card actions onto the shared action registry, and adds real per-platform Post drafts in shared project state plus a registry publish action that says plainly when a connector is not built.

What changed:
- Shared export effects: `Session::range_effects(trim)` in `studio.rs` returns `RangeEffects { logo, overlays, mix, overlay_count, audio_count }` shifted to the exported range (clip offset, logo/overlay timing clipped to range, music/SFX placement clipped with fades). `studio_clipfinder.rs` (Clip finder and highlight clips) and `studio_styledcaptions.rs` use those effects in their `Sequence` and append `shared effects: N overlay layer(s), logo: yes/no, N audio clip(s)` to the audit line.
- Overlay layer editor: `studio_sequence.rs` adds `OverlayPosition` (full, center, top-left, top, top-right, bottom-left, bottom, bottom-right), and `Overlay` now stores `start_ms`, `end_ms`, `position`, `enabled` with defaults; export honors enabled, position, timing and opacity. `studio_snapshot` exposes `overlays` with id, kind, text, asset, startMs, endMs, position, ordering, enabled and opacity. Commands `studio_overlay_pick`, `studio_overlay_edit`, `studio_overlay_toggle`, `studio_overlay_move`, `studio_overlay_delete` are registered. New `src/OverlayWorkspace.tsx` gives Add image overlay, Add title background, start/end ms, opacity, 9 positions, visible toggle, Move up/down and Delete. Title background timing and opacity are adjustable and saved in project state (schema_version 2).
- Media Library on the registry: `media_library.rs` adds `ActionTarget`, `Library::action_target`, audio and video preview serving, and `save_action_copy` (Downloads/XEN Assets/media-library with SHA-256 verify). `studio_actions.rs` adds `asset_show_in_folder` and `post_publish` (catalog now 18 actions) and resolves library targets by `libraryId`; `action_preview` and `action_confirm` take `libraryId`/post fields; saved-copy undo uses `UndoOp::RemoveFile`. `MediaLibrary.tsx` cards now use the shared registry actions Preview, kind sends (music/SFX for audio, background/clip for video), Add to project, Save a copy, Show in folder, plus Undo last action; the old direct add path is removed.
- Post drafts and publish preview: `ProjectPostDraft` and `post_drafts` in shared project state with commands `post_drafts_get` and `post_draft_save`; `PostWorkspace.tsx` has separate Title, Description and Tags fields with 500 ms autosave and a save button. `post_publish` preview names the draft and states plainly that the platform connector is not built, sends no request and runs no job; confirm returns that plain error. No live Facebook posting was attempted.
- Version is 0.10.0 in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.lock`, `README.md`, `src/HomePage.tsx` and `.toolchain/mission-055/package.ps1`.

Live tests on the installed ARM64 0.10.0 app (final exe 20,136,448 bytes, SHA-256 `507D1F259620335DC18251992BE5BAAA4FF99ED8185D1459DC8AC385535AAF6AC`):
- Shared effects in exports. Project state: 2 overlays (`title-green.png` titleBackground 1000-5000 ms 55% full; `overlay-red.png` image 0-6000 ms 100% top-left), logo `logo-blue.png` top-right 18% opacity 100, music `speech.wav` at 0-554,998 ms. Clip finder wide export `XEN-moving-subject-highlight-1-widescreen.mp4` (315,045 bytes, 1920x1080, 13.0 s, h264 + AAC 48 kHz stereo) and Styled captions wide export `XEN-moving-subject-Welcome-to-the-moving-captions-widescreen.mp4` (453,444 bytes, 1920x1080, 13.0 s, 8 cues, plus SRT 412 bytes and VTT 404 bytes) both show the same frame checks: base pixel (22,37,57) at t=0.2 s and t=6.0 s; green-tinted pixel (9,88,25) at t=2.0 s; red top-left overlay pixel (253,0,0) at x=110,y=80 t=2.0 s; logo-tinted top-right pixel (0,71,115) at x=1750,y=80 t=2.0 s (blue logo under 55% green title background). Audio check over the first 4 s: correlation with expected source+speech mix 1.0000, correlation of (output - source) with speech.wav 0.9345. Audit lines record `shared effects: 2 overlay layer(s), logo: yes, 1 audio clip(s)` for both `studio clip export` and `studio captions`. Highlight clips use the same Clip finder export command and audit path; Auto highlight finder on the 13 s test clip reported `tooShort` (needs 15-60 seconds), so the live export was driven through the shared Clip finder range export.
- Overlay editor live: added image overlay `overlay-red.png` and title background `title-green.png`; edited image timing 0-6000 ms, position top-left; title background timing 1000-5000 ms, opacity 55%; toggled visible off then on (`[true,false]` then both true); moved layers up/down (ordering swapped); added temporary `logo-blue.png` overlay and deleted it with Delete layer (back to 2). Studio snapshot exposed all 10 fields per layer and the shared project state recorded the final values.
- Media Library live: added `speech.wav`; card buttons were Preview, Use as music, Use as SFX, Add to project, Save a copy, Show in folder. Preview first failed live on audio; fixed with an audio preview branch serving the original file through `xen-preview` with MIME by extension, rebuilt and reinstalled, then Preview returned `Preview ready for speech.wav.` with URL `http://xen-preview.localhost/700103f2-52df-449f-9c57-400bf46a51a8` and no error. Use as music previewed and on Continue added a music entry start 0 end 554,998 ms and `Undo last action` appeared. Save a copy wrote `Downloads/XEN Assets/media-library/speech.wav` (509,950 bytes) and recorded an output; Show in folder reported `Showed speech.wav in File Explorer.`; a second Save a copy wrote `speech-2.wav` and Undo last action removed that copy while keeping the first. The leftover test copy was removed after testing.
- Post live: saved separate drafts for YouTube (`YT 010 title` / `YT 010 description` / `#yt010 #shorts`), TikTok, Instagram and Facebook in shared project state (`project_state_get.postDrafts` returned 4 entries). Preview publish with XEN on each of the four platforms showed the draft and the plain warning `The <Platform> connector is not built in XEN yet. XEN cannot publish to <Platform> and will send no request. Use the draft text with the <Platform> upload page.` No network request, job or undo ran because nothing was published.

Before/after numbers:
- Overlay applications reaching exports: before 1 of 3 paths (Studio export only; 0 of 2 non-Studio paths) -> after 3 of 3 paths (Clip finder, highlight clips via the same Clip finder command, styled captions); verified 2 overlay layers + logo + 1 audio clip in each non-Studio export.
- Overlay layer fields exposed in snapshot: before 0 layers / 0 fields -> after 10 fields per layer (id, kind, text, asset, startMs, endMs, position, ordering, enabled, opacity) with 5 controls (add, reorder, timing edit, toggle, delete); title background opacity fixed at 80% -> adjustable 1-100% (live test 55%), timing fixed -> arbitrary start/end (live 1000-5000 ms).
- Media Library actions on the shared registry: before 0 registry actions (local direct add path only) -> after 6 typed card actions (Preview, Use as music, Use as SFX, Add to project, Save a copy, Show in folder) plus Undo last action; registry catalog 16 -> 18 actions (`asset_show_in_folder`, `post_publish`).
- Post platforms with separate drafts in shared state: before 0 shared drafts -> after 4 platforms (YouTube, TikTok, Instagram, Facebook) with separate title, description and tags (8 platforms total remain selectable).

Tests: `npx tsc --noEmit` passed. Native ARM64 tests: 146 passed, 0 failed, 49 ignored. ARM64 and x64 builds/packages succeeded; x64 was not installed or run. Profile was restored to the 40-line audit baseline after live tests.

Release assets for 0.10.0 (unsigned Windows installers, final rebuilt source):
- ARM64: `XEN-Creator-Studio-0.10.0-windows-arm64.zip` (247,029,644 bytes, SHA-256 `2837BF4F0AE64B1F588D1EC64A199459B916908C67007DBAE54CA5F41CA0ACF1`; portable exe SHA-256 `BF7DDBCFEC202D7EBB4CAE2194DD7AC55C039F82D7EAAA93242C840FF67FD128`), `XEN-Creator-Studio-0.10.0-windows-arm64-setup.exe` (199,079,716 bytes, SHA-256 `1322D1A61CD334129F9E053B661071CF67A0198D93257F260D9A2B933771454A`), `XEN-Creator-Studio-0.10.0-windows-arm64.msi` (247,193,980 bytes, SHA-256 `7FF8168DA5AE478C048DE4996DB73D5CFE2747AF88CC275577C2EE4441777ADB`).
- x64: `XEN-Creator-Studio-0.10.0-windows-x64.zip` (295,778,847 bytes, SHA-256 `D64EE43D33732AC3C1EC129FC29790A482125C26A1C88F52AF3EB2B85AA03A5F`; portable exe SHA-256 `287C010206B9A99462E0697FD6616B13ED97DD010D7D7DABEBC6773EEF1DBF45`), `XEN-Creator-Studio-0.10.0-windows-x64-setup.exe` (239,029,948 bytes, SHA-256 `A4B2F9B78F5DB85614B4B71685FC3956408728939000C7CB4FBF2783A7338792`), `XEN-Creator-Studio-0.10.0-windows-x64.msi` (295,592,316 bytes, SHA-256 `3A945586D937C76212852DE001EEB00A502D595F22D218404BB3C0C1DD583880`). x64 was built and packaged but not run.

Release assets for 0.9.0 (unsigned): ARM64 zip 246,941,649 bytes SHA-256 `494A8338811679F256658E07D1E569B0F0B0E005529D6994056CCBB4A21E01FC`; setup 198,942,821 bytes SHA-256 `2A50227C75DB5AA3155334552EB291DB7189CCD5265E66207B45477FADDB7CE3`; MSI 247,103,868 bytes SHA-256 `8E2C0105257410E4F330C7B3F6F5CFBFEAFD87945FF7DDF04574CF0B26DC2289`. x64 zip 295,709,454 bytes SHA-256 `C22A59E73042E59CD3323D22AECCAE8181C29255246F8CC3DFA55350B5104630`; setup 238,956,341 bytes SHA-256 `2C72E769A2AE2F91FC5E74CEEF826A9C7F18F9C23EDA311B33165E86669B2E16`; MSI 295,522,684 bytes SHA-256 `2CAD2B2D0E1B2611D944C7AC7E2BEBB11DB5DFF91F2CCAB20F294078F5CFC246`. x64 was built and packaged but not run.


## Mission 058 / Release 0.11.0: one command bar, one assistant, one action layer (January 1, 2027)

XEN Creator Studio 0.11.0 puts Ctrl+K command bar and the Assistant on the same 18-action registry. The command bar needs no AI; the offline Assistant planner reaches all 18 registry actions, previews multi-step plans as one card, runs them in order with a job entry per step, undoes the whole run once, and rolls back earlier steps when a later step fails.

What changed:
- Command bar: `src/CommandBar.tsx` is mounted globally from the shell header (`src/main.tsx`) with visible `Command bar Ctrl+K` hint and Help shortcut line. Ctrl+K toggles the modal, Escape closes it, one search filters id/title/description/group/input names/tags. `action_registry` lists the 18 actions; `command_inputs` returns editable fields with defaults; `command_preview` builds a stored preview; `command_confirm` executes, logs a job, records outputs and returns the job id; `assistant_undo_job` undoes. Errors and engine outcomes are shown as returned; the bar never invents an action.
- Registry: `studio_actions.rs` `ActionSpec` gained `tags`; `RegistryInput`/`RegistryCall`, `command_inputs`, `registry_preview`, `dispatch_registry_call`, `resolve_registry_target` and `is_project_asset_action` unify asset, Media Library and post actions. `assistant.rs` adds `PlanAction::Registry`/`PreparedAction::Registry`, `command_*` endpoints, and `plan_action_for_registry` for download/create_reels/open_browser/open_folder/mcp_call/publish_facebook. `create_reels` adds optional `title`, `formats`, `captions`, `output_folder`; captions burn Studio caption cues with ffmpeg ASS (`write_command_captions_ass`).
- Offline planner and runs: `local_registry_plan` runs before the older local planner and model; full-registry phrase coverage lives there. `continue_impl` writes per-step job entries and groups successful multi-step runs in `assistant-v1/runs.json`; `assistant_undo_job` reverses every job in the group in reverse order. On a failed multi-step, `continue_impl` stops, rolls back prior steps in reverse, marks them rolled back, logs the failing step with step number/title and next step, and saves no run group.
- Version is 0.11.0 in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.lock`, `README.md`, `src/HomePage.tsx` and `.toolchain/mission-055/package.ps1`.

Live facts on the installed ARM64 0.11.0 app:
- Command bar: Ctrl+K opened the modal with focus in search; list showed `18 of 18 registry actions`; header hint `Command bar Ctrl + K`; filters: id `asset_save_copy` 1/18, title `vertical` 1/18, input name `assetId` 11/18, tag `explorer` 2/18. `command_inputs` + `command_preview` reached 18 of 18 actions in 432 ms total. UI Save a copy of Click Soft confirmed to `sfx-01-click-soft-3.wav` (5,336 bytes), job logged, Undo removed the file.
- Offline Assistant: 6 hard-coded intents before -> 18 of 18 after, no model (`usedModel` null), 2,429 ms total across the 18 phrases.
- Multi-step live: 3-step request (music, overlay, vertical clip with captions) planned in 528 ms; preview showed all 3 steps with inputs/outputs; Continue 6,795 ms; 3 job entries; output 1080x1920, 13.0 s, 226,060 bytes with Studio captions burned in (frame checks at 1 s and 5 s); single Undo 93 ms removed file, output folder and both Studio changes, marked all 3 jobs undone.
- Failure live: 3-step request with missing video asset planned in 124 ms; preview warned on step 3; Continue 2,367 ms stopped at step 3, rolled back 2 earlier steps, project back to 0 music / 0 overlays, job log recorded `Step 3 of 3 (Add asset as clip) failed: ... Earlier steps in this run were rolled back (2 step(s)), so no partial output remains.`

Tab audit deltas for 0.11.0:
- Global shell / Command bar: Ctrl+K command bar available in every workspace, lists and filters all 18 registry actions, editable defaults, preview, confirm, job log entry, undo, visible shortcut hint. Still no batch execution from the bar; `post_publish` remains preview-only with plain not-built warning because no platform connector exists.
- Assistant: offline planner reaches all 18 registry actions; multi-step one-card preview, per-step job entries, one undo per run, stop and rollback on failed step. Still no platform publish connectors; Ollama/key wording remains optional for requests outside the offline registry planner.

Tests: `npx tsc --noEmit` passed; native ARM64 tests 146 passed, 0 failed, 49 ignored. x64 built and packaged but not run. Profile restored to the 40-line audit baseline.

Release assets for 0.11.0 (unsigned):
- ARM64: `XEN-Creator-Studio-0.11.0-windows-arm64.zip` (247,104,296 bytes, SHA-256 `DF4D8815536635292E165F8CF6CFB88B103BA0871ACAD78750DD64805B35CBA8`; portable exe SHA-256 `C9A04B0EA861F59645BB17BDE0B4703251259ECA43BB806076DCFA564B4640E7`); `XEN-Creator-Studio-0.11.0-windows-arm64-setup.exe` (199,077,618 bytes, SHA-256 `31934677FAA0903E4E84C846D8A1FDC0339F471FF2B9666DF0F0B81CF50BB3DE`); `XEN-Creator-Studio-0.11.0-windows-arm64.msi` (247,267,708 bytes, SHA-256 `156A94BE00CEE14A4F17C0F47D6E33968FB518A18CA0A2A6A430938D34AC305A`).
- x64: `XEN-Creator-Studio-0.11.0-windows-x64.zip` (295,870,446 bytes, SHA-256 `1DD21D28BB753E17EE0156E9A18316FDC7FF8C4F2E1D3B7138AB3B32489DF682`; portable exe SHA-256 `5006416955FD8145F2F8DCB5045CBEC672408AB101F23F6B46FBAB27546F520`); `XEN-Creator-Studio-0.11.0-windows-x64-setup.exe` (239,084,149 bytes, SHA-256 `1293BC2301E616D4AE4011733A202FF761FDBAF2BC2281534A4DFB2E4F314449`); `XEN-Creator-Studio-0.11.0-windows-x64.msi` (295,686,524 bytes, SHA-256 `BF902BEB549B8E0DFC143EE6D57CCB0B52A3D2B6181D66D937F175936A39EAFA`). x64 was built and packaged but not run.


## 0.12.0 outside media notes (January 1, 2027)

- The Asset Library now has six official-API outside providers wired (Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons) with one Rust adapter each, stored attribution/licence on every download, DPAPI keys in Settings, a panel, command bar and offline Assistant routing, and undo. Live installed ARM64 tests: providers 0 to 6; catalog 330 to 334 after 4 downloads (Openverse image + audio, Wikimedia image + audio); no-key paths for all six; Openverse and Wikimedia searches with paging; one Openverse audio search to library to Studio export `e2e-rain-music.mp4` (358,705 bytes, 13.0 s, h264 + AAC, cataloged true); Show in folder, Save a copy + Undo, external Preview and Undo of a downloaded asset (335 to 334).
- Limits kept honest: Pixabay, Pexels, Giphy and Freesound were not live-searched or live-downloaded because no keys were provided. Their no-key messages, wrong-key path (Pixabay), DPAPI save/clear and non-leak checks passed live; their parsing and licence mapping are covered by 5 native unit tests. Freesound API requires a key for search (no anonymous path) and OAuth2 for originals, so the adapter downloads official previews. Giphy API supplies no per-GIF licence, so its items store `Unknown` and are not treated as free. Pixabay's official API has no audio endpoint, so a music phrase targeting Pixabay previews with a plain warning to use Freesound or Openverse. Wikimedia search can return `cirrussearch-too-busy-error`; the adapter retries once then shows a plain busy message. Per-provider quotas in Settings are copied from the provider docs and live headers; Openverse anonymous limits are conservative.
- Version 0.12.0 checks: `npx tsc --noEmit` exit 0; native ARM64 tests 151 passed / 0 failed / 49 ignored. ARM64 hashes: zip `4293AFF7A95537A1A61C4A9A89D76EAA82928024D8C38839253944B53536F46C` (247,255,347 bytes), setup `C49E19CBBC6DCEE44D45A8ED7E4B902AFED862EE9D448FD5C823EE4F21DA2D17` (199,193,182 bytes), msi `E63D6E8A42B88FB33421382FC8327265BBDF7C5E03A1F27F98EF51B390CAD2B9` (247,431,548 bytes). x64 hashes are recorded in the release after build. x64 0.12.0 hashes: zip `D5B72E5D739705FE10AED12347147568B001BC0E5CDC4C9678BBED687B28B1FC` (296,041,987 bytes), setup `3CEB7790A8BEE61D5C99820A2C9D6166C2314ADAE539394601F3C0FF69A144FA` (239,312,546 bytes), msi `F7859E503CEC0B79151AA2ACA7076CE8ADA8B0F1C660CD4DE54B5CDF38438FE4` (295,854,460 bytes).

## Mission 0.13.0 / Release 0.13.0: know what is really on this machine (January 1, 2027)

- New `tooling.rs` snapshot detects Ollama, Piper, FFmpeg, FFprobe, Whisper and yt-dlp with found, version parsed from tool output, path, source (bundled/PATH/custom/none), plain status and fix. Missing tools never block the app. Custom paths are stored DPAPI as `tool-path-{id}`; wrong saved paths show a plain line and do not affect other tools.
- One snapshot is read by Settings > Tools, the command bar action `tool_check` (registry 19 -> 20) and the offline Assistant (`what tools do I have`, `is ffmpeg ready`). Preview/confirm for `tool_check` reads tool output only and changes nothing.
- FFmpeg/FFprobe versions are reported; Studio export and Assistant reel exports stop before the job when FFmpeg is missing. `engine::Tools` uses explicit resolved FFmpeg/FFprobe/yt-dlp/Deno paths.
- Bundled tiny.en remains the transcription default and transcript results name the engine (`Bundled Whisper tiny.en (sherpa-onnx)`). Local whisper-cli with a ggml model is used when the bundled pack is missing/fails/finds no speech and is named `Local Whisper (whisper-cli)`.
- Running local Ollama provides Assistant wording and caption cleanup, with the model named (`Ollama · llama3.2:3b`); no Ollama keeps the old no-model paths.
- Tube shows yt-dlp availability/version/path for URL import; link downloading is still not built. Piper is reported when found with the plain line that voice features are not wired yet.

Live ARM64 numbers: tools detected 0 -> 4 of 6 (Ollama 0.40.26 PATH, FFmpeg N-128970-g11337618b2-20261116 bundled, FFprobe same bundled, yt-dlp 2026.12.12 bundled; Piper and Whisper missing). Detection 6,073 ms first snapshot, 4,983-5,161 ms subsequent checks. Registry 19 -> 20; command bar 20 of 20. Bad custom Piper path showed `Saved custom path for Piper is wrong: C:/XEN Missing/piper.exe was not found.` and other tools stayed found; FFmpeg bad path stopped `studio_export` before the job with a plain message; valid custom yt-dlp path restored to bundled after clear. Bundled tiny.en transcription returned 3 segments with engine name. `npx tsc --noEmit` exit 0; native tests 157 passed, 0 failed, 49 ignored.

Honest gaps: Piper and Whisper/whisper-cli are not installed on this PC, so present-Piper wording and the local Whisper fallback were only unit-tested, not live-run. yt-dlp URL downloading is not built. x64 0.13.0 was built/packaged but not launched live. Hashes and evidence are in `.toolchain/mission-055/out-013/` and the 0.13.0 release notes.

## Mission 0.14.0 / Release 0.14.0: translate and dub (January 1, 2027)

DONE (January 1, 2027). XEN 0.14.0 adds one Studio flow: speaker turns from the existing transcript (pause/energy/pitch cue, stable S1/S2 ids, rename stored in project, and a plain statement that this is pause-based turn detection, not a diarization model); per-turn translation with neighbour context, editable per-turn diff, progress and a project cache, using a saved OpenAI-compatible key first and otherwise Ollama, with one plain missing-model line before any work when neither is present; one distinct installed Piper voice per speaker picked by measured median F0 and rate with the reason recorded, a plain missing-Piper line and working captions-only when Piper is absent; per-turn atempo fitting inside the original window up to 1.6x, trimming the tail at the turn end so no turn runs into the next speaker, with worst overflow ms, share stretched beyond 1.15x, max tempo and buckets reported; SRT and VTT with optional speaker labels in the project folder, sendable to the library (VTT is a new Studio Artifact kind `captionsVtt`), plus optional burn-in through the existing Styled captions path; dubbed audio as its own Narration track clip with the original still muteable. Reachable from the Studio panel, the command bar/registry (`translate_dub`, 21 actions) and the Assistant ("translate this into Spanish and dub it") with preview and exact undo.

Live numbers on the installed ARM64 0.14.0 app (17.64 s two-speaker clip, source SHA-256 `9d0208a1...06cff9` unchanged): 5 turns, 2 speakers alternating; S1 160 Hz / 2.556 w/s, S2 197.651 Hz / 2.1 w/s; Ana -> `es_ES-sharvard-medium` (measured 125 Hz / 3.617 w/s), Luis -> `es_ES-davefx-medium` (115.942 Hz / 3.458 w/s); Ollama `llama3.2:3b` 5 turns in 46.8 s, cache rerun 7.4 s with no model calls (5 cached); dub WAV 1,692,844 bytes, 17.63 s, 48 kHz mono s16le; worst overflow 16 ms, 1 of 5 beyond 1.15x, ratios `[1.2, 1, 1, 1, 1.086]`, 2 clipped; SRT/VTT 5 cues readable; burn-in MP4 1,408,726 bytes, 17.633 s, 1920x1080, 14 cues; Assistant preview, run and byte-exact undo (project SHA-256 `d65e492f...38fe33` before and after); registry preview/confirm/undo restored `f1d86bb7...`; missing Piper and missing model each gave one plain line and changed the project hash by zero bytes; native tests 161 passed / 0 failed / 49 ignored, `npx tsc --noEmit` 0. Evidence in `.toolchain/mission-056/out-014/evidence/`; six asset hashes are in PROJECT_STATE.md and the 0.14.0 release notes.

Honest limits and next work:
- Pause-based turn detection is not diarization. It was verified only on a clean two-speaker clip with 0.75 s pauses. Three or more speakers, crosstalk and background music are untested; this is the next stress test before any broad claim.
- The nearest-pitch heuristic can assign a far voice when the closest voice is already used (the 198 Hz speaker got the 116 Hz voice). Voice choice needs a better matching rule and a multi-voice test set.
- Whisper tiny.en is English only. Piper is wired but its binaries/voices are not installed on the tablet or bundled; the live test used Piper 1.9.3 from `.toolchain/mission-056/piper-venv`. OpenAI-compatible endpoint translation and x64 runtime remain unverified live. Burn-in uses the existing styled-captions path on the source clip, not the dub track. Piper synthesis duration varies slightly per run, so overflow numbers vary by a few ms on reruns. The command-confirm failure appends a generic next-step sentence after the one plain missing-model line.

## 0.15.0 honest capability gaps (many-speaker stress test, January 1, 2027)

Measured live on installed Windows ARM64 0.15.0 against 9 real VoxConverse clips (3-6 speakers, crosstalk, rapid interjections, constructed music bed, constructed room noise). Full table and clip names: `test-fixtures/stress-015/RESULTS.md`.

Resolved or improved:
- Turn segmentation now splits continuous speech on voice-character change using pitch, brightness and energy from short windows; boundary F1 0.466 -> 0.566 and recall 0.370 -> 0.553.
- Speaker grouping is fixed-rule, data-driven, and marks weak evidence uncertain; missed speakers 23 -> 11 across the set.
- Voice matching uses pitch plus brightness plus rate with a reuse penalty and records the reason; the 0.14 far-voice case (198 Hz speaker given 116 Hz when a closer 125 Hz voice existed) no longer happens, and 5 Spanish voices worked live on a 5-group clip.
- Overlap is flagged, never quietly assigned: truth overlap segments flagged 0 -> 7 of 94; wrongly covered by one unflagged turn 63 -> 51.

Still broken / not solved:
- This is still turn detection from voice change, not true diarization. Overlap detection is weak: 7 of 94 overlap segments flagged; crosstalk clips 05 and 06 flagged 0 and 1 of 13/10, and overlapping speech is often split into turns for one speaker.
- Speaker counts are still wrong: exact on 1 of 9 clips in both 0.14 and 0.15. 5-speaker clip 5 -> 4; 6-speaker clips 6 -> 3, 6 -> 4, 6 -> 3; clips 01, 02, 09 get 1-2 extra speakers; 08 music stays at 1 speaker.
- Passing the 5-speaker clip reliably needs a real offline diarization model with a redistributable licence. None is bundled in 0.15.0 (a capable model is tens to hundreds of MB and has licence constraints; the current code has no model runtime for diarization).
- Background music (three sine tones at 110/165/220 Hz) still dominates pitch/brightness and gives 1 speaker, 12 turns from 5 truth segments.
- Bundled Whisper tiny.en still rejects some valid windows with "The engine returned invalid caption data." (4 stress windows excluded for this reason; engine validation bug not fixed).
- Dubbing a 19-turn stress clip stretches 10 turns past 1.15x and trims 7 tails; worst trimmed remainder 18 ms in the final run.

# Mission 0.16.0 — outside media visible in Tube, Asset Library and Home (January 2, 2027)

Before (installed 0.15.0):
- Six outside providers lived only in Asset Library > Outside media, a panel below the asset grid. A user had to scroll past the catalog to find them. Tube was YouTube only. Home had no entry to outside media.
- Outside media had search and Preview, but no Download or Send to library button.

After (installed 0.16.0):
- Tube has a source row at the top: YouTube, Pixabay, Pexels, Giphy, Freesound, Openverse, Wikimedia Commons. Each provider tab has its own search box, kind picker, result cards (picture, title, kind, licence, attribution), Preview, Download and Send to library. Giphy shows "Powered by GIPHY" and stores licence Unknown.
- Asset Library has the same provider strip at the top (Library + six providers). The old buried panel is gone. Home has a visible "Find media" button (top nav, hero, footer) that opens Tube with the source row at the top.
- Settings > Outside media keeps the keys. With no key, Pixabay, Pexels, Giphy and Freesound show one plain line naming what to do, a signup link button, a disabled Search button and make 0 requests.
- Send to library opens the normal asset actions: Add to project, or Send to Studio (Use as logo for images, music for audio, clip for video) through action_preview / action_confirm. With no Studio project open, the plain error says to import a video in Studio first.

Live on installed ARM64 0.16.0:
- Openverse, Tube tab Openverse, query rain, Image, no key: click-to-results 510 ms; panel meta 20 results, 374 ms, requests this session 1 (total 1). Downloaded rain by Wim Vandenbussche, CC BY-NC-SA 2.0, 154,914 bytes, asset ext-openverse-fae0c9638ed8cb81. Send to library showed Add to project / Send to Studio: Use as logo in 201 ms. Send to Studio set the logo ext-openverse-fae0c9638ed8cb81.jpg.
- Wikimedia Commons, Tube tab Wikimedia Commons, query bridge, Image, no key: click-to-results 2,268 ms; card Bridge and deck of Gullbritt.jpg by W.carter, CC BY-SA 4.0. Send to library downloaded it in 1,034 ms (7,297,384 bytes, asset ext-wikimedia-e4342986a8d268b4) and showed Add to project / Send to Studio: Use as logo.
- Pixabay, Pexels, Giphy, Freesound: each showed the plain key line and signup link, disabled Search, and made 0 requests.
- Assistant with no AI: "what tools do I have" -> preview tool_check -> Continue -> "Local tools on this PC: 4 of 6 detected in 6607 ms" (Ollama, FFmpeg, FFprobe, yt-dlp found; Piper and Whisper not found in restored profile paths). "check my local tools" is still not recognised.

Checks: npx tsc --noEmit exit 0; native suite 163 passed, 0 failed, 49 ignored. Six release assets packaged with SHA-256 in .toolchain/mission-056/hashes-arm64.json and hashes-x64.json. Full click checklist: docs/engineering/XEN_CLICK_CHECK_2026.md.

Honest limits:
- 0.16.0 changes the screen and outside media actions only. Rust core is unchanged from 0.15.0; the 0.15.0 stress numbers still apply: boundary F1 0.566, missed speakers 11, extra 4, exact count 1/9, overlap flagged 7/94, overlap wrongly single-speaker 51/94. Speaker handling is still turn detection from voice change, not diarization. The 0.16.0 nine-clip stress rerun did not complete because the local file picker automation kept the dialog open; 0.15.0 remains the latest full stress measurement.
- Pixabay, Pexels, Giphy and Freesound live search and download were not run because no keys are stored on this tablet. Keys are the only items needed from Frank.
- Openverse and Wikimedia work with no key; Wikimedia can be slow (about 2.3 s here) and can return its plain busy message.
- YouTube live search still needs a YouTube Data API v3 key.
- x64 0.16.0 was built and packaged but not launched live.

# Mission 0.17.0 — Home is the full view of the app (January 2, 2027)

What changed:
- Home now starts with a Start here dashboard: 8 tiles (Find media, My library, Studio, Assistant, Translate and dub, Captions and burn-in, Tools detection, Settings) and a numbered 4-step One-app flow (Find media, Send to library, Add to a project, Produce in Studio).
- Every tile opens the real workspace/tab: Tube (7 source tabs), Asset Library > Library tab (top strip), Studio, Assistant, Studio > Translate & dub panel, Studio > Caption styles panel, Settings > Local tools, Settings. Flow step 2 opens Asset Library > Openverse tab; step 3 opens Asset Library > Library tab; steps 1 and 4 open Tube and Studio.
- Each tile shows one live state line: connected/ready providers, keys needed, asset count (330 bundled + outside count), project clips/cues/outputs, Ollama/Piper state, Whisper/FFmpeg state, tools found/missing with detection time, and saved outside keys count. State lines filled after tools detection (about 5 s).
- "You are here" shows the current flow step from live project/library state: Step 1 when no outside asset; Step 3 when outside assets exist but no clips; Step 4 when the project has clips. Step 2 is shown as the next action after finding media.
- No dead tiles: every tile in the 0.17.0 Home dashboard is wired to an existing workspace or panel. Existing Home marketing sections, download links, legal pages and footer remain below the dashboard.
- 0.16.0 behaviour kept: Tube still has 7 source tabs, Asset Library still has the 7-tab top strip, Home still has the Find media hero button (`home-find-media`), and missing keys still show the plain key line with no request.

Live on installed ARM64 0.17.0:
- All 8 tiles and all 4 flow steps clicked from Home; see `docs/engineering/XEN_CLICK_CHECK_2026.md` Part 3 and `.toolchain/mission-057/after/home-017-clicks.json`. Each landed on the expected workspace/tab.
- Translate and dub: Studio > Translate & dub panel scrolled to top (9 px). Captions and burn-in with a project open: Caption styles details opened and summary focused (top 0). On a clean profile with no project, Captions lands Studio and shows the import area; state line says 0 cues.
- Tools detection state line: 4 of 6 tools detected in 5099 ms (missing Piper, Whisper; found Ollama, FFmpeg, FFprobe, yt-dlp).
- Home screenshot `.toolchain/mission-057/home-017.png` at 1169 x 763: all 8 tiles visible without scrolling (bottom 701), flow heading visible, 4 flow step buttons at 756–806 need 43 px scroll. Whole dashboard fits in 806 px (about 1.06 screens).

Many-speaker stress rerun (installed ARM64 0.17.0 build):
- Fixed the picker stall: the old picker script sent WM_COMMAND to a modern Windows DirectUI dialog and left it open. The new `.toolchain/mission-057/picker-keys.ps1` waits for the dialog, brings it to the foreground and types the path with Enter. All 9 clips imported and ran on the installed app.
- Result (identical to 0.15.0): 9 clips, boundary precision 0.580, recall 0.553, boundary F1 0.566; missed speakers 11; extra speakers 4; speaker count exact 1/9; overlap truth segments flagged 7 of 94; overlap wrongly single-speaker 51 of 94. Per clip predicted speakers: 5, 5, 4, 3, 4, 3, 4, 1, 4 against truth 3, 4, 5, 6, 6, 6, 4, 3, 3. Movement from 0.15.0: none (0 on every number).
- Evidence: `.toolchain/mission-057/after017/` and `after017-eval.json`.

Checks: npx tsc --noEmit exit 0; native tests 163 passed, 0 failed, 49 ignored. Assistant "what tools do I have" ran on installed 0.17.0 (state lines read tools snapshot); full Assistant chat check from 0.16 remains the same code path.

Honest limits:
- Still turn detection from voice change, not diarization. Overlap is mostly missed; 5- and 6-speaker clips are undercounted; music clip collapses to 1 speaker.
- Home live state lines wait for tools snapshot (about 5 s), so for the first seconds the cards show their plain fallback descriptions.
- On a fresh profile with no Studio project, Caption styles has no details panel to open; the Captions tile lands on Studio and the import area.
- Keyed outside providers (Pixabay, Pexels, Giphy, Freesound) still need Frank's keys for live search. YouTube live search still needs a YouTube key.
- x64 0.17.0 built and packaged, not launched live. ARM64 is the live-tested build.

# Mission 0.18.0 — Stacked proof (January 2, 2027)

One real project, "Stacked proof", now stacks every requested Studio effect in one composition and exports a real MP4. Project: `.toolchain/mission-058/proof/Stacked proof.xenproj` (8,850 bytes). Export: `.toolchain/mission-058/proof/Stacked proof.mp4` (552,540 bytes, 18.000000 s, 1080 x 1920, 30 fps, H.264 + AAC stereo 48 kHz, SHA-256 6CF5EAABBA4B917FDD83CEEE235C93089E0CB953D4D313E3CC986B2E0E0CFCF8).

What stacks in one Sequence export:
- Trim (29 s to 18 s), split at 6 s and 12 s (3 clips), vertical 9:16 format, Smart reframe (analysis 3 clips, 36 samples at 2 per second, 2469 ms), cleanup crop top/bottom 2%, redaction cover top-left, Fade to black 10-frame transition at boundary 1 to 2, text title, logo watermark, image overlay with timing/opacity/position, caption style highContrast with 4 burned-in cues, music bed with fade in 0.5 s and fade out 2.5 s, original gain 45%, and a Spanish translate/dub pass (2 speakers, 5 turns, 5 of 5 translated, narration WAV 1,728,044 bytes / 18 s) all apply together in one export.
- Burn-in proof: exported frames inspected at 1.0 s (title, redaction, logo, overlay), 7.5 s ("And then I got some stuff." caption, logo, overlay), 11.5 s ("No." caption), 15.0 s (logo, overlay). Audio RMS shows the dub louder at 6-12 s (-16.9 to -17.5 dBFS against -33.7 to -37.6 elsewhere) and fade-out at 17.8-18 s (-49.5 dBFS against -36.7 just before).

Stacking defects fixed in 0.18.0:
- Preview and export conditions now include redactions, crop, smart_reframe and dub. Before, a project with one of those effects could use the plain single-clip path and lose the stacked Sequence path.
- Image overlays now have a linked flag, export and preview require every overlay linked, and a note says how many images are missing. Added studio_overlay_pick(relink: Option<Uuid>) and a per-layer "Locate original image" button, with identity check (volume, file index, size, mtime) that updates the layer in place. A copied overlay/source/audio with a changed mtime is rejected with a plain message.

Tools that do not stack or have limits (plain reasons):
- Styled captions (animated) is a separate burn-in export path from the project caption style. It cannot be combined with the Sequence stack in one export yet, so Stacked proof uses the project Caption styles panel (highContrast, burned in). This remains a gap.
- Prepare mixed preview renders the full stack into a composition preview, but the preview does not fill sequence.reframe; the export computes and records the Smart reframe result. Preview is a probe, not the proof.
- Reopen rule stays: a saved project never authorizes opening media by itself. After close/reopen, all media links are unlinked and export is disabled until each original is located. Relink requires the original file identity. After a profile restore, source must come from `test-fixtures/stress-015/01_three_speakers.mp4`; the linked dub `01-three-speakers-spanish-dub-3.wav` must come from the folder that generated it (the proof folder).
- Translate/dub: turn 1 kept its edit "Y luego yo", so "Save turn" was disabled because the saved text was unchanged. This is disabled-state behaviour, not a dead button. Translate/dub is still turn detection from voice change, not diarization.
- Pixabay, Pexels, Giphy and Freesound live search need Frank's API keys; tests showed the plain key line and 0 requests. YouTube live search still needs a YouTube key.
- x64 0.18.0 built and packaged, not launched live. ARM64 is the live-tested build.

Checks on installed ARM64 0.18.0: tsc exit 0; native tests 163 passed, 0 failed, 49 ignored; assistant "what tools do I have" 5 of 6 tools detected in 8609 ms (Whisper missing; Ollama, Piper, FFmpeg, FFprobe, yt-dlp found); Studio click check and fourth Home/Tube/Asset Library click check passed with no regression. Full tables: docs/engineering/XEN_CLICK_CHECK_2026.md Parts 4 and 5.

Release assets 0.18.0 (unsigned, package.ps1): ARM64 zip 247,554,436 CA1B2B80A0059F4C0AFE743419D1A70CC74DF0CE2A0E9A95CC6200E225FF4B6F; setup 199,419,556 1A7F4DC768133360585D1626DE1376A80CE4D3D75719C72EAB7AEFDA2D10B846; msi 247,730,556 EB8F3538779F6255BBFF643869FDA3BB822CE9AD046A0F84A460CBB823CB3D21. x64 zip 296,369,972 D0C8147F0A02D57F08B83FFDE36CEC0C476B2B474B7169943EC6BBFB3B97FBE8; setup 239,453,056 D5BD5A252571831A2D81439C8BB50E70B65B864FAE56AF14FD9959D69695E42D; msi 296,182,140 1B99CDA9D2BCF49928336CB718C589BD38133F4322065773715C6FCD1152FC76.

## 0.19.0 — Saved workflows and batch: limits and fixes (January 2, 2027)

Fixed before release:
- Workflow update, rename and run-count saves failed live with os error 183 because `store()` used create-new JSON writes. `store()` now passes `exists` as overwrite (`write_json(&path, workflow, exists)`). Live rename, edit save, delete and final run count 3 passed after the fix.
- Pause command now saves the running item's elapsed time, clears its start timer, stores the previous stage and marks the row "Paused"; Resume restores the stage and start timer. Live pause held at 6,626 ms / 5% for 2.5 s and then finished the file.

What is still limited (plain reasons):
- A workflow stores settings only, never media. Logo, overlay, music bed and narration/dub audio are required slots picked again for every run; a workflow cannot reuse media from the Studio project.
- Audio trim start offset is not captured; audio clip start/end are recomputed from the picked audio duration. Intro/outro cards are not captured in a workflow.
- Translate/dub saves target language and translator settings plus a narration audio slot. It does not synthesize new speech during a batch run; the narration WAV must be picked per run.
- Styled captions (animated) remain a separate burn-in path and are not part of the saved caption style stack; Stacked proof captions use the project high-contrast style with burn-in.
- Pause is cooperative: it marks the current row Paused, freezes its displayed stage/percent/time and blocks the next file, but the renderer can finish its current background work before it holds. On Resume the file continues and the finished file's time so far includes the pause wait.
- Batch runs one file at a time on this machine. The estimate appears only after the first finished file, is labelled "Estimate only", and is the average of finished files. No parallel speed is claimed.
- Failed too-short row shows a double space after the colon ("Clip is too short:  has 8.0 s") because the file name is removed from the backend message. It is still a plain failure line.
- Asset Library titles duplicate the workflow name, e.g. "Stacked proof workflow - Stacked proof workflow - 01_three_speakers", because the title is built from the workflow name plus the output file stem. Provider label "XEN Workflow", sizes and dimensions are correct.
- The live too-short input was a temporary 8.000 s cut (`test-fixtures/stress-015/10_too_short_live.mp4`) made for the test and removed after it; stress-015 clips are 20 s or 29 s.
- Relink rules from 0.18 still apply: a reopened project never authorizes opening media by itself; original file identity is required. The live test opened a work copy of Stacked proof and relinked from the original source, proof audio/logo/overlay.
- Pixabay, Pexels, Giphy, Freesound and YouTube Data API keys are still missing; those paths show their plain key line and made no request (Tube and Asset Library re-check).
- x64 0.19.0 was built and packaged, not launched live. ARM64 is the live-tested build.

Checks on installed ARM64 0.19.0: tsc exit 0; native tests 163 passed, 0 failed, 49 ignored; assistant captured reply in pending.say: "Local tools on this PC: 4 of 6 detected in 4956 ms" (Ollama 0.40.26 running with 4 models, FFmpeg, FFprobe and yt-dlp present; Piper and Whisper not found in PATH or app tools; messages list was empty and the reply stayed in pending.say; evidence .toolchain/mission-058/assistant-check-now.json); live workflow test passed (two done files, one failed row, cancel one/rest, collision "(2)", Asset Library 330 -> 333, frames checked); global click check passed for Home, Tube, Asset Library, Studio and Workflows with no dead button. Full tables: docs/engineering/XEN_CLICK_CHECK_2026.md Part 6; live evidence `.toolchain/mission-058/live-019/`.

Release assets 0.19.0 (unsigned, package.ps1): ARM64 zip 247,705,950 bytes SHA-256 54101302A2F684F8A3CDF9F82D70029CB50AC3E24ED1F97DEA36ACA4B06E41A0; setup 199,557,979 bytes SHA-256 94B380D848975DAD6CE3E83AAF6F5E428B37DD2521EBC73E7C9E8407B4561A96; msi 247,890,300 bytes SHA-256 958C4A2A48063C6A2E3AFC3C0B7CDD8608CA31F782B4FA28C9CB8CFDA95E5133. x64 zip 296,489,814 bytes SHA-256 08840F50ABA2638015980868486EB31C2FE79C0F76547100DB65758A933DC9F0; setup 239,508,249 bytes SHA-256 E32686C0564EB8B15A6A86365AA152B45FC0EDE690A2FC10539EC7CBF4755A79; msi 296,300,924 bytes SHA-256 CBDCF5C31FD907627BBE95FB9701AEDD86B3DA3174B060BEBAEA08C8904E3F67.

## 0.20.0 - workflow media retention and card/trim effects (January 2, 2027)

Closed in 0.20.0 (live on installed ARM64 app, evidence `.toolchain/mission-060/`):

- A saved workflow stores real paths and roles for source clips, logo, overlays, music bed, dub narration, intro card and outro card, plus audio trim start/end, placement, fades, gain, mute, card duration/mode and dub settings. Old version 1 workflows load.
- Run on files (single and batch) prefills every saved slot and auto-adds the saved source clip. Missing saved slot or source clip shows one plain line naming the file; Relink (or Relink source clip) picks once, persists the path and unblocks Start; the rest of the queue keeps going; there is no silent substitution.
- Intro and outro cards, audio trim start, overlays, logo, redaction and captions are applied in the exported file. Measured on 01_three_speakers and 07_rapid_interjections: 20.000 s, 600 frames at 30 fps, 1080x1920, H.264 + AAC stereo 48 kHz, intro blue frame at 0.5 s, outro red frame at 19.5 s, overlays/logo/title/redaction/captions visible, non-silent audio with trimmed music end.
- New Asset Library titles show the workflow name once; too-short failed line has one space.

Still open or limited after 0.20.0:

- Piper and Whisper are still missing (assistant tool check: 4 of 6 found; missing Piper and Whisper). Dub settings and narration slot are saved, but no new speech synthesis is claimed.
- Freesound API key is still missing in this profile, so Freesound search is disabled with its key line. YouTube key is saved; Pixabay, Pexels, Giphy, Openverse and Wikimedia Commons are ready.
- x64 0.20.0 installer, msi and zip are built and released; only the ARM64 build was launched live and checked on this tablet.
- Old 0.19.0 workflows (saved without media paths) still need media picked once before Start. Old Asset Library entries from 0.19.0 keep their duplicated workflow name in the title.
- Card mode choices are fit/fill/center on still images; cards are not editable video clips. Speaker turns remain voice-change based, not diarization.

## 0.21.0 - app flow and organisation (January 2, 2027)

Closed or improved in 0.21.0 (live on installed ARM64 app, evidence `.toolchain/mission-061/`):

- Main path strip on every page: Find media -> Studio -> Captions and audio -> Export -> Library, with Step X of 5 and one Next button. Home flow has the same five steps and links. All five steps and Next were clicked on the installed app.
- Studio is grouped in work order: Source, Trim, Frame and shape, Look, Text and captions, Audio and music, Export. Advanced tools sit in one More options fold that opens by itself when an advanced value changes. Nothing was removed; the page-by-page before/after map is Part 8 of the click check doc.
- Tube and Asset Library share one tab component, order, names and result-card layout. Same words are used for the same actions: Download, Send to Studio, Send to library, Relink, Save.
- Assistant pending replies appear as a normal assistant message in the chat list with one plain pending line; failed replies show one plain failed line.
- Live Studio export after reorganisation: 700,164 B, 29.000 s, 29 frames, 1 fps, 320x180, H.264 + AAC stereo 48,000 Hz. Live saved workflow run after reorganisation: 612,349 B, 20.000 s, 600 frames, 30 fps, 1080x1920, H.264 + AAC stereo 48,000 Hz, with intro and outro cards still visible at 0.5 s and 19.5 s.

Still open or limited after 0.21.0:

- Old 0.19.0 workflows saved without media paths still need media picked once before Start.
- Old 0.19.0 Asset Library entries still show the workflow name twice in the title; new outputs show it once.
- Piper and Whisper are still missing (assistant tool check: 4 of 6 found: Ollama, FFmpeg, FFprobe, yt-dlp). No new speech synthesis is claimed.
- Freesound API key is still missing in this profile; YouTube key is saved; Pixabay, Pexels, Giphy, Openverse and Wikimedia Commons are ready.
- x64 0.21.0 is built and released but not launched live on this ARM64 tablet.
- Assistant pending replies stay in pending state until Continue or Cancel; the checked reply was visible in the chat list but was cancelled, so it was not saved as a confirmed chat turn.
- Studio export of a fresh project showed the default save name `XEN clip.mp4` in this test; the output was moved to the proof folder and measured.
