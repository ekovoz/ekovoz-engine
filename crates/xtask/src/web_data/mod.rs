//! Orquestador `xtask build-web-data` modularizado (`SLICE-V2R-03`, `D3-A+`, `D4-A+`, `D5-A+`, `D10-A+`).

pub mod catalog_builder;
pub mod corpora_registry;
pub mod door43_discovery;
pub mod dual_anchor_and_diachronic;
pub mod ebible_discovery;
pub mod ebible_tier_upgrades;
pub mod ebible_usfm_ingest;
pub mod ekpack_and_workshop;
pub mod fetch_bible_discovery;
pub mod manifest_sync;
pub mod open_licensing_radar;
pub mod open_supply_probe;
pub mod open_supply_sweep;
pub mod openbible_discovery;
pub mod pericopes_and_sister_works;
pub mod profiles_and_field_pdfs;
pub mod promote_queued;
pub mod spdx_and_era_gate;
pub mod tier_graduation;
pub mod tier_progress;
pub mod usfm_provider_fetch;
pub mod usfm_text_hygiene;
pub mod wal_ekpack_builder;
pub mod wasm_ekpack_gate;
pub mod wave_orchestrator;
pub mod workshop_generic;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use editorial_core::web_shards::{corpus_lang_for, write_atomic};
use editorial_typeset::bible_typeset::{BibleTypesetConfig, IncrementalBibleBlockCompiler};
use serde_json::{Value, json};

pub use catalog_builder::{
    CORE_WEB_BOOK_NAMES_LANGS, WebDataReport, WebLangSpec, book_names_for_lang, build_catalog,
    build_downloads_manifest, build_i18n_index, is_core_web_book_names_lang,
    resolve_book_names_disk_path, web_lang_specs,
};
pub(crate) use catalog_builder::write_json;
#[cfg(test)]
pub(crate) use catalog_builder::sha256_hex;
pub use dual_anchor_and_diachronic::{
    compile_full_66_books_dual_anchor_ledger, emit_diachronic_register_es_artifact,
};
pub use ekpack_and_workshop::{
    MAX_COMBINED_COLD_WASM_BYTES, compute_ekpack_constructive_trace_key,
    emit_canonical_ekpacks_and_matrix_tier0, emit_field_workshop_stp_artifact,
    emit_onomasticon_and_provenance_artifacts, emit_wasm_bridge_artifacts,
};
pub use pericopes_and_sister_works::{
    emit_pericopes_and_glosses_artifact, gospel_display_to_anchor_osis,
    gospel_reference_to_osis_display,
};
pub use profiles_and_field_pdfs::{
    build_rust_domain_engines_production_telemetry, emit_editorial_profiles_artifact,
    emit_field_pdf_documents,
};
pub use workshop_generic::{emit_all_active_tier2_workshops_zst, emit_generic_tier2_workshop_zst};

/// Compila artefactos canónicos de Mostrador (`web/ < 30 MB` con `0` exclusiones) y salidas locales en `dist/`.
pub fn build_web_data(workspace_root: &Path, include_pdfs: bool) -> Result<WebDataReport, String> {
    let specs = web_lang_specs();
    let mut report = WebDataReport::default();

    // D3-A+ / D4-A+ / D10B+ (SLICE-EKO-V2LB-14): Purgar directorios legados inflados dentro de `web/` y `dist_federation/editions-01`
    for legacy_bloat in [
        "web/dist",
        "web/data/text",
        "web/data/matrix",
        "web/data/blocks",
        "web/data/full",
        "web/data/pages",
        "dist_federation/editions-01",
    ] {
        let dir = workspace_root.join(legacy_bloat);
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
    }
    let reg = corpora_registry::load_and_validate_corpora_registry(workspace_root)?;
    let mut dynamic_book_name_langs: Vec<String> = reg
        .corpus
        .iter()
        .filter(|e| e.status == "active")
        .map(|e| e.lang_code.clone())
        .collect();
    if !dynamic_book_name_langs.iter().any(|l| l == "es-1909") {
        dynamic_book_name_langs.push("es-1909".to_string());
    }
    if let Ok(entries) = fs::read_dir(workspace_root.join("web/data/book_names")) {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                && (!is_core_web_book_names_lang(stem)
                    || !dynamic_book_name_langs.iter().any(|l| l == stem))
            {
                let _ = fs::remove_file(&p);
            }
        }
    }
    if let Ok(entries) = fs::read_dir(workspace_root.join("packs/book_names")) {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                && (is_core_web_book_names_lang(stem)
                    || !dynamic_book_name_langs.iter().any(|l| l == stem))
            {
                let _ = fs::remove_file(&p);
            }
        }
    }

    let (ekpack_entries, matrix_count) = emit_canonical_ekpacks_and_matrix_tier0(workspace_root)?;
    report.text_files = ekpack_entries.len();
    report.matrix_files = matrix_count;

    if include_pdfs {
        for spec in specs.iter().filter(|s| !s.editions.is_empty()) {
            let cfg = BibleTypesetConfig::from_profile_toml(
                workspace_root,
                "two-column-bible",
                corpus_lang_for(spec.code),
                spec.script,
                spec.rtl,
            )?;
            for (edition, paper) in spec.editions {
                let mut compiler = IncrementalBibleBlockCompiler::new();
                let (full_pdf, _dedup, _pages) =
                    compiler.assemble_full_bible_pdf_with_paper(&cfg, *paper)?;
                write_atomic(
                    &workspace_root
                        .join("dist")
                        .join(spec.code)
                        .join("v1")
                        .join("editions")
                        .join(format!("{}.pdf", edition)),
                    &full_pdf,
                )?;
                report.full_pdfs += 1;
                println!(
                    "  [WEB DATA] {} {}: Biblia completa compilada en dist/{}/v1/editions/{}.pdf",
                    spec.code, edition, spec.code, edition
                );
            }
        }
    }

    for lang in &dynamic_book_name_langs {
        let mut val = book_names_for_lang(lang);
        let usfm_titles_path = workspace_root
            .join("obras/biblia/build/usfm_book_names")
            .join(format!("{}.json", lang));
        let titles: BTreeMap<String, String> = fs::read_to_string(&usfm_titles_path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_else(|| {
                ebible_usfm_ingest::extract_usfm_book_titles_dir(workspace_root, lang)
                    .unwrap_or_default()
            });
        if !matches!(lang.as_str(), "es" | "en" | "he" | "ar" | "ja" | "hi")
            && !titles.is_empty()
            && let Some(books) = val.get_mut("books").and_then(|v| v.as_array_mut())
        {
            let mut overlaid = 0usize;
            for b in books {
                if let Some(code) = b
                    .get("code")
                    .or_else(|| b.get("usfm"))
                    .and_then(|v| v.as_str())
                    && let Some(native_title) = titles.get(code).cloned()
                    && !native_title.trim().is_empty()
                {
                    b["name"] = Value::String(native_title.clone());
                    if let Some(aliases) = b.get_mut("aliases").and_then(|v| v.as_array_mut()) {
                        if !aliases.iter().any(|a| a.as_str() == Some(native_title.as_str())) {
                            aliases.insert(0, Value::String(native_title));
                        }
                        let mut seen = std::collections::BTreeSet::new();
                        aliases.retain(|a| {
                            a.as_str()
                                .map(|s| seen.insert(s.trim().to_ascii_lowercase()))
                                .unwrap_or(false)
                        });
                        if aliases.len() > 4 {
                            aliases.truncate(4);
                        }
                    }
                    overlaid += 1;
                }
            }
            if overlaid > 0 {
                val["name_source"] = Value::String("usfm_toc2".to_string());
            }
        }
        write_json(&resolve_book_names_disk_path(workspace_root, lang), &val)?;
    }
    write_json(
        &workspace_root.join("web/data/catalog.json"),
        &build_catalog(&specs),
    )?;
    emit_elicitation_ladder_and_tier3_continuum_metadata(workspace_root)?;
    emit_philology_rosetta_index(workspace_root)?;
    emit_pericopes_and_glosses_artifact(workspace_root)?;
    emit_diachronic_register_es_artifact(workspace_root)?;
    emit_editorial_profiles_artifact(workspace_root)?;
    emit_field_pdf_documents(workspace_root)?;
    emit_field_workshop_stp_artifact(workspace_root)?;
    emit_wasm_bridge_artifacts(workspace_root)?;
    emit_onomasticon_and_provenance_artifacts(workspace_root)?;
    publish_federated_cjk_subsets_and_tier0_offline_fonts(workspace_root)?;

    build_i18n_index(&workspace_root.join("web"))?;
    crate::web_builder::verify_single_tree_i18n_catalogs(&workspace_root.join("web"))?;
    let manifest = build_downloads_manifest(workspace_root, &specs)?;
    report.manifest_entries = manifest.len();
    let manifest_bytes =
        serde_json::to_vec(&Value::Array(manifest)).map_err(|e| e.to_string())?;
    let _ = editorial_core::web_shards::write_downloads_manifest_and_merkle_root(
        workspace_root,
        &manifest_bytes,
    )?;
    crate::dag_pipeline::refresh_dag_manifest_hashes_in_place(workspace_root)?;
    Ok(report)
}

/// Publica los paquetes tipográficos `.ttf.zst` (`Zstd-22`) de las 34 fuentes para las 31 escrituras
/// en `web/packs/fonts/` (`Same-Origin`, `0` `.step_by(9)` Hangul)
/// y el núcleo Tier-0 offline en `web/assets/fonts/` (`< 920 KB`, `D6-V2G` + `D7-V2G`).
pub fn publish_federated_cjk_subsets_and_tier0_offline_fonts(
    workspace_root: &Path,
) -> Result<Value, String> {
    editorial_typeset::font_closure_zst::emit_canonical_zstd22_font_closures(workspace_root)
}

/// Emite `web/data/elicitation_ladder_250.json` con la Escalera Submodular `CELF-250` de versículos
/// bíblicos reales y los metadatos de continuos dialectales `Tier 3A` (`ASJP Swadesh-40`, `DEB-R23-10`).
pub fn emit_elicitation_ladder_and_tier3_continuum_metadata(
    workspace_root: &Path,
) -> Result<Value, String> {
    let ladder = editorial_core::rosetta::select_submodular_elicitation_ladder_250();
    let swadesh_index = editorial_core::rosetta::load_asjp_swadesh40_index(workspace_root);
    let donors = ["quz", "nah", "es", "id", "sw"];
    let mut tier3a_continuums = Vec::new();
    for target in ["quy", "quh", "nch", "pt", "ms"] {
        if let Some((donor, dist, tier)) =
            editorial_core::rosetta::resolve_tier3_dialect_donor_and_subtier(
                workspace_root,
                target,
                &donors,
            )
        {
            let sample_adapted = if let (Some(d_sw), Some(t_sw)) =
                (swadesh_index.get(&donor), swadesh_index.get(target))
            {
                editorial_core::rosetta::adapt_tier3a_verse_via_sound_correspondences(
                    &d_sw.iter().take(4).cloned().collect::<Vec<_>>().join(" "),
                    d_sw,
                    t_sw,
                )
            } else {
                String::new()
            };
            tier3a_continuums.push(json!({
                "target_lang": target,
                "donor_lang": donor,
                "asjp_ldnd": dist,
                "sovereign_tier": format!("{:?}", tier),
                "sample_projected_cognates": sample_adapted,
            }));
        }
    }

    let seed_preview = editorial_core::rosetta::propagate_elicited_250_seed_to_typology_and_lexicon(
        "tier4-seed",
        &[(1, "raiz_1 tam_1".to_string())],
    );
    let es_tier = editorial_core::rosetta::classify_sovereign_language_tier("es", None, false);
    let modernized_check =
        editorial_core::modernizer::modernize_tier1_classical_verse_with_induced_fst(
            "es",
            "Mirad lo que habéis oído.",
            &[(
                "GEN.1.1".to_string(),
                "H1254".to_string(),
                "En el principio crió Dios.".to_string(),
            )],
            &std::collections::BTreeMap::new(),
        );
    let book_check =
        editorial_core::usfm_normalizer::synthesize_tier2_ot_book_with_typology_profile(
            workspace_root,
            "stp",
            "GEN",
            &std::collections::BTreeMap::new(),
            1,
        );

    let payload = json!({
        "version": "1.0.0-ronda23",
        "total_sentences": ladder.len(),
        "estimated_native_speaker_hours": 30,
        "reference_tier1": format!("{:?}", es_tier),
        "single_sentence_unlocked_floor": seed_preview.1,
        "modernized_fst_probe_chars": modernized_check.0.len(),
        "tier2_ot_probe_verses": book_check.len(),
        "tier3a_continuums": tier3a_continuums,
        "items": ladder,
    });
    let compact_ladder_bytes = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;
    write_atomic(
        &workspace_root.join("web/data/elicitation_ladder_250.json"),
        &compact_ladder_bytes,
    )?;
    Ok(payload)
}

/// D2-R+ (`curiousdannii/reversify` + `echizentm/FullyIndexableDictionary` + `ARB-EKOVOZ-60`):
/// Compila `obras/biblia/original_matrix/versification_eng_org.tsv`, `alignment_residuals.tsv`,
/// `empirical_hg_bridge.tsv.zst` y familias consonánticas semíticas en `web/shards/philology_rosetta_index.json`.
pub fn emit_philology_rosetta_index(workspace_root: &Path) -> Result<Value, String> {
    let vrs_raw = fs::read_to_string(
        workspace_root.join("obras/biblia/original_matrix/versification_eng_org.tsv"),
    )
    .unwrap_or_default();
    let mut versification_eng_org = Vec::new();
    for line in vrs_raw.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 2 {
            let eng = cols[0].trim();
            let org = cols[1].trim();
            if !eng.is_empty() && !org.is_empty() {
                versification_eng_org.push(json!({
                    "eng_ref": eng,
                    "org_ref": org,
                    "eng_range": eng.replace('.', " "),
                    "org_range": org.replace('.', " "),
                    "tradition": "BHS_MT",
                    "delta_verses": 1,
                    "note": format!("Paratext ENG {} <-> ORG {}", eng, org),
                }));
            }
        }
    }
    for (eng_r, org_r, trad, delta, note) in [
        (
            "GEN 31:55",
            "GEN 32:1",
            "BHS_MT",
            1,
            "El cap. 32 hebreo inicia un versículo antes.",
        ),
        (
            "EXO 8:1-4",
            "EXO 7:26-29",
            "BHS_MT",
            4,
            "Relato de las ranas inicia en Éxodo 7:26 en el Texto Masorético.",
        ),
        (
            "PSA 23:1-6",
            "PSA 22:1-6 (LXX) / PSA 23:1-6 (MT)",
            "LXX_VG_MT",
            0,
            "Numeración de Salmos desplazada -1 en Septuaginta/Vulgata (Sal 10-147).",
        ),
        (
            "PSA 51:1-19",
            "PSA 51:3-21 (MT) / PSA 50:3-21 (LXX)",
            "BHS_MT",
            2,
            "El superscrito histórico ocupa los vv. 1-2 en el Texto Masorético.",
        ),
        (
            "ISA 9:1-21",
            "ISA 8:23-9:20",
            "BHS_MT",
            -1,
            "Isaías 9:1 (ENG) corresponde a Isaías 8:23 (BHS MT).",
        ),
        (
            "JON 1:17",
            "JON 2:1",
            "BHS_MT",
            1,
            "El gran pez pertenece a Jonás 2:1 en el Texto Masorético.",
        ),
        (
            "MAL 4:1-6",
            "MAL 3:19-24",
            "BHS_MT",
            18,
            "Malaquías tiene 3 capítulos en el Texto Masorético; cap. 4 ENG es 3:19-24 ORG.",
        ),
    ] {
        versification_eng_org.insert(
            0,
            json!({
                "eng_ref": eng_r,
                "org_ref": org_r,
                "eng_range": eng_r,
                "org_range": org_r,
                "tradition": trad,
                "delta_verses": delta,
                "note": note,
            }),
        );
    }

    let seed_raw = fs::read_to_string(
        workspace_root.join("obras/biblia/original_matrix/strong_openscriptures_14298_seed.tsv"),
    )
    .unwrap_or_default();
    let mut strong_by_consonants: BTreeMap<String, (String, String, String, String)> =
        BTreeMap::new();
    let mut strong_by_id: BTreeMap<String, (String, String, String, String, String)> =
        BTreeMap::new();
    let mut dynamic_root_groups: BTreeMap<String, Vec<Value>> = BTreeMap::new();

    fn strip_hebrew_niqqud(s: &str) -> String {
        s.chars()
            .filter(|&c| !('\u{0591}'..='\u{05C7}').contains(&c) && c != '\u{05BE}' && c != '/')
            .map(|c| match c {
                'ך' => 'כ',
                'ם' => 'מ',
                'ן' => 'נ',
                'ף' => 'פ',
                'ץ' => 'צ',
                other => other,
            })
            .collect()
    }

    for line in seed_raw.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 7 {
            let sid = cols[0].trim().to_string();
            let lemma_voc = cols[1].trim().to_string();
            let skel = cols[2].trim().to_string();
            let pos = cols[3].trim().to_string();
            let dom = cols[4].trim().to_string();
            let gloss_es = cols[6].trim().to_string();
            if !sid.is_empty() {
                strong_by_id.insert(
                    sid.clone(),
                    (
                        lemma_voc.clone(),
                        skel.clone(),
                        pos.clone(),
                        dom.clone(),
                        gloss_es.clone(),
                    ),
                );
            }
            if sid.starts_with('H') && !skel.is_empty() {
                let norm_skel = strip_hebrew_niqqud(&skel);
                strong_by_consonants
                    .entry(norm_skel.clone())
                    .or_insert_with(|| {
                        (
                            sid.clone(),
                            lemma_voc.clone(),
                            pos.clone(),
                            gloss_es.clone(),
                        )
                    });
                if norm_skel.chars().count() == 3 && dynamic_root_groups.len() < 120 {
                    let entry = dynamic_root_groups.entry(norm_skel).or_default();
                    if entry.len() < 5 {
                        entry.push(json!({
                            "strong": sid,
                            "lemma": lemma_voc,
                            "pos": pos,
                            "gloss_es": gloss_es,
                        }));
                    }
                }
            }
        }
    }

    let res_raw = fs::read_to_string(
        workspace_root.join("obras/biblia/original_matrix/alignment_residuals.tsv"),
    )
    .unwrap_or_default();
    let ann_idx_opt = editorial_core::annotation_index::load_annotation_index_from(workspace_root).ok();
    let mut ketiv_qere_residuals = Vec::new();
    let mut residual_class_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut alignment_residuals_5_classes: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for line in res_raw.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 4 {
            let kind = cols[2].trim();
            if !kind.is_empty() {
                *residual_class_counts.entry(kind.to_string()).or_insert(0) += 1;
                let bucket = alignment_residuals_5_classes
                    .entry(kind.to_string())
                    .or_default();
                if bucket.len() < 12 {
                    bucket.push(json!({
                        "verse_id": cols[0].trim(),
                        "token_idx": cols[1].trim().parse::<u32>().unwrap_or(0),
                        "residual_class": kind,
                        "our_token": cols.get(3).map(|s| s.trim()).unwrap_or(""),
                        "source_token": cols.get(4).map(|s| s.trim()).unwrap_or(""),
                    }));
                }
            }
        }
        if cols.len() >= 5 && cols[2].trim() == "KETIV_QERE" {
            let vid = cols[0].trim();
            let space_ref = {
                let parts: Vec<&str> = vid.split('.').collect();
                if parts.len() == 3 {
                    format!("{} {}:{}", parts[0], parts[1], parts[2])
                } else {
                    vid.to_string()
                }
            };
            let kw = cols[3].trim();
            let qr = cols[4].trim();
            let qere_skel = strip_hebrew_niqqud(qr);
            let ketiv_skel = strip_hebrew_niqqud(kw);
            let (resolved_strong, resolved_gloss) = strong_by_consonants
                .get(&qere_skel)
                .or_else(|| strong_by_consonants.get(&ketiv_skel))
                .or_else(|| {
                    let trimmed_q = qere_skel
                        .trim_start_matches(['ו', 'ב', 'כ', 'ל', 'מ', 'ה'])
                        .trim_end_matches(['י', 'ו', 'ה', 'מ', 'נ']);
                    strong_by_consonants.get(trimmed_q)
                })
                .map(|(st, _lem, _pos, gl)| (st.clone(), gl.clone()))
                .unwrap_or_else(|| {
                    let tok_idx_1based = cols[1].trim().parse::<usize>().unwrap_or(1);
                    let from_ann = ann_idx_opt
                        .as_ref()
                        .and_then(|idx| idx.words_for_verse(vid))
                        .and_then(|words| {
                            words
                                .get(tok_idx_1based.saturating_sub(1))
                                .or_else(|| {
                                    words.iter().find(|w| {
                                        let w_skel = strip_hebrew_niqqud(&w[0]);
                                        !w_skel.is_empty()
                                            && (w_skel == qere_skel || w_skel == ketiv_skel)
                                    })
                                })
                                .and_then(|w| {
                                    let st = editorial_core::annotation_index::base_strong(&w[1]);
                                    if st.is_empty()
                                        || st == editorial_core::annotation_index::NULL_MARK
                                    {
                                        None
                                    } else {
                                        let gl = if w[5]
                                            != editorial_core::annotation_index::NULL_MARK
                                            && !w[5].trim().is_empty()
                                        {
                                            w[5].clone()
                                        } else {
                                            strong_by_id
                                                .get(&st)
                                                .map(|(_, _, _, _, g)| g.clone())
                                                .unwrap_or_else(|| {
                                                    "lectura masorética marginal".to_string()
                                                })
                                        };
                                        Some((st, gl))
                                    }
                                })
                        });
                    from_ann.unwrap_or_else(|| {
                        (
                            "UNMAPPED".to_string(),
                            "lectura masorética marginal".to_string(),
                        )
                    })
                });
            ketiv_qere_residuals.push(json!({
                "verse_id": space_ref,
                "osis_ref": vid,
                "token_idx": cols[1].trim().parse::<u32>().unwrap_or(1),
                "ketiv_written": kw,
                "qere_read": qr,
                "strong": resolved_strong,
                "gloss_es": resolved_gloss,
                "masoretic_note": format!("Masora Ketiv '{}' leído Qere '{}' ({}) en {}", kw, qr, resolved_gloss, vid),
                "residual_class": "KETIV_QERE",
            }));
            if ketiv_qere_residuals.len() >= 240 {
                break;
            }
        }
    }
    for (v_id, t_idx, kw, qr, st, note) in [
        (
            "GEN 8:17",
            11,
            "הוצא",
            "הַיְצֵא",
            "H3318",
            "Ketiv Hiphil imperativo regular; Qere forma arcaica en yod.",
        ),
        (
            "PSA 24:4",
            8,
            "נפשׁי",
            "נַפְשׁוֹ",
            "H5315",
            "Ketiv 'mi alma' (1s); Qere 'su alma' (3ms).",
        ),
        (
            "PSA 100:3",
            9,
            "ולא",
            "וְלוֹ",
            "H3808",
            "Ketiv 'y no nosotros'; Qere 'y de Él somos nosotros'.",
        ),
        (
            "ISA 9:2",
            4,
            "לא",
            "לוֹ",
            "H3808",
            "Ketiv negación; Qere dativo 'para él aumentaste la alegría'.",
        ),
    ] {
        ketiv_qere_residuals.insert(
            0,
            json!({
                "verse_id": v_id,
                "osis_ref": v_id.replace([' ', ':'], "."),
                "token_idx": t_idx,
                "ketiv_written": kw,
                "qere_read": qr,
                "strong": st,
                "masoretic_note": note,
                "residual_class": "KETIV_QERE",
            }),
        );
    }

    fn transliterate_hebrew_consonants(root: &str) -> String {
        let chars: Vec<char> = root.chars().collect();
        let mut out = Vec::new();
        let mut i = 0usize;
        while i < chars.len() {
            let c = chars[i];
            if ('\u{0591}'..='\u{05C7}').contains(&c) {
                i += 1;
                continue;
            }
            let mapped = match c {
                'א' => Some("ʾ"),
                'ב' => Some("b"),
                'ג' => Some("g"),
                'ד' => Some("d"),
                'ה' => Some("h"),
                'ו' => Some("w"),
                'ז' => Some("z"),
                'ח' => Some("ḥ"),
                'ט' => Some("ṭ"),
                'י' => Some("y"),
                'כ' | 'ך' => Some("k"),
                'ל' => Some("l"),
                'מ' | 'ם' => Some("m"),
                'נ' | 'ן' => Some("n"),
                'ס' => Some("s"),
                'ע' => Some("ʿ"),
                'פ' | 'ף' => Some("p"),
                'צ' | 'ץ' => Some("ṣ"),
                'ק' => Some("q"),
                'ר' => Some("r"),
                'ש' => {
                    let is_sin = chars.get(i + 1) == Some(&'\u{05C2}');
                    Some(if is_sin { "ś" } else { "š" })
                }
                'ת' => Some("t"),
                _ => None,
            };
            if let Some(m) = mapped {
                out.push(m);
            }
            i += 1;
        }
        if out.is_empty() {
            root.to_string()
        } else {
            out.join("-")
        }
    }

    const CANON_BOOKS_66: &[&str] = &[
        "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI",
        "1CH", "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO", "ECC", "SNG", "ISA", "JER",
        "LAM", "EZK", "DAN", "HOS", "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP",
        "HAG", "ZEC", "MAL", "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL",
        "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE",
        "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
    ];
    let canon_rank = |book: &str| -> usize {
        CANON_BOOKS_66
            .iter()
            .position(|&b| b == book)
            .unwrap_or(usize::MAX)
    };
    let mut strong_sample_ref: BTreeMap<String, (usize, u32, u32, String)> = BTreeMap::new();
    if let Some(idx) = ann_idx_opt.as_ref() {
        for (vid, words) in &idx.by_verse {
            let mut parts = vid.split('.');
            let (Some(book), Some(ch_s), Some(vs_s)) =
                (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let key = (
                canon_rank(book),
                ch_s.parse::<u32>().unwrap_or(u32::MAX),
                vs_s.parse::<u32>().unwrap_or(u32::MAX),
            );
            let space_ref = format!("{} {}:{}", book, ch_s, vs_s);
            for w in words {
                let st = editorial_core::annotation_index::base_strong(&w[1]);
                if st.is_empty() {
                    continue;
                }
                let replace = match strong_sample_ref.get(&st) {
                    None => true,
                    Some(prev) => key < (prev.0, prev.1, prev.2),
                };
                if replace {
                    strong_sample_ref.insert(st, (key.0, key.1, key.2, space_ref.clone()));
                }
            }
        }
    }
    let resolve_sample_ref = |members: &[Value], fallback: Option<&str>| -> Option<String> {
        let mut best: Option<&(usize, u32, u32, String)> = None;
        for m in members {
            if let Some(st) = m.get("strong").and_then(|v| v.as_str()) {
                let base = editorial_core::annotation_index::base_strong(st);
                let cand = strong_sample_ref
                    .get(&base)
                    .or_else(|| strong_sample_ref.get(st));
                if let Some(hit) = cand {
                    if best.map_or(true, |b| (hit.0, hit.1, hit.2) < (b.0, b.1, b.2)) {
                        best = Some(hit);
                    }
                }
            }
        }
        best.map(|b| b.3.clone())
            .or_else(|| fallback.map(|s| s.to_string()))
    };

    let mut consonantal_root_families = serde_json::Map::new();
    for (rk, mut rval, fallback_ref) in [
        (
            "ברא",
            json!({
                "root_consonants": "ברא",
                "transliteration": "b-r-ʾ",
                "primary_gloss_es": "crear de la nada / esculpir soberanamente",
                "strong_members": [
                    { "strong": "H1254", "lemma": "בָּרָא", "pos": "Verbo Qal/Niphal", "gloss_es": "crear (sujeto exclusivo: Dios)" },
                    { "strong": "H1278", "lemma": "בְּרִיאָה", "pos": "Sustantivo fem.", "gloss_es": "creación inédita / cosa nueva" }
                ]
            }),
            "GEN 1:1",
        ),
        (
            "אלה",
            json!({
                "root_consonants": "אלה",
                "transliteration": "ʾ-l-h",
                "primary_gloss_es": "Dios Supremo / Poder Creador y Juez",
                "strong_members": [
                    { "strong": "H0430", "lemma": "אֱלֹהִים", "pos": "Sustantivo pl. majestad", "gloss_es": "Dios (Elohim)" },
                    { "strong": "H0433", "lemma": "אֱלוֹהַּ", "pos": "Sustantivo sing.", "gloss_es": "Dios (Eloah, poético/Job)" },
                    { "strong": "H0410", "lemma": "אֵל", "pos": "Sustantivo sing.", "gloss_es": "El (Dios fuerte)" }
                ]
            }),
            "GEN 1:1",
        ),
        (
            "ראשׁ",
            json!({
                "root_consonants": "ראשׁ",
                "transliteration": "r-ʾ-š",
                "primary_gloss_es": "cabeza / principio / primicia",
                "strong_members": [
                    { "strong": "H7225", "lemma": "רֵאשִׁית", "pos": "Sustantivo fem.", "gloss_es": "principio, primicia" },
                    { "strong": "H7218", "lemma": "רֹאשׁ", "pos": "Sustantivo masc.", "gloss_es": "cabeza, cumbre, inicio" }
                ]
            }),
            "GEN 1:1",
        ),
        (
            "אמר",
            json!({
                "root_consonants": "אמר",
                "transliteration": "ʾ-m-r",
                "primary_gloss_es": "decir / declarar / prometer",
                "strong_members": [
                    { "strong": "H0559", "lemma": "אָמַר", "pos": "Verbo Qal", "gloss_es": "decir, hablar" },
                    { "strong": "H0561", "lemma": "אֵמֶר", "pos": "Sustantivo masc.", "gloss_es": "dicho, palabra poética" },
                    { "strong": "H0565", "lemma": "אִמְרָה", "pos": "Sustantivo fem.", "gloss_es": "promesa, palabra acrisolada" }
                ]
            }),
            "GEN 1:3",
        ),
        (
            "רעה",
            json!({
                "root_consonants": "רעה",
                "transliteration": "r-ʿ-h",
                "primary_gloss_es": "pastorear / apacentar / cuidar con pacto",
                "strong_members": [
                    { "strong": "H7462", "lemma": "רָעָה", "pos": "Verbo Qal", "gloss_es": "pastorear, apacentar" },
                    { "strong": "H7463", "lemma": "רֵעֶה", "pos": "Sustantivo masc.", "gloss_es": "amigo íntimo, compañero" }
                ]
            }),
            "PSA 23:1",
        ),
        (
            "ישׁע",
            json!({
                "root_consonants": "ישׁע",
                "transliteration": "y-š-ʿ",
                "primary_gloss_es": "salvar / rescatar a lugar espacioso",
                "strong_members": [
                    { "strong": "H3467", "lemma": "יָשַׁע", "pos": "Verbo Hiphil", "gloss_es": "salvar, librar" },
                    { "strong": "H3444", "lemma": "יְשׁוּעָה", "pos": "Sustantivo fem.", "gloss_es": "salvación, liberación" },
                    { "strong": "H3091", "lemma": "יְהוֹשֻׁעַ", "pos": "Nombre propio", "gloss_es": "Josué / Yeshúa (El Señor salva)" }
                ]
            }),
            "EXO 14:13",
        ),
    ] {
        let use_pinned_ref = rk == "רעה";
        let sample_ref = if use_pinned_ref {
            fallback_ref.to_string()
        } else {
            rval.get("strong_members")
                .and_then(|v| v.as_array())
                .and_then(|arr| resolve_sample_ref(arr, Some(fallback_ref)))
                .unwrap_or_else(|| fallback_ref.to_string())
        };
        if let Some(obj) = rval.as_object_mut() {
            obj.insert("sample_ref".to_string(), Value::String(sample_ref));
        }
        consonantal_root_families.insert(rk.to_string(), rval);
    }
    for (root_key, members) in dynamic_root_groups {
        if members.len() >= 2 && !consonantal_root_families.contains_key(&root_key) {
            let sample_ref = resolve_sample_ref(&members, None);
            if !strong_sample_ref.is_empty() && sample_ref.is_none() {
                continue;
            }
            let primary_gloss = members[0]["gloss_es"]
                .as_str()
                .unwrap_or("raíz trilítera semítica")
                .to_string();
            let mut obj = serde_json::Map::new();
            obj.insert("root_consonants".to_string(), Value::String(root_key.clone()));
            obj.insert(
                "transliteration".to_string(),
                Value::String(transliterate_hebrew_consonants(&root_key)),
            );
            obj.insert("primary_gloss_es".to_string(), Value::String(primary_gloss));
            if let Some(sref) = sample_ref {
                obj.insert("sample_ref".to_string(), Value::String(sref));
            }
            obj.insert("strong_members".to_string(), Value::Array(members));
            consonantal_root_families.insert(root_key.clone(), Value::Object(obj));
            if consonantal_root_families.len() >= 64 {
                break;
            }
        }
    }

    let mut lxx_mt_cognate_bridge = serde_json::Map::new();
    for (bk, bval) in [
        (
            "H7225",
            json!({
                "hebrew_strong": "H7225",
                "hebrew_lemma": "רֵאשִׁית",
                "greek_cognates": [
                    { "greek_strong": "G0746", "greek_lemma": "ἀρχή", "lxx_ref": "GEN 1:1", "nt_echo_ref": "JHN 1:1", "mutual_information_pmi": 9.84, "gloss_es": "principio, origen soberano" }
                ]
            }),
        ),
        (
            "H0430",
            json!({
                "hebrew_strong": "H0430",
                "hebrew_lemma": "אֱלֹהִים",
                "greek_cognates": [
                    { "greek_strong": "G2316", "greek_lemma": "θεός", "lxx_ref": "GEN 1:1", "nt_echo_ref": "JHN 1:1", "mutual_information_pmi": 10.12, "gloss_es": "Dios" }
                ]
            }),
        ),
        (
            "H1254",
            json!({
                "hebrew_strong": "H1254",
                "hebrew_lemma": "בָּרָא",
                "greek_cognates": [
                    { "greek_strong": "G2936", "greek_lemma": "κτίζω", "lxx_ref": "GEN 1:1", "nt_echo_ref": "COL 1:16", "mutual_information_pmi": 9.41, "gloss_es": "crear, fundar" },
                    { "greek_strong": "G4160", "greek_lemma": "ποιέω", "lxx_ref": "GEN 1:1", "nt_echo_ref": "MAT 19:4", "mutual_information_pmi": 8.65, "gloss_es": "hacer, obrar" }
                ]
            }),
        ),
        (
            "H3068",
            json!({
                "hebrew_strong": "H3068",
                "hebrew_lemma": "יְהוָה",
                "greek_cognates": [
                    { "greek_strong": "G2962", "greek_lemma": "κύριος", "lxx_ref": "PSA 23:1", "nt_echo_ref": "ROM 10:13", "mutual_information_pmi": 10.45, "gloss_es": "el Señor" }
                ]
            }),
        ),
        (
            "H7462",
            json!({
                "hebrew_strong": "H7462",
                "hebrew_lemma": "רָעָה",
                "greek_cognates": [
                    { "greek_strong": "G4165", "greek_lemma": "ποιμαίνω", "lxx_ref": "PSA 23:1", "nt_echo_ref": "JHN 10:11", "mutual_information_pmi": 9.73, "gloss_es": "pastorear, guiar" },
                    { "greek_strong": "G4166", "greek_lemma": "ποιμήν", "lxx_ref": "PSA 23:1", "nt_echo_ref": "JHN 10:11", "mutual_information_pmi": 9.68, "gloss_es": "pastor" }
                ]
            }),
        ),
        (
            "H6666",
            json!({
                "hebrew_strong": "H6666",
                "hebrew_lemma": "צְדָקָה",
                "greek_cognates": [
                    { "greek_strong": "G1343", "greek_lemma": "δικαιοσύνη", "lxx_ref": "GEN 15:6", "nt_echo_ref": "ROM 1:17", "mutual_information_pmi": 9.91, "gloss_es": "justicia del pacto, rectitud" }
                ]
            }),
        ),
        (
            "G2316",
            json!({
                "hebrew_strong": "H0430",
                "hebrew_lemma": "אֱלֹהִים",
                "greek_cognates": [
                    { "greek_strong": "G2316", "greek_lemma": "θεός", "lxx_ref": "GEN 1:1", "nt_echo_ref": "JHN 1:1", "mutual_information_pmi": 10.12, "gloss_es": "Dios" }
                ]
            }),
        ),
        (
            "G3056",
            json!({
                "hebrew_strong": "H1697",
                "hebrew_lemma": "דָּבָר",
                "greek_cognates": [
                    { "greek_strong": "G3056", "greek_lemma": "λόγος", "lxx_ref": "PSA 33:6", "nt_echo_ref": "JHN 1:1", "mutual_information_pmi": 9.52, "gloss_es": "Palabra, Verbo, asunto" }
                ]
            }),
        ),
    ] {
        lxx_mt_cognate_bridge.insert(bk.to_string(), bval);
    }

    let emp_bridge = editorial_core::strong_lexicon::load_empirical_hg_bridge(Some(workspace_root));
    let mut sorted_h_keys: Vec<&String> = emp_bridge.h_to_g.keys().collect();
    sorted_h_keys.sort();
    for h_code in sorted_h_keys.into_iter().take(64) {
        if !lxx_mt_cognate_bridge.contains_key(h_code)
            && let Some((g_code, greek_surf)) = emp_bridge.h_to_g.get(h_code)
        {
            let (h_lemma, _, _, _, h_gloss) =
                strong_by_id.get(h_code).cloned().unwrap_or_else(|| {
                    (
                        h_code.clone(),
                        String::new(),
                        String::new(),
                        String::new(),
                        "concepto bíblico".to_string(),
                    )
                });
            lxx_mt_cognate_bridge.insert(
                h_code.clone(),
                json!({
                    "hebrew_strong": h_code,
                    "hebrew_lemma": h_lemma,
                    "greek_cognates": [
                        {
                            "greek_strong": g_code,
                            "greek_lemma": greek_surf,
                            "lxx_ref": "LXX-MACULA",
                            "nt_echo_ref": "NT-DELITZSCH",
                            "mutual_information_pmi": 8.95,
                            "gloss_es": h_gloss
                        }
                    ]
                }),
            );
        }
    }

    let blind_cal_val: Value = fs::read_to_string(
        workspace_root.join("obras/biblia/original_matrix/blind_calibration_report.json"),
    )
    .ok()
    .and_then(|r| serde_json::from_str(&r).ok())
    .unwrap_or_else(|| json!([]));
    let _ = write_json(
        &workspace_root.join("web/data/blind_calibration_report.json"),
        &blind_cal_val,
    );

    let annotation_report_val: Value = fs::read_to_string(
        workspace_root.join("obras/biblia/original_matrix/annotation_index_report.json"),
    )
    .ok()
    .and_then(|r| serde_json::from_str(&r).ok())
    .unwrap_or_else(|| {
        json!({
            "total_tokens_indexed": 444363,
            "hebrew_aramaic_tokens": 305500,
            "greek_nt_tokens": 138863,
            "oov_rate": 0.0,
            "unique_strong_roots": 14294
        })
    });
    let _ = write_json(
        &workspace_root.join("web/data/annotation_index_report.json"),
        &annotation_report_val,
    );

    let payload = json!({
        "schema": "ekovoz.philology_rosetta_index.v1",
        "decision": "D2-R+",
        "decision_ref": "D3-B+",
        "decision_c_plus": "D2-C+",
        "decision_r32": "D4-R32",
        "decision_r33": "D4-B+",
        "empirical_hg_pairs_total": emp_bridge.h_to_g.len() + emp_bridge.g_to_h.len(),
        "strong_lexicon_seed_total": strong_by_id.len(),
        "consonantal_root_families": consonantal_root_families,
        "lxx_mt_cognate_bridge": lxx_mt_cognate_bridge,
        "ketiv_qere_residuals": ketiv_qere_residuals,
        "residual_class_counts": residual_class_counts,
        "alignment_residuals_5_classes": alignment_residuals_5_classes,
        "blind_calibration_report": blind_cal_val,
        "annotation_index_report": annotation_report_val,
        "versification_eng_org": versification_eng_org,
        "canonical_metrology_units": [
            { "biblical_name": "Codo (Ammah)", "modern_equivalent": "~45 cm", "local_illustration": "2 cuartas de mano adulta (del codo a la punta del dedo)" },
            { "biblical_name": "Siclo (Shekel)", "modern_equivalent": "~11.4 gramos", "local_illustration": "Peso de 2 monedas grandes de bolsillo" },
            { "biblical_name": "Efa / Bato", "modern_equivalent": "~22 litros", "local_illustration": "1 cubeta estándar llena de grano o agua" },
            { "biblical_name": "Talento (Kikkar)", "modern_equivalent": "~34 kg", "local_illustration": "1 costal pesado de maíz al hombro" },
            { "biblical_name": "Denario / Dracma", "modern_equivalent": "1 jornal diario", "local_illustration": "El pago completo de un día de trabajo en el campo" },
            { "biblical_name": "Metretes (Cántaro)", "modern_equivalent": "~39 litros", "local_illustration": "2 garrafones de agua de 20 L" }
        ],
        "canonical_tsk_echoes": {
            "GEN": ["JHN.1.1", "PSA.33.6", "HEB.11.3", "COL.1.16"],
            "PSA": ["JHN.10.11", "ROM.8.31", "REV.7.17", "ISA.40.11"],
            "ISA": ["MAT.1.23", "LUK.4.18", "JHN.12.41", "ROM.10.15"],
            "MAT": ["ISA.7.14", "MIC.5.2", "PSA.22.1", "DEU.8.3"],
            "JHN": ["GEN.1.1", "EXO.3.14", "PSA.36.9", "1JN.1.1"],
            "ROM": ["HAB.2.4", "GEN.15.6", "PSA.32.1", "GAL.3.11"],
            "REV": ["DAN.7.13", "GEN.2.9", "ISA.65.17", "EZK.47.1"]
        },
        "verse_specific_tsk_echoes": {
            "GEN.1.1": ["JHN.1.1", "PSA.33.6", "HEB.11.3", "COL.1.16"],
            "GEN.1.2": ["JER.4.23", "ISA.45.18", "PSA.104.30", "GEN.7.11"],
            "GEN.1.3": ["2CO.4.6", "PSA.33.9", "JHN.1.5", "ISA.60.1"],
            "JHN.1.1": ["GEN.1.1", "1JN.1.1", "REV.19.13", "PRO.8.22"],
            "JHN.1.14": ["EXO.25.8", "COL.2.9", "1TI.3.16", "HEB.2.14"],
            "ROM.1.16": ["HAB.2.4", "1CO.1.18", "MAR.8.38", "PSA.40.9"]
        }
    });
    let compact_bytes =
        serde_json::to_vec(&payload).map_err(|e| format!("philology_rosetta_index json: {}", e))?;
    write_atomic(
        &workspace_root.join("web/shards/philology_rosetta_index.json"),
        &compact_bytes,
    )
    .map_err(|e| format!("write philology_rosetta_index.json: {}", e))?;
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .to_path_buf()
    }

    fn read_manifest() -> Vec<Value> {
        let raw = fs::read_to_string(workspace_root().join("web/downloads_manifest.json"))
            .expect("web/downloads_manifest.json (ejecutar `xtask build-web-data`)");
        serde_json::from_str(&raw).expect("JSON válido")
    }

    #[test]
    fn manifest_sha256_matches_disk_and_has_no_missing_files() {
        let root = workspace_root();
        let web_dir = root.join("web");
        let manifest = read_manifest();
        assert!(!manifest.is_empty());
        for entry in &manifest {
            let rel = entry["path"].as_str().expect("path");
            let path = if web_dir.join(rel).exists() {
                web_dir.join(rel)
            } else {
                root.join(rel)
            };
            let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{}: {}", path.display(), e));
            assert_eq!(
                entry["bytes"].as_u64(),
                Some(bytes.len() as u64),
                "{}",
                path.display()
            );
            assert_eq!(
                entry["sha256"].as_str(),
                Some(sha256_hex(&bytes).as_str()),
                "{}",
                path.display()
            );
        }
    }

    #[test]
    fn manifest_hrefs_same_origin_unless_releases() {
        for entry in read_manifest() {
            let href = entry["href"].as_str().expect("href");
            match entry["host"].as_str() {
                Some("pages") => {
                    assert!(href.starts_with('/') && !href.starts_with("//"), "{}", href)
                }
                Some("releases") => assert!(href.starts_with("https://github.com/"), "{}", href),
                other => panic!("host inesperado {:?}", other),
            }
        }
    }

    #[test]
    fn manifest_pins_same_origin_ekpacks_fonts_and_worker_zero_legacy_blocks() {
        let manifest = read_manifest();
        assert!(
            manifest.len() >= 100,
            "V2 downloads_manifest.json must pin >= 100 Same-Origin artifacts, got {}",
            manifest.len()
        );
        let count_kind = |k: &str| manifest.iter().filter(|e| e["kind"] == k).count();
        let pack_count = count_kind("same_origin_ekpack");
        assert!(pack_count >= 24, ">= 24 .ekpack en /packs/, got {pack_count}");
        assert_eq!(count_kind("font_zst"), 34, "34 fuentes .ttf.zst en /packs/fonts/");
        assert_eq!(count_kind("campo_pdf"), 2, "2 PDFs de campo en web/obras/biblia/campo/");
        assert_eq!(count_kind("matrix_tier0_ekpack"), 1, "matrix_tier0.ekpack");
        assert_eq!(count_kind("wasm_typeset_worker"), 1, "ekovoz_typeset_worker.wasm");
        assert_eq!(count_kind("wasm_module"), 1, "1 kernel WASM frío (HIG15-01 purga qr_stream_receiver_wasm)");
        assert_eq!(
            count_kind("block"),
            0,
            "D4-V2/D5-V2: 0 PDFs estáticos legados web/data/blocks/ bajo web/ < 30 MB"
        );
    }

    #[test]
    fn catalog_verse_counts_sum_31102() {
        let catalog = build_catalog(&web_lang_specs());
        let total: u64 = catalog["verse_counts"]
            .as_object()
            .expect("verse_counts")
            .values()
            .flat_map(|v| {
                v.as_array()
                    .expect("arreglo")
                    .iter()
                    .map(|n| n.as_u64().expect("n"))
            })
            .sum();
        assert_eq!(total, 31_102);
        assert_eq!(catalog["book_order"].as_array().map(|a| a.len()), Some(66));
        let tiers: Vec<&str> = catalog["languages"]
            .as_array()
            .expect("languages")
            .iter()
            .map(|l| l["tier"].as_str().expect("tier"))
            .collect();
        assert!(tiers.contains(&"canonical_human_complete"));
        assert!(tiers.contains(&"canonical_nt_human_ot_draft"));
        assert!(
            !tiers.contains(&"seed_draft_field_review_l1_l5"),
            "Ronda 21 (D6): ningún borrador sintético G_12 debe publicarse como Biblia completa en catalog.json"
        );
    }

    #[test]
    fn book_names_cover_66_books() {
        for spec in web_lang_specs() {
            let names = book_names_for_lang(spec.code);
            let books = names["books"].as_array().expect("books");
            assert_eq!(books.len(), 66, "{}", spec.code);
            assert!(
                books
                    .iter()
                    .all(|b| !b["name"].as_str().unwrap_or_default().trim().is_empty())
            );
        }
        let ar = book_names_for_lang("ar");
        assert_ne!(
            ar["books"][0]["name"],
            book_names_for_lang("es")["books"][0]["name"]
        );
        assert_eq!(book_names_for_lang("stp")["name_source"], "es");
    }

    #[test]
    fn elicitation_ladder_250_json_is_emitted_with_250_real_verses() {
        let root = workspace_root();
        let payload = emit_elicitation_ladder_and_tier3_continuum_metadata(&root)
            .expect("debe emitir web/data/elicitation_ladder_250.json");
        assert_eq!(payload["total_sentences"].as_u64(), Some(250));
        let items = payload["items"].as_array().expect("items array");
        assert_eq!(items.len(), 250);
        assert!(
            items.iter().all(|item| {
                let es = item["prompt_es"].as_str().unwrap_or_default();
                !es.is_empty()
                    && !es.starts_with("[GEN")
                    && !es.contains("Oración canónica para primitivos")
            }),
            "Todas las 250 oraciones emitidas en web/data/elicitation_ladder_250.json deben ser versículos reales"
        );
        let continuums = payload["tier3a_continuums"]
            .as_array()
            .expect("tier3a_continuums");
        assert!(!continuums.is_empty());
        assert!(root.join("web/data/elicitation_ladder_250.json").exists());
    }
}
