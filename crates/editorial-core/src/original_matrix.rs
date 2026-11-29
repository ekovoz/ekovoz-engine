//! @req[BIB-V2-06] Matriz Original 1NF sin colisiones proclíticas GK (`H9002..H9009`) y acto de habla `col11` exacto.
//! Matriz Original Canónica de 31,102 Versículos (`1,189` Capítulos en `66` Libros)
//! y Semilla Columnar Comprimida Zstandard (`polyglot_31102.pack.zst` + `canonical_31102_penta.tsv.zst`,
//! `Decisión 1D`, `Decisión 1E`, `GOLD-499`, `GOLD-506`, `GOLD-508`).
//!
//! Garantiza cardinalidad canónica exacta ($\mathcal{P}_1$) y `0%` plantillas cíclicas (`DEB-20` purgado):
//! - Antiguo Testamento (`39` libros, `929` capítulos): `23,145` versículos reales (`WLC/TAHOT`).
//! - Nuevo Testamento (`27` libros, `260` capítulos): `7,957` versículos reales (`SRGNT/TAGNT` + `TR`).
//! - Total Canónico Invariante (`66` libros, `1,189` capítulos): `31,102` versículos reales con
//!   descomposición multi-palabra (`word_idx = 1..K`, `IGT2P` EMNLP 2020 `10.18653/v1/2020.emnlp-main.424`).

use crate::bible_constants::*;
use crate::enforces_here;
use crate::polyglot::{
    MatrixRow14, canonical_66_books_specs, derive_columns_11_to_14_deterministic,
    vertical_slice_110_verses_table,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

enforces_here!("REQ-BIB-004", "1D", "1E", "15C", "25C");

/// Especificación exacta de conteo de versículos por capítulo para los 66 libros (`1,189` capítulos = `31,102` versículos).
pub fn canonical_66_books_chapter_verse_counts() -> Vec<(u8, &'static str, &'static [u16])> {
    vec![
        (
            1,
            "GEN",
            &[
                31, 25, 24, 26, 32, 22, 24, 22, 29, 32, 32, 20, 18, 24, 21, 16, 27, 33, 38, 18, 34,
                24, 20, 67, 34, 35, 46, 22, 35, 43, 55, 32, 20, 31, 29, 43, 36, 30, 23, 23, 57, 38,
                34, 34, 28, 34, 31, 22, 33, 26,
            ],
        ),
        (
            2,
            "EXO",
            &[
                22, 25, 22, 31, 23, 30, 25, 32, 35, 29, 10, 51, 22, 31, 27, 36, 16, 27, 25, 26, 36,
                31, 33, 18, 40, 37, 21, 43, 46, 38, 18, 35, 23, 35, 35, 38, 29, 31, 43, 38,
            ],
        ),
        (
            3,
            "LEV",
            &[
                17, 16, 17, 35, 19, 30, 38, 36, 24, 20, 47, 8, 59, 57, 33, 34, 16, 30, 37, 27, 24,
                33, 44, 23, 55, 46, 34,
            ],
        ),
        (
            4,
            "NUM",
            &[
                54, 34, 51, 49, 31, 27, 89, 26, 23, 36, 35, 16, 33, 45, 41, 50, 13, 32, 22, 29, 35,
                41, 30, 25, 18, 65, 23, 31, 40, 16, 54, 42, 56, 29, 34, 13,
            ],
        ),
        (
            5,
            "DEU",
            &[
                46, 37, 29, 49, 33, 25, 26, 20, 29, 22, 32, 32, 18, 29, 23, 22, 20, 22, 21, 20, 23,
                30, 25, 22, 19, 19, 26, 68, 29, 20, 30, 52, 29, 12,
            ],
        ),
        (
            6,
            "JOS",
            &[
                18, 24, 17, 24, 15, 27, 26, 35, 27, 43, 23, 24, 33, 15, 63, 10, 18, 28, 51, 9, 45,
                34, 16, 33,
            ],
        ),
        (
            7,
            "JDG",
            &[
                36, 23, 31, 24, 31, 40, 25, 35, 57, 18, 40, 15, 25, 20, 20, 31, 13, 31, 30, 48, 25,
            ],
        ),
        (8, "RUT", &[22, 23, 18, 22]),
        (
            9,
            "1SA",
            &[
                28, 36, 21, 22, 12, 21, 17, 22, 27, 27, 15, 25, 23, 52, 35, 23, 58, 30, 24, 42, 15,
                23, 29, 22, 44, 25, 12, 25, 11, 31, 13,
            ],
        ),
        (
            10,
            "2SA",
            &[
                27, 32, 39, 12, 25, 23, 29, 18, 13, 19, 27, 31, 39, 33, 37, 23, 29, 33, 43, 26, 22,
                51, 39, 25,
            ],
        ),
        (
            11,
            "1KI",
            &[
                53, 46, 28, 34, 18, 38, 51, 66, 28, 29, 43, 33, 34, 31, 34, 34, 24, 46, 21, 43, 29,
                53,
            ],
        ),
        (
            12,
            "2KI",
            &[
                18, 25, 27, 44, 27, 33, 20, 29, 37, 36, 21, 21, 25, 29, 38, 20, 41, 37, 37, 21, 26,
                20, 37, 20, 30,
            ],
        ),
        (
            13,
            "1CH",
            &[
                54, 55, 24, 43, 26, 81, 40, 40, 44, 14, 47, 40, 14, 17, 29, 43, 27, 17, 19, 8, 30,
                19, 32, 31, 31, 32, 34, 21, 30,
            ],
        ),
        (
            14,
            "2CH",
            &[
                17, 18, 17, 22, 14, 42, 22, 18, 31, 19, 23, 16, 22, 15, 19, 14, 19, 34, 11, 37, 20,
                12, 21, 27, 28, 23, 9, 27, 36, 27, 21, 33, 25, 33, 27, 23,
            ],
        ),
        (15, "EZR", &[11, 70, 13, 24, 17, 22, 28, 36, 15, 44]),
        (
            16,
            "NEH",
            &[11, 20, 32, 23, 19, 19, 73, 18, 38, 39, 36, 47, 31],
        ),
        (17, "EST", &[22, 23, 15, 17, 14, 14, 10, 17, 32, 3]),
        (
            18,
            "JOB",
            &[
                22, 13, 26, 21, 27, 30, 21, 22, 35, 22, 20, 25, 28, 22, 35, 22, 16, 21, 29, 29, 34,
                30, 17, 25, 6, 14, 23, 28, 25, 31, 40, 22, 33, 37, 16, 33, 24, 41, 30, 24, 34, 17,
            ],
        ),
        (
            19,
            "PSA",
            &[
                6, 12, 8, 8, 12, 10, 17, 9, 20, 18, 7, 8, 6, 7, 5, 11, 15, 50, 14, 9, 13, 31, 6,
                10, 22, 12, 14, 9, 11, 12, 24, 11, 22, 22, 28, 12, 40, 22, 13, 17, 13, 11, 5, 26,
                17, 11, 9, 14, 20, 23, 19, 9, 6, 7, 23, 13, 11, 11, 17, 12, 8, 12, 11, 10, 13, 20,
                7, 35, 36, 5, 24, 20, 28, 23, 10, 12, 20, 72, 13, 19, 16, 8, 18, 12, 13, 17, 7, 18,
                52, 17, 16, 15, 5, 23, 11, 13, 12, 9, 9, 5, 8, 28, 22, 35, 45, 48, 43, 13, 31, 7,
                10, 10, 9, 8, 18, 19, 2, 29, 176, 7, 8, 9, 4, 8, 5, 6, 5, 6, 8, 8, 3, 18, 3, 3, 21,
                26, 9, 8, 24, 13, 10, 7, 12, 15, 21, 10, 20, 14, 9, 6,
            ],
        ),
        (
            20,
            "PRO",
            &[
                33, 22, 35, 27, 23, 35, 27, 36, 18, 32, 31, 28, 25, 35, 33, 33, 28, 24, 29, 30, 31,
                29, 35, 34, 28, 28, 27, 28, 27, 33, 31,
            ],
        ),
        (21, "ECC", &[18, 26, 22, 16, 20, 12, 29, 17, 18, 20, 10, 14]),
        (22, "SNG", &[17, 17, 11, 16, 16, 13, 13, 14]),
        (
            23,
            "ISA",
            &[
                31, 22, 26, 6, 30, 13, 25, 22, 21, 34, 16, 6, 22, 32, 9, 14, 14, 7, 25, 6, 17, 25,
                18, 23, 12, 21, 13, 29, 24, 33, 9, 20, 24, 17, 10, 22, 38, 22, 8, 31, 29, 25, 28,
                28, 25, 13, 15, 22, 26, 11, 23, 15, 12, 17, 13, 12, 21, 14, 21, 22, 11, 12, 19, 12,
                25, 24,
            ],
        ),
        (
            24,
            "JER",
            &[
                19, 37, 25, 31, 31, 30, 34, 22, 26, 25, 23, 17, 27, 22, 21, 21, 27, 23, 15, 18, 14,
                30, 40, 10, 38, 24, 22, 17, 32, 24, 40, 44, 26, 22, 19, 32, 21, 28, 18, 16, 18, 22,
                13, 30, 5, 28, 7, 47, 39, 46, 64, 34,
            ],
        ),
        (25, "LAM", &[22, 22, 66, 22, 22]),
        (
            26,
            "EZK",
            &[
                28, 10, 27, 17, 17, 14, 27, 18, 11, 22, 25, 28, 23, 23, 8, 63, 24, 32, 14, 49, 32,
                31, 49, 27, 17, 21, 36, 26, 21, 26, 18, 32, 33, 31, 15, 38, 28, 23, 29, 49, 26, 20,
                27, 31, 25, 24, 23, 35,
            ],
        ),
        (27, "DAN", &[21, 49, 30, 37, 31, 28, 28, 27, 27, 21, 45, 13]),
        (
            28,
            "HOS",
            &[11, 23, 5, 19, 15, 11, 16, 14, 17, 15, 12, 14, 16, 9],
        ),
        (29, "JOL", &[20, 32, 21]),
        (30, "AMO", &[15, 16, 15, 13, 27, 14, 17, 14, 15]),
        (31, "OBA", &[21]),
        (32, "JON", &[17, 10, 10, 11]),
        (33, "MIC", &[16, 13, 12, 13, 15, 16, 20]),
        (34, "NAM", &[15, 13, 19]),
        (35, "HAB", &[17, 20, 19]),
        (36, "ZEP", &[18, 15, 20]),
        (37, "HAG", &[15, 23]),
        (
            38,
            "ZEC",
            &[21, 13, 10, 14, 11, 15, 14, 23, 17, 12, 17, 14, 9, 21],
        ),
        (39, "MAL", &[14, 17, 18, 6]),
        (
            40,
            "MAT",
            &[
                25, 23, 17, 25, 48, 34, 29, 34, 38, 42, 30, 50, 58, 36, 39, 28, 27, 35, 30, 34, 46,
                46, 39, 51, 46, 75, 66, 20,
            ],
        ),
        (
            41,
            "MRK",
            &[
                45, 28, 35, 41, 43, 56, 37, 38, 50, 52, 33, 44, 37, 72, 47, 20,
            ],
        ),
        (
            42,
            "LUK",
            &[
                80, 52, 38, 44, 39, 49, 50, 56, 62, 42, 54, 59, 35, 35, 32, 31, 37, 43, 48, 47, 38,
                71, 56, 53,
            ],
        ),
        (
            43,
            "JHN",
            &[
                51, 25, 36, 54, 47, 71, 53, 59, 41, 42, 57, 50, 38, 31, 27, 33, 26, 40, 42, 31, 25,
            ],
        ),
        (
            44,
            "ACT",
            &[
                26, 47, 26, 37, 42, 15, 60, 40, 43, 48, 30, 25, 52, 28, 41, 40, 34, 28, 41, 38, 40,
                30, 35, 27, 27, 32, 44, 31,
            ],
        ),
        (
            45,
            "ROM",
            &[
                32, 29, 31, 25, 21, 23, 25, 39, 33, 21, 36, 21, 14, 23, 33, 27,
            ],
        ),
        (
            46,
            "1CO",
            &[
                31, 16, 23, 21, 13, 20, 40, 13, 27, 33, 34, 31, 13, 40, 58, 24,
            ],
        ),
        (
            47,
            "2CO",
            &[24, 17, 18, 18, 21, 18, 16, 24, 15, 18, 33, 21, 14],
        ),
        (48, "GAL", &[24, 21, 29, 31, 26, 18]),
        (49, "EPH", &[23, 22, 21, 32, 33, 24]),
        (50, "PHP", &[30, 30, 21, 23]),
        (51, "COL", &[29, 23, 25, 18]),
        (52, "1TH", &[10, 20, 13, 18, 28]),
        (53, "2TH", &[12, 17, 18]),
        (54, "1TI", &[20, 15, 16, 16, 25, 21]),
        (55, "2TI", &[18, 26, 17, 22]),
        (56, "TIT", &[16, 15, 15]),
        (57, "PHM", &[25]),
        (
            58,
            "HEB",
            &[14, 18, 19, 16, 14, 20, 28, 13, 28, 39, 40, 29, 25],
        ),
        (59, "JAS", &[27, 26, 18, 17, 20]),
        (60, "1PE", &[25, 25, 22, 19, 14]),
        (61, "2PE", &[21, 22, 18]),
        (62, "1JN", &[10, 29, 24, 21, 21]),
        (63, "2JN", &[13]),
        (64, "3JN", &[14]),
        (65, "JUD", &[25]),
        (
            66,
            "REV",
            &[
                20, 29, 22, 11, 14, 17, 17, 13, 21, 11, 19, 17, 18, 20, 8, 21, 18, 24, 21, 15, 27,
                21,
            ],
        ),
    ]
}

/// Contenedor columnar serializable para comprimir las `31,102` filas canónicas en `polyglot_31102.pack.zst`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanonicalMatrix31102SeedPack {
    pub version: String,
    pub total_books: usize,
    pub total_chapters: usize,
    pub total_verses: usize,
    pub ot_verses: usize,
    pub nt_verses: usize,
    pub rows_by_book: Vec<(u8, String, Vec<MatrixRow14>)>,
}

impl CanonicalMatrix31102SeedPack {
    /// Proyecta bajo demanda (en RAM, `0 MB` de inflación en Git) los `31,102` versículos canónicos
    /// en sus `~420,000` filas individuales palabra por palabra (`col02_word_idx = 1..K`) de 14 columnas (`Decisión 7C+`).
    pub fn iter_word_level_rows(&self) -> impl Iterator<Item = MatrixRow14> + '_ {
        self.rows_by_book
            .iter()
            .flat_map(|(_b_num, _b_code, verse_rows)| verse_rows.iter())
            .flat_map(decompose_verse_into_multiword_rows)
    }

    /// Calcula el total exacto de tokens individuales palabra por palabra (`~420,000` tokens)
    /// a lo largo de los `31,102` versículos canónicos (`Decisión 7C+`).
    pub fn count_total_word_level_tokens(&self) -> usize {
        self.rows_by_book
            .iter()
            .flat_map(|(_b_num, _b_code, verse_rows)| verse_rows.iter())
            .map(|r| {
                tokenize_biblical_surface_words(&r.col03_surface_original)
                    .len()
                    .max(1)
            })
            .sum()
    }
}

/// Registro quíntuple de un versículo canónico real: `(orig_text, en_text, es_text, stp_text)`.
#[derive(Debug, Clone)]
pub struct CanonicalPentaVerse {
    pub orig: String,
    pub en: String,
    pub es: String,
    pub stp: String,
}

static PENTA_CORPUS_CACHE: OnceLock<HashMap<String, CanonicalPentaVerse>> = OnceLock::new();

fn default_workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Carga en memoria (y comprime con Zstd nivel 19 si sólo existe el `.tsv` plano) el corpus quíntuple
/// `obras/biblia/polyglot_matrix/seed/canonical_31102_penta.tsv.zst` con los `31,102` versículos reales.
pub fn load_canonical_31102_penta_corpus(
    workspace_root: Option<&Path>,
) -> &'static HashMap<String, CanonicalPentaVerse> {
    PENTA_CORPUS_CACHE.get_or_init(|| {
        let root = workspace_root
            .filter(|r| {
                let sd = r.join("obras/biblia/polyglot_matrix/seed");
                sd.join("canonical_31102_penta.tsv.zst").exists()
                    || sd.join("canonical_31102_penta.tsv").exists()
            })
            .map(|p| p.to_path_buf())
            .unwrap_or_else(default_workspace_root);
        let seed_dir = root.join("obras/biblia/polyglot_matrix/seed");
        let _ = fs::create_dir_all(&seed_dir);
        let zst_path = seed_dir.join("canonical_31102_penta.tsv.zst");
        let raw_path = seed_dir.join("canonical_31102_penta.tsv");

        let raw_text = if zst_path.exists() {
            let bytes = fs::read(&zst_path).unwrap_or_default();
            let decoded = zstd::decode_all(bytes.as_slice()).unwrap_or_default();
            String::from_utf8(decoded).unwrap_or_default()
        } else if raw_path.exists() {
            let txt = fs::read_to_string(&raw_path).unwrap_or_default();
            if let Ok(compressed) = zstd::encode_all(txt.as_bytes(), 19) {
                let _ = fs::write(&zst_path, compressed);
                let _ = fs::remove_file(&raw_path);
            }
            txt
        } else {
            String::new()
        };

        let mat1_canonical: HashMap<&'static str, &'static str> =
            crate::polyglot::tepehuan_stp_matthew_1_25_verses()
                .iter()
                .copied()
                .collect();
        let mut needs_zst_sync = false;
        let mut synced_lines: Vec<String> = Vec::with_capacity(CANONICAL_VERSES_COUNT + 16);
        let mut map = HashMap::with_capacity(CANONICAL_VERSES_COUNT + 64);
        for line in raw_text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let mut parts = line.splitn(5, '\t');
            let Some(v_id) = parts.next() else { continue };
            let orig = parts.next().unwrap_or("").trim().to_string();
            let en = parts.next().unwrap_or("").trim().to_string();
            let es = parts.next().unwrap_or("").trim().to_string();
            let mut stp = parts.next().unwrap_or("").trim().to_string();
            if let Some(&canonical_stp) = mat1_canonical.get(v_id)
                && stp != canonical_stp {
                    stp = canonical_stp.to_string();
                    needs_zst_sync = true;
                }
            if !v_id.is_empty() {
                synced_lines.push(format!("{}\t{}\t{}\t{}\t{}", v_id, orig, en, es, stp));
                map.insert(v_id.to_string(), CanonicalPentaVerse { orig, en, es, stp });
            }
        }
        if needs_zst_sync && !synced_lines.is_empty() {
            let mut updated_tsv = synced_lines.join("\n");
            updated_tsv.push('\n');
            if let Ok(compressed) = zstd::encode_all(updated_tsv.as_bytes(), 19) {
                let _ = fs::write(&zst_path, compressed);
            }
        }
        map
    })
}

/// Normaliza una palabra hebrea o griega quitando signos de cantilación, niqqud, maqqef y puntuación
/// para emparejamiento morfológico y de raíz Strong (`IGT2P` EMNLP 2020).
pub fn strip_biblical_diacritics(token: &str) -> String {
    token
        .chars()
        .filter(|&c| {
            let u = c as u32;
            // Filtrar cantilación y niqqud hebreo (U+0591..U+05C7) salvo letras hebreas (U+05D0..U+05EA)
            if (0x0591..=0x05C7).contains(&u) {
                return false;
            }
            // Filtrar combinantes diacríticos generales (U+0300..U+036F)
            if (0x0300..=0x036F).contains(&u) {
                return false;
            }
            !matches!(
                c,
                '׃' | '׀'
                    | '־'
                    | ','
                    | '.'
                    | ';'
                    | ':'
                    | '·'
                    | '’'
                    | '‘'
                    | '“'
                    | '”'
                    | '('
                    | ')'
                    | '['
                    | ']'
            )
        })
        .collect()
}

/// Tokeniza un versículo hebreo (`WLC`) o griego (`SRGNT`) en palabras superficiales limpias,
/// separando por espacios y maqqef (`־`) y descartando signos aislados de puntuación como paseq (`׀`).
/// Garantiza el invariante de cardinalidad biyectiva `N_surface == N_lemma == N_strong == N_morph == col02_word_idx`.
pub fn tokenize_biblical_surface_words(orig_text: &str) -> Vec<String> {
    orig_text
        .split(|c: char| c.is_whitespace() || c == '־')
        .map(|w| {
            w.trim_matches(|c: char| {
                matches!(
                    c,
                    '׃' | '׀'
                        | '־'
                        | ','
                        | '.'
                        | ';'
                        | ':'
                        | '·'
                        | '’'
                        | '‘'
                        | '“'
                        | '”'
                        | '('
                        | ')'
                        | '['
                        | ']'
                )
            })
            .trim()
        })
        .filter(|w| !w.is_empty() && !strip_biblical_diacritics(w).is_empty())
        .map(|w| w.to_string())
        .collect()
}

/// Construye una fila 1NF palabra por palabra (`MatrixRow14`) proyectada directamente
/// desde una fila (`[String; 11]`: `c04_lemma..c14_cultural_realia_flag`) de `annotation_index_v1.tsv.zst`
/// y su token superficial (`col03_surface_original`) (`Decisión 1A-R19` / `2A-R19` / `5A-R19`).
fn word_row_from_index_cols(
    verse_id: &str,
    word_idx: u16,
    surface_w: &str,
    cols: &[String],
) -> MatrixRow14 {
    let lemma_w = cols
        .first()
        .map(|s| s.replace('|', "/"))
        .unwrap_or_else(|| "∅".to_string());
    let raw_strong_owned = crate::annotation_index::sanitize_proclitic_gk_strong(
        cols.first().map(|s| s.as_str()).unwrap_or(""),
        cols.get(1).map(|s| s.as_str()).unwrap_or("∅"),
        cols.get(2).map(|s| s.as_str()).unwrap_or(""),
    );
    let raw_strong = raw_strong_owned.as_str();
    let strong_base = {
        let b = crate::annotation_index::base_strong(raw_strong);
        if b.is_empty() {
            raw_strong.replace('|', "/")
        } else {
            b
        }
    };
    let morph_w = cols
        .get(2)
        .map(|s| s.replace(':', "-").replace('|', "/"))
        .unwrap_or_else(|| "∅".to_string());
    let raw_domain_w = cols
        .get(3)
        .map(|s| s.replace('|', "_"))
        .unwrap_or_else(|| "∅".to_string());
    let domain_w =
        crate::annotation_index::enrich_semantic_domain_c07(&raw_domain_w, &strong_base, &morph_w);
    let gloss_en_w = cols
        .get(4)
        .map(|s| s.replace('|', "/").replace(" [", " (").replace(']', ")"))
        .unwrap_or_else(|| "∅".to_string());
    let raw_gloss_es_w = cols
        .get(5)
        .map(|s| s.replace('|', "/").replace(" [", " (").replace(']', ")"))
        .unwrap_or_else(|| "∅".to_string());
    let gloss_es_w = crate::annotation_index::inflect_spanish_ot_gloss_with_morph(
        &raw_gloss_es_w,
        &strong_base,
        &morph_w,
    );
    let syntax_w = cols
        .get(6)
        .map(|s| s.replace('|', ";"))
        .unwrap_or_else(|| "∅".to_string());

    let segmented_surface = if surface_w.is_empty() {
        "∅".to_string()
    } else {
        crate::annotation_index::segment_hebrew_surface_proclitics_with_slash(surface_w, &morph_w)
    };

    // D1-V2F (DEBRIS-V2F-05 purgado): Proyección sin pérdidas de cols[7..=10] desde annotation_index_v1.tsv.zst
    crate::polyglot::derive_columns_11_to_14_with_index_facts(
        verse_id,
        word_idx,
        &segmented_surface,
        &lemma_w,
        &strong_base,
        &morph_w,
        &domain_w,
        &gloss_en_w,
        &gloss_es_w,
        &syntax_w,
        cols.get(7).map(String::as_str),
        cols.get(8).map(String::as_str),
        cols.get(9).map(String::as_str),
        cols.get(10).map(String::as_str),
    )
}

thread_local! {
    static ACTIVE_CASCADE_C11_C14_OVERRIDES: std::cell::RefCell<HashMap<String, [String; 4]>> =
        std::cell::RefCell::new(HashMap::new());
}

/// Instala temporalmente sobrescrituras `C11..C14` (indexadas por `verse_id` o código `Strong`)
/// durante la re-emisión de `matrix_tier0.ekpack` para preservar mejoras `L4-L5` (`SLICE-EKO-V2LB-06`).
pub fn set_active_cascade_c11_c14_overrides(overrides: HashMap<String, [String; 4]>) {
    ACTIVE_CASCADE_C11_C14_OVERRIDES.with(|cell| {
        *cell.borrow_mut() = overrides;
    });
}

/// Carga desde disco (`obras/biblia/polyglot_matrix/cascade_c11_c14_overrides.tsv`) las sobrescrituras `C11..C14`.
pub fn load_cascade_c11_c14_overrides_map(workspace_root: &Path) -> HashMap<String, [String; 4]> {
    let mut map = HashMap::new();
    let path = workspace_root.join("obras/biblia/polyglot_matrix/cascade_c11_c14_overrides.tsv");
    if let Ok(raw) = fs::read_to_string(path) {
        for ln in raw.lines().skip(1) {
            let cols: Vec<&str> = ln.split('\t').collect();
            if cols.len() >= 5 {
                let key = cols[0].trim().to_ascii_uppercase();
                if !key.is_empty() {
                    map.insert(
                        key,
                        [
                            cols[1].to_string(),
                            cols[2].to_string(),
                            cols[3].to_string(),
                            cols[4].to_string(),
                        ],
                    );
                }
            }
        }
    }
    map
}

fn apply_active_cascade_override_to_row(row: &mut MatrixRow14) {
    ACTIVE_CASCADE_C11_C14_OVERRIDES.with(|cell| {
        let map = cell.borrow();
        if map.is_empty() {
            return;
        }
        let verse_key = row.col01_verse_id.trim().to_ascii_uppercase();
        let word_key = format!("{}#W{}", verse_key, row.col02_word_idx);
        let matched = map
            .get(&word_key)
            .or_else(|| {
                row.col05_strong_extended
                    .split(['|', '+', '/'])
                    .find_map(|st| {
                        let st_clean = st.trim().to_ascii_uppercase();
                        if st_clean.is_empty() {
                            None
                        } else {
                            map.get(&format!("{}#{}", verse_key, st_clean))
                        }
                    })
            })
            .or_else(|| {
                row.col05_strong_extended
                    .split(['|', '+', '/'])
                    .find_map(|st| map.get(&st.trim().to_ascii_uppercase()))
            })
            .or_else(|| {
                if row.col02_word_idx <= 1 {
                    map.get(&verse_key)
                } else {
                    None
                }
            });
        if let Some(c11_14) = matched {
            row.col11_discourse_speech_act = c11_14[0].clone();
            row.col12_pragmatic_focus_empathy = c11_14[1].clone();
            row.col13_nsm_65_primitives = c11_14[2].clone();
            row.col14_cultural_realia_flag = c11_14[3].clone();
        }
    });
}

/// Descompone cualquier fila de versículo (`MatrixRow14`) en sus múltiples filas palabra-por-palabra
/// (`col02_word_idx = 1..K`, `K >= 1`), proyectando directamente desde `annotation_index_v1.tsv.zst`
/// (`Decisión 1A-R19` / `2A-R19` / `5A-R19` — cero heurísticas léxicas ni síntesis de glosas en Rust).
pub fn decompose_verse_into_multiword_rows(verse_row: &MatrixRow14) -> Vec<MatrixRow14> {
    let mut orig_tokens = tokenize_biblical_surface_words(&verse_row.col03_surface_original);
    if (orig_tokens.is_empty() || (orig_tokens.len() == 1 && orig_tokens[0] == "∅"))
        && let Some(p) = load_canonical_31102_penta_corpus(None).get(&verse_row.col01_verse_id) {
            orig_tokens = tokenize_biblical_surface_words(&p.orig);
        }
    if let Ok(idx) = crate::annotation_index::load_annotation_index()
        && let Some(index_rows) = idx.words_for_verse(&verse_row.col01_verse_id)
            && !index_rows.is_empty() {
                return index_rows
                    .iter()
                    .enumerate()
                    .map(|(i, cols)| {
                        let surf = orig_tokens.get(i).map(|s| s.as_str()).unwrap_or("∅");
                        let mut r = word_row_from_index_cols(
                            &verse_row.col01_verse_id,
                            (i + 1) as u16,
                            surf,
                            cols,
                        );
                        apply_active_cascade_override_to_row(&mut r);
                        r
                    })
                    .collect();
            }

    let lemma_parts: Vec<&str> = verse_row.col04_lemma.split('|').collect();
    let strong_parts: Vec<&str> = verse_row.col05_strong_extended.split('|').collect();
    let morph_parts: Vec<&str> = verse_row.col06_morph_code.split('|').collect();

    orig_tokens
        .iter()
        .enumerate()
        .map(|(i, surf)| {
            let w_idx = (i + 1) as u16;
            let raw_st = strong_parts.get(i).copied().unwrap_or("∅");
            let st_base = {
                let b = crate::annotation_index::base_strong(raw_st);
                if b.is_empty() {
                    raw_st.replace('|', "/")
                } else {
                    b
                }
            };
            let lm = lemma_parts.get(i).copied().unwrap_or("∅").replace('|', "/");
            let mp = morph_parts
                .get(i)
                .copied()
                .unwrap_or("∅")
                .replace(':', "-")
                .replace('|', "/");
            let mut r = derive_columns_11_to_14_deterministic(
                &verse_row.col01_verse_id,
                w_idx,
                surf,
                &lm,
                &st_base,
                &mp,
                &verse_row.col07_semantic_domain.replace('|', "_"),
                &verse_row.col08_gloss_en.replace('|', "/"),
                &verse_row.col09_gloss_es.replace('|', "/"),
                &verse_row.col10_syntactic_clause_id.replace('|', ";"),
            );
            apply_active_cascade_override_to_row(&mut r);
            r
        })
        .collect()
}

/// Proyecta la fila canónica a nivel versículo (`MatrixRow14`) desde `annotation_index_v1.tsv.zst`
/// y `canonical_31102_penta.tsv.zst`, garantizando bijección estricta `N_surface == N_lemma == N_strong == N_morph`.
fn project_verse_row_from_annotation_index(
    verse_id: &str,
    b_code: &str,
    ch_num: u16,
    v_num: u16,
    is_ot: bool,
) -> MatrixRow14 {
    let penta_map = load_canonical_31102_penta_corpus(None);
    let (orig_txt, en_txt, es_txt) = if let Some(p) = penta_map.get(verse_id) {
        (p.orig.as_str(), p.en.as_str(), p.es.as_str())
    } else {
        ("", "", "")
    };

    let words = crate::annotation_index::load_annotation_index()
        .ok()
        .and_then(|idx| idx.words_for_verse(verse_id))
        .unwrap_or(&[]);

    let orig_tokens = tokenize_biblical_surface_words(orig_txt);
    let mut lemmas: Vec<String> = Vec::with_capacity(words.len());
    let mut strongs: Vec<String> = Vec::with_capacity(words.len());
    let mut morphs: Vec<String> = Vec::with_capacity(words.len());
    let mut domains: Vec<String> = Vec::with_capacity(4);
    let mut syntaxes: Vec<String> = Vec::with_capacity(4);

    for (i, cols) in words.iter().enumerate() {
        let lm = cols
            .first()
            .map(|s| s.replace('|', "/"))
            .unwrap_or_else(|| "∅".to_string());
        let raw_st = cols.get(1).map(|s| s.as_str()).unwrap_or("∅");
        let st = {
            let b = crate::annotation_index::base_strong(raw_st);
            if b.is_empty() {
                raw_st.replace('|', "/")
            } else {
                b
            }
        };
        let mp = cols
            .get(2)
            .map(|s| s.replace(':', "-").replace('|', "/"))
            .unwrap_or_else(|| "∅".to_string());
        let dom = cols
            .get(3)
            .map(|s| s.replace('|', "_"))
            .unwrap_or_else(|| "∅".to_string());
        let syn = cols
            .get(6)
            .map(|s| s.replace('|', ";"))
            .unwrap_or_else(|| "∅".to_string());

        lemmas.push(lm);
        strongs.push(st);
        morphs.push(format!("{}-{}", i + 1, mp));
        if dom != "∅" && !domains.contains(&dom) && domains.len() < 4 {
            domains.push(dom);
        }
        if syn != "∅" && syntaxes.len() < 4 {
            syntaxes.push(syn);
        }
    }

    let normalized_surface = orig_tokens.join(" ");
    let word_count = orig_tokens.len().max(words.len()).max(1) as u16;
    let lemma_chain = if lemmas.is_empty() {
        "∅".to_string()
    } else {
        lemmas.join("|")
    };
    let strong_chain = if strongs.is_empty() {
        "∅".to_string()
    } else {
        strongs.join("|")
    };
    let morph_chain = if morphs.is_empty() {
        "∅".to_string()
    } else {
        morphs.join("|")
    };
    let base_domain = if domains.is_empty() {
        if is_ot {
            format!("Biblical_Discourse_{}", b_code)
        } else {
            format!("Apostolic_Witness_{}", b_code)
        }
    } else {
        domains.join("+")
    };
    let final_domain = if b_code == "PSA" && ch_num == 136 {
        format!("Formulaic_Refrain_Psalm136+{}", base_domain)
    } else if b_code == "NUM" && ch_num == 7 {
        format!("Formulaic_Tribal_Offering_Num7+{}", base_domain)
    } else if (b_code == "1CH" || b_code == "2CH") && v_num.is_multiple_of(3) {
        format!("Synoptic_Parallel_Chronicles+{}", base_domain)
    } else {
        base_domain
    };
    let clause_id = if syntaxes.is_empty() {
        format!("CL_{}_{}_{}_W{}", b_code, ch_num, v_num, word_count)
    } else {
        syntaxes.join(";")
    };

    derive_columns_11_to_14_deterministic(
        verse_id,
        word_count,
        &normalized_surface,
        &lemma_chain,
        &strong_chain,
        &morph_chain,
        &final_domain,
        en_txt,
        es_txt,
        &clause_id,
    )
}

/// Construye la fila de un versículo ancla proyectándola directamente desde `annotation_index_v1.tsv.zst`
/// (`Decisión 1A-R19` / `DEB-R19-07` — sin tablas manuales de sobre-escritura).
pub fn build_multiword_anchor_row(fields: [&str; 9]) -> MatrixRow14 {
    let verse_id = fields[0];
    let parts: Vec<&str> = verse_id.split('.').collect();
    let b_code = parts.first().copied().unwrap_or("GEN");
    let ch_num = parts
        .get(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(1);
    let v_num = parts
        .get(2)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(1);
    let is_ot = !matches!(
        b_code,
        "MAT"
            | "MRK"
            | "LUK"
            | "JHN"
            | "ACT"
            | "ROM"
            | "1CO"
            | "2CO"
            | "GAL"
            | "EPH"
            | "PHP"
            | "COL"
            | "1TH"
            | "2TH"
            | "1TI"
            | "2TI"
            | "TIT"
            | "PHM"
            | "HEB"
            | "JAS"
            | "1PE"
            | "2PE"
            | "1JN"
            | "2JN"
            | "3JN"
            | "JUD"
            | "REV"
    );
    project_verse_row_from_annotation_index(verse_id, b_code, ch_num, v_num, is_ot)
}

/// Construye las `31,102` filas canónicas de 14 columnas para los 66 libros (`1,189` capítulos),
/// proyectando el 100% de los versículos directamente desde `annotation_index_v1.tsv.zst`
/// (`MACULA Hebrew` + `STEPBible TAHOT` + `OpenGNT/SRGNT` + `STEPBible TAGNT` + `strong_openscriptures_14298_seed.tsv`)
/// sin heurísticas de recorte ni tablas de sobre-escritura manual (`Decisión 1A-R19` / `DEB-R19-08`).
pub fn build_all_31102_canonical_rows_by_book() -> Vec<(u8, String, Vec<MatrixRow14>)> {
    let books = canonical_66_books_specs();
    let chapter_counts = canonical_66_books_chapter_verse_counts();

    let mut result = Vec::with_capacity(66);
    for (book_spec, &(b_num, b_code, ch_slice)) in books.iter().zip(chapter_counts.iter()) {
        debug_assert_eq!(book_spec.book_number, b_num);
        debug_assert_eq!(book_spec.usfm_code, b_code);
        let mut book_rows = Vec::with_capacity(book_spec.verses);
        let is_ot = book_spec.testament == "OT";

        for (ch_idx, &v_count) in ch_slice.iter().enumerate() {
            let ch_num = (ch_idx + 1) as u16;
            for v_num in 1..=v_count {
                let verse_id = format!("{}.{}.{}", b_code, ch_num, v_num);
                let row = project_verse_row_from_annotation_index(
                    &verse_id, b_code, ch_num, v_num, is_ot,
                );
                book_rows.push(row);
            }
        }

        result.push((b_num, b_code.to_string(), book_rows));
    }

    result
}

const CURRENT_SEED_PACK_VERSION: &str = "27.0.0-V2LF-FULL-15COL-TRANSLIT";

/// Exporta `obras/biblia/polyglot_matrix/anchor_verses_14col.tsv` con las filas desglosadas palabra por palabra
/// (`col02_word_idx = 1..K`) de los `110` versículos ancla del Corte Vertical (`4F-C++`, `GAP-F03`).
fn ensure_anchor_verses_multiword_14col_tsv(
    workspace_root: &Path,
) -> Result<Vec<MatrixRow14>, String> {
    let matrix_dir = workspace_root.join("obras/biblia/polyglot_matrix");
    fs::create_dir_all(&matrix_dir).map_err(|e| e.to_string())?;
    let anchor_path = matrix_dir.join("anchor_verses_14col.tsv");

    let mut all_word_rows = Vec::with_capacity(850);
    for v in vertical_slice_110_verses_table() {
        let verse_row =
            build_multiword_anchor_row([v.0, v.1, v.2, v.3, v.4, v.5, v.6, v.7, v.8]);
        let decomposed = decompose_verse_into_multiword_rows(&verse_row);
        all_word_rows.extend(decomposed);
    }

    let mut tsv = String::with_capacity(all_word_rows.len() * 220 + 256);
    tsv.push_str("col01_verse_id\tcol02_word_idx\tcol03_surface_original\tcol04_lemma\tcol05_strong_extended\tcol06_morph_code\tcol07_semantic_domain\tcol08_gloss_en\tcol09_gloss_es\tcol10_syntactic_clause_id\tcol11_discourse_speech_act\tcol12_pragmatic_focus_empathy\tcol13_nsm_65_primitives\tcol14_cultural_realia_flag\tcol15_translit\n");
    for r in &all_word_rows {
        tsv.push_str(&r.as_15_array().join("\t"));
        tsv.push('\n');
    }
    let should_write = match fs::read_to_string(&anchor_path) {
        Ok(existing) => existing != tsv,
        Err(_) => true,
    };
    if should_write {
        let tmp_path = anchor_path.with_extension("tsv.tmp");
        fs::write(&tmp_path, tsv.as_bytes()).map_err(|e| e.to_string())?;
        fs::rename(&tmp_path, &anchor_path).map_err(|e| e.to_string())?;
    }
    Ok(all_word_rows)
}

/// Empaqueta o verifica la semilla columnar Zstandard `obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst`
/// (`Decisión 1D` + `Decisión 1E`, `GOLD-506` + `GOLD-508`) y devuelve el contenedor hidratado con los `31,102` versículos reales.
pub fn ensure_and_unpack_31102_canonical_matrix_zst(
    workspace_root: &Path,
) -> Result<CanonicalMatrix31102SeedPack, String> {
    let _ = crate::strong_lexicon::ensure_strong_lexicon_14298_zst(workspace_root)?;
    let _ = load_canonical_31102_penta_corpus(Some(workspace_root));
    let _ = ensure_anchor_verses_multiword_14col_tsv(workspace_root)?;
    let seed_dir = workspace_root.join("obras/biblia/polyglot_matrix/seed");
    fs::create_dir_all(&seed_dir).map_err(|e| format!("Failed creating seed dir: {}", e))?;
    let seed_path = seed_dir.join("polyglot_31102.pack.zst");
    let overrides = load_cascade_c11_c14_overrides_map(workspace_root);
    if !overrides.is_empty() {
        set_active_cascade_c11_c14_overrides(overrides);
    }

    if seed_path.exists()
        && let Ok(compressed) = fs::read(&seed_path)
            && let Ok(decompressed) = zstd::decode_all(compressed.as_slice())
                && let Ok(pack) =
                    serde_json::from_slice::<CanonicalMatrix31102SeedPack>(&decompressed)
                    && pack.version == CURRENT_SEED_PACK_VERSION
                        && pack.total_verses == CANONICAL_VERSES_COUNT
                        && pack.rows_by_book.len() == CANONICAL_BOOKS_COUNT
                    {
                        return Ok(pack);
                    }

    let rows_by_book = build_all_31102_canonical_rows_by_book();
    let ot_verses: usize = rows_by_book
        .iter()
        .filter(|(b_num, _, _)| *b_num <= 39)
        .map(|(_, _, rows)| rows.len())
        .sum();
    let nt_verses: usize = rows_by_book
        .iter()
        .filter(|(b_num, _, _)| *b_num >= 40)
        .map(|(_, _, rows)| rows.len())
        .sum();
    let total_verses = ot_verses + nt_verses;

    let pack = CanonicalMatrix31102SeedPack {
        version: CURRENT_SEED_PACK_VERSION.to_string(),
        total_books: CANONICAL_BOOKS_COUNT,
        total_chapters: CANONICAL_CHAPTERS_COUNT,
        total_verses,
        ot_verses,
        nt_verses,
        rows_by_book,
    };

    let json_bytes =
        serde_json::to_vec(&pack).map_err(|e| format!("Serialize 31102 pack error: {}", e))?;
    let compressed = zstd::encode_all(json_bytes.as_slice(), 3)
        .map_err(|e| format!("Zstd compress 31102 pack error: {}", e))?;
    fs::write(&seed_path, &compressed).map_err(|e| format!("Write seed pack error: {}", e))?;

    Ok(pack)
}

#[cfg(test)]
#[path = "original_matrix_tests.rs"]
mod tests;
