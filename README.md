# XEN Creator Studio

Free desktop video toolkit for downloading, editing, cutting and posting short videos.

Current release: **0.4.0** (Windows ARM64 and Windows x64).

## Download

Get the free Windows builds from the official release page:

<https://github.com/kidwiseme-web/XEN-Creator-Studio/releases/latest>

For Windows 11 ARM64, download `XEN-Creator-Studio-0.4.0-windows-arm64-setup.exe` (NSIS installer) or `XEN-Creator-Studio-0.4.0-windows-arm64.msi`. For standard 64-bit Windows 10 and 11, use `XEN-Creator-Studio-0.4.0-windows-x64-setup.exe` or `XEN-Creator-Studio-0.4.0-windows-x64.msi`. Portable ZIP files are also published for both architectures.

- The app is free to download and use. There is no subscription and no paywall.
- The installers include FFmpeg, FFprobe, yt-dlp, Deno, license texts and the 330-item bundled asset library. Third-party tools remain under their own licenses in the `licenses` folder.
- **macOS and Linux builds are not available yet.** The current code uses Windows-only features, so no tested macOS or Linux build is published. See `docs/CROSS_PLATFORM.md` for the code-path audit and the remaining work.
- The Windows installers are not code-signed. Windows SmartScreen may show an unknown publisher warning.

## Main features

- **Download**: save video and audio from supported links.
- **Studio**: import, trim, split, caption, transcribe and export video. The **Clip finder** turns a long video, full movie or series into numbered parts with labels (Episode, Part, Reel, Movie, or Season + episode like `S01E01`). Every label can be edited before export. Choose a fixed part length or a number of parts, then export vertical, square or wide MP4 clips. The **Auto highlight finder** next to Clip finder reads the local transcript and audio energy, scores up to 10 moments of 15 to 60 seconds, and adds accepted picks to Clip finder. The **Caption styles** panel burns animated captions into a clip at vertical, square or wide size and saves matching SRT and VTT subtitle files. It has TikTok, Reels, Shorts and broadcast presets, word-by-word or phrase motion, outline or box legibility, safe margins, and a keyword colour.
- **Post**: check video shape and limits for common platforms, make thumbnails, save drafts and manage a post queue.
- **Assistant**: a built-in production assistant (Chat and AI/connectors tabs). The Chat tab shows the chat and a live result preview side by side; drag the divider or use the arrow keys to resize them, and double-click to reset. The left side panel collapses to an icon rail with the header button (`«` / `»`). With no API key and no model it uses a local planner that understands download links, local video paths, reel/episode/movie/season counts, part lengths, labels, platforms and captions. It can download media, split a video into numbered vertical/square/wide MP4 reels with FFmpeg and verify each clip, show live previews, open the output folder, open supported platform upload pages in your browser, and send a caption, hashtags and video path to Post as a draft. Models are optional: the model picker in Chat can switch between the built-in planner, Automatic (uses an installed Ollama model when detected), FreeBuff API, Cloud (Claude API), ChatGPT (OpenAI API) and a custom OpenAI-compatible endpoint. The AI/connectors tab stores a separate API key per provider with Windows DPAPI protection (never shown back), lists models from the provider, lists installed Ollama models from `http://127.0.0.1:11434`, and supports today's Ollama chat API with images. The plus button in the chat composer attaches up to 6 files (video, image, audio or document, up to 4 GB each); attached videos can drive the built-in reel splitter and images can be sent to models that accept images (up to 4 images, 8 MB each). Send options include Send on Enter and Auto-send draft to Post; assistant replies have a Copy button. Remote MCP connectors (Streamable HTTP or SSE) can be added from templates or custom URLs. Each saved connector supports either an API token or browser sign-in through OAuth with dynamic client registration and PKCE where the server offers it; tokens are stored with DPAPI protection. Connections can be tested, tools listed, and tools run with JSON arguments. Assistant tool actions, settings and each Facebook browser step are recorded in the admin audit log. For Facebook Reels, the assistant can open Chromium with the Facebook session from Settings, pick an existing Page or create a new Page, upload the reel(s), and fill the caption. It stops and asks for confirmation before publishing; clicking Publish to Facebook is the only step that clicks the Facebook Post button. The Chat tab shows each browser step, the current Page and reel, and Publish/Cancel controls. A post package also has a Post reels with Chromium button with a Page picker.
- **Admin console** (signed-in admin emails only): Overview with account mode, download history counts, app version, data folder and assistant status; Admins tab to add or remove admin emails, transfer this device account to another admin email, or reset admin access; Feature controls to switch Assistant, downloads, exports, browser open, remote AI and connectors on or off; Audit log with latest 100 actions and clear. Native commands check the signed-in email against the admin list on every call. Default admins are `kidwise.me@gmail.com` and `maksimumgreenelectronics@gmail.com`. Admin data is stored in `%LOCALAPPDATA%/local.xen.media-downloader/admin-v1/`.
- **Asset Library**: a new side-panel workspace with 330 bundled items: 160 images (backgrounds, textures, overlays, shapes, green screens, blue screens), 100 WAV audio files (sound effects, music loops, ambience, transitions), 40 H.264 MP4 video files (green screens, blue screens, animated backgrounds, test patterns) and 30 built-in tool entries. Search and category tabs filter the library. Images, audio and video have live previews through the internal preview protocol. Save a copy writes a verified file to `Downloads/XEN Assets/<category>/` without overwriting, and Show file reveals it. Tool cards open the matching workspace. All media files are original procedural XEN assets and are verified with SHA-256 on save.
- **Home**: the app opens on a home page with feature tabs, a simple sponsor slot, installer download links for Windows ARM64 and x64, legal pages, contact, about and account pages. The Home button in the side panel returns to it from anywhere.

## Account and data

- The current build uses a **device account** stored only on your computer. Create an account with an email and password, save the one-time recovery code, sign in or out, change your password, reset your password, or delete the account. Only one device account can exist per computer, so the admin console is available when the signed-in device account email is on the admin list. To use the other admin email on this PC, open Admin, Admins, then use **Transfer this device account to another admin email** and confirm with the current device account password. The account keeps its password, recovery code, profile and local data. If the admin list is lost or changed, sign in to the device account and use Settings/Account, **Admin access on this PC**, **Reset admin access** (or Admin, Admins, Reset admin access) with the current device account password. Reset restores both owner admin emails and adds the current email without deleting the device account. Admin snapshot, action and transfer commands reject signed-out and non-admin accounts; reset is a separate recovery command that requires a signed-in device account and its password.
- **Delete local app data** removes app-owned data (settings, history, index, previews, thumbnails, transcripts, project drafts and local account data). It does not delete downloaded videos, exported videos or original media on your disk.
- No account is needed for the local download and Studio tools.

## Assistant limits

- The built-in local planner is rule-based. It is not a trained language model. Freer conversation needs a configured model. Automatic mode uses the first installed Ollama model when the local Ollama server is running, and falls back to the built-in planner when no model is available. If a model call fails, the assistant records the failure and uses the built-in planner.
- Paid cloud providers (FreeBuff API, Cloud/Claude API, ChatGPT/OpenAI API) need your own API key. Model listing and chat requests to those hosts were tested with a local mock server that follows their request formats, but not with live paid accounts because no keys were available at build time. Ollama detection and chat were tested on a PC with Ollama installed.
- Models receive your prompt, recent conversation text and attachment names/paths. Image attachments are sent as image data to the selected model. The built-in planner sends nothing off the PC.
- Connectors use remote MCP over HTTP/SSE. Browser sign-in (OAuth with dynamic client registration and PKCE), token sign-in, tool listing, tool calls and error handling were tested end to end against a local MCP/OAuth mock server. Live cloud connectors (Notion, Linear, Supabase, GitHub, WaveSpeedAI) were not tested because no real account or token was available at build time. Connector tools only run when the connector is enabled and the admin allows connectors.
- The assistant opens platform upload pages in your default browser. Facebook Reels can use Chromium browser automation with the Facebook session from your cookies.txt file or the saved Chromium profile. It does not collect passwords, create Facebook accounts, or publish without confirmation. Other platforms and Facebook features outside Reels and Page selection/creation are not automated. Facebook can change its page layout or add verification checks; when that happens, the browser step fails with a clear message and nothing is posted.
- Video transcripts are not sent to the assistant; it works with links, local paths, counts, labels, platforms and captions.

## Legal pages

The Privacy Policy, Terms of Service, Cookie Policy, Acceptable Use Policy, Refund and Free Software Policy, and Contact page are inside the app under Home.

Home also has an **Attorney Review Checklist and Privacy Tracker** page. It lists jurisdiction assumptions, open questions for counsel and the exact policy sections that need confirmation. It also records policy acceptance and tracks privacy requests in a local file under `%LOCALAPPDATA%/local.xen.media-downloader/legal-v1/state.json`. The tracker does not send anything to a server.

These documents and the checklist are detailed drafts written to cover common US and international privacy and consumer rules. **They have not been reviewed by a licensed attorney and are not legal advice.** Have a qualified lawyer review them before commercial use.

## Contact and issues

Use the public issue tracker for support, bug reports, privacy questions and data deletion requests:

<https://github.com/kidwiseme-web/XEN-Creator-Studio/issues>
