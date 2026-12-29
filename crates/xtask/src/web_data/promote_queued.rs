//! Promotor incremental por oleadas `xtask promote-queued` (`SLICE-EKO-TIER-B01`).
//! Prioriza por impacto poblacional y diversidad filogenética (`uncovered_family_bonus * ln(1+speakers) * uncovered_region_bonus`),
//! ejecuta ingesta completa + candados `P1..P8` en aislamiento y actualiza `corpora_registry.toml` de forma atómica.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::web_data::corpora_registry::{
    CorporaRegistryEntry, load_and_validate_corpora_registry,
    parse_and_validate_corpora_registry_str, sil_language_family,
};
use crate::web_data::ebible_usfm_ingest::{
    EkpackConstructiveTraceEntry, ingest_single_ebible_entry,
};

#[derive(Debug, Clone)]
pub struct PromoteQueuedOptions {
    pub tier: Option<u8>,
    pub batch: usize,
    pub priority_impact: bool,
}

impl Default for PromoteQueuedOptions {
    fn default() -> Self {
        Self {
            tier: None,
            batch: 10,
            priority_impact: true,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PromoteQueuedReport {
    pub attempted: usize,
    pub promoted: Vec<String>,
    pub quarantined: Vec<(String, String)>,
}

fn is_uncovered_family(entry: &CorporaRegistryEntry, covered_families: &HashSet<String>) -> bool {
    let fam = sil_language_family(&entry.iso639_3).unwrap_or("Unclassified");
    fam != "Unclassified" && !covered_families.contains(fam)
}

pub const MAX_WEB_BUDGET_SOFT_BYTES: u64 = 30_932_992; // 29.5 MiB (amortiguador < 30 MiB duro)
pub const ESTIMATED_WEB_OVERHEAD_BYTES_PER_EDITION: u64 = 8_192; // Cápsula + hub + manifest + sitemap

fn dir_size_bytes_recursive(dir: &Path) -> u64 {
    let mut sum = 0u64;
    if let Ok(rd) = fs::read_dir(dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                sum = sum.saturating_add(dir_size_bytes_recursive(&p));
            } else if let Ok(m) = entry.metadata() {
                sum = sum.saturating_add(m.len());
            }
        }
    }
    sum
}

pub fn compute_web_dir_bytes(workspace_root: &Path) -> u64 {
    let web_dir = workspace_root.join("web");
    if !web_dir.is_dir() {
        return 0;
    }
    dir_size_bytes_recursive(&web_dir)
}

pub fn max_admissible_editions_for_web_budget(current_web_bytes: u64) -> usize {
    if current_web_bytes >= MAX_WEB_BUDGET_SOFT_BYTES {
        return 0;
    }
    let free = MAX_WEB_BUDGET_SOFT_BYTES.saturating_sub(current_web_bytes);
    (free / ESTIMATED_WEB_OVERHEAD_BYTES_PER_EDITION) as usize
}

pub fn noahs_ark_score_candidate_with_countries(
    entry: &CorporaRegistryEntry,
    covered_families: &HashSet<String>,
    region_counts: &HashMap<u8, usize>,
    active_t1_isos: &HashSet<String>,
    active_t2_t3_isos: &HashSet<String>,
    priority_impact: bool,
) -> f64 {
    if !priority_impact {
        return 1.0;
    }
    let l1 = editorial_core::polyglot::population_hrv::l1_speakers_for_lang(
        &entry.lang_code,
        &entry.iso639_3,
    );
    let delta_canon = ((entry.expected_books.min(66) as f64) / 66.0).max(0.05);
    let tier_efficiency = match entry.tier {
        1 => 1.5,
        2 => 1.0,
        _ => 0.35, // Penalizar micro-porciones T3 por costo marginal ΔL1/KB en web/
    };
    let family_mult = if is_uncovered_family(entry, covered_families) {
        2.0
    } else {
        1.0
    };
    let region_mult = if region_counts.get(&entry.macro_region_id).copied().unwrap_or(0) <= 1 {
        1.5
    } else {
        1.0
    };
    let country_unlock_mult =
        if editorial_core::polyglot::language_unlocks_uncovered_country(
            &entry.lang_code,
            &entry.iso639_3,
            active_t1_isos,
            active_t2_t3_isos,
        ) {
            1.25
        } else {
            1.0
        };
    let cost_lane = editorial_core::polyglot::population_hrv::cost_for_hrv_lane("queued");
    let kb_cost = (ESTIMATED_WEB_OVERHEAD_BYTES_PER_EDITION as f64) / 1024.0;
    ((l1 as f64).sqrt() * delta_canon * tier_efficiency * family_mult * region_mult * country_unlock_mult)
        / (cost_lane * kb_cost)
}

/// Puntuación voraz del Problema del Arca de Noé (Weitzman / Hartmann-Steel `D5-HRV` + eficiencia ΔL1/KB `D9-DESB`):
/// `(L1^0.5 * delta_canon * family_mult * region_mult * tier_efficiency) / (cost_lane * kb_weight)`.
#[cfg(test)]
pub(crate) fn noahs_ark_score_candidate(
    entry: &CorporaRegistryEntry,
    covered_families: &HashSet<String>,
    region_counts: &HashMap<u8, usize>,
    priority_impact: bool,
) -> f64 {
    let empty = HashSet::new();
    noahs_ark_score_candidate_with_countries(
        entry,
        covered_families,
        region_counts,
        &empty,
        &empty,
        priority_impact,
    )
}

pub fn select_noahs_ark_batch_with_countries(
    queued: &[CorporaRegistryEntry],
    covered_families: &HashSet<String>,
    region_counts: &HashMap<u8, usize>,
    active_t1_isos: &HashSet<String>,
    active_t2_t3_isos: &HashSet<String>,
    batch: usize,
    priority_impact: bool,
) -> Vec<(f64, CorporaRegistryEntry)> {
    let mut scored: Vec<(f64, CorporaRegistryEntry)> = queued
        .iter()
        .map(|e| {
            (
                noahs_ark_score_candidate_with_countries(
                    e,
                    covered_families,
                    region_counts,
                    active_t1_isos,
                    active_t2_t3_isos,
                    priority_impact,
                ),
                e.clone(),
            )
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.tier.cmp(&b.1.tier))
            .then_with(|| a.1.lang_code.cmp(&b.1.lang_code))
    });
    if batch == 0 || scored.len() <= batch {
        return scored;
    }
    if !priority_impact {
        scored.truncate(batch);
        return scored;
    }

    let min_family_quota = ((batch as f64) * 0.20).ceil() as usize;
    let mut selected: Vec<(f64, CorporaRegistryEntry)> = Vec::with_capacity(batch);
    let mut picked_langs: HashSet<String> = HashSet::with_capacity(batch);
    let mut batch_fams: HashSet<String> = covered_families.clone();

    // Reserva >= 20% del lote para familias lingüísticas todavía no cubiertas (primero una por familia).
    let top_uncovered_count = scored
        .iter()
        .take(batch)
        .filter(|(_, e)| is_uncovered_family(e, covered_families))
        .count();
    if top_uncovered_count < min_family_quota {
        for (s, e) in &scored {
            if selected.len() >= min_family_quota {
                break;
            }
            if let Some(fam) = sil_language_family(&e.iso639_3)
                && fam != "Unclassified"
                && !batch_fams.contains(fam)
            {
                batch_fams.insert(fam.to_string());
                picked_langs.insert(e.lang_code.clone());
                selected.push((*s, e.clone()));
            }
        }
    }

    for (s, e) in scored {
        if selected.len() >= batch {
            break;
        }
        if picked_langs.insert(e.lang_code.clone()) {
            selected.push((s, e));
        }
    }
    selected
}

/// Selecciona un lote respetando la puntuación del Arca de Noé y una cuota filogenética `>= 20%`
/// para familias lingüísticas todavía no cubiertas cuando existan candidatos disponibles.
#[cfg(test)]
pub(crate) fn select_noahs_ark_batch(
    queued: &[CorporaRegistryEntry],
    covered_families: &HashSet<String>,
    region_counts: &HashMap<u8, usize>,
    batch: usize,
    priority_impact: bool,
) -> Vec<(f64, CorporaRegistryEntry)> {
    let empty = HashSet::new();
    select_noahs_ark_batch_with_countries(
        queued,
        covered_families,
        region_counts,
        &empty,
        &empty,
        batch,
        priority_impact,
    )
}

fn update_toml_entry_status(
    raw: &str,
    lang_code: &str,
    new_status: &str,
    quarantine_reason: Option<&str>,
) -> Result<String, String> {
    let blocks: Vec<&str> = raw.split("[[corpus]]").collect();
    if blocks.len() < 2 {
        return Err("corpora_registry.toml contains no [[corpus]] blocks".to_string());
    }
    let mut out = String::with_capacity(raw.len() + 128);
    out.push_str(blocks[0]);
    let target_needle = format!("lang_code = \"{}\"", lang_code);
    let mut matched = false;

    for block in &blocks[1..] {
        out.push_str("[[corpus]]");
        let is_target = block.lines().any(|ln| {
            let compressed: String = ln.split_whitespace().collect::<Vec<_>>().join(" ");
            compressed == target_needle
                || (ln.trim().starts_with("lang_code")
                    && ln
                        .split_once('=')
                        .is_some_and(|(_, v)| v.trim().trim_matches('"') == lang_code))
        });
        if !is_target {
            out.push_str(block);
            continue;
        }
        matched = true;
        let mut saw_status = false;
        let mut saw_reason = false;
        let mut rebuilt = String::new();
        for ln in block.lines() {
            let trimmed = ln.trim();
            if trimmed.starts_with("status") && trimmed.contains('=') {
                rebuilt.push_str(&format!("status             = \"{}\"\n", new_status));
                saw_status = true;
            } else if trimmed.starts_with("quarantine_reason") && trimmed.contains('=') {
                if let Some(reason) = quarantine_reason {
                    let clean_r = reason.replace('"', "'").replace('\n', " ");
                    rebuilt.push_str(&format!("quarantine_reason  = \"{}\"\n", clean_r));
                    saw_reason = true;
                }
            } else {
                rebuilt.push_str(ln);
                rebuilt.push('\n');
            }
        }
        if !saw_status {
            rebuilt.push_str(&format!("status             = \"{}\"\n", new_status));
        }
        if let Some(reason) = quarantine_reason
            && !saw_reason
        {
            let clean_r = reason.replace('"', "'").replace('\n', " ");
            rebuilt.push_str(&format!("quarantine_reason  = \"{}\"\n", clean_r));
        }
        out.push_str(&rebuilt);
    }
    if !matched {
        return Err(format!(
            "Entry lang_code='{}' not found when updating corpora_registry.toml",
            lang_code
        ));
    }
    Ok(out)
}

pub fn run_promote_queued(
    workspace_root: &Path,
    opts: &PromoteQueuedOptions,
) -> Result<PromoteQueuedReport, String> {
    let reg = load_and_validate_corpora_registry(workspace_root)?;

    let mut covered_families: HashSet<String> = HashSet::new();
    let mut region_counts: HashMap<u8, usize> = HashMap::new();
    let mut active_t1_isos: HashSet<String> = HashSet::new();
    let mut active_t2_t3_isos: HashSet<String> = HashSet::new();
    for e in reg.corpus.iter().filter(|e| e.status == "active") {
        *region_counts.entry(e.macro_region_id).or_insert(0) += 1;
        if let Some(fam) = sil_language_family(&e.iso639_3) {
            covered_families.insert(fam.to_string());
        }
        let canon = editorial_core::polyglot::canonical_demographics_iso3(&e.lang_code, &e.iso639_3);
        if e.tier == 1 {
            active_t1_isos.insert(canon);
        } else if e.tier == 2 || e.tier == 3 {
            active_t2_t3_isos.insert(canon);
        }
    }

    let queued_pool: Vec<CorporaRegistryEntry> = reg
        .corpus
        .iter()
        .filter(|e| e.status == "queued" && opts.tier.is_none_or(|t| e.tier == t))
        .cloned()
        .collect();
    let web_bytes = compute_web_dir_bytes(workspace_root);
    let max_by_budget = if web_bytes > 0 {
        max_admissible_editions_for_web_budget(web_bytes)
    } else {
        opts.batch
    };
    if web_bytes >= MAX_WEB_BUDGET_SOFT_BYTES && !queued_pool.is_empty() {
        return Err(format!(
            "Presupuesto web/ saturado ({} B >= {} B soft-cap 29.5 MiB): promoci\u{00f3}n fail-closed detenida",
            web_bytes, MAX_WEB_BUDGET_SOFT_BYTES
        ));
    }
    let effective_batch = opts.batch.min(max_by_budget);
    let candidates = select_noahs_ark_batch_with_countries(
        &queued_pool,
        &covered_families,
        &region_counts,
        &active_t1_isos,
        &active_t2_t3_isos,
        effective_batch,
        opts.priority_impact,
    );

    let root_packs_dir = workspace_root.join("packs");
    let build_dir = workspace_root.join("obras/biblia/build");
    fs::create_dir_all(&root_packs_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
    let traces_path = build_dir.join("ekpack_constructive_traces.json");
    let mut trace_store: BTreeMap<String, EkpackConstructiveTraceEntry> =
        fs::read_to_string(&traces_path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
    let mut matrix_by_ref_lazy: Option<HashMap<String, editorial_core::polyglot::MatrixRow14>> =
        None;

    let reg_path = workspace_root.join("obras/biblia/corpora_registry.toml");
    let mut reg_raw = fs::read_to_string(&reg_path).map_err(|e| e.to_string())?;
    let mut report = PromoteQueuedReport::default();

    for (idx, (_score, entry)) in candidates.into_iter().enumerate() {
        report.attempted += 1;
        match ingest_single_ebible_entry(
            workspace_root,
            &root_packs_dir,
            &mut matrix_by_ref_lazy,
            &mut trace_store,
            &entry,
            entry.tier,
            700 + idx,
        ) {
            Ok(_) => {
                reg_raw = update_toml_entry_status(&reg_raw, &entry.lang_code, "active", None)?;
                report.promoted.push(entry.lang_code.clone());
            }
            Err(reason) => {
                let reason_clean = if reason.trim().is_empty() {
                    "Unknown ingest validation failure".to_string()
                } else {
                    reason
                };
                reg_raw = update_toml_entry_status(
                    &reg_raw,
                    &entry.lang_code,
                    "quarantined",
                    Some(&reason_clean),
                )?;
                report
                    .quarantined
                    .push((entry.lang_code.clone(), reason_clean));
            }
        }
    }

    parse_and_validate_corpora_registry_str(&reg_raw)?;
    editorial_core::web_shards::write_atomic(&reg_path, reg_raw.as_bytes())?;
    if let Ok(trace_json) = serde_json::to_string_pretty(&trace_store) {
        let _ = editorial_core::web_shards::write_atomic(&traces_path, trace_json.as_bytes());
    }
    if report.attempted > 0 && workspace_root.join("web/index.html").is_file() {
        crate::web_data::manifest_sync::sync_web_manifests_only(workspace_root)?;
    } else {
        let _ = crate::web_data::manifest_sync::write_consolidated_quarantine_report(workspace_root);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_promote_queued_isolates_failure_and_promotes_valid_candidate() {
        let real_root = editorial_core::language::resolve_workspace_root();
        let es_pack = real_root.join("packs/es.ekpack");
        assert!(es_pack.is_file(), "core seed packs/es.ekpack must exist");
        let disk_bytes = fs::read(&es_pack).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia/build")).unwrap();
        fs::create_dir_all(root.join("packs")).unwrap();
        fs::write(root.join("packs/es.ekpack"), &disk_bytes).unwrap();

        let es_cache = root.join(".cache/ekovoz/ebible_usfm/es");
        fs::create_dir_all(&es_cache).unwrap();
        for i in 1..=66 {
            fs::write(
                es_cache.join(format!("{:02}GEN.usfm", i)),
                "\\id GEN\n\\toc2 Génesis\n\\c 1\n\\v 1 En el principio\n",
            )
            .unwrap();
        }
        let ces_cache = root.join(".cache/ekovoz/ebible_usfm/ces");
        fs::create_dir_all(&ces_cache).unwrap();
        for i in 1..=66 {
            fs::write(
                ces_cache.join(format!("{:02}GEN.usfm", i)),
                "\\id GEN\n\\c 1\n\\v 1 Corrupt \\leak\n",
            )
            .unwrap();
        }

        let reg_toml = r#"schema_version = "2.0.0"

[[corpus]]
lang_code = "he"
iso639_3 = "heb"
ebible_id = "wlc-delitzsch"
source_provider = "local"
tier = 0
ot_books = 39
nt_books = 27
expected_books = 66
script = "Hebr"
spdx_license = "PD"
macro_region_id = 6
entropy_class = "SemiticAbjad"
versification_hint = "org"
status = "active"

[[corpus]]
lang_code = "es"
iso639_3 = "spa"
ebible_id = "es-rv1909-sxxi"
source_provider = "ebible"
tier = 1
ot_books = 39
nt_books = 27
expected_books = 66
script = "Latn"
spdx_license = "PD"
macro_region_id = 1
entropy_class = "IndoEuropeanAlphabetic"
versification_hint = "eng"
status = "queued"

[[corpus]]
lang_code = "ces"
iso639_3 = "ces"
ebible_id = "ces1613"
source_provider = "ebible"
tier = 1
ot_books = 39
nt_books = 27
expected_books = 66
script = "Latn"
spdx_license = "PD"
macro_region_id = 4
entropy_class = "IndoEuropeanAlphabetic"
versification_hint = "eng"
status = "queued"
"#;
        fs::write(root.join("obras/biblia/corpora_registry.toml"), reg_toml).unwrap();

        let es_entry = CorporaRegistryEntry {
            lang_code: "es".to_string(),
            iso639_3: "spa".to_string(),
            ebible_id: "es-rv1909-sxxi".to_string(),
            source_provider: "ebible".to_string(),
            tier: 1,
            ot_books: 39,
            nt_books: 27,
            expected_books: 66,
            script: "Latn".to_string(),
            spdx_license: "PD".to_string(),
            macro_region_id: 1,
            entropy_class: "IndoEuropeanAlphabetic".to_string(),
            versification_hint: "eng".to_string(),
            status: "queued".to_string(),
            quarantine_reason: String::new(),
            ..Default::default()
        };
        let fp = crate::web_data::ebible_usfm_ingest::fast_source_fingerprint_for_ebible_entry(
            root, &es_entry, 1, 66,
        )
        .unwrap()
        .unwrap();
        let pack_sha = crate::web_data::catalog_builder::sha256_hex(&disk_bytes);
        let trace_json = serde_json::json!({
            "es": {
                "trace_key_sha256": fp,
                "pack_sha256": pack_sha,
                "bytes": disk_bytes.len(),
                "verses_count": 31102
            }
        });
        fs::write(
            root.join("obras/biblia/build/ekpack_constructive_traces.json"),
            serde_json::to_string(&trace_json).unwrap(),
        )
        .unwrap();

        let rep = run_promote_queued(
            root,
            &PromoteQueuedOptions {
                tier: Some(1),
                batch: 10,
                priority_impact: true,
            },
        )
        .expect("promote_queued must isolate failures and promote valid candidate");
        assert_eq!(rep.promoted, vec!["es".to_string()]);
        assert_eq!(rep.quarantined.len(), 1);
        assert_eq!(rep.quarantined[0].0, "ces");

        let updated = load_and_validate_corpora_registry(root).unwrap();
        let es_row = updated.corpus.iter().find(|e| e.lang_code == "es").unwrap();
        let ces_row = updated.corpus.iter().find(|e| e.lang_code == "ces").unwrap();
        assert_eq!(es_row.status, "active");
        assert_eq!(ces_row.status, "quarantined");
        assert!(!ces_row.quarantine_reason.is_empty());
        assert!(!root.join("web/data/packs/packs_manifest.json").is_file());
    }

    #[test]
    fn test_hrv09_noahs_ark_prioritizer_and_20pct_family_quota() {
        let mk = |code: &str, expected_books: u16, reg: u8| CorporaRegistryEntry {
            lang_code: code.to_string(),
            iso639_3: code.to_string(),
            ebible_id: format!("{}bib", code),
            source_provider: "ebible".to_string(),
            tier: 1,
            ot_books: 39,
            nt_books: 27,
            expected_books,
            script: "Latn".to_string(),
            spdx_license: "PD".to_string(),
            macro_region_id: reg,
            entropy_class: "IndoEuropeanAlphabetic".to_string(),
            versification_hint: "eng".to_string(),
            status: "queued".to_string(),
            quarantine_reason: String::new(),
            ..Default::default()
        };
        let queued = vec![
            mk("deu", 66, 4),
            mk("fra", 66, 4),
            mk("ita", 66, 4),
            mk("pol", 66, 4),
            mk("por", 66, 4),
            mk("hun", 66, 4), // Uralic (uncovered)
            mk("fin", 66, 4), // Uralic (uncovered)
        ];
        let mut covered = HashSet::new();
        covered.insert("Indo-European".to_string());
        let mut regs = HashMap::new();
        regs.insert(4u8, 5usize);

        let batch = select_noahs_ark_batch(&queued, &covered, &regs, 5, true);
        assert_eq!(batch.len(), 5);
        let uncovered_in_batch = batch
            .iter()
            .filter(|(_, e)| {
                sil_language_family(&e.iso639_3)
                    .is_some_and(|f| !covered.contains(f))
            })
            .count();
        assert!(
            uncovered_in_batch >= 1,
            "Noah's Ark batch=5 must include >= 20% uncovered-family quota"
        );
        let root = editorial_core::language::resolve_workspace_root();
        assert!(
            !root.join("obras/biblia/indices/iso639_3_speakers.tsv").exists(),
            "Obsolete mixed iso639_3_speakers.tsv must be deleted"
        );
    }

    #[test]
    fn test_d9_desb_web_budget_guard_fail_closed_and_t1_over_t3_efficiency() {
        assert_eq!(max_admissible_editions_for_web_budget(MAX_WEB_BUDGET_SOFT_BYTES), 0);
        assert_eq!(
            max_admissible_editions_for_web_budget(MAX_WEB_BUDGET_SOFT_BYTES - 24_576),
            3
        );
        let t1 = CorporaRegistryEntry {
            lang_code: "pol".to_string(),
            iso639_3: "pol".to_string(),
            tier: 1,
            ot_books: 39,
            nt_books: 27,
            expected_books: 66,
            status: "queued".to_string(),
            ..Default::default()
        };
        let t3 = CorporaRegistryEntry {
            lang_code: "arp".to_string(),
            iso639_3: "arp".to_string(),
            tier: 3,
            ot_books: 0,
            nt_books: 1,
            expected_books: 1,
            status: "queued".to_string(),
            ..Default::default()
        };
        let empty = HashSet::new();
        let regs = HashMap::new();
        assert!(
            noahs_ark_score_candidate(&t1, &empty, &regs, true)
                > noahs_ark_score_candidate(&t3, &empty, &regs, true) * 10.0
        );
    }

    #[test]
    fn test_d5_geo_noahs_ark_country_unlock_boost_1_25x() {
        let khm = CorporaRegistryEntry {
            lang_code: "khm".to_string(),
            iso639_3: "khm".to_string(),
            tier: 1,
            ot_books: 39,
            nt_books: 27,
            expected_books: 66,
            macro_region_id: 11,
            status: "queued".to_string(),
            ..Default::default()
        };
        let empty = HashSet::new();
        let mut t1_with_khm = HashSet::new();
        t1_with_khm.insert("khm".to_string());
        let regs = HashMap::new();
        let boosted = noahs_ark_score_candidate_with_countries(
            &khm,
            &empty,
            &regs,
            &empty,
            &empty,
            true,
        );
        let unboosted = noahs_ark_score_candidate_with_countries(
            &khm,
            &empty,
            &regs,
            &t1_with_khm,
            &empty,
            true,
        );
        assert!(
            (boosted / unboosted - 1.25).abs() < 1e-6,
            "Expected exact 1.25x country unlock boost, got ratio={}",
            boosted / unboosted
        );
    }
}
