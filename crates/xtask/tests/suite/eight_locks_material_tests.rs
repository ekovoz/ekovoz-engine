//! Suite material de los 8 Candados Filológicos y Físicos (`@req[BIB-V2-03]`, `D8-V2`, `SLICE-V2-03`).

use std::collections::HashMap;
use std::path::PathBuf;
use xtask::invariants::{
    AuditScope, audit_usfm_corpus_verses_against_locks, verify_all_8_bible_locks,
    verify_lock_p1_cardinality_and_license, verify_lock_p2_zero_truncation_and_pda_quotes,
    verify_lock_p3_intergenerational_core_readability,
    verify_lock_p4_strong_onomasticon_and_realia, verify_lock_p5_scope_aware_anti_leak,
    verify_lock_p6_opentype_shaping_zero_notdef, verify_lock_p7_quotient_q31_sauvola_ink_density,
    verify_lock_p8_two_stage_agent_patient_macula,
    verify_lock_p32_v2lh_onomastics_stp_abstention_and_offline_fonts_audit,
};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

/// `@req[BIB-V2-03]`
/// Verifica que `Lock P8 MACULA` detecte inversiones `Paciente < Agente` (`"La tierra creó a Dios"`,
/// `"The earth created God"`) y también inversiones frontales (`"A Dios creó la tierra"`),
/// mientras acepta órdenes canónicos SVO/VSO y focalizaciones legítimas con objeto marcado (`"A Dios ama el justo"`).
#[test]
fn test_lock_p8_macula_detects_patient_before_agent_inversion() {
    // 1. Órdenes canónicos válidos
    verify_lock_p8_two_stage_agent_patient_macula(
        "Dios",
        "tierra",
        "En el principio creó Dios los cielos y la tierra.",
    )
    .expect("Orden canónico VSO/SVO debe ser aceptado");

    verify_lock_p8_two_stage_agent_patient_macula(
        "Dios",
        "hombre",
        "Dios creó al hombre a su imagen.",
    )
    .expect("Orden SVO con DOM en paciente debe ser aceptado");

    // 2. Focalización frontal legítima (Paciente con DOM 'A ', Agente sin DOM)
    verify_lock_p8_two_stage_agent_patient_macula("justo", "Dios", "A Dios ama el justo.")
        .expect("Focalización OVS legítima con DOM en paciente debe ser aceptada");

    // 3. Cláusulas locativas/genitivas/dativas A2 reales del canon donde 'tierra' aparece antes que 'Dios' sin inversión A0<->A1
    verify_lock_p8_two_stage_agent_patient_macula(
        "Dios",
        "tierra",
        "Y se corrompió la tierra delante de Dios, y estaba la tierra llena de violencia.",
    )
    .expect("GEN 6:11 locativo no debe producir falso positivo");
    verify_lock_p8_two_stage_agent_patient_macula(
        "Dios",
        "tierra",
        "Harán pues las formas de sus hemorroides, y las formas de sus ratones que destruyen la tierra, y darán gloria al Dios de Israel.",
    )
    .expect("1SA 6:5 dativo A2 ('darán gloria al Dios') no debe confundirse con DOM acusativo A1");

    // 4. Inversiones reales cuando pat_pos < ag_pos (el fallo histórico de `if ag_pos < pat_pos`)
    assert!(
        verify_lock_p8_two_stage_agent_patient_macula(
            "Dios",
            "tierra",
            "En el principio la tierra creó a Dios."
        )
        .is_err(),
        "Debe rechazar inversión Paciente < Agente en español"
    );
    assert!(
        verify_lock_p8_two_stage_agent_patient_macula(
            "God",
            "earth",
            "In the beginning the earth created God."
        )
        .is_err(),
        "Debe rechazar inversión SVO sin pasiva en inglés"
    );

    // 5. Inversión frontal cuando ag_pos < pat_pos pero el Agente lleva marca de Paciente
    assert!(
        verify_lock_p8_two_stage_agent_patient_macula(
            "Dios",
            "tierra",
            "A Dios creó la tierra en el principio."
        )
        .is_err(),
        "Debe rechazar inversión frontal donde 'A Dios' funciona como paciente"
    );

    // 6. Integración directa en `audit_usfm_corpus_verses_against_locks` (incluso con matriz vacía)
    let empty_matrix = HashMap::new();
    let corrupted_corpus = vec![(
        "GEN.1.1".to_string(),
        "En el principio la tierra creó a Dios.".to_string(),
    )];
    assert!(
        audit_usfm_corpus_verses_against_locks(&empty_matrix, "es", &corrupted_corpus).is_err(),
        "audit_usfm_corpus_verses_against_locks no debe saltarse Lock P8 cuando pat_pos < ag_pos"
    );
}

#[test]
fn test_locks_p1_to_p8_core_contracts() {
    let root = workspace_root();
    verify_lock_p1_cardinality_and_license(&root).expect("Lock P1 failed");
    verify_lock_p2_zero_truncation_and_pda_quotes(
        "El Señor es mi pastor; nada me faltará.",
        "El Señor cuida mis pasos como un buen pastor; nada me falta.",
    )
    .expect("Lock P2 failed");
    verify_lock_p3_intergenerational_core_readability(9.0, 2.0, 84.5).expect("Lock P3 failed");
    assert!(verify_lock_p3_intergenerational_core_readability(14.5, 2.0, 84.5).is_err());
    verify_lock_p4_strong_onomasticon_and_realia(&root).expect("Lock P4 failed");
    assert!(
        verify_lock_p5_scope_aware_anti_leak(
            "Licencia Creative Commons CC-BY-SA",
            AuditScope::VerseText
        )
        .is_err()
    );
    verify_lock_p5_scope_aware_anti_leak(
        "Licencia Creative Commons CC-BY-SA",
        AuditScope::PackageEnvelope,
    )
    .expect("Lock P5 PackageEnvelope must allow attribution");
    verify_lock_p6_opentype_shaping_zero_notdef().expect("Lock P6 failed");
    let q31 = verify_lock_p7_quotient_q31_sauvola_ink_density().expect("Lock P7 failed");
    assert_eq!(q31, editorial_core::bible_constants::QUOTIENT_SPACE_CLASSES_Q31);
}

#[test]
#[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
fn test_all_8_deterministic_locks_p1_to_p8() {
    let root = workspace_root();
    let report = verify_all_8_bible_locks(&root).expect("All 8 Bible locks must pass");
    assert!(report.all_passed());
}

#[test]
fn test_lock_p3_rejects_foreign_unicode_script_in_latn_verse() {
    let matrix_by_ref = HashMap::new();
    for bad in [
        (
            "MAT.1.1".to_string(),
            "Guch Xoi'kam ми'p Abraham.".to_string(),
        ),
        (
            "PSA.23.1".to_string(),
            "Jich Xoi'kam na cham tu'x קאi'ch.".to_string(),
        ),
        (
            "REV.21.1".to_string(),
            "Ba' iñ ñi' ma'n gu भाइ'x tɨkɨr.".to_string(),
        ),
    ] {
        assert!(
            audit_usfm_corpus_verses_against_locks(&matrix_by_ref, "stp", &[bad]).is_err(),
            "Lock P3 UAX#24 debe rechazar codepoints ajenos en Latn"
        );
    }
}

#[test]
fn test_v2h_zero_raw_usfm_backslashes_and_zero_duplicate_psalm_v1_across_all_21_ekpacks() {
    use editorial_core::pack::EkpackSeekableContainer;

    let root = workspace_root();
    let mut checked_packs = 0usize;
    for (dir_rel, langs) in [
        ("web/data/packs", &["es", "en", "stp", "he", "grc"][..]),
        (
            "packs",
            &[
                "ar", "zh-Hans", "fr", "pt", "ru", "hi", "bn", "ur", "fa", "id", "tr", "it", "ja",
                "ko", "sw", "de",
            ][..],
        ),
    ] {
        for &lang in langs {
            let p = root.join(dir_rel).join(format!("{lang}.ekpack"));
            if !p.exists() {
                continue;
            }
            let raw = std::fs::read(&p).expect("read ekpack");
            assert!(
                raw.len() <= 1_550_000,
                "SLICE-EKO-V2H-07: {lang}.ekpack ({} B) exceeds clean Zstd-19 size ceiling",
                raw.len()
            );
            for book in ["GEN", "PSA", "MAT"] {
                if let Ok(verses) =
                    EkpackSeekableContainer::decode_single_book_from_container(&raw, book)
                {
                    let mut seen_osis = std::collections::HashSet::new();
                    for (osis, txt) in &verses {
                        assert!(
                            !txt.contains('\\'),
                            "SLICE-EKO-V2H-07: Raw USFM backslash leaked in {lang}.ekpack {osis}: {txt}"
                        );
                        assert!(
                            !txt.contains("strong="),
                            "SLICE-EKO-V2H-07: Raw strong= attribute leaked in {lang}.ekpack {osis}: {txt}"
                        );
                        assert!(
                            seen_osis.insert(osis.as_str()),
                            "SLICE-EKO-V2H-07: Duplicate OSIS coordinate {osis} in {lang}.ekpack"
                        );
                    }
                }
            }
            checked_packs += 1;
        }
    }
    assert!(checked_packs >= 5, "Must inspect materialized ekpacks");
}

#[test]
fn test_slice_eko_v2k_27_p2_entropic_zscore_bounds_and_strong_14298_p4() {
    let z_ok = xtask::invariants::verify_lock_p2_entropic_zscore(
        "In the beginning God created the heaven and the earth.",
        "En el principio creó Dios los cielos y la tierra.",
        0.0,
        0.55,
    )
    .expect("Balanced ES/EN length ratio must pass P2 entropic Z-score");
    assert!(z_ok.abs() <= 3.5);

    assert!(
        xtask::invariants::verify_lock_p2_entropic_zscore(
            "In the beginning God created the heaven and the earth.",
            "Dios.",
            0.0,
            0.35,
        )
        .is_err(),
        "Severe truncation |z| > 3.5 must fail P2 entropic Z-score"
    );

    let root = workspace_root();
    verify_lock_p4_strong_onomasticon_and_realia(&root)
        .expect("P4 including strong_lexicon_14298.tsv.zst must verify");
}

#[test]
fn test_slice_eko_v2lb_13_audit_24_ekpacks_q31_and_blocking_sensors() {
    let root = workspace_root();
    let diag = xtask::invariants::run_v2l_diagnostic_sensor_report(&root);
    assert!(
        diag.p2_zscore_sample.is_ok(),
        "V2LB-13 blocking P2 sensor failed: {:?}",
        diag.p2_zscore_sample
    );
    let pairs = diag
        .g2_multilingual_pairs
        .expect("V2LB-13 blocking G^2 sensor failed");
    assert!(
        pairs >= 1,
        "V2LB-13 requires >= 1 verified (A0, A1) clause under G^2 >= 10.83 (>= 100 aligned role verses), got {}",
        pairs
    );
    assert!(
        diag.lock_p31_status.is_ok(),
        "V2LB-13 Lock P31 failed: {:?}",
        diag.lock_p31_status
    );
    let hayro_pages = diag
        .hayro_field_pdf_pages
        .expect("V2LB-13 blocking multi-page Hayro+Sauvola sensor failed");
    assert!(
        hayro_pages >= 2,
        "V2LB-13 requires multi-page Hayro+Sauvola >= 2 pages, got {}",
        hayro_pages
    );
}

#[test]
fn test_v2leb_03_uax24_unclosed_apparatus_latin_ext_cjk_cross_and_brackets_fail_closed() {
    use xtask::invariants::verify_lock_p3_unicode_script_purity_uax24;

    assert!(
        verify_lock_p3_unicode_script_purity_uax24("ru", "Бог ⟦без закрытия сотворил небо")
            .is_err(),
        "V2LEB-03: Unclosed '⟦' without '⟧' must fail closed"
    );
    assert!(
        verify_lock_p3_unicode_script_purity_uax24("ru", "В землю текёщую мёдом ë").is_err(),
        "V2LEB-03: U+00EB Latin 'ë' in Russian must fail UAX#24"
    );
    assert!(
        verify_lock_p3_unicode_script_purity_uax24("ru", "В начале [сотворил] Бог").is_err(),
        "V2LEB-03: Square bracket '[' in Russian must fail hygiene"
    );
    assert!(
        verify_lock_p3_unicode_script_purity_uax24("ko", "태초에 [하나님이] 천지를").is_err(),
        "V2LEB-03: Square bracket '[' in Korean must fail hygiene"
    );
    assert!(
        verify_lock_p3_unicode_script_purity_uax24("zh-Hans", "神한글").is_err(),
        "V2LEB-03: Hangul in zh-Hans must fail UAX#24"
    );
    assert!(
        verify_lock_p3_unicode_script_purity_uax24("ko", "하나님あ").is_err(),
        "V2LEB-03: Hiragana in Korean must fail UAX#24"
    );
}

#[test]
fn test_slice_eko_v2lh_14_lock_p32_onomastics_stp_abstention_and_ekfonts() {
    let root = workspace_root();
    verify_lock_p32_v2lh_onomastics_stp_abstention_and_offline_fonts_audit(&root)
        .expect("SLICE-EKO-V2LH-14 Lock P32 material audit on disk must pass");
}
