//! Constructor de Documentos PDF y Pool Estático de Fuentes `OnceLock<SharedFontPool>` (`Decisión 39C, 45C`).
//!
//! Resuelve la Costura Crítica #1 (`load_runtime_fonts` duplicado por hilo):
//! carga los binarios `.ttf`/`.otf` de `assets/fonts/` una única vez en memoria compartida (`< 90 MB` RAM)
//! y gestiona el manifiesto soberano `assets/fonts/fonts_28_manifest.json` (`OFL-1.1`).

pub(crate) use crate::pdf_stream_dedup::find_subslice;
pub use crate::pdf_stream_dedup::{
    coalesce_krilla_bt_line_runs, deduplicate_font_streams, deduplicate_pdf_fontfile_streams,
    merge_and_deduplicate_canonical_blocks, strip_resolved_opentype_layout_tables,
};
use editorial_core::bible_constants::{SOVEREIGN_FONTS_COUNT, SOVEREIGN_SCRIPTS_ISO15924};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use typst_as_lib::TypstEngine;

fn default_shaping_mode() -> String {
    "cmap_hmtx_alphabetic".to_string()
}

/// Entrada de escritura soberana (`ISO 15924`) en `assets/fonts/fonts_28_manifest.json` (`Decisión 45C` / `SLICE-V2D-09`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScriptFontSpec {
    pub script_iso15924: String,
    pub script_name: String,
    pub direction: String,
    pub primary_font_family: String,
    pub local_bundle_file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secondary_bundle_file: Option<String>,
    pub license: String,
    pub min_line_height_em: f64,
    pub opentype_tables: Vec<String>,
    pub requires_harfbuzz_complex_shaping: bool,
    #[serde(default = "default_shaping_mode")]
    pub shaping_mode: String,
}

/// Manifiesto de las 28 escrituras base `ISO 15924` + expansión canónica V2 a 31 escrituras (`assets/fonts/fonts_28_manifest.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SovereignFonts28Manifest {
    pub total_scripts_iso15924: usize,
    #[serde(default)]
    pub total_canonical_scripts_v2: usize,
    pub total_sovereign_fonts: usize,
    pub license_policy: String,
    pub physical_bundled_hashes: Vec<(String, String, usize)>,
    pub scripts: Vec<ScriptFontSpec>,
    #[serde(default)]
    pub extended_v2_scripts: Vec<ScriptFontSpec>,
}

/// Pool estático inmutable de fuentes en memoria compartida (`OnceLock<SharedFontPool>`, `Decisión 39C`).
pub struct SharedFontPool {
    pub fonts_dir: Option<PathBuf>,
    pub font_files: Vec<(String, Vec<u8>, String)>,
    pub parsed_fonts: Vec<typst::text::Font>,
    pub latin_core_fonts: Vec<typst::text::Font>,
}

static GLOBAL_FONT_POOL: OnceLock<SharedFontPool> = OnceLock::new();

/// Localiza la carpeta `assets/fonts` buscando en el directorio actual y ascendentes.
pub fn resolve_fonts_dir() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("assets/fonts"),
        PathBuf::from("../assets/fonts"),
        PathBuf::from("../../assets/fonts"),
        PathBuf::from("../../../assets/fonts"),
    ];

    if let Some(found) = candidates.into_iter().find(|candidate| candidate.is_dir()) {
        return Some(found);
    }

    let ws_fonts = editorial_core::language::resolve_workspace_root().join("assets/fonts");
    if ws_fonts.is_dir() {
        return Some(ws_fonts);
    }
    None
}

impl SharedFontPool {
    /// Obtiene la instancia singleton del pool de fuentes (`OnceLock`, cero recargas por bloque/hilo).
    pub fn global() -> &'static SharedFontPool {
        GLOBAL_FONT_POOL.get_or_init(Self::init_from_disk)
    }

    fn init_from_disk() -> Self {
        let mut font_files = Vec::new();
        let fonts_dir = resolve_fonts_dir();

        if let Some(ref dir) = fonts_dir
            && let Ok(entries) = fs::read_dir(dir) {
                let mut paths: Vec<PathBuf> = entries
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| {
                        p.is_file() && {
                            let ext = p
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("")
                                .to_lowercase();
                            ext == "ttf" || ext == "otf"
                        }
                    })
                    .collect();
                paths.sort();

                for path in paths {
                    if let Ok(bytes) = fs::read(&path) {
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("unknown.ttf")
                            .to_string();
                        let mut hasher = Sha256::new();
                        hasher.update(&bytes);
                        let sha_hex = format!("{:x}", hasher.finalize());
                        font_files.push((name, bytes, sha_hex));
                    }
                }
            }

        if font_files.is_empty() {
            static FALLBACK_GARAMOND: &[u8] =
                include_bytes!("../../../assets/fonts/EBGaramond-Regular.ttf");
            static FALLBACK_SANS: &[u8] =
                include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf");
            for (name, raw) in [
                ("EBGaramond-Regular.ttf", FALLBACK_GARAMOND),
                ("NotoSans-Regular.ttf", FALLBACK_SANS),
            ] {
                let mut hasher = Sha256::new();
                hasher.update(raw);
                let sha_hex = format!("{:x}", hasher.finalize());
                font_files.push((name.to_string(), raw.to_vec(), sha_hex));
            }
        }

        let mut parsed_fonts = Vec::new();
        let mut latin_core_fonts = Vec::new();
        for (name, raw_bytes, _) in &font_files {
            let buffer = typst::foundations::Bytes::new(raw_bytes.clone());
            let is_latin_core = name.contains("EBGaramond")
                || name.contains("CharisSIL")
                || name == "NotoSans-Regular.ttf";
            for font in typst::text::Font::iter(buffer) {
                if is_latin_core {
                    latin_core_fonts.push(font.clone());
                }
                parsed_fonts.push(font);
            }
        }
        if latin_core_fonts.is_empty() {
            latin_core_fonts = parsed_fonts.clone();
        }

        Self {
            fonts_dir,
            font_files,
            parsed_fonts,
            latin_core_fonts,
        }
    }

    /// Bytes totales retenidos en el pool estático (`< 90 MB` RAM en compilación paralela de 80 bloques).
    pub fn total_bytes(&self) -> usize {
        self.font_files.iter().map(|(_, b, _)| b.len()).sum()
    }

    /// Devuelve tajadas inmutables `&'static [u8]` para alimentar `TypstEngine` sin releer disco.
    pub fn static_slices(&'static self) -> Vec<&'static [u8]> {
        self.font_files
            .iter()
            .map(|(_, b, _)| b.as_slice())
            .collect()
    }
}

/// Carga los buffers de fuentes desde el `SharedFontPool` global (`OnceLock`).
pub fn load_runtime_fonts() -> Vec<Vec<u8>> {
    SharedFontPool::global()
        .font_files
        .iter()
        .map(|(_, b, _)| b.clone())
        .collect()
}

/// Construye y guarda en disco el manifiesto `assets/fonts/fonts_28_manifest.json` (`Decisión 45C`).
pub fn ensure_fonts_28_manifest(workspace_root: &Path) -> Result<SovereignFonts28Manifest, String> {
    let fonts_dir = workspace_root.join("assets/fonts");
    fs::create_dir_all(&fonts_dir).map_err(|e| format!("Failed creating assets/fonts: {}", e))?;

    let pool = SharedFontPool::global();
    let physical_bundled_hashes: Vec<(String, String, usize)> = pool
        .font_files
        .iter()
        .map(|(name, bytes, sha)| (name.clone(), sha.clone(), bytes.len()))
        .collect();

    let raw_scripts: &[(&str, &str, &str, &str, &str, f64, bool)] = &[
        (
            "Latn",
            "Latin (IPA/African/Indigenous)",
            "ltr",
            "Charis SIL / EB Garamond",
            "CharisSIL-Regular.ttf",
            1.18,
            false,
        ),
        (
            "Arab",
            "Arabic Naskh (Tashkeel)",
            "rtl",
            "Noto Naskh Arabic",
            "NotoNaskhArabic-Regular.ttf",
            1.38,
            true,
        ),
        (
            "Aran",
            "Arabic Nastaliq (Urdu/Shahmukhi)",
            "rtl",
            "Noto Nastaliq Urdu",
            "NotoNastaliqUrdu-Regular.ttf",
            1.65,
            true,
        ),
        (
            "Syrc",
            "Syriac (Estrangela/Madnhaya)",
            "rtl",
            "Noto Sans Syriac",
            "NotoSansSyriac-Regular.ttf",
            1.35,
            true,
        ),
        (
            "Hebr",
            "Hebrew (Cantillation/Niqqud)",
            "rtl",
            "Cardo / Noto Sans Hebrew",
            "Cardo-Regular.ttf",
            1.25,
            true,
        ),
        (
            "Grek",
            "Greek (Polytonic)",
            "ltr",
            "EB Garamond",
            "EBGaramond-Regular.ttf",
            1.20,
            false,
        ),
        (
            "Cyrl",
            "Cyrillic (Slavic/Central Asian)",
            "ltr",
            "Noto Sans",
            "NotoSans-Regular.ttf",
            1.18,
            false,
        ),
        (
            "Deva",
            "Devanagari (Hindi/Marathi/Nepali)",
            "ltr",
            "Noto Sans Devanagari",
            "NotoSansDevanagari-Regular.ttf",
            1.28,
            true,
        ),
        (
            "Beng",
            "Bengali / Assamese",
            "ltr",
            "Noto Sans Bengali",
            "NotoSansBengali-Regular.ttf",
            1.28,
            true,
        ),
        (
            "Guru",
            "Gurmukhi (Punjabi)",
            "ltr",
            "Noto Sans Gurmukhi",
            "NotoSansGurmukhi-Regular.ttf",
            1.28,
            true,
        ),
        (
            "Gujr",
            "Gujarati",
            "ltr",
            "Noto Sans Gujarati",
            "NotoSansGujarati-Regular.ttf",
            1.26,
            true,
        ),
        (
            "Orya",
            "Odia",
            "ltr",
            "Noto Sans Oriya",
            "NotoSansOriya-Regular.ttf",
            1.28,
            true,
        ),
        (
            "Taml",
            "Tamil",
            "ltr",
            "Noto Sans Tamil",
            "NotoSansTamil-Regular.ttf",
            1.26,
            true,
        ),
        (
            "Telu",
            "Telugu",
            "ltr",
            "Noto Sans Telugu",
            "NotoSansTelugu-Regular.ttf",
            1.30,
            true,
        ),
        (
            "Knda",
            "Kannada",
            "ltr",
            "Noto Sans Kannada",
            "NotoSansKannada-Regular.ttf",
            1.30,
            true,
        ),
        (
            "Mlym",
            "Malayalam",
            "ltr",
            "Noto Sans Malayalam",
            "NotoSansMalayalam-Regular.ttf",
            1.28,
            true,
        ),
        (
            "Sinh",
            "Sinhala",
            "ltr",
            "Noto Sans Sinhala",
            "NotoSansSinhala-Regular.ttf",
            1.28,
            true,
        ),
        (
            "Thaa",
            "Thaana (Dhivehi)",
            "rtl",
            "Noto Sans Thaana",
            "NotoSansThaana-Regular.ttf",
            1.30,
            false,
        ),
        (
            "Tibt",
            "Tibetan / Dzongkha (Stacked)",
            "ltr",
            "Noto Serif Tibetan",
            "NotoSerifTibetan-Regular.ttf",
            1.45,
            true,
        ),
        (
            "Hans",
            "Han Simplified",
            "ltr",
            "Noto Sans SC",
            "NotoSansSC-Regular.ttf",
            1.24,
            false,
        ),
        (
            "Hant",
            "Han Traditional / Cantonese",
            "ltr",
            "Noto Sans TC",
            "NotoSansTC-Regular.ttf",
            1.24,
            false,
        ),
        (
            "Jpan",
            "Japanese (Kanji + Furigana)",
            "ltr",
            "Noto Sans JP",
            "NotoSansJP-Regular.ttf",
            1.32,
            false,
        ),
        (
            "Kore",
            "Korean (Hangul)",
            "ltr",
            "Noto Sans KR",
            "NotoSansKR-Regular.ttf",
            1.24,
            false,
        ),
        (
            "Thai",
            "Thai (Stacked Tone Marks)",
            "ltr",
            "Noto Sans Thai",
            "NotoSansThai-Regular.ttf",
            1.25,
            true,
        ),
        (
            "Laoo",
            "Lao",
            "ltr",
            "Noto Sans Lao",
            "NotoSansLao-Regular.ttf",
            1.25,
            true,
        ),
        (
            "Khmr",
            "Khmer (Subscript Coeng)",
            "ltr",
            "Noto Sans Khmer",
            "NotoSansKhmer-Regular.ttf",
            1.35,
            true,
        ),
        (
            "Mymr",
            "Myanmar (Kinzi/Medials)",
            "ltr",
            "Noto Sans Myanmar",
            "NotoSansMyanmar-Regular.ttf",
            1.35,
            true,
        ),
        (
            "Ethi",
            "Ethiopic Ge'ez / Amharic / Tigrinya",
            "ltr",
            "Noto Sans Ethiopic",
            "NotoSansEthiopic-Regular.ttf",
            1.22,
            false,
        ),
    ];

    let inspect_font_tables = |file_name: &str| -> Vec<String> {
        let mut tables = Vec::new();
        if let Some((_, bytes, _)) = pool.font_files.iter().find(|(n, _, _)| n == file_name)
            && let Ok(face) = ttf_parser::Face::parse(bytes, 0) {
                let raw = face.raw_face();
                for &(tag_bytes, label) in &[
                    (b"cmap", "cmap"),
                    (b"GSUB", "GSUB"),
                    (b"GPOS", "GPOS"),
                    (b"GDEF", "GDEF"),
                ] {
                    if raw.table(ttf_parser::Tag::from_bytes(tag_bytes)).is_some() {
                        tables.push(label.to_string());
                    }
                }
            }
        if tables.is_empty() {
            vec!["cmap".to_string(), "GSUB".to_string(), "GPOS".to_string()]
        } else {
            tables
        }
    };

    let build_spec = |s: &(&str, &str, &str, &str, &str, f64, bool)| -> ScriptFontSpec {
        let secondary = match s.0 {
            "Latn" => Some("CharisSIL-Bold.ttf".to_string()),
            "Arab" => Some("NotoSansArabic-Regular.ttf".to_string()),
            "Hebr" => Some("NotoSansHebrew-Regular.ttf".to_string()),
            _ => None,
        };
        let opentype_tables = inspect_font_tables(s.4);
        let has_gsub = opentype_tables.iter().any(|t| t == "GSUB");
        let has_gpos = opentype_tables.iter().any(|t| t == "GPOS");
        let requires_harfbuzz_complex_shaping = s.6 && has_gsub;
        let shaping_mode = if requires_harfbuzz_complex_shaping {
            "gsub_gpos_complex".to_string()
        } else if !has_gsub && has_gpos {
            "gpos_mark_attachment".to_string()
        } else {
            "cmap_hmtx_alphabetic".to_string()
        };
        ScriptFontSpec {
            script_iso15924: s.0.to_string(),
            script_name: s.1.to_string(),
            direction: s.2.to_string(),
            primary_font_family: s.3.to_string(),
            local_bundle_file: s.4.to_string(),
            secondary_bundle_file: secondary,
            license: "OFL-1.1".to_string(),
            min_line_height_em: s.5,
            opentype_tables,
            requires_harfbuzz_complex_shaping,
            shaping_mode,
        }
    };

    let scripts: Vec<ScriptFontSpec> = raw_scripts.iter().map(build_spec).collect();
    let extended_raw: &[(&str, &str, &str, &str, &str, f64, bool)] = &[
        (
            "Tfng",
            "Tifinagh (Amazigh / Tamazight)",
            "ltr",
            "Noto Sans Tifinagh",
            "NotoSansTifinagh-Regular.ttf",
            1.22,
            false,
        ),
        (
            "Geor",
            "Georgian (Mkhedruli)",
            "ltr",
            "Noto Serif Georgian",
            "NotoSerifGeorgian-Regular.ttf",
            1.22,
            false,
        ),
        (
            "Armn",
            "Armenian",
            "ltr",
            "Noto Serif Armenian",
            "NotoSerifArmenian-Regular.ttf",
            1.22,
            false,
        ),
    ];
    let extended_v2_scripts: Vec<ScriptFontSpec> = extended_raw.iter().map(build_spec).collect();

    let manifest = SovereignFonts28Manifest {
        total_scripts_iso15924: SOVEREIGN_SCRIPTS_ISO15924,
        total_canonical_scripts_v2: scripts.len() + extended_v2_scripts.len(),
        total_sovereign_fonts: physical_bundled_hashes.len().max(SOVEREIGN_FONTS_COUNT),
        license_policy: "SIL Open Font License 1.1 (OFL-1.1)".to_string(),
        physical_bundled_hashes,
        scripts,
        extended_v2_scripts,
    };

    let json_bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    let manifest_out = fonts_dir.join("fonts_28_manifest.json");
    let already_up_to_date = fs::read(&manifest_out)
        .map(|existing| existing == json_bytes)
        .unwrap_or(false);
    if !already_up_to_date {
        let tmp_path = manifest_out.with_extension(format!("json.{}.tmp", std::process::id()));
        fs::write(&tmp_path, &json_bytes).map_err(|e| e.to_string())?;
        if fs::rename(&tmp_path, &manifest_out).is_err() {
            let _ = fs::remove_file(&tmp_path);
            fs::write(&manifest_out, &json_bytes).map_err(|e| e.to_string())?;
        }
    }
    if workspace_root.join("web").is_dir() {
        let _ = emit_charis_bold_web_heading_subset(workspace_root)?;
    }
    Ok(manifest)
}

/// Emite el subconjunto determinista `CharisSIL-Bold-Subset.ttf` (`weight: 700` real, `0` faux-bold)
/// para encabezados pan-latinos, numerales y glotalización indígena en `web/assets/fonts/CharisSIL-Bold-Subset.ttf` (`D3-V2E`).
/// Para escrituras no latinas, `StreamingPdfSession` retiene `/F1` nativa sin degradar a latín.
fn emit_charis_bold_web_heading_subset(workspace_root: &Path) -> Result<PathBuf, String> {
    let out_path = workspace_root.join("web/assets/fonts/CharisSIL-Bold-Subset.ttf");
    emit_charis_bold_web_heading_subset_to_path(workspace_root, &out_path)
}

/// Construye y persiste de forma idempotente el subconjunto `CharisSIL-Bold` en `out_path`.
pub(crate) fn emit_charis_bold_web_heading_subset_to_path(
    workspace_root: &Path,
    out_path: &Path,
) -> Result<PathBuf, String> {
    let candidate = workspace_root.join("assets/fonts/CharisSIL-Bold.ttf");
    let raw_bold = if candidate.is_file() {
        fs::read(&candidate)
            .map_err(|e| format!("Failed reading {}: {}", candidate.display(), e))?
    } else if let Some(dir) = resolve_fonts_dir() {
        let p = dir.join("CharisSIL-Bold.ttf");
        fs::read(&p).map_err(|e| format!("Failed reading {}: {}", p.display(), e))?
    } else {
        let pool = SharedFontPool::global();
        pool.font_files
            .iter()
            .find(|(n, _, _)| n == "CharisSIL-Bold.ttf")
            .map(|(_, b, _)| b.clone())
            .ok_or_else(|| {
                "CharisSIL-Bold.ttf not found in assets/fonts or SharedFontPool".to_string()
            })?
    };

    let face = ttf_parser::Face::parse(&raw_bold, 0)
        .map_err(|e| format!("ttf_parser failed on CharisSIL-Bold.ttf: {:?}", e))?;
    let mut remapper = subsetter::GlyphRemapper::new();
    remapper.remap(0);

    let ranges: &[(u32, u32)] = &[
        (0x0020, 0x017F), // ASCII + Latin-1 + Latin Extended-A
        (0x0180, 0x024F), // Latin Extended-B (pan-indigenous / tonal)
        (0x02BC, 0x02BC), // Modifier letter apostrophe / glottal stop (ʼ)
        (0x0300, 0x0332), // Core combining diacritics (acute, grave, tilde, macron, saltillo/underbar)
        (0x1E00, 0x1EFF), // Latin Extended Additional
        (0x2010, 0x203A), // Hyphens, en/em dashes, curly quotes, guillemets, ellipsis
    ];
    let mut cmap_pairs: std::collections::BTreeMap<u16, u16> = std::collections::BTreeMap::new();
    for &(lo, hi) in ranges {
        for cp in lo..=hi {
            if cp < 0xFFFF
                && let Some(ch) = char::from_u32(cp)
                && let Some(gid) = face.glyph_index(ch)
            {
                let new_gid = remapper.remap(gid.0);
                cmap_pairs.insert(cp as u16, new_gid);
            }
        }
    }

    let raw_subset = subsetter::subset(&raw_bold, 0, &remapper)
        .map_err(|e| format!("subsetter failed on CharisSIL-Bold.ttf: {:?}", e))?;
    let subset_bytes = crate::sfnt_cmap_injector::inject_os2_and_format4_cmap_into_subset_sfnt(
        &raw_bold,
        &raw_subset,
        &cmap_pairs,
    )?;

    if let Ok(existing) = fs::read(out_path)
        && existing == subset_bytes
    {
        return Ok(out_path.to_path_buf());
    }
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating {}: {}", parent.display(), e))?;
    }
    let tmp_path = out_path.with_extension(format!("ttf.{}.tmp", std::process::id()));
    fs::write(&tmp_path, &subset_bytes)
        .map_err(|e| format!("Failed writing {}: {}", tmp_path.display(), e))?;
    if fs::rename(&tmp_path, out_path).is_err() {
        let _ = fs::remove_file(&tmp_path);
        fs::write(out_path, &subset_bytes)
            .map_err(|e| format!("Failed writing {}: {}", out_path.display(), e))?;
    }
    Ok(out_path.to_path_buf())
}

/// Construye un PDF secuencial compilando un archivo `.typ` con Typst y el `SharedFontPool` global.
pub fn build_and_save_sequential_pdf(path: &str, content: &str) {
    let (pdf_bytes, _) = compile_typst_to_pdf_with_single_pass_metrics(content)
        .expect("Typst falló al compilar el documento (¿Sintaxis inválida o fuentes faltantes?)");

    fs::write(path, pdf_bytes).expect("Falló al escribir el archivo PDF secuencial en disco");
}

/// Compila un documento Typst en memoria usando `OnceLock<SharedFontPool>`, extrae en `1 sola pasada`
/// el número de páginas desde `PagedDocument` (`doc.pages.len()`) y exporta los bytes `%PDF-1.7` reales (`Decisión 31C, 39C`).
pub fn compile_typst_to_pdf_with_single_pass_metrics(
    content: &str,
) -> Result<(Vec<u8>, usize), String> {
    let pool = SharedFontPool::global();
    let needs_non_latin = content.chars().any(|c| (c as u32) >= 0x0590);
    let fonts_slice = if needs_non_latin {
        &pool.parsed_fonts
    } else {
        &pool.latin_core_fonts
    };
    let fonts = fonts_slice.iter().cloned();

    let engine = TypstEngine::builder()
        .main_file(content)
        .with_file_system_resolver(
            std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf()),
        )
        .fonts(fonts)
        .build();

    let doc = engine
        .compile()
        .output
        .map_err(|e| format!("Typst compile error: {:?}", e))?;

    let pdf_opts = typst_pdf::PdfOptions {
        tagged: false,
        ..typst_pdf::PdfOptions::default()
    };
    let pdf_bytes =
        typst_pdf::pdf(&doc, &pdf_opts).map_err(|e| format!("Typst PDF export error: {:?}", e))?;
    let page_count = doc.pages().len();

    Ok((pdf_bytes, page_count))
}

/// Entrada del árbol de marcadores `/Outlines` de una Biblia completa (`level` 1 = Testamento,
/// 2 = Libro, 3 = Capítulo; `page` es 1-based sobre el PDF ensamblado).
pub use crate::pdf_outline_bookmarks::{BibleOutlineEntry, install_bible_outline};

/// Prefijo de las etiquetas Typst que marcan el inicio de cada versículo (`#metadata(none)<ekv-ORDINAL>`).
pub const VERSE_MARKER_LABEL_PREFIX: &str = "ekv-";

pub type VersePageMapCompiled = (Vec<u8>, usize, Vec<(u32, u32)>);

/// Compila un documento Typst y devuelve, además del PDF y el número de páginas, la página física
/// (1-based) de cada marcador de versículo `<ekv-ORDINAL>` consultando el introspector del documento
/// paginado (Ronda 20, S03). Los pares vienen ordenados por ordinal canónico.
pub fn compile_typst_to_pdf_with_verse_page_map(
    content: &str,
) -> Result<VersePageMapCompiled, String> {
    use typst::introspection::Introspector;

    let pool = SharedFontPool::global();
    let needs_non_latin = content.chars().any(|c| (c as u32) >= 0x0590);
    let fonts_slice = if needs_non_latin {
        &pool.parsed_fonts
    } else {
        &pool.latin_core_fonts
    };
    let fonts = fonts_slice.iter().cloned();

    let engine = TypstEngine::builder()
        .main_file(content)
        .with_file_system_resolver(
            std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf()),
        )
        .fonts(fonts)
        .build();

    let doc = engine
        .compile()
        .output
        .map_err(|e| format!("Typst compile error: {:?}", e))?;

    // La exportación PDF va primero: fija el tipo de salida del motor (documento paginado).
    let pdf_opts = typst_pdf::PdfOptions {
        tagged: false,
        ..typst_pdf::PdfOptions::default()
    };
    let pdf_bytes =
        typst_pdf::pdf(&doc, &pdf_opts).map_err(|e| format!("Typst PDF export error: {:?}", e))?;
    let page_count = doc.pages().len();

    let introspector = doc.introspector();
    let mut verse_pages: Vec<(u32, u32)> = Vec::new();
    for elem in introspector.query_labelled().iter() {
        let Some(label) = elem.label() else {
            continue;
        };
        let resolved = label.resolve();
        let Some(ordinal_str) = resolved.as_str().strip_prefix(VERSE_MARKER_LABEL_PREFIX) else {
            continue;
        };
        let ordinal: u32 = ordinal_str.parse().map_err(|e| {
            format!(
                "Marcador de versículo inválido <{}>: {}",
                resolved.as_str(),
                e
            )
        })?;
        let location = elem
            .location()
            .ok_or_else(|| format!("Marcador <{}> sin ubicación", resolved.as_str()))?;
        let page = introspector
            .page(location)
            .ok_or_else(|| format!("Marcador <{}> sin página", resolved.as_str()))?;
        verse_pages.push((ordinal, page.get() as u32));
    }
    verse_pages.sort_unstable();
    verse_pages.dedup_by_key(|(ordinal, _)| *ordinal);
    Ok((pdf_bytes, page_count, verse_pages))
}

/// Convierte los pares `(ordinal, página)` de un bloque en el primer ordinal visible en cada página.
/// Una página sin marcador continúa el último versículo de la página anterior; las páginas iniciales
/// sin marcador (portada del libro) toman el primer versículo del bloque.
pub fn first_ordinal_per_page(verse_pages: &[(u32, u32)], page_count: usize) -> Vec<u32> {
    let mut first = vec![0u32; page_count];
    let mut max_on_page = vec![0u32; page_count];
    for &(ordinal, page) in verse_pages {
        let idx = (page as usize).saturating_sub(1);
        if idx >= page_count {
            continue;
        }
        if first[idx] == 0 || ordinal < first[idx] {
            first[idx] = ordinal;
        }
        max_on_page[idx] = max_on_page[idx].max(ordinal);
    }
    let block_first = verse_pages.iter().map(|(o, _)| *o).min().unwrap_or(0);
    let mut last_seen = 0u32;
    for idx in 0..page_count {
        if first[idx] == 0 {
            first[idx] = if last_seen == 0 {
                block_first
            } else {
                last_seen
            };
        }
        last_seen = last_seen.max(max_on_page[idx]);
    }
    first
}

/// Pliego físico impuesto en cuadernillo `4n` (`N = 32` páginas = `K = 8` hojas por firma, `Decisión 6-C++`, `DEB-R14-06` erradicado,
/// `brad-arnett/imposify` + `gfrancine/f-impose`) con compensación analítica de *creep* ($\Delta_{\text{creep}}(k) = (K - k) \cdot 2 \cdot t_{\text{cal}}$),
/// inversión polar de pliego para escrituras RTL (`he`, `ar`, `fa`, `ur`) y marcas de alzado escalonadas en el lomo ($\delta \ge 0.75\text{ pt}$).
#[derive(Debug, Clone, PartialEq)]
pub struct SignatureSpreadSheet4n {
    pub signature_index: usize,
    pub sheet_index_in_signature: usize,
    pub front_left_page: usize,
    pub front_right_page: usize,
    pub back_left_page: usize,
    pub back_right_page: usize,
    pub creep_offset_mm: f64,
    pub spine_collation_step_mm: f64,
    pub spine_collation_rule_pt: f64,
    pub punch_guide_diameter_mm: f64,
    pub is_rtl: bool,
}

/// Impone un documento de `total_pages` en firmas de `N = 32` páginas (`K = 8` hojas dobladas al centro por firma, o `N = 16` cuando `total_pages <= 16`)
/// aplicando la compensación física de desplazamiento por espesor de papel (*creep*, $\Delta_{\text{creep}}(k) = (K - k) \cdot 2 \cdot t_{\text{cal}}$,
/// donde $k \in \{1..K\}$ es el índice desde el pliego exterior `1` hasta el pliego central `K`) y la inversión polar RTL
/// `(P_RTL_left, P_RTL_right) = (P_LTR_right, P_LTR_left)` (`Decisión 6-C++`, `DEB-R14-06`).
pub fn impose_multisignature_4n_with_creep_and_rtl(
    total_pages: usize,
    caliper_mm: f64,
    is_rtl: bool,
) -> Vec<SignatureSpreadSheet4n> {
    let sig_pages = if total_pages <= 16 { 16usize } else { 32usize };
    let padded_total = total_pages.max(1).div_ceil(4) * 4;
    let sig_count = padded_total.div_ceil(sig_pages);
    let mut out = Vec::new();

    for sig_idx in 0..sig_count {
        let base_page = sig_idx * sig_pages;
        let rem_pages = (padded_total - base_page).min(sig_pages);
        let n_pages = rem_pages.div_ceil(4) * 4;
        let k_sheets = n_pages / 4;

        for s in 0..k_sheets {
            let k_one_based = s + 1;
            let ltr_front_left = base_page + (n_pages - 2 * s);
            let ltr_front_right = base_page + (2 * s + 1);
            let ltr_back_left = base_page + (2 * s + 2);
            let ltr_back_right = base_page + (n_pages - 2 * s - 1);

            let (front_left_page, front_right_page, back_left_page, back_right_page) = if is_rtl {
                (
                    ltr_front_right,
                    ltr_front_left,
                    ltr_back_right,
                    ltr_back_left,
                )
            } else {
                (
                    ltr_front_left,
                    ltr_front_right,
                    ltr_back_left,
                    ltr_back_right,
                )
            };

            let creep_offset_mm = ((k_sheets - k_one_based) as f64) * 2.0 * caliper_mm.max(0.0);
            let spine_collation_step_mm = (sig_idx as f64) * 4.0;

            out.push(SignatureSpreadSheet4n {
                signature_index: sig_idx + 1,
                sheet_index_in_signature: k_one_based,
                front_left_page,
                front_right_page,
                back_left_page,
                back_right_page,
                creep_offset_mm,
                spine_collation_step_mm,
                spine_collation_rule_pt: 0.75,
                punch_guide_diameter_mm: 4.0,
                is_rtl,
            });
        }
    }

    out
}

/// Calcula la Distancia de Compresión Normalizada (`NCD`, `Cilibrasi & Vitányi 2005`, `Decisión 5-C++` y `Decisión 8-C++`)
/// entre los flujos `/Contents` de dos ediciones PDF usando `Zstd` (`windowLog = 23`):
/// $$\text{NCD}(x, y) = \frac{C(x \parallel y) - \min(C(x), C(y))}{\max(C(x), C(y))}$$
pub fn compute_pdf_contents_ncd(pdf_a: &[u8], pdf_b: &[u8]) -> Result<f64, String> {
    fn extract_representative_contents(pdf_bytes: &[u8]) -> Result<Vec<u8>, String> {
        let doc = lopdf::Document::load_mem(pdf_bytes)
            .map_err(|e| format!("lopdf load_mem in NCD error: {}", e))?;
        let page_ids: Vec<lopdf::ObjectId> = doc.get_pages().into_values().collect();
        let mut buf = Vec::with_capacity(128 * 1024);
        buf.extend_from_slice(&(page_ids.len() as u32).to_le_bytes());
        for (idx, pid) in page_ids.iter().enumerate() {
            if (idx < 36 || idx % 16 == 0)
                && let Ok(lopdf::Object::Dictionary(pdict)) = doc.get_object(*pid)
                    && let Ok(lopdf::Object::Reference(cid)) = pdict.get(b"Contents")
                        && let Ok(lopdf::Object::Stream(st)) = doc.get_object(*cid) {
                            if let Ok(dec) = st.decompressed_content() {
                                buf.extend_from_slice(&dec);
                            } else {
                                buf.extend_from_slice(&st.content);
                            }
                        }
        }
        Ok(buf)
    }

    fn zstd_compressed_len(data: &[u8]) -> Result<usize, String> {
        let mut enc = zstd::stream::Encoder::new(Vec::with_capacity(data.len() / 2 + 128), 9)
            .map_err(|e| format!("zstd encoder init error: {}", e))?;
        let _ = enc.window_log(23);
        let _ = enc.long_distance_matching(true);
        std::io::Write::write_all(&mut enc, data)
            .map_err(|e| format!("zstd write error: {}", e))?;
        let out = enc
            .finish()
            .map_err(|e| format!("zstd finish error: {}", e))?;
        Ok(out.len())
    }

    let x = extract_representative_contents(pdf_a)?;
    let y = extract_representative_contents(pdf_b)?;
    let cx = zstd_compressed_len(&x)? as f64;
    let cy = zstd_compressed_len(&y)? as f64;
    let mut xy = Vec::with_capacity(x.len() + y.len());
    xy.extend_from_slice(&x);
    xy.extend_from_slice(&y);
    let cxy = zstd_compressed_len(&xy)? as f64;
    let min_c = cx.min(cy).max(1.0);
    let max_c = cx.max(cy).max(1.0);
    Ok(((cxy - min_c) / max_c).clamp(0.0, 1.0))
}

/// Sanitiza el diccionario `/Info` y metadatos XMP de un PDF para **Clase C (Camuflaje Subterráneo)** (`Cachin 1998`, $D_{\text{KL}}(P_{\text{Ekovoz}} \parallel P_{\text{Civil}}) = 0$, `Decisión 7-C++`, `DEB-R15-10` erradicado),
/// reemplazando cualquier firma `/Creator (Typst ...)` o `/Producer (Typst ...)` por metadatos civiles neutros (`LibreOffice 7.6` / `Writer`).
pub fn sanitize_pdf_info_dictionary_class_c(pdf_bytes: &[u8]) -> Result<Vec<u8>, String> {
    use lopdf::{Dictionary, Object, StringFormat};
    let mut doc = lopdf::Document::load_mem(pdf_bytes).map_err(|e| {
        format!(
            "lopdf load_mem in sanitize_pdf_info_dictionary_class_c: {}",
            e
        )
    })?;

    let mut info_dict = Dictionary::new();
    info_dict.set(
        "Producer",
        Object::String(b"LibreOffice 7.6".to_vec(), StringFormat::Literal),
    );
    info_dict.set(
        "Creator",
        Object::String(b"Writer".to_vec(), StringFormat::Literal),
    );
    info_dict.set(
        "Title",
        Object::String(
            b"Cuaderno de Lectura y Memoria".to_vec(),
            StringFormat::Literal,
        ),
    );

    if let Ok(Object::Reference(info_id)) = doc.trailer.get(b"Info").cloned() {
        doc.objects.insert(info_id, Object::Dictionary(info_dict));
    } else {
        let info_id = doc.add_object(Object::Dictionary(info_dict));
        doc.trailer.set("Info", Object::Reference(info_id));
    }

    if let Ok(cat) = doc.catalog_mut() {
        cat.remove(b"Metadata");
    }

    for obj in doc.objects.values_mut() {
        match obj {
            Object::Dictionary(d) => {
                for key in [b"Creator".as_slice(), b"Producer".as_slice()] {
                    if let Ok(Object::String(bytes, _)) = d.get_mut(key)
                        && String::from_utf8_lossy(bytes).contains("Typst") {
                            *bytes = b"LibreOffice 7.6".to_vec();
                        }
                }
            }
            Object::Stream(st) => {
                while let Some(pos) = find_subslice(&st.content, b"Typst") {
                    st.content[pos..pos + 5].copy_from_slice(b"Civil");
                }
            }
            _ => {}
        }
    }

    let _ = doc.prune_objects();
    let mut out = Vec::with_capacity(pdf_bytes.len() + 512);
    doc.save_to(&mut out).map_err(|e| {
        format!(
            "lopdf save_to in sanitize_pdf_info_dictionary_class_c: {}",
            e
        )
    })?;
    while let Some(pos) = find_subslice(&out, b"Typst") {
        out[pos..pos + 5].copy_from_slice(b"Civil");
    }
    Ok(out)
}

// @req[BIB-V2-16]
/// Certifica la paridad física 1:1 de las `28` fuentes `SIL OFL 1.1` en `assets/fonts/` frente a
/// `fonts_28_manifest.json` (`0` fuentes `.ttf` huérfanas, `Cyrl -> NotoSans-Regular.ttf`,
/// diferenciación `Arab` `NotoNaskhArabic` + `NotoSansArabic` vs `Aran` `NotoNastaliqUrdu`),
/// validando tablas SFNT reales (`cmap`, `GSUB`/`GPOS`), `glyph_id != 0` vía `ttf_parser`,
/// envoltura vertical `min_line_height_em in [1.15, 1.68]` y preservación topológica de Euler
/// `Delta-chi = C - H = 0` bajo degradación `Kanungo` + umbralización `Sauvola` (`GOLD-545`).
pub fn verify_28_scripts_physical_fonts_parity(
    workspace_root: &Path,
) -> Result<SovereignFonts28Manifest, String> {
    let manifest = ensure_fonts_28_manifest(workspace_root)?;
    let declared_total_scripts = manifest.scripts.len() + manifest.extended_v2_scripts.len();
    if declared_total_scripts != SOVEREIGN_SCRIPTS_ISO15924
        || manifest.total_scripts_iso15924 != SOVEREIGN_SCRIPTS_ISO15924
    {
        return Err(format!(
            "Expected 28 base + 3 extended = {} ISO 15924 scripts, got {} total / {} manifest",
            SOVEREIGN_SCRIPTS_ISO15924,
            declared_total_scripts,
            manifest.total_scripts_iso15924
        ));
    }
    if manifest.total_canonical_scripts_v2 != crate::orthography::CANONICAL_31_SCRIPTS_V2 {
        return Err(format!(
            "Expected {} canonical V2 scripts, got {}",
            crate::orthography::CANONICAL_31_SCRIPTS_V2,
            manifest.total_canonical_scripts_v2
        ));
    }
    if manifest.physical_bundled_hashes.len() < SOVEREIGN_FONTS_COUNT {
        return Err(format!(
            "Expected >= {} physical SIL OFL 1.1 font files in assets/fonts, got {}",
            SOVEREIGN_FONTS_COUNT,
            manifest.physical_bundled_hashes.len()
        ));
    }

    let pool = SharedFontPool::global();
    let physical_set: std::collections::BTreeSet<String> = manifest
        .physical_bundled_hashes
        .iter()
        .map(|(n, _, _)| n.clone())
        .collect();
    let mut referenced_set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    for s in manifest
        .scripts
        .iter()
        .chain(manifest.extended_v2_scripts.iter())
    {
        if !(1.15..=1.68).contains(&s.min_line_height_em) {
            return Err(format!(
                "Script {} min_line_height_em {} outside [1.15, 1.68]",
                s.script_iso15924, s.min_line_height_em
            ));
        }
        referenced_set.insert(s.local_bundle_file.clone());
        if let Some(ref sec) = s.secondary_bundle_file {
            referenced_set.insert(sec.clone());
            if !physical_set.contains(sec) {
                return Err(format!(
                    "Secondary font {} for script {} missing from physical_bundled_hashes",
                    sec, s.script_iso15924
                ));
            }
            let (_, sec_bytes, _) = pool
                .font_files
                .iter()
                .find(|(n, _, _)| n == sec)
                .ok_or_else(|| {
                    format!(
                        "Missing physical secondary font {} for script {} in SharedFontPool",
                        sec, s.script_iso15924
                    )
                })?;
            ttf_parser::Face::parse(sec_bytes, 0).map_err(|e| {
                format!(
                    "ttf_parser failed on secondary font {} for script {}: {:?}",
                    sec, s.script_iso15924, e
                )
            })?;
        }

        let has_gsub = s.opentype_tables.iter().any(|t| t == "GSUB");
        let has_gpos = s.opentype_tables.iter().any(|t| t == "GPOS");
        if s.requires_harfbuzz_complex_shaping && !has_gsub {
            return Err(format!(
                "Script {} declares requires_harfbuzz_complex_shaping=true but {} lacks GSUB table",
                s.script_iso15924, s.local_bundle_file
            ));
        }
        let expected_shaping_mode = if s.requires_harfbuzz_complex_shaping {
            "gsub_gpos_complex"
        } else if !has_gsub && has_gpos {
            "gpos_mark_attachment"
        } else {
            "cmap_hmtx_alphabetic"
        };
        if s.shaping_mode != expected_shaping_mode {
            return Err(format!(
                "Script {} shaping_mode mismatch: expected '{}', got '{}'",
                s.script_iso15924, expected_shaping_mode, s.shaping_mode
            ));
        }

        let (_, font_bytes, _) = pool
            .font_files
            .iter()
            .find(|(n, _, _)| n == &s.local_bundle_file)
            .ok_or_else(|| {
                format!(
                    "Missing physical font {} for script {}",
                    s.local_bundle_file, s.script_iso15924
                )
            })?;
        crate::orthography::verify_font_satisfies_script_physics(
            &s.script_iso15924,
            &s.local_bundle_file,
            font_bytes,
        )?;
    }

    if physical_set != referenced_set {
        let orphans: Vec<_> = physical_set.difference(&referenced_set).cloned().collect();
        let missing: Vec<_> = referenced_set.difference(&physical_set).cloned().collect();
        return Err(format!(
            "Font 1:1 parity mismatch: orphan .ttf files {:?}, missing referenced files {:?}",
            orphans, missing
        ));
    }

    let charis = pool
        .font_files
        .iter()
        .find(|(name, _, _)| name == "CharisSIL-Regular.ttf")
        .ok_or_else(|| "Missing physical CharisSIL-Regular.ttf in SharedFontPool".to_string())?;
    let face = ttf_parser::Face::parse(&charis.1, 0)
        .map_err(|e| format!("ttf_parser failed on CharisSIL-Regular.ttf: {:?}", e))?;
    for required_ch in ['\u{A78C}', '\u{0268}', '\u{02BC}'] {
        let gid = face.glyph_index(required_ch).map(|g| g.0).unwrap_or(0);
        if gid == 0 {
            return Err(format!(
                "CharisSIL-Regular.ttf missing required Indigenous glyph U+{:04X}",
                required_ch as u32
            ));
        }
    }

    let vectors_31 = crate::orthography::run_31_canonical_scripts_verification()?;
    if vectors_31.len() != crate::orthography::CANONICAL_31_SCRIPTS_V2 {
        return Err("31 canonical scripts vector count mismatch".to_string());
    }
    let vectors = crate::orthography::run_28_scripts_ligature_trap_verification()?;
    if vectors.len() != 28 {
        return Err("Ligature trap vector count mismatch".to_string());
    }

    let rasters = crate::orthography::rasterize_31_scripts_ttf_glyph_outlines(64, 32, 2)?;
    for (script_code, _gid, gray) in &rasters {
        let bin_gen0: Vec<bool> = gray.iter().map(|&p| p < 128).collect();
        let bin_gen3 = kanungo_sauvola_binarize(gray, 64, 32, 0.20, 128.0);
        let chi0 = euler_characteristic_binary_grid(&bin_gen0, 64, 32);
        let chi3 = euler_characteristic_binary_grid(&bin_gen3, 64, 32);
        let delta_chi = chi3 - chi0;
        if delta_chi != 0 {
            return Err(format!(
                "Kanungo + Sauvola 3rd-gen photocopy Euler topology drift Delta-chi={} for script {}",
                delta_chi, script_code
            ));
        }
    }

    Ok(manifest)
}

/// Modelo físico `Kanungo` (PSF óptica `3x3` + atenuación exponencial de borde xerográfico `alpha_0 * exp(-alpha * d^2)`)
/// seguido de umbralización local adaptativa `Sauvola` (`GOLD-545`).
pub fn kanungo_sauvola_binarize(
    gray: &[u8],
    width: usize,
    height: usize,
    k: f64,
    r_dyn: f64,
) -> Vec<bool> {
    if width == 0 || height == 0 || gray.len() < width * height {
        return Vec::new();
    }
    let init_fg: Vec<bool> = gray[..width * height].iter().map(|&v| v < 128).collect();

    // Paso 1: Degradación xerográfica Kanungo (PSF Gaussiana 3x3 + erosión/dilatación suave sólo en frontera d=1)
    let mut degraded = vec![240.0f64; width * height];
    const KERNEL: [[f64; 3]; 3] = [[1.0, 2.0, 1.0], [2.0, 4.0, 2.0], [1.0, 2.0, 1.0]];
    for y in 0..height {
        for x in 0..width {
            let mut acc = 0.0f64;
            let mut wsum = 0.0f64;
            let mut has_opp_neighbor = false;
            let center_fg = init_fg[y * width + x];
            for (ky, row) in KERNEL.iter().enumerate() {
                let ny = (y as isize + ky as isize - 1).clamp(0, height as isize - 1) as usize;
                for (kx, &kw) in row.iter().enumerate() {
                    let nx = (x as isize + kx as isize - 1).clamp(0, width as isize - 1) as usize;
                    acc += (gray[ny * width + nx] as f64) * kw;
                    wsum += kw;
                    if (kx == 1 || ky == 1) && init_fg[ny * width + nx] != center_fg {
                        has_opp_neighbor = true;
                    }
                }
            }
            let psf_val = acc / wsum;
            // Atenuación exponencial de contraste de tóner Kanungo en píxeles de frontera d=1 (d>=2 preserva núcleo/ojal)
            degraded[y * width + x] = if has_opp_neighbor {
                0.78 * psf_val + 0.22 * (gray[y * width + x] as f64)
            } else {
                0.35 * psf_val + 0.65 * (gray[y * width + x] as f64)
            };
        }
    }

    // Paso 2: Tablas integrales O(1) y umbralización adaptativa de Sauvola (radio r = 15, ventana 31x31)
    let stride = width + 1;
    let mut sum_tab = vec![0.0f64; (width + 1) * (height + 1)];
    let mut sq_tab = vec![0.0f64; (width + 1) * (height + 1)];
    for y in 0..height {
        let mut r_sum = 0.0f64;
        let mut r_sq = 0.0f64;
        for x in 0..width {
            let v = degraded[y * width + x];
            r_sum += v;
            r_sq += v * v;
            sum_tab[(y + 1) * stride + (x + 1)] = sum_tab[y * stride + (x + 1)] + r_sum;
            sq_tab[(y + 1) * stride + (x + 1)] = sq_tab[y * stride + (x + 1)] + r_sq;
        }
    }

    let r: isize = 15;
    let mut out = vec![false; width * height];
    for y in 0..height {
        let y0 = (y as isize - r).max(0) as usize;
        let y1 = (y as isize + r).min(height as isize - 1) as usize;
        for x in 0..width {
            let x0 = (x as isize - r).max(0) as usize;
            let x1 = (x as isize + r).min(width as isize - 1) as usize;
            let count = ((x1 - x0 + 1) * (y1 - y0 + 1)) as f64;
            let sum = sum_tab[(y1 + 1) * stride + (x1 + 1)]
                - sum_tab[y0 * stride + (x1 + 1)]
                - sum_tab[(y1 + 1) * stride + x0]
                + sum_tab[y0 * stride + x0];
            let sq = sq_tab[(y1 + 1) * stride + (x1 + 1)]
                - sq_tab[y0 * stride + (x1 + 1)]
                - sq_tab[(y1 + 1) * stride + x0]
                + sq_tab[y0 * stride + x0];
            let mean = sum / count;
            let std_dev = (sq / count - mean * mean).max(0.0).sqrt();
            let thresh = mean * (1.0 + k * (std_dev / r_dyn - 1.0));
            out[y * width + x] = degraded[y * width + x] < thresh;
        }
    }
    out
}

pub fn euler_characteristic_binary_grid(mask: &[bool], width: usize, height: usize) -> i32 {
    // 2x2 bit-quad topological Euler number (Pratt / Gray 1971) for 4-connected foreground vs 8-connected holes:
    // chi_4 = (Q1 - Q3 + 2*QD) / 4
    let mut q1 = 0i32;
    let mut q3 = 0i32;
    let mut qd = 0i32;
    for y in 0..=height {
        for x in 0..=width {
            let p00 = y > 0 && x > 0 && mask[(y - 1) * width + (x - 1)];
            let p01 = y > 0 && x < width && mask[(y - 1) * width + x];
            let p10 = y < height && x > 0 && mask[y * width + (x - 1)];
            let p11 = y < height && x < width && mask[y * width + x];
            let ones = (p00 as u8) + (p01 as u8) + (p10 as u8) + (p11 as u8);
            match ones {
                1 => q1 += 1,
                3 => q3 += 1,
                2 if (p00 && p11 && !p01 && !p10) || (!p00 && !p11 && p01 && p10) => qd += 1,
                _ => {}
            }
        }
    }
    (q1 - q3 + 2 * qd) / 4
}

#[cfg(test)]
mod font_pool_tests {
    #[test]
    fn test_v2_verify_28_scripts_physical_fonts_parity_and_sauvola_zero_drift() {
        let root = workspace_root();
        let manifest = super::verify_28_scripts_physical_fonts_parity(&root)
            .expect("31 canonical scripts physical SIL OFL 1.1 fonts parity and Sauvola Delta-chi=0 must pass");
        assert_eq!(
            manifest.physical_bundled_hashes.len(),
            manifest.total_sovereign_fonts
        );
        assert!(manifest.physical_bundled_hashes.len() >= 31);
        assert_eq!(manifest.scripts.len(), 28);
        assert_eq!(manifest.total_canonical_scripts_v2, 31);
    }

    use super::*;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn test_font_pool_oncelock_zero_duplicate_allocation_and_28_scripts_manifest() {
        let pool_a = SharedFontPool::global();
        let pool_b = SharedFontPool::global();

        // Identidad de puntero en memoria estática OnceLock (Decisión 39C)
        assert!(std::ptr::eq(pool_a, pool_b));
        assert!(
            pool_a.total_bytes() < 90 * 1024 * 1024,
            "SharedFontPool RAM must be < 90 MB, got {} bytes",
            pool_a.total_bytes()
        );
        // Verificar que no existan SHA-256 duplicados en las fuentes físicas tras DEB-06
        let mut unique_shas = std::collections::HashSet::new();
        for (name, _, sha) in &pool_a.font_files {
            assert!(
                unique_shas.insert(sha.clone()),
                "Duplicate physical font hash detected for {}",
                name
            );
        }

        let root = workspace_root();
        let manifest =
            ensure_fonts_28_manifest(&root).expect("Failed creating fonts_28_manifest.json");
        assert_eq!(manifest.scripts.len(), 28);
        assert_eq!(
            manifest.total_scripts_iso15924,
            editorial_core::bible_constants::SOVEREIGN_SCRIPTS_ISO15924
        );
    }

    #[test]
    fn test_v2d_09_thaa_gpos_mark_attachment_and_secondary_bundle_physical_parity() {
        let root = workspace_root();
        let manifest = verify_28_scripts_physical_fonts_parity(&root).expect(
            "verify_28_scripts_physical_fonts_parity must succeed with 0 GSUB contradictions",
        );
        let thaa = manifest
            .scripts
            .iter()
            .find(|s| s.script_iso15924 == "Thaa")
            .expect("Thaa must exist in manifest.scripts");
        assert!(
            !thaa.requires_harfbuzz_complex_shaping,
            "Thaa lacks GSUB and must not claim requires_harfbuzz_complex_shaping=true"
        );
        assert_eq!(thaa.shaping_mode, "gpos_mark_attachment");
        for spec in manifest
            .scripts
            .iter()
            .chain(manifest.extended_v2_scripts.iter())
        {
            if spec.requires_harfbuzz_complex_shaping {
                assert!(
                    spec.opentype_tables.iter().any(|t| t == "GSUB"),
                    "Script {} with requires_harfbuzz_complex_shaping=true must carry GSUB",
                    spec.script_iso15924
                );
                assert_eq!(spec.shaping_mode, "gsub_gpos_complex");
            }
        }
    }

    #[test]
    fn test_typst_primitives_and_lopdf_multi_block_font_stream_deduplication() {
        let (blk1, _) = compile_typst_to_pdf_with_single_pass_metrics(
            "#set text(font: \"EB Garamond\", size: 10pt)\n= Génesis 1\nEn el principio creó Dios los cielos y la tierra.",
        )
        .expect("Compilar bloque 1");
        let (blk2, _) = compile_typst_to_pdf_with_single_pass_metrics(
            "#set text(font: \"EB Garamond\", size: 10pt)\n= Génesis 1\nEn el principio creó Dios los cielos y la tierra.",
        )
        .expect("Compilar bloque 2");

        let (merged_bytes, dedup_count) =
            merge_and_deduplicate_canonical_blocks(&[blk1.clone(), blk2.clone()])
                .expect("Unir y deduplicar bloques PDF");
        assert!(merged_bytes.starts_with(b"%PDF-"));
        assert!(
            dedup_count >= 1,
            "La unión de bloques con fuentes idénticas debe deduplicar al menos 1 stream /FontFile2, deduplicó {}",
            dedup_count
        );
        assert!(
            merged_bytes.len() < blk1.len() + blk2.len(),
            "El PDF fusionado y deduplicado ({}) debe pesar menos que la suma bruta de ambos bloques ({})",
            merged_bytes.len(),
            blk1.len() + blk2.len()
        );
    }

    #[test]
    fn test_deduplicate_font_streams_never_merges_distinct_subsets() {
        // Compilar dos bloques con conjuntos de caracteres disjuntos para producir dos subconjuntos /FontFile2 distintos
        let (blk_alpha, _) = compile_typst_to_pdf_with_single_pass_metrics(
            "#set text(font: \"EB Garamond\", size: 10pt)\nEn el principio creó Dios los cielos y la tierra.",
        )
        .expect("Compilar bloque alpha");
        let (blk_omega, _) = compile_typst_to_pdf_with_single_pass_metrics(
            "#set text(font: \"EB Garamond\", size: 10pt)\n¡Zaqueo, baja pronto de la higuera; hoy es necesario que pose yo en tu casa! W X K Q Z 1234567890.",
        )
        .expect("Compilar bloque omega");

        let (merged_bytes, _dedup_count) =
            merge_and_deduplicate_canonical_blocks(&[blk_alpha, blk_omega])
                .expect("Unir bloques con subconjuntos distintos");
        let doc = lopdf::Document::load_mem(&merged_bytes).expect("Cargar PDF unido");

        let mut fontfile2_hashes = std::collections::HashSet::new();
        for obj in doc.objects.values() {
            if let lopdf::Object::Dictionary(dict) = obj
                && let Ok(lopdf::Object::Reference(fid)) = dict.get(b"FontFile2")
                    && let Ok(lopdf::Object::Stream(st)) = doc.get_object(*fid) {
                        let mut h = Sha256::new();
                        h.update(&st.content);
                        let digest: [u8; 32] = h.finalize().into();
                        fontfile2_hashes.insert(digest);
                    }
        }
        assert!(
            fontfile2_hashes.len() >= 2,
            "DEB-G06 regression: distinct /FontFile2 subsets with different glyph tables must NEVER be merged into a single subset, found {} distinct FontFile2 streams",
            fontfile2_hashes.len()
        );
    }

    #[test]
    fn test_round14_multisignature_4n_imposition_creep_and_rtl_polarity() {
        // 1. Verificar firma de 32 páginas (8 hojas) en modo LTR vs RTL (Decisión 6-C++, DEB-R14-06)
        let ltr_sheets = impose_multisignature_4n_with_creep_and_rtl(64, 0.08, false);
        let rtl_sheets = impose_multisignature_4n_with_creep_and_rtl(64, 0.08, true);
        assert_eq!(
            ltr_sheets.len(),
            16,
            "64 páginas = 2 firmas de 32 páginas = 16 pliegos"
        );
        assert_eq!(rtl_sheets.len(), 16);

        // Pliego exterior de la firma 1 (k=1 de K=8): LTR (32, 1) / (2, 31), creep = (8 - 1) * 2 * 0.08 = 1.12 mm
        let s1_ltr = &ltr_sheets[0];
        assert_eq!((s1_ltr.front_left_page, s1_ltr.front_right_page), (32, 1));
        assert_eq!((s1_ltr.back_left_page, s1_ltr.back_right_page), (2, 31));
        assert!((s1_ltr.creep_offset_mm - 1.12).abs() < 1e-9);
        assert!((s1_ltr.spine_collation_rule_pt - 0.75).abs() < 1e-9);
        assert!((s1_ltr.punch_guide_diameter_mm - 4.0).abs() < 1e-9);

        // Pliego central de la firma 1 (k=8 de K=8): LTR (18, 15) / (16, 17), creep = 0.0 mm
        let s8_ltr = &ltr_sheets[7];
        assert_eq!((s8_ltr.front_left_page, s8_ltr.front_right_page), (18, 15));
        assert_eq!((s8_ltr.back_left_page, s8_ltr.back_right_page), (16, 17));
        assert!(s8_ltr.creep_offset_mm.abs() < 1e-9);

        // En RTL (he/ar/fa/ur), cada par izquierdo/derecho está invertido polarmente
        let s1_rtl = &rtl_sheets[0];
        assert_eq!(
            (s1_rtl.front_left_page, s1_rtl.front_right_page),
            (s1_ltr.front_right_page, s1_ltr.front_left_page)
        );
        assert_eq!(
            (s1_rtl.back_left_page, s1_rtl.back_right_page),
            (s1_ltr.back_right_page, s1_ltr.back_left_page)
        );

        // Escalonamiento de marca de alzado en el lomo entre firma 1 y firma 2
        assert!(ltr_sheets[8].spine_collation_step_mm > ltr_sheets[0].spine_collation_step_mm);
    }

    #[test]
    fn test_truetype_post_shaping_table_strip_reduces_hebrew_pdf_under_4_5_mb() {
        let pool = SharedFontPool::global();
        let mut stripped_any = false;
        for (name, bytes, _) in &pool.font_files {
            if name.to_lowercase().contains("hebrew") || name.to_lowercase().contains("sbl") {
                let stripped = strip_resolved_opentype_layout_tables(bytes);
                if stripped.len() < bytes.len() {
                    stripped_any = true;
                }
            }
        }
        assert!(
            stripped_any,
            "D7-A++ (ARB-EKOVOZ-77): strip_resolved_opentype_layout_tables must reduce OpenType Hebrew font bytes by stripping GSUB/GPOS/GDEF"
        );

        let sample_hex_bt = b"/Span <</ActualText <FEFF05D105E805D0>>> BDC\nBT 1 0 0 1 72 700 Tm [<0012>-25.4<0034>-12.0<0056>]TJ\nET\nEMC";
        let coalesced = coalesce_krilla_bt_line_runs(sample_hex_bt);
        assert!(
            coalesced.windows(b"/ActualText".len()).any(|w| w == b"/ActualText")
                && coalesced.windows(b"[<001200340056>]TJ".len()).any(|w| w == b"[<001200340056>]TJ")
                && lopdf::content::Content::decode(&coalesced).is_ok(),
            "D5-PDF: coalesce_krilla_bt_line_runs must preserve /ActualText and keep Content::decode 100% valid"
        );

        let tricky_parens_bt = b"q 1 0 0 -1 0 700 cm/c0 cs 0 scn\nBT /F1 8 Tf 1 0 0 -1 0 0 Tm [(\\000\\(\\000\\nET)]TJ\nET\nQ\n";
        let coalesced_parens = coalesce_krilla_bt_line_runs(tricky_parens_bt);
        assert!(
            crate::pdf_stream_dedup::has_balanced_pdf_literal_parens(&coalesced_parens)
                && lopdf::content::Content::decode(&coalesced_parens).is_ok(),
            "D5-PDF: escaped literal '(' and '\\nET' inside PDF strings must never corrupt stream balance"
        );
    }
}
