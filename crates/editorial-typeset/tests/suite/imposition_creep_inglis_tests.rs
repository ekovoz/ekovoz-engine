//! @req[BIB-V2-17] Pruebas materiales de imposición 4N con creep 0.35 mm/pliego y guía Inglis 4 mm (`D4-V2`).

use editorial_typeset::imposition::{
    calculate_saddle_stitch_with_shingling_and_dir,
    compute_inglis_4hole_spine_stations_mm,
    impose_4n_with_035mm_creep_and_inglis_guides,
};

#[test]
fn test_4n_imposition_creep_035mm_and_inglis_4hole_marks() {
    // 1. Cuadernillo de 1 firma (32 páginas = 8 pliegos): Delta_x(s) = (8 - 1 - s) * 0.35 mm
    let spreads_ltr = calculate_saddle_stitch_with_shingling_and_dir(32, 0.35, false);
    assert_eq!(spreads_ltr.len(), 16, "8 hojas físicas x 2 caras = 16 caras");
    for s in 0..8usize {
        let expected_creep = ((8 - 1 - s) as f64) * 0.35;
        let front = &spreads_ltr[s * 2];
        let back = &spreads_ltr[s * 2 + 1];
        assert_eq!(front.sheet_index, s);
        assert!(front.is_front && !back.is_front);
        assert!(
            (front.creep_offset_mm - expected_creep).abs() < 1e-9,
            "Sheet {} expected creep {}, got {}",
            s,
            expected_creep,
            front.creep_offset_mm
        );
        assert_eq!(front.left_page + front.right_page, 33);
        assert_eq!(back.left_page + back.right_page, 33);
    }

    // 2. <= 16 hojas (64 páginas): saddle-stitch puro sin requerir perforación Inglis
    let plan_64 = impose_4n_with_035mm_creep_and_inglis_guides(64, 279.4, false);
    assert_eq!(plan_64.total_pages_padded_4n, 64);
    assert_eq!(plan_64.total_sheets, 16);
    assert!(!plan_64.inglis_spine_guide.enabled, "64 páginas (16 hojas) no requiere costura >16 hojas");

    // 3. > 16 hojas (98 páginas -> redondeo 4N = 100 páginas = 25 hojas): activa guía Inglis 4 agujeros a 4.0 mm del lomo
    let plan_98_rtl = impose_4n_with_035mm_creep_and_inglis_guides(98, 297.0, true);
    assert_eq!(plan_98_rtl.total_pages_padded_4n, 100);
    assert_eq!(plan_98_rtl.total_sheets, 25);
    assert!(plan_98_rtl.inglis_spine_guide.enabled);
    assert!((plan_98_rtl.inglis_spine_guide.spine_inset_mm - 4.0).abs() < 1e-9);
    let stations = compute_inglis_4hole_spine_stations_mm(297.0);
    assert_eq!(plan_98_rtl.inglis_spine_guide.stations_y_mm, stations);
    assert!(stations.windows(2).all(|w| w[0] < w[1]));
    assert!(
        plan_98_rtl.booklets.iter().all(|b| b.max_creep_mm <= 2.45 + 1e-9),
        "Ningún cuadernillo M<=8 puede exceder 2.45 mm de arrastre de lomo"
    );

    // 4. D2-V2I: Knuth-Plass sobre avances reales x_advance distingue palabras estrechas ('iiii') vs anchas ('WWWW')
    let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/assets/fonts/CharisSIL-Bold-Subset.ttf");
    let font_bytes = std::fs::read(&font_path).expect("CharisSIL font");
    let rb_face = rustybuzz::Face::from_slice(&font_bytes, 0).expect("rb face");
    let ttf_face = ttf_parser::Face::parse(&font_bytes, 0).expect("ttf face");
    let upem = ttf_face.units_per_em() as f64;

    let narrow_text = ["iiiiiiii"; 12].join(" ");
    let wide_text = ["WWWWWWWW"; 12].join(" ");
    let narrow_units =
        editorial_typeset::uax29_kinsoku_and_knuth_plass::tokenize_uax29_akshara_and_kinsoku(&narrow_text);
    let wide_units =
        editorial_typeset::uax29_kinsoku_and_knuth_plass::tokenize_uax29_akshara_and_kinsoku(&wide_text);
    let narrow_lines =
        editorial_typeset::uax29_kinsoku_and_knuth_plass::compute_knuth_plass_line_breaks_shaper_pt(
            &narrow_units,
            &rb_face,
            upem,
            10.0,
            false,
            160.0,
            0.0,
        );
    let wide_lines =
        editorial_typeset::uax29_kinsoku_and_knuth_plass::compute_knuth_plass_line_breaks_shaper_pt(
            &wide_units,
            &rb_face,
            upem,
            10.0,
            false,
            160.0,
            0.0,
        );
    assert!(
        wide_lines.len() > narrow_lines.len(),
        "Real x_advance Knuth-Plass must wrap 'WWWWWWWW' into more lines ({}) than 'iiiiiiii' ({})",
        wide_lines.len(),
        narrow_lines.len()
    );
}
