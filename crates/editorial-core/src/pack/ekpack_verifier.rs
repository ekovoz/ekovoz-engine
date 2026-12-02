//! Costura C1 pura (`D10-V2LE` Alt. A, `D1-V2LE`, `D2-V2LE`):
//! Verificador criptográfico **Authenticate-then-Decompress** sobre la envoltura binaria `EV3\x01`
//! previa a cualquier descompresión `Zstd` y guardas acotadas sobre `sym_zstd_len == 0` y `Frame 67`.

use std::io::Read;

use sha2::{Digest, Sha256};

use crate::pack::ekpack_header_manifest::{
    BOOK_EPISTEMIC_TIERS_LEN, EKPACK_CODEC_FSST_ZSTD, EKPACK_EV3_FLAG_DEV_TEST,
    EKPACK_EV3_FLAG_HAS_FRAME67, EKPACK_EV3_HEADER_LEN, EKPACK_EV3_MAGIC,
    MAX_INTRALANG_RLZ_FRAME67_BYTES, SOVEREIGN_EKPACK_V3_PUBLIC_KEY,
    build_ekpack_v3_binary_signing_message,
};
use crate::signature::Signer;

pub const EM2_META_TRAILER_MAGIC: &[u8; 4] = b"EM2\x01";
pub const MAX_EV3_FRAME0_DECOMPRESSED_BYTES: u64 =
    crate::bible_constants::MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES as u64;
pub const MAX_EV3_META_DECOMPRESSED_BYTES: u64 =
    crate::bible_constants::MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES as u64;
pub const MAX_EV3_SYMTAB_DECOMPRESSED_BYTES: u64 =
    crate::bible_constants::MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES as u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EkpackVerificationPolicy {
    /// Producción estricta: acepta únicamente `SOVEREIGN_EKPACK_V3_PUBLIC_KEY` y rechaza `EKPACK_EV3_FLAG_DEV_TEST`.
    ProductionStrict,
    /// Banco de pruebas aislado: verifica con clave pública dev explícita permitiendo `EKPACK_EV3_FLAG_DEV_TEST`.
    DevTestWithKey([u8; 32]),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedEv3Envelope {
    pub flags_v3: u8,
    pub is_dev_test: bool,
    pub has_frame67: bool,
    pub lang_code: String,
    pub unicode_block_base: u32,
    pub book_epistemic_tiers: [u8; BOOK_EPISTEMIC_TIERS_LEN],
    pub merkle_root: [u8; 32],
    pub frame67_zstd_sha256: [u8; 32],
    pub f0_zstd_range: (usize, usize),
    pub sym_zstd_range: (usize, usize),
    pub meta_zstd_range: (usize, usize),
    pub f0_zstd_sha256: [u8; 32],
    pub sym_zstd_sha256: [u8; 32],
    pub meta_zstd_sha256: [u8; 32],
}

impl AuthenticatedEv3Envelope {
    /// Serializa el payload binario autenticado (`219` bytes) con prefijo `"EV3HEX:"` para paridad única en manifiestos JSON.
    pub fn signing_message_ev3_hex(&self, codec_id: u8) -> Result<String, String> {
        let (lang_len, lang_padded) =
            crate::pack::ekpack_header_manifest::pack_ev3_lang_padded(&self.lang_code)?;
        let msg = build_ekpack_v3_binary_signing_message(
            self.is_dev_test,
            codec_id,
            self.flags_v3,
            lang_len,
            &lang_padded,
            self.unicode_block_base,
            &self.book_epistemic_tiers,
            &self.f0_zstd_sha256,
            &self.sym_zstd_sha256,
            &self.meta_zstd_sha256,
            &self.merkle_root,
            &self.frame67_zstd_sha256,
        );
        let mut out = String::with_capacity(7 + msg.len() * 2);
        out.push_str("EV3HEX:");
        for &b in &msg {
            use std::fmt::Write as _;
            let _ = write!(&mut out, "{:02x}", b);
        }
        Ok(out)
    }
}

pub fn sha256_bytes_32(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

/// Parsea `EV3\x01` (`171 B`), calcula los 3 `SHA-256` (incluyendo `sym_zstd_len == 0` incondicionalmente)
/// y verifica la firma `Ed25519` ANTES de alimentar byte alguno al decodificador `Zstd`.
pub fn parse_ev3_envelope_and_verify_pre_decompress(
    envelope: &[u8],
    codec_id: u8,
    policy: EkpackVerificationPolicy,
) -> Result<AuthenticatedEv3Envelope, String> {
    if codec_id != EKPACK_CODEC_FSST_ZSTD {
        return Err(format!(
            "Unsupported .ekpack codec_id {} (expected {})",
            codec_id, EKPACK_CODEC_FSST_ZSTD
        ));
    }
    if envelope.len() < EKPACK_EV3_HEADER_LEN + 12 {
        return Err("Truncated Frame 0 EV3 envelope (< 183 B)".to_string());
    }
    if envelope[0..4] != EKPACK_EV3_MAGIC {
        return Err("SecurityError: missing EV3\\x01 authenticated Frame 0 envelope".to_string());
    }
    let flags_v3 = envelope[4];
    let allowed_mask = EKPACK_EV3_FLAG_HAS_FRAME67 | EKPACK_EV3_FLAG_DEV_TEST;
    if (flags_v3 & !allowed_mask) != 0 {
        return Err(format!("SecurityError: unknown EV3 flags 0x{:02X}", flags_v3));
    }
    let has_frame67 = (flags_v3 & EKPACK_EV3_FLAG_HAS_FRAME67) != 0;
    let is_dev_test = (flags_v3 & EKPACK_EV3_FLAG_DEV_TEST) != 0;

    let expected_pk = match policy {
        EkpackVerificationPolicy::ProductionStrict => {
            if is_dev_test {
                return Err(
                    "SecurityError: dev/test signed .ekpack rejected by production verifier"
                        .to_string(),
                );
            }
            SOVEREIGN_EKPACK_V3_PUBLIC_KEY
        }
        EkpackVerificationPolicy::DevTestWithKey(pk) => pk,
    };

    let lang_len_u8 = envelope[5];
    let lang_len = lang_len_u8 as usize;
    if lang_len == 0 || lang_len > 16 {
        return Err(format!("SecurityError: invalid EV3 lang_len {}", lang_len));
    }
    let mut lang_padded = [0u8; 16];
    lang_padded.copy_from_slice(&envelope[6..22]);
    if lang_padded[lang_len..].iter().any(|&b| b != 0) {
        return Err("SecurityError: non-zero padding in EV3 lang field".to_string());
    }
    let lang_code = std::str::from_utf8(&lang_padded[..lang_len])
        .map_err(|_| "SecurityError: invalid UTF-8 in EV3 lang field".to_string())?
        .to_string();

    let unicode_block_base = u32::from_le_bytes(envelope[22..26].try_into().unwrap());
    let mut book_epistemic_tiers = [0u8; BOOK_EPISTEMIC_TIERS_LEN];
    book_epistemic_tiers.copy_from_slice(&envelope[26..43]);
    let mut merkle_root = [0u8; 32];
    merkle_root.copy_from_slice(&envelope[43..75]);
    let mut frame67_zstd_sha256 = [0u8; 32];
    frame67_zstd_sha256.copy_from_slice(&envelope[75..107]);
    if !has_frame67 && frame67_zstd_sha256 != [0u8; 32] {
        return Err("SecurityError: EV3 has_frame67=0 with non-zero frame67 hash".to_string());
    }
    let mut ed25519_sig = [0u8; 64];
    ed25519_sig.copy_from_slice(&envelope[107..171]);

    let mut pos = EKPACK_EV3_HEADER_LEN;
    let f0_len = u32::from_le_bytes(envelope[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4;
    let f0_end = pos
        .checked_add(f0_len)
        .filter(|&end| f0_len > 0 && end + 8 <= envelope.len())
        .ok_or_else(|| "Corrupted EV3 Frame 0 compressed length".to_string())?;
    let f0_zstd = &envelope[pos..f0_end];
    pos = f0_end;

    let sym_len = u32::from_le_bytes(envelope[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4;
    let sym_end = pos
        .checked_add(sym_len)
        .filter(|&end| end + 4 <= envelope.len())
        .ok_or_else(|| "Corrupted EV3 sym_zstd compressed length".to_string())?;
    let sym_zstd = &envelope[pos..sym_end];
    pos = sym_end;

    let meta_len = u32::from_le_bytes(envelope[pos..pos + 4].try_into().unwrap()) as usize;
    pos += 4;
    let meta_end = pos
        .checked_add(meta_len)
        .filter(|&end| meta_len > 0 && end <= envelope.len())
        .ok_or_else(|| "Corrupted EV3 meta_zstd compressed length".to_string())?;
    let meta_zstd = &envelope[pos..meta_end];

    let f0_zstd_sha256 = sha256_bytes_32(f0_zstd);
    // Incondicional incluso si sym_zstd_len == 0 (cierra exploit sym_zstd_len=0 de DEBRIS-V2LE-02)
    let sym_zstd_sha256 = sha256_bytes_32(sym_zstd);
    let meta_zstd_sha256 = sha256_bytes_32(meta_zstd);

    let msg = build_ekpack_v3_binary_signing_message(
        is_dev_test,
        codec_id,
        flags_v3,
        lang_len_u8,
        &lang_padded,
        unicode_block_base,
        &book_epistemic_tiers,
        &f0_zstd_sha256,
        &sym_zstd_sha256,
        &meta_zstd_sha256,
        &merkle_root,
        &frame67_zstd_sha256,
    );

    if !Signer::verify_signature(&expected_pk, &msg, &ed25519_sig) {
        return Err(
            "SecurityError: Ed25519 signature verification failed on EV3 pre-Zstd envelope"
                .to_string(),
        );
    }

    Ok(AuthenticatedEv3Envelope {
        flags_v3,
        is_dev_test,
        has_frame67,
        lang_code,
        unicode_block_base,
        book_epistemic_tiers,
        merkle_root,
        frame67_zstd_sha256,
        f0_zstd_range: (EKPACK_EV3_HEADER_LEN + 4, f0_end),
        sym_zstd_range: (f0_end + 4, sym_end),
        meta_zstd_range: (sym_end + 4, meta_end),
        f0_zstd_sha256,
        sym_zstd_sha256,
        meta_zstd_sha256,
    })
}

/// Descomprime un frame `Zstd` con cota estricta `max_out_bytes` (`take(max + 1)`) evitando bombas OOM en nativo.
pub fn decompress_zstd_bounded(compressed: &[u8], max_out_bytes: u64) -> Result<Vec<u8>, String> {
    let dec = zstd::stream::Decoder::new(std::io::Cursor::new(compressed))
        .map_err(|e| format!("Zstd decoder init error: {}", e))?;
    let mut out = Vec::new();
    let mut limited = dec.take(max_out_bytes + 1);
    limited
        .read_to_end(&mut out)
        .map_err(|e| format!("Zstd frame decode error: {}", e))?;
    if (out.len() as u64) > max_out_bytes {
        return Err(format!(
            "SecurityError: Zstd decompressed output exceeded bound {} B",
            max_out_bytes
        ));
    }
    Ok(out)
}

/// Valida el digest SHA-256 de `Frame 67` contra el valor ya autenticado por `Ed25519` ANTES de descomprimir `Zstd`.
pub fn verify_ev3_frame67_pre_decompress(
    ev3: &AuthenticatedEv3Envelope,
    frame67_zstd_slice: &[u8],
) -> Result<(), String> {
    if !ev3.has_frame67 {
        return Err("SecurityError: EV3 declares no Frame 67 RLZ".to_string());
    }
    if frame67_zstd_slice.len() > MAX_INTRALANG_RLZ_FRAME67_BYTES {
        return Err(format!(
            "SecurityError: Frame 67 compressed len {} B > max {} B",
            frame67_zstd_slice.len(),
            MAX_INTRALANG_RLZ_FRAME67_BYTES
        ));
    }
    if sha256_bytes_32(frame67_zstd_slice) != ev3.frame67_zstd_sha256 {
        return Err(
            "SecurityError: Frame 67 compressed bytes failed pre-Zstd SHA-256 check".to_string(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d4_rc_1mib_ev3_control_frame_allows_mal_abugida_and_rejects_zipbomb() {
        assert_eq!(MAX_EV3_SYMTAB_DECOMPRESSED_BYTES, 1024 * 1024);
        assert_eq!(MAX_EV3_FRAME0_DECOMPRESSED_BYTES, 1024 * 1024);
        assert_eq!(MAX_EV3_META_DECOMPRESSED_BYTES, 1024 * 1024);

        let mal_abugida_payload = vec![b'A'; 750 * 1024];
        let mal_zstd = zstd::bulk::compress(&mal_abugida_payload, 3).expect("compress 750 KiB");
        let dec_ok = decompress_zstd_bounded(&mal_zstd, MAX_EV3_SYMTAB_DECOMPRESSED_BYTES)
            .expect("750 KiB abugida frame must decompress under 1 MiB sovereign cap");
        assert_eq!(dec_ok.len(), 750 * 1024);

        let zipbomb_payload = vec![b'B'; 1088 * 1024];
        let bomb_zstd = zstd::bulk::compress(&zipbomb_payload, 3).expect("compress 1088 KiB");
        let err = decompress_zstd_bounded(&bomb_zstd, MAX_EV3_SYMTAB_DECOMPRESSED_BYTES)
            .expect_err("1088 KiB payload must trigger SecurityError Zip-Bomb bound");
        assert!(err.contains("SecurityError: Zstd decompressed output exceeded bound"));
    }
}
