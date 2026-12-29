//! Sonda empírica de oferta abierta `0-ND` en modo `--dry-run` (`D1-DESB`, `CP-0`).
//! Mide el delta real de hablantes L1 únicos y reemplazos de `archaic_hold` entre
//! Door43 (`stage=prod`), Fetch.Bible (`translations`) y Open.Bible offline snapshot
//! antes de mutar `corpora_registry.toml` o invertir en adaptadores de ingesta.

use editorial_core::polyglot::population_hrv::{
    canonical_demographics_iso3, l1_speakers_for_lang, load_l1_speakers_table,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::web_data::catalog_builder::write_json;
use crate::web_data::corpora_registry::{
    canonical_iso639_3, is_living_iso639_3, load_and_validate_corpora_registry,
};
use crate::web_data::door43_discovery::{
    DiscoverDoor43Options, build_door43_search_endpoints, discover_door43_from_json_str,
};
use crate::web_data::ebible_discovery::{DiscoveredCorpusCandidate, script_has_bundled_font};
use crate::web_data::fetch_bible_discovery::{
    DiscoverFetchBibleOptions, FETCH_BIBLE_MANIFEST_URL, discover_fetch_bible_from_json_str,
};
use crate::web_data::open_supply_sweep::resolve_openbible_offline_snapshot_path;
use crate::web_data::openbible_discovery::{
    DiscoverOpenBibleOptions, discover_openbible_from_json_str,
};

pub const OPEN_SUPPLY_PROBE_REPORT_REL: &str = "obras/biblia/build/open_supply_probe_report.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProbeDeltaCandidate {
    pub iso639_3: String,
    pub lang_code: String,
    pub provider: String,
    pub source_id: String,
    pub tier: u8,
    pub expected_books: u16,
    pub spdx_license: String,
    pub l1_speakers: u64,
    pub replaces_archaic_hold: bool,
    pub in_top_legal_nd: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct ProviderProbeSummary {
    pub provider: String,
    pub status: String,
    pub raw_items: usize,
    pub open_0_nd_candidates: usize,
    pub unique_new_languages: usize,
    pub unique_new_l1_speakers: u64,
    pub archaic_hold_replacements: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct OpenSupplyProbeReport {
    pub schema_version: String,
    pub active_canonical_isos: usize,
    pub archaic_hold_isos: Vec<String>,
    pub unique_new_languages_total: usize,
    pub unique_new_l1_total: u64,
    pub archaic_hold_replacements_total: usize,
    #[serde(default)]
    pub strict_0_nc_0_nd_new_tier1: usize,
    #[serde(default)]
    pub strict_0_nc_0_nd_new_tier2: usize,
    #[serde(default)]
    pub strict_0_nc_0_nd_new_tier3: usize,
    pub providers: Vec<ProviderProbeSummary>,
    pub top_candidates: Vec<ProbeDeltaCandidate>,
}

fn provider_priority(provider: &str) -> u8 {
    match provider {
        "door43" => 1,
        "openbible" => 2,
        "fetch_bible" => 3,
        _ => 4,
    }
}

fn fetch_door43_prod_catalog_json_readonly() -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("Ekovoz-Sovereign-Probe/2.0 (+https://ekovoz.github.io)")
        .build()
        .map_err(|e| e.to_string())?;
    let mut all_items: Vec<Value> = Vec::new();
    let endpoints = build_door43_search_endpoints(false);
    for (base_url, default_stage_rank) in endpoints {
        for page in 1..=20u32 {
            let paged_url = format!("{}&page={}", base_url, page);
            let Ok(resp) = client
                .get(&paged_url)
                .header("Accept", "application/json")
                .send()
            else {
                break;
            };
            if !resp.status().is_success() {
                break;
            }
            let Ok(page_val) = resp.json::<Value>() else {
                break;
            };
            let batch = page_val
                .get("data")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let batch_len = batch.len();
            if batch_len == 0 {
                break;
            }
            for mut item in batch {
                if let Some(obj) = item.as_object_mut() {
                    obj.entry("_ekovoz_stage_rank".to_string())
                        .or_insert_with(|| Value::from(default_stage_rank));
                }
                all_items.push(item);
            }
            if batch_len < 100 {
                break;
            }
        }
    }
    Ok(serde_json::json!({ "data": all_items }).to_string())
}

fn normalize_fetch_bible_manifest_json_for_probe(raw: &str) -> Result<String, String> {
    let mut val: Value =
        serde_json::from_str(raw).map_err(|e| format!("Fetch.Bible probe JSON inválido: {e}"))?;
    if val.get("bibles").is_none()
        && let Some(translations) = val.get("translations").and_then(|v| v.as_object()).cloned()
    {
        let lang2to3 = val
            .get("language2to3")
            .and_then(|v| v.as_object())
            .cloned()
            .unwrap_or_default();
        let mut normalized = serde_json::Map::with_capacity(translations.len());
        for (bib_id, item) in translations {
            let mut obj = match item {
                Value::Object(m) => m,
                _ => continue,
            };
            let raw_lang = obj
                .get("language")
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| bib_id.split('_').next().unwrap_or(""))
                .trim()
                .to_string();
            let mapped_lang = lang2to3
                .get(&raw_lang)
                .and_then(|v| v.as_str())
                .unwrap_or(&raw_lang)
                .to_string();
            obj.insert("language".to_string(), Value::String(mapped_lang));

            let ot_books = match obj.get("books_ot") {
                Some(Value::Bool(true)) => 39u64,
                Some(Value::Array(arr)) => arr.len().min(39) as u64,
                _ => obj.get("ot_books").and_then(|v| v.as_u64()).unwrap_or(0),
            };
            let nt_books = match obj.get("books_nt") {
                Some(Value::Bool(true)) => 27u64,
                Some(Value::Array(arr)) => arr.len().min(27) as u64,
                _ => obj.get("nt_books").and_then(|v| v.as_u64()).unwrap_or(0),
            };
            obj.insert("ot_books".to_string(), Value::from(ot_books));
            obj.insert("nt_books".to_string(), Value::from(nt_books));
            normalized.insert(bib_id, Value::Object(obj));
        }
        if let Some(root_obj) = val.as_object_mut() {
            root_obj.insert("bibles".to_string(), Value::Object(normalized));
        }
    }
    serde_json::to_string(&val).map_err(|e| e.to_string())
}

fn fetch_bible_manifest_json_readonly() -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("Ekovoz-Sovereign-Probe/2.0 (+https://ekovoz.github.io)")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(FETCH_BIBLE_MANIFEST_URL)
        .header("Accept", "application/json")
        .send()
        .map_err(|e| format!("Fetch.Bible probe error HTTP: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Fetch.Bible probe HTTP {}", resp.status()));
    }
    let raw = resp.text().map_err(|e| e.to_string())?;
    normalize_fetch_bible_manifest_json_for_probe(&raw)
}

/// Evalúa en memoria el delta único `0-ND` a partir de fixtures/cargas JSON de los 3 proveedores.
pub fn probe_open_supply_from_raw(
    workspace_root: &Path,
    door43_json: Option<&str>,
    door43_status: &str,
    fetch_bible_json: Option<&str>,
    fetch_bible_status: &str,
    openbible_json: Option<&str>,
    openbible_status: &str,
) -> Result<OpenSupplyProbeReport, String> {
    let reg = load_and_validate_corpora_registry(workspace_root)?;
    let mut active_isos: BTreeSet<String> = BTreeSet::new();
    let mut archaic_hold_isos: BTreeSet<String> = BTreeSet::new();
    for e in &reg.corpus {
        let canon = canonical_demographics_iso3(
            &e.lang_code,
            if e.iso639_3.trim().is_empty() {
                &e.lang_code
            } else {
                &e.iso639_3
            },
        );
        if e.status == "active" && e.tier > 0 {
            active_isos.insert(canon);
        } else if e.status == "archaic_hold" {
            archaic_hold_isos.insert(canon);
        }
    }

    let major_legal_isos: BTreeSet<String> = load_l1_speakers_table()
        .iter()
        .filter(|(iso, row)| !active_isos.contains(*iso) && row.l1_speakers >= 5_000_000)
        .map(|(iso, _)| iso.clone())
        .collect();

    // Construir una raíz efímera de sonda sin entradas `archaic_hold` para detectar reemplazos
    // contemporáneos (ron/ces/dan), validando después la tipografía contra `workspace_root/packs/fonts`.
    struct ProbeTempGuard(std::path::PathBuf);
    impl Drop for ProbeTempGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let probe_guard = ProbeTempGuard(
        std::env::temp_dir().join(format!("ekovoz_probe_{}_{}", std::process::id(), stamp)),
    );
    let probe_root = probe_guard.0.as_path();
    let _ = fs::remove_dir_all(probe_root);
    fs::create_dir_all(probe_root.join("obras/biblia")).map_err(|e| e.to_string())?;
    let reg_raw = fs::read_to_string(workspace_root.join("obras/biblia/corpora_registry.toml"))
        .map_err(|e| e.to_string())?;
    let mut probe_toml_doc: toml::Value = reg_raw.parse().map_err(|e| format!("{e}"))?;
    if let Some(arr) = probe_toml_doc.get_mut("corpus").and_then(|v| v.as_array_mut()) {
        arr.retain(|item| {
            item.get("status").and_then(|s| s.as_str()) != Some("archaic_hold")
        });
    }
    let probe_toml = toml::to_string(&probe_toml_doc).map_err(|e| e.to_string())?;
    fs::write(probe_root.join("obras/biblia/corpora_registry.toml"), probe_toml)
        .map_err(|e| e.to_string())?;
    let real_fonts_dir = workspace_root.join("packs/fonts");

    let mut per_provider_cands: Vec<(String, String, usize, Vec<DiscoveredCorpusCandidate>)> =
        Vec::new();

    if let Some(raw) = door43_json {
        let opts = DiscoverDoor43Options {
            write_queued: false,
            limit: 0,
            tier_filter: None,
            json_path: None,
            include_preprod: false,
        };
        match discover_door43_from_json_str(probe_root, raw, &opts) {
            Ok(rep) => {
                let accepted = rep
                    .accepted
                    .into_iter()
                    .filter(|c| script_has_bundled_font(&c.script, &real_fonts_dir))
                    .collect();
                per_provider_cands.push((
                    "door43".to_string(),
                    door43_status.to_string(),
                    rep.total_items,
                    accepted,
                ));
            }
            Err(e) => per_provider_cands.push((
                "door43".to_string(),
                format!("parse_error: {e}"),
                0,
                Vec::new(),
            )),
        }
    } else {
        per_provider_cands.push(("door43".to_string(), door43_status.to_string(), 0, Vec::new()));
    }

    if let Some(raw) = fetch_bible_json {
        let norm_res = normalize_fetch_bible_manifest_json_for_probe(raw);
        let opts = DiscoverFetchBibleOptions {
            write_queued: false,
            limit: 0,
            tier_filter: None,
            json_path: None,
        };
        match norm_res.and_then(|n| discover_fetch_bible_from_json_str(probe_root, &n, &opts)) {
            Ok(rep) => {
                let accepted = rep
                    .accepted
                    .into_iter()
                    .filter(|c| script_has_bundled_font(&c.script, &real_fonts_dir))
                    .collect();
                per_provider_cands.push((
                    "fetch_bible".to_string(),
                    fetch_bible_status.to_string(),
                    rep.total_items,
                    accepted,
                ));
            }
            Err(e) => per_provider_cands.push((
                "fetch_bible".to_string(),
                format!("parse_error: {e}"),
                0,
                Vec::new(),
            )),
        }
    } else {
        per_provider_cands.push((
            "fetch_bible".to_string(),
            fetch_bible_status.to_string(),
            0,
            Vec::new(),
        ));
    }

    if let Some(raw) = openbible_json {
        let opts = DiscoverOpenBibleOptions {
            write_queued: false,
            limit: 0,
            tier_filter: None,
            json_path: None,
        };
        match discover_openbible_from_json_str(probe_root, raw, &opts) {
            Ok(rep) => {
                let accepted = rep
                    .accepted
                    .into_iter()
                    .filter(|c| script_has_bundled_font(&c.script, &real_fonts_dir))
                    .collect();
                per_provider_cands.push((
                    "openbible".to_string(),
                    openbible_status.to_string(),
                    rep.total_items,
                    accepted,
                ));
            }
            Err(e) => per_provider_cands.push((
                "openbible".to_string(),
                format!("parse_error: {e}"),
                0,
                Vec::new(),
            )),
        }
    } else {
        per_provider_cands.push((
            "openbible".to_string(),
            openbible_status.to_string(),
            0,
            Vec::new(),
        ));
    }

    // Deduplicación cross-provider eligiendo mejor (tier, publication_year DESC, provider_priority ASC).
    let mut best_by_iso: BTreeMap<String, ProbeDeltaCandidate> = BTreeMap::new();
    let mut provider_summaries: Vec<ProviderProbeSummary> = Vec::with_capacity(3);

    for (prov_name, status, raw_items, cands) in &per_provider_cands {
        let mut unique_this_provider: BTreeSet<String> = BTreeSet::new();
        let mut archaic_this_provider: BTreeSet<String> = BTreeSet::new();
        for c in cands {
            let iso3 = canonical_iso639_3(if c.iso639_3.trim().is_empty() {
                &c.lang_code
            } else {
                &c.iso639_3
            });
            if !is_living_iso639_3(&iso3) {
                continue;
            }
            let canon = canonical_demographics_iso3(&c.lang_code, &iso3);
            if active_isos.contains(&canon) {
                continue;
            }
            unique_this_provider.insert(canon.clone());
            let replaces_archaic = archaic_hold_isos.contains(&canon);
            if replaces_archaic {
                archaic_this_provider.insert(canon.clone());
            }
            let l1 = l1_speakers_for_lang(&c.lang_code, &canon);
            let candidate = ProbeDeltaCandidate {
                iso639_3: canon.clone(),
                lang_code: c.lang_code.clone(),
                provider: prov_name.clone(),
                source_id: c.ebible_id.clone(),
                tier: c.tier,
                expected_books: c.expected_books,
                spdx_license: c.spdx_license.clone(),
                l1_speakers: l1,
                replaces_archaic_hold: replaces_archaic,
                in_top_legal_nd: major_legal_isos.contains(&canon),
            };
            let replace = match best_by_iso.get(&canon) {
                None => true,
                Some(prev) => {
                    (candidate.tier, std::cmp::Reverse(candidate.expected_books), provider_priority(&candidate.provider))
                        < (prev.tier, std::cmp::Reverse(prev.expected_books), provider_priority(&prev.provider))
                }
            };
            if replace {
                best_by_iso.insert(canon, candidate);
            }
        }
        let prov_l1: u64 = unique_this_provider
            .iter()
            .map(|canon| l1_speakers_for_lang(canon, canon))
            .sum();
        provider_summaries.push(ProviderProbeSummary {
            provider: prov_name.clone(),
            status: status.clone(),
            raw_items: *raw_items,
            open_0_nd_candidates: cands.len(),
            unique_new_languages: unique_this_provider.len(),
            unique_new_l1_speakers: prov_l1,
            archaic_hold_replacements: archaic_this_provider.into_iter().collect(),
        });
    }

    let mut ranked: Vec<ProbeDeltaCandidate> = best_by_iso.into_values().collect();
    ranked.sort_by(|a, b| {
        b.replaces_archaic_hold
            .cmp(&a.replaces_archaic_hold)
            .then_with(|| a.tier.cmp(&b.tier))
            .then_with(|| b.l1_speakers.cmp(&a.l1_speakers))
            .then_with(|| a.iso639_3.cmp(&b.iso639_3))
    });

    let unique_new_languages_total = ranked.len();
    let unique_new_l1_total: u64 = ranked.iter().map(|c| c.l1_speakers).sum();
    let archaic_hold_replacements_total =
        ranked.iter().filter(|c| c.replaces_archaic_hold).count();
    let mut strict_0_nc_0_nd_new_tier1 = 0usize;
    let mut strict_0_nc_0_nd_new_tier2 = 0usize;
    let mut strict_0_nc_0_nd_new_tier3 = 0usize;
    for c in &ranked {
        if editorial_core::polyglot::tier_completeness::is_strict_0_nc_0_nd_license(&c.spdx_license) {
            match c.tier {
                1 => strict_0_nc_0_nd_new_tier1 += 1,
                2 => strict_0_nc_0_nd_new_tier2 += 1,
                3 => strict_0_nc_0_nd_new_tier3 += 1,
                _ => {}
            }
        }
    }
    ranked.truncate(30);

    Ok(OpenSupplyProbeReport {
        schema_version: "1.0.0".to_string(),
        active_canonical_isos: active_isos.len(),
        archaic_hold_isos: archaic_hold_isos.into_iter().collect(),
        unique_new_languages_total,
        unique_new_l1_total,
        archaic_hold_replacements_total,
        strict_0_nc_0_nd_new_tier1,
        strict_0_nc_0_nd_new_tier2,
        strict_0_nc_0_nd_new_tier3,
        providers: provider_summaries,
        top_candidates: ranked,
    })
}

/// Ejecuta la sonda read-only `CP-0` contra catálogos vivos y escribe `open_supply_probe_report.json`.
pub fn probe_open_supply_dry_run(workspace_root: &Path) -> Result<OpenSupplyProbeReport, String> {
    let (d43_raw, d43_status) = match fetch_door43_prod_catalog_json_readonly() {
        Ok(raw) => (Some(raw), "ok".to_string()),
        Err(e) => (None, format!("unavailable: {e}")),
    };
    let (fb_raw, fb_status) = match fetch_bible_manifest_json_readonly() {
        Ok(raw) => (Some(raw), "ok".to_string()),
        Err(e) => (None, format!("unavailable: {e}")),
    };
    let (ob_raw, ob_status) = match resolve_openbible_offline_snapshot_path(workspace_root) {
        Some(path) => match fs::read_to_string(&path) {
            Ok(raw) => (Some(raw), "offline_snapshot_ok".to_string()),
            Err(e) => (None, format!("snapshot_read_error: {e}")),
        },
        None => (None, "no_offline_snapshot".to_string()),
    };

    let report = probe_open_supply_from_raw(
        workspace_root,
        d43_raw.as_deref(),
        &d43_status,
        fb_raw.as_deref(),
        &fb_status,
        ob_raw.as_deref(),
        &ob_status,
    )?;
    let out_path = workspace_root.join(OPEN_SUPPLY_PROBE_REPORT_REL);
    let json = serde_json::to_value(&report).map_err(|e| e.to_string())?;
    write_json(&out_path, &json)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_probe_dedups_mirrors_and_detects_archaic_hold_replacement() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia")).unwrap();
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            concat!(
                "schema_version = \"2.0.0\"\n\n",
                "[[corpus]]\nlang_code=\"es\"\niso639_3=\"spa\"\nebible_id=\"es-seed\"\n",
                "source_provider=\"local\"\ntier=1\not_books=39\nnt_books=27\nexpected_books=66\n",
                "script=\"Latn\"\nspdx_license=\"PD\"\nmacro_region_id=1\nentropy_class=\"IndoEuropeanAlphabetic\"\nversification_hint=\"eng\"\nstatus=\"active\"\n\n",
                "[[corpus]]\nlang_code=\"ces\"\niso639_3=\"ces\"\nebible_id=\"ces1613\"\n",
                "source_provider=\"ebible\"\ntier=1\not_books=39\nnt_books=27\nexpected_books=66\n",
                "script=\"Latn\"\nspdx_license=\"PD\"\nmacro_region_id=4\nentropy_class=\"IndoEuropeanAlphabetic\"\nversification_hint=\"eng\"\nstatus=\"archaic_hold\"\n",
            ),
        )
        .unwrap();

        let codes_66 = [
            "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI",
            "1CH", "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO", "ECC", "SNG", "ISA", "JER",
            "LAM", "EZK", "DAN", "HOS", "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP",
            "HAG", "ZEC", "MAL", "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL",
            "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE",
            "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
        ];
        let d43_json = serde_json::json!({
            "data": [
                {
                    "language": "ces",
                    "full_name": "Door43-Catalog/cs_modern",
                    "rights": "CC BY-SA 4.0",
                    "script": "Latn",
                    "ingredients": codes_66.iter().map(|code| {
                        serde_json::json!({"identifier": code.to_ascii_lowercase()})
                    }).collect::<Vec<_>>()
                }
            ]
        }).to_string();

        // Fetch.Bible usando el esquema real `translations` con el mismo `ces` espejo + `zul` único + `swe` NC-exclusion
        let fb_json = serde_json::json!({
            "language2to3": { "zu": "zul", "cs": "ces", "sv": "swe" },
            "licenses": {
                "cc-by-sa": { "restrictions": { "forbid_commercial": false, "forbid_derivatives": "same-license", "forbid_attributionless": true, "forbid_limitless": false, "forbid_other": false } },
                "cc-by-nc": { "restrictions": { "forbid_commercial": true, "forbid_derivatives": false, "forbid_attributionless": true, "forbid_limitless": false, "forbid_other": false } }
            },
            "translations": {
                "ces_mod": {
                    "language": "cs",
                    "year": 2021,
                    "direction": "ltr",
                    "copyright": { "licenses": [{ "license": "cc-by-sa" }] },
                    "books_ot": true,
                    "books_nt": true
                },
                "zul_open": {
                    "language": "zu",
                    "year": 2022,
                    "direction": "ltr",
                    "copyright": { "licenses": [{ "license": "cc-by-sa" }] },
                    "books_ot": [],
                    "books_nt": true
                },
                "swe_nc": {
                    "language": "sv",
                    "year": 2020,
                    "direction": "ltr",
                    "copyright": { "licenses": [{ "license": "cc-by-nc" }] },
                    "books_ot": true,
                    "books_nt": true
                }
            }
        }).to_string();

        let rep = probe_open_supply_from_raw(
            root,
            Some(&d43_json),
            "ok",
            Some(&fb_json),
            "ok",
            None,
            "no_offline_snapshot",
        )
        .expect("probe from offline raw fixtures must succeed");

        assert_eq!(
            rep.unique_new_languages_total, 2,
            "ces espejo debe contar 1 sola vez y swe CC-BY-NC queda excluido fail-closed"
        );
        assert_eq!(rep.archaic_hold_replacements_total, 1);
        assert_eq!(rep.strict_0_nc_0_nd_new_tier1, 1, "solo ces CC-BY-SA cuenta en strict T1 (swe CC-BY-NC excluido)");
        assert_eq!(rep.strict_0_nc_0_nd_new_tier2, 1, "zul CC-BY-SA cuenta en strict T2");
        assert_eq!(rep.strict_0_nc_0_nd_new_tier3, 0);
        assert!(rep.top_candidates.iter().any(|c| c.iso639_3 == "ces" && c.replaces_archaic_hold));
        assert!(rep.top_candidates.iter().any(|c| c.iso639_3 == "zul" && c.provider == "fetch_bible"));
        assert!(!rep.top_candidates.iter().any(|c| c.iso639_3 == "swe"), "swe CC-BY-NC debe quedar excluido");
    }
}
