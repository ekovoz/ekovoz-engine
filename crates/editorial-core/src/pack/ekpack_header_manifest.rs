//! Cabecera `Preamble32`, Envoltura Autenticada `EV3\x01`, Manifiesto `Frame 0`, Niveles Epistémicos (`17 B`)
//! y Pinning Público `Ed25519` (`D1-V2LE` + `D2-V2LE`, cero semillas privadas en el repositorio).

use std::collections::HashMap;

use crate::usfm_normalizer::VerseSpan;

/// Magic number oficial compatible con Zstd Seekable (`kylewlacy/zstd-framed`).
pub const EKPACK_SEEKABLE_MAGIC: u32 = 0x8F92_EAB1;
pub const EKPACK_SKIPPABLE_FRAME_MAGIC: u32 = 0x184D_2A5E;
pub const EKPACK_RFC8878_ZSTD_MAGIC: u32 = 0xFD2F_B528;
pub const EKPACK_VERSION_V1: u16 = 1;

/// Codec único sellado de producción (`Decisión 3-A+`): `FSST + MYTE + Zstd RFC 8878` (`codec_id = 2`).
pub const EKPACK_CODEC_FSST_ZSTD: u8 = 2;

pub const EKPACK_FLAG_HAS_INTRALANG_RLZ_FRAME67: u16 = 0x0001;
pub const MAX_INTRALANG_RLZ_FRAME67_BYTES: usize = 195_000;

/// Envoltura binaria fija pre-Zstd (`EV3\x01`, `171` bytes) al inicio de `Frame 0` (`D2-V2LE`).
pub const EKPACK_EV3_MAGIC: [u8; 4] = *b"EV3\x01";
pub const EKPACK_EV3_HEADER_LEN: usize = 171;
pub const EKPACK_EV3_FLAG_HAS_FRAME67: u8 = 0x01;
pub const EKPACK_EV3_FLAG_DEV_TEST: u8 = 0x02;
pub const EKPACK_SIGNING_DOMAIN_V3_PREFIX: &[u8; 19] = b"EKPACK-V3-MANIFEST:";
pub const EKPACK_SIGNING_DOMAIN_DEV_PREFIX: &[u8; 19] = b"EKPACK-V3-DEV-TEST:";
pub const EKPACK_EV3_SIGNING_MSG_LEN: usize = 219;

/// Clave pública soberana `Ed25519` fijada en solo-lectura (`32` bytes). La semilla privada vive fuera de Git.
pub const SOVEREIGN_EKPACK_V3_PUBLIC_KEY: [u8; 32] = [
    0x73, 0x2d, 0x4a, 0xdd, 0xac, 0x0c, 0x02, 0x80, 0x6e, 0x2e, 0xf0, 0x81, 0x2a, 0xec, 0x10, 0x09,
    0x9d, 0x33, 0x62, 0x77, 0xfe, 0x97, 0x4a, 0xf7, 0x88, 0xb0, 0x7d, 0xd5, 0xf0, 0xe9, 0xc1, 0x95,
];
pub const SOVEREIGN_EKPACK_V3_PUBLIC_KEY_HEX: &str =
    "732d4addac0c02806e2ef0812aec10099d336277fe974af788b07dd5f0e9c195";

/// Vector compacto de `2 bits × 66 libros = 132 bits = 17 bytes` en `Frame 0` (`D2-V2G`):
/// `0 = Tier 0 Autograph`, `1 = Tier 1 Human Verified`, `2 = Tier 2 OT Scaffold / Portion`, `3 = Tier 4 Unattested`.
pub const BOOK_EPISTEMIC_TIERS_LEN: usize = 17;

/// Devuelve los `32` bytes exactos de la clave pública soberana `Ed25519` anclada (`key-pinning`).
pub const fn sovereign_ekpack_ed25519_public_key_bytes() -> [u8; 32] {
    SOVEREIGN_EKPACK_V3_PUBLIC_KEY
}

/// Devuelve la representación hexadecimal en minúsculas (`64` caracteres) de la clave pública soberana `Ed25519`.
pub fn sovereign_ekpack_ed25519_public_key_hex() -> String {
    SOVEREIGN_EKPACK_V3_PUBLIC_KEY_HEX.to_string()
}

/// Empaqueta el nombre canónico `lang_code` en un arreglo fijo de `16` bytes relleno con `0x00`.
pub fn pack_ev3_lang_padded(lang_code: &str) -> Result<(u8, [u8; 16]), String> {
    let lb = lang_code.as_bytes();
    if lb.is_empty() || lb.len() > 16 {
        return Err(format!(
            "Invalid EV3 lang_code byte length ({} B, expected 1..=16)",
            lb.len()
        ));
    }
    let mut padded = [0u8; 16];
    padded[..lb.len()].copy_from_slice(lb);
    Ok((lb.len() as u8, padded))
}

/// Construye el payload binario canónico de `219` bytes autenticado por `Ed25519` previo a `Zstd` (`D2-V2LE`).
#[allow(clippy::too_many_arguments)]
pub fn build_ekpack_v3_binary_signing_message(
    is_dev_test: bool,
    codec_id: u8,
    flags_v3: u8,
    lang_len: u8,
    lang_padded: &[u8; 16],
    unicode_block_base: u32,
    book_epistemic_tiers: &[u8; BOOK_EPISTEMIC_TIERS_LEN],
    f0_zstd_sha256: &[u8; 32],
    sym_zstd_sha256: &[u8; 32],
    meta_zstd_sha256: &[u8; 32],
    merkle_root: &[u8; 32],
    frame67_zstd_sha256: &[u8; 32],
) -> [u8; EKPACK_EV3_SIGNING_MSG_LEN] {
    let mut out = [0u8; EKPACK_EV3_SIGNING_MSG_LEN];
    let domain = if is_dev_test {
        EKPACK_SIGNING_DOMAIN_DEV_PREFIX
    } else {
        EKPACK_SIGNING_DOMAIN_V3_PREFIX
    };
    out[0..19].copy_from_slice(domain);
    out[19] = codec_id;
    out[20] = flags_v3;
    out[21] = lang_len;
    out[22..38].copy_from_slice(lang_padded);
    out[38..42].copy_from_slice(&unicode_block_base.to_le_bytes());
    out[42..59].copy_from_slice(book_epistemic_tiers);
    out[59..91].copy_from_slice(f0_zstd_sha256);
    out[91..123].copy_from_slice(sym_zstd_sha256);
    out[123..155].copy_from_slice(meta_zstd_sha256);
    out[155..187].copy_from_slice(merkle_root);
    out[187..219].copy_from_slice(frame67_zstd_sha256);
    out
}

/// Campos binarios del encabezado `EV3\x01` que precede a `Frame 0` sin comprimir.
pub struct Ev3HeaderFields<'a> {
    pub flags_v3: u8,
    pub lang_len: u8,
    pub lang_padded: &'a [u8; 16],
    pub unicode_block_base: u32,
    pub book_epistemic_tiers: &'a [u8; BOOK_EPISTEMIC_TIERS_LEN],
    pub merkle_root: &'a [u8; 32],
    pub frame67_zstd_sha256: &'a [u8; 32],
    pub ed25519_sig: &'a [u8; 64],
}

/// Serializa los `171` bytes del encabezado binario `EV3\x01` que precede a `Frame 0` sin comprimir.
pub fn encode_ev3_header_envelope(fields: &Ev3HeaderFields<'_>) -> [u8; EKPACK_EV3_HEADER_LEN] {
    let mut hdr = [0u8; EKPACK_EV3_HEADER_LEN];
    hdr[0..4].copy_from_slice(&EKPACK_EV3_MAGIC);
    hdr[4] = fields.flags_v3;
    hdr[5] = fields.lang_len;
    hdr[6..22].copy_from_slice(fields.lang_padded);
    hdr[22..26].copy_from_slice(&fields.unicode_block_base.to_le_bytes());
    hdr[26..43].copy_from_slice(fields.book_epistemic_tiers);
    hdr[43..75].copy_from_slice(fields.merkle_root);
    hdr[75..107].copy_from_slice(fields.frame67_zstd_sha256);
    hdr[107..171].copy_from_slice(fields.ed25519_sig);
    hdr
}

/// Empaqueta el nivel epistémico exacto libro por libro (`0..65` en orden canónico USFM) en `17` bytes (`2 bits/libro`).
pub fn pack_book_epistemic_tiers_17b(lang_code: &str, spans: &[VerseSpan]) -> Vec<u8> {
    let mut out = vec![0xFFu8; BOOK_EPISTEMIC_TIERS_LEN];
    let clean_lang = lang_code.trim().to_ascii_lowercase();
    let specs = crate::polyglot::canonical_66_books_specs();
    let mut by_book: HashMap<&str, (usize, bool)> = HashMap::with_capacity(66);
    for sp in spans {
        let is_synth = sp.text.contains("[Tier2")
            || sp.text.contains("[Andamiaje")
            || sp.text.contains("wlc]")
            || ((clean_lang == "stp" || clean_lang == "st")
                && specs
                    .iter()
                    .find(|b| b.usfm_code == sp.book_usfm)
                    .is_some_and(|b| b.book_number <= 39));
        let entry = by_book.entry(sp.book_usfm.as_str()).or_insert((0, false));
        entry.0 += 1;
        entry.1 |= is_synth;
    }
    for (idx, spec) in specs.iter().enumerate() {
        let tier_bits: u8 = match by_book.get(spec.usfm_code.as_str()) {
            None | Some((0, _)) => 0b11,
            Some((_, true)) => 0b10,
            Some((_, false)) => {
                if matches!(clean_lang.as_str(), "he" | "heb" | "hbo" | "grc" | "el") {
                    0b00
                } else {
                    0b01
                }
            }
        };
        let byte_idx = idx >> 2;
        let shift = (idx & 3) * 2;
        out[byte_idx] = (out[byte_idx] & !(0b11 << shift)) | ((tier_bits & 0b11) << shift);
    }
    out
}

/// Desempaqueta el nivel epistémico de `2 bits` (`0..=3`) para el libro canónico `book_ord_zero_based` (`0..65`).
pub fn unpack_book_epistemic_tier_2bit(packed: &[u8], book_ord_zero_based: usize) -> u8 {
    let byte_idx = book_ord_zero_based >> 2;
    let shift = (book_ord_zero_based & 3) * 2;
    packed
        .get(byte_idx)
        .map(|b| (b >> shift) & 0b11)
        .unwrap_or(0b11)
}

fn default_ekpack_codec_zstd() -> u8 {
    EKPACK_CODEC_FSST_ZSTD
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EkpackPreamble32 {
    pub magic: u32,
    pub version: u16,
    pub codec_id: u8,
    pub flags: u16,
    pub frame0_offset: u32,
    pub frame0_byte_len: u32,
    pub total_verses: u32,
    pub book_count: u16,
    pub total_file_bytes: u64,
}

impl EkpackPreamble32 {
    pub const SIZE: usize = 32;

    pub fn to_bytes(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        out[0..4].copy_from_slice(&self.magic.to_le_bytes());
        out[4..6].copy_from_slice(&self.version.to_le_bytes());
        out[6] = self.codec_id;
        out[7] = 0;
        out[8..10].copy_from_slice(&self.flags.to_le_bytes());
        out[10..12].copy_from_slice(&self.book_count.to_le_bytes());
        out[12..16].copy_from_slice(&self.frame0_offset.to_le_bytes());
        out[16..20].copy_from_slice(&self.frame0_byte_len.to_le_bytes());
        out[20..24].copy_from_slice(&self.total_verses.to_le_bytes());
        out[24..32].copy_from_slice(&self.total_file_bytes.to_le_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < Self::SIZE {
            return Err("Truncated .ekpack preamble (< 32 bytes)".to_string());
        }
        let magic = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
        if magic != EKPACK_SEEKABLE_MAGIC {
            return Err(format!(
                "Invalid .ekpack magic 0x{:08X}, expected 0x{:08X}",
                magic, EKPACK_SEEKABLE_MAGIC
            ));
        }
        let version = u16::from_le_bytes(bytes[4..6].try_into().unwrap());
        if version != EKPACK_VERSION_V1 {
            return Err(format!("Unsupported .ekpack version {}", version));
        }
        let codec_id = bytes[6];
        if codec_id != EKPACK_CODEC_FSST_ZSTD {
            return Err(format!(
                "Unsupported .ekpack codec_id {} (only sealed Zstd codec_id=2 is permitted)",
                codec_id
            ));
        }
        let flags = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
        let book_count = u16::from_le_bytes(bytes[10..12].try_into().unwrap());
        let frame0_offset = u32::from_le_bytes(bytes[12..16].try_into().unwrap());
        let frame0_byte_len = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
        let total_verses = u32::from_le_bytes(bytes[20..24].try_into().unwrap());
        let total_file_bytes = u64::from_le_bytes(bytes[24..32].try_into().unwrap());
        Ok(Self {
            magic,
            version,
            codec_id,
            flags,
            frame0_offset,
            frame0_byte_len,
            total_verses,
            book_count,
            total_file_bytes,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EkpackBookDirectoryEntry {
    pub book_ord: u8,
    pub usfm_id: String,
    pub first_verse_ord: u32,
    pub verse_count: u16,
    pub frame_byte_offset: u32,
    pub frame_byte_len: u32,
    pub decompressed_len: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub frame_sha256_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EkpackIntraLangRlzDescriptor {
    pub variant_lang_code: String,
    pub base_content_sha256_hex: String,
    pub variant_content_sha256_hex: String,
    pub frame_byte_offset: u32,
    pub frame_byte_len: u32,
    pub verse_count: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub frame_sha256_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EkpackDiachronicVariantEntry {
    pub variant_code: String,
    pub frame_byte_offset: u32,
    pub frame_byte_len: u32,
    pub verse_count: u32,
    pub variant_content_sha256_hex: String,
}

pub(crate) mod compact_b64 {
    const B64_ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub(crate) fn b64_encode(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
            let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(B64_ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
            out.push(B64_ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
            if chunk.len() > 1 {
                out.push(B64_ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
            } else {
                out.push('=');
            }
            if chunk.len() > 2 {
                out.push(B64_ALPHABET[(triple & 0x3F) as usize] as char);
            } else {
                out.push('=');
            }
        }
        out
    }

    fn b64_val(b: u8) -> Result<u32, String> {
        match b {
            b'A'..=b'Z' => Ok((b - b'A') as u32),
            b'a'..=b'z' => Ok((b - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((b - b'0' + 52) as u32),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err(format!("Invalid base64 byte 0x{:02X}", b)),
        }
    }

    pub(crate) fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
        let raw = s.trim().as_bytes();
        if raw.is_empty() {
            return Ok(Vec::new());
        }
        if !raw.len().is_multiple_of(4) {
            return Err("Invalid base64 length".to_string());
        }
        let mut out = Vec::with_capacity(raw.len() / 4 * 3);
        for chunk in raw.chunks(4) {
            let v0 = b64_val(chunk[0])?;
            let v1 = b64_val(chunk[1])?;
            let v2 = if chunk[2] == b'=' {
                0
            } else {
                b64_val(chunk[2])?
            };
            let v3 = if chunk[3] == b'=' {
                0
            } else {
                b64_val(chunk[3])?
            };
            let triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
            out.push(((triple >> 16) & 0xFF) as u8);
            if chunk[2] != b'=' {
                out.push(((triple >> 8) & 0xFF) as u8);
            }
            if chunk[3] != b'=' {
                out.push((triple & 0xFF) as u8);
            }
        }
        Ok(out)
    }
}

pub(crate) mod fsst_symtab_compact_serde {
    use super::compact_b64::{b64_decode, b64_encode};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(crate) fn pack_symtab_bytes(sym_table: &[Vec<u8>]) -> Vec<u8> {
        let mut total = 2usize;
        for s in sym_table {
            total += if s.len() >= 255 {
                5 + s.len()
            } else {
                1 + s.len()
            };
        }
        let mut packed = Vec::with_capacity(total);
        packed.extend_from_slice(&(sym_table.len() as u16).to_le_bytes());
        for s in sym_table {
            if s.len() >= 255 {
                packed.push(0xFF);
                packed.extend_from_slice(&(s.len() as u32).to_le_bytes());
            } else {
                packed.push(s.len() as u8);
            }
            packed.extend_from_slice(s);
        }
        packed
    }

    pub(crate) fn unpack_symtab_bytes(raw: &[u8]) -> Result<Vec<Vec<u8>>, String> {
        if raw.is_empty() {
            return Ok(Vec::new());
        }
        let c2 = raw
            .get(0..2)
            .ok_or_else(|| "Truncated fsst_symbol_table header".to_string())?;
        let cnt = u16::from_le_bytes([c2[0], c2[1]]) as usize;
        let mut out = Vec::with_capacity(cnt);
        let mut p = 2usize;
        for _ in 0..cnt {
            let slen_u8 = *raw
                .get(p)
                .ok_or_else(|| "Truncated fsst_symbol_table entry len".to_string())?;
            p += 1;
            let slen = if slen_u8 == 0xFF {
                let l4 = raw
                    .get(p..p + 4)
                    .ok_or_else(|| "Truncated fsst_symbol_table u32 len".to_string())?;
                p += 4;
                u32::from_le_bytes([l4[0], l4[1], l4[2], l4[3]]) as usize
            } else {
                slen_u8 as usize
            };
            let sub = raw
                .get(p..p + slen)
                .ok_or_else(|| "Truncated fsst_symbol_table payload".to_string())?;
            out.push(sub.to_vec());
            p += slen;
        }
        Ok(out)
    }

    pub fn serialize<S: Serializer>(
        sym_table: &Vec<Vec<u8>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        if sym_table.is_empty() {
            return sym_table.serialize(serializer);
        }
        b64_encode(&pack_symtab_bytes(sym_table)).serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<Vec<u8>>, D::Error> {
        let b64 = String::deserialize(deserializer)?;
        let mut raw = b64_decode(&b64).map_err(serde::de::Error::custom)?;
        if raw.is_empty() {
            return Ok(Vec::new());
        }
        if raw.get(0..4) == Some(&[0x28, 0xB5, 0x2F, 0xFD]) {
            raw =
                zstd::decode_all(&raw[..]).map_err(|e| serde::de::Error::custom(e.to_string()))?;
        }
        unpack_symtab_bytes(&raw).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EkpackFrame0Header {
    pub lang_code: String,
    #[serde(default = "default_ekpack_codec_zstd")]
    pub codec_id: u8,
    pub unicode_block_base: u32,
    pub content_digest_sha256_hex: String,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        with = "fsst_symtab_compact_serde"
    )]
    pub fsst_symbol_table: Vec<Vec<u8>>,
    pub books: Vec<EkpackBookDirectoryEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intralang_rlz: Option<EkpackIntraLangRlzDescriptor>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diachronic_variants: Vec<EkpackDiachronicVariantEntry>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub versification_tradition: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub book_epistemic_tiers: Vec<u8>,
    pub merkle_root_sha256_hex: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub meta_zstd_sha256_hex: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ed25519_public_key_hex: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ed25519_signature_hex: String,
}

pub(crate) fn hex_to_bytes_fixed<const N: usize>(hex_str: &str) -> Result<[u8; N], String> {
    if hex_str.len() != N * 2 {
        return Err(format!(
            "Expected {}-char hex string, got {}",
            N * 2,
            hex_str.len()
        ));
    }
    let mut out = [0u8; N];
    for i in 0..N {
        out[i] = u8::from_str_radix(&hex_str[i * 2..i * 2 + 2], 16)
            .map_err(|e| format!("Invalid hex byte: {}", e))?;
    }
    Ok(out)
}
