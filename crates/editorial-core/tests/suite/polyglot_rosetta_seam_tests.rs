//! Suite material de costura O'dam `stp` AT + `MATTR_50` + semillas Zstd `polyglot` (`SLICE-V2-08`, `@req[BIB-V2-08]`).

use editorial_core::polyglot::{
    build_450_canonical_cultural_glosses, canonical_66_books_anchor_clauses,
    tepehuan_stp_matthew_1_25_verses, vertical_slice_110_verses_table,
};
use editorial_core::usfm_normalizer::{
    compute_sliding_window_mattr, paraphrase_unmapped_ot_token_with_attested_odam_roots,
    synthesize_stp_ot_verse_vso_with_orig,
};

#[test]
fn test_stp_ot_honest_scaffold_and_mattr50_sliding_window() {
    for probe in ["caminaron", "habitaron", "edificaron", "plantaron", "cantaron"] {
        let mapped = paraphrase_unmapped_ot_token_with_attested_odam_roots(probe, true, false);
        assert!(
            !mapped.contains("duñia"),
            "DEB-V2-09 regression: stp OT paraphrase emitted forbidden filler 'duñia' for '{}': {}",
            probe,
            mapped
        );
    }

    let gen1_6 = synthesize_stp_ot_verse_vso_with_orig(
        "GEN",
        1,
        6,
        "וַיֹּאמֶר אֱלֹהִים יְהִי רָקִיעַ בְּתוֹךְ הַמָּיִם",
        "Luego dijo Dios: Haya expansión en medio de las aguas, y separe las aguas de las aguas.",
        "And God said, Let there be a firmament in the midst of the waters.",
    );
    assert!(!gen1_6.contains("gu ñi'ook jix duñia'"));
    assert!(!gen1_6.contains("jix duukam"));

    let varied_tokens: Vec<String> = (0..120).map(|i| format!("tok_{}", i % 44)).collect();
    let varied_refs: Vec<&str> = varied_tokens.iter().map(|s| s.as_str()).collect();
    let mattr_varied = compute_sliding_window_mattr(&varied_refs, 50);

    let repetitive_tokens: Vec<String> = (0..120).map(|i| format!("tok_{}", i % 5)).collect();
    let repetitive_refs: Vec<&str> = repetitive_tokens.iter().map(|s| s.as_str()).collect();
    let mattr_rep = compute_sliding_window_mattr(&repetitive_refs, 50);

    assert!(mattr_varied > 0.80, "varied tokens MATTR_50={}", mattr_varied);
    assert!(mattr_rep < 0.15, "repetitive tokens MATTR_50={}", mattr_rep);
    assert!(mattr_varied - mattr_rep > 0.65);

    assert_eq!(vertical_slice_110_verses_table().len(), 110);
    assert_eq!(tepehuan_stp_matthew_1_25_verses().len(), 25);
    assert_eq!(canonical_66_books_anchor_clauses().len(), 66);
    assert!(build_450_canonical_cultural_glosses().len() >= 450);
}

#[test]
fn test_iso639_3_region_nibble_table_8788_o1_covers_all_7164_living_languages() {
    use editorial_core::language::MasterLanguageCatalog;
    use editorial_core::polyglot::{
        build_iso639_3_region_nibble_table_8788, fold_crdt_wal_and_build_master_census,
        lookup_iso639_3_region_nibble_o1,
    };

    let root = editorial_core::language::resolve_workspace_root();
    let catalog = MasterLanguageCatalog::ensure_and_load(&root).expect("Load 7,164 catalog");
    let table = build_iso639_3_region_nibble_table_8788(&catalog);
    assert_eq!(table.len(), 8788);

    let mut resolved = 0usize;
    for reg_id in 1..=12u8 {
        for rec in catalog.by_macro_region(reg_id) {
            let nib = lookup_iso639_3_region_nibble_o1(&table, &rec.iso639_3);
            assert!(
                (1..=15).contains(&nib),
                "SLICE-EKO-V2I-21: ISO-639-3 '{}' must map to non-zero nibble in 8,788 B table",
                rec.iso639_3
            );
            resolved += 1;
        }
    }
    assert_eq!(resolved, 7164);
    assert_eq!(lookup_iso639_3_region_nibble_o1(&table, "aan"), 13); // Brasil exclusivo CPLP -> pt
    assert_eq!(lookup_iso639_3_region_nibble_o1(&table, "arp"), 2); // North America -> en
    assert_eq!(lookup_iso639_3_region_nibble_o1(&table, "kgv"), 12); // Oceania -> en
    assert_eq!(lookup_iso639_3_region_nibble_o1(&table, "agr"), 1); // Peru Amazonas -> es/R01, NO pt
    assert_eq!(lookup_iso639_3_region_nibble_o1(&table, "por"), 13); // Portuguese -> pt
    assert_eq!(lookup_iso639_3_region_nibble_o1(&table, "kea"), 14); // Kabuverdianu -> pt
    for non_cplp_dual in ["gcr", "cni", "cpb", "gva", "bsn", "hol", "tet", "swh", "ind"] {
        let nib = lookup_iso639_3_region_nibble_o1(&table, non_cplp_dual);
        assert!(
            (1..=12).contains(&nib),
            "D4-V2LAP: Non-exclusive dual-country language '{}' must keep native macro-region 1..=12, got {}",
            non_cplp_dual,
            nib
        );
    }

    let census = fold_crdt_wal_and_build_master_census(&root).expect("Build master census");
    assert!(
        census.total_sealed_ekpack_bibles >= 21,
        "MASTER_CENSUS must retain at least the 21 baseline sealed ekpack Bibles, got {}",
        census.total_sealed_ekpack_bibles
    );
    assert!(
        census.total_sealed_tier3_portion_ekpacks >= 3
            && !census.open_ebible_tier3_portion_ekpack_corpora.is_empty(),
        "SLICE-EKO-V2I-20: Tier 3 portion ekpack count in MASTER_CENSUS must be > 0"
    );
}
