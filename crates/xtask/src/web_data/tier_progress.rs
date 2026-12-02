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
        "Tier | Activas | Cola | Cuarent | Archaic | Grad | Abierto(0-ND) | Planeta(7164) | % L1 / Eq.Can | Familias      | Canon Verif.\n",
    );
    out.push_str(
        "-----+---------+------+---------+---------+------+---------------+---------------+---------------+---------------+-------------\n",
    );
    for t in &report.tiers {
        out.push_str(&format!(
            "{:<4} | {:>7} | {:>4} | {:>7} | {:>7} | {:>4} | {:>5}/{:<7} | {:>5}/{:<7} | {:>5.2}%/{:>5.1}M | {:>4}/{:<4} ({:>5.1}%) | {:>5.2}% ({}/{})\n",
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
            t.pct_world_l1,
            (t.canon_weighted_l1_speakers as f64) / 1_000_000.0,
            t.families_covered,
            t.families_total,
            t.pct_families,
            t.pct_intracanon_human_verses,
            t.human_verified_verses,
            t.canonical_verses_target,
        ));
        out.push_str(&format!(
            "     -> % Abierto={:.2}% | % Planeta={:.2}% | % MundoL1={:.2}% | EquivCanon={:.1}M | % Familias={:.2}% | % IntraCanon={:.2}% | GradReady={} | Archaic={}\n",
            t.pct_open_capture,
            t.pct_planetary_langs,
            t.pct_world_l1,
            (t.canon_weighted_l1_speakers as f64) / 1_000_000.0,
            t.pct_families,
            t.pct_intracanon_human_verses,
            t.graduation_ready_count,
            t.archaic_hold_count
        ));
    }

    let tier_l1_sum: u64 = report.tiers.iter().map(|t| t.l1_speakers).sum();
    let tier_l1_pct = if report.world_l1_total > 0 {
        (tier_l1_sum as f64 / report.world_l1_total as f64) * 100.0
    } else {
        0.0
    };
    out.push_str(&format!(
        "\nConservación de Masa Tiers L1: {:.1}M / {:.1}M ({:.2}%) — T4 incluye Muro Legal -ND + Cuarentena + Resto <1M/Oral\n",
        (tier_l1_sum as f64) / 1_000_000.0,
        (report.world_l1_total as f64) / 1_000_000.0,
        tier_l1_pct
    ));
    let [d_t1, d_t2, d_t3] = report.open_supply_probe_delta_by_tier;
    if d_t1 > 0 || d_t2 > 0 || d_t3 > 0 {
        out.push_str(&format!(
            "Denominador Abierto 0-NC/0-ND incluye +{} T1 / +{} T2 / +{} T3 no promovidos de open_supply_probe_report.json (Fetch.Bible/multi-proveedor)\n",
            d_t1, d_t2, d_t3
        ));
    }

    if let Some(ref wf) = report.hrv_waterfall {
        out.push_str(&format!(
            "\n=== CASCADA HRV POBLACIONAL L1 (Mundo={:.0}M | Equiv. Canon={:.1}M · {:.2}%) ===\n",
            (wf.world_l1_total as f64) / 1_000_000.0,
            (wf.canon_equivalent_l1_total as f64) / 1_000_000.0,
            wf.pct_world_canon_equivalent_l1
        ));
        out.push_str(&format!(
            "  Alcance Funcional Vehicular (L1 U L2 oficial/escolar): {:.1}M ({:.2}%)\n",
            (wf.functional_vehicular_reach_l1_l2 as f64) / 1_000_000.0,
            wf.pct_world_functional_l1_l2
        ));
        for b in &wf.buckets {
            out.push_str(&format!(
                "  - {:<52}: {:>6.2}% ({:>6.1}M L1 | {} langs)\n",
                b.label,
                b.pct_world_l1,
                (b.l1_speakers as f64) / 1_000_000.0,
                b.language_count
            ));
        }
        if !wf.top_bottlenecks.is_empty() {
            out.push_str("\nTop 10 Cuellos Accionables HRV (L1 / cost_lane):\n");
            for (i, item) in wf.top_bottlenecks.iter().take(10).enumerate() {
                let bridge_note = item
                    .active_bridge_tier1
                    .as_deref()
                    .map(|b| format!(" [puente T1: {}]", b))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "  {:>2}. {:<7} T{} carril={:<14} cost={:>4.1} L1={:>6.2}M | {}{}\n",
                    i + 1,
                    item.lang_code,
                    item.tier,
                    item.lane,
                    item.cost_lane,
                    (item.l1_speakers as f64) / 1_000_000.0,
                    item.reason,
                    bridge_note
                ));
            }
        }
        if !wf.next_best_actions.is_empty() {
            out.push_str("\n=== SIGUIENTES MEJORES JUGADAS EJECUTABLES (FÓRMULA ROI 3 CARRILES · HRV-4) ===\n");
            for (i, mv) in wf.next_best_actions.iter().take(15).enumerate() {
                let cflag = if mv.unlocks_country { " +PAÍS" } else { "" };
                let bridge_note = mv
                    .active_bridge_tier1
                    .as_deref()
                    .map(|b| format!(" [puente: {}]", b))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "  {:>2}. {:<5} T{} {:<18} ROI={:>7.1} P={:.2} C={:>4.1} L1={:>5.2}M{} | {}{}\n",
                    i + 1,
                    mv.iso639_3,
                    mv.tier,
                    mv.track,
                    mv.roi_score,
                    mv.p_quality,
                    mv.cost_exec,
                    (mv.l1_speakers as f64) / 1_000_000.0,
                    cflag,
                    mv.source_id,
                    bridge_note
                ));
            }
        }
    }

    if let Some(ref geo) = report.country_noahs_ark {
        out.push_str(&format!(
            "\n=== ARCA DE NOÉ POR PAÍS ({} Países/Territorios ISO 3166-1 | Población={:.1}M) ===\n",
            geo.total_countries,
            (geo.total_population as f64) / 1_000_000.0
        ));
        out.push_str(&format!(
            "  T1 L1 #1: {}/{} ({:.2}% países · {:.1}M [{:.2}%]) | T1 Co-Nac: {}/{} ({:.1}M) | Activa T1-T3: {}/{} ({:.2}%)\n",
            geo.t1_majority_countries,
            geo.total_countries,
            geo.pct_t1_majority_countries,
            (geo.t1_majority_population as f64) / 1_000_000.0,
            geo.pct_t1_majority_population,
            geo.t1_co_national_countries,
            geo.total_countries,
            (geo.t1_co_national_population as f64) / 1_000_000.0,
            geo.active_native_countries,
            geo.total_countries,
            geo.pct_active_native_countries
        ));
        for b in &geo.buckets {
            out.push_str(&format!(
                "  - {:<66}: {:>3}/{} ({:>6.2}%) | {:>7.1}M ({:>6.2}%)\n",
                b.label,
                b.country_count,
                geo.total_countries,
                b.pct_countries,
                (b.population as f64) / 1_000_000.0,
                b.pct_population
            ));
        }
        if !geo.gap_cause_buckets.is_empty() {
            out.push_str("\n  Desglose HRV por Causa Raíz (gap_cause):\n");
            for gc in &geo.gap_cause_buckets {
                out.push_str(&format!(
                    "  * {:<66}: {:>3}/{} ({:>6.2}%) | {:>7.1}M ({:>6.2}%)\n",
                    gc.label,
                    gc.country_count,
                    geo.total_countries,
                    gc.pct_countries,
                    (gc.population as f64) / 1_000_000.0,
                    gc.pct_population
                ));
            }
        }
        if !geo.macro_regions.is_empty() {
            let t1_l1_speakers = report.tiers.get(1).map(|t| t.l1_speakers).unwrap_or(0);
            out.push_str("\n  Alcance Geográfico por 12 Macrorregiones (200 Países = 8,157.2M):\n");
            for r in &geo.macro_regions {
                out.push_str(&format!(
                    "  * R{:02} ({:<34}) | c={:>2} | pob={:>7.1}M | T1Maj={:>2} ({:>5.1}%) | CoNac={:>5.1}M | T23={:>4.1}M | Veh={:>5.1}M | SinPack={} ({:>4.1}M) | BrechaH1={} ({:>4.1}M)\n",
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
            out.push_str(&format!(
                "  Puente País vs. L1: T1Majority país ({:.1}M) - T1 L1 nativa ({:.1}M) = {:.1}M brecha intra-país en países multilingües\n",
                (geo.t1_majority_population as f64) / 1_000_000.0,
                (t1_l1_speakers as f64) / 1_000_000.0,
                (report.intra_country_t1_l1_gap as f64) / 1_000_000.0
            ));
        }
        if !geo.top_priority_gaps.is_empty() {
            out.push_str("\nTop 10 Países en Brecha Arca de Noé (sin T1 en su L1 #1):\n");
            for (i, c) in geo.top_priority_gaps.iter().take(10).enumerate() {
                let bridge = c
                    .matched_bridge_iso3
                    .as_deref()
                    .map(|b| format!(" [puente T1={}]", b))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "  {:>2}. {} ({:<24}) R{:02} pop={:>6.2}M | L1={}{}\n",
                    i + 1,
                    c.iso2,
                    c.name_es,
                    c.macro_region_id,
                    (c.population as f64) / 1_000_000.0,
                    c.primary_l1_iso3.join(","),
                    bridge
                ));
            }
        }
    }

    out.push_str(&format!(
        "\nAuditoría copr.htm: {:.2}%\n",
        report.copr_audit_coverage_pct
    ));

    if let Some(ref snap) = snapshot
        && let Some(providers) = snap["providers_breakdown"].as_object()
        && !providers.is_empty()
    {
        let parts: Vec<String> = providers
            .iter()
            .map(|(k, v)| format!("{}={}", k, v.as_u64().unwrap_or(0)))
            .collect();
        let ob_status = snap["openbible_status"].as_str().unwrap_or("ok");
        out.push_str(&format!(
            "Distribución por proveedor (snapshot): {} | openbible_status={}\n",
            parts.join(", "),
            ob_status
        ));
    }

    if let Some(snap) = snapshot
        && let Some(missing) = snap["missing_fonts_by_script"].as_object()
        && !missing.is_empty()
    {
        let mut sorted_vec: Vec<(&str, u64)> = missing
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_u64().unwrap_or(0)))
            .collect();
        sorted_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        let _ = BTreeMap::<String, u64>::new();
        out.push_str("\nDemanda Tipográfica (ISO 15924 bloqueados sin .ttf.zst, orden descendente):\n");
        for (script, cnt) in sorted_vec {
            out.push_str(&format!("  - {:<8}: {} corpus abiertos bloqueados\n", script, cnt));
        }
    }

    let web_dir = workspace_root.join("web");
    if web_dir.is_dir() {
        fn dir_bytes_rec(p: &Path) -> u64 {
            let mut sum = 0u64;
            if let Ok(rd) = fs::read_dir(p) {
                for ent in rd.flatten() {
                    let ep = ent.path();
                    if ep.is_dir() {
                        sum = sum.saturating_add(dir_bytes_rec(&ep));
                    } else if let Ok(md) = fs::metadata(&ep) {
                        sum = sum.saturating_add(md.len());
                    }
                }
            }
            sum
        }
        const WEB_EARLY_WARN_BYTES: u64 = 28_835_840; // 27.5 MiB
        const WEB_HARD_CEIL_BYTES: u64 = 30_932_992;  // 29.5 MiB
        let web_total = dir_bytes_rec(&web_dir);
        let data_b = dir_bytes_rec(&web_dir.join("data"));
        let assets_b = dir_bytes_rec(&web_dir.join("assets"));
        let mostrador_b = dir_bytes_rec(&web_dir.join("mostrador"));
        let pdf_b = dir_bytes_rec(&web_dir.join("pdf"));
        out.push_str(&format!(
            "\n=== PRESUPUESTO ESTÁTICO web/ (9D [INF]): {:.2} MiB / 29.50 MiB (margen {:.2} MiB) ===\n\
             data={:.2} MiB | assets={:.2} MiB | mostrador={:.2} MiB | pdf={:.2} MiB\n",
            web_total as f64 / 1_048_576.0,
            (WEB_HARD_CEIL_BYTES.saturating_sub(web_total)) as f64 / 1_048_576.0,
            data_b as f64 / 1_048_576.0,
            assets_b as f64 / 1_048_576.0,
            mostrador_b as f64 / 1_048_576.0,
            pdf_b as f64 / 1_048_576.0,
        ));
        if web_total >= WEB_EARLY_WARN_BYTES {
            out.push_str(
                "⚠️ ALERTA TEMPRANA (>= 27.5 MiB): adelgazar web/data antes de escalar packs estáticos.\n",
            );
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

    #[test]
    fn test_hrv13_tier_progress_projects_l1_and_hrv_top10_to_json_and_md() {
        let tmp = tempfile::tempdir().unwrap();
        let obras = tmp.path().join("obras/biblia/build");
        fs::create_dir_all(&obras).unwrap();
        fs::write(
            tmp.path().join("obras/biblia/corpora_registry.toml"),
            concat!(
                "schema_version = \"2.0.0\"\n\n",
                "[[corpus]]\nlang_code = \"es\"\niso639_3 = \"spa\"\nebible_id = \"es-rv\"\ntier = 1\not_books = 39\nnt_books = 27\nexpected_books = 66\nscript = \"Latn\"\nspdx_license = \"PD\"\nmacro_region_id = 1\nstatus = \"active\"\n",
                "[[corpus]]\nlang_code = \"hin\"\niso639_3 = \"hin\"\nebible_id = \"hinulb\"\ntier = 1\not_books = 39\nnt_books = 27\nexpected_books = 66\nscript = \"Deva\"\nspdx_license = \"CC-BY-SA-4.0\"\nmacro_region_id = 7\nstatus = \"quarantined\"\n",
            ),
        )
        .unwrap();
        fs::write(
            obras.join("quarantine_report.json"),
            r#"{"quarantined":[{"lang_code":"hin","reason":"Zstd decompressed output exceeded 262144 B"}]}"#,
        )
        .unwrap();
        fs::write(
            obras.join("open_universe_snapshot.json"),
            r#"{"open_0_nd_tier1":10,"open_0_nd_tier2":4,"open_0_nd_tier3":2,"copr_audit_coverage_pct":70.0,"missing_fonts_by_script":{"Khmr":2,"Tfng":7}}"#,
        )
        .unwrap();

        let rendered = render_tier_progress_table(tmp.path()).unwrap();
        assert!(rendered.contains("CASCADA HRV POBLACIONAL L1"));
        assert!(rendered.contains("% MundoL1="));
        assert!(rendered.contains("EquivCanon="));
        assert!(rendered.contains("hin"));
        assert!(rendered.contains("zstd_bound"));
        let idx_tfng = rendered.find("Tfng").unwrap();
        let idx_khmr = rendered.find("Khmr").unwrap();
        assert!(idx_tfng < idx_khmr, "Demanda tipografica debe ordenarse descendente");
    }

    #[test]
    fn test_hrv2_14_tier_progress_renders_seven_buckets_and_providers() {
        let tmp = tempfile::tempdir().unwrap();
        let obras = tmp.path().join("obras/biblia/build");
        fs::create_dir_all(&obras).unwrap();
        fs::write(
            tmp.path().join("obras/biblia/corpora_registry.toml"),
            concat!(
                "schema_version = \"2.0.0\"\n\n",
                "[[corpus]]\nlang_code = \"es\"\niso639_3 = \"spa\"\nebible_id = \"es-rv\"\ntier = 1\not_books = 39\nnt_books = 27\nexpected_books = 66\nscript = \"Latn\"\nspdx_license = \"PD\"\nmacro_region_id = 1\nstatus = \"active\"\n",
            ),
        )
        .unwrap();
        fs::write(
            obras.join("open_universe_snapshot.json"),
            r#"{"open_0_nd_tier1":25,"copr_audit_coverage_pct":100.0,"providers_breakdown":{"ebible":12,"door43":9,"openbible":0},"openbible_status":"waf_blocked_optional"}"#,
        )
        .unwrap();

        let rendered = render_tier_progress_table(tmp.path()).unwrap();
        assert!(rendered.contains("Pendiente de Auditoria copr.htm"));
        assert!(rendered.contains("Barrera Legal -ND / Archaic / Sin Oferta Abierta Verificada"));
        assert!(rendered.contains("Distribución por proveedor (snapshot):"));
        assert!(rendered.contains("door43=9"));
        assert!(rendered.contains("waf_blocked_optional"));
    }
}
