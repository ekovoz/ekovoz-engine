pub mod bible;
pub mod bible_constants;
pub mod cascade_l1_l5_engine;
pub mod manifest;
pub mod modernizer;
pub mod original_matrix;
pub mod pack;
pub mod patch;
pub mod polyglot;
pub mod rosetta;
pub mod sanitizer;
pub mod signature;
pub mod strong_lexicon;
pub mod usfm;
pub mod usfm_normalizer;
pub mod language;
pub mod language_iso639_3_table;
pub mod work;

pub mod annotation_index;
pub mod source_annotations;
pub mod token_alignment;
pub mod versification_eng_org;
pub mod web_shards;
pub mod sister_works_sync;

/// D7-R37 (`7A` · `DEB-R37-09`..`DEB-R37-12`):
/// Verifica y expone la superficie pública de producción de `editorial-core` hacia `xtask` y el pipeline web.
/// Verifica la cardinalidad del catálogo soberano ISO 639-3 / Glottolog sin tuplas mudas artificiales (`DEB-V2-07` purgado).
pub fn verify_editorial_core_domain_surface() -> usize {
    crate::language::MasterLanguageCatalog::total_glottolog_iso639_3_catalog_entries()
}

#[cfg(test)]
mod tests;
