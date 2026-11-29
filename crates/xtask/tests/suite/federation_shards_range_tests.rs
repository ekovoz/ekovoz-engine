//! @req[BIB-V2-13] Prueba Material de Montaje Único Same-Origin `/packs/`, `HTTP 206 Range` y Motor Web `< 30 MB` (`D1-V2G`).

use editorial_core::pack::{EKPACK_CODEC_FSST_ZSTD, EkpackSeekableContainer};
use editorial_core::usfm_normalizer::{
    flatten_usfm_corpus_spans, load_or_hydrate_language_usfm_corpus,
};
use std::path::PathBuf;
use xtask::releases::{
    MAX_CORE_WEB_ENGINE_BYTES, MAX_PACKS_MOUNT_BYTES, SAME_ORIGIN_PACKS_BASE_URL,
    measure_deployable_core_web_engine_bytes, persist_unified_same_origin_packs_plan,
    plan_unified_same_origin_packs_mount, resolve_ekpack_federation_route, slice_http_206_range,
};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn test_deterministic_same_origin_packs_routing_and_web_budget_under_30mb() {
    let root = workspace_root();

    // 1. Verificar ruteo Same-Origin canónico hacia `https://ekovoz.github.io/packs/<lang>.ekpack` (`D1-V2G`)
    let route_es = resolve_ekpack_federation_route("es", 0);
    assert_eq!(route_es.mount_id, "packs");
    assert_eq!(
        route_es.remote_url,
        format!("{}/es.ekpack", SAME_ORIGIN_PACKS_BASE_URL)
    );
    assert_eq!(route_es.same_origin_rel_url, "packs/es.ekpack");

    let route_ar = resolve_ekpack_federation_route("ar", 12);
    assert_eq!(route_ar.mount_id, "packs");
    assert_eq!(
        route_ar.remote_url,
        "https://ekovoz.github.io/packs/ar.ekpack"
    );
    assert_eq!(route_ar.same_origin_rel_url, "packs/ar.ekpack");

    let route_tail = resolve_ekpack_federation_route("kgv", 7163);
    assert_eq!(
        route_tail.remote_url,
        "https://ekovoz.github.io/packs/kgv.ekpack"
    );
    assert_eq!(route_tail.same_origin_rel_url, "packs/kgv.ekpack");

    let plan = plan_unified_same_origin_packs_mount(7164, 190 * 1024);
    assert_eq!(plan.pack_mounts.len(), 2);
    assert!(plan.total_estimated_bytes <= MAX_PACKS_MOUNT_BYTES);

    // 2. Verificar persistencia de `unified_packs_mount_plan.json` y erradicación de debris (`DEBRIS-V2G-01, 02a`)
    let plan_path = persist_unified_same_origin_packs_plan(&root)
        .expect("Persist unified same-origin packs plan");
    assert!(plan_path.exists());
    assert!(
        !root
            .join(".cache/ekovoz/legacy_36_releases_plan.json")
            .exists(),
        "DEBRIS-V2G-01: obsolete legacy_36_releases_plan.json must not exist"
    );
    assert!(
        !root
            .join("obras/biblia/build/federation_36_releases_plan.json")
            .exists(),
        "DEBRIS-V2G-01: obsolete federation_36_releases_plan.json must not exist"
    );
    assert!(
        !root
            .join("obras/biblia/build/federation_7_shards_plan.json")
            .exists(),
        "DEBRIS-V2G-02a: obsolete federation_7_shards_plan.json must not exist"
    );
    assert!(
        !root.join("dist/es.eco.zst").exists(),
        "DEB-V2-14: obsolete 8.8 KB dist/es.eco.zst must not exist"
    );

    // 3. Verificar protocolo HTTP 206 Partial Content (`Range: bytes=...`) sobre un `.ekpack` real
    let books = load_or_hydrate_language_usfm_corpus(&root, "es").expect("Load es USFM");
    let spans = flatten_usfm_corpus_spans(&books);
    let ekpack = EkpackSeekableContainer::build_canonical_zstd_bytes("es", &spans[..1533], None)
        .expect("Build Genesis Zstd .ekpack");

    let f0_end_byte = (32 + u32::from_le_bytes(ekpack[16..20].try_into().unwrap()) as usize) - 1;
    let (_, _, prefix_slice) = slice_http_206_range(&ekpack, &format!("bytes=0-{}", f0_end_byte))
        .expect("HTTP 206 Frame 0 prefix");
    let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&prefix_slice)
        .expect("Parse Frame 0 from HTTP 206 prefix slice");
    assert_eq!(preamble.codec_id, EKPACK_CODEC_FSST_ZSTD);

    let gen_entry = &hdr.books[0];
    let range_req = format!(
        "bytes={}-{}",
        gen_entry.frame_byte_offset,
        gen_entry.frame_byte_offset + gen_entry.frame_byte_len - 1
    );
    let (status_bk, _, book_slice) =
        slice_http_206_range(&ekpack, &range_req).expect("HTTP 206 GEN frame slice");
    assert_eq!(status_bk, 206);
    let gen_verses = EkpackSeekableContainer::decode_single_book_from_range(
        &hdr,
        preamble.codec_id,
        "GEN",
        &book_slice,
    )
    .expect("Decode GEN from HTTP 206 range bytes");
    assert_eq!(gen_verses.len(), 1533);
    assert_eq!(gen_verses[0].1, spans[0].text);

    // 4. Verificar presupuesto estricto del Motor Web Principal `< 30 MB` y `web/index.html < 88,064 B`
    let core_bytes = measure_deployable_core_web_engine_bytes(&root)
        .expect("Measure deployable core web engine bytes");
    assert!(
        core_bytes < MAX_CORE_WEB_ENGINE_BYTES,
        "D5-V2: Core web engine bytes ({}) must stay strictly < 30 MB ({})",
        core_bytes,
        MAX_CORE_WEB_ENGINE_BYTES
    );
    let index_len = std::fs::metadata(root.join("web/index.html"))
        .expect("web/index.html metadata")
        .len();
    assert!(
        index_len < 88_064,
        "Lock P10-R13 / D5-V2: web/index.html ({} B) must stay < 86 KB",
        index_len
    );

    // 5. SLICE-EKO-V2H-08: Verificar en ru.ekpack (si está materializado) que PSA 51:1 contenga el Salmo 50 Sinodal sin doble corrimiento
    let ru_pack_path = root.join("packs/ru.ekpack");
    if ru_pack_path.is_file() {
        let ru_bytes = std::fs::read(&ru_pack_path).expect("read ru.ekpack");
        let psa_ru = EkpackSeekableContainer::decode_single_book_from_container(&ru_bytes, "PSA")
            .expect("decode PSA from ru.ekpack");
        let psa51_1 = psa_ru
            .iter()
            .find(|(osis, _)| osis == "PSA.51.1")
            .map(|(_, t)| t.as_str())
            .unwrap_or("");
        assert!(
            psa51_1.contains("Помилуй меня, Боже") || psa51_1.contains("Сжалься надо мной, Боже"),
            "SLICE-EKO-V2H-08: ru.ekpack PSA.51.1 must contain verified Russian Psalm 51:1 text, got: {psa51_1}"
        );
    }

    // 6. SLICE-EKO-V2I-18: Proyección empírica de sobrescripciones masoréticas en Salmos (`fraLSG` PSA 51:1..21 -> PSA 51:1..19 sin desplazar GEN 31 ni MAL 4) + auditoría NA28/UBS
    let eng_org = editorial_core::versification_eng_org::EngOrgMap::canonical();
    let mut fr_psa_max = std::collections::BTreeMap::new();
    fr_psa_max.insert(51u16, 21u16);
    assert_eq!(
        eng_org
            .project_tradition_to_canonical_eng(
                editorial_core::versification_eng_org::VersificationTradition::Eng,
                "PSA",
                51,
                21,
                Some(&fr_psa_max),
            )
            .id(),
        "PSA.51.19",
        "SLICE-EKO-V2I-18: fraLSG PSA 51:21 (with 2-verse Masoretic superscription) must project to PSA 51:19"
    );
    let mut fr_gen_max = std::collections::BTreeMap::new();
    fr_gen_max.insert(31u16, 55u16);
    fr_gen_max.insert(32u16, 32u16);
    assert_eq!(
        eng_org
            .project_tradition_to_canonical_eng(
                editorial_core::versification_eng_org::VersificationTradition::Eng,
                "GEN",
                31,
                55,
                Some(&fr_gen_max),
            )
            .id(),
        "GEN.31.55",
        "SLICE-EKO-V2I-18: fraLSG GEN 31:55 (ENG Pentateuch) must remain GEN 31:55 without ORG shift"
    );
    let fr_pack_path = root.join("packs/fr.ekpack");
    if fr_pack_path.is_file() {
        let fr_bytes = std::fs::read(&fr_pack_path).expect("read fr.ekpack");
        let (_, fr_hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&fr_bytes)
            .expect("verify fr.ekpack");
        let psa_fr = fr_hdr
            .books
            .iter()
            .find(|b| b.usfm_id == "PSA")
            .expect("PSA in fr.ekpack");
        assert_eq!(
            psa_fr.verse_count, 2_461,
            "SLICE-EKO-V2J-07: fr.ekpack PSA must match exact 2,461 ENG verses (0 Psalm superscription drift)"
        );
        let mal_fr = fr_hdr
            .books
            .iter()
            .find(|b| b.usfm_id == "MAL")
            .expect("MAL in fr.ekpack");
        assert_eq!(mal_fr.verse_count, 55);
        let gen_fr = fr_hdr
            .books
            .iter()
            .find(|b| b.usfm_id == "GEN")
            .expect("GEN in fr.ekpack");
        assert_eq!(gen_fr.verse_count, 1_533);
        let total_fr_verses: u32 = fr_hdr.books.iter().map(|b| u32::from(b.verse_count)).sum();
        assert!(
            (31_090..=31_104).contains(&total_fr_verses),
            "SLICE-EKO-V2J-07 / SLICE-EKO-V2K-11: fr.ekpack ORG+Segond bounds out of range: {}",
            total_fr_verses
        );
        // SLICE-EKO-V2LB-07 + Ola MOD: verificar capítulos canónicos ENG/ORG en fr.ekpack (`frasbl` 2023)
        let job_fr = EkpackSeekableContainer::decode_single_book_from_container(&fr_bytes, "JOB")
            .expect("decode JOB from fr.ekpack");
        let job34: Vec<_> = job_fr
            .iter()
            .filter(|(o, _)| o.starts_with("JOB.34."))
            .collect();
        assert!(job34.len() >= 36 && job34.iter().any(|(o, _)| o == "JOB.34.36"));
        let isa_fr = EkpackSeekableContainer::decode_single_book_from_container(&fr_bytes, "ISA")
            .expect("decode ISA from fr.ekpack");
        let isa64: Vec<_> = isa_fr
            .iter()
            .filter(|(o, _)| o.starts_with("ISA.64."))
            .collect();
        assert!(
            (11..=12).contains(&isa64.len()),
            "ISA.64 must have 11..=12 verses, got {}",
            isa64.len()
        );
        let act_fr = EkpackSeekableContainer::decode_single_book_from_container(&fr_bytes, "ACT")
            .expect("decode ACT from fr.ekpack");
        let act19: Vec<_> = act_fr
            .iter()
            .filter(|(o, _)| o.starts_with("ACT.19."))
            .collect();
        assert!(
            (40..=41).contains(&act19.len()),
            "ACT.19 must have 40..=41 verses, got {}",
            act19.len()
        );
        let c2_fr = EkpackSeekableContainer::decode_single_book_from_container(&fr_bytes, "2CO")
            .expect("decode 2CO from fr.ekpack");
        assert!(c2_fr.iter().any(|(o, _)| o == "2CO.13.14"));
        let rev_fr = EkpackSeekableContainer::decode_single_book_from_container(&fr_bytes, "REV")
            .expect("decode REV from fr.ekpack");
        let rev12_cnt = rev_fr
            .iter()
            .filter(|(o, _)| o.starts_with("REV.12."))
            .count();
        let rev13_1 = rev_fr
            .iter()
            .find(|(o, _)| o == "REV.13.1")
            .map(|(_, t)| t.as_str())
            .unwrap_or("");
        assert_eq!(
            rev12_cnt, 17,
            "REV.12 must have exact 17 ENG verses in fr.ekpack"
        );
        assert!(
            rev13_1.contains("mer") || rev13_1.contains("tins"),
            "REV.13.1 must preserve verified French Apocalypse text, got: {}",
            rev13_1
        );
    }
    let ur_pack_path = root.join("packs/ur.ekpack");
    if ur_pack_path.is_file() {
        let ur_bytes = std::fs::read(&ur_pack_path).expect("read ur.ekpack");
        let gen_ur = EkpackSeekableContainer::decode_single_book_from_container(&ur_bytes, "GEN")
            .expect("decode GEN from ur.ekpack");
        let gen2_11 = gen_ur
            .iter()
            .find(|(o, _)| o == "GEN.2.11")
            .map(|(_, t)| t.as_str());
        let gen2_12 = gen_ur
            .iter()
            .find(|(o, _)| o == "GEN.2.12")
            .map(|(_, t)| t.as_str());
        assert!(
            gen2_11.is_some(),
            "ur.ekpack must preserve GEN.2.11 (range 11-12)"
        );
        assert_ne!(
            gen2_11, gen2_12,
            "SLICE-EKO-V2LB-07: ur.ekpack must NEVER clone \\v 11-12 text verbatim into GEN.2.12"
        );
    }
    let (na28_missing, total_missing) =
        editorial_core::versification_eng_org::audit_critical_apparatus_omissions(&[]);
    assert_eq!(na28_missing.len(), 16);
    assert_eq!(total_missing, 31_102);
}
