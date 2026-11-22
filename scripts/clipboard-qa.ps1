$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class XenClipboardFixture {
    [DllImport("user32.dll")] public static extern uint GetClipboardSequenceNumber();
    [DllImport("user32.dll")] public static extern bool OpenClipboard(IntPtr owner);
    [DllImport("user32.dll")] public static extern bool CloseClipboard();
}
'@
$clipboard = [Windows.Forms.Clipboard]
$original = $clipboard::GetDataObject()
$saved = [Windows.Forms.DataObject]::new()
if ($null -ne $original) {
    foreach ($format in $original.GetFormats($false)) {
        $value = $original.GetData($format, $false)
        if ($null -ne $value) { $saved.SetData($format, $false, $value) }
    }
}
$sequence = [XenClipboardFixture]::GetClipboardSequenceNumber()
$window = [Windows.Forms.NativeWindow]::new()
$window.CreateHandle([Windows.Forms.CreateParams]::new())
$locked = $false
$modified = $false
[Console]::WriteLine('ready')
try {
    while ($null -ne ($line = [Console]::ReadLine())) {
        if ($line -eq 'restore') { break }
        if ([XenClipboardFixture]::GetClipboardSequenceNumber() -ne $sequence) { throw 'Clipboard changed outside the test.' }
        switch -Regex ($line) {
            '^text (.+)$' {
                $value = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($Matches[1]))
                $clipboard::SetText($value, [Windows.Forms.TextDataFormat]::UnicodeText)
                $modified = $true
            }
            '^empty$' { $clipboard::Clear(); $modified = $true }
            '^lock$' {
                $locked = [XenClipboardFixture]::OpenClipboard($window.Handle)
                if (!$locked) { throw 'Could not acquire the clipboard fixture lock.' }
            }
            '^unlock$' {
                if ($locked) { $null = [XenClipboardFixture]::CloseClipboard(); $locked = $false }
            }
            default { throw 'Unknown clipboard fixture request.' }
        }
        $sequence = [XenClipboardFixture]::GetClipboardSequenceNumber()
        [Console]::WriteLine('ok')
    }
} finally {
    if ($locked) { $null = [XenClipboardFixture]::CloseClipboard() }
    if ($modified) {
        if ([XenClipboardFixture]::GetClipboardSequenceNumber() -ne $sequence) { throw 'External clipboard change preserved.' }
        if ($saved.GetFormats($false).Length -gt 0) { $clipboard::SetDataObject($saved, $true) }
        else { $clipboard::Clear() }
    }
    $window.DestroyHandle()
    [Console]::WriteLine('restored')
}
