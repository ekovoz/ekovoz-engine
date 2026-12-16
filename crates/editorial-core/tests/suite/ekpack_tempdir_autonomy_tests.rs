//! @req[BIB-V2-12] Prueba Material de Aislamiento Físico `.ekpack` Sellado (`codec_id = 2`) en `tempdir()` vacío (`0` `std::fs` externos).

use editorial_core::pack::{
    EKPACK_CODEC_FSST_ZSTD, EKPACK_SEEKABLE_MAGIC, EkpackSeekableContainer,
    EkpackVerificationPolicy, FsstMytePacker,
};
use editorial_core::signature::{SigningKeyPolicy, ephemeral_dev_public_key_bytes};
use editorial_core::usfm_normalizer::{
    flatten_usfm_corpus_spans, load_or_hydrate_language_usfm_corpus,
};
use std::fs;

#[test]
#[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
fn test_ekpack_seekable_decodes_31102_in_empty_tempdir_and_rlz_intralang() {
    let workspace_root = editorial_core::language::resolve_workspace_root();

    let es_books = load_or_hydrate_language_usfm_corpus(&workspace_root, "es")
        .expect("Load verified Spanish USFM corpus");
    let es1909_books = load_or_hydrate_language_usfm_corpus(&workspace_root, "es-1909")
        .expect("Load verified Spanish 1909 USFM corpus");

    let es_spans = flatten_usfm_corpus_spans(&es_books);
    let es1909_spans = flatten_usfm_corpus_spans(&es1909_books);
    assert_eq!(es_spans.len(), 31_102);
    assert_eq!(es1909_spans.len(), 31_102);

    // 1. Aislar únicamente `es.ekpack` construido mediante `build_canonical_production_ekpack_with_policy` en un `tempdir()` vacío
    let isolated_dir =
        std::env::temp_dir().join(format!("ekovoz_ekpack_isolated_{}", std::process::id()));
    let _ = fs::remove_dir_all(&isolated_dir);
    fs::create_dir_all(&isolated_dir).expect("Create isolated empty tempdir");
    let isolated_pack_path = isolated_dir.join("es.ekpack");

    let written_bytes = EkpackSeekableContainer::build_canonical_production_ekpack_with_policy(
        "es",
        &es_spans,
        Some(("es-1909", &es1909_spans)),
        &isolated_pack_path,
        SigningKeyPolicy::EphemeralDevOnly,
    )
    .expect("Build sealed Zstd es.ekpack with Frame 67 RLZ via IntegritySeal");

    assert_eq!(
        fs::read_dir(&isolated_dir).unwrap().count(),
        1,
        "Tempdir must contain ONLY es.ekpack and zero leftover .tmp or external dictionaries"
    );

    let isolated_bytes = fs::read(&isolated_pack_path).expect("Read isolated es.ekpack");
    assert_eq!(isolated_bytes.len(), written_bytes.len());
    let _ = fs::remove_dir_all(&isolated_dir);

    assert!(
        EkpackSeekableContainer::parse_header_and_verify_ed25519(&isolated_bytes).is_err(),
        "Production strict verifier MUST reject dev-signed .ekpack"
    );

    // 2. Verificar magic Zstd Seekable 0x8F92EAB1, codec_id == 2 sellado y firma Ed25519 en dominio DEV
    let dev_policy = EkpackVerificationPolicy::DevTestWithKey(ephemeral_dev_public_key_bytes());
    let (preamble, hdr) =
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&isolated_bytes, dev_policy)
            .expect("Verify Frame 0 Ed25519 dev-domain signature");
    assert_eq!(preamble.magic, EKPACK_SEEKABLE_MAGIC);
    assert_eq!(preamble.codec_id, EKPACK_CODEC_FSST_ZSTD);
    assert_eq!(hdr.codec_id, EKPACK_CODEC_FSST_ZSTD);
    assert_eq!(preamble.book_count, 66);
    assert_eq!(preamble.total_verses, 31_102);
    let autonomous_end = hdr
        .books
        .last()
        .map(|b| (b.frame_byte_offset + b.frame_byte_len) as usize)
        .unwrap_or(isolated_bytes.len());
    assert!(
        autonomous_end <= editorial_core::bible_constants::MAX_ECO_ZST_PACK_BYTES,
        "D3-A+ / D4-A+: Autonomous 66-book es.ekpack must fit <= MAX_ECO_ZST_PACK_BYTES ({} B), got {} B",
        editorial_core::bible_constants::MAX_ECO_ZST_PACK_BYTES,
        autonomous_end
    );
    let rlz67 = hdr
        .intralang_rlz
        .as_ref()
        .expect("es.ekpack must carry Frame 67 es-1909 RLZ");
    assert!(
        (rlz67.frame_byte_len as usize) <= editorial_core::pack::MAX_INTRALANG_RLZ_FRAME67_BYTES,
        "D4-A+: Frame 67 RLZ must fit <= 195,000 B, got {} B",
        rlz67.frame_byte_len
    );

    // Rechazo determinista al invertir 1 solo bit de la cabecera firmada o forzar codec_id=1 (LZ4 retirado)
    let mut tampered = isolated_bytes.clone();
    tampered[38] ^= 0x01;
    assert!(
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&tampered, dev_policy)
            .is_err(),
        "Flipping 1 bit in Frame 0 EV3 envelope must fail Ed25519 verification"
    );
    let mut legacy_codec = isolated_bytes.clone();
    legacy_codec[6] = 1;
    assert!(
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&legacy_codec, dev_policy)
            .is_err(),
        "Legacy codec_id=1 (LZ4) must be deterministically rejected"
    );

    // 3. Salto O(1) CachelineEf (`verse_offsets_ef`) hacia versículos individuales sin escaneo lineal
    for &ord in &[0u32, 1, 1532, 13_940, 23_145, 31_101] {
        let (_pre_v, hdr_v) =
            EkpackSeekableContainer::parse_header_and_verify_with_policy(&isolated_bytes, dev_policy)
                .unwrap();
        let entry = hdr_v
            .books
            .iter()
            .find(|b| ord >= b.first_verse_ord && ord < b.first_verse_ord + b.verse_count as u32)
            .unwrap();
        let b_verses = EkpackSeekableContainer::decode_single_book_from_range(
            &hdr_v,
            EKPACK_CODEC_FSST_ZSTD,
            &entry.usfm_id,
            &isolated_bytes[entry.frame_byte_offset as usize
                ..(entry.frame_byte_offset + entry.frame_byte_len) as usize],
        )
        .expect("O(1) book frame decode");
        let v_txt = &b_verses[(ord - entry.first_verse_ord) as usize].1;
        assert_eq!(v_txt, &es_spans[ord as usize].text);
    }

    // 4. Decodificación parcial HTTP 206 Range de 1 solo libro (`PSA` = 2,461 versículos) + `Frame 67` de 1 solo libro (`ROM`)
    let psa_entry = hdr
        .books
        .iter()
        .find(|b| b.usfm_id == "PSA")
        .expect("PSA entry in Frame 0");
    let psa_start = psa_entry.frame_byte_offset as usize;
    let psa_end = psa_start + (psa_entry.frame_byte_len as usize);
    let psa_verses = EkpackSeekableContainer::decode_single_book_from_range(
        &hdr,
        preamble.codec_id,
        "PSA",
        &isolated_bytes[psa_start..psa_end],
    )
    .expect("Decode single book PSA from range slice");
    assert_eq!(psa_verses.len(), 2461);
    assert!(psa_verses[0].0.starts_with("PSA.1.1"));

    let rlz_desc = hdr.intralang_rlz.as_ref().expect("Frame 67 descriptor");
    assert!(
        rlz_desc.frame_byte_len <= 195_000,
        "D4-A+: Intra-language diachronic RLZ Frame 67 must fit <= 195,000 B, got {} B",
        rlz_desc.frame_byte_len
    );
    let rom_entry = hdr
        .books
        .iter()
        .find(|b| b.usfm_id == "ROM")
        .expect("ROM entry");
    let rom_base_slice = &isolated_bytes[rom_entry.frame_byte_offset as usize
        ..(rom_entry.frame_byte_offset + rom_entry.frame_byte_len) as usize];
    let f67_slice = &isolated_bytes[rlz_desc.frame_byte_offset as usize
        ..(rlz_desc.frame_byte_offset + rlz_desc.frame_byte_len) as usize];
    let rom_1909 = EkpackSeekableContainer::decode_intralang_rlz_book_from_range(
        &hdr,
        preamble.codec_id,
        "ROM",
        rom_base_slice,
        f67_slice,
    )
    .expect("Decode single book ROM of es-1909 from Frame 67 range");
    assert_eq!(rom_1909.len(), rom_entry.verse_count as usize);
    assert_eq!(
        rom_1909[0].1,
        es1909_spans[rom_entry.first_verse_ord as usize].text
    );

    // 5. Decodificación autónoma de los 31,102 versículos completos + Frame 67 completo con paridad 1:1 exacta
    let decoded_all =
        EkpackSeekableContainer::decode_all_verses_autonomous_with_policy(&isolated_bytes, dev_policy)
            .expect("Decode all 31,102 verses autonomously in pure RAM");
    assert_eq!(decoded_all.len(), 31_102);
    for idx in [0usize, 1, 500, 15_500, 23_145, 31_101] {
        assert_eq!(decoded_all[idx].1, es_spans[idx].text);
    }

    let (var_lang, var_verses) =
        EkpackSeekableContainer::decode_intralang_rlz_variant_autonomous_with_policy(
            &isolated_bytes,
            dev_policy,
        )
        .expect("Decode Frame 67 RLZ")
        .expect("Some(es-1909)");
    assert_eq!(var_lang, "es-1909");
    assert_eq!(var_verses.len(), 31_102);
    for idx in [0usize, 2, 1024, 20_000, 31_101] {
        assert_eq!(var_verses[idx].1, es1909_spans[idx].text);
    }

    // 6. Compatibilidad en RAM de FsstMytePacker sin archivos `.eco.zst` en disco
    let packer = FsstMytePacker::pack_corpus_spans("es", 0, &es_spans);
    let eco_bytes = packer
        .to_eco_zst_bytes()
        .expect("In-RAM FsstMytePacker roundtrip");
    assert_eq!(eco_bytes[0], 0x07);
    let unpacked_eco = FsstMytePacker::from_eco_zst_bytes(&eco_bytes).expect("Unpack 0x07 in RAM");
    assert_eq!(unpacked_eco.decode_verse(0).unwrap(), es_spans[0].text);
    assert_eq!(
        unpacked_eco.decode_verse(31_101).unwrap(),
        es_spans[31_101].text
    );
}
