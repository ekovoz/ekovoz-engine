//! Puente C-ABI WASM de Imprenta en Streaming (`SLICE-EKO-V2G-15`, `D5-V2G = 5B+`, `D7-V2G = 7B+`).
//!
//! Conecta `ekovoz_typeset_worker.wasm` con el kernel puro `streaming_pdf_kernel` sin `mmap`,
//! exponiendo tanto las primitivas de tanda directa como la sesión multi-tanda acotada
//! `StreamingPdfSession` (`wasm_pdf_session_begin` -> `wasm_pdf_session_push_tanda` -> `wasm_pdf_session_finish`)
//! con un único `/FontFile2` por fuente, soporte nativo de Ediciones `15` (`62%/38%`) y `16` (`45 mm` CC0)
//! y techo de memoria $M_{\text{RAM}} \le 8\text{ MiB}$ constante desde `4` hasta `1,200+` páginas.

use crate::edition_render_spec::EditionRenderSpec;
use crate::font_outline_extractor::encode_outline_to_le_f32_bytes;
pub use crate::streaming_pdf_kernel::{
    EditionLayoutMode, StreamingPdfSession, compose_in_memory_tanda_pdf_dual_font_4n,
    compose_in_memory_tanda_pdf_with_edition_mode, compose_in_memory_tanda_pdf_with_paper_code,
    compose_in_memory_tanda_pdf_with_render_spec,
};
use std::sync::Mutex;

static ACTIVE_STREAMING_SESSION: Mutex<Option<StreamingPdfSession>> = Mutex::new(None);

/// Centinela mágico `0x50444653` (`"PDFS"`) del descriptor C-ABI `PdfSessionExportDesc` (`SLICE-EKO-V2H-13`).
pub const PDF_SESSION_DESC_MAGIC: u32 = 0x5044_4653;

/// Descriptor determinista `#[repr(C)]` de exportación multi-tanda WASM (`16` bytes alineados).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PdfSessionExportDesc {
    pub magic: u32,
    pub total_pages: u32,
    pub pdf_len: u32,
    pub peak_ram_bytes: u32,
}

#[inline]
pub(crate) fn is_valid_wasm_out_ptr(out_ptr: *mut u8) -> bool {
    if out_ptr.is_null() {
        return false;
    }
    let addr = out_ptr as usize;
    #[cfg(target_arch = "wasm32")]
    {
        addr >= 4096
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        addr >= 4096
    }
}

/// Export C-ABI WASM (`ekovoz_typeset_worker.wasm`) clásico de 1 fuente.
/// `is_letter` acepta `paper_code` completo (`0=A4, 1=Letter, 2=A3, 3=Folio, 4=B70, bit 0x80=Landscape`).
///
/// # Safety
/// All non-null input pointers and `out_ptr` must match their byte length/capacity parameters and satisfy WASM linear memory bounds.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn typeset_tanda_pdf_in_place(
    font_ptr: *const u8,
    font_len: usize,
    text_ptr: *const u8,
    text_len: usize,
    columns: u8,
    is_letter: u8,
    is_rtl: u8,
    font_tenths_pt: u16,
    max_pages: u8,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    unsafe {
        typeset_tanda_pdf_dual_font_4n_in_place(
            font_ptr,
            font_len,
            core::ptr::null(),
            0,
            text_ptr,
            text_len,
            core::ptr::null(),
            0,
            columns,
            is_letter,
            is_rtl,
            0,
            font_tenths_pt,
            max_pages,
            out_ptr,
            out_cap,
        )
    }
}

/// Export C-ABI WASM unificado con soporte nativo de doble fuente `/F1 + /F2`,
/// texto bilingüe paralelo, código de papel `paper_code` (`0=A4..4=B70`) e imposición `2-up 4N`.
///
/// # Safety
/// `f1_ptr`, `text_ptr`, `out_ptr`, and optional `f2_ptr`/`bridge_ptr` must match their respective lengths/capacities.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn typeset_tanda_pdf_dual_font_4n_in_place(
    f1_ptr: *const u8,
    f1_len: usize,
    f2_ptr: *const u8,
    f2_len: usize,
    text_ptr: *const u8,
    text_len: usize,
    bridge_ptr: *const u8,
    bridge_len: usize,
    columns: u8,
    is_letter: u8,
    is_rtl: u8,
    booklet_4n: u8,
    font_tenths_pt: u16,
    max_pages: u8,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    unsafe {
        typeset_tanda_pdf_edition_mode_in_place(
            f1_ptr,
            f1_len,
            f2_ptr,
            f2_len,
            core::ptr::null(),
            0,
            text_ptr,
            text_len,
            bridge_ptr,
            bridge_len,
            columns,
            is_letter,
            is_rtl,
            booklet_4n,
            font_tenths_pt,
            max_pages,
            0,
            out_ptr,
            out_cap,
        )
    }
}

#[inline]
fn resolve_spec_from_legacy_args(
    columns: u8,
    paper_code: u8,
    font_tenths_pt: u16,
    edition_mode_code: u8,
) -> Option<EditionRenderSpec> {
    if !(1..=16).contains(&edition_mode_code) {
        return None;
    }
    let mut spec = EditionRenderSpec::from_edition_id(edition_mode_code);
    if columns > 0 && edition_mode_code != 15 && edition_mode_code != 16 {
        spec.columns = columns;
    }
    if paper_code > 0 && edition_mode_code != 11 {
        spec.paper_code = paper_code;
    }
    if font_tenths_pt > spec.font_tenths_pt {
        spec.font_tenths_pt = font_tenths_pt;
    }
    Some(spec)
}

/// Export C-ABI extendido con `edition_mode` (`0` = Estándar, `1..=14` = Perfiles tipográficos, `15` = Bilingüe `62%/38%`, `16` = Cuaderno CC0 `45 mm`)
/// y fuente `/F3` Bold para encabezados.
///
/// # Safety
/// `f1_ptr`, `text_ptr`, `out_ptr`, and optional `f2_ptr`/`f3_ptr`/`bridge_ptr` must match their lengths/capacities.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn typeset_tanda_pdf_edition_mode_in_place(
    f1_ptr: *const u8,
    f1_len: usize,
    f2_ptr: *const u8,
    f2_len: usize,
    f3_ptr: *const u8,
    f3_len: usize,
    text_ptr: *const u8,
    text_len: usize,
    bridge_ptr: *const u8,
    bridge_len: usize,
    columns: u8,
    is_letter: u8,
    is_rtl: u8,
    booklet_4n: u8,
    font_tenths_pt: u16,
    max_pages: u8,
    edition_mode_code: u8,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    if f1_ptr.is_null()
        || text_ptr.is_null()
        || !is_valid_wasm_out_ptr(out_ptr)
        || f1_len < 64
        || text_len == 0
        || out_cap == 0
    {
        return 0;
    }
    let f1_bytes = unsafe { core::slice::from_raw_parts(f1_ptr, f1_len) };
    let f2_opt = if !f2_ptr.is_null() && f2_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f2_ptr, f2_len) })
    } else {
        None
    };
    let f3_opt = if !f3_ptr.is_null() && f3_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f3_ptr, f3_len) })
    } else {
        None
    };
    let raw_text = unsafe { core::slice::from_raw_parts(text_ptr, text_len) };
    let Ok(utf8_text) = core::str::from_utf8(raw_text) else {
        return 0;
    };
    let bridge_opt = if !bridge_ptr.is_null() && bridge_len > 0 {
        core::str::from_utf8(unsafe { core::slice::from_raw_parts(bridge_ptr, bridge_len) }).ok()
    } else {
        None
    };
    let pdf_res = if let Some(spec) =
        resolve_spec_from_legacy_args(columns, is_letter, font_tenths_pt, edition_mode_code)
    {
        compose_in_memory_tanda_pdf_with_render_spec(
            f1_bytes,
            f2_opt,
            f3_opt,
            utf8_text,
            bridge_opt,
            spec,
            is_rtl != 0,
            booklet_4n != 0,
            max_pages,
        )
    } else {
        compose_in_memory_tanda_pdf_with_paper_code(
            f1_bytes,
            f2_opt,
            f3_opt,
            utf8_text,
            bridge_opt,
            columns,
            is_letter,
            is_rtl != 0,
            booklet_4n != 0,
            font_tenths_pt,
            max_pages,
            EditionLayoutMode::from_code(edition_mode_code),
        )
    };
    let Ok(pdf) = pdf_res else {
        return 0;
    };
    if pdf.len() > out_cap {
        return 0;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, pdf.len()) };
    dst.copy_from_slice(&pdf);
    pdf.len()
}

/// Export C-ABI soberano (`D3-V2LE`) que recibe el descriptor binario de `16 B` (`EditionRenderSpec`).
///
/// # Safety
/// `f1_ptr`, `text_ptr`, `spec_ptr` (`>= 16` B), `out_ptr`, and optional `f2_ptr`/`f3_ptr`/`bridge_ptr` must be valid for reads/writes.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn typeset_tanda_pdf_spec_in_place(
    f1_ptr: *const u8,
    f1_len: usize,
    f2_ptr: *const u8,
    f2_len: usize,
    f3_ptr: *const u8,
    f3_len: usize,
    text_ptr: *const u8,
    text_len: usize,
    bridge_ptr: *const u8,
    bridge_len: usize,
    spec_ptr: *const u8,
    spec_len: usize,
    is_rtl: u8,
    booklet_4n: u8,
    max_pages: u8,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    if f1_ptr.is_null()
        || text_ptr.is_null()
        || spec_ptr.is_null()
        || spec_len < 16
        || !is_valid_wasm_out_ptr(out_ptr)
        || f1_len < 64
        || text_len == 0
        || out_cap == 0
    {
        return 0;
    }
    let spec_bytes = unsafe { core::slice::from_raw_parts(spec_ptr, spec_len) };
    let Some(spec) = EditionRenderSpec::from_bytes_16(spec_bytes) else {
        return 0;
    };
    let f1_bytes = unsafe { core::slice::from_raw_parts(f1_ptr, f1_len) };
    let f2_opt = if !f2_ptr.is_null() && f2_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f2_ptr, f2_len) })
    } else {
        None
    };
    let f3_opt = if !f3_ptr.is_null() && f3_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f3_ptr, f3_len) })
    } else {
        None
    };
    let raw_text = unsafe { core::slice::from_raw_parts(text_ptr, text_len) };
    let Ok(utf8_text) = core::str::from_utf8(raw_text) else {
        return 0;
    };
    let bridge_opt = if !bridge_ptr.is_null() && bridge_len > 0 {
        core::str::from_utf8(unsafe { core::slice::from_raw_parts(bridge_ptr, bridge_len) }).ok()
    } else {
        None
    };
    let Ok(pdf) = compose_in_memory_tanda_pdf_with_render_spec(
        f1_bytes,
        f2_opt,
        f3_opt,
        utf8_text,
        bridge_opt,
        spec,
        is_rtl != 0,
        booklet_4n != 0,
        max_pages,
    ) else {
        return 0;
    };
    if pdf.len() > out_cap {
        return 0;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, pdf.len()) };
    dst.copy_from_slice(&pdf);
    pdf.len()
}

/// Inicia una sesión de composición PDF multi-tanda en WASM (`1` = éxito, `0` = error).
///
/// # Safety
/// `f1_ptr` and optional `f2_ptr`/`f3_ptr` must be valid for `f1_len`/`f2_len`/`f3_len` readable bytes.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_pdf_session_begin(
    f1_ptr: *const u8,
    f1_len: usize,
    f2_ptr: *const u8,
    f2_len: usize,
    f3_ptr: *const u8,
    f3_len: usize,
    columns: u8,
    is_letter: u8,
    is_rtl: u8,
    booklet_4n: u8,
    font_tenths_pt: u16,
    edition_mode_code: u8,
) -> u32 {
    if f1_ptr.is_null() || f1_len < 64 {
        return 0;
    }
    let f1_bytes = unsafe { core::slice::from_raw_parts(f1_ptr, f1_len) };
    let f2_opt = if !f2_ptr.is_null() && f2_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f2_ptr, f2_len) })
    } else {
        None
    };
    let f3_opt = if !f3_ptr.is_null() && f3_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f3_ptr, f3_len) })
    } else {
        None
    };
    let session_res = if let Some(spec) =
        resolve_spec_from_legacy_args(columns, is_letter, font_tenths_pt, edition_mode_code)
    {
        StreamingPdfSession::begin_with_render_spec(
            f1_bytes,
            f2_opt,
            f3_opt,
            spec,
            is_rtl != 0,
            booklet_4n != 0,
        )
    } else {
        StreamingPdfSession::begin_with_paper_code(
            f1_bytes,
            f2_opt,
            f3_opt,
            columns,
            is_letter,
            is_rtl != 0,
            booklet_4n != 0,
            font_tenths_pt,
            EditionLayoutMode::from_code(edition_mode_code),
        )
    };
    let Ok(session) = session_res else {
        return 0;
    };
    let Ok(mut guard) = ACTIVE_STREAMING_SESSION.lock() else {
        return 0;
    };
    *guard = Some(session);
    1
}

/// Inicia sesión multi-tanda WASM recibiendo el descriptor completo de `16 B` `EditionRenderSpec` (`D3-V2LE`).
///
/// # Safety
/// `f1_ptr`, `spec_ptr` (`>= 16` B), and optional `f2_ptr`/`f3_ptr` must be valid for reads.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_pdf_session_begin_v2(
    f1_ptr: *const u8,
    f1_len: usize,
    f2_ptr: *const u8,
    f2_len: usize,
    f3_ptr: *const u8,
    f3_len: usize,
    spec_ptr: *const u8,
    spec_len: usize,
    is_rtl: u8,
    booklet_4n: u8,
) -> u32 {
    if f1_ptr.is_null() || f1_len < 64 || spec_ptr.is_null() || spec_len < 16 {
        return 0;
    }
    let spec_bytes = unsafe { core::slice::from_raw_parts(spec_ptr, spec_len) };
    let Some(spec) = EditionRenderSpec::from_bytes_16(spec_bytes) else {
        return 0;
    };
    let f1_bytes = unsafe { core::slice::from_raw_parts(f1_ptr, f1_len) };
    let f2_opt = if !f2_ptr.is_null() && f2_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f2_ptr, f2_len) })
    } else {
        None
    };
    let f3_opt = if !f3_ptr.is_null() && f3_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f3_ptr, f3_len) })
    } else {
        None
    };
    let Ok(session) = StreamingPdfSession::begin_with_render_spec(
        f1_bytes,
        f2_opt,
        f3_opt,
        spec,
        is_rtl != 0,
        booklet_4n != 0,
    ) else {
        return 0;
    };
    let Ok(mut guard) = ACTIVE_STREAMING_SESSION.lock() else {
        return 0;
    };
    *guard = Some(session);
    1
}

/// Adjunta la fuente terciaria `/F4` (`EBGaramond-Greek-Biblical.ttf` o `Cardo-Hebrew-Biblical.ttf`)
/// a la sesión streaming activa antes de empujar tandas (`1` = éxito, `0` = error).
///
/// # Safety
/// `f4_ptr` must be valid for `f4_len` readable bytes (`f4_len >= 64`).
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_pdf_session_attach_tertiary_font(
    f4_ptr: *const u8,
    f4_len: usize,
) -> u32 {
    if f4_ptr.is_null() || f4_len < 64 {
        return 0;
    }
    let f4_bytes = unsafe { core::slice::from_raw_parts(f4_ptr, f4_len) };
    let Ok(mut guard) = ACTIVE_STREAMING_SESSION.lock() else {
        return 0;
    };
    let Some(session) = guard.as_mut() else {
        return 0;
    };
    if session.attach_tertiary_font(f4_bytes).is_ok() {
        1
    } else {
        0
    }
}

/// Export C-ABI aditivo tri-script (`D7-V2LF`) con `/F1`, `/F2`, `/F3` y ranura terciaria `/F4`.
///
/// # Safety
/// `f1_ptr`, `text_ptr`, `out_ptr`, and optional `f2_ptr`/`f3_ptr`/`f4_ptr`/`bridge_ptr`/`spec_ptr` must be valid for reads/writes.
#[allow(clippy::too_many_arguments)]
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn typeset_tanda_pdf_triscript_in_place(
    f1_ptr: *const u8,
    f1_len: usize,
    f2_ptr: *const u8,
    f2_len: usize,
    f3_ptr: *const u8,
    f3_len: usize,
    f4_ptr: *const u8,
    f4_len: usize,
    text_ptr: *const u8,
    text_len: usize,
    bridge_ptr: *const u8,
    bridge_len: usize,
    spec_ptr: *const u8,
    spec_len: usize,
    is_rtl: u8,
    booklet_4n: u8,
    max_pages: u8,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    if f1_ptr.is_null()
        || text_ptr.is_null()
        || !is_valid_wasm_out_ptr(out_ptr)
        || f1_len < 64
        || text_len == 0
        || out_cap == 0
    {
        return 0;
    }
    let spec = if !spec_ptr.is_null() && spec_len >= 16 {
        let spec_bytes = unsafe { core::slice::from_raw_parts(spec_ptr, spec_len) };
        EditionRenderSpec::from_bytes_16(spec_bytes).unwrap_or_else(|| EditionRenderSpec::from_edition_id(0))
    } else {
        EditionRenderSpec::from_edition_id(0)
    };
    let f1_bytes = unsafe { core::slice::from_raw_parts(f1_ptr, f1_len) };
    let f2_opt = if !f2_ptr.is_null() && f2_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f2_ptr, f2_len) })
    } else {
        None
    };
    let f3_opt = if !f3_ptr.is_null() && f3_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f3_ptr, f3_len) })
    } else {
        None
    };
    let f4_opt = if !f4_ptr.is_null() && f4_len >= 64 {
        Some(unsafe { core::slice::from_raw_parts(f4_ptr, f4_len) })
    } else {
        None
    };
    let raw_text = unsafe { core::slice::from_raw_parts(text_ptr, text_len) };
    let Ok(utf8_text) = core::str::from_utf8(raw_text) else {
        return 0;
    };
    let bridge_opt = if !bridge_ptr.is_null() && bridge_len > 0 {
        core::str::from_utf8(unsafe { core::slice::from_raw_parts(bridge_ptr, bridge_len) }).ok()
    } else {
        None
    };
    let Ok(pdf) = crate::streaming_pdf_kernel::compose_in_memory_tanda_pdf_triscript(
        f1_bytes,
        f2_opt,
        f3_opt,
        f4_opt,
        utf8_text,
        bridge_opt,
        spec,
        is_rtl != 0,
        booklet_4n != 0,
        max_pages,
    ) else {
        return 0;
    };
    if pdf.len() > out_cap {
        return 0;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, pdf.len()) };
    dst.copy_from_slice(&pdf);
    pdf.len()
}

/// Empuja una tanda completa a la sesión activa retornando el número de páginas emitidas (`0` en error).
///
/// # Safety
/// `text_ptr` and optional `bridge_ptr` must be valid for `text_len` and `bridge_len` readable bytes.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_pdf_session_push_tanda(
    text_ptr: *const u8,
    text_len: usize,
    bridge_ptr: *const u8,
    bridge_len: usize,
    max_pages_this_tanda: usize,
) -> usize {
    if text_ptr.is_null() || text_len == 0 {
        return 0;
    }
    let raw_text = unsafe { core::slice::from_raw_parts(text_ptr, text_len) };
    let Ok(utf8_text) = core::str::from_utf8(raw_text) else {
        return 0;
    };
    let bridge_opt = if !bridge_ptr.is_null() && bridge_len > 0 {
        core::str::from_utf8(unsafe { core::slice::from_raw_parts(bridge_ptr, bridge_len) }).ok()
    } else {
        None
    };
    let Ok(mut guard) = ACTIVE_STREAMING_SESSION.lock() else {
        return 0;
    };
    let Some(session) = guard.as_mut() else {
        return 0;
    };
    session
        .push_tanda(utf8_text, bridge_opt, max_pages_this_tanda)
        .unwrap_or(0)
}

/// Drena el fragmento `/Page + /Contents` de la tanda recién empujada hacia `out_ptr` (`BlobParts[]`),
/// liberando los streams de página del heap WASM (`<= 6 MiB` constantes, `SLICE-EKO-V2I-08`).
///
/// # Safety
/// `out_ptr` must satisfy `is_valid_wasm_out_ptr(out_ptr)` and allow writes of `out_cap` bytes.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_pdf_session_drain_chunk(out_ptr: *mut u8, out_cap: usize) -> usize {
    if !is_valid_wasm_out_ptr(out_ptr) || out_cap == 0 {
        return 0;
    }
    let Ok(mut guard) = ACTIVE_STREAMING_SESSION.lock() else {
        return 0;
    };
    let Some(session) = guard.as_mut() else {
        return 0;
    };
    let Ok(chunk) = session.drain_tanda_pdf_chunk() else {
        return 0;
    };
    if chunk.len() > out_cap {
        return 0;
    }
    if chunk.is_empty() {
        return 0;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, chunk.len()) };
    dst.copy_from_slice(&chunk);
    chunk.len()
}

/// Finaliza una sesión drenada por `BlobParts[]`, escribiendo únicamente la cola final (`obj 1..17` + `xref` + `trailer`)
/// y poblando `PdfSessionExportDesc` (`magic = 0x50444653`).
///
/// # Safety
/// `out_ptr` must be valid for `out_cap` writable bytes; if non-null (`>= 4096`), `desc_ptr` must be valid for writes.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_pdf_session_finish_tail_with_desc(
    desc_ptr: *mut PdfSessionExportDesc,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    if !is_valid_wasm_out_ptr(out_ptr) || out_cap == 0 {
        return 0;
    }
    let Ok(mut guard) = ACTIVE_STREAMING_SESSION.lock() else {
        return 0;
    };
    let Some(session) = guard.take() else {
        return 0;
    };
    let peak_ram = session.peak_working_bytes() as u32;
    let Ok((tail, total_pages)) = session.finish_streamed_tail() else {
        return 0;
    };
    if tail.len() > out_cap {
        return 0;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, tail.len()) };
    dst.copy_from_slice(&tail);
    if !desc_ptr.is_null() && (desc_ptr as usize) >= 4096 {
        unsafe {
            desc_ptr.write(PdfSessionExportDesc {
                magic: PDF_SESSION_DESC_MAGIC,
                total_pages: total_pages as u32,
                pdf_len: tail.len() as u32,
                peak_ram_bytes: peak_ram,
            });
        }
    }
    tail.len()
}

/// Extrae contornos vectoriales simples y compuestos (`nContours === -1` con transformación afín `2×2` + `CFF`)
/// como arreglo `f32` little-endian para el Oráculo `Sauvola` a `300 DPI` (`SLICE-EKO-V2I-13`).
///
/// # Safety
/// `font_ptr` debe apuntar a `font_len` bytes válidos; `out_ptr` debe apuntar a una dirección válida de WASM
/// (`>= 4096`) con al menos `out_cap` bytes escribibles.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_extract_glyph_contours_f32(
    font_ptr: *const u8,
    font_len: usize,
    codepoint: u32,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    if font_ptr.is_null() || font_len < 64 || !is_valid_wasm_out_ptr(out_ptr) || out_cap < 32 {
        return 0;
    }
    let font_bytes = unsafe { core::slice::from_raw_parts(font_ptr, font_len) };
    let Some(encoded) = encode_outline_to_le_f32_bytes(font_bytes, codepoint) else {
        return 0;
    };
    if encoded.len() > out_cap {
        return 0;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, encoded.len()) };
    dst.copy_from_slice(&encoded);
    encoded.len()
}

/// Finaliza la sesión multi-tanda escribiendo el PDF completo con un único `/FontFile2` por fuente.
/// Si `out_ptr` viola la guardia `>= 4096` o `out_cap` es insuficiente, retorna `0`.
///
/// # Safety
/// `out_ptr` debe apuntar a una dirección válida de WASM (`>= 4096`) con al menos `out_cap` bytes escribibles.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_pdf_session_finish(out_ptr: *mut u8, out_cap: usize) -> usize {
    unsafe { wasm_pdf_session_finish_with_desc(core::ptr::null_mut(), out_ptr, out_cap) }
}

/// Finaliza la sesión multi-tanda poblando el descriptor `#[repr(C)]` `PdfSessionExportDesc` (`magic = 0x50444653`, `"PDFS"`).
///
/// # Safety
/// `out_ptr` debe apuntar a una dirección válida de WASM (`>= 4096`) con al menos `out_cap` bytes escribibles, y
/// si `desc_ptr` no es nulo (`>= 4096`), debe estar alineado y ser escribible para `PdfSessionExportDesc`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_pdf_session_finish_with_desc(
    desc_ptr: *mut PdfSessionExportDesc,
    out_ptr: *mut u8,
    out_cap: usize,
) -> usize {
    if !is_valid_wasm_out_ptr(out_ptr) || out_cap == 0 {
        return 0;
    }
    let Ok(mut guard) = ACTIVE_STREAMING_SESSION.lock() else {
        return 0;
    };
    let Some(session) = guard.take() else {
        return 0;
    };
    let peak_ram = session.peak_working_bytes() as u32;
    let Ok(pdf) = session.finish() else {
        return 0;
    };
    if pdf.len() > out_cap {
        return 0;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(out_ptr, pdf.len()) };
    dst.copy_from_slice(&pdf);
    if !desc_ptr.is_null() && (desc_ptr as usize) >= 4096 {
        let total_pages = String::from_utf8_lossy(&pdf)
            .matches("/Type /Page\n")
            .count()
            .max(1) as u32;
        unsafe {
            desc_ptr.write(PdfSessionExportDesc {
                magic: PDF_SESSION_DESC_MAGIC,
                total_pages,
                pdf_len: pdf.len() as u32,
                peak_ram_bytes: peak_ram,
            });
        }
    }
    pdf.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_v2h_c_abi_session_pdfs_magic_and_low_out_ptr_guard() {
        let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/assets/fonts/CharisSIL-Bold-Subset.ttf");
        let font_bytes = std::fs::read(&font_path).expect("bundled CharisSIL font");
        let text = b"GEN 1:1 En el principio creo Dios los cielos y la tierra.";
        let mut out_buf = vec![0u8; 256 * 1024];
        let mut desc = PdfSessionExportDesc {
            magic: 0,
            total_pages: 0,
            pdf_len: 0,
            peak_ram_bytes: 0,
        };

        // Guardia dura contra punteros bajos (ej. handle `1` pasado por error como `out_ptr`)
        let bogus = unsafe { wasm_pdf_session_finish(std::ptr::dangling_mut::<u8>(), 4096) };
        assert_eq!(bogus, 0);

        let started = unsafe {
            wasm_pdf_session_begin(
                font_bytes.as_ptr(),
                font_bytes.len(),
                core::ptr::null(),
                0,
                core::ptr::null(),
                0,
                2,
                0,
                0,
                0,
                95,
                16,
            )
        };
        assert_eq!(started, 1);
        for _ in 0..3 {
            let pages = unsafe {
                wasm_pdf_session_push_tanda(text.as_ptr(), text.len(), core::ptr::null(), 0, 10)
            };
            assert!(pages >= 1);
        }
        let written = unsafe {
            wasm_pdf_session_finish_with_desc(
                &mut desc as *mut PdfSessionExportDesc,
                out_buf.as_mut_ptr(),
                out_buf.len(),
            )
        };
        assert!(written > 256);
        assert_eq!(&out_buf[..8], b"%PDF-1.7");
        assert_eq!(desc.magic, PDF_SESSION_DESC_MAGIC);
        assert_eq!(desc.pdf_len as usize, written);
        let ascii = String::from_utf8_lossy(&out_buf[..written]);
        assert_eq!(ascii.matches("/FontFile2").count(), 1);
        assert_eq!(ascii.matches("\nxref\n").count(), 1);
    }

    #[test]
    fn test_wasm_streamed_drain_chunk_booklet4n_exact_startxref_offset() {
        let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/assets/fonts/CharisSIL-Regular.ttf");
        let font_bytes = std::fs::read(&font_path).expect("bundled CharisSIL font");
        let text = "GEN 1:1 En el principio creo Dios los cielos y la tierra.\nGEN 1:2 Y la tierra estaba desordenada y vacia.";

        let mut out_buf = vec![0u8; 256 * 1024];
        let mut desc = PdfSessionExportDesc {
            magic: 0,
            total_pages: 0,
            pdf_len: 0,
            peak_ram_bytes: 0,
        };
        let started = unsafe {
            wasm_pdf_session_begin(
                font_bytes.as_ptr(),
                font_bytes.len(),
                core::ptr::null(),
                0,
                core::ptr::null(),
                0,
                2,
                0,
                0,
                1, // booklet_4n = true (< 32 págs)
                95,
                0,
            )
        };
        assert_eq!(started, 1);

        let mut full_pdf = Vec::new();
        for _ in 0..3 {
            let p = unsafe {
                wasm_pdf_session_push_tanda(text.as_ptr(), text.len(), core::ptr::null(), 0, 8)
            };
            assert!(p >= 1);
            let n = unsafe { wasm_pdf_session_drain_chunk(out_buf.as_mut_ptr(), out_buf.len()) };
            assert!(
                n >= 4,
                "booklet4n drain chunk must emit >= 4 bytes (header or %4N comment)"
            );
            full_pdf.extend_from_slice(&out_buf[..n]);
        }
        let tail_len = unsafe {
            wasm_pdf_session_finish_tail_with_desc(
                &mut desc as *mut PdfSessionExportDesc,
                out_buf.as_mut_ptr(),
                out_buf.len(),
            )
        };
        assert!(tail_len > 128);
        full_pdf.extend_from_slice(&out_buf[..tail_len]);

        let ascii = String::from_utf8_lossy(&full_pdf);
        let sx_marker = ascii.rfind("startxref\n").expect("startxref marker");
        let after_sx = &ascii[sx_marker + "startxref\n".len()..];
        let sx_offset: usize = after_sx
            .lines()
            .next()
            .expect("offset line")
            .trim()
            .parse()
            .expect("numeric startxref");
        assert_eq!(&full_pdf[sx_offset..sx_offset + 4], b"xref");
    }

    #[test]
    fn test_wasm_paper_code_4_emits_b70_dimensions() {
        let font_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/assets/fonts/CharisSIL-Regular.ttf");
        let font_bytes = std::fs::read(&font_path).expect("bundled CharisSIL font");
        let text = "=== BRAILLE B70 ===\nGEN 1:1 En el principio creó Dios los cielos y la tierra.";
        let mut out_buf = vec![0u8; 256 * 1024];
        let written = unsafe {
            typeset_tanda_pdf_edition_mode_in_place(
                font_bytes.as_ptr(),
                font_bytes.len(),
                core::ptr::null(),
                0,
                font_bytes.as_ptr(),
                font_bytes.len(),
                text.as_ptr(),
                text.len(),
                core::ptr::null(),
                0,
                1,
                4, // paper_code = 4 (B70: 794.00 x 828.00 pt)
                0,
                0,
                95,
                0,
                0,
                out_buf.as_mut_ptr(),
                out_buf.len(),
            )
        };
        assert!(written > 256);
        let ascii = String::from_utf8_lossy(&out_buf[..written]);
        assert!(
            ascii.contains("794.00 828.00") || ascii.contains("794 828"),
            "paper_code=4 must emit B70 MediaBox 794.00 x 828.00"
        );
    }

    #[test]
    fn test_wasm_triscript_f4_attach_and_in_place() {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let f1 = std::fs::read(manifest.join("../../web/assets/fonts/CharisSIL-Regular.ttf"))
            .expect("CharisSIL-Regular.ttf");
        let f2 = std::fs::read(manifest.join("../../web/assets/fonts/Cardo-Hebrew-Biblical.ttf"))
            .expect("Cardo-Hebrew-Biblical.ttf");
        let f4 = std::fs::read(manifest.join("../../web/assets/fonts/EBGaramond-Greek-Biblical.ttf"))
            .expect("EBGaramond-Greek-Biblical.ttf");
        let tri = "GEN 1:1 En el principio ‖ [בְּרֵאשִׁית|H7225] ‖ [Ἐν ἀρχῇ|G0746]".as_bytes();
        let mut out_buf = vec![0u8; 512 * 1024];

        let started = unsafe {
            wasm_pdf_session_begin(
                f1.as_ptr(),
                f1.len(),
                f2.as_ptr(),
                f2.len(),
                core::ptr::null(),
                0,
                1,
                0,
                0,
                0,
                90,
                0,
            )
        };
        assert_eq!(started, 1);
        let attached = unsafe { wasm_pdf_session_attach_tertiary_font(f4.as_ptr(), f4.len()) };
        assert_eq!(attached, 1);
        let pages = unsafe {
            wasm_pdf_session_push_tanda(tri.as_ptr(), tri.len(), core::ptr::null(), 0, 2)
        };
        assert!(pages >= 1);
        let written_sess =
            unsafe { wasm_pdf_session_finish(out_buf.as_mut_ptr(), out_buf.len()) };
        assert!(written_sess > 500);
        let sess_ascii = String::from_utf8_lossy(&out_buf[..written_sess]);
        assert_eq!(sess_ascii.matches("/FontFile2").count(), 3);

        let written_ip = unsafe {
            typeset_tanda_pdf_triscript_in_place(
                f1.as_ptr(),
                f1.len(),
                f2.as_ptr(),
                f2.len(),
                core::ptr::null(),
                0,
                f4.as_ptr(),
                f4.len(),
                tri.as_ptr(),
                tri.len(),
                core::ptr::null(),
                0,
                core::ptr::null(),
                0,
                0,
                0,
                2,
                out_buf.as_mut_ptr(),
                out_buf.len(),
            )
        };
        assert!(written_ip > 500);
        assert_eq!(&out_buf[..8], b"%PDF-1.7");
        let ip_ascii = String::from_utf8_lossy(&out_buf[..written_ip]);
        assert_eq!(ip_ascii.matches("/FontFile2").count(), 3);
    }
}
