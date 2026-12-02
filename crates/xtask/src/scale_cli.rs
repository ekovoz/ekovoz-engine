//! Despacho modular CLI para comandos de escalamiento multi-Tier (`SLICE-EKO-TIER-A14`).

use crate::web_data;

pub fn try_handle_scale_command(cmd_name: &str) -> bool {
    let args: Vec<String> = std::env::args().collect();
    let root = editorial_core::language::resolve_workspace_root();
    match cmd_name {
        "discover-ebible" => {
            let write_queued = args.iter().any(|a| a == "--write-queued");
            let verify_copr = args.iter().any(|a| a == "--verify-copr");
            let limit = args
                .windows(2)
                .find(|w| w[0] == "--limit")
                .and_then(|w| w[1].parse::<usize>().ok())
                .unwrap_or(40);
            let max_copr_fetch = args
                .windows(2)
                .find(|w| w[0] == "--max-copr")
                .and_then(|w| w[1].parse::<usize>().ok())
                .unwrap_or(80);
            let tier_filter = args
                .windows(2)
                .find(|w| w[0] == "--tier")
                .and_then(|w| w[1].parse::<u8>().ok());
            let csv_path = args
                .windows(2)
                .find(|w| w[0] == "--csv-path")
                .map(|w| std::path::PathBuf::from(&w[1]));
            let opts = web_data::ebible_discovery::DiscoverOptions {
                write_queued,
                limit,
                tier_filter,
                csv_path,
                verify_copr,
                max_copr_fetch,
            };
            match web_data::ebible_discovery::run_discover_ebible(&root, &opts) {
                Ok(rep) => {
                    println!("=== eBible Discovery (SPDX Fail-Closed + ISO 15924) ===");
                    println!(
                        "  filas={} | existentes={} | no_vivas={} | rechazadas_lic/-ND={} | sin_fuente={} | aceptadas={} | escritas={}",
                        rep.total_rows,
                        rep.skipped_existing,
                        rep.rejected_non_living,
                        rep.rejected_license_or_nd,
                        rep.rejected_missing_font,
                        rep.accepted.len(),
                        rep.appended_to_registry
                    );
                    if !write_queued {
                        for c in &rep.accepted {
                            print!(
                                "{}",
                                web_data::ebible_discovery::format_queued_toml_block(c)
                            );
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error bloqueante en discover-ebible: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "discover-door43" => {
            let write_queued = args.iter().any(|a| a == "--write-queued");
            let include_preprod = args.iter().any(|a| a == "--include-preprod");
            let limit = args
                .windows(2)
                .find(|w| w[0] == "--limit")
                .and_then(|w| w[1].parse::<usize>().ok())
                .unwrap_or(40);
            let tier_filter = args
                .windows(2)
                .find(|w| w[0] == "--tier")
                .and_then(|w| w[1].parse::<u8>().ok());
            let json_path = args
                .windows(2)
                .find(|w| w[0] == "--json-path")
                .map(|w| std::path::PathBuf::from(&w[1]));
            let opts = web_data::door43_discovery::DiscoverDoor43Options {
                write_queued,
                limit,
                tier_filter,
                json_path,
                include_preprod,
            };
            match web_data::door43_discovery::run_discover_door43(&root, &opts) {
                Ok(rep) => {
                    println!("=== Door43 DCS Discovery (SPDX Fail-Closed + ISO 15924) ===");
                    println!(
                        "  items={} | existentes={} | no_vivas={} | rechazadas_lic/-ND={} | sin_fuente={} | aceptadas={} | escritas={}",
                        rep.total_items,
                        rep.skipped_existing,
                        rep.rejected_non_living,
                        rep.rejected_license_or_nd,
                        rep.rejected_missing_font,
                        rep.accepted.len(),
                        rep.appended_to_registry
                    );
                }
                Err(e) => {
                    eprintln!("Error bloqueante en discover-door43: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "discover-openbible" => {
            let write_queued = args.iter().any(|a| a == "--write-queued");
            let limit = args
                .windows(2)
                .find(|w| w[0] == "--limit")
                .and_then(|w| w[1].parse::<usize>().ok())
                .unwrap_or(40);
            let tier_filter = args
                .windows(2)
                .find(|w| w[0] == "--tier")
                .and_then(|w| w[1].parse::<u8>().ok());
            let json_path = args
                .windows(2)
                .find(|w| w[0] == "--json-path")
                .map(|w| std::path::PathBuf::from(&w[1]));
            let opts = web_data::openbible_discovery::DiscoverOpenBibleOptions {
                write_queued,
                limit,
                tier_filter,
                json_path,
            };
            match web_data::openbible_discovery::run_discover_openbible(&root, &opts) {
                Ok(rep) => {
                    println!("=== Open.Bible Discovery (SPDX Fail-Closed + ISO 15924) ===");
                    println!(
                        "  items={} | existentes={} | no_vivas={} | rechazadas_lic/-ND={} | sin_fuente={} | aceptadas={} | escritas={}",
                        rep.total_items,
                        rep.skipped_existing,
                        rep.rejected_non_living,
                        rep.rejected_license_or_nd,
                        rep.rejected_missing_font,
                        rep.accepted.len(),
                        rep.appended_to_registry
                    );
                }
                Err(e) => {
                    eprintln!("Error bloqueante en discover-openbible: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "promote-queued" => {
            let tier = args
                .windows(2)
                .find(|w| w[0] == "--tier")
                .and_then(|w| w[1].parse::<u8>().ok());
            let batch = args
                .windows(2)
                .find(|w| w[0] == "--batch" || w[0] == "--limit")
                .and_then(|w| w[1].parse::<usize>().ok())
                .unwrap_or(10);
            let priority_impact = !args.iter().any(|a| a == "--fifo");
            let opts = web_data::promote_queued::PromoteQueuedOptions {
                tier,
                batch,
                priority_impact,
            };
            match web_data::promote_queued::run_promote_queued(&root, &opts) {
                Ok(rep) => {
                    println!("=== Ekovoz Promote-Queued Wave ===");
                    println!(
                        "  intentados={} | promovidos={} ({:?}) | cuarentena={} ({:?})",
                        rep.attempted,
                        rep.promoted.len(),
                        rep.promoted,
                        rep.quarantined.len(),
                        rep.quarantined
                    );
                }
                Err(e) => {
                    eprintln!("Error en promote-queued: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "tier-progress" => {
            match web_data::tier_progress::render_tier_progress_table(&root) {
                Ok(hud) => println!("{}", hud),
                Err(e) => {
                    eprintln!("Error calculando tier-progress: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "sync-web-manifests" => {
            match web_data::manifest_sync::sync_web_manifests_only(&root) {
                Ok(rep) => {
                    println!(
                        "=== Sync Web Manifests O(Delta) OK: {} packs | {} entradas | {} cuarentenas ===",
                        rep.packs_synced, rep.manifest_entries, rep.quarantined_count
                    );
                }
                Err(e) => {
                    eprintln!("Error en sync-web-manifests: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "build-direct-pdfs-24" => {
            let web_dir = root.join("web");
            match crate::direct_pdfs_and_og::build_direct_pdfs_24_and_manifests(&root, &web_dir) {
                Ok(n) => println!("=== Direct PDFs 24 OK: {} PDFs JHN Simplex + 8 tarjetas OG ===", n),
                Err(e) => {
                    eprintln!("Error en build-direct-pdfs-24: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "graduate-tiers" => {
            let apply = args.iter().any(|a| a == "--apply");
            match web_data::tier_graduation::run_graduate_tiers(&root, apply) {
                Ok(rep) => {
                    println!(
                        "=== Graduate Tiers (apply={}) OK: {} evaluados | {} graduados {:?} | {} listos ===",
                        apply,
                        rep.checked_candidates,
                        rep.graduated.len(),
                        rep.graduated,
                        rep.remaining_ready
                    );
                }
                Err(e) => {
                    eprintln!("Error en graduate-tiers: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "rebuild-from-wal" => {
            let lang = args
                .windows(2)
                .find(|w| w[0] == "--lang")
                .map(|w| w[1].as_str())
                .unwrap_or("");
            if lang.is_empty() {
                eprintln!("Uso: xtask rebuild-from-wal --lang <iso_code>");
                std::process::exit(1);
            }
            match web_data::wal_ekpack_builder::rebuild_ekpack_from_wal(
                &root,
                lang,
                editorial_core::signature::SigningKeyPolicy::ReleaseRequired,
            ) {
                Ok(rep) => {
                    println!(
                        "=== Rebuild From WAL OK: {} -> {} ({} vv., {} empates pendientes, {} B, wasm={}) ===",
                        rep.lang_code,
                        rep.output_path.display(),
                        rep.verses_emitted,
                        rep.pending_ties,
                        rep.bytes,
                        rep.verified_wasm
                    );
                }
                Err(e) => {
                    eprintln!("Error en rebuild-from-wal: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "ingest-workshop-patch" => {
            let path_str = args
                .windows(2)
                .find(|w| w[0] == "--file" || w[0] == "--patch")
                .map(|w| w[1].as_str())
                .unwrap_or("");
            if path_str.is_empty() {
                eprintln!("Uso: xtask ingest-workshop-patch --file <ruta.json|jsonl>");
                std::process::exit(1);
            }
            match web_data::tier_graduation::run_ingest_workshop_patch(
                &root,
                std::path::Path::new(path_str),
            ) {
                Ok(rep) => {
                    println!(
                        "=== Ingest Workshop Patch OK: {} parches aceptados (total WAL={}) ===",
                        rep.accepted_count, rep.folded_wal_total
                    );
                }
                Err(e) => {
                    eprintln!("Error en ingest-workshop-patch: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "scale-wave" => {
            let tier = args
                .windows(2)
                .find(|w| w[0] == "--tier")
                .and_then(|w| w[1].parse::<u8>().ok());
            let batch = args
                .windows(2)
                .find(|w| w[0] == "--batch" || w[0] == "--limit")
                .and_then(|w| w[1].parse::<usize>().ok())
                .unwrap_or(10);
            match web_data::wave_orchestrator::run_scale_wave(&root, tier, batch) {
                Ok(rep) => {
                    println!(
                        "=== Scale Wave OK: intentados={} | promovidos={} | cuarentena={} | packs={} | web={} B ===",
                        rep.promote.attempted,
                        rep.promote.promoted.len(),
                        rep.promote.quarantined.len(),
                        rep.sync.packs_synced,
                        rep.checkpoint.web_bytes
                    );
                }
                Err(e) => {
                    eprintln!("Error en scale-wave: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "verify-wave-fast" => {
            let deep = args.iter().any(|a| a == "--deep");
            match web_data::wave_orchestrator::run_verify_wave_fast_with_options(&root, deep) {
                Ok(rep) => {
                    println!(
                        "=== Verify Wave {} OK: registro={} | packs EV3={} | manifiesto={} | web={} / {} B ===",
                        if deep { "Deep (N/N)" } else { "Fast" },
                        rep.registry_entries,
                        rep.active_packs_verified,
                        rep.manifest_entries,
                        rep.web_bytes,
                        rep.web_budget_limit_bytes
                    );
                }
                Err(e) => {
                    eprintln!("Error en verify-wave-fast: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        "sweep-open-supply" => {
            let opts = parse_sweep_open_supply_args(&args);
            match web_data::open_supply_sweep::run_sweep_open_supply(&root, &opts) {
                Ok(rep) => {
                    println!(
                        "=== Sweep Open Supply OK: ebible={} | door43={} | openbible={} | escritas={} | L1_desbloqueados={} ===",
                        rep.ebible_accepted,
                        rep.door43_accepted,
                        rep.openbible_accepted,
                        rep.appended_total,
                        rep.unlocked_queued_l1_speakers
                    );
                }
                Err(e) => {
                    eprintln!("Error en sweep-open-supply: {}", e);
                    std::process::exit(1);
                }
            }
            true
        }
        _ => false,
    }
}

pub fn parse_sweep_open_supply_args(
    args: &[String],
) -> web_data::open_supply_sweep::SweepOpenSupplyOptions {
    let write_queued = args.iter().any(|a| a == "--write-queued");
    let max_copr_fetch = args
        .windows(2)
        .find(|w| w[0] == "--max-copr")
        .and_then(|w| w[1].parse::<usize>().ok())
        .unwrap_or(250);
    let limit_per_source = args
        .windows(2)
        .find(|w| w[0] == "--limit")
        .and_then(|w| w[1].parse::<usize>().ok())
        .unwrap_or(60);
    let tier_filter = args
        .windows(2)
        .find(|w| w[0] == "--tier")
        .and_then(|w| w[1].parse::<u8>().ok());
    web_data::open_supply_sweep::SweepOpenSupplyOptions {
        write_queued,
        max_copr_fetch,
        limit_per_source,
        tier_filter,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_sweep_open_supply_args;

    #[test]
    fn test_hrv12_scale_cli_parses_sweep_open_supply_args() {
        let args: Vec<String> = vec![
            "xtask",
            "sweep-open-supply",
            "--write-queued",
            "--max-copr",
            "320",
            "--limit",
            "45",
            "--tier",
            "1",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let parsed = parse_sweep_open_supply_args(&args);
        assert!(parsed.write_queued);
        assert_eq!(parsed.max_copr_fetch, 320);
        assert_eq!(parsed.limit_per_source, 45);
        assert_eq!(parsed.tier_filter, Some(1));
    }
}
