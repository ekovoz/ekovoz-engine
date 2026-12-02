# Constitución Soberana V2: Ekovoz Biblia Políglota (`Escala 7,164 Lenguas Vivas + Tier 0` · `@req[BIB-V2-01]`)

> **Estado:** Fuente Única de la Verdad Activa (`SSOT V2`, `<= 25,600 B` · `Decisiones 1-A+ .. 10-A+` + `V2F–V2L-F` · `D1-V2LAP..D9-V2LF`)
> **Archivo Histórico Inmutable (`Rondas 1–45`):** [`archivo/biblias_v1_rondas1_45.md`](./archivo/biblias_v1_rondas1_45.md) (`SHA-256: f9f293e93ef75d7c28d297c472f96f68377b18015663ec9997ddc00f8ed18435`)
> **Leyes Físicas y Arbitrajes:** [`../../ciencia/04_ARBITRAJE_EPISTEMICO.md`](../../ciencia/04_ARBITRAJE_EPISTEMICO.md) (`ARB-EKOVOZ-01` .. `ARB-EKOVOZ-132` · `GOLD-686..739` · `+ Olas R8A/R8B D1-R8..D9-R8`)

---

## 1. Las 8 Decisiones Arquitectónicas Soberanas Calibradas (`D1-V2` .. `D8-V2`)

> **Nota de Gobernanza:** La antigua propuesta `D9` queda descartada de forma permanente. Todo módulo Rust, script JS/WASM y artefacto de datos obedece exclusivamente las decisiones **`D1-V2` a `D8-V2`** calibradas con las remediaciones **`1-A+` a `10-A+`** y las evoluciones verificadas **`V2F–V2L-F`** (`ARB-EKOVOZ-88..121`, `GOLD-686..739`):

1. **`D1-V2` (`1-A+`, `10-A+`, `D12-V2H`) — Constitución Compacta `BIBLIA_V2.md` (`<= 25 KB`) + Trazabilidad Estructural por `AST`:**
   - Separa la constitución operativa compacta (`<= 25,600 B`) del registro histórico congelado (`archivo/biblias_v1_rondas1_45.md`) y verifica biyectivamente cada requisito `@req[BIB-V2-01..24]` mediante `syn::parse_file` (`AST` real en Rust) y el analizador recursivo `JsAstModule` libre de cadenas literales en JS/MJS, prohibiendo tuplas mudas `let _ = (...)` y búsquedas ingenuas por subcadena (`ba0918/kotowari`, `ShallGuard/shallguard-rs` `GOLD-498`, `GOLD-719`).
2. **`D2-V2` (`2-A+`, `9-A+`, `D4..D6-V2F`, `D2-V2LAP`) — Fábrica Offline de Modernización Doble-Ancla Siglo XXI (`Petuhah/Setumah` + `Kephalaia`) + `Swete LXX CATSS`:**
   - Opera sobre bloques atómicos $|B_k| \le 20$ versículos en fronteras `Petuhah/Setumah` (AT) y `Kephalaia` (NT) anclados en **(a)** la Matriz Original `WLC/SRGNT` (`C01..C15` incl. `col15_translit`, `0` `H3068` sintéticos), **(b)** `RV1909` con desambiguación paralela `(Lexema × Strong C05 × Dominio C07)` + las `262` reglas `IGC` + acentuación prosódica RAE de clíticos (preservando `-los/-las/-les/-nos` en gerundios e imperativos `ignorán`/`conversad`) + alcance coordinado `+COND_PROTASIS` y **(c)** `MATTR_50 >= 0.62` calibrado con densidad morfológica `HNp >= 0.35` (`GOLD-503`, `GOLD-701`, `GOLD-713`).
   - El Antiguo Testamento griego (`grc` `01_GEN..39_MAL`) aplica la permutación biyectiva conservadora de masa **`CATSS`** sobre **Henry Barclay Swete (`1909–1930`)** (`JER 38:31 -> JER.31.31` `διαθήκην καινήν`, `PSA 50 -> PSA.51` *Miserere*, `GEN 2:25/3:1`, `PRO 24–31`, lagunas de `B` unificadas bajo `⟦— B (Swete 1909): minus Vorlage⟧` y aparato en `grc_lxx_swete_apparatus.tsv`) + `SRGNT` en el NT (`40_MAT..66_REV`), con `0%` griego sintético.
3. **`D3-V2` (`3-A+`, `5-A+`, `D1..D2-V2H`, `D7-V2LAP`) — Contenedor Sellado Autónomo `.ekpack` (`codec_id = 2` Diccionario Compartido `Zstd-22` sobre `PAX v2` + `Frame 67` `RLZ`):**
   - Cada lengua se empaqueta en un contenedor autónomo `.ekpack` (`magic 0x8F92EAB1`, `codec_id = 2` `PAX v2 + Diccionario Compartido Zstd-22`, `0` barras `\` USFM residuales, grupoide estrellado `ORG` de `6` tradiciones UBS, `GOLD-673`, `GOLD-685`, `GOLD-719`) decodificable en `tempdir()` vacío con **`0` lecturas externas a `std::fs`** y **`0` artefactos legados `.eco.zst` o `.delta.zst` en disco**:
     - `Frame 0`: Diccionario compartido estratificado `Zstd` (`<= 32 KB` `ZSTD_RAW_DICT_SYM_TAG`) + vocabulario `PAX v2` (`sep_b = 24 -> 0xFD` biyectivo sin espacio para CJK `Hani/Jpan/Kore` + colocaciones `PMI`), tabla de rangos de `66` libros, bitfield `book_epistemic_tiers` (`17 B`), `flags & 0x20` CJK y `Ed25519` (`EV3\x01` + `EKPACK-V3-MANIFEST` + `meta_zstd_sha256_hex` fijada a llave pública raíz).
     - `Frames 1..66`: Un frame `Zstd-22` independiente por libro bíblico bajo cotas físicas estratificadas por familia (`<= 980 KiB` latina/CJK aislante `PAX v2` [`en`, `id`, `stp`, `zh-Hans`]; `<= 1,100 KiB` flexiva/multi-byte UTF-8 incl. `ja`, `ko`; `<= 1,175 KiB` con `Frame 67` `RLZ`; `<= 1,220 KiB` cantilada/politónica `he`/`grc`; `<= 320 KiB` porción `Tier 3`).
     - `Frame 67` (opcional intra-lengua): Delta `RLZ` diacrónico/pluricéntrico incrustado dentro del pack canónico (`es-1909` dentro de `es.ekpack` `<= 195,000 B`, eliminando `es-1909.ekpack` autónomo duplicado).
4. **`D4-V2` (`6-A+`, `7-A+`, `D6..D8-V2H`) — Impresora Bimodal Unificada Sin `OOM` (`<= 14 MB` Techo WASM / `<= 8 MB` Arena, `StreamingPdfSession` `Identity-H`, `34` Fuentes `.ttf.zst` en `31` Escrituras + `MTF³` `Sauvola`):**
   - **Carril A (`Dosis 1`, `<= 12` págs):** Extracción o síntesis bimodal con `ordinalOf` canónico (`GEN..REV`) sin lanzar excepción cuando no existe PDF estático.
   - **Carril B (`Dosis 2` Libro/Bloque, `Dosis 3` Biblia y Ediciones `1..16`):** `StreamingPdfSession` (`streaming_pdf_kernel.rs` + `streaming_pdf_shaping.rs` + `ekovoz_typeset_worker.wasm` `1,704,416 B` `#[repr(C)] PDFS` `0x50444653` y guardia `out_ptr >= 4096`) subconjunta e incrusta `/FontFile2` `Identity-H` una sola vez (`0` `/WinAnsiEncoding`) con runs UAX #24 tri-script `/F1↔/F2↔/F4` (`05_interlineal_estudio`) sin tofu (`ar/hi/05`), techo `<= 14 MB` RAM (`<= 8 MB` arena), perfiles `01_..14_` `1:1`, **`34` fuentes `.ttf.zst`** (`31` escrituras `ISO 15924` primarias + `3` secundarias, CJK `< 1.8 MB` `NotoSansTC`) en `/packs/fonts/` (`0` `.step_by(9)`, `UAX #29` + `UAX #14`), Ediciones `15` (`62%/38%`) y `16` (`45 mm` CC0) y `MTF³` `21×21` + `Sauvola` ($\Delta\chi = 0$).
5. **`D5-V2` (`4-A+`, `D3..D5-V2H`, `D2..D5-V2LD`) — Árbol `web/ < 30 MB` con `0` Exclusiones + Montaje Same-Origin `/packs/` (`HTTP 206` `96 KiB` + Bóveda ACID `Blob` IndexedDB + Quine `66` Libros):**
   - `measure_deployable_core_web_engine_bytes` mide recursivamente **el `100%` de `web/` con `0` exclusiones (`DISCARD-018`)**, manteniendo `web/ < 30,000,000 B`, mientras `/packs/` (`mount_base` particionable a `/packs-r01..r12` cuando supera `700 MB`, `0` Git-LFS, deploy en rama huérfana) sirve **Same-Origin (`0` CORS)** los `.ekpack` vivos activos de [`corpora_registry.toml`](corpora_registry.toml) (`T0..T3`, `book_epistemic_tiers` `17 B`) + `/packs/fonts/*.ttf.zst` (`34` fuentes), Bóveda ACID [`vault_indexeddb.js`] (`tx.oncomplete`, `Blob.slice` incl. `matrix_tier0.ekpack`, `0` copia en `CacheStorage`), sonda `HTTP 206` `96 KiB`, `sw.js` clásico (`0` `export`, `sw_routing_core.js`, `mode === "navigate"`), Quine `66` libros y cámara `PGL(3,ℝ)`.
6. **`D6-V2` (`8-A+`, `9-A+`, `D1..D3-V2F`, `D9..D10-V2H`, `D6..D8-V2LD`) — Honestidad Epistémica Diglósica (`Tier 0` Disjunto + `Tiers 1–4`), Síncopa `/` en `C03`, `matrix_tier0.ekpack` Bimodal v4 y Cascada `L1–L5`:**
   - Separa prefijos inseparables hebreos con `/` en `C03`, flexiona `C09` AT, proyecta `col07[w_idx]` hacia `NSM-65/CLICS3` (`>= 40` dominios + `∅`), rutea `8,788 B` nibble `O(1)` (`CPLP` sin `"amazonas"`), empaqueta `matrix_tier0.ekpack` v4 (`<= 28 KB` + `win0 < 95 KB` + `4` DIV `Zstd-22` + `15` descriptores `444,364+` tokens), proyecta `1` vista XOR, sella `O'dam SIL 2016` (`27/66`, $U(v)=0.02$), calibra PAV $U(v)$ (`ISA 53:5 >= 0.22`) y español limpio en `ZERO_ATTESTED_ROOTS`, `stp_attention_map.tsv` (`0` tags inline) y cascada `L1–L5` (`Beta(4,1.2)` `Dawid-Skene` + `Bühlmann-Straub`) sin respaldo silencioso a `stp`.
7. **`D7-V2` (`3-A+`, `8-A+`, `D5-V2H`, `D10-V2K`, `D5-V2LAP`, `V2L-F`) — `WebCrypto Ed25519` Real + Kernels WASM `no_std < 52 KB` + Óptica Honesta (`ECO-GRID` + `ECOM`):**
   - Verifica `Ed25519` (`RFC 8032`, llave pública raíz `EV3\x01` + `EKPACK-V3-MANIFEST`, custodia única `sign_domain_separated`) y `SHA-256` Authenticate-then-Decompress integrado en WASM sobre `(meta_zstd, sym_zstd, b_slice)` ligado a `bookIdx` antes de `IndexedDB` o `HTTP 206`, con verificación `Ed25519` fail-closed en UI (sin estado pasivo `"pending"`); kernels `no_std < 52,000 B` (`50,928 B = 44,058 B + 6,870 B <= 52,000 B`, `0` custom sections) con `zstd_rfc8878_tiny`, `ed25519_rfc8032_tiny` y `splitmix64 + ECOM + LT/GF(2)` (`whitenBlockXor`, `<= 4 KB` `ECO-GRID 29×29`, Quine `> 4 KB`).
8. **`D8-V2` (`1-A+`, `2-A+`, `D12-V2H`, `D3/D8/D9-V2LAP`) — Cohesión Modular Gobernada por $\Phi_{\text{evol}} \times \text{LCOM}_4$ ($\partial(C)=0$), Guardas Cruzadas `Ortho` + `Nexus` y Oráculo `hayro 300 DPI`:**
   - Particiona módulos únicamente sobre componentes conexas limpias ($\text{LCOM}_4 \ge 2$, $\partial(C)=0$: `census_and_nibble_routing.rs`, `streaming_pdf_shaping.rs` y `chrome_static_i18n.js`) preservando kernels `LCOM4 = 1` y techo `<= 1,600 LOC/archivo`, aisla mutación de tests mediante `TempWorkspaceSandbox` RAII (`GOLD-727`, `0` `portal_publico/`), conecta `run_v2l_diagnostic_sensor_report` + `hayro 300 DPI` en `verify-eight-locks`, audita en `Ortho` barriles ESM + `Rust + WASM` (`0` `UnusedSymbol`, `0` `TestOnlySymbol`, `0` `UnusedEsmExport`, `0` `node:` en navegador) y ejecuta Tribunal `Rayon` `66/66`.

---

## 2. Tablas Operativas Canónicas (`C01..C15` [`col15_translit`] · $\mathcal{P}_1..\mathcal{P}_8$ · `L1–L5` · `14+2` Ediciones)

### 2.1. Esquema Invariante de `15` Columnas (`15` Descriptores en `66/66` TSVs + `matrix_tier0.ekpack` Bimodal `win0 + 4 DIV`)

| Columna (`MatrixRow14` / `matrix_tier0` `15-col`) | Identificador Real en Código | Contenido Canónico (`1NF`, `444,364+` tokens, `0` colisiones proclíticas) |
| :---: | :--- | :--- |
| `C01..C04` | `verse_id`, `word_idx`, `surface_orig`, `lemma` | Referencia `OSIS` (`GEN.1.1..REV.22.21`), posición `1..N`, superficie `WLC/SRGNT` con `/` proclítico y lema vocalizado. |
| `C05..C07` | `strong_ext`, `morph_code`, `sem_domain` | Código `Strong` desambiguado (`H####/G####` sin hashes modulares), morfología `MACULA/Robinson` y dominio `SDBH / Louw-Nida / Concepticon`. |
| `C08..C10` | `gloss_en`, `gloss_es`, `clause_id` | Glosa inglesa (`MACULA/TAHOT + TAGNT`), glosa española flexionada y enlace predicado-argumento `MACULA` (`PRED/A0/A1`). |
| `C11..C15` | `discourse_speech_act`, `pragmatic_focus_empathy`, `nsm_65_primitives`, `cultural_realia_flag`, `col15_translit` | Acto de habla y clusividad `1PL`, foco + `EVID:` + `REF:`, primitivas `NSM-65`, `VOICE/POL` + `Onomasticon 3,100` / `Realia 1,800` y transliteración fonética `col15_translit`. |

### 2.2. Los `8` Candados Deterministas ($\mathcal{P}_1..\mathcal{P}_8$) sobre los `66` Libros

| Candado | Invariante Constitucional Verificado |
| :--- | :--- |
| **`P1` Cardinalidad y Censo `3NF`** | `7,164` lenguas vivas `ISO 639-3` (`Tier 0 = 2` disjunto), `66` libros, `1,189` capítulos y cobertura canónica contra `canon_manifest.json`. |
| **`P2` Z-score Entrópico y Comillas PDA** | Z-score entrópico por familia ($\lvert z_v \rvert \le 3.5$, `Coupé 2019` `~39 bits/s`), integridad `[s_i, e_i]`, saneamiento OCR/inglés y PDA multiescritura sobre packs activos + `Frame 67` `RLZ` verificados (`0` `.rs > 1,600 LOC`). |
| **`P3` Densidad Tipológica y Legibilidad** | Muestreo estratificado `>= 1,000` vv. por pack, ratio morfológico, legibilidad (`AoA <= 11`, `MDD <= 2.6`) y `0` placeholders. |
| **`P4` Raíces `Strong` + `Onomasticon`** | Fidelidad contra `strong_lexicon_14298.tsv.zst` (`0` hashes modulares `32/64-bit`), NT Onomasticon y `1,800` Realia. |
| **`P5` Cero Tofu + `GSUB/GPOS` + Anti-Fuga** | Cobertura `100%` y contornos Bézier SFNT reales en las `31` escrituras `ISO 15924` (`34` `.ttf.zst`, `U+A78C`, `0%` Tofu `Hant`), `0` `.notdef` y `0` fugas. |
| **`P6` Geometría + Imposición `4N`** | Presupuesto bimodal (`A3`/`A4`/`Carta`/`B70`), `StreamingPdfSession` `<= 14 MB` RAM (`1` `/FontFile2` + `/F3` Bold Unicode), *creep* y `4` marcas Inglis. |
| **`P7` `hayro` + `Sauvola` PDF Real + `DK=0`** | Rasterizado `300 DPI` sobre PDF real (`hayro`, $\Delta\chi = 0$ bajo `MTF³ 21×21` + `Sauvola`) y `0` metadatos de host en campo. |
| **`P8` Roles `MACULA` (`A0 ↔ A1`) + `G²`** | Asignación bipartita fail-closed (`0` `.is_ok()`), inducción simétrica `eflomal-rs`/`G²` y polaridad Jespersen en los `66` libros. |

### 2.3. Cascada Comunitaria Bimodal `L1–L5` (`ARB-EKOVOZ-97`: Semirretículo Vivo `L1–L3` en Web + Motor Transaccional `L1–L5` en CLI)

| Nivel | Alcance Lingüístico | Carril Vivo Navegador (`< 2 ms`, `ekovoz_cascade_overlays_v2`) y Carril Transaccional CLI (`ekovoz-cli apply-cascade`) |
| :---: | :--- | :--- |
| **`L1`** | Versículo puntual `(libro, cap, vers)` | **Web:** Sobrecapa firmada `Ed25519` ($\Delta_{L1}$) proyectada al instante en `#bibleVerseViewport`, *Los Felices* (`27` láminas) y *Los Evangelios* (`52` semanas). **CLI:** Mutación atómica `.usfm` con rollback `SHA-256` + `cascade_wal.jsonl`. |
| **`L2`** | Antropónimo / Topónimo (`Onomasticon 3,100`) | **Web:** Proyección $\Delta_{L2}$ con fronteras Unicode `\p{L}` sobre el capítulo e obras hermanas. **CLI:** Actualiza `biblical_onomasticon_3100.tsv` + `<lang>_rosetta.json` y propaga a los `66` libros `.usfm`. |
| **`L3`** | Lexema teológico `Strong H####/G####` | **Web:** Proyección $\Delta_{L3}$ ($\Delta_{L1} > \Delta_{L2} > \Delta_{L3}$) guiada por `Strong` + citas paralelas. **CLI:** Propaga lotes guiados por `annotation_index` en los `66` libros y sincroniza obras hermanas. |
| **`L4`** | Regla morfosintáctica $\vec{\tau}(L) \in \mathcal{G}_{12}$ | **CLI (`apply-cascade`):** Actualiza transaccionalmente `perfiles_ramas/<lang>_typology.toml` (`clusividad`, `evidencialidad`, `orden VSO/SOV/SVO`) sobre columnas `C11..C14`. |
| **`L5`** | Perfil tipográfico / escritura `ISO 15924` | **CLI (`apply-cascade`):** Actualiza `languages/<lang>/lang.toml`, firma con `Ed25519`, recompila `.tsv`/`.ekpack`/`matrix_tier0` y PDFs `300 DPI` con `hayro`. |

### 2.4. Mapeo de las `14+2` Ediciones Físicas ↔ Perfiles del Componedor `StreamingPdfSession` (`<= 14 MB` RAM)

- **`14` Ediciones Canónicas (`dosis_editions_catalog.js` ↔ `editorial_profiles.json` `14/14` `1:1`):** Cubren lectura continua `1col` (`Carta/A4/B70`), pastoral `2col`, bolsillo `3col`, interlineal `15-Col`, `.brf` `40` celdas, cuadernillos `4N` *saddle-stitch* y letra grande/atril.
- **`+2` Ediciones Especiales de Campo y Estudio (`edition_mode = 15 | 16`):** **(15)** `Puente Paralelo Diglósico Bilingüe` (`62%/38%` materna + lengua puente Siglo XXI) y **(16)** `Cuaderno Abierto de Revisión de Campo CC0` (`45 mm` de margen de anotación y control de `80` bloques canónicos).

---

## 3. Arquitectura de `Tier 0` Disjunto + `4` Tiers Epistémicos sobre `7,164` Lenguas Vivas (`INV-SCALE-01..07`)

| Tier | Definición Matemática y Epistémica | Regla de Renderizado, Empaquetado e Impresión |
| :--- | :--- | :--- |
| **`Tier 0`** | **`2` Testigos Autógrafos Ancestrales disjuntos de las `7,164` lenguas vivas:** **`he`** (*WLC* AT cantilado + *Delitzsch* NT) y **`grc`** (*LXX Swete 1909–1930* `CATSS` AT + *SRGNT* NT), `66/66` libros ($U(v)=0.0$). | Contenedores `he.ekpack` y `grc.ekpack` con `"seal.verified"`, vista canónica directa sin cintillo de borrador y enlace directo a `matrix_tier0.ekpack`. |
| **`Tier 1`** | **Biblias humanas vivas (`66/66`, $U(v)=0$, PD/`CC-BY*` sin `-ND`, compuerta generacional moderna `>=1990` / `archaic_hold` para pre-1950):** **`es`** (Siglo XXI + `1909` en `Frame 67`), **`en`** (`BSB`) y activas de [`corpora_registry.toml`](corpora_registry.toml) (grupoide `ORG`). | Lectura directa sin cintillo e impresión `Dosis 1–3`, escalada desde [`corpora_registry.toml`](corpora_registry.toml). |
| **`Tier 2`** | Nuevo Testamento humano verificado (`27/66`, $U(v)=0.02$, **`stp` O'dam SIL 2016** sellado `SHA-256`) + Antiguo Testamento (`39/66`, $U(v)>0$) en lectura limpia comunitaria (`0` comodines ni inglés crudo). | Bitfield `book_epistemic_tiers` (`17 B` en `Frame 0`): NT con sello `seal.verified_nt`; AT en Puente Paralelo Diglósico + Taller `CELF-250`. |
| **`Tier 3`** | Porciones humanas verificadas en Dominio Público (`arp` Arapaho Lc, `bre` Bretón Evangelios, `cha` Chamorro `6` libros en `.ekpack`) o adaptación dialectal asistida (`ASJP LDND <= 0.65`) confinada a revisión comunitaria. | Porción humana verificada en mostrador + Puente Paralelo Diglósico en libros no traducidos; prohibido etiquetar como `CANONICAL_HUMAN_COMPLETE`. |
| **`Tier 4`** | Lenguas vivas sin `.ekpack` bíblico previo (`0 KB` de texto inventado, `0` RTT vía tabla nibble `ISO-639-3` de `8,788 B`): habilitación inmediata vía las **`10` Lenguas Puente Regionales Siglo XXI** (`es, en, fr, pt, ar, ru, sw, hi, id, zh-Hans`) + interlineal `GMIS` `4` líneas + `CELF-250`. | Vista única XOR en Puente Regional correspondiente a su macrorregión `R01..R12` (`13..15 -> pt` lusófono) + escalera `CELF-250` + captura de parches firmados (`Beta(4, 1.2)` `Dawid-Skene` + `SPRT`). |

---

## 4. Contrato de Requisitos Ejecutables `@req[BIB-V2-01..24]`

Cada identificador `@req[BIB-V2-XX]` exige verificación estructural automatizada por `AST` en `crates/xtask/src/traceability.rs` y `obras/biblia/traceability_matrix.tsv`:

- **`@req[BIB-V2-01]` (`D1-V2`):** Existencia e integridad `SHA-256` de `BIBLIA_V2.md` (`<= 25,600 B`) y del archivo congelado `archivo/biblias_v1_rondas1_45.md`.
- **`@req[BIB-V2-02]` (`D1-V2`):** Bijección `1:1` por `AST` (`syn::parse_file` + `JsAstModule`) en `traceability_matrix.tsv` entre `@req[BIB-V2-01..24]`, `D1-V2..D8-V2`, rangos exactos de líneas y pruebas reales sin tuplas mudas ni cadenas falsas.
- **`@req[BIB-V2-03]` (`D8-V2`):** `Lock P8 MACULA` activo en cualquier orden lineal (`ag_pos < pat_pos` y `pat_pos < ag_pos`), rechazando inversiones `Agente <-> Paciente`.
- **`@req[BIB-V2-04]` (`D8-V2`):** Tribunal paralelo `Rayon` sobre los `66` libros completos (`31,102` versículos) con aislamiento `tempdir()`.
- **`@req[BIB-V2-05]` (`D6-V2`, `D8-V2`):** Cero (`0`) hashes modulares (`FNV-1a` `32/64-bit`, `DJB2`, `% 8670`, `% 8674`, `% 5620`) en `strong_lexicon`, con léxico `14,298` en `.tsv.zst` verificado por `SHA-256`.
- **`@req[BIB-V2-06]` (`D6-V2`):** Separación morfológica `/` de proclíticos hebreos (`בְּ/כְּ/לְ/וְ/מִ/הַ/שֶׁ`) con `0` colisiones `H0871/H3807/H2050` en `C01..C14`.
- **`@req[BIB-V2-07]` (`D2-V2`, `D8-V2`):** Purga física de generadores sintéticos (`synthesize_typological_branch_verse`, `transliterate_proper_noun_to_script`, `extract_odam_nt_verses_from_docx_xml`) en `usfm_normalizer`.
- **`@req[BIB-V2-08]` (`D6-V2`, `D8-V2`):** Lectura limpia `Tier 2` para `stp` AT (`0` marcadores inline, huecos en `stp_attention_map.tsv`), `U(v)=0.02` en los `27` libros NT y `MATTR_50` real.
- **`@req[BIB-V2-09]` (`D6-V2`):** Clasificación dinámica `EpistemicTier` desde `corpora_registry.toml` (`Tier 0` `he/grc`, `Tier 1` biblias humanas vivas, `Tier 2` con `book_epistemic_tiers`) impidiendo etiquetar cualquier corpus con $U(v) > 0$ como `CANONICAL_HUMAN_COMPLETE`.
- **`@req[BIB-V2-10]` (`D2-V2`):** Septuaginta continua flexionada de **Swete (`1909–1930`)** con biyección `CATSS` en `grc` AT (`01_GEN..39_MAL`) + `SRGNT` NT y retiro total de corpus sintéticos.
- **`@req[BIB-V2-11]` (`D2-V2`):** Compilador offline conectado `xtask translate-modernize --dual-anchor` (`|B| <= 20` versículos, designadores rígidos kripkeanos `H3070..H3074`/`EXO.6.3`, concordancia nominal/verbal limpia, `es_modernization_ledger.json`, `8` candados + `MATTR_50 >= 0.62`).
- **`@req[BIB-V2-12]` (`D3-V2`):** Contenedor sellado `.ekpack` (`codec_id = 2` Diccionario Compartido `Zstd-22` sobre `PAX v2`, `0` `\` USFM, `6` tradiciones UBS: `<= 980 KiB` base latina aislante, `<= 1,100 KiB` flexiva/multi-byte UTF-8, `<= 1,175 KiB` con `Frame 67` `RLZ`, `<= 1,220 KiB` cantilada/politónica, `<= 320 KiB` porción `Tier 3`) en `tempdir()` vacío con `0` `.eco.zst`/`.delta.zst`.
- **`@req[BIB-V2-13]` (`D5-V2`):** Montaje Same-Origin `/packs/` (`mount_base` particionable, activos de `corpora_registry.toml` + `34` `/packs/fonts/*.ttf.zst`) con `HTTP 206 Range` y árbol `web/ < 30,000,000 B` medido con **`0` exclusiones**.
- **`@req[BIB-V2-14]` (`D7-V2`):** Binarios `.wasm` `no_std` reales compilados (`ekovoz_player_wasm.wasm` + `qr_stream_receiver_wasm.wasm < 52,000 B`) con `zstd_rfc8878_tiny` (`codec_id = 2`), `ed25519_rfc8032_tiny` y receptor óptico continuo `LT + Gauss-Jordan GF(2)` ($K \le 50$) sobre `ECO-GRID 29×29`.
- **`@req[BIB-V2-15]` (`D5-V2`, `D7-V2`):** Verificación real `WebCrypto Ed25519` (llave pública raíz fijada) + integridad de frames antes de `IndexedDB` (`Blob.slice`) y en lecturas `HTTP 206 Range` sobre `.ekpack` y `matrix_tier0.ekpack` sin `EcoDecoderMirror`.
- **`@req[BIB-V2-16]` (`D6-V2`):** Paridad física de las **`34` fuentes `.ttf.zst`** `SIL OFL 1.1` en las **`31` escrituras canónicas `ISO 15924`** (`CharisSIL`, `Cardo`, `NotoSansTC` `0%` Tofu `Hant`, `Tfng`, `Geor`, `Armn`) y Oráculo `Sauvola` `300 DPI` (`tiny-skia` + `sauvola_canvas_oracle.js` $\Delta\chi = 0$).
- **`@req[BIB-V2-17]` (`D4-V2`):** Imposición física `4N` (`/Subtype /Form` XObject `2-up`) con compensación *creep* $0.35\text{ mm/pliego}$ y marcas Inglis de `4` agujeros a `4 mm` del lomo.
- **`@req[BIB-V2-18]` (`D4-V2`):** Componedor `StreamingPdfSession` (`#[repr(C)] PDFS` en **`<= 14 MB` de RAM pico en las `31` escrituras canónicas**, CJK `< 1.8 MB`) con `/F1 + /F2` + `rustybuzz GSUB/GPOS` + `unicode-bidi UAX#9` + `subsetter /FontFile2` único.
- **`@req[BIB-V2-19]` (`D4-V2`):** Impresora Bimodal en `dosis.js`, `drawer_print.js` y `tanda_print_worker.js` (`ekovoz_typeset_worker.wasm` unificado) para `Dosis 1–3` y las `16` ediciones sin truncamientos, sin `Type3` vacíos ni redirecciones `?profile=` falsas.
- **`@req[BIB-V2-20]` (`D6-V2`):** Cascada bimodal `L1–L5` (`L1–L3` viva en navegador con `LOCAL_WORKSHOP_SELF_SIGNED` vs. `VERIFIED_MAINTAINER_ED25519` → `#bibleVerseViewport` + *Los Felices* `27` láminas + *Los Evangelios* `52` semanas, más `L1–L5` transaccional en `ekovoz-cli apply-cascade` e inspector en Gaveta 3 / `taller/`).
- **`@req[BIB-V2-21]` (`D6-V2`, `D8-V2`):** Modo Puente Paralelo Diglósico en vista única XOR para `Tiers 2–4` conectado a `matrix_tier0.ekpack` y a las `10` Lenguas Puente Regionales, con cohesión `estudio.js` (`< 1,350 LOC`, `0` topes `maxRows=240` en capítulo).
- **`@req[BIB-V2-22]` (`D8-V2`):** Suites del Tribunal en `tests/web/*.test.mjs` (`< 950 LOC` c/u), costuras limpias $\Phi_{\text{evol}} \times \text{LCOM}_4$ ($\partial_{\text{mut}}(C)=0$: `state_store.js`, `projection_contract.js`, `cross_work_bridge.js`, `braille_brf_codec.js`, `mostrador.css`), cromo dual Reader/Studio, `0` imports `node:` en navegador, `0` símbolos muertos en `Ortho` y ergonomía `360x800`.
- **`@req[BIB-V2-23]` (`D1-V2..D14-V2K`, `D1-V2LB..D10-V2LE`):** Sincronización de `MASTER_CENSUS.json` (`7,164` lenguas + `Tier 0: 2` + `.ekpack` activos), `RELACION_MAESTRA.md`, `README.md`, `SKILL.md`, `04_ARBITRAJE_EPISTEMICO.md` (`ARB-EKOVOZ-88..119`) y `ADOPTED_REGISTRY.md` (`GOLD-686..739`).
- **`@req[BIB-V2-24]` (`D1-V2..D8-V2`, `D1-V2LB..D10-V2LE`):** Cero warnings de compilación, `100%` de tests Rust y Node en verde, `0` aristas huérfanas en `.nexus/ledger.toml` y recibos `VERIFIED` `Tier 2` en `nexus-radar` + `ortho`.

### 4.1. Fronteras Físicas y Humanas Explícitas (`D2-V2`, `D7-V2`, `V2L-B`)

Quedan fuera del cierre automatizable en software las `4` fronteras físicas y humanas del proyecto:
1. **Traducción humana comunitaria (`Tier 2` AT `stp`, `Tiers 3/4`):** Prohibido sintetizar Escritura por LLM o comodines; depende de revisores nativos y parches `L1–L5`.
2. **Prensa física y Braille:** Fotocopia real de 3ª gen y relieve Marburg Medium (`2.5 mm`).
3. **Canal óptico:** Límite Nyquist (`<= 4 KB` `ECO-GRID 29×29`, `splitmix64 + ECOM`; masivo `.ekpack` vía Quine/archivo).
4. **Custodia de llaves/infraestructura:** Llave raíz `Ed25519` offline, DNS y deploy en GitHub Pages.
- *Rondas (`V3–SEO-RT`):* `V3` (`D1..12-V3EXIT`: SW v50, `<=58 KB` CSS, `evangelios=draft`, `corpora_registry` `0 -ND`), `V4 Scale+HRV` (`sum L1=8.1B`, `512 KiB`, `Noah's Ark >=20%`, `sweep-open-supply`), `SEO-RT` (`242/242` BCP-47 runtime, `ekovoz-mostrador-v65`, `web/pdf/` cápsulas + hub `<=4 MiB`, `sitemap.xml` `0-404`, `verify-seo-parity`).
- *Ola DESB (`D1..14-DESB`):* `probe-open-supply`, `vehicular_bridges.tsv/json` (NO-T1 `0` doble conteo), Fetch.Bible `0-NC/0-ND` (`run`, `lao`, `ces`, `kin`, `ibb`), rescates lossless (`tdx`, `beo`, `hoy`, `sav`, `hin2017 LEV.19.18`), `pua_transcoding_required` (`6` Ethiopic PUA), `251/251` (`Equiv. Canon 55.39%`), `web/<=29.5 MiB` (`26.50 MB`) y rotación IndexNow `32-hex`.
- *Ola GEO (`D1..8-GEO`):* 4º eje `Arca de Noé` por país (`iso3166_countries.tsv` `200` estados ONU+7 `~8.16B`), semáforo anti-Goodhart `T1_NATIVE / T2_T3_NATIVE / VEHICULAR_ONLY / UNCOVERED_ZERO`, `+1.25×` desbloqueo de país en `promote_queued.rs`, `web/data/country_noahs_ark.json` (`<96 KB`) + `/datos/` (`200/200`).
- *Olas ACCT-1 + HRV4-HARVEST2 & Horizonte V3:* `263` `.ekpack` (`T1=82/82` `100%` `0-ND`, `101/200` países `T1Majority`, `8,157.2M` `100%` L1) y doctrina Pareto/Moat/Track-2 en [`ESTRATEGIA_V3_HORIZONTE.md`](./ESTRATEGIA_V3_HORIZONTE.md).
