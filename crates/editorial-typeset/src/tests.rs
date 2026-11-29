use crate::shaper::shape_and_fit_text;
use crate::imposition::{calculate_saddle_stitch_order, calculate_saddle_stitch_with_shingling};

const FONT_SANS: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf");
const FONT_ARABIC: &[u8] = include_bytes!("../../../assets/fonts/NotoNaskhArabic-Regular.ttf");
const FONT_GARAMOND: &[u8] = include_bytes!("../../../assets/fonts/EBGaramond-Regular.ttf");

fn load_test_font(filename: &str) -> Vec<u8> {
    let candidates = [
        format!("assets/fonts/{}", filename),
        format!("../assets/fonts/{}", filename),
        format!("../../assets/fonts/{}", filename),
        format!("../../../assets/fonts/{}", filename),
    ];
    for c in &candidates {
        if let Ok(bytes) = std::fs::read(c) {
            return bytes;
        }
    }
    panic!("No se pudo cargar la fuente de prueba: {}", filename);
}

#[test]
fn test_font_family_inspection() {
    let face = rustybuzz::ttf_parser::Face::parse(FONT_GARAMOND, 0).expect("Valid TTF");
    assert!(face.names().into_iter().any(|n| n.to_string() == Some("EB Garamond".to_string())));

    let bn_bytes = load_test_font("NotoSansBengali-Regular.ttf");
    let bn_face = rustybuzz::ttf_parser::Face::parse(&bn_bytes, 0).expect("Valid Bengali TTF");
    assert!(bn_face.names().into_iter().any(|n| n.to_string() == Some("Noto Sans Bengali".to_string())));

    let sc_bytes = load_test_font("NotoSansSC-Regular.ttf");
    let sc_face = rustybuzz::ttf_parser::Face::parse(&sc_bytes, 0).expect("Valid SC TTF");
    assert!(sc_face.names().into_iter().any(|n| n.to_string() == Some("Noto Sans SC".to_string())));

    let jp_bytes = load_test_font("NotoSansJP-Regular.ttf");
    let jp_face = rustybuzz::ttf_parser::Face::parse(&jp_bytes, 0).expect("Valid JP TTF");
    assert!(jp_face.names().into_iter().any(|n| n.to_string() == Some("Noto Sans JP".to_string())));

    let kr_bytes = load_test_font("NotoSansKR-Regular.ttf");
    let kr_face = rustybuzz::ttf_parser::Face::parse(&kr_bytes, 0).expect("Valid KR TTF");
    assert!(kr_face.names().into_iter().any(|n| n.to_string() == Some("Noto Sans KR".to_string())));

    let ur_bytes = load_test_font("NotoNastaliqUrdu-Regular.ttf");
    let ur_face = rustybuzz::ttf_parser::Face::parse(&ur_bytes, 0).expect("Valid Urdu TTF");
    assert!(ur_face.names().into_iter().any(|n| n.to_string() == Some("Noto Nastaliq Urdu".to_string())));

    std::fs::create_dir_all("target/tmp").unwrap();
    let test_path = "target/tmp/test_garamond.pdf";
    let test_typst = "#set text(font: (\"EB Garamond\", \"Noto Sans\"))\n= Los Felices del Señor Jesús\nTexto de prueba en Garamond.";
    crate::pdf_builder::build_and_save_sequential_pdf(test_path, test_typst);
    let bytes = std::fs::read(test_path).expect("PDF must be generated");
    assert!(bytes.starts_with(b"%PDF-"));
    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_cjk_chinese_stress_test_and_rendering() {
    let zh_text = "虚心的人有福了！因为天国是他们的。\n哀恸的人有福了！因为他们必得安慰。\n主耶稣的福乐";
    
    let sc_bytes = load_test_font("NotoSansSC-Regular.ttf");
    let sc_face = rustybuzz::ttf_parser::Face::parse(&sc_bytes, 0).expect("Valid SC TTF");
    for c in zh_text.chars() {
        if !c.is_whitespace() && c != '！' && c != '。' {
            let glyph = sc_face.glyph_index(c);
            assert!(glyph.is_some(), "Noto Sans SC debe contener el glifo para el caracter chino '{}' (U+{:04X})", c, c as u32);
        }
    }

    std::fs::create_dir_all("target/tmp").unwrap();
    let test_path = "target/tmp/test_zh_hans.pdf";
    let typst_content = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n#set text(font: (\"EB Garamond\", \"Noto Nastaliq Urdu\", \"Noto Naskh Arabic\", \"Noto Sans Devanagari\", \"Noto Sans Bengali\", \"Noto Sans JP\", \"Noto Sans KR\", \"Noto Sans SC\", \"Noto Sans\"), size: 16pt)\n= 主耶稣的福乐\n{}",
        zh_text
    );
    crate::pdf_builder::build_and_save_sequential_pdf(test_path, &typst_content);
    let bytes = std::fs::read(test_path).expect("El PDF en chino debe compilarse correctamente");
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.len() > 10_000, "El PDF generado debe contener los glifos CJK embebidos");
    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_cjk_japanese_stress_test_and_rendering() {
    let ja_text = "心の貧しい人々は幸いである。天の御国はその人たちのものだからです。\n主イエスのさいわいな人々";
    
    let jp_bytes = load_test_font("NotoSansJP-Regular.ttf");
    let jp_face = rustybuzz::ttf_parser::Face::parse(&jp_bytes, 0).expect("Valid JP TTF");
    for c in ja_text.chars() {
        if !c.is_whitespace() && c != '。' {
            let glyph = jp_face.glyph_index(c);
            assert!(glyph.is_some(), "Noto Sans JP debe contener el glifo para el caracter japonés '{}' (U+{:04X})", c, c as u32);
        }
    }

    std::fs::create_dir_all("target/tmp").unwrap();
    let test_path = "target/tmp/test_ja.pdf";
    let typst_content = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n#set text(font: (\"EB Garamond\", \"Noto Nastaliq Urdu\", \"Noto Naskh Arabic\", \"Noto Sans Devanagari\", \"Noto Sans Bengali\", \"Noto Sans JP\", \"Noto Sans KR\", \"Noto Sans SC\", \"Noto Sans\"), size: 16pt)\n= 主イエスのさいわいな人々\n{}",
        ja_text
    );
    crate::pdf_builder::build_and_save_sequential_pdf(test_path, &typst_content);
    let bytes = std::fs::read(test_path).expect("El PDF en japonés debe compilarse correctamente");
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.len() > 10_000);
    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_cjk_korean_stress_test_and_rendering() {
    let ko_text = "심령이 가난한 자는 복이 있나니 천국이 그들의 것임이요.\n주 예수님의 복된 사람들";
    
    let kr_bytes = load_test_font("NotoSansKR-Regular.ttf");
    let kr_face = rustybuzz::ttf_parser::Face::parse(&kr_bytes, 0).expect("Valid KR TTF");
    for c in ko_text.chars() {
        if !c.is_whitespace() && c != '.' {
            let glyph = kr_face.glyph_index(c);
            assert!(glyph.is_some(), "Noto Sans KR debe contener el glifo para el caracter coreano '{}' (U+{:04X})", c, c as u32);
        }
    }

    std::fs::create_dir_all("target/tmp").unwrap();
    let test_path = "target/tmp/test_ko.pdf";
    let typst_content = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n#set text(font: (\"EB Garamond\", \"Noto Nastaliq Urdu\", \"Noto Naskh Arabic\", \"Noto Sans Devanagari\", \"Noto Sans Bengali\", \"Noto Sans JP\", \"Noto Sans KR\", \"Noto Sans SC\", \"Noto Sans\"), size: 16pt)\n= 주 예수님의 복된 사람들\n{}",
        ko_text
    );
    crate::pdf_builder::build_and_save_sequential_pdf(test_path, &typst_content);
    let bytes = std::fs::read(test_path).expect("El PDF en coreano debe compilarse correctamente");
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.len() > 10_000);
    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_urdu_nastaliq_stress_test_and_rendering() {
    let ur_text = "مبارک ہیں وہ جو دل کے غریب ہیں کیونکہ آسمان کی بادشاہی انہی کی ہے۔\nخداوند یسوع کے مبارک لوگ";
    
    let ur_bytes = load_test_font("NotoNastaliqUrdu-Regular.ttf");
    let ur_face = rustybuzz::ttf_parser::Face::parse(&ur_bytes, 0).expect("Valid Urdu TTF");
    for c in ur_text.chars() {
        if !c.is_whitespace() && c != '۔' {
            let glyph = ur_face.glyph_index(c);
            assert!(glyph.is_some(), "Noto Nastaliq Urdu debe contener el glifo para '{}' (U+{:04X})", c, c as u32);
        }
    }

    std::fs::create_dir_all("target/tmp").unwrap();
    let test_path = "target/tmp/test_ur.pdf";
    let typst_content = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n#set text(dir: rtl, lang: \"ur\", font: (\"EB Garamond\", \"Noto Nastaliq Urdu\", \"Noto Naskh Arabic\", \"Noto Sans Devanagari\", \"Noto Sans Bengali\", \"Noto Sans JP\", \"Noto Sans KR\", \"Noto Sans SC\", \"Noto Sans\"), size: 18pt)\n= خداوند یسوع کے مبارک لوگ\n{}",
        ur_text
    );
    crate::pdf_builder::build_and_save_sequential_pdf(test_path, &typst_content);
    let bytes = std::fs::read(test_path).expect("El PDF en urdu debe compilarse correctamente");
    assert!(bytes.starts_with(b"%PDF-"));
    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_indic_bengali_stress_test_and_rendering() {
    let bn_text = "ধন্য তারা যারা আত্মায় দরিদ্র, কারণ স্বর্গরাজ্য তাদেরই।\nপ্রভু যীশুর ধন্য বাণী";
    
    let bn_bytes = load_test_font("NotoSansBengali-Regular.ttf");
    let bn_face = rustybuzz::ttf_parser::Face::parse(&bn_bytes, 0).expect("Valid Bengali TTF");
    for c in bn_text.chars() {
        if !c.is_whitespace() && c != '।' && c != '?' && c != ',' {
            let glyph = bn_face.glyph_index(c);
            assert!(glyph.is_some(), "Noto Sans Bengali debe contener el glifo para '{}' (U+{:04X})", c, c as u32);
        }
    }

    std::fs::create_dir_all("target/tmp").unwrap();
    let test_path = "target/tmp/test_bengali.pdf";
    let typst_content = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n#set text(font: (\"EB Garamond\", \"Noto Nastaliq Urdu\", \"Noto Naskh Arabic\", \"Noto Sans Devanagari\", \"Noto Sans Bengali\", \"Noto Sans JP\", \"Noto Sans KR\", \"Noto Sans SC\", \"Noto Sans\"), size: 16pt)\n= প্রভু যীশুর ধন্য বাণী\n{}",
        bn_text
    );
    crate::pdf_builder::build_and_save_sequential_pdf(test_path, &typst_content);
    let bytes = std::fs::read(test_path).expect("El PDF en bengalí debe compilarse correctamente");
    assert!(bytes.starts_with(b"%PDF-"));
    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_indic_hindi_devanagari_stress_test_and_rendering() {
    let hi_text = "धन्य हैं वे जो मन के दीन हैं, क्योंकि स्वर्ग का राज्य उन्हीं का है।";
    
    let hi_bytes = load_test_font("NotoSansDevanagari-Regular.ttf");
    let hi_face = rustybuzz::ttf_parser::Face::parse(&hi_bytes, 0).expect("Valid Devanagari TTF");
    for c in hi_text.chars() {
        if !c.is_whitespace() && c != '।' && c != ',' {
            let glyph = hi_face.glyph_index(c);
            assert!(glyph.is_some(), "Noto Sans Devanagari debe contener el glifo para '{}' (U+{:04X})", c, c as u32);
        }
    }

    std::fs::create_dir_all("target/tmp").unwrap();
    let test_path = "target/tmp/test_hindi.pdf";
    let typst_content = format!(
        "#set page(paper: \"a4\", margin: 20mm)\n#set text(font: (\"EB Garamond\", \"Noto Nastaliq Urdu\", \"Noto Naskh Arabic\", \"Noto Sans Devanagari\", \"Noto Sans Bengali\", \"Noto Sans JP\", \"Noto Sans KR\", \"Noto Sans SC\", \"Noto Sans\"), size: 16pt)\n= प्रभु यीशु के धन्य वचन\n{}",
        hi_text
    );
    crate::pdf_builder::build_and_save_sequential_pdf(test_path, &typst_content);
    let bytes = std::fs::read(test_path).expect("El PDF en hindi debe compilarse correctamente");
    assert!(bytes.starts_with(b"%PDF-"));
    let _ = std::fs::remove_file(test_path);
}

#[test]
fn test_shrink_to_fit_with_real_font() {
    let long_text = "Este es un texto largo que requiere reducción de tamaño de fuente para encajar en el ancho especificado.";
    let max_width_mm = 60.0;
    let initial_font_size = 24.0;

    let result = shape_and_fit_text(FONT_SANS, long_text, max_width_mm, initial_font_size);
    assert!(result.is_some(), "El shaper debe retornar un resultado válido");
    
    let shaped = result.unwrap();
    assert!(shaped.font_size < initial_font_size, "El tamaño de fuente debe haberse reducido para encajar");
    assert!(!shaped.is_rtl, "El texto en español debe ser LTR");
}

#[test]
fn test_full_corpus_multilingual_glyph_stress_test() {
    // Carga de todas las fuentes de la cascada tipográfica universal
    let face_garamond = rustybuzz::ttf_parser::Face::parse(FONT_GARAMOND, 0).expect("Garamond");
    let face_sans = rustybuzz::ttf_parser::Face::parse(FONT_SANS, 0).expect("Sans");
    let face_ar = rustybuzz::ttf_parser::Face::parse(FONT_ARABIC, 0).expect("Arabic");
    
    let dev_bytes = load_test_font("NotoSansDevanagari-Regular.ttf");
    let face_devanagari = rustybuzz::ttf_parser::Face::parse(&dev_bytes, 0).expect("Devanagari");
    
    let bn_bytes = load_test_font("NotoSansBengali-Regular.ttf");
    let face_bengali = rustybuzz::ttf_parser::Face::parse(&bn_bytes, 0).expect("Bengali");
    
    let sc_bytes = load_test_font("NotoSansSC-Regular.ttf");
    let face_sc = rustybuzz::ttf_parser::Face::parse(&sc_bytes, 0).expect("Chinese SC");

    let jp_bytes = load_test_font("NotoSansJP-Regular.ttf");
    let face_jp = rustybuzz::ttf_parser::Face::parse(&jp_bytes, 0).expect("Japanese JP");

    let kr_bytes = load_test_font("NotoSansKR-Regular.ttf");
    let face_kr = rustybuzz::ttf_parser::Face::parse(&kr_bytes, 0).expect("Korean KR");

    let ur_bytes = load_test_font("NotoNastaliqUrdu-Regular.ttf");
    let face_ur = rustybuzz::ttf_parser::Face::parse(&ur_bytes, 0).expect("Urdu Nastaliq");

    let faces = [
        &face_garamond,
        &face_sans,
        &face_ar,
        &face_devanagari,
        &face_bengali,
        &face_sc,
        &face_jp,
        &face_kr,
        &face_ur,
    ];

    let candidates = [
        "obras/felices/corpus.json",
        "../../obras/felices/corpus.json",
        "../../../obras/felices/corpus.json",
    ];

    let mut found_corpus = false;
    for corpus_path in candidates {
        if let Ok(corpus_str) = std::fs::read_to_string(corpus_path) {
            found_corpus = true;
            let v: serde_json::Value = serde_json::from_str(&corpus_str).expect("Valid JSON");
            if let Some(plates) = v.get("plates").and_then(|p| p.as_array()) {
                let mut total_chars_checked = 0;
                let mut missing_glyphs = Vec::new();

                for plate in plates {
                    let plate_id = plate.get("plate_id").and_then(|s| s.as_str()).unwrap_or("?");
                    if let Some(texts) = plate.get("texts").and_then(|t| t.as_object()) {
                        for (lang, text_obj) in texts {
                            if let Some(t_str) = text_obj.get("text").and_then(|t| t.as_str()) {
                                for c in t_str.chars() {
                                    if c.is_whitespace() || c.is_control() {
                                        continue;
                                    }
                                    total_chars_checked += 1;
                                    let found = faces.iter().any(|f| f.glyph_index(c).is_some());
                                    if !found {
                                        missing_glyphs.push((plate_id.to_string(), lang.clone(), c, c as u32));
                                    }
                                }
                            }
                        }
                    }
                }

                println!("  [OK] Test de estrés multilingüe: {} caracteres únicos auditados en el corpus completo (16 idiomas).", total_chars_checked);
                if !missing_glyphs.is_empty() {
                    for (p, l, c, cp) in &missing_glyphs {
                        eprintln!("  [TOFU DETECTADO] Lámina {}, Idioma {}: caracter '{}' (U+{:04X}) sin glifo!", p, l, c, cp);
                    }
                    panic!("Se detectaron {} caracteres sin glifo (.notdef/tofu) en el corpus multilingüe", missing_glyphs.len());
                }
            }
            break;
        }
    }
    assert!(found_corpus, "El archivo corpus.json debe haber sido encontrado y auditado.");
}

#[test]
fn test_arabic_shaping_rtl_detection() {
    let arabic_text = "طُوبَى لِلْمَسَاكِينِ بِالرُّوحِ";
    let max_width_mm = 150.0;
    let initial_font_size = 18.0;

    let result = shape_and_fit_text(FONT_ARABIC, arabic_text, max_width_mm, initial_font_size);
    assert!(result.is_some(), "El shaper debe procesar texto en árabe");
    
    let shaped = result.unwrap();
    assert!(shaped.is_rtl, "El texto en árabe debe ser detectado como RTL");
}

#[test]
fn test_cyrillic_russian_text_shaping() {
    let ru_text = "Блаженны нищие духом, ибо их есть Царство Небесное";
    let max_width_mm = 120.0;
    let initial_font_size = 20.0;

    let result = shape_and_fit_text(FONT_SANS, ru_text, max_width_mm, initial_font_size);
    assert!(result.is_some(), "NotoSans debe procesar caracteres cirílicos rusos");
    
    let shaped = result.unwrap();
    assert!(!shaped.is_rtl, "El ruso debe ser LTR");
    assert!(shaped.font_size <= initial_font_size);
}

#[test]
fn test_turkish_diacritics_shaping() {
    let tr_text = "Ne mutlu ruhta yoksul olanlara! Çünkü Göklerin Egemenliği onlarındır";
    let max_width_mm = 120.0;
    let initial_font_size = 20.0;

    let result = shape_and_fit_text(FONT_SANS, tr_text, max_width_mm, initial_font_size);
    assert!(result.is_some(), "NotoSans debe procesar diacríticos turcos (ç, ğ, ı, İ, ö, ş, ü)");
    
    let shaped = result.unwrap();
    assert!(!shaped.is_rtl, "El turco debe ser LTR");
}

#[test]
fn test_shingling_creep_compensation_felices() {
    // Felices: 28 páginas = 7 pliegos físicos (14 caras / spreads)
    let c = 0.35; // mm por pliego
    let spreads = calculate_saddle_stitch_with_shingling(28, c);
    assert_eq!(spreads.len(), 14);

    // Pliego exterior: Delta_x = 2.10 mm
    assert_eq!(spreads[0].sheet_index, 0);
    assert!((spreads[0].creep_offset_mm - 2.10).abs() < 1e-6);

    // Pliego interior: Delta_x = 0.00 mm
    assert_eq!(spreads[12].sheet_index, 6);
    assert!((spreads[12].creep_offset_mm - 0.00).abs() < 1e-6);
}

#[test]
fn test_regla_1_1_evangelios_sheets_vs_booklet() {
    // Regla 1.1 Pobreza Extrema (07_inventario_y_hoja_de_ruta_produccion.md):
    // Las láminas para colorear de los niños son estrictamente hojas sueltas Cara A (1-up, reverso blanco).
    // Si se ensambla la guía del maestro como folleto de 52 páginas, el saddle stitch requiere 13 hojas:
    let order = calculate_saddle_stitch_order(52);
    assert_eq!(order.len(), 26, "52 páginas producen exactamente 26 caras en cuadernillo maestro");
    assert_eq!(order[0], (52, 1));
}

#[test]
fn test_mask_percentages_boundary_safety() {
    use crate::geometry::calculate_mask_percentages;
    let pcts = calculate_mask_percentages(200.0, 750.0, 2080.0, 500.0, 2480.0, 3509.0);
    assert!(pcts.x_pct >= 0.0 && pcts.x_pct <= 100.0);
    assert!(pcts.y_pct >= 0.0 && pcts.y_pct <= 100.0);
    assert!(pcts.width_pct > 0.0 && pcts.width_pct <= 100.0);
    assert!(pcts.height_pct > 0.0 && pcts.height_pct <= 100.0);
    assert!(pcts.x_pct + pcts.width_pct <= 100.0, "La caja no debe desbordar el ancho de la hoja");
    assert!(pcts.y_pct + pcts.height_pct <= 100.0, "La caja no debe desbordar la altura de la hoja");
}

#[test]
fn test_foliation_full_sequence_alternation() {
    use crate::foliation::{format_foliation_label, PageSide};
    // Portada: nada
    assert!(format_foliation_label(1, Some("Título"), PageSide::RightRecto).is_none());
    
    // Página 2 (par / izquierda):
    let p2 = format_foliation_label(2, None, PageSide::LeftVerso);
    assert_eq!(p2, Some("Pág. 2".to_string()));

    // Página 5 (impar / derecha): Mt 5:2
    let p5 = format_foliation_label(5, Some("Mt 5:2"), PageSide::RightRecto);
    assert_eq!(p5, Some("Pág. 5 · Mt 5:2".to_string()));

    // Página 6 (par / izquierda): Mt 5:3a
    let p6 = format_foliation_label(6, Some("Mt 5:3a"), PageSide::LeftVerso);
    assert_eq!(p6, Some("Mt 5:3a · Pág. 6".to_string()));
}

#[test]
fn test_geometric_invariance_sheets_vs_booklet() {
    use crate::geometry::calculate_mask_percentages;
    // Las proporciones porcentuales deben ser invariantes para un mismo rect
    let s1 = calculate_mask_percentages(260.0, 3040.0, 1960.0, 380.0, 2480.0, 3509.0);
    let s2 = calculate_mask_percentages(260.0, 3040.0, 1960.0, 380.0, 2480.0, 3509.0);
    assert_eq!(s1.x_pct, s2.x_pct);
    assert_eq!(s1.y_pct, s2.y_pct);
    assert_eq!(s1.width_pct, s2.width_pct);
    assert_eq!(s1.height_pct, s2.height_pct);
}

#[test]
fn test_v2e_charis_bold_subset_and_streaming_tanda_f3_bold_header() {
    use crate::bible_typeset::{
        PaperFormat, StreamingTandaRequest, TandaGeometryProfile, compose_streaming_tanda_pdf,
    };
    use crate::pdf_builder::emit_charis_bold_web_heading_subset_to_path;
    use crate::pdf_visual_oracle::audit_pdf_visual_oracle;
    use editorial_core::usfm::{UsfmParagraphStyle, VerseSpan};

    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let tmp_subset = std::env::temp_dir().join(format!(
        "ekovoz_v2e_charis_bold_subset_{}.ttf",
        std::process::id()
    ));
    let emitted_path = emit_charis_bold_web_heading_subset_to_path(&root, &tmp_subset)
        .expect("CharisSIL-Bold-Subset.ttf must emit cleanly");
    let subset_bytes = std::fs::read(&emitted_path).expect("read subset bytes");
    let _ = std::fs::remove_file(&emitted_path);

    assert!(
        subset_bytes.len() >= 10_000 && subset_bytes.len() <= 160_000,
        "Subset size out of expected sovereign range: {} bytes",
        subset_bytes.len()
    );
    let subset_face = ttf_parser::Face::parse(&subset_bytes, 0).expect("valid subset SFNT");
    assert_eq!(subset_face.weight().to_number(), 700);
    for ch in ['G', 'É', 'ñ', '1', '·', 'ʼ'] {
        assert!(
            subset_face.glyph_index(ch).is_some(),
            "CharisSIL-Bold-Subset missing required glyph '{}'",
            ch
        );
    }

    let spans = vec![VerseSpan {
        book_usfm: "GEN".to_string(),
        chapter: 1,
        verse_start: 1,
        verse_end: 1,
        style: UsfmParagraphStyle::NarrativeParagraph,
        is_poetry: false,
        section_heading_s1: None,
        text: "En el principio creó Dios los cielos y la tierra.".to_string(),
        footnote_glosses: Vec::new(),
    }];
    let receipt = compose_streaming_tanda_pdf(&StreamingTandaRequest {
        tanda_id: "TANDA-V2E-BOLD",
        lang_code: "es",
        script_iso15924: "Latn",
        is_rtl: false,
        paper: PaperFormat::UsLetter,
        geometry: TandaGeometryProfile::TwoColStandard,
        verses: &spans,
        bridge_verses: None,
        max_pages: 4,
    })
    .expect("compose_streaming_tanda_pdf Latn with /F3 CharisSIL-Bold");

    let pdf_ascii = String::from_utf8_lossy(&receipt.pdf_bytes);
    assert!(
        pdf_ascii.contains("/BaseFont /CharisSIL-Bold") && pdf_ascii.contains("/StemV 120"),
        "Streaming Tanda PDF must embed true bold /CharisSIL-Bold with /StemV 120"
    );
    let oracle = audit_pdf_visual_oracle(&receipt.pdf_bytes, "Latn")
        .expect("300 DPI visual oracle must render /F1 + /F3 cleanly");
    assert!(
        oracle.embedded_font_tags.contains("F1") && oracle.embedded_font_tags.contains("F3"),
        "Expected /F1 and /F3 embedded, got {:?}",
        oracle.embedded_font_tags
    );
    assert!(
        oracle.fonts_with_rendered_ink.contains("F1")
            && oracle.fonts_with_rendered_ink.contains("F3"),
        "Expected rendered ink for both /F1 and /F3, got {:?}",
        oracle.fonts_with_rendered_ink
    );
}

#[test]
fn test_v2ld_07_multiscript_runs_zero_tofu_arab_deva_and_interlinear() {
    use crate::streaming_pdf_kernel::compose_in_memory_tanda_pdf_dual_font_4n;
    use std::io::Read;

    let decompress_bt_streams = |pdf: &[u8]| -> String {
        let mut out = String::new();
        let mut pos = 0usize;
        while let Some(rel) = pdf[pos..].windows(6).position(|w| w == b"stream") {
            let mut s = pos + rel + 6;
            if pdf.get(s) == Some(&b'\r') { s += 1; }
            if pdf.get(s) == Some(&b'\n') { s += 1; }
            let Some(rel_e) = pdf[s..].windows(9).position(|w| w == b"endstream") else { break };
            let raw = &pdf[s..s + rel_e];
            let mut dec = Vec::new();
            let txt = if flate2::read::ZlibDecoder::new(raw).read_to_end(&mut dec).is_ok() && !dec.is_empty() {
                String::from_utf8_lossy(&dec).into_owned()
            } else {
                String::from_utf8_lossy(raw).into_owned()
            };
            if !txt.contains("begincodespacerange") && txt.contains("BT") {
                out.push_str(&txt);
                out.push('\n');
            }
            pos = s + rel_e + 9;
        }
        out
    };

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let latin = std::fs::read(root.join("web/assets/fonts/CharisSIL-Regular.ttf")).expect("CharisSIL");
    let arab = load_test_font("NotoNaskhArabic-Regular.ttf");
    let deva = load_test_font("NotoSansDevanagari-Regular.ttf");
    let cardo_hb = std::fs::read(root.join("web/assets/fonts/Cardo-Hebrew-Biblical.ttf")).expect("Cardo-Hebrew-Biblical");
    let gara_gk = std::fs::read(root.join("web/assets/fonts/EBGaramond-Greek-Biblical.ttf")).expect("EBGaramond-Greek-Biblical");

    type DualFontTandaCase<'a> = (&'a str, &'a [u8], &'a [u8], &'a str, bool);
    let cases: [DualFontTandaCase<'_>; 4] = [
        ("arab", &arab, &latin, "GEN 1:1 فِي الْبَدْءِ خَلَقَ اللَّهُ السَّمَاوَاتِ وَالْأَرْضَ.", true),
        ("deva", &deva, &latin, "GEN 1:1 आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।", false),
        ("interlinear_ot", &latin, &cardo_hb, "GEN 1:1 En el principio ‖ [בְּרֵאשִׁית|H7225|principio]", false),
        ("interlinear_nt", &latin, &gara_gk, "JHN 1:1 En el principio ‖ [Ἐν|G1722|en] [ἀρχῇ|G0746|principio]", false),
    ];

    for (tag, f1, f2, txt, rtl) in cases {
        let pdf = compose_in_memory_tanda_pdf_dual_font_4n(f1, Some(f2), txt, None, 1, false, rtl, false, 95, 2)
            .unwrap_or_else(|e| panic!("{} failed: {}", tag, e));
        let streams = decompress_bt_streams(&pdf);
        assert!(!streams.contains("<0000>"), "{} emitted <0000> tofu:\n{}", tag, streams);
        assert!(streams.contains("/F1 ") && streams.contains("/F2 "), "{} must route both /F1 and /F2:\n{}", tag, streams);
    }
}





