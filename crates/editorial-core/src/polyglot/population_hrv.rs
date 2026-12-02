//! Demografía soberana L1-only y Cascada de Restricciones Vinculantes (HRV) (`D1-HRV..D4-HRV`).
//! Garantiza conservación exacta de masa (`sum L1 == WORLD_L1_POPULATION`), exclusión mutua entre
//! macrolenguas e individuales (`silnrsi/langtags`), Humanidad Equivalente Canónica anti-Goodhart
//! y diagnóstico de los Top 10 cuellos accionables por hablantes L1 (`DOI 10.1257/jep.24.3.33`).

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

pub const WORLD_L1_POPULATION: u64 = 8_157_222_000;

static L1_SPEAKERS_TSV: &str =
    include_str!("../../../../obras/biblia/indices/iso639_3_speakers_l1.tsv");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct L1DemographicsRow {
    pub l1_speakers: u64,
    pub l2_vehicular: u64,
    pub macro_region_id: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HrvWaterfallBucket {
    pub id: String,
    pub label: String,
    pub l1_speakers: u64,
    pub pct_world_l1: f64,
    pub language_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HrvBottleneckItem {
    pub lang_code: String,
    pub iso639_3: String,
    pub tier: u8,
    pub lane: String,
    pub cost_lane: f64,
    pub l1_speakers: u64,
    pub priority_score: f64,
    #[serde(default)]
    pub active_bridge_tier1: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HrvActionableMove {
    pub lang_code: String,
    pub iso639_3: String,
    pub tier: u8,
    pub track: String,
    pub source_id: String,
    pub l1_speakers: u64,
    pub unlocks_country: bool,
    pub p_quality: f64,
    pub cost_exec: f64,
    pub est_web_kb: f64,
    pub roi_score: f64,
    #[serde(default)]
    pub active_bridge_tier1: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct OpenProbeMoveInput {
    pub iso639_3: String,
    pub lang_code: String,
    pub tier: u8,
    pub source_id: String,
    pub spdx_license: String,
    pub l1_speakers: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct HrvPopulationWaterfall {
    pub world_l1_total: u64,
    pub canon_equivalent_l1_total: u64,
    pub pct_world_canon_equivalent_l1: f64,
    #[serde(default)]
    pub functional_vehicular_reach_l1_l2: u64,
    #[serde(default)]
    pub pct_world_functional_l1_l2: f64,
    pub buckets: Vec<HrvWaterfallBucket>,
    pub top_bottlenecks: Vec<HrvBottleneckItem>,
    #[serde(default)]
    pub next_best_actions: Vec<HrvActionableMove>,
}

/// Mapa canónico determinista sin solapamiento entre macrolenguas (`ara`/`zho`/`swa`/`fas`/`msa`) e individuales (`arb`/`cmn`/`swh`/`pes`/`ind`).
pub fn canonical_demographics_iso3(lang_code: &str, iso639_3: &str) -> String {
    let raw = if iso639_3.trim().is_empty() {
        lang_code.trim()
    } else {
        iso639_3.trim()
    };
    let lc = raw.to_ascii_lowercase();
    let short_lc = lang_code.trim().to_ascii_lowercase();
    let mapped = match lc.as_str() {
        "es" | "es-1909" | "spa" => "spa",
        "en" | "eng" => "eng",
        "ar" | "ara" | "arb" => "arb",
        "fa" | "fas" | "pes" => "pes",
        "sw" | "swa" | "swh" => "swh",
        "zh" | "zh-hans" | "zh-hant" | "zho" | "cmn" => "cmn",
        "fr" | "fra" | "fre" => "fra",
        "pt" | "por" => "por",
        "de" | "deu" | "ger" => "deu",
        "ru" | "rus" => "rus",
        "ja" | "jpn" => "jpn",
        "ko" | "kor" => "kor",
        "hi" | "hin" => "hin",
        "bn" | "ben" => "ben",
        "id" | "ind" | "msa" | "may" => "ind",
        "it" | "ita" => "ita",
        "tr" | "tur" => "tur",
        "ur" | "urd" => "urd",
        "he" | "heb" => "heb",
        "uk" | "ukr" => "ukr",
        "my" | "mya" | "bur" => "mya",
        "ne" | "nep" | "npi" => "npi",
        "th" | "tha" => "tha",
        "nl" | "nld" | "dut" => "nld",
        "ro" | "ron" | "rum" => "ron",
        "cs" | "ces" | "cze" => "ces",
        "sr" | "srp" => "srp",
        "hr" | "hrv" => "hrv",
        "fi" | "fin" => "fin",
        "hu" | "hun" => "hun",
        "pl" | "pol" => "pol",
        "vi" | "vie" => "vie",
        "tl" | "tgl" => "tgl",
        "yo" | "yor" => "yor",
        "ha" | "hau" => "hau",
        "am" | "amh" => "amh",
        "ka" | "kat" | "geo" => "kat",
        "lo" | "lao" => "lao",
        "km" | "khm" => "khm",
        "ta" | "tam" => "tam",
        "te" | "tel" => "tel",
        "ml" | "mal" => "mal",
        "kn" | "kan" => "kan",
        "gu" | "guj" => "guj",
        "mr" | "mar" => "mar",
        "pa" | "pan" => "pan",
        "as" | "asm" => "asm",
        "sq" | "sqi" | "alb" | "als" => "als",
        "tn" | "tsn" => "tsn",
        "ht" | "hat" => "hat",
        "br" | "bre" => "bre",
        "el" | "ell" | "gre" => "ell",
        "qu" | "que" | "quz" => "quz",
        "ay" | "aym" => "aym",
        _ => match short_lc.as_str() {
            "es" | "es-1909" => "spa",
            "en" => "eng",
            "ar" => "arb",
            "fa" => "pes",
            "sw" => "swh",
            "zh" | "zh-hans" | "zh-hant" => "cmn",
            "he" => "heb",
            _ => lc.as_str(),
        },
    };
    mapped.to_string()
}

pub fn load_l1_speakers_table() -> &'static HashMap<String, L1DemographicsRow> {
    static CACHE: OnceLock<HashMap<String, L1DemographicsRow>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut map = HashMap::with_capacity(512);
        for line in L1_SPEAKERS_TSV.lines().skip(1) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let mut cols = trimmed.split('\t');
            let Some(iso) = cols.next().map(str::trim) else {
                continue;
            };
            let Some(l1_str) = cols.next().map(str::trim) else {
                continue;
            };
            let l2_str = cols.next().map(str::trim).unwrap_or("0");
            let reg_str = cols.next().map(str::trim).unwrap_or("12");
            if let Ok(l1) = l1_str.parse::<u64>() {
                let canon = iso.to_ascii_lowercase();
                if canon.is_empty() || canon.contains('_') {
                    continue;
                }
                let l2 = l2_str.parse::<u64>().unwrap_or(0);
                let macro_region_id = reg_str.parse::<u8>().unwrap_or(12);
                map.entry(canon).or_insert(L1DemographicsRow {
                    l1_speakers: l1,
                    l2_vehicular: l2,
                    macro_region_id,
                });
            }
        }
        map
    })
}

/// Hablantes L1 por lengua fuera de la tabla principal (`(WORLD_L1 - sum_table) / lenguas_restantes`),
/// evitando tanto la subestimación a 0 como la inflación arbitraria de 10,000 * 7,000+.
pub fn residual_l1_per_unlisted_lang(total_living_langs: usize) -> u64 {
    let table = load_l1_speakers_table();
    let table_sum: u64 = table.values().map(|r| r.l1_speakers).sum();
    let remaining_pop = WORLD_L1_POPULATION.saturating_sub(table_sum);
    let unlisted = total_living_langs.saturating_sub(table.len()).max(1) as u64;
    remaining_pop / unlisted
}

/// Devuelve hablantes L1 conservando masa (consulta tabla canónica L1 y si no figura usa residual acotado).
pub fn l1_speakers_for_lang(lang_code: &str, iso639_3: &str) -> u64 {
    let canon = canonical_demographics_iso3(lang_code, iso639_3);
    if canon == "grc" || canon == "epo" {
        return 0;
    }
    if let Some(row) = load_l1_speakers_table().get(&canon) {
        return row.l1_speakers;
    }
    residual_l1_per_unlisted_lang(crate::bible_constants::LIVING_LANGUAGES_ISO639_3).min(45_000)
}

pub fn round2_pct(num: u64, den: u64) -> f64 {
    if den == 0 {
        return 0.0;
    }
    let val = ((num as f64) / (den as f64)) * 100.0;
    ((val.clamp(0.0, 100.0)) * 100.0).round() / 100.0
}

#[derive(Debug, Clone)]
pub struct HrvRegCandidate<'a> {
    pub lang_code: &'a str,
    pub iso639_3: &'a str,
    pub tier: u8,
    pub status: &'a str,
    pub verified_verses: usize,
    pub quarantine_lane: Option<&'a str>,
    pub quarantine_reason: Option<&'a str>,
}

pub fn cost_for_hrv_lane(lane: &str) -> f64 {
    match lane {
        "queued" => 1.0,
        "hygiene" => 2.5,
        "script_fallback" | "zstd_bound" => 3.0,
        "p2_variant" => 4.0,
        "copr_unaudited" => 5.0,
        "hard_fail" | "font_gap" => 10.0,
        "pua_transcoding_required" => 15.0,
        "legal_nd_or_no_open_supply" => 20.0,
        _ => 100.0,
    }
}

/// Clasifica un motivo técnico de cuarentena en un carril HRV accionable y granular (`SLICE-EKO-HRV-08`, `D12-DESB`).
pub fn classify_quarantine_lane(reason: &str) -> &'static str {
    let low = reason.to_ascii_lowercase();
    if low.contains("zstd decompressed output exceeded") || low.contains("zstd_bound") {
        "zstd_bound"
    } else if low.contains("pua")
        || low.contains("u+e")
        || low.contains("u+f")
        || low.contains("u+13b9")
        || low.contains("u+13ba")
    {
        "pua_transcoding_required"
    } else if low.contains("uax#24") || low.contains("uax24") || low.contains("foreign script") {
        "script_fallback"
    } else if low.contains("parenthetical")
        || low.contains("ascii")
        || low.contains("crossref")
        || low.contains("unclosed")
        || low.contains("hygiene")
    {
        "hygiene"
    } else if low.contains("z-score") || low.contains("|z|") || low.contains("p2") {
        "p2_variant"
    } else if low.contains("notdef") || low.contains("font") {
        "font_gap"
    } else {
        "hard_fail"
    }
}

pub use super::vehicular_bridges::{
    active_vehicular_bridge_for_iso, active_vehicular_bridge_rate_for_iso,
    vehicular_bridge_spec_for_iso,
};

fn score_with_vehicular_bridge(
    l1: u64,
    cost: f64,
    iso: &str,
    active_t1_isos: &HashSet<String>,
) -> (f64, Option<String>) {
    let base = ((l1 as f64).sqrt()) / cost;
    if let Some(label) = active_vehicular_bridge_for_iso(iso, active_t1_isos) {
        (base * 0.5, Some(label.to_string()))
    } else {
        (base, None)
    }
}

/// Construye la cascada HRV disjunta de 7 cubetas que particiona exactamente `WORLD_L1_POPULATION`
/// y devuelve Top 10 cuellos accionables ordenados por `sqrt(l1_speakers) / cost_lane`.
pub fn build_hrv_population_waterfall(
    candidates: &[HrvRegCandidate<'_>],
    total_living_langs: usize,
) -> HrvPopulationWaterfall {
    build_hrv_population_waterfall_with_audit(candidates, total_living_langs, 0.0, None)
}

/// Variante audit-aware (`SLICE-EKO-HRV2-14`): separa `copr_unaudited_l1` (desaparece cuando `copr_audit_coverage_pct >= 99.9`)
/// de `legal_nd_or_no_open_supply_l1` (barrera `-ND`, `archaic_hold` o sin oferta abierta verificada).
pub fn build_hrv_population_waterfall_with_audit(
    candidates: &[HrvRegCandidate<'_>],
    total_living_langs: usize,
    copr_audit_coverage_pct: f64,
    audited_iso3: Option<&HashSet<String>>,
) -> HrvPopulationWaterfall {
    let mut active_t1_isos: HashSet<String> = HashSet::with_capacity(96);
    for c in candidates {
        if c.status == "active" && c.tier == 1 {
            active_t1_isos.insert(canonical_demographics_iso3(c.lang_code, c.iso639_3));
        }
    }
    let mut seen_canon = HashSet::with_capacity(candidates.len() + 32);
    let mut t1_pop: u64 = 0;
    let mut t1_cnt: usize = 0;
    let mut t23_pop: u64 = 0;
    let mut t23_cnt: usize = 0;
    let mut queued_pop: u64 = 0;
    let mut queued_cnt: usize = 0;
    let mut quar_pop: u64 = 0;
    let mut quar_cnt: usize = 0;
    let mut legal_pop: u64 = 0;
    let mut legal_cnt: usize = 0;
    let mut copr_unaudited_pop: u64 = 0;
    let mut copr_unaudited_cnt: usize = 0;
    let mut canon_eq_total: f64 = 0.0;
    let mut bottlenecks: Vec<HrvBottleneckItem> = Vec::new();

    // Priorizar estados de mayor cobertura cuando exista más de un registro con mismo ISO canónico.
    let mut sorted: Vec<&HrvRegCandidate<'_>> = candidates.iter().collect();
    sorted.sort_by_key(|c| {
        let rank = match c.status {
            "active" => c.tier,
            "queued" => 4,
            "quarantined" => 5,
            "archaic_hold" => 6,
            _ => 7,
        };
        (rank, std::cmp::Reverse(c.verified_verses), c.lang_code)
    });

    for c in sorted {
        if c.tier == 0 {
            continue;
        }
        let canon = canonical_demographics_iso3(c.lang_code, c.iso639_3);
        if !seen_canon.insert(canon.clone()) {
            continue;
        }
        let l1 = l1_speakers_for_lang(c.lang_code, &canon);
        match c.status {
            "active" => {
                let frac = (c.verified_verses.min(31_102) as f64) / 31_102.0;
                canon_eq_total += (l1 as f64) * frac;
                if c.tier == 1 {
                    t1_pop = t1_pop.saturating_add(l1);
                    t1_cnt += 1;
                } else {
                    t23_pop = t23_pop.saturating_add(l1);
                    t23_cnt += 1;
                }
            }
            "queued" => {
                queued_pop = queued_pop.saturating_add(l1);
                queued_cnt += 1;
                let cost = cost_for_hrv_lane("queued");
                let (priority_score, active_bridge_tier1) =
                    score_with_vehicular_bridge(l1, cost, &canon, &active_t1_isos);
                bottlenecks.push(HrvBottleneckItem {
                    lang_code: c.lang_code.to_string(),
                    iso639_3: canon,
                    tier: c.tier,
                    lane: "queued".to_string(),
                    cost_lane: cost,
                    l1_speakers: l1,
                    priority_score,
                    active_bridge_tier1,
                    reason: "En cola lista para ingesta inmediata".to_string(),
                });
            }
            "quarantined" => {
                quar_pop = quar_pop.saturating_add(l1);
                quar_cnt += 1;
                let lane = c.quarantine_lane.unwrap_or("hygiene");
                let cost = cost_for_hrv_lane(lane);
                let (priority_score, active_bridge_tier1) =
                    score_with_vehicular_bridge(l1, cost, &canon, &active_t1_isos);
                bottlenecks.push(HrvBottleneckItem {
                    lang_code: c.lang_code.to_string(),
                    iso639_3: canon,
                    tier: c.tier,
                    lane: lane.to_string(),
                    cost_lane: cost,
                    l1_speakers: l1,
                    priority_score,
                    active_bridge_tier1,
                    reason: c
                        .quarantine_reason
                        .unwrap_or("Cuarentena tecnica reparable")
                        .chars()
                        .take(120)
                        .collect(),
                });
            }
            "archaic_hold" => {
                legal_pop = legal_pop.saturating_add(l1);
                legal_cnt += 1;
            }
            _ => {}
        }
    }

    // Separar grandes bloques L1 >=1M no registrados en:
    // (5) `copr_unaudited_l1` vs (6) `legal_nd_or_no_open_supply_l1` (barrera -ND / sin oferta 0-ND).
    let audited_complete = copr_audit_coverage_pct >= 99.5;
    let has_audited_set = audited_iso3.is_some_and(|s| !s.is_empty());
    let mut unregistered_major_l1: u64 = 0;
    let mut unregistered_major_cnt: usize = 0;
    for (iso, row) in load_l1_speakers_table() {
        if !seen_canon.contains(iso) && row.l1_speakers >= 1_000_000 {
            if audited_complete || (has_audited_set && audited_iso3.is_some_and(|s| s.contains(iso)))
            {
                legal_pop = legal_pop.saturating_add(row.l1_speakers);
                legal_cnt += 1;
                if row.l1_speakers >= 5_000_000 {
                    let cost = cost_for_hrv_lane("legal_nd_or_no_open_supply");
                    let (priority_score, active_bridge_tier1) =
                        score_with_vehicular_bridge(row.l1_speakers, cost, iso, &active_t1_isos);
                    bottlenecks.push(HrvBottleneckItem {
                        lang_code: iso.clone(),
                        iso639_3: iso.clone(),
                        tier: 1,
                        lane: "legal_nd_or_no_open_supply".to_string(),
                        cost_lane: cost,
                        l1_speakers: row.l1_speakers,
                        priority_score,
                        active_bridge_tier1,
                        reason: "Bloque L1 >=5M sin edicion 0-ND en eBible/Door43 (barrera -ND o sin texto abierto)".to_string(),
                    });
                }
            } else if has_audited_set {
                copr_unaudited_pop = copr_unaudited_pop.saturating_add(row.l1_speakers);
                copr_unaudited_cnt += 1;
                if row.l1_speakers >= 5_000_000 {
                    let cost = cost_for_hrv_lane("copr_unaudited");
                    let (priority_score, active_bridge_tier1) =
                        score_with_vehicular_bridge(row.l1_speakers, cost, iso, &active_t1_isos);
                    bottlenecks.push(HrvBottleneckItem {
                        lang_code: iso.clone(),
                        iso639_3: iso.clone(),
                        tier: 1,
                        lane: "copr_unaudited".to_string(),
                        cost_lane: cost,
                        l1_speakers: row.l1_speakers,
                        priority_score,
                        active_bridge_tier1,
                        reason: "Bloque L1 >=5M pendiente de auditar copr.htm / licencias".to_string(),
                    });
                }
            } else {
                unregistered_major_l1 = unregistered_major_l1.saturating_add(row.l1_speakers);
                unregistered_major_cnt += 1;
                if row.l1_speakers >= 5_000_000 {
                    let cost = cost_for_hrv_lane("copr_unaudited");
                    let (priority_score, active_bridge_tier1) =
                        score_with_vehicular_bridge(row.l1_speakers, cost, iso, &active_t1_isos);
                    bottlenecks.push(HrvBottleneckItem {
                        lang_code: iso.clone(),
                        iso639_3: iso.clone(),
                        tier: 1,
                        lane: "copr_unaudited".to_string(),
                        cost_lane: cost,
                        l1_speakers: row.l1_speakers,
                        priority_score,
                        active_bridge_tier1,
                        reason: "Bloque L1 >=5M sin edicion abierta verificada en cola (auditar copr.htm / licencias)".to_string(),
                    });
                }
            }
        }
    }
    if unregistered_major_cnt > 0 {
        let unaudited_frac = (1.0 - (copr_audit_coverage_pct / 100.0).clamp(0.0, 1.0)).clamp(0.0, 1.0);
        let un_pop = ((unregistered_major_l1 as f64) * unaudited_frac).round() as u64;
        let un_cnt = ((unregistered_major_cnt as f64) * unaudited_frac).round() as usize;
        copr_unaudited_pop = copr_unaudited_pop.saturating_add(un_pop);
        copr_unaudited_cnt += un_cnt;
        legal_pop = legal_pop.saturating_add(unregistered_major_l1.saturating_sub(un_pop));
        legal_cnt += unregistered_major_cnt.saturating_sub(un_cnt);
    }

    let known_sum = t1_pop
        .saturating_add(t23_pop)
        .saturating_add(queued_pop)
        .saturating_add(quar_pop)
        .saturating_add(copr_unaudited_pop)
        .saturating_add(legal_pop);
    let t4_pop = WORLD_L1_POPULATION.saturating_sub(known_sum);
    let t4_cnt = total_living_langs.saturating_sub(
        t1_cnt + t23_cnt + queued_cnt + quar_cnt + copr_unaudited_cnt + legal_cnt,
    );

    bottlenecks.sort_by(|a, b| {
        b.priority_score
            .partial_cmp(&a.priority_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.l1_speakers.cmp(&a.l1_speakers))
    });
    bottlenecks.truncate(10);

    // Eje ortogonal L1 U L2 vehicular sin doble conteo (`D4-DESB`):
    // inclusión-exclusión bottom-up acumulando únicamente hablantes de lenguas NO-T1
    // cuyo puente vehicular en `vehicular_bridges.tsv` esté activo en Tier 1.
    let l1_table = load_l1_speakers_table();
    let mut non_t1_bridge_reach: u64 = 0;
    for (iso, row) in l1_table {
        if active_t1_isos.contains(iso) {
            continue;
        }
        if let Some((_, rate)) = active_vehicular_bridge_rate_for_iso(iso, &active_t1_isos) {
            let gained = ((row.l1_speakers as f64) * rate).round() as u64;
            non_t1_bridge_reach = non_t1_bridge_reach.saturating_add(gained);
        }
    }
    for canon in &seen_canon {
        if active_t1_isos.contains(canon) || l1_table.contains_key(canon) {
            continue;
        }
        if let Some((_, rate)) = active_vehicular_bridge_rate_for_iso(canon, &active_t1_isos) {
            let l1 = l1_speakers_for_lang(canon, canon);
            let gained = ((l1 as f64) * rate).round() as u64;
            non_t1_bridge_reach = non_t1_bridge_reach.saturating_add(gained);
        }
    }
    let functional_vehicular_reach_l1_l2 = t1_pop
        .saturating_add(non_t1_bridge_reach.min(WORLD_L1_POPULATION.saturating_sub(t1_pop)))
        .min(WORLD_L1_POPULATION);
    let pct_world_functional_l1_l2 =
        round2_pct(functional_vehicular_reach_l1_l2, WORLD_L1_POPULATION);

    let canon_eq_u64 = canon_eq_total.round().min(WORLD_L1_POPULATION as f64) as u64;
    let buckets = vec![
        HrvWaterfallBucket {
            id: "t1_full_l1".to_string(),
            label: "Cobertura Plena Tier 1 (66 libros)".to_string(),
            l1_speakers: t1_pop,
            pct_world_l1: round2_pct(t1_pop, WORLD_L1_POPULATION),
            language_count: t1_cnt,
        },
        HrvWaterfallBucket {
            id: "t2_t3_partial_l1".to_string(),
            label: "Cobertura Parcial Activa (T2/T3)".to_string(),
            l1_speakers: t23_pop,
            pct_world_l1: round2_pct(t23_pop, WORLD_L1_POPULATION),
            language_count: t23_cnt,
        },
        HrvWaterfallBucket {
            id: "queued_ready_l1".to_string(),
            label: "Cola Abierta Lista (0-ND)".to_string(),
            l1_speakers: queued_pop,
            pct_world_l1: round2_pct(queued_pop, WORLD_L1_POPULATION),
            language_count: queued_cnt,
        },
        HrvWaterfallBucket {
            id: "quarantine_repairable_l1".to_string(),
            label: "Atrapada en Cuarentena Tecnica Reparable".to_string(),
            l1_speakers: quar_pop,
            pct_world_l1: round2_pct(quar_pop, WORLD_L1_POPULATION),
            language_count: quar_cnt,
        },
        HrvWaterfallBucket {
            id: "copr_unaudited_l1".to_string(),
            label: "Oferta >=1M L1 Pendiente de Auditoria copr.htm".to_string(),
            l1_speakers: copr_unaudited_pop,
            pct_world_l1: round2_pct(copr_unaudited_pop, WORLD_L1_POPULATION),
            language_count: copr_unaudited_cnt,
        },
        HrvWaterfallBucket {
            id: "legal_nd_or_no_open_supply_l1".to_string(),
            label: "Barrera Legal -ND / Archaic / Sin Oferta Abierta Verificada".to_string(),
            l1_speakers: legal_pop,
            pct_world_l1: round2_pct(legal_pop, WORLD_L1_POPULATION),
            language_count: legal_cnt,
        },
        HrvWaterfallBucket {
            id: "t4_oral_frontier_l1".to_string(),
            label: "Resto <1M L1 + Frontera Oral T4 + Residuo Censal".to_string(),
            l1_speakers: t4_pop,
            pct_world_l1: round2_pct(t4_pop, WORLD_L1_POPULATION),
            language_count: t4_cnt,
        },
    ];

    HrvPopulationWaterfall {
        world_l1_total: WORLD_L1_POPULATION,
        canon_equivalent_l1_total: canon_eq_u64,
        pct_world_canon_equivalent_l1: round2_pct(canon_eq_u64, WORLD_L1_POPULATION),
        functional_vehicular_reach_l1_l2,
        pct_world_functional_l1_l2,
        buckets,
        top_bottlenecks: bottlenecks,
        next_best_actions: Vec::new(),
    }
}

/// Fórmula ejecutable de 3 carriles (`HRV-4`):
/// `ROI = ((L1 + bonus_país).sqrt() * tier_weight * P_calidad * descuento_puente) / (costo_ejec * (ΔKB / 8.0))`
pub fn compute_next_best_actions(
    active_t1_isos: &HashSet<String>,
    active_t2_t3_isos: &HashSet<String>,
    open_probe_moves: &[OpenProbeMoveInput],
    quarantine_hygiene_moves: &[(String, String, u8, u64, String)],
) -> Vec<HrvActionableMove> {
    let mut ranked = compute_next_best_actions_ranked(
        active_t1_isos,
        active_t2_t3_isos,
        open_probe_moves,
        quarantine_hygiene_moves,
    );
    ranked.truncate(15);
    ranked
}

fn compute_next_best_actions_ranked(
    active_t1_isos: &HashSet<String>,
    active_t2_t3_isos: &HashSet<String>,
    open_probe_moves: &[OpenProbeMoveInput],
    quarantine_hygiene_moves: &[(String, String, u8, u64, String)],
) -> Vec<HrvActionableMove> {
    use std::collections::HashMap;
    const SYNTH_HIGH_RESOURCE_ISOS: &[&str] = &[
        "ron", "pol", "ces", "hun", "ell", "bul", "swe", "dan", "slv", "mkd", "als", "kat",
        "khm", "khk", "uzn", "kaz", "isl", "heb", "lit", "slk", "fin", "nob", "ekk",
    ];

    let mut best_by_iso: HashMap<String, HrvActionableMove> = HashMap::new();
    let score_fn = |l1: u64,
                    tier: u8,
                    unlocks_country: bool,
                    p_quality: f64,
                    cost_exec: f64,
                    est_web_kb: f64,
                    has_bridge: bool| -> f64 {
        let country_bonus = if unlocks_country { 20_000_000.0 } else { 0.0 };
        let tier_weight = match tier {
            1 => 1.0,
            2 => 0.65,
            _ => 0.15,
        };
        let bridge_discount = if has_bridge { 0.5 } else { 1.0 };
        let kb_norm = (est_web_kb / 8.0).max(0.5);
        ((l1 as f64 + country_bonus).sqrt() * tier_weight * p_quality * bridge_discount)
            / (cost_exec * kb_norm)
    };
    fn upsert_action_move(
        map: &mut HashMap<String, HrvActionableMove>,
        mv: HrvActionableMove,
    ) {
        map.entry(mv.iso639_3.clone())
            .and_modify(|prev| {
                if mv.roi_score > prev.roi_score {
                    *prev = mv.clone();
                }
            })
            .or_insert(mv);
    }

    // Track 1: Oferta abierta humana 0-NC/0-ND (Fetch.Bible / Door43)
    for m in open_probe_moves {
        let canon = canonical_demographics_iso3(&m.lang_code, &m.iso639_3);
        if canon.is_empty() || active_t1_isos.contains(&canon) {
            continue;
        }
        if canon == "ron" && m.tier == 3 {
            continue;
        }
        if m.tier > 1 && active_t2_t3_isos.contains(&canon) {
            continue;
        }
        let l1 = if m.l1_speakers > 0 {
            m.l1_speakers
        } else {
            l1_speakers_for_lang(&m.lang_code, &canon)
        };
        let unlocks_country = super::country_noahs_ark::language_unlocks_uncovered_country(
            &m.lang_code,
            &canon,
            active_t1_isos,
            active_t2_t3_isos,
        );
        let bridge = active_vehicular_bridge_for_iso(&canon, active_t1_isos).map(str::to_string);
        let p_quality = 1.0;
        let cost_exec = match m.tier {
            1 => 1.5,
            2 => 2.0,
            _ => 3.5,
        };
        let est_web_kb = 8.0;
        let roi_score = score_fn(
            l1,
            m.tier,
            unlocks_country,
            p_quality,
            cost_exec,
            est_web_kb,
            bridge.is_some(),
        );
        upsert_action_move(&mut best_by_iso, HrvActionableMove {
            lang_code: m.lang_code.clone(),
            iso639_3: canon,
            tier: m.tier,
            track: "track1_open_human".to_string(),
            source_id: m.source_id.clone(),
            l1_speakers: l1,
            unlocks_country,
            p_quality,
            cost_exec,
            est_web_kb,
            roi_score,
            active_bridge_tier1: bridge,
            reason: format!(
                "Oferta abierta humana ({}, {}) lista en Carril 1",
                m.source_id, m.spdx_license
            ),
        });
    }

    // Track 1: Rescates lossless de cuarentena (solo hygiene / script_fallback, 0 PUA)
    for (lc, raw_iso, tier, l1_in, lane) in quarantine_hygiene_moves {
        if lane != "hygiene" && lane != "script_fallback" {
            continue;
        }
        let canon = canonical_demographics_iso3(lc, raw_iso);
        if canon.is_empty() || active_t1_isos.contains(&canon) {
            continue;
        }
        if *tier > 1 && active_t2_t3_isos.contains(&canon) {
            continue;
        }
        let l1 = if *l1_in > 0 {
            *l1_in
        } else {
            l1_speakers_for_lang(lc, &canon)
        };
        let unlocks_country = super::country_noahs_ark::language_unlocks_uncovered_country(
            lc,
            &canon,
            active_t1_isos,
            active_t2_t3_isos,
        );
        let bridge = active_vehicular_bridge_for_iso(&canon, active_t1_isos).map(str::to_string);
        let p_quality = 0.95;
        let cost_exec = 2.5;
        let est_web_kb = 8.0;
        let roi_score = score_fn(
            l1,
            *tier,
            unlocks_country,
            p_quality,
            cost_exec,
            est_web_kb,
            bridge.is_some(),
        );
        upsert_action_move(&mut best_by_iso, HrvActionableMove {
            lang_code: lc.clone(),
            iso639_3: canon,
            tier: *tier,
            track: "track1_open_human".to_string(),
            source_id: format!("quarantine_{lane}"),
            l1_speakers: l1,
            unlocks_country,
            p_quality,
            cost_exec,
            est_web_kb,
            roi_score,
            active_bridge_tier1: bridge,
            reason: format!("Rescate técnico lossless ({lane}) en Carril 1"),
        });
    }

    // Track 2: Ruta sintética soberana desde Tier 0 (altos recursos digitales)
    for &iso in SYNTH_HIGH_RESOURCE_ISOS {
        let canon = canonical_demographics_iso3(iso, iso);
        if active_t1_isos.contains(&canon) {
            continue;
        }
        let l1 = l1_speakers_for_lang(&canon, &canon);
        let unlocks_country = super::country_noahs_ark::language_unlocks_uncovered_country(
            &canon,
            &canon,
            active_t1_isos,
            active_t2_t3_isos,
        );
        let bridge = active_vehicular_bridge_for_iso(&canon, active_t1_isos).map(str::to_string);
        let has_nt = active_t2_t3_isos.contains(&canon);
        let p_quality = 0.85;
        let cost_exec = if has_nt { 8.0 } else { 10.0 };
        let est_web_kb = 8.0;
        let roi_score = score_fn(
            l1,
            1,
            unlocks_country,
            p_quality,
            cost_exec,
            est_web_kb,
            bridge.is_some(),
        );
        let source_id = if has_nt {
            "tier0_synth_nt_anchored"
        } else {
            "tier0_synth_pilot"
        };
        upsert_action_move(&mut best_by_iso, HrvActionableMove {
            lang_code: canon.clone(),
            iso639_3: canon,
            tier: 1,
            track: "track2_synth_tier0".to_string(),
            source_id: source_id.to_string(),
            l1_speakers: l1,
            unlocks_country,
            p_quality,
            cost_exec,
            est_web_kb,
            roi_score,
            active_bridge_tier1: bridge,
            reason: if has_nt {
                "T1-S Sintética anclada a Tier 0 + NT humano existente · en revisión humana".to_string()
            } else {
                "T1-S Sintética anclada a Tier 0 · en revisión humana".to_string()
            },
        });
    }

    // Track 3: Muro legal -ND / bajos recursos (Horizonte 2 pull)
    for (iso, row) in load_l1_speakers_table() {
        if row.l1_speakers < 5_000_000
            || active_t1_isos.contains(iso)
            || best_by_iso.contains_key(iso)
        {
            continue;
        }
        let unlocks_country = super::country_noahs_ark::language_unlocks_uncovered_country(
            iso,
            iso,
            active_t1_isos,
            active_t2_t3_isos,
        );
        let bridge = active_vehicular_bridge_for_iso(iso, active_t1_isos).map(str::to_string);
        let p_quality = 0.25;
        let cost_exec = 25.0;
        let est_web_kb = 8.0;
        let roi_score = score_fn(
            row.l1_speakers,
            1,
            unlocks_country,
            p_quality,
            cost_exec,
            est_web_kb,
            bridge.is_some(),
        );
        upsert_action_move(&mut best_by_iso, HrvActionableMove {
            lang_code: iso.clone(),
            iso639_3: iso.clone(),
            tier: 1,
            track: "track3_nd_or_pull".to_string(),
            source_id: "nd_wall_or_pull".to_string(),
            l1_speakers: row.l1_speakers,
            unlocks_country,
            p_quality,
            cost_exec,
            est_web_kb,
            roi_score,
            active_bridge_tier1: bridge,
            reason: "Muro legal -ND / bajos recursos (Horizonte 2 pull a $0/mes)".to_string(),
        });
    }

    let mut ranked: Vec<HrvActionableMove> = best_by_iso.into_values().collect();
    ranked.sort_by(|a, b| {
        b.roi_score
            .partial_cmp(&a.roi_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.l1_speakers.cmp(&a.l1_speakers))
            .then_with(|| a.iso639_3.cmp(&b.iso639_3))
    });
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hrv01_l1_mass_conservation_and_macro_exclusion() {
        let tbl = load_l1_speakers_table();
        assert!(
            tbl.len() >= 220,
            "L1 speakers table must cover >= 220 distinct languages, got {}",
            tbl.len()
        );
        for forbidden_macro in ["ara", "zho", "swa", "fas", "msa"] {
            assert!(
                !tbl.contains_key(forbidden_macro),
                "Macrolanguage '{}' must not coexist as raw row with individual leaves",
                forbidden_macro
            );
        }
        assert_eq!(canonical_demographics_iso3("es", "spa"), "spa");
        assert_eq!(canonical_demographics_iso3("ar", "ara"), "arb");
        assert_eq!(canonical_demographics_iso3("zh-Hans", "zho"), "cmn");

        let sum_l1: u64 = tbl.values().map(|r| r.l1_speakers).sum();
        assert!(
            sum_l1 < WORLD_L1_POPULATION,
            "Explicit L1 sum ({}) must stay strictly <= WORLD_L1_POPULATION ({})",
            sum_l1,
            WORLD_L1_POPULATION
        );
        assert!(
            sum_l1 >= 5_500_000_000,
            "Explicit L1 table must cover >= 5.5B L1 humanity, got {}",
            sum_l1
        );
    }

    #[test]
    fn test_hrv02_canon_weighted_l1_prevents_tier3_inflation() {
        let candidates = vec![
            HrvRegCandidate {
                lang_code: "es",
                iso639_3: "spa",
                tier: 1,
                status: "active",
                verified_verses: 31_102,
                quarantine_lane: None,
                quarantine_reason: None,
            },
            HrvRegCandidate {
                lang_code: "hin_t3",
                iso639_3: "hin",
                tier: 3,
                status: "active",
                verified_verses: 678,
                quarantine_lane: None,
                quarantine_reason: None,
            },
            HrvRegCandidate {
                lang_code: "mya",
                iso639_3: "mya",
                tier: 1,
                status: "quarantined",
                verified_verses: 0,
                quarantine_lane: Some("hygiene"),
                quarantine_reason: Some("P3 ASCII leak in RUT.4.10"),
            },
        ];
        let wf = build_hrv_population_waterfall(&candidates, 7_164);
        let bucket_sum: u64 = wf.buckets.iter().map(|b| b.l1_speakers).sum();
        assert_eq!(bucket_sum, WORLD_L1_POPULATION);
        // hin_t3 solo aporta ~678/31102 de sus 345M al equivalente canonico, nunca 345M plenos.
        let spa_l1 = l1_speakers_for_lang("es", "spa");
        assert!(wf.canon_equivalent_l1_total > spa_l1);
        assert!(wf.canon_equivalent_l1_total < spa_l1 + 15_000_000);
        assert!(wf.top_bottlenecks.iter().any(|b| b.lang_code == "mya"));
    }

    #[test]
    fn test_hrv2_14_seven_buckets_conserve_world_l1_and_zero_unaudited_at_100pct() {
        let candidates = vec![HrvRegCandidate {
            lang_code: "es",
            iso639_3: "spa",
            tier: 1,
            status: "active",
            verified_verses: 31_102,
            quarantine_lane: None,
            quarantine_reason: None,
        }];
        let wf_full = build_hrv_population_waterfall_with_audit(&candidates, 7_164, 100.0, None);
        assert_eq!(wf_full.buckets.len(), 7);
        assert_eq!(
            wf_full.buckets.iter().map(|b| b.l1_speakers).sum::<u64>(),
            WORLD_L1_POPULATION
        );
        assert_eq!(
            wf_full.buckets.iter().map(|b| b.language_count).sum::<usize>(),
            7_164
        );
        let unaudited = wf_full
            .buckets
            .iter()
            .find(|b| b.id == "copr_unaudited_l1")
            .unwrap();
        let legal_nd = wf_full
            .buckets
            .iter()
            .find(|b| b.id == "legal_nd_or_no_open_supply_l1")
            .unwrap();
        assert_eq!(unaudited.l1_speakers, 0);
        assert_eq!(unaudited.language_count, 0);
        assert!(legal_nd.l1_speakers > 0);
        assert!(
            wf_full
                .top_bottlenecks
                .iter()
                .all(|b| b.lane != "copr_unaudited")
        );

        let wf_near_full = build_hrv_population_waterfall_with_audit(&candidates, 7_164, 99.7, None);
        assert_eq!(
            wf_near_full
                .buckets
                .iter()
                .find(|b| b.id == "copr_unaudited_l1")
                .unwrap()
                .l1_speakers,
            0
        );

        let wf_partial = build_hrv_population_waterfall_with_audit(&candidates, 7_164, 50.0, None);
        assert_eq!(wf_partial.buckets.len(), 7);
        assert_eq!(
            wf_partial.buckets.iter().map(|b| b.l1_speakers).sum::<u64>(),
            WORLD_L1_POPULATION
        );
        assert!(
            wf_partial
                .buckets
                .iter()
                .find(|b| b.id == "copr_unaudited_l1")
                .unwrap()
                .l1_speakers
                > 0
        );
    }

    #[test]
    fn test_b1_rc_vehicular_reach_orthogonal_to_l1_mass_conservation() {
        let with_spa_and_hin = vec![
            HrvRegCandidate {
                lang_code: "es",
                iso639_3: "spa",
                tier: 1,
                status: "active",
                verified_verses: 31_102,
                quarantine_lane: None,
                quarantine_reason: None,
            },
            HrvRegCandidate {
                lang_code: "hi",
                iso639_3: "hin",
                tier: 1,
                status: "active",
                verified_verses: 31_102,
                quarantine_lane: None,
                quarantine_reason: None,
            },
            HrvRegCandidate {
                lang_code: "bn",
                iso639_3: "ben",
                tier: 1,
                status: "queued",
                verified_verses: 0,
                quarantine_lane: None,
                quarantine_reason: None,
            },
        ];
        let wf = build_hrv_population_waterfall(&with_spa_and_hin, 7_164);
        assert_eq!(
            wf.buckets.iter().map(|b| b.l1_speakers).sum::<u64>(),
            WORLD_L1_POPULATION
        );
        let t1_l1 = wf
            .buckets
            .iter()
            .find(|b| b.id == "t1_full_l1")
            .unwrap()
            .l1_speakers;
        assert!(wf.functional_vehicular_reach_l1_l2 > t1_l1);
        assert!(wf.functional_vehicular_reach_l1_l2 <= WORLD_L1_POPULATION);
        let ben_item = wf
            .top_bottlenecks
            .iter()
            .find(|b| b.iso639_3 == "ben")
            .expect("ben queued bottleneck in top 10");
        assert_eq!(
            ben_item.active_bridge_tier1.as_deref(),
            Some("hin (Hindi)")
        );

        let without_hin = vec![HrvRegCandidate {
            lang_code: "bn",
            iso639_3: "ben",
            tier: 1,
            status: "queued",
            verified_verses: 0,
            quarantine_lane: None,
            quarantine_reason: None,
        }];
        let wf_no_bridge = build_hrv_population_waterfall(&without_hin, 7_164);
        let ben_no_bridge = wf_no_bridge
            .top_bottlenecks
            .iter()
            .find(|b| b.iso639_3 == "ben")
            .expect("ben queued bottleneck without bridge");
        assert!(ben_no_bridge.active_bridge_tier1.is_none());
        assert!(ben_item.priority_score < ben_no_bridge.priority_score);

        // Verificar cero doble conteo (`D4-DESB`): el alcance vehicular jamás excede T1 + población NO-T1 ponderada.
        let pnb_l1 = l1_speakers_for_lang("pnb", "pnb");
        let with_urd = vec![HrvRegCandidate {
            lang_code: "ur",
            iso639_3: "urd",
            tier: 1,
            status: "active",
            verified_verses: 31_102,
            quarantine_lane: None,
            quarantine_reason: None,
        }];
        let wf_urd = build_hrv_population_waterfall(&with_urd, 7_164);
        let urd_t1_l1 = wf_urd.buckets.iter().find(|b| b.id == "t1_full_l1").unwrap().l1_speakers;
        assert!(wf_urd.functional_vehicular_reach_l1_l2 >= urd_t1_l1 + ((pnb_l1 as f64) * 0.70) as u64);

        let mut active_set = HashSet::new();
        assert_eq!(active_vehicular_bridge_for_iso("stp", &active_set), None);
        active_set.insert("spa".to_string());
        assert_eq!(
            active_vehicular_bridge_for_iso("stp", &active_set),
            Some("spa (Español)")
        );
        active_set.insert("urd".to_string());
        assert_eq!(
            active_vehicular_bridge_for_iso("pnb", &active_set),
            Some("urd (Urdu)")
        );
        assert_eq!(
            classify_quarantine_lane("P3 UAX#24 failure: cross-script codepoint U+E2FA in gmv (Ethi)"),
            "pua_transcoding_required"
        );
    }

    #[test]
    fn test_hrv4_three_track_roi_ranks_open_human_above_synth_and_nd_wall() {
        let active_t1: HashSet<String> = ["eng", "spa", "fra", "hin", "urd"]
            .into_iter()
            .map(str::to_string)
            .collect();
        let active_t2_t3: HashSet<String> = ["pol"].into_iter().map(str::to_string).collect();
        let open_moves = vec![
            OpenProbeMoveInput {
                iso639_3: "mai".to_string(),
                lang_code: "mai".to_string(),
                tier: 2,
                source_id: "mai_erv".to_string(),
                spdx_license: "CC-BY-SA-4.0".to_string(),
                l1_speakers: 34_000_000,
            },
            OpenProbeMoveInput {
                iso639_3: "bis".to_string(),
                lang_code: "bis".to_string(),
                tier: 1,
                source_id: "bis_obb".to_string(),
                spdx_license: "CC-BY-SA-4.0".to_string(),
                l1_speakers: 40_000,
            },
        ];
        let top15 = compute_next_best_actions(&active_t1, &active_t2_t3, &open_moves, &[]);
        assert_eq!(top15.len(), 15);
        assert!(!top15.iter().any(|m| m.iso639_3 == "amh"), "Track 3 -ND no debe desplazar al Top 15 de Carril 1/2");
        let ranked = compute_next_best_actions_ranked(&active_t1, &active_t2_t3, &open_moves, &[]);
        let find_mv = |iso: &str| ranked.iter().find(|m| m.iso639_3 == iso).unwrap();
        let bis = find_mv("bis");
        let mai = find_mv("mai");
        let pol = find_mv("pol");
        let ron = find_mv("ron");
        let amh = find_mv("amh");
        assert_eq!(bis.track, "track1_open_human");
        assert_eq!(mai.track, "track1_open_human");
        assert!(bis.unlocks_country);
        assert_eq!(pol.track, "track2_synth_tier0");
        assert_eq!(pol.cost_exec, 8.0);
        assert_eq!(ron.cost_exec, 10.0);
        assert_eq!(amh.track, "track3_nd_or_pull");
        assert!(bis.roi_score > pol.roi_score);
        assert!(mai.roi_score > ron.roi_score);
        assert!(ron.roi_score > amh.roi_score);
    }
}
