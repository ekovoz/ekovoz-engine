//! @req[BIB-V2-05] Pruebas materiales de erradicación total de hashes modulares (`FNV-1a` y `DJB2`)
//! y externalización Zstd del lexicón Strong (`14,298` entradas, `DEB-V2-05`, `DEB-V2-07`).

use editorial_core::strong_lexicon::{
    ensure_strong_lexicon_14298_zst, load_strong_lexicon_14298,
    lookup_greek_ot_lxx_equivalent_owned, lookup_hebrew_nt_equivalent_owned,
};
use std::fs;
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .to_path_buf()
}

#[test]
fn test_zero_fnv1a_djb2_modular_hashes_in_strong_lexicon() {
    let root = workspace_root();
    let legacy_monolith = root.join("crates/editorial-core/src/strong_lexicon.rs");
    assert!(
        !legacy_monolith.exists(),
        "Monolithic strong_lexicon.rs must be physically deleted"
    );

    for rel in [
        "crates/editorial-core/src/strong_lexicon/mod.rs",
        "crates/editorial-core/src/strong_lexicon/bridges_and_odam.rs",
        "crates/editorial-core/src/strong_lexicon/hg_empirical_bridge.rs",
        "crates/editorial-core/src/lib.rs",
    ] {
        let src = fs::read_to_string(root.join(rel)).expect("must read source file");
        let prod = src.split("#[cfg(test)]").next().unwrap_or(&src);
        for banned in [
            "0xcbf29ce484222325",
            "0x100000001b3",
            "2166136261",
            "16777619",
            "2654435761",
            "wrapping_mul(",
            "5381",
            "% 8670",
            "% 8674",
            "% 5620",
            "% 5624",
            "TAXONOMIC_ODAM_ROOTS",
        ] {
            assert!(
                !prod.contains(banned),
                "DEB-V2-05 / DEBRIS-V2I-11 violation in {}: banned hash token '{}' still present",
                rel,
                banned
            );
        }
    }

    let lib_src = fs::read_to_string(root.join("crates/editorial-core/src/lib.rs")).unwrap();
    assert!(
        !lib_src.contains("let _ = ("),
        "DEB-V2-07 violation: dummy dead_code suppression tuple still present in lib.rs"
    );

    // D3-V2J / DEBRIS-V2J-05: Escaneo recursivo global de `crates/editorial-core/src` y `crates/xtask/src`
    // garantizando 0 hashes modulares FNV-1a/DJB2 para fabricar Strongs en cualquier submódulo.
    fn scan_dir_no_strong_hash(dir: &std::path::Path, root: &std::path::Path) {
        let entries = fs::read_dir(dir).expect("read_dir src");
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                scan_dir_no_strong_hash(&p, root);
            } else if p.extension().is_some_and(|e| e == "rs") {
                let rel_slash = p
                    .strip_prefix(root)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel_slash == "crates/xtask/src/invariants/round_locks_a.rs" {
                    continue;
                }
                let src = fs::read_to_string(&p).expect("read rs");
                let prod = src.split("#[cfg(test)]").next().unwrap_or(&src);
                for banned in [
                    "2166136261",
                    "16777619",
                    "2654435761",
                    "% 8670",
                    "% 8674",
                    "% 5620",
                    "% 5624",
                    "TAXONOMIC_ODAM_ROOTS",
                ] {
                    assert!(
                        !prod.contains(banned),
                        "D3-V2J global Strong-hash ban violated in {}: '{}' still present",
                        rel_slash,
                        banned
                    );
                }
            }
        }
    }
    scan_dir_no_strong_hash(&root.join("crates/editorial-core/src"), &root);
    scan_dir_no_strong_hash(&root.join("crates/xtask/src"), &root);

    let entries =
        ensure_strong_lexicon_14298_zst(&root).expect("must write strong_lexicon_14298.tsv.zst");
    assert_eq!(entries.len(), 14_298);
    assert!(
        root.join("obras/biblia/polyglot_matrix/seed/strong_lexicon_14298.tsv.zst")
            .exists()
    );
    assert!(
        root.join("obras/biblia/polyglot_matrix/seed/canonical_hebrew_anchors.tsv.zst")
            .exists()
    );

    let lex = load_strong_lexicon_14298(Some(&root));
    assert_eq!(lex.by_id.len(), 14_298);

    let (hid, h_lemma) = lookup_hebrew_nt_equivalent_owned("G0026", "ἀγάπη");
    assert_eq!(hid, "H0160");
    assert!(!h_lemma.is_empty());

    let (gid, g_lemma) = lookup_greek_ot_lxx_equivalent_owned("H0430", "אֱלֹהִים");
    assert_eq!(gid, "G2316");
    assert!(!g_lemma.is_empty());
}
