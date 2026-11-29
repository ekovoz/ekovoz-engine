//! Consolidador Matklad de pruebas de integración para `editorial-core` (`9 -> 1` binario, `D3-HRV` / `SLICE-EKO-HRV-08`).

extern crate alloc;

#[path = "suite/dual_anchor_modernizer_tests.rs"]
mod dual_anchor_modernizer_tests;
#[path = "suite/ekpack_disk_wasm_parity_tests.rs"]
mod ekpack_disk_wasm_parity_tests;
#[path = "suite/ekpack_tempdir_autonomy_tests.rs"]
mod ekpack_tempdir_autonomy_tests;
#[path = "suite/polyglot_rosetta_seam_tests.rs"]
mod polyglot_rosetta_seam_tests;
#[path = "suite/proclitic_zero_collision_tests.rs"]
mod proclitic_zero_collision_tests;
#[path = "suite/provenance_tests.rs"]
mod provenance_tests;
#[path = "suite/rosetta_tier_honesty_tests.rs"]
mod rosetta_tier_honesty_tests;
#[path = "suite/strong_lexicon_no_hash_tests.rs"]
mod strong_lexicon_no_hash_tests;
#[path = "suite/usfm_normalizer_purity_tests.rs"]
mod usfm_normalizer_purity_tests;
