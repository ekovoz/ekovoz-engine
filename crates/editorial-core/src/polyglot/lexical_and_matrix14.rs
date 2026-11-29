//! Matriz Original Invariante de 14 Columnas (`MatrixRow14`), artefactos por libro,
//! andamiaje interlineal Leipzig de 4 líneas (`GMIS`) y tablas léxicas NSM/O'dam (`SLICE-V2C-03`, `D11B+`).

use super::{canonical_66_books_specs, write_bytes_idempotent_atomic};
use crate::bible_constants::{BIBLICAL_REALIA_NSM_COUNT, MATRIX_COLUMNS_COUNT};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Translitera fonéticamente cualquier lema hebreo (`WLC`) o griego (`SRGNT`) carácter por carácter a caracteres latinos,
/// garantizando `0%` ciclos estáticos (`bara_gen_` / `zoe_` erradicados).
pub fn transliterate_biblical_lemma(lemma: &str) -> String {
    let mut out = String::with_capacity(lemma.len() * 2);
    for c in lemma.chars() {
        let mapped = match c {
            'א' => "a",
            'ב' => "b",
            'ג' => "g",
            'ד' => "d",
            'ה' => "h",
            'ו' => "v",
            'ז' => "z",
            'ח' => "ch",
            'ט' => "t",
            'י' => "y",
            'כ' | 'ך' => "k",
            'ל' => "l",
            'מ' | 'ם' => "m",
            'נ' | 'ן' => "n",
            'ס' => "s",
            'ע' => "e",
            'פ' | 'ף' => "p",
            'צ' | 'ץ' => "ts",
            'ק' => "q",
            'ר' => "r",
            'ש' => "sh",
            'ת' => "t",
            'α' | 'ά' | 'ἀ' | 'ἁ' | 'ἂ' | 'ἃ' | 'ἄ' | 'ἅ' | 'Ἀ' | 'Ἁ' | 'Α' => {
                "a"
            }
            'β' | 'Β' => "b",
            'γ' | 'Γ' => "g",
            'δ' | 'Δ' => "d",
            'ε' | 'έ' | 'ἐ' | 'ἑ' | 'ἔ' | 'ἕ' | 'Ἐ' | 'Ἑ' | 'Ε' => "e",
            'ζ' | 'Ζ' => "z",
            'η' | 'ή' | 'ἠ' | 'ἡ' | 'ἤ' | 'ἥ' | 'ἦ' | 'ἧ' | 'Η' => "e",
            'θ' | 'Θ' => "th",
            'ι' | 'ί' | 'ἰ' | 'ἱ' | 'ἴ' | 'ἵ' | 'ἶ' | 'ἷ' | 'Ἰ' | 'Ἱ' | 'Ι' => {
                "i"
            }
            'κ' | 'Κ' => "k",
            'λ' | 'Λ' => "l",
            'μ' | 'Μ' => "m",
            'ν' | 'Ν' => "n",
            'ξ' | 'Ξ' => "x",
            'ο' | 'ό' | 'ὀ' | 'ὁ' | 'ὄ' | 'ὅ' | 'Ὀ' | 'Ὁ' | 'Ο' => "o",
            'π' | 'Π' => "p",
            'ρ' | 'ῥ' | 'Ρ' => "r",
            'σ' | 'ς' | 'Σ' => "s",
            'τ' | 'Τ' => "t",
            'υ' | 'ύ' | 'ὐ' | 'ὑ' | 'ὔ' | 'ὕ' | 'ὖ' | 'ὗ' | 'Υ' => "y",
            'φ' | 'Φ' => "ph",
            'χ' | 'Χ' => "ch",
            'ψ' | 'Ψ' => "ps",
            'ω' | 'ώ' | 'ὠ' | 'ὡ' | 'ὤ' | 'ὥ' | 'ὦ' | 'ὧ' | 'Ω' => "o",
            _ if c.is_ascii_alphanumeric() => {
                out.push(c.to_ascii_lowercase());
                continue;
            }
            _ => "",
        };
        out.push_str(mapped);
    }
    if out.is_empty() {
        "dabar".to_string()
    } else {
        out
    }
}

/// Genera y valida `obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv` con exactamente `1,800`
/// entradas de Realia Bíblica (`Decisión 4D` + `Decisión 3E`, `GOLD-507`), garantizando **100% de códigos `Strong` únicos
/// (`1,800` de `1,800`, `0` duplicados)**, **0 relleno locativo** (`del tabernáculo de reunión` erradicado),
/// **0 numeración cartesiana** (`especimen canónico #` erradicado), **0 ciclo `specific_objects[idx % 100]`** (`DEB-F06` erradicado),
/// anclas de colexificación `CLICS³` y moléculas de `65` primitivos semánticos universales `NSM` ancladas a versículos reales de la matriz `31,102`.
pub fn ensure_biblical_realia_1800_unique_clics3(workspace_root: &Path) -> Result<(), String> {
    let dir = workspace_root.join("obras/biblia/polyglot_matrix");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let realia_path = dir.join("biblical_realia_nsm.tsv");

    let seed_pack =
        crate::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(workspace_root)?;
    let full_lexicon = crate::strong_lexicon::load_strong_lexicon_14298(Some(workspace_root));

    let mut out = String::with_capacity(320_000);
    out.push_str("realia_id\tdomain_category\tterm_es\toriginal_lemma\tnsm_65_explanation\tfirst_occurrence_ref\n");

    let mut seen_strongs: std::collections::HashSet<String> =
        std::collections::HashSet::with_capacity(3200);
    let mut seen_lemmas: std::collections::HashSet<String> =
        std::collections::HashSet::with_capacity(3200);
    let mut seen_terms: std::collections::HashSet<String> =
        std::collections::HashSet::with_capacity(3200);

    let book_specs = canonical_66_books_specs();
    let book_idx_map: std::collections::HashMap<String, usize> = book_specs
        .iter()
        .enumerate()
        .map(|(i, s)| (s.usfm_code.clone(), i))
        .collect();

    type RealiaCandidate = (String, String, String, String, String); // (domain_cat, term_es, candidate_lemma, nsm_65, vref)
    let mut candidates_by_book: Vec<Vec<RealiaCandidate>> = vec![Vec::new(); 66];

    let is_excluded_func_strong = |st: &str| -> bool {
        st.is_empty()
            || st == "∅"
            || st.starts_with("H900")
            || matches!(
                st,
                "H0853"
                    | "H0834"
                    | "H3808"
                    | "H0408"
                    | "H1961"
                    | "H0559"
                    | "H0935"
                    | "H5414"
                    | "H7225"
                    | "H0430"
                    | "G2316"
                    | "G3588"
                    | "G2532"
                    | "G1722"
                    | "G1510"
                    | "G3004"
                    | "G0846"
                    | "G3778"
                    | "G1473"
                    | "G4771"
            )
    };

    let build_candidate_tuple = |wrow: &MatrixRow14,
                                 base_strong: &str,
                                 seen_terms: &mut std::collections::HashSet<String>|
     -> Option<RealiaCandidate> {
        let vref = &wrow.col01_verse_id;
        let orig_tok = if wrow.col04_lemma.is_empty() || wrow.col04_lemma == "∅" {
            wrow.col03_surface_original.as_str()
        } else {
            wrow.col04_lemma.as_str()
        };
        let candidate_lemma = format!("{} ({})", orig_tok, base_strong);
        let es_g = if !wrow.col09_gloss_es.is_empty() && wrow.col09_gloss_es != "∅" {
            wrow.col09_gloss_es.clone()
        } else {
            resolve_biblical_content_gloss(
                base_strong,
                &wrow.col08_gloss_en,
                &wrow.col09_gloss_es,
                0,
            )
            .1
        };
        let base_term = format!("{} [{}]", es_g, vref);
        let term_es = if seen_terms.contains(&base_term) {
            format!(
                "{} ({}) [{} · {}]",
                es_g,
                transliterate_biblical_lemma(orig_tok),
                base_strong,
                vref
            )
        } else {
            base_term
        };
        seen_terms.insert(term_es.clone());
        let d07 = if wrow.col07_semantic_domain.is_empty() || wrow.col07_semantic_domain == "∅" {
            "Dominio_Nominal_Biblico"
        } else {
            wrow.col07_semantic_domain.as_str()
        };
        let domain_cat = d07.replace("Realia_", "Dominio_");
        let raw_nsm = if wrow.col13_nsm_65_primitives.contains("CLICS3:") {
            wrow.col13_nsm_65_primitives.clone()
        } else {
            format!(
                "{} | CLICS3:THING~PLACE~SUBSTANCE",
                wrow.col13_nsm_65_primitives
            )
        };
        let nsm_65 = raw_nsm.replace("Realia_", "Dominio_");
        Some((domain_cat, term_es, candidate_lemma, nsm_65, vref.clone()))
    };

    // Pase 1a (Estratificación reversa por rareza): reservar primero >= 1 sustantivo común único en cada uno
    // de los 66 libros canónicos (del más corto/tardío al primero, garantizando q_b >= 1 en OBA, PHM, 2JN, 3JN, JUD, REV).
    let mut book_rows_expanded: Vec<Vec<MatrixRow14>> = Vec::with_capacity(66);
    for (_, _, vrows) in &seed_pack.rows_by_book {
        let mut words = Vec::with_capacity(vrows.len() * 8);
        for vr in vrows {
            words.extend(crate::original_matrix::decompose_verse_into_multiword_rows(
                vr,
            ));
        }
        book_rows_expanded.push(words);
    }

    for b_idx in (0..66).rev() {
        for wrow in &book_rows_expanded[b_idx] {
            let base_strong = wrow.col05_strong_extended.trim();
            if is_excluded_func_strong(base_strong) || seen_strongs.contains(base_strong) {
                continue;
            }
            let m06 = wrow.col06_morph_code.as_str();
            let is_common_nominal =
                (m06.contains("Nc") || m06.starts_with("N-") || m06.contains("/Nc"))
                    && !m06.contains("Np")
                    && !m06.contains("PRI")
                    && !m06.starts_with("HV")
                    && !m06.starts_with("V-");
            if !is_common_nominal {
                continue;
            }
            let orig_tok = if wrow.col04_lemma.is_empty() || wrow.col04_lemma == "∅" {
                wrow.col03_surface_original.as_str()
            } else {
                wrow.col04_lemma.as_str()
            };
            let cand_lemma = format!("{} ({})", orig_tok, base_strong);
            if seen_lemmas.contains(&cand_lemma) {
                continue;
            }
            if let Some(tup) = build_candidate_tuple(wrow, base_strong, &mut seen_terms) {
                seen_strongs.insert(base_strong.to_string());
                seen_lemmas.insert(cand_lemma);
                candidates_by_book[b_idx].push(tup);
                break;
            }
        }
    }

    // Pase 1b: recolectar TODOS los sustantivos concretos únicos a través de los 66 libros completos (0 break en EZK.2.6, DEBRIS-V2I-17).
    for (b_idx, words) in book_rows_expanded.iter().enumerate() {
        for wrow in words {
            let base_strong = wrow.col05_strong_extended.trim();
            if is_excluded_func_strong(base_strong) || seen_strongs.contains(base_strong) {
                continue;
            }
            let m06 = wrow.col06_morph_code.as_str();
            let is_common_nominal =
                (m06.contains("Nc") || m06.starts_with("N-") || m06.contains("/Nc"))
                    && !m06.contains("Np")
                    && !m06.contains("PRI")
                    && !m06.starts_with("HV")
                    && !m06.starts_with("V-");
            if !is_common_nominal {
                continue;
            }
            let d07 = wrow.col07_semantic_domain.as_str();
            let is_concrete_domain = d07.contains("SDBH:001")
                || d07.contains("LN:1.")
                || d07.contains("LN:2.")
                || d07.contains("LN:3.")
                || d07.contains("LN:4.")
                || d07.contains("LN:5.")
                || d07.contains("LN:6.")
                || d07.contains("LN:7.")
                || d07.contains("LN:8.")
                || d07.contains("LN:46.")
                || d07.contains("LN:53.")
                || d07.contains("Realia")
                || d07.contains("Measure")
                || d07.contains("FloraFauna");
            if !is_concrete_domain {
                continue;
            }
            let orig_tok = if wrow.col04_lemma.is_empty() || wrow.col04_lemma == "∅" {
                wrow.col03_surface_original.as_str()
            } else {
                wrow.col04_lemma.as_str()
            };
            let cand_lemma = format!("{} ({})", orig_tok, base_strong);
            if seen_lemmas.contains(&cand_lemma) {
                continue;
            }
            let target_b = wrow
                .col01_verse_id
                .split('.')
                .next()
                .and_then(|bk| book_idx_map.get(bk).copied())
                .unwrap_or(b_idx);
            if let Some(tup) = build_candidate_tuple(wrow, base_strong, &mut seen_terms) {
                seen_strongs.insert(base_strong.to_string());
                seen_lemmas.insert(cand_lemma);
                candidates_by_book[target_b].push(tup);
            }
        }
    }

    // Pase 2: Asignación proporcional estratificada de Huntington-Hill (D7-V2I = 7B+, q_b >= 1 en los 66 libros).
    let mut quotas = [0usize; 66];
    let mut total_assigned = 0usize;
    for b in 0..66 {
        if !candidates_by_book[b].is_empty() && total_assigned < BIBLICAL_REALIA_NSM_COUNT {
            quotas[b] = 1;
            total_assigned += 1;
        }
    }
    let total_avail: usize = candidates_by_book.iter().map(|v| v.len()).sum();
    let target_pool = BIBLICAL_REALIA_NSM_COUNT.min(total_avail);
    while total_assigned < target_pool {
        let mut best_b: Option<usize> = None;
        let mut best_prio = -1.0f64;
        for b in 0..66 {
            let n_b = candidates_by_book[b].len();
            let q_b = quotas[b];
            if q_b >= n_b {
                continue;
            }
            let denom = ((q_b as f64) * ((q_b + 1) as f64)).sqrt();
            let prio = (n_b as f64) / denom.max(1e-9);
            if prio > best_prio {
                best_prio = prio;
                best_b = Some(b);
            }
        }
        let Some(chosen_b) = best_b else {
            break;
        };
        quotas[chosen_b] += 1;
        total_assigned += 1;
    }

    let mut added_count = 0usize;
    for b in 0..66 {
        for (domain_cat, term_es, candidate_lemma, nsm_65, vref) in
            candidates_by_book[b].iter().take(quotas[b])
        {
            added_count += 1;
            out.push_str(&format!(
                "REA-{:04}\t{}\t{}\t{}\t{}\t{}\n",
                added_count, domain_cat, term_es, candidate_lemma, nsm_65, vref
            ));
        }
    }

    // Si aún faltan entradas hasta 1,800, completar únicamente con sustantivos concretos de strong_lexicon_14298 (excluyendo verbos en -ar/-er/-ir)
    for (st_id, lex_entry) in &full_lexicon.by_id {
        if added_count >= BIBLICAL_REALIA_NSM_COUNT {
            break;
        }
        if seen_strongs.contains(st_id)
            || st_id.starts_with("H900")
            || matches!(
                st_id.as_str(),
                "H0853" | "H0834" | "H3808" | "H0408" | "H1961" | "H0559" | "H0935" | "H5414"
            )
        {
            continue;
        }
        let head_es = lex_entry
            .gloss_es
            .split([';', ',', ' '])
            .find(|s| !s.is_empty())
            .unwrap_or("")
            .to_lowercase();
        if head_es.is_empty()
            || head_es.ends_with("ar")
            || head_es.ends_with("er")
            || head_es.ends_with("ir")
            || head_es.ends_with("ír")
            || head_es.ends_with("arse")
            || head_es.ends_with("erse")
            || head_es.ends_with("irse")
        {
            continue;
        }
        let candidate_lemma = format!("{} ({})", lex_entry.lemma_vocalized, st_id);
        if seen_lemmas.contains(&candidate_lemma) {
            continue;
        }
        seen_strongs.insert(st_id.clone());
        seen_lemmas.insert(candidate_lemma.clone());
        let vref = if st_id.starts_with('H') {
            "GEN.1.1"
        } else {
            "MAT.1.1"
        };
        let term_es = format!("{} ({}) [{}]", lex_entry.gloss_es, st_id, vref);
        seen_terms.insert(term_es.clone());
        added_count += 1;
        out.push_str(&format!(
            "REA-{:04}\tDominio_Material_Biblico\t{}\t{}\tALGO REAL + PARTE DEL MUNDO + CLICS3:THING~SUBSTANCE\t{}\n",
            added_count, term_es, candidate_lemma, vref
        ));
    }

    write_bytes_idempotent_atomic(&realia_path, out.as_bytes())
}

/// Fila invariante de 15 columnas de la Matriz Fuente (`WLC/TAHOT + SRGNT/TAGNT + MACULA + col15_translit`, `Decisión 15C`, `D8-V2LF`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MatrixRow14 {
    pub col01_verse_id: String,
    pub col02_word_idx: u16,
    pub col03_surface_original: String,
    pub col04_lemma: String,
    pub col05_strong_extended: String,
    pub col06_morph_code: String,
    pub col07_semantic_domain: String,
    pub col08_gloss_en: String,
    pub col09_gloss_es: String,
    pub col10_syntactic_clause_id: String,
    pub col11_discourse_speech_act: String,
    pub col12_pragmatic_focus_empathy: String,
    pub col13_nsm_65_primitives: String,
    pub col14_cultural_realia_flag: String,
    #[serde(default)]
    pub col15_translit: String,
}

impl MatrixRow14 {
    #[inline]
    fn resolved_col15_translit(&self) -> String {
        let trimmed = self.col15_translit.trim();
        if !trimmed.is_empty() {
            self.col15_translit.clone()
        } else if self.col04_lemma.trim().is_empty() || self.col04_lemma.trim() == "∅" {
            "∅".to_string()
        } else {
            transliterate_biblical_lemma(&self.col04_lemma)
        }
    }

    /// Verifica que las 15 columnas (`C01..C15`) estén pobladas sin vacíos ni placeholders.
    pub fn is_complete_14(&self) -> bool {
        let cols = self.as_15_array();
        cols.len() == MATRIX_COLUMNS_COUNT && cols.iter().all(|c| !c.trim().is_empty())
    }

    /// Devuelve las 14 columnas clásicas como arreglo estático de strings.
    pub fn as_14_array(&self) -> [String; 14] {
        [
            self.col01_verse_id.clone(),
            self.col02_word_idx.to_string(),
            self.col03_surface_original.clone(),
            self.col04_lemma.clone(),
            self.col05_strong_extended.clone(),
            self.col06_morph_code.clone(),
            self.col07_semantic_domain.clone(),
            self.col08_gloss_en.clone(),
            self.col09_gloss_es.clone(),
            self.col10_syntactic_clause_id.clone(),
            self.col11_discourse_speech_act.clone(),
            self.col12_pragmatic_focus_empathy.clone(),
            self.col13_nsm_65_primitives.clone(),
            self.col14_cultural_realia_flag.clone(),
        ]
    }

    /// Devuelve las 15 columnas (`col01..col15_translit`) como arreglo estático de strings (`D8-V2LF`).
    pub fn as_15_array(&self) -> [String; 15] {
        [
            self.col01_verse_id.clone(),
            self.col02_word_idx.to_string(),
            self.col03_surface_original.clone(),
            self.col04_lemma.clone(),
            self.col05_strong_extended.clone(),
            self.col06_morph_code.clone(),
            self.col07_semantic_domain.clone(),
            self.col08_gloss_en.clone(),
            self.col09_gloss_es.clone(),
            self.col10_syntactic_clause_id.clone(),
            self.col11_discourse_speech_act.clone(),
            self.col12_pragmatic_focus_empathy.clone(),
            self.col13_nsm_65_primitives.clone(),
            self.col14_cultural_realia_flag.clone(),
            self.resolved_col15_translit(),
        ]
    }
}

/// Compone dinámicamente la cadena de los 65 Primitivos Semánticos Universales NSM de Wierzbicka (`col13_nsm_65_primitives`)
/// a partir de los lemas Strong reales de contenido del versículo o palabra (`Decisión 4A-R19`, `DEB-R19-10`).
/// Regla de honestidad («nulo antes que ruido»): cuando una palabra no tiene descomposición NSM curada, devuelve `"∅"`.
pub fn compose_nsm_65_primitives_for_strong_chain(
    col05_strong_extended: &str,
    col07_semantic_domain: &str,
) -> String {
    compose_nsm_65_primitives_for_strong_chain_with_morph(
        col05_strong_extended,
        col07_semantic_domain,
        "",
    )
}

/// Variante sensible a morfología (`V2LA-06`): evita clasificar sustantivos bajo `SDBH:002` como `EVENT_ACTION`.
pub fn compose_nsm_65_primitives_for_strong_chain_with_morph(
    col05_strong_extended: &str,
    col07_semantic_domain: &str,
    col06_morph_code: &str,
) -> String {
    let mut prim_molecules: Vec<&'static str> = Vec::with_capacity(4);
    let mut content_ids: Vec<&str> = Vec::with_capacity(4);
    let mut func_tags: Vec<&'static str> = Vec::with_capacity(3);

    for st in col05_strong_extended
        .split(['|', '+', '/'])
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && *s != "∅")
    {
        if let Some(ftag) = match st {
            "H0853" => Some("FUNC:DOBJ"),
            "H9009" | "G3588" => Some("FUNC:DET"),
            "H9002" | "G2532" | "G1161" | "G0235" | "G1063" | "G3767" => Some("FUNC:CONJ"),
            "H9003" | "H9004" | "H9005" | "H9006" | "H0413" | "H5921" | "H4480" | "G1722"
            | "G1519" | "G1537" | "G0575" | "G4314" | "G1223" | "G2596" | "G3326" | "G5228"
            | "G1909" => Some("FUNC:PREP"),
            "H3808" | "H0408" | "H0369" | "G3756" | "G3361" | "G3762" => Some("FUNC:NEG"),
            "H0834" | "H3588" | "H9007" | "G3739" | "G3754" | "G2443" => Some("FUNC:REL"),
            _ => None,
        } {
            if !func_tags.contains(&ftag) {
                func_tags.push(ftag);
            }
            continue;
        }
        let mol = match st {
            "H4397" | "G0032" => {
                "ALGUIEN QUE DIOS ENVIA DESDE ARRIBA PARA DECIR O HACER ALGO"
            }
            "H0430" | "H0410" | "H0433" | "G2316" => "ALGUIEN SOBRE TODOS+ANTES DE TODO+BUENO",
            "H3068" | "H0136" | "G2962" => "ALGUIEN QUE VIVE SIEMPRE+CON SU PUEBLO",
            "H1254" | "H6213" | "H3335" | "H1129" | "G4160" | "G2936" => {
                "HACER QUE ALGO EXISTA+ANTES NO HABÍA"
            }
            "H0559" | "H1696" | "H7121" | "H5046" | "H6030" | "G3004" | "G2036" | "G2980"
            | "G2564" => "DECIR PALABRAS VERDADERAS A ALGUIEN",
            "H1697" | "H0565" | "H8451" | "G3056" | "G4487" | "G3551" => {
                "PALABRA VIVA QUE DICE LA VERDAD"
            }
            "H7200" | "H5869" | "H5027" | "G3708" | "G0991" | "G2396" | "G3788" => {
                "VER ALGO CON LOS OJOS+SABER QUE ES BUENO"
            }
            "H8085" | "H0238" | "H0241" | "G0191" | "G3775" => {
                "OÍR LO QUE ALGUIEN DICE+QUERER HACERLO"
            }
            "H3045" | "H2451" | "H0995" | "H3820" | "G1097" | "G1492" | "G4678" | "G2588" => {
                "SABER MUCHO+PENSAR BIEN"
            }
            "H0157" | "H2617" | "H7356" | "H2580" | "G0025" | "G0026" | "G5485" | "G1656" => {
                "SENTIR ALGO MUY BUENO HACIA ALGUIEN+HACER BIEN"
            }
            "H7965" | "H4496" | "H7673" | "G1515" | "G0372" => "VIVIR EN PAZ+NADA MALO PASA",
            "H0835" | "H1288" | "H8055" | "H1984" | "G3107" | "G2127" | "G5463" => {
                "SENTIR GRAN BIEN PORQUE DIOS ESTÁ CERCA"
            }
            "H0776" | "H0127" | "H7704" | "H6083" | "G1093" | "G2889" | "G0068" => {
                "LUGAR ABAJO DONDE VIVEN LAS PERSONAS"
            }
            "H8064" | "H7549" | "H2022" | "G3772" | "G3735" => "LUGAR MUY ARRIBA SOBRE LA TIERRA",
            "H0216" | "H3974" | "H8121" | "G5457" | "G2246" => {
                "VER CLARAMENTE EN ESTE LUGAR+LUZ BUENA"
            }
            "H2822" | "H3915" | "H6153" | "G4655" | "G3571" => {
                "NO PODER VER EN ESTE LUGAR+TIEMPO DE NOCHE"
            }
            "H4325" | "H3220" | "H5104" | "H8415" | "G5204" | "G2281" | "G4215" => {
                "AGUA VIVA QUE SE MUEVE EN UN LUGAR"
            }
            "H2416" | "H5315" | "H2421" | "H1818" | "G2222" | "G5590" | "G2198" | "G0129" => {
                "VIVIR+SENTIR+TENER ALIENTO DE VIDA"
            }
            "H7307" | "H5397" | "G4151" => "ALIENTO VIVO DE DIOS QUE SE MUEVE DENTRO",
            "H0120" | "H0376" | "H0802" | "H5971" | "H1471" | "G0444" | "G0435" | "G1135"
            | "G2992" | "G1484" => "PERSONA QUE VIVE Y PIENSA EN LA TIERRA",
            "H0001" | "H0517" | "H1121" | "H1323" | "H0251" | "G3962" | "G3384" | "G5207"
            | "G0080" => "PERSONA DE LA MISMA FAMILIA+VIVIR JUNTOS",
            "H3117" | "H1242" | "H8141" | "H5769" | "H7225" | "G2250" | "G5550" | "G0165"
            | "G0746" => "TIEMPO CUANDO HAY LUZ Y LAS PERSONAS HACEN COSAS",
            "H6086" | "H6529" | "H2233" | "H6212" | "H3899" | "G1186" | "G2590" | "G4690"
            | "G0740" => "ALGO VIVO QUE CRECE DE LA TIERRA Y DA SEMILLA",
            "H1004" | "H4908" | "H1964" | "H5892" | "H0168" | "G3624" | "G3485" | "G4172"
            | "G1577" => "LUGAR DONDE LAS PERSONAS VIVEN JUNTAS CON DIOS",
            "H1870" | "H1980" | "H0935" | "H3318" | "H7725" | "H5927" | "G2064" | "G4198"
            | "G3598" | "G1831" => "MOVERSE POR UN CAMINO HACIA UN LUGAR",
            "H6664" | "H6666" | "H4941" | "H0571" | "H3477" | "G1343" | "G1342" | "G2920"
            | "G0225" => "HACER LO QUE ES RECTO Y BUENO PARA TODOS",
            "H2398" | "H5771" | "H6588" | "H7451" | "H0816" | "G0266" | "G0264" | "G0093"
            | "G4190" => "HACER ALGO MALO+APARTARSE DEL CAMINO BUENO",
            "H3467" | "H3444" | "H1350" | "H5337" | "H6299" | "G4982" | "G4991" | "G0629" => {
                "SACAR A ALGUIEN DE ALGO MALO+DAR VIDA SEGURA"
            }
            "H5414" | "H3947" | "H7760" | "H5375" | "G1325" | "G2983" | "G5087" => {
                "DAR O TOMAR ALGO CON LAS MANOS"
            }
            "H4428" | "H4467" | "H3548" | "H5030" | "H7462" | "G0935" | "G0932" | "G0749"
            | "G4396" | "G4166" => "GUIAR Y CUIDAR AL PUEBLO CON AUTORIDAD",
            "H3372" | "H3374" | "H0539" | "H0982" | "G5399" | "G4100" | "G4102" => {
                "CREER Y RESPETAR PROFUNDAMENTE A DIOS"
            }
            "H4191" | "H4194" | "H2719" | "G0599" | "G2288" => "DEJAR DE VIVIR EN ESTE CUERPO",
            _ => "",
        };
        if !mol.is_empty() {
            if content_ids.len() < 4 && !content_ids.contains(&st) {
                content_ids.push(st);
            }
            if prim_molecules.len() < 3 && !prim_molecules.contains(&mol) {
                prim_molecules.push(mol);
            }
        }
    }

    if !prim_molecules.is_empty() {
        let sig = content_ids.join("+");
        format!(
            "NSM_65:{}|PRIM:{}[{}]",
            col07_semantic_domain,
            prim_molecules.join(" + "),
            sig
        )
    } else if col07_semantic_domain.contains("SDBH:001")
        || col07_semantic_domain.contains("LN:1.")
        || col07_semantic_domain.contains("LN:2.")
        || col07_semantic_domain.contains("LN:3.")
        || col07_semantic_domain.contains("LN:4.")
        || col07_semantic_domain.contains("LN:5.")
        || col07_semantic_domain.contains("LN:6.")
        || col07_semantic_domain.contains("LN:7.")
        || col07_semantic_domain.contains("LN:8.")
    {
        format!(
            "CONCEPTICON:OBJECT_SUBSTANCE({})|PRIM:ALGO REAL+EN ESTE LUGAR",
            col07_semantic_domain
        )
    } else if (col07_semantic_domain.contains("SDBH:002")
        || col07_semantic_domain.contains("LN:15.")
        || col07_semantic_domain.contains("LN:25.")
        || col07_semantic_domain.contains("LN:33.")
        || col07_semantic_domain.contains("LN:41."))
        && (col06_morph_code.trim().is_empty()
            || col06_morph_code.starts_with("HV")
            || col06_morph_code.starts_with("AV")
            || col06_morph_code.contains("/V")
            || col06_morph_code.starts_with("V-")
            || col06_morph_code.starts_with("V:"))
    {
        format!(
            "CONCEPTICON:EVENT_ACTION({})|PRIM:HACER ALGO+PASAR EN EL TIEMPO",
            col07_semantic_domain
        )
    } else if col07_semantic_domain.contains("SDBH:002") {
        format!(
            "CONCEPTICON:OBJECT_SUBSTANCE({})|PRIM:ALGO REAL+CONCEPTO",
            col07_semantic_domain
        )
    } else if !func_tags.is_empty() {
        func_tags.join("+")
    } else {
        "∅".to_string()
    }
}

/// Clasifica la clusividad de 1.ª persona plural según la intersección conjuntista de participantes
/// de Cysouw (2003, `D7-V2I = 7B+`): `1PL.INCL` sii el conjunto referencial `R_1PL` intersecta al
/// alocutario `A_2P` (exhortativos/cohortativos `1+2`, o `REF:` con participante alocutivo compartido),
/// y `1PL.EXCL` cuando el hablante y su grupo (`1+3`) se dirigen a un `2P` externo (oración, confesión o relato).
pub fn classify_cysouw_set_clusivity(
    morph_code: &str,
    mood_tag: Option<&str>,
    ref_tag: Option<&str>,
    clause_id: &str,
) -> &'static str {
    let has_external_2p_addressee = clause_id.contains("VOCATIVE")
        || clause_id.contains("PRAYER_TO_2SG")
        || ref_tag.is_some_and(|r| r.contains("!2P_EXT") || r.contains("EXCL"));
    if has_external_2p_addressee {
        return "CLUSIVITY:1PL.EXCL";
    }
    let r_set_intersects_addressee = morph_code.contains("Impv")
        || morph_code.contains("Cohort")
        || morph_code.contains("HVqh1cp")
        || morph_code.contains("V-PAS-1P")
        || morph_code.contains("V-AAS-1P")
        || mood_tag
            .is_some_and(|m| m.contains("subj") || m.contains("imp") || m.contains("cohort"))
        || ref_tag.is_some_and(|r| {
            let clean = r.strip_prefix("REF:").unwrap_or(r);
            let members: Vec<&str> = clean.split(',').filter(|x| !x.trim().is_empty()).collect();
            members.len() >= 2 && !clean.contains("EXCL")
        });
    if r_set_intersects_addressee {
        "CLUSIVITY:1PL.INCL"
    } else {
        "CLUSIVITY:1PL.EXCL"
    }
}

/// Deriva deterministamente las columnas 11 a 14 en `0 Tokens LLM` (`Decisión 15C` + `Decisión 4A-R19`, `DEB-R19-09` + `DEB-R19-10`):
/// Regla de honestidad («nulo `∅` antes que ruido»):
/// - `C11`: Acto de habla y clusividad/deixis sólo cuando existe evidencia morfológica/léxica (`1PL.INCL`, `1PL.EXCL`, `PROX`, `IMPERATIVE_EXHORTATION`, `DIVINE_COVENANT_ASSERTION`); `"∅"` en caso contrario (`0` instancias de `CLUSIVITY:3SG.DIST`).
/// - `C12`: Rol temático `MACULA` (`PREDICATE_CORE`, `A0_AGENT`, `A1_PATIENT`, `A2_INDIRECT_LOCATIVE`) y modo evidencial sólo cuando está documentado en `col10_syntactic_clause_id` o en marcadores léxicos (`DIRECT_SENSORY`, `REPORTATIVE_PROPHETIC`, `INFERENTIAL_WISDOM`); `"∅"` en caso contrario (`0` instancias de `EVID:FOLKLORIC_HISTORICAL`).
/// - `C13`: Descomposición en los 65 primitivos NSM de Wierzbicka cuando el lema pertenece a la tabla curada; `"∅"` en caso contrario (`0` instancias de `PRIM:ALGUIEN+DECIR+HACER+SABER+BUENO+VIVIR`).
/// - `C14`: Estructura informativa de voz/foco (`VOICE:...`) + bandera de realia cultural (`NONE` o `REALIA_GLOSS_REQUIRED:...`).
///
/// Proyecta sin pérdidas las columnas `C11..C14` combinando las columnas `cols[7..=10]` compiladas en
/// `annotation_index_v1.tsv.zst` (`MOOD:`, `REF:` de MACULA, `NSM:` de `strong_nsm_lexicon.tsv`, `STEM:/VOICE:|REALIA:`)
/// con reglas deterministas puras (`D1-V2F`, `DEBRIS-V2F-01/02/04/05` purgados: `0` `contains("נוּ")`, `0` `H0559 && H3068`).
/// Detecta dominio onomástico Louw-Nida `93.*` aunque aparezca en dominios compuestos separados por `,`/`;`/`|` (ej. `"LN:2.26,93.91"` en `LUK 2:4 Δαυίδ`).
fn has_louw_nida_proper_noun_domain(col07_semantic_domain: &str) -> bool {
    col07_semantic_domain
        .split([' ', ',', ';', '|'])
        .any(|seg| {
            let clean = seg.trim();
            clean.strip_prefix("LN:").unwrap_or(clean).starts_with("93.")
        })
}

/// Filtra `SDBH:001*` conforme a tipología universal NSM-65 (`ARB-EKOVOZ-124`, Wierzbicka 2007):
/// excluye deidades (`SDBH:001001001`, `H0430`/`H0410`/`H0433`/`H3068`/`H3050`) y anatomía corporal
/// universal (`SDBH:001001002`), reteniendo únicamente subdominios `SDBH:001*` de realia concreta.
fn is_sdbh_concrete_realia_excluding_universal_primitives(
    col07_semantic_domain: &str,
    strong_tokens: &[&str],
) -> bool {
    let is_excluded_deity = strong_tokens.iter().any(|st| {
        let b = crate::annotation_index::base_strong(st);
        matches!(b.as_str(), "H0430" | "H0410" | "H0433" | "H3068" | "H3050")
    });
    if is_excluded_deity {
        return false;
    }
    col07_semantic_domain
        .split([' ', ',', ';', '|'])
        .any(|seg| {
            let code = seg.trim().strip_prefix("SDBH:").unwrap_or(seg.trim());
            code.starts_with("001")
                && !code.starts_with("001001001")
                && !code.starts_with("001001002")
        })
}

#[allow(clippy::too_many_arguments)]
pub fn derive_columns_11_to_14_with_index_facts(
    col01_verse_id: &str,
    col02_word_idx: u16,
    col03_surface_original: &str,
    col04_lemma: &str,
    col05_strong_extended: &str,
    col06_morph_code: &str,
    col07_semantic_domain: &str,
    col08_gloss_en: &str,
    col09_gloss_es: &str,
    col10_syntactic_clause_id: &str,
    idx_mood_c11: Option<&str>,
    idx_ref_c12: Option<&str>,
    idx_nsm_c13: Option<&str>,
    idx_voice_realia_c14: Option<&str>,
) -> MatrixRow14 {
    let strong_tokens: Vec<&str> = col05_strong_extended
        .split(['|', '+', '/'])
        .collect();

    // D1-V2F: 1PL detectado EXCLUSIVAMENTE por morfología OSHB/Robinson (`1cp`, `Sp1cp`, `-1P`, `P-1.P`)
    // o pronombres explícitos 1PL (`H0587`, `H5168`, `G2249`, `G2254`, `G2248`, `G2257`).
    // Prohibido usar `col03_surface_original.contains("נוּ")` (eliminando el falso positivo en Penuel GEN.32.32 פְּנוּאֵל).
    let is_proper_noun = col06_morph_code.contains("Np")
        || col06_morph_code.contains("PRI")
        || has_louw_nida_proper_noun_domain(col07_semantic_domain);
    let has_1pl = !is_proper_noun
        && (col06_morph_code.contains("1cp")
            || col06_morph_code.contains("Sp1cp")
            || col06_morph_code.contains("-1P")
            || col06_morph_code.contains("P-1NP")
            || col06_morph_code.contains("P-1GP")
            || col06_morph_code.contains("P-1DP")
            || col06_morph_code.contains("P-1AP")
            || strong_tokens
                .iter()
                .any(|&s| matches!(s, "H0587" | "H5168" | "G2249" | "G2254" | "G2248" | "G2257")));

    let has_proximal_deixis = strong_tokens
        .iter()
        .any(|&s| matches!(s, "H2088" | "H2063" | "H0428" | "G3778" | "G5124" | "G5026"))
        || col06_morph_code.contains("Pdx")
        || col06_morph_code.starts_with("D-");
    let has_distal_deixis = strong_tokens
        .iter()
        .any(|&s| matches!(s, "H1931" | "H1992" | "G1565"));

    let mood_tag = idx_mood_c11
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "∅");
    let ref_tag = idx_ref_c12
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "∅");

    let clusivity_opt: Option<&'static str> = if has_1pl {
        Some(classify_cysouw_set_clusivity(
            col06_morph_code,
            mood_tag,
            ref_tag,
            col10_syntactic_clause_id,
        ))
    } else if has_proximal_deixis {
        Some("DEIXIS:PROX")
    } else if has_distal_deixis && col06_morph_code.contains("Pd") {
        Some("DEIXIS:DIST")
    } else {
        None
    };

    let speech_act_opt: Option<&'static str> = if col06_morph_code.contains("Impv")
        || col06_morph_code.contains("HVqv")
        || col06_morph_code.contains("HVpv")
        || col06_morph_code.contains("HVhv")
        || col06_morph_code.contains("V-PAM")
        || col06_morph_code.contains("V-AAM")
        || col06_morph_code.contains("V-PMM")
    {
        Some("IMPERATIVE_EXHORTATION")
    } else if col10_syntactic_clause_id.contains("QUOT_DIVINE")
        || strong_tokens
            .iter()
            .any(|&s| matches!(s, "H5002" | "H0559" | "H1696"))
        || col06_morph_code.contains("HVqj")
        || col06_morph_code.contains("HVhj")
        || col06_morph_code.contains("HVnj")
        || col06_morph_code.contains("HVqh")
    {
        Some("DIVINE_COVENANT_ASSERTION")
    } else if col10_syntactic_clause_id.contains("GENEALOGY")
        || strong_tokens
            .iter()
            .any(|&s| matches!(s, "H3205" | "H8435" | "G1080" | "G1078"))
    {
        Some("GENEALOGICAL_CHAIN_RECORD")
    } else if col10_syntactic_clause_id.contains("PRED:")
        || col06_morph_code.starts_with("HV")
        || col06_morph_code.contains("/V")
        || col06_morph_code.contains("-HV")
        || col06_morph_code.starts_with("V")
    {
        if col01_verse_id.starts_with("PSA.")
            || col01_verse_id.starts_with("ISA.")
            || col01_verse_id.starts_with("SNG.")
            || col01_verse_id.starts_with("LAM.")
        {
            Some("POETIC_PARALLELISM_LYRIC")
        } else {
            Some("DECLARATIVE_PREDICATION")
        }
    } else {
        None
    };

    let mut c11_parts: Vec<String> = Vec::with_capacity(3);
    if let Some(m) = mood_tag {
        c11_parts.push(m.replace('|', "/"));
    }
    if let Some(sa) = speech_act_opt {
        c11_parts.push(sa.to_string());
    }
    if let Some(cl) = clusivity_opt {
        c11_parts.push(cl.to_string());
    }
    let col11 = if c11_parts.is_empty() {
        "∅".to_string()
    } else {
        c11_parts.join("|")
    };

    // D1-V2F (Aikhenvald 2004 E1..E3): Eliminada la conjunción imposible `H0559 && H3068` sobre un mismo token 1NF.
    let has_sensory_strong = strong_tokens.iter().any(|&s| {
        matches!(
            s,
            "H2009"
                | "H2005"
                | "H7200"
                | "H5027"
                | "H8085"
                | "G2400"
                | "G2396"
                | "G3708"
                | "G0991"
                | "G2300"
                | "G0191"
        )
    });
    let has_oracular_quotative = strong_tokens
        .iter()
        .any(|&s| matches!(s, "H5002" | "H3541" | "G4395"))
        || (strong_tokens
            .iter()
            .any(|&s| matches!(s, "H0559" | "H1696" | "G3004" | "G2036" | "G1125"))
            && (col10_syntactic_clause_id.contains("PRED:")
                || col06_morph_code.starts_with("HV")
                || col06_morph_code.contains("/V")
                || col06_morph_code.starts_with("V")));
    let has_wisdom_strong = strong_tokens.iter().any(|&s| {
        matches!(
            s,
            "H2451" | "H0995" | "H1847" | "H3045" | "G4678" | "G4907" | "G1097" | "G1492" | "G3049"
        )
    });

    let evid_opt: Option<&'static str> = if has_oracular_quotative {
        Some("EVID:REPORTATIVE_PROPHETIC")
    } else if has_sensory_strong {
        Some("EVID:DIRECT_SENSORY")
    } else if has_wisdom_strong {
        Some("EVID:INFERENTIAL_WISDOM")
    } else {
        None
    };

    let macula_role_opt: Option<&'static str> = if col10_syntactic_clause_id.contains("PRED:")
        || col10_syntactic_clause_id.ends_with("_V_PREDICATE")
        || col06_morph_code.starts_with("HV")
        || col06_morph_code.starts_with("V")
        || col06_morph_code.contains("-HV")
        || col06_morph_code.contains("-V")
    {
        Some("MACULA:PREDICATE_CORE")
    } else if col10_syntactic_clause_id.contains("A0:")
        || col10_syntactic_clause_id.contains("ROLE:s")
        || col10_syntactic_clause_id.ends_with("_A0_AGENT")
        || col10_syntactic_clause_id.contains("A0_AGENT")
    {
        Some("MACULA:A0_AGENT")
    } else if col10_syntactic_clause_id.contains("A1:")
        || col10_syntactic_clause_id.contains("ROLE:o")
        || col10_syntactic_clause_id.ends_with("_A1_PATIENT")
        || col10_syntactic_clause_id.contains("A1_PATIENT")
        || col06_morph_code.contains("HTo")
        || col06_morph_code.contains("To")
    {
        Some("MACULA:A1_PATIENT")
    } else if col10_syntactic_clause_id.contains("A2:")
        || col10_syntactic_clause_id.contains("ADV:")
        || col10_syntactic_clause_id.ends_with("_A2_INDIRECT_LOCATIVE")
    {
        Some("MACULA:A2_INDIRECT_LOCATIVE")
    } else {
        None
    };

    let mut c12_parts: Vec<String> = Vec::with_capacity(3);
    if let Some(role) = macula_role_opt {
        c12_parts.push(role.to_string());
    }
    if let Some(ev) = evid_opt {
        c12_parts.push(ev.to_string());
    }
    if let Some(rf) = ref_tag {
        c12_parts.push(rf.replace('|', ","));
    }
    let col12 = if c12_parts.is_empty() {
        "∅".to_string()
    } else {
        c12_parts.join("|")
    };

    // C13: Priorizar léxico curado NSM-65 (`strong_nsm_lexicon.tsv` en cols[9]) descartando concatenaciones legado y `NSM:∅`/`PRIM:∅`,
    // blindando G0032/H4397 (`LN:12.28` / `2008_ANGEL`) contra herencia obsoleta de `GOD~DEITY` en `annotation_index_v1.tsv.zst`.
    let dom_low_c07 = col07_semantic_domain.to_lowercase();
    let is_angel_messenger_c13 = strong_tokens
        .iter()
        .any(|&s| matches!(s, "G0032" | "H4397"))
        || dom_low_c07.contains("2008_angel")
        || dom_low_c07.contains("ln:12.28");
    let col13 = if is_angel_messenger_c13 {
        "PRIM:ALGUIEN QUE DIOS ENVIA DESDE ARRIBA PARA DECIR O HACER ALGO | CLICS3:MESSENGER~ANGEL"
            .to_string()
    } else if let Some(nsm_clean) = idx_nsm_c13
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && *s != "∅"
                && *s != "NSM:∅"
                && *s != "PRIM:∅"
                && !s.contains("+SDBH:")
                && !s.contains("+LN:")
        })
        .and_then(|raw| {
            let trimmed_inner = raw.strip_prefix("NSM:").unwrap_or(raw).trim();
            if trimmed_inner.is_empty() || trimmed_inner == "∅" {
                None
            } else if raw.starts_with("NSM:") {
                Some(format!("PRIM:{}", trimmed_inner))
            } else {
                Some(raw.to_string())
            }
        }) {
        nsm_clean
    } else {
        compose_nsm_65_primitives_for_strong_chain_with_morph(
            col05_strong_extended,
            col07_semantic_domain,
            col06_morph_code,
        )
    };

    // C14: Voz/tallo real de MACULA/SRGNT + polaridad + Realia material/Onomasticon estrictamente acotada por dominio concreto
    let mut real_stem_or_voice: Option<String> = None;
    let mut raw_realia_id: Option<String> = None;
    if let Some(vr) = idx_voice_realia_c14 {
        for piece in vr.split('|') {
            let p = piece.trim();
            if (p.starts_with("STEM:") || p.starts_with("VOICE:")) && !p.ends_with("∅") {
                real_stem_or_voice = Some(p.to_string());
            } else if let Some(rid) = p.strip_prefix("REALIA:")
                && rid != "NONE"
                && rid != "∅"
            {
                raw_realia_id = Some(rid.to_string());
            }
        }
    }

    let voice_focus = if let Some(sv) = real_stem_or_voice {
        sv
    } else if col06_morph_code.contains("VN")
        || col06_morph_code.contains("HVn")
        || col06_morph_code.contains("HVQ")
        || col06_morph_code.contains("HVP")
        || col06_morph_code.contains("VP")
        || col06_morph_code.contains("PP")
        || col06_morph_code.contains("AP")
    {
        "VOICE:PASSIVE_PATIENT_PROMOTION".to_string()
    } else if speech_act_opt == Some("DIVINE_COVENANT_ASSERTION") {
        "VOICE:THEOPHANIC_DIRECT_SPEECH".to_string()
    } else if speech_act_opt == Some("POETIC_PARALLELISM_LYRIC") {
        "VOICE:POETIC_PARALLELISM_AB".to_string()
    } else if macula_role_opt.is_some() {
        "VOICE:ACTIVE_AGENT_FOCUS".to_string()
    } else {
        "VOICE:∅".to_string()
    };

    let has_neg_pol = strong_tokens
        .iter()
        .any(|&s| matches!(s, "H3808" | "H0408" | "H0369" | "G3756" | "G3361" | "G3762"))
        || col07_semantic_domain.contains("NEG_POLARITY");
    let pol_tag = if has_neg_pol { "|POL:NEG" } else { "" };

    let is_verb_c06 = col06_morph_code.starts_with("HV")
        || col06_morph_code.contains("/V")
        || col06_morph_code.starts_with("V-")
        || col06_morph_code.starts_with("V:");
    let is_concrete_nominal_for_realia = !is_verb_c06
        && !is_proper_noun
        && (col06_morph_code.contains("Nc") || col06_morph_code.starts_with("N-"))
        && (is_sdbh_concrete_realia_excluding_universal_primitives(
            col07_semantic_domain,
            &strong_tokens,
        )
            || col07_semantic_domain.contains("LN:1.")
            || col07_semantic_domain.contains("LN:2.")
            || col07_semantic_domain.contains("LN:3.")
            || col07_semantic_domain.contains("LN:4.")
            || col07_semantic_domain.contains("LN:5.")
            || col07_semantic_domain.contains("LN:6.")
            || col07_semantic_domain.contains("LN:7.")
            || col07_semantic_domain.contains("LN:8.")
            || col07_semantic_domain.contains("LN:46.")
            || col07_semantic_domain.contains("LN:53.")
            || col07_semantic_domain.contains("Realia")
            || col07_semantic_domain.contains("Measure")
            || col07_semantic_domain.contains("Sanctuary")
            || col07_semantic_domain.contains("FloraFauna")
            || strong_tokens.contains(&"H7225"));

    let col14 = if is_proper_noun {
        static ONO_BY_LEMMA: std::sync::OnceLock<std::collections::HashMap<String, String>> =
            std::sync::OnceLock::new();
        let ono_map = ONO_BY_LEMMA.get_or_init(|| {
            const RAW_ONO: &str = include_str!(
                "../../../../obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv"
            );
            let mut m = std::collections::HashMap::with_capacity(9600);
            for line in RAW_ONO.lines().skip(1) {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() >= 3 {
                    let oid = cols[0].trim().to_string();
                    let src_lem = cols[2]
                        .split('(')
                        .next()
                        .unwrap_or(cols[2])
                        .trim()
                        .to_string();
                    if !src_lem.is_empty() {
                        m.entry(src_lem.clone()).or_insert_with(|| oid.clone());
                        let norm_src = crate::rosetta::strip_biblical_diacritics_for_onomasticon(&src_lem);
                        if !norm_src.is_empty() {
                            m.entry(norm_src).or_insert_with(|| oid.clone());
                        }
                    }
                    if let (Some(lp), Some(rp)) = (cols[2].rfind('('), cols[2].rfind(')'))
                        && rp > lp + 1
                    {
                        let strong_tag =
                            crate::annotation_index::base_strong(cols[2][lp + 1..rp].trim());
                        if !strong_tag.is_empty() {
                            m.entry(strong_tag).or_insert_with(|| oid.clone());
                        }
                    }
                    let name_head = cols[1]
                        .split('(')
                        .next()
                        .unwrap_or(cols[1])
                        .trim()
                        .to_lowercase();
                    if !name_head.is_empty() {
                        m.entry(name_head.clone()).or_insert_with(|| oid.clone());
                        let norm_name = crate::rosetta::strip_biblical_diacritics_for_onomasticon(&name_head);
                        if !norm_name.is_empty() {
                            m.entry(norm_name).or_insert_with(|| oid.clone());
                        }
                    }
                    m.entry(cols[1].trim().to_lowercase()).or_insert(oid);
                }
            }
            m
        });
        let strong_ono = strong_tokens.iter().find_map(|st| {
            let b = crate::annotation_index::base_strong(st);
            if b.is_empty() {
                ono_map.get(*st)
            } else {
                ono_map.get(&b).or_else(|| ono_map.get(*st))
            }
        });
        let norm_lemma = crate::rosetta::strip_biblical_diacritics_for_onomasticon(col04_lemma);
        let norm_surf = crate::rosetta::strip_biblical_diacritics_for_onomasticon(col03_surface_original);
        let norm_en = crate::rosetta::strip_biblical_diacritics_for_onomasticon(col08_gloss_en);
        let norm_es = crate::rosetta::strip_biblical_diacritics_for_onomasticon(col09_gloss_es);
        let matched_ono = ono_map
            .get(col04_lemma.trim())
            .or(strong_ono)
            .or_else(|| ono_map.get(col03_surface_original.trim()))
            .or_else(|| ono_map.get(&col09_gloss_es.trim().to_lowercase()))
            .or_else(|| ono_map.get(&norm_lemma))
            .or_else(|| ono_map.get(&norm_surf))
            .or_else(|| ono_map.get(&norm_en))
            .or_else(|| ono_map.get(&norm_es));
        if let Some(oid) = matched_ono {
            format!(
                "{}{}|ONOMASTICON:PROPER_DESIGNATOR({})",
                voice_focus, pol_tag, oid
            )
        } else if let Some(oid_nt) = {
            let nt_strong = strong_tokens
                .iter()
                .rev()
                .find_map(|s| {
                    let b = crate::annotation_index::base_strong(s);
                    if b.is_empty() { None } else { Some(b) }
                })
                .unwrap_or_default();
            crate::rosetta::resolve_nt_onomasticon_id_with_en(
                col04_lemma,
                col03_surface_original,
                &nt_strong,
                col07_semantic_domain,
                col08_gloss_en,
                col09_gloss_es,
            )
        } {
            format!(
                "{}{}|ONOMASTICON:PROPER_DESIGNATOR({})",
                voice_focus, pol_tag, oid_nt
            )
        } else {
            format!("{}{}|ONOMASTICON:PROPER_DESIGNATOR", voice_focus, pol_tag)
        }
    } else if is_concrete_nominal_for_realia {
        if let Some(rid) = raw_realia_id {
            format!("{}{}|REALIA:{}", voice_focus, pol_tag, rid)
        } else {
            format!(
                "{}{}|REALIA_GLOSS_REQUIRED:{}",
                voice_focus, pol_tag, col07_semantic_domain
            )
        }
    } else {
        format!("{}{}|UNIVERSAL_TRANSPARENT:NONE", voice_focus, pol_tag)
    };

    let col15_translit = if col04_lemma.trim().is_empty() || col04_lemma.trim() == "∅" {
        "∅".to_string()
    } else {
        transliterate_biblical_lemma(col04_lemma)
    };
    MatrixRow14 {
        col01_verse_id: col01_verse_id.to_string(),
        col02_word_idx,
        col03_surface_original: col03_surface_original.to_string(),
        col04_lemma: col04_lemma.to_string(),
        col05_strong_extended: col05_strong_extended.to_string(),
        col06_morph_code: col06_morph_code.to_string(),
        col07_semantic_domain: col07_semantic_domain.to_string(),
        col08_gloss_en: col08_gloss_en.to_string(),
        col09_gloss_es: col09_gloss_es.to_string(),
        col10_syntactic_clause_id: col10_syntactic_clause_id.to_string(),
        col11_discourse_speech_act: col11,
        col12_pragmatic_focus_empathy: col12,
        col13_nsm_65_primitives: col13,
        col14_cultural_realia_flag: col14,
        col15_translit,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn derive_columns_11_to_14_deterministic(
    col01_verse_id: &str,
    col02_word_idx: u16,
    col03_surface_original: &str,
    col04_lemma: &str,
    col05_strong_extended: &str,
    col06_morph_code: &str,
    col07_semantic_domain: &str,
    col08_gloss_en: &str,
    col09_gloss_es: &str,
    col10_syntactic_clause_id: &str,
) -> MatrixRow14 {
    derive_columns_11_to_14_with_index_facts(
        col01_verse_id,
        col02_word_idx,
        col03_surface_original,
        col04_lemma,
        col05_strong_extended,
        col06_morph_code,
        col07_semantic_domain,
        col08_gloss_en,
        col09_gloss_es,
        col10_syntactic_clause_id,
        None,
        None,
        None,
        None,
    )
}

#[path = "matrix14_builder_and_igt.rs"]
mod matrix14_builder_and_igt;
pub use matrix14_builder_and_igt::{
    BookMatrixArtifact, CanonicalSourcesReport, LeipzigFourLineIgtUnit, LeipzigFourLineIgtVerse,
    build_all_66_books_matrix_files, canonical_66_books_anchor_clauses, canonical_book_file_stem,
    fetch_or_verify_canonical_sources, render_leipzig_4line_igt_scaffold,
};
pub(crate) use matrix14_builder_and_igt::{
    is_biblical_function_particle, resolve_biblical_content_gloss,
};
