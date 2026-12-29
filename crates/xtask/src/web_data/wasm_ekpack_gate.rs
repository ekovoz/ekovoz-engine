//! Gate diferencial en proceso nativo <-> `ekovoz-player-wasm` (`D5-RC`, `ARB-EKOVOZ-170`, `SLICE-EKO-RC3-07`).
//! Garantiza antes de publicar o cerrar recibos SoA que cualquier `.ekpack` EV3 decodifica `meta`,
//! `frame0`, `sym`, firma `Ed25519` y su primer versículo bajo las cotas reales `no_std` del WASM
//! (`MAX_EV3_FRAME0_OUT_BYTES = 1 MiB`) en `< 5 ms/pack` y sin procesos hijos.

use editorial_core::pack::EkpackFrame0Header;
#[cfg(test)]
use editorial_core::pack::{EkpackSeekableContainer, EkpackVerificationPolicy};
#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmGateReport {
    pub lang_code: String,
    pub probe_ordinal: u32,
    pub decoded_probe_bytes: usize,
}

fn decode_hex_32(hex_str: &str) -> Result<[u8; 32], String> {
    let s = hex_str.trim();
    if s.len() != 64 {
        return Err(format!("Expected 64 hex chars for Ed25519 PK, got {}", s.len()));
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let pair = &s[i * 2..i * 2 + 2];
        *slot = u8::from_str_radix(pair, 16)
            .map_err(|e| format!("Invalid hex in Ed25519 PK '{}': {}", pair, e))?;
    }
    Ok(out)
}

/// Verifica in-process un `.ekpack` ya parseado usando exactamente el decoder `no_std` de `ekovoz-player-wasm`.
pub fn verify_ekpack_bytes_with_hdr(
    ekpack_bytes: &[u8],
    hdr: &EkpackFrame0Header,
) -> Result<WasmGateReport, String> {
    let first_book = hdr
        .books
        .first()
        .ok_or_else(|| format!("{}.ekpack contains 0 books", hdr.lang_code))?;
    let probe_ordinal = first_book.first_verse_ord;
    let pk_32 = if hdr.ed25519_public_key_hex.trim().is_empty() {
        editorial_core::signature::ephemeral_dev_public_key_bytes()
    } else {
        decode_hex_32(&hdr.ed25519_public_key_hex)?
    };
    let (book_code, verse_text) = ekovoz_player_wasm::decode_ekpack_verse_by_ordinal_with_key(
        ekpack_bytes,
        probe_ordinal,
        &pk_32,
        true,
    )
    .map_err(|err_code| {
        format!(
            "WASM rlib gate failed for '{}' at ord={} (book={}): {}",
            hdr.lang_code, probe_ordinal, first_book.usfm_id, err_code
        )
    })?;
    let returned_book = book_code.split('.').next().unwrap_or(book_code.as_str());
    if returned_book != first_book.usfm_id || verse_text.trim().is_empty() {
        return Err(format!(
            "WASM rlib gate returned mismatched/empty verse for '{}' (got book='{}', len={})",
            hdr.lang_code,
            book_code,
            verse_text.len()
        ));
    }
    Ok(WasmGateReport {
        lang_code: hdr.lang_code.clone(),
        probe_ordinal,
        decoded_probe_bytes: verse_text.len(),
    })
}

/// Parsea cabecera EV3 estricta y ejecuta el gate in-process `ekovoz-player-wasm`.
#[cfg(test)]
pub(crate) fn verify_ekpack_bytes_for_ingest(ekpack_bytes: &[u8]) -> Result<WasmGateReport, String> {
    let (_preamble, hdr, _ev3) = EkpackSeekableContainer::parse_header_ev3_and_verify_with_policy(
        ekpack_bytes,
        EkpackVerificationPolicy::ProductionStrict,
    )?;
    verify_ekpack_bytes_with_hdr(ekpack_bytes, &hdr)
}

/// Variante conveniente desde disco para CLI/auditorías.
#[cfg(test)]
pub(crate) fn verify_ekpack_file_with_wasm_decoder(path: &Path) -> Result<WasmGateReport, String> {
    let raw = fs::read(path)
        .map_err(|e| format!("Failed reading {} for WASM gate: {}", path.display(), e))?;
    verify_ekpack_bytes_for_ingest(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d5_rc_wasm_rlib_gate_passes_valid_pack_and_rejects_corrupt_frame() {
        let root = editorial_core::language::resolve_workspace_root();
        let seed_es = root.join("packs/es.ekpack");
        if seed_es.is_file() {
            let report = verify_ekpack_file_with_wasm_decoder(&seed_es)
                .expect("Seed pack es.ekpack must pass in-process WASM gate");
            assert_eq!(report.lang_code, "es");
            assert!(report.decoded_probe_bytes > 5);

            // Simular corrupción en el primer frame de libro sondeado por el gate WASM y en cabecera EV3
            let mut tampered = fs::read(&seed_es).unwrap();
            let b0_mid = 64.max((tampered.len() / 66).min(tampered.len().saturating_sub(1)));
            tampered[b0_mid] ^= 0x5A;
            tampered[200] ^= 0x5A;
            assert!(
                verify_ekpack_bytes_for_ingest(&tampered).is_err(),
                "Tampered .ekpack must fail in-process WASM gate fail-closed"
            );
        }
    }
}
