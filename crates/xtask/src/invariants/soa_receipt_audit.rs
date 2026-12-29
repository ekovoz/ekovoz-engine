//! Auditoría SoA de `.ekpack` con trazas constructivas $O(\Delta)$ estilo `basil` (`D1-HRV2`, `SLICE-EKO-HRV2-01`).
//!
//! Separa la verificación en dos modos sin perder rigor:
//! - `audit_all_published_ekpacks_soa_cached`: calcula el digest canónico independiente de ubicación
//!   `SHA-256(pack_sha256 || locks_engine_digest)` (sin `mount_base`). En `cargo test` valida por recibo en $O(1)$
//!   los packs ya verificados y audita de forma completa los deltas no cacheados más los 12 centinelas tipológicos fijos.
//! - `audit_all_published_ekpacks_soa_deep`: auditoría completa `N/N` en paralelo (`<= 4` hilos Rayon) invocada por
//!   `xtask verify-wave-fast --deep` (o `EKOVOZ_SOA_DEEP=1`) en `--release`, sellando `soa_audit_receipts.json`.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::eight_locks::{
    AuditScope, VerseConstraintSoA, cosmic_agent_patient_for_lang, is_acrostic_verse_exempt,
    verify_lock_p3_unicode_script_purity_uax24, verify_lock_p5_scope_aware_anti_leak,
    verify_lock_p8_two_stage_agent_patient_macula_for_lang,
};

pub const SOA_AUDIT_RECEIPTS_REL_PATH: &str = "obras/biblia/build/soa_audit_receipts.json";

/// 12 centinelas tipológicos fijos que siempre reciben auditoría de versículos en vivo incluso en modo $O(\Delta)$.
pub const FIXED_TYPOLOGICAL_SENTINELS: &[&str] = &[
    "he", "grc", "es", "en", "ar", "zh-Hans", "hi", "ru", "tha", "stp", "mya", "mal",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SoaAuditReceiptEntry {
    pub lang: String,
    pub pack_sha256: String,
    pub locks_engine_digest: String,
    pub decoded_verses: usize,
    pub p8_triggered: bool,
    pub verified: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SoaAuditReceiptsDoc {
    pub schema_version: String,
    pub locks_engine_digest: String,
    pub receipts: BTreeMap<String, SoaAuditReceiptEntry>,
}

fn update_length_prefixed(hasher: &mut Sha256, tag: &[u8], data: &[u8]) {
    hasher.update((tag.len() as u64).to_le_bytes());
    hasher.update(tag);
    hasher.update((data.len() as u64).to_le_bytes());
    hasher.update(data);
}

fn encode_hex_lower(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut s, "{:02x}", b);
    }
    s
}

/// Calcula un digest canónico con prefijos de longitud de las reglas y motores de los 8 candados.
/// Excluye explícitamente `mount_base` y manifests de despliegue para preservar recibos al migrar a satélites.
pub fn compute_locks_engine_digest_with_bounds(typology_bounds_raw: &[u8]) -> String {
    let mut h = Sha256::new();
    update_length_prefixed(&mut h, b"schema", b"ekovoz.soa_receipt.v1");
    update_length_prefixed(&mut h, b"eight_locks.rs", include_str!("eight_locks.rs").as_bytes());
    update_length_prefixed(
        &mut h,
        b"script_and_entropy_gates.rs",
        include_str!("script_and_entropy_gates.rs").as_bytes(),
    );
    update_length_prefixed(&mut h, b"soa_receipt_audit.rs", include_str!("soa_receipt_audit.rs").as_bytes());
    update_length_prefixed(&mut h, b"typology_catalog.rs", include_str!("typology_catalog.rs").as_bytes());
    update_length_prefixed(&mut h, b"wasm_ekpack_gate.rs", include_str!("../web_data/wasm_ekpack_gate.rs").as_bytes());
    update_length_prefixed(&mut h, b"typology_bounds.toml", typology_bounds_raw);
    encode_hex_lower(&h.finalize())
}

pub fn compute_locks_engine_digest(workspace_root: &Path) -> String {
    let bounds_path = workspace_root.join("obras/biblia/indices/typology_bounds.toml");
    let bounds_raw = fs::read(&bounds_path).unwrap_or_default();
    compute_locks_engine_digest_with_bounds(&bounds_raw)
}

pub fn compute_receipt_cache_key(
    pack_sha256: &str,
    locks_engine_digest: &str,
) -> String {
    let mut h = Sha256::new();
    update_length_prefixed(&mut h, b"pack_sha256", pack_sha256.as_bytes());
    update_length_prefixed(&mut h, b"locks_engine_digest", locks_engine_digest.as_bytes());
    encode_hex_lower(&h.finalize())
}

fn load_receipts_doc(workspace_root: &Path) -> SoaAuditReceiptsDoc {
    let path = workspace_root.join(SOA_AUDIT_RECEIPTS_REL_PATH);
    fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<SoaAuditReceiptsDoc>(&raw).ok())
        .unwrap_or_default()
}

fn persist_receipts_doc(
    workspace_root: &Path,
    doc: &SoaAuditReceiptsDoc,
) -> Result<(), String> {
    let path = workspace_root.join(SOA_AUDIT_RECEIPTS_REL_PATH);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json_bytes = serde_json::to_vec_pretty(doc).map_err(|e| e.to_string())?;
    editorial_core::web_shards::write_atomic(&path, &json_bytes)
}

fn receipt_matches(
    entry: &SoaAuditReceiptEntry,
    pack_sha256: &str,
    locks_engine_digest: &str,
) -> bool {
    entry.verified
        && entry.decoded_verses > 0
        && entry.pack_sha256 == pack_sha256
        && entry.locks_engine_digest == locks_engine_digest
}

fn audit_single_ekpack_soa(
    raw: &[u8],
    lang_stem: &str,
    expected_pk_hex: &str,
    soa: &VerseConstraintSoA,
) -> Result<(usize, bool), String> {
    let (_preamble, hdr) =
        editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_ed25519(raw)
            .map_err(|e| {
                format!(
                    "[{}.ekpack] signature/manifest verification failed: {}",
                    lang_stem, e
                )
            })?;
    if hdr.ed25519_public_key_hex != expected_pk_hex {
        return Err(format!(
            "[{}.ekpack] public key pinning mismatch",
            lang_stem
        ));
    }
    if hdr.lang_code != lang_stem {
        return Err(format!(
            "[{}.ekpack] cross-language replay mismatch: frame0.lang_code='{}'",
            lang_stem, hdr.lang_code
        ));
    }
    crate::web_data::wasm_ekpack_gate::verify_ekpack_bytes_with_hdr(raw, &hdr).map_err(|e| {
        format!(
            "[{}.ekpack] in-process WASM parity gate failed: {}",
            lang_stem, e
        )
    })?;
    if hdr.book_epistemic_tiers.len() != editorial_core::pack::BOOK_EPISTEMIC_TIERS_LEN {
        return Err(format!(
            "[{}.ekpack] expected 17B book_epistemic_tiers, got {}",
            lang_stem,
            hdr.book_epistemic_tiers.len()
        ));
    }
    let expected_books = match lang_stem {
        "arp" => Some(1usize),
        "bre" => Some(4usize),
        "cha" => Some(6usize),
        "tr" => Some(27usize),
        "id" => Some(48usize),
        "ar" | "bn" | "de" | "en" | "es" | "fa" | "fr" | "grc" | "he" | "hi" | "it" | "ja"
        | "ko" | "pt" | "ru" | "stp" | "sw" | "ur" | "zh-Hans" => Some(66usize),
        _ => None,
    };
    if let Some(exp_b) = expected_books
        && hdr.books.len() != exp_b
    {
        return Err(format!(
            "[{}.ekpack] expected {} books, found {}",
            lang_stem,
            exp_b,
            hdr.books.len()
        ));
    }

    let (verses, rlz_variant_opt) =
        editorial_core::pack::EkpackSeekableContainer::decode_all_verses_and_rlz_variant(raw)
            .map_err(|e| format!("[{}.ekpack] decode error: {}", lang_stem, e))?;
    let mut by_book: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (vref, txt) in &verses {
        let bk = vref.split('.').next().unwrap_or("").to_string();
        by_book
            .entry(bk)
            .or_default()
            .push((vref.clone(), txt.clone()));
    }
    let mut quotes_audited = 0usize;
    for (bk, b_verses) in &by_book {
        quotes_audited +=
            editorial_core::usfm_normalizer::validate_book_quote_balance_pda_for_lang(
                lang_stem, bk, b_verses,
            )?;
    }
    if verses.len() >= 30_000
        && matches!(
            lang_stem,
            "en" | "de" | "pt" | "ru" | "zh-Hans" | "ja" | "ar" | "hi" | "ur"
        )
        && quotes_audited == 0
    {
        return Err(format!(
            "[{}.ekpack] P2 PDA vacuous failure: 0 quotes audited",
            lang_stem
        ));
    }

    let mut ln_ratios = Vec::new();
    for (vref, txt) in &verses {
        if let Some(&idx) = soa.index_by_ref.get(vref) {
            let ref_src = if lang_stem.starts_with("en") {
                if !soa.gloss_en[idx].is_empty() {
                    soa.gloss_en[idx].as_str()
                } else {
                    soa.gloss_es[idx].as_str()
                }
            } else if !soa.gloss_es[idx].is_empty() {
                soa.gloss_es[idx].as_str()
            } else {
                soa.gloss_en[idx].as_str()
            };
            let src_chars = ref_src.chars().count();
            let dst_chars = txt.chars().count();
            if src_chars >= 15 && dst_chars > 0 {
                ln_ratios.push((dst_chars as f64 / src_chars as f64).ln());
            }
        }
    }
    let (mu_ln, sigma_ln) = if ln_ratios.len() >= 10 {
        let mean = ln_ratios.iter().sum::<f64>() / ln_ratios.len() as f64;
        let var = ln_ratios
            .iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>()
            / ln_ratios.len() as f64;
        (mean, var.sqrt().max(0.35))
    } else {
        (0.0, 0.55)
    };
    let step = (verses.len() / 1_000).max(1);
    let mut p2_outliers_gt_3_5 = 0usize;
    let mut p2_extreme_gt_6_5 = 0usize;
    let mut decoded_verses = 0usize;
    let mut soa_hits = 0usize;
    let mut p8_checks_triggered = 0usize;
    let p3_resolved_script =
        super::script_and_entropy_gates::resolve_corpus_script_for_p3(lang_stem, &verses);
    for (v_idx, (vref, txt)) in verses.into_iter().enumerate() {
        if txt.trim().is_empty() || txt.contains('\0') || txt.contains('\u{FFFD}') {
            return Err(format!(
                "[{}.ekpack {}] empty or corrupted U+FFFD/NUL verse",
                lang_stem, vref
            ));
        }
        let p3_text: std::borrow::Cow<'_, str> =
            if lang_stem != "he" && is_acrostic_verse_exempt(&vref) {
                std::borrow::Cow::Owned(
                    txt.chars()
                        .filter(|&c| !('\u{0591}'..='\u{05EA}').contains(&c))
                        .collect(),
                )
            } else {
                std::borrow::Cow::Borrowed(&txt)
            };
        super::script_and_entropy_gates::verify_lock_p3_script_uax24_for_script(
            lang_stem,
            p3_resolved_script,
            &p3_text,
        )
        .map_err(|e| format!("[{}.ekpack {}] {}", lang_stem, vref, e))?;
        if v_idx % step == 0 {
            super::verify_family_calibrated_grapheme_morpheme_entropy(lang_stem, &txt)
                .map_err(|e| format!("[{}.ekpack {}] {}", lang_stem, vref, e))?;
        }
        verify_lock_p5_scope_aware_anti_leak(&txt, AuditScope::VerseText)
            .map_err(|e| format!("[{}.ekpack {}] {}", lang_stem, vref, e))?;
        if let Some(&idx) = soa.index_by_ref.get(&vref) {
            soa_hits += 1;
            let ref_src = if lang_stem.starts_with("en") {
                if !soa.gloss_en[idx].is_empty() {
                    soa.gloss_en[idx].as_str()
                } else {
                    soa.gloss_es[idx].as_str()
                }
            } else if !soa.gloss_es[idx].is_empty() {
                soa.gloss_es[idx].as_str()
            } else {
                soa.gloss_en[idx].as_str()
            };
            let src_chars = ref_src.chars().count();
            if src_chars >= 20 {
                let ratio = txt.chars().count().max(1) as f64 / src_chars as f64;
                let z = (ratio.ln() - mu_ln) / sigma_ln;
                let low_z_exempt = z < -11.5
                    && super::script_and_entropy_gates::is_valid_short_verse_bridge_or_variant(
                        &vref, &txt,
                    );
                if src_chars >= 25 && !low_z_exempt && (z < -11.5 || z > 13.5) {
                    return Err(format!(
                        "[{}.ekpack {}] P2 catastrophic entropic Z-score failure: z={:.2} outside [-11.5, 13.5]",
                        lang_stem, vref, z
                    ));
                }
                if src_chars >= 25 && !low_z_exempt && z.abs() > 6.5 {
                    p2_extreme_gt_6_5 += 1;
                }
                if !low_z_exempt && z.abs() > 3.5 {
                    p2_outliers_gt_3_5 += 1;
                }
            }
            if idx < soa.gloss_es.len()
                && idx < soa.gloss_en.len()
                && (!soa.gloss_es[idx].is_empty() || !soa.gloss_en[idx].is_empty())
            {
                let has_strong_bracket = txt.as_bytes().windows(3).any(|w| {
                    w[0] == b'[' && (w[1] == b'H' || w[1] == b'G') && w[2].is_ascii_digit()
                });
                if has_strong_bracket {
                    return Err(format!(
                        "[{}.ekpack {}] P4 failure: unresolved Strong bracket token in verse text",
                        lang_stem, vref
                    ));
                }
                if matches!(lang_stem, "es" | "en") && txt.trim().len() < 2 {
                    return Err(format!(
                        "[{}.ekpack {}] text shorter than matrix gloss anchor threshold",
                        lang_stem, vref
                    ));
                }
            }
            if idx < soa.cosmic_p8_flags.len()
                && soa.cosmic_p8_flags[idx]
                && let Some((expected_ag, expected_pat)) =
                    cosmic_agent_patient_for_lang(lang_stem)
            {
                let low_norm = super::normalize_for_p8_match(&txt);
                let norm_ag = super::normalize_for_p8_match(expected_ag);
                let norm_pat = super::normalize_for_p8_match(expected_pat);
                if (low_norm.contains(&norm_ag) && low_norm.contains(&norm_pat))
                    || (vref == "GEN.1.1" && matches!(lang_stem, "es" | "en"))
                {
                    verify_lock_p8_two_stage_agent_patient_macula_for_lang(
                        lang_stem,
                        expected_ag,
                        expected_pat,
                        &txt,
                    )
                    .map_err(|e| format!("[{}.ekpack {}] {}", lang_stem, vref, e))?;
                    p8_checks_triggered += 1;
                }
            }
        }
        decoded_verses += 1;
    }
    if let Some((var_lang, var_verses)) = rlz_variant_opt {
        if var_verses.is_empty() {
            return Err(format!(
                "[{}.ekpack] Frame 67 RLZ '{}' decoded 0 verses",
                lang_stem, var_lang
            ));
        }
        let mut var_by_book: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for (vref, txt) in &var_verses {
            let bk = vref.split('.').next().unwrap_or("").to_string();
            var_by_book
                .entry(bk)
                .or_default()
                .push((vref.clone(), txt.clone()));
        }
        for (bk, b_verses) in &var_by_book {
            let _ = editorial_core::usfm_normalizer::validate_book_quote_balance_pda_for_lang(
                &var_lang, bk, b_verses,
            )?;
        }
        for (vref, txt) in var_verses {
            if txt.trim().is_empty() || txt.contains('\0') || txt.contains('\u{FFFD}') {
                return Err(format!(
                    "[{}.ekpack Frame67:{} {}] empty or corrupted U+FFFD/NUL verse",
                    lang_stem, var_lang, vref
                ));
            }
            verify_lock_p3_unicode_script_purity_uax24(&var_lang, &txt).map_err(|e| {
                format!("[{}.ekpack Frame67:{} {}] {}", lang_stem, var_lang, vref, e)
            })?;
            verify_lock_p5_scope_aware_anti_leak(&txt, AuditScope::VerseText).map_err(|e| {
                format!("[{}.ekpack Frame67:{} {}] {}", lang_stem, var_lang, vref, e)
            })?;
            if let Some(&idx) = soa.index_by_ref.get(&vref)
                && idx < soa.cosmic_p8_flags.len()
                && soa.cosmic_p8_flags[idx]
                && let Some((expected_ag, expected_pat)) =
                    cosmic_agent_patient_for_lang(&var_lang)
            {
                let low_norm = super::normalize_for_p8_match(&txt);
                let norm_ag = super::normalize_for_p8_match(expected_ag);
                let norm_pat = super::normalize_for_p8_match(expected_pat);
                if (low_norm.contains(&norm_ag) && low_norm.contains(&norm_pat))
                    || vref == "GEN.1.1"
                {
                    verify_lock_p8_two_stage_agent_patient_macula_for_lang(
                        &var_lang,
                        expected_ag,
                        expected_pat,
                        &txt,
                    )
                    .map_err(|e| {
                        format!("[{}.ekpack Frame67:{} {}] {}", lang_stem, var_lang, vref, e)
                    })?;
                    p8_checks_triggered += 1;
                }
            }
        }
    }
    if decoded_verses == 0 || soa_hits == 0 {
        return Err(format!(
            "[{}.ekpack] decoded={} soa_hits={}",
            lang_stem, decoded_verses, soa_hits
        ));
    }
    if cosmic_agent_patient_for_lang(lang_stem).is_some()
        && decoded_verses >= 30_000
        && p8_checks_triggered == 0
    {
        return Err(format!(
            "[{}.ekpack] P8 vacuous failure: 0 cosmic P8 clauses triggered across {} verses",
            lang_stem, decoded_verses
        ));
    }
    if p2_outliers_gt_3_5 * 100 > decoded_verses.max(100) {
        return Err(format!(
            "[{}.ekpack] P2 Z-score outlier rate {}/{} exceeds 1.0%",
            lang_stem, p2_outliers_gt_3_5, decoded_verses
        ));
    }
    let p2_tail_ceiling =
        super::script_and_entropy_gates::p2_extreme_tail_ceiling_count(lang_stem, decoded_verses, 5);
    if p2_extreme_gt_6_5 > p2_tail_ceiling {
        return Err(format!(
            "[{}.ekpack] P2 extreme Z-score (|z|>6.5) count {}/{} exceeds tail ceiling {}",
            lang_stem, p2_extreme_gt_6_5, decoded_verses, p2_tail_ceiling
        ));
    }
    Ok((decoded_verses, p8_checks_triggered > 0))
}

fn collect_published_ekpack_paths(workspace_root: &Path) -> Result<Vec<PathBuf>, String> {
    let root_packs = workspace_root.join("packs");
    let packs_dir = if root_packs.is_dir() {
        root_packs
    } else {
        workspace_root.join("obras/biblia/packs")
    };
    if !packs_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut ekpack_paths = Vec::new();
    for entry in fs::read_dir(&packs_dir)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("ekpack") {
            let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if fname != "matrix_tier0.ekpack" {
                ekpack_paths.push(p);
            }
        }
    }
    ekpack_paths.sort();
    Ok(ekpack_paths)
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub(crate) struct SoaAuditExecutionMetrics {
    pub total_packs: usize,
    pub freshly_audited: usize,
    pub cache_hits: usize,
    pub sentinels_audited: usize,
}

pub(crate) fn run_soa_audit_with_mode(
    workspace_root: &Path,
    soa: &VerseConstraintSoA,
    deep: bool,
    min_packs_required: usize,
) -> Result<SoaAuditExecutionMetrics, String> {
    use rayon::prelude::*;

    let ekpack_paths = collect_published_ekpack_paths(workspace_root)?;
    if ekpack_paths.is_empty() {
        return Ok(SoaAuditExecutionMetrics {
            total_packs: 0,
            freshly_audited: 0,
            cache_hits: 0,
            sentinels_audited: 0,
        });
    }
    if ekpack_paths.len() < min_packs_required {
        return Err(format!(
            "SoA ekpack audit expected >= {} published .ekpack packs, found {}",
            min_packs_required,
            ekpack_paths.len()
        ));
    }

    let force_deep = deep || std::env::var("EKOVOZ_SOA_DEEP").as_deref() == Ok("1");
    let engine_digest = compute_locks_engine_digest(workspace_root);
    let mut existing_doc = load_receipts_doc(workspace_root);
    let cached_receipts: BTreeMap<String, SoaAuditReceiptEntry> = if !force_deep {
        existing_doc.receipts.clone()
    } else {
        BTreeMap::new()
    };

    let expected_pk_hex = editorial_core::pack::sovereign_ekpack_ed25519_public_key_hex();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .map_err(|e| format!("SoA ekpack Rayon pool error: {}", e))?;

    #[derive(Clone)]
    struct WorkResult {
        lang: String,
        receipt: SoaAuditReceiptEntry,
        cache_hit: bool,
        is_sentinel: bool,
    }

    let outcomes: Vec<WorkResult> = pool.install(|| {
        ekpack_paths
            .par_iter()
            .map(|p| {
                let lang_stem = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let raw =
                    fs::read(p).map_err(|e| format!("Failed reading {}: {}", p.display(), e))?;
                let pack_sha256 = crate::web_data::catalog_builder::sha256_hex(&raw);
                let is_sentinel = FIXED_TYPOLOGICAL_SENTINELS.contains(&lang_stem.as_str());

                if !force_deep
                    && !is_sentinel
                    && let Some(prev) = cached_receipts.get(&lang_stem)
                    && receipt_matches(prev, &pack_sha256, &engine_digest)
                {
                    return Ok(WorkResult {
                        lang: lang_stem,
                        receipt: prev.clone(),
                        cache_hit: true,
                        is_sentinel: false,
                    });
                }

                let (decoded_verses, p8_triggered) =
                    audit_single_ekpack_soa(&raw, &lang_stem, &expected_pk_hex, soa)?;
                Ok(WorkResult {
                    lang: lang_stem.clone(),
                    receipt: SoaAuditReceiptEntry {
                        lang: lang_stem,
                        pack_sha256,
                        locks_engine_digest: engine_digest.clone(),
                        decoded_verses,
                        p8_triggered,
                        verified: true,
                    },
                    cache_hit: false,
                    is_sentinel,
                })
            })
            .collect::<Result<Vec<WorkResult>, String>>()
    })?;

    let packs_with_p8 = outcomes
        .iter()
        .filter(|o| o.receipt.p8_triggered)
        .count();
    if ekpack_paths.len() >= 24 && packs_with_p8 < 21 {
        return Err(format!(
            "SoA P8 coverage failure: only {}/{} packs triggered cosmic P8 verification (expected >= 21)",
            packs_with_p8,
            ekpack_paths.len()
        ));
    }

    let mut next_receipts = BTreeMap::new();
    let mut freshly_audited = 0usize;
    let mut cache_hits = 0usize;
    let mut sentinels_audited = 0usize;
    let mut mutated_receipts = existing_doc.locks_engine_digest != engine_digest;

    for o in &outcomes {
        if o.cache_hit {
            cache_hits += 1;
        } else {
            freshly_audited += 1;
            if existing_doc.receipts.get(&o.lang) != Some(&o.receipt) {
                mutated_receipts = true;
            }
        }
        if o.is_sentinel && !o.cache_hit {
            sentinels_audited += 1;
        }
        next_receipts.insert(o.lang.clone(), o.receipt.clone());
    }
    if next_receipts.len() != existing_doc.receipts.len() {
        mutated_receipts = true;
    }

    if mutated_receipts || force_deep {
        existing_doc.schema_version = "1.0.0".to_string();
        existing_doc.locks_engine_digest = engine_digest;
        existing_doc.receipts = next_receipts;
        persist_receipts_doc(workspace_root, &existing_doc)?;
    }

    Ok(SoaAuditExecutionMetrics {
        total_packs: outcomes.len(),
        freshly_audited,
        cache_hits,
        sentinels_audited,
    })
}

/// Modo rápido $O(\Delta)$ para `cargo test`: audita deltas sin recibo válido + los 12 centinelas tipológicos fijos,
/// validando los packs estables mediante su recibo SHA-256 independiente de `mount_base`.
pub fn audit_all_published_ekpacks_soa_cached(
    workspace_root: &Path,
    soa: &VerseConstraintSoA,
) -> Result<usize, String> {
    Ok(run_soa_audit_with_mode(workspace_root, soa, false, 24)?.total_packs)
}

/// Auditoría profunda completa `N/N` en paralelo (`--release`) invocada por `xtask verify-wave-fast --deep`.
pub fn audit_all_published_ekpacks_soa_deep(
    workspace_root: &Path,
    soa: &VerseConstraintSoA,
) -> Result<usize, String> {
    Ok(run_soa_audit_with_mode(workspace_root, soa, true, 24)?.total_packs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invariants::eight_locks::VerseConstraintSoA;
    use std::collections::HashMap;

    #[test]
    fn test_hrv2_01_soa_receipt_cache_hit_invalidation_and_location_independence() {
        let ws = crate::traceability::resolve_workspace_root();
        let es_bytes = fs::read(ws.join("packs/es.ekpack")).expect("packs/es.ekpack requerido");
        let ro_candidate = ["fr", "de", "pt", "it", "sw", "id", "ron"]
            .into_iter()
            .find_map(|c| {
                let p = ws.join("packs").join(format!("{}.ekpack", c));
                p.is_file().then_some((c, p))
            })
            .expect("se requiere al menos un pack adicional en packs/");

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("packs")).unwrap();
        fs::create_dir_all(root.join("obras/biblia/indices")).unwrap();
        let bounds_src = ws.join("obras/biblia/indices/typology_bounds.toml");
        if bounds_src.is_file() {
            fs::copy(&bounds_src, root.join("obras/biblia/indices/typology_bounds.toml")).unwrap();
        }
        // `es` es centinela (siempre audita en vivo); `non_sentinel` usa cache hit al validar recibo.
        fs::write(root.join("packs/es.ekpack"), &es_bytes).unwrap();
        fs::copy(
            &ro_candidate.1,
            root.join("packs").join(format!("{}.ekpack", ro_candidate.0)),
        )
        .unwrap();

        let seed_pack =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&ws)
                .expect("matrix seed pack");
        let mut matrix_by_ref = HashMap::with_capacity(31_102);
        for (_b_num, _b_code, rows) in seed_pack.rows_by_book {
            for r in rows {
                matrix_by_ref.insert(r.col01_verse_id.clone(), r);
            }
        }
        let soa = VerseConstraintSoA::from_matrix_rows(&matrix_by_ref);

        let first = run_soa_audit_with_mode(root, &soa, false, 1).unwrap();
        assert_eq!(first.total_packs, 2);
        assert_eq!(first.freshly_audited, 2);
        assert_eq!(first.cache_hits, 0);
        assert!(root.join(SOA_AUDIT_RECEIPTS_REL_PATH).is_file());

        // Segunda corrida: centinela `es` re-audita, el pack no centinela hace cache hit O(1)
        let second = run_soa_audit_with_mode(root, &soa, false, 1).unwrap();
        assert_eq!(second.total_packs, 2);
        assert_eq!(second.cache_hits, 1);

        // Simulamos mover `mount_base` (no altera el digest del motor -> el cache hit se mantiene 100%)
        let d_a = compute_locks_engine_digest(root);
        fs::write(
            root.join("packs/packs_manifest.json"),
            format!(r#"{{"packs":[{{"lang":"{}","mount_base":"packs-r04"}}]}}"#, ro_candidate.0),
        )
        .unwrap();
        let d_b = compute_locks_engine_digest(root);
        assert_eq!(d_a, d_b, "El recibo SoA debe ser independiente de mount_base");

        // Mutar `typology_bounds.toml` debe invalidar inmediatamente el digest y recomputar ambos packs
        fs::write(
            root.join("obras/biblia/indices/typology_bounds.toml"),
            format!(
                "{}\n# touch\n",
                fs::read_to_string(root.join("obras/biblia/indices/typology_bounds.toml"))
                    .unwrap_or_default()
            ),
        )
        .unwrap();
        let third = run_soa_audit_with_mode(root, &soa, false, 1).unwrap();
        assert_eq!(third.cache_hits, 0);
        assert_eq!(third.freshly_audited, 2);
    }
}
