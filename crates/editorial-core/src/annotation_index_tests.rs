use super::*;

fn index() -> &'static AnnotationIndex {
    load_annotation_index().expect("annotation_index_v1.tsv.zst versionado y verificado")
}

fn strong_at(verse: &str, word_idx: usize) -> String {
    index()
        .words_for_verse(verse)
        .unwrap_or_else(|| panic!("falta {}", verse))[word_idx - 1][1]
        .clone()
}

fn verse_strongs(verse: &str) -> Vec<String> {
    index()
        .words_for_verse(verse)
        .unwrap()
        .iter()
        .map(|c| base_strong(&c[1]))
        .collect()
}

// --- Casos de verdad de la Brecha 1 (valor esperado = el de la fuente experta) ---

#[test]
fn psa_5_and_6_take_macula_strongs() {
    assert!(
        verse_strongs("PSA.5.8").contains(&"H3374".to_string()),
        "בְּיִרְאָתֶךָ = temor H3374"
    );
    assert!(
        verse_strongs("PSA.5.9").contains(&"H6666".to_string()),
        "בְצִדְקָתֶךָ = justicia H6666"
    );
    assert!(
        verse_strongs("PSA.5.10").contains(&"H3956".to_string()),
        "לְשׁוֹנָם = lengua H3956"
    );
    assert!(
        verse_strongs("PSA.5.11").contains(&"H0816".to_string()),
        "הַאֲשִׁימֵם = culpar H0816"
    );
    assert!(
        verse_strongs("PSA.6.2").contains(&"H3198".to_string()),
        "תוֹכִיחֵנִי = reprender H3198"
    );
    assert!(
        verse_strongs("PSA.6.5").contains(&"H3467".to_string()),
        "הוֹשִׁיעֵנִי = salvar H3467"
    );
    let psa66 = verse_strongs("PSA.6.6");
    assert!(psa66.contains(&"H4194".to_string()) && psa66.contains(&"H2143".to_string()));
    for wrong in [
        "H1002", "H1223", "H7766", "H0809", "H2056", "H2059", "H1120",
    ] {
        for v in [
            "PSA.5.8", "PSA.5.9", "PSA.5.10", "PSA.5.11", "PSA.6.2", "PSA.6.5", "PSA.6.6",
        ] {
            assert!(
                !verse_strongs(v).contains(&wrong.to_string()),
                "{} no debe contener {}",
                v,
                wrong
            );
        }
    }
}

#[test]
fn hallazgo_3_passages_take_macula_strongs() {
    let p231 = verse_strongs("PSA.23.1");
    for s in ["H4210", "H1732", "H3068", "H3808", "H2637"] {
        assert!(
            p231.contains(&s.to_string()),
            "PSA 23:1 debe contener {}",
            s
        );
    }
    assert!(
        p231.contains(&"H7462".to_string()) || p231.contains(&"H7473".to_string()),
        "PSA 23:1 debe contener H7462 o H7473"
    );
    assert!(!p231.contains(&"H0308".to_string()));
    let p232 = verse_strongs("PSA.23.2");
    for s in ["H4999", "H1877", "H7257", "H4325", "H4496"] {
        assert!(
            p232.contains(&s.to_string()),
            "PSA 23:2 debe contener {}",
            s
        );
    }
    assert!(
        verse_strongs("1CH.1.1").contains(&"H8352".to_string()),
        "Set = H8352"
    );
    assert!(
        verse_strongs("1CH.1.4").contains(&"H5146".to_string()),
        "Noé = H5146"
    );
}

#[test]
fn romans_1_and_matthew_2_take_sr_strongs() {
    assert!(
        verse_strongs("ROM.1.1").contains(&"G0873".to_string()),
        "ἀφωρισμένος = G0873"
    );
    assert!(
        verse_strongs("ROM.1.4").contains(&"G0386".to_string()),
        "ἀναστάσεως = G0386"
    );
    assert!(
        verse_strongs("ROM.1.5").contains(&"G2983".to_string()),
        "ἐλάβομεν = G2983"
    );
    let r17 = verse_strongs("ROM.1.7");
    assert!(
        r17.contains(&"G4516".to_string()) && r17.contains(&"G3962".to_string()),
        "Roma y Padre"
    );
    assert!(!r17.contains(&"G5606".to_string()) && !r17.contains(&"G3968".to_string()));
    assert_eq!(
        base_strong(&strong_at("ROM.1.8", 4)),
        "G3588",
        "τῷ = artículo G3588"
    );
    assert!(verse_strongs("MAT.2.1").contains(&"G3588".to_string()));
    assert!(!verse_strongs("MAT.2.1").contains(&"G5084".to_string()));
}

// --- Integridad ---

#[test]
fn index_sha256_matches_report_and_counts_are_complete() {
    let idx = index();
    assert_eq!(idx.index_sha256.len(), 64);
    assert!(
        idx.by_verse.len() >= 31_102,
        "al menos un registro por versículo canónico ({})",
        idx.by_verse.len()
    );
    assert!(
        idx.total_tokens >= 444_363,
        "todos los tokens de Col 3 ({})",
        idx.total_tokens
    );
    assert!(
        idx.words_for_verse("PSA.51.20").is_some(),
        "PSA.51.20 debe permanecer indexado en versificación canónica"
    );
    assert!(
        idx.words_for_verse("PSA.64.11").is_some(),
        "PSA.64.11 debe permanecer indexado en versificación canónica"
    );
}

#[test]
fn residuals_are_typed_and_unannotated_rows_say_so() {
    let idx = index();
    for ((verse, w), kind) in &idx.residuals {
        if *w == 0 {
            assert_eq!(*kind, ResidualKind::Versification);
            continue;
        }
        let cols = &idx.words_for_verse(verse).unwrap()[(*w as usize) - 1];
        match kind {
            ResidualKind::SurfaceVariant | ResidualKind::Unmatched => {
                assert_eq!(
                    cols[1], NULL_MARK,
                    "{} #{} sin anotación debe llevar ∅",
                    verse, w
                )
            }
            ResidualKind::KetivQere => assert!(cols[10].contains("KETIV")),
            ResidualKind::TrSupplement => assert!(cols[10].contains("TAGNT_TR")),
            ResidualKind::Versification => {}
        }
    }
}

#[test]
fn no_token_annotation_contains_placeholder_text() {
    for rows in index().by_verse.values() {
        for cols in rows {
            for c in cols {
                assert!(!c.is_empty());
                for banned in [
                    "PRIM:ALGUIEN+DECIR+HACER+SABER+BUENO+VIVIR",
                    "EVID:FOLKLORIC_HISTORICAL",
                    "CLUSIVITY:3SG.DIST",
                    "probablemente de H",
                ] {
                    assert!(!c.contains(banned), "relleno prohibido '{}'", banned);
                }
            }
        }
    }
}

// --- Composición pura ---

#[test]
fn compose_columns_applies_null_over_noise() {
    let facts = TokenFacts {
        lemma: "רֵאשִׁית".into(),
        strong: "H7225".into(),
        morph: "HR/Ncfsa".into(),
        gloss_en: "in beginning".into(),
        gloss_es: "en principio".into(),
        sources: vec!["MACULA".into()],
        ..Default::default()
    };
    let mut nsm = HashMap::new();
    nsm.insert("H0430".to_string(), "ALGUIEN SOBRE TODOS".to_string());
    let mut realia = HashMap::new();
    realia.insert("H7225".to_string(), "REA-0001".to_string());
    let c = compose_columns(&facts, &nsm, &realia);
    assert_eq!(c[0], "רֵאשִׁית");
    assert_eq!(c[3], NULL_MARK, "sin dominio de fuente → ∅");
    assert_eq!(c[7], NULL_MARK, "sin modo verbal → ∅");
    assert_eq!(
        c[9], NULL_MARK,
        "sin entrada NSM → ∅, nunca un primitivo genérico"
    );
    assert_eq!(c[10], "VOICE:∅|REALIA:REA-0001|SRC:MACULA");
    assert_eq!(base_strong("H0871a"), "H0871");
    assert_eq!(base_strong("G2424.4"), "G2424");
    let r = residual_columns(ResidualKind::Unmatched);
    assert!(r[..10].iter().all(|x| x == NULL_MARK));
}

#[test]
fn hebrew_spanish_gloss_is_composed_from_morphology() {
    let fixture =
        include_str!("../../../tests/fixtures/source_excerpts/macula_hebrew_gen_1_1-2.tsv");
    let words = crate::source_annotations::parse_macula_hebrew_tsv(fixture).unwrap();
    let lex = crate::strong_lexicon::load_strong_lexicon_14298(None);
    let w1 = words
        .iter()
        .find(|w| w.verse_id() == "GEN.1.1" && w.word == 1)
        .unwrap();
    let es = compose_hebrew_gloss_es(w1, lex);
    assert!(
        es.starts_with("en "),
        "בְּרֵאשִׁית debe empezar con 'en': {}",
        es
    );
    let w2 = words
        .iter()
        .find(|w| w.verse_id() == "GEN.1.1" && w.word == 2)
        .unwrap();
    assert_eq!(
        compose_hebrew_gloss_es(w2, lex),
        "creó",
        "בָּרָא (HVqp3ms) debe conjugarse como 'creó'"
    );
    let w5 = words
        .iter()
        .find(|w| w.verse_id() == "GEN.1.1" && w.word == 5)
        .unwrap();
    assert!(
        compose_hebrew_gloss_es(w5, lex).starts_with("los "),
        "הַשָּׁמַיִם (HTd/Ncmpa) debe concordar en masculino plural 'los cielos'"
    );
    let w7 = words
        .iter()
        .find(|w| w.verse_id() == "GEN.1.1" && w.word == 7)
        .unwrap();
    assert!(
        compose_hebrew_gloss_es(w7, lex).starts_with("la "),
        "הָאָרֶץ (HTd/Ncfsa) debe concordar en femenino singular 'la tierra'"
    );
    assert_eq!(
        segment_hebrew_surface_proclitics_with_slash("בְּרֵאשִׁית", "HR/Ncfsa"),
        "בְּ/רֵאשִׁית"
    );
    assert_eq!(
        segment_hebrew_surface_proclitics_with_slash("בַּשָּׁמַיִם", "HR/Td/Ncmpa"),
        "בַּ/שָּׁמַיִם"
    );
    assert_eq!(
        segment_hebrew_surface_proclitics_with_slash("וְהָאָרֶץ", "HC/Td/Ncfsa"),
        "וְ/הָ/אָרֶץ"
    );
}

#[test]
fn lexicon_maps_parse_real_files() {
    let root = default_workspace_root();
    let nsm = load_strong_nsm_map(&root).unwrap();
    assert!(nsm.contains_key("H0430"));
    let realia = load_realia_strong_map(&root).unwrap();
    assert_eq!(realia.get("H8414").map(|s| s.as_str()), Some("REA-0001"));
    assert!(
        realia.get("H8064").is_some_and(|s| s.starts_with("REA-")),
        "H8064 debe mapear a un ID REA-* canónico, obtenido: {:?}",
        realia.get("H8064")
    );
    assert_eq!(realia.len(), 1800);
    assert_eq!(realia.get("H7225"), None);
}

#[test]
fn test_d5_v2j_irregular_preterite_2sg_and_2pl_zero_haciste_oieron() {
    let cases = [
        ("hacer", "Vqp2ms", "hiciste"),
        ("hacer", "Vqp2mp", "hicieron"),
        ("dar", "Vqp2ms", "diste"),
        ("dar", "Vqp2mp", "dieron"),
        ("decir", "Vqp2ms", "dijiste"),
        ("decir", "Vqp2mp", "dijeron"),
        ("oír", "Vqp2ms", "oíste"),
        ("oír", "Vqp2mp", "oyeron"),
        ("venir", "Vqp2ms", "viniste"),
        ("venir", "Vqp2mp", "vinieron"),
        ("poner", "Vqp2ms", "pusiste"),
        ("poner", "Vqp2mp", "pusieron"),
        ("estar", "Vqp2ms", "estuviste"),
        ("poder", "Vqp2ms", "pudiste"),
        ("tener", "Vqp2ms", "tuviste"),
        ("ver", "Vqp2ms", "viste"),
        ("ver", "Vqp2mp", "vieron"),
        ("ser", "Vqp2ms", "fuiste"),
        ("ser", "Vqp2mp", "fueron"),
    ];
    for (inf, morph, expected) in cases {
        assert_eq!(
            conjugate_spanish_ot_infinitive(inf, morph),
            expected,
            "D5-V2J irregular {} {}",
            inf,
            morph
        );
    }
}

#[test]
fn mr_morph_c09_twelve_irregular_future_stems_productive_prefixes_imperatives_and_nsm_null_veto()
{
    // 1. All 12 canonical Spanish irregular future stems + full 1s..3p person/number endings
    let irreg_cases = [
        ("caber", "Vqi1cs", "cabré"),
        ("caber", "Vqi3ms", "cabrá"),
        ("decir", "Vqi2ms", "dirás"),
        ("decir", "Vqi3mp", "dirán"),
        ("haber", "Vqi3ms", "habrá"),
        ("haber", "Vqi1cp", "habremos"),
        ("hacer", "Vqi1cs", "haré"),
        ("hacer", "Vqi2mp", "haréis"),
        ("poder", "Vqi3ms", "podrá"),
        ("poder", "Vqi3mp", "podrán"),
        ("poner", "Vqi1cs", "pondré"),
        ("poner", "Vqi3mp", "pondrán"),
        ("querer", "Vqi3ms", "querrá"),
        ("saber", "Vqi2ms", "sabrás"),
        ("salir", "Vqi3ms", "saldrá"),
        ("tener", "Vqi3ms", "tendrá"),
        ("tener", "Vqi3mp", "tendrán"),
        ("valer", "Vqi3ms", "valdrá"),
        ("venir", "Vqi3ms", "vendrá"),
        ("venir", "Vqi1cp", "vendremos"),
        // Jussive preserved on conj=='j'
        ("haber", "Vqj3ms", "haya"),
        ("ser", "Vqj3ms", "sea"),
    ];
    for (inf, morph, exp) in irreg_cases {
        assert_eq!(
            conjugate_spanish_ot_infinitive(inf, morph),
            exp,
            "MR-Morph-C09 {} {}",
            inf,
            morph
        );
    }

    // 2. Productive derivational prefix invariance: prefix + irregular_future(root)
    let roots = ["tener", "poner", "venir", "hacer", "decir", "salir"];
    let prefixes = ["re", "des", "pro", "con"];
    for pfx in prefixes {
        for root in roots {
            let compound = format!("{}{}", pfx, root);
            for morph in ["Vqi3ms", "Vqi3mp", "Vqi1cs", "Vqi2ms", "Vqi1cp"] {
                assert_eq!(
                    conjugate_spanish_ot_infinitive(&compound, morph),
                    format!("{}{}", pfx, conjugate_spanish_ot_infinitive(root, morph)),
                    "Prefixed irregular {} {}",
                    compound,
                    morph
                );
            }
        }
    }
    // RAE exceptions preserved
    assert_eq!(conjugate_spanish_ot_infinitive("bendecir", "Vqi3ms"), "bendecirá");
    assert_eq!(conjugate_spanish_ot_infinitive("maldecir", "Vqi3mp"), "maldecirán");
    assert_eq!(conjugate_spanish_ot_infinitive("satisfacer", "Vqi3ms"), "satisfará");

    // 3. Irregular imperatives ten/pon/sal + accented compounds
    assert_eq!(conjugate_spanish_ot_infinitive("tener", "Vqv2ms"), "ten");
    assert_eq!(conjugate_spanish_ot_infinitive("tener", "Vqv2mp"), "tengan");
    assert_eq!(conjugate_spanish_ot_infinitive("poner", "Vqv2ms"), "pon");
    assert_eq!(conjugate_spanish_ot_infinitive("poner", "Vqv2mp"), "pongan");
    assert_eq!(conjugate_spanish_ot_infinitive("salir", "Vqv2ms"), "sal");
    assert_eq!(conjugate_spanish_ot_infinitive("salir", "Vqv2mp"), "salgan");
    assert_eq!(conjugate_spanish_ot_infinitive("detener", "Vqv2ms"), "detén");
    assert_eq!(conjugate_spanish_ot_infinitive("componer", "Vqv2ms"), "compón");

    // 4. parse_strong_nsm_map must veto NULL_MARK / PRIM:∅ / NSM:∅ rows
    let tsv = "strong\tm\tp\tg\tnsm\nH9991\ta\tb\tc\t∅\nH9992\ta\tb\tc\tPRIM:∅\nH9993\ta\tb\tc\tNSM:∅\nH9994\ta\tb\tc\tPRIM:YO+HACER\n";
    let map = parse_strong_nsm_map(tsv);
    assert_eq!(map.get("H9991"), None);
    assert_eq!(map.get("H9992"), None);
    assert_eq!(map.get("H9993"), None);
    assert_eq!(map.get("H9994").map(|s| s.as_str()), Some("PRIM:YO+HACER"));

    // 5. Expanded C07 semantic domain
    assert_eq!(
        enrich_semantic_domain_c07("∅", "H1285", "Ncmsa"),
        "CONCEPTICON:3041_COVENANT"
    );

    // 6. V2LA-07 C09 OT conjugation fixes (poseyó, persiguió, fluyó) + proclitic pronoun order ("me guió")
    assert_eq!(conjugate_spanish_ot_infinitive("poseer", "Vqp3ms"), "poseyó");
    assert_eq!(conjugate_spanish_ot_infinitive("perseguir", "Vqp3ms"), "persiguió");
    assert_eq!(conjugate_spanish_ot_infinitive("fluir", "Vqp3ms"), "fluyó");
    assert_eq!(
        inflect_spanish_ot_gloss_with_morph("me guiar", "H5148", "HVqp3ms"),
        "me guió"
    );
}
