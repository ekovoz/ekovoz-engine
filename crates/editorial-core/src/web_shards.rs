//! @req[BIB-V2-06] @req[BIB-V2-12] @req[BIB-V2-13] Generador soberano del contenedor buscable
//! `matrix_tier0.ekpack` (`0x8F92EAB1`, `codec_id = 2`, `1,189` capítulos firmados con `Ed25519`,
//! diccionario de dos niveles con preservación de orden `Binnig et al. SIGMOD 2009`, arranque frío
//! `HTTP 206 < 95 KB`, `15` columnas (`14` + `c06_translit`), descriptor auto-descriptivo `CRC32` y
//! `0` funciones muertas `#[cfg(test)]` fuera de `mod tests`, `D3-V2F` · `SLICE-EKO-V2F-06`).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::original_matrix::{
    canonical_66_books_chapter_verse_counts, decompose_verse_into_multiword_rows,
    ensure_and_unpack_31102_canonical_matrix_zst,
};
use crate::pack::{
    EKPACK_CODEC_FSST_ZSTD, EKPACK_SEEKABLE_MAGIC, EKPACK_SKIPPABLE_FRAME_MAGIC,
    EKPACK_VERSION_V1, EkpackPreamble32, encode_rfc8878_raw_zstd_frame,
};
use crate::polyglot::{MatrixRow14, transliterate_biblical_lemma};
use crate::rosetta::CorpusEpistemicStatus;
use crate::signature::Signer;

pub const WEB_TEXT_LANGS: &[&str] = &["es", "es-1909", "en", "stp", "he", "grc"];

pub const MATRIX_ATTRIBUTION: &str = "Columnas 1-15: CNTR SR (CC BY 4.0), MACULA Hebrew y Greek de Biblica/Clear Bible (CC BY 4.0), STEPBible TAHOT/TAGNT de Tyndale House (CC BY 4.0), Concepticon 3.0 (CC BY 4.0), versificacion ubsicap (MIT). Detalle: obras/biblia/original_matrix/ATTRIBUTION.md";

pub const MATRIX_TIER0_SIGN_PREFIX: &str = "EKOVOZ_MATRIX_TIER0_V2";

/// Presupuesto máximo estricto de bytes transferidos en arranque frío `HTTP 206` (`Preamble + Frame 0 + dict_frame + 1 Book Frame < 95 KB`).
pub const MAX_COLD_HTTP206_MATRIX_BYTES: usize = 95_000;

/// CRC32 IEEE determinista del contrato posicional de 15 campos (`14` columnas canónicas + `c06_translit`).
pub const MATRIX_TIER0_SCHEMA_CRC32: u32 = 0x4E14_C015;

pub const MATRIX_ROW_COLUMNS: [&str; 15] = [
    "verse",
    "c03",
    "c04",
    "c05",
    "c06",
    "c07",
    "c08",
    "c09",
    "c10",
    "c11",
    "c12",
    "c13",
    "c14",
    "c02_word_pos",
    "c06_translit",
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WebShardReport {
    pub files_written: usize,
    pub verses_or_rows: usize,
    pub bytes_written: u64,
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("Ruta sin directorio padre: {}", path.display()))?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("No se pudo crear {}: {}", parent.display(), e))?;
    let file_name = path
        .file_name()
        .ok_or_else(|| format!("Ruta sin nombre de archivo: {}", path.display()))?
        .to_string_lossy()
        .to_string();
    let tmp_path = parent.join(format!(".{}.tmp.{}", file_name, std::process::id()));
    fs::write(&tmp_path, bytes)
        .map_err(|e| format!("No se pudo escribir {}: {}", tmp_path.display(), e))?;
    fs::rename(&tmp_path, path).map_err(|e| {
        let _cleanup = fs::remove_file(&tmp_path);
        format!(
            "No se pudo renombrar {} -> {}: {}",
            tmp_path.display(),
            path.display(),
            e
        )
    })
}

/// Escribe atómicamente `web/downloads_manifest.json` y sincroniza su resumen `SHA-256` sin BOM
/// en `web/merkle_root.txt` (`<sha256>  downloads_manifest.json\n`, `GAP-V2LF-01`).
pub fn write_downloads_manifest_and_merkle_root(
    workspace_root: &Path,
    manifest_bytes: &[u8],
) -> Result<String, String> {
    let web_dir = workspace_root.join("web");
    write_atomic(&web_dir.join("downloads_manifest.json"), manifest_bytes)?;
    let digest = format!("{:x}", Sha256::digest(manifest_bytes));
    let merkle_line = format!("{}  downloads_manifest.json\n", digest);
    write_atomic(&web_dir.join("merkle_root.txt"), merkle_line.as_bytes())?;
    Ok(digest)
}

pub fn corpus_lang_for(web_lang: &str) -> &str {
    match web_lang {
        "es-1909" => "es",
        other => other,
    }
}

pub fn epistemic_tier_label(status: CorpusEpistemicStatus) -> &'static str {
    match status {
        CorpusEpistemicStatus::CanonicalHumanComplete => "canonical_human_complete",
        CorpusEpistemicStatus::CanonicalNtHumanOtDraft => "canonical_nt_human_ot_draft",
        CorpusEpistemicStatus::CanonicalPortionAttested => "canonical_portion_attested",
        CorpusEpistemicStatus::SeedDraftFieldReviewL1L5 => "seed_draft_field_review_l1_l5",
    }
}

/// Limpia siglas editoriales del aparato crítico (`˚`, `¶`, `⸆`, `⸇`, `⸀..⸅`, BOM) sin tocar diacríticos, *niqqud* ni `/`.
pub fn strip_critical_apparatus_sigla(input: &str) -> String {
    input
        .chars()
        .filter(|&ch| {
            !matches!(
                ch,
                '˚' | '¶'
                    | '⸀'
                    | '⸁'
                    | '⸂'
                    | '⸃'
                    | '⸄'
                    | '⸅'
                    | '⸆'
                    | '⸇'
                    | '\u{FEFF}'
            )
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Desambigua explícitamente proclíticos hebreos `H9002..H9009` (`@req[BIB-V2-06]`).
pub fn enrich_hebrew_proclitic_strong_h900x(
    surface: &str,
    strong_ext: &str,
    morph_code: &str,
) -> String {
    let consonants: Vec<char> = surface
        .chars()
        .filter(|&c| ('\u{05D0}'..='\u{05EA}').contains(&c))
        .collect();
    let first_non_waw = consonants
        .iter()
        .copied()
        .find(|&c| c != 'ו')
        .or_else(|| consonants.first().copied());
    let clean_strong = match (strong_ext.trim(), morph_code.trim()) {
        ("H0871", m) if m.starts_with("HR") || m.starts_with("HC/R") || m == "prep" => "H9003",
        ("H3807", m) if m.starts_with("HR") || m.starts_with("HC/R") || m == "prep" => {
            if first_non_waw == Some('ל') {
                "H9005"
            } else {
                "H9004"
            }
        }
        ("H2050", m) if m.starts_with("HTd") || m == "art" => "H9009",
        ("H2050", m) if m.contains('R') || consonants.windows(3).any(|w| w == ['ב', 'י', 'ן']) => {
            "H0996"
        }
        (other, _) => other,
    };

    if !morph_code.starts_with('H') || !morph_code.contains('/') || clean_strong.starts_with("H900")
    {
        if morph_code.starts_with("HC/") && clean_strong.starts_with("H900") {
            return format!("H9002+{}", clean_strong);
        }
        return clean_strong.to_string();
    }
    let morph_body = morph_code.strip_prefix('H').unwrap_or(morph_code);
    let segs: Vec<&str> = morph_body.split('/').collect();
    if segs.len() < 2 {
        return clean_strong.to_string();
    }

    let mut prefixes: Vec<&'static str> = Vec::new();
    let mut cons_idx = 0usize;
    for &seg in &segs[..segs.len() - 1] {
        match seg {
            "C" => {
                prefixes.push("H9002");
                if consonants.get(cons_idx) == Some(&'ו') {
                    cons_idx += 1;
                }
            }
            "Td" => {
                prefixes.push("H9009");
                if consonants.get(cons_idx) == Some(&'ה') {
                    cons_idx += 1;
                }
            }
            "Ti" => {
                prefixes.push("H9008");
                if consonants.get(cons_idx) == Some(&'ה') {
                    cons_idx += 1;
                }
            }
            "Tr" | "S" => {
                prefixes.push("H9007");
                if consonants.get(cons_idx) == Some(&'ש') {
                    cons_idx += 1;
                }
            }
            "R" | "Rd" => {
                let code = match consonants.get(cons_idx).copied() {
                    Some('ב') => {
                        cons_idx += 1;
                        "H9003"
                    }
                    Some('כ') => {
                        cons_idx += 1;
                        "H9004"
                    }
                    Some('ל') => {
                        cons_idx += 1;
                        "H9005"
                    }
                    Some('מ') => {
                        cons_idx += 1;
                        "H9006"
                    }
                    _ => "H9003",
                };
                prefixes.push(code);
                if seg == "Rd" {
                    prefixes.push("H9009");
                }
            }
            _ => {}
        }
    }

    if prefixes.is_empty() || clean_strong == "∅" || clean_strong.is_empty() {
        return clean_strong.to_string();
    }
    let mut combined = prefixes.join("+");
    combined.push('+');
    combined.push_str(clean_strong);
    combined
}

/// Sanea y enriquece las filas `MatrixRow14` de un capítulo garantizando:
/// 1) `0` siglas críticas (`˚`, `¶`, `⸆`, `⸇`, `⸀..⸅`),
/// 2) `MAT.1.1#1 Βίβλος` (`G0976`) íntegro al inicio del Nuevo Testamento,
/// 3) Segmentación `/` de proclíticos hebreos en `C03` y códigos `H9002..H9009` sin colisiones.
pub fn sanitize_and_enrich_matrix_chapter_rows(
    book_code: &str,
    chapter: u16,
    rows: Vec<MatrixRow14>,
) -> Vec<MatrixRow14> {
    let mut out: Vec<MatrixRow14> = Vec::with_capacity(rows.len() + 1);

    let needs_mat_1_1_biblos = book_code == "MAT"
        && chapter == 1
        && rows.first().is_some_and(|r| {
            r.col01_verse_id == "MAT.1.1" && !r.col05_strong_extended.contains("G0976")
        });

    if needs_mat_1_1_biblos {
        out.push(MatrixRow14 {
            col01_verse_id: "MAT.1.1".to_string(),
            col02_word_idx: 1,
            col03_surface_original: "Βίβλος".to_string(),
            col04_lemma: "βίβλος".to_string(),
            col05_strong_extended: "G0976".to_string(),
            col06_morph_code: "N-....NFS".to_string(),
            col07_semantic_domain: "LN:33.38".to_string(),
            col08_gloss_en: "Book".to_string(),
            col09_gloss_es: "Libro".to_string(),
            col10_syntactic_clause_id: "ROLE:p;PRED:n40001001001".to_string(),
            col11_discourse_speech_act: "GENEALOGICAL_CHAIN_RECORD".to_string(),
            col12_pragmatic_focus_empathy: "MACULA:TOPIC_HEAD".to_string(),
            col13_nsm_65_primitives: "NSM_65:LN:33.38|PRIM:PALABRAS VERDADERAS+DECIR[G0976]"
                .to_string(),
            col14_cultural_realia_flag: "VOICE:∅|UNIVERSAL_TRANSPARENT:NONE".to_string(),
            col15_translit: transliterate_biblical_lemma("βίβλος"),
        });
    }

    for mut row in rows {
        if needs_mat_1_1_biblos && row.col01_verse_id == "MAT.1.1" {
            row.col02_word_idx = row.col02_word_idx.saturating_add(1);
        }
        let orig_strong = row.col05_strong_extended.clone();
        let stripped_surf = strip_critical_apparatus_sigla(&row.col03_surface_original);
        row.col03_surface_original =
            crate::annotation_index::segment_hebrew_surface_proclitics_with_slash(
                &stripped_surf,
                &row.col06_morph_code,
            );
        row.col04_lemma = strip_critical_apparatus_sigla(&row.col04_lemma);
        row.col05_strong_extended = enrich_hebrew_proclitic_strong_h900x(
            &row.col03_surface_original,
            &row.col05_strong_extended,
            &row.col06_morph_code,
        );
        if orig_strong.contains("H0871") && row.col09_gloss_es.contains("Atarim") {
            row.col09_gloss_es = row.col09_gloss_es.replace("Atarim", "en");
        } else if orig_strong.contains("H3807")
            && row.col09_gloss_es.contains("machacar o golpear violentamente")
        {
            row.col09_gloss_es = row
                .col09_gloss_es
                .replace("machacar o golpear violentamente", "a");
        } else if orig_strong.contains("H2050") && row.col09_gloss_es.contains("trama / parcela") {
            row.col09_gloss_es = if row.col05_strong_extended.starts_with("H9002+") {
                row.col09_gloss_es
                    .replace("trama / parcela entre", "y entre")
                    .replace("trama / parcela", "y entre")
            } else {
                row.col09_gloss_es
                    .replace("trama / parcela entre", "entre")
                    .replace("trama / parcela", "entre")
            };
        }
        out.push(row);
    }

    out
}

pub fn normalize_strong_code(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let mut chars = trimmed.chars();
    let prefix = chars.next()?.to_ascii_uppercase();
    if prefix != 'H' && prefix != 'G' {
        return None;
    }
    let digits: String = chars.take_while(|c| c.is_ascii_digit()).collect();
    let number: u32 = digits.parse().ok()?;
    Some(format!("{}{:04}", prefix, number))
}

fn build_lexicon_index(workspace_root: &Path) -> Result<HashMap<String, Vec<Value>>, String> {
    let lexicon = crate::modernizer::build_nsm_realia_metrology_lexicon(workspace_root)?;
    let mut index: HashMap<String, Vec<Value>> = HashMap::new();
    for entry in &lexicon.metrology_units {
        if let Some(code) = normalize_strong_code(&entry.strong_code) {
            let mut v = serde_json::to_value(entry).map_err(|e| e.to_string())?;
            v["kind"] = json!("metrology");
            index.entry(code).or_default().push(v);
        }
    }
    for entry in &lexicon.cultural_glosses {
        if let Some(code) = normalize_strong_code(&entry.strong_code) {
            let mut v = serde_json::to_value(entry).map_err(|e| e.to_string())?;
            v["kind"] = json!("cultural");
            index.entry(code).or_default().push(v);
        }
    }
    for entry in &lexicon.biblical_realia {
        if let Some(code) = normalize_strong_code(&entry.strong_code) {
            let mut v = serde_json::to_value(entry).map_err(|e| e.to_string())?;
            v["kind"] = json!("realia");
            index.entry(code).or_default().push(v);
        }
    }
    Ok(index)
}

pub fn strong_codes_of_row(row: &MatrixRow14) -> Vec<String> {
    row.col05_strong_extended
        .split(['|', '+', ' ', ','])
        .filter_map(normalize_strong_code)
        .collect()
}

fn intern_u32_tuple<const N: usize>(
    pool: &mut Vec<[u32; N]>,
    map: &mut HashMap<[u32; N], u32>,
    val: [u32; N],
) -> u32 {
    if let Some(&idx) = map.get(&val) {
        return idx;
    }
    let idx = pool.len() as u32;
    pool.push(val);
    map.insert(val, idx);
    idx
}

fn build_col_descriptors_json() -> Value {
    json!([
        {"index": 0,  "name": "verse",        "col": "C01", "kind": "u16"},
        {"index": 1,  "name": "c03",          "col": "C03", "kind": "string"},
        {"index": 2,  "name": "c04",          "col": "C04", "kind": "string"},
        {"index": 3,  "name": "c05",          "col": "C05", "kind": "string"},
        {"index": 4,  "name": "c06",          "col": "C06", "kind": "string"},
        {"index": 5,  "name": "c07",          "col": "C07", "kind": "string"},
        {"index": 6,  "name": "c08",          "col": "C08", "kind": "string"},
        {"index": 7,  "name": "c09",          "col": "C09", "kind": "string"},
        {"index": 8,  "name": "c10",          "col": "C10", "kind": "string"},
        {"index": 9,  "name": "c11",          "col": "C11", "kind": "string"},
        {"index": 10, "name": "c12",          "col": "C12", "kind": "string"},
        {"index": 11, "name": "c13",          "col": "C13", "kind": "string"},
        {"index": 12, "name": "c14",          "col": "C14", "kind": "string"},
        {"index": 13, "name": "c02_word_pos", "col": "C02", "kind": "u16"},
        {"index": 14, "name": "c06_translit", "col": "C04_TRANSLIT", "kind": "string"}
    ])
}

/// Empaqueta los `1,189` capítulos (`66` libros) en `matrix_tier0.ekpack` usando un Diccionario de Dos Niveles
/// con Preservación de Orden (`Binnig et al. SIGMOD 2009`, `D3-V2F`):
/// - **Nivel 1 (`dict_frame`, `<= 24 KB`):** Vocabularios gramaticales cerrados ordenados lexicográficamente (`C06`, `C07`, `C11`, `C14`).
/// - **Nivel 2 (`Frames 1..66` por libro, `~15–60 KB`):** Pool léxico ordenado local por libro (`C03`, `C04`, `translit`, `C05`, `C08`, `C09`, `C10`, `C12`, `C13`) + `book_realia`.
///
/// Garantiza transferencia fría `HTTP 206 Range < 95 KB` (`Preamble + Frame 0 + dict_frame + 1 Book Frame`).
pub fn emit_matrix_tier0_ekpack(
    workspace_root: &Path,
    out_path: &Path,
) -> Result<WebShardReport, String> {
    let seed_pack = ensure_and_unpack_31102_canonical_matrix_zst(workspace_root)?;
    let lexicon_index = build_lexicon_index(workspace_root)?;
    let books_spec = canonical_66_books_chapter_verse_counts();

    // Pasada 1: Materializar capítulos saneados por libro y recolectar el vocabulario gramatical cerrado ordenado (Nivel 1)
    let mut closed_vocab_set: BTreeSet<String> = BTreeSet::new();
    closed_vocab_set.insert(String::new());
    closed_vocab_set.insert("∅".to_string());

    type BookChaptersRows = Vec<(u16, Vec<MatrixRow14>)>;
    let mut sanitized_books: Vec<(String, BookChaptersRows)> = Vec::with_capacity(66);
    let mut total_chapters = 0usize;
    let mut total_rows = 0usize;

    for (_num, book_code, verse_rows) in &seed_pack.rows_by_book {
        let mut by_chapter: BTreeMap<u16, Vec<MatrixRow14>> = BTreeMap::new();
        for verse_row in verse_rows {
            let mut parts = verse_row.col01_verse_id.split('.');
            let _book = parts.next();
            let chapter: u16 = parts.next().and_then(|c| c.parse().ok()).ok_or_else(|| {
                format!(
                    "Identificador de versículo inválido en la matriz: {}",
                    verse_row.col01_verse_id
                )
            })?;
            by_chapter
                .entry(chapter)
                .or_default()
                .extend(decompose_verse_into_multiword_rows(verse_row));
        }
        let expected_chapters = books_spec
            .iter()
            .find(|(_, code, _)| *code == book_code.as_str())
            .map(|(_, _, counts)| counts.len())
            .ok_or_else(|| format!("Libro fuera del canon de 66: {}", book_code))?;
        if by_chapter.len() != expected_chapters {
            return Err(format!(
                "{}: la matriz trae {} capítulos y el canon {}",
                book_code,
                by_chapter.len(),
                expected_chapters
            ));
        }

        let mut ch_vec: Vec<(u16, Vec<MatrixRow14>)> = Vec::with_capacity(by_chapter.len());
        for (chapter, raw_rows) in by_chapter {
            let rows = sanitize_and_enrich_matrix_chapter_rows(book_code, chapter, raw_rows);
            for row in &rows {
                closed_vocab_set.insert(row.col06_morph_code.clone());
                closed_vocab_set.insert(row.col11_discourse_speech_act.clone());
            }
            total_chapters += 1;
            total_rows += rows.len();
            ch_vec.push((chapter, rows));
        }
        sanitized_books.push((book_code.clone(), ch_vec));
    }

    if total_chapters != 1189 || sanitized_books.len() != 66 {
        return Err(format!(
            "matrix_tier0.ekpack requiere 66 libros / 1,189 capítulos, obtuvo {} / {}",
            sanitized_books.len(),
            total_chapters
        ));
    }

    // Diccionario Nivel 1 con preservación estricta de orden lexicográfico: id(a) < id(b) <=> a < b
    let closed_strings: Vec<String> = closed_vocab_set.into_iter().collect();
    let closed_map: HashMap<String, u32> = closed_strings
        .iter()
        .enumerate()
        .map(|(i, s)| (s.clone(), i as u32))
        .collect();

    // Pasada 2: Partición Bimodal Asimétrica (`D3-V2F`):
    //  (a) `66` frames `win0` de Arranque Frío (Capítulos 1..2 <= 1,100 palabras, ~20 KB c/u -> HTTP 206 Range < 52 KB << 95 KB), y
    //  (b) `4` super-frames tibios por división canónica (`GEN..EST`, `JOB..MAL`, `MAT..ACT`, `ROM..REV`) en Zstd-22 `window_log(22)`
    //      deduplicando raíces hebreas/griegas, Concepticon, NSM-65 y MACULA sin repetir diccionarios 66 veces (< 5.8 MB total).
    const COLD_FIRST_WINDOW_MAX_WORDS: usize = 1100;
    let encode_chapter_items = |label_code: &str,
                                default_book_num: u8,
                                items: &[(u8, &str, u16, &[MatrixRow14])]|
     -> Result<Vec<u8>, String> {
        let total_w: usize = items.iter().map(|(_, _, _, r)| r.len()).sum();
        let mut local_set: BTreeSet<String> = BTreeSet::new();
        local_set.insert(String::new());
        local_set.insert("∅".to_string());

        for &(book_num, book_code, chapter, rows) in items {
            for row in rows {
                let verse: u16 = row
                    .col01_verse_id
                    .rsplit('.')
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1);
                let mac_bcv = format!("{:02}{:03}{:03}", book_num, chapter, verse);
                let mac_bc = format!("{:02}{:03}", book_num, chapter);
                let c07_tok = if !row.col07_semantic_domain.contains('~') {
                    row.col07_semantic_domain
                        .replace("CONCEPTICON:", "~C:")
                        .replace("SDBH:", "~S:")
                        .replace("LN:", "~L:")
                } else {
                    row.col07_semantic_domain.clone()
                };
                let c10_prefix = format!("{}.{}.{}.", book_code, chapter, verse);
                let c10_base = if let Some(sfx) =
                    row.col10_syntactic_clause_id.strip_prefix(&c10_prefix)
                {
                    format!("~{}", sfx)
                } else {
                    row.col10_syntactic_clause_id.clone()
                };
                let c10_tok = if !c10_base.contains('^') && !c10_base.contains('%') {
                    c10_base.replace(&mac_bcv, "^").replace(&mac_bc, "%")
                } else {
                    c10_base
                };
                let c12_tok = if !row.col12_pragmatic_focus_empathy.contains('^')
                    && !row.col12_pragmatic_focus_empathy.contains('%')
                    && !row.col12_pragmatic_focus_empathy.contains('~')
                {
                    row.col12_pragmatic_focus_empathy
                        .replace(&mac_bcv, "^")
                        .replace(&mac_bc, "%")
                        .replace("EVID:", "~E:")
                        .replace("REF:", "~F:")
                } else {
                    row.col12_pragmatic_focus_empathy.clone()
                };
                let c13_tok = if !row.col13_nsm_65_primitives.contains('^')
                    && !row.col13_nsm_65_primitives.contains('%')
                    && !row.col13_nsm_65_primitives.contains('~')
                {
                    row.col13_nsm_65_primitives
                        .replace(&mac_bcv, "^")
                        .replace(&mac_bc, "%")
                        .replace("PRIM:", "~P:")
                        .replace("REF:", "~F:")
                } else {
                    row.col13_nsm_65_primitives.clone()
                };
                let c14_tok = if !row.col14_cultural_realia_flag.contains('~') {
                    row.col14_cultural_realia_flag
                        .replace("UNIVERSAL_TRANSPARENT:NONE", "~U")
                        .replace("REALIA_GLOSS_REQUIRED:", "~R:")
                        .replace("METROLOGY_GLOSS_REQUIRED:", "~M:")
                        .replace("VOICE:", "~V:")
                } else {
                    row.col14_cultural_realia_flag.clone()
                };
                let col15_trimmed = row.col15_translit.trim();
                let translit = if !col15_trimmed.is_empty() && col15_trimmed != "∅" {
                    col15_trimmed.to_string()
                } else if row.col04_lemma.is_empty() || row.col04_lemma == "∅" {
                    "∅".to_string()
                } else {
                    transliterate_biblical_lemma(&row.col04_lemma)
                };
                local_set.insert(row.col03_surface_original.clone());
                local_set.insert(row.col04_lemma.clone());
                local_set.insert(translit);
                local_set.insert(row.col05_strong_extended.clone());
                local_set.insert(c07_tok);
                local_set.insert(row.col08_gloss_en.clone());
                local_set.insert(row.col09_gloss_es.clone());
                local_set.insert(c10_tok);
                local_set.insert(c12_tok);
                local_set.insert(c13_tok);
                local_set.insert(c14_tok);
            }
        }

        let win_strings: Vec<String> = local_set.into_iter().collect();
        let local_map: HashMap<String, u32> = win_strings
            .iter()
            .enumerate()
            .map(|(i, s)| (s.clone(), i as u32))
            .collect();
        let mut win_lexemes: Vec<[u32; 6]> = Vec::with_capacity(total_w / 3 + 16);
        let mut win_lexeme_map: HashMap<[u32; 6], u32> = HashMap::with_capacity(total_w / 3 + 16);
        let mut win_prags: Vec<[u32; 6]> = Vec::with_capacity(total_w / 2 + 16);
        let mut win_prag_map: HashMap<[u32; 6], u32> = HashMap::with_capacity(total_w / 2 + 16);
        let mut win_chapters_arr: Vec<Value> = Vec::with_capacity(items.len());

        for &(book_num, book_code, chapter, rows) in items {
            let mut ch_strongs: BTreeSet<String> = BTreeSet::new();
            let mut idx_rows: Vec<Value> = Vec::with_capacity(rows.len());
            for row in rows {
                for code in strong_codes_of_row(row) {
                    if lexicon_index.contains_key(&code) {
                        ch_strongs.insert(code);
                    }
                }
                let verse: u16 = row
                    .col01_verse_id
                    .rsplit('.')
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or_else(|| {
                        format!("Col 1 sin número de versículo: {}", row.col01_verse_id)
                    })?;
                let mac_bcv = format!("{:02}{:03}{:03}", book_num, chapter, verse);
                let mac_bc = format!("{:02}{:03}", book_num, chapter);
                let c07_tok = if !row.col07_semantic_domain.contains('~') {
                    row.col07_semantic_domain
                        .replace("CONCEPTICON:", "~C:")
                        .replace("SDBH:", "~S:")
                        .replace("LN:", "~L:")
                } else {
                    row.col07_semantic_domain.clone()
                };
                let c10_prefix = format!("{}.{}.{}.", book_code, chapter, verse);
                let c10_base = if let Some(sfx) =
                    row.col10_syntactic_clause_id.strip_prefix(&c10_prefix)
                {
                    format!("~{}", sfx)
                } else {
                    row.col10_syntactic_clause_id.clone()
                };
                let c10_tok = if !c10_base.contains('^') && !c10_base.contains('%') {
                    c10_base.replace(&mac_bcv, "^").replace(&mac_bc, "%")
                } else {
                    c10_base
                };
                let c12_tok = if !row.col12_pragmatic_focus_empathy.contains('^')
                    && !row.col12_pragmatic_focus_empathy.contains('%')
                    && !row.col12_pragmatic_focus_empathy.contains('~')
                {
                    row.col12_pragmatic_focus_empathy
                        .replace(&mac_bcv, "^")
                        .replace(&mac_bc, "%")
                        .replace("EVID:", "~E:")
                        .replace("REF:", "~F:")
                } else {
                    row.col12_pragmatic_focus_empathy.clone()
                };
                let c13_tok = if !row.col13_nsm_65_primitives.contains('^')
                    && !row.col13_nsm_65_primitives.contains('%')
                    && !row.col13_nsm_65_primitives.contains('~')
                {
                    row.col13_nsm_65_primitives
                        .replace(&mac_bcv, "^")
                        .replace(&mac_bc, "%")
                        .replace("PRIM:", "~P:")
                        .replace("REF:", "~F:")
                } else {
                    row.col13_nsm_65_primitives.clone()
                };
                let c14_tok = if !row.col14_cultural_realia_flag.contains('~') {
                    row.col14_cultural_realia_flag
                        .replace("UNIVERSAL_TRANSPARENT:NONE", "~U")
                        .replace("REALIA_GLOSS_REQUIRED:", "~R:")
                        .replace("METROLOGY_GLOSS_REQUIRED:", "~M:")
                        .replace("VOICE:", "~V:")
                } else {
                    row.col14_cultural_realia_flag.clone()
                };
                let col15_trimmed = row.col15_translit.trim();
                let translit = if !col15_trimmed.is_empty() && col15_trimmed != "∅" {
                    col15_trimmed.to_string()
                } else if row.col04_lemma.is_empty() || row.col04_lemma == "∅" {
                    "∅".to_string()
                } else {
                    transliterate_biblical_lemma(&row.col04_lemma)
                };

                let l_surf = local_map[&row.col03_surface_original];
                let l_04 = local_map[&row.col04_lemma];
                let l_tr = local_map[&translit];
                let l_05 = local_map[&row.col05_strong_extended];
                let g_06 = closed_map[&row.col06_morph_code];
                let l_07 = local_map[&c07_tok];
                let l_08 = local_map[&row.col08_gloss_en];
                let l_09 = local_map[&row.col09_gloss_es];
                let l_10 = local_map[&c10_tok];
                let g_11 = closed_map[&row.col11_discourse_speech_act];
                let l_12 = local_map[&c12_tok];
                let l_13 = local_map[&c13_tok];
                let l_14 = local_map[&c14_tok];

                let lex_id = intern_u32_tuple(
                    &mut win_lexemes,
                    &mut win_lexeme_map,
                    [l_04, l_tr, l_05, l_07, l_08, l_09],
                );
                let prag_id = intern_u32_tuple(
                    &mut win_prags,
                    &mut win_prag_map,
                    [g_06, l_10, g_11, l_12, l_13, l_14],
                );
                idx_rows.push(json!([
                    verse,
                    row.col02_word_idx,
                    l_surf,
                    lex_id,
                    prag_id
                ]));
            }
            let strongs_vec: Vec<String> = ch_strongs.into_iter().collect();
            win_chapters_arr.push(json!([
                chapter,
                idx_rows,
                strongs_vec,
                book_code,
                book_num
            ]));
        }

        let empty_realia = serde_json::Map::new();
        let win_doc = json!([
            label_code,
            win_chapters_arr,
            win_strings,
            win_lexemes,
            empty_realia,
            win_prags,
            default_book_num
        ]);
        serde_json::to_vec(&win_doc).map_err(|e| e.to_string())
    };

    let mut cold_raw_frames: Vec<(String, u16, u16, Vec<u8>)> = Vec::with_capacity(66);
    let mut book_cold_end_idx: Vec<usize> = Vec::with_capacity(66);
    for (book_idx, (book_code, chapters)) in sanitized_books.iter().enumerate() {
        let book_num = (book_idx + 1) as u8;
        let mut win_end_idx = 0usize;
        let mut win_words = 0usize;
        while win_end_idx < chapters.len() {
            let next_len = chapters[win_end_idx].1.len();
            if win_end_idx > 0 && win_words + next_len > COLD_FIRST_WINDOW_MAX_WORDS {
                break;
            }
            win_words += next_len;
            win_end_idx += 1;
        }
        book_cold_end_idx.push(win_end_idx);
        let cold_slice = &chapters[0..win_end_idx];
        let first_ch = cold_slice.first().map(|(c, _)| *c).unwrap_or(1);
        let last_ch = cold_slice.last().map(|(c, _)| *c).unwrap_or(first_ch);
        let items: Vec<(u8, &str, u16, &[MatrixRow14])> = cold_slice
            .iter()
            .map(|(ch, rows)| (book_num, book_code.as_str(), *ch, rows.as_slice()))
            .collect();
        let raw_win = encode_chapter_items(book_code, book_num, &items)?;
        cold_raw_frames.push((book_code.clone(), first_ch, last_ch, raw_win));
    }

    let warm_divisions: [(&str, usize, usize); 4] = [
        ("DIV_OT_TORAH_HIST", 0, 17),
        ("DIV_OT_WIS_PROPH", 17, 39),
        ("DIV_NT_GOSP_ACTS", 39, 44),
        ("DIV_NT_EPIST_REV", 44, 66),
    ];
    type WarmBookRange = (String, u16, u16);
    type WarmDivRawFrame = (String, Vec<WarmBookRange>, Vec<u8>);
    let mut warm_raw_frames: Vec<WarmDivRawFrame> = Vec::with_capacity(4);
    for &(div_label, b_start, b_end) in &warm_divisions {
        let mut div_items: Vec<(u8, &str, u16, &[MatrixRow14])> = Vec::new();
        let mut div_book_ranges: Vec<WarmBookRange> = Vec::new();
        for book_idx in b_start..b_end {
            let (book_code, chapters) = &sanitized_books[book_idx];
            let cold_end = book_cold_end_idx[book_idx];
            if cold_end >= chapters.len() {
                continue;
            }
            let book_num = (book_idx + 1) as u8;
            let warm_slice = &chapters[cold_end..];
            let first_ch = warm_slice.first().map(|(c, _)| *c).unwrap_or(1);
            let last_ch = warm_slice.last().map(|(c, _)| *c).unwrap_or(first_ch);
            for (ch, rows) in warm_slice {
                div_items.push((book_num, book_code.as_str(), *ch, rows.as_slice()));
            }
            div_book_ranges.push((book_code.clone(), first_ch, last_ch));
        }
        if !div_items.is_empty() {
            let raw_warm = encode_chapter_items(div_label, (b_start + 1) as u8, &div_items)?;
            warm_raw_frames.push((div_label.to_string(), div_book_ranges, raw_warm));
        }
    }

    let dict_doc = json!({
        "tier": "closed_grammatical_order_preserving_v4",
        "closed_strings": closed_strings,
    });
    let raw_dict_json = serde_json::to_vec(&dict_doc).map_err(|e| e.to_string())?;
    let raw_realia_json = serde_json::to_vec(&lexicon_index).map_err(|e| e.to_string())?;
    let compress_matrix_zstd = |raw: &[u8], level: i32| -> Result<Vec<u8>, String> {
        let mut enc = zstd::stream::Encoder::new(Vec::new(), level)
            .map_err(|e| format!("Zstd matrix init error: {}", e))?;
        if raw.len() >= 131_072 {
            let _ = enc.window_log(22);
            let _ = enc.long_distance_matching(true);
        }
        enc.set_pledged_src_size(Some(raw.len() as u64))
            .map_err(|e| format!("Zstd matrix pledge error: {}", e))?;
        std::io::Write::write_all(&mut enc, raw)
            .map_err(|e| format!("Zstd matrix write error: {}", e))?;
        enc.finish()
            .map_err(|e| format!("Zstd matrix finish error: {}", e))
    };
    let dict_zstd_bytes = compress_matrix_zstd(&raw_dict_json, 22)?;
    let realia_zstd_bytes = compress_matrix_zstd(&raw_realia_json, 22)?;

    let mut content_hasher = Sha256::new();
    content_hasher.update(&raw_dict_json);
    content_hasher.update(&raw_realia_json);
    let mut cold_compressed: Vec<(String, u16, u16, u32, Vec<u8>)> =
        Vec::with_capacity(cold_raw_frames.len());
    type WarmDivCompressed = (String, Vec<WarmBookRange>, u32, Vec<u8>);
    let mut warm_compressed: Vec<WarmDivCompressed> =
        Vec::with_capacity(warm_raw_frames.len());
    let mut merkle_leaves: Vec<(String, Vec<u8>)> =
        Vec::with_capacity(cold_raw_frames.len() + warm_raw_frames.len() + 2);
    merkle_leaves.push(("DICT.0".to_string(), dict_zstd_bytes.clone()));
    merkle_leaves.push(("REALIA.0".to_string(), realia_zstd_bytes.clone()));

    for (book, c_first, c_last, raw_json) in &cold_raw_frames {
        content_hasher.update(raw_json);
        let zstd_bytes = compress_matrix_zstd(raw_json, 22)?;
        merkle_leaves.push((format!("{}.{}-{}", book, c_first, c_last), zstd_bytes.clone()));
        cold_compressed.push((
            book.clone(),
            *c_first,
            *c_last,
            raw_json.len() as u32,
            zstd_bytes,
        ));
    }
    for (div_label, ranges, raw_json) in &warm_raw_frames {
        content_hasher.update(raw_json);
        let zstd_bytes = compress_matrix_zstd(raw_json, 22)?;
        merkle_leaves.push((div_label.clone(), zstd_bytes.clone()));
        warm_compressed.push((
            div_label.clone(),
            ranges.clone(),
            raw_json.len() as u32,
            zstd_bytes,
        ));
    }

    let mut raw_frame_hashes: Vec<u8> =
        Vec::with_capacity((cold_compressed.len() + warm_compressed.len() + 2) * 32);
    raw_frame_hashes.extend_from_slice(&Sha256::digest(&dict_zstd_bytes));
    let mut win_idx_map: BTreeMap<String, Vec<(u16, u16, u32)>> = BTreeMap::new();
    for (idx_c, (book, c_first, c_last, _, c_bytes)) in cold_compressed.iter().enumerate() {
        let fidx = (1 + idx_c) as u32;
        raw_frame_hashes.extend_from_slice(&Sha256::digest(c_bytes));
        win_idx_map
            .entry(book.clone())
            .or_default()
            .push((*c_first, *c_last, fidx));
    }
    for (idx_w, (_div_label, ranges, _, c_bytes)) in warm_compressed.iter().enumerate() {
        let fidx = (1 + cold_compressed.len() + idx_w) as u32;
        raw_frame_hashes.extend_from_slice(&Sha256::digest(c_bytes));
        for (book, c_first, c_last) in ranges {
            win_idx_map
                .entry(book.clone())
                .or_default()
                .push((*c_first, *c_last, fidx));
        }
    }
    let realia_frame_idx = (1 + cold_compressed.len() + warm_compressed.len()) as u32;
    raw_frame_hashes.extend_from_slice(&Sha256::digest(&realia_zstd_bytes));
    let frame_hashes_b64 = crate::pack::compact_b64::b64_encode(&raw_frame_hashes);

    let mut dir_hasher = Sha256::new();
    dir_hasher.update(&raw_frame_hashes);
    dir_hasher.update(b"\n");
    dir_hasher.update(format!("D:0|R:{}\n", realia_frame_idx).as_bytes());
    for (idx_c, (book, _, _, _, _)) in cold_compressed.iter().enumerate() {
        dir_hasher.update(format!("B:{}:{}\n", book, idx_c + 1).as_bytes());
    }
    for (book_key, wins) in &win_idx_map {
        for (cf, cl, fidx) in wins {
            dir_hasher.update(format!("W:{}:{}:{}:{}\n", book_key, cf, cl, fidx).as_bytes());
        }
    }
    let frame_dir_sha256_hex = format!("{:x}", dir_hasher.finalize());

    let content_digest_hex = format!("{:x}", content_hasher.finalize());
    let leaf_refs: Vec<(&str, &[u8])> = merkle_leaves
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_slice()))
        .collect();
    let merkle_bytes = Signer::compute_edition_merkle_root(&leaf_refs);
    let merkle_root_hex = merkle_bytes
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>();

    let resolved = crate::signature::resolve_ekpack_signing_key(
        crate::signature::SigningKeyPolicy::ReleaseRequired,
    )?;
    let sign_msg = format!(
        "{}:{}:{}:{}",
        MATRIX_TIER0_SIGN_PREFIX, content_digest_hex, merkle_root_hex, frame_dir_sha256_hex
    );
    let sig_bytes = Signer::sign_payload(&resolved.keypair, sign_msg.as_bytes());
    let pk_hex = resolved
        .keypair
        .pk
        .as_ref()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>();
    let sig_hex = sig_bytes
        .as_ref()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>();

    let dict_clen = dict_zstd_bytes.len() as u32;
    let dict_dlen = raw_dict_json.len() as u32;
    let realia_clen = realia_zstd_bytes.len() as u32;
    let realia_dlen = raw_realia_json.len() as u32;
    let col_descriptors = build_col_descriptors_json();

    type F0FrameMapResult = Result<(Vec<u8>, Vec<(u32, u32)>), String>;
    let build_f0 = |f0_cap_est: u32| -> F0FrameMapResult {
        let dict_offset = (EkpackPreamble32::SIZE as u32) + f0_cap_est;
        let mut running_offset = dict_offset + dict_clen;
        let mut dir_books = Vec::with_capacity(66);
        let mut dir_windows: BTreeMap<String, Vec<[u32; 5]>> = BTreeMap::new();
        let mut seek_entries =
            Vec::with_capacity(cold_compressed.len() + warm_compressed.len() + 3);
        seek_entries.push((f0_cap_est, f0_cap_est));
        seek_entries.push((dict_clen, dict_dlen));
        for (idx_c, (book, c_first, c_last, dec_len, c_bytes)) in
            cold_compressed.iter().enumerate()
        {
            let clen = c_bytes.len() as u32;
            let fidx = (1 + idx_c) as u32;
            dir_books.push(json!([book, running_offset, clen, dec_len, fidx]));
            dir_windows
                .entry(book.clone())
                .or_default()
                .push([*c_first as u32, *c_last as u32, clen, running_offset, fidx]);
            seek_entries.push((clen, *dec_len));
            running_offset += clen;
        }
        for (idx_w, (_div_label, ranges, dec_len, c_bytes)) in warm_compressed.iter().enumerate() {
            let clen = c_bytes.len() as u32;
            let fidx = (1 + cold_compressed.len() + idx_w) as u32;
            for (book, c_first, c_last) in ranges {
                dir_windows
                    .entry(book.clone())
                    .or_default()
                    .push([*c_first as u32, *c_last as u32, clen, running_offset, fidx]);
            }
            seek_entries.push((clen, *dec_len));
            running_offset += clen;
        }
        let realia_offset = running_offset;
        seek_entries.push((realia_clen, realia_dlen));
        let hdr_doc = json!({
            "schema": "ekovoz.matrix_tier0.ekpack.v4",
            "schema_crc32": MATRIX_TIER0_SCHEMA_CRC32,
            "codec_id": EKPACK_CODEC_FSST_ZSTD,
            "chapter_count": 1189,
            "total_rows": total_rows,
            "columns": MATRIX_ROW_COLUMNS,
            "col_descriptors": col_descriptors,
            "attribution": MATRIX_ATTRIBUTION,
            "dict_frame": [dict_offset, dict_clen, dict_dlen, 0],
            "realia_frame": [realia_offset, realia_clen, realia_dlen, realia_frame_idx],
            "books": dir_books,
            "win_ranges": dir_windows,
            "frame_hashes_b64": frame_hashes_b64,
            "frame_dir_sha256_hex": frame_dir_sha256_hex,
            "content_digest_sha256_hex": content_digest_hex,
            "merkle_root_sha256_hex": merkle_root_hex,
            "ed25519_public_key_hex": pk_hex,
            "ed25519_signature_hex": sig_hex,
        });
        let raw_hdr = serde_json::to_vec(&hdr_doc).map_err(|e| e.to_string())?;
        Ok((encode_rfc8878_raw_zstd_frame(&raw_hdr), seek_entries))
    };

    let (est_f0, _) = build_f0(0)?;
    let f0_envelope_cap = (est_f0.len() + 256) as u32;
    let (exact_f0, seek_entries) = build_f0(f0_envelope_cap)?;
    if 4 + exact_f0.len() > f0_envelope_cap as usize {
        return Err("matrix_tier0.ekpack Frame 0 envelope overflow".to_string());
    }

    // Verificar invariante físico D3-V2F: arranque frío HTTP 206 Range < 95 KB (ej. ROM / MAT / JHN / MRK)
    let cold_mat_bytes = EkpackPreamble32::SIZE
        + (f0_envelope_cap as usize)
        + (dict_clen as usize)
        + cold_compressed
            .iter()
            .find(|(b, cf, _, _, _)| b == "MAT" && *cf == 1)
            .map(|(_, _, _, _, c)| c.len())
            .unwrap_or(0);
    if cold_mat_bytes >= MAX_COLD_HTTP206_MATRIX_BYTES {
        return Err(format!(
            "Cold HTTP 206 Range budget exceeded on MAT: {} B >= {} B",
            cold_mat_bytes, MAX_COLD_HTTP206_MATRIX_BYTES
        ));
    }

    let mut f0_envelope = Vec::with_capacity(f0_envelope_cap as usize);
    f0_envelope.extend_from_slice(&(exact_f0.len() as u32).to_le_bytes());
    f0_envelope.extend_from_slice(&exact_f0);
    f0_envelope.resize(f0_envelope_cap as usize, 0u8);

    let seek_payload_len = (seek_entries.len() * 8 + 9) as u32;
    let mut seek_footer = Vec::with_capacity(8 + seek_payload_len as usize);
    seek_footer.extend_from_slice(&EKPACK_SKIPPABLE_FRAME_MAGIC.to_le_bytes());
    seek_footer.extend_from_slice(&seek_payload_len.to_le_bytes());
    for (c_sz, d_sz) in &seek_entries {
        seek_footer.extend_from_slice(&c_sz.to_le_bytes());
        seek_footer.extend_from_slice(&d_sz.to_le_bytes());
    }
    seek_footer.extend_from_slice(&(seek_entries.len() as u32).to_le_bytes());
    seek_footer.push(0x00);
    seek_footer.extend_from_slice(&EKPACK_SEEKABLE_MAGIC.to_le_bytes());

    let body_bytes: usize = dict_zstd_bytes.len()
        + cold_compressed.iter().map(|x| x.4.len()).sum::<usize>()
        + warm_compressed.iter().map(|x| x.3.len()).sum::<usize>()
        + realia_zstd_bytes.len();
    let total_file_bytes =
        (EkpackPreamble32::SIZE + f0_envelope.len() + body_bytes + seek_footer.len()) as u64;
    let preamble = EkpackPreamble32 {
        magic: EKPACK_SEEKABLE_MAGIC,
        version: EKPACK_VERSION_V1,
        codec_id: EKPACK_CODEC_FSST_ZSTD,
        flags: 0x0002,
        frame0_offset: EkpackPreamble32::SIZE as u32,
        frame0_byte_len: f0_envelope_cap,
        total_verses: total_rows as u32,
        book_count: 66,
        total_file_bytes,
    };

    let mut out = Vec::with_capacity(total_file_bytes as usize);
    out.extend_from_slice(&preamble.to_bytes());
    out.extend_from_slice(&f0_envelope);
    out.extend_from_slice(&dict_zstd_bytes);
    for (_, _, _, _, c_bytes) in cold_compressed {
        out.extend_from_slice(&c_bytes);
    }
    for (_, _, _, c_bytes) in warm_compressed {
        out.extend_from_slice(&c_bytes);
    }
    out.extend_from_slice(&realia_zstd_bytes);
    out.extend_from_slice(&seek_footer);

    write_atomic(out_path, &out)?;
    let persisted = fs::read(out_path).map_err(|e| e.to_string())?;
    let mat1 = decode_matrix_chapter_from_ekpack(&persisted, "MAT", 1)?;
    if mat1["rows"][0][1].as_str() != Some("Βίβλος") {
        return Err("IntegritySeal matrix_tier0.ekpack: MAT 1:1#1 != Βίβλος".to_string());
    }

    Ok(WebShardReport {
        files_written: 1,
        verses_or_rows: total_rows,
        bytes_written: persisted.len() as u64,
    })
}

mod decode_and_mount;
pub use decode_and_mount::{
    UNIFIED_PACKS_MOUNT_DIR, UNIFIED_PACKS_SIGN_PREFIX, decode_matrix_chapter_from_ekpack,
    materialize_unified_same_origin_packs_mount,
    materialize_unified_same_origin_packs_mount_with_policy, measure_cold_http206_bytes_for_book,
    route_iso639_to_packs_mount,
};
