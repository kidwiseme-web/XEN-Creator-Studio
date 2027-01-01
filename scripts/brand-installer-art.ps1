$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot
$dir = Join-Path $root 'src-tauri/installer'
$null = New-Item -ItemType Directory -Force $dir
$icon = [Drawing.Image]::FromFile((Join-Path $root 'public/brand/256x256.png'))
function Save-Panel([string]$name, [int]$width, [int]$height, [bool]$sidebar) {
    $image = [Drawing.Bitmap]::new($width, $height, [Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $g = [Drawing.Graphics]::FromImage($image)
    $title = [Drawing.Font]::new('Segoe UI', $(if($sidebar){25}else{15}), [Drawing.FontStyle]::Bold, [Drawing.GraphicsUnit]::Pixel)
    $subtitle = [Drawing.Font]::new('Segoe UI', $(if($sidebar){14}else{11}), [Drawing.GraphicsUnit]::Pixel)
    try {
        $g.Clear([Drawing.Color]::FromArgb(17, 27, 54))
        $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.TextRenderingHint = [Drawing.Text.TextRenderingHint]::AntiAliasGridFit
        if ($sidebar) {
            $g.DrawImage($icon, [Drawing.Rectangle]::new(30, 65, 104, 104))
            $g.DrawString('XEN', $title, [Drawing.Brushes]::White, 52, 184)
            $g.DrawString('Creator Studio', $subtitle, [Drawing.Brushes]::Lavender, 38, 217)
        } else {
            $g.DrawImage($icon, [Drawing.Rectangle]::new(107, 10, 36, 36))
            $g.DrawString('XEN', $title, [Drawing.Brushes]::White, 8, 9)
            $g.DrawString('Creator Studio', $subtitle, [Drawing.Brushes]::Lavender, 8, 30)
        }
        $image.Save((Join-Path $dir $name), [Drawing.Imaging.ImageFormat]::Bmp)
    } finally {
        $g.Dispose()
        $title.Dispose()
        $subtitle.Dispose()
        $image.Dispose()
    }
}
try {
    Save-Panel 'header.bmp' 150 57 $false
    Save-Panel 'sidebar.bmp' 164 314 $true
} finally {
    $icon.Dispose()
}
