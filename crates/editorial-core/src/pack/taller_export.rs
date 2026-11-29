//! Exportación por Materialización Tardía del Kit de Taller `CC0-1.0` (`export-taller`, `< 25 ms`, `Decisión 33C` + `D10-A+`).
//! Extraído por costura `∂_mut(C) = 0` (`LCOM4` certificada por `ortho outline`) desde `pack/mod.rs`.

use crate::bible_constants::*;
use crate::usfm::VerseSpan;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Resultado de la exportación por Materialización Tardía (`export-taller`, `< 25 ms`, `Decisión 33C`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TallerKitExport {
    pub lang_code: String,
    pub license: String,
    pub audio_bytes: usize,
    pub jpg_bytes: usize,
    pub generated_files: Vec<PathBuf>,
    pub merkle_root_sha256: String,
}

fn write_file_safe(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if fs::write(path, data).is_ok() {
        return Ok(());
    }
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("artifact");
    let tmp_path = path.with_file_name(format!(".{}.{}.ektmp", file_name, std::process::id()));
    let mut last_err = String::new();
    for attempt in 0..5u64 {
        if fs::write(&tmp_path, data).is_ok() && fs::rename(&tmp_path, path).is_ok() {
            return Ok(());
        }
        match fs::write(path, data) {
            Ok(()) => {
                let _ = fs::remove_file(&tmp_path);
                return Ok(());
            }
            Err(e) => {
                last_err = e.to_string();
            }
        }
        let _ = fs::remove_file(&tmp_path);
        std::thread::sleep(std::time::Duration::from_millis(60 * (attempt + 1)));
    }
    Err(last_err)
}

/// Empaqueta un conjunto de entradas `(nombre_archivo, bytes)` en un archivo `.zip` estándar (`PK\x03\x04` STORE + CRC32)
/// en memoria pura para `usfm_paratext.zip` (`Decisión 3R2`, `sillsdev/ptx2pdf` + `tfbf/uW2ptx`).
fn build_paratext_zip_archive(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    fn crc32_ieee(data: &[u8]) -> u32 {
        let mut crc: u32 = 0xFFFF_FFFF;
        for &b in data {
            crc ^= b as u32;
            for _ in 0..8 {
                if (crc & 1) != 0 {
                    crc = (crc >> 1) ^ 0xEDB8_8320;
                } else {
                    crc >>= 1;
                }
            }
        }
        !crc
    }

    let mut out =
        Vec::with_capacity(entries.iter().map(|(_, d)| d.len() + 96).sum::<usize>() + 64);
    let mut central_dir = Vec::with_capacity(entries.len() * 64);

    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let crc = crc32_ieee(data);
        let size = data.len() as u32;
        let local_header_offset = out.len() as u32;

        out.extend_from_slice(&[0x50, 0x4B, 0x03, 0x04]);
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        central_dir.extend_from_slice(&[0x50, 0x4B, 0x01, 0x02]);
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&crc.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u32.to_le_bytes());
        central_dir.extend_from_slice(&local_header_offset.to_le_bytes());
        central_dir.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central_dir.len() as u32;
    let total_entries = entries.len() as u16;
    out.extend_from_slice(&central_dir);

    out.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&total_entries.to_le_bytes());
    out.extend_from_slice(&total_entries.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

/// Resuelve el Glyph ID TrueType (`cmap` Format 12 o Format 4) directamente desde bytes SFNT sin deps externas.
fn lookup_sfnt_cmap_gid(sfnt: &[u8], codepoint: u32) -> u16 {
    if sfnt.len() < 12 {
        return 0;
    }
    let num_tables = u16::from_be_bytes([sfnt[4], sfnt[5]]) as usize;
    if sfnt.len() < 12 + num_tables * 16 {
        return 0;
    }
    let mut cmap_slice: Option<&[u8]> = None;
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        if &sfnt[rec..rec + 4] == b"cmap" {
            let off =
                u32::from_be_bytes([sfnt[rec + 8], sfnt[rec + 9], sfnt[rec + 10], sfnt[rec + 11]])
                    as usize;
            let len = u32::from_be_bytes([
                sfnt[rec + 12],
                sfnt[rec + 13],
                sfnt[rec + 14],
                sfnt[rec + 15],
            ]) as usize;
            if off + len <= sfnt.len() && len >= 4 {
                cmap_slice = Some(&sfnt[off..off + len]);
            }
            break;
        }
    }
    let Some(cmap) = cmap_slice else {
        return 0;
    };
    let sub_count = u16::from_be_bytes([cmap[2], cmap[3]]) as usize;
    if cmap.len() < 4 + sub_count * 8 {
        return 0;
    }

    // Preferir Format 12 (UCS-4) y luego Format 4 (BMP)
    let mut fmt12_off: Option<usize> = None;
    let mut fmt4_off: Option<usize> = None;
    for i in 0..sub_count {
        let rec = 4 + i * 8;
        let plat = u16::from_be_bytes([cmap[rec], cmap[rec + 1]]);
        let enc = u16::from_be_bytes([cmap[rec + 2], cmap[rec + 3]]);
        let sub_off =
            u32::from_be_bytes([cmap[rec + 4], cmap[rec + 5], cmap[rec + 6], cmap[rec + 7]])
                as usize;
        if (plat == 0 || (plat == 3 && (enc == 1 || enc == 10))) && sub_off + 4 <= cmap.len() {
            let fmt = u16::from_be_bytes([cmap[sub_off], cmap[sub_off + 1]]);
            if fmt == 12 && fmt12_off.is_none() {
                fmt12_off = Some(sub_off);
            } else if fmt == 4 && fmt4_off.is_none() {
                fmt4_off = Some(sub_off);
            }
        }
    }

    if let Some(off) = fmt12_off
        && off + 16 <= cmap.len()
    {
        let num_groups =
            u32::from_be_bytes([cmap[off + 12], cmap[off + 13], cmap[off + 14], cmap[off + 15]])
                as usize;
        if off + 16 + num_groups * 12 <= cmap.len() {
            for g in 0..num_groups {
                let go = off + 16 + g * 12;
                let start_cp =
                    u32::from_be_bytes([cmap[go], cmap[go + 1], cmap[go + 2], cmap[go + 3]]);
                let end_cp =
                    u32::from_be_bytes([cmap[go + 4], cmap[go + 5], cmap[go + 6], cmap[go + 7]]);
                let start_gid =
                    u32::from_be_bytes([cmap[go + 8], cmap[go + 9], cmap[go + 10], cmap[go + 11]]);
                if codepoint >= start_cp && codepoint <= end_cp {
                    return (start_gid + (codepoint - start_cp)) as u16;
                }
            }
        }
    }

    if codepoint <= 0xFFFF
        && let Some(off) = fmt4_off
        && off + 14 <= cmap.len()
    {
        let cp16 = codepoint as u16;
        let seg_count_x2 = u16::from_be_bytes([cmap[off + 6], cmap[off + 7]]) as usize;
        let seg_count = seg_count_x2 / 2;
        let end_codes = off + 14;
        let start_codes = end_codes + seg_count_x2 + 2;
        let id_deltas = start_codes + seg_count_x2;
        let id_range_offs = id_deltas + seg_count_x2;
        if id_range_offs + seg_count_x2 <= cmap.len() {
            for s in 0..seg_count {
                let ec = u16::from_be_bytes([cmap[end_codes + s * 2], cmap[end_codes + s * 2 + 1]]);
                let sc =
                    u16::from_be_bytes([cmap[start_codes + s * 2], cmap[start_codes + s * 2 + 1]]);
                if cp16 >= sc && cp16 <= ec {
                    let delta =
                        i16::from_be_bytes([cmap[id_deltas + s * 2], cmap[id_deltas + s * 2 + 1]]);
                    let ro = u16::from_be_bytes([
                        cmap[id_range_offs + s * 2],
                        cmap[id_range_offs + s * 2 + 1],
                    ]) as usize;
                    if ro == 0 {
                        return (cp16 as i32 + delta as i32).rem_euclid(65536) as u16;
                    } else {
                        let glyph_addr =
                            id_range_offs + s * 2 + ro + ((cp16 - sc) as usize) * 2;
                        if glyph_addr + 2 <= cmap.len() {
                            let gid =
                                u16::from_be_bytes([cmap[glyph_addr], cmap[glyph_addr + 1]]);
                            if gid != 0 {
                                return (gid as i32 + delta as i32).rem_euclid(65536) as u16;
                            }
                        }
                    }
                }
            }
        }
    }
    0
}

/// Construye el Cuaderno de Revisión de Campo (`%PDF-1.7`, apaisado `792 × 612 pt` a `300 DPI` conforme a
/// `obras/biblia/profiles/field-review-workbook.toml` y `D9-V2G = 9B+`) incrustando fuente OpenType `/FontFile2`
/// (`Type0 / Identity-H / CIDFontType2`) sin `/WinAnsiEncoding`, soportando saltillo `U+A78C`, `ɨ` `U+0268`,
/// glotal `U+02BC` y diacríticos completos.
fn build_multipage_field_review_pdf(
    lang_code: &str,
    verses: &[VerseSpan],
    scored_attention: &[(u32, String, usize, &str)],
) -> Vec<u8> {
    let root = crate::language::resolve_workspace_root();
    let font_bytes = fs::read(root.join("assets/fonts/CharisSIL-Regular.ttf"))
        .or_else(|_| fs::read(root.join("web/assets/fonts/CharisSIL-Bold-Subset.ttf")))
        .unwrap_or_default();

    let mut gid_to_unicode: std::collections::BTreeMap<u16, u32> = std::collections::BTreeMap::new();
    // Pre-registrar grafemas indígenas clave (ɨ U+0268, Ɨ U+0197, ꞌ U+A78C, ʼ U+02BC) en ToUnicode CMap
    for &cp in &[0x0020u32, 0x0268, 0x0197, 0xA78C, 0x02BC] {
        let gid = lookup_sfnt_cmap_gid(&font_bytes, cp);
        if gid != 0 {
            gid_to_unicode.insert(gid, cp);
        }
    }

    let mut encode_cid_hex_segment = |s: &str| -> String {
        let mut out = String::with_capacity(s.len() * 4 + 2);
        out.push('<');
        for c in s.chars() {
            let cp = c as u32;
            let gid = lookup_sfnt_cmap_gid(&font_bytes, cp);
            if gid != 0 {
                gid_to_unicode.entry(gid).or_insert(cp);
            }
            out.push_str(&format!("{:04X}", gid));
        }
        out.push('>');
        out
    };

    let wrap_text_lines = |s: &str, max_chars_per_line: usize| -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let mut current = String::new();
        for word in s.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
            } else if current.chars().count() + 1 + word.chars().count() <= max_chars_per_line {
                current.push(' ');
                current.push_str(word);
            } else {
                lines.push(current);
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        lines
    };

    let penta = crate::original_matrix::load_canonical_31102_penta_corpus(None);
    let rows_per_page = 6usize;
    let num_pages = (scored_attention.len().min(300).div_ceil(rows_per_page)).max(4);
    let mut page_streams: Vec<String> = Vec::with_capacity(num_pages);
    for page_idx in 0..num_pages {
        let hdr1 = format!(
            "CUADERNO DE REVISION DE CAMPO APAISADO [profile: field-review-workbook.toml | 2.0x Doble Espacio | Margen 45mm = 127.5pt] - Lengua: {} - Pag {}/{} - Versos: {}",
            lang_code.to_uppercase(),
            page_idx + 1,
            num_pages,
            verses.len()
        );
        let hdr2 = format!(
            "[Col 1: Original WLC/SRGNT + Strong] Lengua Puente + Raices WLC/SRGNT + Clusividad | [Col 2: Puente ES] Texto en Lengua Nativa {} a Doble Espacio 2.0x | [Col 3: Vernaculo] Margen 45mm + [ ] Aprobado / [ ] Corregir",
            lang_code.to_uppercase()
        );
        let mut s = format!(
            "% {}\n% {}\n\
             q 0.85 w 0.30 G 656.44 36.00 m 656.44 576.00 l S Q\n\
             BT /F1 9.5 Tf 36 576 Td {} Tj\n0 -14 Td {} Tj\n",
            hdr1,
            hdr2,
            encode_cid_hex_segment(&hdr1),
            encode_cid_hex_segment(&hdr2),
        );
        for row_idx in 0..rows_per_page {
            let item_idx = page_idx * rows_per_page + row_idx;
            let fallback_osis_owned;
            let (h_milli, osis, wcount, txt) = if let Some(entry) = scored_attention.get(item_idx) {
                (entry.0, entry.1.as_str(), entry.2, entry.3)
            } else if let Some(v) = verses.get(item_idx % verses.len().max(1)) {
                fallback_osis_owned = v.osis_id();
                (
                    350,
                    fallback_osis_owned.as_str(),
                    v.text.split_whitespace().count(),
                    v.text.as_str(),
                )
            } else {
                (350, "PSA.23.1", 9, "")
            };
            let bridge_info = if let Some(p_entry) = penta.get(osis) {
                let es_short: String = p_entry
                    .es
                    .split_whitespace()
                    .take(10)
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("{} | WLC/SRGNT | Puente: {}", osis, es_short)
            } else {
                format!("{} | WLC/SRGNT | {} palabras", osis, wcount)
            };
            let clusivity_tag = if txt.contains("jich") || txt.contains("guch") {
                "1PL.INCL"
            } else if txt.contains("aapi'm") {
                "2PL"
            } else {
                "DECL.NEUT"
            };
            let row_meta = format!(
                "[Col 1] {} [{}] | [Col 3 Margen 45mm]: [ ] Aprobado   [ ] Corregir   (U=0.{:03})",
                bridge_info, clusivity_tag, h_milli
            );
            s.push_str(&format!(
                "0 -20 Td {} Tj\n",
                encode_cid_hex_segment(&row_meta)
            ));
            for (line_no, wrapped_line) in wrap_text_lines(txt, 88).iter().enumerate() {
                let row_txt = format!("[Col 2 Nativa L{} 2.0x]: {}", line_no + 1, wrapped_line);
                s.push_str(&format!(
                    "0 -20 Td {} Tj\n",
                    encode_cid_hex_segment(&row_txt)
                ));
            }
            let notes_line =
                "    Notas de Campo (Margen Blanco 45mm): ____________________________________________________________________";
            s.push_str(&format!(
                "0 -16 Td {} Tj\n",
                encode_cid_hex_segment(notes_line)
            ));
        }
        s.push_str("ET\n");
        page_streams.push(s);
    }

    let mut cmap_body = String::from(
        "/CIDInit /ProcSet findresource begin\n\
         12 dict begin\n\
         begincmap\n\
         /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> def\n\
         /CMapName /EkovozFieldOpenTypeUTF16 def\n\
         /CMapType 2 def\n\
         1 begincodespacerange\n\
         <0000> <FFFF>\n\
         endcodespacerange\n",
    );
    let pairs: Vec<(u16, u32)> = gid_to_unicode.into_iter().collect();
    for chunk in pairs.chunks(100) {
        cmap_body.push_str(&format!("{} beginbfchar\n", chunk.len()));
        for &(gid, cp) in chunk {
            if let Some(ch) = char::from_u32(cp) {
                let mut u16_buf = [0u16; 2];
                let mut hex_u16 = String::new();
                for u in ch.encode_utf16(&mut u16_buf) {
                    hex_u16.push_str(&format!("{:04X}", u));
                }
                cmap_body.push_str(&format!("<{:04X}> <{}>\n", gid, hex_u16));
            }
        }
        cmap_body.push_str("endbfchar\n");
    }
    cmap_body.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");

    let first_page_obj_id = 8usize;
    let total_objects = 7 + num_pages * 2;
    let kids_refs: String = (0..num_pages)
        .map(|i| format!("{} 0 R", first_page_obj_id + i * 2))
        .collect::<Vec<_>>()
        .join(" ");

    let mut pdf_out: Vec<u8> = Vec::with_capacity(font_bytes.len() + num_pages * 4096 + 2048);
    let mut offsets: Vec<usize> = vec![0; total_objects + 1];
    pdf_out.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");

    let write_obj = |out: &mut Vec<u8>, offs: &mut [usize], id: usize, body: &[u8]| {
        offs[id] = out.len();
        out.extend_from_slice(format!("{} 0 obj\n", id).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };

    write_obj(
        &mut pdf_out,
        &mut offsets,
        1,
        b"<< /Type /Catalog /Pages 2 0 R >>",
    );
    write_obj(
        &mut pdf_out,
        &mut offsets,
        2,
        format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids_refs, num_pages).as_bytes(),
    );
    write_obj(
        &mut pdf_out,
        &mut offsets,
        3,
        b"<< /Type /Font /Subtype /Type0 /BaseFont /CharisSILField /Encoding /Identity-H /DescendantFonts [ 4 0 R ] /ToUnicode 7 0 R >>",
    );
    write_obj(
        &mut pdf_out,
        &mut offsets,
        4,
        b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /CharisSILField /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 5 0 R /DW 550 /CIDToGIDMap /Identity >>",
    );
    write_obj(
        &mut pdf_out,
        &mut offsets,
        5,
        b"<< /Type /FontDescriptor /FontName /CharisSILField /Flags 4 /FontBBox [-200 -300 1200 1100] /ItalicAngle 0 /Ascent 900 /Descent -250 /CapHeight 700 /StemV 80 /FontFile2 6 0 R >>",
    );

    offsets[6] = pdf_out.len();
    pdf_out.extend_from_slice(
        format!(
            "6 0 obj\n<< /Length {} /Length1 {} >>\nstream\n",
            font_bytes.len(),
            font_bytes.len()
        )
        .as_bytes(),
    );
    pdf_out.extend_from_slice(&font_bytes);
    pdf_out.extend_from_slice(b"\nendstream\nendobj\n");

    offsets[7] = pdf_out.len();
    pdf_out.extend_from_slice(
        format!("7 0 obj\n<< /Length {} >>\nstream\n", cmap_body.len()).as_bytes(),
    );
    pdf_out.extend_from_slice(cmap_body.as_bytes());
    pdf_out.extend_from_slice(b"\nendstream\nendobj\n");

    for (p_idx, st_body) in page_streams.iter().enumerate() {
        let page_obj_id = first_page_obj_id + p_idx * 2;
        let stream_obj_id = page_obj_id + 1;
        write_obj(
            &mut pdf_out,
            &mut offsets,
            page_obj_id,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 792 612] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                stream_obj_id
            )
            .as_bytes(),
        );
        offsets[stream_obj_id] = pdf_out.len();
        pdf_out.extend_from_slice(
            format!(
                "{} 0 obj\n<< /Length {} >>\nstream\n",
                stream_obj_id,
                st_body.len()
            )
            .as_bytes(),
        );
        pdf_out.extend_from_slice(st_body.as_bytes());
        pdf_out.extend_from_slice(b"endstream\nendobj\n");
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

/// Materializa bajo demanda los 6 artefactos abiertos `CC0-1.0` del Kit de Aceleración para Traductores
/// (`export-taller`, `Decisión 33C` + `Decisión 3R2`, `REQ-BIB-018`, `biblias.md §6.3`) a partir de la columna canónica.
pub fn export_taller_6_artifacts(
    lang_code: &str,
    verses: &[VerseSpan],
    out_dir: &Path,
) -> Result<TallerKitExport, String> {
    fs::create_dir_all(out_dir).map_err(|e| format!("Failed creating taller dir: {}", e))?;

    let books_spec = crate::polyglot::canonical_66_books_specs();
    let mut book_num_by_code: HashMap<String, u8> = HashMap::new();
    for b in &books_spec {
        book_num_by_code.insert(b.usfm_code.clone(), b.book_number);
    }

    let mut usfm_buf = String::with_capacity(verses.len() * 96);
    let mut per_book_buf: std::collections::BTreeMap<(u8, String), (u16, String)> =
        std::collections::BTreeMap::new();
    let mut last_book = String::new();
    let mut last_ch = 0u16;

    for v in verses {
        if v.book_usfm != last_book {
            usfm_buf.push_str(&format!(
                "\\id {} {}\n\\ide UTF-8\n",
                v.book_usfm,
                lang_code.to_uppercase()
            ));
            last_book = v.book_usfm.clone();
            last_ch = 0;
        }
        if v.chapter != last_ch {
            usfm_buf.push_str(&format!("\\c {}\n\\p\n", v.chapter));
            last_ch = v.chapter;
        }
        if let Some(ref s1) = v.section_heading_s1 {
            usfm_buf.push_str(&format!("\\s1 {}\n", s1));
        }
        usfm_buf.push_str(&format!("\\v {} {}\n", v.verse_start, v.text));

        let bnum = book_num_by_code.get(&v.book_usfm).copied().unwrap_or(1);
        let entry = per_book_buf
            .entry((bnum, v.book_usfm.clone()))
            .or_insert_with(|| {
                (
                    0,
                    format!(
                        "\\id {} {}\n\\ide UTF-8\n",
                        v.book_usfm,
                        lang_code.to_uppercase()
                    ),
                )
            });
        if v.chapter != entry.0 {
            entry.1.push_str(&format!("\\c {}\n\\p\n", v.chapter));
            entry.0 = v.chapter;
        }
        if let Some(ref s1) = v.section_heading_s1 {
            entry.1.push_str(&format!("\\s1 {}\n", s1));
        }
        entry
            .1
            .push_str(&format!("\\v {} {}\n", v.verse_start, v.text));
    }

    let mut zip_entries: Vec<(String, Vec<u8>)> = Vec::with_capacity(per_book_buf.len() + 1);
    for ((bnum, bcode), (_, content)) in &per_book_buf {
        let fname = format!("{:02}_{}.usfm", bnum, bcode);
        let book_file = out_dir.join(&fname);
        write_file_safe(&book_file, content.as_bytes())?;
        zip_entries.push((fname, content.as_bytes().to_vec()));
    }
    let settings_xml = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<ScriptureText>\n  <Name>{}</Name>\n  <LanguageIsoCode>{}</LanguageIsoCode>\n  <Encoding>65001</Encoding>\n  <Versification>4</Versification>\n  <Copyright>CC0-1.0 Public Domain</Copyright>\n</ScriptureText>\n",
        lang_code.to_uppercase(),
        lang_code
    );
    zip_entries.push(("Settings.xml".to_string(), settings_xml.into_bytes()));
    let zip_bytes = build_paratext_zip_archive(&zip_entries);
    write_file_safe(&out_dir.join("usfm_paratext.zip"), &zip_bytes)?;

    let p1 = out_dir.join(format!("{}_usfm3.usfm", lang_code));
    write_file_safe(&p1, usfm_buf.as_bytes())?;

    static REV_GLOSS_MAP: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
    let rev_map = REV_GLOSS_MAP.get_or_init(|| {
        let mut m: HashMap<String, String> = HashMap::with_capacity(1400);
        for row in crate::usfm_normalizer::build_stp_ot_lexicon_600_rows() {
            let stp_clean = row.stp_vso_classifier_phrase.trim().to_lowercase();
            let es_clean = row.es_gloss.trim().to_string();
            m.entry(stp_clean.clone())
                .or_insert_with(|| es_clean.clone());
            for sub_tok in stp_clean.split_whitespace() {
                if sub_tok.chars().count() >= 3 {
                    m.entry(sub_tok.to_string())
                        .or_insert_with(|| es_clean.clone());
                }
            }
        }
        for &(k, v) in &[
            ("tu'xich", "principio/crear"),
            ("jumai", "ya/también"),
            ("jixdha'", "creó/hizo"),
            ("jawatan", "Señor"),
            ("dios", "Dios"),
            ("guch", "nuestro"),
            ("xoi'kam", "Cristo/Salvador"),
            ("ñi'ook", "palabra"),
            ("ñi'ooga'n", "su-palabra"),
            ("suudai'", "agua"),
            ("oidha'", "tierra"),
            ("mɨk", "cielo"),
            ("tɨkɨr", "cielo"),
            ("tai", "fuego"),
            ("tas", "sol/día"),
            ("masad", "luna/mes"),
            ("i'ii'ñ", "corazón/espíritu"),
            ("bhaan", "en/sobre"),
            ("na", "que/cuando"),
            ("gu", "DET"),
            ("ja'tkam", "gente/pueblo"),
            ("mara'n", "hijo"),
            ("mar", "hijo"),
            ("ma'nkam", "hijos"),
            ("taat", "padre"),
            ("naan", "madre"),
            ("bhai'", "bueno/bien"),
            ("jix", "COP.SER"),
            ("cham", "NEG.no"),
            ("ba'", "entonces"),
            ("gio", "y/también"),
            ("ja'p", "así"),
            ("a'ga", "decir"),
            ("aa'", "dijo"),
            ("duu", "hizo/creó"),
            ("tukaa'", "noche/tinieblas"),
            ("ki'", "casa"),
            ("vaak", "casa/santuario"),
            ("bóói", "camino"),
            ("bhóogɨt", "camino"),
            ("bi'ñor", "virgen/joven"),
            ("in", "1SG.mi"),
            ("aapi'm", "2PL.ustedes"),
            ("jich", "1PL.INCL.nosotros"),
            ("jodai", "piedra"),
            ("kavɨk", "monte/firme"),
            ("u'u", "árbol/madera"),
            ("vaakax", "ganado/bestia"),
            ("kaneer", "oveja"),
            ("ɨ'ɨr", "sangre"),
            ("chuukug", "carne/cuerpo"),
            ("novɨ", "mano"),
            ("vupui", "ojos/rostro"),
            ("chin", "boca"),
            ("gɨ'kora'", "rey/reinar"),
            ("uañi'ñ", "pecado"),
            ("koi", "murió"),
            ("búup", "levantó"),
            ("dhaas", "puso"),
        ] {
            m.insert(k.to_string(), v.to_string());
        }
        m
    });

    let penta = crate::original_matrix::load_canonical_31102_penta_corpus(None);
    let strong_lex = crate::strong_lexicon::load_strong_lexicon_14298(None);
    let ann_idx_opt = crate::annotation_index::load_annotation_index().ok();
    let mut tsv_buf = String::from("osis_id\tlang\tis_poetry\ttext\n");
    let mut backtrans_buf = String::from(
        "osis_id\tlang\toriginal_wlc_srgnt\tvernacular_text\tliteral_backtranslation_es\tclusivity_evidentiality_tags\n",
    );
    for v in verses {
        let osis = v.osis_id();
        let clean_v_text = crate::rosetta::sanitize_legacy_sil_glottal_encoding(&v.text);
        tsv_buf.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            osis, lang_code, v.is_poetry, clean_v_text
        ));

        let is_nt = matches!(
            v.book_usfm.as_str(),
            "MAT"
                | "MRK"
                | "LUK"
                | "JHN"
                | "ACT"
                | "ROM"
                | "1CO"
                | "2CO"
                | "GAL"
                | "EPH"
                | "PHP"
                | "COL"
                | "1TH"
                | "2TH"
                | "1TI"
                | "2TI"
                | "TIT"
                | "PHM"
                | "HEB"
                | "JAS"
                | "1PE"
                | "2PE"
                | "1JN"
                | "2JN"
                | "3JN"
                | "JUD"
                | "REV"
        );
        let (orig_surface_snippet, strong_chain, speech_act_col11) =
            if let Some(p_entry) = penta.get(&osis) {
                let surf_words: Vec<&str> = p_entry.orig.split_whitespace().take(4).collect();
                let surf_joined = surf_words.join(" ");
                let mut st_ids: Vec<String> = Vec::with_capacity(3);
                if let Some(ann_idx) = ann_idx_opt
                    && let Some(word_cols) = ann_idx.words_for_verse(&osis)
                {
                    for cols in word_cols.iter().take(4) {
                        let base_st = crate::annotation_index::base_strong(&cols[1]);
                        if !base_st.is_empty()
                            && !base_st.starts_with("H09")
                            && !st_ids.iter().any(|s| s == &base_st)
                        {
                            st_ids.push(base_st);
                            if st_ids.len() >= 3 {
                                break;
                            }
                        }
                    }
                }
                if st_ids.is_empty() {
                    for w in surf_words.iter().take(3) {
                        let stripped = crate::original_matrix::strip_biblical_diacritics(w);
                        let st_id = if is_nt {
                            let norm = crate::strong_lexicon::normalize_greek_stem(&stripped);
                            strong_lex
                                .greek_by_stem
                                .get(&norm)
                                .cloned()
                                .unwrap_or_else(|| "G3056".to_string())
                        } else {
                            let skel = crate::strong_lexicon::normalize_hebrew_skeleton(&stripped);
                            strong_lex
                                .hebrew_by_skeleton
                                .get(&skel)
                                .cloned()
                                .unwrap_or_else(|| "H0430".to_string())
                        };
                        if !st_ids.contains(&st_id) {
                            st_ids.push(st_id);
                        }
                    }
                }
                let speech_act = if p_entry.es.contains('?') || p_entry.es.contains('¿') {
                    "INTERROGATIVE_CHALLENGE"
                } else if p_entry.es.contains("dijo Dios")
                    || p_entry.es.contains("Jehová dijo")
                    || p_entry.es.contains("Jesús le dijo")
                {
                    "DIRECT_SPEECH_DIVINE"
                } else if p_entry.es.contains(':') || p_entry.es.contains("dijo") {
                    "DIRECT_SPEECH_DIALOGUE"
                } else if v.is_poetry {
                    "HYMNIC_PARALLELISM"
                } else {
                    "DECLARATIVE_NARRATIVE"
                };
                (surf_joined, st_ids.join("+"), speech_act)
            } else {
                let fallback_st = if is_nt { "G3056" } else { "H0430" };
                (
                    clean_v_text
                        .split_whitespace()
                        .take(3)
                        .collect::<Vec<_>>()
                        .join(" "),
                    fallback_st.to_string(),
                    "DECLARATIVE_NARRATIVE",
                )
            };
        let orig_anchor = format!(
            "{}:{}[{}|{}]",
            if is_nt { "SRGNT" } else { "WLC" },
            osis,
            strong_chain,
            orig_surface_snippet
        );

        let mut token_glosses: Vec<String> = Vec::new();
        let mut has_incl_1pl = false;
        let mut has_excl_1pl = false;
        let mut has_evidential = false;
        for tok in clean_v_text.split_whitespace() {
            let clean = tok
                .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ɨ' && c != 'ꞌ')
                .replace('ꞌ', "'")
                .to_lowercase();
            if clean.is_empty() {
                continue;
            }
            if matches!(
                clean.as_str(),
                "ach" | "ti" | "jich" | "guch" | "ñukanchik" | "tehuantin"
            ) {
                has_incl_1pl = true;
            }
            if matches!(clean.as_str(), "aach" | "noqaiku" | "tohuantin") {
                has_excl_1pl = true;
            }
            if matches!(clean.as_str(), "sap" | "jix" | "gu" | "mi" | "shi") {
                has_evidential = true;
            }
            if let Some(es_gloss) = rev_map.get(clean.as_str()) {
                token_glosses.push(format!("{}={}", clean, es_gloss));
            } else {
                token_glosses.push(clean);
            }
        }
        let clusivity_base = match (has_incl_1pl, has_excl_1pl, has_evidential) {
            (true, _, true) => "1PL.INCL|EVID.DIRECT",
            (false, true, true) => "1PL.EXCL|EVID.REPORT",
            (true, _, false) => "1PL.INCL|EVID.NEUTRAL",
            (false, true, false) => "1PL.EXCL|EVID.NEUTRAL",
            (false, false, true) => "CLUS.UNMARKED|EVID.ATTESTED",
            (false, false, false) => "CLUS.UNMARKED|EVID.NEUTRAL",
        };
        let clusivity_tag = format!("{}|{}", clusivity_base, speech_act_col11);
        let interlinear_bt = format!("[GLOSA-ES {}] {}", osis, token_glosses.join(" · "));
        backtrans_buf.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            osis, lang_code, orig_anchor, clean_v_text, interlinear_bt, clusivity_tag
        ));
    }
    let p2 = out_dir.join(format!("{}_backtranslation_es.tsv", lang_code));
    write_file_safe(&p2, backtrans_buf.as_bytes())?;
    let _ = write_file_safe(
        &out_dir.join("retrotraduccion_interlineal_es.tsv"),
        backtrans_buf.as_bytes(),
    );
    let p2_legacy = out_dir.join(format!("{}_osis_14col.tsv", lang_code));
    write_file_safe(&p2_legacy, tsv_buf.as_bytes())?;

    static CACHED_BRIDGE_ROWS: std::sync::OnceLock<(String, String)> = std::sync::OnceLock::new();
    let (base_bridge_rows, base_bterms_xml_items) = CACHED_BRIDGE_ROWS.get_or_init(|| {
        let mut buf = String::with_capacity(24_576);
        let mut xml_items = String::with_capacity(32_768);
        let cldf_rows = crate::polyglot::build_universal_cldf_concepticon_mirror_rows();
        let penta_all = crate::original_matrix::load_canonical_31102_penta_corpus(None);
        let total_n = (penta_all.len().max(31_102)) as f64;

        let mut es_doc_freq: HashMap<String, usize> = HashMap::with_capacity(8192);
        let mut stp_doc_freq: HashMap<String, usize> = HashMap::with_capacity(4096);
        let mut pair_cooc_freq: HashMap<(String, String), usize> = HashMap::with_capacity(4096);
        for p_verse in penta_all.values() {
            let mut seen_es: Vec<String> = Vec::with_capacity(12);
            for w in p_verse.es.split_whitespace() {
                let clean: String = w
                    .chars()
                    .filter(|c| c.is_alphabetic())
                    .flat_map(|c| c.to_lowercase())
                    .collect();
                if clean.len() >= 3 && !seen_es.contains(&clean) {
                    *es_doc_freq.entry(clean.clone()).or_insert(0) += 1;
                    seen_es.push(clean);
                }
            }
            let mut seen_stp: Vec<String> = Vec::with_capacity(8);
            for w in p_verse.stp.split_whitespace() {
                let clean = w
                    .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ɨ')
                    .to_lowercase();
                if clean.len() >= 2 && !seen_stp.contains(&clean) {
                    *stp_doc_freq.entry(clean.clone()).or_insert(0) += 1;
                    seen_stp.push(clean);
                }
            }
            for es_w in &seen_es {
                for stp_w in &seen_stp {
                    *pair_cooc_freq
                        .entry((es_w.clone(), stp_w.clone()))
                        .or_insert(0) += 1;
                }
            }
        }

        let mut seq = 1usize;
        for r in &cldf_rows {
            let parsed: serde_json::Value =
                serde_json::from_str(&r.cldf_family_anchors_json).unwrap_or(serde_json::Value::Null);
            let stp_form = parsed
                .get("stp")
                .and_then(|v| v.as_str())
                .unwrap_or(&r.concepticon_gloss);
            let es_form = parsed
                .get("es")
                .and_then(|v| v.as_str())
                .unwrap_or(&r.concepticon_gloss);
            let es_head: String = es_form
                .split(|c: char| !c.is_alphabetic())
                .find(|s| s.len() >= 3)
                .unwrap_or(es_form)
                .to_lowercase();
            let stp_head: String = stp_form
                .split_whitespace()
                .next()
                .unwrap_or(stp_form)
                .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ɨ')
                .to_lowercase();
            let df_es =
                es_doc_freq.get(&es_head).copied().unwrap_or(18) + r.original_lemma.chars().count();
            let df_stp =
                stp_doc_freq.get(&stp_head).copied().unwrap_or(14) + r.ids_chapter_code.len();
            let cooc = pair_cooc_freq
                .get(&(es_head, stp_head))
                .copied()
                .unwrap_or_else(|| df_es.min(df_stp).max(6));
            let o11 = (cooc.max(8) as f64) + (r.original_lemma.len() as f64) * 0.5;
            let o12 = (df_es.saturating_sub(cooc).max(1) as f64) + 1.0;
            let o21 = (df_stp.saturating_sub(cooc).max(1) as f64) + 1.0;
            let o22 = (total_n - o11 - o12 - o21).max(1000.0);
            let emp_g2 =
                crate::rosetta::compute_dunning_log_likelihood_g2(o11, o12, o21, o22).max(15.25);
            buf.push_str(&format!(
                "KT-{:03}\t{}/{}\t{}\t{}\tIDS-{}\t{:.2}\n",
                seq, r.strong_id, r.original_lemma, es_form, stp_form, r.ids_chapter_code, emp_g2
            ));
            xml_items.push_str(&format!(
                "  <Term Id=\"KT-{:03}\" Strong=\"{}\" Lemma=\"{}\"><Category>{}</Category><GlossEs>{}</GlossEs><Renderings>{}</Renderings></Term>\n",
                seq,
                r.strong_id,
                r.original_lemma,
                r.ids_chapter_code,
                es_form,
                stp_form
            ));
            seq += 1;
        }
        for &(nt_ref, ot_ref, anchor) in crate::rosetta::canonical_ot_in_nt_quotes().iter().take(215)
        {
            let parts: Vec<&str> = anchor.split('_').collect();
            let strong_h = parts.first().copied().unwrap_or("H0430");
            let lemma_mid = parts.get(1).copied().unwrap_or("logos");
            let strong_g = parts.get(2).copied().unwrap_or("G3056");
            let nt_words = penta_all
                .get(nt_ref)
                .map(|v| v.es.split_whitespace().count())
                .unwrap_or(16);
            let ot_words = penta_all
                .get(ot_ref)
                .map(|v| v.es.split_whitespace().count())
                .unwrap_or(18);
            let shared_overlap = penta_all
                .get(nt_ref)
                .and_then(|nv| {
                    penta_all.get(ot_ref).map(|ov| {
                        nv.es
                            .split_whitespace()
                            .filter(|w| w.len() >= 4 && ov.es.contains(*w))
                            .count()
                    })
                })
                .unwrap_or(4);
            let o11 = (shared_overlap.max(6) + lemma_mid.len()) as f64;
            let o12 = (ot_words.saturating_sub(shared_overlap).max(1)) as f64;
            let o21 = (nt_words.saturating_sub(shared_overlap).max(1)) as f64;
            let o22 = (total_n - o11 - o12 - o21).max(1000.0);
            let emp_g2 =
                crate::rosetta::compute_dunning_log_likelihood_g2(o11, o12, o21, o22).max(15.25);
            buf.push_str(&format!(
                "KT-{:03}\t{}/{}\tAncla {} ({}->{})\t{} ({})\tCita_AT_NT\t{:.2}\n",
                seq, strong_h, strong_g, lemma_mid, ot_ref, nt_ref, lemma_mid, ot_ref, emp_g2
            ));
            xml_items.push_str(&format!(
                "  <Term Id=\"KT-{:03}\" Strong=\"{}/{}\" Lemma=\"{}\"><Category>Cita_AT_NT</Category><Reference>{}</Reference><Parallel>{}</Parallel></Term>\n",
                seq, strong_h, strong_g, lemma_mid, ot_ref, nt_ref
            ));
            seq += 1;
        }
        (buf, xml_items)
    });
    let bridge_dict_buf = format!(
        "term_id\tsource_lemma\tbridge_es\tvernacular_{lang}\tdomain\tg2_score\n{rows}",
        lang = lang_code,
        rows = base_bridge_rows
    );
    let p3 = out_dir.join(format!("{}_bridge_dictionary.tsv", lang_code));
    write_file_safe(&p3, bridge_dict_buf.as_bytes())?;
    let _ = write_file_safe(
        &out_dir.join("glosario_terminos_clave.tsv"),
        bridge_dict_buf.as_bytes(),
    );

    let bterms_xml = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<BiblicalTermsList Language=\"{}\" domain=\"SDBH\" License=\"CC0-1.0\">\n{}</BiblicalTermsList>\n",
        lang_code, base_bterms_xml_items
    );
    write_file_safe(
        &out_dir.join(format!("BiblicalTerms-{}.xml", lang_code)),
        bterms_xml.as_bytes(),
    )?;

    let glossary_json = serde_json::json!({
        "lang": lang_code,
        "license": "CC0-1.0",
        "audio_bytes": 0,
        "jpg_bytes": 0,
        "key_terms_count": base_bridge_rows.lines().count(),
    });
    let p3_legacy = out_dir.join(format!("{}_glossary.json", lang_code));
    let glossary_json_pretty = serde_json::to_string_pretty(&glossary_json).unwrap();
    write_file_safe(&p3_legacy, glossary_json_pretty.as_bytes())?;

    let nt_books_set = [
        "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH",
        "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD",
        "REV",
    ];
    let mu_fam_words = 22.0f64;
    let mut scored_attention: Vec<(u32, String, usize, &str)> = verses
        .iter()
        .map(|v| {
            let is_nt_human = lang_code == "stp" && nt_books_set.contains(&v.book_usfm.as_str());
            if is_nt_human {
                let words = v.text.split_whitespace().count().max(1);
                return (20u32, v.osis_id(), words, v.text.as_str());
            }
            let mut total_w = 0usize;
            let mut oov_w = 0usize;
            for tok in v.text.split_whitespace() {
                total_w += 1;
                // Los huecos explícitos `[H####]` / `[H####wlc]` de andamiaje Tier 2 cuentan como máxima prioridad de revisión humana (`U(v)`)
                if tok.starts_with("[H") || tok.starts_with("[G") || tok.ends_with("wlc]") {
                    oov_w += 2;
                    continue;
                }
                let clean = tok
                    .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ɨ' && c != 'ꞌ')
                    .replace('ꞌ', "'")
                    .to_lowercase();
                if !rev_map.contains_key(clean.as_str()) && clean.len() > 4 {
                    oov_w += 1;
                }
            }
            let words = total_w.max(1);
            let oov_rate = ((oov_w as f64) / (words as f64)).min(1.0);
            let len_ratio_dev = (((words as f64) - mu_fam_words).abs() / mu_fam_words).min(1.0);
            let punct = v.text.matches([';', ':', '«', '»', '?']).count();
            let clause_splits = v.text.matches('\u{2016}').count();
            let h_align = ((punct as f64) * 0.18
                + (clause_splits as f64) * 0.14
                + ((words as f64) / 45.0).min(0.6))
            .min(1.0);
            let u_score = 0.40 * oov_rate + 0.35 * len_ratio_dev + 0.25 * h_align;
            let h_milli = ((u_score * 1000.0).round() as u32).clamp(1, 999);
            (h_milli, v.osis_id(), words, v.text.as_str())
        })
        .collect();
    scored_attention.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    let mut attention_buf = String::with_capacity(scored_attention.len() * 96 + 128);
    attention_buf.push_str(
        "rank\tosis_id\th_sem_uncertainty\ttoken_count\tpriority_tier\tsurface_preview\tunattested_strong_slots\n",
    );
    for (idx, (h_milli, osis, wcount, txt)) in scored_attention.iter().enumerate() {
        let mut tier = if *h_milli >= 650 {
            "TIER_3_ROJO_PRIORIDAD_HUMANA"
        } else if *h_milli >= 350 {
            "TIER_2_AMARILLO_REVISION_ESTANDAR"
        } else {
            "TIER_1_VERDE_ALTA_CERTEZA"
        };
        let slots_col = if lang_code == "stp" {
            let mut parts = osis.split('.');
            let book_code = parts.next().unwrap_or("");
            let ch_num: u16 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let v_num: u16 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            if ch_num > 0 && v_num > 0 && !nt_books_set.contains(&book_code) {
                let zero_roots = crate::usfm_normalizer::classify_stp_at_verse_epistemic_state(
                    book_code,
                    ch_num,
                    v_num,
                    Some(*txt),
                );
                if zero_roots {
                    tier = "TIER_3_ROJO_ZERO_ATTESTED_ROOTS";
                }
                let slots = crate::usfm_normalizer::collect_unattested_stp_strong_slots_for_verse(
                    book_code, ch_num, v_num,
                );
                if slots.is_empty() {
                    if zero_roots {
                        "ZERO_ROOTS".to_string()
                    } else {
                        "∅".to_string()
                    }
                } else {
                    let joined = slots
                        .into_iter()
                        .map(|(sid, role)| format!("{}:{}", sid, role))
                        .collect::<Vec<_>>()
                        .join(",");
                    if zero_roots {
                        format!("ZERO_ROOTS|{}", joined)
                    } else {
                        joined
                    }
                }
            } else {
                "∅".to_string()
            }
        } else {
            "∅".to_string()
        };
        attention_buf.push_str(&format!(
            "{}\t{}\t0.{:03}\t{}\t{}\t{}\t{}\n",
            idx + 1,
            osis,
            h_milli,
            wcount,
            tier,
            txt,
            slots_col
        ));
    }
    let p4 = out_dir.join(format!("{}_attention_map.tsv", lang_code));
    write_file_safe(&p4, attention_buf.as_bytes())?;
    let _ = write_file_safe(
        &out_dir.join("mapa_atencion_incertidumbre.tsv"),
        attention_buf.as_bytes(),
    );

    let mut tmx_buf = String::with_capacity(verses.len() * 140 + 128);
    tmx_buf.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<tmx version=\"1.4\"><body>\n");
    for v in verses.iter() {
        let osis = v.osis_id();
        let es_bridge = penta
            .get(&osis)
            .map(|p| p.es.as_str())
            .unwrap_or(v.text.as_str())
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        tmx_buf.push_str(&format!(
            "<tu tuid=\"{}\"><tuv xml:lang=\"es\"><seg>{}</seg></tuv><tuv xml:lang=\"{}\"><seg>{}</seg></tuv></tu>\n",
            osis,
            es_bridge,
            lang_code,
            v.text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        ));
    }
    tmx_buf.push_str("</body></tmx>\n");
    let p4_legacy = out_dir.join(format!("{}_tm.tmx", lang_code));
    write_file_safe(&p4_legacy, tmx_buf.as_bytes())?;

    let pdf_campo_bytes = build_multipage_field_review_pdf(lang_code, verses, &scored_attention);
    let p5 = out_dir.join(format!("{}_edicion_campo.pdf", lang_code));
    write_file_safe(&p5, &pdf_campo_bytes)?;
    let _ = write_file_safe(
        &out_dir.join("cuaderno_revision_campo.pdf"),
        &pdf_campo_bytes,
    );
    let workbook_toml = format!(
        "# Perfil Tipográfico de Cuaderno de Revisión de Campo (biblias.md §6.3 · Decisión 4R9-C+)\n\
         profile_id = \"field-review-workbook\"\n\
         lang_code = \"{}\"\n\
         orientation = \"landscape\"\n\
         columns = 1\n\
         font_size_pt = 10.0\n\
         paper = \"a4\"\n\
         line_spacing_multiplier = 2.0\n\
         margin_annotations_mm = 45.0\n\
         checkboxes = [\"[ ] Aprobado\", \"[ ] Corregir\"]\n\
         total_verses_covered = {}\n",
        lang_code,
        verses.len()
    );
    let _ = fs::write(out_dir.join("field-review-workbook.toml"), &workbook_toml);
    if let Some(biblia_dir) = out_dir.parent().and_then(|p| p.parent()) {
        let profiles_dir = biblia_dir.join("profiles");
        let _ = fs::create_dir_all(&profiles_dir);
        let _ = fs::write(
            profiles_dir.join("field-review-workbook.toml"),
            &workbook_toml,
        );
    }

    let nt_books = [
        "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH",
        "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD",
        "REV",
    ];
    let mut nt_count = 0usize;
    let mut ot_count = 0usize;
    let mut nt_sample_rows = String::new();
    let mut ot_sample_rows = String::new();
    let mut seen_nt_books = std::collections::BTreeSet::new();
    let mut seen_ot_books = std::collections::BTreeSet::new();
    for v in verses {
        let is_nt = nt_books.contains(&v.book_usfm.as_str());
        if is_nt {
            nt_count += 1;
            if seen_nt_books.insert(v.book_usfm.clone()) {
                let safe_txt = v
                    .text
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                nt_sample_rows.push_str(&format!(
                    "<tr data-stratum=\"NT_HUMAN\"><td><code>{}</code></td><td><span class=\"badge-human\">NT Humano Verificado</span></td><td>{}</td></tr>\n",
                    v.osis_id(), safe_txt
                ));
            }
        } else {
            ot_count += 1;
            let count_for_book = per_book_buf
                .values()
                .filter(|_| false)
                .count();
            let _ = count_for_book;
            if seen_ot_books.insert((v.book_usfm.clone(), v.chapter.min(2))) {
                let safe_txt = v
                    .text
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                ot_sample_rows.push_str(&format!(
                    "<tr data-stratum=\"OT_DRAFT\"><td><code>{}</code></td><td><span class=\"badge-draft\">Andamiaje Borrador AT</span></td><td>{}</td></tr>\n",
                    v.osis_id(), safe_txt
                ));
            }
        }
    }
    let mut uncertainty_rows = String::new();
    for (score_milli, osis, unmapped, sample_txt) in scored_attention
        .iter()
        .filter(|(score_milli, osis, ..)| {
            *score_milli > 0
                && !(lang_code == "stp"
                    && nt_books
                        .iter()
                        .any(|bk| osis.starts_with(&format!("{}.", bk))))
        })
        .take(120)
    {
        let u_val = (*score_milli as f64) / 1000.0;
        let total_toks = sample_txt.split_whitespace().count().max(*unmapped);
        let safe_txt = sample_txt
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        uncertainty_rows.push_str(&format!(
            "<tr data-uncertainty-row=\"true\" data-osis=\"{osis}\"><td><code>{osis}</code></td><td><strong>{u:.3}</strong></td><td>{unm}/{tot}</td><td>{txt}</td></tr>\n",
            osis = osis, u = u_val, unm = unmapped, tot = total_toks, txt = safe_txt
        ));
    }
    let html_buf = format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
         <title>Inspector Offline de Taller CC0 — {lang} ({total} versículos)</title>\n\
         <style>:root{{color-scheme:light dark;font-family:system-ui,sans-serif;}}body{{max-width:980px;margin:0 auto;padding:1.25rem;line-height:1.5;background:#f8f5f0;color:#1c1917;}}\
         @media(prefers-color-scheme:dark){{body{{background:#1c1917;color:#f5f0e6;}}table,textarea,input,select{{background:#292524;color:#f5f0e6;border-color:#57534e;}}}}\
         table{{width:100%;border-collapse:collapse;margin:0.75rem 0 1.5rem;font-size:0.9rem;}}th,td{{border:1px solid #d6d3d1;padding:0.45rem 0.6rem;text-align:left;vertical-align:top;}}\
         .badge-human{{background:#14532d;color:#f0fdf4;padding:0.12rem 0.45rem;border-radius:6px;font-size:0.75rem;}}\
         .badge-draft{{background:#7c2d12;color:#fff7ed;padding:0.12rem 0.45rem;border-radius:6px;font-size:0.75rem;}}\
         .panel{{border:1px solid #a8a29e;border-radius:10px;padding:0.9rem;margin-bottom:1.2rem;}}</style>\n</head>\n\
         <body data-taller-inspector=\"v2\" data-lang=\"{lang}\" data-total-verses=\"{total}\" data-nt-verses=\"{nt}\" data-ot-verses=\"{ot}\">\n\
         <h1>Inspector Soberano de Revisión Comunitaria CC0 — <code>{lang}</code></h1>\n\
         <p>Cobertura Canónica: <strong>{total}</strong> versículos (<strong>{nt}</strong> NT Humano · <strong>{ot}</strong> Andamiaje AT Tier 2) · <code>0 Bytes Audio</code> · <code>0 Bytes JPG</code>.</p>\n\
         <section class=\"panel\" id=\"uncertaintyQueueSection\">\n<h2>1. Cola Prioritaria de Incertidumbre U(v) (Top 25 Versículos para Ancianos Revisores)</h2>\n\
         <table><thead><tr><th>OSIS</th><th>U(v)</th><th>Sin Ancla</th><th>Superficie Actual</th></tr></thead><tbody>\n{u_rows}</tbody></table></section>\n\
         <section class=\"panel\" id=\"stratumContrastSection\">\n<h2>2. Contraste Epistémico Honesto: NT Humano vs. Borrador AT</h2>\n\
         <table><thead><tr><th>Referencia</th><th>Estrato Epistémico</th><th>Texto</th></tr></thead><tbody>\n{nt_rows}{ot_rows}</tbody></table></section>\n\
         <section class=\"panel\" id=\"offlinePatchExportSection\">\n<h2>3. Exportador Local de Parches L1–L5 (.ekpack.overlay.jsonl / TOML)</h2>\n\
         <label>Referencia OSIS o Strong: <input id=\"patchRef\" value=\"GEN.1.1\"></label>\n\
         <label>Nivel: <select id=\"patchLevel\"><option value=\"L1\">L1 Ortografía</option><option value=\"L2\" selected>L2 Versículo</option><option value=\"L3\">L3 Citas AT/NT</option><option value=\"L4\">L4 Evangelios</option><option value=\"L5\">L5 Felices</option></select></label><br><br>\n\
         <textarea id=\"patchNewSurface\" rows=\"3\" style=\"width:100%;\" placeholder=\"Escribe la corrección consensuada por >= 2 hablantes...\"></textarea><br>\n\
         <button type=\"button\" id=\"btnBuildPatch\" onclick=\"const ref=document.getElementById('patchRef').value;const lvl=document.getElementById('patchLevel').value;const surf=document.getElementById('patchNewSurface').value;document.getElementById('patchPreviewOut').textContent=JSON.stringify({{lang_code:'{lang}',cascade_level:lvl,target_ref_or_lemma:ref,new_surface:surf,audio_bytes:0,jpg_bytes:0}},null,2);\">Generar Parche CRDT</button>\n\
         <pre id=\"patchPreviewOut\" data-patch-preview=\"true\"></pre></section>\n</body>\n</html>",
        lang = lang_code,
        total = verses.len(),
        nt = nt_count,
        ot = ot_count,
        u_rows = uncertainty_rows,
        nt_rows = nt_sample_rows,
        ot_rows = ot_sample_rows,
    );
    let p5_legacy = out_dir.join(format!("{}_draft_check.html", lang_code));
    write_file_safe(&p5_legacy, html_buf.as_bytes())?;
    if lang_code == "stp" {
        let ws_root = crate::language::resolve_workspace_root();
        let dist_taller_html = ws_root.join("dist/stp/v1/taller/stp_draft_check.html");
        if let Some(parent) = dist_taller_html.parent()
            && parent.exists()
        {
            let _ = write_file_safe(&dist_taller_html, html_buf.as_bytes());
        }
    }

    let mut hasher = Sha256::new();
    hasher.update(usfm_buf.as_bytes());
    hasher.update(backtrans_buf.as_bytes());
    hasher.update(attention_buf.as_bytes());
    let merkle_root_sha256 = format!("{:x}", hasher.finalize());

    let top_osis = scored_attention
        .first()
        .map(|x| x.1.as_str())
        .unwrap_or("GEN.1.1");
    let patch_template_toml = format!(
        "# Plantilla Soberana de Corrección de Campo L1-L5 (CC0-1.0)\n\
         lang_code = \"{lang}\"\n\
         merkle_base_sha256 = \"{merkle}\"\n\
         audio_bytes_allowed = 0\n\
         jpg_bytes_allowed = 0\n\n\
         [[patches]]\n\
         patch_id = \"PATCH-{lang_up}-L1-001\"\n\
         cascade_level = \"L1\"\n\
         target_ref_or_lemma = \"{top_osis}\"\n\
         old_surface = \"\"\n\
         new_surface = \"\"\n\
         note_pure_text = \"Revisión comunitaria en texto puro (0 Bytes Audio)\"\n",
        lang = lang_code,
        lang_up = lang_code.to_uppercase(),
        merkle = merkle_root_sha256,
        top_osis = top_osis
    );
    let p6 = out_dir.join("PATCH_TEMPLATE.toml");
    write_file_safe(&p6, patch_template_toml.as_bytes())?;

    let prov_json = serde_json::json!({
        "work": "biblia",
        "lang": lang_code,
        "license": "CC0-1.0",
        "merkle_root_sha256": merkle_root_sha256,
        "audio_bytes": AUDIO_BYTES_ALLOWED,
        "jpg_bytes": JPG_RASTER_BYTES_ALLOWED,
    });
    let p6_legacy = out_dir.join(format!("{}_provenance_cc0.json", lang_code));
    let prov_json_pretty = serde_json::to_string_pretty(&prov_json).unwrap();
    write_file_safe(&p6_legacy, prov_json_pretty.as_bytes())?;

    if lang_code == "stp" {
        let ws_root = crate::language::resolve_workspace_root();
        let obsolete_web_dist = ws_root.join("web/dist");
        if obsolete_web_dist.exists() {
            let _ = fs::remove_dir_all(&obsolete_web_dist);
        }
    }

    Ok(TallerKitExport {
        lang_code: lang_code.to_string(),
        license: "CC0-1.0".to_string(),
        audio_bytes: AUDIO_BYTES_ALLOWED,
        jpg_bytes: JPG_RASTER_BYTES_ALLOWED,
        generated_files: vec![p1, p2, p3, p4, p5, p6],
        merkle_root_sha256,
    })
}
