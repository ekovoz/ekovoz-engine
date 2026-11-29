//! Descubridor multi-fuente `Door43 / unfoldingWord DCS API v1` (`SLICE-EKO-TIER-B02`).
//! Aplica compuerta legal SPDX (`0` `-ND`), filtro `type == living`, deduplicación por `iso639_3`
//! contra `corpora_registry.toml` / `eBible` y genera candidatos `source_provider = "door43"`.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::web_data::corpora_registry::{
    canonical_iso639_3, is_living_iso639_3, is_open_redistributable_spdx,
    load_and_validate_corpora_registry, parse_and_validate_corpora_registry_str,
};
use crate::web_data::ebible_discovery::{
    DiscoveredCorpusCandidate, OpenUniverseSnapshot, classify_tier_by_ot_nt,
    format_queued_toml_block, infer_entropy_class_for_script, infer_region_id_from_csv_hint,
    normalize_ebible_spdx_label, script_has_bundled_font, write_open_universe_snapshot,
};

pub const DOOR43_CATALOG_SEARCH_URL: &str =
    "https://git.door43.org/api/v1/catalog/search?subject=Bible,Aligned%20Bible&stage=prod&includeMetadata=true&limit=100";
pub const DOOR43_CATALOG_SEARCH_URL_PROD_PREPROD: &str =
    "https://git.door43.org/api/v1/catalog/search?subject=Bible,Aligned%20Bible&stage=prod,preprod&includeMetadata=true&limit=100";

const OT_CODES_39: &[&str] = &[
    "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI", "1CH",
    "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO", "ECC", "SNG", "ISA", "JER", "LAM", "EZK",
    "DAN", "HOS", "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL",
];

const NT_CODES_27: &[&str] = &[
    "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH",
    "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD",
    "REV",
];

#[derive(Debug, Clone)]
pub struct DiscoverDoor43Options {
    pub write_queued: bool,
    pub limit: usize,
    pub tier_filter: Option<u8>,
    pub json_path: Option<PathBuf>,
    pub include_preprod: bool,
}

impl Default for DiscoverDoor43Options {
    fn default() -> Self {
        Self {
            write_queued: false,
            limit: 40,
            tier_filter: None,
            json_path: None,
            include_preprod: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Door43DiscoveryReport {
    pub total_items: usize,
    pub rejected_license_or_nd: usize,
    pub rejected_non_living: usize,
    pub rejected_missing_font: usize,
    pub skipped_existing: usize,
    pub accepted: Vec<DiscoveredCorpusCandidate>,
    pub appended_to_registry: usize,
    pub missing_fonts_by_script: BTreeMap<String, usize>,
}

fn cjk_variant_key(iso3: &str, script: &str) -> String {
    if iso3 == "cmn" {
        if script.trim().eq_ignore_ascii_case("hant") {
            "Hant".to_string()
        } else {
            "Hans".to_string()
        }
    } else {
        String::new()
    }
}

fn normalize_door43_spdx(raw_rights: &str) -> Option<&'static str> {
    normalize_ebible_spdx_label("true", raw_rights)
}

fn count_ot_nt_from_ingredients(item: &Value) -> (u16, u16) {
    let mut ot_set = BTreeSet::new();
    let mut nt_set = BTreeSet::new();
    if let Some(arr) = item.get("ingredients").and_then(|v| v.as_array()) {
        for ing in arr {
            let ident = ing
                .get("identifier")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_uppercase();
            if OT_CODES_39.contains(&ident.as_str()) {
                ot_set.insert(ident);
            } else if NT_CODES_27.contains(&ident.as_str()) {
                nt_set.insert(ident);
            }
        }
    }
    (ot_set.len() as u16, nt_set.len() as u16)
}

pub fn discover_door43_from_json_str(
    workspace_root: &Path,
    json_raw: &str,
    opts: &DiscoverDoor43Options,
) -> Result<Door43DiscoveryReport, String> {
    let parsed: Value = serde_json::from_str(json_raw)
        .map_err(|e| format!("Door43 catalog JSON inválido: {e}"))?;
    let data_arr = parsed
        .get("data")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Door43 catalog JSON sin campo 'data'".to_string())?;

    let existing = load_and_validate_corpora_registry(workspace_root)?;
    let existing_langs: BTreeSet<String> = existing
        .corpus
        .iter()
        .map(|e| e.lang_code.trim().to_ascii_lowercase())
        .collect();
    let existing_ids: BTreeSet<String> = existing
        .corpus
        .iter()
        .map(|e| e.ebible_id.trim().to_ascii_lowercase())
        .collect();
    let mut existing_iso_keys: BTreeSet<(String, String)> = BTreeSet::new();
    for e in &existing.corpus {
        let iso = canonical_iso639_3(if e.iso639_3.trim().is_empty() {
            &e.lang_code
        } else {
            &e.iso639_3
        });
        existing_iso_keys.insert((iso.clone(), cjk_variant_key(&iso, &e.script)));
    }

    let fonts_dir = workspace_root.join("packs/fonts");
    let mut report = Door43DiscoveryReport::default();
    let mut best_by_iso: BTreeMap<(String, String), DiscoveredCorpusCandidate> = BTreeMap::new();

    for item in data_arr {
        report.total_items += 1;
        let raw_lang = item
            .get("language")
            .or_else(|| item.get("language_code"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let full_name = item
            .get("full_name")
            .or_else(|| item.pointer("/repo/full_name"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if raw_lang.is_empty() || full_name.is_empty() {
            continue;
        }
        let iso639_3 = canonical_iso639_3(raw_lang);
        if !is_living_iso639_3(&iso639_3) {
            report.rejected_non_living += 1;
            continue;
        }

        let script = item
            .get("language_direction")
            .and_then(|v| v.as_str())
            .map(|d| if d.eq_ignore_ascii_case("rtl") && iso639_3 == "heb" { "Hebr" } else { "Latn" })
            .and_then(|fallback| {
                item.get("script")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .or(Some(fallback))
            })
            .unwrap_or("Latn")
            .to_string();
        let cand_lang_code = if iso639_3 == "cmn" {
            if script.eq_ignore_ascii_case("hant") {
                "zh-Hant".to_string()
            } else {
                "zh-Hans".to_string()
            }
        } else {
            iso639_3.clone()
        };
        let dedup_key = (iso639_3.clone(), cjk_variant_key(&iso639_3, &script));

        if existing_langs.contains(&raw_lang.to_ascii_lowercase())
            || existing_langs.contains(&cand_lang_code.to_ascii_lowercase())
            || existing_langs.contains(&iso639_3)
            || existing_ids.contains(&full_name.to_ascii_lowercase())
            || existing_iso_keys.contains(&dedup_key)
        {
            report.skipped_existing += 1;
            continue;
        }

        let repo_licenses_joined = item
            .pointer("/repo/licenses")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        let direct_rights = item
            .get("rights")
            .or_else(|| item.get("license"))
            .or_else(|| item.pointer("/metadata/dublin_core/rights"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("");
        let rights = if !direct_rights.is_empty() {
            direct_rights
        } else {
            repo_licenses_joined.as_str()
        };
        let Some(spdx_label) = normalize_door43_spdx(rights) else {
            report.rejected_license_or_nd += 1;
            continue;
        };
        if !is_open_redistributable_spdx(spdx_label) {
            report.rejected_license_or_nd += 1;
            continue;
        }

        let (ot_books, nt_books) = count_ot_nt_from_ingredients(item);
        let Some(tier) = classify_tier_by_ot_nt(ot_books, nt_books) else {
            continue;
        };

        if !script_has_bundled_font(&script, &fonts_dir) {
            report.rejected_missing_font += 1;
            *report.missing_fonts_by_script.entry(script).or_insert(0) += 1;
            continue;
        }

        let country_hint = item
            .get("country")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let cand = DiscoveredCorpusCandidate {
            lang_code: cand_lang_code,
            iso639_3,
            ebible_id: full_name.to_string(),
            source_provider: "door43".to_string(),
            tier,
            ot_books,
            nt_books,
            expected_books: ot_books.saturating_add(nt_books),
            spdx_license: spdx_label.to_string(),
            macro_region_id: infer_region_id_from_csv_hint(country_hint),
            entropy_class: infer_entropy_class_for_script(&script).to_string(),
            versification_hint: "eng".to_string(),
            script,
            ..Default::default()
        };
        best_by_iso
            .entry(dedup_key)
            .and_modify(|prev| {
                if (cand.tier, std::cmp::Reverse(cand.expected_books))
                    < (prev.tier, std::cmp::Reverse(prev.expected_books))
                {
                    *prev = cand.clone();
                }
            })
            .or_insert(cand);
    }

    let mut sorted: Vec<DiscoveredCorpusCandidate> = best_by_iso
        .into_values()
        .filter(|c| opts.tier_filter.is_none_or(|tf| c.tier == tf))
        .collect();
    sorted.sort_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then_with(|| b.expected_books.cmp(&a.expected_books))
            .then_with(|| a.lang_code.cmp(&b.lang_code))
    });
    if opts.limit > 0 && sorted.len() > opts.limit {
        sorted.truncate(opts.limit);
    }
    report.accepted = sorted;
    Ok(report)
}

pub fn run_discover_door43(
    workspace_root: &Path,
    opts: &DiscoverDoor43Options,
) -> Result<Door43DiscoveryReport, String> {
    let json_raw = if let Some(jp) = &opts.json_path {
        fs::read_to_string(jp).map_err(|e| format!("Error leyendo JSON {}: {e}", jp.display()))?
    } else {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(45))
            .build()
            .map_err(|e| e.to_string())?;
        let mut all_items: Vec<Value> = Vec::new();
        let base_url = if opts.include_preprod {
            DOOR43_CATALOG_SEARCH_URL_PROD_PREPROD
        } else {
            DOOR43_CATALOG_SEARCH_URL
        };
        for page in 1..=20u32 {
            let paged_url = format!("{}&page={}", base_url, page);
            let resp = client
                .get(&paged_url)
                .send()
                .map_err(|e| format!("Error consultando Door43 DCS (p.{}): {e}", page))?;
            if !resp.status().is_success() {
                if page == 1 {
                    return Err(format!("HTTP {} consultando Door43 DCS", resp.status()));
                }
                break;
            }
            let page_val: Value = resp.json().map_err(|e| e.to_string())?;
            let batch = page_val
                .get("data")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let batch_len = batch.len();
            if batch_len == 0 {
                break;
            }
            all_items.extend(batch);
            if batch_len < 100 {
                break;
            }
        }
        serde_json::json!({ "data": all_items }).to_string()
    };

    let mut report = discover_door43_from_json_str(workspace_root, &json_raw, opts)?;
    if opts.write_queued && !report.accepted.is_empty() {
        let reg_path = workspace_root.join("obras/biblia/corpora_registry.toml");
        let mut reg_raw = fs::read_to_string(&reg_path).map_err(|e| e.to_string())?;
        for cand in &report.accepted {
            reg_raw.push_str(&format_queued_toml_block(cand));
        }
        parse_and_validate_corpora_registry_str(&reg_raw)?;
        fs::write(&reg_path, reg_raw).map_err(|e| e.to_string())?;
        report.appended_to_registry = report.accepted.len();
    }

    let snap_path = workspace_root.join("obras/biblia/build/open_universe_snapshot.json");
    let mut snap: OpenUniverseSnapshot = fs::read_to_string(&snap_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if snap.schema_version.is_empty() {
        snap.schema_version = "1.0.0".to_string();
    }
    snap.source = if snap.source.is_empty() || snap.source == "door43" {
        "door43".to_string()
    } else {
        "ebible+door43".to_string()
    };
    let d_t1 = report.accepted.iter().filter(|c| c.tier == 1).count();
    let d_t2 = report.accepted.iter().filter(|c| c.tier == 2).count();
    let d_t3 = report.accepted.iter().filter(|c| c.tier == 3).count();
    snap.open_0_nd_tier1 += d_t1;
    snap.open_0_nd_tier2 += d_t2;
    snap.open_0_nd_tier3 += d_t3;
    snap.open_0_nd_total = snap.open_0_nd_tier1 + snap.open_0_nd_tier2 + snap.open_0_nd_tier3;
    for (sc, cnt) in &report.missing_fonts_by_script {
        *snap.missing_fonts_by_script.entry(sc.clone()).or_insert(0) += cnt;
    }
    let _ = write_open_universe_snapshot(workspace_root, &snap);

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_ingredients(ot: usize, nt: usize) -> Value {
        let mut arr = Vec::new();
        for c in &OT_CODES_39[..ot.min(39)] {
            arr.push(serde_json::json!({ "identifier": c.to_ascii_lowercase() }));
        }
        for c in &NT_CODES_27[..nt.min(27)] {
            arr.push(serde_json::json!({ "identifier": c.to_ascii_lowercase() }));
        }
        Value::Array(arr)
    }

    #[test]
    fn test_discover_door43_accepts_cc_by_sa_rejects_nd_and_dedupes_ebible() {
        let root = editorial_core::language::resolve_workspace_root();
        let fixture = serde_json::json!({
            "data": [
                {
                    "language": "es",
                    "full_name": "unfoldingWord/es_gl",
                    "rights": "CC-BY-SA-4.0",
                    "script": "Latn",
                    "ingredients": mk_ingredients(39, 27)
                },
                {
                    "language": "hun",
                    "full_name": "Org/hun_nd",
                    "rights": "CC-BY-ND-4.0",
                    "script": "Latn",
                    "ingredients": mk_ingredients(39, 27)
                },
                {
                    "language": "epo",
                    "full_name": "Org/epo_bible",
                    "rights": "CC-BY-SA-4.0",
                    "script": "Latn",
                    "ingredients": mk_ingredients(39, 27)
                },
                {
                    "language": "pol",
                    "full_name": "unfoldingWord/pl_ubg",
                    "rights": "CC-BY-SA-4.0",
                    "script": "Latn",
                    "ingredients": mk_ingredients(39, 27)
                }
            ]
        });
        let raw = serde_json::to_string(&fixture).unwrap();
        let rep = discover_door43_from_json_str(&root, &raw, &DiscoverDoor43Options::default())
            .expect("door43 discovery fixture must parse");
        assert_eq!(rep.total_items, 4);
        assert_eq!(rep.skipped_existing, 1); // es already in registry
        assert_eq!(rep.rejected_license_or_nd, 1);
        assert_eq!(rep.rejected_non_living, 1); // epo
        assert_eq!(rep.accepted.len(), 1);
        assert_eq!(rep.accepted[0].lang_code, "pol");
        assert_eq!(rep.accepted[0].source_provider, "door43");
        assert_eq!(rep.accepted[0].ebible_id, "unfoldingWord/pl_ubg");
        assert_eq!(rep.accepted[0].tier, 1);

        let d43_urls =
            crate::web_data::ebible_usfm_ingest::provider_archive_urls("door43", "unfoldingWord/pl_ubg");
        assert_eq!(
            d43_urls[0],
            "https://git.door43.org/unfoldingWord/pl_ubg/archive/master.zip"
        );
        let eb_urls =
            crate::web_data::ebible_usfm_ingest::provider_archive_urls("ebible", "polubg");
        assert_eq!(eb_urls[0], "https://ebible.org/Scriptures/polubg_usfm.zip");
    }

    #[test]
    fn test_discover_door43_reads_repo_licenses_and_rejects_empty_licenses() {
        let root = editorial_core::language::resolve_workspace_root();
        let fixture = serde_json::json!({
            "data": [
                {
                    "language": "zul",
                    "full_name": "unfoldingWord/zu_ulb_test",
                    "rights": "",
                    "repo": { "licenses": ["CC-BY-SA-4.0.md"] },
                    "script": "Latn",
                    "ingredients": mk_ingredients(0, 27)
                },
                {
                    "language": "amh",
                    "full_name": "Door43-Catalog/am_ulb",
                    "rights": "",
                    "repo": { "licenses": [] },
                    "script": "Latn",
                    "ingredients": mk_ingredients(39, 27)
                }
            ]
        });
        let raw = serde_json::to_string(&fixture).unwrap();
        let rep = discover_door43_from_json_str(&root, &raw, &DiscoverDoor43Options::default())
            .expect("door43 repo.licenses fixture must parse");
        assert_eq!(rep.rejected_license_or_nd, 1);
        assert_eq!(rep.accepted.len(), 1);
        assert_eq!(rep.accepted[0].lang_code, "zul");
        assert_eq!(rep.accepted[0].spdx_license, "CC-BY-SA-4.0");
    }
}
