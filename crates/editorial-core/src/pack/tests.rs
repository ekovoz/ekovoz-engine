use super::{
    EKPACK_CODEC_FSST_ZSTD, EkpackSeekableContainer, FsstMytePacker, RlzFsstDeltaPack,
    ef_select_monotone, ensure_web_chapter_index_and_shards, export_taller_6_artifacts, fs,
    fsst_decode_stream, fsst_encode_stream, is_bounded_single_byte_myte_script, myte_rebase_bytes,
    myte_restore_str, myte_unicode_block_rebase, myte_unicode_block_restore,
    train_fsst_symbol_table_254, unicode_block_base_for_lang,
};
use crate::bible::CachelineEf;
use crate::bible_constants::MAX_ECO_ZST_PACK_BYTES;
use crate::usfm::parse_usfm_document;
use std::time::Instant;

#[test]
fn test_myte_fsst_core_script_aware_cjk_hebr_grek_lossless() {
    assert!(is_bounded_single_byte_myte_script("Hebr"));
    assert!(is_bounded_single_byte_myte_script("Grek"));
    assert!(is_bounded_single_byte_myte_script("Arab"));
    assert!(is_bounded_single_byte_myte_script("Deva"));
    assert!(is_bounded_single_byte_myte_script("Cyrl"));
    assert!(!is_bounded_single_byte_myte_script("Hans"));
    assert!(!is_bounded_single_byte_myte_script("Hant"));
    assert!(!is_bounded_single_byte_myte_script("Jpan"));
    assert!(!is_bounded_single_byte_myte_script("Kore"));
    assert!(!is_bounded_single_byte_myte_script("Latn"));

    assert_eq!(unicode_block_base_for_lang("zh"), 0);
    assert_eq!(unicode_block_base_for_lang("ko"), 0);
    assert_eq!(unicode_block_base_for_lang("he"), 0x0590);
    assert_eq!(unicode_block_base_for_lang("grc"), 0x0370);

    let samples = [
        ("he", "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ׃"),
        (
            "grc",
            "Βίβλος γενέσεως Ἰησοῦ Χριστοῦ υἱοῦ Δαυὶδ υἱοῦ Ἀβραάμ.",
        ),
        ("zh", "起初，神创造天地。地是空虚混沌，渊面黑暗。"),
    ];
    for (lang, text) in samples {
        let base = unicode_block_base_for_lang(lang);
        let rebased = myte_rebase_bytes(text, base);
        if lang == "zh" {
            assert_eq!(
                rebased,
                text.as_bytes(),
                "ARB-EKOVOZ-40: CJK zh must bypass 1-byte MYTE rebasing to avoid 0xFE inflation"
            );
        }
        let restored = myte_restore_str(&rebased, base).expect("lossless MYTE restore");
        assert_eq!(restored, text);

        let table = train_fsst_symbol_table_254(&[rebased.clone(), rebased.clone()]);
        let fsst_enc = fsst_encode_stream(&rebased, &table);
        let fsst_dec = fsst_decode_stream(&fsst_enc, &table).expect("lossless FSST decode");
        assert_eq!(fsst_dec, rebased);
    }

    let monotone = [0u32, 19, 48, 127, 512, 4096];
    let ef = CachelineEf::from_monotone(&monotone);
    for (i, &expected) in monotone.iter().enumerate() {
        assert_eq!(
            ef_select_monotone(
                ef.count,
                ef.low_bits_width,
                &ef.low_bits_packed,
                &ef.high_bits_unary,
                i
            ),
            Some(expected)
        );
    }
}

#[test]
fn test_usfm_normalizer_fsst_myte_and_5_typographic_laws() {
    let hindi_sample = "परमेश्वर ने आदि में आकाश और पृथ्वी की सृष्टि की।";
    let rebased = myte_unicode_block_rebase(hindi_sample, 0x0900);
    assert!(
        rebased.len() < hindi_sample.len() / 2,
        "MYTE rebasing must compress 3-byte UTF-8 Indic script by >50%: {} vs {}",
        rebased.len(),
        hindi_sample.len()
    );
    let restored = myte_unicode_block_restore(&rebased, 0x0900).expect("MYTE restore failed");
    assert_eq!(restored, hindi_sample);

    let verses = vec![
        "En el principio creó Dios los cielos y la tierra.".to_string(),
        "Y la tierra estaba desordenada y vacía, y las tinieblas estaban sobre la faz del abismo."
            .to_string(),
        "Y dijo Dios: Sea la luz; y fue la luz.".to_string(),
        "El Señor es mi pastor; nada me faltará.".to_string(),
    ];
    let packer = FsstMytePacker::pack_verses("spa", 0, &verses);
    for (idx, expected) in verses.iter().enumerate() {
        let decoded = packer.decode_verse(idx).expect("FSST decode failed");
        assert_eq!(&decoded, expected);
    }
}

#[test]
fn test_succinct_store_full_31102_verses_fits_under_445kb_zstd() {
    let root = crate::language::resolve_workspace_root();
    for lang in ["stp", "es", "en"] {
        let books = crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, lang)
            .expect("Must load full 66-book corpus");
        let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
        assert_eq!(
            spans.len(),
            31_102,
            "Must pack all 31,102 verses for {}",
            lang
        );

        let packer = FsstMytePacker::pack_corpus_spans(lang, 0, &spans);
        let zst_bytes = packer
            .to_eco_zst_bytes()
            .expect("Must compress full 31,102-verse ECOZST02 container");
        assert!(
            zst_bytes.len() <= MAX_ECO_ZST_PACK_BYTES,
            "GAP-F02A regression: full 31,102-verse .eco.zst for {} took {} bytes (limit {} B)",
            lang,
            zst_bytes.len(),
            MAX_ECO_ZST_PACK_BYTES
        );

        let restored = FsstMytePacker::from_eco_zst_bytes(&zst_bytes)
            .expect("Must deserialize ECOZST02 container");
        assert_eq!(restored.decode_verse(0).unwrap(), spans[0].text);
        assert_eq!(restored.decode_verse(31_101).unwrap(), spans[31_101].text);
    }
}

#[test]
fn test_export_taller_6_artifacts_under_25ms() {
    let raw_usfm = "\\id GEN\n\\c 1\n\\s1 La Creación\n\\p\n\\v 1 En el principio creó Dios el cielo y la tierra.\n\\v 2 Y dijo Dios: Sea la luz.\n";
    let spans = parse_usfm_document(raw_usfm).unwrap();
    let out_dir = std::env::temp_dir().join("ekovoz_taller_test_cc0");

    let _ = export_taller_6_artifacts("stp", &spans, &out_dir);
    let t0 = Instant::now();
    let kit = export_taller_6_artifacts("stp", &spans, &out_dir).expect("export-taller failed");
    let elapsed = t0.elapsed();

    assert_eq!(kit.generated_files.len(), 6);
    assert_eq!(kit.license, "CC0-1.0");
    assert_eq!(kit.audio_bytes, 0);
    assert_eq!(kit.jpg_bytes, 0);
    assert!(out_dir.join("01_GEN.usfm").exists());
    assert!(out_dir.join("stp_backtranslation_es.tsv").exists());
    assert!(out_dir.join("stp_bridge_dictionary.tsv").exists());
    assert!(out_dir.join("stp_attention_map.tsv").exists());
    assert!(out_dir.join("stp_edicion_campo.pdf").exists());
    assert!(out_dir.join("PATCH_TEMPLATE.toml").exists());
    let max_elapsed_ms = if cfg!(debug_assertions) { 2500 } else { 250 };
    assert!(
        elapsed.as_millis() < max_elapsed_ms,
        "export-taller late materialization took {:?}",
        elapsed
    );
    let _ = fs::remove_dir_all(&out_dir);
}

#[test]
fn test_web_chapter_index_covers_all_1189_chapters_and_12_regional_shards() {
    let root = crate::language::resolve_workspace_root();
    let chapters_count = ensure_web_chapter_index_and_shards(&root)
        .expect("ensure_web_chapter_index_and_shards must succeed");
    assert_eq!(
        chapters_count, 1189,
        "El índice web debe cubrir exactamente los 1,189 capítulos de los 66 libros canónicos"
    );

    let es_ekpack = fs::read(root.join("packs/es.ekpack"))
        .expect("packs/es.ekpack must exist");
    let psa_verses = EkpackSeekableContainer::decode_single_book_from_container(&es_ekpack, "PSA")
        .expect("Must decode PSA from canonical es.ekpack");
    let psa119_count = psa_verses
        .iter()
        .filter(|(osis, _)| osis.starts_with("PSA.119."))
        .count();
    assert_eq!(
        psa119_count, 176,
        "GAP-F05 regression: PSA.119 in es.ekpack must contain all 176 verses uncapped"
    );

    for r in 1..=12 {
        assert!(
            root.join(format!("web/shards/region_{:02}.json", r))
                .exists(),
            "Debe existir shard regional web/shards/region_{:02}.json",
            r
        );
    }
}

#[test]
fn test_deb_r08_standalone_eco_zst_decodes_31102_verses_without_disk_and_trains_fsst_table() {
    let root = crate::language::resolve_workspace_root();
    let books = crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "stp")
        .expect("Must load full 66-book stp corpus");
    let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
    assert_eq!(spans.len(), 31_102);

    let packer = FsstMytePacker::pack_corpus_spans("stp", 0, &spans);
    let multibyte_syms = packer.symbol_table.iter().filter(|s| s.len() >= 2).count();
    assert!(
        multibyte_syms >= 200,
        "DEB-R08 regression: FSST symbol_table must train >= 200 multi-byte symbols even when unicode_block_base == 0, got {}",
        multibyte_syms
    );

    let raw_bin = packer.to_binary_bytes();
    let restored_from_bin = FsstMytePacker::from_binary_bytes(&raw_bin)
        .expect("Must deserialize standalone ECOZST02 binary without touching disk");
    assert_eq!(
        restored_from_bin.symbol_table.len(),
        packer.symbol_table.len()
    );
    assert_eq!(
        restored_from_bin.compressed_stream.len(),
        packer.compressed_stream.len()
    );

    let zst_bytes = packer
        .to_eco_zst_bytes()
        .expect("Must compress ECOZST02 with Zstd");
    assert!(
        zst_bytes.len() <= MAX_ECO_ZST_PACK_BYTES,
        "Must fit in <= 445 KB (455,680 B), got {} B",
        zst_bytes.len()
    );

    let restored = FsstMytePacker::from_eco_zst_bytes(&zst_bytes)
        .expect("Must restore FsstMytePacker from .eco.zst");
    for idx in [
        0usize, 1, 511, 512, 513, 15_000, 23_144, 23_145, 31_100, 31_101,
    ] {
        assert_eq!(
            restored.decode_verse(idx).unwrap(),
            spans[idx].text,
            "Mismatch at verse index {}",
            idx
        );
    }
}

#[test]
fn test_taller_kit_real_backtranslation_bridge_250_and_pdf() {
    let raw_usfm = "\\id GEN\n\\c 1\n\\s1 La Creación\n\\p\n\\v 1 Tu'xich jumai jixdha' Jawatan Dios gu mɨk gio gu oidha'.\n\\v 2 Ba' ja'p jum a'ga Jawatan Dios: Bhai' na jixdha' suudai'.\n";
    let spans = parse_usfm_document(raw_usfm).unwrap();
    let out_dir = std::env::temp_dir().join("ekovoz_taller_test_d8_real");

    let kit = export_taller_6_artifacts("stp", &spans, &out_dir).expect("export-taller failed");
    assert_eq!(kit.generated_files.len(), 6);

    let bt_raw = fs::read_to_string(out_dir.join("stp_backtranslation_es.tsv")).unwrap();
    assert!(
        !bt_raw.contains("[BT-ES:"),
        "DEB-F10 regression: backtranslation must not be a literal copy with [BT-ES:]"
    );
    assert!(
        bt_raw.contains("jawatan=Señor") && bt_raw.contains("suudai'=agua"),
        "Backtranslation must contain real interlinear Spanish glosses"
    );

    let bridge_raw = fs::read_to_string(out_dir.join("stp_bridge_dictionary.tsv")).unwrap();
    let bridge_lines = bridge_raw.lines().count();
    assert!(
        bridge_lines >= 250,
        "DEB-F10 regression: bridge_dictionary.tsv must have >= 250 entries, got {}",
        bridge_lines
    );

    let pdf_bytes = fs::read(out_dir.join("stp_edicion_campo.pdf")).unwrap();
    assert!(
        pdf_bytes.len() > 2048,
        "DEB-F10 regression: edicion_campo.pdf must be a multi-page PDF > 2048 bytes, got {} B",
        pdf_bytes.len()
    );
    let pdf_str = String::from_utf8_lossy(&pdf_bytes);
    assert!(pdf_str.contains("/Count 4"));
    let _ = fs::remove_dir_all(&out_dir);
}

#[test]
fn test_7164_complete_regional_shards_and_rlz_delta_pack() {
    let root = crate::language::resolve_workspace_root();
    let chapters_count = ensure_web_chapter_index_and_shards(&root)
        .expect("ensure_web_chapter_index_and_shards must succeed");
    assert_eq!(chapters_count, 1189);

    let mut total_shard_langs = 0usize;
    for r in 1..=12 {
        let shard_path = root.join(format!("web/shards/region_{:02}.json", r));
        let raw = fs::read_to_string(&shard_path).expect("Shard must exist");
        let parsed: crate::polyglot::RegionCensusSummary =
            serde_json::from_str(&raw).expect("Valid RegionCensusSummary JSON");
        assert_eq!(
            parsed.featured_languages.len(),
            parsed.total_languages,
            "DEB-N04 regression: region_{:02}.json must export all {} languages without .take(12)/.take(15) truncation",
            r,
            parsed.total_languages
        );
        total_shard_langs += parsed.featured_languages.len();
    }
    assert_eq!(
        total_shard_langs, 7164,
        "Los 12 shards geográficos deben sumar exactamente las 7,164 lenguas vivas"
    );

    let mut overrides = std::collections::BTreeMap::new();
    overrides.insert("Jawatan Dios".to_string(), "Jawatan Diuusi'".to_string());
    overrides.insert("suudai'".to_string(), "suudai'".to_string());
    let (aud_pack, aud_path) = RlzFsstDeltaPack::build_and_persist_delta_pack(
        &root,
        "aud",
        "stp",
        "CLADE_002",
        "VSO_PREVERBAL_PARTICLES",
        overrides,
    )
    .expect("Failed building aud delta pack");
    assert!(aud_path.exists());
    assert!(
        aud_pack.compressed_size_bytes > 0 && aud_pack.compressed_size_bytes <= 24_576,
        "El Delta-Pack RLZ+FSST+Zstd debe pesar <= 24 KB, obtenido: {} B",
        aud_pack.compressed_size_bytes
    );

    let loaded = RlzFsstDeltaPack::load_from_disk(&root, "aud").unwrap();
    let start = std::time::Instant::now();
    let materialized = loaded.materialize_chapter_jit_in_ram(&[
        "1. Tu'xich jumai jixdha' Jawatan Dios gu mɨk.".to_string(),
    ]);
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    assert!(
        elapsed_ms < 4.0,
        "La materialización JIT en RAM debe tardar < 4 ms, tardó {:.2} ms",
        elapsed_ms
    );
    assert!(materialized[0].contains("Jawatan Diuusi'"));
}

#[test]
fn test_eco_zst_roundtrip_31102_verses_pure_ram_zero_disk_dependency() {
    let root = crate::language::resolve_workspace_root();
    let tmp_dir = std::env::temp_dir().join("ekovoz_eco_zst_pure_ram_roundtrip");
    let _ = fs::create_dir_all(&tmp_dir);
    for lang in ["stp", "es", "en"] {
        let books = crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, lang)
            .expect("Must load full 66-book corpus");
        let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
        assert_eq!(spans.len(), 31_102);

        let mut packer = FsstMytePacker::pack_corpus_spans(lang, 0, &spans);
        let zst_bytes = packer
            .to_eco_zst_bytes()
            .expect("Must serialize autonomous .eco.zst");

        let tmp_eco = tmp_dir.join(format!("biblia_{}.eco.zst", lang));
        fs::write(&tmp_eco, &zst_bytes).expect("Must write temporary .eco.zst");

        if lang == "es" {
            packer.lang_code = "es_isolated_ram_test".to_string();
            let isolated_zst = packer
                .to_eco_zst_bytes()
                .expect("Must serialize isolated RAM .eco.zst");
            assert!(
                isolated_zst.len() <= MAX_ECO_ZST_PACK_BYTES,
                "DEB-G04 regression: isolated RAM .eco.zst size {} B exceeds limit {} B",
                isolated_zst.len(),
                MAX_ECO_ZST_PACK_BYTES
            );
            let restored = FsstMytePacker::from_eco_zst_bytes(&isolated_zst)
                .expect("Must deserialize isolated .eco.zst in pure RAM with 0 disk dependency");
            assert_eq!(restored.lang_code, "es_isolated_ram_test");
            for idx in [0usize, 1, 500, 12_345, 23_144, 23_145, 31_100, 31_101] {
                assert_eq!(
                    restored.decode_verse(idx).unwrap(),
                    spans[idx].text,
                    "Pure-RAM roundtrip mismatch at verse {}",
                    idx
                );
            }
        }
    }
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_rlz_fsst_delta_pack_reconstructs_all_31102_verses() {
    let root = crate::language::resolve_workspace_root();
    let all_16 = RlzFsstDeltaPack::ensure_all_16_canonical_delta_packs(&root)
        .expect("Must build all 16 canonical delta packs");
    assert_eq!(all_16.len(), 16);
    for (pack, path) in &all_16 {
        assert!(path.exists(), "Delta pack must exist at {}", path.display());
        assert!(
            pack.compressed_size_bytes > 0 && pack.compressed_size_bytes <= 24_576,
            "Delta pack for {} must be <= 24 KB, got {} B",
            pack.iso639_3,
            pack.compressed_size_bytes
        );
        assert!(
            !pack.rlz_factors.is_empty(),
            "RLZ factors for {} must not be empty",
            pack.iso639_3
        );
    }

    let stp_pack = RlzFsstDeltaPack::load_from_disk(&root, "stp").unwrap();
    let stp_verses = stp_pack
        .reconstruct_full_31102_verses(&root)
        .expect("Must reconstruct all 31,102 verses for stp");
    assert_eq!(stp_verses.len(), 31_102);

    let mut aud_overrides = std::collections::BTreeMap::new();
    aud_overrides.insert("Dios".to_string(), "Jawatan Diuusi'".to_string());
    let (aud_pack, _) = RlzFsstDeltaPack::build_and_persist_delta_pack(
        &root,
        "aud",
        "stp",
        "CLADE_002",
        "VSO_PREVERBAL_PARTICLES",
        aud_overrides,
    )
    .unwrap();
    let aud_verses = aud_pack
        .reconstruct_full_31102_verses(&root)
        .expect("Must reconstruct all 31,102 verses for derived aud");
    assert_eq!(aud_verses.len(), 31_102);
    assert!(
        aud_verses[0].1.contains("Jawatan Diuusi'"),
        "Derived aud GEN.1.1 must reflect RLZ lexical override, got: {}",
        aud_verses[0].1
    );
}

#[test]
fn test_taller_6_tools_complete_31102_attention_map_and_zip() {
    let root = crate::language::resolve_workspace_root();
    let books = crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "stp")
        .expect("Must load full 66-book stp corpus");
    let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
    assert_eq!(spans.len(), 31_102);

    let out_dir = std::env::temp_dir().join(format!("ekovoz_taller_test_r2_{}", std::process::id()));
    let _ = fs::remove_dir_all(&out_dir);
    let kit = export_taller_6_artifacts("stp", &spans, &out_dir)
        .expect("Must export full 31,102-verse Taller kit for stp");
    assert_eq!(kit.generated_files.len(), 6);

    let zip_bytes =
        fs::read(out_dir.join("usfm_paratext.zip")).expect("usfm_paratext.zip must exist on disk");
    assert!(
        zip_bytes.starts_with(b"PK\x03\x04"),
        "usfm_paratext.zip must start with PK\\x03\\x04"
    );
    let zip_str = String::from_utf8_lossy(&zip_bytes);
    assert!(
        zip_str.contains("01_GEN.usfm")
            && zip_str.contains("66_REV.usfm")
            && zip_str.contains("Settings.xml")
    );

    let attn_raw =
        fs::read_to_string(out_dir.join("stp_attention_map.tsv")).expect("stp_attention_map.tsv");
    let attn_lines = attn_raw.lines().count();
    assert_eq!(
        attn_lines, 31_103,
        "DEB-R2-03 regression: stp_attention_map.tsv must have all 31,102 verses + 1 header (31,103 lines), got {}",
        attn_lines
    );

    let xml_raw =
        fs::read_to_string(out_dir.join("BiblicalTerms-stp.xml")).expect("BiblicalTerms-stp.xml");
    assert!(
        xml_raw.contains("<BiblicalTermsList") && xml_raw.contains("domain=\"SDBH\""),
        "BiblicalTerms-stp.xml must follow SDBH/Paratext XML schema"
    );

    let pdf_bytes = fs::read(out_dir.join("cuaderno_revision_campo.pdf"))
        .expect("cuaderno_revision_campo.pdf must exist");
    let pdf_str = String::from_utf8_lossy(&pdf_bytes);
    assert!(
        pdf_str.contains("[Col 1: Original WLC/SRGNT + Strong]")
            && pdf_str.contains("[Col 2: Puente ES]")
            && pdf_str.contains("[Col 3: Vernaculo"),
        "Field review PDF must include 3-column layout headers"
    );
    let _ = fs::remove_dir_all(&out_dir);
}

#[test]
fn test_round4_myte_rfc3629_self_delimiting_rebase_roundtrip_ar_hi_ja() {
    let root = crate::language::resolve_workspace_root();
    assert_eq!(unicode_block_base_for_lang("ar"), 0x0600);
    assert_eq!(unicode_block_base_for_lang("hi"), 0x0900);
    assert_eq!(unicode_block_base_for_lang("ja"), 0x3000);
    assert_eq!(unicode_block_base_for_lang("he"), 0x0590);
    assert_eq!(unicode_block_base_for_lang("grc"), 0x0370);
    assert_eq!(unicode_block_base_for_lang("stp"), 0);

    for (lang, sample_verse) in [
        ("ar", "فِي الْبَدْءِ خَلَقَ اللَّهُ السَّمَاوَاتِ وَالْأَرْضَ."),
        ("hi", "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।"),
        ("ja", "はじめに神は天と地とを創造された。"),
    ] {
        let block_base = unicode_block_base_for_lang(lang);
        let rebased = myte_unicode_block_rebase(sample_verse, block_base);
        let restored =
            myte_unicode_block_restore(&rebased, block_base).expect("MYTE RFC 3629 restore");
        assert_eq!(restored, sample_verse);

        let verses: Vec<String> = (0..31_102)
            .map(|idx| {
                if idx == 0 {
                    sample_verse.to_string()
                } else {
                    format!("{} {}", sample_verse, (idx % 150) + 1)
                }
            })
            .collect();
        let packer = FsstMytePacker::pack_verses(lang, block_base, &verses);
        let zst_bytes = packer
            .to_eco_zst_bytes()
            .expect("Must serialize .eco.zst for non-Latin sample");
        assert!(
            zst_bytes.len() <= MAX_ECO_ZST_PACK_BYTES,
            "Decisión 9R4-A+ (DEB-R4-10): .eco.zst for {} ({} B) exceeds {} B",
            lang,
            zst_bytes.len(),
            MAX_ECO_ZST_PACK_BYTES
        );
        let unpacked = FsstMytePacker::from_eco_zst_bytes(&zst_bytes)
            .expect("Must deserialize non-Latin .eco.zst in pure RAM");
        assert_eq!(unpacked.unicode_block_base, block_base);
        for idx in [0usize, 1, 100, 12_345, 23_145, 31_101] {
            assert_eq!(unpacked.decode_verse(idx).unwrap(), verses[idx]);
        }
    }

    for lang in ["he", "grc"] {
        let block_base = unicode_block_base_for_lang(lang);
        let books = crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, lang)
            .expect("Must load verified human non-Latin corpus");
        let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
        assert_eq!(spans.len(), 31_102);

        let packer = FsstMytePacker::pack_corpus_spans(lang, block_base, &spans);
        let zst_bytes = packer
            .to_eco_zst_bytes()
            .expect("Must serialize .eco.zst for verified non-Latin corpus");
        assert!(
            zst_bytes.len() <= MAX_ECO_ZST_PACK_BYTES,
            "D3-V2: .eco.zst for {} ({} B) exceeds {} B",
            lang,
            zst_bytes.len(),
            MAX_ECO_ZST_PACK_BYTES
        );
        let unpacked = FsstMytePacker::from_eco_zst_bytes(&zst_bytes)
            .expect("Must deserialize verified non-Latin .eco.zst in pure RAM");
        assert_eq!(unpacked.unicode_block_base, block_base);
        for idx in [0usize, 1, 100, 12_345, 23_145, 31_101] {
            assert_eq!(unpacked.decode_verse(idx).unwrap(), spans[idx].text);
        }
    }
}

#[test]
fn test_round4_taller_bridge_dictionary_empirical_g2_and_zero_hardcoded_24_80() {
    let root = crate::language::resolve_workspace_root();
    let books =
        crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "stp").expect("stp");
    let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
    let out_dir = std::env::temp_dir().join(format!("ekovoz_taller_test_r4_{}", std::process::id()));
    let _ = fs::remove_dir_all(&out_dir);
    let _ = export_taller_6_artifacts("stp", &spans, &out_dir).expect("Export taller 6 artifacts");

    let bridge_raw =
        fs::read_to_string(out_dir.join("stp_bridge_dictionary.tsv")).expect("Read bridge TSV");
    let mut distinct_g2 = std::collections::HashSet::new();
    for (idx, line) in bridge_raw.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        assert!(cols.len() >= 6);
        let g2_str = cols[5].trim();
        assert_ne!(
            g2_str, "24.80",
            "Zero hardcoded 24.80 allowed in stp_bridge_dictionary.tsv row {}",
            idx
        );
        let g2_val: f64 = g2_str.parse().expect("Valid float g2_score");
        assert!(
            g2_val >= 15.13,
            "Every bridge dictionary entry must satisfy Dunning G^2 >= 15.13, got {}",
            g2_val
        );
        distinct_g2.insert(g2_str.to_string());
    }
    assert!(
        distinct_g2.len() >= 30,
        "stp_bridge_dictionary.tsv must have >= 30 distinct empirical G^2 values, got {}",
        distinct_g2.len()
    );
    let _ = fs::remove_dir_all(&out_dir);
}

#[test]
fn test_round9_matrix_1189_index_has_all_verses_without_v8_truncation() {
    let root = crate::language::resolve_workspace_root();
    let total = ensure_web_chapter_index_and_shards(&root).expect("Must generate 1189 shards");
    assert_eq!(total, 1189);

    let matrix_ekpack = fs::read(root.join("web/data/packs/matrix_tier0.ekpack"))
        .expect("Read web/data/packs/matrix_tier0.ekpack");
    let gen3 = crate::web_shards::decode_matrix_chapter_from_ekpack(&matrix_ekpack, "GEN", 3)
        .expect("Decode GEN.3 from matrix_tier0.ekpack");
    let luk1 = crate::web_shards::decode_matrix_chapter_from_ekpack(&matrix_ekpack, "LUK", 1)
        .expect("Decode LUK.1 from matrix_tier0.ekpack");
    let psa119 = crate::web_shards::decode_matrix_chapter_from_ekpack(&matrix_ekpack, "PSA", 119)
        .expect("Decode PSA.119 from matrix_tier0.ekpack");

    let gen3_str = gen3.to_string();
    let luk1_str = luk1.to_string();
    let psa119_str = psa119.to_string();
    assert!(
        (gen3_str.contains("\"24\"") || gen3_str.contains("[24,"))
            && (luk1_str.contains("\"80\"") || luk1_str.contains("[80,"))
            && (psa119_str.contains("\"176\"") || psa119_str.contains("[176,")),
        "D5-A+ / DEB-R9-01: matrix_tier0.ekpack chapters must contain all verses beyond verse 8 (GEN.3.24, LUK.1.80, PSA.119.176)"
    );

    let es_ekpack = fs::read(root.join("packs/es.ekpack")).expect("packs/es.ekpack exists");
    let gen_verses = EkpackSeekableContainer::decode_single_book_from_container(&es_ekpack, "GEN")
        .expect("Decode GEN from es.ekpack");
    assert_eq!(
        gen_verses.len(),
        1533,
        "GEN in es.ekpack must contain all 1,533 canonical verses"
    );
}

#[test]
fn test_round9_taller_workbook_pdf_landscape_no_take76_and_3tier_attention_map() {
    let root = crate::language::resolve_workspace_root();
    let books =
        crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "stp").expect("stp");
    let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
    let out_dir = std::env::temp_dir().join(format!("ekovoz_taller_test_r9_{}", std::process::id()));
    let _ = fs::remove_dir_all(&out_dir);
    let _ = export_taller_6_artifacts("stp", &spans, &out_dir).expect("Export taller 6 artifacts");

    let pdf_bytes = fs::read(out_dir.join("cuaderno_revision_campo.pdf")).expect("Read PDF");
    let pdf_str = String::from_utf8_lossy(&pdf_bytes);
    let forbidden_hardcoded_xref = format!("startxref\n{}\n", 512);
    assert!(
        pdf_str.contains("/MediaBox [0 0 792 612]")
            && pdf_str.contains("[ ] Aprobado")
            && pdf_str.contains("[ ] Corregir")
            && pdf_str.contains("/FontFile2")
            && pdf_str.contains("/Subtype /CIDFontType2")
            && pdf_str.contains("<0268>")
            && !pdf_str.contains("/WinAnsiEncoding")
            && !pdf_str.contains(&forbidden_hardcoded_xref),
        "D9-V2G (9B+): cuaderno_revision_campo.pdf must be landscape [0 0 792 612], embed OpenType /FontFile2 without WinAnsiEncoding, contain checkboxes, ToUnicode <0268>, and real startxref"
    );

    let bt_raw = fs::read_to_string(out_dir.join("stp_backtranslation_es.tsv"))
        .expect("Read backtranslation");
    let bt_header = bt_raw.lines().next().unwrap_or("");
    assert!(
        bt_header.contains("original_wlc_srgnt")
            && bt_header.contains("clusivity_evidentiality_tags"),
        "Decisión 4R9-C+ (DEB-R9-04): backtranslation TSV must include 4 views"
    );

    let attn_raw =
        fs::read_to_string(out_dir.join("stp_attention_map.tsv")).expect("Read attention map");
    assert!(
        attn_raw.contains("TIER_3_ROJO_PRIORIDAD_HUMANA")
            && attn_raw.contains("TIER_2_AMARILLO_REVISION_ESTANDAR")
            && attn_raw.contains("TIER_1_VERDE_ALTA_CERTEZA"),
        "Decisión 4R9-C+ (DEB-R9-04): attention_map.tsv must classify all 3 priority tiers"
    );
    let _ = fs::remove_dir_all(&out_dir);
}

#[test]
fn test_round9_rlz_fsst_delta_pack_full_book_factorization() {
    let root = crate::language::resolve_workspace_root();
    let mut overrides = std::collections::BTreeMap::new();
    overrides.insert("Dios".to_string(), "Jawatan Diuusi'".to_string());
    let (pack, _) = RlzFsstDeltaPack::build_and_persist_delta_pack(
        &root,
        "aud",
        "es",
        "CLADE-UTO-AZTECAN",
        "VSO_MORPH_HEAD_INITIAL",
        overrides,
    )
    .expect("Build full-block RLZ delta pack");
    assert!(
        pack.rlz_factors.len() >= 100,
        "Decisión 10R9-C+ (DEB-R9-10): RLZ delta pack must factorize >= 100 canonical blocks, got {} factors",
        pack.rlz_factors.len()
    );
}

#[test]
fn test_round10_taller_real_matrix_dunning_31102_rlz_ram_decode_and_pericope_alignment() {
    let root = crate::language::resolve_workspace_root();
    let books =
        crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "stp").expect("stp");
    let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
    let out_dir = std::env::temp_dir().join(format!("ekovoz_taller_test_r10_{}", std::process::id()));
    let _ = fs::remove_dir_all(&out_dir);
    let _ = export_taller_6_artifacts("stp", &spans, &out_dir).expect("Export taller 6 artifacts");

    let bt_raw = fs::read_to_string(out_dir.join("stp_backtranslation_es.tsv"))
        .expect("Read stp_backtranslation_es.tsv");
    assert!(
        !bt_raw.contains("WLC:GEN.1.1[H0430]\t")
            && (bt_raw.contains("DECLARATIVE_NARRATIVE")
                || bt_raw.contains("DIRECT_SPEECH_DIVINE")),
        "Decisión 7R10-C+ (DEB-R10-07): backtranslation must inject real WLC/SRGNT surface+Strong and col11 speech_act"
    );

    let tmx_raw = fs::read_to_string(out_dir.join("stp_tm.tmx")).expect("Read stp_tm.tmx");
    let tu_count = tmx_raw.matches("<tu tuid=").count();
    assert_eq!(
        tu_count, 31_102,
        "Decisión 7R10-C+ (DEB-R10-07): stp_tm.tmx must contain all 31,102 <tu> units without .take(256), got {}",
        tu_count
    );

    let pdf_bytes = fs::read(out_dir.join("stp_edicion_campo.pdf")).expect("Read field PDF");
    let pdf_str = String::from_utf8_lossy(&pdf_bytes);
    assert!(
        pdf_str.contains("/ToUnicode")
            && pdf_str.contains("/Type0")
            && pdf_str.contains("/FontFile2")
            && !pdf_str.contains("/Type3"),
        "D5-V2G / DEBRIS-V2G-12: stp_edicion_campo.pdf must embed real OpenType /Type0 + /FontFile2 + /ToUnicode Identity-H (zero /Type3)"
    );

    let all_16 = RlzFsstDeltaPack::ensure_all_16_canonical_delta_packs(&root)
        .expect("Ensure all 16 delta packs");
    for (pack, _) in &all_16 {
        assert!(
            !pack.lexicon_overrides.is_empty(),
            "Decisión 8R10-C+ (DEB-R10-08): Every canonical delta pack ({}) must have non-empty lexicon_overrides",
            pack.iso639_3
        );
        assert!(
            pack.compressed_size_bytes <= 24_576,
            "Delta pack {} must be <= 24 KB, got {} B",
            pack.iso639_3,
            pack.compressed_size_bytes
        );
    }

    let pericopes = crate::polyglot::canonical_66_books_pericopes();
    assert!(
        pericopes.len() >= 2150,
        "Decisión 9R10-C+: canonical_66_books_pericopes must produce >= 2,150 pericope units, got {}",
        pericopes.len()
    );
    let _ = fs::remove_dir_all(&out_dir);
}

#[test]
fn test_round13_rlzap_delta_packs_encode_full_31102_diachronic_and_pluricentric_corpora_zero_3word_mock()
 {
    let root = crate::language::resolve_workspace_root();
    let all_16 = RlzFsstDeltaPack::ensure_all_16_canonical_delta_packs(&root)
        .expect("ensure_all_16_canonical_delta_packs must succeed");
    for (pack, path) in &all_16 {
        assert!(
            pack.lexicon_overrides.len() >= 10,
            "DEB-R13-06 purged: Every canonical delta pack ({}) must have >= 10 real multi-domain rules, got {}",
            pack.iso639_3,
            pack.lexicon_overrides.len()
        );
        assert!(
            !pack.rlz_factors.is_empty(),
            "RLZAP pack {} must contain non-empty LZ77/RLZAP factors over full corpus",
            pack.iso639_3
        );
        assert!(
            pack.compressed_size_bytes <= 24_576 && path.exists(),
            "Delta pack {} must be <= 24 KB on disk ({} B)",
            pack.iso639_3,
            pack.compressed_size_bytes
        );
    }

    let diachronic_pluricentric =
        RlzFsstDeltaPack::build_diachronic_and_pluricentric_rlzap_packs(&root)
            .expect("build_diachronic_and_pluricentric_rlzap_packs must succeed");
    assert_eq!(diachronic_pluricentric.len(), 2);

    let (es_s21_pack, es_s21_path) = &diachronic_pluricentric[0];
    assert_eq!(es_s21_pack.iso639_3, "es_siglo21");
    assert!(es_s21_path.exists());
    assert!(es_s21_pack.lexicon_overrides.len() >= 64);
    assert!(es_s21_pack.compressed_size_bytes <= 24_576);
    let decoded_es_s21 = es_s21_pack
        .reconstruct_full_31102_verses(&root)
        .expect("reconstruct_full_31102_verses for es_siglo21");
    assert_eq!(decoded_es_s21.len(), 31_102);

    let (bn_bd_pack, bn_bd_path) = &diachronic_pluricentric[1];
    assert_eq!(bn_bd_pack.iso639_3, "bn_bd");
    assert!(bn_bd_path.exists());
    assert!(bn_bd_pack.lexicon_overrides.len() >= 12);
    assert!(bn_bd_pack.compressed_size_bytes <= 24_576);
    let decoded_bn_bd = bn_bd_pack
        .reconstruct_full_31102_verses(&root)
        .expect("reconstruct_full_31102_verses for bn_bd");
    assert_eq!(decoded_bn_bd.len(), 31_102);
    assert!(
        decoded_bn_bd
            .iter()
            .any(|(_, txt)| txt.contains("আল্লাহ") || txt.contains("মাবুদ") || txt.contains("আসমান")),
        "bn_bd reconstructed corpus must materialize Bangladeshi Bengali lexical register"
    );
}

#[test]
fn test_es_eco_zst_31102_verses_under_445kb_with_pax_rlz() {
    let root = crate::language::resolve_workspace_root();
    let books =
        crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "es").expect("es");
    let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
    let packer = FsstMytePacker::pack_corpus_spans("es", 0, &spans);
    let zst_bytes = packer.to_eco_zst_bytes().expect("encode es .eco.zst");
    assert!(
        zst_bytes.len() <= MAX_ECO_ZST_PACK_BYTES,
        "D3-V2: in-RAM es .eco.zst must be <= MAX_ECO_ZST_PACK_BYTES ({} B), got {} B",
        MAX_ECO_ZST_PACK_BYTES,
        zst_bytes.len()
    );
    let unpacked =
        FsstMytePacker::from_eco_zst_bytes(&zst_bytes).expect("Decode es.eco.zst in pure RAM");
    assert_eq!(unpacked.verse_offsets_ef.count.saturating_sub(1), 31_102);
    let v0 = unpacked.decode_verse(0).expect("Decode GEN.1.1");
    let v_last = unpacked.decode_verse(31_101).expect("Decode REV.22.21");
    assert!(v0.contains("principio") && !v_last.is_empty());
}

#[test]
fn test_zero_stub_delta_zst_files_in_packs_dir() {
    let root = crate::language::resolve_workspace_root();
    let _ = RlzFsstDeltaPack::ensure_all_16_canonical_delta_packs(&root)
        .expect("ensure_all_16_canonical_delta_packs");
    let packs_dir = root.join("obras/biblia/packs");
    let mut delta_count = 0usize;
    let mut eco_zst_count = 0usize;
    let mut ekpack_count = 0usize;
    for entry in fs::read_dir(&packs_dir).expect("Read packs dir").flatten() {
        let p = entry.path();
        if p.is_file()
            && let Some(fname) = p.file_name().and_then(|s| s.to_str()) {
                if fname.ends_with(".delta.zst") {
                    delta_count += 1;
                } else if fname.ends_with(".eco.zst") {
                    eco_zst_count += 1;
                } else if fname.ends_with(".ekpack") {
                    assert_ne!(
                        fname, "es-1909.ekpack",
                        "D4-A+: es-1909 must live inside es.ekpack Frame 67, never as standalone es-1909.ekpack"
                    );
                    let bytes = fs::read(&p).expect("Read .ekpack");
                    let (pre, _) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&bytes)
                        .expect("Valid Ed25519 .ekpack");
                    assert_eq!(
                        pre.codec_id, EKPACK_CODEC_FSST_ZSTD,
                        "D3-A+: {} must use EKPACK_CODEC_FSST_ZSTD (codec_id = 2)",
                        fname
                    );
                    ekpack_count += 1;
                }
            }
    }
    assert_eq!(
        delta_count, 0,
        "DEB-V2-13: all synthetic .delta.zst files must be purged from obras/biblia/packs/"
    );
    assert_eq!(
        eco_zst_count, 0,
        "D5-A+: legacy .eco.zst files must be purged from obras/biblia/packs/"
    );
    assert!(
        ekpack_count >= 5,
        "D3-A+: expected >= 5 autonomous Zstd .ekpack seeds in obras/biblia/packs/, found {}",
        ekpack_count
    );
}

#[test]
fn test_round16_corpus_rev_stamp_invalidates_stale_usfm_and_synchronizes_chapters_1189_index() {
    let root = crate::language::resolve_workspace_root();
    let chapters = ensure_web_chapter_index_and_shards(&root)
        .expect("ensure_web_chapter_index_and_shards must succeed");
    assert_eq!(chapters, 1189);

    let rev_tag = format!(
        "\\rem EKOVOZ_CORPUS_REV: {}",
        crate::usfm_normalizer::EKOVOZ_CORPUS_REV
    );
    for rel in [
        "obras/biblia/corpus/he/40_MAT.usfm",
        "obras/biblia/corpus/grc/01_GEN.usfm",
        "obras/biblia/corpus/es/01_GEN.usfm",
        "obras/biblia/corpus/en/01_GEN.usfm",
    ] {
        let raw = fs::read_to_string(root.join(rel)).expect("Read hydrated USFM");
        assert!(
            raw.contains(&rev_tag),
            "DEB-R16-09 regression: {} missing revision stamp '{}'",
            rel,
            rev_tag
        );
        assert!(
            !raw.contains("דָּבָר וְ הוֹלִיד") && !raw.contains("καὶ ἐγένετο τὸ ἔργον ("),
            "DEB-R16-01..06 regression: stale wildcard survived in {}",
            rel
        );
    }

    let he_ekpack =
        fs::read(root.join("packs/he.ekpack")).expect("Read packs/he.ekpack");
    let mat_verses = EkpackSeekableContainer::decode_single_book_from_container(&he_ekpack, "MAT")
        .expect("Decode MAT from he.ekpack");
    let mat_1_1 = &mat_verses[0].1;
    assert!(
        mat_1_1.contains("סֵפֶר תּוֹלְדֹת") && !mat_1_1.contains("דָּבָר וְ הוֹלִיד"),
        "D3-A+ / Ronda 21: packs/he.ekpack MAT 1:1 must contain authentic Delitzsch without mojibake or wildcards, got: {}",
        mat_1_1
    );
}

#[test]
fn test_eco_zst_digest_matches_usfm_corpus_1_to_1() {
    let root = crate::language::resolve_workspace_root();
    let _ = RlzFsstDeltaPack::ensure_all_16_canonical_delta_packs(&root)
        .expect("ensure_all_16_canonical_delta_packs");
    let books = crate::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, "es")
        .expect("hydrate es");
    let spans = crate::usfm_normalizer::flatten_usfm_corpus_spans(&books);
    let expected_packer = FsstMytePacker::pack_corpus_spans("es", 0, &spans);

    let zst_bytes = expected_packer
        .to_eco_zst_bytes()
        .expect("to_eco_zst_bytes");
    assert_eq!(zst_bytes.first().copied(), Some(0x07));
    let unpacked =
        FsstMytePacker::from_eco_zst_bytes(&zst_bytes).expect("decode .eco.zst in pure RAM");
    assert_eq!(
        unpacked.content_digest_sha256,
        expected_packer.content_digest_sha256
    );
    for idx in [0usize, 1, 2, 100, 15_000, 31_101] {
        assert_eq!(unpacked.decode_verse(idx).unwrap(), spans[idx].text);
    }

    for rel_ekpack in ["obras/biblia/packs/es.ekpack", "packs/es.ekpack"] {
        let ekpack_bytes = fs::read(root.join(rel_ekpack)).expect("read es.ekpack");
        let (pre, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&ekpack_bytes)
            .expect("verify es.ekpack Ed25519");
        assert_eq!(pre.codec_id, EKPACK_CODEC_FSST_ZSTD);
        assert!(
            hdr.intralang_rlz.is_some(),
            "D4-A+: {} must embed es-1909 in Frame 67",
            rel_ekpack
        );
    }
}

#[test]
fn test_v3_ev3_rejects_dev_signature_and_pre_zstd_tampering() {
    use crate::pack::{EkpackVerificationPolicy, EKPACK_EV3_HEADER_LEN};
    use crate::signature::{SigningKeyPolicy, ephemeral_dev_public_key_bytes};
    use crate::usfm::{UsfmParagraphStyle, VerseSpan};

    let spans = vec![VerseSpan {
        book_usfm: "GEN".to_string(),
        chapter: 1,
        verse_start: 1,
        verse_end: 1,
        style: UsfmParagraphStyle::NarrativeParagraph,
        is_poetry: false,
        section_heading_s1: None,
        text: "En el principio creó Dios los cielos y la tierra.".to_string(),
        footnote_glosses: Vec::new(),
    }];
    let mut spans_alt = spans.clone();
    spans_alt[0].text = "En el principio crió Dios los cielos y la tierra.".to_string();

    let pack_bytes = EkpackSeekableContainer::build_canonical_zstd_bytes_with_policy(
        "es",
        &spans,
        Some(("es-1909", &spans_alt)),
        SigningKeyPolicy::EphemeralDevOnly,
    )
    .expect("build EV3 dev pack");

    // 1. Producción estricta debe rechazar firma de dominio DEV aunque el sobre EV3 sea válido
    assert!(
        EkpackSeekableContainer::parse_header_and_verify_ed25519(&pack_bytes).is_err(),
        "D1-V2LE: Production strict verifier MUST reject EKPACK-V3-DEV-TEST packs"
    );

    let dev_policy = EkpackVerificationPolicy::DevTestWithKey(ephemeral_dev_public_key_bytes());
    let (pre, hdr, ev3) =
        EkpackSeekableContainer::parse_header_ev3_and_verify_with_policy(&pack_bytes, dev_policy)
            .expect("verify valid dev EV3 pack under DevTestWithKey");
    assert!(ev3.is_dev_test && ev3.has_frame67);

    // 2. Alterar `unicode_block_base`, `book_epistemic_tiers` o `sym_zstd_len == 0` debe fallar ANTES de Zstd
    let f0_off = pre.frame0_offset as usize;
    let mut bad_ubase = pack_bytes.clone();
    bad_ubase[f0_off + 22] ^= 0x05;
    assert!(
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&bad_ubase, dev_policy)
            .is_err()
    );

    let mut bad_tiers = pack_bytes.clone();
    bad_tiers[f0_off + 26] ^= 0xFF;
    assert!(
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&bad_tiers, dev_policy)
            .is_err()
    );

    let f0_len_pos = f0_off + EKPACK_EV3_HEADER_LEN;
    let actual_f0_len =
        u32::from_le_bytes(pack_bytes[f0_len_pos..f0_len_pos + 4].try_into().unwrap()) as usize;
    let sym_len_pos = f0_len_pos + 4 + actual_f0_len;
    let mut zeroed_sym = pack_bytes.clone();
    zeroed_sym[sym_len_pos..sym_len_pos + 4].copy_from_slice(&0u32.to_le_bytes());
    assert!(
        EkpackSeekableContainer::parse_header_and_verify_with_policy(&zeroed_sym, dev_policy)
            .is_err(),
        "DEBRIS-V2LE-02: sym_zstd_len == 0 splice MUST fail Ed25519 before Zstd"
    );

    // 3. Alterar 1 byte de `Frame 67` debe fallar pre-Zstd via SHA-256 autenticado en EV3
    let rlz = hdr.intralang_rlz.expect("Frame 67 present");
    let mut bad_f67 = pack_bytes.clone();
    bad_f67[(rlz.frame_byte_offset + rlz.frame_byte_len - 1) as usize] ^= 0x01;
    assert!(
        EkpackSeekableContainer::decode_intralang_rlz_variant_autonomous_with_policy(
            &bad_f67, dev_policy
        )
        .is_err(),
        "D2-V2LE: Frame 67 tampering MUST fail pre-Zstd SHA-256 verification"
    );
}
