//! Suite material del Tribunal Paralelo `Rayon` `66/66` y Aislamiento `tempdir()` (`@req[BIB-V2-04]`, `D8-V2`, `SLICE-V2-04`).

use std::fs;
use std::path::PathBuf;
use xtask::invariants::audit_full_66_books_parallel_rayon;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

/// `@req[BIB-V2-04]`
/// Certifica que el Tribunal paralelo `Rayon` audita los `66` libros completos (`31,102` versículos)
/// de los corpus humanos verificados sin muestreo parcial sobre `01_GEN.usfm`, y rechaza determinísticamente
/// corrupciones inyectadas en libros tardíos (ej. `66_REV.usfm`) dentro de un `tempfile::tempdir()` aislado.
#[test]
fn test_tribunal_66_books_parallel_rayon_under_budget() {
    let root = workspace_root();

    for lang in ["es", "en", "stp"] {
        let report = audit_full_66_books_parallel_rayon(&root, lang)
            .unwrap_or_else(|e| panic!("Tribunal 66 Rayon failed on '{}': {}", lang, e));
        assert_eq!(report.books_audited, 66, "Must audit all 66 canonical books");
        assert!(
            report.total_verses_audited >= 30_800,
            "Expected full Bible coverage (~31,102 verses), got {}",
            report.total_verses_audited
        );
        assert!(
            report.min_book_mattr_50 >= 0.25,
            "Minimum book MATTR-50 collapsed: {}",
            report.min_book_mattr_50
        );
        // Presupuesto: < 12000 ms en debug sin optimizar (opt-level=0), < 500 ms en release
        let max_ms = if cfg!(debug_assertions) { 12_000.0 } else { 500.0 };
        assert!(
            report.elapsed_ms < max_ms,
            "Parallel Rayon 66-book audit exceeded wall-clock bound ({:.0} ms): {:.2} ms",
            max_ms,
            report.elapsed_ms
        );
    }

    // Prueba adversarial en sandbox `tempfile::tempdir()` (0 archivos rastreados mutados):
    // Inyectar comillas desbalanceadas en el libro 66 (`66_REV.usfm`), que el antiguo Lock P30 ignoraba por leer solo `01_GEN.usfm`.
    let tmp = tempfile::tempdir().expect("create tempdir");
    let fake_corpus_dir = tmp.path().join("obras/biblia/corpus/es");
    fs::create_dir_all(&fake_corpus_dir).expect("mkdir fake corpus");
    let real_es_dir = root.join("obras/biblia/corpus/es");
    for entry in fs::read_dir(&real_es_dir).expect("read real es").flatten() {
        let fname = entry.file_name();
        let dst = fake_corpus_dir.join(&fname);
        if fname.to_string_lossy() == "66_REV.usfm" {
            let mut corrupted = fs::read_to_string(entry.path()).expect("read 66_REV");
            corrupted.push_str("\n\\v 21 Y dijo el Señor: «Vengo pronto sin cerrar comilla.\n");
            fs::write(&dst, corrupted).expect("write corrupted 66_REV");
        } else {
            fs::copy(entry.path(), &dst).expect("copy book");
        }
    }

    let err = audit_full_66_books_parallel_rayon(tmp.path(), "es")
        .expect_err("Tribunal 66 must catch corruption inside book 66 (66_REV.usfm)");
    assert!(
        err.contains("REV") && err.contains("P2 PDA"),
        "Unexpected error message from Tribunal 66: {}",
        err
    );

    let seed_pack = editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
        .expect("matrix seed pack must unpack cleanly");
    let mut matrix_by_ref = std::collections::HashMap::with_capacity(31_102);
    for (_b_num, _b_code, rows) in seed_pack.rows_by_book {
        for r in rows {
            matrix_by_ref.insert(r.col01_verse_id.clone(), r);
        }
    }
    let soa = xtask::invariants::VerseConstraintSoA::from_matrix_rows(&matrix_by_ref);
    let audited_packs = xtask::invariants::audit_all_published_ekpacks_soa(&root, &soa)
        .expect("Rayon SoA audit across all 24 published .ekpack files must pass");
    assert!(
        audited_packs >= 24,
        "Expected >= 24 audited .ekpack files in packs/, got {}",
        audited_packs
    );
}

