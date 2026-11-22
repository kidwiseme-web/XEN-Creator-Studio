# Privacy, permissions and legal requirements

Research · November 21, 2026

Local editing requires no account. Download requests and thumbnails use existing source access. Local imports, projects and previews remain local. Keep account tokens and service authorization outside project JSON and renderer state. No automatic publishing, concealed uploads or ordinary telemetry. Diagnostics are local, redacted, shown for review and shared explicitly.

| Settings area | Proposed controls and defaults |
| --- | --- |
| General | Theme, workspace, recents visibility, clear recents and locale. |
| Downloads | Destination, queue, history retention, manual retry and clipboard shortcut off until opted in. Read clipboard only from its action. |
| Editing | Project autosave, undo/redo depth, cache location/size and export defaults. Clear only owned cache after showing its scope. |
| Performance | CPU/GPU capability result, CPU fallback, render queue and resource budgets. |
| Accessibility | Reduced motion, text scale support, waveform and caption display, shortcut reference. |
| AI engines | Disabled initially. Install/remove, exact download size/source/license, offline marker, separate cloud opt-in and visible per-task payload. |
| Privacy and Security | Local data map, per-category clear/export, token disconnect/revoke, temporary-file cleanup and previewed redacted diagnostics. |
| Updates and About | Current binary/engine versions, open-source notices and verified update status. Manual integrity checks first. |

Project files may contain external paths, captions, transcript fragments and media rights metadata. Portable project copies should omit workstation-only hints unless requested. Clean per-job scratch by ownership, keep recoverable items separate, and never erase original media when clearing history or cache. Redact source query tokens, proxy authorization, absolute paths, transcript text and content by default. Disconnecting accounts revokes provider authorization where supported and erases its local reference.

Before distribution, write policies that match the shipped data flow and retention. Include Terms of Use, Privacy Policy, Acceptable Use and copyright guidance, third-party license and source notices, Security information, Getting Started, User Guide, FAQ, Troubleshooting and Keyboard Shortcuts. Explain verified media output limits and user responsibility for content rights and platform terms. Minor edits do not establish originality or monetization eligibility. Legal review is required for distribution/codec obligations, FFmpeg corresponding source, model and voice rights, rights of publicity including synthetic voices, cross-border cloud processing, and platform API terms. [FFmpeg legal guidance](https://www.ffmpeg.org/legal.html) · [Piper voice licensing](https://github.com/OHF-Voice/piper1-gpl/blob/main/docs/LICENSING.md)