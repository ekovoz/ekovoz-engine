//! @req[BIB-V2-19] Descriptor `#[repr(C)]` de 16 bytes (`EditionRenderSpec`) para las `14+2` ediciones
//! reales en WASM (`D3-V2LE` + `D4-V2LE`, `SLICE-EKO-V2LEA-09`):
//! - Dislexia (`Ed. 12`): `leading >= 1.55`, `ragged_right`, `Tc = +0.08 em` estrictamente no cursivo (`0.0` en `Arab/Aran/Syrc/Deva/Beng`).
//! - Baja Visión (`Ed. 13`): `font >= 18.0 pt`, negro puro `0 0 0 rg`, regletas `0.90 w`.
//! - Márgenes espejo lomo par/impar, marcas de alzado escalonadas `M = 8` y word-wrap Braille B70 `<= 40` celdas.

pub mod flags {
    pub const RAGGED_RIGHT: u8 = 1 << 0;
    pub const HIGH_CONTRAST_PURE_BLACK: u8 = 1 << 1;
    pub const MIRROR_MARGINS: u8 = 1 << 2;
    pub const COLLATION_M8: u8 = 1 << 3;
    pub const NON_CURSIVE_TRACKING: u8 = 1 << 4;
    pub const VERSE_PER_LINE: u8 = 1 << 5;
    pub const STUDY_NOTES_BAND: u8 = 1 << 6;
    pub const BRAILLE_B70_40: u8 = 1 << 7;
}

/// Extension flags stored in `EditionRenderSpec.reserved[0]` preserving exact 16-byte C-ABI layout (`SLICE-EKO-RC17`).
pub mod ext_flags {
    pub const OUTLINE_BOOKMARKS: u8 = 1 << 0;
    pub const KNUTH_PLASS_STRICT: u8 = 1 << 1;
}

/// Evangelios V2 options stored in `EditionRenderSpec.reserved[1]` (`SLICE-EVA-V2-03`, SSOT `D-C01`).
pub mod evangelios_flags {
    pub const BOOKLET_4N: u8 = 1 << 0;
    pub const PAPER_LETTER: u8 = 1 << 1;
    pub const LARGE_PRINT_13PT: u8 = 1 << 2;
    pub const STUDY_LAYER_V21: u8 = 1 << 3;
}

const _: () = assert!(
    evangelios_flags::BOOKLET_4N == 0x01
        && evangelios_flags::PAPER_LETTER == 0x02
        && evangelios_flags::LARGE_PRINT_13PT == 0x04
        && evangelios_flags::STUDY_LAYER_V21 == 0x08
);

/// Especificación binaria compacta (`16` bytes alineados) para cruzar C-ABI WASM (`D3-V2LE`).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditionRenderSpec {
    pub edition_id: u8,
    pub flags: u8,
    pub leading_pct: u16,
    pub inner_margin_mm: u8,
    pub outer_margin_mm: u8,
    pub top_margin_mm: u8,
    pub tracking_thousandths_em: u8,
    pub font_tenths_pt: u16,
    pub columns: u8,
    pub paper_code: u8,
    pub rule_width_hundredths_pt: u8,
    pub collation_step: u8,
    pub reserved: [u8; 2],
}

const _: () = assert!(core::mem::size_of::<EditionRenderSpec>() == 16);

impl EditionRenderSpec {
    /// Construye el perfil determinista para las `14+2` ediciones soberanas (`0` = modo neutro heredado).
    pub const fn from_edition_id(edition_id: u8) -> Self {
        match edition_id {
            1 => Self::new(1, flags::MIRROR_MARGINS, 138, 20, 14, 16, 0, 105, 1, 0, 40, 0),
            2 => Self::new(2, flags::MIRROR_MARGINS, 134, 20, 14, 16, 0, 95, 2, 1, 40, 0),
            3 => Self::new(3, flags::MIRROR_MARGINS | flags::COLLATION_M8, 124, 16, 10, 14, 0, 80, 3, 0, 35, 8),
            4 => Self::new(4, flags::MIRROR_MARGINS | flags::RAGGED_RIGHT, 150, 20, 14, 18, 0, 135, 1, 1, 50, 0),
            5 => Self::new(5, flags::MIRROR_MARGINS | flags::STUDY_NOTES_BAND, 152, 20, 14, 16, 0, 90, 1, 0, 45, 0),
            6 | 15 => Self::new(edition_id, flags::MIRROR_MARGINS, 138, 20, 14, 16, 0, 95, 2, 0, 40, 0),
            7 | 16 => Self::new(
                edition_id,
                flags::RAGGED_RIGHT | flags::MIRROR_MARGINS | flags::STUDY_NOTES_BAND,
                175,
                20,
                15,
                16,
                0,
                100,
                1,
                0x80,
                80,
                0,
            ),
            8 => Self::new(8, flags::MIRROR_MARGINS | flags::COLLATION_M8, 128, 14, 10, 13, 0, 85, 2, 0, 40, 8),
            9 => Self::new(9, flags::MIRROR_MARGINS | flags::COLLATION_M8, 144, 20, 14, 18, 0, 120, 2, 3, 50, 8),
            10 => Self::new(
                10,
                flags::MIRROR_MARGINS | flags::COLLATION_M8 | flags::VERSE_PER_LINE,
                136,
                18,
                12,
                16,
                0,
                100,
                2,
                0,
                40,
                8,
            ),
            11 => Self::new(
                11,
                flags::RAGGED_RIGHT | flags::MIRROR_MARGINS | flags::BRAILLE_B70_40,
                178,
                22,
                16,
                18,
                0,
                160,
                1,
                4,
                50,
                0,
            ),
            12 => Self::new(
                12,
                flags::RAGGED_RIGHT | flags::NON_CURSIVE_TRACKING | flags::MIRROR_MARGINS,
                155,
                20,
                16,
                18,
                80, // +0.080 em solo en escrituras no cursivas
                125,
                1,
                1,
                45,
                0,
            ),
            13 => Self::new(
                13,
                flags::HIGH_CONTRAST_PURE_BLACK | flags::RAGGED_RIGHT | flags::MIRROR_MARGINS,
                155,
                20,
                16,
                18,
                0,
                180, // >= 18.0 pt para baja visión extrema
                1,
                1,
                90, // 0.90 w contraste negro puro
                0,
            ),
            14 => Self::new(
                14,
                flags::MIRROR_MARGINS | flags::COLLATION_M8,
                142,
                20,
                14,
                18,
                0,
                110,
                3,
                2,
                50,
                8,
            ),
            17 | 18 => Self::new(
                edition_id,
                flags::RAGGED_RIGHT | flags::HIGH_CONTRAST_PURE_BLACK | flags::MIRROR_MARGINS,
                146,
                16,
                14,
                16,
                0,
                115,
                1,
                0,
                60,
                0,
            )
            .with_ext_flags(ext_flags::OUTLINE_BOOKMARKS),
            _ => Self::new(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        }
    }

    #[allow(clippy::too_many_arguments)]
    const fn new(
        edition_id: u8,
        flags: u8,
        leading_pct: u16,
        inner_margin_mm: u8,
        outer_margin_mm: u8,
        top_margin_mm: u8,
        tracking_thousandths_em: u8,
        font_tenths_pt: u16,
        columns: u8,
        paper_code: u8,
        rule_width_hundredths_pt: u8,
        collation_step: u8,
    ) -> Self {
        Self {
            edition_id,
            flags,
            leading_pct,
            inner_margin_mm,
            outer_margin_mm,
            top_margin_mm,
            tracking_thousandths_em,
            font_tenths_pt,
            columns,
            paper_code,
            rule_width_hundredths_pt,
            collation_step,
            reserved: [0, 0],
        }
    }

    pub fn from_bytes_16(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 16 {
            return None;
        }
        Some(Self {
            edition_id: bytes[0],
            flags: bytes[1],
            leading_pct: u16::from_le_bytes([bytes[2], bytes[3]]),
            inner_margin_mm: bytes[4],
            outer_margin_mm: bytes[5],
            top_margin_mm: bytes[6],
            tracking_thousandths_em: bytes[7],
            font_tenths_pt: u16::from_le_bytes([bytes[8], bytes[9]]),
            columns: bytes[10],
            paper_code: bytes[11],
            rule_width_hundredths_pt: bytes[12],
            collation_step: bytes[13],
            reserved: [bytes[14], bytes[15]],
        })
    }

    #[inline]
    pub fn has_flag(self, flag: u8) -> bool {
        (self.flags & flag) != 0
    }

    #[inline]
    pub const fn with_ext_flags(mut self, ext: u8) -> Self {
        self.reserved[0] = ext;
        self
    }

    #[inline]
    pub const fn has_ext_flag(self, flag: u8) -> bool {
        (self.reserved[0] & flag) != 0
    }

    #[inline]
    pub const fn with_evangelios_options(
        mut self,
        booklet_4n: bool,
        letter: bool,
        large_print_13pt: bool,
    ) -> Self {
        let mut r1 = 0u8;
        if booklet_4n {
            r1 |= evangelios_flags::BOOKLET_4N;
        }
        if letter {
            r1 |= evangelios_flags::PAPER_LETTER;
            self.paper_code = 1;
        } else {
            self.paper_code = 0;
        }
        if large_print_13pt {
            r1 |= evangelios_flags::LARGE_PRINT_13PT;
            self.font_tenths_pt = 130;
        } else {
            self.font_tenths_pt = 115;
        }
        self.reserved[1] = r1;
        self
    }

    #[inline]
    pub const fn has_evangelios_flag(self, flag: u8) -> bool {
        (self.reserved[1] & flag) != 0
    }

    #[inline]
    pub fn effective_tc_pt(self, line_text: &str, font_pt: f64) -> f64 {
        if !self.has_flag(flags::NON_CURSIVE_TRACKING) || self.tracking_thousandths_em == 0 {
            return 0.0;
        }
        if text_has_cursive_script(line_text) {
            return 0.0;
        }
        (self.tracking_thousandths_em as f64 / 1000.0) * font_pt
    }
}

/// Detecta escrituras cursivas/ligadas obligatorias (`Arab`, `Aran`, `Syrc`, `Deva`, `Beng`, `Thaa`, `Nkoo`)
/// donde un `Tc > 0` rompería ligaduras GSUB o marcas vocálicas sobre el rasm (`D3-V2LE`).
#[inline]
pub fn text_has_cursive_script(text: &str) -> bool {
    text.chars().any(|c| {
        let cp = c as u32;
        (0x0600..=0x06FF).contains(&cp)
            || (0x0700..=0x07FF).contains(&cp)
            || (0x08A0..=0x08FF).contains(&cp)
            || (0x0900..=0x09FF).contains(&cp)
            || (0xFB50..=0xFDFF).contains(&cp)
            || (0xFE70..=0xFEFF).contains(&cp)
    })
}

#[inline]
pub fn is_braille_cell_char(c: char) -> bool {
    ('\u{2800}'..='\u{283F}').contains(&c)
}

#[inline]
pub fn brf_ascii_to_braille_dots(ch: char) -> Option<u8> {
    const BRF_TABLE: &[u8; 64] =
        b" A1B'K2L@CIF/MSP\"E3H9O6R^DJG>NTQ,*5<-U8V.%[$+X!&;:4\\0Z7(_?W]#Y)=";
    let upper = ch.to_ascii_uppercase();
    if upper == ' ' {
        return Some(0);
    }
    if upper.is_ascii() {
        let b = upper as u8;
        for (mask, &entry) in BRF_TABLE.iter().enumerate() {
            if entry == b {
                return Some(mask as u8);
            }
        }
    }
    None
}

/// Envuelve secuencias Unicode Braille (`U+2800..U+283F`) o BRF por frontera de palabra exacta,
/// acotado a `min(max_cells, 40)` y preservando `\n` explícitos (`D4-V2LE`, purga `braille_dots.chunks`).
pub fn wrap_braille_dots_word_40(raw_text: &str, max_cells: usize) -> Vec<Vec<u8>> {
    let width = max_cells.clamp(8, 40);
    let mut rows: Vec<Vec<u8>> = Vec::new();
    let has_unicode_braille = raw_text.chars().any(is_braille_cell_char);

    let parse_tokens_from_line = |line_str: &str| -> Vec<Vec<u8>> {
        if has_unicode_braille {
            let mut words: Vec<Vec<u8>> = Vec::new();
            let mut cur_word: Vec<u8> = Vec::new();
            for c in line_str.chars() {
                if c == '\u{2800}' || c == ' ' || c == '\t' {
                    if !cur_word.is_empty() {
                        words.push(core::mem::take(&mut cur_word));
                    }
                } else if is_braille_cell_char(c) {
                    cur_word.push((c as u32 - 0x2800) as u8);
                }
            }
            if !cur_word.is_empty() {
                words.push(cur_word);
            }
            words
        } else if let Some(brf_start) = line_str.find("[BRF:") {
            let after = &line_str[brf_start + 5..];
            let brf_slice = after.split(']').next().unwrap_or(after).trim();
            brf_slice
                .split_whitespace()
                .map(|w| {
                    w.chars()
                        .map(|ch| brf_ascii_to_braille_dots(ch).unwrap_or(0))
                        .collect()
                })
                .collect()
        } else {
            Vec::new()
        }
    };

    for raw_line in raw_text.split('\n') {
        let words = parse_tokens_from_line(raw_line);
        if words.is_empty() {
            continue;
        }
        let mut cur_row: Vec<u8> = Vec::new();
        for w in words {
            if w.len() > width {
                if !cur_row.is_empty() {
                    rows.push(core::mem::take(&mut cur_row));
                }
                for piece in w.chunks(width) {
                    if piece.len() == width {
                        rows.push(piece.to_vec());
                    } else {
                        cur_row = piece.to_vec();
                    }
                }
                continue;
            }
            let sep = usize::from(!cur_row.is_empty());
            if cur_row.len() + sep + w.len() <= width {
                if sep == 1 {
                    cur_row.push(0);
                }
                cur_row.extend_from_slice(&w);
            } else {
                if !cur_row.is_empty() {
                    rows.push(core::mem::take(&mut cur_row));
                }
                cur_row = w;
            }
        }
        if !cur_row.is_empty() {
            rows.push(cur_row);
        }
    }
    rows
}

/// Extrae la leyenda en tinta plana eliminando tokens `[BRF: ...]` y celdas Unicode Braille (`U+2800..U+283F`).
pub fn extract_braille_ink_caption(body: &str) -> Option<String> {
    let has_braille = body.chars().any(is_braille_cell_char);
    if !has_braille && !body.contains("[BRF:") {
        return None;
    }
    let raw_no_brf = if let Some(brf_pos) = body.find("[BRF:") {
        let after_brf = &body[brf_pos + 5..];
        let tail = after_brf.split_once(']').map(|(_, r)| r).unwrap_or("");
        format!("{}{}", &body[..brf_pos], tail)
    } else {
        body.to_string()
    };
    let stripped_ink: String = raw_no_brf
        .chars()
        .filter(|&c| !is_braille_cell_char(c))
        .collect();
    Some(
        stripped_ink
            .trim_start_matches(|c: char| c.is_whitespace() || c == '—' || c == '·')
            .trim()
            .to_string(),
    )
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::streaming_pdf_kernel::compose_in_memory_tanda_pdf_with_render_spec;

    #[test]
    fn test_edition_render_spec_reserved0_ext_flags_and_pdf_outlines() {
        let base = EditionRenderSpec::from_edition_id(2)
            .with_ext_flags(ext_flags::OUTLINE_BOOKMARKS | ext_flags::KNUTH_PLASS_STRICT);
        assert!(base.has_ext_flag(ext_flags::OUTLINE_BOOKMARKS));
        assert!(base.has_ext_flag(ext_flags::KNUTH_PLASS_STRICT));
        let mut raw = [0u8; 16];
        raw[0] = base.edition_id;
        raw[1] = base.flags;
        raw[2..4].copy_from_slice(&base.leading_pct.to_le_bytes());
        raw[4] = base.inner_margin_mm;
        raw[5] = base.outer_margin_mm;
        raw[6] = base.top_margin_mm;
        raw[7] = base.tracking_thousandths_em;
        raw[8..10].copy_from_slice(&base.font_tenths_pt.to_le_bytes());
        raw[10] = base.columns;
        raw[11] = base.paper_code;
        raw[12] = base.rule_width_hundredths_pt;
        raw[13] = base.collation_step;
        raw[14] = base.reserved[0];
        raw[15] = base.reserved[1];
        let decoded = EditionRenderSpec::from_bytes_16(&raw).expect("16B decode");
        assert_eq!(decoded, base);

        let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/assets/fonts/CharisSIL-Regular.ttf");
        let font_bytes = std::fs::read(&font_path).expect("bundled CharisSIL font");
        let sample = "=== GENESIS 1 ===\nGEN 1:1 In the beginning God created the heaven and the earth.\n=== GENESIS 2 ===\nGEN 2:1 Thus the heavens and the earth were finished.";
        let pdf_with = compose_in_memory_tanda_pdf_with_render_spec(
            &font_bytes, None, None, sample, None, base, false, false, 4,
        ).expect("pdf with outlines");
        let ascii_with = String::from_utf8_lossy(&pdf_with);
        assert!(ascii_with.contains("/Type /Outlines"), "OUTLINE_BOOKMARKS must emit /Outlines root");
        assert!(ascii_with.contains("/Title (GENESIS 1)"), "Bookmark title GENESIS 1 must appear");

        let spec_off = EditionRenderSpec::from_edition_id(2);
        let pdf_without = compose_in_memory_tanda_pdf_with_render_spec(
            &font_bytes, None, None, sample, None, spec_off, false, false, 4,
        ).expect("pdf without outlines");
        let ascii_without = String::from_utf8_lossy(&pdf_without);
        assert!(!ascii_without.contains("/Type /Outlines"), "Default reserved[0]=0 must omit /Outlines");
    }

    #[test]
    fn test_evangelios_v2_spec_17_18_preserves_16b_abi() {
        let s17 = EditionRenderSpec::from_edition_id(17).with_evangelios_options(true, true, true);
        let s18 = EditionRenderSpec::from_edition_id(18).with_evangelios_options(false, false, false);
        assert_eq!(core::mem::size_of::<EditionRenderSpec>(), 16);
        assert_eq!(s17.edition_id, 17);
        assert_eq!(s17.font_tenths_pt, 130);
        assert_eq!(s17.paper_code, 1);
        assert!(s17.has_ext_flag(ext_flags::OUTLINE_BOOKMARKS));
        assert!(s17.has_evangelios_flag(evangelios_flags::BOOKLET_4N));
        assert!(s17.has_evangelios_flag(evangelios_flags::PAPER_LETTER));
        assert!(s17.has_evangelios_flag(evangelios_flags::LARGE_PRINT_13PT));
        assert!(!s17.has_evangelios_flag(evangelios_flags::STUDY_LAYER_V21));
        assert_eq!(s18.edition_id, 18);
        assert_eq!(s18.font_tenths_pt, 115);
        assert_eq!(s18.paper_code, 0);
        assert_eq!(s18.reserved[1], 0);

        let wire_bytes: [u8; 16] = [17, 0x07, 146, 0, 16, 14, 16, 0, 130, 0, 1, 0, 60, 0, 0x01, 0x05];
        let parsed = EditionRenderSpec::from_bytes_16(&wire_bytes).expect("16B wire parity");
        assert!(parsed.has_ext_flag(ext_flags::OUTLINE_BOOKMARKS));
        assert!(parsed.has_evangelios_flag(evangelios_flags::BOOKLET_4N));
        assert!(!parsed.has_evangelios_flag(evangelios_flags::PAPER_LETTER));
        assert!(parsed.has_evangelios_flag(evangelios_flags::LARGE_PRINT_13PT));
        assert!(!parsed.has_evangelios_flag(evangelios_flags::STUDY_LAYER_V21));
    }
}
