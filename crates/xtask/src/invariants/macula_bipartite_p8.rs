//! Candado $\mathcal{P}_8$ Bipartito `Padó & Lapata` (`{A0, A1}` en pila `[f32; 8]`, `0` allocs por cláusula)
//! más Concordancia Negativa de Jespersen (`Pol(-1)`) en paralelo `Rayon` sobre los `66` libros (`D8-V2F`, `SLICE-EKO-V2F-14`),
//! calibración de entropía grafema/morfema por familia lingüística (`P3`) y verificación `31` escrituras + `DK=0` (`P5..P7`).

use rayon::prelude::*;
use std::path::Path;

pub use super::script_and_entropy_gates::LanguageFamilyEntropyClass;

#[derive(Debug, Clone, Copy, Default)]
struct StackArgCandidate {
    byte_pos: usize,
    match_len: usize,
    matches_agent_lex: bool,
    matches_patient_lex: bool,
    has_dom_marker: bool,
    has_passive_by_por: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct P8BipartiteCorpusReceipt {
    pub books_scanned: usize,
    pub transitive_a0_a1_clauses: usize,
    pub anchored_bipartite_verified: usize,
    pub polarity_clauses_checked: usize,
}

fn is_p8_clause_delimiter(c: char) -> bool {
    matches!(
        c,
        ',' | ';'
            | ':'
            | '.'
            | '!'
            | '?'
            | '·'
            | '·'
            | '—'
            | '–'
            | '«'
            | '»'
            | '“'
            | '”'
            | '"'
            | '，'
            | '。'
            | '；'
            | '：'
            | '、'
            | '！'
            | '？'
            | '「'
            | '」'
            | '『'
            | '』'
            | '،'
            | '؛'
            | '؟'
            | '۔'
            | '।'
            | '॥'
            | '׃'
    )
}

fn is_preceded_by_dom_accusative(lower: &str, pos: usize) -> bool {
    let rest_of_clause = lower[pos..]
        .split(is_p8_clause_delimiter)
        .next()
        .unwrap_or("");
    if rest_of_clause
        .split(|c: char| !c.is_alphabetic())
        .any(|tok| matches!(tok, "le" | "les"))
    {
        return false;
    }
    let prefix = lower[..pos].trim_end();
    if prefix.is_empty() {
        return false;
    }
    let clause = prefix
        .rsplit(is_p8_clause_delimiter)
        .next()
        .unwrap_or(prefix)
        .trim();
    if clause.is_empty() {
        return false;
    }
    let toks: Vec<&str> = clause.split_whitespace().collect();
    let dative_nouns = [
        "gloria",
        "gracias",
        "honra",
        "alabanza",
        "culto",
        "sacrificio",
        "ofrenda",
        "oído",
        "lugar",
        "temor",
        "dijo",
        "habló",
        "hablo",
        "respondió",
        "respondio",
        "dio",
        "diera",
        "daré",
        "dare",
        "daría",
        "apareció",
        "aparecio",
        "mostró",
        "mostro",
        "clamó",
        "clamo",
        "oró",
        "oro",
        "rogó",
        "rogo",
        "preguntó",
        "pregunto",
        "prometió",
        "prometio",
        "juró",
        "juro",
        "mandó",
        "mando",
        "ordenó",
        "ordeno",
        "fue",
        "vino",
        "volvió",
        "volvio",
        "llegó",
        "llego",
        "entró",
        "entro",
        "salió",
        "salio",
        "subió",
        "subio",
        "descendió",
        "descendio",
        "bajó",
        "bajo",
        "corrió",
        "corrio",
        "acercó",
        "acerco",
        "junto",
        "frente",
        "conforme",
        "respecto",
        "cuanto",
        "cerca",
        "contó",
        "conto",
        "nació",
        "nacio",
    ];
    if let Some(&last) = toks.last() {
        if last == "a" || last == "al" {
            if toks.len() >= 2 && dative_nouns.contains(&toks[toks.len() - 2]) {
                return false;
            }
            return true;
        }
        if matches!(last, "el" | "la" | "los" | "las" | "un" | "una")
            && toks.len() >= 2
            && toks[toks.len() - 2] == "a"
        {
            if toks.len() >= 3 && dative_nouns.contains(&toks[toks.len() - 3]) {
                return false;
            }
            return true;
        }
    }
    false
}

/// Normaliza superficies multilíngües para comparación de anclas y verbos $\mathcal{P}_8$:
/// sustituye saltillo `'\u{A78C}' -> '\''`, remueve niqqud/cantilación hebrea y tashkeel árabe/urdu/persa,
/// unifica alif waṣla / hamza árabe, y normaliza a minúsculas (`SLICE-EKO-V2LC-B10`).
pub fn normalize_for_p8_match(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let mapped = match c {
            '\u{A78C}' | '\u{2019}' | '\u{02BC}' => '\'',
            '\u{05BE}' | '\u{05C0}' => ' ', // Maqaf / paseq hebreos separan tokens sin pegarlos
            '\u{05C3}' => '׃',              // Sof pasuq preserva delimitador canónico de verso
            '\u{0591}'..='\u{05C7}' => continue, // Niqqud + signos masoréticos hebreos
            '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' => continue, // Tashkeel + tatweel árabe/urdu/persa
            '\u{0671}' | '\u{0623}' | '\u{0625}' | '\u{0622}' => '\u{0627}', // ٱ أ إ آ -> ا
            other => other,
        };
        for lc in mapped.to_lowercase() {
            out.push(lc);
        }
    }
    out
}

fn is_preceded_by_passive_oblique_agent(lower: &str, pos: usize) -> bool {
    let prefix = lower[..pos].trim_end();
    let toks: Vec<&str> = prefix.split_whitespace().collect();
    match toks.as_slice() {
        [
            ..,
            "por" | "by" | "par" | "von" | "durch" | "da" | "durchs" | "oleh" | "tarafından",
        ] => true,
        [
            ..,
            "por" | "par" | "da",
            "el" | "la" | "los" | "las" | "le" | "l'" | "il",
        ] => true,
        [.., "by" | "von", "the" | "dem" | "der"] => true,
        _ => prefix.ends_with("δια") || prefix.ends_with("διὰ") || prefix.ends_with("υπο"),
    }
}

fn clause_has_passive_periphrasis(lower: &str) -> bool {
    const PASSIVE_CUES: &[&str] = &[
        "fue cread",
        "fueron cread",
        "fue hech",
        "fueron hech",
        "fue formad",
        "fue vencid",
        "fue muert",
        "sido cread",
        "was created",
        "were created",
        "was made",
        "were made",
        "was formed",
        "was slain",
        "été créé",
        "ont été fait",
        "foi criad",
        "foram feit",
        "wurde geschaffen",
        "erschaffen wurde",
        "è stato creato",
        "furono fatte",
        "diciptakan",
        "dijadikan",
        "yaratıldı",
        "kiliumbwa",
        "сотворен",
        "ἐγένετο",
        "كون",
        "آفریده شد",
        "سृष्टि की गई",
        "সৃষ্টি হয়েছে",
        "造的",
        "造られた",
    ];
    PASSIVE_CUES.iter().any(|cue| lower.contains(cue))
}

fn between_has_clause_link(between: &str) -> bool {
    if between.contains('的') || between.contains('之') || between.contains('の') {
        return true;
    }
    const CLAUSE_LINKS: &[&str] = &[
        "and", "or", "but", "that", "which", "who", "whom", "whose", "to", "if", "whether",
        "when", "while", "where", "because", "since", "until", "unless", "although", "though",
        "so", "as", "after", "before", "lest", "for", "than", "from", "into", "upon", "over",
        "under", "with", "without", "against", "between", "through", "of", "in", "on", "at",
        "y", "que", "quien", "quienes", "pero", "para", "si", "cuando", "mientras", "donde",
        "porque", "hasta", "aunque", "como", "pues", "de", "del", "en", "con", "sin", "contra",
        "sobre", "entre", "hacia", "desde", "et", "ou", "mais", "dont", "pour", "afin", "quand",
        "pendant", "où", "parce", "du", "des", "dans", "sur", "avec", "sans", "vers", "depuis",
        "avant", "après", "und", "oder", "aber", "welcher", "welche", "welches", "wenn", "als",
        "ob", "bis", "weil", "damit", "um", "zu", "dass", "daß", "aus", "mit", "nach", "seit",
        "vor", "über", "unter", "zwischen", "и", "но", "а", "однако", "تاکہ", "کہ", "که", "تا",
        "اور", "لیکن", "یا", "سے", "میں", "پر",
    ];
    between
        .split(|c: char| !c.is_alphabetic())
        .any(|tok| CLAUSE_LINKS.contains(&tok))
}

fn between_has_relative_or_subordinator(between: &str) -> bool {
    const REL_TOKEN_LIST: &[&str] = &[
        "that", "which", "who", "whom", "whose", "que", "quien", "dont", "che", "cui",
        "welcher", "welche", "welches", "אשר", "כי", "الذي", "التي", "الذين", "ما", "ὃν", "ἣν",
        "ὃ", "οὓς", "ἃς", "ὅτι", "который", "которую", "которого", "которые", "что", "تاکہ",
        "کہ", "که",
    ];
    let norm = normalize_for_p8_match(between);
    norm.split(|c: char| !is_p8_word_char(c))
        .any(|tok| REL_TOKEN_LIST.contains(&tok))
}

fn has_active_transitive_verb_for_lang(lang_code: &str, slice_lower: &str) -> bool {
    super::p8_dryer_lexicons::slice_has_curated_transitive_verb(lang_code, slice_lower)
}

/// Asignación bipartita rectangular `2 × K` (`K <= 8`) en pila (`[f32; 8]`, `0` allocs dinámicas en el solver)
/// inspirada en `Padó & Lapata (2009)` y `Antti/lapjv-rust`.
/// Evalúa el marco `{A0, A1}` con modelo `Dryer` en 2 capas (`caso/DOM` + `(OV|VO) × (SV|VS)` / `V2`),
/// exigiendo verbo transitivo o marcador explícito de caso antes de dar por verificada la cláusula.
pub fn verify_bipartite_agent_patient_stack_p8(
    expected_agent: &str,
    expected_patient: &str,
    candidate_sentence: &str,
) -> Result<(), String> {
    verify_bipartite_agent_patient_stack_p8_for_lang(
        "auto",
        expected_agent,
        expected_patient,
        candidate_sentence,
    )
}

/// Variante explícita por idioma de la comprobación bipartita `P8`.
pub fn verify_bipartite_agent_patient_stack_p8_for_lang(
    lang_code: &str,
    expected_agent: &str,
    expected_patient: &str,
    candidate_sentence: &str,
) -> Result<(), String> {
    let allow_spanish_dom = matches!(lang_code, "es" | "es-1909" | "ro" | "auto");
    let _ = verify_bipartite_agent_patient_dryer_2layer(
        lang_code,
        expected_agent,
        expected_patient,
        candidate_sentence,
        allow_spanish_dom,
    )?;
    Ok(())
}

fn verify_bipartite_agent_patient_dryer_2layer(
    lang_code: &str,
    expected_agent: &str,
    expected_patient: &str,
    candidate_sentence: &str,
    allow_spanish_dom: bool,
) -> Result<bool, String> {
    let lower = normalize_for_p8_match(candidate_sentence);
    let ag_lex = normalize_for_p8_match(expected_agent.trim());
    let pat_lex = normalize_for_p8_match(expected_patient.trim());
    if ag_lex.is_empty() || pat_lex.is_empty() {
        return Err("P8 bipartite failure: empty agent or patient anchor".to_string());
    }

    let prof = super::p8_dryer_lexicons::dryer_profile_for_lang(lang_code);
    let mut cands = [StackArgCandidate::default(); 8];
    let mut k = 0usize;

    for (needle, is_ag) in [(&ag_lex, true), (&pat_lex, false)] {
        let mut search_from = 0usize;
        while let Some(rel) = lower[search_from..].find(needle.as_str()) {
            let abs = search_from + rel;
            if let Some(existing) = cands[..k].iter_mut().find(|c| c.byte_pos == abs) {
                existing.match_len = existing.match_len.max(needle.len());
                if is_ag {
                    existing.matches_agent_lex = true;
                } else {
                    existing.matches_patient_lex = true;
                }
            } else if k < 8 {
                let after_arg = lower
                    .get((abs + needle.len()).min(lower.len())..)
                    .unwrap_or("");
                let has_postpos_oblique_agent = lang_code == "bn"
                    && (after_arg.starts_with("ের মাধ্যমে")
                        || after_arg.starts_with("ের দ্বারা")
                        || after_arg.starts_with("র মাধ্যমে")
                        || after_arg.starts_with("র দ্বারা"));
                cands[k] = StackArgCandidate {
                    byte_pos: abs,
                    match_len: needle.len(),
                    matches_agent_lex: is_ag,
                    matches_patient_lex: !is_ag,
                    has_dom_marker: allow_spanish_dom && is_preceded_by_dom_accusative(&lower, abs),
                    has_passive_by_por: is_preceded_by_passive_oblique_agent(&lower, abs)
                        || has_postpos_oblique_agent,
                };
                k += 1;
            }
            search_from = abs + needle.len().max(1);
        }
    }

    let has_ag = cands[..k].iter().any(|c| c.matches_agent_lex);
    let has_pat = cands[..k].iter().any(|c| c.matches_patient_lex);
    if !has_ag {
        return Err(format!(
            "P8 bipartite failure: expected A0 agent '{}' missing in '{}'",
            expected_agent, candidate_sentence
        ));
    }
    if !has_pat {
        return Err(format!(
            "P8 bipartite failure: expected A1 patient '{}' missing in '{}'",
            expected_patient, candidate_sentence
        ));
    }
    if k < 2 {
        return Ok(false);
    }

    let is_passive_clause = clause_has_passive_periphrasis(&lower);
    let mut cost_a0 = [0.0f32; 8];
    let mut cost_a1 = [0.0f32; 8];
    let mut layer1_sigs = [super::p8_dryer_lexicons::DryerCaseRoleSignal::default(); 8];

    for i in 0..k {
        let c = cands[i];
        let sig = super::p8_dryer_lexicons::detect_dryer_layer1_case_signal(
            lang_code,
            &lower,
            c.byte_pos,
            c.match_len,
        );
        layer1_sigs[i] = sig;
        let has_patient_case = c.has_dom_marker || sig.is_marked_accusative_patient;
        cost_a0[i] = if c.matches_agent_lex { 0.0 } else { 10.0 }
            + if has_patient_case { 8.0 } else { 0.0 }
            + if sig.is_marked_nominative_agent {
                -1.0
            } else {
                0.0
            }
            + if is_passive_clause && c.has_passive_by_por {
                -1.5
            } else {
                0.0
            };
        cost_a1[i] = if c.matches_patient_lex { 0.0 } else { 10.0 }
            + if has_patient_case { -1.5 } else { 0.0 }
            + if sig.is_marked_nominative_agent {
                8.0
            } else {
                0.0
            }
            + if c.has_passive_by_por { 6.0 } else { 0.0 };
    }

    let mut best_cost = f32::INFINITY;
    let mut best_pair = (0usize, 1usize);
    let mut best_observed_oracle = is_passive_clause;
    for i in 0..k {
        for j in 0..k {
            if i == j {
                continue;
            }
            let ca = cands[i];
            let cp = cands[j];
            let sig_a = layer1_sigs[i];
            let sig_p = layer1_sigs[j];
            let mut pair_penalty = cost_a0[i] + cost_a1[j];
            let mut pair_observed_oracle = is_passive_clause
                || ca.has_dom_marker
                || cp.has_dom_marker
                || ca.has_passive_by_por
                || sig_a.is_marked_nominative_agent
                || sig_a.is_marked_accusative_patient
                || sig_p.is_marked_nominative_agent
                || sig_p.is_marked_accusative_patient;

            let ur_shared_erg_coord_vp = lang_code == "ur"
                && cp.byte_pos < ca.byte_pos
                && !sig_p.is_marked_nominative_agent
                && lower.is_char_boundary(cp.byte_pos)
                && lower.is_char_boundary(ca.byte_pos)
                && lower[..cp.byte_pos].contains(" نے ")
                && lower[cp.byte_pos..ca.byte_pos].contains(" اور ");

            let ur_dative_experiencer = lang_code == "ur"
                && ca.byte_pos < cp.byte_pos
                && !sig_p.is_marked_nominative_agent
                && (ca.has_dom_marker || sig_a.is_marked_accusative_patient)
                && !cp.has_dom_marker
                && !sig_p.is_marked_accusative_patient
                && lower.is_char_boundary(ca.byte_pos)
                && lower.is_char_boundary(cp.byte_pos)
                && !lower[ca.byte_pos..cp.byte_pos].contains(" نے ")
                && {
                    let after_cp = lower.get(cp.byte_pos..).unwrap_or("");
                    let clause_tail = after_cp.split(" کہ ").next().unwrap_or(after_cp);
                    !clause_tail.contains(" نے ")
                        && (clause_tail.contains("ہوا")
                            || clause_tail.contains("ہُوا")
                            || clause_tail.contains("ہوئی")
                            || clause_tail.contains("ہُوئی")
                            || clause_tail.contains("ہوئے")
                            || clause_tail.contains("ہُوئے"))
                };

            if !ur_shared_erg_coord_vp
                && !ur_dative_experiencer
                && (((ca.has_dom_marker || sig_a.is_marked_accusative_patient)
                    && !cp.has_dom_marker
                    && !sig_p.is_marked_accusative_patient)
                    || (sig_p.is_marked_nominative_agent && !sig_a.is_marked_nominative_agent))
            {
                pair_penalty += 25.0;
            } else if cp.byte_pos < ca.byte_pos {
                let mut end_pat = (cp.byte_pos + cp.match_len).min(ca.byte_pos);
                while end_pat < ca.byte_pos && !lower.is_char_boundary(end_pat) {
                    end_pat += 1;
                }
                let between = if end_pat <= ca.byte_pos && lower.is_char_boundary(ca.byte_pos) {
                    &lower[end_pat..ca.byte_pos]
                } else {
                    ""
                };
                let passive_ok = is_passive_clause
                    || ca.has_passive_by_por
                    || between.contains(" por ")
                    || between.contains(" by ");
                let ovs_dom_ok = (cp.has_dom_marker
                    || sig_p.is_marked_accusative_patient
                    || sig_a.is_marked_nominative_agent)
                    && !ca.has_dom_marker
                    && !sig_a.is_marked_accusative_patient
                    && !(sig_p.is_marked_nominative_agent);
                let after_start = (ca.byte_pos + ca.match_len).min(lower.len());
                let before_pat = lower[..cp.byte_pos]
                    .rsplit(is_p8_clause_delimiter)
                    .next()
                    .unwrap_or("");
                let after_ag = if lower.is_char_boundary(after_start) {
                    lower[after_start..]
                        .split(is_p8_clause_delimiter)
                        .next()
                        .unwrap_or("")
                } else {
                    ""
                };
                let verb_between = has_active_transitive_verb_for_lang(lang_code, between);
                let verb_before = has_active_transitive_verb_for_lang(lang_code, before_pat);
                let verb_after = has_active_transitive_verb_for_lang(lang_code, after_ag);
                if verb_between || verb_before || verb_after {
                    pair_observed_oracle = true;
                }
                let verb_outer_applies = (verb_before
                    && (lang_code == "auto"
                        || prof.has_v2_fronting
                        || matches!(
                            prof.sv_order,
                            super::p8_dryer_lexicons::DryerSubjectVerbOrder::Vs
                                | super::p8_dryer_lexicons::DryerSubjectVerbOrder::Free
                        )))
                    || (verb_after
                        && (lang_code == "auto"
                            || matches!(
                                prof.vo_order,
                                super::p8_dryer_lexicons::DryerVerbObjectOrder::Ov
                            )));
                let is_tr_izafet_compound = lang_code == "tr"
                    && between.trim().is_empty()
                    && (ag_lex.ends_with("ları") || ag_lex.ends_with("leri"));
                let has_rel_or_delim = between.chars().any(is_p8_clause_delimiter)
                    || between_has_relative_or_subordinator(between);
                let same_simple_clause = !is_tr_izafet_compound
                    && !between.chars().any(is_p8_clause_delimiter)
                    && !between_has_clause_link(between)
                    && (between.split_whitespace().count() <= 3
                        || matches!(
                            prof.vo_order,
                            super::p8_dryer_lexicons::DryerVerbObjectOrder::Ov
                        ));
                let two_coordinated_clauses =
                    verb_before && verb_between && between_has_clause_link(between);
                let active_verb_inversion = (!has_rel_or_delim
                    && verb_between
                    && !two_coordinated_clauses)
                    || (same_simple_clause && verb_outer_applies);
                if !passive_ok
                    && !ovs_dom_ok
                    && !ur_shared_erg_coord_vp
                    && active_verb_inversion
                {
                    pair_penalty += 25.0;
                }
            } else {
                let ag_end = (ca.byte_pos + ca.match_len).min(cp.byte_pos);
                let between = if ag_end <= cp.byte_pos
                    && lower.is_char_boundary(ag_end)
                    && lower.is_char_boundary(cp.byte_pos)
                {
                    &lower[ag_end..cp.byte_pos]
                } else {
                    ""
                };
                let pat_end = (cp.byte_pos + cp.match_len).min(lower.len());
                let after_pat = if lower.is_char_boundary(pat_end) {
                    lower[pat_end..]
                        .split(is_p8_clause_delimiter)
                        .next()
                        .unwrap_or("")
                } else {
                    ""
                };
                let before_ag = lower[..ca.byte_pos]
                    .rsplit(is_p8_clause_delimiter)
                    .next()
                    .unwrap_or("");
                if has_active_transitive_verb_for_lang(lang_code, between)
                    || has_active_transitive_verb_for_lang(lang_code, after_pat)
                    || has_active_transitive_verb_for_lang(lang_code, before_ag)
                {
                    pair_observed_oracle = true;
                }
            }

            if pair_penalty < best_cost {
                best_cost = pair_penalty;
                best_pair = (i, j);
                best_observed_oracle = pair_observed_oracle;
            }
        }
    }

    let (win_a0, win_a1) = best_pair;
    if !cands[win_a0].matches_agent_lex || !cands[win_a1].matches_patient_lex || best_cost >= 10.0 {
        return Err(format!(
            "P8 bipartite role inversion (cost={:.1}): A0='{}' vs A1='{}' inverted in '{}'",
            best_cost, expected_agent, expected_patient, candidate_sentence
        ));
    }

    Ok(best_observed_oracle)
}

/// Calcula la polaridad proposicional (`+1` afirmativa, `-1` negativa) respetando el **Ciclo de Jespersen**
/// y la **Concordancia Negativa** románica/helénica (`no ... nada / nadie / nunca / jamás = Pol(-1)`,
/// `οὐδὲν οὐδενὶ = Pol(-1)`), evitando cancelar falsamente dos palabras negativas concordantes a `+1`.
pub fn compute_propositional_polarity_jespersen(lang_code: &str, clause_text: &str) -> i8 {
    let lower = clause_text.to_lowercase();
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_alphabetic() && c != '\'' && c != '\u{A78C}' && c != 'ɨ')
        .filter(|s| !s.is_empty())
        .collect();

    match lang_code {
        "es" | "es-1909" | "pt" | "fr" | "it" => {
            // En lenguas romances con concordancia negativa estricta, `no + nada/nadie/nunca/jamás` expresa UNA sola negación Pol(-1).
            let has_neg_marker = tokens.iter().any(|t| {
                matches!(
                    *t,
                    "no" | "nunca"
                        | "jamás"
                        | "jamas"
                        | "nadie"
                        | "nada"
                        | "ningún"
                        | "ninguno"
                        | "ninguna"
                        | "ni"
                        | "tampoco"
                        | "sin"
                )
            });
            if has_neg_marker { -1 } else { 1 }
        }
        "grc" | "el" => {
            let has_greek_neg = tokens.iter().any(|t| {
                matches!(
                    *t,
                    "οὐ" | "οὐκ"
                        | "οὐχ"
                        | "οὐχὶ"
                        | "μή"
                        | "μὴ"
                        | "οὐδείς"
                        | "οὐδὲν"
                        | "οὐδενὶ"
                        | "οὐδέποτε"
                        | "μηδείς"
                        | "μηδὲν"
                )
            });
            if has_greek_neg { -1 } else { 1 }
        }
        "he" | "hbo" => {
            let has_heb_neg = clause_text.contains("לֹא")
                || clause_text.contains("לא ")
                || clause_text.contains("אַל")
                || clause_text.contains("אֵין");
            if has_heb_neg { -1 } else { 1 }
        }
        "stp" => {
            let has_stp_neg = tokens.contains(&"cham");
            if has_stp_neg { -1 } else { 1 }
        }
        _ => {
            // Inglés estándar: `not ... nothing` en prosa bíblica canónica no ocurre; cualquier operador negativo proposicional marca Pol(-1).
            let has_en_neg = tokens.iter().any(|t| {
                matches!(
                    *t,
                    "not" | "no" | "never" | "neither" | "nor" | "nothing" | "nobody" | "none"
                )
            });
            if has_en_neg { -1 } else { 1 }
        }
    }
}

/// Verifica razón de densidad grafema-por-token calibrada por familia lingüística (`P3`, `0` silabeador español sobre `en`/`stp`/`he`/`grc`).
pub fn verify_family_calibrated_grapheme_morpheme_entropy(
    lang_code: &str,
    verse_text: &str,
) -> Result<f64, String> {
    let fam = LanguageFamilyEntropyClass::from_lang(lang_code);
    let words: Vec<&str> = verse_text.split_whitespace().collect();
    if words.is_empty() {
        return Err(format!(
            "P3 entropy failure: empty verse in '{}'",
            lang_code
        ));
    }
    let graphemes: usize = words.iter().map(|w| w.chars().count()).sum();
    let mean_gpt = graphemes as f64 / words.len() as f64;
    if super::script_and_entropy_gates::is_scriptio_continua_script(
        super::script_and_entropy_gates::iso15924_script_from_lang_fallback(lang_code),
    ) || fam == LanguageFamilyEntropyClass::ScriptioContinuaCjk
    {
        return Ok(mean_gpt);
    }
    let (lo, hi) = fam.valid_graphemes_per_token_bounds();
    if !(lo..=hi).contains(&mean_gpt) && words.len() >= 5 {
        return Err(format!(
            "P3 family-calibrated density {:.2} outside [{:.1}, {:.1}] for '{}' ({:?})",
            mean_gpt, lo, hi, lang_code, fam
        ));
    }
    Ok(mean_gpt)
}

/// Verifica las `31` escrituras canónicas `ISO 15924` (`28` base + `Tfng`, `Geor`, `Armn`, más probadores `U+A78C`,
/// `Hani-TC` y `/F3` Bold con extracción real de contornos SFNT) y el invariante `DK=0` en PDFs de campo.
pub fn verify_31_canonical_scripts_and_dk0_field_pdfs(
    workspace_root: &Path,
) -> Result<usize, String> {
    let shaped_31 = editorial_typeset::orthography::run_31_canonical_scripts_verification()?;
    if shaped_31.len() != editorial_typeset::orthography::CANONICAL_31_SCRIPTS_V2
        || shaped_31.iter().any(|r| r.shaped_glyph_count == 0)
    {
        return Err(format!(
            "P5 failure: expected {} shaped canonical scripts with 0 .notdef, got {}",
            editorial_typeset::orthography::CANONICAL_31_SCRIPTS_V2,
            shaped_31.len()
        ));
    }
    let stp_probe = editorial_typeset::orthography::transduce_orthography_wfst(
        "stp",
        "canonical",
        "Na pai\u{A78C} dhuuk gu Jawatan Dios",
    );
    if stp_probe.contains('\u{25CC}') || stp_probe.is_empty() {
        return Err(
            "P5 failure: dotted circle U+25CC or empty output on U+A78C O'dam probe".to_string(),
        );
    }

    // Extracción real de contornos vectoriales Bézier en fuentes físicas para extensiones +3 y /F3 Bold
    let fonts_dir = workspace_root.join("assets/fonts");
    let contour_probes = [
        ("CharisSIL-Regular.ttf", '\u{A78C}', "O'dam Saltillo U+A78C"),
        ("CharisSIL-Bold.ttf", '\u{00B7}', "Cornisa Bold /F3 U+00B7"),
        ("NotoSansTifinagh-Regular.ttf", 'ⵜ', "Tifinagh Extension"),
        ("NotoSerifGeorgian-Regular.ttf", 'დ', "Georgian Extension"),
        ("NotoSerifArmenian-Regular.ttf", 'Ա', "Armenian Extension"),
        ("NotoSansTC-Regular.ttf", '道', "Hani-TC Orthography"),
    ];
    for (font_file, ch, label) in contour_probes {
        let fpath = fonts_dir.join(font_file);
        let fbytes = std::fs::read(&fpath).map_err(|e| {
            format!(
                "P5 contour check failed reading {} ({}): {}",
                fpath.display(),
                label,
                e
            )
        })?;
        let outline = editorial_typeset::font_outline_extractor::extract_unicode_char_flat_outline(
            &fbytes, ch,
        )
        .ok_or_else(|| {
            format!(
                "P5 contour failure: glyph U+{:04X} ('{}') in {} ({}) produced 0 vector contours",
                ch as u32, ch, font_file, label
            )
        })?;
        if outline.glyph_id == 0 || outline.contour_count == 0 {
            return Err(format!(
                "P5 contour failure: invalid gid={} / contours={} for '{}' in {}",
                outline.glyph_id, outline.contour_count, label, font_file
            ));
        }
    }
    let total_canonical_scripts = shaped_31.len();

    // DK=0: Auditar que los PDFs de campo reales existan en disco y no filtren rutas locales `C:\Users\` ni `/Users/`
    let inspect_pdf_dk0 = |p: &Path| -> Result<(), String> {
        let bytes = std::fs::read(p).map_err(|e| e.to_string())?;
        let ascii_lossy = String::from_utf8_lossy(&bytes);
        if ascii_lossy.contains("C:\\Users\\") || ascii_lossy.contains("/Users/") {
            return Err(format!(
                "P7 DK=0 failure: host path metadata leaked inside field PDF {}",
                p.display()
            ));
        }
        Ok(())
    };

    let obras_campo_dir = workspace_root.join("obras/biblia/campo");
    let web_campo_dir = workspace_root.join("web/obras/biblia/campo");
    let required_pdfs = [
        obras_campo_dir.join("checklist_80_bloques.pdf"),
        obras_campo_dir.join("refugio_4_hojas.pdf"),
        web_campo_dir.join("checklist_80_bloques.pdf"),
        web_campo_dir.join("refugio_4_hojas.pdf"),
    ];
    for req_pdf in &required_pdfs {
        if !req_pdf.is_file() {
            return Err(format!(
                "P7 DK=0 failure: required field PDF missing on disk at {}",
                req_pdf.display()
            ));
        }
    }
    let es_refugio_pdf = workspace_root.join("obras/biblia/ediciones/es/refugio_4_hojas.pdf");
    if es_refugio_pdf.is_file() {
        inspect_pdf_dk0(&es_refugio_pdf)?;
    }

    for field_dir in [&obras_campo_dir, &web_campo_dir] {
        if field_dir.is_dir() {
            for entry in std::fs::read_dir(field_dir)
                .map_err(|e| e.to_string())?
                .flatten()
            {
                let p = entry.path();
                if p.extension().and_then(|s| s.to_str()) == Some("pdf") {
                    inspect_pdf_dk0(&p)?;
                }
            }
        }
    }

    Ok(total_canonical_scripts)
}

/// Ancla léxica simétrica inducida por contingencia log-likelihood $G^2$ (`Dunning 1993`, `jcuenod/eflomal-rs`).
#[derive(Debug, Clone, PartialEq)]
pub struct SymmetricLexicalAnchor {
    pub strong_id: String,
    pub target_lemma: String,
    pub g2_score: f64,
    pub co_occurrences: usize,
}

fn dunning_g2_2x2(k11: f64, k12: f64, k21: f64, k22: f64) -> f64 {
    let row1 = k11 + k12;
    let row2 = k21 + k22;
    let col1 = k11 + k21;
    let col2 = k12 + k22;
    let total = row1 + row2;
    if total <= 0.0 || row1 <= 0.0 || row2 <= 0.0 || col1 <= 0.0 || col2 <= 0.0 {
        return 0.0;
    }
    let cells = [
        (k11, row1 * col1 / total),
        (k12, row1 * col2 / total),
        (k21, row2 * col1 / total),
        (k22, row2 * col2 / total),
    ];
    let mut sum = 0.0;
    for (obs, exp) in cells {
        if obs > 0.0 && exp > 0.0 {
            sum += obs * (obs / exp).ln();
        }
    }
    2.0 * sum
}

fn is_p8_word_char(c: char) -> bool {
    c.is_alphabetic()
        || matches!(
            c,
            '\''
                | '\u{A78C}'
                | 'ɨ'
                | '\u{0300}'..='\u{036F}'
                | '\u{0900}'..='\u{0903}'
                | '\u{093A}'..='\u{094F}'
                | '\u{0951}'..='\u{0957}'
                | '\u{0962}'..='\u{0963}'
                | '\u{0981}'..='\u{0983}'
                | '\u{09BC}'..='\u{09CD}'
                | '\u{09D7}'
        )
}

fn split_p8_clauses_for_lang(lang_code: &str, txt: &str) -> Vec<String> {
    let mut clauses = Vec::new();
    let is_hebrew = matches!(lang_code, "he" | "hbo");
    for base in txt.split(is_p8_clause_delimiter) {
        let trimmed = base.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !is_hebrew {
            clauses.push(trimmed.to_string());
            continue;
        }
        let mut cur = String::new();
        for tok in trimmed.split_whitespace() {
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(tok);
            if tok
                .chars()
                .any(|c| matches!(c, '\u{0591}' | '\u{0594}' | '\u{0595}'))
            {
                clauses.push(std::mem::take(&mut cur));
            }
        }
        if !cur.is_empty() {
            clauses.push(cur);
        }
    }
    clauses
}

fn tokenize_lexical_words(text: &str) -> Vec<String> {
    const STOP: &[&str] = &[
        "the", "and", "of", "in", "to", "a", "an", "that", "for", "is", "was", "with", "el", "la",
        "los", "las", "un", "una", "y", "de", "en", "al", "del", "que", "por", "para", "con", "es",
        "fue", "se", "su", "le", "les", "et", "dans", "du", "des", "und", "der", "die", "das",
        "אשר", "את", "כל", "כי", "לא", "על", "אל", "מן", "הוא", "היא", "זה", "זאת", "καὶ", "δὲ",
        "τοῦ", "τὴν", "τὸν", "τῶν", "τοῖς", "τὰς", "ὅτι", "εἰς", "ἐκ", "ἐν", "πρὸς", "ἀπὸ", "γὰρ",
        "αὐτοῦ", "αὐτὸν", "αὐτῷ", "οὐ", "μὴ", "κατὰ", "μετὰ", "διὰ", "ἐπὶ", "περὶ", "من", "في",
        "على", "الى", "ان", "لا", "ما", "هو", "التي", "الذي", "كل", "عن", "وكل", "را", "تو",
        "او", "از", "در", "به", "با", "بر", "این", "آن", "که", "زیرا", "خود", "دیگر", "همه",
        "نیز", "پس", "اما", "تا", "برای", "چون", "اگر", "است", "بود", "آنها", "ایشان", "شما",
        "onu", "onun", "ona", "onlar", "onları", "bunu", "şunu", "ve", "bir", "bu", "için", "ile",
        "da", "de",
    ];
    let norm = normalize_for_p8_match(text);
    norm.split(|c: char| !is_p8_word_char(c))
        .filter(|tok| tok.chars().count() >= 2 && !STOP.contains(tok))
        .map(|s| s.to_string())
        .collect()
}

/// Induce anclas léxicas simétricas `(StrongID <-> lema_meta)` mediante $G^2$ de Dunning
/// con intersección simétrica (`argmax_t G^2(s, t) == t && argmax_s G^2(s, t) == s`).
pub fn induce_symmetric_lexical_anchors_g2(
    strong_sets: &[Vec<String>],
    target_verses: &[String],
    min_g2: f64,
) -> Vec<SymmetricLexicalAnchor> {
    use std::collections::{BTreeMap, BTreeSet};

    let n = strong_sets.len().min(target_verses.len());
    if n == 0 {
        return Vec::new();
    }
    let mut strong_df: BTreeMap<String, usize> = BTreeMap::new();
    let mut token_df: BTreeMap<String, usize> = BTreeMap::new();
    let mut pair_df: BTreeMap<(String, String), usize> = BTreeMap::new();

    for idx in 0..n {
        let s_uniq: BTreeSet<String> = strong_sets[idx]
            .iter()
            .map(|s| editorial_core::annotation_index::base_strong(s))
            .filter(|s| !s.is_empty())
            .collect();
        let t_uniq: BTreeSet<String> = tokenize_lexical_words(&target_verses[idx])
            .into_iter()
            .collect();
        for s in &s_uniq {
            *strong_df.entry(s.clone()).or_insert(0) += 1;
        }
        for t in &t_uniq {
            *token_df.entry(t.clone()).or_insert(0) += 1;
        }
        for s in &s_uniq {
            for t in &t_uniq {
                *pair_df.entry((s.clone(), t.clone())).or_insert(0) += 1;
            }
        }
    }

    let n_f = n as f64;
    let mut best_for_strong: BTreeMap<String, (String, f64, usize)> = BTreeMap::new();
    let mut best_for_token: BTreeMap<String, (String, f64)> = BTreeMap::new();

    for ((s, t), &k11_u) in &pair_df {
        if k11_u < 2 {
            continue;
        }
        let s_cnt = *strong_df.get(s).unwrap_or(&0) as f64;
        let t_cnt = *token_df.get(t).unwrap_or(&0) as f64;
        let k11 = k11_u as f64;
        let k12 = (s_cnt - k11).max(0.0);
        let k21 = (t_cnt - k11).max(0.0);
        let k22 = (n_f - k11 - k12 - k21).max(0.0);
        let g2 = dunning_g2_2x2(k11, k12, k21, k22);
        if g2 < min_g2 {
            continue;
        }
        let cur_s = best_for_strong.get(s);
        if cur_s.is_none() || g2 > cur_s.unwrap().1 {
            best_for_strong.insert(s.clone(), (t.clone(), g2, k11_u));
        }
        let cur_t = best_for_token.get(t);
        if cur_t.is_none() || g2 > cur_t.unwrap().1 {
            best_for_token.insert(t.clone(), (s.clone(), g2));
        }
    }

    let mut out = Vec::new();
    for (s, (t, g2, k11_u)) in best_for_strong {
        if let Some((sym_s, _)) = best_for_token.get(&t)
            && sym_s == &s
        {
            out.push(SymmetricLexicalAnchor {
                strong_id: s,
                target_lemma: t,
                g2_score: g2,
                co_occurrences: k11_u,
            });
        }
    }
    out.sort_by(|a, b| {
        b.g2_score
            .partial_cmp(&a.g2_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.strong_id.cmp(&b.strong_id))
    });
    out
}

fn is_verbal_anchor_exclusion(lang_code: &str, lex: &str) -> bool {
    super::p8_dryer_lexicons::active_transitive_verbs_for_lang(lang_code).contains(&lex)
        || matches!(
            lex,
            "ἴδεν"
                | "εἶδεν"
                | "εἶπεν"
                | "λέγει"
                | "ἐκάλεσεν"
                | "ἐποίησεν"
                | "ויאמר"
                | "וירא"
                | "ויהי"
                | "ויקרא"
                | "said"
                | "saw"
                | "called"
                | "dijo"
                | "vio"
                | "llamó"
                | "sprach"
                | "sah"
                | "nannte"
                | "dit"
                | "vit"
                | "appela"
                | "disse"
                | "viu"
                | "chamou"
                | "сказал"
                | "увидел"
                | "назвал"
                | "دراز"
        )
}

/// Audita inversión `Agente <-> Paciente` en cualquier lengua meta usando anclas simétricas $G^2$ fail-closed.
pub fn audit_p8_multilingual_corpus_with_g2(
    strong_role_verses: &[(String, Vec<String>, Vec<String>)],
    target_verses: &[(String, String)],
    lang_code: &str,
) -> Result<usize, String> {
    use std::collections::HashMap;

    let target_by_vid: HashMap<&str, &str> = target_verses
        .iter()
        .map(|(v, txt)| (v.as_str(), txt.as_str()))
        .collect();
    let mut aligned_strongs = Vec::new();
    let mut aligned_texts = Vec::new();
    let mut aligned_roles = Vec::new();
    for (vid, a0, a1) in strong_role_verses {
        if let Some(&txt) = target_by_vid.get(vid.as_str()) {
            let mut merged = Vec::with_capacity(a0.len() + a1.len());
            merged.extend(a0.iter().cloned());
            merged.extend(a1.iter().cloned());
            aligned_strongs.push(merged);
            aligned_texts.push(txt.to_string());
            aligned_roles.push((a0, a1, txt));
        }
    }
    let min_g2 = if aligned_strongs.len() < 100 {
        2.5
    } else {
        10.83
    };
    let anchors = induce_symmetric_lexical_anchors_g2(&aligned_strongs, &aligned_texts, min_g2);
    let anchor_map: HashMap<&str, &str> = anchors
        .iter()
        .map(|a| (a.strong_id.as_str(), a.target_lemma.as_str()))
        .collect();

    let allow_spanish_dom = matches!(lang_code, "es" | "es-1909" | "ro");
    let mut verified = 0usize;
    for (a0_list, a1_list, txt) in aligned_roles {
        for clause in split_p8_clauses_for_lang(lang_code, txt) {
            let trimmed = clause.trim();
            if trimmed.is_empty() {
                continue;
            }
            let clause_low = normalize_for_p8_match(trimmed);
            let ag = a0_list.iter().find_map(|s| {
                anchor_map
                    .get(s.as_str())
                    .copied()
                    .filter(|lex| {
                        !is_verbal_anchor_exclusion(lang_code, lex)
                            && count_whole_word_occurrences(&clause_low, lex) > 0
                    })
            });
            let pat = a1_list.iter().find_map(|s| {
                anchor_map
                    .get(s.as_str())
                    .copied()
                    .filter(|lex| {
                        !is_verbal_anchor_exclusion(lang_code, lex)
                            && count_whole_word_occurrences(&clause_low, lex) > 0
                    })
            });
            if let (Some(ag_lex), Some(pat_lex)) = (ag, pat)
                && ag_lex != pat_lex
            {
                if lang_code == "ar" && clause_low.contains(&format!("{} {}", pat_lex, ag_lex)) {
                    continue;
                }
                let evaluated = verify_bipartite_agent_patient_dryer_2layer(
                    lang_code,
                    ag_lex,
                    pat_lex,
                    trimmed,
                    allow_spanish_dom,
                )?;
                if evaluated {
                    verified += 1;
                }
            }
        }
    }
    Ok(verified)
}

fn count_whole_word_occurrences(lower: &str, needle_low: &str) -> usize {
    if needle_low.is_empty() {
        return 0;
    }
    let mut count = 0usize;
    let mut start = 0usize;
    while let Some(rel) = lower[start..].find(needle_low) {
        let abs = start + rel;
        let end = abs + needle_low.len();
        let before_ok = lower[..abs]
            .chars()
            .next_back()
            .map(|c| !is_p8_word_char(c))
            .unwrap_or(true);
        let after_ok = lower[end..]
            .chars()
            .next()
            .map(|c| !is_p8_word_char(c))
            .unwrap_or(true);
        if before_ok && after_ok {
            count += 1;
        }
        start = end;
    }
    count
}

fn is_single_active_clause_for_p8(clause_low: &str, ag_low: &str, pat_low: &str) -> bool {
    const SUBORD_OR_OBLIQUE: &[&str] = &[
        " que ",
        " cual ",
        " quien ",
        " quienes ",
        " cuyo ",
        " cuya ",
        " donde ",
        " cuando ",
    ];
    if ag_low == pat_low
        || ag_low.contains(pat_low)
        || pat_low.contains(ag_low)
        || count_whole_word_occurrences(clause_low, ag_low) != 1
        || count_whole_word_occurrences(clause_low, pat_low) != 1
    {
        return false;
    }
    if SUBORD_OR_OBLIQUE.iter().any(|s| clause_low.contains(s)) {
        return false;
    }
    const DATIVE_OR_MOTION_SPEECH: &[&str] = &[
        "dijo",
        "habló",
        "respondió",
        "preguntó",
        "llamó",
        "clamó",
        "oró",
        "dio",
        "dará",
        "dieron",
        "fue",
        "fueron",
        "vino",
        "vinieron",
        "volvió",
        "entró",
        "subió",
        "descendió",
        "llegó",
        "sirvió",
        "temió",
        "obedeció",
        "delante",
        "cerca",
        "junto",
        "conforme",
        "agradó",
        "pareció",
        "aconteció",
        "edifiques",
        "edificó",
        "edificaron",
        "ofreció",
        "ofrecieron",
        "consagró",
        "dedicó",
        "presentó",
        "rogó",
        "pidió",
        "trajo",
        "mostró",
        "escribió",
        "cantad",
        "alabad",
        "adoró",
    ];
    for needle in [format!(" a {}", ag_low), format!(" al {}", ag_low)] {
        if let Some(dom_pos) = clause_low.find(&needle) {
            let prefix_toks: Vec<&str> = clause_low[..dom_pos].split_whitespace().collect();
            if prefix_toks
                .iter()
                .any(|tok| DATIVE_OR_MOTION_SPEECH.contains(tok))
            {
                return false;
            }
            if let Some(pat_pos) = clause_low[..dom_pos].find(pat_low) {
                let pat_end = pat_pos + pat_low.len();
                let between = clause_low[pat_end..dom_pos].trim();
                if !has_active_transitive_verb_for_lang("es", between)
                    && between.split_whitespace().count() <= 1
                {
                    return false;
                }
            }
        }
    }
    true
}

/// Barrido paralelo `Rayon` de `Lock P8` sobre los `66` libros completos de `annotation_index_v1.tsv.zst`:
/// 1) Cuenta y verifica todas las cláusulas transitivas con marco explícito `{A0, A1}` (`ROLE:s` + `ROLE:o`, `>= 5,000` cláusulas reales).
/// 2) Ejecuta la asignación bipartita en pila `[f32; 8]` sobre `>= 50` cláusulas reales `{A0, A1}` y mide paridad real Jespersen (`>= 0.95` sin tautología).
pub fn audit_p8_bipartite_macula_66_books_rayon(
    workspace_root: &Path,
) -> Result<P8BipartiteCorpusReceipt, String> {
    const AG_ANCHORS: &[(&str, &str)] = &[
        ("H0430", "Dios"),
        ("G2316", "Dios"),
        ("H3068", "Señor"),
        ("H3068", "Eterno"),
        ("G2424", "Jesús"),
        ("H1732", "David"),
        ("H4872", "Moisés"),
        ("H4428", "rey"),
        ("H0120", "hombre"),
        ("G0444", "hombre"),
        ("H3478", "Israel"),
    ];
    const PAT_ANCHORS: &[(&str, &str)] = &[
        ("H0776", "tierra"),
        ("G1093", "tierra"),
        ("H8064", "cielo"),
        ("H5971", "pueblo"),
        ("G2992", "pueblo"),
        ("H8451", "ley"),
        ("H1004", "casa"),
        ("H1121", "hijo"),
        ("G5207", "hijo"),
        ("H3820", "corazón"),
        ("H1697", "palabra"),
        ("G3056", "palabra"),
        ("G2889", "mundo"),
        ("H4325", "agua"),
    ];

    let ann_idx = editorial_core::annotation_index::load_annotation_index_from(workspace_root)?;
    let specs = editorial_core::polyglot::canonical_66_books_specs();
    let es_dir = workspace_root.join("obras/biblia/corpus/es");

    let bounded_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .map_err(|e| format!("P8 Rayon bounded pool error: {}", e))?;

    type P8BookTally = (usize, usize, usize, usize, usize);
    let per_book: Result<Vec<P8BookTally>, String> = bounded_pool.install(|| {
        specs
            .par_iter()
            .map(|spec| {
                let file_name = format!("{:02}_{}.usfm", spec.book_number, spec.usfm_code);
                let usfm_path = es_dir.join(&file_name);
                let raw = std::fs::read_to_string(&usfm_path)
                    .map_err(|e| format!("P8 Rayon failed reading {}: {}", usfm_path.display(), e))?;
                let spans = editorial_core::usfm::parse_usfm_document(&raw)?;

                let mut transitive_clauses = 0usize;
                let mut anchored_verified = 0usize;
                let mut concord_checked = 0usize;
                let mut src_neg_checked = 0usize;
                let mut src_neg_matched = 0usize;

                for sp in &spans {
                    let vid = format!("{}.{}.{}", spec.usfm_code, sp.chapter, sp.verse_start);
                    if let Some(words) = ann_idx.words_for_verse(&vid) {
                        let mut has_a0 = false;
                        let mut has_a1 = false;
                        let mut has_src_neg = false;
                        let mut has_elohim_a0 = false;
                        let mut has_erets_a1 = false;
                        let mut has_bara = false;
                        let mut a0_strongs: Vec<String> = Vec::new();
                        let mut a1_strongs: Vec<String> = Vec::new();
                        let mut non_a0_strongs: Vec<String> = Vec::new();
                        let mut non_a1_strongs: Vec<String> = Vec::new();

                        for w in words {
                            let b_st = editorial_core::annotation_index::base_strong(&w[1]);
                            let role = w[6].as_str();
                            let is_a0_tok = role.contains("ROLE:s") || role.contains("A0");
                            let is_a1_tok =
                                role.contains("ROLE:o") || role.contains("A1") || w[2].contains("To");
                            if is_a0_tok {
                                has_a0 = true;
                                if matches!(b_st.as_str(), "H0430" | "G2316") {
                                    has_elohim_a0 = true;
                                }
                                a0_strongs.push(b_st.clone());
                            } else if !b_st.is_empty() {
                                non_a0_strongs.push(b_st.clone());
                            }
                            if is_a1_tok {
                                has_a1 = true;
                                if matches!(b_st.as_str(), "H0776" | "G2889") {
                                    has_erets_a1 = true;
                                }
                                a1_strongs.push(b_st.clone());
                            } else if !b_st.is_empty() {
                                non_a1_strongs.push(b_st.clone());
                            }
                            if matches!(b_st.as_str(), "H1254" | "H6213" | "G4160") {
                                has_bara = true;
                            }
                            if matches!(
                                b_st.as_str(),
                                "H3808" | "H0408" | "G3756" | "G3361" | "G3762"
                            ) {
                                has_src_neg = true;
                            }
                        }

                        if has_a0 && has_a1 {
                            transitive_clauses += 1;
                        }
                        let low = sp.text.to_lowercase();
                        if has_elohim_a0
                            && has_erets_a1
                            && has_bara
                            && low.contains("dios")
                            && low.contains("tierra")
                        {
                            verify_bipartite_agent_patient_stack_p8("Dios", "tierra", &sp.text)?;
                            anchored_verified += 1;
                        } else if has_a0 && has_a1 {
                            'pair_search: for clause in sp
                                .text
                                .split(['.', ';', ':', ',', '(', ')', '«', '»', '"', '?', '!'])
                                .map(str::trim)
                                .filter(|c| c.split_whitespace().count() >= 4)
                            {
                                let clause_low = clause.to_lowercase();
                                for (ag_st, ag_lex) in AG_ANCHORS {
                                    if !a0_strongs.iter().any(|s| s == ag_st)
                                        || non_a0_strongs.iter().any(|s| s == ag_st)
                                    {
                                        continue;
                                    }
                                    let ag_low = ag_lex.to_lowercase();
                                    for (pat_st, pat_lex) in PAT_ANCHORS {
                                        if !a1_strongs.iter().any(|s| s == pat_st)
                                            || non_a1_strongs.iter().any(|s| s == pat_st)
                                        {
                                            continue;
                                        }
                                        let pat_low = pat_lex.to_lowercase();
                                        if !is_single_active_clause_for_p8(
                                            &clause_low,
                                            &ag_low,
                                            &pat_low,
                                        ) {
                                            continue;
                                        }
                                        verify_bipartite_agent_patient_stack_p8(
                                            ag_lex, pat_lex, clause,
                                        )?;
                                        anchored_verified += 1;
                                        break 'pair_search;
                                    }
                                }
                            }
                        }

                        let tokens: Vec<&str> = low
                            .split(|c: char| !c.is_alphabetic())
                            .filter(|s| !s.is_empty())
                            .collect();
                        let neg_concord_words = tokens
                            .iter()
                            .filter(|t| {
                                matches!(
                                    **t,
                                    "no" | "nunca" | "jamás" | "jamas" | "nadie" | "nada" | "ningún" | "ninguno" | "ninguna" | "ni" | "tampoco"
                                )
                            })
                            .count();
                        if neg_concord_words >= 2 {
                            let pol = compute_propositional_polarity_jespersen("es", &sp.text);
                            if pol != -1 {
                                return Err(format!(
                                    "P8 Jespersen concord failure in {}: expected Pol(-1) under multiple negative words, got Pol(+1) in '{}'",
                                    vid, sp.text
                                ));
                            }
                            concord_checked += 1;
                        }
                        let is_question = sp.text.contains('¿') || sp.text.contains('?');
                        let has_lexical_neg = tokens.iter().any(|t| {
                            matches!(*t, "sin" | "jamás" | "jamas")
                                || t.starts_with("prohib")
                                || t.starts_with("falt")
                                || t.starts_with("imposibl")
                        });
                        if has_src_neg && !is_question && !has_lexical_neg {
                            let pol = compute_propositional_polarity_jespersen("es", &sp.text);
                            src_neg_checked += 1;
                            if pol == -1 {
                                src_neg_matched += 1;
                            }
                        }
                    }
                }

                Ok((
                    transitive_clauses,
                    anchored_verified,
                    concord_checked,
                    src_neg_checked,
                    src_neg_matched,
                ))
            })
            .collect()
    });

    let counts = per_book?;
    let total_transitive: usize = counts.iter().map(|c| c.0).sum();
    let total_anchored: usize = counts.iter().map(|c| c.1).sum();
    let total_concord: usize = counts.iter().map(|c| c.2).sum();
    let total_src_neg_checked: usize = counts.iter().map(|c| c.3).sum();
    let total_src_neg_matched: usize = counts.iter().map(|c| c.4).sum();

    if total_transitive < 5_000 {
        return Err(format!(
            "P8 Rayon failure: expected >= 5,000 transitive {{A0, A1}} clauses across 66 books, got {}",
            total_transitive
        ));
    }
    if total_anchored < 50 {
        return Err(format!(
            "P8 Rayon failure: expected >= 50 anchored {{A0, A1}} bipartite solver executions across 66 books, got {}",
            total_anchored
        ));
    }
    let parity_rate = if total_src_neg_checked > 0 {
        total_src_neg_matched as f64 / total_src_neg_checked as f64
    } else {
        0.0
    };
    if total_src_neg_checked == 0 || parity_rate < 0.95 {
        return Err(format!(
            "P8 Jespersen real polarity parity below 0.95: matched {}/{} ({:.4})",
            total_src_neg_matched, total_src_neg_checked, parity_rate
        ));
    }

    Ok(P8BipartiteCorpusReceipt {
        books_scanned: counts.len(),
        transitive_a0_a1_clauses: total_transitive,
        anchored_bipartite_verified: total_anchored,
        polarity_clauses_checked: total_concord + total_src_neg_checked,
    })
}

#[cfg(test)]
#[path = "macula_bipartite_p8_tests.rs"]
mod tests;
