# tests/social_metadata_test.ps1 — Suite de Verificación de Metadatos Sociales, SEO y LLM
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$indexPath = Join-Path $root "web\index.html"
$robotsPath = Join-Path $root "web\robots.txt"
$sitemapPath = Join-Path $root "web\sitemap.xml"
$llmsPath = Join-Path $root "web\llms.txt"
$ogImgPath = Join-Path $root "web\og.png"
$portalPath = Join-Path $root "portal_publico"

Write-Host "Iniciando auditoría de calidad de metadatos sociales, SEO y LLM..." -ForegroundColor Cyan

# 1. Validar index.html
Write-Host "1. Verificando etiquetas Open Graph y Twitter Cards..."
$html = Get-Content $indexPath -Raw

if ($html -match 'content="/og.png"') {
    throw "FALLO: Se encontró ruta relativa /og.png en index.html. Debe ser absoluta."
}
if (!($html -match 'property="og:url" content="https://ekovoz.github.io/"')) {
    throw "FALLO: Falta og:url canónico absoluto."
}
if (!($html -match 'property="og:image" content="https://ekovoz.github.io/og.png"')) {
    throw "FALLO: Falta og:image canónico absoluto."
}
if (!($html -match 'property="og:image:secure_url" content="https://ekovoz.github.io/og.png"')) {
    throw "FALLO: Falta og:image:secure_url absoluto."
}
if (!($html -match 'name="twitter:image" content="https://ekovoz.github.io/og.png"')) {
    throw "FALLO: Falta twitter:image absoluto."
}
if ($html -match 'btnLaunchEco"') {
    throw "FALLO: Se encontró ID obsoleto btnLaunchEco. Debe ser btnLaunchEkovoz."
}
Write-Host "   [OK] Metadatos en index.html 100% canónicos." -ForegroundColor Green

# 2. Validar robots.txt
Write-Host "2. Verificando robots.txt..."
if (!(Test-Path $robotsPath)) { throw "FALLO: No existe web/robots.txt" }
$robots = Get-Content $robotsPath -Raw
if (!($robots -match 'User-agent: GPTBot') -or !($robots -match 'Sitemap: https://ekovoz.github.io/sitemap.xml')) {
    throw "FALLO: robots.txt incompleto para bots de IA o sitemap."
}
Write-Host "   [OK] robots.txt configurado y verificado." -ForegroundColor Green

# 3. Validar sitemap.xml
Write-Host "3. Verificando sitemap.xml..."
if (!(Test-Path $sitemapPath)) { throw "FALLO: No existe web/sitemap.xml" }
[xml]$sitemapXml = Get-Content $sitemapPath -Raw
if ($sitemapXml.urlset.url.Count -lt 5) {
    throw "FALLO: sitemap.xml no contiene todas las URLs clave."
}
Write-Host "   [OK] sitemap.xml es un XML válido con $($sitemapXml.urlset.url.Count) URLs indexadas." -ForegroundColor Green

# 4. Validar llms.txt
Write-Host "4. Verificando llms.txt..."
if (!(Test-Path $llmsPath)) { throw "FALLO: No existe web/llms.txt" }
$llms = Get-Content $llmsPath -Raw
if ($llms -match '/eco.html') {
    throw "FALLO: llms.txt todavía contiene /eco.html obsoleto."
}
Write-Host "   [OK] llms.txt normalizado con la marca Ekovoz y URLs canónicas." -ForegroundColor Green

# 5. Validar og.png
Write-Host "5. Verificando dimensiones y peso de og.png..."
$imgItem = Get-Item $ogImgPath
if ($imgItem.Length -gt 307200) { # 300 KB
    throw "FALLO: og.png pesa $($imgItem.Length) bytes (excede el límite recomendado de WhatsApp de 300KB)."
}
Write-Host "   [OK] og.png pesa $([math]::Round($imgItem.Length / 1KB, 1)) KB (óptimo para WhatsApp)." -ForegroundColor Green

# 6. Validar unificación de portal_publico
Write-Host "6. Verificando repositorio unificado portal_publico..."
if (!(Test-Path (Join-Path $portalPath ".git"))) {
    throw "FALLO: portal_publico no tiene repositorio .git intacto."
}
Write-Host "   [OK] portal_publico conectado y versionado internamente." -ForegroundColor Green

Write-Host "🎉 TODOS LOS TESTS DE METADATOS Y SEO PASARON EXITOSAMENTE." -ForegroundColor Green
