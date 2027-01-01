param([ValidatePattern('^[0-9a-f]{32}$')][string]$QualificationId)

$ErrorActionPreference = 'Stop'
if (!$IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'Arm64') {
    throw 'This launcher requires Windows ARM64 and PowerShell 7.'
}
$repo = Split-Path $PSScriptRoot -Parent
$candidate = Join-Path $repo '.toolchain/mission-026e/candidate/0.1.33'
$manifestPath = Join-Path $candidate 'integrity.json'
if ((Get-FileHash -LiteralPath $manifestPath).Hash -ne '412FB624A1B078E3ADE09F60B15AD9AEC26CB7AC49FA7301B64A725E828A2AEE') {
    throw 'The frozen XEN 0.1.33 manifest differs.'
}
$manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
$portable = Join-Path $candidate 'portable'
if ((Get-Item -LiteralPath $portable).Attributes -band [IO.FileAttributes]::ReparsePoint) {
    throw 'The frozen portable directory is redirected.'
}
$entries = @(Get-ChildItem -LiteralPath $portable -Recurse -Force)
$actual = @($entries | Where-Object { !$_.PSIsContainer } | Select-Object -ExpandProperty FullName)
if (($entries | Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint }) -or
    (Compare-Object -ReferenceObject @($manifest.portable.Path) -DifferenceObject $actual)) {
    throw 'The frozen portable directory has missing, unexpected or redirected files.'
}
foreach ($entry in $manifest.portable) {
    $file = Get-Item -LiteralPath $entry.Path
    if (!$file.FullName.StartsWith($portable + '\', [StringComparison]::OrdinalIgnoreCase) -or
        ($file.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        (Get-FileHash -LiteralPath $file.FullName).Hash -ne $entry.Hash) {
        throw 'The frozen portable package failed its file verification.'
    }
}

function Use-LocalDirectory([string]$Path) {
    if (!(Test-Path -LiteralPath $Path)) {
        New-Item -Path $Path -ItemType Directory | Out-Null
    }
    $item = Get-Item -LiteralPath $Path -Force
    if (!$item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "The portable location must be an ordinary directory. $Path"
    }
    $item.FullName
}

$guard = [Threading.Mutex]::new($false, 'Local\XEN.CreatorStudio.Portable.0.1.33')
$held = $false
try {
    try { $held = $guard.WaitOne(0) }
    catch [Threading.AbandonedMutexException] { $held = $true }
    if (!$held) { throw 'A XEN portable launcher is already running in this Windows session.' }
    $session = (Get-Process -Id $PID).SessionId
    $other = Get-Process -Name 'XEN Creator Studio','XEN Portability Development','XEN Media Downloader' -ErrorAction SilentlyContinue |
        Where-Object SessionId -eq $session
    if ($other) { throw 'Close the current XEN window normally before launching portable 0.1.33.' }

    $ownerLocal = [Environment]::GetFolderPath([Environment+SpecialFolder]::LocalApplicationData)
    if (!$ownerLocal -or $ownerLocal -notmatch '^[A-Za-z]:\\') {
        throw 'Portable XEN requires a local application-data directory.'
    }
    $drive = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($ownerLocal))
    if ($drive.DriveType -ne 'Fixed' -or $drive.DriveFormat -ne 'NTFS') {
        throw 'Portable XEN requires a local NTFS application-data directory.'
    }
    $base = Use-LocalDirectory (Join-Path $ownerLocal 'XEN Creator Studio Portable')
    $version = Use-LocalDirectory (Join-Path $base '0.1.33')
    $name = if ($QualificationId) { "qualification-$QualificationId" } else { 'workspace' }
    $root = Use-LocalDirectory (Join-Path $version $name)
    if (Get-ChildItem -LiteralPath $root -Recurse -Force -Attributes ReparsePoint | Select-Object -First 1) {
        throw 'A file or directory in the portable profile redirects to another location.'
    }
    $profile = Use-LocalDirectory (Join-Path $root 'profile')
    $appData = Use-LocalDirectory (Join-Path $profile 'AppData')
    $local = Use-LocalDirectory (Join-Path $appData 'Local')
    $roaming = Use-LocalDirectory (Join-Path $appData 'Roaming')
    $downloads = Use-LocalDirectory (Join-Path $profile 'Downloads')
    $scratch = Use-LocalDirectory (Join-Path $root 'temp')
    $webview = Use-LocalDirectory (Join-Path $root 'webview')

    $paths = @{
        USERPROFILE = $profile
        LOCALAPPDATA = $local
        APPDATA = $roaming
        TEMP = $scratch
        TMP = $scratch
        WEBVIEW2_USER_DATA_FOLDER = $webview
    }
    $remove = @(
        'WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS', 'WEBVIEW2_BROWSER_EXECUTABLE_FOLDER',
        'WEBVIEW2_PIPE_FOR_SCRIPT_DEBUGGER', 'WEBVIEW2_WAIT_FOR_SCRIPT_DEBUGGER',
        'XEN_DEV_APP_DATA_DIR', 'XEN_STUDIO_APPCONTAINER'
    )
    function New-PortableProcess([string]$Program) {
        $info = [Diagnostics.ProcessStartInfo]::new($Program)
        $info.UseShellExecute = $false
        $info.WorkingDirectory = $portable
        foreach ($entry in $paths.GetEnumerator()) { $info.Environment[$entry.Key] = $entry.Value }
        foreach ($variable in $remove) { [void]$info.Environment.Remove($variable) }
        $info
    }

    # Use the same native known-folder function and flags as Tauri's path resolver.
    $interop = @"
using System;
using System.Runtime.InteropServices;

public static class XenKnownFolder
{
    [DllImport("shell32.dll")]
    private static extern int SHGetKnownFolderPath(ref Guid id, uint flags, IntPtr token, out IntPtr path);

    public static string PathFor(Guid id)
    {
        IntPtr path;
        int result = SHGetKnownFolderPath(ref id, 0, IntPtr.Zero, out path);
        try
        {
            Marshal.ThrowExceptionForHR(result);
            return Marshal.PtrToStringUni(path);
        }
        finally
        {
            Marshal.FreeCoTaskMem(path);
        }
    }
}
"@
    $encodedType = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($interop))
    $check = '$ErrorActionPreference = "Stop"; Add-Type -TypeDefinition ([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String("XEN_INTEROP"))); [ordered]@{local=[XenKnownFolder]::PathFor([guid]"f1b32785-6fba-4fcf-9d55-7b8e7f157091");roaming=[XenKnownFolder]::PathFor([guid]"3eb685db-65f9-4cf6-a03a-e3ef65729f3d");downloads=[XenKnownFolder]::PathFor([guid]"374de290-123f-4565-9164-39c4925e467b")} | ConvertTo-Json -Compress'
    $check = $check.Replace('XEN_INTEROP', $encodedType)
    $checkInfo = New-PortableProcess (Join-Path $PSHOME 'pwsh.exe')
    foreach ($arg in '-NoProfile','-NonInteractive','-EncodedCommand',
        [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($check))) {
        $checkInfo.ArgumentList.Add($arg)
    }
    $checkInfo.CreateNoWindow = $true
    $checkInfo.RedirectStandardOutput = $true
    $checker = [Diagnostics.Process]::Start($checkInfo)
    try {
        if (!$checker.WaitForExit(15000)) {
            $checker.Kill()
            throw 'The portable known-folder verification timed out.'
        }
        if ($checker.ExitCode -ne 0) { throw 'The portable known-folder verification failed.' }
        $resolved = $checker.StandardOutput.ReadToEnd() | ConvertFrom-Json
    } finally { $checker.Dispose() }
    if ($resolved.local -ne $local -or $resolved.roaming -ne $roaming -or $resolved.downloads -ne $downloads) {
        throw 'Windows did not resolve all known folders inside the portable profile.'
    }

    $exe = Join-Path $portable 'XEN Creator Studio.exe'
    $child = [Diagnostics.Process]::Start((New-PortableProcess $exe))
    try {
        Write-Output "XEN Creator Studio — Portable 0.1.33 ($($child.Id))"
        Write-Output "Portable data: $root"
        $child.WaitForExit()
        if ($child.ExitCode -ne 0) { throw "Portable XEN exited with code $($child.ExitCode)." }
    } finally { $child.Dispose() }
} finally {
    if ($held) { $guard.ReleaseMutex() }
    $guard.Dispose()
}

