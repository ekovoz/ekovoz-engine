//! Descubridor de catálogos bíblicos abiertos (`Open.Bible` / `Biblica Open JSON`, `D2-ESC`).
//! Aplica compuerta legal SPDX fail-closed (`0 -ND`), filtro `is_living_iso639_3` y verificación tipográfica.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::invariants::typology_catalog::{
    infer_entropy_class_for_iso3_and_script, normalize_declared_iso15924_script,
};
use crate::web_data::corpora_registry::{
    canonical_iso639_3, is_living_iso639_3, is_open_redistributable_spdx,
    load_and_validate_corpora_registry, parse_and_validate_corpora_registry_str,
};
use crate::web_data::ebible_discovery::{
    DiscoveredCorpusCandidate, classify_tier_by_ot_nt, format_queued_toml_block,
    infer_region_id_from_csv_hint, normalize_ebible_spdx_label, script_has_bundled_font,
};

pub const OPENBIBLE_CATALOG_URL: &str = "https://open.bible/api/bibles.json";

#[derive(Debug, Clone, Default)]
pub struct DiscoverOpenBibleOptions {
    pub write_queued: bool,
    pub limit: usize,
    pub tier_filter: Option<u8>,
    pub json_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenBibleDiscoveryReport {
    pub total_items: usize,
    pub rejected_license_or_nd: usize,
    pub rejected_non_living: usize,
    pub rejected_missing_font: usize,
    pub skipped_existing: usize,
    pub accepted: Vec<DiscoveredCorpusCandidate>,
    pub appended_to_registry: usize,
    pub provider_status: String,
}

pub fn classify_openbible_http_status(status_code: u16) -> Result<&'static str, String> {
    if (200..=299).contains(&status_code) {
        Ok("ok")
    } else if matches!(status_code, 403 | 429) {
        Ok("waf_blocked_optional")
    } else {
        Err(format!(
            "HTTP {} consultando {}",
            status_code, OPENBIBLE_CATALOG_URL
        ))
    }
}

pub fn discover_openbible_from_json_str(
    workspace_root: &Path,
    json_raw: &str,
    opts: &DiscoverOpenBibleOptions,
) -> Result<OpenBibleDiscoveryReport, String> {
    let parsed: Value =
        serde_json::from_str(json_raw).map_err(|e| format!("OpenBible JSON inválido: {e}"))?;
    let items_arr = parsed
        .as_array()
        .or_else(|| parsed.get("bibles").and_then(|v| v.as_array()))
        .or_else(|| parsed.get("data").and_then(|v| v.as_array()))
        .ok_or_else(|| "OpenBible JSON sin array de biblias".to_string())?;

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
    let existing_isos: BTreeSet<String> = existing
        .corpus
        .iter()
        .map(|e| {
            canonical_iso639_3(if e.iso639_3.trim().is_empty() {
                &e.lang_code
            } else {
                &e.iso639_3
            })
        })
        .collect();

    let fonts_dir = workspace_root.join("packs/fonts");
    let mut report = OpenBibleDiscoveryReport {
        provider_status: "ok".to_string(),
        ..Default::default()
    };
    let mut best_by_iso: BTreeMap<String, DiscoveredCorpusCandidate> = BTreeMap::new();

    for item in items_arr {
        report.total_items += 1;
        let raw_lang = item
            .get("iso639_3")
            .or_else(|| item.get("language"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let source_id = item
            .get("usfm_zip_url")
            .or_else(|| item.get("id"))
            .or_else(|| item.get("slug"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if raw_lang.is_empty() || source_id.is_empty() {
            continue;
        }
        let iso639_3 = canonical_iso639_3(raw_lang);
        if !is_living_iso639_3(&iso639_3) {
            report.rejected_non_living += 1;
            continue;
        }
        let raw_script = item
            .get("script")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Latn");
        let script = normalize_declared_iso15924_script(raw_script)
            .unwrap_or("Zzzz")
            .to_string();
        let lang_code = if iso639_3 == "cmn" {
            if script.eq_ignore_ascii_case("hant") {
                "zh-Hant".to_string()
            } else {
                "zh-Hans".to_string()
            }
        } else {
            iso639_3.clone()
        };
        if existing_langs.contains(&lang_code.to_ascii_lowercase())
            || existing_ids.contains(&source_id.to_ascii_lowercase())
            || existing_isos.contains(&iso639_3)
        {
            report.skipped_existing += 1;
            continue;
        }
        let raw_lic = item
            .get("license")
            .or_else(|| item.get("spdx"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let Some(spdx_label) = normalize_ebible_spdx_label("true", raw_lic) else {
            report.rejected_license_or_nd += 1;
            continue;
        };
        if !is_open_redistributable_spdx(spdx_label) {
            report.rejected_license_or_nd += 1;
            continue;
        }
        let ot_books = item.get("ot_books").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
        let nt_books = item.get("nt_books").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
        let Some(tier) = classify_tier_by_ot_nt(ot_books.min(39), nt_books.min(27)) else {
            continue;
        };
        if !script_has_bundled_font(&script, &fonts_dir) {
            report.rejected_missing_font += 1;
            continue;
        }
        let explicit_usfm_url = item
            .get("usfm_zip_url")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|u| u.starts_with("https://") || u.starts_with("http://"));
        let Some(verified_usfm_url) = explicit_usfm_url else {
            continue;
        };
        let cand = DiscoveredCorpusCandidate {
            lang_code: lang_code.clone(),
            iso639_3: iso639_3.clone(),
            ebible_id: verified_usfm_url.to_string(),
            source_provider: "openbible".to_string(),
            tier,
            ot_books: ot_books.min(39),
            nt_books: nt_books.min(27),
            expected_books: ot_books.min(39).saturating_add(nt_books.min(27)),
            spdx_license: spdx_label.to_string(),
            translation_name: item
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string(),
            publication_year: item.get("year").and_then(|v| v.as_u64()).unwrap_or(0) as u16,
            reading_register: "contemporary".to_string(),
            autonym: crate::web_data::corpora_registry::display_name_for_corpus(
                &lang_code, &iso639_3,
            ),
            macro_region_id: infer_region_id_from_csv_hint(
                item.get("country").and_then(|v| v.as_str()).unwrap_or(""),
            ),
            entropy_class: infer_entropy_class_for_iso3_and_script(&iso639_3, &script).to_string(),
            versification_hint: "eng".to_string(),
            script,
            spdx_proof_url: item
                .get("license_url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string(),
        };
        best_by_iso.entry(iso639_3).or_insert(cand);
    }

    let mut sorted: Vec<DiscoveredCorpusCandidate> = best_by_iso
        .into_values()
        .filter(|c| opts.tier_filter.is_none_or(|tf| c.tier == tf))
        .collect();
    sorted.sort_by(|a, b| a.tier.cmp(&b.tier).then_with(|| a.lang_code.cmp(&b.lang_code)));
    if opts.limit > 0 && sorted.len() > opts.limit {
        sorted.truncate(opts.limit);
    }
    report.accepted = sorted;
    Ok(report)
}

pub fn verify_openbible_snapshot_sha256_if_configured(
    workspace_root: &Path,
    raw: &str,
) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let cfg_path = workspace_root.join("obras/biblia/indices/external_open_sources.toml");
    let Ok(cfg_raw) = fs::read_to_string(&cfg_path) else {
        return Ok(());
    };
    let Ok(doc) = cfg_raw.parse::<toml::Value>() else {
        return Ok(());
    };
    let expected = doc
        .get("providers")
        .and_then(|v| v.get("open_bible_offline_snapshot"))
        .and_then(|v| v.get("sha256_optional"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    if expected.is_empty() {
        return Ok(());
    }
    let got = format!("{:x}", Sha256::digest(raw.as_bytes()));
    if !got.eq_ignore_ascii_case(expected) {
        return Err(format!(
            "SHA-256 mismatch en openbible_snapshot.json (esperado {}, obtenido {})",
            expected, got
        ));
    }
    Ok(())
}

pub fn run_discover_openbible(
    workspace_root: &Path,
    opts: &DiscoverOpenBibleOptions,
) -> Result<OpenBibleDiscoveryReport, String> {
    let json_raw = if let Some(jp) = &opts.json_path {
        let raw = fs::read_to_string(jp)
            .map_err(|e| format!("Error leyendo OpenBible JSON {}: {e}", jp.display()))?;
        verify_openbible_snapshot_sha256_if_configured(workspace_root, &raw)?;
        raw
    } else {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .user_agent("Ekovoz-Sovereign-Discovery/2.0 (+https://ekovoz.github.io)")
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client
            .get(OPENBIBLE_CATALOG_URL)
            .header("Accept", "application/json")
            .send()
            .map_err(|e| format!("Error consultando OpenBible {}: {e}", OPENBIBLE_CATALOG_URL))?;
        let status_label = classify_openbible_http_status(resp.status().as_u16())?;
        if status_label == "waf_blocked_optional" {
            eprintln!(
                "  [INFO openbible] HTTP {} (WAF bloqueado opcional en {}): degradado limpio sin abortar.",
                resp.status(),
                OPENBIBLE_CATALOG_URL
            );
            return Ok(OpenBibleDiscoveryReport {
                provider_status: status_label.to_string(),
                ..Default::default()
            });
        }
        resp.text().map_err(|e| e.to_string())?
    };

    let mut report = discover_openbible_from_json_str(workspace_root, &json_raw, opts)?;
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
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_esc03_discover_openbible_rejects_nd_and_accepts_cc_by_sa() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia")).unwrap();
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            concat!(
                "schema_version = \"2.0.0\"\n\n",
                "[[corpus]]\nlang_code=\"es\"\niso639_3=\"spa\"\nebible_id=\"es-rv1909-sxxi\"\n",
                "source_provider=\"local\"\ntier=1\not_books=39\nnt_books=27\nexpected_books=66\n",
                "script=\"Latn\"\nspdx_license=\"PD\"\nmacro_region_id=1\nentropy_class=\"IndoEuropeanAlphabetic\"\nversification_hint=\"eng\"\nstatus=\"active\"\n",
                "[[corpus]]\nlang_code=\"sw\"\niso639_3=\"swh\"\nebible_id=\"swh1\"\n",
                "source_provider=\"ebible\"\ntier=1\not_books=39\nnt_books=27\nexpected_books=66\n",
                "script=\"Latn\"\nspdx_license=\"CC-BY-SA-4.0\"\nmacro_region_id=5\nentropy_class=\"IndoEuropeanAlphabetic\"\nversification_hint=\"eng\"\nstatus=\"active\"\n",
            ),
        )
        .unwrap();
        let fixture = serde_json::json!({
            "bibles": [
                { "iso639_3": "pol", "id": "pol-nd", "license": "CC-BY-ND-4.0", "ot_books": 39, "nt_books": 27, "script": "Latn" },
                { "iso639_3": "epo", "id": "epo-pd", "license": "PD", "ot_books": 39, "nt_books": 27, "script": "Latn" },
                { "iso639_3": "swh", "id": "sw-open-2024", "license": "CC-BY-SA-4.0", "ot_books": 39, "nt_books": 27, "script": "Latn", "year": 2024 },
                { "iso639_3": "zul", "id": "zul-no-url", "license": "CC-BY-SA-4.0", "ot_books": 0, "nt_books": 27, "script": "Latn" },
                { "iso639_3": "ces", "id": "ces-open", "usfm_zip_url": "https://example.org/ces_usfm.zip", "license": "CC-BY-SA-4.0", "ot_books": 39, "nt_books": 27, "script": "Latn", "year": 2023 }
            ]
        });
        let rep = discover_openbible_from_json_str(
            root,
            &serde_json::to_string(&fixture).unwrap(),
            &DiscoverOpenBibleOptions::default(),
        )
        .unwrap();
        assert_eq!(rep.rejected_license_or_nd, 1);
        assert_eq!(rep.rejected_non_living, 1);
        assert_eq!(rep.skipped_existing, 1); // swh == sw active
        assert_eq!(rep.accepted.len(), 1, "zul sin usfm_zip_url debe descartarse y ces con URL aceptarse");
        assert_eq!(rep.accepted[0].ebible_id, "https://example.org/ces_usfm.zip");
        assert_eq!(rep.provider_status, "ok");
    }

    #[test]
    fn test_hrv2_12_openbible_degrades_gracefully_on_403_waf() {
        assert_eq!(classify_openbible_http_status(200).unwrap(), "ok");
        assert_eq!(
            classify_openbible_http_status(403).unwrap(),
            "waf_blocked_optional"
        );
        assert_eq!(
            classify_openbible_http_status(429).unwrap(),
            "waf_blocked_optional"
        );
        assert!(classify_openbible_http_status(503).is_err());
    }
}
