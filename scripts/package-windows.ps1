param([switch]$Pilot)
$ErrorActionPreference = 'Stop'
if ($Pilot) { throw 'Mission 021 pilot artifacts are frozen. Replay the verified installers with scripts/installed-update-pilot.ps1.' }
$root = Split-Path $PSScriptRoot
Set-Location -LiteralPath $root
$base = (New-Item -ItemType Directory -Path '.toolchain/mission-021b' -Force).FullName
$pin = Get-Content '.toolchain/mission-020/frozen-manifest.json' -Raw | ConvertFrom-Json
foreach ($entry in $pin.files | Where-Object {$_.path -like 'tools*' -or $_.path -like 'licenses*'}) {
    $path = if ($entry.path -like 'tools*') { Join-Path $root $entry.path } else { Join-Path $pin.extracted $entry.path }
    if ((Get-FileHash -LiteralPath $path).Hash -ne $entry.sha256) { throw "Bundled tool or notice differs: $($entry.path)" }
}
$env:CARGO_HOME = "$root/.toolchain/cargo"
$env:RUSTUP_HOME = "$root/.toolchain/rustup"
$env:PATH = "$env:CARGO_HOME/bin;$env:PATH"
$env:CARGO_BUILD_JOBS = '2'
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_PROFILE_DEV_INCREMENTAL = 'false'
$installer = "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
$vs = & $installer -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.ARM64 -property installationPath
if (!$vs) { throw 'Microsoft Visual Studio ARM64 build tools are required.' }
$env:XEN_VS_DEV_CMD = Join-Path $vs 'Common7/Tools/VsDevCmd.bat'
$output = Join-Path $root 'src-tauri/target/aarch64-pc-windows-msvc/release'
$destination = (New-Item -ItemType Directory -Path (Join-Path $base 'candidate') -Force).FullName
function Build-Installer([string]$version) {
    $folder = Join-Path $destination $version
    if (Test-Path -LiteralPath $folder) { throw "Frozen package already exists: $folder" }
    $options = ' --target aarch64-pc-windows-msvc --features installed --bundles nsis --ci --no-sign --config src-tauri/tauri.installer.conf.json'
    cmd.exe /d /s /c ('""%XEN_VS_DEV_CMD%" -arch=arm64 -host_arch=arm64 && npm.cmd run tauri -- build' + $options + '"') |
        Tee-Object -FilePath (Join-Path $base "candidate-$version-build.log")
    if ($LASTEXITCODE) { throw "Native release build $version exited $LASTEXITCODE." }
    $setup = Get-ChildItem -LiteralPath (Join-Path $output 'bundle/nsis') -File -Filter "*_${version}_arm64-setup.exe" | Select-Object -First 1
    if (!$setup) { throw "No ARM64 setup output for $version." }
    $folder = (New-Item -ItemType Directory -Path $folder).FullName
    Copy-Item -LiteralPath $setup.FullName -Destination (Join-Path $folder 'setup.exe')
    Copy-Item -LiteralPath (Join-Path $output 'XEN Creator Studio.exe') -Destination (Join-Path $folder 'XEN Creator Studio.exe')
    Get-ChildItem -LiteralPath $folder -File | Get-FileHash | Select-Object Hash,Path |
        ConvertTo-Json | Set-Content -LiteralPath (Join-Path $folder 'hashes.json')
}
Build-Installer '0.1.19'
