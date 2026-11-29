//! @req[BIB-V2-06] Pruebas materiales de cero colisiones homográficas de prefijos inseparables hebreos
//! (`b/l/c/k/d` -> `H9003/H9005/H9002/H9004/H9009`, `0` colisiones con `H0871`/`H3807`/`H2050`, `DEB-V2-06`)
//! y distinción estricta `col11` entre narrativa 3.ª persona (`GEN.1.1`) y discurso directo (`GEN.1.3`).

use editorial_core::annotation_index::{base_strong, load_annotation_index, sanitize_proclitic_gk_strong};
use editorial_core::original_matrix::{
    decompose_verse_into_multiword_rows, ensure_and_unpack_31102_canonical_matrix_zst,
};
use editorial_core::source_annotations::{macula_morpheme_strong, MaculaHebrewMorpheme};
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .to_path_buf()
}

#[test]
fn test_hebrew_proclitics_have_zero_h0871_h3807_h2050_collisions() {
    let m_b = MaculaHebrewMorpheme {
        xml_id: "o010010110121".into(),
        class: "prep".into(),
        text: "בּ".into(),
        strongnumberx: "0871a".into(),
        lemma: "b".into(),
        gloss: "in".into(),
        english: "in".into(),
        morph: "R".into(),
        lang: "H".into(),
        ..Default::default()
    };
    assert_eq!(macula_morpheme_strong(&m_b), "H9003");
    assert_eq!(sanitize_proclitic_gk_strong("b", "H0871a", "HR/Sp3ms"), "H9003");
    assert_eq!(sanitize_proclitic_gk_strong("בְּ", "H0871a", "HC/R/Sp3ms"), "H9003");
    assert_eq!(sanitize_proclitic_gk_strong("l", "H3807a", "HR/Sp3ms"), "H9005");
    assert_eq!(sanitize_proclitic_gk_strong("לְ", "H3807a", "HR/Sp3mp"), "H9005");
    assert_eq!(sanitize_proclitic_gk_strong("c", "H2050b", "Hc"), "H9002");
    assert_eq!(sanitize_proclitic_gk_strong("וְ", "H2050b", "HC"), "H9002");

    let idx = load_annotation_index().expect("annotation_index_v1 must load");
    let mut proclitic_collisions = 0usize;
    let mut h900x_proclitics = 0usize;
    for (vid, rows) in &idx.by_verse {
        for (w_i, cols) in rows.iter().enumerate() {
            let lemma = cols[0].trim();
            let cons: String = lemma
                .chars()
                .filter(|&c| ('\u{05D0}'..='\u{05EA}').contains(&c))
                .collect();
            let b_st = base_strong(&cols[1]);
            if matches!(lemma, "b" | "l" | "c" | "k" | "d")
                || matches!(cons.as_str(), "ב" | "ל" | "ו" | "כ" | "ה")
            {
                if matches!(b_st.as_str(), "H0871" | "H3807" | "H2050" | "H3509" | "H1886") {
                    panic!(
                        "Proclitic collision in {}#{}: lemma='{}' mapped to homograph {}",
                        vid,
                        w_i + 1,
                        lemma,
                        b_st
                    );
                }
                if b_st.starts_with("H900") {
                    h900x_proclitics += 1;
                }
                proclitic_collisions += 0;
            }
        }
    }
    assert_eq!(proclitic_collisions, 0);
    assert!(
        h900x_proclitics >= 5_000,
        "Expected >= 5,000 normalized proclitic tokens (H9002..H9009), got {}",
        h900x_proclitics
    );

    let root = workspace_root();
    let pack = ensure_and_unpack_31102_canonical_matrix_zst(&root).unwrap();
    let gen_rows = &pack
        .rows_by_book
        .iter()
        .find(|(_, code, _)| code == "GEN")
        .unwrap()
        .2;

    let gen1_1 = gen_rows.iter().find(|r| r.col01_verse_id == "GEN.1.1").unwrap();
    let gen1_1_words = decompose_verse_into_multiword_rows(gen1_1);
    assert!(
        gen1_1_words[1]
            .col11_discourse_speech_act
            .ends_with("DECLARATIVE_PREDICATION")
            && !gen1_1_words[1]
                .col11_discourse_speech_act
                .contains("DIVINE_COVENANT_ASSERTION"),
        "GEN 1:1 בָּרָא must be 3rd-person narrative DECLARATIVE_PREDICATION, not direct divine speech: {}",
        gen1_1_words[1].col11_discourse_speech_act
    );
    assert!(
        !gen1_1_words[2]
            .col11_discourse_speech_act
            .contains("DIVINE_COVENANT_ASSERTION"),
        "GEN 1:1 אֱלֹהִים as narrative agent must not trigger DIVINE_COVENANT_ASSERTION"
    );

    let gen1_3 = gen_rows.iter().find(|r| r.col01_verse_id == "GEN.1.3").unwrap();
    let gen1_3_words = decompose_verse_into_multiword_rows(gen1_3);
    assert!(
        gen1_3_words
            .iter()
            .any(|w| w.col11_discourse_speech_act.contains("DIVINE_COVENANT_ASSERTION")),
        "GEN 1:3 ('Y dijo Dios: Sea la luz') must carry DIVINE_COVENANT_ASSERTION"
    );
}

#[test]
fn test_slice_v2i_22_huntington_hill_66_books_realia_1800_zero_ando_sabio_and_cysouw_clusivity() {
    use editorial_core::annotation_index::inflect_spanish_ot_gloss_with_morph;
    use editorial_core::polyglot::{
        classify_cysouw_set_clusivity, derive_columns_11_to_14_deterministic,
        ensure_biblical_realia_1800_unique_clics3,
    };
    use std::collections::HashSet;

    let root = workspace_root();

    // 1. DEBRIS-V2I-18: Zero Box::leak in annotation_index.rs + irregular Spanish preterites (0 *andó/*sabió)
    let ann_src = std::fs::read_to_string(root.join("crates/editorial-core/src/annotation_index.rs"))
        .expect("read annotation_index.rs");
    assert!(
        !ann_src.contains("Box::leak"),
        "DEBRIS-V2I-18: annotation_index.rs must contain zero Box::leak calls"
    );
    assert_eq!(
        inflect_spanish_ot_gloss_with_morph("andar", "H1980", "HVqp3ms"),
        "anduvo"
    );
    assert_eq!(
        inflect_spanish_ot_gloss_with_morph("saber", "H3045", "HVqp3ms"),
        "supo"
    );
    assert_eq!(
        inflect_spanish_ot_gloss_with_morph("andar", "H1980", "HVqp3mp"),
        "anduvieron"
    );
    assert_eq!(
        inflect_spanish_ot_gloss_with_morph("luz", "H0216", "HNcfpa"),
        "luces"
    );

    // 2. DEBRIS-V2I-17: Huntington-Hill stratified 1,800 unique realia across ALL 66 OT+NT books (0 EZK.2.6 cutoff)
    ensure_biblical_realia_1800_unique_clics3(&root).expect("Build stratified 1,800 realia");
    let realia_tsv = std::fs::read_to_string(
        root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv"),
    )
    .expect("read biblical_realia_nsm.tsv");
    let mut row_count = 0usize;
    let mut unique_books: HashSet<String> = HashSet::new();
    let mut unique_lemmas: HashSet<String> = HashSet::new();
    for line in realia_tsv.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        row_count += 1;
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 6);
        unique_lemmas.insert(cols[3].to_string());
        if let Some(bk) = cols[5].split('.').next() {
            unique_books.insert(bk.to_string());
        }
    }
    assert_eq!(row_count, 1800);
    assert_eq!(unique_lemmas.len(), 1800);
    assert_eq!(
        unique_books.len(),
        66,
        "SLICE-EKO-V2I-22: Huntington-Hill apportionment must cover all 66/66 OT+NT books (got {} books)",
        unique_books.len()
    );
    for late_book in ["DAN", "MAL", "MAT", "PHM", "2JN", "3JN", "JUD", "REV"] {
        assert!(
            unique_books.contains(late_book),
            "Book {} missing from biblical_realia_nsm.tsv",
            late_book
        );
    }

    // 3. Cysouw (2003) set-theoretic clusivity + Onomasticon 3,100 linkage
    assert_eq!(
        classify_cysouw_set_clusivity("HVqh1cp", Some("cohort"), Some("REF:p1,p2"), "CL_HORT"),
        "CLUSIVITY:1PL.INCL"
    );
    assert_eq!(
        classify_cysouw_set_clusivity("HVqp1cp", None, Some("REF:p1!2P_EXT"), "PRAYER_TO_2SG"),
        "CLUSIVITY:1PL.EXCL"
    );
    let prop_row = derive_columns_11_to_14_deterministic(
        "GEN.12.1",
        1,
        "אַבְרָם",
        "אַבְרָם",
        "H0087",
        "HNp",
        "SDBH:003",
        "Abram",
        "Abram",
        "CL_GEN_12_1",
    );
    assert!(
        prop_row
            .col14_cultural_realia_flag
            .contains("ONOMASTICON:PROPER_DESIGNATOR"),
        "Proper noun must receive ONOMASTICON designator: {}",
        prop_row.col14_cultural_realia_flag
    );
}
