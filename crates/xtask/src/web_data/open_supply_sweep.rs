//! Barrido unificado y priorizado de oferta abierta (`xtask sweep-open-supply`, `D9-HRV`, `SLICE-EKO-HRV-11`).
//! Encadena `eBible` (copr.htm priorizado por L1 descendente), `Door43 DCS` (`include_preprod`)
//! y `Open.Bible`, refrescando `open_universe_snapshot.json` y resumiendo los hablantes L1 desbloqueados.

use std::collections::BTreeMap;
use std::path::Path;

use crate::web_data::door43_discovery::{
    DiscoverDoor43Options, Door43DiscoveryReport, run_discover_door43,
};
#[cfg(test)]
use crate::web_data::door43_discovery::discover_door43_from_json_str;
use crate::web_data::ebible_discovery::{
    DiscoverOptions, DiscoveryReport, OpenUniverseSnapshot, run_discover_ebible,
    write_open_universe_snapshot,
};
#[cfg(test)]
use crate::web_data::ebible_discovery::{discover_ebible_from_csv_str, format_queued_toml_block};
use crate::web_data::fetch_bible_discovery::{
    DiscoverFetchBibleOptions, FetchBibleDiscoveryReport, run_discover_fetch_bible,
};
use crate::web_data::openbible_discovery::{
    DiscoverOpenBibleOptions, OpenBibleDiscoveryReport, run_discover_openbible,
};
#[cfg(test)]
use crate::web_data::openbible_discovery::discover_openbible_from_json_str;

#[derive(Debug, Clone)]
pub struct SweepOpenSupplyOptions {
    pub write_queued: bool,
    pub max_copr_fetch: usize,
    pub limit_per_source: usize,
    pub tier_filter: Option<u8>,
}

impl Default for SweepOpenSupplyOptions {
    fn default() -> Self {
        Self {
            write_queued: false,
            max_copr_fetch: 250,
            limit_per_source: 60,
            tier_filter: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SweepOpenSupplyReport {
    pub ebible_accepted: usize,
    pub door43_accepted: usize,
    pub fetch_bible_accepted: usize,
    pub openbible_accepted: usize,
    pub appended_total: usize,
    pub unlocked_queued_l1_speakers: u64,
    pub snapshot: OpenUniverseSnapshot,
}

fn provider_dedup_priority(prov: &str) -> u8 {
    match prov {
        "ebible" => 0,
        "door43" => 1,
        "fetch_bible" => 2,
        "openbible" => 3,
        _ => 4,
    }
}

fn aggregate_open_supply_all(
    workspace_root: &Path,
    ebible: &DiscoveryReport,
    door43: &Door43DiscoveryReport,
    fetch_bible: &FetchBibleDiscoveryReport,
    openbible: &OpenBibleDiscoveryReport,
) -> Result<SweepOpenSupplyReport, String> {
    let mut best_by_iso: BTreeMap<
        String,
        &crate::web_data::ebible_discovery::DiscoveredCorpusCandidate,
    > = BTreeMap::new();
    for cand in ebible
        .accepted
        .iter()
        .chain(door43.accepted.iter())
        .chain(fetch_bible.accepted.iter())
        .chain(openbible.accepted.iter())
    {
        let canon = editorial_core::polyglot::population_hrv::canonical_demographics_iso3(
            &cand.lang_code,
            &cand.iso639_3,
        );
        best_by_iso
            .entry(canon)
            .and_modify(|prev| {
                let lhs = (
                    cand.tier,
                    std::cmp::Reverse(cand.publication_year),
                    provider_dedup_priority(&cand.source_provider),
                );
                let rhs = (
                    prev.tier,
                    std::cmp::Reverse(prev.publication_year),
                    provider_dedup_priority(&prev.source_provider),
                );
                if lhs < rhs {
                    *prev = cand;
                }
            })
            .or_insert(cand);
    }

    let mut snap = ebible.universe_snapshot.clone();
    snap.source = "sweep-open-supply (ebible+door43+fetch_bible+openbible)".to_string();
    let dedup_t1 = best_by_iso.values().filter(|c| c.tier == 1).count();
    let dedup_t2 = best_by_iso.values().filter(|c| c.tier == 2).count();
    let dedup_t3 = best_by_iso.values().filter(|c| c.tier == 3).count();
    snap.newly_discovered_tier1 = dedup_t1;
    snap.newly_discovered_tier2 = dedup_t2;
    snap.newly_discovered_tier3 = dedup_t3;

    let mut missing_fonts: BTreeMap<String, usize> = snap.missing_fonts_by_script.clone();
    for (sc, cnt) in &door43.missing_fonts_by_script {
        *missing_fonts.entry(sc.clone()).or_insert(0) += *cnt;
    }
    snap.missing_fonts_by_script = missing_fonts;
    snap.providers_breakdown = BTreeMap::from([
        ("ebible".to_string(), ebible.accepted.len()),
        ("door43".to_string(), door43.accepted.len()),
        ("fetch_bible".to_string(), fetch_bible.accepted.len()),
        ("openbible".to_string(), openbible.accepted.len()),
    ]);
    snap.openbible_status = if openbible.provider_status.is_empty() {
        "ok".to_string()
    } else {
        openbible.provider_status.clone()
    };
    let _ = write_open_universe_snapshot(workspace_root, &snap)?;

    let mut unlocked_l1: u64 = 0;
    for (canon, cand) in &best_by_iso {
        unlocked_l1 = unlocked_l1.saturating_add(
            editorial_core::polyglot::population_hrv::l1_speakers_for_lang(&cand.lang_code, canon),
        );
    }

    Ok(SweepOpenSupplyReport {
        ebible_accepted: ebible.accepted.len(),
        door43_accepted: door43.accepted.len(),
        fetch_bible_accepted: fetch_bible.accepted.len(),
        openbible_accepted: openbible.accepted.len(),
        appended_total: ebible.appended_to_registry
            + door43.appended_to_registry
            + fetch_bible.appended_to_registry
            + openbible.appended_to_registry,
        unlocked_queued_l1_speakers: unlocked_l1,
        snapshot: snap,
    })
}

pub fn resolve_openbible_offline_snapshot_path(
    workspace_root: &Path,
) -> Option<std::path::PathBuf> {
    let default_snap = workspace_root.join("obras/biblia/indices/openbible_snapshot.json");
    let cfg_path = workspace_root.join("obras/biblia/indices/external_open_sources.toml");
    if let Ok(raw) = std::fs::read_to_string(cfg_path)
        && let Ok(doc) = raw.parse::<toml::Value>()
        && let Some(p) = doc
            .get("providers")
            .and_then(|v| v.get("open_bible_offline_snapshot"))
            .and_then(|v| v.get("snapshot_path"))
            .and_then(|v| v.as_str())
    {
        let cand = workspace_root.join(p.trim());
        if cand.is_file() {
            return Some(cand);
        }
    }
    if default_snap.is_file() {
        Some(default_snap)
    } else {
        None
    }
}

pub fn run_sweep_open_supply(
    workspace_root: &Path,
    opts: &SweepOpenSupplyOptions,
) -> Result<SweepOpenSupplyReport, String> {
    let eb_opts = DiscoverOptions {
        write_queued: opts.write_queued,
        limit: opts.limit_per_source,
        tier_filter: opts.tier_filter,
        csv_path: None,
        verify_copr: true,
        max_copr_fetch: opts.max_copr_fetch,
    };
    let ebible = run_discover_ebible(workspace_root, &eb_opts)?;

    let d43_opts = DiscoverDoor43Options {
        write_queued: opts.write_queued,
        limit: opts.limit_per_source,
        tier_filter: opts.tier_filter,
        json_path: None,
        include_preprod: false,
    };
    let door43 = run_discover_door43(workspace_root, &d43_opts).unwrap_or_else(|e| {
        eprintln!(
            "  [WARN sweep-open-supply] door43 omitido sin abortar: {}",
            e
        );
        Door43DiscoveryReport::default()
    });

    let fb_opts = DiscoverFetchBibleOptions {
        write_queued: opts.write_queued,
        limit: opts.limit_per_source,
        tier_filter: opts.tier_filter,
        json_path: None,
    };
    let fetch_bible = run_discover_fetch_bible(workspace_root, &fb_opts).unwrap_or_else(|e| {
        eprintln!(
            "  [WARN sweep-open-supply] fetch_bible omitido sin abortar: {}",
            e
        );
        FetchBibleDiscoveryReport {
            provider_status: "fetch_bible_unavailable_optional".to_string(),
            ..Default::default()
        }
    });

    let ob_opts = DiscoverOpenBibleOptions {
        write_queued: opts.write_queued,
        limit: opts.limit_per_source,
        tier_filter: opts.tier_filter,
        json_path: resolve_openbible_offline_snapshot_path(workspace_root),
    };
    let openbible = run_discover_openbible(workspace_root, &ob_opts).unwrap_or_else(|e| {
        eprintln!(
            "  [WARN sweep-open-supply] openbible omitido sin abortar: {}",
            e
        );
        OpenBibleDiscoveryReport {
            provider_status: "waf_blocked_optional".to_string(),
            ..Default::default()
        }
    });

    aggregate_open_supply_all(workspace_root, &ebible, &door43, &fetch_bible, &openbible)
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn sweep_from_offline_fixtures(
    workspace_root: &Path,
    ebible_csv: &str,
    door43_json: &str,
    openbible_json: &str,
    opts: &SweepOpenSupplyOptions,
) -> Result<SweepOpenSupplyReport, String> {
    let eb_opts = DiscoverOptions {
        write_queued: false,
        limit: opts.limit_per_source,
        tier_filter: opts.tier_filter,
        csv_path: None,
        verify_copr: false,
        max_copr_fetch: opts.max_copr_fetch,
    };
    let mut ebible = discover_ebible_from_csv_str(workspace_root, ebible_csv, &eb_opts)?;
    let reg_path = workspace_root.join("obras/biblia/corpora_registry.toml");
    if opts.write_queued && !ebible.accepted.is_empty() {
        let mut reg_raw = std::fs::read_to_string(&reg_path).map_err(|e| e.to_string())?;
        for c in &ebible.accepted {
            reg_raw.push_str(&format_queued_toml_block(c));
        }
        std::fs::write(&reg_path, reg_raw).map_err(|e| e.to_string())?;
        ebible.appended_to_registry = ebible.accepted.len();
    }

    let door43 = discover_door43_from_json_str(
        workspace_root,
        door43_json,
        &DiscoverDoor43Options {
            write_queued: false,
            limit: opts.limit_per_source,
            tier_filter: opts.tier_filter,
            json_path: None,
            include_preprod: true,
        },
    )?;
    let openbible = discover_openbible_from_json_str(
        workspace_root,
        openbible_json,
        &DiscoverOpenBibleOptions {
            write_queued: false,
            limit: opts.limit_per_source,
            tier_filter: opts.tier_filter,
            json_path: None,
        },
    )?;
    aggregate_open_supply_all(
        workspace_root,
        &ebible,
        &door43,
        &FetchBibleDiscoveryReport::default(),
        &openbible,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::web_data::fetch_bible_discovery::discover_fetch_bible_from_json_str;

    #[test]
    fn test_hrv11_sweep_open_supply_aggregates_sources_hermetically() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("obras/biblia/build")).unwrap();
        std::fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            concat!(
                "schema_version = \"2.0.0\"\n\n",
                "[[corpus]]\n",
                "lang_code = \"es\"\n",
                "iso639_3 = \"spa\"\n",
                "ebible_id = \"es-rv\"\n",
                "source_provider = \"local\"\n",
                "tier = 1\n",
                "ot_books = 39\n",
                "nt_books = 27\n",
                "expected_books = 66\n",
                "script = \"Latn\"\n",
                "spdx_license = \"PD\"\n",
                "macro_region_id = 1\n",
                "entropy_class = \"IndoEuropeanAlphabetic\"\n",
                "versification_hint = \"eng\"\n",
                "status = \"active\"\n",
            ),
        )
        .unwrap();

        let eb_csv = concat!(
            "languageCode,translationId,redistributable,copyright,otBooks,ntBooks,script\n",
            "ita,ita1927,True,Public Domain,39,27,Latn\n"
        );
        let d43_json = r#"{"data":[{"language":"pol","full_name":"unfoldingWord/pl_ubg","rights":"CC-BY-SA-4.0","script":"Latn","checking_level":"3"}]}"#;
        let ob_json = r#"{"bibles":[{"iso639_3":"ces","id":"ces-bkr","license":"PD","ot_books":39,"nt_books":27,"script":"Latn"}]}"#;

        let rep = sweep_from_offline_fixtures(
            root,
            eb_csv,
            d43_json,
            ob_json,
            &SweepOpenSupplyOptions {
                write_queued: true,
                max_copr_fetch: 50,
                limit_per_source: 20,
                tier_filter: None,
            },
        )
        .expect("hermetic sweep must succeed");
        assert_eq!(rep.ebible_accepted, 1);
        assert!(rep.unlocked_queued_l1_speakers >= 60_000_000);
        assert!(
            root.join("obras/biblia/build/open_universe_snapshot.json")
                .is_file()
        );
    }

    #[test]
    fn test_hrv2_13_sweep_writes_providers_breakdown_and_openbible_status() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("obras/biblia/build")).unwrap();
        std::fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            concat!(
                "schema_version = \"2.0.0\"\n\n",
                "[[corpus]]\nlang_code=\"es\"\niso639_3=\"spa\"\nebible_id=\"es-rv\"\n",
                "source_provider=\"local\"\ntier=1\not_books=39\nnt_books=27\nexpected_books=66\n",
                "script=\"Latn\"\nspdx_license=\"PD\"\nmacro_region_id=1\nentropy_class=\"IndoEuropeanAlphabetic\"\nversification_hint=\"eng\"\nstatus=\"active\"\n",
            ),
        )
        .unwrap();

        let eb_csv = concat!(
            "languageCode,translationId,redistributable,copyright,otBooks,ntBooks,script\n",
            "ita,ita1927,True,Public Domain,39,27,Latn\n"
        );
        let d43_json = r#"{"data":[{"language":"pol","full_name":"unfoldingWord/pl_ubg","rights":"CC-BY-SA-4.0","script":"Latn","ingredients":[{"identifier":"gen"},{"identifier":"mat"}]}]}"#;
        let ob_json = r#"{"bibles":[{"iso639_3":"ces","id":"ces-bkr","usfm_zip_url":"https://example.org/ces_usfm.zip","license":"PD","ot_books":39,"nt_books":27,"script":"Latn"}]}"#;

        let rep = sweep_from_offline_fixtures(
            root,
            eb_csv,
            d43_json,
            ob_json,
            &SweepOpenSupplyOptions::default(),
        )
        .unwrap();
        assert_eq!(rep.snapshot.providers_breakdown.get("ebible"), Some(&1));
        assert_eq!(rep.snapshot.providers_breakdown.get("door43"), Some(&1));
        assert_eq!(rep.snapshot.providers_breakdown.get("openbible"), Some(&1));
        assert_eq!(rep.snapshot.openbible_status, "ok");

        let raw_snap =
            std::fs::read_to_string(root.join("obras/biblia/build/open_universe_snapshot.json"))
                .unwrap();
        assert!(raw_snap.contains("\"providers_breakdown\""));
        assert!(raw_snap.contains("\"openbible_status\""));
    }

    #[test]
    fn test_b1_rc_sweep_integrates_fetch_bible_and_offline_openbible_snapshot() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("obras/biblia/build")).unwrap();
        std::fs::create_dir_all(root.join("obras/biblia/indices")).unwrap();
        std::fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            "schema_version = \"2.0.0\"\n\n[[corpus]]\nlang_code=\"es\"\niso639_3=\"spa\"\nebible_id=\"es-rv\"\nsource_provider=\"local\"\ntier=1\not_books=39\nnt_books=27\nexpected_books=66\nscript=\"Latn\"\nspdx_license=\"PD\"\nmacro_region_id=1\nentropy_class=\"IndoEuropeanAlphabetic\"\nversification_hint=\"eng\"\nstatus=\"active\"\n",
        )
        .unwrap();
        std::fs::write(
            root.join("obras/biblia/indices/openbible_snapshot.json"),
            r#"{"bibles":[]}"#,
        )
        .unwrap();
        assert!(resolve_openbible_offline_snapshot_path(root).is_some());

        let eb = discover_ebible_from_csv_str(
            root,
            "languageCode,translationId,redistributable,copyright,otBooks,ntBooks,script\nita,ita1927,True,Public Domain,39,27,Latn\n",
            &DiscoverOptions::default(),
        )
        .unwrap();
        let d43 = discover_door43_from_json_str(
            root,
            r#"{"data":[]}"#,
            &DiscoverDoor43Options::default(),
        )
        .unwrap();
        let fb = discover_fetch_bible_from_json_str(
            root,
            r#"{"licenses":{"public":{"restrictions":{"forbid_derivatives":false,"forbid_other":false}}},"bibles":{"pol_fb":{"language":"pol","year":2020,"copyright":{"licenses":["public"]},"ot_books":39,"nt_books":27,"script":"Latn"}}}"#,
            &DiscoverFetchBibleOptions::default(),
        )
        .unwrap();
        let ob = OpenBibleDiscoveryReport {
            provider_status: "ok".to_string(),
            ..Default::default()
        };
        let agg = aggregate_open_supply_all(root, &eb, &d43, &fb, &ob).unwrap();
        assert_eq!(agg.fetch_bible_accepted, 1);
        assert_eq!(
            agg.snapshot.providers_breakdown.get("fetch_bible"),
            Some(&1)
        );
        // ita (ebible) + pol (fetch_bible) = 2 únicas T1, aunque Door43 también proponga pol espejo
        assert_eq!(
            agg.snapshot.newly_discovered_tier1, 2,
            "newly_discovered_tier1 debe deduplicarse por iso639_3 entre proveedores"
        );
    }
}
