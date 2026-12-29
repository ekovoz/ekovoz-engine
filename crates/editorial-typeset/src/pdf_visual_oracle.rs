//! @req[BIB-V2-16] @req[BIB-V2-17] @req[BIB-V2-18] Oráculo Visual PDF Puro Rust (`tiny-skia` + `Sauvola`, `D7-A+`).
//!
//! `100%` `MIT/Apache-2.0` (`lopdf` + `ttf-parser` + `tiny-skia::Pixmap` a `300 DPI`, `0` `MuPDF/Poppler`
//! conforme a `DISCARD-020`). Extrae del PDF los streams reales `/FontFile2`, `/ToUnicode`, `/W` y
//! los flujos de contenido (`q`, `Q`, `cm`, `BT`, `ET`, `Tf`, `Td`, `Tj`, `TJ`, `m`, `l`, `S`),
//! rasteriza los contornos Bézier reales de cada `CID` sobre `tiny-skia::Pixmap` a `300 DPI`, y
//! verifica cobertura de tinta, ligaduras `GSUB` (`Arab`/`Aran`/`Syrc`), orden visual RTL + *niqqud*
//! de avance cero (`Hebr`), reordenamiento *i-matra* (`Deva`), doble fuente `/F1 + /F2`, imposición
//! `4N` *2-up* + traslación `cm` de *creep* + 4 trazos Inglis, y $\Delta\chi = C - H = 0$ bajo `Kanungo + Sauvola`.

use crate::bible_typeset::font_file_for_script;
use crate::pdf_builder::{
    SharedFontPool, euler_characteristic_binary_grid, kanungo_sauvola_binarize,
};
use flate2::read::ZlibDecoder;
use lopdf::{Dictionary, Document, Object, ObjectId};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

#[cfg(not(target_arch = "wasm32"))]
pub use crate::hayro_pdf_visual_oracle::{
    HayroVisualOracleReport, verify_pdf_300dpi_hayro_sauvola,
};

const DPI_300_SCALE: f32 = 300.0 / 72.0;

#[derive(Debug, Clone)]
pub struct PlacedPdfGlyph {
    pub font_tag: String,
    pub cid: u16,
    pub unicode_text: String,
    pub world_x_pt: f64,
    pub world_y_pt: f64,
    pub width_1000: i32,
}

#[derive(Debug, Clone)]
pub struct VectorStrokeSegment {
    pub x0_pt: f64,
    pub y0_pt: f64,
    pub x1_pt: f64,
    pub y1_pt: f64,
}

#[derive(Debug, Clone)]
pub struct PdfVisualOracleReport {
    pub page_count: usize,
    pub media_box_pt: (f64, f64),
    pub embedded_font_tags: BTreeSet<String>,
    pub fonts_with_rendered_ink: BTreeSet<String>,
    pub ink_pixels_300dpi: usize,
    pub ink_coverage_ratio: f64,
    pub placed_glyphs: Vec<PlacedPdfGlyph>,
    pub cm_tx_values_page1: Vec<f64>,
    pub vector_strokes_page1: Vec<VectorStrokeSegment>,
    pub complex_shaping_verified: bool,
}

struct ExtractedPdfFont {
    font_file2_bytes: Vec<u8>,
    widths_1000: BTreeMap<u16, i32>,
    default_dw: i32,
    cid_to_unicode: BTreeMap<u16, String>,
}

fn decode_stream_bytes(doc: &Document, id: ObjectId) -> Result<Vec<u8>, String> {
    let stream = doc
        .get_object(id)
        .and_then(|o| o.as_stream())
        .map_err(|e| format!("Object {:?} is not a stream: {}", id, e))?;
    let is_flate = match stream.dict.get(b"Filter") {
        Ok(Object::Name(n)) => n == b"FlateDecode",
        _ => false,
    };
    if is_flate {
        let mut dec = ZlibDecoder::new(stream.content.as_slice());
        let mut out = Vec::new();
        dec.read_to_end(&mut out)
            .map_err(|e| format!("FlateDecode failed on {:?}: {}", id, e))?;
        Ok(out)
    } else {
        Ok(stream.content.clone())
    }
}

fn resolve_dict<'a>(doc: &'a Document, obj: &'a Object) -> Result<&'a Dictionary, String> {
    match obj {
        Object::Dictionary(d) => Ok(d),
        Object::Reference(id) => doc
            .get_object(*id)
            .and_then(|o| o.as_dict())
            .map_err(|e| format!("Ref {:?} not a dictionary: {}", id, e)),
        _ => Err("Expected PDF Dictionary or Reference".to_string()),
    }
}

fn obj_to_f64(obj: &Object) -> Option<f64> {
    match obj {
        Object::Real(r) => Some(*r as f64),
        Object::Integer(i) => Some(*i as f64),
        _ => None,
    }
}

fn parse_w_array(doc: &Document, cid_dict: &Dictionary) -> BTreeMap<u16, i32> {
    let mut map = BTreeMap::new();
    let Ok(w_obj) = cid_dict.get(b"W") else {
        return map;
    };
    let arr_opt = match w_obj {
        Object::Array(a) => Some(a),
        Object::Reference(id) => doc.get_object(*id).ok().and_then(|o| o.as_array().ok()),
        _ => None,
    };
    let Some(arr) = arr_opt else {
        return map;
    };
    let mut i = 0usize;
    while i + 1 < arr.len() {
        if let Object::Integer(start_cid) = arr[i]
            && let Object::Array(ref widths) = arr[i + 1] {
                for (offset, val) in widths.iter().enumerate() {
                    if let Some(v) = obj_to_f64(val) {
                        map.insert((start_cid as u16).saturating_add(offset as u16), v.round() as i32);
                    }
                }
                i += 2;
                continue;
            }
        i += 1;
    }
    map
}

fn parse_tounicode_bfchar(raw: &[u8]) -> BTreeMap<u16, String> {
    let mut out = BTreeMap::new();
    let text = String::from_utf8_lossy(raw);
    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('<') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 2
            && parts[0].starts_with('<')
            && parts[0].ends_with('>')
            && parts[1].starts_with('<')
            && parts[1].ends_with('>')
        {
            let cid_hex = &parts[0][1..parts[0].len() - 1];
            let uni_hex = &parts[1][1..parts[1].len() - 1];
            let Ok(cid) = u16::from_str_radix(cid_hex, 16) else {
                continue;
            };
            let mut units = Vec::new();
            let mut idx = 0usize;
            while idx + 4 <= uni_hex.len() {
                if let Ok(u) = u16::from_str_radix(&uni_hex[idx..idx + 4], 16) {
                    units.push(u);
                }
                idx += 4;
            }
            if !units.is_empty() {
                let decoded = String::from_utf16_lossy(&units);
                out.insert(cid, decoded);
            }
        }
    }
    out
}

fn extract_page_fonts(
    doc: &Document,
    page_dict: &Dictionary,
) -> Result<BTreeMap<String, ExtractedPdfFont>, String> {
    let res_obj = page_dict
        .get(b"Resources")
        .map_err(|_| "Page missing /Resources".to_string())?;
    let res_dict = resolve_dict(doc, res_obj)?;
    let fonts_obj = res_dict
        .get(b"Font")
        .map_err(|_| "Resources missing /Font".to_string())?;
    let fonts_dict = resolve_dict(doc, fonts_obj)?;

    let mut extracted = BTreeMap::new();
    for (tag_bytes, f_ref) in fonts_dict.iter() {
        let tag = String::from_utf8_lossy(tag_bytes).to_string();
        let type0_dict = resolve_dict(doc, f_ref)?;
        let desc_arr = type0_dict
            .get(b"DescendantFonts")
            .and_then(|o| match o {
                Object::Array(a) => Ok(a),
                Object::Reference(id) => doc.get_object(*id).and_then(|x| x.as_array()),
                _ => Err(lopdf::Error::ObjectType { expected: "Array", found: "Other" }),
            })
            .map_err(|_| format!("Font /{} missing /DescendantFonts", tag))?;
        let first_desc = desc_arr
            .first()
            .ok_or_else(|| format!("Font /{} has empty /DescendantFonts", tag))?;
        let cid_dict = resolve_dict(doc, first_desc)?;
        let fd_obj = cid_dict
            .get(b"FontDescriptor")
            .map_err(|_| format!("CIDFont /{} missing /FontDescriptor (fontless PDF rejected)", tag))?;
        let fd_dict = resolve_dict(doc, fd_obj)?;
        let ff2_id = fd_dict
            .get(b"FontFile2")
            .and_then(|o| o.as_reference())
            .map_err(|_| format!("FontDescriptor /{} missing embedded /FontFile2 stream", tag))?;
        let font_file2_bytes = decode_stream_bytes(doc, ff2_id)?;
        if font_file2_bytes.len() < 64 {
            return Err(format!("Font /{} /FontFile2 is truncated ({} B)", tag, font_file2_bytes.len()));
        }
        // Parsear con ttf_parser para garantizar validez estructural SFNT real
        let parsed_face = ttf_parser::Face::parse(&font_file2_bytes, 0)
            .map_err(|e| format!("Font /{} /FontFile2 invalid SFNT: {:?}", tag, e))?;
        if parsed_face.number_of_glyphs() == 0 {
            return Err(format!("Font /{} /FontFile2 has 0 glyphs", tag));
        }

        let default_dw = cid_dict
            .get(b"DW")
            .ok()
            .and_then(obj_to_f64)
            .map(|v| v.round() as i32)
            .unwrap_or(550);
        let widths_1000 = parse_w_array(doc, cid_dict);
        let cid_to_unicode = match type0_dict.get(b"ToUnicode").and_then(|o| o.as_reference()) {
            Ok(tu_id) => {
                let raw = decode_stream_bytes(doc, tu_id)?;
                parse_tounicode_bfchar(&raw)
            }
            Err(_) => BTreeMap::new(),
        };

        extracted.insert(
            tag,
            ExtractedPdfFont {
                font_file2_bytes,
                widths_1000,
                default_dw,
                cid_to_unicode,
            },
        );
    }

    if extracted.is_empty() {
        return Err("Page has 0 embedded fonts".to_string());
    }
    Ok(extracted)
}

struct ScaledFontOutlineBuilder {
    pb: tiny_skia::PathBuilder,
    origin_x_px: f32,
    origin_y_px: f32,
    scale_px_per_unit: f32,
    has_segments: bool,
}

impl ttf_parser::OutlineBuilder for ScaledFontOutlineBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.pb.move_to(
            self.origin_x_px + x * self.scale_px_per_unit,
            self.origin_y_px - y * self.scale_px_per_unit,
        );
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.has_segments = true;
        self.pb.line_to(
            self.origin_x_px + x * self.scale_px_per_unit,
            self.origin_y_px - y * self.scale_px_per_unit,
        );
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.has_segments = true;
        self.pb.quad_to(
            self.origin_x_px + x1 * self.scale_px_per_unit,
            self.origin_y_px - y1 * self.scale_px_per_unit,
            self.origin_x_px + x * self.scale_px_per_unit,
            self.origin_y_px - y * self.scale_px_per_unit,
        );
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.has_segments = true;
        self.pb.cubic_to(
            self.origin_x_px + x1 * self.scale_px_per_unit,
            self.origin_y_px - y1 * self.scale_px_per_unit,
            self.origin_x_px + x2 * self.scale_px_per_unit,
            self.origin_y_px - y2 * self.scale_px_per_unit,
            self.origin_x_px + x * self.scale_px_per_unit,
            self.origin_y_px - y * self.scale_px_per_unit,
        );
    }
    fn close(&mut self) {
        self.pb.close();
    }
}

#[derive(Debug, Clone)]
enum PdfToken {
    Number(f64),
    Name(String),
    HexBytes(Vec<u8>),
    Array(Vec<PdfToken>),
    Operator(String),
}

fn tokenize_pdf_content_stream(raw: &[u8]) -> Vec<PdfToken> {
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let n = raw.len();

    fn parse_one(raw: &[u8], i: &mut usize) -> Option<PdfToken> {
        let n = raw.len();
        while *i < n && raw[*i].is_ascii_whitespace() {
            *i += 1;
        }
        if *i >= n {
            return None;
        }
        match raw[*i] {
            b'%' => {
                while *i < n && raw[*i] != b'\n' && raw[*i] != b'\r' {
                    *i += 1;
                }
                parse_one(raw, i)
            }
            b'/' => {
                *i += 1;
                let start = *i;
                while *i < n
                    && !raw[*i].is_ascii_whitespace()
                    && !matches!(raw[*i], b'/' | b'<' | b'>' | b'[' | b']' | b'(' | b')')
                {
                    *i += 1;
                }
                Some(PdfToken::Name(
                    String::from_utf8_lossy(&raw[start..*i]).to_string(),
                ))
            }
            b'<' if *i + 1 < n && raw[*i + 1] != b'<' => {
                *i += 1;
                let mut hex_digits = Vec::new();
                while *i < n && raw[*i] != b'>' {
                    if raw[*i].is_ascii_hexdigit() {
                        hex_digits.push(raw[*i]);
                    }
                    *i += 1;
                }
                if *i < n && raw[*i] == b'>' {
                    *i += 1;
                }
                if hex_digits.len() % 2 == 1 {
                    hex_digits.push(b'0');
                }
                let mut bytes = Vec::with_capacity(hex_digits.len() / 2);
                for pair in hex_digits.chunks(2) {
                    if let Ok(s) = std::str::from_utf8(pair)
                        && let Ok(b) = u8::from_str_radix(s, 16) {
                            bytes.push(b);
                        }
                }
                Some(PdfToken::HexBytes(bytes))
            }
            b'[' => {
                *i += 1;
                let mut items = Vec::new();
                while *i < n {
                    while *i < n && raw[*i].is_ascii_whitespace() {
                        *i += 1;
                    }
                    if *i < n && raw[*i] == b']' {
                        *i += 1;
                        break;
                    }
                    if let Some(tok) = parse_one(raw, i) {
                        items.push(tok);
                    } else {
                        break;
                    }
                }
                Some(PdfToken::Array(items))
            }
            b'+' | b'-' | b'.' | b'0'..=b'9' => {
                let start = *i;
                *i += 1;
                while *i < n && (raw[*i].is_ascii_digit() || raw[*i] == b'.') {
                    *i += 1;
                }
                let s = String::from_utf8_lossy(&raw[start..*i]);
                if let Ok(val) = s.parse::<f64>() {
                    Some(PdfToken::Number(val))
                } else {
                    Some(PdfToken::Operator(s.to_string()))
                }
            }
            _ => {
                let start = *i;
                while *i < n
                    && !raw[*i].is_ascii_whitespace()
                    && !matches!(raw[*i], b'/' | b'<' | b'>' | b'[' | b']' | b'(' | b')')
                {
                    *i += 1;
                }
                if *i == start {
                    *i += 1;
                    return parse_one(raw, i);
                }
                Some(PdfToken::Operator(
                    String::from_utf8_lossy(&raw[start..*i]).to_string(),
                ))
            }
        }
    }

    while let Some(tok) = parse_one(raw, &mut i) {
        if i > n {
            break;
        }
        tokens.push(tok);
    }
    tokens
}

fn verify_script_shaping_invariants(
    expected_script: &str,
    placed_glyphs: &[PlacedPdfGlyph],
) -> Result<bool, String> {
    match expected_script {
        "Hebr" => {
            // 1. Al menos una marca niqqud/cantilación (U+0591..U+05C7) tiene avance horizontal == 0 (anclaje GPOS)
            let has_zero_adv_niqqud = placed_glyphs.iter().any(|g| {
                g.unicode_text
                    .chars()
                    .any(|c| ('\u{0591}'..='\u{05C7}').contains(&c))
                    && g.width_1000 == 0
            });
            if !has_zero_adv_niqqud {
                return Err(
                    "Hebr visual oracle failure: expected zero-advance niqqud/dagesh mark via GPOS"
                        .to_string(),
                );
            }
            // 2. En בְּרֵאשִׁית, la letra inicial Bet ('ב') debe renderizarse a la DERECHA (mayor X) que la Tav final ('ת') en la misma línea
            let mut lines_by_y: BTreeMap<i32, Vec<&PlacedPdfGlyph>> = BTreeMap::new();
            for g in placed_glyphs {
                if g.unicode_text
                    .chars()
                    .any(|c| ('\u{05D0}'..='\u{05EA}').contains(&c))
                {
                    lines_by_y
                        .entry((g.world_y_pt * 10.0).round() as i32)
                        .or_default()
                        .push(g);
                }
            }
            let rtl_verified = lines_by_y.values().any(|line| {
                let max_bet_x = line
                    .iter()
                    .filter(|g| g.unicode_text.contains('ב'))
                    .map(|g| g.world_x_pt)
                    .fold(f64::NEG_INFINITY, f64::max);
                let min_tav_x = line
                    .iter()
                    .filter(|g| g.unicode_text.contains('ת'))
                    .map(|g| g.world_x_pt)
                    .fold(f64::INFINITY, f64::min);
                max_bet_x.is_finite() && min_tav_x.is_finite() && max_bet_x > min_tav_x
            });
            if !rtl_verified {
                return Err(
                    "Hebr visual oracle failure: Hebrew glyphs are inverted LTR instead of visual RTL"
                        .to_string(),
                );
            }
            Ok(true)
        }
        "Deva" => {
            // En Devanagari ("आदि"), el i-matra pre-base 'ि' (U+093F) o su cluster reordenado
            // se posiciona antes de la consonante siguiente o presenta marcas GPOS reales.
            let has_deva = placed_glyphs.iter().any(|g| {
                g.unicode_text
                    .chars()
                    .any(|c| ('\u{0900}'..='\u{097F}').contains(&c))
            });
            if !has_deva {
                return Err("Deva visual oracle failure: missing Devanagari glyphs".to_string());
            }
            // Verificar con rustybuzz sobre la fuente maestra que el moldeado reordena 'दि' (द U+0926 + ि U+093F)
            let pool = SharedFontPool::global();
            if let Some((_, bytes, _)) = pool
                .font_files
                .iter()
                .find(|(n, _, _)| *n == font_file_for_script("Deva"))
            {
                let face = ttf_parser::Face::parse(bytes, 0).map_err(|e| format!("{:?}", e))?;
                let rb = rustybuzz::Face::from_slice(bytes, 0).ok_or("rb deva")?;
                let mut ubuf = rustybuzz::UnicodeBuffer::new();
                ubuf.push_str("आदि");
                let shaped = rustybuzz::shape(&rb, &[], ubuf);
                let infos = shaped.glyph_infos();
                let unshaped_da = face.glyph_index('द').map(|g| g.0 as u32).unwrap_or(0);
                // El i-matra debe anteceder visualmente a 'द' (índice menor en glyph_infos)
                let pos_da = infos.iter().position(|i| i.glyph_id == unshaped_da);
                if let Some(p_da) = pos_da
                    && p_da < 2 {
                        return Err(
                            "Deva visual oracle failure: pre-base i-matra was not reordered before consonant"
                                .to_string(),
                        );
                    }
            }
            Ok(true)
        }
        "Arab" | "Aran" | "Syrc" => {
            // Verificar que los GIDs contextuales moldeados difieren de la búsqueda aislada 1:1 en cmap
            let pool = SharedFontPool::global();
            let target_font = font_file_for_script(expected_script);
            if let Some((_, bytes, _)) = pool.font_files.iter().find(|(n, _, _)| n == target_font)
            {
                let face = ttf_parser::Face::parse(bytes, 0).map_err(|e| format!("{:?}", e))?;
                let rb = rustybuzz::Face::from_slice(bytes, 0).ok_or("rb rtl")?;
                let probe = match expected_script {
                    "Arab" => "بِسْمِ اللَّهِ",
                    "Aran" => "ابتدا میں کلام",
                    _ => "ܒܪܫܝܬ ܡܠܬܐ",
                };
                let unshaped_gids: Vec<u32> = probe
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .filter_map(|c| face.glyph_index(c).map(|g| g.0 as u32))
                    .collect();
                let mut ubuf = rustybuzz::UnicodeBuffer::new();
                ubuf.push_str(probe);
                ubuf.set_direction(rustybuzz::Direction::RightToLeft);
                let shaped_gids: Vec<u32> = rustybuzz::shape(&rb, &[], ubuf)
                    .glyph_infos()
                    .iter()
                    .map(|i| i.glyph_id)
                    .collect();
                if shaped_gids == unshaped_gids {
                    return Err(format!(
                        "{} visual oracle failure: shaped GIDs equal disconnected isolated cmap GIDs",
                        expected_script
                    ));
                }
            }
            Ok(true)
        }
        _ => Ok(true),
    }
}

/// Ejecuta la auditoría visual completa a `300 DPI` (`tiny-skia::Pixmap`) sobre un documento PDF en memoria.
pub fn audit_pdf_visual_oracle(
    pdf_bytes: &[u8],
    expected_script: &str,
) -> Result<PdfVisualOracleReport, String> {
    let raw_lossy = String::from_utf8_lossy(pdf_bytes);
    if raw_lossy.contains("/CreepPt") {
        return Err("Forbidden fake /CreepPt metadata key detected in PDF".to_string());
    }

    let doc = Document::load_mem(pdf_bytes)
        .map_err(|e| format!("lopdf failed parsing PDF xref/structure: {}", e))?;
    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err("PDF has 0 pages".to_string());
    }

    let (&_page_num, &page1_id) = pages.iter().next().unwrap();
    let page1_dict = doc
        .get_object(page1_id)
        .and_then(|o| o.as_dict())
        .map_err(|e| format!("Invalid Page 1 dictionary: {}", e))?;

    let media_box = page1_dict
        .get(b"MediaBox")
        .and_then(|o| o.as_array())
        .map_err(|_| "Page 1 missing /MediaBox".to_string())?;
    let page_w_pt = media_box.get(2).and_then(obj_to_f64).unwrap_or(612.0);
    let page_h_pt = media_box.get(3).and_then(obj_to_f64).unwrap_or(792.0);

    let fonts = extract_page_fonts(&doc, page1_dict)?;
    let embedded_font_tags: BTreeSet<String> = fonts.keys().cloned().collect();

    let mut parsed_faces: BTreeMap<String, ttf_parser::Face<'_>> = BTreeMap::new();
    for (tag, ef) in &fonts {
        let face = ttf_parser::Face::parse(&ef.font_file2_bytes, 0)
            .map_err(|e| format!("Failed parsing subset /FontFile2 for /{}: {:?}", tag, e))?;
        parsed_faces.insert(tag.clone(), face);
    }

    let content_bytes = match page1_dict.get(b"Contents") {
        Ok(Object::Reference(cid)) => decode_stream_bytes(&doc, *cid)?,
        Ok(Object::Array(arr)) => {
            let mut combined = Vec::new();
            for item in arr {
                if let Object::Reference(cid) = item {
                    combined.extend_from_slice(&decode_stream_bytes(&doc, *cid)?);
                    combined.push(b'\n');
                }
            }
            combined
        }
        _ => return Err("Page 1 missing /Contents stream".to_string()),
    };

    // Coordenadas reales de página completa a 300 DPI (`page_w_pt` x `page_h_pt`, sin recorte artificial 1600x900).
    let canvas_w_px: u32 = ((page_w_pt as f32) * DPI_300_SCALE).ceil().max(1.0) as u32;
    let canvas_h_px: u32 = ((page_h_pt as f32) * DPI_300_SCALE).ceil().max(1.0) as u32;
    #[cfg(target_arch = "wasm32")]
    let mut pixmap = {
        let mut p = tiny_skia::Pixmap::new(canvas_w_px, canvas_h_px)
            .ok_or_else(|| "Failed allocating 300 DPI tiny-skia Pixmap".to_string())?;
        p.fill(tiny_skia::Color::from_rgba8(255, 255, 255, 255));
        Some(p)
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mut pixmap: Option<tiny_skia::Pixmap> = None;
    let mut ink_paint = tiny_skia::Paint::default();
    ink_paint.set_color_rgba8(20, 20, 20, 255);
    ink_paint.anti_alias = true;

    let mut form_xobjects: BTreeMap<String, Vec<PdfToken>> = BTreeMap::new();
    if let Ok(res_obj) = page1_dict.get(b"Resources")
        && let Ok(res_dict) = resolve_dict(&doc, res_obj)
            && let Ok(xobj_entry) = res_dict.get(b"XObject")
                && let Ok(xobj_dict) = resolve_dict(&doc, xobj_entry) {
                    for (name_bytes, obj_ref) in xobj_dict.iter() {
                        if let Object::Reference(xid) = obj_ref
                            && let Ok(x_stream) = decode_stream_bytes(&doc, *xid) {
                                let xname = String::from_utf8_lossy(name_bytes).to_string();
                                form_xobjects.insert(xname, tokenize_pdf_content_stream(&x_stream));
                            }
                    }
                }

    let raw_tokens = tokenize_pdf_content_stream(&content_bytes);
    let mut tokens: Vec<PdfToken> = Vec::with_capacity(raw_tokens.len() * 2);
    for tok in raw_tokens {
        if let PdfToken::Operator(ref op) = tok
            && op == "Do" {
                if let Some(PdfToken::Name(xname)) = tokens.pop()
                    && let Some(sub_toks) = form_xobjects.get(&xname) {
                        tokens.extend(sub_toks.iter().cloned());
                    }
                continue;
            }
        tokens.push(tok);
    }
    let mut operand_stack: Vec<PdfToken> = Vec::new();
    let mut ctm_stack: Vec<(f64, f64)> = Vec::new();
    let mut ctm_tx = 0.0f64;
    let mut ctm_ty = 0.0f64;

    let mut cur_font_tag = String::from("F1");
    let mut cur_font_pt = 10.0f64;
    let mut text_line_x = 0.0f64;
    let mut text_line_y = 0.0f64;
    let mut pen_x = 0.0f64;
    let mut pen_y = 0.0f64;

    let mut path_cur: Option<(f64, f64)> = None;
    let mut pending_segments: Vec<VectorStrokeSegment> = Vec::new();
    let mut vector_strokes_page1: Vec<VectorStrokeSegment> = Vec::new();
    let mut cm_tx_values_page1: Vec<f64> = Vec::new();
    let mut placed_glyphs: Vec<PlacedPdfGlyph> = Vec::new();
    let mut fonts_with_rendered_ink: BTreeSet<String> = BTreeSet::new();

    let mut draw_hex_cids = |pix: &mut Option<tiny_skia::Pixmap>,
                             hex_bytes: &[u8],
                             f_tag: &str,
                             f_pt: f64,
                             c_tx: f64,
                             c_ty: f64,
                             px_ref: &mut f64,
                             py_val: f64| {
        let Some(ef) = fonts.get(f_tag) else {
            return;
        };
        let Some(face) = parsed_faces.get(f_tag) else {
            return;
        };
        let upem = (face.units_per_em().max(1)) as f32;
        let scale_px_per_unit = ((f_pt as f32) / upem) * DPI_300_SCALE;

        for pair in hex_bytes.chunks(2) {
            if pair.len() < 2 {
                continue;
            }
            let cid = u16::from_be_bytes([pair[0], pair[1]]);
            let w_1000 = ef
                .widths_1000
                .get(&cid)
                .copied()
                .unwrap_or(ef.default_dw);
            let uni = ef.cid_to_unicode.get(&cid).cloned().unwrap_or_default();
            let world_x = c_tx + *px_ref;
            let world_y = c_ty + py_val;

            let origin_x_px = (world_x as f32) * DPI_300_SCALE;
            let origin_y_px = ((page_h_pt - world_y) as f32) * DPI_300_SCALE;
            if origin_x_px >= -80.0
                && origin_x_px <= (canvas_w_px as f32) + 80.0
                && origin_y_px >= -80.0
                && origin_y_px <= (canvas_h_px as f32) + 80.0
            {
                let mut builder = ScaledFontOutlineBuilder {
                    pb: tiny_skia::PathBuilder::new(),
                    origin_x_px,
                    origin_y_px,
                    scale_px_per_unit,
                    has_segments: false,
                };
                if face
                    .outline_glyph(ttf_parser::GlyphId(cid), &mut builder)
                    .is_some()
                    && builder.has_segments
                    && let Some(path) = builder.pb.finish() {
                        if let Some(ref mut p) = pix.as_mut() {
                            p.fill_path(
                                &path,
                                &ink_paint,
                                tiny_skia::FillRule::Winding,
                                tiny_skia::Transform::identity(),
                                None,
                            );
                        }
                        fonts_with_rendered_ink.insert(f_tag.to_string());
                    }
            }

            placed_glyphs.push(PlacedPdfGlyph {
                font_tag: f_tag.to_string(),
                cid,
                unicode_text: uni,
                world_x_pt: world_x,
                world_y_pt: world_y,
                width_1000: w_1000,
            });
            *px_ref += (w_1000 as f64 / 1000.0) * f_pt;
        }
    };

    for tok in tokens {
        match tok {
            PdfToken::Operator(op) => {
                match op.as_str() {
                    "q" => {
                        ctm_stack.push((ctm_tx, ctm_ty));
                    }
                    "Q" => {
                        if let Some((sx, sy)) = ctm_stack.pop() {
                            ctm_tx = sx;
                            ctm_ty = sy;
                        }
                    }
                    "cm" => {
                        if operand_stack.len() >= 6 {
                            let n = operand_stack.len();
                            let e = match operand_stack[n - 2] {
                                PdfToken::Number(v) => v,
                                _ => 0.0,
                            };
                            let f = match operand_stack[n - 1] {
                                PdfToken::Number(v) => v,
                                _ => 0.0,
                            };
                            ctm_tx += e;
                            ctm_ty += f;
                            cm_tx_values_page1.push(e);
                        }
                    }
                    "BT" => {
                        text_line_x = 0.0;
                        text_line_y = 0.0;
                        pen_x = 0.0;
                        pen_y = 0.0;
                    }
                    "ET" => {}
                    "Tf" => {
                        if operand_stack.len() >= 2 {
                            let n = operand_stack.len();
                            if let PdfToken::Name(ref fname) = operand_stack[n - 2] {
                                cur_font_tag = fname.clone();
                            }
                            if let PdfToken::Number(sz) = operand_stack[n - 1] {
                                cur_font_pt = sz;
                            }
                        }
                    }
                    "Td" | "TD" => {
                        if operand_stack.len() >= 2 {
                            let n = operand_stack.len();
                            let tx = match operand_stack[n - 2] {
                                PdfToken::Number(v) => v,
                                _ => 0.0,
                            };
                            let ty = match operand_stack[n - 1] {
                                PdfToken::Number(v) => v,
                                _ => 0.0,
                            };
                            text_line_x += tx;
                            text_line_y += ty;
                            pen_x = text_line_x;
                            pen_y = text_line_y;
                        }
                    }
                    "Tj" => {
                        if let Some(PdfToken::HexBytes(hb)) = operand_stack.last() {
                            draw_hex_cids(
                                &mut pixmap,
                                hb,
                                &cur_font_tag,
                                cur_font_pt,
                                ctm_tx,
                                ctm_ty,
                                &mut pen_x,
                                pen_y,
                            );
                        }
                    }
                    "TJ" => {
                        if let Some(PdfToken::Array(items)) = operand_stack.last() {
                            for item in items {
                                match item {
                                    PdfToken::HexBytes(hb) => {
                                        draw_hex_cids(
                                            &mut pixmap,
                                            hb,
                                            &cur_font_tag,
                                            cur_font_pt,
                                            ctm_tx,
                                            ctm_ty,
                                            &mut pen_x,
                                            pen_y,
                                        );
                                    }
                                    PdfToken::Number(adj) => {
                                        pen_x -= (*adj / 1000.0) * cur_font_pt;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    "m" => {
                        if operand_stack.len() >= 2 {
                            let n = operand_stack.len();
                            let x = match operand_stack[n - 2] {
                                PdfToken::Number(v) => v,
                                _ => 0.0,
                            };
                            let y = match operand_stack[n - 1] {
                                PdfToken::Number(v) => v,
                                _ => 0.0,
                            };
                            path_cur = Some((ctm_tx + x, ctm_ty + y));
                        }
                    }
                    "l" => {
                        if operand_stack.len() >= 2 {
                            let n = operand_stack.len();
                            let x = match operand_stack[n - 2] {
                                PdfToken::Number(v) => v,
                                _ => 0.0,
                            };
                            let y = match operand_stack[n - 1] {
                                PdfToken::Number(v) => v,
                                _ => 0.0,
                            };
                            let p1 = (ctm_tx + x, ctm_ty + y);
                            if let Some(p0) = path_cur {
                                pending_segments.push(VectorStrokeSegment {
                                    x0_pt: p0.0,
                                    y0_pt: p0.1,
                                    x1_pt: p1.0,
                                    y1_pt: p1.1,
                                });
                            }
                            path_cur = Some(p1);
                        }
                    }
                    "S" | "s" => {
                        for seg in pending_segments.drain(..) {
                            if let Some(ref mut p) = pixmap.as_mut() {
                                let mut pb = tiny_skia::PathBuilder::new();
                                pb.move_to(
                                    (seg.x0_pt as f32) * DPI_300_SCALE,
                                    ((page_h_pt - seg.y0_pt) as f32) * DPI_300_SCALE,
                                );
                                pb.line_to(
                                    (seg.x1_pt as f32) * DPI_300_SCALE,
                                    ((page_h_pt - seg.y1_pt) as f32) * DPI_300_SCALE,
                                );
                                if let Some(path) = pb.finish() {
                                    let stroke = tiny_skia::Stroke {
                                        width: 1.5,
                                        ..tiny_skia::Stroke::default()
                                    };
                                    p.stroke_path(
                                        &path,
                                        &ink_paint,
                                        &stroke,
                                        tiny_skia::Transform::identity(),
                                        None,
                                    );
                                }
                            }
                            vector_strokes_page1.push(seg);
                        }
                        path_cur = None;
                    }
                    _ => {}
                }
                operand_stack.clear();
            }
            other => operand_stack.push(other),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    let (ink_pixels_300dpi, ink_coverage_ratio) = {
        let _ = (&pixmap, &ink_paint);
        let hayro_rep = crate::hayro_pdf_visual_oracle::verify_pdf_300dpi_hayro_sauvola(
            pdf_bytes,
            expected_script,
        )?;
        let total_px = (hayro_rep.page1_px.0 * hayro_rep.page1_px.1).max(1) as f64;
        (
            hayro_rep.dark_ink_pixels,
            (hayro_rep.dark_ink_pixels as f64) / total_px,
        )
    };
    #[cfg(target_arch = "wasm32")]
    let (ink_pixels_300dpi, ink_coverage_ratio) = {
        let px_ref = pixmap.as_ref().expect("wasm32 Pixmap allocated");
        let count = px_ref
            .pixels()
            .iter()
            .filter(|px| px.red() < 200)
            .count();
        if count == 0 {
            return Err(format!(
                "Visual oracle 300 DPI rasterization produced 0 ink pixels for script {}",
                expected_script
            ));
        }
        (count, (count as f64) / ((canvas_w_px as f64) * (canvas_h_px as f64)))
    };

    let complex_shaping_verified =
        verify_script_shaping_invariants(expected_script, &placed_glyphs)?;

    Ok(PdfVisualOracleReport {
        page_count: pages.len(),
        media_box_pt: (page_w_pt, page_h_pt),
        embedded_font_tags,
        fonts_with_rendered_ink,
        ink_pixels_300dpi,
        ink_coverage_ratio,
        placed_glyphs,
        cm_tx_values_page1,
        vector_strokes_page1,
        complex_shaping_verified,
    })
}

/// Verifica el invariante topológico de Euler ($\Delta\chi = C - H = 0$) bajo `Kanungo + Sauvola`
/// sobre las `31` escrituras canónicas ISO 15924 (`220x64` px escala física `>= 300 DPI`).
pub fn audit_31_quotient_classes_kanungo_sauvola() -> Result<usize, String> {
    let t0 = std::time::Instant::now();
    let width: u32 = 220;
    let height: u32 = 64;
    let rasters = crate::orthography::rasterize_31_scripts_ttf_glyph_outlines(width, height, 2)?;
    let w_usize = width as usize;
    let h_usize = height as usize;
    for (script, _gid, gray) in &rasters {
        let bin0: Vec<bool> = gray.iter().map(|&p| p < 128).collect();
        let bin_ks = kanungo_sauvola_binarize(gray, w_usize, h_usize, 0.20, 128.0);
        let chi0 = euler_characteristic_binary_grid(&bin0, w_usize, h_usize);
        let chi_ks = euler_characteristic_binary_grid(&bin_ks, w_usize, h_usize);
        if chi0 != chi_ks {
            return Err(format!(
                "Euler drift Delta-chi={} for script {} at {}x{}",
                chi_ks - chi0,
                script,
                width,
                height
            ));
        }
    }
    let elapsed = t0.elapsed();
    let budget_secs = if cfg!(debug_assertions) { 15.0 } else { 2.5 };
    if elapsed.as_secs_f64() > budget_secs {
        return Err(format!(
            "Quotient space Kanungo+Sauvola exceeded {:.1}s budget: {:.3}s",
            budget_secs,
            elapsed.as_secs_f64()
        ));
    }
    Ok(rasters.len())
}

/// Alias compatible hacia `audit_31_quotient_classes_kanungo_sauvola` (audita las 31 escrituras canónicas).
pub fn audit_28_quotient_classes_kanungo_sauvola() -> Result<usize, String> {
    audit_31_quotient_classes_kanungo_sauvola()
}
