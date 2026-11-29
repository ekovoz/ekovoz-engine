//! @req[BIB-V2-14] Decisión 3-A+ (`ARB-EKOVOZ-62/83`): Runtime WASM Real (`< 52 KB` combinado en frío)
//! para `.ekpack` sellado (`RFC 8878 Zstd` `codec_id = 2` vía `ruzstd` `no_std + alloc` + `myte_fsst_core` 1:1 +
//! `stride16_table` $\mathcal{O}(1)$ intra-libro en `wasm32` sub-L2 [mientras `CachelineEf` opera en índices nativos `editorial-core`] +
//! `Frame 67` `RLZ` + `ed25519-compact`) y C-ABI `MSWasm` `(ptr, len)` con `0` `format!()`.
#![cfg_attr(all(target_arch = "wasm32", not(feature = "typeset-worker")), no_std)]

extern crate alloc;

#[cfg(all(target_arch = "wasm32", not(feature = "typeset-worker")))]
use alloc::{string::String, vec::Vec};

#[cfg(all(target_arch = "wasm32", not(feature = "typeset-worker")))]
mod wasm_no_std_rt {
    use core::alloc::{GlobalAlloc, Layout};
    use core::cell::UnsafeCell;

    const NUM_BINS: usize = 20;

    struct WasmArenaState {
        head: usize,
        end: usize,
        free_bins: [usize; NUM_BINS],
    }

    pub struct WasmSmallAlloc(UnsafeCell<WasmArenaState>);
    unsafe impl Sync for WasmSmallAlloc {}

    #[global_allocator]
    static ALLOCATOR: WasmSmallAlloc = WasmSmallAlloc(UnsafeCell::new(WasmArenaState {
        head: 0,
        end: 0,
        free_bins: [0; NUM_BINS],
    }));

    #[inline]
    fn bin_for_layout(layout: Layout) -> Option<(usize, usize)> {
        let req = layout.size().max(layout.align()).max(16);
        let cap = req.next_power_of_two();
        let idx = (cap.trailing_zeros() as usize).saturating_sub(4);
        if idx < NUM_BINS {
            Some((idx, 1usize << (idx + 4)))
        } else {
            None
        }
    }

    unsafe impl GlobalAlloc for WasmSmallAlloc {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let st = unsafe { &mut *self.0.get() };
            let (bin_opt, alloc_size, align) = match bin_for_layout(layout) {
                Some((idx, cap)) => {
                    if let Some(slot) = st.free_bins.get_mut(idx) {
                        let free_head = *slot;
                        if free_head != 0 {
                            *slot = unsafe { *(free_head as *const usize) };
                            return free_head as *mut u8;
                        }
                    }
                    (Some(idx), cap, layout.align().max(8))
                }
                None => (None, layout.size().max(16), layout.align().max(16)),
            };
            let _ = bin_opt;
            if st.head == 0 {
                let cur_pages = core::arch::wasm32::memory_size(0);
                let grown = core::arch::wasm32::memory_grow(0, 4);
                if grown == usize::MAX {
                    return core::ptr::null_mut();
                }
                st.head = cur_pages * 65536;
                st.end = (cur_pages + 4) * 65536;
            }
            let aligned = (st.head + (align - 1)) & !(align - 1);
            let next_head = match aligned.checked_add(alloc_size) {
                Some(v) => v,
                None => return core::ptr::null_mut(),
            };
            if next_head > st.end {
                let needed = next_head - st.end;
                let pages = needed.div_ceil(65536).max(4);
                if core::arch::wasm32::memory_grow(0, pages) == usize::MAX {
                    return core::ptr::null_mut();
                }
                st.end += pages * 65536;
            }
            st.head = next_head;
            aligned as *mut u8
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            if ptr.is_null() {
                return;
            }
            if let Some((idx, _)) = bin_for_layout(layout) {
                let st = unsafe { &mut *self.0.get() };
                if let Some(slot) = st.free_bins.get_mut(idx) {
                    unsafe { *(ptr as *mut usize) = *slot };
                    *slot = ptr as usize;
                }
            }
        }
    }

    #[panic_handler]
    fn panic(_info: &core::panic::PanicInfo) -> ! {
        core::arch::wasm32::unreachable()
    }
}

pub mod ed25519_rfc8032_tiny;
#[path = "../../editorial-core/src/pack/myte_fsst_core.rs"]
pub mod myte_fsst_core;
pub mod zstd_rfc8878_tiny;

#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
#[path = "../../editorial-typeset/src/edition_render_spec.rs"]
pub mod edition_render_spec;
#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
#[path = "../../editorial-typeset/src/font_outline_extractor.rs"]
pub mod font_outline_extractor;
#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
#[path = "../../editorial-typeset/src/imposition.rs"]
pub mod imposition;
#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
#[path = "../../editorial-typeset/src/streaming_pdf_kernel.rs"]
pub mod streaming_pdf_kernel;
#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
#[path = "../../editorial-typeset/src/streaming_pdf_serializer.rs"]
pub mod streaming_pdf_serializer;
#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
#[path = "../../editorial-typeset/src/streaming_pdf_shaping.rs"]
pub mod streaming_pdf_shaping;
#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
pub mod typeset_tanda;
#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
#[path = "../../editorial-typeset/src/uax29_kinsoku_and_knuth_plass.rs"]
pub mod uax29_kinsoku_and_knuth_plass;
#[cfg(any(not(target_arch = "wasm32"), feature = "typeset-worker"))]
pub use typeset_tanda::{
    PDF_SESSION_DESC_MAGIC, PdfSessionExportDesc, typeset_tanda_pdf_dual_font_4n_in_place,
    typeset_tanda_pdf_edition_mode_in_place, typeset_tanda_pdf_in_place,
    typeset_tanda_pdf_spec_in_place, typeset_tanda_pdf_triscript_in_place,
    wasm_extract_glyph_contours_f32, wasm_pdf_session_attach_tertiary_font,
    wasm_pdf_session_begin, wasm_pdf_session_begin_v2, wasm_pdf_session_drain_chunk,
    wasm_pdf_session_finish, wasm_pdf_session_finish_tail_with_desc,
    wasm_pdf_session_finish_with_desc, wasm_pdf_session_push_tanda,
};

pub mod ekpack_frame0_and_raptorq;
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) use ekpack_frame0_and_raptorq::EcoDecoder;
pub(crate) use ekpack_frame0_and_raptorq::unpack_packed_symbol_table;
#[cfg(not(target_arch = "wasm32"))]
pub use ekpack_frame0_and_raptorq::parse_ekpack_frame0_light;
pub use ekpack_frame0_and_raptorq::{
    EKPACK_CODEC_FSST_ZSTD, EKPACK_EV3_FLAG_DEV_TEST, EKPACK_EV3_FLAG_HAS_FRAME67,
    EKPACK_EV3_HEADER_LEN, LightBookEntry, LightFrame0Header, SOVEREIGN_EKPACK_V3_PK_32,
    ZSTD_FRAME_MAGIC, decode_book_frame_verses, decode_ekpack_verse_by_ordinal,
    decode_ekpack_verse_by_ordinal_with_key, decompress_ekpack_frame,
    decompress_ekpack_frame_bounded, decompress_ekpack_frame_with_dict, verify_ed25519_compact_bytes,
};

/// Versión ABI canónica del runtime WASM soberano (`>= 25` requerido por `data_layer.test.mjs`).
#[cfg(any(not(target_arch = "wasm32"), not(feature = "typeset-worker")))]
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn ekovoz_wasm_abi_version() -> u32 {
    29
}

/// Asignador lineal seguro `MSWasm` (`(ptr, len)`, `0` offsets fijos).
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let cap = len.max(64);
    let mut buf = Vec::<u8>::with_capacity(cap);
    let ptr = buf.as_mut_ptr();
    core::mem::forget(buf);
    ptr
}

/// Liberador lineal seguro `MSWasm` (`(ptr, len)`).
///
/// # Safety
/// `ptr` must be null or previously returned by `wasm_alloc(len)`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        let cap = len.max(64);
        let _ = unsafe { Vec::from_raw_parts(ptr, 0, cap) };
    }
}

/// Alias compatible para buffers PCM de audio (`legacy-audio`).
#[cfg(feature = "legacy-audio")]
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn alloc_pcm_buffer(cap: usize) -> *mut u8 {
    wasm_alloc(cap)
}

/// Libera un buffer previamente asignado con `alloc_pcm_buffer`.
///
/// # Safety
/// `ptr` must be null or previously returned by `alloc_pcm_buffer(cap)`.
#[cfg(feature = "legacy-audio")]
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn free_pcm_buffer(ptr: *mut u8, cap: usize) {
    unsafe { wasm_free(ptr, cap) };
}

/// Calcula el CRC-16-CCITT (`0x1021`) sobre `[ptr .. ptr + len)` ($\partial Y / \partial X \ne 0$).
///
/// # Safety
/// `ptr` must point to at least `len` readable bytes when non-null.
#[cfg(feature = "legacy-audio")]
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn verify_audio_frame_crc16_in_place(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() || len == 0 {
        return -1;
    }
    let slice = unsafe { core::slice::from_raw_parts(ptr, len) };
    let mut crc: u16 = 0xFFFF;
    for &b in slice {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    (crc as i32).max(1)
}

#[cfg(feature = "legacy-audio")]
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn compute_prosodic_pause_ms(punct_code: u32, wpm: u32) -> u32 {
    let safe_wpm = wpm.clamp(70, 220);
    let base_beat_ms = (60_000 / safe_wpm).max(180);
    match punct_code {
        1 => (base_beat_ms * 3) / 5,
        2 => (base_beat_ms * 9) / 10,
        3 => (base_beat_ms * 7) / 5,
        _ => base_beat_ms / 3,
    }
}

#[cfg(feature = "legacy-audio")]
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn align_syllable_cursor_ms(
    elapsed_ms: u32,
    total_ms: u32,
    syllable_count: u32,
) -> u32 {
    if total_ms == 0 || syllable_count == 0 {
        return 0;
    }
    let clamped = elapsed_ms.min(total_ms) as u64;
    ((clamped * (syllable_count as u64)) / (total_ms as u64)).min((syllable_count - 1) as u64)
        as u32
}

/// Verifica en memoria lineal una firma `Ed25519` (`RFC 8032`, `ed25519-compact`).
///
/// # Safety
/// `pk_ptr`, `msg_ptr`, and `sig_ptr` must point to `32`, `msg_len`, and `64` readable bytes respectively.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn verify_ed25519_compact_in_place(
    pk_ptr: *const u8,
    msg_ptr: *const u8,
    msg_len: usize,
    sig_ptr: *const u8,
) -> i32 {
    if pk_ptr.is_null() || sig_ptr.is_null() || (msg_len > 0 && msg_ptr.is_null()) {
        return -1;
    }
    let pk = unsafe { core::slice::from_raw_parts(pk_ptr, 32) };
    let msg = if msg_len == 0 {
        &[][..]
    } else {
        unsafe { core::slice::from_raw_parts(msg_ptr, msg_len) }
    };
    let sig = unsafe { core::slice::from_raw_parts(sig_ptr, 64) };
    if verify_ed25519_compact_bytes(pk, msg, sig) {
        1
    } else {
        0
    }
}

unsafe fn write_tsv_verses_to_out(
    verses: &[(String, String)],
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    let mut total_bytes = 0usize;
    for (idx, (osis, txt)) in verses.iter().enumerate() {
        if idx > 0 {
            total_bytes += 1;
        }
        total_bytes += osis.len() + 1 + txt.len();
    }
    if total_bytes > out_cap {
        return -3;
    }
    let mut cursor = 0usize;
    for (idx, (osis, txt)) in verses.iter().enumerate() {
        if idx > 0 {
            unsafe { *out_ptr.add(cursor) = b'\n' };
            cursor += 1;
        }
        let ob = osis.as_bytes();
        unsafe { core::ptr::copy_nonoverlapping(ob.as_ptr(), out_ptr.add(cursor), ob.len()) };
        cursor += ob.len();
        unsafe { *out_ptr.add(cursor) = b'\t' };
        cursor += 1;
        let tb = txt.as_bytes();
        unsafe { core::ptr::copy_nonoverlapping(tb.as_ptr(), out_ptr.add(cursor), tb.len()) };
        cursor += tb.len();
    }
    total_bytes as i32
}

/// Descomprime en memoria lineal cualquier frame `RFC 8878 Zstd` (`Frame 0` o capítulo de `matrix_tier0.ekpack`)
/// usando `ruzstd`. Retorna los bytes escritos en `[out_ptr .. out_ptr + n)` o `-3` si `out_cap` es insuficiente.
///
/// # Safety
/// `frame_ptr` must be valid for `frame_len` readable bytes and `out_ptr` valid for `out_cap` writable bytes.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn decode_ekpack_zstd_frame_in_place(
    frame_ptr: *const u8,
    frame_len: usize,
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    if frame_ptr.is_null() || out_ptr.is_null() || frame_len < 4 || out_cap == 0 {
        return -1;
    }
    let frame = unsafe { core::slice::from_raw_parts(frame_ptr, frame_len) };
    let Ok(decoded) = decompress_ekpack_frame_bounded(
        frame,
        EKPACK_CODEC_FSST_ZSTD,
        &[],
        zstd_rfc8878_tiny::MAX_FONT_OUT_BYTES,
    ) else {
        return -2;
    };
    if decoded.len() > out_cap {
        return -3;
    }
    unsafe { core::ptr::copy_nonoverlapping(decoded.as_ptr(), out_ptr, decoded.len()) };
    decoded.len() as i32
}

/// Decodifica el versículo `verse_ordinal` en $\mathcal{O}(1)$ intra-libro mediante `stride16_table` (en `wasm32` sub-L2;
/// `CachelineEf` aplica en índices nativos `editorial-core`) y escribe `"OSIS\tTEXTO"` en `[out_ptr .. out_ptr + out_cap)`.
///
/// # Safety
/// `pack_ptr` must be valid for `pack_len` readable bytes and `out_ptr` valid for `out_cap` writable bytes.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn decode_ekpack_verse_in_place(
    pack_ptr: *const u8,
    pack_len: usize,
    verse_ordinal: u32,
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    if pack_ptr.is_null() || out_ptr.is_null() || pack_len < 32 || out_cap == 0 {
        return -1;
    }
    let pack = unsafe { core::slice::from_raw_parts(pack_ptr, pack_len) };
    let Ok((osis, text)) = decode_ekpack_verse_by_ordinal(pack, verse_ordinal) else {
        return -2;
    };
    let ob = osis.as_bytes();
    let tb = text.as_bytes();
    let total = ob.len() + 1 + tb.len();
    if total > out_cap {
        return -3;
    }
    unsafe {
        core::ptr::copy_nonoverlapping(ob.as_ptr(), out_ptr, ob.len());
        *out_ptr.add(ob.len()) = b'\t';
        core::ptr::copy_nonoverlapping(tb.as_ptr(), out_ptr.add(ob.len() + 1), tb.len());
    }
    total as i32
}

/// Decodifica un frame individual de libro (`HTTP 206 Range`, `codec_id = 2`) usando `ruzstd` + `myte_fsst_core`
/// y escribe `"OSIS\tTEXTO\n..."` en `[out_ptr .. out_ptr + out_cap)`.
///
/// # Safety
/// `frame_ptr`, optional `sym_ptr`, and `out_ptr` must match `frame_len`, `sym_len`, and `out_cap`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn decode_ekpack_book_frame_in_place(
    frame_ptr: *const u8,
    frame_len: usize,
    codec_id: u32,
    sym_ptr: *const u8,
    sym_len: usize,
    unicode_block_base: u32,
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    if frame_ptr.is_null() || out_ptr.is_null() || frame_len == 0 || out_cap == 0 {
        return -1;
    }
    let frame = unsafe { core::slice::from_raw_parts(frame_ptr, frame_len) };
    let sym_table = if !sym_ptr.is_null() && sym_len >= 2 {
        let sym_raw = unsafe { core::slice::from_raw_parts(sym_ptr, sym_len) };
        unpack_packed_symbol_table(sym_raw)
    } else {
        Vec::new()
    };
    let Ok(verses) =
        decode_book_frame_verses(frame, codec_id as u8, &sym_table, unicode_block_base)
    else {
        return -2;
    };
    unsafe { write_tsv_verses_to_out(&verses, out_ptr, out_cap) }
}

/// Decodifica en WASM un libro (o el corpus entero) de `Frame 67` `RLZ` (`es-1909`) a partir del TSV UTF-8
/// `"OSIS\tTEXTO\n..."` del libro base (`[base_ptr..base_ptr+base_len)`), saltando `first_verse_ord` versos previos.
///
/// # Safety
/// `base_ptr`, `frame67_ptr`, and `out_ptr` must be valid for `base_len`, `frame67_len`, and `out_cap` bytes respectively.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn decode_ekpack_rlz_book_in_place(
    base_ptr: *const u8,
    base_len: usize,
    first_verse_ord: u32,
    frame67_ptr: *const u8,
    frame67_len: usize,
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    if base_ptr.is_null()
        || frame67_ptr.is_null()
        || out_ptr.is_null()
        || base_len == 0
        || frame67_len == 0
        || out_cap == 0
    {
        return -1;
    }
    let base_raw = unsafe { core::slice::from_raw_parts(base_ptr, base_len) };
    let frame67 = unsafe { core::slice::from_raw_parts(frame67_ptr, frame67_len) };
    let Ok(raw) = decompress_ekpack_frame(frame67, EKPACK_CODEC_FSST_ZSTD) else {
        return -2;
    };
    let Some(h12) = raw.get(0..12) else {
        return -2;
    };
    let raw_hdr = u32::from_le_bytes([h12[0], h12[1], h12[2], h12[3]]);
    if (raw_hdr & 0x8000_0000) == 0 {
        return -2;
    }
    let total_count = (raw_hdr & 0x7FFF_FFFF) as usize;
    let ctrl_len = u32::from_le_bytes([h12[4], h12[5], h12[6], h12[7]]) as usize;
    let ops_len = u32::from_le_bytes([h12[8], h12[9], h12[10], h12[11]]) as usize;
    let (Some(ctrl_s), Some(ops_s), Some(lit_s)) = (
        raw.get(12..12 + ctrl_len),
        raw.get(12 + ctrl_len..12 + ctrl_len + ops_len),
        raw.get(12 + ctrl_len + ops_len..),
    ) else {
        return -2;
    };
    let mut c_pos = 0usize;
    let mut o_pos = 0usize;
    let mut l_pos = 0usize;
    let start_ord = first_verse_ord as usize;
    let mut b_line_pos = 0usize;
    let mut out_buf: Vec<u8> = Vec::with_capacity(base_raw.len() + 64);

    for ord in 0..total_count {
        let b_pair: Option<(&[u8], &[u8])> = if ord >= start_ord {
            let Some(rem) = base_raw.get(b_line_pos..) else {
                break;
            };
            if rem.is_empty() {
                break;
            }
            let l_len = rem.iter().position(|&b| b == b'\n').unwrap_or(rem.len());
            b_line_pos += l_len + 1;
            let Some(line_b) = rem.get(..l_len) else {
                return -2;
            };
            let Some(tab_pos) = line_b.iter().position(|&b| b == b'\t') else {
                return -2;
            };
            match (line_b.get(..tab_pos), line_b.get(tab_pos + 1..)) {
                (Some(ob), Some(tb)) => Some((ob, tb)),
                _ => return -2,
            }
        } else {
            None
        };

        let Some(&ctag) = ctrl_s.get(c_pos) else {
            return -2;
        };
        c_pos += 1;
        let (explicit_osis, op_count) = match ctag {
            0x00 => (None, 0usize),
            0x01..=0xFD => (None, ctag as usize),
            0xFE => {
                let Some(oc2) = ctrl_s.get(c_pos..c_pos + 2) else {
                    return -2;
                };
                c_pos += 2;
                (None, u16::from_le_bytes([oc2[0], oc2[1]]) as usize)
            }
            0xFF => {
                let Some(&olen_u8) = ctrl_s.get(c_pos) else {
                    return -2;
                };
                let olen = olen_u8 as usize;
                c_pos += 1;
                let ob = if olen > 0 {
                    let Some(s) = ctrl_s.get(c_pos..c_pos + olen) else {
                        return -2;
                    };
                    c_pos += olen;
                    Some(s)
                } else {
                    None
                };
                let Some(oc2) = ctrl_s.get(c_pos..c_pos + 2) else {
                    return -2;
                };
                c_pos += 2;
                (ob, u16::from_le_bytes([oc2[0], oc2[1]]) as usize)
            }
        };

        let Some((base_osis, b_bytes)) = b_pair else {
            for _ in 0..op_count {
                let Some(&tag) = ops_s.get(o_pos) else {
                    return -2;
                };
                o_pos += 1;
                match tag {
                    0x00..=0x3F => l_pos += tag as usize,
                    0x40 => {
                        let Some(ll2) = ops_s.get(o_pos..o_pos + 2) else {
                            return -2;
                        };
                        o_pos += 2;
                        l_pos += u16::from_le_bytes([ll2[0], ll2[1]]) as usize;
                    }
                    0x41..=0xBF => {}
                    0xC0..=0xFE => o_pos += 1,
                    0xFF => o_pos += 4,
                }
            }
            continue;
        };

        if !out_buf.is_empty() {
            out_buf.push(b'\n');
        }
        out_buf.extend_from_slice(explicit_osis.unwrap_or(base_osis));
        out_buf.push(b'\t');
        if op_count == 0 {
            out_buf.extend_from_slice(b_bytes);
            continue;
        }
        let mut b_cursor = 0usize;
        for _ in 0..op_count {
            let Some(&tag) = ops_s.get(o_pos) else {
                return -2;
            };
            o_pos += 1;
            if tag <= 0x40 {
                let len = if tag == 0x40 {
                    let Some(ll2) = ops_s.get(o_pos..o_pos + 2) else {
                        return -2;
                    };
                    o_pos += 2;
                    u16::from_le_bytes([ll2[0], ll2[1]]) as usize
                } else {
                    tag as usize
                };
                let Some(lit) = lit_s.get(l_pos..l_pos + len) else {
                    return -2;
                };
                l_pos += len;
                out_buf.extend_from_slice(lit);
            } else {
                let (off, len) = if tag <= 0x7F {
                    (b_cursor, ((tag - 0x41) as usize) + 5)
                } else if tag <= 0xBF {
                    let o = b_cursor + ((tag & 0x3F) as usize);
                    let Some(rem_len) = b_bytes.len().checked_sub(o) else {
                        return -2;
                    };
                    (o, rem_len)
                } else if tag <= 0xFE {
                    let o = b_cursor + ((tag - 0xC0) as usize);
                    let Some(&lb) = ops_s.get(o_pos) else {
                        return -2;
                    };
                    o_pos += 1;
                    (o, (lb as usize) + 5)
                } else {
                    let Some(c4) = ops_s.get(o_pos..o_pos + 4) else {
                        return -2;
                    };
                    o_pos += 4;
                    (
                        u16::from_le_bytes([c4[0], c4[1]]) as usize,
                        u16::from_le_bytes([c4[2], c4[3]]) as usize,
                    )
                };
                let Some(sub) = b_bytes.get(off..off + len) else {
                    return -2;
                };
                b_cursor = off + len;
                out_buf.extend_from_slice(sub);
            }
        }
    }
    if out_buf.len() > out_cap {
        return -3;
    }
    unsafe { core::ptr::copy_nonoverlapping(out_buf.as_ptr(), out_ptr, out_buf.len()) };
    out_buf.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use raptorq::{Encoder, ObjectTransmissionInformation};

    #[test]
    fn test_real_raptorq_decoder_in_player_wasm() {
        let symbol_size = 128u16;
        let total_symbols = 8usize;
        let original: Vec<u8> = (0..(total_symbols * symbol_size as usize))
            .map(|i| (i & 0xFF) as u8)
            .collect();
        let config =
            ObjectTransmissionInformation::with_defaults(original.len() as u64, symbol_size);
        let encoder = Encoder::new(&original, config);
        let packets = encoder.get_encoded_packets(4);

        let mut eco = EcoDecoder::new(total_symbols);
        let mut done = false;
        for pkt in packets {
            let bytes = pkt.serialize();
            if eco.decodificar_fragmento(&bytes) {
                done = true;
                break;
            }
        }
        assert!(done);
        assert!(eco.progreso() > 0.0);
    }

    #[test]
    fn test_round11_eco_decoder_returns_reconstructed_bytes_only_when_decoded() {
        let symbol_size = 128u16;
        let total_symbols = 6usize;
        let mut eco_fake = EcoDecoder::new(total_symbols);
        for _ in 0..10 {
            assert!(!eco_fake.decodificar_fragmento(&[1, 2, 3, 4]));
            assert!(eco_fake.obtener_bytes_reconstruidos().is_none());
        }

        let original: Vec<u8> = (0..(total_symbols * symbol_size as usize))
            .map(|i| ((i * 7 + 3) & 0xFF) as u8)
            .collect();
        let config =
            ObjectTransmissionInformation::with_defaults(original.len() as u64, symbol_size);
        let encoder = Encoder::new(&original, config);
        let mut eco_real = EcoDecoder::new(total_symbols);
        for pkt in encoder.get_encoded_packets(4) {
            if eco_real.decodificar_fragmento(&pkt.serialize()) {
                break;
            }
        }
        let recovered = eco_real
            .obtener_bytes_reconstruidos()
            .expect("Must return reconstructed bytes after RaptorQ decoding");
        assert_eq!(recovered, original);
    }

    #[cfg(feature = "legacy-audio")]
    #[test]
    fn test_linear_memory_c_abi_player_crc16_and_prosody() {
        let ptr = wasm_alloc(128);
        assert!(!ptr.is_null());
        unsafe { wasm_free(ptr, 128) };

        let pcm_a = b"OPUS_FRAME_GEN_1_1_ALPHA";
        let pcm_b = b"OPUS_FRAME_GEN_1_1_BETA!";
        let crc_a = unsafe { verify_audio_frame_crc16_in_place(pcm_a.as_ptr(), pcm_a.len()) };
        let crc_b = unsafe { verify_audio_frame_crc16_in_place(pcm_b.as_ptr(), pcm_b.len()) };
        assert!(crc_a > 0 && crc_b > 0);
        assert_ne!(crc_a, crc_b);
        assert!(compute_prosodic_pause_ms(3, 120) > compute_prosodic_pause_ms(1, 120));
        assert_eq!(align_syllable_cursor_ms(500, 1000, 10), 5);
    }

    #[test]
    fn test_d1_r33_eco_decoder_pack_bounds_unicode_rebase_and_preview() {
        let pack_he = EcoDecoder::from_pack_bytes(b"\x28\xB5\x2F\xFDECO1:he:GEN.1.1");
        assert_eq!(pack_he.verse_count(), 31_102);
        assert_eq!(pack_he.unicode_block_base(), 0x0590);
        assert!(pack_he.verify_crc32());
        let bounds = pack_he.get_verse_bounds(0);
        assert_eq!(bounds.len(), 2);
        let preview = pack_he.decode_verse_preview(0);
        assert!(preview.contains("0x0590") && preview.contains("31102"));
        assert!(
            !preview.contains("ECO_VERSE[ord="),
            "DEB-V2-15a stub must not remain"
        );
    }

    #[test]
    fn test_differential_zstd_rfc8878_tiny_and_ed25519_rfc8032_tiny_parity() {
        use ed25519_compact::{KeyPair, Seed};
        use ruzstd::decoding::{BlockDecodingStrategy, FrameDecoder};

        let mut sha = crate::ed25519_rfc8032_tiny::Sha512State::new();
        sha.update(b"abc");
        let digest = sha.finalize();
        assert_eq!(
            &digest[..8],
            &[0xdd, 0xaf, 0x35, 0xa1, 0x93, 0x61, 0x7a, 0xba],
            "FIPS 180-4 SHA-512('abc') vector mismatch"
        );

        let kp = KeyPair::from_seed(Seed::new([0x42u8; 32]));
        let msg = b"EKOVOZ_EKPACK_V1:es:differential_rfc8032_parity";
        let sig = kp.sk.sign(msg, None);
        assert!(verify_ed25519_compact_bytes(
            kp.pk.as_slice(),
            msg,
            sig.as_slice()
        ));
        let mut forged = *sig;
        forged[12] ^= 0x01;
        assert!(!verify_ed25519_compact_bytes(
            kp.pk.as_slice(),
            msg,
            &forged
        ));
        assert!(!verify_ed25519_compact_bytes(
            &[0u8; 32],
            msg,
            sig.as_slice()
        ));

        let spans = vec![editorial_core::usfm_normalizer::VerseSpan {
            book_usfm: "GEN".to_string(),
            chapter: 1,
            verse_start: 1,
            verse_end: 1,
            text: "En el principio creo Dios los cielos y la tierra. ".repeat(18),
            style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            footnote_glosses: Vec::new(),
        }];
        let ekpack =
            editorial_core::pack::EkpackSeekableContainer::build_canonical_zstd_bytes_with_policy(
                "es",
                &spans,
                None,
                editorial_core::signature::SigningKeyPolicy::EphemeralDevOnly,
            )
            .expect("Zstd-19 ekpack build must succeed");
        let dev_pk = editorial_core::signature::ephemeral_dev_public_key_bytes();
        let (_pre, hdr) =
            editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_with_policy(
                &ekpack,
                editorial_core::pack::EkpackVerificationPolicy::DevTestWithKey(dev_pk),
            )
            .expect("valid header");
        assert!(
            editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_ed25519(&ekpack)
                .is_err(),
            "Production strict verifier must reject EV3 dev-test signature"
        );
        let b0 = &hdr.books[0];
        let compressed = &ekpack[(b0.frame_byte_offset as usize)
            ..((b0.frame_byte_offset + b0.frame_byte_len) as usize)];

        let mut ruz_slice: &[u8] = compressed;
        let mut ruz = FrameDecoder::new();
        ruz.init(&mut ruz_slice).expect("ruzstd init");
        while !ruz.is_finished() {
            ruz.decode_blocks(&mut ruz_slice, BlockDecodingStrategy::All)
                .expect("ruzstd decode");
        }
        let ruz_out = ruz.collect().unwrap_or_default();
        let tiny_out =
            decompress_ekpack_frame(compressed, EKPACK_CODEC_FSST_ZSTD).expect("tiny zstd decode");
        assert_eq!(tiny_out, ruz_out);
        assert!(!tiny_out.is_empty());

        // Cota RFC 9659 / RLE Zstd anti-OOM (DEBRIS-V2LE-02): RLE block > max_out_bytes debe fallar cerrado
        let mut rle_bomb = Vec::new();
        rle_bomb.extend_from_slice(&0xFD2F_B528u32.to_le_bytes());
        rle_bomb.push(0x20); // single_segment=1, fcs=1B? no, fcs_flag=0 => 1 byte FCS; better single_segment=0 no fcs (0x20 wrong) -> use 0x00 with window=1024 + last RLE block
        rle_bomb.clear();
        rle_bomb.extend_from_slice(&0xFD2F_B528u32.to_le_bytes());
        rle_bomb.push(0x00); // !single_segment, no fcs, no checksum, no dict
        rle_bomb.push(0x00); // Window_Descriptor 1 KiB
        let bomb_block_size: u32 = 32_768; // 32 KiB RLE output from 4 compressed bytes
        let bh: u32 = 1 | (1 << 1) | (bomb_block_size << 3);
        rle_bomb.push((bh & 0xFF) as u8);
        rle_bomb.push(((bh >> 8) & 0xFF) as u8);
        rle_bomb.push(((bh >> 16) & 0xFF) as u8);
        rle_bomb.push(b'A');
        assert!(
            zstd_rfc8878_tiny::decode_zstd_rfc8878_frame_with_dict_bounded(&rle_bomb, &[], 4096)
                .is_err(),
            "RLE Zstd bomb exceeding max_out_bytes MUST be rejected before resize"
        );
        let ok_bounded =
            zstd_rfc8878_tiny::decode_zstd_rfc8878_frame_with_dict_bounded(&rle_bomb, &[], 65_536)
                .expect("Valid bounded RLE frame under limit must decode");
        assert_eq!(ok_bounded.len(), 32_768);

        // Pre-Zstd EV3 checks in ekpack_frame0_and_raptorq (unicode_block_base + sym_zstd_len == 0 tamper)
        let mut tampered_ubase = ekpack.clone();
        tampered_ubase[32 + 22] ^= 0x01;
        assert!(
            decode_ekpack_verse_by_ordinal_with_key(&tampered_ubase, 0, &dev_pk, true).is_err(),
            "EV3 pre-Zstd verifier must reject tampered unicode_block_base"
        );
        assert!(
            decode_ekpack_verse_by_ordinal(&ekpack, 0).is_err(),
            "Production EV3 verifier must reject EV3 dev-signed pack"
        );
    }
}
