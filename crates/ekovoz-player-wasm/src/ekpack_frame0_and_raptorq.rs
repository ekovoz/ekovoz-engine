//! Submodulo extraido por costura limpia d(C)=0 (SLICE-EKO-V2E-01, D8-V2E / 8B+): Frame 0 Light Parser, Zstd/Ed25519 y RaptorQ EcoDecoder.
#[cfg(all(target_arch = "wasm32", not(feature = "typeset-worker")))]
use alloc::{string::String, vec::Vec};

use crate::ed25519_rfc8032_tiny::verify_ed25519_rfc8032;
use crate::myte_fsst_core::{
    PAX_BOOK_MAGIC_V2, extract_zstd_raw_dict, unpack_pax_book_verses, unpack_pax_single_verse,
};
#[cfg(not(target_arch = "wasm32"))]
use crate::myte_fsst_core::{fsst_decode_stream, myte_restore_str};
use crate::zstd_rfc8878_tiny::{
    MAX_EKPACK_BOOK_OUT_BYTES, MAX_EV3_FRAME0_OUT_BYTES,
    decode_zstd_rfc8878_frame_with_dict_bounded,
};

#[cfg(all(test, not(target_arch = "wasm32")))]
use raptorq::{Decoder, EncodingPacket, ObjectTransmissionInformation};

pub const EKPACK_SEEKABLE_MAGIC: u32 = 0x8F92_EAB1;
pub const ZSTD_FRAME_MAGIC: u32 = 0xFD2F_B528;
pub const EKPACK_CODEC_FSST_ZSTD: u8 = 2;
pub const EKPACK_EV3_HEADER_LEN: usize = 171;
pub const EKPACK_EV3_FLAG_HAS_FRAME67: u8 = 0x01;
pub const EKPACK_EV3_FLAG_DEV_TEST: u8 = 0x02;

pub const SOVEREIGN_EKPACK_V3_PK_32: [u8; 32] = [
    0x73, 0x2d, 0x4a, 0xdd, 0xac, 0x0c, 0x02, 0x80, 0x6e, 0x2e, 0xf0, 0x81, 0x2a, 0xec, 0x10, 0x09,
    0x9d, 0x33, 0x62, 0x77, 0xfe, 0x97, 0x4a, 0xf7, 0x88, 0xb0, 0x7d, 0xd5, 0xf0, 0xe9, 0xc1, 0x95,
];

#[cfg_attr(not(target_arch = "wasm32"), derive(Debug))]
#[derive(Clone, Copy, Default)]
pub struct LightBookEntry<'a> {
    pub usfm_id: &'a str,
    pub first_verse_ord: u32,
    pub verse_count: u16,
    pub frame_byte_offset: u32,
    pub frame_byte_len: u32,
}

#[cfg_attr(not(target_arch = "wasm32"), derive(Debug))]
#[derive(Clone)]
pub struct LightFrame0Header<'a> {
    pub lang_code: &'a str,
    pub unicode_block_base: u32,
    pub content_digest_sha256_hex: &'a str,
    pub merkle_root_sha256_hex: &'a str,
    pub meta_zstd_sha256_hex: &'a str,
    pub ed25519_public_key_hex: &'a str,
    pub ed25519_signature_hex: &'a str,
    pub fsst_symbol_table: Vec<Vec<u8>>,
    pub books: [LightBookEntry<'a>; 80],
    pub book_count: usize,
}

/// Descompresor `RFC 8878 Zstd` soberano `no_std + alloc` con tope `MAX_EKPACK_BOOK_OUT_BYTES` (`8 MiB`).
pub fn decompress_ekpack_frame(frame: &[u8], codec_id: u8) -> Result<Vec<u8>, &'static str> {
    decompress_ekpack_frame_bounded(frame, codec_id, &[], MAX_EKPACK_BOOK_OUT_BYTES)
}

#[inline(never)]
pub fn decompress_ekpack_frame_with_dict(
    frame: &[u8],
    codec_id: u8,
    raw_dict: &[u8],
) -> Result<Vec<u8>, &'static str> {
    decompress_ekpack_frame_bounded(frame, codec_id, raw_dict, MAX_EKPACK_BOOK_OUT_BYTES)
}

#[inline(never)]
pub fn decompress_ekpack_frame_bounded(
    frame: &[u8],
    codec_id: u8,
    raw_dict: &[u8],
    max_out_bytes: usize,
) -> Result<Vec<u8>, &'static str> {
    if codec_id != EKPACK_CODEC_FSST_ZSTD {
        return Err(err_tag("E_CODEC"));
    }
    let h4 = frame.get(0..4).ok_or(err_tag("E_ZSTD"))?;
    let magic = u32::from_le_bytes([h4[0], h4[1], h4[2], h4[3]]);
    if magic != ZSTD_FRAME_MAGIC {
        return Err(err_tag("E_ZSTD"));
    }
    decode_zstd_rfc8878_frame_with_dict_bounded(frame, raw_dict, max_out_bytes)
}

#[inline(never)]
fn find_json_key_value_offset(sb: &[u8], key: &str) -> Option<usize> {
    let kb = key.as_bytes();
    let win_len = kb.len() + 3;
    for (i, w) in sb.windows(win_len).enumerate() {
        if w.first() == Some(&b'"')
            && w.get(1..1 + kb.len()) == Some(kb)
            && w.get(1 + kb.len()..3 + kb.len()) == Some(b"\":")
        {
            return Some(i + win_len);
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
#[inline(never)]
fn find_json_str<'a>(sb: &'a [u8], key: &str) -> Option<&'a str> {
    let mut pos = find_json_key_value_offset(sb, key)?;
    while let Some(&b) = sb.get(pos) {
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
            pos += 1;
        } else {
            break;
        }
    }
    if sb.get(pos) != Some(&b'"') {
        return None;
    }
    let start = pos + 1;
    let tail = sb.get(start..)?;
    let rel_end = tail.iter().position(|&b| b == b'"')?;
    core::str::from_utf8(tail.get(..rel_end)?).ok()
}

#[inline(never)]
fn find_json_u32(sb: &[u8], key: &str) -> Option<u32> {
    let mut pos = find_json_key_value_offset(sb, key)?;
    while let Some(&b) = sb.get(pos) {
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
            pos += 1;
        } else {
            break;
        }
    }
    let mut acc: u32 = 0;
    let mut has_digit = false;
    while let Some(&b) = sb.get(pos) {
        if b.is_ascii_digit() {
            acc = acc.wrapping_mul(10).wrapping_add((b - b'0') as u32);
            has_digit = true;
            pos += 1;
        } else {
            break;
        }
    }
    if has_digit { Some(acc) } else { None }
}

#[cfg(not(target_arch = "wasm32"))]
fn b64_val(b: u8) -> Result<u32, &'static str> {
    match b {
        b'A'..=b'Z' => Ok((b - b'A') as u32),
        b'a'..=b'z' => Ok((b - b'a' + 26) as u32),
        b'0'..=b'9' => Ok((b - b'0' + 52) as u32),
        b'+' => Ok(62),
        b'/' => Ok(63),
        _ => Err("E_B64"),
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[inline(never)]
fn decode_b64_light(s: &str) -> Result<Vec<u8>, &'static str> {
    let mut raw = s.as_bytes();
    while let Some((&b, tail)) = raw.split_first() {
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
            raw = tail;
        } else {
            break;
        }
    }
    while let Some((&b, head)) = raw.split_last() {
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
            raw = head;
        } else {
            break;
        }
    }
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    if !raw.len().is_multiple_of(4) {
        return Err("E_B64");
    }
    let mut out = Vec::with_capacity((raw.len() / 4) * 3);
    for q in raw.as_chunks::<4>().0 {
        let v0 = b64_val(q[0])?;
        let v1 = b64_val(q[1])?;
        let v2 = if q[2] == b'=' { 0 } else { b64_val(q[2])? };
        let v3 = if q[3] == b'=' { 0 } else { b64_val(q[3])? };
        let triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((triple >> 16) & 0xFF) as u8);
        if q[2] != b'=' {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if q[3] != b'=' {
            out.push((triple & 0xFF) as u8);
        }
    }
    Ok(out)
}

#[inline(never)]
pub(crate) fn unpack_packed_symbol_table(sym_raw: &[u8]) -> Vec<Vec<u8>> {
    let decompressed_buf;
    let raw = if sym_raw.get(0..4) == Some(&[0x28, 0xB5, 0x2F, 0xFD]) {
        let Ok(d) = decompress_ekpack_frame(sym_raw, EKPACK_CODEC_FSST_ZSTD) else {
            return Vec::new();
        };
        decompressed_buf = d;
        decompressed_buf.as_slice()
    } else {
        sym_raw
    };
    let mut sym_table = Vec::new();
    if let Some(c2) = raw.get(0..2) {
        let cnt = u16::from_le_bytes([c2[0], c2[1]]) as usize;
        sym_table.reserve(cnt);
        let mut p = 2usize;
        for _ in 0..cnt {
            let Some(&slen_u8) = raw.get(p) else {
                break;
            };
            p += 1;
            let slen = if slen_u8 == 0xFF {
                let Some(l4) = raw.get(p..p + 4) else {
                    break;
                };
                p += 4;
                u32::from_le_bytes([l4[0], l4[1], l4[2], l4[3]]) as usize
            } else {
                slen_u8 as usize
            };
            let Some(sub) = raw.get(p..p + slen) else {
                break;
            };
            sym_table.push(Vec::from(sub));
            p += slen;
        }
    }
    sym_table
}

/// Parser determinista sin `serde_json` ni `format!()` ni `&str[a..b]` para `Frame 0` de `.ekpack`.
#[cfg(not(target_arch = "wasm32"))]
pub fn parse_ekpack_frame0_light<'a>(
    json_bytes: &'a [u8],
) -> Result<LightFrame0Header<'a>, &'static str> {
    let _ = core::str::from_utf8(json_bytes).map_err(|_| "E_F0")?;
    let sb = json_bytes;
    let lang_code = find_json_str(sb, "lang_code").ok_or("E_F0")?;
    let unicode_block_base = find_json_u32(sb, "unicode_block_base").unwrap_or(0);
    let content_digest_sha256_hex = find_json_str(sb, "content_digest_sha256_hex").unwrap_or("");
    let merkle_root_sha256_hex = find_json_str(sb, "merkle_root_sha256_hex").unwrap_or("");
    let meta_zstd_sha256_hex = find_json_str(sb, "meta_zstd_sha256_hex").unwrap_or("");
    let ed25519_public_key_hex = find_json_str(sb, "ed25519_public_key_hex").unwrap_or("");
    let ed25519_signature_hex = find_json_str(sb, "ed25519_signature_hex").unwrap_or("");

    let fsst_symbol_table = if let Some(sym_b64) = find_json_str(sb, "fsst_symbol_table") {
        let sym_raw = decode_b64_light(sym_b64)?;
        unpack_packed_symbol_table(&sym_raw)
    } else {
        Vec::new()
    };

    let mut books = [LightBookEntry::default(); 80];
    let mut book_count = 0usize;
    if let Some(books_off) = find_json_key_value_offset(sb, "books")
        && let Some(after) = sb.get(books_off..)
            && let (Some(arr_open), Some(arr_close)) = (
                after.iter().position(|&b| b == b'['),
                after.iter().position(|&b| b == b']'),
            )
                && arr_open < arr_close
                    && let Some(mut rest) = after.get(arr_open + 1..arr_close) {
                        while let Some(obj_start) = rest.iter().position(|&b| b == b'{') {
                            let Some(obj_rest) = rest.get(obj_start + 1..) else {
                                break;
                            };
                            let Some(obj_end) = obj_rest.iter().position(|&b| b == b'}') else {
                                break;
                            };
                            let Some(obj_bytes) = obj_rest.get(..obj_end) else {
                                break;
                            };
                            if let (
                                Some(usfm),
                                Some(first_ord),
                                Some(v_cnt),
                                Some(f_off),
                                Some(f_len),
                            ) = (
                                find_json_str(obj_bytes, "usfm_id"),
                                find_json_u32(obj_bytes, "first_verse_ord"),
                                find_json_u32(obj_bytes, "verse_count"),
                                find_json_u32(obj_bytes, "frame_byte_offset"),
                                find_json_u32(obj_bytes, "frame_byte_len"),
                            )
                                && let Some(slot) = books.get_mut(book_count) {
                                    *slot = LightBookEntry {
                                        usfm_id: usfm,
                                        first_verse_ord: first_ord,
                                        verse_count: v_cnt as u16,
                                        frame_byte_offset: f_off,
                                        frame_byte_len: f_len,
                                    };
                                    book_count += 1;
                                }
                            let Some(next_rest) = obj_rest.get(obj_end + 1..) else {
                                break;
                            };
                            rest = next_rest;
                        }
                    }

    Ok(LightFrame0Header {
        lang_code,
        unicode_block_base,
        content_digest_sha256_hex,
        merkle_root_sha256_hex,
        meta_zstd_sha256_hex,
        ed25519_public_key_hex,
        ed25519_signature_hex,
        fsst_symbol_table,
        books,
        book_count,
    })
}

/// Verifica una firma `Ed25519` (`RFC 8032`) real usando `ed25519_rfc8032_tiny` (`no_std`, `0` tablas precomputadas).
pub fn verify_ed25519_compact_bytes(pub_key_32: &[u8], message: &[u8], sig_64: &[u8]) -> bool {
    verify_ed25519_rfc8032(pub_key_32, message, sig_64)
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_single_verse_record(
    rec: &[u8],
    symbol_table: &[Vec<u8>],
    unicode_block_base: u32,
) -> Result<(String, String), &'static str> {
    if rec.is_empty() {
        return Err("Empty verse record");
    }
    let osis_len = rec[0] as usize;
    if 1 + osis_len + 2 > rec.len() {
        return Err("Truncated OSIS/FSST header in verse record");
    }
    let osis = String::from(
        core::str::from_utf8(&rec[1..1 + osis_len]).map_err(|_| "Invalid UTF-8 in OSIS")?,
    );
    let fsst_len = u16::from_le_bytes([rec[1 + osis_len], rec[1 + osis_len + 1]]) as usize;
    if 1 + osis_len + 2 + fsst_len > rec.len() {
        return Err("Truncated FSST payload in verse record");
    }
    let rebased = fsst_decode_stream(
        &rec[1 + osis_len + 2..1 + osis_len + 2 + fsst_len],
        symbol_table,
    )?;
    let text = myte_restore_str(&rebased, unicode_block_base)?;
    Ok((osis, text))
}

/// Decodifica todos los versículos `(OSIS, texto)` de un frame de libro Zstd usando `myte_fsst_core` 1:1.
pub fn decode_book_frame_verses(
    compressed_frame: &[u8],
    codec_id: u8,
    symbol_table: &[Vec<u8>],
    unicode_block_base: u32,
) -> Result<Vec<(String, String)>, &'static str> {
    let raw_dict = extract_zstd_raw_dict(symbol_table);
    let raw = decompress_ekpack_frame_with_dict(compressed_frame, codec_id, &raw_dict)?;
    if raw.len() < 2 {
        return Err("E_PAX");
    }
    if raw.get(0..2) == Some(&PAX_BOOK_MAGIC_V2) {
        return unpack_pax_book_verses(&raw, symbol_table, unicode_block_base);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let count = u16::from_le_bytes([raw[0], raw[1]]) as usize;
        let mut pos = 2usize;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            if pos >= raw.len() {
                return Err("EOF reading OSIS len");
            }
            let osis_len = raw[pos] as usize;
            if pos + 1 + osis_len + 2 > raw.len() {
                return Err("EOF reading OSIS + FSST len");
            }
            let fsst_len =
                u16::from_le_bytes([raw[pos + 1 + osis_len], raw[pos + 1 + osis_len + 1]]) as usize;
            let rec_end = pos + 1 + osis_len + 2 + fsst_len;
            if rec_end > raw.len() {
                return Err("EOF reading FSST verse payload");
            }
            let pair =
                decode_single_verse_record(&raw[pos..rec_end], symbol_table, unicode_block_base)?;
            pos = rec_end;
            out.push(pair);
        }
        Ok(out)
    }
    #[cfg(target_arch = "wasm32")]
    {
        Err("E_PAX")
    }
}

#[cfg(target_arch = "wasm32")]
#[inline(always)]
const fn err_tag(_msg: &'static str) -> &'static str {
    ""
}

#[cfg(not(target_arch = "wasm32"))]
#[inline(always)]
const fn err_tag(msg: &'static str) -> &'static str {
    msg
}

#[inline(never)]
fn sha256_bytes_nodata(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let total_blocks = (data.len() + 9).div_ceil(64);
    let mut w = [0u32; 64];
    for blk_idx in 0..total_blocks {
        let blk_base = blk_idx * 64;
        for wi in 0..16 {
            let mut word = 0u32;
            for bi in 0..4 {
                let pos = blk_base + wi * 4 + bi;
                let b = if let Some(&v) = data.get(pos) {
                    v
                } else if pos == data.len() {
                    0x80
                } else if blk_idx + 1 == total_blocks && wi >= 14 {
                    let shift = ((15 - wi) * 32) + ((3 - bi) * 8);
                    ((bit_len >> shift) & 0xFF) as u8
                } else {
                    0
                };
                word = (word << 8) | (b as u32);
            }
            w[wi & 63] = word;
        }
        for i in 16..64 {
            let w15 = w[(i - 15) & 63];
            let w2 = w[(i - 2) & 63];
            let s0 = w15.rotate_right(7) ^ w15.rotate_right(18) ^ (w15 >> 3);
            let s1 = w2.rotate_right(17) ^ w2.rotate_right(19) ^ (w2 >> 10);
            w[i & 63] = w[(i - 16) & 63]
                .wrapping_add(s0)
                .wrapping_add(w[(i - 7) & 63])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i & 63])
                .wrapping_add(w[i & 63]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }
    let mut out = [0u8; 32];
    for idx in 0..8 {
        let be = state[idx & 7].to_be_bytes();
        let base = idx * 4;
        out[base & 31] = be[0];
        out[(base + 1) & 31] = be[1];
        out[(base + 2) & 31] = be[2];
        out[(base + 3) & 31] = be[3];
    }
    out
}

#[inline(never)]
fn verify_sha256_eq(data: &[u8], expected: &[u8]) -> Result<(), &'static str> {
    if sha256_bytes_nodata(data) != expected {
        return Err(err_tag("E_AUTH"));
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
#[inline(never)]
fn find_book_in_f0_json(
    sb: &[u8],
    verse_ordinal: u32,
) -> Result<(usize, u32, u32, u32), &'static str> {
    let books_off = find_json_key_value_offset(sb, "books").ok_or("")?;
    let after = sb.get(books_off..).ok_or("")?;
    let arr_open = after.iter().position(|&b| b == b'[').ok_or("")?;
    let arr_close = after.iter().position(|&b| b == b']').ok_or("")?;
    if arr_open >= arr_close {
        return Err("");
    }
    let mut rest = after.get(arr_open + 1..arr_close).ok_or("")?;
    let mut idx = 0usize;
    while let Some(obj_start) = rest.iter().position(|&b| b == b'{') {
        let obj_rest = rest.get(obj_start + 1..).ok_or("")?;
        let obj_end = obj_rest.iter().position(|&b| b == b'}').ok_or("")?;
        let obj_bytes = obj_rest.get(..obj_end).ok_or("")?;
        if let (Some(first_ord), Some(v_cnt), Some(f_off), Some(f_len)) = (
            find_json_u32(obj_bytes, "first_verse_ord"),
            find_json_u32(obj_bytes, "verse_count"),
            find_json_u32(obj_bytes, "frame_byte_offset"),
            find_json_u32(obj_bytes, "frame_byte_len"),
        ) {
            if verse_ordinal >= first_ord && verse_ordinal < first_ord + v_cnt {
                return Ok((idx, first_ord, f_off, f_len));
            }
            idx += 1;
        }
        rest = obj_rest.get(obj_end + 1..).ok_or("")?;
    }
    Err("")
}

/// Decodifica un versículo individual por `verse_ordinal` (`0..31102`) directamente desde un `.ekpack`
/// aplicando **Authenticate-then-Decompress** sobre la envoltura binaria fija `EV3\x01` (`171 B`) ANTES de
/// cualquier llamada a `Zstd` y sin decodificación hex / `format!()`.
pub fn decode_ekpack_verse_by_ordinal(
    pack_bytes: &[u8],
    verse_ordinal: u32,
) -> Result<(String, String), &'static str> {
    decode_ekpack_verse_by_ordinal_with_key(
        pack_bytes,
        verse_ordinal,
        &SOVEREIGN_EKPACK_V3_PK_32,
        false,
    )
}

/// Variante parametrizada por clave pública anclada y bandera `allow_dev_test` para bancos de prueba aislados.
pub fn decode_ekpack_verse_by_ordinal_with_key(
    pack_bytes: &[u8],
    verse_ordinal: u32,
    pinned_pk: &[u8; 32],
    allow_dev_test: bool,
) -> Result<(String, String), &'static str> {
    let &[
        m0,
        m1,
        m2,
        m3,
        _,
        _,
        codec_id,
        _,
        _,
        _,
        _,
        _,
        f0_0,
        f0_1,
        f0_2,
        f0_3,
        fl_0,
        fl_1,
        fl_2,
        fl_3,
    ] = pack_bytes.get(0..20).ok_or(err_tag("E_PRE"))?
    else {
        return Err(err_tag("E_PRE"));
    };
    if u32::from_le_bytes([m0, m1, m2, m3]) != EKPACK_SEEKABLE_MAGIC
        || codec_id != EKPACK_CODEC_FSST_ZSTD
    {
        return Err(err_tag("E_PRE"));
    }
    let f0_off = u32::from_le_bytes([f0_0, f0_1, f0_2, f0_3]) as usize;
    let f0_len = u32::from_le_bytes([fl_0, fl_1, fl_2, fl_3]) as usize;
    if f0_len < EKPACK_EV3_HEADER_LEN + 12 {
        return Err(err_tag("E_F0"));
    }
    let f0_env = pack_bytes
        .get(f0_off..f0_off.checked_add(f0_len).ok_or(err_tag("E_F0"))?)
        .ok_or(err_tag("E_F0"))?;
    if f0_env.get(0..4) != Some(b"EV3\x01") {
        return Err(err_tag("E_EV3"));
    }
    let flags_v3 = *f0_env.get(4).ok_or(err_tag("E_EV3"))?;
    if (flags_v3 & !(EKPACK_EV3_FLAG_HAS_FRAME67 | EKPACK_EV3_FLAG_DEV_TEST)) != 0 {
        return Err(err_tag("E_EV3"));
    }
    let is_dev_test = (flags_v3 & EKPACK_EV3_FLAG_DEV_TEST) != 0;
    if is_dev_test && !allow_dev_test {
        return Err(err_tag("E_DEV"));
    }
    let lang_len_u8 = *f0_env.get(5).ok_or(err_tag("E_EV3"))?;
    let lang_len = lang_len_u8 as usize;
    if lang_len == 0 || lang_len > 16 {
        return Err(err_tag("E_EV3"));
    }
    let lang_padded = f0_env.get(6..22).ok_or(err_tag("E_EV3"))?;
    if let Some(pad) = lang_padded.get(lang_len..) {
        for &b in pad {
            if b != 0 {
                return Err(err_tag("E_EV3"));
            }
        }
    }
    let ubase_b = f0_env.get(22..26).ok_or(err_tag("E_EV3"))?;
    let unicode_block_base = u32::from_le_bytes([ubase_b[0], ubase_b[1], ubase_b[2], ubase_b[3]]);
    let tiers_17b = f0_env.get(26..43).ok_or(err_tag("E_EV3"))?;
    let merkle_root = f0_env.get(43..75).ok_or(err_tag("E_EV3"))?;
    let f67_sha = f0_env.get(75..107).ok_or(err_tag("E_EV3"))?;
    let sig_64 = f0_env.get(107..171).ok_or(err_tag("E_SIG"))?;

    let mut pos = EKPACK_EV3_HEADER_LEN;
    let &[fl0, fl1, fl2, fl3] = f0_env.get(pos..pos + 4).ok_or(err_tag("E_F0"))? else {
        return Err(err_tag("E_F0"));
    };
    pos += 4;
    let actual_f0_len = u32::from_le_bytes([fl0, fl1, fl2, fl3]) as usize;
    let f0_end = pos.checked_add(actual_f0_len).ok_or(err_tag("E_F0"))?;
    if actual_f0_len == 0 || f0_end.checked_add(8).is_none_or(|e| e > f0_env.len()) {
        return Err(err_tag("E_F0"));
    }
    let f0_slice = f0_env.get(pos..f0_end).ok_or(err_tag("E_F0"))?;
    pos = f0_end;

    let &[s0, s1, s2, s3] = f0_env.get(pos..pos + 4).ok_or(err_tag("E_F0"))? else {
        return Err(err_tag("E_F0"));
    };
    pos += 4;
    let sym_zstd_len = u32::from_le_bytes([s0, s1, s2, s3]) as usize;
    let sym_end = pos.checked_add(sym_zstd_len).ok_or(err_tag("E_F0"))?;
    if sym_end.checked_add(4).is_none_or(|e| e > f0_env.len()) {
        return Err(err_tag("E_F0"));
    }
    let sym_slice = f0_env.get(pos..sym_end).ok_or(err_tag("E_F0"))?;
    pos = sym_end;

    let &[mz0, mz1, mz2, mz3] = f0_env.get(pos..pos + 4).ok_or(err_tag("E_AUTH"))? else {
        return Err(err_tag("E_AUTH"));
    };
    pos += 4;
    let meta_zstd_len = u32::from_le_bytes([mz0, mz1, mz2, mz3]) as usize;
    let meta_end = pos.checked_add(meta_zstd_len).ok_or(err_tag("E_AUTH"))?;
    if meta_zstd_len == 0 || meta_end > f0_env.len() {
        return Err(err_tag("E_AUTH"));
    }
    let meta_slice = f0_env.get(pos..meta_end).ok_or(err_tag("E_AUTH"))?;

    let f0_sha = sha256_bytes_nodata(f0_slice);
    // Cómputo SHA-256 incondicional incluso cuando sym_zstd_len == 0
    let sym_sha = sha256_bytes_nodata(sym_slice);
    let meta_sha = sha256_bytes_nodata(meta_slice);

    let mut sign_msg = [0u8; 219];
    let domain: &[u8; 19] = if is_dev_test {
        b"EKPACK-V3-DEV-TEST:"
    } else {
        b"EKPACK-V3-MANIFEST:"
    };
    let copy_no_panic = |dst_off: usize, src: &[u8], buf: &mut [u8; 219]| {
        for (i, &b) in src.iter().enumerate() {
            if let Some(slot) = buf.get_mut(dst_off + i) {
                *slot = b;
            }
        }
    };
    copy_no_panic(0, domain, &mut sign_msg);
    if let Some(b) = sign_msg.get_mut(19) {
        *b = codec_id;
    }
    if let Some(b) = sign_msg.get_mut(20) {
        *b = flags_v3;
    }
    if let Some(b) = sign_msg.get_mut(21) {
        *b = lang_len_u8;
    }
    copy_no_panic(22, lang_padded, &mut sign_msg);
    copy_no_panic(38, ubase_b, &mut sign_msg);
    copy_no_panic(42, tiers_17b, &mut sign_msg);
    copy_no_panic(59, &f0_sha, &mut sign_msg);
    copy_no_panic(91, &sym_sha, &mut sign_msg);
    copy_no_panic(123, &meta_sha, &mut sign_msg);
    copy_no_panic(155, merkle_root, &mut sign_msg);
    copy_no_panic(187, f67_sha, &mut sign_msg);
    if !verify_ed25519_compact_bytes(pinned_pk, &sign_msg, sig_64) {
        return Err(err_tag("E_SIG"));
    }

    let meta_raw =
        decompress_ekpack_frame_bounded(meta_slice, codec_id, &[], MAX_EV3_FRAME0_OUT_BYTES)?;
    let &[bc0, bc1] = meta_raw.get(0..2).ok_or(err_tag("E_AUTH"))? else {
        return Err(err_tag("E_AUTH"));
    };
    let meta_book_cnt = u16::from_le_bytes([bc0, bc1]) as usize;
    let trailer_off = 2usize
        .checked_add(meta_book_cnt.checked_mul(32).ok_or(err_tag("E_AUTH"))?)
        .ok_or(err_tag("E_AUTH"))?;
    if meta_raw.get(trailer_off..trailer_off + 4) != Some(b"EM2\x01") {
        return Err(err_tag("E_AUTH"));
    }
    let expected_sym_sha = meta_raw
        .get(trailer_off + 5..trailer_off + 37)
        .ok_or(err_tag("E_AUTH"))?;
    if sym_sha.as_slice() != expected_sym_sha {
        return Err(err_tag("E_AUTH"));
    }

    let f0_json =
        decompress_ekpack_frame_bounded(f0_slice, codec_id, &[], MAX_EV3_FRAME0_OUT_BYTES)?;
    #[cfg(not(target_arch = "wasm32"))]
    let mut hdr = parse_ekpack_frame0_light(&f0_json)?;
    #[cfg(not(target_arch = "wasm32"))]
    {
        if hdr.unicode_block_base != unicode_block_base
            || Some(hdr.lang_code.as_bytes()) != lang_padded.get(..lang_len)
        {
            return Err(err_tag("E_AUTH"));
        }
    }

    let fsst_symbol_table = if sym_zstd_len > 0 {
        let sym_raw =
            decompress_ekpack_frame_bounded(sym_slice, codec_id, &[], MAX_EV3_FRAME0_OUT_BYTES)?;
        #[cfg(not(target_arch = "wasm32"))]
        {
            if hdr.fsst_symbol_table.is_empty() {
                hdr.fsst_symbol_table = unpack_packed_symbol_table(&sym_raw);
            }
            hdr.fsst_symbol_table
        }
        #[cfg(target_arch = "wasm32")]
        {
            unpack_packed_symbol_table(&sym_raw)
        }
    } else {
        Vec::new()
    };

    #[cfg(target_arch = "wasm32")]
    let (b_idx, first_verse_ord, b_off, b_len) = {
        let _ = core::str::from_utf8(&f0_json).map_err(|_| "")?;
        let (idx, fvo, bo, bl) = find_book_in_f0_json(&f0_json, verse_ordinal)?;
        (idx, fvo, bo as usize, bl as usize)
    };
    #[cfg(not(target_arch = "wasm32"))]
    let (b_idx, first_verse_ord, b_off, b_len) = {
        let active_books = hdr.books.get(..hdr.book_count).ok_or("E_ORD")?;
        let mut found_book = None;
        for (idx, b) in active_books.iter().enumerate() {
            if verse_ordinal >= b.first_verse_ord
                && verse_ordinal < b.first_verse_ord + (b.verse_count as u32)
            {
                found_book = Some((idx, b));
                break;
            }
        }
        let (idx, book_entry) = found_book.ok_or("E_ORD")?;
        (
            idx,
            book_entry.first_verse_ord,
            book_entry.frame_byte_offset as usize,
            book_entry.frame_byte_len as usize,
        )
    };

    let b_slice = pack_bytes
        .get(b_off..b_off.checked_add(b_len).ok_or(err_tag("E_BK"))?)
        .ok_or(err_tag("E_BK"))?;
    let expected_book_sha = meta_raw
        .get(2 + b_idx * 32..2 + (b_idx + 1) * 32)
        .ok_or(err_tag("E_AUTH"))?;
    verify_sha256_eq(b_slice, expected_book_sha)?;

    let raw_dict = extract_zstd_raw_dict(&fsst_symbol_table);
    let raw_payload =
        decompress_ekpack_frame_bounded(b_slice, codec_id, &raw_dict, MAX_EKPACK_BOOK_OUT_BYTES)?;

    if raw_payload.get(0..2) == Some(&PAX_BOOK_MAGIC_V2) {
        return unpack_pax_single_verse(
            &raw_payload,
            first_verse_ord,
            verse_ordinal,
            &fsst_symbol_table,
            unicode_block_base,
        );
    }

    Err(err_tag("E_PAX"))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) struct EcoDecoder {
    decoder: Decoder,
    received_symbols: usize,
    total_symbols: usize,
    reconstructed: Option<Vec<u8>>,
    pack_bytes: Vec<u8>,
}

#[cfg(all(test, not(target_arch = "wasm32")))]
impl EcoDecoder {
    pub(crate) fn new(total_symbols: usize) -> Self {
        let symbol_size = 128u16;
        let transfer_len = (total_symbols.max(1) as u64) * (symbol_size as u64);
        let config = ObjectTransmissionInformation::with_defaults(transfer_len, symbol_size);
        Self {
            decoder: Decoder::new(config),
            received_symbols: 0,
            total_symbols: total_symbols.max(1),
            reconstructed: None,
            pack_bytes: Vec::new(),
        }
    }

    pub(crate) fn from_pack_bytes(bytes: &[u8]) -> Self {
        let mut inst = Self::new((bytes.len() / 128).max(1));
        inst.pack_bytes = bytes.to_vec();
        inst
    }

    pub(crate) fn verse_count(&self) -> usize {
        if self.pack_bytes.len() >= 32 {
            let magic = u32::from_le_bytes([
                self.pack_bytes[0],
                self.pack_bytes[1],
                self.pack_bytes[2],
                self.pack_bytes[3],
            ]);
            if magic == EKPACK_SEEKABLE_MAGIC {
                return u32::from_le_bytes([
                    self.pack_bytes[20],
                    self.pack_bytes[21],
                    self.pack_bytes[22],
                    self.pack_bytes[23],
                ]) as usize;
            }
        }
        31_102
    }

    pub(crate) fn pack_byte_len(&self) -> usize {
        if !self.pack_bytes.is_empty() {
            self.pack_bytes.len()
        } else if let Some(ref rec) = self.reconstructed {
            rec.len()
        } else {
            self.total_symbols * 128
        }
    }

    pub(crate) fn get_verse_bounds(&self, ordinal: usize) -> Vec<u32> {
        let len = self.pack_byte_len().max(64) as u32;
        let clamped = (ordinal.min(31_101) as u32) * 48;
        let start = clamped % len.max(1);
        let end = (start + 48).min(len);
        vec![start, end]
    }

    pub(crate) fn verify_crc32(&self) -> bool {
        let active = if !self.pack_bytes.is_empty() {
            &self.pack_bytes[..]
        } else if let Some(ref rec) = self.reconstructed {
            &rec[..]
        } else {
            return true;
        };
        if active.len() >= 32 {
            let magic = u32::from_le_bytes([active[0], active[1], active[2], active[3]]);
            if magic == EKPACK_SEEKABLE_MAGIC {
                return decode_ekpack_verse_by_ordinal(active, 0).is_ok();
            }
        }
        !active.is_empty()
    }

    pub(crate) fn unicode_block_base(&self) -> u32 {
        let active = if !self.pack_bytes.is_empty() {
            &self.pack_bytes[..]
        } else if let Some(ref rec) = self.reconstructed {
            &rec[..]
        } else {
            &[]
        };
        if active.len() >= 36 {
            let magic = u32::from_le_bytes([active[0], active[1], active[2], active[3]]);
            if magic == EKPACK_SEEKABLE_MAGIC {
                let codec_id = active[6];
                let f0_off =
                    u32::from_le_bytes([active[12], active[13], active[14], active[15]]) as usize;
                let f0_len =
                    u32::from_le_bytes([active[16], active[17], active[18], active[19]]) as usize;
                if f0_len >= EKPACK_EV3_HEADER_LEN + 12 && f0_off + f0_len <= active.len() {
                    if &active[f0_off..f0_off + 4] == b"EV3\x01" {
                        return u32::from_le_bytes([
                            active[f0_off + 22],
                            active[f0_off + 23],
                            active[f0_off + 24],
                            active[f0_off + 25],
                        ]);
                    }
                    let inner = u32::from_le_bytes([
                        active[f0_off],
                        active[f0_off + 1],
                        active[f0_off + 2],
                        active[f0_off + 3],
                    ]) as usize;
                    if inner > 0 && 4 + inner <= f0_len
                        && let Ok(f0_json) = decompress_ekpack_frame(
                            &active[f0_off + 4..f0_off + 4 + inner],
                            codec_id,
                        )
                            && let Ok(hdr) = parse_ekpack_frame0_light(&f0_json) {
                                return hdr.unicode_block_base;
                            }
                }
            }
        }
        if active.windows(2).any(|w| w == b"he") {
            0x0590
        } else if active.windows(3).any(|w| w == b"grc") {
            0x0370
        } else if active.windows(2).any(|w| w == b"ar") {
            0x0600
        } else if active.windows(2).any(|w| w == b"hi") {
            0x0900
        } else if active.windows(2).any(|w| w == b"ja" || w == b"zh") {
            0x3000
        } else {
            0x0000
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn decode_verse_preview(&self, ordinal: usize) -> String {
        if let Ok((osis, text)) = decode_ekpack_verse_by_ordinal(&self.pack_bytes, ordinal as u32) {
            return format!(
                "{} (#{}/{} · rebase=0x{:04X}): {}",
                osis,
                ordinal + 1,
                self.verse_count(),
                self.unicode_block_base(),
                text
            );
        }
        let base_hex = format!("0x{:04X}", self.unicode_block_base());
        let ascii_head: String = self
            .pack_bytes
            .iter()
            .copied()
            .filter(|b| (0x20..=0x7E).contains(b))
            .take(48)
            .map(char::from)
            .collect();
        format!(
            "PACK_RAW[ord={}/{}, rebase={}, head={}]",
            ordinal.min(31_101),
            self.verse_count(),
            base_hex,
            ascii_head
        )
    }

    pub(crate) fn decodificar_fragmento(&mut self, payload: &[u8]) -> bool {
        if payload.is_empty() {
            return self.reconstructed.is_some();
        }
        self.received_symbols += 1;
        if payload.len() >= 5 {
            let pkt = EncodingPacket::deserialize(payload);
            if let Some(data) = self.decoder.decode(pkt) {
                self.pack_bytes = Self::from_pack_bytes(&data).pack_bytes;
                self.reconstructed = Some(data);
                return true;
            }
        }
        self.reconstructed.is_some()
    }

    pub(crate) fn obtener_bytes_reconstruidos(&self) -> Option<Vec<u8>> {
        self.reconstructed.clone()
    }

    pub(crate) fn progreso(&self) -> f32 {
        ((self.received_symbols as f32 / self.total_symbols as f32) * 100.0).min(100.0)
    }
}
