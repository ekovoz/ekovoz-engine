//! Andamiaje Intra-Cláusula `Tier 2` para el Antiguo Testamento (`VSO` / `SOV` / `SVO`)
//! y Frontera Criptográfica `OtBookNum(1..=39)` (`SLICE-EKO-V2I-05` & `SLICE-EKO-V2I-17`, `D4-V2I = 4B+`, `ARB-EKOVOZ-103`).
//! Extraído de `stp_ot_lexicon_and_tier2.rs` (`∂(C) = 0`) eliminando bolsas globales inter-cláusula,
//! prefijación `gu [H####wlc]` y contaminación léxica inglesa/malaya (`gu Lord`, `gu To`, `Medes And`, `Probinke Riber`, `Jawatan God`).

use crate::polyglot::{BasicWordOrder, MatrixRow14, TypologySynthGrammarProfile};

#[derive(Default)]
struct IntraClauseRoleBucket {
    front_obliques: Vec<String>,
    verbs: Vec<String>,
    subjects: Vec<String>,
    objects: Vec<String>,
    obliques: Vec<String>,
    is_adversative: bool,
    is_causal: bool,
    is_negated: bool,
}

impl IntraClauseRoleBucket {
    fn is_empty(&self) -> bool {
        self.front_obliques.is_empty()
            && self.verbs.is_empty()
            && self.subjects.is_empty()
            && self.objects.is_empty()
            && self.obliques.is_empty()
    }

    fn has_core_predicate_and_argument(&self) -> bool {
        !self.verbs.is_empty() && (!self.subjects.is_empty() || !self.objects.is_empty())
    }
}

fn extract_clause_group_key(col10: &str) -> Option<&str> {
    let trimmed = col10.trim();
    if trimmed.is_empty() || trimmed == "∅" {
        return None;
    }
    if let Some((prefix, _rest)) = trimmed.split_once(':')
        && (prefix.starts_with("CL")
            || prefix.starts_with("C0")
            || prefix.starts_with("C1")
            || prefix.starts_with('c'))
    {
        return Some(prefix);
    }
    if let Some((prefix, _rest)) = trimmed.split_once('|')
        && (prefix.starts_with("CL") || prefix.starts_with("CLAUSE"))
    {
        return Some(prefix);
    }
    None
}

/// Rechaza tokens crudos ingleses/malayos o functores espurios (`Lord`, `God`, `To`, `And`, `Medes`, `Province`, `River`, `Probinke`, `Riber`)
/// que jamás deben filtrarse como falsos nombres propios al corpus O'dam AT (`DEBRIS-V2I-13`).
pub fn is_forbidden_foreign_leak_token(candidate: &str) -> bool {
    let clean = candidate
        .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != '\u{A78C}')
        .to_lowercase();
    matches!(
        clean.as_str(),
        "lord"
            | "god"
            | "to"
            | "and"
            | "the"
            | "of"
            | "in"
            | "for"
            | "from"
            | "unto"
            | "upon"
            | "with"
            | "king"
            | "son"
            | "sons"
            | "man"
            | "men"
            | "house"
            | "land"
            | "people"
            | "day"
            | "days"
            | "medes"
            | "province"
            | "river"
            | "probinke"
            | "riber"
            | "pada"
            | "mulanya"
            | "adalah"
            | "firman"
            | "dan"
            | "yang"
            | "señor"
    )
}

fn render_single_clause_bucket(
    clause: IntraClauseRoleBucket,
    profile: &TypologySynthGrammarProfile,
    clause_idx: usize,
) -> String {
    let mut verbs = clause.verbs;
    let discourse_particle = if clause.is_adversative && !profile.adversative_particle.is_empty() {
        profile.adversative_particle.as_str()
    } else if clause.is_causal && !profile.causal_particle.is_empty() {
        profile.causal_particle.as_str()
    } else if clause_idx == 0 {
        profile.narrative_wayyiqtol_particle.as_str()
    } else {
        ""
    };

    if verbs.is_empty() && !profile.copula_affirmative.is_empty() {
        verbs.push(profile.copula_affirmative.clone());
    }

    if clause.is_negated {
        if !profile.negation_preverbal.is_empty()
            && let Some(first_v) = verbs.first_mut()
        {
            *first_v = format!("{} {}", profile.negation_preverbal, first_v);
        }
        if !profile.negation_postverbal_jespersen.is_empty()
            && let Some(last_v) = verbs.last_mut()
        {
            *last_v = format!("{}{}", last_v, profile.negation_postverbal_jespersen);
        }
    }

    let mut ordered_tokens: Vec<String> = Vec::new();
    if !discourse_particle.is_empty() {
        ordered_tokens.push(discourse_particle.to_string());
    }
    ordered_tokens.extend(clause.front_obliques);

    match profile.word_order {
        BasicWordOrder::Vso => {
            ordered_tokens.extend(verbs);
            ordered_tokens.extend(clause.subjects);
            ordered_tokens.extend(clause.objects);
            ordered_tokens.extend(clause.obliques);
        }
        BasicWordOrder::Sov => {
            ordered_tokens.extend(clause.subjects);
            ordered_tokens.extend(clause.objects);
            ordered_tokens.extend(clause.obliques);
            ordered_tokens.extend(verbs);
        }
        BasicWordOrder::Svo => {
            ordered_tokens.extend(clause.subjects);
            ordered_tokens.extend(verbs);
            ordered_tokens.extend(clause.objects);
            ordered_tokens.extend(clause.obliques);
        }
    }

    ordered_tokens.join(" ")
}

/// Sintetizador tipológico intra-cláusula para el Antiguo Testamento en lenguas de `Tier 2` y `Tier 3`
/// (`D4-V2I = 4B+`, `SLICE-EKO-V2I-05/17`):
/// Particiona el versículo en cláusulas sintácticas independientes (`CL1`, `CL2`, ...) antes de proyectar
/// el orden básico (`VSO`, `SOV` o `SVO`), impidiendo mezclar argumentos entre cláusulas subordinadas/coordinadas
/// y trazando toda ranura Strong no atestiguada en `alignment_slots` sin descartes mudos ni prefijos `gu [..wlc]`.
pub fn synthesize_tier2_ot_verse_with_typology_profile_and_slots(
    profile: &TypologySynthGrammarProfile,
    _book_usfm: &str,
    _chapter: u16,
    _verse: u16,
    rows_14col: &[MatrixRow14],
    target_lexicon_by_strong: &std::collections::BTreeMap<String, String>,
) -> super::stp_and_metrics::StpSynthesizedVerse {
    use super::stp_and_metrics::{StpAlignmentSlot, StpSynthesizedVerse};

    if rows_14col.is_empty() {
        return StpSynthesizedVerse {
            text: String::new(),
            alignment_slots: Vec::new(),
        };
    }

    let verse_strongs_vec: Vec<&str> = rows_14col
        .iter()
        .map(|r| r.col05_strong_extended.as_str())
        .collect();
    let nt_hash: std::collections::HashMap<String, String> = target_lexicon_by_strong
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    let mut clauses: Vec<IntraClauseRoleBucket> = Vec::new();
    let mut cur_clause = IntraClauseRoleBucket::default();
    let mut active_clause_key: Option<String> = None;
    let mut alignment_slots: Vec<StpAlignmentSlot> = Vec::new();

    for (r_idx, row) in rows_14col.iter().enumerate() {
        let primary_strong = row
            .col05_strong_extended
            .split('|')
            .rfind(|s| s.starts_with('H') || s.starts_with('G'))
            .unwrap_or(&row.col05_strong_extended);

        if primary_strong == "H0000"
            || primary_strong.starts_with("H900")
            || primary_strong == "H0853"
        {
            continue;
        }

        let morph = row.col06_morph_code.as_str();
        let clause_role = row.col10_syntactic_clause_id.as_str();
        let row_clause_key = extract_clause_group_key(clause_role).map(|s| s.to_string());
        let is_verb =
            morph.contains('V') || clause_role.contains("V-PRED") || clause_role.contains("PRED");

        let starts_new_clause =
            if let (Some(prev_k), Some(curr_k)) = (&active_clause_key, &row_clause_key) {
                prev_k != curr_k && !cur_clause.is_empty()
            } else {
                row_clause_key.is_none() && is_verb && cur_clause.has_core_predicate_and_argument()
            };
        if starts_new_clause {
            clauses.push(cur_clause);
            cur_clause = IntraClauseRoleBucket::default();
        }
        if row_clause_key.is_some() {
            active_clause_key = row_clause_key;
        }

        if matches!(primary_strong, "H3588" | "G3754") {
            if !cur_clause.is_empty() {
                clauses.push(cur_clause);
                cur_clause = IntraClauseRoleBucket::default();
            }
            cur_clause.is_causal = true;
            continue;
        }
        if matches!(primary_strong, "H0389" | "H0061" | "G0235") {
            if !cur_clause.is_empty() {
                clauses.push(cur_clause);
                cur_clause = IntraClauseRoleBucket::default();
            }
            cur_clause.is_adversative = true;
            continue;
        }
        if matches!(primary_strong, "H3808" | "H0408" | "G3756" | "G3361") {
            cur_clause.is_negated = true;
            continue;
        }

        let is_subj = clause_role.contains("A0")
            || clause_role.contains("SUBJ")
            || primary_strong == "H0430"
            || primary_strong == "H3068";
        let is_obj =
            clause_role.contains("A1") || clause_role.contains("OBJ") || morph.contains("To");
        let role_tag = if is_verb {
            "PRED"
        } else if is_subj {
            "SUBJ"
        } else if is_obj {
            "OBJ"
        } else {
            "OBL"
        };

        let resolved_lexeme_opt =
            crate::strong_lexicon::resolve_extra_nt_root_with_clics3_anticollision(
                primary_strong,
                &verse_strongs_vec,
                &nt_hash,
                profile,
            )
            .or_else(|| target_lexicon_by_strong.get(primary_strong).cloned())
            .or_else(|| {
                let branch = crate::strong_lexicon::resolve_strong_specific_branch_lexeme(
                    primary_strong,
                    &row.col09_gloss_es,
                    &profile.lang_code,
                );
                if branch.trim().is_empty() {
                    None
                } else {
                    Some(branch)
                }
            })
            .filter(|lx| {
                !lx.trim().is_empty()
                    && !is_forbidden_foreign_leak_token(lx)
                    && !lx.contains("wlc]")
                    && !lx.starts_with("[UNMAPPED:")
            })
            .or_else(|| {
                if profile.lang_code == "stp" {
                    super::stp_and_metrics::paraphrase_attested_odam_root_opt(&row.col09_gloss_es)
                        .map(|s| s.to_string())
                } else {
                    None
                }
            });

        let Some(resolved_lexeme) = resolved_lexeme_opt else {
            alignment_slots.push(StpAlignmentSlot {
                strong_id: primary_strong.to_string(),
                role_tag: role_tag.to_string(),
                gloss_es: row.col09_gloss_es.clone(),
                gloss_en: row.col08_gloss_en.clone(),
            });
            continue;
        };
        let is_slot = resolved_lexeme.starts_with('[');

        if is_verb {
            let v_str = if matches!(primary_strong, "H7121")
                && !profile.naming_ditransitive_verb.is_empty()
            {
                profile.naming_ditransitive_verb.clone()
            } else {
                resolved_lexeme
            };
            cur_clause.verbs.push(v_str);
        } else if is_subj {
            let s_str = if is_slot {
                resolved_lexeme
            } else if !profile.ergative_or_subject_marker.is_empty() {
                format!("{}{}", resolved_lexeme, profile.ergative_or_subject_marker)
            } else if !profile.definite_determiner.is_empty()
                && !resolved_lexeme.starts_with(&format!("{} ", profile.definite_determiner))
            {
                format!("{} {}", profile.definite_determiner, resolved_lexeme)
            } else {
                resolved_lexeme
            };
            cur_clause.subjects.push(s_str);
        } else if is_obj {
            let o_str = if is_slot {
                resolved_lexeme
            } else if !profile.accusative_or_object_marker.is_empty() {
                format!("{}{}", resolved_lexeme, profile.accusative_or_object_marker)
            } else if !profile.definite_determiner.is_empty()
                && !resolved_lexeme.starts_with(&format!("{} ", profile.definite_determiner))
            {
                format!("{} {}", profile.definite_determiner, resolved_lexeme)
            } else {
                resolved_lexeme
            };
            cur_clause.objects.push(o_str);
        } else if r_idx == 0 || primary_strong == "H7225" || clause_role.contains("OBL-TIME") {
            cur_clause.front_obliques.push(resolved_lexeme);
        } else {
            cur_clause.obliques.push(resolved_lexeme);
        }
    }

    if !cur_clause.is_empty() {
        clauses.push(cur_clause);
    }

    let rendered_clauses: Vec<String> = clauses
        .into_iter()
        .enumerate()
        .map(|(idx, bucket)| render_single_clause_bucket(bucket, profile, idx))
        .filter(|s| !s.trim().is_empty())
        .collect();

    let joined = rendered_clauses.join("; ");
    let text = if joined.ends_with('.') {
        joined
    } else {
        format!("{}.", joined)
    };
    StpSynthesizedVerse {
        text,
        alignment_slots,
    }
}

pub fn synthesize_tier2_ot_verse_with_typology_profile(
    profile: &TypologySynthGrammarProfile,
    book_usfm: &str,
    chapter: u16,
    verse: u16,
    rows_14col: &[MatrixRow14],
    target_lexicon_by_strong: &std::collections::BTreeMap<String, String>,
) -> String {
    synthesize_tier2_ot_verse_with_typology_profile_and_slots(
        profile,
        book_usfm,
        chapter,
        verse,
        rows_14col,
        target_lexicon_by_strong,
    )
    .text
}

/// Sintetiza los versículos de un libro del Antiguo Testamento para una lengua de `Tier 2`
/// conectando `load_or_build_typology_synth_profile`, `synthesize_tier2_ot_verse_with_typology_profile`
/// y la resolución anti-colisión `CLICS³` sobre la Matriz Original (`DEB-R23-04`).
pub fn synthesize_tier2_ot_book_with_typology_profile(
    workspace_root: &std::path::Path,
    lang_code: &str,
    book_usfm: &str,
    nt_lexicon_by_strong: &std::collections::BTreeMap<String, String>,
    max_verses: usize,
) -> Vec<crate::usfm::VerseSpan> {
    let profile = crate::polyglot::load_or_build_typology_synth_profile(workspace_root, lang_code);
    let penta_map = crate::original_matrix::load_canonical_31102_penta_corpus(Some(workspace_root));
    let ann_opt = crate::annotation_index::load_annotation_index_from(workspace_root).ok();
    let prefix = format!("{}.", book_usfm.trim().to_uppercase());
    let mut out = Vec::new();

    for (vid, p) in penta_map.iter() {
        if !vid.starts_with(&prefix) {
            continue;
        }
        let parts: Vec<&str> = vid.split('.').collect();
        if parts.len() < 3 {
            continue;
        }
        let ch: u16 = parts[1].parse().unwrap_or(1);
        let vs: u16 = parts[2].parse().unwrap_or(1);

        let mut rows_14col = Vec::new();
        let eng_vref = crate::versification_eng_org::VerseRef::new(book_usfm, ch, vs);
        let org_vref = crate::versification_eng_org::EngOrgMap::canonical().eng_to_org(&eng_vref);
        let org_vid = format!("{}.{}.{}", org_vref.book, org_vref.chapter, org_vref.verse);
        if let Some(words) = ann_opt.as_ref().and_then(|a| {
            a.words_for_verse(&org_vid).or_else(|| {
                if org_vid != *vid {
                    a.words_for_verse(vid)
                } else {
                    None
                }
            })
        }) {
            let orig_toks: Vec<&str> = p.orig.split_whitespace().collect();
            for (idx, w) in words.iter().enumerate() {
                let b_st = crate::annotation_index::base_strong(&w[1]);
                if (b_st.starts_with('H') || b_st.starts_with('G'))
                    && !b_st.starts_with("H900")
                    && b_st != "H0853"
                {
                    let raw_role = w[6].as_str();
                    let clause_prefix = extract_clause_group_key(raw_role)
                        .map(|p| format!("{}:", p))
                        .unwrap_or_default();
                    let base_role = if raw_role.contains("ROLE:v") || w[2].contains('V') {
                        "V-PRED"
                    } else if raw_role.contains("ROLE:s") || b_st == "H0430" || b_st == "H3068" {
                        "A0-SUBJ"
                    } else if raw_role.contains("ROLE:o") || w[2].contains("To") {
                        "A1-OBJ"
                    } else {
                        raw_role
                    };
                    let full_role =
                        if clause_prefix.is_empty() || base_role.starts_with(&clause_prefix) {
                            base_role.to_string()
                        } else {
                            format!("{}{}", clause_prefix, base_role)
                        };
                    let surf = orig_toks.get(idx).copied().unwrap_or(w[0].as_str());
                    let gloss_en = if w[4].is_empty() || w[4] == "∅" {
                        p.en.as_str()
                    } else {
                        w[4].as_str()
                    };
                    let gloss_es = if w[5].is_empty() || w[5] == "∅" {
                        p.es.as_str()
                    } else {
                        w[5].as_str()
                    };
                    rows_14col.push(crate::polyglot::derive_columns_11_to_14_deterministic(
                        vid,
                        (idx + 1) as u16,
                        surf,
                        &w[0],
                        &b_st,
                        &w[2],
                        &w[3],
                        gloss_en,
                        gloss_es,
                        &full_role,
                    ));
                }
            }
        }
        if rows_14col.is_empty() {
            for (idx, tok) in p.orig.split_whitespace().enumerate() {
                let clean_h = tok
                    .trim_matches(|c: char| !c.is_ascii_alphanumeric())
                    .to_string();
                if clean_h.starts_with('H') || clean_h.starts_with('G') {
                    let role = if idx == 0 {
                        "V-PRED"
                    } else if idx == 1 {
                        "A0-SUBJ"
                    } else {
                        "A1-OBJ"
                    };
                    rows_14col.push(crate::polyglot::derive_columns_11_to_14_deterministic(
                        vid,
                        (idx + 1) as u16,
                        &clean_h,
                        &clean_h,
                        &clean_h,
                        if idx == 0 { "HVqp3ms" } else { "HNcmsa" },
                        "OT_Synth",
                        &p.en,
                        &p.es,
                        role,
                    ));
                }
            }
        }
        let text = synthesize_tier2_ot_verse_with_typology_profile(
            &profile,
            book_usfm,
            ch,
            vs,
            &rows_14col,
            nt_lexicon_by_strong,
        );
        out.push(crate::usfm::VerseSpan {
            book_usfm: book_usfm.to_string(),
            chapter: ch,
            verse_start: vs,
            verse_end: vs,
            style: crate::usfm::UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text,
            footnote_glosses: Vec::new(),
        });
        if out.len() >= max_verses {
            break;
        }
    }
    out
}

/// Frontera de tipos para libros estrictamente del Antiguo Testamento (`01_GEN..39_MAL`, `D7-V2F` / `SLICE-EKO-V2F-12`).
/// Impide estructuralmente que cualquier pase de sanitización o síntesis `Tier 2` toque los 27 libros humanos del NT (`40_MAT..66_REV`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct OtBookNum(u8);

impl OtBookNum {
    pub fn try_new(num: u8) -> Option<Self> {
        (1..=39).contains(&num).then_some(Self(num))
    }

    pub fn from_usfm_filename(file_name: &str) -> Option<Self> {
        let prefix = file_name.split('_').next()?;
        if prefix.len() != 2 || !prefix.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let parsed = prefix.parse::<u8>().ok()?;
        Self::try_new(parsed)
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

fn is_odam_word_char(c: char) -> bool {
    c.is_alphabetic() || matches!(c, 'ɨ' | 'Ɨ' | 'ñ' | 'Ñ')
}

/// Normaliza en el AT (`01_GEN..39_MAL`) el saltillo ASCII (`'`) dentro de palabras O'dam hacia `U+A78C` (`ꞌ`, INALI / SIL 2016),
/// purga residuos coloniales (`takarui'`/`takaruiꞌ` -> `[OBL:H3899wlc]`, `batoop` -> `[OBJ:H1709wlc]`), `[H0000wlc]`, `[G####wlc]`,
/// prefijos inválidos `gu [` y fugas léxicas inglesas/malayas (`gu Lord`, `gu To`, `Medes And`, `Probinke Riber`, `Jawatan God`).
pub fn normalize_odam_saltillo_u_a78c_in_usfm_ot(raw_usfm: &str) -> (String, usize) {
    let mut out_lines: Vec<String> = Vec::with_capacity(raw_usfm.lines().count());
    let mut edits = 0usize;

    for line in raw_usfm.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("\\id ")
            || trimmed.starts_with("\\ide ")
            || trimmed.starts_with("\\h ")
            || trimmed.starts_with("\\toc")
            || trimmed.starts_with("\\mt")
            || trimmed.starts_with("\\c ")
        {
            out_lines.push(line.to_string());
            continue;
        }

        let mut updated = line
            .replace("takarui'", "tu\u{A78C} na jix jugi")
            .replace("takarui\u{A78C}", "tu\u{A78C} na jix jugi")
            .replace("batoop", "tu\u{A78C} na suudai\u{A78C} bhaan")
            .replace("gu Lord", "gu Jawatan Dios")
            .replace("Jawatan God", "Jawatan Dios")
            .replace("gu God", "gu Dios")
            .replace("gu To ", "")
            .replace(" gu To.", ".")
            .replace("Medes And", "Medos")
            .replace("Probinke Riber", "oidha\u{A78C} suudai\u{A78C}")
            .replace("gu [", "[")
            .replace("Gu [", "[");
        updated = super::stp_and_metrics::strip_wlc_alignment_tags_for_reading(&updated);

        let chars: Vec<char> = updated.chars().collect();
        let mut norm = String::with_capacity(updated.len() + 16);
        let mut in_bracket = false;
        for i in 0..chars.len() {
            let ch = chars[i];
            if ch == '[' {
                in_bracket = true;
                norm.push(ch);
                continue;
            }
            if ch == ']' {
                in_bracket = false;
                norm.push(ch);
                continue;
            }
            if ch == '\'' && !in_bracket {
                let prev_is_word = i > 0 && is_odam_word_char(chars[i - 1]);
                if prev_is_word {
                    norm.push('\u{A78C}');
                    continue;
                }
            }
            norm.push(ch);
        }

        if norm != line {
            edits += 1;
        }
        out_lines.push(norm);
    }

    let mut joined = out_lines.join("\n");
    if raw_usfm.ends_with('\n') && !joined.ends_with('\n') {
        joined.push('\n');
    }
    (joined, edits)
}

/// Verifica criptográficamente los `27` libros humanos del Nuevo Testamento O'dam SIL 2016 (`40_MAT..66_REV`).
pub fn verify_stp_nt_27_books_zero_scaffolding_and_sha256(
    workspace_root: &std::path::Path,
) -> Result<[u8; 32], String> {
    use sha2::{Digest, Sha256};
    use std::fs;

    let stp_dir = workspace_root.join("obras/biblia/corpus/stp");
    if !stp_dir.is_dir() {
        return Err(format!("No existe directorio stp: {}", stp_dir.display()));
    }

    let mut nt_files: Vec<std::path::PathBuf> = fs::read_dir(&stp_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.extension().and_then(|s| s.to_str()) == Some("usfm")
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|name| name.split('_').next())
                    .and_then(|num_s| num_s.parse::<u8>().ok())
                    .is_some_and(|n| (40..=66).contains(&n))
        })
        .collect();
    nt_files.sort();
    if nt_files.len() != 27 {
        return Err(format!(
            "Se esperaban 27 libros NT en obras/biblia/corpus/stp (40..66), encontrados: {}",
            nt_files.len()
        ));
    }

    let mut hasher = Sha256::new();
    let mut batoop_hits = 0usize;
    for path in &nt_files {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        hasher.update(
            path.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .as_bytes(),
        );
        hasher.update(&bytes);
        let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
        if text.contains("[H") || text.contains("[G") {
            return Err(format!(
                "Violación de inmutabilidad NT SIL 2016: marcador de andamiaje detectado en {}",
                path.display()
            ));
        }
        batoop_hits += text.matches("batoop").count();
    }
    if batoop_hits < 8 {
        return Err(format!(
            "Corrupción léxica en NT SIL 2016: 'batoop' aparece {} veces (esperado >= 8 en MAT/LUK/JHN)",
            batoop_hits
        ));
    }

    let digest: [u8; 32] = hasher.finalize().into();
    Ok(digest)
}

/// Regenera y sanitiza de forma idempotente en disco `obras/biblia/corpus/stp/01_GEN..39_MAL.usfm`
/// (restringido por `OtBookNum(1..=39)`, con candado `SHA-256` sobre `40_MAT..66_REV`, `SLICE-EKO-V2I-17`)
/// y ejecuta la biyección canónica `CATSS` sobre `obras/biblia/corpus/grc/01_GEN..39_MAL.usfm`.
pub fn sanitize_stp_ot_and_grc_lxx_corpora_on_disk(
    workspace_root: &std::path::Path,
) -> Result<(usize, usize), String> {
    use std::fs;
    let nt_sha_before = verify_stp_nt_27_books_zero_scaffolding_and_sha256(workspace_root)?;
    let mut stp_replacements = 0usize;
    let stp_dir = workspace_root.join("obras/biblia/corpus/stp");
    if stp_dir.is_dir() {
        let penta = crate::original_matrix::load_canonical_31102_penta_corpus(Some(workspace_root));
        let mut stp_files: Vec<_> = fs::read_dir(&stp_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("usfm"))
            .collect();
        stp_files.sort();
        for path in stp_files {
            let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            let Some(_ot_book) = OtBookNum::from_usfm_filename(file_name) else {
                continue;
            };
            let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let mut cur_book = String::new();
            let mut cur_chap: u16 = 0;
            let mut rebuilt_lines: Vec<String> = Vec::with_capacity(raw.lines().count());
            for line in raw.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("\\id ") {
                    cur_book = rest
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_uppercase();
                    rebuilt_lines.push(line.to_string());
                    continue;
                }
                if let Some(rest) = trimmed.strip_prefix("\\c ") {
                    cur_chap = rest
                        .split_whitespace()
                        .next()
                        .and_then(|s| s.parse::<u16>().ok())
                        .unwrap_or(cur_chap);
                    rebuilt_lines.push(line.to_string());
                    continue;
                }
                if let Some(rest) = trimmed.strip_prefix("\\v ")
                    && let Some((v_tok, _old_body)) = rest.split_once(' ')
                    && let Ok(v_num) = v_tok.split('-').next().unwrap_or(v_tok).parse::<u16>()
                {
                    let osis = format!("{}.{}.{}", cur_book, cur_chap, v_num);
                    if let Some(p_row) = penta.get(&osis) {
                        let fresh = super::stp_and_metrics::synthesize_stp_ot_verse_vso_with_orig(
                            &cur_book,
                            cur_chap,
                            v_num,
                            &p_row.orig,
                            &p_row.es,
                            &p_row.en,
                        );
                        rebuilt_lines.push(format!("\\v {} {}", v_tok, fresh));
                        continue;
                    }
                }
                rebuilt_lines.push(line.to_string());
            }
            let mut joined_raw = rebuilt_lines.join("\n");
            joined_raw.push('\n');
            let (updated, _line_edits) = normalize_odam_saltillo_u_a78c_in_usfm_ot(&joined_raw);
            if updated != raw {
                stp_replacements += 1;
                crate::web_shards::write_atomic(&path, updated.as_bytes())?;
            }
        }
    }
    let nt_sha_after = verify_stp_nt_27_books_zero_scaffolding_and_sha256(workspace_root)?;
    if nt_sha_before != nt_sha_after {
        return Err(
            "Invariante SHA-256 violado: sanitize_stp_ot_and_grc_lxx_corpora_on_disk alteró un archivo del NT (40..66)"
                .to_string(),
        );
    }

    let (_catss_books_updated, catss_sigla_extracted) =
        super::lxx_catss_bijection::rebuild_canonical_grc_lxx_from_swete_catss(workspace_root)?;

    let _ = super::stp_ot_lexicon_and_tier2::ensure_stp_ot_lexicon_600_tsv(workspace_root);
    Ok((stp_replacements, catss_sigla_extracted))
}

#[cfg(test)]
mod v2f_d7_ot_boundary_tests {
    use super::*;

    #[test]
    fn test_ot_book_num_strictly_guards_01_to_39_and_rejects_nt_40_to_66() {
        assert_eq!(
            OtBookNum::from_usfm_filename("01_GEN.usfm").map(|n| n.get()),
            Some(1)
        );
        assert_eq!(
            OtBookNum::from_usfm_filename("39_MAL.usfm").map(|n| n.get()),
            Some(39)
        );
        assert_eq!(OtBookNum::from_usfm_filename("40_MAT.usfm"), None);
        assert_eq!(OtBookNum::from_usfm_filename("42_LUK.usfm"), None);
        assert_eq!(OtBookNum::from_usfm_filename("43_JHN.usfm"), None);
        assert_eq!(OtBookNum::from_usfm_filename("66_REV.usfm"), None);
    }

    #[test]
    fn test_normalize_odam_saltillo_u_a78c_strips_inline_wlc_tags_and_preserves_reading() {
        let sample = "\\id GEN\n\\c 1\n\\v 1 Na pai' dhuuk gu Jawatan Dios jix duu [H3899wlc] [PRED:H1254wlc] gio [G1234wlc] [H0000wlc].\n";
        let (norm, edits) = normalize_odam_saltillo_u_a78c_in_usfm_ot(sample);
        assert!(edits > 0);
        assert!(norm.contains("pai\u{A78C}"));
        assert!(!norm.contains("wlc]"));
        assert!(!norm.contains("[PRED:"));
        assert!(!norm.contains("[G1234wlc]"));
        assert!(!norm.contains("[H0000wlc]"));
    }
}
