# XEN Creator Studio — Portable 0.1.33

Use the version-pinned launcher from PowerShell 7 on this Windows ARM64 machine. Close any current XEN window normally first. Start the launcher from the XEN project root.

~~~powershell
pwsh -NoProfile -File ".\scripts\launch-portable-0.1.33.ps1"
~~~

The launcher verifies the frozen manifest and matches the complete portable file inventory. It starts the ARM64 executable beside its pinned tools, requires local NTFS storage, and checks the actual Windows Known Folder results before XEN starts. It uses the installed-feature application with its ordinary AppContainer protection and existing WebView2 runtime. Keep the launcher open until XEN closes normally.

The portable workspace lives at %LOCALAPPDATA%\XEN Creator Studio Portable\0.1.33\workspace. Its profile holds settings, XEN catalogs, worker recovery state and optional pack configuration. Its WebView2 and scratch directories are separate from the installed profile. The initial Download destination is the portable profile's Downloads folder. The native project and media dialogs still give you access to Windows files you choose. Check the actual Save As and export paths. Keep test sources and outputs in the portable workspace or another deliberately selected folder.

Launch through the script each time. Opening the frozen executable directly skips the profile setup and can use normal installed app data. Close portable XEN before opening the installed copy. The launcher prevents another launcher in the same session and refuses to start while a known XEN process is open. XEN's own single-instance plugin uses the common app identifier. Different Windows sessions can still compete for this device's RAM, CPU and storage.

Voice and recognition are optional. Install a previously verified local pack through its Studio control when needed. Each portable profile owns its pack registration, generated outputs and caches. Keep the installed app's writable profile and model caches separate. [Voice pack guidance](XEN_MISSION_024B_REPORT.md) · [Recognition pack guidance](XEN_MISSION_025_REPORT.md)

Portable 0.1.33 is an interim controlled-use option on the qualified host. Installer upgrade, uninstall and rollback have a separate qualification gate. Keep the existing installed Desktop shortcut for 0.1.19. [Qualification report](XEN_MISSION_026F_REPORT.md) · [Launcher](../../scripts/launch-portable-0.1.33.ps1)
