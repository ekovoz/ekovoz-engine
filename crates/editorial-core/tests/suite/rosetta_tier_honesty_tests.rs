//! Suite material de honestidad epistémica de Tiers (`SLICE-V2-09`, `@req[BIB-V2-09]`, `DEB-V2-10`).

use editorial_core::rosetta::{
    CorpusEpistemicStatus, CorpusProvenanceTier, SovereignLanguageTier,
    classify_corpus_epistemic_status, classify_corpus_provenance_tier,
    classify_sovereign_language_tier, compute_verse_semantic_uncertainty_uv,
    enforce_epistemic_honesty_gate, enforce_sovereign_tier_honesty_gate,
    select_submodular_elicitation_ladder_250,
};

#[test]
fn test_epistemic_tier_forbids_canonical_label_when_uncertainty_positive() {
    // Lenguas Tier 4 realmente no materializadas deben quedar fuera de Tier 1 con U(v) > 0
    for unverified in ["quc", "mam", "ams", "xyz"] {
        let tier = classify_sovereign_language_tier(unverified, None, false);
        assert_ne!(
            tier,
            SovereignLanguageTier::Tier1CanonicalHuman66,
            "DEB-V2-10: '{}' without verified human USFM corpus must NOT be Tier1CanonicalHuman66",
            unverified
        );
        let status = classify_corpus_epistemic_status(unverified, "GEN");
        assert_eq!(status, CorpusEpistemicStatus::SeedDraftFieldReviewL1L5);
        let uv = compute_verse_semantic_uncertainty_uv(unverified, "GEN", 1, 1, "texto borrador");
        assert!(
            uv > 0.0,
            "uncertainty U(v) must be strictly positive for {}",
            unverified
        );
        assert_ne!(
            enforce_epistemic_honesty_gate(CorpusProvenanceTier::CanonicalHumanComplete, uv),
            CorpusProvenanceTier::CanonicalHumanComplete
        );
        assert_ne!(
            enforce_sovereign_tier_honesty_gate(SovereignLanguageTier::Tier1CanonicalHuman66, uv),
            SovereignLanguageTier::Tier1CanonicalHuman66
        );
    }

    // Tier 0 (2 testigos ancestrales disjuntos de las 7,164 lenguas vivas)
    for tier0 in ["he", "grc"] {
        assert_eq!(
            classify_sovereign_language_tier(tier0, None, false),
            SovereignLanguageTier::Tier0AutographWitness
        );
        assert_eq!(
            compute_verse_semantic_uncertainty_uv(tier0, "GEN", 1, 1, "בְּרֵאשִׁית"),
            0.0
        );
        assert_eq!(
            classify_corpus_provenance_tier(tier0, "GEN", 1, 1),
            CorpusProvenanceTier::CanonicalHumanComplete
        );
    }

    // Tier 1 (18 Biblias humanas completas 66/66: es, en + 16 eBible verificadas)
    for human_lang in [
        "es", "es-1909", "en", "ar", "bn", "de", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt",
        "ru", "sw", "tr", "ur", "zh-Hans", "yor",
    ] {
        assert_eq!(
            classify_sovereign_language_tier(human_lang, None, false),
            SovereignLanguageTier::Tier1CanonicalHuman66
        );
        assert_eq!(
            compute_verse_semantic_uncertainty_uv(human_lang, "GEN", 1, 1, "In the beginning"),
            0.0
        );
        assert_eq!(
            classify_corpus_provenance_tier(human_lang, "GEN", 1, 1),
            CorpusProvenanceTier::CanonicalHumanComplete
        );
    }

    // Tier 3 (3 porciones humanas verificadas en eBible: arp, bre, cha)
    for portion_lang in ["arp", "bre", "cha"] {
        assert_eq!(
            classify_sovereign_language_tier(portion_lang, None, false),
            SovereignLanguageTier::Tier3BMdlAtomicBatchAssisted
        );
    }

    let ladder = select_submodular_elicitation_ladder_250();
    assert_eq!(ladder.len(), 250);

    // SLICE-V2R-21: stp OT Tier-2 honest workshop scaffolding ([H####wlc]) + zero synthetic 'batoop' / 'gallo'
    let stp_tier = classify_sovereign_language_tier("stp", None, false);
    assert_eq!(stp_tier, SovereignLanguageTier::Tier2NtHumanOtSynthesized);
    let stp_nt_prov = classify_corpus_provenance_tier("stp", "MAT", 5, 3);
    assert_eq!(
        stp_nt_prov,
        CorpusProvenanceTier::BicanonicalFieldAttestedAndAssisted
    );
    assert!(
        (compute_verse_semantic_uncertainty_uv("stp", "MAT", 5, 3, "") - 0.02).abs() < 1e-9,
        "stp NT U(v) must be strictly unified at 0.02"
    );
    let stp_ot_prov = classify_corpus_provenance_tier("stp", "GEN", 17, 19);
    assert_eq!(stp_ot_prov, CorpusProvenanceTier::AssistedWorkshopIgtDraft);

    let stp_gen17_19_meta =
        editorial_core::usfm_normalizer::synthesize_stp_ot_verse_vso_with_alignment(
            "GEN",
            17,
            19,
            "וַיֹּאמֶר אֱלֹהִים אֲבָל שָׂרָה אִשְׁתְּךָ יֹלֶדֶת לְךָ בֵּן וְקָרָאתָ אֶת שְׁמוֹ יִצְחָק וַהֲקִמֹתִי אֶת בְּרִיתִי אִתּוֹ",
            "Respondió Dios: Ciertamente Sara tu mujer te dará a luz un hijo, y llamarás su nombre Isaac; y confirmaré mi pacto con él.",
            "And God said, Sarah thy wife shall bear thee a son indeed; and thou shalt call his name Isaac: and I will establish my covenant with him.",
        );
    let stp_gen17_19 = &stp_gen17_19_meta.text;
    assert!(
        !stp_gen17_19.contains("batoop") && !stp_gen17_19.contains("gallo"),
        "SLICE-V2R-21: 'confirmaré' / 'llamarás' must NEVER emit substring hallucination 'batoop' or 'gallo': {}",
        stp_gen17_19
    );
    assert!(
        !stp_gen17_19.contains("wlc]") && !stp_gen17_19.contains("[PRED:"),
        "SLICE-EKO-V2K-13: human-facing stp OT reading surface must not leak inline [..wlc] or [PRED:...] tags: {}",
        stp_gen17_19
    );
    assert!(
        !stp_gen17_19_meta.alignment_slots.is_empty(),
        "SLICE-EKO-V2K-13: unattested WLC anchors must remain structured in alignment_slots metadata"
    );
    let uv_gen17_19 = compute_verse_semantic_uncertainty_uv("stp", "GEN", 17, 19, stp_gen17_19);
    assert!(
        uv_gen17_19 >= 0.22,
        "Expected U(v) >= 0.22 on scaffolded OT verse, got {}",
        uv_gen17_19
    );
    assert!(!editorial_core::rosetta::stp_epistemic_seal_banner().is_empty());

    // SLICE-EKO-V2I-20..21 & 28 & D7-V2LD: Tier 3 portions (arp, bre, cha) must use CanonicalPortionAttested (never Tier1 or false NT seal)
    for (tier3_portion, book) in [("arp", "LUK"), ("bre", "MRK"), ("cha", "PSA")] {
        let t3 = classify_sovereign_language_tier(tier3_portion, None, false);
        assert_ne!(
            t3,
            SovereignLanguageTier::Tier1CanonicalHuman66,
            "Tier 3 portion '{}' (< 66 books) must never be labeled Tier1CanonicalHuman66",
            tier3_portion
        );
        assert_eq!(
            classify_corpus_epistemic_status(tier3_portion, book),
            CorpusEpistemicStatus::CanonicalPortionAttested,
            "D7-V2LD: {} {} must carry CanonicalPortionAttested",
            tier3_portion,
            book
        );
    }
    let uv_isa53_5 = compute_verse_semantic_uncertainty_uv("stp", "ISA", 53, 5, "Mas él herido");
    assert!(
        uv_isa53_5 >= 0.22,
        "D7-V2LD: ISA 53:5 PAV U(v) must stay >= 0.22, got {}",
        uv_isa53_5
    );
    let arp_spans = vec![editorial_core::usfm_normalizer::VerseSpan {
        book_usfm: "LUK".to_string(),
        chapter: 1,
        verse_start: 1,
        verse_end: 1,
        style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
        is_poetry: false,
        section_heading_s1: None,
        text: "Arapaho Luke 1:1 verified human verse.".to_string(),
        footnote_glosses: Vec::new(),
    }];
    let arp_bits = editorial_core::pack::pack_book_epistemic_tiers_17b("arp", &arp_spans);
    assert_eq!(
        editorial_core::pack::unpack_book_epistemic_tier_2bit(&arp_bits, 41), // LUK = book 42 (0-based 41)
        0b01,
        "Attested human portion book LUK in arp must carry 0b01 (Tier 1 Human Verified)"
    );
    assert_eq!(
        editorial_core::pack::unpack_book_epistemic_tier_2bit(&arp_bits, 0), // GEN = 0-based 0
        0b11,
        "Unattested book GEN in arp portion must carry 0b11 (Tier 4 Unattested)"
    );
}
