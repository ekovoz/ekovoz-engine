//! Catálogo declarativo tipológico, acróstico y de scripts ISO 15924 (`D6-HRV2`, `D7-HRV2`, `D9-HRV2`, `SLICE-EKO-HRV2-07`).
//! Centraliza:
//! 1. Mapeo de las 266 familias SIL/Glottolog (`iso639_3_living_7164.tsv`) -> `EntropyClass` desde `typology_bounds.toml`.
//! 2. Tabla cerrada de los 14 capítulos acrósticos alfabéticos hebreos del canon (`PSA.9,10,25,34,37,111,112,119,145`, `LAM.1..4`, `PRO.31`).
//! 3. Normalizador único `normalize_declared_iso15924_script` (`"Latin"` -> `"Latn"`, `"Code for uncoded script"` / `"Zzzz"` -> `None`).

use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, RwLock};
use std::time::UNIX_EPOCH;

static RAW_TYPOLOGY_BOUNDS_TOML: &str =
    include_str!("../../../../obras/biblia/indices/typology_bounds.toml");
static RAW_LIVING_ISO_TSV: &str =
    include_str!("../../../../obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv");

#[derive(Debug, Default, Clone, Deserialize)]
struct CanonicalHebrewAcrosticsSection {
    #[serde(default)]
    chapters: Vec<String>,
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct TypologyCatalogToml {
    #[serde(default)]
    canonical_hebrew_acrostics: CanonicalHebrewAcrosticsSection,
    #[serde(default)]
    family_to_entropy_class: HashMap<String, String>,
    #[serde(default)]
    pub agglutinative_latin_bytes_per_verse: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RuntimeStamp {
    path: Option<PathBuf>,
    len: u64,
    mtime_nanos: u128,
}

#[derive(Debug, Clone)]
struct CachedCatalogEntry {
    stamp: RuntimeStamp,
    doc: TypologyCatalogToml,
}

static RUNTIME_CATALOG_CACHE: OnceLock<RwLock<Option<CachedCatalogEntry>>> = OnceLock::new();

fn resolve_typology_bounds_path(workspace_root: Option<&Path>) -> Option<PathBuf> {
    if let Some(root) = workspace_root {
        let cand = root.join("obras/biblia/indices/typology_bounds.toml");
        if cand.is_file() {
            return Some(cand);
        }
        return None;
    }
    let rel = Path::new("obras/biblia/indices/typology_bounds.toml");
    if rel.is_file() {
        return Some(rel.to_path_buf());
    }
    let ws = editorial_core::language::resolve_workspace_root();
    let ws_cand = ws.join("obras/biblia/indices/typology_bounds.toml");
    if ws_cand.is_file() {
        return Some(ws_cand);
    }
    None
}

fn file_runtime_stamp(path: Option<&PathBuf>) -> RuntimeStamp {
    let Some(p) = path else {
        return RuntimeStamp {
            path: None,
            len: 0,
            mtime_nanos: 0,
        };
    };
    let meta = fs::metadata(p).ok();
    let len = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let mtime_nanos = meta
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    RuntimeStamp {
        path: Some(p.clone()),
        len,
        mtime_nanos,
    }
}

/// Carga `typology_bounds.toml` en runtime desde disco (`D1-RC`), recargando automáticamente
/// cuando cambia `mtime`/`len` sin recompilar Rust, con respaldo `include_str!` para tests `TempDir`.
pub fn load_typology_catalog_for_workspace(workspace_root: Option<&Path>) -> TypologyCatalogToml {
    let resolved = resolve_typology_bounds_path(workspace_root);
    let stamp = file_runtime_stamp(resolved.as_ref());
    let lock = RUNTIME_CATALOG_CACHE.get_or_init(|| RwLock::new(None));
    if let Ok(guard) = lock.read()
        && let Some(entry) = guard.as_ref()
        && entry.stamp == stamp
    {
        return entry.doc.clone();
    }
    let parsed: TypologyCatalogToml = resolved
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|raw| toml::from_str(&raw).ok())
        .unwrap_or_else(|| {
            toml::from_str(RAW_TYPOLOGY_BOUNDS_TOML)
                .expect("typology_bounds.toml must remain valid TOML for typology_catalog")
        });
    if let Ok(mut guard) = lock.write() {
        *guard = Some(CachedCatalogEntry {
            stamp,
            doc: parsed.clone(),
        });
    }
    parsed
}

fn catalog_toml() -> TypologyCatalogToml {
    load_typology_catalog_for_workspace(None)
}

fn iso3_to_family_map() -> &'static HashMap<String, String> {
    static MAP: OnceLock<HashMap<String, String>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut out = HashMap::with_capacity(7200);
        for line in RAW_LIVING_ISO_TSV.lines().skip(1) {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() >= 7 {
                let iso3 = cols[0].trim().to_ascii_lowercase();
                let fam = cols[6].trim();
                if !iso3.is_empty() && !fam.is_empty() {
                    out.insert(iso3, fam.to_string());
                }
            }
        }
        out
    })
}

/// Normaliza cualquier descriptor declarado de escritura (código ISO 15924 o nombre largo en eBible/SIL).
/// Retorna `None` para valores indefinidos/no codificados (`""`, `"Zzzz"`, `"Code for uncoded script"`, `"Unknown"`)
/// para disparar detección empírica Unicode UAX #24 (`D9-HRV2`).
pub fn normalize_declared_iso15924_script(raw: &str) -> Option<&'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let low = trimmed.to_ascii_lowercase();
    if low == "zzzz"
        || low == "zyyy"
        || low == "unknown"
        || low == "uncoded"
        || low.contains("uncoded script")
        || low.contains("undetermined")
    {
        return None;
    }
    let mapped = match low.as_str() {
        "latn" | "latin" => "Latn",
        "cyrl" | "cyrillic" => "Cyrl",
        "grek" | "greek" => "Grek",
        "hebr" | "hebrew" => "Hebr",
        "arab" | "arabic" => "Arab",
        "aran" | "arabic nastaliq" | "nastaliq" => "Aran",
        "syrc" | "syriac" => "Syrc",
        "thaa" | "thaana" => "Thaa",
        "deva" | "devanagari" | "nagari" => "Deva",
        "beng" | "bengali" | "bangla" => "Beng",
        "guru" | "gurmukhi" => "Guru",
        "gujr" | "gujarati" => "Gujr",
        "orya" | "oriya" | "odia" => "Orya",
        "taml" | "tamil" => "Taml",
        "telu" | "telugu" => "Telu",
        "knda" | "kannada" => "Knda",
        "mlym" | "malayalam" => "Mlym",
        "sinh" | "sinhala" => "Sinh",
        "thai" => "Thai",
        "laoo" | "lao" => "Laoo",
        "khmr" | "khmer" => "Khmr",
        "mymr" | "myanmar" | "burmese" => "Mymr",
        "tibt" | "tibetan" => "Tibt",
        "hans" | "han (simplified variant)" | "simplified chinese" => "Hans",
        "hant" | "han (traditional variant)" | "traditional chinese" => "Hant",
        "hani" | "han" | "hanzi" | "kanji" | "hanja" => "Hani",
        "jpan" | "japanese" => "Jpan",
        "kore" | "korean" => "Kore",
        "hang" | "hangul" => "Hang",
        "ethi" | "ethiopic" | "geez" | "ge'ez" => "Ethi",
        "armn" | "armenian" => "Armn",
        "geor" | "georgian" => "Geor",
        "tfng" | "tifinagh" => "Tfng",
        "nkoo" | "nko" | "n'ko" => "Nkoo",
        "cans" | "unified canadian aboriginal syllabics" => "Cans",
        "cher" | "cherokee" => "Cher",
        _ if trimmed.len() == 4 && trimmed.chars().all(|c| c.is_ascii_alphabetic()) => {
            return None;
        }
        _ => return None,
    };
    Some(mapped)
}

/// Devuelve la familia SIL/Glottolog registrada para un código `ISO 639-3`.
pub fn family_for_iso639_3(iso639_3: &str) -> Option<&'static str> {
    let key = iso639_3.trim().to_ascii_lowercase();
    iso3_to_family_map().get(&key).map(String::as_str)
}

/// Mapea `(iso639_3, script)` a la clase de entropía declarativa sin relajar `IndoEuropeanAlphabetic` (`D6-HRV2`).
pub fn infer_entropy_class_for_iso3_and_script(iso639_3: &str, script: &str) -> &'static str {
    let norm_script = normalize_declared_iso15924_script(script).unwrap_or(script.trim());
    if matches!(
        norm_script,
        "Mymr" | "Thai" | "Khmr" | "Laoo" | "Tibt" | "Hans" | "Hant" | "Hani" | "Jpan"
    ) {
        return "ScriptioContinuaCjk";
    }
    if matches!(norm_script, "Hang" | "Kore") {
        return "LogographicCjk";
    }
    if matches!(norm_script, "Grek") {
        return "HellenicPolytonic";
    }
    if matches!(norm_script, "Hebr" | "Arab" | "Aran" | "Syrc") {
        return "SemiticAbjad";
    }

    if let Some(fam) = family_for_iso639_3(iso639_3)
        && let Some(mapped) = catalog_toml().family_to_entropy_class.get(fam)
    {
        return match mapped.as_str() {
            "SemiticAbjad" => "SemiticAbjad",
            "IndoEuropeanAlphabetic" => "IndoEuropeanAlphabetic",
            "UtoAztecanPolysyntheticVso" => "UtoAztecanPolysyntheticVso",
            "AlgonquianPolysynthetic" => "AlgonquianPolysynthetic",
            "AgglutinativeBantuTurkic" => "AgglutinativeBantuTurkic",
            "HellenicPolytonic" => "HellenicPolytonic",
            "TonalIsolating" => "TonalIsolating",
            "ScriptioContinuaCjk" => "ScriptioContinuaCjk",
            "LogographicCjk" => "LogographicCjk",
            _ => "IndoEuropeanAlphabetic",
        };
    }
    "IndoEuropeanAlphabetic"
}

/// Predicado exacto sobre la tabla cerrada de 14 capítulos acrósticos alfabéticos hebreos (`D7-HRV2`, `D1-RC`).
pub fn is_canonical_hebrew_acrostic_chapter_with_workspace(
    workspace_root: Option<&Path>,
    vref: &str,
) -> bool {
    let mut parts = vref.trim().split('.');
    let Some(book) = parts.next() else {
        return false;
    };
    let Some(chap) = parts.next() else {
        return false;
    };
    let key = format!("{}.{}", book.to_ascii_uppercase(), chap.trim());
    let doc = load_typology_catalog_for_workspace(workspace_root);
    let configured: BTreeSet<String> = doc
        .canonical_hebrew_acrostics
        .chapters
        .into_iter()
        .map(|c| c.trim().to_ascii_uppercase())
        .filter(|c| !c.is_empty())
        .collect();
    if configured.is_empty() {
        matches!(
            key.as_str(),
            "PSA.9"
                | "PSA.10"
                | "PSA.25"
                | "PSA.34"
                | "PSA.37"
                | "PSA.111"
                | "PSA.112"
                | "PSA.119"
                | "PSA.145"
                | "LAM.1"
                | "LAM.2"
                | "LAM.3"
                | "LAM.4"
                | "PRO.31"
        )
    } else {
        configured.contains(&key)
    }
}

pub fn is_canonical_hebrew_acrostic_chapter(vref: &str) -> bool {
    is_canonical_hebrew_acrostic_chapter_with_workspace(None, vref)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d1_rc_runtime_reload_typology_bounds_without_recompile() {
        let dir = tempfile::tempdir().unwrap();
        let idx_dir = dir.path().join("obras/biblia/indices");
        fs::create_dir_all(&idx_dir).unwrap();
        let toml_path = idx_dir.join("typology_bounds.toml");
        fs::write(
            &toml_path,
            "[canonical_hebrew_acrostics]\nchapters = [\"PSA.112\"]\n[family_to_entropy_class]\n\"Indo-European\" = \"AgglutinativeBantuTurkic\"\n",
        )
        .unwrap();
        assert!(is_canonical_hebrew_acrostic_chapter_with_workspace(
            Some(dir.path()),
            "PSA.112.1"
        ));
        assert!(!is_canonical_hebrew_acrostic_chapter_with_workspace(
            Some(dir.path()),
            "PSA.119.1"
        ));
        // Cambia en runtime y verifica recarga inmediata sin recompilar Rust
        fs::write(
            &toml_path,
            "[canonical_hebrew_acrostics]\nchapters = [\"PSA.119\"]\n[family_to_entropy_class]\n\"Indo-European\" = \"IndoEuropeanAlphabetic\"\n",
        )
        .unwrap();
        assert!(is_canonical_hebrew_acrostic_chapter_with_workspace(
            Some(dir.path()),
            "PSA.119.1"
        ));
        assert!(!is_canonical_hebrew_acrostic_chapter_with_workspace(
            Some(dir.path()),
            "PSA.112.1"
        ));
    }

    #[test]
    fn test_hrv2_07_typology_catalog_266_families_14_acrostics_and_script_norm() {
        assert_eq!(
            catalog_toml().family_to_entropy_class.len(),
            266,
            "Las 266 familias SIL/Glottolog deben estar mapeadas declarativamente"
        );
        assert_eq!(
            infer_entropy_class_for_iso3_and_script("mal", "Mlym"),
            "AgglutinativeBantuTurkic"
        );
        assert_eq!(
            infer_entropy_class_for_iso3_and_script("bla", "Latn"),
            "AlgonquianPolysynthetic"
        );
        assert_eq!(
            infer_entropy_class_for_iso3_and_script("spa", "Latn"),
            "IndoEuropeanAlphabetic"
        );
        assert_eq!(
            infer_entropy_class_for_iso3_and_script("mya", "Mymr"),
            "ScriptioContinuaCjk"
        );

        assert_eq!(catalog_toml().canonical_hebrew_acrostics.chapters.len(), 14);
        assert!(is_canonical_hebrew_acrostic_chapter("PSA.34.1"));
        assert!(is_canonical_hebrew_acrostic_chapter("LAM.3.22"));
        assert!(is_canonical_hebrew_acrostic_chapter("PRO.31.10"));
        assert!(is_canonical_hebrew_acrostic_chapter("PSA.119.105"));
        assert!(!is_canonical_hebrew_acrostic_chapter("GEN.1.1"));
        assert!(!is_canonical_hebrew_acrostic_chapter("PSA.23.1"));

        assert_eq!(normalize_declared_iso15924_script("Latin"), Some("Latn"));
        assert_eq!(normalize_declared_iso15924_script("latn"), Some("Latn"));
        assert_eq!(normalize_declared_iso15924_script("Myanmar"), Some("Mymr"));
        assert_eq!(
            normalize_declared_iso15924_script("Code for uncoded script"),
            None
        );
        assert_eq!(normalize_declared_iso15924_script("Zzzz"), None);
    }
}
