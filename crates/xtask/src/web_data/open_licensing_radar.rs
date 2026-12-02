//! Radar de Licenciamiento Abierto Top 10 HRV (`D12-RC`, `ARB-EKOVOZ-172`, `SLICE-EKO-RC3-18`).
//! Proyecta hacia `web/data/open_licensing_targets.json` (`< 8 KB`) las 10 mayores poblaciones L1
//! bloqueadas en `legal_nd_or_no_open_supply_l1`, junto a su puente vehicular Tier 1 activo.

use editorial_core::polyglot::vehicular_bridges::{
    build_vehicular_bridges_ssot_doc, vehicular_bridge_spec_for_iso,
};
use editorial_core::polyglot::{WORLD_L1_POPULATION, compute_tier_completeness_report};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OpenLicensingTargetEntry {
    pub rank: usize,
    pub lang_code: String,
    pub iso639_3: String,
    pub l1_speakers: u64,
    pub pct_world_l1: f64,
    pub barrier_lane: String,
    pub active_vehicular_bridge: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OpenLicensingTargetsDoc {
    pub schema_version: String,
    pub generated_from: String,
    pub total_legal_nd_l1_speakers: u64,
    pub pct_world_legal_nd: f64,
    pub targets: Vec<OpenLicensingTargetEntry>,
}

fn ssot_vehicular_bridge_label(iso3: &str) -> &'static str {
    vehicular_bridge_spec_for_iso(iso3)
        .map(|(_, label)| label)
        .unwrap_or("Sin puente vehicular T1")
}

pub fn build_open_licensing_targets(workspace_root: &Path) -> Result<OpenLicensingTargetsDoc, String> {
    let rep = compute_tier_completeness_report(workspace_root)?;
    let wf = rep
        .hrv_waterfall
        .ok_or_else(|| "Missing hrv_waterfall in TierCompletenessReport".to_string())?;
    let legal_bucket = wf
        .buckets
        .iter()
        .find(|b| b.id == "legal_nd_or_no_open_supply_l1");
    let total_legal_nd_l1_speakers = legal_bucket.map(|b| b.l1_speakers).unwrap_or(0);
    let pct_world_legal_nd = legal_bucket.map(|b| b.pct_world_l1).unwrap_or(0.0);

    let mut filtered: Vec<_> = wf
        .top_bottlenecks
        .into_iter()
        .filter(|b| b.lane == "legal_nd_or_no_open_supply")
        .collect();
    filtered.sort_by(|a, b| {
        b.l1_speakers
            .cmp(&a.l1_speakers)
            .then_with(|| a.iso639_3.cmp(&b.iso639_3))
    });

    let mut seen_iso = std::collections::BTreeSet::new();
    let mut targets = Vec::with_capacity(10);
    for item in filtered {
        if !seen_iso.insert(item.iso639_3.clone()) {
            continue;
        }
        let pct_l1 = ((item.l1_speakers as f64 / WORLD_L1_POPULATION as f64) * 10_000.0).round() / 100.0;
        targets.push(OpenLicensingTargetEntry {
            rank: targets.len() + 1,
            lang_code: item.lang_code,
            iso639_3: item.iso639_3.clone(),
            l1_speakers: item.l1_speakers,
            pct_world_l1: pct_l1,
            barrier_lane: item.lane,
            active_vehicular_bridge: ssot_vehicular_bridge_label(&item.iso639_3).to_string(),
            reason: item.reason,
        });
        if targets.len() >= 10 {
            break;
        }
    }

    Ok(OpenLicensingTargetsDoc {
        schema_version: "1.0.0".to_string(),
        generated_from: "obras/biblia/corpora_registry.toml + hrv_waterfall".to_string(),
        total_legal_nd_l1_speakers,
        pct_world_legal_nd,
        targets,
    })
}

pub fn write_vehicular_bridges_ssot_json(workspace_root: &Path) -> Result<usize, String> {
    let doc = build_vehicular_bridges_ssot_doc();
    let data_dir = workspace_root.join("web/data");
    fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let out_path = data_dir.join("vehicular_bridges.json");
    let raw = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    if raw.len() >= 32 * 1024 {
        return Err(format!(
            "vehicular_bridges.json exceeds 32 KB budget ({} B)",
            raw.len()
        ));
    }
    fs::write(&out_path, raw.as_bytes()).map_err(|e| e.to_string())?;
    Ok(doc.total_entries)
}

pub fn write_country_noahs_ark_json(workspace_root: &Path) -> Result<usize, String> {
    let rep = compute_tier_completeness_report(workspace_root)?;
    let geo = rep
        .country_noahs_ark
        .ok_or_else(|| "Missing country_noahs_ark in TierCompletenessReport".to_string())?;
    let data_dir = workspace_root.join("web/data");
    fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let out_path = data_dir.join("country_noahs_ark.json");
    let raw = serde_json::to_string(&geo).map_err(|e| e.to_string())?;
    if raw.len() >= 96 * 1024 {
        return Err(format!(
            "country_noahs_ark.json exceeds 96 KB budget ({} B)",
            raw.len()
        ));
    }
    fs::write(&out_path, raw.as_bytes()).map_err(|e| e.to_string())?;
    Ok(geo.total_countries)
}

pub fn write_open_licensing_targets(workspace_root: &Path) -> Result<OpenLicensingTargetsDoc, String> {
    let _ = write_vehicular_bridges_ssot_json(workspace_root)?;
    let _ = write_country_noahs_ark_json(workspace_root)?;
    let doc = build_open_licensing_targets(workspace_root)?;
    let data_dir = workspace_root.join("web/data");
    fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let out_path = data_dir.join("open_licensing_targets.json");
    let raw = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    if raw.len() >= 8 * 1024 {
        return Err(format!(
            "open_licensing_targets.json exceeds 8 KB budget ({} B)",
            raw.len()
        ));
    }
    fs::write(&out_path, raw).map_err(|e| e.to_string())?;
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_b1_rc_open_licensing_radar_top10_descending_and_under_8kb() {
        let root = editorial_core::language::resolve_workspace_root();
        let doc = build_open_licensing_targets(&root)
            .expect("build_open_licensing_targets must succeed on workspace");
        assert!(!doc.targets.is_empty() && doc.targets.len() <= 10);
        for w in doc.targets.windows(2) {
            assert!(
                w[0].l1_speakers >= w[1].l1_speakers,
                "Targets must be sorted descending by L1 speakers"
            );
        }
        let iso_set: std::collections::BTreeSet<_> =
            doc.targets.iter().map(|t| t.iso639_3.as_str()).collect();
        assert_eq!(iso_set.len(), doc.targets.len(), "0 ISO-3 duplicados en Top 10");
        assert_eq!(ssot_vehicular_bridge_label("pnb"), "urd (Urdu)");
        assert_eq!(ssot_vehicular_bridge_label("amh"), "Sin puente vehicular T1");
        let bytes = serde_json::to_vec(&doc).unwrap().len();
        assert!(bytes < 8192, "open_licensing_targets.json must stay < 8 KB, got {}", bytes);
    }

    #[test]
    fn test_d7_geo_write_country_noahs_ark_json_200_under_96kb() {
        let root = editorial_core::language::resolve_workspace_root();
        let total = write_country_noahs_ark_json(&root)
            .expect("write_country_noahs_ark_json must succeed");
        assert_eq!(total, 200);
        let raw = fs::read_to_string(root.join("web/data/country_noahs_ark.json")).unwrap();
        assert!(raw.len() < 96 * 1024);
        let parsed: editorial_core::polyglot::CountryNoahsArkReport =
            serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed.total_countries, 200);
        assert_eq!(parsed.countries.len(), 200);
    }
}
