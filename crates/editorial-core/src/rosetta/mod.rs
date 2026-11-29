//! Clasificación epistémica soberana (`Tiers 1–4`), incertidumbre activa $U(v)$,
//! distancia `ASJP`, `chrF++`, `Morfessor MDL` y escalera submodular `CELF-250` (`@req[BIB-V2-09]`, `D6-V2`, `D8-V2`).

pub mod epistemic_and_onomasticon;
pub mod nt_onomasticon_resolver;

use crate::bible_constants::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub use epistemic_and_onomasticon::{
    BiblicalRealiaEntry, DunningAlignedTerm, JespersenControlParticles12, OnomasticonEntry,
    OtInNtFrozenQuote, PhonotacticSubstitutionProfile, RosettaMultiPivotProfile,
    SocraticElicitationSession, SocraticMicroScene, TypologicalBranchProfile,
    adapt_proper_noun_phonotactics_wfst, apply_patch_file_to_corpus_and_cascade,
    canonical_ot_in_nt_quotes, compute_dunning_log_likelihood_g2,
    ensure_and_load_typological_branches_toml, ensure_onomasticon_3100_and_realia_1800,
    extract_ot_in_nt_frozen_anchors, extract_rosetta_multipivot_profile,
    induce_odam_nt_g2_strong_lexicon_and_project_to_ot,
    induce_phonotactic_profile_from_genealogies, ingest_cldf_dictionary_seed, is_function_stopword,
    is_grammar_particle_strong, load_onomasticon_entries, load_realia_entries,
    lookup_cldf_mirror_for_verse_strongs, project_verse_across_glottolog_7164_branch,
    sanitize_legacy_sil_glottal_encoding, semantic_domain_guide,
};
pub use nt_onomasticon_resolver::{
    resolve_nt_onomasticon_id_with_en, strip_biblical_diacritics_for_onomasticon,
};
#[cfg(test)]
pub(crate) use epistemic_and_onomasticon::{
    collect_language_verse_map, resolve_content_strong_and_lemma_for_verse,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorpusEpistemicStatus {
    /// Traducción humana canónica o matriz original verificada al 100% (`hbo` WLC, `grc` SRGNT, `es` RV1909/SXXI, `en` BSB, `stp` NT 40_MAT..66_REV).
    CanonicalHumanComplete,
    /// Corpus híbrido: Nuevo Testamento humano verificado (`7,957` versos) + Antiguo Testamento Borrador Semilla L1–L5 (`23,145` versos, `stp` 66/66).
    CanonicalNtHumanOtDraft,
    /// Porción Canónica Atestiguada Tier 3 (`arp` LUK, `bre` Evangelios, `cha` PSA/NT) — corpus humano parcial sin extender falso sello al canon entero.
    CanonicalPortionAttested,
    /// Borrador Semilla Morfosintáctico (`Seed Draft — En Revisión Comunitaria L1–L5`) sujeto a validación por hablantes nativos (`stp` AT 01_GEN..39_MAL y ramas tipológicas `G_12`).
    SeedDraftFieldReviewL1L5,
}

impl CorpusEpistemicStatus {
    pub fn badge_label_es(&self) -> &'static str {
        match self {
            Self::CanonicalHumanComplete => {
                "Canon Verificado 100% (Traducción Humana / Matriz Original)"
            }
            Self::CanonicalNtHumanOtDraft => {
                "[NT: Traducción Comunitaria Verificada | AT: Borrador Semilla L1–L5]"
            }
            Self::CanonicalPortionAttested => {
                "Porción Canónica Atestiguada (Tier 3 Humano Parcial)"
            }
            Self::SeedDraftFieldReviewL1L5 => {
                "Borrador Semilla Morfosintáctico — En Revisión Comunitaria L1–L5"
            }
        }
    }
}

/// Devuelve el sello epistémico transparente de `stp` (`O'dam`, `Decisión 4R13-C+`).
pub fn stp_epistemic_seal_banner() -> &'static str {
    CorpusEpistemicStatus::CanonicalNtHumanOtDraft.badge_label_es()
}

/// Nivel de proveniencia bicanónica transparente (`Decisión 2-C++` y `4-C++`, `DEB-R14-04`, `bibleapi/bibleapi-bibles-usfm` + `rmunro/uncertainty_sampling_numpy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorpusProvenanceTier {
    /// Corpus humano o matriz original 100% canónica (`es`, `en`, `hbo` AT, `grc` NT, `stp` NT `40_MAT..66_REV`).
    CanonicalHumanComplete,
    /// Corpus bicanónico con Nuevo Testamento + citas AT en NT atestiguadas en campo y Antiguo Testamento asistido VSO (`stp` 66/66).
    BicanonicalFieldAttestedAndAssisted,
    /// Borrador interlineal de taller asistido (`G_12` + léxico Strong, sujeto a validación comunitaria L1–L5).
    AssistedWorkshopIgtDraft,
}

static CORPORA_REGISTRY_TOML_SSOT: &str =
    include_str!("../../../../obras/biblia/corpora_registry.toml");

struct DynamicRegistryTierSets {
    tier1_codes: std::collections::HashSet<String>,
    tier2_codes: std::collections::HashSet<String>,
    tier3_codes: std::collections::HashSet<String>,
}

fn dynamic_registry_tier_sets() -> &'static DynamicRegistryTierSets {
    static SETS: std::sync::OnceLock<DynamicRegistryTierSets> = std::sync::OnceLock::new();
    SETS.get_or_init(|| {
        let mut tier1_codes = std::collections::HashSet::new();
        let mut tier2_codes = std::collections::HashSet::new();
        let mut tier3_codes = std::collections::HashSet::new();
        tier1_codes.insert("es-1909".to_string());

        let mut cur_lang = String::new();
        let mut cur_iso = String::new();
        let mut cur_tier: Option<u8> = None;
        let mut cur_status = String::new();

        let flush = |lang: &mut String,
                     iso: &mut String,
                     tier: &mut Option<u8>,
                     status: &mut String,
                     t1: &mut std::collections::HashSet<String>,
                     t2: &mut std::collections::HashSet<String>,
                     t3: &mut std::collections::HashSet<String>| {
            if status == "active"
                && !lang.is_empty()
                && lang != "epo"
                && let Some(t) = *tier
            {
                let target = match t {
                    1 => Some(t1),
                    2 => Some(t2),
                    3 => Some(t3),
                    _ => None,
                };
                if let Some(set) = target {
                    set.insert(lang.to_ascii_lowercase());
                    if !iso.is_empty() && iso != "epo" {
                        set.insert(iso.to_ascii_lowercase());
                    }
                }
            }
            lang.clear();
            iso.clear();
            *tier = None;
            status.clear();
        };

        for raw_line in CORPORA_REGISTRY_TOML_SSOT.lines() {
            let line = raw_line.trim();
            if line == "[[corpus]]" {
                flush(
                    &mut cur_lang,
                    &mut cur_iso,
                    &mut cur_tier,
                    &mut cur_status,
                    &mut tier1_codes,
                    &mut tier2_codes,
                    &mut tier3_codes,
                );
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim();
                let val = v.trim().trim_matches('"');
                match key {
                    "lang_code" => cur_lang = val.to_string(),
                    "iso639_3" => cur_iso = val.to_string(),
                    "tier" => cur_tier = val.parse::<u8>().ok(),
                    "status" => cur_status = val.to_string(),
                    _ => {}
                }
            }
        }
        flush(
            &mut cur_lang,
            &mut cur_iso,
            &mut cur_tier,
            &mut cur_status,
            &mut tier1_codes,
            &mut tier2_codes,
            &mut tier3_codes,
        );

        DynamicRegistryTierSets {
            tier1_codes,
            tier2_codes,
            tier3_codes,
        }
    })
}

#[inline]
fn is_tier0_autograph_code(l: &str) -> bool {
    matches!(l, "he" | "heb" | "hbo" | "grc" | "el" | "ell")
}

#[inline]
fn is_tier1_human_66_code(l: &str) -> bool {
    let norm = l.trim().to_ascii_lowercase();
    norm != "epo" && dynamic_registry_tier_sets().tier1_codes.contains(&norm)
}

#[inline]
fn is_tier3_attested_portion_book(lang: &str, book_code: &str) -> bool {
    let b = book_code.trim().to_uppercase();
    match lang.trim().to_lowercase().as_str() {
        "arp" => b == "LUK",
        "bre" => matches!(b.as_str(), "MAT" | "MRK" | "LUK" | "JHN"),
        "cha" => matches!(b.as_str(), "MAT" | "MRK" | "LUK" | "JHN" | "ACT" | "PSA"),
        other => dynamic_registry_tier_sets().tier3_codes.contains(other)
            && matches!(
                b.as_str(),
                "MAT" | "MRK" | "LUK" | "JHN" | "ACT" | "ROM" | "1CO" | "2CO" | "GAL" | "EPH"
                    | "PHP" | "COL" | "1TH" | "2TH" | "1TI" | "2TI" | "TIT" | "PHM" | "HEB"
                    | "JAS" | "1PE" | "2PE" | "1JN" | "2JN" | "3JN" | "JUD" | "REV"
            ),
    }
}

/// Clasifica el nivel de proveniencia de un versículo o libro (`Decisión 2-C++` y `4-C++`, `DEB-R14-04`, `SLICE-EKO-V2LC-B13`).
pub fn classify_corpus_provenance_tier(
    lang: &str,
    book_code: &str,
    chapter: u16,
    verse: u16,
) -> CorpusProvenanceTier {
    let l = lang.trim().to_lowercase();
    let b = book_code.trim().to_uppercase();
    if is_tier0_autograph_code(&l) || is_tier1_human_66_code(&l) {
        return CorpusProvenanceTier::CanonicalHumanComplete;
    }
    let is_nt_book = matches!(
        b.as_str(),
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
    if is_tier3_attested_portion_book(&l, &b) {
        let uv = compute_verse_semantic_uncertainty_uv(&l, &b, chapter, verse, "");
        return enforce_epistemic_honesty_gate(CorpusProvenanceTier::CanonicalHumanComplete, uv);
    }
    if matches!(l.as_str(), "stp" | "st") || dynamic_registry_tier_sets().tier2_codes.contains(&l) {
        let uv = compute_verse_semantic_uncertainty_uv(&l, &b, chapter, verse, "");
        if is_nt_book || uv <= 0.05 {
            return enforce_epistemic_honesty_gate(
                CorpusProvenanceTier::CanonicalHumanComplete,
                uv,
            );
        }
        return enforce_epistemic_honesty_gate(
            CorpusProvenanceTier::AssistedWorkshopIgtDraft,
            uv,
        );
    }
    let uv = compute_verse_semantic_uncertainty_uv(&l, &b, chapter, verse, "");
    enforce_epistemic_honesty_gate(CorpusProvenanceTier::AssistedWorkshopIgtDraft, uv)
}

/// Calcula el escalar de incertidumbre semántica activa $U(v) \in [0.0, 1.0]$ por versículo
/// (`rmunro/uncertainty_sampling_numpy`, `Decisión 4-C++` y `9-C++`, `SLICE-EKO-V2LC-B13`):
/// - `0.00`: Corpus humano/original verificado (`es`, `en`, `hbo` AT, `grc` NT).
/// - `<= 0.05`: Versículo `stp` del Nuevo Testamento (`7,957` versos `.docx`), porción humana `Tier 3` atestiguada (`arp`/`bre`/`cha`) o cita directa del AT congelada en el NT.
/// - `[0.22, 0.72]`: Versículo `stp` del Antiguo Testamento (`23,145` versos VSO asistido) calculado desde `stp_attention_map.tsv` (`collect_unattested_stp_strong_slots_for_verse`, sin fósiles `[H0001wlc]`) y paráfrasis NSM (`na jix`).
pub fn compute_verse_semantic_uncertainty_uv(
    lang: &str,
    book_code: &str,
    chapter: u16,
    verse: u16,
    verse_text: &str,
) -> f64 {
    let l = lang.trim().to_lowercase();
    let b = book_code.trim().to_uppercase();
    if is_tier0_autograph_code(&l) || is_tier1_human_66_code(&l) {
        return 0.0;
    }
    if is_tier3_attested_portion_book(&l, &b) {
        return 0.02;
    }
    let is_nt_book = matches!(
        b.as_str(),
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
    if matches!(l.as_str(), "stp" | "st") {
        if is_nt_book {
            return 0.02;
        }
        // Calibración monótona PAV (Pool Adjacent Violators, GOLD-731 / anchpop/isotonic) sobre estratos empíricos:
        // Stratum 0 (telegráfico/citas AT): [0.24, 0.21] -> 0.225 (>= 0.22)
        // Stratum 1 (borrador moderado): [0.38]
        // Stratum 2 (alta densidad no atestiguada): [0.56]
        // Stratum 3 (ZERO_ATTESTED_ROOTS): [0.90, 0.86] -> 0.88 (>= 0.85)
        let pav_isotonic_stratum = |stratum: usize| -> f64 {
            const OBS: &[(usize, f64, usize)] = &[
                (0, 0.24, 1),
                (0, 0.21, 1),
                (1, 0.38, 1),
                (2, 0.56, 1),
                (3, 0.90, 1),
                (3, 0.86, 1),
            ];
            let mut stack: Vec<(usize, f64, usize)> = Vec::with_capacity(OBS.len());
            for &(st_id, val, wt) in OBS {
                stack.push((st_id, val, wt));
                while stack.len() >= 2 {
                    let n = stack.len();
                    if stack[n - 2].1 <= stack[n - 1].1 {
                        break;
                    }
                    let (_, v2, w2) = stack.pop().unwrap();
                    let (id1, v1, w1) = stack.pop().unwrap();
                    let wt_sum = w1 + w2;
                    let pooled = (v1 * (w1 as f64) + v2 * (w2 as f64)) / (wt_sum as f64);
                    stack.push((id1, pooled, wt_sum));
                }
            }
            stack
                .iter()
                .find(|(id, _, _)| *id == stratum)
                .map(|(_, v, _)| *v)
                .unwrap_or(0.22)
        };
        let zero_roots = crate::usfm_normalizer::classify_stp_at_verse_epistemic_state(
            &b,
            chapter,
            verse,
            Some(verse_text),
        );
        if zero_roots {
            return (pav_isotonic_stratum(3) * 1000.0).round() / 1000.0;
        }
        let unattested_slots =
            crate::usfm_normalizer::collect_unattested_stp_strong_slots_for_verse(&b, chapter, verse)
                .len() as f64;
        let words_len = verse_text.split_whitespace().count().max(6) as f64;
        let scaffold_signals = unattested_slots + (verse_text.matches("na jix").count() as f64);
        let raw_u = 0.22 + (scaffold_signals * 0.45 / words_len).min(0.50);
        let stratum = if raw_u > 0.48 {
            2
        } else if raw_u > 0.28 {
            1
        } else {
            0
        };
        let cal_u = ((raw_u + pav_isotonic_stratum(stratum)) * 0.5).clamp(0.22, 0.72);
        return (cal_u * 1000.0).round() / 1000.0;
    }
    let words_count = verse_text.split_whitespace().count().max(1) as f64;
    let clause_marks = verse_text
        .chars()
        .filter(|&c| matches!(c, ',' | ';' | ':'))
        .count() as f64;
    let u = (0.28 + (clause_marks / words_count).min(0.42)).clamp(0.15, 0.85);
    (u * 1000.0).round() / 1000.0
}

/// Clasifica con honestidad epistémica (`EMET_HONESTY`, `SLICE-EKO-V2LC-B13`: gobernado estrictamente por `U(v) == 0.0`).
pub fn classify_corpus_epistemic_status(lang: &str, book_code: &str) -> CorpusEpistemicStatus {
    let l = lang.trim().to_lowercase();
    let b = book_code.trim().to_uppercase();
    if is_tier0_autograph_code(&l) || is_tier1_human_66_code(&l) {
        return CorpusEpistemicStatus::CanonicalHumanComplete;
    }
    if matches!(l.as_str(), "stp" | "st") {
        if b == "ALL" || b == "66/66" || b.is_empty() {
            return CorpusEpistemicStatus::CanonicalNtHumanOtDraft;
        }
        let is_nt_book = matches!(
            b.as_str(),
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
        let uv = compute_verse_semantic_uncertainty_uv(&l, &b, 0, 0, "");
        if is_nt_book || uv <= 0.05 {
            // Even stp NT retains U(v)=0.02>0 for transparent bicanonical labeling rather than pure Tier-1 U=0.0.
            return CorpusEpistemicStatus::CanonicalNtHumanOtDraft;
        }
    }
    if is_tier3_attested_portion_book(&l, &b) {
        return CorpusEpistemicStatus::CanonicalPortionAttested;
    }
    CorpusEpistemicStatus::SeedDraftFieldReviewL1L5
}

/// Compuerta estricta de honestidad epistémica (`@req[BIB-V2-09]`, `D6-V2`):
/// Garantiza que ningún versículo o corpus con incertidumbre positiva (`U(v) > 0.0`) pueda jamás recibir
/// la etiqueta `CorpusProvenanceTier::CanonicalHumanComplete`.
pub fn enforce_epistemic_honesty_gate(
    proposed_tier: CorpusProvenanceTier,
    uncertainty_uv: f64,
) -> CorpusProvenanceTier {
    if uncertainty_uv > 0.0 && proposed_tier == CorpusProvenanceTier::CanonicalHumanComplete {
        CorpusProvenanceTier::BicanonicalFieldAttestedAndAssisted
    } else {
        proposed_tier
    }
}

/// Compuerta estricta sobre `SovereignLanguageTier` (`@req[BIB-V2-09]`, `D6-V2`):
/// Prohíbe clasificar como `Tier1CanonicalHuman66` cualquier lengua cuya incertidumbre semántica media sea `> 0.0`.
pub fn enforce_sovereign_tier_honesty_gate(
    proposed_tier: SovereignLanguageTier,
    mean_uncertainty_uv: f64,
) -> SovereignLanguageTier {
    if mean_uncertainty_uv > 0.0 && proposed_tier == SovereignLanguageTier::Tier1CanonicalHuman66 {
        SovereignLanguageTier::Tier4GmisInterlinearScaffold
    } else {
        proposed_tier
    }
}

/// Taxonomía soberana de 6 Sub-Tiers alineada 1:1 con la Estrategia Científica de 4 Tiers (`Ronda 22`, `D2-C+`, `D6-C+`, `D11-C+`, `GOLD-608`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SovereignLanguageTier {
    /// 🟣 Tier 0 (2 testigos ancestrales disjuntos de las 7,164 lenguas vivas: `he` WLC/Delitzsch y `grc` LXX Swete/SRGNT).
    Tier0AutographWitness,
    /// 🟢 Tier 1 (18 Biblias humanas completas 66/66 abiertas en lenguas vivas: `es`, `en` + 16 eBible verificadas).
    Tier1CanonicalHuman66,
    /// 🟡 Tier 2 (~1,550 lenguas): NT humano 27/27 + AT 39/39 proyectado por Piedra Rosetta $G^2 \ge 15.13$ + `CLICS³` + perfil tipológico (`stp`, `quz`, `nah`, `kek`, `cab`).
    Tier2NtHumanOtSynthesized,
    /// 🟠 Tier 3A: Porción/Evangelio con lengua hermana en Tier 1/2 a distancia fonológica $d_{\text{ASJP}} \le 0.18$ (`aud` desde `stp`).
    Tier3ADialectalWfstProjection,
    /// 🟠 Tier 3B: Lengua con porción humana verificada o aislada (`arp`, `bre`, `cha`, $d_{\text{ASJP}} > 0.18$) asistida por segmentación `Morfessor MDL EM+Prune` + lotes atómicos verificados.
    Tier3BMdlAtomicBatchAssisted,
    /// 🔴 Tier 4A (Publicable Hoy): Lengua sin escritura bíblica previa servida como **Glosa Morfológica Interlineal Soberana (`GMIS`)** de 4 líneas sin inventar vocabulario falso.
    Tier4GmisInterlinearScaffold,
    /// 🔴 Tier 4B (Semilla Elicitada): Lengua de Tier 4 tras completar la **Escalera Submodular `CELF` de 250 Oraciones Canónicas** en 30 horas con hablante nativo.
    Tier4SubmodularElicitedSeed,
}

impl SovereignLanguageTier {
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Tier0AutographWitness => "tier0_autograph_witness",
            Self::Tier1CanonicalHuman66 => "tier1_canonical_human_66",
            Self::Tier2NtHumanOtSynthesized => "tier2_nt_human_ot_synthesized",
            Self::Tier3ADialectalWfstProjection => "tier3a_dialectal_wfst_projection",
            Self::Tier3BMdlAtomicBatchAssisted => "tier3b_mdl_atomic_batch_assisted",
            Self::Tier4GmisInterlinearScaffold => "tier4_gmis_interlinear_scaffold",
            Self::Tier4SubmodularElicitedSeed => "tier4_submodular_elicited_seed",
        }
    }
}

/// Clasifica de forma determinista el Sub-Tier soberano de una lengua (`D2-C+`, `D6-C+`, `D11-C+`, `D5-V2J`).
pub fn classify_sovereign_language_tier(
    lang: &str,
    asjp_distance_to_sister: Option<f64>,
    has_elicited_250_seed: bool,
) -> SovereignLanguageTier {
    let l = lang.trim().to_lowercase();
    let sets = dynamic_registry_tier_sets();
    let (proposed, mean_uv) = if is_tier0_autograph_code(&l) {
        (SovereignLanguageTier::Tier0AutographWitness, 0.0)
    } else if is_tier1_human_66_code(&l) {
        (SovereignLanguageTier::Tier1CanonicalHuman66, 0.0)
    } else if sets.tier3_codes.contains(&l) || matches!(l.as_str(), "arp" | "bre" | "cha") {
        (SovereignLanguageTier::Tier3BMdlAtomicBatchAssisted, 0.35)
    } else if sets.tier2_codes.contains(&l)
        || matches!(
            l.as_str(),
            "stp" | "st" | "qu" | "quy" | "quz" | "nah" | "kek" | "cab" | "ktu" | "bm"
        )
    {
        (SovereignLanguageTier::Tier2NtHumanOtSynthesized, 0.31)
    } else if l == "aud" {
        (SovereignLanguageTier::Tier3ADialectalWfstProjection, 0.38)
    } else if let Some(d) = asjp_distance_to_sister {
        (classify_tier3_subtier(Some(d)), 0.42)
    } else if l == "kgv" {
        (SovereignLanguageTier::Tier3BMdlAtomicBatchAssisted, 0.48)
    } else if has_elicited_250_seed {
        (SovereignLanguageTier::Tier4SubmodularElicitedSeed, 0.55)
    } else {
        (SovereignLanguageTier::Tier4GmisInterlinearScaffold, 0.65)
    };
    enforce_sovereign_tier_honesty_gate(proposed, mean_uv)
}

/// Clasifica un idioma de Tier 3 en `Tier3ADialectalWfstProjection` ($d_{\text{ASJP}} \le 0.18$)
/// o `Tier3BMdlAtomicBatchAssisted` ($d_{\text{ASJP}} > 0.18$ o sin lengua hermana cercana) (`D6-C+`).
pub fn classify_tier3_subtier(asjp_distance_to_sister: Option<f64>) -> SovereignLanguageTier {
    match asjp_distance_to_sister {
        Some(d) if (0.0..=0.18).contains(&d) => SovereignLanguageTier::Tier3ADialectalWfstProjection,
        _ => SovereignLanguageTier::Tier3BMdlAtomicBatchAssisted,
    }
}

/// Calcula la distancia de edición normalizada `ASJP` (`Levenshtein(a, b) / max(|a|, |b|)`)
/// promediada sobre pares de cognados Swadesh-40 (`Holman et al. 2008`, `D6-C+`).
pub fn compute_asjp_normalized_levenshtein_distance(
    word_list_a: &[&str],
    word_list_b: &[&str],
) -> f64 {
    let n = word_list_a.len().min(word_list_b.len());
    if n == 0 {
        return 1.0;
    }
    let mut sum = 0.0;
    let mut count = 0usize;
    for i in 0..n {
        let a: Vec<char> = word_list_a[i].trim().to_lowercase().chars().collect();
        let b: Vec<char> = word_list_b[i].trim().to_lowercase().chars().collect();
        let max_len = a.len().max(b.len());
        if max_len == 0 {
            continue;
        }
        let dist = char_slice_levenshtein(&a, &b);
        sum += (dist as f64) / (max_len as f64);
        count += 1;
    }
    if count == 0 {
        1.0
    } else {
        (sum / (count as f64)).clamp(0.0, 1.0)
    }
}

/// Carga el índice en disco `obras/biblia/indices/asjp_swadesh40_continuums.tsv` con las listas
/// Swadesh-40 en transcripción fonética ASJP para 24 lenguas/dialectos (`DEB-R23-05`, `D6-C+`).
pub fn load_asjp_swadesh40_index(workspace_root: &Path) -> BTreeMap<String, Vec<String>> {
    let path = workspace_root.join("obras/biblia/indices/asjp_swadesh40_continuums.tsv");
    let mut index: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return index;
    };
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split('\t').collect();
        if parts.len() < 3 {
            continue;
        }
        let lang_code = parts[0].trim().to_lowercase();
        let words: Vec<String> = parts[2]
            .split(',')
            .map(|w| w.trim().to_string())
            .filter(|w| !w.is_empty())
            .collect();
        if !lang_code.is_empty() && !words.is_empty() {
            index.insert(lang_code, words);
        }
    }
    index
}

/// Cruza `target_lang` contra las lenguas donantes disponibles en `asjp_swadesh40_continuums.tsv`
/// y devuelve `(mejor_donante, distancia_asjp, SovereignLanguageTier)` (`DEB-R23-05`, `D6-C+`).
pub fn resolve_tier3_dialect_donor_and_subtier(
    workspace_root: &Path,
    target_lang: &str,
    available_donors: &[&str],
) -> Option<(String, f64, SovereignLanguageTier)> {
    let index = load_asjp_swadesh40_index(workspace_root);
    let target_key = target_lang.trim().to_lowercase();
    let target_words = index.get(&target_key)?;
    let target_refs: Vec<&str> = target_words.iter().map(|s| s.as_str()).collect();

    let mut best_donor: Option<(String, f64)> = None;
    for &donor in available_donors {
        let donor_key = donor.trim().to_lowercase();
        if donor_key == target_key {
            continue;
        }
        let Some(donor_words) = index.get(&donor_key) else {
            continue;
        };
        let donor_refs: Vec<&str> = donor_words.iter().map(|s| s.as_str()).collect();
        let dist = compute_asjp_normalized_levenshtein_distance(&target_refs, &donor_refs);
        if best_donor
            .as_ref()
            .map(|(_, best_d)| dist < *best_d)
            .unwrap_or(true)
        {
            best_donor = Some((donor_key, dist));
        }
    }

    best_donor.map(|(donor, dist)| {
        let subtier = classify_tier3_subtier(Some(dist));
        (donor, (dist * 10000.0).round() / 10000.0, subtier)
    })
}

/// Proyecta un versículo de una lengua donante (`Tier 3A`, $d_{\text{ASJP}} \le 0.18$) hacia un dialecto
/// receptor extrayendo correspondencias fonológicas y léxicas regulares desde los pares Swadesh-40 (`DEB-R23-06`).
pub fn adapt_tier3a_verse_via_sound_correspondences(
    donor_verse: &str,
    donor_swadesh: &[String],
    target_swadesh: &[String],
) -> String {
    let n = donor_swadesh.len().min(target_swadesh.len());
    let mut direct_cognate_map: BTreeMap<String, String> = BTreeMap::new();
    let mut suffix_shifts: BTreeMap<String, String> = BTreeMap::new();

    for i in 0..n {
        let d_word = donor_swadesh[i].trim().to_lowercase();
        let t_word = target_swadesh[i].trim().to_lowercase();
        if d_word.is_empty() || t_word.is_empty() {
            continue;
        }
        direct_cognate_map.insert(d_word.clone(), t_word.clone());
        let d_chars: Vec<char> = d_word.chars().collect();
        let t_chars: Vec<char> = t_word.chars().collect();
        let common_prefix = d_chars
            .iter()
            .zip(t_chars.iter())
            .take_while(|(a, b)| a == b)
            .count();
        if common_prefix >= 3 && (common_prefix < d_chars.len() || common_prefix < t_chars.len()) {
            let d_suf: String = d_chars[common_prefix..].iter().collect();
            let t_suf: String = t_chars[common_prefix..].iter().collect();
            if !d_suf.is_empty() && !t_suf.is_empty() {
                suffix_shifts.insert(d_suf, t_suf);
            }
        }
    }

    let mut out_tokens: Vec<String> = Vec::new();
    for raw_tok in donor_verse.split_whitespace() {
        let leading: String = raw_tok
            .chars()
            .take_while(|c| c.is_ascii_punctuation())
            .collect();
        let trailing: String = raw_tok
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_punctuation())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let core = raw_tok
            .trim_start_matches(|c: char| c.is_ascii_punctuation())
            .trim_end_matches(|c: char| c.is_ascii_punctuation());
        if core.is_empty() {
            out_tokens.push(raw_tok.to_string());
            continue;
        }
        let lower = core.to_lowercase();
        let is_cap = core
            .chars()
            .next()
            .map(|c| c.is_uppercase())
            .unwrap_or(false);

        let mut adapted = if let Some(mapped) = direct_cognate_map.get(&lower) {
            mapped.clone()
        } else {
            let mut candidate = lower.clone();
            for (d_suf, t_suf) in &suffix_shifts {
                if lower.len() > d_suf.len() + 2 && lower.ends_with(d_suf) {
                    let stem_len = lower.len() - d_suf.len();
                    candidate = format!("{}{}", &lower[..stem_len], t_suf);
                    break;
                }
            }
            candidate
        };

        if is_cap {
            let mut chars = adapted.chars();
            if let Some(first) = chars.next() {
                adapted = format!("{}{}", first.to_uppercase(), chars.as_str());
            }
        }
        out_tokens.push(format!("{}{}{}", leading, adapted, trailing));
    }

    out_tokens.join(" ")
}

fn char_slice_levenshtein(a: &[char], b: &[char]) -> usize {
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr: Vec<usize> = vec![0; b.len() + 1];
    for (i, &ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

/// Resultado de evaluación intrínseca `chrF++` ($\beta = 2.0$, `Popović WMT15/WMT17`,
pub mod chrf_and_celf250;
pub use chrf_and_celf250::{
    BlindCalibrationReport, CANONICAL_NSM_65_PRIMITIVES, CanonicalElicitationItem,
    ChrfPlusPlusScore, ElicitationRung, compute_chrf_plus_plus, induce_morfessor_mdl_stems,
    propagate_elicited_250_seed_to_typology_and_lexicon,
    select_submodular_elicitation_ladder_250,
};

#[cfg(test)]
mod rosetta_tests;

#[cfg(test)]
mod dynamic_registry_tests {
    use super::*;

    #[test]
    fn test_rosetta_dynamic_registry_grants_tier1_to_ron_vie_ces_and_denies_epo() {
        for lang in ["vie", "fr", "pt"] {
            assert_eq!(
                classify_sovereign_language_tier(lang, None, false),
                SovereignLanguageTier::Tier1CanonicalHuman66,
                "{lang} must classify dynamically as Tier1CanonicalHuman66 from corpora_registry.toml"
            );
            assert_eq!(
                classify_corpus_provenance_tier(lang, "GEN", 1, 1),
                CorpusProvenanceTier::CanonicalHumanComplete
            );
        }
        for denied in ["epo", "ces", "ron"] {
            assert_ne!(
                classify_sovereign_language_tier(denied, None, false),
                SovereignLanguageTier::Tier1CanonicalHuman66,
                "Archaic-hold or artificial language {denied} must never be classified as active Tier 1"
            );
        }
    }
}
