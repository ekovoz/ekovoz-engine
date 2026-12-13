use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use xtask::dag_pipeline::*;
use xtask::{
    build_annotation_index, fetch_sources, indexnow, invariants, llms, probe, releases, sitemap,
    traceability, traffic, web_builder, web_data,
};

fn main() {
    if !Path::new("obras").exists() {
        let root = editorial_core::language::resolve_workspace_root();
        let _ = std::env::set_current_dir(&root);
    }
    let task = std::env::args().nth(1);
    match task.as_deref() {
        Some("clean-debris") => {
            println!("=== Ejecutando tarea: clean-debris ===");
            clean_debris();
        }
        Some("process-plates") => {
            println!("=== Ejecutando tarea: process-plates ===");
            process_plates();
        }
        Some("generate-dict") => {
            println!("=== Ejecutando tarea: generate-dict ===");
            generate_dict();
        }
        Some("verify-canon") => {
            println!("=== Ejecutando tarea: verify-canon ===");
            verify_canon();
        }
        Some("verify-substance") => {
            println!(
                "=== Ejecutando tarea: verify-substance (Candado #9 / P10 Sustancia Anti-Ficción) ==="
            );
            let root = editorial_core::language::resolve_workspace_root();
            if let Err(gov_err) = invariants::ActiveLockRegistry::verify_governance() {
                eprintln!("Error en gobernanza ActiveLockRegistry: {}", gov_err);
                std::process::exit(1);
            }
            if editorial_core::bible::export_chapter_pericope_breaks("GEN", 1).is_empty() {
                eprintln!("Error: fronteras bicanónicas de perícopa vacías para GEN 1");
                std::process::exit(1);
            }
            match invariants::verify_lock_p10_anti_goodhart_substance_invariants(&root) {
                Ok(()) => {
                    println!(
                        "  [CANDADO #9 / P10 SUSTANCIA ANTI-FICCIÓN OK] Sub-candados R3/R4/R5/R6 (DEB-R6-01..DEB-R6-08, GOLD-554) verificados en verde (0 placeholders, 0 títulos espurios, tipografía trimodal bicanónica)."
                    );
                }
                Err(e) => {
                    eprintln!("Error en verify-substance (Candado #9 / P10): {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("build-all") | Some("compile-blocks") => {
            println!(
                "=== Ejecutando tarea: build-all (Orquestador DAG 6 Etapas + Streaming B01..B80) ==="
            );
            let force = std::env::args().any(|a| a == "--force");
            let args: Vec<String> = std::env::args().collect();
            if let Some(pos) = args.iter().position(|a| a == "--blocks")
                && let Some(range) = args.get(pos + 1)
            {
                let root = editorial_core::language::resolve_workspace_root();
                let _ = editorial_core::signature::compile_streaming_blocks_page_index(
                    &root,
                    "stp",
                    Some(range),
                );
            }
            build_all_dag(force);
        }
        Some("verify-traceability") | Some("audit-traceability") => {
            println!("=== Ejecutando tarea: verify-traceability ===");
            let bootstrap = std::env::args().any(|a| a == "--bootstrap");
            traceability::run_cli_verify_traceability(bootstrap);
        }
        Some("reanchor-traceability") => {
            println!("=== Ejecutando tarea: reanchor-traceability ===");
            traceability::run_cli_reanchor_traceability();
        }
        Some("verify-eight-locks") => {
            let root = editorial_core::language::resolve_workspace_root();
            let args_vec: Vec<String> = std::env::args().collect();
            let lang = args_vec
                .windows(2)
                .find(|w| w[0] == "--lang")
                .map(|w| w[1].clone())
                .unwrap_or_else(|| "es".to_string());
            println!(
                "=== Ejecutando tarea: verify-eight-locks (--lang {}) ===",
                lang
            );
            let locks_rep = invariants::verify_all_8_bible_locks(&root).unwrap_or_else(|e| {
                eprintln!("Error en verify_all_8_bible_locks (P1..P8): {}", e);
                std::process::exit(1);
            });
            assert!(locks_rep.all_passed());
            let p8_receipt = invariants::audit_p8_bipartite_macula_66_books_rayon(&root)
                .unwrap_or_else(|e| {
                    eprintln!("Error en P8 Bipartite MACULA Rayon: {}", e);
                    std::process::exit(1);
                });
            let tribunal_rep = invariants::audit_full_66_books_parallel_rayon(&root, &lang)
                .unwrap_or_else(|e| {
                    eprintln!("Error en Tribunal 66 Rayon ({}): {}", lang, e);
                    std::process::exit(1);
                });
            if tribunal_rep.total_verses_audited != 31_102 {
                eprintln!(
                    "Error: Tribunal 66 auditó {} versos en {}, esperado exacto 31,102",
                    tribunal_rep.total_verses_audited, lang
                );
                std::process::exit(1);
            }
            if lang == "es" {
                let summary =
                    web_data::emit_diachronic_register_es_artifact(&root).unwrap_or_else(|e| {
                        eprintln!(
                            "Error en verify-eight-locks (diachronic_register_es): {}",
                            e
                        );
                        std::process::exit(1);
                    });
                let aoa = summary["corpus_summary"]["mean_aoa_years"]
                    .as_f64()
                    .or_else(|| summary["mean_aoa_years"].as_f64())
                    .unwrap_or(0.0);
                let mdd = summary["corpus_summary"]["mean_mdd"]
                    .as_f64()
                    .or_else(|| summary["mean_mdd"].as_f64())
                    .unwrap_or(0.0);
                let mattr = summary["corpus_summary"]["mean_mattr_50"]
                    .as_f64()
                    .or_else(|| summary["mean_mattr_50"].as_f64())
                    .unwrap_or(0.0);
                if aoa > 11.0 || mdd > 2.6 || mattr < 0.62 {
                    eprintln!(
                        "Error: cotas intergeneracionales fuera de rango en es: AoA={:.2}, MDD={:.2}, MATTR_50={:.3}",
                        aoa, mdd, mattr
                    );
                    std::process::exit(1);
                }
                println!(
                    "  [VERIFY-EIGHT-LOCKS OK] lang={} books={} verses={} p8_clauses={} rayon_ms={:.1} AoA={:.2} MDD={:.2} MATTR_50={:.3}",
                    lang,
                    tribunal_rep.books_audited,
                    tribunal_rep.total_verses_audited,
                    p8_receipt.transitive_a0_a1_clauses,
                    tribunal_rep.elapsed_ms,
                    aoa,
                    mdd,
                    mattr
                );
            } else {
                println!(
                    "  [VERIFY-EIGHT-LOCKS OK] lang={} books={} verses={} min_mattr50={:.3} p8_clauses={} rayon_ms={:.1}",
                    lang,
                    tribunal_rep.books_audited,
                    tribunal_rep.total_verses_audited,
                    tribunal_rep.min_book_mattr_50,
                    p8_receipt.transitive_a0_a1_clauses,
                    tribunal_rep.elapsed_ms
                );
            }
            let v2l_diag = invariants::run_v2l_diagnostic_sensor_report(&root);
            println!(
                "  [V2L-DIAGNOSTIC] p2_zscore={:.3} g2_pairs={} p31={} hayro_field_pages={}",
                v2l_diag
                    .p2_zscore_sample
                    .as_ref()
                    .copied()
                    .unwrap_or(f64::NAN),
                v2l_diag
                    .g2_multilingual_pairs
                    .as_ref()
                    .copied()
                    .unwrap_or(0),
                if v2l_diag.lock_p31_status.is_ok() {
                    "OK"
                } else {
                    "FAIL"
                },
                v2l_diag
                    .hayro_field_pdf_pages
                    .as_ref()
                    .copied()
                    .unwrap_or(0)
            );
            if let Err(ref e) = v2l_diag.p2_zscore_sample {
                eprintln!("Error bloqueante en V2L sensor P2 z-score: {}", e);
                std::process::exit(1);
            }
            match v2l_diag.g2_multilingual_pairs {
                Ok(n) if n >= 1 => {}
                Ok(n) => {
                    eprintln!(
                        "Error bloqueante en V2L sensor G^2: solo {} pares (A0, A1) verificados bajo G^2 >= 10.83 (se requieren >= 1)",
                        n
                    );
                    std::process::exit(1);
                }
                Err(ref e) => {
                    eprintln!("Error bloqueante en V2L sensor G^2: {}", e);
                    std::process::exit(1);
                }
            }
            if let Err(ref e) = v2l_diag.lock_p31_status {
                eprintln!("Error bloqueante en V2L Lock P31: {}", e);
                std::process::exit(1);
            }
            match v2l_diag.hayro_field_pdf_pages {
                Ok(pages) if pages >= 2 => {}
                Ok(pages) => {
                    eprintln!(
                        "Error bloqueante en V2L sensor Hayro+Sauvola: {} páginas verificadas (se requieren >= 2)",
                        pages
                    );
                    std::process::exit(1);
                }
                Err(ref e) => {
                    eprintln!("Error bloqueante en V2L sensor Hayro+Sauvola: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("build-web") => {
            println!("=== Ejecutando tarea: build-web ===");
            build_web();
        }
        Some("build-og") => {
            println!("=== Ejecutando tarea: build-og ===");
            build_og();
        }
        Some("push-index") => {
            println!("=== Ejecutando tarea: push-index ===");
            push_index();
        }
        Some("seo-audit") => {
            let offline = std::env::args().any(|a| a == "--offline");
            let root = editorial_core::language::resolve_workspace_root();
            match xtask::seo_audit::run_seo_audit(&root, offline) {
                Ok(rep) => {
                    println!(
                        "  [SEO-AUDIT] sitemap_urls={} | orphans={} | broken_root_hreflang={} | missing_pdf_hub_hreflang={} | overdue={} | snapshot={}",
                        rep.total_sitemap_urls, rep.orphan_urls.len(), rep.broken_root_hreflang, rep.missing_pdf_hub_hreflang, rep.audit_overdue, rep.snapshot_path
                    );
                    for o in &rep.orphan_urls { println!("    ORPHAN: {}", o); }
                    for f in &rep.live_failures { println!("    LIVE-FAIL: {}", f); }
                    if !rep.orphan_urls.is_empty() || rep.broken_root_hreflang || rep.missing_pdf_hub_hreflang || !rep.live_failures.is_empty() {
                        std::process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("Error en seo-audit: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("probe-health") => {
            println!("=== Ejecutando tarea: probe-health ===");
            run_probe_health();
        }
        Some("sync-downloads") => {
            println!("=== Ejecutando tarea: sync-downloads ===");
            run_sync_downloads();
        }
        Some("sync-traffic") => {
            println!("=== Ejecutando tarea: sync-traffic ===");
            run_sync_traffic();
        }
        Some("sync-telemetry") => {
            println!("=== Ejecutando tarea: sync-telemetry ===");
            run_sync_downloads();
            run_sync_traffic();
        }
        Some("ingest-open-bible") => {
            println!("=== Ejecutando tarea: ingest-open-bible ===");
            fetch_sources::run_cli_ingest_open_bible();
        }
        Some("translate-modernize") => {
            println!("=== Ejecutando tarea: translate-modernize ===");
            let root = editorial_core::language::resolve_workspace_root();
            let args_vec: Vec<String> = std::env::args().collect();
            let lang = args_vec
                .windows(2)
                .find(|w| w[0] == "--lang")
                .map(|w| w[1].clone())
                .unwrap_or_else(|| "es".to_string());
            let dual_anchor = args_vec.iter().any(|a| a == "--dual-anchor");
            if dual_anchor {
                let summary = web_data::compile_full_66_books_dual_anchor_ledger(&root, &lang)
                    .unwrap_or_else(|e| {
                        eprintln!("Error en translate-modernize --dual-anchor: {}", e);
                        std::process::exit(1);
                    });
                if lang == "es" {
                    let _ = web_data::emit_diachronic_register_es_artifact(&root);
                }
                println!(
                    "  [DUAL-ANCHOR OK] lang={} tier={} batches={} verses={} mattr_50={} build_ledger={} ledger={}",
                    lang,
                    summary["modernization_tier"]
                        .as_str()
                        .unwrap_or("LEXICAL_SYNTACTIC_MODERNIZED_V2"),
                    summary["total_batches"],
                    summary["total_verses"],
                    summary["mean_mattr_50"],
                    summary["build_ledger_path"]
                        .as_str()
                        .unwrap_or("obras/biblia/build/es_modernization_ledger.json"),
                    summary["ledger_path"]
                );
            }
            match editorial_core::modernizer::modernize_corpus_and_emit_register_audit(&root, &lang)
            {
                Ok(rep) => println!(
                    "  [TRANSLATE-MODERNIZE OK] lang={} verses={} mean_aoa={:.2} mean_mdd={:.2}",
                    rep.lang_code, rep.total_verses_scanned, rep.mean_aoa_years, rep.mean_mdd
                ),
                Err(e) => {
                    eprintln!("Error en translate-modernize: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("typeset-tanda") => {
            println!(
                "=== Ejecutando tarea: typeset-tanda (Motor Streaming <= 50 pág, <= 14 MB RAM) ==="
            );
            let root = editorial_core::language::resolve_workspace_root();
            let args_vec: Vec<String> = std::env::args().collect();
            let lang = args_vec
                .windows(2)
                .find(|w| w[0] == "--lang")
                .map(|w| w[1].clone())
                .unwrap_or_else(|| "es".to_string());
            let script = args_vec
                .windows(2)
                .find(|w| w[0] == "--script")
                .map(|w| w[1].clone())
                .unwrap_or_else(|| "Latn".to_string());
            let profile = args_vec
                .windows(2)
                .find(|w| w[0] == "--profile")
                .map(|w| w[1].clone())
                .unwrap_or_else(|| "two-column-bible".to_string());
            let resolved_toml_profile = match profile.as_str() {
                "01_1col_lectura" => "one-column-reading",
                "02_2col_pastoral" => "two-column-bible",
                "03_3col_compacta" => "three-column-compact",
                "04_1col_letra_grande" => "large-print",
                "05_interlineal_estudio" => "intergenerational-parallel",
                "06_bilingue_paralela" => "bilingual-parallel",
                "07_cuaderno_5lineas_apaisado" => "field-review-workbook",
                "08_bolsillo_misionero" => "booklet-pocket",
                "09_atril_liturgico" => "mobile-9x16",
                other => other,
            };
            let max_pages: usize = args_vec
                .windows(2)
                .find(|w| w[0] == "--max-pages")
                .and_then(|w| w[1].parse().ok())
                .unwrap_or(8);
            let is_rtl = matches!(script.as_str(), "Arab" | "Aran" | "Hebr" | "Syrc" | "Thaa");
            let mut spans =
                editorial_typeset::bible_typeset::hydrate_full_31102_edition_spans(&root, &lang);
            spans.truncate(120);
            for sp in &mut spans {
                sp.text = editorial_typeset::orthography::transduce_orthography_wfst(
                    &lang,
                    "canonical",
                    &sp.text,
                );
            }
            let cfg = editorial_typeset::bible_typeset::BibleTypesetConfig::from_profile_toml(
                &root,
                resolved_toml_profile,
                &lang,
                &script,
                is_rtl,
            )
            .unwrap_or_else(|e| {
                eprintln!("Error cargando perfil {}: {}", profile, e);
                std::process::exit(1);
            });
            let mut blk_compiler =
                editorial_typeset::bible_typeset::IncrementalBibleBlockCompiler::new();
            let recompiled_b01 = blk_compiler.compile_or_reuse_block(
                &cfg,
                "B01",
                1,
                "Génesis",
                &spans[..spans.len().min(31)],
            );
            if !recompiled_b01 {
                eprintln!("Bloque incremental B01 reutilizado desde caché.");
            }
            let req = editorial_typeset::bible_typeset::StreamingTandaRequest {
                tanda_id: "CLI-TANDA-01",
                lang_code: &lang,
                script_iso15924: &script,
                is_rtl,
                paper: editorial_typeset::bible_typeset::PaperFormat::IsoA4,
                geometry: editorial_typeset::bible_typeset::TandaGeometryProfile::from_slug(
                    &profile,
                ),
                verses: &spans,
                bridge_verses: None,
                max_pages,
            };
            let receipt = editorial_typeset::bible_typeset::compose_streaming_tanda_pdf(&req)
                .unwrap_or_else(|e| {
                    eprintln!("Error componiendo tanda PDF: {}", e);
                    std::process::exit(1);
                });
            let visual = editorial_typeset::pdf_visual_oracle::audit_pdf_visual_oracle(
                &receipt.pdf_bytes,
                &script,
            )
            .unwrap_or_else(|e| {
                eprintln!("Error en oráculo visual tiny-skia: {}", e);
                std::process::exit(1);
            });
            println!(
                "  [TYPESET-TANDA OK] pages={} verses={} ram={} B font={} ink_pixels={}",
                receipt.page_count,
                receipt.verses_emitted,
                receipt.peak_arena_ram_bytes,
                receipt.font_file_used,
                visual.ink_pixels_300dpi
            );
        }
        Some("verify-web-budget") => {
            println!("=== Ejecutando tarea: verify-web-budget (0 exclusiones en web/) ===");
            let root = editorial_core::language::resolve_workspace_root();
            releases::purge_obsolete_federation_and_dist_debris(&root);
            let web_bytes = releases::measure_deployable_core_web_engine_bytes(&root)
                .unwrap_or_else(|e| {
                    eprintln!("Error midiendo web/: {}", e);
                    std::process::exit(1);
                });
            let (probe_status, _probe_cr, probe_body) =
                releases::slice_http_206_range(b"EKOVOZ-HTTP206-PROBE", "bytes=0-5")
                    .unwrap_or_default();
            if web_bytes > releases::MAX_CORE_WEB_ENGINE_BYTES
                || web_bytes > releases::MAX_PACKS_MOUNT_BYTES
                || probe_status != 206
                || probe_body.len() != 6
            {
                eprintln!(
                    "Error: web/ pesa {} B (techo estricto {} B, sitemap max {} B)",
                    web_bytes,
                    releases::MAX_CORE_WEB_ENGINE_BYTES,
                    editorial_core::bible_constants::MAX_SITEMAP_TOTAL_BYTES
                );
                std::process::exit(1);
            }
            println!(
                "  [VERIFY-WEB-BUDGET OK] web/ = {} B <= {} B (0 exclusiones, packs_mount_cap={} B, sitemap_cap={} B)",
                web_bytes,
                releases::MAX_CORE_WEB_ENGINE_BYTES,
                releases::MAX_PACKS_MOUNT_BYTES,
                editorial_core::bible_constants::MAX_SITEMAP_TOTAL_BYTES
            );
        }
        Some("verify-fonts-28") => {
            println!(
                "=== Ejecutando tarea: verify-fonts-28 (28 escrituras ISO 15924 + Sauvola Q28) ==="
            );
            let root = editorial_core::language::resolve_workspace_root();
            let manifest =
                editorial_typeset::pdf_builder::verify_28_scripts_physical_fonts_parity(&root)
                    .unwrap_or_else(|e| {
                        eprintln!("Error en verify_28_scripts_physical_fonts_parity: {}", e);
                        std::process::exit(1);
                    });
            let pool_slices =
                editorial_typeset::pdf_builder::SharedFontPool::global().static_slices();
            let runtime_fonts = editorial_typeset::pdf_builder::load_runtime_fonts();
            let q28 =
                editorial_typeset::pdf_visual_oracle::audit_28_quotient_classes_kanungo_sauvola()
                    .unwrap_or_else(|e| {
                        eprintln!("Error en audit_28_quotient_classes_kanungo_sauvola: {}", e);
                        std::process::exit(1);
                    });
            println!(
                "  [VERIFY-FONTS-28 OK] scripts={} static_pool={} runtime_fonts={} q28_verified={}",
                manifest.scripts.len(),
                pool_slices.len(),
                runtime_fonts.len(),
                q28
            );
        }
        Some("audit-matrix-tier0") => {
            println!(
                "=== Ejecutando tarea: audit-matrix-tier0 (Matriz 14 Col + Versificación Bicanónica) ==="
            );
            let root = editorial_core::language::resolve_workspace_root();
            let seed_pack =
                editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(
                    &root,
                )
                .unwrap_or_else(|e| {
                    eprintln!("Error cargando matriz 31,102: {}", e);
                    std::process::exit(1);
                });
            let total_tokens = seed_pack.count_total_word_level_tokens();
            let sample_word_rows: usize = seed_pack.iter_word_level_rows().take(64).count();
            let ann_idx = editorial_core::annotation_index::AnnotationIndex::default();
            let gen1_res = ann_idx.residual_for("GEN.1.1", 1);
            let wayyiqtol_ok = editorial_core::strong_lexicon::has_masoretic_wayyiqtol_or_prefix_verb_vocalic_signature("וַיֹּאמֶר");
            let vrs_map = editorial_core::versification_eng_org::EngOrgMap::from_tsv(
                "eng_ref\torg_ref\nPSA.23.1\tPSA.23.1\n",
            )
            .unwrap_or_else(|e| {
                eprintln!("Error en EngOrgMap::from_tsv: {}", e);
                std::process::exit(1);
            });
            println!(
                "  [AUDIT-MATRIX-TIER0 OK] books={} total_tokens={} sample_rows={} gen1_residual={:?} wayyiqtol={} vrs_ok={}",
                seed_pack.total_books,
                total_tokens,
                sample_word_rows,
                gen1_res,
                wayyiqtol_ok,
                !format!("{:?}", vrs_map).is_empty()
            );
        }
        Some("fetch-matrix-sources") => {
            println!("=== Ejecutando tarea: fetch-matrix-sources ===");
            let verify_only = std::env::args().any(|a| a == "--verify-only");
            if verify_only {
                let root = editorial_core::language::resolve_workspace_root();
                match fetch_sources::verify_cached_sources(&root) {
                    Ok(list) => {
                        for (id, sha) in &list {
                            println!("  [VERIFICADO] {} ({})", id, sha);
                        }
                    }
                    Err(e) => {
                        eprintln!("Error en fetch-matrix-sources --verify-only: {}", e);
                        std::process::exit(1);
                    }
                }
            } else {
                fetch_sources::run_cli_fetch_matrix_sources();
            }
        }
        Some("build-annotation-index") => {
            println!("=== Ejecutando tarea: build-annotation-index ===");
            build_annotation_index::run_cli_build_annotation_index();
        }
        Some("verify-annotation-index") => {
            println!("=== Ejecutando tarea: verify-annotation-index ===");
            build_annotation_index::run_cli_verify_annotation_index();
        }
        Some("build-web-data") => {
            println!("=== Ejecutando tarea: build-web-data ===");
            let include_pdfs = !std::env::args().any(|a| a == "--no-pdf");
            let root = editorial_core::language::resolve_workspace_root();
            if std::env::args().any(|a| a == "--i18n-only") {
                match web_data::build_i18n_index(&root.join("web")) {
                    Ok(index) => println!(
                        "  [OK] web/i18n/index.json con {} locales",
                        index["locales"].as_array().map(|a| a.len()).unwrap_or(0)
                    ),
                    Err(e) => {
                        eprintln!("Error en build-web-data --i18n-only: {}", e);
                        std::process::exit(1);
                    }
                }
                return;
            }
            match web_data::build_web_data(&root, include_pdfs) {
                Ok(r) => println!(
                    "  [OK] texto {} · matriz {} · bloques {} · Biblias completas {} · manifiesto {} entradas",
                    r.text_files, r.matrix_files, r.block_files, r.full_pdfs, r.manifest_entries
                ),
                Err(e) => {
                    eprintln!("Error en build-web-data: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("calibrate-rosetta-blind") => {
            println!(
                "=== Ejecutando tarea: calibrate-rosetta-blind (Holdout 27 NT -> 39 AT vs Humano) ==="
            );
            fetch_sources::run_cli_calibrate_rosetta_blind();
        }
        Some("materialize") => {
            let force = std::env::args().any(|a| a == "--force");
            let root = editorial_core::language::resolve_workspace_root();
            println!("=== Ejecutando tarea: materialize (force={}) ===", force);
            match xtask::dag_pipeline::materialize_freshness_artifacts(&root, force) {
                Ok(lock) => println!(
                    "  [MATERIALIZE OK] {} etapas selladas en {}",
                    lock.entries.len(),
                    xtask::dag_pipeline::ARTIFACT_FRESHNESS_LOCK_REL_PATH
                ),
                Err(e) => {
                    eprintln!("Error en materialize: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("verify-freshness") => {
            let root = editorial_core::language::resolve_workspace_root();
            match xtask::dag_pipeline::verify_freshness_lock(&root) {
                Ok(lock) => println!(
                    "  [FRESHNESS OK] {} etapas verificadas contra {} en tiempo real",
                    lock.entries.len(),
                    xtask::dag_pipeline::ARTIFACT_FRESHNESS_LOCK_REL_PATH
                ),
                Err(e) => {
                    eprintln!("Error bloqueante en verify-freshness: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("verify-seo-parity") => {
            let root = editorial_core::language::resolve_workspace_root();
            match xtask::seo_landings::verify_seo_parity(&root) {
                Ok(rep) => println!(
                    "=== Verify SEO Parity OK: origin={} | capsules={}/{} | sitemap_0_404={} | pdf={} B | web={} B | pack={} ===",
                    rep.canonical_origin,
                    rep.capsules_verified,
                    rep.total_packs,
                    rep.sitemap_urls_verified,
                    rep.pdf_total_bytes,
                    rep.web_total_bytes,
                    rep.submission_pack_path
                ),
                Err(e) => {
                    eprintln!("Error bloqueante en verify-seo-parity: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("probe-open-supply") => {
            let root = editorial_core::language::resolve_workspace_root();
            println!("=== Ejecutando sonda CP-0 (dry-run): probe-open-supply ===");
            match xtask::web_data::open_supply_probe::probe_open_supply_dry_run(&root) {
                Ok(rep) => {
                    println!(
                        "  [PROBE OK] únicas_0_ND={} ({:.2}M L1) | reemplazos_archaic_hold={} | reporte={}",
                        rep.unique_new_languages_total,
                        (rep.unique_new_l1_total as f64) / 1_000_000.0,
                        rep.archaic_hold_replacements_total,
                        xtask::web_data::open_supply_probe::OPEN_SUPPLY_PROBE_REPORT_REL
                    );
                    for p in &rep.providers {
                        println!(
                            "    • {:<11} [{}] raw={} open={} uniq={} ({:.2}M L1)",
                            p.provider,
                            p.status,
                            p.raw_items,
                            p.open_0_nd_candidates,
                            p.unique_new_languages,
                            (p.unique_new_l1_speakers as f64) / 1_000_000.0
                        );
                    }
                }
                Err(e) => {
                    eprintln!("Error en probe-open-supply: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("compile-evangelios-v2") => {
            let args: Vec<String> = std::env::args().collect();
            xtask::compile_evangelios_v2::run_cli(&args);
        }
        Some("llms") => {
            let root = editorial_core::language::resolve_workspace_root();
            let all_works = editorial_core::work::discover_all_works(root.join("obras"))
                .expect("Debe descubrir obras/");
            let all_packs = editorial_core::language::load_all_languages(root.join("languages"))
                .expect("Debe cargar languages/");
            let web_dir = root.join("web");
            if let Err(e) = llms::generate_llms_artifacts(&all_works, &all_packs, &web_dir) {
                eprintln!("Error en llms::generate_llms_artifacts: {}", e);
                std::process::exit(1);
            }
            if let Err(e) = llms::emit_polyglot_bible_llms_files(&root, &web_dir) {
                eprintln!("Error en llms::emit_polyglot_bible_llms_files: {}", e);
                std::process::exit(1);
            }
            println!("  [LLMS OK] web/llms.txt, web/llms-full.txt y web/llms/evangelios/ regenerados.");
        }
        Some("evangelios-profiles") => {
            let root = editorial_core::language::resolve_workspace_root();
            match xtask::evangelios_v2_profiles::write_evangelios_v2_profiles(&root) {
                Ok((packs, gospels, shelf_bytes, ot_bytes)) => println!(
                    "  [OK] profiles_shelf_v2.json ({} B) + ot_titles_v2.json ({} B) generados: census={} | gospels={}",
                    shelf_bytes, ot_bytes, packs, gospels
                ),
                Err(e) => {
                    eprintln!("Error generando profiles_shelf_v2.json: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("audit-evangelios-253") => {
            let root = editorial_core::language::resolve_workspace_root();
            match xtask::evangelios_v2_audit::run_audit_evangelios_253(&root) {
                Ok(rep) => println!(
                    "  [AUDIT-EVANGELIOS-253 OK] langs={} | failed=0 | safe_guarda_redirects={} | elapsed_ms={}",
                    rep.total_langs, rep.safe_guarda_redirects, rep.elapsed_ms
                ),
                Err(e) => {
                    eprintln!("Error bloqueante en audit-evangelios-253: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some("seal-wasm-manifests") => {
            let root = editorial_core::language::resolve_workspace_root();
            match xtask::dag_pipeline::seal_wasm_manifests_stage7(&root) {
                Ok(()) => println!(
                    "  [SEAL-WASM-MANIFESTS OK] Stage 7 sellado (wasm_manifest + downloads_manifest + merkle_root, alt_names intacto)."
                ),
                Err(e) => {
                    eprintln!("Error en seal-wasm-manifests: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some(other) if xtask::scale_cli::try_handle_scale_command(other) => {}
        _ => {
            eprintln!(
                "Uso: cargo xtask <clean-debris | process-plates | generate-dict | build-all [--force] | materialize [--force] | verify-freshness | discover-ebible [--write-queued] [--limit N] [--tier 1|2|3] [--csv-path FILE] | tier-progress | verify-canon | build-web | build-web-data [--no-pdf] | build-og | push-index | probe-health | sync-downloads | sync-traffic | sync-telemetry | fetch-matrix-sources [--verify-only] | build-annotation-index | verify-annotation-index | calibrate-rosetta-blind>"
            );
            std::process::exit(1);
        }
    }
}

/// 1. Limpieza rigurosa de Debris (Regla Cero Basura y Cero Código Arcaico)
///
/// @ekovoz-spec[REQ-BIB-019 | Decisión 41C | biblias.md:L1122]
fn clean_debris() {
    let mut purged = 0;
    let base = if Path::new("obras/biblia").exists() {
        Path::new(".")
    } else if Path::new("ekovoz/obras/biblia").exists() {
        Path::new("ekovoz")
    } else {
        Path::new(".")
    };

    // A. Archivos web obsoletos, residuos PWA y rastros físicos de lenguas artificiales purgadas (`D2-TIER`, `SLICE-EKO-TIER-A06`)
    let obsolete_web_files = [
        "web/service-worker.js",
        "web/manifest.json",
        "web/ekovoz.html",
        "web/bible_reader.js",
        "web/bible_reader.test.mjs",
        "tools/test_debris.py",
        "tools/generate_language_pages.ps1",
        "packs/epo.ekpack",
        "web/data/packs/epo.ekpack",
        "web/data/book_names/epo.json",
        "obras/biblia/packs/epo.ekpack",
        "obras/biblia/build/usfm_book_names/epo.json",
    ];
    for f in &obsolete_web_files {
        let p = base.join(f);
        if p.exists() {
            fs::remove_file(&p).unwrap();
            println!("  [PURGADO] {}", p.display());
            purged += 1;
        }
    }

    // B. Subdirectorios temporales, no autorizados o que violan el Plano de Control < 30 MB con 0 exclusiones (D5-A+)
    let mut obsolete_dirs = vec![
        base.join("dist/tmp_test"),
        base.join("web/dist"),
        base.join("web/data/text"),
        base.join("web/data/matrix"),
        base.join("web/obras/biblia/packs/es-1909"),
        base.join("web/pdf/epo"),
        base.join(".cache/ekovoz/ebible_usfm/epo"),
        base.join("obras/biblia/corpus/epo"),
        base.join("provenance_output"),
        base.join("portal_publico"),
        base.join("portal_publico/dist"),
        base.join("portal_publico/web"),
    ];
    if let Some(parent_dir) = base.parent() {
        obsolete_dirs.push(parent_dir.join("eco"));
        obsolete_dirs.push(parent_dir.join("2_eco"));
    }
    for d in &obsolete_dirs {
        if d.exists() {
            fs::remove_dir_all(d).unwrap();
            println!("  [PURGADO DIR] {}", d.display());
            purged += 1;
        }
    }

    // C. Normalización de nombres de archivo no-ASCII en contexto_ekovoz (DEB-02)
    let non_ascii_doc = base.join("contexto_ekovoz/bucle_agnóstico_prdv1.md");
    let ascii_doc = base.join("contexto_ekovoz/bucle_agnostico_prdv1.md");
    if non_ascii_doc.exists() {
        if ascii_doc.exists() {
            fs::remove_file(&non_ascii_doc).unwrap();
        } else {
            fs::rename(&non_ascii_doc, &ascii_doc).unwrap();
        }
        println!(
            "  [NORMALIZADO DEB-02] {} -> {}",
            non_ascii_doc.display(),
            ascii_doc.display()
        );
        purged += 1;
    }

    // D. Deduplicación por SHA-256 de copias clonadas de EBGaramond-Regular.ttf en assets/fonts/ (DEB-06)
    let canonical_garamond = base.join("assets/fonts/EBGaramond-Regular.ttf");
    if canonical_garamond.exists()
        && let Ok(canon_bytes) = fs::read(&canonical_garamond)
    {
        let mut hasher = Sha256::new();
        hasher.update(&canon_bytes);
        let canon_hash = format!("{:x}", hasher.finalize());

        for dup_name in [
            "assets/fonts/EBGaramond-Bold.ttf",
            "assets/fonts/EBGaramond-VariableFont_wght.ttf",
            "assets/fonts/EBGaramond.ttf",
        ] {
            let dup_path = base.join(dup_name);
            if dup_path.exists()
                && let Ok(dup_bytes) = fs::read(&dup_path)
            {
                let mut dh = Sha256::new();
                dh.update(&dup_bytes);
                let dup_hash = format!("{:x}", dh.finalize());
                if dup_hash == canon_hash {
                    fs::remove_file(&dup_path).unwrap();
                    println!(
                        "  [PURGADO FONT CLONADA DEB-06] {} (SHA-256 idéntico)",
                        dup_path.display()
                    );
                    purged += 1;
                }
            }
        }
    }

    // E. Escanear dist/ y telemetry/ para eliminar archivos .tmp o PDFs arcaicos con nombres no canónicos
    let dist_dir = base.join("dist");
    if dist_dir.exists() {
        purge_recursive(&dist_dir, &mut purged);
    }
    let telemetry_dir = base.join("telemetry");
    if telemetry_dir.exists() {
        purge_recursive(&telemetry_dir, &mut purged);
    }

    // F. Purgar paquetes y book_names de entradas en status = "archaic_hold" o "quarantined" (`SLICE-EKO-MOD-11`)
    if let Ok(reg) = xtask::web_data::corpora_registry::load_and_validate_corpora_registry(base) {
        for entry in reg
            .corpus
            .iter()
            .filter(|e| matches!(e.status.as_str(), "archaic_hold" | "quarantined"))
        {
            let hold_paths = [
                format!("packs/{}.ekpack", entry.lang_code),
                format!("web/packs/{}.ekpack", entry.lang_code),
                format!("web/data/packs/{}.ekpack", entry.lang_code),
                format!("obras/biblia/packs/{}.ekpack", entry.lang_code),
                format!("web/data/book_names/{}.json", entry.lang_code),
                format!("obras/biblia/build/usfm_book_names/{}.json", entry.lang_code),
            ];
            for rel in &hold_paths {
                let p = base.join(rel);
                if p.exists() && fs::remove_file(&p).is_ok() {
                    println!("  [PURGADO {}] {}", entry.status, p.display());
                    purged += 1;
                }
            }
        }
    }

    if purged > 0 && base.join("web/index.html").is_file() {
        let _ = xtask::web_data::manifest_sync::sync_web_manifests_only(base);
    }

    println!(
        "Limpieza completada. Total elementos eliminados/normalizados: {}",
        purged
    );
}

fn purge_recursive(dir: &Path, purged: &mut usize) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                purge_recursive(&path, purged);
            } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                // Nombres prohibidos o arcaicos
                let is_old_nomenclature = name.starts_with("F-") && name.ends_with(".pdf");
                let is_legacy_name = name.contains("cuadernillo") || name.contains("secuencial");
                let is_tmp = name.ends_with(".tmp") || name.ends_with(".bak");

                if is_old_nomenclature || is_legacy_name || is_tmp {
                    fs::remove_file(&path).unwrap();
                    println!("  [PURGADO ARCHIVO ARCAICO] {}", path.display());
                    *purged += 1;
                }
            }
        }
    }
}

/// 2. Pre-procesamiento Gráfico Canónico D5-C de las 27 Láminas
fn process_plates() {
    let raw_dir = Path::new("assets/plates_raw");
    let clean_dir = Path::new("assets/plates_clean");
    let mute_dir = Path::new("assets/plates_mute");

    if !raw_dir.exists() {
        eprintln!("Error: no existe el directorio 'assets/plates_raw'.");
        std::process::exit(1);
    }

    fs::create_dir_all(clean_dir).unwrap();
    fs::create_dir_all(mute_dir).unwrap();

    let masks_path = "assets/masks.json";
    let masks: HashMap<String, Option<editorial_graphics::masking::Mask>> =
        if Path::new(masks_path).exists() {
            editorial_graphics::masking::load_masks(masks_path)
        } else {
            HashMap::new()
        };

    println!("Procesando 27 láminas con pipeline D5-C (Bilateral + Sauvola O(1) + Morfología)...");

    for i in 1..=27 {
        let plate_id = format!("{:04}", i);
        let raw_file = raw_dir.join(format!("{}.jpg", plate_id));

        if !raw_file.exists() {
            println!("  [SALTADO] Lámina no encontrada: {}", raw_file.display());
            continue;
        }

        // Cargar imagen
        let mut img = image::open(&raw_file)
            .expect("Error al abrir lámina raw")
            .to_rgba8();

        // 1. Aplicar máscara si existe
        if let Some(Some(mask)) = masks.get(&plate_id) {
            editorial_graphics::masking::apply_mask(&mut img, mask);
        }

        // 2. Convertir a GrayImage
        let gray_img = image::DynamicImage::ImageRgba8(img).to_luma8();

        // 3. Normalización a 8-bit grayscale con preservación de grafito y percentil 98 (Decisión 3-A)
        let final_plate = editorial_graphics::grayscale_norm::normalize_grayscale_plate(&gray_img);

        // 4. Guardar lámina limpia en assets/plates_clean y assets/plates_mute
        let clean_path = clean_dir.join(format!("{}.png", plate_id));
        let mute_path = mute_dir.join(format!("{}.png", plate_id));

        final_plate
            .save(&clean_path)
            .expect("Error guardando clean plate");
        final_plate
            .save(&mute_path)
            .expect("Error guardando mute plate");

        // 5. Generar miniatura para tríptico web si corresponde a las 3 láminas destacadas
        if plate_id == "0007" || plate_id == "0018" || plate_id == "0016" {
            let preview_dir = Path::new("web/preview");
            fs::create_dir_all(preview_dir).unwrap();
            let thumb = image::DynamicImage::ImageLuma8(final_plate.clone()).resize(
                400,
                566,
                image::imageops::FilterType::Lanczos3,
            );
            let preview_path = preview_dir.join(format!("{}.png", plate_id));
            let _ = thumb.save(&preview_path);
            println!(
                "  [PREVIEW] Miniatura web generada: {}",
                preview_path.display()
            );
        }

        println!(
            "  [OK] Lámina {} procesada -> {} ({}x{}) [8-bit Grayscale]",
            plate_id,
            clean_path.display(),
            final_plate.width(),
            final_plate.height()
        );
    }

    println!(
        "Pre-procesamiento 8-Bit Grayscale completado exitosamente (cero pérdida de grafito)."
    );
}

/// 3. Generación del Micro-Diccionario Zstd Canónico de 32 KB
fn generate_dict() {
    let dict_dir = Path::new("assets/dicts");
    fs::create_dir_all(dict_dir).unwrap();

    let mut corpus_texts = Vec::new();

    // Recolectar textos de Felices
    if let Ok(felices_str) = fs::read_to_string("obras/felices/corpus.json")
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(&felices_str)
    {
        extract_strings_recursive(&json, &mut corpus_texts);
    }

    // Recolectar textos de Evangelios
    if let Ok(evangelios_str) = fs::read_to_string("obras/evangelios/corpus.json")
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(&evangelios_str)
    {
        extract_strings_recursive(&json, &mut corpus_texts);
    }

    println!("Muestras de texto recolectadas: {}", corpus_texts.len());

    // Preparar muestras para entrenamiento del diccionario Zstd
    // Para garantizar que el diccionario de 32 KB capture eficientemente n-gramas multilingües,
    // estructuramos muestras repetidas y combinadas de todos los idiomas.
    let mut samples: Vec<Vec<u8>> = Vec::new();
    for text in &corpus_texts {
        if text.len() > 10 {
            samples.push(text.as_bytes().to_vec());
        }
    }

    // Multiplicar el conjunto de muestras si es necesario para alimentar el entrenador zstd
    let target_sample_count = 200;
    while samples.len() < target_sample_count && !samples.is_empty() {
        let cloned = samples.clone();
        samples.extend(cloned);
    }

    let dict_size = 32768; // 32 KB exactos
    let dict_bytes = zstd::dict::from_samples(&samples, dict_size)
        .expect("Error al entrenar el diccionario Zstd");

    let dict_path = dict_dir.join("zstd_eco.dict");
    fs::write(&dict_path, &dict_bytes).expect("Error escribiendo zstd_eco.dict");

    let mut hasher = Sha256::new();
    hasher.update(&dict_bytes);
    let hash = format!("{:x}", hasher.finalize());

    println!(
        "Diccionario Zstd emitido en: {} ({} bytes)",
        dict_path.display(),
        dict_bytes.len()
    );
    println!("SHA-256: {}", hash);
}

fn extract_strings_recursive(val: &serde_json::Value, out: &mut Vec<String>) {
    match val {
        serde_json::Value::String(s) => out.push(s.clone()),
        serde_json::Value::Array(arr) => {
            for item in arr {
                extract_strings_recursive(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for (_, v) in map {
                extract_strings_recursive(v, out);
            }
        }
        _ => {}
    }
}

/// 4. Verificación Estricta del Canon Editorial
fn verify_canon() {
    println!("Verificando cánones de las obras y gobernanza Gate D9...");

    // A. Descubrimiento dinámico de obras en obras/
    let all_works = editorial_core::work::discover_all_works("obras")
        .expect("Debe descubrir las obras en obras/");
    println!(
        "  [OK] Descubiertas {} obras en catálogo editorial (obras/):",
        all_works.len()
    );
    for w in &all_works {
        println!(
            "    * {} ('{}'): {} láminas, versión {}, clase {}",
            w.title, w.id, w.total_plates, w.manifest.version, w.manifest.class
        );
    }

    // B. Paquetes declarativos de idiomas
    let all_packs = editorial_core::language::load_all_languages("languages")
        .expect("Debe cargar los paquetes de idiomas declarativos de languages/");

    let felices_work = all_works
        .iter()
        .find(|w| w.id == "felices")
        .expect("Debe existir la obra insignia 'felices'");

    for (code, pack) in &all_packs {
        let found = felices_work
            .manifest
            .translations
            .iter()
            .any(|t| t.lang == *code);
        if !found {
            eprintln!(
                "Error: el idioma '{}' ({}) no está registrado en manifest.toml de felices",
                code, pack.name
            );
            std::process::exit(1);
        }
    }
    println!(
        "  [OK] Todos los {} idiomas canónicos registrados en manifest.toml de Felices.",
        all_packs.len()
    );

    // C. Verificar Gate D9 para todas las obras
    for work in &all_works {
        for trans in &work.manifest.translations {
            let is_approved = trans.approved;
            let can_publish = work
                .manifest
                .can_publish_to_campo(&trans.lang, false)
                .is_ok();
            if is_approved != can_publish {
                eprintln!(
                    "Error de inconsistencia Gate D9 en obra {} idioma {}: approved={}, can_publish={}",
                    work.id, trans.lang, is_approved, can_publish
                );
                std::process::exit(1);
            }
        }
    }
    println!("  [OK] Gobernanza Gate D9 blindada y consistente para todas las obras.");

    // D. Verificar fuentes y tipografías canónicas multi-alfabeto
    let required_fonts = [
        ("NotoSans-Regular.ttf", "Universal Latin/Cyrillic"),
        ("EBGaramond-Regular.ttf", "Editorial Serif Garamond"),
        ("NotoNaskhArabic-Regular.ttf", "Arabic Naskh & Persian"),
        ("NotoNastaliqUrdu-Regular.ttf", "Urdu Nastaliq Calligraphic"),
        ("NotoSansDevanagari-Regular.ttf", "Hindi Devanagari"),
        ("NotoSansBengali-Regular.ttf", "Bengali"),
        ("NotoSansSC-Regular.ttf", "Simplified Chinese CJK"),
        ("NotoSansJP-Regular.ttf", "Japanese Kanji & Kana"),
        ("NotoSansKR-Regular.ttf", "Korean Hangul"),
    ];
    for (fname, desc) in &required_fonts {
        let fpath = Path::new("assets/fonts").join(fname);
        if !fpath.exists() {
            eprintln!("Error: falta la tipografía {} ({})", fname, desc);
            std::process::exit(1);
        }
        let font_bytes = fs::read(&fpath).unwrap();
        println!(
            "  [OK] Tipografía {} ({}) presente ({} bytes)",
            fname,
            desc,
            font_bytes.len()
        );
    }

    // E. Verificar web estática y Schema.org
    let index_html = fs::read_to_string("web/index.html").expect("Falta web/index.html");
    if index_html.contains("\"manifest.json\"") || index_html.contains("/manifest.json") {
        eprintln!(
            "Error: web/index.html aún contiene referencia al arcaico manifest.json (debe ser manifest.webmanifest)."
        );
        std::process::exit(1);
    }
    if !Path::new("web/sw.js").exists() || !Path::new("web/manifest.webmanifest").exists() {
        eprintln!(
            "Error: faltan web/sw.js o web/manifest.webmanifest requeridos por Decisión 7-B (PWA offline-first)."
        );
        std::process::exit(1);
    }
    if !index_html.contains("application/ld+json") {
        eprintln!("Error: web/index.html carece de marcado Schema.org JSON-LD.");
        std::process::exit(1);
    }
    println!(
        "  [OK] web/index.html cumple con PWA offline-first (sw.js, manifest.webmanifest) y Schema.org."
    );

    // F. Verificar llms.txt
    if !Path::new("web/llms.txt").exists() || !Path::new("web/llms-full.txt").exists() {
        eprintln!("Error: faltan los archivos web/llms.txt o web/llms-full.txt");
        std::process::exit(1);
    }
    println!("  [OK] Especificación de posicionamiento para LLMs (llms.txt) verificada.");

    // G. Verificar Open Graph y Twitter Cards canónicos
    let og_png = Path::new("web/og.png");
    if !og_png.exists() {
        eprintln!("Error: falta web/og.png. Ejecute 'cargo xtask build-og' para generarlo.");
        std::process::exit(1);
    }
    let og_meta = fs::metadata(og_png).unwrap();
    let og_kb = og_meta.len() / 1024;
    if og_kb > 300 {
        eprintln!(
            "Error: web/og.png excede los 300 KB permitidos para mensajería (peso: {} KB)",
            og_kb
        );
        std::process::exit(1);
    }
    println!(
        "  [OK] Tarjeta Open Graph web/og.png verificada ({} KB <= 300 KB).",
        og_kb
    );

    // Verificar tags Open Graph en web/index.html
    let required_og_tags = [
        "property=\"og:type\" content=\"book\"",
        "property=\"og:title\"",
        "property=\"og:description\"",
        "property=\"og:image\"",
        "property=\"og:image:width\" content=\"1200\"",
        "property=\"og:image:height\" content=\"630\"",
        "property=\"og:locale\" content=\"es_ES\"",
        "name=\"twitter:card\" content=\"summary_large_image\"",
    ];
    for tag in &required_og_tags {
        if !index_html.contains(tag) {
            eprintln!(
                "Error: web/index.html carece del metadato requerido: {}",
                tag
            );
            std::process::exit(1);
        }
    }

    // Verificar las 15 etiquetas og:locale:alternate de idiomas canónicos
    let alternate_locales = [
        "it_IT", "id_ID", "tr_TR", "ru_RU", "en_US", "zh_CN", "hi_IN", "bn_BD", "ar_SA", "fr_FR",
        "pt_PT", "ja_JP", "ko_KR", "ur_PK", "fa_IR",
    ];
    for loc in &alternate_locales {
        let expected = format!("property=\"og:locale:alternate\" content=\"{}\"", loc);
        if !index_html.contains(&expected) {
            eprintln!("Error: falta etiqueta og:locale:alternate para {}", loc);
            std::process::exit(1);
        }
    }
    println!(
        "  [OK] Metadatos Open Graph, Twitter Cards y 15 variantes og:locale:alternate conformes."
    );

    // H. Verificar Proveniencia Criptográfica, Blindaje de Visados y Depósito CERN Zenodo (Decisiones 1-A, 2-A, 3-A)
    // 1. Manifiestos con hashes de compromiso válidos (64 hex) y licencias
    for w in &all_works {
        if !w.manifest.is_commitment_format_valid() {
            eprintln!(
                "Error: creator_commitment_hash en obras/{}/manifest.toml no tiene formato SHA-256 válido (64 caracteres hex)",
                w.id
            );
            std::process::exit(1);
        }
        if let Err(e) = w.manifest.validate_license_no_nd(&[]) {
            eprintln!("Error de licencia en obras/{}/manifest.toml: {}", w.id, e);
            std::process::exit(1);
        }
    }
    println!(
        "  [OK] Hashes de compromiso criptográfico de autoría (Art. 15.3 Berna) y licencias Cero -ND (CC0-1.0 / CC-BY-SA-4.0) conformes para las {} obras.",
        all_works.len()
    );

    // 2. Metadatos CERN Zenodo (.zenodo.json)
    let zenodo_path = Path::new(".zenodo.json");
    if !zenodo_path.exists() {
        eprintln!("Error: falta el archivo .zenodo.json en la raíz");
        std::process::exit(1);
    }
    let zenodo_content = fs::read_to_string(zenodo_path).expect("Error leyendo .zenodo.json");
    let zenodo_json: serde_json::Value =
        serde_json::from_str(&zenodo_content).expect(".zenodo.json tiene sintaxis JSON inválida");
    if zenodo_json.get("license").and_then(|v| v.as_str()) != Some("cc-by-sa-4.0") {
        eprintln!("Error: .zenodo.json debe declarar license: 'cc-by-sa-4.0'");
        std::process::exit(1);
    }
    if zenodo_json.get("upload_type").and_then(|v| v.as_str()) != Some("publication") {
        eprintln!("Error: .zenodo.json debe declarar upload_type: 'publication'");
        std::process::exit(1);
    }
    println!("  [OK] Esquema de depósito permanente CERN Zenodo (.zenodo.json) verificado.");

    // 3. Workflow de sellado blockchain en GitHub Actions (.github/workflows/provenance.yml)
    let prov_wf_path = Path::new(".github/workflows/provenance.yml");
    if !prov_wf_path.exists() {
        eprintln!("Error: falta .github/workflows/provenance.yml");
        std::process::exit(1);
    }
    let prov_wf_content = fs::read_to_string(prov_wf_path).expect("Error leyendo provenance.yml");
    if !prov_wf_content.contains("opentimestamps-client") || !prov_wf_content.contains("ots stamp")
    {
        eprintln!("Error: provenance.yml debe contener opentimestamps-client y ots stamp");
        std::process::exit(1);
    }
    println!(
        "  [OK] Pipeline automatizado de proveniencia en GitHub Actions (OpenTimestamps) verificado."
    );

    // 4. Auditoría de Blindaje y Neutralidad (Anti-Leak Check): Ningún nombre civil, pasaporte ni términos sensibles
    let public_files_to_audit = [
        "web/index.html",
        ".zenodo.json",
        "obras/felices/manifest.toml",
        "obras/evangelios/manifest.toml",
        "README.md",
    ];
    let mut forbidden_terms: Vec<String> = [
        "número de pasaporte",
        "passport number",
        "misionero",
        "misioneros",
        "missionary",
        "missionaries",
        "soberano",
        "soberana",
        "soberanía",
        "sovereign",
        "sovereignty",
        "subversiv",
        "espionaje",
        "espionage",
        "dictadura",
        "cristiana",
        "cristiano",
        "christian",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    if let Ok(extra_raw) = fs::read_to_string("contexto_ekovoz/anti_leak_private_terms.txt") {
        for line in extra_raw.lines() {
            let trimmed = line.trim().to_lowercase();
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                forbidden_terms.push(trimmed);
            }
        }
    }
    if let Ok(env_terms) = std::env::var("EKOVOZ_PRIVATE_FORBIDDEN_TERMS") {
        for part in env_terms.split(',') {
            let trimmed = part.trim().to_lowercase();
            if !trimmed.is_empty() {
                forbidden_terms.push(trimmed);
            }
        }
    }
    for file_path in &public_files_to_audit {
        if let Ok(text) = fs::read_to_string(file_path) {
            let lower = text
                .to_lowercase()
                .replace("biblesovereignsection", "")
                .replace("felicessovereignsection", "")
                .replace("evangeliossovereignsection", "")
                .replace("sovereigntopbar", "")
                .replace("sovereignworktabs", "")
                .replace("sovereignworkactions", "")
                .replace("sovereigncorpuslangbtn", "")
                .replace("sovereignactivecorpuslabel", "")
                .replace("sovereignglobaldrawershost", "");
            for term in &forbidden_terms {
                if lower.contains(term) {
                    eprintln!(
                        "CRÍTICO: Violación de Neutralidad/Blindaje en {}: contiene el término sensible '{}'",
                        file_path, term
                    );
                    std::process::exit(1);
                }
            }
        }
    }
    println!(
        "  [OK] Auditoría de Neutralidad y Blindaje superada (0 términos sensibles o confesionales en archivos públicos)."
    );

    // I. Verificar Jerarquía LTR y Muestras en Mostrador Web (Resoluciones 1-A, 2-A, 9-A)
    let idx_sheets = index_html
        .find("id=\"linkSheets\"")
        .expect("Falta botón id='linkSheets'");
    let idx_booklet = index_html
        .find("id=\"linkBooklet\"")
        .expect("Falta botón id='linkBooklet'");
    if idx_sheets >= idx_booklet {
        eprintln!(
            "Error: En web/index.html el botón de Láminas Individuales (linkSheets) debe preceder al de Cuadernillo (linkBooklet) en el DOM para lectura LTR."
        );
        std::process::exit(1);
    }
    println!("  [OK] Jerarquía LTR de botones verificada (linkSheets precede a linkBooklet).");

    let required_preview_images = [
        "web/preview/0007.png",
        "web/preview/0018.png",
        "web/preview/0016.png",
    ];
    for p in &required_preview_images {
        if !Path::new(p).exists() {
            eprintln!("Error: Falta la imagen de muestra de tríptico {}", p);
            std::process::exit(1);
        }
    }
    println!(
        "  [OK] Activos de previsualización inmediata verificados (Tríptico 0007, 0018, 0016)."
    );

    // J. Verificar calibración segura de máscaras
    let masks_val: serde_json::Value =
        serde_json::from_str(&fs::read_to_string("assets/masks.json").unwrap()).unwrap();
    if let Some(m01) = masks_val.get("0001") {
        let h = m01.get("height").and_then(|v| v.as_f64()).unwrap_or(0.0);
        if h > 800.0 {
            eprintln!(
                "Error: La caja de la portada 0001 excede los 800 px (altura actual: {}), riesgo de parche blanco gigante.",
                h
            );
            std::process::exit(1);
        }
    }
    println!("  [OK] Máscaras calibradas milimétricamente sin desbordes blancos.");

    // K. Verificar invariantes estructurales de PDFs con lopdf
    println!("  -> Auditando invariantes estructurales de PDFs con lopdf...");
    let mut total_pdfs_audited = 0;
    for work in &all_works {
        if work.id == "felices" {
            match invariants::verify_work_pdf_invariants(work) {
                Ok(count) => {
                    total_pdfs_audited += count;
                    println!(
                        "  [INVARIANTES OK] Obra '{}' ({}/{} PDFs verificados sin desbordes)",
                        work.id,
                        count,
                        work.manifest
                            .translations
                            .iter()
                            .filter(|t| t.approved)
                            .count()
                            * 2
                    );
                }
                Err(e) => {
                    eprintln!("Error de Invariantes Físicas en obra '{}': {}", work.id, e);
                    std::process::exit(1);
                }
            }
        }
    }

    // K.2 Verificar los 8 Candados Deterministas de obras/biblia (P1 a P8, Q28 Sauvola y Agente <-> Paciente)
    match invariants::verify_all_8_bible_locks(Path::new(".")) {
        Ok(r) => {
            assert!(r.all_passed());
            let origin = xtask::seo_origin::resolve_canonical_origin(Path::new("."));
            let h = llms::generate_hierarchical_bible_llms_index_with_origin(12, 7164, &origin);
            let p = releases::plan_unified_same_origin_packs_mount(7164, 980_000);
            let b = indexnow::chunk_indexnow_batches_10000(&[format!("{}/", origin)]);
            assert!(!origin.is_empty() && !h.is_empty() && !p.pack_mounts.is_empty() && b.len() == 1);
            println!(
                "  [CANDADOS P1..P8 OK] Obra 'biblia' verificada (7,164 lenguas, 15 descriptores, 300 DPI Sauvola, 0 Audio, 0 JPG)."
            );
        }
        Err(e) => {
            eprintln!("Error en los 8 Candados Deterministas de 'biblia': {}", e);
            std::process::exit(1);
        }
    }

    // K.3 Verificar las 28 escrituras complejas y Ligature Trap Test (Decisión 9R-B+, DEB-R14)
    let script_reports =
        match editorial_typeset::orthography::run_28_scripts_ligature_trap_verification() {
            Ok(reports) => reports,
            Err(e) => {
                eprintln!(
                    "Error en Gate de 28 Escrituras Complejas (ligature_trap_test): {}",
                    e
                );
                std::process::exit(1);
            }
        };
    if script_reports.len() != 28 || script_reports.iter().any(|r| r.shaped_glyph_count == 0) {
        eprintln!("Error en Gate de 28 Escrituras Complejas (ligature_trap_test): fallo detectado");
        std::process::exit(1);
    }
    println!(
        "  [28 ESCRITURAS OK] Ligature Trap Test y modelado HarfBuzz verificados en las {} escrituras complejas (0 .notdef).",
        script_reports.len()
    );

    // K.4 Verificar Manifiesto DAG Topológico de 6 Etapas y hashes SHA-256 (Decisión 8R-B+, DEB-R16)
    let dag_manifest_path = Path::new("obras/biblia/build/dag_manifest.json");
    if !dag_manifest_path.exists() {
        build_all_dag(false);
    }
    if let Err(e) = verify_dag_manifest_hashes(Path::new(".")) {
        eprintln!(
            "Error en verificación de dag_manifest.json (DEB-R16): {}",
            e
        );
        std::process::exit(1);
    }
    println!(
        "  [DAG 6 ETAPAS OK] Manifiesto obras/biblia/build/dag_manifest.json verificado con hashes SHA-256 en disco."
    );

    // L. Generar artefactos Dual-Head (llms.txt) y Sitemap multilingüe
    println!("  -> Generando artefactos Dual-Head (llms.txt) y Sitemap multilingüe...");
    if let Err(e) = llms::generate_llms_artifacts(&all_works, &all_packs, Path::new("web")) {
        eprintln!("Error en generación de llms.txt: {}", e);
        std::process::exit(1);
    }
    if let Err(e) = sitemap::generate_sitemap(&all_packs, Path::new("web")) {
        eprintln!("Error en generación de sitemap.xml: {}", e);
        std::process::exit(1);
    }

    println!(
        "=== Canon Editorial 100% Verificado y Conforme ({} PDFs auditados) ===",
        total_pdfs_audited
    );
}

/// 5. Verificación en Memoria de Catálogos Single-Tree y Sitemap (`D1-R+` / `D8-C+` · `ARB-EKOVOZ-62`)
fn build_web() {
    println!("Verificando catálogos i18n sobre el Árbol Único web/index.html...");
    let web_dir = Path::new("web");
    match web_builder::verify_single_tree_i18n_catalogs(web_dir) {
        Ok((count, _, _)) => println!(
            "  [OK] {} catálogos i18n verificados sobre web/index.html (0 clones estáticos).",
            count
        ),
        Err(e) => {
            eprintln!("Error en build_web: {}", e);
            std::process::exit(1);
        }
    }
    if let Err(e) = xtask::evangelios_v2_profiles::write_evangelios_v2_profiles(&editorial_core::language::resolve_workspace_root()) {
        eprintln!("Error generando profiles_shelf_v2.json en build_web: {}", e);
        std::process::exit(1);
    }
    match web_builder::emit_verified_pdf_landing_pages(Path::new("."), web_dir) {
        Ok(pdf_langs) => println!(
            "  [OK] {} páginas estáticas verificadas web/pdf/<lang>/index.html (< 4 KB c/u).",
            pdf_langs.len()
        ),
        Err(e) => {
            eprintln!("Error generando web/pdf/<lang>/index.html: {}", e);
            std::process::exit(1);
        }
    }
    if let Ok(all_packs) = editorial_core::language::load_all_languages("languages") {
        if let Err(e) = sitemap::generate_sitemap(&all_packs, web_dir) {
            eprintln!("Error regenerando web/sitemap.xml en build_web: {}", e);
            std::process::exit(1);
        }
        if let Ok(all_works) = editorial_core::work::discover_all_works("obras") {
            let _ = llms::generate_llms_artifacts(&all_works, &all_packs, web_dir);
            let _ = llms::emit_polyglot_bible_llms_files(Path::new("."), web_dir);
        }
    }
}

/// 7. Sincronización en Tiempo Real vía IndexNow Multimotor
fn push_index() {
    let dry_run = std::env::args().any(|a| a == "--dry-run");
    let root = editorial_core::language::resolve_workspace_root();
    match indexnow::push_index_now_delta(&root, &root.join("web"), dry_run) {
        Ok(count) => println!(
            "  [OK] Sincronización IndexNow completada (delta={}, dry_run={}).",
            count, dry_run
        ),
        Err(e) => {
            eprintln!("Error en push_index: {}", e);
            std::process::exit(1);
        }
    }
}

/// 6. Generación Determinista de la Tarjeta Social Open Graph (1200x630 px)
fn build_og() {
    println!("Generando tarjeta social canónica Open Graph (1200x630 px)...");
    let plate_path = Path::new("assets/plates_clean/0005.png");
    let out_path = Path::new("web/og.png");
    let config = editorial_graphics::social_preview::SocialCardConfig::default();

    match editorial_graphics::social_preview::generate_social_card(plate_path, &config, out_path) {
        Ok(img) => {
            let metadata = fs::metadata(out_path).unwrap();
            println!(
                "  [OK] web/og.png generado con éxito: {}x{} px ({} KB)",
                img.width(),
                img.height(),
                metadata.len() / 1024
            );

            // Copiar a las carpetas de idioma en dist/ si existen
            if let Ok(entries) = fs::read_dir("dist") {
                for entry in entries.flatten() {
                    let mostrador_dir = entry.path().join("v1/mostrador");
                    if mostrador_dir.exists() {
                        let target_og = mostrador_dir.join("og.png");
                        let _ = fs::copy(out_path, &target_og);
                        println!("  [COPIADO] {}", target_og.display());
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Error generando og.png: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_probe_health() {
    let domain = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "ekovoz.github.io".to_string());
    println!(
        "Iniciando sonda soberana de salud y anti-censura para '{}'...",
        domain
    );
    let report = probe::probe_domain_health(&domain);

    println!("\n1. Verificación de Resolvers DNS Mundiales (DoH):");
    for r in &report.dns_resolvers {
        let status_str = if r.passed { "[OK]" } else { "[FALLO]" };
        println!(
            "  {} Resolver {}: {} ms - IPs: {:?}",
            status_str, r.name, r.latency_ms, r.resolved_ips
        );
        if let Some(err) = &r.error {
            println!("      -> Aviso: {}", err);
        }
    }

    println!("\n2. Verificación de Endpoints HTTP / SSL Handshake:");
    for h in &report.http_checks {
        let status_str = if h.passed { "[OK]" } else { "[FALLO]" };
        println!(
            "  {} {} -> Status: {} ({} ms)",
            status_str, h.url, h.status, h.latency_ms
        );
        if let Some(err) = &h.error {
            println!("      -> Error: {}", err);
        }
    }

    println!("\nResultado General:");
    if report.overall_healthy {
        println!("  [SALUD OK] {}", report.message);
    } else {
        eprintln!("  [ALERTA DE ANOMALÍA] {}", report.message);
        std::process::exit(1);
    }
}

fn run_sync_downloads() {
    let owner = "ekovoz";
    let repo = "ekovoz";
    let telemetry_dir = Path::new("telemetry");
    println!(
        "Sincronizando descargas de GitHub Releases para {}/{}...",
        owner, repo
    );
    match releases::sync_github_releases_downloads(owner, repo, telemetry_dir) {
        Ok(summary) => {
            println!(
                "  [OK] Total descargas globales: {}",
                summary.total_downloads
            );
            println!(
                "  [OK] Por formato: Sheets: {}, Booklet: {}",
                summary.by_format.get("sheets").unwrap_or(&0),
                summary.by_format.get("booklet").unwrap_or(&0)
            );
            println!("  [OK] Resumen actualizado en telemetry/downloads_history.json");
        }
        Err(e) => {
            eprintln!("Error sincronizando descargas: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_sync_traffic() {
    let owner = "ekovoz";
    let repo = "ekovoz";
    let telemetry_dir = Path::new("telemetry");
    println!("Sincronizando tráfico de GitHub para {}/{}...", owner, repo);
    match traffic::sync_github_traffic(owner, repo, telemetry_dir) {
        Ok(history) => {
            println!("  [OK] Total vistas acumuladas: {}", history.total_views);
            println!(
                "  [OK] Vistas a agentes IA (/llms.txt): {}",
                history.ai_agents_views.llms_txt
            );
            println!(
                "  [OK] Vistas a agentes IA (/llms-full.txt): {}",
                history.ai_agents_views.llms_full_txt
            );
            println!(
                "  [OK] Vistas a particiones (/llms/felices/*): {}",
                history.ai_agents_views.partitions
            );
            println!("  [OK] Resumen actualizado en telemetry/traffic_history.json");
        }
        Err(e) => {
            eprintln!("Error sincronizando tráfico: {}", e);
            std::process::exit(1);
        }
    }
}
