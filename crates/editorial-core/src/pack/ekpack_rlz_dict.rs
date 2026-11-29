//! Submodulo extraido por costura limpia d(C)=0 (SLICE-EKO-V2E-02, D8-V2E / 8B+): Codec Zstd-22 Dict y Frame 67 RLZ Intra-Lengua.
use crate::pack::ekpack_header_manifest::{EKPACK_CODEC_FSST_ZSTD, EKPACK_RFC8878_ZSTD_MAGIC};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};

/// Empaqueta un slice en un frame estándar `RFC 8878` Zstandard (`0xFD2FB528`, `Single_Segment=1`, `FCS=4B`, bloques `Raw_Block <= 128 KiB`).
pub fn encode_rfc8878_raw_zstd_frame(raw: &[u8]) -> Vec<u8> {
    const MAX_ZSTD_BLOCK_SIZE: usize = 131_072;
    let num_blocks = if raw.is_empty() {
        1
    } else {
        raw.len().div_ceil(MAX_ZSTD_BLOCK_SIZE)
    };
    let mut out = Vec::with_capacity(9 + num_blocks * 3 + raw.len());
    out.extend_from_slice(&EKPACK_RFC8878_ZSTD_MAGIC.to_le_bytes());
    out.push(0xA0);
    out.extend_from_slice(&(raw.len() as u32).to_le_bytes());

    if raw.is_empty() {
        out.extend_from_slice(&[0x01, 0x00, 0x00]);
        return out;
    }

    let chunks: Vec<&[u8]> = raw.chunks(MAX_ZSTD_BLOCK_SIZE).collect();
    for (idx, chunk) in chunks.iter().enumerate() {
        let last_block = if idx + 1 == chunks.len() { 1u32 } else { 0u32 };
        let block_hdr_24 = last_block | ((chunk.len() as u32) << 3);
        out.push((block_hdr_24 & 0xFF) as u8);
        out.push(((block_hdr_24 >> 8) & 0xFF) as u8);
        out.push(((block_hdr_24 >> 16) & 0xFF) as u8);
        out.extend_from_slice(chunk);
    }
    out
}

pub(super) fn compress_zstd19_frame(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = zstd::stream::Encoder::new(Vec::new(), 22)
        .map_err(|e| format!("Zstd-22 frame encoder init error: {}", e))?;
    // RFC 9659 / HTTP Zstd compliance: mantener Window_Size <= 4 MiB (<= 8 MiB MAX_ZSTD_WINDOW_BYTES).
    let _ = enc.window_log(22);
    enc.set_pledged_src_size(Some(raw.len() as u64))
        .map_err(|e| format!("Zstd-22 pledged size error: {}", e))?;
    enc.write_all(raw)
        .map_err(|e| format!("Zstd-22 frame write error: {}", e))?;
    enc.finish()
        .map_err(|e| format!("Zstd-22 frame finish error: {}", e))
}

pub(super) fn compress_zstd19_frame_with_dict(
    raw: &[u8],
    raw_dict: &[u8],
) -> Result<Vec<u8>, String> {
    if raw_dict.is_empty() {
        return compress_zstd19_frame(raw);
    }
    let mut enc = zstd::stream::Encoder::with_dictionary(Vec::new(), 22, raw_dict)
        .map_err(|e| format!("Zstd-22 dict encoder init error: {}", e))?;
    let _ = enc.window_log(22);
    let _ = enc.long_distance_matching(true);
    enc.include_dictid(false)
        .map_err(|e| format!("Zstd-22 include_dictid error: {}", e))?;
    enc.set_pledged_src_size(Some(raw.len() as u64))
        .map_err(|e| format!("Zstd-22 set_pledged_src_size error: {}", e))?;
    enc.write_all(raw)
        .map_err(|e| format!("Zstd-22 dict write error: {}", e))?;
    enc.finish()
        .map_err(|e| format!("Zstd-22 dict finish error: {}", e))
}

pub(super) fn decompress_zstd_frame(compressed: &[u8], codec_id: u8) -> Result<Vec<u8>, String> {
    if codec_id != EKPACK_CODEC_FSST_ZSTD {
        return Err(format!(
            "Unsupported .ekpack codec_id {} (expected Zstd codec_id=2)",
            codec_id
        ));
    }
    zstd::decode_all(std::io::Cursor::new(compressed))
        .map_err(|e| format!("Zstd frame decode error: {}", e))
}

pub(super) fn decompress_zstd_frame_with_dict(
    compressed: &[u8],
    codec_id: u8,
    raw_dict: &[u8],
) -> Result<Vec<u8>, String> {
    if raw_dict.is_empty() {
        return decompress_zstd_frame(compressed, codec_id);
    }
    if codec_id != EKPACK_CODEC_FSST_ZSTD {
        return Err(format!(
            "Unsupported .ekpack codec_id {} (expected Zstd codec_id=2)",
            codec_id
        ));
    }
    let mut dec =
        zstd::stream::Decoder::with_dictionary(std::io::Cursor::new(compressed), raw_dict)
            .map_err(|e| format!("Zstd dict decoder init error: {}", e))?;
    let mut out = Vec::with_capacity(compressed.len() * 3);
    dec.read_to_end(&mut out)
        .map_err(|e| format!("Zstd dict frame decode error: {}", e))?;
    Ok(out)
}

pub(super) fn sha256_hex_bytes(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    format!("{:x}", h.finalize())
}

pub(super) fn compute_corpus_digest_hex(verses: &[(String, String)]) -> String {
    let mut h = Sha256::new();
    for (osis, txt) in verses {
        h.update(osis.as_bytes());
        h.update(b"\t");
        h.update(txt.as_bytes());
        h.update(b"\n");
    }
    format!("{:x}", h.finalize())
}

/// Codifica `Frame 67`: Delta `RLZ` intra-lengua verso a verso sobre el corpus base en RAM.
/// Autodelimitado por versículo para permitir tanto reconstrucción completa (`31,102` v.) como
/// salto `HTTP 206` de 1 solo libro en `< 0.2 ms` sin descargar los otros 65 libros (`es-Siglo21 | es-1909 <= 195 KB`).
pub(super) fn encode_intralang_rlz_frame67(
    base_verses: &[(String, String)],
    variant_verses: &[(String, String)],
) -> Result<Vec<u8>, String> {
    if base_verses.len() != variant_verses.len() {
        return Err(format!(
            "Intra-language RLZ verse count mismatch: base={} vs variant={}",
            base_verses.len(),
            variant_verses.len()
        ));
    }
    const PAX_RLZ_V2_FLAG: u32 = 0x8000_0000;
    const MIN_RLZ_COPY_LEN: usize = 5;
    let mut ctrl_stream: Vec<u8> = Vec::with_capacity(variant_verses.len() * 3);
    let mut ops_stream: Vec<u8> = Vec::with_capacity(variant_verses.len() * 8);
    let mut lit_stream: Vec<u8> = Vec::with_capacity(variant_verses.len() * 8);

    for (idx, ((_, base_txt), (var_osis, var_txt))) in
        base_verses.iter().zip(variant_verses.iter()).enumerate()
    {
        let osis_b = var_osis.as_bytes();
        let b_bytes = base_txt.as_bytes();
        let v_bytes = var_txt.as_bytes();
        let same_osis = idx > 0 && var_osis == &base_verses[idx].0;

        if b_bytes == v_bytes {
            if same_osis {
                ctrl_stream.push(0x00);
            } else {
                let olen = osis_b.len().min(255);
                ctrl_stream.push(0xFF);
                ctrl_stream.push(olen as u8);
                ctrl_stream.extend_from_slice(&osis_b[..olen]);
                ctrl_stream.extend_from_slice(&0u16.to_le_bytes());
            }
            continue;
        }

        let mut verse_ops: Vec<u8> = Vec::new();
        let mut op_count: u16 = 0;
        let mut b_cursor = 0usize;
        let mut v_pos = 0usize;

        if v_bytes.is_empty() {
            verse_ops.push(0x00);
            op_count = 1;
        }

        while v_pos < v_bytes.len() && op_count < 4096 {
            let mut best_off = 0usize;
            let mut best_len = 0usize;
            let rem = v_bytes.len() - v_pos;
            if rem >= MIN_RLZ_COPY_LEN && b_bytes.len() >= MIN_RLZ_COPY_LEN {
                let needle = &v_bytes[v_pos..v_pos + 4];
                // Probar primero cerca de `b_cursor` para maximizar `skip` pequeño (`0..=63`)
                if b_cursor + 4 <= b_bytes.len() && &b_bytes[b_cursor..b_cursor + 4] == needle {
                    let mut ml = 4usize;
                    let max_ml = rem.min(b_bytes.len() - b_cursor).min(u16::MAX as usize);
                    while ml < max_ml && b_bytes[b_cursor + ml] == v_bytes[v_pos + ml] {
                        ml += 1;
                    }
                    best_len = ml;
                    best_off = b_cursor;
                }
                if best_len < rem.min(u16::MAX as usize) {
                    let near_end = (b_cursor + 64).min(b_bytes.len().saturating_sub(3));
                    for cand in b_cursor..near_end {
                        if &b_bytes[cand..cand + 4] == needle {
                            let mut ml = 4usize;
                            let max_ml = rem.min(b_bytes.len() - cand).min(u16::MAX as usize);
                            while ml < max_ml && b_bytes[cand + ml] == v_bytes[v_pos + ml] {
                                ml += 1;
                            }
                            if ml > best_len {
                                best_len = ml;
                                best_off = cand;
                                if best_len >= max_ml {
                                    break;
                                }
                            }
                        }
                    }
                }
                if best_len < rem.min(u16::MAX as usize) {
                    for cand in 0..=b_bytes.len() - 4 {
                        if cand >= b_cursor && cand < b_cursor + 64 {
                            continue;
                        }
                        if &b_bytes[cand..cand + 4] == needle {
                            let mut ml = 4usize;
                            let max_ml = rem.min(b_bytes.len() - cand).min(u16::MAX as usize);
                            while ml < max_ml && b_bytes[cand + ml] == v_bytes[v_pos + ml] {
                                ml += 1;
                            }
                            if ml > best_len + 3 {
                                best_len = ml;
                                best_off = cand;
                                if best_len >= max_ml {
                                    break;
                                }
                            }
                        }
                    }
                }
            }

            if best_len >= MIN_RLZ_COPY_LEN && best_off <= u16::MAX as usize {
                if best_off >= b_cursor
                    && (best_off - b_cursor) <= 63
                    && best_off + best_len == b_bytes.len()
                {
                    verse_ops.push(0x80 | ((best_off - b_cursor) as u8));
                } else if best_off == b_cursor && (5..=67).contains(&best_len) {
                    verse_ops.push(0x41 + ((best_len - 5) as u8));
                } else if best_off >= b_cursor
                    && (best_off - b_cursor) <= 62
                    && (5..=260).contains(&best_len)
                {
                    verse_ops.push(0xC0 + ((best_off - b_cursor) as u8));
                    verse_ops.push((best_len - 5) as u8);
                } else {
                    verse_ops.push(0xFF);
                    verse_ops.extend_from_slice(&(best_off as u16).to_le_bytes());
                    verse_ops.extend_from_slice(&(best_len as u16).to_le_bytes());
                }
                b_cursor = best_off + best_len;
                v_pos += best_len;
                op_count += 1;
            } else {
                let lit_start = v_pos;
                v_pos += 1;
                while v_pos < v_bytes.len() && (v_pos - lit_start) < (u16::MAX as usize) {
                    if v_bytes.len() - v_pos >= MIN_RLZ_COPY_LEN
                        && b_bytes.len() >= MIN_RLZ_COPY_LEN
                    {
                        let probe = &v_bytes[v_pos..v_pos + MIN_RLZ_COPY_LEN];
                        if b_bytes.windows(MIN_RLZ_COPY_LEN).any(|w| w == probe) {
                            break;
                        }
                    }
                    v_pos += 1;
                }
                let lit_slice = &v_bytes[lit_start..v_pos];
                if lit_slice.len() <= 63 {
                    verse_ops.push(lit_slice.len() as u8);
                } else {
                    verse_ops.push(0x40);
                    verse_ops.extend_from_slice(&(lit_slice.len() as u16).to_le_bytes());
                }
                lit_stream.extend_from_slice(lit_slice);
                op_count += 1;
            }
        }
        if v_pos < v_bytes.len() {
            let tail = &v_bytes[v_pos..];
            if tail.len() <= 63 {
                verse_ops.push(tail.len() as u8);
            } else {
                verse_ops.push(0x40);
                verse_ops.extend_from_slice(&(tail.len() as u16).to_le_bytes());
            }
            lit_stream.extend_from_slice(tail);
            op_count += 1;
        }
        if same_osis {
            if (1..=253).contains(&op_count) {
                ctrl_stream.push(op_count as u8);
            } else {
                ctrl_stream.push(0xFE);
                ctrl_stream.extend_from_slice(&op_count.to_le_bytes());
            }
        } else {
            let olen = osis_b.len().min(255);
            ctrl_stream.push(0xFF);
            ctrl_stream.push(olen as u8);
            ctrl_stream.extend_from_slice(&osis_b[..olen]);
            ctrl_stream.extend_from_slice(&op_count.to_le_bytes());
        }
        ops_stream.extend_from_slice(&verse_ops);
    }

    let mut delta_stream: Vec<u8> =
        Vec::with_capacity(12 + ctrl_stream.len() + ops_stream.len() + lit_stream.len());
    let hdr_u32 = (variant_verses.len() as u32) | PAX_RLZ_V2_FLAG;
    delta_stream.extend_from_slice(&hdr_u32.to_le_bytes());
    delta_stream.extend_from_slice(&(ctrl_stream.len() as u32).to_le_bytes());
    delta_stream.extend_from_slice(&(ops_stream.len() as u32).to_le_bytes());
    delta_stream.extend_from_slice(&ctrl_stream);
    delta_stream.extend_from_slice(&ops_stream);
    delta_stream.extend_from_slice(&lit_stream);

    compress_zstd19_frame(&delta_stream)
}

pub(super) fn decode_intralang_rlz_slice_range(
    base_slice_verses: &[(String, String)],
    first_verse_ord: usize,
    compressed_frame67: &[u8],
    codec_id: u8,
) -> Result<Vec<(String, String)>, String> {
    let raw = decompress_zstd_frame(compressed_frame67, codec_id)?;
    if raw.len() < 4 {
        return Err("Truncated Frame 67 RLZ stream".to_string());
    }
    let raw_hdr = u32::from_le_bytes(raw[0..4].try_into().unwrap());
    let is_pax_v2 = (raw_hdr & 0x8000_0000) != 0;
    let total_count = (raw_hdr & 0x7FFF_FFFF) as usize;
    let end_ord = first_verse_ord + base_slice_verses.len();
    if end_ord > total_count {
        return Err(format!(
            "Frame 67 slice range {}..{} exceeds total_count {}",
            first_verse_ord, end_ord, total_count
        ));
    }

    if is_pax_v2 {
        if raw.len() < 12 {
            return Err("Truncated PAX-RLZ v2 header".to_string());
        }
        let ctrl_len = u32::from_le_bytes(raw[4..8].try_into().unwrap()) as usize;
        let ops_len = u32::from_le_bytes(raw[8..12].try_into().unwrap()) as usize;
        if 12 + ctrl_len + ops_len > raw.len() {
            return Err("PAX-RLZ v2 stream bounds exceeded".to_string());
        }
        let ctrl_s = &raw[12..12 + ctrl_len];
        let ops_s = &raw[12 + ctrl_len..12 + ctrl_len + ops_len];
        let lit_s = &raw[12 + ctrl_len + ops_len..];
        let mut c_pos = 0usize;
        let mut o_pos = 0usize;
        let mut l_pos = 0usize;

        for _ in 0..first_verse_ord {
            let ctag = *ctrl_s.get(c_pos).ok_or("EOF skipping PAX-RLZ ctag")?;
            c_pos += 1;
            let op_count = match ctag {
                0x00 => 0usize,
                0x01..=0xFD => ctag as usize,
                0xFE => {
                    let oc2 = ctrl_s
                        .get(c_pos..c_pos + 2)
                        .ok_or("EOF skipping PAX-RLZ op_count")?;
                    c_pos += 2;
                    u16::from_le_bytes([oc2[0], oc2[1]]) as usize
                }
                0xFF => {
                    let olen = *ctrl_s.get(c_pos).ok_or("EOF skipping PAX-RLZ OSIS")? as usize;
                    c_pos += 1 + olen;
                    let oc2 = ctrl_s
                        .get(c_pos..c_pos + 2)
                        .ok_or("EOF skipping PAX-RLZ op_count")?;
                    c_pos += 2;
                    u16::from_le_bytes([oc2[0], oc2[1]]) as usize
                }
            };
            for _ in 0..op_count {
                let tag = *ops_s.get(o_pos).ok_or("EOF skipping PAX-RLZ tag")?;
                o_pos += 1;
                match tag {
                    0x00..=0x3F => l_pos += tag as usize,
                    0x40 => {
                        let ll2 = ops_s
                            .get(o_pos..o_pos + 2)
                            .ok_or("EOF skipping PAX-RLZ lit_len")?;
                        let len = u16::from_le_bytes([ll2[0], ll2[1]]) as usize;
                        o_pos += 2;
                        l_pos += len;
                    }
                    0x41..=0xBF => {}
                    0xC0..=0xFE => o_pos += 1,
                    0xFF => o_pos += 4,
                }
            }
        }

        let mut out = Vec::with_capacity(base_slice_verses.len());
        for (base_osis, base_txt) in base_slice_verses {
            let ctag = *ctrl_s.get(c_pos).ok_or("EOF reading PAX-RLZ ctag")?;
            c_pos += 1;
            let (osis, op_count) = match ctag {
                0x00 => (base_osis.clone(), 0usize),
                0x01..=0xFD => (base_osis.clone(), ctag as usize),
                0xFE => {
                    let oc2 = ctrl_s
                        .get(c_pos..c_pos + 2)
                        .ok_or("EOF reading PAX-RLZ op_count")?;
                    c_pos += 2;
                    (
                        base_osis.clone(),
                        u16::from_le_bytes([oc2[0], oc2[1]]) as usize,
                    )
                }
                0xFF => {
                    let olen = *ctrl_s.get(c_pos).ok_or("EOF reading PAX-RLZ OSIS len")? as usize;
                    c_pos += 1;
                    let osis_str = if olen == 0 {
                        base_osis.clone()
                    } else {
                        let ob = ctrl_s
                            .get(c_pos..c_pos + olen)
                            .ok_or("EOF reading PAX-RLZ OSIS")?;
                        c_pos += olen;
                        std::str::from_utf8(ob)
                            .map_err(|e| e.to_string())?
                            .to_string()
                    };
                    let oc2 = ctrl_s
                        .get(c_pos..c_pos + 2)
                        .ok_or("EOF reading PAX-RLZ op_count")?;
                    c_pos += 2;
                    (osis_str, u16::from_le_bytes([oc2[0], oc2[1]]) as usize)
                }
            };
            if op_count == 0 {
                out.push((osis, base_txt.clone()));
                continue;
            }
            let b_bytes = base_txt.as_bytes();
            let mut b_cursor = 0usize;
            let mut v_buf: Vec<u8> = Vec::with_capacity(b_bytes.len() + 16);
            for _ in 0..op_count {
                let tag = *ops_s.get(o_pos).ok_or("EOF in PAX-RLZ tag")?;
                o_pos += 1;
                match tag {
                    0x00..=0x3F => {
                        let len = tag as usize;
                        let lit = lit_s
                            .get(l_pos..l_pos + len)
                            .ok_or("EOF in PAX-RLZ lit bytes")?;
                        l_pos += len;
                        v_buf.extend_from_slice(lit);
                    }
                    0x40 => {
                        let ll2 = ops_s
                            .get(o_pos..o_pos + 2)
                            .ok_or("EOF in PAX-RLZ lit_len")?;
                        let len = u16::from_le_bytes([ll2[0], ll2[1]]) as usize;
                        o_pos += 2;
                        let lit = lit_s
                            .get(l_pos..l_pos + len)
                            .ok_or("EOF in PAX-RLZ lit bytes")?;
                        l_pos += len;
                        v_buf.extend_from_slice(lit);
                    }
                    0x41..=0x7F => {
                        let off = b_cursor;
                        let len = ((tag - 0x41) as usize) + 5;
                        let sub = b_bytes.get(off..off + len).ok_or("PAX-RLZ copy0 OOB")?;
                        b_cursor = off + len;
                        v_buf.extend_from_slice(sub);
                    }
                    0x80..=0xBF => {
                        let skip = (tag & 0x3F) as usize;
                        let off = b_cursor + skip;
                        let sub = b_bytes.get(off..).ok_or("PAX-RLZ copy-end OOB")?;
                        b_cursor = b_bytes.len();
                        v_buf.extend_from_slice(sub);
                    }
                    0xC0..=0xFE => {
                        let skip = (tag - 0xC0) as usize;
                        let lb = *ops_s.get(o_pos).ok_or("EOF in PAX-RLZ mid copy")? as usize;
                        o_pos += 1;
                        let off = b_cursor + skip;
                        let len = lb + 5;
                        let sub = b_bytes.get(off..off + len).ok_or("PAX-RLZ mid copy OOB")?;
                        b_cursor = off + len;
                        v_buf.extend_from_slice(sub);
                    }
                    0xFF => {
                        let cf4 = ops_s.get(o_pos..o_pos + 4).ok_or("EOF in PAX-RLZ copy")?;
                        let off = u16::from_le_bytes([cf4[0], cf4[1]]) as usize;
                        let len = u16::from_le_bytes([cf4[2], cf4[3]]) as usize;
                        o_pos += 4;
                        let sub = b_bytes.get(off..off + len).ok_or("PAX-RLZ copy OOB")?;
                        b_cursor = off + len;
                        v_buf.extend_from_slice(sub);
                    }
                }
            }
            let txt = String::from_utf8(v_buf)
                .map_err(|e| format!("Invalid UTF-8 in Frame 67: {}", e))?;
            out.push((osis, txt));
        }
        return Ok(out);
    }

    let mut pos = 4usize;

    // Salto autodelimitado de los versos previos (`0..first_verse_ord`) sin necesitar sus textos base
    for _ in 0..first_verse_ord {
        if pos >= raw.len() {
            return Err("EOF skipping Frame 67 OSIS len".to_string());
        }
        let osis_len = raw[pos] as usize;
        pos += 1 + osis_len;
        if pos >= raw.len() {
            return Err("EOF skipping Frame 67 mode".to_string());
        }
        let mode = raw[pos];
        pos += 1;
        if mode == 0x00 {
            continue;
        }
        if pos + 2 > raw.len() {
            return Err("EOF skipping Frame 67 op_count".to_string());
        }
        let op_count = u16::from_le_bytes([raw[pos], raw[pos + 1]]) as usize;
        pos += 2;
        for _ in 0..op_count {
            if pos >= raw.len() {
                return Err("EOF skipping Frame 67 op tag".to_string());
            }
            let tag = raw[pos];
            pos += 1;
            if tag == 1 {
                pos += 4;
            } else {
                if pos + 2 > raw.len() {
                    return Err("EOF skipping Frame 67 literal len".to_string());
                }
                let len = u16::from_le_bytes([raw[pos], raw[pos + 1]]) as usize;
                pos += 2 + len;
            }
        }
    }

    let mut out = Vec::with_capacity(base_slice_verses.len());
    for (base_osis, base_txt) in base_slice_verses {
        if pos >= raw.len() {
            return Err("EOF reading Frame 67 OSIS len".to_string());
        }
        let osis_len = raw[pos] as usize;
        pos += 1;
        let osis = if osis_len == 0 {
            base_osis.clone()
        } else {
            if pos + osis_len > raw.len() {
                return Err("EOF reading Frame 67 OSIS".to_string());
            }
            let s = std::str::from_utf8(&raw[pos..pos + osis_len])
                .map_err(|e| e.to_string())?
                .to_string();
            pos += osis_len;
            s
        };

        if pos >= raw.len() {
            return Err("EOF reading Frame 67 mode".to_string());
        }
        let mode = raw[pos];
        pos += 1;
        if mode == 0x00 {
            out.push((osis, base_txt.clone()));
            continue;
        }
        if pos + 2 > raw.len() {
            return Err("EOF reading Frame 67 op_count".to_string());
        }
        let op_count = u16::from_le_bytes([raw[pos], raw[pos + 1]]) as usize;
        pos += 2;
        let b_bytes = base_txt.as_bytes();
        let mut v_buf: Vec<u8> = Vec::with_capacity(b_bytes.len() + 16);

        for _ in 0..op_count {
            if pos >= raw.len() {
                return Err("EOF in Frame 67 op tag".to_string());
            }
            let tag = raw[pos];
            pos += 1;
            if tag == 1 {
                if pos + 4 > raw.len() {
                    return Err("EOF in Frame 67 copy factor".to_string());
                }
                let off = u16::from_le_bytes([raw[pos], raw[pos + 1]]) as usize;
                let len = u16::from_le_bytes([raw[pos + 2], raw[pos + 3]]) as usize;
                pos += 4;
                if off + len > b_bytes.len() {
                    return Err("Frame 67 RLZ copy out of bounds".to_string());
                }
                v_buf.extend_from_slice(&b_bytes[off..off + len]);
            } else {
                if pos + 2 > raw.len() {
                    return Err("EOF in Frame 67 literal len".to_string());
                }
                let len = u16::from_le_bytes([raw[pos], raw[pos + 1]]) as usize;
                pos += 2;
                if pos + len > raw.len() {
                    return Err("EOF in Frame 67 literal bytes".to_string());
                }
                v_buf.extend_from_slice(&raw[pos..pos + len]);
                pos += len;
            }
        }
        let txt =
            String::from_utf8(v_buf).map_err(|e| format!("Invalid UTF-8 in Frame 67: {}", e))?;
        out.push((osis, txt));
    }

    Ok(out)
}
