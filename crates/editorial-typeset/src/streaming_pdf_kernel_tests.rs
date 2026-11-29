use super::*;

#[test]
fn test_uax29_akshara_atomicity_and_kinsoku_zero_spurious_cjk_spaces() {
    let cjk = "起初，神创造「天地」。地是空虚混沌，渊面黑暗。";
    let units = tokenize_uax29_akshara_and_kinsoku(cjk);
    assert!(units.iter().all(|(_, sp)| !*sp));
    let lines = compute_knuth_plass_line_breaks_typed(&units, 14);
    for ln in &lines {
        assert!(!ln.contains(' '), "CJK line must not inject spaces: {ln}");
        let first = ln.chars().next().unwrap_or(' ');
        assert!(
            !is_kinsoku_no_start_line(first),
            "Kinsoku closing punctuation started line: {ln}"
        );
    }

    let khmer = "ព្រះជាម្ចាស់";
    let kh_units = tokenize_uax29_akshara_and_kinsoku(khmer);
    assert!(kh_units[0].0.starts_with("ព្រះ"));

    let thai = "เมื่อแรกเริ่ม";
    let th_units = tokenize_uax29_akshara_and_kinsoku(thai);
    assert!(th_units[0].0.starts_with("เมื่"));

    let myanmar = "ဘုရားသခင်";
    let my_units = tokenize_uax29_akshara_and_kinsoku(myanmar);
    assert!(
        my_units
            .iter()
            .all(|(s, _)| !s.starts_with('\u{103A}') && !s.starts_with('\u{1039}'))
    );
}

#[test]
fn test_streaming_pdf_session_single_fontfile2_and_chunk_drained_blobparts_parity() {
    let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/assets/fonts/CharisSIL-Bold-Subset.ttf");
    let font_bytes = std::fs::read(&font_path).expect("bundled CharisSIL font");

    let mut session = StreamingPdfSession::begin_with_paper_code(
        &font_bytes,
        Some(&font_bytes),
        Some(&font_bytes),
        2,
        0,
        false,
        false,
        95,
        EditionLayoutMode::Standard,
    )
    .expect("begin streamed session");

    let sample_tanda: String = std::iter::once("=== GENESIS 1 ===".to_string())
        .chain((1..=110).map(|i| {
            format!(
                "GEN 1:{} In principio creavit Deus caelum et terram magnificam.",
                i
            )
        }))
        .collect::<Vec<_>>()
        .join("\n");

    let mut blob_parts: Vec<Vec<u8>> = Vec::new();
    for _ in 0..6 {
        session
            .push_tanda(&sample_tanda, None, 0)
            .expect("push tanda");
        let chunk = session.drain_tanda_pdf_chunk().expect("drain chunk");
        assert!(!chunk.is_empty());
        blob_parts.push(chunk);
        assert!(
            session.peak_working_bytes() <= 6 * 1024 * 1024,
            "Drained WASM session RAM must stay <= 6 MiB, got {}",
            session.peak_working_bytes()
        );
    }
    let (tail, total_pages) = session
        .finish_streamed_tail()
        .expect("finish streamed tail");
    assert!(total_pages >= 6);
    blob_parts.push(tail);

    let full_pdf: Vec<u8> = blob_parts.into_iter().flatten().collect();
    assert_eq!(&full_pdf[..8], b"%PDF-1.7");
    let pdf_ascii = String::from_utf8_lossy(&full_pdf);
    // F1 + F3 bold usados -> exactamente 2 /FontFile2 para toda la obra (0 duplicación por tanda)
    assert_eq!(pdf_ascii.matches("/FontFile2").count(), 2);
    assert_eq!(pdf_ascii.matches("\nxref\n").count(), 1);
    assert!(!pdf_ascii.contains("70 60 360 560 re S"));
}

#[test]
fn test_v2h_edition_mode_codes_and_indic_akshara_matras_0a01_0df3() {
    assert_eq!(
        EditionLayoutMode::from_code(15),
        EditionLayoutMode::Edition15Bilingual62_38
    );
    assert_eq!(
        EditionLayoutMode::from_code(16),
        EditionLayoutMode::Edition16FieldNotebook45mm
    );
    let tamil = tokenize_uax29_akshara_and_kinsoku("ஆதியிலே வார்த்தை");
    assert!(
        tamil
            .iter()
            .all(|(tok, _)| !tok.starts_with('\u{0BBE}') && !tok.starts_with('\u{0BCD}'))
    );
}

#[test]
fn test_v2lb_09_landscape_booklet_4n_preserves_landscape_mediabox() {
    let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/assets/fonts/CharisSIL-Bold-Subset.ttf");
    let font_bytes = std::fs::read(&font_path).expect("bundled CharisSIL font");

    let sample = "=== GEN 1 ===\nGEN 1:1 En el principio creó Dios los cielos y la tierra.";
    let mut session = StreamingPdfSession::begin_with_paper_code(
        &font_bytes,
        None,
        None,
        2,
        0x80, // A4 Landscape + booklet 4N
        false,
        true,
        95,
        EditionLayoutMode::Standard,
    )
    .expect("begin 4n landscape");
    session.push_tanda(sample, None, 0).expect("push tanda");
    let chunk = session.drain_tanda_pdf_chunk().expect("drain chunk");
    let (tail, _) = session
        .finish_streamed_tail()
        .expect("finish streamed tail");
    let streamed_pdf: Vec<u8> = [chunk, tail].concat();
    let streamed_str = String::from_utf8_lossy(&streamed_pdf);
    assert!(
        streamed_str.contains("/MediaBox [0 0 841.89 595.28]"),
        "Streamed 4N Landscape A4 must emit /MediaBox [0 0 841.89 595.28], got:\n{}",
        &streamed_str[..streamed_str.len().min(600)]
    );

    let mut finish_session = StreamingPdfSession::begin_with_paper_code(
        &font_bytes,
        None,
        None,
        2,
        0x80,
        false,
        true,
        95,
        EditionLayoutMode::Standard,
    )
    .expect("begin finish 4n landscape");
    finish_session
        .push_tanda(sample, None, 0)
        .expect("push finish");
    let finished_pdf = finish_session.finish().expect("finish");
    let finished_str = String::from_utf8_lossy(&finished_pdf);
    assert!(
        finished_str.contains("/MediaBox [0 0 841.89 595.28]"),
        "Non-streamed finish() 4N Landscape A4 must preserve /MediaBox [0 0 841.89 595.28]"
    );
}

fn extract_all_pdf_streams_for_test(pdf_bytes: &[u8]) -> String {
    use std::io::Read;
    assert!(pdf_bytes.starts_with(b"%PDF-"), "valid PDF header");
    let mut out = String::new();
    let needle_start = b"stream\n";
    let needle_end = b"\nendstream";
    let mut cursor = 0usize;
    while let Some(rel_s) = pdf_bytes[cursor..]
        .windows(needle_start.len())
        .position(|w| w == needle_start)
    {
        let body_start = cursor + rel_s + needle_start.len();
        let Some(rel_e) = pdf_bytes[body_start..]
            .windows(needle_end.len())
            .position(|w| w == needle_end)
        else {
            break;
        };
        let raw = &pdf_bytes[body_start..body_start + rel_e];
        let mut decoded = Vec::new();
        let mut zr = flate2::read::ZlibDecoder::new(raw);
        let stream_text = if zr.read_to_end(&mut decoded).is_ok() && !decoded.is_empty() {
            String::from_utf8_lossy(&decoded).into_owned()
        } else {
            String::from_utf8_lossy(raw).into_owned()
        };
        if !stream_text.contains("begincodespacerange")
            && (stream_text.contains("BT\n")
                || stream_text.contains(" c h ")
                || stream_text.contains("q 2 Tr"))
        {
            out.push_str(&stream_text);
            out.push('\n');
        }
        cursor = body_start + rel_e + needle_end.len();
    }
    assert!(!out.is_empty(), "must extract >= 1 PDF page content stream");
    out
}

#[test]
fn test_v2lb_10_braille_b70_marburg_vector_circles_zero_tofu() {
    let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/assets/fonts/CharisSIL-Regular.ttf");
    let font_bytes = if font_path.is_file() {
        std::fs::read(&font_path).expect("CharisSIL-Regular")
    } else {
        let sub_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/assets/fonts/CharisSIL-Bold-Subset.ttf");
        std::fs::read(&sub_path).expect("CharisSIL-Bold-Subset")
    };

    let mut session = StreamingPdfSession::begin_with_paper_code(
        &font_bytes,
        None,
        None,
        1,
        4, // B70 Braille 500x707 mm
        false,
        false,
        160,
        EditionLayoutMode::Standard,
    )
    .expect("begin B70 Braille");
    session
        .push_tanda(
            "=== BRAILLE B70 ===\nGEN 1:1 ⠠⠑⠝⠀⠑⠇⠀⠏⠗⠊⠝⠉⠊⠏⠊⠕ — En el principio [BRF: ,EN EL PRINCIPIO]",
            None,
            0,
        )
        .expect("push braille");
    let pdf_bytes = session.finish().expect("finish braille pdf");
    let all_streams = extract_all_pdf_streams_for_test(&pdf_bytes);
    assert!(
        all_streams.contains(" c h f\n") && all_streams.contains(" c h S\n"),
        "B70 Braille must emit Marburg vector Bezier circles (filled dots + subtle guide dots)"
    );
    assert!(
        !all_streams.contains("<0000>"),
        "B70 Braille must strip U+2800..U+28FF before shaping so 0 GID-0 tofu occurs"
    );
}

#[test]
fn test_v2lb_11_non_latin_heading_and_header_emit_stroke_emphasis_2tr() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let hebr_font =
        std::fs::read(manifest_dir.join("../../web/assets/fonts/Cardo-Hebrew-Biblical.ttf"))
            .expect("Cardo-Hebrew-Biblical.ttf in web/assets/fonts");
    let latin_bold =
        std::fs::read(manifest_dir.join("../../web/assets/fonts/CharisSIL-Bold-Subset.ttf"))
            .expect("CharisSIL-Bold-Subset.ttf");

    let mut session = StreamingPdfSession::begin_with_paper_code(
        &hebr_font,
        None,
        Some(&latin_bold),
        1,
        0,
        true,
        false,
        100,
        EditionLayoutMode::Standard,
    )
    .expect("begin Hebrew heading test");
    session
        .push_tanda(
            "=== בראשית ===\n1 בראשית ברא אלהים את השמים ואת הארץ.",
            None,
            0,
        )
        .expect("push Hebrew tanda");
    let pdf_bytes = session.finish().expect("finish Hebrew PDF");
    let content = extract_all_pdf_streams_for_test(&pdf_bytes);
    assert!(
        content.matches("q 2 Tr 0.28 w").count() >= 2,
        "Both non-Latin running header and non-Latin heading must emit /F1 stroke emphasis 'q 2 Tr 0.28 w' without silent drop, got:\n{}",
        &content[..content.len().min(600)]
    );
}

#[test]
fn test_v2le_a3_all_14_plus_2_editions_dyslexia_tc_high_contrast_mirror_and_braille_40cell() {
    use crate::edition_render_spec::{EditionRenderSpec, wrap_braille_dots_word_40};

    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let latin_font = std::fs::read(manifest_dir.join("../../web/assets/fonts/CharisSIL-Regular.ttf"))
        .expect("CharisSIL-Regular.ttf");
    let arab_font =
        std::fs::read(manifest_dir.join("../../assets/fonts/NotoNaskhArabic-Regular.ttf"))
            .expect("NotoNaskhArabic-Regular.ttf");
    let deva_font =
        std::fs::read(manifest_dir.join("../../assets/fonts/NotoSansDevanagari-Regular.ttf"))
            .expect("NotoSansDevanagari-Regular.ttf");

    for ed_id in 1u8..=16 {
        let spec = EditionRenderSpec::from_edition_id(ed_id);
        let mut raw_16 = [0u8; 16];
        raw_16[0] = spec.edition_id;
        raw_16[1] = spec.flags;
        raw_16[2..4].copy_from_slice(&spec.leading_pct.to_le_bytes());
        raw_16[4] = spec.inner_margin_mm;
        raw_16[5] = spec.outer_margin_mm;
        raw_16[6] = spec.top_margin_mm;
        raw_16[7] = spec.tracking_thousandths_em;
        raw_16[8..10].copy_from_slice(&spec.font_tenths_pt.to_le_bytes());
        raw_16[10] = spec.columns;
        raw_16[11] = spec.paper_code;
        raw_16[12] = spec.rule_width_hundredths_pt;
        raw_16[13] = spec.collation_step;
        let roundtrip = EditionRenderSpec::from_bytes_16(&raw_16).expect("16B decode");
        assert_eq!(roundtrip, spec);
        let pdf = compose_in_memory_tanda_pdf_with_render_spec(
            &latin_font,
            None,
            None,
            "=== GEN 1 ===\nGEN 1:1 En el principio creo Dios los cielos y la tierra.",
            None,
            spec,
            false,
            false,
            2,
        )
        .unwrap_or_else(|e| panic!("edition {ed_id} failed: {e}"));
        assert!(pdf.starts_with(b"%PDF-"), "edition {ed_id} PDF header");
    }

    // Ed. 12 Dislexia: Tc > 0 en Latin y Tc == 0 estricto en Arabe / Devanagari cursivos
    let ed12 = EditionRenderSpec::from_edition_id(12);
    let latin_pdf = compose_in_memory_tanda_pdf_with_render_spec(
        &latin_font,
        None,
        None,
        "GEN 1:1 En el principio creo Dios los cielos y la tierra con claridad.",
        None,
        ed12,
        false,
        false,
        2,
    )
    .expect("Ed. 12 Latin");
    let latin_streams = extract_all_pdf_streams_for_test(&latin_pdf);
    assert!(
        latin_streams.contains("1.000 Tc") && latin_streams.contains("0 Tc"),
        "Ed. 12 Latin must apply +0.08 em Tc and reset 0 Tc"
    );

    let arab_pdf = compose_in_memory_tanda_pdf_with_render_spec(
        &arab_font,
        Some(&latin_font),
        None,
        "GEN 1:1 فِي الْبَدْءِ خَلَقَ اللَّهُ السَّمَاوَاتِ وَالْأَرْضَ.",
        None,
        ed12,
        true,
        false,
        2,
    )
    .expect("Ed. 12 Arabic");
    let arab_streams = extract_all_pdf_streams_for_test(&arab_pdf);
    assert!(
        !arab_streams.contains("1.000 Tc"),
        "Ed. 12 cursive Arabic must force Tc = 0.0 em"
    );

    let deva_pdf = compose_in_memory_tanda_pdf_with_render_spec(
        &deva_font,
        Some(&latin_font),
        None,
        "GEN 1:1 आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।",
        None,
        ed12,
        false,
        false,
        2,
    )
    .expect("Ed. 12 Devanagari");
    let deva_streams = extract_all_pdf_streams_for_test(&deva_pdf);
    assert!(
        !deva_streams.contains("1.000 Tc"),
        "Ed. 12 ligated Devanagari must force Tc = 0.0 em"
    );

    // Ed. 13 Baja Vision: >= 18 pt, negro puro 0 0 0 rg, regletas 0.90 w
    let ed13 = EditionRenderSpec::from_edition_id(13);
    let low_vis_pdf = compose_in_memory_tanda_pdf_with_render_spec(
        &latin_font,
        None,
        None,
        "=== GEN 1 ===\nGEN 1:1 En el principio creo Dios los cielos y la tierra.",
        None,
        ed13,
        false,
        false,
        2,
    )
    .expect("Ed. 13 Low Vision");
    let lv_streams = extract_all_pdf_streams_for_test(&low_vis_pdf);
    assert!(
        lv_streams.contains("0 0 0 rg") && lv_streams.contains("0.90 w") && lv_streams.contains("18.00 Tf"),
        "Ed. 13 must emit 0 0 0 rg, 0.90 w and >= 18.00 Tf"
    );

    // Ed. 8 Bolsillo: marcas de alzado escalonadas M = 8 en lomo
    let ed08 = EditionRenderSpec::from_edition_id(8);
    let mut long_para = String::from("=== GEN 1 ===\n");
    for v in 1..=60 {
        long_para.push_str(&format!(
            "GEN 1:{v} En el principio creo Dios los cielos y la tierra en paz.\n"
        ));
    }
    let m8_pdf = compose_in_memory_tanda_pdf_with_render_spec(
        &latin_font, None, None, &long_para, None, ed08, false, false, 4,
    )
    .expect("Ed. 8 M=8");
    let m8_streams = extract_all_pdf_streams_for_test(&m8_pdf);
    assert!(
        m8_streams.contains("6.00 12.00 re f"),
        "Ed. 8/9/10/14 must emit spine collation step marks M=8"
    );

    // Braille B70 <= 40 celdas por frontera de palabra y respeto de \n (0 cortes intra-palabra)
    let sample_brf = "[BRF: EN EL PRINCIPIO CREO DIOS LOS CIELOS Y LA TIERRA CON SABIDURIA]\n[BRF: PALABRA DOS TRES]";
    let wrapped_rows = wrap_braille_dots_word_40(sample_brf, 40);
    assert!(wrapped_rows.len() >= 3);
    for (idx, row) in wrapped_rows.iter().enumerate() {
        assert!(row.len() <= 40, "Braille row must not exceed 40 cells");
        if idx + 1 < wrapped_rows.len() && row.len() == 40 {
            let next = &wrapped_rows[idx + 1];
            assert!(row.last() != Some(&0), "row must not end in trailing space");
            assert!(next.first() != Some(&0), "next row must not start with leading space");
        }
    }
}

#[test]
fn test_v2lfb_02_triscript_latn_hebr_grek_f4_zero_tofu_and_hayro_300dpi() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let f1 = std::fs::read(manifest_dir.join("../../web/assets/fonts/CharisSIL-Regular.ttf"))
        .expect("CharisSIL-Regular.ttf");
    let f2 = std::fs::read(manifest_dir.join("../../web/assets/fonts/Cardo-Hebrew-Biblical.ttf"))
        .expect("Cardo-Hebrew-Biblical.ttf");
    let f4 = std::fs::read(manifest_dir.join("../../web/assets/fonts/EBGaramond-Greek-Biblical.ttf"))
        .expect("EBGaramond-Greek-Biblical.ttf");
    let tri_line = "=== GEN 1 · JHN 1 ===\nGEN 1:1 En el principio ‖ [בְּרֵאשִׁית|H7225] ‖ [Ἐν ἀρχῇ|G0746]";

    let spec = EditionRenderSpec::from_edition_id(0);
    let mem_pdf = compose_in_memory_tanda_pdf_triscript(
        &f1,
        Some(&f2),
        None,
        Some(&f4),
        tri_line,
        None,
        spec,
        false,
        false,
        2,
    )
    .expect("triscript compose_in_memory");
    let mem_streams = extract_all_pdf_streams_for_test(&mem_pdf);
    assert!(mem_streams.contains("/F1 "), "must use /F1");
    assert!(mem_streams.contains("/F2 "), "must use /F2");
    assert!(mem_streams.contains("/F4 "), "must use /F4");
    assert!(!mem_streams.contains("<0000>"), "must emit 0 <0000> tofu");
    let mem_ascii = String::from_utf8_lossy(&mem_pdf);
    assert_eq!(mem_ascii.matches("/FontFile2").count(), 3);

    let mut session = StreamingPdfSession::begin_with_render_spec(
        &f1,
        Some(&f2),
        None,
        spec,
        false,
        false,
    )
    .expect("begin triscript session");
    session
        .attach_tertiary_font(&f4)
        .expect("attach /F4 tertiary font");
    session.push_tanda(tri_line, None, 0).expect("push triscript");
    let chunk = session.drain_tanda_pdf_chunk().expect("drain chunk");
    let (tail, total_pages) = session.finish_streamed_tail().expect("finish tail");
    assert!(total_pages >= 1);
    let streamed_pdf: Vec<u8> = [chunk, tail].concat();
    let streamed_streams = extract_all_pdf_streams_for_test(&streamed_pdf);
    assert!(
        streamed_streams.contains("/F1 ")
            && streamed_streams.contains("/F2 ")
            && streamed_streams.contains("/F4 "),
        "streamed PDF must reference /F1, /F2 and /F4"
    );
    assert!(!streamed_streams.contains("<0000>"));
    let streamed_ascii = String::from_utf8_lossy(&streamed_pdf);
    assert_eq!(streamed_ascii.matches("/FontFile2").count(), 3);
    assert_eq!(streamed_ascii.matches("\nxref\n").count(), 1);

    #[cfg(all(not(target_arch = "wasm32"), feature = "native-typeset-pool"))]
    {
        let rep = crate::hayro_pdf_visual_oracle::verify_pdf_300dpi_hayro_sauvola(
            &streamed_pdf,
            "TriScript-Latn-Hebr-Grek",
        )
        .expect("hayro 300 DPI verification for tri-script F1+F2+F4");
        assert!(rep.page_count >= 1);
        assert!(rep.dark_ink_pixels > 50, "expected dark pixels from hayro");
        assert_eq!(rep.tofu_cid0_count, 0);
        assert!(rep.nonzero_cid_count > 0);
    }
}
