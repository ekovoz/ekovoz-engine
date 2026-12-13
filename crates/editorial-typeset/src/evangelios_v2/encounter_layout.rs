//! Planificador intra-encuentro y control de viudas/huérfanas `D31` para Evangelios V2 (`D-L02`, `H136`, `H149`).
//!
//! Extraído de `plan.rs` para mantener cohesión LCOM4: emite bloques `EncounterHeader`, `EchoBlock`,
//! `DropCap` (con degradación elegante a `ChapterBadge` 1L + re-wrap exacto), `AnchorRule`, `ProseLine`
//! y `ClosingMarks` garantizando `0` páginas sin prosa intermedia (`SoloHeadWithoutProse == 0`).

use crate::evangelios_v2::layout::{
    ActiveFontSlot, EncounterInput, LayoutGeometry, pick_font_idx, wrap_paragraph,
};
use crate::evangelios_v2::plan::{PlanBlock, SidePagePlan};
use crate::evangelios_v2::prose_runs::{
    build_continuous_prose_paragraphs_for_lang, rewrap_degraded_badge_paragraph,
};
use crate::evangelios_v2::script_and_sea::{
    active_marks_mode, format_localized_digits_checked_for_lang, supports_drop_cap,
};

pub(crate) const CLOSING_MARKS_RESERVE_PT: f64 = 30.0;

pub fn plan_encounter_side<'a>(
    enc: &EncounterInput,
    book_title: &str,
    pair_sub: u8,
    geom: LayoutGeometry,
    fonts: &[ActiveFontSlot<'a>],
    primary_font: usize,
    fallback_font: Option<usize>,
) -> Vec<SidePagePlan> {
    let mut pages: Vec<SidePagePlan> = Vec::new();
    let mut blocks: Vec<PlanBlock> = Vec::with_capacity(32);
    let w = geom.content_w();
    let mut y = geom.y_top();

    let sub_ord = if pair_sub == 2 { 2 } else { 1 };
    let marker_raw = format!("{}·{}", enc.annual_week, sub_ord);
    let trimmed_book = book_title.trim();
    let trimmed_range = enc.range_label.trim();
    let title_raw = if !trimmed_book.is_empty() && !trimmed_range.starts_with(trimmed_book) {
        format!("{trimmed_book} {trimmed_range}")
    } else {
        trimmed_range.to_string()
    };
    let title_label = format_localized_digits_checked_for_lang(
        &title_raw,
        geom.script,
        geom.eastern_arabic_digits,
        &fonts[primary_font],
    );
    let marker_label = format_localized_digits_checked_for_lang(
        &marker_raw,
        geom.script,
        geom.eastern_arabic_digits,
        &fonts[primary_font],
    );
    let num_marker = format!("{title_label}  ·  {marker_label}");

    blocks.push(PlanBlock::EncounterHeader {
        symbol_id: enc.symbol_id.clone(),
        station: enc.station,
        title_label,
        marker_label,
        y_top: y,
    });
    y -= 36.0;

    let paragraphs = build_continuous_prose_paragraphs_for_lang(
        &enc.verses,
        geom.script,
        geom.eastern_arabic_digits,
        geom.is_rtl,
        supports_drop_cap(geom.script),
        fonts,
        primary_font,
        fallback_font,
        geom.font_pt,
        w,
    );

    if !enc.echo_text.trim().is_empty() {
        let header_line = if enc.echo_label.trim().is_empty() {
            None
        } else {
            Some(format_localized_digits_checked_for_lang(
                enc.echo_label.trim(),
                geom.script,
                geom.eastern_arabic_digits,
                &fonts[primary_font],
            ))
        };
        let echo_body = format_localized_digits_checked_for_lang(
            enc.echo_text.trim(),
            geom.script,
            geom.eastern_arabic_digits,
            &fonts[primary_font],
        );
        let idx = pick_font_idx(&echo_body, primary_font, fallback_font, fonts);
        let echo_pt = geom.font_pt * 0.88;
        let echo_lines = wrap_paragraph(
            &echo_body,
            geom.script,
            geom.is_rtl,
            &fonts[idx],
            echo_pt,
            (w - 14.0).max(60.0),
        );
        if !echo_lines.is_empty() {
            let p0_min_reserve = paragraphs.first().map_or(0.0, |p0| {
                let il = if p0.lines.len() <= 5 { p0.lines.len() } else { 3 };
                let lines_req = if p0.chap_drop.is_some() && supports_drop_cap(geom.script) {
                    il.max(2)
                } else {
                    il.max(1)
                };
                (lines_req as f64) * geom.leading_pt + if p0.is_anchor_block { 17.0 } else { 0.0 }
            });
            let header_rows = usize::from(header_line.is_some());
            let total_rows = header_rows + echo_lines.len();
            let echo_lead_std = geom.leading_pt * 0.90;
            let y_after_std = y - (total_rows as f64) * echo_lead_std - 10.0;
            let compact = y_after_std - p0_min_reserve < geom.y_min();
            let echo_lead = if compact { geom.leading_pt * 0.78 } else { echo_lead_std };
            let after_pad = if compact { 5.0 } else { 10.0 };
            let bar_top = y + 6.0;
            let text_y_start = y;
            y -= (total_rows as f64) * echo_lead;
            let bar_bot = y - 3.0;
            blocks.push(PlanBlock::EchoBlock {
                header_line,
                lines: echo_lines,
                bar_top,
                bar_bot,
                text_y_start,
                lead_pt: echo_lead,
                font_pt: echo_pt,
            });
            y -= after_pad;
        }
    }

    let line_h = geom.leading_pt;
    let marks_mode = active_marks_mode(geom.script);
    let mut cur_has_prose = false;

    let flush = |pages: &mut Vec<SidePagePlan>,
                 blocks: &mut Vec<PlanBlock>,
                 has_prose: &mut bool,
                 y_cur: &mut f64| {
        if !*has_prose {
            return;
        }
        pages.push(SidePagePlan {
            blocks: core::mem::take(blocks),
            has_prose: true,
            num_marker: num_marker.clone(),
        });
        *has_prose = false;
        *y_cur = geom.y_top();
    };

    let p_len = paragraphs.len();
    for (p_idx, para) in paragraphs.iter().enumerate() {
        let is_last_para = p_idx + 1 == p_len;
        let mut has_drop = para.chap_drop.is_some() && supports_drop_cap(geom.script);
        let mut has_badge = para.chap_badge.is_some();
        let mut degraded_to_badge = false;

        let total_l_init = para.lines.len();
        let intro_lines = if total_l_init <= 5 { total_l_init } else { 3 };
        let top_anchor_pad = if para.is_anchor_block { 8.0 } else { 0.0 };
        let bot_anchor_pad = if para.is_anchor_block { 9.0 } else { 0.0 };
        let tail_pad = if is_last_para && total_l_init <= 5 {
            bot_anchor_pad + CLOSING_MARKS_RESERVE_PT
        } else if total_l_init <= 5 {
            bot_anchor_pad
        } else {
            0.0
        };
        let min_h = top_anchor_pad + (intro_lines as f64) * line_h + tail_pad;

        if cur_has_prose && y - min_h < geom.y_min() {
            flush(&mut pages, &mut blocks, &mut cur_has_prose, &mut y);
        }

        let badge_tail_pad = if total_l_init == 1 {
            bot_anchor_pad + if is_last_para { CLOSING_MARKS_RESERVE_PT } else { 0.0 }
        } else {
            0.0
        };
        let drop_tail_pad = if total_l_init <= 2 {
            bot_anchor_pad + if is_last_para { CLOSING_MARKS_RESERVE_PT } else { 0.0 }
        } else {
            0.0
        };
        let drop_y_ok = y - line_h * 1.35 >= geom.y_min()
            && y - line_h * 2.0 - top_anchor_pad - drop_tail_pad >= geom.y_min();
        if has_drop && !drop_y_ok {
            if y - line_h - top_anchor_pad - badge_tail_pad >= geom.y_min() {
                // D-F05 height-aware + H149: degradar capitular 2L a insignia 1L y re-empaquetar líneas 1..N con hang_punct intacto.
                has_drop = false;
                has_badge = true;
                degraded_to_badge = true;
            } else if cur_has_prose {
                flush(&mut pages, &mut blocks, &mut cur_has_prose, &mut y);
            }
        } else if has_badge
            && cur_has_prose
            && y - line_h - top_anchor_pad - badge_tail_pad < geom.y_min()
        {
            flush(&mut pages, &mut blocks, &mut cur_has_prose, &mut y);
        }

        let rewrapped_lines = if degraded_to_badge {
            Some(rewrap_degraded_badge_paragraph(
                para,
                geom.script,
                geom.is_rtl,
                fonts,
                primary_font,
                fallback_font,
                geom.font_pt,
                w,
            ))
        } else {
            None
        };
        let active_lines = rewrapped_lines.as_deref().unwrap_or(&para.lines);
        let total_l = active_lines.len();

        if para.is_anchor_block {
            y -= 4.0;
            blocks.push(PlanBlock::AnchorRule { y_pt: y });
            y -= 4.0;
        }

        let mut cap_page_idx: Option<usize> = None;
        if let Some(ch) = para.chap_drop
            && has_drop
        {
            cap_page_idx = Some(pages.len());
            blocks.push(PlanBlock::DropCap {
                chapter: ch,
                y_baseline: y - line_h * 1.35,
                font_pt: geom.font_pt * 2.05,
                hang_punct: para.hang_punct,
                starts_at_verse_1: para.starts_at_verse_1,
            });
        } else if let Some(ch) = para.chap_drop.or(para.chap_badge)
            && has_badge
        {
            cap_page_idx = Some(pages.len());
            blocks.push(PlanBlock::ChapterBadge {
                chapter: ch,
                y_baseline: y - line_h,
                font_pt: geom.font_pt * 0.95,
                starts_at_verse_1: para.starts_at_verse_1,
            });
        }

        for (li, segs) in active_lines.iter().enumerate() {
            let rem_after = total_l - li;
            let end_pad = bot_anchor_pad + if is_last_para { CLOSING_MARKS_RESERVE_PT } else { 0.0 };
            let lookahead_orphan_widow_fail = ((rem_after == 2 && total_l >= 4 && li >= 2)
                || (rem_after == 3 && total_l >= 6 && li >= 3))
                && (y - (rem_after as f64) * line_h - end_pad < geom.y_min());
            let line_pad = if rem_after == 1 { end_pad } else { 0.0 };
            let line_overflow = y - line_h - line_pad < geom.y_min();
            if (lookahead_orphan_widow_fail || line_overflow) && cur_has_prose {
                flush(&mut pages, &mut blocks, &mut cur_has_prose, &mut y);
            }

            let on_cap_page = cap_page_idx == Some(pages.len());
            let indent_top = on_cap_page && ((has_drop && li < 2) || (has_badge && li == 0));
            let (x_off, lw) = if indent_top {
                if geom.is_rtl {
                    (0.0, (w - 26.0).max(80.0))
                } else {
                    (26.0, (w - 26.0).max(80.0))
                }
            } else {
                (0.0, w)
            };
            y -= line_h;
            let line_segs = segs.clone();
            let has_anchor = line_segs.iter().any(|s| s.is_anchor && !s.is_sup);
            blocks.push(PlanBlock::ProseLine {
                segments: line_segs,
                x_off,
                width_pt: lw,
                y_pt: y,
                has_anchor,
            });
            cur_has_prose = true;
        }
        if para.is_anchor_block {
            y -= 5.0;
            blocks.push(PlanBlock::AnchorRule { y_pt: y });
            y -= 4.0;
        } else {
            y -= 5.0;
        }
    }

    // Marcas de cierre `★ · ? · →` siempre acompañadas de prosa en la misma página (`soloClosing = 0`, `D31`).
    let closing_y = (y - 22.0).max(geom.y_min() + 2.0);
    blocks.push(PlanBlock::ClosingMarks {
        y_pt: closing_y,
        marks_mode,
    });
    pages.push(SidePagePlan {
        blocks,
        has_prose: cur_has_prose,
        num_marker,
    });
    pages
}
