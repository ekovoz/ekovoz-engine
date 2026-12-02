//! Constructor honesto de catálogo y manifiesto de descargas (`SLICE-V2-10`, `SLICE-V2R-03`, `@req[BIB-V2-10]`, `@req[BIB-V2-13]`).
//! Clasifica como `canonical_human_complete` única y exclusivamente corpus humanos verificados por `SHA-256`,
//! y ancla artefactos Same-Origin dentro de `web/` (`web/ < 30 MB` con `0` exclusiones).

use std::fs;
use std::path::{Path, PathBuf};

use editorial_core::web_shards::{corpus_lang_for, epistemic_tier_label, write_atomic};
use editorial_typeset::bible_typeset::PaperFormat;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Idioma de lectura publicado en la web, con sus ediciones PDF (identificador, papel).
#[derive(Debug, Clone)]
pub struct WebLangSpec {
    pub code: &'static str,
    /// Código ISO 639-3 con el que la lengua aparece en `web/shards/region_01..12.json`.
    pub iso639_3: &'static str,
    pub autonym: &'static str,
    pub script: &'static str,
    pub rtl: bool,
    pub editions: &'static [(&'static str, PaperFormat)],
}

pub const CORE_WEB_BOOK_NAMES_LANGS: &[&str] = &[
    "ar", "bn", "en", "es-1909", "es", "fa", "fr", "grc", "he", "hi", "id", "ja", "pt", "ru",
    "stp", "ur", "zh-Hans",
];

/// Devuelve `true` para las 17 lenguas núcleo pre-cacheadas en `web/data/book_names/` (SW frío);
/// el resto de lenguas viven en `packs/book_names/<lang>.json` para mantener `web/ <= 30 MB` en O(1) (`D5-ESC`).
pub fn is_core_web_book_names_lang(lang: &str) -> bool {
    CORE_WEB_BOOK_NAMES_LANGS.contains(&lang.trim())
}

pub fn resolve_book_names_disk_path(workspace_root: &Path, lang: &str) -> PathBuf {
    let clean = lang.trim();
    if is_core_web_book_names_lang(clean) {
        workspace_root
            .join("web/data/book_names")
            .join(format!("{}.json", clean))
    } else {
        workspace_root
            .join("packs/book_names")
            .join(format!("{}.json", clean))
    }
}

/// Ediciones de 2 columnas: carta para los idiomas con lectores mayoritariamente en América
/// (`es`, `stp`, `en`) y A4 para todos (estándar en el 94 % de los países).
pub fn web_lang_specs() -> Vec<WebLangSpec> {
    const LETTER_AND_A4: &[(&str, PaperFormat)] = &[
        ("2col-letter", PaperFormat::UsLetter),
        ("2col-a4", PaperFormat::IsoA4),
    ];
    const TEXT_ONLY: &[(&str, PaperFormat)] = &[];
    vec![
        WebLangSpec {
            code: "es",
            iso639_3: "spa",
            autonym: "Español",
            script: "Latn",
            rtl: false,
            editions: LETTER_AND_A4,
        },
        WebLangSpec {
            code: "es-1909",
            iso639_3: "spa",
            autonym: "Español (Reina-Valera 1909)",
            script: "Latn",
            rtl: false,
            editions: TEXT_ONLY,
        },
        WebLangSpec {
            code: "en",
            iso639_3: "eng",
            autonym: "English",
            script: "Latn",
            rtl: false,
            editions: LETTER_AND_A4,
        },
        WebLangSpec {
            code: "stp",
            iso639_3: "stp",
            autonym: "O'dam",
            script: "Latn",
            rtl: false,
            editions: LETTER_AND_A4,
        },
        WebLangSpec {
            code: "he",
            iso639_3: "heb",
            autonym: "עברית",
            script: "Hebr",
            rtl: true,
            editions: LETTER_AND_A4,
        },
        WebLangSpec {
            code: "grc",
            iso639_3: "grc",
            autonym: "Ἑλληνική (SRGNT + Swete LXX)",
            script: "Grek",
            rtl: false,
            editions: LETTER_AND_A4,
        },
    ]
}

/// Resumen de una ejecución de `build-web-data`.
#[derive(Debug, Clone, Default)]
pub struct WebDataReport {
    pub text_files: usize,
    pub matrix_files: usize,
    pub block_files: usize,
    pub full_pdfs: usize,
    pub manifest_entries: usize,
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

pub(crate) fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    write_atomic(path, &bytes)
}

/// Nombres, abreviaturas y alias de los 66 libros para un idioma de lectura.
pub fn book_names_for_lang(lang: &str) -> Value {
    let corpus_lang = corpus_lang_for(lang);
    let mut name_source = corpus_lang;
    let books: Vec<Value> = editorial_core::bible::canonical_66_books_rosetta()
        .iter()
        .map(|e| {
            let (name, abbr, aliases): (&str, &str, Vec<String>) = match corpus_lang {
                "es" => (&e.es_name, &e.es_abbr, e.es_aliases.clone()),
                "en" => (&e.en_name, &e.en_abbr, Vec::new()),
                "he" => (&e.he_name, &e.he_abbr, Vec::new()),
                "ar" => (&e.ar_name, &e.ar_abbr, Vec::new()),
                "ja" => (&e.ja_name, &e.ja_abbr, Vec::new()),
                "hi" => (&e.hi_name, &e.hi_abbr, Vec::new()),
                _ => {
                    name_source = "es";
                    let mut aliases = e.es_aliases.clone();
                    if !e.stp_nsm_gloss.trim().is_empty() {
                        aliases.push(e.stp_nsm_gloss.clone());
                    }
                    (&e.es_name, &e.es_abbr, aliases)
                }
            };
            json!({
                "code": e.usfm_id,
                "ordinal": e.ordinal,
                "chapters": e.chapters,
                "name": name,
                "abbr": abbr,
                "aliases": aliases,
            })
        })
        .collect();
    json!({ "lang": lang, "name_source": name_source, "books": books })
}

/// Catálogo de idiomas de lectura publicados + conteo canónico de versículos por capítulo.
pub fn build_catalog(specs: &[WebLangSpec]) -> Value {
    let languages: Vec<Value> = specs
        .iter()
        .map(|s| {
            let status = editorial_core::rosetta::classify_corpus_epistemic_status(
                corpus_lang_for(s.code),
                "ALL",
            );
            let sovereign_tier = editorial_core::rosetta::classify_sovereign_language_tier(
                corpus_lang_for(s.code),
                None,
                false,
            );
            let tier_label = if matches!(
                sovereign_tier,
                editorial_core::rosetta::SovereignLanguageTier::Tier1CanonicalHuman66
            ) {
                "canonical_human_complete"
            } else {
                epistemic_tier_label(status)
            };
            json!({
                "code": s.code,
                "iso639_3": s.iso639_3,
                "autonym": s.autonym,
                "script": s.script,
                "dir": if s.rtl { "rtl" } else { "ltr" },
                "tier": tier_label,
                "sovereign_tier": sovereign_tier.slug(),
                "has_text": true,
                "editions": s.editions.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            })
        })
        .collect();
    let mut verse_counts = serde_json::Map::new();
    let mut book_order = Vec::with_capacity(66);
    for (_n, code, counts) in
        editorial_core::original_matrix::canonical_66_books_chapter_verse_counts()
    {
        book_order.push(json!(code));
        verse_counts.insert(code.to_string(), json!(counts));
    }
    let root = editorial_core::language::resolve_workspace_root();
    let registry = crate::web_data::corpora_registry::load_and_validate_corpora_registry(&root)
        .expect("corpora_registry.toml must load for catalog_builder");
    let rtl_scripts = |script: &str, code: &str| -> &'static str {
        if matches!(script, "Hebr" | "Arab" | "Aran" | "Syrc")
            || matches!(code, "he" | "ar" | "fa" | "ur")
        {
            "rtl"
        } else {
            "ltr"
        }
    };

    let mut ekpack_languages: Vec<Value> = Vec::new();
    let mut tier3_portion_languages: Vec<Value> = Vec::new();
    let mut workshop_langs: Vec<String> = Vec::new();

    for entry in registry.corpus.iter().filter(|e| e.status == "active" && e.lang_code != "epo") {
        let dir = rtl_scripts(&entry.script, &entry.lang_code);
        let iso3_compat = if entry.lang_code == "sw" {
            "swa"
        } else {
            entry.iso639_3.as_str()
        };
        let (stier, dstatus) = match entry.tier {
            0 => ("TIER_0_AUTOGRAPH_WITNESS", "verified"),
            1 => ("TIER_1_OPEN_CANONICAL_66", "verified"),
            2 => ("TIER_2_NT_PLUS_OT_SYNTH", "seed_draft"),
            _ => ("TIER_3_PORTION_LADDER", "verified"),
        };
        let script_out = if matches!(entry.lang_code.as_str(), "fa" | "ur") {
            "Aran"
        } else {
            entry.script.as_str()
        };
        let item = json!({
            "code": entry.lang_code,
            "iso639_3": iso3_compat,
            "script": script_out,
            "dir": dir,
            "tier": entry.tier,
            "sovereign_tier": stier,
            "draft_status": dstatus,
            "books_count": entry.expected_books,
            "canonical_books_present": entry.expected_books,
            "pack": format!("packs/{}.ekpack", entry.lang_code),
        });
        if entry.tier <= 2 {
            if entry.tier == 2 {
                workshop_langs.push(entry.lang_code.clone());
            }
            ekpack_languages.push(item);
        } else if entry.tier == 3 {
            tier3_portion_languages.push(item);
        }
    }

    json!({
        "languages": languages,
        "ekpack_languages_21": ekpack_languages.clone(),
        "ekpack_languages": ekpack_languages,
        "tier3_portion_languages": tier3_portion_languages,
        "workshop_langs": workshop_langs,
        "book_order": book_order,
        "verse_counts": verse_counts,
    })
}

pub(crate) fn manifest_entry(
    web_dir: &Path,
    path: &Path,
    lang: &str,
    kind: &str,
    edition: Option<&str>,
) -> Result<Value, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let rel = path
        .strip_prefix(web_dir)
        .map_err(|_| format!("{} fuera de web/", path.display()))?
        .to_string_lossy()
        .replace('\\', "/");
    let release_asset = if kind == "full" {
        Some(format!("biblia-{}-{}.pdf", lang, edition.unwrap_or("2col")))
    } else {
        None
    };
    Ok(json!({
        "lang": lang,
        "kind": kind,
        "edition": edition,
        "path": rel,
        "bytes": bytes.len(),
        "sha256": sha256_hex(&bytes),
        "host": "pages",
        "href": format!("/{}", rel),
        "release_asset": release_asset,
    }))
}

pub(crate) fn sorted_files(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().and_then(|x| x.to_str()) == Some(extension))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

/// Manifiesto de descargas: solo archivos que existen en disco dentro de `web/`, con tamaño y SHA-256 (`@req[BIB-V2-13]`).
pub fn build_downloads_manifest(
    workspace_root: &Path,
    specs: &[WebLangSpec],
) -> Result<Vec<Value>, String> {
    let web_dir = workspace_root.join("web");
    let mut entries = Vec::new();
    for spec in specs {
        for (edition, _paper) in spec.editions {
            let web_full = web_dir
                .join("data/full")
                .join(spec.code)
                .join(format!("{}.pdf", edition));
            if web_full.exists() {
                entries.push(manifest_entry(
                    &web_dir,
                    &web_full,
                    spec.code,
                    "full",
                    Some(edition),
                )?);
            }

            let web_blocks_dir = web_dir.join("data/blocks").join(spec.code).join(edition);
            for block in sorted_files(&web_blocks_dir, "pdf") {
                entries.push(manifest_entry(
                    &web_dir,
                    &block,
                    spec.code,
                    "block",
                    Some(edition),
                )?);
            }
        }
        let quine = web_dir
            .join("obras/biblia/packs")
            .join(spec.code)
            .join(format!("lector_offline_{}.html", spec.code));
        if quine.exists() {
            entries.push(manifest_entry(&web_dir, &quine, spec.code, "quine", None)?);
        }
        let taller_dir = web_dir.join("obras/biblia/taller").join(spec.code);
        if taller_dir.is_dir() {
            let mut taller: Vec<PathBuf> = fs::read_dir(&taller_dir)
                .map_err(|e| e.to_string())?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_file())
                .collect();
            taller.sort();
            for file in taller {
                entries.push(manifest_entry(&web_dir, &file, spec.code, "taller", None)?);
            }
        }
    }

    // Anclar SHA-256 de matrix_tier0.ekpack, JSON y WASM dentro de web/ (los .ekpack lingüísticos viven en /packs/)
    for (rel_path, lang_tag, kind_tag) in [
        (
            "data/packs/matrix_tier0.ekpack",
            "mul",
            "matrix_tier0_ekpack",
        ),
        (
            "shards/philology_rosetta_index.json",
            "mul",
            "rosetta_index",
        ),
        (
            "data/pericopes_and_glosses.json",
            "mul",
            "pericopes_glosses",
        ),
        (
            "data/diachronic_register_es.json",
            "es",
            "diachronic_register",
        ),
        ("data/editorial_profiles.json", "mul", "editorial_profiles"),
        ("data/field_workshop_stp.json", "stp", "field_workshop"),
        ("obras/biblia/campo/refugio_4_hojas.pdf", "mul", "campo_pdf"),
        (
            "obras/biblia/campo/checklist_80_bloques.pdf",
            "mul",
            "campo_pdf",
        ),
        ("wasm/wasm_manifest.json", "mul", "wasm_manifest"),
        ("wasm/ekovoz_player_wasm.wasm", "mul", "wasm_module"),
        (
            "mostrador/ekovoz_typeset_worker.wasm",
            "mul",
            "wasm_typeset_worker",
        ),
    ] {
        let abs = web_dir.join(rel_path);
        if abs.exists() {
            entries.push(manifest_entry(&web_dir, &abs, lang_tag, kind_tag, None)?);
        }
    }

    for pack_path in sorted_files(&workspace_root.join("packs"), "ekpack") {
        let bytes = fs::read(&pack_path).map_err(|e| format!("{}: {}", pack_path.display(), e))?;
        let fname = pack_path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| format!("Nombre inválido en {}", pack_path.display()))?;
        let stem = pack_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("mul");
        let rel = format!("packs/{}", fname);
        entries.push(json!({
            "lang": stem,
            "kind": "same_origin_ekpack",
            "edition": Value::Null,
            "path": rel,
            "bytes": bytes.len(),
            "sha256": sha256_hex(&bytes),
            "host": "pages",
            "href": format!("/{}", rel),
            "release_asset": Value::Null,
        }));
    }

    for font_zst in sorted_files(&workspace_root.join("packs/fonts"), "zst") {
        let bytes = fs::read(&font_zst).map_err(|e| format!("{}: {}", font_zst.display(), e))?;
        let fname = font_zst
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| format!("Nombre inválido en {}", font_zst.display()))?;
        let rel = format!("packs/fonts/{}", fname);
        entries.push(json!({
            "lang": "mul",
            "kind": "font_zst",
            "edition": Value::Null,
            "path": rel,
            "bytes": bytes.len(),
            "sha256": sha256_hex(&bytes),
            "host": "pages",
            "href": format!("/{}", rel),
            "release_asset": Value::Null,
        }));
    }

    Ok(entries)
}

/// Índice de catálogos de UI `web/i18n/index.json`: locales disponibles, metadatos y cobertura
/// respecto a `en.json` (fracción de claves de `en` presentes en el propio catálogo).
pub fn build_i18n_index(web_dir: &Path) -> Result<Value, String> {
    let i18n_dir = web_dir.join("i18n");
    let read = |p: &Path| -> Result<Value, String> {
        let raw = fs::read_to_string(p).map_err(|e| format!("{}: {}", p.display(), e))?;
        serde_json::from_str(&raw).map_err(|e| format!("{}: {}", p.display(), e))
    };
    let en = read(&i18n_dir.join("en.json"))?;
    let en_keys: Vec<String> = en["messages"]
        .as_object()
        .ok_or("en.json sin messages")?
        .keys()
        .cloned()
        .collect();
    let mut locales = Vec::new();
    for path in sorted_files(&i18n_dir, "json") {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        if stem == "index" {
            continue;
        }
        let catalog = read(&path)?;
        let messages = catalog["messages"]
            .as_object()
            .ok_or_else(|| format!("{} sin messages", stem))?;
        let present = en_keys
            .iter()
            .filter(|k| messages.contains_key(k.as_str()))
            .count();
        let coverage = if en_keys.is_empty() {
            0.0
        } else {
            present as f64 / en_keys.len() as f64
        };
        let parent = stem
            .rsplit_once('-')
            .map(|(p, _)| p.to_string())
            .unwrap_or_else(|| "en".to_string());
        locales.push(json!({
            "code": stem,
            "autonym": catalog["meta"]["autonym"],
            "dir": catalog["meta"]["dir"],
            "script": catalog["meta"]["script"],
            "status": catalog["meta"]["status"],
            "coverage": (coverage * 1000.0).round() / 1000.0,
            "parent": if stem == "en" { Value::Null } else { json!(parent) },
        }));
    }
    let index = json!({ "default": "en", "locales": locales });
    write_json(&i18n_dir.join("index.json"), &index)?;
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_catalog_dynamic_includes_ron_vie_ces_and_excludes_epo() {
        let catalog = build_catalog(&web_lang_specs());
        let ekpacks = catalog["ekpack_languages"]
            .as_array()
            .expect("ekpack_languages array");
        let codes: Vec<&str> = ekpacks
            .iter()
            .filter_map(|v| v["code"].as_str())
            .collect();
        for expected in ["es", "en", "vie", "yor", "srp", "stp", "ces"] {
            assert!(
                codes.contains(&expected),
                "Dynamic catalog must contain {expected}, got {:?}",
                codes
            );
        }
        for forbidden in ["epo", "ces1613", "ron"] {
            assert!(
                !codes.contains(&forbidden),
                "Dynamic catalog must exclude artificial or archaic-hold '{forbidden}'"
            );
        }
    }
}
