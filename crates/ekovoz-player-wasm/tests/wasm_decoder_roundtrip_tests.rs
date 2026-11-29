//! @req[BIB-V2-14] Prueba material de ida y vuelta para el decodificador WASM `.ekpack` sellado
//! (`FSST + MYTE + Zstd codec_id=2` vía `ruzstd` + `CachelineEf` $\mathcal{O}(1)$ + `Frame 67` `RLZ` + `Ed25519` 1-bit flip reject)
//! y el pelado óptico `LT/RaptorQ` (`K <= 50`).

use editorial_core::pack::{
    EKPACK_CODEC_FSST_ZSTD, EKPACK_EV3_HEADER_LEN, EkpackSeekableContainer,
    EkpackVerificationPolicy,
};
use editorial_core::signature::{Signer, SigningKeyPolicy, ephemeral_dev_public_key_bytes};
use editorial_core::usfm_normalizer::VerseSpan;
use ekovoz_player_wasm::{
    decode_ekpack_book_frame_in_place, decode_ekpack_rlz_book_in_place,
    decode_ekpack_verse_by_ordinal, decode_ekpack_verse_by_ordinal_with_key,
    decode_ekpack_zstd_frame_in_place, parse_ekpack_frame0_light, typeset_tanda_pdf_in_place,
    verify_ed25519_compact_in_place, wasm_alloc, wasm_free,
};
use qr_stream_receiver_wasm::{
    encode_fountain_lt_packets, peel_lt_fountain_packet_in_place, reset_lt_fountain_session,
};

#[test]
fn test_wasm_ekpack_decoder_and_lt_peeling_roundtrip() {
    let spans = vec![
        VerseSpan {
            book_usfm: "GEN".to_string(),
            chapter: 1,
            verse_start: 1,
            verse_end: 1,
            text: "En el principio creó Dios los cielos y la tierra.".to_string(),
            style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            footnote_glosses: Vec::new(),
        },
        VerseSpan {
            book_usfm: "GEN".to_string(),
            chapter: 1,
            verse_start: 2,
            verse_end: 2,
            text: "Y la tierra estaba desordenada y vacía, y el Espíritu de Dios se movía sobre la faz de las aguas.".to_string(),
            style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            footnote_glosses: Vec::new(),
        },
        VerseSpan {
            book_usfm: "PSA".to_string(),
            chapter: 23,
            verse_start: 1,
            verse_end: 1,
            text: "El Señor es mi pastor; nada me faltará.".to_string(),
            style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            footnote_glosses: Vec::new(),
        },
        VerseSpan {
            book_usfm: "ROM".to_string(),
            chapter: 1,
            verse_start: 1,
            verse_end: 1,
            text: "Pablo, siervo de Jesucristo, llamado a ser apóstol, apartado para el evangelio de Dios.".to_string(),
            style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            footnote_glosses: Vec::new(),
        },
    ];

    let mut spans_1909 = spans.clone();
    spans_1909[2].text = "Jehová es mi pastor; nada me faltará.".to_string();

    let ekpack_bytes = EkpackSeekableContainer::build_canonical_zstd_bytes_with_policy(
        "es",
        &spans,
        Some(("es-1909", &spans_1909)),
        SigningKeyPolicy::EphemeralDevOnly,
    )
    .expect("Must build valid EV3 .ekpack with EKPACK_CODEC_FSST_ZSTD + Frame 67");

    // 1. Verificar firma Ed25519 efímera real y rechazo ante alteración de 1 solo bit
    let kp = Signer::generate_keypair();
    let msg = b"EKPACK-V3-DEV-TEST:es:roundtrip_test";
    let sig = Signer::sign_payload(&kp, msg);
    let ok = unsafe {
        verify_ed25519_compact_in_place(
            kp.pk.as_ref().as_ptr(),
            msg.as_ptr(),
            msg.len(),
            sig.as_ref().as_ptr(),
        )
    };
    assert_eq!(ok, 1, "Valid RFC 8032 Ed25519 signature must return 1");

    let mut bad_sig = *sig;
    bad_sig[31] ^= 0x01;
    let rejected_sig = unsafe {
        verify_ed25519_compact_in_place(
            kp.pk.as_ref().as_ptr(),
            msg.as_ptr(),
            msg.len(),
            bad_sig.as_ptr(),
        )
    };
    assert_eq!(
        rejected_sig, 0,
        "1-bit flip in Ed25519 signature must be rejected"
    );

    // 2. Transmitir el `.ekpack` completo sobre el canal óptico Fountain LT/RaptorQ (K = 24 <= 50)
    let transfer_id = 0xE70B_2026_0014u64;
    let k_blocks = 24u16;
    let droplets = encode_fountain_lt_packets(transfer_id, &ekpack_bytes, k_blocks, 18);
    assert_eq!(reset_lt_fountain_session(transfer_id, k_blocks as u32), 1);

    let mut recovered_buf = vec![0u8; ekpack_bytes.len() + 256];
    let mut recovered_len: i32 = 0;
    for (idx, pkt) in droplets.iter().enumerate() {
        if idx < (k_blocks as usize) && idx % 4 == 1 {
            continue;
        }
        let res = unsafe {
            peel_lt_fountain_packet_in_place(
                transfer_id,
                pkt.packet_id as u32,
                k_blocks as u32,
                ekpack_bytes.len() as u32,
                pkt.xor_payload.as_ptr(),
                pkt.xor_payload.len(),
                recovered_buf.as_mut_ptr(),
                recovered_buf.len(),
            )
        };
        assert!(res >= 0, "Peeling C-ABI must not error");
        if res > 0 {
            recovered_len = res;
            break;
        }
    }
    assert_eq!(recovered_len as usize, ekpack_bytes.len());
    let recovered_ekpack = &recovered_buf[..recovered_len as usize];
    assert_eq!(recovered_ekpack, ekpack_bytes.as_slice());

    // 3. Rechazar firma dev en camino productivo estricto y verificar decodificación EV3 dev-key pre-Zstd
    let dev_pk = ephemeral_dev_public_key_bytes();
    assert!(
        decode_ekpack_verse_by_ordinal(recovered_ekpack, 0).is_err(),
        "Production strict EV3 verifier must reject dev-domain test pack"
    );
    for (ord, expected_osis, expected_sub) in [
        (0u32, "GEN.1.1", "En el principio creó Dios"),
        (2u32, "PSA.23.1", "nada me faltará"),
        (3u32, "ROM.1.1", "Pablo, siervo de Jesucristo"),
    ] {
        let (osis, txt) = decode_ekpack_verse_by_ordinal_with_key(recovered_ekpack, ord, &dev_pk, true)
            .expect("EV3 dev-domain verse decode must succeed");
        assert_eq!(osis, expected_osis);
        assert!(txt.contains(expected_sub));
    }

    // Mutar `unicode_block_base` y forzar `sym_zstd_len == 0` -> EV3 debe rechazar ANTES de Zstd
    let mut bad_ubase = recovered_ekpack.to_vec();
    bad_ubase[32 + 22] ^= 0x04;
    assert!(decode_ekpack_verse_by_ordinal_with_key(&bad_ubase, 0, &dev_pk, true).is_err());

    let mut bad_sym = recovered_ekpack.to_vec();
    let f0_off = u32::from_le_bytes(bad_sym[12..16].try_into().unwrap()) as usize;
    let f0_pos = f0_off + EKPACK_EV3_HEADER_LEN;
    let actual_f0_len = u32::from_le_bytes(bad_sym[f0_pos..f0_pos + 4].try_into().unwrap()) as usize;
    let sym_len_pos = f0_pos + 4 + actual_f0_len;
    bad_sym[sym_len_pos..sym_len_pos + 4].copy_from_slice(&0u32.to_le_bytes());
    assert!(decode_ekpack_verse_by_ordinal_with_key(&bad_sym, 0, &dev_pk, true).is_err());

    // 4. Decodificar `Frame 0` + `Frame <PSA>` (`Zstd-19`) + `Frame 67` (`es-1909`) vía `zstd_rfc8878_tiny` C-ABI
    let f0_slice = &recovered_ekpack[f0_pos + 4..f0_pos + 4 + actual_f0_len];

    let mut f0_json = vec![0u8; 65_536];
    let f0_written = unsafe {
        decode_ekpack_zstd_frame_in_place(
            f0_slice.as_ptr(),
            f0_slice.len(),
            f0_json.as_mut_ptr(),
            f0_json.len(),
        )
    };
    assert!(f0_written > 0);
    let hdr = parse_ekpack_frame0_light(&f0_json[..f0_written as usize]).unwrap();
    let psa_entry = hdr.books.iter().find(|b| b.usfm_id == "PSA").unwrap();
    let psa_slice = &recovered_ekpack[psa_entry.frame_byte_offset as usize
        ..(psa_entry.frame_byte_offset + psa_entry.frame_byte_len) as usize];

    let sym_len = u32::from_le_bytes(
        recovered_ekpack[sym_len_pos..sym_len_pos + 4]
            .try_into()
            .unwrap(),
    ) as usize;
    let sym_blob = &recovered_ekpack[sym_len_pos + 4..sym_len_pos + 4 + sym_len];
    let mut book_out = vec![0u8; 1024];
    let b_written = unsafe {
        decode_ekpack_book_frame_in_place(
            psa_slice.as_ptr(),
            psa_slice.len(),
            EKPACK_CODEC_FSST_ZSTD as u32,
            sym_blob.as_ptr(),
            sym_blob.len(),
            hdr.unicode_block_base,
            book_out.as_mut_ptr(),
            book_out.len(),
        )
    };
    assert!(b_written > 0);
    let psa_decoded = std::str::from_utf8(&book_out[..b_written as usize]).unwrap();
    assert_eq!(
        psa_decoded,
        "PSA.23.1\tEl Señor es mi pastor; nada me faltará."
    );

    let (_, full_hdr) = EkpackSeekableContainer::parse_header_and_verify_with_policy(
        recovered_ekpack,
        EkpackVerificationPolicy::DevTestWithKey(dev_pk),
    )
    .unwrap();
    let rlz_desc = full_hdr.intralang_rlz.unwrap();
    let f67_slice = &recovered_ekpack[rlz_desc.frame_byte_offset as usize
        ..(rlz_desc.frame_byte_offset + rlz_desc.frame_byte_len) as usize];
    let mut psa_1909_out = vec![0u8; 1024];
    let rlz_written = unsafe {
        decode_ekpack_rlz_book_in_place(
            book_out.as_ptr(),
            b_written as usize,
            psa_entry.first_verse_ord,
            f67_slice.as_ptr(),
            f67_slice.len(),
            psa_1909_out.as_mut_ptr(),
            psa_1909_out.len(),
        )
    };
    assert!(rlz_written > 0);
    let psa_1909_str = std::str::from_utf8(&psa_1909_out[..rlz_written as usize]).unwrap();
    assert_eq!(
        psa_1909_str,
        "PSA.23.1\tJehová es mi pastor; nada me faltará."
    );
}

#[test]
fn test_wasm_typeset_tanda_with_subsetted_fontfile2() {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let font_path = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .join("assets")
        .join("fonts")
        .join("CharisSIL-Regular.ttf");
    let font_bytes = std::fs::read(&font_path).expect("Must read CharisSIL-Regular.ttf");
    let text = "GEN 1:1 En el principio creó Dios los cielos y la tierra.\nJHN 1:1 Gu' xoi'kam na tu' nii'ñ.";

    let f_ptr = wasm_alloc(font_bytes.len());
    let t_ptr = wasm_alloc(text.len());
    let out_cap = 256 * 1024;
    let out_ptr = wasm_alloc(out_cap);
    unsafe {
        std::slice::from_raw_parts_mut(f_ptr, font_bytes.len()).copy_from_slice(&font_bytes);
        std::slice::from_raw_parts_mut(t_ptr, text.len()).copy_from_slice(text.as_bytes());
    }
    let written = unsafe {
        typeset_tanda_pdf_in_place(
            f_ptr,
            font_bytes.len(),
            t_ptr,
            text.len(),
            2,
            0,
            0,
            95,
            50,
            out_ptr,
            out_cap,
        )
    };
    assert!(written > 1024, "Expected subsetted /FontFile2 PDF > 1 KB, got {written}");
    let pdf_slice = unsafe { std::slice::from_raw_parts(out_ptr, written) };
    let lossy = String::from_utf8_lossy(pdf_slice);
    assert!(lossy.starts_with("%PDF-1.7"));
    assert!(lossy.contains("/FontFile2 6 0 R"));
    assert!(lossy.contains("/ToUnicode 7 0 R"));
    assert!(lossy.contains("/W [ 0 ["));
    assert!(lossy.ends_with("%%EOF\n"));
    unsafe {
        wasm_free(f_ptr, font_bytes.len());
        wasm_free(t_ptr, text.len());
        wasm_free(out_ptr, out_cap);
    }
}
