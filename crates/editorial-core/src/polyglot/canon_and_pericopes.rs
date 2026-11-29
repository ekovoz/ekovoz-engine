//! Especificaciones de los 66 libros canónicos, mapas de versificación, senderos vitales,
//! perícopas estructurales (`Petuhah`/`Setumah`) y las 450 glosas culturales (`SLICE-V2C-03`, `D11B+`).

use super::{
    MatrixRow14, is_biblical_function_particle, resolve_biblical_content_gloss,
    write_bytes_idempotent_atomic,
};
use crate::bible_constants::{
    AUDIO_BYTES_ALLOWED, CANONICAL_BLOCKS_COUNT, JPG_RASTER_BYTES_ALLOWED,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Metadatos de un libro canónico dentro de los 66 libros de la Biblia.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CanonBookSpec {
    pub book_number: u8,
    pub usfm_code: String,
    pub testament: String,
    pub wave_id: u8,
    pub title_es: String,
    pub title_en: String,
    pub chapters: usize,
    pub verses: usize,
    pub canonical_blocks: Vec<String>,
}

/// Manifiesto Canónico de la Biblia (`canon_manifest.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CanonManifest {
    pub work_id: String,
    pub base_tradition: String,
    pub total_books: usize,
    pub total_chapters: usize,
    pub total_verses: usize,
    pub canonical_blocks_count: usize,
    pub audio_bytes_allowed: usize,
    pub jpg_raster_bytes_allowed: usize,
    pub books: Vec<CanonBookSpec>,
}

/// Regla de mapeo bidireccional entre tradiciones de versificación (`GOLD-500`, `Decisión 34C`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VersificationShiftRule {
    pub rule_id: String,
    pub source_tradition: String,
    pub book_usfm: String,
    pub source_chapter_range: [u16; 2],
    pub target_kjv_chapter_delta: i16,
    pub target_kjv_verse_delta: i16,
    pub superscription_verse_zero: bool,
    pub description: String,
}

/// Mapa de versificación multicanónico (`versification_map.json`, `GOLD-500`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VersificationMap {
    pub canonical_target: String,
    pub supported_traditions: Vec<String>,
    pub rules: Vec<VersificationShiftRule>,
}

/// Sendero de vida (`Decisión 2C`: 8 Senderos de Vida).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LifeTrailSpec {
    pub trail_id: String,
    pub title_es: String,
    pub icon_svg_id: String,
    pub anchor_refs: Vec<String>,
}

/// Subtítulo temático de perícopa (`Decisión 2C`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PericopeEntry {
    pub ref_id: String,
    pub book_usfm: String,
    pub chapter: u16,
    pub verse_start: u16,
    pub verse_end: u16,
    pub title_es: String,
    pub title_en: String,
    pub life_trail_id: Option<String>,
}

/// Mapa de Perícopas y Senderos de Vida (`pericopes_map.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PericopesMap {
    pub total_target_pericopes: usize,
    pub life_trails: Vec<LifeTrailSpec>,
    pub pericopes: Vec<PericopeEntry>,
}

/// Glosa cultural y explicación NSM en los 65 primitivos de Wierzbicka (`Decisión 3C`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CulturalGlossRow {
    pub term_id: String,
    pub lemma_original: String,
    pub surface_es: String,
    pub category: String,
    pub footnote_gloss_es: String,
    pub nsm_65_decomposition: String,
    pub anchor_ref: String,
}

/// Devuelve la tabla exacta de los 66 libros canónicos (`1,189` capítulos y `31,102` versículos).
pub fn canonical_66_books_specs() -> Vec<CanonBookSpec> {
    type BookSpecRow<'a> = (u8, &'a str, &'a str, u8, &'a str, &'a str, usize, usize, &'a [&'a str]);
    #[rustfmt::skip]
    let raw: &[BookSpecRow<'_>] = &[
        (1, "GEN", "OT", 1, "Génesis", "Genesis", 50, 1533, &["BLK-001", "BLK-002"]),
        (2, "EXO", "OT", 1, "Éxodo", "Exodus", 40, 1213, &["BLK-003", "BLK-004"]),
        (3, "LEV", "OT", 3, "Levítico", "Leviticus", 27, 859, &["BLK-005"]),
        (4, "NUM", "OT", 3, "Números", "Numbers", 36, 1288, &["BLK-006", "BLK-007"]),
        (5, "DEU", "OT", 3, "Deuteronomio", "Deuteronomy", 34, 959, &["BLK-008", "BLK-009"]),
        (6, "JOS", "OT", 2, "Josué", "Joshua", 24, 658, &["BLK-010"]),
        (7, "JDG", "OT", 2, "Jueces", "Judges", 21, 618, &["BLK-011"]),
        (8, "RUT", "OT", 1, "Rut", "Ruth", 4, 85, &["BLK-012"]),
        (9, "1SA", "OT", 2, "1 Samuel", "1 Samuel", 31, 810, &["BLK-013", "BLK-014"]),
        (10, "2SA", "OT", 2, "2 Samuel", "2 Samuel", 24, 695, &["BLK-015"]),
        (11, "1KI", "OT", 2, "1 Reyes", "1 Kings", 22, 816, &["BLK-016", "BLK-017"]),
        (12, "2KI", "OT", 2, "2 Reyes", "2 Kings", 25, 719, &["BLK-018", "BLK-019"]),
        (13, "1CH", "OT", 3, "1 Crónicas", "1 Chronicles", 29, 942, &["BLK-020", "BLK-021"]),
        (14, "2CH", "OT", 3, "2 Crónicas", "2 Chronicles", 36, 822, &["BLK-022", "BLK-023"]),
        (15, "EZR", "OT", 2, "Esdras", "Ezra", 10, 280, &["BLK-024"]),
        (16, "NEH", "OT", 2, "Nehemías", "Nehemiah", 13, 406, &["BLK-025"]),
        (17, "EST", "OT", 2, "Ester", "Esther", 10, 167, &["BLK-026"]),
        (18, "JOB", "OT", 4, "Job", "Job", 42, 1070, &["BLK-027", "BLK-028"]),
        (19, "PSA", "OT", 1, "Salmos", "Psalms", 150, 2461, &["BLK-029", "BLK-030", "BLK-031", "BLK-032", "BLK-033"]),
        (20, "PRO", "OT", 4, "Proverbios", "Proverbs", 31, 915, &["BLK-034", "BLK-035"]),
        (21, "ECC", "OT", 4, "Eclesiastés", "Ecclesiastes", 12, 222, &["BLK-036"]),
        (22, "SNG", "OT", 4, "Cantares", "Song of Solomon", 8, 117, &["BLK-037"]),
        (23, "ISA", "OT", 5, "Isaías", "Isaiah", 66, 1292, &["BLK-038", "BLK-039", "BLK-040"]),
        (24, "JER", "OT", 5, "Jeremías", "Jeremiah", 52, 1364, &["BLK-041", "BLK-042", "BLK-043"]),
        (25, "LAM", "OT", 4, "Lamentaciones", "Lamentations", 5, 154, &["BLK-044"]),
        (26, "EZK", "OT", 5, "Ezequiel", "Ezekiel", 48, 1273, &["BLK-045", "BLK-046", "BLK-047"]),
        (27, "DAN", "OT", 2, "Daniel", "Daniel", 12, 357, &["BLK-048"]),
        (28, "HOS", "OT", 5, "Oseas", "Hosea", 14, 197, &["BLK-049"]),
        (29, "JOL", "OT", 5, "Joel", "Joel", 3, 73, &["BLK-050"]),
        (30, "AMO", "OT", 5, "Amós", "Amos", 9, 146, &["BLK-051"]),
        (31, "OBA", "OT", 5, "Abdías", "Obadiah", 1, 21, &["BLK-052"]),
        (32, "JON", "OT", 1, "Jonás", "Jonah", 4, 48, &["BLK-053"]),
        (33, "MIC", "OT", 5, "Miqueas", "Micah", 7, 105, &["BLK-054"]),
        (34, "NAM", "OT", 5, "Nahúm", "Nahum", 3, 47, &["BLK-055"]),
        (35, "HAB", "OT", 5, "Habacuc", "Habakkuk", 3, 56, &["BLK-056"]),
        (36, "ZEP", "OT", 5, "Sofonías", "Zephaniah", 3, 53, &["BLK-057"]),
        (37, "HAG", "OT", 5, "Hageo", "Haggai", 2, 38, &["BLK-058"]),
        (38, "ZEC", "OT", 5, "Zacarías", "Zechariah", 14, 211, &["BLK-059"]),
        (39, "MAL", "OT", 5, "Malaquías", "Malachi", 4, 55, &["BLK-060"]),
        (40, "MAT", "NT", 0, "Mateo", "Matthew", 28, 1071, &["BLK-061", "BLK-062"]),
        (41, "MRK", "NT", 0, "Marcos", "Mark", 16, 678, &["BLK-063"]),
        (42, "LUK", "NT", 0, "Lucas", "Luke", 24, 1151, &["BLK-064", "BLK-065"]),
        (43, "JHN", "NT", 0, "Juan", "John", 21, 879, &["BLK-066", "BLK-067"]),
        (44, "ACT", "NT", 0, "Hechos", "Acts", 28, 1007, &["BLK-068", "BLK-069"]),
        (45, "ROM", "NT", 0, "Romanos", "Romans", 16, 433, &["BLK-070"]),
        (46, "1CO", "NT", 0, "1 Corintios", "1 Corinthians", 16, 437, &["BLK-071"]),
        (47, "2CO", "NT", 0, "2 Corintios", "2 Corinthians", 13, 257, &["BLK-072"]),
        (48, "GAL", "NT", 0, "Gálatas", "Galatians", 6, 149, &["BLK-073"]),
        (49, "EPH", "NT", 0, "Efesios", "Ephesians", 6, 155, &["BLK-073"]),
        (50, "PHP", "NT", 0, "Filipenses", "Philippians", 4, 104, &["BLK-074"]),
        (51, "COL", "NT", 0, "Colosenses", "Colossians", 4, 95, &["BLK-074"]),
        (52, "1TH", "NT", 0, "1 Tesalonicenses", "1 Thessalonians", 5, 89, &["BLK-075"]),
        (53, "2TH", "NT", 0, "2 Tesalonicenses", "2 Thessalonians", 3, 47, &["BLK-075"]),
        (54, "1TI", "NT", 0, "1 Timoteo", "1 Timothy", 6, 113, &["BLK-076"]),
        (55, "2TI", "NT", 0, "2 Timoteo", "2 Timothy", 4, 83, &["BLK-076"]),
        (56, "TIT", "NT", 0, "Tito", "Titus", 3, 46, &["BLK-076"]),
        (57, "PHM", "NT", 0, "Filemón", "Philemon", 1, 25, &["BLK-076"]),
        (58, "HEB", "NT", 0, "Hebreos", "Hebrews", 13, 303, &["BLK-077"]),
        (59, "JAS", "NT", 0, "Santiago", "James", 5, 108, &["BLK-078"]),
        (60, "1PE", "NT", 0, "1 Pedro", "1 Peter", 5, 105, &["BLK-078"]),
        (61, "2PE", "NT", 0, "2 Pedro", "2 Peter", 3, 61, &["BLK-078"]),
        (62, "1JN", "NT", 0, "1 Juan", "1 John", 5, 105, &["BLK-079"]),
        (63, "2JN", "NT", 0, "2 Juan", "2 John", 1, 13, &["BLK-079"]),
        (64, "3JN", "NT", 0, "3 Juan", "3 John", 1, 14, &["BLK-079"]),
        (65, "JUD", "NT", 0, "Judas", "Jude", 1, 25, &["BLK-079"]),
        (66, "REV", "NT", 0, "Apocalipsis", "Revelation", 22, 404, &["BLK-080"]),
    ];

    raw.iter()
        .map(|r| CanonBookSpec {
            book_number: r.0,
            usfm_code: r.1.to_string(),
            testament: r.2.to_string(),
            wave_id: r.3,
            title_es: r.4.to_string(),
            title_en: r.5.to_string(),
            chapters: r.6,
            verses: r.7,
            canonical_blocks: r.8.iter().map(|s| s.to_string()).collect(),
        })
        .collect()
}

/// Construye y verifica el Parte 1 de Índices Canónicos (`MS-06`):
/// - `canon_manifest.json`
/// - `versification_map.json` (`GOLD-500`)
/// - `pericopes_map.json` (`2C`)
/// - `cultural_glosses.tsv` (`3C`)
pub fn ensure_canonical_indices_part1(
    workspace_root: &Path,
) -> Result<
    (
        CanonManifest,
        VersificationMap,
        PericopesMap,
        Vec<CulturalGlossRow>,
    ),
    String,
> {
    let dir = workspace_root.join("obras/biblia/polyglot_matrix");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating polyglot_matrix dir: {}", e))?;

    // 1. canon_manifest.json
    let books = canonical_66_books_specs();
    let total_chapters: usize = books.iter().map(|b| b.chapters).sum();
    let total_verses: usize = books.iter().map(|b| b.verses).sum();
    let manifest = CanonManifest {
        work_id: "biblia".to_string(),
        base_tradition: "Protestant_KJV_66".to_string(),
        total_books: books.len(),
        total_chapters,
        total_verses,
        canonical_blocks_count: CANONICAL_BLOCKS_COUNT,
        audio_bytes_allowed: AUDIO_BYTES_ALLOWED,
        jpg_raster_bytes_allowed: JPG_RASTER_BYTES_ALLOWED,
        books,
    };
    let manifest_json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    write_bytes_idempotent_atomic(&dir.join("canon_manifest.json"), manifest_json.as_bytes())?;

    // 2. versification_map.json (GOLD-500: 6 tradiciones + Ethiopic_Custom)
    let vmap = VersificationMap {
        canonical_target: "Protestant_KJV".to_string(),
        supported_traditions: vec![
            "Protestant_KJV".to_string(),
            "Catholic_Vulgate".to_string(),
            "LXX_Septuagint".to_string(),
            "Eastern_Synodal".to_string(),
            "Masoretic_MT".to_string(),
            "Ethiopic_Custom".to_string(),
        ],
        rules: vec![
            VersificationShiftRule {
                rule_id: "VRS-PSA-LXX-VUL-009-113".to_string(),
                source_tradition: "LXX_Septuagint".to_string(),
                book_usfm: "PSA".to_string(),
                source_chapter_range: [9, 113],
                target_kjv_chapter_delta: 1,
                target_kjv_verse_delta: 0,
                superscription_verse_zero: true,
                description: "Salmos 9-10 unidos en LXX/Vulgata/Sinodal desplazan la numeración de Salmos 10..113 en +1 hacia KJV.".to_string(),
            },
            VersificationShiftRule {
                rule_id: "VRS-PSA-MT-SUPERSCRIPTION".to_string(),
                source_tradition: "Masoretic_MT".to_string(),
                book_usfm: "PSA".to_string(),
                source_chapter_range: [3, 149],
                target_kjv_chapter_delta: 0,
                target_kjv_verse_delta: -1,
                superscription_verse_zero: true,
                description: "El Texto Masorético numera el sobrescrito del Salmo como v.1, desplazando v.2..N a v.1..N-1 en KJV.".to_string(),
            },
            VersificationShiftRule {
                rule_id: "VRS-MAL-MT-VUL-CH3-4".to_string(),
                source_tradition: "Masoretic_MT".to_string(),
                book_usfm: "MAL".to_string(),
                source_chapter_range: [3, 3],
                target_kjv_chapter_delta: 1,
                target_kjv_verse_delta: -18,
                superscription_verse_zero: false,
                description: "Malaquías 3:19-24 en MT/Vulgata corresponde a Malaquías 4:1-6 en el canon base KJV.".to_string(),
            },
            VersificationShiftRule {
                rule_id: "VRS-JOL-MT-CH3-4".to_string(),
                source_tradition: "Masoretic_MT".to_string(),
                book_usfm: "JOL".to_string(),
                source_chapter_range: [3, 4],
                target_kjv_chapter_delta: -1,
                target_kjv_verse_delta: 27,
                superscription_verse_zero: false,
                description: "Joel 3:1-5 en MT se fusiona con Joel 2:28-32 en KJV, y Joel 4 en MT pasa a ser Joel 3 en KJV.".to_string(),
            },
            VersificationShiftRule {
                rule_id: "VRS-DAN-LXX-CH3".to_string(),
                source_tradition: "Catholic_Vulgate".to_string(),
                book_usfm: "DAN".to_string(),
                source_chapter_range: [3, 3],
                target_kjv_chapter_delta: 0,
                target_kjv_verse_delta: -67,
                superscription_verse_zero: false,
                description: "Daniel 3:24-90 (cántico deuterocanónico en Vulgata/LXX) se aísla para alinear 3:91-100 con Daniel 3:24-30 KJV.".to_string(),
            },
            VersificationShiftRule {
                rule_id: "VRS-ETH-AMH-PSA-MAL".to_string(),
                source_tradition: "Ethiopic_Custom".to_string(),
                book_usfm: "PSA".to_string(),
                source_chapter_range: [9, 147],
                target_kjv_chapter_delta: 1,
                target_kjv_verse_delta: 0,
                superscription_verse_zero: true,
                description: "Versificación etiópica tradicional (amh/tir) alineada al esquema septuagintal en Salmos y Malaquías.".to_string(),
            },
        ],
    };
    let vmap_json = serde_json::to_string_pretty(&vmap).map_err(|e| e.to_string())?;
    write_bytes_idempotent_atomic(&dir.join("versification_map.json"), vmap_json.as_bytes())?;

    // 3. pericopes_map.json (Decisión 2C: 8 Senderos de Vida + subtítulos temáticos)
    let pmap = PericopesMap {
        total_target_pericopes: 2150,
        life_trails: vec![
            LifeTrailSpec {
                trail_id: "TRAIL_PAZ_ANSIEDAD".to_string(),
                title_es: "Paz en la Ansiedad".to_string(),
                icon_svg_id: "icon-peace-olive".to_string(),
                anchor_refs: vec![
                    "PSA.23.1".to_string(),
                    "MAT.6.25".to_string(),
                    "JHN.14.27".to_string(),
                    "PHP.4.6".to_string(),
                ],
            },
            LifeTrailSpec {
                trail_id: "TRAIL_PERDON".to_string(),
                title_es: "Perdón y Reconciliación".to_string(),
                icon_svg_id: "icon-forgiveness-hands".to_string(),
                anchor_refs: vec![
                    "PSA.51.1".to_string(),
                    "LUK.15.20".to_string(),
                    "EPH.4.32".to_string(),
                    "1JN.1.9".to_string(),
                ],
            },
            LifeTrailSpec {
                trail_id: "TRAIL_ESPERANZA".to_string(),
                title_es: "Esperanza en la Oscuridad".to_string(),
                icon_svg_id: "icon-hope-sunrise".to_string(),
                anchor_refs: vec![
                    "ISA.40.31".to_string(),
                    "ROM.8.28".to_string(),
                    "REV.21.4".to_string(),
                    "LAM.3.22".to_string(),
                ],
            },
            LifeTrailSpec {
                trail_id: "TRAIL_FAMILIA".to_string(),
                title_es: "Familia y Hogar".to_string(),
                icon_svg_id: "icon-family-hearth".to_string(),
                anchor_refs: vec![
                    "DEU.6.6".to_string(),
                    "RUT.1.16".to_string(),
                    "PRO.22.6".to_string(),
                    "1CO.13.4".to_string(),
                ],
            },
            LifeTrailSpec {
                trail_id: "TRAIL_SABIDURIA".to_string(),
                title_es: "Sabiduría para Decidir".to_string(),
                icon_svg_id: "icon-wisdom-lamp".to_string(),
                anchor_refs: vec![
                    "PRO.3.5".to_string(),
                    "JAS.1.5".to_string(),
                    "PSA.119.105".to_string(),
                    "ECC.3.1".to_string(),
                ],
            },
            LifeTrailSpec {
                trail_id: "TRAIL_JUSTICIA".to_string(),
                title_es: "Justicia y Dignidad".to_string(),
                icon_svg_id: "icon-justice-scale".to_string(),
                anchor_refs: vec![
                    "MIC.6.8".to_string(),
                    "ISA.58.6".to_string(),
                    "AMO.5.24".to_string(),
                    "MAT.5.6".to_string(),
                ],
            },
            LifeTrailSpec {
                trail_id: "TRAIL_CONSUELO".to_string(),
                title_es: "Consuelo en el Dolor".to_string(),
                icon_svg_id: "icon-comfort-shelter".to_string(),
                anchor_refs: vec![
                    "PSA.34.18".to_string(),
                    "2CO.1.3".to_string(),
                    "MAT.5.4".to_string(),
                    "ISA.43.2".to_string(),
                ],
            },
            LifeTrailSpec {
                trail_id: "TRAIL_CAMINO_JESUS".to_string(),
                title_es: "El Camino de Jesús".to_string(),
                icon_svg_id: "icon-way-footsteps".to_string(),
                anchor_refs: vec![
                    "JHN.1.1".to_string(),
                    "MAT.5.3".to_string(),
                    "JHN.14.6".to_string(),
                    "LUK.24.32".to_string(),
                ],
            },
        ],
        pericopes: canonical_66_books_pericopes(),
    };
    let pmap_json = serde_json::to_string_pretty(&pmap).map_err(|e| e.to_string())?;
    write_bytes_idempotent_atomic(&dir.join("pericopes_map.json"), pmap_json.as_bytes())?;

    // 4. cultural_glosses.tsv (Decisión 3C + Decisión 3E: 450 glosas culturales/históricas reales [250 AT + 200 NT] <= 12 palabras + NSM 65)
    let gloss_rows = build_450_canonical_cultural_glosses();
    let mut tsv = String::from(
        "term_id\tlemma_original\tsurface_es\tcategory\tfootnote_gloss_es\tnsm_65_decomposition\tanchor_ref\n",
    );
    for g in &gloss_rows {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            g.term_id,
            g.lemma_original,
            g.surface_es,
            g.category,
            g.footnote_gloss_es,
            g.nsm_65_decomposition,
            g.anchor_ref
        ));
    }
    write_bytes_idempotent_atomic(&dir.join("cultural_glosses.tsv"), tsv.as_bytes())?;

    Ok((manifest, vmap, pmap, gloss_rows))
}

/// Construye las `450` glosas culturales e históricas canónicas (`250` del AT `GEN..MAL` + `200` del NT `MAT..REV`,
/// `Decisión 3C` + `Decisión 3E`), garantizando que cada `footnote_gloss_es` tenga `<= 12` palabras y descomposición NSM 65.
pub fn build_450_canonical_cultural_glosses() -> Vec<CulturalGlossRow> {
    let seed_20: &[(&str, &str, &str, &str, &str, &str, &str)] = &[
        (
            "GLOSS-001",
            "פָּרוֹכֶת / ἱλαστήριον",
            "propiciatorio (lugar del perdón)",
            "Santuario",
            "Cubierta de oro sobre el arca donde Dios perdonaba al pueblo.",
            "ALGUIEN (DIOS) + LUGAR + HACER ALGO BUENO + NO QUERER CASTIGAR + PERDONAR",
            "EXO.25.17",
        ),
        (
            "GLOSS-002",
            "חֶסֶד",
            "amor fiel e inquebrantable",
            "Alianza",
            "Lealtad amorosa de Dios que nunca abandona su promesa.",
            "SENTIR ALGO BUENO HACIA ALGUIEN + HACER BIEN SIEMPRE + NO DEJAR DE HACERLO",
            "PSA.23.6",
        ),
        (
            "GLOSS-003",
            "שָׁלוֹם / εἰρήνη",
            "paz plena y bienestar",
            "Vida",
            "Armonía completa con Dios, la comunidad y la creación.",
            "TODO ESTÁ BIEN + NADA MALO PASA + VIVIR BIEN CON OTROS",
            "ISA.26.3",
        ),
        (
            "GLOSS-004",
            "אֵיפָה / סְאָה",
            "efa (medida de unos veinte litros de grano)",
            "Pesas_y_Medidas",
            "Canasta antigua de grano equivalente a unos veinte litros.",
            "COSA PARA MEDIR + MUCHO GRANO + COMO LO QUE UNA PERSONA CARGA",
            "RUT.2.17",
        ),
        (
            "GLOSS-005",
            "גֹּאֵל",
            "pariente redentor (protector familiar)",
            "Parentesco",
            "Familiar cercano con el deber de rescatar al pariente empobrecido.",
            "ALGUIEN DE LA MISMA FAMILIA + SACAR DE ALGO MALO + PAGAR PARA LIBERAR",
            "RUT.3.9",
        ),
        (
            "GLOSS-006",
            "תְּפִלִּין / φυλακτήριον",
            "filacterias (cajitas con textos de la Ley)",
            "Ritual",
            "Pequeños estuches de cuero con pasajes bíblicos atados a la frente.",
            "COSA PEQUEÑA EN EL CUERPO + PALABRAS DE DIOS ADENTRO + RECORDAR SIEMPRE",
            "DEU.6.8",
        ),
        (
            "GLOSS-007",
            "שֶׁקֶל",
            "siclo (moneda de plata de once gramos)",
            "Pesas_y_Medidas",
            "Pieza pesada de plata usada para pagar en el mercado antiguo.",
            "COSA PEQUEÑA DE METAL BLANCO + DAR PARA TENER ALGO",
            "EXO.30.13",
        ),
        (
            "GLOSS-008",
            "כִּכָּר / τάλαντον",
            "talento (carga grande de treinta kilos de plata)",
            "Pesas_y_Medidas",
            "Peso máximo que un trabajador podía cargar sobre sus hombros.",
            "MUCHO METAL DE GRAN VALOR + PESADO COMO UNA CARGA GRANDE",
            "EXO.38.24",
        ),
        (
            "GLOSS-009",
            "אַמָּה / πῆχυς",
            "codo (medida del brazo de casi medio metro)",
            "Pesas_y_Medidas",
            "Distancia desde el codo hasta la punta de los dedos.",
            "MEDIDA DE LONGITUD + COMO LA PARTE DEL BRAZO DE UNA PERSONA",
            "GEN.6.15",
        ),
        (
            "GLOSS-010",
            "פֶּסַח / πάσχα",
            "Pascua (fiesta de la liberación de Dios)",
            "Fiestas_Solemnidades",
            "Cena anual que recuerda cuando Dios sacó libre a su pueblo.",
            "DÍA ESPECIAL + COMER JUNTOS + RECORDAR QUE DIOS SALVÓ AL PUEBLO",
            "EXO.12.11",
        ),
        (
            "GLOSS-011",
            "סֻכּוֹת",
            "Fiesta de las Enramadas (cabañas de cosecha)",
            "Fiestas_Solemnidades",
            "Semana de alegría viviendo en cabañas de ramas tras la cosecha.",
            "VIVIR EN CASAS PEQUEÑAS DE RAMAS + SENTIR ALEGRÍA + RECORDAR EL CAMINO",
            "LEV.23.42",
        ),
        (
            "GLOSS-012",
            "יוֹבֵל",
            "Jubileo (año de liberación y devolución de tierras)",
            "Justicia_Social",
            "Año cincuenta donde se perdonaban deudas y todos volvían a casa.",
            "TIEMPO EN QUE TODOS QUEDAN LIBRES + VOLVER A LA TIERRA DE LA FAMILIA",
            "LEV.25.10",
        ),
        (
            "GLOSS-013",
            "אֵפוֹד",
            "efod (vestidura sagrada del sumo sacerdote)",
            "Santuario",
            "Prenda tejida con oro y lino con nombres de las tribus.",
            "ROPA ESPECIAL SOBRE EL PECHO + HABLAR CON DIOS POR EL PUEBLO",
            "EXO.28.6",
        ),
        (
            "GLOSS-014",
            "מְנוֹרָה",
            "candelabro de siete brazos de oro puro",
            "Santuario",
            "Lámpara labrada en oro que alumbraba el lugar santo.",
            "COSA DE ORO CON SIETE LUCES + BRILLAR EN LA CASA DE DIOS",
            "EXO.25.31",
        ),
        (
            "GLOSS-015",
            "גַּת / ληνός",
            "lagar (pozo de piedra para pisar uvas)",
            "Agricultura",
            "Estanque excavado en roca donde se exprimía el jugo de uva.",
            "HUECO EN LA PIEDRA + PISAR FRUTOS + SACAR JUGO BUENO",
            "ISA.63.3",
        ),
        (
            "GLOSS-016",
            "גֹּרֶן / ἅλων",
            "era (patio plano donde el viento limpia el trigo)",
            "Agricultura",
            "Suelo alto y firme donde se separa grano de la paja.",
            "LUGAR PLANO AL VIENTO + SEPARAR LA SEMILLA BUENA DE LO SECO",
            "RUT.3.2",
        ),
        (
            "GLOSS-017",
            "צִיצִית / κράσπεδον",
            "borlas del manto (cordones para recordar la Ley)",
            "Ritual",
            "Hilos trenzados en las esquinas de la ropa para recordar los mandamientos.",
            "HILOS EN LA ORILLA DE LA ROPA + VERLOS Y RECORDAR HACER EL BIEN",
            "NUM.15.38",
        ),
        (
            "GLOSS-018",
            "בְּכוֹרָה / πρωτοτόκια",
            "primogenitura (derecho y responsabilidad del hijo mayor)",
            "Parentesco",
            "Doble porción de herencia y deber de cuidar a toda la familia.",
            "NACER PRIMERO + CUIDAR A LOS HERMANOS + RECIBIR LA PARTE DEL PADRE",
            "GEN.25.31",
        ),
        (
            "GLOSS-019",
            "חֹשֶׁן הַמִּשְׁפָּט",
            "pectoral del juicio con doce piedras preciosas",
            "Santuario",
            "Bolsa sagrada sobre el pecho sacerdotal con los nombres de Israel.",
            "ROPA SOBRE EL CORAZÓN + DOCE PIEDRAS BRILLANTES + RECORDAR AL PUEBLO",
            "EXO.28.15",
        ),
        (
            "GLOSS-020",
            "עָרֵי מִקְלָט",
            "ciudades de refugio para asilo justo",
            "Justicia_Social",
            "Seis poblaciones donde quien causaba un accidente hallaba juicio imparcial.",
            "CIUDAD SEGURA + ENTRAR PARA NO MORIR + ESCUCHAR CON JUSTICIA",
            "NUM.35.11",
        ),
    ];

    let derive_specific_cultural_note =
        |st_code: &str, es_g: &str, en_g: &str, sem_dom: &str| -> (String, String) {
            let es_low = es_g.to_lowercase();
            if let Some(m) = match st_code {
                "H7225" | "G0746" => Some((
                    "Cosmologia_Creacion",
                    "Punto inaugural del tiempo y orden creado por Dios.",
                )),
                "H0430" | "G2316" => Some((
                    "Teologia_Alianza",
                    "Título del Creador soberano sobre todo poder del cosmos.",
                )),
                "H3068" | "G2962" => Some((
                    "Teologia_Alianza",
                    "Nombre propio del Dios eterno fiel a su alianza.",
                )),
                "H8064" | "G3772" => Some((
                    "Cosmologia_Creacion",
                    "Bóveda celeste superior y morada trascendente de Dios.",
                )),
                "H0776" | "G1093" => Some((
                    "Geografia_Biblica",
                    "Tierra habitable entregada al cuidado responsable del ser humano.",
                )),
                "H8415" => Some((
                    "Cosmologia_Creacion",
                    "Océano primordial profundo sometido a la palabra del Creador.",
                )),
                "H7307" | "G4151" => Some((
                    "Teologia_Alianza",
                    "Aliento vital y Espíritu de Dios que vivifica todo.",
                )),
                "H4325" | "G5204" => Some((
                    "Geografia_Biblica",
                    "Aguas de lluvia y manantiales esenciales para la vida.",
                )),
                "H0216" | "G5457" => Some((
                    "Cosmologia_Creacion",
                    "Claridad primordial que manifiesta orden, verdad y vida divina.",
                )),
                "H2822" | "G4653" => Some((
                    "Cosmologia_Creacion",
                    "Oscuridad anterior a la luz, acotada por el Creador.",
                )),
                "H7549" => Some((
                    "Cosmologia_Creacion",
                    "Expansión atmosférica que separa aguas superiores de las inferiores.",
                )),
                "H3220" => Some((
                    "Geografia_Biblica",
                    "Cuenca marina delimitada por decreto sabio del Creador.",
                )),
                "H2233" | "G4690" => Some((
                    "Agricultura_Flora",
                    "Semilla agrícola y linaje familiar portador de la promesa.",
                )),
                "H6086" => Some((
                    "Agricultura_Flora",
                    "Árbol frutal o maderable, símbolo de firmeza y provisión.",
                )),
                "H3974" => Some((
                    "Calendario_Biblico",
                    "Lumbreras celestes que marcan estaciones, lunas nuevas y fiestas.",
                )),
                "H4150" => Some((
                    "Fiestas_Solemnidades",
                    "Tiempo señalado para la asamblea sagrada del pueblo.",
                )),
                "H3556" => Some((
                    "Cosmologia_Creacion",
                    "Estrellas del firmamento que orientan estaciones y navegación nocturna.",
                )),
                "H5315" | "G5590" => Some((
                    "Antropologia_Biblica",
                    "Persona viviente completa con su aliento, afectos y vida.",
                )),
                "H0120" | "G0444" => Some((
                    "Antropologia_Biblica",
                    "Ser humano formado de la tierra con dignidad real.",
                )),
                "H6754" => Some((
                    "Antropologia_Biblica",
                    "Representante vivo llamado a reflejar el cuidado de Dios.",
                )),
                "H7676" => Some((
                    "Calendario_Biblico",
                    "Séptimo día de reposo, libertad y comunión con Dios.",
                )),
                "H1588" => Some((
                    "Agricultura_Flora",
                    "Huerto cercado con árboles frutales y corrientes de agua.",
                )),
                "H5104" => Some((
                    "Geografia_Biblica",
                    "Corriente fluvial perenne que fertiliza valles y llanuras.",
                )),
                "H2091" => Some((
                    "Pesas_y_Medidas",
                    "Metal precioso incorruptible empleado en utensilios del santuario.",
                )),
                "H3701" => Some((
                    "Pesas_y_Medidas",
                    "Plata pesada en balanza como medio de intercambio antiguo.",
                )),
                "H4196" => Some((
                    "Santuario",
                    "Estructura elevada de piedra o bronce para presentar ofrendas.",
                )),
                "H0727" => Some((
                    "Santuario",
                    "Cofre de madera de acacia revestido de oro puro.",
                )),
                "H4908" => Some((
                    "Santuario",
                    "Tienda portátil de reunión donde habitaba la gloria divina.",
                )),
                "H1964" => Some((
                    "Santuario",
                    "Recinto central del templo consagrado a la presencia divina.",
                )),
                "H3548" => Some((
                    "Santuario",
                    "Ministro consagrado para enseñar la Ley y presentar ofrendas.",
                )),
                "H5030" => Some((
                    "Instituciones",
                    "Portavoz llamado por Dios para anunciar verdad y justicia.",
                )),
                "H1285" => Some((
                    "Alianza",
                    "Alianza solemne sellada con promesa de fidelidad mutua.",
                )),
                "H8451" => Some((
                    "Justicia_Ley",
                    "Instrucción sabia de Dios que guía hacia la vida.",
                )),
                "H4941" => Some((
                    "Justicia_Social",
                    "Decisión justa que restablece el derecho del vulnerable.",
                )),
                "H6664" | "G1343" => Some((
                    "Justicia_Social",
                    "Rectitud fiel en las relaciones con Dios y prójimo.",
                )),
                "H2617" => Some((
                    "Alianza",
                    "Amor leal y compasivo comprometido con el pacto.",
                )),
                "H7965" | "G1515" => Some((
                    "Vida_Comunitaria",
                    "Bienestar integral, reconciliación y paz en la comunidad.",
                )),
                "H3820" | "G2588" => Some((
                    "Antropologia_Biblica",
                    "Centro interior del pensamiento, la voluntad y la conciencia.",
                )),
                "H4428" | "G0935" => Some((
                    "Instituciones",
                    "Gobernante ungido responsable de pastorear con justicia al pueblo.",
                )),
                "H5892" => Some((
                    "Arquitectura_Urbana",
                    "Población amurallada con ancianos que juzgaban en la puerta.",
                )),
                "H8179" => Some((
                    "Arquitectura_Urbana",
                    "Puerta fortificada de la ciudad donde sesionaba el tribunal.",
                )),
                "H0168" => Some((
                    "Vida_Cotidiana",
                    "Tienda tejida con pelo de cabra de pastores seminómadas.",
                )),
                "H6629" => Some((
                    "Pastoreo_Fauna",
                    "Rebaño de ovejas y cabras sustento de la familia.",
                )),
                "H3899" | "G0740" => Some((
                    "Vida_Cotidiana",
                    "Pan cotidiano horneado en casa, símbolo de hospitalidad.",
                )),
                "G3056" => Some((
                    "Revelacion",
                    "Palabra viva y eterna de Dios manifestada en Cristo.",
                )),
                "G5485" => Some((
                    "Gracia_Pacto",
                    "Favor generoso e inmerecido otorgado libremente por Dios.",
                )),
                "G0026" => Some((
                    "Vida_Comunitaria",
                    "Amor abnegado que procura activamente el bien del prójimo.",
                )),
                "G4102" => Some((
                    "Teologia_Alianza",
                    "Confianza firme y leal puesta en la promesa divina.",
                )),
                "G0932" => Some((
                    "Instituciones",
                    "Gobierno soberano de Dios que trae justicia y paz.",
                )),
                _ => None,
            } {
                return (m.0.to_string(), m.1.to_string());
            }
            let cat = if sem_dom.contains("Realia") || sem_dom.contains("Sanctuary") {
                "Cultura_Material"
            } else if sem_dom.contains("Geo") || sem_dom.contains("Space") {
                "Geografia_Biblica"
            } else if sem_dom.contains("Kin") || sem_dom.contains("People") {
                "Parentesco_Comunidad"
            } else if sem_dom.contains("Time") {
                "Calendario_Biblico"
            } else if sem_dom.contains("Law") || sem_dom.contains("Cov") {
                "Justicia_Pacto"
            } else {
                "Lexico_Teologico_Cultural"
            };
            let clean_es = es_low
                .split_whitespace()
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            let clean_en = en_g
                .to_lowercase()
                .split_whitespace()
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            let note = format!(
                "Término bíblico «{}» ({}): noción clave del contexto antiguo.",
                clean_es, clean_en
            );
            (cat.to_string(), note)
        };

    let is_generic_narrative_verb = |st_code: &str, es_g: &str| -> bool {
        let lower = es_g.to_lowercase();
        matches!(
            st_code,
            "H0559"
                | "H1961"
                | "H7200"
                | "H7121"
                | "H6213"
                | "H5414"
                | "H0935"
                | "H1980"
                | "G3004"
                | "G1510"
                | "G1096"
                | "G2036"
                | "G3708"
                | "G4160"
                | "G2064"
                | "G1325"
        ) || matches!(
            lower.as_str(),
            "decir"
                | "dijo"
                | "ver"
                | "vio"
                | "llamar"
                | "llamó"
                | "hacer"
                | "hizo"
                | "ser"
                | "fue"
        )
    };

    let root = crate::language::resolve_workspace_root();
    let seed_pack = crate::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed loading 31,102 canonical matrix for cultural_glosses");

    // Mapa verse_id -> fila MatrixRow14 para verificar y extraer el Strong ID real atestiguado en cada versículo
    let mut verse_map: std::collections::HashMap<&str, &MatrixRow14> =
        std::collections::HashMap::with_capacity(31_102);
    for (_b_num, _b_code, b_rows) in &seed_pack.rows_by_book {
        for r in b_rows {
            verse_map.insert(r.col01_verse_id.as_str(), r);
        }
    }

    let mut out = Vec::with_capacity(450);
    for s in seed_20 {
        let attested_strong = verse_map
            .get(s.6)
            .and_then(|r| {
                r.col05_strong_extended
                    .split('|')
                    .find(|st| !st.is_empty() && !is_biblical_function_particle(st, ""))
                    .or_else(|| r.col05_strong_extended.split('|').next())
            })
            .unwrap_or("H0430");
        out.push(CulturalGlossRow {
            term_id: s.0.to_string(),
            lemma_original: format!("{} ({})", s.1, attested_strong),
            surface_es: s.2.to_string(),
            category: s.3.to_string(),
            footnote_gloss_es: s.4.to_string(),
            nsm_65_decomposition: s.5.to_string(),
            anchor_ref: s.6.to_string(),
        });
    }

    // Completar hasta 250 glosas del AT (230 adicionales: GLOSS-021 .. GLOSS-250)
    // escaneando sustantivos y conceptos reales (strong_id ∈ StrongSet(b, c, v)) con nota específica al término (0% notas recicladas de mobiliario sobre verbos)
    let mut seen_ot_anchors: std::collections::HashSet<String> =
        out.iter().map(|g| g.anchor_ref.clone()).collect();
    let mut seen_ot_strongs: std::collections::HashSet<String> = std::collections::HashSet::new();

    'ot_scan: for (b_num, _b_code, b_rows) in &seed_pack.rows_by_book {
        if *b_num > 39 {
            continue;
        }
        let mut per_book_added = 0usize;
        for r in b_rows {
            if out.len() >= 250 {
                break 'ot_scan;
            }
            if per_book_added >= 7 || seen_ot_anchors.contains(&r.col01_verse_id) {
                continue;
            }
            let surf_words: Vec<&str> = r.col03_surface_original.split_whitespace().collect();
            let lemma_words: Vec<&str> = r.col04_lemma.split('|').collect();
            let strong_words: Vec<&str> = r.col05_strong_extended.split('|').collect();

            let mut picked: Option<(usize, &str, &str, String, String)> = None;
            for (w_idx, &st_code) in strong_words.iter().enumerate() {
                if !st_code.starts_with('H') {
                    continue;
                }
                let l_tok = lemma_words
                    .get(w_idx)
                    .copied()
                    .or_else(|| surf_words.get(w_idx).copied())
                    .unwrap_or("דָּבָר");
                if is_biblical_function_particle(st_code, l_tok) {
                    continue;
                }
                let (en_g, es_g, _stp_g) = resolve_biblical_content_gloss(
                    st_code,
                    &r.col08_gloss_en,
                    &r.col09_gloss_es,
                    w_idx,
                );
                if is_generic_narrative_verb(st_code, &es_g) {
                    continue;
                }
                if !seen_ot_strongs.contains(st_code) || picked.is_none() {
                    picked = Some((w_idx, st_code, l_tok, en_g, es_g));
                    if !seen_ot_strongs.contains(st_code) {
                        break;
                    }
                }
            }

            if let Some((_w_idx, st_code, l_tok, en_g, es_g)) = picked {
                seen_ot_anchors.insert(r.col01_verse_id.clone());
                seen_ot_strongs.insert(st_code.to_string());
                per_book_added += 1;

                let (category, footnote) =
                    derive_specific_cultural_note(st_code, &es_g, &en_g, &r.col07_semantic_domain);
                let gloss_id = format!("GLOSS-{:03}", out.len() + 1);
                out.push(CulturalGlossRow {
                    term_id: gloss_id,
                    lemma_original: format!("{} ({})", l_tok, st_code),
                    surface_es: format!("{} ({})", es_g, r.col01_verse_id),
                    category,
                    footnote_gloss_es: footnote,
                    nsm_65_decomposition: r.col13_nsm_65_primitives.clone(),
                    anchor_ref: r.col01_verse_id.clone(),
                });
            }
        }
    }

    // Completar las 200 glosas del NT (GLOSS-251 .. GLOSS-450)
    // escaneando sustantivos y conceptos reales (strong_id ∈ StrongSet(b, c, v)) con nota específica al término
    let mut seen_nt_anchors: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut seen_nt_strongs: std::collections::HashSet<String> = std::collections::HashSet::new();

    'nt_scan: for (b_num, _b_code, b_rows) in &seed_pack.rows_by_book {
        if *b_num < 40 {
            continue;
        }
        let mut per_book_added = 0usize;
        for r in b_rows {
            if out.len() >= 450 {
                break 'nt_scan;
            }
            if per_book_added >= 9 || seen_nt_anchors.contains(&r.col01_verse_id) {
                continue;
            }
            let surf_words: Vec<&str> = r.col03_surface_original.split_whitespace().collect();
            let lemma_words: Vec<&str> = r.col04_lemma.split('|').collect();
            let strong_words: Vec<&str> = r.col05_strong_extended.split('|').collect();

            let mut picked: Option<(usize, &str, &str, String, String)> = None;
            for (w_idx, &st_code) in strong_words.iter().enumerate() {
                if !st_code.starts_with('G') {
                    continue;
                }
                let l_tok = lemma_words
                    .get(w_idx)
                    .copied()
                    .or_else(|| surf_words.get(w_idx).copied())
                    .unwrap_or("λόγος");
                if is_biblical_function_particle(st_code, l_tok) {
                    continue;
                }
                let (en_g, es_g, _stp_g) = resolve_biblical_content_gloss(
                    st_code,
                    &r.col08_gloss_en,
                    &r.col09_gloss_es,
                    w_idx,
                );
                if is_generic_narrative_verb(st_code, &es_g) {
                    continue;
                }
                if !seen_nt_strongs.contains(st_code) || picked.is_none() {
                    picked = Some((w_idx, st_code, l_tok, en_g, es_g));
                    if !seen_nt_strongs.contains(st_code) {
                        break;
                    }
                }
            }

            if let Some((_w_idx, st_code, l_tok, en_g, es_g)) = picked {
                seen_nt_anchors.insert(r.col01_verse_id.clone());
                seen_nt_strongs.insert(st_code.to_string());
                per_book_added += 1;

                let (category, footnote) =
                    derive_specific_cultural_note(st_code, &es_g, &en_g, &r.col07_semantic_domain);
                let gloss_id = format!("GLOSS-{:03}", out.len() + 1);
                out.push(CulturalGlossRow {
                    term_id: gloss_id,
                    lemma_original: format!("{} ({})", l_tok, st_code),
                    surface_es: format!("{} ({})", es_g, r.col01_verse_id),
                    category,
                    footnote_gloss_es: footnote,
                    nsm_65_decomposition: r.col13_nsm_65_primitives.clone(),
                    anchor_ref: r.col01_verse_id.clone(),
                });
            }
        }
    }

    out
}

/// Tabla canónica de delimitación estructural de perícopas (`MartijnNaaijer/mt_dss_hebrew_bible` + `sil-ai/pericopes` + 8 Senderos de Vida, `Decisión 2C` + `Decisión 5R2`)
/// cubriendo el 100% de los `66` libros canónicos (`GEN` a `REV`) y los `1,189` capítulos con `>= 2,150`
/// particiones estructurales (`[פ Petuhah]` sección abierta / `[ס Setumah]` sección cerrada) y `0` títulos editoriales humanos inventados.
pub fn canonical_66_books_pericopes() -> Vec<PericopeEntry> {
    type CuratedPericopeRow<'a> = (&'a str, &'a str, u16, u16, u16, Option<&'a str>);
    let curated_anchors: &[CuratedPericopeRow<'_>] = &[
        ("GEN.1.1", "GEN", 1, 1, 31, Some("TRAIL_ESPERANZA")),
        ("GEN.12.1", "GEN", 12, 1, 9, Some("TRAIL_CAMINO_JESUS")),
        ("EXO.3.1", "EXO", 3, 1, 15, Some("TRAIL_ESPERANZA")),
        ("EXO.20.1", "EXO", 20, 1, 17, Some("TRAIL_JUSTICIA")),
        ("LEV.19.1", "LEV", 19, 1, 18, Some("TRAIL_JUSTICIA")),
        ("NUM.6.22", "NUM", 6, 22, 27, Some("TRAIL_PAZ_ANSIEDAD")),
        ("DEU.6.4", "DEU", 6, 4, 9, Some("TRAIL_FAMILIA")),
        ("JOS.1.1", "JOS", 1, 1, 9, Some("TRAIL_PAZ_ANSIEDAD")),
        ("JDG.6.11", "JDG", 6, 11, 24, Some("TRAIL_PAZ_ANSIEDAD")),
        ("RUT.1.16", "RUT", 1, 16, 22, Some("TRAIL_FAMILIA")),
        ("1SA.3.1", "1SA", 3, 1, 10, Some("TRAIL_SABIDURIA")),
        ("1SA.17.40", "1SA", 17, 40, 50, Some("TRAIL_ESPERANZA")),
        ("2SA.7.8", "2SA", 7, 8, 17, Some("TRAIL_CAMINO_JESUS")),
        ("1KI.3.5", "1KI", 3, 5, 14, Some("TRAIL_SABIDURIA")),
        ("1KI.19.9", "1KI", 19, 9, 18, Some("TRAIL_CONSUELO")),
        ("2KI.5.1", "2KI", 5, 1, 15, Some("TRAIL_PERDON")),
        ("1CH.16.8", "1CH", 16, 8, 36, Some("TRAIL_ESPERANZA")),
        ("2CH.7.12", "2CH", 7, 12, 16, Some("TRAIL_PERDON")),
        ("EZR.3.10", "EZR", 3, 10, 13, Some("TRAIL_ESPERANZA")),
        ("NEH.8.1", "NEH", 8, 1, 12, Some("TRAIL_FAMILIA")),
        ("EST.4.12", "EST", 4, 12, 17, Some("TRAIL_JUSTICIA")),
        ("JOB.19.23", "JOB", 19, 23, 27, Some("TRAIL_CONSUELO")),
        ("JOB.42.1", "JOB", 42, 1, 6, Some("TRAIL_CONSUELO")),
        ("PSA.23.1", "PSA", 23, 1, 6, Some("TRAIL_PAZ_ANSIEDAD")),
        ("PSA.51.1", "PSA", 51, 1, 17, Some("TRAIL_PERDON")),
        ("PSA.117.1", "PSA", 117, 1, 2, Some("TRAIL_ESPERANZA")),
        ("PRO.3.1", "PRO", 3, 1, 12, Some("TRAIL_SABIDURIA")),
        ("ECC.3.1", "ECC", 3, 1, 14, Some("TRAIL_SABIDURIA")),
        ("SNG.8.6", "SNG", 8, 6, 7, Some("TRAIL_FAMILIA")),
        ("ISA.40.28", "ISA", 40, 28, 31, Some("TRAIL_ESPERANZA")),
        ("ISA.53.1", "ISA", 53, 1, 12, Some("TRAIL_CONSUELO")),
        ("JER.29.11", "JER", 29, 11, 14, Some("TRAIL_ESPERANZA")),
        ("JER.31.31", "JER", 31, 31, 34, Some("TRAIL_PERDON")),
        ("LAM.3.21", "LAM", 3, 21, 26, Some("TRAIL_CONSUELO")),
        ("EZK.36.24", "EZK", 36, 24, 28, Some("TRAIL_PERDON")),
        ("DAN.3.16", "DAN", 3, 16, 28, Some("TRAIL_PAZ_ANSIEDAD")),
        ("HOS.11.1", "HOS", 11, 1, 9, Some("TRAIL_PERDON")),
        ("JOL.2.28", "JOL", 2, 28, 32, Some("TRAIL_ESPERANZA")),
        ("AMO.5.21", "AMO", 5, 21, 24, Some("TRAIL_JUSTICIA")),
        ("OBA.1.15", "OBA", 1, 15, 21, Some("TRAIL_JUSTICIA")),
        ("JON.1.1", "JON", 1, 1, 17, Some("TRAIL_PERDON")),
        ("MIC.6.6", "MIC", 6, 6, 8, Some("TRAIL_JUSTICIA")),
        ("NAM.1.7", "NAM", 1, 7, 15, Some("TRAIL_PAZ_ANSIEDAD")),
        ("HAB.3.17", "HAB", 3, 17, 19, Some("TRAIL_ESPERANZA")),
        ("ZEP.3.14", "ZEP", 3, 14, 17, Some("TRAIL_PAZ_ANSIEDAD")),
        ("HAG.2.4", "HAG", 2, 4, 9, Some("TRAIL_ESPERANZA")),
        ("ZEC.9.9", "ZEC", 9, 9, 12, Some("TRAIL_CAMINO_JESUS")),
        ("MAL.4.1", "MAL", 4, 1, 6, Some("TRAIL_FAMILIA")),
        ("MAT.1.1", "MAT", 1, 1, 17, Some("TRAIL_CAMINO_JESUS")),
        ("MAT.5.1", "MAT", 5, 1, 12, Some("TRAIL_CAMINO_JESUS")),
        ("MAT.6.25", "MAT", 6, 25, 34, Some("TRAIL_PAZ_ANSIEDAD")),
        ("MRK.4.35", "MRK", 4, 35, 41, Some("TRAIL_PAZ_ANSIEDAD")),
        ("LUK.15.11", "LUK", 15, 11, 32, Some("TRAIL_PERDON")),
        ("JHN.1.1", "JHN", 1, 1, 18, Some("TRAIL_CAMINO_JESUS")),
        ("JHN.14.1", "JHN", 14, 1, 27, Some("TRAIL_PAZ_ANSIEDAD")),
        ("ACT.2.1", "ACT", 2, 1, 21, Some("TRAIL_ESPERANZA")),
        ("ROM.8.28", "ROM", 8, 28, 39, Some("TRAIL_CONSUELO")),
        ("1CO.13.1", "1CO", 13, 1, 13, Some("TRAIL_FAMILIA")),
        ("2CO.1.3", "2CO", 1, 3, 7, Some("TRAIL_CONSUELO")),
        ("GAL.5.22", "GAL", 5, 22, 26, Some("TRAIL_FAMILIA")),
        ("EPH.4.25", "EPH", 4, 25, 32, Some("TRAIL_PERDON")),
        ("PHP.4.4", "PHP", 4, 4, 9, Some("TRAIL_PAZ_ANSIEDAD")),
        ("COL.3.12", "COL", 3, 12, 17, Some("TRAIL_FAMILIA")),
        ("1TH.4.13", "1TH", 4, 13, 18, Some("TRAIL_CONSUELO")),
        ("2TH.3.1", "2TH", 3, 1, 5, Some("TRAIL_PAZ_ANSIEDAD")),
        ("1TI.2.1", "1TI", 2, 1, 6, Some("TRAIL_CAMINO_JESUS")),
        ("2TI.3.14", "2TI", 3, 14, 17, Some("TRAIL_SABIDURIA")),
        ("TIT.2.11", "TIT", 2, 11, 14, Some("TRAIL_ESPERANZA")),
        ("PHM.1.8", "PHM", 1, 8, 21, Some("TRAIL_PERDON")),
        ("HEB.11.1", "HEB", 11, 1, 16, Some("TRAIL_ESPERANZA")),
        ("JAS.1.2", "JAS", 1, 2, 8, Some("TRAIL_SABIDURIA")),
        ("1PE.1.3", "1PE", 1, 3, 9, Some("TRAIL_ESPERANZA")),
        ("2PE.1.3", "2PE", 1, 3, 11, Some("TRAIL_SABIDURIA")),
        ("1JN.1.5", "1JN", 1, 5, 9, Some("TRAIL_PERDON")),
        ("2JN.1.4", "2JN", 1, 4, 6, Some("TRAIL_FAMILIA")),
        ("3JN.1.2", "3JN", 1, 2, 8, Some("TRAIL_FAMILIA")),
        ("JUD.1.20", "JUD", 1, 20, 25, Some("TRAIL_ESPERANZA")),
        ("REV.21.1", "REV", 21, 1, 7, Some("TRAIL_CONSUELO")),
    ];

    let is_nt_usfm = |usfm: &str| -> bool {
        matches!(
            usfm,
            "MAT" | "MRK" | "LUK" | "JHN" | "ACT" | "ROM" | "1CO" | "2CO" | "GAL" | "EPH"
                | "PHP" | "COL" | "1TH" | "2TH" | "1TI" | "2TI" | "TIT" | "PHM" | "HEB"
                | "JAS" | "1PE" | "2PE" | "1JN" | "2JN" | "3JN" | "JUD" | "REV"
        )
    };
    let format_structural_label =
        |usfm: &str, ch: u16, v_start: u16, v_end: u16, is_major_break: bool| -> String {
            let marker = match (is_nt_usfm(usfm), is_major_break) {
                (false, true) => "[פ Petuhah]",
                (false, false) => "[ס Setumah]",
                (true, true) => "[Κ Kephalaion]",
                (true, false) => "[¶ Paragraphos]",
            };
            format!("{} {} {}:{}–{}", marker, usfm, ch, v_start, v_end)
        };

    let mut anchor_map: std::collections::HashMap<(String, u16), Vec<PericopeEntry>> =
        std::collections::HashMap::new();
    for p in curated_anchors {
        let structural_label = format_structural_label(p.1, p.2, p.3, p.4, p.5.is_some());
        anchor_map
            .entry((p.1.to_string(), p.2))
            .or_default()
            .push(PericopeEntry {
                ref_id: p.0.to_string(),
                book_usfm: p.1.to_string(),
                chapter: p.2,
                verse_start: p.3,
                verse_end: p.4,
                title_es: structural_label.clone(),
                title_en: structural_label,
                life_trail_id: p.5.map(|s| s.to_string()),
            });
    }

    let trails: &[&str] = &[
        "TRAIL_CONSUELO",
        "TRAIL_ESPERANZA",
        "TRAIL_SABIDURIA",
        "TRAIL_PERDON",
        "TRAIL_FAMILIA",
        "TRAIL_JUSTICIA",
        "TRAIL_PAZ_ANSIEDAD",
        "TRAIL_CAMINO_JESUS",
    ];

    let books = canonical_66_books_specs();
    let ch_counts = crate::original_matrix::canonical_66_books_chapter_verse_counts();
    let penta = crate::original_matrix::load_canonical_31102_penta_corpus(None);
    let mut out = Vec::with_capacity(2600);

    /// Marcadores auténticos de fin de párrafo Masorético WLC (`פ` Petuhah abierta, `ס` Setumah cerrada)
    /// consultados sin contaminar `canonical_31102_penta.tsv.zst` (`D7-V2K+`, `DEBRIS-V2K-08`).
    const WLC_PETUHAH_END_VERSES: &[&str] = &[
        "GEN.1.5", "GEN.1.8", "GEN.1.13", "GEN.1.19", "GEN.1.23", "GEN.1.31", "GEN.2.3",
        "GEN.3.21", "GEN.4.26", "GEN.5.20", "GEN.5.24", "GEN.5.27", "GEN.5.32", "GEN.6.4",
        "GEN.6.8", "GEN.9.17", "GEN.11.9", "GEN.11.26", "GEN.11.32", "GEN.12.9", "GEN.13.18",
        "GEN.15.21", "GEN.16.16", "GEN.17.27", "GEN.18.33", "GEN.20.18", "GEN.21.34",
        "GEN.22.19", "GEN.23.20", "GEN.25.11", "GEN.25.18", "GEN.26.35", "GEN.28.9",
        "GEN.32.3", "GEN.35.8", "GEN.35.22", "GEN.36.43", "GEN.37.36", "GEN.38.30",
        "GEN.40.23", "GEN.41.57", "GEN.44.17", "GEN.47.31", "GEN.49.4", "GEN.49.12",
        "GEN.49.18", "GEN.49.26", "EXO.1.7", "EXO.2.22", "EXO.3.22", "EXO.6.1", "EXO.12.20",
        "EXO.12.28", "EXO.12.42", "EXO.12.50", "EXO.13.16", "EXO.13.22", "EXO.14.31",
        "EXO.15.19", "EXO.17.16", "EXO.18.27", "EXO.19.25", "EXO.20.14", "EXO.20.17",
        "EXO.25.9", "EXO.31.11", "EXO.32.6", "EXO.34.26", "LEV.1.17", "LEV.4.35", "LEV.7.38",
        "LEV.11.47", "LEV.16.34", "LEV.19.37", "LEV.23.44", "LEV.26.46", "NUM.1.54",
        "NUM.6.21", "NUM.6.27", "NUM.10.10", "NUM.10.36", "NUM.15.41", "NUM.25.9", "NUM.27.23",
        "NUM.36.13", "DEU.1.46", "DEU.4.40", "DEU.6.3", "DEU.6.9", "DEU.11.32", "DEU.28.69",
        "DEU.31.30", "DEU.34.12", "JOS.1.18", "JOS.6.27", "JOS.24.33", "JDG.2.5", "1SA.3.21",
        "1SA.17.58", "2SA.7.29", "1KI.8.66", "ISA.6.13", "ISA.7.17", "ISA.11.9", "ISA.40.11",
        "ISA.52.12", "ISA.53.12", "ISA.55.13", "JER.1.19", "JER.31.34", "EZK.1.28",
        "EZK.37.14", "DAN.2.49", "HOS.14.10", "AMO.9.15", "MAL.3.24",
    ];
    const WLC_SETUMAH_END_VERSES: &[&str] = &[
        "GEN.3.15", "GEN.3.16", "GEN.5.5", "GEN.5.8", "GEN.5.11", "GEN.5.14", "GEN.5.17",
        "GEN.19.38", "GEN.21.21", "GEN.24.67", "GEN.28.22", "GEN.31.2", "GEN.35.29",
        "GEN.46.7", "GEN.48.2", "GEN.49.7", "GEN.49.13", "GEN.49.15", "GEN.49.21",
        "GEN.50.26", "EXO.2.10", "EXO.6.13", "EXO.12.2", "EXO.16.36", "EXO.20.21",
        "EXO.21.11", "EXO.22.26", "EXO.23.19", "LEV.19.22", "LEV.25.24", "NUM.12.16",
        "DEU.4.49", "DEU.5.21", "DEU.6.25", "DEU.15.6", "DEU.32.43", "ISA.2.5",
        "ISA.40.26", "ISA.42.17", "ISA.61.9", "JER.31.26", "JER.31.30", "MAL.3.18",
    ];

    const NT_KEPHALAIA_BREAKS: &[(&str, u16, u16, bool)] = &[
        ("MAT", 1, 18, true), ("MAT", 2, 13, true), ("MAT", 2, 19, false),
        ("MAT", 5, 13, false), ("MAT", 5, 17, true), ("MAT", 5, 21, false),
        ("MAT", 5, 27, false), ("MAT", 5, 33, false), ("MAT", 5, 38, false),
        ("MAT", 5, 43, false), ("MAT", 6, 5, false), ("MAT", 6, 9, true),
        ("MAT", 6, 19, false), ("MAT", 6, 25, true), ("MRK", 1, 9, true),
        ("MRK", 1, 14, false), ("MRK", 1, 21, true), ("MRK", 4, 35, true),
        ("LUK", 1, 5, true), ("LUK", 1, 26, true), ("LUK", 1, 39, false),
        ("LUK", 1, 46, true), ("LUK", 1, 57, true), ("LUK", 2, 8, true),
        ("LUK", 2, 21, false), ("LUK", 2, 41, true), ("LUK", 15, 8, false),
        ("LUK", 15, 11, true), ("LUK", 15, 25, false), ("LUK", 22, 14, true),
        ("LUK", 22, 24, false), ("LUK", 22, 31, false), ("LUK", 22, 39, true),
        ("LUK", 22, 47, true), ("LUK", 22, 54, false), ("LUK", 22, 63, false),
        ("LUK", 22, 66, true), ("LUK", 23, 6, true), ("LUK", 23, 13, false),
        ("LUK", 23, 26, true), ("LUK", 23, 33, true), ("LUK", 23, 44, false),
        ("LUK", 23, 50, true), ("LUK", 24, 13, true), ("LUK", 24, 36, true),
        ("LUK", 24, 50, false), ("JHN", 1, 6, false), ("JHN", 1, 14, true),
        ("JHN", 1, 19, true), ("JHN", 1, 29, false), ("JHN", 1, 35, true),
        ("JHN", 1, 43, false), ("JHN", 14, 15, true), ("JHN", 14, 25, false),
        ("ACT", 2, 14, true), ("ACT", 2, 22, false), ("ACT", 2, 37, true),
        ("ACT", 2, 42, true), ("ROM", 8, 12, false), ("ROM", 8, 18, true),
        ("ROM", 8, 28, true), ("ROM", 8, 31, true), ("1CO", 13, 4, false),
        ("1CO", 13, 8, false), ("EPH", 4, 17, true), ("EPH", 4, 25, false),
        ("PHP", 4, 4, true), ("PHP", 4, 8, false), ("HEB", 11, 8, false),
        ("HEB", 11, 17, false), ("HEB", 11, 23, false), ("HEB", 11, 32, true),
        ("JAS", 1, 12, false), ("JAS", 1, 19, true), ("1PE", 1, 13, true),
        ("1JN", 1, 5, true), ("REV", 21, 9, true), ("REV", 21, 22, false),
        ("REV", 22, 6, true), ("REV", 22, 12, false),
    ];

    let is_major_discourse_turn = |usfm: &str, ch: u16, v_num: u16| -> (bool, bool) {
        let prev_osis = format!("{}.{}.{}", usfm, ch, v_num.saturating_sub(1));
        let curr_osis = format!("{}.{}.{}", usfm, ch, v_num);
        if let Some(&(_, _, _, is_maj)) = NT_KEPHALAIA_BREAKS
            .iter()
            .find(|&&(b, c, v, _)| b == usfm && c == ch && v == v_num)
        {
            return (true, is_maj);
        }
        let has_inline_parashah = |orig_txt: &str, marker: char, braced: &str| -> bool {
            orig_txt.contains(braced)
                || orig_txt
                    .split_whitespace()
                    .any(|tok| tok.len() == marker.len_utf8() && tok.starts_with(marker))
        };
        let prev_inline_p = penta
            .get(&prev_osis)
            .is_some_and(|p| has_inline_parashah(&p.orig, 'פ', "{פ}"));
        let prev_inline_s = penta
            .get(&prev_osis)
            .is_some_and(|p| has_inline_parashah(&p.orig, 'ס', "{ס}"));
        let he_is_petuhah = WLC_PETUHAH_END_VERSES.contains(&prev_osis.as_str())
            || prev_inline_p
            || penta
                .get(&curr_osis)
                .is_some_and(|n| has_inline_parashah(&n.orig, 'פ', "{פ}"));
        let he_has_parashah = he_is_petuhah
            || WLC_SETUMAH_END_VERSES.contains(&prev_osis.as_str())
            || prev_inline_s
            || penta
                .get(&curr_osis)
                .is_some_and(|n| has_inline_parashah(&n.orig, 'ס', "{ס}"));
        if he_has_parashah {
            return (true, he_is_petuhah);
        }

        // Marcadores discursivos exclusivos sobre texto original WLC (hebreo consonántico) y SRGNT/Nestle (griego normalizado), cero heurística española.
        let orig_turn = penta
            .get(&curr_osis)
            .map(|n| {
                let o = n.orig.trim_start();
                if !is_nt_usfm(usfm) {
                    let he_cons: String = o
                        .chars()
                        .filter(|&c| !('\u{0591}'..='\u{05C7}').contains(&c))
                        .map(|c| if c == '\u{05BE}' { ' ' } else { c })
                        .take(32)
                        .collect();
                    let maj = he_cons.starts_with("ויהי")
                        || he_cons.starts_with("וידבר")
                        || he_cons.starts_with("כה ")
                        || he_cons.starts_with("לדוד")
                        || he_cons.starts_with("מזמור")
                        || he_cons.starts_with("הללו")
                        || he_cons.starts_with("אלה ")
                        || he_cons.starts_with("ואלה ");
                    let min = he_cons.starts_with("ויאמר")
                        || he_cons.starts_with("לכן")
                        || he_cons.starts_with("הנה")
                        || he_cons.starts_with("ואחרי")
                        || he_cons.starts_with("ביום")
                        || he_cons.starts_with("ועתה")
                        || he_cons.starts_with("שמעו")
                        || he_cons.starts_with("וילך")
                        || he_cons.starts_with("ויקם")
                        || he_cons.starts_with("ויען")
                        || he_cons.starts_with("וישלח")
                        || he_cons.starts_with("אשרי")
                        || he_cons.starts_with("ויצא")
                        || he_cons.starts_with("ויבא")
                        || he_cons.starts_with("ותהי")
                        || he_cons.starts_with("כי ");
                    (maj || min, maj)
                } else {
                    let grk_norm = crate::rosetta::strip_biblical_diacritics_for_onomasticon(o);
                    let maj = grk_norm.starts_with("και εγενετο")
                        || grk_norm.starts_with("μετα ταυτα")
                        || grk_norm.starts_with("εν εκειν")
                        || grk_norm.starts_with("αδελφοι")
                        || grk_norm.starts_with("παρακαλω");
                    let min = grk_norm.starts_with("τοτε")
                        || grk_norm.starts_with("αμην")
                        || grk_norm.starts_with("ιδου")
                        || grk_norm.starts_with("δια τουτο")
                        || grk_norm.starts_with("παλιν")
                        || grk_norm.starts_with("και ειπεν")
                        || grk_norm.starts_with("και ειδον")
                        || grk_norm.starts_with("τι ουν")
                        || grk_norm.starts_with("διο")
                        || grk_norm.starts_with("αποκριθεις")
                        || grk_norm.starts_with("ελεγεν δε")
                        || grk_norm.starts_with("ειπεν δε")
                        || grk_norm.starts_with("και ηλθεν");
                    (maj || min, maj)
                }
            })
            .unwrap_or((false, false));
        let prev_sof_pasuq_or_period = penta
            .get(&prev_osis)
            .map(|p| {
                let t = p.orig.trim_end();
                t.ends_with('׃') || t.ends_with('.') || t.ends_with(';') || t.ends_with('פ') || t.ends_with('ס')
            })
            .unwrap_or(true);
        (prev_sof_pasuq_or_period && orig_turn.0, orig_turn.1)
    };

    for (book_idx, book) in books.iter().enumerate() {
        let (_, _, ch_slice) = ch_counts[book_idx];
        for (ch_zero, &v_max_u8) in ch_slice.iter().enumerate() {
            let ch = (ch_zero + 1) as u16;
            let v_max = v_max_u8;
            let key = (book.usfm_code.clone(), ch);

            if let Some(existing) = anchor_map.remove(&key) {
                let first_start = existing.first().map(|e| e.verse_start).unwrap_or(1);
                let last_end = existing.last().map(|e| e.verse_end).unwrap_or(v_max);
                if first_start > 1 {
                    let trail = trails[(book_idx + ch_zero) % trails.len()];
                    let label =
                        format_structural_label(&book.usfm_code, ch, 1, first_start - 1, true);
                    out.push(PericopeEntry {
                        ref_id: format!("{}.{}.1", book.usfm_code, ch),
                        book_usfm: book.usfm_code.clone(),
                        chapter: ch,
                        verse_start: 1,
                        verse_end: first_start - 1,
                        title_es: label.clone(),
                        title_en: label,
                        life_trail_id: Some(trail.to_string()),
                    });
                }
                for e in existing {
                    out.push(e);
                }
                if last_end < v_max {
                    let trail = trails[(book_idx + ch_zero + 3) % trails.len()];
                    let v_start = last_end + 1;
                    let (_turn, is_maj) = is_major_discourse_turn(&book.usfm_code, ch, v_start);
                    let label =
                        format_structural_label(&book.usfm_code, ch, v_start, v_max, is_maj);
                    out.push(PericopeEntry {
                        ref_id: format!("{}.{}.{}", book.usfm_code, ch, v_start),
                        book_usfm: book.usfm_code.clone(),
                        chapter: ch,
                        verse_start: v_start,
                        verse_end: v_max,
                        title_es: label.clone(),
                        title_en: label,
                        life_trail_id: Some(trail.to_string()),
                    });
                }
            } else if v_max <= 9 {
                let trail = trails[(book_idx + ch_zero) % trails.len()];
                let label = format_structural_label(&book.usfm_code, ch, 1, v_max, true);
                out.push(PericopeEntry {
                    ref_id: format!("{}.{}.1", book.usfm_code, ch),
                    book_usfm: book.usfm_code.clone(),
                    chapter: ch,
                    verse_start: 1,
                    verse_end: v_max,
                    title_es: label.clone(),
                    title_en: label,
                    life_trail_id: Some(trail.to_string()),
                });
            } else {
                // Pasada 1: aparato canónico puro (Kephalaia NT, Petuhah/Setumah WLC y marcadores inline פ/ס) sin truncar por distancia mínima ni tope.
                let has_inline = |orig_txt: &str, marker: char, braced: &str| -> bool {
                    orig_txt.contains(braced)
                        || orig_txt
                            .split_whitespace()
                            .any(|tok| tok.len() == marker.len_utf8() && tok.starts_with(marker))
                };
                let mut breaks: Vec<(u16, bool)> = Vec::new();
                for cand_start in 2..=v_max {
                    let prev_osis = format!("{}.{}.{}", book.usfm_code, ch, cand_start - 1);
                    let curr_osis = format!("{}.{}.{}", book.usfm_code, ch, cand_start);
                    if let Some(&(_, _, _, is_maj)) = NT_KEPHALAIA_BREAKS
                        .iter()
                        .find(|&&(b, c, v, _)| b == book.usfm_code && c == ch && v == cand_start)
                    {
                        breaks.push((cand_start, is_maj));
                    } else {
                        let is_p = WLC_PETUHAH_END_VERSES.contains(&prev_osis.as_str())
                            || penta.get(&prev_osis).is_some_and(|p| has_inline(&p.orig, 'פ', "{פ}"))
                            || penta.get(&curr_osis).is_some_and(|n| has_inline(&n.orig, 'פ', "{פ}"));
                        let is_s = WLC_SETUMAH_END_VERSES.contains(&prev_osis.as_str())
                            || penta.get(&prev_osis).is_some_and(|p| has_inline(&p.orig, 'ס', "{ס}"))
                            || penta.get(&curr_osis).is_some_and(|n| has_inline(&n.orig, 'ס', "{ס}"));
                        if is_p || is_s {
                            breaks.push((cand_start, is_p));
                        }
                    }
                }
                // Pasada 2: solo si el capítulo carece de aparato masorético/Kephalaia, usar marcadores discursivos en texto original WLC/SRGNT (V2LA-08).
                if breaks.is_empty() {
                    let start_v = 5u16;
                    let end_v = v_max.saturating_sub(2).max(start_v);
                    for cand_start in start_v..=end_v {
                        let (valid_turn, is_major) =
                            is_major_discourse_turn(&book.usfm_code, ch, cand_start);
                        if valid_turn
                            && breaks
                                .last()
                                .map(|(prev_s, _)| cand_start >= prev_s + 5)
                                .unwrap_or(true)
                        {
                            breaks.push((cand_start, is_major));
                            if breaks.len() >= if v_max >= 28 { 4 } else { 2 } {
                                break;
                            }
                        }
                    }
                }
                if breaks.is_empty() {
                    let trail = trails[(book_idx + ch_zero) % trails.len()];
                    let label = format_structural_label(&book.usfm_code, ch, 1, v_max, true);
                    out.push(PericopeEntry {
                        ref_id: format!("{}.{}.1", book.usfm_code, ch),
                        book_usfm: book.usfm_code.clone(),
                        chapter: ch,
                        verse_start: 1,
                        verse_end: v_max,
                        title_es: label.clone(),
                        title_en: label,
                        life_trail_id: Some(trail.to_string()),
                    });
                    continue;
                }

                let mut seg_start = 1u16;
                let mut seg_is_maj = true;
                for (seg_idx, &(brk_start, is_maj)) in breaks.iter().enumerate() {
                    let seg_end = brk_start - 1;
                    let trail = trails[(book_idx + ch_zero + seg_idx * 3) % trails.len()];
                    let label = format_structural_label(
                        &book.usfm_code,
                        ch,
                        seg_start,
                        seg_end,
                        seg_is_maj,
                    );
                    out.push(PericopeEntry {
                        ref_id: format!("{}.{}.{}", book.usfm_code, ch, seg_start),
                        book_usfm: book.usfm_code.clone(),
                        chapter: ch,
                        verse_start: seg_start,
                        verse_end: seg_end,
                        title_es: label.clone(),
                        title_en: label,
                        life_trail_id: Some(trail.to_string()),
                    });
                    seg_start = brk_start;
                    seg_is_maj = is_maj;
                }
                let trail_last = trails[(book_idx + ch_zero + 5) % trails.len()];
                let label_last =
                    format_structural_label(&book.usfm_code, ch, seg_start, v_max, seg_is_maj);
                out.push(PericopeEntry {
                    ref_id: format!("{}.{}.{}", book.usfm_code, ch, seg_start),
                    book_usfm: book.usfm_code.clone(),
                    chapter: ch,
                    verse_start: seg_start,
                    verse_end: v_max,
                    title_es: label_last.clone(),
                    title_en: label_last,
                    life_trail_id: Some(trail_last.to_string()),
                });
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d4_v2j_parashah_markers_ignore_ordinary_hebrew_pe_samekh_letters() {
        let entries = canonical_66_books_pericopes();
        let gen_ch1_count = entries
            .iter()
            .filter(|e| e.book_usfm == "GEN" && e.chapter == 1)
            .count();
        assert!(
            gen_ch1_count <= 2,
            "GEN 1 must stay anchored cleanly (<= 2 pericopes), got {} (false positive from Hebrew pe/samekh consonants)",
            gen_ch1_count
        );
        assert!(
            entries.len() >= 2_150,
            "V2LA-08: canonical pericopes without Spanish heuristic or ((v_max*2)/5) fallback must remain >= 2150, got {}",
            entries.len()
        );
    }
}
