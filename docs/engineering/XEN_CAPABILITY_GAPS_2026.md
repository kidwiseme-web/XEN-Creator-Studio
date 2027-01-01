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
