//! Suite material de la Fábrica Offline Doble-Ancla Siglo XXI (`SLICE-V2-11`, `@req[BIB-V2-11]`, `D2-V2`).

use editorial_core::modernizer::{
    DualAnchorPericopeBatch, DualAnchorPericopeBatchCompiler, DualAnchorVerseInput,
};
use editorial_core::polyglot::MatrixRow14;
use std::collections::BTreeMap;

fn make_row(vid: &str, strong: &str, gloss_es: &str) -> MatrixRow14 {
    MatrixRow14 {
        col01_verse_id: vid.to_string(),
        col02_word_idx: 1,
        col03_surface_original: "אֱלֹהִים".to_string(),
        col04_lemma: "אֱלֹהִים".to_string(),
        col05_strong_extended: strong.to_string(),
        col06_morph_code: "HNcmpa".to_string(),
        col07_semantic_domain: "Deity".to_string(),
        col08_gloss_en: "God".to_string(),
        col09_gloss_es: gloss_es.to_string(),
        col10_syntactic_clause_id: "PRED:A0".to_string(),
        col11_discourse_speech_act: "VOICE:DECLARATIVE_PREDICATION".to_string(),
        col12_pragmatic_focus_empathy: "FOCUS:UNMARKED".to_string(),
        col13_nsm_65_primitives: "∅".to_string(),
        col14_cultural_realia_flag: "∅".to_string(),
        col15_translit: "alhym".to_string(),
    }
}

#[test]
fn test_dual_anchor_pericope_batch_enforces_8_locks_and_mattr() {
    let verses = vec![
        DualAnchorVerseInput {
            verse_id: "RUT.1.16".to_string(),
            book_usfm: "RUT".to_string(),
            chapter: 1,
            verse: 16,
            anchor_a_matrix_rows: vec![make_row("RUT.1.16", "H0408", "no")],
            anchor_b_public_domain_text:
                "Y Rut respondió: No me ruegues que te deje, y me aparte de ti; porque dondequiera que tú fueres, iré yo, y dondequiera que vivieres, viviré. Tu pueblo será mi pueblo, y tu Dios mi Dios.".to_string(),
        },
        DualAnchorVerseInput {
            verse_id: "RUT.1.17".to_string(),
            book_usfm: "RUT".to_string(),
            chapter: 1,
            verse: 17,
            anchor_a_matrix_rows: vec![make_row("RUT.1.17", "H3068", "Señor")],
            anchor_b_public_domain_text:
                "Donde tú murieres, moriré yo, y allí seré sepultada; así me haga Jehová, y aun me añada, que sólo la muerte hará separación entre mí y ti.".to_string(),
        },
    ];

    let batch = DualAnchorPericopeBatch {
        batch_id: "RUT_01_16_17".to_string(),
        lang_code: "es".to_string(),
        pericope_ref: "RUT 1:16-17".to_string(),
        verses,
        rosetta_glossary: BTreeMap::new(),
        induced_rules: Vec::new(),
        allowed_cmap_ranges: vec![(0x0020, 0x024F), (0x2010, 0x2027)],
    };

    // 1. Compilación válida pasa los 8 candados, conserva "Rut", polaridad "No" y MATTR_50 >= 0.62
    let record = DualAnchorPericopeBatchCompiler::compile_batch(&batch, None)
        .expect("valid pericope batch must pass all 8 locks");
    assert!(record.verdict.all_8_passed());
    assert!(record.mattr_50 >= 0.62, "MATTR_50={}", record.mattr_50);
    assert!(record.verses[0].century21_text.contains("Rut"));
    assert!(record.verses[0].century21_text.to_lowercase().contains("no "));

    // 2. Derivada negativa: inversión de negación ("No me ruegues" -> omisión de "No") es bloqueada por Lock 5
    let mut bad_neg = BTreeMap::new();
    bad_neg.insert(
        "RUT.1.16".to_string(),
        "Y Rut respondió: Ruégame que te deje y me aparte de ti; donde tú vayas iré yo.".to_string(),
    );
    let err_neg = DualAnchorPericopeBatchCompiler::compile_batch(&batch, Some(&bad_neg))
        .expect_err("dropping negation must be rejected by Lock 5");
    assert!(err_neg.contains("lock5_negation_polarity_preserved: false"));

    // 3. Derivada negativa: lote > 20 versículos es rechazado por límite de perícopa
    let mut oversized = batch.clone();
    oversized.verses = (1..=21)
        .map(|v| DualAnchorVerseInput {
            verse_id: format!("GEN.1.{}", v),
            book_usfm: "GEN".to_string(),
            chapter: 1,
            verse: v,
            anchor_a_matrix_rows: vec![make_row(&format!("GEN.1.{}", v), "H0430", "Dios")],
            anchor_b_public_domain_text: format!("Versículo {} con vocabulario variado del relato.", v),
        })
        .collect();
    assert!(DualAnchorPericopeBatchCompiler::compile_batch(&oversized, None).is_err());

    // 4. Persistencia reanudable en tempdir() sin tocar árbol Git
    let tmp_dir = std::env::temp_dir().join(format!(
        "ekovoz_dual_anchor_test_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).expect("tempdir");
    let (ledger, path) =
        DualAnchorPericopeBatchCompiler::compile_and_persist_resumable_ledger(&tmp_dir, "es", &[batch])
            .expect("persist ledger");
    assert!(path.exists());
    assert_eq!(ledger.completed_batches.len(), 1);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_v2d_06_kripkean_rigid_designators_preserved_and_16th_century_prepositions_cleaned() {
    let verses = vec![
        DualAnchorVerseInput {
            verse_id: "GEN.22.14".to_string(),
            book_usfm: "GEN".to_string(),
            chapter: 22,
            verse: 14,
            anchor_a_matrix_rows: vec![
                make_row("GEN.22.14", "H3070", "Jehová-jireh"),
                make_row("GEN.22.14", "H3068", "Señor"),
            ],
            anchor_b_public_domain_text:
                "Y llamó Abraham el nombre de aquel lugar, Jehová-jireh. Por tanto se dice hoy: En el monte de Jehová será provisto.".to_string(),
        },
        DualAnchorVerseInput {
            verse_id: "EXO.6.3".to_string(),
            book_usfm: "EXO".to_string(),
            chapter: 6,
            verse: 3,
            anchor_a_matrix_rows: vec![make_row("EXO.6.3", "H3068", "Jehová")],
            anchor_b_public_domain_text:
                "Y aparecí a Abraham, a Isaac y a Jacob bajo el nombre de Dios Omnipotente, mas en mi nombre JEHOVÁ no me notifiqué a ellos.".to_string(),
        },
        DualAnchorVerseInput {
            verse_id: "EXO.8.29".to_string(),
            book_usfm: "EXO".to_string(),
            chapter: 8,
            verse: 29,
            anchor_a_matrix_rows: Vec::new(), // Versification shift in Exodus 8 (WLC ends at 8:28)
            anchor_b_public_domain_text:
                "Y aconteció que respondió Moisés: Miren, en saliendo yo de contigo, rogaré a Jehová que las diversas suertes de moscas se vayan de con Faraón.".to_string(),
        },
    ];

    let batch = DualAnchorPericopeBatch {
        batch_id: "KRIPKE_V2D_06".to_string(),
        lang_code: "es".to_string(),
        pericope_ref: "GEN 22:14 / EXO 6:3 / EXO 8:29".to_string(),
        verses,
        rosetta_glossary: BTreeMap::new(),
        induced_rules: Vec::new(),
        allowed_cmap_ranges: vec![(0x0020, 0x024F), (0x1E00, 0x206F)],
    };

    let compiled = DualAnchorPericopeBatchCompiler::compile_batch(&batch, None)
        .expect("Kripkean batch must pass all 8 locks");
    assert!(compiled.verdict.all_8_passed());

    // 1. GEN 22:14 preserves etiological altar name Jehová-jireh while modernizing narrative "monte de Jehová" -> "monte del Señor"
    let gen2214 = &compiled.verses[0].century21_text;
    assert!(gen2214.contains("Jehová-jireh"), "got: {gen2214}");
    assert!(gen2214.contains("monte del Señor"), "got: {gen2214}");

    // 2. EXO 6:3 preserves metalinguistic Name revelation JEHOVÁ
    let exo63 = &compiled.verses[1].century21_text;
    assert!(exo63.contains("JEHOVÁ"), "got: {exo63}");

    // 3. EXO 8:29 cleans "aconteció", "de contigo", "de con Faraón", "diversas suertes de moscas", and narrative "Jehová"
    let exo829 = &compiled.verses[2].century21_text;
    assert!(!exo829.contains("aconteció"), "got: {exo829}");
    assert!(!exo829.contains("de contigo"), "got: {exo829}");
    assert!(!exo829.contains("de con Faraón"), "got: {exo829}");
    assert!(!exo829.contains("Jehová"), "got: {exo829}");
    assert!(exo829.contains("al salir yo de tu presencia"), "got: {exo829}");
    assert!(exo829.contains("de la presencia del Faraón"), "got: {exo829}");
    assert!(exo829.contains("enjambres de moscas"), "got: {exo829}");
}

#[test]
fn test_v2e_eng_org_guarded_shifts_gen32_exo8_hos14_nam1_zec2_without_double_shift() {
    use editorial_core::versification_eng_org::EngOrgMap;

    let map = EngOrgMap::canonical();
    let mut eng_gen_max = BTreeMap::new();
    eng_gen_max.insert(31, 55);
    eng_gen_max.insert(32, 32);

    // En ENG (GEN 31 tiene 55 versículos), GEN 32:9 desplaza a GEN 32:10 en ORG (MT)
    let org_gen32_9 = map.resolve_org_coord_guarded("GEN", 32, 9, Some(&eng_gen_max));
    assert_eq!(org_gen32_9.id(), "GEN.32.10");

    // Guardia anti-doble-shift: si el libro ya tiene cardinalidad ORG (GEN 31=54, GEN 32=33), preserva identidad
    let mut org_gen_max = BTreeMap::new();
    org_gen_max.insert(31, 54);
    org_gen_max.insert(32, 33);
    let no_double = map.resolve_org_coord_guarded("GEN", 32, 9, Some(&org_gen_max));
    assert_eq!(no_double.id(), "GEN.32.9");

    assert_eq!(map.resolve_org_coord_guarded("EXO", 8, 5, None).id(), "EXO.8.1");
    assert_eq!(map.resolve_org_coord_guarded("HOS", 14, 1, None).id(), "HOS.14.2");
    assert_eq!(map.resolve_org_coord_guarded("NAM", 1, 15, None).id(), "NAM.2.1");
    assert_eq!(map.resolve_org_coord_guarded("ZEC", 2, 1, None).id(), "ZEC.2.5");
}

#[test]
fn test_v2e_dual_anchor_eliminates_shifted_chapter_jehova_and_preserves_psa8318_and_proveera() {
    let verses = vec![
        DualAnchorVerseInput {
            verse_id: "GEN.22.14".to_string(),
            book_usfm: "GEN".to_string(),
            chapter: 22,
            verse: 14,
            anchor_a_matrix_rows: vec![
                make_row("GEN.22.14", "H3070", "Jehová proveerá"),
                make_row("GEN.22.14", "H3068", "Señor"),
            ],
            anchor_b_public_domain_text:
                "Y llamó Abraham el nombre de aquel lugar, Jehová proveerá. Por tanto se dice hoy: En el monte de Jehová será provisto.".to_string(),
        },
        DualAnchorVerseInput {
            verse_id: "PSA.83.18".to_string(),
            book_usfm: "PSA".to_string(),
            chapter: 83,
            verse: 18,
            anchor_a_matrix_rows: vec![make_row("PSA.83.19", "H3068", "Jehová")],
            anchor_b_public_domain_text:
                "Y conozcan que tu nombre es JEHOVÁ; tú solo Altísimo sobre toda la tierra.".to_string(),
        },
        DualAnchorVerseInput {
            verse_id: "GEN.32.9".to_string(),
            book_usfm: "GEN".to_string(),
            chapter: 32,
            verse: 9,
            anchor_a_matrix_rows: vec![make_row("GEN.32.10", "H3068", "Señor")],
            anchor_b_public_domain_text:
                "Y dijo Jacob: Dios de mi padre Abraham, y Dios de mi padre Isaac, Jehová, que me dijiste: Vuélvete a tu tierra.".to_string(),
        },
    ];
    let batch = DualAnchorPericopeBatch {
        batch_id: "V2E_SHIFT_AND_KRIPKE".to_string(),
        lang_code: "es".to_string(),
        pericope_ref: "GEN 22:14 / PSA 83:18 / GEN 32:9".to_string(),
        verses,
        rosetta_glossary: BTreeMap::new(),
        induced_rules: Vec::new(),
        allowed_cmap_ranges: vec![(0x0020, 0x024F), (0x1E00, 0x206F)],
    };
    let compiled = DualAnchorPericopeBatchCompiler::compile_batch(&batch, None)
        .expect("V2E batch must pass all 8 locks");
    assert!(compiled.verdict.all_8_passed());
    assert!(compiled.verses[0].century21_text.contains("Jehová proveerá"));
    assert!(compiled.verses[0].century21_text.contains("En el monte del Señor"));
    assert!(compiled.verses[1].century21_text.contains("tu nombre es JEHOVÁ"));
    assert!(!compiled.verses[2].century21_text.contains("Jehová"));
    assert!(compiled.verses[2].century21_text.contains("el Señor"));
}

#[test]
fn test_v2i_14_spanish_np_concordance_stressed_a_preservation_and_siglo_xxi_idioms() {
    use editorial_core::modernizer::{
        disambiguate_spanish_archaic_sense_with_matrix,
        enforce_spanish_np_concordance_and_siglo_xxi_idioms,
        modernize_spanish_rv1909_to_siglo_xxi_fst,
    };

    // 1TI 1:5: "la caridad nacida de corazón limpio" -> "el amor nacido de corazón limpio" (0 "la amor nacida")
    let ti15_rows = vec![make_row("1TI.1.5", "G0026", "amor")];
    let ti15_fst = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "Pues el fin del mandamiento es la caridad nacida de corazón limpio.",
    );
    let ti15_out = disambiguate_spanish_archaic_sense_with_matrix(&ti15_fst, &ti15_rows);
    assert!(
        ti15_out.contains("el amor nacido"),
        "1TI 1:5 must repair NP gender concordance to 'el amor nacido', got: {ti15_out}"
    );
    assert!(!ti15_out.contains("la amor"));

    // 1PE 1:22: "vuestras almas... en caridad hermanable" -> "sus almas... en amor fraternal" (0 "su almas")
    let pe122_fst = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "Habiendo purificado vuestras almas en la obediencia de la verdad, por el Espíritu, en caridad hermanable sin fingimiento.",
    );
    assert!(
        pe122_fst.contains("sus almas") && pe122_fst.contains("en amor fraternal"),
        "1PE 1:22 must produce 'sus almas' and 'en amor fraternal', got: {pe122_fst}"
    );
    assert!(!pe122_fst.contains("su almas"));

    // RAE NGLE § 14.2: sustantivos femeninos con /ˈa/ tónica inicial (alma, agua, águila) JAMÁS masculinizan sus adjetivos
    let stressed_a = enforce_spanish_np_concordance_and_siglo_xxi_idioms(
        "El alma purificada bebe el agua limpia bajo el águila rápida.",
    );
    assert_eq!(
        stressed_a,
        "El alma purificada bebe el agua limpia bajo el águila rápida."
    );

    // 2CO 6:6 ("en longanimidad"), PSA 3:6 ("En derredor"), GEN 23 ("Heth")
    let idioms = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "En derredor de los hijos de Heth, en longanimidad.",
    );
    assert!(idioms.contains("Alrededor de"), "got: {idioms}");
    assert!(idioms.contains("hijos de Het"), "got: {idioms}");
    assert!(idioms.contains("con paciencia constante"), "got: {idioms}");
}

#[test]
fn test_v2k_12_gen2118_asele_enclitic_guard_zero_se_le_a_and_wlc_parashah_purity() {
    use editorial_core::modernizer::{
        invert_spanish_postverbal_enclitic_token, modernize_spanish_rv1909_to_siglo_xxi_fst,
    };

    // GEN 21:18: "ásele" must NOT be mangled into "se le á"
    assert_eq!(invert_spanish_postverbal_enclitic_token("ásele"), None);
    let gen2118 = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "Levántate, alza al muchacho, y ásele de tu mano, porque en gran gente lo tengo de poner.",
    );
    assert!(
        !gen2118.contains("se le á") && gen2118.contains("ásele"),
        "DEBRIS-V2K-08: GEN 21:18 must keep 'ásele' intact, got: {gen2118}"
    );

    // WLC Petuhah/Setumah breaks fire without polluting canonical penta.orig
    let penta = editorial_core::original_matrix::load_canonical_31102_penta_corpus(None);
    assert!(
        !penta["GEN.1.31"].orig.contains("{פ}") && !penta["GEN.3.15"].orig.contains("{ס}"),
        "canonical_31102_penta.orig must remain pure Hebrew text"
    );
    let pericopes = editorial_core::polyglot::canonical_66_books_pericopes();
    assert!(
        pericopes.iter().any(|p| p.book_usfm == "GEN" && p.chapter == 1),
        "Canonical pericopes with WLC parashah breaks must partition GEN 1"
    );
}

#[test]
fn test_v2lap_04_gerund_enclitics_and_three_fossils() {
    use editorial_core::modernizer::{
        disambiguate_spanish_archaic_sense_with_matrix,
        invert_spanish_postverbal_enclitic_token, modernize_spanish_rv1909_to_siglo_xxi_fst,
        transduce_archaic_2pl_or_future_subjunctive,
    };

    // -los/-nos en gerundio NO deben convertirse en -olles/-onles
    for preserved in [
        "llamándolos",
        "viéndolos",
        "haciéndonos",
        "acordándonos",
        "llamándolas",
        "dándoles",
    ] {
        assert_eq!(
            invert_spanish_postverbal_enclitic_token(preserved),
            None,
            "D2-V2LAP: gerund '{}' must remain untouched",
            preserved
        );
    }
    assert_eq!(
        invert_spanish_postverbal_enclitic_token("gozándoos").as_deref(),
        Some("gozándose")
    );
    assert_eq!(
        invert_spanish_postverbal_enclitic_token("dándoos").as_deref(),
        Some("dándoles")
    );

    // 3 fósiles españoles (ignorán / conversad / del amor su)
    assert_eq!(
        transduce_archaic_2pl_or_future_subjunctive("ignoréis").as_deref(),
        Some("ignoren")
    );
    assert_eq!(
        transduce_archaic_2pl_or_future_subjunctive("conversad").as_deref(),
        Some("conversen")
    );
    assert_eq!(
        transduce_archaic_2pl_or_future_subjunctive("hablaréis").as_deref(),
        Some("hablarán")
    );

    let rom113 = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "Mas no quiero, hermanos, que ignoréis mi propósito; temblad y conversad en vuestro corazón.",
    );
    assert!(rom113.contains("ignoren") && !rom113.contains("ignorán"), "got: {rom113}");
    assert!(
        rom113.contains("tiemblen") && rom113.contains("conversen"),
        "got: {rom113}"
    );

    let cor28_fst = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "para poner á prueba la sinceridad también de la caridad vuestra.",
    );
    let cor28 = disambiguate_spanish_archaic_sense_with_matrix(
        &cor28_fst,
        &[make_row("2CO.8.8", "G0026", "amor")],
    );
    assert!(
        cor28.contains("de su amor") && !cor28.contains("del amor su"),
        "D2-V2LAP: 2CO 8:8 must render 'de su amor', got: {cor28}"
    );
}

#[test]
fn test_v2lc_a05_a06_spanish_sed_reflexives_entranas_enclitics_circumflex_and_rae2010() {
    use editorial_core::modernizer::{
        apply_tetragrammaton_reverential_spanish, disambiguate_spanish_archaic_sense_with_matrix,
        invert_spanish_postverbal_enclitic_token, modernize_spanish_rv1909_to_siglo_xxi_fst,
    };

    // 1. Noun "sed" preserved vs imperative "sed" -> "sean"
    let mat56 = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "Bienaventurados los que tienen hambre y sed de justicia: porque ellos serán hartos.",
    );
    assert!(mat56.contains("hambre y sed de justicia"), "got: {mat56}");
    assert!(!mat56.contains("sean de"), "got: {mat56}");

    let jhn1928 = modernize_spanish_rv1909_to_siglo_xxi_fst("Dijo: Sed tengo.");
    assert!(jhn1928.contains("Sed tengo"), "got: {jhn1928}");

    let co1127 =
        modernize_spanish_rv1909_to_siglo_xxi_fst("en hambre y sed, en muchos ayunos, en frío.");
    assert!(co1127.contains("en hambre y sed,"), "got: {co1127}");

    let rev216 =
        modernize_spanish_rv1909_to_siglo_xxi_fst("Al que tuviere sed, yo le daré agua.");
    assert!(rev216.contains("sed,"), "got: {rev216}");

    let imp_sed = modernize_spanish_rv1909_to_siglo_xxi_fst("Sed santos, porque yo soy santo.");
    assert!(imp_sed.starts_with("Sean santos"), "got: {imp_sed}");

    // 2. Reflexive 2PL "os" -> "se", zero "contral/hal", fixed 2PL diphthong/imperative verbs
    let jos2218_rev = apply_tetragrammaton_reverential_spanish(
        "Y vosotros os volvéis hoy de seguir á Jehová. Y será que vosotros os rebelaréis hoy contra Jehová, y despertado ha Jehová su ira.",
    );
    let jos2218 = modernize_spanish_rv1909_to_siglo_xxi_fst(&jos2218_rev);
    assert!(jos2218.contains("ustedes se vuelven"), "got: {jos2218}");
    assert!(jos2218.contains("ustedes se rebelarán"), "got: {jos2218}");
    assert!(jos2218.contains("contra el Señor"), "got: {jos2218}");
    assert!(jos2218.contains("despertado ha el Señor"), "got: {jos2218}");
    assert!(!jos2218.contains("ustedes les"), "got: {jos2218}");
    assert!(!jos2218.contains("contral"), "got: {jos2218}");
    assert!(!jos2218.contains("hal "), "got: {jos2218}");

    let rut29 = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "Mira bien al campo que segaren; y si envían, no enviéis; revestíos de humildad, y vestíos, y no os desalentéis, ni bebáis hasta embriagaros.",
    );
    assert!(rut29.contains("sieguen") && !rut29.contains("seguen"), "got: {rut29}");
    assert!(rut29.contains("envíen") && !rut29.contains("envien"), "got: {rut29}");
    assert!(
        rut29.contains("revístanse") && !rut29.contains("revéstanse"),
        "got: {rut29}"
    );
    assert!(rut29.contains("vístanse"), "got: {rut29}");
    assert!(
        rut29.contains("no se desalienten") && !rut29.contains("desalenten"),
        "got: {rut29}"
    );
    assert!(
        rut29.contains("embriagarse") && !rut29.contains("embriagaros"),
        "got: {rut29}"
    );

    // 3. 2SG preterite enclitics (-áste/-íste) & Básteles guard
    assert_eq!(
        invert_spanish_postverbal_enclitic_token("dísteles").as_deref(),
        Some("les diste")
    );
    assert_eq!(
        invert_spanish_postverbal_enclitic_token("dijísteles").as_deref(),
        Some("les dijiste")
    );
    assert_eq!(
        invert_spanish_postverbal_enclitic_token("coronástele").as_deref(),
        Some("le coronaste")
    );
    assert_eq!(
        invert_spanish_postverbal_enclitic_token("básteles"),
        None
    );

    // 4. Anatomical vs compassionate "entrañas" (0 concord break)
    let act118 = disambiguate_spanish_archaic_sense_with_matrix(
        &modernize_spanish_rv1909_to_siglo_xxi_fst(
            "reventó por medio, y todas sus entrañas se derramaron.",
        ),
        &[make_row("ACT.1.18", "G4698", "entrañas")],
    );
    assert!(act118.contains("todas sus entrañas se derramaron"), "got: {act118}");

    let ki326 = disambiguate_spanish_archaic_sense_with_matrix(
        &modernize_spanish_rv1909_to_siglo_xxi_fst(
            "porque sus entrañas se le conmovieron por su hijo",
        ),
        &[make_row("1KI.3.26", "H7356", "compasión")],
    );
    assert!(
        ki326.contains("su compasión profunda se le conmovió")
            && !ki326.contains("conmovieron"),
        "got: {ki326}"
    );

    let pro1210 = disambiguate_spanish_archaic_sense_with_matrix(
        &modernize_spanish_rv1909_to_siglo_xxi_fst("las entrañas de los impíos son crueles."),
        &[make_row("PRO.12.10", "H7356", "compasión")],
    );
    assert!(
        pro1210.contains("la compasión de los impíos es cruel")
            && !pro1210.contains("las compasión"),
        "got: {pro1210}"
    );

    // 5. Circumflexes & RAE 2010 demonstratives
    let gen_names = modernize_spanish_rv1909_to_siglo_xxi_fst(
        "Châm y Nachôr dijeron: éste es aquél, y sólo ésta quedó.",
    );
    assert_eq!(gen_names, "Cam y Nacor dijeron: este es aquel, y solo esta quedó.");

    // 6. Live check across all 66 materialized Spanish USFM books on disk
    let es_dir = editorial_core::language::resolve_workspace_root().join("obras/biblia/corpus/es");
    let entries: Vec<_> = std::fs::read_dir(&es_dir)
        .expect("obras/biblia/corpus/es must exist")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("usfm"))
        .collect();
    assert_eq!(entries.len(), 66, "Expected 66 USFM books in obras/biblia/corpus/es");
    for path in entries {
        let raw = std::fs::read_to_string(&path).expect("read usfm");
        for (ln_no, ln) in raw.lines().enumerate() {
            if !ln.starts_with("\\v ") {
                continue;
            }
            let loc = format!("{}:{}", path.display(), ln_no + 1);
            assert!(!ln.contains("hambre y sean"), "sed bug in {loc}: {ln}");
            assert!(!ln.contains("tenga sean"), "sed bug in {loc}: {ln}");
            assert!(!ln.contains("las compasión profunda"), "concord bug in {loc}: {ln}");
            assert!(!ln.contains("su compasión profunda se le conmovieron"), "concord bug in {loc}: {ln}");
            assert!(!ln.contains("contral Señor"), "contral bug in {loc}: {ln}");
            assert!(!ln.contains("hal Señor"), "hal bug in {loc}: {ln}");
            assert!(!ln.contains("dísteles") && !ln.contains("dijísteles"), "enclitic bug in {loc}: {ln}");
            assert!(!ln.contains("Châm") && !ln.contains("Nachôr"), "circumflex bug in {loc}: {ln}");
            assert!(
                !ln.chars().any(|c| matches!(c, 'â' | 'ê' | 'î' | 'ô' | 'û' | 'Â' | 'Ê' | 'Î' | 'Ô' | 'Û')),
                "circumflex remaining in {loc}: {ln}"
            );
            assert!(
                !ln.contains(" éste") && !ln.contains(" ésta") && !ln.contains(" éstos") && !ln.contains(" éstas"),
                "pre-2010 demonstrative tilde in {loc}: {ln}"
            );
        }
    }
}


