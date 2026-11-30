# Генерация crc32.ico в стиле флайаута (тёмный скруглённый квадрат + акцентный «#»).
# Кадры < 256 px сохраняются как DIB (32bpp + AND-маска) — PNG в ICO допустим
# только для 256x256, иначе проводник/старые загрузчики показывают «мусор».
# Запуск: powershell -ExecutionPolicy Bypass -File tools\make_icon.ps1
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$outIco = Join-Path $root "crc32.ico"
$preview = Join-Path $root "icon_preview.png"

$sizes = 16, 20, 24, 32, 40, 48, 64, 128, 256

function New-IconBitmap([int]$s) {
    $bmp = New-Object Drawing.Bitmap($s, $s, [Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.TextRenderingHint = [Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $g.Clear([Drawing.Color]::Transparent)

    # Тёмный скруглённый квадрат (как фон флайаута)
    $r = [Math]::Max(2, [Math]::Round($s * 0.22))
    $d = $r * 2
    $path = New-Object Drawing.Drawing2D.GraphicsPath
    $path.AddArc(0, 0, $d, $d, 180, 90)
    $path.AddArc($s - $d, 0, $d, $d, 270, 90)
    $path.AddArc($s - $d, $s - $d, $d, $d, 0, 90)
    $path.AddArc(0, $s - $d, $d, $d, 90, 90)
    $path.CloseFigure()

    $bg = New-Object Drawing.SolidBrush([Drawing.Color]::FromArgb(255, 32, 32, 32))
    $g.FillPath($bg, $path)
    if ($s -ge 32) {
        $pw = [Math]::Max(1, [Math]::Round($s / 32))
        $pen = New-Object Drawing.Pen([Drawing.Color]::FromArgb(255, 58, 58, 58), $pw)
        $g.DrawPath($pen, $path)
        $pen.Dispose()
    }

    # Акцентный «#»
    $fs = [Math]::Max(8, [Math]::Round($s * 0.60))
    $font = New-Object Drawing.Font("Segoe UI", [single]$fs, [Drawing.FontStyle]::Bold, [Drawing.GraphicsUnit]::Pixel)
    $fmt = New-Object Drawing.StringFormat
    $fmt.Alignment = [Drawing.StringAlignment]::Center
    $fmt.LineAlignment = [Drawing.StringAlignment]::Center
    $accent = New-Object Drawing.SolidBrush([Drawing.Color]::FromArgb(255, 76, 194, 255))
    $rf = New-Object Drawing.RectangleF(0, 0, $s, $s)
    $g.DrawString("#", $font, $accent, $rf, $fmt)

    $bg.Dispose(); $accent.Dispose(); $font.Dispose(); $path.Dispose(); $g.Dispose()
    return $bmp
}

function Get-DibBytes([System.Drawing.Bitmap]$bmp) {
    $w = $bmp.Width; $h = $bmp.Height
    $rect = New-Object Drawing.Rectangle 0, 0, $w, $h
    $locked = $bmp.LockBits($rect, [Drawing.Imaging.ImageLockMode]::ReadOnly, [Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $stride = $locked.Stride
    $buf = [byte[]]::new($stride * $h)
    [Runtime.InteropServices.Marshal]::Copy($locked.Scan0, $buf, 0, $buf.Length)
    $bmp.UnlockBits($locked)

    $ms = New-Object IO.MemoryStream
    $bw = New-Object IO.BinaryWriter($ms)
    # BITMAPINFOHEADER: высота удвоена (XOR + AND маска)
    $bw.Write([UInt32]40)
    $bw.Write([Int32]$w)
    $bw.Write([Int32]($h * 2))
    $bw.Write([UInt16]1)
    $bw.Write([UInt16]32)
    $bw.Write([UInt32]0)             # BI_RGB
    $bw.Write([UInt32]($w * $h * 4))
    $bw.Write([Int32]0); $bw.Write([Int32]0)
    $bw.Write([UInt32]0); $bw.Write([UInt32]0)
    # XOR-битмап: BGRA снизу вверх
    for ($y = $h - 1; $y -ge 0; $y--) {
        $bw.Write($buf, $y * $stride, $w * 4)
    }
    # AND-маска: 1 bpp, строки выровнены по 32 бита; 1 = прозрачный
    $maskRow = [int]([Math]::Floor(($w + 31) / 32) * 4)
    $mask = [byte[]]::new($maskRow * $h)
    for ($y = 0; $y -lt $h; $y++) {
        $srcRow = $y * $stride
        $dstRow = ($h - 1 - $y) * $maskRow
        for ($x = 0; $x -lt $w; $x++) {
            $alpha = $buf[$srcRow + $x * 4 + 3]
            if ($alpha -lt 128) {
                $byteIdx = $x -shr 3          # целочисленное /8
                $bit = 0x80 -shr ($x -band 7)
                $mask[$dstRow + $byteIdx] = $mask[$dstRow + $byteIdx] -bor $bit
            }
        }
    }
    $bw.Write($mask)
    $bw.Flush()
    $arr = $ms.ToArray()
    $bw.Close(); $ms.Close()
    return , $arr
}

$frames = @()
foreach ($s in $sizes) {
    $bmp = New-IconBitmap $s
    $frames += , (Get-DibBytes $bmp)
    if ($s -eq 256) { $bmp.Save($preview, [Drawing.Imaging.ImageFormat]::Png) }
    $bmp.Dispose()
}

$fs2 = [IO.File]::Create($outIco)
$bw = New-Object IO.BinaryWriter($fs2)
$bw.Write([UInt16]0)
$bw.Write([UInt16]1)
$bw.Write([UInt16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $s = $sizes[$i]
    $bytes = $frames[$i]
    $dim = if ($s -ge 256) { 0 } else { $s }
    $bw.Write([byte]$dim); $bw.Write([byte]$dim); $bw.Write([byte]0); $bw.Write([byte]0)
    $bw.Write([UInt16]1); $bw.Write([UInt16]32)
    $bw.Write([UInt32]$bytes.Length); $bw.Write([UInt32]$offset)
    $offset += $bytes.Length
}
foreach ($b in $frames) { $bw.Write($b) }
$bw.Flush(); $bw.Close(); $fs2.Close()
"ICO: $outIco ($((Get-Item $outIco).Length) bytes)"
