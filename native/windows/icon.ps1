# Build the TSF icon with GDI+ and a system font. No external assets.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$bitmap = [System.Drawing.Bitmap]::new(48,48)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.Clear([System.Drawing.Color]::FromArgb(8,87,87))
$font = [System.Drawing.Font]::new('Segoe UI', 26, [System.Drawing.FontStyle]::Bold)
$graphics.DrawString('U', $font, [System.Drawing.Brushes]::White, 5, 2)
$icon = [System.Drawing.Icon]::FromHandle($bitmap.GetHicon())
$file = [System.IO.File]::Create((Join-Path $PWD 'target\windows\Uchitsugi.ico'))
try {
    $icon.Save($file)
} finally {
    $file.Dispose()
    $icon.Dispose()
    $graphics.Dispose()
    $font.Dispose()
    $bitmap.Dispose()
}
