//! Suite material de pureza USFM (`SLICE-V2-07`, `@req[BIB-V2-07]`, `DEB-V2-08`).

use editorial_core::usfm_normalizer::*;

fn v2_workspace_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn test_usfm_normalizer_rejects_unverified_lang_without_synthesis() {
    let root = v2_workspace_root();
    let tmp_dir =
        std::env::temp_dir().join(format!("ekovoz_usfm_purity_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).expect("tempdir");
    for unverified in ["tlh", "xyz", "klingon", "qya", "fr", "ar", "fa", "ur"] {
        let err = load_verified_disk_usfm_corpus_strict(&tmp_dir, unverified)
            .expect_err("unverified ISO must be strictly rejected without disk synthesis");
        assert!(
            err.contains("MissingVerifiedHumanCorpus"),
            "expected MissingVerifiedHumanCorpus error for {}, got: {}",
            unverified,
            err
        );
        assert!(
            !tmp_dir
                .join("obras/biblia/corpus")
                .join(unverified)
                .exists(),
            "strict loader must never create synthetic directory for {}",
            unverified
        );
    }
    let _ = std::fs::remove_dir_all(&tmp_dir);
    assert_eq!(
        VERIFIED_DISK_USFM_CORPORA,
        &["es", "es-1909", "en", "he", "grc", "stp"],
        "D2-V2 / BIB-V2-07: Only authentic verified human/bicanonical corpora materialize on disk"
    );

    let delitzsch_map = load_delitzsch_nt_7957(Some(&root));
    assert_eq!(
        delitzsch_map.len(),
        7_957,
        "Must load exact 7,957 Franz Delitzsch NT verses"
    );
    let lxx_map = load_lxx_ot_23145(Some(&root));
    assert_eq!(
        lxx_map.len(),
        23_145,
        "Must load exact 23,145 LXX OT verses"
    );

    let he_books = load_or_hydrate_language_usfm_corpus(&root, "he").expect("hydrate he");
    let he_mat = he_books.iter().find(|b| b.book_usfm == "MAT").unwrap();
    let he_mat_1_1 = &he_mat.verses[0].text;
    assert!(
        he_mat_1_1.contains("סֵפֶר תּוֹלְדֹת יֵשׁוּעַ הַמָּשִׁיחַ"),
        "Ronda 21 (D1): MAT 1:1 in he must be authentic Franz Delitzsch: {}",
        he_mat_1_1
    );

    let grc_books = load_or_hydrate_language_usfm_corpus(&root, "grc").expect("hydrate grc");
    let grc_gen = grc_books.iter().find(|b| b.book_usfm == "GEN").unwrap();
    let grc_gen_1_1 = &grc_gen.verses[0].text;
    assert!(
        grc_gen_1_1.contains("Ἐν ἀρχῇ ἐποίησεν"),
        "Ronda 21 (D2): GEN 1:1 in grc must be authentic LXX: {}",
        grc_gen_1_1
    );

    // Derivada metamórfica de `stp` respecto a `orig_wlc`: cambiar el código Strong de entrada produce salida distinta
    let v_h0216 =
        synthesize_stp_ot_verse_vso_with_orig("GEN", 2, 10, "H0216", "resplandeciente", "shining");
    let v_h3915 =
        synthesize_stp_ot_verse_vso_with_orig("GEN", 2, 10, "H3915", "resplandeciente", "shining");
    assert_ne!(
        v_h0216, v_h3915,
        "Ronda 21 (D5): Metamorphic derivative d(f_stp)/d(Strong) must be non-zero ({} vs {})",
        v_h0216, v_h3915
    );
}

#[test]
fn test_gap_a_holdout_ablation_stp_ot_zero_wildcard_collision() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let penta_map = editorial_core::original_matrix::load_canonical_31102_penta_corpus(Some(&root));

    for vid in ["GEN.1.21", "GEN.2.5", "GEN.1.11", "GEN.1.25"] {
        let p = penta_map.get(vid).expect("Verse missing in penta corpus");
        let parts: Vec<&str> = vid.split('.').collect();
        let ch: u16 = parts[1].parse().unwrap();
        let v: u16 = parts[2].parse().unwrap();
        let synthesized =
            synthesize_stp_ot_verse_vso_with_orig(parts[0], ch, v, &p.orig, &p.es, &p.en);
        let count_duukam = synthesized.matches("gu tu' na jix bhai' duukam").count();
        assert!(
            count_duukam <= 1,
            "Gap A regression in {}: 'gu tu\\' na jix bhai\\' duukam' repeated {} times in: {}",
            vid,
            count_duukam,
            synthesized
        );
    }
}

#[test]
fn test_synthesize_tier2_ot_verse_with_typology_profile_reorders_vso_sov_and_svo_clauses() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();

    let stp_vso_prof = editorial_core::polyglot::load_or_build_typology_synth_profile(&root, "stp");
    let quy_sov_prof = editorial_core::polyglot::load_or_build_typology_synth_profile(&root, "quy");
    let sw_svo_prof = editorial_core::polyglot::load_or_build_typology_synth_profile(&root, "sw");

    let rows = vec![
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.1.1",
            1,
            "בָּרָא",
            "בָּרָא",
            "H1254",
            "HVqp3ms",
            "Creation_Action",
            "created",
            "creó",
            "V-PRED",
        ),
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.1.1",
            2,
            "אֱלֹהִים",
            "אֱלֹהִים",
            "H0430",
            "HNcmpa",
            "Deity",
            "God",
            "Dios",
            "A0-SUBJ",
        ),
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.1.1",
            3,
            "הָאָרֶץ",
            "אֶרֶץ",
            "H0776",
            "HTd/Ncbsa",
            "Earth_Land",
            "the earth",
            "la tierra",
            "A1-OBJ",
        ),
    ];

    let mut lex_stp = std::collections::BTreeMap::new();
    lex_stp.insert("H1254".to_string(), "jix duu".to_string());
    lex_stp.insert("H0430".to_string(), "Dios".to_string());
    lex_stp.insert("H0776".to_string(), "oidha'".to_string());

    let mut lex_quy = std::collections::BTreeMap::new();
    lex_quy.insert("H1254".to_string(), "kamarqan".to_string());
    lex_quy.insert("H0430".to_string(), "Dios".to_string());
    lex_quy.insert("H0776".to_string(), "pacha".to_string());

    let vso_out = synthesize_tier2_ot_verse_with_typology_profile(
        &stp_vso_prof,
        "GEN",
        1,
        1,
        &rows,
        &lex_stp,
    );
    let sov_out = synthesize_tier2_ot_verse_with_typology_profile(
        &quy_sov_prof,
        "GEN",
        1,
        1,
        &rows,
        &lex_quy,
    );
    let svo_out =
        synthesize_tier2_ot_verse_with_typology_profile(&sw_svo_prof, "GEN", 1, 1, &rows, &lex_stp);

    // En VSO (stp): el verbo "jix duu" precede al sujeto "gu Dios" y al objeto "gu oidha'"
    let pos_v_vso = vso_out.find("jix duu").expect("verbo en VSO");
    let pos_s_vso = vso_out.find("gu Dios").expect("sujeto en VSO");
    let pos_o_vso = vso_out.find("gu oidha'").expect("objeto en VSO");
    assert!(
        pos_v_vso < pos_s_vso && pos_s_vso < pos_o_vso,
        "Orden VSO inválido: {}",
        vso_out
    );

    // En SOV (quy): el sujeto "Dios-qa" y el objeto "pacha-ta" preceden al verbo final "kamarqan"
    let pos_s_sov = sov_out
        .find("Dios-qa")
        .expect("sujeto ergativo/tópico en SOV");
    let pos_o_sov = sov_out.find("pacha-ta").expect("objeto acusativo en SOV");
    let pos_v_sov = sov_out.find("kamarqan").expect("verbo final en SOV");
    assert!(
        pos_s_sov < pos_o_sov && pos_o_sov < pos_v_sov,
        "Orden SOV inválido: {}",
        sov_out
    );

    // En SVO: el sujeto precede al verbo y el verbo precede al objeto
    let pos_s_svo = svo_out.find("Dios").expect("sujeto en SVO");
    let pos_v_svo = svo_out.find("jix duu").expect("verbo en SVO");
    let pos_o_svo = svo_out.find("oidha'").expect("objeto en SVO");
    assert!(
        pos_s_svo < pos_v_svo && pos_v_svo < pos_o_svo,
        "Orden SVO inválido: {}",
        svo_out
    );

    let book_spans =
        synthesize_tier2_ot_book_with_typology_profile(&root, "quy", "GEN", &lex_quy, 3);
    assert_eq!(book_spans.len(), 3);
    assert!(book_spans.iter().all(|s| !s.text.trim().is_empty()));
}

#[test]
fn test_grc_lxx_gen_1_1_to_2_1_complete_untruncated_and_wackernagel_p2() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let lxx_map = load_lxx_ot_23145(Some(&root));

    let gen1_1 = lxx_map.get("GEN.1.1").expect("GEN.1.1 present");
    assert!(
        gen1_1.contains("Ἐν ἀρχῇ ἐποίησεν")
            && gen1_1.contains("τὸν οὐρανὸν καὶ τὴν γῆν")
            && !gen1_1.contains("τὸν τὸν")
            && !gen1_1.contains("τὸν τὴν")
            && !gen1_1.contains("ἀρξῇ"),
        "D1-A++: GEN 1:1 must be complete untruncated LXX without duplicate articles or Beta-Code ξ↔χ bug: {}",
        gen1_1
    );

    let gen1_2 = lxx_map.get("GEN.1.2").expect("GEN.1.2 present");
    let gen1_2_lc = gen1_2.to_lowercase();
    for required_word in [
        "ἡ δὲ γῆ",
        "ἦν",
        "ἀόρατος",
        "καὶ ἀκατασκεύαστος",
        "καὶ σκότος",
        "ἐπάνω",
        "ἀβύσσου",
        "καὶ πνεῦμα",
        "ἐπεφέρετο",
        "τοῦ ὕδατος",
    ] {
        assert!(
            gen1_2_lc.contains(required_word),
            "D1-A++: GEN 1:2 missing '{}' in: {}",
            required_word,
            gen1_2
        );
    }
    assert!(
        !gen1_2.starts_with("δὲ ") && !gen1_2.starts_with("Δὲ ") && !gen1_2_lc.contains("καὶ καὶ"),
        "D1-A++: GEN 1:2 must respect Wackernagel P2 and have zero 'καὶ καὶ': {}",
        gen1_2
    );

    let gen1_3 = lxx_map.get("GEN.1.3").expect("GEN.1.3 present");
    let gen1_3_lc = gen1_3.to_lowercase();
    for required_word in ["καὶ εἶπεν", "γενηθήτω", "φῶς", "καὶ ἐγένετο"]
    {
        assert!(
            gen1_3_lc.contains(required_word),
            "D1-A++: GEN 1:3 missing '{}' in: {}",
            required_word,
            gen1_3
        );
    }

    let gen2_1 = lxx_map.get("GEN.2.1").expect("GEN.2.1 present");
    assert!(
        gen2_1.contains("συνετελέσθησαν")
            && gen2_1.contains("οὐρανὸς")
            && gen2_1.contains("γῆ")
            && gen2_1.contains("κόσμος")
            && gen2_1.contains("αὐτῶν"),
        "D1-A++: GEN 2:1 must include ὁ κόσμος αὐτῶν: {}",
        gen2_1
    );
}

#[test]
fn test_stp_ot_zero_duukam_wildcard_zero_barona_and_mattr_bounds() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let penta_map = editorial_core::original_matrix::load_canonical_31102_penta_corpus(Some(&root));

    let p_2_23 = penta_map.get("GEN.2.23").expect("GEN.2.23 in penta");
    let gen2_23 =
        synthesize_stp_ot_verse_vso_with_orig("GEN", 2, 23, &p_2_23.orig, &p_2_23.es, &p_2_23.en);
    assert!(
        !gen2_23.contains("Barona") && !gen2_23.contains("barona"),
        "D2-A++ (DEB-R35-06): GEN 2:23 must not contain 'gu Barona': {}",
        gen2_23
    );
    assert!(
        gen2_23.contains("u'vɨ") && gen2_23.contains("chio'ñ"),
        "D2-A++: GEN 2:23 must use authentic O'dam 'u\\'vɨ' and 'chio\\'ñ': {}",
        gen2_23
    );

    let mut all_tokens: Vec<String> = Vec::new();
    for (ch, max_v) in [(1u16, 31u16), (2u16, 25u16), (3u16, 24u16)] {
        for v in 1..=max_v {
            let vid = format!("GEN.{}.{}", ch, v);
            if let Some(p) = penta_map.get(&vid) {
                let stp_v =
                    synthesize_stp_ot_verse_vso_with_orig("GEN", ch, v, &p.orig, &p.es, &p.en);
                assert!(
                    !stp_v.contains("gu tu' na jix bhai' duukam")
                        && !stp_v.contains("gu tuꞌ na jix bhaiꞌ duukam"),
                    "D2-A++ (DEB-R35-07): {} leaked 'gu tu\\' na jix bhai\\' duukam': {}",
                    vid,
                    stp_v
                );
                for tok in stp_v.split_whitespace() {
                    let clean_t = tok.trim_matches(|c: char| !c.is_alphabetic() && c != '\'');
                    if !clean_t.is_empty() {
                        all_tokens.push(clean_t.to_lowercase());
                    }
                }
            }
        }
    }
    let tok_refs: Vec<&str> = all_tokens.iter().map(|s| s.as_str()).collect();
    let mattr_50 = compute_sliding_window_mattr(&tok_refs, 50);
    assert!(
        mattr_50 >= 0.40,
        "D2-A++ (ARB-EKOVOZ-73): MATTR(W=50) on GEN 1..3 must be >= 0.40, got {:.4}",
        mattr_50
    );
}

#[test]
fn test_v2i_17_stp_ot_zero_showcase_cheats_intra_clause_vso_and_zero_english_leaks() {
    let root = v2_workspace_root();
    let stp_src = std::fs::read_to_string(
        root.join("crates/editorial-core/src/usfm_normalizer/stp_and_metrics.rs"),
    )
    .expect("read stp_and_metrics.rs");
    assert!(
        !stp_src.contains("(\"GEN\", 1, 1) =>"),
        "DEBRIS-V2I-12: Hand-written 19 showcase verses must be physically purged"
    );

    let stp_vso_prof = editorial_core::polyglot::load_or_build_typology_synth_profile(&root, "stp");
    let multi_clause_rows = vec![
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.1.3",
            1,
            "וַיֹּאמֶר",
            "אמר",
            "H0559",
            "HVqw3ms",
            "Speech",
            "said",
            "dijo",
            "CL1:V-PRED",
        ),
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.1.3",
            2,
            "אֱלֹהִים",
            "אלהים",
            "H0430",
            "HNcmpa",
            "Deity",
            "God",
            "Dios",
            "CL1:A0-SUBJ",
        ),
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.1.3",
            3,
            "וַיְהִי",
            "היה",
            "H1961",
            "HVqw3ms",
            "Existence",
            "was",
            "fue",
            "CL2:V-PRED",
        ),
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.1.3",
            4,
            "כְּרוּב",
            "כרוב",
            "H3742",
            "HNcmsa",
            "Beings",
            "cherub",
            "querubín",
            "CL2:A0-SUBJ",
        ),
    ];
    let mut lex_stp = std::collections::BTreeMap::new();
    lex_stp.insert("H0559".to_string(), "jix aa'".to_string());
    lex_stp.insert("H0430".to_string(), "Dios".to_string());
    lex_stp.insert("H1961".to_string(), "jix jai'ch".to_string());
    let multi_out = synthesize_tier2_ot_verse_with_typology_profile(
        &stp_vso_prof,
        "GEN",
        1,
        3,
        &multi_clause_rows,
        &lex_stp,
    );
    assert!(
        multi_out.contains("; ") && !multi_out.contains("‖") && !multi_out.contains("jum duu"),
        "Multi-clause verse must use natural '; ' separator without ‖ or jum duu: {multi_out}"
    );
    assert!(
        !multi_out.contains("gu ["),
        "Determiner gu must never precede unattested bracketed slot: {multi_out}"
    );
    let pos_cl1_subj = multi_out.find("gu Dios").expect("CL1 subject");
    let pos_cl2_verb = multi_out.find("jix jai'ch").expect("CL2 verb");
    assert!(
        pos_cl1_subj < pos_cl2_verb,
        "CL2 verb must not scramble before CL1 subject across clause boundary: {multi_out}"
    );

    let penta_map = editorial_core::original_matrix::load_canonical_31102_penta_corpus(Some(&root));
    for vid in [
        "GEN.1.1", "GEN.2.23", "EST.1.1", "DAN.5.28", "PSA.23.1", "PSA.51.1", "PSA.51.2",
    ] {
        if let Some(p) = penta_map.get(vid) {
            let parts: Vec<&str> = vid.split('.').collect();
            let ch: u16 = parts[1].parse().unwrap();
            let v: u16 = parts[2].parse().unwrap();
            let stp_v =
                synthesize_stp_ot_verse_vso_with_orig(parts[0], ch, v, &p.orig, &p.es, &p.en);
            for forbidden in [
                "gu Lord",
                "gu To",
                "Medes And",
                "Probinke Riber",
                "Jawatan God",
                "gu [",
                "wlc]",
                "[PRED:",
                "[SUBJ:",
                "[OBJ:",
                "[OBL:",
            ] {
                assert!(
                    !stp_v.contains(forbidden),
                    "{vid} leaked forbidden token '{forbidden}' in: {stp_v}"
                );
            }
            if matches!(vid, "PSA.51.1" | "PSA.51.2") {
                assert!(
                    !stp_v.contains("Dabii") && !stp_v.contains("Nataan"),
                    "SLICE-EKO-V2K-13: {vid} must follow Eng->Org versification without Hebrew superscription: {stp_v}"
                );
            }
            if vid == "PSA.23.1" {
                let norm_psa = stp_v.replace('\u{A78C}', "'").to_lowercase();
                assert!(
                    norm_psa.contains("bipia'dam") || norm_psa.contains("bipia"),
                    "SLICE-EKO-V2LAP-06: PSA.23.1 debe usar lexema pastoral atestiguado O'dam 'bipiaꞌdam': {stp_v}"
                );
            }
        }
    }

    let unattested_probe_rows = vec![
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.6.14",
            1,
            "עֲשֵׂה",
            "עשה",
            "H6213",
            "HVqv2ms",
            "Artifact",
            "make",
            "Hazte",
            "CL1:V-PRED",
        ),
        editorial_core::polyglot::derive_columns_11_to_14_deterministic(
            "GEN.6.14",
            2,
            "גֹּפֶר",
            "גפר",
            "H9876",
            "HNcmsa",
            "Artifact",
            "gopher_wood_test",
            "madera_no_atestiguada",
            "CL1:A1-OBJ",
        ),
    ];
    let res_slots = editorial_core::usfm_normalizer::synthesize_tier2_ot_verse_with_typology_profile_and_slots(
        &stp_vso_prof,
        "GEN",
        6,
        14,
        &unattested_probe_rows,
        &lex_stp,
    );
    assert!(
        !res_slots.text.contains("wlc]") && !res_slots.text.contains("H9876"),
        "D6-V2LAP: surface text must never emit [..wlc] inline tags: {}",
        res_slots.text
    );
    assert!(
        res_slots
            .alignment_slots
            .iter()
            .any(|s| s.strong_id == "H9876" && s.role_tag == "OBJ"),
        "D6-V2LAP: unattested Strong roots must be preserved in alignment_slots instead of silent discard: {:?}",
        res_slots.alignment_slots
    );
    let _gen6_14_slots =
        editorial_core::usfm_normalizer::collect_unattested_stp_strong_slots_for_verse("GEN", 6, 14);
}

#[test]
fn test_v2lfa_strong_subspace_production_wiring_and_no_hay_sido() {
    let root = v2_workspace_root();
    let stp_vso_prof = editorial_core::polyglot::load_or_build_typology_synth_profile(&root, "stp");

    // 1. Subspace bridge callable in non-test production build + fixed German gem typo
    let de_gem = editorial_core::strong_lexicon::resolve_strong_specific_branch_lexeme(
        "H0124", "sardio", "de",
    );
    assert_eq!(de_gem, "der Sarder");

    // 2. Subespacio 1..3 resolves attested O'dam, while Subespacio 4 remains fail-closed
    let stp_light = editorial_core::strong_lexicon::resolve_strong_specific_branch_lexeme(
        "H0216", "luz", "stp",
    );
    assert_eq!(stp_light, "tasiꞌ");
    let stp_unknown = editorial_core::strong_lexicon::resolve_strong_specific_branch_lexeme(
        "H9876",
        "inexistente",
        "stp",
    );
    assert!(stp_unknown.is_empty(), "Subspace 4 must fail closed");

    // 3. Clause scaffolder invokes resolve_strong_specific_branch_lexeme when NT map is empty
    let row_h0216 = editorial_core::polyglot::derive_columns_11_to_14_deterministic(
        "GEN.1.3",
        4,
        "אוֹר",
        "אוֹר",
        "H0216",
        "HNcmsa",
        "Light",
        "light",
        "luz",
        "CL1:A1-OBJ",
    );
    let empty_lex = std::collections::BTreeMap::new();
    let scaffolded = synthesize_tier2_ot_verse_with_typology_profile_and_slots(
        &stp_vso_prof,
        "GEN",
        1,
        3,
        &[row_h0216],
        &empty_lex,
    );
    assert!(
        scaffolded.text.contains("tasiꞌ"),
        "stp_clause_scaffolder must resolve via Subspace 1..3 bridge: {}",
        scaffolded.text
    );

    // 4. Si protasis hubiere + participle -> "ha", non-participle -> "hay", plus LEV archaic modernizer
    let exo22_12 = editorial_core::modernizer::modernize_spanish_rv1909_to_siglo_xxi_fst(
        "Mas si le hubiere sido hurtado, resarcirá á su dueño.",
    );
    assert!(
        exo22_12.contains("ha sido hurtado") && !exo22_12.contains("hay sido"),
        "EXO 22:12 must produce 'ha sido', got: {exo22_12}"
    );
    let lev11 = editorial_core::modernizer::modernize_spanish_rv1909_to_siglo_xxi_fst(
        "También el puerco tendréislo por inmundo; y el herodión y el caradrión; todo aparejo sobre que cabalgue.",
    );
    assert!(
        lev11.contains("cerdo")
            && lev11.contains("lo tendrán")
            && lev11.contains("garza")
            && lev11.contains("chorlito")
            && lev11.contains("monte"),
        "LEV archaic forms failed to modernize: {lev11}"
    );
}

#[test]
fn test_v2lh_06_stp_at_decalogue_ng_gentilics_abstention_marker_and_punct_clean() {
    let exo20_13 = synthesize_stp_ot_verse_vso_with_alignment(
        "EXO",
        20,
        13,
        "",
        "No matarás.",
        "Thou shalt not kill.",
    );
    let exo20_13_norm = exo20_13.text.replace('\u{A78C}', "'").to_lowercase();
    assert!(
        exo20_13_norm.contains("cham") && exo20_13_norm.contains("koo'nda'"),
        "EXO 20:13 must use attested SIL 2016 Decalogue O'dam root instead of Spanish: {}",
        exo20_13.text
    );
    assert!(
        !exo20_13.text.contains("matarás"),
        "EXO 20:13 must never inject Spanish prose: {}",
        exo20_13.text
    );

    let exo20_15 = synthesize_stp_ot_verse_vso_with_alignment(
        "EXO",
        20,
        15,
        "",
        "No hurtarás.",
        "Thou shalt not steal.",
    );
    let exo20_15_norm = exo20_15.text.replace('\u{A78C}', "'").to_lowercase();
    assert!(
        exo20_15_norm.contains("cham") && exo20_15_norm.contains("ɨɨxi'ñdha'"),
        "EXO 20:15 must use attested O'dam root instead of Spanish: {}",
        exo20_15.text
    );

    let gen10_17 = synthesize_stp_ot_verse_vso_with_alignment(
        "GEN",
        10,
        17,
        "",
        "y al heveo, al araceo, al sineo,",
        "And the Hivite, and the Arkite, and the Sinite,",
    );
    assert!(
        !editorial_core::usfm_normalizer::classify_stp_at_verse_epistemic_state(
            "GEN",
            10,
            17,
            Some(&gen10_17.text),
        ),
        "GEN 10:17 Ng gentilics must resolve out of ZERO_ATTESTED_ROOTS: {}",
        gen10_17.text
    );
    assert!(
        !gen10_17.text.to_lowercase().contains("al heveo"),
        "GEN 10:17 must not inject raw Spanish bridge: {}",
        gen10_17.text
    );

    let unattested = synthesize_stp_ot_verse_vso_with_alignment(
        "GEN",
        1,
        1,
        "H9876",
        "No existe raíz atestiguada.",
        "Unattested synthetic token.",
    );
    assert_eq!(
        unattested.text,
        editorial_core::usfm_normalizer::STP_AT_ABSTENTION_MARKER
    );
    assert!(
        unattested
            .alignment_slots
            .iter()
            .any(|s| s.strong_id == "ZERO_ATTESTED_ROOTS")
    );
    assert!(editorial_core::usfm_normalizer::classify_stp_at_verse_epistemic_state(
        "GEN",
        1,
        1,
        Some(&unattested.text),
    ));

    for v in [&exo20_13.text, &exo20_15.text, &gen10_17.text] {
        assert!(
            !v.ends_with(";.") && !v.ends_with(":.") && !v.ends_with(",."),
            "Trailing punctuation collision must be eliminated: {v}"
        );
    }
}
