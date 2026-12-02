//! Tablero de plenitud en 3 ejes ortogonales por Tier soberano (`SLICE-EKO-TIER-A12`, `D8-TIER`):
//! 1) `% Universo Abierto (0 -ND)` desde `obras/biblia/build/open_universe_snapshot.json`
//! 2) `% Planeta 7,164` + `% Familias Glottolog/SIL` desde `iso639_3_living_7164.tsv`
//! 3) `% Canon Humano Verificado Intra-Canon` desde `packs/*.ekpack` (`book_epistemic_tiers`) + `wal/<lang>.wal.jsonl`

use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::Path;

use super::country_noahs_ark::{CountryNoahsArkReport, compute_country_noahs_ark_report};
use super::population_hrv::{
    HrvPopulationWaterfall, HrvRegCandidate, OpenProbeMoveInput, WORLD_L1_POPULATION,
    build_hrv_population_waterfall_with_audit, canonical_demographics_iso3,
    compute_next_best_actions, l1_speakers_for_lang, round2_pct,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LanguageGraduationRecord {
    pub lang_code: String,
    pub current_tier: u8,
    pub recommended_tier: u8,
    pub human_verified_verses: usize,
    pub celf250_completed: bool,
    pub graduation_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TierAxisMetrics {
    pub tier: String,
    pub tier_num: u8,
    pub label: String,
    pub active_count: usize,
    pub queued_count: usize,
    pub quarantined_count: usize,
    pub open_0_nd_eligible: usize,
    pub planetary_target: usize,
    pub pct_open_capture: f64,
    pub pct_planetary_langs: f64,
    pub families_covered: usize,
    pub families_total: usize,
    pub pct_families: f64,
    pub human_verified_verses: usize,
    pub canonical_verses_target: usize,
    pub pct_intracanon_human_verses: f64,
    #[serde(default)]
    pub graduation_ready_count: usize,
    #[serde(default)]
    pub archaic_hold_count: usize,
    #[serde(default)]
    pub l1_speakers: u64,
    #[serde(default)]
    pub pct_world_l1: f64,
    #[serde(default)]
    pub canon_weighted_l1_speakers: u64,
    pub active_langs: Vec<String>,
}

pub const CANONICAL_WAL_REL_DIR: &str = "obras/biblia/wal";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TierCompletenessReport {
    pub schema_version: String,
    pub total_living_languages: usize,
    pub total_families: usize,
    pub tiers: Vec<TierAxisMetrics>,
    #[serde(default)]
    pub graduation_candidates: Vec<LanguageGraduationRecord>,
    #[serde(default)]
    pub copr_audit_coverage_pct: f64,
    #[serde(default)]
    pub world_l1_total: u64,
    #[serde(default)]
    pub canon_equivalent_l1_total: u64,
    #[serde(default)]
    pub pct_world_canon_equivalent_l1: f64,
    #[serde(default)]
    pub hrv_waterfall: Option<HrvPopulationWaterfall>,
    #[serde(default)]
    pub country_noahs_ark: Option<CountryNoahsArkReport>,
    #[serde(default)]
    pub intra_country_t1_l1_gap: u64,
    #[serde(default)]
    pub open_supply_probe_delta_by_tier: [usize; 3],
}

#[derive(Debug, Default)]
struct RawRegItem {
    lang_code: String,
    iso639_3: String,
    tier: Option<u8>,
    ot_books: u16,
    nt_books: u16,
    expected_books: u16,
    partial_books: usize,
    status: String,
}

fn round2(val: f64) -> f64 {
    if !val.is_finite() {
        return 0.0;
    }
    ((val.clamp(0.0, 100.0)) * 100.0).round() / 100.0
}

fn pct(num: usize, den: usize) -> f64 {
    if den == 0 {
        0.0
    } else {
        round2((num as f64 / den as f64) * 100.0)
    }
}

fn parse_registry_items(raw: &str) -> Vec<RawRegItem> {
    let mut items = Vec::new();
    let mut cur = RawRegItem::default();
    let mut in_block = false;
    for line in raw.lines() {
        let t = line.trim();
        if t == "[[corpus]]" {
            if in_block && !cur.lang_code.is_empty() && cur.lang_code != "epo" {
                items.push(cur);
            }
            cur = RawRegItem::default();
            in_block = true;
            continue;
        }
        if !in_block {
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let key = k.trim();
            let val = v.trim().trim_matches('"');
            match key {
                "lang_code" => cur.lang_code = val.to_string(),
                "iso639_3" => cur.iso639_3 = val.to_ascii_lowercase(),
                "tier" => cur.tier = val.parse().ok(),
                "ot_books" => cur.ot_books = val.parse().unwrap_or(0),
                "nt_books" => cur.nt_books = val.parse().unwrap_or(0),
                "expected_books" => cur.expected_books = val.parse().unwrap_or(0),
                "partial_books" => cur.partial_books = val.parse().unwrap_or(0),
                "status" => cur.status = val.to_string(),
                _ => {}
            }
        }
    }
    if in_block && !cur.lang_code.is_empty() && cur.lang_code != "epo" {
        items.push(cur);
    }
    items
}

fn load_living_families_map() -> (usize, HashMap<&'static str, &'static str>, usize) {
    static RAW_TSV: &str =
        include_str!("../../../../obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv");
    let mut map = HashMap::with_capacity(7500);
    let mut fams = HashSet::with_capacity(512);
    for line in RAW_TSV.lines().skip(1) {
        let mut cols = line.split('\t');
        let Some(iso) = cols.next().map(str::trim) else {
            continue;
        };
        let _name = cols.next();
        let _scope = cols.next();
        let Some(ltype) = cols.next().map(str::trim) else {
            continue;
        };
        let _countries = cols.next();
        let _script = cols.next();
        let family = cols.next().map(str::trim).unwrap_or("Unclassified");
        let is_living_override = matches!(iso, "esy" | "nqo");
        if matches!(
            iso,
            "grc" | "hbo" | "lat" | "got" | "akk" | "sux" | "epo" | "tlh" | "vol"
                | "egy" | "cop" | "chu" | "ave" | "peo" | "hit" | "uga" | "syc"
                | "arc" | "ido" | "ina" | "ile" | "jbo" | "ldn"
        ) {
            continue;
        }
        if !is_living_override && !matches!(ltype, "living" | "glottolog_full") {
            continue;
        }
        if !is_living_override && family.eq_ignore_ascii_case("Artificial Language") {
            continue;
        }
        if iso.len() == 3 {
            map.insert(iso, family);
            if !family.is_empty() && !family.eq_ignore_ascii_case("Unclassified") {
                fams.insert(family);
            }
        }
    }
    let living = map.len().min(7164);
    let total_fams = fams.len().max(1);
    (living, map, total_fams)
}

fn read_pack_human_verified_verses(
    workspace_root: &Path,
    item: &RawRegItem,
    book_verse_totals: &[usize; 66],
) -> usize {
    let ek_path = workspace_root
        .join("packs")
        .join(format!("{}.ekpack", item.lang_code));
    if let Ok(mut f) = fs::File::open(&ek_path) {
        let mut hdr = [0u8; 64];
        if f.read_exact(&mut hdr).is_ok() && &hdr[0..3] == b"EV3" {
            let tiers_17b = &hdr[26..43];
            let mut sum = 0usize;
            for (idx, &vcount) in book_verse_totals.iter().enumerate() {
                let bits = crate::pack::unpack_book_epistemic_tier_2bit(tiers_17b, idx);
                if bits <= 0b01 {
                    sum += vcount;
                }
            }
            if sum > 0 {
                return sum.min(31_102);
            }
        }
    }
    if item.ot_books == 39 && item.nt_books == 27 {
        return 31_102;
    }
    if item.nt_books == 27 && item.ot_books == 0 {
        return book_verse_totals[39..66].iter().sum();
    }
    if item.expected_books == 66 {
        return 31_102;
    }
    let ot_slice: usize = book_verse_totals[..item.ot_books.min(39) as usize].iter().sum();
    let nt_slice: usize = book_verse_totals[39..39 + item.nt_books.min(27) as usize]
        .iter()
        .sum();
    (ot_slice + nt_slice).min(31_102)
}

#[derive(Debug, Default, Clone, Copy)]
struct WalVerifiedStats {
    total_verses: usize,
    ot_distinct_books: usize,
    nt_distinct_books: usize,
    nt_verses: usize,
}

fn canonical_book_index_1based(book_usfm: &str) -> Option<usize> {
    static INDEX: std::sync::OnceLock<HashMap<&'static str, usize>> = std::sync::OnceLock::new();
    let map = INDEX.get_or_init(|| {
        let mut m = HashMap::with_capacity(66);
        for (n, code, _) in crate::original_matrix::canonical_66_books_chapter_verse_counts() {
            m.insert(code, n as usize);
        }
        m
    });
    map.get(book_usfm.trim().to_ascii_uppercase().as_str())
        .copied()
}

fn count_wal_human_verified_stats(workspace_root: &Path, lang_code: &str) -> WalVerifiedStats {
    let wal_path = workspace_root
        .join(CANONICAL_WAL_REL_DIR)
        .join(format!("{}.wal.jsonl", lang_code));
    let Ok(raw) = fs::read_to_string(&wal_path) else {
        return WalVerifiedStats::default();
    };
    let mut verified_refs = BTreeSet::new();
    let mut ot_books = HashSet::new();
    let mut nt_books = HashSet::new();
    let mut nt_verses = 0usize;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) else {
            continue;
        };
        let lvl = v["cascade_level"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        if matches!(lvl.as_str(), "L1" | "L2" | "HUMAN_VERIFIED")
            && let Some(target) = v["target_ref_or_lemma"].as_str().map(str::trim)
            && target.contains('.')
            && verified_refs.insert(target.to_string())
            && let Some(book) = target.split('.').next()
            && let Some(bnum) = canonical_book_index_1based(book)
        {
            if bnum <= 39 {
                ot_books.insert(bnum);
            } else {
                nt_books.insert(bnum);
                nt_verses += 1;
            }
        }
    }
    WalVerifiedStats {
        total_verses: verified_refs.len(),
        ot_distinct_books: ot_books.len(),
        nt_distinct_books: nt_books.len(),
        nt_verses,
    }
}

fn classify_recommended_tier_biconditional(
    current_tier: u8,
    ot_books_complete: usize,
    nt_books_complete: usize,
    total_verses: usize,
    nt_verses: usize,
    celf_done: bool,
) -> u8 {
    if current_tier == 0 {
        return 0;
    }
    if ot_books_complete >= 39 && nt_books_complete >= 27 && total_verses >= 31_102 {
        1
    } else if nt_books_complete >= 27 && nt_verses >= 7_957 {
        2
    } else if total_verses >= 50 || celf_done {
        3
    } else {
        current_tier
    }
}

pub fn is_strict_0_nc_0_nd_license(spdx: &str) -> bool {
    let up = spdx.trim().to_ascii_uppercase();
    if up.is_empty()
        || up.contains("NC")
        || up.contains("ND")
        || up.contains("ARR")
        || up.contains("COPYRIGHT")
    {
        return false;
    }
    up == "PD"
        || up.contains("PUBLIC")
        || up.contains("CC0")
        || up.contains("CC-BY")
        || up.contains("CC BY")
}

fn compute_open_supply_probe_delta(
    workspace_root: &Path,
    active_best_tier_by_iso: &HashMap<String, u8>,
) -> ([usize; 3], Vec<OpenProbeMoveInput>) {
    let probe_path = workspace_root.join("obras/biblia/build/open_supply_probe_report.json");
    let Some(probe) = fs::read_to_string(&probe_path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
    else {
        return ([0, 0, 0], Vec::new());
    };

    let mut open_moves = Vec::new();
    let mut seen_moves = HashSet::new();
    if let Some(cands) = probe["top_candidates"].as_array() {
        for c in cands {
            let tier = c["tier"].as_u64().unwrap_or(0) as u8;
            if !(1..=3).contains(&tier) {
                continue;
            }
            let lic = c["spdx_license"].as_str().unwrap_or("");
            if !is_strict_0_nc_0_nd_license(lic) {
                continue;
            }
            let raw_iso = c["iso639_3"].as_str().unwrap_or("");
            let raw_lc = c["lang_code"].as_str().unwrap_or(raw_iso);
            let canon = canonical_demographics_iso3(raw_lc, raw_iso);
            if canon.is_empty() || !seen_moves.insert(canon.clone()) {
                continue;
            }
            if active_best_tier_by_iso
                .get(&canon)
                .is_some_and(|&cur| cur <= tier)
            {
                continue;
            }
            open_moves.push(OpenProbeMoveInput {
                iso639_3: canon,
                lang_code: raw_lc.to_string(),
                tier,
                source_id: c["source_id"].as_str().unwrap_or("probe").to_string(),
                spdx_license: lic.to_string(),
                l1_speakers: c["l1_speakers"].as_u64().unwrap_or(0),
            });
        }
    }

    let active_iso_cnt = active_best_tier_by_iso.len();
    let probe_active_cnt = probe["active_canonical_isos"].as_u64().unwrap_or(0) as usize;
    let has_exact_counts = probe.get("strict_0_nc_0_nd_new_tier1").is_some()
        && probe.get("strict_0_nc_0_nd_new_tier2").is_some()
        && probe.get("strict_0_nc_0_nd_new_tier3").is_some()
        && probe_active_cnt == active_iso_cnt;

    if has_exact_counts {
        return (
            [
                probe["strict_0_nc_0_nd_new_tier1"].as_u64().unwrap_or(0) as usize,
                probe["strict_0_nc_0_nd_new_tier2"].as_u64().unwrap_or(0) as usize,
                probe["strict_0_nc_0_nd_new_tier3"].as_u64().unwrap_or(0) as usize,
            ],
            open_moves,
        );
    }

    let mut delta = [0usize; 3];
    for m in &open_moves {
        delta[(m.tier - 1) as usize] += 1;
    }
    (delta, open_moves)
}

pub fn compute_tier_completeness_report(
    workspace_root: &Path,
) -> Result<TierCompletenessReport, String> {
    let reg_path = workspace_root.join("obras/biblia/corpora_registry.toml");
    let raw_reg = fs::read_to_string(&reg_path)
        .map_err(|e| format!("Failed reading {}: {e}", reg_path.display()))?;
    let items = parse_registry_items(&raw_reg);

    let (living_total, family_map, total_families) = load_living_families_map();

    let mut book_verse_totals = [0usize; 66];
    for (n, _code, counts) in crate::original_matrix::canonical_66_books_chapter_verse_counts() {
        let idx = (n as usize).saturating_sub(1);
        if idx < 66 {
            book_verse_totals[idx] = counts.iter().map(|&c| c as usize).sum();
        }
    }

    let snapshot_path = workspace_root.join("obras/biblia/build/open_universe_snapshot.json");
    let snapshot_json: Option<serde_json::Value> = fs::read_to_string(&snapshot_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let qreport_path = workspace_root.join("obras/biblia/build/quarantine_report.json");
    let mut quarantine_meta: HashMap<String, (String, String)> = HashMap::new();
    if let Ok(q_raw) = fs::read_to_string(&qreport_path)
        && let Ok(q_json) = serde_json::from_str::<serde_json::Value>(&q_raw)
        && let Some(arr) = q_json["quarantined"].as_array()
    {
        for entry in arr {
            if let Some(lc) = entry["lang_code"].as_str() {
                let reason = entry["reason"].as_str().unwrap_or("").to_string();
                let lane = entry["lane"]
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| super::population_hrv::classify_quarantine_lane(&reason))
                    .to_string();
                quarantine_meta.insert(lc.to_string(), (lane, reason));
            }
        }
    }

    let mut tiers = Vec::with_capacity(5);
    let mut registered_tier1_3_isos = HashSet::new();
    let mut global_active_l1_seen = HashSet::new();
    let mut active_t1_3_canon_isos = HashSet::new();
    let mut active_best_tier_by_iso: HashMap<String, u8> = HashMap::new();
    let mut active_t1_3_l1_sum: u64 = 0;
    let mut hrv_inputs: Vec<(String, String, u8, String, usize, Option<String>, Option<String>)> =
        Vec::new();

    let mut graduation_candidates: Vec<LanguageGraduationRecord> = Vec::new();
    let mut celf250_counts: HashMap<String, usize> = HashMap::new();
    if let Ok(rd) = fs::read_dir(workspace_root.join(CANONICAL_WAL_REL_DIR)) {
        for entry in rd.flatten() {
            let p = entry.path();
            if let Some(fname) = p.file_name().and_then(|s| s.to_str())
                && let Some(lang) = fname.strip_suffix(".wal.jsonl")
                && let Ok(raw_wal) = fs::read_to_string(&p)
            {
                let celf_done = raw_wal
                    .lines()
                    .filter(|ln| ln.contains("CELF") || ln.contains("celf250"))
                    .count();
                if celf_done > 0 {
                    celf250_counts.insert(lang.to_string(), celf_done);
                }
            }
        }
    }

    for (tier_num, tier_code, label, planetary_target) in [
        (0u8, "T0", "Tier 0 · Fuentes Originales Disjuntas (WLC + SRGNT)", 2usize),
        (1u8, "T1", "Tier 1 · Biblia Humana Completa 66/66", 1_020usize),
        (2u8, "T2", "Tier 2 · NT Humano + AT Taller en Revisión", 1_550usize),
        (3u8, "T3", "Tier 3 · Porciones Abiertas + Continuo Dialectal", 4_594usize),
    ] {
        let tier_items: Vec<&RawRegItem> = items
            .iter()
            .filter(|i| i.tier == Some(tier_num))
            .collect();
        let active_items: Vec<&&RawRegItem> = tier_items
            .iter()
            .filter(|i| i.status == "active")
            .collect();
        let queued_count = tier_items.iter().filter(|i| i.status == "queued").count();
        let quarantined_count = tier_items
            .iter()
            .filter(|i| i.status == "quarantined")
            .count();
        let archaic_hold_count = tier_items
            .iter()
            .filter(|i| i.status == "archaic_hold")
            .count();

        let mut fams = HashSet::new();
        let mut verified_verses = 0usize;
        let mut active_langs = Vec::with_capacity(active_items.len());
        let mut grad_ready_tier = 0usize;
        let mut tier_l1_seen = HashSet::new();
        let mut tier_l1_speakers: u64 = 0;
        let mut tier_canon_eq_l1: f64 = 0.0;

        for ti in &tier_items {
            if ti.status != "active" {
                let q_meta = quarantine_meta.get(&ti.lang_code);
                hrv_inputs.push((
                    ti.lang_code.clone(),
                    ti.iso639_3.clone(),
                    tier_num,
                    ti.status.clone(),
                    0,
                    q_meta.map(|m| m.0.clone()),
                    q_meta.map(|m| m.1.clone()),
                ));
            }
        }

        for item in &active_items {
            active_langs.push(item.lang_code.clone());
            let iso = if item.iso639_3.is_empty() {
                item.lang_code.to_ascii_lowercase()
            } else {
                item.iso639_3.clone()
            };
            if tier_num > 0 {
                registered_tier1_3_isos.insert(iso.clone());
            }
            if let Some(&fam) = family_map.get(iso.as_str())
                && !fam.eq_ignore_ascii_case("Unclassified")
            {
                fams.insert(fam);
            }
            let base_v = read_pack_human_verified_verses(workspace_root, item, &book_verse_totals);
            let wal_stats = count_wal_human_verified_stats(workspace_root, &item.lang_code);
            let total_lang_v = (base_v + wal_stats.total_verses).min(31_102);
            verified_verses += total_lang_v;
            if tier_num > 0 {
                let canon_iso = canonical_demographics_iso3(&item.lang_code, &iso);
                active_t1_3_canon_isos.insert(canon_iso.clone());
                active_best_tier_by_iso
                    .entry(canon_iso.clone())
                    .and_modify(|e| {
                        if tier_num < *e {
                            *e = tier_num;
                        }
                    })
                    .or_insert(tier_num);
                if global_active_l1_seen.insert(canon_iso.clone()) && tier_l1_seen.insert(canon_iso.clone()) {
                    let lang_l1 = l1_speakers_for_lang(&item.lang_code, &canon_iso);
                    tier_l1_speakers = tier_l1_speakers.saturating_add(lang_l1);
                    active_t1_3_l1_sum = active_t1_3_l1_sum.saturating_add(lang_l1);
                    let frac = (total_lang_v.min(31_102) as f64) / 31_102.0;
                    tier_canon_eq_l1 += (lang_l1 as f64) * frac;
                }
                hrv_inputs.push((
                    item.lang_code.clone(),
                    iso.clone(),
                    tier_num,
                    item.status.clone(),
                    total_lang_v,
                    None,
                    None,
                ));
            }

            let celf_done = celf250_counts.get(&item.lang_code).copied().unwrap_or(0) >= 250;
            let effective_total_books = (item.ot_books + item.nt_books) as usize;
            let partial_penalty = item.partial_books.min(effective_total_books);
            let complete_ot = (item.ot_books as usize)
                .max(wal_stats.ot_distinct_books)
                .saturating_sub(partial_penalty.min(item.ot_books as usize))
                .min(39);
            let complete_nt = (item.nt_books as usize)
                .max(wal_stats.nt_distinct_books)
                .saturating_sub(partial_penalty.min(item.nt_books as usize))
                .min(27);
            let base_nt_verses = if item.nt_books >= 27 { 7_957 } else { 0 };
            let total_nt_v = base_nt_verses.max(wal_stats.nt_verses);
            let rec_tier = classify_recommended_tier_biconditional(
                tier_num,
                complete_ot,
                complete_nt,
                total_lang_v,
                total_nt_v,
                celf_done,
            );
            let grad_ready = tier_num > 1 && rec_tier < tier_num;
            if grad_ready {
                grad_ready_tier += 1;
            }
            if tier_num >= 2 {
                graduation_candidates.push(LanguageGraduationRecord {
                    lang_code: item.lang_code.clone(),
                    current_tier: tier_num,
                    recommended_tier: rec_tier,
                    human_verified_verses: total_lang_v,
                    celf250_completed: celf_done,
                    graduation_ready: grad_ready,
                });
            }
        }

        let active_count = active_items.len();
        let open_key = match tier_num {
            1 => "open_0_nd_tier1",
            2 => "open_0_nd_tier2",
            3 => "open_0_nd_tier3",
            _ => "",
        };
        let open_eligible = if tier_num == 0 {
            2
        } else {
            snapshot_json
                .as_ref()
                .and_then(|j| j.get(open_key))
                .and_then(|v| v.as_u64())
                .map(|v| (v as usize).max(active_count))
                .unwrap_or(active_count + queued_count)
        };
        let canonical_target = active_count.saturating_mul(31_102);

        tiers.push(TierAxisMetrics {
            tier: tier_code.to_string(),
            tier_num,
            label: label.to_string(),
            active_count,
            queued_count,
            quarantined_count,
            open_0_nd_eligible: open_eligible,
            planetary_target,
            pct_open_capture: pct(active_count, open_eligible),
            pct_planetary_langs: pct(active_count, planetary_target),
            families_covered: fams.len(),
            families_total: total_families,
            pct_families: pct(fams.len(), total_families),
            human_verified_verses: verified_verses,
            canonical_verses_target: canonical_target,
            pct_intracanon_human_verses: pct(verified_verses, canonical_target),
            graduation_ready_count: grad_ready_tier,
            archaic_hold_count,
            l1_speakers: tier_l1_speakers,
            pct_world_l1: round2_pct(tier_l1_speakers, WORLD_L1_POPULATION),
            canon_weighted_l1_speakers: tier_canon_eq_l1.round() as u64,
            active_langs,
        });
    }

    let (open_supply_probe_delta_by_tier, open_probe_moves) =
        compute_open_supply_probe_delta(workspace_root, &active_best_tier_by_iso);
    for t in &mut tiers {
        if (1..=3).contains(&t.tier_num) {
            let delta = open_supply_probe_delta_by_tier[(t.tier_num - 1) as usize];
            if delta > 0 {
                t.open_0_nd_eligible = t.open_0_nd_eligible.saturating_add(delta);
                t.pct_open_capture = pct(t.active_count, t.open_0_nd_eligible);
            }
        }
    }

    let t4_langs = living_total.saturating_sub(active_t1_3_canon_isos.len());
    let mut t4_wal_verses = 0usize;
    let mut t4_grad_ready = 0usize;
    if let Ok(rd) = fs::read_dir(workspace_root.join(CANONICAL_WAL_REL_DIR)) {
        for entry in rd.flatten() {
            let p = entry.path();
            if let Some(fname) = p.file_name().and_then(|s| s.to_str())
                && let Some(lang) = fname.strip_suffix(".wal.jsonl")
                && !registered_tier1_3_isos.contains(lang)
                && lang != "he"
                && lang != "grc"
            {
                let wal_stats = count_wal_human_verified_stats(workspace_root, lang);
                let v = wal_stats.total_verses;
                let celf_done = celf250_counts.get(lang).copied().unwrap_or(0) >= 250;
                t4_wal_verses += v;
                let rec_tier = classify_recommended_tier_biconditional(
                    4,
                    wal_stats.ot_distinct_books,
                    wal_stats.nt_distinct_books,
                    v,
                    wal_stats.nt_verses,
                    celf_done,
                );
                let grad_ready = rec_tier < 4 || celf_done;
                if grad_ready {
                    t4_grad_ready += 1;
                }
                graduation_candidates.push(LanguageGraduationRecord {
                    lang_code: lang.to_string(),
                    current_tier: 4,
                    recommended_tier: rec_tier,
                    human_verified_verses: v,
                    celf250_completed: celf_done,
                    graduation_ready: grad_ready,
                });
            }
        }
    }
    let hrv_refs: Vec<HrvRegCandidate<'_>> = hrv_inputs
        .iter()
        .map(
            |(lc, iso, t, st, vv, lane, reason)| HrvRegCandidate {
                lang_code: lc.as_str(),
                iso639_3: iso.as_str(),
                tier: *t,
                status: st.as_str(),
                verified_verses: *vv,
                quarantine_lane: lane.as_deref(),
                quarantine_reason: reason.as_deref(),
            },
        )
        .collect();
    let copr_audit_coverage_pct = snapshot_json
        .as_ref()
        .and_then(|j| j.get("copr_audit_coverage_pct"))
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let mut hrv_waterfall =
        build_hrv_population_waterfall_with_audit(&hrv_refs, living_total, copr_audit_coverage_pct, None);
    let t4_l1_speakers = WORLD_L1_POPULATION.saturating_sub(active_t1_3_l1_sum);

    let t4_canon_target = t4_langs.saturating_mul(31_102);
    tiers.push(TierAxisMetrics {
        tier: "T4".to_string(),
        tier_num: 4,
        label: "Tier 4 · Sin pack activo (Muro -ND + Cuarentena + Frontera Oral / Taller CELF-250)".to_string(),
        active_count: t4_langs,
        queued_count: 0,
        quarantined_count: 0,
        open_0_nd_eligible: 0,
        planetary_target: living_total,
        pct_open_capture: 0.0,
        pct_planetary_langs: pct(t4_langs, living_total),
        families_covered: total_families,
        families_total: total_families,
        pct_families: if t4_langs > 0 { 100.0 } else { 0.0 },
        human_verified_verses: t4_wal_verses,
        canonical_verses_target: t4_canon_target,
        pct_intracanon_human_verses: pct(t4_wal_verses, t4_canon_target),
        graduation_ready_count: t4_grad_ready,
        archaic_hold_count: 0,
        l1_speakers: t4_l1_speakers,
        pct_world_l1: round2_pct(t4_l1_speakers, WORLD_L1_POPULATION),
        canon_weighted_l1_speakers: 0,
        active_langs: Vec::new(),
    });

    let mut active_t1_isos: HashSet<String> = HashSet::new();
    let mut active_t2_t3_isos: HashSet<String> = HashSet::new();
    let mut quarantine_hygiene_moves: Vec<(String, String, u8, u64, String)> = Vec::new();
    for r in &hrv_refs {
        if r.status == "active" {
            let c = canonical_demographics_iso3(r.lang_code, r.iso639_3);
            if r.tier == 1 {
                active_t1_isos.insert(c);
            } else if r.tier == 2 || r.tier == 3 {
                active_t2_t3_isos.insert(c);
            }
        } else if r.status == "quarantined"
            && let Some(lane) = r.quarantine_lane
            && (lane == "hygiene" || lane == "script_fallback")
        {
            let c = canonical_demographics_iso3(r.lang_code, r.iso639_3);
            let l1 = l1_speakers_for_lang(r.lang_code, &c);
            quarantine_hygiene_moves.push((
                r.lang_code.to_string(),
                c,
                r.tier,
                l1,
                lane.to_string(),
            ));
        }
    }
    hrv_waterfall.next_best_actions = compute_next_best_actions(
        &active_t1_isos,
        &active_t2_t3_isos,
        &open_probe_moves,
        &quarantine_hygiene_moves,
    );
    let country_noahs_ark = compute_country_noahs_ark_report(&active_t1_isos, &active_t2_t3_isos);
    let t1_l1_speakers = tiers.get(1).map(|t| t.l1_speakers).unwrap_or(0);
    let intra_country_t1_l1_gap = country_noahs_ark
        .t1_majority_population
        .saturating_sub(t1_l1_speakers);

    Ok(TierCompletenessReport {
        schema_version: "1.0.0".to_string(),
        total_living_languages: living_total,
        total_families,
        tiers,
        graduation_candidates,
        copr_audit_coverage_pct,
        world_l1_total: hrv_waterfall.world_l1_total,
        canon_equivalent_l1_total: hrv_waterfall.canon_equivalent_l1_total,
        pct_world_canon_equivalent_l1: hrv_waterfall.pct_world_canon_equivalent_l1,
        hrv_waterfall: Some(hrv_waterfall),
        country_noahs_ark: Some(country_noahs_ark),
        intra_country_t1_l1_gap,
        open_supply_probe_delta_by_tier,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDirGuard(std::path::PathBuf);
    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn test_wal_folding_raises_intracanon_and_triggers_graduation() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root_buf = std::env::temp_dir().join(format!(
            "ekovoz_tier_completeness_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&root_buf).unwrap();
        let _guard = TempDirGuard(root_buf.clone());
        let root = root_buf.as_path();
        fs::create_dir_all(root.join("obras/biblia/build")).unwrap();
        fs::create_dir_all(root.join(CANONICAL_WAL_REL_DIR)).unwrap();
        fs::write(
            root.join("obras/biblia/build/open_universe_snapshot.json"),
            r#"{"open_0_nd_tier1":10,"open_0_nd_tier2":4,"open_0_nd_tier3":2,"copr_audit_coverage_pct":42.5}"#,
        )
        .unwrap();
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            r#"schema_version = "2.0.0"

[[corpus]]
lang_code = "stp"
iso639_3 = "stp"
ebible_id = "stp-sil-2016"
source_provider = "local"
tier = 2
ot_books = 0
nt_books = 27
expected_books = 27
script = "Latn"
spdx_license = "CC-BY-4.0"
macro_region_id = 1
entropy_class = "UtoAztecanPolysyntheticVso"
versification_hint = "eng"
status = "active"

[[corpus]]
lang_code = "ron"
iso639_3 = "ron"
ebible_id = "ron1924"
source_provider = "ebible"
tier = 1
ot_books = 39
nt_books = 27
expected_books = 66
script = "Latn"
spdx_license = "PD"
macro_region_id = 4
entropy_class = "RomanceAlphabetic"
versification_hint = "eng"
status = "archaic_hold"
"#,
        )
        .unwrap();

        let base_rep = compute_tier_completeness_report(root).unwrap();
        let base_t2 = &base_rep.tiers[2];
        assert_eq!(base_t2.human_verified_verses, 7_957);
        assert_eq!(base_rep.tiers[1].archaic_hold_count, 1);
        assert!((base_rep.copr_audit_coverage_pct - 42.5).abs() < 0.01);

        let mut wal_lines = String::new();
        for ch in 1..=60 {
            wal_lines.push_str(&format!(
                "{{\"cascade_level\":\"L1\",\"target_ref_or_lemma\":\"GEN.{}.1\"}}\n",
                ch
            ));
        }
        fs::write(root.join(CANONICAL_WAL_REL_DIR).join("stp.wal.jsonl"), &wal_lines).unwrap();
        let mut t4_wal = String::new();
        for ch in 1..=55 {
            t4_wal.push_str(&format!(
                "{{\"cascade_level\":\"L2\",\"target_ref_or_lemma\":\"LUK.1.{}\"}}\n",
                ch
            ));
        }
        fs::write(root.join(CANONICAL_WAL_REL_DIR).join("kgv.wal.jsonl"), &t4_wal).unwrap();

        let wal_rep = compute_tier_completeness_report(root).unwrap();
        let wal_t2 = &wal_rep.tiers[2];
        assert_eq!(wal_t2.human_verified_verses, 7_957 + 60);
        assert!(wal_t2.pct_intracanon_human_verses > base_t2.pct_intracanon_human_verses);
        let kgv = wal_rep
            .graduation_candidates
            .iter()
            .find(|g| g.lang_code == "kgv")
            .expect("kgv graduation candidate");
        assert_eq!(kgv.current_tier, 4);
        assert_eq!(kgv.recommended_tier, 3);
        assert!(kgv.graduation_ready);
    }

    #[test]
    fn test_tier_completeness_three_axes_and_stp_25_58_pct() {
        let root = crate::language::resolve_workspace_root();
        let rep = compute_tier_completeness_report(&root)
            .expect("compute_tier_completeness_report must succeed");
        assert_eq!(rep.tiers.len(), 5);

        let t0 = &rep.tiers[0];
        assert_eq!(t0.tier, "T0");
        assert_eq!(t0.active_count, 2);
        assert_eq!(t0.pct_open_capture, 100.0);
        assert_eq!(t0.pct_planetary_langs, 100.0);
        assert_eq!(t0.pct_intracanon_human_verses, 100.0);

        let t1 = &rep.tiers[1];
        assert_eq!(t1.tier, "T1");
        assert!(t1.active_count >= 21);
        assert!(!t1.active_langs.iter().any(|l| l == "epo"));
        assert_eq!(t1.pct_intracanon_human_verses, 100.0);

        let t2 = &rep.tiers[2];
        assert_eq!(t2.tier, "T2");
        assert!(t2.active_count >= 1);
        if t2.active_count == 1 && t2.active_langs == vec!["stp".to_string()] {
            assert!(
                t2.human_verified_verses >= 7_957,
                "stp verified verses >= 7957, got {}",
                t2.human_verified_verses
            );
            assert!(
                (t2.pct_intracanon_human_verses - 25.58).abs() <= 0.5,
                "Expected stp ~25.58%, got {}",
                t2.pct_intracanon_human_verses
            );
        }

        for t in &rep.tiers {
            assert!((0.0..=100.0).contains(&t.pct_open_capture));
            assert!((0.0..=100.0).contains(&t.pct_planetary_langs));
            assert!((0.0..=100.0).contains(&t.pct_families));
            assert!((0.0..=100.0).contains(&t.pct_intracanon_human_verses));
            assert!((0.0..=100.0).contains(&t.pct_world_l1));
        }

        let wf = rep
            .hrv_waterfall
            .as_ref()
            .expect("hrv_waterfall must be populated");
        assert_eq!(wf.world_l1_total, WORLD_L1_POPULATION);
        let sum_buckets: u64 = wf.buckets.iter().map(|b| b.l1_speakers).sum();
        assert_eq!(sum_buckets, WORLD_L1_POPULATION);
        assert!(wf.canon_equivalent_l1_total > 0);
    }

    #[test]
    fn test_d7_rc_asg_ot_only_does_not_trigger_t2_grad_ready() {
        // Simula corpus tipo asg: 31 libros del AT y > 7,957 versículos pero 0 libros del NT
        assert_eq!(
            super::classify_recommended_tier_biconditional(3, 31, 0, 18_500, 0, false),
            3,
            "D7-RC: corpus solo AT (>7,957 vv. con 0 NT) no debe promoverse a Tier 2"
        );
        assert_eq!(
            super::classify_recommended_tier_biconditional(3, 0, 27, 7_957, 7_957, false),
            2,
            "D7-RC: corpus con 27 libros NT y >=7,957 vv. sí gradúa a Tier 2"
        );
        assert_eq!(
            super::classify_recommended_tier_biconditional(2, 39, 27, 31_102, 7_957, false),
            1,
            "D7-RC: corpus con 39 AT + 27 NT y 31,102 vv. sí gradúa a Tier 1"
        );
    }

    #[test]
    fn test_tier_completeness_mass_conservation_and_multi_provider_open_denominator() {
        let root = crate::language::resolve_workspace_root();
        let rep = compute_tier_completeness_report(&root)
            .expect("compute_tier_completeness_report must succeed");
        let tier_l1_sum: u64 = rep.tiers.iter().map(|t| t.l1_speakers).sum();
        assert_eq!(
            tier_l1_sum, WORLD_L1_POPULATION,
            "Suma de tiers[].l1_speakers debe conservar exactamente WORLD_L1_POPULATION"
        );
        let wf = rep.hrv_waterfall.as_ref().unwrap();
        let wf_non_active_sum: u64 = wf
            .buckets
            .iter()
            .filter(|b| b.id != "t1_full_l1" && b.id != "t2_t3_partial_l1")
            .map(|b| b.l1_speakers)
            .sum();
        assert_eq!(rep.tiers[4].l1_speakers, wf_non_active_sum);
        let geo = rep.country_noahs_ark.as_ref().unwrap();
        assert_eq!(
            rep.intra_country_t1_l1_gap,
            geo.t1_majority_population.saturating_sub(rep.tiers[1].l1_speakers)
        );

        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp_buf = std::env::temp_dir().join(format!(
            "ekovoz_probe_den_{}_{}",
            std::process::id(),
            nanos
        ));
        let _guard = TempDirGuard(tmp_buf.clone());
        let tmp = tmp_buf.as_path();
        fs::create_dir_all(tmp.join("obras/biblia/build")).unwrap();
        fs::write(
            tmp.join("obras/biblia/build/open_universe_snapshot.json"),
            r#"{"open_0_nd_tier1":1,"open_0_nd_tier2":0,"open_0_nd_tier3":0}"#,
        )
        .unwrap();
        fs::write(
            tmp.join("obras/biblia/build/open_supply_probe_report.json"),
            r#"{
                "active_canonical_isos": 1,
                "top_candidates": [
                    {"iso639_3":"bis","lang_code":"bis","tier":1,"spdx_license":"CC-BY-SA-4.0"},
                    {"iso639_3":"swe","lang_code":"swe","tier":1,"spdx_license":"CC-BY-NC-4.0"},
                    {"iso639_3":"toi","lang_code":"toi","tier":2,"spdx_license":"PD"}
                ]
            }"#,
        )
        .unwrap();
        fs::write(
            tmp.join("obras/biblia/corpora_registry.toml"),
            r#"schema_version = "2.0.0"

[[corpus]]
lang_code = "es"
iso639_3 = "spa"
ebible_id = "es-1909"
tier = 1
ot_books = 39
nt_books = 27
expected_books = 66
status = "active"
"#,
        )
        .unwrap();
        let syn_rep = compute_tier_completeness_report(tmp).unwrap();
        assert_eq!(syn_rep.open_supply_probe_delta_by_tier, [1, 1, 0]);
        assert_eq!(syn_rep.tiers[1].open_0_nd_eligible, 2);
        assert!(syn_rep.tiers[1].pct_open_capture < 100.0);
        assert_eq!(syn_rep.tiers[2].open_0_nd_eligible, 1);
    }
}
