use super::*;

#[test]
fn lexicon_has_14298_entries() {
    let root = default_workspace_root();
    let entries = ensure_strong_lexicon_14298_zst(&root)
        .expect("Failed building strong_lexicon_14298.tsv.zst");
    assert_eq!(entries.len(), 14_298);
    let lex = load_strong_lexicon_14298(Some(&root));
    assert_eq!(lex.by_id.len(), 14_298);
}

#[test]
fn h0854_gloss_is_preposition_with_not_etymology_note() {
    let root = default_workspace_root();
    let entries = ensure_strong_lexicon_14298_zst(&root).unwrap();
    let h0854 = entries
        .iter()
        .find(|e| e.strong_id == "H0854")
        .expect("H0854 must exist");
    assert_eq!(h0854.gloss_es, "con");
    assert!(!h0854.gloss_es.contains("probablemente"));
}

#[test]
fn no_entry_contains_probablemente_de() {
    let root = default_workspace_root();
    let entries = ensure_strong_lexicon_14298_zst(&root).unwrap();
    for e in &entries {
        assert!(
            !e.gloss_es.to_lowercase().contains("probablemente de")
                && !e.gloss_es.to_lowercase().contains("aparentemente de"),
            "Entry {} contains raw etymology note: '{}'",
            e.strong_id,
            e.gloss_es
        );
    }
}

#[test]
fn test_strong_lexicon_14298_completeness_and_wax_morphotactic_stripping() {
    let root = default_workspace_root();
    let entries = ensure_strong_lexicon_14298_zst(&root)
        .expect("Failed building strong_lexicon_14298.tsv.zst");
    assert_eq!(
        entries.len(),
        14_298,
        "Must contain exact 14,298 Strong entries (8,674 Hebrew + 5,624 Greek)"
    );

    let heb_count = entries
        .iter()
        .filter(|e| e.strong_id.starts_with('H'))
        .count();
    let grk_count = entries
        .iter()
        .filter(|e| e.strong_id.starts_with('G'))
        .count();
    assert_eq!(heb_count, 8674);
    assert_eq!(grk_count, 5624);

    for e in &entries {
        assert!(
            !e.gloss_en.starts_with("hebrew_root_")
                && !e.gloss_es.starts_with("raiz_hebrea_")
                && !e.gloss_en.starts_with("greek_lemma_")
                && !e.gloss_es.starts_with("lema_griego_"),
            "Synthetic gloss detected in {}: en='{}', es='{}'",
            e.strong_id,
            e.gloss_en,
            e.gloss_es
        );
    }

    let lex = load_strong_lexicon_14298(Some(&root));
    assert_eq!(lex.by_id.len(), 14_298);
    assert!(lex.by_id.contains_key("H0001"));
    assert!(lex.by_id.contains_key("H8674"));
    assert!(lex.by_id.contains_key("G0001"));
    assert!(lex.by_id.contains_key("G5624"));

    let (cands1, _) = strip_hebrew_morphotactic_affixes("וישמרוהו");
    assert!(cands1.iter().any(|c| c == "שמר"));
    let (cands2, _) = strip_hebrew_morphotactic_affixes("ובתורתו");
    assert!(cands2.iter().any(|c| c == "תורה"));
    let (cands3, _) = strip_hebrew_morphotactic_affixes("מהשמים");
    assert!(cands3.iter().any(|c| c == "שמימ"));
}

#[test]
fn test_round11_strong_lexicon_14298_has_zero_base22_pseudo_lemmas_and_zero_modulo16_glosses() {
    let root = default_workspace_root();
    let entries = ensure_strong_lexicon_14298_zst(&root)
        .expect("Failed building strong_lexicon_14298.tsv.zst");
    assert_eq!(entries.len(), 14_298);

    let banned_glosses = [
        "cosecha fértil",
        "consejo sabio",
        "consagrar ofrenda",
        "guiar el rebaño",
        "linaje ancestral",
        "manantial de agua",
        "tienda de reunión",
        "escudo y baluarte",
        "camino de rectitud",
        "reunir la asamblea",
        "habitar en paz",
        "guardar el pacto",
        "juzgar con equidad",
        "edificar morada",
        "alzar la voz",
        "caminar con integridad",
        "proclamar verdad",
        "don espiritual",
        "comunión fraterna",
        "servir con humildad",
        "permanecer firme",
        "edificar el cuerpo",
        "testimonio fiel",
    ];

    for e in &entries {
        assert!(
            !banned_glosses.contains(&e.gloss_es.as_str()),
            "Round 11 banned modulo-16/12 rotating gloss detected in {}: '{}'",
            e.strong_id,
            e.gloss_es
        );
        assert!(
            e.lemma_vocalized != "וָוַט"
                && e.lemma_vocalized != "אֲבַא"
                && e.lemma_vocalized != "αβγος"
                && e.lemma_vocalized != "αααος",
            "Round 11 banned combinatorial base-22/24 pseudo-lemma detected in {}: '{}'",
            e.strong_id,
            e.lemma_vocalized
        );
        assert!(
            !e.lemma_vocalized.is_empty()
                && !e.consonantal_skeleton.is_empty()
                && !e.gloss_en.is_empty()
                && !e.gloss_es.is_empty(),
            "Empty field in Strong entry {}",
            e.strong_id
        );
    }
}

#[test]
fn test_round13_strong_lexicon_14298_is_100_percent_authentic_openscriptures_stepbible_and_siglo21_es()
 {
    let root = default_workspace_root();
    let entries = ensure_strong_lexicon_14298_zst(&root)
        .expect("Failed building authentic strong_lexicon_14298.tsv.zst");
    assert_eq!(entries.len(), 14_298);

    let mut unique_lemma_gloss_pairs = std::collections::HashSet::new();
    for e in &entries {
        unique_lemma_gloss_pairs.insert((e.lemma_vocalized.clone(), e.gloss_en.clone()));
    }
    assert!(
        unique_lemma_gloss_pairs.len() >= 13_800,
        "Authentic OpenScriptures+STEPBible 14,298 lexicon must have >= 13,800 distinct (lemma, gloss_en) pairs (zero modulo bucket recycling), got {}",
        unique_lemma_gloss_pairs.len()
    );

    let lex = load_strong_lexicon_14298(Some(&root));
    let h0003 = lex.by_id.get("H0003").expect("H0003 must exist");
    assert_eq!(h0003.lemma_vocalized, "אֵב");
    assert_eq!(h0003.gloss_es, "planta verde");

    let h0005 = lex.by_id.get("H0005").expect("H0005 must exist");
    assert_eq!(h0005.lemma_vocalized, "אֲבַגְתָא");
    assert_eq!(h0005.gloss_en, "Abagtha");

    let h8673 = lex.by_id.get("H8673").expect("H8673 must exist");
    assert_eq!(h8673.gloss_en, "ninety");
    assert_eq!(h8673.gloss_es, "noventa");

    let g0012 = lex.by_id.get("G0012").expect("G0012 must exist");
    assert_eq!(g0012.lemma_vocalized, "ἄβυσσος");
    assert_eq!(g0012.gloss_es, "abismo");

    let g0026 = lex.by_id.get("G0026").expect("G0026 must exist");
    assert_eq!(g0026.gloss_es, "amor");
    let h1254 = lex.by_id.get("H1254").expect("H1254 must exist");
    assert_eq!(h1254.gloss_es, "crear");
}

#[test]
fn test_round14_zipf_mandelbrot_entropy_no_first_letter_bucket_spikes() {
    let ann_idx = crate::annotation_index::load_annotation_index()
        .expect("Must load annotation_index_v1.tsv.zst");
    let mut freq: HashMap<String, usize> = HashMap::new();
    let mut total_tokens = 0usize;

    for (v_id, tf_list) in ann_idx.by_verse.iter() {
        if !v_id.starts_with("GEN.") && !v_id.starts_with("EXO.") && !v_id.starts_with("PSA.") {
            continue;
        }
        for tf in tf_list {
            let primary_st = crate::annotation_index::base_strong(&tf[1]);
            let primary_st = if primary_st.is_empty() {
                tf[1].clone()
            } else {
                primary_st
            };
            *freq.entry(primary_st).or_insert(0) += 1;
            total_tokens += 1;
        }
    }
    assert!(total_tokens > 40_000, "Sample must exceed 40k tokens");
    assert!(
        freq.len() >= 1200,
        "Must resolve to >= 1,200 distinct Strong roots across GEN+EXO+PSA, got {}",
        freq.len()
    );
    let h1_entropy: f64 = freq
        .values()
        .map(|&c| {
            let p = (c as f64) / (total_tokens as f64);
            -p * p.log2()
        })
        .sum();
    assert!(
        h1_entropy >= 8.5,
        "Zipf-Mandelbrot unigram entropy H1 must be >= 8.5 bits, got {:.3}",
        h1_entropy
    );
    let h1004_share = (*freq.get("H1004").unwrap_or(&0) as f64) / (total_tokens as f64);
    let h8451_share = (*freq.get("H8451").unwrap_or(&0) as f64) / (total_tokens as f64);
    assert!(
        h1004_share <= 0.045 && h8451_share <= 0.045,
        "First-letter bucket spike eliminated: H1004={:.4}, H8451={:.4} (must be <= 0.045)",
        h1004_share,
        h8451_share
    );
}

#[test]
fn test_masoretic_wayyiqtol_pre_strip_genesis_1_zero_yehudiy_collision() {
    let cases = [
        ("וַיֹּאמֶר", "H0559", "אָמַר"),
        ("יְהִי", "H1961", "הָיָה"),
        ("וַיְהִי", "H1961", "הָיָה"),
        ("וַיַּרְא", "H7200", "רָאָה"),
        ("וַיַּבְדֵּל", "H0914", "בָּדַל"),
        ("וַיִּקְרָא", "H7121", "קָרָא"),
        ("וַיִּתֵּן", "H5414", "נָתַן"),
        ("וַיַּעַשׂ", "H6213", "עָשָׂה"),
        ("וַיְבָרֶךְ", "H1288", "בָּרַךְ"),
    ];
    for (raw, expected_strong, expected_lemma) in cases {
        assert!(
            has_masoretic_wayyiqtol_or_prefix_verb_vocalic_signature(raw),
            "{} must carry Masoretic prefix-verb vocalic signature",
            raw
        );
        let stripped = crate::original_matrix::strip_biblical_diacritics(raw);
        let (lemma, strong, _, _) =
            discriminate_masoretic_prefix_verb_before_strip(raw, &stripped)
                .expect("Must discriminate Masoretic prefix verb before strip");
        assert_eq!(strong, expected_strong, "Mismatch on {}", raw);
        assert_eq!(lemma, expected_lemma, "Lemma mismatch on {}", raw);
        assert_ne!(strong, "H3062", "Must never collide with H3062 Yehudiy");
    }
}

#[test]
fn test_strong_lexicon_14298_unique_type_cardinality() {
    let root = default_workspace_root();
    let lex = load_strong_lexicon_14298(Some(&root));
    assert_eq!(lex.by_id.len(), 14_298);
    assert!(
        lex.hebrew_by_skeleton.len() >= 3_500,
        "Hebrew skeleton index must contain >= 3,500 distinct stems, got {}",
        lex.hebrew_by_skeleton.len()
    );
    assert!(
        lex.greek_by_stem.len() >= 2_500,
        "Greek stem index must contain >= 2,500 distinct stems, got {}",
        lex.greek_by_stem.len()
    );
}

#[test]
fn test_round16_bipartite_greek_hebrew_strong_14298_zero_davar_and_zero_ergon_fallbacks() {
    let root = default_workspace_root();
    let lex = load_strong_lexicon_14298(Some(&root));
    assert_eq!(lex.greek_to_hebrew_cognate.len(), 5624);
    assert_eq!(lex.hebrew_to_greek_lxx.len(), 8674);

    for (gid, (hid, heb_lemma)) in &lex.greek_to_hebrew_cognate {
        if gid != "G3056" && gid != "G4487" {
            assert_ne!(
                hid, "H1697",
                "DEB-R16-01: {} must not fall back to H1697 davar",
                gid
            );
            assert_ne!(
                heb_lemma, "דָּבָר",
                "DEB-R16-01: {} must not fall back to דָּבָר",
                gid
            );
        }
    }

    for (hid, (gid, grk_lemma)) in &lex.hebrew_to_greek_lxx {
        if hid != "H4639" {
            assert_ne!(
                gid, "G2041",
                "DEB-R16-02: {} must not fall back to G2041 ergon",
                hid
            );
            assert_ne!(
                grk_lemma, "ἔργον",
                "DEB-R16-02: {} must not fall back to ἔργον",
                hid
            );
        }
    }

    let mat1_genealogy = [
        ("Φαρές", "H6557", "פֶּרֶץ"),
        ("Ζάρα", "H2226", "זֶרַח"),
        ("Θαμάρ", "H8559", "תָּמָר"),
        ("Ἑσρώμ", "H2696", "חֶצְרוֹן"),
        ("Ἀράμ", "H7410", "רָם"),
        ("Ἀμιναδάβ", "H5992", "עַמִּינָדָב"),
        ("Ναασσών", "H5177", "נַחְשׁוֹן"),
        ("Σαλμών", "H8012", "שַׂלְמוֹן"),
    ];
    for (grk_name, expected_h, expected_heb) in mat1_genealogy {
        let (hid, heb) = lookup_hebrew_nt_equivalent_owned("", grk_name);
        assert_eq!(hid, expected_h, "Genealogy Strong mismatch on {}", grk_name);
        assert_eq!(
            heb, expected_heb,
            "Genealogy Hebrew mismatch on {}",
            grk_name
        );
    }

    let gen25_names = [
        ("Cetura", "قَطُورَةُ"),
        ("Zimram", "زِمْرَانُ"),
        ("Jocsán", "يَقْشَانُ"),
        ("Medán", "مَدَانُ"),
        ("Madián", "مِدْيَانُ"),
        ("Isbac", "يِشْبَاقُ"),
        ("Súa", "شُوحًا"),
        ("Seba", "شَبَا"),
        ("Dedán", "دَدَانُ"),
        ("Efa", "عِيفَةُ"),
        ("Efer", "عِفْرُ"),
        ("Hanoc", "حَنُوكُ"),
        ("Abida", "أَبِيدَاعُ"),
        ("Eldaa", "أَلْدَعَةُ"),
    ];
    for (es_name, expected_ar) in gen25_names {
        let ar = proper_noun_semitic_and_multi_script_lookup(es_name, "ar")
            .expect("Must resolve GEN 25 proper noun in Arabic");
        assert_eq!(
            ar, expected_ar,
            "Arabic GEN 25 name mismatch on {}",
            es_name
        );
        assert_ne!(ar, "الِاسْمَ", "Must never emit al-isma for {}", es_name);
    }
}

#[test]
fn test_stp_strong_lexicon_zero_combinatorial_pseudo_roots_and_headless_relatives() {
    assert_eq!(normalize_strongs_code("H9003/H07225a"), Some(('H', 7225)));
    assert_eq!(normalize_strongs_code("H0430"), Some(('H', 430)));
    assert_eq!(normalize_strongs_code("G2424"), Some(('G', 2424)));

    assert_eq!(
        resolve_strong_specific_branch_lexeme("H9003/H07225", "principio", "stp"),
        "bɨɨpɨꞌ"
    );
    assert_eq!(
        resolve_strong_specific_branch_lexeme("H0216", "luz", "stp"),
        "tasiꞌ"
    );
    assert_eq!(
        resolve_strong_specific_branch_lexeme("H3117", "día", "stp"),
        "tanoolh"
    );
    assert_eq!(
        resolve_strong_specific_branch_lexeme("H2822", "tinieblas", "stp"),
        "tukgam"
    );
    assert_eq!(
        resolve_strong_specific_branch_lexeme("H3915", "noche", "stp"),
        "tukaaꞌ"
    );

    let forbidden_pseudo_roots = [
        "karra'",
        "ixna'",
        "amka'",
        "dhamdha'",
        "kampa'",
        "tɨrka'",
        "mɨkta'",
        "gɨdna'",
        "karraꞌ",
        "ixnaꞌ",
        "amkaꞌ",
        "dhamdhaꞌ",
        "kampaꞌ",
    ];
    for num in (1..=8674).step_by(17) {
        let sid = format!("H{:04}", num);
        let out = resolve_strong_specific_branch_lexeme(&sid, "concepto", "stp");
        assert!(
            !out.contains('\''),
            "Decisión 2R17-C++ / 3R17-C++: stp Strong {} must not contain ASCII apostrophe: {}",
            sid,
            out
        );
        for pseudo in forbidden_pseudo_roots {
            assert!(
                !out.contains(pseudo),
                "Decisión 2R17-C++ (DEB-R17-03): stp Strong {} emitted combinatorial pseudo-root '{}': {}",
                sid,
                pseudo,
                out
            );
        }
    }
}

#[test]
fn test_round21_empirical_hg_bridge_kripke_veto_and_zero_modulo_banks() {
    let root = default_workspace_root();
    let bridge = load_empirical_hg_bridge(Some(&root));
    assert!(
        bridge.h_to_g.len() >= 3_800,
        "Empirical H->G LXX bridge must contain >= 3,800 roots, got {}",
        bridge.h_to_g.len()
    );
    assert!(
        bridge.g_to_h.len() >= 5_000,
        "Empirical G->H Delitzsch bridge must contain >= 5,000 roots, got {}",
        bridge.g_to_h.len()
    );

    let lex = load_strong_lexicon_14298(Some(&root));
    for (gid, (hid, heb)) in &lex.greek_to_hebrew_cognate {
        assert!(
            !matches!(hid.as_str(), "H3917" | "H2265" | "H5984"),
            "Kripkean Veto violated on {}: mapped to banned hapax/proper noun {}",
            gid,
            hid
        );
        assert!(
            !heb.contains("לִילִית") && !heb.contains("חֲבַקּוּק") && !heb.contains("עַמּוֹנִית"),
            "Kripkean Veto violated on {}: emitted '{}'",
            gid,
            heb
        );
    }

    let (_, g1135_heb) = lex.greek_to_hebrew_cognate.get("G1135").unwrap();
    assert_eq!(g1135_heb, "אִשָּׁה", "G1135 (gynē) must map to אִשָּׁה");
    let (_, g3177_heb) = lex.greek_to_hebrew_cognate.get("G3177").unwrap();
    assert_eq!(g3177_heb, "פֵּרוּשׁוֹ", "G3177 (methermēneuō) must map to פֵּרוּשׁוֹ");

    let stp_lex = load_stp_direct_strong_lexicon(Some(&root));
    assert!(
        stp_lex.stp_by_strong.len() >= 250,
        "Post-V2LH (D2-A / MAX_CLDF_HUB_IN_DEGREE=6) direct O'dam Strong lexicon must keep >= 250 attested non-hub entries, got {}",
        stp_lex.stp_by_strong.len()
    );
    assert!(
        !stp_lex.stp_by_strong.values().any(|v| {
            let n = v.replace('\u{A78C}', "'").to_lowercase();
            n == "ñi'ook" || n == "tas"
        }),
        "D2-A CLDF hub veto must exclude collapsed hubs ñi'ook and tas from StpDirectStrongLexicon"
    );
}

#[test]
fn test_resolve_extra_nt_root_with_clics3_anticollision_prevents_same_verse_collision_and_enforces_kripke()
 {
    let root = default_workspace_root();
    let stp_prof = crate::polyglot::load_or_build_typology_synth_profile(&root, "stp");
    let mut nt_lex = HashMap::new();
    nt_lex.insert("H6086".to_string(), "uux".to_string()); // árbol / madera
    nt_lex.insert("H0068".to_string(), "jodai".to_string()); // piedra

    // Caso 1: H0730 (cedro) cuando H6086 (árbol/madera) NO co-ocurre en el mismo versículo -> proyecta "uux" limpio
    let no_collision = resolve_extra_nt_root_with_clics3_anticollision(
        "H0730",
        &["H1254", "H0730"],
        &nt_lex,
        &stp_prof,
    )
    .expect("debe resolver H0730 vía CLICS3");
    assert_eq!(no_collision, "uux");

    // Caso 2: H0730 (cedro) cuando H6086 (árbol/madera) SÍ co-ocurre en el mismo versículo -> activa diferenciador anti-colisión
    let with_collision = resolve_extra_nt_root_with_clics3_anticollision(
        "H0730",
        &["H6086", "H0730"],
        &nt_lex,
        &stp_prof,
    )
    .expect("debe resolver H0730 con diferenciador anti-colisión");
    assert_ne!(
        with_collision, no_collision,
        "Cuando ambos conceptos colexificados co-ocurren en el mismo versículo, Karjus anti-collision debe desambiguar"
    );
    assert!(with_collision.contains("uux na jix uam kuus"));

    // Caso 3: Veto de Designador Rígido de Kripke sobre H3917 (Lilit) y H2265 (Habacuc)
    let lilit = resolve_extra_nt_root_with_clics3_anticollision(
        "H3917",
        &["H3917"],
        &nt_lex,
        &stp_prof,
    )
    .unwrap();
    let hab = resolve_extra_nt_root_with_clics3_anticollision(
        "H2265",
        &["H2265"],
        &nt_lex,
        &stp_prof,
    )
    .unwrap();
    assert!(lilit.contains("Lilit"));
    assert_eq!(hab, "Habacuc");
}
