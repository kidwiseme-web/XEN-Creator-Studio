# Verification matrix

| Requirement | Repeat with | Release evidence |
| --- | --- | --- |
| Default Rust and frontend | `scripts/native.ps1 Test`, `node --test scripts/*.test.mjs` | See Mission 012 results in [QA](../QA_REPORT.md). |
| Durable AppContainer subprocess | `scripts/native.ps1 WorkerLifecycle` | Development ARM64 fixture. |
| Integrated Studio formats, preview and publication | `scripts/native.ps1 StudioIsolated` | Development ARM64 with synthetic CFR/VFR and composition fixtures. |
| Integrated export verification/publish recovery | `scripts/native.ps1 RecoveryIsolated` | Process termination at explicit fixture checkpoints. |
| Filesystem/child/TCP boundary | `scripts/native.ps1 IsolateStudio -Live` | Owned fixture probe on shared Windows launch attributes. |
| Studio duration, handles and exports | `scripts/native.ps1 StudioStability` | Bounded larger fixture. |
| Established Download | `scripts/native.ps1 Integration -Live` plus extracted desktop harness | Mission 011 extracted regression and the latest listed runs in QA. |
| Extracted keyboard, Narrator and touch | Physical Windows input and Speech Recap | Known partial coverage in [accessibility evidence](../xen-studio/MISSION_011_ACCESSIBILITY.md). |
| Release | Unchanged historic hashes and candidate extraction | [Release readiness](../RELEASE_READINESS.md). |


For an opt-in development desktop build, run scripts/native.ps1 BuildIsolated. Launch the staged ARM64 executable with its sibling tools and XEN_STUDIO_APPCONTAINER=1. The Studio status must report “Development AppContainer enabled.” Unset the launch variable and restart to return to the established worker. The historical production binaries are separate. Test-only fault injection is available through WorkerLifecycle and RecoveryIsolated, with synthetic fixtures under .toolchain.


Mission 012 added a real sharing-error retry and the complete named worker and export checkpoint reruns. The path matrix records a passing traversal and hard-link refusal and a blocked live symlink fixture (Windows 1314). The archive-extracted downloader and active Studio shutdown replay passed. The broader gate remains PARTIALLY VERIFIED.
