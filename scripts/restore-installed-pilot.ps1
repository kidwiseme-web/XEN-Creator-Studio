$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path $PSScriptRoot)
$base = (Resolve-Path '.toolchain/mission-021').Path
$evidence = Join-Path $base 'installed'
$prior = Get-Content -LiteralPath (Join-Path $evidence 'before.json') -Raw | ConvertFrom-Json
$after = Get-Content -LiteralPath (Join-Path $evidence 'after.json') -Raw | ConvertFrom-Json
$install = Join-Path $env:LOCALAPPDATA 'XEN Creator Studio Development'
$exe = Join-Path $install 'XEN Creator Studio.exe'
$data = Join-Path $env:LOCALAPPDATA 'local.xen.media-downloader.pilot'
$settings = Join-Path $data 'settings.json'
$setup = Join-Path $base 'pilot/0.1.17/setup.exe'
$manifest = Get-Content -LiteralPath (Join-Path (Split-Path $setup) 'hashes.json') -Raw | ConvertFrom-Json
$expected = $manifest | Where-Object { [IO.Path]::GetFileName($_.Path) -eq 'setup.exe' }
if ($prior.path -ne $exe -or $after.installedPath -ne $exe -or $after.installedVersion -ne '0.1.18') { throw 'A completed isolated upgrade is required for rollback.' }
if ((Get-FileHash -LiteralPath $setup).Hash -ne $expected.Hash) { throw 'Rollback installer did not match its frozen hash.' }
$backup = Join-Path $after.backup 'settings.json'
if ((Get-FileHash -LiteralPath $backup).Hash -ne $after.testSettingsSha256) { throw 'Rollback snapshot did not match its recorded hash.' }
$owner = Join-Path $env:LOCALAPPDATA 'local.xen.media-downloader/settings.json'
$ownerHash = (Get-FileHash -LiteralPath $owner).Hash
foreach ($process in Get-Process -Name 'XEN Creator Studio' -ErrorAction SilentlyContinue | Where-Object Path -eq $exe) {
    if (!$process.CloseMainWindow() -or !$process.WaitForExit(15000)) { throw 'Close the isolated pilot normally before rollback.' }
}
if ((Get-FileHash -LiteralPath $exe).Hash -ne $after.executableSha256) { throw 'The installed pilot does not match the verified upgrade.' }
$uninstaller = Join-Path $install 'uninstall.exe'
$result = Start-Process -FilePath $uninstaller -ArgumentList '/S' -PassThru -Wait
if ($result.ExitCode -ne 0 -or (Test-Path -LiteralPath $exe)) { throw 'Pilot uninstall failed.' }
$survived = (Test-Path -LiteralPath $settings) -and ((Get-FileHash -LiteralPath $settings).Hash -eq $after.testSettingsSha256)
$result = Start-Process -FilePath $setup -ArgumentList ('/S /D=' + $install) -PassThru -Wait
if ($result.ExitCode -ne 0 -or (Get-FileHash -LiteralPath $exe).Hash -ne $prior.executableSha256) { throw 'Rollback did not restore the exact pilot executable.' }
$null = New-Item -ItemType Directory -Path $data -Force
$temp = Join-Path $data ('restore-' + [Guid]::NewGuid().ToString('N') + '.tmp')
$previous = Join-Path $after.backup ('before-restore-' + [Guid]::NewGuid().ToString('N') + '.json')
try {
    Copy-Item -LiteralPath $backup -Destination $temp
    if ((Get-FileHash -LiteralPath $temp).Hash -ne $after.testSettingsSha256) { throw 'Staged snapshot hash differed.' }
    if (Test-Path -LiteralPath $settings) { [IO.File]::Replace($temp,$settings,$previous) }
    else { [IO.File]::Move($temp,$settings) }
} finally { if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp } }
if ((Get-FileHash -LiteralPath $settings).Hash -ne $after.testSettingsSha256 -or (Get-FileHash -LiteralPath $owner).Hash -ne $ownerHash) { throw 'Restored settings or owner settings did not match.' }
[ordered]@{version='0.1.17';path=$exe;executableSha256=$prior.executableSha256;settingsSha256=$after.testSettingsSha256;settingsSurvivedUninstall=$survived;ownerSettingsSha256=$ownerHash} | ConvertTo-Json | Tee-Object -FilePath (Join-Path $evidence 'rollback.json')
