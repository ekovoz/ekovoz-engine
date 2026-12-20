pub mod bible_typeset;
pub mod colophon_policy;
pub mod edition_render_spec;
pub mod editorial_pdf_spec;
pub mod evangelios_v2;
pub mod felices_plate_pdf;
pub mod foliation;
#[cfg(feature = "native-typeset-pool")]
pub mod font_closure_zst;
pub mod font_outline_extractor;
pub mod geometry;
pub mod imposition;
pub mod orthography;
pub mod pdf_builder;
pub mod pdf_outline_bookmarks;
pub mod pdf_stream_dedup;
pub mod pdf_visual_oracle;
pub(crate) mod sfnt_cmap_injector;
pub mod shaper;
pub mod streaming_pdf_kernel;
pub mod streaming_pdf_serializer;
pub mod streaming_pdf_shaping;
pub mod uax29_kinsoku_and_knuth_plass;

#[cfg(not(target_arch = "wasm32"))]
pub mod hayro_pdf_visual_oracle;
#[cfg(not(target_arch = "wasm32"))]
pub mod pdf_differential_oracle;
#[cfg(test)]
mod tests;
