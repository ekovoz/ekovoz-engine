use super::*;

/// Verifica paridad de polaridad proposicional entre cláusula fuente y meta bajo concordancia negativa de Jespersen.
fn verify_jespersen_polarity_parity(
    src_lang: &str,
    src_clause: &str,
    dst_lang: &str,
    dst_clause: &str,
) -> Result<(), String> {
    let p_src = compute_propositional_polarity_jespersen(src_lang, src_clause);
    let p_dst = compute_propositional_polarity_jespersen(dst_lang, dst_clause);
    if p_src != p_dst {
        return Err(format!(
            "P8 Jespersen polarity flip: {} Pol({}) ('{}') != {} Pol({}) ('{}')",
            src_lang, p_src, src_clause, dst_lang, p_dst, dst_clause
        ));
    }
    Ok(())
}

#[test]
fn test_metamorphic_bipartite_p8_active_passive_dom_and_swap_rejection() {
    // (a) Oración activa canónica -> PASS
    verify_bipartite_agent_patient_stack_p8(
        "Dios",
        "tierra",
        "En el principio creó Dios los cielos y la tierra.",
    )
    .expect("Active VSO/SVO must pass");

    verify_bipartite_agent_patient_stack_p8(
        "David",
        "Goliat",
        "Así venció David a Goliat en el valle.",
    )
    .expect("Active VSO with DOM on A1 must pass");

    // (b) Permutación metamórfica Agente <-> Paciente -> FAIL determinista
    assert!(
        verify_bipartite_agent_patient_stack_p8(
            "Dios",
            "tierra",
            "En el principio la tierra creó a Dios."
        )
        .is_err(),
        "Swapped A0<->A1 in Spanish must fail"
    );
    assert!(
        verify_bipartite_agent_patient_stack_p8(
            "David",
            "Goliat",
            "Goliat mató a David en el valle."
        )
        .is_err(),
        "1SA 17:50 swapped A0<->A1 ('Goliat mató a David') must fail"
    );
    assert!(
        verify_bipartite_agent_patient_stack_p8(
            "God",
            "earth",
            "In the beginning the earth created God."
        )
        .is_err(),
        "Swapped A0<->A1 in English must fail"
    );

    // (c) Voz pasiva legítima -> PASS
    verify_bipartite_agent_patient_stack_p8(
        "Dios",
        "tierra",
        "Los cielos y la tierra fueron creados por Dios.",
    )
    .expect("Legitimate passive voice with 'por Dios' must pass");
    verify_bipartite_agent_patient_stack_p8(
        "God",
        "earth",
        "The heavens and the earth were created by God.",
    )
    .expect("Legitimate English passive voice with 'by God' must pass");

    // Focalización frontal OVS legítima con DOM en A1 -> PASS
    verify_bipartite_agent_patient_stack_p8("David", "Goliat", "A Goliat venció David.")
        .expect("OVS focalization with DOM on A1 must pass");

    // (f) B10: Inversión A0<->A1 debe fallar también en lenguas no-es/en y con diacríticos semíticos/CJK
    for (lang_label, ag, pat, ok_sent, bad_sent) in [
        (
            "fr",
            "Dieu",
            "terre",
            "Au commencement, Dieu créa les cieux et la terre.",
            "Au commencement, la terre créa Dieu.",
        ),
        (
            "de",
            "Gott",
            "Erde",
            "Am Anfang schuf Gott Himmel und Erde.",
            "Am Anfang schuf Erde Gott.",
        ),
        (
            "ru",
            "Бог",
            "землю",
            "В начале сотворил Бог небо и землю.",
            "В начале землю сотворил Бог небо.",
        ),
        (
            "he",
            "אלהים",
            "הארץ",
            "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃",
            "הָאָֽרֶץ בָּרָ֣א אֱלֹהִ֑ים",
        ),
        (
            "ar",
            "الله",
            "الارض",
            "فِي ٱلْبَدْءِ خَلَقَ ٱللهُ ٱلسَّمَاوَاتِ وَٱلْأَرْضَ.",
            "ٱلْأَرْضَ خَلَقَ ٱللهُ",
        ),
        (
            "ur",
            "اللہ",
            "زمین",
            "ابتدا میں اللہ نے آسمان اور زمین کو بنایا۔",
            "زمین نے اللہ کو بنایا",
        ),
        (
            "zh-Hans",
            "神",
            "地",
            "起初， 神创造天地。",
            "地创造神",
        ),
        (
            "ko",
            "하나님",
            "천지",
            "태초에 하나님이 천지를 창조하시니라",
            "천지가 하나님을 창조",
        ),
    ] {
        verify_bipartite_agent_patient_stack_p8(ag, pat, ok_sent)
            .unwrap_or_else(|e| panic!("[B10 {}] valid GEN.1.1 failed: {}", lang_label, e));
        assert!(
            verify_bipartite_agent_patient_stack_p8(ag, pat, bad_sent).is_err(),
            "[B10 {}] inverted A0<->A1 '{}' must fail P8",
            lang_label,
            bad_sent
        );
    }

    // B10 non-regression: 1KI.12.28 ('cast golden calves' + quote + genitive '的') must not false-positive
    verify_bipartite_agent_patient_stack_p8(
        "神",
        "地",
        "耶罗波安王就筹划定妥，铸造了两个金牛犊，对众民说：「以色列人哪，你们上耶路撒冷去实在是难；这就是领你们出埃及地的神。」",
    )
    .expect("1KI.12.28 quoted genitive NP in zh-Hans must not fail P8");
    assert!(
        verify_bipartite_agent_patient_stack_p8("神", "地", "起初，地造了神。").is_err(),
        "[B10 zh-Hans] '地造了神' must fail P8"
    );
    assert!(
        verify_bipartite_agent_patient_stack_p8("神", "地", "地创造神").is_err(),
        "[B10 zh-Hans] '地创造神' must fail P8"
    );
    verify_bipartite_agent_patient_stack_p8(
        "waters",
        "dove",
        "Then Noah sent out a dove to see if the waters had receded from the surface of the ground",
    )
    .expect("GEN 8:8 purpose/subordinate clause must not false-positive in P8");
    verify_bipartite_agent_patient_stack_p8(
        "seth",
        "llamó",
        "Y a Seth también le nació un hijo, y llamó su nombre Enós",
    )
    .expect("GEN 4:26 Spanish dative 'a Seth ... le nació' must not be penalized as accusative DOM");
}

#[test]
fn test_jespersen_negative_concord_and_polarity_flip_detection() {
    // (d) Concordancia negativa española <-> griega (MRK 1:44 / LUK) -> Pol(-1) == Pol(-1) PASS
    assert_eq!(
        compute_propositional_polarity_jespersen("es", "No dijo nada a nadie."),
        -1
    );
    assert_eq!(
        compute_propositional_polarity_jespersen("grc", "οὐδὲν οὐδενὶ εἶπεν."),
        -1
    );
    verify_jespersen_polarity_parity(
        "grc",
        "οὐδὲν οὐδενὶ εἶπεν.",
        "es",
        "No dijo nada a nadie.",
    )
    .expect("Jespersen negative concord must preserve Pol(-1)");

    // (e) Inversión metamórfica de polaridad (borrado de 'no') -> FAIL
    assert!(
        verify_jespersen_polarity_parity(
            "grc",
            "οὐδὲν οὐδενὶ εἶπεν.",
            "es",
            "Dijo todo a sus amigos."
        )
        .is_err(),
        "Dropping negation must trigger Jespersen polarity flip error"
    );
}

#[test]
fn test_v2lb_08_grayscale_norm_has_zero_tarjeta_jpg_writer_and_sha_sync_policy() {
    let gn_src = include_str!("../../../editorial-graphics/src/grayscale_norm.rs");
    assert!(
        !gn_src.contains("tarjeta.jpg"),
        "DEB-V2LB-01: grayscale_norm.rs must never copy obsolete tarjeta.jpg"
    );
    let prof_src = include_str!("../web_data/profiles_and_field_pdfs.rs");
    assert!(
        !prof_src.contains("if !refugio_dst.exists() || !obras_refugio_dst.exists()"),
        "DEB-V2LB-08: profiles_and_field_pdfs.rs must sync campo PDFs via SHA-256 instead of !exists()"
    );
}

#[test]
fn test_v2leb_02_dryer_2layer_rejects_ov_vo_swaps_and_denies_verbless_free_credit() {
    // 1. Nominal/verbless clause MUST NOT earn free `verified += 1`
    let role_verses = vec![(
        "GEN.1.1".to_string(),
        vec!["H0430".to_string()],
        vec!["H0776".to_string()],
    )];
    let mut verbless_pair = Vec::new();
    for i in 0..10 {
        let _ = i;
        verbless_pair.push(("GEN.1.1".to_string(), "Dios y tierra eternamente.".to_string()));
    }
    let zero_verified = audit_p8_multilingual_corpus_with_g2(
        &role_verses,
        &[("GEN.1.1".to_string(), "Dios tierra gloria.".to_string())],
        "es",
    )
    .expect("Nominal clause must not error, nor get free credit");
    assert_eq!(
        zero_verified, 0,
        "V2LEB-02 / DEBRIS-V2LE-07: Verbless clause must yield verified == 0"
    );

    // 2. Adversarial Dryer Layer-1 + Layer-2 typology tests (SOV + case vs V2 vs VSO)
    for (lang, ag, pat, ok_sent, bad_sent) in [
        (
            "ja",
            "神",
            "地",
            "はじめに神が天と地を造られた。",
            "はじめに地が神を造られた。",
        ),
        (
            "hi",
            "परमेश्वर",
            "पृथ्वी",
            "आदि में परमेश्वर ने आकाश और पृथ्वी को बनाया।",
            "आदि में पृथ्वी ने परमेश्वर को बनाया।",
        ),
        (
            "fa",
            "خدا",
            "زمین",
            "در ابتدا خدا آسمانها و زمین را آفرید.",
            "در ابتدا زمین خدا را آفرید.",
        ),
        (
            "de",
            "Gott",
            "Erde",
            "Am Anfang schuf der Gott den Himmel und die Erde.",
            "Am Anfang schuf den Gott der Erde.",
        ),
        (
            "tr",
            "Tanrı",
            "yeri",
            "Başlangıçta Tanrı göğü ve yeri yarattı.",
            "Başlangıçta yeri Tanrı yarattı.",
        ),
    ] {
        verify_bipartite_agent_patient_stack_p8_for_lang(lang, ag, pat, ok_sent)
            .unwrap_or_else(|e| panic!("[V2LEB-02 {}] valid SOV/V2 failed: {}", lang, e));
        assert!(
            verify_bipartite_agent_patient_stack_p8_for_lang(lang, ag, pat, bad_sent).is_err(),
            "[V2LEB-02 {}] inverted '{}' must fail Dryer 2-layer P8",
            lang,
            bad_sent
        );
    }

    verify_bipartite_agent_patient_stack_p8_for_lang(
        "ur",
        "پانی",
        "کبوتر",
        "پھر نوح نے ایک کبوتر چھوڑ دیا تاکہ پتا چلے کہ زمین پانی سے نکل آئی ہے یا نہیں",
    )
    .expect("GEN 8:8 Urdu subordinate purpose clause ('تاکہ ... کہ') must not false-positive");
    verify_bipartite_agent_patient_stack_p8_for_lang(
        "ur",
        "کبوتر",
        "ہاتھ",
        "اور نوح نے اپنا ہاتھ بڑھایا اور کبوتر کو پکڑ کر اپنے پاس کشتی میں رکھ لیا",
    )
    .expect("GEN 8:9 Urdu shared-ergative coordinated VP ('نوح نے ... اور ...') must not false-positive");
    assert!(
        verify_bipartite_agent_patient_stack_p8_for_lang(
            "ur",
            "اللہ",
            "زمین",
            "ابتدا میں زمین نے آسمان اور اللہ کو بنایا۔",
        )
        .is_err(),
        "Urdu swapped ergative 'زمین نے ... اللہ کو بنایا' must remain rejected"
    );
    verify_bipartite_agent_patient_stack_p8_for_lang(
        "de",
        "mann",
        "frucht",
        "und sie nahm von der Frucht und aß und gab ihrem Mann auch davon",
    )
    .expect("GEN 3:6 German coordinated VP ('und aß und gab') must not false-positive");
}
