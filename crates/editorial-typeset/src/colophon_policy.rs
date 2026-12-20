//! Política dual de colofón y auditor forense `StealthZero` (`SLICE-B01`, `ARB-EKOVOZ-169`, `GOLD-586`).
//!
//! Compartida 1:1 entre `editorial-typeset` (CLI nativo) y `ekovoz-player-wasm` (`typeset-worker`, `wasm32`):
//! - Solo usa `std` + `flate2` (cero `lopdf`).
//! - `PublicShare`: activa una línea limpia de retorno en contraportada para copias públicas/aula.
//! - `StealthZero`: elimina URLs, marcas y metadatos `/Info` identificables; verificada por auditoría
//!   byte-a-byte en texto crudo, hex UTF-16BE `<FEFF...>` y todos los streams `FlateDecode` descomprimidos.

use flate2::read::ZlibDecoder;
use std::io::Read;

pub const STEALTH_FORBIDDEN_MARKERS: [&str; 3] = ["ekovoz", "github.io", "archive.org"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColophonMode {
    #[default]
    PublicShare,
    StealthZero,
}

#[inline]
pub fn colophon_mode_from_flag(stealth_zero: bool) -> ColophonMode {
    if stealth_zero {
        ColophonMode::StealthZero
    } else {
        ColophonMode::PublicShare
    }
}

pub fn contains_ekovoz_brand_marker(raw: &str) -> bool {
    let lower = raw.to_ascii_lowercase();
    STEALTH_FORBIDDEN_MARKERS.iter().any(|m| lower.contains(m))
}

pub fn resolve_felices_colophon(mode: ColophonMode, lang: &str, custom_colophon: &str) -> String {
    match mode {
        ColophonMode::StealthZero => String::new(),
        ColophonMode::PublicShare => {
            let trimmed = custom_colophon.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
            let base = lang
                .split(['-', '_'])
                .next()
                .unwrap_or(lang)
                .to_ascii_lowercase();
            if base == "es" {
                "Copia libre sin anuncios · Imprime gratis en ekovoz.github.io/felices/es/".to_string()
            } else {
                "Free ad-free copy · Print at ekovoz.github.io/felices/".to_string()
            }
        }
    }
}

pub fn resolve_cover_subtitle(mode: ColophonMode, raw_subtitle: &str) -> String {
    let trimmed = raw_subtitle.trim();
    match mode {
        ColophonMode::StealthZero => {
            if contains_ekovoz_brand_marker(trimmed) {
                String::new()
            } else {
                trimmed.to_string()
            }
        }
        ColophonMode::PublicShare => trimmed.to_string(),
    }
}

pub fn resolve_pdf_info_metadata(
    mode: ColophonMode,
    raw_title: &str,
    raw_subject: &str,
) -> (String, String) {
    match mode {
        ColophonMode::StealthZero => ("Document".to_string(), "Notes".to_string()),
        ColophonMode::PublicShare => (raw_title.to_string(), raw_subject.to_string()),
    }
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn scan_text_for_markers(scope: &str, text: &str, violations: &mut Vec<String>) {
    let lower = text.to_ascii_lowercase();
    for marker in STEALTH_FORBIDDEN_MARKERS {
        if lower.contains(marker) {
            violations.push(format!("{scope}: forbidden marker '{marker}'"));
        }
    }
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn scan_utf16be_hex_strings(pdf_bytes: &[u8], violations: &mut Vec<String>) {
    let bom = b"<FEFF";
    let mut offset = 0usize;
    while let Some(rel) = find_bytes(&pdf_bytes[offset..], bom) {
        let start = offset + rel + bom.len();
        let Some(end_rel) = pdf_bytes[start..].iter().position(|&b| b == b'>') else {
            break;
        };
        let hex_slice = &pdf_bytes[start..start + end_rel];
        let mut nibbles = Vec::with_capacity(hex_slice.len());
        for &b in hex_slice {
            if let Some(n) = hex_nibble(b) {
                nibbles.push(n);
            }
        }
        let mut units = Vec::with_capacity(nibbles.len() / 4);
        for chunk in nibbles.chunks_exact(4) {
            let u = ((chunk[0] as u16) << 12)
                | ((chunk[1] as u16) << 8)
                | ((chunk[2] as u16) << 4)
                | (chunk[3] as u16);
            units.push(u);
        }
        let decoded = String::from_utf16_lossy(&units);
        scan_text_for_markers("utf16be_hex", &decoded, violations);
        offset = start + end_rel + 1;
    }
}

fn scan_flate_streams(pdf_bytes: &[u8], violations: &mut Vec<String>) {
    let start_tok = b"stream";
    let end_tok = b"endstream";
    let mut offset = 0usize;
    let mut stream_idx = 0usize;
    while let Some(rel) = find_bytes(&pdf_bytes[offset..], start_tok) {
        let mut body_start = offset + rel + start_tok.len();
        if body_start >= pdf_bytes.len() {
            break;
        }
        if pdf_bytes[body_start] == b'\r' && body_start + 1 < pdf_bytes.len() && pdf_bytes[body_start + 1] == b'\n' {
            body_start += 2;
        } else if pdf_bytes[body_start] == b'\n' {
            body_start += 1;
        } else {
            offset = body_start;
            continue;
        }
        let Some(end_rel) = find_bytes(&pdf_bytes[body_start..], end_tok) else {
            break;
        };
        let mut body_end = body_start + end_rel;
        while body_end > body_start && matches!(pdf_bytes[body_end - 1], b'\n' | b'\r') {
            body_end -= 1;
        }
        let raw_stream = &pdf_bytes[body_start..body_end];
        let mut decoder = ZlibDecoder::new(raw_stream);
        let mut inflated = Vec::new();
        if decoder.read_to_end(&mut inflated).is_ok() && !inflated.is_empty() {
            let as_str = String::from_utf8_lossy(&inflated);
            scan_text_for_markers(&format!("flate_stream[{stream_idx}]"), &as_str, violations);
            scan_utf16be_hex_strings(&inflated, violations);
        }
        stream_idx += 1;
        offset = body_start + end_rel + end_tok.len();
    }
}

/// Auditor forense byte-a-byte para PDFs generados en modo `ColophonMode::StealthZero`.
/// Verifica 0 ocurrencias de `ekovoz`, `github.io` y `archive.org` en:
/// 1) bytes crudos ASCII, 2) cadenas hex UTF-16BE `<FEFF...>`, y 3) streams `FlateDecode` descomprimidos.
pub fn audit_stealth_zero_pdf_bytes(pdf_bytes: &[u8]) -> Result<(), Vec<String>> {
    let mut violations = Vec::new();
    let raw_lossy = String::from_utf8_lossy(pdf_bytes);
    scan_text_for_markers("raw_pdf", &raw_lossy, &mut violations);
    scan_utf16be_hex_strings(pdf_bytes, &mut violations);
    scan_flate_streams(pdf_bytes, &mut violations);
    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;

    #[test]
    fn colophon_policy_public_and_stealth_modes() {
        assert_eq!(colophon_mode_from_flag(false), ColophonMode::PublicShare);
        assert_eq!(colophon_mode_from_flag(true), ColophonMode::StealthZero);

        let pub_es = resolve_felices_colophon(ColophonMode::PublicShare, "es", "");
        assert!(pub_es.contains("ekovoz.github.io/felices/es/"));
        let pub_en = resolve_felices_colophon(ColophonMode::PublicShare, "en", "");
        assert!(pub_en.contains("ekovoz.github.io/felices/"));
        assert!(resolve_felices_colophon(ColophonMode::StealthZero, "es", "ekovoz.github.io").is_empty());
        assert!(resolve_cover_subtitle(ColophonMode::StealthZero, "ekovoz.github.io").is_empty());
        assert_eq!(resolve_cover_subtitle(ColophonMode::StealthZero, "Mateo 5:1–12"), "Mateo 5:1–12");

        let (t, s) = resolve_pdf_info_metadata(ColophonMode::StealthZero, "Ekovoz Felices", "https://ekovoz.github.io");
        assert_eq!((t.as_str(), s.as_str()), ("Document", "Notes"));
    }

    #[test]
    fn audit_detects_raw_utf16be_and_flatedecode_leaks() {
        assert!(audit_stealth_zero_pdf_bytes(b"%PDF-1.7\n<< /Title (Document) >>\n%%EOF").is_ok());

        let utf16_leak = "<FEFF0045006B006F0076006F007A>"; // "Ekovoz"
        let err_u16 = audit_stealth_zero_pdf_bytes(utf16_leak.as_bytes()).unwrap_err();
        assert!(err_u16.iter().any(|m| m.contains("utf16be_hex") && m.contains("ekovoz")));

        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(b"BT (https://archive.org/details/x) Tj ET").unwrap();
        let compressed = enc.finish().unwrap();
        let mut pdf = b"%PDF-1.7\n1 0 obj\n<< /Filter /FlateDecode >>\nstream\n".to_vec();
        pdf.extend_from_slice(&compressed);
        pdf.extend_from_slice(b"\nendstream\nendobj\n%%EOF");
        let err_flate = audit_stealth_zero_pdf_bytes(&pdf).unwrap_err();
        assert!(err_flate.iter().any(|m| m.contains("flate_stream[0]") && m.contains("archive.org")));
    }
}
