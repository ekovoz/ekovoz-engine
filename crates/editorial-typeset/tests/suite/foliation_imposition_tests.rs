use editorial_core::bible_constants::{MAX_SHEETS_PER_SIGNATURE, MAX_SIGNATURE_CREEP_MM};
use editorial_typeset::foliation::format_bidi_safe_alphanumeric_folio;
use editorial_typeset::imposition::{
    calculate_multisignature_imposition, calculate_saddle_stitch_order,
    calculate_saddle_stitch_order_with_dir, calculate_saddle_stitch_with_shingling,
    generate_stepped_collation_mark, plan_assisted_manual_duplex,
};

#[test]
fn test_saddle_stitch_order_4_pages_ltr() {
    let order = calculate_saddle_stitch_order(4);
    assert_eq!(order, vec![(4, 1), (2, 3)]);
}

#[test]
fn test_saddle_stitch_order_4_pages_rtl() {
    let order = calculate_saddle_stitch_order_with_dir(4, true);
    assert_eq!(order, vec![(1, 4), (3, 2)]);
}

#[test]
fn test_saddle_stitch_order_28_pages_ltr() {
    let order = calculate_saddle_stitch_order(28);
    assert_eq!(order.len(), 14);

    assert_eq!(order[0], (28, 1));
    assert_eq!(order[1], (2, 27));
    assert_eq!(order[2], (26, 3));
    assert_eq!(order[3], (4, 25));
    assert_eq!(order[12], (16, 13));
    assert_eq!(order[13], (14, 15));
}

#[test]
fn test_saddle_stitch_order_28_pages_rtl() {
    let order = calculate_saddle_stitch_order_with_dir(28, true);
    assert_eq!(order.len(), 14);

    assert_eq!(order[0], (1, 28));
    assert_eq!(order[1], (27, 2));
    assert_eq!(order[2], (3, 26));
    assert_eq!(order[3], (25, 4));
    assert_eq!(order[12], (13, 16));
    assert_eq!(order[13], (15, 14));
}

#[test]
fn test_saddle_stitch_padding() {
    let order = calculate_saddle_stitch_order(27);
    assert_eq!(order.len(), 14);
    assert_eq!(order[0], (28, 1));
}

#[test]
fn test_saddle_stitch_shingling_28_pages() {
    let c = 0.35;
    let spreads = calculate_saddle_stitch_with_shingling(28, c);
    assert_eq!(spreads.len(), 14);

    assert!((spreads[0].creep_offset_mm - 2.10).abs() < 1e-6);
    assert!((spreads[1].creep_offset_mm - 2.10).abs() < 1e-6);
    assert_eq!(spreads[0].sheet_index, 0);
    assert_eq!(spreads[0].left_page, 28);
    assert_eq!(spreads[0].right_page, 1);

    assert!((spreads[12].creep_offset_mm - 0.00).abs() < 1e-6);
    assert!((spreads[13].creep_offset_mm - 0.00).abs() < 1e-6);
    assert_eq!(spreads[12].sheet_index, 6);
    assert_eq!(spreads[12].left_page, 16);
    assert_eq!(spreads[12].right_page, 13);
}

#[test]
fn test_multisignature_m8_creep_and_batch_control_strip() {
    let booklets = calculate_multisignature_imposition(100, 0.35, false);
    assert_eq!(booklets.len(), 4);
    for b in &booklets {
        assert!(b.sheets_count <= MAX_SHEETS_PER_SIGNATURE);
        assert!(
            b.max_creep_mm <= MAX_SIGNATURE_CREEP_MM + 1e-6,
            "Signature {} exceeded max creep 2.45mm: {}",
            b.signature_index_1based,
            b.max_creep_mm
        );
    }
    assert!(booklets[1].stepped_collation_mark_y_mm > booklets[0].stepped_collation_mark_y_mm);

    let mark = generate_stepped_collation_mark(
        "BLK-001",
        2,
        4,
        booklets[1].stepped_collation_mark_y_mm,
    );
    assert!(mark.contains("TIRA-CONTROL: BLK-001"));
    assert!(mark.contains("radius: 2.0mm"));

    let bidi_folio = format_bidi_safe_alphanumeric_folio("BLK-001", 2, 14, "تكوين ١:١", true);
    assert!(bidi_folio.contains('\u{2066}'));
    assert!(bidi_folio.contains('\u{2067}'));
    assert!(bidi_folio.contains('\u{2069}'));
    assert!(bidi_folio.contains("[BLK-001-S02-P014]"));
}

#[test]
fn test_round9_assisted_manual_duplex_two_step_plan() {
    let plan = plan_assisted_manual_duplex(8, false);
    assert_eq!(plan.total_pages_padded, 8);
    assert_eq!(plan.step_1_odd_front_pages, vec![1, 3, 5, 7]);
    assert_eq!(plan.step_2_even_back_pages_reversed, vec![8, 6, 4, 2]);
    assert!(
        plan.tray_reinsertion_arrow_guide.contains("↑")
            && plan
                .tray_reinsertion_arrow_guide
                .contains("SIN REORDENAR HOJAS")
    );
}
