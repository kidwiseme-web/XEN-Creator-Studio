param(
    [ValidateSet('StagePhonemizer', 'Build', 'BuildModern', 'Smoke', 'Modern', 'Coverage', 'Pilot', 'Matrix', 'MatrixModern')]
    [string]$Action,
    [string]$BuildStage,
    [ValidateSet('Both', 'Legacy')]
    [string]$BuildRuntime = 'Both',
    [ValidateSet('kokoro', 'piper')]
    [string[]]$Engines = @('kokoro', 'piper'),
    [ValidateSet('short', 'standard', 'long')]
    [string[]]$Lengths = @('short', 'standard', 'long')
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path '.toolchain/mission-024b').Path
$stage = if ($Action -eq 'Build' -and $BuildStage) { Join-Path $root $BuildStage } else { Join-Path $root 'staged' }
$legacy = Join-Path $stage 'sherpa-onnx-v1.13.8-win-arm64-shared-MT-Release'
$current = Join-Path $stage 'sherpa-onnx-v2.0.3-win-arm64-shared-MT-Release'
$probe = (Resolve-Path 'tools/ffprobe.exe').Path
$ffmpeg = (Resolve-Path 'tools/ffmpeg.exe').Path
$source = Join-Path $PSScriptRoot 'xen-024b-benchmark.cpp'
$exe = Join-Path $legacy 'bin/xen-voice-benchmark.exe'
$fixtures = Join-Path $root 'fixtures'

if ($Action -eq 'StagePhonemizer') {
    $archive = Join-Path $root 'acquisition/piper-phonemize-v1.6.1-windows-arm64-static-lib.tar.bz2'
    $hash = 'f78fe5a009a6427a487815cc84bf88f34a1efee7d859cdb060785703a6f8b906'
    if ((Get-Item -LiteralPath $archive).Length -ne 648415 -or (Get-FileHash -LiteralPath $archive).Hash -ne $hash) {
        throw 'Phonemizer archive integrity check failed'
    }
    $files = @(
        'lib/espeak-ng.lib', 'lib/piper_phonemize_core.lib', 'lib/piper_phonemize_cxx_api.lib',
        'lib/ucd.lib', 'include/piper-phonemize/c-api.h', 'include/piper-phonemize/cxx-api.h'
    )
    $members = $files + @('lib/', 'include/', 'include/piper-phonemize/', 'include/piper-phonemize/module.modulemap')
    $actual = @(tar.exe -tf $archive)
    if ($LASTEXITCODE -or (Compare-Object $members $actual -CaseSensitive)) { throw 'Unexpected archive members' }
    $entries = @(tar.exe -tvf $archive)
    if ($LASTEXITCODE -or $entries.Count -ne $members.Count -or ($entries | Where-Object { $_ -notmatch '^[-d]' })) {
        throw 'Unexpected phonemizer archive entry type'
    }
    $final = Join-Path $root 'phonemizer-1.6.1'
    if (Test-Path -LiteralPath $final) { throw 'The intended phonemizer folder already exists' }
    $pending = New-Item -ItemType Directory -Path (Join-Path $root ("phonemizer-stage-" + [guid]::NewGuid()))
    tar.exe -xf $archive -C $pending.FullName @files
    if ($LASTEXITCODE) { throw 'Phonemizer staging failed' }
    $files | ForEach-Object {
        $path = Join-Path $pending.FullName $_
        [ordered]@{ path = $_; bytes = (Get-Item -LiteralPath $path).Length; sha256 = (Get-FileHash -LiteralPath $path).Hash }
    } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $pending.FullName 'integrity.json') -Encoding utf8
    Move-Item -LiteralPath $pending.FullName -Destination $final
    return
}

if ($Action -in @('Build', 'BuildModern')) {
    $vswhere = "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
    $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.ARM64 -property installationPath
    $env:XEN_VS_DEV_CMD = Join-Path $vs 'Common7/Tools/VsDevCmd.bat'
    $env:XEN_VOICE_SOURCE = $source
    if ($Action -eq 'BuildModern') {
        $env:XEN_VOICE_STAGE = $current
        $env:XEN_VOICE_PHONEMIZER = Join-Path $root 'phonemizer-1.6.1'
        cmd.exe /d /s /c '""%XEN_VS_DEV_CMD%" -arch=arm64 -host_arch=arm64 && cl.exe /nologo /std:c++17 /EHsc /O2 /MT /DXEN_EXTERNAL_PHONEMIZER /DSHERPA_ONNX_BUILD_SHARED_LIBS /I"%XEN_VOICE_STAGE%/include" /I"%XEN_VOICE_PHONEMIZER%/include" /Fe:"%XEN_VOICE_STAGE%/bin/xen-voice-modern-benchmark.exe" /Fo:"%XEN_VOICE_STAGE%/bin/xen-voice-modern-benchmark.obj" "%XEN_VOICE_SOURCE%" /link "%XEN_VOICE_STAGE%/lib/sherpa-onnx-c-api.lib" "%XEN_VOICE_PHONEMIZER%/lib/piper_phonemize_core.lib" "%XEN_VOICE_PHONEMIZER%/lib/espeak-ng.lib" "%XEN_VOICE_PHONEMIZER%/lib/ucd.lib" advapi32.lib psapi.lib"'
        if ($LASTEXITCODE) { throw "Native modern benchmark build failed ($LASTEXITCODE)" }
        Copy-Item -LiteralPath (Join-Path $current 'lib/sherpa-onnx-c-api.dll') -Destination (Join-Path $current 'bin')
        $binary = Join-Path $current 'bin/xen-voice-modern-benchmark.exe'
        $pe = [IO.File]::ReadAllBytes($binary)
        $offset = [BitConverter]::ToInt32($pe, 60)
        if ([BitConverter]::ToUInt16($pe, $offset + 4) -ne 0xaa64) { throw 'Benchmark worker was not ARM64' }
        Get-FileHash -LiteralPath $binary
        return
    }
    $runtimeLanes = if ($BuildRuntime -eq 'Both') { @($legacy, $current) } else { @($legacy) }
    foreach ($lane in $runtimeLanes) {
        $env:XEN_VOICE_STAGE = $lane
        cmd.exe /d /s /c '""%XEN_VS_DEV_CMD%" -arch=arm64 -host_arch=arm64 && cl.exe /nologo /std:c++17 /EHsc /O2 /MT /DSHERPA_ONNX_BUILD_SHARED_LIBS /I"%XEN_VOICE_STAGE%/include" /Fe:"%XEN_VOICE_STAGE%/bin/xen-voice-benchmark.exe" /Fo:"%XEN_VOICE_STAGE%/bin/xen-voice-benchmark.obj" "%XEN_VOICE_SOURCE%" /link "%XEN_VOICE_STAGE%/lib/sherpa-onnx-c-api.lib" psapi.lib"'
        if ($LASTEXITCODE) { throw "Native benchmark build failed ($LASTEXITCODE)" }
        Copy-Item -LiteralPath (Join-Path $lane 'lib/sherpa-onnx-c-api.dll') -Destination (Join-Path $lane 'bin')
        $binary = Join-Path $lane 'bin/xen-voice-benchmark.exe'
        $pe = [IO.File]::ReadAllBytes($binary)
        $offset = [BitConverter]::ToInt32($pe, 60)
        if ([BitConverter]::ToUInt16($pe, $offset + 4) -ne 0xaa64) { throw 'Benchmark worker was not ARM64' }
        Get-FileHash -LiteralPath $binary
    }
    $narration = @(Get-Content 'docs/engineering/XEN_VOICE_ARM64_BENCHMARK.md' | Where-Object { $_ -match '^> \S' } | ForEach-Object { $_.Substring(2) })
    if ($narration.Count -ne 3) { throw 'Benchmark specification does not contain exactly three paragraphs' }
    New-Item -ItemType Directory -Path $fixtures -Force | Out-Null
    $standard = $narration -join "`n`n"
    $long = (@($standard) * 5) -join "`n`n"
    $twoParagraphs = $narration[0..1] -join "`n`n"
    foreach ($file in @{ short = $narration[0]; two = $twoParagraphs; standard = $standard; long = $long }.GetEnumerator()) {
        [IO.File]::WriteAllText((Join-Path $fixtures ($file.Key + '.txt')), $file.Value + "`n", [Text.UTF8Encoding]::new($false))
    }
    $creatorText = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'xen-024b-creator-text.txt')).Replace("`r`n", "`n")
    [IO.File]::WriteAllText((Join-Path $fixtures 'creator.txt'), $creatorText, [Text.UTF8Encoding]::new($false))
    Get-FileHash $exe, "$fixtures/*.txt"
    return
}

function Invoke-VoiceRun {
    param($Runtime, $Engine, $Length, $Trials, $Label, [string]$Rate = '1.0')
    $model = switch ($Engine) { 'kokoro' { 'kokoro-multi-lang-v1_0' } 'piper' { 'vits-piper-en_US-ljspeech-medium' } }
    $run = Join-Path $results $Label
    New-Item -ItemType Directory -Path $run | Out-Null
    $arguments = @($Engine, (Join-Path $stage $model), (Join-Path $fixtures "$Length.txt"), (Join-Path $run 'audio'), $Trials, $Rate)
    $quoted = ($arguments | ForEach-Object { '"' + $_ + '"' }) -join ' '
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $file = if ($Action -in @('Modern', 'Coverage', 'MatrixModern')) { 'xen-voice-modern-benchmark.exe' } else { 'xen-voice-benchmark.exe' }
    $worker = Start-Process -FilePath (Join-Path $Runtime ('bin/' + $file)) -ArgumentList $quoted -WorkingDirectory $run -WindowStyle Hidden -RedirectStandardOutput (Join-Path $run 'timing.jsonl') -RedirectStandardError (Join-Path $run 'stderr.txt') -PassThru
    $samples = [Collections.Generic.List[object]]::new()
    while (!$worker.WaitForExit(50)) {
        if ($timer.Elapsed.TotalSeconds -gt 900) { $worker.Kill(); $worker.WaitForExit(); break }
        try {
            $worker.Refresh()
            $samples.Add(@($timer.ElapsedMilliseconds, $worker.WorkingSet64, $worker.PrivateMemorySize64))
        } catch [InvalidOperationException] {
            if (!$worker.HasExited) { throw }
        }
    }
    $timer.Stop()
    $exitCode = $worker.ExitCode
    $samples | ConvertTo-Json -Compress | Set-Content (Join-Path $run 'memory.json') -Encoding utf8
    $wavInfo = foreach ($wav in (Get-ChildItem (Join-Path $run 'audio') -Filter '*.wav' -ErrorAction SilentlyContinue)) {
        $info = & $probe -v error -show_streams -of json $wav.FullName | ConvertFrom-Json
        $probeExit = $LASTEXITCODE
        & $ffmpeg -nostdin -v error -xerror -i $wav.FullName -f null -
        $decodeExit = $LASTEXITCODE
        [ordered]@{
            file = $wav.Name
            sha256 = (Get-FileHash -LiteralPath $wav.FullName).Hash
            bytes = $wav.Length
            probe = $info
            probeExit = $probeExit
            decodeExit = $decodeExit
        }
    }
    $evidence = [ordered]@{
        label = $Label
        runtime = Split-Path -Leaf $Runtime
        engine = $Engine
        input = $Length
        textSha256 = (Get-FileHash (Join-Path $fixtures "$Length.txt")).Hash
        requestedTrials = $Trials
        elapsedMs = $timer.ElapsedMilliseconds
        exitCode = $exitCode
        wavs = @($wavInfo)
    }
    $evidence | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $run 'result.json') -Encoding utf8
    "$Label exit=$exitCode wavs=$(@($wavInfo).Count) elapsed_ms=$($timer.ElapsedMilliseconds)"
}

$results = Join-Path $root ("benchmark-{0}-{1}" -f $Action.ToLowerInvariant(), (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Path $results | Out-Null
if ($Action -eq 'Smoke') {
    Invoke-VoiceRun $legacy 'piper' 'short' 1 'legacy-piper'
    Invoke-VoiceRun $legacy 'kokoro' 'short' 1 'legacy-kokoro'
    Invoke-VoiceRun $current 'kokoro' 'short' 1 'current-kokoro-lexicon'
} elseif ($Action -eq 'Modern') {
    Invoke-VoiceRun $current 'piper' 'short' 1 'current-piper-external-phonemes'
    Invoke-VoiceRun $current 'kokoro' 'short' 1 'current-kokoro-external-phonemes'
} elseif ($Action -eq 'Coverage') {
    Invoke-VoiceRun $current 'piper' 'creator' 1 'piper-creator-external-phonemes-slow' '0.85'
    Invoke-VoiceRun $current 'piper' 'creator' 1 'piper-creator-external-phonemes-fast' '1.15'
} else {
    if ($Action -eq 'Pilot') {
        Invoke-VoiceRun $legacy 'piper' 'two' 1 'piper-two-paragraphs'
        Invoke-VoiceRun $legacy 'piper' 'long' 1 'piper-long'
        return
    }
    $runtime = if ($Action -eq 'MatrixModern') { $current } else { $legacy }
    $suffix = if ($Action -eq 'MatrixModern') { '-external-phonemes' } else { '' }
    foreach ($length in $Lengths) {
        foreach ($repeat in 1..3) {
            $order = @($Engines)
            if ($repeat -eq 2) { [array]::Reverse($order) }
            foreach ($engine in $order) {
                Invoke-VoiceRun $runtime $engine $length 1 "$engine-$length-cold-$repeat$suffix"
            }
        }
        foreach ($engine in $Engines) {
            Invoke-VoiceRun $runtime $engine $length 6 "$engine-$length-warm$suffix"
        }
    }
}
$results
