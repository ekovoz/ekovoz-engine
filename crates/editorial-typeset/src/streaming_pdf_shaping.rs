//! Capa Basal L0 Acíclica de Shaping BiDi/OpenType y Emisión de Glifos PDF (`SLICE-EKO-V2LFB-01..02`).
//!
//! Mantiene `out_deg = 0` respecto a `streaming_pdf_kernel` (compartida `1:1` entre `editorial-typeset`
//! y `ekovoz-player-wasm`) e implementa el selector tri-script `BodyFontSlot::{F1, F2, F4}` para evitar
//! glifos `<0000>` tofu y preservando runs coherentes cuando `/F1`, `/F2` y `/F4` coexisten en la misma línea.

use crate::edition_render_spec::is_braille_cell_char;
use crate::uax29_kinsoku_and_knuth_plass::is_dependent_mark_or_medial;
use std::collections::BTreeMap;
use subsetter::GlyphRemapper;
use unicode_bidi::{BidiInfo, Level};

/// Modo especial de maquetación para Ediciones `1..14`, `15` (`62%/38%`) y `16` (`45 mm` CC0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditionLayoutMode {
    Standard,
    Edition15Bilingual62_38,
    Edition16FieldNotebook45mm,
}

impl EditionLayoutMode {
    pub fn from_code(code: u8) -> Self {
        match code {
            1 | 15 => Self::Edition15Bilingual62_38,
            2 | 16 => Self::Edition16FieldNotebook45mm,
            _ => Self::Standard,
        }
    }
}

/// Resuelve las dimensiones físicas en puntos `(width_pt, height_pt, height_mm)` a partir de `paper_code`:
/// `0` = ISO A4 (`595.28 × 841.89`), `1` = US Letter (`612 × 792`), `2` = ISO A3 (`841.89 × 1190.55`),
/// `3` = Folio/Oficio (`612 × 936`), `4` = Braille B70 (`794.0 × 828.0`), bit `0x80` = Apaisado (`Landscape`).
#[inline]
pub fn resolve_paper_dimensions_from_code(paper_code: u8) -> (f64, f64, f64) {
    let is_landscape = (paper_code & 0x80) != 0;
    let base = paper_code & 0x7F;
    let (w, h, h_mm) = match base {
        1 => (612.0_f64, 792.0_f64, 279.4_f64),
        2 => (841.89_f64, 1190.55_f64, 420.0_f64),
        3 => (612.0_f64, 936.0_f64, 330.2_f64),
        4 => (794.0_f64, 828.0_f64, 292.1_f64),
        _ => (595.28_f64, 841.89_f64, 297.0_f64),
    };
    if is_landscape {
        (h, w, w * 25.4 / 72.0)
    } else {
        (w, h, h_mm)
    }
}

/// Resuelve `(logical_w_pt, logical_h_pt, physical_w_pt, physical_h_pt, spread_h_mm)` preservando
/// explícitamente el bit `0x80` apaisado (`Landscape`) bajo imposición `booklet_4n` (`SLICE-EKO-V2LB-09`).
#[inline]
pub fn resolve_session_page_geometry(
    paper_code: u8,
    booklet_4n: bool,
) -> (f64, f64, f64, f64, f64) {
    let (base_w_pt, base_h_pt, base_h_mm) = resolve_paper_dimensions_from_code(paper_code);
    if booklet_4n {
        let is_landscape = (paper_code & 0x80) != 0;
        let (sw, sh) = if is_landscape {
            (base_w_pt, base_h_pt)
        } else {
            (base_h_pt, base_w_pt)
        };
        (sw * 0.5, sh, sw, sh, sh * 25.4 / 72.0)
    } else {
        (base_w_pt, base_h_pt, base_w_pt, base_h_pt, base_h_mm)
    }
}

/// Emite celdas táctiles Braille vectoriales bajo geometría *Marburg Medium* (`2.5 mm` paso punto-a-punto,
/// `6.0 mm` paso entre celdas) directamente en operadores Bézier PDF sin pasar `U+2800..U+283F` por `.ttf` (`0` tofu).
pub(crate) fn emit_marburg_braille_vector_row(
    dot_masks: &[u8],
    start_x_pt: f64,
    baseline_y_pt: f64,
    out_buf: &mut String,
) -> f64 {
    const PT_PER_MM: f64 = 72.0 / 25.4;
    const DOT_PITCH_PT: f64 = 2.5 * PT_PER_MM;
    const CELL_ADVANCE_PT: f64 = 6.0 * PT_PER_MM;
    const RAISED_RADIUS_PT: f64 = 0.72 * PT_PER_MM;
    const GUIDE_RADIUS_PT: f64 = 0.34 * PT_PER_MM;
    const KAPPA: f64 = 0.552_284_75;
    if dot_masks.is_empty() {
        return 0.0;
    }
    out_buf.push_str("q\n");
    for (cell_idx, &mask) in dot_masks.iter().enumerate() {
        let cx_base = start_x_pt + (cell_idx as f64) * CELL_ADVANCE_PT;
        for col in 0..2u8 {
            let cx = cx_base + (col as f64) * DOT_PITCH_PT;
            for row in 0..3u8 {
                let cy = baseline_y_pt + ((2 - row) as f64) * DOT_PITCH_PT;
                let bit_idx = col * 3 + row;
                let raised = ((mask >> bit_idx) & 1) != 0;
                let r = if raised {
                    RAISED_RADIUS_PT
                } else {
                    GUIDE_RADIUS_PT
                };
                let k = r * KAPPA;
                if raised {
                    out_buf.push_str("0 g ");
                } else {
                    out_buf.push_str("0.32 w 0.76 G ");
                }
                out_buf.push_str(&format!(
                    "{:.2} {:.2} m {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c h {}\n",
                    cx + r, cy,
                    cx + r, cy + k, cx + k, cy + r, cx, cy + r,
                    cx - k, cy + r, cx - r, cy + k, cx - r, cy,
                    cx - r, cy - k, cx - k, cy - r, cx, cy - r,
                    cx + k, cy - r, cx + r, cy - k, cx + r, cy,
                    if raised { "f" } else { "S" }
                ));
            }
        }
    }
    out_buf.push_str("Q\n");
    2.0 * DOT_PITCH_PT + 14.0
}

pub struct StreamingFontSubsetState {
    pub remapper: GlyphRemapper,
    pub cid_to_unicode: BTreeMap<u16, String>,
    pub cid_widths_1000: BTreeMap<u16, i32>,
    pub upem: f64,
}

impl StreamingFontSubsetState {
    pub fn new(ttf_face: &ttf_parser::Face<'_>) -> Self {
        let upem = (ttf_face.units_per_em().max(1)) as f64;
        let mut cid_widths_1000 = BTreeMap::new();
        let w0 = ttf_face
            .glyph_hor_advance(ttf_parser::GlyphId(0))
            .map(|a| ((a as f64) * 1000.0 / upem).round() as i32)
            .unwrap_or(500);
        cid_widths_1000.insert(0, w0);
        Self {
            remapper: GlyphRemapper::new(),
            cid_to_unicode: BTreeMap::new(),
            cid_widths_1000,
            upem,
        }
    }

    pub fn build_w_array_pdf(&self, ttf_face: &ttf_parser::Face<'_>) -> String {
        let mut widths = Vec::with_capacity(self.remapper.num_gids() as usize);
        for (cid_idx, orig_gid) in self.remapper.remapped_gids().enumerate() {
            let cid = cid_idx as u16;
            let w = self.cid_widths_1000.get(&cid).copied().unwrap_or_else(|| {
                ttf_face
                    .glyph_hor_advance(ttf_parser::GlyphId(orig_gid))
                    .map(|a| ((a as f64) * 1000.0 / self.upem).round() as i32)
                    .unwrap_or(0)
            });
            widths.push(w.to_string());
        }
        format!("[ 0 [ {} ] ]", widths.join(" "))
    }

    pub fn build_tounicode_cmap_stream(&self) -> Vec<u8> {
        let mut cmap = String::with_capacity(512 + self.cid_to_unicode.len() * 28);
        cmap.push_str(
            "/CIDInit /ProcSet findresource begin\n\
             12 dict begin\n\
             begincmap\n\
             /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> def\n\
             /CMapName /EkovozTandaUTF16 def\n\
             /CMapType 2 def\n\
             1 begincodespacerange\n\
             <0000> <FFFF>\n\
             endcodespacerange\n",
        );
        let entries: Vec<(&u16, &String)> = self.cid_to_unicode.iter().collect();
        for chunk in entries.chunks(100) {
            cmap.push_str(&format!("{} beginbfchar\n", chunk.len()));
            for &(&cid, text) in chunk {
                let mut hex_utf16 = String::new();
                for ch in text.chars() {
                    let mut u16_buf = [0u16; 2];
                    for u in ch.encode_utf16(&mut u16_buf) {
                        hex_utf16.push_str(&format!("{:04X}", u));
                    }
                }
                if hex_utf16.is_empty() {
                    hex_utf16.push_str("0020");
                }
                cmap.push_str(&format!("<{:04X}> <{}>\n", cid, hex_utf16));
            }
            cmap.push_str("endbfchar\n");
        }
        cmap.push_str(
            "endcmap\n\
             CMapName currentdict /CMap defineresource pop\n\
             end\n\
             end\n",
        );
        cmap.into_bytes()
    }
}

/// Selector explícito de ranura tipográfica de cuerpo (`/F1` primaria, `/F2` puente/AT, `/F4` terciaria/NT).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BodyFontSlot {
    F1 = 1,
    F2 = 2,
    F4 = 4,
}

pub struct ShapedVisualGlyph {
    pub cid: u16,
    pub x_advance_1000: i32,
    pub default_w_1000: i32,
    pub x_offset_pt: f64,
    pub y_offset_pt: f64,
    pub is_word_space: bool,
    pub slot: BodyFontSlot,
}

#[inline]
fn is_inherited_or_combining_mark(ch: char) -> bool {
    is_dependent_mark_or_medial(ch)
        || matches!(
            ch as u32,
            0x0300..=0x036F
                | 0x0591..=0x05C7
                | 0x0610..=0x061A
                | 0x064B..=0x065F
                | 0x0670
                | 0x0900..=0x0903
                | 0x093A..=0x094F
                | 0x0951..=0x0957
                | 0x0962..=0x0963
                | 0x1AB0..=0x1AFF
                | 0x1DC0..=0x1DFF
                | 0x200C..=0x200D
                | 0xFE20..=0xFE2F
        )
}

#[inline]
fn is_greek_block_char(ch: char) -> bool {
    matches!(ch as u32, 0x0370..=0x03FF | 0x1F00..=0x1FFF)
}

#[inline]
fn font_has_full_greek_coverage(ttf: &ttf_parser::Face<'_>) -> bool {
    ttf.glyph_index('\u{03B1}').is_some() && ttf.glyph_index('\u{03BD}').is_some()
}

#[inline]
fn slot_ttf<'a>(
    slot: BodyFontSlot,
    f1_ttf: &'a ttf_parser::Face<'a>,
    f2_ttf: Option<&'a ttf_parser::Face<'a>>,
    f4_ttf: Option<&'a ttf_parser::Face<'a>>,
) -> Option<&'a ttf_parser::Face<'a>> {
    match slot {
        BodyFontSlot::F1 => Some(f1_ttf),
        BodyFontSlot::F2 => f2_ttf,
        BodyFontSlot::F4 => f4_ttf,
    }
}

#[inline]
fn resolve_char_slot(
    ch: char,
    cur_slot: BodyFontSlot,
    f1_ttf: &ttf_parser::Face<'_>,
    f2_ttf: Option<&ttf_parser::Face<'_>>,
    f4_ttf: Option<&ttf_parser::Face<'_>>,
    f1_is_complete_greek: bool,
) -> BodyFontSlot {
    if is_inherited_or_combining_mark(ch) {
        return cur_slot;
    }
    if ch.is_ascii() && !ch.is_ascii_alphanumeric() {
        if slot_ttf(cur_slot, f1_ttf, f2_ttf, f4_ttf).is_some_and(|t| t.glyph_index(ch).is_some())
        {
            return cur_slot;
        }
        for cand in [BodyFontSlot::F1, BodyFontSlot::F2, BodyFontSlot::F4] {
            if slot_ttf(cand, f1_ttf, f2_ttf, f4_ttf).is_some_and(|t| t.glyph_index(ch).is_some())
            {
                return cand;
            }
        }
        return cur_slot;
    }
    if is_greek_block_char(ch) && !f1_is_complete_greek {
        if f2_ttf.is_some_and(|t| t.glyph_index(ch).is_some()) {
            return BodyFontSlot::F2;
        }
        if f4_ttf.is_some_and(|t| t.glyph_index(ch).is_some()) {
            return BodyFontSlot::F4;
        }
    }
    if f1_ttf.glyph_index(ch).is_some() {
        BodyFontSlot::F1
    } else if f2_ttf.is_some_and(|t| t.glyph_index(ch).is_some()) {
        BodyFontSlot::F2
    } else if f4_ttf.is_some_and(|t| t.glyph_index(ch).is_some()) {
        BodyFontSlot::F4
    } else {
        cur_slot
    }
}

fn split_cmap_script_runs<'a>(
    run_slice: &'a str,
    f1_ttf: &ttf_parser::Face<'_>,
    f2_ttf: Option<&ttf_parser::Face<'_>>,
    f4_ttf: Option<&ttf_parser::Face<'_>>,
) -> Vec<(&'a str, BodyFontSlot)> {
    let f1_is_complete_greek = font_has_full_greek_coverage(f1_ttf);
    let mut cur_slot = run_slice
        .chars()
        .find_map(|c| {
            if is_inherited_or_combining_mark(c) || (c.is_ascii() && !c.is_ascii_alphanumeric()) {
                None
            } else if is_greek_block_char(c) && !f1_is_complete_greek {
                if f2_ttf.is_some_and(|t| t.glyph_index(c).is_some()) {
                    Some(BodyFontSlot::F2)
                } else if f4_ttf.is_some_and(|t| t.glyph_index(c).is_some()) {
                    Some(BodyFontSlot::F4)
                } else if f1_ttf.glyph_index(c).is_some() {
                    Some(BodyFontSlot::F1)
                } else {
                    None
                }
            } else if f1_ttf.glyph_index(c).is_some() {
                Some(BodyFontSlot::F1)
            } else if f2_ttf.is_some_and(|t| t.glyph_index(c).is_some()) {
                Some(BodyFontSlot::F2)
            } else if f4_ttf.is_some_and(|t| t.glyph_index(c).is_some()) {
                Some(BodyFontSlot::F4)
            } else {
                None
            }
        })
        .unwrap_or(BodyFontSlot::F1);

    let mut out = Vec::new();
    let mut start = 0usize;
    for (b_idx, ch) in run_slice.char_indices() {
        let next_slot = resolve_char_slot(
            ch,
            cur_slot,
            f1_ttf,
            f2_ttf,
            f4_ttf,
            f1_is_complete_greek,
        );
        if next_slot != cur_slot && b_idx > start {
            out.push((&run_slice[start..b_idx], cur_slot));
            start = b_idx;
        }
        cur_slot = next_slot;
    }
    if start < run_slice.len() {
        out.push((&run_slice[start..], cur_slot));
    }
    out
}

fn encode_utf16be_hex(text: &str) -> String {
    let mut hex = String::with_capacity(4 + text.len() * 4);
    hex.push_str("FEFF");
    for ch in text.chars() {
        let mut u16_buf = [0u16; 2];
        for u in ch.encode_utf16(&mut u16_buf) {
            hex.push_str(&format!("{:04X}", u));
        }
    }
    hex
}

fn assign_cluster_tounicode_safely(
    cid_to_unicode: &mut BTreeMap<u16, String>,
    cluster_txt: &str,
    cluster_glyphs: &[(u16, i32)],
) {
    if cluster_txt.is_empty() || cluster_glyphs.is_empty() {
        return;
    }
    if cluster_glyphs.len() == 1 {
        let cid = cluster_glyphs[0].0;
        let char_count = cluster_txt.chars().count();
        match cid_to_unicode.get(&cid) {
            None => {
                cid_to_unicode.insert(cid, cluster_txt.to_string());
            }
            Some(existing) if char_count == 1 && existing.chars().count() > 1 => {
                // D6-PDF: Exact 1:1 glyph->char wins over accidental ligature/cluster match
                cid_to_unicode.insert(cid, cluster_txt.to_string());
            }
            _ => {}
        }
        return;
    }

    // Clúster multi-glifo (p. ej. base + kasra/fatha/sukun): separa letras base vs marcas combinantes
    let mut bases: Vec<char> = Vec::new();
    let mut marks: Vec<char> = Vec::new();
    for ch in cluster_txt.chars() {
        if is_inherited_or_combining_mark(ch) {
            marks.push(ch);
        } else {
            bases.push(ch);
        }
    }

    let base_cids: Vec<u16> = cluster_glyphs
        .iter()
        .filter(|(_, adv)| *adv > 0)
        .map(|(c, _)| *c)
        .collect();
    let mark_cids: Vec<u16> = cluster_glyphs
        .iter()
        .filter(|(_, adv)| *adv == 0)
        .map(|(c, _)| *c)
        .collect();

    if !base_cids.is_empty() && !mark_cids.is_empty() && bases.len() == base_cids.len() {
        for (cid, ch) in base_cids.into_iter().zip(bases.into_iter()) {
            let s = ch.to_string();
            if cid_to_unicode
                .get(&cid)
                .is_none_or(|e| e.chars().count() > 1)
            {
                cid_to_unicode.insert(cid, s);
            }
        }
        if marks.len() == mark_cids.len() {
            for (cid, ch) in mark_cids.into_iter().zip(marks.into_iter()) {
                let s = ch.to_string();
                if cid_to_unicode
                    .get(&cid)
                    .is_none_or(|e| e.chars().count() > 1)
                {
                    cid_to_unicode.insert(cid, s);
                }
            }
        }
        return;
    }

    // Ligadura indivisible (p.ej. Lam-Alif لا): asigna todo el texto al primer glifo con avance > 0
    if let Some(&(first_cid, _)) = cluster_glyphs.iter().find(|(_, adv)| *adv > 0) {
        cid_to_unicode
            .entry(first_cid)
            .or_insert_with(|| cluster_txt.to_string());
    }
}

#[inline]
fn extract_ligature_aware_cluster_str<'a>(
    run_slice: &'a str,
    infos: &[rustybuzz::GlyphInfo],
    idx: usize,
    run_is_rtl: bool,
) -> &'a str {
    let cl_start = (infos[idx].cluster as usize).min(run_slice.len());
    let mut cl_end = run_slice.len();
    if !run_is_rtl {
        for next_info in infos.iter().skip(idx + 1) {
            let nc = (next_info.cluster as usize).min(run_slice.len());
            if nc > cl_start {
                cl_end = nc;
                break;
            }
        }
    } else {
        for prev_info in infos[..idx].iter().rev() {
            let pc = (prev_info.cluster as usize).min(run_slice.len());
            if pc > cl_start {
                cl_end = pc;
                break;
            }
        }
    }
    if cl_start < cl_end
        && run_slice.is_char_boundary(cl_start)
        && run_slice.is_char_boundary(cl_end)
    {
        &run_slice[cl_start..cl_end]
    } else {
        ""
    }
}

#[allow(clippy::too_many_arguments)]
pub fn shape_bidi_line_and_emit_pdf_bt(
    font_tag: &str,
    rb_face: &rustybuzz::Face<'_>,
    ttf_face: &ttf_parser::Face<'_>,
    state: &mut StreamingFontSubsetState,
    text: &str,
    is_rtl_para: bool,
    font_pt: f64,
    col_x_pt: f64,
    col_w_pt: f64,
    y_pt: f64,
    align_rtl_right: bool,
    out_buf: &mut String,
) {
    shape_bidi_line_and_emit_pdf_bt_justified(
        font_tag,
        rb_face,
        ttf_face,
        state,
        text,
        is_rtl_para,
        font_pt,
        col_x_pt,
        col_w_pt,
        y_pt,
        align_rtl_right,
        false,
        out_buf,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn shape_bidi_line_and_emit_pdf_bt_justified(
    font_tag: &str,
    rb_face: &rustybuzz::Face<'_>,
    ttf_face: &ttf_parser::Face<'_>,
    state: &mut StreamingFontSubsetState,
    text: &str,
    is_rtl_para: bool,
    font_pt: f64,
    col_x_pt: f64,
    col_w_pt: f64,
    y_pt: f64,
    align_rtl_right: bool,
    justify_spaces: bool,
    out_buf: &mut String,
) {
    shape_bidi_line_core(
        font_tag,
        rb_face,
        ttf_face,
        state,
        None,
        None,
        text,
        is_rtl_para,
        font_pt,
        col_x_pt,
        col_w_pt,
        y_pt,
        align_rtl_right,
        justify_spaces,
        0.0,
        out_buf,
    );
}

#[inline]
fn slot_pdf_font_tag<'a>(slot: BodyFontSlot, primary_tag: &'a str, f2_tag: &'a str) -> &'a str {
    match slot {
        BodyFontSlot::F1 => primary_tag,
        BodyFontSlot::F2 => f2_tag,
        BodyFontSlot::F4 => "F4",
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn shape_bidi_line_core(
    font_tag: &str,
    rb_face: &rustybuzz::Face<'_>,
    ttf_face: &ttf_parser::Face<'_>,
    state: &mut StreamingFontSubsetState,
    f2: Option<(
        &rustybuzz::Face<'_>,
        &ttf_parser::Face<'_>,
        &mut StreamingFontSubsetState,
    )>,
    f4: Option<(
        &rustybuzz::Face<'_>,
        &ttf_parser::Face<'_>,
        &mut StreamingFontSubsetState,
    )>,
    text: &str,
    is_rtl_para: bool,
    font_pt: f64,
    col_x_pt: f64,
    col_w_pt: f64,
    y_pt: f64,
    align_rtl_right: bool,
    justify_spaces: bool,
    tc_pt: f64,
    out_buf: &mut String,
) {
    shape_bidi_line_core_with_f2_tag(
        font_tag,
        "F2",
        rb_face,
        ttf_face,
        state,
        f2,
        f4,
        text,
        is_rtl_para,
        font_pt,
        col_x_pt,
        col_w_pt,
        y_pt,
        align_rtl_right,
        justify_spaces,
        tc_pt,
        out_buf,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn shape_bidi_line_core_with_f2_tag(
    font_tag: &str,
    f2_tag: &str,
    rb_face: &rustybuzz::Face<'_>,
    ttf_face: &ttf_parser::Face<'_>,
    state: &mut StreamingFontSubsetState,
    mut f2: Option<(
        &rustybuzz::Face<'_>,
        &ttf_parser::Face<'_>,
        &mut StreamingFontSubsetState,
    )>,
    mut f4: Option<(
        &rustybuzz::Face<'_>,
        &ttf_parser::Face<'_>,
        &mut StreamingFontSubsetState,
    )>,
    text: &str,
    is_rtl_para: bool,
    font_pt: f64,
    col_x_pt: f64,
    col_w_pt: f64,
    y_pt: f64,
    align_rtl_right: bool,
    justify_spaces: bool,
    tc_pt: f64,
    out_buf: &mut String,
) {
    let cleaned: String = text
        .chars()
        .filter(|&c| c != '\u{200B}' && !c.is_control() && !is_braille_cell_char(c))
        .collect();
    if cleaned.trim().is_empty() {
        return;
    }

    let base_level = if is_rtl_para {
        Level::rtl()
    } else {
        Level::ltr()
    };
    let bidi = BidiInfo::new(&cleaned, Some(base_level));
    let Some(para) = bidi.paragraphs.first() else {
        return;
    };
    let (levels, visual_runs) = bidi.visual_runs(para, para.range.clone());

    let mut shaped_glyphs: Vec<ShapedVisualGlyph> = Vec::with_capacity(cleaned.len());
    let mut total_advance_1000: i32 = 0;
    let mut space_glyph_count: usize = 0;

    let f1_is_complete_greek = font_has_full_greek_coverage(ttf_face);

    for run_range in visual_runs {
        if run_range.is_empty() {
            continue;
        }
        let run_slice = &cleaned[run_range.clone()];
        let run_is_rtl = levels[run_range.start].is_rtl();
        let f2_ttf_opt = f2.as_ref().map(|(_, t, _)| *t);
        let f4_ttf_opt = f4.as_ref().map(|(_, t, _)| *t);
        let needs_split = (f2_ttf_opt.is_some() || f4_ttf_opt.is_some())
            && run_slice.chars().any(|c| {
                !c.is_whitespace()
                    && ((ttf_face.glyph_index(c).is_none()
                        && (f2_ttf_opt.is_some_and(|t| t.glyph_index(c).is_some())
                            || f4_ttf_opt.is_some_and(|t| t.glyph_index(c).is_some())))
                        || (is_greek_block_char(c)
                            && !f1_is_complete_greek
                            && (f2_ttf_opt.is_some_and(|t| t.glyph_index(c).is_some())
                                || f4_ttf_opt.is_some_and(|t| t.glyph_index(c).is_some()))))
            });
        let mut sub_runs: Vec<(&str, BodyFontSlot)> = if needs_split {
            split_cmap_script_runs(run_slice, ttf_face, f2_ttf_opt, f4_ttf_opt)
        } else {
            vec![(run_slice, BodyFontSlot::F1)]
        };
        if run_is_rtl && sub_runs.len() > 1 {
            sub_runs.reverse();
        }

        for (sub_slice, slot) in sub_runs {
            let (act_rb, act_ttf, act_state): (
                &rustybuzz::Face<'_>,
                &ttf_parser::Face<'_>,
                &mut StreamingFontSubsetState,
            ) = match slot {
                BodyFontSlot::F2 => match f2.as_mut() {
                    Some((r, t, s)) => (*r, *t, *s),
                    None => (rb_face, ttf_face, state),
                },
                BodyFontSlot::F4 => match f4.as_mut() {
                    Some((r, t, s)) => (*r, *t, *s),
                    None => (rb_face, ttf_face, state),
                },
                BodyFontSlot::F1 => (rb_face, ttf_face, state),
            };
            let mut ubuf = rustybuzz::UnicodeBuffer::new();
            ubuf.set_cluster_level(rustybuzz::BufferClusterLevel::MonotoneCharacters);
            ubuf.push_str(sub_slice);
            ubuf.set_direction(if run_is_rtl {
                rustybuzz::Direction::RightToLeft
            } else {
                rustybuzz::Direction::LeftToRight
            });
            let glyph_buf = rustybuzz::shape(act_rb, &[], ubuf);
            let infos = glyph_buf.glyph_infos();
            let positions = glyph_buf.glyph_positions();
            let mut idx = 0usize;
            while idx < infos.len() {
                let cluster_id = infos[idx].cluster;
                let mut end_idx = idx + 1;
                while end_idx < infos.len() && infos[end_idx].cluster == cluster_id {
                    end_idx += 1;
                }
                let cluster_txt =
                    extract_ligature_aware_cluster_str(sub_slice, infos, idx, run_is_rtl);
                let mut cluster_cids_adv: Vec<(u16, i32)> = Vec::with_capacity(end_idx - idx);

                for sub_i in idx..end_idx {
                    let info = &infos[sub_i];
                    let pos = &positions[sub_i];
                    let orig_gid = info.glyph_id as u16;
                    let cid = act_state.remapper.remap(orig_gid);
                    let adv_1000 =
                        ((pos.x_advance as f64) * 1000.0 / act_state.upem).round() as i32;
                    let ttf_default_1000 = act_ttf
                        .glyph_hor_advance(ttf_parser::GlyphId(orig_gid))
                        .map(|a| ((a as f64) * 1000.0 / act_state.upem).round() as i32)
                        .unwrap_or(adv_1000);
                    let default_w_1000 = *act_state
                        .cid_widths_1000
                        .entry(cid)
                        .or_insert(if adv_1000 == 0 { 0 } else { ttf_default_1000 });
                    let is_word_space = cluster_txt == " " && sub_i == idx;
                    if is_word_space {
                        space_glyph_count += 1;
                    }
                    cluster_cids_adv.push((cid, adv_1000));
                    total_advance_1000 += adv_1000;
                    shaped_glyphs.push(ShapedVisualGlyph {
                        cid,
                        x_advance_1000: adv_1000,
                        default_w_1000,
                        x_offset_pt: ((pos.x_offset as f64) / act_state.upem) * font_pt,
                        y_offset_pt: ((pos.y_offset as f64) / act_state.upem) * font_pt,
                        is_word_space,
                        slot,
                    });
                }

                assign_cluster_tounicode_safely(
                    &mut act_state.cid_to_unicode,
                    cluster_txt,
                    &cluster_cids_adv,
                );
                idx = end_idx;
            }
        }
    }

    if shaped_glyphs.is_empty() {
        return;
    }

    let has_complex_marks =
        is_rtl_para || cleaned.chars().any(is_inherited_or_combining_mark);
    if has_complex_marks {
        let utf16_hex = encode_utf16be_hex(&cleaned);
        out_buf.push_str(&format!("/Span << /ActualText <{}> >> BDC\n", utf16_hex));
    }

    let has_gpos_offsets = shaped_glyphs
        .iter()
        .any(|g| g.x_offset_pt.abs() > 0.005 || g.y_offset_pt.abs() > 0.005);
    let tc_active = tc_pt > 0.001;
    let tc_count = if tc_active {
        if has_gpos_offsets {
            shaped_glyphs
                .iter()
                .filter(|g| g.x_advance_1000 > 0)
                .count()
        } else {
            shaped_glyphs.len()
        }
        .saturating_sub(1)
    } else {
        0
    };
    let line_width_pt = (total_advance_1000 as f64 / 1000.0) * font_pt + (tc_count as f64) * tc_pt;
    let slack_pt = col_w_pt - line_width_pt;
    let extra_per_space_1000: i32 = if justify_spaces
        && space_glyph_count >= 1
        && slack_pt > 0.25
        && slack_pt <= col_w_pt * 0.24
    {
        (((slack_pt / (space_glyph_count as f64)) / font_pt) * 1000.0).round() as i32
    } else {
        0
    };
    let justified_width_pt = line_width_pt
        + ((extra_per_space_1000 as f64 * space_glyph_count as f64) / 1000.0) * font_pt;
    let start_x_pt = if align_rtl_right {
        col_x_pt + (col_w_pt - justified_width_pt).max(0.0)
    } else {
        col_x_pt
    };

    if !has_gpos_offsets {
        let mut cur_slot = shaped_glyphs[0].slot;
        let first_tag = slot_pdf_font_tag(cur_slot, font_tag, f2_tag);
        out_buf.push_str("BT ");
        if tc_active {
            out_buf.push_str(&format!("{:.3} Tc ", tc_pt));
        }
        out_buf.push_str(&format!(
            "/{} {:.2} Tf {:.3} {:.3} Td [",
            first_tag, font_pt, start_x_pt, y_pt
        ));
        for g in &shaped_glyphs {
            if g.slot != cur_slot {
                cur_slot = g.slot;
                let nxt = slot_pdf_font_tag(cur_slot, font_tag, f2_tag);
                out_buf.push_str(&format!("] TJ /{} {:.2} Tf [", nxt, font_pt));
            }
            out_buf.push_str(&format!("<{:04X}>", g.cid));
            let extra = if g.is_word_space {
                extra_per_space_1000
            } else {
                0
            };
            let delta = g.default_w_1000 - (g.x_advance_1000 + extra);
            if delta != 0 {
                out_buf.push_str(&format!(" {} ", delta));
            }
        }
        if tc_active {
            out_buf.push_str("] TJ 0 Tc ET\n");
        } else {
            out_buf.push_str("] TJ ET\n");
        }
    } else {
        out_buf.push_str("BT ");
        if tc_active {
            out_buf.push_str(&format!("{:.3} Tc ", tc_pt));
        }
        let mut cur_slot: Option<BodyFontSlot> = None;
        let mut cur_tl_x = 0.0_f64;
        let mut cur_tl_y = 0.0_f64;
        let mut expected_x = start_x_pt;
        for g in &shaped_glyphs {
            if cur_slot != Some(g.slot) {
                cur_slot = Some(g.slot);
                let nxt = slot_pdf_font_tag(g.slot, font_tag, f2_tag);
                out_buf.push_str(&format!("/{} {:.2} Tf ", nxt, font_pt));
            }
            let target_x = expected_x + g.x_offset_pt;
            let target_y = y_pt + g.y_offset_pt;
            let dx = ((target_x - cur_tl_x) * 1000.0).round() / 1000.0;
            let dy = ((target_y - cur_tl_y) * 1000.0).round() / 1000.0;
            out_buf.push_str(&format!("{:.3} {:.3} Td <{:04X}> Tj ", dx, dy, g.cid));
            cur_tl_x += dx;
            cur_tl_y += dy;
            let extra_pt = if g.is_word_space {
                (extra_per_space_1000 as f64 / 1000.0) * font_pt
            } else {
                0.0
            };
            let step_tc = if tc_active && g.x_advance_1000 > 0 {
                tc_pt
            } else {
                0.0
            };
            expected_x += (g.x_advance_1000 as f64 / 1000.0) * font_pt + extra_pt + step_tc;
        }
        if tc_active {
            out_buf.push_str("0 Tc ET\n");
        } else {
            out_buf.push_str("ET\n");
        }
    }
    if has_complex_marks {
        out_buf.push_str("EMC\n");
    }
}

/// Detecta un prefijo de versículo inicial (`"GEN 1:1 ..."`, `"12 ..."`, `"[12] ..."`) para renderizar superíndice limpio.
pub(crate) fn split_verse_superscript_prefix(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with("=== ") {
        return None;
    }
    let mut parts = trimmed.splitn(3, ' ');
    let p0 = parts.next()?;
    let p1 = parts.next()?;
    if p0.len() >= 2
        && p0.len() <= 5
        && p0
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && let Some((ch_s, v_s)) = p1.split_once(':')
        && !ch_s.is_empty()
        && ch_s.chars().all(|c| c.is_ascii_digit())
        && !v_s.is_empty()
        && v_s.chars().all(|c| c.is_ascii_digit() || c == '-')
        && let Some(rest) = parts.next()
        && !rest.trim().is_empty()
    {
        return Some((v_s, rest.trim_start()));
    }
    if p0.len() <= 3
        && p0.chars().all(|c| c.is_ascii_digit())
        && let Some(idx) = trimmed.find(' ')
    {
        let rest = trimmed[idx + 1..].trim_start();
        if !rest.is_empty() {
            return Some((p0, rest));
        }
    }
    None
}

pub(crate) fn extract_header_label_from_line(raw_line: &str) -> Option<String> {
    let t = raw_line.trim();
    if t.starts_with("=== ") && t.ends_with(" ===") {
        return Some(t.trim_matches('=').trim().to_string());
    }
    if let Some(h2) = t.strip_prefix("## ") {
        let trimmed = h2.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    let mut sp = t.splitn(3, ' ');
    if let (Some(b), Some(cv)) = (sp.next(), sp.next())
        && b.len() >= 2
        && b.len() <= 5
        && b.chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && let Some((ch_s, _)) = cv.split_once(':')
        && ch_s.chars().all(|c| c.is_ascii_digit())
    {
        return Some(format!("{} {}", b, ch_s));
    }
    None
}

pub(crate) fn extract_running_header_label(raw_paras: &[&str]) -> Option<String> {
    for &p in raw_paras.iter().take(6) {
        if let Some(hdr) = extract_header_label_from_line(p) {
            return Some(hdr);
        }
    }
    None
}

/// Determina si una cadena de cornisa/encabezado es compatible con el subconjunto `/F3` pan-latino
/// `CharisSIL-Bold-Subset.ttf`. Fuera de latín, `StreamingPdfSession` preserva la fuente primaria del script
/// (`/F1`) aplicando énfasis vectorial PDF sin degradar ni sustituir glifos (`SLICE-EKO-V2LB-11`).
pub fn supports_latin_f3_bold_subset(text: &str) -> bool {
    !text.trim().is_empty()
        && text.chars().all(|c| {
            let cp = c as u32;
            c.is_ascii()
                || (0x00A0..=0x024F).contains(&cp)
                || cp == 0x02BC
                || (0x0300..=0x0332).contains(&cp)
                || (0x1E00..=0x1EFF).contains(&cp)
                || (0x2010..=0x203A).contains(&cp)
                || cp == 0x00B7
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d6_arabic_tounicode_assign_cluster_preserves_diacritics_without_contaminating() {
        let mut cmap = BTreeMap::new();
        // Primero aparece "إِ" (alif-hamza-below + kasra): kasra NO debe robar "إِ"
        assign_cluster_tounicode_safely(&mut cmap, "إِ", &[(2, 0), (1, 250)]);
        // Luego aparece "بِ" (ba + kasra compartiendo cid=2 para kasra)
        assign_cluster_tounicode_safely(&mut cmap, "بِ", &[(2, 0), (3, 420)]);
        assert_eq!(cmap.get(&1).map(String::as_str), Some("إ"));
        assert_eq!(cmap.get(&2).map(String::as_str), Some("ِ"));
        assert_eq!(cmap.get(&3).map(String::as_str), Some("ب"));
        assert!(encode_utf16be_hex("بِالنِّعْمَةِ").starts_with("FEFF06280650"));
    }

    #[cfg(feature = "native-typeset-pool")]
    #[test]
    fn test_rtl_mixed_font_subruns_preserve_visual_order() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let he_zst = std::fs::read(root.join("packs/fonts/NotoSansHebrew-Regular.ttf.zst"))
            .expect("read NotoSansHebrew-Regular.ttf.zst");
        let he_bytes = zstd::stream::decode_all(he_zst.as_slice()).expect("decode hebrew zst");
        let lat_bytes = include_bytes!("../../../web/assets/fonts/CharisSIL-Regular.ttf");

        let he_ttf = ttf_parser::Face::parse(&he_bytes, 0).expect("he ttf");
        let he_rb = rustybuzz::Face::from_slice(&he_bytes, 0).expect("he rb");
        let lat_ttf = ttf_parser::Face::parse(lat_bytes, 0).expect("lat ttf");
        let lat_rb = rustybuzz::Face::from_slice(lat_bytes, 0).expect("lat rb");

        let mut f1_state = StreamingFontSubsetState::new(&he_ttf);
        let mut f2_state = StreamingFontSubsetState::new(&lat_ttf);
        let mut out = String::new();
        shape_bidi_line_core_with_f2_tag(
            "F1",
            "F2",
            &he_rb,
            &he_ttf,
            &mut f1_state,
            Some((&lat_rb, &lat_ttf, &mut f2_state)),
            None,
            "דאס/ישוע.",
            true,
            11.5,
            40.0,
            300.0,
            700.0,
            false,
            false,
            0.0,
            &mut out,
        );
        // En RTL visual de izq->der, `.` (F2) se emite PRIMERO a la izquierda, luego `ישוע` (F1), `/` (F2) y `דאס` (F1) al final derecho.
        let dot_f2_pos = out.find("/F2 11.50 Tf").expect("F2 shift for leading left dot/slash");
        let f1_first_pos = out.find("/F1 11.50 Tf").expect("F1 shift");
        assert!(
            dot_f2_pos < f1_first_pos,
            "Visual left F2 punctuation (.) MUST emit before F1 Hebrew words in RTL: {out}"
        );
        assert!(
            f2_state.cid_to_unicode.values().any(|s| s == "."),
            "Period glyph must map in F2 ToUnicode"
        );
    }
}
