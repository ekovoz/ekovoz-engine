//! @req[BIB-V2-16] @req[BIB-V2-17] @req[BIB-V2-18] Prueba exhaustiva `31/31` escrituras `ISO 15924`
//! (`<= 14 MB` RAM pico, incluyendo `Hans`, `Hant`, `Jpan`, `Kore`, `Tfng`, `Geor`, `Armn`) + Oráculo Visual `300 DPI`.

use editorial_core::usfm::{UsfmParagraphStyle, VerseSpan};
use editorial_typeset::bible_typeset::{
    MAX_PAGES_PER_TANDA, MAX_TANDA_ARENA_RAM_BYTES, PaperFormat, StreamingTandaRequest,
    TandaGeometryProfile, compose_streaming_tanda_pdf,
};
use editorial_typeset::orthography::run_31_canonical_scripts_verification;
use editorial_typeset::pdf_visual_oracle::{
    audit_31_quotient_classes_kanungo_sauvola, audit_pdf_visual_oracle,
};

fn build_script_chapter_spans(book: &str, text: &str, count: usize) -> Vec<VerseSpan> {
    (1..=count)
        .map(|i| VerseSpan {
            book_usfm: book.to_string(),
            chapter: ((i - 1) / 31 + 1) as u16,
            verse_start: ((i - 1) % 31 + 1) as u16,
            verse_end: ((i - 1) % 31 + 1) as u16,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: format!("{} {}", text, text),
            footnote_glosses: Vec::new(),
        })
        .collect()
}

fn is_rtl_script(script_iso15924: &str) -> bool {
    matches!(script_iso15924, "Arab" | "Aran" | "Syrc" | "Hebr" | "Thaa")
}

#[test]
#[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
fn test_all_31_iso15924_scripts_respect_14mb_ram_ceiling_and_pass_300dpi_visual_oracle() {
    let vectors = run_31_canonical_scripts_verification()
        .expect("31 ISO 15924 script vectors must shape cleanly");
    assert_eq!(vectors.len(), 31, "Must cover all 31/31 ISO 15924 scripts");

    let mut cjk_verified = 0usize;
    for vec_entry in &vectors {
        let script = vec_entry.script_iso15924.as_str();
        if matches!(script, "Hans" | "Hant" | "Jpan" | "Kore") {
            cjk_verified += 1;
        }
        let is_rtl = is_rtl_script(script);
        let geom = match script {
            "Hebr" => TandaGeometryProfile::OneColReading,
            "Latn" | "Grek" | "Cyrl" => TandaGeometryProfile::ThreeColCompact,
            _ => TandaGeometryProfile::TwoColStandard,
        };
        let span_count = if matches!(script, "Latn" | "Hebr" | "Hans") {
            900
        } else {
            90
        };
        let spans = build_script_chapter_spans("GEN", &vec_entry.torture_ligature_sample, span_count);
        let req = StreamingTandaRequest {
            tanda_id: "TANDA-28",
            lang_code: script,
            script_iso15924: script,
            is_rtl,
            paper: PaperFormat::IsoA4,
            geometry: geom,
            verses: &spans,
            bridge_verses: None,
            max_pages: MAX_PAGES_PER_TANDA,
        };
        let receipt = compose_streaming_tanda_pdf(&req)
            .unwrap_or_else(|e| panic!("Streaming Tanda PDF failed for {}: {}", script, e));

        assert!(
            receipt.page_count >= 1 && receipt.page_count <= MAX_PAGES_PER_TANDA,
            "Invalid page count {} for {}",
            receipt.page_count,
            script
        );
        assert!(
            receipt.peak_arena_ram_bytes <= MAX_TANDA_ARENA_RAM_BYTES,
            "Peak arena RAM for {} exceeded 14 MiB ceiling: {} > {}",
            script,
            receipt.peak_arena_ram_bytes,
            MAX_TANDA_ARENA_RAM_BYTES
        );
        if matches!(script, "Hans" | "Hant" | "Jpan" | "Kore") {
            assert!(
                receipt.peak_arena_ram_bytes < 4 * 1024 * 1024,
                "CJK subsetted arena RAM for {} must stay < 4 MiB, got {} B",
                script,
                receipt.peak_arena_ram_bytes
            );
        }

        let oracle = audit_pdf_visual_oracle(&receipt.pdf_bytes, script)
            .unwrap_or_else(|e| panic!("300 DPI visual oracle failed on {}: {}", script, e));
        assert!(
            oracle.ink_pixels_300dpi > 0 && oracle.complex_shaping_verified,
            "Expected non-zero 300 DPI ink and verified shaping for {}",
            script
        );
        assert!(oracle.fonts_with_rendered_ink.contains("F1"));
    }
    assert_eq!(cjk_verified, 4, "Must test Hans, Hant, Jpan and Kore explicitly");

    let classes = audit_31_quotient_classes_kanungo_sauvola()
        .expect("Kanungo + Sauvola 31 quotient classes must preserve Euler topology");
    assert_eq!(classes, 31);
}

#[test]
fn test_bilingual_f1_f2_and_booklet_4n_2up_creep_and_inglis_visual_oracle() {
    // 1. Bilingüe paralelo real (/F1 Hebreo RTL + /F2 CharisSIL Español puente)
    let maternal_he = build_script_chapter_spans(
        "GEN",
        "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ",
        30,
    );
    let bridge_es = build_script_chapter_spans(
        "GEN",
        "En el principio creó Dios los cielos y la tierra.",
        30,
    );
    let biling_receipt = compose_streaming_tanda_pdf(&StreamingTandaRequest {
        tanda_id: "TANDA-BIL-HE-ES",
        lang_code: "he",
        script_iso15924: "Hebr",
        is_rtl: true,
        paper: PaperFormat::UsLetter,
        geometry: TandaGeometryProfile::BilingualParallel,
        verses: &maternal_he,
        bridge_verses: Some(&bridge_es),
        max_pages: 10,
    })
    .expect("Bilingual Hebr+Latn tanda");
    let biling_oracle = audit_pdf_visual_oracle(&biling_receipt.pdf_bytes, "Hebr")
        .expect("Bilingual visual oracle must pass");
    assert!(
        biling_oracle.embedded_font_tags.contains("F1")
            && biling_oracle.embedded_font_tags.contains("F2"),
        "Bilingual PDF must embed both /F1 and /F2"
    );
    assert!(
        biling_oracle.fonts_with_rendered_ink.contains("F1")
            && biling_oracle.fonts_with_rendered_ink.contains("F2"),
        "Both /F1 and /F2 must render visible ink on Page 1"
    );

    // 2. Booklet 4N 2-up con matriz `1 0 0 1 dx 0 cm`, polaridad RTL y 4 trazos vectoriales Inglis (0 `/CreepPt`)
    let booklet_spans = build_script_chapter_spans(
        "GEN",
        "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ וְהָאָרֶץ הָיְתָה תֹהוּ וָבֹהוּ",
        800,
    );
    let booklet_receipt = compose_streaming_tanda_pdf(&StreamingTandaRequest {
        tanda_id: "TANDA-4N-RTL",
        lang_code: "he",
        script_iso15924: "Hebr",
        is_rtl: true,
        paper: PaperFormat::UsLetter,
        geometry: TandaGeometryProfile::Booklet4nCreep,
        verses: &booklet_spans,
        bridge_verses: None,
        max_pages: 16,
    })
    .expect("Booklet 4N 2-up tanda");
    assert!(booklet_receipt.imposition_creep_max_mm > 0.0);
    let booklet_oracle = audit_pdf_visual_oracle(&booklet_receipt.pdf_bytes, "Hebr")
        .expect("Booklet 4N visual oracle must pass");
    // Apaisado 2-up US Letter: 792 x 612 pt
    assert_eq!(booklet_oracle.media_box_pt, (792.0, 612.0));
    assert!(
        booklet_oracle.cm_tx_values_page1.len() >= 2,
        "2-up spread must emit >= 2 `1 0 0 1 dx 0 cm` creep translation matrices"
    );
    assert!(
        booklet_oracle.cm_tx_values_page1[0] > 0.0,
        "Outer sheet must have positive creep offset dx > 0"
    );
    assert!(
        booklet_oracle.vector_strokes_page1.len() >= 5,
        "Booklet spread must contain spine fold + 4 Inglis sewing strokes (got {})",
        booklet_oracle.vector_strokes_page1.len()
    );
    let booklet_ascii = String::from_utf8_lossy(&booklet_receipt.pdf_bytes);
    assert!(
        booklet_ascii.contains("/Subtype /Form") && booklet_ascii.contains("/XObject"),
        "SLICE-V2C-11/12: Booklet 4N must emit O(1) /Type /XObject /Subtype /Form logical page objects"
    );

    // 3. Paridad del núcleo compartido en memoria pura `compose_in_memory_tanda_pdf_dual_font_4n` (/F1 + /F2 + 4N)
    let pool = editorial_typeset::pdf_builder::SharedFontPool::global();
    let (_, cardo, _) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "Cardo-Regular.ttf")
        .expect("Cardo-Regular.ttf");
    let (_, charis, _) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "CharisSIL-Regular.ttf")
        .expect("CharisSIL-Regular.ttf");
    let wasm_kernel_pdf = editorial_typeset::bible_typeset::compose_in_memory_tanda_pdf_dual_font_4n(
        cardo,
        Some(charis),
        "GEN 1:1 בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים\nGEN 1:2 וְהָאָרֶץ הָיְתָה תֹהוּ וָבֹהוּ",
        Some("GEN 1:1 En el principio creó Dios.\nGEN 1:2 Y la tierra estaba sin orden."),
        2,
        true,
        true,
        true,
        95,
        8,
    )
    .expect("Shared in-memory dual-font 4N kernel must succeed");
    let wk_oracle = audit_pdf_visual_oracle(&wasm_kernel_pdf, "Hebr")
        .expect("Shared WASM kernel PDF must pass 300 DPI visual oracle");
    assert!(
        wk_oracle.embedded_font_tags.contains("F1")
            && wk_oracle.embedded_font_tags.contains("F2")
            && wk_oracle.cm_tx_values_page1.len() >= 2
    );

    // 4. D1-V2I + D2-V2I: Drenaje incremental 1-pasada BlobParts[] + /F3 Bold + A3 Landscape + Contornos compuestos
    let (_, charis_bold, _) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "CharisSIL-Bold.ttf" || n == "CharisSIL-Bold-Subset.ttf")
        .unwrap_or_else(|| {
            pool.font_files
                .iter()
                .find(|(n, _, _)| n == "CharisSIL-Regular.ttf")
                .expect("CharisSIL")
        });
    let mut streamed_sess = editorial_typeset::streaming_pdf_kernel::StreamingPdfSession::begin_with_paper_code(
        charis,
        Some(charis),
        Some(charis_bold),
        2,
        2 | 0x80, // A3 Landscape
        false,
        false,
        95,
        editorial_typeset::streaming_pdf_kernel::EditionLayoutMode::Standard,
    )
    .expect("A3 Landscape streamed session");

    let mut chunks = Vec::new();
    for t_idx in 1..=4 {
        let block = format!(
            "=== GENESIS {} ===\nGEN {}:1 In the final glorious office of creation.\n  GEN {}:2 Poetic indented line of wisdom and light.",
            t_idx, t_idx, t_idx
        );
        streamed_sess.push_tanda(&block, None, 0).expect("push");
        chunks.push(streamed_sess.drain_tanda_pdf_chunk().expect("drain"));
        assert!(streamed_sess.peak_working_bytes() <= 6 * 1024 * 1024);
    }
    let (tail, pages) = streamed_sess.finish_streamed_tail().expect("finish tail");
    assert!(pages >= 4);
    chunks.push(tail);
    let concat_pdf: Vec<u8> = chunks.into_iter().flatten().collect();
    let sx_ascii = String::from_utf8_lossy(&concat_pdf);
    let sx_pos = sx_ascii.rfind("startxref\n").expect("startxref");
    let sx_off: usize = sx_ascii[sx_pos + "startxref\n".len()..]
        .lines()
        .next()
        .unwrap()
        .trim()
        .parse()
        .expect("numeric startxref");
    assert_eq!(
        &concat_pdf[sx_off..sx_off + 4],
        b"xref",
        "Streamed BlobParts[] PDF must have 0-byte xref drift (no +15 B header double count)"
    );
    let streamed_oracle = audit_pdf_visual_oracle(&concat_pdf, "Latn")
        .expect("Streamed BlobParts[] PDF must be 100% valid lopdf + 300 DPI visual oracle");
    assert!(
        (streamed_oracle.media_box_pt.0 - 1190.55).abs() < 0.01
            && (streamed_oracle.media_box_pt.1 - 841.89).abs() < 0.01,
        "A3 Landscape MediaBox must match (1190.55, 841.89) pt within 0.01 pt, got {:?}",
        streamed_oracle.media_box_pt
    );
    assert!(streamed_oracle.embedded_font_tags.contains("F3"));

    // 4b. D1-V2J: Sesión streamed booklet_4n = true con <32 págs por tanda (cero 0-B chunk y startxref exacto)
    let mut b4n_sess =
        editorial_typeset::streaming_pdf_kernel::StreamingPdfSession::begin_with_paper_code(
            charis,
            None,
            None,
            2,
            0, // A4
            false,
            true, // booklet_4n
            95,
            editorial_typeset::streaming_pdf_kernel::EditionLayoutMode::Standard,
        )
        .expect("booklet4n streamed session");
    let mut b4n_chunks: Vec<Vec<u8>> = Vec::new();
    for t_idx in 1..=4 {
        let block = format!(
            "=== GENESIS {} ===\nGEN {}:1 En el principio creó Dios los cielos y la tierra.",
            t_idx, t_idx
        );
        b4n_sess.push_tanda(&block, None, 0).expect("push 4n");
        let ch = b4n_sess.drain_tanda_pdf_chunk().expect("drain 4n");
        assert!(!ch.is_empty(), "booklet4n chunk must emit valid PDF bytes or %4N comment");
        b4n_chunks.push(ch);
    }
    let (b4n_tail, b4n_pages) = b4n_sess.finish_streamed_tail().expect("finish 4n tail");
    assert!(b4n_pages >= 2);
    b4n_chunks.push(b4n_tail);
    let b4n_pdf: Vec<u8> = b4n_chunks.into_iter().flatten().collect();
    let b4n_ascii = String::from_utf8_lossy(&b4n_pdf);
    let b4n_sx_pos = b4n_ascii.rfind("startxref\n").expect("b4n startxref");
    let b4n_sx_off: usize = b4n_ascii[b4n_sx_pos + "startxref\n".len()..]
        .lines()
        .next()
        .unwrap()
        .trim()
        .parse()
        .expect("b4n numeric startxref");
    assert_eq!(&b4n_pdf[b4n_sx_off..b4n_sx_off + 4], b"xref");
    let b4n_oracle = audit_pdf_visual_oracle(&b4n_pdf, "Latn")
        .expect("Streamed booklet_4n <32p PDF must parse cleanly in lopdf + 300 DPI");
    assert!(b4n_oracle.vector_strokes_page1.len() >= 5);

    // 5. D2-V2I: Contornos compuestos (á, ñ) en font_outline_extractor
    let ac_outline =
        editorial_typeset::font_outline_extractor::extract_unicode_char_flat_outline(charis, 'á')
            .expect("Composite 'á' outline must resolve");
    assert!(ac_outline.contour_count >= 2);
}

#[test]
fn test_slice_eko_v2k_20_b70_f3_unicode_headers_dynamic_chapters_drop_caps_and_uncapped_pages() {
    let pool = editorial_typeset::pdf_builder::SharedFontPool::global();
    let (_, charis, _) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "CharisSIL-Regular.ttf")
        .expect("CharisSIL-Regular.ttf");
    let (_, charis_bold, _) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "CharisSIL-Bold.ttf" || n == "CharisSIL-Bold-Subset.ttf")
        .unwrap_or_else(|| {
            pool.font_files
                .iter()
                .find(|(n, _, _)| n == "CharisSIL-Regular.ttf")
                .expect("CharisSIL fallback")
        });

    let mut text = String::from("=== GÉNESIS 1 ===\n");
    for v in 1..=70 {
        text.push_str(&format!(
            "GEN 1:{v} En el principio creó Dios los cielos y la tierra con sabiduría infinita y luz eterna para todas las generaciones.\n"
        ));
    }
    text.push_str("=== GÉNESIS 2 ===\n");
    for v in 1..=70 {
        text.push_str(&format!(
            "GEN 2:{v} Así fueron acabados los cielos y la tierra y todo el ejército de ellos en el séptimo día de reposo.\n"
        ));
    }

    let b70_pdf = editorial_typeset::streaming_pdf_kernel::compose_in_memory_tanda_pdf_with_paper_code(
        charis,
        None,
        Some(charis_bold),
        &text,
        None,
        2,
        4, // paper_code = 4 (Braille B70 794 x 828 pt)
        false,
        false,
        95,
        0, // max_pages = 0 -> unbounded multi-page
        editorial_typeset::streaming_pdf_kernel::EditionLayoutMode::Standard,
    )
    .expect("B70 Unicode /F3 PDF generation must succeed");

    let doc = lopdf::Document::load_mem(&b70_pdf).expect("valid B70 PDF");
    let pages = doc.get_pages();
    assert!(pages.len() >= 2, "expected multiple B70 pages, got {}", pages.len());
    let p1_id = *pages.get(&1).expect("page 1");
    let p1_dict = doc.get_object(p1_id).unwrap().as_dict().unwrap();
    let media_box = p1_dict.get(b"MediaBox").unwrap().as_array().unwrap();
    let w = media_box[2].as_float().unwrap_or_else(|_| media_box[2].as_i64().unwrap() as f32);
    let h = media_box[3].as_float().unwrap_or_else(|_| media_box[3].as_i64().unwrap() as f32);
    assert!((w - 794.0).abs() < 0.1 && (h - 828.0).abs() < 0.1, "expected B70 MediaBox (794, 828), got ({w}, {h})");

    let mut page_streams = Vec::new();
    for &p_num in pages.keys() {
        let content_bytes = doc.get_page_content(*pages.get(&p_num).unwrap()).expect("page content");
        page_streams.push(String::from_utf8_lossy(&content_bytes).into_owned());
    }
    assert!(
        page_streams[0].contains("/F3 ") && page_streams[0].contains(" Tf"),
        "running header with U+00B7 middle dot and/or heading/drop cap must emit /F3 Bold"
    );
    assert!(
        page_streams[0].contains("19.48 Tf") || page_streams[0].contains("19.5 Tf") || page_streams[0].contains("19."),
        "chapter opening paragraph must emit enlarged ~2-line drop cap font size (~19.5 pt)"
    );

    // Verificar max_pages = 56 > 50 ya no trunca en MAX_PAGES_PER_TANDA = 50
    let mut long_text = String::from("=== SALMOS 119 ===\n");
    for idx in 1..=2600 {
        long_text.push_str(&format!(
            "PSA 119:{idx} Bienaventurados los perfectos de camino los que andan en la ley de Jehová nuestro Dios para siempre jamás amén.\n"
        ));
    }
    let pdf_over_50 = editorial_typeset::streaming_pdf_kernel::compose_in_memory_tanda_pdf_with_paper_code(
        charis,
        None,
        None,
        &long_text,
        None,
        1,
        0,
        false,
        false,
        140,
        56,
        editorial_typeset::streaming_pdf_kernel::EditionLayoutMode::Standard,
    )
    .expect("56-page PDF generation must not be clamped to 50");
    let doc56 = lopdf::Document::load_mem(&pdf_over_50).expect("valid >50 page PDF");
    assert_eq!(doc56.get_pages().len(), 56, "max_pages=56 must emit 56 pages, not clamp at 50");
}
