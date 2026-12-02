//! Descubridor abierto `Fetch.Bible` (`gracious-tech/fetch`, `D11-RC`, `ARB-EKOVOZ-172`, `SLICE-EKO-RC3-16`).
//! Aplica filtro de derechos de 5 ejes `MetaRestrictions` (`forbid_derivatives !== true && !forbid_other`),
//! año efectivo de revisión (`source.updated` + copyright) y exclusión estricta de libros `partial[]`
//! antes de clasificar Tier 1 (`39 AT + 27 NT`) o Tier 2 (`27 NT`) / Tier 3 (`>= 1`).

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::invariants::typology_catalog::{
    infer_entropy_class_for_iso3_and_script, normalize_declared_iso15924_script,
};
use crate::web_data::corpora_registry::{
    canonical_iso639_3, is_living_iso639_3, load_and_validate_corpora_registry,
    parse_and_validate_corpora_registry_str,
};
use crate::web_data::ebible_discovery::{
    DiscoveredCorpusCandidate, classify_tier_by_ot_nt, format_queued_toml_block,
    script_has_bundled_font,
};
use crate::web_data::spdx_and_era_gate::classify_readability_band;

pub const FETCH_BIBLE_MANIFEST_URL: &str = "https://v1.fetch.bible/bibles/manifest.json";

#[derive(Debug, Clone, Default)]
pub struct DiscoverFetchBibleOptions {
    pub write_queued: bool,
    pub limit: usize,
    pub tier_filter: Option<u8>,
    pub json_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchBibleDiscoveryReport {
    pub total_items: usize,
    pub rejected_license_or_nd: usize,
    pub rejected_non_living: usize,
    pub rejected_missing_font: usize,
    pub skipped_existing: usize,
    pub accepted: Vec<DiscoveredCorpusCandidate>,
    pub appended_to_registry: usize,
    pub provider_status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RestrictionOutcome {
    OpenAllowed,
    RejectedNdOrOther,
}

fn evaluate_fetch_meta_restrictions(item: &Value, licenses_map: Option<&Value>) -> (RestrictionOutcome, String) {
    let custom_r = item.get("copyright").and_then(|c| c.get("restrictions"));
    let lic_id = item
        .get("copyright")
        .and_then(|c| c.get("licenses"))
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|l| l.get("license").or_else(|| l.get("id")).or(Some(l)))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let lic_low = lic_id.to_ascii_lowercase();

    // Evaluar 5 ejes MetaRestrictions explícitos (item.copyright.restrictions o licenses_map[lic_id].restrictions)
    let resolved_r = custom_r.or_else(|| {
        licenses_map
            .and_then(|m| m.get(lic_id).or_else(|| m.get(&lic_low)))
            .and_then(|l| l.get("restrictions"))
    });
    if let Some(r) = resolved_r {
        let forbid_deriv_true = r
            .get("forbid_derivatives")
            .and_then(|v| v.as_bool())
            == Some(true);
        let forbid_other = r.get("forbid_other").and_then(|v| v.as_bool()) == Some(true);
        let forbid_limitless = r.get("forbid_limitless").and_then(|v| v.as_bool()) == Some(true);
        if forbid_deriv_true || forbid_other || forbid_limitless {
            return (RestrictionOutcome::RejectedNdOrOther, lic_id.to_string());
        }
        let share_alike = r.get("forbid_derivatives").and_then(|v| v.as_str()) == Some("same-license");
        let attr = r.get("forbid_attributionless").and_then(|v| v.as_bool()) == Some(true);
        let nc = r.get("forbid_commercial").and_then(|v| v.as_bool()) == Some(true);
        let spdx = match (attr, share_alike, nc) {
            (false, false, false) => "PD",
            (true, true, false) => "CC-BY-SA-4.0",
            (true, false, false) => "CC-BY-4.0",
            (true, true, true) => "CC-BY-NC-SA-4.0",
            (true, false, true) => "CC-BY-NC-4.0",
            (false, true, _) => "CC-BY-SA-4.0",
            _ => "CC-BY-4.0",
        };
        return (RestrictionOutcome::OpenAllowed, spdx.to_string());
    }

    if lic_low.contains("-nd") || lic_low.contains("noderiv") || lic_low == "custom" || lic_low.is_empty() {
        return (RestrictionOutcome::RejectedNdOrOther, lic_id.to_string());
    }
    let spdx = if lic_low == "public" || lic_low == "pd" || lic_low == "cc0" {
        "PD"
    } else if lic_low.contains("cc-by-sa") {
        "CC-BY-SA-4.0"
    } else if lic_low.contains("cc-by-nc-sa") {
        "CC-BY-NC-SA-4.0"
    } else if lic_low.contains("cc-by-nc") {
        "CC-BY-NC-4.0"
    } else if lic_low.contains("cc-by") {
        "CC-BY-4.0"
    } else {
        return (RestrictionOutcome::RejectedNdOrOther, lic_id.to_string());
    };
    (RestrictionOutcome::OpenAllowed, spdx.to_string())
}

fn effective_revision_year(item: &Value) -> Option<u16> {
    let base_year = item
        .get("year")
        .and_then(|v| v.as_u64())
        .map(|y| y as u16)
        .filter(|&y| (1450..=2100).contains(&y));
    let updated_year = item
        .get("source")
        .and_then(|s| s.get("updated"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.get(0..4))
        .and_then(|y| y.parse::<u16>().ok())
        .filter(|&y| (1900..=2100).contains(&y));
    match (base_year, updated_year) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

fn is_nt_usfm_book(code: &str) -> bool {
    matches!(
        code.trim().to_ascii_uppercase().as_str(),
        "MAT" | "MRK" | "LUK" | "JHN" | "ACT" | "ROM" | "1CO" | "2CO" | "GAL" | "EPH" | "PHP"
            | "COL" | "1TH" | "2TH" | "1TI" | "2TI" | "TIT" | "PHM" | "HEB" | "JAS" | "1PE"
            | "2PE" | "1JN" | "2JN" | "3JN" | "JUD" | "REV"
    )
}

fn count_complete_ot_nt_excluding_partial(item: &Value) -> (u16, u16) {
    let partial: BTreeSet<String> = item
        .get("partial")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.trim().to_ascii_uppercase()))
                .collect()
        })
        .unwrap_or_default();

    if let Some(books_obj) = item.get("books").and_then(|v| v.as_object()) {
        let mut ot = 0u16;
        let mut nt = 0u16;
        for bk in books_obj.keys() {
            let norm = bk.trim().to_ascii_uppercase();
            if partial.contains(&norm) {
                continue;
            }
            if is_nt_usfm_book(&norm) {
                nt += 1;
            } else {
                ot += 1;
            }
        }
        return (ot.min(39), nt.min(27));
    }

    let mut ot = match item.get("books_ot") {
        Some(Value::Bool(true)) => 39u16,
        Some(Value::Array(arr)) => arr.len().min(39) as u16,
        _ => item.get("ot_books").and_then(|v| v.as_u64()).unwrap_or(0) as u16,
    };
    let mut nt = match item.get("books_nt") {
        Some(Value::Bool(true)) => 27u16,
        Some(Value::Array(arr)) => arr.len().min(27) as u16,
        _ => item.get("nt_books").and_then(|v| v.as_u64()).unwrap_or(0) as u16,
    };
    for p in &partial {
        if is_nt_usfm_book(p) {
            nt = nt.saturating_sub(1);
        } else {
            ot = ot.saturating_sub(1);
        }
    }
    (ot.min(39), nt.min(27))
}

pub fn discover_fetch_bible_from_json_str(
    workspace_root: &Path,
    json_raw: &str,
    opts: &DiscoverFetchBibleOptions,
) -> Result<FetchBibleDiscoveryReport, String> {
    let parsed: Value = serde_json::from_str(json_raw)
        .map_err(|e| format!("Fetch.Bible manifest JSON inválido: {e}"))?;
    let licenses_map = parsed.get("licenses");
    let languages_map = parsed.get("languages");
    let lang2to3_map = parsed.get("language2to3").and_then(|v| v.as_object());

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
    let mut report = FetchBibleDiscoveryReport {
        provider_status: "ok".to_string(),
        ..Default::default()
    };
    let mut best_by_iso: BTreeMap<String, DiscoveredCorpusCandidate> = BTreeMap::new();

    let bibles_iter: Vec<(String, &Value)> = if let Some(obj) = parsed
        .get("translations")
        .or_else(|| parsed.get("bibles"))
        .and_then(|v| v.as_object())
    {
        obj.iter().map(|(k, v)| (k.clone(), v)).collect()
    } else if let Some(arr) = parsed.as_array() {
        arr.iter()
            .enumerate()
            .map(|(i, v)| (v.get("id").and_then(|x| x.as_str()).unwrap_or(&format!("fb-{i}")).to_string(), v))
            .collect()
    } else {
        return Err("Fetch.Bible JSON sin mapa 'translations' ni 'bibles'".to_string());
    };

    for (bib_id, item) in bibles_iter {
        report.total_items += 1;
        let raw_lang = item
            .get("language")
            .or_else(|| item.get("iso639_3"))
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| bib_id.split('_').next().unwrap_or(""))
            .trim();
        let mapped_lang = lang2to3_map
            .and_then(|m| m.get(raw_lang))
            .and_then(|v| v.as_str())
            .unwrap_or(raw_lang);
        if mapped_lang.is_empty() {
            continue;
        }
        let iso639_3 = canonical_iso639_3(mapped_lang);
        if !is_living_iso639_3(&iso639_3) {
            report.rejected_non_living += 1;
            continue;
        }

        let dir_hint = item
            .get("direction")
            .or_else(|| languages_map.and_then(|m| m.get(raw_lang)).and_then(|l| l.get("direction")))
            .and_then(|v| v.as_str())
            .unwrap_or("ltr");
        let raw_script = item
            .get("script")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(if dir_hint.eq_ignore_ascii_case("rtl") {
                "Arab"
            } else {
                "Latn"
            });
        let script = normalize_declared_iso15924_script(raw_script)
            .unwrap_or("Latn")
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
            || existing_ids.contains(&bib_id.to_ascii_lowercase())
            || existing_isos.contains(&iso639_3)
        {
            report.skipped_existing += 1;
            continue;
        }

        let (lic_outcome, spdx_label) = evaluate_fetch_meta_restrictions(item, licenses_map);
        if lic_outcome == RestrictionOutcome::RejectedNdOrOther {
            report.rejected_license_or_nd += 1;
            continue;
        }

        let (ot_books, nt_books) = count_complete_ot_nt_excluding_partial(item);
        let Some(tier) = classify_tier_by_ot_nt(ot_books, nt_books) else {
            continue;
        };
        if !script_has_bundled_font(&script, &fonts_dir) {
            report.rejected_missing_font += 1;
            continue;
        }

        let rev_year = effective_revision_year(item);
        let band = classify_readability_band(&lang_code, &bib_id, rev_year);
        if band.reading_register() == "archaic_hold" {
            continue;
        }

        let title = item
            .get("name")
            .and_then(|n| n.get("english").or_else(|| n.get("local")).or(Some(n)))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let cand = DiscoveredCorpusCandidate {
            lang_code: lang_code.clone(),
            iso639_3: iso639_3.clone(),
            ebible_id: bib_id.clone(),
            source_provider: "fetch_bible".to_string(),
            tier,
            ot_books,
            nt_books,
            expected_books: ot_books.saturating_add(nt_books),
            spdx_license: spdx_label,
            spdx_proof_url: FETCH_BIBLE_MANIFEST_URL.to_string(),
            translation_name: title,
            publication_year: rev_year.unwrap_or(2020),
            reading_register: band.reading_register().to_string(),
            autonym: item
                .get("name")
                .and_then(|n| n.get("local"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .unwrap_or_else(|| {
                    crate::web_data::corpora_registry::display_name_for_corpus(&lang_code, &iso639_3)
                }),
            macro_region_id: 1,
            entropy_class: infer_entropy_class_for_iso3_and_script(&iso639_3, &script).to_string(),
            versification_hint: "eng".to_string(),
            script,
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

pub fn run_discover_fetch_bible(
    workspace_root: &Path,
    opts: &DiscoverFetchBibleOptions,
) -> Result<FetchBibleDiscoveryReport, String> {
    let json_raw = if let Some(jp) = &opts.json_path {
        fs::read_to_string(jp)
            .map_err(|e| format!("Error leyendo Fetch.Bible JSON {}: {e}", jp.display()))?
    } else {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .user_agent("Ekovoz-Sovereign-Discovery/2.0 (+https://ekovoz.github.io)")
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client
            .get(FETCH_BIBLE_MANIFEST_URL)
            .header("Accept", "application/json")
            .send()
            .map_err(|e| format!("Fetch.Bible error HTTP: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!(
                "Fetch.Bible HTTP {} en {}",
                resp.status(),
                FETCH_BIBLE_MANIFEST_URL
            ));
        }
        resp.text().map_err(|e| e.to_string())?
    };

    let mut report = discover_fetch_bible_from_json_str(workspace_root, &json_raw, opts)?;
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
    fn test_b1_rc_fetch_bible_meta_restrictions_revision_year_and_partial_exclusion() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia")).unwrap();
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            "schema_version = \"2.0.0\"\n\n[[corpus]]\nlang_code=\"es\"\niso639_3=\"spa\"\nebible_id=\"es-seed\"\nsource_provider=\"local\"\ntier=1\not_books=39\nnt_books=27\nexpected_books=66\nscript=\"Latn\"\nspdx_license=\"PD\"\nmacro_region_id=1\nentropy_class=\"IndoEuropeanAlphabetic\"\nversification_hint=\"eng\"\nstatus=\"active\"\n",
        )
        .unwrap();

        let manifest = serde_json::json!({
            "licenses": {
                "cc-by-sa": { "restrictions": { "forbid_commercial": false, "forbid_derivatives": "same-license", "forbid_attributionless": true, "forbid_limitless": false, "forbid_other": false } },
                "nd-lock": { "restrictions": { "forbid_derivatives": true } }
            },
            "bibles": {
                "pol_open": {
                    "language": "pol",
                    "name": { "local": "Polska Open", "english": "Polish Open" },
                    "year": 1975,
                    "source": { "updated": "2023-05-01" },
                    "copyright": { "licenses": ["cc-by-sa"] },
                    "ot_books": 39,
                    "nt_books": 27,
                    "script": "Latn"
                },
                "ita_partial": {
                    "language": "ita",
                    "name": { "english": "Italian Partial NT" },
                    "year": 2018,
                    "copyright": { "licenses": ["cc-by-sa"] },
                    "ot_books": 0,
                    "nt_books": 27,
                    "partial": ["REV"],
                    "script": "Latn"
                },
                "fra_nd": {
                    "language": "fra",
                    "year": 2021,
                    "copyright": { "licenses": ["nd-lock"] },
                    "ot_books": 39,
                    "nt_books": 27,
                    "script": "Latn"
                }
            }
        });

        let rep = discover_fetch_bible_from_json_str(
            root,
            &manifest.to_string(),
            &DiscoverFetchBibleOptions::default(),
        )
        .unwrap();
        assert_eq!(rep.rejected_license_or_nd, 1, "fra_nd debe rechazarse por forbid_derivatives=true");
        let pol = rep.accepted.iter().find(|c| c.lang_code == "pol").expect("pol aceptado");
        assert_eq!(pol.tier, 1);
        assert_eq!(pol.publication_year, 2023);
        let ita = rep.accepted.iter().find(|c| c.lang_code == "ita").expect("ita aceptado como T3");
        assert_eq!(ita.nt_books, 26, "partial=['REV'] reduce nt_books 27->26");
        assert_eq!(ita.tier, 3, "NT con libro parcial no debe clasificar como T2 completo");

        // Verificar esquema real `v1.fetch.bible/bibles/manifest.json` (`translations`, `books_ot`, `books_nt`, `language2to3`)
        let live_schema_manifest = serde_json::json!({
            "language2to3": { "zu": "zul" },
            "licenses": {
                "cc-by-sa": { "restrictions": { "forbid_commercial": false, "forbid_derivatives": "same-license", "forbid_attributionless": true, "forbid_limitless": false, "forbid_other": false } },
                "cc-by-nc-nd": { "restrictions": { "forbid_commercial": true, "forbid_derivatives": true } }
            },
            "translations": {
                "zul_open": {
                    "language": "zu",
                    "year": 2025,
                    "direction": "ltr",
                    "copyright": { "licenses": [{ "license": "cc-by-sa" }] },
                    "books_ot": [],
                    "books_nt": true
                },
                "aai_wbt": {
                    "year": 2009,
                    "direction": "ltr",
                    "copyright": { "licenses": [{ "license": "cc-by-nc-nd" }] },
                    "books_ot": [],
                    "books_nt": true
                }
            }
        });
        let rep_live = discover_fetch_bible_from_json_str(
            root,
            &live_schema_manifest.to_string(),
            &DiscoverFetchBibleOptions::default(),
        )
        .unwrap();
        assert_eq!(rep_live.rejected_license_or_nd, 1);
        assert_eq!(rep_live.accepted.len(), 1);
        assert_eq!(rep_live.accepted[0].iso639_3, "zul");
        assert_eq!(rep_live.accepted[0].tier, 2);
        assert_eq!(rep_live.accepted[0].source_provider, "fetch_bible");
    }
}
