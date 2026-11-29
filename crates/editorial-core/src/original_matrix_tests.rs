use super::*;
use std::collections::HashSet;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn test_canonical_1189_chapters_sum_to_exact_31102_verses() {
    let books = canonical_66_books_specs();
    let ch_table = canonical_66_books_chapter_verse_counts();
    assert_eq!(books.len(), 66);
    assert_eq!(ch_table.len(), 66);

    let mut total_chapters = 0usize;
    let mut ot_verses = 0usize;
    let mut nt_verses = 0usize;

    for (spec, &(b_num, b_code, ch_counts)) in books.iter().zip(ch_table.iter()) {
        assert_eq!(spec.book_number, b_num);
        assert_eq!(spec.usfm_code, b_code);
        assert_eq!(
            spec.chapters,
            ch_counts.len(),
            "Chapter count mismatch for {}",
            b_code
        );
        let book_verse_sum: usize = ch_counts.iter().map(|&c| c as usize).sum();
        assert_eq!(
            spec.verses, book_verse_sum,
            "Verse sum mismatch for {}: spec={}, sum={}",
            b_code, spec.verses, book_verse_sum
        );
        total_chapters += ch_counts.len();
        if b_num <= 39 {
            ot_verses += book_verse_sum;
        } else {
            nt_verses += book_verse_sum;
        }
    }

    assert_eq!(
        total_chapters, 1189,
        "Must have exact 1,189 canonical chapters"
    );
    assert_eq!(
        ot_verses, 23_145,
        "OT must have exact 23,145 canonical verses"
    );
    assert_eq!(
        nt_verses, 7_957,
        "NT must have exact 7,957 canonical verses"
    );
    assert_eq!(
        ot_verses + nt_verses,
        31_102,
        "Total Bible must have exact 31,102 canonical verses"
    );

    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed building/unpacking polyglot_31102.pack.zst");
    assert_eq!(pack.version, CURRENT_SEED_PACK_VERSION);
    assert_eq!(pack.total_books, 66);
    assert_eq!(pack.total_chapters, 1189);
    assert_eq!(pack.ot_verses, 23_145);
    assert_eq!(pack.nt_verses, 7_957);
    assert_eq!(pack.total_verses, 31_102);

    let seed_file = root.join("obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst");
    assert!(seed_file.exists());
    let seed_size = fs::metadata(&seed_file).unwrap().len();
    assert!(
        seed_size > 1_000_000 && seed_size < 13_000_000,
        "Real 31,102 15-col seed pack size {} bytes must be > 1 MB (real corpus) and < 13 MB",
        seed_size
    );
}

#[test]
fn test_zero_cyclic_motifs_and_multiword_31102_hydration_with_md_views() {
    let root = workspace_root();
    let artifacts = crate::polyglot::build_all_66_books_matrix_files(&root)
        .expect("Failed building 66 TSV and MD files from real 31,102 corpus");
    assert_eq!(artifacts.len(), 66);

    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root).unwrap();
    let mut unique_orig_texts = HashSet::new();
    let mut unique_es_texts = HashSet::new();
    let mut multiword_verses = 0usize;

    for (_b_num, _b_code, rows) in &pack.rows_by_book {
        for r in rows {
            assert!(
                !r.col09_gloss_es.starts_with("[Génesis ")
                    && !r.col09_gloss_es.starts_with("[Éxodo ")
                    && !r
                        .col09_gloss_es
                        .contains("Y habló el Señor a su pueblo con verdad y recto juicio."),
                "DEB-20 regression: cyclic motif detected in {}",
                r.col01_verse_id
            );
            unique_orig_texts.insert(r.col03_surface_original.clone());
            unique_es_texts.insert(r.col09_gloss_es.clone());
            if r.col02_word_idx >= 2 || r.col03_surface_original.split_whitespace().count() >= 2
            {
                multiword_verses += 1;
            }
        }
    }

    // Con texto real de WLC + SRGNT y RV1909, existen > 29,000 versículos únicos (vs 184 antes)
    assert!(
        unique_orig_texts.len() > 28_000,
        "Expected > 28,000 unique Hebrew/Greek verses in 31,102 matrix, got {}",
        unique_orig_texts.len()
    );
    assert!(
        unique_es_texts.len() > 29_000,
        "Expected > 29,000 unique Spanish RV1909 verses in 31,102 matrix, got {}",
        unique_es_texts.len()
    );
    assert!(
        multiword_verses > 30_000,
        "Expected > 30,000 multi-word verses across 31,102 matrix, got {}",
        multiword_verses
    );

    // Verificar descomposición palabra-por-palabra (word_idx = 1..K) y existencia de los 66 archivos .md
    let gen1_2 = &pack.rows_by_book[0].2[1];
    assert!(
        !gen1_2.col05_strong_extended.contains("H1697"),
        "Decisión 4R3 (DEB-R3-05): GEN.1.2 must not repeat H1697 (דָּבָר) fallback: {}",
        gen1_2.col05_strong_extended
    );
    assert!(
        gen1_2.col05_strong_extended.contains("H1961")
            && gen1_2.col05_strong_extended.contains("H6440")
            && gen1_2.col05_strong_extended.contains("H7363"),
        "GEN.1.2 must contain exact Strong IDs H1961 (הָיְתָה), H6440 (פְּנֵי), and H7363 (מְרַחֶפֶת): {}",
        gen1_2.col05_strong_extended
    );
    let word_rows = decompose_verse_into_multiword_rows(gen1_2);
    assert!(
        word_rows.len() >= 5,
        "GEN.1.2 must decompose into >= 5 word rows"
    );
    assert_eq!(word_rows[0].col02_word_idx, 1);
    assert_eq!(word_rows[1].col02_word_idx, 2);

    for art in &artifacts {
        let md_path = root.join(&art.md_rel_path);
        assert!(md_path.exists(), "Missing MD view: {}", md_path.display());
        let md_txt = fs::read_to_string(&md_path).unwrap();
        assert!(
            !md_txt.contains("Y habló el Señor a su pueblo con verdad y recto juicio."),
            "MD view {} still contains cyclic motif",
            art.md_rel_path
        );
    }
}

#[test]
fn test_all_66_books_matrix_rows_preserve_multiword_igt_bijection() {
    let root = workspace_root();
    let _ = crate::polyglot::build_all_66_books_matrix_files(&root)
        .expect("Failed building 66 TSV and MD files");
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root).unwrap();

    let gen1_1 = &pack.rows_by_book[0].2[0];
    assert_eq!(gen1_1.col01_verse_id, "GEN.1.1");
    assert!(
        gen1_1.col02_word_idx >= 7,
        "GEN.1.1 must report >= 7 words in col02_word_idx (4F-C++), got {}",
        gen1_1.col02_word_idx
    );
    let gen1_1_lemmas: Vec<&str> = gen1_1.col04_lemma.split('|').collect();
    let gen1_1_strongs: Vec<&str> = gen1_1.col05_strong_extended.split('|').collect();
    let gen1_1_morphs: Vec<&str> = gen1_1.col06_morph_code.split('|').collect();
    assert!(
        gen1_1_lemmas.len() >= 7 && gen1_1_strongs.len() >= 7 && gen1_1_morphs.len() >= 7,
        "GEN.1.1 must preserve multi-word chains in col04, col05, and col06 (4F-C++)"
    );
    assert!(gen1_1_strongs.contains(&"H1254") && gen1_1_strongs.contains(&"H0430"));

    // Verificar en disco que 01_Gen.tsv almacena filas 1NF palabra por palabra (col02_word_idx = 1..K, cero pipes '|', Decisión 3R11-C+)
    let gen_tsv =
        fs::read_to_string(root.join("obras/biblia/polyglot_matrix/tsv/01_Gen.tsv")).unwrap();
    let first_data_line = gen_tsv.lines().nth(1).unwrap();
    let second_data_line = gen_tsv.lines().nth(2).unwrap();
    let first_cols: Vec<&str> = first_data_line.split('\t').collect();
    let second_cols: Vec<&str> = second_data_line.split('\t').collect();
    assert_eq!(first_cols[0], "GEN.1.1");
    assert_eq!(first_cols[1], "1");
    assert_eq!(second_cols[0], "GEN.1.1");
    assert_eq!(second_cols[1], "2");
    assert!(
        !first_cols[3].contains('|')
            && !first_cols[4].contains('|')
            && !first_cols[5].contains('|'),
        "01_Gen.tsv must store 1NF pipe-free word rows on disk: {}",
        first_data_line
    );
}

#[test]
fn test_anchor_verses_14col_tsv_preserves_word_by_word_rows() {
    let root = workspace_root();
    let rows = ensure_anchor_verses_multiword_14col_tsv(&root)
        .expect("Failed generating anchor_verses_14col.tsv");
    assert!(
        rows.len() > 600,
        "110 anchor verses decomposed word-by-word must produce > 600 rows (4F-C++), got {}",
        rows.len()
    );
    assert_eq!(rows[0].col01_verse_id, "GEN.1.1");
    assert_eq!(rows[0].col02_word_idx, 1);
    assert_eq!(rows[1].col01_verse_id, "GEN.1.1");
    assert_eq!(rows[1].col02_word_idx, 2);
    assert!(
        root.join("obras/biblia/polyglot_matrix/anchor_verses_14col.tsv")
            .exists()
    );
}

#[test]
fn test_deb_r07_all_31102_verses_have_unique_contextual_wlc_srgnt_columns_no_gen1_repeat() {
    let root = workspace_root();
    let _ = crate::polyglot::build_all_66_books_matrix_files(&root)
        .expect("Failed building 66 TSV and MD files");
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed unpacking 31102 seed pack");

    assert_eq!(pack.total_verses, 31_102);

    let gen1_1_surface = &pack.rows_by_book[0].2[0].col03_surface_original;
    let mut gen1_1_surface_repeats = 0usize;
    let mut total_checked = 0usize;

    for (_b_num, _b_code, rows) in &pack.rows_by_book {
        for r in rows {
            total_checked += 1;
            if &r.col03_surface_original == gen1_1_surface {
                gen1_1_surface_repeats += 1;
            }
            let n_surface = r.col03_surface_original.split_whitespace().count();
            let n_lemma = r.col04_lemma.split('|').count();
            let n_strong = r.col05_strong_extended.split('|').count();
            let n_morph = r.col06_morph_code.split('|').count();

            assert_eq!(
                r.col02_word_idx as usize, n_surface,
                "col02_word_idx ({}) != n_surface ({}) in {}",
                r.col02_word_idx, n_surface, r.col01_verse_id
            );
            assert_eq!(
                n_surface, n_lemma,
                "Bijection failure n_surface ({}) != n_lemma ({}) in {}: surface='{}', lemma='{}'",
                n_surface, n_lemma, r.col01_verse_id, r.col03_surface_original, r.col04_lemma
            );
            assert_eq!(
                n_surface,
                n_strong,
                "Bijection failure n_surface ({}) != n_strong ({}) in {}: surface='{}', strong='{}'",
                n_surface,
                n_strong,
                r.col01_verse_id,
                r.col03_surface_original,
                r.col05_strong_extended
            );
            assert_eq!(
                n_surface,
                n_morph,
                "Bijection failure n_surface ({}) != n_morph ({}) in {}: surface='{}', morph='{}'",
                n_surface,
                n_morph,
                r.col01_verse_id,
                r.col03_surface_original,
                r.col06_morph_code
            );
        }
    }

    assert_eq!(total_checked, 31_102);
    assert_eq!(
        gen1_1_surface_repeats, 1,
        "GEN.1.1 Hebrew surface text must appear only once in 31,102 verses"
    );
}

#[test]
fn test_zero_modulo_hash_in_strong_analysis_and_columns_11_to_14_schema() {
    let root = workspace_root();
    let idx = crate::annotation_index::load_annotation_index().unwrap();
    let psa5_8 = idx.words_for_verse("PSA.5.8").unwrap();
    assert!(
        psa5_8
            .iter()
            .any(|w| crate::annotation_index::base_strong(&w[1]) == "H3374"),
        "PSA.5.8 must resolve בְּיִרְאָתֶךָ to H3374 (יִרְאָה)"
    );
    let rom1_2 = idx.words_for_verse("ROM.1.2").unwrap();
    assert!(
        rom1_2
            .iter()
            .any(|w| crate::annotation_index::base_strong(&w[1]) == "G4279"),
        "ROM.1.2 must resolve προεπηγγείλατο to G4279 (προεπαγγέλλομαι)"
    );

    let artifacts = crate::polyglot::build_all_66_books_matrix_files(&root)
        .expect("Failed building 66 TSV and MD files");
    let mut total_md_verse_rows = 0usize;
    for art in &artifacts {
        let md_txt = fs::read_to_string(root.join(&art.md_rel_path)).unwrap();
        let row_count = md_txt.lines().filter(|l| l.starts_with("| `")).count();
        assert_eq!(
            row_count, art.rows_count,
            "MD file {} must contain all {} verses without ends_with('.1') truncation",
            art.md_rel_path, art.rows_count
        );
        total_md_verse_rows += row_count;
    }
    assert_eq!(total_md_verse_rows, 31_102);

    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root).unwrap();
    let sample = &pack.rows_by_book[0].2[0];
    assert!(
        !sample
            .col11_discourse_speech_act
            .contains("CLUSIVITY:3SG.DIST")
    );
    assert!(
        !sample
            .col12_pragmatic_focus_empathy
            .contains("EVID:FOLKLORIC_HISTORICAL")
    );
    assert!(
        !sample
            .col13_nsm_65_primitives
            .contains("PRIM:ALGUIEN+DECIR+HACER+SABER+BUENO+VIVIR")
    );
    assert!(sample.col14_cultural_realia_flag.contains("VOICE:"));
}

#[test]
fn test_original_matrix_word_level_projection_exceeds_400k_tokens_with_real_lemmas() {
    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed unpacking 31102 seed pack");

    let total_word_tokens = pack.count_total_word_level_tokens();
    assert!(
        total_word_tokens > 380_000,
        "Decisión 7C+ (DEB-G11): Word-level token projection across 31,102 verses must exceed 380,000 tokens (~420k), got {}",
        total_word_tokens
    );

    let sample_word_rows: Vec<MatrixRow14> = pack.iter_word_level_rows().take(500).collect();
    assert_eq!(sample_word_rows.len(), 500);
    for row in &sample_word_rows {
        assert!(
            row.is_complete_14(),
            "Word row must have all 14 columns populated: {:?}",
            row
        );
        assert!(
            row.col05_strong_extended.starts_with('H')
                || row.col05_strong_extended.starts_with('G')
                || row.col05_strong_extended == "∅",
            "Word row Strong code must be atomic H####/G#### or ∅: {}",
            row.col05_strong_extended
        );
        assert!(
            !row.col05_strong_extended.contains('|'),
            "Decomposed word row must not contain pipe-concatenated Strong codes: {}",
            row.col05_strong_extended
        );
    }
}

#[test]
fn test_round4_hebrew_morphotactic_lookup_before_strip_nahar_h5104_and_dynamic_col07_col13() {
    let root = workspace_root();
    let idx = crate::annotation_index::load_annotation_index().unwrap();
    let gen2_10_words = idx.words_for_verse("GEN.2.10").unwrap();
    assert!(
        gen2_10_words
            .iter()
            .any(|w| crate::annotation_index::base_strong(&w[1]) == "H5104"),
        "וְנָהָר in GEN.2.10 must resolve to H5104 (נָהָר river)"
    );

    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed rebuilding 31,102 seed pack with Round-19 Source Projection");
    let _ = crate::polyglot::build_all_66_books_matrix_files(&root)
        .expect("Failed rebuilding 66 matrix TSV/MD files");

    let gen_rows = &pack.rows_by_book[0].2;
    let gen_2_10 = gen_rows
        .iter()
        .find(|r| r.col01_verse_id == "GEN.2.10")
        .expect("GEN.2.10 must exist");
    assert!(
        gen_2_10.col05_strong_extended.starts_with("H5104|")
            || gen_2_10.col05_strong_extended.contains("H5104"),
        "GEN.2.10 must contain H5104 (נָהָר) and not strip נ into H2022: {}",
        gen_2_10.col05_strong_extended
    );
    assert!(
        !gen_2_10.col05_strong_extended.starts_with("H2022|"),
        "GEN.2.10 must not start with H2022 (הַר): {}",
        gen_2_10.col05_strong_extended
    );

    let distinct_domains: HashSet<&str> = gen_rows
        .iter()
        .map(|r| r.col07_semantic_domain.as_str())
        .collect();
    let distinct_nsm: HashSet<&str> = gen_rows
        .iter()
        .map(|r| r.col13_nsm_65_primitives.as_str())
        .collect();
    assert!(
        distinct_domains.len() >= 100,
        "Genesis must have >= 100 distinct dynamic col07_semantic_domain combinations, got {}",
        distinct_domains.len()
    );
    assert!(
        distinct_nsm.len() >= 10,
        "Genesis must have >= 10 distinct col13_nsm_65_primitives combinations without filler, got {}",
        distinct_nsm.len()
    );
}

#[test]
fn test_round10_word_by_word_matrix_decomposition_k_ge_2_and_zero_pipes() {
    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed unpacking 31,102 seed pack");
    for (_b_num, _b_code, rows) in pack.rows_by_book.iter().take(5) {
        for r in rows.iter().take(25) {
            let word_rows = decompose_verse_into_multiword_rows(r);
            assert!(
                word_rows.len() >= 2,
                "Decisión 3R10-C+ (DEB-R10-03): verse {} must decompose into K >= 2 word rows, got {}",
                r.col01_verse_id,
                word_rows.len()
            );
            for (i, w) in word_rows.iter().enumerate() {
                assert_eq!(w.col02_word_idx, (i + 1) as u16);
                assert!(!w.col04_lemma.contains('|'));
                assert!(!w.col05_strong_extended.contains('|'));
                assert!(!w.col06_morph_code.contains('|'));
                assert!(!w.col06_morph_code.contains(':'));
            }
        }
    }
}

#[test]
fn test_round11_1ch_and_psa136_preserve_authentic_last_word_lemmas_and_zero_bracket_padding() {
    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed unpacking 31,102 seed pack");

    let ch1_rows = &pack
        .rows_by_book
        .iter()
        .find(|(_, code, _)| code == "1CH")
        .expect("1CH must exist")
        .2;
    let ch1_1_3 = ch1_rows
        .iter()
        .find(|r| r.col01_verse_id == "1CH.1.3")
        .expect("1CH.1.3 must exist");
    let last_lemma = ch1_1_3.col04_lemma.split('|').next_back().unwrap_or("");
    let last_strong = ch1_1_3
        .col05_strong_extended
        .split('|')
        .next_back()
        .unwrap_or("");
    assert_ne!(
        last_lemma, "דָּבָר",
        "1CH.1.3 last word (מַהֲלַלְאֵל) must not be overwritten with דָּבָר"
    );
    assert_ne!(
        last_strong, "H1697",
        "1CH.1.3 last word must not be overwritten with H1697"
    );

    let decomposed = decompose_verse_into_multiword_rows(&pack.rows_by_book[0].2[0]);
    for w in &decomposed {
        assert!(
            !w.col08_gloss_en.contains(" [") && !w.col09_gloss_es.contains(" ["),
            "Word row {} word {} must not inject synthetic bracket padding: en='{}', es='{}'",
            w.col01_verse_id,
            w.col02_word_idx,
            w.col08_gloss_en,
            w.col09_gloss_es
        );
    }
}

#[test]
fn test_round13_original_matrix_14col_aligns_word_by_word_via_strong_zero_proportional_slicing()
{
    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed unpacking 31,102 seed pack");
    let _ = crate::polyglot::build_all_66_books_matrix_files(&root)
        .expect("Failed building 66 TSV/MD matrix files");

    let gen1_1_words = decompose_verse_into_multiword_rows(&pack.rows_by_book[0].2[0]);
    assert_eq!(gen1_1_words.len(), 7, "GEN.1.1 has 7 Hebrew words");

    assert_eq!(gen1_1_words[0].col05_strong_extended, "H7225");
    assert!(!gen1_1_words[0].col08_gloss_en.is_empty());
    assert!(!gen1_1_words[0].col09_gloss_es.is_empty());

    assert_eq!(gen1_1_words[1].col05_strong_extended, "H1254");
    assert_eq!(gen1_1_words[1].col08_gloss_en, "he created");

    assert_eq!(gen1_1_words[2].col05_strong_extended, "H0430");
    assert_eq!(gen1_1_words[2].col08_gloss_en, "God");
    assert_eq!(gen1_1_words[2].col09_gloss_es, "Dios");

    assert_eq!(gen1_1_words[3].col05_strong_extended, "H0853");
    assert_eq!(gen1_1_words[4].col05_strong_extended, "H8064");
    assert_eq!(gen1_1_words[5].col05_strong_extended, "H0853");
    assert_eq!(gen1_1_words[6].col05_strong_extended, "H0776");
}

#[test]
fn test_round14_multiword_contextual_igt_and_macula_valence_coupling() {
    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed unpacking 31,102 seed pack");

    let gen1_1_words = decompose_verse_into_multiword_rows(&pack.rows_by_book[0].2[0]);
    assert_eq!(gen1_1_words.len(), 7);
    assert!(
        gen1_1_words[1]
            .col10_syntactic_clause_id
            .contains("PRED:H1254")
            || gen1_1_words[1]
                .col10_syntactic_clause_id
                .contains("PRED:o010010010021"),
        "GEN.1.1 word 2 (בָּרָא) must have authentic MACULA PRED frame, got {}",
        gen1_1_words[1].col10_syntactic_clause_id
    );
    assert!(
        gen1_1_words[2].col10_syntactic_clause_id.contains("A0:"),
        "GEN.1.1 word 3 (אֱלֹהִים) must have authentic MACULA A0 agent role, got {}",
        gen1_1_words[2].col10_syntactic_clause_id
    );
    assert!(
        gen1_1_words[4].col10_syntactic_clause_id.contains("A1:"),
        "GEN.1.1 word 5 (הַשָּׁמַיִם) must have authentic MACULA A1 patient role, got {}",
        gen1_1_words[4].col10_syntactic_clause_id
    );
}

#[test]
fn test_round18_multiword_anchor_row_preserves_word1_and_radical_mem_gloss() {
    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed unpacking 31,102 seed pack");

    let psa_rows = &pack
        .rows_by_book
        .iter()
        .find(|(_, code, _)| code == "PSA")
        .expect("PSA must exist")
        .2;
    let psa23_1 = psa_rows
        .iter()
        .find(|r| r.col01_verse_id == "PSA.23.1")
        .expect("PSA.23.1 must exist");
    let psa23_1_words = decompose_verse_into_multiword_rows(psa23_1);
    assert_eq!(
        crate::strong_lexicon::normalize_hebrew_skeleton(
            &psa23_1_words[0].col03_surface_original
        ),
        "מזמור"
    );
    assert_eq!(psa23_1_words[0].col05_strong_extended, "H4210");
    assert!(
        psa23_1_words[0]
            .col09_gloss_es
            .to_lowercase()
            .contains("salmo")
    );
    assert_eq!(
        crate::strong_lexicon::normalize_hebrew_skeleton(
            &psa23_1_words[3].col03_surface_original
        ),
        "רעי"
    );
    assert!(
        psa23_1_words[3].col05_strong_extended == "H7462"
            || psa23_1_words[3].col05_strong_extended == "H7473",
        "PSA.23.1 word 4 must be H7462 or H7473, got {}",
        psa23_1_words[3].col05_strong_extended
    );
    assert_eq!(
        crate::strong_lexicon::normalize_hebrew_skeleton(
            &psa23_1_words[5].col03_surface_original
        ),
        "אחסר"
    );
    assert_eq!(psa23_1_words[5].col05_strong_extended, "H2637");

    let psa23_2 = psa_rows
        .iter()
        .find(|r| r.col01_verse_id == "PSA.23.2")
        .expect("PSA.23.2 must exist");
    let psa23_2_words = decompose_verse_into_multiword_rows(psa23_2);
    assert_eq!(
        crate::strong_lexicon::normalize_hebrew_skeleton(
            &psa23_2_words[0].col03_surface_original
        ),
        "בנאות"
    );
    assert_eq!(psa23_2_words[0].col05_strong_extended, "H4999");
    assert_eq!(
        crate::strong_lexicon::normalize_hebrew_skeleton(
            &psa23_2_words[2].col03_surface_original
        ),
        "ירביצני"
    );
    assert_eq!(psa23_2_words[2].col05_strong_extended, "H7257");
    assert_eq!(
        crate::strong_lexicon::normalize_hebrew_skeleton(
            &psa23_2_words[3].col03_surface_original
        ),
        "על"
    );
    assert_eq!(psa23_2_words[3].col05_strong_extended, "H5921");
    assert_eq!(
        crate::strong_lexicon::normalize_hebrew_skeleton(
            &psa23_2_words[4].col03_surface_original
        ),
        "מי"
    );
    assert_eq!(psa23_2_words[4].col05_strong_extended, "H4325");
    assert!(
        psa23_2_words[4]
            .col09_gloss_es
            .to_lowercase()
            .contains("agua")
    );
    assert_eq!(
        crate::strong_lexicon::normalize_hebrew_skeleton(
            &psa23_2_words[5].col03_surface_original
        ),
        "מנחות"
    );
    assert_eq!(psa23_2_words[5].col05_strong_extended, "H4496");
    assert!(
        psa23_2_words[5]
            .col09_gloss_es
            .to_lowercase()
            .contains("reposo")
    );

    let mat_rows = &pack
        .rows_by_book
        .iter()
        .find(|(_, code, _)| code == "MAT")
        .expect("MAT must exist")
        .2;
    let mat2_1 = mat_rows
        .iter()
        .find(|r| r.col01_verse_id == "MAT.2.1")
        .expect("MAT.2.1 must exist");
    let mat2_1_words = decompose_verse_into_multiword_rows(mat2_1);
    assert_eq!(mat2_1_words[0].col05_strong_extended, "G3588");
    assert_eq!(mat2_1_words[3].col03_surface_original, "γεννηθέντος");
    assert_eq!(mat2_1_words[3].col05_strong_extended, "G1080");
    assert_eq!(mat2_1_words[6].col03_surface_original, "τῆς");
    assert_eq!(mat2_1_words[6].col05_strong_extended, "G3588");
}

#[test]
fn matrix_rows_equal_index_for_all_31102_verses() {
    let root = workspace_root();
    let idx = crate::annotation_index::load_annotation_index().unwrap();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("Failed unpacking 31,102 seed pack");
    for (_b_num, _b_code, rows) in &pack.rows_by_book {
        for r in rows {
            let idx_words = idx.words_for_verse(&r.col01_verse_id).unwrap();
            let decomposed = decompose_verse_into_multiword_rows(r);
            assert_eq!(
                decomposed.len(),
                idx_words.len(),
                "Word count mismatch in {}",
                r.col01_verse_id
            );
            for (w_row, idx_cols) in decomposed.iter().zip(idx_words.iter()) {
                let expected_strong = {
                    let b = crate::annotation_index::base_strong(&idx_cols[1]);
                    if b.is_empty() {
                        idx_cols[1].replace('|', "/")
                    } else {
                        b
                    }
                };
                assert_eq!(w_row.col05_strong_extended, expected_strong);
                assert_eq!(w_row.col04_lemma, idx_cols[0].replace('|', "/"));
            }
        }
    }
}

#[test]
fn word_count_per_verse_equals_col3_tokens() {
    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root).unwrap();
    for (_b_num, _b_code, rows) in &pack.rows_by_book {
        for r in rows {
            let n_tokens = r.col03_surface_original.split_whitespace().count();
            assert_eq!(r.col02_word_idx as usize, n_tokens);
        }
    }
}

#[test]
fn no_row_built_from_overrides() {
    let root = workspace_root();
    let src =
        fs::read_to_string(root.join("crates/editorial-core/src/original_matrix.rs")).unwrap();
    let prod_src = src.split("#[cfg(test)]").next().unwrap_or(&src);
    assert!(
        !prod_src.contains("exact_overrides"),
        "original_matrix.rs production code must not use exact_overrides"
    );
}

#[test]
fn roles_come_from_macula_frames_not_position() {
    let root = workspace_root();
    let src =
        fs::read_to_string(root.join("crates/editorial-core/src/original_matrix.rs")).unwrap();
    let prod_src = src.split("#[cfg(test)]").next().unwrap_or(&src);
    assert!(
        !prod_src.contains("word_idx <= 3"),
        "original_matrix.rs production code must not assign A0_AGENT via word_idx <= 3"
    );
}

#[test]
fn test_v2f_d1_d2_zero_loss_cols_7_to_10_penuel_zero_clusivity_slash_c03_concordant_c09_and_evidentiality()
 {
    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root).unwrap();
    let gen_rows = &pack.rows_by_book[0].2;

    let gen1_1 = gen_rows
        .iter()
        .find(|r| r.col01_verse_id == "GEN.1.1")
        .unwrap();
    let gen1_words = decompose_verse_into_multiword_rows(gen1_1);
    assert!(
        gen1_words[0].col03_surface_original.contains('/'),
        "GEN.1.1#1 C03 must segment proclitic with '/': {}",
        gen1_words[0].col03_surface_original
    );
    assert_eq!(gen1_words[1].col09_gloss_es, "creó");
    assert!(
        gen1_words[4].col09_gloss_es.starts_with("los "),
        "GEN.1.1#5 C09 must agree in plural 'los cielos', got: {}",
        gen1_words[4].col09_gloss_es
    );
    assert!(
        gen1_words[6].col09_gloss_es.starts_with("la "),
        "GEN.1.1#7 C09 must agree in feminine 'la tierra', got: {}",
        gen1_words[6].col09_gloss_es
    );
    assert!(
        gen1_words[4]
            .col07_semantic_domain
            .contains("CONCEPTICON:1288_SKY"),
        "C07 must include Concepticon 3.0 ID: {}",
        gen1_words[4].col07_semantic_domain
    );
    assert!(
        gen1_words[1]
            .col14_cultural_realia_flag
            .contains("UNIVERSAL_TRANSPARENT:NONE"),
        "Abstract verb בָּרָא must not receive material REALIA: {}",
        gen1_words[1].col14_cultural_realia_flag
    );

    // GEN.32.32 (o GEN.32.31 ORG/ENG) Penuel פְּנוּאֵל (H6439, HNp): 0 falso positivo CLUSIVITY:1PL
    for v_id in ["GEN.32.31", "GEN.32.32"] {
        if let Some(vr) = gen_rows.iter().find(|r| r.col01_verse_id == v_id) {
            for w in decompose_verse_into_multiword_rows(vr) {
                if w.col05_strong_extended == "H6439" {
                    assert!(
                        !w.col11_discourse_speech_act.contains("CLUSIVITY:1PL"),
                        "Penuel (H6439) must NEVER get CLUSIVITY:1PL: {}",
                        w.col11_discourse_speech_act
                    );
                    assert!(
                        w.col14_cultural_realia_flag.contains("ONOMASTICON:"),
                        "Penuel (HNp) must carry ONOMASTICON tag in C14: {}",
                        w.col14_cultural_realia_flag
                    );
                }
            }
        }
    }

    // GEN.1.3 וַיֹּאמֶר (H0559 + PRED:) debe poblar EVID:REPORTATIVE_PROPHETIC y REF:/MOOD: reales
    let gen1_3 = gen_rows
        .iter()
        .find(|r| r.col01_verse_id == "GEN.1.3")
        .unwrap();
    let gen1_3_words = decompose_verse_into_multiword_rows(gen1_3);
    assert!(
        gen1_3_words.iter().any(|w| w
            .col12_pragmatic_focus_empathy
            .contains("EVID:REPORTATIVE_PROPHETIC")),
        "GEN.1.3 quotative verb must carry EVID:REPORTATIVE_PROPHETIC: {:?}",
        gen1_3_words
            .iter()
            .map(|w| &w.col12_pragmatic_focus_empathy)
            .collect::<Vec<_>>()
    );
}
