# XEN human verification

Use a copy of the frozen, hash-checked ARM64 ZIP and synthetic fixtures. Record candidate executable SHA-256, Windows build, device, account type, WebView2 version, scale, Narrator state and input mode. For each check record PASS, FAIL or NOT TESTED, the action that failed and an evidence path. Keep personal files and settings outside the test. Verify each format with packaged FFprobe and full FFmpeg decode when requested.

| Step | Procedure | Expected result | Result and evidence |
| --- | --- | --- | --- |
| 1 | Start the extracted executable. With a physical keyboard, use Tab, Shift+Tab, Enter and the skip link to visit Home, Download, Studio, Settings and Help. Repeat at 175% and 200% scale and in a narrow native window. | Visual and reading focus follow the workspace. No horizontal page overflow hides a critical control. | |
| 2 | In Studio use Tab and Enter to import a local synthetic MKV. Use the native picker without a mouse. Play, pause, scrub and advance a trim time by a frame. | Focus returns predictably. At both ends, playback matches the applied trim. | |
| 3 | Add separate intro and outro images. Set independent durations and try Fit, Fill and Center. Preview and seek to each segment. | All named controls are reachable. Durations and framing match the preview. | |
| 4 | Press Ctrl+S and name a new project. Press Ctrl+Shift+S to save a copy. Repeat Save As and use Escape. Reopen the copy and reattach its three sources. | The original and copy parse, cancellation leaves the current project intact, and reattachment restores the edit. | |
| 5 | Press Ctrl+E from the Studio heading, an action button and playback slider. Escape closes the native picker. Check text-field editing and an open unsaved dialog. | One export picker from each supported focus state. Editing and modal input remain independent. | |
| 6 | Export to a new path, inspect the H.264/AAC result, and repeat with Cancel operation. On the long fixture, close during render and start again. | Completion follows verification. Cancellation publishes nothing. Restart leaves no worker, owned scratch or false completion. | |
| 7 | Enable Narrator and open Speech Recap with Narrator+Alt+X. Trigger one save, then one export. Test a malformed trim, an unsaved close, a controlled recovery notice, and both image settings. Listen with speakers or headphones. | Exactly one save confirmation per action. Rendering, verification, completion and errors are understandable. Record Speech Recap, reading focus and audible output independently. | |
| 8 | With a physical touchscreen, tap workspace controls, scrub, scroll, and play/pause. Compare native larger text, contrast and reduced motion. | Critical targets remain discoverable and operable. Restore every original Windows setting. | |
| 9 | Download authorized HTTPS in MP4, MP3 and M4A. Try playlist selection, queue pause and restart, cancellation, clipboard opt-in and both history shell commands. | Only selected work runs. Verified history survives restart exactly once per job. | |

## Clean standard Windows account

1. With the owner's approval, a Windows administrator opens Settings → Accounts → Other users → Add account. Use the local-account option if appropriate. Leave the account type at Standard User.
2. Sign in interactively. Copy only the frozen ZIP and approved synthetic fixtures into this account. Extract to a new Unicode path. Verify the package and EXE hashes. Record Windows and WebView2 versions.
3. Start with the four sibling tools, the debug broker opt-in if applicable, and empty account data. Run steps 1–7 and 9. Verify host output, successful restart, cleanup, and intact fixture hashes. Keep these results separate from tests on an independent ARM64 device.
4. If Windows presents a network permission prompt, record it and follow the administrator's approved policy. The test has no requirement to grant a firewall exception. Restore settings and leave account removal to the authorized administrator.

[Microsoft account guide](https://support.microsoft.com/en-us/windows/security/identity-signin/manage-user-accounts-in-windows) · [Narrator Speech Recap](https://support.microsoft.com/en-us/accessibility/windows/narrator/chapter-2-narrator-basics)

## Disposable storage and VM

1. Provision an isolated Windows test VM or an explicitly disposable, size-capped local VHD. Keep the host OS disk, real projects and cloud sync outside this test. Save a VM snapshot and hash all inputs.
2. Direct test app data and export staging to the test disk. Constrain free space there, lock a fixture, then inject read and write faults in controlled test routes. Record the actual error, published-file and history state, stage ownership, and original hashes.
3. In the disposable VM, use its power-off control at recorded staging, verification, publish and journal checkpoints. Restart twice per checkpoint and compare project/receipt integrity. Only an already verified, published output may survive as complete.
4. Record test volume capacity, residual state, cleanup result and candidate hash. Keep process-kill evidence separate from power-loss results.

Account operator ______ · Device ______ · Candidate SHA-256 ______ · Date ______


## Mission 015 Save and Cancel observations

Use the exact 0.1.11 archive described in [release readiness](../RELEASE_READINESS.md). Wait for speech to complete before opening Speech Recap. Record the number of completion entries separately from actual project writes, browser accessibility nodes and the visible banner.

1. Activate the focused Save button once. Confirm one “Project saved.” entry. Repeat using Ctrl+S from a trim field and from a non-editable Studio control. Try two successive saves and allow each to finish.
2. Edit the trim, save, then use the Save As button and Ctrl+Shift+S to write disposable copies. Escape from a subsequent picker. Reopen a copy, reattach the sources, then save again and record each result and focus context.
3. Start an export to a new path. Test Cancel operation in preparation and while FFmpeg is active using the long fixture. Confirm one terminal “Export cancelled.” result, idle controls, and no partial published file. Retry. Repeat with a concurrent Download and verify one history entry and full decode for the Download.
4. Record whether a native Windows Security prompt interrupts the path. Select Cancel if the test is authorized to continue without a firewall exception. Record the process and the actual interruption separately from accessibility and filesystem results.


## Mission 017 owner evidence

**HUMAN-OBSERVED — GENERAL NARRATOR OPERATION CONFIRMED.** The owner saw the Narrator interface, watched it process XEN content, heard the narration, and could follow it during real use on this Surface Pro X. This is direct evidence of audible general operation in the owner's environment. Operation-specific owner observations for Save, Export, Cancel and errors remain **AWAITING OWNER VERIFICATION** if needed for a later qualification stage.

In the optional short check, use a disposable Studio project and record the candidate version. Save once, listen for the completion, start one export, and cancel while the progress panel is active. Report the visible result, audible wording and count, and whether the focus returned to the control used to start the operation. Keep this report separate from Speech Recap, application event counts, and automated input. An absent Recap entry records missing capture evidence. It does not establish that speech was absent.

For local qualification, weigh the owner's observations and application traces alongside positive Recap results. Record any reproducible state, duplicate notification, focus, or speech failure with impact. Require broader operator and assistive-technology coverage for external distribution. [QA record](../QA_REPORT.md)


## Mission 019 0.1.14 walkthrough

The owner deferred the walkthrough. Operation-specific speech and physical-input outcomes are **AWAITING OWNER VERIFICATION**. General audible Narrator operation remains human-observed from Mission 017.

Close XEN normally. Run `pwsh -NoProfile -File .toolchain/mission-019/owner-walkthrough.ps1` from the project root. The script checks the frozen binary and prints its disposable folder. Import its `Audio.mkv`, play and pause, change both trim fields and apply, use Save and Export, then start and cancel a separate export. Reopen the saved project and choose the same original if prompted. With Narrator on, record the visible result, spoken words, number of announcements, and focus for each action. Optionally repeat an action with touch. Close the test window to return to 0.1.13.

## Mission 026B minimum owner walkthrough

An isolated standard-user desktop replay remains the release gate for physical actions. With a disposable development profile and synthetic clips, keyboard-open the native Studio Open dialog, choose a saved .xenproj, and confirm that focus returns to Studio. Open the same dialog again and cancel without changing the project. Relink its source through the native picker, save a new file, export a verified MP4, and reopen it from Projects. Open the portable-project picker and test cancellation before selecting a disposable package. With Narrator, note the spoken result and focus once for each completed action. Human listening and measured device A/V remain separate. [Detailed evidence and remaining gates](XEN_MISSION_026B_REPORT.md)

## Mission 026C minimal physical review

In a disposable profile, create a custom template from a known synthetic project. Export through the Windows picker, then import it in a separate disposable profile. Instantiate it and confirm the plan and focus return. Use linked disposable audio and graphics to save and import a portable project, close and reopen it, and try canceling a second import. Record spoken confirmations once per action and any focus loss. Existing listening, A/V and installer qualification stay independent.
