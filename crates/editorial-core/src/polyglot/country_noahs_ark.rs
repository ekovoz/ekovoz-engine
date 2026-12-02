//! Auditoría país por país (`ISO 3166-1`, `200` países/territorios) como 4º eje ortogonal del Arca de Noé (`D1-GEO..D8-GEO`).
//! Separa 5 estados mutuamente excluyentes sin sesgo poscolonial ni co-nacional:
//! `T1Majority` (L1 #1 del país en T1), `T1CoNational` (otra lengua co-nacional en T1; falta L1 #1),
//! `T2T3Native`, `VehicularOnly` y `UncoveredZero`.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::OnceLock;

use super::population_hrv::{WORLD_L1_POPULATION, canonical_demographics_iso3};
use super::vehicular_bridges::vehicular_bridge_spec_for_iso;

static ISO3166_COUNTRIES_TSV: &str =
    include_str!("../../../../obras/biblia/indices/iso3166_countries.tsv");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountrySpecRow {
    pub iso2: &'static str,
    pub name_es: &'static str,
    pub name_en: &'static str,
    pub population: u64,
    pub macro_region_id: u8,
    pub primary_l1_iso3: Vec<&'static str>,
    pub official_vehicular_iso3: Option<&'static str>,
    pub base_gap_cause: CountryGapCause,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CountryCoverageStatus {
    T1Majority,
    T1CoNational,
    T2T3Native,
    VehicularOnly,
    UncoveredZero,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CountryGapCause {
    CoveredT1Majority,
    DiglossiaLiteraryBridge,
    LegalNdWall,
    ReservedSyntheticPipeline,
    StructuralOpenGap,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountryCoverageEntry {
    pub iso2: String,
    pub name_es: String,
    pub name_en: String,
    pub population: u64,
    pub macro_region_id: u8,
    pub primary_l1_iso3: Vec<String>,
    pub official_vehicular_iso3: Option<String>,
    pub status: CountryCoverageStatus,
    pub gap_cause: CountryGapCause,
    pub matched_pack_iso3: Option<String>,
    pub matched_bridge_iso3: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CountryGapCauseSummary {
    pub gap_cause: CountryGapCause,
    pub label: String,
    pub country_count: usize,
    pub pct_countries: f64,
    pub population: u64,
    pub pct_population: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CountryMacroRegionSummary {
    pub macro_region_id: u8,
    pub region_name_es: String,
    pub region_name_en: String,
    pub country_count: usize,
    pub population: u64,
    pub pct_world_population: f64,
    pub t1_majority_countries: usize,
    pub t1_majority_population: u64,
    pub pct_region_t1_majority_population: f64,
    pub t1_co_national_population: u64,
    pub t2_t3_native_population: u64,
    pub vehicular_only_population: u64,
    pub uncovered_zero_countries: usize,
    pub uncovered_zero_population: u64,
    pub structural_open_gap_countries: usize,
    pub structural_open_gap_population: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CountryStatusSummary {
    pub status: CountryCoverageStatus,
    pub label: String,
    pub country_count: usize,
    pub pct_countries: f64,
    pub population: u64,
    pub pct_population: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CountryNoahsArkReport {
    pub schema_version: String,
    pub total_countries: usize,
    pub total_population: u64,
    pub t1_majority_countries: usize,
    pub pct_t1_majority_countries: f64,
    pub t1_majority_population: u64,
    pub pct_t1_majority_population: f64,
    pub t1_co_national_countries: usize,
    pub pct_t1_co_national_countries: f64,
    pub t1_co_national_population: u64,
    pub pct_t1_co_national_population: f64,
    pub t1_native_countries: usize,
    pub pct_t1_native_countries: f64,
    pub t1_native_population: u64,
    pub pct_t1_native_population: f64,
    pub active_native_countries: usize,
    pub pct_active_native_countries: f64,
    pub vehicular_only_countries: usize,
    pub uncovered_zero_countries: usize,
    pub pct_uncovered_zero_countries: f64,
    pub uncovered_zero_population: u64,
    pub pct_uncovered_zero_population: f64,
    pub buckets: Vec<CountryStatusSummary>,
    pub gap_cause_buckets: Vec<CountryGapCauseSummary>,
    #[serde(default)]
    pub macro_regions: Vec<CountryMacroRegionSummary>,
    pub top_priority_gaps: Vec<CountryCoverageEntry>,
    pub countries: Vec<CountryCoverageEntry>,
}

fn macro_region_labels(macro_region_id: u8) -> (&'static str, &'static str) {
    match macro_region_id {
        1 => ("Latinoamérica y Caribe", "Latin America & Caribbean"),
        2 => ("Norteamérica", "North America"),
        3 => ("Europa Occidental y Mediterráneo", "Western Europe & Mediterranean"),
        4 => ("Europa Oriental y Balcanes", "Eastern Europe & Balkans"),
        5 => ("Asia Central y Cáucaso", "Central Asia & Caucasus"),
        6 => ("Oriente Medio", "Middle East"),
        7 => ("Norte de África, Cuerno y Sahel", "North Africa, Horn & Sahel"),
        8 => ("África Subsahariana", "Sub-Saharan Africa"),
        9 => ("Asia del Sur", "South Asia"),
        10 => ("Asia Oriental", "East Asia"),
        11 => ("Sudeste Asiático", "Southeast Asia"),
        _ => ("Oceanía y Pacífico", "Oceania & Pacific"),
    }
}

fn round2_geo(num: u64, den: u64) -> f64 {
    if den == 0 {
        0.0
    } else {
        (((num as f64 / den as f64) * 100.0).clamp(0.0, 100.0) * 100.0).round() / 100.0
    }
}

pub fn load_iso3166_countries() -> &'static [CountrySpecRow] {
    static CACHE: OnceLock<Vec<CountrySpecRow>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut rows = Vec::with_capacity(200);
        for line in ISO3166_COUNTRIES_TSV.lines().skip(1) {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let mut cols = trimmed.split('\t');
            let Some(iso2) = cols.next().map(str::trim).filter(|s| !s.is_empty()) else {
                continue;
            };
            let name_es = cols.next().map(str::trim).unwrap_or(iso2);
            let name_en = cols.next().map(str::trim).unwrap_or(name_es);
            let population = cols
                .next()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
            let macro_region_id = cols
                .next()
                .and_then(|s| s.trim().parse::<u8>().ok())
                .unwrap_or(1)
                .clamp(1, 12);
            let primary_l1_iso3: Vec<&'static str> = cols
                .next()
                .unwrap_or("")
                .split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("none"))
                .collect();
            let raw_veh = cols.next().map(str::trim).unwrap_or("none");
            let official_vehicular_iso3 =
                if raw_veh.is_empty() || raw_veh.eq_ignore_ascii_case("none") {
                    None
                } else {
                    Some(raw_veh)
                };
            let base_gap_cause = match cols.next().map(str::trim).unwrap_or("legal_nd_wall") {
                "covered_t1_majority" => CountryGapCause::CoveredT1Majority,
                "diglossia_literary_bridge" => CountryGapCause::DiglossiaLiteraryBridge,
                "reserved_synthetic_pipeline" => CountryGapCause::ReservedSyntheticPipeline,
                "structural_open_gap" => CountryGapCause::StructuralOpenGap,
                _ => CountryGapCause::LegalNdWall,
            };
            rows.push(CountrySpecRow {
                iso2,
                name_es,
                name_en,
                population,
                macro_region_id,
                primary_l1_iso3,
                official_vehicular_iso3,
                base_gap_cause,
            });
        }
        rows
    })
}

fn classify_country(
    row: &CountrySpecRow,
    active_t1_isos: &HashSet<String>,
    active_t2_t3_isos: &HashSet<String>,
) -> CountryCoverageEntry {
    let mut matched_pack_iso3 = None;
    let mut matched_bridge_iso3 = None;

    let first_t1 = row
        .primary_l1_iso3
        .first()
        .map(|raw| canonical_demographics_iso3("", raw))
        .filter(|c| active_t1_isos.contains(c));

    let status = if let Some(first_canon) = first_t1 {
        matched_pack_iso3 = Some(first_canon);
        CountryCoverageStatus::T1Majority
    } else {
        for raw in row.primary_l1_iso3.iter().skip(1) {
            let c = canonical_demographics_iso3("", raw);
            if active_t1_isos.contains(&c) {
                matched_pack_iso3 = Some(c);
                break;
            }
        }
        if matched_pack_iso3.is_some() {
            CountryCoverageStatus::T1CoNational
        } else {
            for raw in &row.primary_l1_iso3 {
                let c = canonical_demographics_iso3("", raw);
                if active_t2_t3_isos.contains(&c) {
                    matched_pack_iso3 = Some(c);
                    break;
                }
            }
            if matched_pack_iso3.is_some() {
                CountryCoverageStatus::T2T3Native
            } else {
                if let Some(veh) = row.official_vehicular_iso3 {
                    let cv = canonical_demographics_iso3("", veh);
                    if active_t1_isos.contains(&cv) {
                        matched_bridge_iso3 = Some(cv);
                    }
                }
                if matched_bridge_iso3.is_none() {
                    for raw in &row.primary_l1_iso3 {
                        let c = canonical_demographics_iso3("", raw);
                        if let Some((bridge, _)) = vehicular_bridge_spec_for_iso(&c) {
                            let cb = canonical_demographics_iso3("", bridge);
                            if active_t1_isos.contains(&cb) {
                                matched_bridge_iso3 = Some(cb);
                                break;
                            }
                        }
                    }
                }
                if matched_bridge_iso3.is_some() {
                    CountryCoverageStatus::VehicularOnly
                } else {
                    CountryCoverageStatus::UncoveredZero
                }
            }
        }
    };

    let gap_cause = if status == CountryCoverageStatus::T1Majority {
        CountryGapCause::CoveredT1Majority
    } else {
        row.base_gap_cause
    };

    CountryCoverageEntry {
        iso2: row.iso2.to_string(),
        name_es: row.name_es.to_string(),
        name_en: row.name_en.to_string(),
        population: row.population,
        macro_region_id: row.macro_region_id,
        primary_l1_iso3: row
            .primary_l1_iso3
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        official_vehicular_iso3: row.official_vehicular_iso3.map(str::to_string),
        status,
        gap_cause,
        matched_pack_iso3,
        matched_bridge_iso3,
    }
}

/// Calcula el reporte soberano país por país (`200` países/territorios `ISO 3166-1`, 5 estados estrictos).
pub fn compute_country_noahs_ark_report(
    active_t1_isos: &HashSet<String>,
    active_t2_t3_isos: &HashSet<String>,
) -> CountryNoahsArkReport {
    let specs = load_iso3166_countries();
    let total_countries = specs.len();
    let mut total_population = 0u64;
    let mut t1_maj_cnt = 0usize;
    let mut t1_maj_pop = 0u64;
    let mut t1_con_cnt = 0usize;
    let mut t1_con_pop = 0u64;
    let mut t23_cnt = 0usize;
    let mut t23_pop = 0u64;
    let mut veh_cnt = 0usize;
    let mut veh_pop = 0u64;
    let mut unc_cnt = 0usize;
    let mut unc_pop = 0u64;

    let mut gc_counts = [0usize; 5];
    let mut gc_pops = [0u64; 5];
    #[derive(Default, Clone, Copy)]
    struct RegionAccum {
        country_count: usize,
        population: u64,
        t1_majority_countries: usize,
        t1_majority_population: u64,
        t1_co_national_population: u64,
        t2_t3_native_population: u64,
        vehicular_only_population: u64,
        uncovered_zero_countries: usize,
        uncovered_zero_population: u64,
        structural_open_gap_countries: usize,
        structural_open_gap_population: u64,
    }
    let mut reg_accums = [RegionAccum::default(); 12];

    let mut countries = Vec::with_capacity(total_countries);
    for row in specs {
        let entry = classify_country(row, active_t1_isos, active_t2_t3_isos);
        total_population = total_population.saturating_add(entry.population);
        let r_idx = (entry.macro_region_id.clamp(1, 12) - 1) as usize;
        reg_accums[r_idx].country_count += 1;
        reg_accums[r_idx].population = reg_accums[r_idx].population.saturating_add(entry.population);
        if entry.gap_cause == CountryGapCause::StructuralOpenGap {
            reg_accums[r_idx].structural_open_gap_countries += 1;
            reg_accums[r_idx].structural_open_gap_population =
                reg_accums[r_idx].structural_open_gap_population.saturating_add(entry.population);
        }
        let gc_idx = match entry.gap_cause {
            CountryGapCause::CoveredT1Majority => 0,
            CountryGapCause::DiglossiaLiteraryBridge => 1,
            CountryGapCause::LegalNdWall => 2,
            CountryGapCause::ReservedSyntheticPipeline => 3,
            CountryGapCause::StructuralOpenGap => 4,
        };
        gc_counts[gc_idx] += 1;
        gc_pops[gc_idx] = gc_pops[gc_idx].saturating_add(entry.population);
        match entry.status {
            CountryCoverageStatus::T1Majority => {
                t1_maj_cnt += 1;
                t1_maj_pop = t1_maj_pop.saturating_add(entry.population);
                reg_accums[r_idx].t1_majority_countries += 1;
                reg_accums[r_idx].t1_majority_population =
                    reg_accums[r_idx].t1_majority_population.saturating_add(entry.population);
            }
            CountryCoverageStatus::T1CoNational => {
                t1_con_cnt += 1;
                t1_con_pop = t1_con_pop.saturating_add(entry.population);
                reg_accums[r_idx].t1_co_national_population =
                    reg_accums[r_idx].t1_co_national_population.saturating_add(entry.population);
            }
            CountryCoverageStatus::T2T3Native => {
                t23_cnt += 1;
                t23_pop = t23_pop.saturating_add(entry.population);
                reg_accums[r_idx].t2_t3_native_population =
                    reg_accums[r_idx].t2_t3_native_population.saturating_add(entry.population);
            }
            CountryCoverageStatus::VehicularOnly => {
                veh_cnt += 1;
                veh_pop = veh_pop.saturating_add(entry.population);
                reg_accums[r_idx].vehicular_only_population =
                    reg_accums[r_idx].vehicular_only_population.saturating_add(entry.population);
            }
            CountryCoverageStatus::UncoveredZero => {
                unc_cnt += 1;
                unc_pop = unc_pop.saturating_add(entry.population);
                reg_accums[r_idx].uncovered_zero_countries += 1;
                reg_accums[r_idx].uncovered_zero_population =
                    reg_accums[r_idx].uncovered_zero_population.saturating_add(entry.population);
            }
        }
        countries.push(entry);
    }

    let pct_den = if total_population > 0 {
        total_population
    } else {
        WORLD_L1_POPULATION
    };
    let buckets = vec![
        CountryStatusSummary {
            status: CountryCoverageStatus::T1Majority,
            label: "Cobertura Plena Nativa L1 #1 (T1 66/66 en lengua mayoritaria)".to_string(),
            country_count: t1_maj_cnt,
            pct_countries: round2_geo(t1_maj_cnt as u64, total_countries as u64),
            population: t1_maj_pop,
            pct_population: round2_geo(t1_maj_pop, pct_den),
        },
        CountryStatusSummary {
            status: CountryCoverageStatus::T1CoNational,
            label: "Cobertura T1 Co-Nacional (otra lengua nacional T1; falta L1 #1)".to_string(),
            country_count: t1_con_cnt,
            pct_countries: round2_geo(t1_con_cnt as u64, total_countries as u64),
            population: t1_con_pop,
            pct_population: round2_geo(t1_con_pop, pct_den),
        },
        CountryStatusSummary {
            status: CountryCoverageStatus::T2T3Native,
            label: "Cobertura Parcial Nativa T2/T3 (NT / porciones)".to_string(),
            country_count: t23_cnt,
            pct_countries: round2_geo(t23_cnt as u64, total_countries as u64),
            population: t23_pop,
            pct_population: round2_geo(t23_pop, pct_den),
        },
        CountryStatusSummary {
            status: CountryCoverageStatus::VehicularOnly,
            label: "Solo Puente Vehicular Oficial T1 (sin T1/T2 nativa)".to_string(),
            country_count: veh_cnt,
            pct_countries: round2_geo(veh_cnt as u64, total_countries as u64),
            population: veh_pop,
            pct_population: round2_geo(veh_pop, pct_den),
        },
        CountryStatusSummary {
            status: CountryCoverageStatus::UncoveredZero,
            label: "Sin pack abierto 0-NC/0-ND ni puente oficial (Ekovoz)".to_string(),
            country_count: unc_cnt,
            pct_countries: round2_geo(unc_cnt as u64, total_countries as u64),
            population: unc_pop,
            pct_population: round2_geo(unc_pop, pct_den),
        },
    ];

    let gap_cause_specs = [
        (
            CountryGapCause::CoveredT1Majority,
            "Cerrado T1 L1 #1 (66/66 en lengua mayoritaria)",
        ),
        (
            CountryGapCause::DiglossiaLiteraryBridge,
            "Puente literario diglósico / vehicular T1 (no equivalencia L1 plena)",
        ),
        (
            CountryGapCause::LegalNdWall,
            "Muro legal -ND / copyright en país con Biblia moderna",
        ),
        (
            CountryGapCause::ReservedSyntheticPipeline,
            "Reservado ruta sintética soberana (sin borradores externos)",
        ),
        (
            CountryGapCause::StructuralOpenGap,
            "Brecha estructural abierta (prioridad de Horizonte 1 / pull)",
        ),
    ];
    let gap_cause_buckets: Vec<CountryGapCauseSummary> = gap_cause_specs
        .iter()
        .enumerate()
        .map(|(i, &(cause, label))| CountryGapCauseSummary {
            gap_cause: cause,
            label: label.to_string(),
            country_count: gc_counts[i],
            pct_countries: round2_geo(gc_counts[i] as u64, total_countries as u64),
            population: gc_pops[i],
            pct_population: round2_geo(gc_pops[i], pct_den),
        })
        .collect();

    let mut top_priority_gaps: Vec<CountryCoverageEntry> = countries
        .iter()
        .filter(|c| c.status != CountryCoverageStatus::T1Majority)
        .cloned()
        .collect();
    top_priority_gaps.sort_by(|a, b| {
        let rank = |s: CountryCoverageStatus| match s {
            CountryCoverageStatus::UncoveredZero => 0u8,
            CountryCoverageStatus::VehicularOnly => 1u8,
            CountryCoverageStatus::T2T3Native => 2u8,
            CountryCoverageStatus::T1CoNational => 3u8,
            CountryCoverageStatus::T1Majority => 4u8,
        };
        rank(a.status)
            .cmp(&rank(b.status))
            .then_with(|| b.population.cmp(&a.population))
            .then_with(|| a.iso2.cmp(&b.iso2))
    });
    top_priority_gaps.truncate(15);

    let macro_regions: Vec<CountryMacroRegionSummary> = (0..12)
        .map(|i| {
            let rid = (i + 1) as u8;
            let (name_es, name_en) = macro_region_labels(rid);
            let a = reg_accums[i];
            CountryMacroRegionSummary {
                macro_region_id: rid,
                region_name_es: name_es.to_string(),
                region_name_en: name_en.to_string(),
                country_count: a.country_count,
                population: a.population,
                pct_world_population: round2_geo(a.population, pct_den),
                t1_majority_countries: a.t1_majority_countries,
                t1_majority_population: a.t1_majority_population,
                pct_region_t1_majority_population: round2_geo(
                    a.t1_majority_population,
                    a.population,
                ),
                t1_co_national_population: a.t1_co_national_population,
                t2_t3_native_population: a.t2_t3_native_population,
                vehicular_only_population: a.vehicular_only_population,
                uncovered_zero_countries: a.uncovered_zero_countries,
                uncovered_zero_population: a.uncovered_zero_population,
                structural_open_gap_countries: a.structural_open_gap_countries,
                structural_open_gap_population: a.structural_open_gap_population,
            }
        })
        .collect();

    let t1_native_countries = t1_maj_cnt + t1_con_cnt;
    let t1_native_population = t1_maj_pop.saturating_add(t1_con_pop);
    let active_native_countries = t1_native_countries + t23_cnt;
    CountryNoahsArkReport {
        schema_version: "1.3.0".to_string(),
        total_countries,
        total_population,
        t1_majority_countries: t1_maj_cnt,
        pct_t1_majority_countries: round2_geo(t1_maj_cnt as u64, total_countries as u64),
        t1_majority_population: t1_maj_pop,
        pct_t1_majority_population: round2_geo(t1_maj_pop, pct_den),
        t1_co_national_countries: t1_con_cnt,
        pct_t1_co_national_countries: round2_geo(t1_con_cnt as u64, total_countries as u64),
        t1_co_national_population: t1_con_pop,
        pct_t1_co_national_population: round2_geo(t1_con_pop, pct_den),
        t1_native_countries,
        pct_t1_native_countries: round2_geo(t1_native_countries as u64, total_countries as u64),
        t1_native_population,
        pct_t1_native_population: round2_geo(t1_native_population, pct_den),
        active_native_countries,
        pct_active_native_countries: round2_geo(
            active_native_countries as u64,
            total_countries as u64,
        ),
        vehicular_only_countries: veh_cnt,
        uncovered_zero_countries: unc_cnt,
        pct_uncovered_zero_countries: round2_geo(unc_cnt as u64, total_countries as u64),
        uncovered_zero_population: unc_pop,
        pct_uncovered_zero_population: round2_geo(unc_pop, pct_den),
        buckets,
        gap_cause_buckets,
        macro_regions,
        top_priority_gaps,
        countries,
    }
}

/// Formatea la tabla de 12 macrorregiones (`R01..R12`) y la reconciliación País vs. L1 (`ACCT-1`).
pub fn format_macro_regions_markdown_section(
    geo: &CountryNoahsArkReport,
    t1_l1_speakers: u64,
) -> String {
    let mut md = String::from(
        "\n#### Alcance Geográfico por 12 Macrorregiones (`200` Países = `8,157.2M`)\n\n\
         | Región | Países | Pob. | `T1Majority` (países · % pob.) | `CoNac` | `T2/T3` | `Vehicular` | `SinPack` | Brecha Abierta (`H1`) |\n\
         | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |\n",
    );
    for r in &geo.macro_regions {
        md.push_str(&format!(
            "| `R{:02}` {} | `{}` | `{:.1}M` | `{}` (`{:.1}%`) | `{:.1}M` | `{:.1}M` | `{:.1}M` | `{}` (`{:.1}M`) | `{}` (`{:.1}M`) |\n",
            r.macro_region_id,
            r.region_name_es,
            r.country_count,
            (r.population as f64) / 1_000_000.0,
            r.t1_majority_countries,
            r.pct_region_t1_majority_population,
            (r.t1_co_national_population as f64) / 1_000_000.0,
            (r.t2_t3_native_population as f64) / 1_000_000.0,
            (r.vehicular_only_population as f64) / 1_000_000.0,
            r.uncovered_zero_countries,
            (r.uncovered_zero_population as f64) / 1_000_000.0,
            r.structural_open_gap_countries,
            (r.structural_open_gap_population as f64) / 1_000_000.0,
        ));
    }
    let intra_gap = geo.t1_majority_population.saturating_sub(t1_l1_speakers);
    md.push_str(&format!(
        "\n> **Puente País vs. Lengua L1:** Países `T1Majority` sumados al 100% = `{:.1}M` (`{:.2}%`) vs. hablantes L1 nativos en `T1` = `{:.1}M` (`{:.2}%`); diferencia = **`{:.1}M`** (minorías lingüísticas y otras lenguas nacionales dentro de países multilingües ya cubiertos en su L1 #1).\n",
        (geo.t1_majority_population as f64) / 1_000_000.0,
        geo.pct_t1_majority_population,
        (t1_l1_speakers as f64) / 1_000_000.0,
        round2_geo(t1_l1_speakers, geo.total_population),
        (intra_gap as f64) / 1_000_000.0,
    ));
    md
}

/// Formatea la tabla HRV de causas raíz (`gap_cause`) y la regla formal de 2 Horizontes (`D8-HRV3`, `D9-HRV3`).
pub fn format_gap_cause_markdown_section(geo: &CountryNoahsArkReport) -> String {
    let mut md = String::from(
        "\n#### Diagnóstico HRV por Causa Raíz (`gap_cause` · Horizonte 1 Macro *Push* vs. Horizonte 2 `Tier 4` *Pull*)\n\n\
         | Causa Raíz (HRV) | Países | % Países | Población | % Mundo |\n\
         | :--- | :---: | :---: | :---: | :---: |\n",
    );
    for b in &geo.gap_cause_buckets {
        md.push_str(&format!(
            "| {} | `{}` | `{:.2}%` | `{}` | `{:.2}%` |\n",
            b.label, b.country_count, b.pct_countries, b.population, b.pct_population
        ));
    }
    md.push_str(
        "\n> **Regla de 2 Horizontes (Power-Law + HRV):** *Horizonte 1 (empuje activo)* prioriza países y lenguas macro con oferta `0-NC/0-ND` madura y brecha estructural abierta; *Horizonte 2 (`Tier 4`)* opera por demanda comunitaria (*pull*, `$0/mes` en reposo) desde el Taller Soberano.\n",
    );
    md
}

/// Retorna `true` si la lengua candidata desbloquea al menos un país en `UNCOVERED_ZERO` / `VEHICULAR_ONLY`,
/// o si cubre la lengua L1 #1 mayoritaria ausente de un país hoy en `T1_CO_NATIONAL`.
pub fn language_unlocks_uncovered_country(
    lang_code: &str,
    iso639_3: &str,
    active_t1_isos: &HashSet<String>,
    active_t2_t3_isos: &HashSet<String>,
) -> bool {
    let target = canonical_demographics_iso3(lang_code, iso639_3);
    for row in load_iso3166_countries() {
        let entry = classify_country(row, active_t1_isos, active_t2_t3_isos);
        let unlocks_gap = matches!(
            entry.status,
            CountryCoverageStatus::UncoveredZero | CountryCoverageStatus::VehicularOnly
        ) && row
            .primary_l1_iso3
            .iter()
            .any(|p| canonical_demographics_iso3("", p) == target);
        let unlocks_co_nat_l1 = entry.status == CountryCoverageStatus::T1CoNational
            && row
                .primary_l1_iso3
                .first()
                .is_some_and(|p| canonical_demographics_iso3("", p) == target);
        if unlocks_gap || unlocks_co_nat_l1 {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iso3166_tsv_has_200_unique_countries_and_realistic_8_1b_mass() {
        let rows = load_iso3166_countries();
        assert_eq!(
            rows.len(),
            200,
            "Deben existir exactamente 200 países/territorios"
        );
        let mut seen = HashSet::new();
        let mut total_pop = 0u64;
        for r in rows {
            assert_eq!(r.iso2.len(), 2, "ISO2 inválido: {}", r.iso2);
            assert!(seen.insert(r.iso2), "ISO2 duplicado: {}", r.iso2);
            assert!(
                (1..=12).contains(&r.macro_region_id),
                "macro_region_id fuera de 1..=12 en {}",
                r.iso2
            );
            assert!(
                !r.primary_l1_iso3.is_empty(),
                "{} sin primary_l1_iso3",
                r.iso2
            );
            total_pop = total_pop.saturating_add(r.population);
        }
        assert!(
            (7_950_000_000..=8_250_000_000).contains(&total_pop),
            "Masa demográfica nacional fuera de rango (~8.1B): {total_pop}"
        );
    }

    #[test]
    fn test_country_noahs_ark_conservation_and_anti_goodhart_colonial_separation() {
        let t1: HashSet<String> = [
            "eng", "spa", "fra", "arb", "cmn", "hin", "urd", "ind", "swh", "por",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        let t23: HashSet<String> = ["hau"].into_iter().map(str::to_string).collect();
        let rep = compute_country_noahs_ark_report(&t1, &t23);
        assert_eq!(rep.total_countries, 200);
        assert_eq!(rep.buckets.len(), 5);
        assert_eq!(
            rep.t1_majority_countries + rep.t1_co_national_countries,
            rep.t1_native_countries
        );
        let sum_c: usize = rep.buckets.iter().map(|b| b.country_count).sum();
        let sum_p: u64 = rep.buckets.iter().map(|b| b.population).sum();
        assert_eq!(sum_c, 200);
        assert_eq!(sum_p, rep.total_population);

        let by_iso = |code: &str| rep.countries.iter().find(|c| c.iso2 == code).unwrap();
        assert_eq!(by_iso("US").status, CountryCoverageStatus::T1Majority);
        assert_eq!(by_iso("MX").status, CountryCoverageStatus::T1Majority);
        assert_eq!(by_iso("IN").status, CountryCoverageStatus::T1Majority);
        // Pakistán tiene urd activo T1 pero falta pnb (L1 #1) -> T1CoNational, nunca T1Majority.
        assert_eq!(by_iso("PK").status, CountryCoverageStatus::T1CoNational);
        // Senegal tiene wolof nativo + francés oficial: VehicularOnly.
        assert_eq!(by_iso("SN").status, CountryCoverageStatus::VehicularOnly);
        // Camboya (khm), Mongolia (khk) y Vietnam (vie) sin T1/T2 ni puente T1 aquí -> UncoveredZero.
        assert_eq!(by_iso("KH").status, CountryCoverageStatus::UncoveredZero);
        assert_eq!(by_iso("MN").status, CountryCoverageStatus::UncoveredZero);
        assert_eq!(by_iso("VN").status, CountryCoverageStatus::UncoveredZero);
        assert_eq!(
            rep.top_priority_gaps[0].status,
            CountryCoverageStatus::UncoveredZero
        );
    }

    #[test]
    fn test_language_unlocks_uncovered_country_detects_khm_and_co_national_pnb() {
        let mut t1: HashSet<String> = ["eng", "spa", "urd"]
            .into_iter()
            .map(str::to_string)
            .collect();
        let t23 = HashSet::new();
        assert!(language_unlocks_uncovered_country("khm", "khm", &t1, &t23));
        assert!(language_unlocks_uncovered_country("pnb", "pnb", &t1, &t23));
        t1.insert("khm".to_string());
        t1.insert("pnb".to_string());
        assert!(!language_unlocks_uncovered_country("khm", "khm", &t1, &t23));
    }

    #[test]
    fn test_country_noahs_ark_gap_cause_mass_conservation() {
        let t1: HashSet<String> = ["eng", "spa", "fra", "arb", "cmn", "hin", "urd", "ind"]
            .into_iter()
            .map(str::to_string)
            .collect();
        let t23 = HashSet::new();
        let rep = compute_country_noahs_ark_report(&t1, &t23);
        assert_eq!(rep.schema_version, "1.3.0");
        assert_eq!(rep.gap_cause_buckets.len(), 5);
        let sum_c: usize = rep.gap_cause_buckets.iter().map(|b| b.country_count).sum();
        let sum_p: u64 = rep.gap_cause_buckets.iter().map(|b| b.population).sum();
        assert_eq!(sum_c, 200);
        assert_eq!(sum_p, rep.total_population);

        let by_iso = |code: &str| rep.countries.iter().find(|c| c.iso2 == code).unwrap();
        assert_eq!(by_iso("US").gap_cause, CountryGapCause::CoveredT1Majority);
        assert_eq!(by_iso("RO").gap_cause, CountryGapCause::ReservedSyntheticPipeline);
        assert_eq!(by_iso("EG").gap_cause, CountryGapCause::DiglossiaLiteraryBridge);
        assert_eq!(by_iso("KH").gap_cause, CountryGapCause::StructuralOpenGap);
        assert_eq!(by_iso("GR").gap_cause, CountryGapCause::LegalNdWall);
        assert!(!rep.buckets.iter().any(|b| b.label.contains("Brecha Cero")));
    }

    #[test]
    fn test_country_noahs_ark_12_macro_regions_and_world_l1_parity() {
        let t1: HashSet<String> = ["eng", "spa", "fra", "arb", "cmn", "hin", "urd", "ind"]
            .into_iter()
            .map(str::to_string)
            .collect();
        let t23 = HashSet::new();
        let rep = compute_country_noahs_ark_report(&t1, &t23);
        assert_eq!(rep.total_population, WORLD_L1_POPULATION);
        assert_eq!(rep.macro_regions.len(), 12);
        let reg_countries: usize = rep.macro_regions.iter().map(|r| r.country_count).sum();
        let reg_pop: u64 = rep.macro_regions.iter().map(|r| r.population).sum();
        assert_eq!(reg_countries, 200);
        assert_eq!(reg_pop, rep.total_population);
        for r in &rep.macro_regions {
            assert_eq!(
                r.t1_majority_population
                    + r.t1_co_national_population
                    + r.t2_t3_native_population
                    + r.vehicular_only_population
                    + r.uncovered_zero_population,
                r.population,
                "Conservación intra-región fallida en R{:02}",
                r.macro_region_id
            );
        }
        let md = format_macro_regions_markdown_section(&rep, 2_500_000_000);
        assert!(md.contains("R01"));
        assert!(md.contains("R12"));
        assert!(md.contains("Puente País vs. Lengua L1"));
    }
}
