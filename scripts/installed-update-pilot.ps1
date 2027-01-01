param([switch]$Apply)
$ErrorActionPreference='Stop'
function Get-NsisPayloadHash([string]$Path) {
    # Tauri patches this marker in the embedded NSIS payload and restores the portable EXE.
    $bytes = [IO.File]::ReadAllBytes($Path)
    $image = [Text.Encoding]::Latin1.GetString($bytes)
    $tag = '__TAURI_BUNDLE_TYPE_VAR_UNK'
    $offset = $image.IndexOf($tag, [StringComparison]::Ordinal)
    if ($offset -lt 0 -or $offset -ne $image.LastIndexOf($tag, [StringComparison]::Ordinal)) { throw 'The unique Tauri bundle marker is missing.' }
    [Text.Encoding]::ASCII.GetBytes('NSS').CopyTo($bytes, $offset + $tag.Length - 3)
    return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
}

$project = Split-Path $PSScriptRoot
Set-Location -LiteralPath $project
$base = (Resolve-Path '.toolchain/mission-021').Path
$first = Join-Path $base 'pilot/0.1.17/setup.exe'
$next = Join-Path $base 'pilot/0.1.18/setup.exe'
$install = Join-Path $env:LOCALAPPDATA 'XEN Creator Studio Development'
$exe = Join-Path $install 'XEN Creator Studio.exe'
$data = Join-Path $env:LOCALAPPDATA 'local.xen.media-downloader.pilot'
$ownerSettings = Join-Path $env:LOCALAPPDATA 'local.xen.media-downloader/settings.json'
$ownerHash = (Get-FileHash -LiteralPath $ownerSettings).Hash
foreach ($setup in $first,$next) {
    $expected=Get-Content -LiteralPath (Join-Path (Split-Path $setup) 'hashes.json') -Raw | ConvertFrom-Json | Where-Object { [IO.Path]::GetFileName($_.Path) -eq 'setup.exe' }
    if (!$expected -or (Get-FileHash -LiteralPath $setup).Hash -ne $expected.Hash) { throw 'Pilot setup hash mismatch' }
}
if (Test-Path -LiteralPath $exe) {
    if ((Get-Item -LiteralPath $exe).VersionInfo.FileVersion -ne '0.1.17') { throw 'Existing pilot is a different version.' }
} else {
    $result = Start-Process -FilePath $first -ArgumentList ('/S /D=' + $install) -PassThru -Wait
    if ($result.ExitCode -ne 0 -or !(Test-Path -LiteralPath $exe)) { throw "Pilot setup exited $($result.ExitCode)." }
}
$uiExeHash=(Get-FileHash -LiteralPath $exe).Hash
$artifactExe=Join-Path (Split-Path $first) 'XEN Creator Studio.exe'
if($uiExeHash -ne (Get-NsisPayloadHash $artifactExe)){throw 'Installed pilot executable differs from its package'}
$pin = Get-Content '.toolchain/mission-020/frozen-manifest.json' -Raw|ConvertFrom-Json
foreach($entry in $pin.files|Where-Object {$_.path -like 'tools*' -or $_.path -like 'licenses*'}){
    if((Get-FileHash -LiteralPath (Join-Path $install $entry.path)).Hash -ne $entry.sha256){throw "Installed item differs: $($entry.path)"}
}
$evidence = (New-Item -ItemType Directory -Path (Join-Path $base 'installed') -Force).FullName
$wsh = New-Object -ComObject WScript.Shell
$start = [Environment]::GetFolderPath('Programs')
$desktop = [Environment]::GetFolderPath('DesktopDirectory')
$shortcuts = @(foreach($folder in $start,$desktop){
    Get-Item -LiteralPath (Join-Path $folder 'XEN Creator Studio Development.lnk') -ErrorAction SilentlyContinue | ForEach-Object {
        $link=$wsh.CreateShortcut($_.FullName)
        if ($link.TargetPath -eq $exe) {
            [ordered]@{path=$_.FullName;target=$link.TargetPath;workingDirectory=$link.WorkingDirectory;icon=$link.IconLocation}
        }
    }
})
if(!$shortcuts.Count){throw 'No pilot shortcut resolved to the installed executable'}
$registration=@(Get-ItemProperty 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Uninstall/*' | Where-Object DisplayName -eq 'XEN Creator Studio Development' |
    Select-Object DisplayName,DisplayVersion,InstallLocation,DisplayIcon,UninstallString)
if(!$registration.Count){throw 'No per-user XEN pilot uninstall registration'}
$state=[ordered]@{path=$exe;version='0.1.17';executableSha256=$uiExeHash;shortcuts=$shortcuts;registration=$registration}
$state|ConvertTo-Json -Depth 5|Set-Content -LiteralPath (Join-Path $evidence 'before.json')

$null=New-Item -ItemType Directory -Path $data -Force
$settings=Join-Path $data 'settings.json'
if(!(Test-Path -LiteralPath $settings)){
    $fixture=(New-Item -ItemType Directory -Path (Join-Path $env:TEMP ('XEN-021-Migration-'+[Guid]::NewGuid().ToString('N')))).FullName
    $archive = Join-Path $project '.toolchain/mission-020/evidence/Ordered sequence.mp4'
    $media = Join-Path $fixture 'Migration history fixture.mp4'
    Copy-Item -LiteralPath $archive -Destination $media
    $history=[ordered]@{id=[Guid]::NewGuid().ToString();title='Migration history fixture';path=$media;duration=36;container='mp4';completedAt=1795475357;size=(Get-Item $media).Length}
    [ordered]@{folder=$fixture;history=@($history);queue=@();recovery=$null}|ConvertTo-Json -Depth 5|Set-Content -LiteralPath $settings
}
$settingsHash=(Get-FileHash -LiteralPath $settings).Hash
$backup = (New-Item -ItemType Directory -Path (Join-Path $env:LOCALAPPDATA ('XEN-Pilot-Rollback-'+[Guid]::NewGuid().ToString('N')))).FullName
Copy-Item -LiteralPath $settings -Destination $backup
if((Get-FileHash -LiteralPath (Join-Path $backup 'settings.json')).Hash -ne $settingsHash){throw 'Migration backup did not match'}
$env:XEN_DESKTOP_EXE=$exe
$env:XEN_TEST_MISSION016='1'
$env:XEN_TEST_STUDIO='1'
$env:XEN_TEST_MISSION021_MODE='Updater'
$env:XEN_PILOT_NEXT_SETUP=$next
$env:XEN_PILOT_APPLY=if($Apply){'1'}else{'0'}
$env:XEN_TEST_DESKTOP_ROOT=Join-Path $env:TEMP 'XEN-Mission-021-Pilot'

$ErrorActionPreference='Continue'
node scripts/integration.mjs --desktop 2>&1|Tee-Object -FilePath (Join-Path $base 'updater-replay.log')
$code=$LASTEXITCODE
$ErrorActionPreference='Stop'
if ((Get-FileHash -LiteralPath $ownerSettings).Hash -ne $ownerHash){throw 'Owner settings changed'}
if ($code){exit $code}
$downgradeExit = $null
if($Apply){
    $deadline=(Get-Date).AddSeconds(90)
    do{
        Start-Sleep -Milliseconds 500
        $item=Get-Item -LiteralPath $exe -ErrorAction SilentlyContinue
        $running=Get-Process -Name 'XEN Creator Studio' -ErrorAction SilentlyContinue | Where-Object Path -eq $exe
    }until(($item.VersionInfo.FileVersion -eq '0.1.18' -and $running) -or (Get-Date) -gt $deadline)
    if($item.VersionInfo.FileVersion -ne '0.1.18' -or !$running){throw 'The installed update did not restart at version 0.1.18'}
    if((Get-FileHash -LiteralPath $exe).Hash -ne (Get-NsisPayloadHash (Join-Path (Split-Path $next) 'XEN Creator Studio.exe'))){throw 'Updated executable hash differs'}
    $downgrade = Start-Process -FilePath $first -ArgumentList ('/S /D=' + $install) -PassThru -Wait
    $downgradeExit = $downgrade.ExitCode
    if ($downgradeExit -eq 0 -or (Get-FileHash -LiteralPath $exe).Hash -ne (Get-NsisPayloadHash (Join-Path (Split-Path $next) 'XEN Creator Studio.exe'))) { throw 'The installer did not reject the downgrade while preserving the working update.' }
}
if((Get-FileHash -LiteralPath $settings).Hash -ne $settingsHash){throw 'Pilot migration settings changed'}
[ordered]@{installedPath=$exe;installedVersion=(Get-Item $exe).VersionInfo.FileVersion;executableSha256=(Get-FileHash -LiteralPath $exe).Hash;testSettingsSha256=$settingsHash;backup=$backup;rejectedDowngradeExit=$downgradeExit;ownerSettingsSha256=$ownerHash}|
    ConvertTo-Json | Tee-Object (Join-Path $evidence 'after.json')
