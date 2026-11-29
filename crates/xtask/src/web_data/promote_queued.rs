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

static SPEAKERS_TSV: &str =
    include_str!("../../../../obras/biblia/indices/iso639_3_speakers.tsv");

pub fn load_speakers_by_iso639_3() -> HashMap<&'static str, u64> {
    let mut map = HashMap::with_capacity(256);
    for line in SPEAKERS_TSV.lines().skip(1) {
        let mut cols = line.split('\t');
        let Some(iso) = cols.next().map(str::trim) else {
            continue;
        };
        let Some(sp_str) = cols.next().map(str::trim) else {
            continue;
        };
        if let Ok(sp) = sp_str.parse::<u64>()
            && !iso.is_empty()
        {
            map.insert(iso, sp);
        }
    }
    map
}

fn score_candidate(
    entry: &CorporaRegistryEntry,
    covered_families: &HashSet<String>,
    region_counts: &HashMap<u8, usize>,
    speakers_map: &HashMap<&'static str, u64>,
    priority_impact: bool,
) -> f64 {
    if !priority_impact {
        return 1.0;
    }
    let fam = sil_language_family(&entry.iso639_3).unwrap_or("Unclassified");
    let uncovered_family_bonus = if fam != "Unclassified" && !covered_families.contains(fam) {
        3.0
    } else {
        1.0
    };
    let uncovered_region_bonus = if region_counts.get(&entry.macro_region_id).copied().unwrap_or(0) <= 1 {
        2.0
    } else {
        1.0
    };
    let speakers = speakers_map
        .get(entry.iso639_3.as_str())
        .copied()
        .unwrap_or(10_000);
    uncovered_family_bonus * ((1.0 + speakers as f64).ln()) * uncovered_region_bonus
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
    let speakers_map = load_speakers_by_iso639_3();

    let mut covered_families: HashSet<String> = HashSet::new();
    let mut region_counts: HashMap<u8, usize> = HashMap::new();
    for e in reg.corpus.iter().filter(|e| e.status == "active") {
        *region_counts.entry(e.macro_region_id).or_insert(0) += 1;
        if let Some(fam) = sil_language_family(&e.iso639_3) {
            covered_families.insert(fam.to_string());
        }
    }

    let mut candidates: Vec<(f64, CorporaRegistryEntry)> = reg
        .corpus
        .iter()
        .filter(|e| e.status == "queued" && opts.tier.is_none_or(|t| e.tier == t))
        .map(|e| {
            let s = score_candidate(
                e,
                &covered_families,
                &region_counts,
                &speakers_map,
                opts.priority_impact,
            );
            (s, e.clone())
        })
        .collect();

    candidates.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.tier.cmp(&b.1.tier))
            .then_with(|| a.1.lang_code.cmp(&b.1.lang_code))
    });
    if opts.batch > 0 && candidates.len() > opts.batch {
        candidates.truncate(opts.batch);
    }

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
    }
}
