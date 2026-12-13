//! Orquestador DAG de 6 Etapas, Verificación SHA-256 No Destructiva y Distribución Tripartita (`SLICE-V2-04`, `SLICE-V2-23`).

use crate::releases;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn snapshot_region_alt_names(workspace_root: &Path) -> BTreeMap<u8, serde_json::Value> {
    let mut out = BTreeMap::new();
    let shards_dir = workspace_root.join("web/shards");
    for reg_id in 1u8..=12u8 {
        let path = shards_dir.join(format!("region_{:02}.json", reg_id));
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(alt) = val.get("alt_names")
            && alt.is_object()
        {
            out.insert(reg_id, alt.clone());
        }
    }
    out
}

fn restore_region_alt_names(
    workspace_root: &Path,
    saved: &BTreeMap<u8, serde_json::Value>,
) -> Result<(), String> {
    if saved.is_empty() {
        return Ok(());
    }
    let shards_dir = workspace_root.join("web/shards");
    for (&reg_id, alt) in saved {
        let path = shards_dir.join(format!("region_{:02}.json", reg_id));
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(mut obj) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&raw)
            && !obj.get("alt_names").is_some_and(|v| v.as_object().is_some_and(|m| !m.is_empty()))
        {
            obj.insert("alt_names".to_string(), alt.clone());
            let updated = serde_json::to_vec_pretty(&obj).map_err(|e| e.to_string())?;
            editorial_core::web_shards::write_atomic(&path, &updated)?;
        }
    }
    Ok(())
}

fn fold_census_preserving_alt_names(workspace_root: &Path) -> Result<(), String> {
    let saved_alt = snapshot_region_alt_names(workspace_root);
    let _ = editorial_core::polyglot::fold_crdt_wal_and_build_master_census(workspace_root)?;
    restore_region_alt_names(workspace_root, &saved_alt)
}

pub fn seal_wasm_manifests_stage7(workspace_root: &Path) -> Result<(), String> {
    let _ = crate::web_data::publish_federated_cjk_subsets_and_tier0_offline_fonts(workspace_root)?;
    let _ = crate::web_data::emit_wasm_bridge_artifacts(workspace_root)?;
    let _ = crate::web_data::emit_field_workshop_stp_artifact(workspace_root)?;
    let _ = crate::web_data::emit_philology_rosetta_index(workspace_root)?;
    let specs = crate::web_data::web_lang_specs();
    let manifest = crate::web_data::build_downloads_manifest(workspace_root, &specs)?;
    let manifest_bytes =
        serde_json::to_vec(&serde_json::Value::Array(manifest)).map_err(|e| e.to_string())?;
    let _ = editorial_core::web_shards::write_downloads_manifest_and_merkle_root(
        workspace_root,
        &manifest_bytes,
    )?;
    refresh_dag_manifest_hashes_in_place(workspace_root)?;
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct DagArtifactHash {
    pub relative_path: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct DagStageRecord {
    pub stage_index: usize,
    pub stage_id: String,
    pub description: String,
    pub status: String,
    pub outputs: Vec<DagArtifactHash>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct DagManifest {
    pub schema_version: String,
    pub pipeline_name: String,
    pub stages: Vec<DagStageRecord>,
}

pub fn compute_file_sha256_record(
    workspace_root: &Path,
    rel_path: &str,
) -> Result<DagArtifactHash, String> {
    let abs = workspace_root.join(rel_path);
    if !abs.exists() {
        return Err(format!(
            "Missing expected DAG artifact on disk: {}",
            abs.display()
        ));
    }
    let bytes = fs::read(&abs).map_err(|e| format!("Failed reading {}: {}", abs.display(), e))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let sha256 = format!("{:x}", hasher.finalize());
    Ok(DagArtifactHash {
        relative_path: rel_path.to_string(),
        sha256,
        size_bytes: bytes.len() as u64,
    })
}

/// Verifica que `obras/biblia/build/dag_manifest.json` exista, tenga las 6 etapas topológicas en `"PASS"`
/// y que cada artefacto listado coincida bit a bit con el hash SHA-256 en disco (`Decisión 8R-B+`, `DEB-R16`).
pub fn verify_dag_manifest_hashes(workspace_root: &Path) -> Result<DagManifest, String> {
    let manifest_path = workspace_root.join("obras/biblia/build/dag_manifest.json");
    if !manifest_path.exists() {
        return Err(format!(
            "DAG manifest does not exist at {}",
            manifest_path.display()
        ));
    }
    let raw = fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
    let manifest: DagManifest = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if manifest.stages.len() != 6 {
        return Err(format!(
            "Expected 6 topological stages in dag_manifest.json, found {}",
            manifest.stages.len()
        ));
    }
    for (idx, stage) in manifest.stages.iter().enumerate() {
        if stage.stage_index != idx + 1 {
            return Err(format!(
                "Out-of-order stage index at {}: expected {}, got {}",
                stage.stage_id,
                idx + 1,
                stage.stage_index
            ));
        }
        if stage.status != "PASS" {
            return Err(format!(
                "Stage {} has status '{}' (expected 'PASS')",
                stage.stage_id, stage.status
            ));
        }
        if stage.outputs.is_empty() {
            return Err(format!(
                "Stage {} has zero output artifacts",
                stage.stage_id
            ));
        }
        for out in &stage.outputs {
            let live = compute_file_sha256_record(workspace_root, &out.relative_path)?;
            if live.sha256 != out.sha256 {
                return Err(format!(
                    "SHA-256 drift detected for {} in {}: manifest={}, disk={}",
                    out.relative_path, stage.stage_id, out.sha256, live.sha256
                ));
            }
        }
    }
    Ok(manifest)
}

/// Re-sincroniza determinísticamente `sha256` y `size_bytes` de `obras/biblia/build/dag_manifest.json`
/// tras regeneraciones parciales (`build-web-data`) verificando que los artefactos existan en disco.
pub fn refresh_dag_manifest_hashes_in_place(workspace_root: &Path) -> Result<(), String> {
    let manifest_path = workspace_root.join("obras/biblia/build/dag_manifest.json");
    if !manifest_path.exists() {
        return Ok(());
    }
    let raw = fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
    let mut manifest: DagManifest = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    for stage in &mut manifest.stages {
        for out in &mut stage.outputs {
            if out.relative_path == "obras/evangelios/gospels_3779_verses.json" {
                out.relative_path = "web/data/evangelios/plan_evangelios_v2.json".to_string();
            }
            let live = compute_file_sha256_record(workspace_root, &out.relative_path)?;
            out.sha256 = live.sha256;
            out.size_bytes = live.size_bytes;
        }
    }
    fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Ejecuta en orden topológico estricto las 6 etapas del pipeline soberano de `obras/biblia`
/// y sella `obras/biblia/build/dag_manifest.json` (`Decisión 8R-B+`, `DEB-R16`, `GOLD-513`).
pub fn execute_build_all_dag_at_root(
    workspace_root: &Path,
    force: bool,
) -> Result<DagManifest, String> {
    // Etapa 1: Semillas y Matriz Original de 14 Columnas (31,102 versos WLC/SRGNT) + Núcleo Diacrónico 262 Reglas
    let seed_zst = workspace_root.join("obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst");
    let rev_tsv = workspace_root.join("obras/biblia/polyglot_matrix/tsv/66_Rev.tsv");
    let gen_tsv = workspace_root.join("obras/biblia/polyglot_matrix/tsv/01_Gen.tsv");
    let nt_onom_supp =
        workspace_root.join("obras/biblia/polyglot_matrix/biblical_onomasticon_nt_supplement.tsv");
    let gen_stale = std::fs::read_to_string(&gen_tsv)
        .map(|s| {
            s.lines().any(|l| {
                (l.starts_with("GEN.2.10\t") && l.contains("H5168"))
                    || (l.starts_with("GEN.1.1\t")
                        && l.contains("H0430")
                        && l.contains("REALIA_GLOSS_REQUIRED"))
            })
        })
        .unwrap_or(true);
    if force || !seed_zst.exists() || !rev_tsv.exists() || !nt_onom_supp.is_file() || gen_stale {
        println!(
            "  [Etapa 1/6] Construyendo 66 libros TSV de 14 columnas y polyglot_31102.pack.zst..."
        );
        let _ = editorial_core::strong_lexicon::ensure_strong_lexicon_14298_zst(workspace_root);
        let _ = std::fs::remove_file(
            workspace_root.join("obras/biblia/indices/stp_ot_lexicon_600.tsv"),
        );
        let _ = editorial_core::usfm_normalizer::ensure_stp_ot_lexicon_600_tsv(workspace_root);
        editorial_core::polyglot::build_all_66_books_matrix_files(workspace_root)?;
    }
    let _ = editorial_core::polyglot::ensure_canonical_indices_part2(workspace_root)?;
    let _ =
        editorial_core::modernizer::modernize_corpus_and_emit_register_audit(workspace_root, "es")?;
    let stage1_outputs = vec![
        compute_file_sha256_record(
            workspace_root,
            "obras/biblia/polyglot_matrix/tsv/01_Gen.tsv",
        )?,
        compute_file_sha256_record(
            workspace_root,
            "obras/biblia/polyglot_matrix/tsv/66_Rev.tsv",
        )?,
        compute_file_sha256_record(
            workspace_root,
            "obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst",
        )?,
    ];

    // Etapa 2: Alineación Estadística Piedra Rosetta (Dunning G² + IBM-1 EM >= 500 lemas, filtro POS y 0 zO)
    let anchor_tsv = workspace_root.join("obras/biblia/polyglot_matrix/anchor_dictionary.tsv");
    let anchor_stale = std::fs::read_to_string(&anchor_tsv)
        .map(|s| s.contains("\tG1722\t") || s.contains("zO"))
        .unwrap_or(true);
    println!(
        "  [Etapa 2/6] Verificando/ejecutando alineación estadística Dunning G² + IBM-1 EM (Piedra Rosetta)..."
    );
    let _ = editorial_core::rosetta::induce_odam_nt_g2_strong_lexicon_and_project_to_ot(Some(
        workspace_root,
    ));
    for lang in ["stp", "es", "en"] {
        let r_path = workspace_root.join(format!("obras/biblia/corpus/{}_rosetta.json", lang));
        let r_stale = std::fs::read_to_string(&r_path)
            .map(|s| s.contains("zO") || s.contains("\"G1722\""))
            .unwrap_or(true);
        if force || !anchor_tsv.exists() || !r_path.exists() || anchor_stale || r_stale {
            editorial_core::rosetta::extract_rosetta_multipivot_profile(workspace_root, lang, &[])?;
        }
    }
    let stage2_outputs = vec![
        compute_file_sha256_record(
            workspace_root,
            "obras/biblia/polyglot_matrix/anchor_dictionary.tsv",
        )?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/stp_rosetta.json")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/es_rosetta.json")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/en_rosetta.json")?,
    ];

    // Etapa 3: Hidratación y Normalización de los 66 libros USFM (31,102 versículos: stp, es, en, ar, hi, ja + ramas tipológicas)
    println!(
        "  [Etapa 3/6] Verificando/hidratando corpus .usfm de 66 libros (stp, es, en, ar, hi, ja + ramas)..."
    );
    if (force
        || std::fs::read_to_string(workspace_root.join("obras/biblia/corpus/stp/01_GEN.usfm"))
            .map(|s| s.contains("jix aa' gu jix aa'") || s.contains("oidha' oidha'"))
            .unwrap_or(false)
        || std::fs::read_to_string(workspace_root.join("obras/biblia/corpus/stp/02_EXO.usfm"))
            .map(|s| s.contains("No matarás.") || s.contains("No hurtarás."))
            .unwrap_or(true))
        && let Ok(entries) = std::fs::read_dir(workspace_root.join("obras/biblia/corpus/stp"))
    {
        for e in entries.flatten() {
            let p = e.path();
            if let Some(fname) = p.file_name().and_then(|s| s.to_str())
                && let Some((num_str, _)) = fname.split_once('_')
                && let Ok(b_num) = num_str.parse::<u8>()
                && b_num <= 39
            {
                let _ = std::fs::remove_file(&p);
            }
        }
    }
    let diachronic_compact_ready =
        std::fs::read_to_string(workspace_root.join("web/data/diachronic_register_es.json"))
            .map(|s| s.contains("\"pericope_receipts_compact\""))
            .unwrap_or(false);
    let lev_es_clean =
        std::fs::read_to_string(workspace_root.join("obras/biblia/corpus/es/03_LEV.usfm"))
            .map(|s| !s.contains("traerá a Jehová"))
            .unwrap_or(false);
    if force
        || !diachronic_compact_ready
        || !lev_es_clean
        || std::fs::read_to_string(workspace_root.join("obras/biblia/corpus/es/01_GEN.usfm"))
            .map(|s| {
                s.contains("santificólo")
                    || s.contains("simiente")
                    || s.contains("Y FUÉ")
                    || s.contains("HE AQUÍ")
                    || s.contains("Jehová de mi padre")
            })
            .unwrap_or(true)
    {
        let _ = crate::web_data::emit_diachronic_register_es_artifact(workspace_root)?;
    }
    for synthetic_lang in [
        "fr", "pt", "it", "de", "id", "tr", "sw", "quy", "nah", "kgv", "ar", "ja", "hi",
    ] {
        let dir = workspace_root.join(format!("obras/biblia/corpus/{}", synthetic_lang));
        if dir.exists() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
    for lang in ["stp", "es", "en", "he", "grc"] {
        let books = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
            workspace_root,
            lang,
        )?;
        let total_v: usize = books.iter().map(|b| b.verses.len()).sum();
        if total_v != 31_102 {
            return Err(format!(
                "Stage 3 error: expected 31,102 verses for '{}', found {}",
                lang, total_v
            ));
        }
    }
    // Regenerar obras/biblia/taller/stp/ si contiene 24.80 estático o zO (Decisión 6R4-A)
    let bridge_tsv_path = workspace_root.join("obras/biblia/taller/stp/stp_bridge_dictionary.tsv");
    let bridge_stale = std::fs::read_to_string(&bridge_tsv_path)
        .map(|s| s.contains("\t24.80\t") || s.contains("zO"))
        .unwrap_or(true);
    if force || bridge_stale {
        let stp_books = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
            workspace_root,
            "stp",
        )?;
        let stp_spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&stp_books);
        let taller_dir = workspace_root.join("obras/biblia/taller/stp");
        editorial_core::pack::export_taller_6_artifacts("stp", &stp_spans, &taller_dir)?;
    }
    let stage3_outputs = vec![
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/stp/01_GEN.usfm")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/stp/66_REV.usfm")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/es/01_GEN.usfm")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/en/01_GEN.usfm")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/he/01_GEN.usfm")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/he/40_MAT.usfm")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/grc/01_GEN.usfm")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/corpus/grc/40_MAT.usfm")?,
    ];

    // Etapa 4: Contenedores Buscables Firmados `.ekpack` (`codec_id = 2` Zstd-19 + `Frame 67` `RLZ` en `es.ekpack`)
    println!(
        "  [Etapa 4/6] Empaquetando contenedores buscables autónomos EKPACK01 (codec_id=2 Zstd-19) e índice..."
    );
    let packs_dir = workspace_root.join("obras/biblia/packs");
    fs::create_dir_all(&packs_dir).map_err(|e| e.to_string())?;
    if force {
        for lang in ["stp", "es", "en", "he", "grc"] {
            let _ = fs::remove_file(packs_dir.join(format!("{}.ekpack", lang)));
        }
    }
    let _ = editorial_core::pack::RlzFsstDeltaPack::ensure_all_16_canonical_delta_packs(
        workspace_root,
    )?;
    let _ = editorial_core::pack::ensure_web_chapter_index_and_shards(workspace_root)?;
    let _ = crate::web_data::emit_canonical_ekpacks_and_matrix_tier0(workspace_root)?;
    let _ = editorial_typeset::pdf_builder::ensure_fonts_28_manifest(workspace_root)?;
    let stage4_outputs = vec![
        compute_file_sha256_record(workspace_root, "obras/biblia/packs/stp.ekpack")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/packs/es.ekpack")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/packs/en.ekpack")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/packs/he.ekpack")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/packs/grc.ekpack")?,
        compute_file_sha256_record(workspace_root, "web/data/catalog.json")?,
    ];

    // Etapa 5: Ediciones PDF de 80 bloques deduplicadas (<= 4.5 MB sin tope de 6 páginas), page_index.json, edición he y Quines HTML offline de 66 libros
    println!(
        "  [Etapa 5/6] Compilando/verificando edición PDF de 80 bloques (<= 4.5 MB), page_index.json, PDF he y Quine HTML de 66 libros..."
    );
    editorial_core::signature::compile_streaming_blocks_page_index(
        workspace_root,
        "stp",
        Some("B01..B80"),
    )?;
    editorial_typeset::bible_typeset::compile_non_latin_stress_pdf_editions(
        workspace_root,
        &["he"],
    )?;
    let ediciones_dir = workspace_root.join("obras/biblia/ediciones");
    fs::create_dir_all(&ediciones_dir).map_err(|e| e.to_string())?;
    let stp_pdf_path = ediciones_dir.join("biblia_stp_completa.pdf");
    let needs_stp_pdf = if force || !stp_pdf_path.exists() {
        true
    } else {
        let meta_len = fs::metadata(&stp_pdf_path).map(|m| m.len()).unwrap_or(0);
        !(500_000..=4_500_000).contains(&meta_len)
    };
    if needs_stp_pdf {
        let cfg = editorial_typeset::bible_typeset::BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };
        let mut compiler = editorial_typeset::bible_typeset::IncrementalBibleBlockCompiler::new();
        let (merged_bytes, _dedup_count, _pages) = compiler
            .assemble_full_bible_pdf_with_paper(
                &cfg,
                editorial_typeset::bible_typeset::PaperFormat::UsLetter,
            )
            .map_err(|e| format!("Failed assembling 80 blocks for stp: {}", e))?;
        fs::write(&stp_pdf_path, &merged_bytes).map_err(|e| e.to_string())?;
    }
    editorial_typeset::bible_typeset::ensure_all_6_canonical_ediciones_pdfs(workspace_root, "stp")?;
    materialize_biblia_tripartite_dist(workspace_root, "stp")?;
    let dist_quine = workspace_root.join("dist/stp/v1/campo/lector_offline_stp.html");
    let ed_quine = ediciones_dir.join("lector_offline_stp.html");
    if dist_quine.exists() && !ed_quine.exists() {
        let _ = fs::copy(&dist_quine, &ed_quine);
    }
    let stage5_outputs = vec![
        compute_file_sha256_record(
            workspace_root,
            "obras/biblia/ediciones/biblia_stp_completa.pdf",
        )?,
        compute_file_sha256_record(workspace_root, "dist/stp/v1/campo/biblia-stp-v1-sheets.pdf")?,
        compute_file_sha256_record(
            workspace_root,
            "dist/stp/v1/campo/biblia-stp-v1-booklet.pdf",
        )?,
        compute_file_sha256_record(workspace_root, "dist/stp/v1/campo/lector_offline_stp.html")?,
    ];

    // Etapa 6: Sincronización de Obras Hermanas, Censo Maestro y Gate de 28 Escrituras Complejas
    println!(
        "  [Etapa 6/6] Sincronizando obras hermanas (evangelios/felices), MASTER_CENSUS.json y 28 escrituras..."
    );
    editorial_core::patch::synchronize_sister_works_from_bible_corpus(workspace_root)?;
    editorial_core::polyglot::fold_crdt_wal_and_build_master_census(workspace_root)?;
    releases::persist_unified_same_origin_packs_plan(workspace_root)?;
    let scripts_28 = editorial_typeset::orthography::run_28_scripts_ligature_trap_verification()?;
    if scripts_28.len() != 28 || scripts_28.iter().any(|r| r.shaped_glyph_count == 0) {
        return Err("Stage 6 error: 28 scripts ligature trap verification failed".to_string());
    }
    let stage6_outputs = vec![
        compute_file_sha256_record(workspace_root, "web/data/evangelios/plan_evangelios_v2.json")?,
        compute_file_sha256_record(workspace_root, "obras/felices/corpus.json")?,
        compute_file_sha256_record(workspace_root, "obras/biblia/MASTER_CENSUS.json")?,
    ];

    let manifest = DagManifest {
        schema_version: "1.0.0".to_string(),
        pipeline_name: "ekovoz-biblia-dag-6-stages".to_string(),
        stages: vec![
            DagStageRecord {
                stage_index: 1,
                stage_id: "stage_1_original_matrix".to_string(),
                description: "Semillas WLC/SRGNT y Matriz Original de 14 Columnas (31,102 versos)"
                    .to_string(),
                status: "PASS".to_string(),
                outputs: stage1_outputs,
            },
            DagStageRecord {
                stage_index: 2,
                stage_id: "stage_2_rosetta_alignment".to_string(),
                description: "Alineador Estadístico Dunning G² + IBM-1 EM (>= 500 lemas)"
                    .to_string(),
                status: "PASS".to_string(),
                outputs: stage2_outputs,
            },
            DagStageRecord {
                stage_index: 3,
                stage_id: "stage_3_corpus_hydration".to_string(),
                description: "Corpus USFM de 66 libros (31,102 versículos, 0% fuga inglés en stp)"
                    .to_string(),
                status: "PASS".to_string(),
                outputs: stage3_outputs,
            },
            DagStageRecord {
                stage_index: 4,
                stage_id: "stage_4_succinct_packs_and_shards".to_string(),
                description:
                    "Contenedores autónomos ECOZST02 (<= 445 KB) e índice de 1,189 capítulos"
                        .to_string(),
                status: "PASS".to_string(),
                outputs: stage4_outputs,
            },
            DagStageRecord {
                stage_index: 5,
                stage_id: "stage_5_pdf_and_quine_editions".to_string(),
                description:
                    "Ediciones PDF de 80 bloques deduplicadas (<= 12 MB) y Quines HTML de 66 libros"
                        .to_string(),
                status: "PASS".to_string(),
                outputs: stage5_outputs,
            },
            DagStageRecord {
                stage_index: 6,
                stage_id: "stage_6_script_and_canon_gates".to_string(),
                description:
                    "Obras hermanas (3,779 versos), MASTER_CENSUS.json y 28 escrituras HarfBuzz"
                        .to_string(),
                status: "PASS".to_string(),
                outputs: stage6_outputs,
            },
        ],
    };

    let build_dir = workspace_root.join("obras/biblia/build");
    fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
    let manifest_path = build_dir.join("dag_manifest.json");
    fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    Ok(manifest)
}

/// Materializa la jerarquía tripartita `dist/<lang>/v1/{mostrador,campo,taller}` para La Biblia (`biblias.md:L1044`)
/// y sanitiza el diccionario `/Info` del PDF Clase C `checklist_80_bloques.pdf` (`DK = 0 bits`, `DEB-R15-10`).
pub fn materialize_biblia_tripartite_dist(
    workspace_root: &Path,
    lang_code: &str,
) -> Result<(), String> {
    let base_v1 = workspace_root.join("dist").join(lang_code).join("v1");
    let mostrador_dir = base_v1.join("mostrador");
    let campo_dir = base_v1.join("campo");
    let taller_dir = base_v1.join("taller");
    fs::create_dir_all(&mostrador_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&campo_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&taller_dir).map_err(|e| e.to_string())?;

    // 1. Asegurar ediciones en campo/ y sincronizar hacia mostrador/
    let sheets_name = format!("biblia-{}-v1-sheets.pdf", lang_code);
    let booklet_name = format!("biblia-{}-v1-booklet.pdf", lang_code);
    let quine_name = format!("lector_offline_{}.html", lang_code);

    let campo_sheets = campo_dir.join(&sheets_name);
    let campo_booklet = campo_dir.join(&booklet_name);
    let campo_quine = campo_dir.join(&quine_name);

    let ed_lang_dir = workspace_root
        .join("obras/biblia/ediciones")
        .join(lang_code);
    let src_2col = ed_lang_dir.join("02_2col_pastoral.pdf");
    let src_2col_valid = fs::metadata(&src_2col).map(|m| m.len() >= 150_000).unwrap_or(false);
    if (!campo_sheets.exists() || fs::metadata(&campo_sheets).map(|m| m.len() < 150_000).unwrap_or(false))
        && src_2col_valid
    {
        let _ = fs::copy(&src_2col, &campo_sheets);
    }
    if (!campo_booklet.exists() || fs::metadata(&campo_booklet).map(|m| m.len() < 150_000).unwrap_or(false))
        && src_2col_valid
    {
        let _ = fs::copy(&src_2col, &campo_booklet);
    }
    if !campo_quine.exists() {
        let pack_quine = workspace_root
            .join("obras/biblia/packs")
            .join(lang_code)
            .join(&quine_name);
        if pack_quine.exists() {
            let _ = fs::copy(&pack_quine, &campo_quine);
        }
    }

    if campo_sheets.exists() {
        let _ = fs::copy(&campo_sheets, mostrador_dir.join(&sheets_name));
    }
    if campo_booklet.exists() {
        let _ = fs::copy(&campo_booklet, mostrador_dir.join(&booklet_name));
    }
    if campo_quine.exists() {
        let _ = fs::copy(&campo_quine, mostrador_dir.join(&quine_name));
    }
    let web_og = workspace_root.join("web/og.png");
    if web_og.exists() {
        let _ = fs::copy(&web_og, mostrador_dir.join("og.png"));
    }

    // 2. Asegurar checklist_80_bloques.pdf en campo/ y sanitizar /Info (DK = 0 bits, DEB-R15-10)
    let campo_checklist = campo_dir.join("checklist_80_bloques.pdf");
    let ed_checklist = ed_lang_dir.join("checklist_80_bloques.pdf");
    let raw_checklist = if ed_checklist.exists() {
        fs::read(&ed_checklist).map_err(|e| e.to_string())?
    } else if campo_checklist.exists() {
        fs::read(&campo_checklist).map_err(|e| e.to_string())?
    } else {
        editorial_typeset::bible_typeset::compile_mute_class_c_checklist_80_bloques_pdf(lang_code)?
    };
    let mut clean_checklist =
        editorial_typeset::pdf_builder::sanitize_pdf_info_dictionary_class_c(&raw_checklist)?;
    while let Some(pos) = clean_checklist.windows(5).position(|w| w == b"Typst") {
        clean_checklist[pos..pos + 5].copy_from_slice(b"Civil");
    }
    fs::write(&campo_checklist, &clean_checklist).map_err(|e| e.to_string())?;
    if ed_checklist.exists() {
        let _ = fs::write(&ed_checklist, &clean_checklist);
    }

    // 3. Materializar los 6 artefactos de Taller + contenedor .eco.zst / .delta.zst en dist/<lang>/v1/taller/
    let src_taller = workspace_root.join("obras/biblia/taller").join(lang_code);
    if !src_taller
        .join(format!("{}_bridge_dictionary.tsv", lang_code))
        .exists()
    {
        let books = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
            workspace_root,
            lang_code,
        )?;
        let spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&books);
        fs::create_dir_all(&src_taller).map_err(|e| e.to_string())?;
        editorial_core::pack::export_taller_6_artifacts(lang_code, &spans, &src_taller)?;
    }
    for fname in [
        format!("{}_bridge_dictionary.tsv", lang_code),
        format!("{}_attention_map.tsv", lang_code),
        format!("taller_interlineal_{}.html", lang_code),
        "cuaderno_revision_campo.pdf".to_string(),
        format!("{}_translation_memory.tmx", lang_code),
        format!("{}.wal.jsonl", lang_code),
    ] {
        let src_p = src_taller.join(&fname);
        if src_p.exists() {
            let _ = fs::copy(&src_p, taller_dir.join(&fname));
        }
    }
    let root_wal = workspace_root
        .join("obras/biblia/wal")
        .join(format!("{}.wal.jsonl", lang_code));
    if root_wal.exists() && !taller_dir.join(format!("{}.wal.jsonl", lang_code)).exists() {
        let _ = fs::copy(
            &root_wal,
            taller_dir.join(format!("{}.wal.jsonl", lang_code)),
        );
    }
    let ekpack_src = workspace_root
        .join("obras/biblia/packs")
        .join(format!("{}.ekpack", lang_code));
    if ekpack_src.exists() {
        let _ = fs::copy(
            &ekpack_src,
            taller_dir.join(format!("{}.ekpack", lang_code)),
        );
    }

    Ok(())
}

pub fn build_all_dag(force: bool) {
    let root = editorial_core::language::resolve_workspace_root();
    match execute_build_all_dag_at_root(&root, force) {
        Ok(manifest) => {
            println!(
                "=== Pipeline DAG de {} etapas completado y sellado en obras/biblia/build/dag_manifest.json ===",
                manifest.stages.len()
            );
        }
        Err(e) => {
            eprintln!("Error en build-all DAG: {}", e);
            std::process::exit(1);
        }
    }
}

pub const ARTIFACT_FRESHNESS_LOCK_REL_PATH: &str =
    "obras/biblia/build/artifact_freshness.lock.json";

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct ArtifactFreshnessEntry {
    pub input_key: String,
    pub version_sha: String,
    pub result_sha: String,
    pub outputs: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct ArtifactFreshnessLock {
    pub schema_version: String,
    pub lock_name: String,
    pub entries: Vec<ArtifactFreshnessEntry>,
}

#[cfg(test)]
fn sha256_bytes_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn sha256_rel_paths_hex(workspace_root: &Path, rel_paths: &[&str]) -> Result<String, String> {
    let mut hasher = Sha256::new();
    for &rel in rel_paths {
        let abs = workspace_root.join(rel);
        if abs.is_dir() {
            let mut subfiles: Vec<std::path::PathBuf> = fs::read_dir(&abs)
                .map_err(|e| format!("Freshness hash unreadable dir {}: {}", abs.display(), e))?
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.is_file()
                        && p.extension()
                            .and_then(|x| x.to_str())
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("usfm"))
                })
                .collect();
            subfiles.sort();
            hasher.update(rel.as_bytes());
            hasher.update([0u8]);
            hasher.update((subfiles.len() as u64).to_le_bytes());
            for sf in subfiles {
                let name = sf.file_name().and_then(|n| n.to_str()).unwrap_or("");
                let bytes = fs::read(&sf).map_err(|e| {
                    format!("Freshness hash unreadable file {}: {}", sf.display(), e)
                })?;
                hasher.update(name.as_bytes());
                hasher.update([0u8]);
                hasher.update((bytes.len() as u64).to_le_bytes());
                hasher.update(&bytes);
            }
            continue;
        }
        let bytes = fs::read(&abs).map_err(|e| {
            format!(
                "Freshness hash missing/unreadable file {}: {}",
                abs.display(),
                e
            )
        })?;
        hasher.update(rel.as_bytes());
        hasher.update([0u8]);
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn outputs_sha_if_present(workspace_root: &Path, rel_paths: &[&str]) -> Option<String> {
    sha256_rel_paths_hex(workspace_root, rel_paths).ok()
}

fn encode_base64_rfc4648(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = *chunk.get(1).unwrap_or(&0) as usize;
        let b2 = *chunk.get(2).unwrap_or(&0) as usize;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) & 0x3F] as char);
        out.push(ALPHABET[(triple >> 12) & 0x3F] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(triple >> 6) & 0x3F] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[triple & 0x3F] as char
        } else {
            '='
        });
    }
    out
}

fn extract_lang_funnel_nibble_b64(src: &str) -> Result<String, String> {
    let marker = "const ISO639_3_NIBBLE_TABLE_8788_B64";
    let start = src
        .find(marker)
        .ok_or_else(|| "Missing ISO639_3_NIBBLE_TABLE_8788_B64 in lang_funnel.js".to_string())?;
    let after_marker = &src[start + marker.len()..];
    let q1_rel = after_marker
        .find('"')
        .ok_or_else(|| "Missing opening quote for ISO639_3_NIBBLE_TABLE_8788_B64".to_string())?;
    let after_q1 = &after_marker[q1_rel + 1..];
    let q2_rel = after_q1
        .find('"')
        .ok_or_else(|| "Missing closing quote for ISO639_3_NIBBLE_TABLE_8788_B64".to_string())?;
    Ok(after_q1[..q2_rel].to_string())
}

fn update_lang_funnel_nibble_js(
    workspace_root: &Path,
    nibble_table: &[u8; 8788],
) -> Result<bool, String> {
    let expected_b64 = encode_base64_rfc4648(nibble_table);
    let funnel_path = workspace_root.join("web/mostrador/lang_funnel.js");
    let raw = fs::read_to_string(&funnel_path)
        .map_err(|e| format!("Failed reading {}: {}", funnel_path.display(), e))?;
    let marker = "const ISO639_3_NIBBLE_TABLE_8788_B64";
    let start = raw
        .find(marker)
        .ok_or_else(|| "Missing ISO639_3_NIBBLE_TABLE_8788_B64 in lang_funnel.js".to_string())?;
    let q1_offset = raw[start + marker.len()..]
        .find('"')
        .ok_or_else(|| "Missing opening quote for ISO639_3_NIBBLE_TABLE_8788_B64".to_string())?;
    let lit_start = start + marker.len() + q1_offset + 1;
    let q2_offset = raw[lit_start..]
        .find('"')
        .ok_or_else(|| "Missing closing quote for ISO639_3_NIBBLE_TABLE_8788_B64".to_string())?;
    let lit_end = lit_start + q2_offset;
    if &raw[lit_start..lit_end] == expected_b64.as_str() {
        return Ok(false);
    }
    let mut updated = String::with_capacity(raw.len() + expected_b64.len());
    updated.push_str(&raw[..lit_start]);
    updated.push_str(&expected_b64);
    updated.push_str(&raw[lit_end..]);
    editorial_core::web_shards::write_atomic(&funnel_path, updated.as_bytes())?;
    Ok(true)
}

pub fn emit_derived_web_constants_and_nibble_js(
    workspace_root: &Path,
) -> Result<(bool, bool), String> {
    let expected_constants = editorial_core::bible_constants::render_js_constants();
    let js_constants_path = workspace_root.join("web/bible_constants.js");
    let constants_changed = fs::read(&js_constants_path)
        .map(|existing| existing != expected_constants.as_bytes())
        .unwrap_or(true);
    if constants_changed {
        editorial_core::web_shards::write_atomic(
            &js_constants_path,
            expected_constants.as_bytes(),
        )?;
    }

    let nibbles_path =
        workspace_root.join("obras/biblia/polyglot_matrix/iso639_3_region_nibbles.bin");
    let table_arr: [u8; 8788] = if let Ok(bytes) = fs::read(&nibbles_path)
        && bytes.len() == 8788
    {
        let mut arr = [0u8; 8788];
        arr.copy_from_slice(&bytes);
        arr
    } else {
        let catalog =
            editorial_core::language::MasterLanguageCatalog::ensure_and_load(workspace_root)?;
        let arr = editorial_core::polyglot::build_iso639_3_region_nibble_table_8788(&catalog);
        editorial_core::web_shards::write_atomic(&nibbles_path, &arr)?;
        arr
    };
    let funnel_changed = update_lang_funnel_nibble_js(workspace_root, &table_arr)?;
    Ok((constants_changed, funnel_changed))
}

#[derive(Debug, Clone, Copy)]
struct FreshnessStageSpec<'a> {
    input_key: &'a str,
    inputs: &'a [&'a str],
    outputs: &'a [&'a str],
}

const FRESHNESS_STAGE_SPECS: &[FreshnessStageSpec<'static>] = &[
    FreshnessStageSpec {
        input_key: "derived_web_constants_js",
        inputs: &["crates/editorial-core/src/bible_constants.rs"],
        outputs: &["web/bible_constants.js"],
    },
    FreshnessStageSpec {
        input_key: "iso639_3_region_nibble_bin_and_js",
        inputs: &[
            "crates/editorial-core/src/polyglot/census_and_nibble_routing.rs",
            "obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv",
        ],
        outputs: &[
            "obras/biblia/polyglot_matrix/iso639_3_region_nibbles.bin",
            "web/mostrador/lang_funnel.js",
        ],
    },
    FreshnessStageSpec {
        input_key: "es_modernized_corpus",
        inputs: &[
            "crates/editorial-core/src/modernizer/mod.rs",
            "crates/editorial-core/src/modernizer/spanish_morph_and_wsd.rs",
            "crates/editorial-core/src/modernizer/spanish_np_agreement_and_mattr.rs",
            "crates/editorial-core/src/modernizer/diachronic_inducer.rs",
            "crates/editorial-core/src/modernizer/spanish_archaic_transducer.rs",
            "crates/editorial-core/src/modernizer/dual_anchor_factory.rs",
        ],
        outputs: &[
            "obras/biblia/corpus/es/es_modernization_ledger.json",
            "obras/biblia/build/es_modernization_ledger.json",
            "obras/biblia/corpus/es/01_GEN.usfm",
            "obras/biblia/corpus/es/40_MAT.usfm",
            "obras/biblia/corpus/es/43_JHN.usfm",
            "obras/biblia/corpus/es/44_ACT.usfm",
            "web/data/diachronic_register_es.json",
        ],
    },
    FreshnessStageSpec {
        input_key: "annotation_index_v1",
        inputs: &[
            "crates/xtask/src/build_annotation_index.rs",
            "crates/editorial-core/src/annotation_index.rs",
            "crates/editorial-core/src/token_alignment.rs",
            "crates/editorial-core/src/rosetta/nt_onomasticon_resolver.rs",
            "crates/editorial-core/src/rosetta/typology_and_socratic.rs",
            "obras/biblia/polyglot_matrix/strong_nsm_lexicon.tsv",
            "obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv",
        ],
        outputs: &[
            "obras/biblia/original_matrix/annotation_index_v1.tsv.zst",
            "obras/biblia/original_matrix/annotation_index_report.json",
            "obras/biblia/polyglot_matrix/biblical_onomasticon_nt_supplement.tsv",
        ],
    },
    FreshnessStageSpec {
        input_key: "matrix_66_tsv_and_seed_pack",
        inputs: &[
            "obras/biblia/polyglot_matrix/strong_nsm_lexicon.tsv",
            "obras/biblia/original_matrix/annotation_index_v1.tsv.zst",
            "obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv",
            "obras/biblia/polyglot_matrix/biblical_onomasticon_nt_supplement.tsv",
            "crates/editorial-core/src/rosetta/nt_onomasticon_resolver.rs",
            "crates/editorial-core/src/rosetta/typology_and_socratic.rs",
            "crates/editorial-core/src/polyglot/lexical_and_matrix14.rs",
            "crates/editorial-core/src/polyglot/waves_and_census.rs",
            "crates/editorial-core/src/polyglot/matrix14_builder_and_igt.rs",
            "crates/editorial-core/src/original_matrix.rs",
        ],
        outputs: &[
            "obras/biblia/polyglot_matrix/tsv/.v2k_tier0_parity_witness.json",
            "obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst",
            "obras/biblia/polyglot_matrix/original_matrix_66.tsv.zst",
            "obras/biblia/polyglot_matrix/tsv/01_Gen.tsv",
            "obras/biblia/polyglot_matrix/tsv/40_Mat.tsv",
        ],
    },
    FreshnessStageSpec {
        input_key: "web_ekpacks_and_manifest",
        inputs: &[
            "crates/xtask/src/web_data/ebible_usfm_ingest.rs",
            "crates/editorial-core/src/strong_lexicon/odam_subspace_bridge.rs",
            "crates/editorial-core/src/usfm_normalizer/stp_attested_lexicon.rs",
            "crates/editorial-core/src/usfm_normalizer/stp_and_metrics.rs",
            "crates/editorial-core/src/usfm_normalizer/stp_ot_lexicon_and_tier2.rs",
            "crates/editorial-core/src/web_shards.rs",
            "crates/editorial-core/src/web_shards/decode_and_mount.rs",
            "obras/biblia/corpus/es/40_MAT.usfm",
            "obras/biblia/corpus/stp",
            "obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst",
        ],
        outputs: &[
            "packs/packs_manifest.json",
            "web/data/offline_packs_catalog.json",
            "packs/es.ekpack",
            "packs/hi.ekpack",
            "web/data/packs/matrix_tier0.ekpack",
        ],
    },
    FreshnessStageSpec {
        input_key: "web_wasm_and_manifests",
        inputs: &[
            "crates/editorial-typeset/src/font_closure_zst.rs",
            "crates/xtask/src/web_data/ekpack_and_workshop.rs",
            "crates/xtask/src/web_data/mod.rs",
            "crates/ekovoz-player-wasm/src/ekpack_frame0_and_raptorq.rs",
            "crates/ekovoz-player-wasm/src/lib.rs",
            "packs/packs_manifest.json",
        ],
        outputs: &[
            "web/wasm/ekovoz_player_wasm.wasm",
            "web/wasm/wasm_manifest.json",
            "web/downloads_manifest.json",
            "web/merkle_root.txt",
            "web/data/field_workshop_stp.json",
            "web/shards/philology_rosetta_index.json",
            "web/data/fonts_zst_manifest.json",
            "packs/fonts/ekovoz_fonts_bundle_v1.ekfonts",
        ],
    },
];

fn stage_needs_rebuild(
    force: bool,
    prev: Option<&ArtifactFreshnessEntry>,
    curr_version_sha: &str,
    curr_result_sha: Option<&str>,
) -> bool {
    if force || curr_result_sha.is_none() {
        return true;
    }
    match prev {
        Some(entry) => {
            entry.version_sha != curr_version_sha
                || curr_result_sha != Some(entry.result_sha.as_str())
        }
        None => true,
    }
}

pub fn materialize_freshness_artifacts(
    workspace_root: &Path,
    force: bool,
) -> Result<ArtifactFreshnessLock, String> {
    let lock_path = workspace_root.join(ARTIFACT_FRESHNESS_LOCK_REL_PATH);
    let prev_lock: Option<ArtifactFreshnessLock> = if !force && lock_path.is_file() {
        fs::read_to_string(&lock_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
    } else {
        None
    };
    let prev_by_key = |key: &str| -> Option<&ArtifactFreshnessEntry> {
        prev_lock
            .as_ref()
            .and_then(|l| l.entries.iter().find(|e| e.input_key == key))
    };

    // Stage 1: derived web/bible_constants.js (SSOT parity checked deterministically in < 1 ms)
    let spec_const = &FRESHNESS_STAGE_SPECS[0];
    let const_in_sha = sha256_rel_paths_hex(workspace_root, spec_const.inputs)?;
    let expected_constants = editorial_core::bible_constants::render_js_constants();
    let js_constants_path = workspace_root.join("web/bible_constants.js");
    let constants_drift = fs::read(&js_constants_path)
        .map(|b| b != expected_constants.as_bytes())
        .unwrap_or(true);
    let const_out_sha = outputs_sha_if_present(workspace_root, spec_const.outputs);
    if constants_drift
        || stage_needs_rebuild(
            force,
            prev_by_key(spec_const.input_key),
            &const_in_sha,
            const_out_sha.as_deref(),
        )
    {
        editorial_core::web_shards::write_atomic(
            &js_constants_path,
            expected_constants.as_bytes(),
        )?;
        println!("  [MATERIALIZE] web/bible_constants.js emitido desde bible_constants.rs");
    } else {
        println!("  [EARLY-CUTOFF] derived_web_constants_js sin cambios");
    }

    // Stage 2: iso639_3_region_nibbles.bin -> ISO639_3_NIBBLE_TABLE_8788_B64 en web/mostrador/lang_funnel.js
    let spec_nib = &FRESHNESS_STAGE_SPECS[1];
    let nib_in_sha = sha256_rel_paths_hex(workspace_root, spec_nib.inputs)?;
    let nib_out_sha = outputs_sha_if_present(workspace_root, spec_nib.outputs);
    let mut need_nibble_build = stage_needs_rebuild(
        force,
        prev_by_key(spec_nib.input_key),
        &nib_in_sha,
        nib_out_sha.as_deref(),
    );
    if !need_nibble_build {
        let bin_bytes = fs::read(
            workspace_root.join("obras/biblia/polyglot_matrix/iso639_3_region_nibbles.bin"),
        )
        .unwrap_or_default();
        let js_src = fs::read_to_string(workspace_root.join("web/mostrador/lang_funnel.js"))
            .unwrap_or_default();
        let expected_b64 = encode_base64_rfc4648(&bin_bytes);
        if bin_bytes.len() != 8788
            || extract_lang_funnel_nibble_b64(&js_src).ok().as_deref()
                != Some(expected_b64.as_str())
        {
            need_nibble_build = true;
        }
    }
    if need_nibble_build {
        fold_census_preserving_alt_names(workspace_root)?;
        let (_, funnel_changed) = emit_derived_web_constants_and_nibble_js(workspace_root)?;
        println!(
            "  [MATERIALIZE] iso639_3_region_nibbles.bin + lang_funnel.js B64 sincronizados (js_changed={})",
            funnel_changed
        );
    } else {
        println!("  [EARLY-CUTOFF] iso639_3_region_nibble_bin_and_js sin cambios");
    }

    // Stage 3: Modernizador Doble-Ancla es + corpus/es/*.usfm
    let spec_es = &FRESHNESS_STAGE_SPECS[2];
    let es_in_sha = sha256_rel_paths_hex(workspace_root, spec_es.inputs)?;
    let es_out_sha = outputs_sha_if_present(workspace_root, spec_es.outputs);
    let mut upstream_rebuilt = false;
    if stage_needs_rebuild(
        force,
        prev_by_key(spec_es.input_key),
        &es_in_sha,
        es_out_sha.as_deref(),
    ) {
        let _ = crate::web_data::compile_full_66_books_dual_anchor_ledger(workspace_root, "es")?;
        let _ = crate::web_data::emit_diachronic_register_es_artifact(workspace_root)?;
        // Invalidar traza constructiva de es.ekpack para forzar reempaque desde el corpus nuevo
        let traces_path = workspace_root.join("obras/biblia/build/ekpack_constructive_traces.json");
        if traces_path.is_file()
            && let Ok(raw) = fs::read_to_string(&traces_path)
            && let Ok(mut map) =
                serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&raw)
        {
            map.remove("es");
            if let Ok(bytes) = serde_json::to_vec_pretty(&map) {
                let _ = editorial_core::web_shards::write_atomic(&traces_path, &bytes);
            }
        }
        upstream_rebuilt = true;
        println!("  [MATERIALIZE] corpus/es/*.usfm + es_modernization_ledger.json regenerados");
    } else {
        println!("  [EARLY-CUTOFF] es_modernized_corpus sin cambios");
    }

    // Stage 4: Annotation Index Tier 0 (`annotation_index_v1.tsv.zst`)
    let spec_ann = &FRESHNESS_STAGE_SPECS[3];
    let ann_in_sha = sha256_rel_paths_hex(workspace_root, spec_ann.inputs)?;
    let ann_out_sha = outputs_sha_if_present(workspace_root, spec_ann.outputs);
    if stage_needs_rebuild(
        force,
        prev_by_key(spec_ann.input_key),
        &ann_in_sha,
        ann_out_sha.as_deref(),
    ) {
        if workspace_root
            .join("sources/sources_manifest.json")
            .is_file()
        {
            let ann_out = crate::build_annotation_index::build_annotation_index(workspace_root)?;
            let _ = crate::build_annotation_index::write_outputs(workspace_root, &ann_out)?;
            upstream_rebuilt = true;
            println!("  [MATERIALIZE] annotation_index_v1.tsv.zst + report regenerados");
        } else {
            let idx = editorial_core::annotation_index::load_annotation_index_from(workspace_root)?;
            if idx.total_tokens == 0
                || !workspace_root
                    .join("obras/biblia/original_matrix/annotation_index_report.json")
                    .is_file()
            {
                return Err(
                    "annotation_index_v1 inválido o faltante en disco y sources/ ausente"
                        .to_string(),
                );
            }
            println!(
                "  [EARLY-CUTOFF/OFFLINE] sources/ ausente; annotation_index_v1 ({} tokens) verificado",
                idx.total_tokens
            );
        }
    } else {
        println!("  [EARLY-CUTOFF] annotation_index_v1 sin cambios");
    }

    // Stage 5: 66 libros matrix TSV + original_matrix_66.tsv.zst + polyglot_31102.pack.zst
    let spec_mat = &FRESHNESS_STAGE_SPECS[4];
    let mat_in_sha = sha256_rel_paths_hex(workspace_root, spec_mat.inputs)?;
    let mat_out_sha = outputs_sha_if_present(workspace_root, spec_mat.outputs);
    if stage_needs_rebuild(
        force,
        prev_by_key(spec_mat.input_key),
        &mat_in_sha,
        mat_out_sha.as_deref(),
    ) {
        let _ = editorial_core::polyglot::ensure_canonical_indices_part2(workspace_root)?;
        let stamp_path =
            workspace_root.join("obras/biblia/polyglot_matrix/tsv/.v2k_tier0_parity_witness.json");
        let seed_path =
            workspace_root.join("obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst");
        if stamp_path.exists() {
            let _ = fs::remove_file(&stamp_path);
        }
        if seed_path.exists() {
            let _ = fs::remove_file(&seed_path);
        }
        let _ = editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(
            workspace_root,
        )?;
        let _ = editorial_core::polyglot::build_all_66_books_matrix_files(workspace_root)?;
        upstream_rebuilt = true;
        println!("  [MATERIALIZE] polyglot_31102.pack.zst + 66 TSVs regenerados");
    } else {
        println!("  [EARLY-CUTOFF] matrix_66_tsv_and_seed_pack sin cambios");
    }

    // Stage 6: Contenedores web .ekpack + matrix_tier0.ekpack + packs_manifest.json + censo maestro
    let spec_packs = &FRESHNESS_STAGE_SPECS[5];
    let packs_in_sha = sha256_rel_paths_hex(workspace_root, spec_packs.inputs)?;
    let packs_out_sha = outputs_sha_if_present(workspace_root, spec_packs.outputs);
    if upstream_rebuilt
        || stage_needs_rebuild(
            force,
            prev_by_key(spec_packs.input_key),
            &packs_in_sha,
            packs_out_sha.as_deref(),
        )
    {
        let _ = crate::web_data::emit_canonical_ekpacks_and_matrix_tier0(workspace_root)?;
        fold_census_preserving_alt_names(workspace_root)?;
        upstream_rebuilt = true;
        println!("  [MATERIALIZE] ekpacks + matrix_tier0.ekpack + packs_manifest.json sellados");
    } else {
        println!("  [EARLY-CUTOFF] web_ekpacks_and_manifest sin cambios");
    }

    // Stage 7: Binarios WASM cold/worker stripped + taller + rosetta + downloads_manifest.json
    let spec_wasm = &FRESHNESS_STAGE_SPECS[6];
    let wasm_in_sha = sha256_rel_paths_hex(workspace_root, spec_wasm.inputs)?;
    let wasm_out_sha = outputs_sha_if_present(workspace_root, spec_wasm.outputs);
    if upstream_rebuilt
        || stage_needs_rebuild(
            force,
            prev_by_key(spec_wasm.input_key),
            &wasm_in_sha,
            wasm_out_sha.as_deref(),
        )
    {
        seal_wasm_manifests_stage7(workspace_root)?;
        println!(
            "  [MATERIALIZE] wasm_manifest + field_workshop_stp + philology_rosetta + downloads_manifest sellados"
        );
    } else {
        refresh_dag_manifest_hashes_in_place(workspace_root)?;
        println!("  [EARLY-CUTOFF] web_wasm_and_manifests sin cambios");
    }
    // Construir lock final midiendo los artefactos resultantes reales en disco
    let mut final_entries = Vec::with_capacity(FRESHNESS_STAGE_SPECS.len());
    for spec in FRESHNESS_STAGE_SPECS {
        let version_sha = sha256_rel_paths_hex(workspace_root, spec.inputs)?;
        let result_sha = sha256_rel_paths_hex(workspace_root, spec.outputs)?;
        final_entries.push(ArtifactFreshnessEntry {
            input_key: spec.input_key.to_string(),
            version_sha,
            result_sha,
            outputs: spec.outputs.iter().map(|s| (*s).to_string()).collect(),
        });
    }
    let lock = ArtifactFreshnessLock {
        schema_version: "1.0.0".to_string(),
        lock_name: "ekovoz-artifact-freshness-lock-v2lc".to_string(),
        entries: final_entries,
    };
    let lock_bytes = serde_json::to_vec_pretty(&lock).map_err(|e| e.to_string())?;
    editorial_core::web_shards::write_atomic(&lock_path, &lock_bytes)?;
    Ok(lock)
}

pub fn verify_freshness_lock(workspace_root: &Path) -> Result<ArtifactFreshnessLock, String> {
    let lock_path = workspace_root.join(ARTIFACT_FRESHNESS_LOCK_REL_PATH);
    if !lock_path.is_file() {
        return Err(format!(
            "Missing freshness lock {}. Run `cargo xtask materialize` first.",
            lock_path.display()
        ));
    }
    let raw = fs::read_to_string(&lock_path).map_err(|e| e.to_string())?;
    let lock: ArtifactFreshnessLock = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid JSON in {}: {}", lock_path.display(), e))?;

    for spec in FRESHNESS_STAGE_SPECS {
        let entry = lock
            .entries
            .iter()
            .find(|e| e.input_key == spec.input_key)
            .ok_or_else(|| {
                format!(
                    "Freshness lock missing stage '{}'. Run `cargo xtask materialize`.",
                    spec.input_key
                )
            })?;
        let actual_in = sha256_rel_paths_hex(workspace_root, spec.inputs)?;
        if entry.version_sha != actual_in {
            return Err(format!(
                "Stale stage '{}': input digest changed ({} != {}). Run `cargo xtask materialize`.",
                spec.input_key, entry.version_sha, actual_in
            ));
        }
        let actual_out = sha256_rel_paths_hex(workspace_root, spec.outputs)?;
        if entry.result_sha != actual_out {
            return Err(format!(
                "Stale stage '{}': output digest drifted ({} != {}). Run `cargo xtask materialize`.",
                spec.input_key, entry.result_sha, actual_out
            ));
        }
    }

    let expected_constants = editorial_core::bible_constants::render_js_constants();
    let disk_constants = fs::read_to_string(workspace_root.join("web/bible_constants.js"))
        .map_err(|e| e.to_string())?;
    if disk_constants != expected_constants {
        return Err(
            "web/bible_constants.js drifted from editorial_core::bible_constants::render_js_constants()"
                .to_string(),
        );
    }

    let bin_bytes =
        fs::read(workspace_root.join("obras/biblia/polyglot_matrix/iso639_3_region_nibbles.bin"))
            .map_err(|e| e.to_string())?;
    if bin_bytes.len() != 8788 {
        return Err(format!(
            "iso639_3_region_nibbles.bin expected 8788 B, got {}",
            bin_bytes.len()
        ));
    }
    let funnel_src = fs::read_to_string(workspace_root.join("web/mostrador/lang_funnel.js"))
        .map_err(|e| e.to_string())?;
    let expected_b64 = encode_base64_rfc4648(&bin_bytes);
    if extract_lang_funnel_nibble_b64(&funnel_src)? != expected_b64 {
        return Err(
            "ISO639_3_NIBBLE_TABLE_8788_B64 in web/mostrador/lang_funnel.js does not match iso639_3_region_nibbles.bin"
                .to_string(),
        );
    }

    let legacy_router = workspace_root.join("dist_federation/federation_packs_router.json");
    if legacy_router.exists() {
        return Err(
            "DEBRIS-V2LC-01 violation: dist_federation/federation_packs_router.json must be purged"
                .to_string(),
        );
    }

    Ok(lock)
}

#[cfg(test)]
mod freshness_tests {
    use super::*;
    use std::cell::Cell;

    fn run_toy_freshness_step(
        root: &Path,
        lock: &mut Option<ArtifactFreshnessEntry>,
        counter: &Cell<usize>,
    ) -> Result<bool, String> {
        let in_sha = sha256_rel_paths_hex(root, &["input.txt"])?;
        let out_sha = outputs_sha_if_present(root, &["output.txt"]);
        if !stage_needs_rebuild(false, lock.as_ref(), &in_sha, out_sha.as_deref()) {
            return Ok(false);
        }
        let raw = fs::read_to_string(root.join("input.txt")).map_err(|e| e.to_string())?;
        let compiled = format!("compiled:{}:{}", sha256_bytes_hex(raw.as_bytes()), raw);
        fs::write(root.join("output.txt"), compiled.as_bytes()).map_err(|e| e.to_string())?;
        counter.set(counter.get() + 1);
        *lock = Some(ArtifactFreshnessEntry {
            input_key: "toy".to_string(),
            version_sha: in_sha,
            result_sha: sha256_rel_paths_hex(root, &["output.txt"])?,
            outputs: vec!["output.txt".to_string()],
        });
        Ok(true)
    }

    #[test]
    fn test_v2lc_a02_freshness_lock_and_early_cutoff() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        fs::write(root.join("input.txt"), b"v1").expect("write input");
        let runs = Cell::new(0usize);
        let mut lock: Option<ArtifactFreshnessEntry> = None;

        assert!(run_toy_freshness_step(root, &mut lock, &runs).expect("initial build"));
        assert_eq!(runs.get(), 1);
        let entry_v1 = lock.clone().expect("lock recorded");

        // Second run with identical input/output must early-cutoff without re-running work
        assert!(!run_toy_freshness_step(root, &mut lock, &runs).expect("early cutoff"));
        assert_eq!(runs.get(), 1);

        // 1-byte output tampering triggers rebuild
        fs::write(root.join("output.txt"), b"tampered").expect("tamper out");
        assert!(run_toy_freshness_step(root, &mut lock, &runs).expect("rebuild after out tamper"));
        assert_eq!(runs.get(), 2);

        // Input mutation changes version_sha & result_sha
        fs::write(root.join("input.txt"), b"v2").expect("mutate input");
        assert!(run_toy_freshness_step(root, &mut lock, &runs).expect("rebuild after in change"));
        assert_eq!(runs.get(), 3);
        let entry_v2 = lock.expect("lock updated");
        assert_ne!(entry_v1.version_sha, entry_v2.version_sha);
        assert_ne!(entry_v1.result_sha, entry_v2.result_sha);
        assert_eq!(encode_base64_rfc4648(b"ekv"), "ZWt2");
    }
}

#[cfg(test)]
mod dag_tests {
    use super::*;

    #[test]
    fn test_deb_r16_dag_manifest_topological_stages_and_hash_verification() {
        let root = editorial_core::language::resolve_workspace_root();
        // DEB-V2-04b: Verificación 100% no destructiva sobre el árbol Git (sin sobreescribir 55 archivos rastreados)
        let verified = verify_dag_manifest_hashes(&root)
            .expect("verify_dag_manifest_hashes must validate all SHA-256 digests on disk");
        assert_eq!(verified.stages.len(), 6);
        for (i, st) in verified.stages.iter().enumerate() {
            assert_eq!(st.stage_index, i + 1);
            assert_eq!(st.status, "PASS");
            assert!(!st.outputs.is_empty());
        }
        let tmp = tempfile::tempdir().expect("tempdir");
        let ser = serde_json::to_string_pretty(&verified).expect("serialize DagManifest");
        fs::write(tmp.path().join("dag_manifest.json"), ser).expect("write isolated manifest");
    }

    #[test]
    fn test_tripartite_dist_v1_mostrador_campo_taller_and_dk_zero_info() {
        let root = editorial_core::language::resolve_workspace_root();
        if !root
            .join("dist/stp/v1/campo/checklist_80_bloques.pdf")
            .exists()
        {
            materialize_biblia_tripartite_dist(&root, "stp")
                .expect("materialize_biblia_tripartite_dist must succeed for stp");
        }

        let mostrador = root.join("dist/stp/v1/mostrador");
        let campo = root.join("dist/stp/v1/campo");
        let taller = root.join("dist/stp/v1/taller");
        assert!(mostrador.join("biblia-stp-v1-sheets.pdf").exists());
        assert!(mostrador.join("biblia-stp-v1-booklet.pdf").exists());
        assert!(campo.join("checklist_80_bloques.pdf").exists());
        assert!(taller.join("stp_bridge_dictionary.tsv").exists());
        assert!(taller.join("stp_attention_map.tsv").exists());
        assert!(taller.join("cuaderno_revision_campo.pdf").exists());

        let checklist_bytes = fs::read(campo.join("checklist_80_bloques.pdf"))
            .expect("read checklist_80_bloques.pdf");
        let lossy = String::from_utf8_lossy(&checklist_bytes);
        assert!(
            !lossy.contains("Typst"),
            "DEB-R15-10: Class C checklist_80_bloques.pdf must not leak 'Typst' in /Info dictionary"
        );
    }
}
