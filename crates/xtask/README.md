# 🛠️ Crate `xtask` — Automatización y Verificación de Cánones

El crate `xtask` proporciona el conjunto de herramientas de mantenimiento, control de calidad e indexación para la plataforma editorial Ekovoz.

---

## 📌 Comandos Disponibles

### 1. `verify-canon` (Auditoría Canónica Integral)
```powershell
cargo run -p xtask -- verify-canon
```
- **Invariantes Físicas con `lopdf`:** Inspecciona matemáticamente el árbol de páginas de los 32 PDFs sin renderizado pesado.
  - Verifica $N_{\text{láminas}} + 1$ páginas en hojas sueltas.
  - Verifica $\lceil(N+1)/2\rceil$ pliegos en cuadernillo.
- **Auditoría de Neutralidad y Blindaje:** Asegura que no existan nombres civiles, pasaportes ni terminología sensible en archivos públicos.
- **Tipografías:** Comprueba la presencia y tamaño de las 9 fuentes TTF canónicas.
- **Dual-Head & SEO:** Regenera `web/llms.txt`, `web/llms-full.txt`, particiones Markdown y `web/sitemap.xml` con matriz cartesiana cerrada de `hreflang`.

### 2. `build-web` (Generador Web Nativo en Rust)
```powershell
cargo run -p xtask -- build-web
```
- Genera de forma determinista y nativa las 15 subpáginas estáticas de idioma en `web/<lang>/index.html`.
- Inyecta metadatos canónicos, dirección de texto (`dir="rtl"` para árabe, urdu y persa), títulos localizados y enlaces de descarga a los 32 PDFs.
- Elimina totalmente la dependencia de scripts externos o interpretadores PowerShell/Node.js en tiempo de despliegue.

### 3. `push-index` (Protocolo IndexNow Multimotor)
```powershell
cargo run -p xtask -- push-index
```
- Escribe la clave de verificación criptográfica en `web/4a7b9c1d2e3f4g5h6i7j8k9l0m.txt`.
- Envía un payload JSON en lote a `https://api.indexnow.org/indexnow` notificando simultáneamente a **Bing, Yandex, Naver y Seznam** sobre todas las URLs canónicas del proyecto.

### 4. `clean-debris` (Purga Anti-Debris)
```powershell
cargo run -p xtask -- clean-debris
```
- Elimina sistemáticamente archivos temporales (`.tmp`, `.bak`), directorios obsoletos (`dist/tmp_test`, etc.) y previene la acumulación de código arcaico en el repositorio.

### 5. `build-og` (Tarjeta Social Open Graph)
```powershell
cargo run -p xtask -- build-og
```
- Genera la imagen optimizada `web/og.png` (1200x630 píxeles, < 300 KB) con vista previa de tres láminas para mensajería instantánea.

### 6. `process-plates` (Pre-procesamiento Gráfico Canónico)
```powershell
cargo run -p xtask -- process-plates
```
- Aplica el pipeline de visión computacional (filtrado bilateral, umbralización local de Sauvola y normalización a 8-bit grayscale con percentil 98) sobre las láminas maestras.

### 7. `probe-health` (Sonda DNS Multi-Resolver & Anti-Censura)
```powershell
cargo run -p xtask -- probe-health ekovoz.github.io
```
- Realiza consultas DoH concurrentes a 4 resolvers mundiales independientes:
  - **Cloudflare** (`1.1.1.1` / `cloudflare-dns.com`)
  - **Google** (`8.8.8.8` / `dns.google`)
  - **AdGuard DNS** (`dns.adguard-dns.com` - neutralidad y privacidad)
  - **AliDNS** (`dns.alidns.com` - visibilidad en China / Asia)
- Ejecuta apretón de manos TLS y verificación de código HTTP 200 en endpoints clave (`/`, `/sitemap.xml`, `/llms.txt`).
- Detecta tempranamente envenenamiento DNS (*DNS poisoning*), caídas o bloqueos de red sin depender de SaaS externos.

### 8. `sync-downloads` (Conteo Nativo de Descargas en GitHub Releases)
```powershell
cargo run -p xtask -- sync-downloads
```
- Consulta la API REST de GitHub Releases (`api.github.com/repos/ekovoz/ekovoz/releases`).
- Deserializa el campo `download_count` de cada asset PDF servido directamente desde el CDN de Amazon S3 de GitHub.
- Acumula métricas por idioma (`es`, `ru`, `zh-Hans`, etc.) y formato (`sheets` vs `booklet`) en `telemetry/downloads_history.json`.

### 9. `sync-traffic` (Persistencia de Tráfico y Telemetría de IA)
```powershell
cargo run -p xtask -- sync-traffic
```
- Consulta periódicamente la GitHub Traffic API (`views`, `popular/paths`, `popular/referrers`).
- Fusiona de forma determinista el histórico diario en `telemetry/traffic_history.json`, evitando la purga nativa de 14 días de GitHub.
- Cuantifica pasivamente el consumo de agentes y rastreadores de IA sobre `/llms.txt`, `/llms-full.txt` y `/llms/felices/<lang>.md`.

### 10. `sync-telemetry` (Orquestador Integral de Telemetría)
```powershell
cargo run -p xtask -- sync-telemetry
```
- Ejecuta en un solo comando determinista `sync-downloads` y `sync-traffic`. Utilizado en el workflow automatizado `.github/workflows/telemetry_archive.yml`.

