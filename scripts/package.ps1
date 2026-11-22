$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    function Assert-Arm64($path, [switch]$Gui) {
        $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($path))
        try {
            if ($reader.ReadUInt16() -ne 0x5a4d) { throw "Missing DOS header in $path" }
            $reader.BaseStream.Position = 0x3c
            $pe = $reader.ReadInt32()
            $reader.BaseStream.Position = $pe
            if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0xaa64) {
                throw "Expected an ARM64 PE executable at $path"
            }
            if ($Gui) {
                $reader.BaseStream.Position = $pe + 24 + 68
                if ($reader.ReadUInt16() -ne 2) { throw "Expected a GUI executable at $path" }
            }
        } finally { $reader.Dispose() }
    }

    $version = (Get-Content -LiteralPath 'src-tauri/tauri.conf.json' -Raw | ConvertFrom-Json).version
    $binary = Join-Path $root 'src-tauri/target/aarch64-pc-windows-msvc/release/xen-media-downloader.exe'
    Assert-Arm64 $binary -Gui
    $tools = @('yt-dlp.exe', 'ffmpeg.exe', 'ffprobe.exe', 'deno.exe')
    foreach ($tool in $tools) { Assert-Arm64 (Join-Path $root "tools/$tool") }

    $output = Join-Path $root 'artifacts'
    [IO.Directory]::CreateDirectory($output) | Out-Null
    $archive = Join-Path $output "XEN-Media-Downloader-$version-win-arm64.zip"
    $nonce = [guid]::NewGuid().ToString('N')
    $staging = Join-Path $root ".toolchain/portable-$nonce"
    $pending = Join-Path $output "xen-$nonce.tmp"
    [IO.Directory]::CreateDirectory("$staging/tools") | Out-Null
    [IO.Directory]::CreateDirectory("$staging/licenses") | Out-Null
    try {
        Copy-Item -LiteralPath $binary -Destination "$staging/XEN Media Downloader.exe"
        foreach ($tool in $tools) {
            Copy-Item -LiteralPath "tools/$tool" -Destination "$staging/tools/$tool"
        }
        Copy-Item -LiteralPath 'docs/licenses/ffmpeg.txt','docs/licenses/yt-dlp.txt','docs/licenses/deno.txt' -Destination "$staging/licenses"
        Copy-Item -LiteralPath 'docs/PORTABLE.txt' -Destination "$staging/README.txt"
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::CreateFromDirectory($staging, $pending, [IO.Compression.CompressionLevel]::Fastest, $false)
        [IO.File]::Move($pending, $archive, $true)
        Get-FileHash -LiteralPath $archive
    } finally {
        $resolved = (Resolve-Path -LiteralPath $staging).Path
        $expected = (Resolve-Path -LiteralPath (Join-Path $root '.toolchain')).Path + [IO.Path]::DirectorySeparatorChar
        if ($resolved.StartsWith($expected + 'portable-', [StringComparison]::OrdinalIgnoreCase)) {
            Remove-Item -LiteralPath $resolved -Recurse -Force
        }
        if (Test-Path -LiteralPath $pending) { Remove-Item -LiteralPath $pending }
    }
} finally { Pop-Location }
