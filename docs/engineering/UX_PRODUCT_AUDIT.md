# XEN desktop UX and visual audit

## Observed flow

The extracted Mission 013 revision 3 baseline ran on Windows ARM64. The audit observed the real desktop at the existing 200% scale. Launch with isolated settings, then select each item in the left navigation to reproduce the first five observations. Use an authorized synthetic clip for Studio. The same dark tokens and shell span all five views.

| Step | Observed desktop evidence |
| --- | --- |
| 1 · Download | Start at the empty queue. A large title, two mode tabs, URL field, destination and history form clear groups. Disabled Analyze and Start/resume have limited explanation beyond the placeholder and queue empty state. |
| 2 · Home | Two well-separated, visually equivalent action cards lead directly to Download and Studio. They duplicate persistent navigation affordances but give better first-use explanations. |
| 3 · Settings | Destination and opt-in Clipboard panels use consistent labels and spacing. The same destination and clipboard concepts also appear in Download. |
| 4 · Help | Getting started, shortcuts, privacy and version appear as scannable cards. Keyboard chords share one dense line and Ctrl+E was documented without reliable WebView behavior. |
| 5 · Studio | The empty preview clearly offers Import video. Title actions and an inspector remain visible even without media. During import the operation panel states its phase and offers cancel. Loaded preview, inspector and trim consume vertical space. |
| 6 · Native integration | The archived test produced a Windows Firewall prompt after importing a fixture. This interrupts focus and does not establish that the app requires an inbound exception. The native Save dialog, typed trim error, success notice and narrow emulation are covered in the QA report. |

## Prioritized findings

| Order | Issue, severity and complexity | Dependency and acceptance |
| --- | --- | --- |
| 1 | **High · Low**. Documented keyboard Export could fail from the WebView. Save's busy state moved focus and Narrator repeated confirmation. | XEN-A11Y-001/002. Each supported Ctrl+E context opens one picker. Text editing and modal input retain focus. One Save activation results in one audible or Speech Recap confirmation. Record the actual revision. |
| 2 | **High · Medium**. A Windows Firewall prompt can block first-use import on an extracted development path. | XEN-SEC-001 and XEN-REL-003. Reproduce on a clean standard account and identify the exact listener/process. Test startup and core work without additional inbound permissions. |
| 3 | **Medium · Medium**. The transport, preview and inspector compete for vertical space at narrow widths. Existing collapsed inspector is useful. | Preserve media aspect and clearly visible focus. At 175% and 200%, keyboard users can reach Trim, image controls, preview, and Export without horizontal panning. Verify touch separately. |
| 4 | **Medium · Low**. Empty/disabled Download controls do not distinguish waiting for a valid link, an empty queue and other unavailable states. | Show one actionable reason near the affected control, and leave accessible status in the reading order. Test valid/invalid entry, empty queue and paused restart. |
| 5 | **Medium · Medium**. Reopening a project asks for several source selections. The workflow protects file grants but each step needs a clearly identified file and remaining action. | Keep explicit approval and file identity. Test missing, changed and valid sources, and explain why a file is requested without forcing a broad folder grant. |
| 6 | **Low · Low**. Help and Settings repeat terminology for clipboard and actions. Home is useful as a first-use entry point. | Align labels and state in Download, Settings and Help. Preserve the user's current visual layout. Test navigation and shortcut discoverability before adding content. |

Use Adobe Premiere's separation of editing and export tasks as a reference for predictable status and focused panels. Apply Windows keyboard order and visual feedback guidance to the existing XEN shell. Contrast ratios, tactile targets and complete screen-reader speech require separate evidence. [Windows keyboard interaction](https://learn.microsoft.com/en-us/windows/apps/design/input/keyboard-interactions) · [Windows visual feedback](https://learn.microsoft.com/en-us/windows/apps/develop/input/guidelines-for-visualfeedback) · [Premiere workspaces](https://helpx.adobe.com/premiere/desktop/get-started/tour-the-workspace/what-are-workspaces.html) · [QA report](../QA_REPORT.md)

The frozen candidate fixed Ctrl+E for the three sampled focus states. Narrator still repeated the Save confirmation after one activation. Cancelling during isolated Studio preparation prevented output but showed a Download error label and a cancellation-in-progress notice. See XEN-STUDIO-002 for acceptance. [Composition screenshot](../../.toolchain/mission-014-qa-1795367128456/composition-export.png) · [Narrow forced-colors emulation](../../.toolchain/mission-014-qa-1795367128456/studio-narrow-forced-colors.png)


## Mission 015 targeted changes

The archived 0.1.10 Save trace mapped two Narrator entries to one application completion update. A separate additions-only status yielded one observed entry in a controlled baseline trial. The 0.1.11 candidate uses that behavior while retaining a visible confirmation and the Save state. Cancel has a transient pending state tied to its operation. The terminal state returns the Studio controls to idle and reports the export outcome. A final direct Narrator test still said “Export cancelled” twice, and the first combined run exposed a Windows network prompt. See the [QA report](../QA_REPORT.md).


## Mission 018 Windows implementation audit

The two screenshot sets come from the actual ARM64 application, using each frozen executable, a fresh app-data directory, and the same fixture and window setup. The WebView screenshot contains app content. The Windows file pickers were operated on the real desktop. Repeated screenshots from the same scope are linked below.

| Step | Observed health and change | Windows screenshots |
| --- | --- | --- |
| 1. Home | Healthy entry points. The candidate retains both tasks and describes their outputs. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/01-home.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/01-home.png) |
| 2. Download | Clear input and destination. Inline HTTPS guidance and a batch-queue action improve the empty state. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/02-download-empty.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/02-download-empty.png) |
| 3. Empty Studio | Import now sits in a compact setup panel. Before import the header offers Open project and keeps the empty inspector out of the way. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/03-studio-empty.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/03-studio-empty.png) |
| 4. Settings | Folder and clipboard remain in dedicated sections. The clipboard label has a larger interaction area. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/04-settings.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/04-settings.png) |
| 5. Help | Existing workflow, shortcuts and privacy guidance remain reachable from the same navigation. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/05-help.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/05-help.png) |
| 6. Studio after import | The baseline exposed the source and codecs. The candidate adds quick links and brings the playback controls up. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/06-studio-imported.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/06-studio-imported.png) |
| 7. Studio playback | Real playback and Pause were observed. The transport remains visible earlier in the page. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/07-studio-playback.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/07-studio-playback.png) |
| 8. Studio export | Rendering shows phase context, percentage when reported, and Cancel. The finished file still goes through verification. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/08-studio-export.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/08-studio-export.png) |
| 9. Download activity | The captured phase is the queue's active analysis stage. It identifies the active job and keeps cancellation available. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/09-download-progress.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/09-download-progress.png) |
| 10a. Download error | The blocked test URL produces the original accessible error with clearer visual separation. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/10a-download-error.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/10a-download-error.png) |
| 10b. Studio error | An invalid trim stays visible as an alert, with the original editing controls available for correction. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/10b-studio-error.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/10b-studio-error.png) |
| 10c. Studio completion | Verified completion names the saved result. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/10c-studio-complete.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/10c-studio-complete.png) |
| 10d. Download completion | Completed entries retain file and folder actions. | [0.1.13](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/10d-download-complete.png) · [0.1.14](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/10d-download-complete.png) |

The candidate also captured [Studio cancellation](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/10e-studio-cancelled.png) and [required relinking](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/11-relink-required.png). It uses the existing action, backend command and focus mechanisms. No account, notification permission, or settings change is needed for the creator workflow.

### Measured first view

| Measurement, in CSS pixels | Baseline 0.1.13 | Candidate 0.1.14 |
| --- | ---: | ---: |
| WebView height | 763 | 763 |
| Import button top from the viewport origin | 498 | 290 |
| Preview height after import | 383 | 260 |
| Playback scrubber top | 750 | 617 |
| First trim field top | 934 | 801 |
| Direct Trim target | None | Link at 151, then Tab reaches Trim start |

From Studio, import, first Save and export still take one command activation and one file-picker confirmation each, with any necessary filename entry. Trim still needs two boundaries and one apply action. The candidate adds a direct focus target for Trim and removes the need to scroll to the playback scrubber in the measured initial view. The trim input itself still falls below that view. These are placement and interaction measurements. Task time, subjective ease and broader accessibility need separate evidence. [Baseline measurements](../../.toolchain/mission-018/baseline/mission-016-qa-1795451063085/composition-results.json) · [Candidate measurements](../../.toolchain/mission-018/candidate/mission-016-qa-1795451911256/composition-results.json)

### Windows window and content sizes

The normal desktop viewport measured 1,169 × 763 CSS px. The native maximize button increased it to 1,426 × 862. Import stayed visible in both layouts and with 125% WebView content zoom. Horizontal overflow stayed at zero across the three captures. OS-level text sizing, a second Windows scale setting and physical touch remain untested.

[Normal Studio](../../.toolchain/mission-018/layout/mission-016-qa-1795452703641/studio-normal.png) · [Maximized Studio](../../.toolchain/mission-018/layout/mission-016-qa-1795452703641/studio-maximized.png) · [Maximized Studio at 125%](../../.toolchain/mission-018/layout/mission-016-qa-1795452703641/studio-maximized-125-percent-webview.png) · [Layout measurements](../../.toolchain/mission-018/layout/mission-016-qa-1795452703641/layout-results.json)
