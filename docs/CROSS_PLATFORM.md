# macOS and Linux build status

Status on January 1, 2027: **not built and not published.** The Home page lists Windows ARM64 and Windows x64 only. Do not add macOS or Linux to the landing page until a tested build exists for that platform.

## Windows-only code paths found

These files call Win32 APIs or use `std::os::windows` directly. They block a macOS or Linux build today.

| File | Windows-only use | Port work needed |
| --- | --- | --- |
| `src-tauri/src/main.rs` | File attributes, Windows path prefixes, ACL checks, COM open-file call, AppContainer helpers | Add a path/platform module. Replace COM file open with the opener plugin. Gate ACL and AppContainer code. |
| `src-tauri/src/process.rs` | Job Objects with kill-on-close and memory limits | Add a non-Windows process runner with child kill on cancel, timeout and stderr capture. |
| `src-tauri/src/process_windows.rs` | `CreateProcessW`, pipe handles, AppContainer SID, restricted token | Keep behind `#[cfg(windows)]`. Do not include on other systems. |
| `src-tauri/src/engine.rs` | `MoveFileExW`, `MetadataExt`, `OsStrExt`, test-only `ExitStatusExt` | Use `fs::rename` with no-overwrite checks on other systems. Gate path and attribute helpers. |
| `src-tauri/src/media_library.rs` | `FILE_FLAG_OPEN_REPARSE_POINT`, shared-read flags, Windows filename normalization, file identity by volume and index | Implement POSIX file identity from device and inode. Replace normalization with Unicode NFC. Gate reparse checks. |
| `src-tauri/src/queue_store.rs` | `MoveFileExW` atomic replace, reparse-point checks, file identity | Implement atomic rename and POSIX identity helpers. |
| `src-tauri/src/studio_media.rs` | `OpenOptionsExt`, reparse-point flags, Windows file identity | BLOCKER for Studio import and export. Add a platform file module. |
| `src-tauri/src/studio_audio.rs` | `FILE_SHARE_READ` open flags | Use a small `open_shared_read` helper per platform. |
| `src-tauri/src/studio_worker.rs` | `CREATE_NO_WINDOW`, process handles, Windows symlink test | Set `creation_flags` only on Windows. Use a Unix symlink in the test. |
| `src-tauri/src/identity_vault.rs` | Windows DPAPI, reparse-point checks | Use the system keychain or a user-only file with mode 0600 on macOS and Linux. Keep DPAPI on Windows. |
| `src-tauri/src/assistant.rs` | Windows DPAPI for provider keys and connector tokens | Same vault abstraction as `identity_vault.rs`. |
| `src-tauri/src/studio_isolation_qa.rs` | AppContainer profiles, ACLs, Win32 network tests | Test only. Gate with `#[cfg(all(test, windows))]`. |
| `src-tauri/src/studio_recovery_qa.rs` | Windows open flags and file identity | Test only. Gate with `#[cfg(all(test, windows))]`. |
| `src-tauri/src/studio_stability_qa.rs` | Windows open flags and process handle count | Test only. Gate with `#[cfg(all(test, windows))]`. |
| `src-tauri/src/studio_portability.rs` | Test-only reparse-point open flags | Test only. Gate with `#[cfg(all(test, windows))]`. |

`src-tauri/Cargo.toml` also declares `windows-sys` for every target. Move it to `[target.'cfg(windows)'.dependencies]` before a non-Windows build.

No macOS or Linux build was produced. No CI workflow for macOS or Linux is enabled because it would fail until the table above is complete. The Windows workflow is `.github/workflows/windows-build.yml`.

## Required steps before publishing

1. Add `src-tauri/src/platform.rs` with file open, atomic replace, file identity, process spawn, secret protect and reveal adapters for Windows and Unix.
2. Gate test-only Windows modules with `#[cfg(all(test, windows))]`.
3. Replace direct Win32 calls in the table with the adapters and remove unconditional `std::os::windows` imports.
4. Put `windows-sys` under a Windows target dependency.
5. Build and test on real macOS (arm64 and x64) and Linux (x64) runners. Package `.dmg` or `.app` for macOS and `.deb` or `.AppImage` for Linux. Include FFmpeg, FFprobe, yt-dlp and Deno builds for each platform and the bundled `assets/library` folder.
6. Test launch, Asset Library preview and save, Studio import and export, download, and update checks on each platform.
7. Add the download links to the Home page only after the release assets exist and pass those tests.
