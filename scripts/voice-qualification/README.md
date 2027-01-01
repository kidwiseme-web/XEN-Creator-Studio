# Mission 024B development voice qualification

Run the commands from the XEN project root on native Windows ARM64. The [qualification report](../../docs/engineering/XEN_MISSION_024B_REPORT.md) gives the exact publisher pins and current evidence.

Place the pinned archives in `.toolchain/mission-024b/acquisition`. Use Python 3.11+ to verify the four main archives and stage their input files. Stage the fifth archive using the PowerShell command. These commands expect fresh staging folders.

```powershell
python scripts/voice-qualification/xen-024b-stage.py .toolchain/mission-024b
& scripts/voice-qualification/xen-024b-benchmark.ps1 -Action StagePhonemizer
& scripts/voice-qualification/xen-024b-benchmark.ps1 -Action Build
& scripts/voice-qualification/xen-024b-benchmark.ps1 -Action BuildModern
& scripts/voice-qualification/xen-024b-benchmark.ps1 -Action Smoke
& scripts/voice-qualification/xen-024b-benchmark.ps1 -Action Modern
& scripts/voice-qualification/xen-024b-benchmark.ps1 -Action Pilot
& scripts/voice-qualification/xen-024b-benchmark.ps1 -Action Coverage
& scripts/voice-qualification/xen-024b-benchmark.ps1 -Action MatrixModern -Engines piper -Lengths short
python scripts/voice-qualification/xen-024b-evidence.py .toolchain/mission-024b
```

Use the project's ARM64 Visual Studio environment from `scripts/native.ps1` when invoking Cargo directly. For the ignored isolation test, compile with `--features studio-appcontainer`, set `XEN_TEST_CURRENT_VOICE_RUNTIME=1`, and run the test filter `native_arm64_worker_isolation_voice_benchmark` with `--ignored --nocapture`. Omit the variable to exercise the legacy comparison.

For the ignored production matrix, set `XEN_TEST_INTEGRATED_WORKER=1` and point `XEN_GENERATED_NARRATION_FIXTURE` at the full `piper-two-paragraphs/audio/1.wav` in the relevant pilot run directory. Run the filter `native_studio_timeline_production_matrix` with the same feature and test flags. It validates the 60-second, 12-clip and 20-clip productions, project serialization, source SHA-256, clip order, the isolated marker and narration levels, and complete independent decoding.

The executable and model files in these runs are disposable qualification dependencies. Keep the test programs restricted to original fixture text. Diagnostic output from third-party phonemizers can contain the input tokens. The production path needs input-safe diagnostic filtering before it receives private scripts.
