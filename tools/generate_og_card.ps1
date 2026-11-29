Add-Type -AssemblyName System.Drawing

$width = 1200
$height = 630

$bmp = New-Object System.Drawing.Bitmap($width, $height)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::ClearTypeGridFit
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic

# 1. Fondo blanco puro (#ffffff) para que la lámina 23 se fusione de manera 100% invisible y perfecta
$g.Clear([System.Drawing.Color]::White)

# 2. Marco editorial refinado (Doble filete clásico)
$borderPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(218, 222, 229), 1.5)
$g.DrawRectangle($borderPen, 16, 16, $width - 32, $height - 32)
$borderPen.Dispose()

$innerPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(238, 240, 244), 1)
$g.DrawRectangle($innerPen, 22, 22, $width - 44, $height - 44)
$innerPen.Dispose()

# 3. Estampar la lámina 23 (Bicicleta alegre en el viento de las bienaventuranzas)
$plate23Path = "assets/plates_clean/0023.png"
if (Test-Path $plate23Path) {
    $plateImg = [System.Drawing.Image]::FromFile((Resolve-Path $plate23Path).Path)
    
    # Recorte enfocado en las figuras, la bicicleta y el viento con estrellas
    # En 2480x3509:
    # x: 120 a 2400 (ancho 2280), y: 1650 a 3450 (alto 1800)
    $srcRect = New-Object System.Drawing.Rectangle(120, 1660, 2280, 1780)
    
    # Destino en la tarjeta: Ocupa todo el panel derecho
    # x: 440 a 1160 (720 px ancho), y: 35 a 595 (560 px alto)
    $destRect = New-Object System.Drawing.Rectangle(450, 35, 710, 555)
    
    $g.DrawImage($plateImg, $destRect, $srcRect, [System.Drawing.GraphicsUnit]::Pixel)
    $plateImg.Dispose()
}

# 4. Textos con codificación 100% blindada mediante caracteres Unicode
$cTildeN = [char]0x00F1 # ñ
$cAcuteU = [char]0x00FA # ú
$cAcuteI = [char]0x00ED # í
$cAcuteA = [char]0x00E1 # á
$cAcuteO = [char]0x00F3 # ó
$cStar = [char]0x2726 # ✦
$cDot = [char]0x00B7 # ·

# 4.1 Badge superior
$badgeBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(238, 242, 255))
$badgePen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(99, 102, 241), 1.5) # Indigo
$badgeRect = New-Object System.Drawing.Rectangle(60, 60, 360, 32)
$g.FillRectangle($badgeBrush, $badgeRect)
$g.DrawRectangle($badgePen, $badgeRect)
$badgeBrush.Dispose()
$badgePen.Dispose()

$fontBadge = New-Object System.Drawing.Font("Arial", 9.5, [System.Drawing.FontStyle]::Bold)
$badgeTextBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(67, 56, 202))
$badgeStr = "$cStar  RECURSO EDUCATIVO GRATUITO"
$g.DrawString($badgeStr, $fontBadge, $badgeTextBrush, 75, 68)
$badgeTextBrush.Dispose()
$fontBadge.Dispose()

# 4.2 Título Principal (Serif elegante, editorial, imponente)
$fontTitle = New-Object System.Drawing.Font("Georgia", 38, [System.Drawing.FontStyle]::Bold)
$titleBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(15, 23, 42)) # Obsidian #0f172a
$g.DrawString("Los Felices", $fontTitle, $titleBrush, 56, 110)

$titleLine2 = "del Se${cTildeN}or Jes${cAcuteU}s"
$g.DrawString($titleLine2, $fontTitle, $titleBrush, 56, 172)
$titleBrush.Dispose()
$fontTitle.Dispose()

# 4.3 Línea divisoria decorativa ámbar
$linePen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(217, 119, 6), 3) # Amber
$g.DrawLine($linePen, 60, 252, 180, 252)
$linePen.Dispose()

# 4.4 Subtítulo descriptivo
$fontSub = New-Object System.Drawing.Font("Georgia", 18, [System.Drawing.FontStyle]::Regular)
$subBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(51, 65, 85)) # Slate
$subStr = "Cuaderno B${cAcuteI}blico Infantil para Colorear"
$g.DrawString($subStr, $fontSub, $subBrush, 60, 272)
$subBrush.Dispose()
$fontSub.Dispose()

$fontDesc = New-Object System.Drawing.Font("Arial", 12.5, [System.Drawing.FontStyle]::Regular)
$descBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(100, 116, 139))
$descStr1 = "27 l${cAcuteA}minas de alta resoluci${cAcuteO}n listas para imprimir."
$g.DrawString($descStr1, $fontDesc, $descBrush, 60, 312)
$g.DrawString("Basado en las Bienaventuranzas (Mateo 5).", $fontDesc, $descBrush, 60, 336)
$descBrush.Dispose()
$fontDesc.Dispose()

# 4.5 Píldoras de características
$pills = @("Hojas Sueltas", "Cuadernillo Engrapado", "9 Idiomas", "100% Libre y Gratis")
$pillX = 60
$pillY = 390
$fontPill = New-Object System.Drawing.Font("Arial", 9.5, [System.Drawing.FontStyle]::Bold)
$pillBg = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(248, 250, 252))
$pillBorder = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(203, 213, 225), 1)
$pillText = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(71, 85, 105))

foreach ($p in $pills) {
    $size = $g.MeasureString($p, $fontPill)
    $pw = [int]$size.Width + 18
    $pRect = New-Object System.Drawing.Rectangle($pillX, $pillY, $pw, 26)
    $g.FillRectangle($pillBg, $pRect)
    $g.DrawRectangle($pillBorder, $pRect)
    $g.DrawString($p, $fontPill, $pillText, ($pillX + 9), ($pillY + 5))
    $pillX += $pw + 8
    if ($pillX -gt 420) {
        $pillX = 60
        $pillY += 34
    }
}
$pillBg.Dispose()
$pillBorder.Dispose()
$pillText.Dispose()
$fontPill.Dispose()

# 4.6 Footer de Dominio y Confianza
$fontDomain = New-Object System.Drawing.Font("Georgia", 13.5, [System.Drawing.FontStyle]::Bold)
$domBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(30, 41, 59))
$g.DrawString("ekovoz.github.io", $fontDomain, $domBrush, 56, 545)
$domBrush.Dispose()
$fontDomain.Dispose()

$fontFoot = New-Object System.Drawing.Font("Arial", 10.5, [System.Drawing.FontStyle]::Regular)
$footBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(148, 163, 184))
$footStr = "$cDot  Dominio P${cAcuteU}blico  $cDot  Sin costo"
$g.DrawString($footStr, $fontFoot, $footBrush, 205, 547)
$footBrush.Dispose()
$fontFoot.Dispose()

$g.Dispose()

# Guardar en web/og.png
$outPath = "web/og.png"
$bmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()

$item = Get-Item $outPath
Write-Host "Generado exitosamente: $outPath ($($item.Length) bytes, $([math]::Round($item.Length/1KB, 1)) KB)"
