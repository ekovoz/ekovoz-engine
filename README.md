# 📖 Plataforma Ekovoz — Motor Editorial Recursivo & Biblia Multilingüe Libre

Plataforma editorial abierta y sin conexión (**Rust + WebAssembly**, **\$0/mes**, cero anuncios y cero rastreo) para leer e imprimir la **Biblia completa en 262 lenguas**, los **4 Evangelios (`Evangelios`)** y cuadernillos ilustrados para colorear (**`Los Felices`**, 27 láminas) en formatos físicos (**A4**, **Carta / US-Letter**) y lector web interactivo (**Mostrador Web con Selector ULS**).

### Enlaces Oficiales / Official Links
- **Portal Web Vivo (Live Portal):** https://ekovoz.github.io/
- **Directorio de Biblias PDF para Imprimir (262 Lenguas / 262-Language Printable Bible PDF Directory):** https://ekovoz.github.io/pdf/
- **Los 4 Evangelios (4 Gospels):** https://ekovoz.github.io/evangelios/
- **Los Felices del Señor Jesús (Beatitudes Coloring Booklet):** https://ekovoz.github.io/felices/
- **Preservación Permanente (CERN Zenodo DOIs):**
  - https://doi.org/10.5281/zenodo.25166961
  - https://doi.org/10.5281/zenodo.25166718
  - https://doi.org/10.5281/zenodo.25166770

---

## 📑 Tabla de Contenidos

1. [Arquitectura del Sistema](#-arquitectura-del-sistema)
2. [Los 17 Idiomas en Disco (`16` Base + `stp`), `24` Locales UI y Contenedores `.ekpack` (`7,164` Lenguas Vivas)](#-los-16-idiomas-de-láminas-17-languages-24-locales-ui-y-contenedores-dinámicos-ekpack-7164-lenguas-vivas)
3. [Guía Paso a Paso: Cómo Agregar un Nuevo Idioma (Zero-Friction)](#-guía-paso-a-paso-cómo-agregar-un-nuevo-idioma-zero-friction)
   - [Paso 1: Crear el Paquete Declarativo `languages/<lang>/lang.toml`](#paso-1-crear-el-paquete-declarativo-languageslanglangtoml)
   - [Paso 2: Registrar en `manifest.toml` (Gobernanza Editorial V2)](#paso-2-registrar-en-manifesttoml-gobernanza-editorial-v2)
   - [Paso 3: Inyectar Traducciones en `corpus.json`](#paso-3-inyectar-traducciones-en-corpusjson)
   - [Paso 4: Compilación con `ekovoz-cli`](#paso-4-compilación-con-ekovoz-cli)
   - [Paso 5: Inspección y Control de Calidad](#paso-5-inspección-y-control-de-calidad)
4. [Soporte Bidireccional e Imposición RTL (Inversión Polar)](#-soporte-bidireccional-e-imposición-rtl-inversión-polar)
5. [Estructura de Artefactos Generados (`dist/`)](#-estructura-de-artefactos-generados-dist)
6. [Reglas Canónicas de la Plataforma](#-reglas-canónicas-de-la-plataforma)
7. [Suite de Pruebas Automatizadas](#-suite-de-pruebas-automatizadas)
8. [Licenciamiento Dual](#-licenciamiento-dual)

---

## 🏛 Arquitectura del Sistema

El compilador editorial de Ekovoz se compone de crates modulares desacoplados en Rust nativo y una capa declarativa de internacionalización:

```
ekovoz/
├── languages/                     # Paquetes declarativos de idiomas (lang.toml por idioma)
│   ├── ar/lang.toml               # Árabe (RTL, Noto Naskh Arabic)
│   ├── bn/lang.toml               # Bengalí (Noto Sans Bengali)
│   ├── en/lang.toml               # Inglés (EB Garamond / Noto Sans)
│   ├── es/lang.toml               # Español (EB Garamond / Noto Sans)
│   ├── fa/lang.toml               # Persa (RTL, Noto Naskh Arabic)
│   ├── fr/lang.toml               # Francés (EB Garamond / Noto Sans)
│   ├── hi/lang.toml               # Hindi (Noto Sans Devanagari)
│   ├── id/lang.toml               # Indonesio (EB Garamond / Noto Sans)
│   ├── it/lang.toml               # Italiano (EB Garamond / Noto Sans)
│   ├── ja/lang.toml               # Japonés (Noto Sans JP)
│   ├── ko/lang.toml               # Coreano (Noto Sans KR)
│   ├── pt/lang.toml               # Portugués (EB Garamond / Noto Sans)
│   ├── ru/lang.toml               # Ruso (EB Garamond / Noto Sans)
│   ├── tr/lang.toml               # Turco (EB Garamond / Noto Sans)
│   ├── ur/lang.toml               # Urdu (RTL, Noto Nastaliq Urdu, leading 1.65)
│   └── zh-Hans/lang.toml          # Chino Simplificado (Noto Sans SC)
├── crates/
│   ├── ekovoz-cli/                # CLI orquestador, renderizado Typst dinámico, apply-cascade y subcomandos new-lang / new-work
│   ├── editorial-core/            # Modelos canónicos, contenedores .ekpack (PAX v2 + Zstd-22 codec_id=2), Matriz Bimodal 15-Col y Cascada L1-L5
│   ├── editorial-typeset/         # Moldeado rustybuzz GSUB/GPOS, BiDi UAX#9, imposición 4N creep + Inglis y Oráculo PDF Real hayro + Sauvola 300 DPI
│   ├── editorial-graphics/        # Normalización a 8-bit grayscale, contraste gamma y social previews
│   ├── ekovoz-player-wasm/        # Kernel WASM no_std (RFC 8878 + RFC 8032) y worker PDF unificado (ekovoz_typeset_worker.wasm)
│   ├── qr-stream-core/            # Protocolo de tramas ópticas y códigos fuente Luby Transform (LT/GF(2)) + RS(n, n-4)
│   ├── qr-stream-receiver-wasm/   # Escáner óptico WASM no_std (homografía PGL(3,ℝ) + RS GF(2^8) + LT/GF(2), <52 KB combinado)
│   ├── qr-stream-transmitter/     # Transmisor óptico de tramas matriciales
│   └── xtask/                     # Verificación de 8 candados, trazabilidad AST, lopdf, indexnow, sitemap Star-Bridge y build-web
├── obras/                         # Catálogo de obras canónicas desacopladas dinámicamente
│   ├── felices/                   # Los Felices del Señor Jesús (27 láminas canónicas MAT 5:1–12 -> 28 págs con portada, Clase A)
│   │   ├── manifest.toml          # Definición de la obra y compuertas multilingües
│   │   ├── corpus.json            # Fuente de verdad textual para las 27 láminas
│   │   └── masks.json             # Coordenadas maestras de parches tipográficos
│   ├── evangelios/                # Evangelios V2 (4 Manuales Continuos, 104 encuentros, motor único CLI=WASM, `[V2.0]` público; `[V2.1]` Nodo 5 diferido)
│   │   ├── EVANGELIOS_V2.md       # Constitución Editorial V2 activa
│   │   └── manifest.toml          # Definición de la obra del programa continuo
│   └── biblia/                    # Biblia Políglota (66 libros, 1,189 capítulos, 31,102 versículos, 7,164 lenguas vivas + Tier 0: 2)
│       ├── BIBLIA_V2.md           # Constitución Editorial V2 activa (<= 25,600 B)
│       ├── manifest.toml          # Manifiesto de flujo continuo (0 Bytes Audio, 0 Bytes JPG)
│       ├── polyglot_matrix/       # Semilla original_matrix_66.tsv.zst, 66 .tsv, G_12 (7,164 vivas), Onomasticon 3,100 y Realia 1,800
│       └── corpus/                # Corpus .usfm hidratado por idioma, *_rosetta.json y *_ledger.json
├── packs/                         # Montaje Same-Origin HTTP 206 Range dinámico desde `corpora_registry.toml` (Tiers 0–3 vivos sin `-ND` ni `epo` + 34 fuentes .ttf.zst + talleres Tier 2 .json.zst + ekovoz_fonts_bundle_v1.ekfonts)
├── assets/
│   ├── fonts/                     # Tipografías base SIL OFL 1.1
│   ├── masks.json                 # Máscaras calibradas milimétricamente
│   └── plates_clean/              # Láminas normalizadas en escala de grises de 8 bits (300 DPI)
├── web/                           # SPA estática pura (`< 30 MB` con `0` exclusiones), capa aditiva `L1+L2` (`Aa · ES`, cromo unificado 3-obras `<= 700 px`), Maestro-Detalle 15-col y bóveda SSOT (262 ediciones en `packs_manifest.json` y `packs/`, 34 fuentes `.ttf.zst`)
│   ├── index.html                 # Aplicación raíz con cromo L1 unificado (`#sovereignTopBar`, `#sovereignWorkActions`, `#btnOpenStudioLayer` -> Capa L2 `?layer=studio`, `#authenticityAuditDialog`), 262 ediciones + selector 7,164 lenguas, Brújula + Concordancia, Evangelios V2 (`4 Manuales`) y .hig-switch
│   ├── mostrador.css              # Hoja L1 modular (`<= 12,288 B gz9`, `0 !important`, Temas + `.e2`) + `studio_layer.css` perezosa L2 (`<= 4,096 B gz9`)
│   ├── bible_constants.js         # Constantes SSOT proyectadas 1:1 desde Rust (xtask materialize)
│   ├── mostrador/                 # Módulos ESM cohesionados LCOM4 (`work_shell_router.js`, `studio_layer_host.js`, `tanda_worker_wasm_exec.js`, `tanda_font_loader.js`, `data_layer_editorial.js`, `share_card_panel.js`, `offline_library_panel.js`, `integrity_certificate_panel.js`)
│   ├── sw.js                      # Service Worker clásico Opt-In (`ekovoz-mostrador-v81`, `0 export`, espejo de `sw_routing_core.js`, fallback navigate)
│   ├── manifest.webmanifest       # Web App Manifest instalable
│   ├── sitemap.xml                # Sitemap canónico 0-404 + sitemap_index.xml (HTML indexable, 0 archivos no-HTML)
│   ├── pdf/                       # Hub /pdf/ con 24 hreflang + 262 cápsulas vehiculares indexables
│   ├── evangelios/ & felices/     # Landings estáticas 0-JS ricas para Los 4 Evangelios y Los Felices (CC0)
│   ├── llms.txt                   # Manifiesto conciso para agentes de IA y LLMs
│   ├── llms-full.txt              # Corpus textual continuo completo
│   ├── shards/                    # 12 particiones regionales 3NF (region_01.json .. region_12.json)
│   └── data/packs/                # matrix_tier0.ekpack bimodal v4 (444,364 tokens, HTTP 206 < 95 KB en frío)
└── dist/                          # Artefactos físicos emitidos (68 PDFs en disco: ediciones canónicas de Los Felices + paquetes de campo / taller)
```

---

## 🌍 Los `16` Idiomas de Láminas (`17` `languages/`), `24` Locales UI y Contenedores Dinámicos `.ekpack` (`7,164` Lenguas Vivas)

*Los Felices* (`27` láminas) publica ediciones gráficas ilustradas en `16` idiomas base (`17` paquetes declarativos en `languages/` sumando `stp`; `24` locales UI en `web/i18n/`), mientras que *Evangelios V2* (`4` Manuales Continuos de Discipulado, `104` encuentros, motor único `CLI = WASM`, `Libro 1..N` / `Cuadernillo 4N`) y *La Biblia* operan directamente desde contenedores dinámicos `.ekpack` (`262` activos en `packs_manifest.json` y `packs/`) y [`obras/biblia/corpora_registry.toml`](obras/biblia/corpora_registry.toml) + `MASTER_CENSUS.json` (`253` lenguas activas en Evangelios V2; Biblias en `Tier 0` `he`/`grc`, `Tier 1` `66/66`, `Tier 2` `27 NT + Taller AT` y `Tier 3` porciones humanas en Dominio Público sobre el censo de **`7,164` lenguas vivas `ISO 639-3`**, `0` lenguas muertas o artificiales, con ruteo geográfico $O(1)$ de `0` RTT `8,788 B` nibble table con exclusividad CPLP):

| Código | Idioma | Autónimo | Dirección | Familia Tipográfica | Calibración Tipográfica |
| :--- | :--- | :--- | :---: | :--- | :--- |
| `es` | Español | Español | LTR | EB Garamond / Noto Sans | Estándar (1.0) |
| `en` | Inglés | English | LTR | EB Garamond / Noto Sans | Estándar (1.0) |
| `fr` | Francés | Français | LTR | EB Garamond / Noto Sans | Estándar (1.0) |
| `pt` | Portugués | Português | LTR | EB Garamond / Noto Sans | Estándar (1.0) |
| `it` | Italiano | Italiano | LTR | EB Garamond / Noto Sans | Estándar (1.0) |
| `id` | Bahasa Indonesia | Bahasa Indonesia | LTR | EB Garamond / Noto Sans | Estándar (1.0) |
| `tr` | Turco | Türkçe | LTR | EB Garamond / Noto Sans | Estándar (1.0) |
| `ru` | Ruso | Русский | LTR | EB Garamond / Noto Sans | Estándar (1.0) |
| `zh-Hans`| Chino Simplificado | 简体中文 | LTR | Noto Sans SC | `font_size_scale = 1.05` |
| `ja` | Japonés | 日本語 | LTR | Noto Sans JP | `font_size_scale = 1.02` |
| `ko` | Coreano | 한국어 | LTR | Noto Sans KR | `font_size_scale = 1.00` |
| `hi` | Hindi | हिन्दी | LTR | Noto Sans Devanagari | `font_size_scale = 1.05` |
| `bn` | Bengalí | বাংলা | LTR | Noto Sans Bengali | `font_size_scale = 1.05` |
| `ar` | Árabe | العربية | RTL | Noto Naskh Arabic | `font_size_scale = 1.10` |
| `ur` | Urdu | اردو | RTL | Noto Nastaliq Urdu | `line_height_scale = 1.65` |
| `fa` | Persa | فارسی | RTL | Noto Naskh Arabic | `font_size_scale = 1.08` |

---

## 🚀 Guía Paso a Paso: Cómo Agregar un Nuevo Idioma (Zero-Friction)

Gracias a la arquitectura declarativa de **Language Packs**, agregar un idioma no requiere modificar una sola línea de código en Rust.

### Paso 1: Crear el Paquete Declarativo `languages/<lang>/lang.toml`

Crea el archivo `languages/<nuevo_codigo>/lang.toml`:

```toml
code = "de"
slug = "de"
name = "Alemán"
autonym = "Deutsch"
direction = "ltr"             # "ltr" o "rtl"
script = "Latn"
font_family = "EB Garamond"
line_height_scale = 1.0
font_size_scale = 1.0
locale = "de_DE"
approved = true
```

### Paso 2: Registrar en `manifest.toml` (Gobernanza Editorial V2)

Abre `obras/<obra_id>/manifest.toml` (ej. `obras/felices/manifest.toml`) y agrega:

```toml
[[translations]]
lang = "de"
approved = true
```

### Paso 3: Inyectar Traducciones en `corpus.json`

Abre `obras/<obra_id>/corpus.json`. En cada lámina de las 27 láminas que contenga texto, añade la clave de tu nuevo idioma:

```json
{
  "plate_id": "0005",
  "texts": {
    "es": { "text": "…", "status": "canonico" },
    "de": {
      "text": "Selig sind, die da geistlich arm sind; denn ihrer ist das Himmelreich.",
      "status": "canonico"
    }
  }
}
```

### Paso 4: Compilación con `ekovoz-cli`

Ejecuta la compilación oficial:

```powershell
# Compilar idioma específico en A4
cargo run -p ekovoz-cli -- compile --work felices --lang de --paper a4

# Compilar todos los idiomas registrados
cargo run -p ekovoz-cli -- compile --work felices --lang all
```

### Paso 5: Inspección y Control de Calidad

Verifica los artefactos generados en `dist/<lang>/v1/campo/` y `dist/<lang>/v1/mostrador/`:
- `felices-<lang>-v1-sheets.pdf`: 28 páginas secuenciales.
- `felices-<lang>-v1-booklet.pdf`: 14 pliegos horizontales saddle-stitch listos para doblar y engrapar.

---

## 🔄 Soporte Bidireccional e Imposición RTL (Inversión Polar)

Para lenguas con dirección de lectura de derecha a izquierda (**Árabe `ar`**, **Urdu `ur`**, **Persa `fa`**), Ekovoz aplica un algoritmo de **Inversión Polar de Pliegos**:

1. **Cuadernillo Físico (Saddle-Stitch):**
   - En LTR (encuadernación a la izquierda): el pliego exterior coloca la contraportada a la izquierda y la portada a la derecha: `[Pág 28, Pág 1]`.
   - En RTL (encuadernación a la derecha): el pliego exterior se invierte polarmente para que la portada quede en la cara derecha según el sentido de apertura oriental: `[Pág 1, Pág 28]`.
   - El pliego interior (centro del folleto) pasa de `[Pág 14, Pág 15]` en LTR a `[Pág 15, Pág 14]` en RTL.
2. **Diagrama de Encuadernación:**
   - En LTR: se renderiza en la página 2 (pliego exterior izquierdo interior `spread.left_page == 2`).
   - En RTL: se renderiza en `spread.right_page == 2`.
3. **Caligrafía Nastaliq:**
   - La tipografía `Noto Nastaliq Urdu` requiere un factor de interlineado vertical compensado (`line_height_scale = 1.65`) para evitar colisiones de trazos descendentes.

---

## 📦 Estructura de Artefactos Generados (`dist/`)

Cada idioma compilado produce:

```
dist/<lang>/v1/
├── campo/
│   ├── felices-<lang>-v1-sheets.pdf    # 28 págs secuenciales (A4 y Letter)
│   ├── felices-<lang>-v1-booklet.pdf   # 14 pliegos horizontales para engrapar
│   ├── a4/                             # Subcarpeta con variante métrica internacional
│   └── LEEME.txt                       # Guía de impresión neutral
└── mostrador/
    ├── felices-<lang>-v1-sheets.pdf    # Descarga directa para la web
    ├── felices-<lang>-v1-booklet.pdf   # Descarga directa para la web
    ├── 01.jpg .. 27.jpg                # Perfil fotográfico de las láminas
    ├── compartir.txt                   # Mensaje localizado para compartir
    └── LEEME.txt                       # Guía de impresión neutral
```

---

## 🏛️ Arquitectura Desacoplada Multi-Obra (`obras/`)

Ekovoz no está anclado a una sola obra. El sistema descubre dinámicamente cualquier obra alojada en el directorio `obras/`:

```
obras/
├── biblia/                    # Constitución BIBLIA_V2.md, MASTER_CENSUS.json, RELACION_MAESTRA.md, corpus/ (66 libros)
├── felices/                   # Obra Clase A (27 láminas) -> 28 págs / 14 pliegos
│   ├── manifest.toml
│   ├── corpus.json
│   └── masks.json
└── evangelios/                # Evangelios V2 público: 4 Manuales Continuos (104 encuentros, Libro 1..N / Cuadernillo 4N, 253 lenguas)
    ├── EVANGELIOS_V2.md
    └── manifest.toml
```

### Comandos de Compilación Multi-Obra:
```powershell
# Compilar una obra específica
cargo run -p ekovoz-cli -- compile --work felices --lang all
cargo run -p ekovoz-cli -- compile --work evangelios --lang es
cargo run -p ekovoz-cli -- compile --work biblia --lang stp --paper letter

# Verificar e hidratar tablas de la matriz políglota de 66 libros, extraer Rosetta y actualizar el censo
cargo run -p ekovoz-cli -- fetch-sources
cargo run -p ekovoz-cli -- extract-rosetta --lang stp
cargo run -p ekovoz-cli -- build-matrix
cargo run -p ekovoz-cli -- census --update
cargo run -p ekovoz-cli -- verify-canon --work biblia

# Compilar todas las obras del catálogo editorial
cargo run -p ekovoz-cli -- compile --work all --lang all
```

---

## ⚡ Comandos CLI de Onboarding Rápido

Para acelerar la incorporación de obras y lenguas sin manipulación manual propensa a errores:

```powershell
# Crear un nuevo paquete declarativo de idioma (ej. alemán 'de')
cargo run -p ekovoz-cli -- new-lang --code de --name "Alemán" --autonym "Deutsch" --script Latin --direction ltr --font "Noto Sans"

# Crear el andamiaje completo para una nueva obra (ej. 'proverbios')
cargo run -p ekovoz-cli -- new-work --work-id proverbios --title "Proverbios Ilustrados" --class A
```

---

## 📐 Invariantes Físicas y Verificación Estructural con `lopdf`

Para garantizar que ningún archivo PDF sufra de páginas en blanco accidentales o saltos de página por desborde tipográfico:

- **Hojas Sueltas (Sheets):** Exactamente $N_{\text{láminas}} + 1$ páginas (Página 1 de portada/créditos + $N$ láminas).
- **Cuadernillo (Booklet):** Exactamente $\lceil(N+1)/2\rceil$ pliegos apaisados saddle-stitch.
- **Inspección de Bajo Nivel:** El comando `cargo run -p xtask -- verify-canon` utiliza la biblioteca nativa `lopdf` para inspeccionar el árbol `/Pages` de los 32 PDFs sin rasterización gráfica pesada, abortando la pipeline con código de error si una sola página se desfasa.

---

## 🤖 Arquitectura Dual-Head para Agentes de IA y GEO (Generative Engine Optimization)

Ekovoz implementa la especificación estándar de `llmstxt.org` con entrega diferenciada:

1. **`web/llms.txt`**: Manifiesto conciso de contexto para agentes LLM (Perplexity, ChatGPT Search, Claude).
2. **`web/llms-full.txt`**: Corpus continuo completo con referencias bíblicas canónicas.
3. **Particiones Markdown `web/llms/<work>/<lang>.md`**: Documentos limpios en Markdown puro con metadatos YAML frontmatter, eliminando el consumo innecesario de tokens cuando un agente sólo requiere consultar una lengua específica.

---

## 🌐 Protocolo de Indexación Multimotor (IndexNow, Yandex, Naver, Seznam)

Más allá de Google, Ekovoz integra el protocolo oficial **IndexNow** para empujar cambios en tiempo real a los motores de búsqueda globales más utilizados en regiones no occidentales:

- **Bing & Copilot** (Global)
- **Yandex** (Rusia / Eurasia)
- **Naver** (Corea del Sur)
- **Seznam** (Europa Central)

```powershell
# Notificar instantáneamente a todos los motores con clave criptográfica
cargo run -p xtask -- push-index
```

Adicionalmente, `web/sitemap.xml` se genera nativamente en Rust con una **matriz cerrada cartesiana de enlaces recíprocos `hreflang`** (con soporte de `x-default`), cumpliendo con los estándares combinados de indexación regional.

---

## 🍎 Ergonomía Apple-Grade y Experiencia de Usuario Global

El mostrador web (`web/index.html`, junto con sus portales estáticos `/pdf/` y `/datos/`) ha sido diseñado bajo los primeros principios de simplicidad, belleza y utilidad extrema:

1. **Lienzo Físico y Paleta Editorial Neutra:**
   - Inspirado en papel de lino cálido (*Warm Linen* `#f8f6f0`) con tipografía serif clásica local (`"EB Garamond", Garamond, Georgia, serif`), elevación física con sombra de oclusión ambiental multicapa (`GOLD-176`) y *Gallery Dark Mode* `#121316` puramente en CSS.
   - **Cero fuentes externas:** Eliminación absoluta de Google Fonts o CDNs de terceros; cero fugas a la red, privacidad total y renderizado instantáneo (FCP < 150 ms) incluso tras cortafuegos nacionales estrictos.

2. **Conmutador Segmentado de Formato de Papel (Carta vs A4):**
   - Control ergonómico táctil de 48px que alterna dinámicamente entre **Carta / US-Letter** (América) y **A4** (Europa / Asia / Internacional).
   - Actualiza automáticamente las rutas canónicas de descarga (`/dist/${lang}/v1/mostrador/` vs `/dist/${lang}/v1/campo/a4/`) con persistencia en `localStorage` y detección automática de región lingüística.

3. **Visor Focal Open-Plate con Búfer Virtual $\pm 1$:**
   - Muestra la obra abierta a pantalla completa con navegación por toques (swipe móvil), teclado (flechas izquierda/derecha) y zoom modal.
   - Búfer virtual de bajo consumo de memoria ($<12$ MB RAM) que precarga únicamente la lámina anterior y siguiente.

4. **Impresión de 1-Clic e Instructivo de Plegado:**
   - Botón directo de impresión con hoja de estilo `@media print` que aísla la lámina activa a página completa sin cabeceras ni botones web.
   - Micro-modal vectorial de plegado que ilustra en 3 pasos simples el doblado y grapado a caballo (*saddle-stitch*) del cuadernillo.

5. **Compartir Universal y Selector ULS Wikimedia:**
   - Delegación en la API nativa `navigator.share` del sistema operativo móvil, con fallback suave a copia de enlace al portapapeles y toast animado.
   - Modal de idiomas con accesos rápidos directos (Español, English, 简体中文, العربية) y soporte bidireccional LTR / RTL.

---

## 📶 Evasión de Censura y PWA Offline-First

Para permitir la distribución en zonas de conectividad intermitente o redes bajo vigilancia estricta:

- **Service Worker (`web/sw.js`, `ekovoz-mostrador-v81`):** Implementa una estrategia **Cache-First** transparente (`sw_routing_core.js`, `url_route_lens.js`, `print_unified_options.js`, `polyglot_picker_view.js`, `tanda_font_loader.js`, `data_layer_editorial.js`, `/data/evangelios/*` sin `optIn`, `/data/formulaic_index.json` y `/data/onomasticon_3657.json.zst`) con `ignoreSearch` en `/`, `/datos/` y `/pdf/`, excluyendo los PDFs pesados para proteger la cuota local.
- **Web App Manifest (`web/manifest.webmanifest`):** Permite instalar la aplicación en teléfonos móviles Android/iOS directamente desde el navegador, sin depender de Google Play Store ni Apple App Store.
- **Distribución Offline Portable (`web/mostrador/drawer_share.js`):** El protocolo óptico en cámara (`qr_stream_receiver_wasm.wasm`) fue retirado de la UI web pública en `HIG14` (preservado en los crates Rust `qr-stream-*`); en navegador la distribución offline se unifica mediante Bóveda `IndexedDB`, descarga `.ekpack`, Quine HTML autónomo de `66` libros (`deflate-raw`) y copias Sneakernet verificadas con `Ed25519`.

---

## 🛰️ Observabilidad Autónoma a Costo $0, Conteo Nativo de Descargas y Detección de Censura

Ekovoz implementa una arquitectura de telemetría y monitoreo **100% nativa en el ecosistema Microsoft/GitHub**, sin depender de plataformas SaaS frágiles, con **costo $0** y con **cero riesgo de vigilancia para lectores en regímenes de censura**:

1. **Conteo Nativo de Descargas en Servidor (Bypass de Cuota de 100 GB):**
   - Los 32 PDFs canónicos se distribuyen a través de la red CDN global de **GitHub Releases** (respaldada por Amazon S3).
   - Las descargas **no computan contra el límite mensual de 100 GB de ancho de banda de GitHub Pages**.
   - GitHub registra y expone automáticamente el campo `download_count` por archivo en su API REST pública.
   - **Cero código JavaScript de rastreo en el navegador:** 100% inmune a ad-blockers, sin cookies, sin fingerprinting y sin comprometer la seguridad o privacidad de los lectores.
   - Sincronizable en cualquier momento mediante:
     ```powershell
     cargo run -p xtask -- sync-downloads
     ```

2. **Sonda DNS Multi-Resolver & Detección de Bloqueos (`probe-health`):**
   - Ejecuta consultas DoH paralelas a 4 resolvers mundiales independientes: **Cloudflare**, **Google**, **AdGuard DNS** (neutralidad) y **AliDNS** (visibilidad en China y Asia).
   - Valida el apretón de manos TLS y la respuesta HTTP 200 en endpoints críticos.
   - Detecta de forma temprana el envenenamiento de DNS (*DNS Poisoning / GFW*) o caídas de servidor:
     ```powershell
     cargo run -p xtask -- probe-health ekovoz.github.io
     ```

3. **Alerta por Excepción & Notificación Nativa sin SMTP:**
   - Cero boletines o correos rutinarios para evitar saturación de spam.
   - Si la sonda detecta una anomalía (caída de servidor, error 4xx/5xx o discrepancia en IPs resueltas), el workflow automatizado `.github/workflows/health_probe.yml` crea un **GitHub Issue** mencionando a `@owner` con la etiqueta `alerta-anomalia`.
   - La infraestructura nativa de GitHub entrega inmediatamente el correo a la bandeja personal del administrador, sin requerir contraseñas, claves API de SendGrid ni servicios de correo externos.

4. **Persistencia Histórica de Tráfico y Telemetría de IA:**
   - Supera la purga automática de 14 días de la API de GitHub Actions mediante el workflow semanal `.github/workflows/telemetry_archive.yml`.
   - Acumula y versiona de forma atómica en `telemetry/traffic_history.json` las visitas diarias, rutas populares y referrers.
   - Aisla y cuantifica pasivamente el tráfico proveniente de rastreadores y agentes de IA sobre `/llms.txt`, `/llms-full.txt` y `/llms/felices/<lang>.md`.
   - Sincronizable localmente con:
     ```powershell
     cargo run -p xtask -- sync-telemetry
     ```

5. **Canal Voluntario de Reporte e Integridad Abierta (`#footerContactBtn` + `editorial_provenance.json`):**
   - El pie de página global expone el botón `#footerContactBtn` que abre un diálogo modal nativo (`#supportContactDialog`) con campo honeypot anti-bot (`INV-EKO-WEB-001`) y respaldo directo offline `mailto:` por correo cifrado (`0` rastreadores, `0` cookies), junto con `#btnOpenAboutGuidesVerify` (`#authenticityAuditDialog`) que agrupa las 34 guías `llms/*.md` y la verificación Ed25519 / Merkle / DOI Zenodo / Convenio de Berna 15.3.
   - La pestaña de verificación incluye la tarjeta *Acerca de la Integridad y Licencias Abiertas* alimentada por `web/data/editorial_provenance.json` (Convenio de Berna Art. 15.3, DOI CERN Zenodo, Bitcoin OpenTimestamps y Merkle Root), junto con el gestor visual IndexedDB (`ekovoz_vault_v2`), el explorador del Onomasticon (`3,657`) y el comparador de las 6 tradiciones UBS (`ORG/LXX/VUL/RSC/RSO/ENG`).

---

## ⚖️ Reglas Canónicas de la Plataforma

- **Determinismo Temporal (`D8-V2`):** Todas las marcas de tiempo embebidas en metadatos y firmas están ancladas de forma determinista a `2026-01-01T00:00:00Z`, garantizando compilaciones idénticas byte a byte.
- **Cero Placeholders y Trazabilidad por `AST` (`D1-V2`):** Ningún texto provisional, tupla muda ni traducción no auditada entra a distribución oficial; `xtask verify-traceability` valida por `AST` cada requisito `@req[BIB-V2-01..24]`.
- **Invarianza Geométrica:** Ninguna imagen debe sufrir distorsión anamórfica. En papel Carta, se preserva la relación de aspecto $2480:3509$ centrando el lienzo y aplicando márgenes simétricos calculados ($9.215\text{ mm}$).
- **Cero Tofu / Zero Glyph Loss:** La cascada tipográfica universal audita más de 12,000 caracteres del corpus asegurando 0 caracteres `.notdef`.
- **Neutralidad y Blindaje Editorial:** Se prohíbe el uso de nombres civiles de colaboradores y terminología confesional o política sensible en los canales públicos, protegiendo a los receptores en contextos adversos.

---

## 🛡️ Verificación de Integridad y Proveniencia Editorial

- **Sellado Blockchain Bitcoin (OpenTimestamps):** `checksums.sha256.ots` verifica la existencia del repositorio en la blockchain pública de Bitcoin.
- **Depósito CERN Zenodo:** Respaldado con DOI inmutable de acceso abierto bajo licencia `CC-BY-SA-4.0`.
- **Compromiso Criptográfico de Autoría:** Manifiesto con hash SHA-256 de declaración legal jurada bajo el Art. 15.3 del Convenio de Berna.

---

## 🧪 Suite de Pruebas Automatizadas

El proyecto cuenta con `9` crates en Rust (incluyendo `crates/xtask/src/web_data/pericopes_and_sister_works.rs`) y `68` suites automatizadas en Node.js / Chrome Headless (`65` en `tests/web/` incl. `evangelios_v2*.test.mjs` y `state_store_v3ux.test.mjs` + `tests/sw_and_quine.test.mjs` + `tests/e2e/dom_gate.test.mjs` + `tests/e2e/cdp_real_browser.test.mjs`):

```powershell
# Flujo HRV en 2 velocidades (< 15 s preflight + suites Node sin compilar Rust):
# 1) Bucle rápido web/JS/DOM/contratos Fail-Collect (--skip-build + caché SHA-256)
node tests/run_gate.mjs
node scripts/preflight_fast.mjs --max-findings=30

# 2) Cierre de Fase Rust (sin enlaces de integración pesada) y xtask sin wasm-crates
cargo test --lib -j 1 -p xtask -- --test-threads=1

# 3) Giras headless escalonadas (humo rápido vs gira completa)
..\betsela\bin\ergos.exe tour ekovoz --smoke --persona ingeniero_apple_mac

# 4) Compilación/ejecución de xtask con guarda de frescura mtime y linker lld
.\scripts\run_xtask.ps1 verify-web-budget
.\scripts\run_xtask.ps1 verify-canon
.\scripts\run_xtask.ps1 verify-traceability

# 3) Cierre integral de Ola en 1 sola pasada sobre los 5 binarios consolidados
cargo nextest run --build-jobs 1 --test-threads 1 --workspace

# Materializar artefactos DAG con early-cutoff (`7` etapas en `artifact_freshness.lock.json` + `6` etapas en `dag_manifest.json`) y reconstruir datos web
cargo run -j 1 -p xtask -- materialize
cargo run -j 1 -p xtask -- verify-freshness
cargo run --release -j 1 -p xtask -- build-web-data --no-pdf

# Ejecutar los 8 candados deterministas sobre los 66 libros y modernización doble-ancla
cargo run --release -p xtask -- verify-eight-locks --lang es
cargo run --release -p xtask -- translate-modernize --lang es --dual-anchor

# Ejecutar las 65 suites web del mostrador/Tribunal fuera de web/ y las compuertas E2E Headless
node tests/no_process_runner.mjs
node --test tests/e2e/dom_gate.test.mjs tests/sw_and_quine.test.mjs tests/e2e/cdp_real_browser.test.mjs

# Rayos-X binarios WASM (< 52 KB) y guardas estrictas de superficie/debris en Ortho + Nexus
..\betsela\bin\ortho.exe wasm-xray web/wasm/ekovoz_player_wasm.wasm --max-combined-bytes 52000 --top-monomorphs
..\betsela\bin\ortho.exe slice-lint .
..\betsela\bin\ortho.exe budget-guard
..\betsela\bin\ortho.exe debris crates --root . --strict
..\betsela\bin\ortho.exe debris web --root . --unused-exports --strict
..\betsela\bin\ortho.exe surface-guard --strict
..\betsela\bin\betsela.exe nexus status ekovoz

# Verificar presupuesto web (< 30 MB con 0 exclusiones), sustancia y trazabilidad AST
cargo run -p xtask -- verify-web-budget
cargo run -p xtask -- verify-substance
cargo run -p xtask -- verify-traceability
```

---

## ⚖️ Licenciamiento Dual

1. **Código Fuente del Software (`LICENSE-CODE`):** Licencia [MIT](LICENSE-CODE).
2. **Contenido Editorial y Obras Creativas (`LICENSE-CONTENT`):** Licencia [CC-BY-SA-4.0](LICENSE-CONTENT).

## Arquitectura Editorial V2 (`Escala 7,164 Lenguas Vivas + Tier 0` · `BIBLIA_V2.md`)

- **Constitución Editorial V2 (`D1-V2..D14-V2K`, `V2F–V2LH`, `D1-V2LB..D9-V2LH`, `ARB-EKOVOZ-01..124`, `GOLD-686..739`, `Lock P32`):** Especificación canónica activa en `obras/biblia/BIBLIA_V2.md` (`<= 25,600 B`, `languages/<lang>/lang.toml`) con matriz verificada por `AST` (`syn::visit::Visit` + `JsAstModule`) y oráculo anti-Goodhart en `obras/biblia/traceability_matrix.tsv` (`19 REQ-BIB + 24 BIB-V2 = 43` entradas, sin bypass de backticks), módulos cohesivos (`census_and_nibble_routing.rs`, `ekpack_verifier.rs`, `ekpack_binary_codec.js`, `chrome_static_i18n.js`, `sw_routing_core.js`, `vault_indexeddb.js`, `offline_font_bundle.js`, `nt_onomasticon_resolver.rs`, `stp_attested_lexicon.rs`, `streaming_pdf_shaping.rs`, `rosetta/chrf_and_celf250.rs`) con `0` `pub use *`, `<= 1,600 LOC/archivo` y `0` warnings en `clippy --all-targets`, además de matriz canónica de `15` columnas (`col15_translit` en `MatrixRow14` + `66/66` TSVs + `matrix_tier0.ekpack` v4 `446,741` tokens anotados / `136,489` MACULA NT vía `lcs_by_strong_prefer_key`, proyección `col07[w_idx]` `>= 40` dominios `NSM-65/CLICS3` + `∅`, `H0430`/`H6491`/`G3772` saneados, multi-dominio `LN:93` y `biblical_onomasticon_nt_supplement.tsv` `557` filas tipadas `ONO-NT-P-*`/`ONO-NT-L-*`).
- **Clasificación Epistémica Honesta (`0%` Ficción Sintética):** `Tier 0` disjunto (`2` testigos clásicos fuera de las `7,164` lenguas vivas: `he` *WLC* AT + *Delitzsch* NT y `grc` *LXX Swete 1909–1930* `CATSS` AT con `grc_lxx_swete_apparatus.tsv` + *SRGNT* NT), `Tier 1` (`82` Biblias humanas completas `66/66` en lenguas vivas: `es` Doble-Ancla Siglo XXI + `es-1909` en `Frame 67`, `en` + `80` Biblias abiertas `eBible/Door43` bajo `6` tradiciones UBS), `Tier 2` (`105` corpus incl. `stp` *O'dam* SIL 2016 `27/66` NT humano con $U(v)=0.02$ + `39/66` Taller `CELF-250` limpio sin inyección de español en `corpus/stp` AT) y `Tier 3` (`74` porciones abiertas en `.ekpack`), sumando `262` entradas activas y `262` `.ekpack` en `packs/` (tras cuarentena de `jid`), auditadas por `verify-eight-locks` (`Lock P32`, $G^2 \ge 10.83$, Dryer y PDA de comillas tolerancia cero).
- **Contenedor Sellado `.ekpack` (`EV3\x01` + `EKPACK-V3-MANIFEST` + `sign_domain_separated` + `codec_id = 2` `Zstd-22` `PAX v2` + `flags & 0x20` CJK + `meta_zstd_sha256_hex`) + `web/ < 30 MB` + `/packs/`:** Acceso `HTTP 206 Range` (sonda `96 KiB` `0..98303`) sin preflight CORS ni árbol `dist_federation` heredado (`0` `tarjeta.jpg`) sobre `262` packs activos en `packs_manifest.json` (`262` `.ekpack` en `packs/`; `0` `\` USFM crudas, `book_epistemic_tiers` `17 B`), PWA clásico `web/sw.js` (`ekovoz-mostrador-v81`, `sw_routing_core.js`, `0` `export`), kernel frío `no_std` `ekovoz_player_wasm.wasm` (`43,591 B <= 52,000 B`, `0` custom sections; `qr_stream_receiver_wasm` archivado en crates) + worker PDF `ekovoz_typeset_worker.wasm` (`1,859,977 B < 2.0 MB`) con `SHA-256` Authenticate-then-Decompress pre-Zstd + `CRC-32` + `Ed25519` fail-closed, bóveda ACID `IndexedDB` `ekovoz_vault_v2` [`vault_indexeddb.js`] (`v3 SIEVE <= 24`, `Blob.slice` incl. `matrix_tier0.ekpack`) y Quine HTML `66` libros.
- **Tipografía Universal `GSUB/GPOS/BiDi` de `31` Escrituras Canónicas (`<= 14 MB` Techo WASM / `<= 8 MB` Arena, `StreamingPdfSession` `Identity-H` `#[repr(C)] PDFS` + `EditionRenderSpec` `14+2` + `17/18` Evangelios V2 con colofón dual en portada) + Oráculo `MTF³` `hayro 300 DPI` + `Sauvola`:** `34` fuentes `.ttf.zst` en `/packs/fonts/` (`36` archivos, `10.91 MiB`) y paquete offline verificable `ekovoz_fonts_bundle_v1.ekfonts` (`EKF1`, `5,553,019 B`) con verificación `SHA-256` Pre-Zstd al poblar `IndexedDB` y `@font-face` (`data:font/ttf;base64`) embebido 100% offline en Quine HTML y Tanda (`31` primarias + `3` secundarias, runs UAX #24 tri-script `/F1↔/F2↔/F4`, `0%` Tofu `Hant` `NotoSansTC`, `UAX #29` aksharas + `UAX #14` Kinsoku), `0` `/WinAnsiEncoding`, `Dosis 3` streaming `16/16` tandas, `93` clases $\mathcal{Q}_{31}$ (`31 × 3`) y oráculo `hayro 300 DPI` multipágina en `verify-eight-locks` ($\Delta\chi = 0$).
- **Puente Diglósico en Vista Única XOR, Exclusividad `CPLP` y Cascada Bimodal `CascadePatchV2` `L1–L5` (`D9..D14-V2K`, `D2/D4-V2LB`, `D8-V2LE`, `ARB-EKOVOZ-112..121`):** Proyección XOR de `1` vista en `#bibleVerseViewport`, taller desbloqueado en `24` lenguas sin respaldo silencioso a `stp`, `content-visibility: auto` en Salmo 119 (`176` vv., `~1,064` palabras en `estudio.js`), segmentación silábica Unicode (`~150 WPM` / `39 bits/s`), semirretículo $\Delta_{L1} > \Delta_{L2} > \Delta_{L3}$ vivo (`< 2 ms`) + `ekovoz-cli -- apply-cascade`, tabla nibble $O(1)$ de `7,164` lenguas vivas `ISO 639-3` con exclusividad `CPLP` (`countries.iter().all(...)`), `0` escritura a `portal_publico/`, aislamiento `TempWorkspaceSandbox` RAII (`0` mutaciones en working tree), `no_process_runner.mjs --all` + CDP `RealBrowser` y `verify-traceability` AST (`syn::visit::Visit`) 100% solo lectura.
- **V3 Ronda 4–R13 + Plan HIG3–HIG17 + Ola H17A/B + Evangelios V2 + Olas PM, HIG4 & Ruta Crítica (`v81`):** Arquitectura ortogonal `WorkPlugin` (`L1 /` ↔ `L2 /datos/` ↔ `/pdf/` RTL `border-inline-start`), `mostrador.css` (`<= 12,288 B gz9`), `evangelios_v2_boot.js` (`<= 14,600 B gz9`), `Imprimir` lineal (`80` bloques) y Evangelios V2 restaurado sin `hostedShell`, Registro desacoplado de `Aa`, `Estudio > 3. Raíces` enfocado sin macro I+D en `/`, `Sin conexión ×1` `Cowan <= 6.0`, `OONI` silencioso en `R1`, copy ISO 24495 y `0` violaciones ESM/surface.
