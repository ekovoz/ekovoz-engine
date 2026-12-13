//! Maquetador puro por encuentro para Evangelios V2 (`SLICE-EVA-V2-05`).
//! Reutiliza `rustybuzz` (`streaming_pdf_shaping.rs`) y `Knuth-Plass` (`uax29_kinsoku_and_knuth_plass.rs`).
//! Invariantes: tinta binaria `#000000` (`0%` gris), `0` *faux-italic*, arranque en página impar,
//! reverso limpio `notes-back`, *drop-cap* `2L` solo en `Latn/Cyrl/Grek`, `3` candados `keep-with-next`
//! y *lockstep* diglósico (`Par|Impar`).

use crate::evangelios_v2::plan::PlanBlock;
use crate::evangelios_v2::prose_runs::{emit_prose_line_segments, measure_text_width_pt};
use crate::evangelios_v2::script_and_sea::{
    ActiveMarksMode, active_marks_mode, format_localized_digits_checked_for_lang, segment_sea_syllables,
};
use crate::streaming_pdf_shaping::{StreamingFontSubsetState, shape_bidi_line_core_with_f2_tag};
use crate::uax29_kinsoku_and_knuth_plass::{
    compute_knuth_plass_line_breaks_shaper_pt, tokenize_uax29_akshara_and_kinsoku,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct EncounterVerseInput {
    pub chapter: u16,
    pub verse: u16,
    pub text: String,
    pub is_anchor: bool,
}

#[derive(Debug, Clone)]
pub struct EncounterInput {
    pub encounter_id: String,
    pub book: String,
    pub encounter_in_book: u16,
    pub station: u8,
    pub annual_week: u16,
    pub annual_primary: bool,
    pub pair_sub: Option<u8>,
    pub symbol_id: String,
    pub range_label: String,
    pub echo_label: String,
    pub echo_text: String,
    pub verses: Vec<EncounterVerseInput>,
}

pub struct ActiveFontSlot<'a> {
    pub tag: &'static str,
    pub raw_bytes: &'a [u8],
    pub ttf: ttf_parser::Face<'a>,
    pub rb: rustybuzz::Face<'a>,
    pub subset: StreamingFontSubsetState,
    pub ps_name: String,
    pub dw: u16,
}

impl<'a> ActiveFontSlot<'a> {
    pub fn from_bytes(tag: &'static str, ps_name: &str, bytes: &'a [u8]) -> Result<Self, String> {
        let ttf = ttf_parser::Face::parse(bytes, 0)
            .map_err(|e| format!("Fuente TTF inválida ({ps_name}): {e:?}"))?;
        let rb = rustybuzz::Face::from_slice(bytes, 0)
            .ok_or_else(|| format!("No se pudo abrir fuente en rustybuzz ({ps_name})"))?;
        let subset = StreamingFontSubsetState::new(&ttf);
        let upem = ttf.units_per_em().max(1) as f64;
        let dw = ttf
            .glyph_hor_advance(ttf_parser::GlyphId(0))
            .map(|a| ((a as f64) * 1000.0 / upem).round() as u16)
            .unwrap_or(500);
        Ok(Self {
            tag,
            raw_bytes: bytes,
            ttf,
            rb,
            subset,
            ps_name: ps_name.to_string(),
            dw,
        })
    }

    pub fn covers_printable(&self, text: &str) -> bool {
        text.chars().all(|ch| {
            if ch.is_whitespace() || matches!(ch as u32, 0x200B..=0x200F | 0x061C | 0xFEFF) {
                return true;
            }
            self.ttf.glyph_index(ch).is_some_and(|g| g.0 != 0)
        })
    }

    pub fn count_missing(&self, text: &str) -> usize {
        text.chars()
            .filter(|&ch| {
                !ch.is_whitespace()
                    && !matches!(ch as u32, 0x200B..=0x200F | 0x061C | 0xFEFF)
                    && self.ttf.glyph_index(ch).is_none_or(|g| g.0 == 0)
            })
            .count()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LayoutGeometry {
    pub page_w_pt: f64,
    pub page_h_pt: f64,
    pub inner_margin_pt: f64,
    pub outer_margin_pt: f64,
    pub top_margin_pt: f64,
    pub bottom_margin_pt: f64,
    pub diglossic_bottom_air_pt: f64,
    pub font_pt: f64,
    pub leading_pt: f64,
    pub binding_is_rtl: bool,
    pub is_rtl: bool,
    pub script: &'static str,
    pub eastern_arabic_digits: bool,
}

impl LayoutGeometry {
    pub fn content_x(&self, page_1based: usize) -> f64 {
        let is_odd = page_1based % 2 == 1;
        let inner_on_left = if self.binding_is_rtl { !is_odd } else { is_odd };
        if inner_on_left {
            self.inner_margin_pt
        } else {
            self.outer_margin_pt
        }
    }

    pub fn content_w(&self) -> f64 {
        (self.page_w_pt - self.inner_margin_pt - self.outer_margin_pt).max(120.0)
    }

    pub fn y_top(&self) -> f64 {
        self.page_h_pt - self.top_margin_pt
    }

    pub fn y_min(&self) -> f64 {
        self.bottom_margin_pt + self.diglossic_bottom_air_pt
    }

    /// Configura geometría para el lado vehicular en diglosia reservando `>= 36%` de aire limpio (`D32` / `D-N02`)
    /// manteniendo `bottom_margin_pt` idéntico al lado materno para alinear folios en el pliego.
    pub fn for_vehicular_side(
        self,
        script: &'static str,
        is_rtl: bool,
        eastern_arabic_digits: bool,
    ) -> Self {
        let full_usable_h = (self.y_top() - self.bottom_margin_pt).max(1.0);
        Self {
            diglossic_bottom_air_pt: full_usable_h * 0.36,
            is_rtl,
            script,
            eastern_arabic_digits,
            ..self
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderedPageRaw {
    pub ops: Vec<u8>,
    pub xobj_refs: Vec<(String, usize)>,
}

pub const RAGGED_RIGHT: bool = true;

pub fn pick_font_idx<'a>(
    text: &str,
    primary: usize,
    fallback: Option<usize>,
    fonts: &[ActiveFontSlot<'a>],
) -> usize {
    if fonts[primary].covers_printable(text) {
        return primary;
    }
    if let Some(fb) = fallback
        && fonts[fb].covers_printable(text)
    {
        return fb;
    }
    primary
}

pub fn count_unmapped_glyphs<'a>(
    text: &str,
    primary: usize,
    fallback: Option<usize>,
    fonts: &[ActiveFontSlot<'a>],
) -> usize {
    text.chars()
        .filter(|&ch| {
            if ch.is_whitespace() || matches!(ch as u32, 0x200B..=0x200F | 0x061C | 0xFEFF) {
                return false;
            }
            let in_p = fonts[primary].ttf.glyph_index(ch).is_some_and(|g| g.0 != 0);
            let in_f = fallback.is_some_and(|fb| fonts[fb].ttf.glyph_index(ch).is_some_and(|g| g.0 != 0));
            !in_p && !in_f
        })
        .count()
}

pub fn emit_line_with_fallback<'a>(
    fonts: &mut [ActiveFontSlot<'a>],
    primary_idx: usize,
    fallback_idx: Option<usize>,
    text: &str,
    is_rtl: bool,
    font_pt: f64,
    x: f64,
    w: f64,
    y: f64,
    align_rtl_right: bool,
    out: &mut String,
    notdef_acc: &mut usize,
) {
    *notdef_acc += count_unmapped_glyphs(text, primary_idx, fallback_idx, fonts);
    match fallback_idx {
        Some(fb) if fb != primary_idx => {
            if primary_idx < fb {
                let (left, right) = fonts.split_at_mut(fb);
                let p = &mut left[primary_idx];
                let f2 = &mut right[0];
                shape_bidi_line_core_with_f2_tag(
                    p.tag,
                    f2.tag,
                    &p.rb,
                    &p.ttf,
                    &mut p.subset,
                    Some((&f2.rb, &f2.ttf, &mut f2.subset)),
                    None,
                    text,
                    is_rtl,
                    font_pt,
                    x,
                    w,
                    y,
                    align_rtl_right,
                    !RAGGED_RIGHT,
                    0.0,
                    out,
                );
            } else {
                let (left, right) = fonts.split_at_mut(primary_idx);
                let p = &mut right[0];
                let f2 = &mut left[fb];
                shape_bidi_line_core_with_f2_tag(
                    p.tag,
                    f2.tag,
                    &p.rb,
                    &p.ttf,
                    &mut p.subset,
                    Some((&f2.rb, &f2.ttf, &mut f2.subset)),
                    None,
                    text,
                    is_rtl,
                    font_pt,
                    x,
                    w,
                    y,
                    align_rtl_right,
                    !RAGGED_RIGHT,
                    0.0,
                    out,
                );
            }
        }
        _ => {
            let slot = &mut fonts[primary_idx];
            shape_bidi_line_core_with_f2_tag(
                slot.tag,
                "F2",
                &slot.rb,
                &slot.ttf,
                &mut slot.subset,
                None,
                None,
                text,
                is_rtl,
                font_pt,
                x,
                w,
                y,
                align_rtl_right,
                !RAGGED_RIGHT,
                0.0,
                out,
            );
        }
    }
}

pub fn wrap_paragraph<'a>(
    text: &str,
    script: &str,
    is_rtl: bool,
    slot: &ActiveFontSlot<'a>,
    font_pt: f64,
    max_w_pt: f64,
) -> Vec<String> {
    let units: Vec<(String, bool)> =
        if matches!(script, "Mymr" | "Thai" | "Laoo") {
            segment_sea_syllables(text, script)
                .into_iter()
                .map(|s| (s, false))
                .collect()
        } else {
            tokenize_uax29_akshara_and_kinsoku(text)
        };
    let upem = slot.ttf.units_per_em().max(1) as f64;
    compute_knuth_plass_line_breaks_shaper_pt(&units, &slot.rb, upem, font_pt, is_rtl, max_w_pt, 0.0)
        .into_iter()
        .map(|l| l.text)
        .filter(|s| !s.trim().is_empty())
        .collect()
}

pub fn emit_scaled_symbol(
    ops: &mut String,
    refs: &mut BTreeMap<String, usize>,
    sym_map: &BTreeMap<String, (String, usize)>,
    sym_id: &str,
    x_pt: f64,
    y_bottom_pt: f64,
    size_pt: f64,
    mirror_x: bool,
) {
    if let Some((pdf_name, xobj_idx)) = sym_map.get(sym_id) {
        refs.entry(pdf_name.clone()).or_insert(*xobj_idx);
        let scale = size_pt / 24.0;
        if mirror_x {
            ops.push_str(&format!(
                "q {:.4} 0 0 {:.4} {:.2} {:.2} cm /{} Do Q\n",
                -scale,
                scale,
                x_pt + size_pt,
                y_bottom_pt,
                pdf_name
            ));
        } else {
            ops.push_str(&format!(
                "q {:.4} 0 0 {:.4} {:.2} {:.2} cm /{} Do Q\n",
                scale, scale, x_pt, y_bottom_pt, pdf_name
            ));
        }
    }
}

fn draw_station_compass(ops: &mut String, x_pt: f64, y_mid_pt: f64, station: u8, rtl: bool) {
    let step = 9.0_f64;
    ops.push_str("q 0.8 w 0 G\n");
    ops.push_str(&format!(
        "{:.2} {:.2} m {:.2} {:.2} l S\n",
        x_pt,
        y_mid_pt,
        x_pt + step * 3.0,
        y_mid_pt
    ));
    for s in 1..=4u8 {
        let idx = if rtl { 4 - s } else { s - 1 };
        let cx = x_pt + (idx as f64) * step;
        let r = if s == station { 2.7 } else { 2.1 };
        let k = r * 0.552_284_75;
        ops.push_str(if s == station { "0 g " } else { "1 g " });
        ops.push_str(&format!(
            "{:.2} {:.2} m {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c h {}\n",
            cx + r, y_mid_pt,
            cx + r, y_mid_pt + k, cx + k, y_mid_pt + r, cx, y_mid_pt + r,
            cx - k, y_mid_pt + r, cx - r, y_mid_pt + k, cx - r, y_mid_pt,
            cx - r, y_mid_pt - k, cx - k, y_mid_pt - r, cx, y_mid_pt - r,
            cx + k, y_mid_pt - r, cx + r, y_mid_pt - k, cx + r, y_mid_pt,
            if s == station { "f" } else { "B" }
        ));
    }
    ops.push_str("Q\n");
}



pub fn emit_centered_folio<'a>(
    fonts: &mut [ActiveFontSlot<'a>],
    primary_font: usize,
    fallback_font: Option<usize>,
    page_no: usize,
    geom: LayoutGeometry,
    out: &mut String,
    notdef_acc: &mut usize,
) {
    let raw = format!("{}", page_no);
    let p_str = format_localized_digits_checked_for_lang(
        &raw,
        geom.script,
        geom.eastern_arabic_digits,
        &fonts[primary_font],
    );
    let w_txt = measure_text_width_pt(&p_str, 9.0, false, fonts, primary_font, fallback_font);
    let px = geom.content_x(page_no);
    let cx = px + ((geom.content_w() - w_txt) * 0.5).max(0.0);
    emit_line_with_fallback(
        fonts,
        primary_font,
        fallback_font,
        &p_str,
        false,
        9.0,
        cx,
        (w_txt + 8.0).min(geom.content_w()),
        geom.bottom_margin_pt - 18.0,
        false,
        out,
        notdef_acc,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn emit_encounter_body_page<'a>(
    blocks: &[PlanBlock],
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

    for blk in blocks {
        match blk {
            PlanBlock::EncounterHeader {
                symbol_id,
                station,
                title_label,
                marker_label,
                y_top,
            } => {
                let sym_x = if geom.is_rtl { x + w - 20.0 } else { x };
                emit_scaled_symbol(&mut ops, &mut refs, sym_map, symbol_id, sym_x, *y_top - 22.0, 20.0, false);

                let m_idx = pick_font_idx(marker_label, primary_font, fallback_font, fonts);
                let marker_pt = 9.5_f64.min(geom.font_pt * 0.85);
                let m_w = measure_text_width_pt(marker_label, marker_pt, false, fonts, m_idx, fallback_font)
                    .min(w * 0.28);
                let m_x = if geom.is_rtl { x } else { x + w - m_w };
                emit_line_with_fallback(
                    fonts,
                    primary_font,
                    fallback_font,
                    marker_label,
                    false,
                    marker_pt,
                    m_x,
                    m_w + 2.0,
                    *y_top - 10.5,
                    false,
                    &mut ops,
                    notdef_acc,
                );

                let title_pt = geom.font_pt;
                let title_w = (w - 26.0 - m_w - 8.0).max(60.0);
                let title_x = if geom.is_rtl { m_x + m_w + 8.0 } else { x + 26.0 };
                emit_line_with_fallback(
                    fonts,
                    primary_font,
                    fallback_font,
                    title_label,
                    geom.is_rtl,
                    title_pt,
                    title_x,
                    title_w,
                    *y_top - 10.5,
                    geom.is_rtl,
                    &mut ops,
                    notdef_acc,
                );

                let compass_x = if geom.is_rtl { sym_x - 36.0 } else { x + 26.0 };
                draw_station_compass(&mut ops, compass_x, *y_top - 20.0, *station, geom.is_rtl);

                let rule_y = *y_top - 28.0;
                ops.push_str(&format!(
                    "q 0.6 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
                    x, rule_y, x + w, rule_y
                ));
            }
            PlanBlock::EchoBlock {
                header_line,
                lines,
                bar_top,
                bar_bot,
                text_y_start,
                lead_pt,
                font_pt,
            } => {
                let text_x = if geom.is_rtl { x } else { x + 8.0 };
                let mut ey = *text_y_start;
                if let Some(hdr) = header_line {
                    ey -= *lead_pt;
                    emit_line_with_fallback(
                        fonts,
                        primary_font,
                        fallback_font,
                        hdr,
                        geom.is_rtl,
                        *font_pt * 0.94,
                        text_x,
                        w - 10.0,
                        ey,
                        geom.is_rtl,
                        &mut ops,
                        notdef_acc,
                    );
                }
                for ln in lines {
                    ey -= *lead_pt;
                    emit_line_with_fallback(
                        fonts,
                        primary_font,
                        fallback_font,
                        ln,
                        geom.is_rtl,
                        *font_pt,
                        text_x,
                        w - 10.0,
                        ey,
                        geom.is_rtl,
                        &mut ops,
                        notdef_acc,
                    );
                }
                let bar_x = if geom.is_rtl { x + w - 1.5 } else { x + 1.5 };
                ops.push_str(&format!(
                    "q 1.5 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
                    bar_x, *bar_top, bar_x, *bar_bot
                ));
            }
            PlanBlock::DropCap {
                chapter,
                y_baseline,
                font_pt,
                hang_punct,
                ..
            } => {
                let drop_raw = format!("{chapter}");
                let drop_str = format_localized_digits_checked_for_lang(
                    &drop_raw,
                    geom.script,
                    geom.eastern_arabic_digits,
                    &fonts[primary_font],
                );
                let drop_x = if geom.is_rtl { x + w - 22.0 } else { x };
                if let Some(hp) = hang_punct {
                    let hp_s = hp.to_string();
                    let hx = if geom.is_rtl { drop_x + 24.0 } else { drop_x - 8.5 };
                    emit_line_with_fallback(
                        fonts,
                        primary_font,
                        fallback_font,
                        &hp_s,
                        false,
                        geom.font_pt * 1.15,
                        hx.max(4.0),
                        10.0,
                        *y_baseline + geom.leading_pt * 0.45,
                        false,
                        &mut ops,
                        notdef_acc,
                    );
                }
                emit_line_with_fallback(
                    fonts,
                    primary_font,
                    fallback_font,
                    &drop_str,
                    false,
                    *font_pt,
                    drop_x,
                    24.0,
                    *y_baseline,
                    geom.is_rtl,
                    &mut ops,
                    notdef_acc,
                );
            }
            PlanBlock::ChapterBadge {
                chapter,
                y_baseline,
                font_pt,
                ..
            } => {
                let raw = format!("{chapter}");
                let ch_str = format_localized_digits_checked_for_lang(
                    &raw,
                    geom.script,
                    geom.eastern_arabic_digits,
                    &fonts[primary_font],
                );
                let bx = if geom.is_rtl { x + w - 20.0 } else { x };
                let by = *y_baseline - 3.5;
                ops.push_str(&format!(
                    "q 0.75 w 0 G {:.2} {:.2} 19.0 16.0 re S Q\n",
                    bx, by
                ));
                let tw = measure_text_width_pt(&ch_str, *font_pt, false, fonts, primary_font, fallback_font);
                let tx = bx + ((19.0 - tw) * 0.5).max(1.5);
                emit_line_with_fallback(
                    fonts,
                    primary_font,
                    fallback_font,
                    &ch_str,
                    false,
                    *font_pt,
                    tx,
                    17.0,
                    *y_baseline,
                    false,
                    &mut ops,
                    notdef_acc,
                );
            }
            PlanBlock::AnchorRule { y_pt } => {
                // Doble filete sólido 0.75 pt (piso MTF 4.ª fotocopia, cero colisión con diacríticos, ARB-EVA-38)
                ops.push_str(&format!(
                    "q 0.75 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
                    x, *y_pt, x + w, *y_pt
                ));
            }
            PlanBlock::ProseLine {
                segments,
                x_off,
                width_pt,
                y_pt,
                ..
            } => {
                emit_prose_line_segments(
                    segments,
                    geom.is_rtl,
                    geom.font_pt,
                    x + *x_off,
                    *width_pt,
                    *y_pt,
                    fonts,
                    primary_font,
                    fallback_font,
                    &mut ops,
                    notdef_acc,
                );
            }
            PlanBlock::ClosingMarks { y_pt, marks_mode } => {
                let cx = x + w * 0.5;
                let rule_y = *y_pt + 20.0;
                ops.push_str(&format!(
                    "q 0.6 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
                    cx - 24.0, rule_y, cx + 24.0, rule_y
                ));
                let mirror = marks_mode.is_rtl();
                let (m0, m1, m2) = if mirror {
                    ("mark-step", "mark-question", "mark-shine")
                } else {
                    ("mark-shine", "mark-question", "mark-step")
                };
                let start_mx = x + (w - 74.0) * 0.5;
                emit_scaled_symbol(
                    &mut ops,
                    &mut refs,
                    sym_map,
                    m0,
                    start_mx,
                    *y_pt,
                    14.0,
                    mirror && m0 == "mark-step",
                );
                let q_mirror = matches!(marks_mode, ActiveMarksMode::ArabicRtl);
                emit_scaled_symbol(&mut ops, &mut refs, sym_map, m1, start_mx + 30.0, *y_pt, 14.0, q_mirror);
                emit_scaled_symbol(&mut ops, &mut refs, sym_map, m2, start_mx + 60.0, *y_pt, 14.0, false);
            }
        }
    }

    emit_centered_folio(fonts, primary_font, fallback_font, page_no, geom, &mut ops, notdef_acc);
    RenderedPageRaw {
        ops: ops.into_bytes(),
        xobj_refs: refs.into_iter().collect(),
    }
}

pub fn emit_padding_blank_page<'a>(
    page_no: usize,
    geom: LayoutGeometry,
    fonts: &mut [ActiveFontSlot<'a>],
    primary_font: usize,
    fallback_font: Option<usize>,
    notdef_acc: &mut usize,
) -> RenderedPageRaw {
    let mut ops = String::with_capacity(256);
    emit_centered_folio(fonts, primary_font, fallback_font, page_no, geom, &mut ops, notdef_acc);
    RenderedPageRaw {
        ops: ops.into_bytes(),
        xobj_refs: Vec::new(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn emit_notes_back_page<'a>(
    num_marker: &str,
    page_no: usize,
    geom: LayoutGeometry,
    fonts: &mut [ActiveFontSlot<'a>],
    primary_font: usize,
    fallback_font: Option<usize>,
    sym_map: &BTreeMap<String, (String, usize)>,
    notdef_acc: &mut usize,
) -> RenderedPageRaw {
    let bx = geom.content_x(page_no);
    let w = geom.content_w();
    let top = geom.y_top();
    let mut back_ops = String::new();
    let mut back_refs: BTreeMap<String, usize> = BTreeMap::new();
    let marks_mode = active_marks_mode(geom.script);
    let mirror = marks_mode.is_rtl();
    let q_mirror = matches!(marks_mode, ActiveMarksMode::ArabicRtl);

    emit_line_with_fallback(
        fonts,
        primary_font,
        fallback_font,
        num_marker,
        geom.is_rtl,
        geom.font_pt * 0.82,
        bx,
        w,
        top - 12.0,
        geom.is_rtl,
        &mut back_ops,
        notdef_acc,
    );
    let zone_top = top - 24.0;
    let zone_bot = geom.y_min() + 18.0;
    let zone_h = ((zone_top - zone_bot) / 3.0).max(90.0);
    let zone_syms = [
        ("mark-shine", false),
        ("mark-question", q_mirror),
        ("mark-step", mirror),
    ];
    for (zi, (sym_id, m_flag)) in zone_syms.iter().enumerate() {
        let zy = zone_top - (zi as f64) * zone_h;
        back_ops.push_str(&format!(
            "q 0.55 w 0 G {:.2} {:.2} m {:.2} {:.2} l S Q\n",
            bx, zy, bx + w, zy
        ));
        let sym_zx = if geom.is_rtl { bx + w - 16.0 } else { bx };
        emit_scaled_symbol(&mut back_ops, &mut back_refs, sym_map, sym_id, sym_zx, zy - 20.0, 14.0, *m_flag);
    }
    emit_centered_folio(fonts, primary_font, fallback_font, page_no, geom, &mut back_ops, notdef_acc);
    RenderedPageRaw {
        ops: back_ops.into_bytes(),
        xobj_refs: back_refs.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::LayoutGeometry;

    #[test]
    fn test_layout_geometry_rtl_mirrors_spine_margins() {
        let base = LayoutGeometry {
            page_w_pt: 421.0,
            page_h_pt: 595.28,
            inner_margin_pt: 44.0,
            outer_margin_pt: 28.0,
            top_margin_pt: 40.0,
            bottom_margin_pt: 32.0,
            diglossic_bottom_air_pt: 0.0,
            font_pt: 11.5,
            leading_pt: 16.0,
            binding_is_rtl: false,
            is_rtl: false,
            script: "Latn",
            eastern_arabic_digits: false,
        };
        assert_eq!(base.content_x(1), 44.0);
        assert_eq!(base.content_x(2), 28.0);
        let rtl = LayoutGeometry {
            binding_is_rtl: true,
            is_rtl: true,
            script: "Arab",
            ..base
        };
        assert_eq!(rtl.content_x(1), 28.0);
        assert_eq!(rtl.content_x(2), 44.0);
        let veh_in_rtl = LayoutGeometry {
            binding_is_rtl: true,
            is_rtl: false,
            script: "Latn",
            ..base
        };
        assert_eq!(veh_in_rtl.content_x(3), 28.0);
        assert_eq!(veh_in_rtl.content_x(4), 44.0);
    }

    #[cfg(feature = "native-typeset-pool")]
    #[test]
    fn test_cjk_eco_wrap_routes_through_kinsoku_without_orphan_closing_punct() {
        const { assert!(super::RAGGED_RIGHT) };
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let zst_path = root.join("packs/fonts/NotoSansSC-Regular.ttf.zst");
        let zst = std::fs::read(&zst_path).expect("read NotoSansSC-Regular.ttf.zst");
        let ttf = zstd::stream::decode_all(zst.as_slice()).expect("decode zstd");
        let slot = super::ActiveFontSlot::from_bytes("F1", "NotoSansSC", &ttf).expect("slot");

        let echo = "神爱世人，甚至将他的独生子赐给他们。叫一切信他的，不致灭亡。」";
        let lines = super::wrap_paragraph(echo, "Hans", false, &slot, 10.5, 96.0);
        assert!(lines.len() >= 2, "Expected wrapped lines at 96pt, got {:?}", lines);
        for line in &lines {
            let first = line.chars().next().unwrap();
            assert!(
                !matches!(first, '。' | '，' | '」'),
                "Kinsoku violation: line `{}` begins with closing punctuation",
                line
            );
        }
    }
}
