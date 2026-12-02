//! Motor Políglota Soberano, Índices Canónicos, Matriz de 14 Columnas (`GOLD-499`),
//! Triangulación Filogenética de 2 Saltos y Síntesis de las 5 Oleadas del AT (`GOLD-503`).
//!
//! Cumple con las Decisiones 2C, 3C, 7C, 8C, 10C, 15C, 21C, 25C, 27C, 29C, 34C, 35C, 36C, 42C
//! y el invariante `AUDIO_BYTES_ALLOWED == 0` y `JPG_RASTER_BYTES_ALLOWED == 0`.

use crate::bible_constants::*;
use crate::enforces_here;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

enforces_here!("REQ-BIB-003", "29C", "36C", "42C");
enforces_here!("REQ-BIB-004", "15C", "25C", "34C");
enforces_here!("REQ-BIB-008", "7C", "8C", "10C", "27C");

pub(crate) fn write_bytes_idempotent_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Ok(existing) = fs::read(path)
        && existing == bytes {
            return Ok(());
        }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension(format!(
        "tmp.{}.{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    for attempt in 0..8usize {
        if let Ok(existing) = fs::read(path)
            && existing == bytes {
                let _ = fs::remove_file(&tmp);
                return Ok(());
            }
        let err = match fs::write(&tmp, bytes).and_then(|()| fs::rename(&tmp, path)) {
            Ok(()) => return Ok(()),
            Err(rename_err) => {
                let _ = fs::remove_file(&tmp);
                match fs::write(path, bytes) {
                    Ok(()) => return Ok(()),
                    Err(write_err) => {
                        if write_err.raw_os_error() == Some(1224)
                            || rename_err.raw_os_error() == Some(1224)
                        {
                            std::io::Error::from_raw_os_error(1224)
                        } else {
                            write_err
                        }
                    }
                }
            }
        };
        let is_transient = err.raw_os_error() == Some(1224)
            || err.kind() == std::io::ErrorKind::PermissionDenied;
        if !is_transient || attempt == 7 {
            return Err(format!("{}: {}", path.display(), err));
        }
        std::thread::sleep(std::time::Duration::from_millis(40 * (attempt as u64 + 1)));
    }
    unreachable!("bounded retry loop returns on success or final attempt")
}

pub mod canon_and_pericopes;
pub mod census_and_nibble_routing;
pub mod cldf_and_typology;
pub mod country_noahs_ark;
pub mod lexical_and_matrix14;
pub mod population_hrv;
pub mod tier_completeness;
pub mod vehicular_bridges;
pub mod waves_and_census;

pub use canon_and_pericopes::{
    CanonBookSpec, CanonManifest, CulturalGlossRow, LifeTrailSpec, PericopeEntry, PericopesMap,
    VersificationMap, VersificationShiftRule, build_450_canonical_cultural_glosses,
    canonical_66_books_pericopes, canonical_66_books_specs, ensure_canonical_indices_part1,
};
pub use census_and_nibble_routing::{
    CrdtWalPatchEntry, MasterCensusJson, RegionCensusSummary, append_crdt_wal_patch,
    build_iso639_3_region_nibble_table_8788, fold_crdt_wal_and_build_master_census,
    lookup_iso639_3_region_nibble_o1, verify_iso639_3_region_nibble_invariants,
};
pub use country_noahs_ark::{
    CountryCoverageEntry, CountryCoverageStatus, CountryNoahsArkReport, CountryStatusSummary,
    compute_country_noahs_ark_report, language_unlocks_uncovered_country,
};
pub use population_hrv::{
    HrvBottleneckItem, HrvPopulationWaterfall, HrvWaterfallBucket, WORLD_L1_POPULATION,
    canonical_demographics_iso3, l1_speakers_for_lang,
};
pub use tier_completeness::{
    TierAxisMetrics, TierCompletenessReport, compute_tier_completeness_report,
};
pub use cldf_and_typology::{
    BasicWordOrder, StrongCldfConcepticonMirrorRow, TypologySynthGrammarProfile,
    build_or_load_formulaic_parallel_index, build_universal_cldf_concepticon_mirror_rows,
    ensure_strong_concepticon_cldf_mirror_tsv, load_or_build_typology_synth_profile,
};
pub use lexical_and_matrix14::{
    BookMatrixArtifact, CanonicalSourcesReport, LeipzigFourLineIgtUnit, LeipzigFourLineIgtVerse,
    MatrixRow14, build_all_66_books_matrix_files, canonical_66_books_anchor_clauses,
    canonical_book_file_stem, classify_cysouw_set_clusivity,
    compose_nsm_65_primitives_for_strong_chain,
    compose_nsm_65_primitives_for_strong_chain_with_morph, derive_columns_11_to_14_deterministic,
    derive_columns_11_to_14_with_index_facts, ensure_biblical_realia_1800_unique_clics3,
    fetch_or_verify_canonical_sources, render_leipzig_4line_igt_scaffold,
    transliterate_biblical_lemma,
};
pub(crate) use lexical_and_matrix14::{
    is_biblical_function_particle, resolve_biblical_content_gloss,
};
pub use waves_and_census::{
    ArchaicToIntergenerationalRow, AtomicBatchRecord, Elicitation25Seed, ElicitationSentence,
    FormulaicIndex, FormulaicTemplateGroup, LanguageAtomicBatchLedger, OtWaveSynthesisReport,
    PhylogeneticCascadeResult, StrongNsmLexiconRow, ensure_canonical_indices_part2,
    execute_five_waves_for_language_and_emit_ledger, synthesize_five_waves_single_pass_gcd,
    triangulate_two_hop_phylogenetic_cascade,
};

/// Tabla canónica de los 110 versículos individuales del Corte Vertical Semilla (`Decisión 25C`, `GOLD-499`)
/// con texto original Hebreo (`WLC/TAHOT`) y Griego (`SRGNT/TAGNT`), lema, Strong, morfología y glosas reales
/// sin sufijos sintéticos `(v.1)`.

#[derive(Deserialize)]
struct PolyglotStaticTablesSeedV2 {
    vertical_slice_110: Vec<[String; 9]>,
    stp_matthew_1_25: Vec<[String; 2]>,
    anchor_clauses_66: Vec<[String; 10]>,
}

pub(crate) type VerticalSliceRow9 = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);
pub(crate) type AnchorClauseRow10 = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

pub(crate) struct PolyglotStaticTablesLeaked {
    pub(crate) vertical_slice_110: &'static [VerticalSliceRow9],
    pub(crate) stp_matthew_1_25: &'static [(&'static str, &'static str)],
    pub(crate) anchor_clauses_66: &'static [AnchorClauseRow10],
}

static POLYGLOT_STATIC_TABLES_V2: std::sync::OnceLock<PolyglotStaticTablesLeaked> =
    std::sync::OnceLock::new();

pub(crate) fn load_polyglot_static_tables_v2() -> &'static PolyglotStaticTablesLeaked {
    POLYGLOT_STATIC_TABLES_V2.get_or_init(|| {
        let zst_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("obras/biblia/polyglot_matrix/seed/polyglot_static_tables.json.zst");
        let compressed = std::fs::read(&zst_path)
            .unwrap_or_else(|e| panic!("Failed reading {}: {}", zst_path.display(), e));
        let decoded = zstd::decode_all(compressed.as_slice())
            .unwrap_or_else(|e| panic!("Failed decoding {}: {}", zst_path.display(), e));
        let parsed: PolyglotStaticTablesSeedV2 = serde_json::from_slice(&decoded)
            .unwrap_or_else(|e| panic!("Failed parsing {}: {}", zst_path.display(), e));
        let leak_str = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let vs_vec: Vec<VerticalSliceRow9> = parsed
            .vertical_slice_110
            .into_iter()
            .map(|[a, b, c, d, e, f, g, h, i]| {
                (
                    leak_str(a),
                    leak_str(b),
                    leak_str(c),
                    leak_str(d),
                    leak_str(e),
                    leak_str(f),
                    leak_str(g),
                    leak_str(h),
                    leak_str(i),
                )
            })
            .collect();
        let stp_vec: Vec<(&'static str, &'static str)> = parsed
            .stp_matthew_1_25
            .into_iter()
            .map(|[a, b]| (leak_str(a), leak_str(b)))
            .collect();
        let ac_vec: Vec<AnchorClauseRow10> = parsed
            .anchor_clauses_66
            .into_iter()
            .map(|[a, b, c, d, e, f, g, h, i, j]| {
                (
                    leak_str(a),
                    leak_str(b),
                    leak_str(c),
                    leak_str(d),
                    leak_str(e),
                    leak_str(f),
                    leak_str(g),
                    leak_str(h),
                    leak_str(i),
                    leak_str(j),
                )
            })
            .collect();
        PolyglotStaticTablesLeaked {
            vertical_slice_110: Box::leak(vs_vec.into_boxed_slice()),
            stp_matthew_1_25: Box::leak(stp_vec.into_boxed_slice()),
            anchor_clauses_66: Box::leak(ac_vec.into_boxed_slice()),
        }
    })
}

pub type VerticalSliceRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

pub fn vertical_slice_110_verses_table() -> &'static [VerticalSliceRow] {
    load_polyglot_static_tables_v2().vertical_slice_110
}

/// Los 25 versículos de Mateo 1 (`MAT.1.1` a `MAT.1.25`, incluyendo el puente real `1:16-17`)
/// en Tepehuán del Sureste (`stp`, `O'dam`, Durango) reconstruidos sinópticamente desde
/// `LUK 3:23–38`, `LUK 1:26–38`, `LUK 2:1–21` y `MAT 2:1–23` con posesión inalienable (`@U.poss.ON@`:
/// `jup jir maraaꞌn kat`, `boxiiꞌñ`, `kunaaꞌn`, `naanaꞌn`), saltillo canónico `ꞌ` (`U+A78C`) y vocal `ɇ` (`U+0247`) (`Decisión 1R17-C++`, `DEB-R17-01`).
pub fn tepehuan_stp_matthew_1_25_verses() -> &'static [(&'static str, &'static str)] {
    load_polyglot_static_tables_v2().stp_matthew_1_25
}

/// Construye y verifica el Corte Vertical Semilla de `110 Versículos` (`VERTICAL_SLICE_SEED_VERSES = 110`, `Decisión 25C`)
/// en la Matriz Original de 14 Columnas (`obras/biblia/polyglot_matrix/seed_110_matrix_14col.tsv`),
/// devolviendo todas las filas y su huella SHA-256 determinista.
pub fn ensure_vertical_slice_seed_110(
    workspace_root: &Path,
) -> Result<(Vec<MatrixRow14>, String), String> {
    let dir = workspace_root.join("obras/biblia/polyglot_matrix");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating polyglot_matrix dir: {}", e))?;

    let verses = vertical_slice_110_verses_table();
    let mut rows = Vec::with_capacity(VERTICAL_SLICE_SEED_VERSES);
    for v in verses {
        let row = crate::original_matrix::build_multiword_anchor_row([
            v.0, v.1, v.2, v.3, v.4, v.5, v.6, v.7, v.8,
        ]);
        rows.push(row);
    }

    if rows.len() != VERTICAL_SLICE_SEED_VERSES {
        return Err(format!(
            "Vertical slice seed count mismatch: expected {}, got {}",
            VERTICAL_SLICE_SEED_VERSES,
            rows.len()
        ));
    }

    let mut tsv = String::with_capacity(32_768);
    tsv.push_str("col01_verse_id\tcol02_word_idx\tcol03_surface_original\tcol04_lemma\tcol05_strong_extended\tcol06_morph_code\tcol07_semantic_domain\tcol08_gloss_en\tcol09_gloss_es\tcol10_syntactic_clause_id\tcol11_discourse_speech_act\tcol12_pragmatic_focus_empathy\tcol13_nsm_65_primitives\tcol14_cultural_realia_flag\tcol15_translit\n");
    for r in &rows {
        let cols = r.as_15_array();
        tsv.push_str(&cols.join("\t"));
        tsv.push('\n');
    }

    let tsv_path = dir.join("seed_110_matrix_14col.tsv");
    write_bytes_idempotent_atomic(&tsv_path, tsv.as_bytes())?;

    let mut hasher = Sha256::new();
    hasher.update(tsv.as_bytes());
    let sha_hex = format!("{:x}", hasher.finalize());

    Ok((rows, sha_hex))
}

#[cfg(test)]
mod polyglot_test;
