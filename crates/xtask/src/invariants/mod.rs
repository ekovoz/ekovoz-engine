//! Sensores de Verdad Deterministas de Ekovoz (`D1-V2`, `D8-V2`, `@req[BIB-V2-03]`, `@req[BIB-V2-04]`).
//! Particionado por cohesión `LCOM4` (`costuras limpias ∂(C)=0`):
//! - `eight_locks`: Los 8 candados filológicos y físicos ($\mathcal{P}_1..\mathcal{P}_8$) con `Lock P8 MACULA` bietápico reparado.
//! - `tribunal_66`: Barrido paralelo `Rayon` sobre los `66` libros completos (`31,102` versículos en `< 50 ms`).
//! - `round_locks_a` / `round_locks_b`: Candados forenses acumulativos anti-debris y paridad de superficie.

use editorial_core::work::WorkMetadata;
use std::path::{Path, PathBuf};

pub mod eight_locks;
pub mod macula_bipartite_p8;
pub mod p8_dryer_lexicons;
pub mod round_locks_a;
pub mod round_locks_b;
pub mod round_locks_d;
pub mod script_and_entropy_gates;
pub mod soa_receipt_audit;
pub mod tribunal_66;
pub mod typology_catalog;

pub use eight_locks::{
    AuditScope, BibleEightLocksReport, CorporaAuditSummary, CorporaQuarantineEntry,
    VerseConstraintSoA, audit_all_published_ekpacks_soa, audit_usfm_corpus_verses_against_locks,
    contains_parenthetical_crossref_leak,
    cosmic_agent_patient_for_lang, count_internal_topological_holes_beta1, verify_all_8_bible_locks,
    verify_lock_p1_cardinality_and_license, verify_lock_p2_entropic_zscore,
    verify_lock_p2_zero_truncation_and_pda_quotes, verify_lock_p3_intergenerational_core_readability,
    verify_lock_p3_unicode_script_purity_uax24, verify_lock_p4_strong_onomasticon_and_realia,
    verify_lock_p5_scope_aware_anti_leak, verify_lock_p6_opentype_shaping_zero_notdef,
    verify_lock_p7_quotient_q31_sauvola_ink_density, verify_lock_p8_two_stage_agent_patient_macula,
    verify_lock_p8_two_stage_agent_patient_macula_for_lang,
};

#[cfg(test)]
pub use eight_locks::audit_corpora_batch_with_typological_quarantine;
pub use script_and_entropy_gates::{
    RegistryAuditInput, audit_corpora_batch_with_registry_metadata, is_scriptio_continua_script,
    iso15924_script_from_lang_fallback, verify_lock_p3_script_uax24_for_script,
};
pub use macula_bipartite_p8::{
    LanguageFamilyEntropyClass, P8BipartiteCorpusReceipt, SymmetricLexicalAnchor,
    audit_p8_bipartite_macula_66_books_rayon, audit_p8_multilingual_corpus_with_g2,
    compute_propositional_polarity_jespersen, induce_symmetric_lexical_anchors_g2,
    normalize_for_p8_match, verify_31_canonical_scripts_and_dk0_field_pdfs,
    verify_bipartite_agent_patient_stack_p8, verify_bipartite_agent_patient_stack_p8_for_lang,
    verify_family_calibrated_grapheme_morpheme_entropy,
};
pub use p8_dryer_lexicons::{
    DryerSubjectVerbOrder, DryerTypologyProfile, DryerVerbObjectOrder,
    active_transitive_verbs_for_lang, detect_dryer_layer1_case_signal, dryer_profile_for_lang,
    slice_has_curated_transitive_verb,
};
pub(crate) use round_locks_a::read_all_mostrador_js_bundle;
pub use round_locks_a::{
    verify_full_rust_backend_surface_parity,
    verify_lock_p9_7164_shards_jespersen_and_dawid_skene_quarantine,
    verify_lock_p10_anti_goodhart_substance_invariants,
    verify_lock_p10_round3_substance_anti_placeholder_audit,
    verify_lock_p10_round4_binding_constraints_and_non_latin_scripts_audit,
    verify_lock_p10_round5_rosetta_book_names_parafoveal_pdf_and_hebrew_rtl_audit,
    verify_lock_p10_round6_trimodal_typography_dropcap_and_zero_spurious_titles_audit,
    verify_lock_p10_round7_end_to_end_substance_and_zero_split_brain_audit,
    verify_lock_p10_round8_zero_toy_lexicons_full_igt_and_real_pericopes_audit,
    verify_lock_p10_round9_zero_verse_caps_mute_class_c_and_typst_workbook_audit,
    verify_lock_p10_round10_zero_padding_loops_full_word_igt_and_ram_rlz_audit,
    verify_lock_p10_round11_zero_combinatorial_lexicon_1nf_tsv_and_deflate_audit,
    verify_lock_p10_round12_bible_primary_portal_landscape_2col_bengali_and_parity_audit,
    verify_lock_p10_round13_apple_hig_ergos_zero_franken_dom_and_full_backend_surface_audit,
};
pub use round_locks_b::{
    round_locks_c, validate_cldf_concept_gloss_alignment,
    validate_cultural_gloss_line_not_generic_verb, validate_no_spanish_mutated_kar_in_stp_verse,
    validate_strong_entry_no_synthetic_gloss,
    verify_lock_p11_round13_authentic_strong_interlinear_and_corpus_truth,
    verify_lock_p23_round14_zipf_entropy_full31102_pdfs_and_metamorphic_derivative_audit,
    verify_lock_p24_round15_ncd_wayyiqtol_zero_katakana_and_pax_rlz_audit,
    verify_lock_p25_round16_zero_wildcard_synthesis_mattr_and_case_alignment_audit,
    verify_lock_p26_round17_stp_mat1_continuity_zero_pseudo_odam_and_vso_predicates_audit,
    verify_lock_p27_round18_morphological_precision_14col_matrix_audit,
    verify_lock_p27_round20_mostrador_data_layer_and_i18n_audit,
    verify_lock_p28_round19_source_projected_matrix_audit,
    verify_lock_p29_round22_four_tiers_chrf_celf250_and_gmis_audit,
    verify_lock_p30_v2e_zero_orphan_concepts_bicanonical_bold_and_traces_audit,
    verify_lock_p31_v2f_pilar1_matrix14_dual_anchor_catss_stp_and_bipartite_p8_audit,
};
pub use round_locks_d::verify_lock_p32_v2lh_onomastics_stp_abstention_and_offline_fonts_audit;
pub use tribunal_66::{
    Tribunal66BookReport, Tribunal66CorpusReport, audit_full_66_books_parallel_rayon,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvariantAuditReport {
    pub total_pdfs_inspected: usize,
    pub works_audited: usize,
    pub passed: bool,
}

/// Lee de forma unificada el código fuente de un módulo Rust tanto si reside en `foo.rs`
/// como si fue particionado por `LCOM4` en el directorio `foo/*.rs`.
pub fn read_rust_module_source(workspace_root: &Path, rel_rs_path: &str) -> Result<String, String> {
    let direct_path = workspace_root.join(rel_rs_path);
    let dir_stem = workspace_root.join(rel_rs_path.trim_end_matches(".rs"));
    let mut prod_combined = String::new();
    let mut test_combined = String::new();
    let mut found_any = false;

    let mut push_partitioned = |content: &str, is_test_file: bool| {
        if is_test_file {
            test_combined.push_str(content);
            test_combined.push('\n');
        } else if let Some((prod_part, test_part)) = content.split_once("#[cfg(test)]") {
            prod_combined.push_str(prod_part);
            prod_combined.push('\n');
            test_combined.push_str(test_part);
            test_combined.push('\n');
        } else {
            prod_combined.push_str(content);
            prod_combined.push('\n');
        }
    };

    if direct_path.is_file() {
        let content = std::fs::read_to_string(&direct_path)
            .map_err(|e| format!("Failed reading {}: {}", direct_path.display(), e))?;
        push_partitioned(&content, false);
        found_any = true;
    }

    if dir_stem.is_dir() {
        let mut files = Vec::new();
        collect_dir_rs_sorted(&dir_stem, &mut files)?;
        files.sort();
        for f in files {
            let content = std::fs::read_to_string(&f)
                .map_err(|e| format!("Failed reading {}: {}", f.display(), e))?;
            let fname = f.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let is_test = fname == "tests.rs" || fname.ends_with("_tests.rs");
            push_partitioned(&content, is_test);
            found_any = true;
        }
    } else if (rel_rs_path.ends_with("/lib.rs") || rel_rs_path.ends_with("/mod.rs"))
        && let Some(parent_dir) = direct_path.parent()
        && parent_dir.is_dir()
    {
        let mut files = Vec::new();
        collect_dir_rs_sorted(parent_dir, &mut files)?;
        files.sort();
        for f in files {
            if f == direct_path {
                continue;
            }
            let content = std::fs::read_to_string(&f)
                .map_err(|e| format!("Failed reading {}: {}", f.display(), e))?;
            let fname = f.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let is_test = fname == "tests.rs" || fname.ends_with("_tests.rs");
            push_partitioned(&content, is_test);
            found_any = true;
        }
    }

    if !found_any {
        return Err(format!(
            "Rust module source not found at {} nor directory {}",
            direct_path.display(),
            dir_stem.display()
        ));
    }

    if !test_combined.is_empty() {
        prod_combined.push_str("\n#[cfg(test)]\n");
        prod_combined.push_str(&test_combined);
    }

    Ok(prod_combined)
}

fn collect_dir_rs_sorted(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("Failed reading dir {}: {}", dir.display(), e))?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_dir_rs_sorted(&p, out)?;
        } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(p);
        }
    }
    Ok(())
}

/// Verifica de forma matemática y estructural las invariantes físicas de los PDFs generados para una obra dada.
pub fn verify_work_pdf_invariants(work: &WorkMetadata) -> Result<usize, String> {
    let mut verified_count = 0;

    if work.manifest.is_flow_work() {
        let root = editorial_core::language::resolve_workspace_root();
        for trans in &work.manifest.translations {
            if !trans.approved {
                continue;
            }
            let lang = &trans.lang;
            let base_dir = root.join("dist").join(lang).join("v1").join("campo");
            let sheets_path = base_dir.join(format!("{}-{}-v1-sheets.pdf", work.id, lang));
            let booklet_path = base_dir.join(format!("{}-{}-v1-booklet.pdf", work.id, lang));
            let checklist_path = base_dir.join("checklist_80_bloques.pdf");

            if !sheets_path.exists() || !booklet_path.exists() {
                continue;
            }

            let sheets_doc = lopdf::Document::load(&sheets_path)
                .map_err(|e| format!("Error al abrir {}: {}", sheets_path.display(), e))?;
            if sheets_doc.get_pages().is_empty() {
                return Err(format!(
                    "{} no contiene páginas válidas",
                    sheets_path.display()
                ));
            }

            let booklet_doc = lopdf::Document::load(&booklet_path)
                .map_err(|e| format!("Error al abrir {}: {}", booklet_path.display(), e))?;
            if booklet_doc.get_pages().is_empty() {
                return Err(format!(
                    "{} no contiene pliegos válidos",
                    booklet_path.display()
                ));
            }

            if checklist_path.exists() {
                let checklist_doc = lopdf::Document::load(&checklist_path)
                    .map_err(|e| format!("Error al abrir {}: {}", checklist_path.display(), e))?;
                if checklist_doc.get_pages().is_empty() {
                    return Err(format!(
                        "{} no contiene páginas válidas",
                        checklist_path.display()
                    ));
                }
                verified_count += 1;
            }

            verified_count += 2;
        }
        if verified_count == 0 && work.id == "biblia" {
            for rel_field in [
                "web/obras/biblia/campo/refugio_4_hojas.pdf",
                "web/obras/biblia/campo/checklist_80_bloques.pdf",
                "obras/biblia/campo/refugio_4_hojas.pdf",
                "obras/biblia/campo/checklist_80_bloques.pdf",
            ] {
                let p = root.join(rel_field);
                if p.exists() {
                    let doc = lopdf::Document::load(&p)
                        .map_err(|e| format!("Error al abrir {}: {}", p.display(), e))?;
                    if doc.get_pages().is_empty() {
                        return Err(format!("{} no contiene páginas válidas", p.display()));
                    }
                    verified_count += 1;
                }
            }
        }
        if verified_count == 0 {
            return Err(format!(
                "Obra de flujo '{}' no encontró PDFs físicos vigentes en dist/ ni campo/",
                work.id
            ));
        }
        return Ok(verified_count);
    }

    let expected_sheets = work.expected_sheets_pages();
    let expected_booklet = work.expected_booklet_spreads();
    let root = editorial_core::language::resolve_workspace_root();

    for trans in &work.manifest.translations {
        if !trans.approved {
            continue;
        }

        let lang = &trans.lang;
        let campo_dir = root.join("dist").join(lang).join("v1").join("campo");
        let mostrador_dir = root.join("dist").join(lang).join("v1").join("mostrador");
        let base_dir = if campo_dir
            .join(format!("{}-{}-v1-sheets.pdf", work.id, lang))
            .exists()
        {
            campo_dir
        } else {
            mostrador_dir
        };
        let sheets_path = base_dir.join(format!("{}-{}-v1-sheets.pdf", work.id, lang));
        let booklet_path = base_dir.join(format!("{}-{}-v1-booklet.pdf", work.id, lang));

        if !sheets_path.exists() {
            return Err(format!(
                "Falta PDF de hojas sueltas requerido: {}",
                sheets_path.display()
            ));
        }
        if !booklet_path.exists() {
            return Err(format!(
                "Falta PDF de cuadernillo requerido: {}",
                booklet_path.display()
            ));
        }

        let sheets_doc = lopdf::Document::load(&sheets_path)
            .map_err(|e| format!("Error al abrir {}: {}", sheets_path.display(), e))?;
        let sheets_pages = sheets_doc.get_pages().len();
        if sheets_pages != expected_sheets {
            return Err(format!(
                "Violación de Invariante de Páginas en {}: {} páginas encontradas, esperadas: {}",
                sheets_path.display(),
                sheets_pages,
                expected_sheets
            ));
        }

        let booklet_doc = lopdf::Document::load(&booklet_path)
            .map_err(|e| format!("Error al abrir {}: {}", booklet_path.display(), e))?;
        let booklet_pages = booklet_doc.get_pages().len();
        if booklet_pages != expected_booklet {
            return Err(format!(
                "Violación de Invariante de Pliegos en {}: {} pliegos encontrados, esperados: {}",
                booklet_path.display(),
                booklet_pages,
                expected_booklet
            ));
        }

        verified_count += 2;
    }

    Ok(verified_count)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockLifecycleStatus {
    Active,
    Superseded {
        superseded_by: &'static str,
        rationale: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockGovernanceEntry {
    pub lock_id: &'static str,
    pub status: LockLifecycleStatus,
}

/// Registro Soberano de Gobernanza de Candados (`D10-V2G`):
/// Sustituye parches ad-hoc por retiro trazable con `superseded_by` obligatorio.
pub struct ActiveLockRegistry;

impl ActiveLockRegistry {
    pub fn canonical_entries() -> Vec<LockGovernanceEntry> {
        vec![
            LockGovernanceEntry {
                lock_id: "LOCKS-P1-TO-P8-CORE",
                status: LockLifecycleStatus::Active,
            },
            LockGovernanceEntry {
                lock_id: "LOCK-P30-PHILOLOGICAL-PARITY",
                status: LockLifecycleStatus::Active,
            },
            LockGovernanceEntry {
                lock_id: "LOCK-V2G-SAME-ORIGIN-PACKS",
                status: LockLifecycleStatus::Active,
            },
            LockGovernanceEntry {
                lock_id: "LOCK-V2G-READONLY-TRACEABILITY",
                status: LockLifecycleStatus::Active,
            },
            LockGovernanceEntry {
                lock_id: "LEGACY-36-GITHUB-RELEASES-PLAN",
                status: LockLifecycleStatus::Superseded {
                    superseded_by: "D1-V2G (LOCK-V2G-SAME-ORIGIN-PACKS)",
                    rationale: "Same-Origin /packs/ HTTP/2 coalescing replaces cross-origin 36 releases & packs-01..07",
                },
            },
            LockGovernanceEntry {
                lock_id: "LEGACY-WINANSI-FALLBACK-PDF",
                status: LockLifecycleStatus::Superseded {
                    superseded_by: "D5-V2G (StreamingPdfSession Identity-H)",
                    rationale: "Zero /WinAnsiEncoding; all PDF chunks embed OpenType /FontFile2 Identity-H or emit explicit notice",
                },
            },
            LockGovernanceEntry {
                lock_id: "LEGACY-FELICES-PSA-1-1-PLATE-25",
                status: LockLifecycleStatus::Superseded {
                    superseded_by: "D9-V2G + D10-V2G",
                    rationale: "Plate 25 of Los Felices corresponds canonically to MAT.5.1 across 27 deduplicated plates",
                },
            },
        ]
    }

    pub fn verify_governance() -> Result<usize, String> {
        let entries = Self::canonical_entries();
        let mut active_count = 0usize;
        for entry in &entries {
            match &entry.status {
                LockLifecycleStatus::Active => active_count += 1,
                LockLifecycleStatus::Superseded {
                    superseded_by,
                    rationale,
                } => {
                    if superseded_by.trim().is_empty() || rationale.trim().is_empty() {
                        return Err(format!(
                            "Superseded lock {} lacks mandatory superseded_by or rationale",
                            entry.lock_id
                        ));
                    }
                }
            }
        }
        if active_count == 0 {
            return Err("ActiveLockRegistry must retain at least 1 active lock".to_string());
        }
        Ok(active_count)
    }
}

/// Reporte diagnóstico unificado V2L-B/V2L-C para sensores reales (`P2 z-score`, `G2 multilingüe`,
/// `Lock P31` y `hayro 300 DPI`) ejecutados como compuertas bloqueantes en `verify-eight-locks`.
#[derive(Debug, Clone)]
pub struct V2lDiagnosticSensorReport {
    pub p2_zscore_sample: Result<f64, String>,
    pub g2_multilingual_pairs: Result<usize, String>,
    pub lock_p31_status: Result<(), String>,
    pub hayro_field_pdf_pages: Result<usize, String>,
}

/// Ejecuta las compuertas bloqueantes de sensores reales (`P2`, `G2`, `P31`, `hayro 300 DPI`) para `verify-eight-locks`.
pub fn run_v2l_diagnostic_sensor_report(workspace_root: &Path) -> V2lDiagnosticSensorReport {
    let es_gen_path = workspace_root.join("obras/biblia/corpus/es/01_GEN.usfm");
    let en_gen_path = workspace_root.join("obras/biblia/corpus/en/01_GEN.usfm");
    let es_spans = std::fs::read_to_string(&es_gen_path)
        .map_err(|e| format!("missing {}: {}", es_gen_path.display(), e))
        .and_then(|raw| editorial_core::usfm::parse_usfm_document(&raw));
    let en_spans = std::fs::read_to_string(&en_gen_path)
        .map_err(|e| format!("missing {}: {}", en_gen_path.display(), e))
        .and_then(|raw| editorial_core::usfm::parse_usfm_document(&raw));

    let p2_zscore_sample = match (&en_spans, &es_spans) {
        (Ok(en_v), Ok(es_v)) => (|| -> Result<f64, String> {
            let mut z_values = Vec::new();
            for ch_probe in [1u16, 2, 3, 6, 12, 22] {
                for v_probe in [1u16, 2, 3, 5] {
                    let Some(src) = en_v
                        .iter()
                        .find(|v| v.chapter == ch_probe && v.verse_start == v_probe)
                        .map(|v| v.text.as_str())
                    else {
                        continue;
                    };
                    let Some(dst) = es_v
                        .iter()
                        .find(|v| v.chapter == ch_probe && v.verse_start == v_probe)
                        .map(|v| v.text.as_str())
                    else {
                        continue;
                    };
                    let z = verify_lock_p2_entropic_zscore(src, dst, 0.0, 0.55)?;
                    z_values.push(z);
                }
            }
            if z_values.len() < 24 {
                Err(format!(
                    "P2 multi-verse floor failed: triggered {} < 24 pairs",
                    z_values.len()
                ))
            } else {
                let mean_abs_z =
                    z_values.iter().map(|z| z.abs()).sum::<f64>() / z_values.len() as f64;
                Ok(mean_abs_z)
            }
        })(),
        (Err(e), _) | (_, Err(e)) => Err(e.clone()),
    };

    let g2_multilingual_pairs = match (&en_spans, &es_spans) {
        (Ok(en_v), Ok(es_v)) => (|| -> Result<usize, String> {
            let mut role_verses: Vec<(String, Vec<String>, Vec<String>)> = Vec::new();
            let mut target_en: Vec<(String, String)> = Vec::new();
            let mut target_es: Vec<(String, String)> = Vec::new();
            let mut nt_role_verses: Vec<(String, Vec<String>, Vec<String>)> = Vec::new();
            if let Ok(ann_idx) = editorial_core::annotation_index::load_annotation_index() {
                for sp in en_v.iter().filter(|v| v.chapter <= 25) {
                    if role_verses.len() >= 250 {
                        break;
                    }
                    let vid = format!("GEN.{}.{}", sp.chapter, sp.verse_start);
                    if let Some(words) = ann_idx.words_for_verse(&vid) {
                        let mut a0 = Vec::new();
                        let mut a1 = Vec::new();
                        for w in words {
                            let st = editorial_core::annotation_index::base_strong(&w[1]);
                            if st.is_empty() {
                                continue;
                            }
                            if w[6].contains("A0") || w[6].contains("ROLE:s") || st == "H0430" {
                                a0.push(st);
                            } else if w[6].contains("A1") || w[6].contains("ROLE:o") {
                                a1.push(st);
                            }
                        }
                        if !a0.is_empty() || !a1.is_empty() {
                            role_verses.push((vid.clone(), a0, a1));
                            target_en.push((vid.clone(), sp.text.clone()));
                            if let Some(es_sp) = es_v.iter().find(|v| {
                                v.chapter == sp.chapter && v.verse_start == sp.verse_start
                            }) {
                                target_es.push((vid, es_sp.text.clone()));
                            }
                        }
                    }
                }
                for (bk, ch_lim) in [("LUK", 12u16), ("MAT", 12u16), ("PSA", 30u16)] {
                    for ch in 1..=ch_lim {
                        for v_idx in 1..=50u16 {
                            if nt_role_verses.len() >= 300 {
                                break;
                            }
                            let vid = format!("{}.{}.{}", bk, ch, v_idx);
                            if let Some(words) = ann_idx.words_for_verse(&vid) {
                                let mut a0 = Vec::new();
                                let mut a1 = Vec::new();
                                for w in words {
                                    let st = editorial_core::annotation_index::base_strong(&w[1]);
                                    if st.is_empty() {
                                        continue;
                                    }
                                    if w[6].contains("A0") || w[6].contains("ROLE:s") {
                                        a0.push(st);
                                    } else if w[6].contains("A1") || w[6].contains("ROLE:o") {
                                        a1.push(st);
                                    }
                                }
                                if !a0.is_empty() || !a1.is_empty() {
                                    nt_role_verses.push((vid, a0, a1));
                                }
                            }
                        }
                    }
                }
            }
            if role_verses.len() < 100 {
                Err(format!(
                    "insufficient MACULA role verses for G^2>=10.83: {} < 100",
                    role_verses.len()
                ))
            } else {
                let mut total_g2 =
                    audit_p8_multilingual_corpus_with_g2(&role_verses, &target_en, "en")?;
                let es_g2 =
                    audit_p8_multilingual_corpus_with_g2(&role_verses, &target_es, "es")?;
                if es_g2 == 0 {
                    Err("G^2 multilingual check triggered 0 pairs on 'es'".to_string())
                } else {
                    total_g2 += es_g2;
                    let mut packs_audited = 2usize; // en + es already verified
                    let all_other_langs = [
                        "stp", "he", "grc", "ar", "zh-Hans", "fr", "pt", "ru", "hi", "bn", "ur",
                        "fa", "id", "tr", "it", "ja", "ko", "sw", "de", "arp", "bre", "cha",
                    ];
                    let mut g2_errors = Vec::new();
                    for lang in all_other_langs {
                        let p_web = workspace_root.join(format!("web/data/packs/{}.ekpack", lang));
                        let p_root = workspace_root.join(format!("packs/{}.ekpack", lang));
                        let p_path = if p_web.is_file() { p_web } else { p_root };
                        if !p_path.is_file() {
                            g2_errors.push(format!("G^2 24/24 audit missing {}.ekpack", lang));
                            continue;
                        }
                        let pack_bytes = std::fs::read(&p_path).map_err(|e| e.to_string())?;
                        let is_tier3 = matches!(lang, "arp" | "bre" | "cha");
                        type RoleCorpusTuple = (String, Vec<String>, Vec<String>);
                        type VersePairList = Vec<(String, String)>;
                        let (roles_slice, target_verses): (&[RoleCorpusTuple], VersePairList) =
                            if is_tier3 {
                                let all_v = editorial_core::pack::EkpackSeekableContainer::decode_all_verses_autonomous(&pack_bytes)?;
                                (&nt_role_verses, all_v)
                            } else {
                                match editorial_core::pack::EkpackSeekableContainer::decode_single_book_from_container(&pack_bytes, "GEN") {
                                    Ok(gen_v) => (&role_verses, gen_v),
                                    Err(_) => {
                                        let all_v = editorial_core::pack::EkpackSeekableContainer::decode_all_verses_autonomous(&pack_bytes)?;
                                        (&nt_role_verses, all_v)
                                    }
                                }
                            };
                        match audit_p8_multilingual_corpus_with_g2(
                            roles_slice,
                            &target_verses,
                            lang,
                        ) {
                            Ok(lang_g2) => {
                                total_g2 += lang_g2;
                                packs_audited += 1;
                            }
                            Err(e) => g2_errors.push(format!("[G^2 24/24 {}] {}", lang, e)),
                        }
                    }
                    if !g2_errors.is_empty() {
                        Err(g2_errors.join(" | "))
                    } else if packs_audited < 24 {
                        Err(format!("G^2 audit expected 24/24 packs, got {}", packs_audited))
                    } else {
                        Ok(total_g2)
                    }
                }
            }
        })(),
        (Err(e), _) | (_, Err(e)) => Err(e.clone()),
    };

    let matrix_path = workspace_root.join("web/data/packs/matrix_tier0.ekpack");
    let lock_p31_status = if matrix_path.is_file() {
        verify_lock_p31_v2f_pilar1_matrix14_dual_anchor_catss_stp_and_bipartite_p8_audit(
            workspace_root,
        )
    } else {
        Err(format!(
            "matrix_tier0.ekpack absent at {}",
            matrix_path.display()
        ))
    };

    let mut hayro_total_pages = 0usize;
    let mut hayro_err: Option<String> = None;
    for (label, rel_a, rel_b) in [
        (
            "refugio_4_hojas",
            "obras/biblia/campo/refugio_4_hojas.pdf",
            "web/obras/biblia/campo/refugio_4_hojas.pdf",
        ),
        (
            "checklist_80_bloques",
            "obras/biblia/campo/checklist_80_bloques.pdf",
            "web/obras/biblia/campo/checklist_80_bloques.pdf",
        ),
    ] {
        let pa = workspace_root.join(rel_a);
        let pb = workspace_root.join(rel_b);
        let p = if pa.is_file() { pa } else { pb };
        match std::fs::read(&p) {
            Ok(pdf_bytes) => match editorial_typeset::pdf_visual_oracle::verify_pdf_300dpi_hayro_sauvola(
                &pdf_bytes,
                label,
            ) {
                Ok(rep) => {
                    if rep.tofu_cid0_count != 0 || rep.nonzero_cid_count == 0 {
                        hayro_err = Some(format!(
                            "[hayro {label}] tofu={} nonzero={}",
                            rep.tofu_cid0_count, rep.nonzero_cid_count
                        ));
                        break;
                    }
                    hayro_total_pages += rep.page_count;
                }
                Err(e) => {
                    hayro_err = Some(e);
                    break;
                }
            },
            Err(e) => {
                hayro_err = Some(format!("missing {}: {}", p.display(), e));
                break;
            }
        }
    }
    if hayro_err.is_none() {
        let pool = editorial_typeset::pdf_builder::SharedFontPool::global();
        let stratified = [
            (
                "es-Latn",
                "CharisSIL-Regular.ttf",
                false,
                "GEN 1:1 En el principio creó Dios los cielos y la tierra. ",
            ),
            (
                "ar-Arab",
                "NotoNaskhArabic-Regular.ttf",
                true,
                "تكوين 1:1 في البدء خلق الله السماوات والأرض. ",
            ),
            (
                "he-Hebr",
                "Cardo-Regular.ttf",
                true,
                "GEN 1:1 בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ. ",
            ),
            (
                "hi-Deva",
                "NotoSansDevanagari-Regular.ttf",
                false,
                "उत्पत्ति १:१ आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की। ",
            ),
            (
                "zh-Hans",
                "NotoSansSC-Regular.ttf",
                false,
                "创世记 1:1 起初神创造天地。地是空虚混沌，渊面黑暗。 ",
            ),
            (
                "grc-Grek",
                "EBGaramond-Regular.ttf",
                false,
                "ΕΝ ΑΡΧΗ ἐποίησεν ὁ Θεὸς τὸν οὐρανὸν καὶ τὴν γῆν. ",
            ),
        ];
        for (label, font_name, is_rtl, unit) in stratified {
            let Some((_, font_bytes, _)) = pool.font_files.iter().find(|(n, _, _)| n == font_name)
            else {
                hayro_err = Some(format!("[hayro {label}] missing font {font_name}"));
                break;
            };
            let paragraph = unit.repeat(10);
            match editorial_typeset::streaming_pdf_kernel::compose_in_memory_tanda_pdf_with_paper_code(
                font_bytes,
                None,
                None,
                &paragraph,
                None,
                1,
                0,
                is_rtl,
                false,
                180,
                1,
                editorial_typeset::streaming_pdf_kernel::EditionLayoutMode::Standard,
            ) {
                Ok(pdf) => match editorial_typeset::pdf_visual_oracle::verify_pdf_300dpi_hayro_sauvola(
                    &pdf,
                    label,
                ) {
                    Ok(rep) => {
                        let max_dchi = ((rep.nonzero_cid_count / 12).max(2)) as i32;
                        if rep.tofu_cid0_count != 0
                            || rep.nonzero_cid_count == 0
                            || !(0.015..=0.28).contains(&rep.mtf3_sauvola_ink_ratio)
                            || rep.delta_chi_page1.abs() > max_dchi
                        {
                            hayro_err = Some(format!(
                                "[hayro {label}] tofu={} nonzero={} ink={:.4} dchi={}",
                                rep.tofu_cid0_count,
                                rep.nonzero_cid_count,
                                rep.mtf3_sauvola_ink_ratio,
                                rep.delta_chi_page1
                            ));
                            break;
                        }
                        hayro_total_pages += rep.page_count;
                    }
                    Err(e) => {
                        hayro_err = Some(e);
                        break;
                    }
                },
                Err(e) => {
                    hayro_err = Some(format!("[hayro {label}] compose failed: {e}"));
                    break;
                }
            }
        }
    }
    let hayro_field_pdf_pages = match hayro_err {
        Some(e) => Err(e),
        None => Ok(hayro_total_pages),
    };

    V2lDiagnosticSensorReport {
        p2_zscore_sample,
        g2_multilingual_pairs,
        lock_p31_status,
        hayro_field_pdf_pages,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_v2g_24_active_lock_registry_supersession_governance() {
        let active = ActiveLockRegistry::verify_governance().expect("valid lock governance");
        assert!(active >= 4);
        let entries = ActiveLockRegistry::canonical_entries();
        assert!(entries.iter().any(|e| matches!(
            e.status,
            LockLifecycleStatus::Superseded { superseded_by, .. } if superseded_by.contains("D1-V2G")
        )));
    }

    #[test]
    fn test_v2la_04_diagnostic_sensor_report_wires_p2_g2_p31_and_hayro() {
        let tmp = std::env::temp_dir().join(format!("ekovoz_v2la04_diag_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let empty_rep = run_v2l_diagnostic_sensor_report(&tmp);
        assert!(empty_rep.p2_zscore_sample.is_err());
        assert!(empty_rep.g2_multilingual_pairs.is_err());
        assert!(empty_rep.lock_p31_status.is_err());
        assert!(empty_rep.hayro_field_pdf_pages.is_err());
        let _ = std::fs::remove_dir_all(&tmp);

        let root = editorial_core::language::resolve_workspace_root();
        let real_rep = run_v2l_diagnostic_sensor_report(&root);
        assert!(
            real_rep.p2_zscore_sample.is_ok(),
            "Real P2 diagnostic must succeed: {:?}",
            real_rep.p2_zscore_sample
        );
        assert!(
            real_rep.g2_multilingual_pairs.is_ok(),
            "Real G2 diagnostic must succeed: {:?}",
            real_rep.g2_multilingual_pairs
        );
        assert!(
            real_rep.hayro_field_pdf_pages.is_ok(),
            "Real hayro 300 DPI diagnostic must succeed: {:?}",
            real_rep.hayro_field_pdf_pages
        );
    }
}
