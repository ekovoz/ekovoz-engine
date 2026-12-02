//! Descubridor automático de catálogos bíblicos abiertos (`eBible.org/Scriptures/translations.csv`, `D3-SCALE`).
//! Aplica compuerta legal SPDX fail-closed (`0` `-ND`), verificación tipográfica de escritura (`ISO 15924` vs `packs/fonts/`),
//! clasificación automática Tier 1/2/3 y generación idempotente de bloques `status = "queued"` en `corpora_registry.toml`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::web_data::corpora_registry::{
    canonical_iso639_3, is_living_iso639_3, is_open_redistributable_spdx,
    load_and_validate_corpora_registry,
};

pub const EBIBLE_TRANSLATIONS_CSV_URL: &str = "https://ebible.org/Scriptures/translations.csv";

#[derive(Debug, Clone)]
pub struct DiscoverOptions {
    pub write_queued: bool,
    pub limit: usize,
    pub tier_filter: Option<u8>,
    pub csv_path: Option<PathBuf>,
    pub verify_copr: bool,
    pub max_copr_fetch: usize,
}

impl Default for DiscoverOptions {
    fn default() -> Self {
        Self {
            write_queued: false,
            limit: 40,
            tier_filter: None,
            csv_path: None,
            verify_copr: false,
            max_copr_fetch: 80,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscoveredCorpusCandidate {
    pub lang_code: String,
    pub iso639_3: String,
    pub ebible_id: String,
    pub source_provider: String,
    pub tier: u8,
    pub ot_books: u16,
    pub nt_books: u16,
    pub expected_books: u16,
    pub spdx_license: String,
    pub spdx_proof_url: String,
    pub translation_name: String,
    pub publication_year: u16,
    pub reading_register: String,
    pub autonym: String,
    pub macro_region_id: u8,
    pub entropy_class: String,
    pub versification_hint: String,
    pub script: String,
}

fn best_edition_score(cand: &DiscoveredCorpusCandidate) -> (u8, i32, u8, u16) {
    let reg_rank = match cand.reading_register.as_str() {
        "contemporary" => 3,
        "mid_century" => 2,
        "archaic_hold" => 0,
        _ => 1,
    };
    let id_lc = cand.ebible_id.to_ascii_lowercase();
    let title_lc = cand.translation_name.to_ascii_lowercase();
    let mut name_bonus = 0i32;
    if id_lc.ends_with("bsb")
        || id_lc.ends_with("fb")
        || id_lc.contains("nav")
        || id_lc.contains("cbs")
        || id_lc.contains("cbt")
        || id_lc.contains("opcb")
        || id_lc.contains("onbv")
        || id_lc.contains("onspc")
        || title_lc.contains("biblica")
        || title_lc.contains("contemporary")
        || title_lc.contains("freedom")
    {
        name_bonus += 10;
    }
    if id_lc.contains("kjv")
        || id_lc.contains("1613")
        || id_lc.contains("1871")
        || id_lc.contains("1912")
        || id_lc.contains("1924")
        || id_lc.ends_with("syn")
    {
        name_bonus -= 10;
    }
    (
        reg_rank,
        name_bonus + cand.publication_year as i32,
        u8::MAX.saturating_sub(cand.tier),
        cand.expected_books,
    )
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct OpenUniverseSnapshot {
    pub schema_version: String,
    pub source: String,
    pub open_0_nd_tier1: usize,
    pub open_0_nd_tier2: usize,
    pub open_0_nd_tier3: usize,
    pub open_0_nd_total: usize,
    pub newly_discovered_tier1: usize,
    pub newly_discovered_tier2: usize,
    pub newly_discovered_tier3: usize,
    pub rejected_license_or_nd: usize,
    pub rejected_non_living: usize,
    pub rejected_missing_font: usize,
    #[serde(default)]
    pub redistributable_total: usize,
    #[serde(default)]
    pub copr_audited_count: usize,
    #[serde(default)]
    pub copr_audit_coverage_pct: f64,
    pub missing_fonts_by_script: BTreeMap<String, usize>,
    #[serde(default)]
    pub providers_breakdown: BTreeMap<String, usize>,
    #[serde(default)]
    pub openbible_status: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscoveryReport {
    pub total_rows: usize,
    pub rejected_license_or_nd: usize,
    pub rejected_non_living: usize,
    pub rejected_missing_font: usize,
    pub skipped_existing: usize,
    pub accepted: Vec<DiscoveredCorpusCandidate>,
    pub tier_upgrade_candidates: Vec<crate::web_data::ebible_tier_upgrades::TierUpgradeCandidate>,
    pub appended_to_registry: usize,
    pub universe_snapshot: OpenUniverseSnapshot,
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

/// Parsea líneas CSV RFC 4180 tolerando campos entrecomillados con comas y escapes `""`.
pub fn parse_csv_row(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    let _ = chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(ch);
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == ',' {
            fields.push(cur.trim().to_string());
            cur.clear();
        } else if ch != '\r' {
            cur.push(ch);
        }
    }
    fields.push(cur.trim().to_string());
    fields
}

/// Normaliza el campo de derechos/licencia de `eBible.org` hacia un identificador SPDX permitido (`fail-closed`).
pub fn normalize_ebible_spdx_label(
    redistributable: &str,
    copyright_or_license: &str,
) -> Option<&'static str> {
    let redis = redistributable.trim().to_ascii_lowercase();
    if !matches!(redis.as_str(), "true" | "1" | "yes" | "y") {
        return None;
    }
    let up = copyright_or_license.trim().to_ascii_uppercase();
    if up.is_empty()
        || up.contains("-ND")
        || up.contains("NODERIVS")
        || up.contains("NO DERIV")
        || up.contains("ALL RIGHTS RESERVED")
    {
        return None;
    }
    if up.contains("CC0") {
        Some("CC0-1.0")
    } else if up.contains("PUBLIC DOMAIN") || up == "PD" || up.contains("PUBLIC-DOMAIN") {
        Some("PD")
    } else if up.contains("DOOR43") || up.contains("UNFOLDINGWORD") {
        Some("CC-BY-SA-4.0")
    } else if up.contains("BY-SA") && up.contains("3.0") {
        Some("CC-BY-SA-3.0")
    } else if up.contains("BY-SA") {
        Some("CC-BY-SA-4.0")
    } else if up.contains("CC-BY") || up.contains("CC BY") {
        if up.contains("3.0") {
            Some("CC-BY-3.0")
        } else {
            Some("CC-BY-4.0")
        }
    } else {
        None
    }
}

/// Comprueba que la escritura `ISO 15924` (o nombre inglés de script en `translations.csv`)
/// tenga cobertura tipográfica real en `packs/fonts/*.ttf.zst`.
pub fn script_has_bundled_font(script: &str, fonts_dir: &Path) -> bool {
    if script.trim().eq_ignore_ascii_case("Zzzz") {
        return true;
    }
    let candidate_files =
        editorial_typeset::font_closure_zst::canonical_zst_fonts_for_iso15924(script);
    if candidate_files.is_empty() {
        return false;
    }
    if !fonts_dir.is_dir() {
        return true;
    }
    candidate_files
        .iter()
        .any(|fname| fonts_dir.join(fname).is_file())
}

pub(crate) fn infer_region_id_from_csv_hint(region_hint: &str) -> u8 {
    let up = region_hint.trim().to_ascii_uppercase();
    if let Ok(n) = up.parse::<u8>()
        && (1..=12).contains(&n)
    {
        return n;
    }
    if up.contains("MX") || up.contains("PE") || up.contains("BR") || up.contains("CO") || up.contains("GT") {
        1
    } else if up.contains("US") || up.contains("CA") {
        2
    } else if up.contains("FR") || up.contains("DE") || up.contains("IT") || up.contains("ES") || up.contains("GB") {
        3
    } else if up.contains("RU") || up.contains("UA") || up.contains("PL") {
        4
    } else if up.contains("TR") || up.contains("GE") || up.contains("AM") {
        5
    } else if up.contains("SA") || up.contains("IL") || up.contains("IR") {
        6
    } else if up.contains("ET") || up.contains("EG") {
        7
    } else if up.contains("NG") || up.contains("KE") || up.contains("TZ") || up.contains("GH") || up.contains("AFR") {
        8
    } else if up.contains("IN") || up.contains("BD") || up.contains("PK") || up.contains("NP") {
        9
    } else if up.contains("CN") || up.contains("JP") || up.contains("KR") {
        10
    } else if up.contains("PH") || up.contains("ID") || up.contains("VN") || up.contains("TH") {
        11
    } else {
        12
    }
}

pub fn classify_tier_by_ot_nt(ot_books: u16, nt_books: u16) -> Option<u8> {
    if ot_books == 39 && nt_books == 27 {
        Some(1)
    } else if nt_books == 27 && ot_books < 39 {
        Some(2)
    } else if nt_books < 27 && ot_books.saturating_add(nt_books) >= 1 {
        Some(3)
    } else {
        None
    }
}

pub fn write_open_universe_snapshot(
    workspace_root: &Path,
    snapshot: &OpenUniverseSnapshot,
) -> Result<PathBuf, String> {
    let build_dir = workspace_root.join("obras/biblia/build");
    fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
    let path = build_dir.join("open_universe_snapshot.json");
    let json = serde_json::to_string_pretty(snapshot).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn discover_ebible_from_csv_str(
    workspace_root: &Path,
    csv_raw: &str,
    opts: &DiscoverOptions,
) -> Result<DiscoveryReport, String> {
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
    let mut existing_active_low: BTreeMap<String, (u8, String)> = BTreeMap::new();
    let mut archaic_hold_ids: BTreeSet<String> = BTreeSet::new();
    let mut existing_tier_counts = [0usize; 4];
    for e in &existing.corpus {
        let iso = canonical_iso639_3(if e.iso639_3.trim().is_empty() {
            &e.lang_code
        } else {
            &e.iso639_3
        });
        existing_iso_keys.insert((iso.clone(), cjk_variant_key(&iso, &e.script)));
        if e.reading_register.trim() == "archaic_hold" {
            archaic_hold_ids.insert(e.ebible_id.trim().to_ascii_lowercase());
        }
        if e.status.trim() == "active" && matches!(e.tier, 2 | 3) {
            existing_active_low.insert(iso.clone(), (e.tier, e.ebible_id.trim().to_string()));
        }
        if matches!(e.status.as_str(), "active" | "queued") && (1..=3).contains(&e.tier) {
            existing_tier_counts[e.tier as usize] += 1;
        }
    }

    let mut lines = csv_raw
        .trim_start_matches('\u{FEFF}')
        .lines()
        .filter(|l| !l.trim().is_empty());
    let header_line = lines
        .next()
        .ok_or_else(|| "eBible CSV vacío: falta cabecera".to_string())?
        .trim_start_matches('\u{FEFF}');
    let headers: Vec<String> = parse_csv_row(header_line)
        .into_iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();
    let col_idx = |candidates: &[&str]| -> Option<usize> {
        candidates
            .iter()
            .find_map(|c| headers.iter().position(|h| h == &c.to_ascii_lowercase()))
    };

    let idx_lang = col_idx(&["languagecode", "lang", "iso639_3"])
        .ok_or_else(|| "eBible CSV sin columna languageCode".to_string())?;
    let idx_id = col_idx(&["translationid", "ebible_id", "id"])
        .ok_or_else(|| "eBible CSV sin columna translationId".to_string())?;
    let idx_redis = col_idx(&["redistributable"]);
    let idx_copy = col_idx(&["copyright", "license", "licence", "spdx"]);
    let idx_ot = col_idx(&["otbooks"]);
    let idx_nt = col_idx(&["ntbooks"]);
    let idx_books = col_idx(&["books", "expected_books"]);
    let idx_script = col_idx(&["script"]);
    let idx_country = col_idx(&["countrycode", "country", "region"]);
    let idx_dialect = col_idx(&["dialect", "shorttitle", "title", "englishdescription"]);
    let idx_vernacular = col_idx(&["vernaculartitle", "shorttitle", "title"]);
    let idx_eng_name = col_idx(&["languagenameinenglish", "englishdescription", "shorttitle"]);

    let fonts_dir = workspace_root.join("packs/fonts");
    let mut report = DiscoveryReport::default();
    let mut best_by_iso: BTreeMap<(String, String), DiscoveredCorpusCandidate> = BTreeMap::new();
    let mut missing_fonts_by_script: BTreeMap<String, usize> = BTreeMap::new();
    let mut copr_index = crate::web_data::spdx_and_era_gate::load_copr_index(workspace_root);
    let mut copr_index_dirty = false;
    let mut redistributable_total: usize = 0;
    let mut copr_audited_count: usize = 0;
    let mut net_fetches: usize = 0;

    // D9-HRV: ordenar filas por población L1 descendente antes de consumir cuota `--max-copr`.
    let mut prioritized_lines: Vec<(u64, &str)> = lines
        .map(|ln| {
            let cols = parse_csv_row(ln);
            let l1 = if cols.len() > idx_lang {
                let raw_l = cols[idx_lang].trim();
                let iso3 = canonical_iso639_3(raw_l);
                editorial_core::polyglot::population_hrv::l1_speakers_for_lang(raw_l, &iso3)
            } else {
                0
            };
            (l1, ln)
        })
        .collect();
    prioritized_lines.sort_by(|a, b| b.0.cmp(&a.0));

    for (_l1_est, line) in prioritized_lines {
        let cols = parse_csv_row(line);
        if cols.len() <= idx_lang.max(idx_id) {
            continue;
        }
        report.total_rows += 1;
        let raw_lang = cols[idx_lang].trim().to_string();
        let ebible_id = cols[idx_id].trim().to_string();
        if raw_lang.is_empty() || ebible_id.is_empty() {
            continue;
        }
        let iso639_3 = canonical_iso639_3(&raw_lang);
        if !is_living_iso639_3(&iso639_3) {
            report.rejected_non_living += 1;
            continue;
        }

        let raw_script = idx_script
            .and_then(|i| cols.get(i))
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("Zzzz");
        let normalized_script_owned: String =
            if let Some(s) = crate::invariants::typology_catalog::normalize_declared_iso15924_script(raw_script) {
                s.to_string()
            } else if raw_script.len() == 4
                && raw_script.chars().all(|c| c.is_ascii_alphabetic())
                && !raw_script.eq_ignore_ascii_case("zzzz")
                && !raw_script.eq_ignore_ascii_case("zyyy")
            {
                let mut chs = raw_script.chars();
                let first = chs.next().unwrap().to_ascii_uppercase();
                let rest: String = chs.map(|c| c.to_ascii_lowercase()).collect();
                format!("{first}{rest}")
            } else {
                "Zzzz".to_string()
            };
        let normalized_script = normalized_script_owned.as_str();
        let dialect_hint = idx_dialect
            .and_then(|i| cols.get(i))
            .map(|s| s.trim())
            .unwrap_or("");
        let script = if iso639_3 == "cmn" {
            let id_lc_tmp = ebible_id.to_ascii_lowercase();
            if normalized_script.eq_ignore_ascii_case("hant")
                || id_lc_tmp.ends_with("89t")
                || id_lc_tmp.ends_with("cbt")
                || dialect_hint.to_ascii_lowercase().contains("traditional")
            {
                "Hant".to_string()
            } else {
                "Hans".to_string()
            }
        } else {
            normalized_script.to_string()
        };
        let cand_lang_code = if iso639_3 == "cmn" {
            if script == "Hant" {
                "zh-Hant".to_string()
            } else {
                "zh-Hans".to_string()
            }
        } else {
            iso639_3.clone()
        };
        let lang_lc = iso639_3.clone();
        let id_lc = ebible_id.to_ascii_lowercase();
        let dedup_key = (iso639_3.clone(), cjk_variant_key(&iso639_3, &script));

        if existing_langs.contains(&raw_lang.to_ascii_lowercase())
            || existing_langs.contains(&cand_lang_code.to_ascii_lowercase())
            || existing_langs.contains(&lang_lc)
            || existing_ids.contains(&id_lc)
            || existing_iso_keys.contains(&dedup_key)
        {
            report.skipped_existing += 1;
            continue;
        }

        let redis_str = idx_redis
            .and_then(|i| cols.get(i))
            .map(|s| s.as_str())
            .unwrap_or("False");
        let copy_str = idx_copy
            .and_then(|i| cols.get(i))
            .map(|s| s.as_str())
            .unwrap_or("");
        let is_redistributable = matches!(
            redis_str.trim().to_ascii_lowercase().as_str(),
            "true" | "1" | "yes" | "y"
        );
        if !is_redistributable {
            report.rejected_license_or_nd += 1;
            continue;
        }
        let copy_up = copy_str.trim().to_ascii_uppercase();
        if copy_up.contains("-ND")
            || copy_up.contains("NODERIVS")
            || copy_up.contains("NO DERIV")
            || copy_up.contains("ALL RIGHTS RESERVED")
        {
            report.rejected_license_or_nd += 1;
            continue;
        }
        let csv_spdx_opt = normalize_ebible_spdx_label(redis_str, copy_str);
        if csv_spdx_opt.is_some() {
            redistributable_total += 1;
            copr_audited_count += 1;
        } else {
            redistributable_total += 1;
        }

        let (ot_books, nt_books) = if idx_ot.is_some() || idx_nt.is_some() {
            let ot = idx_ot
                .and_then(|i| cols.get(i))
                .and_then(|s| s.trim().parse::<u16>().ok())
                .unwrap_or(0)
                .min(39);
            let nt = idx_nt
                .and_then(|i| cols.get(i))
                .and_then(|s| s.trim().parse::<u16>().ok())
                .unwrap_or(0)
                .min(27);
            (ot, nt)
        } else {
            let total = idx_books
                .and_then(|i| cols.get(i))
                .and_then(|s| s.trim().parse::<u16>().ok())
                .unwrap_or(0);
            if total >= 66 {
                (39, 27)
            } else if total >= 27 {
                (total - 27, 27)
            } else {
                (0, total)
            }
        };
        let Some(tier) = classify_tier_by_ot_nt(ot_books, nt_books) else {
            continue;
        };

        if !script_has_bundled_font(&script, &fonts_dir) {
            report.rejected_missing_font += 1;
            *missing_fonts_by_script.entry(script).or_insert(0) += 1;
            continue;
        }

        let expected_books = ot_books.saturating_add(nt_books);
        let macro_region_id = infer_region_id_from_csv_hint(
            idx_country
                .and_then(|i| cols.get(i))
                .map(|s| s.as_str())
                .unwrap_or(""),
        );
        let vern_title = idx_vernacular
            .and_then(|i| cols.get(i))
            .map(|s| s.trim())
            .unwrap_or("")
            .to_string();
        let eng_title = idx_eng_name
            .and_then(|i| cols.get(i))
            .map(|s| s.trim())
            .unwrap_or("")
            .to_string();
        let translation_name = if !vern_title.is_empty() {
            vern_title
        } else {
            eng_title
        };
        let mut final_spdx = csv_spdx_opt.map(str::to_string).unwrap_or_default();
        let mut proof_url = format!("https://ebible.org/{}/copr.htm", ebible_id);
        let mut pub_year: u16 = 0;
        let mut reading_reg = String::new();
        let copr_cached = copr_index.contains_key(ebible_id.trim())
            || workspace_root
                .join(".cache/ekovoz/copr")
                .join(format!("{}.htm", ebible_id.replace(['/', '\\', ':'], "_")))
                .is_file();
        let allow_net_here = opts.verify_copr
            && !copr_cached
            && (opts.max_copr_fetch == 0 || net_fetches < opts.max_copr_fetch);
        if allow_net_here {
            net_fetches += 1;
        }
        if copr_cached || allow_net_here {
            if let Ok((copr, dirty)) = crate::web_data::spdx_and_era_gate::audit_copr_with_index(
                workspace_root,
                &mut copr_index,
                &ebible_id,
                &cand_lang_code,
                allow_net_here,
            ) {
                if dirty {
                    copr_index_dirty = true;
                }
                if csv_spdx_opt.is_none() {
                    copr_audited_count += 1;
                }
                if !copr.is_open_no_nd() {
                    report.rejected_license_or_nd += 1;
                    continue;
                }
                let mapped_spdx = if copr.spdx.eq_ignore_ascii_case("Public-Domain") {
                    "PD".to_string()
                } else {
                    copr.spdx.clone()
                };
                if !mapped_spdx.is_empty() {
                    final_spdx = mapped_spdx;
                }
                proof_url = copr.proof_url.clone();
                pub_year = copr.inferred_year.unwrap_or(0);
                reading_reg = copr.reading_register.clone();
            } else if final_spdx.is_empty() {
                report.rejected_license_or_nd += 1;
                continue;
            }
        }
        if final_spdx.is_empty() || !is_open_redistributable_spdx(&final_spdx) {
            report.rejected_license_or_nd += 1;
            continue;
        }
        let cand = DiscoveredCorpusCandidate {
            lang_code: cand_lang_code.clone(),
            iso639_3: iso639_3.clone(),
            ebible_id,
            source_provider: "ebible".to_string(),
            tier,
            ot_books,
            nt_books,
            expected_books,
            spdx_license: final_spdx,
            spdx_proof_url: proof_url,
            translation_name,
            publication_year: pub_year,
            reading_register: reading_reg,
            autonym: crate::web_data::corpora_registry::display_name_for_corpus(
                &cand_lang_code,
                &iso639_3,
            ),
            macro_region_id,
            entropy_class: crate::invariants::typology_catalog::infer_entropy_class_for_iso3_and_script(
                &iso639_3, &script,
            )
            .to_string(),
            versification_hint: "eng".to_string(),
            script,
        };
        best_by_iso
            .entry(dedup_key)
            .and_modify(|prev| {
                if best_edition_score(&cand) > best_edition_score(prev) {
                    *prev = cand.clone();
                }
            })
            .or_insert(cand);
    }

    // Snapshot completo del universo abierto ANTES de opts.tier_filter y opts.limit (D3/D8)
    let mut newly_t1 = 0usize;
    let mut newly_t2 = 0usize;
    let mut newly_t3 = 0usize;
    for cand in best_by_iso.values() {
        match cand.tier {
            1 => newly_t1 += 1,
            2 => newly_t2 += 1,
            3 => newly_t3 += 1,
            _ => {}
        }
    }
    let open_t1 = existing_tier_counts[1] + newly_t1;
    let open_t2 = existing_tier_counts[2] + newly_t2;
    let open_t3 = existing_tier_counts[3] + newly_t3;
    if copr_index_dirty {
        let _ = crate::web_data::spdx_and_era_gate::save_copr_index(workspace_root, &copr_index);
    }
    let copr_cov = if redistributable_total == 0 {
        0.0
    } else {
        ((copr_audited_count as f64 / redistributable_total as f64) * 100.0 * 100.0).round() / 100.0
    };
    report.universe_snapshot = OpenUniverseSnapshot {
        schema_version: "1.0.0".to_string(),
        source: "ebible".to_string(),
        open_0_nd_tier1: open_t1,
        open_0_nd_tier2: open_t2,
        open_0_nd_tier3: open_t3,
        open_0_nd_total: open_t1 + open_t2 + open_t3,
        newly_discovered_tier1: newly_t1,
        newly_discovered_tier2: newly_t2,
        newly_discovered_tier3: newly_t3,
        rejected_license_or_nd: report.rejected_license_or_nd,
        rejected_non_living: report.rejected_non_living,
        rejected_missing_font: report.rejected_missing_font,
        redistributable_total,
        copr_audited_count,
        copr_audit_coverage_pct: copr_cov.clamp(0.0, 100.0),
        missing_fonts_by_script,
        providers_breakdown: BTreeMap::from([("ebible".to_string(), newly_t1 + newly_t2 + newly_t3)]),
        openbible_status: String::new(),
    };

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
    report.tier_upgrade_candidates =
        crate::web_data::ebible_tier_upgrades::detect_ebible_tier_upgrades(
            csv_raw,
            &existing_active_low,
            &archaic_hold_ids,
            &copr_index,
        );
    Ok(report)
}

pub fn format_queued_toml_block(c: &DiscoveredCorpusCandidate) -> String {
    let mut extras = String::new();
    if !c.spdx_proof_url.trim().is_empty() {
        extras.push_str(&format!(
            "spdx_proof_url     = \"{}\"\n",
            c.spdx_proof_url.replace('"', "'")
        ));
    }
    if !c.translation_name.trim().is_empty() {
        extras.push_str(&format!(
            "translation_name   = \"{}\"\n",
            c.translation_name.replace('"', "'")
        ));
    }
    if c.publication_year > 0 {
        extras.push_str(&format!("publication_year   = {}\n", c.publication_year));
    }
    if !c.reading_register.trim().is_empty() {
        extras.push_str(&format!(
            "reading_register   = \"{}\"\n",
            c.reading_register.replace('"', "'")
        ));
    }
    if !c.autonym.trim().is_empty() {
        extras.push_str(&format!(
            "autonym            = \"{}\"\n",
            c.autonym.replace('"', "'")
        ));
    }
    format!(
        "\n[[corpus]]\nlang_code          = \"{lang}\"\niso639_3           = \"{iso3}\"\nebible_id          = \"{eid}\"\nsource_provider    = \"{prov}\"\ntier               = {tier}\not_books           = {ot}\nnt_books           = {nt}\nexpected_books     = {books}\nscript             = \"{script}\"\nspdx_license       = \"{spdx}\"\n{extras}macro_region_id    = {region}\nentropy_class      = \"{entropy}\"\nversification_hint = \"{vers}\"\nstatus             = \"queued\"\n",
        lang = c.lang_code,
        iso3 = c.iso639_3,
        eid = c.ebible_id,
        prov = c.source_provider,
        tier = c.tier,
        ot = c.ot_books,
        nt = c.nt_books,
        books = c.expected_books,
        script = c.script,
        spdx = c.spdx_license,
        extras = extras,
        region = c.macro_region_id,
        entropy = c.entropy_class,
        vers = c.versification_hint,
    )
}

pub fn run_discover_ebible(
    workspace_root: &Path,
    opts: &DiscoverOptions,
) -> Result<DiscoveryReport, String> {
    let csv_raw = if let Some(csv_p) = &opts.csv_path {
        fs::read_to_string(csv_p)
            .map_err(|e| format!("Error leyendo CSV {}: {e}", csv_p.display()))?
    } else {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(45))
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client
            .get(EBIBLE_TRANSLATIONS_CSV_URL)
            .send()
            .map_err(|e| format!("Error descargando {}: {e}", EBIBLE_TRANSLATIONS_CSV_URL))?;
        if !resp.status().is_success() {
            return Err(format!(
                "HTTP {} al descargar {}",
                resp.status(),
                EBIBLE_TRANSLATIONS_CSV_URL
            ));
        }
        resp.text().map_err(|e| e.to_string())?
    };

    let mut report = discover_ebible_from_csv_str(workspace_root, &csv_raw, opts)?;
    if !report.tier_upgrade_candidates.is_empty() {
        println!(
            "  [eBible tier upgrades] {} candidatos detectados:",
            report.tier_upgrade_candidates.len()
        );
        for up in report.tier_upgrade_candidates.iter().take(10) {
            println!(
                "    - {} ({}): T{} -> T{} [{} | {}+{} | {} | L1={:.1}M]",
                up.iso639_3,
                up.current_ebible_id,
                up.current_tier,
                up.candidate_tier,
                up.candidate_ebible_id,
                up.ot_books,
                up.nt_books,
                up.spdx_license,
                (up.l1_speakers as f64) / 1_000_000.0
            );
        }
    }
    let _ = write_open_universe_snapshot(workspace_root, &report.universe_snapshot)?;
    if opts.write_queued && !report.accepted.is_empty() {
        let reg_path = workspace_root.join("obras/biblia/corpora_registry.toml");
        let mut reg_raw = fs::read_to_string(&reg_path).map_err(|e| e.to_string())?;
        let mut addition = String::new();
        for cand in &report.accepted {
            addition.push_str(&format_queued_toml_block(cand));
        }
        reg_raw.push_str(&addition);
        crate::web_data::corpora_registry::parse_and_validate_corpora_registry_str(&reg_raw)?;
        fs::write(&reg_path, reg_raw).map_err(|e| e.to_string())?;
        report.appended_to_registry = report.accepted.len();
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discover_ebible_dedupes_iso1_iso3_rejects_epo_lat_and_classifies_nt_tier2() {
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
            ),
        )
        .unwrap();
        let fixture_csv = "\
languageCode,translationId,Redistributable,Copyright,OTbooks,NTbooks,script,countryCode
es,esTestSkip,True,Public Domain,39,27,Latn,ES
spa,spabesDup,True,Public Domain,39,27,Latn,ES
epo,epoArt,True,Public Domain,39,27,Latn,ZZ
lat,latDead,True,Public Domain,39,27,Latn,VA
hbo,hboAnc,True,Public Domain,39,0,Hebr,IL
pol,ndBlocked,True,CC-BY-ND-4.0,39,27,Latn,PL
hun,noRedis,False,CC-BY-4.0,39,27,Latn,HU
fin,noFont,True,CC0,39,27,Xsux,FI
fin,finFull,True,\"Public Domain\",39,27,Latn,FI
amh,amhNearFull,True,CC-BY-SA 4.0,38,27,Latn,ET
khm,khmPortion,True,CC BY 4.0,0,4,Khmr,KH
";
        let report = discover_ebible_from_csv_str(root, fixture_csv, &DiscoverOptions::default())
            .expect("discovery on fixture CSV");
        assert_eq!(report.total_rows, 11);
        assert_eq!(report.skipped_existing, 2); // es + spa
        assert_eq!(report.rejected_non_living, 3); // epo + lat + hbo
        assert_eq!(report.rejected_license_or_nd, 2);
        assert_eq!(report.rejected_missing_font, 1);
        assert_eq!(report.accepted.len(), 3);
        let fin_c = report.accepted.iter().find(|c| c.lang_code == "fin").unwrap();
        assert_eq!(fin_c.tier, 1);
        assert_eq!(fin_c.spdx_license, "PD");
        let amh_c = report.accepted.iter().find(|c| c.lang_code == "amh").unwrap();
        assert_eq!(amh_c.tier, 2); // 38 OT + 27 NT -> Tier 2 (D3-TIER)
        assert_eq!(amh_c.expected_books, 65);
        let khm_c = report.accepted.iter().find(|c| c.lang_code == "khm").unwrap();
        assert_eq!(khm_c.tier, 3);
    }

    #[test]
    fn test_open_universe_snapshot_ignores_limit_and_respects_tier_filter() {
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
            ),
        )
        .unwrap();
        let fixture_csv = "\
languageCode,translationId,Redistributable,Copyright,OTbooks,NTbooks,script,countryCode
fin,fin1,True,PD,39,27,Latn,FI
amh,amh2,True,CC-BY-4.0,0,27,Latn,ET
hun,hun2,True,CC0,12,27,Latn,HU
khm,khm3,True,PD,0,5,Khmr,KH
";
        let opts = DiscoverOptions {
            write_queued: false,
            limit: 1,
            tier_filter: Some(2),
            csv_path: None,
            ..Default::default()
        };
        let report =
            discover_ebible_from_csv_str(root, fixture_csv, &opts).expect("filtered discovery");
        assert_eq!(report.accepted.len(), 1);
        assert_eq!(report.accepted[0].tier, 2);
        assert_eq!(report.accepted[0].lang_code, "hun");
        assert_eq!(report.universe_snapshot.newly_discovered_tier1, 1);
        assert_eq!(report.universe_snapshot.newly_discovered_tier2, 2);
        assert_eq!(report.universe_snapshot.newly_discovered_tier3, 1);
        assert_eq!(report.universe_snapshot.open_0_nd_tier1, 2);
        assert_eq!(report.universe_snapshot.open_0_nd_tier2, 2);
    }

    #[test]
    fn test_cmn_cjk_script_normalizes_without_duplicate_lang_code() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia")).unwrap();
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            r#"schema_version = "2.0.0"

[[corpus]]
lang_code          = "zh-Hans"
iso639_3           = "cmn"
ebible_id          = "cmn-cu89s"
source_provider    = "ebible"
tier               = 1
ot_books           = 39
nt_books           = 27
expected_books     = 66
script             = "Hans"
spdx_license       = "PD"
macro_region_id    = 10
entropy_class      = "ScriptioContinuaCjk"
versification_hint = "eng"
status             = "active"
"#,
        )
        .unwrap();
        let fixture_csv = "\
languageCode,translationId,dialect,Redistributable,Copyright,OTbooks,NTbooks,script,countryCode
cmn,cmnswcb,Mandarin,True,public domain,39,27,Latin,CN
cmn,cmn-cu89t,\"Mandarin, traditional script\",True,public domain,39,27,CJK,CN
";
        let report = discover_ebible_from_csv_str(root, fixture_csv, &DiscoverOptions::default())
            .expect("discovery on cmn fixture");
        assert_eq!(report.skipped_existing, 1); // cmnswcb collides with existing zh-Hans
        assert_eq!(report.accepted.len(), 1);
        assert_eq!(report.accepted[0].lang_code, "zh-Hant");
        assert_eq!(report.accepted[0].iso639_3, "cmn");
        assert_eq!(report.accepted[0].script, "Hant");
    }

    #[test]
    fn test_esc02_two_phase_copr_recovers_ambiguous_biblica_and_vetos_nd() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia")).unwrap();
        fs::create_dir_all(root.join(".cache/ekovoz/copr")).unwrap();
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            r#"schema_version = "2.0.0"
[[corpus]]
lang_code="es"
iso639_3="spa"
ebible_id="es-rv1909-sxxi"
source_provider="local"
tier=1
ot_books=39
nt_books=27
expected_books=66
script="Latn"
spdx_license="PD"
macro_region_id=1
entropy_class="IndoEuropeanAlphabetic"
versification_hint="eng"
status="active"
"#,
        )
        .unwrap();
        fs::write(
            root.join(".cache/ekovoz/copr/finbib2022.htm"),
            r#"<html><body>Biblica 2022 <a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA 4.0</a></body></html>"#,
        )
        .unwrap();
        fs::write(
            root.join(".cache/ekovoz/copr/polnd2022.htm"),
            r#"<html><body>Partner <a href="https://creativecommons.org/licenses/by-nd/4.0/">CC BY-ND 4.0</a></body></html>"#,
        )
        .unwrap();
        let fixture_csv = "\
languageCode,translationId,Redistributable,Copyright,OTbooks,NTbooks,script,countryCode
fin,finbib2022,True,\"Copyright © 2022 Biblica, Inc.\",39,27,Latn,FI
pol,polnd2022,True,\"Copyright © 2022 Partner\",39,27,Latn,PL
";
        let report = discover_ebible_from_csv_str(root, fixture_csv, &DiscoverOptions::default())
            .expect("2-phase discovery");
        assert_eq!(report.accepted.len(), 1);
        assert_eq!(report.accepted[0].lang_code, "fin");
        assert_eq!(report.accepted[0].spdx_license, "CC-BY-SA-4.0");
        assert_eq!(report.rejected_license_or_nd, 1);
        assert_eq!(report.universe_snapshot.copr_audited_count, 2);
        assert_eq!(report.universe_snapshot.copr_audit_coverage_pct, 100.0);
    }

    #[test]
    fn test_hrv10_ebible_copr_audits_largest_l1_populations_first() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia")).unwrap();
        fs::create_dir_all(root.join(".cache/ekovoz/copr")).unwrap();
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            r#"schema_version = "2.0.0"
[[corpus]]
lang_code="es"
iso639_3="spa"
ebible_id="es-rv1909-sxxi"
source_provider="local"
tier=1
ot_books=39
nt_books=27
expected_books=66
script="Latn"
spdx_license="PD"
macro_region_id=1
entropy_class="IndoEuropeanAlphabetic"
versification_hint="eng"
status="active"
"#,
        )
        .unwrap();
        // CSV trae una lengua menor primero y una lengua L1 grande después;
        // D9-HRV/D10-HRV debe priorizar primero la lengua L1 mayor y aceptar script Zzzz.
        let fixture_csv = "\
languageCode,translationId,Redistributable,Copyright,OTbooks,NTbooks,script,countryCode
smn,smnbib,True,Public Domain,39,27,Latn,FI
deu,deuluth,True,Public Domain,39,27,Zzzz,DE
";
        let report = discover_ebible_from_csv_str(
            root,
            fixture_csv,
            &DiscoverOptions {
                limit: 1,
                ..DiscoverOptions::default()
            },
        )
        .expect("priority L1 ordering + Zzzz pass-through");
        assert_eq!(report.accepted.len(), 1);
        assert_eq!(report.accepted[0].lang_code, "deu");
        assert_eq!(report.accepted[0].script, "Zzzz");
    }
}
