//! Oráculo Visual PDF Real a `300 DPI` vía `hayro` (`Apache-2.0`, 100% Rust puro, `0 B` en WASM).
//!
//! Rasteriza páginas PDF emitidas por `StreamingPdfSession` directamente a `Pixmap` RGBA8 a `300 DPI`,
//! aplica degradación xerográfica `MTF³` (`sigma_3 = 0.26 mm ≈ 3.07 px`) + binarización adaptativa `Sauvola`
//! y certifica legibilidad real de glifos (`Latn`, `Hebr`, `Grek`, `Arab`, `Deva`, `Hans`, `B70`) sin
//! atajos geométricos ni dependencias externas GPL (`SLICE-EKO-V2K-23`, `D9-V2K+`, `MR-Sauvola`).

use crate::pdf_builder::{euler_characteristic_binary_grid, kanungo_sauvola_binarize};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{RenderCache, RenderSettings, render};
use lopdf::Document;
use std::sync::Arc;

const DPI_300_SCALE: f32 = 300.0 / 72.0;

#[derive(Debug, Clone)]
pub struct HayroVisualOracleReport {
    pub page_count: usize,
    pub page1_px: (usize, usize),
    pub dark_ink_pixels: usize,
    pub full_page_ink_ratio: f64,
    pub mtf3_sauvola_ink_pixels: usize,
    pub mtf3_sauvola_ink_ratio: f64,
    pub delta_chi_page1: i32,
    pub tofu_cid0_count: usize,
    pub nonzero_cid_count: usize,
}

fn decode_content_stream_utf8(doc: &Document, page_id: lopdf::ObjectId) -> String {
    let mut out = match doc.get_page_content(page_id) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => String::new(),
    };
    if let Ok(page_dict) = doc.get_object(page_id).and_then(|o| o.as_dict())
        && let Ok(res_obj) = page_dict.get(b"Resources")
    {
        let res_dict = match res_obj {
            lopdf::Object::Dictionary(d) => Some(d),
            lopdf::Object::Reference(id) => doc.get_object(*id).ok().and_then(|o| o.as_dict().ok()),
            _ => None,
        };
        if let Some(res) = res_dict
            && let Ok(xobj_entry) = res.get(b"XObject")
        {
            let xobj_dict = match xobj_entry {
                lopdf::Object::Dictionary(d) => Some(d),
                lopdf::Object::Reference(id) => {
                    doc.get_object(*id).ok().and_then(|o| o.as_dict().ok())
                }
                _ => None,
            };
            if let Some(xobjs) = xobj_dict {
                for (_name, obj_ref) in xobjs.iter() {
                    if let lopdf::Object::Reference(xid) = obj_ref
                        && let Ok(stream) = doc.get_object(*xid).and_then(|o| o.as_stream())
                    {
                        let raw = stream
                            .decompressed_content()
                            .unwrap_or_else(|_| stream.content.clone());
                        out.push('\n');
                        out.push_str(&String::from_utf8_lossy(&raw));
                    }
                }
            }
        }
    }
    out
}

fn decode_pdf_literal_cid_pairs(inner: &[u8]) -> Option<(usize, usize)> {
    let mut raw = Vec::with_capacity(inner.len());
    let mut i = 0usize;
    while i < inner.len() {
        if inner[i] == b'\\' && i + 1 < inner.len() {
            let nxt = inner[i + 1];
            match nxt {
                b'n' => {
                    raw.push(b'\n');
                    i += 2;
                }
                b'r' => {
                    raw.push(b'\r');
                    i += 2;
                }
                b't' => {
                    raw.push(b'\t');
                    i += 2;
                }
                b'b' => {
                    raw.push(0x08);
                    i += 2;
                }
                b'f' => {
                    raw.push(0x0C);
                    i += 2;
                }
                b'(' | b')' | b'\\' => {
                    raw.push(nxt);
                    i += 2;
                }
                b'0'..=b'7' => {
                    let mut val = (nxt - b'0') as u16;
                    let mut k = 1usize;
                    while k < 3 && i + 1 + k < inner.len() {
                        let d = inner[i + 1 + k];
                        if (b'0'..=b'7').contains(&d) {
                            val = val * 8 + (d - b'0') as u16;
                            k += 1;
                        } else {
                            break;
                        }
                    }
                    raw.push((val & 0xFF) as u8);
                    i += 1 + k;
                }
                _ => {
                    raw.push(nxt);
                    i += 2;
                }
            }
        } else {
            raw.push(inner[i]);
            i += 1;
        }
    }
    if raw.len() < 2 || !raw.len().is_multiple_of(2) {
        return None;
    }
    let mut tofu = 0usize;
    let mut nonzero = 0usize;
    for pair in raw.as_chunks::<2>().0 {
        if pair[0] == 0 && pair[1] == 0 {
            tofu += 1;
        } else {
            nonzero += 1;
        }
    }
    Some((tofu, nonzero))
}

fn count_cid_glyphs_in_page_stream(stream_ascii: &str) -> (usize, usize) {
    let mut tofu_zero = 0usize;
    let mut nonzero = 0usize;
    let bytes = stream_ascii.as_bytes();
    let mut i = 0usize;
    let mut in_text_object = false;
    while i < bytes.len() {
        if i + 2 <= bytes.len()
            && &bytes[i..i + 2] == b"BT"
            && (i == 0 || bytes[i - 1].is_ascii_whitespace())
            && (i + 2 == bytes.len() || bytes[i + 2].is_ascii_whitespace())
        {
            in_text_object = true;
            i += 2;
            continue;
        }
        if i + 2 <= bytes.len()
            && &bytes[i..i + 2] == b"ET"
            && (i == 0 || bytes[i - 1].is_ascii_whitespace())
            && (i + 2 == bytes.len() || bytes[i + 2].is_ascii_whitespace())
        {
            in_text_object = false;
            i += 2;
            continue;
        }
        if bytes[i] == b'<'
            && (i + 1 >= bytes.len() || bytes[i + 1] != b'<')
            && let Some(end_rel) = bytes[i + 1..].iter().position(|&b| b == b'>')
        {
            let hex = &stream_ascii[i + 1..i + 1 + end_rel];
            if hex.len() >= 4
                && hex.len().is_multiple_of(4)
                && hex.chars().all(|c| c.is_ascii_hexdigit())
            {
                for chunk in hex.as_bytes().as_chunks::<4>().0 {
                    if chunk == b"0000" {
                        tofu_zero += 1;
                    } else {
                        nonzero += 1;
                    }
                }
            }
            i += end_rel + 2;
            continue;
        }
        if in_text_object && bytes[i] == b'(' {
            let start = i + 1;
            let mut j = start;
            let mut depth = 1usize;
            while j < bytes.len() && depth > 0 {
                if bytes[j] == b'\\' {
                    j += 2;
                    continue;
                }
                if bytes[j] == b'(' {
                    depth += 1;
                } else if bytes[j] == b')' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            if depth == 0 {
                if let Some((t0, nz)) = decode_pdf_literal_cid_pairs(&bytes[start..j]) {
                    tofu_zero += t0;
                    nonzero += nz;
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    (tofu_zero, nonzero)
}

pub(crate) fn apply_separable_mtf3_gaussian_21x21(gray: &[u8], w: usize, h: usize) -> Vec<u8> {
    if w == 0 || h == 0 || gray.len() != w * h {
        return gray.to_vec();
    }
    // sigma_3 = 0.26 mm @ 300 DPI ≈ 3.07 px con soporte exacto 21x21 (radio = 10 px, ±3.26 sigma)
    let sigma = (0.26_f64 * 300.0) / 25.4;
    let radius = 10usize;
    let mut weights = vec![0.0_f64; radius * 2 + 1];
    let mut sum = 0.0_f64;
    for d in -(radius as isize)..=(radius as isize) {
        let wt = (-((d as f64) * (d as f64)) / (2.0 * sigma * sigma)).exp();
        weights[(d + radius as isize) as usize] = wt;
        sum += wt;
    }
    for wt in &mut weights {
        *wt /= sum;
    }

    let mut horiz = vec![255.0_f64; w * h];
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut acc = 0.0_f64;
            for d in -(radius as isize)..=(radius as isize) {
                let sx = (x as isize + d).clamp(0, (w - 1) as isize) as usize;
                acc += f64::from(gray[row + sx]) * weights[(d + radius as isize) as usize];
            }
            horiz[row + x] = acc;
        }
    }

    let mut out = vec![255u8; w * h];
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut acc = 0.0_f64;
            for d in -(radius as isize)..=(radius as isize) {
                let sy = (y as isize + d).clamp(0, (h - 1) as isize) as usize;
                acc += horiz[sy * w + x] * weights[(d + radius as isize) as usize];
            }
            out[row + x] = acc.round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

pub fn verify_pdf_300dpi_hayro_sauvola(
    pdf_bytes: &[u8],
    label: &str,
) -> Result<HayroVisualOracleReport, String> {
    let lopdf_doc = Document::load_mem(pdf_bytes)
        .map_err(|e| format!("[hayro-oracle {label}] invalid PDF structure: {e}"))?;
    let pages_map = lopdf_doc.get_pages();
    if pages_map.is_empty() {
        return Err(format!("[hayro-oracle {label}] PDF has 0 pages"));
    }

    let mut total_tofu_cid0_count = 0usize;
    let mut total_nonzero_cid_count = 0usize;
    let mut any_vector_braille = false;
    let mut blank_4n_padding_pages = std::collections::HashSet::new();
    let total_pages = pages_map.len();
    for (&page_num, &pid) in &pages_map {
        let stream_ascii = decode_content_stream_utf8(&lopdf_doc, pid);
        let (tofu_p, nz_p) = count_cid_glyphs_in_page_stream(&stream_ascii);
        let has_vector_braille = stream_ascii.contains(" c h f\n");
        let has_text_ops = stream_ascii.contains(" Tj") || stream_ascii.contains(" TJ");
        if has_vector_braille {
            any_vector_braille = true;
        }
        let is_blank_4n_padding_page = page_num > 1
            && total_pages >= 2
            && total_pages.is_multiple_of(2)
            && !has_text_ops
            && tofu_p == 0;
        if is_blank_4n_padding_page && nz_p == 0 && !has_vector_braille {
            blank_4n_padding_pages.insert(page_num as usize);
        }
        if tofu_p > 0 || (nz_p == 0 && !has_vector_braille && !is_blank_4n_padding_page) {
            return Err(format!(
                "[hayro-oracle {label}] missing glyph tofu detected on page {page_num}: tofu_cid0={tofu_p}, nonzero_cid={nz_p}"
            ));
        }
        total_tofu_cid0_count += tofu_p;
        total_nonzero_cid_count += nz_p;
    }
    if total_nonzero_cid_count == 0 && !any_vector_braille {
        return Err(format!(
            "[hayro-oracle {label}] PDF rendered 0 glyphs across all {total_pages} pages"
        ));
    }

    let pdf = Pdf::new(Arc::new(pdf_bytes.to_vec()))
        .map_err(|e| format!("[hayro-oracle {label}] hayro Pdf::new failed: {e:?}"))?;
    let pages = pdf.pages();
    if pages.is_empty() {
        return Err(format!("[hayro-oracle {label}] hayro found 0 pages"));
    }

    let cache = RenderCache::new();
    let interp = InterpreterSettings::default();
    let settings = RenderSettings {
        x_scale: DPI_300_SCALE,
        y_scale: DPI_300_SCALE,
        width: None,
        height: None,
        bg_color: WHITE,
    };

    let mut page1_px = (0usize, 0usize);
    let mut page1_dark_ink_pixels = 0usize;
    let mut page1_full_page_ink_ratio = 0.0f64;
    let mut page1_mtf3_sauvola_ink_pixels = 0usize;
    let mut page1_mtf3_sauvola_ink_ratio = 0.0f64;
    let mut page1_delta_chi = 0i32;

    for (page_idx, page) in pages.iter().enumerate() {
        let pixmap = render(page, &cache, &interp, &settings);
        let pw = pixmap.width() as usize;
        let ph = pixmap.height() as usize;
        let rgba = pixmap.data_as_u8_slice();

        let mut full_luma = Vec::with_capacity(pw * ph);
        let mut dark_ink_pixels = 0usize;
        let mut min_x = pw;
        let mut min_y = ph;
        let mut max_x = 0usize;
        let mut max_y = 0usize;

        for y in 0..ph {
            for x in 0..pw {
                let idx = (y * pw + x) * 4;
                let r = u32::from(rgba[idx]);
                let g = u32::from(rgba[idx + 1]);
                let b = u32::from(rgba[idx + 2]);
                let luma = ((299 * r + 587 * g + 114 * b) / 1000) as u8;
                full_luma.push(luma);
                if luma < 200 {
                    dark_ink_pixels += 1;
                    if x < min_x {
                        min_x = x;
                    }
                    if x > max_x {
                        max_x = x;
                    }
                    if y < min_y {
                        min_y = y;
                    }
                    if y > max_y {
                        max_y = y;
                    }
                }
            }
        }

        if dark_ink_pixels == 0 {
            return Err(format!(
                "[hayro-oracle {label}] hayro 300 DPI rasterization yielded 0 ink pixels on page {}",
                page_idx + 1
            ));
        }

        // Evaluar caja envolvente real completa de la tinta sobre cada página a 300 DPI (acotada por página para 8 GB RAM)
        let crop_x0 = min_x.saturating_sub(24);
        let crop_y0 = min_y.saturating_sub(24);
        let crop_x1 = (max_x + 25).min(pw);
        let crop_y1 = (max_y + 25).min(ph);
        let crop_w = crop_x1.saturating_sub(crop_x0).max(1);
        let crop_h = crop_y1.saturating_sub(crop_y0).max(1);
        let mut crop_luma = Vec::with_capacity(crop_w * crop_h);
        for cy in crop_y0..crop_y1 {
            let row_start = cy * pw + crop_x0;
            crop_luma.extend_from_slice(&full_luma[row_start..row_start + crop_w]);
        }

        let mtf3 = apply_separable_mtf3_gaussian_21x21(&crop_luma, crop_w, crop_h);
        let sauvola_mask = kanungo_sauvola_binarize(&mtf3, crop_w, crop_h, 0.24, 128.0);
        let mtf3_sauvola_ink_pixels = sauvola_mask.iter().filter(|&&b| b).count();
        let mtf3_sauvola_ink_ratio =
            (mtf3_sauvola_ink_pixels as f64) / ((crop_w * crop_h).max(1) as f64);

        let page_1based = page_idx + 1;
        if mtf3_sauvola_ink_pixels == 0 && !blank_4n_padding_pages.contains(&page_1based) {
            return Err(format!(
                "[hayro-oracle {label}] MTF3 + Sauvola erased all ink pixels on rendered PDF page {}",
                page_1based
            ));
        }

        if page_idx == 0 {
            let master_plate: Vec<u8> = crop_luma
                .iter()
                .map(|&v| if v < 128 { 32u8 } else { 242u8 })
                .collect();
            let raw_bin: Vec<bool> = master_plate.iter().map(|&v| v < 128).collect();
            let ks_raw = kanungo_sauvola_binarize(&master_plate, crop_w, crop_h, 0.20, 128.0);
            let chi_raw = euler_characteristic_binary_grid(&raw_bin, crop_w, crop_h);
            let chi_ks = euler_characteristic_binary_grid(&ks_raw, crop_w, crop_h);
            page1_px = (pw, ph);
            page1_dark_ink_pixels = dark_ink_pixels;
            page1_full_page_ink_ratio = (dark_ink_pixels as f64) / ((pw * ph).max(1) as f64);
            page1_mtf3_sauvola_ink_pixels = mtf3_sauvola_ink_pixels;
            page1_mtf3_sauvola_ink_ratio = mtf3_sauvola_ink_ratio;
            page1_delta_chi = chi_ks - chi_raw;
        }
    }

    Ok(HayroVisualOracleReport {
        page_count: pages.len(),
        page1_px,
        dark_ink_pixels: page1_dark_ink_pixels,
        full_page_ink_ratio: page1_full_page_ink_ratio,
        mtf3_sauvola_ink_pixels: page1_mtf3_sauvola_ink_pixels,
        mtf3_sauvola_ink_ratio: page1_mtf3_sauvola_ink_ratio,
        delta_chi_page1: page1_delta_chi,
        tofu_cid0_count: total_tofu_cid0_count,
        nonzero_cid_count: total_nonzero_cid_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_builder::SharedFontPool;
    use crate::streaming_pdf_kernel::{
        EditionLayoutMode, compose_in_memory_tanda_pdf_with_paper_code,
    };

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_hayro_300dpi_real_pdf_oracle_across_scripts_and_b70() {
        let pool = SharedFontPool::global();
        let find_font = |name: &str| -> &[u8] {
            pool.font_files
                .iter()
                .find(|(n, _, _)| n == name)
                .map(|(_, bytes, _)| bytes.as_slice())
                .unwrap_or_else(|| panic!("Missing font {} in SharedFontPool", name))
        };

        let cases = [
            (
                "Latn-es",
                "CharisSIL-Regular.ttf",
                0u8,
                false,
                "GEN 1:1 En el principio creó Dios los cielos y la tierra.",
            ),
            (
                "Latn-B70",
                "CharisSIL-Regular.ttf",
                4u8,
                false,
                "GEN 1:1 Braille tactil formato B70 lectura comunitaria.",
            ),
            (
                "Hebr-he",
                "Cardo-Regular.ttf",
                0u8,
                true,
                "GEN 1:1 בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ",
            ),
            (
                "Grek-grc",
                "EBGaramond-Regular.ttf",
                0u8,
                false,
                "JHN 1:1 Ἐν ἀρχῇ ἦν ὁ λόγος καὶ ὁ λόγος ἦν πρὸς τὸν θεόν",
            ),
            (
                "Arab-ar",
                "NotoNaskhArabic-Regular.ttf",
                0u8,
                true,
                "تكوين 1:1 في البدء خلق الله السماوات والأرض",
            ),
            (
                "Deva-hi",
                "NotoSansDevanagari-Regular.ttf",
                0u8,
                false,
                "उत्पत्ति १:१ आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।",
            ),
            (
                "Hans-zh",
                "NotoSansSC-Regular.ttf",
                0u8,
                false,
                "创世记 1:1 起初神创造天地。",
            ),
            (
                "Grek-grc",
                "EBGaramond-Regular.ttf",
                0u8,
                false,
                "ΕΝ ΑΡΧΗ ἐποίησεν ὁ Θεὸς τὸν οὐρανὸν καὶ τὴν γῆν.",
            ),
        ];

        for (label, font_name, paper_code, is_rtl, sample_text) in cases {
            let font = find_font(font_name);
            let pdf = compose_in_memory_tanda_pdf_with_paper_code(
                font,
                None,
                None,
                sample_text,
                None,
                1,
                paper_code,
                is_rtl,
                false,
                95,
                2,
                EditionLayoutMode::Standard,
            )
            .unwrap_or_else(|e| panic!("compose failed for {label}: {e}"));

            let rep = verify_pdf_300dpi_hayro_sauvola(&pdf, label)
                .unwrap_or_else(|e| panic!("hayro oracle failed for {label}: {e}"));
            assert!(
                rep.page_count >= 1,
                "Expected >= 1 rendered page for {label}"
            );
            assert!(
                rep.dark_ink_pixels > 50 && rep.full_page_ink_ratio > 0.0,
                "Expected dark ink > 50 px for {label}"
            );
            assert!(
                rep.mtf3_sauvola_ink_pixels > 0,
                "Expected MTF3+Sauvola ink pixels > 0 for {label}"
            );
            assert_eq!(
                rep.tofu_cid0_count, 0,
                "Expected 0 tofu CID0 glyphs for {label}"
            );
            assert!(
                rep.nonzero_cid_count > 0,
                "Expected nonzero CID glyphs > 0 for {label}"
            );
            assert!(
                rep.mtf3_sauvola_ink_ratio > 0.001 && rep.mtf3_sauvola_ink_ratio < 0.65,
                "MTF3 + Sauvola ink ratio out of readable band for {label}: {}",
                rep.mtf3_sauvola_ink_ratio
            );
            if paper_code == 4 {
                assert_eq!(
                    rep.page1_px,
                    (
                        (794.0_f32 * DPI_300_SCALE).floor() as usize,
                        (828.0_f32 * DPI_300_SCALE).floor() as usize
                    ),
                    "B70 300 DPI pixel canvas must match 794x828 pt"
                );
            }
        }
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_v2leb_06_hayro_stratified_6_scripts_ink_band_and_delta_chi() {
        let pool = SharedFontPool::global();
        let find_font = |name: &str| -> &[u8] {
            pool.font_files
                .iter()
                .find(|(n, _, _)| n == name)
                .map(|(_, bytes, _)| bytes.as_slice())
                .unwrap_or_else(|| panic!("Missing font {} in SharedFontPool", name))
        };

        let stratified = [
            (
                "es-Latn",
                "CharisSIL-Regular.ttf",
                false,
                "GEN 1:1 En el principio creó Dios los cielos y la tierra. Y la tierra estaba desordenada y vacía. ",
            ),
            (
                "ar-Arab",
                "NotoNaskhArabic-Regular.ttf",
                true,
                "تكوين 1:1 في البدء خلق الله السماوات والأرض وكانت الأرض خربة وخالية. ",
            ),
            (
                "he-Hebr",
                "Cardo-Regular.ttf",
                true,
                "GEN 1:1 בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ. ",
            ),
            (
                "hi-Deva",
                "NotoSansDevanagari-Regular.ttf",
                false,
                "उत्पत्ति १:१ आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की। ",
            ),
            (
                "zh-Hans",
                "NotoSansSC-Regular.ttf",
                false,
                "创世记 1:1 起初神创造天地。地是空虚混沌，渊面黑暗。 ",
            ),
            (
                "grc-Grek",
                "EBGaramond-Regular.ttf",
                false,
                "ΕΝ ΑΡΧΗ ἐποίησεν ὁ Θεὸς τὸν οὐρανὸν καὶ τὴν γῆν. ",
            ),
        ];

        let mut errs = Vec::new();
        for (label, font_name, is_rtl, unit) in stratified {
            let paragraph = unit.repeat(10);
            let font = find_font(font_name);
            let pdf = compose_in_memory_tanda_pdf_with_paper_code(
                font,
                None,
                None,
                &paragraph,
                None,
                1,
                0,
                is_rtl,
                false,
                180,
                1,
                EditionLayoutMode::Standard,
            )
            .unwrap_or_else(|e| panic!("compose failed for {label}: {e}"));

            match verify_pdf_300dpi_hayro_sauvola(&pdf, label) {
                Ok(rep) => {
                    let max_dchi = ((rep.nonzero_cid_count / 12).max(2)) as i32;
                    if rep.tofu_cid0_count != 0
                        || rep.nonzero_cid_count == 0
                        || !(0.015..=0.28).contains(&rep.mtf3_sauvola_ink_ratio)
                        || rep.delta_chi_page1.abs() > max_dchi
                    {
                        errs.push(format!(
                            "{label}: tofu={} nonzero={} full_ink={:.4} crop_mtf3_ink={:.4} dchi={}",
                            rep.tofu_cid0_count,
                            rep.nonzero_cid_count,
                            rep.full_page_ink_ratio,
                            rep.mtf3_sauvola_ink_ratio,
                            rep.delta_chi_page1
                        ));
                    }
                }
                Err(e) => errs.push(format!("{label}: err={e}")),
            }
        }
        assert!(
            errs.is_empty(),
            "Stratified 300 DPI hayro oracle failures: {}",
            errs.join(" | ")
        );
    }

    #[test]
    fn test_mr_sauvola_latin_font_on_hebrew_verse_fails_visual_oracle() {
        let pool = SharedFontPool::global();
        let (_, latin_font, _) = pool
            .font_files
            .iter()
            .find(|(n, _, _)| n == "CharisSIL-Regular.ttf")
            .expect("CharisSIL-Regular.ttf");

        let tofu_pdf = compose_in_memory_tanda_pdf_with_paper_code(
            latin_font,
            None,
            None,
            "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ",
            None,
            1,
            0,
            true,
            false,
            95,
            1,
            EditionLayoutMode::Standard,
        )
        .expect("PDF container builds even with missing glyphs");

        let res = verify_pdf_300dpi_hayro_sauvola(&tofu_pdf, "MR-Sauvola-tofu");
        assert!(
            res.is_err(),
            "MR-Sauvola: forcing Latin font on Hebrew verse must fail hayro glyph/visual validation, got {:?}",
            res
        );
    }
}
