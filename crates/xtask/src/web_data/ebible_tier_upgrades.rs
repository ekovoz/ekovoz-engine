//! Detección pura (*Zero-Network*) de upgrades in-place `T2/T3 -> T1/T2` sobre `translations.csv` (`D3-HRV3`, `D10-HRV3`).

use std::collections::{BTreeMap, BTreeSet};

use crate::web_data::corpora_registry::{canonical_iso639_3, is_living_iso639_3};
use crate::web_data::ebible_discovery::{classify_tier_by_ot_nt, normalize_ebible_spdx_label, parse_csv_row};
use crate::web_data::spdx_and_era_gate::{CoprIndexEntry, ReadabilityBand, classify_readability_band, infer_publication_year_from_copr};

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TierUpgradeCandidate {
    pub iso639_3: String,
    pub current_tier: u8,
    pub current_ebible_id: String,
    pub candidate_tier: u8,
    pub candidate_ebible_id: String,
    pub ot_books: u16,
    pub nt_books: u16,
    pub spdx_license: String,
    pub l1_speakers: u64,
}

fn clean_bom_trim(s: &str) -> &str {
    s.trim_start_matches('\u{FEFF}').trim()
}

fn is_archaic_or_blocked_upgrade(iso3: &str, tid: &str, copy_raw: &str, copr_entry: Option<&CoprIndexEntry>) -> bool {
    let tid_lc = tid.trim().to_ascii_lowercase();
    if ["1613", "1871", "1912", "1924", "1931", "kjv", "syn"]
        .iter()
        .any(|tok| tid_lc.contains(tok))
    {
        return true;
    }
    if let Some(ce) = copr_entry {
        if ce.has_nd || ce.has_nc || !ce.is_open_no_nd {
            return true;
        }
        if ce.reading_register == "archaic_hold" || ce.inferred_year.is_some_and(|y| y < 1950) {
            return true;
        }
    }
    let yr = copr_entry
        .and_then(|c| c.inferred_year)
        .or_else(|| infer_publication_year_from_copr(&copy_raw.to_ascii_lowercase(), tid));
    if yr.is_some_and(|y| y < 1950) {
        return true;
    }
    matches!(classify_readability_band(iso3, tid, yr), ReadabilityBand::RedArchaicHold)
}

/// Detecta candidatos `0-NC/0-ND` contemporáneos en `translations.csv` que elevan el Tier de ISOs ya activos en `T2`/`T3`.
pub fn detect_ebible_tier_upgrades(
    csv_raw: &str,
    existing_active_low: &BTreeMap<String, (u8, String)>,
    archaic_hold_ids: &BTreeSet<String>,
    copr_index: &BTreeMap<String, CoprIndexEntry>,
) -> Vec<TierUpgradeCandidate> {
    let mut lines = csv_raw.trim_start_matches('\u{FEFF}').lines().filter(|l| !l.trim().is_empty());
    let Some(header_raw) = lines.next() else {
        return Vec::new();
    };
    let headers: Vec<String> = parse_csv_row(clean_bom_trim(header_raw))
        .into_iter()
        .map(|h| clean_bom_trim(&h).to_ascii_lowercase())
        .collect();
    let col = |names: &[&str]| names.iter().find_map(|n| headers.iter().position(|h| h == n));
    let (Some(i_lang), Some(i_id)) = (col(&["languagecode", "lang", "iso639_3"]), col(&["translationid", "ebible_id", "id"])) else {
        return Vec::new();
    };
    let (i_red, i_cop, i_ot, i_nt) = (
        col(&["redistributable"]),
        col(&["copyright", "license", "licence", "spdx"]),
        col(&["otbooks"]),
        col(&["ntbooks"]),
    );

    let mut best: BTreeMap<String, TierUpgradeCandidate> = BTreeMap::new();
    for line in lines {
        let cols = parse_csv_row(line);
        if cols.len() <= i_lang.max(i_id) {
            continue;
        }
        let iso3 = canonical_iso639_3(clean_bom_trim(&cols[i_lang]));
        if !is_living_iso639_3(&iso3) {
            continue;
        }
        let Some(&(cur_tier, ref cur_id)) = existing_active_low.get(&iso3) else {
            continue;
        };
        let tid = clean_bom_trim(&cols[i_id]).to_string();
        if tid.is_empty() || tid.eq_ignore_ascii_case(cur_id) || archaic_hold_ids.contains(&tid.to_ascii_lowercase()) {
            continue;
        }
        let red = i_red.and_then(|i| cols.get(i)).map(|s| clean_bom_trim(s)).unwrap_or("False");
        if !matches!(red.to_ascii_lowercase().as_str(), "true" | "1" | "yes" | "y") {
            continue;
        }
        let copy_raw = i_cop.and_then(|i| cols.get(i)).map(|s| clean_bom_trim(s)).unwrap_or("");
        let copy_up = copy_raw.to_ascii_uppercase();
        if copy_up.contains("-ND") || copy_up.contains("-NC") || copy_up.contains("NODERIVS") || copy_up.contains("NO DERIV") {
            continue;
        }
        let copr_entry = copr_index.get(tid.as_str());
        if is_archaic_or_blocked_upgrade(&iso3, &tid, copy_raw, copr_entry) {
            continue;
        }
        let spdx = copr_entry
            .filter(|c| c.is_open_no_nd && !c.has_nd && !c.has_nc && !c.spdx.is_empty())
            .map(|c| c.spdx.clone())
            .or_else(|| normalize_ebible_spdx_label(red, copy_raw).map(str::to_string))
            .unwrap_or_else(|| "OPEN-CHECK-COPR".to_string());
        if spdx.to_ascii_uppercase().contains("-ND") || spdx.to_ascii_uppercase().contains("-NC") {
            continue;
        }
        let ot = i_ot.and_then(|i| cols.get(i)).and_then(|s| clean_bom_trim(s).parse::<u16>().ok()).unwrap_or(0).min(39);
        let nt = i_nt.and_then(|i| cols.get(i)).and_then(|s| clean_bom_trim(s).parse::<u16>().ok()).unwrap_or(0).min(27);
        let Some(cand_tier) = classify_tier_by_ot_nt(ot, nt) else {
            continue;
        };
        if cand_tier >= cur_tier {
            continue;
        }
        let l1 = editorial_core::polyglot::population_hrv::l1_speakers_for_lang(&iso3, &iso3);
        let cand = TierUpgradeCandidate {
            iso639_3: iso3.clone(),
            current_tier: cur_tier,
            current_ebible_id: cur_id.clone(),
            candidate_tier: cand_tier,
            candidate_ebible_id: tid,
            ot_books: ot,
            nt_books: nt,
            spdx_license: spdx,
            l1_speakers: l1,
        };
        best.entry(iso3)
            .and_modify(|prev| {
                if (cand.candidate_tier, std::cmp::Reverse(cand.ot_books + cand.nt_books))
                    < (prev.candidate_tier, std::cmp::Reverse(prev.ot_books + prev.nt_books))
                {
                    *prev = cand.clone();
                }
            })
            .or_insert(cand);
    }

    let mut out: Vec<TierUpgradeCandidate> = best.into_values().collect();
    out.sort_by(|a, b| {
        a.candidate_tier
            .cmp(&b.candidate_tier)
            .then_with(|| b.l1_speakers.cmp(&a.l1_speakers))
            .then_with(|| a.iso639_3.cmp(&b.iso639_3))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tier_upgrades_bom_blocks_nd_and_archaic() {
        let csv = "\u{FEFF}\"languageCode\",\"translationId\",\"Redistributable\",\"Copyright\",\"OTbooks\",\"NTbooks\"\n\
                   hau,hausa,True,Copyright © 2020 Biblica Inc.,39,27\n\
                   pol,polubg,True,Copyright © 2018 Fundacja,39,27\n\
                   ces,ces1613,True,public domain,39,27\n\
                   lit,lit,True,Copyright © 2022-2024 Believers' Bible Society,39,27\n";
        let active_low = BTreeMap::from([
            ("hau".to_string(), (2, "hauulb".to_string())),
            ("pol".to_string(), (2, "polsz".to_string())),
            ("ces".to_string(), (2, "ces_bib".to_string())),
            ("lit".to_string(), (3, "litb".to_string())),
        ]);
        let archaic = BTreeSet::from(["ces1613".to_string()]);
        let copr = BTreeMap::from([
            ("hausa".to_string(), CoprIndexEntry {
                spdx: "CC-BY-SA-4.0".to_string(),
                proof_url: "https://ebible.org/hausa/copr.htm".to_string(),
                has_nd: false, has_nc: false, is_open_no_nd: true,
                inferred_year: Some(2020), reading_register: "contemporary".to_string(),
            }),
            ("polubg".to_string(), CoprIndexEntry {
                spdx: "CC-BY-ND-4.0".to_string(),
                proof_url: "https://ebible.org/polubg/copr.htm".to_string(),
                has_nd: true, has_nc: false, is_open_no_nd: false,
                inferred_year: Some(2018), reading_register: "contemporary".to_string(),
            }),
            ("lit".to_string(), CoprIndexEntry {
                spdx: "CC-BY-SA-4.0".to_string(),
                proof_url: "https://ebible.org/lit/copr.htm".to_string(),
                has_nd: false, has_nc: false, is_open_no_nd: true,
                inferred_year: Some(2024), reading_register: "contemporary".to_string(),
            }),
        ]);
        let upgrades = detect_ebible_tier_upgrades(csv, &active_low, &archaic, &copr);
        let ids: Vec<&str> = upgrades.iter().map(|u| u.candidate_ebible_id.as_str()).collect();
        assert_eq!(ids, vec!["hausa", "lit"]);
        assert_eq!(upgrades[0].spdx_license, "CC-BY-SA-4.0");
    }
}
