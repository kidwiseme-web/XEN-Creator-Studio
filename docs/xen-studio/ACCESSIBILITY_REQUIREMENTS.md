# Accessibility acceptance requirements

Research · November 21, 2026. Target WCAG 2.2 AA where applicable. This document specifies test gates. Narrator and conformance testing remain pending.

| Area | Acceptance and test |
| --- | --- |
| Labels and semantics | Every actionable element has the expected name, role, state and value in accessibility inspection. Visible label words are reflected in its name. Identify landmarks, sections, field errors, progress and disabled state. |
| Keyboard flow | Complete import, playback, timestamp entry, trim, undo, Save As, export, revert and error recovery with Tab, Shift+Tab, Enter, Escape and documented shortcuts. No unreachable controls, traps or offscreen focused items. |
| Timeline | List representation supports selection, Move earlier/later, Split at playhead and editable start/end values. Offer frame and timestamp units plus keyboard nudge. Any drag or reorder has a keyboard and single-pointer alternative. Label intervals and validation. |
| Focus and dialogs | Visible focus with at least 3:1 adjacent contrast. Sticky panels never hide the focused target. Modal surfaces move focus to an appropriate control and restore it on close, with an intelligible title and no background interaction. |
| Visual and scale | Test text contrast at 4.5:1, large text and meaningful graphical/control boundaries at 3:1, and status without color alone. At 200% text, 125/150/200% Windows scaling, and narrow window widths, controls remain accessible without bad clipping. Horizontal scroll may be intrinsic to timeline detail, with a reflowed clip-list alternative. |
| Pointer, motion, contrast | Meet at least 24×24 CSS px WCAG target minimum or its spacing exceptions. Prefer larger common touch targets. Test both Windows Contrast themes, CSS forced-colors and reduced motion. |
| Playback and captions | Provide named Play/Pause, seek, volume, mute, track toggle and frame-step where appropriate. Expose elapsed and total time, editable transcripts and captions. Avoid surprise playback and announce useful state changes. |
| Error and status | Plain language and correction, including which timestamp or asset. Do not stream high-frequency progress to Narrator. Ensure confirmation text explains consequences and recovery. |

Run the same scripts on target ARM64 WebView2 at normal and high contrast using Windows Narrator and keyboard-only navigation. Add desktop automation for focus order, modal restoration, accessible role/name, zoom and measured contrast. Include mouse-free test of the entire single-clip workflow, screenshots/accessibility tree summaries, and a written manual result by task. Automated tools support the gate. [WCAG 2.2 criteria](https://www.w3.org/TR/WCAG22/) · [Microsoft accessible text guidance](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements)
## Mission 009 image controls

Intro and Outro each have a heading, filename, labeled duration and display mode, and explicit apply/remove actions. Composition exposes controls that seek to named segments. Render notices and errors use the Studio status and alert regions. Native picker labels, whole-workflow tab order, Narrator announcements, actual Windows display scaling and contrast remain independent verification items.

Mission 009 observed named controls and visible focus in the WebView, keyboard entry in native file dialogs, a live Narrator focus pass on image duration and mode, and actual 175%/200% Windows display scaling and 124% text sizing. The original 200% and 100% settings were restored. WebView checks covered 580/760/960 px widths, inspector collapse, forced colors and reduced motion. An uninterrupted physical keyboard-only workflow and spoken Narrator announcements remain to be verified.

## Mission 010 checks

Physical Ctrl+Shift+S opened the native Save As picker from the trim input and playback slider on the final 0.1.7 package. Tab and Escape were exercised in native workflows and the unsaved project prompt. Narrator showed actual reading focus and its Speech Recap contained the app-load, skip-link and Studio heading strings. An audible end-to-end pass and a complete uninterrupted keyboard-only workflow remain open. Display and text tests restored Windows 200% scale and 100% text.
