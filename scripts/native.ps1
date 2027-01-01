param(
    [ValidateSet('Build', 'Production', 'Check', 'Dev', 'Test', 'Integration', 'Recovery', 'IsolateStudio', 'StudioStability', 'WorkerLifecycle', 'UpdateStorage', 'BuildIsolated', 'StudioIsolated', 'RecoveryIsolated')]
    [string]$Action = 'Build',
    [switch]$Live,
    [string]$StudioFixture,
    [string]$IsolationFixtures
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    if (Test-Path -LiteralPath "$root/.toolchain/cargo/bin/cargo.exe") {
        $env:CARGO_HOME = "$root/.toolchain/cargo"
        $env:RUSTUP_HOME = "$root/.toolchain/rustup"
        $env:PATH = "$env:CARGO_HOME/bin;$env:PATH"
    }
    $env:CARGO_BUILD_JOBS = '1'
    $env:CARGO_PROFILE_DEV_DEBUG = '0'
    $env:CARGO_PROFILE_DEV_INCREMENTAL = 'false'
    $env:CARGO_PROFILE_TEST_DEBUG = '0'
    $env:CARGO_PROFILE_TEST_INCREMENTAL = 'false'
    $vswhere = "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
    if (!(Test-Path -LiteralPath $vswhere)) { throw 'Microsoft Visual Studio Build Tools is required.' }
    $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.ARM64 -property installationPath
    if (!$vs) { throw 'Install the MSVC ARM64 C++ toolset and Windows SDK in Visual Studio Installer.' }
    $env:XEN_VS_DEV_CMD = Join-Path $vs 'Common7/Tools/VsDevCmd.bat'
    if ($Action -eq 'WorkerLifecycle') {
        if (!$StudioFixture) { $StudioFixture = Join-Path $root '.toolchain/mission-009-fixtures/Audio.mkv' }
        $env:XEN_LIFECYCLE_FIXTURES = (Resolve-Path -LiteralPath $StudioFixture -ErrorAction Stop).Path
        $env:XEN_QA_PROBE_EXE = Join-Path $root '.toolchain/studio-access-probe.exe'
        if ($Live) { $env:XEN_ISOLATION_PUBLIC_CONTROL = '1' }
    }
    if ($Action -in 'StudioIsolated', 'RecoveryIsolated') {
        $env:XEN_TEST_INTEGRATED_WORKER = '1'
        $env:XEN_STUDIO_TEST_FIXTURE = (Resolve-Path -LiteralPath '.toolchain/mission-009-fixtures').Path
    }
    if ($Action -in 'Recovery', 'StudioIsolated', 'RecoveryIsolated') {
        if (!$StudioFixture) { $StudioFixture = Join-Path $root '.toolchain/mission-009-fixtures/Audio.mkv' }
        $env:XEN_STUDIO_TEST_INPUT = (Resolve-Path -LiteralPath $StudioFixture -ErrorAction Stop).Path
    }
    if ($Action -in 'IsolateStudio', 'StudioStability') {
        if (!$IsolationFixtures) { $IsolationFixtures = Join-Path $root '.toolchain/mission-009-fixtures' }
        $env:XEN_ISOLATION_FIXTURES = (Resolve-Path -LiteralPath $IsolationFixtures -ErrorAction Stop).Path
        if ($Action -eq 'IsolateStudio' -and $Live) {
            $env:XEN_ISOLATION_PUBLIC_CONTROL = '1'
        }
        if ($Action -eq 'StudioStability') {
            if (!$StudioFixture) { $StudioFixture = Join-Path $root '.toolchain/mission-010-fixtures/Long playback.mp4' }
            $env:XEN_STABILITY_VIDEO = (Resolve-Path -LiteralPath $StudioFixture -ErrorAction Stop).Path
        }
    }
    $command = switch ($Action) {
        'IsolateStudio' { 'cl.exe /nologo /std:c++17 /EHsc /O2 /MT /Fe:.toolchain/studio-access-probe.exe /Fo:.toolchain/studio-access-probe.obj scripts/studio-access-probe.cpp /link ws2_32.lib advapi32.lib && cargo test --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked native_arm64_worker_isolation -- --ignored --nocapture --test-threads=1' }
        'StudioStability' { 'cargo test --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked repeated_studio_work -- --ignored --nocapture --test-threads=1' }
        'StudioIsolated' { 'cargo test --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked --features studio-appcontainer native_studio -- --ignored --nocapture --test-threads=1' }
        'RecoveryIsolated' { 'cargo test --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked --features studio-appcontainer studio::recovery_qa -- --ignored --skip fixture_process --nocapture --test-threads=1' }
        'Recovery' { 'cargo test --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked studio::recovery_qa -- --ignored --skip fixture_process --nocapture --test-threads=1' }
        'WorkerLifecycle' { 'cl.exe /nologo /std:c++17 /EHsc /O2 /MT /Fe:.toolchain/studio-access-probe.exe /Fo:.toolchain/studio-access-probe.obj scripts/studio-access-probe.cpp /link ws2_32.lib advapi32.lib && cargo test --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked --features studio-appcontainer studio::worker -- --ignored --skip worker_fixture --nocapture --test-threads=1' }
        'BuildIsolated' { 'npm.cmd run tauri -- build --target aarch64-pc-windows-msvc --debug --no-bundle --features studio-appcontainer' }
        'Build' { 'npm.cmd run tauri -- build --target aarch64-pc-windows-msvc --debug --no-bundle' }
        'Production' { 'npm.cmd run tauri -- build --target aarch64-pc-windows-msvc --no-bundle' }
        'Check' { 'npm.cmd run build && cargo fmt --manifest-path src-tauri/Cargo.toml -- --check && cargo check --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked' }
        'UpdateStorage' { 'cargo test --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked --features release-pilot update_storage_rejects_insufficient_capacity' }
        'Dev' { 'npm.cmd run tauri -- dev --target aarch64-pc-windows-msvc' }
        'Test' { 'npm.cmd run build && cargo test --manifest-path src-tauri/Cargo.toml --target aarch64-pc-windows-msvc --locked' }
        'Integration' { if ($Live) { 'node scripts/integration.mjs --live' } else { 'node scripts/integration.mjs' } }
    }
    cmd.exe /d /s /c ('""%XEN_VS_DEV_CMD%" -arch=arm64 -host_arch=arm64 && ' + $command + '"')
    $result = $LASTEXITCODE
    if ($result -eq 0 -and $Action -eq 'Build') {
        $binary = Join-Path $root 'src-tauri/target/aarch64-pc-windows-msvc/debug/xen-media-downloader.exe'
        $destination = Join-Path $root 'XEN Media Downloader.exe'
        if (!(Test-Path -LiteralPath $destination)) {
            Copy-Item -LiteralPath $binary -Destination $destination
        }
    }
    exit $result
} finally {
    Pop-Location
}
