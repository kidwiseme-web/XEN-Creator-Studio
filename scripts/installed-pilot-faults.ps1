$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path $PSScriptRoot)
$base = (Resolve-Path '.toolchain/mission-021').Path
$proof = Get-Content -LiteralPath (Join-Path $base 'installed/rollback.json') -Raw | ConvertFrom-Json
$install = Join-Path $env:LOCALAPPDATA 'XEN Creator Studio Development'
$exe = Join-Path $install 'XEN Creator Studio.exe'
$data = Join-Path $env:LOCALAPPDATA 'local.xen.media-downloader.pilot'
$settings = Join-Path $data 'settings.json'
$tool = Join-Path $install 'tools/ffmpeg.exe'
$toolHash = (Get-FileHash -LiteralPath $tool).Hash
$owner = Join-Path $env:LOCALAPPDATA 'local.xen.media-downloader/settings.json'
$ownerHash = (Get-FileHash -LiteralPath $owner).Hash
if ($proof.path -ne $exe -or (Get-FileHash -LiteralPath $exe).Hash -ne $proof.executableSha256 -or (Get-FileHash -LiteralPath $settings).Hash -ne $proof.settingsSha256) { throw 'The pilot must match the verified rollback.' }
if (Get-Process -Name 'XEN Creator Studio' -ErrorAction SilentlyContinue | Where-Object Path -eq $exe) { throw 'Close the isolated installed pilot first.' }
$suffix = '.qa-hold-' + [Guid]::NewGuid().ToString('N')
$settingsHold = $settings + $suffix
$toolHold = $tool + $suffix
try {
    [IO.File]::Move($settings,$settingsHold)
    [IO.File]::WriteAllText($settings,'{"futureSettings":true}')
    $badHash = (Get-FileHash -LiteralPath $settings).Hash
    [IO.File]::Move($tool,$toolHold)
    $env:XEN_DESKTOP_EXE = $exe
    $env:XEN_TEST_MISSION016 = '1'
    $env:XEN_TEST_STUDIO = '1'
    $env:XEN_TEST_MISSION021_MODE = 'InstalledFaults'
    $env:XEN_TEST_DESKTOP_ROOT = Join-Path $env:TEMP 'XEN-Mission-021-Pilot-Faults'
    node scripts/integration.mjs --desktop
    if ($LASTEXITCODE) { throw "Installed fault test exited $LASTEXITCODE." }
    if ((Get-FileHash -LiteralPath $settings).Hash -ne $badHash) { throw 'The incompatible settings file was rewritten.' }
} finally {
    if (Test-Path -LiteralPath $toolHold) { [IO.File]::Move($toolHold,$tool) }
    if (Test-Path -LiteralPath $settingsHold) { [IO.File]::Move($settingsHold,$settings,$true) }
}
if ((Get-FileHash -LiteralPath $settings).Hash -ne $proof.settingsSha256 -or (Get-FileHash -LiteralPath $tool).Hash -ne $toolHash -or (Get-FileHash -LiteralPath $owner).Hash -ne $ownerHash) { throw 'A restored fixture or owner settings did not match its hash.' }
Write-Host 'Settings and runtime tool restored byte-for-byte. Owner profile hash matches.'
