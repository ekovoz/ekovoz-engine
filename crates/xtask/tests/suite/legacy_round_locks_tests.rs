//! Suite histórica de candados deterministas Rondas 1..26 extraída de `invariants.rs` (`DEB-V2-03`).

use editorial_core::manifest::{TranslationGate, WorkManifest};
use editorial_core::work::WorkMetadata;
use std::path::{Path, PathBuf};
use xtask::invariants::*;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn test_invariant_formula_sheets_and_booklet() {
    // Obra con 27 láminas (como felices)
    let work27 = WorkMetadata {
        id: "felices".to_string(),
        title: "Los Felices".to_string(),
        total_plates: 27,
        manifest: WorkManifest {
            work_id: "felices".to_string(),
            version: 1,
            class: "A".to_string(),
            profiles: vec!["foto".to_string()],
            papers: Some(vec!["a4".to_string()]),
            dict_id: None,
            granularity: None,
            pubkey: None,
            creator_commitment_hash: None,
            license: Some("CC-BY-SA-4.0".to_string()),
            translations: vec![TranslationGate {
                lang: "es".to_string(),
                approved: true,
            }],
        },
        root_path: std::path::PathBuf::from("obras/felices"),
    };
    assert_eq!(work27.expected_sheets_pages(), 28);
    assert_eq!(work27.expected_booklet_spreads(), 14);

    // Obra con 52 láminas (como evangelios)
    let work52 = WorkMetadata {
        id: "evangelios".to_string(),
        title: "Los Evangelios".to_string(),
        total_plates: 52,
        manifest: WorkManifest {
            work_id: "evangelios".to_string(),
            version: 1,
            class: "A".to_string(),
            profiles: vec!["doc".to_string()],
            papers: Some(vec!["letter".to_string()]),
            dict_id: None,
            granularity: None,
            pubkey: None,
            creator_commitment_hash: None,
            license: Some("CC-BY-SA-4.0".to_string()),
            translations: vec![TranslationGate {
                lang: "es".to_string(),
                approved: true,
            }],
        },
        root_path: std::path::PathBuf::from("obras/evangelios"),
    };
    assert_eq!(work52.expected_sheets_pages(), 53);
    assert_eq!(work52.expected_booklet_spreads(), 28);

    // Obra hipotética impar con 7 láminas:
    // total_plates = 7 -> sheets_pages = 8 -> booklet_spreads = 4 (8 / 2)
    let work7 = WorkMetadata {
        id: "test7".to_string(),
        title: "Test 7".to_string(),
        total_plates: 7,
        manifest: WorkManifest {
            work_id: "test7".to_string(),
            version: 1,
            class: "A".to_string(),
            profiles: vec![],
            papers: None,
            dict_id: None,
            granularity: None,
            pubkey: None,
            creator_commitment_hash: None,
            license: None,
            translations: vec![],
        },
        root_path: std::path::PathBuf::from("obras/test7"),
    };
    assert_eq!(work7.expected_sheets_pages(), 8);
    assert_eq!(work7.expected_booklet_spreads(), 4);
}

#[test]
fn test_zero_external_network_leaks_in_web_index() {
    let root = if Path::new("web/index.html").exists() {
        std::path::PathBuf::from(".")
    } else if Path::new("../../web/index.html").exists() {
        std::path::PathBuf::from("../..")
    } else {
        std::path::PathBuf::from(".")
    };

    let index_path = root.join("web/index.html");
    let mut content = std::fs::read_to_string(&index_path)
        .unwrap_or_else(|_| panic!("No se pudo leer {}", index_path.display()));
    if let Ok(css) = std::fs::read_to_string(root.join("web/mostrador.css")) {
        content.push('\n');
        content.push_str(&css);
    }

    // Fugas a CDNs o trackers de terceros
    assert!(
        !content.contains("fonts.googleapis.com"),
        "web/index.html no debe conectarse a Google Fonts"
    );
    assert!(
        !content.contains("fonts.gstatic.com"),
        "web/index.html no debe conectarse a Google Fonts gstatic"
    );
    assert!(
        !content.contains("http://"),
        "web/index.html no debe contener URLs http sin cifrar"
    );

    // Controles de ergonomía Apple-Grade
    assert!(
        content.contains("id=\"toggleCarta\""),
        "Debe existir control toggleCarta"
    );
    assert!(
        content.contains("id=\"toggleA4\""),
        "Debe existir control toggleA4"
    );
    assert!(
        content.contains("id=\"focalViewer\""),
        "Debe existir visor focal de láminas"
    );
    assert!(
        content.contains("id=\"biblePrintEditionsSheet\""),
        "Debe existir gaveta de ediciones e impresión"
    );
    assert!(
        content.contains("id=\"plateModal\""),
        "Debe existir modal de zoom para láminas"
    );
    assert!(
        content.contains("id=\"toastNotification\""),
        "Debe existir toast de notificación para copiado de enlaces"
    );
    assert!(
        content.contains("@media print"),
        "Debe existir regla @media print para impresión de 1-click"
    );
    assert!(
        content.contains("prefers-color-scheme: dark") || content.contains("[data-theme=\"dark\"]"),
        "Debe soportar dark mode puro por CSS"
    );

    // Controles del Lector Bíblico en web/index.html (MS-39 / Ronda 20..Ronda 34)
    assert!(
        content.contains("id=\"bibleSovereignSection\""),
        "Debe existir #bibleSovereignSection"
    );
    assert!(
        content.contains("src=\"mostrador.js\"") || content.contains("src=\"bible_reader.js\""),
        "Debe importar mostrador.js"
    );
    assert!(
        content.contains("id=\"bibleRegisterSelector\""),
        "Debe existir #bibleRegisterSelector"
    );
    assert!(
        content.contains("id=\"bibleLanguageAndRegisterDrawer\""),
        "Debe existir #bibleLanguageAndRegisterDrawer"
    );
    assert!(
        content.contains("id=\"bibleOrthographyPills\""),
        "Debe existir #bibleOrthographyPills"
    );
    assert!(
        content.contains("id=\"bibleLifeTrails\""),
        "Debe existir #bibleLifeTrails"
    );
    assert!(
        content.contains("id=\"bibleSpatialNav\""),
        "Debe existir #bibleSpatialNav"
    );
    assert!(
        content.contains("id=\"bibleEasyDrawer\""),
        "Debe existir #bibleEasyDrawer"
    );
    assert!(
        content.contains("id=\"btnDose1Sheets\""),
        "Debe existir #btnDose1Sheets"
    );
    assert!(
        content.contains("id=\"btnShareQuine\""),
        "Debe existir #btnShareQuine"
    );
    assert!(
        content.contains("id=\"bibleShareAndAuditSheet\""),
        "Debe existir #bibleShareAndAuditSheet"
    );
    assert!(
        content.contains("id=\"sovereignCorpusLangBtn\"")
            && !content.contains("id=\"stickyActiveLangBtn\"")
            && !content.contains("id=\"evangeliosGlobalLangBadge\""),
        "Ola R5 (D4-R5): indicador único de lengua en #sovereignCorpusLangBtn sin duplicados"
    );
}

#[test]
fn test_ltr_hierarchy_and_dual_paper_pdfs_exist() {
    let root = if Path::new("web/index.html").exists() {
        std::path::PathBuf::from(".")
    } else if Path::new("../../web/index.html").exists() {
        std::path::PathBuf::from("../..")
    } else {
        std::path::PathBuf::from(".")
    };

    let index_path = root.join("web/index.html");
    let mut content = std::fs::read_to_string(&index_path)
        .unwrap_or_else(|_| panic!("No se pudo leer {}", index_path.display()));
    if let Ok(css) = std::fs::read_to_string(root.join("web/mostrador.css")) {
        content.push('\n');
        content.push_str(&css);
    }

    let idx_sheets = content.find("id=\"linkSheets\"").expect("Falta linkSheets");
    let idx_booklet = content
        .find("id=\"linkBooklet\"")
        .expect("Falta linkBooklet");
    assert!(
        idx_sheets < idx_booklet,
        "Jerarquía LTR: linkSheets debe preceder a linkBooklet"
    );

    // Verificar la existencia de los 2 PDFs canónicos (sheets + booklet) en mostrador/ para los 16 idiomas y las láminas compartidas en web/assets/felices/plates/
    let canonical_langs = [
        "es", "it", "id", "tr", "ru", "en", "fr", "pt", "zh-Hans", "ja", "ko", "hi", "bn", "ar",
        "ur", "fa",
    ];

    let dist_root = if root.join("dist/es").exists() {
        root.join("dist")
    } else {
        root.join("web/dist")
    };
    for lang in &canonical_langs {
        let letter_sheets = dist_root
            .join(lang)
            .join("v1")
            .join("mostrador")
            .join(format!("felices-{}-v1-sheets.pdf", lang));
        let letter_booklet = dist_root
            .join(lang)
            .join("v1")
            .join("mostrador")
            .join(format!("felices-{}-v1-booklet.pdf", lang));

        assert!(
            letter_sheets.exists(),
            "Falta PDF sheets para {}: {}",
            lang,
            letter_sheets.display()
        );
        assert!(
            letter_booklet.exists(),
            "Falta PDF booklet para {}: {}",
            lang,
            letter_booklet.display()
        );
    }

    // Verificar láminas compartidas de vista previa en web/assets/felices/plates/ (27 láminas canónicas, 0 lámina 28 huérfana)
    for short_id in ["01.jpg", "07.jpg", "24.jpg", "27.jpg"] {
        let shared_plate = root.join("web/assets/felices/plates").join(short_id);
        assert!(
            shared_plate.exists(),
            "Falta lámina compartida {}: {}",
            short_id,
            shared_plate.display()
        );
    }
    assert!(
        !root.join("web/assets/felices/plates/28.jpg").exists(),
        "SLICE-EKO-V2H-24 / DEBRIS-V2H-19: 28.jpg huérfana no debe existir en web/assets/felices/plates/"
    );
}

#[test]
fn test_service_worker_and_pwa_cache_policy() {
    let root = if Path::new("web/sw.js").exists() {
        std::path::PathBuf::from(".")
    } else if Path::new("../../web/sw.js").exists() {
        std::path::PathBuf::from("../..")
    } else {
        std::path::PathBuf::from(".")
    };

    let sw_path = root.join("web/sw.js");
    let sw_content = std::fs::read_to_string(&sw_path)
        .unwrap_or_else(|_| panic!("No se pudo leer {}", sw_path.display()));

    assert!(
        sw_content.contains("ekovoz-mostrador-v20")
            || sw_content.contains("ekovoz-mostrador-r20-v1"),
        "sw.js debe definir la versión ekovoz-mostrador-v20"
    );
    assert!(
        sw_content.contains("SHELL_CORE_ASSETS") && sw_content.contains("setOfflineOptInState"),
        "sw.js debe separar el shell estático SHELL_CORE_ASSETS del estado opt-in setOfflineOptInState"
    );

    let manifest_path = root.join("web/manifest.webmanifest");
    let manifest_content = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|_| panic!("No se pudo leer {}", manifest_path.display()));

    assert!(
        manifest_content.contains("\"display\": \"standalone\""),
        "manifest debe definir standalone"
    );
}

#[test]
fn test_verify_zero_synthetic_data_padding_enforces_decisions_1e_to_10e() {
    let root = workspace_root();
    xtask::traceability::verify_zero_synthetic_data_padding(&root)
            .expect("verify_zero_synthetic_data_padding debe certificar cero debris DEB-20..27 y >= 8,184 códigos ISO");
}

#[test]
fn test_lock_p9_7164_shards_jespersen_and_delta_packs() {
    let root = workspace_root();
    verify_lock_p9_7164_shards_jespersen_and_dawid_skene_quarantine(&root)
            .expect("Lock P9 must verify 7,164 languages across 12 regional shards, Jespersen =nin, and <= 24 KB Delta-Packs");
}

#[test]
fn test_lock_p7_real_ttf_outline_rasterization_and_euler_topology() {
    let verified = verify_lock_p7_quotient_q31_sauvola_ink_density()
            .expect("SLICE-EKO-V2LB-13: Lock P7 debe verificar 93 clases Q31 (31 escrituras x 3 escalas) vía TrueType OutlineBuilder + Euler beta_1 >= 1");
    assert_eq!(
        verified,
        editorial_core::bible_constants::QUOTIENT_SPACE_CLASSES_Q31
    );
}

#[test]
fn test_all_16_configured_languages_have_autonomous_packs() {
    let root = workspace_root();
    verify_lock_p9_7164_shards_jespersen_and_dawid_skene_quarantine(&root)
        .expect("Failed materializing packs in Lock P9");

    let configured_langs = [
        "ar", "bn", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "tr", "ur",
        "zh-Hans", "stp", "aud", "kgv",
    ];
    for lang in &configured_langs {
        let ekpack_flat = root
            .join("obras/biblia/packs")
            .join(format!("{}.ekpack", lang));
        let cldf_seed = editorial_core::rosetta::ingest_cldf_dictionary_seed(&root, lang).is_ok();
        assert!(
            ekpack_flat.exists() || cldf_seed,
            "Decisión 9C+: Missing autonomous pack or CLDF seed for {}",
            lang
        );
    }
}

#[test]
fn test_lock_p10_anti_goodhart_substance_invariants() {
    let root = workspace_root();
    verify_lock_p10_anti_goodhart_substance_invariants(&root)
        .expect("Decisión 10C+: Lock P10 anti-Goodhart substance invariants must pass");
}

#[test]
fn test_lock_p8_and_p3_full_corpus_analytical_invariants() {
    let root = workspace_root();
    let report = verify_all_8_bible_locks(&root).expect(
        "Decisión 6R2: All 8 locks must pass across full 31,102-verse corpus with analytical P3/P8",
    );
    assert!(report.all_passed());
    assert!(
        report.p3_intergenerational_core_readability && report.p8_two_stage_agent_patient_macula
    );
}

#[test]
fn test_lock_p10_round3_substance_invariants_and_adversarial_rejection() {
    let root = workspace_root();
    verify_lock_p10_round3_substance_anti_placeholder_audit(&root).expect(
        "Decisión 9R3 (GOLD-548): All 10 Round-3 substance anti-placeholder locks must pass",
    );

    // Rechazo determinista de mutaciones sintéticas adversariales:
    assert!(
        validate_no_spanish_mutated_kar_in_stp_verse("GEN.1.6", "Tu' aajim ba' ajamkar gu vaaxik.")
            .is_err(),
        "Debe rechazar palabra mutada española terminada en -kar sin glotal"
    );
    assert!(
        validate_no_spanish_mutated_kar_in_stp_verse(
            "GEN.1.1",
            "Tɨjɨɨgi'ñ guch Xoi'kam gu maa'nkar."
        )
        .is_ok(),
        "Debe aceptar sustantivo instrumental O'dam genuino con glotal maa'nkar"
    );
    assert!(
        validate_strong_entry_no_synthetic_gloss(
            "H0999",
            concat!("hebrew_root_", "h0999"),
            "raíz"
        )
        .is_err(),
        "Debe rechazar glosa sintética hebrew_root_h####"
    );
    assert!(
        validate_cldf_concept_gloss_alignment("H0776", concat!("EARTH (", "dijo)")).is_err(),
        "Debe rechazar glosa CLDF desalineada EARTH (dijo)"
    );
    assert!(
        validate_cultural_gloss_line_not_generic_verb(
            "GLOSS-025\tGEN.1.3\tdijo (H0559)\tNota reciclada"
        )
        .is_err(),
        "Debe rechazar verbo narrativo genérico en cultural_glosses.tsv"
    );
}

#[test]
fn test_lock_p10_round4_binding_constraints_and_non_latin_scripts_audit() {
    let root = workspace_root();
    verify_lock_p10_round4_binding_constraints_and_non_latin_scripts_audit(&root)
            .expect("Decisión 8R4-A (GOLD-550): All Round-4 HRV binding constraints and non-Latin script stress locks (ar, hi, ja) must pass");
}

#[test]
fn test_lock_p10_round5_rosetta_book_names_parafoveal_pdf_and_hebrew_rtl_audit() {
    let root = workspace_root();
    verify_lock_p10_round5_rosetta_book_names_parafoveal_pdf_and_hebrew_rtl_audit(&root)
            .expect("Decisión 8R5-A+ (GOLD-552): All Round-5 Rosetta 66 books, loose-leaf footer, Hebrew RTL (he), 2-tap Compass, Quine Web Share, and CSP locks must pass");
}

#[test]
fn test_lock_p10_round6_trimodal_typography_dropcap_and_zero_spurious_titles_audit() {
    let root = workspace_root();
    verify_lock_p10_round6_trimodal_typography_dropcap_and_zero_spurious_titles_audit(&root)
            .expect("Decisión 67C (GOLD-554): All Round-6 Trimodal Typography, 2-Line Dropcap, Parent Book Banner, Bicanonical OT+NT Silent Pericope Breaks, and Zero-Hyphenation locks must pass");
}

#[test]
fn test_lock_p10_round7_end_to_end_substance_and_zero_split_brain_audit() {
    let root = workspace_root();
    verify_lock_p10_round7_end_to_end_substance_and_zero_split_brain_audit(&root)
            .expect("Decisión 68C (GOLD-555): All Round-7 End-to-End Substance, Zero Split-Brain, 14-Col Leipzig IGT, /ToUnicode CMap, Zero-Token-Drop, and >=25 Versification Shift locks must pass");
}

#[test]
fn test_lock_p10_round8_zero_toy_lexicons_full_igt_and_real_pericopes_audit() {
    let root = workspace_root();
    verify_lock_p10_round8_zero_toy_lexicons_full_igt_and_real_pericopes_audit(&root)
            .expect("Decisión 69C (GOLD-557): All Round-8 Zero Toy Lexicons, Word-by-Word Leipzig IGT, 24 Metrology Units, 04_intergeneracional_paralela.pdf, Syntactic Pericope Closure, Monotone Page Index, and Dynamic Refugio Counter locks must pass");
}

#[test]
fn test_lock_p10_round9_zero_verse_caps_mute_class_c_and_typst_workbook_audit() {
    let root = workspace_root();
    verify_lock_p10_round9_zero_verse_caps_mute_class_c_and_typst_workbook_audit(&root)
            .expect("Decisión 70C (GOLD-558): All Round-9 Zero Verse Caps, 07_movil_9x16_microsd.pdf, Mute Class C Stealth, Landscape Workbook PDF, Localized Numerals + Furigana, Assisted Manual Duplex, and External 8-Lock Audit locks must pass");
}

#[test]
fn test_round10_lock_p10_r10_enforces_all_10_anti_padding_and_ram_rlz_gates() {
    let root = workspace_root();
    verify_lock_p10_round10_zero_padding_loops_full_word_igt_and_ram_rlz_audit(&root)
            .expect("Decisión 71C (GOLD-559): All Round-10 Zero Padding Loops, Full WLC Cantillation, Word-by-Word 14-Col IGT, Deduplicated Furigana, Full 05_igt_14_columnas.pdf, Web #btnRegEstudio + 12 Regions + EMET_HONESTY, Real Taller Artifacts, and 100% RAM RLZ locks must pass");
}

#[test]
fn test_round11_lock_p10_r11_enforces_all_10_forensic_substance_gates() {
    let root = workspace_root();
    verify_lock_p10_round11_zero_combinatorial_lexicon_1nf_tsv_and_deflate_audit(&root)
            .expect("Decisión 10R11-C+ (GOLD-564): All Round-11 Zero Combinatorial Lexicon, Authentic 1CH/PSA136 Lemmas, 536,803 1NF TSV Rows, 66-Book Bicanonical PDF, Delitzsch Hebrew NT + Greek Corpus, DEFLATE OOXML + Real 8 Locks, WASM LT Reconstruction, and Full Web PDF locks must pass");
}

#[test]
fn test_round12_lock_p10_r12_enforces_bible_primary_portal_landscape_2col_bengali_and_parity() {
    let root = workspace_root();
    verify_lock_p10_round12_bible_primary_portal_landscape_2col_bengali_and_parity_audit(&root)
            .expect("Decisiones 1R12-C+..12R12-C+ (GOLD-566): All Round-12 Bible Primary Portal, English Default Above-the-Fold ULS, 2-Col Landscape A4/Carta, Pluricentric Bengali bn-BD/bn-IN, and portal_publico Parity locks must pass");
}

#[test]
fn test_round13_lock_p10_r13_enforces_apple_hig_ergos_harel_statechart_and_zero_debris() {
    let root = workspace_root();
    verify_lock_p10_round13_apple_hig_ergos_zero_franken_dom_and_full_backend_surface_audit(&root)
            .expect("Decisiones D1..D10 (GOLD-567): All Round-13 Apple HIG + Ergos v2.1 Harel XOR Statechart, 4 Progressive Sheets, 9 PDF Editions Catalog, 15 Socratic Scenes, 3-Line Oral Portico, Context-Tree Orthography Pruning, Real Editorial Telemetry, <65KB index.html, and <4KB ekovoz.html locks must pass");
}

#[test]
fn test_lock_p11_round13_authentic_strong_interlinear_and_corpus_truth() {
    let root = workspace_root();
    verify_lock_p11_round13_authentic_strong_interlinear_and_corpus_truth(&root)
            .expect("Decisiones 1R13-C+..9R13-C+ (GOLD-567): Lock P11 must certify 14,298 authentic OpenScriptures/STEPBible Strong entries, word-by-word Strong IGT alignment, O'dam G² NT->OT induction, RLZAP diachronic/pluricentric packs, Multi-Bank Type3 Mini-PDF, and zero Goodhart clamps");
}

#[test]
fn test_lock_p23_round14_zipf_entropy_full31102_pdfs_and_metamorphic_derivative_audit() {
    let root = workspace_root();
    verify_lock_p23_round14_zipf_entropy_full31102_pdfs_and_metamorphic_derivative_audit(&root)
            .expect("Decisiones 1-C++..10-C++ (GOLD-568): Lock P23 must certify Zipf-Mandelbrot H_1 >= 8.5 bits, 0 first-letter buckets, MACULA per-word valence, bicanonical U(v), 1:1 9-edition PDFs > 480 pages, 4n imposition with creep/RTL, and metamorphic derivative df/dx != 0");
}

#[test]
fn test_lock_9_anti_goodhart_ncd_and_zero_spanish_katakana() {
    let root = workspace_root();
    verify_lock_p24_round15_ncd_wayyiqtol_zero_katakana_and_pax_rlz_audit(&root)
            .expect("Decisiones D1..D9 (GOLD-580..GOLD-586): Lock P24 Round 15 must certify Wayyiqtol pre-strip, 0 Spanish Katakana, 0 Quechua/Kaingang stem hybrids, 0 Greek->Hebrew translit, 5 PDF editions NCD > 0.15, biblia_stp_completa.pdf <= 4.5 MB, es.eco.zst <= 445 KB, and DK = 0 bits");

    // Verificar que un clon idéntico produce NCD < 0.05 y sería rechazado por NCD > 0.15
    let p02 = std::fs::read(root.join("obras/biblia/ediciones/stp/02_2col_pastoral.pdf"))
        .expect("read 02_2col_pastoral.pdf");
    let clone_ncd = editorial_typeset::pdf_builder::compute_pdf_contents_ncd(&p02, &p02)
        .expect("compute_pdf_contents_ncd on identical PDF");
    assert!(
        clone_ncd < 0.05,
        "Identical PDF clone must yield NCD < 0.05 (got {:.4}), proving NCD > 0.15 catches cloned editions",
        clone_ncd
    );
}

#[test]
fn test_round16_lock_p25_enforces_zero_wildcards_mattr_genealogy_uniqueness_and_case_alignment() {
    let root = workspace_root();
    verify_lock_p25_round16_zero_wildcard_synthesis_mattr_and_case_alignment_audit(&root)
            .expect("Decisiones 1R16-A+..10R16-A+ (GOLD-595): Lock P25 Round 16 must certify zero wildcard synthesis in he/grc/ar/fr/ja/quy, UD v2 differential case alignment, EKOVOZ_CORPUS_REV stamp, and MATTR-50 >= 0.40");
}

#[test]
fn test_round17_lock_p26_enforces_stp_mat1_continuity_zero_pseudo_odam_and_vso_predicates() {
    let root = workspace_root();
    verify_lock_p26_round17_stp_mat1_continuity_zero_pseudo_odam_and_vso_predicates_audit(&root)
            .expect("Ronda 17 (GOLD-597): Lock P26 must certify synoptic O'dam MAT 1:1-25 continuity, zero combinatorial pseudo-roots, ditransitive naming jup tɨɨt, and EKOVOZ_STP_CORPUS_REV disk parity");
}

#[test]
fn test_round18_lock_p27_enforces_morphological_precision_across_psa23_1ch1_gen25_and_mat2() {
    let root = workspace_root();
    verify_lock_p27_round18_morphological_precision_14col_matrix_audit(&root)
            .expect("Ronda 18 (GOLD-599): Lock P27 must certify 100% morphological precision across PSA 23:1-2, 1CH 1:1-4, GEN 25:1, and MAT 1:24-2:1 with zero DEB-R18-01..08 debris");
}

#[test]
fn test_round19_lock_p28_enforces_source_projected_14col_matrix_and_zero_debris() {
    let root = workspace_root();
    verify_lock_p28_round19_source_projected_matrix_audit(&root)
            .expect("Ronda 19 (Brecha 1): Lock P28 must certify 100% source-projected 14-column matrix, zero DEB-R19-01..24 debris, zero synthetic Col 11-13 filler, and PSA 5:8-11 / ROM 1:1-2 precision");
}

#[test]
fn p27_zero_node_fs_or_process_versions_in_browser_js() {
    let root = workspace_root();
    verify_lock_p27_round20_mostrador_data_layer_and_i18n_audit(&root)
            .expect("Ronda 20 (Brecha 3): Lock R20 must certify zero node:fs or process.versions in web/**/*.js");
}

#[test]
fn p27_zero_legacy_monolith_files_or_references() {
    let root = workspace_root();
    for rel in [
        "web/shards/chapters_1189_index.json",
        "web/shards/matrix_1189_index.json",
        "web/shards/nsm_realia_lexicon.json",
        "obras/biblia/chapters_1189_index.json",
        "web/data/bible_1189",
        "web/obras_manifest.json",
    ] {
        assert!(
            !root.join(rel).exists(),
            "Legacy monolith/manifest must not exist: {}",
            rel
        );
    }
}

#[test]
fn p27_manifest_files_exist_with_matching_sha256() {
    let root = workspace_root();
    verify_lock_p27_round20_mostrador_data_layer_and_i18n_audit(&root)
        .expect("downloads_manifest.json entries must exist with matching SHA-256");
}

#[test]
fn p27_critical_path_gzip_within_75kb_budget() {
    let root = workspace_root();
    verify_lock_p27_round20_mostrador_data_layer_and_i18n_audit(&root)
        .expect("Critical path gzip budget must stay <= 75 KB");
}

#[test]
fn p27_text_shards_count_equals_66_times_languages() {
    let root = workspace_root();
    verify_lock_p27_round20_mostrador_data_layer_and_i18n_audit(&root)
        .expect("Text shards must equal 66 * 5 verified registers (330)");
}

#[test]
fn p27_en_i18n_catalog_covers_100pct_of_html_keys() {
    let root = workspace_root();
    verify_lock_p27_round20_mostrador_data_layer_and_i18n_audit(&root)
        .expect("web/i18n/en.json must cover 100% of data-i18n* attributes in web/index.html");
}

#[test]
fn test_round21_anti_simulation_zero_knuth_modulo_and_5_verified_corpora() {
    let root = workspace_root();
    verify_lock_p24_round15_ncd_wayyiqtol_zero_katakana_and_pax_rlz_audit(&root)
            .expect("Ronda 21 P24 must certify 5 verified USFM folders and authentic Delitzsch NT with Kripke Veto");
    verify_lock_p25_round16_zero_wildcard_synthesis_mattr_and_case_alignment_audit(&root)
            .expect("Ronda 21 P25 must certify zero Knuth 2654435761, zero *_LEX_BANK, zero ODAM_HEADLESS_RELATIVE_CLAUSES, and MATTR-50 >= 0.40");
}

#[test]
fn test_round22_lock_p29_enforces_four_tiers_chrf_celf250_gmis_and_esm_closure() {
    let root = workspace_root();
    verify_lock_p29_round22_four_tiers_chrf_celf250_and_gmis_audit(&root)
            .expect("Ronda 22 (GOLD-608): Lock P29 must certify 4-Tier strategy, chrF++ blind harness, diachronic FST, parametric VSO/SOV/SVO, CLICS³ anti-collision, Morfessor MDL, GMIS 4-line IGT, CELF-250 ladder, and ESM graph closure");
}

#[test]
fn test_round26_lock_p30_arb_ekovoz_62_wasm_linear_memory_and_zero_dto_drop() {
    let root = workspace_root();
    xtask::ui_capabilities::verify_bijective_artifact_and_zero_toy_tables_contract(&root)
            .expect("Ronda 26 (ARB-EKOVOZ-62): Lock P30 must certify linear-memory WASM binaries (>= 150B + 0x2d i32.load8_u), zero synthetic AT/NT Bloque labels, zero Object.freeze toy tables, and zero dead build_all_language_pages");
    for dead_test in [
        "tests/bible_reader_audit.test.mjs",
        "tests/bible_reader_Branches_DEF.test.mjs",
        "tests/bible_reader_ui_ergonomics.test.mjs",
        "tests/bible_reader_core.test.mjs",
        "tests/bible_reader_funnel.test.mjs",
    ] {
        assert!(
            !root.join(dead_test).exists(),
            "D8-C+: orphaned test {} must not exist",
            dead_test
        );
    }
    let surface_report = verify_full_rust_backend_surface_parity(&root)
        .expect("D5-A++: full Rust backend surface parity must pass with zero UnusedSymbol");
    assert!(surface_report.passed);
    assert!(
        editorial_core::verify_editorial_core_domain_surface() > 7000,
        "D7-R37: verify_editorial_core_domain_surface must return > 7000"
    );
    xtask::ui_capabilities::verify_r34_foveal_fold_and_dosis_harel_button_partition(&root)
            .expect("R34/R36/R37 (ARB-EKOVOZ-71..74): Apple HIG v3 non-destructive foveal canvas, word-level study tokens, static Rosetta host, unified stage diachronic context, field PDFs, and sister_works_controller seam must pass");
    let qr_bytes = std::fs::metadata(root.join("web/wasm/qr_stream_receiver_wasm.wasm"))
        .expect("qr_stream_receiver_wasm.wasm")
        .len() as usize;
    let player_bytes = std::fs::metadata(root.join("web/wasm/ekovoz_player_wasm.wasm"))
        .expect("ekovoz_player_wasm.wasm")
        .len() as usize;
    assert!(
        qr_bytes >= 1024 && player_bytes >= 1024,
        "D10-A+: WASM modules must be compiled Rust binaries (>= 1 KB), got qr={} B, player={} B",
        qr_bytes,
        player_bytes
    );
    assert!(
        qr_bytes + player_bytes < xtask::web_data::MAX_COMBINED_COLD_WASM_BYTES,
        "D10-A+ (@req[BIB-V2-14]): combined cold WASM budget exceeded: {} + {} = {} >= {}",
        qr_bytes,
        player_bytes,
        qr_bytes + player_bytes,
        xtask::web_data::MAX_COMBINED_COLD_WASM_BYTES
    );
    assert!(
        !root.join("web/dist").exists(),
        "D4-A+: web/dist duplicate mirror must be eradicated"
    );
}

#[test]
fn test_v2f_lock_p31_pilar1_matrix14_dual_anchor_catss_stp_and_bipartite_p8() {
    let root = workspace_root();
    verify_lock_p31_v2f_pilar1_matrix14_dual_anchor_catss_stp_and_bipartite_p8_audit(&root)
            .expect("Plan V2F Lock P31 must certify two-tier matrix_tier0.ekpack < 95 KB, CATSS grc JER 31:31, NT SIL 2016 SHA-256 + batoop, and 5-corpus exact 31,102 Rayon + P8 bipartite");
}
