//! Kernel Basal `L0` de Composición PDF en Streaming de `1`-Pasada (`BlobParts[]`) sin `mmap`
//! (`SLICE-EKO-V2I-02` & `SLICE-EKO-V2I-08`, `D1-V2I = 1B+`, `D2-V2I = 2B+`, `ARB-EKOVOZ-102`).
//!
//! Compartido `1:1` entre `editorial-typeset` y `ekovoz-player-wasm` (`typeset-worker`):
//! - Referencias indirectas adelantadas `1..=22 0 R` (`ISO 32000-1 §7.3.10`) que permiten drenar
//!   cada tanda de páginas (`/Page + /Contents`) inmediatamente hacia `BlobParts[]` en JS manteniendo
//!   $M_{\text{RAM}} = \mathcal{O}(1) \le 6\text{ MiB}$ constantes incluso en Biblias continuas de `2,400+` páginas.
//! - Partición `Knuth-Plass` sobre avances reales `GlyphPosition::x_advance` (`hmtx + GPOS`), justificación
//!   exacta en `TJ`, `/ToUnicode` UTF-16BE multi-codepoint para ligaduras, `/F3` Bold en cornisas/títulos,
//!   `/F4` terciaria para tri-script (`Latn + Hebr + Grek`), superíndices de versículo, sangría poética,
//!   `UAX#9` BiDi por párrafo y formatos `A4/Letter/A3/Folio/Landscape`.

pub use crate::edition_render_spec::{
    EditionRenderSpec, brf_ascii_to_braille_dots, ext_flags as spec_ext_flags, flags as spec_flags,
    is_braille_cell_char, wrap_braille_dots_word_40,
};
pub use crate::streaming_pdf_serializer::{
    EmittedFontResource, assemble_single_fontfile2_pdf, strip_opentype_tables_in_memory,
    subset_strip_and_compress_font, write_pdf_flate_stream_obj, write_pdf_obj, zlib_compress_bytes,
};
pub use crate::streaming_pdf_shaping::{
    BodyFontSlot, EditionLayoutMode, ShapedVisualGlyph, StreamingFontSubsetState,
    resolve_paper_dimensions_from_code, resolve_session_page_geometry,
    shape_bidi_line_and_emit_pdf_bt, shape_bidi_line_and_emit_pdf_bt_justified,
    supports_latin_f3_bold_subset,
};
use crate::streaming_pdf_shaping::{
    emit_marburg_braille_vector_row, extract_header_label_from_line, extract_running_header_label,
    shape_bidi_line_core, split_verse_superscript_prefix,
};
pub use crate::uax29_kinsoku_and_knuth_plass::{
    WrappedLinePlan, compute_knuth_plass_line_breaks, compute_knuth_plass_line_breaks_shaper_pt,
    compute_knuth_plass_line_breaks_typed, is_cjk_ideograph_or_kana, is_dependent_mark_or_medial,
    is_kinsoku_no_start_line, is_se_asian_spaceless_base, tokenize_uax29_akshara_and_kinsoku,
};
use unicode_bidi::{BidiInfo, Level};

/// Techo estricto de páginas físicas por Tanda individual (`<= 50` páginas cuando se solicita acotado).
pub const MAX_PAGES_PER_TANDA: usize = 50;
/// Techo físico de memoria de trabajo en `StreamingPdfSession` (`8 MiB = 8,388,608` bytes).
pub const MAX_STREAMING_SESSION_RAM_BYTES: usize = 8 * 1024 * 1024;
/// ID del primer objeto dinámico de página/XObject tras reservar `1..=22` para `/Catalog`, `/Pages` y `/F1..F4`.
pub(crate) const STREAMED_FIRST_DYNAMIC_OBJ_ID: usize = 23;

/// Sesión multi-tanda acotada en memoria ($M_{\text{RAM}} \le 8\text{ MiB}$, `D1-V2I = 1B+`).
/// Soporta tanto finalización en memoria (`finish`) como drenaje incremental de `1`-pasada
/// hacia `BlobParts[]` en JS (`drain_tanda_pdf_chunk` + `finish_streamed_tail`) con `<= 6 MiB` constantes.
pub struct StreamingPdfSession {
    pub(crate) primary_font_bytes: Vec<u8>,
    pub(crate) secondary_font_bytes: Option<Vec<u8>>,
    pub(crate) heading_font_bytes: Option<Vec<u8>>,
    pub(crate) tertiary_font_bytes: Option<Vec<u8>>,
    pub(crate) f1_state: StreamingFontSubsetState,
    pub(crate) f2_state: Option<StreamingFontSubsetState>,
    pub(crate) f3_state: Option<StreamingFontSubsetState>,
    pub(crate) f4_state: Option<StreamingFontSubsetState>,
    columns: u8,
    pub(crate) paper_code: u8,
    pub(crate) is_rtl: bool,
    pub(crate) booklet_4n: bool,
    font_tenths_pt: u16,
    layout_mode: EditionLayoutMode,
    pub(crate) render_spec: EditionRenderSpec,
    pub(crate) compressed_page_streams: Vec<Vec<u8>>,
    pub(crate) logical_pages_for_4n: Vec<String>,
    peak_working_bytes: usize,
    pub(crate) streamed_mode_active: bool,
    pub(crate) streamed_byte_cursor: usize,
    pub(crate) streamed_dynamic_offsets: Vec<usize>,
    pub(crate) streamed_page_obj_ids: Vec<usize>,
    pub(crate) outline_entries: Vec<(String, usize)>,
}

impl StreamingPdfSession {
    #[allow(clippy::too_many_arguments)]
    pub fn begin_with_render_spec(
        primary_font_bytes: &[u8],
        secondary_font_bytes: Option<&[u8]>,
        heading_font_bytes: Option<&[u8]>,
        spec: EditionRenderSpec,
        is_rtl: bool,
        booklet_4n: bool,
    ) -> Result<Self, &'static str> {
        let layout_mode = match spec.edition_id {
            6 | 15 => EditionLayoutMode::Edition15Bilingual62_38,
            7 | 16 => EditionLayoutMode::Edition16FieldNotebook45mm,
            _ => EditionLayoutMode::Standard,
        };
        let cols = if spec.columns > 0 { spec.columns } else { 2 };
        let font_tenths = if spec.font_tenths_pt > 0 {
            spec.font_tenths_pt
        } else {
            95
        };
        let mut sess = Self::begin_with_paper_code(
            primary_font_bytes,
            secondary_font_bytes,
            heading_font_bytes,
            cols,
            spec.paper_code,
            is_rtl,
            booklet_4n,
            font_tenths,
            layout_mode,
        )?;
        sess.render_spec = spec;
        Ok(sess)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn begin_with_paper_code(
        primary_font_bytes: &[u8],
        secondary_font_bytes: Option<&[u8]>,
        heading_font_bytes: Option<&[u8]>,
        columns: u8,
        paper_code: u8,
        is_rtl: bool,
        booklet_4n: bool,
        font_tenths_pt: u16,
        layout_mode: EditionLayoutMode,
    ) -> Result<Self, &'static str> {
        let f1_ttf =
            ttf_parser::Face::parse(primary_font_bytes, 0).map_err(|_| "invalid_f1_ttf")?;
        let f1_state = StreamingFontSubsetState::new(&f1_ttf);

        let (sec_owned, f2_state) =
            if let Some(f2_raw) = secondary_font_bytes.filter(|b| b.len() >= 64) {
                let ttf = ttf_parser::Face::parse(f2_raw, 0).map_err(|_| "invalid_f2_ttf")?;
                (
                    Some(f2_raw.to_vec()),
                    Some(StreamingFontSubsetState::new(&ttf)),
                )
            } else {
                (None, None)
            };

        let (head_owned, f3_state) =
            if let Some(f3_raw) = heading_font_bytes.filter(|b| b.len() >= 64) {
                let ttf = ttf_parser::Face::parse(f3_raw, 0).map_err(|_| "invalid_f3_ttf")?;
                (
                    Some(f3_raw.to_vec()),
                    Some(StreamingFontSubsetState::new(&ttf)),
                )
            } else {
                (None, None)
            };

        let base_ram = primary_font_bytes.len()
            + sec_owned.as_ref().map_or(0, Vec::len)
            + head_owned.as_ref().map_or(0, Vec::len);
        if base_ram > MAX_STREAMING_SESSION_RAM_BYTES * 4 {
            return Err("font_ram_exceeds_ceiling");
        }

        let default_spec = match layout_mode {
            EditionLayoutMode::Edition15Bilingual62_38 => EditionRenderSpec::from_edition_id(15),
            EditionLayoutMode::Edition16FieldNotebook45mm => EditionRenderSpec::from_edition_id(16),
            EditionLayoutMode::Standard => EditionRenderSpec::from_edition_id(0),
        };

        Ok(Self {
            primary_font_bytes: primary_font_bytes.to_vec(),
            secondary_font_bytes: sec_owned,
            heading_font_bytes: head_owned,
            tertiary_font_bytes: None,
            f1_state,
            f2_state,
            f3_state,
            f4_state: None,
            columns,
            paper_code,
            is_rtl,
            booklet_4n,
            font_tenths_pt,
            layout_mode,
            render_spec: default_spec,
            compressed_page_streams: Vec::new(),
            logical_pages_for_4n: Vec::new(),
            peak_working_bytes: base_ram,
            streamed_mode_active: false,
            streamed_byte_cursor: 0,
            streamed_dynamic_offsets: Vec::new(),
            streamed_page_obj_ids: Vec::new(),
            outline_entries: Vec::new(),
        })
    }

    pub(crate) fn push_outline_entry_into(
        outline_entries: &mut Vec<(String, usize)>,
        render_spec: EditionRenderSpec,
        raw_title: &str,
        page_idx_0based: usize,
    ) {
        if !render_spec.has_ext_flag(spec_ext_flags::OUTLINE_BOOKMARKS) {
            return;
        }
        if outline_entries.len() >= 256 {
            return;
        }
        let clean = raw_title
            .trim()
            .trim_start_matches('=')
            .trim_end_matches('=')
            .trim_start_matches('#')
            .trim();
        if clean.is_empty() {
            return;
        }
        if outline_entries
            .last()
            .is_some_and(|(prev, p)| prev == clean && *p == page_idx_0based)
        {
            return;
        }
        outline_entries.push((clean.to_string(), page_idx_0based));
    }

    pub fn peak_working_bytes(&self) -> usize {
        self.peak_working_bytes
    }

    pub fn total_emitted_pages(&self) -> usize {
        self.streamed_page_obj_ids.len() + self.compressed_page_streams.len()
    }

    /// Adjunta la fuente terciaria `/F4` (`EBGaramond-Greek-Biblical.ttf` o `Cardo-Hebrew-Biblical.ttf`)
    /// para composición tri-script (`Latn + Hebr + Grek`) en la misma línea sin degradación (`SLICE-EKO-V2LFB-03`).
    pub fn attach_tertiary_font(
        &mut self,
        tertiary_font_bytes: &[u8],
    ) -> Result<(), &'static str> {
        if tertiary_font_bytes.len() < 64 {
            return Err("invalid_f4_ttf");
        }
        let f4_ttf = ttf_parser::Face::parse(tertiary_font_bytes, 0).map_err(|_| "invalid_f4_ttf")?;
        let next_ram = self.primary_font_bytes.len()
            + self.secondary_font_bytes.as_ref().map_or(0, Vec::len)
            + self.heading_font_bytes.as_ref().map_or(0, Vec::len)
            + tertiary_font_bytes.len();
        if next_ram > MAX_STREAMING_SESSION_RAM_BYTES * 4 {
            return Err("font_ram_exceeds_ceiling");
        }
        self.f4_state = Some(StreamingFontSubsetState::new(&f4_ttf));
        self.tertiary_font_bytes = Some(tertiary_font_bytes.to_vec());
        if next_ram > self.peak_working_bytes {
            self.peak_working_bytes = next_ram;
        }
        Ok(())
    }

    /// Compone una tanda adicional con `Knuth-Plass` sobre `x_advance` (`hmtx + GPOS`), justificación,
    /// cornisas corrientes (`/F3` o `/F1`), superíndices de versículo y sangría poética.
    pub fn push_tanda(
        &mut self,
        utf8_text: &str,
        bridge_utf8_text: Option<&str>,
        max_pages_this_tanda: usize,
    ) -> Result<usize, &'static str> {
        let f1_ttf =
            ttf_parser::Face::parse(&self.primary_font_bytes, 0).map_err(|_| "invalid_f1_ttf")?;
        let f1_rb =
            rustybuzz::Face::from_slice(&self.primary_font_bytes, 0).ok_or("invalid_f1_rb")?;

        let f2_faces = if let Some(ref f2_raw) = self.secondary_font_bytes {
            let ttf = ttf_parser::Face::parse(f2_raw, 0).map_err(|_| "invalid_f2_ttf")?;
            let rb = rustybuzz::Face::from_slice(f2_raw, 0).ok_or("invalid_f2_rb")?;
            Some((ttf, rb))
        } else {
            None
        };

        let f3_faces = if let Some(ref f3_raw) = self.heading_font_bytes {
            let ttf = ttf_parser::Face::parse(f3_raw, 0).map_err(|_| "invalid_f3_ttf")?;
            let rb = rustybuzz::Face::from_slice(f3_raw, 0).ok_or("invalid_f3_rb")?;
            Some((ttf, rb))
        } else {
            None
        };

        let f4_faces = if let Some(ref f4_raw) = self.tertiary_font_bytes {
            let ttf = ttf_parser::Face::parse(f4_raw, 0).map_err(|_| "invalid_f4_ttf")?;
            let rb = rustybuzz::Face::from_slice(f4_raw, 0).ok_or("invalid_f4_rb")?;
            Some((ttf, rb))
        } else {
            None
        };

        let spec = self.render_spec;
        let is_bilingual = (self.layout_mode == EditionLayoutMode::Edition15Bilingual62_38
            || spec.edition_id == 6
            || bridge_utf8_text.is_some_and(|s| !s.trim().is_empty()))
            && f2_faces.is_some()
            && bridge_utf8_text.is_some_and(|s| !s.trim().is_empty());

        let is_field_45mm = self.layout_mode == EditionLayoutMode::Edition16FieldNotebook45mm
            || spec.edition_id == 7;

        let (logical_w_pt, logical_h_pt, _, _, _) =
            resolve_session_page_geometry(self.paper_code, self.booklet_4n);

        let is_braille_paper = (self.paper_code & 0x7F) == 4
            || spec.has_flag(crate::edition_render_spec::flags::BRAILLE_B70_40);
        let is_high_contrast =
            spec.has_flag(crate::edition_render_spec::flags::HIGH_CONTRAST_PURE_BLACK);
        let allow_justify = !spec.has_flag(crate::edition_render_spec::flags::RAGGED_RIGHT);
        let cols = if is_bilingual || is_field_45mm || is_braille_paper {
            1usize
        } else {
            (self.columns as usize).clamp(1, 3)
        };
        let raw_font_pt = ((self.font_tenths_pt as f64) / 10.0).clamp(7.5, 24.0);
        let font_pt = if is_high_contrast {
            raw_font_pt.max(18.0)
        } else {
            raw_font_pt
        };
        let leading_mult = if spec.leading_pct > 0 {
            (spec.leading_pct as f64) / 100.0
        } else if is_braille_paper {
            1.78
        } else if is_field_45mm {
            1.75
        } else if font_pt >= 16.0 {
            1.50
        } else {
            1.34
        };
        let line_height_pt = if is_braille_paper {
            (10.0_f64 * 72.0 / 25.4).max(font_pt * leading_mult)
        } else {
            (font_pt * leading_mult).max(10.0)
        };
        let mm_to_pt = |mm: u8, fallback_pt: f64| -> f64 {
            if mm > 0 {
                (mm as f64) * 72.0 / 25.4
            } else {
                fallback_pt
            }
        };
        let margin_left_pt = if self.booklet_4n {
            24.0
        } else {
            mm_to_pt(spec.inner_margin_mm, 42.0)
        };
        let outer_margin_pt = if self.booklet_4n {
            24.0
        } else {
            mm_to_pt(spec.outer_margin_mm, 42.0)
        };
        let margin_right_pt = if is_field_45mm {
            127.56
        } else {
            outer_margin_pt
        };
        let margin_y_pt = if self.booklet_4n {
            32.0
        } else {
            mm_to_pt(spec.top_margin_mm, 46.0)
        };
        let mirror_margins =
            spec.has_flag(crate::edition_render_spec::flags::MIRROR_MARGINS) && !is_field_45mm;
        let is_rtl_session = self.is_rtl;
        let is_booklet_session = self.booklet_4n;
        let page_margin_left_pt = |page_seq_1based: usize| -> f64 {
            if !mirror_margins || is_booklet_session {
                return margin_left_pt;
            }
            let inner_is_left = (page_seq_1based % 2 == 1) ^ is_rtl_session;
            if inner_is_left {
                margin_left_pt
            } else {
                outer_margin_pt
            }
        };
        let gutter_pt = 14.0;
        let usable_w_pt = (logical_w_pt
            - margin_left_pt
            - margin_right_pt
            - ((cols.saturating_sub(1)) as f64) * gutter_pt)
            .max(110.0);
        let col_w_pt = usable_w_pt / (cols as f64);
        let lines_per_col =
            (((logical_h_pt - 2.0 * margin_y_pt - 20.0) / line_height_pt).floor() as usize).max(10);

        let f1_has_ascii = f1_ttf.glyph_index('A').is_some() && f1_ttf.glyph_index('1').is_some();

        let raw_lines: Vec<&str> = utf8_text.lines().filter(|s| !s.trim().is_empty()).collect();
        let raw_paras: Vec<&str> = raw_lines.iter().map(|s| s.trim()).collect();
        let bridge_paras: Vec<&str> = bridge_utf8_text
            .unwrap_or("")
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();

        let mut active_running_header = extract_running_header_label(&raw_paras);

        let mut pages_added = 0usize;
        let mut cur_col = 0usize;
        let mut cur_line_in_col = 0usize;
        let mut cur_page_buf = String::with_capacity(10 * 1024);

        let emit_page_chrome =
            |buf: &mut String,
             page_seq_1based: usize,
             running_hdr: Option<&str>,
             f3_opt: Option<&(ttf_parser::Face<'_>, rustybuzz::Face<'_>)>,
             f3_st_opt: Option<&mut StreamingFontSubsetState>,
             f1_st: &mut StreamingFontSubsetState| {
                let page_left_pt = page_margin_left_pt(page_seq_1based);
                if is_high_contrast {
                    let rule_w = ((spec.rule_width_hundredths_pt as f64) / 100.0).max(0.90);
                    let rule_y = logical_h_pt - margin_y_pt;
                    buf.push_str(&format!(
                        "0 0 0 rg 0 0 0 RG {:.2} w q {:.2} {:.2} m {:.2} {:.2} l S Q\n",
                        rule_w,
                        page_left_pt,
                        rule_y,
                        page_left_pt + usable_w_pt,
                        rule_y
                    ));
                }
                if spec.has_flag(crate::edition_render_spec::flags::COLLATION_M8) {
                    let m_steps = (spec.collation_step as usize).max(8);
                    let step_idx = page_seq_1based.saturating_sub(1) % m_steps;
                    let inner_is_left = (page_seq_1based % 2 == 1) ^ is_rtl_session;
                    let spine_x = if inner_is_left {
                        2.0
                    } else {
                        logical_w_pt - 8.0
                    };
                    let step_y =
                        (logical_h_pt - margin_y_pt - 36.0 - (step_idx as f64) * 28.0).max(24.0);
                    buf.push_str(&format!(
                        "q 0 0 0 rg {:.2} {:.2} 6.00 12.00 re f Q\n",
                        spine_x, step_y
                    ));
                }
                if let Some(hdr_lbl) = running_hdr {
                    let hdr_text = format!("{}  ·  {}", hdr_lbl, page_seq_1based);
                    let hdr_y = logical_h_pt - margin_y_pt + 6.0;
                    if let (Some((f3_t, f3_r)), Some(f3_s)) = (f3_opt, f3_st_opt)
                        && supports_latin_f3_bold_subset(&hdr_text)
                        && hdr_text
                            .chars()
                            .all(|c| c.is_ascii() || f3_t.glyph_index(c).is_some())
                    {
                        shape_bidi_line_and_emit_pdf_bt(
                            "F3",
                            f3_r,
                            f3_t,
                            f3_s,
                            &hdr_text,
                            false,
                            (font_pt - 1.2).clamp(7.0, 11.0),
                            page_left_pt,
                            usable_w_pt,
                            hdr_y,
                            false,
                            buf,
                        );
                    } else if f1_has_ascii
                        || hdr_text
                            .chars()
                            .any(|c| !c.is_whitespace() && f1_ttf.glyph_index(c).is_some())
                    {
                        let sanitized_hdr: String = hdr_text
                            .chars()
                            .filter_map(|c| {
                                if c == '·' && f1_ttf.glyph_index(c).is_none() {
                                    if f1_ttf.glyph_index('|').is_some() {
                                        Some('|')
                                    } else if f1_ttf.glyph_index('-').is_some() {
                                        Some('-')
                                    } else {
                                        Some(' ')
                                    }
                                } else if c.is_whitespace() || f1_ttf.glyph_index(c).is_some() {
                                    Some(c)
                                } else {
                                    None
                                }
                            })
                            .collect();
                        let hdr_script_lbl = if sanitized_hdr.trim().is_empty() {
                            format!("{}", page_seq_1based)
                        } else {
                            sanitized_hdr
                        };
                        let hdr_rtl = hdr_script_lbl
                            .chars()
                            .any(|c| ('\u{0590}'..='\u{08FF}').contains(&c));
                        buf.push_str("q 2 Tr 0.28 w ");
                        shape_bidi_line_and_emit_pdf_bt(
                            "F1",
                            &f1_rb,
                            &f1_ttf,
                            f1_st,
                            &hdr_script_lbl,
                            hdr_rtl,
                            (font_pt - 1.2).clamp(7.0, 11.0),
                            page_left_pt,
                            usable_w_pt,
                            hdr_y,
                            hdr_rtl,
                            buf,
                        );
                        buf.push_str("0 Tr Q\n");
                    }
                }
                if is_field_45mm {
                    let sep_x = logical_w_pt - margin_right_pt + 8.0;
                    buf.push_str(&format!(
                        "q 0.85 w 0.25 G {:.2} {:.2} m {:.2} {:.2} l S ",
                        sep_x,
                        margin_y_pt,
                        sep_x,
                        logical_h_pt - margin_y_pt
                    ));
                    let note_x0 = sep_x + 8.0;
                    let note_x1 = logical_w_pt - 18.0;
                    let mut gy = logical_h_pt - margin_y_pt - 18.0;
                    while gy >= margin_y_pt + 12.0 {
                        buf.push_str(&format!(
                            "0.80 w 0.45 G {:.2} {:.2} m {:.2} {:.2} l S ",
                            note_x0, gy, note_x1, gy
                        ));
                        gy -= 18.0;
                    }
                    buf.push_str("Q\n");
                }
            };

        let base_page_seq = self.total_emitted_pages() + self.logical_pages_for_4n.len() + 1;
        emit_page_chrome(
            &mut cur_page_buf,
            base_page_seq,
            active_running_header.as_deref(),
            f3_faces.as_ref(),
            self.f3_state.as_mut(),
            &mut self.f1_state,
        );

        let logical_cap_this_tanda = if max_pages_this_tanda == 0 {
            usize::MAX
        } else if self.booklet_4n {
            max_pages_this_tanda * 2
        } else {
            max_pages_this_tanda
        };

        let default_bidi_lvl = if self.is_rtl {
            Level::rtl()
        } else {
            Level::ltr()
        };
        let mut pending_drop_cap_after_heading = false;

        'para_loop: for (p_idx, &raw_untrimmed) in raw_lines.iter().enumerate() {
            let para = raw_untrimmed.trim();
            let is_poetry_para = raw_untrimmed.starts_with("  ") || raw_untrimmed.starts_with('\t');
            let poetry_indent_pt = if is_poetry_para { 11.0 } else { 0.0 };
            let is_heading_line =
                (para.starts_with("=== ") && para.ends_with(" ===")) || para.starts_with("## ");
            if is_heading_line {
                if let Some(lbl) = extract_header_label_from_line(para) {
                    active_running_header = Some(lbl);
                }
                let heading_page_0 = base_page_seq.saturating_sub(1) + pages_added;
                Self::push_outline_entry_into(
                    &mut self.outline_entries,
                    self.render_spec,
                    para,
                    heading_page_0,
                );
                pending_drop_cap_after_heading = true;
            } else if let Some(lbl) = extract_header_label_from_line(para) {
                active_running_header = Some(lbl);
            }

            // Nivel BiDi UAX #9 evaluado a nivel de párrafo completo antes de partir en líneas
            let para_bidi = BidiInfo::new(para, Some(default_bidi_lvl));
            let para_is_rtl = para_bidi
                .paragraphs
                .first()
                .map_or(self.is_rtl, |bp| bp.level.is_rtl());

            let (verse_sup_opt, body_para) =
                if !is_heading_line && (f1_has_ascii || f2_faces.is_some()) {
                    match split_verse_superscript_prefix(para) {
                        Some((v_num, rest)) => (Some(v_num), rest),
                        None => (None, para),
                    }
                } else {
                    (None, para)
                };

            let drop_cap_spec: Option<(String, &str, f64, f64, bool)> =
                if pending_drop_cap_after_heading
                    && !is_heading_line
                    && !is_poetry_para
                    && !is_bilingual
                    && !is_field_45mm
                    && !para_is_rtl
                    && f1_has_ascii
                {
                    pending_drop_cap_after_heading = false;
                    let mut chars_it = body_para.chars();
                    if let Some(first_ch) = chars_it.next()
                        && first_ch.is_alphabetic()
                        && !chars_it.as_str().trim_start().is_empty()
                    {
                        let rest_str = chars_it.as_str().trim_start();
                        let drop_str = first_ch.to_string();
                        let drop_pt = (font_pt * 2.05).clamp(15.0, 38.0);
                        let use_f3 = f3_faces
                            .as_ref()
                            .is_some_and(|(f3_t, _)| f3_t.glyph_index(first_ch).is_some());
                        let (drop_rb_ref, drop_upem) = if use_f3
                            && let (Some((_, f3_r)), Some(f3_s)) =
                                (f3_faces.as_ref(), self.f3_state.as_ref())
                        {
                            (f3_r, f3_s.upem)
                        } else {
                            (&f1_rb, self.f1_state.upem)
                        };
                        let mut d_ubuf = rustybuzz::UnicodeBuffer::new();
                        d_ubuf.push_str(&drop_str);
                        d_ubuf.set_direction(rustybuzz::Direction::LeftToRight);
                        let d_shaped = rustybuzz::shape(drop_rb_ref, &[], d_ubuf);
                        let d_adv_units: i64 = d_shaped
                            .glyph_positions()
                            .iter()
                            .map(|p| p.x_advance as i64)
                            .sum();
                        let raw_adv = ((d_adv_units as f64) / drop_upem.max(1.0) * drop_pt)
                            .max(font_pt * 0.8);
                        let drop_adv_pt = (raw_adv + 3.5)
                            .clamp(font_pt * 1.15, (col_w_pt * 0.38).max(font_pt * 1.2));
                        Some((drop_str, rest_str, drop_pt, drop_adv_pt, use_f3))
                    } else {
                        None
                    }
                } else {
                    if !is_heading_line && !para.trim().is_empty() {
                        pending_drop_cap_after_heading = false;
                    }
                    None
                };

            let sup_reserve_pt = if verse_sup_opt.is_some() {
                font_pt * 1.15
            } else {
                0.0
            };
            let drop_reserve_pt = drop_cap_spec.as_ref().map_or(0.0, |spec| spec.3);
            let body_for_wrap = drop_cap_spec.as_ref().map_or(body_para, |spec| spec.1);
            let strict_knuth_pad_pt = if spec.has_ext_flag(spec_ext_flags::KNUTH_PLASS_STRICT) {
                1.5
            } else {
                0.0
            };
            let eff_maternal_w_pt = if is_bilingual {
                (usable_w_pt * 0.62 - gutter_pt * 0.5 - sup_reserve_pt - strict_knuth_pad_pt)
                    .max(72.0)
            } else {
                (col_w_pt - sup_reserve_pt - drop_reserve_pt - strict_knuth_pad_pt).max(52.0)
            };

            let mut exhausted_page_cap = false;
            macro_rules! advance_col_or_flush_page {
                () => {
                    if cur_line_in_col >= lines_per_col {
                        cur_col += 1;
                        cur_line_in_col = 0;
                        if cur_col >= cols {
                            if self.booklet_4n {
                                self.logical_pages_for_4n
                                    .push(std::mem::take(&mut cur_page_buf));
                            } else {
                                let comp = zlib_compress_bytes(cur_page_buf.as_bytes())
                                    .map_err(|_| "zlib_err")?;
                                self.compressed_page_streams.push(comp);
                                cur_page_buf.clear();
                            }
                            pages_added += 1;
                            cur_col = 0;
                            if pages_added >= logical_cap_this_tanda {
                                exhausted_page_cap = true;
                            } else {
                                emit_page_chrome(
                                    &mut cur_page_buf,
                                    base_page_seq + pages_added,
                                    active_running_header.as_deref(),
                                    f3_faces.as_ref(),
                                    self.f3_state.as_mut(),
                                    &mut self.f1_state,
                                );
                            }
                        }
                    }
                };
            }

            let ink_caption_owned = if is_braille_paper
                || body_for_wrap
                    .chars()
                    .any(crate::edition_render_spec::is_braille_cell_char)
                || body_for_wrap.contains("[BRF:")
            {
                const BRAILLE_CELL_ADV_PT: f64 = 6.0 * 72.0 / 25.4;
                let cells_per_row =
                    ((col_w_pt / BRAILLE_CELL_ADV_PT).floor() as usize).clamp(8, 40);
                let braille_rows = crate::edition_render_spec::wrap_braille_dots_word_40(
                    body_for_wrap,
                    cells_per_row,
                );
                let braille_row_lines = if line_height_pt < 22.0 {
                    2usize
                } else {
                    1usize
                };
                for dot_chunk in &braille_rows {
                    advance_col_or_flush_page!();
                    if exhausted_page_cap {
                        break 'para_loop;
                    }
                    let eff_col = if self.is_rtl {
                        cols - 1 - cur_col
                    } else {
                        cur_col
                    };
                    let page_left_pt = page_margin_left_pt(base_page_seq + pages_added);
                    let base_x_pt = page_left_pt + (eff_col as f64) * (col_w_pt + gutter_pt);
                    let y_pt = logical_h_pt
                        - margin_y_pt
                        - 14.0
                        - (cur_line_in_col as f64) * line_height_pt;
                    emit_marburg_braille_vector_row(
                        dot_chunk,
                        base_x_pt,
                        (y_pt - 4.0).max(margin_y_pt),
                        &mut cur_page_buf,
                    );
                    cur_line_in_col = (cur_line_in_col + braille_row_lines).min(lines_per_col);
                }
                crate::edition_render_spec::extract_braille_ink_caption(body_for_wrap)
            } else {
                None
            };
            let effective_body_for_wrap = match ink_caption_owned.as_deref() {
                Some("") => continue 'para_loop,
                Some(s) => s,
                None => body_for_wrap,
            };

            let units = tokenize_uax29_akshara_and_kinsoku(effective_body_for_wrap);
            let wrapped = compute_knuth_plass_line_breaks_shaper_pt(
                &units,
                &f1_rb,
                self.f1_state.upem,
                font_pt,
                para_is_rtl,
                eff_maternal_w_pt,
                poetry_indent_pt,
            );

            let bridge_wrapped = if is_bilingual {
                if let (Some(&b_para), Some((_, f2_rb))) =
                    (bridge_paras.get(p_idx), f2_faces.as_ref())
                {
                    let b_units = tokenize_uax29_akshara_and_kinsoku(b_para);
                    let b_upem = self.f2_state.as_ref().map_or(1000.0, |s| s.upem);
                    let b_w_pt = (usable_w_pt * 0.38 - gutter_pt * 0.5).max(68.0);
                    compute_knuth_plass_line_breaks_shaper_pt(
                        &b_units,
                        f2_rb,
                        b_upem,
                        (font_pt - 0.8).max(7.5),
                        false,
                        b_w_pt,
                        0.0,
                    )
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };

            if drop_cap_spec.is_some() && cur_line_in_col + 1 >= lines_per_col {
                cur_line_in_col = lines_per_col;
            }

            let row_count = wrapped.len().max(bridge_wrapped.len()).max(1);
            for r_idx in 0..row_count {
                advance_col_or_flush_page!();
                if exhausted_page_cap {
                    break 'para_loop;
                }

                let page_left_pt = page_margin_left_pt(base_page_seq + pages_added);
                let y_pt =
                    logical_h_pt - margin_y_pt - 14.0 - (cur_line_in_col as f64) * line_height_pt;
                if is_bilingual {
                    let m_w = usable_w_pt * 0.62 - gutter_pt * 0.5;
                    if let Some(m_plan) = wrapped.get(r_idx) {
                        let base_m = page_left_pt
                            + if m_plan.is_indented_continuation {
                                poetry_indent_pt
                            } else {
                                0.0
                            };
                        let mut text_x = base_m;
                        if r_idx == 0
                            && let Some(v_sup) = verse_sup_opt
                        {
                            let s_pt = (font_pt * 0.72).max(6.0);
                            let sx = if para_is_rtl {
                                page_left_pt + m_w - sup_reserve_pt
                            } else {
                                text_x
                            };
                            if !f1_has_ascii
                                && let (Some((t2, r2)), Some(s2)) =
                                    (f2_faces.as_ref(), self.f2_state.as_mut())
                            {
                                shape_bidi_line_and_emit_pdf_bt(
                                    "F2",
                                    r2,
                                    t2,
                                    s2,
                                    v_sup,
                                    false,
                                    s_pt,
                                    sx,
                                    sup_reserve_pt,
                                    y_pt + font_pt * 0.26,
                                    false,
                                    &mut cur_page_buf,
                                );
                            } else {
                                shape_bidi_line_and_emit_pdf_bt(
                                    "F1",
                                    &f1_rb,
                                    &f1_ttf,
                                    &mut self.f1_state,
                                    v_sup,
                                    false,
                                    s_pt,
                                    sx,
                                    sup_reserve_pt,
                                    y_pt + font_pt * 0.26,
                                    false,
                                    &mut cur_page_buf,
                                );
                            }
                            if !para_is_rtl {
                                text_x += sup_reserve_pt;
                            }
                        }
                        let m_avail = (if para_is_rtl && verse_sup_opt.is_some() && r_idx == 0 {
                            m_w - sup_reserve_pt
                        } else {
                            m_w - (text_x - page_left_pt)
                        })
                        .max(48.0);
                        let f2_arg = f2_faces
                            .as_ref()
                            .zip(self.f2_state.as_mut())
                            .map(|((t, r), s)| (r, t, s));
                        let f4_arg = f4_faces
                            .as_ref()
                            .zip(self.f4_state.as_mut())
                            .map(|((t, r), s)| (r, t, s));
                        let line_tc_pt = spec.effective_tc_pt(&m_plan.text, font_pt);
                        shape_bidi_line_core(
                            "F1",
                            &f1_rb,
                            &f1_ttf,
                            &mut self.f1_state,
                            f2_arg,
                            f4_arg,
                            &m_plan.text,
                            para_is_rtl,
                            font_pt,
                            text_x,
                            m_avail,
                            y_pt,
                            para_is_rtl,
                            allow_justify && !m_plan.is_last_line && !is_poetry_para,
                            line_tc_pt,
                            &mut cur_page_buf,
                        );
                    }
                    if let (Some(b_plan), Some((f2_ttf, f2_rb)), Some(f2_st)) = (
                        bridge_wrapped.get(r_idx),
                        f2_faces.as_ref(),
                        self.f2_state.as_mut(),
                    ) {
                        let b_x = page_left_pt + m_w + gutter_pt;
                        let b_w = (usable_w_pt - m_w - gutter_pt).max(68.0);
                        shape_bidi_line_and_emit_pdf_bt_justified(
                            "F2",
                            f2_rb,
                            f2_ttf,
                            f2_st,
                            &b_plan.text,
                            false,
                            (font_pt - 0.8).max(7.5),
                            b_x,
                            b_w,
                            y_pt,
                            false,
                            allow_justify && !b_plan.is_last_line,
                            &mut cur_page_buf,
                        );
                    }
                } else if let Some(m_plan) = wrapped.get(r_idx) {
                    let eff_col = if self.is_rtl {
                        cols - 1 - cur_col
                    } else {
                        cur_col
                    };
                    let base_x_pt = page_left_pt + (eff_col as f64) * (col_w_pt + gutter_pt);
                    let drop_offset_pt =
                        if let Some((ref d_str, _, d_pt, d_adv, d_use_f3)) = drop_cap_spec {
                            if r_idx == 0 {
                                let drop_y_pt = y_pt - line_height_pt * 0.85;
                                if d_use_f3
                                    && let (Some((f3_t, f3_r)), Some(f3_s)) =
                                        (f3_faces.as_ref(), self.f3_state.as_mut())
                                {
                                    shape_bidi_line_and_emit_pdf_bt(
                                        "F3",
                                        f3_r,
                                        f3_t,
                                        f3_s,
                                        d_str,
                                        false,
                                        d_pt,
                                        base_x_pt,
                                        d_adv,
                                        drop_y_pt,
                                        false,
                                        &mut cur_page_buf,
                                    );
                                } else {
                                    shape_bidi_line_and_emit_pdf_bt(
                                        "F1",
                                        &f1_rb,
                                        &f1_ttf,
                                        &mut self.f1_state,
                                        d_str,
                                        false,
                                        d_pt,
                                        base_x_pt,
                                        d_adv,
                                        drop_y_pt,
                                        false,
                                        &mut cur_page_buf,
                                    );
                                }
                            }
                            d_adv
                        } else {
                            0.0
                        };
                    let mut text_x = base_x_pt
                        + drop_offset_pt
                        + if m_plan.is_indented_continuation {
                            poetry_indent_pt
                        } else {
                            0.0
                        };
                    if r_idx == 0
                        && let Some(v_sup) = verse_sup_opt
                    {
                        let s_pt = (font_pt * 0.72).max(6.0);
                        let sx = if para_is_rtl {
                            base_x_pt + col_w_pt - sup_reserve_pt
                        } else {
                            text_x
                        };
                        if !f1_has_ascii
                            && let (Some((t2, r2)), Some(s2)) =
                                (f2_faces.as_ref(), self.f2_state.as_mut())
                        {
                            shape_bidi_line_and_emit_pdf_bt(
                                "F2",
                                r2,
                                t2,
                                s2,
                                v_sup,
                                false,
                                s_pt,
                                sx,
                                sup_reserve_pt,
                                y_pt + font_pt * 0.26,
                                false,
                                &mut cur_page_buf,
                            );
                        } else {
                            shape_bidi_line_and_emit_pdf_bt(
                                "F1",
                                &f1_rb,
                                &f1_ttf,
                                &mut self.f1_state,
                                v_sup,
                                false,
                                s_pt,
                                sx,
                                sup_reserve_pt,
                                y_pt + font_pt * 0.26,
                                false,
                                &mut cur_page_buf,
                            );
                        }
                        if !para_is_rtl {
                            text_x += sup_reserve_pt;
                        }
                    }
                    let line_avail_w = (if para_is_rtl && verse_sup_opt.is_some() && r_idx == 0 {
                        col_w_pt - sup_reserve_pt
                    } else {
                        col_w_pt - (text_x - base_x_pt)
                    })
                    .max(48.0);
                    let eff_pt = if is_heading_line {
                        (font_pt + 1.0).min(22.0)
                    } else {
                        font_pt
                    };
                    if is_heading_line
                        && let (Some((f3_ttf, f3_rb)), Some(f3_st)) =
                            (f3_faces.as_ref(), self.f3_state.as_mut())
                        && supports_latin_f3_bold_subset(&m_plan.text)
                        && m_plan
                            .text
                            .chars()
                            .all(|c| c.is_ascii() || f3_ttf.glyph_index(c).is_some())
                    {
                        shape_bidi_line_and_emit_pdf_bt(
                            "F3",
                            f3_rb,
                            f3_ttf,
                            f3_st,
                            &m_plan.text,
                            para_is_rtl,
                            eff_pt,
                            text_x,
                            line_avail_w,
                            y_pt,
                            para_is_rtl,
                            &mut cur_page_buf,
                        );
                    } else if !f1_has_ascii
                        && m_plan.text.is_ascii()
                        && let (Some((f2_ttf, f2_rb)), Some(f2_st)) =
                            (f2_faces.as_ref(), self.f2_state.as_mut())
                    {
                        if is_heading_line {
                            cur_page_buf.push_str("q 2 Tr 0.28 w\n");
                        }
                        shape_bidi_line_and_emit_pdf_bt(
                            "F2",
                            f2_rb,
                            f2_ttf,
                            f2_st,
                            &m_plan.text,
                            false,
                            eff_pt,
                            text_x,
                            line_avail_w,
                            y_pt,
                            false,
                            &mut cur_page_buf,
                        );
                        if is_heading_line {
                            cur_page_buf.push_str("0 Tr Q\n");
                        }
                    } else {
                        if is_heading_line {
                            cur_page_buf.push_str("q 2 Tr 0.28 w\n");
                        }
                        let f2_arg = f2_faces
                            .as_ref()
                            .zip(self.f2_state.as_mut())
                            .map(|((t, r), s)| (r, t, s));
                        let f4_arg = f4_faces
                            .as_ref()
                            .zip(self.f4_state.as_mut())
                            .map(|((t, r), s)| (r, t, s));
                        let line_tc_pt = if is_heading_line {
                            0.0
                        } else {
                            spec.effective_tc_pt(&m_plan.text, eff_pt)
                        };
                        shape_bidi_line_core(
                            "F1",
                            &f1_rb,
                            &f1_ttf,
                            &mut self.f1_state,
                            f2_arg,
                            f4_arg,
                            &m_plan.text,
                            para_is_rtl,
                            eff_pt,
                            text_x,
                            line_avail_w,
                            y_pt,
                            para_is_rtl,
                            allow_justify
                                && !m_plan.is_last_line
                                && !is_heading_line
                                && !is_poetry_para,
                            line_tc_pt,
                            &mut cur_page_buf,
                        );
                        if is_heading_line {
                            cur_page_buf.push_str("0 Tr Q\n");
                        }
                    }
                }
                cur_line_in_col += 1;
            }
            if drop_cap_spec.is_some() && row_count == 1 && cur_line_in_col < lines_per_col {
                cur_line_in_col += 1;
            }
        }

        if cur_line_in_col > 0 && pages_added < logical_cap_this_tanda {
            if self.booklet_4n {
                self.logical_pages_for_4n.push(cur_page_buf);
            } else {
                let comp = zlib_compress_bytes(cur_page_buf.as_bytes()).map_err(|_| "zlib_err")?;
                self.compressed_page_streams.push(comp);
            }
            pages_added += 1;
        }

        let streams_ram: usize = self
            .compressed_page_streams
            .iter()
            .map(Vec::len)
            .sum::<usize>()
            + self
                .logical_pages_for_4n
                .iter()
                .map(String::len)
                .sum::<usize>();
        let working_now = self.primary_font_bytes.len().min(3 * 1024 * 1024) + streams_ram;
        if working_now > self.peak_working_bytes {
            self.peak_working_bytes = working_now;
        }
        Ok(pages_added)
    }
}

/// Composición directa de una tanda individual delegando 100% en `StreamingPdfSession`.
#[allow(clippy::too_many_arguments)]
pub fn compose_in_memory_tanda_pdf_dual_font_4n(
    primary_font_bytes: &[u8],
    secondary_font_bytes: Option<&[u8]>,
    utf8_text: &str,
    bridge_utf8_text: Option<&str>,
    columns: u8,
    is_letter: bool,
    is_rtl: bool,
    booklet_4n: bool,
    font_tenths_pt: u16,
    max_pages: u8,
) -> Result<Vec<u8>, &'static str> {
    compose_in_memory_tanda_pdf_with_edition_mode(
        primary_font_bytes,
        secondary_font_bytes,
        None,
        utf8_text,
        bridge_utf8_text,
        columns,
        is_letter,
        is_rtl,
        booklet_4n,
        font_tenths_pt,
        max_pages,
        EditionLayoutMode::Standard,
    )
}

/// Variante extendida con soporte explícito de Edición `15` (`62%/38%`), Edición `16` (`45 mm` CC0) y `/F3` Bold.
#[allow(clippy::too_many_arguments)]
pub fn compose_in_memory_tanda_pdf_with_edition_mode(
    primary_font_bytes: &[u8],
    secondary_font_bytes: Option<&[u8]>,
    heading_font_bytes: Option<&[u8]>,
    utf8_text: &str,
    bridge_utf8_text: Option<&str>,
    columns: u8,
    is_letter: bool,
    is_rtl: bool,
    booklet_4n: bool,
    font_tenths_pt: u16,
    max_pages: u8,
    layout_mode: EditionLayoutMode,
) -> Result<Vec<u8>, &'static str> {
    compose_in_memory_tanda_pdf_with_paper_code(
        primary_font_bytes,
        secondary_font_bytes,
        heading_font_bytes,
        utf8_text,
        bridge_utf8_text,
        columns,
        u8::from(is_letter),
        is_rtl,
        booklet_4n,
        font_tenths_pt,
        max_pages,
        layout_mode,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn compose_in_memory_tanda_pdf_with_paper_code(
    primary_font_bytes: &[u8],
    secondary_font_bytes: Option<&[u8]>,
    heading_font_bytes: Option<&[u8]>,
    utf8_text: &str,
    bridge_utf8_text: Option<&str>,
    columns: u8,
    paper_code: u8,
    is_rtl: bool,
    booklet_4n: bool,
    font_tenths_pt: u16,
    max_pages: u8,
    layout_mode: EditionLayoutMode,
) -> Result<Vec<u8>, &'static str> {
    let cap = if max_pages == 0 {
        0usize
    } else {
        max_pages as usize
    };
    let mut session = StreamingPdfSession::begin_with_paper_code(
        primary_font_bytes,
        secondary_font_bytes,
        heading_font_bytes,
        columns,
        paper_code,
        is_rtl,
        booklet_4n,
        font_tenths_pt,
        layout_mode,
    )?;
    session.push_tanda(utf8_text, bridge_utf8_text, cap)?;
    session.finish()
}

/// Composición soberana dirigida por descriptor binario `EditionRenderSpec` (`14+2` ediciones, `D3-V2LE`).
#[allow(clippy::too_many_arguments)]
pub fn compose_in_memory_tanda_pdf_with_render_spec(
    primary_font_bytes: &[u8],
    secondary_font_bytes: Option<&[u8]>,
    heading_font_bytes: Option<&[u8]>,
    utf8_text: &str,
    bridge_utf8_text: Option<&str>,
    spec: EditionRenderSpec,
    is_rtl: bool,
    booklet_4n: bool,
    max_pages: u8,
) -> Result<Vec<u8>, &'static str> {
    let cap = if max_pages == 0 {
        0usize
    } else {
        max_pages as usize
    };
    let mut session = StreamingPdfSession::begin_with_render_spec(
        primary_font_bytes,
        secondary_font_bytes,
        heading_font_bytes,
        spec,
        is_rtl,
        booklet_4n,
    )?;
    session.push_tanda(utf8_text, bridge_utf8_text, cap)?;
    session.finish()
}

/// Composición tri-script (`D7-V2LF`): `/F1` primaria + `/F2` puente/AT + `/F3` bold + `/F4` terciaria/NT
/// en la misma línea sin pérdida ni degradación a `<0000>` tofu.
#[allow(clippy::too_many_arguments)]
pub fn compose_in_memory_tanda_pdf_triscript(
    primary_font_bytes: &[u8],
    secondary_font_bytes: Option<&[u8]>,
    heading_font_bytes: Option<&[u8]>,
    tertiary_font_bytes: Option<&[u8]>,
    utf8_text: &str,
    bridge_utf8_text: Option<&str>,
    spec: EditionRenderSpec,
    is_rtl: bool,
    booklet_4n: bool,
    max_pages: u8,
) -> Result<Vec<u8>, &'static str> {
    let cap = if max_pages == 0 {
        0usize
    } else {
        max_pages as usize
    };
    let mut session = StreamingPdfSession::begin_with_render_spec(
        primary_font_bytes,
        secondary_font_bytes,
        heading_font_bytes,
        spec,
        is_rtl,
        booklet_4n,
    )?;
    if let Some(f4_bytes) = tertiary_font_bytes.filter(|b| b.len() >= 64) {
        session.attach_tertiary_font(f4_bytes)?;
    }
    session.push_tanda(utf8_text, bridge_utf8_text, cap)?;
    session.finish()
}

#[cfg(test)]
#[path = "streaming_pdf_kernel_tests.rs"]
mod tests;
