//! Fuente Única de Verdad (SSOT) declarativa para puentes vehiculares diglósicos (`D2-DESB`, `D3-DESB`).
//! Sustituye las tablas duplicadas previas en `population_hrv.rs`, `open_licensing_radar.rs` y JS.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

static VEHICULAR_BRIDGES_TSV: &str =
    include_str!("../../../../obras/biblia/indices/vehicular_bridges.tsv");

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VehicularBridgeRow {
    pub iso639_3: &'static str,
    pub bridge_iso3: Option<&'static str>,
    pub bridge_label: &'static str,
    pub l2_coverage_rate: f64,
    pub macro_region_id: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VehicularBridgeJsonEntry {
    pub iso639_3: String,
    pub bridge_iso3: Option<String>,
    pub bridge_web_code: Option<String>,
    pub bridge_label: String,
    pub l2_coverage_rate: f64,
    pub macro_region_id: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VehicularBridgesSsotDoc {
    pub schema_version: String,
    pub generated_from: String,
    pub total_entries: usize,
    pub bridges: BTreeMap<String, VehicularBridgeJsonEntry>,
}

/// Convierte un ISO 639-3 canónico de puente al identificador de pack web de Ekovoz.
pub fn web_code_for_bridge_iso(iso3: &str) -> &'static str {
    match iso3.trim().to_ascii_lowercase().as_str() {
        "spa" => "es",
        "eng" => "en",
        "fra" => "fr",
        "por" => "pt",
        "rus" => "ru",
        "arb" => "ar",
        "swh" => "sw",
        "hin" => "hi",
        "urd" => "ur",
        "pes" => "fa",
        "ind" => "id",
        "cmn" => "zh-Hans",
        _ => "en",
    }
}

pub fn load_vehicular_bridges_table() -> &'static HashMap<&'static str, VehicularBridgeRow> {
    static CACHE: OnceLock<HashMap<&'static str, VehicularBridgeRow>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut map = HashMap::with_capacity(160);
        for line in VEHICULAR_BRIDGES_TSV.lines().skip(1) {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let mut cols = trimmed.split('\t');
            let Some(iso) = cols.next().map(str::trim).filter(|s| !s.is_empty()) else {
                continue;
            };
            let raw_bridge = cols.next().map(str::trim).unwrap_or("none");
            let label = cols.next().map(str::trim).unwrap_or("Sin puente vehicular T1");
            let rate = cols
                .next()
                .and_then(|s| s.trim().parse::<f64>().ok())
                .unwrap_or(0.0)
                .clamp(0.0, 0.90);
            let macro_region_id = cols
                .next()
                .and_then(|s| s.trim().parse::<u8>().ok())
                .unwrap_or(1);
            let bridge_iso3 = if raw_bridge.eq_ignore_ascii_case("none") || raw_bridge.is_empty() {
                None
            } else {
                Some(raw_bridge)
            };
            map.insert(
                iso,
                VehicularBridgeRow {
                    iso639_3: iso,
                    bridge_iso3,
                    bridge_label: label,
                    l2_coverage_rate: if bridge_iso3.is_some() { rate } else { 0.0 },
                    macro_region_id,
                },
            );
        }
        map
    })
}

/// Resuelve `(bridge_iso3, bridge_label)` desde el SSOT declarativo `vehicular_bridges.tsv`.
pub fn vehicular_bridge_spec_for_iso(iso3: &str) -> Option<(&'static str, &'static str)> {
    let key = iso3.trim().to_ascii_lowercase();
    let row = load_vehicular_bridges_table().get(key.as_str())?;
    row.bridge_iso3.map(|b| (b, row.bridge_label))
}

/// Retorna la etiqueta del puente vehicular únicamente si la lengua puente es `active` en Tier 1.
pub fn active_vehicular_bridge_for_iso(
    iso3: &str,
    active_t1_isos: &HashSet<String>,
) -> Option<&'static str> {
    vehicular_bridge_spec_for_iso(iso3)
        .and_then(|(bridge_iso, label)| active_t1_isos.contains(bridge_iso).then_some(label))
}

/// Retorna `(bridge_label, l2_coverage_rate)` solo cuando el puente está activo en Tier 1 y tiene tasa > 0.
pub fn active_vehicular_bridge_rate_for_iso(
    iso3: &str,
    active_t1_isos: &HashSet<String>,
) -> Option<(&'static str, f64)> {
    let key = iso3.trim().to_ascii_lowercase();
    let row = load_vehicular_bridges_table().get(key.as_str())?;
    let bridge_iso = row.bridge_iso3?;
    if row.l2_coverage_rate > 0.0 && active_t1_isos.contains(bridge_iso) {
        Some((row.bridge_label, row.l2_coverage_rate))
    } else {
        None
    }
}

/// Construye la proyección JSON SSOT para `web/data/vehicular_bridges.json` consumida por UI/radar.
pub fn build_vehicular_bridges_ssot_doc() -> VehicularBridgesSsotDoc {
    let mut bridges = BTreeMap::new();
    for (&iso, row) in load_vehicular_bridges_table() {
        bridges.insert(
            iso.to_string(),
            VehicularBridgeJsonEntry {
                iso639_3: iso.to_string(),
                bridge_iso3: row.bridge_iso3.map(str::to_string),
                bridge_web_code: row.bridge_iso3.map(|b| web_code_for_bridge_iso(b).to_string()),
                bridge_label: row.bridge_label.to_string(),
                l2_coverage_rate: row.l2_coverage_rate,
                macro_region_id: row.macro_region_id,
            },
        );
    }
    VehicularBridgesSsotDoc {
        schema_version: "1.0.0".to_string(),
        generated_from: "obras/biblia/indices/vehicular_bridges.tsv".to_string(),
        total_entries: bridges.len(),
        bridges,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ssot_vehicular_bridges_tsv_has_unique_isos_valid_rates_and_resolved_top10() {
        let mut line_count = 0usize;
        for line in VEHICULAR_BRIDGES_TSV.lines().skip(1) {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                line_count += 1;
            }
        }
        let tbl = load_vehicular_bridges_table();
        assert_eq!(tbl.len(), line_count, "0 duplicate ISO-639-3 keys allowed in vehicular_bridges.tsv");
        for row in tbl.values() {
            assert!(
                (0.0..=0.90).contains(&row.l2_coverage_rate),
                "Out-of-bounds L2 rate for {}: {}",
                row.iso639_3,
                row.l2_coverage_rate
            );
        }
        assert_eq!(vehicular_bridge_spec_for_iso("pnb"), Some(("urd", "urd (Urdu)")));
        assert_eq!(vehicular_bridge_spec_for_iso("cjy"), Some(("cmn", "cmn (Mandarín)")));
        assert_eq!(vehicular_bridge_spec_for_iso("acm"), Some(("arb", "arb (Árabe)")));
        assert_eq!(vehicular_bridge_spec_for_iso("azb"), Some(("pes", "pes (Persa)")));
        assert_eq!(vehicular_bridge_spec_for_iso("uzn"), Some(("rus", "rus (Ruso)")));
        assert_eq!(vehicular_bridge_spec_for_iso("zlm"), Some(("ind", "ind (Indonesio)")));
        assert_eq!(vehicular_bridge_spec_for_iso("amh"), None);

        let doc = build_vehicular_bridges_ssot_doc();
        assert_eq!(doc.total_entries, tbl.len());
        assert_eq!(doc.bridges["pnb"].bridge_web_code.as_deref(), Some("ur"));
        assert_eq!(doc.bridges["amh"].bridge_iso3, None);
    }
}
