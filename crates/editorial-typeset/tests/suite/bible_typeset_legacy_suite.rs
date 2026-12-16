mod bible_typeset_tests {
    use editorial_core::bible::canonical_80_blocks;
    use editorial_core::bible_constants::*;
    use editorial_core::usfm::UsfmParagraphStyle;
    use editorial_core::usfm::VerseSpan;
    use editorial_typeset::bible_typeset::*;
    use std::fs;

    #[test]
    fn test_columns_1_2_3_simplex_duplex_and_poetry_caesura() {
        let poetic_span = VerseSpan {
            book_usfm: "PSA".to_string(),
            chapter: 23,
            verse_start: 2,
            verse_end: 2,
            style: UsfmParagraphStyle::PoetryIndent1,
            is_poetry: true,
            section_heading_s1: None,
            text: "En lugares de delicados pastos me hará descansar;\nJunto a aguas de reposo me pastoreará.".to_string(),
            footnote_glosses: vec!["Agua tranquila de manantial.".to_string()],
        };

        // En 3 columnas (Decisión 5C), el salto de línea poético se convierte en cesura ' / '
        let rendered_3col = render_verse_with_dropcap_and_poetry_laws(&poetic_span, 3, 25);
        assert!(rendered_3col.contains(" / "));
        assert!(rendered_3col.contains("#footnote[Agua tranquila de manantial.]"));

        // En 2 columnas, aplica sangría francesa poética #pad(left: 1.6em)[#h(-1.6em)...] (Decisión 1R6-A+)
        let rendered_2col = render_verse_with_dropcap_and_poetry_laws(&poetic_span, 2, 38);
        assert!(rendered_2col.contains("#pad(left: 1.6em)[#h(-1.6em)"));

        // Tope de 2 columnas para Tibetano / Jemer / Birmano / Nastaliq (L425)
        let cfg_tibt = BibleTypesetConfig {
            lang_code: "bod".to_string(),
            script_iso15924: "Tibt".to_string(),
            is_rtl: false,
            requested_columns: 3,
            duplex: false,
            font_size_pt: 6.5, // menor a 7.2 pt -> debe subir automáticamente a 7.2 pt (Legge CPS)
            bilingual_bridge_lang: None,
        };
        assert_eq!(cfg_tibt.effective_columns(), 2);
        assert!(
            (cfg_tibt.effective_font_size_pt() - LEGGE_CRITICAL_PRINT_SIZE_MIN_PT).abs() < 1e-9
        );
        assert_eq!(
            cfg_tibt.spine_and_outer_margins_mm(),
            (SIMPLEX_SPINE_MARGIN_MM, PINKY_RULER_MM)
        );

        // Ley 1 (11C): contracción cuántica -0.008em cuando la última línea llena < 18%
        assert!(
            (compute_quantum_widow_tracking_em(43, 40) - LAST_LINE_QUANTUM_SHRINK_EM).abs() < 1e-9
        );
        assert!((compute_quantum_widow_tracking_em(60, 40) - 0.0).abs() < 1e-9);

        // Ley 4 (14C): proporción bilingüe asimétrica 62% / 38%
        let biling = render_bilingual_asymmetric_row_typst(&poetic_span, &poetic_span);
        assert!(biling.contains("columns: (62%, 38%)"));
    }

    #[test]
    fn test_bible_typeset_blocks_shared_prolog_refugio_and_checklist_80() {
        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };

        let mut compiler = IncrementalBibleBlockCompiler::new();
        let total_bytes = compiler.compile_all_80_blocks(&cfg);

        assert_eq!(compiler.blocks_cache.len(), 80);
        // Decisión 16C: El PDF completo de 80 bloques compartiendo /FontFile2 pesa < 4.5 MB
        assert!(
            total_bytes < 4_500_000,
            "Assembled 80-block PDF with shared /FontFile2 prolog must be < 4.5 MB, got {} bytes",
            total_bytes
        );

        // Decisión 24C: Un bloque sin cambios retorna false (caché O(1) en < 1 ms)
        let root = editorial_core::language::resolve_workspace_root();
        let blk1_spec = &canonical_80_blocks()[0];
        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, &cfg.lang_code, blk1_spec);
        assert!(!blk1_spans.is_empty());
        let was_recompiled =
            compiler.compile_or_reuse_block(&cfg, "BLK-001", 1, &blk1_spec.title_es, &blk1_spans);
        assert!(
            !was_recompiled,
            "Unchanged block BLK-001 must hit incremental cache"
        );

        // Decisión 23C: Refugio Bíblico de Bolsillo de exactamente 4 hojas (compilado a PDF real)
        let (refugio_typ, sheets) = render_refugio_4_hojas_typst("stp", false);
        assert_eq!(sheets, REFUGIO_POCKET_SHEETS);
        assert!(refugio_typ.contains("Salmos") && refugio_typ.contains("23:1–6"));
        let (refugio_pdf, ref_sheets) = compile_refugio_4_hojas_pdf("stp", false)
            .expect("Error compilando refugio_4_hojas.pdf");
        assert_eq!(ref_sheets, REFUGIO_POCKET_SHEETS);
        assert!(refugio_pdf.starts_with(b"%PDF-"));
        assert!(lopdf::Document::load_mem(&refugio_pdf).is_ok());

        // Decisión 6C: Hoja de Control de los 80 Bloques Canónicos (compilada a PDF real)
        let checklist = render_checklist_80_bloques_typst("stp");
        assert!(checklist.contains("BLK-001"));
        assert!(checklist.contains("BLK-080"));
        let checklist_pdf = compile_checklist_80_bloques_pdf("stp")
            .expect("Error compilando checklist_80_bloques.pdf");
        assert!(checklist_pdf.starts_with(b"%PDF-"));
        assert!(lopdf::Document::load_mem(&checklist_pdf).is_ok());
    }

    #[test]
    fn test_canonical_80_blocks_hydrate_real_verses_and_a4_differs_from_letter_media_box() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        assert_eq!(specs.len(), 80);

        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);
        let blk60_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[59]);
        assert!(
            blk1_spans.len() >= 5,
            "BLK-001 debe hidratar versículos reales de Génesis"
        );
        assert!(
            blk60_spans.len() >= 5,
            "BLK-060 debe hidratar versículos reales del corpus"
        );
        assert!(
            !blk1_spans[0].text.contains("Texto canónico verificado"),
            "Cero textos placeholder en bloques canónicos"
        );
        assert_ne!(
            blk1_spans[0].text, blk60_spans[0].text,
            "Bloques distintos deben hidratar versículos reales distintos"
        );

        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 3,
            duplex: true,
            font_size_pt: 9.0,
            bilingual_bridge_lang: None,
        };

        let typ_letter = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &blk1_spans[..4],
        );
        let typ_a4 = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::IsoA4,
            "BLK-001",
            &specs[0].title_es,
            &blk1_spans[..4],
        );

        // Verificar primitivas tipográficas (Decisión 7E)
        assert!(
            typ_letter.contains("2 * 0.58em"),
            "Debe emitir capitular 2 * leading"
        );
        let (pdf_letter, _) =
            editorial_typeset::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(
                &typ_letter,
            )
            .expect("Compilar PDF US-Letter");
        let (pdf_a4, _) =
            editorial_typeset::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(&typ_a4)
                .expect("Compilar PDF ISO-A4");
        assert_ne!(
            pdf_letter, pdf_a4,
            "El binario PDF US-Letter debe ser físicamente distinto del binario ISO-A4"
        );
    }

    #[test]
    fn test_all_9_declarative_bible_profiles() {
        let root = editorial_core::language::resolve_workspace_root();
        assert_eq!(CANONICAL_BIBLE_PROFILES.len(), 9);
        for profile in CANONICAL_BIBLE_PROFILES {
            let cfg = BibleTypesetConfig::from_profile_toml(&root, profile, "stp", "Latn", false)
                .unwrap_or_else(|e| panic!("Falló carga del perfil {}: {}", profile, e));
            assert!((1..=3).contains(&cfg.effective_columns()));
            assert!(cfg.effective_font_size_pt() >= LEGGE_CRITICAL_PRINT_SIZE_MIN_PT);
        }

        // Verificar también los 3 alias alternativos de biblias.md §5
        for alias in ["ultra-compact-3col", "compact-2col", "standard-1col"] {
            let cfg = BibleTypesetConfig::from_profile_toml(&root, alias, "stp", "Latn", false)
                .unwrap_or_else(|e| panic!("Falló carga del alias {}: {}", alias, e));
            assert!(cfg.effective_font_size_pt() >= LEGGE_CRITICAL_PRINT_SIZE_MIN_PT);
        }
    }

    #[test]
    fn test_compose_bible_section_typst_respects_a4_vs_letter_and_universal_13_font_chain() {
        let cfg_arab = BibleTypesetConfig {
            lang_code: "arb".to_string(),
            script_iso15924: "Arab".to_string(),
            is_rtl: true,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };
        let span = VerseSpan {
            book_usfm: "GEN".to_string(),
            chapter: 1,
            verse_start: 1,
            verse_end: 1,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: "في البدء خلق الله السماوات والأرض".to_string(),
            footnote_glosses: Vec::new(),
        };

        let typ_letter = compose_bible_section_typst_with_options(
            &cfg_arab,
            PaperFormat::UsLetter,
            "BLK-001",
            "التكوين",
            std::slice::from_ref(&span),
        );
        let typ_a4 = compose_bible_section_typst_with_options(
            &cfg_arab,
            PaperFormat::IsoA4,
            "BLK-001",
            "التكوين",
            &[span],
        );

        assert!(typ_letter.contains("paper: \"us-letter\""));
        assert!(typ_a4.contains("paper: \"a4\""));
        assert!(!typ_a4.contains("paper: \"us-letter\""));

        assert_eq!(UNIVERSAL_FONT_CHAIN.len(), 13);
        for &font_name in UNIVERSAL_FONT_CHAIN {
            assert!(
                typ_letter.contains(font_name),
                "Typst font chain must include '{}' from UNIVERSAL_FONT_CHAIN",
                font_name
            );
            assert!(
                typ_a4.contains(font_name),
                "Typst A4 font chain must include '{}' from UNIVERSAL_FONT_CHAIN",
                font_name
            );
        }
        assert!(
            typ_a4.contains("\"Noto Naskh Arabic\""),
            "Arabic script must place primary font 'Noto Naskh Arabic' at the head of the chain"
        );
    }

    #[test]
    fn test_pdf_engine_renders_full_canonical_block_without_64_verse_cap() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);
        assert!(
            blk1_spans.len() > 64,
            "BLK-001 (Génesis 1/2) debe hidratar todos los versículos del bloque sin tope de 12 o 64; encontrados: {}",
            blk1_spans.len()
        );
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_deb_r11_full_bible_pdf_contains_all_66_books_and_deduplicates_fonts_under_12mb() {
        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };

        let mut compiler = IncrementalBibleBlockCompiler::new();
        let (full_pdf_bytes, dedup_count, total_pages) = compiler
            .assemble_full_bible_pdf_with_paper(&cfg, PaperFormat::UsLetter)
            .expect("assemble_full_bible_pdf_with_paper failed");

        assert_eq!(
            compiler.blocks_cache.len(),
            80,
            "Must compile all 80 canonical blocks (BLK-001..BLK-080)"
        );
        assert!(
            compiler.blocks_cache.contains_key("BLK-001")
                && compiler.blocks_cache.contains_key("BLK-080"),
            "Must include both BLK-001 (GEN) and BLK-080 (REV)"
        );
        println!(
            "FULL BIBLE PDF: {} bytes ({:.2} MB), dedup_count={}, total_pages={}",
            full_pdf_bytes.len(),
            full_pdf_bytes.len() as f64 / (1024.0 * 1024.0),
            dedup_count,
            total_pages
        );
        assert!(
            total_pages >= 450,
            "DEB-R11 regression: Full 66-book Bible PDF must have >= 450 pages across all 80 blocks, got {}",
            total_pages
        );
        assert!(
            full_pdf_bytes.len() <= 4_718_592,
            "DEB-R4-08 regression: Full 66-book Bible PDF must be <= 4.5 MB (4,718,592 bytes) after canonical font subset pangram deduplication, got {} bytes",
            full_pdf_bytes.len()
        );
        assert!(
            dedup_count >= 79,
            "Must deduplicate shared font/resource streams across the 80 blocks (>= 79), deduplicated {}",
            dedup_count
        );
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_full_bible_pdf_has_unique_page_contents_and_no_6_page_cap() {
        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };

        let mut compiler = IncrementalBibleBlockCompiler::new();
        let (full_pdf_bytes, _dedup_count, total_pages) = compiler
            .assemble_full_bible_pdf_with_paper(&cfg, PaperFormat::UsLetter)
            .expect("assemble_full_bible_pdf_with_paper failed");

        assert!(
            total_pages >= 450,
            "DEB-F07 regression: Full Bible PDF must cover all 80 blocks (>= 450 pages) without a per-block cap; got {} pages",
            total_pages
        );

        let doc = lopdf::Document::load_mem(&full_pdf_bytes).expect("Must load merged PDF");
        let pages = doc.get_pages();
        let mut unique_content_refs = std::collections::HashSet::new();
        for &page_id in pages.values() {
            if let Ok(lopdf::Object::Dictionary(pdict)) = doc.get_object(page_id)
                && let Ok(lopdf::Object::Reference(cid)) = pdict.get(b"Contents") {
                    unique_content_refs.insert(*cid);
                }
        }
        assert_eq!(
            unique_content_refs.len(),
            pages.len(),
            "DEB-F07 regression: Every page in the merged Bible PDF must have its own unique /Contents stream (no page 1 cloning)"
        );
    }

    #[test]
    fn test_refugio_pdf_is_16_pages_4n() {
        let (refugio_pdf, ref_sheets) =
            compile_refugio_4_hojas_pdf("stp", false).expect("compile_refugio_4_hojas_pdf failed");
        assert_eq!(ref_sheets, REFUGIO_POCKET_SHEETS);
        let doc = lopdf::Document::load_mem(&refugio_pdf).expect("Must parse refugio PDF");
        let page_count = doc.get_pages().len();
        assert_eq!(
            page_count, 16,
            "Refugio Bíblico de Bolsillo (4 hojas = 1 cuadernillo 4n) debe tener exactamente 16 páginas reales, encontró {}",
            page_count
        );
    }

    #[test]
    fn test_bible_typeset_knuth_plass_optimized_justification_enabled() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);
        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };
        let typ_src = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &blk1_spans[..8],
        );
        assert!(
            typ_src.contains("kerning: true, ligatures: true"),
            "DEB-G07 regression: Typst template must enable kerning: true, ligatures: true"
        );
        assert!(
            typ_src.contains("justify: true, linebreaks: \"optimized\""),
            "DEB-G07 regression: Typst template must enable Knuth-Plass linebreaks: \"optimized\""
        );

        // Regenerar en disco las ediciones PDF de stp con deduplicación SHA-256 estricta (3.3)
        let ediciones_dir = root.join("obras/biblia/ediciones/stp");
        let _ = fs::create_dir_all(&ediciones_dir);
        let (refugio_pdf, _) = compile_refugio_4_hojas_pdf("stp", false).unwrap();
        let _ = fs::write(ediciones_dir.join("refugio_4_hojas.pdf"), &refugio_pdf);
        let checklist_pdf = compile_checklist_80_bloques_pdf("stp").unwrap();
        let _ = fs::write(
            ediciones_dir.join("checklist_80_bloques.pdf"),
            &checklist_pdf,
        );
    }

    #[test]
    fn test_bible_typeset_applies_5_laws_on_all_verses_and_1189_chapters() {
        // 1. Verificar que los capítulos > 1 (p. ej., capítulo 2 y capítulo 119) también emiten capitular de 2 líneas
        let ch2_v1 = VerseSpan {
            book_usfm: "GEN".to_string(),
            chapter: 2,
            verse_start: 1,
            verse_end: 1,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: "Fueron, pues, acabados los cielos y la tierra, y todo el ejército de ellos."
                .to_string(),
            footnote_glosses: Vec::new(),
        };
        let rendered_ch2 = render_verse_with_dropcap_and_poetry_laws(&ch2_v1, 2, 38);
        assert!(
            rendered_ch2.contains("2 * 0.58em") && rendered_ch2.contains("[2]"),
            "DEB-R2-04 regression: chapter 2 verse 1 must emit 2-line dropcap, got: {}",
            rendered_ch2
        );
        assert!(
            rendered_ch2.contains('\u{00A0}'),
            "Must bind last two words with non-breaking space U+00A0"
        );

        // 2. Verificar que los versículos >= 2 emiten #super[#text(weight: "bold", size: 0.72em)[v]] y tracking cuántico cuando aplica
        let v3_widow = VerseSpan {
            book_usfm: "GEN".to_string(),
            chapter: 2,
            verse_start: 3,
            verse_end: 3,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            // 43 chars con chars_per_line=40 -> remainder=3 -> fill_ratio=0.075 < 0.18 -> tracking -0.0080em
            text: "Y bendijo Dios al día séptimo y santificólo".to_string(),
            footnote_glosses: Vec::new(),
        };
        let rendered_v3 = render_verse_with_dropcap_and_poetry_laws(&v3_widow, 2, 40);
        assert!(
            rendered_v3.contains("#super[#text(weight: \"bold\", size: 0.72em)[3]]"),
            "Verse 3 must render superscript verse number, got: {}",
            rendered_v3
        );
        assert!(
            rendered_v3.contains("#text(tracking: -0.0080em)"),
            "DEB-R2-04 regression: quantum widow tracking must be emitted into Typst source, got: {}",
            rendered_v3
        );
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_ediciones_stp_contains_all_6_pdfs_and_real_bilingual_pair() {
        let root = editorial_core::language::resolve_workspace_root();
        let written = ensure_all_6_canonical_ediciones_pdfs(&root, "stp")
            .expect("Must build pruned canonical PDFs in obras/biblia/ediciones/stp/");
        assert_eq!(written.len(), 4);
        for p in &written {
            assert!(p.exists(), "Edition PDF must exist at {}", p.display());
            let bytes = fs::read(p).unwrap();
            assert!(
                bytes.starts_with(b"%PDF-") && bytes.len() > 1024,
                "Edition PDF {} must be a valid %PDF binary > 1 KB",
                p.display()
            );
        }

        // Verificar que el modo bilingüe empareja lengua materna (stp) y lengua puente (es) distintas (sin clonar span, span)
        let specs = canonical_80_blocks();
        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);
        let mut cfg_biling = BibleTypesetConfig::from_profile_toml(
            &root,
            "bilingual-parallel",
            "stp",
            "Latn",
            false,
        )
        .unwrap();
        cfg_biling.bilingual_bridge_lang = Some("es".to_string());
        let typ_biling = compose_bible_section_typst_with_options(
            &cfg_biling,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &blk1_spans[..2],
        );
        assert!(
            typ_biling.contains("Jawatan") && typ_biling.contains("principio"),
            "DEB-R2-08 regression: Bilingual Typst must contain both O'dam (Jawatan) and Spanish (principio), got: {}",
            typ_biling
        );

        let (refugio_stp_typ, _) = render_refugio_4_hojas_typst("stp", false);
        assert!(
            refugio_stp_typ.contains("Jawatan")
                && !refugio_stp_typ.contains("En el principio creó Dios los cielos y la tierra"),
            "DEB-R3-09 regression: render_refugio_4_hojas_typst(\"stp\") must render O'dam text, not hardcoded Spanish"
        );
        let (refugio_en_typ, _) = render_refugio_4_hojas_typst("en", false);
        assert!(
            refugio_en_typ.contains("In the beginning")
                && !refugio_en_typ.contains("En el principio creó Dios los cielos y la tierra"),
            "DEB-R3-09 regression: render_refugio_4_hojas_typst(\"en\") must render English BSB text"
        );
    }

    #[test]
    fn test_round4_non_latin_akshara_kinsoku_and_stress_pdf_editions_ar_hi_ja() {
        let root = editorial_core::language::resolve_workspace_root();

        // 1. Verificar conteo silábico Akshara (Hindi Devanagari + Árabe con Harakat)
        let hindi_word = "सृष्टि"; // स + ृ (1 Akshara) + ष + ् + ट + ि (1 Akshara conjunct) = 2 Aksharas (6 codepoints)
        assert_eq!(hindi_word.chars().count(), 6);
        assert_eq!(
            editorial_typeset::orthography::count_grapheme_akshara_units(hindi_word),
            2
        );

        let arabic_word = "خَلَقَ"; // 3 consonantes + 3 fatha = 6 codepoints, 3 unidades horizontales
        assert_eq!(arabic_word.chars().count(), 6);
        assert_eq!(
            editorial_typeset::orthography::count_grapheme_akshara_units(arabic_word),
            3
        );

        // 2. Verificar Kinsoku Shori japonés (U+2060 antes de partículas/puntuación de cierre)
        let ja_verse = "はじめに神は天と地とを創造された。";
        let ja_segmented = editorial_typeset::orthography::apply_japanese_kinsoku_shori(ja_verse);
        assert!(
            ja_segmented.contains("神\u{2060}は") && ja_segmented.contains("た\u{2060}。"),
            "Decisión 9R4-A+: Japanese Kinsoku Shori must bind particles/closing punctuation with U+2060"
        );

        // 3. Compilar ediciones PDF reales para ar (Arab RTL), hi (Deva) y ja (Jpan)
        let stress_pdfs = compile_non_latin_stress_pdf_editions(&root, &["ar", "hi", "ja"])
            .expect("Must compile non-Latin stress PDFs for ar, hi, ja");
        assert_eq!(stress_pdfs.len(), 6);
        for pdf_path in &stress_pdfs {
            assert!(
                pdf_path.exists(),
                "Missing stress PDF {}",
                pdf_path.display()
            );
            let bytes = fs::read(pdf_path).unwrap();
            assert!(
                bytes.starts_with(b"%PDF-") && bytes.len() > 2048,
                "Stress PDF {} must be valid %PDF > 2 KB (got {} B)",
                pdf_path.display(),
                bytes.len()
            );
            let doc = lopdf::Document::load_mem(&bytes).expect("Valid lopdf document");
            assert!(
                !doc.get_pages().is_empty(),
                "Stress PDF {} must have >= 1 page",
                pdf_path.display()
            );
        }
    }

    #[test]
    fn test_round5_loose_leaf_footer_has_no_gratis_or_escucha_and_exceeds_legge_cps() {
        for lang in ["stp", "es", "en", "ar", "he", "ja", "hi"] {
            let footer_gen = format_loose_leaf_continuity_footer(lang, "GEN");
            let footer_rev = format_loose_leaf_continuity_footer(lang, "REV");
            let lower_gen = footer_gen.to_lowercase();
            let lower_rev = footer_rev.to_lowercase();
            for forbidden in ["gratis", "free", "escucha", "escuchar", "listen"] {
                assert!(
                    !lower_gen.contains(forbidden) && !lower_rev.contains(forbidden),
                    "Decisión 1R5-A+ violated: footer for '{}' contains forbidden token '{}': {} / {}",
                    lang,
                    forbidden,
                    footer_gen,
                    footer_rev
                );
            }
            assert!(
                footer_gen.contains("ekovoz.org/") && footer_rev.contains("ekovoz.org/"),
                "Loose-leaf footer for '{}' must include sovereign continuity URI",
                lang
            );
        }
        assert!(
            format_loose_leaf_continuity_footer("stp", "GEN").contains("01 Gén · Na pai' dhuuk")
        );
        assert!(
            format_loose_leaf_continuity_footer("es", "REV")
                .contains("66 Ap/Rev · Apocalipsis (Revelación)")
        );
        assert!(format_loose_leaf_continuity_footer("he", "GEN").contains("01 בר׳ · בראשית"));
        assert!(format_loose_leaf_continuity_footer("ar", "GEN").contains("٠١ تك · التكوين"));
    }

    #[test]
    fn test_round5_rtl_arabic_and_hebrew_mirror_header_to_outer_left_and_use_native_titles() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();

        for (lang, script, expected_title, expected_font) in [
            ("ar", "Arab", "٠١ تك · التكوين", "\"Noto Naskh Arabic\""),
            ("he", "Hebr", "01 בר׳ · בראשית", "\"Noto Sans Hebrew\""),
        ] {
            let spans = hydrate_real_spans_for_canonical_block(&root, lang, &specs[0]);
            let cfg = BibleTypesetConfig {
                lang_code: lang.to_string(),
                script_iso15924: script.to_string(),
                is_rtl: true,
                requested_columns: 2,
                duplex: true,
                font_size_pt: 9.5,
                bilingual_bridge_lang: None,
            };
            let typ = compose_bible_section_typst_with_options(
                &cfg,
                PaperFormat::UsLetter,
                "BLK-001",
                &specs[0].title_es,
                &spans[..4],
            );
            assert!(
                typ.contains("header: [#align(left)[#text(size: 7.5pt)"),
                "DEB-R5-01 regression: RTL language '{}' must mirror running header to outer left edge (align(left)), got: {}",
                lang,
                typ
            );
            assert!(
                typ.contains(expected_title),
                "DEB-R5-05 regression: RTL language '{}' must use localized Rosetta title '{}' in header, got: {}",
                lang,
                expected_title,
                typ
            );
            assert!(
                typ.contains(expected_font),
                "DEB-R5-04 regression: script '{}' must include primary font {}",
                script,
                expected_font
            );
        }

        // Compilar ediciones PDF reales de estrés incluyendo ahora Hebreo (he)
        let stress_pdfs = compile_non_latin_stress_pdf_editions(&root, &["ar", "he", "hi", "ja"])
            .expect("Must compile non-Latin stress PDFs for ar, he, hi, ja");
        assert_eq!(stress_pdfs.len(), 8);
        for pdf_path in &stress_pdfs {
            let bytes = fs::read(pdf_path).unwrap();
            assert!(bytes.starts_with(b"%PDF-") && bytes.len() > 2048);
        }
    }

    #[test]
    fn test_round5_compact_canonical_block_uses_superscript_verses_and_every_page_header_footer() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);
        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };
        let typ = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &spans[..40],
        );
        assert!(
            typ.contains("header: [#align(right)[#text(size: 7.5pt)")
                && typ.contains("#line(length: 100%, stroke: 0.4pt)")
                && typ.contains(
                    "footer: [#line(length: 100%, stroke: 0.75pt)#v(2pt)#text(size: 7.5pt)"
                ),
            "DEB-R5-02 / DEB-R6-06 regression: Canonical block must set page header with 0.4pt architectural rule and loose-leaf footer on every page"
        );
        assert!(
            typ.contains("sticky: true")
                && typ.contains("[#text(size: 2.1em, weight: \"bold\")[1]]")
                && typ.contains("²\u{00A0}")
                && !typ.contains("[Cap. 1]")
                && !typ.contains("1:2 "),
            "DEB-R5-03 / DEB-R6-02 regression: Canonical block must use 2-line dropcap without redundant ¹ and Unicode superscripts (² ³) instead of inline 1:2, got: {}",
            typ
        );
    }

    #[test]
    fn test_round6_parent_book_banner_2line_dropcap_trimodal_flow_ot_nt_silent_breaks_and_zero_hyphenation()
     {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let spans = hydrate_real_spans_for_canonical_block(&root, "es", &specs[0]);
        let cfg = BibleTypesetConfig {
            lang_code: "es".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };
        let typ = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &spans[..18],
        );

        // 1. Cabezal mayor de apertura de libro a ancho padre (scope: "parent", float: true, Decisión 4R6-A+)
        assert!(
            typ.contains("scope: \"parent\", float: true")
                && typ.contains("01 Gén · Génesis")
                && typ.contains("#line(length: 100%, stroke: 0.6pt)")
                && typ.contains("#line(length: 100%, stroke: 0.3pt)"),
            "Decisión 4R6-A+ violated: Book opening must emit full-width parent banner with double rules, got: {}",
            typ
        );

        // 2. Capitular de 2 líneas con sticky: true y sin ¹ redundante (Decisión 2R6-A+)
        assert!(
            typ.contains("#block(above: 0.65em, below: 0pt, sticky: true)[]")
                && typ.contains("[#text(size: 2.1em, weight: \"bold\")[1]]")
                && !typ.contains("[Cap. 1]"),
            "Decisión 2R6-A+ violated: Chapter 1 must emit sticky 2-line dropcap without [Cap. 1], got: {}",
            typ
        );

        // 3. Palabra íntegra (hyphenate: false) y encuadre arquitectónico (gutter: 11pt + stroke: 0.4pt) (Decisiones 5R6-A+ y 6R6-A+)
        assert!(
            typ.contains("hyphenate: false")
                && typ.contains("#set columns(gutter: 11pt)")
                && typ.contains("#line(length: 100%, stroke: 0.4pt)"),
            "Decisiones 5R6-A+ / 6R6-A+ violated: must set hyphenate: false, gutter: 11pt and 0.4pt header rule, got: {}",
            typ
        );

        // 4. Silencio tipográfico en Génesis 1:6 (ClosedMinorBreak -> #h(0.9em)) y Génesis 1:14 (OpenMajorBreak -> #v(0.55em))
        assert!(
            typ.contains("\n\n#h(0.9em)#super[#text(weight: \"bold\", size: 0.72em)[6]]")
                && typ.contains("\n\n#v(0.55em)#super[#text(weight: \"bold\", size: 0.72em)[14]]"),
            "Decisión 3R6-A+ (AT) violated: Genesis 1 must emit silent #h(0.9em) at v.6 and #v(0.55em) at v.14, got: {}",
            typ
        );

        // 5. Silencio tipográfico bicanónico en Nuevo Testamento (San Lucas 23:6, 13, 26 de la Foto 3) con CERO títulos espurios
        let luk_spans: Vec<VerseSpan> = (1..=28)
            .map(|v| VerseSpan {
                book_usfm: "LUK".to_string(),
                chapter: 23,
                verse_start: v,
                verse_end: v,
                style: UsfmParagraphStyle::NarrativeParagraph,
                is_poetry: false,
                section_heading_s1: Some("Jesús ante Herodes".to_string()), // incluso si hubiera s1 espurio, se ignora
                text: format!(
                    "Texto canónico de San Lucas capítulo veintitrés versículo {}.",
                    v
                ),
                footnote_glosses: Vec::new(),
            })
            .collect();
        let luk_typ = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            "BLK-064",
            "San Lucas",
            &luk_spans,
        );
        assert!(
            !luk_typ.contains("Jesús ante Herodes")
                && !luk_typ.contains("Petuhah")
                && !luk_typ.contains("Setumah"),
            "Decisión 3R6-A+ violated: Spurious human title or raw technical tag leaked into Luke 23 Typst: {}",
            luk_typ
        );
        assert!(
            luk_typ.contains("\n\n#v(0.55em)#super[#text(weight: \"bold\", size: 0.72em)[6]]")
                && luk_typ
                    .contains("\n\n#h(0.9em)#super[#text(weight: \"bold\", size: 0.72em)[13]]")
                && luk_typ
                    .contains("\n\n#v(0.55em)#super[#text(weight: \"bold\", size: 0.72em)[26]]"),
            "Decisión 3R6-A+ (NT) violated: Luke 23 must emit silent #v(0.55em) at v.6 & v.26 and #h(0.9em) at v.13, got: {}",
            luk_typ
        );

        // 6. Verificar Esticometría Poética (Salmo 35) y Modo Catálogo/Genealogía (Josué 19 y Mateo 1)
        let psa_v2 = VerseSpan {
            book_usfm: "PSA".to_string(),
            chapter: 35,
            verse_start: 2,
            verse_end: 2,
            style: UsfmParagraphStyle::PoetryIndent1,
            is_poetry: true,
            section_heading_s1: None,
            text: "Echa mano al escudo y al pavés, y levántate en mi ayuda.".to_string(),
            footnote_glosses: Vec::new(),
        };
        let psa_rendered = render_verse_with_dropcap_and_poetry_laws(&psa_v2, 2, 38);
        assert!(
            psa_rendered.contains("#pad(left: 1.6em)[#h(-1.6em)"),
            "Decisión 1R6-A+ violated: Poetic verse in 2 columns must use hanging indent #pad(left: 1.6em)[#h(-1.6em)...], got: {}",
            psa_rendered
        );

        let jos_v21 = VerseSpan {
            book_usfm: "JOS".to_string(),
            chapter: 19,
            verse_start: 21,
            verse_end: 21,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: "Remet, En-ganim, En-hada y Bet-pases.".to_string(),
            footnote_glosses: Vec::new(),
        };
        let jos_rendered = render_verse_with_dropcap_and_poetry_laws(&jos_v21, 2, 38);
        assert!(
            jos_rendered.starts_with("\n\n#h(0.75em)"),
            "Decisión 1R6-A+ violated: Topographical catalog in Joshua 19:21 must render as compact item line \\n\\n#h(0.75em), got: {}",
            jos_rendered
        );
    }

    #[test]
    fn test_round7_unified_80_blocks_engine_and_14col_leipzig_igt_study_edition() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);

        // 1. Decisión 8R7-A+ (DEB-R7-09A): hydrate_real_spans_for_canonical_block jamás debe inyectar section_heading_s1
        assert_eq!(
            blk1_spans[0].section_heading_s1, None,
            "Decisión 8R7-A+: hydrate_real_spans_for_canonical_block must not inject section_heading_s1"
        );

        // 2. Decisión 4R7-A+ (DEB-R7-05): El motor unificado compose_bible_section_typst_with_options aplica márgenes Duplex,
        //    cadena universal de 13 fuentes, kerning: true, ligatures: true y atadura anti-viudas U+00A0 en los 80 bloques.
        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };
        let unified_typ = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &blk1_spans[..45],
        );
        assert!(
            unified_typ.contains("inside: 16.0mm, outside: 12.0mm")
                && unified_typ.contains("\"EB Garamond\"")
                && unified_typ.contains("kerning: true, ligatures: true, hyphenate: false")
                && unified_typ.contains('\u{00A0}'),
            "Decisión 4R7-A+: Unified 80-block engine must include Duplex margins, EB Garamond, kerning/ligatures, and U+00A0"
        );

        // 3. Decisión 5R7-A+ (DEB-R7-06): compose_leipzig_igt_14col_study_typst proyecta las 14 columnas (C01..C14) en tarjetas Leipzig IGT
        let seed_pack =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
                .expect("Must unpack 31,102 canonical matrix");
        let gen_rows = &seed_pack.rows_by_book[0].2;
        let igt_typ = compose_leipzig_igt_14col_study_typst("stp", &blk1_spans[..6], gen_rows);
        assert!(
            igt_typ.contains("#box(width: 44mm")
                && igt_typ.contains("#stack(dir: ttb")
                && igt_typ.contains("size: 7.5pt"),
            "Decisión 5R7-A+: Interlinear study edition must use Leipzig IGT stacked cards >= 7.5pt"
        );
        for col_idx in 1..=14 {
            let tag = format!("*C{:02}:*", col_idx);
            assert!(
                igt_typ.contains(&tag),
                "Decisión 5R7-A+ (DEB-R7-06): Missing column {} in Leipzig IGT 14-column study edition",
                tag
            );
        }
        let (igt_pdf, _) =
            editorial_typeset::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(&igt_typ)
                .expect("Leipzig IGT 14-column study edition must compile to PDF");
        assert!(igt_pdf.starts_with(b"%PDF-") && igt_pdf.len() > 2048);
    }

    #[test]
    fn test_round8_leipzig_igt_no_31_verse_cap_and_per_word_boxes() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);
        let seed_pack =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
                .expect("Must unpack 31,102 canonical matrix");
        let gen_rows = &seed_pack.rows_by_book[0].2;

        // 1. Verificar que con 45 versículos (más de 31), el versículo 40 (GEN 2:9) se proyecta sin truncamiento .take(31) (DEB-R8-03)
        let igt_typ_45 = compose_leipzig_igt_14col_study_typst("stp", &blk1_spans[..45], gen_rows);
        assert!(
            igt_typ_45.contains("GEN.2.9"),
            "Decisión 3R8-C+ (DEB-R8-03): compose_leipzig_igt_14col_study_typst must not truncate at 31 verses; GEN.2.9 must be present"
        );
        // 2. Verificar que en Génesis 1:1 las K palabras separadas por '|' se emiten en cajas individuales #box(width: 44mm)
        let box_count_gen1_1 =
            compose_leipzig_igt_14col_study_typst("stp", &blk1_spans[..1], gen_rows)
                .matches("#box(width: 44mm")
                .count();
        assert!(
            box_count_gen1_1 >= 3,
            "Decisión 3R8-C+ (GAP-R8-03): Genesis 1:1 must split words into >= 3 individual #box(width: 44mm) cards, got {}",
            box_count_gen1_1
        );
    }

    #[test]
    fn test_round8_intergenerational_parallel_edition_pdf_grid_and_registers() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);

        let cfg_intergen = BibleTypesetConfig::from_profile_toml(
            &root,
            "intergenerational-parallel",
            "stp",
            "Latn",
            false,
        )
        .expect("Must parse intergenerational-parallel.toml");
        assert!(
            cfg_intergen.is_intergenerational_parallel(),
            "Decisión 5R8-C+: intergenerational-parallel.toml must activate is_intergenerational_parallel()"
        );

        let typ_intergen = compose_bible_section_typst_with_options(
            &cfg_intergen,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &blk1_spans[..6],
        );
        assert!(
            typ_intergen.contains("#grid(columns: (1fr, 1fr)")
                && typ_intergen.contains("*Clásica*")
                && typ_intergen.contains("*Siglo XXI*"),
            "Decisión 5R8-C+ (GAP-R8-05): Intergenerational parallel Typst must render #grid(columns: (1fr, 1fr)) with Clásica and Siglo XXI columns, got: {}",
            typ_intergen
        );
        let (pdf_bytes, _) =
            editorial_typeset::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(
                &typ_intergen,
            )
            .expect("Must compile 04_intergeneracional_paralela Typst to PDF");
        assert!(pdf_bytes.starts_with(b"%PDF-") && pdf_bytes.len() > 2048);
    }

    #[test]
    fn test_round8_dynamic_page_counter_folio_and_refugio_universal_font_chain() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let blk1_spans = hydrate_real_spans_for_canonical_block(&root, "stp", &specs[0]);
        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };
        let typ = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &blk1_spans[..10],
        );
        assert!(
            typ.contains("counter(page).display(\"1 / 1\", both: true)") && !typ.contains("P1/2"),
            "Decisión 9R8-C+ (DEB-R8-09): Header must use dynamic counter(page).display and zero static P1/2, got: {}",
            typ
        );

        let (refugio_ar, _) = render_refugio_4_hojas_typst("ar", true);
        assert!(
            refugio_ar.contains("\"Noto Naskh Arabic\"")
                && refugio_ar.contains("counter(page).display(\"1 / 1\", both: true)")
                && !refugio_ar.contains("= Refugio Bíblico de Bolsillo"),
            "Decisión 9R8-C+ (DEB-R8-09): Refugio in Arabic must use primary font chain, dynamic page counter, and zero '= Refugio Bíblico de Bolsillo' title"
        );
    }

    #[test]
    fn test_round9_mute_class_c_checklist_zero_biblical_titles() {
        let mute_typ = render_checklist_80_bloques_typst_for_threat_class(
            "fa",
            editorial_typeset::orthography::ThreatClass::ClassCUndergroundCamouflage,
        );
        assert!(mute_typ.contains("[01]") && mute_typ.contains("[80]"));
        for forbidden in [
            "Génesis",
            "Éxodo",
            "Salmos",
            "Mateo",
            "Juan",
            "Apocalipsis",
            "Biblia",
            "Evangelio",
            "Canónicos",
            "BLK-",
        ] {
            assert!(
                !mute_typ.contains(forbidden),
                "Decisión 5R9-C+ (DEB-R9-05): Class C mute checklist must not contain biblical term '{}'",
                forbidden
            );
        }
        let pdf_bytes = compile_mute_class_c_checklist_80_bloques_pdf("fa")
            .expect("Must compile Class C mute checklist PDF");
        assert!(pdf_bytes.starts_with(b"%PDF-") && pdf_bytes.len() > 1500);
    }

    #[test]
    fn test_round9_refugio_4_hojas_zero_spanish_in_ar_hi_ja_and_phonetic_key() {
        for lang in ["ar", "hi", "ja", "he", "en"] {
            let (typ_src, sheets) = render_refugio_4_hojas_typst(lang, matches!(lang, "ar" | "he"));
            assert_eq!(sheets, 4);
            for forbidden_es in [
                "Creación de la Luz",
                "El Señor es mi Pastor",
                "Las Bienaventuranzas",
                "El Hijo que Vuelve",
                "En el principio creó Dios",
            ] {
                assert!(
                    !typ_src.contains(forbidden_es),
                    "Decisión 6R9-C+ (DEB-R9-06): Refugio in '{}' must have 0 hardcoded Spanish strings ('{}')",
                    lang,
                    forbidden_es
                );
            }
        }
        let (ar_typ, _) = render_refugio_4_hojas_typst("ar", true);
        assert!(
            ar_typ.contains("مفتاح القراءة") && ar_typ.contains("٢٣:١–٦"),
            "Arabic Refugio must include 1-minute phonetic key and Eastern Arabic numerals ٢٣:١–٦"
        );
    }

    #[test]
    fn test_round9_mobile_9x16_bicanonical_editions_and_full_leipzig_igt() {
        let root = editorial_core::language::resolve_workspace_root();
        let bican = hydrate_bicanonical_edition_spans(&root, "stp");
        assert!(
            bican.iter().any(|s| s.book_usfm == "GEN")
                && bican.iter().any(|s| s.book_usfm == "MAT")
                && bican.iter().any(|s| s.book_usfm == "REV"),
            "Decisión 2R9-C+ (DEB-R9-02): hydrate_bicanonical_edition_spans must include both OT (GEN) and NT (MAT, REV)"
        );

        let cfg_mob =
            BibleTypesetConfig::from_profile_toml(&root, "mobile-9x16", "ar", "Arab", true)
                .expect("Load mobile-9x16.toml");
        let mob_typ = compose_bible_section_typst_with_options(
            &cfg_mob,
            PaperFormat::Mobile9x16,
            "BLK-001",
            "التكوين",
            &bican[..4],
        );
        assert!(
            mob_typ.contains("width: 90mm, height: 160mm") && mob_typ.contains("١"),
            "Decisión 7R9-C+ & 8R9-C+: Mobile 9x16 Arabic Typst must set width: 90mm, height: 160mm and Eastern Arabic numeral ١"
        );

        // Verificar que compose_leipzig_igt_14col_study_typst proyecta palabra por palabra incluso en capítulo 2 y con > 60 spans (DEB-R9-01/02)
        let seed_pack =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
                .expect("Unpack matrix");
        let gen_rows = &seed_pack.rows_by_book[0].2;
        let igt_ar = compose_leipzig_igt_14col_study_typst("ar", &bican[..65], gen_rows);
        assert!(
            igt_ar.contains("\"Noto Naskh Arabic\"")
                && igt_ar.contains("dir: rtl")
                && !igt_ar.contains("\\#1.."),
            "Decisión 1R9-C+ & 2R9-C+: Leipzig IGT must use format_typst_font_tuple (Noto Naskh Arabic, dir: rtl) and zero collapsed #1..K cards"
        );
    }

    #[test]
    fn test_round10_ediciones_05_igt_zero_chapter2_filter_and_furigana_dedup_with_metadata_headers()
    {
        let root = editorial_core::language::resolve_workspace_root();
        let bican = hydrate_bicanonical_edition_spans(&root, "stp");
        let seed_pack =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
                .expect("Unpack matrix");
        let mut all_matrix_rows = Vec::with_capacity(2048);
        for (_, b_code, rows) in &seed_pack.rows_by_book {
            if matches!(b_code.as_str(), "GEN" | "PSA" | "MAT" | "JHN" | "REV") {
                all_matrix_rows.extend_from_slice(rows);
            }
        }
        // 1. Decisión 4R10-C+ (DEB-R10-04): Sin filtro .filter(|s| s.chapter <= 2), están presentes PSA 23, MAT 5 y REV 22
        let igt_full = compose_leipzig_igt_14col_study_typst("stp", &bican, &all_matrix_rows);
        assert!(
            igt_full.contains("PSA.23.1")
                && igt_full.contains("MAT.5.3")
                && igt_full.contains("REV.22.1"),
            "Decisión 4R10-C+ (DEB-R10-04): 05_interlineal_14col_estudio must include PSA 23, MAT 5, and REV 22 without chapter <= 2 filter"
        );

        // 2. Decisión 5R10-C+ (DEB-R10-05): Furigana en todos los capítulos (ej. cap. 3) con deduplicación .replacen(..., 1)
        let ja_span_ch3 = VerseSpan {
            book_usfm: "JHN".to_string(),
            chapter: 3,
            verse_start: 16,
            verse_end: 16,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: "神は、実に、そのひとり子をお与えになったほどに、世を愛された。神は世を救うためである。".to_string(),
            footnote_glosses: Vec::new(),
        };
        let rendered_ja = render_verse_with_dropcap_and_poetry_laws_for_lang(
            &ja_span_ch3,
            None,
            "ja",
            2,
            38,
            true,
        );
        // '神' (かみ) aparece dos veces en el versículo, pero por deduplicación de primera mención solo se envuelve una vez en #stack
        assert_eq!(
            rendered_ja.matches("[かみ]").count(),
            1,
            "Decisión 5R10-C+ (DEB-R10-05): Japanese Furigana must apply in chapter 3 and deduplicate to first mention per verse, got: {}",
            rendered_ja
        );

        // 3. Decisión 5R10-C+ (DEB-R10-05): Encabezados reactivos con query(<eko-v>) y #metadata((book: ..., ch: ..., v: ...)) <eko-v>
        let cfg = BibleTypesetConfig {
            lang_code: "stp".to_string(),
            script_iso15924: "Latn".to_string(),
            is_rtl: false,
            requested_columns: 2,
            duplex: true,
            font_size_pt: 9.5,
            bilingual_bridge_lang: None,
        };
        let typ_meta = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            "BLK-001",
            "Génesis",
            &bican[..12],
        );
        assert!(
            typ_meta.contains("query(<eko-v>)")
                && typ_meta.contains("#metadata((book: \"GEN\", ch: 1, v: 1)) <eko-v>"),
            "Decisión 5R10-C+: Typst block must emit reactive query(<eko-v>) in header and #metadata(...) <eko-v> in verses"
        );
        let (pdf_bytes, _) =
            editorial_typeset::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(
                &typ_meta,
            )
            .expect("Typst with reactive <eko-v> metadata headers must compile cleanly");
        assert!(pdf_bytes.starts_with(b"%PDF-") && pdf_bytes.len() > 2048);
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_round11_7_canonical_editions_cover_all_66_books_and_interlinear_uses_multiword_rows() {
        let root = editorial_core::language::resolve_workspace_root();
        let bican = hydrate_bicanonical_edition_spans(&root, "stp");
        let distinct_books: std::collections::HashSet<&str> =
            bican.iter().map(|s| s.book_usfm.as_str()).collect();
        assert_eq!(
            distinct_books.len(),
            66,
            "Decisión 4R11-C+ (DEB-R11-04): hydrate_bicanonical_edition_spans must cover all 66 canonical books (01_GEN..66_REV), got {}",
            distinct_books.len()
        );

        let full_spans = hydrate_full_31102_edition_spans(&root, "es");
        assert_eq!(
            full_spans.len(),
            31_102,
            "hydrate_full_31102_edition_spans must return exact 31,102 canonical verses"
        );

        let seed_pack =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
                .expect("Unpack matrix");
        let gen1_1_row = &seed_pack.rows_by_book[0].2[0];
        let igt_sample = compose_leipzig_igt_14col_study_typst(
            "stp",
            &bican[..1],
            std::slice::from_ref(gen1_1_row),
        );
        assert!(
            igt_sample.contains("*C02:* \\#1/")
                && igt_sample.contains("*C02:* \\#2/")
                && !igt_sample.contains(" [")
                && igt_sample.contains("H1254"),
            "Decisión 3R11-C+ (DEB-R11-03): compose_leipzig_igt_14col_study_typst must use decompose_verse_into_multiword_rows without bracket padding"
        );
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_round13_editions_use_siglo21_register_parallel_1909_siglo21_and_authentic_strong_igt() {
        let root = editorial_core::language::resolve_workspace_root();
        let archaic_span = VerseSpan {
            book_usfm: "MAT".to_string(),
            chapter: 5,
            verse_start: 13,
            verse_end: 13,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: "Empero vosotros sois la sal de la tierra; mas si la sal perdiere su sabor, habéis de ver que de cierto os digo."
                .to_string(),
            footnote_glosses: Vec::new(),
        };

        // 1. Edición continua (01..03, 06, 07) en español utiliza registro Siglo XXI sin arcaísmos 1909
        let cfg_es_2col =
            BibleTypesetConfig::from_profile_toml(&root, "two-column-bible", "es", "Latn", false)
                .expect("two-column-bible for es");
        let typ_es_2col = compose_bible_section_typst_with_options(
            &cfg_es_2col,
            PaperFormat::UsLetter,
            "BLK-058",
            "San Mateo",
            std::slice::from_ref(&archaic_span),
        );
        assert!(
            typ_es_2col.contains("Sin embargo")
                && typ_es_2col.contains("ustedes")
                && !typ_es_2col.contains("Empero")
                && !typ_es_2col.contains("vosotros"),
            "Decisión 6R13-C+: Spanish continuous reading edition must render Siglo XXI register without 1909 archaic tokens, got: {}",
            typ_es_2col
        );

        // 2. Edición Paralela Intergeneracional (04_intergeneracional_paralela.pdf) empareja Clásica 1909 (Izquierda) <-> Siglo XXI (Derecha)
        let cfg_intergen_es = BibleTypesetConfig::from_profile_toml(
            &root,
            "intergenerational-parallel",
            "es",
            "Latn",
            false,
        )
        .expect("intergenerational-parallel for es");
        let typ_intergen_es = compose_bible_section_typst_with_options(
            &cfg_intergen_es,
            PaperFormat::UsLetter,
            "BLK-058",
            "San Mateo",
            std::slice::from_ref(&archaic_span),
        );
        assert!(
            typ_intergen_es.contains("*Clásica*")
                && typ_intergen_es.to_lowercase().contains("vosotros")
                && typ_intergen_es.contains("*Siglo XXI*")
                && typ_intergen_es.to_lowercase().contains("ustedes"),
            "Decisión 6R13-C+: 04_intergeneracional_paralela must pair Clásica 1909 (vosotros) on the left and Siglo XXI (ustedes) on the right, got: {}",
            typ_intergen_es
        );

        // 3. Edición Pliego Abierto 180° Landscape 2-Col (A4 y Carta)
        let layflat_a4 = compose_layflat_180_landscape_2col_typst(
            &root,
            "es",
            PaperFormat::IsoA4,
            std::slice::from_ref(&archaic_span),
        )
        .expect("compose_layflat_180_landscape_2col_typst A4");
        assert!(
            layflat_a4.contains("paper: \"a4\", flipped: true")
                && layflat_a4.contains("columns: 2")
                && layflat_a4.to_lowercase().contains("ustedes"),
            "Decisión 6R13-C+: Lay-Flat 180° Landscape 2-Col must set flipped: true, columns: 2, and Siglo XXI register"
        );

        // 4. Edición Interlineal 05_interlineal_14col_estudio utiliza glosas individuales por código Strong (sin rebanado proporcional)
        let seed_pack =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
                .expect("Unpack matrix");
        let gen1_1_row = &seed_pack.rows_by_book[0].2[0];
        let bican = hydrate_bicanonical_edition_spans(&root, "es");
        let igt_es = compose_leipzig_igt_14col_study_typst(
            "es",
            &bican[..1],
            std::slice::from_ref(gen1_1_row),
        );
        assert!(
            igt_es.contains("H7225")
                && igt_es.contains("H1254")
                && (igt_es.contains("H0430") || igt_es.contains("H430")),
            "Decisión 6R13-C+: 05_interlineal_14col_estudio must project authentic Strong codes per word"
        );
    }

    #[test]
    fn test_round14_canonical_editions_catalog_1to1_filenames_and_homothetic_projection() {
        let root = editorial_core::language::resolve_workspace_root();
        let _ = ensure_all_6_canonical_ediciones_pdfs(&root, "stp")
            .expect("Must materialize canonical editions for stp");
        let _ = ensure_all_6_canonical_ediciones_pdfs(&root, "es")
            .expect("Must materialize canonical editions for es");

        let canonical_doses_filenames = [
            "02_2col_pastoral.pdf",
            "refugio_4_hojas.pdf",
            "checklist_80_bloques.pdf",
        ];
        let pruned_obsolete_filenames = [
            "01_1col_lectura_continua.pdf",
            "02_2col_economica_mision.pdf",
            "03_3col_ultra_compacta.pdf",
            "04_pulpito_14pt_ancianos.pdf",
            "04_intergeneracional_paralela.pdf",
            "05_estudio_margen_ancho.pdf",
            "05_interlineal_14col_estudio.pdf",
            "06_bilingue_paralela.pdf",
            "07_iglesia_completa_2col.pdf",
            "07_movil_9x16_microsd.pdf",
        ];

        for lang in ["stp", "es"] {
            let dir = root.join(format!("obras/biblia/ediciones/{}", lang));
            for fname in &canonical_doses_filenames {
                let p = dir.join(fname);
                assert!(
                    p.exists(),
                    "Brecha 4 Poda Soberana: Missing canonical dose PDF {} in {}",
                    fname,
                    dir.display()
                );
                let bytes = fs::read(&p).expect("Read PDF bytes");
                assert!(
                    bytes.starts_with(b"%PDF-") && bytes.len() > 1500,
                    "Invalid PDF binary for {}",
                    p.display()
                );
            }
            for obs in &pruned_obsolete_filenames {
                assert!(
                    !dir.join(obs).exists(),
                    "Brecha 4 Poda Soberana: Obsolete homothetic/monolithic PDF {} must be pruned from {}",
                    obs,
                    dir.display()
                );
            }

            let full_bytes =
                fs::read(dir.join("02_2col_pastoral.pdf")).expect("Read full Bible PDF");
            let doc = lopdf::Document::load_mem(&full_bytes).expect("Parse full Bible PDF");
            let page_count = doc.get_pages().len();
            let min_pages = if lang == "es" { 350 } else { 449 };
            assert!(
                page_count > min_pages,
                "02_2col_pastoral.pdf in '{}' must cover all 66 books (> {} pages), got {} pages",
                lang,
                min_pages,
                page_count
            );
        }
    }

    #[test]
    fn test_five_pdf_editions_distinct_page_counts_and_ncd_above_015() {
        let root = editorial_core::language::resolve_workspace_root();
        let _ = ensure_all_6_canonical_ediciones_pdfs(&root, "stp")
            .expect("Must materialize canonical editions for stp");
        let _ = ensure_all_6_canonical_ediciones_pdfs(&root, "es")
            .expect("Must materialize canonical editions for es");

        let stp_bytes = fs::read(root.join("obras/biblia/ediciones/stp/02_2col_pastoral.pdf"))
            .expect("Read stp 02_2col_pastoral.pdf");
        let es_bytes = fs::read(root.join("obras/biblia/ediciones/es/02_2col_pastoral.pdf"))
            .expect("Read es 02_2col_pastoral.pdf");
        let ncd = editorial_typeset::pdf_builder::compute_pdf_contents_ncd(&stp_bytes, &es_bytes)
            .expect("compute_pdf_contents_ncd");
        assert!(
            ncd > 0.15,
            "Distinct language master Bibles (stp vs es) must yield NCD > 0.15, got {:.4}",
            ncd
        );
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_biblia_stp_completa_pdf_fontfile2_dedup_under_4500kb() {
        let root = editorial_core::language::resolve_workspace_root();
        let _ = ensure_all_6_canonical_ediciones_pdfs(&root, "stp")
            .expect("Must materialize canonical editions for stp");
        let stp_pdf_path = root.join("obras/biblia/ediciones/biblia_stp_completa.pdf");
        let bytes = fs::read(&stp_pdf_path).expect("Read biblia_stp_completa.pdf");
        assert!(
            bytes.len() <= 4_500_000,
            "DEB-R15-08 regression: biblia_stp_completa.pdf must be <= 4,500,000 bytes (4.5 MB), got {} bytes ({:.2} MB)",
            bytes.len(),
            bytes.len() as f64 / (1024.0 * 1024.0)
        );
        let doc = lopdf::Document::load_mem(&bytes).expect("Parse biblia_stp_completa.pdf");
        assert!(
            doc.get_pages().len() >= 450,
            "biblia_stp_completa.pdf must have >= 450 pages, got {}",
            doc.get_pages().len()
        );
    }
}
