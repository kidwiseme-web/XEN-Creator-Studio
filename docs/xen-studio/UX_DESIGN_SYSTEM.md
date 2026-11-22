# Desktop interface and workspaces

Research · November 21, 2026

Use graphite surfaces, blue selection and cyan focus. Suggested starting tokens are window #11161D, raised surface #19232E, text #F1F5F9, muted text #B8C5D4, active fill #234A72, focus #79DDF0, warning #FFD28A and error #FF9A9A. Validate actual pairs in every state before shipping. Use Windows Segoe UI Variable with system fallbacks, 14–16 CSS px body text, 4/8/12/16/24 px spacing and modest 6–8 px corners. Use icons with visible or programmatic names and never convey state only by color. Graphite is the default visual direction. Respect Windows high contrast and offer a light theme as design validation allows.

| Workspace | Visible content and persistent state |
| --- | --- |
| Home | Optional later landing with recent projects and last-used workflow. First use still opens Download. |
| Download | Existing link, batch, queue and history. Keep form, scroll, selection and controller across view switches. |
| Studio | Asset bin and preview above a clip list/timeline. Inspector shows time, transforms, mix or export settings for selection. Dock on wide windows, turn inspector into a reachable panel on narrow layouts. |
| AI Tools | Appears after a working local analysis engine ships. Show engine availability, local/external status and cancellable tasks. |
| Publish | Appears first with verified-output packaging and official browser handoff. |
| Settings / Help | Stable entries. Group preferences, diagnostics, user guide, shortcuts and About. |

## Menu and state

Use a shared typed command registry with stable IDs, labels, shortcuts and enablement. Expose app-level commands through native menus when feasible. Put context-specific commands in context menus or inspector. Use a three-dot menu for secondary item actions. One primary action per panel. Repeat a command only where discoverability or OS conventions justify it. Show a compact status bar for current operation and progress. Do not echo verbose progress in toasts.

| Menu | Commands |
| --- | --- |
| File | New/Open Project, Recent, Save (Ctrl+S), Save As (Ctrl+Shift+S), Import, Export, Close Project |
| Edit | Undo, Redo, Cut, Copy, Paste, Delete. Respect focused text fields and explicit clipboard actions. |
| View | Download/Studio, fit/reset zoom, toggle inspector, captions and timeline display |
| Tools | Preferences, available analysis actions, Diagnostics |
| Window | Minimize, maximize/restore, focus workspace, reset layout |
| Help | Getting Started, User Guide, Shortcuts, About |

Ctrl+N/O/S use Windows conventions. Ctrl+Shift+P opens a searchable command list when warranted. F6 cycles major areas, Esc closes the active overlay and returns focus, and native context menus support Shift+F10. Context help appears on keyboard focus as well as hover. Do not hijack shortcuts inside time or caption fields. Disabled commands are explained only when the context calls for them. Hide unavailable feature destinations.

Keep Download dispatch above workspace routing. Serialize project revision and cache view-only selection separately. Switching workspaces leaves the project open. Close, replace and app exit ask Save/Discard/Cancel when dirty. Respect active exports with a clear wait/cancel choice. First-run guidance should be dismissible and limited to Paste link or Import media. Show errors next to the failed operation with a next action. Save and export progress report stage transitions and user-relevant results. [Tauri native menus](https://v2.tauri.app/learn/window-menu/) · [Windows text accessibility](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements)