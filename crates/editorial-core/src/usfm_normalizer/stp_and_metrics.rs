//! Síntesis bicanónica O'dam (`stp`: NT humano SIL 2016 `7,957` v. inmutable + `Tier 2` AT sobre `MatrixRow14` 1NF),
//! inducción léxica tripartita `G#### (SRGNT) <-> NT O'dam <-> H#### (WLC)` sin pivote español (`D7-V2F` / `SLICE-EKO-V2F-13`,
//! `Dunning G^2 >= 23.93` + margen de dominancia `>= 2.5`), ventana deslizante `MATTR_50` (`Covington & McFall 2010`)
//! y umbrales tipológicos (`@req[BIB-V2-08]`).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

pub(crate) use super::stp_ot_lexicon_and_tier2::*;

/// Conector discursivo Tepimán (`Willett 1991`) para fronteras interclausulares.
pub fn select_stp_tepiman_discourse_connector(clause_es: &str, clause_idx: usize) -> &'static str {
    let low = clause_es.trim().to_lowercase();
    if low.starts_with("cuando ")
        || low.starts_with("mientras ")
        || low.starts_with("en el día")
        || low.starts_with("después que")
        || low.contains("cuando ")
    {
        if clause_idx == 0 {
            "Na pai' dhuuk"
        } else {
            "na pai' dhuuk"
        }
    } else if low.starts_with("porque ")
        || low.starts_with("pues ")
        || low.starts_with("por cuanto")
        || low.starts_with("ya que")
        || low.contains("porque ")
    {
        if clause_idx == 0 { "Na gu'" } else { "na gu'" }
    } else if low.starts_with("pero ")
        || low.starts_with("mas ")
        || low.starts_with("sino ")
        || low.starts_with("empero")
        || low.starts_with("sin embargo")
    {
        if clause_idx == 0 { "Gu'" } else { "gu'" }
    } else if low.starts_with("para que")
        || low.starts_with("para ")
        || low.starts_with("a fin de")
        || low.starts_with("por tanto")
        || low.starts_with("así que")
    {
        if clause_idx == 0 { "Na ba'" } else { "na ba'" }
    } else if low.starts_with("que ")
        || low.starts_with("el que")
        || low.starts_with("la que")
        || low.starts_with("los que")
        || low.starts_with("donde ")
        || low.starts_with("quien ")
    {
        if clause_idx == 0 { "Na" } else { "na" }
    } else if clause_idx == 0 {
        "Jano' ba'"
    } else {
        match clause_idx % 3 {
            1 => "gio ba'",
            2 => "mi' dhɨr",
            _ => "jano' ba'",
        }
    }
}

/// Calcula el Moving-Average Type-Token Ratio (`MATTR`, `Covington & McFall 2010`)
/// sobre una ventana deslizante de tamaño `window` (`W = 50` tokens).
pub fn compute_sliding_window_mattr(tokens: &[&str], window: usize) -> f64 {
    if tokens.is_empty() || window == 0 {
        return 0.0;
    }
    if tokens.len() <= window {
        let uniq: HashSet<&str> = tokens.iter().copied().collect();
        return uniq.len() as f64 / tokens.len() as f64;
    }
    let num_windows = tokens.len() - window + 1;
    let mut sum_ttr = 0.0f64;
    for start in 0..num_windows {
        let slice = &tokens[start..start + window];
        let uniq: HashSet<&str> = slice.iter().copied().collect();
        sum_ttr += uniq.len() as f64 / window as f64;
    }
    sum_ttr / num_windows as f64
}

fn is_odam_grammatical_functor(tok_lower: &str) -> bool {
    matches!(
        tok_lower,
        "gu" | "guch"
            | "na"
            | "ba'"
            | "ba\u{A78C}"
            | "gio"
            | "jix"
            | "jum"
            | "jir"
            | "jup"
            | "cham"
            | "mi'"
            | "mi\u{A78C}"
            | "ja'p"
            | "ja\u{A78C}p"
            | "ja'k"
            | "ja\u{A78C}k"
            | "tu"
            | "ka'"
            | "ka\u{A78C}"
            | "ka't"
            | "ka\u{A78C}t"
            | "ap"
            | "iñ"
            | "ach"
            | "api"
            | "aañ"
            | "aach"
            | "dhi'"
            | "dhi\u{A78C}"
            | "jaroi'"
            | "jaroi\u{A78C}"
            | "bhaan"
            | "pai'"
            | "pai\u{A78C}"
            | "dhuuk"
            | "dhɨr"
            | "gu'"
            | "gu\u{A78C}"
            | "jano'"
            | "jano\u{A78C}"
            | "bɨx"
            | "bɨɨx"
            | "tu'"
            | "tu\u{A78C}"
            | "batoop"
            | "takarui'"
            | "takarui\u{A78C}"
            | "jesuus"
            | "kristo"
    )
}

fn dunning_g2_score(k11: f64, r1: f64, c1: f64, n_total: f64) -> f64 {
    if k11 <= 0.0 || r1 <= 0.0 || c1 <= 0.0 || n_total <= 0.0 {
        return 0.0;
    }
    let k12 = (r1 - k11).max(0.0);
    let k21 = (c1 - k11).max(0.0);
    let k22 = (n_total - r1 - c1 + k11).max(0.0);
    let cell = |k: f64, row_sum: f64, col_sum: f64| -> f64 {
        if k <= 0.0 || row_sum <= 0.0 || col_sum <= 0.0 {
            0.0
        } else {
            let expected = (row_sum * col_sum) / n_total;
            if expected <= 0.0 {
                0.0
            } else {
                k * (k / expected).ln()
            }
        }
    };
    2.0 * (cell(k11, r1, c1)
        + cell(k12, r1, n_total - c1)
        + cell(k21, n_total - r1, c1)
        + cell(k22, n_total - r1, n_total - c1))
}

/// Inducción léxica tripartita soberana (`D7-V2F`, `SLICE-EKO-V2F-13`, `0` pivote español):
/// 1) Alinea directamente `G####` (`SRGNT/TAGNT` en `annotation_index_v1.tsv.zst`) contra los `7,957` versículos
///    del Nuevo Testamento humano `O'dam SIL 2016` (`canonical_31102_penta.tsv.zst`) mediante `Dunning G^2 >= 23.93`
///    y margen recíproco de dominancia `best_g2 / second_g2 >= 2.5`.
/// 2) Proyecta `G#### -> H####` por equivalencia de dominio `Concepticon / Strong` (`strong_lexicon_14298`)
///    y fusiona el léxico curado `stp_ot_lexicon_600` (`H#### -> sintagma O'dam`), excluyendo préstamos/artefactos
///    exclusivos del NT (`batoop` -> `[H1709wlc]`, `takarui` -> `[H3899wlc]`) y preservando slots `[H####wlc]`
///    para términos técnicos pactales/levíticos no atestiguados (`H0061`, `H1285`, `H3205`, `H5769`, `H6965`, `H2233`).
pub fn learned_odam_tripartite_strong_lexicon() -> &'static HashMap<String, String> {
    static TRIPARTITE_STRONG_STP: OnceLock<HashMap<String, String>> = OnceLock::new();
    TRIPARTITE_STRONG_STP.get_or_init(|| {
        let mut by_strong: HashMap<String, String> = HashMap::with_capacity(2048);

        // 1. Semillas curadas verificadas del léxico extra-NT O'dam (`H#### -> O'dam`, ASCII `'` en RAM; `U+A78C` al serializar a disco)
        for row in build_stp_ot_lexicon_600_rows() {
            let phrase = row.stp_vso_classifier_phrase.replace('\u{A78C}', "'");
            if phrase.is_empty()
                || phrase.contains("batoop")
                || phrase.contains("takarui")
                || phrase.contains("duñia")
                || phrase.contains("jix duukam")
            {
                continue;
            }
            // Preservar slots explícitos de taller [H####wlc] para vocabulario pactal/técnico no atestiguado en O'dam
            if matches!(
                row.strong_id.as_str(),
                "H0061"
                    | "H1285"
                    | "H1709"
                    | "H2233"
                    | "H3205"
                    | "H3899"
                    | "H4135"
                    | "H5769"
                    | "H6965"
            ) {
                continue;
            }
            by_strong.insert(row.strong_id, phrase);
        }

        // Anclas cosmológicas y antropológicas bicanónicas verificadas (sin colisión de colexificación)
        for &(sid, odam) in &[
            ("H0430", "Jawatan Dios"),
            ("H3068", "Jawatan Dios"),
            ("H0136", "Jawatan"),
            ("H7307", "Jix Chakui' I'ii'ñ"),
            ("H8064", "tɨkɨr"),
            ("H0776", "oidha'"),
            ("H0127", "oidha'"),
            ("H4325", "suudai'"),
            ("H3220", "gɨ' suudai'"),
            ("H0216", "tasi'"),
            ("H2822", "tukgam"),
            ("H3117", "tanoolh"),
            ("H3915", "tukaa'"),
            ("H8121", "tas"),
            ("H3394", "masad"),
            ("H3556", "si'avag"),
            ("H0784", "tai"),
            ("H2022", "kavɨk"),
            ("H0068", "jodai"),
            ("H1870", "bhóogɨt"),
            ("H1004", "vaak"),
            ("H1697", "ñi'ook"),
            ("H8034", "tɨɨgɨ'"),
            ("H5971", "ja'tkam"),
            ("H1471", "ja'tkam"),
            ("H0120", "chio'ñ"),
            ("H0376", "chio'ñ"),
            ("H0802", "u'vɨ"),
            ("H6763", "o'o"),
            ("H6106", "o'o"),
            ("H1320", "chuukug"),
            ("H0001", "taat"),
            ("H0517", "naan"),
            ("H1121", "mar"),
            ("H1323", "mar u'vɨ"),
            ("H0251", "xibhɨk"),
            ("H4428", "gɨ'kora'"),
            ("H3820", "i'ii'ñ"),
            ("H5315", "i'ii'ñ"),
            ("H1818", "ɨ'ɨr"),
            ("H3027", "novɨ"),
            ("H5869", "vupui"),
            ("H6440", "vupui"),
            ("H6310", "chin"),
            ("H6086", "u'u"),
            ("H5175", "ko'oi"),
            ("H0559", "jix aa'"),
            ("H1696", "tu ñi'ook"),
            ("H7121", "jup tɨɨt"),
            ("H1254", "jix duu"),
            ("H6213", "jix duu"),
            ("H7200", "jix ñi'"),
            ("H8085", "jix kai"),
            ("H1961", "jix jai'ch"),
            ("H5414", "jix maa"),
            ("H3947", "jix bhɨɨ"),
            ("H3318", "jix buus"),
            ("H0935", "jix ai"),
            ("H5927", "jix tɨ'ɨ"),
            ("H3381", "jix dhaav"),
            ("H2421", "jix oidha'"),
            ("H4191", "jix koi"),
            ("H6680", "jix aa'ñdhix"),
            ("H1288", "jix bhai' aa'"),
            ("H1980", "bɨx ja'k jiim"),
            ("H3427", "mi'x dhaas"),
            ("H1129", "jix duu vaak"),
            ("H5193", "jix dhaas u'u"),
            ("H7891", "bhai' ñi'ook"),
            ("H2896", "jix bhai'"),
            ("H7451", "cham bhai'"),
            ("H1419", "jix gɨ'"),
            ("H7225", "Na pai' dhuuk cham tu'x jai'ch ka't"),
            ("H7462", "bipia'dam"),
            ("H7473", "bipia'dam"),
        ] {
            by_strong.insert(sid.to_string(), odam.to_string());
        }

        // 2. Inducción directa G#### (SRGNT) <-> O'dam (40_MAT..66_REV) sin pivote español
        if let Ok(ann_idx) = crate::annotation_index::load_annotation_index() {
            let penta = crate::original_matrix::load_canonical_31102_penta_corpus(None);
            let mut g_df: HashMap<String, u32> = HashMap::new();
            let mut stp_df: HashMap<String, u32> = HashMap::new();
            let mut cooc: HashMap<(String, String), u32> = HashMap::new();
            let mut n_nt_verses = 0u32;

            for (vid, row) in penta.iter() {
                if row.stp.trim().is_empty() {
                    continue;
                }
                let Some(book) = vid.split('.').next() else {
                    continue;
                };
                let is_nt_book = matches!(
                    book,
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
                if !is_nt_book {
                    continue;
                }
                let Some(words) = ann_idx.words_for_verse(vid) else {
                    continue;
                };

                let mut verse_g: BTreeSet<String> = BTreeSet::new();
                for w in words {
                    let b_st = crate::annotation_index::base_strong(&w[1]);
                    if b_st.starts_with('G') && b_st != "G0000" {
                        verse_g.insert(b_st);
                    }
                }
                if verse_g.is_empty() {
                    continue;
                }

                let mut verse_stp: BTreeSet<String> = BTreeSet::new();
                for raw_w in row.stp.split_whitespace() {
                    let cleaned: String = raw_w
                        .replace('\u{A78C}', "'")
                        .chars()
                        .filter(|c| c.is_alphabetic() || *c == '\'' || *c == 'ɨ' || *c == 'Ɨ')
                        .collect();
                    let low = cleaned.to_lowercase();
                    if low.chars().count() < 3 || is_odam_grammatical_functor(&low) {
                        continue;
                    }
                    // Excluir nombres propios capitalizados a mitad de oración
                    if cleaned.chars().next().is_some_and(|c| c.is_uppercase()) {
                        continue;
                    }
                    verse_stp.insert(low);
                }
                if verse_stp.is_empty() {
                    continue;
                }

                n_nt_verses += 1;
                for g in &verse_g {
                    *g_df.entry(g.clone()).or_insert(0) += 1;
                }
                for s in &verse_stp {
                    *stp_df.entry(s.clone()).or_insert(0) += 1;
                }
                for g in &verse_g {
                    for s in &verse_stp {
                        *cooc.entry((g.clone(), s.clone())).or_insert(0) += 1;
                    }
                }
            }

            if n_nt_verses > 0 {
                let n_f = n_nt_verses as f64;
                let mut candidates_by_g: HashMap<String, Vec<(f64, String)>> = HashMap::new();
                for ((g, s), k11_u32) in cooc {
                    if k11_u32 < 4 {
                        continue;
                    }
                    let r1 = *g_df.get(&g).unwrap_or(&0) as f64;
                    let c1 = *stp_df.get(&s).unwrap_or(&0) as f64;
                    let k11 = k11_u32 as f64;
                    if (k11 / n_f) <= (r1 * c1) / (n_f * n_f) {
                        continue;
                    }
                    let g2 = dunning_g2_score(k11, r1, c1, n_f);
                    if g2 >= 23.93 {
                        candidates_by_g.entry(g).or_default().push((g2, s));
                    }
                }

                let mut induced_g_to_stp: HashMap<String, String> = HashMap::new();
                for (g, mut cands) in candidates_by_g {
                    cands.sort_by(|a, b| {
                        b.0.partial_cmp(&a.0)
                            .unwrap_or(std::cmp::Ordering::Equal)
                            .then_with(|| a.1.cmp(&b.1))
                    });
                    let best = &cands[0];
                    let second_g2 = cands.get(1).map(|x| x.0).unwrap_or(1.0).max(1.0);
                    if best.0 / second_g2 >= 2.5 {
                        induced_g_to_stp.insert(g.clone(), best.1.clone());
                        by_strong.entry(g).or_insert_with(|| best.1.clone());
                    }
                }

                // 3. Puente tripartito empírico H#### <-> G#### (LXX CATSS + Delitzsch G² >= 15.13, D4-V2I = 4B+)
                // respaldado por Concepticon / dominio léxico Strong (0 pivote español).
                let lex14 = crate::strong_lexicon::load_strong_lexicon_14298(None);
                let mut domain_to_stp: HashMap<String, String> = HashMap::new();
                for (g_id, stp_word) in &induced_g_to_stp {
                    if let Some(entry) = lex14.by_id.get(g_id.as_str()) {
                        let key = format!(
                            "{}|{}",
                            entry.semantic_domain,
                            entry.gloss_en.to_lowercase()
                        );
                        if !entry.gloss_en.is_empty() && entry.gloss_en != "∅" {
                            domain_to_stp.entry(key).or_insert_with(|| stp_word.clone());
                        }
                    }
                }
                for (sid, entry) in &lex14.by_id {
                    if !sid.starts_with('H') || by_strong.contains_key(sid) {
                        continue;
                    }
                    if matches!(
                        sid.as_str(),
                        "H0061"
                            | "H1285"
                            | "H1709"
                            | "H2233"
                            | "H3205"
                            | "H3899"
                            | "H4135"
                            | "H5769"
                            | "H6965"
                    ) {
                        continue;
                    }
                    if let Some((emp_g, _)) = crate::strong_lexicon::load_empirical_hg_bridge(None)
                        .h_to_g
                        .get(sid.as_str())
                        && let Some(stp_word) = induced_g_to_stp.get(emp_g.as_str())
                    {
                        by_strong.insert(sid.clone(), stp_word.clone());
                        continue;
                    }
                    let key = format!(
                        "{}|{}",
                        entry.semantic_domain,
                        entry.gloss_en.to_lowercase()
                    );
                    if let Some(stp_word) = domain_to_stp.get(&key) {
                        by_strong.insert(sid.clone(), stp_word.clone());
                    }
                }
            }
        }

        for (sid, odam) in super::stp_attested_lexicon::attested_odam_nt_quote_strong_lexicon() {
            by_strong.entry(sid.clone()).or_insert_with(|| odam.clone());
        }

        by_strong
    })
}

pub(crate) use super::stp_attested_lexicon::paraphrase_attested_odam_root_opt;

pub(crate) fn resolve_stp_word_attested_lexicon(
    tri: &HashMap<String, String>,
    base_strong: &str,
    morph: &str,
    gloss_en: &str,
    gloss_es: &str,
) -> Option<String> {
    if let Some(attested) = tri
        .get(base_strong)
        .filter(|lx| !super::stp_clause_scaffolder::is_forbidden_foreign_leak_token(lx))
    {
        return Some(attested.clone());
    }
    if !super::stp_attested_lexicon::is_technical_unattested_ot_slot(base_strong) {
        let direct =
            crate::strong_lexicon::resolve_strong_specific_branch_lexeme(base_strong, gloss_es, "stp");
        let clean = direct
            .replace('\u{A78C}', "'")
            .replace(['\u{0244}', '\u{0268}'], "ɨ");
        if !clean.trim().is_empty()
            && !super::stp_clause_scaffolder::is_forbidden_foreign_leak_token(&clean)
            && !clean.contains("duñia")
            && !clean.contains("batoop")
            && !clean.contains("takarui")
            && !clean.contains("jix duukam")
        {
            return Some(clean);
        }
    }
    if super::stp_attested_lexicon::is_attested_odam_proper_or_gentilic_morph(morph)
        && let Some(prop) = resolve_proper_name_from_strong_or_gloss(
            base_strong,
            gloss_en,
            gloss_es,
            morph.contains("Ng"),
        )
    {
        return Some(prop);
    }
    paraphrase_attested_odam_root_opt(gloss_es).map(str::to_string)
}

/// Predicado SSOT único de clasificación epistémica para versículos AT `stp`:
/// devuelve `true` cuando el texto ya porta `STP_AT_ABSTENTION_MARKER` o cuando ninguna raíz
/// de contenido del versículo resuelve en el lexicón O'dam atestiguado ni en gentilicios/NP (`ZERO_ATTESTED_ROOTS`).
pub fn classify_stp_at_verse_epistemic_state(
    book_code: &str,
    ch_num: u16,
    v_num: u16,
    rendered_text: Option<&str>,
) -> bool {
    if rendered_text.is_some_and(super::stp_attested_lexicon::is_stp_at_abstention_marker) {
        return true;
    }
    let book_up = book_code.trim().to_uppercase();
    let verse_key = format!("{}.{}.{}", book_up, ch_num, v_num);
    let eng_ref = crate::versification_eng_org::VerseRef::new(&book_up, ch_num, v_num);
    let org_ref = crate::versification_eng_org::EngOrgMap::canonical().eng_to_org(&eng_ref);
    let org_key = format!("{}.{}.{}", org_ref.book, org_ref.chapter, org_ref.verse);

    let Ok(ann_idx) = crate::annotation_index::load_annotation_index() else {
        return false;
    };
    let Some(words) = ann_idx.words_for_verse(&org_key).or_else(|| {
        if org_key != verse_key {
            ann_idx.words_for_verse(&verse_key)
        } else {
            None
        }
    }) else {
        return false;
    };

    let tri = learned_odam_tripartite_strong_lexicon();
    let mut content_count = 0usize;
    let mut attested_count = 0usize;
    for w in words {
        let b_st = crate::annotation_index::base_strong(&w[1]);
        if !b_st.starts_with('H')
            || b_st.starts_with("H900")
            || matches!(
                b_st.as_str(),
                "H0853"
                    | "H0834"
                    | "H0413"
                    | "H5921"
                    | "H4480"
                    | "H3605"
                    | "H0000"
                    | "H3808"
                    | "H0408"
                    | "H0369"
                    | "H3588"
            )
        {
            continue;
        }
        content_count += 1;
        let morph = w[2].as_str();
        let gloss_en = w[4].as_str();
        let gloss_es = w[5].as_str();
        if resolve_stp_word_attested_lexicon(tri, &b_st, morph, gloss_en, gloss_es).is_some() {
            attested_count += 1;
        }
    }
    content_count > 0 && attested_count == 0
}

/// Colecta las raíces Strong del AT (`H####`) aún no atestiguadas en O'dam para un versículo dado
/// (`D6-V2LAP`: trazabilidad explícita en `stp_attention_map.tsv` sin inventar `[H####wlc]`).
pub fn collect_unattested_stp_strong_slots_for_verse(
    book_code: &str,
    ch_num: u16,
    v_num: u16,
) -> Vec<(String, &'static str)> {
    let book_up = book_code.trim().to_uppercase();
    let verse_key = format!("{}.{}.{}", book_up, ch_num, v_num);
    let eng_ref = crate::versification_eng_org::VerseRef::new(&book_up, ch_num, v_num);
    let org_ref = crate::versification_eng_org::EngOrgMap::canonical().eng_to_org(&eng_ref);
    let org_key = format!("{}.{}.{}", org_ref.book, org_ref.chapter, org_ref.verse);

    let Ok(ann_idx) = crate::annotation_index::load_annotation_index() else {
        return Vec::new();
    };
    let Some(words) = ann_idx.words_for_verse(&org_key).or_else(|| {
        if org_key != verse_key {
            ann_idx.words_for_verse(&verse_key)
        } else {
            None
        }
    }) else {
        return Vec::new();
    };

    let tri = learned_odam_tripartite_strong_lexicon();
    let mut slots: Vec<(String, &'static str)> = Vec::new();
    for w in words {
        let b_st = crate::annotation_index::base_strong(&w[1]);
        if !b_st.starts_with('H')
            || b_st.starts_with("H900")
            || matches!(
                b_st.as_str(),
                "H0853"
                    | "H0834"
                    | "H0413"
                    | "H5921"
                    | "H4480"
                    | "H3605"
                    | "H0000"
                    | "H3808"
                    | "H0408"
                    | "H0369"
                    | "H3588"
            )
        {
            continue;
        }
        let morph = w[2].as_str();
        let gloss_es = w[5].as_str();
        let role = w[6].as_str();
        let is_attested = tri
            .get(&b_st)
            .is_some_and(|lx| !super::stp_clause_scaffolder::is_forbidden_foreign_leak_token(lx))
            || morph.contains("Np")
            || paraphrase_attested_odam_root_opt(gloss_es).is_some();
        if !is_attested && !slots.iter().any(|(s, _)| s == &b_st) {
            let role_tag = if morph.contains('V') || role.contains("ROLE:v") || role.contains("PRED")
            {
                "PRED"
            } else if role.contains("ROLE:s")
                || role.contains("A0")
                || matches!(b_st.as_str(), "H0430" | "H3068")
            {
                "SUBJ"
            } else if role.contains("ROLE:o") || role.contains("A1") || morph.contains("To") {
                "OBJ"
            } else {
                "OBL"
            };
            slots.push((b_st, role_tag));
        }
    }
    slots
}

/// Descompone un lexema del AT no mapeado directamente en una paráfrasis composicional con raíces genuinas O'dam
/// (`0` raíces españolas mutadas, `0` `"duñia"`, `0` etiquetas inline `[...wlc]`).
pub fn paraphrase_unmapped_ot_token_with_attested_odam_roots(
    stem_es: &str,
    is_verb_like: bool,
    _is_adj_or_adv: bool,
) -> String {
    let clean = stem_es.trim().to_lowercase();
    if let Some(attested) = paraphrase_attested_odam_root_opt(&clean) {
        return attested.to_string();
    }

    let tri = learned_odam_tripartite_strong_lexicon();
    let strong_lex = crate::strong_lexicon::load_strong_lexicon_14298(None);
    if let Some(sid) = strong_lex.by_gloss_es.get(&clean)
        && let Some(mapped) = tri.get(sid)
    {
        return mapped.clone();
    }
    if is_verb_like {
        "jix duu".to_string()
    } else {
        "tu' na jix jai'ch".to_string()
    }
}

/// Transductor fonotáctico bicanónico de nombres propios bíblicos hacia `O'dam` (`stp`).
pub fn transduce_proper_noun_to_odam_phonotactics(raw_name: &str) -> String {
    let clean: String = raw_name
        .chars()
        .filter(|c| c.is_alphabetic() || *c == '-')
        .collect();
    if clean.is_empty() {
        return String::new();
    }
    let lower = clean.to_lowercase();
    match lower.as_str() {
        "abraham" | "abram" | "abraam" => return "Abraam".to_string(),
        "isaac" | "isaak" => return "Isaak".to_string(),
        "jacob" | "jakob" => return "Jakob".to_string(),
        "israel" | "israeel" => return "Israeel".to_string(),
        "judá" | "juda" | "judas" | "judaa" => return "Judaa".to_string(),
        "david" | "dabii" => return "Dabii".to_string(),
        "salomón" | "salomon" | "salomoon" => return "Salomoon".to_string(),
        "moisés" | "moises" | "moisees" => return "Moisees".to_string(),
        "aarón" | "aaron" | "aaroon" => return "Aaroon".to_string(),
        "noé" | "noe" | "noee" => return "Noee".to_string(),
        "adán" | "adan" | "adaan" => return "Adaan".to_string(),
        "eva" | "eeba" => return "Eeba".to_string(),
        "sara" | "sarai" | "saara" => return "Saara".to_string(),
        "rebeca" | "rebeeka" => return "Rebeeka".to_string(),
        "raquel" | "rakeel" => return "Rakeel".to_string(),
        "lea" | "leea" => return "Leea".to_string(),
        "josé" | "jose" | "josee" => return "Josee".to_string(),
        "benjamín" | "benjamin" | "benjamiin" => return "Benjamiin".to_string(),
        "rubén" | "ruben" | "rubeen" => return "Rubeen".to_string(),
        "simeón" | "simeon" | "simeoon" => return "Simeoon".to_string(),
        "leví" | "levi" | "lebii" => return "Lebii".to_string(),
        "josué" | "josue" | "josuee" => return "Josuee".to_string(),
        "samuel" | "samueel" => return "Samueel".to_string(),
        "saúl" | "saul" | "sauul" => return "Sauul".to_string(),
        "elías" | "elias" | "eliiyas" => return "Eliiyas".to_string(),
        "eliseo" | "eliseeo" => return "Eliseeo".to_string(),
        "isaías" | "isaias" | "isaiiyas" => return "Isaiiyas".to_string(),
        "jeremías" | "jeremias" | "jeremiiyas" => return "Jeremiiyas".to_string(),
        "ezequiel" | "esekieel" => return "Esekieel".to_string(),
        "daniel" | "danieel" => return "Danieel".to_string(),
        "jonás" | "jonas" | "jonaas" => return "Jonaas".to_string(),
        "booz" | "boos" => return "Boos".to_string(),
        "rut" | "ruut" => return "Ruut".to_string(),
        "babilonia" | "babiloonia" => return "Babiloonia".to_string(),
        "egipto" | "ejipto" => return "Ejipto".to_string(),
        "jerusalén" | "jerusalen" | "jerusaleen" => return "Jerusaleen".to_string(),
        "sión" | "sion" | "sioon" => return "Sioon".to_string(),
        "canaán" | "canaan" | "kanaan" => return "Kanaan".to_string(),
        "edén" | "eden" | "edeen" => return "Edeen".to_string(),
        "jordán" | "jordan" | "jordaan" => return "Jordaan".to_string(),
        "sinaí" | "sinai" | "sinaii" => return "Sinaii".to_string(),
        "faraón" | "faraon" | "faraoon" => return "Faraoon".to_string(),
        "melquisedec" | "melkisedeek" => return "Melkisedeek".to_string(),
        "esaú" | "esau" | "esauu" => return "Esauu".to_string(),
        _ => {}
    }

    let mut out = String::with_capacity(clean.len() + 2);
    for (idx, ch) in lower.chars().enumerate() {
        let mapped = match ch {
            'á' => "aa",
            'é' => "ee",
            'í' => "ii",
            'ó' => "oo",
            'ú' => "uu",
            'c' | 'q' => "k",
            'z' => "s",
            'v' => "b",
            'f' => "p",
            'h' => "",
            other => {
                if idx == 0 {
                    for uc in other.to_uppercase() {
                        out.push(uc);
                    }
                } else {
                    out.push(other);
                }
                continue;
            }
        };
        if idx == 0 && !mapped.is_empty() {
            let mut chars = mapped.chars();
            if let Some(first) = chars.next() {
                for uc in first.to_uppercase() {
                    out.push(uc);
                }
                for rest in chars {
                    out.push(rest);
                }
            }
        } else {
            out.push_str(mapped);
        }
    }
    if out.is_empty() {
        crate::rosetta::adapt_proper_noun_phonotactics_wfst(&clean, false)
    } else {
        out
    }
}

/// Envoltura sin `orig_wlc` explícito; delega a la síntesis 1NF sobre `MatrixRow14`.
pub fn synthesize_stp_ot_verse_vso(
    book_code: &str,
    ch_num: u16,
    v_num: u16,
    es_ref: &str,
    en_ref: &str,
) -> String {
    synthesize_stp_ot_verse_vso_with_orig(book_code, ch_num, v_num, "", es_ref, en_ref)
}

fn extract_explicit_strong_probes(orig_wlc: &str) -> Vec<String> {
    orig_wlc
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|tok| {
            tok.len() >= 4
                && tok.starts_with('H')
                && tok[1..].bytes().all(|b| b.is_ascii_digit())
                && *tok != "H0000"
        })
        .map(|s| s.to_string())
        .collect()
}

fn resolve_proper_name_from_strong_or_gloss(
    base_sid: &str,
    _gloss_en: &str,
    gloss_es: &str,
    allow_gentilic: bool,
) -> Option<String> {
    let direct = match base_sid {
        "H0121" => Some("Adaan"),
        "H0085" | "H0087" => Some("Abraam"),
        "H8283" | "H8297" => Some("Saara"),
        "H3327" => Some("Isaak"),
        "H3290" => Some("Jakob"),
        "H3478" => Some("Israeel"),
        "H3063" => Some("Judaa"),
        "H1732" => Some("Dabii"),
        "H8010" => Some("Salomoon"),
        "H4872" => Some("Moisees"),
        "H0175" => Some("Aaroon"),
        "H5146" => Some("Noee"),
        "H2332" => Some("Eeba"),
        "H5731" => Some("Edeen"),
        "H4714" => Some("Ejipto"),
        "H3389" => Some("Jerusaleen"),
        "H0894" => Some("Babiloonia"),
        "H3667" => Some("Kanaan"),
        "H3383" => Some("Jordaan"),
        "H5514" => Some("Sinaii"),
        "H6547" => Some("Faraoon"),
        "H6215" => Some("Esauu"),
        _ => None,
    };
    if let Some(d) = direct {
        return Some(d.to_string());
    }
    let probe = gloss_es
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '/' | '(' | ')'))
        .find(|tok| {
            tok.chars().next().is_some_and(|c| c.is_uppercase()) && tok.chars().count() >= 3
        })
        .or_else(|| {
            if !allow_gentilic {
                return None;
            }
            gloss_es
                .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '/' | '(' | ')'))
                .rev()
                .find(|tok| {
                    let low = tok.to_lowercase();
                    tok.chars().count() >= 4
                        && tok.chars().all(|c| c.is_alphabetic() || c == '-')
                        && !matches!(
                            low.as_str(),
                            "para" | "entre" | "sobre" | "contra" | "como" | "hacia" | "desde"
                        )
                })
        })
        .unwrap_or("");
    if probe.is_empty() || super::stp_clause_scaffolder::is_forbidden_foreign_leak_token(probe) {
        return None;
    }
    let adapted = transduce_proper_noun_to_odam_phonotactics(probe);
    if adapted.is_empty() || super::stp_clause_scaffolder::is_forbidden_foreign_leak_token(&adapted)
    {
        None
    } else {
        Some(adapted)
    }
}

/// Metadato estructurado de alineación Strong/rol para anclas léxicas del AT sin contaminar la superficie de lectura (`D7-V2K+`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StpAlignmentSlot {
    pub strong_id: String,
    pub role_tag: String,
    pub gloss_es: String,
    pub gloss_en: String,
}

/// Resultado dual de síntesis VSO O'dam AT: texto limpio para lectura humana + ranuras estructurales en metadatos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StpSynthesizedVerse {
    pub text: String,
    pub alignment_slots: Vec<StpAlignmentSlot>,
}

/// Limpia etiquetas estructurales `[PRED:...wlc]` / `[SUBJ:...wlc]` / `[OBJ:...wlc]` / `[OBL:...wlc]` / `[H####wlc]` / `[G####wlc]`
/// de la superficie legible humana conservando puntuación y delimitadores interclausulares coherentes (`SLICE-EKO-V2K-13`).
pub fn strip_wlc_alignment_tags_for_reading(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(open_idx) = rest.find('[') {
        cleaned.push_str(&rest[..open_idx]);
        let after_open = &rest[open_idx..];
        if let Some(close_rel) = after_open.find(']') {
            let tag = &after_open[..=close_rel];
            let is_wlc_tag = tag.ends_with("wlc]")
                || tag.starts_with("[PRED:")
                || tag.starts_with("[SUBJ:")
                || tag.starts_with("[OBJ:")
                || tag.starts_with("[OBL:")
                || tag.starts_with("[UNMAPPED:");
            if !is_wlc_tag {
                cleaned.push_str(tag);
            }
            rest = &after_open[close_rel + 1..];
        } else {
            cleaned.push_str(after_open);
            rest = "";
        }
    }
    cleaned.push_str(rest);

    let tokens: Vec<&str> = cleaned.split_whitespace().collect();
    let mut normalized: Vec<&str> = Vec::with_capacity(tokens.len());
    for (idx, tok) in tokens.iter().enumerate() {
        let next = tokens.get(idx + 1).copied();
        if tok.eq_ignore_ascii_case("gu")
            && matches!(next, None | Some("‖") | Some(".") | Some(",") | Some(";"))
        {
            continue;
        }
        if *tok == "‖" || (*tok == ";" && matches!(normalized.last().copied(), None | Some(";"))) {
            continue;
        }
        normalized.push(*tok);
    }
    while matches!(normalized.last().copied(), Some("‖") | Some(";")) {
        normalized.pop();
    }
    normalized
        .join(" ")
        .replace(" .", ".")
        .replace(" ,", ",")
        .replace(" ;", ";")
}

/// Sintetizador `Tier 2` O'dam VSO intra-cláusula (`SLICE-EKO-V2K-13`) directo sobre `MatrixRow14` (`Eng -> Org`),
/// devolviendo superficie limpia para lectura humana (`0` etiquetas inline `[PRED:...]`/`[..wlc]`) junto con los metadatos
/// estructurados de alineación `Strong`/rol.
pub fn synthesize_stp_ot_verse_vso_with_alignment(
    book_code: &str,
    ch_num: u16,
    v_num: u16,
    orig_wlc: &str,
    es_ref: &str,
    en_ref: &str,
) -> StpSynthesizedVerse {
    let book_up = book_code.trim().to_uppercase();
    let tri = learned_odam_tripartite_strong_lexicon();
    let explicit_probes = extract_explicit_strong_probes(orig_wlc);
    let verse_key = format!("{}.{}.{}", book_up, ch_num, v_num);
    let eng_ref = crate::versification_eng_org::VerseRef::new(&book_up, ch_num, v_num);
    let org_ref = crate::versification_eng_org::EngOrgMap::canonical().eng_to_org(&eng_ref);
    let org_key = format!("{}.{}.{}", org_ref.book, org_ref.chapter, org_ref.verse);

    #[derive(Default)]
    struct StpIntraClause {
        front_discourse: Vec<String>,
        verbs: Vec<String>,
        subjects: Vec<String>,
        objects: Vec<String>,
        obliques: Vec<String>,
        is_negated: bool,
        has_attested_content: bool,
    }
    impl StpIntraClause {
        fn is_empty(&self) -> bool {
            self.front_discourse.is_empty()
                && self.verbs.is_empty()
                && self.subjects.is_empty()
                && self.objects.is_empty()
                && self.obliques.is_empty()
        }
        fn has_pred_and_arg(&self) -> bool {
            !self.verbs.is_empty() && (!self.subjects.is_empty() || !self.objects.is_empty())
        }
    }

    let mut clauses: Vec<StpIntraClause> = Vec::new();
    let mut cur = StpIntraClause::default();
    let mut alignment_slots: Vec<StpAlignmentSlot> = Vec::new();

    for sid in &explicit_probes {
        if let Some(mapped) = tri.get(sid.as_str()) {
            cur.objects.push(format!("gu {}", mapped));
            cur.has_attested_content = true;
        } else {
            alignment_slots.push(StpAlignmentSlot {
                strong_id: sid.clone(),
                role_tag: "OBJ".to_string(),
                gloss_es: es_ref.to_string(),
                gloss_en: en_ref.to_string(),
            });
            if let Some(phrase) = paraphrase_attested_odam_root_opt(es_ref) {
                cur.objects.push(format!("gu {}", phrase));
                cur.has_attested_content = true;
            }
        }
    }

    let mut used_matrix_rows = false;
    if explicit_probes.is_empty()
        && let Ok(ann_idx) = crate::annotation_index::load_annotation_index()
        && let Some(words) = ann_idx.words_for_verse(&org_key).or_else(|| {
            if org_key != verse_key {
                ann_idx.words_for_verse(&verse_key)
            } else {
                None
            }
        })
    {
        used_matrix_rows = !words.is_empty();
        let mut active_cl_tag: Option<String> = None;
        for w in words {
            let b_st = crate::annotation_index::base_strong(&w[1]);
            if b_st.is_empty()
                || b_st.starts_with("H900")
                || matches!(
                    b_st.as_str(),
                    "H0853" | "H0834" | "H0413" | "H5921" | "H4480" | "H3605" | "H0000"
                )
            {
                continue;
            }
            if matches!(b_st.as_str(), "H3808" | "H0408" | "H0369") {
                if !cur.verbs.is_empty() {
                    clauses.push(cur);
                    cur = StpIntraClause::default();
                    active_cl_tag = None;
                }
                cur.is_negated = true;
                continue;
            }
            if b_st == "H3588" {
                if !cur.is_empty() {
                    clauses.push(cur);
                    cur = StpIntraClause::default();
                    active_cl_tag = None;
                }
                cur.front_discourse.push("Na gu'".to_string());
                continue;
            }

            let morph = w[2].as_str();
            let gloss_en = w[4].as_str();
            let gloss_es = w[5].as_str();
            let role = w[6].as_str();

            let row_cl_tag = role.split(';').find_map(|part| {
                let (p, suffix) = part.split_once(':')?;
                if p.starts_with("CL") || p.starts_with('c') {
                    Some(p.to_string())
                } else if matches!(p, "PRED" | "A0" | "A1" | "A2")
                    && suffix.starts_with('o')
                    && suffix.len() >= 10
                {
                    Some(suffix.to_string())
                } else {
                    None
                }
            });
            let is_verb = morph.contains('V') || role.contains("ROLE:v") || role.contains("PRED");
            let starts_next_clause =
                if let (Some(prev_c), Some(next_c)) = (&active_cl_tag, &row_cl_tag) {
                    prev_c != next_c && !cur.is_empty()
                } else {
                    row_cl_tag.is_none() && is_verb && cur.has_pred_and_arg()
                };
            if starts_next_clause {
                clauses.push(cur);
                cur = StpIntraClause::default();
            }
            if row_cl_tag.is_some() {
                active_cl_tag = row_cl_tag;
            }

            let is_proper =
                super::stp_attested_lexicon::is_attested_odam_proper_or_gentilic_morph(morph);
            let is_subj = role.contains("ROLE:s")
                || role.contains("A0")
                || matches!(b_st.as_str(), "H0430" | "H3068");
            let is_obj = role.contains("ROLE:o") || role.contains("A1") || morph.contains("To");

            let role_slot_prefix = if is_verb {
                "PRED"
            } else if is_subj {
                "SUBJ"
            } else if is_obj {
                "OBJ"
            } else {
                "OBL"
            };

            let lexeme_opt = if let Some(attested) = tri
                .get(&b_st)
                .filter(|lx| !super::stp_clause_scaffolder::is_forbidden_foreign_leak_token(lx))
            {
                Some(attested.clone())
            } else if let Some(direct) =
                (!super::stp_attested_lexicon::is_technical_unattested_ot_slot(&b_st)).then(
                    || {
                        crate::strong_lexicon::resolve_strong_specific_branch_lexeme(
                            &b_st, gloss_es, "stp",
                        )
                        .replace('\u{A78C}', "'")
                        .replace(['\u{0244}', '\u{0268}'], "ɨ")
                    },
                )
                && !direct.trim().is_empty()
                && !super::stp_clause_scaffolder::is_forbidden_foreign_leak_token(&direct)
                && !direct.contains("duñia")
                && !direct.contains("batoop")
                && !direct.contains("takarui")
                && !direct.contains("jix duukam")
            {
                Some(direct)
            } else if is_proper {
                resolve_proper_name_from_strong_or_gloss(
                    &b_st,
                    gloss_en,
                    gloss_es,
                    morph.contains("Ng"),
                )
            } else {
                None
            };

            let lexeme = match lexeme_opt {
                Some(lx) => lx,
                None => {
                    if b_st.starts_with('H') {
                        alignment_slots.push(StpAlignmentSlot {
                            strong_id: b_st.clone(),
                            role_tag: role_slot_prefix.to_string(),
                            gloss_es: gloss_es.to_string(),
                            gloss_en: gloss_en.to_string(),
                        });
                        if let Some(phrase) = paraphrase_attested_odam_root_opt(gloss_es) {
                            phrase.to_string()
                        } else {
                            continue;
                        }
                    } else {
                        continue;
                    }
                }
            };

            cur.has_attested_content = true;
            if is_verb {
                if cur.verbs.last() != Some(&lexeme) {
                    cur.verbs.push(lexeme);
                }
            } else if is_subj {
                let phrase = if lexeme.starts_with("gu ") {
                    lexeme
                } else {
                    format!("gu {}", lexeme)
                };
                if cur.subjects.last() != Some(&phrase) {
                    cur.subjects.push(phrase);
                }
            } else if is_obj {
                let phrase = if lexeme.starts_with("gu ") {
                    lexeme
                } else {
                    format!("gu {}", lexeme)
                };
                if cur.objects.last() != Some(&phrase) {
                    cur.objects.push(phrase);
                }
            } else {
                let phrase = if morph.starts_with("HR/") && !lexeme.starts_with("bhaan ") {
                    format!("bhaan {}", lexeme)
                } else {
                    lexeme
                };
                if cur.obliques.last() != Some(&phrase) {
                    cur.obliques.push(phrase);
                }
            }
        }
    }

    if !used_matrix_rows && explicit_probes.is_empty() {
        let _ = en_ref;
        for raw in es_ref.split_whitespace().take(12) {
            let clean: String = raw
                .chars()
                .filter(|c| c.is_alphabetic())
                .collect::<String>()
                .to_lowercase();
            if clean.chars().count() < 4 {
                continue;
            }
            let mapped =
                paraphrase_unmapped_ot_token_with_attested_odam_roots(&clean, false, false);
            cur.has_attested_content = true;
            if cur.obliques.last() != Some(&mapped) {
                cur.obliques.push(mapped);
            }
        }
    }

    if !cur.is_empty() || clauses.is_empty() {
        clauses.push(cur);
    }

    let any_attested_root = clauses.iter().any(|c| c.has_attested_content);
    let has_any_non_trivial = clauses
        .iter()
        .any(|c| c.has_attested_content || c.is_negated || !c.front_discourse.is_empty());

    let mut rendered_clauses: Vec<String> = Vec::with_capacity(clauses.len());
    for (c_idx, mut cl) in clauses.into_iter().enumerate() {
        if has_any_non_trivial
            && !rendered_clauses.is_empty()
            && !cl.has_attested_content
            && !cl.is_negated
            && cl.front_discourse.is_empty()
        {
            continue;
        }
        if c_idx == 0 && cl.front_discourse.is_empty() {
            cl.front_discourse.push(
                select_stp_tepiman_discourse_connector(es_ref, (v_num as usize) % 3).to_string(),
            );
        }
        if cl.is_negated {
            if let Some(v0) = cl.verbs.first_mut() {
                *v0 = format!("cham {}", v0);
            } else if let Some(s0) = cl.subjects.first_mut() {
                *s0 = format!("cham {}", s0);
            } else if let Some(o0) = cl.objects.first_mut() {
                *o0 = format!("cham {}", o0);
            } else if let Some(b0) = cl.obliques.first_mut() {
                *b0 = format!("cham {}", b0);
            } else {
                cl.verbs.push("cham tu'".to_string());
            }
        }
        let mut parts = Vec::with_capacity(
            cl.front_discourse.len()
                + cl.verbs.len()
                + cl.subjects.len()
                + cl.objects.len()
                + cl.obliques.len(),
        );
        parts.extend(cl.front_discourse);
        parts.extend(cl.verbs);
        parts.extend(cl.subjects);
        parts.extend(cl.objects);
        parts.extend(cl.obliques);
        let mut dedup_words: Vec<String> = Vec::with_capacity(parts.len() * 2);
        let mut prev_norm = String::new();
        for chunk in parts {
            for w_tok in chunk.split_whitespace() {
                if w_tok.starts_with('[') {
                    continue;
                }
                let norm: String = w_tok
                    .replace('\u{A78C}', "'")
                    .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
                    .to_lowercase();
                if !norm.is_empty() && norm == prev_norm {
                    continue;
                }
                prev_norm = norm;
                dedup_words.push(w_tok.to_string());
            }
        }
        let joined_cl = dedup_words.join(" ");
        if !joined_cl.trim().is_empty() {
            rendered_clauses.push(joined_cl);
        }
    }

    let out = if !any_attested_root {
        alignment_slots.push(StpAlignmentSlot {
            strong_id: "ZERO_ATTESTED_ROOTS".to_string(),
            role_tag: "BOUNDARY".to_string(),
            gloss_es: es_ref.to_string(),
            gloss_en: en_ref.to_string(),
        });
        super::stp_attested_lexicon::STP_AT_ABSTENTION_MARKER.to_string()
    } else {
        let mut s = rendered_clauses
            .join("; ")
            .replace("Jesuus", "Jawatan")
            .replace("Jawatan God", "Jawatan Dios")
            .replace("batoop", "tu' na suudai' bhaan")
            .replace("takarui'", "tu' na jix jugi")
            .replace("takarui\u{A78C}", "tu' na jix jugi");
        s = strip_wlc_alignment_tags_for_reading(&s);
        s.retain(|c| {
            c != '['
                && c != ']'
                && !('\u{0590}'..='\u{05FF}').contains(&c)
                && !('\u{FB1D}'..='\u{FB4F}').contains(&c)
                && !('\u{0370}'..='\u{03FF}').contains(&c)
                && !('\u{0400}'..='\u{04FF}').contains(&c)
                && !('\u{0900}'..='\u{097F}').contains(&c)
        });
        s = crate::usfm_normalizer::balance_single_verse_quotes_and_bounds(&s, es_ref.len());
        s = s
            .trim_end()
            .trim_end_matches([';', ':', ','])
            .trim_end()
            .to_string();
        if s.trim().is_empty() {
            s = "Na gu' jix jai'ch".to_string();
        }
        while s.ends_with(";.") || s.ends_with(":.") || s.ends_with(",.") {
            let trimmed_prefix = s[..s.len() - 2].trim_end_matches([';', ':', ',']).trim_end();
            s = format!("{}.", trimmed_prefix);
        }
        if !s.ends_with('.') && !s.ends_with('?') && !s.ends_with('!') {
            s.push('.');
        }
        s
    };
    StpSynthesizedVerse {
        text: out,
        alignment_slots,
    }
}

/// Sintetizador `Tier 2` O'dam VSO intra-cláusula (`SLICE-EKO-V2K-13`) que devuelve la superficie limpia para lectura humana;
/// las anclas Strong no atestiguadas quedan expuestas en `synthesize_stp_ot_verse_vso_with_alignment`.
pub fn synthesize_stp_ot_verse_vso_with_orig(
    book_code: &str,
    ch_num: u16,
    v_num: u16,
    orig_wlc: &str,
    es_ref: &str,
    en_ref: &str,
) -> String {
    synthesize_stp_ot_verse_vso_with_alignment(book_code, ch_num, v_num, orig_wlc, es_ref, en_ref)
        .text
}

/// Umbral mínimo dinámico de Gale-Church por sistema de escritura (`Decisión 1R10-C+`).
pub fn script_gale_church_min_ratio(lang: &str) -> f64 {
    match lang {
        "zh" | "zh-hans" | "cmn" | "ja" | "jpn" | "ko" => 0.25,
        "ar" | "arb" | "he" | "hbo" | "hi" | "hin" | "bn" | "ur" | "fa" | "am" => 0.35,
        _ => 0.55,
    }
}

/// Transductor pluricéntrico Bengalí (`bn-BD` Musulmán vs `bn-IN` Tradicional).
pub fn transduce_bengali_pluricentric_register(text_bn: &str, target_locale: &str) -> String {
    let is_bd = matches!(
        target_locale.trim().to_lowercase().as_str(),
        "bn-bd" | "bgd" | "bd" | "bangladesh"
    );
    if is_bd {
        text_bn
            .replace("প্রভু যীশুর ধন্য মানুষ", "ঈসা মসীহের মোবারক মানুষ")
            .replace("প্রভু যীশুর", "ঈসা মসীহের")
            .replace("প্রভু যীশু", "ঈসা মসীহ")
            .replace("যীশু খ্রীষ্ট", "ঈসা মসীহ")
            .replace("যীশু", "ঈসা")
            .replace("খ্রীষ্ট", "মসীহ")
            .replace("সদাপ্রভু ঈশ্বর", "মাবুদ আল্লাহ")
            .replace("ঈশ্বরের আত্মা", "আল্লাহর পাক-রূহ")
            .replace("পবিত্র আত্মা", "পাক-রূহ")
            .replace("ঈশ্বরের", "আল্লাহর")
            .replace("ঈশ্বর", "আল্লাহ")
            .replace("স্বর্গরাজ্য", "আসমানের রাজ্য")
            .replace("আকাশমণ্ডল", "আসমান")
            .replace("জলসমূহ", "পানি")
            .replace("মথি", "মতী")
    } else {
        text_bn
            .replace("ঈসা মসীহের মোবারক মানুষ", "প্রভু যীশুর ধন্য মানুষ")
            .replace("ঈসা মসীহের", "প্রভু যীশুর")
            .replace("ঈসা মসীহ", "প্রভু যীশু")
            .replace("মাবুদ আল্লাহ", "সদাপ্রভু ঈশ্বর")
            .replace("আল্লাহর পাক-রূহ", "ঈশ্বরের আত্মা")
            .replace("পাক-রূহ", "পবিত্র আত্মা")
            .replace("আল্লাহর", "ঈশ্বরের")
            .replace("আল্লাহ", "ঈশ্বর")
            .replace("আসমানের রাজ্য", "স্বর্গরাজ্য")
            .replace("মতী", "মথি")
    }
}

#[cfg(test)]
mod v2f_d7_tripartite_stp_tests {
    use super::*;

    #[test]
    fn test_v2f_d7_tripartite_strong_lexicon_and_1nf_synthesis_zero_g_or_h0000_or_batoop() {
        let tri = learned_odam_tripartite_strong_lexicon();
        assert_eq!(tri.get("H0216").map(|s| s.as_str()), Some("tasi'"));
        assert_eq!(tri.get("H3915").map(|s| s.as_str()), Some("tukaa'"));
        assert!(
            !tri.contains_key("H1709"),
            "H1709 must remain unattested [H1709wlc], never 'batoop'"
        );
        assert!(
            !tri.contains_key("H3899"),
            "H3899 must remain unattested [H3899wlc], never 'takarui'"
        );

        let probe_light =
            synthesize_stp_ot_verse_vso_with_orig("GEN", 2, 10, "H0216", "luz", "light");
        let probe_night =
            synthesize_stp_ot_verse_vso_with_orig("GEN", 2, 10, "H3915", "noche", "night");
        assert_ne!(probe_light, probe_night);

        let gen17_19_meta = synthesize_stp_ot_verse_vso_with_alignment(
            "GEN",
            17,
            19,
            "",
            "Respondió Dios: Ciertamente Sara tu mujer te dará a luz un hijo, y llamarás su nombre Isaac; y confirmaré mi pacto con él.",
            "And God said, Sarah thy wife shall bear thee a son indeed; and thou shalt call his name Isaac: and I will establish my covenant with him.",
        );
        let gen17_19 = &gen17_19_meta.text;
        assert!(
            !gen17_19.contains("wlc]")
                && !gen17_19.contains("[PRED:")
                && !gen17_19.contains("[SUBJ:")
                && !gen17_19.contains("[OBJ:")
                && !gen17_19.contains("[OBL:")
                && !gen17_19.contains("[G")
                && !gen17_19.contains("[H0000wlc]")
                && !gen17_19.contains("batoop"),
            "SLICE-EKO-V2K-13: lectura humana limpia sin [..wlc], got: {}",
            gen17_19
        );
        assert!(
            !gen17_19_meta.alignment_slots.is_empty(),
            "SLICE-EKO-V2K-13: ranuras Strong deben exponerse en alignment_slots"
        );

        let psa51_1 = synthesize_stp_ot_verse_vso_with_orig(
            "PSA",
            51,
            1,
            "",
            "Ten piedad de mí, oh Dios, conforme a tu misericordia.",
            "Have mercy upon me, O God, according to thy lovingkindness.",
        );
        assert!(
            !psa51_1.contains("Dabii") && !psa51_1.contains("Nataan"),
            "SLICE-EKO-V2K-13: PSA 51:1 debe mapearse a WLC PSA.51.3 (sin sobrescrito David/Natán), got: {}",
            psa51_1
        );
        assert!(
            psa51_1.contains("Dios"),
            "PSA 51:1 debe conservar sujeto Dios tras Eng->Org: {}",
            psa51_1
        );

        // D3-V2J Regresión PSA 23:1: H3808 entre cláusula 1 (H7473) y cláusula 2 (H2637) NO debe negar cláusula 1
        let psa23_1 = synthesize_stp_ot_verse_vso_with_orig(
            "PSA",
            23,
            1,
            "",
            "El Señor es mi pastor; nada me faltará.",
            "The LORD is my shepherd; I shall not want.",
        );
        assert!(
            !psa23_1.contains('‖') && !psa23_1.contains("jum duu"),
            "V2LA-10: no synthetic ‖ or jum duu filler allowed in PSA 23:1: {}",
            psa23_1
        );
        let clauses: Vec<&str> = psa23_1.split(';').collect();
        assert!(
            clauses.len() >= 2,
            "PSA 23:1 debe segmentarse en >= 2 cláusulas Macula: {}",
            psa23_1
        );
        for prior_clause in &clauses[..clauses.len() - 1] {
            assert!(
                !prior_clause.contains("cham "),
                "PSA 23:1 cláusulas previas a H2637 NO deben contener negación 'cham': {}",
                psa23_1
            );
        }
        assert!(
            clauses.last().copied().unwrap_or("").contains("cham "),
            "PSA 23:1 última cláusula (H2637) debe contener 'cham': {}",
            psa23_1
        );

        // D3-V2J Regresión GEN 2:5: 0 duplicación adyacente `oidha' oidha'` / `oidhaꞌ oidhaꞌ`
        let gen2_5 = synthesize_stp_ot_verse_vso_with_orig(
            "GEN",
            2,
            5,
            "",
            "Y toda planta del campo antes que fuese en la tierra.",
            "And every plant of the field before it was in the earth.",
        );
        let gen2_5_norm = gen2_5.replace('\u{A78C}', "'").to_lowercase();
        assert!(
            !gen2_5_norm.contains("oidha' oidha'"),
            "GEN 2:5 no debe contener duplicados adyacentes oidha' oidha': {}",
            gen2_5
        );

        // V2LH-06 / B13: Ng gentilics resolve GEN 10:17 into O'dam, while genuine zero-root verses emit explicit abstention marker (0 Spanish injection)
        let gen10_17 = synthesize_stp_ot_verse_vso_with_alignment(
            "GEN",
            10,
            17,
            "",
            "y al heveo, al araceo, al sineo,",
            "And the Hivite, and the Arkite, and the Sinite,",
        );
        assert!(
            !classify_stp_at_verse_epistemic_state("GEN", 10, 17, Some(&gen10_17.text)),
            "GEN 10:17 Ng gentilics must resolve attested O'dam stems: {}",
            gen10_17.text
        );
        let zero_synth = synthesize_stp_ot_verse_vso_with_alignment(
            "JOS",
            15,
            22,
            "H9876",
            "Y Ciná, y Dimoná, y Adadá; fué á verlos;",
            "And Kinah, and Dimonah, and Adadah;",
        );
        assert_eq!(
            zero_synth.text,
            crate::usfm_normalizer::STP_AT_ABSTENTION_MARKER,
            "V2LH-06 (D1-A): zero-root verse must emit epistemic abstention marker instead of Spanish: {}",
            zero_synth.text
        );
        assert!(
            zero_synth
                .alignment_slots
                .iter()
                .any(|s| s.strong_id == "ZERO_ATTESTED_ROOTS")
        );
    }
}
