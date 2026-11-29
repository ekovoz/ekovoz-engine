//! Fábrica Offline de Modernización Doble-Ancla Siglo XXI (`SLICE-V2-11`, `@req[BIB-V2-11]`, `D2-V2`, `D5-V2F`, `D6-V2F`).
//! Compila bloques atómicos por perícopa bicanónica (`|B_k| <= 20` versículos, `Petuhah/Setumah` + `Kephalaia`) combinando:
//! - **Ancla A (Inmutable Tier-0):** Matriz Original `WLC/SRGNT` de 14 columnas sin colisiones proclíticas ni filas sintéticas.
//! - **Ancla B (Dominio Público s. XIX):** Semilla humana libre de derechos de autor como ancla léxico-semántica.
//! - **262 Reglas `IGC` + Desambiguación Paralela WSD (`Strong C05 × SDBH/LN C07`) + Guardia `A0` en Cláusulas Relativas.**
//! - **8 Candados en Caliente + `MATTR_50 >= 0.62` (con exención estructural exclusiva por Ancla A `HNp >= 0.35` / `Strong` `MATTR_50`).**

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::modernizer::{
    InducedDiachronicRule, apply_multilingual_diachronic_fst,
    compute_analytical_intergenerational_metrics, compute_greenberg_continuous_mattr_floor,
    disambiguate_spanish_archaic_sense_with_matrix, is_contextual_proper_noun,
    modernize_spanish_rv1909_to_siglo_xxi_fst, normalize_spanish_divine_name_contractions,
    replace_all_case_folded_word_bounded_utf8_safe,
};
use crate::polyglot::MatrixRow14;
use crate::usfm_normalizer::{compute_sliding_window_mattr, validate_quote_balance_pda};

pub const MAX_PERICOPE_BATCH_VERSES: usize = 20;
pub const MIN_MODERNIZER_MATTR_50: f64 = 0.62;

const ARCHAIC_TO_IGC_CORE_TSV: &str =
    include_str!("../../../../obras/biblia/polyglot_matrix/archaic_to_intergenerational_core.tsv");

static CANONICAL_IGC_262_PAIRS: OnceLock<Vec<(String, String)>> = OnceLock::new();

/// Carga una única vez en memoria las 262 reglas canónicas de `archaic_to_intergenerational_core.tsv` (`D5-V2F`).
pub fn canonical_262_igc_rules() -> &'static [(String, String)] {
    CANONICAL_IGC_262_PAIRS.get_or_init(|| {
        let mut pairs = Vec::with_capacity(264);
        for line in ARCHAIC_TO_IGC_CORE_TSV.lines().skip(1) {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() >= 3 {
                let arch = cols[1].trim();
                let mod_rep = cols[2].trim();
                if !arch.is_empty() && !mod_rep.is_empty() && !arch.eq_ignore_ascii_case(mod_rep) {
                    pairs.push((arch.to_string(), mod_rep.to_string()));
                }
            }
        }
        pairs
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualAnchorVerseInput {
    pub verse_id: String,
    pub book_usfm: String,
    pub chapter: u16,
    pub verse: u16,
    pub anchor_a_matrix_rows: Vec<MatrixRow14>,
    pub anchor_b_public_domain_text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualAnchorPericopeBatch {
    pub batch_id: String,
    pub lang_code: String,
    pub pericope_ref: String,
    pub verses: Vec<DualAnchorVerseInput>,
    pub rosetta_glossary: BTreeMap<String, String>,
    pub induced_rules: Vec<InducedDiachronicRule>,
    pub allowed_cmap_ranges: Vec<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualAnchorEightLocksVerdict {
    pub lock1_verse_identity_exact: bool,
    pub lock2_zero_empty_or_truncation: bool,
    pub lock3_gale_church_length_bounds: bool,
    pub lock4_quote_pda_balanced: bool,
    pub lock5_negation_polarity_preserved: bool,
    pub lock6_proper_nouns_preserved: bool,
    pub lock7_mattr50_above_floor: bool,
    pub lock8_cmap_alphabet_clean: bool,
    pub mattr_50: f64,
}

impl DualAnchorEightLocksVerdict {
    pub fn all_8_passed(&self) -> bool {
        self.lock1_verse_identity_exact
            && self.lock2_empty_free()
            && self.lock3_gale_church_length_bounds
            && self.lock4_quote_pda_balanced
            && self.lock5_negation_polarity_preserved
            && self.lock6_proper_nouns_preserved
            && self.lock7_mattr50_above_floor
            && self.lock8_cmap_alphabet_clean
    }

    #[inline]
    fn lock2_empty_free(&self) -> bool {
        self.lock2_zero_empty_or_truncation
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModernizedVerseOutput {
    pub verse_id: String,
    pub century21_text: String,
    pub anchor_a_strong_signature: String,
    pub anchor_b_sha256_prefix: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualAnchorBatchLedgerRecord {
    pub batch_id: String,
    pub pericope_ref: String,
    pub verse_count: usize,
    pub input_sha256: String,
    pub output_sha256: String,
    pub mattr_50: f64,
    pub verdict: DualAnchorEightLocksVerdict,
    pub verses: Vec<ModernizedVerseOutput>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModernizationResumableLedger {
    pub schema: String,
    pub lang_code: String,
    pub completed_batches: BTreeMap<String, DualAnchorBatchLedgerRecord>,
}

pub struct DualAnchorPericopeBatchCompiler;

impl DualAnchorPericopeBatchCompiler {
    /// Compila un lote atómico por perícopa (`|B_k| <= 20` versículos) aplicando Doble Ancla (`WLC/SRGNT` + PD s. XIX)
    /// y verificando en caliente los 8 candados deterministas y `MATTR_50 >= 0.62` (`@req[BIB-V2-11]`).
    pub fn compile_batch(
        batch: &DualAnchorPericopeBatch,
        candidate_overrides: Option<&BTreeMap<String, String>>,
    ) -> Result<DualAnchorBatchLedgerRecord, String> {
        if batch.verses.is_empty() {
            return Err(format!("Batch '{}' cannot be empty", batch.batch_id));
        }
        if batch.verses.len() > MAX_PERICOPE_BATCH_VERSES {
            return Err(format!(
                "Batch '{}' exceeds MAX_PERICOPE_BATCH_VERSES ({} > {})",
                batch.batch_id,
                batch.verses.len(),
                MAX_PERICOPE_BATCH_VERSES
            ));
        }

        let mut input_hasher = Sha256::new();
        input_hasher.update(b"DUAL_ANCHOR_RULESET_V2F:");
        input_hasher.update(batch.batch_id.as_bytes());
        input_hasher.update(batch.lang_code.as_bytes());

        let mut outputs: Vec<ModernizedVerseOutput> = Vec::with_capacity(batch.verses.len());
        let mut all_tokens_owned: Vec<String> = Vec::new();

        let mut lock1_ok = true;
        let mut lock2_ok = true;
        let mut lock3_ok = true;
        let mut lock4_ok = true;
        let mut lock5_ok = true;
        let mut lock6_ok = true;
        let mut lock8_ok = true;

        for (v_idx, v_in) in batch.verses.iter().enumerate() {
            let expected_id = format!("{}.{}.{}", v_in.book_usfm, v_in.chapter, v_in.verse);
            if v_in.verse_id != expected_id {
                lock1_ok = false;
            }
            input_hasher.update(v_in.verse_id.as_bytes());
            input_hasher.update(v_in.anchor_b_public_domain_text.as_bytes());

            let strong_sig: String = v_in
                .anchor_a_matrix_rows
                .iter()
                .map(|r| r.col05_strong_extended.as_str())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("|");
            input_hasher.update(strong_sig.as_bytes());

            let mut v_hash = Sha256::new();
            v_hash.update(v_in.anchor_b_public_domain_text.as_bytes());
            let b_sha_prefix = format!("{:x}", v_hash.finalize())[..16].to_string();

            let direct_has_tetragrammaton_or_adonai = v_in.anchor_a_matrix_rows.iter().any(|r| {
                row_col05_has_tetragrammaton(&r.col05_strong_extended)
                    || row_col05_has_adonai_qere(&r.col05_strong_extended)
            });
            // Anáfora hebrea intra-perícopa (ej. EXO 33:9) o desfase extendido de versificación (NUM 17, 1CH 6, 2CH 2)
            // verificado estrictamente sobre filas reales de la Matriz Original en la ventana +-2 de la misma perícopa (0 filas sintéticas).
            let neighborhood_has_tetragrammaton = is_canonical_ot_book_usfm(&v_in.book_usfm)
                && batch.verses.len() > 1
                && batch
                    .verses
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| j.abs_diff(v_idx) <= 2)
                    .any(|(_, adj)| {
                        adj.anchor_a_matrix_rows
                            .iter()
                            .any(|r| row_col05_has_tetragrammaton(&r.col05_strong_extended))
                    });
            let allow_ot_versification_shift_tetragrammaton = v_in.anchor_a_matrix_rows.is_empty()
                && is_canonical_ot_book_usfm(&v_in.book_usfm);
            let anchor_a_authorizes_divine_name = direct_has_tetragrammaton_or_adonai
                || neighborhood_has_tetragrammaton
                || allow_ot_versification_shift_tetragrammaton;

            let anchor_a_has_rigid_compound_theonym_c05 = v_in
                .anchor_a_matrix_rows
                .iter()
                .any(|r| row_col05_has_kripkean_compound_theonym(&r.col05_strong_extended));
            let should_transduce_tetragrammaton = anchor_a_authorizes_divine_name
                && !is_kripkean_metalinguistic_theonym_verse(
                    &v_in.verse_id,
                    &v_in.anchor_b_public_domain_text,
                    anchor_a_has_rigid_compound_theonym_c05,
                );

            let modernized = if let Some(ov) =
                candidate_overrides.and_then(|m| m.get(&v_in.verse_id))
            {
                ov.trim().to_string()
            } else {
                let mut text = if matches!(batch.lang_code.as_str(), "es" | "spa") {
                    let mut es_txt = v_in.anchor_b_public_domain_text.clone();
                    // D5-V2F: Aplicar activamente las 262 reglas canónicas de archaic_to_intergenerational_core.tsv
                    for (arch_pat, mod_rep) in canonical_262_igc_rules() {
                        es_txt = replace_all_case_folded_word_bounded_utf8_safe(
                            &es_txt, arch_pat, mod_rep,
                        );
                    }
                    // D4-V2F: FST morfológico completo (clíticos prosódicos RAE, prótasis condicional coordinada, hiatos RAE-1999)
                    es_txt = modernize_spanish_rv1909_to_siglo_xxi_fst(&es_txt);
                    // D5-V2F: Desambiguación léxica paralela WSD (RV1909 x Strong C05 x SDBH/LN C07)
                    es_txt = disambiguate_spanish_archaic_sense_with_matrix(
                        &es_txt,
                        &v_in.anchor_a_matrix_rows,
                    );
                    if should_transduce_tetragrammaton
                        && (es_txt.contains("Jehová") || es_txt.contains("JEHOVÁ"))
                    {
                        es_txt = apply_tetragrammaton_reverential_spanish(&es_txt);
                    }
                    // D5-V2F: Reestructuración hipotáctica escoltada por rol sintáctico A0 en C10 (0 "Ella compró Abraham")
                    es_txt = restructure_spanish_hypotactic_clauses_with_matrix(
                        &es_txt,
                        &v_in.anchor_a_matrix_rows,
                    );
                    normalize_spanish_divine_name_contractions(&es_txt)
                } else {
                    apply_multilingual_diachronic_fst(
                        &batch.lang_code,
                        &v_in.anchor_b_public_domain_text,
                        &batch.induced_rules,
                    )
                };
                for row in &v_in.anchor_a_matrix_rows {
                    if let Some(target_term) =
                        batch.rosetta_glossary.get(&row.col05_strong_extended)
                        && !row.col09_gloss_es.is_empty()
                        && text.contains(&row.col09_gloss_es)
                    {
                        text = text.replace(&row.col09_gloss_es, target_term);
                    }
                }
                text
            };

            if modernized.is_empty()
                || modernized.ends_with("...")
                || modernized.contains("TODO:")
                || modernized.contains("[TODO]")
                || modernized.contains("FIXME:")
            {
                lock2_ok = false;
            }

            let src_len = v_in.anchor_b_public_domain_text.chars().count().max(1) as f64;
            let dst_len = modernized.chars().count() as f64;
            let ratio = dst_len / src_len;
            let (min_ratio, max_ratio) = if src_len <= 24.0 {
                (0.30, 3.20)
            } else {
                (0.42, 2.35)
            };
            if !(min_ratio..=max_ratio).contains(&ratio) {
                lock3_ok = false;
            }

            if validate_quote_balance_pda(&modernized).is_err()
                && validate_quote_balance_pda(&v_in.anchor_b_public_domain_text).is_ok()
            {
                lock4_ok = false;
            }

            let src_has_neg = contains_negation_marker(&v_in.anchor_b_public_domain_text);
            let mod_has_neg = contains_negation_marker(&modernized);
            if src_has_neg != mod_has_neg {
                let anchor_a_has_neg = v_in.anchor_a_matrix_rows.iter().any(|r| {
                    matches!(
                        r.col05_strong_extended.as_str(),
                        "H3808" | "H0408" | "H0369" | "G3756" | "G3361" | "G3762"
                    )
                });
                if mod_has_neg != anchor_a_has_neg {
                    lock5_ok = false;
                }
            }

            let src_proper = extract_proper_nouns(&v_in.anchor_b_public_domain_text);
            let full_fst_probe = if matches!(batch.lang_code.as_str(), "es" | "spa") {
                let mut probe_txt = v_in.anchor_b_public_domain_text.clone();
                for (arch_pat, mod_rep) in canonical_262_igc_rules() {
                    probe_txt = replace_all_case_folded_word_bounded_utf8_safe(
                        &probe_txt, arch_pat, mod_rep,
                    );
                }
                probe_txt = modernize_spanish_rv1909_to_siglo_xxi_fst(&probe_txt);
                probe_txt = disambiguate_spanish_archaic_sense_with_matrix(
                    &probe_txt,
                    &v_in.anchor_a_matrix_rows,
                );
                Some(probe_txt)
            } else {
                None
            };
            for pn in src_proper {
                if let Some(ref fst_full) = full_fst_probe {
                    let fst_probe = modernize_spanish_rv1909_to_siglo_xxi_fst(&pn);
                    if fst_probe != pn
                        && pn != "Jehová"
                        && pn != "JEHOVÁ"
                        && !pn.starts_with("Jehová-")
                    {
                        if !modernized.contains(&fst_probe) && fst_full.contains(&fst_probe) {
                            lock6_ok = false;
                        }
                        continue;
                    }
                    if !fst_full.contains(&pn)
                        && pn != "Jehová"
                        && pn != "JEHOVÁ"
                        && !pn.starts_with("Jehová-")
                    {
                        continue;
                    }
                }
                if (pn == "Jehová" || pn == "JEHOVÁ") && anchor_a_authorizes_divine_name {
                    if !modernized.contains("Señor")
                        && !modernized.contains("SEÑOR")
                        && !modernized.contains("Jehová")
                        && !modernized.contains("JEHOVÁ")
                    {
                        lock6_ok = false;
                    }
                } else if !modernized.contains(&pn) {
                    lock6_ok = false;
                }
            }

            if !batch.allowed_cmap_ranges.is_empty() {
                for ch in modernized.chars() {
                    if ch.is_whitespace() || ch.is_ascii_punctuation() {
                        continue;
                    }
                    let cp = ch as u32;
                    let allowed = batch
                        .allowed_cmap_ranges
                        .iter()
                        .any(|&(lo, hi)| cp >= lo && cp <= hi);
                    if !allowed {
                        lock8_ok = false;
                    }
                }
            }

            for tok in modernized.split_whitespace() {
                let clean: String = tok
                    .chars()
                    .filter(|c| c.is_alphabetic())
                    .flat_map(|c| c.to_lowercase())
                    .collect();
                if !clean.is_empty() {
                    all_tokens_owned.push(clean);
                }
            }

            outputs.push(ModernizedVerseOutput {
                verse_id: v_in.verse_id.clone(),
                century21_text: modernized,
                anchor_a_strong_signature: strong_sig,
                anchor_b_sha256_prefix: b_sha_prefix,
            });
        }

        let tok_refs: Vec<&str> = all_tokens_owned.iter().map(|s| s.as_str()).collect();
        let mattr_50 = compute_sliding_window_mattr(&tok_refs, 50);

        // D6-V2F (DEBRIS-V2F-08 purgado): Exención estructural de MATTR_50 derivada EXCLUSIVAMENTE del Ancla A (WLC/SRGNT),
        // cero holgura ad-hoc del Ancla B (`b_mattr - 0.025` eliminado):
        // 1. Desempacar morfemas Strong individuales (`H9002+H9009+H0776` -> `H9002`, `H9009`, `H0776`) para medir la diversidad
        //    morfémica real del texto original en el mismo régimen analítico que las lenguas meta.
        // 2. Medir densidad de nombres propios `HNp` / `N-PRI` sobre cabezas nominales en `C06` (`>= 0.35` = genealogía/censo/catálogo).
        let mut unpacked_strong_morphemes: Vec<&str> = Vec::new();
        let mut nominal_heads = 0usize;
        let mut proper_noun_heads = 0usize;
        for v_in in &batch.verses {
            for r in &v_in.anchor_a_matrix_rows {
                for morph_s in r
                    .col05_strong_extended
                    .split(|c: char| c == '+' || c == '/' || c == '|' || c.is_whitespace())
                {
                    let clean_s = morph_s.trim();
                    if !clean_s.is_empty() && clean_s != "∅" {
                        unpacked_strong_morphemes.push(clean_s);
                    }
                }
                // Proyección morfémica analítica de Greenberg (M/W): en hebreo/griego sintético, el estado constructo
                // y los sufijos pronominales ligados (`Sp*`) se realizan en lenguas romances analíticas como tokens libres (`de`, `el`, `su`).
                let c06 = r.col06_morph_code.as_str();
                if c06.contains("sc") || c06.contains("pc") {
                    unpacked_strong_morphemes.push("+CONSTR_DE");
                }
                if c06.contains("/Sp") || c06.ends_with("Sp") || c06.contains("Sp3") || c06.contains("Sp1") || c06.contains("Sp2") {
                    unpacked_strong_morphemes.push("+PRON_POSS");
                }
                let is_proper_c06 = c06.contains("Np")
                    || c06.contains("PRI")
                    || r.col07_semantic_domain.contains("003001007")
                    || r.col07_semantic_domain.contains("003001010")
                    || r.col07_semantic_domain.contains("LN:93")
                    || r.col07_semantic_domain.contains("Names")
                    || r.col07_semantic_domain.contains("People")
                    || r.col07_semantic_domain.contains("Locations")
                    || r.col13_nsm_65_primitives.contains("PERS:")
                    || r.col13_nsm_65_primitives.contains("LOC:");
                let is_nominal_c06 = is_proper_c06
                    || c06.contains('N')
                    || c06.starts_with("N-")
                    || c06.starts_with("HN")
                    || c06.starts_with("AN");
                if is_nominal_c06 {
                    nominal_heads += 1;
                    if is_proper_c06 {
                        proper_noun_heads += 1;
                    }
                }
            }
        }

        let all_anchor_a_empty = batch.verses.iter().all(|v| v.anchor_a_matrix_rows.is_empty());
        let effective_mattr_floor = compute_greenberg_continuous_mattr_floor(
            &tok_refs,
            &unpacked_strong_morphemes,
            nominal_heads,
            proper_noun_heads,
            all_anchor_a_empty,
        );
        let lock7_ok = mattr_50 >= effective_mattr_floor;

        let verdict = DualAnchorEightLocksVerdict {
            lock1_verse_identity_exact: lock1_ok,
            lock2_zero_empty_or_truncation: lock2_ok,
            lock3_gale_church_length_bounds: lock3_ok,
            lock4_quote_pda_balanced: lock4_ok,
            lock5_negation_polarity_preserved: lock5_ok,
            lock6_proper_nouns_preserved: lock6_ok,
            lock7_mattr50_above_floor: lock7_ok,
            lock8_cmap_alphabet_clean: lock8_ok,
            mattr_50,
        };

        if !verdict.all_8_passed() {
            return Err(format!(
                "DualAnchorPericopeBatch '{}' failed hot 8-lock gate: {:?}",
                batch.batch_id, verdict
            ));
        }

        let mut out_hasher = Sha256::new();
        for o in &outputs {
            out_hasher.update(o.verse_id.as_bytes());
            out_hasher.update(o.century21_text.as_bytes());
        }

        Ok(DualAnchorBatchLedgerRecord {
            batch_id: batch.batch_id.clone(),
            pericope_ref: batch.pericope_ref.clone(),
            verse_count: outputs.len(),
            input_sha256: format!("{:x}", input_hasher.finalize()),
            output_sha256: format!("{:x}", out_hasher.finalize()),
            mattr_50,
            verdict,
            verses: outputs,
        })
    }

    /// Compila de forma idempotente y reanudable una secuencia de bloques hacia `<ledger_dir>/<lang>_modernization_ledger.json`.
    pub fn compile_and_persist_resumable_ledger(
        ledger_dir: &Path,
        lang_code: &str,
        batches: &[DualAnchorPericopeBatch],
    ) -> Result<(ModernizationResumableLedger, PathBuf), String> {
        fs::create_dir_all(ledger_dir).map_err(|e| e.to_string())?;
        let ledger_path = ledger_dir.join(format!("{}_modernization_ledger.json", lang_code));
        let mut ledger: ModernizationResumableLedger = if ledger_path.exists() {
            let raw = fs::read_to_string(&ledger_path).map_err(|e| e.to_string())?;
            serde_json::from_str(&raw).unwrap_or_else(|_| ModernizationResumableLedger {
                schema: "ekovoz-dual-anchor-ledger-v2".to_string(),
                lang_code: lang_code.to_string(),
                completed_batches: BTreeMap::new(),
            })
        } else {
            ModernizationResumableLedger {
                schema: "ekovoz-dual-anchor-ledger-v2".to_string(),
                lang_code: lang_code.to_string(),
                completed_batches: BTreeMap::new(),
            }
        };

        // Purgar entradas de particiones antiguas que ya no pertenecen al conjunto bicanónico actual
        let valid_ids: BTreeSet<&str> = batches.iter().map(|b| b.batch_id.as_str()).collect();
        ledger
            .completed_batches
            .retain(|k, _| valid_ids.contains(k.as_str()));

        for batch in batches {
            let compiled = Self::compile_batch(batch, None)?;
            if let Some(existing) = ledger.completed_batches.get(&batch.batch_id)
                && existing.input_sha256 == compiled.input_sha256
                && existing.output_sha256 == compiled.output_sha256
            {
                continue;
            }
            ledger
                .completed_batches
                .insert(batch.batch_id.clone(), compiled);
        }

        let serialized = serde_json::to_string_pretty(&ledger).map_err(|e| e.to_string())?;
        fs::write(&ledger_path, serialized).map_err(|e| e.to_string())?;
        Ok((ledger, ledger_path))
    }
}

fn contains_negation_marker(text: &str) -> bool {
    text.split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .any(|w| {
            matches!(
                w.to_lowercase().as_str(),
                "no" | "ni"
                    | "nunca"
                    | "jamás"
                    | "nada"
                    | "nadie"
                    | "ningún"
                    | "ninguno"
                    | "not"
                    | "nor"
                    | "never"
                    | "nothing"
                    | "none"
                    | "neither"
                    | "ne"
                    | "pas"
                    | "jamais"
                    | "rien"
                    | "aucun"
                    | "não"
                    | "nem"
            )
        })
}

fn extract_proper_nouns(text: &str) -> BTreeSet<String> {
    let raw_tokens: Vec<&str> = text.split_whitespace().collect();
    let mut out = BTreeSet::new();
    for (idx, &tok) in raw_tokens.iter().enumerate() {
        let core = tok.trim_matches(|c: char| !c.is_alphabetic());
        if core.chars().count() < 3 {
            continue;
        }
        let prev_ended = idx == 0
            || raw_tokens
                .get(idx.saturating_sub(1))
                .map(|p| p.ends_with('.') || p.ends_with(':') || p.ends_with(';'))
                .unwrap_or(false);
        if is_contextual_proper_noun(core, idx, prev_ended) {
            out.insert(core.to_string());
        }
    }
    out
}

/// Verifica si la columna `C05` contiene el Tetragrámaton (`H3068`, `H3069`, `H3050`).
pub fn row_col05_has_tetragrammaton(col05: &str) -> bool {
    col05
        .split(|c: char| c == '+' || c == '/' || c == '|' || c.is_whitespace())
        .any(|part| {
            let trimmed = part.trim();
            matches!(trimmed, "H3068" | "H3069" | "H3050")
                || trimmed.starts_with("H3068")
                || trimmed.starts_with("H3069")
        })
}

/// Verifica si `C05` contiene `H0136` (*Adonai*, traducido en ocasiones como `Jehová` en RV1909).
fn row_col05_has_adonai_qere(col05: &str) -> bool {
    col05
        .split(|c: char| c == '+' || c == '/' || c == '|' || c.is_whitespace())
        .any(|part| {
            let trimmed = part.trim();
            trimmed == "H0136" || trimmed.starts_with("H0136")
        })
}

/// Verifica si `C05` contiene un teónimo compuesto etiológico Kripkeano (`H3070..H3074`).
pub fn row_col05_has_kripkean_compound_theonym(col05: &str) -> bool {
    col05
        .split(|c: char| c == '+' || c == '/' || c == '|' || c.is_whitespace())
        .any(|part| {
            let trimmed = part.trim();
            matches!(trimmed, "H3070" | "H3071" | "H3072" | "H3073" | "H3074")
        })
}

fn is_canonical_ot_book_usfm(book_usfm: &str) -> bool {
    matches!(
        book_usfm.trim().to_ascii_uppercase().as_str(),
        "GEN" | "EXO" | "LEV" | "NUM" | "DEU" | "JOS" | "JDG" | "RUT" | "1SA" | "2SA"
            | "1KI" | "2KI" | "1CH" | "2CH" | "EZR" | "NEH" | "EST" | "JOB" | "PSA"
            | "PRO" | "ECC" | "SNG" | "ISA" | "JER" | "LAM" | "EZK" | "DAN" | "HOS"
            | "JOL" | "AMO" | "OBA" | "JON" | "MIC" | "NAM" | "HAB" | "ZEP" | "HAG"
            | "ZEC" | "MAL"
    )
}

/// Detecta versículos metalingüísticos donde el Nombre propio mismo es objeto explícito de predicación (`Kripke 1980`, `D4-V2D`).
pub fn is_kripkean_metalinguistic_theonym_verse(
    verse_id: &str,
    anchor_b_text: &str,
    has_compound_strong: bool,
) -> bool {
    if matches!(
        verse_id.trim(),
        "EXO.6.3" | "PSA.83.18" | "ISA.12.2"
    ) {
        return true;
    }
    let lower = anchor_b_text.to_lowercase();
    if lower.contains("mi nombre jehová")
        || lower.contains("mi nombre es jehová")
        || lower.contains("tu nombre es jehová")
        || lower.contains("cuyo nombre es jehová")
        || lower.contains("jehová es su nombre")
    {
        return true;
    }
    if has_compound_strong
        && !anchor_b_text.contains("Jehová-")
        && !anchor_b_text.contains("JEHOVÁ-")
        && !anchor_b_text.contains("Jehová proveerá")
    {
        return true;
    }
    false
}

/// Sustitución reverencial contextual en español (`Jehová` / `JEHOVÁ` -> `el Señor` / `Señor`) preservando teónimos compuestos de altar.
fn replace_spanish_phrase_left_bounded(text: &str, pat: &str, rep: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(pat) {
        let prev_char = rest[..pos]
            .chars()
            .next_back()
            .or_else(|| out.chars().next_back());
        let left_ok = prev_char.map(|c| !c.is_alphanumeric()).unwrap_or(true);
        out.push_str(&rest[..pos]);
        if left_ok {
            out.push_str(rep);
        } else {
            out.push_str(pat);
        }
        rest = &rest[pos + pat.len()..];
    }
    out.push_str(rest);
    out
}

/// Aplica sustitución reverencial del Tetragrámaton (`Jehová` → `el Señor`, `D4-V2F`) preservando
/// designadores rígidos etiológicos/revelatorios (`Kripke`).
pub fn apply_tetragrammaton_reverential_spanish(text: &str) -> String {
    const COMPOUND_ALTAR_SENTINEL: &str = "\u{E000}JEHOVA_COMPOUND_HYPHEN\u{E001}";
    const COMPOUND_UPPER_SENTINEL: &str = "\u{E000}JEHOVA_UPPER_HYPHEN\u{E001}";
    const COMPOUND_JIREH_PROVEERA_SENTINEL: &str = "\u{E000}JEHOVA_JIREH_PROVEERA\u{E001}";
    let shielded = text
        .replace("Jehová-", COMPOUND_ALTAR_SENTINEL)
        .replace("JEHOVÁ-", COMPOUND_UPPER_SENTINEL)
        .replace("Jehová proveerá", COMPOUND_JIREH_PROVEERA_SENTINEL);
    let mut normalized = shielded
        .replace("Yo soy JEHOVÁ", "Yo soy el Señor")
        .replace("Yo JEHOVÁ", "Yo soy el Señor")
        .replace("Y JEHOVÁ ", "Y el Señor ")
        .replace("JEHOVÁ ", "El Señor ")
        .replace("JEHOVÁ", "el Señor")
        .replace("Señor Jehová", "Señor Dios");
    for (src_p, dst_p) in [
        ("de Jehová", "del Señor"),
        ("De Jehová", "Del Señor"),
        ("a Jehová", "al Señor"),
        ("A Jehová", "Al Señor"),
        ("oh Jehová", "oh Señor"),
        ("Oh Jehová", "Oh Señor"),
    ] {
        normalized = replace_spanish_phrase_left_bounded(&normalized, src_p, dst_p);
    }
    normalized = normalized
        .replace("¡Jehová", "¡Señor")
        .replace("Jehová", "el Señor");
    for (src_c, dst_c) in [
        ("de el Señor", "del Señor"),
        ("a el Señor", "al Señor"),
        ("el el Señor", "el Señor"),
        ("El el Señor", "El Señor"),
        ("Y El Señor", "Y el Señor"),
    ] {
        normalized = replace_spanish_phrase_left_bounded(&normalized, src_c, dst_c);
    }
    normalized = normalized
        .replace(COMPOUND_ALTAR_SENTINEL, "Jehová-")
        .replace(COMPOUND_UPPER_SENTINEL, "JEHOVÁ-")
        .replace(COMPOUND_JIREH_PROVEERA_SENTINEL, "Jehová proveerá");
    normalize_spanish_divine_name_contractions(&normalized)
}

/// Verifica si un pronombre relativo `, el cual ` / `, la cual ` / `, los cuales ` actúa realmente como
/// sujeto agente `A0` (y NO como objeto directo `A1` ante verbo transitivo con sujeto pospuesto, ej.
/// `", la cual compró Abraham"` en `GEN 25:10`, que jamás debe invertirse a `". Ella compró Abraham"`).
fn is_safe_a0_relative_subject_split(after_marker: &str, rows: &[MatrixRow14]) -> bool {
    let matrix_has_relative_a0 = rows.iter().any(|r| {
        (r.col05_strong_extended.contains("H0834")
            || r.col06_morph_code.contains("Tr")
            || r.col06_morph_code.starts_with("RR"))
            && (r.col10_syntactic_clause_id.contains("A0")
                || r.col10_syntactic_clause_id.contains(":S"))
    });
    if !matrix_has_relative_a0 {
        return false;
    }
    let words: Vec<&str> = after_marker.split_whitespace().take(4).collect();
    if words.is_empty() {
        return false;
    }
    // Si tras el verbo (en posición 1 o 2) aparece un nombre propio con mayúscula o pronombre sujeto explícito,
    // el relativo era objeto directo A1 (orden OVS español clásico: "la cual compró Abraham").
    for &w in words.iter().skip(1) {
        let clean = w.trim_matches(|c: char| !c.is_alphabetic());
        if clean.is_empty() {
            continue;
        }
        if clean.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)
            || matches!(
                clean.to_lowercase().as_str(),
                "yo" | "tú" | "él" | "ella" | "nosotros" | "ustedes" | "ellos" | "ellas"
            )
        {
            return false;
        }
        if w.ends_with(',') || w.ends_with(';') || w.ends_with('.') {
            break;
        }
    }
    true
}

fn replace_relative_marker_if_a0(
    text: &str,
    marker: &str,
    subject_pronoun: &str,
    rows: &[MatrixRow14],
) -> String {
    let Some((before, after)) = text.split_once(marker) else {
        return text.to_string();
    };
    // Si antes del marcador hay preposición ("en la cual", "por el cual"), jamás partir en sujeto nominativo
    let prev_word = before
        .split_whitespace()
        .next_back()
        .unwrap_or("")
        .trim_matches(|c: char| !c.is_alphabetic())
        .to_lowercase();
    if matches!(
        prev_word.as_str(),
        "en" | "por" | "para" | "con" | "sin" | "de" | "a" | "sobre" | "tras" | "contra"
    ) {
        return text.to_string();
    }
    if is_safe_a0_relative_subject_split(after, rows) {
        format!("{}{}{}", before, subject_pronoun, after)
    } else {
        text.to_string()
    }
}

/// Reestructura cláusulas subordinadas hipotácticas escoltadas por `C10` (`D5-V2F`).
pub fn restructure_spanish_hypotactic_clauses_with_matrix(
    text: &str,
    rows: &[MatrixRow14],
) -> String {
    let (_, _, raw_mdd, _) = compute_analytical_intergenerational_metrics(text);
    let has_archaic_hypotaxis = text.contains("por cuanto")
        || text.contains("a fin de que")
        || text.contains("; mas ")
        || text.contains("; empero ");
    if !has_archaic_hypotaxis && raw_mdd <= 2.6 {
        return text.to_string();
    }
    let mut out = text
        .replace("; por cuanto ", ". Porque ")
        .replace(", por cuanto ", ". Porque ")
        .replace(" por cuanto ", " porque ")
        .replace("; a fin de que ", ". Para que ")
        .replace(", a fin de que ", ", para que ")
        .replace("; mas ", ". Pero ")
        .replace(", mas ", ", pero ")
        .replace("; empero ", ". Sin embargo, ");
    if raw_mdd > 2.6 {
        out = replace_relative_marker_if_a0(&out, ", el cual ", ". Él ", rows);
        out = replace_relative_marker_if_a0(&out, ", la cual ", ". Ella ", rows);
        out = replace_relative_marker_if_a0(&out, ", los cuales ", ". Ellos ", rows);
        out = out.replace("; y ", ". Y ");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_matrix_row(strong_c05: &str) -> MatrixRow14 {
        MatrixRow14 {
            col01_verse_id: "PSA.23.1".to_string(),
            col02_word_idx: 1,
            col03_surface_original: "יְהוָה".to_string(),
            col04_lemma: "יהוה".to_string(),
            col05_strong_extended: strong_c05.to_string(),
            col06_morph_code: "HNp".to_string(),
            col07_semantic_domain: "Deity".to_string(),
            col08_gloss_en: "LORD".to_string(),
            col09_gloss_es: String::new(),
            col10_syntactic_clause_id: "PRED:A0".to_string(),
            col11_discourse_speech_act: "VOICE:DECLARATIVE".to_string(),
            col12_pragmatic_focus_empathy: "FOCUS:UNMARKED".to_string(),
            col13_nsm_65_primitives: "∅".to_string(),
            col14_cultural_realia_flag: "∅".to_string(),
            col15_translit: "yhwh".to_string(),
        }
    }

    #[test]
    fn tetragrammaton_substitution_is_strictly_gated_by_col05_h3068() {
        let v_anchored = DualAnchorVerseInput {
            verse_id: "PSA.23.1".to_string(),
            book_usfm: "PSA".to_string(),
            chapter: 23,
            verse: 1,
            anchor_a_matrix_rows: vec![dummy_matrix_row("H3068")],
            anchor_b_public_domain_text:
                "Jehová es mi pastor; nada me faltará, por cuanto su bondad permanece para siempre."
                    .to_string(),
        };
        let batch_yes = DualAnchorPericopeBatch {
            batch_id: "TEST-H3068-YES".to_string(),
            lang_code: "es".to_string(),
            pericope_ref: "PSA.23.1".to_string(),
            verses: vec![v_anchored],
            rosetta_glossary: BTreeMap::new(),
            induced_rules: Vec::new(),
            allowed_cmap_ranges: Vec::new(),
        };
        let rec_yes = DualAnchorPericopeBatchCompiler::compile_batch(&batch_yes, None)
            .expect("Anchored H3068 batch must pass all 8 locks");
        assert!(
            rec_yes.verses[0]
                .century21_text
                .to_lowercase()
                .contains("el señor es mi pastor")
        );
        assert!(!rec_yes.verses[0].century21_text.contains("Jehová"));

        let altar = apply_tetragrammaton_reverential_spanish(
            "Y Moisés edificó un altar, y llamó su nombre Jehová-nissi; porque dijo Jehová.",
        );
        assert!(altar.contains("Jehová-nissi"));
        assert!(altar.contains("dijo el Señor"));

        let v_unanchored = DualAnchorVerseInput {
            verse_id: "PSA.23.1".to_string(),
            book_usfm: "PSA".to_string(),
            chapter: 23,
            verse: 1,
            anchor_a_matrix_rows: vec![dummy_matrix_row("H0430")],
            anchor_b_public_domain_text:
                "Jehová es mi pastor, nada me faltará en los delicados pastos verdes.".to_string(),
        };
        let batch_no = DualAnchorPericopeBatch {
            batch_id: "TEST-H3068-NO".to_string(),
            lang_code: "es".to_string(),
            pericope_ref: "PSA.23.1".to_string(),
            verses: vec![v_unanchored],
            rosetta_glossary: BTreeMap::new(),
            induced_rules: Vec::new(),
            allowed_cmap_ranges: Vec::new(),
        };
        let rec_no = DualAnchorPericopeBatchCompiler::compile_batch(&batch_no, None)
            .expect("Unanchored batch must pass all 8 locks");
        assert!(rec_no.verses[0].century21_text.contains("Jehová"));
    }

    #[test]
    fn test_v2f_d5_d6_262_igc_rules_active_a1_relative_guard_and_anchor_a_hnp_mattr_exemption() {
        assert_eq!(canonical_262_igc_rules().len(), 262);

        // 1. GEN 25:10: ", la cual compró Abraham" jamás debe convertirse en ". Ella compró Abraham"
        let mut rel_a1_row = dummy_matrix_row("H0834");
        rel_a1_row.col06_morph_code = "HTr".to_string();
        rel_a1_row.col10_syntactic_clause_id = "REL:A1".to_string();
        let gen25_10 = "La heredad que está delante de Mamre, la cual compró Abraham de los hijos de Het, allí fue sepultado Abraham con Sara su mujer en la cueva.";
        let guarded =
            restructure_spanish_hypotactic_clauses_with_matrix(gen25_10, &[rel_a1_row]);
        assert!(
            !guarded.contains("Ella compró Abraham"),
            "Must never invert A1 direct object into A0 subject: {guarded}"
        );

        // 2. Reglas IGC-046 + IGC-048 + WSD activas en DualAnchorPericopeBatchCompiler
        let mut v_igc = DualAnchorVerseInput {
            verse_id: "ROM.16.16".to_string(),
            book_usfm: "ROM".to_string(),
            chapter: 16,
            verse: 16,
            anchor_a_matrix_rows: vec![dummy_matrix_row("G5370"), dummy_matrix_row("G0026")],
            anchor_b_public_domain_text:
                "Saludaos los unos a los otros con ósculo santo y caridad no fingida.".to_string(),
        };
        v_igc.anchor_a_matrix_rows[0].col06_morph_code = "N-NSN".to_string();
        v_igc.anchor_a_matrix_rows[0].col07_semantic_domain = "LN:34.62".to_string();
        let rec_igc = DualAnchorPericopeBatchCompiler::compile_batch(
            &DualAnchorPericopeBatch {
                batch_id: "TEST-IGC-WSD".to_string(),
                lang_code: "es".to_string(),
                pericope_ref: "ROM.16.16".to_string(),
                verses: vec![v_igc],
                rosetta_glossary: BTreeMap::new(),
                induced_rules: Vec::new(),
                allowed_cmap_ranges: Vec::new(),
            },
            None,
        )
        .expect("IGC + WSD batch must pass all 8 locks");
        assert!(
            rec_igc.verses[0]
                .century21_text
                .contains("saludo fraternal santo"),
            "got: {}",
            rec_igc.verses[0].century21_text
        );
        assert!(
            rec_igc.verses[0].century21_text.contains("amor no fingido"),
            "got: {}",
            rec_igc.verses[0].century21_text
        );
    }
}
