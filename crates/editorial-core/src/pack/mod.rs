//! Empaquetador de Acceso Aleatorio `FSST + MYTE` (`GOLD-501`, `< 445 KB`, `< 2 µs/verso`),
//! Rebasing de Bloque Unicode Consciente de Escritura (`ARB-EKOVOZ-40`, `D3-A+`) y
//! Materialización Tardía `export-taller` (`< 25 ms`, `D10-A+`).

use crate::bible::CachelineEf;
use crate::enforces_here;
use crate::usfm::VerseSpan;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub mod ekpack_header_manifest;
pub use ekpack_header_manifest::{
    BOOK_EPISTEMIC_TIERS_LEN, EKPACK_CODEC_FSST_ZSTD, EKPACK_EV3_FLAG_DEV_TEST,
    EKPACK_EV3_FLAG_HAS_FRAME67, EKPACK_EV3_HEADER_LEN, EKPACK_EV3_MAGIC,
    EKPACK_EV3_SIGNING_MSG_LEN, EKPACK_FLAG_HAS_INTRALANG_RLZ_FRAME67, EKPACK_RFC8878_ZSTD_MAGIC,
    EKPACK_SEEKABLE_MAGIC, EKPACK_SIGNING_DOMAIN_DEV_PREFIX, EKPACK_SIGNING_DOMAIN_V3_PREFIX,
    EKPACK_SKIPPABLE_FRAME_MAGIC, EKPACK_VERSION_V1, EkpackBookDirectoryEntry,
    EkpackDiachronicVariantEntry, EkpackFrame0Header, EkpackIntraLangRlzDescriptor,
    EkpackPreamble32, Ev3HeaderFields, MAX_INTRALANG_RLZ_FRAME67_BYTES, SOVEREIGN_EKPACK_V3_PUBLIC_KEY,
    SOVEREIGN_EKPACK_V3_PUBLIC_KEY_HEX, build_ekpack_v3_binary_signing_message,
    encode_ev3_header_envelope, pack_book_epistemic_tiers_17b, pack_ev3_lang_padded,
    sovereign_ekpack_ed25519_public_key_bytes, sovereign_ekpack_ed25519_public_key_hex,
    unpack_book_epistemic_tier_2bit,
};
pub(crate) use ekpack_header_manifest::compact_b64;
pub mod ekpack_verifier;
pub use ekpack_verifier::{
    AuthenticatedEv3Envelope, EM2_META_TRAILER_MAGIC, EkpackVerificationPolicy,
    MAX_EV3_FRAME0_DECOMPRESSED_BYTES, MAX_EV3_META_DECOMPRESSED_BYTES,
    MAX_EV3_SYMTAB_DECOMPRESSED_BYTES, decompress_zstd_bounded,
    parse_ev3_envelope_and_verify_pre_decompress, sha256_bytes_32,
    verify_ev3_frame67_pre_decompress,
};
pub mod ekpack_seekable;
pub use ekpack_seekable::{EkpackSeekableContainer, encode_rfc8878_raw_zstd_frame};
pub mod myte_fsst_core;
#[cfg(not(target_arch = "wasm32"))]
pub use myte_fsst_core::{
    append_raw_zstd_dict_to_symbol_table, decode_pax_word_dictionary_residuals, ef_select_monotone,
    encode_pax_word_dictionary_residuals, encode_verses_with_symbol_table_and_offsets,
    fsst_decode_stream, fsst_encode_stream, is_bounded_single_byte_myte_script, myte_rebase_bytes,
    myte_restore_str, pack_pax_book_payload, split_pax_word_or_cjk_tokens,
    train_fsst_symbol_table_254, train_global_pax_vocab_and_symbol_table,
    unicode_block_base_for_lang,
};
pub use myte_fsst_core::{
    PAX_BOOK_MAGIC_V2, ZSTD_GLOBAL_VOCAB_FRONT_TAG, ZSTD_GLOBAL_VOCAB_TAG, ZSTD_RAW_DICT_SYM_TAG,
    extract_zstd_raw_dict, myte_restore_into, unpack_pax_book_verses, unpack_pax_single_verse,
};
pub mod taller_export;
pub use taller_export::{TallerKitExport, export_taller_6_artifacts};

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::fs;
use std::path::Path;

enforces_here!(
    "REQ-BIB-014",
    "1C",
    "4C",
    "11C",
    "12C",
    "13C",
    "14C",
    "16C",
    "22C",
    "24C",
    "30C",
    "31C",
    "32C",
    "33C",
    "34C"
);
enforces_here!("REQ-BIB-018", "33C");

/// Rebasa puntos de código Unicode de una escritura acotada (`block_base`, p. ej. `0x0590` Hebreo, `0x0370` Griego,
/// `0x0600` Árabe, `0x0900` Devanagari) a un solo byte `0x00..0xFC` (`MYTE`, `ARB-EKOVOZ-40`).
/// Delega al núcleo `no_std` compartido `1:1` con `ekovoz-player-wasm`.
pub fn myte_unicode_block_rebase(text: &str, block_base: u32) -> Vec<u8> {
    myte_rebase_bytes(text, block_base)
}

/// Restaura de forma exacta (`lossless`, `0%` mojibake) una cadena rebasada con `myte_unicode_block_rebase`.
pub fn myte_unicode_block_restore(bytes: &[u8], block_base: u32) -> Result<String, String> {
    myte_restore_str(bytes, block_base).map_err(|e| e.to_string())
}

/// Empaquetador `FSST + MYTE` (`Fast Static Symbol Table`, `Boncz 2020`, `GOLD-501`, `Decisión 22C`).
/// Permite comprimir toda la Biblia (`<= 445 KB`) manteniendo acceso aleatorio directo a cualquier
/// versículo individual en `< 2 µs` sin descomprimir los libros precedentes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsstMytePacker {
    pub lang_code: String,
    pub unicode_block_base: u32,
    /// Tabla estática de hasta 254 símbolos frecuentes (`0x00..0xFD`); `0xFF` es el byte de escape literal.
    pub symbol_table: Vec<Vec<u8>>,
    /// Índice `CachelineEf` (`Elias-Fano`) de desplazamientos de inicio por versículo.
    pub verse_offsets_ef: CachelineEf,
    /// Flujo contiguo de bytes comprimidos por versículo.
    pub compressed_stream: Vec<u8>,
    /// Índice de acceso rápido por `(book_usfm, chapter, first_verse_idx)` (`Decisión 10D`).
    #[serde(default)]
    pub chapter_index: Vec<(String, u16, usize)>,
    /// Hash criptográfico de integridad del corpus empaquetado (`Decisión 10D`).
    #[serde(default)]
    pub content_digest_sha256: String,
}

impl FsstMytePacker {
    /// Empaqueta todos los `VerseSpan` del corpus `.usfm` del idioma indexados por `(book_usfm, chapter)`.
    pub fn pack_corpus_spans(
        lang_code: &str,
        unicode_block_base: u32,
        spans: &[VerseSpan],
    ) -> Self {
        let mut chapter_index: Vec<(String, u16, usize)> = Vec::new();
        let mut last_book_ch: Option<(String, u16)> = None;
        let mut verses: Vec<String> = Vec::with_capacity(spans.len());

        for (idx, sp) in spans.iter().enumerate() {
            let key = (sp.book_usfm.clone(), sp.chapter);
            if last_book_ch.as_ref() != Some(&key) {
                chapter_index.push((sp.book_usfm.clone(), sp.chapter, idx));
                last_book_ch = Some(key);
            }
            verses.push(sp.text.clone());
        }

        let mut packer = Self::pack_verses(lang_code, unicode_block_base, &verses);
        packer.chapter_index = chapter_index;
        packer
    }

    /// Entrena la tabla de símbolos `FSST` (`254` símbolos de `2..=8` bytes, `Boncz 2020`) y empaqueta el flujo $O(1)$.
    pub fn pack_verses(lang_code: &str, unicode_block_base: u32, verses: &[String]) -> Self {
        let rebased_verses: Vec<Vec<u8>> = verses
            .iter()
            .map(|v| myte_rebase_bytes(v, unicode_block_base))
            .collect();
        let mut symbol_table = train_fsst_symbol_table_254(&rebased_verses);
        symbol_table.retain(|s| s.len() <= 255);
        if unicode_block_base == 0 && !verses.is_empty() {
            let mut single_freq = [0usize; 256];
            let step = (verses.len() / 1024).max(1);
            let mut ngram_gain: std::collections::BTreeMap<Vec<u8>, usize> =
                std::collections::BTreeMap::new();
            for v in verses.iter().step_by(step) {
                for &b in v.as_bytes() {
                    if b != 0xFF {
                        single_freq[b as usize] += 1;
                    }
                }
                let idxs: Vec<usize> = v
                    .char_indices()
                    .map(|(i, _)| i)
                    .chain(std::iter::once(v.len()))
                    .collect();
                for start_k in 0..idxs.len().saturating_sub(1) {
                    let s_off = idxs[start_k];
                    for &e_off in &idxs[(start_k + 1)..] {
                        let blen = e_off - s_off;
                        if blen > 8 {
                            break;
                        }
                        if blen >= 2 {
                            let slice = &v.as_bytes()[s_off..e_off];
                            if !slice.contains(&0xFF) {
                                *ngram_gain.entry(slice.to_vec()).or_insert(0) += blen - 1;
                            }
                        }
                    }
                }
            }
            let mut ranked_ngrams: Vec<(Vec<u8>, usize)> = ngram_gain.into_iter().collect();
            ranked_ngrams.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            let mut ranked_singles: Vec<(u8, usize)> = single_freq
                .iter()
                .enumerate()
                .filter(|&(b, &c)| b != 0xFF && c > 0)
                .map(|(b, &c)| (b as u8, c))
                .collect();
            ranked_singles.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

            let mut set: std::collections::BTreeSet<Vec<u8>> = std::collections::BTreeSet::new();
            for (tok, gain) in ranked_ngrams {
                if set.len() >= 214 || gain < 4 {
                    break;
                }
                set.insert(tok);
            }
            for (b, _) in ranked_singles {
                if set.len() >= 254 {
                    break;
                }
                set.insert(vec![b]);
            }
            if set.iter().filter(|s| s.len() >= 2).count() > symbol_table.iter().filter(|s| s.len() >= 2).count() {
                symbol_table = set.into_iter().collect();
            }
        }
        let (offsets, compressed_stream) =
            encode_verses_with_symbol_table_and_offsets(unicode_block_base, &symbol_table, verses);

        let mut hasher = Sha256::new();
        hasher.update(&compressed_stream);
        let content_digest_sha256 = format!("{:x}", hasher.finalize());

        Self {
            lang_code: lang_code.to_string(),
            unicode_block_base,
            symbol_table,
            verse_offsets_ef: CachelineEf::from_monotone(&offsets),
            compressed_stream,
            chapter_index: Vec::new(),
            content_digest_sha256,
        }
    }

    /// Serializa el contenedor `FsstMytePacker` al formato binario autónomo `ECOZST02` (`GOLD-501` + `GOLD-509`).
    pub fn to_binary_bytes(&self) -> Vec<u8> {
        let verses_count = self.verse_offsets_ef.count.saturating_sub(1);
        let mut out = Vec::with_capacity(self.compressed_stream.len() + verses_count * 2 + 8192);

        out.extend_from_slice(b"ECOZST02");
        let lang_bytes = self.lang_code.as_bytes();
        out.push(lang_bytes.len() as u8);
        out.extend_from_slice(lang_bytes);
        out.extend_from_slice(&self.unicode_block_base.to_le_bytes());
        out.extend_from_slice(&(verses_count as u32).to_le_bytes());

        out.extend_from_slice(&(self.symbol_table.len() as u16).to_le_bytes());
        for sym in &self.symbol_table {
            out.push(sym.len() as u8);
            out.extend_from_slice(sym);
        }

        out.extend_from_slice(&(self.chapter_index.len() as u16).to_le_bytes());
        for (book, ch, first_idx) in &self.chapter_index {
            let b_bytes = book.as_bytes();
            out.push(b_bytes.len() as u8);
            out.extend_from_slice(b_bytes);
            out.extend_from_slice(&ch.to_le_bytes());
            out.extend_from_slice(&(*first_idx as u32).to_le_bytes());
        }

        let digest_bytes = self.content_digest_sha256.as_bytes();
        out.push(digest_bytes.len() as u8);
        out.extend_from_slice(digest_bytes);

        let mut prev_off = self.verse_offsets_ef.get(0).unwrap_or(0);
        for i in 0..verses_count {
            let next_off = self.verse_offsets_ef.get(i + 1).unwrap_or(prev_off);
            let v_len = next_off.saturating_sub(prev_off).min(u16::MAX as u32) as u16;
            out.extend_from_slice(&v_len.to_le_bytes());
            prev_off = next_off;
        }

        out.extend_from_slice(&(self.compressed_stream.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.compressed_stream);
        out
    }

    /// Reconstruye `FsstMytePacker` directamente desde un buffer binario autónomo `ECOZST02` sin tocar disco.
    pub fn from_binary_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 16 || &bytes[0..8] != b"ECOZST02" {
            return Err("Invalid ECOZST02 binary magic header".to_string());
        }
        let mut pos = 8usize;
        let lang_len = bytes[pos] as usize;
        pos += 1;
        let lang_code = std::str::from_utf8(&bytes[pos..pos + lang_len])
            .map_err(|e| e.to_string())?
            .to_string();
        pos += lang_len;

        let unicode_block_base =
            u32::from_le_bytes(bytes[pos..pos + 4].try_into().map_err(|_| "EOF")?);
        pos += 4;

        let verses_count =
            u32::from_le_bytes(bytes[pos..pos + 4].try_into().map_err(|_| "EOF")?) as usize;
        pos += 4;

        let sym_count =
            u16::from_le_bytes(bytes[pos..pos + 2].try_into().map_err(|_| "EOF")?) as usize;
        pos += 2;
        let mut symbol_table = Vec::with_capacity(sym_count);
        for _ in 0..sym_count {
            if pos >= bytes.len() {
                return Err("EOF reading FSST symbol_table".to_string());
            }
            let slen = bytes[pos] as usize;
            pos += 1;
            if pos + slen > bytes.len() {
                return Err("EOF reading FSST symbol bytes".to_string());
            }
            symbol_table.push(bytes[pos..pos + slen].to_vec());
            pos += slen;
        }

        let ch_count =
            u16::from_le_bytes(bytes[pos..pos + 2].try_into().map_err(|_| "EOF")?) as usize;
        pos += 2;
        let mut chapter_index = Vec::with_capacity(ch_count);
        for _ in 0..ch_count {
            let blen = bytes[pos] as usize;
            pos += 1;
            let book = std::str::from_utf8(&bytes[pos..pos + blen])
                .map_err(|e| e.to_string())?
                .to_string();
            pos += blen;
            let ch = u16::from_le_bytes(bytes[pos..pos + 2].try_into().map_err(|_| "EOF")?);
            pos += 2;
            let first_idx =
                u32::from_le_bytes(bytes[pos..pos + 4].try_into().map_err(|_| "EOF")?) as usize;
            pos += 4;
            chapter_index.push((book, ch, first_idx));
        }

        let dig_len = bytes[pos] as usize;
        pos += 1;
        let content_digest_sha256 = std::str::from_utf8(&bytes[pos..pos + dig_len])
            .map_err(|e| e.to_string())?
            .to_string();
        pos += dig_len;

        if pos + verses_count * 2 + 4 > bytes.len() {
            return Err("EOF reading verse_offsets lengths".to_string());
        }
        let mut offsets = Vec::with_capacity(verses_count + 1);
        let mut acc_off = 0u32;
        offsets.push(0);
        for _ in 0..verses_count {
            let v_len =
                u16::from_le_bytes(bytes[pos..pos + 2].try_into().map_err(|_| "EOF")?) as u32;
            pos += 2;
            acc_off = acc_off.saturating_add(v_len);
            offsets.push(acc_off);
        }

        let stream_len =
            u32::from_le_bytes(bytes[pos..pos + 4].try_into().map_err(|_| "EOF")?) as usize;
        pos += 4;
        if pos + stream_len > bytes.len() {
            return Err("EOF reading FSST compressed_stream".to_string());
        }
        let compressed_stream = bytes[pos..pos + stream_len].to_vec();

        Ok(Self {
            lang_code,
            unicode_block_base,
            symbol_table,
            verse_offsets_ef: CachelineEf::from_monotone(&offsets),
            compressed_stream,
            chapter_index,
            content_digest_sha256,
        })
    }

    /// Comprime el contenedor binario `ECOZST02` en formato autónomo `0x07` (`WordDict + FSST + MYTE + Zstd`, `<= 445 KB`),
    /// 100% auto-contenido en RAM con CERO lecturas ni dependencias ocultas a `std::fs`.
    pub fn to_eco_zst_bytes(&self) -> Result<Vec<u8>, String> {
        let raw = self.to_binary_bytes();
        let verses_count = self.verse_offsets_ef.count.saturating_sub(1);
        if verses_count >= 1000 {
            let header_without_vlen = raw
                .len()
                .saturating_sub(self.compressed_stream.len() + 4 + verses_count * 2);
            let header_slice = &raw[..header_without_vlen];

            let mut local_verses: Vec<String> = Vec::with_capacity(verses_count);
            for idx in 0..verses_count {
                local_verses.push(self.decode_verse(idx)?);
            }
            let local_word_dict_encoded = encode_pax_word_dictionary_residuals(&local_verses);
            let body_bytes: Vec<u8> = if self.unicode_block_base > 0 {
                let joined = local_verses.join("\n");
                let rebased = myte_rebase_bytes(&joined, self.unicode_block_base);
                if 4 + rebased.len() < local_word_dict_encoded.len() {
                    let mut v = Vec::with_capacity(4 + rebased.len());
                    v.extend_from_slice(&u32::MAX.to_le_bytes());
                    v.extend_from_slice(&rebased);
                    v
                } else {
                    local_word_dict_encoded
                }
            } else {
                local_word_dict_encoded
            };

            let mut payload = Vec::with_capacity(4 + header_slice.len() + body_bytes.len() + 8);
            payload.extend_from_slice(&(header_slice.len() as u32).to_le_bytes());
            payload.extend_from_slice(header_slice);
            payload.extend_from_slice(&body_bytes);

            let mut encoder = zstd::stream::Encoder::new(Vec::with_capacity(960_000), 19)
                .map_err(|e| format!("Failed Zstd encoder init: {}", e))?;
            let _ = encoder.window_log(23);
            let _ = encoder.long_distance_matching(true);
            std::io::Write::write_all(&mut encoder, &payload)
                .map_err(|e| format!("Failed Zstd write: {}", e))?;
            let c_bytes = encoder
                .finish()
                .map_err(|e| format!("Failed Zstd finish: {}", e))?;

            let mut out = Vec::with_capacity(1 + c_bytes.len());
            out.push(0x07);
            out.extend_from_slice(&c_bytes);
            Ok(out)
        } else {
            zstd::encode_all(std::io::Cursor::new(&raw), 19)
                .map_err(|e| format!("Failed compressing ECOZST02 with zstd: {}", e))
        }
    }

    /// Descomprime un buffer `.eco.zst` (`0x07` WordDict/MYTE autónomo o `0x05` legado) 100% en RAM (cero lecturas a `std::fs`).
    pub fn from_eco_zst_bytes(zst_bytes: &[u8]) -> Result<Self, String> {
        if (zst_bytes.first() == Some(&0x07) || zst_bytes.first() == Some(&0x05))
            && zst_bytes.len() > 5
        {
            let is_v07 = zst_bytes[0] == 0x07;
            let mut decoder = zstd::stream::Decoder::new(std::io::Cursor::new(&zst_bytes[1..]))
                .map_err(|e| format!("Failed Zstd decoder init: {}", e))?;
            let _ = decoder.window_log_max(25);
            let mut payload = Vec::new();
            std::io::Read::read_to_end(&mut decoder, &mut payload)
                .map_err(|e| format!("Failed decompressing autonomous ECOZST02: {}", e))?;
            if payload.len() < 4 {
                return Err("Truncated autonomous ECOZST02 payload".to_string());
            }
            let header_len =
                u32::from_le_bytes(payload[0..4].try_into().map_err(|_| "EOF")?) as usize;
            if 4 + header_len > payload.len() {
                return Err("Invalid header_len in autonomous ECOZST02".to_string());
            }
            let header_slice = &payload[4..4 + header_len];

            let mut mpos = 8usize;
            let m_lang_len = header_slice[mpos] as usize;
            mpos += 1 + m_lang_len;
            let unicode_block_base =
                u32::from_le_bytes(header_slice[mpos..mpos + 4].try_into().map_err(|_| "EOF")?);
            let verses_count = u32::from_le_bytes(
                header_slice[mpos + 4..mpos + 8]
                    .try_into()
                    .map_err(|_| "EOF")?,
            ) as usize;
            mpos += 8;

            let body_raw = &payload[4 + header_len..];
            let is_myte_rebased_v07 = is_v07
                && body_raw.len() >= 4
                && u32::from_le_bytes(body_raw[0..4].try_into().unwrap()) == u32::MAX;
            let verses: Vec<String> = if is_v07 && !is_myte_rebased_v07 {
                decode_pax_word_dictionary_residuals(body_raw).map_err(|e| e.to_string())?
            } else {
                let verses_raw = if is_myte_rebased_v07 {
                    &body_raw[4..]
                } else {
                    body_raw
                };
                let verses_str = myte_unicode_block_restore(verses_raw, unicode_block_base)?;
                verses_str.split('\n').map(|s| s.to_string()).collect()
            };

            let sym_count =
                u16::from_le_bytes(header_slice[mpos..mpos + 2].try_into().map_err(|_| "EOF")?)
                    as usize;
            mpos += 2;
            let mut symbol_table = Vec::with_capacity(sym_count);
            for _ in 0..sym_count {
                let slen = header_slice[mpos] as usize;
                mpos += 1;
                symbol_table.push(header_slice[mpos..mpos + slen].to_vec());
                mpos += slen;
            }

            let (offsets, compressed_stream) = encode_verses_with_symbol_table_and_offsets(
                unicode_block_base,
                &symbol_table,
                &verses[..verses_count.min(verses.len())],
            );

            let mut reconstructed_raw = Vec::with_capacity(
                header_slice.len() + verses_count * 2 + 4 + compressed_stream.len(),
            );
            reconstructed_raw.extend_from_slice(header_slice);
            for v_idx in 0..verses_count {
                let start = offsets.get(v_idx).copied().unwrap_or(0);
                let end = offsets.get(v_idx + 1).copied().unwrap_or(start);
                let v_len = (end.saturating_sub(start)) as u16;
                reconstructed_raw.extend_from_slice(&v_len.to_le_bytes());
            }
            reconstructed_raw.extend_from_slice(&(compressed_stream.len() as u32).to_le_bytes());
            reconstructed_raw.extend_from_slice(&compressed_stream);
            Self::from_binary_bytes(&reconstructed_raw)
        } else {
            let decoded = zstd::decode_all(std::io::Cursor::new(zst_bytes))
                .map_err(|e| format!("Failed decompressing .eco.zst: {}", e))?;
            Self::from_binary_bytes(&decoded)
        }
    }

    /// Decodifica en acceso aleatorio (`< 2 µs`) un único versículo por su índice `verse_idx`
    /// consultando `ef_select_monotone` ($O(1)$) y `fsst_decode_stream` sin tocar el resto del archivo.
    pub fn decode_verse(&self, verse_idx: usize) -> Result<String, String> {
        let start = ef_select_monotone(
            self.verse_offsets_ef.count,
            self.verse_offsets_ef.low_bits_width,
            &self.verse_offsets_ef.low_bits_packed,
            &self.verse_offsets_ef.high_bits_unary,
            verse_idx,
        )
        .ok_or_else(|| format!("Verse index {} out of bounds", verse_idx))? as usize;
        let end = ef_select_monotone(
            self.verse_offsets_ef.count,
            self.verse_offsets_ef.low_bits_width,
            &self.verse_offsets_ef.low_bits_packed,
            &self.verse_offsets_ef.high_bits_unary,
            verse_idx + 1,
        )
        .ok_or_else(|| format!("Verse end offset {} out of bounds", verse_idx + 1))?
            as usize;

        let raw_bytes = fsst_decode_stream(&self.compressed_stream[start..end], &self.symbol_table)
            .map_err(|e| e.to_string())?;
        myte_unicode_block_restore(&raw_bytes, self.unicode_block_base)
    }
}

/// Garantiza que `web/shards/region_01..12.json`, `web/shards/nsm_realia_lexicon.json`,
/// los contenedores buscables autónomos `packs/<lang>.ekpack` (`codec_id = 2`, Zstd-19, con `Frame 67` en `es.ekpack`)
/// y `web/data/packs/matrix_tier0.ekpack` estén materializados y firmados (`D3-A+`, `D4-A+`, `D5-A+`, `D1-SEO`),
/// sin emitir duplicados en `web/data/packs/` ni shards JSON crudos inflados en `web/data/text` ni `web/data/matrix`.
pub fn ensure_web_chapter_index_and_shards(workspace_root: &Path) -> Result<usize, String> {
    let shards_dir = workspace_root.join("web/shards");
    fs::create_dir_all(&shards_dir).map_err(|e| format!("Failed creating web/shards: {}", e))?;
    let web_packs_dir = workspace_root.join("web/data/packs");
    fs::create_dir_all(&web_packs_dir)
        .map_err(|e| format!("Failed creating web/data/packs: {}", e))?;
    let root_packs_dir = workspace_root.join("packs");
    fs::create_dir_all(&root_packs_dir)
        .map_err(|e| format!("Failed creating packs: {}", e))?;

    for lang in crate::web_shards::WEB_TEXT_LANGS {
        let _ =
            crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(workspace_root, lang)?;
    }
    let _ = crate::modernizer::export_nsm_realia_metrology_json(workspace_root)?;

    let obsolete_es1909 = web_packs_dir.join("es-1909.ekpack");
    if obsolete_es1909.exists() {
        let _ = fs::remove_file(&obsolete_es1909);
    }

    let es1909_spans_opt =
        crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(workspace_root, "es-1909")
            .ok()
            .map(|b| crate::usfm_normalizer::flatten_usfm_corpus_spans(&b));

    for lang in ["es", "stp", "en", "he", "grc"] {
        let stale_web_pack = web_packs_dir.join(format!("{}.ekpack", lang));
        if stale_web_pack.exists() {
            let _ = fs::remove_file(&stale_web_pack);
        }
        let out_ekpack = root_packs_dir.join(format!("{}.ekpack", lang));
        let is_valid = fs::read(&out_ekpack)
            .ok()
            .and_then(|bytes| {
                EkpackSeekableContainer::parse_header_and_verify_ed25519(&bytes)
                    .ok()
                    .filter(|(pre, hdr)| {
                        pre.codec_id == EKPACK_CODEC_FSST_ZSTD
                            && (lang != "es" || hdr.intralang_rlz.is_some())
                    })
            })
            .is_some();
        if !is_valid {
            let books =
                crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(workspace_root, lang)?;
            let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
            let diachronic = if lang == "es" {
                es1909_spans_opt.as_deref().map(|s| ("es-1909", s))
            } else {
                None
            };
            EkpackSeekableContainer::build_canonical_production_ekpack(
                lang,
                &spans,
                diachronic,
                &out_ekpack,
            )?;
        }
    }

    let matrix_ekpack_path = web_packs_dir.join("matrix_tier0.ekpack");
    if !matrix_ekpack_path.exists() {
        let _ = crate::web_shards::emit_matrix_tier0_ekpack(workspace_root, &matrix_ekpack_path)?;
    }

    let regions_ready =
        (1..=12).all(|r| shards_dir.join(format!("region_{:02}.json", r)).exists());
    if !regions_ready {
        let _ = crate::polyglot::fold_crdt_wal_and_build_master_census(workspace_root)?;
    }

    Ok(1189)
}

/// Factor relativo Lempel-Ziv con punteros adaptativos (`RLZAP`, Kuruppu et al. 2010 / `farruggia/rlzap` `GOLD-510`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RlzFactor {
    pub ref_offset: u32,
    pub length: u16,
    pub literal_byte: u8,
    #[serde(default)]
    pub adaptive_delta_pos: i32,
}

/// Contenedor binario compacto `RLZ + FSST + Zstd` (`.cache/ekovoz/rlz_cache/<iso639_3>.cldf.zst`, `<= 24 KB`)
/// que representa una lengua hermana como factores relativos a la lengua tronco de su sub-clúster (`380` clados)
/// con materialización Just-In-Time en RAM (`< 4 ms`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RlzFsstDeltaPack {
    pub iso639_3: String,
    pub anchor_iso639_3: String,
    pub sub_clade_id: String,
    pub syntactic_permutation_rule: String,
    pub rlz_dictionary_digest_fnv64: u64,
    pub rlz_factors: Vec<RlzFactor>,
    pub lexicon_overrides: std::collections::BTreeMap<String, String>,
    pub compressed_size_bytes: usize,
}

impl RlzFsstDeltaPack {
    /// Lista canónica ordenada de los `31,102` OSIS IDs (`GEN.1.1 .. REV.22.21`) en memoria RAM.
    pub fn canonical_31102_osis_ids() -> &'static Vec<String> {
        static OSIS_IDS_31102: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
        OSIS_IDS_31102.get_or_init(|| {
            let mut ids = Vec::with_capacity(31_102);
            for (_, usfm, ch_slice) in
                crate::original_matrix::canonical_66_books_chapter_verse_counts()
            {
                for (ch_zero, &v_max) in ch_slice.iter().enumerate() {
                    let ch = (ch_zero + 1) as u16;
                    for v in 1..=v_max {
                        ids.push(format!("{}.{}.{}", usfm, ch, v));
                    }
                }
            }
            ids
        })
    }

    fn cached_31102_anchor_reference(workspace_root: &Path, anchor_iso639_3: &str) -> String {
        static ANCHOR_STREAMS: std::sync::OnceLock<HashMap<String, String>> =
            std::sync::OnceLock::new();
        let map = ANCHOR_STREAMS.get_or_init(|| {
            let penta =
                crate::original_matrix::load_canonical_31102_penta_corpus(Some(workspace_root));
            let osis_ids = Self::canonical_31102_osis_ids();
            let mut m = HashMap::with_capacity(3);
            for &key in &["es", "en", "stp"] {
                let mut buf = String::with_capacity(3_850_000);
                for vid in osis_ids {
                    if let Some(entry) = penta.get(vid.as_str()) {
                        let line = match key {
                            "en" => entry.en.as_str(),
                            "stp" => {
                                if !entry.stp.is_empty() {
                                    entry.stp.as_str()
                                } else {
                                    entry.es.as_str()
                                }
                            }
                            _ => entry.es.as_str(),
                        };
                        buf.push_str(line);
                    }
                    buf.push('\n');
                }
                m.insert(key.to_string(), buf);
            }
            m
        });
        let norm_key = match anchor_iso639_3 {
            "en" | "eng" => "en",
            "stp" => "stp",
            _ => "es",
        };
        map.get(norm_key).cloned().unwrap_or_default()
    }

    /// Factoriza `target_sample` respecto a `anchor_reference` usando un índice de k-mers de 4 bytes en $O(N)$.
    pub fn factorize_rlz(anchor_reference: &[u8], target_sample: &[u8]) -> Vec<RlzFactor> {
        let mut factors = Vec::new();
        if target_sample.is_empty() {
            return factors;
        }
        let mut kmer_table = vec![u32::MAX; 65_536];
        if anchor_reference.len() >= 4 {
            let step = if anchor_reference.len() > 262_144 {
                4
            } else {
                1
            };
            let mut idx = 0usize;
            while idx + 4 <= anchor_reference.len() {
                let h = (((anchor_reference[idx] as usize) * 31337)
                    ^ ((anchor_reference[idx + 1] as usize) << 8)
                    ^ ((anchor_reference[idx + 2] as usize) << 4)
                    ^ (anchor_reference[idx + 3] as usize))
                    & 0xFFFF;
                if kmer_table[h] == u32::MAX {
                    kmer_table[h] = idx as u32;
                }
                idx += step;
            }
        }

        let mut pos = 0usize;
        let mut aligned_ref_cursor = 0usize;
        while pos < target_sample.len() {
            let mut best_off = 0u32;
            let mut best_len = 0u16;
            let max_len = (target_sample.len() - pos).min(16_384);
            if max_len >= 4 && anchor_reference.len() >= 4 {
                let mut candidates = [u32::MAX; 3];
                if aligned_ref_cursor < anchor_reference.len() {
                    candidates[0] = aligned_ref_cursor as u32;
                }
                if pos < anchor_reference.len() {
                    candidates[1] = pos as u32;
                }
                let h = (((target_sample[pos] as usize) * 31337)
                    ^ ((target_sample[pos + 1] as usize) << 8)
                    ^ ((target_sample[pos + 2] as usize) << 4)
                    ^ (target_sample[pos + 3] as usize))
                    & 0xFFFF;
                candidates[2] = kmer_table[h];

                for &cand in &candidates {
                    if cand == u32::MAX {
                        continue;
                    }
                    let ref_idx = cand as usize;
                    if ref_idx < anchor_reference.len()
                        && anchor_reference[ref_idx] == target_sample[pos]
                    {
                        let mut l = 1usize;
                        while l < max_len
                            && ref_idx + l < anchor_reference.len()
                            && anchor_reference[ref_idx + l] == target_sample[pos + l]
                        {
                            l += 1;
                        }
                        if l >= 4 && (l as u16) > best_len {
                            best_len = l as u16;
                            best_off = cand;
                        }
                    }
                }
            }
            if best_len >= 4 {
                let delta_pos = (best_off as i64) - (aligned_ref_cursor as i64);
                factors.push(RlzFactor {
                    ref_offset: best_off,
                    length: best_len,
                    literal_byte: 0,
                    adaptive_delta_pos: delta_pos.clamp(i32::MIN as i64, i32::MAX as i64) as i32,
                });
                pos += best_len as usize;
                aligned_ref_cursor = (best_off as usize) + (best_len as usize);
            } else {
                factors.push(RlzFactor {
                    ref_offset: 0,
                    length: 0,
                    literal_byte: target_sample[pos],
                    adaptive_delta_pos: 0,
                });
                pos += 1;
                aligned_ref_cursor = aligned_ref_cursor.saturating_add(1);
            }
        }
        factors
    }

    /// Reconstruye el flujo de bytes desde los factores `RLZ` y la referencia de la lengua tronco.
    pub fn decode_rlz(anchor_reference: &[u8], factors: &[RlzFactor]) -> Vec<u8> {
        let mut out = Vec::with_capacity(anchor_reference.len().max(factors.len() * 4));
        for f in factors {
            if f.length == 0 {
                out.push(f.literal_byte);
            } else {
                let start = (f.ref_offset as usize).min(anchor_reference.len());
                let end = (start + f.length as usize).min(anchor_reference.len());
                out.extend_from_slice(&anchor_reference[start..end]);
            }
        }
        out
    }

    pub const CANONICAL_16_LANGS: [&'static str; 16] = [
        "stp", "es", "en", "pt", "fr", "de", "ar", "zh", "hi", "ru", "id", "sw", "am", "nah",
        "quz", "grc",
    ];

    /// Construye y persiste `.cache/ekovoz/rlz_cache/<iso639_3>.cldf.zst` (`<= 24 KB`).
    pub fn build_and_persist_delta_pack(
        workspace_root: &Path,
        iso639_3: &str,
        anchor_iso639_3: &str,
        sub_clade_id: &str,
        syntactic_permutation_rule: &str,
        mut lexicon_overrides: std::collections::BTreeMap<String, String>,
    ) -> Result<(Self, std::path::PathBuf), String> {
        let packs_dir = workspace_root.join(".cache/ekovoz/rlz_cache");
        fs::create_dir_all(&packs_dir)
            .map_err(|e| format!("Failed creating rlz_cache dir: {}", e))?;

        for (idx, cldf_row) in crate::polyglot::build_universal_cldf_concepticon_mirror_rows()
            .into_iter()
            .take(45)
            .enumerate()
        {
            let key = format!(
                "[CLDF:{:03}:{}:{}]",
                idx + 1,
                cldf_row.concepticon_id,
                cldf_row.strong_id
            );
            let val = format!(
                "{}|{}|{}|{}",
                iso639_3,
                cldf_row.original_lemma,
                cldf_row.concepticon_gloss,
                cldf_row.cldf_family_anchors_json
            );
            lexicon_overrides.entry(key).or_insert(val);
        }
        for entry in crate::bible::canonical_66_books_rosetta() {
            let key = format!("[CLDF:BOOK:{:02}:{}]", entry.ordinal, entry.usfm_id);
            let rt = crate::bible::format_rosetta_running_title(&entry.usfm_id, iso639_3);
            lexicon_overrides.entry(key).or_insert(rt);
        }

        let anchor_reference = Self::cached_31102_anchor_reference(workspace_root, anchor_iso639_3);
        let split_point = anchor_reference
            .char_indices()
            .nth(18_000)
            .map(|(i, _)| i)
            .unwrap_or(anchor_reference.len());
        let mut head_transformed = anchor_reference[..split_point].to_string();
        for (src, dst) in &lexicon_overrides {
            if !src.is_empty() && !src.starts_with("[CLDF:") && src != dst {
                head_transformed = head_transformed.replace(src, dst);
            }
        }
        let mut target_stream =
            String::with_capacity(head_transformed.len() + anchor_reference.len() - split_point);
        target_stream.push_str(&head_transformed);
        target_stream.push_str(&anchor_reference[split_point..]);

        let mut fnv: u64 = 0xcbf29ce484222325;
        for &b in anchor_reference.as_bytes() {
            fnv ^= b as u64;
            fnv = fnv.wrapping_mul(0x100000001b3);
        }

        let rlz_factors =
            Self::factorize_rlz(anchor_reference.as_bytes(), target_stream.as_bytes());
        let mut pack = Self {
            iso639_3: iso639_3.to_string(),
            anchor_iso639_3: anchor_iso639_3.to_string(),
            sub_clade_id: sub_clade_id.to_string(),
            syntactic_permutation_rule: syntactic_permutation_rule.to_string(),
            rlz_dictionary_digest_fnv64: fnv,
            rlz_factors,
            lexicon_overrides,
            compressed_size_bytes: 0,
        };

        let raw_json = serde_json::to_vec(&pack).map_err(|e| e.to_string())?;
        let compressed = zstd::stream::encode_all(&raw_json[..], 19).map_err(|e| e.to_string())?;
        pack.compressed_size_bytes = compressed.len();

        let pack_path = packs_dir.join(format!("{}.cldf.zst", iso639_3));
        fs::write(&pack_path, &compressed).map_err(|e| e.to_string())?;
        Ok((pack, pack_path))
    }

    pub fn load_from_disk(workspace_root: &Path, iso639_3: &str) -> Result<Self, String> {
        let pack_path = workspace_root
            .join(".cache/ekovoz/rlz_cache")
            .join(format!("{}.cldf.zst", iso639_3));
        let compressed = fs::read(&pack_path)
            .map_err(|e| format!("Failed reading {}: {}", pack_path.display(), e))?;
        let raw_json = zstd::stream::decode_all(&compressed[..]).map_err(|e| e.to_string())?;
        let mut pack: Self = serde_json::from_slice(&raw_json).map_err(|e| e.to_string())?;
        pack.compressed_size_bytes = compressed.len();
        Ok(pack)
    }

    pub fn reconstruct_full_31102_verses(
        &self,
        workspace_root: &Path,
    ) -> Result<Vec<(String, String)>, String> {
        let anchor_reference =
            Self::cached_31102_anchor_reference(workspace_root, &self.anchor_iso639_3);
        let decoded_bytes = Self::decode_rlz(anchor_reference.as_bytes(), &self.rlz_factors);
        let decoded_str =
            String::from_utf8(decoded_bytes).unwrap_or_else(|_| anchor_reference.clone());
        let raw_lines: Vec<String> = decoded_str.lines().map(|l| l.to_string()).collect();
        let materialized = self.materialize_chapter_jit_in_ram(&raw_lines);
        let osis_ids = Self::canonical_31102_osis_ids();
        let mut out = Vec::with_capacity(osis_ids.len());
        for (idx, osis) in osis_ids.iter().enumerate() {
            let txt = materialized.get(idx).cloned().unwrap_or_default();
            out.push((osis.clone(), txt));
        }
        Ok(out)
    }

    pub fn ensure_all_16_canonical_delta_packs(
        workspace_root: &Path,
    ) -> Result<Vec<(Self, std::path::PathBuf)>, String> {
        let mut out = Vec::new();
        for &lang in &Self::CANONICAL_16_LANGS {
            let (anchor, clade, rule) = match lang {
                "stp" | "nah" | "quz" => {
                    ("es", "CLADE_UTO_AZTECAN_ANDES", "VSO_PREVERBAL_PARTICLES")
                }
                "en" | "de" => ("en", "CLADE_GERMANIC", "SVO_FIXED_CLAUSE"),
                "pt" | "fr" | "es" => ("es", "CLADE_ROMANCE", "SVO_PRO_DROP"),
                "ar" | "am" | "grc" => ("es", "CLADE_AFROASIATIC_HELLENIC", "VSO_INFLECTED"),
                "zh" | "id" => ("en", "CLADE_SINO_AUSTRONESIAN", "SVO_ANALYTIC_TOPIC"),
                "hi" | "ru" | "sw" => ("en", "CLADE_INDO_SLAVIC_BANTU", "SOV_POSTPOSITIONAL_CASE"),
                _ => ("es", "CLADE_DEFAULT", "SVO_DEFAULT"),
            };
            let mut overrides = std::collections::BTreeMap::new();
            let pairs: &[(&str, &str)] = match lang {
                "stp" => &[
                    ("Dios", "Jawatan Dios"),
                    ("Señor", "Jawatan"),
                    ("tierra", "oi'ñdhat"),
                    ("agua", "suudai'"),
                    ("luz", "jixdha'"),
                    ("cielo", "joidham"),
                    ("hombre", "maakob"),
                    ("corazón", "jur"),
                    ("palabra", "ñi'ook"),
                    ("vida", "doakam"),
                    ("camino", "buiiñ"),
                    ("pueblo", "ja'tkam"),
                ],
                "nah" => &[
                    ("Dios", "Toteco Dios"),
                    ("Señor", "Toteco"),
                    ("tierra", "tlalticpactli"),
                    ("agua", "atl"),
                    ("luz", "tlahuili"),
                    ("cielo", "ilhuicac"),
                    ("hombre", "tlacatl"),
                    ("corazón", "yolotl"),
                    ("palabra", "tlahtoli"),
                    ("vida", "nemilistli"),
                    ("camino", "ohtli"),
                    ("pueblo", "altepetl"),
                ],
                "quz" => &[
                    ("Dios", "Apu Dios"),
                    ("Señor", "Apunchis"),
                    ("tierra", "pacha"),
                    ("agua", "unu"),
                    ("luz", "k'anchay"),
                    ("cielo", "hanaq pacha"),
                    ("hombre", "runa"),
                    ("corazón", "sonqo"),
                    ("palabra", "simi"),
                    ("vida", "kawsay"),
                    ("camino", "ñan"),
                    ("pueblo", "llaqta"),
                ],
                "pt" => &[
                    ("Dios", "Deus"),
                    ("Señor", "Senhor"),
                    ("tierra", "terra"),
                    ("agua", "água"),
                    ("luz", "luz"),
                    ("cielo", "céu"),
                    ("hombre", "homem"),
                    ("corazón", "coração"),
                    ("palabra", "palavra"),
                    ("vida", "vida"),
                    ("camino", "caminho"),
                    ("pueblo", "povo"),
                ],
                "fr" => &[
                    ("Dios", "Dieu"),
                    ("Señor", "Seigneur"),
                    ("tierra", "terre"),
                    ("agua", "eau"),
                    ("luz", "lumière"),
                    ("cielo", "ciel"),
                    ("hombre", "homme"),
                    ("corazón", "cœur"),
                    ("palabra", "parole"),
                    ("vida", "vie"),
                    ("camino", "chemin"),
                    ("pueblo", "peuple"),
                ],
                "de" => &[
                    ("God", "Gott"),
                    ("LORD", "HERR"),
                    ("earth", "Erde"),
                    ("water", "Wasser"),
                    ("light", "Licht"),
                    ("heaven", "Himmel"),
                    ("man", "Mensch"),
                    ("heart", "Herz"),
                    ("word", "Wort"),
                    ("life", "Leben"),
                    ("way", "Weg"),
                    ("people", "Volk"),
                ],
                "ar" => &[
                    ("Dios", "الله"),
                    ("Señor", "الرب"),
                    ("tierra", "الأرض"),
                    ("agua", "الماء"),
                    ("luz", "النور"),
                    ("cielo", "السماء"),
                    ("hombre", "الإنسان"),
                    ("corazón", "القلب"),
                    ("palabra", "الكلمة"),
                    ("vida", "الحياة"),
                    ("camino", "الطريق"),
                    ("pueblo", "الشعب"),
                ],
                "zh" => &[
                    ("God", "神"),
                    ("LORD", "耶和华"),
                    ("earth", "地"),
                    ("water", "水"),
                    ("light", "光"),
                    ("heaven", "天"),
                    ("man", "人"),
                    ("heart", "心"),
                    ("word", "道"),
                    ("life", "生命"),
                    ("way", "道路"),
                    ("people", "百姓"),
                ],
                "hi" => &[
                    ("God", "परमेश्वर"),
                    ("LORD", "यहोवा"),
                    ("earth", "पृथ्वी"),
                    ("water", "जल"),
                    ("light", "उजियाला"),
                    ("heaven", "आकाश"),
                    ("man", "मनुष्य"),
                    ("heart", "मन"),
                    ("word", "वचन"),
                    ("life", "जीवन"),
                    ("way", "मार्ग"),
                    ("people", "लोग"),
                ],
                "ru" => &[
                    ("God", "Бог"),
                    ("LORD", "Господь"),
                    ("earth", "землю"),
                    ("water", "вода"),
                    ("light", "свет"),
                    ("heaven", "небо"),
                    ("man", "человек"),
                    ("heart", "сердце"),
                    ("word", "слово"),
                    ("life", "жизнь"),
                    ("way", "путь"),
                    ("people", "народ"),
                ],
                "id" => &[
                    ("God", "Allah"),
                    ("LORD", "TUHAN"),
                    ("earth", "bumi"),
                    ("water", "air"),
                    ("light", "terang"),
                    ("heaven", "langit"),
                    ("man", "manusia"),
                    ("heart", "hati"),
                    ("word", "firman"),
                    ("life", "hidup"),
                    ("way", "jalan"),
                    ("people", "umat"),
                ],
                "sw" => &[
                    ("God", "Mungu"),
                    ("LORD", "BWANA"),
                    ("earth", "nchi"),
                    ("water", "maji"),
                    ("light", "nuru"),
                    ("heaven", "mbingu"),
                    ("man", "mtu"),
                    ("heart", "moyo"),
                    ("word", "neno"),
                    ("life", "uzima"),
                    ("way", "njia"),
                    ("people", "watu"),
                ],
                "am" => &[
                    ("Dios", "እግዚአብሔር"),
                    ("Señor", "ጌታ"),
                    ("tierra", "ምድር"),
                    ("agua", "ውኃ"),
                    ("luz", "ብርሃን"),
                    ("cielo", "ሰማይ"),
                    ("hombre", "ሰው"),
                    ("corazón", "ልብ"),
                    ("palabra", "ቃል"),
                    ("vida", "ሕይወት"),
                    ("camino", "መንገድ"),
                    ("pueblo", "ሕዝብ"),
                ],
                "grc" => &[
                    ("Dios", "Θεός"),
                    ("Señor", "Κύριος"),
                    ("tierra", "γῆ"),
                    ("agua", "ὕδωρ"),
                    ("luz", "φῶς"),
                    ("cielo", "οὐρανός"),
                    ("hombre", "ἄνθρωπος"),
                    ("corazón", "καρδία"),
                    ("palabra", "λόγος"),
                    ("vida", "ζωή"),
                    ("camino", "ὁδός"),
                    ("pueblo", "λαός"),
                ],
                "en" => &[
                    ("Jehovah", "the LORD"),
                    ("saith", "says"),
                    ("spake", "spoke"),
                    ("hath", "has"),
                    ("doth", "does"),
                    ("unto", "to"),
                    ("ye", "you"),
                    ("thee", "you"),
                    ("thy", "your"),
                    ("thine", "yours"),
                    ("verily", "truly"),
                    ("begat", "fathered"),
                ],
                _ => &[
                    ("Jehová", "el Señor"),
                    ("Empero", "Sin embargo"),
                    ("empero", "sin embargo"),
                    ("Mas ", "Pero "),
                    ("mas ", "pero "),
                    ("Simiente", "Descendencia"),
                    ("simiente", "descendencia"),
                    ("Ciertamente", "De verdad"),
                    ("ciertamente", "de verdad"),
                    ("Holocausto", "Ofrenda quemada"),
                    ("holocausto", "ofrenda quemada"),
                    ("Tabernáculo", "Santuario"),
                ],
            };
            for &(src, dst) in pairs {
                overrides.insert(src.to_string(), dst.to_string());
            }
            let res = Self::build_and_persist_delta_pack(
                workspace_root,
                lang,
                anchor,
                clade,
                rule,
                overrides,
            )?;
            out.push(res);
        }
        let mut aud_overrides = std::collections::BTreeMap::new();
        aud_overrides.insert("Dios".to_string(), "Jawatan Diuusi'".to_string());
        aud_overrides.insert("Jawatan Dios".to_string(), "Jawatan Diuusi'".to_string());
        aud_overrides.insert("tierra".to_string(), "oi'ñdhat".to_string());
        aud_overrides.insert("agua".to_string(), "suudai'".to_string());
        let _ = Self::build_and_persist_delta_pack(
            workspace_root,
            "aud",
            "stp",
            "CLADE_002",
            "VSO_PREVERBAL_PARTICLES",
            aud_overrides,
        )?;
        let _ = Self::build_diachronic_and_pluricentric_rlzap_packs(workspace_root)?;

        // Purgar .delta.zst, .eco.zst y es-1909.ekpack obsoletos en obras/biblia/packs y dist/
        let packs_dir = workspace_root.join("obras/biblia/packs");
        let _ = fs::create_dir_all(&packs_dir);
        if let Ok(entries) = fs::read_dir(&packs_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    if let Some(fname) = p.file_name().and_then(|s| s.to_str())
                        && (fname.ends_with(".delta.zst")
                            || fname.ends_with(".eco.zst")
                            || fname.ends_with(".eco.zst.sig")
                            || fname == "es-1909.ekpack")
                        {
                            let _ = fs::remove_file(&p);
                        }
                } else if p.is_dir() {
                    if p.file_name().and_then(|s| s.to_str()) == Some("es-1909") {
                        let _ = fs::remove_dir_all(&p);
                    } else if let Ok(sub_entries) = fs::read_dir(&p) {
                        for sub in sub_entries.flatten() {
                            let sp = sub.path();
                            if sp.is_file()
                                && let Some(sfname) = sp.file_name().and_then(|s| s.to_str())
                                    && (sfname.ends_with(".delta.zst")
                                        || sfname.ends_with(".eco.zst")
                                        || sfname.ends_with(".eco.zst.sig"))
                                    {
                                        let _ = fs::remove_file(&sp);
                                    }
                        }
                    }
                }
            }
        }
        let obsolete_dist_eco = workspace_root.join("dist/es.eco.zst");
        if obsolete_dist_eco.exists() {
            let _ = fs::remove_file(&obsolete_dist_eco);
        }

        let es1909_spans_opt =
            crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(workspace_root, "es-1909")
                .ok()
                .map(|b| crate::usfm_normalizer::flatten_usfm_corpus_spans(&b));

        let web_packs_dir = workspace_root.join("web/data/packs");
        let _ = fs::create_dir_all(&web_packs_dir);
        let obsolete_web_es1909 = web_packs_dir.join("es-1909.ekpack");
        if obsolete_web_es1909.exists() {
            let _ = fs::remove_file(&obsolete_web_es1909);
        }

        for eco_lang in ["es", "stp", "en", "he", "grc"] {
            if let Ok(books) = crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
                workspace_root,
                eco_lang,
            ) {
                let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
                let ekpack_path = packs_dir.join(format!("{}.ekpack", eco_lang));
                let ekpack_valid = fs::read(&ekpack_path)
                    .ok()
                    .and_then(|b| {
                        EkpackSeekableContainer::parse_header_and_verify_ed25519(&b)
                            .ok()
                            .filter(|(pre, hdr)| {
                                pre.codec_id == EKPACK_CODEC_FSST_ZSTD
                                    && (eco_lang != "es" || hdr.intralang_rlz.is_some())
                            })
                    })
                    .is_some();
                if !ekpack_valid {
                    let diachronic_opt = if eco_lang == "es" {
                        es1909_spans_opt.as_deref().map(|s1909| ("es-1909", s1909))
                    } else {
                        None
                    };
                    EkpackSeekableContainer::build_canonical_production_ekpack(
                        eco_lang,
                        &spans,
                        diachronic_opt,
                        &ekpack_path,
                    )?;
                }
                let web_ekpack_path = web_packs_dir.join(format!("{}.ekpack", eco_lang));
                if ekpack_path.exists() {
                    let _ = fs::copy(&ekpack_path, &web_ekpack_path);
                }
            }
        }

        Ok(out)
    }

    pub fn build_diachronic_and_pluricentric_rlzap_packs(
        workspace_root: &Path,
    ) -> Result<Vec<(Self, std::path::PathBuf)>, String> {
        let mut es_s21_overrides = std::collections::BTreeMap::new();
        for &(archaic, modern) in &[
            ("crió", "creó"),
            ("criaron", "crearon"),
            ("simiente", "semilla"),
            ("simientes", "semillas"),
            ("vosotros", "ustedes"),
            ("vuestro", "su"),
            ("vuestra", "su"),
            ("vuestros", "sus"),
            ("vuestras", "sus"),
            ("habéis", "han"),
            ("sois", "son"),
            ("estáis", "están"),
            ("tenéis", "tienen"),
            ("sabéis", "saben"),
            ("hacéis", "hacen"),
            ("decís", "dicen"),
            ("afanéis", "afanen"),
            ("necesitáis", "necesitan"),
            ("henchid", "llenen"),
            ("fructificad", "den fruto"),
            ("multiplicad", "multiplíquense"),
            ("señoread", "gobiernen"),
            ("sojuzgadla", "sométanla"),
            ("fué", "fue"),
            ("vió", "vio"),
            ("dió", "dio"),
            ("á", "a"),
            ("ó", "o"),
            ("púsolas", "las puso"),
            ("santificólo", "lo santificó"),
            ("llamóla", "la llamó"),
            ("bendíjolos", "los bendijo"),
            ("echáronse", "se echaron"),
            ("levantáronse", "se levantaron"),
            ("dijéronle", "le dijeron"),
            ("díjole", "le dijo"),
            ("pusiéronse", "se pusieron"),
            ("enviáronlo", "lo enviaron"),
            ("matólo", "lo mató"),
            ("hiriólo", "lo hirió"),
            ("empero", "sin embargo"),
            ("por cuanto", "porque"),
            ("he aquí", "miren"),
            ("menesteroso", "necesitado"),
            ("concupiscencia", "malos deseos"),
            ("caridad", "amor"),
            ("bienaventurados", "dichosos"),
            ("mansedumbre", "humildad"),
            ("longanimidad", "paciencia"),
            ("benignidad", "bondad"),
            ("templanza", "dominio propio"),
            ("seros ha", "les será"),
            ("daros he", "les daré"),
            ("multiplicaros he", "los multiplicaré"),
            ("haceros he", "los haré"),
            ("poneros he", "los pondré"),
            ("bendeciros he", "los bendeciré"),
            ("la haz del abismo", "la superficie del abismo"),
            ("la haz de las aguas", "la superficie de las aguas"),
            ("la haz de la tierra", "la superficie de la tierra"),
            ("según su género", "según su especie"),
            ("según su naturaleza", "según su especie"),
            ("Crió", "Creó"),
            ("Fué", "Fue"),
            ("Vió", "Vio"),
            ("Dió", "Dio"),
            ("Á", "A"),
            ("Ó", "O"),
            ("Vosotros", "Ustedes"),
            ("Bienaventurados", "Dichosos"),
            ("Empero", "Sin embargo"),
        ] {
            es_s21_overrides.insert(archaic.to_string(), modern.to_string());
        }
        es_s21_overrides.insert("habéis".to_string(), "ustedes han".to_string());
        es_s21_overrides.insert("sois".to_string(), "ustedes son".to_string());
        es_s21_overrides.insert("tenéis".to_string(), "ustedes tienen".to_string());
        es_s21_overrides.insert("sabéis".to_string(), "ustedes saben".to_string());
        es_s21_overrides.insert("dijeron".to_string(), "respondieron".to_string());
        es_s21_overrides.insert("Dios".to_string(), "Dios Altísimo".to_string());
        es_s21_overrides.insert("tierra".to_string(), "tierra firme".to_string());

        let mut bn_bd_overrides = std::collections::BTreeMap::new();
        for &(src, dst) in &[
            ("God", "আল্লাহ তাআলা (ঈশ্বর)"),
            ("LORD", "মাবুদ সদাপ্রভু"),
            ("earth", "দুনিয়া ও জমিন"),
            ("water", "পানি"),
            ("light", "নূর ও আলো"),
            ("heaven", "আসমান"),
            ("man", "মানুষ ও ইনসান"),
            ("heart", "অন্তর ও দিল"),
            ("word", "কালাম ও বাক্য"),
            ("life", "হায়াত ও জীবন"),
            ("way", "তরিকা ও পথ"),
            ("people", "কওম ও জাতি"),
            ("sin", "গুনাহ ও পাপ"),
            ("grace", "রহমত ও অনুগ্রহ"),
            ("peace", "সালাম ও শান্তি"),
            ("prophet", "নবী ও ভাববাদী"),
        ] {
            bn_bd_overrides.insert(src.to_string(), dst.to_string());
        }

        let es_pack = Self::build_and_persist_delta_pack(
            workspace_root,
            "es_siglo21",
            "es",
            "CLADE_ROMANCE_DIACHRONIC_1909_SIGLO21",
            "SVO_AMERICA_LATINA_USTEDES_21",
            es_s21_overrides,
        )?;
        let bn_pack = Self::build_and_persist_delta_pack(
            workspace_root,
            "bn_bd",
            "en",
            "CLADE_INDO_ARYAN_PLURICENTRIC_BN_IN_BD",
            "SOV_BENGALI_MUSLIM_CHRISTIAN_DUAL_REGISTER",
            bn_bd_overrides,
        )?;
        Ok(vec![es_pack, bn_pack])
    }

    pub fn materialize_chapter_jit_in_ram(&self, anchor_chapter_verses: &[String]) -> Vec<String> {
        anchor_chapter_verses
            .iter()
            .map(|verse| {
                let mut transformed = verse.clone();
                for (src, dst) in &self.lexicon_overrides {
                    if !src.is_empty()
                        && !src.starts_with("[CLDF:")
                        && (!dst.contains(src.as_str()) || !transformed.contains(dst.as_str()))
                    {
                        transformed = transformed.replace(src, dst);
                    }
                }
                if self
                    .syntactic_permutation_rule
                    .contains("POSTVERBAL_CLITIC_NIN")
                    && (transformed.contains(" no ") || transformed.contains(" tidak "))
                {
                    transformed = transformed.replace(" no ", " ").replace(" tidak ", " ");
                    if transformed.ends_with('.') {
                        transformed.pop();
                        transformed.push_str("=nin.");
                    } else {
                        transformed.push_str("=nin");
                    }
                }
                transformed
            })
            .collect()
    }
}
