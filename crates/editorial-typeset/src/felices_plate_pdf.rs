//! Compositor PDF Único para *Los Felices* (`SLICE-FEL229A-02` & `SLICE-FEL229A-03`, `ARB-EKOVOZ-165`).
//!
//! Compartido 1:1 entre `ekovoz-cli` y `ekovoz-player-wasm` (`wasm32-unknown-unknown`):
//! - Embebe láminas mudas JPEG directamente vía `/Filter /DCTDecode` (leyendo dimensiones desde el encabezado SOF).
//! - Solver binario *renderer-agnostic* de *auto-fit* sobre cajas `masks.json` (`Legge 2000` / `colorear/18`):
//!   pisos duros `>= 11.0 pt` (1-up Hojas) y `>= 8.0 pt` (2-up Cuadernillo), desborde limpio hacia lámina `b`.
//! - Shaping BiDi + `31` escrituras `.ttf.zst` vía `streaming_pdf_shaping` y `StreamingFontSubsetState`.
//! - Emite Hojas sueltas (`28` págs.) y Cuadernillo *saddle-stitch* (`14` pliegos con polaridad RTL/LTR y guías Inglis).

use crate::imposition::{
    calculate_saddle_stitch_with_shingling_and_dir, render_inglis_4hole_pdf_operators_pure_black,
};
use crate::streaming_pdf_serializer::{
    subset_strip_and_compress_font, write_pdf_flate_stream_obj, write_pdf_obj, zlib_compress_bytes,
};
use crate::streaming_pdf_shaping::{
    StreamingFontSubsetState, resolve_paper_dimensions_from_code, shape_bidi_line_core,
};
use crate::uax29_kinsoku_and_knuth_plass::tokenize_uax29_akshara_and_kinsoku;
use std::collections::BTreeMap;

pub const FELICES_NATIVE_W: f64 = 2480.0;
pub const FELICES_NATIVE_H: f64 = 3509.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpegSofInfo {
    pub width: u16,
    pub height: u16,
    pub components: u8,
    pub is_progressive: bool,
}

/// Extrae `(width, height, components)` desde los marcadores `SOF0..SOF2` del JPEG sin decodificar píxeles.
pub fn parse_jpeg_sof_dimensions(bytes: &[u8]) -> Result<JpegSofInfo, &'static str> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return Err("invalid_jpeg_soi");
    }
    let mut i = 2usize;
    while i + 1 < bytes.len() {
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD8 || marker == 0xD9 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if marker == 0xDA {
            break;
        }
        if i + 2 > bytes.len() {
            return Err("truncated_jpeg_segment");
        }
        let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > bytes.len() {
            return Err("invalid_jpeg_segment_len");
        }
        if matches!(marker, 0xC0 | 0xC1 | 0xC2) {
            if seg_len < 8 {
                return Err("truncated_jpeg_sof");
            }
            let height = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]);
            let width = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]);
            let components = bytes[i + 7];
            if width == 0 || height == 0 || (components != 1 && components != 3) {
                return Err("unsupported_jpeg_components");
            }
            return Ok(JpegSofInfo {
                width,
                height,
                components,
                is_progressive: marker == 0xC2,
            });
        }
        i += seg_len;
    }
    Err("missing_jpeg_sof")
}

#[derive(Debug, Clone)]
pub struct FelicesPlateMask {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub align: String,
    pub font_size: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct FelicesFitParams {
    pub min_pt: f64,
    pub max_pt: f64,
    pub leading_ratio: f64,
    pub is_cursive: bool,
}

impl FelicesFitParams {
    pub fn for_layout(is_booklet: bool, is_nastaliq: bool, is_cursive: bool, box_hint_pt: f64) -> Self {
        let min_pt = if is_booklet { 8.0 } else { 11.0 };
        let scale = if is_booklet { 0.56 } else { 1.0 };
        let ceiling = if is_booklet { 14.0 } else { 22.0 };
        let max_pt = (box_hint_pt * scale).max(min_pt + 0.5).min(ceiling);
        let leading_ratio = if is_nastaliq { 1.65 } else { 1.45 };
        Self {
            min_pt,
            max_pt,
            leading_ratio,
            is_cursive,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FelicesFitResult {
    pub font_pt: f64,
    pub lines: Vec<String>,
    pub overflow_tail: Option<String>,
}

fn wrap_units_greedy<F>(units: &[(String, bool)], max_w_pt: f64, font_pt: f64, measure_pt: &mut F) -> Vec<String>
where
    F: FnMut(&str, f64) -> f64,
{
    if units.is_empty() {
        return Vec::new();
    }
    let avail = max_w_pt.max(24.0);
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut pending_space = false;

    for (tok, space_after) in units {
        if tok.is_empty() {
            continue;
        }
        let mut candidate = cur.clone();
        if pending_space && !cur.is_empty() {
            candidate.push(' ');
        }
        candidate.push_str(tok);
        let w = measure_pt(&candidate, font_pt);
        if cur.is_empty() || w <= avail {
            cur = candidate;
            pending_space = *space_after;
        } else {
            lines.push(cur);
            cur = tok.clone();
            pending_space = *space_after;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Solver binario *renderer-agnostic* de *auto-fit* que respeta pisos duros `>= 11.0 / >= 8.0 pt`.
/// Jamás encoge bajo `min_pt` ni trunca: si el texto excede la caja `a` al tamaño mínimo, retorna el
/// sobrante en `overflow_tail` para derramarlo limpiamente en la caja libre de la lámina `b`.
pub fn fit_text_into_box<F>(
    text: &str,
    box_w_pt: f64,
    box_h_pt: f64,
    cfg: &FelicesFitParams,
    mut measure_pt: F,
) -> FelicesFitResult
where
    F: FnMut(&str, f64) -> f64,
{
    let clean = text.trim();
    if clean.is_empty() {
        return FelicesFitResult {
            font_pt: cfg.max_pt,
            lines: Vec::new(),
            overflow_tail: None,
        };
    }
    let units = tokenize_uax29_akshara_and_kinsoku(clean);
    let mut lo = cfg.min_pt;
    let mut hi = cfg.max_pt.max(cfg.min_pt);

    let fits_at = |pt: f64, m: &mut F| -> Option<Vec<String>> {
        let lines = wrap_units_greedy(&units, box_w_pt, pt, m);
        let max_line_w = lines
            .iter()
            .map(|l| m(l, pt))
            .fold(0.0_f64, f64::max);
        let line_h = pt * cfg.leading_ratio;
        let total_h = (lines.len() as f64) * line_h;
        if max_line_w <= box_w_pt + 0.5 && total_h <= box_h_pt + 0.5 {
            Some(lines)
        } else {
            None
        }
    };

    if let Some(lines) = fits_at(hi, &mut measure_pt) {
        return FelicesFitResult {
            font_pt: hi,
            lines,
            overflow_tail: None,
        };
    }

    if fits_at(lo, &mut measure_pt).is_some() {
        let mut best_pt = lo;
        for _ in 0..18 {
            let mid = 0.5 * (lo + hi);
            if fits_at(mid, &mut measure_pt).is_some() {
                best_pt = mid;
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let lines = wrap_units_greedy(&units, box_w_pt, best_pt, &mut measure_pt);
        return FelicesFitResult {
            font_pt: best_pt,
            lines,
            overflow_tail: None,
        };
    }

    let lines_min = wrap_units_greedy(&units, box_w_pt, cfg.min_pt, &mut measure_pt);
    let line_h = (cfg.min_pt * cfg.leading_ratio).max(6.0);
    let max_lines = (box_h_pt / line_h).floor().max(1.0) as usize;
    if lines_min.len() <= max_lines {
        return FelicesFitResult {
            font_pt: cfg.min_pt,
            lines: lines_min,
            overflow_tail: None,
        };
    }
    let head = lines_min[..max_lines].to_vec();
    let tail = lines_min[max_lines..].join(" ");
    FelicesFitResult {
        font_pt: cfg.min_pt,
        lines: head,
        overflow_tail: if tail.trim().is_empty() { None } else { Some(tail) },
    }
}

#[derive(Debug, Clone)]
pub struct FelicesPlateInput {
    pub plate_id: String,
    pub jpeg_bytes: Vec<u8>,
    pub text: String,
    pub reference: String,
    pub mask: Option<FelicesPlateMask>,
    pub paired_b_index: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct FelicesPdfRequest {
    pub lang: String,
    pub ui_locale: String,
    pub paper_code: u8,
    pub is_booklet: bool,
    pub is_rtl: bool,
    pub is_nastaliq: bool,
    pub is_cursive: bool,
    pub cover_title: String,
    pub cover_subtitle: String,
    pub colophon_text: String,
    pub colophon_mode: crate::colophon_policy::ColophonMode,
    pub primary_font_bytes: Vec<u8>,
    pub secondary_font_bytes: Option<Vec<u8>>,
    pub plates: Vec<FelicesPlateInput>,
}

#[derive(Debug, Clone)]
pub struct FelicesPdfOutput {
    pub pdf_bytes: Vec<u8>,
    pub logical_pages: usize,
    pub physical_pages: usize,
    pub min_font_pt_used: f64,
    pub overflow_spills: usize,
}

fn shape_measure_pt(rb_face: &rustybuzz::Face<'_>, upem: f64, text: &str, font_pt: f64) -> f64 {
    if text.is_empty() {
        return 0.0;
    }
    let mut buf = rustybuzz::UnicodeBuffer::new();
    buf.push_str(text);
    let glyph_buf = rustybuzz::shape(rb_face, &[], buf);
    let adv: i64 = glyph_buf
        .glyph_positions()
        .iter()
        .map(|p| p.x_advance as i64)
        .sum();
    ((adv as f64) / upem.max(1.0)) * font_pt
}

#[allow(clippy::too_many_arguments)]
fn build_folding_guide_ops(
    ui_locale: &str,
    box_w_pt: f64,
    box_h_pt: f64,
    scale: f64,
    rb_face: &rustybuzz::Face<'_>,
    ttf_face: &ttf_parser::Face<'_>,
    f1_state: &mut StreamingFontSubsetState,
    mut f2_ctx: Option<(&rustybuzz::Face<'_>, &ttf_parser::Face<'_>, &mut StreamingFontSubsetState)>,
    is_rtl: bool,
) -> String {
    let base = ui_locale.split(['-', '_']).next().unwrap_or("en").to_ascii_lowercase();
    let (title, s1, s2, s3) = match base.as_str() {
        "es" => (
            "Guía de Impresión y Doblado",
            "1. Doble cara · voltear borde corto",
            "2. Doblar todas las hojas al centro",
            "3. Engrapar al lomo (+)",
        ),
        "fr" => (
            "Guide d'Impression et Pliage",
            "1. Recto-verso · bord court",
            "2. Plier au centre",
            "3. Agrafer sur le dos (+)",
        ),
        "pt" => (
            "Guia de Impressão e Dobra",
            "1. Frente e verso · borda curta",
            "2. Dobrar ao centro",
            "3. Grampear na lombada (+)",
        ),
        "ar" => (
            "دليل الطباعة والتجليد",
            "1. طباعة وجهين · الحافة القصيرة",
            "2. طي الورق من المنتصف",
            "3. تدبيس الكعب (+)",
        ),
        _ => (
            "Printing & Folding Guide",
            "1. Print duplex · flip on short edge",
            "2. Fold all sheets in half",
            "3. Staple center spine (+)",
        ),
    };

    let mut ops = String::new();
    let margin_x = 24.0 * scale;
    let card_w = (box_w_pt - 2.0 * margin_x).max(120.0);
    let card_h = (box_h_pt * 0.68).max(160.0);
    let card_y = (box_h_pt - card_h) * 0.5;

    // Outer frame + 3 visual vector icons (duplex flip arrow, center fold sheet, 2-staple spine)
    ops.push_str(&format!(
        "q 0.7 w 0 G {:.2} {:.2} {:.2} {:.2} re S Q\n",
        margin_x, card_y, card_w, card_h
    ));
    let icon_size = 24.0 * scale;
    let icon_x = margin_x + 16.0 * scale;
    for (idx, line_txt) in [s1, s2, s3].iter().enumerate() {
        let row_y = card_y + card_h - (58.0 + (idx as f64) * 52.0) * scale;
        let iy = row_y - icon_size * 0.35;
        ops.push_str(&format!(
            "q 0.8 w 0 G {:.2} {:.2} {:.2} {:.2} re S ",
            icon_x, iy, icon_size, icon_size * 0.75
        ));
        match idx {
            0 => ops.push_str(&format!(
                "{:.2} {:.2} m {:.2} {:.2} l S ",
                icon_x + 4.0 * scale,
                iy + icon_size * 0.38,
                icon_x + icon_size - 4.0 * scale,
                iy + icon_size * 0.38
            )),
            1 => ops.push_str(&format!(
                "[2 2] 0 d {:.2} {:.2} m {:.2} {:.2} l S ",
                icon_x + icon_size * 0.5,
                iy + 2.0,
                icon_x + icon_size * 0.5,
                iy + icon_size * 0.75 - 2.0
            )),
            _ => ops.push_str(&format!(
                "{:.2} {:.2} m {:.2} {:.2} l {:.2} {:.2} m {:.2} {:.2} l S ",
                icon_x + icon_size * 0.5,
                iy + 4.0 * scale,
                icon_x + icon_size * 0.5,
                iy + 8.0 * scale,
                icon_x + icon_size * 0.5,
                iy + icon_size * 0.75 - 8.0 * scale,
                icon_x + icon_size * 0.5,
                iy + icon_size * 0.75 - 4.0 * scale
            )),
        }
        ops.push_str("Q\n");
        let txt_x = icon_x + icon_size + 12.0 * scale;
        let txt_w = (card_w - (icon_size + 36.0 * scale)).max(60.0);
        let f2_reborrow = f2_ctx.as_mut().map(|(r, t, s)| (*r, *t, &mut **s));
        shape_bidi_line_core(
            "F1",
            rb_face,
            ttf_face,
            f1_state,
            f2_reborrow,
            None,
            line_txt,
            is_rtl,
            (11.0 * scale).max(8.0),
            txt_x,
            txt_w,
            row_y,
            is_rtl,
            false,
            0.0,
            &mut ops,
        );
    }
    let f2_reborrow_title = f2_ctx.as_mut().map(|(r, t, s)| (*r, *t, &mut **s));
    shape_bidi_line_core(
        "F1",
        rb_face,
        ttf_face,
        f1_state,
        f2_reborrow_title,
        None,
        title,
        is_rtl,
        (13.5 * scale).max(9.5),
        margin_x + 16.0 * scale,
        (card_w - 32.0 * scale).max(80.0),
        card_y + card_h - 28.0 * scale,
        is_rtl,
        false,
        0.0,
        &mut ops,
    );
    ops
}

/// Compone un PDF `%PDF-1.7` completo para *Los Felices* (Hojas sueltas `28` págs. o Cuadernillo `14` pliegos).
pub fn compose_felices_pdf(req: &FelicesPdfRequest) -> Result<FelicesPdfOutput, String> {
    if req.plates.len() < 2 {
        return Err("plates_count_too_small".to_string());
    }
    let f1_ttf = ttf_parser::Face::parse(&req.primary_font_bytes, 0)
        .map_err(|_| "invalid_primary_ttf".to_string())?;
    let f1_rb = rustybuzz::Face::from_slice(&req.primary_font_bytes, 0)
        .ok_or_else(|| "invalid_primary_rustybuzz".to_string())?;
    let mut f1_state = StreamingFontSubsetState::new(&f1_ttf);
    let f1_upem = f1_state.upem;

    let f2_raw_opt = req
        .secondary_font_bytes
        .as_deref()
        .filter(|b| b.len() >= 64);
    let f2_ttf_opt = match f2_raw_opt {
        Some(b) => Some(ttf_parser::Face::parse(b, 0).map_err(|_| "invalid_secondary_ttf".to_string())?),
        None => None,
    };
    let f2_rb_opt = match f2_raw_opt {
        Some(b) => Some(
            rustybuzz::Face::from_slice(b, 0)
                .ok_or_else(|| "invalid_secondary_rustybuzz".to_string())?,
        ),
        None => None,
    };
    let mut f2_state_opt = f2_ttf_opt.as_ref().map(StreamingFontSubsetState::new);

    let (page_w, page_h, page_h_mm) = resolve_paper_dimensions_from_code(req.paper_code);
    let (logical_w, logical_h, phys_w, phys_h, scale) = if req.is_booklet {
        let spread_w = page_h;
        let spread_h = page_w;
        let half_w = spread_w * 0.5;
        let s = (half_w / 595.28).min(spread_h / 841.89);
        (half_w, spread_h, spread_w, spread_h, s)
    } else {
        (page_w, page_h, page_w, page_h, 1.0)
    };

    // Contenedor proporcional A4 (2480x3509 -> ratio 0.706754) centrado en logical_w x logical_h
    let aspect = FELICES_NATIVE_W / FELICES_NATIVE_H;
    let (box_w, box_h) = if logical_w / logical_h <= aspect {
        (logical_w, logical_w / aspect)
    } else {
        (logical_h * aspect, logical_h)
    };
    let box_x0 = (logical_w - box_w) * 0.5;
    let box_y0 = (logical_h - box_h) * 0.5;

    // Resolver textos con auto-fit + derrame limpio a lamina b si hay overflow
    let mut extra_text_by_plate: BTreeMap<usize, String> = BTreeMap::new();
    let mut overflow_spills = 0usize;
    let mut min_font_pt_used = 99.0_f64;

    // Parse & dedup image headers
    struct ImgObj {
        name: String,
        w: u16,
        h: u16,
        components: u8,
        bytes: Vec<u8>,
    }
    let mut img_objs: Vec<ImgObj> = Vec::new();
    let mut plate_img_name: BTreeMap<usize, String> = BTreeMap::new();
    for (idx, pl) in req.plates.iter().enumerate() {
        if idx == 0 || pl.jpeg_bytes.is_empty() {
            continue;
        }
        let info = parse_jpeg_sof_dimensions(&pl.jpeg_bytes).map_err(|e| format!("plate_{idx}_{e}"))?;
        let name = format!("Im{}", idx);
        img_objs.push(ImgObj {
            name: name.clone(),
            w: info.width,
            h: info.height,
            components: info.components,
            bytes: pl.jpeg_bytes.clone(),
        });
        plate_img_name.insert(idx, name);
    }

    let mut logical_streams: Vec<String> = Vec::with_capacity(28);
    {
        let mut emit_plate_ops = |plate_idx: usize| -> String {
            let mut ops = String::new();
            let mut emit_line = |line: &str, fpt: f64, lx: f64, cw: f64, y: f64, rtl: bool, align_r: bool, buf: &mut String| {
                let f2_re = match (&f2_rb_opt, &f2_ttf_opt, f2_state_opt.as_mut()) {
                    (Some(rb), Some(tf), Some(st)) => Some((rb, tf, st)),
                    _ => None,
                };
                shape_bidi_line_core(
                    "F1", &f1_rb, &f1_ttf, &mut f1_state, f2_re, None,
                    line, rtl, fpt, lx, cw, y, align_r, false, 0.0, buf,
                );
            };
            if plate_idx == 0 {
                ops.push_str(&format!(
                    "q 1 g {:.2} {:.2} {:.2} {:.2} re f Q\n",
                    box_x0, box_y0, box_w, box_h
                ));
                let fit_cfg = FelicesFitParams::for_layout(req.is_booklet, req.is_nastaliq, req.is_cursive, 26.0);
                let box_w_txt = box_w * 0.80;
                let fit = fit_text_into_box(&req.cover_title, box_w_txt, box_h * 0.35, &fit_cfg, |s, pt| {
                    shape_measure_pt(&f1_rb, f1_upem, s, pt)
                });
                min_font_pt_used = min_font_pt_used.min(fit.font_pt);
                let line_h = fit.font_pt * fit_cfg.leading_ratio;
                let start_y = box_y0 + box_h * 0.62;
                for (li, line) in fit.lines.iter().enumerate() {
                    let lw = shape_measure_pt(&f1_rb, f1_upem, line, fit.font_pt);
                    let lx = if req.is_rtl {
                        box_x0 + box_w * 0.10
                    } else {
                        box_x0 + box_w * 0.10 + (box_w_txt - lw).max(0.0) * 0.5
                    };
                    emit_line(line, fit.font_pt, lx, box_w_txt, start_y - (li as f64) * line_h, req.is_rtl, req.is_rtl, &mut ops);
                }
                let effective_subtitle = crate::colophon_policy::resolve_cover_subtitle(
                    req.colophon_mode,
                    &req.cover_subtitle,
                );
                if !effective_subtitle.is_empty() {
                    let sub = effective_subtitle.as_str();
                    let sub_pt = (14.0 * scale).max(if req.is_booklet { 8.5 } else { 11.0 });
                    let sub_w = shape_measure_pt(&f1_rb, f1_upem, sub, sub_pt);
                    let sub_x = if req.is_rtl {
                        box_x0 + box_w * 0.10
                    } else {
                        box_x0 + box_w * 0.10 + (box_w_txt - sub_w).max(0.0) * 0.5
                    };
                    emit_line(sub, sub_pt, sub_x, box_w_txt, start_y - (fit.lines.len() as f64) * line_h - 16.0 * scale, req.is_rtl, req.is_rtl, &mut ops);
                }
                return ops;
            }

            let pl = &req.plates[plate_idx];
            if let Some(im_name) = plate_img_name.get(&plate_idx) {
                ops.push_str(&format!(
                    "q {:.2} 0 0 {:.2} {:.2} {:.2} cm /{} Do Q\n",
                    box_w, box_h, box_x0, box_y0, im_name
                ));
            }

            let effective_text = if plate_idx + 1 == req.plates.len() {
                match req.colophon_mode {
                    crate::colophon_policy::ColophonMode::StealthZero => {
                        let raw_last = pl.text.trim();
                        if crate::colophon_policy::contains_ekovoz_brand_marker(raw_last) {
                            String::new()
                        } else {
                            raw_last.to_string()
                        }
                    }
                    crate::colophon_policy::ColophonMode::PublicShare => {
                        crate::colophon_policy::resolve_felices_colophon(
                            req.colophon_mode,
                            &req.lang,
                            &req.colophon_text,
                        )
                    }
                }
            } else if let Some(spilled) = extra_text_by_plate.get(&plate_idx) {
                let base_b = pl.text.trim();
                if base_b.is_empty() { spilled.clone() } else { format!("{} ({})", spilled, base_b) }
            } else {
                pl.text.trim().to_string()
            };

            if !effective_text.is_empty() {
                if let Some(mask) = &pl.mask {
                    let mx = box_x0 + (mask.x / FELICES_NATIVE_W) * box_w;
                    let mw = ((mask.width / FELICES_NATIVE_W) * box_w).max(40.0);
                    let mh = ((mask.height / FELICES_NATIVE_H) * box_h).max(22.0);
                    let my_top = box_y0 + box_h - (mask.y / FELICES_NATIVE_H) * box_h;
                    let my_bottom = my_top - mh;
                    ops.push_str(&format!("q 1 g {:.2} {:.2} {:.2} {:.2} re f Q\n", mx, my_bottom, mw, mh));
                    let fit_cfg = FelicesFitParams::for_layout(req.is_booklet, req.is_nastaliq, req.is_cursive, mask.font_size.max(12.0));
                    let inner_w = (mw - 8.0 * scale).max(24.0);
                    let inner_h = (mh - 6.0 * scale).max(16.0);
                    let fit = fit_text_into_box(&effective_text, inner_w, inner_h, &fit_cfg, |s, pt| {
                        shape_measure_pt(&f1_rb, f1_upem, s, pt)
                    });
                    min_font_pt_used = min_font_pt_used.min(fit.font_pt);
                    if let Some(tail) = fit.overflow_tail {
                        if let Some(target_b) = pl.paired_b_index {
                            extra_text_by_plate.insert(target_b, tail);
                            overflow_spills += 1;
                        }
                    }
                    let line_h = fit.font_pt * fit_cfg.leading_ratio;
                    let block_h = (fit.lines.len() as f64) * line_h;
                    let first_y = my_bottom + (mh + block_h) * 0.5 - fit.font_pt * 0.85;
                    let align_right = req.is_rtl || mask.align == "right";
                    let align_center = !req.is_rtl && mask.align == "center";
                    for (li, line) in fit.lines.iter().enumerate() {
                        let lw = if align_center { shape_measure_pt(&f1_rb, f1_upem, line, fit.font_pt) } else { 0.0 };
                        let lx = if align_center { mx + 4.0 * scale + (inner_w - lw).max(0.0) * 0.5 } else { mx + 4.0 * scale };
                        emit_line(line, fit.font_pt, lx, inner_w, first_y - (li as f64) * line_h, req.is_rtl, align_right, &mut ops);
                    }
                } else {
                    let fit_cfg = FelicesFitParams::for_layout(req.is_booklet, req.is_nastaliq, req.is_cursive, 12.0);
                    let cw = (box_w * 0.84).max(80.0);
                    let fit = fit_text_into_box(&effective_text, cw, 60.0 * scale, &fit_cfg, |s, pt| {
                        shape_measure_pt(&f1_rb, f1_upem, s, pt)
                    });
                    min_font_pt_used = min_font_pt_used.min(fit.font_pt);
                    let line_h = fit.font_pt * fit_cfg.leading_ratio;
                    for (li, line) in fit.lines.iter().enumerate() {
                        emit_line(line, fit.font_pt, box_x0 + box_w * 0.08, cw, box_y0 + 36.0 * scale - (li as f64) * line_h, req.is_rtl, req.is_rtl, &mut ops);
                    }
                }
            }

            if !pl.reference.trim().is_empty() {
                let ref_pt = (8.0 * scale).max(if req.is_booklet { 7.5 } else { 8.0 });
                emit_line(pl.reference.trim(), ref_pt, box_x0 + 12.0 * scale, (box_w - 24.0 * scale).max(40.0), box_y0 + 12.0 * scale, req.is_rtl, true, &mut ops);
            }
            ops
        };

        logical_streams.push(emit_plate_ops(0));
        for idx in 1..req.plates.len() {
            logical_streams.push(emit_plate_ops(idx));
        }
    }
    let f2_guide = match (&f2_rb_opt, &f2_ttf_opt, f2_state_opt.as_mut()) {
        (Some(rb), Some(tf), Some(st)) => Some((rb, tf, st)),
        _ => None,
    };
    let guide_ops = build_folding_guide_ops(
        &req.ui_locale,
        logical_w,
        logical_h,
        scale,
        &f1_rb,
        &f1_ttf,
        &mut f1_state,
        f2_guide,
        req.is_rtl,
    );
    logical_streams.insert(1, guide_ops);
    while logical_streams.len() < 28 {
        logical_streams.push(String::new());
    }
    let logical_count = logical_streams.len();

    // Form XObjects de cada página lógica (usados directo en 2-up booklet; páginas directas en 1-up)
    let mut compressed_streams: Vec<(Vec<u8>, bool)> = Vec::new();
    let physical_page_ops: Vec<String> = if req.is_booklet {
        let creeps = calculate_saddle_stitch_with_shingling_and_dir(logical_count, 0.35, req.is_rtl);
        let spread_h_mm = (phys_h * 25.4 / 72.0).max(page_h_mm * 0.5);
        let mut spreads = Vec::with_capacity(creeps.len());
        for sp in creeps {
            let mut s = String::new();
            let l_idx = sp.left_page.saturating_sub(1);
            let r_idx = sp.right_page.saturating_sub(1);
            let creep_pt = sp.creep_offset_mm * (72.0 / 25.4);
            let dx_left = creep_pt;
            let dx_right = (logical_w - creep_pt).max(0.0);
            if l_idx < logical_streams.len() {
                s.push_str(&format!("q 1 0 0 1 {:.3} 0 cm /Lp{} Do Q\n", dx_left, sp.left_page));
            }
            if r_idx < logical_streams.len() {
                s.push_str(&format!("q 1 0 0 1 {:.3} 0 cm /Lp{} Do Q\n", dx_right, sp.right_page));
            }
            s.push_str(&render_inglis_4hole_pdf_operators_pure_black(
                logical_w,
                phys_h,
                spread_h_mm,
                req.is_rtl,
            ));
            spreads.push(s);
        }
        spreads
    } else {
        logical_streams.clone()
    };

    if req.is_booklet {
        for ls in &logical_streams {
            compressed_streams.push((zlib_compress_bytes(ls.as_bytes())?, true));
        }
    }
    let phys_start_idx = compressed_streams.len();
    for ps in &physical_page_ops {
        compressed_streams.push((zlib_compress_bytes(ps.as_bytes())?, false));
    }

    // Subconjunto TTF (/F1 y opcional /F2 respaldo latino)
    let (f1_sfnt_z, _) = subset_strip_and_compress_font(&req.primary_font_bytes, &f1_state.remapper)?;
    let f1_w = f1_state.build_w_array_pdf(&f1_ttf);
    let f1_cmap = zlib_compress_bytes(&f1_state.build_tounicode_cmap_stream())?;
    let ps_name = ttf_face_ps_name(&f1_ttf);

    let f2_emitted = match (f2_raw_opt, &f2_ttf_opt, &f2_state_opt) {
        (Some(f2_raw), Some(f2_ttf), Some(f2_st)) => {
            let (sf, _) = subset_strip_and_compress_font(f2_raw, &f2_st.remapper)?;
            let w = f2_st.build_w_array_pdf(f2_ttf);
            let cm = zlib_compress_bytes(&f2_st.build_tounicode_cmap_stream())?;
            let pn = ttf_face_ps_name(f2_ttf);
            Some((sf, w, cm, pn))
        }
        _ => None,
    };
    let font_res_dict = if f2_emitted.is_some() {
        "/F1 3 0 R /F2 8 0 R"
    } else {
        "/F1 3 0 R"
    };

    // Numeración de objetos PDF:
    // 1=Catalog, 2=Pages, 3..=7 Font F1, (8..=12 Font F2 si aplica)
    // Next: img_objs Image XObjects (/ImK)
    // Next (if booklet): logical_count Form XObjects (/LpN)
    // Next: physical_page_ops.len() pairs of (Page, ContentStream)
    // Next: Outlines root, 1 Bookmark item, Info dict
    let first_img_id = if f2_emitted.is_some() { 13usize } else { 8usize };
    let first_form_id = first_img_id + img_objs.len();
    let first_page_id = first_form_id + if req.is_booklet { logical_count } else { 0 };
    let outlines_id = (first_page_id - 1) + physical_page_ops.len() * 2 + 1;
    let outline_item_id = outlines_id + 1;
    let info_id = outlines_id + 2;
    let total_objs = info_id;

    let mut out = Vec::with_capacity(256 * 1024);
    out.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");
    let mut offs = vec![0usize; total_objs + 1];

    write_pdf_obj(
        &mut out,
        &mut offs,
        1,
        format!("<< /Type /Catalog /Pages 2 0 R /Outlines {} 0 R >>", outlines_id).as_bytes(),
    );
    let page_ids: Vec<usize> = (0..physical_page_ops.len())
        .map(|k| first_page_id + k * 2)
        .collect();
    let kids_str = page_ids
        .iter()
        .map(|id| format!("{} 0 R", id))
        .collect::<Vec<_>>()
        .join(" ");
    write_pdf_obj(
        &mut out,
        &mut offs,
        2,
        format!("<< /Type /Pages /Kids [ {} ] /Count {} >>", kids_str, page_ids.len()).as_bytes(),
    );
    write_pdf_obj(
        &mut out,
        &mut offs,
        3,
        format!(
            "<< /Type /Font /Subtype /Type0 /BaseFont /{} /Encoding /Identity-H /DescendantFonts [ 4 0 R ] /ToUnicode 7 0 R >>",
            ps_name
        )
        .as_bytes(),
    );
    write_pdf_obj(
        &mut out,
        &mut offs,
        4,
        format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 5 0 R /DW 500 /W {} /CIDToGIDMap /Identity >>",
            ps_name, f1_w
        )
        .as_bytes(),
    );
    write_pdf_obj(
        &mut out,
        &mut offs,
        5,
        format!(
            "<< /Type /FontDescriptor /FontName /{} /Flags 4 /FontBBox [-200 -300 1200 1100] /ItalicAngle 0 /Ascent 900 /Descent -250 /CapHeight 700 /StemV 80 /FontFile2 6 0 R >>",
            ps_name
        )
        .as_bytes(),
    );
    write_pdf_flate_stream_obj(&mut out, &mut offs, 6, "", &f1_sfnt_z);
    write_pdf_flate_stream_obj(&mut out, &mut offs, 7, "", &f1_cmap);

    if let Some((f2_sf, f2_w, f2_cm, f2_pn)) = &f2_emitted {
        write_pdf_obj(
            &mut out,
            &mut offs,
            8,
            format!(
                "<< /Type /Font /Subtype /Type0 /BaseFont /{} /Encoding /Identity-H /DescendantFonts [ 9 0 R ] /ToUnicode 12 0 R >>",
                f2_pn
            )
            .as_bytes(),
        );
        write_pdf_obj(
            &mut out,
            &mut offs,
            9,
            format!(
                "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 10 0 R /DW 500 /W {} /CIDToGIDMap /Identity >>",
                f2_pn, f2_w
            )
            .as_bytes(),
        );
        write_pdf_obj(
            &mut out,
            &mut offs,
            10,
            format!(
                "<< /Type /FontDescriptor /FontName /{} /Flags 4 /FontBBox [-200 -300 1200 1100] /ItalicAngle 0 /Ascent 900 /Descent -250 /CapHeight 700 /StemV 80 /FontFile2 11 0 R >>",
                f2_pn
            )
            .as_bytes(),
        );
        write_pdf_flate_stream_obj(&mut out, &mut offs, 11, "", f2_sf);
        write_pdf_flate_stream_obj(&mut out, &mut offs, 12, "", f2_cm);
    }

    // Emit deduplicated JPEG XObjects (/Filter /DCTDecode)
    let mut xobj_res_entries = String::new();
    for (i, im) in img_objs.iter().enumerate() {
        let oid = first_img_id + i;
        let cs = if im.components == 1 { "/DeviceGray" } else { "/DeviceRGB" };
        offs[oid] = out.len();
        out.extend_from_slice(
            format!(
                "{} 0 obj\n<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace {} /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                oid, im.w, im.h, cs, im.bytes.len()
            )
            .as_bytes(),
        );
        out.extend_from_slice(&im.bytes);
        out.extend_from_slice(b"\nendstream\nendobj\n");
        xobj_res_entries.push_str(&format!("/{} {} 0 R ", im.name, oid));
    }

    let mut form_res_entries = String::new();
    if req.is_booklet {
        for k in 0..logical_count {
            let oid = first_form_id + k;
            let zbytes = &compressed_streams[k].0;
            write_pdf_flate_stream_obj(
                &mut out,
                &mut offs,
                oid,
                &format!(
                    "/Type /XObject /Subtype /Form /BBox [0 0 {:.2} {:.2}] /Resources << /Font << {} >> /XObject << {} >> >>",
                    logical_w, logical_h, font_res_dict, xobj_res_entries
                ),
                zbytes,
            );
            form_res_entries.push_str(&format!("/Lp{} {} 0 R ", k + 1, oid));
        }
    }

    for k in 0..physical_page_ops.len() {
        let pid = first_page_id + k * 2;
        let cid = pid + 1;
        let res = if req.is_booklet {
            format!("<< /XObject << {} >> >>", form_res_entries)
        } else {
            format!("<< /Font << {} >> /XObject << {} >> >>", font_res_dict, xobj_res_entries)
        };
        write_pdf_obj(
            &mut out,
            &mut offs,
            pid,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources {} /Contents {} 0 R >>",
                phys_w, phys_h, res, cid
            )
            .as_bytes(),
        );
        write_pdf_flate_stream_obj(&mut out, &mut offs, cid, "", &compressed_streams[phys_start_idx + k].0);
    }

    let raw_doc_title = if req.cover_title.trim().is_empty() {
        format!("Felices ({})", req.lang)
    } else {
        format!("{} — {} ({})", req.cover_title.trim(), req.cover_subtitle.trim(), req.lang)
    };
    let raw_doc_subject = format!(
        "Ekovoz Felices ({}) | {} | CC-BY-SA-4.0",
        req.lang,
        if req.is_booklet { "Booklet 2-up" } else { "Sheets 1-up" }
    );
    let (doc_title, doc_subject) = crate::colophon_policy::resolve_pdf_info_metadata(
        req.colophon_mode,
        &raw_doc_title,
        &raw_doc_subject,
    );
    let title_hex = encode_pdf_utf16be_hex(&doc_title);
    let subject_hex = encode_pdf_utf16be_hex(&doc_subject);
    write_pdf_obj(
        &mut out,
        &mut offs,
        outlines_id,
        format!("<< /Type /Outlines /First {} 0 R /Last {} 0 R /Count 1 >>", outline_item_id, outline_item_id).as_bytes(),
    );
    write_pdf_obj(
        &mut out,
        &mut offs,
        outline_item_id,
        format!("<< /Title {} /Parent {} 0 R /Dest [ {} 0 R /Fit ] >>", title_hex, outlines_id, page_ids[0]).as_bytes(),
    );
    write_pdf_obj(
        &mut out,
        &mut offs,
        info_id,
        format!("<< /Title {} /Subject {} >>", title_hex, subject_hex).as_bytes(),
    );

    let xref_off = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", total_objs + 1).as_bytes());
    for off in &offs[1..] {
        out.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info {} 0 R >>\nstartxref\n{}\n%%EOF\n",
            total_objs + 1,
            info_id,
            xref_off
        )
        .as_bytes(),
    );

    if min_font_pt_used > 90.0 {
        min_font_pt_used = 12.0;
    }
    Ok(FelicesPdfOutput {
        pdf_bytes: out,
        logical_pages: logical_count,
        physical_pages: physical_page_ops.len(),
        min_font_pt_used,
        overflow_spills,
    })
}

fn encode_pdf_utf16be_hex(text: &str) -> String {
    let mut hex = String::with_capacity(6 + text.len() * 4);
    hex.push_str("<FEFF");
    for unit in text.encode_utf16() {
        hex.push_str(&format!("{:04X}", unit));
    }
    hex.push('>');
    hex
}

fn ttf_face_ps_name(ttf: &ttf_parser::Face<'_>) -> String {
    for rec in ttf.names() {
        if rec.name_id == ttf_parser::name_id::POST_SCRIPT_NAME {
            if let Some(s) = rec.to_string() {
                let clean: String = s
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                if !clean.is_empty() {
                    return clean;
                }
            }
        }
    }
    "EkovozFelices".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_bundled_charis_ttf() -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/assets/fonts/CharisSIL-Regular.ttf");
        std::fs::read(p).expect("CharisSIL-Regular.ttf must exist")
    }

    fn synthetic_gray_jpeg_with_sof(w: u16, h: u16, comps: u8) -> Vec<u8> {
        vec![
            0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08, (h >> 8) as u8, h as u8, (w >> 8) as u8,
            w as u8, comps, 0x01, 0x11, 0x00, 0xFF, 0xD9,
        ]
    }

    #[test]
    fn test_jpeg_sof_parser_extracts_grayscale_dimensions() {
        let jpg = synthetic_gray_jpeg_with_sof(2480, 3509, 1);
        let info = parse_jpeg_sof_dimensions(&jpg).expect("parse SOF0");
        assert_eq!(info.width, 2480);
        assert_eq!(info.height, 3509);
        assert_eq!(info.components, 1);
        assert!(!info.is_progressive);
    }

    #[test]
    fn test_autofit_enforces_cps_floors_and_spills_overflow() {
        let cfg_1up = FelicesFitParams::for_layout(false, false, false, 18.0);
        let cfg_2up = FelicesFitParams::for_layout(true, false, false, 18.0);
        assert!(cfg_1up.min_pt >= 11.0);
        assert!(cfg_2up.min_pt >= 8.0);

        let long_verse = "word ".repeat(60);
        let fit = fit_text_into_box(&long_verse, 180.0, 50.0, &cfg_1up, |s, pt| (s.len() as f64) * pt * 0.52);
        assert!(fit.font_pt >= 11.0, "Never drop below 11.0pt floor in 1-up");
        assert!(fit.overflow_tail.is_some(), "Overflow must spill cleanly to plate b without truncation");
    }

    #[test]
    fn test_ur_nastaliq_leading_and_compose_sheets_and_rtl_booklet() {
        let ur_cfg = FelicesFitParams::for_layout(false, true, true, 16.0);
        assert!((ur_cfg.leading_ratio - 1.65).abs() < 1e-6);

        let font = load_bundled_charis_ttf();
        let jpg = synthetic_gray_jpeg_with_sof(2480, 3509, 1);
        let mut plates = Vec::new();
        for i in 0..27usize {
            let is_verse = (4..=25).contains(&i);
            plates.push(FelicesPlateInput {
                plate_id: format!("{:04}", i + 1),
                jpeg_bytes: if i == 0 { Vec::new() } else { jpg.clone() },
                text: if is_verse { format!("Blessed verse plate {}", i + 1) } else { String::new() },
                reference: if is_verse { "5:3".to_string() } else { String::new() },
                mask: if is_verse {
                    Some(FelicesPlateMask {
                        x: 300.0,
                        y: 1550.0,
                        width: 1880.0,
                        height: 300.0,
                        align: "center".to_string(),
                        font_size: 17.0,
                    })
                } else {
                    None
                },
                paired_b_index: if is_verse && i % 2 == 1 && i + 1 < 26 { Some(i + 1) } else { None },
            });
        }
        let req_sheets = FelicesPdfRequest {
            lang: "es".to_string(),
            ui_locale: "es".to_string(),
            paper_code: 0,
            is_booklet: false,
            is_rtl: false,
            is_nastaliq: false,
            is_cursive: false,
            cover_title: "Mateo 5:1-12".to_string(),
            cover_subtitle: "Los Felices".to_string(),
            colophon_text: "ekovoz.github.io · CC-BY-SA-4.0".to_string(),
            colophon_mode: crate::colophon_policy::ColophonMode::PublicShare,
            primary_font_bytes: font.clone(),
            secondary_font_bytes: None,
            plates: plates.clone(),
        };
        let out_sheets = compose_felices_pdf(&req_sheets).expect("sheets pdf");
        assert_eq!(out_sheets.logical_pages, 28);
        assert_eq!(out_sheets.physical_pages, 28);
        assert!(out_sheets.min_font_pt_used >= 11.0);
        let s_str = String::from_utf8_lossy(&out_sheets.pdf_bytes);
        assert!(s_str.starts_with("%PDF-1.7"));
        assert!(s_str.contains("/Filter /DCTDecode"));
        assert!(s_str.contains("/FontFile2"));

        let mut req_booklet = req_sheets;
        req_booklet.is_booklet = true;
        req_booklet.is_rtl = true;
        req_booklet.paper_code = 1;
        req_booklet.secondary_font_bytes = Some(font);
        let out_booklet = compose_felices_pdf(&req_booklet).expect("booklet pdf");
        assert_eq!(out_booklet.logical_pages, 28);
        assert_eq!(out_booklet.physical_pages, 14);
        assert!(out_booklet.min_font_pt_used >= 8.0);
        let b_str = String::from_utf8_lossy(&out_booklet.pdf_bytes);
        assert!(b_str.contains("/F2 8 0 R"));

        // Verifica candado forense byte-a-byte en StealthZero (0 rastros en raw, UTF-16BE y FlateDecode)
        let mut req_stealth = req_booklet;
        req_stealth.cover_subtitle = "ekovoz.github.io".to_string();
        req_stealth.colophon_text = "ekovoz.github.io · archive.org/details/ekovoz".to_string();
        req_stealth.colophon_mode = crate::colophon_policy::ColophonMode::StealthZero;
        if let Some(last) = req_stealth.plates.last_mut() {
            last.text = "ekovoz.github.io".to_string();
        }
        let out_stealth = compose_felices_pdf(&req_stealth).expect("stealth pdf");
        crate::colophon_policy::audit_stealth_zero_pdf_bytes(&out_stealth.pdf_bytes)
            .expect("StealthZero PDF must contain 0 brand/URL markers in raw, UTF-16BE, or FlateDecode streams");
    }
}
