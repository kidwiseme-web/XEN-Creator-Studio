
# Mission 011 Studio accessibility evidence

The extracted 0.1.8 Windows ARM64 app ran under Windows 11 on the Surface Pro X. Recovery is a persistent focusable status with atomic announcement semantics, runtime errors can receive focus, and the unsaved-project dialog exposes the descriptive message through aria-describedby.

## Keyboard and assistive technology

Windows Tab and Shift+Tab displayed a visible outline and moved through New project, Open project, Save project, Save As, and Export MP4 in the observed sequences. Tab, Enter and the native filename field reopened the saved project and Enter confirmed the video, intro and outro reattachment pickers. Native dialogs for initial import, both images, save, export and Save As also accepted keyboard input. The desktop harness used WebView control and programmatic focus elsewhere. A separate keyboard sequence reached Import video with Tab, confirmed the native picker with Enter, opened the unsaved prompt with Alt+F4, and checked that Escape kept the edit and restored Studio heading focus. Repeating Alt+F4 then Tab and Enter chose Discard changes and closed the synthetic project. One uninterrupted keyboard-only workflow from launch through image and trim editing to export remains open.

Windows Narrator Speech Recap displayed the XEN window, Web content and Studio regions, and the labels “Export MP4, button”, “Save As, button” and “Save project, button”. Speech Recap is the recorded speech-engine output. The run did not capture audible audio or confirm trim, image settings, dynamic progress, error or recovery speech. The invalid-trim error appeared as a focusable alert in the desktop harness. Narrator was returned to Off in Windows Settings.

## Display and touch

The actual device ran the complete composition workflow at 200% display scaling. A live Studio check at 175% kept the toolbars, preview and inspector visible, with keyboard focus visible on New project. At Windows text size 124%, Studio displayed enlarged headings, navigation, action buttons and the inspector without visible clipping in the initial workspace. The native Night sky contrast theme applied system colors to Studio and retained a visible Tab focus outline. Studio navigation worked with Windows animation effects disabled. These are display and navigation spot checks.

The extracted WebView separately passed narrow-width checks at 960, 760 and 580 CSS pixels with forced colors and reduced motion emulated. Physical touch gestures remain unverified. Original Windows settings were restored to 200% scale, 100% text, contrast None, animations On, and Narrator Off.
