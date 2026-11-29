use super::*;

#[test]
fn test_round6_trimodal_discourse_classifier_and_bicanonical_ot_nt_silent_breaks() {
    use crate::usfm::{UsfmParagraphStyle, VerseSpan};

    let make_span =
        |book: &str, ch: u16, v: u16, style: UsfmParagraphStyle, is_poetry: bool| VerseSpan {
            book_usfm: book.to_string(),
            chapter: ch,
            verse_start: v,
            verse_end: v,
            style,
            is_poetry,
            section_heading_s1: None,
            text: "Texto de prueba".to_string(),
            footnote_glosses: Vec::new(),
        };

    // 1. Epígrafe canónico de Salmo (\d)
    let psa_sup = make_span("PSA", 35, 0, UsfmParagraphStyle::DescriptiveTitle, true);
    assert_eq!(
        classify_verse_discourse_mode(&psa_sup),
        BiblicalDiscourseMode::CanonicalPsalmSuperscription
    );

    // 2. Esticometría poética (Salmos, Proverbios, Job)
    let psa_v1 = make_span("PSA", 35, 1, UsfmParagraphStyle::PoetryIndent1, true);
    assert_eq!(
        classify_verse_discourse_mode(&psa_v1),
        BiblicalDiscourseMode::PoeticStichometry
    );

    // 3. Catálogos topográficos y genealogías en AT (Josué 19, Rut 4) y NT (Mateo 1, Lucas 3)
    for (b, c, v) in [
        ("JOS", 19, 21),
        ("RUT", 4, 18),
        ("1CH", 1, 5),
        ("MAT", 1, 5),
        ("LUK", 3, 24),
    ] {
        let span = make_span(b, c, v, UsfmParagraphStyle::NarrativeParagraph, false);
        assert_eq!(
            classify_verse_discourse_mode(&span),
            BiblicalDiscourseMode::GenealogyOrCatalog,
            "Expected GenealogyOrCatalog for {} {}:{}",
            b,
            c,
            v
        );
    }

    // 4. Silencio tipográfico bicanónico en AT (Génesis 1, 1 Reyes 16, Rut 4)
    assert_eq!(
        canonical_pericope_break_at_verse("GEN", 1, 14),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );
    assert_eq!(
        canonical_pericope_break_at_verse("1KI", 16, 29),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );
    assert_eq!(
        canonical_pericope_break_at_verse("1KI", 16, 15),
        Some(CanonicalPericopeBreak::ClosedMinorBreak)
    );

    // 5. Silencio tipográfico bicanónico en NT (Lucas 22:66, Lucas 23:6, 13, 26 de la Foto 3, Mateo 5, Romanos 8, Apocalipsis 21)
    assert_eq!(
        canonical_pericope_break_at_verse("LUK", 22, 66),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );
    assert_eq!(
        canonical_pericope_break_at_verse("LUK", 23, 6),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );
    assert_eq!(
        canonical_pericope_break_at_verse("LUK", 23, 13),
        Some(CanonicalPericopeBreak::ClosedMinorBreak)
    );
    assert_eq!(
        canonical_pericope_break_at_verse("LUK", 23, 26),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );
    assert_eq!(
        canonical_pericope_break_at_verse("MAT", 5, 17),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );
    assert_eq!(
        canonical_pericope_break_at_verse("ROM", 8, 28),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );
    assert_eq!(
        canonical_pericope_break_at_verse("REV", 21, 9),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );

    // Versículos intermedios de una oración fluyen continuamente (None)
    let luk_23_7 = make_span("LUK", 23, 7, UsfmParagraphStyle::NarrativeParagraph, false);
    assert_eq!(
        classify_verse_discourse_mode(&luk_23_7),
        BiblicalDiscourseMode::ContinuousProse {
            pericope_break: None
        }
    );
}

#[test]
fn test_round5_rosetta_66_books_completeness_and_aliases() {
    let rosetta = canonical_66_books_rosetta();
    assert_eq!(
        rosetta.len(),
        66,
        "Rosetta table must contain exactly 66 books"
    );
    let total_chapters: u16 = rosetta.iter().map(|b| b.chapters).sum();
    assert_eq!(
        total_chapters as usize, CANONICAL_CHAPTERS_COUNT,
        "Rosetta table must sum to 1,189 chapters"
    );

    let eponymous_count = rosetta.iter().filter(|b| b.is_eponymous).count();
    let conceptual_count = rosetta.iter().filter(|b| !b.is_eponymous).count();
    assert_eq!(eponymous_count, 48, "48 eponymous/toponymic books");
    assert_eq!(conceptual_count, 18, "18 conceptual books");

    // Verificar alias culturales en español (Apocalipsis / Revelación / Revelaciones / Rev / Ap)
    for alias in [
        "REV",
        "Ap",
        "Rev",
        "Apocalipsis",
        "Revelación",
        "Revelaciones",
        "66",
    ] {
        let resolved = resolve_book_by_code_or_alias(alias)
            .unwrap_or_else(|| panic!("Failed resolving alias '{}'", alias));
        assert_eq!(resolved.usfm_id, "REV");
        assert_eq!(resolved.ordinal, 66);
    }

    // Verificar Santiago / Jacobo / Stg / Jac / James
    for alias in ["JAS", "Stg", "Santiago", "Jacobo", "Jac", "James"] {
        let resolved = resolve_book_by_code_or_alias(alias)
            .unwrap_or_else(|| panic!("Failed resolving alias '{}'", alias));
        assert_eq!(resolved.usfm_id, "JAS");
        assert_eq!(resolved.ordinal, 59);
    }

    // Verificar resolución en Hebreo, Árabe, Japonés e Hindi
    assert_eq!(
        resolve_book_by_code_or_alias("בראשית").unwrap().usfm_id,
        "GEN"
    );
    assert_eq!(
        resolve_book_by_code_or_alias("התגלות").unwrap().usfm_id,
        "REV"
    );
    assert_eq!(
        resolve_book_by_code_or_alias("التكوين").unwrap().usfm_id,
        "GEN"
    );
    assert_eq!(
        resolve_book_by_code_or_alias("الرؤيا").unwrap().usfm_id,
        "REV"
    );
    assert_eq!(
        resolve_book_by_code_or_alias("創世記").unwrap().usfm_id,
        "GEN"
    );
    assert_eq!(
        resolve_book_by_code_or_alias("उत्पत्ति").unwrap().usfm_id,
        "GEN"
    );

    // Verificar formato bimodal en O'dam (stp) y macro-lenguas
    let stp_gen = format_rosetta_book_badge("GEN", "stp");
    assert!(
        stp_gen.contains("01 Gén")
            && stp_gen.contains("Na pai' dhuuk")
            && stp_gen.contains("Génesis")
    );
    let stp_rev = format_rosetta_book_badge("REV", "stp");
    assert!(stp_rev.contains("66 Ap/Rev") && stp_rev.contains("Ñi'ook na jix kupi'ook"));
    let he_gen = format_rosetta_book_badge("GEN", "he");
    assert_eq!(he_gen, "01 בר׳ · בראשית");
    let ar_gen = format_rosetta_book_badge("GEN", "ar");
    assert_eq!(ar_gen, "٠١ تك · التكوين");
}

#[test]
fn test_80_canonical_blocks_stationery_card_and_visual_budget() {
    let blocks = canonical_80_blocks();
    assert_eq!(blocks.len(), CANONICAL_BLOCKS_COUNT);
    assert_eq!(blocks.first().unwrap().block_id, "BLK-001");
    assert_eq!(blocks.last().unwrap().block_id, "BLK-080");

    // Verificar CachelineEf < 2.4 KB para los 1,189 capítulos canónicos (GOLD-502, Decisión 17C)
    let offsets: Vec<u32> = (0..CANONICAL_CHAPTERS_COUNT as u32)
        .map(|i| i * 380)
        .collect();
    let ef = CachelineEf::from_monotone(&offsets);
    assert!(
        ef.byte_size() < 2400,
        "CachelineEf must occupy < 2.4 KB, got {} bytes",
        ef.byte_size()
    );
    assert_eq!(ef.get(0), Some(0));
    assert_eq!(ef.get(23), Some(23 * 380));
    assert_eq!(ef.get(1188), Some(1188 * 380));

    // Verificar que las consonantes subscritas tibetanas y Coeng jemer midan 0.0 em adicionales (Decisión 50C)
    let tib_base = grapheme_visual_advance_em("ཀ");
    let tib_stacked = grapheme_visual_advance_em("ཀྱ"); // U+0F40 + U+0FB1 (subjoined ya)
    assert!(
        (tib_base - tib_stacked).abs() < 1e-9,
        "Tibetan subjoined consonant U+0FB1 must have 0.0 em horizontal advance"
    );

    let khm_base = grapheme_visual_advance_em("ក");
    let khm_coeng = grapheme_visual_advance_em("ក្ក"); // U+1780 + U+17D2 (Coeng) + U+1780
    assert!(
        (khm_base - khm_coeng).abs() < 1e-9,
        "Khmer Coeng + consonant must have 0.0 em horizontal advance"
    );

    let card = estimate_physical_budget("stp", 32_000.0, 2, true);
    assert!(card.sheets_bond75 > 0);
    assert!(card.step_1_paper.starts_with("1. "));
    assert!(card.step_2_fold_or_cut.starts_with("2. "));
    assert!(card.step_3_stitch.starts_with("3. "));
}

#[test]
fn test_round8_pericopes_map_2150_loaded_and_zero_v8_v16_fallback() {
    let pericopes = crate::polyglot::canonical_66_books_pericopes();
    assert!(
        pericopes.len() >= 2150,
        "Decisión 6R8-C+: canonical_66_books_pericopes must contain >= 2,150 pericope units, got {}",
        pericopes.len()
    );
    // Verificar que GEN 1:8 y GEN 1:16 NO tienen cortes arbitrarios por regla fija v == 8 / v == 16
    assert_eq!(
        canonical_pericope_break_at_verse("GEN", 1, 8),
        None,
        "Decisión 6R8-C+ (DEB-R8-06): GEN 1:8 must not have an arbitrary v == 8 break"
    );
    assert_eq!(
        canonical_pericope_break_at_verse("GEN", 1, 16),
        None,
        "Decisión 6R8-C+ (DEB-R8-06): GEN 1:16 must not have an arbitrary v == 16 break"
    );
    let gen1_breaks = export_chapter_pericope_breaks("GEN", 1);
    assert!(
        gen1_breaks.contains(&(6, "CLOSED_MINOR"))
            && gen1_breaks.contains(&(14, "OPEN_MAJOR"))
            && !gen1_breaks.iter().any(|(v, _)| *v == 8 || *v == 16),
        "GEN 1 breaks must reflect real Petuhah/Setumah boundaries: {:?}",
        gen1_breaks
    );
}

#[test]
fn test_round8_syntactic_closure_gate_blocks_mid_sentence_pericope_split() {
    // Si el versículo anterior termina en coma, punto y coma o dos puntos, la compuerta de clausura sintáctica bloquea el corte
    assert_eq!(
        canonical_pericope_break_with_syntactic_closure(
            "GEN",
            1,
            14,
            Some("Y fue la tarde y la mañana el día tercero,"),
        ),
        None
    );
    assert_eq!(
        canonical_pericope_break_with_syntactic_closure("GEN", 1, 14, Some("Y dijo Dios:"),),
        None
    );
    // Si el versículo anterior termina en punto final, se preserva la frontera real de perícopa
    assert_eq!(
        canonical_pericope_break_with_syntactic_closure(
            "GEN",
            1,
            14,
            Some("Y fue la tarde y la mañana el día tercero."),
        ),
        Some(CanonicalPericopeBreak::OpenMajorBreak)
    );
}

#[test]
fn test_round9_localized_numerals_ar_fa_hi_bn_cjk() {
    assert_eq!(format_localized_numeral(123, "ar", false), "١٢٣");
    assert_eq!(format_localized_numeral(123, "fa", false), "۱۲۳");
    assert_eq!(format_localized_numeral(123, "ur", false), "۱۲۳");
    assert_eq!(format_localized_numeral(123, "hi", false), "१२३");
    assert_eq!(format_localized_numeral(123, "bn", false), "১২৩");
    assert_eq!(format_localized_numeral(1, "zh", true), "第一章");
    assert_eq!(format_localized_numeral(23, "ja", true), "第二十三章");
    assert_eq!(format_localized_numeral(150, "zh", true), "第一百五十章");
    assert_eq!(format_localized_numeral(16, "es", false), "16");
}

#[test]
fn test_round9_effective_threat_class_and_12byte_bitfield_roundtrip() {
    assert_eq!(
        effective_threat_class("MX", "stp"),
        ThreatClassLevel::ClassAOpen
    );
    assert_eq!(
        effective_threat_class("IR", "es"),
        ThreatClassLevel::ClassCUndergroundCamouflage
    );
    assert_eq!(
        effective_threat_class("MX", "fa"),
        ThreatClassLevel::ClassCUndergroundCamouflage
    );
    assert_eq!(stealth_neutral_filename(1, "pdf"), "apuntes_lectura_01.pdf");
    assert_eq!(stealth_neutral_filename(7, "html"), "notas_estudio_07.html");

    let mut states = [0u8; 80];
    states[0] = 1;
    states[15] = 1;
    states[79] = 1;
    let packed = encode_80_blocks_grid_bitfield_12b(&states);
    assert_eq!(packed.len(), 12);
    let unpacked = decode_80_blocks_grid_bitfield_12b(&packed);
    assert_eq!(unpacked, states);
}

#[test]
fn test_round12_landscape_2col_a4_carta_and_bengali_pluricentric_bd_in() {
    let card_a4_2col = estimate_physical_budget_for_paper("bn-BD", 18200.0, 2, true, "A4");
    assert_eq!(card_a4_2col.paper_format, "A4");
    assert_eq!(card_a4_2col.orientation, "Horizontal (Landscape)");
    assert!((card_a4_2col.column_width_mm - 118.5).abs() < 0.2);
    assert_eq!(card_a4_2col.target_cpl, 58);
    assert!(
        card_a4_2col
            .step_2_fold_or_cut
            .contains("Horizontal (Landscape")
    );

    let card_carta_2col = estimate_physical_budget_for_paper("stp", 18200.0, 2, true, "Carta");
    assert_eq!(card_carta_2col.paper_format, "Carta");
    assert_eq!(card_carta_2col.orientation, "Horizontal (Landscape)");
    assert!((card_carta_2col.column_width_mm - 109.7).abs() < 0.2);
    assert_eq!(card_carta_2col.target_cpl, 54);

    let card_a4_1col = estimate_physical_budget_for_paper("en", 14500.0, 1, true, "A4");
    assert_eq!(card_a4_1col.orientation, "Vertical (Portrait)");

    let sample_bn_in = "প্রভু যীশুর ধন্য মানুষ — ঈশ্বর ও পবিত্র আত্মা এবং স্বর্গরাজ্য (মথি ৫)";
    let out_bd =
        crate::usfm_normalizer::transduce_bengali_pluricentric_register(sample_bn_in, "bn-BD");
    assert!(
        out_bd.contains("ঈসা মসীহ"),
        "Expected Isa Mosih in bn-BD: {}",
        out_bd
    );
    assert!(
        out_bd.contains("আল্লাহ"),
        "Expected Allah in bn-BD: {}",
        out_bd
    );
    assert!(
        out_bd.contains("পাক-রূহ"),
        "Expected Pak-Ruh in bn-BD: {}",
        out_bd
    );
    assert!(
        out_bd.contains("আসমানের রাজ্য"),
        "Expected Asmaner Rajyo in bn-BD: {}",
        out_bd
    );
    assert!(out_bd.contains("মতী"), "Expected Moti in bn-BD: {}", out_bd);

    let out_in =
        crate::usfm_normalizer::transduce_bengali_pluricentric_register(&out_bd, "bn-IN");
    assert!(
        out_in.contains("ঈশ্বর"),
        "Expected Ishwar in bn-IN: {}",
        out_in
    );
    assert!(
        out_in.contains("পবিত্র আত্মা"),
        "Expected Pobitro Atma in bn-IN: {}",
        out_in
    );
}
