//! Consolidador Matklad de pruebas de integración para `xtask` (`6 -> 1` binario, `D3-HRV` / `SLICE-EKO-HRV-06`).

#[path = "suite/corpus_authenticity_swete_tests.rs"]
mod corpus_authenticity_swete_tests;
#[path = "suite/eight_locks_material_tests.rs"]
mod eight_locks_material_tests;
#[path = "suite/federation_shards_range_tests.rs"]
mod federation_shards_range_tests;
#[path = "suite/legacy_round_locks_tests.rs"]
mod legacy_round_locks_tests;
#[path = "suite/metamorphic_anti_goodhart_tests.rs"]
mod metamorphic_anti_goodhart_tests;
#[path = "suite/tribunal_66_rayon_tests.rs"]
mod tribunal_66_rayon_tests;
