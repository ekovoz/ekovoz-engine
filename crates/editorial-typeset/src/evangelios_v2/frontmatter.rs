//! Frontmatter mudo, Guarda de Mesa y TOC con dígitos localizados para Evangelios V2 (`D-C05`, `DEBRIS-EV2C-05`).

use crate::evangelios_v2::layout::{
    ActiveFontSlot, EncounterInput, LayoutGeometry, RenderedPageRaw, count_unmapped_glyphs,
    emit_centered_folio, emit_line_with_fallback, emit_scaled_symbol, pick_font_idx,
};
use crate::evangelios_v2::prose_runs::measure_text_width_pt;
use crate::evangelios_v2::script_and_sea::{detect_script_uax24, format_localized_digits_checked_for_lang};
use crate::evangelios_v2::{EncounterSpan, EvangeliosManualRequest, GuardaFrontmatterText};
use std::collections::BTreeMap;

/// SSOT único de código de idioma fallback para Guarda cuando la fuente primaria no cubre la lengua nativa (`SLICE-EV2NB-03`).
pub fn rescue_guarda_locale_for_script(script: &str) -> &'static str {
    if matches!(script, "Arab" | "Aran") {
        "ar"
    } else {
        "en"
    }
}

/// Regla algebraica **Script-Safe Guarda Bridge** (`D-F04`, `ARB-EVA-45`, `onefont-go`):
/// evalúa `cmap` real (`glyph != 0`) en `{primary_font, fallback_font}` y desacopla
/// la dirección del texto de la Guarda (`text_is_rtl`) del espejo del libro (`geom.is_rtl`).
pub fn resolve_script_safe_guarda<'a>(
    guarda: &GuardaFrontmatterText,
    book_script: &'static str,
    fonts: &[ActiveFontSlot<'a>],
    primary_font: usize,
    fallback_font: Option<usize>,
) -> GuardaFrontmatterText {
    let is_covered = |g: &GuardaFrontmatterText| -> bool {
        count_unmapped_glyphs(&g.retell, primary_font, fallback_font, fonts)
            + count_unmapped_glyphs(&g.shine, primary_font, fallback_font, fonts)
            + count_unmapped_glyphs(&g.question, primary_font, fallback_font, fonts)
            + count_unmapped_glyphs(&g.step, primary_font, fallback_font, fonts)
            == 0
    };
    let detected = detect_script_uax24(&format!("{} {}", guarda.retell, guarda.shine));
    if is_covered(guarda) {
        let mut out = guarda.clone();
        if matches!(detected, "Arab" | "Aran" | "Hebr" | "Syrc" | "Thaa" | "Nkoo") {
            out.is_rtl = true;
        }
        return out;
    }

    let rescue_lang = rescue_guarda_locale_for_script(book_script);
    if rescue_lang == "ar" {
        let ar_safe = GuardaFrontmatterText {
            step_label: "؟".to_string(),
            retell: "أعد السرد".to_string(),
            shine: "يضيء".to_string(),
            question: "سؤال".to_string(),
            step: "خطوة".to_string(),
            is_rtl: true,
        };
        if is_covered(&ar_safe) {
            return ar_safe;
        }
    }

    GuardaFrontmatterText {
        step_label: if rescue_lang == "ar" {
            "؟".to_string()
        } else {
            "?".to_string()
        },
        retell: "Retell".to_string(),
        shine: "Shines".to_string(),
        question: "Question".to_string(),
        step: "Step".to_string(),
        is_rtl: false,
    }
}

pub fn cover_symbol_for_book(book: &str, is_portion: bool) -> &'static str {
    if is_portion {
        return "sym-jar";
    }
    match book {
        "MRK" => "sym-boat-net",
        "MAT" => "sym-mount-wheat",
        "LUK" => "sym-lamp-road",
        "JHN" => "sym-water-vine",
        _ => "ico-book",
    }
}

pub fn to_roman_upper(mut n: usize) -> String {
    let table = [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (v, s) in table {
        while n >= v {
            out.push_str(s);
            n -= v;
        }
    }
    out
}

pub fn postmortem_dual_colophon_line() -> &'static str {
    "ekovoz.github.io · archive.org/details/ekovoz · CC0"
}

#[allow(clippy::too_many_arguments)]
pub fn build_cover_page<'a>(
    req: &EvangeliosManualRequest<'a>,
    geom: LayoutGeometry,
    fonts: &mut [ActiveFontSlot<'a>],
    primary_font: usize,
    fallback_font: Option<usize>,
    sym_map: &BTreeMap<String, (String, usize)>,
    notdef_acc: &mut usize,
) -> RenderedPageRaw {
    let mut ops = String::with_capacity(2048);
    let mut refs: BTreeMap<String, usize> = BTreeMap::new();
    let x = geom.content_x(1);
    let w = geom.content_w();
    let cx = x + w * 0.5;

    let sym = cover_symbol_for_book(&req.book_code, req.is_portion);
    emit_scaled_symbol(&mut ops, &mut refs, sym_map, sym, cx - 22.0, geom.page_h_pt * 0.68, 44.0, false);

    // Filetes clásicos (`0.75 pt`, `0%` gris)
    let r1_y = geom.page_h_pt * 0.62;
    let r2_y = geom.page_h_pt * 0.43;
    ops.push_str(&format!(
        "q 0.75 w 0 G {:.2} {:.2} m {:.2} {:.2} l S {:.2} {:.2} m {:.2} {:.2} l S Q\n",
        x + w * 0.22, r1_y, x + w * 0.78, r1_y,
        x + w * 0.22, r2_y, x + w * 0.78, r2_y,
    ));

    let title_idx = pick_font_idx(&req.book_title, primary_font, fallback_font, fonts);
    let title_w = measure_text_width_pt(&req.book_title, 24.0, geom.is_rtl, fonts, title_idx, fallback_font).min(w);
    let title_x = x + (w - title_w) * 0.5;
    emit_line_with_fallback(
        fonts, primary_font, fallback_font, &req.book_title, geom.is_rtl, 24.0,
        title_x, w, geom.page_h_pt * 0.54, false, &mut ops, notdef_acc,
    );

    let sub = format_localized_digits_checked_for_lang(
        &req.range_subtitle,
        geom.script,
        geom.eastern_arabic_digits,
        &fonts[primary_font],
    );
    let sub_idx = pick_font_idx(&sub, primary_font, fallback_font, fonts);
    let sub_w = measure_text_width_pt(&sub, 11.5, geom.is_rtl, fonts, sub_idx, fallback_font).min(w);
    let sub_x = x + (w - sub_w) * 0.5;
    emit_line_with_fallback(
        fonts, primary_font, fallback_font, &sub, geom.is_rtl, 11.5,
        sub_x, w, geom.page_h_pt * 0.48, false, &mut ops, notdef_acc,
    );

    if req.is_portion && !req.portion_label.trim().is_empty() {
        let pl = format_localized_digits_checked_for_lang(
            req.portion_label.trim(),
            geom.script,
            geom.eastern_arabic_digits,
            &fonts[primary_font],
        );
        let pl_idx = pick_font_idx(&pl, primary_font, fallback_font, fonts);
        let pl_w = measure_text_width_pt(&pl, 10.0, geom.is_rtl, fonts, pl_idx, fallback_font)
            .min(w - 24.0);
        let box_w = (pl_w + 18.0).min(w - 8.0);
        let box_h = 18.0;
        let box_x = x + (w - box_w) * 0.5;
        let box_y = geom.page_h_pt * 0.35;
        ops.push_str(&format!(
            "q 0.75 w 0 G {:.2} {:.2} {:.2} {:.2} re S Q\n",
            box_x, box_y, box_w, box_h
        ));
        let txt_x = box_x + (box_w - pl_w) * 0.5;
        emit_line_with_fallback(
            fonts, primary_font, fallback_font, &pl, geom.is_rtl, 10.0,
            txt_x, box_w, box_y + 5.5, false, &mut ops, notdef_acc,
        );
    }

    // Portada muda (`D-C05`): ícono de casa + línea limpia de pertenencia, 0 palabras en español.
    let home_y = geom.bottom_margin_pt + 20.0;
    let home_x = if geom.is_rtl { x + w - 14.0 } else { x };
    emit_scaled_symbol(&mut ops, &mut refs, sym_map, "ico-home", home_x, home_y, 12.0, false);
    let (line_x1, line_x2) = if geom.is_rtl {
        (x + w * 0.25, home_x - 8.0)
    } else {
        (home_x + 18.0, x + w * 0.75)
    };
    if line_x2 > line_x1 + 24.0 {
        ops.push_str(&format!(
            "q 0.65 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
            line_x1, home_y + 1.0, line_x2, home_y + 1.0
        ));
    }

    let colophon = postmortem_dual_colophon_line();
    let colophon_txt = if count_unmapped_glyphs(colophon, primary_font, fallback_font, fonts) == 0 {
        Some(colophon)
    } else {
        let ascii_colophon = "ekovoz.github.io | archive.org/details/ekovoz | CC0";
        (count_unmapped_glyphs(ascii_colophon, primary_font, fallback_font, fonts) == 0)
            .then_some(ascii_colophon)
    };
    if let Some(txt) = colophon_txt {
        let c_idx = pick_font_idx(txt, primary_font, fallback_font, fonts);
        let c_w = measure_text_width_pt(txt, 6.5, false, fonts, c_idx, fallback_font).min(w);
        let c_x = x + (w - c_w) * 0.5;
        let c_y = (geom.bottom_margin_pt + 6.0).min(home_y - 11.0).max(4.0);
        emit_line_with_fallback(
            fonts, primary_font, fallback_font, txt, false, 6.5,
            c_x, w, c_y, false, &mut ops, notdef_acc,
        );
    }

    RenderedPageRaw {
        ops: ops.into_bytes(),
        xobj_refs: refs.into_iter().collect(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn build_toc_guarda_page_slice<'a>(
    req: &EvangeliosManualRequest<'a>,
    encounters: &[EncounterInput],
    pair_subs: &BTreeMap<String, u8>,
    spans: &[EncounterSpan],
    span_start_idx: usize,
    span_end_idx: usize,
    show_guarda: bool,
    two_cols: bool,
    row_h: f64,
    row_pt: f64,
    page_no: usize,
    geom: LayoutGeometry,
    fonts: &mut [ActiveFontSlot<'a>],
    primary_font: usize,
    fallback_font: Option<usize>,
    sym_map: &BTreeMap<String, (String, usize)>,
    notdef_acc: &mut usize,
) -> RenderedPageRaw {
    let mut ops = String::with_capacity(4096);
    let mut refs: BTreeMap<String, usize> = BTreeMap::new();
    let x = geom.content_x(page_no);
    let w = geom.content_w();
    let mut y = geom.y_top();

    let safe_g = resolve_script_safe_guarda(&req.guarda, geom.script, fonts, primary_font, fallback_font);
    let g_rtl = safe_g.is_rtl;
    let is_arab_book = matches!(geom.script, "Arab" | "Aran") || req.guarda.step_label.contains('؟');

    if show_guarda {
        let t_idx = pick_font_idx(&req.book_title, primary_font, fallback_font, fonts);
        let t_w = measure_text_width_pt(&req.book_title, 13.0, geom.is_rtl, fonts, t_idx, fallback_font).min(w);
        let t_x = x + (w - t_w) * 0.5;
        emit_line_with_fallback(
            fonts,
            primary_font,
            fallback_font,
            &req.book_title,
            geom.is_rtl,
            13.0,
            t_x,
            w,
            y - 12.0,
            false,
            &mut ops,
            notdef_acc,
        );
        let rule_cx = x + w * 0.5;
        ops.push_str(&format!(
            "q 0.6 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
            rule_cx - 22.0, y - 20.0, rule_cx + 22.0, y - 20.0
        ));
        y -= 30.0;
    }

    let slice_end = span_end_idx.min(spans.len());
    let slice_start = span_start_idx.min(slice_end);
    let sub_spans = &spans[slice_start..slice_end];
    let half = if two_cols { sub_spans.len().div_ceil(2).max(1) } else { sub_spans.len().max(1) };
    let col_w = if two_cols { (w - 16.0) * 0.5 } else { w };

    for (i, sp) in sub_spans.iter().enumerate() {
        let abs_idx = slice_start + i;
        let (col, row) = if two_cols {
            (if geom.is_rtl { 1 - (i / half) } else { i / half }, i % half)
        } else {
            (0, i)
        };
        let rx = x + (col as f64) * (col_w + 16.0);
        let ry = y - (row as f64) * row_h;

        let sym_id = encounters
            .get(abs_idx)
            .map(|e| e.symbol_id.as_str())
            .unwrap_or("sym-lamp-road");
        let w_mark = encounters.get(abs_idx).map_or_else(
            || String::new(),
            |e| {
                let sub = *pair_subs.get(&e.encounter_id).unwrap_or(&1);
                format!("{}·{}", e.annual_week, sub)
            },
        );
        let icon_x = if geom.is_rtl { rx + col_w - 10.0 } else { rx };
        emit_scaled_symbol(&mut ops, &mut refs, sym_map, sym_id, icon_x, ry - 1.5, 9.0, false);

        let left_raw = if w_mark.is_empty() {
            sp.range_label.clone()
        } else {
            format!("{}  {}", w_mark, sp.range_label)
        };
        let left_txt = format_localized_digits_checked_for_lang(
            &left_raw,
            geom.script,
            geom.eastern_arabic_digits,
            &fonts[primary_font],
        );
        let pg_raw = format!("{}–{}", sp.start_page, sp.end_page);
        let pg_txt = format_localized_digits_checked_for_lang(
            &pg_raw,
            geom.script,
            geom.eastern_arabic_digits,
            &fonts[primary_font],
        );
        let pg_idx = pick_font_idx(&pg_txt, primary_font, fallback_font, fonts);
        let pg_w = measure_text_width_pt(&pg_txt, row_pt, false, fonts, pg_idx, fallback_font)
            .min(col_w * 0.35);
        let pg_x = if geom.is_rtl { rx } else { rx + col_w - pg_w };
        emit_line_with_fallback(
            fonts,
            primary_font,
            fallback_font,
            &pg_txt,
            false,
            row_pt,
            pg_x,
            pg_w + 2.0,
            ry,
            false,
            &mut ops,
            notdef_acc,
        );

        let txt_x = if geom.is_rtl { rx + pg_w + 6.0 } else { rx + 13.0 };
        let txt_w = (col_w - 14.0 - pg_w - 6.0).max(36.0);
        emit_line_with_fallback(
            fonts,
            primary_font,
            fallback_font,
            &left_txt,
            geom.is_rtl,
            row_pt,
            txt_x,
            txt_w,
            ry,
            geom.is_rtl,
            &mut ops,
            notdef_acc,
        );
    }

    if show_guarda {
        let rows_used = if two_cols { half } else { sub_spans.len() };
        y -= (rows_used as f64) * row_h + 6.0;
        let top_rule_y = y.max(geom.y_min() + 56.0);
        ops.push_str(&format!(
            "q 0.75 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
            x, top_rule_y, x + w, top_rule_y
        ));

        y = top_rule_y - 16.0;
        let retell_x = if g_rtl { x + w - 14.0 } else { x };
        emit_scaled_symbol(&mut ops, &mut refs, sym_map, "ico-retell", retell_x, y - 1.0, 12.0, false);
        let step1_raw = format!("1 · {}", safe_g.retell);
        let step1 = format_localized_digits_checked_for_lang(
            &step1_raw,
            geom.script,
            geom.eastern_arabic_digits,
            &fonts[primary_font],
        );
        let step1_x = if g_rtl { x } else { x + 18.0 };
        emit_line_with_fallback(
            fonts,
            primary_font,
            fallback_font,
            &step1,
            g_rtl,
            10.0,
            step1_x,
            (w - 20.0).max(60.0),
            y,
            g_rtl,
            &mut ops,
            notdef_acc,
        );

        y -= 16.0;
        let step2_raw = "2 ·";
        let step2 = format_localized_digits_checked_for_lang(
            step2_raw,
            geom.script,
            geom.eastern_arabic_digits,
            &fonts[primary_font],
        );
        let step2_lead = 18.0;
        let step2_x = if g_rtl { x + w - 16.0 } else { x };
        emit_line_with_fallback(
            fonts,
            primary_font,
            fallback_font,
            &step2,
            g_rtl,
            9.0,
            step2_x,
            step2_lead,
            y,
            g_rtl,
            &mut ops,
            notdef_acc,
        );

        let mark_items = [
            ("mark-shine", safe_g.shine.as_str(), false),
            ("mark-question", safe_g.question.as_str(), is_arab_book),
            ("mark-step", safe_g.step.as_str(), geom.is_rtl),
        ];
        let usable_w = (w - step2_lead).max(120.0);
        let col_step_w = (usable_w / 3.0).max(40.0);
        let base_col_x = if g_rtl { x } else { x + step2_lead };
        let mut max_label_lines = 1usize;
        for (mi, (sym_id, label, mirror)) in mark_items.iter().enumerate() {
            let col_idx = if g_rtl { 2 - mi } else { mi };
            let col_x = base_col_x + (col_idx as f64) * col_step_w;
            let sym_mx = col_x + (col_step_w - 11.0) * 0.5;
            emit_scaled_symbol(&mut ops, &mut refs, sym_map, sym_id, sym_mx, y - 3.0, 11.0, *mirror);

            let lbl_idx = pick_font_idx(label, primary_font, fallback_font, fonts);
            let label_script = detect_script_uax24(label);
            let wrapped = crate::evangelios_v2::layout::wrap_paragraph(
                label,
                label_script,
                g_rtl,
                &fonts[lbl_idx],
                8.5,
                (col_step_w - 8.0).max(36.0),
            );
            let lines_to_draw = if wrapped.is_empty() {
                vec![label.to_string()]
            } else {
                wrapped.into_iter().take(2).collect()
            };
            max_label_lines = max_label_lines.max(lines_to_draw.len());
            for (li, line) in lines_to_draw.iter().enumerate() {
                let lw_idx = pick_font_idx(line, primary_font, fallback_font, fonts);
                let line_w = measure_text_width_pt(line, 8.5, g_rtl, fonts, lw_idx, fallback_font)
                    .min(col_step_w - 4.0);
                let txt_mx = col_x + (col_step_w - line_w) * 0.5;
                emit_line_with_fallback(
                    fonts,
                    primary_font,
                    fallback_font,
                    line,
                    g_rtl,
                    8.5,
                    txt_mx,
                    (col_step_w - 4.0).max(32.0),
                    y - 14.0 - (li as f64) * 10.0,
                    false,
                    &mut ops,
                    notdef_acc,
                );
            }
        }
        let bot_rule_y = (y - 14.0 - (max_label_lines as f64) * 10.0).max(geom.y_min() + 4.0);
        ops.push_str(&format!(
            "q 0.75 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
            x, bot_rule_y, x + w, bot_rule_y
        ));
    }

    emit_centered_folio(&mut fonts[..], primary_font, fallback_font, page_no, geom, &mut ops, notdef_acc);

    RenderedPageRaw {
        ops: ops.into_bytes(),
        xobj_refs: refs.into_iter().collect(),
    }
}
