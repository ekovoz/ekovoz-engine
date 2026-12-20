//! Puente C-ABI WASM para compilar *Los Felices* (`SLICE-FEL229A-04`, `ARB-EKOVOZ-165`).
//!
//! Usa un único payload binario compacto `EKFL` (`little-endian`) evitando deserialización JSON en `wasm32`,
//! delegando 100% en `felices_plate_pdf::compose_felices_pdf` (`StreamingPdfSession` + `/DCTDecode` + auto-fit).

use crate::felices_plate_pdf::{
    FelicesPdfRequest, FelicesPlateInput, FelicesPlateMask, compose_felices_pdf,
};
use crate::typeset_tanda::{PDF_SESSION_DESC_MAGIC, PdfSessionExportDesc, is_valid_wasm_out_ptr};
use std::sync::Mutex;

const FELICES_PAYLOAD_MAGIC: &[u8; 4] = b"EKFL";
static LAST_FELICES_ERROR: Mutex<String> = Mutex::new(String::new());

fn set_last_error(msg: impl Into<String>) {
    if let Ok(mut g) = LAST_FELICES_ERROR.lock() {
        *g = msg.into();
    }
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn read_u8(&mut self) -> Result<u8, &'static str> {
        if self.pos >= self.buf.len() {
            return Err("unexpected_eof_u8");
        }
        let v = self.buf[self.pos];
        self.pos += 1;
        Ok(v)
    }

    fn read_u16(&mut self) -> Result<u16, &'static str> {
        if self.pos + 2 > self.buf.len() {
            return Err("unexpected_eof_u16");
        }
        let v = u16::from_le_bytes([self.buf[self.pos], self.buf[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }

    fn read_u32(&mut self) -> Result<u32, &'static str> {
        if self.pos + 4 > self.buf.len() {
            return Err("unexpected_eof_u32");
        }
        let v = u32::from_le_bytes([
            self.buf[self.pos],
            self.buf[self.pos + 1],
            self.buf[self.pos + 2],
            self.buf[self.pos + 3],
        ]);
        self.pos += 4;
        Ok(v)
    }

    fn read_bytes(&mut self) -> Result<&'a [u8], &'static str> {
        let n = self.read_u32()? as usize;
        if self.pos + n > self.buf.len() {
            return Err("unexpected_eof_bytes");
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn read_string(&mut self) -> Result<String, &'static str> {
        let n = self.read_u16()? as usize;
        if self.pos + n > self.buf.len() {
            return Err("unexpected_eof_str");
        }
        let s = std::str::from_utf8(&self.buf[self.pos..self.pos + n])
            .map_err(|_| "invalid_utf8")?
            .to_string();
        self.pos += n;
        Ok(s)
    }
}

pub fn decode_felices_payload(
    payload: &[u8],
    font_bytes: &[u8],
) -> Result<FelicesPdfRequest, String> {
    if payload.len() < 12 || &payload[0..4] != FELICES_PAYLOAD_MAGIC {
        return Err("invalid_ekfl_magic".to_string());
    }
    let mut cur = Cursor::new(&payload[4..]);
    let paper_code = cur.read_u8()?;
    let flags = cur.read_u8()?;
    let is_booklet = (flags & 0x01) != 0;
    let is_rtl = (flags & 0x02) != 0;
    let is_nastaliq = (flags & 0x04) != 0;
    let is_cursive = (flags & 0x08) != 0;
    let is_stealth_zero = (flags & 0x10) != 0;
    let plate_count = cur.read_u16()? as usize;
    if plate_count == 0 || plate_count > 64 {
        return Err("invalid_plate_count".to_string());
    }
    let lang = cur.read_string()?;
    let ui_locale = cur.read_string()?;
    let cover_title = cur.read_string()?;
    let cover_subtitle = cur.read_string()?;
    let colophon_text = cur.read_string()?;

    let mut plates = Vec::with_capacity(plate_count);
    for _ in 0..plate_count {
        let plate_id = cur.read_string()?;
        let text = cur.read_string()?;
        let reference = cur.read_string()?;
        let paired_raw = cur.read_u8()?;
        let paired_b_index = if paired_raw == 0xFF {
            None
        } else {
            Some(paired_raw as usize)
        };
        let has_mask = cur.read_u8()? != 0;
        let mask = if has_mask {
            let x = cur.read_u16()? as f64;
            let y = cur.read_u16()? as f64;
            let width = cur.read_u16()? as f64;
            let height = cur.read_u16()? as f64;
            let align_code = cur.read_u8()?;
            let align = match align_code {
                1 => "left".to_string(),
                2 => "right".to_string(),
                _ => "center".to_string(),
            };
            let font_size = (cur.read_u16()? as f64) / 10.0;
            Some(FelicesPlateMask {
                x,
                y,
                width,
                height,
                align,
                font_size,
            })
        } else {
            None
        };
        let jpeg_bytes = cur.read_bytes()?.to_vec();
        plates.push(FelicesPlateInput {
            plate_id,
            jpeg_bytes,
            text,
            reference,
            mask,
            paired_b_index,
        });
    }

    let secondary_font_bytes = if cur.pos + 4 <= cur.buf.len() {
        let f2_slice = cur.read_bytes()?;
        if f2_slice.len() >= 64 {
            Some(f2_slice.to_vec())
        } else {
            None
        }
    } else {
        None
    };

    Ok(FelicesPdfRequest {
        lang,
        ui_locale,
        paper_code,
        is_booklet,
        is_rtl,
        is_nastaliq,
        is_cursive,
        cover_title,
        cover_subtitle,
        colophon_text,
        colophon_mode: crate::colophon_policy::colophon_mode_from_flag(is_stealth_zero),
        primary_font_bytes: font_bytes.to_vec(),
        secondary_font_bytes,
        plates,
    })
}

/// Retorna la longitud del último error en `wasm_compose_felices_pdf` y lo copia en `out_ptr`.
///
/// # Safety
/// `out_ptr` must be valid for `out_cap` writable bytes if non-null.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_felices_last_error(out_ptr: *mut u8, out_cap: usize) -> usize {
    let msg = LAST_FELICES_ERROR
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    let bytes = msg.as_bytes();
    if !out_ptr.is_null() && out_cap > 0 {
        let n = bytes.len().min(out_cap);
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), out_ptr, n);
        }
    }
    bytes.len()
}

/// Compila *Los Felices* (Hojas sueltas o Cuadernillo 2-up) desde payload binario `EKFL`.
/// Si el PDF excede `out_cap`, retorna la longitud total requerida sin escribir fuera de rango.
///
/// # Safety
/// All pointers must be valid for their declared byte lengths/capacities in linear memory.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_compose_felices_pdf(
    font_ptr: *const u8,
    font_len: usize,
    payload_ptr: *const u8,
    payload_len: usize,
    out_ptr: *mut u8,
    out_cap: usize,
    desc_out_ptr: *mut PdfSessionExportDesc,
) -> usize {
    set_last_error("");
    if font_ptr.is_null() || font_len < 64 || payload_ptr.is_null() || payload_len < 12 {
        set_last_error("invalid_null_or_short_input");
        return 0;
    }
    let font_slice = unsafe { core::slice::from_raw_parts(font_ptr, font_len) };
    let payload_slice = unsafe { core::slice::from_raw_parts(payload_ptr, payload_len) };
    let req = match decode_felices_payload(payload_slice, font_slice) {
        Ok(r) => r,
        Err(e) => {
            set_last_error(format!("decode_err:{e}"));
            return 0;
        }
    };
    let out = match compose_felices_pdf(&req) {
        Ok(o) => o,
        Err(e) => {
            set_last_error(format!("compose_err:{e}"));
            return 0;
        }
    };
    let needed = out.pdf_bytes.len();
    if !desc_out_ptr.is_null() {
        unsafe {
            *desc_out_ptr = PdfSessionExportDesc {
                magic: PDF_SESSION_DESC_MAGIC,
                total_pages: out.physical_pages as u32,
                pdf_len: needed as u32,
                peak_ram_bytes: needed as u32,
            };
        }
    }
    if is_valid_wasm_out_ptr(out_ptr) && out_cap >= needed {
        unsafe {
            core::ptr::copy_nonoverlapping(out.pdf_bytes.as_ptr(), out_ptr, needed);
        }
    }
    needed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_ekfl_payload_and_compose_wasm_bridge() {
        let font = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../web/assets/fonts/CharisSIL-Regular.ttf"),
        )
        .expect("font");
        let jpg: Vec<u8> = vec![
            0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x0D, 0xB5, 0x09, 0xB0, 0x01, 0x01, 0x11,
            0x00, 0xFF, 0xD9,
        ];
        let mut p = Vec::new();
        p.extend_from_slice(b"EKFL");
        p.push(0); // A4
        p.push(0); // flags: sheets LTR
        p.extend_from_slice(&2u16.to_le_bytes());
        for s in ["es", "es", "Mateo 5:1-12", "Los Felices", "ekovoz.github.io"] {
            let b = s.as_bytes();
            p.extend_from_slice(&(b.len() as u16).to_le_bytes());
            p.extend_from_slice(b);
        }
        for i in 0..2u8 {
            let pid = format!("{:04}", i + 1);
            let txt = if i == 1 { "Felices los pobres de espiritu" } else { "" };
            let rf = if i == 1 { "5:3" } else { "" };
            for s in [pid.as_str(), txt, rf] {
                let b = s.as_bytes();
                p.extend_from_slice(&(b.len() as u16).to_le_bytes());
                p.extend_from_slice(b);
            }
            p.push(0xFF); // paired_b_index none
            if i == 1 {
                p.push(1);
                p.extend_from_slice(&300u16.to_le_bytes());
                p.extend_from_slice(&1550u16.to_le_bytes());
                p.extend_from_slice(&1880u16.to_le_bytes());
                p.extend_from_slice(&300u16.to_le_bytes());
                p.push(0); // center
                p.extend_from_slice(&170u16.to_le_bytes()); // 17.0
                p.extend_from_slice(&(jpg.len() as u32).to_le_bytes());
                p.extend_from_slice(&jpg);
            } else {
                p.push(0);
                p.extend_from_slice(&0u32.to_le_bytes());
            }
        }
        let mut out_buf = vec![0u8; 256 * 1024];
        let mut desc = PdfSessionExportDesc {
            magic: 0,
            total_pages: 0,
            pdf_len: 0,
            peak_ram_bytes: 0,
        };
        let written = unsafe {
            wasm_compose_felices_pdf(
                font.as_ptr(),
                font.len(),
                p.as_ptr(),
                p.len(),
                out_buf.as_mut_ptr(),
                out_buf.len(),
                &mut desc,
            )
        };
        assert!(written > 200);
        assert_eq!(desc.magic, PDF_SESSION_DESC_MAGIC);
        assert_eq!(desc.total_pages, 28);
        assert!(out_buf[..written].starts_with(b"%PDF-1.7"));
    }

    #[test]
    fn test_decode_ekfl_stealth_zero_flag_bit_0x10() {
        let mut p = Vec::new();
        p.extend_from_slice(b"EKFL");
        p.push(0); // A4
        p.push(0x10); // flags: StealthZero
        p.extend_from_slice(&1u16.to_le_bytes());
        for s in ["es", "es", "Mateo 5", "ekovoz.github.io", "ekovoz.github.io"] {
            let b = s.as_bytes();
            p.extend_from_slice(&(b.len() as u16).to_le_bytes());
            p.extend_from_slice(b);
        }
        for s in ["0001", "", ""] {
            let b = s.as_bytes();
            p.extend_from_slice(&(b.len() as u16).to_le_bytes());
            p.extend_from_slice(b);
        }
        p.push(0xFF); // paired_b_index
        p.push(0); // no mask
        p.extend_from_slice(&0u32.to_le_bytes()); // no jpeg
        let req = decode_felices_payload(&p, &vec![0u8; 64]).expect("decode stealth");
        assert_eq!(req.colophon_mode, crate::colophon_policy::ColophonMode::StealthZero);
        let mut p_pub = p.clone();
        p_pub[5] = 0x00;
        let req_pub = decode_felices_payload(&p_pub, &vec![0u8; 64]).expect("decode public");
        assert_eq!(req_pub.colophon_mode, crate::colophon_policy::ColophonMode::PublicShare);
    }
}
