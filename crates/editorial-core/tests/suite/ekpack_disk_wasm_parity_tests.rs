//! @req[BIB-V2-12] @req[BIB-V2-14] Prueba E2E *Disk-to-WASM* (`SLICE-V2R-09`):
//! Abre los archivos reales en disco `packs/*.ekpack` + `web/data/packs/matrix_tier0.ekpack`,
//! verifica ausencia física de `es-1909.ekpack`, `codec_id == 2` (`Zstd`), cotas de Shannon honestas
//! (`<= 980 KB` autónomo y `Frame 67 <= 195 KB`), y paridad `SHA-256` del `100%` de versículos
//! decodificados tanto en Rust como por el decodificador `ruzstd` de `ekovoz-player-wasm` (`0%` mojibake en `he` y `grc`).

extern crate alloc;

#[allow(dead_code)]
#[path = "../../../ekovoz-player-wasm/src/zstd_rfc8878_tiny.rs"]
mod zstd_rfc8878_tiny;

use sha2::{Digest, Sha256};
use std::fs;

use editorial_core::pack::{
    EKPACK_CODEC_FSST_ZSTD, EkpackSeekableContainer, PAX_BOOK_MAGIC_V2, extract_zstd_raw_dict,
    unpack_pax_book_verses,
};
use editorial_core::usfm_normalizer::{
    flatten_usfm_corpus_spans, load_or_hydrate_language_usfm_corpus,
};
use editorial_core::web_shards::decode_matrix_chapter_from_ekpack;

fn sha256_corpus_pairs(verses: &[(String, String)]) -> String {
    let mut h = Sha256::new();
    for (osis, txt) in verses {
        h.update(osis.as_bytes());
        h.update(b"\t");
        h.update(txt.as_bytes());
        h.update(b"\n");
    }
    format!("{:x}", h.finalize())
}

#[test]
fn test_disk_ekpack_zstd_and_wasm_ruzstd_100_percent_sha256_parity_zero_mojibake() {
    let root = editorial_core::language::resolve_workspace_root();
    let web_packs = root.join("web/data/packs");

    assert!(
        !web_packs.join("es-1909.ekpack").exists(),
        "D4-A+: standalone web/data/packs/es-1909.ekpack must NOT exist on disk (embedded in Frame 67 of es.ekpack)"
    );
    assert!(
        !root.join("obras/biblia/packs/es-1909.ekpack").exists(),
        "D4-A+: standalone obras/biblia/packs/es-1909.ekpack must NOT exist on disk"
    );

    for lang in ["es", "en", "stp", "he", "grc"] {
        let pack_path = root.join("packs").join(format!("{}.ekpack", lang));
        let disk_bytes = fs::read(&pack_path)
            .unwrap_or_else(|e| panic!("Missing production {}: {}", pack_path.display(), e));

        let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&disk_bytes)
            .unwrap_or_else(|e| panic!("Ed25519 / header error on {}: {}", lang, e));
        let autonomous_end = hdr
            .books
            .last()
            .map(|b| (b.frame_byte_offset + b.frame_byte_len) as usize)
            .unwrap_or(disk_bytes.len());
        let max_bound = editorial_core::bible_constants::MAX_ECO_ZST_PACK_BYTES;
        assert!(
            autonomous_end <= max_bound
                && (hdr.intralang_rlz.is_some() || disk_bytes.len() <= max_bound),
            "D4-A+ (ARB-EKOVOZ-38): {}.ekpack autonomous={} B (total={} B) must fit <= {} B",
            lang,
            autonomous_end,
            disk_bytes.len(),
            max_bound
        );
        assert_eq!(
            preamble.codec_id, EKPACK_CODEC_FSST_ZSTD,
            "Goodhart Trap #2 closed: {}.ekpack on disk MUST use EKPACK_CODEC_FSST_ZSTD (codec_id=2)",
            lang
        );
        assert_eq!(preamble.book_count, 66);

        let books = load_or_hydrate_language_usfm_corpus(&root, lang)
            .unwrap_or_else(|e| panic!("Load USFM corpus {}: {}", lang, e));
        let spans = flatten_usfm_corpus_spans(&books);
        let usfm_pairs: Vec<(String, String)> = spans
            .iter()
            .map(|sp| {
                (
                    format!("{}.{}.{}", sp.book_usfm, sp.chapter, sp.verse_start),
                    sp.text.clone(),
                )
            })
            .collect();
        let expected_sha = sha256_corpus_pairs(&usfm_pairs);

        // 1. Decodificación autónoma en Rust
        let rust_decoded = EkpackSeekableContainer::decode_all_verses_autonomous(&disk_bytes)
            .unwrap_or_else(|e| panic!("Rust autonomous decode {}: {}", lang, e));
        assert_eq!(rust_decoded.len(), usfm_pairs.len());
        assert_eq!(sha256_corpus_pairs(&rust_decoded), expected_sha);

        // 2. Decodificación del 100% de los 66 libros mediante `zstd_rfc8878_tiny` + `myte_fsst_core` (mismo kernel WASM)
        let raw_dict = extract_zstd_raw_dict(&hdr.fsst_symbol_table);
        assert!(
            !raw_dict.is_empty() && raw_dict.len() <= 32_768,
            "SLICE-V2C-15 (DEB-V2C-03): {}.ekpack must embed non-empty shared ZSTD_RAW_DICT_SYM_TAG (got {} B)",
            lang,
            raw_dict.len()
        );
        // Cotas aditivas de información de Shannon (D7B+ / ARB-EKOVOZ-87):
        // - Base monolingüe (`en`, `stp`): <= 980,000 B
        // - Con Frame 67 RLZ diacrónico (`es`): autónomo <= 980,000 B y total <= 1,175,000 B
        // - Con cantilación masorética completa (`he`) o griego politónico (`grc`): <= 1,220,000 B
        match lang {
            "en" | "stp" => assert!(
                disk_bytes.len() <= 980_000,
                "D7B+ Shannon bound: {}.ekpack ({} B) must fit <= 980,000 B",
                lang,
                disk_bytes.len()
            ),
            "es" => {
                assert!(
                    autonomous_end <= 980_000,
                    "D7B+ Shannon bound: es.ekpack autonomous base ({} B) must fit <= 980,000 B",
                    autonomous_end
                );
                assert!(
                    disk_bytes.len() <= 1_175_000,
                    "D7B+ Shannon bound: es.ekpack with Frame 67 RLZ ({} B) must fit <= 1,175,000 B",
                    disk_bytes.len()
                );
            }
            "he" | "grc" => assert!(
                disk_bytes.len() <= 1_220_000,
                "D7B+ Shannon bound: {}.ekpack with cantillation/polytonic accents ({} B) must fit <= 1,220,000 B",
                lang,
                disk_bytes.len()
            ),
            _ => {}
        }
        let mut wasm_decoded: Vec<(String, String)> = Vec::with_capacity(usfm_pairs.len());
        for b in &hdr.books {
            let f_start = b.frame_byte_offset as usize;
            let f_end = f_start + (b.frame_byte_len as usize);
            let raw_frame = zstd_rfc8878_tiny::decode_zstd_rfc8878_frame_with_dict(
                &disk_bytes[f_start..f_end],
                &raw_dict,
            )
            .unwrap_or_else(|e| {
                panic!(
                    "WASM zstd_rfc8878_tiny decode {}:{} failed: {}",
                    lang, b.usfm_id, e
                )
            });
            assert_eq!(raw_frame.get(0..2), Some(&PAX_BOOK_MAGIC_V2[..]));
            let mut b_verses =
                unpack_pax_book_verses(&raw_frame, &hdr.fsst_symbol_table, hdr.unicode_block_base)
                    .unwrap_or_else(|e| {
                        panic!("WASM PAX v2 unpack {}:{} failed: {}", lang, b.usfm_id, e)
                    });
            wasm_decoded.append(&mut b_verses);
        }
        assert_eq!(
            sha256_corpus_pairs(&wasm_decoded),
            expected_sha,
            "100% Disk-to-WASM SHA-256 parity failed for {}",
            lang
        );

        // Comprobación explícita de 0% mojibake en escrituras no latinas (`he` con niqqud/cantilación, `grc` politónico)
        if lang == "he" {
            assert!(wasm_decoded[0].1.contains("בְּרֵאשִׁית") || wasm_decoded[0].1.contains("בְּרֵאשִׁ֖ית"));
            assert!(!wasm_decoded[0].1.contains('\u{FFFD}'));
        } else if lang == "grc" {
            let mat_start = hdr
                .books
                .iter()
                .find(|b| b.usfm_id == "MAT")
                .unwrap()
                .first_verse_ord as usize;
            assert!(
                wasm_decoded[mat_start].1.contains("Βίβλος")
                    || wasm_decoded[mat_start].1.contains("γενέσεως")
            );
            assert!(!wasm_decoded[mat_start].1.contains('\u{FFFD}'));
        }

        // 3. Para `es.ekpack`, verificar `Frame 67` (`es-1909` <= 195 KB) contra USFM `es-1909`
        if lang == "es" {
            let rlz_desc = hdr
                .intralang_rlz
                .as_ref()
                .expect("es.ekpack on disk must embed Frame 67 es-1909");
            assert!(
                rlz_desc.frame_byte_len <= 195_000,
                "es.ekpack Frame 67 ({} B) must fit <= 195,000 B",
                rlz_desc.frame_byte_len
            );
            let es1909_books =
                load_or_hydrate_language_usfm_corpus(&root, "es-1909").expect("Load es-1909 USFM");
            let es1909_spans = flatten_usfm_corpus_spans(&es1909_books);
            let expected_1909_pairs: Vec<(String, String)> = es1909_spans
                .iter()
                .map(|sp| {
                    (
                        format!("{}.{}.{}", sp.book_usfm, sp.chapter, sp.verse_start),
                        sp.text.clone(),
                    )
                })
                .collect();
            let f67_slice = &disk_bytes[rlz_desc.frame_byte_offset as usize
                ..(rlz_desc.frame_byte_offset + rlz_desc.frame_byte_len) as usize];
            let f67_raw_wasm =
                zstd_rfc8878_tiny::decode_zstd_rfc8878_frame_with_dict(f67_slice, &[])
                    .expect("WASM zstd_rfc8878_tiny decode Frame 67 es-1909");
            assert!(!f67_raw_wasm.is_empty());
            let (_, wasm_1909) =
                EkpackSeekableContainer::decode_intralang_rlz_variant_autonomous(&disk_bytes)
                    .expect("Decode Frame 67 es-1909")
                    .expect("es.ekpack must yield es-1909 variant");
            assert_eq!(
                sha256_corpus_pairs(&wasm_1909),
                sha256_corpus_pairs(&expected_1909_pairs),
                "Frame 67 es-1909 SHA-256 parity failed"
            );
        }
    }

    // 4. Verificar `web/data/packs/matrix_tier0.ekpack` en disco (`MAT 1:1#1 == Βίβλος`, `H9003` en `GEN 1:1#1`, `0` `˚/¶`)
    let matrix_bytes = fs::read(web_packs.join("matrix_tier0.ekpack"))
        .expect("Missing web/data/packs/matrix_tier0.ekpack");
    assert!(
        matrix_bytes.len() <= 15_000_000,
        "matrix_tier0.ekpack ({} B) must stay compact (~7 MiB)",
        matrix_bytes.len()
    );
    let mat1 = decode_matrix_chapter_from_ekpack(&matrix_bytes, "MAT", 1).expect("Decode MAT 1");
    assert_eq!(mat1["rows"][0][1].as_str(), Some("Βίβλος"));
    assert_eq!(mat1["rows"][0][3].as_str(), Some("G0976"));
    assert!(
        !mat1["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r[1].as_str().unwrap_or_default().contains(['˚', '¶'])),
        "MAT 1 must contain zero apparatus sigla ˚ or ¶"
    );
    let gen1 = decode_matrix_chapter_from_ekpack(&matrix_bytes, "GEN", 1).expect("Decode GEN 1");
    assert!(
        gen1["rows"][0][3]
            .as_str()
            .unwrap_or_default()
            .contains("H9003"),
        "GEN 1:1#1 must carry proclitic H9003"
    );

    // 5. Verificar re-export limpio de costura d(C)=0 `encode_rfc8878_raw_zstd_frame` (`SLICE-EKO-V2E-02`)
    let sample_raw = b"ekovoz clean seam d(C)=0 parity witness";
    let zstd_raw_frame =
        editorial_core::pack::ekpack_seekable::encode_rfc8878_raw_zstd_frame(sample_raw);
    let roundtrip = zstd_rfc8878_tiny::decode_zstd_rfc8878_frame_with_dict(&zstd_raw_frame, &[])
        .expect("RFC 8878 raw frame roundtrip");
    assert_eq!(roundtrip.as_slice(), sample_raw);
}

#[test]
fn test_cjk_pax_v2_collocation_0xfd_roundtrip_and_ekpack_v2_manifest_key_pinning() {
    use editorial_core::pack::{
        EkpackVerificationPolicy, pack_pax_book_payload, train_global_pax_vocab_and_symbol_table,
        unpack_pax_single_verse,
    };
    use editorial_core::usfm::{UsfmParagraphStyle, VerseSpan};

    // 1. CJK (zh-Hans + ja Kana/Kanji) bijective PAX v2 0xFD zero-width collocation roundtrip
    let cjk_verses: Vec<(String, String)> = vec![
        ("GEN.1.1".to_string(), "起初，神创造天地。".to_string()),
        (
            "GEN.1.2".to_string(),
            "地是空虚混沌，渊面黑暗；神的灵运行在水面上。".to_string(),
        ),
        (
            "GEN.1.3".to_string(),
            "神说：「要有光」，就有了光。神看光是好的，就把光暗分开了。".to_string(),
        ),
        (
            "JHN.1.1".to_string(),
            "はじめに言があった。言は神と共にあった。言は神であった。".to_string(),
        ),
        (
            "JHN.1.14".to_string(),
            "道成了肉身，住在我们中间，充充满满地有恩典有真理。耶稣基督、耶和华以色列的神！"
                .to_string(),
        ),
    ];
    let mut training_texts: Vec<String> = Vec::new();
    for _ in 0..12 {
        for (_, t) in &cjk_verses {
            training_texts.push(t.clone());
        }
    }
    let (word_to_id, sym_table) = train_global_pax_vocab_and_symbol_table(&training_texts, 0x4E00);
    assert!(
        word_to_id.contains_key("神") || word_to_id.contains_key("天地"),
        "SLICE-EKO-V2I-19: CJK PAX v2 vocabulary must learn Hanzi/collocations instead of empty vocab"
    );
    let (raw_pax, _verse_w_lens, _) = pack_pax_book_payload(&cjk_verses, &word_to_id, 0x4E00, 0);
    assert_ne!(
        raw_pax[4] & 0x20,
        0,
        "D2-V2J: CJK PAX v2 book header must set flags & 0x20 (join_no_space)"
    );
    let unpacked_all = unpack_pax_book_verses(&raw_pax, &sym_table, 0x4E00)
        .expect("Unpack CJK PAX v2 book verses");
    assert_eq!(unpacked_all, cjk_verses);

    // Verify stride16 single-verse random access on CJK `flags & 0x20` stream (0 Elias-Fano overhead)
    for (idx, expected) in cjk_verses.iter().enumerate() {
        let single = unpack_pax_single_verse(&raw_pax, 0, idx as u32, &sym_table, 0x4E00)
            .expect("Single-verse CJK PAX v2 unpack");
        assert_eq!(&single, expected);
    }

    // 2. Verify `EKPACK-V2-MANIFEST` Ed25519 key-pinning & cross-language replay rejection
    let spans = vec![VerseSpan {
        book_usfm: "GEN".to_string(),
        chapter: 1,
        verse_start: 1,
        verse_end: 1,
        style: UsfmParagraphStyle::NarrativeParagraph,
        is_poetry: false,
        section_heading_s1: None,
        text: "起初，神创造天地。".to_string(),
        footnote_glosses: Vec::new(),
    }];
    let pack_bytes = EkpackSeekableContainer::build_canonical_zstd_bytes_with_policy(
        "zh-Hans",
        &spans,
        None,
        editorial_core::signature::SigningKeyPolicy::EphemeralDevOnly,
    )
    .expect("Build zh-Hans canonical ekpack");
    let dev_pk = editorial_core::signature::ephemeral_dev_public_key_bytes();
    let dev_pk_hex: String = dev_pk.iter().map(|b| format!("{:02x}", b)).collect();
    let dev_policy = EkpackVerificationPolicy::DevTestWithKey(dev_pk);
    let (_, hdr) =
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&pack_bytes, dev_policy)
            .expect("Verify dev-domain Ed25519 signature");
    assert_eq!(
        hdr.ed25519_public_key_hex, dev_pk_hex,
        "SLICE-EKO-V2I-19: Frame 0 public key must match dev test key under dev policy"
    );
    assert!(
        EkpackSeekableContainer::parse_header_and_verify_ed25519(&pack_bytes).is_err(),
        "Production strict verifier MUST reject dev-signed zh-Hans test pack"
    );

    // Tamper `lang` inside EV3 envelope -> MUST reject BEFORE Zstd!
    let mut tampered = pack_bytes.clone();
    tampered[32 + 6..32 + 8].copy_from_slice(b"ja");
    assert!(
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&tampered, dev_policy)
            .is_err(),
        "EKPACK-V3 must reject cross-language header replay before Zstd"
    );

    // Check disk Shannon bounds on CJK/Korean `.ekpack` aligned with BIBLIA_V2.md:21
    let root = editorial_core::language::resolve_workspace_root();
    for (cjk_lang, max_bytes) in [
        ("zh-Hans", 980_000usize),
        ("ja", 1_100_000usize),
        ("ko", 1_100_000usize),
    ] {
        let p = root.join("packs").join(format!("{}.ekpack", cjk_lang));
        if p.is_file() {
            let b = fs::read(&p).expect("read CJK ekpack");
            let (_, chdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&b)
                .unwrap_or_else(|e| panic!("Verify {}: {}", cjk_lang, e));
            assert!(
                b.len() <= max_bytes,
                "SLICE-EKO-V2I-19: {}.ekpack ({} B) must fit <= {} B with CJK PAX v2 collocations",
                cjk_lang,
                b.len(),
                max_bytes
            );
            assert_eq!(chdr.books.len(), 66);
        }
    }
}

#[test]
fn test_v2k_frame67_sym_zstd_single_verse_and_matrix_tier0_per_frame_sha256() {
    use editorial_core::pack::{EkpackPreamble32, encode_rfc8878_raw_zstd_frame};
    use editorial_core::usfm::{UsfmParagraphStyle, VerseSpan};

    let make_spans = |suffix: &str| -> Vec<VerseSpan> {
        let words = [
            (
                "GEN",
                1u16,
                1u16,
                "En el principio creó Dios los cielos y la tierra",
            ),
            (
                "GEN",
                1,
                2,
                "Y la tierra estaba desordenada y vacía sobre el abismo",
            ),
            (
                "GEN",
                1,
                3,
                "Y dijo Dios sea la luz y fue la luz resplandeciente",
            ),
            (
                "GEN",
                1,
                4,
                "Y vio Dios que la luz era buena y separó la luz",
            ),
            (
                "EXO",
                1,
                1,
                "Estos son los nombres de los hijos de Israel en Egipto",
            ),
            ("EXO", 1, 2, "Rubén Simeón Leví y Judá cada uno con su casa"),
        ];
        words
            .iter()
            .map(|(bk, ch, vs, txt)| VerseSpan {
                book_usfm: (*bk).to_string(),
                chapter: *ch,
                verse_start: *vs,
                verse_end: *vs,
                style: UsfmParagraphStyle::NarrativeParagraph,
                is_poetry: false,
                section_heading_s1: None,
                text: format!("{} {}", txt, suffix),
                footnote_glosses: Vec::new(),
            })
            .collect()
    };

    let base_spans = make_spans("contemporáneo");
    let var_spans = make_spans("clásico 1909");
    let pack_bytes = EkpackSeekableContainer::build_canonical_zstd_bytes_with_policy(
        "es",
        &base_spans,
        Some(("es-1909", &var_spans)),
        editorial_core::signature::SigningKeyPolicy::EphemeralDevOnly,
    )
    .expect("build synthetic sealed EV3 .ekpack with Frame 67");

    let dev_pk = editorial_core::signature::ephemeral_dev_public_key_bytes();
    let dev_policy = editorial_core::pack::EkpackVerificationPolicy::DevTestWithKey(dev_pk);
    let (pre, hdr) =
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&pack_bytes, dev_policy)
            .expect("verify synthetic .ekpack under dev policy");

    // 1. Frame 0 must omit dead `verse_offsets_ef` (`DEBRIS-V2K-02`)
    let f0_off = pre.frame0_offset as usize;
    let f0_len_pos = f0_off + editorial_core::pack::EKPACK_EV3_HEADER_LEN;
    let actual_f0 =
        u32::from_le_bytes(pack_bytes[f0_len_pos..f0_len_pos + 4].try_into().unwrap()) as usize;
    let hdr_raw = zstd::decode_all(std::io::Cursor::new(
        &pack_bytes[f0_len_pos + 4..f0_len_pos + 4 + actual_f0],
    ))
    .expect("decode Frame 0 JSON");
    let hdr_str = std::str::from_utf8(&hdr_raw).expect("Frame 0 UTF-8");
    assert!(
        !hdr_str.contains("verse_offsets_ef"),
        "DEBRIS-V2K-02: Frame 0 must NOT serialize dead verse_offsets_ef"
    );

    // 2. Flip 1 bit inside `sym_zstd` -> `parse_header_and_verify` MUST reject via EV3 pre-Zstd check
    let sym_len_pos = f0_len_pos + 4 + actual_f0;
    let sym_len =
        u32::from_le_bytes(pack_bytes[sym_len_pos..sym_len_pos + 4].try_into().unwrap()) as usize;
    if sym_len > 0 {
        let mut tampered_sym = pack_bytes.clone();
        tampered_sym[sym_len_pos + 4 + sym_len - 1] ^= 0x01;
        assert!(
            EkpackSeekableContainer::parse_header_and_verify_with_policy(&tampered_sym, dev_policy)
                .is_err(),
            "sym_zstd bit-flip must be rejected before Zstd"
        );
    }

    // 3. Rewrite `usfm_id` in Frame 0 directory keeping EV3 header + meta_zstd -> MUST reject via EV3 f0_sha
    let replaced_hdr = hdr_str.replacen("\"EXO\"", "\"LEV\"", 1);
    let recompr_f0 = encode_rfc8878_raw_zstd_frame(replaced_hdr.as_bytes());
    let f0_cap = pre.frame0_byte_len as usize;
    let sym_and_meta_end = sym_len_pos + 4 + sym_len + 4;
    if sym_and_meta_end <= f0_off + f0_cap {
        let meta_len = u32::from_le_bytes(
            pack_bytes[sym_len_pos + 4 + sym_len..sym_and_meta_end]
                .try_into()
                .unwrap(),
        ) as usize;
        let payload_tail_start = sym_and_meta_end + meta_len;
        let old_payload_tail = &pack_bytes[sym_len_pos..payload_tail_start];
        if editorial_core::pack::EKPACK_EV3_HEADER_LEN
            + 4
            + recompr_f0.len()
            + old_payload_tail.len()
            <= f0_cap
        {
            let mut tampered_dir = pack_bytes.clone();
            let mut cursor = f0_len_pos;
            tampered_dir[cursor..cursor + 4]
                .copy_from_slice(&(recompr_f0.len() as u32).to_le_bytes());
            cursor += 4;
            tampered_dir[cursor..cursor + recompr_f0.len()].copy_from_slice(&recompr_f0);
            cursor += recompr_f0.len();
            tampered_dir[cursor..cursor + old_payload_tail.len()].copy_from_slice(old_payload_tail);
            cursor += old_payload_tail.len();
            tampered_dir[cursor..f0_off + f0_cap].fill(0);
            assert!(
                EkpackSeekableContainer::parse_header_and_verify_with_policy(
                    &tampered_dir,
                    dev_policy
                )
                .is_err(),
                "EV3 f0_zstd_sha256 must reject tampered Frame 0 books directory before Zstd"
            );
        }
    }

    // 4. Flip 1 bit in Book frame -> single-verse ordinal decoder MUST fail SHA-256 pre-check
    let gen_entry = &hdr.books[0];
    let gen_start = gen_entry.frame_byte_offset as usize;
    let gen_end = gen_start + (gen_entry.frame_byte_len as usize);
    let mut tampered_book = pack_bytes.clone();
    tampered_book[gen_end - 1] ^= 0x01;
    assert!(
        EkpackSeekableContainer::decode_single_verse_by_ordinal_from_container(&tampered_book, 0)
            .is_err(),
        "Single-verse ordinal decoder must reject bit-flipped book frame before Zstd decode"
    );

    // 5. Flip 1 bit in Frame 67 -> `decode_intralang_rlz_book_from_range` MUST reject before Zstd decode
    let rlz_desc = hdr.intralang_rlz.as_ref().expect("Frame 67 descriptor");
    assert_eq!(rlz_desc.frame_sha256_hex.len(), 64);
    let f67_off = rlz_desc.frame_byte_offset as usize;
    let f67_len = rlz_desc.frame_byte_len as usize;
    let mut tampered_f67 = pack_bytes[f67_off..f67_off + f67_len].to_vec();
    tampered_f67[f67_len - 1] ^= 0x01;
    assert!(
        EkpackSeekableContainer::decode_intralang_rlz_book_from_range(
            &hdr,
            pre.codec_id,
            "GEN",
            &pack_bytes[gen_start..gen_end],
            &tampered_f67,
        )
        .is_err(),
        "Frame 67 range decoder must reject bit-flipped Frame 67 before delta decompression"
    );

    // 6. Verify `matrix_tier0.ekpack` per-frame SHA-256 + signed directory digest
    let root = editorial_core::language::resolve_workspace_root();
    let tmp_mat = root.join("target/tmp/v2k_matrix_tamper_test.ekpack");
    if let Some(p) = tmp_mat.parent() {
        let _ = fs::create_dir_all(p);
    }
    editorial_core::web_shards::emit_matrix_tier0_ekpack(&root, &tmp_mat)
        .expect("emit signed matrix_tier0.ekpack");
    let mat_bytes = fs::read(&tmp_mat).expect("read matrix_tier0.ekpack");
    let _ = fs::remove_file(&tmp_mat);
    let m_pre = EkpackPreamble32::from_bytes(&mat_bytes).expect("matrix preamble");
    let mf0 = m_pre.frame0_offset as usize;
    let m_actual_f0 = u32::from_le_bytes(mat_bytes[mf0..mf0 + 4].try_into().unwrap()) as usize;
    let m_hdr_raw = zstd::decode_all(std::io::Cursor::new(
        &mat_bytes[mf0 + 4..mf0 + 4 + m_actual_f0],
    ))
    .expect("decode matrix Frame 0");
    let m_hdr: serde_json::Value = serde_json::from_slice(&m_hdr_raw).expect("matrix header JSON");
    assert_eq!(
        m_hdr["frame_dir_sha256_hex"].as_str().map(|s| s.len()),
        Some(64)
    );

    let mat_win = &m_hdr["win_ranges"]["MAT"][0];
    let c_len = mat_win[2].as_u64().unwrap() as usize;
    let c_off = mat_win[3].as_u64().unwrap() as usize;
    let mut tampered_mat = mat_bytes.clone();
    tampered_mat[c_off + c_len - 1] ^= 0x01;
    assert!(
        decode_matrix_chapter_from_ekpack(&tampered_mat, "MAT", 1).is_err(),
        "matrix_tier0 decoder must reject tampered chapter frame"
    );

    let d_off = m_hdr["dict_frame"][0].as_u64().unwrap() as usize;
    let d_len = m_hdr["dict_frame"][1].as_u64().unwrap() as usize;
    let mut tampered_dict = mat_bytes.clone();
    tampered_dict[d_off + d_len - 1] ^= 0x01;
    assert!(
        decode_matrix_chapter_from_ekpack(&tampered_dict, "MAT", 1).is_err(),
        "matrix_tier0 decoder must reject tampered dict_frame"
    );
}
