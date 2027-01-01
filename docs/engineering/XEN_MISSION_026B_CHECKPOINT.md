# Mission 026B execution checkpoint

## Intake and baseline

- Archived the byte-exact instruction with SHA-256 `1933A7D9618ADBA913045092805595E3A1B3B682AC4EBB94D1423A350D42837D`.
- Created `codex/xen-mission-026b` from the prior worktree without staging or discarding inherited changes.
- Verified installed 0.1.19 executable and settings by SHA-256. Rehashed all ten entries in each frozen 0.1.27, 0.1.28 and 0.1.29 manifest.
- No owner profile data was created. Independent installer and human qualification remain separate pending gates.

## Implementation checkpoint

- New files `src-tauri/src/studio_catalog.rs`, `src-tauri/src/studio_templates.rs` and `src/ProjectsWorkspace.tsx`. Studio integration uses existing native picker, source relink, publish and animation-independent controls. The first catalog ARM64 offline check and first TypeScript production build passed.
- Added schema 7 for templated projects. Schemas 1–6 remain readable. Built-in definitions carry exact 30 fps clip plans and require an explicit override for a different count or timing. Current template and UI revisions are undergoing compilation and native tests.
- See [completion matrix](XEN_MISSION_026B_COMPLETION_MATRIX.md) for remaining work and priorities.
- Immediate next executable actions are ARM64 and TypeScript template checks, add safe history/recovery and portability, then exercise the integrated production lanes and package one candidate if justified. No 0.1.30 was assigned or frozen at this checkpoint.

## Native qualification and pending desktop replay

- Production Vite build for 0.1.30 completed. The ARM64 test image passed 51 tests with 47 ignored, including catalog copy independence and earlier-revision status, template schema validation, corrupted checkpoint detection and malformed package bounds.
- The native self-contained video package round trip reopened the imported file, decoded the expected 60-frame render, verified original and copied bytes and handled abandoned staging and cancellation in an isolated directory.
- The full six-template AppContainer matrix independently decoded 30/30/60/90/120/120 seconds and preserved source hashes. The first attempt lacked an AppContainer fixture flag. The qualified output is .toolchain/mission-026b/templates-production-isolated.log.
- Save interruption and exact worker interruption recovery passed using named disposable fixtures. The first standalone worker test lacked its fixture path. Use .toolchain/mission-026b/interrupted-project-save.log and interrupted-worker-qualified.log.
- Next: finish the optimized unsigned Windows ARM64 build, replay .toolchain/mission-026b/xen-026b-desktop.ps1 against the exact output with the InstalledFeature switch, freeze only verified bytes, and run the alternating startup comparisons. Keep the independent installer and owner acceptance gates open.

## Exact freeze and desktop qualification

- Frozen unsigned ARM64 0.1.30 contains 11 verified entries, and both desktop replays matched the frozen executable. The populated replay used a separately seeded Unicode project and independently decoded synthetic MP4 solely in a disposable profile. Owner profile hashes remained unchanged.
- Original versus duplicate published reported 2.000 versus 1.000 seconds with independent verified identities, artifact associations and unchanged source. See .toolchain/mission-026b/duplicate-export.log.
- Do not activate or publish the setup. Preserve qualified build bytes for future work. The report lists feature gaps and independent installer, native picker, physical accessibility, playback, signing, licensing and production gates. Mission 027 requires separate direction.
