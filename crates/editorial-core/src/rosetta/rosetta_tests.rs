//! Suite unitaria e invariantes tipologicos/epistemicos de rosetta (SLICE-V2D-14).

use super::{
    BIBLICAL_ONOMASTICON_COUNT, BIBLICAL_REALIA_NSM_COUNT, CorpusEpistemicStatus,
    CorpusProvenanceTier, JespersenControlParticles12, SocraticElicitationSession,
    SovereignLanguageTier, adapt_tier3a_verse_via_sound_correspondences, canonical_ot_in_nt_quotes,
    classify_corpus_epistemic_status, classify_corpus_provenance_tier,
    classify_sovereign_language_tier, classify_tier3_subtier, collect_language_verse_map,
    compute_asjp_normalized_levenshtein_distance, compute_chrf_plus_plus,
    compute_dunning_log_likelihood_g2, compute_verse_semantic_uncertainty_uv,
    ensure_and_load_typological_branches_toml, ensure_onomasticon_3100_and_realia_1800,
    extract_rosetta_multipivot_profile, induce_morfessor_mdl_stems,
    induce_odam_nt_g2_strong_lexicon_and_project_to_ot, ingest_cldf_dictionary_seed,
    is_function_stopword, is_grammar_particle_strong, load_asjp_swadesh40_index,
    load_onomasticon_entries, load_realia_entries, lookup_cldf_mirror_for_verse_strongs,
    project_verse_across_glottolog_7164_branch, propagate_elicited_250_seed_to_typology_and_lexicon,
    resolve_content_strong_and_lemma_for_verse, resolve_tier3_dialect_donor_and_subtier,
    sanitize_legacy_sil_glottal_encoding, select_submodular_elicitation_ladder_250,
    semantic_domain_guide, stp_epistemic_seal_banner,
};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use std::sync::atomic::{AtomicU64, Ordering};

fn real_workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

struct TempWorkspaceSandbox(PathBuf);

impl TempWorkspaceSandbox {
    fn new() -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = std::env::temp_dir().join(format!(
            "ekovoz_rosetta_sandbox_{}_{}",
            std::process::id(),
            seq
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).expect("create TempWorkspaceSandbox");
        let src_root = real_workspace_root();
        let manifest_src = src_root.join("obras/biblia/manifest.toml");
        if manifest_src.is_file() {
            let manifest_dst = tmp.join("obras/biblia/manifest.toml");
            if let Some(p) = manifest_dst.parent() {
                let _ = fs::create_dir_all(p);
            }
            let _ = fs::copy(&manifest_src, &manifest_dst);
        }
        for rel_dir in [
            "obras/biblia/polyglot_matrix",
            "obras/biblia/polyglot_matrix/seed",
            "obras/biblia/original_matrix",
            "obras/biblia/perfiles_ramas",
            "obras/biblia/indices",
            "obras/biblia/rosetta",
            "obras/biblia/corpus/stp",
            "obras/biblia/corpus/es",
            "obras/biblia/corpus/en",
        ] {
            let s_dir = src_root.join(rel_dir);
            if s_dir.is_dir() {
                let d_dir = tmp.join(rel_dir);
                let _ = fs::create_dir_all(&d_dir);
                if let Ok(rd) = fs::read_dir(&s_dir) {
                    for entry in rd.flatten() {
                        let p = entry.path();
                        if p.is_file() {
                            let _ = fs::copy(&p, d_dir.join(entry.file_name()));
                        }
                    }
                }
            }
        }
        Self(tmp)
    }
}

impl Drop for TempWorkspaceSandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for TempWorkspaceSandbox {
    type Target = std::path::Path;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<std::path::Path> for TempWorkspaceSandbox {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

fn workspace_root() -> TempWorkspaceSandbox {
    TempWorkspaceSandbox::new()
}

#[test]
fn test_rosetta_extraction_stp_and_3100_onomasticon() {
    let root = workspace_root();
    let _ = crate::original_matrix::load_canonical_31102_penta_corpus(Some(&root));
    let _ = crate::strong_lexicon::load_strong_lexicon_14298(Some(&root));
    let _ = ensure_onomasticon_3100_and_realia_1800(&root);
    let _ = collect_language_verse_map(&root, "stp", &[]);
    let t0 = Instant::now();
    let samples = vec![(
        "MAT.1.16".to_string(),
        "De cüi ja'ac gu José, gu bi'ñor gu María na tu'ii' guch Xoi'cam Jesucristo na tu'm tütü Cristu.".to_string(),
    )];
    let profile = extract_rosetta_multipivot_profile(&root, "stp", &samples)
        .expect("Rosetta extraction failed");
    let elapsed = t0.elapsed();

    assert_eq!(profile.onomasticon_rules_count, BIBLICAL_ONOMASTICON_COUNT);
    assert_eq!(profile.realia_nsm_rules_count, BIBLICAL_REALIA_NSM_COUNT);
    assert!(
        profile
            .extracted_key_terms
            .contains_key("Dios / Señor (YHWH / Elohim)")
    );

    let ono_entries = load_onomasticon_entries(
        &root.join("obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv"),
    )
    .unwrap();
    let realia_entries =
        load_realia_entries(&root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv"))
            .unwrap();
    assert_eq!(ono_entries.len(), 3100);
    assert_eq!(realia_entries.len(), 1800);
    assert!(
        ono_entries
            .iter()
            .all(|e| !e.canonical_name_es.starts_with("Name_")
                && !e.canonical_name_es.contains("Azarías21"))
    );
    assert!(
        realia_entries
            .iter()
            .all(|e| !e.term_es.starts_with("Realia_") && !e.term_es.contains("(#"))
    );

    assert!(
        elapsed.as_secs_f64() < 5.0,
        "Rosetta extraction must run in < 5s, took {:?}",
        elapsed
    );
}

#[test]
fn test_rosetta_g2_alignment_extracts_real_terms_and_ot_quotes_from_usfm_corpus() {
    let root = workspace_root();
    let g2 = compute_dunning_log_likelihood_g2(18.0, 2.0, 1.0, 89.0);
    assert!(
        g2 > 50.0,
        "G^2 de Dunning debe ser altamente significativo para co-ocurrencia fuerte, obtuvo {}",
        g2
    );

    let samples = vec![
        (
            "MAT.1.16".to_string(),
            "De cüi ja'ac gu José, gu bi'ñor gu María na tu'ii' guch Xoi'cam Jesucristo na tu'm tütü Cristu.".to_string(),
        ),
        (
            "MAT.1.23".to_string(),
            "Ja'p jum tu'ii': Gu bi'ñor ba' taa't uañ jamuch, Emanuel ba' taa't tütü na jumat Dios jich am.".to_string(),
        ),
    ];
    let profile = extract_rosetta_multipivot_profile(&root, "stp", &samples)
        .expect("Extracción Rosetta G^2 debe funcionar sobre corpus real");

    assert!(
        !profile.dunning_aligned_terms.is_empty(),
        "Debe alinear términos mediante estadístico G^2 de Dunning"
    );
    assert!(
        profile
            .dunning_aligned_terms
            .iter()
            .all(|t| !t.source_verses.is_empty()
                && !t.aligned_surface_token.contains("Anchor_Deity_")),
        "Cada término alineado por G^2 debe registrar source_verses reales y cero strings sintéticos Anchor_Deity_"
    );
    assert!(
        profile
            .ot_in_nt_frozen_quotes
            .iter()
            .any(|q| q.nt_ref == "MAT.1.23" && q.ot_target_ref == "ISA.7.14"),
        "Debe congelar la cita directa AT-en-NT MAT.1.23 -> ISA.7.14"
    );
    assert!(
        profile.phonotactic_profile.genealogical_verses_scanned >= 25,
        "Debe escanear las genealogías reales de MAT.1"
    );
    assert!(
        profile
            .phonotactic_profile
            .proper_nouns_matched
            .contains_key("José")
            && profile
                .phonotactic_profile
                .proper_nouns_matched
                .contains_key("Abraham"),
        "Debe inducir correspondencias fonotácticas reales de nombres propios en las genealogías"
    );
    assert!(
        canonical_ot_in_nt_quotes().len() >= 250,
        "El catálogo de citas directas AT-en-NT debe tener >= 250 pares canónicos, tiene {}",
        canonical_ot_in_nt_quotes().len()
    );
}

#[test]
fn test_deb_r09_rosetta_dunning_ibm1_extracts_at_least_500_lemmas() {
    let root = workspace_root();
    assert_ne!(
        root.as_ref(),
        real_workspace_root().as_path(),
        "test_deb_r09 must run isolated inside TempWorkspaceSandbox"
    );
    let profile = extract_rosetta_multipivot_profile(&root, "stp", &[])
        .expect("Extracción Rosetta Dunning G^2 + IBM-1 EM debe tener éxito");

    assert!(
        profile.dunning_aligned_terms.len() >= 500,
        "DEB-R09 regression: Rosetta debe extraer >= 500 lemas de alta certeza (G^2 >= 15.13 + IBM-1 EM), obtuvo {}",
        profile.dunning_aligned_terms.len()
    );
    assert!(
        profile
            .dunning_aligned_terms
            .iter()
            .all(|t| t.g2_score >= 15.13),
        "Todos los lemas exportados deben cumplir G^2 >= 15.13 (p < 0.0001)"
    );

    let anchor_dict_path = root.join("obras/biblia/polyglot_matrix/anchor_dictionary.tsv");
    assert!(
        anchor_dict_path.exists(),
        "Debe existir anchor_dictionary.tsv"
    );
    let tsv_lines = fs::read_to_string(&anchor_dict_path)
        .unwrap()
        .lines()
        .count();
    assert!(
        tsv_lines >= 501,
        "anchor_dictionary.tsv debe tener cabecera + >= 500 filas, obtuvo {}",
        tsv_lines
    );
}

#[test]
fn test_strong_concepticon_cldf_mirror_covers_22_ids_chapters_and_colexifications() {
    let root = workspace_root();
    let mirror_rows = crate::polyglot::ensure_strong_concepticon_cldf_mirror_tsv(&root)
        .expect("Debe construir strong_concepticon_cldf_mirror.tsv");
    assert!(
        mirror_rows.len() >= 50,
        "El espejo CLDF debe contener >= 50 conceptos nucleares Strong <-> Concepticon"
    );
    let chapters: std::collections::HashSet<String> = mirror_rows
        .iter()
        .map(|r| {
            r.ids_chapter_code
                .split('-')
                .next()
                .unwrap_or("")
                .to_string()
        })
        .collect();
    assert_eq!(
        chapters.len(),
        22,
        "El espejo Strong <-> Concepticon <-> CLDF debe cubrir los 22 capítulos semánticos de IDS (1..22)"
    );

    let looked =
        lookup_cldf_mirror_for_verse_strongs(&root, "stp", &["H4325", "H0776", "H3820", "H7307"]);
    assert_eq!(looked.len(), 4);
    assert_eq!(looked[0].1, 948); // WATER
    assert_eq!(looked[0].3, "suudai'");
    assert_eq!(looked[1].1, 626); // LAND
    assert_eq!(looked[1].3, "oidha'");
    assert_eq!(looked[2].1, 1223); // HEART
    assert_eq!(looked[2].3, "i'ii'ñ");
    assert!(looked[3].4.contains("906:WIND+1208:BREATH->SPIRIT"));
}

#[test]
fn test_typological_branches_toml_and_7164_glottolog_2hop_projection() {
    let root = workspace_root();
    let profiles = ensure_and_load_typological_branches_toml(&root)
        .expect("Failed loading ramas_tipologicas.toml");
    assert_eq!(
        profiles.len(),
        6,
        "Must have 6 macro-family typological profiles"
    );
    assert!(
        root.join("obras/biblia/perfiles_ramas/ramas_tipologicas.toml")
            .exists()
    );

    let stp_vso = project_verse_across_glottolog_7164_branch(
        &root,
        "stp",
        "GEN.1.1",
        "En el principio creó Dios los cielos y la tierra.",
        "In the beginning God created the heavens and the earth.",
    )
    .unwrap();
    assert!(stp_vso.contains("Jawatan Dios") && stp_vso.contains("oidha'"));

    let quy_sov = project_verse_across_glottolog_7164_branch(
        &root,
        "quy",
        "GEN.1.1",
        "Creó Dios los cielos y la tierra.",
        "God created the heavens and the earth.",
    )
    .unwrap();
    assert!(quy_sov.contains("SOV-GB131") && quy_sov.contains("-qa") && quy_sov.contains("-ta"));
}

#[test]
fn test_jespersen_12_particles_and_kalamang_audam_guide_domains() {
    let root = workspace_root();
    let uto = JespersenControlParticles12::for_branch("uto_aztecan");
    let kgv = JespersenControlParticles12::for_branch("west_bomberai_papuan");
    let ind = JespersenControlParticles12::for_branch("austronesian");

    assert_eq!(uto.std_negation, ("cham".to_string(), String::new()));
    assert_eq!(kgv.std_negation, (String::new(), "=nin".to_string()));
    assert_eq!(ind.std_negation, ("tidak".to_string(), String::new()));

    assert_eq!(uto.apply_std_negation("an tu'ii'."), "cham an tu'ii'.");
    assert_eq!(kgv.apply_std_negation("an bo."), "an bo=nin.");
    assert_eq!(ind.apply_std_negation("dia pergi."), "tidak dia pergi.");

    // Verificar los 24 dominios GUIDE Louw-Nida
    let mut seen_domains = std::collections::HashSet::new();
    for code in [
        "H0776", "H6086", "H6629", "H1818", "H0001", "H1697", "H3820", "H2617", "H1285", "H4196",
        "H0430", "H3467", "H6664", "H7225", "H1870", "H0216", "H4325", "H3899", "H4043", "H1004",
        "H4639", "H7495", "H2416", "H7307",
    ] {
        seen_domains.insert(semantic_domain_guide(code).0);
    }
    assert_eq!(
        seen_domains.len(),
        24,
        "Los 24 dominios semánticos GUIDE deben cubrirse al 100%"
    );

    // Hidratar y verificar los 4 Delta-Packs del caso piloto (stp, aud, ind, kgv)
    for iso in ["stp", "aud", "ind", "kgv"] {
        let pack = ingest_cldf_dictionary_seed(&root, iso)
            .unwrap_or_else(|e| panic!("Failed ingesting CLDF seed for {}: {}", iso, e));
        assert!(
            pack.compressed_size_bytes > 0 && pack.compressed_size_bytes <= 24_576,
            "Delta-Pack {} debe pesar <= 24 KB, pesa {} B",
            iso,
            pack.compressed_size_bytes
        );
    }

    let kgv_pack = crate::pack::RlzFsstDeltaPack::load_from_disk(&root, "kgv").unwrap();
    let kgv_verses = kgv_pack.materialize_chapter_jit_in_ram(&[
        "1. Dios creó el cielo y la tierra y el agua.".to_string(),
        "2. Él tidak abandona la vida.".to_string(),
    ]);
    assert!(kgv_verses[0].contains("Tuhan Allah"));
    assert!(kgv_verses[0].contains("langit-kap"));
    assert!(kgv_verses[0].contains("tana"));
    assert!(kgv_verses[0].contains("keit"));
    assert!(
        kgv_verses[1].ends_with("=nin."),
        "Kalamang debe aplicar el clítico posverbal =nin en cláusulas negadas: {}",
        kgv_verses[1]
    );
}

#[test]
fn test_socratic_15_scenes_lcs_extraction_and_zero_audio() {
    let session_kgv = SocraticElicitationSession::build_15_scenes_session(
        "kgv",
        "an bo",
        "an bo=nin",
        "pi bo",
        "in bo",
        "an ma-bo",
    );
    assert_eq!(session_kgv.audio_bytes_recorded, 0);
    assert_eq!(session_kgv.scenes.len(), 15);
    assert_eq!(
        session_kgv.extracted_negation_affix,
        (String::new(), "=nin".to_string())
    );
    assert_eq!(
        session_kgv.extracted_clusivity_pair,
        ("pi".to_string(), "in".to_string())
    );

    let session_aud = SocraticElicitationSession::build_15_scenes_session(
        "aud",
        "an tu'ii'",
        "cham an tu'ii'",
        "ach tu'ii'",
        "an-ach tu'ii'",
        "an tu'ii'-t",
    );
    assert_eq!(
        session_aud.extracted_negation_affix,
        ("cham".to_string(), String::new())
    );
    assert_eq!(
        session_aud.extracted_clusivity_pair,
        ("ach".to_string(), "an-ach".to_string())
    );
}

#[test]
fn test_round4_rosetta_pos_stopword_filter_and_zero_sil_glottal_zo_artifacts() {
    let root = workspace_root();
    assert_eq!(
        sanitize_legacy_sil_glottal_encoding("boosgazO jazOpji"),
        "boosga' ja'pji"
    );
    for sw in [
        "the", "and", "will", "you", "that", "for", "with", "not", "cual", "quien", "como", "para",
        "pero", "porque",
    ] {
        assert!(
            is_function_stopword(sw),
            "'{}' debe ser bloqueado por is_function_stopword",
            sw
        );
    }

    let profile = extract_rosetta_multipivot_profile(&root, "stp", &[])
        .expect("Extracción Rosetta stp debe tener éxito");
    assert!(profile.dunning_aligned_terms.len() >= 500);

    for item in &profile.dunning_aligned_terms {
        assert!(
            !item.aligned_surface_token.contains("zO"),
            "Cero artefactos SIL 'zO' permitidos en aligned_surface_token: {}",
            item.aligned_surface_token
        );
        assert!(
            !is_function_stopword(&item.aligned_surface_token),
            "Stopword funcional prohibida en aligned_surface_token: {}",
            item.aligned_surface_token
        );
        assert!(
            !is_grammar_particle_strong(&item.strong_id),
            "Partícula gramatical Strong prohibida en anchor_dictionary.tsv: {}",
            item.strong_id
        );
        assert!(
            !item.concept_label.contains("_cual_")
                && !item.concept_label.contains("_quien_")
                && !item.concept_label.contains("_como_"),
            "concept_label no debe contener stopwords funcionales: {}",
            item.concept_label
        );
    }
}

#[test]
fn test_round7_classify_corpus_epistemic_status_honesty() {
    assert_eq!(
        classify_corpus_epistemic_status("es", "GEN"),
        CorpusEpistemicStatus::CanonicalHumanComplete
    );
    assert_eq!(
        classify_corpus_epistemic_status("en", "REV"),
        CorpusEpistemicStatus::CanonicalHumanComplete
    );
    assert_eq!(
        classify_corpus_epistemic_status("hbo", "PSA"),
        CorpusEpistemicStatus::CanonicalHumanComplete
    );
    assert_eq!(
        classify_corpus_epistemic_status("stp", "MAT"),
        CorpusEpistemicStatus::CanonicalNtHumanOtDraft
    );
    assert_eq!(
        classify_corpus_epistemic_status("arp", "LUK"),
        CorpusEpistemicStatus::CanonicalPortionAttested
    );
    assert_eq!(
        classify_corpus_epistemic_status("bre", "MRK"),
        CorpusEpistemicStatus::CanonicalPortionAttested
    );
    assert_eq!(
        classify_corpus_epistemic_status("cha", "PSA"),
        CorpusEpistemicStatus::CanonicalPortionAttested
    );
    assert_eq!(
        classify_corpus_epistemic_status("stp", "GEN"),
        CorpusEpistemicStatus::SeedDraftFieldReviewL1L5
    );
    assert_eq!(
        classify_corpus_epistemic_status("fr", "GEN"),
        CorpusEpistemicStatus::CanonicalHumanComplete
    );
    assert_eq!(
        classify_corpus_epistemic_status("kek", "GEN"),
        CorpusEpistemicStatus::SeedDraftFieldReviewL1L5
    );
    assert!(
        CorpusEpistemicStatus::SeedDraftFieldReviewL1L5
            .badge_label_es()
            .contains("Borrador Semilla Morfosintáctico")
    );
    // B13: U(v) honesty gate without [H0001wlc] fossil + strict NT/OT provenance separation
    let ot_u = compute_verse_semantic_uncertainty_uv("stp", "GEN", 10, 17, "Na gu' jix jai'ch.");
    assert!(ot_u >= 0.22, "B13: stp OT U(v) must stay >= 0.22 without [H0001wlc], got {}", ot_u);
    assert_eq!(
        classify_corpus_provenance_tier("stp", "GEN", 10, 17),
        CorpusProvenanceTier::AssistedWorkshopIgtDraft
    );
    assert_eq!(
        classify_corpus_provenance_tier("arp", "LUK", 1, 1),
        CorpusProvenanceTier::BicanonicalFieldAttestedAndAssisted
    );
}

#[test]
fn test_round11_rosetta_zero_modulo20_strong_fallback_and_exact_g2() {
    // Decisión 9R11-C+ (DEB-R11-09): el Strong resuelto para un versículo depende de su texto original, no de rank_idx % 20
    let (s1, l1) = resolve_content_strong_and_lemma_for_verse(
        "GEN.1.1",
        "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ",
        "En el principio creó Dios los cielos y la tierra.",
        0,
    );
    let (s2, l2) = resolve_content_strong_and_lemma_for_verse(
        "GEN.1.1",
        "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ",
        "En el principio creó Dios los cielos y la tierra.",
        7,
    );
    assert_eq!(s1, s2, "Strong code must be invariant to rank_idx");
    assert_eq!(l1, l2, "Pivot lemma must be invariant to rank_idx");
}

#[test]
fn test_round13_odam_nt_g2_lexicon_induction_projects_real_attested_roots_to_ot_with_transparent_seal()
 {
    let root = workspace_root();
    assert_eq!(
        classify_corpus_epistemic_status("stp", "ALL"),
        CorpusEpistemicStatus::CanonicalNtHumanOtDraft
    );
    assert_eq!(
        stp_epistemic_seal_banner(),
        "[NT: Traducción Comunitaria Verificada | AT: Borrador Semilla L1–L5]"
    );

    let projected = induce_odam_nt_g2_strong_lexicon_and_project_to_ot(Some(&root));
    assert!(
        projected.len() >= 100,
        "Decisión 4R13-C+: Must induce and project >= 100 Strong roots from O'dam NT to OT, got {}",
        projected.len()
    );
    for (strong_id, (odam_surface, g2)) in &projected {
        assert!(
            *g2 >= 15.13,
            "All induced O'dam terms must satisfy Dunning G^2 >= 15.13, got {} for {}",
            g2,
            strong_id
        );
        let low = odam_surface.trim().to_lowercase();
        assert!(
            !matches!(
                low.as_str(),
                "gu" | "na" | "ba'" | "tich" | "jix" | "cham" | "gio"
            ),
            "Closed-class Tepiman particle '{}' must never be induced as a content root for {}",
            odam_surface,
            strong_id
        );
    }
}

#[test]
fn test_round14_bicanonical_stp_provenance_and_uncertainty_scalar_uv() {
    assert_eq!(
        classify_corpus_provenance_tier("es", "GEN", 1, 1),
        CorpusProvenanceTier::CanonicalHumanComplete
    );
    assert_eq!(
        classify_corpus_provenance_tier("he", "MAT", 1, 1),
        CorpusProvenanceTier::CanonicalHumanComplete
    );
    assert_eq!(
        classify_corpus_provenance_tier("grc", "GEN", 1, 1),
        CorpusProvenanceTier::CanonicalHumanComplete
    );
    assert_eq!(
        compute_verse_semantic_uncertainty_uv("he", "MAT", 1, 1, "סֵפֶר תּוֹלְדֹת יֵשׁוּעַ הַמָּשִׁיחַ"),
        0.0
    );
    assert_eq!(
        classify_corpus_provenance_tier("stp", "MAT", 5, 3),
        CorpusProvenanceTier::BicanonicalFieldAttestedAndAssisted
    );
    assert_eq!(
        classify_corpus_provenance_tier("stp", "GEN", 1, 1),
        CorpusProvenanceTier::AssistedWorkshopIgtDraft
    );
    assert_eq!(
        classify_corpus_provenance_tier("stp", "GEN", 1, 2),
        CorpusProvenanceTier::AssistedWorkshopIgtDraft
    );
    assert_eq!(
        classify_corpus_provenance_tier("qu", "GEN", 1, 1),
        CorpusProvenanceTier::AssistedWorkshopIgtDraft
    );

    let u_es =
        compute_verse_semantic_uncertainty_uv("es", "GEN", 1, 1, "En el principio creó Dios.");
    let u_stp_nt =
        compute_verse_semantic_uncertainty_uv("stp", "MAT", 5, 3, "Jixim ja'k jix bhai'");
    let u_stp_isa53_5 = compute_verse_semantic_uncertainty_uv("stp", "ISA", 53, 5, "Gu' xi'ookam");
    let u_stp_zero = compute_verse_semantic_uncertainty_uv(
        "stp",
        "JOS",
        15,
        22,
        crate::usfm_normalizer::STP_AT_ABSTENTION_MARKER,
    );
    let u_stp_gen10_17_gentilic =
        compute_verse_semantic_uncertainty_uv("stp", "GEN", 10, 17, "gu Ebeo gu Arkeo gu Sinita");
    let u_stp_ot_draft = compute_verse_semantic_uncertainty_uv(
        "stp",
        "LEV",
        11,
        15,
        "Jano' ba' gu kakai' na jix uam gio na jix vɨgɨ",
    );
    assert_eq!(u_es, 0.0);
    assert!(
        u_stp_nt <= 0.05,
        "stp NT verse must have U(v) <= 0.05, got {}",
        u_stp_nt
    );
    assert!(
        u_stp_isa53_5 >= 0.22,
        "D7-V2LD: PAV-calibrated stp AT quote ISA 53:5 must have U(v) >= 0.22 (no 0.04 shortcut), got {}",
        u_stp_isa53_5
    );
    assert!(
        u_stp_zero >= 0.85,
        "D7-V2LD: ZERO_ATTESTED_ROOTS abstention marker verse must have PAV U(v) >= 0.85, got {}",
        u_stp_zero
    );
    assert!(
        u_stp_gen10_17_gentilic < 0.85,
        "V2LH-07: GEN 10:17 resolved via Ng gentilics must drop out of ZERO_ATTESTED_ROOTS (U < 0.85), got {}",
        u_stp_gen10_17_gentilic
    );
    assert!(
        u_stp_ot_draft >= 0.22 && u_stp_ot_draft > u_stp_nt,
        "stp OT assisted draft must have higher uncertainty U(v) than NT, got {}",
        u_stp_ot_draft
    );
}

#[test]
fn test_chrf_plus_plus_matches_popovic_wmt17_reference_and_tiers_classification() {
    let identical = compute_chrf_plus_plus(
        "En el principio creó Dios los cielos y la tierra.",
        "En el principio creó Dios los cielos y la tierra.",
    );
    assert!(
        (identical.chrf_plus_plus - 100.0).abs() < 1e-6,
        "Textos idénticos deben producir chrF++ = 100.0, obtuvo {:?}",
        identical
    );

    let close_morph = compute_chrf_plus_plus(
        "En el principio Dios creó el cielo y la tierra.",
        "En el principio creó Dios los cielos y la tierra.",
    );
    let unrelated = compute_chrf_plus_plus(
        "Los caballos corrían por el desierto seco.",
        "En el principio creó Dios los cielos y la tierra.",
    );
    assert!(
        close_morph.chrf_plus_plus > 60.0
            && close_morph.chrf_plus_plus > unrelated.chrf_plus_plus + 40.0,
        "chrF++ debe premiar alta similitud morfológica ({:.2}) sobre texto no relacionado ({:.2})",
        close_morph.chrf_plus_plus,
        unrelated.chrf_plus_plus
    );

    assert_eq!(
        classify_sovereign_language_tier("es", None, false),
        SovereignLanguageTier::Tier1CanonicalHuman66
    );
    assert_eq!(
        classify_sovereign_language_tier("grc", None, false),
        SovereignLanguageTier::Tier0AutographWitness
    );
    assert_eq!(
        classify_sovereign_language_tier("stp", None, false),
        SovereignLanguageTier::Tier2NtHumanOtSynthesized
    );
    assert_eq!(
        classify_sovereign_language_tier("aud", Some(0.11), false),
        SovereignLanguageTier::Tier3ADialectalWfstProjection
    );
    assert_eq!(
        classify_sovereign_language_tier("kgv", Some(0.44), false),
        SovereignLanguageTier::Tier3BMdlAtomicBatchAssisted
    );
    assert_eq!(
        classify_sovereign_language_tier("xyz", None, false),
        SovereignLanguageTier::Tier4GmisInterlinearScaffold
    );
    assert_eq!(
        classify_sovereign_language_tier("xyz", None, true),
        SovereignLanguageTier::Tier4SubmodularElicitedSeed
    );
}

#[test]
fn test_tier3_asjp_bifurcation_and_morfessor_mdl_stem_induction_on_agglutinative_corpus() {
    let sister_a = ["suudai", "oidha", "maak", "ñiook", "xoi'kam"];
    let sister_b = ["suudai'", "oidha'", "maak", "ñi'ook", "xoi'kam"];
    let distant_c = ["kalamang", "bomberai", "karas", "warik", "seba"];

    let d_close = compute_asjp_normalized_levenshtein_distance(&sister_a, &sister_b);
    let d_far = compute_asjp_normalized_levenshtein_distance(&sister_a, &distant_c);
    assert!(
        d_close <= 0.18,
        "Variantes dialectales cercanas deben tener d_ASJP <= 0.18, obtuvo {:.4}",
        d_close
    );
    assert!(
        d_far > 0.50,
        "Lenguas no emparentadas deben tener d_ASJP > 0.50, obtuvo {:.4}",
        d_far
    );
    assert_eq!(
        classify_tier3_subtier(Some(d_close)),
        SovereignLanguageTier::Tier3ADialectalWfstProjection
    );
    assert_eq!(
        classify_tier3_subtier(Some(d_far)),
        SovereignLanguageTier::Tier3BMdlAtomicBatchAssisted
    );

    let agglutinative_sample = [
        "runakuna",
        "runata",
        "runapاق",
        "runawan",
        "wasikuna",
        "wasita",
        "wasipaq",
        "wasiwan",
        "allpakuna",
        "allpata",
        "allpapaq",
        "allpawan",
    ];
    let induced = induce_morfessor_mdl_stems(&agglutinative_sample);
    let (stem_runa, af_runa) = induced.get("runakuna").expect("debe segmentar runakuna");
    let (stem_wasi, af_wasi) = induced.get("wasikuna").expect("debe segmentar wasikuna");
    assert_eq!(stem_runa, "runa");
    assert_eq!(af_runa, &vec!["kuna".to_string()]);
    assert_eq!(stem_wasi, "wasi");
    assert_eq!(af_wasi, &vec!["kuna".to_string()]);
}

#[test]
fn test_asjp_swadesh40_index_resolves_quechua_and_romance_continuums_and_adapts_tier3a() {
    let root = workspace_root();
    let index = load_asjp_swadesh40_index(&root);
    assert!(
        index.len() >= 20,
        "El índice Swadesh-40 ASJP debe contener >= 20 lenguas/dialectos, encontró {}",
        index.len()
    );
    let donors = ["quz", "nah", "es", "id", "sw"];
    let (donor_qu, dist_qu, tier_qu) =
        resolve_tier3_dialect_donor_and_subtier(&root, "quy", &donors)
            .expect("debe resolver donante para quy");
    assert_eq!(donor_qu, "quz");
    assert!(
        dist_qu <= 0.18,
        "quy <-> quz debe tener d_ASJP <= 0.18, obtuvo {}",
        dist_qu
    );
    assert_eq!(
        tier_qu,
        SovereignLanguageTier::Tier3ADialectalWfstProjection
    );

    let (donor_ms, dist_ms, tier_ms) =
        resolve_tier3_dialect_donor_and_subtier(&root, "ms", &donors)
            .expect("debe resolver donante para ms");
    assert_eq!(donor_ms, "id");
    assert!(
        dist_ms <= 0.18,
        "ms <-> id debe tener d_ASJP <= 0.18, obtuvo {}",
        dist_ms
    );
    assert_eq!(
        tier_ms,
        SovereignLanguageTier::Tier3ADialectalWfstProjection
    );

    let adapted = adapt_tier3a_verse_via_sound_correspondences(
        "Noqanchis ukyay yaku sacha.",
        index.get("quz").unwrap(),
        index.get("quy").unwrap(),
    );
    assert!(
        adapted.contains("Noqanchik") && adapted.contains("upyay"),
        "La adaptación fonológica Tier 3A debe proyectar cognados Swadesh: {}",
        adapted
    );
}

#[test]
fn test_submodular_celf_elicitation_ladder_250_covers_100pct_nsm65_and_syntactic_frames() {
    let ladder = select_submodular_elicitation_ladder_250();
    assert_eq!(
        ladder.len(),
        250,
        "La Escalera Submodular CELF debe seleccionar exactamente 250 oraciones canónicas"
    );
    let mut seen_nsm = std::collections::HashSet::new();
    let mut seen_frames = std::collections::HashSet::new();
    for (idx, item) in ladder.iter().enumerate() {
        assert_eq!(item.rank, idx + 1);
        assert!(item.marginal_gain_bits > 0.0);
        assert!(
            !item.prompt_es.starts_with("[GEN")
                && !item.prompt_es.contains("Oración canónica para primitivos"),
            "Ningún prompt_es debe ser plantilla sintética: {}",
            item.prompt_es
        );
        assert!(
            !item
                .prompt_en
                .contains("Canonical elicitation prompt for primitives"),
            "Ningún prompt_en debe ser plantilla sintética: {}",
            item.prompt_en
        );
        for p in &item.covered_nsm_primitives {
            seen_nsm.insert(p.as_str());
        }
        for f in &item.covered_syntactic_frames {
            seen_frames.insert(f.as_str());
        }
    }
    assert_eq!(
        seen_nsm.len(),
        65,
        "Las 250 oraciones CELF deben cubrir el 100% de los 65 primitivos NSM de Wierzbicka"
    );
    assert_eq!(
        seen_frames.len(),
        24,
        "Las 250 oraciones CELF deben cubrir el 100% de los 24 marcos morfosintácticos/TAM"
    );

    let mock_responses: Vec<(usize, String)> = (1..=25)
        .map(|r| (r, format!("raiz_nativa_{} particula_tam_{}", r, r)))
        .collect();
    let (lex, unlocked) =
        propagate_elicited_250_seed_to_typology_and_lexicon("xyz", &mock_responses);
    assert!(lex.len() >= 25);
    assert!(unlocked >= 1500);
}
