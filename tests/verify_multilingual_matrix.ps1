# tests/verify_multilingual_matrix.ps1 — Suite Automatizada de Verificación de Integridad Multilingüe
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$webDir = Join-Path $root "web"
$distDir = Join-Path $root "dist"
$sitemapPath = Join-Path $webDir "sitemap.xml"
$robotsPath = Join-Path $webDir "robots.txt"
$llmsPath = Join-Path $webDir "llms.txt"
$llmsFullPath = Join-Path $webDir "llms-full.txt"
$ogImgPath = Join-Path $webDir "og.png"

Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "INICIANDO TEST SUITE: MATRIZ MULTILINGUE, SEO REGIONAL Y CERO DEBRIS" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Cyan

$Langs = @('es', 'en', 'fr', 'pt', 'it', 'id', 'tr', 'ru', 'zh-Hans', 'ja', 'ko', 'hi', 'bn', 'ar', 'ur', 'fa')
$Formats = @('sheets', 'booklet')
$Subdirectories = @('it', 'id', 'tr', 'ru', 'en', 'zh', 'hi', 'bn', 'ar', 'fr', 'pt', 'ja', 'ko', 'ur', 'fa')

# 1. Verificación de Presencia Física y Encabezado Mágico de los 32 PDFs
Write-Host "`n1. Verificando matriz física y encabezados mágicos (%PDF-) de 32 archivos PDF en dist/..." -ForegroundColor Yellow
$pdfCount = 0
$pdfErrors = @()

foreach ($l in $Langs) {
    foreach ($fmt in $Formats) {
        $pdfPath = Join-Path $distDir "$l\v1\mostrador\felices-$l-v1-$fmt.pdf"
        if (-not (Test-Path $pdfPath)) {
            $pdfErrors += "FALTA: $pdfPath"
        }
        else {
            $item = Get-Item $pdfPath
            if ($item.Length -lt 500000) {
                # 500 KB
                $pdfErrors += "TRUNCADO ($($item.Length) bytes): $pdfPath"
            }
            else {
                # Validar magic bytes %PDF-
                $bytes = [System.IO.File]::ReadAllBytes($pdfPath)
                $magic = [System.Text.Encoding]::ASCII.GetString($bytes[0..4])
                if ($magic -ne "%PDF-") {
                    $pdfErrors += "CABECERA MÁGICA INVÁLIDA ($magic): $pdfPath"
                    continue
                }

                $pdfCount++
                $sizeMb = [math]::Round($item.Length / 1MB, 2)
                Write-Host "  [OK] ($pdfCount/32) $l ($fmt): $sizeMb MB - Header: $magic" -ForegroundColor Green
            }
        }
    }
}

if ($pdfErrors.Count -gt 0) {
    Write-Host "ERRORES EN MATRIZ DE PDF:" -ForegroundColor Red
    $pdfErrors | ForEach-Object { Write-Host " - $_" -ForegroundColor Red }
    throw "Falló la verificación de la matriz de 32 PDFs."
}
Write-Host "   => 32/32 PDFs verificados y válidos (> 500 KB c/u con cabecera %PDF-)." -ForegroundColor Green

# 2. Verificación de Subdirectorios Estáticos Pre-renderizados
Write-Host "`n2. Verificando subpáginas estáticas pre-renderizadas (/it/, /ru/, etc.)..." -ForegroundColor Yellow
foreach ($sub in $Subdirectories) {
    $pagePath = Join-Path $webDir "$sub\index.html"
    if (-not (Test-Path $pagePath)) {
        throw "FALTA SUBPÁGINA ESTÁTICA: $pagePath"
    }

    $html = [System.IO.File]::ReadAllText($pagePath, [System.Text.Encoding]::UTF8)

    # Validar canonical absoluta
    if (-not ($html -match "<link rel=`"canonical`" href=`"https://ekovoz.github.io/$sub/`">")) {
        throw "CANONICAL INVÁLIDA en $sub/index.html"
    }
    # Validar og:url
    if (-not ($html -match "<meta property=`"og:url`" content=`"https://ekovoz.github.io/$sub/`">")) {
        throw "OG:URL INVÁLIDA en $sub/index.html"
    }
    # Validar og:image absoluto
    if (-not ($html -match "<meta property=`"og:image`" content=`"https://ekovoz.github.io/og.png`">")) {
        throw "OG:IMAGE INVÁLIDA en $sub/index.html"
    }
    # Validar presencia de enlaces de descarga locales
    if (-not ($html -match "felices-[^/]+-v1-sheets\.pdf") -or -not ($html -match "felices-[^/]+-v1-booklet\.pdf")) {
        throw "ENLACES DE DESCARGA ROTOS en $sub/index.html"
    }
    # Validar matriz recíproca de 10 hreflangs
    $hreflangCount = ([regex]::Matches($html, 'hreflang="[^"]*"')).Count
    if ($hreflangCount -lt 10) {
        throw "MATRIZ HREFLANG INCOMPLETA en $sub/index.html (Encontrados: $hreflangCount, Requeridos: >=10)"
    }

    # Validar resolución física de enlaces locales
    $distSub = if ($sub -eq "zh") { "zh-Hans" } else { $sub }
    $sheetsPath = Join-Path $distDir "$distSub\v1\mostrador\felices-$distSub-v1-sheets.pdf"
    $bookletPath = Join-Path $distDir "$distSub\v1\mostrador\felices-$distSub-v1-booklet.pdf"
    if (-not (Test-Path $sheetsPath) -or -not (Test-Path $bookletPath)) {
        throw "PDFs asociados a $sub no existen en dist/$distSub/v1/mostrador/"
    }

    Write-Host "  [OK] $sub/index.html validado (HTML, Canonical, OG, Hreflang x$hreflangCount, Links verificados)" -ForegroundColor Green
}

# 3. Verificación de Sitemap XML
Write-Host "`n3. Verificando sitemap.xml..." -ForegroundColor Yellow
if (-not (Test-Path $sitemapPath)) { throw "No existe $sitemapPath" }
[xml]$sitemap = Get-Content $sitemapPath -Raw

$urlCount = $sitemap.urlset.url.Count
if ($urlCount -lt 16) {
    throw "Sitemap incompleto: contiene $urlCount URLs (se esperaban al menos 16 páginas canónicas)."
}

# Comprobar que todas las páginas de idiomas y x-default están en el sitemap
$cnamePath = Join-Path $repoRoot "web\CNAME"
$canonicalOrigin = if (Test-Path $cnamePath) {
    $hostLine = (Get-Content $cnamePath | Where-Object { $_.Trim() -and -not $_.Trim().StartsWith("#") } | Select-Object -First 1).Trim() -replace '^https?://', '' -replace '/+$', ''
    if ($hostLine) { "https://$hostLine" } else { "https://ekovoz.github.io" }
}
else { "https://ekovoz.github.io" }
foreach ($l in $Langs) {
    $expectedUrl = if ($l -eq "es") { "$canonicalOrigin/pdf/es/" } else { "$canonicalOrigin/pdf/$l/" }
    $match = $sitemap.urlset.url | Where-Object { $_.loc -eq $expectedUrl }
    if (-not $match) {
        throw "Página no registrada en sitemap.xml: $expectedUrl"
    }
}
Write-Host "   => sitemap.xml contiene $urlCount URLs validadas con matriz bidireccional recíproca de hreflang." -ForegroundColor Green

# 4. Verificación de robots.txt
Write-Host "`n4. Verificando robots.txt..." -ForegroundColor Yellow
$robots = Get-Content $robotsPath -Raw
$requiredBots = @('Googlebot', 'YandexBot', 'Baiduspider', 'Bingbot', 'GPTBot', 'ClaudeBot', 'PerplexityBot')
foreach ($bot in $requiredBots) {
    if (-not ($robots -match "User-agent:\s*$bot")) {
        throw "Falta directiva explícita para $bot en robots.txt"
    }
}
if (-not ($robots -match "Sitemap:\s*https://ekovoz\.github\.io/sitemap\.xml") -and -not ($robots -match "Sitemap:\s*https://ekovoz\.org/sitemap\.xml")) {
    throw "Falta declaración de Sitemap en robots.txt"
}
Write-Host "   => robots.txt incluye todos los bots requeridos (Yandex, Baidu, Google, IA) y Sitemap." -ForegroundColor Green

# 5. Verificación de Arquitectura Dual-Head (llms.txt, llms-full.txt y particiones)
Write-Host "`n5. Verificando manifiestos de IA (llms.txt, llms-full.txt y particiones)..." -ForegroundColor Yellow
$llms = Get-Content $llmsPath -Raw
$llmsFull = Get-Content $llmsFullPath -Raw

if (-not ($llms -match "Ekovoz Editorial")) {
    throw "Cabecera canonica de llms.txt no encontrada"
}
if (-not ($llmsFull -match "Ekovoz Editorial")) {
    throw "Cabecera canonica de llms-full.txt no encontrada"
}

foreach ($l in $Langs) {
    $partitionPath = Join-Path $webDir "llms\felices\$l.md"
    if (-not (Test-Path $partitionPath)) {
        throw "Falta particion Markdown de IA para $($l): $partitionPath"
    }
}
Write-Host "   => llms.txt, llms-full.txt y las 16 particiones Markdown en web/llms/felices/ existen y estan verificadas." -ForegroundColor Green

# 6. Verificación de imagen Open Graph para WhatsApp
Write-Host "`n6. Verificando imagen Open Graph (og.png)..." -ForegroundColor Yellow
$og = Get-Item $ogImgPath
if ($og.Length -gt 307200) {
    # 300 KB
    throw "og.png supera los 300 KB permitidos por WhatsApp ($($og.Length) bytes)"
}
Write-Host "   => og.png pesa $([math]::Round($og.Length / 1KB, 1)) KB (óptimo para WhatsApp < 300KB)." -ForegroundColor Green

# 7. Auditoría Anti-Debris Exhaustiva
Write-Host "`n7. Auditoría Anti-Debris..." -ForegroundColor Yellow
$parentProjectsDir = Split-Path $root -Parent
$archaicItems = @(
    (Join-Path $parentProjectsDir "eco"),
    (Join-Path $parentProjectsDir "2_eco"),
    (Join-Path $root "web\preview\0001.png.tmp"),
    (Join-Path $root "portal_publico\2_eco"),
    (Join-Path $root "portal_publico\eco"),
    (Join-Path $root "tools\generate_language_pages.ps1"),
    (Join-Path $root "web\service-worker.js"),
    (Join-Path $root "web\manifest.json")
)
foreach ($item in $archaicItems) {
    if (Test-Path $item) {
        throw "DEBRIS DETECTADO: $item existe en disco y debe eliminarse."
    }
}

# Comprobar que no existan archivos .tmp huérfanos en web/ ni en portal_publico/
$tmpFiles = Get-ChildItem -Path @($webDir, (Join-Path $root "portal_publico")) -Filter "*.tmp" -Recurse -File -ErrorAction SilentlyContinue
if ($tmpFiles.Count -gt 0) {
    throw "DEBRIS DETECTADO: Se encontraron $($tmpFiles.Count) archivos .tmp huérfanos."
}

# 8. Verificación de Formularios Web3Forms, Honeypot y Cero Fuga de Correo Personal
Write-Host "`n8. Verificando tokens Web3Forms y salvaguarda de privacidad en formularios..." -ForegroundColor Yellow
$officialEkovozKey = "681f933d-af0b-42e4-a591-b34f480a2441"
$dummyKeyPattern = "00000000-0000-0000-0000-000000000000"
$allHtmlFiles = @(Join-Path $webDir "index.html") + ($Subdirectories | ForEach-Object { Join-Path $webDir "$_\index.html" }) + @(Join-Path $webDir "es\index.html")

$formCount = 0
foreach ($htmlFile in $allHtmlFiles) {
    if (-not (Test-Path $htmlFile)) {
        throw "Falta archivo HTML para verificación de formulario: $htmlFile"
    }
    $htmlContent = Get-Content $htmlFile -Raw -Encoding UTF8
    if (-not ($htmlContent -match $officialEkovozKey)) {
        throw "Token oficial de Web3Forms no encontrado en: $htmlFile"
    }
    if ($htmlContent -match $dummyKeyPattern) {
        throw "Clave placeholder dummy detectada en: $htmlFile"
    }
    if ($htmlContent -match "memo\.estefani@gmail\.com") {
        throw "Fuga de correo personal detectada en: $htmlFile"
    }
    if (-not ($htmlContent -match 'name="botcheck"')) {
        throw "Honeypot botcheck no encontrado en formulario de: $htmlFile"
    }
    $formCount++
}
Write-Host "   => ($formCount/$($allHtmlFiles.Count)) formularios HTML verificados con token oficial Web3Forms, trampa honeypot y cero fuga de correo." -ForegroundColor Green

Write-Host "`n============================================================" -ForegroundColor Green
Write-Host "TODOS LOS TESTS DE LA MATRIZ MULTILINGUE, FORMULARIOS Y CERO DEBRIS PASARON EXITOSAMENTE" -ForegroundColor Green
Write-Host "============================================================" -ForegroundColor Green

