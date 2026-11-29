use super::*;

#[inline(never)]
fn read_len32_slice<'a>(raw: &'a [u8], pos: &mut usize) -> Result<&'a [u8], &'static str> {
    let [b0, b1, b2, b3] = *raw.get(*pos..*pos + 4).ok_or(pax_err("E_PAX"))? else {
        return Err(pax_err("E_PAX"));
    };
    let len = u32::from_le_bytes([b0, b1, b2, b3]) as usize;
    *pos += 4;
    let end = pos.checked_add(len).ok_or(pax_err("E_PAX"))?;
    let s = raw.get(*pos..end).ok_or(pax_err("E_PAX"))?;
    *pos = end;
    Ok(s)
}

#[inline(never)]
fn parse_pax_v2_header<'a>(raw: &'a [u8]) -> Result<ParsedPaxV2Layout<'a>, &'static str> {
    let &[m0, m1, vc0, vc1, flags, _, _, _, _, plen_b] = raw.get(0..10).ok_or(pax_err("E_PAX"))? else {
        return Err(pax_err("E_PAX"));
    };
    if [m0, m1] != PAX_BOOK_MAGIC_V2 {
        return Err(pax_err("E_PAX"));
    }
    #[cfg(target_arch = "wasm32")]
    if (flags & 0x14) != 0x14 {
        return Err(pax_err("E_PAX"));
    }
    let v_count = u16::from_le_bytes([vc0, vc1]) as usize;
    let has_cant = (flags & 0x01) != 0;
    #[cfg(target_arch = "wasm32")]
    let (has_inline_sep, has_packed_cant, has_self_delim) = (true, true, true);
    #[cfg(not(target_arch = "wasm32"))]
    let (has_inline_sep, has_packed_cant, has_self_delim) = (
        (flags & 0x04) != 0,
        (flags & 0x08) != 0,
        (flags & 0x10) != 0,
    );
    let has_join_no_space = (flags & 0x20) != 0;
    let has_cant_stride64 = (flags & PAX_FLAG_CANT_STRIDE64) != 0;
    let prefix_len = plen_b as usize;
    let mut pos = 10usize;
    let prefix_bytes = raw.get(pos..pos + prefix_len).ok_or(pax_err("E_PAX"))?;
    let prefix_str = core::str::from_utf8(prefix_bytes).map_err(|_| pax_err("E_PAX"))?;
    pos += prefix_len;

    let ch_col = raw.get(pos..pos + v_count).ok_or(pax_err("E_PAX"))?;
    pos += v_count;
    let v_col = raw.get(pos..pos + v_count).ok_or(pax_err("E_PAX"))?;
    pos += v_count;

    let &[sp0, sp1] = raw.get(pos..pos + 2).ok_or(pax_err("E_PAX"))? else {
        return Err(pax_err("E_PAX"));
    };
    let special_len = u16::from_le_bytes([sp0, sp1]) as usize;
    pos += 2;
    let special_osis = raw.get(pos..pos + special_len).ok_or(pax_err("E_PAX"))?;
    pos += special_len;

    let (cant_cnt, cant_ids, cant_gaps, cant_stride64_table) = if has_cant {
        let ccnt = raw.get(pos..pos + v_count).ok_or(pax_err("E_PAX"))?;
        pos += v_count;
        let cids = read_len32_slice(raw, &mut pos)?;
        let cgaps = read_len32_slice(raw, &mut pos)?;
        let cstride = if has_cant_stride64 {
            let cs_len = v_count.div_ceil(64) * 8;
            let cs = raw.get(pos..pos + cs_len).ok_or(pax_err("E_PAX"))?;
            pos += cs_len;
            cs
        } else {
            &[][..]
        };
        (ccnt, cids, cgaps, cstride)
    } else {
        (&[][..], &[][..], &[][..], &[][..])
    };

    let (tok_cnt_lo, tok_cnt_hi) = if has_self_delim {
        (&[][..], &[][..])
    } else {
        let tlo = raw.get(pos..pos + v_count).ok_or(pax_err("E_PAX"))?;
        pos += v_count;
        let thi = raw.get(pos..pos + v_count).ok_or(pax_err("E_PAX"))?;
        pos += v_count;
        (tlo, thi)
    };

    let stride_bytes_len = v_count.div_ceil(64) * 12;
    let stride16_table = raw.get(pos..pos + stride_bytes_len).ok_or(pax_err("E_PAX"))?;
    pos += stride_bytes_len;

    let w_stream = read_len32_slice(raw, &mut pos)?;

    let sep_stream = if has_inline_sep {
        &[][..]
    } else {
        read_len32_slice(raw, &mut pos)?
    };

    let lits_stream = raw.get(pos..).ok_or(pax_err("E_PAX"))?;

    Ok(ParsedPaxV2Layout {
        v_count,
        has_cant,
        has_packed_cant,
        has_inline_sep,
        has_self_delim,
        has_join_no_space,
        prefix_str,
        ch_col,
        v_col,
        special_osis,
        cant_cnt,
        cant_ids,
        cant_gaps,
        cant_stride64_table,
        tok_cnt_lo,
        tok_cnt_hi,
        stride16_table,
        w_stream,
        sep_stream,
        lits_stream,
    })
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn decode_verse_tokens_into_clean(
    tok_cnt: usize,
    has_cant: bool,
    has_inline_sep: bool,
    has_self_delim: bool,
    has_join_no_space: bool,
    w_stream: &[u8],
    w_pos: &mut usize,
    sep_stream: &[u8],
    sep_pos: &mut usize,
    lits_stream: &[u8],
    lit_pos: &mut usize,
    vocab: &GlobalPaxVocab,
    unicode_block_base: u32,
    mut out: Option<&mut String>,
) -> Result<(), &'static str> {
    #[cfg(target_arch = "wasm32")]
    let (has_inline_sep, has_self_delim) = {
        let _ = (has_inline_sep, has_self_delim, has_cant, sep_stream, &*sep_pos);
        (true, true)
    };
    if has_self_delim {
        if w_stream.get(*w_pos) == Some(&0xFC) {
            *w_pos += 1;
            return Ok(());
        }
    } else if tok_cnt == 0 {
        return Ok(());
    }
    let max_one_byte: u8 = if has_self_delim { 0x9F } else { 0x7F };
    let one_byte_cnt = max_one_byte as usize;
    let max_two_byte: u8 = if has_inline_sep { 0xDF } else { 0xFA };
    let mut t_idx = 0usize;
    loop {
        if !has_self_delim && t_idx >= tok_cnt {
            break;
        }
        let mut b0 = *w_stream.get(*w_pos).ok_or(pax_err("E_PAX"))?;
        *w_pos += 1;
        if has_inline_sep && b0 == 0xF9 {
            let pid = *w_stream.get(*w_pos).ok_or(pax_err("E_PAX"))? as usize;
            *w_pos += 1;
            if let Some(out_s) = out.as_deref_mut() {
                let pstr = get_pax_affix(PAX_PREFIX_PACKED, pid).ok_or(pax_err("E_PAX"))?;
                out_s.push_str(pstr);
            }
            b0 = *w_stream.get(*w_pos).ok_or(pax_err("E_PAX"))?;
            *w_pos += 1;
        }
        let upper_first = if has_inline_sep && b0 == 0xF8 {
            b0 = *w_stream.get(*w_pos).ok_or(pax_err("E_PAX"))?;
            *w_pos += 1;
            true
        } else {
            false
        };
        if b0 != 0x00 {
            let mb_slice_opt: Option<&[u8]> = if b0 <= max_one_byte {
                if out.is_some() {
                    Some(vocab.get_bytes((b0 - 1) as usize).ok_or(pax_err("E_VOCAB"))?)
                } else {
                    None
                }
            } else if b0 <= max_two_byte {
                let b1 = *w_stream.get(*w_pos).ok_or(pax_err("E_PAX"))? as usize;
                *w_pos += 1;
                if out.is_some() {
                    let id = one_byte_cnt + (((b0 - (max_one_byte + 1)) as usize) << 8) + b1;
                    Some(vocab.get_bytes(id).ok_or(pax_err("E_VOCAB"))?)
                } else {
                    None
                }
            } else {
                let start = *lit_pos;
                while *lits_stream.get(*lit_pos).ok_or(pax_err("E_PAX"))? != 0xFD {
                    *lit_pos += 1;
                }
                let lit_end = *lit_pos;
                *lit_pos += 1;
                if out.is_some() {
                    Some(lits_stream.get(start..lit_end).ok_or(pax_err("E_PAX"))?)
                } else {
                    None
                }
            };
            if let (Some(out_s), Some(mb_slice)) = (out.as_deref_mut(), mb_slice_opt) {
                let word_start_idx = out_s.len();
                myte_restore_into(mb_slice, unicode_block_base, out_s)?;
                if upper_first {
                    let bytes_mut = unsafe { out_s.as_bytes_mut() };
                    if let Some(fb) = bytes_mut.get_mut(word_start_idx)
                        && fb.is_ascii_lowercase() {
                            *fb -= 32;
                        }
                }
            }
        }
        if has_inline_sep && w_stream.get(*w_pos) == Some(&0xFA) {
            *w_pos += 1;
            let sid = *w_stream.get(*w_pos).ok_or(pax_err("E_PAX"))? as usize;
            *w_pos += 1;
            if let Some(out_s) = out.as_deref_mut() {
                let sstr = get_pax_affix(PAX_SUFFIX_PACKED, sid).ok_or(pax_err("E_PAX"))?;
                out_s.push_str(sstr);
            }
        }
        if has_self_delim {
            let sep_b = if let Some(&nb) = w_stream.get(*w_pos) {
                if (0xE0..=0xF7).contains(&nb) {
                    *w_pos += 1;
                    nb - 0xE0
                } else if nb == 0xFD {
                    *w_pos += 1;
                    24u8
                } else if has_join_no_space {
                    24u8
                } else {
                    8u8
                }
            } else {
                return Err(pax_err("E_PAX"));
            };
            if let Some(out_s) = out.as_deref_mut() {
                append_bijective_sep(out_s, sep_b);
            }
            if sep_b < 8 {
                break;
            }
        } else {
            let sep_b = if has_inline_sep {
                let def_sep = if t_idx + 1 < tok_cnt {
                    8u8
                } else if has_cant {
                    6u8
                } else {
                    1u8
                };
                if let Some(&nb) = w_stream.get(*w_pos) {
                    if (0xE0..=0xF7).contains(&nb) {
                        *w_pos += 1;
                        nb - 0xE0
                    } else {
                        def_sep
                    }
                } else {
                    def_sep
                }
            } else if out.is_some() {
                let s = *sep_stream.get(*sep_pos).ok_or(pax_err("E_PAX"))?;
                *sep_pos += 1;
                s
            } else {
                *sep_pos += 1;
                0u8
            };
            if let Some(out_s) = out.as_deref_mut() {
                append_bijective_sep(out_s, sep_b);
            }
            t_idx += 1;
        }
    }
    Ok(())
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn decode_pax_verse_at_cursors(
    layout: &ParsedPaxV2Layout<'_>,
    vocab: &GlobalPaxVocab,
    i: usize,
    sp_pos: &mut usize,
    w_pos: &mut usize,
    sep_pos: &mut usize,
    lit_pos: &mut usize,
    cant_id_pos: &mut usize,
    cant_gap_pos: &mut usize,
    unicode_block_base: u32,
) -> Result<(String, String), &'static str> {
    #[cfg(target_arch = "wasm32")]
    let (has_inline_sep, has_packed_cant, has_self_delim) = (true, true, true);
    #[cfg(not(target_arch = "wasm32"))]
    let (has_inline_sep, has_packed_cant, has_self_delim) = (
        layout.has_inline_sep,
        layout.has_packed_cant,
        layout.has_self_delim,
    );
    let ch_n = *layout.ch_col.get(i).ok_or(pax_err("E_PAX"))?;
    let v_n = *layout.v_col.get(i).ok_or(pax_err("E_PAX"))?;
    let osis = if ch_n != 0 && v_n != 0 {
        let mut s = String::with_capacity(layout.prefix_str.len() + 7);
        s.push_str(layout.prefix_str);
        push_ascii_u8_dec(&mut s, ch_n);
        s.push('.');
        push_ascii_u8_dec(&mut s, v_n);
        s
    } else {
        let slen = *layout.special_osis.get(*sp_pos).ok_or(pax_err("E_PAX"))? as usize;
        *sp_pos += 1;
        let sb = layout
            .special_osis
            .get(*sp_pos..*sp_pos + slen)
            .ok_or(pax_err("E_PAX"))?;
        *sp_pos += slen;
        String::from(core::str::from_utf8(sb).map_err(|_| pax_err("E_PAX"))?)
    };

    let tcnt = if has_self_delim {
        0usize
    } else {
        let tlo = *layout.tok_cnt_lo.get(i).ok_or(pax_err("E_PAX"))? as usize;
        let thi = *layout.tok_cnt_hi.get(i).ok_or(pax_err("E_PAX"))? as usize;
        tlo | (thi << 8)
    };
    let mut clean_txt = String::with_capacity(96);
    decode_verse_tokens_into_clean(
        tcnt,
        layout.has_cant,
        has_inline_sep,
        has_self_delim,
        layout.has_join_no_space,
        layout.w_stream,
        w_pos,
        layout.sep_stream,
        sep_pos,
        layout.lits_stream,
        lit_pos,
        vocab,
        unicode_block_base,
        Some(&mut clean_txt),
    )?;

    let final_txt = if layout.has_cant {
        let mcnt = *layout.cant_cnt.get(i).ok_or(pax_err("E_PAX"))? as usize;
        rezip_hebrew_cantillation(
            &clean_txt,
            mcnt,
            has_packed_cant,
            layout.cant_ids,
            cant_id_pos,
            layout.cant_gaps,
            cant_gap_pos,
        )?
    } else {
        clean_txt
    };
    Ok((osis, final_txt))
}

/// Decodifica todos los versículos `(OSIS, texto)` de un bloque columnar `PAX v2`.
pub fn unpack_pax_book_verses(
    raw_payload: &[u8],
    symbol_table: &[Vec<u8>],
    unicode_block_base: u32,
) -> Result<Vec<(String, String)>, &'static str> {
    let layout = parse_pax_v2_header(raw_payload)?;
    let vocab = GlobalPaxVocab::from_symbol_table(symbol_table)?;
    let mut out = Vec::with_capacity(layout.v_count);
    let mut sp_pos = 0usize;
    let mut w_pos = 0usize;
    let mut sep_pos = 0usize;
    let mut lit_pos = 0usize;
    let mut cant_id_pos = 0usize;
    let mut cant_gap_pos = 0usize;
    for i in 0..layout.v_count {
        out.push(decode_pax_verse_at_cursors(
            &layout,
            &vocab,
            i,
            &mut sp_pos,
            &mut w_pos,
            &mut sep_pos,
            &mut lit_pos,
            &mut cant_id_pos,
            &mut cant_gap_pos,
            unicode_block_base,
        )?);
    }
    Ok(out)
}

/// Decodifica **un único versículo** en $\mathcal{O}(1)$ desde un bloque `PAX v2` usando únicamente `stride16_table`.
#[allow(clippy::too_many_arguments)]
pub fn unpack_pax_single_verse(
    raw_payload: &[u8],
    book_first_ord: u32,
    global_verse_ord: u32,
    symbol_table: &[Vec<u8>],
    unicode_block_base: u32,
) -> Result<(String, String), &'static str> {
    let layout = parse_pax_v2_header(raw_payload)?;
    let vocab = GlobalPaxVocab::from_symbol_table(symbol_table)?;
    #[cfg(target_arch = "wasm32")]
    let (has_inline_sep, has_packed_cant, has_self_delim) = (true, true, true);
    #[cfg(not(target_arch = "wasm32"))]
    let (has_inline_sep, has_packed_cant, has_self_delim) = (
        layout.has_inline_sep,
        layout.has_packed_cant,
        layout.has_self_delim,
    );
    let local_idx = (global_verse_ord.saturating_sub(book_first_ord)) as usize;
    if local_idx >= layout.v_count {
        return Err(pax_err("E_PAX"));
    }

    let mut sp_pos = 0usize;
    if *layout.ch_col.get(local_idx).unwrap_or(&0) == 0
        || *layout.v_col.get(local_idx).unwrap_or(&0) == 0
    {
        for j in 0..local_idx {
            if *layout.ch_col.get(j).unwrap_or(&0) == 0 || *layout.v_col.get(j).unwrap_or(&0) == 0 {
                let slen = *layout.special_osis.get(sp_pos).ok_or(pax_err("E_PAX"))? as usize;
                sp_pos += 1 + slen;
            }
        }
    }

    let local_slot = local_idx >> 6;
    let st_off = local_slot * 12;
    let st12 = layout
        .stride16_table
        .get(st_off..st_off + 12)
        .ok_or(pax_err("E_PAX"))?;
    let mut w_pos = u32::from_le_bytes([st12[0], st12[1], st12[2], st12[3]]) as usize;
    let mut sep_pos = u32::from_le_bytes([st12[4], st12[5], st12[6], st12[7]]) as usize;
    let mut lit_pos = u32::from_le_bytes([st12[8], st12[9], st12[10], st12[11]]) as usize;

    for j in (local_slot << 6)..local_idx {
        let tcnt = if has_self_delim {
            0usize
        } else {
            let tlo = *layout.tok_cnt_lo.get(j).unwrap_or(&0) as usize;
            let thi = *layout.tok_cnt_hi.get(j).unwrap_or(&0) as usize;
            tlo | (thi << 8)
        };
        decode_verse_tokens_into_clean(
            tcnt,
            layout.has_cant,
            has_inline_sep,
            has_self_delim,
            layout.has_join_no_space,
            layout.w_stream,
            &mut w_pos,
            layout.sep_stream,
            &mut sep_pos,
            layout.lits_stream,
            &mut lit_pos,
            &vocab,
            unicode_block_base,
            None,
        )?;
    }

    let mut cant_id_pos = 0usize;
    let mut cant_gap_pos = 0usize;
    if layout.has_cant {
        let c_start_idx = if !layout.cant_stride64_table.is_empty() {
            let c_off = local_slot * 8;
            let &[a0, a1, a2, a3, g0, g1, g2, g3] = layout
                .cant_stride64_table
                .get(c_off..c_off + 8)
                .ok_or(pax_err("E_CANT"))?
            else {
                return Err(pax_err("E_CANT"));
            };
            cant_id_pos = u32::from_le_bytes([a0, a1, a2, a3]) as usize;
            cant_gap_pos = u32::from_le_bytes([g0, g1, g2, g3]) as usize;
            local_slot << 6
        } else {
            0usize
        };
        let cant_base = cant_id_pos;
        let mut extra_cant_ids = 0usize;
        for j in c_start_idx..local_idx {
            extra_cant_ids += *layout.cant_cnt.get(j).unwrap_or(&0) as usize;
        }
        for k in cant_base..cant_base + extra_cant_ids {
            let pb = *layout.cant_ids.get(k).ok_or(pax_err("E_CANT"))?;
            if !has_packed_cant || pb >= 216 {
                loop {
                    let gb = *layout.cant_gaps.get(cant_gap_pos).ok_or(pax_err("E_CANT"))?;
                    cant_gap_pos += 1;
                    if gb < 255 {
                        break;
                    }
                }
            }
        }
        cant_id_pos += extra_cant_ids;
    }

    decode_pax_verse_at_cursors(
        &layout,
        &vocab,
        local_idx,
        &mut sp_pos,
        &mut w_pos,
        &mut sep_pos,
        &mut lit_pos,
        &mut cant_id_pos,
        &mut cant_gap_pos,
        unicode_block_base,
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn is_hebrew_cantillation_scalar(cp: u32) -> bool {
    matches!(
        cp,
        0x0591..=0x05AF | 0x05BD | 0x05BF | 0x05C0 | 0x05C5 | 0x034F
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn split_hebrew_cantillation_clean(
    txt: &str,
    cant_ids_out: &mut Vec<u8>,
    cant_gaps_out: &mut Vec<u8>,
) -> (String, u8) {
    let mut clean = String::with_capacity(txt.len());
    let mut gap = 0usize;
    let mut mcnt = 0u8;
    for ch in txt.chars() {
        let cp = ch as u32;
        if mcnt < 254 && is_hebrew_cantillation_scalar(cp) {
            let mark_idx: u8 = match cp {
                0x0591..=0x05AF => (cp - 0x0591) as u8,
                0x05BD => 31,
                0x05BF => 32,
                0x05C0 => 33,
                0x05C5 => 34,
                _ => 35,
            };
            if gap < 6 {
                cant_ids_out.push((gap as u8) * 36 + mark_idx);
            } else {
                cant_ids_out.push(6 * 36 + mark_idx);
                let mut rem_gap = gap - 6;
                while rem_gap >= 255 {
                    cant_gaps_out.push(255);
                    rem_gap -= 255;
                }
                cant_gaps_out.push(rem_gap as u8);
            }
            mcnt += 1;
            gap = 0;
        } else {
            clean.push(ch);
            gap += 1;
        }
    }
    (clean, mcnt)
}

#[cfg(not(target_arch = "wasm32"))]
fn strip_pax_affixes(w: &str) -> (Option<u8>, &str, Option<u8>) {
    let mut rem = w;
    let mut pref_opt: Option<u8> = None;
    for idx in 0..10usize {
        let Some(p) = get_pax_affix(PAX_PREFIX_PACKED, idx) else {
            break;
        };
        if rem.len() > p.len()
            && let Some(after) = rem.strip_prefix(p) {
                pref_opt = Some(idx as u8);
                rem = after;
                break;
            }
    }
    let mut suff_opt: Option<u8> = None;
    for idx in 0..14usize {
        let Some(s) = get_pax_affix(PAX_SUFFIX_PACKED, idx) else {
            break;
        };
        if rem.len() > s.len()
            && let Some(before) = rem.strip_suffix(s) {
                suff_opt = Some(idx as u8);
                rem = before;
                break;
            }
    }
    (pref_opt, rem, suff_opt)
}

#[cfg(not(target_arch = "wasm32"))]
#[inline]
fn is_cjk_zero_width_split_char(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3000..=0x303F
            | 0x3040..=0x309F
            | 0x30A0..=0x30FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFAFF
            | 0xFF00..=0xFFEF
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn push_cjk_or_word_subtokens(core_word: &str, outer_sep: u8, out: &mut Vec<(String, u8)>) {
    if core_word.is_empty() || !core_word.chars().any(is_cjk_zero_width_split_char) {
        out.push((core_word.to_string(), outer_sep));
        return;
    }
    let start_out_len = out.len();
    let mut non_cjk_run = String::new();
    for ch in core_word.chars() {
        if is_cjk_zero_width_split_char(ch) {
            if !non_cjk_run.is_empty() {
                out.push((core_word_take(&mut non_cjk_run), 24u8));
            }
            let mut s = String::with_capacity(ch.len_utf8());
            s.push(ch);
            out.push((s, 24u8));
        } else {
            non_cjk_run.push(ch);
        }
    }
    if !non_cjk_run.is_empty() {
        out.push((non_cjk_run, 24u8));
    }
    if out.len() > start_out_len
        && let Some(last) = out.last_mut() {
            last.1 = outer_sep;
        }
}

#[cfg(not(target_arch = "wasm32"))]
#[inline]
fn core_word_take(buf: &mut String) -> String {
    core::mem::take(buf)
}

#[cfg(not(target_arch = "wasm32"))]
#[inline]
fn fold_ascii_initial_lowercase(s: &str) -> Option<String> {
    let wb = s.as_bytes();
    if wb.first().is_some_and(|b| b.is_ascii_uppercase()) {
        let mut low = String::with_capacity(s.len());
        low.push((wb[0] + 32) as char);
        low.push_str(&s[1..]);
        Some(low)
    } else {
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn tokenize_bijective_clean(clean: &str, out: &mut Vec<(String, u8)>) {
    out.clear();
    if clean.is_empty() {
        return;
    }
    let bytes = clean.as_bytes();
    let mut pos = 0usize;
    loop {
        let mut tok_end = pos;
        while tok_end < bytes.len() {
            if bytes[tok_end] == b' ' {
                break;
            }
            if bytes[tok_end] == 0xD6 && bytes.get(tok_end + 1) == Some(&0xBE) {
                break;
            }
            tok_end += 1;
        }
        let raw_tok = &clean[pos..tok_end];
        let mut core_word = raw_tok;
        let mut p_code = 0u8;
        if let Some((last_idx, last_ch)) = raw_tok.char_indices().last()
            && last_idx > 0 {
                let cand_p = match last_ch {
                    '.' => 1u8,
                    ',' => 2u8,
                    ';' => 3u8,
                    ':' => 4u8,
                    '?' => 5u8,
                    '\u{05C3}' => 6u8,
                    '\u{00B7}' => 7u8,
                    _ => 0u8,
                };
                if cand_p != 0 {
                    core_word = &raw_tok[..last_idx];
                    p_code = cand_p;
                }
            }

        if tok_end == bytes.len() {
            push_cjk_or_word_subtokens(core_word, p_code, out);
            break;
        }
        let (d_code, next_pos) = if bytes[tok_end] == b' ' {
            (1u8, tok_end + 1)
        } else {
            (2u8, tok_end + 2)
        };
        push_cjk_or_word_subtokens(core_word, (d_code << 3) | p_code, out);
        pos = next_pos;
        if pos == bytes.len() {
            out.push((String::new(), 0u8));
            break;
        }
    }
}

/// Entrena el vocabulario global `PAX` sobre el corpus completo (`<= 16,540` palabras, subpalabras y colocaciones CJK `PMI` rebasadas con `MYTE`)
/// y empaqueta su representación compacta (`<= 255 B` por entrada) dentro de `fsst_symbol_table`.
#[cfg(not(target_arch = "wasm32"))]
pub fn train_global_pax_vocab_and_symbol_table(
    all_texts: &[String],
    unicode_block_base: u32,
) -> (BTreeMap<String, usize>, Vec<Vec<u8>>) {
    let has_cant = unicode_block_base == 0x0590;
    let mut freq: BTreeMap<String, usize> = BTreeMap::new();
    let mut bigram_freq: BTreeMap<String, usize> = BTreeMap::new();
    let mut cjk_colloc_freq: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut total_cjk_unigrams: usize = 0;
    let mut rebased_sample: Vec<Vec<u8>> = Vec::with_capacity(all_texts.len().min(4096));
    let mut tok_buf: Vec<(String, u8)> = Vec::with_capacity(64);
    let mut dummy_ids = Vec::new();
    let mut dummy_gaps = Vec::new();

    for (idx, txt) in all_texts.iter().enumerate() {
        let clean_cow: Cow<'_, str> = if has_cant {
            dummy_ids.clear();
            dummy_gaps.clear();
            let (clean, _) = split_hebrew_cantillation_clean(txt, &mut dummy_ids, &mut dummy_gaps);
            Cow::Owned(clean)
        } else {
            Cow::Borrowed(txt.as_str())
        };
        if idx % 8 == 0 {
            rebased_sample.push(myte_rebase_bytes(&clean_cow, unicode_block_base));
        }
        tokenize_bijective_clean(&clean_cow, &mut tok_buf);
        for ti in 0..tok_buf.len() {
            let (ref w, sep_i) = tok_buf[ti];
            if !w.is_empty() {
                let (p0, inner_w, s0) = strip_pax_affixes(w);
                *freq.entry(inner_w.to_string()).or_insert(0) += 1;
                if w.chars().all(is_cjk_zero_width_split_char) {
                    total_cjk_unigrams += 1;
                }
                if sep_i == 24
                    && p0.is_none()
                    && s0.is_none()
                    && w.chars().all(is_cjk_zero_width_split_char)
                {
                    let mut acc = w.clone();
                    for span_n in 2..=4usize {
                        let next_i = ti + span_n - 1;
                        if next_i >= tok_buf.len() {
                            break;
                        }
                        let (ref wn, sep_n) = tok_buf[next_i];
                        if wn.is_empty() || !wn.chars().all(is_cjk_zero_width_split_char) {
                            break;
                        }
                        acc.push_str(wn);
                        if acc.len() <= 24 {
                            let entry = cjk_colloc_freq.entry(acc.clone()).or_insert((0, span_n));
                            entry.0 += 1;
                        }
                        if sep_n != 24 {
                            break;
                        }
                    }
                } else if ti + 1 < tok_buf.len()
                    && (sep_i == 8 || sep_i == 16)
                    && p0.is_none()
                    && s0.is_none()
                {
                    let (ref w2, _) = tok_buf[ti + 1];
                    if !w2.is_empty() && w.len() + w2.len() <= 32 {
                        let (p1, _, s1) = strip_pax_affixes(w2);
                        if p1.is_none() && s1.is_none() {
                            let jch = if sep_i == 8 { ' ' } else { '\u{05BE}' };
                            let mut bg = String::with_capacity(w.len() + 3 + w2.len());
                            bg.push_str(w);
                            bg.push(jch);
                            bg.push_str(w2);
                            *bigram_freq.entry(bg).or_insert(0) += 1;
                        }
                    }
                }
            }
        }
    }

    let mut folded_adds: Vec<(String, usize)> = Vec::new();
    for (w, &cnt) in &freq {
        if cnt < 35 {
            let wb = w.as_bytes();
            if wb.len() >= 2
                && wb[0].is_ascii_uppercase()
                && wb[1..].iter().any(|b| b.is_ascii_lowercase())
                && let Some(low) = fold_ascii_initial_lowercase(w)
                    && freq.contains_key(&low) {
                        folded_adds.push((low, cnt));
                    }
        }
    }
    for (low, add_cnt) in folded_adds {
        if let Some(slot) = freq.get_mut(&low) {
            *slot += add_cnt;
        }
    }

    let min_cnt = if has_cant {
        3
    } else if total_cjk_unigrams > 1000 {
        1
    } else {
        2
    };
    let mut cands: Vec<(String, Vec<u8>, usize)> = Vec::with_capacity(freq.len() + 2048);
    for (w, cnt) in &freq {
        let cnt = *cnt;
        if cnt < min_cnt {
            continue;
        }
        let mb = myte_rebase_bytes(w, unicode_block_base);
        if !(1..=250).contains(&mb.len()) {
            continue;
        }
        if cnt < 35 {
            let wb = w.as_bytes();
            if wb.len() >= 2
                && wb[0].is_ascii_uppercase()
                && wb[1..].iter().any(|b| b.is_ascii_lowercase())
            {
                continue;
            }
        }
        let cost = cnt * 2 + (mb.len() / 2) + 2;
        let saved = cnt * (mb.len() + 1);
        if saved > cost + 2 {
            cands.push((w.clone(), mb, saved - cost));
        } else if total_cjk_unigrams > 1000 && cnt >= 2 && w.chars().count() == 1 {
            cands.push((w.clone(), mb, cnt));
        }
    }
    if total_cjk_unigrams > 0 && !cjk_colloc_freq.is_empty() {
        let n_tot = (total_cjk_unigrams.max(1)) as f64;
        let mut top_cjk: Vec<(String, Vec<u8>, usize)> = Vec::new();
        for (colloc, (cnt, span_n)) in cjk_colloc_freq {
            let min_cjk_cnt = if total_cjk_unigrams > 50_000 { 8 } else { 2 };
            if cnt < min_cjk_cnt {
                continue;
            }
            let mut denom_prob = 1.0f64;
            for ch in colloc.chars() {
                let mut cs = String::with_capacity(ch.len_utf8());
                cs.push(ch);
                let c_freq = freq.get(&cs).copied().unwrap_or(1) as f64;
                denom_prob *= (c_freq / n_tot).max(1e-9);
            }
            let p_joint = (cnt as f64) / n_tot;
            let pmi_bits = (p_joint / denom_prob.max(1e-18)).log2();
            if pmi_bits < 2.0 {
                continue;
            }
            let mb = myte_rebase_bytes(&colloc, unicode_block_base);
            if !(2..=250).contains(&mb.len()) {
                continue;
            }
            let raw_gain = cnt * 3 * (span_n.saturating_sub(1));
            let dict_cost = mb.len() + 2;
            if raw_gain > dict_cost + 4 {
                top_cjk.push((colloc, mb, raw_gain - dict_cost));
            }
        }
        top_cjk.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
        top_cjk.truncate(12_000);
        cands.extend(top_cjk);
    }
    let mut top_bigrams: Vec<(String, Vec<u8>, usize)> = Vec::new();
    for (bg, cnt) in bigram_freq {
        if cnt < 100 {
            continue;
        }
        let mb = myte_rebase_bytes(&bg, unicode_block_base);
        if !(3..=250).contains(&mb.len()) {
            continue;
        }
        top_bigrams.push((bg, mb, cnt * 3));
    }
    top_bigrams.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
    top_bigrams.truncate(256);
    cands.extend(top_bigrams);
    cands.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
    if cands.len() > 16_540 {
        cands.truncate(16_540);
    }
    if cands.len() > 159 {
        for bucket in cands[159..].chunks_mut(256) {
            bucket.sort_by(|a, b| a.1.cmp(&b.1));
        }
    }

    let mut word_to_id: BTreeMap<String, usize> = BTreeMap::new();
    let mut raw_vocab_bytes: Vec<u8> = Vec::with_capacity(cands.len() * 5);
    let mut prev_mb: Vec<u8> = Vec::new();
    for (idx, (w, mb, _)) in cands.into_iter().enumerate() {
        word_to_id.insert(w, idx);
        let lcp = prev_mb
            .iter()
            .zip(mb.iter())
            .take_while(|(a, b)| a == b)
            .count()
            .min(15);
        let slen = mb.len() - lcp;
        if slen < 15 {
            raw_vocab_bytes.push(((lcp as u8) << 4) | (slen as u8));
        } else {
            raw_vocab_bytes.push(((lcp as u8) << 4) | 0x0F);
            raw_vocab_bytes.push(slen as u8);
        }
        raw_vocab_bytes.extend_from_slice(&mb[lcp..]);
        prev_mb = mb;
    }

    let sym_table: Vec<Vec<u8>> = if raw_vocab_bytes.is_empty() {
        train_fsst_symbol_table_254(&rebased_sample)
    } else {
        let mut entry = Vec::with_capacity(2 + raw_vocab_bytes.len());
        entry.extend_from_slice(&ZSTD_GLOBAL_VOCAB_FRONT_TAG);
        entry.extend_from_slice(&raw_vocab_bytes);
        vec![entry]
    };

    (word_to_id, sym_table)
}

#[cfg(not(target_arch = "wasm32"))]
fn emit_vocab_id_bytes(w_stream: &mut Vec<u8>, id: usize) {
    if id < 159 {
        w_stream.push((id + 1) as u8);
    } else {
        let adj = id - 159;
        w_stream.push(0xA0 + ((adj >> 8) as u8));
        w_stream.push((adj & 0xFF) as u8);
    }
}

/// Empaqueta un libro completo en formato `PAX v2` con separadores implícitos en línea (`flags & 0x04`, `0` `sep_stream`),
/// versículos autodelimitados (`flags & 0x10`, `0` `tok_cnt_lo/hi`), unión cero-ancho CJK `0xFD` (`sep=24`),
/// plegado de mayúscula inicial `0xF8` y columnas `[cant_cnt | cant_ids | cant_gaps]`.
#[cfg(not(target_arch = "wasm32"))]
pub fn pack_pax_book_payload(
    b_verses: &[(String, String)],
    word_to_id: &BTreeMap<String, usize>,
    unicode_block_base: u32,
    book_cum_w_start: u32,
) -> (Vec<u8>, Vec<u32>, Vec<u8>) {
    let v_count = b_verses.len();
    let has_cant = unicode_block_base == 0x0590;
    let (cjk_splits, ascii_spaces) = b_verses.iter().fold((0usize, 0usize), |(c, s), (_, t)| {
        let mut lc = 0usize;
        let mut ls = 0usize;
        for ch in t.chars() {
            if is_cjk_zero_width_split_char(ch) {
                lc += 1;
            } else if ch == ' ' {
                ls += 1;
            }
        }
        (c + lc, s + ls)
    });
    let has_join_no_space = cjk_splits > ascii_spaces;
    let flags: u8 = (if has_cant {
        0x01 | 0x08 | PAX_FLAG_CANT_STRIDE64
    } else {
        0x00
    })
        | 0x04
        | 0x10
        | (if has_join_no_space { 0x20 } else { 0x00 });

    let prefix_str: String = b_verses
        .first()
        .and_then(|(osis, _)| osis.find('.').map(|dot| osis[..=dot].to_string()))
        .unwrap_or_default();

    let mut ch_col = Vec::with_capacity(v_count);
    let mut v_col = Vec::with_capacity(v_count);
    let mut special_osis: Vec<u8> = Vec::new();

    for (osis, _) in b_verses {
        let mut parsed_pair: Option<(u8, u8)> = None;
        if !prefix_str.is_empty()
            && let Some(tail) = osis.strip_prefix(&prefix_str)
                && let Some((c_str, v_str)) = tail.split_once('.')
                    && let (Ok(c_n), Ok(v_n)) = (c_str.parse::<u8>(), v_str.parse::<u8>())
                        && (1..=250).contains(&c_n) && (1..=250).contains(&v_n) {
                            let mut check = String::with_capacity(prefix_str.len() + 7);
                            check.push_str(&prefix_str);
                            push_ascii_u8_dec(&mut check, c_n);
                            check.push('.');
                            push_ascii_u8_dec(&mut check, v_n);
                            if &check == osis {
                                parsed_pair = Some((c_n, v_n));
                            }
                        }
        if let Some((c_n, v_n)) = parsed_pair {
            ch_col.push(c_n);
            v_col.push(v_n);
        } else {
            ch_col.push(0);
            v_col.push(0);
            let ob = osis.as_bytes();
            let olen = ob.len().min(255);
            special_osis.push(olen as u8);
            special_osis.extend_from_slice(&ob[..olen]);
        }
    }

    let mut cant_cnt = Vec::with_capacity(if has_cant { v_count } else { 0 });
    let mut cant_ids: Vec<u8> = Vec::new();
    let mut cant_gaps: Vec<u8> = Vec::new();
    let mut cant_stride64_table: Vec<u8> = if has_cant {
        Vec::with_capacity(v_count.div_ceil(64) * 8)
    } else {
        Vec::new()
    };
    let mut stride16_table: Vec<u8> = Vec::with_capacity(v_count.div_ceil(64) * 12);
    let mut w_stream: Vec<u8> = Vec::with_capacity(v_count * 20);
    let mut lits_stream: Vec<u8> = Vec::with_capacity(v_count * 4);
    let mut verse_w_lens: Vec<u32> = Vec::with_capacity(v_count);
    let mut tok_buf: Vec<(String, u8)> = Vec::with_capacity(64);
    let mut merged_toks: Vec<(String, u8)> = Vec::with_capacity(64);

    for (local_idx, (_, txt)) in b_verses.iter().enumerate() {
        if (local_idx & 63) == 0 {
            stride16_table.extend_from_slice(&(w_stream.len() as u32).to_le_bytes());
            stride16_table.extend_from_slice(&0u32.to_le_bytes());
            stride16_table.extend_from_slice(&(lits_stream.len() as u32).to_le_bytes());
            if has_cant {
                cant_stride64_table.extend_from_slice(&(cant_ids.len() as u32).to_le_bytes());
                cant_stride64_table.extend_from_slice(&(cant_gaps.len() as u32).to_le_bytes());
            }
        }
        let clean_cow: Cow<'_, str> = if has_cant {
            let (clean, mcnt) = split_hebrew_cantillation_clean(txt, &mut cant_ids, &mut cant_gaps);
            cant_cnt.push(mcnt);
            Cow::Owned(clean)
        } else {
            Cow::Borrowed(txt.as_str())
        };

        tokenize_bijective_clean(&clean_cow, &mut tok_buf);
        merged_toks.clear();
        let mut ti = 0usize;
        while ti < tok_buf.len() {
            if tok_buf[ti].1 == 24 && !tok_buf[ti].0.is_empty() {
                let mut matched_span = 0usize;
                for span_n in (2..=4usize).rev() {
                    if ti + span_n <= tok_buf.len()
                        && (0..span_n - 1).all(|k| tok_buf[ti + k].1 == 24)
                        && (0..span_n).all(|k| !tok_buf[ti + k].0.is_empty())
                    {
                        let mut cand = String::with_capacity(span_n * 3);
                        for k in 0..span_n {
                            cand.push_str(&tok_buf[ti + k].0);
                        }
                        if word_to_id.contains_key(&cand) {
                            merged_toks.push((cand, tok_buf[ti + span_n - 1].1));
                            matched_span = span_n;
                            break;
                        }
                    }
                }
                if matched_span > 0 {
                    ti += matched_span;
                    continue;
                }
            } else if ti + 1 < tok_buf.len()
                && (tok_buf[ti].1 == 8 || tok_buf[ti].1 == 16)
                && !tok_buf[ti].0.is_empty()
                && !tok_buf[ti + 1].0.is_empty()
                && tok_buf[ti].0.len() + tok_buf[ti + 1].0.len() <= 32
            {
                let jch = if tok_buf[ti].1 == 8 { ' ' } else { '\u{05BE}' };
                let mut bi =
                    String::with_capacity(tok_buf[ti].0.len() + 3 + tok_buf[ti + 1].0.len());
                bi.push_str(&tok_buf[ti].0);
                bi.push(jch);
                bi.push_str(&tok_buf[ti + 1].0);
                if ti + 2 < tok_buf.len()
                    && (tok_buf[ti + 1].1 == 8 || tok_buf[ti + 1].1 == 16)
                    && !tok_buf[ti + 2].0.is_empty()
                    && bi.len() + tok_buf[ti + 2].0.len() <= 44
                {
                    let jch2 = if tok_buf[ti + 1].1 == 8 {
                        ' '
                    } else {
                        '\u{05BE}'
                    };
                    let mut tri = String::with_capacity(bi.len() + 3 + tok_buf[ti + 2].0.len());
                    tri.push_str(&bi);
                    tri.push(jch2);
                    tri.push_str(&tok_buf[ti + 2].0);
                    if word_to_id.contains_key(&tri) {
                        merged_toks.push((tri, tok_buf[ti + 2].1));
                        ti += 3;
                        continue;
                    }
                }
                if word_to_id.contains_key(&bi) {
                    merged_toks.push((bi, tok_buf[ti + 1].1));
                    ti += 2;
                    continue;
                }
            }
            merged_toks.push((tok_buf[ti].0.clone(), tok_buf[ti].1));
            ti += 1;
        }
        let w_before = w_stream.len();
        let emitted_tok_cnt = merged_toks.len();
        if emitted_tok_cnt == 0 {
            w_stream.push(0xFC);
        } else {
            for (t_idx, (core_w, sep_b)) in merged_toks.iter().enumerate() {
                if core_w.is_empty() {
                    w_stream.push(0x00);
                } else if let Some(&id) = word_to_id.get(core_w.as_str()) {
                    emit_vocab_id_bytes(&mut w_stream, id);
                } else {
                    let (pref_opt, inner_w, suff_opt) = strip_pax_affixes(core_w);
                    let resolved: Option<(bool, usize)> = if let Some(&id) = word_to_id.get(inner_w)
                    {
                        Some((false, id))
                    } else {
                        fold_ascii_initial_lowercase(inner_w)
                            .and_then(|low| word_to_id.get(low.as_str()).copied().map(|fid| (true, fid)))
                    };
                    if let Some((is_folded, vid)) = resolved {
                        if let Some(pid) = pref_opt {
                            w_stream.push(0xF9);
                            w_stream.push(pid);
                        }
                        if is_folded {
                            w_stream.push(0xF8);
                        }
                        emit_vocab_id_bytes(&mut w_stream, vid);
                        if let Some(sid) = suff_opt {
                            w_stream.push(0xFA);
                            w_stream.push(sid);
                        }
                    } else {
                        w_stream.push(0xFB);
                        let mb = myte_rebase_bytes(core_w, unicode_block_base);
                        lits_stream.extend_from_slice(&mb);
                        lits_stream.push(0xFD);
                    }
                }
                if t_idx + 1 == emitted_tok_cnt {
                    w_stream.push(0xE0 + (*sep_b & 7));
                } else if has_join_no_space {
                    if *sep_b != 24u8 {
                        w_stream.push(0xE0 + *sep_b);
                    }
                } else if *sep_b == 24u8 {
                    w_stream.push(0xFD);
                } else if *sep_b != 8u8 {
                    w_stream.push(0xE0 + *sep_b);
                }
            }
        }
        verse_w_lens.push((w_stream.len() - w_before) as u32);
    }

    let prefix_b = prefix_str.as_bytes();
    let mut dict_sample =
        Vec::with_capacity(cant_ids.len().min(4096) + w_stream.len() + lits_stream.len());
    if !cant_ids.is_empty() {
        dict_sample.extend_from_slice(&cant_ids[..cant_ids.len().min(4096)]);
    }
    dict_sample.extend_from_slice(&w_stream);
    dict_sample.extend_from_slice(&lits_stream);

    let mut out = Vec::with_capacity(
        48 + prefix_b.len()
            + v_count * 4
            + special_osis.len()
            + cant_ids.len()
            + cant_gaps.len()
            + cant_stride64_table.len()
            + stride16_table.len()
            + w_stream.len()
            + lits_stream.len(),
    );
    out.extend_from_slice(&PAX_BOOK_MAGIC_V2);
    out.extend_from_slice(&(v_count as u16).to_le_bytes());
    out.push(flags);
    out.extend_from_slice(&book_cum_w_start.to_le_bytes());
    out.push(prefix_b.len() as u8);
    out.extend_from_slice(prefix_b);
    out.extend_from_slice(&ch_col);
    out.extend_from_slice(&v_col);
    out.extend_from_slice(&(special_osis.len() as u16).to_le_bytes());
    out.extend_from_slice(&special_osis);
    if has_cant {
        out.extend_from_slice(&cant_cnt);
        out.extend_from_slice(&(cant_ids.len() as u32).to_le_bytes());
        out.extend_from_slice(&cant_ids);
        out.extend_from_slice(&(cant_gaps.len() as u32).to_le_bytes());
        out.extend_from_slice(&cant_gaps);
        out.extend_from_slice(&cant_stride64_table);
    }
    out.extend_from_slice(&stride16_table);
    out.extend_from_slice(&(w_stream.len() as u32).to_le_bytes());
    out.extend_from_slice(&w_stream);
    out.extend_from_slice(&lits_stream);

    (out, verse_w_lens, dict_sample)
}

/// Adjunta opcionalmente un diccionario crudo `RFC 8878 §5` en una sola entrada contigua de `fsst_symbol_table`.
#[cfg(not(target_arch = "wasm32"))]
pub fn append_raw_zstd_dict_to_symbol_table(
    sym_table: &mut Vec<Vec<u8>>,
    raw_dict_candidate: &[u8],
) -> Vec<u8> {
    let mut clean_dict = raw_dict_candidate;
    if clean_dict.get(0..4) == Some(&[0x37, 0xA4, 0x30, 0xEC]) {
        clean_dict = clean_dict.get(4..).unwrap_or(&[]);
    }
    if !clean_dict.is_empty() {
        let mut entry = Vec::with_capacity(2 + clean_dict.len());
        entry.extend_from_slice(&ZSTD_RAW_DICT_SYM_TAG);
        entry.extend_from_slice(clean_dict);
        sym_table.push(entry);
    }
    extract_zstd_raw_dict(sym_table)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod v2la_12_pax_stride64_tests {
    use super::*;

    #[test]
    fn test_v2la_12_pax_v2_cantillation_stride64_parity() {
        let samples = [
            "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים אֵ֥ת הַשָּׁמַ֖יִם וְאֵ֥ת הָאָֽרֶץ׃",
            "וְהָאָ֗רֶץ הָיְתָ֥ה תֹ֙הוּ֙ וָבֹ֔הוּ וְחֹ֖שֶׁךְ עַל־פְּנֵ֣י תְה֑וֹם׃",
            "וַיֹּ֥אמֶר אֱלֹהִ֖ים יְהִ֣י א֑וֹר וַֽיְהִי־אֽוֹר׃",
        ];
        let verses: Vec<(String, String)> = (0..140usize)
            .map(|i| {
                (
                    format!("PSA.{}.1", i + 1),
                    format!("{} {}", samples[i % samples.len()], samples[(i + 1) % samples.len()]),
                )
            })
            .collect();
        let raw_texts: Vec<String> = verses.iter().map(|(_, t)| t.clone()).collect();
        let (word_to_id, sym_table) = train_global_pax_vocab_and_symbol_table(&raw_texts, 0x0590);
        let (payload, _, _) = pack_pax_book_payload(&verses, &word_to_id, 0x0590, 0);
        assert_ne!(payload[4] & PAX_FLAG_CANT_STRIDE64, 0);
        let bulk = unpack_pax_book_verses(&payload, &sym_table, 0x0590).expect("bulk unpack");
        assert_eq!(bulk.len(), 140);
        for &idx in &[0usize, 63, 64, 65, 127, 128, 139] {
            let single = unpack_pax_single_verse(&payload, 0, idx as u32, &sym_table, 0x0590)
                .expect("single verse unpack");
            assert_eq!(single, bulk[idx], "stride-64 mismatch at index {}", idx);
        }
    }
}
