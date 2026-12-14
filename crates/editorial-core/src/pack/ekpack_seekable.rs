//! @req[BIB-V2-12] Decisión D3-V2 (3-A+) y D4-V2 (4-A+): Contenedor Autónomo Buscable `.ekpack`
//! (`Zstd Seekable 0x8F92EAB1` + `RFC 8878 Zstd` `codec_id = 2` sellado + `FSST+MYTE` consciente de escritura +
//! vector plano `stride-16` sub-L2 + `Ed25519` 64B + `Frame 67` `RLZ` intra-lengua `<= 195 KB` + `IntegritySeal` atómico).
//! Garantiza 0 lecturas ocultas a `std::fs` durante la decodificación en memoria o en un `tempdir()` vacío.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use crate::pack::ekpack_header_manifest::{
    BOOK_EPISTEMIC_TIERS_LEN, EKPACK_CODEC_FSST_ZSTD, EKPACK_EV3_FLAG_DEV_TEST,
    EKPACK_EV3_FLAG_HAS_FRAME67, EKPACK_EV3_HEADER_LEN, EKPACK_FLAG_HAS_INTRALANG_RLZ_FRAME67,
    EKPACK_SEEKABLE_MAGIC, EKPACK_SKIPPABLE_FRAME_MAGIC, EKPACK_VERSION_V1,
    EkpackBookDirectoryEntry, EkpackDiachronicVariantEntry, EkpackFrame0Header,
    EkpackIntraLangRlzDescriptor, EkpackPreamble32, build_ekpack_v3_binary_signing_message,
    encode_ev3_header_envelope, fsst_symtab_compact_serde, hex_to_bytes_fixed,
    pack_book_epistemic_tiers_17b, pack_ev3_lang_padded,
};
use crate::pack::ekpack_verifier::{
    EM2_META_TRAILER_MAGIC, EkpackVerificationPolicy, MAX_EV3_FRAME0_DECOMPRESSED_BYTES,
    MAX_EV3_META_DECOMPRESSED_BYTES, MAX_EV3_SYMTAB_DECOMPRESSED_BYTES, decompress_zstd_bounded,
    parse_ev3_envelope_and_verify_pre_decompress, sha256_bytes_32,
    verify_ev3_frame67_pre_decompress,
};
use crate::pack::myte_fsst_core::{
    PAX_BOOK_MAGIC_V2, append_raw_zstd_dict_to_symbol_table, extract_zstd_raw_dict,
    fsst_decode_stream, myte_restore_str, pack_pax_book_payload,
    train_global_pax_vocab_and_symbol_table, unicode_block_base_for_lang, unpack_pax_book_verses,
    unpack_pax_single_verse,
};
use crate::signature::{Signer, SigningKeyPolicy, resolve_ekpack_signing_key};
use crate::usfm_normalizer::VerseSpan;

pub type VersePairs = Vec<(String, String)>;
pub type NamedVerseVariant = (String, VersePairs);
pub type RlzVariantDecodeResult = Result<Option<NamedVerseVariant>, String>;

fn compute_books_directory_digest_bytes<'a, I>(entries: I) -> Result<[u8; 32], String>
where
    I: IntoIterator<Item = (&'a str, u32, u16)>,
{
    let mut raw = Vec::with_capacity(1024);
    for (usfm_id, first_verse_ord, verse_count) in entries {
        raw.extend_from_slice(usfm_id.as_bytes());
        raw.push(b':');
        raw.extend_from_slice(&first_verse_ord.to_le_bytes());
        raw.extend_from_slice(&verse_count.to_le_bytes());
        raw.push(b'\n');
    }
    hex_to_bytes_fixed::<32>(&sha256_hex_bytes(&raw))
}
#[path = "ekpack_rlz_dict.rs"]
mod ekpack_rlz_dict;
pub use ekpack_rlz_dict::encode_rfc8878_raw_zstd_frame;
use ekpack_rlz_dict::{
    compress_zstd19_frame, compress_zstd19_frame_with_dict, compute_corpus_digest_hex,
    decode_intralang_rlz_slice_range, decompress_zstd_frame_with_dict,
    encode_intralang_rlz_frame67, sha256_hex_bytes,
};

fn decode_single_verse_record_bytes(
    rec: &[u8],
    symbol_table: &[Vec<u8>],
    unicode_block_base: u32,
) -> Result<(String, String), String> {
    if rec.is_empty() {
        return Err("Empty verse record in .ekpack book payload".to_string());
    }
    let olen = rec[0] as usize;
    if 1 + olen + 2 > rec.len() {
        return Err("Truncated verse OSIS/FSST header in .ekpack book payload".to_string());
    }
    let osis = std::str::from_utf8(&rec[1..1 + olen])
        .map_err(|e| e.to_string())?
        .to_string();
    let flen = u16::from_le_bytes([rec[1 + olen], rec[1 + olen + 1]]) as usize;
    if 1 + olen + 2 + flen > rec.len() {
        return Err("Truncated verse FSST stream in .ekpack book payload".to_string());
    }
    let rebased = fsst_decode_stream(&rec[1 + olen + 2..1 + olen + 2 + flen], symbol_table)
        .map_err(|e| e.to_string())?;
    let text = myte_restore_str(&rebased, unicode_block_base).map_err(|e| e.to_string())?;
    Ok((osis, text))
}

pub struct EkpackSeekableContainer;

impl EkpackSeekableContainer {
    /// Construye en memoria RAM el binario `.ekpack` sellado con `EKPACK_CODEC_FSST_ZSTD` (`codec_id = 2`),
    /// envoltura pre-Zstd `EV3\x01` (`D2-V2LE`) y política de firma externa (`SigningKeyPolicy::ReleaseRequired`, `D1-V2LE`).
    pub fn build_canonical_zstd_bytes(
        lang_code: &str,
        spans: &[VerseSpan],
        optional_diachronic_variant: Option<(&str, &[VerseSpan])>,
    ) -> Result<Vec<u8>, String> {
        Self::build_canonical_zstd_bytes_with_policy(
            lang_code,
            spans,
            optional_diachronic_variant,
            SigningKeyPolicy::ReleaseRequired,
        )
    }

    /// Variante parametrizada por `SigningKeyPolicy` para aislar pruebas dev (`EKPACK-V3-DEV-TEST`) de release.
    pub fn build_canonical_zstd_bytes_with_policy(
        lang_code: &str,
        spans: &[VerseSpan],
        optional_diachronic_variant: Option<(&str, &[VerseSpan])>,
        key_policy: SigningKeyPolicy,
    ) -> Result<Vec<u8>, String> {
        if spans.is_empty() {
            return Err("Cannot build .ekpack from empty VerseSpan slice".to_string());
        }
        let codec_id = EKPACK_CODEC_FSST_ZSTD;
        let block_base = unicode_block_base_for_lang(lang_code);
        let (ev3_lang_len, ev3_lang_padded) = pack_ev3_lang_padded(lang_code)?;
        let tiers_vec = pack_book_epistemic_tiers_17b(lang_code, spans);
        let ev3_tiers: [u8; BOOK_EPISTEMIC_TIERS_LEN] = tiers_vec
            .as_slice()
            .try_into()
            .map_err(|_| "Invalid 17B epistemic tiers length".to_string())?;
        let resolved_key = resolve_ekpack_signing_key(key_policy)?;

        let mut book_groups: Vec<(String, Vec<(String, String)>)> = Vec::with_capacity(66);
        let mut book_pos_map: HashMap<String, usize> = HashMap::new();
        let mut all_pairs: Vec<(String, String)> = Vec::with_capacity(spans.len());
        let mut all_texts: Vec<String> = Vec::with_capacity(spans.len());

        for sp in spans {
            let osis = format!("{}.{}.{}", sp.book_usfm, sp.chapter, sp.verse_start);
            let txt = sp.text.clone();
            all_texts.push(txt.clone());
            all_pairs.push((osis.clone(), txt.clone()));

            if let Some(&b_idx) = book_pos_map.get(&sp.book_usfm) {
                book_groups[b_idx].1.push((osis, txt));
            } else {
                let next_idx = book_groups.len();
                book_pos_map.insert(sp.book_usfm.clone(), next_idx);
                book_groups.push((sp.book_usfm.clone(), vec![(osis, txt)]));
            }
        }

        let content_digest_sha256_hex = compute_corpus_digest_hex(&all_pairs);
        let (word_to_id, mut symbol_table) =
            train_global_pax_vocab_and_symbol_table(&all_texts, block_base);

        let mut cum_stream_bytes: u32 = 0;

        let mut prepared_books: Vec<(String, u32, u16, Vec<u8>)> =
            Vec::with_capacity(book_groups.len());
        let mut dict_samples: Vec<Vec<u8>> = Vec::with_capacity(512);
        let mut cur_verse_ord: u32 = 0;

        for (book_usfm, b_verses) in &book_groups {
            let (raw_book_payload, verse_stream_lens, _dict_sample) =
                pack_pax_book_payload(b_verses, &word_to_id, block_base, cum_stream_bytes);
            for v_len in verse_stream_lens {
                cum_stream_bytes = cum_stream_bytes.saturating_add(v_len);
            }
            for chunk in raw_book_payload.chunks(4096) {
                if chunk.len() >= 128 {
                    dict_samples.push(chunk.to_vec());
                }
            }
            prepared_books.push((
                book_usfm.clone(),
                cur_verse_ord,
                b_verses.len() as u16,
                raw_book_payload,
            ));
            cur_verse_ord += b_verses.len() as u32;
        }

        // SLICE-V2C-15 (DEB-V2C-03 eliminado): entrenamiento compartido Zstd RFC 8878 §5 (`32 KB` crudos)
        // sobre muestras estratificadas de los 66 frames `PAX v2` sin guardia `word_to_id.is_empty()`.
        let raw_dict_candidate: Vec<u8> = if dict_samples.len() >= 16 && spans.len() >= 2000 {
            match zstd::dict::from_samples(&dict_samples, 36_864) {
                Ok(trained) => {
                    let take_len = trained.len().saturating_sub(640).clamp(1, 32_768);
                    let mut tail = trained[trained.len() - take_len..].to_vec();
                    if tail.get(0..4) == Some(&[0x37, 0xA4, 0x30, 0xEC]) {
                        tail.drain(0..4);
                    }
                    tail
                }
                Err(_) => Vec::new(),
            }
        } else {
            Vec::new()
        };
        let raw_dict = append_raw_zstd_dict_to_symbol_table(&mut symbol_table, &raw_dict_candidate);

        let mut encoded_book_frames: Vec<(String, u32, u16, u32, Vec<u8>, String)> =
            Vec::with_capacity(prepared_books.len());
        for (book_usfm, first_ord, v_cnt, raw_book_payload) in prepared_books {
            let decompressed_len = raw_book_payload.len() as u32;
            let compressed_frame = compress_zstd19_frame_with_dict(&raw_book_payload, &raw_dict)?;
            let frame_sha256_hex = sha256_hex_bytes(&compressed_frame);
            encoded_book_frames.push((
                book_usfm,
                first_ord,
                v_cnt,
                decompressed_len,
                compressed_frame,
                frame_sha256_hex,
            ));
        }

        let mut opt_rlz_frame_bytes: Option<(String, String, u32, Vec<u8>)> = None;
        if let Some((var_lang, var_spans)) = optional_diachronic_variant {
            let var_pairs: Vec<(String, String)> = var_spans
                .iter()
                .map(|sp| {
                    (
                        format!("{}.{}.{}", sp.book_usfm, sp.chapter, sp.verse_start),
                        sp.text.clone(),
                    )
                })
                .collect();
            let var_digest_hex = compute_corpus_digest_hex(&var_pairs);
            let f67 = encode_intralang_rlz_frame67(&all_pairs, &var_pairs)?;
            opt_rlz_frame_bytes = Some((
                var_lang.to_string(),
                var_digest_hex,
                var_pairs.len() as u32,
                f67,
            ));
        }

        let mut merkle_leaves: Vec<(String, Vec<u8>)> =
            Vec::with_capacity(encoded_book_frames.len() + 1);
        for (usfm, _, _, _, c_bytes, _) in &encoded_book_frames {
            merkle_leaves.push((usfm.clone(), c_bytes.clone()));
        }
        if let Some((ref vlang, _, _, ref f67_bytes)) = opt_rlz_frame_bytes {
            merkle_leaves.push((format!("RLZ67:{}", vlang), f67_bytes.clone()));
        }
        let leaf_refs: Vec<(&str, &[u8])> = merkle_leaves
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_slice()))
            .collect();
        let merkle_bytes = Signer::compute_edition_merkle_root(&leaf_refs);
        let merkle_root_sha256_hex = merkle_bytes
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();

        let packed_symtab = fsst_symtab_compact_serde::pack_symtab_bytes(&symbol_table);
        let sym_zstd = if packed_symtab.is_empty() {
            Vec::new()
        } else {
            compress_zstd19_frame(&packed_symtab)?
        };
        let sym_sha32 = sha256_bytes_32(&sym_zstd);
        let dir_sha32 = compute_books_directory_digest_bytes(
            encoded_book_frames
                .iter()
                .map(|(usfm, first_ord, v_cnt, _, _, _)| (usfm.as_str(), *first_ord, *v_cnt)),
        )?;
        let f67_sha_opt = match opt_rlz_frame_bytes {
            Some((_, _, _, ref f67_bytes)) => {
                let hex_str = sha256_hex_bytes(f67_bytes);
                let arr = sha256_bytes_32(f67_bytes);
                Some((arr, hex_str))
            }
            None => None,
        };
        let f67_sha32: [u8; 32] = f67_sha_opt.as_ref().map(|x| x.0).unwrap_or([0u8; 32]);

        let mut meta_raw: Vec<u8> =
            Vec::with_capacity(2 + encoded_book_frames.len() * 32 + 5 + 32 + 32 + 32);
        meta_raw.extend_from_slice(&(encoded_book_frames.len() as u16).to_le_bytes());
        for (_, _, _, _, _, f_sha) in &encoded_book_frames {
            let sha32 = hex_to_bytes_fixed::<32>(f_sha)?;
            meta_raw.extend_from_slice(&sha32);
        }
        meta_raw.extend_from_slice(EM2_META_TRAILER_MAGIC);
        let em2_flags: u8 = 0x01 | if f67_sha_opt.is_some() { 0x02 } else { 0x00 };
        meta_raw.push(em2_flags);
        meta_raw.extend_from_slice(&sym_sha32);
        meta_raw.extend_from_slice(&dir_sha32);
        if let Some((ref f67_arr, _)) = f67_sha_opt {
            meta_raw.extend_from_slice(f67_arr);
        }
        let meta_zstd = compress_zstd19_frame(&meta_raw)?;
        let meta_sha32 = sha256_bytes_32(&meta_zstd);
        let meta_zstd_sha256_hex = sha256_hex_bytes(&meta_zstd);

        let build_header_and_frame0 =
            |frame0_len_est: u32| -> Result<(EkpackFrame0Header, Vec<u8>), String> {
                let mut running_offset: u32 = (EkpackPreamble32::SIZE as u32) + frame0_len_est;
                let mut books_dir = Vec::with_capacity(encoded_book_frames.len());
                for (idx, (usfm, first_ord, v_cnt, dec_len, c_bytes, _)) in
                    encoded_book_frames.iter().enumerate()
                {
                    let clen = c_bytes.len() as u32;
                    books_dir.push(EkpackBookDirectoryEntry {
                        book_ord: (idx + 1) as u8,
                        usfm_id: usfm.clone(),
                        first_verse_ord: *first_ord,
                        verse_count: *v_cnt,
                        frame_byte_offset: running_offset,
                        frame_byte_len: clen,
                        decompressed_len: *dec_len,
                        frame_sha256_hex: String::new(),
                    });
                    running_offset += clen;
                }
                let mut diachronic_variants = Vec::new();
                let intralang_rlz =
                    if let Some((ref vlang, ref vsha, vcnt, ref f67_bytes)) = opt_rlz_frame_bytes {
                        let f67_len = f67_bytes.len() as u32;
                        diachronic_variants.push(EkpackDiachronicVariantEntry {
                            variant_code: vlang.clone(),
                            frame_byte_offset: running_offset,
                            frame_byte_len: f67_len,
                            verse_count: vcnt,
                            variant_content_sha256_hex: vsha.clone(),
                        });
                        Some(EkpackIntraLangRlzDescriptor {
                            variant_lang_code: vlang.clone(),
                            base_content_sha256_hex: content_digest_sha256_hex.clone(),
                            variant_content_sha256_hex: vsha.clone(),
                            frame_byte_offset: running_offset,
                            frame_byte_len: f67_len,
                            verse_count: vcnt,
                            frame_sha256_hex: String::new(),
                        })
                    } else {
                        None
                    };
                let hdr = EkpackFrame0Header {
                    lang_code: lang_code.to_string(),
                    codec_id,
                    unicode_block_base: block_base,
                    content_digest_sha256_hex: content_digest_sha256_hex.clone(),
                    fsst_symbol_table: Vec::new(),
                    books: books_dir,
                    intralang_rlz,
                    diachronic_variants,
                    versification_tradition:
                        crate::versification_eng_org::VersificationTradition::for_language(
                            lang_code,
                        )
                        .as_code()
                        .to_string(),
                    book_epistemic_tiers: tiers_vec.clone(),
                    merkle_root_sha256_hex: merkle_root_sha256_hex.clone(),
                    meta_zstd_sha256_hex: meta_zstd_sha256_hex.clone(),
                    ed25519_public_key_hex: String::new(),
                    ed25519_signature_hex: String::new(),
                };
                let hdr_json = serde_json::to_vec(&hdr).map_err(|e| e.to_string())?;
                let f0_zstd = compress_zstd19_frame(&hdr_json)?;
                Ok((hdr, f0_zstd))
            };

        let sym_extra = EKPACK_EV3_HEADER_LEN + 4 + sym_zstd.len() + 4 + meta_zstd.len();
        let (_, frame0_est0) = build_header_and_frame0(0)?;
        let mut f0_envelope_cap = (4 + frame0_est0.len() + sym_extra + 64) as u32;
        let (mut exact_hdr, exact_f0) = {
            let mut converged: Option<(EkpackFrame0Header, Vec<u8>)> = None;
            for _ in 0..8 {
                let (hdr_try, f0_try) = build_header_and_frame0(f0_envelope_cap)?;
                let needed = 4 + f0_try.len() + sym_extra;
                if needed <= f0_envelope_cap as usize {
                    converged = Some((hdr_try, f0_try));
                    break;
                }
                f0_envelope_cap = (needed + 64) as u32;
            }
            converged.ok_or_else(|| "Frame 0 envelope overflow".to_string())?
        };
        let f0_sha32 = sha256_bytes_32(&exact_f0);
        let flags_v3: u8 = if f67_sha_opt.is_some() {
            EKPACK_EV3_FLAG_HAS_FRAME67
        } else {
            0
        } | if resolved_key.is_dev_ephemeral {
            EKPACK_EV3_FLAG_DEV_TEST
        } else {
            0
        };
        let sign_msg = build_ekpack_v3_binary_signing_message(
            resolved_key.is_dev_ephemeral,
            codec_id,
            flags_v3,
            ev3_lang_len,
            &ev3_lang_padded,
            block_base,
            &ev3_tiers,
            &f0_sha32,
            &sym_sha32,
            &meta_sha32,
            &merkle_bytes,
            &f67_sha32,
        );
        let sig = Signer::sign_payload(&resolved_key.keypair, &sign_msg);
        let mut sig_bytes = [0u8; 64];
        sig_bytes.copy_from_slice(sig.as_ref());
        let ev3_hdr = encode_ev3_header_envelope(&crate::pack::ekpack_header_manifest::Ev3HeaderFields {
            flags_v3,
            lang_len: ev3_lang_len,
            lang_padded: &ev3_lang_padded,
            unicode_block_base: block_base,
            book_epistemic_tiers: &ev3_tiers,
            merkle_root: &merkle_bytes,
            frame67_zstd_sha256: &f67_sha32,
            ed25519_sig: &sig_bytes,
        });
        exact_hdr.ed25519_public_key_hex = resolved_key
            .keypair
            .pk
            .as_ref()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        exact_hdr.ed25519_signature_hex = sig_bytes.iter().map(|b| format!("{:02x}", b)).collect();
        exact_hdr.fsst_symbol_table = symbol_table;
        for (b_slot, (_, _, _, _, _, f_sha)) in
            exact_hdr.books.iter_mut().zip(encoded_book_frames.iter())
        {
            b_slot.frame_sha256_hex = f_sha.clone();
        }
        if let (Some(rlz_slot), Some((_, f67_hex))) =
            (exact_hdr.intralang_rlz.as_mut(), f67_sha_opt.as_ref())
        {
            rlz_slot.frame_sha256_hex = f67_hex.clone();
        }
        let mut frame0_envelope = Vec::with_capacity(f0_envelope_cap as usize);
        frame0_envelope.extend_from_slice(&ev3_hdr);
        frame0_envelope.extend_from_slice(&(exact_f0.len() as u32).to_le_bytes());
        frame0_envelope.extend_from_slice(&exact_f0);
        frame0_envelope.extend_from_slice(&(sym_zstd.len() as u32).to_le_bytes());
        frame0_envelope.extend_from_slice(&sym_zstd);
        frame0_envelope.extend_from_slice(&(meta_zstd.len() as u32).to_le_bytes());
        frame0_envelope.extend_from_slice(&meta_zstd);
        frame0_envelope.resize(f0_envelope_cap as usize, 0u8);

        let mut seek_entries: Vec<(u32, u32)> = Vec::with_capacity(exact_hdr.books.len() + 2);
        seek_entries.push((f0_envelope_cap, f0_envelope_cap));
        for b in &exact_hdr.books {
            seek_entries.push((b.frame_byte_len, b.decompressed_len));
        }
        if let Some(ref rlz_desc) = exact_hdr.intralang_rlz {
            seek_entries.push((rlz_desc.frame_byte_len, rlz_desc.verse_count));
        }
        let seek_payload_len = (seek_entries.len() * 8 + 9) as u32;
        let mut seek_footer = Vec::with_capacity(8 + seek_payload_len as usize);
        seek_footer.extend_from_slice(&EKPACK_SKIPPABLE_FRAME_MAGIC.to_le_bytes());
        seek_footer.extend_from_slice(&seek_payload_len.to_le_bytes());
        for (c_sz, d_sz) in &seek_entries {
            seek_footer.extend_from_slice(&c_sz.to_le_bytes());
            seek_footer.extend_from_slice(&d_sz.to_le_bytes());
        }
        seek_footer.extend_from_slice(&(seek_entries.len() as u32).to_le_bytes());
        seek_footer.push(0x00);
        seek_footer.extend_from_slice(&EKPACK_SEEKABLE_MAGIC.to_le_bytes());

        let flags = if opt_rlz_frame_bytes.is_some() {
            EKPACK_FLAG_HAS_INTRALANG_RLZ_FRAME67
        } else {
            0
        };
        let body_frames_len: usize = encoded_book_frames.iter().map(|x| x.4.len()).sum::<usize>()
            + opt_rlz_frame_bytes.as_ref().map(|x| x.3.len()).unwrap_or(0);
        let total_file_bytes =
            (EkpackPreamble32::SIZE + frame0_envelope.len() + body_frames_len + seek_footer.len())
                as u64;

        let preamble = EkpackPreamble32 {
            magic: EKPACK_SEEKABLE_MAGIC,
            version: EKPACK_VERSION_V1,
            codec_id,
            flags,
            frame0_offset: EkpackPreamble32::SIZE as u32,
            frame0_byte_len: f0_envelope_cap,
            total_verses: spans.len() as u32,
            book_count: encoded_book_frames.len() as u16,
            total_file_bytes,
        };

        let mut out = Vec::with_capacity(total_file_bytes as usize);
        out.extend_from_slice(&preamble.to_bytes());
        out.extend_from_slice(&frame0_envelope);
        for (_, _, _, _, c_bytes, _) in encoded_book_frames {
            out.extend_from_slice(&c_bytes);
        }
        if let Some((_, _, _, f67_bytes)) = opt_rlz_frame_bytes {
            out.extend_from_slice(&f67_bytes);
        }
        out.extend_from_slice(&seek_footer);

        debug_assert_eq!(out.len() as u64, total_file_bytes);
        Ok(out)
    }

    /// Constructor canónico sellado de producción (`Decisión 3-A+`, `GOLD-677`, `D1-V2LE`).
    pub fn build_canonical_production_ekpack(
        lang_code: &str,
        spans: &[VerseSpan],
        optional_diachronic_variant: Option<(&str, &[VerseSpan])>,
        out_path: &Path,
    ) -> Result<Vec<u8>, String> {
        Self::build_canonical_production_ekpack_with_policy(
            lang_code,
            spans,
            optional_diachronic_variant,
            out_path,
            SigningKeyPolicy::ReleaseRequired,
        )
    }

    /// Constructor canónico parametrized por `SigningKeyPolicy` con IntegritySeal atómico `.tmp -> sync_all -> verify -> rename`.
    pub fn build_canonical_production_ekpack_with_policy(
        lang_code: &str,
        spans: &[VerseSpan],
        optional_diachronic_variant: Option<(&str, &[VerseSpan])>,
        out_path: &Path,
        key_policy: SigningKeyPolicy,
    ) -> Result<Vec<u8>, String> {
        let resolved_key = resolve_ekpack_signing_key(key_policy)?;
        let verify_policy = if resolved_key.is_dev_ephemeral {
            let mut pk = [0u8; 32];
            pk.copy_from_slice(resolved_key.keypair.pk.as_ref());
            EkpackVerificationPolicy::DevTestWithKey(pk)
        } else {
            EkpackVerificationPolicy::ProductionStrict
        };
        let encoded = Self::build_canonical_zstd_bytes_with_policy(
            lang_code,
            spans,
            optional_diachronic_variant,
            key_policy,
        )?;
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating .ekpack parent dir {:?}: {}", parent, e))?;
        }
        let file_name = out_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("pack.ekpack");
        static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp_path = out_path.with_file_name(format!(
            ".{}.tmp.{}.{}",
            file_name,
            std::process::id(),
            seq
        ));

        {
            let mut file = fs::File::create(&tmp_path).map_err(|e| {
                format!(
                    "Failed creating IntegritySeal temp file {:?}: {}",
                    tmp_path, e
                )
            })?;
            file.write_all(&encoded).map_err(|e| {
                format!(
                    "Failed writing IntegritySeal temp file {:?}: {}",
                    tmp_path, e
                )
            })?;
            file.sync_all().map_err(|e| {
                format!(
                    "Failed fsync on IntegritySeal temp file {:?}: {}",
                    tmp_path, e
                )
            })?;
        }

        let persisted = fs::read(&tmp_path).map_err(|e| {
            format!(
                "Failed re-reading IntegritySeal temp file {:?}: {}",
                tmp_path, e
            )
        })?;
        let verify_res = (|| -> Result<(), String> {
            let (pre, hdr) = Self::parse_header_and_verify_with_policy(&persisted, verify_policy)?;
            if pre.codec_id != EKPACK_CODEC_FSST_ZSTD || hdr.codec_id != EKPACK_CODEC_FSST_ZSTD {
                return Err(
                    "IntegritySeal violation: codec_id != EKPACK_CODEC_FSST_ZSTD (2)".to_string(),
                );
            }
            let decoded =
                Self::decode_all_verses_autonomous_with_policy(&persisted, verify_policy)?;
            if decoded.len() != spans.len() {
                return Err(format!(
                    "IntegritySeal verse count mismatch: decoded={} vs spans={}",
                    decoded.len(),
                    spans.len()
                ));
            }
            if optional_diachronic_variant.is_some() {
                let rlz = Self::decode_intralang_rlz_variant_autonomous_with_policy(
                    &persisted,
                    verify_policy,
                )?
                .ok_or_else(|| "IntegritySeal missing Frame 67 RLZ variant".to_string())?;
                if rlz.1.len() != spans.len() {
                    return Err("IntegritySeal Frame 67 verse count mismatch".to_string());
                }
            }
            Ok(())
        })();

        if let Err(err) = verify_res {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }

        fs::rename(&tmp_path, out_path).map_err(|e| {
            let _ = fs::remove_file(&tmp_path);
            format!(
                "Failed atomic rename IntegritySeal {:?} -> {:?}: {}",
                tmp_path, out_path, e
            )
        })?;

        Ok(persisted)
    }

    /// Parsea `Preamble32 + EV3\x01 + Frame 0` (incl. slice parcial `HTTP 206`) verificando `Ed25519` ANTES de descomprimir `Zstd`.
    pub fn parse_header_and_verify_ed25519(
        prefix_or_full_bytes: &[u8],
    ) -> Result<(EkpackPreamble32, EkpackFrame0Header), String> {
        Self::parse_header_and_verify_with_policy(
            prefix_or_full_bytes,
            EkpackVerificationPolicy::ProductionStrict,
        )
    }

    /// Variante de `parse_header_and_verify_ed25519` parametrizada por `EkpackVerificationPolicy`.
    pub fn parse_header_and_verify_with_policy(
        prefix_or_full_bytes: &[u8],
        policy: EkpackVerificationPolicy,
    ) -> Result<(EkpackPreamble32, EkpackFrame0Header), String> {
        let (preamble, hdr, _ev3) =
            Self::parse_header_ev3_and_verify_with_policy(prefix_or_full_bytes, policy)?;
        Ok((preamble, hdr))
    }

    /// Verifica `EV3\x01` + `Ed25519` previo a `Zstd` y retorna también la envoltura `AuthenticatedEv3Envelope`.
    pub fn parse_header_ev3_and_verify_with_policy(
        prefix_or_full_bytes: &[u8],
        policy: EkpackVerificationPolicy,
    ) -> Result<
        (
            EkpackPreamble32,
            EkpackFrame0Header,
            crate::pack::ekpack_verifier::AuthenticatedEv3Envelope,
        ),
        String,
    > {
        let preamble = EkpackPreamble32::from_bytes(prefix_or_full_bytes)?;
        let f0_start = preamble.frame0_offset as usize;
        let f0_end = f0_start
            .checked_add(preamble.frame0_byte_len as usize)
            .ok_or_else(|| "Frame 0 offset overflow".to_string())?;
        if prefix_or_full_bytes.len() < f0_end
            || (preamble.frame0_byte_len as usize) < EKPACK_EV3_HEADER_LEN + 12
        {
            return Err(format!(
                "Prefix slice ({} B) shorter than EV3 Frame 0 end ({} B)",
                prefix_or_full_bytes.len(),
                f0_end
            ));
        }
        let envelope = &prefix_or_full_bytes[f0_start..f0_end];
        let ev3 =
            parse_ev3_envelope_and_verify_pre_decompress(envelope, preamble.codec_id, policy)?;

        let f0_zstd = &envelope[ev3.f0_zstd_range.0..ev3.f0_zstd_range.1];
        let hdr_json = decompress_zstd_bounded(f0_zstd, MAX_EV3_FRAME0_DECOMPRESSED_BYTES)?;
        let mut hdr: EkpackFrame0Header = serde_json::from_slice(&hdr_json)
            .map_err(|e| format!("Invalid Frame 0 JSON: {}", e))?;

        if hdr.lang_code != ev3.lang_code {
            return Err(
                "SecurityError: Frame 0 lang_code does not match EV3 authenticated lang"
                    .to_string(),
            );
        }
        if hdr.codec_id != preamble.codec_id {
            return Err("SecurityError: Frame 0 codec_id mismatch".to_string());
        }
        if hdr.unicode_block_base != ev3.unicode_block_base {
            return Err(
                "SecurityError: Frame 0 unicode_block_base does not match EV3 envelope".to_string(),
            );
        }
        if hdr.book_epistemic_tiers.as_slice() != ev3.book_epistemic_tiers.as_slice() {
            return Err(
                "SecurityError: Frame 0 book_epistemic_tiers does not match EV3 envelope"
                    .to_string(),
            );
        }
        if hex_to_bytes_fixed::<32>(&hdr.merkle_root_sha256_hex)? != ev3.merkle_root {
            return Err(
                "SecurityError: Frame 0 merkle_root_sha256_hex mismatch against EV3".to_string(),
            );
        }
        if !hdr.meta_zstd_sha256_hex.is_empty()
            && hex_to_bytes_fixed::<32>(&hdr.meta_zstd_sha256_hex)? != ev3.meta_zstd_sha256
        {
            return Err("SecurityError: meta_zstd SHA-256 mismatch against EV3".to_string());
        }

        let meta_zstd = &envelope[ev3.meta_zstd_range.0..ev3.meta_zstd_range.1];
        let meta_raw = decompress_zstd_bounded(meta_zstd, MAX_EV3_META_DECOMPRESSED_BYTES)?;
        if meta_raw.len() < 2 {
            return Err("SecurityError: truncated EM2 metadata payload".to_string());
        }
        let sha_cnt = u16::from_le_bytes([meta_raw[0], meta_raw[1]]) as usize;
        if sha_cnt != hdr.books.len() {
            return Err("SecurityError: EM2 book hash count mismatch".to_string());
        }
        let mut mp = 2usize;
        for b_idx in 0..sha_cnt {
            let sha32 = meta_raw
                .get(mp..mp + 32)
                .ok_or_else(|| "SecurityError: truncated EM2 book SHA-256 table".to_string())?;
            mp += 32;
            if let Some(book_entry) = hdr.books.get_mut(b_idx)
                && book_entry.frame_sha256_hex.is_empty()
            {
                let mut hex_s = String::with_capacity(64);
                for &byte in sha32 {
                    use std::fmt::Write as _;
                    let _ = write!(&mut hex_s, "{:02x}", byte);
                }
                book_entry.frame_sha256_hex = hex_s;
            }
        }
        if meta_raw.get(mp..mp + 4) != Some(EM2_META_TRAILER_MAGIC) || meta_raw.len() <= mp + 4 {
            return Err("SecurityError: missing EM2 trailer in Frame 0 metadata".to_string());
        }
        let flags = meta_raw[mp + 4];
        mp += 5;
        if (flags & 0x01) == 0 || mp + 64 > meta_raw.len() {
            return Err("SecurityError: missing sym/dir integrity digests in EM2".to_string());
        }
        if meta_raw[mp..mp + 32] != ev3.sym_zstd_sha256 {
            return Err(
                "SecurityError: EM2 sym_zstd SHA-256 mismatch against EV3 envelope".to_string(),
            );
        }
        let expected_dir = &meta_raw[mp + 32..mp + 64];
        mp += 64;
        let actual_dir = compute_books_directory_digest_bytes(
            hdr.books
                .iter()
                .map(|b| (b.usfm_id.as_str(), b.first_verse_ord, b.verse_count)),
        )?;
        if actual_dir.as_slice() != expected_dir {
            return Err("SecurityError: Frame 0 books directory SHA-256 mismatch".to_string());
        }
        if ev3.has_frame67 {
            if (flags & 0x02) == 0 || mp + 32 > meta_raw.len() {
                return Err("SecurityError: missing EM2 Frame 67 digest".to_string());
            }
            if meta_raw[mp..mp + 32] != ev3.frame67_zstd_sha256 {
                return Err("SecurityError: Frame 67 EM2 vs EV3 digest mismatch".to_string());
            }
            let rlz = hdr
                .intralang_rlz
                .as_mut()
                .ok_or_else(|| "SecurityError: missing Frame 67 descriptor in JSON".to_string())?;
            let mut hex_s = String::with_capacity(64);
            for &byte in &ev3.frame67_zstd_sha256 {
                use std::fmt::Write as _;
                let _ = write!(&mut hex_s, "{:02x}", byte);
            }
            rlz.frame_sha256_hex = hex_s;
        } else if hdr.intralang_rlz.is_some() {
            return Err("SecurityError: Frame 67 JSON descriptor without EV3 flag".to_string());
        }

        let sym_zstd_slice = &envelope[ev3.sym_zstd_range.0..ev3.sym_zstd_range.1];
        if !sym_zstd_slice.is_empty() {
            let sym_raw =
                decompress_zstd_bounded(sym_zstd_slice, MAX_EV3_SYMTAB_DECOMPRESSED_BYTES)?;
            hdr.fsst_symbol_table = fsst_symtab_compact_serde::unpack_symtab_bytes(&sym_raw)?;
        }

        let pk_bytes = match policy {
            EkpackVerificationPolicy::ProductionStrict => {
                crate::pack::ekpack_header_manifest::SOVEREIGN_EKPACK_V3_PUBLIC_KEY
            }
            EkpackVerificationPolicy::DevTestWithKey(pk) => pk,
        };
        hdr.ed25519_public_key_hex = pk_bytes.iter().map(|b| format!("{:02x}", b)).collect();
        hdr.ed25519_signature_hex = envelope[107..171]
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        hdr.meta_zstd_sha256_hex = ev3
            .meta_zstd_sha256
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();

        Ok((preamble, hdr, ev3))
    }

    /// Decodifica **un único libro** a partir de su slice de bytes (`HTTP 206 Range`) sin leer el resto de la Biblia.
    pub fn decode_single_book_from_range(
        hdr: &EkpackFrame0Header,
        codec_id: u8,
        usfm_id: &str,
        book_frame_bytes: &[u8],
    ) -> Result<Vec<(String, String)>, String> {
        let entry = hdr
            .books
            .iter()
            .find(|b| b.usfm_id.eq_ignore_ascii_case(usfm_id))
            .ok_or_else(|| format!("Book {} not found in .ekpack Frame 0 directory", usfm_id))?;

        let got_sha = sha256_hex_bytes(book_frame_bytes);
        if got_sha != entry.frame_sha256_hex {
            return Err(format!(
                "SecurityError: Book {} frame SHA-256 mismatch (got {}, expected {})",
                usfm_id, got_sha, entry.frame_sha256_hex
            ));
        }

        let raw_dict = extract_zstd_raw_dict(&hdr.fsst_symbol_table);
        let raw_payload = decompress_zstd_frame_with_dict(book_frame_bytes, codec_id, &raw_dict)?;
        if raw_payload.len() < 2 {
            return Err("Truncated book payload".to_string());
        }
        if raw_payload.get(0..2) == Some(&PAX_BOOK_MAGIC_V2) {
            return unpack_pax_book_verses(
                &raw_payload,
                &hdr.fsst_symbol_table,
                hdr.unicode_block_base,
            )
            .map_err(|e| e.to_string());
        }
        let v_count = u16::from_le_bytes([raw_payload[0], raw_payload[1]]) as usize;
        let mut pos = 2usize;
        let mut verses = Vec::with_capacity(v_count);

        for _ in 0..v_count {
            if pos >= raw_payload.len() {
                return Err("EOF reading verse OSIS len".to_string());
            }
            let olen = raw_payload[pos] as usize;
            if pos + 1 + olen + 2 > raw_payload.len() {
                return Err("EOF reading verse OSIS and FSST len".to_string());
            }
            let flen =
                u16::from_le_bytes([raw_payload[pos + 1 + olen], raw_payload[pos + 1 + olen + 1]])
                    as usize;
            let rec_end = pos + 1 + olen + 2 + flen;
            if rec_end > raw_payload.len() {
                return Err("EOF reading verse FSST bytes".to_string());
            }
            let pair = decode_single_verse_record_bytes(
                &raw_payload[pos..rec_end],
                &hdr.fsst_symbol_table,
                hdr.unicode_block_base,
            )?;
            pos = rec_end;
            verses.push(pair);
        }

        Ok(verses)
    }

    /// Decodifica **un único libro** directamente desde un contenedor `.ekpack` en memoria verificando `Ed25519` + `SHA-256`.
    pub fn decode_single_book_from_container(
        ekpack_bytes: &[u8],
        usfm_id: &str,
    ) -> Result<Vec<(String, String)>, String> {
        let (preamble, hdr) = Self::parse_header_and_verify_ed25519(ekpack_bytes)?;
        let entry = hdr
            .books
            .iter()
            .find(|b| b.usfm_id.eq_ignore_ascii_case(usfm_id))
            .ok_or_else(|| format!("Book {} not found in .ekpack Frame 0 directory", usfm_id))?;
        let start = entry.frame_byte_offset as usize;
        let end = start + (entry.frame_byte_len as usize);
        if end > ekpack_bytes.len() {
            return Err(format!("Book {} frame range out of bounds", usfm_id));
        }
        Self::decode_single_book_from_range(
            &hdr,
            preamble.codec_id,
            usfm_id,
            &ekpack_bytes[start..end],
        )
    }

    /// Localiza y decodifica **un único versículo** en acceso plano `stride-16` dentro del frame de su libro
    /// (`ARB-EKOVOZ-107`, D11-V2K+) validando su SHA-256 antes de descomprimir.
    pub fn decode_single_verse_by_ordinal_from_container(
        ekpack_bytes: &[u8],
        global_verse_ordinal: u32,
    ) -> Result<(String, String), String> {
        let (preamble, hdr) = Self::parse_header_and_verify_ed25519(ekpack_bytes)?;
        if global_verse_ordinal >= preamble.total_verses {
            return Err(format!(
                "Verse ordinal {} out of bounds (total_verses={})",
                global_verse_ordinal, preamble.total_verses
            ));
        }
        let b_idx = hdr
            .books
            .binary_search_by(|b| {
                let start = b.first_verse_ord;
                let end = start + (b.verse_count as u32);
                if global_verse_ordinal < start {
                    std::cmp::Ordering::Greater
                } else if global_verse_ordinal >= end {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .map_err(|_| {
                format!(
                    "No book covers global_verse_ordinal={}",
                    global_verse_ordinal
                )
            })?;
        let entry = &hdr.books[b_idx];
        let f_start = entry.frame_byte_offset as usize;
        let f_end = f_start + (entry.frame_byte_len as usize);
        if f_end > ekpack_bytes.len() {
            return Err("Book frame out of bounds".to_string());
        }
        let book_slice = &ekpack_bytes[f_start..f_end];
        let got_sha = sha256_hex_bytes(book_slice);
        if got_sha != entry.frame_sha256_hex {
            return Err(format!(
                "SecurityError: Book {} frame SHA-256 mismatch (got {}, expected {})",
                entry.usfm_id, got_sha, entry.frame_sha256_hex
            ));
        }
        let raw_dict = extract_zstd_raw_dict(&hdr.fsst_symbol_table);
        let raw_payload =
            decompress_zstd_frame_with_dict(book_slice, preamble.codec_id, &raw_dict)?;

        if raw_payload.get(0..2) == Some(&PAX_BOOK_MAGIC_V2) {
            return unpack_pax_single_verse(
                &raw_payload,
                entry.first_verse_ord,
                global_verse_ordinal,
                &hdr.fsst_symbol_table,
                hdr.unicode_block_base,
            )
            .map_err(|e| e.to_string());
        }
        Err("Unsupported legacy non-PAX book payload".to_string())
    }

    /// Decodifica **un único libro** de la variante diacrónica `Frame 67` (`es-1909`) usando únicamente
    /// `Frame 0 + Frame <book> + Frame 67` (`HTTP 206 Range`), verificando el SHA-256 de `Frame 67`.
    pub fn decode_intralang_rlz_book_from_range(
        hdr: &EkpackFrame0Header,
        codec_id: u8,
        usfm_id: &str,
        base_book_frame_bytes: &[u8],
        compressed_frame67_bytes: &[u8],
    ) -> Result<Vec<(String, String)>, String> {
        let entry = hdr
            .books
            .iter()
            .find(|b| b.usfm_id.eq_ignore_ascii_case(usfm_id))
            .ok_or_else(|| format!("Book {} not found in .ekpack Frame 0 directory", usfm_id))?;
        let rlz_desc = hdr.intralang_rlz.as_ref().ok_or_else(|| {
            "SecurityError: missing intralang_rlz descriptor for Frame 67".to_string()
        })?;
        if rlz_desc.frame_sha256_hex.is_empty() {
            return Err("SecurityError: missing authenticated Frame 67 SHA-256 digest".to_string());
        }
        let got_f67_sha = sha256_hex_bytes(compressed_frame67_bytes);
        if got_f67_sha != rlz_desc.frame_sha256_hex {
            return Err(format!(
                "SecurityError: Frame 67 SHA-256 mismatch (got {}, expected {})",
                got_f67_sha, rlz_desc.frame_sha256_hex
            ));
        }
        let base_book_verses =
            Self::decode_single_book_from_range(hdr, codec_id, usfm_id, base_book_frame_bytes)?;
        decode_intralang_rlz_slice_range(
            &base_book_verses,
            entry.first_verse_ord as usize,
            compressed_frame67_bytes,
            codec_id,
        )
    }

    /// Reconstruye los `31,102` versículos en memoria RAM pura (`0` lecturas a `std::fs`) verificando
    /// `Ed25519`, el footer Zstd Seekable `0x8F92EAB1`, cada libro y el `SHA-256` global.
    pub fn decode_all_verses_autonomous(
        ekpack_bytes: &[u8],
    ) -> Result<Vec<(String, String)>, String> {
        Self::decode_all_verses_autonomous_with_policy(
            ekpack_bytes,
            EkpackVerificationPolicy::ProductionStrict,
        )
    }

    pub fn decode_all_verses_autonomous_with_policy(
        ekpack_bytes: &[u8],
        policy: EkpackVerificationPolicy,
    ) -> Result<Vec<(String, String)>, String> {
        if ekpack_bytes.len() < 41 {
            return Err("Truncated .ekpack container".to_string());
        }
        let footer_magic =
            u32::from_le_bytes(ekpack_bytes[ekpack_bytes.len() - 4..].try_into().unwrap());
        if footer_magic != EKPACK_SEEKABLE_MAGIC {
            return Err(format!(
                "Missing Zstd Seekable footer magic 0x{:08X}",
                footer_magic
            ));
        }

        let (preamble, hdr) = Self::parse_header_and_verify_with_policy(ekpack_bytes, policy)?;
        let mut all_verses = Vec::with_capacity(preamble.total_verses as usize);

        for b in &hdr.books {
            let start = b.frame_byte_offset as usize;
            let end = start + (b.frame_byte_len as usize);
            if end > ekpack_bytes.len() {
                return Err(format!("Book {} frame range out of bounds", b.usfm_id));
            }
            let mut b_verses = Self::decode_single_book_from_range(
                &hdr,
                preamble.codec_id,
                &b.usfm_id,
                &ekpack_bytes[start..end],
            )?;
            all_verses.append(&mut b_verses);
        }

        let actual_digest = compute_corpus_digest_hex(&all_verses);
        if actual_digest != hdr.content_digest_sha256_hex {
            return Err(format!(
                "Corpus SHA-256 mismatch: got {}, expected {}",
                actual_digest, hdr.content_digest_sha256_hex
            ));
        }
        Ok(all_verses)
    }

    /// Decodifica `Frame 67` (`RLZ` intra-lengua diacrónico/pluricéntrico) validando su `SHA-256` en `EV3` ANTES de `Zstd`.
    pub fn decode_intralang_rlz_variant_autonomous(
        ekpack_bytes: &[u8],
    ) -> RlzVariantDecodeResult {
        Self::decode_intralang_rlz_variant_autonomous_with_policy(
            ekpack_bytes,
            EkpackVerificationPolicy::ProductionStrict,
        )
    }

    pub fn decode_intralang_rlz_variant_autonomous_with_policy(
        ekpack_bytes: &[u8],
        policy: EkpackVerificationPolicy,
    ) -> RlzVariantDecodeResult {
        let (preamble, hdr, ev3) =
            Self::parse_header_ev3_and_verify_with_policy(ekpack_bytes, policy)?;
        let Some(ref rlz_desc) = hdr.intralang_rlz else {
            return Ok(None);
        };
        let start = rlz_desc.frame_byte_offset as usize;
        let end = start
            .checked_add(rlz_desc.frame_byte_len as usize)
            .ok_or_else(|| "Frame 67 offset overflow".to_string())?;
        if end > ekpack_bytes.len() {
            return Err("Frame 67 byte range out of bounds".to_string());
        }
        let f67_slice = &ekpack_bytes[start..end];
        verify_ev3_frame67_pre_decompress(&ev3, f67_slice)?;

        let base_verses = Self::decode_all_verses_autonomous_with_policy(ekpack_bytes, policy)?;
        let base_sha = compute_corpus_digest_hex(&base_verses);
        if base_sha != rlz_desc.base_content_sha256_hex {
            return Err("Base corpus SHA-256 mismatch before Frame 67 RLZ decode".to_string());
        }
        let var_verses =
            decode_intralang_rlz_slice_range(&base_verses, 0, f67_slice, preamble.codec_id)?;
        let var_sha = compute_corpus_digest_hex(&var_verses);
        if var_sha != rlz_desc.variant_content_sha256_hex {
            return Err(format!(
                "Frame 67 variant SHA-256 mismatch: got {}, expected {}",
                var_sha, rlz_desc.variant_content_sha256_hex
            ));
        }
        Ok(Some((rlz_desc.variant_lang_code.clone(), var_verses)))
    }

    /// Decodifica en una sola pasada los versos base y, si existe `Frame 67` (`intralang_rlz`),
    /// autentica su digest en `EV3` ANTES de descomprimir (`D2-V2LE`, `SLICE-EKO-V2LEA-02`).
    pub fn decode_all_verses_and_rlz_variant(
        ekpack_bytes: &[u8],
    ) -> Result<(VersePairs, Option<NamedVerseVariant>), String> {
        let base_verses = Self::decode_all_verses_autonomous(ekpack_bytes)?;
        let (preamble, hdr, ev3) = Self::parse_header_ev3_and_verify_with_policy(
            ekpack_bytes,
            EkpackVerificationPolicy::ProductionStrict,
        )?;
        let Some(ref rlz_desc) = hdr.intralang_rlz else {
            return Ok((base_verses, None));
        };
        let start = rlz_desc.frame_byte_offset as usize;
        let end = start
            .checked_add(rlz_desc.frame_byte_len as usize)
            .ok_or_else(|| "Frame 67 offset overflow".to_string())?;
        if end > ekpack_bytes.len() {
            return Err("Frame 67 byte range out of bounds".to_string());
        }
        let f67_slice = &ekpack_bytes[start..end];
        verify_ev3_frame67_pre_decompress(&ev3, f67_slice)?;

        let base_sha = compute_corpus_digest_hex(&base_verses);
        if base_sha != rlz_desc.base_content_sha256_hex {
            return Err("Base corpus SHA-256 mismatch before Frame 67 RLZ decode".to_string());
        }
        let var_verses =
            decode_intralang_rlz_slice_range(&base_verses, 0, f67_slice, preamble.codec_id)?;
        let var_sha = compute_corpus_digest_hex(&var_verses);
        if var_sha != rlz_desc.variant_content_sha256_hex {
            return Err(format!(
                "Frame 67 variant SHA-256 mismatch: got {}, expected {}",
                var_sha, rlz_desc.variant_content_sha256_hex
            ));
        }
        Ok((
            base_verses,
            Some((rlz_desc.variant_lang_code.clone(), var_verses)),
        ))
    }
}

#[cfg(test)]
mod v2g_epistemic_tiers_tests {
    use super::*;
    use crate::pack::unpack_book_epistemic_tier_2bit;
    use crate::usfm::UsfmParagraphStyle;

    fn mk_span(book: &str, ch: u16, v: u16, text: &str) -> VerseSpan {
        VerseSpan {
            book_usfm: book.to_string(),
            chapter: ch,
            verse_start: v,
            verse_end: v,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: text.to_string(),
            footnote_glosses: Vec::new(),
        }
    }

    #[test]
    fn book_epistemic_tiers_packs_66_books_into_17_bytes_accurately() {
        let stp_spans = vec![
            mk_span("GEN", 1, 1, "Jix chuꞌm Dios"),
            mk_span("MAT", 1, 1, "Jir naꞌp gu libro"),
        ];
        let packed_stp = pack_book_epistemic_tiers_17b("stp", &stp_spans);
        assert_eq!(packed_stp.len(), BOOK_EPISTEMIC_TIERS_LEN);
        assert_eq!(unpack_book_epistemic_tier_2bit(&packed_stp, 0), 0b10); // GEN in stp = Tier 2 OT Synth
        assert_eq!(unpack_book_epistemic_tier_2bit(&packed_stp, 39), 0b01); // MAT in stp = Tier 1 Human NT
        assert_eq!(unpack_book_epistemic_tier_2bit(&packed_stp, 65), 0b11); // REV missing in partial slice = Tier 4 Unattested

        let he_spans = vec![mk_span("GEN", 1, 1, "בְּרֵאשִׁית בָּרָא אֱלֹהִים")];
        let packed_he = pack_book_epistemic_tiers_17b("he", &he_spans);
        assert_eq!(unpack_book_epistemic_tier_2bit(&packed_he, 0), 0b00); // GEN in he = Tier 0 Autograph
    }
}
