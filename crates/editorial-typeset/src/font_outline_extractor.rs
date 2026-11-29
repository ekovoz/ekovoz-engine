//! Extractor Determinista de Contornos Vectoriales (`glyf` Simple/Compuesto `2×2` + `CFF`)
//! vía `ttf_parser::OutlineBuilder` para el Oráculo `Sauvola` a `300 DPI`
//! (`SLICE-EKO-V2I-03` & `SLICE-EKO-V2I-13`, `D2-V2I = 2B+`, `ARB-EKOVOZ-102`).

use ttf_parser::{Face, OutlineBuilder};

/// Código de comando vectorial plano serializable como secuencia de `f32` a través de C-ABI WASM:
/// - `1.0, x, y` (`MoveTo`)
/// - `2.0, x, y` (`LineTo`)
/// - `3.0, x1, y1, x, y` (`QuadTo`)
/// - `4.0, x1, y1, x2, y2, x, y` (`CurveTo` CFF/PostScript)
/// - `5.0` (`Close`)
#[derive(Debug, Default, Clone)]
pub struct FlatOutlineCollector {
    pub commands: Vec<f32>,
    pub contour_count: usize,
}

impl OutlineBuilder for FlatOutlineCollector {
    fn move_to(&mut self, x: f32, y: f32) {
        self.contour_count += 1;
        self.commands.extend_from_slice(&[1.0, x, y]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.commands.extend_from_slice(&[2.0, x, y]);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.commands.extend_from_slice(&[3.0, x1, y1, x, y]);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.commands
            .extend_from_slice(&[4.0, x1, y1, x2, y2, x, y]);
    }

    fn close(&mut self) {
        self.commands.push(5.0);
    }
}

/// Resultado de extracción vectorial de un carácter Unicode sobre una fuente SFNT (`.ttf` o `.otf`/`CFF`),
/// resolviendo recursivamente todos los componentes TrueType compuestos (`nContours == -1`: `á, é, í, ó, ú, ñ`)
/// con sus transformaciones afines `2×2` (`WE_HAVE_A_TWO_BY_TWO`, `WE_HAVE_AN_X_AND_Y_SCALE`, `WE_HAVE_A_SCALE`).
#[derive(Debug, Clone)]
pub struct ExtractedGlyphOutline {
    pub glyph_id: u16,
    pub units_per_em: u16,
    pub advance_width: u16,
    pub bbox_min_x: i16,
    pub bbox_min_y: i16,
    pub bbox_max_x: i16,
    pub bbox_max_y: i16,
    pub contour_count: usize,
    pub flat_f32_stream: Vec<f32>,
}

pub fn extract_unicode_char_flat_outline(
    font_bytes: &[u8],
    ch: char,
) -> Option<ExtractedGlyphOutline> {
    let face = Face::parse(font_bytes, 0).ok()?;
    let gid = face.glyph_index(ch)?;
    let upem = face.units_per_em().max(1);
    let adv = face.glyph_hor_advance(gid).unwrap_or(upem / 2);
    let mut collector = FlatOutlineCollector::default();
    let bbox = face.outline_glyph(gid, &mut collector)?;
    if collector.commands.is_empty() {
        return None;
    }
    Some(ExtractedGlyphOutline {
        glyph_id: gid.0,
        units_per_em: upem,
        advance_width: adv,
        bbox_min_x: bbox.x_min,
        bbox_min_y: bbox.y_min,
        bbox_max_x: bbox.x_max,
        bbox_max_y: bbox.y_max,
        contour_count: collector.contour_count,
        flat_f32_stream: collector.commands,
    })
}

/// Serializa la cabecera `[upem, adv, x_min, y_min, x_max, y_max, contour_count]` seguida de los comandos `f32`
/// en bytes little-endian listos para ser leídos como `Float32Array` en JavaScript WASM.
pub fn encode_outline_to_le_f32_bytes(font_bytes: &[u8], codepoint: u32) -> Option<Vec<u8>> {
    let ch = char::from_u32(codepoint)?;
    let out = extract_unicode_char_flat_outline(font_bytes, ch)?;
    let total_floats = 7 + out.flat_f32_stream.len();
    let mut bytes = Vec::with_capacity(total_floats * 4);
    for h in [
        out.units_per_em as f32,
        out.advance_width as f32,
        out.bbox_min_x as f32,
        out.bbox_min_y as f32,
        out.bbox_max_x as f32,
        out.bbox_max_y as f32,
        out.contour_count as f32,
    ] {
        bytes.extend_from_slice(&h.to_le_bytes());
    }
    for v in &out.flat_f32_stream {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_composite_diacritics_and_simple_glyphs_extract_multiple_contours() {
        let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/assets/fonts/CharisSIL-Bold-Subset.ttf");
        let font_bytes = std::fs::read(&font_path).expect("bundled CharisSIL font");
        for accented in ['á', 'é', 'í', 'ó', 'ú', 'ñ'] {
            if let Some(outline) = extract_unicode_char_flat_outline(&font_bytes, accented) {
                assert!(
                    outline.contour_count >= 2,
                    "Accented glyph '{}' must resolve base + diacritic contours, got {}",
                    accented,
                    outline.contour_count
                );
                assert!(!outline.flat_f32_stream.is_empty());
            }
        }
        let encoded = encode_outline_to_le_f32_bytes(&font_bytes, 'A' as u32)
            .expect("ASCII 'A' must produce LE f32 outline");
        assert!(encoded.len() >= 28 && encoded.len().is_multiple_of(4));
    }
}
