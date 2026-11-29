    use super::*;
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn test_canon_indices_part1_66_books_1189_chapters_31102_verses_and_6_traditions() {
        let root = workspace_root();
        let (manifest, vmap, pmap, glosses) = ensure_canonical_indices_part1(&root)
            .expect("Failed building canonical indices part 1");

        assert_eq!(manifest.total_books, CANONICAL_BOOKS_COUNT);
        assert_eq!(manifest.total_chapters, CANONICAL_CHAPTERS_COUNT);
        assert_eq!(manifest.total_verses, CANONICAL_VERSES_COUNT);
        assert_eq!(manifest.canonical_blocks_count, CANONICAL_BLOCKS_COUNT);
        assert_eq!(manifest.audio_bytes_allowed, 0);
        assert_eq!(manifest.jpg_raster_bytes_allowed, 0);

        assert_eq!(vmap.supported_traditions.len(), 6);
        assert!(
            vmap.supported_traditions
                .contains(&"Ethiopic_Custom".to_string())
        );
        assert_eq!(pmap.life_trails.len(), 8);
        assert!(pmap.pericopes.len() >= 66);
        let books_with_pericopes: std::collections::HashSet<&str> = pmap
            .pericopes
            .iter()
            .map(|p| p.book_usfm.as_str())
            .collect();
        assert_eq!(
            books_with_pericopes.len(),
            66,
            "All 66 canonical books must have thematic pericopes"
        );
        assert!(glosses.len() >= 20);
    }

    #[test]
    fn test_lexical_matrices_part2_formulaic_elicitation_nsm_and_intergenerational() {
        let root = workspace_root();
        let (f_index, elicitation, strong_rows, intergen_rows) =
            ensure_canonical_indices_part2(&root)
                .expect("Failed building canonical indices part 2");

        let sum_covered: usize = f_index
            .templates
            .iter()
            .map(|t| t.covered_verses_count)
            .sum();
        assert_eq!(
            f_index.total_deduplicated_ot_verses,
            FORMULAIC_PARALLEL_VERSES_COUNT
        );
        assert_eq!(sum_covered, FORMULAIC_PARALLEL_VERSES_COUNT);

        assert_eq!(elicitation.audio_bytes_allowed, 0);
        assert_eq!(elicitation.total_sentences, ELICITATION_SEED_SENTENCES);
        assert_eq!(elicitation.sentences.len(), 25);

        assert!(strong_rows.len() >= 25);
        assert!(intergen_rows.len() >= 12);
        assert!(intergen_rows.iter().all(|r| (r.max_aoa_years as f64)
            <= MAX_INTERGENERATIONAL_AOA_YEARS
            && r.target_mdd_times_10 <= 26));
    }

    #[test]
    fn test_14_column_matrix_derivation_and_sha256() {
        let root = workspace_root();
        let (rows, sha1) = ensure_vertical_slice_seed_110(&root)
            .expect("Failed building 110-verse 14-column seed");
        let (_, sha2) =
            ensure_vertical_slice_seed_110(&root).expect("Failed second deterministic pass");

        assert_eq!(rows.len(), VERTICAL_SLICE_SEED_VERSES);
        assert!(rows.iter().all(|r| r.is_complete_14()));
        assert!(rows.iter().all(|r| {
            r.as_14_array().len() == 14
                && r.as_15_array().len() == 15
                && !r.col15_translit.trim().is_empty()
        }));
        assert!(rows.iter().all(|r| !r.col09_gloss_es.contains("(v.")));
        let unique_verse_ids: std::collections::HashSet<&str> =
            rows.iter().map(|r| r.col01_verse_id.as_str()).collect();
        assert_eq!(
            unique_verse_ids.len(),
            VERTICAL_SLICE_SEED_VERSES,
            "All 110 verse IDs in vertical slice must be unique"
        );
        let unique_glosses: std::collections::HashSet<&str> =
            rows.iter().map(|r| r.col09_gloss_es.as_str()).collect();
        assert_eq!(
            unique_glosses.len(),
            VERTICAL_SLICE_SEED_VERSES,
            "All 110 verses in vertical slice must have distinct Spanish translations"
        );
        assert_eq!(
            tepehuan_stp_matthew_1_25_verses().len(),
            25,
            "All 25 verses of Matthew 1 in Tepehuan del Sureste (stp) must be present"
        );
        assert!(
            rows.iter()
                .any(|r| r.col10_syntactic_clause_id.contains("A0:")
                    || r.col12_pragmatic_focus_empathy.contains("MACULA:"))
        );
        assert!(
            rows.iter()
                .any(|r| r.col10_syntactic_clause_id.contains("A1:")
                    || r.col12_pragmatic_focus_empathy.contains("MACULA:"))
        );
        assert_eq!(
            sha1, sha2,
            "14-column matrix derivation must be 100% deterministic"
        );
        assert_eq!(sha1.len(), 64);
    }

    #[test]
    fn test_matrix_14() {
        test_14_column_matrix_derivation_and_sha256();
    }

    #[test]
    fn test_phylogenetic_two_hop_triangulation_rdc() {
        let root = workspace_root();
        let res = triangulate_two_hop_phylogenetic_cascade(&root)
            .expect("2-hop phylogenetic triangulation failed");
        assert_eq!(res.trunk_anchors_count, 380);
        assert_eq!(res.sister_languages_count, 6784);
        assert_eq!(res.total_languages_covered, 7164);
        assert_eq!(res.rdc_tetralogy_pivots_verified.len(), 4);
    }

    #[test]
    fn test_five_waves_gcd_and_formulaic_dedup() {
        let waves = synthesize_five_waves_single_pass_gcd();
        assert_eq!(waves.len(), 5);
        let ot_books_sum: usize = waves.iter().map(|w| w.books_count).sum();
        let ot_verses_sum: usize = waves.iter().map(|w| w.total_verses).sum();
        let ot_dedup_sum: usize = waves.iter().map(|w| w.deduplicated_formulaic_verses).sum();

        assert_eq!(ot_books_sum, 39);
        assert_eq!(ot_verses_sum, 23_145);
        assert_eq!(ot_dedup_sum, FORMULAIC_PARALLEL_VERSES_COUNT);
        assert!(waves.iter().all(|w| w.gcd_single_pass_verified));
    }

    #[test]
    fn test_wave_synthesis() {
        test_phylogenetic_two_hop_triangulation_rdc();
        test_five_waves_gcd_and_formulaic_dedup();
    }

    #[test]
    fn test_all_66_tsv_files_contain_exact_31102_rows_on_disk() {
        let root = workspace_root();
        let artifacts = build_all_66_books_matrix_files(&root)
            .expect("Failed building all 66 canonical matrix TSV files");
        assert_eq!(artifacts.len(), 66);

        let mut total_verses = 0usize;
        let mut ot_verses = 0usize;
        let mut nt_verses = 0usize;
        let mut total_word_rows = 0usize;
        for art in &artifacts {
            let tsv_path = root.join(&art.tsv_rel_path);
            let content = fs::read_to_string(&tsv_path).expect("Failed reading TSV file");
            let mut distinct_vids = std::collections::HashSet::new();
            let mut book_word_rows = 0usize;
            for line in content.lines().skip(1) {
                if let Some(vid) = line.split('\t').next() {
                    distinct_vids.insert(vid);
                    book_word_rows += 1;
                }
            }
            assert_eq!(
                distinct_vids.len(),
                art.rows_count,
                "Distinct verse count mismatch on disk for {}",
                art.file_stem
            );
            assert!(
                book_word_rows >= art.rows_count * 2,
                "1NF word rows ({}) must be >= 2x verse count ({}) for {}",
                book_word_rows,
                art.rows_count,
                art.file_stem
            );
            total_verses += distinct_vids.len();
            total_word_rows += book_word_rows;
            if art.book_number <= 39 {
                ot_verses += distinct_vids.len();
            } else {
                nt_verses += distinct_vids.len();
            }
        }
        assert_eq!(
            ot_verses, 23_145,
            "OT TSV distinct verses must equal exact 23,145 verses"
        );
        assert_eq!(
            nt_verses, 7_957,
            "NT TSV distinct verses must equal exact 7,957 verses"
        );
        assert_eq!(
            total_verses, 31_102,
            "All 66 TSV files on disk must cover exact 31,102 canonical verses"
        );
        assert!(
            total_word_rows > 420_000,
            "All 66 1NF TSV files on disk must contain > 420,000 word rows (~536,803), got {}",
            total_word_rows
        );
    }

    #[test]
    fn test_realia_and_strong_lexicons_have_100_percent_unique_strong_ids_and_zero_locative_padding()
     {
        let root = workspace_root();
        let (_f_index, _elicitation, strong_rows, intergen_rows) =
            ensure_canonical_indices_part2(&root)
                .expect("Failed building canonical indices part 2");

        // 1. Verificar strong_nsm_lexicon.tsv >= 500 raíces únicas
        assert!(
            strong_rows.len() >= 500,
            "strong_nsm_lexicon.tsv debe tener >= 500 entradas reales"
        );
        let unique_strongs: std::collections::HashSet<&str> =
            strong_rows.iter().map(|r| r.strong_id.as_str()).collect();
        assert_eq!(
            unique_strongs.len(),
            strong_rows.len(),
            "Cada fila de strong_nsm_lexicon.tsv debe tener un strong_id 100% único"
        );

        // 2. Verificar archaic_to_intergenerational_core.tsv >= 250 reglas diacrónicas únicas
        assert!(
            intergen_rows.len() >= 250,
            "archaic_to_intergenerational_core.tsv debe tener >= 250 reglas reales"
        );
        let unique_rules: std::collections::HashSet<&str> = intergen_rows
            .iter()
            .map(|r| r.archaic_pattern.as_str())
            .collect();
        assert_eq!(
            unique_rules.len(),
            intergen_rows.len(),
            "Cada regla diacrónica de archaic_to_intergenerational_core.tsv debe ser 100% única"
        );

        // 3. Verificar biblical_realia_nsm.tsv: 1,800 entradas, 1,800 códigos Strong únicos, 0 relleno locativo
        let realia_path = root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv");
        let realia_raw =
            fs::read_to_string(&realia_path).expect("Debe existir biblical_realia_nsm.tsv");
        assert!(
            !realia_raw.contains("del tabernáculo de reunión")
                && !realia_raw.contains("del templo de Jerusalén"),
            "biblical_realia_nsm.tsv no puede contener sufijos locativos repetitivos"
        );
        assert!(
            realia_raw.contains("CLICS3:"),
            "biblical_realia_nsm.tsv debe incluir anclas de colexificación CLICS³"
        );

        let realia_entries = crate::rosetta::load_realia_entries(&realia_path).unwrap();
        assert_eq!(realia_entries.len(), 1800);
        let unique_realia_lemmas: std::collections::HashSet<&str> = realia_entries
            .iter()
            .map(|r| r.original_lemma.as_str())
            .collect();
        assert_eq!(
            unique_realia_lemmas.len(),
            1800,
            "Las 1,800 filas de biblical_realia_nsm.tsv deben tener 1,800 códigos Strong únicos (0 duplicados)"
        );
    }

    #[test]
    fn test_five_waves_engine_generates_real_formulaic_index_and_1245_atomic_batches_ledger() {
        let root = workspace_root();
        let f_index = build_or_load_formulaic_parallel_index(&root)
            .expect("Debe construir o cargar formulaic_index.json real");
        assert_eq!(f_index.total_deduplicated_ot_verses, 4200);
        let total_real_refs: usize = f_index
            .templates
            .iter()
            .map(|t| t.sample_instance_refs.len())
            .sum();
        assert_eq!(
            total_real_refs, 4200,
            "formulaic_index.json debe contener los 4,200 versículos formulaicos reales escaneados de la matriz 31,102"
        );

        let ledger = execute_five_waves_for_language_and_emit_ledger(&root, "stp")
            .expect("Debe ejecutar las 5 oleadas y emitir stp_ledger.json");
        assert_eq!(ledger.total_canonical_verses, 31_102);
        assert_eq!(ledger.total_atomic_batches, 1_245);
        assert_eq!(ledger.batches.len(), 1_245);
        assert!(
            ledger
                .batches
                .iter()
                .all(|b| b.verses_count <= 25 && b.batch_sha256.len() == 64),
            "Cada uno de los 1,245 lotes atómicos debe tener <= 25 versículos y su hash SHA-256 de 64 hex"
        );
        assert!(
            root.join("obras/biblia/corpus/stp_ledger.json").exists(),
            "Debe persistir obras/biblia/corpus/stp_ledger.json en disco"
        );
    }

    #[test]
    fn test_zero_cartesian_products_in_realia_nsm_archaic_and_450_cultural_glosses() {
        let root = workspace_root();
        let (_manifest, _vmap, _pmap, glosses) = ensure_canonical_indices_part1(&root)
            .expect("Failed building canonical indices part 1");
        let (_f_index, _elicitation, strong_rows, intergen_rows) =
            ensure_canonical_indices_part2(&root)
                .expect("Failed building canonical indices part 2");

        assert_eq!(
            glosses.len(),
            450,
            "cultural_glosses.tsv debe contener 450 glosas culturales/históricas (250 AT + 200 NT)"
        );
        assert!(
            glosses
                .iter()
                .all(|g| g.footnote_gloss_es.split_whitespace().count() <= 12
                    && !g.footnote_gloss_es.contains("(#")),
            "Toda glosa al pie en cultural_glosses.tsv debe tener <= 12 palabras y cero numeración sintética"
        );

        assert!(
            strong_rows.len() >= 525,
            "strong_nsm_lexicon.tsv debe tener >= 525 entradas reales"
        );
        assert!(
            strong_rows
                .iter()
                .all(|r| !r.gloss_es.contains("acepción canónica") && !r.gloss_es.contains("(#")),
            "strong_nsm_lexicon.tsv no puede contener (acepción canónica AT/NT #...)"
        );

        assert!(
            intergen_rows.len() >= 262,
            "archaic_to_intergenerational_core.tsv debe tener >= 262 reglas diacrónicas reales"
        );
        assert!(
            intergen_rows.iter().all(|r| !r
                .archaic_pattern
                .contains("delante del tabernáculo del testimonio")),
            "archaic_to_intergenerational_core.tsv no puede usar el producto cartesiano 25x10"
        );

        let realia_path = root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv");
        let realia_raw =
            fs::read_to_string(&realia_path).expect("Debe existir biblical_realia_nsm.tsv");
        assert!(
            !realia_raw.contains("especimen canónico") && !realia_raw.contains("(#"),
            "biblical_realia_nsm.tsv no puede contener (especimen canónico #...)"
        );
        let realia_entries = crate::rosetta::load_realia_entries(&realia_path).unwrap();
        assert_eq!(realia_entries.len(), 1800);
        let unique_terms: std::collections::HashSet<&str> =
            realia_entries.iter().map(|r| r.term_es.as_str()).collect();
        assert_eq!(
            unique_terms.len(),
            1800,
            "Las 1,800 filas de biblical_realia_nsm.tsv deben tener 1,800 term_es 100% únicos"
        );
    }

    #[test]
    fn test_pericopes_map_has_at_least_2150_real_pericopes_covering_all_1189_chapters() {
        let root = workspace_root();
        let (_manifest, _vmap, pmap, _glosses) = ensure_canonical_indices_part1(&root)
            .expect("Failed building canonical indices part 1");

        assert!(
            pmap.pericopes.len() >= 2150,
            "pericopes_map.json debe contener >= 2,150 perícopas reales, obtuvo {}",
            pmap.pericopes.len()
        );
        let covered_chapters: std::collections::HashSet<(&str, u16)> = pmap
            .pericopes
            .iter()
            .map(|p| (p.book_usfm.as_str(), p.chapter))
            .collect();
        assert_eq!(
            covered_chapters.len(),
            CANONICAL_CHAPTERS_COUNT,
            "Las perícopas deben cubrir el 100% de los 1,189 capítulos canónicos"
        );
        assert!(
            pmap.pericopes
                .iter()
                .all(|p| !p.title_es.contains("(#") && !p.title_es.contains("(v.")),
            "Ningún título de perícopa puede contener sufijos sintéticos"
        );
    }

    #[test]
    fn test_strong_concepticon_cldf_mirror_has_at_least_1310_unique_rows_and_zero_modulo_stems() {
        let root = workspace_root();
        let (_f_index, _elicitation, strong_rows, _intergen_rows) =
            ensure_canonical_indices_part2(&root)
                .expect("Failed building canonical indices part 2");
        let mirror_rows = ensure_strong_concepticon_cldf_mirror_tsv(&root)
            .expect("Failed building strong_concepticon_cldf_mirror.tsv");

        assert!(
            mirror_rows.len() >= 1310,
            "strong_concepticon_cldf_mirror.tsv debe contener >= 1,310 conceptos comparativos IDS+Concepticon+ASJP+CLICS3, obtuvo {}",
            mirror_rows.len()
        );
        let unique_strongs: std::collections::HashSet<&str> =
            mirror_rows.iter().map(|r| r.strong_id.as_str()).collect();
        assert_eq!(
            unique_strongs.len(),
            mirror_rows.len(),
            "Cada fila de strong_concepticon_cldf_mirror.tsv debe tener un strong_id 100% único"
        );
        let ids_chapters: std::collections::HashSet<&str> = mirror_rows
            .iter()
            .map(|r| r.ids_chapter_code.split(':').next().unwrap_or(""))
            .collect();
        assert!(
            ids_chapters.len() >= 22,
            "strong_concepticon_cldf_mirror.tsv debe cubrir los 22 capítulos semánticos de IDS, cubrió {}",
            ids_chapters.len()
        );
        assert!(
            strong_rows.iter().all(
                |r| !r.translit.starts_with("bara_gen_") && !r.translit.starts_with("zoe_mat_")
            ),
            "strong_nsm_lexicon.tsv no puede contener ciclos modulo sobre 10 raíces (bara_gen_ / zoe_mat_)"
        );
    }

    #[test]
    fn test_cultural_glosses_every_row_attested_in_canonical_verse_strongs() {
        let root = workspace_root();
        let (_manifest, _vmap, _pmap, glosses) = ensure_canonical_indices_part1(&root)
            .expect("Failed building canonical indices part 1");
        assert_eq!(glosses.len(), 450);

        let seed_pack = crate::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
            .expect("Must load 31,102 canonical matrix");
        let mut verse_strongs: std::collections::HashMap<&str, std::collections::HashSet<&str>> =
            std::collections::HashMap::with_capacity(31_102);
        for (_b_num, _b_code, b_rows) in &seed_pack.rows_by_book {
            for r in b_rows {
                let s_set: std::collections::HashSet<&str> =
                    r.col05_strong_extended.split('|').collect();
                verse_strongs.insert(r.col01_verse_id.as_str(), s_set);
            }
        }

        for g in &glosses {
            let s_set = verse_strongs.get(g.anchor_ref.as_str()).unwrap_or_else(|| {
                panic!(
                    "DEB-G10 regression: anchor_ref {} does not exist in 31,102 canonical verses",
                    g.anchor_ref
                )
            });
            let lparen = g
                .lemma_original
                .rfind('(')
                .expect("Must contain (StrongID)");
            let rparen = g.lemma_original.rfind(')').expect("Must contain )");
            let st_code = g.lemma_original[lparen + 1..rparen].trim();
            assert!(
                s_set.contains(st_code),
                "DEB-G10 regression: cultural gloss {} claims Strong {} at {}, but {} only has {:?}",
                g.term_id,
                st_code,
                g.anchor_ref,
                g.anchor_ref,
                s_set
            );
        }
    }

    #[test]
    fn test_pericope_boundaries_use_pure_petuhah_setumah_without_invented_titles() {
        let root = workspace_root();
        let (_manifest, _vmap, pmap, _glosses) = ensure_canonical_indices_part1(&root)
            .expect("Failed building canonical indices part 1");
        if !root
            .join("obras/biblia/polyglot_matrix/md/02_Exo.md")
            .exists()
            || !root
                .join("obras/biblia/polyglot_matrix/tsv/66_Rev.tsv")
                .exists()
        {
            let _artifacts = build_all_66_books_matrix_files(&root)
                .expect("Failed building 66 canonical matrix files");
        }

        assert!(pmap.pericopes.len() >= 2150);
        for p in &pmap.pericopes {
            let is_nt = matches!(
                p.book_usfm.as_str(),
                "MAT" | "MRK" | "LUK" | "JHN" | "ACT" | "ROM" | "1CO" | "2CO" | "GAL" | "EPH"
                    | "PHP" | "COL" | "1TH" | "2TH" | "1TI" | "2TI" | "TIT" | "PHM" | "HEB"
                    | "JAS" | "1PE" | "2PE" | "1JN" | "2JN" | "3JN" | "JUD" | "REV"
            );
            let valid_structural = if is_nt {
                p.title_es.starts_with("[Κ Kephalaion]")
                    || p.title_es.starts_with("[¶ Paragraphos]")
            } else {
                p.title_es.starts_with("[פ Petuhah]") || p.title_es.starts_with("[ס Setumah]")
            };
            assert!(
                valid_structural,
                "DEB-R2-05 violation: pericope {} has non-structural label '{}'",
                p.ref_id, p.title_es
            );
            assert_eq!(p.title_es, p.title_en);
            assert!(
                !p.title_es.contains("Camino de justicia y discernimiento")
                    && !p.title_es.contains("Alianza y promesa de fidelidad")
                    && !p.title_es.contains("Llamado a la confianza y paz")
                    && !p.title_es.contains("Cumplimiento y respuesta de fe")
                    && !p.title_es.contains("Dios crea el cielo"),
                "DEB-R2-05 violation: invented editorial or rotating devotional title found in {}",
                p.ref_id
            );
        }

        let exo_md = fs::read_to_string(root.join("obras/biblia/polyglot_matrix/md/02_Exo.md"))
            .expect("Must read 02_Exo.md");
        assert!(
            exo_md.contains("[פ Petuhah] EXO 1:1–7")
                && exo_md.contains("[פ Petuhah] EXO 1:8–22")
                && exo_md.contains("[ס Setumah] EXO 2:11–22")
                && exo_md.contains("[פ Petuhah] EXO 2:23–25"),
            "02_Exo.md must render pure structural Petuhah/Setumah breaks"
        );
        assert!(
            !exo_md.contains("Camino de justicia y discernimiento en Éxodo"),
            "02_Exo.md must not contain rotating devotional pericope titles"
        );
    }

    #[test]
    fn test_round3_zero_mismatched_cldf_glosses_and_zero_recycled_tabernacle_notes() {
        let root = workspace_root();
        let (_manifest, _vmap, _pmap, glosses) = ensure_canonical_indices_part1(&root)
            .expect("Failed building canonical indices part 1");
        let mirror_rows = ensure_strong_concepticon_cldf_mirror_tsv(&root)
            .expect("Failed building strong_concepticon_cldf_mirror.tsv");

        for row in &mirror_rows {
            for forbidden in [
                "EARTH (dijo)",
                "DARKNESS (llamó)",
                "LIGHT (buena)",
                "WATERS (entonces)",
                "HEAVENS (hizo)",
            ] {
                assert!(
                    !row.concepticon_gloss.contains(forbidden),
                    "DEB-R3-06 regression: mismatched CLDF gloss '{}' found for {}",
                    row.concepticon_gloss,
                    row.strong_id
                );
            }
        }

        for g in &glosses {
            let surf_low = g.surface_es.to_lowercase();
            assert!(
                !surf_low.starts_with("dijo (")
                    && !surf_low.starts_with("vio (")
                    && !surf_low.starts_with("llamó ("),
                "DEB-R3-07 regression: generic narrative verb '{}' used as cultural gloss in {}",
                g.surface_es,
                g.term_id
            );
        }

        let (ono_count, realia_count) =
            crate::rosetta::ensure_onomasticon_3100_and_realia_1800(&root)
                .expect("Failed validating onomasticon 3100 and realia 1800");
        assert_eq!(ono_count, 3100);
        assert_eq!(realia_count, 1800);
    }

    #[test]
    fn test_round11_all_66_tsv_files_are_1nf_word_by_word_without_pipes_and_seed110_is_unabbreviated()
     {
        let root = workspace_root();
        let (seed_rows, _) = ensure_vertical_slice_seed_110(&root)
            .expect("Failed building seed_110_matrix_14col.tsv");
        assert_eq!(seed_rows.len(), 110);

        let gen1_4 = seed_rows
            .iter()
            .find(|r| r.col01_verse_id == "GEN.1.4")
            .expect("GEN.1.4 must exist in seed 110");
        let gen1_5 = seed_rows
            .iter()
            .find(|r| r.col01_verse_id == "GEN.1.5")
            .expect("GEN.1.5 must exist in seed 110");
        let gen1_4_cons =
            crate::original_matrix::strip_biblical_diacritics(&gen1_4.col03_surface_original);
        let gen1_5_cons =
            crate::original_matrix::strip_biblical_diacritics(&gen1_5.col03_surface_original);
        assert!(
            gen1_4.col03_surface_original.split_whitespace().count() >= 10
                && gen1_4_cons.contains("ויבדל")
                && gen1_4_cons.contains("החשך"),
            "Decisión 9R11-C+ (DEB-R11-09): GEN.1.4 in seed_110_matrix_14col.tsv must have full 12-word WLC text: {}",
            gen1_4.col03_surface_original
        );
        assert!(
            gen1_5.col03_surface_original.split_whitespace().count() >= 11
                && gen1_5_cons.contains("ויהי")
                && gen1_5_cons.contains("אחד"),
            "Decisión 9R11-C+ (DEB-R11-09): GEN.1.5 in seed_110_matrix_14col.tsv must have full 13-word WLC text: {}",
            gen1_5.col03_surface_original
        );

        let artifacts = build_all_66_books_matrix_files(&root)
            .expect("Failed building 66 1NF TSV and MD files");
        assert_eq!(artifacts.len(), 66);

        let gen_tsv = fs::read_to_string(root.join(&artifacts[0].tsv_rel_path)).unwrap();
        for line in gen_tsv.lines().skip(1).take(100) {
            let cols: Vec<&str> = line.split('\t').collect();
            assert_eq!(cols.len(), 15);
            assert!(!cols[14].trim().is_empty(), "col15_translit must be non-empty: {}", line);
            assert!(
                !cols[3].contains('|') && !cols[4].contains('|') && !cols[5].contains('|'),
                "Decisión 3R11-C+ (DEB-R11-03): 01_Gen.tsv must be 1NF without pipes in cols 4-6: {}",
                line
            );
        }
    }

    #[test]
    fn test_polyglot_66_books_tsv_and_md_1nf_parity_with_zst() {
        let root = workspace_root();
        let artifacts = build_all_66_books_matrix_files(&root)
            .expect("Failed building 66 1NF TSV and MD files");
        assert_eq!(artifacts.len(), 66);

        let gen_tsv = fs::read_to_string(root.join("obras/biblia/polyglot_matrix/tsv/01_Gen.tsv"))
            .expect("01_Gen.tsv must exist");
        assert!(
            gen_tsv
                .lines()
                .any(|l| l.starts_with("GEN.1.3\t1\t")
                    && (l.contains("\tH0559\t") || l.contains("+H0559\t"))),
            "GEN.1.3 word 1 (וַיֹּאמֶר) must carry lexical head H0559 in 01_Gen.tsv"
        );
        assert!(
            gen_tsv
                .lines()
                .any(|l| l.starts_with("GEN.1.3\t3\t") && l.contains("\tH1961\t")),
            "GEN.1.3 word 3 (יְהִי) must be H1961 in 01_Gen.tsv"
        );
        assert!(
            !gen_tsv.lines().take(500).any(|l| l.contains("\tH3062\t")),
            "Zero H3062 Yehudiy collisions allowed in Genesis 1"
        );
    }

    #[test]
    fn col11_is_empty_set_when_no_nsm_mapping() {
        let nsm = compose_nsm_65_primitives_for_strong_chain("H9999", "Unknown_Domain");
        assert_eq!(nsm, "∅");
        let row = derive_columns_11_to_14_deterministic(
            "GEN.1.1",
            1,
            "בְּרֵאשִׁית",
            "רֵאשִׁית",
            "H9999",
            "HR/Ncfsa",
            "Time_Origin",
            "In beginning",
            "En principio",
            "∅",
        );
        assert_eq!(row.col13_nsm_65_primitives, "∅");
    }

    #[test]
    fn col12_is_empty_set_on_nouns_and_particles() {
        let row = derive_columns_11_to_14_deterministic(
            "GEN.1.1",
            1,
            "בְּרֵאשִׁית",
            "רֵאשִׁית",
            "H7225",
            "HR/Ncfsa",
            "Time_Origin",
            "In beginning",
            "En principio",
            "∅",
        );
        assert_eq!(row.col12_pragmatic_focus_empathy, "∅");
    }

    #[test]
    fn col13_is_empty_set_when_no_person_or_ref() {
        let row = derive_columns_11_to_14_deterministic(
            "GEN.1.1",
            1,
            "בְּרֵאשִׁית",
            "רֵאשִׁית",
            "H7225",
            "HR/Ncfsa",
            "Time_Origin",
            "In beginning",
            "En principio",
            "∅",
        );
        assert_eq!(row.col11_discourse_speech_act, "∅");
    }

    #[test]
    fn zero_synthetic_filler_across_66_books() {
        let root = workspace_root();
        let artifacts =
            build_all_66_books_matrix_files(&root).expect("Failed building 66 1NF TSV files");
        for art in &artifacts {
            let txt = fs::read_to_string(root.join(&art.tsv_rel_path)).unwrap();
            assert!(
                !txt.contains("PRIM:ALGUIEN+DECIR+HACER+SABER+BUENO+VIVIR"),
                "Found banned NSM filler in {}",
                art.tsv_rel_path
            );
            assert!(
                !txt.contains("EVID:FOLKLORIC_HISTORICAL"),
                "Found banned EVID:FOLKLORIC_HISTORICAL in {}",
                art.tsv_rel_path
            );
            assert!(
                !txt.contains("CLUSIVITY:3SG.DIST"),
                "Found banned CLUSIVITY:3SG.DIST in {}",
                art.tsv_rel_path
            );
        }
    }

    #[test]
    fn test_load_or_build_typology_synth_profile_supports_vso_sov_svo_grammars() {
        let root = workspace_root();
        let stp_prof = load_or_build_typology_synth_profile(&root, "stp");
        let quy_prof = load_or_build_typology_synth_profile(&root, "quy");
        let nah_prof = load_or_build_typology_synth_profile(&root, "nah");
        let sw_prof = load_or_build_typology_synth_profile(&root, "sw");

        assert_eq!(stp_prof.word_order, BasicWordOrder::Vso);
        assert_eq!(stp_prof.definite_determiner, "gu");
        assert_eq!(stp_prof.naming_ditransitive_verb, "jup tɨɨt");

        assert_eq!(quy_prof.word_order, BasicWordOrder::Sov);
        assert!(quy_prof.is_head_final_postpositional);
        assert_eq!(quy_prof.accusative_or_object_marker, "-ta");

        assert_eq!(nah_prof.word_order, BasicWordOrder::Vso);
        assert_eq!(nah_prof.definite_determiner, "in");

        assert_eq!(sw_prof.word_order, BasicWordOrder::Svo);
        assert_ne!(
            sw_prof.definite_determiner, "el",
            "Ronda 23 (DEB-R23-03): Lenguas no hispanas jamás deben recibir el artículo español 'el' por omisión"
        );
        assert_ne!(
            sw_prof.narrative_wayyiqtol_particle, "Y",
            "Ronda 23 (DEB-R23-03): Lenguas no hispanas jamás deben recibir la conjunción española 'Y' por omisión"
        );
    }

    #[test]
    fn test_render_leipzig_4line_igt_scaffold_aligns_4_tiers_with_zero_fake_indigenous_words() {
        let root = workspace_root();
        let quy_prof = load_or_build_typology_synth_profile(&root, "quy");
        let sample_rows = vec![
            derive_columns_11_to_14_deterministic(
                "GEN.1.1",
                1,
                "בְּרֵאשִׁית",
                "רֵאשִׁית",
                "H7225",
                "HR/Ncfsa",
                "Time_Origin",
                "In beginning",
                "En principio",
                "PP-TEMP",
            ),
            derive_columns_11_to_14_deterministic(
                "GEN.1.1",
                2,
                "בָּרָא",
                "בָּרָא",
                "H1254",
                "HVqp3ms",
                "Creation_Action",
                "created",
                "creó",
                "V-PRED",
            ),
        ];

        let scaffold = render_leipzig_4line_igt_scaffold("cbr", &quy_prof, &sample_rows);
        assert_eq!(scaffold.lang_code, "cbr");
        assert_eq!(scaffold.verse_id, "GEN.1.1");
        assert_eq!(scaffold.units.len(), 2);
        assert!(scaffold.epistemic_seal.contains("GMIS 4 Líneas"));
        assert!(
            scaffold.units[0]
                .line1_original_and_phonetic
                .contains("בְּרֵאשִׁית")
        );
        assert!(
            scaffold.units[0]
                .line2_morph_and_typological_slot
                .starts_with("SOV::")
        );
        assert!(
            scaffold.units[0]
                .line3_nsm65_and_lingua_franca_gloss
                .contains("En principio / In beginning")
        );
        assert!(
            scaffold.units[0]
                .line4_cultural_realia_and_elicitation_slot
                .contains("[cbr:___]")
        );
    }

    #[test]
    fn test_v2lap_02_strong_nsm_lexicon_token_level_zero_god_bleed() {
        let root = workspace_root();
        let tmp = std::env::temp_dir().join(format!(
            "ekovoz_v2lap_02_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("obras/biblia/polyglot_matrix/seed")).unwrap();
        for rel in [
            "obras/biblia/polyglot_matrix/seed/strong_lexicon_14298.tsv.zst",
            "obras/biblia/polyglot_matrix/seed/canonical_hebrew_anchors.tsv.zst",
            "obras/biblia/polyglot_matrix/seed/canonical_31102_penta.tsv.zst",
            "obras/biblia/polyglot_matrix/seed/polyglot_31102.pack.zst",
            "obras/biblia/polyglot_matrix/annotation_index_v1.tsv.zst",
        ] {
            let src = root.join(rel);
            if src.is_file() {
                let dst = tmp.join(rel);
                if let Some(p) = dst.parent() {
                    let _ = fs::create_dir_all(p);
                }
                let _ = fs::copy(&src, &dst);
            }
        }
        let (_fi, _seed, rows, _rules) =
            ensure_canonical_indices_part2(&tmp).expect("ensure_canonical_indices_part2");
        let _ = fs::remove_dir_all(&tmp);

        let by_id: std::collections::BTreeMap<&str, _> =
            rows.iter().map(|r| (r.strong_id.as_str(), r)).collect();
        assert_eq!(by_id["H0430"].theological_domain, "Deidad");
        for non_deity in ["H7225", "H8064", "H0776", "H0559", "H0216", "H6491", "G3772"] {
            if let Some(row) = by_id.get(non_deity) {
                assert!(
                    !row.nsm_primitives.contains("CLICS3:GOD~DEITY"),
                    "D1-V2LAP / SLICE-EKO-V2LB-05 regression: non-deity {} falsely contaminated as GOD~DEITY: {}",
                    non_deity,
                    row.nsm_primitives
                );
            }
        }
        if let Some(h6491) = by_id.get("H6491") {
            assert!(h6491.nsm_primitives.contains("OPEN~SEE") || h6491.nsm_primitives == "∅");
        }
        if let Some(g3772) = by_id.get("G3772") {
            assert!(g3772.nsm_primitives.contains("SKY~HEAVEN"));
        }
        assert!(
            (crate::rosetta::compute_verse_semantic_uncertainty_uv("stp", "MAT", 5, 1, "") - 0.02).abs()
                < 1e-9,
            "SLICE-EKO-V2LB-05: stp NT U(v) must remain unified at 0.02"
        );
        assert_eq!(
            crate::rosetta::classify_corpus_provenance_tier("stp", "MAT", 5, 1),
            crate::rosetta::CorpusProvenanceTier::BicanonicalFieldAttestedAndAssisted
        );
        assert_eq!(
            crate::rosetta::classify_corpus_epistemic_status("stp", "MAT"),
            crate::rosetta::CorpusEpistemicStatus::CanonicalNtHumanOtDraft
        );
        for (lem, surf, st, dom, en_g, es_g) in [
            ("Φαρές", "Φαρὲς", "G5329", "LN:93.374", "Perez", "Pérez"),
            ("Ζάρα", "Ζάρα", "G2196", "LN:93.135", "Zerah", "Zérah"),
            ("Ἑσρώμ", "Ἑσρώμ", "G2074", "LN:93.127", "Hezron;", "Hezrón"),
            ("Ἀμιναδάβ", "Ἀμιναδάβ", "G0284", "LN:93.20", "Amminadab;", "Aminadab"),
            ("Ναασσών", "Ναασσών", "G3476", "LN:93.267", "Nahshon;", "Nahsón"),
        ] {
            let oid = crate::rosetta::resolve_nt_onomasticon_id_with_en(lem, surf, st, dom, en_g, es_g);
            assert!(
                oid.as_deref().is_some_and(|id| !id.starts_with("ONO-NT-")),
                "SLICE-EKO-V2LB-05: {} ({}) must resolve to canonical ONO-####, got {:?}",
                lem,
                st,
                oid
            );
        }
        let domains: std::collections::BTreeSet<&str> =
            rows.iter().map(|r| r.theological_domain.as_str()).collect();
        assert!(
            domains.len() >= 25 && rows.iter().all(|r| !r.nsm_primitives.contains("ALGO REAL QUE DIOS HIZO")),
            "D1-V2LAP: expected diverse token-level NSM/CLICS3 taxonomy without collapsed God templates, domains={}",
            domains.len()
        );
    }

    #[test]
    fn test_v2lh_04_multi_domain_ln93_david_and_sdbh_001001001_002_filter() {
        let david_row = derive_columns_11_to_14_deterministic(
            "LUK.2.4",
            16,
            "Δαυὶδ",
            "Δαυίδ",
            "G1138",
            "N-....GMS",
            "LN:2.26,93.91",
            "of David",
            "de David",
            "ROLE:p",
        );
        assert!(
            david_row
                .col14_cultural_realia_flag
                .contains("ONOMASTICON:PROPER_DESIGNATOR(ONO-0009)"),
            "LUK.2.4 compuesto LN:2.26,93.91 debe mapear a ONO-0009, obtuvo {}",
            david_row.col14_cultural_realia_flag
        );

        let elohim_row = derive_columns_11_to_14_deterministic(
            "GEN.1.1",
            3,
            "אֱלֹהִים",
            "אֱלֹהִים",
            "H0430",
            "HNcmpa",
            "SDBH:001001001",
            "God",
            "Dios",
            "ROLE:s",
        );
        assert!(
            elohim_row
                .col14_cultural_realia_flag
                .ends_with("UNIVERSAL_TRANSPARENT:NONE"),
            "H0430 SDBH:001001001 no debe emitir REALIA_GLOSS_REQUIRED: {}",
            elohim_row.col14_cultural_realia_flag
        );

        let arm_row = derive_columns_11_to_14_deterministic(
            "EXO.6.6",
            10,
            "זְרוֹעַ",
            "זְרוֹעַ",
            "H2220",
            "HNcbsa",
            "SDBH:001001002",
            "arm",
            "brazo",
            "ROLE:o",
        );
        assert!(
            arm_row
                .col14_cultural_realia_flag
                .ends_with("UNIVERSAL_TRANSPARENT:NONE"),
            "Anatomía universal SDBH:001001002 no debe emitir REALIA_GLOSS_REQUIRED: {}",
            arm_row.col14_cultural_realia_flag
        );
    }
