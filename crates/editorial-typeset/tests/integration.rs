//! Consolidador Matklad de pruebas de integración para `editorial-typeset` (`4 -> 1` binario, `D3-HRV` / `SLICE-EKO-HRV-07`).

#[path = "suite/bible_typeset_legacy_suite.rs"]
mod bible_typeset_legacy_suite;
#[path = "suite/foliation_imposition_tests.rs"]
mod foliation_imposition_tests;
#[path = "suite/imposition_creep_inglis_tests.rs"]
mod imposition_creep_inglis_tests;
#[path = "suite/evangelios_v2_matrix.rs"]
mod evangelios_v2_matrix;
#[path = "suite/streaming_tanda_14mb_tests.rs"]
mod streaming_tanda_14mb_tests;
