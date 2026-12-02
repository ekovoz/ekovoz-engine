//! @ekovoz-spec[REQ-BIB-001 | Decisión 55C | biblias.md:L1-L46,L1076-L1145]
//! Fuente Única de Verdad (SSOT) de Constantes Físicas, Tipográficas, Lingüísticas y de Escala Planetaria
//! para `obras/biblia` (proyecto 100% independiente de `felices` y `evangelios`).

/// Macro de trazabilidad a nivel de sentencia (`GOLD-498` `ShallGuard` pattern, `Decisión 53C`).
/// Permite anclar ramas específicas de `match`/`if` a requisitos `REQ-BIB-###` y decisiones `##C`
/// con costo de ejecución `0.00 ns`.
#[macro_export]
macro_rules! enforces_here {
    ($req:literal, $($dec:literal),+ $(,)?) => {
        const _: &[&str] = &[$req, $($dec),+];
    };
}

// ============================================================================
// 1. Invariantes de Pureza de Formato y Escala Planetaria (Secciones 1, 2, 4, 10)
// ============================================================================
pub const AUDIO_BYTES_ALLOWED: usize = 0; // L8, L29: Cero Absoluto de Audio
pub const JPG_RASTER_BYTES_ALLOWED: usize = 0; // L8, L87, L645, L997: Cero Absoluto de JPG en Biblia
pub const LIVING_LANGUAGES_ISO639_3: usize = 7164; // L31, Candado 1: 7,164 lenguas vivas SIL ISO 639-3
pub const PHYLOGENETIC_SUBCLADES_COUNT: usize = 380; // L1123, Decisión 42C: ~380 sub-clústeres Glottolog
pub const CANONICAL_BOOKS_COUNT: usize = 66; // L179: 39 AT + 27 NT
pub const CANONICAL_OT_BOOKS_COUNT: usize = 39; // L179: 39 libros del Antiguo Testamento
pub const CANONICAL_NT_BOOKS_COUNT: usize = 27; // L179: 27 libros del Nuevo Testamento
pub const CANONICAL_CHAPTERS_COUNT: usize = 1189; // L180: 1,189 capítulos
pub const CANONICAL_VERSES_COUNT: usize = 31102; // L180: 31,102 versículos OSIS
pub const MATRIX_COLUMNS_COUNT: usize = 15; // L186, Decisión 15C + D8-V2LF: 15 columnas invariantes (C01..C14 + col15_translit)
pub const MATRIX_TIER0_DESCRIPTORS_COUNT: usize = 15; // V2LB-08: 15 descriptores posicionales en matrix_tier0.ekpack (C01..C14 + c06_translit)
pub const CANONICAL_BLOCKS_COUNT: usize = 80; // L560, Decisión 6C: 80 Bloques Canónicos Invariantes
pub const ATOMIC_BIBLE_BATCHES_COUNT: usize = 1245; // L1011: 1,245 bloques atómicos de <= 25 versículos
pub const SOVEREIGN_SCRIPTS_ISO15924: usize = 31; // V2LB-08 / @req[BIB-V2-16]: 28 base + Tfng, Geor, Armn = 31 escrituras
pub const SOVEREIGN_FONTS_COUNT: usize = 34; // V2LB-08 / @req[BIB-V2-16]: 34 fuentes .ttf.zst empaquetadas
pub const BIBLICAL_ONOMASTICON_COUNT: usize = 3100; // Decisión 43C: 3,100 nombres propios 66/66
pub const BIBLICAL_REALIA_NSM_COUNT: usize = 1800; // Decisión 43C: 1,800 objetos materiales AT
pub const CANONICAL_PERICOPES_COUNT: usize = 2100; // Decisión 2C: ~2,100 títulos de perícopa \s1
pub const CULTURAL_GLOSSES_COUNT: usize = 450; // Decisión 3C: ~450 micro-glosas NSM
pub const OT_QUOTES_IN_NT_COUNT: usize = 350; // Decisión 7C: ~350 citas directas AT en NT
pub const FORMULAIC_PARALLEL_VERSES_COUNT: usize = 4200; // Decisión 7C: ~4,200 versículos formuláicos/paralelos
pub const VERSIFICATION_TRADITIONS_COUNT: usize = 6; // Decisión 34C: WLC, KJV, LXX, Segond, Synodal, Luther
pub const MAX_ATOMIC_BATCH_VERSES: usize = 25; // L391, Decisión 8C: <= 25 versículos por lote
pub const VERTICAL_SLICE_SEED_VERSES: usize = 110; // Decisión 25C: 110 versos semilla en Hora 1
pub const ELICITATION_SEED_SENTENCES: usize = 25; // Decisión 10C: 25 oraciones diagnósticas en texto puro

// ============================================================================
// 2. Física de la Página, Imposición y Ergonomía (Secciones 5, 6, 7)
// ============================================================================
pub const LEGGE_CRITICAL_PRINT_SIZE_MIN_PT: f64 = 7.2; // L421: Tamaño crítico de impresión de Legge
pub const PAPER_THICKNESS_BOND_MM: f64 = 0.088; // L1241: Espesor papel bond 75 g/m2
pub const SHINGLING_OFFSET_PER_SHEET_MM: f64 = 0.35; // L1241: Creep por pliego
pub const MAX_SHEETS_PER_SIGNATURE: usize = 8; // Decisión 49C: M = 8 hojas (32 páginas/cuadernillo)
pub const MAX_PAGES_PER_SIGNATURE: usize = 32; // Decisión 49C: 32 páginas por cuadernillo
pub const MAX_SIGNATURE_CREEP_MM: f64 = 2.45; // Decisión 49C: (8 - 1) * 0.35 mm = 2.45 mm
pub const PEASANT_STITCH_HOLE_DIAMETER_MM: f64 = 4.0; // L1241: Perforación de 4 mm (Inglis)
pub const SIMPLEX_SPINE_MARGIN_MM: f64 = 20.0; // L440: Margen izquierdo fijo Simplex (1 pulgar)
pub const THUMB_RULER_MM: f64 = 20.0; // L565: Medida corporal dedo pulgar
pub const PINKY_RULER_MM: f64 = 10.0; // L565: Medida corporal dedo meñique
pub const BILINGUAL_MATERNAL_WIDTH_PCT: u8 = 62; // Decisión 14C: 62% columna materna
pub const BILINGUAL_BRIDGE_WIDTH_PCT: u8 = 38; // Decisión 14C: 38% columna puente
pub const FELICES_PLATES_COUNT: usize = 27; // D9-R44 / D1-V3UX: 27 láminas canónicas de Los Felices
pub const FELICES_DICHAS_COUNT: usize = 12; // D9-R44 / D1-V3UX: 12 Dichas socráticas
pub const LOW_VISION_MIN_FONT_PT_X10: u16 = 180; // Ed. 13 Baja Visión >= 18.0 pt (décimas de punto)
pub const LAST_LINE_FILL_MIN_RATIO: f64 = 0.18; // Decisión 11C: umbral 18% última línea
pub const LAST_LINE_QUANTUM_SHRINK_EM: f64 = -0.008; // Decisión 11C: tracking -0.008em
pub const HEADER_PASSES_COUNT: usize = 1; // Decisión 12C, 31C: 1 sola pasada sobre PagedDocument
pub const DROPCAP_LINES_SPAN: usize = 2; // Decisión 13C: capitulares de 2 líneas
pub const POETRY_3COL_CAESURA_THRESHOLD: usize = 3; // Decisión 5C: cesura '/' cuando columns == 3
pub const REFUGIO_POCKET_SHEETS: usize = 4; // Decisión 23C: Refugio Bíblico de Bolsillo de 4 hojas
pub const SUBJOINED_CONSONANT_EM: f64 = 0.0; // Decisión 50C: consonantes subscritas = 0.0 em
pub const CJK_WIDE_EM: f64 = 1.0; // Decisión 50C: CJK Wide/Fullwidth = 1.0 em
pub const ALPHABETIC_AVG_EM: f64 = 0.52; // Decisión 50C: avance medio alfabético = 0.52 em

// ============================================================================
// 3. Núcleo Vivo Intergeneracional Siglo XXI y Candados (Secciones 4.4.D y 10.1)
// ============================================================================
pub const MAX_INTERGENERATIONAL_AOA_YEARS: f64 = 11.0; // Decisión 21C: Edad de adquisición <= 11 años
pub const MIN_LEXICAL_PREVALENCE: f64 = 0.96; // Decisión 21C: Prevalencia léxica >= 96%
pub const MAX_MEAN_DEPENDENCY_DISTANCE: f64 = 2.6; // Decisión 21C: MDD <= 2.6
pub const MIN_EIPEN_READABILITY_L: f64 = 80.0; // Decisión 3C y 21C: L >= 80
pub const MAX_EIPEN_READABILITY_L: f64 = 88.0; // Decisión 21C: L <= 88
const MAX_METROLOGICAL_ERROR_RATIO: f64 = 0.15; // Decisión 3C: error metrológico <= 15%
const LEXICAL_ANCHOR_MIN_ACCURACY: f64 = 0.996; // Decisión 4C: exactitud >= 99.6% Chen 1993
const MAX_JACCARD_BRIDGE_CONTAMINATION: f64 = 0.35; // Candado 5: Jaccard < 0.35
const MIN_AGENT_PATIENT_ROLE_SCORE: f64 = 0.92; // Candado 8, Decisión 9C: >= 0.92
const FAST_PATH_ROLE_COVERAGE_MIN: f64 = 0.85; // Decisión 26C: Fast-Path cubre >= 85% con 0 tokens
const PASS_THROUGH_DIACHRONIC_MIN_RATIO: f64 = 0.40; // Decisión 28C: >= 40% Pass-Through con 0 tokens
const CONTINUUM_SHARED_TEMPLATE_MIN: f64 = 0.88; // Decisión 29C: >= 88% plantillas compartidas
pub const QUOTIENT_SPACE_CLASSES_Q31: usize = SOVEREIGN_SCRIPTS_ISO15924 * 3; // 31 scripts x 3 columnas = 93 clases Q31

// ============================================================================
// 4. Límites de Almacenamiento, Red, Air-Gap, Latencia y GitHub
// ============================================================================
pub const MAX_ORTHOGRAPHY_LATENCY_MS: u64 = 50; // Decisión 1C: < 50 ms WFST
pub const ROSETTA_MAX_EXTRACTION_MS: u64 = 2000; // Decisión 19C: < 2,000 ms
pub const MAX_INCREMENTAL_PATCH_MS: u64 = 80; // Decisión 24C: < 80 ms recompilación de bloque
pub const MAX_EXPORT_TALLER_MS: u64 = 25; // Decisión 33C: < 25 ms materialización tardía
pub const MAX_WAL_FOLD_MS: u64 = 100; // Decisión 35C: < 100 ms pliegue CRDT
pub const MAX_MINI_PDF_ASSEMBLY_MS: u64 = 3; // Decisión 30C: < 3 ms ensamblaje Mini-PDF
pub const MAX_VERSE_RANDOM_ACCESS_US: u64 = 2; // Decisión 22C: < 2 us acceso aleatorio FSST
pub const MAX_PAGE_INDEX_JSON_BYTES: usize = 2450; // Decisión 17C: < 2.4 KB CachelineEf / Elias-Fano
/// Cotas físicas de referencia EV3 (`D7-V2LAP`, `ARB-EKOVOZ-87`) + techo RAM anti-DoS (`D5-HRV2`: `1,800 KiB`).
pub const TYPOLOGICAL_MAX_EKPACK_TIER3_BYTES: usize = 320 * 1024;
pub const TYPOLOGICAL_MAX_EKPACK_LATN_EN_ZH_STP_BYTES: usize = 980 * 1024;
pub const TYPOLOGICAL_MAX_EKPACK_DEFAULT_BYTES: usize = 1_100 * 1024;
pub const TYPOLOGICAL_MAX_EKPACK_ES_RLZ_BYTES: usize = 1_175 * 1024;
pub const TYPOLOGICAL_MAX_EKPACK_HE_GRC_BYTES: usize = 1_220 * 1024;
pub const TYPOLOGICAL_MAX_EKPACK_ABUGIDA_3BYTE_BYTES: usize = 1_280 * 1024;
/// Techo máximo en RAM (`1,800 KiB`, `D5-HRV2`): permite Biblias completas en *scriptio continua* (`mya`)
/// conservando defensa estricta contra DoS y manteniendo `MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES = 1 MiB`.
pub const MAX_ECO_ZST_PACK_BYTES: usize = 1_800 * 1024;
/// Cota soberana única para descompresión de frames de control EV3 (`FRAME0`/`META`/`SYMTAB`),
/// unificada a `1 MiB` (`1,048,576 B`, `D4-RC`, Coupé et al. Sci. Adv. 2019 + RFC 3629 UTF-8 3B) conservando defensa anti-Zip-Bomb.
pub const MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES: usize = 1024 * 1024;
pub const MAX_MASTER_BIBLE_PDF_BYTES: usize = 4_500_000; // Decisión 16C y 30C: < 4.5 MB PDF Maestro
pub const MYTE_REBASE_HIGH_BIT: u8 = 0x80; // Decisión 32C: bit alto 0x80 para rebasing MYTE
pub const RAPTORQ_MAX_SOURCE_SYMBOLS_K: usize = 50; // Decisión 46C: K <= 50 símbolos por sub-bloque
pub const OCC_NYQUIST_MIN_FPS: f64 = 6.0; // Decisión 51C: >= 6.0 fps
pub const OCC_NYQUIST_MAX_FPS: f64 = 7.5; // Decisión 51C: <= 7.5 fps anti-rolling-shutter
pub const SW_VIRTUAL_RANGE_STATUS: u16 = 206; // Decisión 48C: HTTP 206 Partial Content virtual
pub const ED25519_SEED_BYTES: usize = 32; // Decisión 52C: semilla determinista RFC 8032 de 32 B
pub const MERKLE_HASH_LEN_BYTES: usize = 32; // Decisión 20C: SHA-256 Merkle root de 32 B
pub const MAX_SITEMAP_TOTAL_BYTES: usize = 2_200_000; // Decisión 37C: < 2.1 MB Star-Bridge sitemaps
pub const MAX_CONTROL_PLANE_WEB_BYTES: usize = 18_000_000; // Decisión 38C y 41C: < 18 MB Plano de Control
pub const REGIONAL_REPOS_COUNT: usize = 12; // Decisión 47C y 48C: b01..b12
pub const SUBREGIONAL_RELEASES_COUNT: usize = 36; // Decisión 47C: 36 releases (3 por región)
pub const MAX_ASSETS_PER_GITHUB_RELEASE: usize = 600; // Decisión 47C: <= 600 assets (< 1,000 límite GitHub)
pub const MAX_INDEXNOW_BATCH_URLS: usize = 10_000; // Decisión 47C: <= 10,000 URLs por POST IndexNow
pub const TOTAL_CANONICAL_DECISIONS: usize = 59; // Decisiones 1C a 59C
pub const TOTAL_REQ_BIB_SECTIONS: usize = 19; // REQ-BIB-001 a REQ-BIB-019

/// Tasa informacional extensiva `rho_max` (B/verso) según banda UTF-8 RFC 3629 y *scriptio continua*
/// (`Coupé et al. Sci. Adv. 2019`, `D5-HRV2`), derivable directamente desde `ISO 15924`.
pub fn utf8_band_bytes_per_verse_bound(iso15924_script: &str) -> usize {
    let sc = iso15924_script.trim();
    if matches!(
        sc,
        "Mymr" | "Thai" | "Khmr" | "Laoo" | "Tibt" | "Hani" | "Hans" | "Hant" | "Jpan"
    ) {
        56
    } else if matches!(
        sc,
        "Deva"
            | "Beng"
            | "Guru"
            | "Gujr"
            | "Orya"
            | "Taml"
            | "Telu"
            | "Knda"
            | "Mlym"
            | "Sinh"
            | "Ethi"
            | "Geor"
            | "Armn"
            | "Hang"
            | "Cans"
            | "Cher"
    ) {
        44
    } else if matches!(sc, "Arab" | "Aran") {
        48
    } else if matches!(
        sc,
        "Cyrl" | "Hebr" | "Grek" | "Syrc" | "Thaa" | "Tfng" | "Nkoo"
    ) {
        40
    } else {
        36
    }
}

/// Fórmula extensiva universal para cota de tamaño `.ekpack` (`D5-HRV2`, `D15-RC`):
/// `Cap_EV3(V, script, entropy_class, has_frame67) = min(1800 KiB, 64 KiB + ceil(V * rho_max) + Delta_RLZ)`.
/// Aplica `40 B/verso` para familias no indoeuropeas en escritura `Latn` (aglutinantes/tonales/polisintéticas),
/// conservando el piso estricto `36 B/verso` sobre `IndoEuropeanAlphabetic` en `Latn`.
pub fn extensive_max_ekpack_bytes_for_profile(
    verse_count: usize,
    iso15924_script: &str,
    entropy_class: &str,
    has_frame67: bool,
) -> usize {
    let sc = iso15924_script.trim();
    let ec = entropy_class.trim();
    let base_rho = utf8_band_bytes_per_verse_bound(sc);
    let rho_max = if (sc.eq_ignore_ascii_case("Latn") || sc.eq_ignore_ascii_case("Latin"))
        && matches!(
            ec,
            "AgglutinativeBantuTurkic"
                | "AlgonquianPolysynthetic"
                | "UtoAztecanPolysyntheticVso"
                | "TonalIsolating"
        ) {
        base_rho.max(40)
    } else {
        base_rho
    };
    let frame0_cap = 64 * 1024usize;
    let rlz_allowance = if has_frame67 { 128 * 1024usize } else { 0usize };
    frame0_cap
        .saturating_add(verse_count.saturating_mul(rho_max))
        .saturating_add(rlz_allowance)
        .min(MAX_ECO_ZST_PACK_BYTES)
}

/// Fórmula extensiva base por escritura ISO 15924 (`D5-HRV2`, `SLICE-EKO-HRV2-06`).
pub fn extensive_max_ekpack_bytes(
    verse_count: usize,
    iso15924_script: &str,
    has_frame67: bool,
) -> usize {
    extensive_max_ekpack_bytes_for_profile(
        verse_count,
        iso15924_script,
        "IndoEuropeanAlphabetic",
        has_frame67,
    )
}

/// Wrapper de compatibilidad sin *whitelist* de 18 códigos (`DEB-HRV2-03`): delega en `extensive_max_ekpack_bytes`.
pub fn typological_max_ekpack_bytes(lang_code: &str, has_frame67: bool, is_tier3: bool) -> usize {
    let approx_verses = if is_tier3 { 7_168 } else { CANONICAL_VERSES_COUNT };
    let script_hint = match lang_code {
        "he" | "grc" | "ar" => "Hebr",
        _ => "Latn",
    };
    extensive_max_ekpack_bytes(approx_verses, script_hint, has_frame67)
}

// ============================================================================
// Demostraciones Estáticas en Tiempo de Compilación (0.00 ns en runtime)
// ============================================================================
const _: () = assert!(AUDIO_BYTES_ALLOWED == 0);
const _: () = assert!(JPG_RASTER_BYTES_ALLOWED == 0);
const _: () = assert!(LIVING_LANGUAGES_ISO639_3 == 7164);
const _: () = assert!(CANONICAL_BOOKS_COUNT == 66);
const _: () = assert!(CANONICAL_OT_BOOKS_COUNT + CANONICAL_NT_BOOKS_COUNT == CANONICAL_BOOKS_COUNT);
const _: () = assert!(CANONICAL_CHAPTERS_COUNT == 1189);
const _: () = assert!(CANONICAL_VERSES_COUNT == 31102);
const _: () = assert!(MATRIX_COLUMNS_COUNT == 15);
const _: () = assert!(MATRIX_TIER0_DESCRIPTORS_COUNT == 15);
const _: () = assert!(CANONICAL_BLOCKS_COUNT == 80);
const _: () = assert!(ATOMIC_BIBLE_BATCHES_COUNT == 1245);
const _: () = assert!(CANONICAL_PERICOPES_COUNT == 2100);
const _: () = assert!(CULTURAL_GLOSSES_COUNT == 450);
const _: () = assert!(OT_QUOTES_IN_NT_COUNT == 350);
const _: () = assert!(VERSIFICATION_TRADITIONS_COUNT == 6);
const _: () = assert!(SOVEREIGN_SCRIPTS_ISO15924 == 31);
const _: () = assert!(SOVEREIGN_FONTS_COUNT == 34);
const _: () = assert!(QUOTIENT_SPACE_CLASSES_Q31 == 93);
const _: () =
    assert!(BILINGUAL_MATERNAL_WIDTH_PCT as usize + BILINGUAL_BRIDGE_WIDTH_PCT as usize == 100);
const _: () = assert!(MAX_SHEETS_PER_SIGNATURE == 8);
const _: () = assert!(MAX_PAGES_PER_SIGNATURE == MAX_SHEETS_PER_SIGNATURE * 4);
const _: () = assert!(MAX_ORTHOGRAPHY_LATENCY_MS == 50);
const _: () = assert!(ROSETTA_MAX_EXTRACTION_MS == 2000);
const _: () = assert!(MAX_INCREMENTAL_PATCH_MS == 80);
const _: () = assert!(MAX_EXPORT_TALLER_MS == 25);
const _: () = assert!(MAX_WAL_FOLD_MS == 100);
const _: () = assert!(MAX_MINI_PDF_ASSEMBLY_MS == 3);
const _: () = assert!(MAX_VERSE_RANDOM_ACCESS_US == 2);
const _: () = assert!(MAX_MASTER_BIBLE_PDF_BYTES == 4_500_000);
const _: () = assert!(MYTE_REBASE_HIGH_BIT == 0x80);
const _: () = assert!(MAX_CONTROL_PLANE_WEB_BYTES == 18_000_000);
const _: () = assert!(RAPTORQ_MAX_SOURCE_SYMBOLS_K <= 50);
const _: () = assert!(MAX_ASSETS_PER_GITHUB_RELEASE < 1000);
const _: () = assert!(REGIONAL_REPOS_COUNT * 3 == SUBREGIONAL_RELEASES_COUNT);
const _: () = assert!(TOTAL_CANONICAL_DECISIONS == 59);
const _: () = assert!(TOTAL_REQ_BIB_SECTIONS == 19);
const _: () = assert!(
    FELICES_PLATES_COUNT == 27 && FELICES_DICHAS_COUNT == 12 && LOW_VISION_MIN_FONT_PT_X10 >= 180
);

/// Proyección unidireccional de constantes hacia JavaScript (`web/bible_constants.js` — `Decisión 55C`).
pub fn render_js_constants() -> String {
    enforces_here!("REQ-BIB-001", "DEC-55C", "biblias.md:L1136");
    format!(
        "// Auto-generated by editorial_core::bible_constants (Decisión 55C — DO NOT EDIT MANUALLY)\n\
         export const BIBLE_CONSTANTS = Object.freeze({{\n\
         \x20 AUDIO_BYTES_ALLOWED: {AUDIO_BYTES_ALLOWED},\n\
         \x20 JPG_RASTER_BYTES_ALLOWED: {JPG_RASTER_BYTES_ALLOWED},\n\
         \x20 LIVING_LANGUAGES_ISO639_3: {LIVING_LANGUAGES_ISO639_3},\n\
         \x20 PHYLOGENETIC_SUBCLADES_COUNT: {PHYLOGENETIC_SUBCLADES_COUNT},\n\
         \x20 CANONICAL_BOOKS_COUNT: {CANONICAL_BOOKS_COUNT},\n\
         \x20 CANONICAL_CHAPTERS_COUNT: {CANONICAL_CHAPTERS_COUNT},\n\
         \x20 CANONICAL_VERSES_COUNT: {CANONICAL_VERSES_COUNT},\n\
         \x20 MATRIX_COLUMNS_COUNT: {MATRIX_COLUMNS_COUNT},\n\
         \x20 MATRIX_TIER0_DESCRIPTORS_COUNT: {MATRIX_TIER0_DESCRIPTORS_COUNT},\n\
         \x20 CANONICAL_BLOCKS_COUNT: {CANONICAL_BLOCKS_COUNT},\n\
         \x20 ATOMIC_BIBLE_BATCHES_COUNT: {ATOMIC_BIBLE_BATCHES_COUNT},\n\
         \x20 CANONICAL_PERICOPES_COUNT: {CANONICAL_PERICOPES_COUNT},\n\
         \x20 CULTURAL_GLOSSES_COUNT: {CULTURAL_GLOSSES_COUNT},\n\
         \x20 OT_QUOTES_IN_NT_COUNT: {OT_QUOTES_IN_NT_COUNT},\n\
         \x20 VERSIFICATION_TRADITIONS_COUNT: {VERSIFICATION_TRADITIONS_COUNT},\n\
         \x20 MAX_METROLOGICAL_ERROR_RATIO: {MAX_METROLOGICAL_ERROR_RATIO:.2},\n\
         \x20 LEXICAL_ANCHOR_MIN_ACCURACY: {LEXICAL_ANCHOR_MIN_ACCURACY:.3},\n\
         \x20 MAX_JACCARD_BRIDGE_CONTAMINATION: {MAX_JACCARD_BRIDGE_CONTAMINATION:.2},\n\
         \x20 MIN_AGENT_PATIENT_ROLE_SCORE: {MIN_AGENT_PATIENT_ROLE_SCORE:.2},\n\
         \x20 FAST_PATH_ROLE_COVERAGE_MIN: {FAST_PATH_ROLE_COVERAGE_MIN:.2},\n\
         \x20 PASS_THROUGH_DIACHRONIC_MIN_RATIO: {PASS_THROUGH_DIACHRONIC_MIN_RATIO:.2},\n\
         \x20 CONTINUUM_SHARED_TEMPLATE_MIN: {CONTINUUM_SHARED_TEMPLATE_MIN:.2},\n\
         \x20 SOVEREIGN_SCRIPTS_ISO15924: {SOVEREIGN_SCRIPTS_ISO15924},\n\
         \x20 SOVEREIGN_FONTS_COUNT: {SOVEREIGN_FONTS_COUNT},\n\
         \x20 QUOTIENT_SPACE_CLASSES_Q31: {QUOTIENT_SPACE_CLASSES_Q31},\n\
         \x20 MAX_ORTHOGRAPHY_LATENCY_MS: {MAX_ORTHOGRAPHY_LATENCY_MS},\n\
         \x20 ROSETTA_MAX_EXTRACTION_MS: {ROSETTA_MAX_EXTRACTION_MS},\n\
         \x20 MAX_INCREMENTAL_PATCH_MS: {MAX_INCREMENTAL_PATCH_MS},\n\
         \x20 MAX_EXPORT_TALLER_MS: {MAX_EXPORT_TALLER_MS},\n\
         \x20 MAX_WAL_FOLD_MS: {MAX_WAL_FOLD_MS},\n\
         \x20 MAX_MINI_PDF_ASSEMBLY_MS: {MAX_MINI_PDF_ASSEMBLY_MS},\n\
         \x20 MAX_VERSE_RANDOM_ACCESS_US: {MAX_VERSE_RANDOM_ACCESS_US},\n\
         \x20 MAX_MASTER_BIBLE_PDF_BYTES: {MAX_MASTER_BIBLE_PDF_BYTES},\n\
         \x20 MYTE_REBASE_HIGH_BIT: {MYTE_REBASE_HIGH_BIT},\n\
         \x20 MAX_CONTROL_PLANE_WEB_BYTES: {MAX_CONTROL_PLANE_WEB_BYTES},\n\
         \x20 LEGGE_CRITICAL_PRINT_SIZE_MIN_PT: {LEGGE_CRITICAL_PRINT_SIZE_MIN_PT:.1},\n\
         \x20 MAX_SHEETS_PER_SIGNATURE: {MAX_SHEETS_PER_SIGNATURE},\n\
         \x20 MAX_SIGNATURE_CREEP_MM: {MAX_SIGNATURE_CREEP_MM:.2},\n\
         \x20 THUMB_RULER_MM: {THUMB_RULER_MM:.1},\n\
         \x20 PINKY_RULER_MM: {PINKY_RULER_MM:.1},\n\
         \x20 BILINGUAL_MATERNAL_WIDTH_PCT: {BILINGUAL_MATERNAL_WIDTH_PCT},\n\
         \x20 BILINGUAL_BRIDGE_WIDTH_PCT: {BILINGUAL_BRIDGE_WIDTH_PCT},\n\
         \x20 REFUGIO_POCKET_SHEETS: {REFUGIO_POCKET_SHEETS},\n\
         \x20 MAX_PAGE_INDEX_JSON_BYTES: {MAX_PAGE_INDEX_JSON_BYTES},\n\
         \x20 TYPOLOGICAL_MAX_EKPACK_TIER3_BYTES: {TYPOLOGICAL_MAX_EKPACK_TIER3_BYTES},\n\
         \x20 TYPOLOGICAL_MAX_EKPACK_LATN_EN_ZH_STP_BYTES: {TYPOLOGICAL_MAX_EKPACK_LATN_EN_ZH_STP_BYTES},\n\
         \x20 TYPOLOGICAL_MAX_EKPACK_DEFAULT_BYTES: {TYPOLOGICAL_MAX_EKPACK_DEFAULT_BYTES},\n\
         \x20 TYPOLOGICAL_MAX_EKPACK_ES_RLZ_BYTES: {TYPOLOGICAL_MAX_EKPACK_ES_RLZ_BYTES},\n\
         \x20 TYPOLOGICAL_MAX_EKPACK_HE_GRC_BYTES: {TYPOLOGICAL_MAX_EKPACK_HE_GRC_BYTES},\n\
         \x20 MAX_ECO_ZST_PACK_BYTES: {MAX_ECO_ZST_PACK_BYTES},\n\
         \x20 MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES: {MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES},\n\
         \x20 RAPTORQ_MAX_SOURCE_SYMBOLS_K: {RAPTORQ_MAX_SOURCE_SYMBOLS_K},\n\
         \x20 OCC_NYQUIST_MIN_FPS: {OCC_NYQUIST_MIN_FPS:.1},\n\
         \x20 OCC_NYQUIST_MAX_FPS: {OCC_NYQUIST_MAX_FPS:.1},\n\
         \x20 SW_VIRTUAL_RANGE_STATUS: {SW_VIRTUAL_RANGE_STATUS},\n\
         \x20 REGIONAL_REPOS_COUNT: {REGIONAL_REPOS_COUNT},\n\
         \x20 SUBREGIONAL_RELEASES_COUNT: {SUBREGIONAL_RELEASES_COUNT},\n\
         \x20 FELICES_PLATES_COUNT: {FELICES_PLATES_COUNT},\n\
\x20 FELICES_DICHAS_COUNT: {FELICES_DICHAS_COUNT},\n\
\x20 LOW_VISION_MIN_FONT_PT_X10: {LOW_VISION_MIN_FONT_PT_X10},\n\
\x20 TOTAL_CANONICAL_DECISIONS: {TOTAL_CANONICAL_DECISIONS}\n\
         }});\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @ekovoz-spec[REQ-BIB-001 | Decisión 55C | biblias.md:L1-L46]
    #[test]
    fn test_mvp_scope_and_zero_audio_zero_jpg_invariants() {
        enforces_here!("REQ-BIB-001", "DEC-55C");
        assert_eq!(
            AUDIO_BYTES_ALLOWED, 0,
            "Cero absoluto de bytes de audio en obras/biblia"
        );
        assert_eq!(
            JPG_RASTER_BYTES_ALLOWED, 0,
            "Cero absoluto de bytes de JPG en obras/biblia"
        );
        assert_eq!(LIVING_LANGUAGES_ISO639_3, 7164);
        assert_eq!(CANONICAL_BOOKS_COUNT, 66);
        assert_eq!(CANONICAL_CHAPTERS_COUNT, 1189);
        assert_eq!(CANONICAL_VERSES_COUNT, 31102);
        assert_eq!(MATRIX_COLUMNS_COUNT, 15);
        assert_eq!(MATRIX_TIER0_DESCRIPTORS_COUNT, 15);
        assert_eq!(CANONICAL_BLOCKS_COUNT, 80);
        assert_eq!(SOVEREIGN_SCRIPTS_ISO15924, 31);
        assert_eq!(SOVEREIGN_FONTS_COUNT, 34);
        assert_eq!(extensive_max_ekpack_bytes(500, "Latn", false), 64 * 1024 + 500 * 36);
        assert_eq!(
            extensive_max_ekpack_bytes_for_profile(31_102, "Latn", "IndoEuropeanAlphabetic", false),
            64 * 1024 + 31_102 * 36
        );
        assert_eq!(
            extensive_max_ekpack_bytes_for_profile(31_102, "Latn", "AgglutinativeBantuTurkic", false),
            64 * 1024 + 31_102 * 40
        );
        assert_eq!(
            extensive_max_ekpack_bytes_for_profile(31_102, "Latn", "TonalIsolating", false),
            64 * 1024 + 31_102 * 40
        );
        assert_eq!(extensive_max_ekpack_bytes(31_102, "Mymr", false), 64 * 1024 + 31_102 * 56);
        assert!(extensive_max_ekpack_bytes(31_102, "Mymr", false) >= 1_615_349);
        assert_eq!(extensive_max_ekpack_bytes(31_102, "Mymr", true), MAX_ECO_ZST_PACK_BYTES);
        assert_eq!(typological_max_ekpack_bytes("arp", false, true), 64 * 1024 + 7_168 * 36);
        assert!(typological_max_ekpack_bytes("es", true, false) >= 1_175 * 1024);
        assert!(typological_max_ekpack_bytes("he", false, false) >= 1_220 * 1024);
        assert!(extensive_max_ekpack_bytes(15_882, "Arab", false) >= 815_161);
    }

    /// @ekovoz-spec[REQ-BIB-009 | Decisión 49C | biblias.md:L417-L488]
    #[test]
    fn test_physical_typography_and_imposition_bounds() {
        enforces_here!("REQ-BIB-009", "DEC-49C");
        let computed_creep = (MAX_SHEETS_PER_SIGNATURE - 1) as f64 * SHINGLING_OFFSET_PER_SHEET_MM;
        assert!((computed_creep - MAX_SIGNATURE_CREEP_MM).abs() < 1e-9);
        const _: () = {
            assert!(LEGGE_CRITICAL_PRINT_SIZE_MIN_PT >= 7.2);
            assert!(MIN_EIPEN_READABILITY_L >= 80.0 && MAX_EIPEN_READABILITY_L <= 88.0);
            assert!(MAX_MEAN_DEPENDENCY_DISTANCE <= 2.6);
            assert!(MAX_INTERGENERATIONAL_AOA_YEARS <= 11.0);
        };
    }

    /// @ekovoz-spec[REQ-BIB-019 | Decisión 55C | biblias.md:L1136]
    #[test]
    fn test_unidirectional_js_constants_projection() {
        enforces_here!("REQ-BIB-019", "DEC-55C");
        let js = render_js_constants();
        assert!(js.contains("AUDIO_BYTES_ALLOWED: 0"));
        assert!(js.contains("JPG_RASTER_BYTES_ALLOWED: 0"));
        assert!(js.contains("LIVING_LANGUAGES_ISO639_3: 7164"));
        assert!(js.contains("SOVEREIGN_SCRIPTS_ISO15924: 31"));
        assert!(js.contains("SOVEREIGN_FONTS_COUNT: 34"));
        assert!(js.contains("MATRIX_TIER0_DESCRIPTORS_COUNT: 15"));
        assert!(js.contains("MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES: 1048576"));
        assert!(js.contains("TOTAL_CANONICAL_DECISIONS: 59"));
    }
}
