//! Suite material de autenticidad Septuagintal `Swete 1909–1930` y purga de los 10 corpus sintéticos (`SLICE-V2-10`, `@req[BIB-V2-10]`).

use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn read_usfm_verse(usfm_path: & std::path::Path, target_ch: u16, target_v: u16) -> String {
    let raw = fs::read_to_string(usfm_path).expect("read usfm");
    let mut cur_c = 0u16;
    for line in raw.lines() {
        let ls = line.trim();
        if let Some(rest) = ls.strip_prefix(r"\c ") {
            cur_c = rest.trim().parse().unwrap_or(0);
        } else if cur_c == target_ch {
            let prefix = format!(r"\v {} ", target_v);
            if let Some(v_txt) = ls.strip_prefix(&prefix) {
                return v_txt.trim().to_string();
            }
        }
    }
    panic!("Missing {}:{} in {}", target_ch, target_v, usfm_path.display());
}

#[test]
fn test_grc_ot_continuous_lxx_inflection_and_zero_synthetic_tier1() {
    let root = workspace_root();

    // 1. Verificar que los 10 directorios sintéticos de Ronda 35 fueron erradicados de corpus/ y web/data/text/
    for synth in ["ar", "bn", "fa", "fr", "hi", "id", "pt", "ru", "ur", "zh-Hans"] {
        assert!(
            !root.join("obras/biblia/corpus").join(synth).exists(),
            "DEB-V2-11 regression: synthetic corpus directory '{}' still exists",
            synth
        );
        assert!(
            !root.join("web/data/text").join(synth).exists(),
            "DEB-V2-11 regression: synthetic web text directory '{}' still exists",
            synth
        );
    }

    // 2. Verificar fuentes fijadas de Swete 1909–1930 en sources_manifest.toml
    let manifest = xtask::fetch_sources::load_sources_manifest(&root).expect("sources_manifest.toml");
    assert!(manifest.get("lxx_swete_1930_versification_csv").is_some());
    assert!(manifest.get("lxx_swete_1930_words_csv").is_some());

    // 3. Verificar griego continuo flexionado real de Henry Barclay Swete en GEN 3:1, PSA 23:1 e ISA 53:4
    let grc_dir = root.join("obras/biblia/corpus/grc");
    let gen3_1 = read_usfm_verse(&grc_dir.join("01_GEN.usfm"), 3, 1);
    assert!(
        (gen3_1.contains("παραδείσου") || gen3_1.contains("ἀγροῦ") || gen3_1.contains("κήπου"))
            && !gen3_1.contains("τοῦ κῆπος")
            && !gen3_1.contains("τῶν ἀγρός"),
        "GEN 3:1 must have inflected genitive without nominative lemma salad: {}",
        gen3_1
    );

    let psa23_1 = read_usfm_verse(&grc_dir.join("19_PSA.usfm"), 23, 1);
    assert!(
        psa23_1.contains("οὐδέν με ὑστερήσει"),
        "PSA 23:1 (LXX Ps 22:1 Swete) must preserve negation 'οὐδέν με ὑστερήσει', got: {}",
        psa23_1
    );

    let isa53_4 = read_usfm_verse(&grc_dir.join("23_ISA.usfm"), 53, 4);
    assert!(
        isa53_4.contains("ἐλογισάμεθα") && !isa53_4.contains("ἐλογ ") && !isa53_4.contains("λογίζομαι"),
        "ISA 53:4 must contain full inflected 'ἐλογισάμεθα' without truncated 'ἐλογ' or 1sg lemma: {}",
        isa53_4
    );

    // 4. SRGNT en 40_MAT..66_REV intacto y catálogo web honesto (solo los 6 registros verificados)
    let rom1_1 = read_usfm_verse(&grc_dir.join("45_ROM.usfm"), 1, 1);
    assert!(rom1_1.contains("Παῦλος"));

    let specs = xtask::web_data::web_lang_specs();
    assert_eq!(specs.len(), 6);
    let catalog = xtask::web_data::build_catalog(&specs);
    let langs = catalog["languages"].as_array().expect("languages array");
    assert_eq!(langs.len(), 6);
}

#[test]
fn test_slice_eko_v2k_26_g2_symmetric_anchors_fail_closed_multilingual_p8_and_31_outlines() {
    let root = workspace_root();

    // 1. 31/31 ISO 15924 canonical scripts + real SFNT outline contours (0 hardcoded + 3)
    let scripts_31 = xtask::invariants::verify_31_canonical_scripts_and_dk0_field_pdfs(&root)
        .expect("31 canonical scripts & SFNT outlines must verify");
    assert_eq!(scripts_31, 31);

    // 2. Symmetric eflomal/G^2 lexical anchor induction & multilingual fail-closed P8
    let strong_sets = vec![
        vec!["H0430".to_string(), "H0776".to_string()],
        vec!["H0430".to_string(), "H8064".to_string()],
        vec!["H0430".to_string(), "H0776".to_string()],
        vec!["H0776".to_string(), "H4325".to_string()],
        vec!["H4428".to_string(), "H5971".to_string()],
        vec!["H4428".to_string(), "H1004".to_string()],
    ];
    let target_en = vec![
        "In the beginning God created earth.".to_string(),
        "God made the heaven above.".to_string(),
        "God called the dry earth land.".to_string(),
        "The water covered earth completely.".to_string(),
        "The king led the people.".to_string(),
        "The king built a house.".to_string(),
    ];
    let anchors = xtask::invariants::induce_symmetric_lexical_anchors_g2(&strong_sets, &target_en, 2.0);
    assert!(
        anchors.iter().any(|a| a.strong_id == "H0430" && a.target_lemma == "god"),
        "G^2 must symmetrically align H0430 <-> god, got: {:?}",
        anchors
    );
    assert!(
        anchors.iter().any(|a| a.strong_id == "H0776" && a.target_lemma == "earth"),
        "G^2 must symmetrically align H0776 <-> earth, got: {:?}",
        anchors
    );

    let role_verses = vec![
        ("GEN.1.1".to_string(), vec!["H0430".to_string()], vec!["H0776".to_string()]),
        ("GEN.1.2".to_string(), vec!["H0430".to_string()], vec!["H0776".to_string()]),
        ("GEN.1.3".to_string(), vec!["H0430".to_string()], vec!["H8064".to_string()]),
        ("GEN.1.4".to_string(), vec!["H4325".to_string()], vec!["H0776".to_string()]),
        ("1KI.5.1".to_string(), vec!["H4428".to_string()], vec!["H5971".to_string()]),
    ];
    let ok_en = vec![
        ("GEN.1.1".to_string(), "In the beginning God created earth.".to_string()),
        ("GEN.1.2".to_string(), "God formed earth.".to_string()),
        ("GEN.1.3".to_string(), "God made the heaven above.".to_string()),
        ("GEN.1.4".to_string(), "The water covered earth completely.".to_string()),
        ("1KI.5.1".to_string(), "The king loved the people.".to_string()),
    ];
    let verified = xtask::invariants::audit_p8_multilingual_corpus_with_g2(&role_verses, &ok_en, "en")
        .expect("Valid English corpus must pass fail-closed G^2 P8");
    assert!(verified >= 2);

    let inverted_en = vec![
        ("GEN.1.1".to_string(), "In the beginning earth created God.".to_string()),
        ("GEN.1.2".to_string(), "God formed earth.".to_string()),
        ("GEN.1.3".to_string(), "God made the heaven above.".to_string()),
        ("GEN.1.4".to_string(), "The water covered earth completely.".to_string()),
        ("1KI.5.1".to_string(), "The king loved the people.".to_string()),
    ];
    assert!(
        xtask::invariants::audit_p8_multilingual_corpus_with_g2(&role_verses, &inverted_en, "en").is_err(),
        "Inverted English A0<->A1 ('earth created God') must fail closed without .is_ok() swallowing"
    );
}
