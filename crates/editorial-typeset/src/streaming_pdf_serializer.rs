//! Serializador de Chunks `%PDF-1.7` (`BlobParts[]`) y Emisor `EmittedFontResource` (Costura `C2`, `SLICE-EKO-V2K-01`, `D12-V2K+`).
//!
//! Extraído limpiamente (`LCOM4 ∂(C)=0`) desde `streaming_pdf_kernel.rs` manteniendo idéntica
//! la API pública de `StreamingPdfSession` y evitando contención de compilación entre crates WASM/host.

use crate::imposition::{
    compose_2up_xobject_spread_pdf_stream, impose_4n_with_035mm_creep_and_inglis_guides,
};
use crate::streaming_pdf_kernel::{STREAMED_FIRST_DYNAMIC_OBJ_ID, StreamingPdfSession};
use flate2::Compression;
use flate2::write::ZlibEncoder;
use std::io::Write;
use subsetter::GlyphRemapper;

pub fn zlib_compress_bytes(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = ZlibEncoder::new(Vec::with_capacity(raw.len() / 2 + 64), Compression::fast());
    enc.write_all(raw).map_err(|e| e.to_string())?;
    enc.finish().map_err(|e| e.to_string())
}

pub fn strip_opentype_tables_in_memory(sfnt: &[u8]) -> Vec<u8> {
    if sfnt.len() < 12 {
        return sfnt.to_vec();
    }
    let sfnt_ver = &sfnt[0..4];
    if sfnt_ver != [0x00, 0x01, 0x00, 0x00] && sfnt_ver != b"OTTO" {
        return sfnt.to_vec();
    }
    let num_tables = u16::from_be_bytes([sfnt[4], sfnt[5]]) as usize;
    if sfnt.len() < 12 + num_tables * 16 {
        return sfnt.to_vec();
    }
    let mut kept: Vec<([u8; 4], u32, &[u8])> = Vec::with_capacity(num_tables);
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        let tag = [sfnt[rec], sfnt[rec + 1], sfnt[rec + 2], sfnt[rec + 3]];
        if matches!(
            &tag,
            b"GSUB" | b"GPOS" | b"GDEF" | b"DSIG" | b"hdmx" | b"VDMX" | b"LTSH"
        ) {
            continue;
        }
        let csum = u32::from_be_bytes([sfnt[rec + 4], sfnt[rec + 5], sfnt[rec + 6], sfnt[rec + 7]]);
        let off = u32::from_be_bytes([sfnt[rec + 8], sfnt[rec + 9], sfnt[rec + 10], sfnt[rec + 11]])
            as usize;
        let len = u32::from_be_bytes([
            sfnt[rec + 12],
            sfnt[rec + 13],
            sfnt[rec + 14],
            sfnt[rec + 15],
        ]) as usize;
        if off + len <= sfnt.len() {
            kept.push((tag, csum, &sfnt[off..off + len]));
        }
    }
    if kept.is_empty() || kept.len() == num_tables {
        return sfnt.to_vec();
    }
    let k_len = kept.len() as u16;
    let max_pow2 = 1u16 << (15 - k_len.leading_zeros() as u16);
    let search_range = max_pow2 * 16;
    let entry_selector = k_len.ilog2() as u16;
    let range_shift = k_len * 16 - search_range;
    let dir_size = 12 + kept.len() * 16;
    let mut out =
        Vec::with_capacity(dir_size + kept.iter().map(|t| (t.2.len() + 3) & !3).sum::<usize>());
    out.extend_from_slice(sfnt_ver);
    out.extend_from_slice(&k_len.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());
    out.resize(dir_size, 0);
    for (idx, (tag, csum, data)) in kept.iter().enumerate() {
        let off = out.len() as u32;
        let len = data.len() as u32;
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
        let rec = 12 + idx * 16;
        out[rec..rec + 4].copy_from_slice(tag);
        out[rec + 4..rec + 8].copy_from_slice(&csum.to_be_bytes());
        out[rec + 8..rec + 12].copy_from_slice(&off.to_be_bytes());
        out[rec + 12..rec + 16].copy_from_slice(&len.to_be_bytes());
    }
    out
}

pub fn subset_strip_and_compress_font(
    raw_font_bytes: &[u8],
    remapper: &GlyphRemapper,
) -> Result<(Vec<u8>, usize), String> {
    let subset_raw = subsetter::subset(raw_font_bytes, 0, remapper)
        .map_err(|e| format!("subsetter falló: {:?}", e))?;
    let stripped = strip_opentype_tables_in_memory(&subset_raw);
    let stripped_len = stripped.len();
    let compressed = zlib_compress_bytes(&stripped)?;
    Ok((compressed, stripped_len))
}

#[inline]
pub fn write_pdf_obj(out: &mut Vec<u8>, offs: &mut [usize], id: usize, body: &[u8]) {
    offs[id] = out.len();
    out.extend_from_slice(format!("{} 0 obj\n", id).as_bytes());
    out.extend_from_slice(body);
    out.extend_from_slice(b"\nendobj\n");
}

#[inline]
pub fn write_pdf_flate_stream_obj(
    out: &mut Vec<u8>,
    offs: &mut [usize],
    id: usize,
    dict_prefix: &str,
    stream_bytes: &[u8],
) {
    offs[id] = out.len();
    out.extend_from_slice(
        format!(
            "{} 0 obj\n<< {} /Filter /FlateDecode /Length {} >>\nstream\n",
            id,
            dict_prefix,
            stream_bytes.len()
        )
        .as_bytes(),
    );
    out.extend_from_slice(stream_bytes);
    out.extend_from_slice(b"\nendstream\nendobj\n");
}

pub struct EmittedFontResource {
    pub tag: &'static str,
    pub ps_name: String,
    pub compressed_sfnt: Vec<u8>,
    pub w_array: String,
    pub compressed_tounicode: Vec<u8>,
    pub dw: u16,
}

/// Ensambla un documento `%PDF-1.7` válido con **una única aparición de `/FontFile2` por fuente**.
#[allow(clippy::too_many_arguments)]
pub fn assemble_single_fontfile2_pdf(
    physical_w_pt: f64,
    physical_h_pt: f64,
    logical_w_pt: f64,
    logical_h_pt: f64,
    fonts: &[EmittedFontResource],
    form_xobject_streams: &[Vec<u8>],
    spread_xobject_refs: &[Vec<(String, usize)>],
    compressed_page_streams: &[Vec<u8>],
) -> Vec<u8> {
    assemble_single_fontfile2_pdf_with_outlines(
        physical_w_pt,
        physical_h_pt,
        logical_w_pt,
        logical_h_pt,
        fonts,
        form_xobject_streams,
        spread_xobject_refs,
        compressed_page_streams,
        &[],
    )
}

fn format_pdf_outline_title(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.chars().all(|c| (0x20..=0x7E).contains(&(c as u32))) {
        let mut esc = String::with_capacity(trimmed.len() + 4);
        esc.push('(');
        for ch in trimmed.chars() {
            match ch {
                '(' | ')' | '\\' => {
                    esc.push('\\');
                    esc.push(ch);
                }
                _ => esc.push(ch),
            }
        }
        esc.push(')');
        esc
    } else {
        let mut hex = String::from("<FEFF");
        for unit in trimmed.encode_utf16() {
            hex.push_str(&format!("{:04X}", unit));
        }
        hex.push('>');
        hex
    }
}

/// Ensambla un documento `%PDF-1.7` válido con `/FontFile2` único, `/Outlines` y Form XObjects de página.
#[allow(clippy::too_many_arguments)]
pub fn assemble_single_fontfile2_pdf_with_outlines(
    physical_w_pt: f64,
    physical_h_pt: f64,
    logical_w_pt: f64,
    logical_h_pt: f64,
    fonts: &[EmittedFontResource],
    form_xobject_streams: &[Vec<u8>],
    spread_xobject_refs: &[Vec<(String, usize)>],
    compressed_page_streams: &[Vec<u8>],
    outline_entries: &[(String, usize)],
) -> Vec<u8> {
    assemble_single_fontfile2_pdf_with_outlines_inner(
        physical_w_pt,
        physical_h_pt,
        logical_w_pt,
        logical_h_pt,
        fonts,
        form_xobject_streams,
        spread_xobject_refs,
        compressed_page_streams,
        outline_entries,
        None,
        true,
    )
}

/// Ensambla `%PDF-1.7` donde los Form XObjects son símbolos vectoriales `24×24` sin diccionario `/Font` (`SLICE-EV2NB-04`).
#[allow(clippy::too_many_arguments)]
pub fn assemble_single_fontfile2_pdf_with_vector_xobjects(
    physical_w_pt: f64,
    physical_h_pt: f64,
    logical_w_pt: f64,
    logical_h_pt: f64,
    fonts: &[EmittedFontResource],
    form_xobject_streams: &[Vec<u8>],
    spread_xobject_refs: &[Vec<(String, usize)>],
    compressed_page_streams: &[Vec<u8>],
    outline_entries: &[(String, usize)],
) -> Vec<u8> {
    assemble_single_fontfile2_pdf_with_outlines_inner(
        physical_w_pt,
        physical_h_pt,
        logical_w_pt,
        logical_h_pt,
        fonts,
        form_xobject_streams,
        spread_xobject_refs,
        compressed_page_streams,
        outline_entries,
        Some((24.0, 24.0)),
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn assemble_single_fontfile2_pdf_with_outlines_inner(
    physical_w_pt: f64,
    physical_h_pt: f64,
    logical_w_pt: f64,
    logical_h_pt: f64,
    fonts: &[EmittedFontResource],
    form_xobject_streams: &[Vec<u8>],
    spread_xobject_refs: &[Vec<(String, usize)>],
    compressed_page_streams: &[Vec<u8>],
    outline_entries: &[(String, usize)],
    xobj_bbox_pt: Option<(f64, f64)>,
    include_xobj_fonts: bool,
) -> Vec<u8> {
    let page_count = compressed_page_streams.len().max(1);
    let font_objs_count = fonts.len() * 5;
    let first_xobj_id = 3 + font_objs_count;
    let xobj_count = form_xobject_streams.len();
    let first_page_obj_id = first_xobj_id + xobj_count;
    let base_total_objects = 2 + font_objs_count + xobj_count + page_count * 2;
    let outline_count = outline_entries.len();
    let outlines_root_id = if outline_count > 0 {
        Some(base_total_objects + 1)
    } else {
        None
    };
    let total_objects = base_total_objects
        + if outline_count > 0 {
            1 + outline_count
        } else {
            0
        };

    let est_bytes: usize = fonts
        .iter()
        .map(|f| f.compressed_sfnt.len() + f.compressed_tounicode.len() + 640)
        .sum::<usize>()
        + compressed_page_streams
            .iter()
            .map(|p| p.len() + 240)
            .sum::<usize>()
        + outline_count * 128
        + 2048;

    let mut pdf_out = Vec::with_capacity(est_bytes);
    let mut offsets = vec![0usize; total_objects + 1];
    pdf_out.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");

    let catalog_body = if let Some(root_id) = outlines_root_id {
        format!("<< /Type /Catalog /Pages 2 0 R /Outlines {} 0 R >>", root_id)
    } else {
        "<< /Type /Catalog /Pages 2 0 R >>".to_string()
    };
    write_pdf_obj(&mut pdf_out, &mut offsets, 1, catalog_body.as_bytes());
    let kids_str: String = (0..page_count)
        .map(|i| format!("{} 0 R", first_page_obj_id + i * 2))
        .collect::<Vec<_>>()
        .join(" ");
    write_pdf_obj(
        &mut pdf_out,
        &mut offsets,
        2,
        format!(
            "<< /Type /Pages /Kids [ {} ] /Count {} >>",
            kids_str, page_count
        )
        .as_bytes(),
    );

    let mut font_res_parts = Vec::with_capacity(fonts.len());
    for (f_idx, f) in fonts.iter().enumerate() {
        let base_id = 3 + f_idx * 5;
        let desc_font_id = base_id + 1;
        let descriptor_id = base_id + 2;
        let fontfile_id = base_id + 3;
        let cmap_id = base_id + 4;
        font_res_parts.push(format!("/{} {} 0 R", f.tag, base_id));

        write_pdf_obj(
            &mut pdf_out,
            &mut offsets,
            base_id,
            format!(
                "<< /Type /Font /Subtype /Type0 /BaseFont /{} /Encoding /Identity-H /DescendantFonts [ {} 0 R ] /ToUnicode {} 0 R >>",
                f.ps_name, desc_font_id, cmap_id
            )
            .as_bytes(),
        );
        write_pdf_obj(
            &mut pdf_out,
            &mut offsets,
            desc_font_id,
            format!(
                "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {} 0 R /DW {} /W {} /CIDToGIDMap /Identity >>",
                f.ps_name, descriptor_id, f.dw, f.w_array
            )
            .as_bytes(),
        );
        let stem_v = if f.tag == "F3" { 120 } else { 80 };
        write_pdf_obj(
            &mut pdf_out,
            &mut offsets,
            descriptor_id,
            format!(
                "<< /Type /FontDescriptor /FontName /{} /Flags 4 /FontBBox [-200 -300 1200 1100] /ItalicAngle 0 /Ascent 900 /Descent -250 /CapHeight 700 /StemV {} /FontFile2 {} 0 R >>",
                f.ps_name, stem_v, fontfile_id
            )
            .as_bytes(),
        );
        write_pdf_flate_stream_obj(
            &mut pdf_out,
            &mut offsets,
            fontfile_id,
            "",
            &f.compressed_sfnt,
        );
        write_pdf_flate_stream_obj(
            &mut pdf_out,
            &mut offsets,
            cmap_id,
            "",
            &f.compressed_tounicode,
        );
    }
    let font_res_dict = font_res_parts.join(" ");

    let (xobj_w, xobj_h) = xobj_bbox_pt.unwrap_or((logical_w_pt, logical_h_pt));
    for (k_idx, xobj_stream) in form_xobject_streams.iter().enumerate() {
        let xobj_id = first_xobj_id + k_idx;
        let dict_prefix = if include_xobj_fonts {
            format!(
                "/Type /XObject /Subtype /Form /FormType 1 /BBox [0 0 {:.2} {:.2}] /Resources << /Font << {} >> >>",
                xobj_w, xobj_h, font_res_dict
            )
        } else {
            format!(
                "/Type /XObject /Subtype /Form /FormType 1 /BBox [0 0 {} {}]",
                xobj_w.round() as i64,
                xobj_h.round() as i64
            )
        };
        write_pdf_flate_stream_obj(
            &mut pdf_out,
            &mut offsets,
            xobj_id,
            &dict_prefix,
            xobj_stream,
        );
    }

    for i in 0..page_count {
        let page_id = first_page_obj_id + i * 2;
        let content_id = first_page_obj_id + 1 + i * 2;
        let xobj_res_part = if let Some(refs) = spread_xobject_refs.get(i).filter(|r| !r.is_empty())
        {
            let entries: String = refs
                .iter()
                .map(|(nm, idx)| format!("/{} {} 0 R", nm, first_xobj_id + *idx))
                .collect::<Vec<_>>()
                .join(" ");
            format!(" /XObject << {} >>", entries)
        } else {
            String::new()
        };
        write_pdf_obj(
            &mut pdf_out,
            &mut offsets,
            page_id,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << {} >>{} >> /Contents {} 0 R /UserUnit 1.0 >>",
                physical_w_pt, physical_h_pt, font_res_dict, xobj_res_part, content_id
            )
            .as_bytes(),
        );
        let fallback_empty;
        let stream_ref = if let Some(ps) = compressed_page_streams.get(i) {
            ps.as_slice()
        } else {
            fallback_empty =
                zlib_compress_bytes(b"BT /F1 10 Tf 42 740 Td [<0000>] TJ ET\n").unwrap_or_default();
            fallback_empty.as_slice()
        };
        write_pdf_flate_stream_obj(&mut pdf_out, &mut offsets, content_id, "", stream_ref);
    }

    if let Some(root_id) = outlines_root_id {
        let first_item_id = root_id + 1;
        let last_item_id = root_id + outline_count;
        write_pdf_obj(
            &mut pdf_out,
            &mut offsets,
            root_id,
            format!(
                "<< /Type /Outlines /First {} 0 R /Last {} 0 R /Count {} >>",
                first_item_id, last_item_id, outline_count
            )
            .as_bytes(),
        );
        for (idx, (title, page_0based)) in outline_entries.iter().enumerate() {
            let item_id = first_item_id + idx;
            let clamped_page_idx = (*page_0based).min(page_count.saturating_sub(1));
            let target_page_id = first_page_obj_id + clamped_page_idx * 2;
            let prev_part = if idx > 0 {
                format!(" /Prev {} 0 R", item_id - 1)
            } else {
                String::new()
            };
            let next_part = if idx + 1 < outline_count {
                format!(" /Next {} 0 R", item_id + 1)
            } else {
                String::new()
            };
            write_pdf_obj(
                &mut pdf_out,
                &mut offsets,
                item_id,
                format!(
                    "<< /Title {} /Parent {} 0 R{}{} /Dest [ {} 0 R /Fit ] >>",
                    format_pdf_outline_title(title),
                    root_id,
                    prev_part,
                    next_part,
                    target_page_id
                )
                .as_bytes(),
            );
        }
    }

    let xref_offset = pdf_out.len();
    pdf_out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", total_objects + 1).as_bytes(),
    );
    for off in offsets.iter().skip(1) {
        pdf_out.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
    }
    pdf_out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            total_objects + 1,
            xref_offset
        )
        .as_bytes(),
    );
    pdf_out
}

impl StreamingPdfSession {
    #[inline]
    pub(crate) fn active_font_resource_dict(&self) -> String {
        let mut res = String::from("/F1 3 0 R");
        if self.secondary_font_bytes.is_some() {
            res.push_str(" /F2 8 0 R");
        }
        if self.heading_font_bytes.is_some() {
            res.push_str(" /F3 13 0 R");
        }
        if self.tertiary_font_bytes.is_some() {
            res.push_str(" /F4 18 0 R");
        }
        res
    }

    /// Drena al vuelo los objetos `/Page + /Contents` generados en la última tanda como un fragmento
    /// binario listo para empujar a `BlobParts[]` en JS, liberando el `100%` de streams de página de la RAM WASM
    /// (`ISO 32000-1 §7.3.10`, `D1-V2I = 1B+`).
    pub fn drain_tanda_pdf_chunk(&mut self) -> Result<Vec<u8>, &'static str> {
        self.streamed_mode_active = true;
        let (logical_w_pt, logical_h_pt, physical_w_pt, physical_h_pt, spread_h_mm) =
            crate::streaming_pdf_kernel::resolve_session_page_geometry(
                self.paper_code,
                self.booklet_4n,
            );
        let font_res_dict = self.active_font_resource_dict();

        let mut chunk = Vec::new();
        if self.streamed_byte_cursor == 0 {
            let hdr = b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n";
            chunk.extend_from_slice(hdr);
        }

        if self.booklet_4n {
            // Drenar cuadernillos completos de 32 páginas lógicas (o esperar al cierre para el residuo < 32)
            while self.logical_pages_for_4n.len() >= 32 {
                let batch: Vec<String> = self.logical_pages_for_4n.drain(..32).collect();
                self.append_4n_signature_to_stream_chunk(
                    &batch,
                    logical_w_pt,
                    logical_h_pt,
                    physical_w_pt,
                    physical_h_pt,
                    spread_h_mm,
                    &font_res_dict,
                    &mut chunk,
                )?;
            }
            if chunk.is_empty() {
                // Comentario PDF válido ISO 32000-1 §7.2.3 para confirmar chunk retenido 4N (<32 págs) sin devolver 0 B
                chunk.extend_from_slice(b"%4N\n");
            }
        } else {
            let pending = std::mem::take(&mut self.compressed_page_streams);
            for comp_stream in pending {
                let page_id = STREAMED_FIRST_DYNAMIC_OBJ_ID + self.streamed_dynamic_offsets.len();
                let content_id = page_id + 1;

                let page_off = self.streamed_byte_cursor + chunk.len();
                self.streamed_dynamic_offsets.push(page_off);
                self.streamed_page_obj_ids.push(page_id);
                chunk.extend_from_slice(
                    format!(
                        "{} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << {} >> >> /Contents {} 0 R /UserUnit 1.0 >>\nendobj\n",
                        page_id, physical_w_pt, physical_h_pt, font_res_dict, content_id
                    )
                    .as_bytes(),
                );

                let content_off = self.streamed_byte_cursor + chunk.len();
                self.streamed_dynamic_offsets.push(content_off);
                chunk.extend_from_slice(
                    format!(
                        "{} 0 obj\n<<  /Filter /FlateDecode /Length {} >>\nstream\n",
                        content_id,
                        comp_stream.len()
                    )
                    .as_bytes(),
                );
                chunk.extend_from_slice(&comp_stream);
                chunk.extend_from_slice(b"\nendstream\nendobj\n");
            }
        }

        self.streamed_byte_cursor += chunk.len();
        Ok(chunk)
    }

    #[allow(clippy::too_many_arguments)]
    fn append_4n_signature_to_stream_chunk(
        &mut self,
        logical_pages: &[String],
        logical_w_pt: f64,
        logical_h_pt: f64,
        physical_w_pt: f64,
        physical_h_pt: f64,
        spread_h_mm: f64,
        font_res_dict: &str,
        chunk: &mut Vec<u8>,
    ) -> Result<(), &'static str> {
        let base_xobj_id = STREAMED_FIRST_DYNAMIC_OBJ_ID + self.streamed_dynamic_offsets.len();
        for (idx, lp) in logical_pages.iter().enumerate() {
            let xobj_id = base_xobj_id + idx;
            let comp = zlib_compress_bytes(lp.as_bytes()).map_err(|_| "zlib_err")?;
            let xobj_off = self.streamed_byte_cursor + chunk.len();
            self.streamed_dynamic_offsets.push(xobj_off);
            chunk.extend_from_slice(
                format!(
                    "{} 0 obj\n<< /Type /XObject /Subtype /Form /FormType 1 /BBox [0 0 {:.2} {:.2}] /Resources << /Font << {} >> >> /Filter /FlateDecode /Length {} >>\nstream\n",
                    xobj_id,
                    logical_w_pt,
                    logical_h_pt,
                    font_res_dict,
                    comp.len()
                )
                .as_bytes(),
            );
            chunk.extend_from_slice(&comp);
            chunk.extend_from_slice(b"\nendstream\nendobj\n");
        }

        let imp = impose_4n_with_035mm_creep_and_inglis_guides(
            logical_pages.len(),
            spread_h_mm,
            self.is_rtl,
        );
        for booklet in &imp.booklets {
            for spread in &booklet.spreads {
                let mut refs_entries = Vec::with_capacity(2);
                let left_name = spread
                    .left_page
                    .checked_sub(1)
                    .filter(|&idx| idx < logical_pages.len())
                    .map(|idx| {
                        let name = format!("Lp{}", idx + 1);
                        refs_entries.push(format!("/{} {} 0 R", name, base_xobj_id + idx));
                        name
                    });
                let right_name = spread
                    .right_page
                    .checked_sub(1)
                    .filter(|&idx| idx < logical_pages.len())
                    .map(|idx| {
                        let name = format!("Lp{}", idx + 1);
                        let entry = format!("/{} {} 0 R", name, base_xobj_id + idx);
                        if !refs_entries.contains(&entry) {
                            refs_entries.push(entry);
                        }
                        name
                    });
                let spread_ops = compose_2up_xobject_spread_pdf_stream(
                    left_name.as_deref(),
                    right_name.as_deref(),
                    logical_w_pt,
                    physical_h_pt,
                    spread_h_mm,
                    spread.creep_offset_mm,
                    self.is_rtl,
                );
                let comp_spread =
                    zlib_compress_bytes(spread_ops.as_bytes()).map_err(|_| "zlib_err")?;
                let page_id = STREAMED_FIRST_DYNAMIC_OBJ_ID + self.streamed_dynamic_offsets.len();
                let content_id = page_id + 1;
                let xobj_part = if refs_entries.is_empty() {
                    String::new()
                } else {
                    format!(" /XObject << {} >>", refs_entries.join(" "))
                };

                let page_off = self.streamed_byte_cursor + chunk.len();
                self.streamed_dynamic_offsets.push(page_off);
                self.streamed_page_obj_ids.push(page_id);
                chunk.extend_from_slice(
                    format!(
                        "{} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << {} >>{} >> /Contents {} 0 R /UserUnit 1.0 >>\nendobj\n",
                        page_id, physical_w_pt, physical_h_pt, font_res_dict, xobj_part, content_id
                    )
                    .as_bytes(),
                );

                let content_off = self.streamed_byte_cursor + chunk.len();
                self.streamed_dynamic_offsets.push(content_off);
                chunk.extend_from_slice(
                    format!(
                        "{} 0 obj\n<<  /Filter /FlateDecode /Length {} >>\nstream\n",
                        content_id,
                        comp_spread.len()
                    )
                    .as_bytes(),
                );
                chunk.extend_from_slice(&comp_spread);
                chunk.extend_from_slice(b"\nendstream\nendobj\n");
            }
        }
        Ok(())
    }

    fn build_emitted_fonts(&self) -> Result<Vec<EmittedFontResource>, &'static str> {
        let f1_ttf =
            ttf_parser::Face::parse(&self.primary_font_bytes, 0).map_err(|_| "invalid_f1_ttf")?;
        let (compressed_f1, _) =
            subset_strip_and_compress_font(&self.primary_font_bytes, &self.f1_state.remapper)
                .map_err(|_| "subset_f1_err")?;
        let f1_w_array = self.f1_state.build_w_array_pdf(&f1_ttf);
        let f1_tounicode = zlib_compress_bytes(&self.f1_state.build_tounicode_cmap_stream())
            .map_err(|_| "zlib_err")?;

        let mut fonts = vec![EmittedFontResource {
            tag: "F1",
            ps_name: "EkovozPrimary".to_string(),
            compressed_sfnt: compressed_f1,
            w_array: f1_w_array,
            compressed_tounicode: f1_tounicode,
            dw: 550,
        }];

        if let (Some(f2_raw), Some(f2_st)) =
            (self.secondary_font_bytes.as_ref(), self.f2_state.as_ref())
            && f2_st.remapper.num_gids() > 1
        {
            let f2_ttf = ttf_parser::Face::parse(f2_raw, 0).map_err(|_| "invalid_f2_ttf")?;
            let (comp_f2, _) = subset_strip_and_compress_font(f2_raw, &f2_st.remapper)
                .map_err(|_| "subset_f2_err")?;
            let w_arr = f2_st.build_w_array_pdf(&f2_ttf);
            let cmap = zlib_compress_bytes(&f2_st.build_tounicode_cmap_stream())
                .map_err(|_| "zlib_err")?;
            fonts.push(EmittedFontResource {
                tag: "F2",
                ps_name: "EkovozBridge".to_string(),
                compressed_sfnt: comp_f2,
                w_array: w_arr,
                compressed_tounicode: cmap,
                dw: 520,
            });
        }

        if let (Some(f3_raw), Some(f3_st)) =
            (self.heading_font_bytes.as_ref(), self.f3_state.as_ref())
            && f3_st.remapper.num_gids() > 1
        {
            let f3_ttf = ttf_parser::Face::parse(f3_raw, 0).map_err(|_| "invalid_f3_ttf")?;
            let (comp_f3, _) = subset_strip_and_compress_font(f3_raw, &f3_st.remapper)
                .map_err(|_| "subset_f3_err")?;
            let w_arr = f3_st.build_w_array_pdf(&f3_ttf);
            let cmap = zlib_compress_bytes(&f3_st.build_tounicode_cmap_stream())
                .map_err(|_| "zlib_err")?;
            fonts.push(EmittedFontResource {
                tag: "F3",
                ps_name: "EkovozHeadingBold".to_string(),
                compressed_sfnt: comp_f3,
                w_array: w_arr,
                compressed_tounicode: cmap,
                dw: 580,
            });
        }

        if let (Some(f4_raw), Some(f4_st)) =
            (self.tertiary_font_bytes.as_ref(), self.f4_state.as_ref())
            && f4_st.remapper.num_gids() > 1
        {
            let f4_ttf = ttf_parser::Face::parse(f4_raw, 0).map_err(|_| "invalid_f4_ttf")?;
            let (comp_f4, _) = subset_strip_and_compress_font(f4_raw, &f4_st.remapper)
                .map_err(|_| "subset_f4_err")?;
            let w_arr = f4_st.build_w_array_pdf(&f4_ttf);
            let cmap = zlib_compress_bytes(&f4_st.build_tounicode_cmap_stream())
                .map_err(|_| "zlib_err")?;
            fonts.push(EmittedFontResource {
                tag: "F4",
                ps_name: "EkovozTertiary".to_string(),
                compressed_sfnt: comp_f4,
                w_array: w_arr,
                compressed_tounicode: cmap,
                dw: 520,
            });
        }
        Ok(fonts)
    }

    /// Cierra una sesión en modo `BlobParts[]` emitiendo únicamente la cola final: cualquier página
    /// pendiente + los objetos reservados `1..=22` (`/Catalog`, `/Pages`, `/FontFile2` único por fuente) + `xref` + `trailer`.
    pub fn finish_streamed_tail(mut self) -> Result<(Vec<u8>, usize), &'static str> {
        let mut tail = self.drain_tanda_pdf_chunk()?;

        // Si quedó residuo < 32 páginas en modo 4N (o 0 páginas totales), volcar ahora antes de `obj 1..22`
        let (logical_w_pt, logical_h_pt, physical_w_pt, physical_h_pt, spread_h_mm) =
            crate::streaming_pdf_kernel::resolve_session_page_geometry(
                self.paper_code,
                self.booklet_4n,
            );
        let font_res_dict = self.active_font_resource_dict();

        // Retroceder `streamed_byte_cursor` al inicio de `tail` para calcular offsets absolutos coherentes
        let tail_start_offset = self.streamed_byte_cursor - tail.len();
        self.streamed_byte_cursor = tail_start_offset;

        if self.booklet_4n && !self.logical_pages_for_4n.is_empty() {
            let rem = std::mem::take(&mut self.logical_pages_for_4n);
            self.append_4n_signature_to_stream_chunk(
                &rem,
                logical_w_pt,
                logical_h_pt,
                physical_w_pt,
                physical_h_pt,
                spread_h_mm,
                &font_res_dict,
                &mut tail,
            )?;
        } else if self.streamed_page_obj_ids.is_empty() {
            let empty_comp = zlib_compress_bytes(b"BT /F1 10 Tf 42 740 Td [<0000>] TJ ET\n")
                .map_err(|_| "zlib_err")?;
            let page_id = STREAMED_FIRST_DYNAMIC_OBJ_ID + self.streamed_dynamic_offsets.len();
            let content_id = page_id + 1;
            self.streamed_dynamic_offsets
                .push(tail_start_offset + tail.len());
            self.streamed_page_obj_ids.push(page_id);
            tail.extend_from_slice(
                format!(
                    "{} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << {} >> >> /Contents {} 0 R /UserUnit 1.0 >>\nendobj\n",
                    page_id, physical_w_pt, physical_h_pt, font_res_dict, content_id
                )
                .as_bytes(),
            );
            self.streamed_dynamic_offsets
                .push(tail_start_offset + tail.len());
            tail.extend_from_slice(
                format!(
                    "{} 0 obj\n<<  /Filter /FlateDecode /Length {} >>\nstream\n",
                    content_id,
                    empty_comp.len()
                )
                .as_bytes(),
            );
            tail.extend_from_slice(&empty_comp);
            tail.extend_from_slice(b"\nendstream\nendobj\n");
        }

        let fonts = self.build_emitted_fonts()?;
        let total_pages = self.streamed_page_obj_ids.len().max(1);
        let stream_outlines_enabled = self
            .render_spec
            .has_ext_flag(crate::edition_render_spec::ext_flags::OUTLINE_BOOKMARKS)
            && !self.outline_entries.is_empty()
            && !self.streamed_page_obj_ids.is_empty();
        let outlines_root_id = if stream_outlines_enabled {
            Some(STREAMED_FIRST_DYNAMIC_OBJ_ID + self.streamed_dynamic_offsets.len())
        } else {
            None
        };
        let total_objects = (STREAMED_FIRST_DYNAMIC_OBJ_ID - 1)
            + self.streamed_dynamic_offsets.len()
            + if stream_outlines_enabled {
                1 + self.outline_entries.len()
            } else {
                0
            };
        let mut reserved_offsets = [0usize; STREAMED_FIRST_DYNAMIC_OBJ_ID];

        let write_reserved_obj = |buf: &mut Vec<u8>,
                                  offs: &mut [usize; STREAMED_FIRST_DYNAMIC_OBJ_ID],
                                  id: usize,
                                  body: &[u8]| {
            offs[id] = tail_start_offset + buf.len();
            buf.extend_from_slice(format!("{} 0 obj\n", id).as_bytes());
            buf.extend_from_slice(body);
            buf.extend_from_slice(b"\nendobj\n");
        };
        let write_reserved_flate = |buf: &mut Vec<u8>,
                                    offs: &mut [usize; STREAMED_FIRST_DYNAMIC_OBJ_ID],
                                    id: usize,
                                    stream_bytes: &[u8]| {
            offs[id] = tail_start_offset + buf.len();
            buf.extend_from_slice(
                format!(
                    "{} 0 obj\n<<  /Filter /FlateDecode /Length {} >>\nstream\n",
                    id,
                    stream_bytes.len()
                )
                .as_bytes(),
            );
            buf.extend_from_slice(stream_bytes);
            buf.extend_from_slice(b"\nendstream\nendobj\n");
        };

        let catalog_body = if let Some(root_id) = outlines_root_id {
            format!("<< /Type /Catalog /Pages 2 0 R /Outlines {} 0 R >>", root_id)
        } else {
            "<< /Type /Catalog /Pages 2 0 R >>".to_string()
        };
        write_reserved_obj(
            &mut tail,
            &mut reserved_offsets,
            1,
            catalog_body.as_bytes(),
        );
        let kids_str: String = self
            .streamed_page_obj_ids
            .iter()
            .map(|id| format!("{} 0 R", id))
            .collect::<Vec<_>>()
            .join(" ");
        write_reserved_obj(
            &mut tail,
            &mut reserved_offsets,
            2,
            format!(
                "<< /Type /Pages /Kids [ {} ] /Count {} >>",
                kids_str, total_pages
            )
            .as_bytes(),
        );

        for slot_idx in 0..4usize {
            let base_id = 3 + slot_idx * 5;
            let expected_tag = match slot_idx {
                0 => "F1",
                1 => "F2",
                2 => "F3",
                _ => "F4",
            };
            if let Some(f) = fonts.iter().find(|f| f.tag == expected_tag) {
                let desc_font_id = base_id + 1;
                let descriptor_id = base_id + 2;
                let fontfile_id = base_id + 3;
                let cmap_id = base_id + 4;
                let stem_v = if f.tag == "F3" { 120 } else { 80 };

                write_reserved_obj(
                    &mut tail,
                    &mut reserved_offsets,
                    base_id,
                    format!(
                        "<< /Type /Font /Subtype /Type0 /BaseFont /{} /Encoding /Identity-H /DescendantFonts [ {} 0 R ] /ToUnicode {} 0 R >>",
                        f.ps_name, desc_font_id, cmap_id
                    )
                    .as_bytes(),
                );
                write_reserved_obj(
                    &mut tail,
                    &mut reserved_offsets,
                    desc_font_id,
                    format!(
                        "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /{} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {} 0 R /DW {} /W {} /CIDToGIDMap /Identity >>",
                        f.ps_name, descriptor_id, f.dw, f.w_array
                    )
                    .as_bytes(),
                );
                write_reserved_obj(
                    &mut tail,
                    &mut reserved_offsets,
                    descriptor_id,
                    format!(
                        "<< /Type /FontDescriptor /FontName /{} /Flags 4 /FontBBox [-200 -300 1200 1100] /ItalicAngle 0 /Ascent 900 /Descent -250 /CapHeight 700 /StemV {} /FontFile2 {} 0 R >>",
                        f.ps_name, stem_v, fontfile_id
                    )
                    .as_bytes(),
                );
                write_reserved_flate(
                    &mut tail,
                    &mut reserved_offsets,
                    fontfile_id,
                    &f.compressed_sfnt,
                );
                write_reserved_flate(
                    &mut tail,
                    &mut reserved_offsets,
                    cmap_id,
                    &f.compressed_tounicode,
                );
            } else {
                let slot_declared = (slot_idx == 1 && self.secondary_font_bytes.is_some())
                    || (slot_idx == 2 && self.heading_font_bytes.is_some())
                    || (slot_idx == 3 && self.tertiary_font_bytes.is_some());
                if slot_declared {
                    write_reserved_obj(
                        &mut tail,
                        &mut reserved_offsets,
                        base_id,
                        b"<< /Type /Font /Subtype /Type0 /BaseFont /EkovozPrimary /Encoding /Identity-H /DescendantFonts [ 4 0 R ] /ToUnicode 7 0 R >>",
                    );
                    for unused_id in (base_id + 1)..=(base_id + 4) {
                        write_reserved_obj(&mut tail, &mut reserved_offsets, unused_id, b"null");
                    }
                } else {
                    for unused_id in base_id..=(base_id + 4) {
                        write_reserved_obj(&mut tail, &mut reserved_offsets, unused_id, b"null");
                    }
                }
            }
        }

        if let Some(root_id) = outlines_root_id {
            let count = self.outline_entries.len();
            let first_item_id = root_id + 1;
            let last_item_id = root_id + count;
            self.streamed_dynamic_offsets.push(tail_start_offset + tail.len());
            tail.extend_from_slice(
                format!(
                    "{} 0 obj\n<< /Type /Outlines /First {} 0 R /Last {} 0 R /Count {} >>\nendobj\n",
                    root_id, first_item_id, last_item_id, count
                )
                .as_bytes(),
            );
            for (idx, (title, page_0based)) in self.outline_entries.iter().enumerate() {
                let item_id = first_item_id + idx;
                let page_slot = (*page_0based).min(self.streamed_page_obj_ids.len().saturating_sub(1));
                let target_page_id = self.streamed_page_obj_ids[page_slot];
                let prev_part = if idx > 0 { format!(" /Prev {} 0 R", item_id - 1) } else { String::new() };
                let next_part = if idx + 1 < count { format!(" /Next {} 0 R", item_id + 1) } else { String::new() };
                self.streamed_dynamic_offsets.push(tail_start_offset + tail.len());
                tail.extend_from_slice(
                    format!(
                        "{} 0 obj\n<< /Title {} /Parent {} 0 R{}{} /Dest [ {} 0 R /Fit ] >>\nendobj\n",
                        item_id,
                        format_pdf_outline_title(title),
                        root_id,
                        prev_part,
                        next_part,
                        target_page_id
                    )
                    .as_bytes(),
                );
            }
        }

        let xref_offset = tail_start_offset + tail.len();
        tail.extend_from_slice(
            format!("xref\n0 {}\n0000000000 65535 f \n", total_objects + 1).as_bytes(),
        );
        for off in reserved_offsets.iter().skip(1) {
            tail.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
        }
        for off in &self.streamed_dynamic_offsets {
            tail.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
        }
        tail.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                total_objects + 1,
                xref_offset
            )
            .as_bytes(),
        );
        Ok((tail, total_pages))
    }

    /// Finaliza la sesión en un único buffer continuo `%PDF-1.7`.
    pub fn finish(mut self) -> Result<Vec<u8>, &'static str> {
        if self.streamed_mode_active {
            let (tail, _) = self.finish_streamed_tail()?;
            return Ok(tail);
        }
        let (logical_w_pt, logical_h_pt, physical_w_pt, physical_h_pt, spread_h_mm) =
            crate::streaming_pdf_kernel::resolve_session_page_geometry(
                self.paper_code,
                self.booklet_4n,
            );

        let mut form_xobject_streams = Vec::new();
        let mut spread_xobject_refs = Vec::new();
        if self.booklet_4n {
            if self.logical_pages_for_4n.is_empty() {
                self.logical_pages_for_4n.push(String::new());
            }
            for lp in &self.logical_pages_for_4n {
                form_xobject_streams
                    .push(zlib_compress_bytes(lp.as_bytes()).map_err(|_| "zlib_err")?);
            }
            let imp = impose_4n_with_035mm_creep_and_inglis_guides(
                self.logical_pages_for_4n.len(),
                spread_h_mm,
                self.is_rtl,
            );
            for booklet in &imp.booklets {
                for spread in &booklet.spreads {
                    let mut refs_for_spread = Vec::with_capacity(2);
                    let left_name = spread
                        .left_page
                        .checked_sub(1)
                        .filter(|&idx| idx < form_xobject_streams.len())
                        .map(|idx| {
                            let name = format!("Lp{}", idx + 1);
                            refs_for_spread.push((name.clone(), idx));
                            name
                        });
                    let right_name = spread
                        .right_page
                        .checked_sub(1)
                        .filter(|&idx| idx < form_xobject_streams.len())
                        .map(|idx| {
                            let name = format!("Lp{}", idx + 1);
                            if !refs_for_spread.iter().any(|(_, j)| *j == idx) {
                                refs_for_spread.push((name.clone(), idx));
                            }
                            name
                        });
                    let spread_ops = compose_2up_xobject_spread_pdf_stream(
                        left_name.as_deref(),
                        right_name.as_deref(),
                        logical_w_pt,
                        physical_h_pt,
                        spread_h_mm,
                        spread.creep_offset_mm,
                        self.is_rtl,
                    );
                    self.compressed_page_streams
                        .push(zlib_compress_bytes(spread_ops.as_bytes()).map_err(|_| "zlib_err")?);
                    spread_xobject_refs.push(refs_for_spread);
                }
            }
        } else if self.compressed_page_streams.is_empty() {
            self.compressed_page_streams.push(
                zlib_compress_bytes(b"BT /F1 10 Tf 42 740 Td [<0000>] TJ ET\n")
                    .map_err(|_| "zlib_err")?,
            );
        }

        let fonts = self.build_emitted_fonts()?;
        let outline_slice: &[(String, usize)] = if self
            .render_spec
            .has_ext_flag(crate::edition_render_spec::ext_flags::OUTLINE_BOOKMARKS)
        {
            &self.outline_entries
        } else {
            &[]
        };

        Ok(assemble_single_fontfile2_pdf_with_outlines(
            physical_w_pt,
            physical_h_pt,
            logical_w_pt,
            logical_h_pt,
            &fonts,
            &form_xobject_streams,
            &spread_xobject_refs,
            &self.compressed_page_streams,
            outline_slice,
        ))
    }
}
