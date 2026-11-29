use super::*;

#[test]
fn test_28_scripts_ligature_trap_and_threat_class_c() {
    let vectors = run_28_scripts_ligature_trap_verification()
        .expect("28-script ligature trap verification failed");
    assert_eq!(vectors.len(), 28);
    assert!(vectors.iter().all(|v| v.shaped_glyph_count > 0));
    let vectors_31 = run_31_canonical_scripts_verification()
        .expect("31-script canonical verification failed");
    assert_eq!(
        vectors_31.len(),
        editorial_core::bible_constants::SOVEREIGN_SCRIPTS_ISO15924
    );
    let q31_col1 = rasterize_31_scripts_ttf_glyph_outlines(220, 64, 1)
        .expect("31-script closed-counter rasterization at 220x64 must succeed");
    assert_eq!(q31_col1.len(), editorial_core::bible_constants::SOVEREIGN_SCRIPTS_ISO15924);
    let shaped_31 = verify_31_scripts_shaped_paragraphs_mtf3_sauvola()
        .expect("31-script 1:1 isotropic rustybuzz paragraph MTF3+Sauvola audit failed");
    assert_eq!(
        shaped_31,
        editorial_core::bible_constants::SOVEREIGN_SCRIPTS_ISO15924
    );

    // Verificar transductor WFST 0 Tokens (Decisión 1C) en Tepehuano (stp) y Árabe (arb)
    let stp_ilv = "Guch Xoi'cam Jesucristo jix ch'i'n";
    let stp_inali = transduce_orthography_wfst("stp", "INALI_2018", stp_ilv);
    assert!(stp_inali.contains("Xoiʼcam"));
    assert!(stp_inali.contains("txʼiʼn"));

    let arb_voweled = "بِسْمِ اللَّهِ";
    let arb_stripped = transduce_orthography_wfst("arb", "TASHKEEL_STRIPPED", arb_voweled);
    assert!(arb_stripped.chars().count() < arb_voweled.chars().count());

    // Verificar segmentador ZWSP en las 7 escrituras sin espacios + Tibetano Tsheg
    let khm_seg = segment_spaceless_script_zwsp("Khmr", "ព្រះបន្ទូល");
    assert!(khm_seg.contains('\u{200B}'));
    // Asegurar que Coeng (U+17D2) nunca fue separado de su consonante subscrita
    assert!(!khm_seg.contains("\u{17D2}\u{200B}"));

    // Verificar Clase C de persecución y puente Go31
    let cam =
        apply_threat_class_c_camouflage("Salmos", ThreatClass::ClassCUndergroundCamouflage);
    assert!(cam.contains("Sabiduría y Memoria Ancestral"));
    let go31 = adapt_go31_sociolect_terminology(
        "GO31_SHAIKH_MUSALMANI",
        "Lectura de Salmos y Evangelio",
    );
    assert!(go31.contains("Zabur"));
    assert!(go31.contains("Injil"));
}

#[test]
fn test_all_28_scripts_have_dedicated_physical_ttf_with_zero_notdef_glyphs() {
    let root = editorial_core::language::resolve_workspace_root();
    let manifest = crate::pdf_builder::ensure_fonts_28_manifest(&root)
        .expect("ensure_fonts_28_manifest must succeed");
    assert_eq!(manifest.scripts.len(), 28);
    assert_eq!(manifest.total_canonical_scripts_v2, 31);
    assert_eq!(manifest.extended_v2_scripts.len(), 3);
    assert!(
        manifest.physical_bundled_hashes.len() == manifest.total_sovereign_fonts
            && manifest.physical_bundled_hashes.len() >= 31,
        "Assets/fonts must bundle dedicated physical .ttf files for all 31 canonical scripts, got {}",
        manifest.physical_bundled_hashes.len()
    );

    let vectors = run_31_canonical_scripts_verification()
        .expect("All 31 canonical scripts must shape with 0 .notdef glyphs");
    assert_eq!(vectors.len(), 31);
    let hans = vectors
        .iter()
        .find(|v| v.script_iso15924 == "Hans")
        .unwrap();
    let hant = vectors
        .iter()
        .find(|v| v.script_iso15924 == "Hant")
        .unwrap();
    assert_ne!(
        hans.bundled_font_file, hant.bundled_font_file,
        "Hans and Hant must use distinct dedicated physical fonts (NotoSansSC vs NotoSansTC)"
    );
    for v in &vectors {
        if !matches!(v.script_iso15924.as_str(), "Latn" | "Cyrl") {
            assert_ne!(
                v.bundled_font_file, "NotoSans-Regular.ttf",
                "Non-Latin/Cyrillic script {} must not fallback to NotoSans-Regular.ttf",
                v.script_iso15924
            );
        }
    }
}

#[test]
fn test_d4b_v2c_script_shaping_physics_thaa_gpos_hebr_teamim_and_subset_cmap12() {
    assert_eq!(
        classify_script_shaping_physics("Thaa"),
        ScriptShapingPhysics::StackedMarkGposOnly
    );
    assert_eq!(
        classify_script_shaping_physics("Hebr"),
        ScriptShapingPhysics::StackedMarkGposOnly
    );
    assert_eq!(
        classify_script_shaping_physics("Arab"),
        ScriptShapingPhysics::CursiveOrIndicGsubGpos
    );
    let pool = SharedFontPool::global();
    let (_, cardo_bytes, _) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "Cardo-Regular.ttf")
        .expect("Cardo-Regular.ttf must exist");
    verify_font_satisfies_script_physics("Hebr", "Cardo-Regular.ttf", cardo_bytes)
        .expect("Cardo must satisfy Masoretic niqqud + te'amim + GPOS physics");

    let mut vocab = std::collections::BTreeSet::new();
    for ch in "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים GEN 1:1".chars() {
        vocab.insert(ch);
    }
    let sub = subset_font_for_closed_biblical_vocabulary(cardo_bytes, &vocab)
        .expect("Subsetter + cmap Format 12 must succeed");
    assert!(
        sub.len() < 80_000,
        "Subsetted Hebrew font must be compact, got {} B",
        sub.len()
    );
    let sub_face = ttf_parser::Face::parse(&sub, 0).expect("Subsetted SFNT must parse");
    assert!(sub_face.glyph_index('א').map(|g| g.0).unwrap_or(0) != 0);
    assert!(sub_face.glyph_index('\u{0591}').map(|g| g.0).unwrap_or(0) != 0);
}

#[test]
fn test_deb_r14_contextual_wfst_and_reverse_lemma_lookup_bijection() {
    let stp_ilv = "Guch Xoi'cam Jawatan Dios jix ch'i'n ñi'ook";
    let (stp_inali, rev_map) =
        transduce_orthography_wfst_with_reverse_map("stp", "INALI_2018", stp_ilv);
    assert!(stp_inali.contains("Gutx"));
    assert!(stp_inali.contains("Xoiʼcam"));
    assert!(stp_inali.contains("Hawatan"));
    assert!(stp_inali.contains("txʼiʼn"));

    // Biyección O(1) inversa a la forma base y al lema Strong
    assert_eq!(rev_map.lookup_base_form("Hawatan"), Some("Jawatan"));
    assert_eq!(rev_map.lookup_strong_lemma("Hawatan"), Some("H0430"));
    assert_eq!(rev_map.lookup_base_form("txʼiʼn"), Some("ch'i'n"));
    assert_eq!(rev_map.lookup_strong_lemma("txʼiʼn"), Some("G3056"));
    assert_eq!(rev_map.lookup_strong_lemma("Xoiʼcam"), Some("G0026"));

    let (arb_plain, arb_rev) =
        transduce_orthography_wfst_with_reverse_map("arb", "TASHKEEL_STRIPPED", "بِسْمِ اللَّهِ");
    assert_eq!(
        arb_rev.lookup_strong_lemma(arb_plain.split_whitespace().next().unwrap()),
        Some("H0430")
    );
}

#[test]
fn test_whatsapp_folk_to_official_and_familiar_wfst_bijection() {
    let folk = "Quicua' gu suudai' jix cam";
    let official = transduce_whatsapp_folk_to_official_orthography("aud", folk);
    assert_eq!(official, "Kikuaʼ gu suudaiʼ hix kam");

    let familiar = transduce_official_to_familiar_reading_orthography("aud", &official);
    assert_eq!(familiar, "Quicua' gu suudai' jix cam");
}

#[test]
fn test_round5_hebrew_rtl_corpus_and_myte_pack_zero_latin_leak() {
    let root = editorial_core::language::resolve_workspace_root();
    assert_eq!(
        editorial_core::pack::unicode_block_base_for_lang("he"),
        0x0590,
        "Hebrew MYTE base must be U+0590"
    );
    let books =
        editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "he")
            .expect("Failed hydrating Hebrew (he) USFM corpus");
    assert_eq!(
        books.len(),
        66,
        "Hebrew corpus must have all 66 canonical books"
    );

    let spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&books);
    assert_eq!(
        spans.len(),
        31_102,
        "Hebrew corpus must have all 31,102 verses"
    );
    for sp in &spans {
        let has_hebrew = sp
            .text
            .chars()
            .any(|c| ('\u{0590}'..='\u{05FF}').contains(&c));
        let has_ascii_latin = sp.text.chars().any(|c| c.is_ascii_alphabetic());
        assert!(
            has_hebrew && !has_ascii_latin,
            "Hebrew verse {} {}:{} must use Hebrew script with 0 ASCII Latin characters, got: {}",
            sp.book_usfm,
            sp.chapter,
            sp.verse_start,
            sp.text
        );
    }

    let packer = editorial_core::pack::FsstMytePacker::pack_corpus_spans("he", 0x0590, &spans);
    let zst_bytes = packer
        .to_eco_zst_bytes()
        .expect("Failed building biblia_he.eco.zst bytes");
    let pack_path = std::env::temp_dir().join("ekovoz_test_biblia_he.eco.zst");
    std::fs::write(&pack_path, &zst_bytes).expect("Failed writing biblia_he.eco.zst");
    let pack_bytes = std::fs::metadata(&pack_path)
        .expect("Missing biblia_he.eco.zst")
        .len() as usize;
    let _ = std::fs::remove_file(&pack_path);
    assert!(
        pack_bytes > 20_000
            && pack_bytes <= editorial_core::bible_constants::MAX_ECO_ZST_PACK_BYTES,
        "biblia_he.eco.zst must be <= MAX_ECO_ZST_PACK_BYTES ({} B), got {} bytes",
        editorial_core::bible_constants::MAX_ECO_ZST_PACK_BYTES,
        pack_bytes
    );
    let restored = editorial_core::pack::FsstMytePacker::from_eco_zst_bytes(&zst_bytes)
        .expect("Failed loading biblia_he.eco.zst");
    assert_eq!(restored.decode_verse(0).unwrap(), spans[0].text);
}

#[test]
fn test_round9_japanese_theological_furigana_html_and_typst() {
    let sample = "初めに神が天と地を創造された。";
    let html = inject_japanese_theological_furigana_html(sample);
    assert!(html.contains("<ruby>初めに<rt>はじめに</rt></ruby>"));
    assert!(html.contains("<ruby>神<rt>かみ</rt></ruby>"));
    assert!(html.contains("<ruby>創造<rt>そうぞう</rt></ruby>"));

    let typ = inject_japanese_theological_furigana_typst(sample);
    assert!(typ.contains("そうぞう") && typ.contains("[創造]"));
    assert!(typ.contains("かみ") && typ.contains("[神]"));
}
