//! Terminal HUD de progreso multi-Tier (`xtask tier-progress`, `< 1 s`, solo lectura, `SLICE-EKO-TIER-A14`).

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub fn render_tier_progress_table(workspace_root: &Path) -> Result<String, String> {
    let report = editorial_core::polyglot::compute_tier_completeness_report(workspace_root)?;
    let snapshot_path = workspace_root.join("obras/biblia/build/open_universe_snapshot.json");
    let snapshot: Option<Value> = fs::read_to_string(&snapshot_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let mut out = String::with_capacity(2048);
    out.push_str("=== EKOVOZ MULTI-TIER PROGRESS HUD (3 EJES ORTOGONALES) ===\n");
    out.push_str(&format!(
        "Universo Vivo: {} lenguas SIL | {} familias Glottolog/SIL\n\n",
        report.total_living_languages, report.total_families
    ));
    out.push_str(
        "Tier | Activas | Cola | Cuarent | Archaic | Grad | Abierto(0-ND) | Planeta(7164) | Familias      | Canon Verif.\n",
    );
    out.push_str(
        "-----+---------+------+---------+---------+------+---------------+---------------+---------------+-------------\n",
    );
    for t in &report.tiers {
        out.push_str(&format!(
            "{:<4} | {:>7} | {:>4} | {:>7} | {:>7} | {:>4} | {:>5}/{:<7} | {:>5}/{:<7} | {:>4}/{:<4} ({:>5.1}%) | {:>5.2}% ({}/{})\n",
            t.tier,
            t.active_count,
            t.queued_count,
            t.quarantined_count,
            t.archaic_hold_count,
            t.graduation_ready_count,
            t.active_count,
            t.open_0_nd_eligible,
            t.active_count,
            t.planetary_target,
            t.families_covered,
            t.families_total,
            t.pct_families,
            t.pct_intracanon_human_verses,
            t.human_verified_verses,
            t.canonical_verses_target,
        ));
        out.push_str(&format!(
            "     -> % Abierto={:.2}% | % Planeta={:.2}% | % Familias={:.2}% | % IntraCanon={:.2}% | GradReady={} | Archaic={}\n",
            t.pct_open_capture,
            t.pct_planetary_langs,
            t.pct_families,
            t.pct_intracanon_human_verses,
            t.graduation_ready_count,
            t.archaic_hold_count
        ));
    }

    out.push_str(&format!(
        "\nAuditoría copr.htm: {:.2}%\n",
        report.copr_audit_coverage_pct
    ));

    if let Some(snap) = snapshot
        && let Some(missing) = snap["missing_fonts_by_script"].as_object()
        && !missing.is_empty()
    {
        let mut sorted: BTreeMap<&str, u64> = BTreeMap::new();
        for (k, v) in missing {
            sorted.insert(k.as_str(), v.as_u64().unwrap_or(0));
        }
        out.push_str("\nDemanda Tipográfica (ISO 15924 bloqueados sin .ttf.zst):\n");
        for (script, cnt) in sorted {
            out.push_str(&format!("  - {:<8}: {} corpus abiertos bloqueados\n", script, cnt));
        }
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tier_progress_renders_3_axes_table_in_tempdir() {
        let tmp = tempfile::tempdir().unwrap();
        let obras = tmp.path().join("obras/biblia/build");
        fs::create_dir_all(&obras).unwrap();
        fs::write(
            tmp.path().join("obras/biblia/corpora_registry.toml"),
            r#"
schema_version = "2.0.0"

[[corpus]]
lang_code = "he"
iso639_3 = "heb"
ebible_id = "wlc-delitzsch"
source_provider = "local"
tier = 0
ot_books = 39
nt_books = 27
expected_books = 66
script = "Hebr"
spdx_license = "PD"
macro_region_id = 6
entropy_class = "SemiticAbjad"
versification_hint = "org"
status = "active"

[[corpus]]
lang_code = "grc"
iso639_3 = "grc"
ebible_id = "swete-catss-srgnt"
source_provider = "local"
tier = 0
ot_books = 39
nt_books = 27
expected_books = 66
script = "Grek"
spdx_license = "PD"
macro_region_id = 3
entropy_class = "HellenicPolytonic"
versification_hint = "lxx"
status = "active"

[[corpus]]
lang_code = "es"
iso639_3 = "spa"
ebible_id = "es-rv1909-sxxi"
source_provider = "local"
tier = 1
ot_books = 39
nt_books = 27
expected_books = 66
script = "Latn"
spdx_license = "PD"
macro_region_id = 1
entropy_class = "IndoEuropeanAlphabetic"
versification_hint = "eng"
status = "active"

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
"#,
        )
        .unwrap();
        fs::write(
            obras.join("open_universe_snapshot.json"),
            r#"{"open_0_nd_tier1":10,"open_0_nd_tier2":4,"open_0_nd_tier3":2,"copr_audit_coverage_pct":64.5,"missing_fonts_by_script":{"Khmr":3}}"#,
        )
        .unwrap();

        let rendered = render_tier_progress_table(tmp.path()).unwrap();
        assert!(rendered.contains("EKOVOZ MULTI-TIER PROGRESS HUD"));
        assert!(rendered.contains("T0"));
        assert!(rendered.contains("T1"));
        assert!(rendered.contains("T2"));
        assert!(rendered.contains("Archaic"));
        assert!(rendered.contains("GradReady="));
        assert!(rendered.contains("Auditoría copr.htm: 64.50%"));
        assert!(rendered.contains("Khmr"));
    }
}
