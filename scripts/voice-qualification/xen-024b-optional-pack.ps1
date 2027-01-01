param([Parameter(Mandatory)][string]$Destination)

$ErrorActionPreference = 'Stop'
$project = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$root = (Resolve-Path (Join-Path $project '.toolchain/mission-024b')).Path
$stage = Join-Path $root 'staged'
$runtime = 'sherpa-onnx-v2.0.3-win-arm64-shared-MT-Release'
$model = 'vits-piper-en_US-ljspeech-medium'
$manifest = Get-Content (Join-Path $project 'src-tauri/src/studio_voice_pack.json') -Raw | ConvertFrom-Json
$target = [IO.Path]::GetFullPath($Destination)
if (!$target.StartsWith($root + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Create the optional pack under the Mission 024B development folder.'
}
if (Test-Path -LiteralPath $target) { throw 'Choose a new output directory.' }
$parent = (Resolve-Path (Split-Path -Parent $target)).Path
if ($parent -ne $root) { throw 'Choose a direct child of the Mission 024B development folder.' }
$staging = New-Item -ItemType Directory -Path (Join-Path $parent ('pack-staging-' + [guid]::NewGuid()))

foreach ($asset in $manifest) {
    $relative = $asset.path
    $source = switch -Wildcard ($relative) {
        'xen-voice-worker.exe' { Join-Path $stage "$runtime/bin/xen-voice-modern-benchmark.exe"; break }
        'sherpa-onnx-c-api.dll' { Join-Path $stage "$runtime/lib/$relative"; break }
        '*.dll' { Join-Path $stage "$runtime/bin/$relative"; break }
        'model/*' { Join-Path $stage ($model + '/' + $relative.Substring(6)); break }
        default { throw "Unexpected manifest entry $relative" }
    }
    $file = Get-Item -LiteralPath $source
    if ($file.Length -ne $asset.bytes -or (Get-FileHash -LiteralPath $source).Hash -ne $asset.sha256) {
        throw "Pinned input changed $relative"
    }
    $output = Join-Path $staging.FullName $relative
    New-Item -ItemType Directory -Path (Split-Path $output) -Force | Out-Null
    Copy-Item -LiteralPath $source -Destination $output
}
Move-Item -LiteralPath $staging.FullName -Destination $target
Get-Item -LiteralPath $target
