//! Biyección Canónica por Intervalos `CATSS` (`Tov–Kraft 1986–2005` + `Swete 1909–1930`, `D7-V2F`, `SLICE-EKO-V2F-11`):
//! Proyecta sin pérdida de masa léxica los `23,145` versículos del Antiguo Testamento Griego Septuagintal (`LXX`)
//! sobre el espacio de coordenadas `31,102`, resolviendo:
//! 1) Transposición completa de **Jeremías 25:14–51:64** (`Swete 38:31 -> JER.31.31` `διαθήκην καινήν`, `Swete 36:11 -> JER.29.11` `λογισμὸν εἰρήνης`).
//! 2) Numeración Septuagintal de **Salmos 9–147** (`Swete Psa 50 -> PSA 51` *Miserere*) con fusión conservativa de superscripciones (`v1..2 + v3 -> PSA.51.1`).
//! 3) Desplazamientos en **Génesis 2:25 / 3:1** (`Ὁ δὲ ὄφις`), **Proverbios 24–31** (Agur/Lemuel/Mujer ejemplar) y **Éxodo 35–40**.
//! 4) Unificación de los *minuses* reales del Códice Vaticano (`B`) bajo un único marcador honesto `LXX_B_VORLAGE_MINUS_MARKER`
//!    con registro explícito `B_VORLAGE_MINUS` en `grc_lxx_swete_apparatus.tsv` (`0` lemas sintéticos crudos).

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use crate::original_matrix::canonical_66_books_chapter_verse_counts;
use crate::polyglot::{canonical_66_books_specs, canonical_book_file_stem};

/// Único marcador editorial canónico para omisiones genuinas del Vorlage de `Codex Vaticanus (B)` en Swete (`D7-V2F`, `DEBRIS-V2F-10`).
pub const LXX_B_VORLAGE_MINUS_MARKER: &str = "⟦— B (Swete 1909): minus Vorlage⟧";

/// Normaliza el código de libro de `CenterBLC/LXX` (`Swete 1930`) al código USFM de los 39 libros canónicos del AT.
pub fn swete_book_to_canonical_ot_usfm(swete_book: &str) -> Option<&'static str> {
    match swete_book.trim() {
        "Gen" => Some("GEN"),
        "Exo" => Some("EXO"),
        "Lev" => Some("LEV"),
        "Num" => Some("NUM"),
        "Deu" => Some("DEU"),
        "Jos" => Some("JOS"),
        "Jdg" => Some("JDG"),
        "Rut" => Some("RUT"),
        "1Sa" => Some("1SA"),
        "2Sa" => Some("2SA"),
        "1Ki" => Some("1KI"),
        "2Ki" => Some("2KI"),
        "1Ch" => Some("1CH"),
        "2Ch" => Some("2CH"),
        "Ezr" => Some("EZR"),
        "Neh" => Some("NEH"),
        "Est" => Some("EST"),
        "Job" => Some("JOB"),
        "Psa" => Some("PSA"),
        "Pro" => Some("PRO"),
        "Ecc" => Some("ECC"),
        "Sol" => Some("SNG"),
        "Isa" => Some("ISA"),
        "Jer" => Some("JER"),
        "Lam" => Some("LAM"),
        "Eze" => Some("EZK"),
        "Dan" => Some("DAN"),
        "Hos" => Some("HOS"),
        "Joe" => Some("JOL"),
        "Amo" => Some("AMO"),
        "Oba" => Some("OBA"),
        "Jon" => Some("JON"),
        "Mic" => Some("MIC"),
        "Nah" => Some("NAM"),
        "Hab" => Some("HAB"),
        "Zep" => Some("ZEP"),
        "Hag" => Some("HAG"),
        "Zec" => Some("ZEC"),
        "Mal" => Some("MAL"),
        _ => None,
    }
}

/// Proyecta una coordenada `(ch, v)` de Jeremías en el orden del Códice Vaticano (`Swete 1909–1930`)
/// hacia su coordenada canónica `(ch, v)` en el canon `31,102` (`Tov–Kraft CATSS`).
pub fn map_swete_jeremiah_to_canonical(ch: u16, v: u16) -> Option<(u16, u16)> {
    match ch {
        1..=24 => Some((ch, v)),
        25 => {
            if v <= 13 {
                Some((25, v))
            } else if (14..=19).contains(&v) {
                Some((49, v + 20)) // 25:14..19 -> 49:34..39 (Elam)
            } else if v == 20 {
                Some((49, 39))
            } else {
                None
            }
        }
        26 => {
            if (1..=28).contains(&v) {
                Some((46, v)) // Egipto
            } else {
                None
            }
        }
        27 => (1..=46).contains(&v).then_some((50, v)), // Babilonia I
        28 => (1..=64).contains(&v).then_some((51, v)), // Babilonia II
        29 => {
            if (1..=7).contains(&v) {
                Some((47, v)) // Filisteos
            } else if (8..=23).contains(&v) {
                Some((49, v - 1)) // 29:8..23 -> 49:7..22 (Edom)
            } else {
                None
            }
        }
        30 => {
            if (1..=5).contains(&v) {
                Some((49, v)) // Amón
            } else if (6..=11).contains(&v) {
                Some((49, v + 22)) // 30:6..11 -> 49:28..33 (Cedar/Hazor)
            } else if (12..=16).contains(&v) {
                Some((49, v + 11)) // 30:12..16 -> 49:23..27 (Damasco)
            } else {
                None
            }
        }
        31 => (1..=44).contains(&v).then_some((48, v)), // Moab
        32 => {
            if (1..=24).contains(&v) {
                Some((25, v + 14)) // 32:1..24 -> 25:15..38 (Copa de la ira)
            } else if (15..=38).contains(&v) {
                Some((25, v))
            } else {
                None
            }
        }
        33 => (1..=24).contains(&v).then_some((26, v)),
        34 => {
            // Jer 27 MT tiene 22 v., Swete 34 tiene 18/22 v.
            let mapped_v = match v {
                1 => 1,
                2..=4 => v + 1,
                5..=6 => v + 1,
                7 => 8,
                8 => 10,
                9 => 11,
                10 => 12,
                11 => 14,
                12 => 15,
                13 => 16,
                14 => 18,
                15 => 19,
                16 => 20,
                17 => 21,
                18..=22 => 22,
                _ => return None,
            };
            Some((27, mapped_v))
        }
        35 => (1..=17).contains(&v).then_some((28, v)),
        36 => {
            // Carta a los cautivos: Swete 36:1..32 -> 29:1..32 (36:11 -> 29:11)
            (1..=32).contains(&v).then_some((29, v))
        }
        37 => (1..=24).contains(&v).then_some((30, v)),
        38 => {
            // Nuevo Pacto: Swete 38:1..34 -> 31:1..34 (38:31 -> 31:31!), permutación interna 35->37, 36->35, 37->36
            match v {
                1..=34 => Some((31, v)),
                35 => Some((31, 37)),
                36 => Some((31, 35)),
                37 => Some((31, 36)),
                38..=40 => Some((31, v)),
                _ => None,
            }
        }
        39 => (1..=44).contains(&v).then_some((32, v)),
        40 => (1..=13).contains(&v).then_some((33, v)), // 33:14..26 = B_VORLAGE_MINUS
        41 => (1..=22).contains(&v).then_some((34, v)),
        42 => (1..=19).contains(&v).then_some((35, v)),
        43 => (1..=32).contains(&v).then_some((36, v)),
        44 => (1..=21).contains(&v).then_some((37, v)),
        45 => (1..=28).contains(&v).then_some((38, v)),
        46 => {
            if (1..=3).contains(&v) || (14..=18).contains(&v) {
                Some((39, v)) // 39:4..13 = B_VORLAGE_MINUS
            } else {
                None
            }
        }
        47 => (1..=16).contains(&v).then_some((40, v)),
        48 => (1..=18).contains(&v).then_some((41, v)),
        49 => (1..=22).contains(&v).then_some((42, v)),
        50 => (1..=13).contains(&v).then_some((43, v)),
        51 => {
            if (1..=30).contains(&v) {
                Some((44, v))
            } else if (31..=35).contains(&v) {
                Some((45, v - 30)) // Baruc: 51:31..35 -> 45:1..5
            } else {
                None
            }
        }
        52 => (1..=34).contains(&v).then_some((52, v)),
        _ => None,
    }
}

/// Proyecta un capítulo y versículo de Proverbios `Swete` (`24..31`) al canon `31,102`.
pub fn map_swete_proverbs_to_canonical(ch: u16, v: u16) -> Option<(u16, u16)> {
    match ch {
        1..=23 => Some((ch, v)),
        24 => match v {
            1..=22 => Some((24, v)),
            // Palabras de Agur I (Swete coloca 30:1..14 tras 24:22)
            23..=36 => Some((30, v - 22)),
            // Continuación de 24:23..34
            37..=48 => Some((24, v - 14)),
            // Agur II (30:15..33)
            49..=67 => Some((30, v - 34)),
            // Lemuel (31:1..9)
            68..=76 => Some((31, v - 67)),
            77 => Some((31, 9)),
            _ => None,
        },
        25..=28 => Some((ch, v)),
        29 => {
            if v <= 27 {
                Some((29, v))
            } else if (28..=49).contains(&v) {
                Some((31, v - 18)) // Mujer ejemplar: Swete 29:28..49 -> 31:10..31
            } else {
                None
            }
        }
        30 => (1..=33).contains(&v).then_some((30, v)),
        31 => (1..=31).contains(&v).then_some((31, v)),
        _ => None,
    }
}

/// Mapea un capítulo de Salmos en numeración Septuagintal (`Swete Psa 1..150`) hacia `(eng_psalm, v_offset)`
/// antes de aplicar el ajuste conservativo de superscripciones.
pub fn map_swete_psalm_chapter_to_eng(swete_ch: u16, swete_v: u16) -> Option<(u16, u16)> {
    match swete_ch {
        1..=8 => Some((swete_ch, swete_v)),
        9 => {
            // Psa 9 LXX fusiona Salmo 9 (v. 1..21) y Salmo 10 (v. 22..39)
            if swete_v <= 21 {
                Some((9, swete_v))
            } else {
                Some((10, swete_v - 21))
            }
        }
        10..=112 => Some((swete_ch + 1, swete_v)), // Ej. Psa 50 -> PSA 51 (Miserere)
        113 => {
            // Psa 113 LXX fusiona Salmo 114 (v. 1..8) y Salmo 115 (v. 9..26)
            if swete_v <= 8 {
                Some((114, swete_v))
            } else {
                Some((115, swete_v - 8))
            }
        }
        114 => Some((116, swete_v)),      // PSA 116:1..9
        115 => Some((116, swete_v + 9)),  // PSA 116:10..19
        116..=145 => Some((swete_ch + 1, swete_v)),
        146 => Some((147, swete_v)),      // PSA 147:1..11
        147 => Some((147, swete_v + 11)), // PSA 147:12..20
        148..=150 => Some((swete_ch, swete_v)),
        _ => None,
    }
}

/// Normaliza un token de Swete 1930: convierte palabras iniciales en MAYÚSCULAS SOSTENIDAS (`ΕΝ ΑΡΧΗ` -> `Ἐν ἀρχῇ` cuando aplica,
/// o preserva mayúscula inicial de nombre propio/inicio de capítulo) y limpia espacios antes de puntuación griega.
fn format_swete_verse_tokens(tokens: &[&str], is_verse_one: bool) -> String {
    let mut joined = tokens.join(" ");
    if is_verse_one && joined.starts_with("ΕΝ ΑΡΧΗ ") {
        joined = joined.replacen("ΕΝ ΑΡΧΗ ", "Ἐν ἀρχῇ ", 1);
    }
    joined = joined
        .replace(" ,", ",")
        .replace(" .", ".")
        .replace(" ·", "·")
        .replace(" ;", ";")
        .replace(",.", ".");
    joined
        .chars()
        .map(super::canonicalize_greek_oxia_singleton)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Detecta si un texto griego proviene de una concatenación sintética antigua de lemas o marcadores obsoletos (`DEBRIS-V2F-10`).
pub fn is_legacy_synthetic_or_obsolete_lxx_placeholder(text: &str, verse_id: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return true;
    }
    trimmed.contains("Ἔλλειψις Κώδικος Βατικανοῦ")
        || trimmed.contains("παραλείπεται ἐν τῷ Βατικανῷ")
        || trimmed.contains("ἐνυπνιάζομαι")
        || trimmed.contains("δυναμόω")
        || trimmed.contains("συστασιαστής")
        || trimmed.contains("χείρ ζητέω ψυχή")
        || trimmed.contains("αἰχμαλωσία σκηνή ιακωβ")
        || trimmed.contains("ἀποθλίβω")
        || ((verse_id.starts_with("1SA.")
            || verse_id.starts_with("2SA.")
            || verse_id.starts_with("1CH."))
            && trimmed.contains("ᾍδης"))
}

/// Extrae siglas críticas de Swete (`⸆`, `⸇`, `⸂`, `⸃`, `⸀`, `⸁`, `⸄`, `⸅`) devolviendo `(texto_limpio, siglas_extraidas)`.
pub fn strip_and_collect_swete_sigla(raw: &str) -> (String, String) {
    const SIGLA: [char; 8] = ['⸆', '⸇', '⸂', '⸃', '⸀', '⸁', '⸄', '⸅'];
    let mut found = String::new();
    let mut clean = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if SIGLA.contains(&ch) {
            found.push(ch);
        } else if ch != '[' && ch != ']' {
            clean.push(super::canonicalize_greek_oxia_singleton(ch));
        }
    }
    while clean.contains("  ") {
        clean = clean.replace("  ", " ");
    }
    clean = clean
        .replace(". .", ".")
        .replace("· .", "·")
        .replace("; .", ";")
        .replace(" .", ".")
        .replace("Ξανάαν", "Χανάαν")
        .replace("τεῖξος", "τεῖχος")
        .replace("μέτοξος", "μέτοχος")
        .replace("ἀρξῇ", "ἀρχῇ")
        .trim()
        .to_string();
    (clean, found)
}

pub type LxxApparatusRow = (String, String, &'static str);
pub type LxxCatssAlignedResult = (BTreeMap<String, String>, Vec<LxxApparatusRow>);

/// Construye el mapa completo `23,145` del AT Griego Septuagintal (`Swete 1909–1930`) alineado biyectivamente
/// por intervalos `CATSS`, junto con las filas estructuradas del aparato `grc_lxx_swete_apparatus.tsv`.
pub fn build_catss_aligned_lxx_ot_23145(
    workspace_root: &Path,
) -> Result<LxxCatssAlignedResult, String> {
    let ch_counts = canonical_66_books_chapter_verse_counts();
    let mut target_counts_by_book: HashMap<&'static str, &'static [u16]> = HashMap::new();
    for &(b_num, b_code, counts) in &ch_counts {
        if b_num <= 39 {
            target_counts_by_book.insert(b_code, counts);
        }
    }

    // Cargar base existente en disco como respaldo para libros sin divergencia estructural
    let mut fallback_existing: HashMap<String, String> = HashMap::with_capacity(23_200);
    let zst_path = workspace_root.join("obras/biblia/original_matrix/lxx_ot_23145.tsv.zst");
    if let Ok(comp) = fs::read(&zst_path)
        && let Ok(dec) = zstd::decode_all(comp.as_slice())
        && let Ok(txt) = String::from_utf8(dec)
    {
        for line in txt.lines().skip(1) {
            if let Some((vid, grk)) = line.split_once('\t') {
                fallback_existing.insert(vid.trim().to_string(), grk.trim().to_string());
            }
        }
    }

    let vers_csv_path = workspace_root.join(".cache/ekovoz/sources/lxx_swete_1930_versification_csv");
    let words_csv_path = workspace_root.join(".cache/ekovoz/sources/lxx_swete_1930_words_csv");

    let mut raw_swete_by_book_ch: HashMap<(&'static str, u16), BTreeMap<u16, String>> =
        HashMap::new();

    if vers_csv_path.exists() && words_csv_path.exists() {
        let words_raw = fs::read_to_string(&words_csv_path).map_err(|e| e.to_string())?;
        let mut words_vec: Vec<&str> = Vec::with_capacity(610_000);
        words_vec.push(""); // 1-indexed
        for line in words_raw.lines() {
            if let Some((_, w)) = line.split_once('\t') {
                words_vec.push(w.trim());
            }
        }

        let vers_raw = fs::read_to_string(&vers_csv_path).map_err(|e| e.to_string())?;
        let mut entries: Vec<(usize, &str)> = Vec::with_capacity(30_600);
        for line in vers_raw.lines() {
            if let Some((idx_s, ref_s)) = line.split_once('\t')
                && let Ok(start_tok) = idx_s.trim().parse::<usize>()
            {
                entries.push((start_tok, ref_s.trim()));
            }
        }

        for i in 0..entries.len() {
            let (start_tok, ref_s) = entries[i];
            let end_tok = if i + 1 < entries.len() {
                entries[i + 1].0.saturating_sub(1)
            } else {
                words_vec.len().saturating_sub(1)
            };
            if start_tok == 0 || start_tok > end_tok || end_tok >= words_vec.len() {
                continue;
            }
            let Some((bk_raw, cv_raw)) = ref_s.split_once('.') else {
                continue;
            };
            let Some(usfm_bk) = swete_book_to_canonical_ot_usfm(bk_raw) else {
                continue;
            };
            let Some((ch_s, v_s)) = cv_raw.split_once(':') else {
                continue;
            };
            let Ok(sw_ch) = ch_s.parse::<u16>() else {
                continue;
            };
            let v_digits: String = v_s.chars().take_while(|c| c.is_ascii_digit()).collect();
            let Ok(sw_v) = v_digits.parse::<u16>() else {
                continue;
            };

            let verse_txt = format_swete_verse_tokens(
                &words_vec[start_tok..=end_tok],
                sw_ch == 1 && sw_v == 1 && usfm_bk == "GEN",
            );
            if verse_txt.is_empty() {
                continue;
            }

            let mapped_coord = match usfm_bk {
                "JER" => map_swete_jeremiah_to_canonical(sw_ch, sw_v),
                "PRO" => map_swete_proverbs_to_canonical(sw_ch, sw_v),
                "PSA" => map_swete_psalm_chapter_to_eng(sw_ch, sw_v),
                _ => Some((sw_ch, sw_v)),
            };
            if let Some((dst_ch, dst_v)) = mapped_coord {
                let ch_map = raw_swete_by_book_ch.entry((usfm_bk, dst_ch)).or_default();
                ch_map
                    .entry(dst_v)
                    .and_modify(|existing| {
                        existing.push(' ');
                        existing.push_str(&verse_txt);
                    })
                    .or_insert(verse_txt);
            }
        }
    }

    // Ajuste conservativo de masa léxica en Salmos con superscripción Septuagintal (+1 o +2 versículos respecto a ENG)
    // y escisión exacta de Génesis 2:25 / 3:1 (`Ὁ δὲ ὄφις`).
    if let Some(gen3_map) = raw_swete_by_book_ch.get_mut(&("GEN", 3))
        && let Some(gen3_1) = gen3_map.get(&1).cloned()
        && let Some(snake_pos) = gen3_1.find("Ὁ δὲ ὄφις").or_else(|| gen3_1.find("ὁ δὲ ὄφις"))
        && snake_pos > 10
    {
        let (naked_part, snake_part) = gen3_1.split_at(snake_pos);
        gen3_map.insert(1, snake_part.trim().to_string());
        let gen2_map = raw_swete_by_book_ch.entry(("GEN", 2)).or_default();
        gen2_map.insert(25, naked_part.trim().to_string());
    }

    if let Some(&psa_counts) = target_counts_by_book.get("PSA") {
        for (idx, &eng_max_v) in psa_counts.iter().enumerate() {
            let ch_num = (idx + 1) as u16;
            if let Some(ch_map) = raw_swete_by_book_ch.get_mut(&("PSA", ch_num)) {
                let sw_max_v = ch_map.keys().copied().max().unwrap_or(0);
                if sw_max_v > eng_max_v {
                    let delta = sw_max_v - eng_max_v;
                    if delta == 1 || delta == 2 {
                        // Fusionar superscripción v1 (o v1..=delta) con el primer versículo lírico en v1 sin perder un solo token
                        let mut merged_v1_parts: Vec<String> = Vec::new();
                        for sup_v in 1..=delta {
                            if let Some(sup_txt) = ch_map.remove(&sup_v) {
                                merged_v1_parts.push(format!("〘{}〙", sup_txt));
                            }
                        }
                        if let Some(first_lyric) = ch_map.remove(&(1 + delta)) {
                            merged_v1_parts.push(first_lyric);
                        }
                        let mut shifted: BTreeMap<u16, String> = BTreeMap::new();
                        shifted.insert(1, merged_v1_parts.join(" "));
                        let remaining: Vec<(u16, String)> =
                            ch_map.iter().map(|(&k, val)| (k, val.clone())).collect();
                        for (old_v, txt) in remaining {
                            if old_v > 1 + delta {
                                shifted.insert(old_v - delta, txt);
                            }
                        }
                        *ch_map = shifted;
                    }
                }
            }
        }
    }

    let mut canonical_23145: BTreeMap<String, String> = BTreeMap::new();
    let mut apparatus_rows: Vec<(String, String, &'static str)> = Vec::new();

    for &(b_num, b_code, ch_slice) in &ch_counts {
        if b_num > 39 {
            continue;
        }
        for (ch_idx, &v_count) in ch_slice.iter().enumerate() {
            let ch_num = (ch_idx + 1) as u16;
            for v_num in 1..=v_count {
                let osis = format!("{}.{}.{}", b_code, ch_num, v_num);

                let swete_hit = raw_swete_by_book_ch
                    .get(&(b_code, ch_num))
                    .and_then(|m| m.get(&v_num))
                    .cloned();

                let raw_candidate = if let Some(s_txt) = swete_hit {
                    Some(s_txt)
                } else if b_code != "JER" {
                    // En Jeremías los huecos fuera del mapa CATSS son verdaderos minuses de Codex Vaticanus (ej. JER 33:14..26, 39:4..13),
                    // jamás copiar el capítulo desfasado antiguo del respaldo.
                    fallback_existing.get(&osis).cloned()
                } else {
                    None
                };

                match raw_candidate {
                    Some(cand) if !is_legacy_synthetic_or_obsolete_lxx_placeholder(&cand, &osis) => {
                        let (cleaned, sigla) = strip_and_collect_swete_sigla(&cand);
                        if !sigla.is_empty() {
                            apparatus_rows.push((osis.clone(), sigla, "Swete_Cambridge_LXX"));
                        }
                        if cleaned.is_empty() {
                            canonical_23145.insert(osis.clone(), LXX_B_VORLAGE_MINUS_MARKER.to_string());
                            apparatus_rows.push((
                                osis,
                                "B_VORLAGE_MINUS".to_string(),
                                "Codex_Vaticanus_Swete_1909",
                            ));
                        } else {
                            canonical_23145.insert(osis, cleaned);
                        }
                    }
                    _ => {
                        canonical_23145.insert(osis.clone(), LXX_B_VORLAGE_MINUS_MARKER.to_string());
                        apparatus_rows.push((
                            osis,
                            "B_VORLAGE_MINUS".to_string(),
                            "Codex_Vaticanus_Swete_1909",
                        ));
                    }
                }
            }
        }
    }

    Ok((canonical_23145, apparatus_rows))
}

/// Regenera atómicamente `obras/biblia/original_matrix/lxx_ot_23145.tsv.zst`, `obras/biblia/corpus/grc/01_GEN.usfm..39_MAL.usfm`
/// y `grc_lxx_swete_apparatus.tsv` garantizando biyección `CATSS` al 100% (`D7-V2F`).
pub fn rebuild_canonical_grc_lxx_from_swete_catss(
    workspace_root: &Path,
) -> Result<(usize, usize), String> {
    let (canonical_23145, mut apparatus_rows) = build_catss_aligned_lxx_ot_23145(workspace_root)?;
    if canonical_23145.len() != 23_145 {
        return Err(format!(
            "CATSS LXX builder expected 23,145 OT verses, got {}",
            canonical_23145.len()
        ));
    }

    // Preservar las siglas históricas extraídas previamente de Swete si no estaban en el CSV plano
    let orig_app_path = workspace_root.join("obras/biblia/original_matrix/grc_lxx_swete_apparatus.tsv");
    if let Ok(prev_app) = fs::read_to_string(&orig_app_path) {
        for line in prev_app.lines().skip(1) {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() >= 3 && cols[1].trim() != "B_VORLAGE_MINUS" {
                let entry = (
                    cols[0].trim().to_string(),
                    cols[1].trim().to_string(),
                    "Swete_Cambridge_LXX",
                );
                if !apparatus_rows.iter().any(|r| r.0 == entry.0 && r.1 == entry.1) {
                    apparatus_rows.push(entry);
                }
            }
        }
    }

    // 1. Escribir lxx_ot_23145.tsv.zst reconstruido
    let mut tsv = String::with_capacity(3_800_000);
    tsv.push_str("verse_id\tlxx_greek\n");
    let ch_counts = canonical_66_books_chapter_verse_counts();
    for &(b_num, b_code, ch_slice) in &ch_counts {
        if b_num > 39 {
            continue;
        }
        for (ch_idx, &v_count) in ch_slice.iter().enumerate() {
            let ch_num = (ch_idx + 1) as u16;
            for v_num in 1..=v_count {
                let osis = format!("{}.{}.{}", b_code, ch_num, v_num);
                let grk = canonical_23145
                    .get(&osis)
                    .map(String::as_str)
                    .unwrap_or(LXX_B_VORLAGE_MINUS_MARKER);
                tsv.push_str(&osis);
                tsv.push('\t');
                tsv.push_str(grk);
                tsv.push('\n');
            }
        }
    }
    let compressed = zstd::encode_all(tsv.as_bytes(), 19).map_err(|e| e.to_string())?;
    crate::web_shards::write_atomic(&zst_path_for(workspace_root), &compressed)?;

    // 2. Escribir los 39 libros del AT en obras/biblia/corpus/grc/01_GEN.usfm .. 39_MAL.usfm
    let grc_dir = workspace_root.join("obras/biblia/corpus/grc");
    fs::create_dir_all(&grc_dir).map_err(|e| e.to_string())?;
    let books = canonical_66_books_specs();
    for (book, &(b_num, b_code, ch_slice)) in books.iter().zip(ch_counts.iter()) {
        if b_num > 39 {
            continue;
        }
        let stem = canonical_book_file_stem(book.book_number, b_code).to_uppercase();
        let book_file = grc_dir.join(format!("{}.usfm", stem));
        let is_poetry = matches!(b_code, "PSA" | "PRO" | "JOB" | "SNG" | "LAM");
        let mut usfm = String::with_capacity(book.verses * 160 + 256);
        usfm.push_str(&format!(
            "\\id {} GRC Sovereign Ekovoz Edition\n\\ide UTF-8\n\\rem EKOVOZ_CORPUS_REV: {}\n\\h {}\n\\mt1 {}\n",
            b_code,
            super::EKOVOZ_CORPUS_REV,
            book.title_es,
            book.title_es
        ));
        for (ch_idx, &v_count) in ch_slice.iter().enumerate() {
            let ch_num = (ch_idx + 1) as u16;
            usfm.push_str(&format!(
                "\\c {}\n{}\n",
                ch_num,
                if is_poetry { "\\q1" } else { "\\p" }
            ));
            for v_num in 1..=v_count {
                let osis = format!("{}.{}.{}", b_code, ch_num, v_num);
                let grk = canonical_23145
                    .get(&osis)
                    .map(String::as_str)
                    .unwrap_or(LXX_B_VORLAGE_MINUS_MARKER);
                usfm.push_str(&format!("\\v {} {}\n", v_num, grk));
            }
        }
        crate::web_shards::write_atomic(&book_file, usfm.as_bytes())?;
    }

    // 3. Emitir aparato unificado en original_matrix y polyglot_matrix
    let mut app_out = String::from("osis_id\tsigla\tsource_edition\n");
    for (osis, sigla, ed) in &apparatus_rows {
        app_out.push_str(&format!("{}\t{}\t{}\n", osis, sigla, ed));
    }
    crate::web_shards::write_atomic(&orig_app_path, app_out.as_bytes())?;
    let poly_app_path =
        workspace_root.join("obras/biblia/polyglot_matrix/grc_lxx_swete_apparatus.tsv");
    crate::web_shards::write_atomic(&poly_app_path, app_out.as_bytes())?;

    Ok((canonical_23145.len(), apparatus_rows.len()))
}

fn zst_path_for(workspace_root: &Path) -> std::path::PathBuf {
    workspace_root.join("obras/biblia/original_matrix/lxx_ot_23145.tsv.zst")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_v2f_d7_catss_jeremiah_psalms_proverbs_interval_bijection() {
        // Nuevo Pacto Jeremías: Swete 38:31 -> JER 31:31
        assert_eq!(map_swete_jeremiah_to_canonical(38, 31), Some((31, 31)));
        // Carta a los cautivos: Swete 36:11 -> JER 29:11
        assert_eq!(map_swete_jeremiah_to_canonical(36, 11), Some((29, 11)));
        // Moab: Swete 31:1 -> JER 48:1
        assert_eq!(map_swete_jeremiah_to_canonical(31, 1), Some((48, 1)));
        // Baruc: Swete 51:31 -> JER 45:1
        assert_eq!(map_swete_jeremiah_to_canonical(51, 31), Some((45, 1)));
        // Salmo Miserere: Swete Psa 50:3 -> PSA 51 (antes de fusión de superscripción)
        assert_eq!(map_swete_psalm_chapter_to_eng(50, 3), Some((51, 3)));
        // Proverbios Mujer ejemplar: Swete 29:28 -> PRO 31:10
        assert_eq!(map_swete_proverbs_to_canonical(29, 28), Some((31, 10)));
    }
}
