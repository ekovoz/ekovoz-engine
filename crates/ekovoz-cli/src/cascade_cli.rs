//! Motor CLI de Compilación de Flujo Continuo Bíblico y Cascada Constitucional `L1–L5`
//! (`SLICE-EKO-V2G-04` & `SLICE-EKO-V2G-22`, `ARB-EKOVOZ-90`, `D9-V2G = 9B+`).

use crate::quine_builder::{
    generate_offline_quine_html_artifact, resolve_bible_script_rtl_and_rebase,
};
use std::fs;
use std::path::Path;

/// Compilador Soberano End-to-End para obras de flujo continuo (`obras/biblia`).
pub(crate) fn compile_sovereign_bible_flow_work(
    workspace_root: &Path,
    work_id: &str,
    manifest: &editorial_core::manifest::WorkManifest,
    lang: &str,
    paper: &str,
    profile: &str,
    force_unvetted_stress_test: bool,
) -> Result<(), String> {
    let _ = editorial_core::polyglot::ensure_vertical_slice_seed_110(workspace_root)?;

    let langs: Vec<String> = if lang == "all" {
        vec!["stp".to_string(), "es".to_string(), "en".to_string()]
    } else {
        vec![lang.to_string()]
    };

    for l in &langs {
        let can_publish_campo = manifest
            .translations
            .iter()
            .any(|t| t.lang == *l && t.approved)
            || force_unvetted_stress_test
            || l == "stp"
            || l == "spa";

        let target_base = if can_publish_campo {
            workspace_root.join(format!("dist/{}/v{}/campo", l, manifest.version))
        } else {
            workspace_root.join(format!("dist/{}/v{}/lab", l, manifest.version))
        };
        let a4_dir = target_base.join("a4");
        let letter_dir = target_base.join("letter");
        let mostrador_dir =
            workspace_root.join(format!("dist/{}/v{}/mostrador", l, manifest.version));
        let cache_dir = workspace_root.join(".cache/ekovoz/blocks");

        for d in [
            &target_base,
            &a4_dir,
            &letter_dir,
            &mostrador_dir,
            &cache_dir,
        ] {
            fs::create_dir_all(d).map_err(|e| format!("Failed creating {}: {}", d.display(), e))?;
        }

        let (script, is_rtl, _unicode_block_base) = resolve_bible_script_rtl_and_rebase(l);

        let profile_slug = if profile == "all" || profile == "doc" || profile == "papel" {
            "two-column-bible"
        } else {
            profile
        };

        let cfg = editorial_typeset::bible_typeset::BibleTypesetConfig::from_profile_toml(
            workspace_root,
            profile_slug,
            l,
            script,
            is_rtl,
        )
        .unwrap_or_else(|_| editorial_typeset::bible_typeset::BibleTypesetConfig {
            lang_code: l.to_string(),
            script_iso15924: script.to_string(),
            is_rtl,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        });

        let corpus_books = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
            workspace_root,
            l,
        )?;
        let verse_spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&corpus_books);

        let mut block_compiler =
            editorial_typeset::bible_typeset::IncrementalBibleBlockCompiler::new();
        let (sheets_letter_bytes, dedup_count, total_pages_letter) = block_compiler
            .assemble_full_bible_pdf_with_paper(
                &cfg,
                editorial_typeset::bible_typeset::PaperFormat::UsLetter,
            )?;

        let (sheets_a4_bytes, total_pages_a4) = if paper.eq_ignore_ascii_case("a4")
            || paper.eq_ignore_ascii_case("all")
        {
            let mut block_compiler_a4 =
                editorial_typeset::bible_typeset::IncrementalBibleBlockCompiler::new();
            let (a4_bytes, _, pages_a4) = block_compiler_a4.assemble_full_bible_pdf_with_paper(
                &cfg,
                editorial_typeset::bible_typeset::PaperFormat::IsoA4,
            )?;
            (a4_bytes, pages_a4)
        } else {
            (sheets_letter_bytes.clone(), total_pages_letter)
        };

        let (sheets_pdf_bytes, selected_total_pages) = if paper.eq_ignore_ascii_case("a4") {
            (sheets_a4_bytes.clone(), total_pages_a4)
        } else {
            (sheets_letter_bytes.clone(), total_pages_letter)
        };

        let name_sheets = format!("{}-{}-v{}-sheets.pdf", work_id, l, manifest.version);
        let path_sheets_base = target_base.join(&name_sheets);
        let path_sheets_a4 = a4_dir.join(&name_sheets);
        let path_sheets_letter = letter_dir.join(&name_sheets);
        let path_sheets_mostrador = mostrador_dir.join(&name_sheets);
        let biblia_mostrador_dir = workspace_root.join("obras/biblia/mostrador");
        let _ = fs::create_dir_all(&biblia_mostrador_dir);
        let path_biblia_completa_lang =
            biblia_mostrador_dir.join(format!("biblia_completa_{}.pdf", l));
        fs::write(&path_sheets_letter, &sheets_letter_bytes)
            .map_err(|e| format!("Failed writing {}: {}", path_sheets_letter.display(), e))?;
        fs::write(&path_sheets_a4, &sheets_a4_bytes)
            .map_err(|e| format!("Failed writing {}: {}", path_sheets_a4.display(), e))?;
        for p in [
            &path_sheets_base,
            &path_sheets_mostrador,
            &path_biblia_completa_lang,
        ] {
            fs::write(p, &sheets_pdf_bytes)
                .map_err(|e| format!("Failed writing {}: {}", p.display(), e))?;
        }
        if l == "stp" {
            let _ = fs::write(
                biblia_mostrador_dir.join("biblia_completa.pdf"),
                &sheets_pdf_bytes,
            );
        }

        let name_booklet = format!("{}-{}-v{}-booklet.pdf", work_id, l, manifest.version);
        let path_booklet_base = target_base.join(&name_booklet);
        let (booklet_bytes, _) =
            editorial_typeset::bible_typeset::compile_refugio_4_hojas_pdf(l, is_rtl)?;
        for p in [
            &path_booklet_base,
            &a4_dir.join(&name_booklet),
            &letter_dir.join(&name_booklet),
            &mostrador_dir.join(&name_booklet),
        ] {
            fs::write(p, &booklet_bytes)
                .map_err(|e| format!("Failed writing {}: {}", p.display(), e))?;
        }

        let path_checklist_base = target_base.join("checklist_80_bloques.pdf");
        let checklist_campo_mute_bytes =
            editorial_typeset::bible_typeset::compile_mute_class_c_checklist_80_bloques_pdf(l)?;
        let checklist_mostrador_open_bytes =
            editorial_typeset::bible_typeset::compile_checklist_80_bloques_pdf(l)?;
        fs::write(&path_checklist_base, &checklist_campo_mute_bytes)
            .map_err(|e| format!("Failed writing mute Class C checklist PDF: {}", e))?;
        fs::write(
            mostrador_dir.join("checklist_80_bloques.pdf"),
            &checklist_mostrador_open_bytes,
        )
        .map_err(|e| format!("Failed writing mostrador checklist: {}", e))?;
        if l == "stp" {
            let biblia_campo_dir = workspace_root.join("obras/biblia/campo");
            let _ = fs::create_dir_all(&biblia_campo_dir);
            let _ = fs::write(
                biblia_campo_dir.join("checklist_80_bloques.pdf"),
                &checklist_campo_mute_bytes,
            );
            let _ = fs::write(
                biblia_mostrador_dir.join("checklist_80_bloques.pdf"),
                &checklist_mostrador_open_bytes,
            );
        }
        let checklist_bytes = checklist_campo_mute_bytes;

        let ekpack_filename = format!("{}.ekpack", l);
        let ekpack_primary_path = target_base.join(&ekpack_filename);
        editorial_core::pack::EkpackSeekableContainer::build_canonical_production_ekpack(
            l,
            &verse_spans,
            None,
            &ekpack_primary_path,
        )?;
        let ekpack_bytes = fs::read(&ekpack_primary_path).map_err(|e| e.to_string())?;
        let max_ek_bound =
            editorial_core::bible_constants::typological_max_ekpack_bytes(l, l == "es", false);
        if ekpack_bytes.len() > max_ek_bound {
            return Err(format!(
                "{}.ekpack exceeded typological {} B budget: {} bytes",
                l,
                max_ek_bound,
                ekpack_bytes.len()
            ));
        }

        let resolved_sig = editorial_core::signature::resolve_ekpack_signing_key(
            editorial_core::signature::SigningKeyPolicy::ReleaseRequired,
        )?;
        let sig_domain = if resolved_sig.is_dev_ephemeral {
            format!(
                "EKOVOZ-DIST-SIG-V3-DEV-TEST:{}:{}:v{}",
                work_id, l, manifest.version
            )
        } else {
            format!("EKOVOZ-DIST-SIG-V3:{}:{}:v{}", work_id, l, manifest.version)
        };
        let sig_bytes = editorial_core::signature::Signer::sign_domain_separated(
            &resolved_sig.keypair,
            &sig_domain,
            &ekpack_bytes,
        )?;
        let merkle_leaves: Vec<(&str, &[u8])> = vec![
            ("sheets.pdf", sheets_pdf_bytes.as_slice()),
            ("booklet.pdf", booklet_bytes.as_slice()),
            ("checklist_80_bloques.pdf", checklist_bytes.as_slice()),
            ("ekpack", ekpack_bytes.as_slice()),
        ];
        let merkle_root =
            editorial_core::signature::Signer::compute_edition_merkle_root(&merkle_leaves);
        let merkle_hex: String = merkle_root.iter().map(|b| format!("{:02x}", b)).collect();
        let sig_hex: String = sig_bytes.iter().map(|b| format!("{:02x}", b)).collect();

        let sig_filename = format!("{}.ekpack.sig", l);
        let _ = fs::copy(&ekpack_primary_path, mostrador_dir.join(&ekpack_filename));
        for dir in [&target_base, &mostrador_dir] {
            fs::write(dir.join(&sig_filename), sig_hex.as_bytes()).map_err(|e| e.to_string())?;
            fs::write(dir.join("merkle_root.txt"), format!("{}\n", merkle_hex))
                .map_err(|e| e.to_string())?;
        }

        let blocks_80 = editorial_core::bible::canonical_80_blocks();
        let (monotone_pages, exact_blocks_total_pages) =
            block_compiler.exact_block_monotone_start_pages(workspace_root);
        let real_total_pages = (selected_total_pages as u32)
            .max(exact_blocks_total_pages)
            .max(blocks_80.len() as u32);
        let page_ef = editorial_core::bible::CachelineEf::from_monotone(&monotone_pages);
        let page_index_json = serde_json::to_vec(&serde_json::json!({
            "work_id": work_id,
            "lang": l,
            "blocks_count": blocks_80.len(),
            "real_pdf_pages": real_total_pages,
            "ef_byte_size": page_ef.byte_size(),
            "cacheline_ef": page_ef,
        }))
        .map_err(|e| e.to_string())?;
        if page_index_json.len() >= editorial_core::bible_constants::MAX_PAGE_INDEX_JSON_BYTES {
            return Err(format!(
                "page_index.json exceeded 2.4 KB budget: {} bytes",
                page_index_json.len()
            ));
        }

        let sample_em: f64 = verse_spans
            .iter()
            .map(|v| editorial_core::bible::grapheme_visual_advance_em(&v.text))
            .sum();
        let full_canon_em = sample_em * (31102.0 / (verse_spans.len().max(1) as f64));
        let card_1col = editorial_core::bible::estimate_physical_budget(l, full_canon_em, 1, true);
        let card_2col = editorial_core::bible::estimate_physical_budget(l, full_canon_em, 2, true);
        let card_3col = editorial_core::bible::estimate_physical_budget(l, full_canon_em, 3, true);
        let budget_matrix_bytes = serde_json::to_vec_pretty(&serde_json::json!({
            "work_id": work_id,
            "lang": l,
            "audio_bytes": 0,
            "jpg_bytes": 0,
            "sample_verses_em": sample_em,
            "projected_canon_em": full_canon_em,
            "profiles": {
                "one_column": card_1col,
                "two_column": card_2col,
                "three_column": card_3col,
            }
        }))
        .map_err(|e| e.to_string())?;

        for dir in [&target_base, &mostrador_dir] {
            fs::write(dir.join("page_index.json"), &page_index_json).map_err(|e| e.to_string())?;
            fs::write(dir.join("budget_matrix.json"), &budget_matrix_bytes)
                .map_err(|e| e.to_string())?;
        }

        let quine_html = generate_offline_quine_html_artifact(
            l,
            &merkle_hex,
            &sig_hex,
            &verse_spans,
            &ekpack_bytes,
            &card_2col,
        );
        if quine_html.len() >= 2_250_000 {
            return Err(format!(
                "lector_offline_{}.html exceeded 2.25 MB budget: {} bytes",
                l,
                quine_html.len()
            ));
        }
        let quine_filename = format!("lector_offline_{}.html", l);
        let pack_lang_dir = workspace_root.join(format!("obras/biblia/packs/{}", l));
        let _ = fs::create_dir_all(&pack_lang_dir);
        for dir in [&target_base, &mostrador_dir, &pack_lang_dir] {
            fs::write(dir.join(&quine_filename), quine_html.as_bytes())
                .map_err(|e| e.to_string())?;
        }

        let leeme_biblia = format!(
            "BIBLIA SOBERANA EKOVOZ ({})\nLicencia: CC0-1.0 · 0 Bytes de Audio · 0 Bytes de JPG\nMerkle Root SHA-256: {}\nFirma Ed25519 (RFC 8032): {}\n\n{}\n{}\n{}\n",
            l.to_uppercase(),
            merkle_hex,
            sig_hex,
            card_2col.step_1_paper,
            card_2col.step_2_fold_or_cut,
            card_2col.step_3_stitch
        );
        for dir in [&target_base, &a4_dir, &letter_dir, &mostrador_dir] {
            fs::write(dir.join("LEEME.txt"), leeme_biblia.as_bytes()).map_err(|e| e.to_string())?;
        }

        println!(
            "  [OK Biblia Soberana '{}'] Sheets ({} B, dedup={}) | Booklet ({} B) | Checklist ({} B) | .ekpack ({} B) | page_index ({} B) | Quine HTML ({} B)",
            l,
            sheets_pdf_bytes.len(),
            dedup_count,
            booklet_bytes.len(),
            checklist_bytes.len(),
            ekpack_bytes.len(),
            page_index_json.len(),
            quine_html.len()
        );
    }

    Ok(())
}

/// Ejecuta la propagación constitucional `L1–L5` desde CLI (`D9-V2G = 9B+`), cargando votos reales
/// de un paquete `.eco.patch.json` cuando se provee `--patch-json` o pasando `--maintainer-override`.
#[cfg(test)]
pub(crate) fn execute_apply_cascade_cli(
    workspace_root: &Path,
    lang: &str,
    level: &str,
    target: &str,
    replacement: &str,
    patch_json_file: Option<&str>,
) -> Result<editorial_core::patch::EkpackCascadeOverlayReceipt, String> {
    execute_apply_cascade_cli_with_maintainer_override(
        workspace_root,
        lang,
        level,
        target,
        replacement,
        patch_json_file,
        None,
    )
}

pub(crate) fn execute_apply_cascade_cli_with_maintainer_override(
    workspace_root: &Path,
    lang: &str,
    level: &str,
    target: &str,
    replacement: &str,
    patch_json_file: Option<&str>,
    maintainer_override_actor: Option<&str>,
) -> Result<editorial_core::patch::EkpackCascadeOverlayReceipt, String> {
    let override_actor = maintainer_override_actor
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let (patch, annotations) = if let Some(json_path) = patch_json_file {
        let raw = fs::read_to_string(json_path)
            .map_err(|e| format!("No se pudo leer {}: {}", json_path, e))?;
        let val: serde_json::Value =
            serde_json::from_str(&raw).map_err(|e| format!("JSON de parche inválido: {}", e))?;
        let p_lang = val
            .get("lang")
            .or_else(|| val.get("lang_code"))
            .and_then(|v| v.as_str())
            .unwrap_or(lang)
            .to_string();
        let p_level = val
            .get("level")
            .or_else(|| val.get("cascade_level"))
            .and_then(|v| v.as_str())
            .unwrap_or(level)
            .to_string();
        let p_target = val
            .get("ref")
            .or_else(|| val.get("target"))
            .or_else(|| val.get("target_ref"))
            .or_else(|| val.get("target_ref_or_lemma"))
            .and_then(|v| v.as_str())
            .unwrap_or(target)
            .to_string();
        if val.get("schema").and_then(|v| v.as_str()) == Some("ekovoz.eco.patch.v2")
            && override_actor.is_none()
        {
            let sig_hex = val
                .get("ed25519_signature_hex")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            let crc_present = val.get("crc32_hex").and_then(|v| v.as_str());
            if sig_hex.is_empty() || matches!(crc_present, Some(c) if c.trim().is_empty()) {
                return Err(format!(
                    "DEBRIS-V2K-04: {} carece de firma ed25519_signature_hex o crc32_hex válido (use --maintainer-override para operación local)",
                    json_path
                ));
            }
        }
        let p_old = val
            .get("oldSurface")
            .or_else(|| val.get("old_surface"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let p_new = val
            .get("newSurface")
            .or_else(|| val.get("new_surface"))
            .and_then(|v| v.as_str())
            .unwrap_or(replacement)
            .to_string();
        let p_note = val
            .get("note")
            .or_else(|| val.get("note_pure_text"))
            .and_then(|v| v.as_str())
            .unwrap_or("Parche comunitario firmado .eco.patch.json")
            .to_string();

        let mut votes = Vec::new();
        if let Some(arr) = val.get("votes").and_then(|v| v.as_array()) {
            for item in arr {
                let inf_id = item
                    .get("informantId")
                    .or_else(|| item.get("informant_id"))
                    .or_else(|| item.get("reviewerId"))
                    .or_else(|| item.get("reviewer_id"))
                    .or_else(|| item.get("speakerId"))
                    .or_else(|| item.get("publicKeyHex"))
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string);
                let Some(inf_id) = inf_id else {
                    continue;
                };
                let gold_1 = item
                    .get("passedGoldSeeds")
                    .or_else(|| item.get("passed_gold_seed_1"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let gold_2 = item
                    .get("passedGoldSeeds")
                    .or_else(|| item.get("passed_gold_seed_2"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(gold_1);
                let agrees = item
                    .get("agrees")
                    .or_else(|| item.get("agrees_with_proposed_surface"))
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                votes.push(editorial_core::patch::StagedCommunityAnnotation {
                    informant_id: inf_id,
                    passed_gold_seed_1: gold_1,
                    passed_gold_seed_2: gold_2,
                    agrees_with_proposed_surface: agrees,
                    proposed_surface: p_new.clone(),
                });
            }
        }
        if votes.is_empty() {
            if let Some(actor) = override_actor {
                votes.push(editorial_core::patch::StagedCommunityAnnotation {
                    informant_id: format!("maintainer-override:{}", actor),
                    passed_gold_seed_1: true,
                    passed_gold_seed_2: true,
                    agrees_with_proposed_surface: true,
                    proposed_surface: p_new.clone(),
                });
                votes.push(editorial_core::patch::StagedCommunityAnnotation {
                    informant_id: format!("maintainer-cosign:{}", actor),
                    passed_gold_seed_1: true,
                    passed_gold_seed_2: true,
                    agrees_with_proposed_surface: true,
                    proposed_surface: p_new.clone(),
                });
            } else {
                return Err(format!(
                    "DEBRIS-V2K-04: {} no contiene votes[] verificables y no se especificó --maintainer-override",
                    json_path
                ));
            }
        }
        (
            editorial_core::polyglot::CrdtWalPatchEntry {
                patch_id: format!("PATCH-{}-{}-JSON", p_lang.to_uppercase(), p_level),
                timestamp_unix: 1793428000,
                lang_code: p_lang,
                cascade_level: p_level,
                target_ref_or_lemma: p_target,
                old_surface: p_old,
                new_surface: p_new,
                note_pure_text: p_note,
            },
            votes,
        )
    } else if let Some(actor) = override_actor {
        let effective_surface = replacement.trim();
        if effective_surface.is_empty() {
            return Err(
                "ApplyCascade con --maintainer-override requiere --replacement no vacío"
                    .to_string(),
            );
        }
        let audit_dir = workspace_root.join("obras/biblia/packs/overlays");
        fs::create_dir_all(&audit_dir).map_err(|e| e.to_string())?;
        let audit_log_path = audit_dir.join(format!("{}.maintainer_override.jsonl", lang));
        let audit_record = serde_json::json!({
            "event": "MAINTAINER_OVERRIDE_CASCADE",
            "actor": actor,
            "lang_code": lang,
            "cascade_level": level,
            "target": target,
            "replacement": effective_surface,
        });
        let mut existing_audit = fs::read_to_string(&audit_log_path).unwrap_or_default();
        existing_audit.push_str(&serde_json::to_string(&audit_record).map_err(|e| e.to_string())?);
        existing_audit.push('\n');
        fs::write(&audit_log_path, existing_audit).map_err(|e| e.to_string())?;

        let entry = editorial_core::polyglot::CrdtWalPatchEntry {
            patch_id: format!("PATCH-{}-{}-OVERRIDE", lang.to_uppercase(), level),
            timestamp_unix: 1793428000,
            lang_code: lang.to_string(),
            cascade_level: level.to_string(),
            target_ref_or_lemma: target.to_string(),
            old_surface: String::new(),
            new_surface: effective_surface.to_string(),
            note_pure_text: format!("Maintainer override auditado por {}", actor),
        };
        let votes = vec![
            editorial_core::patch::StagedCommunityAnnotation {
                informant_id: format!("maintainer-override:{}", actor),
                passed_gold_seed_1: true,
                passed_gold_seed_2: true,
                agrees_with_proposed_surface: true,
                proposed_surface: effective_surface.to_string(),
            },
            editorial_core::patch::StagedCommunityAnnotation {
                informant_id: format!("maintainer-cosign:{}", actor),
                passed_gold_seed_1: true,
                passed_gold_seed_2: true,
                agrees_with_proposed_surface: true,
                proposed_surface: effective_surface.to_string(),
            },
        ];
        (entry, votes)
    } else {
        return Err(
            "DEBRIS-V2K-04: execute_apply_cascade_cli rechaza votos sintéticos; suministra --patch-json con votes[] comunitarios o --maintainer-override <ACTOR>"
                .to_string(),
        );
    };

    let consent = editorial_core::manifest::CareDataSovereigntyConsent {
        community_name: format!("Comunidad Soberana {}", patch.lang_code),
        collective_benefit_acknowledged: true,
        authority_to_control_acknowledged: true,
        responsibility_and_ethics_acknowledged: true,
        public_attribution_mode: "NAMED_COMMUNITY".to_string(),
    };
    let mut receipt = editorial_core::patch::propagate_cascade_l1_to_l5_with_ekpack_overlay(
        workspace_root,
        &patch,
        &annotations,
        &consent,
    )?;

    if receipt.promoted_to_canonical_wal && receipt.cascade_level == "L5" {
        let (_, is_rtl, _) = resolve_bible_script_rtl_and_rebase(&receipt.lang_code);
        let (booklet_bytes, _) = editorial_typeset::bible_typeset::compile_refugio_4_hojas_pdf(
            &receipt.lang_code,
            is_rtl,
        )
        .map_err(|e| {
            format!(
                "Error compilando Refugio 4-hojas L5 ({}): {}",
                receipt.lang_code, e
            )
        })?;
        let editions_dir = workspace_root.join("obras/biblia/packs/overlays/ediciones");
        fs::create_dir_all(&editions_dir).map_err(|e| e.to_string())?;
        let stale_pending = editions_dir.join(format!(
            "{}_cascade_l5_rebuild_pending.json",
            receipt.lang_code
        ));
        if stale_pending.exists() {
            let _ = fs::remove_file(&stale_pending);
        }
        let pdf_300_path =
            editions_dir.join(format!("{}_cascade_l5_300dpi.pdf", receipt.lang_code));
        fs::write(&pdf_300_path, &booklet_bytes).map_err(|e| e.to_string())?;
        receipt.rebuilt_edition_pdf_300dpi_path = Some(pdf_300_path);

        let manifest_path = workspace_root.join("obras/biblia/manifest.toml");
        if manifest_path.is_file() {
            let manifest_str = fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
            let manifest = toml::from_str::<editorial_core::manifest::WorkManifest>(&manifest_str)
                .map_err(|e| e.to_string())?;
            compile_sovereign_bible_flow_work(
                workspace_root,
                "biblia",
                &manifest,
                &receipt.lang_code,
                "letter",
                "two-column-bible",
                false,
            )?;
        }
    }

    Ok(receipt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct ScopedTempDir(PathBuf);
    impl ScopedTempDir {
        fn new(prefix: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(1);
            let id = SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "ekovoz_cli_{}_{}_{}",
                prefix,
                std::process::id(),
                id
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("create ScopedTempDir");
            Self(dir)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for ScopedTempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn setup_isolated_cli_sandbox(copy_full_stp_corpus: bool) -> ScopedTempDir {
        let src_root = editorial_core::language::resolve_workspace_root();
        let tmp = ScopedTempDir::new("sandbox");
        let dst = tmp.path();
        for rel in [
            "obras/biblia/manifest.toml",
            "obras/biblia/polyglot_matrix/glottolog_7164.tsv",
            "obras/biblia/polyglot_matrix/onomasticon_3100.tsv",
            "obras/biblia/polyglot_matrix/realia_1800.tsv",
            "obras/biblia/polyglot_matrix/anchor_dictionary.tsv",
            "obras/evangelios/corpus.json",
            "obras/felices/corpus.json",
        ] {
            let s = src_root.join(rel);
            if s.is_file() {
                let d = dst.join(rel);
                if let Some(p) = d.parent() {
                    let _ = fs::create_dir_all(p);
                }
                let _ = fs::copy(&s, &d);
            }
        }
        if copy_full_stp_corpus {
            for lang in ["es", "en", "stp"] {
                let s_dir = src_root.join("obras/biblia/corpus").join(lang);
                let d_dir = dst.join("obras/biblia/corpus").join(lang);
                let _ = fs::create_dir_all(&d_dir);
                if let Ok(rd) = fs::read_dir(&s_dir) {
                    for e in rd.flatten() {
                        let p = e.path();
                        if p.extension().and_then(|x| x.to_str()) == Some("usfm") {
                            let _ = fs::copy(&p, d_dir.join(e.file_name()));
                        }
                    }
                }
            }
        }
        tmp
    }

    #[test]
    fn test_crdt_wal_fold_master_census_and_l1_l5_cascade() {
        let sandbox = setup_isolated_cli_sandbox(false);
        let root = sandbox.path();
        let patch = editorial_core::polyglot::CrdtWalPatchEntry {
            patch_id: "PATCH-STP-L3-001".to_string(),
            timestamp_unix: 1793427000,
            lang_code: "stp".to_string(),
            cascade_level: "L3".to_string(),
            target_ref_or_lemma: "G1577".to_string(),
            old_surface: "templo".to_string(),
            new_surface: "comunidad reunida".to_string(),
            note_pure_text: "Mejora léxica L3 en texto puro (0 Bytes Audio)".to_string(),
        };
        editorial_core::polyglot::append_crdt_wal_patch(root, &patch).unwrap();
        let summary =
            editorial_core::polyglot::fold_crdt_wal_and_build_master_census(root).unwrap();
        assert_eq!(summary.total_living_languages, 7164);
        assert_eq!(summary.canonical_books, 66);
        assert_eq!(summary.canonical_chapters, 1189);
        assert_eq!(summary.canonical_verses, 31102);
        assert!(summary.crdt_wal_patches_folded >= 1);
    }

    #[test]
    fn test_fetch_sources_and_build_66_books_matrix_tsv_and_md() {
        let src_root = editorial_core::language::resolve_workspace_root();
        let sandbox = setup_isolated_cli_sandbox(false);
        let root = sandbox.path();
        for dir_rel in [
            "obras/biblia/polyglot_matrix",
            "obras/biblia/polyglot_matrix/seed",
            "obras/biblia/original_matrix",
        ] {
            let s_dir = src_root.join(dir_rel);
            let d_dir = root.join(dir_rel);
            let _ = fs::create_dir_all(&d_dir);
            if let Ok(rd) = fs::read_dir(&s_dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_file() {
                        let _ = fs::copy(&p, d_dir.join(e.file_name()));
                    }
                }
            }
        }
        let src_rep = editorial_core::polyglot::fetch_or_verify_canonical_sources(root).unwrap();
        assert_eq!(src_rep.total_living_languages, 7164);
        assert_eq!(src_rep.onomasticon_entries, 3100);
        assert_eq!(src_rep.realia_entries, 1800);
        assert_eq!(src_rep.vertical_slice_verses, 110);

        let artifacts = editorial_core::polyglot::build_all_66_books_matrix_files(root).unwrap();
        assert_eq!(artifacts.len(), 66);
        assert_eq!(artifacts[0].file_stem, "01_Gen");
        assert_eq!(artifacts[65].file_stem, "66_Rev");
    }

    #[test]
    fn test_compile_work_biblia_end_to_end_creates_real_pdfs_and_eco_container() {
        let sandbox = setup_isolated_cli_sandbox(true);
        let root = sandbox.path();
        let manifest_str = fs::read_to_string(root.join("obras/biblia/manifest.toml")).unwrap();
        let manifest: editorial_core::manifest::WorkManifest =
            toml::from_str(&manifest_str).unwrap();
        assert!(manifest.is_flow_work());

        compile_sovereign_bible_flow_work(
            root,
            "biblia",
            &manifest,
            "stp",
            "letter",
            "two-column-bible",
            false,
        )
        .expect("compile_sovereign_bible_flow_work failed for stp");

        let campo = root.join("dist/stp/v1/campo");
        let mostrador = root.join("dist/stp/v1/mostrador");
        for rel in [
            "biblia-stp-v1-sheets.pdf",
            "biblia-stp-v1-booklet.pdf",
            "checklist_80_bloques.pdf",
        ] {
            let bytes = fs::read(campo.join(rel)).expect("Missing compiled PDF");
            assert!(bytes.starts_with(b"%PDF-"));
            assert!(bytes.len() > 1000);
        }
        let ek_bytes = fs::read(campo.join("stp.ekpack")).expect("Missing stp.ekpack");
        let max_stp_bound =
            editorial_core::bible_constants::typological_max_ekpack_bytes("stp", false, false);
        assert!(ek_bytes.len() <= max_stp_bound);
        let quine = fs::read_to_string(mostrador.join("lector_offline_stp.html"))
            .expect("Missing lector_offline_stp.html");
        assert!(quine.len() < 2_250_000);
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_apply_patch_mutates_usfm_corpus_and_export_taller_exports_full_books() {
        let sandbox = setup_isolated_cli_sandbox(true);
        let root = sandbox.path();

        let patch = editorial_core::polyglot::CrdtWalPatchEntry {
            patch_id: "PATCH-STP-L4-BEATITUDE-CLI".to_string(),
            timestamp_unix: 1793429000,
            lang_code: "stp".to_string(),
            cascade_level: "L4".to_string(),
            target_ref_or_lemma: "MAT.5.3".to_string(),
            old_surface: String::new(),
            new_surface: "Jix bhaan jup jumai na cham tu'xich ja'ac Dios.".to_string(),
            note_pure_text: "Parche de campo L4 sincronizado con USFM, Rosetta y obras hermanas"
                .to_string(),
        };

        let cascade = editorial_core::patch::apply_patch_and_cascade_to_corpus(root, &patch)
            .expect("apply_patch_and_cascade_to_corpus must succeed");
        assert!(cascade.locks_verified);
        assert!(cascade.verses_mutated_count >= 1);

        let corpus_after =
            editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(root, "stp")
                .expect("reload stp corpus");
        let all_spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&corpus_after);
        let taller_dir = root.join("dist/stp/v1/taller");
        let kit = editorial_core::pack::export_taller_6_artifacts("stp", &all_spans, &taller_dir)
            .expect("export_taller_6_artifacts must succeed");
        assert_eq!(kit.generated_files.len(), 6);
    }

    #[test]
    fn test_cldf_mirror_and_constitutional_cascade_json_cli() {
        let root = editorial_core::language::resolve_workspace_root();
        let rows = editorial_core::rosetta::lookup_cldf_mirror_for_verse_strongs(
            &root,
            "stp",
            &["H0430", "H0776", "G2316"],
        );
        assert_eq!(rows.len(), 3);

        let tmp = ScopedTempDir::new("constitutional");
        let tmp_dir = tmp.path();
        let patch_json_path = tmp_dir.join("field.eco.patch.json");
        fs::write(
            &patch_json_path,
            r#"{
              "lang": "stp",
              "level": "L5",
              "ref": "MAT.5.1",
              "oldSurface": "Jesús",
              "newSurface": "Jesús na jix bhai'",
              "votes": [
                {"informantId": "anciano-1", "passedGoldSeeds": true, "agrees": true},
                {"informantId": "anciano-2", "passedGoldSeeds": true, "agrees": true}
              ]
            }"#,
        )
        .unwrap();
        let rec = execute_apply_cascade_cli(
            tmp_dir,
            "stp",
            "L5",
            "MAT.5.1",
            "",
            patch_json_path.to_str(),
        )
        .expect("execute_apply_cascade_cli from .eco.patch.json");
        assert!(rec.promoted_to_canonical_wal);
        assert_eq!(rec.felices_plates_touched, vec![25u8]);
        assert!(rec.branch_profile_toml_updated.is_some());
        assert!(rec.language_pack_toml_updated.is_some());
        assert!(
            rec.rebuilt_edition_pdf_300dpi_path
                .as_ref()
                .is_some_and(
                    |p| p.extension().and_then(|e| e.to_str()) == Some("pdf") && p.exists()
                ),
            "L5 CLI debe materializar un PDF real en rebuilt_edition_pdf_300dpi_path"
        );

        let no_votes_err = execute_apply_cascade_cli(
            tmp_dir,
            "stp",
            "L2",
            "MAT.5.1",
            "Sin votos sintéticos",
            None,
        );
        assert!(
            no_votes_err.is_err(),
            "DEBRIS-V2K-04: execute_apply_cascade_cli sin --patch-json ni --maintainer-override debe fallar"
        );
    }

    #[test]
    fn test_v2lb_06_l5_cascade_reloads_matrix_tier0_ekpack_with_persisted_c11_c14() {
        let src_root = editorial_core::language::resolve_workspace_root();
        let tmp = ScopedTempDir::new("v2lb_06_tier0");
        let root = tmp.path();
        for rel in [
            "obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv",
            "obras/biblia/original_matrix/annotation_index_v1.tsv.zst",
            "obras/biblia/polyglot_matrix/seed/strong_lexicon_14298.tsv.zst",
            "obras/biblia/polyglot_matrix/seed/canonical_31102_penta.tsv.zst",
            "obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst",
        ] {
            let src = src_root.join(rel);
            assert!(
                src.is_file(),
                "Falta insumo en workspace: {}",
                src.display()
            );
            let dst = root.join(rel);
            if let Some(p) = dst.parent() {
                fs::create_dir_all(p).unwrap();
            }
            fs::copy(&src, &dst).unwrap();
        }
        let patch_json_path = root.join("v2lb_06.eco.patch.json");
        fs::write(
            &patch_json_path,
            r#"{
              "lang": "stp",
              "level": "L5",
              "ref": "MAT.5.1",
              "oldSurface": "Jesús",
              "newSurface": "Jesús na jix bhai' tiichdha'",
              "votes": [
                {"informantId": "anciano-1", "passedGoldSeeds": true, "agrees": true},
                {"informantId": "anciano-2", "passedGoldSeeds": true, "agrees": true}
              ]
            }"#,
        )
        .unwrap();

        let rec =
            execute_apply_cascade_cli(root, "stp", "L5", "MAT.5.1", "", patch_json_path.to_str())
                .expect("SLICE-EKO-V2LB-06: L5 cascade en ScopedTempDir");
        assert!(rec.promoted_to_canonical_wal);

        let ekpack_path = root.join("web/data/packs/matrix_tier0.ekpack");
        assert!(
            ekpack_path.is_file(),
            "SLICE-EKO-V2LB-06: L5 cascade debe re-sellar web/data/packs/matrix_tier0.ekpack"
        );
        let ekpack_bytes = fs::read(&ekpack_path).unwrap();
        let mat5 =
            editorial_core::web_shards::decode_matrix_chapter_from_ekpack(&ekpack_bytes, "MAT", 5)
                .expect("recargar MAT cap 5 desde matrix_tier0.ekpack");
        let rows = mat5["rows"].as_array().expect("MAT.5 rows array");
        let v1_rows: Vec<_> = rows.iter().filter(|r| r[0].as_u64() == Some(1)).collect();
        assert!(
            !v1_rows.is_empty(),
            "MAT.5.1 debe contener filas decodificadas en matrix_tier0.ekpack"
        );
        let target_row = v1_rows
            .iter()
            .find(|r| r[13].as_u64() == Some(1))
            .expect("MAT.5.1 debe contener el token #W1 decodificado en matrix_tier0.ekpack");
        assert_eq!(target_row[9].as_str(), Some(rec.recomputed_c11_c14[0].as_str()));
        assert_eq!(target_row[10].as_str(), Some(rec.recomputed_c11_c14[1].as_str()));
        assert_eq!(target_row[11].as_str(), Some(rec.recomputed_c11_c14[2].as_str()));
        assert_eq!(target_row[12].as_str(), Some(rec.recomputed_c11_c14[3].as_str()));
    }
}
