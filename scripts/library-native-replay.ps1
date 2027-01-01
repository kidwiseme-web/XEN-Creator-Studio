param(
    [ValidateSet('0.1.20','0.1.21','0.1.22','0.1.23')][string]$Version='0.1.22',
    [string]$CopyCatalogFrom,
    [switch]$SettingsRetention,
    [switch]$CompletedFixture
)
$ErrorActionPreference='Stop'
Set-Location -LiteralPath (Split-Path $PSScriptRoot)
$lane=switch($Version){'0.1.20'{'mission-022'} '0.1.21'{'mission-022b'} '0.1.22'{'mission-022c'} '0.1.23'{'mission-022c-refinement'}}
$evidence=Join-Path "$PWD/.toolchain/$lane" 'native-desktop'
$null=New-Item -ItemType Directory -Path $evidence -Force
$release=Get-Content .toolchain/mission-021b/activation.json -Raw | ConvertFrom-Json
$live=Join-Path $release.install 'XEN Creator Studio.exe'
$settings=Join-Path $env:LOCALAPPDATA 'local.xen.media-downloader/settings.json'
function Confirm-Live {
    if((Get-FileHash -LiteralPath $live).Hash -ne $release.installedExeSha256 -or
       (Get-FileHash -LiteralPath $settings).Hash -ne $release.ownerSettingsSha256){
        throw 'The installed 0.1.19 baseline differs from its recorded executable or settings hash.'
    }
}
Confirm-Live
if (Get-Process -Name 'XEN Creator Studio' -ErrorAction SilentlyContinue) {
    throw 'Another XEN process uses the same singleton identity. Wait for an idle desktop.'
}
$candidate=Join-Path "$PWD/.toolchain/$lane/candidate" $Version
$pin=Get-Content -LiteralPath (Join-Path $candidate 'hashes.json') -Raw | ConvertFrom-Json
foreach($entry in $pin){if((Get-FileHash -LiteralPath $entry.Path).Hash -ne $entry.Hash){throw 'Frozen hash mismatch.'}}
$root=Join-Path $env:TEMP ('XEN-' + $lane + '-' + [guid]::NewGuid().ToString('N'))
$profile=Join-Path $root 'profile'
$local=Join-Path $profile 'AppData/Local'
$roaming=Join-Path $profile 'AppData/Roaming'
$data=Join-Path $local 'local.xen.media-downloader'
$bin=Join-Path $root 'app'
$fixture=Join-Path $root 'Approved fixture'
foreach($directory in $data,$roaming,$bin,$fixture,(Join-Path $bin 'tools'),(Join-Path $profile 'Downloads')){
    $null=New-Item -ItemType Directory -Path $directory -Force
}
Copy-Item -LiteralPath (Join-Path $candidate 'XEN Creator Studio.exe') -Destination $bin
$tools=Get-Content .toolchain/mission-020/frozen-manifest.json -Raw | ConvertFrom-Json
foreach($entry in $tools.files | Where-Object {$_.path -like 'tools*' -and $_.path -like '*.exe'}){
    if((Get-FileHash -LiteralPath $entry.path).Hash -ne $entry.sha256){throw 'Bundled tool hash mismatch.'}
    Copy-Item -LiteralPath $entry.path -Destination (Join-Path $bin $entry.path)
}
if($CopyCatalogFrom){
    $copy=(Resolve-Path -LiteralPath $CopyCatalogFrom).Path
    if(!$copy.StartsWith((Join-Path $env:TEMP 'XEN-'),[StringComparison]::OrdinalIgnoreCase) -or
       [IO.Path]::GetFileName($copy) -ne 'media-library.sqlite3'){
        throw 'Use a catalog from a disposable XEN test profile.'
    }
    Copy-Item -LiteralPath $copy -Destination $data
}
$copied=Join-Path $data 'settings.json'
if($SettingsRetention){
    $old=Get-Content -LiteralPath $settings -Raw | ConvertFrom-Json
    if($old.recovery -or @($old.queue | Where-Object {$_}).Count){
        throw 'An active owner queue or recovery record cannot be started in the disposable profile.'
    }
    Copy-Item -LiteralPath $settings -Destination $copied
} else {
    Copy-Item -LiteralPath '.toolchain/mission-009-fixtures/Silent.mkv' -Destination (Join-Path $fixture 'Short silent.mkv')
    Copy-Item -LiteralPath '.toolchain/mission-009-fixtures/Audio.mkv' -Destination (Join-Path $fixture 'Creator audio.mkv')
    Get-ChildItem -LiteralPath $fixture -File | Get-FileHash | ConvertTo-Json | Set-Content (Join-Path $root 'source-hashes.json')
}

if($CompletedFixture){
    if($SettingsRetention){throw 'Use a separate profile for the completed-download fixture.'}
    $video=Join-Path $fixture 'Creator audio.mkv'
    $info=Get-Item -LiteralPath $video
    $entry=[ordered]@{
        id=[guid]::NewGuid().ToString()
        title='Completed QA fixture'
        path=$video
        duration=8
        container='mkv'
        completedAt=[DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
        size=$info.Length
    }
    [ordered]@{folder=(Join-Path $profile 'Downloads');history=@($entry);queue=@();recovery=$null} |
        ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $copied
}
$env:USERPROFILE=$profile
$env:LOCALAPPDATA=$local
$env:APPDATA=$roaming
$known=& pwsh -NoProfile -Command '[Environment]::GetFolderPath([Environment+SpecialFolder]::LocalApplicationData)'
if($known -ne $local){throw 'Windows known-folder isolation failed.'}
$env:WEBVIEW2_USER_DATA_FOLDER=Join-Path $root 'webview'
Get-ChildItem Env: | Where-Object {$_.Name -match '^(XEN_(TEST|DEV)_|WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS$)'} |
    ForEach-Object {[Environment]::SetEnvironmentVariable($_.Name,$null,'Process')}
$hash=(Get-FileHash -LiteralPath (Join-Path $bin 'XEN Creator Studio.exe')).Hash
$expected=($pin | Where-Object {[IO.Path]::GetFileName($_.Path) -eq 'XEN Creator Studio.exe'}).Hash
if($hash -ne $expected){throw 'The replay executable differs from the frozen application.'}
$clock=[Diagnostics.Stopwatch]::StartNew()
$process=Start-Process -FilePath (Join-Path $bin 'XEN Creator Studio.exe') -WorkingDirectory $bin -PassThru
while(!$process.MainWindowHandle -and !$process.HasExited -and $clock.Elapsed.TotalSeconds -lt 25){
    Start-Sleep -Milliseconds 100
    $process.Refresh()
}
if(!$process.MainWindowHandle){throw 'The frozen candidate did not present its normal Windows app window.'}
$record=[ordered]@{version=$Version;pid=$process.Id;exe=$process.Path;sha256=$hash;root=$root;data=$data;fixture=$fixture;startupToMainWindowMs=$clock.ElapsedMilliseconds;settingsRetention=[bool]$SettingsRetention}
if($SettingsRetention){
    Start-Sleep -Seconds 2
    if(!$process.CloseMainWindow() -or !$process.WaitForExit(15000)){throw 'Disposable settings replay did not exit normally.'}
    $record.settingsSha256=(Get-FileHash -LiteralPath $copied).Hash
    $record.historyRows=@((Get-Content -LiteralPath $copied -Raw | ConvertFrom-Json).history).Count
    if($record.settingsSha256 -ne $release.ownerSettingsSha256 -or $record.historyRows -ne $release.historyCount){
        throw 'The disposable legacy settings changed on idle startup.'
    }
}
Confirm-Live
$name=if($SettingsRetention){'settings-retention.json'}elseif($CompletedFixture){'download-bridge.json'}else{'desktop.json'}
$record | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $evidence $name)
$record | ConvertTo-Json
