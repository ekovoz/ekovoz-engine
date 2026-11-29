//! Suite Metamórfica y Guardas Anti-Goodhart (`MR-P8`, `MR-Morph-C09`, `MR-Sauvola`, AST Guard `D13-V2K+`, `SLICE-EKO-V2K-28`).

use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn test_mr_p8_agent_patient_permutation_kills_mutants_fail_closed() {
    // MR-P8: permutar Agente <-> Paciente (A0 <-> A1) en una cláusula transitiva activa
    // debe producir Err(...) determinista tanto en el solver P8 directo como en G^2 multilingüe.
    xtask::invariants::verify_bipartite_agent_patient_stack_p8(
        "Dios",
        "tierra",
        "En el principio creó Dios los cielos y la tierra.",
    )
    .expect("Orden canónico activo debe pasar P8");

    assert!(
        xtask::invariants::verify_bipartite_agent_patient_stack_p8(
            "Dios",
            "tierra",
            "En el principio la tierra creó a Dios.",
        )
        .is_err(),
        "MR-P8 debe matar al mutante invertido Agente <-> Paciente en español"
    );

    let role_verses = vec![
        ("GEN.1.1".to_string(), vec!["H0430".to_string()], vec!["H0776".to_string()]),
        ("GEN.1.2".to_string(), vec!["H0430".to_string()], vec!["H0776".to_string()]),
        ("GEN.1.3".to_string(), vec!["H0430".to_string()], vec!["H8064".to_string()]),
        ("GEN.1.4".to_string(), vec!["H4325".to_string()], vec!["H0776".to_string()]),
        ("1KI.5.1".to_string(), vec!["H4428".to_string()], vec!["H5971".to_string()]),
    ];
    let valid_en = vec![
        ("GEN.1.1".to_string(), "God created earth.".to_string()),
        ("GEN.1.2".to_string(), "God formed earth.".to_string()),
        ("GEN.1.3".to_string(), "God made the heaven above.".to_string()),
        ("GEN.1.4".to_string(), "The water covered earth completely.".to_string()),
        ("1KI.5.1".to_string(), "The king loved the people.".to_string()),
    ];
    let mutated_en = vec![
        ("GEN.1.1".to_string(), "The earth created God.".to_string()),
        ("GEN.1.2".to_string(), "God formed earth.".to_string()),
        ("GEN.1.3".to_string(), "God made the heaven above.".to_string()),
        ("GEN.1.4".to_string(), "The water covered earth completely.".to_string()),
        ("1KI.5.1".to_string(), "The king loved the people.".to_string()),
    ];
    let valid_verified =
        xtask::invariants::audit_p8_multilingual_corpus_with_g2(&role_verses, &valid_en, "en")
            .expect("MR-P8 multilingüe G^2 debe aprobar el corpus canónico sin inversión");
    assert!(
        valid_verified >= 2,
        "MR-P8 multilingüe G^2 debe auditar >= 2 cláusulas reales, obtuvo {}",
        valid_verified
    );
    assert!(
        xtask::invariants::audit_p8_multilingual_corpus_with_g2(&role_verses, &mutated_en, "en")
            .is_err(),
        "MR-P8 multilingüe G^2 debe rechazar permutación A0 <-> A1 sin absorción .is_ok()"
    );
}

#[test]
fn test_mr_morph_c09_spanish_irregular_future_prefix_composition() {
    // MR-Morph-C09: inflect(prefijo + raíz) == prefijo + inflect(raíz) en futuro yiqtol
    let pairs = [
        ("re", "tener"),
        ("man", "tener"),
        ("sos", "tener"),
        ("des", "hacer"),
        ("pro", "poner"),
        ("re", "poner"),
        ("pre", "venir"),
        ("con", "venir"),
    ];
    for (prefix, root) in pairs {
        let compound = format!("{}{}", prefix, root);
        let inf_root_3s =
            editorial_core::annotation_index::inflect_spanish_ot_gloss_with_morph(root, "H0000", "HVqi3ms");
        let inf_cmp_3s =
            editorial_core::annotation_index::inflect_spanish_ot_gloss_with_morph(&compound, "H0000", "HVqi3ms");
        assert_eq!(
            inf_cmp_3s,
            format!("{}{}", prefix, inf_root_3s),
            "MR-Morph-C09 composición fallida 3s para {} + {}",
            prefix,
            root
        );

        let inf_root_3p =
            editorial_core::annotation_index::inflect_spanish_ot_gloss_with_morph(root, "H0000", "HVqi3mp");
        let inf_cmp_3p =
            editorial_core::annotation_index::inflect_spanish_ot_gloss_with_morph(&compound, "H0000", "HVqi3mp");
        assert_eq!(
            inf_cmp_3p,
            format!("{}{}", prefix, inf_root_3p),
            "MR-Morph-C09 composición fallida 3p para {} + {}",
            prefix,
            root
        );
        assert!(
            !inf_cmp_3s.ends_with("erá") && !inf_cmp_3s.ends_with("irá"),
            "No debe emitir futuro sintético roto base_inf + á: {}",
            inf_cmp_3s
        );
    }
}

#[test]
fn test_mr_sauvola_and_anti_goodhart_ast_guards() {
    let root = workspace_root();

    // MR-Sauvola: 31 escrituras reales con contornos y rechazo de tofu al forzar fuente latina en hebreo
    let scripts_31 = xtask::invariants::verify_31_canonical_scripts_and_dk0_field_pdfs(&root)
        .expect("31 escrituras + contornos Bézier deben verificar");
    assert_eq!(scripts_31, 31);

    let charis = std::fs::read(root.join("assets/fonts/CharisSIL-Regular.ttf"))
        .expect("CharisSIL-Regular.ttf");
    assert!(
        editorial_typeset::font_outline_extractor::extract_unicode_char_flat_outline(&charis, 'ב')
            .is_none(),
        "MR-Sauvola: forzar fuente latina sobre glifo hebreo debe producir None (0 contornos)"
    );

    // Anti-Goodhart AST Guard: 0 violaciones en el workspace
    let violations = xtask::traceability::scan_anti_goodhart_invariants(&root);
    assert!(
        violations.is_empty(),
        "Guardas AST Anti-Goodhart detectaron regresiones: {:?}",
        violations
    );
}

#[test]
fn test_v2leb_07_syn_visitor_catches_ignore_reason_and_cfg_false_mute_tuples() {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("ekovoz_v2leb07_syn_{}_{}", std::process::id(), ts));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("crates/editorial-core/src")).unwrap();
    std::fs::create_dir_all(tmp.join("crates/xtask/src/invariants")).unwrap();

    // 1. Evasión clásica #[ignore = "motivo"], #[cfg(false)], todo!() y tupla muda () en #[test]
    let poisoned_rs = r#"
        #[test]
        #[ignore = "evadir suite"]
        fn test_evasion_ignore_reason() {
            assert_eq!(1, 1);
        }

        #[cfg(false)]
        fn helper_dead() {}

        #[test]
        fn test_mute_tuple() {
            ();
        }
    "#;
    std::fs::write(
        tmp.join("crates/editorial-core/src/bible_constants.rs"),
        poisoned_rs,
    )
    .unwrap();
    // Archivo con literal que contiene "#[ignore = ...]" NO debe dar falso positivo bajo syn::visit
    let safe_literal_rs = r##"
        pub fn doc_example() -> &'static str {
            "#[ignore = \"solo texto\"] #[cfg(false)] fn fake() { () }"
        }
    "##;
    std::fs::write(tmp.join("crates/xtask/src/traceability.rs"), safe_literal_rs).unwrap();
    // P8 .is_ok() dentro de #[cfg(test)] NO debe falsopositivar, pero fuera sí
    let inv_rs = concat!(
        "fn prod_bad() -> bool {\n",
        "    verify_bipartite_agent_patient_", "stack_p8(\"a\", \"b\", \"es\").is_ok()\n",
        "}\n",
        "#[cfg(test)]\nmod tests {\n",
        "    fn ok_in_test() -> bool { verify_bipartite_agent_patient_", "stack_p8(\"a\", \"b\", \"es\").is_ok() }\n",
        "}\n"
    );
    std::fs::write(tmp.join("crates/xtask/src/invariants/sample.rs"), inv_rs).unwrap();

    let v_placeholders = xtask::traceability::scan_for_placeholders(&tmp, true);
    assert!(
        v_placeholders.iter().any(|v| v.contains("forbidden #[ignore]")),
        "syn::visit must catch #[ignore = \"motivo\"]: {:?}",
        v_placeholders
    );
    assert!(
        v_placeholders.iter().any(|v| v.contains("cfg(false/any())")),
        "syn::visit must catch #[cfg(false)]: {:?}",
        v_placeholders
    );
    assert!(
        v_placeholders.iter().any(|v| v.contains("test_mute_tuple")),
        "syn::visit must catch empty/mute tuple #[test]: {:?}",
        v_placeholders
    );
    assert!(
        !v_placeholders.iter().any(|v| v.contains("traceability.rs")),
        "syn::visit must not false-positive on string literals: {:?}",
        v_placeholders
    );

    let v_goodhart = xtask::traceability::scan_anti_goodhart_invariants(&tmp);
    assert_eq!(
        v_goodhart.len(),
        1,
        "syn::visit P8 guard must flag production .is_ok() while allowing #[cfg(test)]: {:?}",
        v_goodhart
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
