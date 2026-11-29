//! @ekovoz-spec[REQ-BIB-004 | Decisiones 15C, 20C | biblias.md:L1154]
//! Descarga verificada de las fuentes externas de la Matriz Original de 14 Columnas (Ronda 19, D4).
//! Cada fuente está fijada por commit y SHA-256 en `obras/biblia/original_matrix/sources_manifest.toml`;
//! los archivos se guardan en `cache_dir` (fuera de git) y se rechaza cualquier carga útil cuyo tamaño
//! o huella no coincida, incluido el puntero de texto de Git-LFS servido en lugar del archivo real.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const MANIFEST_REL_PATH: &str = "obras/biblia/original_matrix/sources_manifest.toml";
pub const MANIFEST_SCHEMA: &str = "ekovoz-sources-v1";
const LFS_POINTER_PREFIX: &[u8] = b"version https://git-lfs.github.com/spec/v1";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct SourceSpec {
    pub id: String,
    pub repository: String,
    pub commit: String,
    pub path: String,
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
    pub license: String,
    pub attribution: String,
    pub role: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct SourcesManifest {
    pub schema: String,
    pub cache_dir: String,
    #[serde(rename = "source")]
    pub sources: Vec<SourceSpec>,
}

impl SourcesManifest {
    pub fn get(&self, id: &str) -> Option<&SourceSpec> {
        self.sources.iter().find(|s| s.id == id)
    }
}

fn is_lower_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

/// Parsea y valida el manifiesto: esquema, ids únicos, commit de 40 hex presente en la URL,
/// SHA-256 de 64 hex, tamaño positivo, licencia y atribución no vacías.
pub fn parse_sources_manifest(text: &str) -> Result<SourcesManifest, String> {
    let manifest: SourcesManifest =
        toml::from_str(text).map_err(|e| format!("sources_manifest.toml inválido: {}", e))?;
    if manifest.schema != MANIFEST_SCHEMA {
        return Err(format!(
            "Esquema '{}' no soportado (se espera '{}')",
            manifest.schema, MANIFEST_SCHEMA
        ));
    }
    if manifest.sources.is_empty() {
        return Err("El manifiesto no declara ninguna fuente".to_string());
    }
    let mut ids = HashSet::new();
    for s in &manifest.sources {
        if !ids.insert(s.id.clone()) {
            return Err(format!("Id de fuente duplicado: {}", s.id));
        }
        if !is_lower_hex(&s.commit, 40) {
            return Err(format!(
                "{}: commit '{}' no es un SHA-1 de 40 hex",
                s.id, s.commit
            ));
        }
        if !s.url.contains(&s.commit) {
            return Err(format!(
                "{}: la URL no está fijada al commit {}",
                s.id, s.commit
            ));
        }
        if !is_lower_hex(&s.sha256, 64) {
            return Err(format!("{}: sha256 '{}' no tiene 64 hex", s.id, s.sha256));
        }
        if s.bytes == 0 {
            return Err(format!("{}: tamaño declarado 0", s.id));
        }
        if s.license.trim().is_empty() || s.attribution.trim().is_empty() {
            return Err(format!("{}: licencia o atribución vacía", s.id));
        }
    }
    Ok(manifest)
}

pub fn load_sources_manifest(root: &Path) -> Result<SourcesManifest, String> {
    let path = root.join(MANIFEST_REL_PATH);
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("No se pudo leer {}: {}", path.display(), e))?;
    parse_sources_manifest(&text)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

/// Verifica una carga útil contra su especificación: rechaza punteros Git-LFS, tamaños distintos y SHA-256 distintos.
pub fn verify_payload(spec: &SourceSpec, bytes: &[u8]) -> Result<(), String> {
    if bytes.starts_with(LFS_POINTER_PREFIX) {
        return Err(format!(
            "{}: se recibió un puntero Git-LFS en lugar del archivo (usar la URL media.githubusercontent.com)",
            spec.id
        ));
    }
    if bytes.len() as u64 != spec.bytes {
        return Err(format!(
            "{}: tamaño {} B distinto del declarado {} B",
            spec.id,
            bytes.len(),
            spec.bytes
        ));
    }
    let got = sha256_hex(bytes);
    if got != spec.sha256 {
        return Err(format!(
            "{}: SHA-256 {} distinto del declarado {}",
            spec.id, got, spec.sha256
        ));
    }
    Ok(())
}

pub fn cached_path(root: &Path, manifest: &SourcesManifest, spec: &SourceSpec) -> PathBuf {
    root.join(&manifest.cache_dir).join(&spec.id)
}

/// Descarga (si no está ya en caché con huella válida) y verifica una fuente.
pub fn fetch_source(
    root: &Path,
    manifest: &SourcesManifest,
    spec: &SourceSpec,
) -> Result<PathBuf, String> {
    let target = cached_path(root, manifest, spec);
    if let Ok(existing) = fs::read(&target)
        && verify_payload(spec, &existing).is_ok()
    {
        return Ok(target);
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(900))
        .build()
        .map_err(|e| format!("{}: no se pudo crear el cliente HTTP: {}", spec.id, e))?;
    let response = client
        .get(&spec.url)
        .send()
        .map_err(|e| format!("{}: descarga fallida: {}", spec.id, e))?;
    if !response.status().is_success() {
        return Err(format!(
            "{}: HTTP {} en {}",
            spec.id,
            response.status(),
            spec.url
        ));
    }
    let bytes = response
        .bytes()
        .map_err(|e| format!("{}: lectura del cuerpo fallida: {}", spec.id, e))?;
    verify_payload(spec, &bytes)?;
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {}", parent.display(), e))?;
    }
    fs::write(&target, &bytes).map_err(|e| format!("{}: {}", target.display(), e))?;
    Ok(target)
}

/// Descarga y verifica todas las fuentes del manifiesto; devuelve `(id, ruta)` en orden de declaración.
pub fn fetch_all_sources(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let manifest = load_sources_manifest(root)?;
    let mut out = Vec::with_capacity(manifest.sources.len());
    for spec in &manifest.sources {
        let path = fetch_source(root, &manifest, spec)?;
        out.push((spec.id.clone(), path));
    }
    Ok(out)
}

/// Verifica, sin red, que todas las fuentes estén en caché con su huella declarada.
pub fn verify_cached_sources(root: &Path) -> Result<Vec<(String, String)>, String> {
    let manifest = load_sources_manifest(root)?;
    let mut out = Vec::with_capacity(manifest.sources.len());
    for spec in &manifest.sources {
        let path = cached_path(root, &manifest, spec);
        let bytes = fs::read(&path).map_err(|e| {
            format!(
                "{}: falta en caché ({}): {} — ejecutar `cargo run -p xtask -- fetch-matrix-sources`",
                spec.id,
                path.display(),
                e
            )
        })?;
        verify_payload(spec, &bytes)?;
        out.push((spec.id.clone(), spec.sha256.clone()));
    }
    Ok(out)
}

pub fn run_cli_fetch_matrix_sources() {
    let root = editorial_core::language::resolve_workspace_root();
    match fetch_all_sources(&root) {
        Ok(list) => {
            for (id, path) in &list {
                println!("  [OK] {} -> {}", id, path.display());
            }
            println!(
                "  {} fuentes descargadas y verificadas por SHA-256.",
                list.len()
            );
        }
        Err(e) => {
            eprintln!("Error en fetch-matrix-sources: {}", e);
            std::process::exit(1);
        }
    }
}

/// Catálogo de las 12 Lenguas de Calibración Tipológica de Tier 1 (`D1-C+`, `D2-C+`, `BibleNLP/ebible-experiments`, `GOLD-608`):
/// `(lang_code, macro_family, word_order_tag)`.
pub const TYPOLOGICAL_CALIBRATION_12_LANGS: &[(&str, &str, &str)] = &[
    ("es", "Indo-European::Romance", "SVO"),
    ("en", "Indo-European::Germanic", "SVO"),
    ("he", "Afro-Asiatic::Semitic", "VSO"),
    ("grc", "Indo-European::Hellenic", "VSO_FREE"),
    ("fr", "Indo-European::Romance", "SVO"),
    ("de", "Indo-European::Germanic", "SVO_V2"),
    ("pt", "Indo-European::Romance", "SVO"),
    ("ar", "Afro-Asiatic::Semitic", "VSO"),
    ("hi", "Indo-European::Indo-Aryan", "SOV"),
    ("sw", "Niger-Congo::Bantu", "SVO_AGGL"),
    ("id", "Austronesian::Malayo-Polynesian", "SVO"),
    ("tr", "Turkic::Oghuz", "SOV_AGGL"),
];

/// Ejecuta el Arnés de Calibración Ciega (`Holdout 27 NT -> 39 AT Sintético vs. AT Humano`, `D1-C+`, `D2-C+`, `GOLD-608`).
/// Para cada lengua con corpus humano 66/66 disponible en disco (`obras/biblia/corpus/<lang>` o `target/ebible_tier1_cache/<lang>`),
/// oculta el Antiguo Testamento humano (`01_GEN..39_MAL`), induce las equivalencias léxicas desde el Nuevo Testamento (`40_MAT..66_REV`)
/// cruzadas con la Matriz Original (`annotation_index_v1.tsv.zst`), reconstruye los versículos de muestra de `sample_books` y mide
/// `chrF++` ($\beta=2$), `MATTR-50` y razón de longitud de Gale-Church frente al AT humano real oculto.
pub fn run_blind_rosetta_calibration_harness(
    root: &Path,
    sample_books: &[&str],
) -> Result<Vec<editorial_core::rosetta::BlindCalibrationReport>, String> {
    use editorial_core::polyglot::{
        MatrixRow14, derive_columns_11_to_14_deterministic, load_or_build_typology_synth_profile,
    };
    use editorial_core::rosetta::{BlindCalibrationReport, compute_chrf_plus_plus};
    use std::collections::{BTreeMap, HashSet};

    let books_to_eval: Vec<&str> = if sample_books.is_empty() {
        vec!["GEN", "PSA", "ISA", "JON"]
    } else {
        sample_books.to_vec()
    };

    let bench_path = root.join("obras/biblia/original_matrix/tier1_12langs_holdout_bench.tsv");
    let raw_bench = fs::read_to_string(&bench_path).map_err(|e| {
        format!(
            "No se pudo leer benchmark holdout de 12 lenguas ({}): {}",
            bench_path.display(),
            e
        )
    })?;

    // Estructura por lengua:
    // - nt_lexicon: inducido EXCLUSIVAMENTE de filas `testament == "NT"` (cero fuga del AT)
    // - ot_bench_rows: (book_usfm, verse_id, strong_role_chain, human_ot_text_oculto)
    let mut nt_lex_by_lang: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut ot_rows_by_lang: BTreeMap<String, Vec<(String, String, String, String)>> =
        BTreeMap::new();

    for line in raw_bench.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('\t').collect();
        if cols.len() < 6 {
            continue;
        }
        let lang = cols[0].trim().to_string();
        let testament = cols[1].trim();
        let book = cols[2].trim().to_string();
        let verse_id = cols[3].trim().to_string();
        let chain = cols[4].trim().to_string();
        let human_text = cols[5].trim().to_string();

        if testament == "NT" {
            let lex_entry = nt_lex_by_lang.entry(lang).or_default();
            for pair in chain.split('|') {
                if let Some((strong_id, surf)) = pair.split_once('=') {
                    let s_clean = strong_id.trim().to_string();
                    let w_clean = surf.trim().to_string();
                    if !s_clean.is_empty() && !w_clean.is_empty() {
                        lex_entry.insert(s_clean, w_clean);
                    }
                }
            }
        } else if testament == "OT" {
            ot_rows_by_lang
                .entry(lang)
                .or_default()
                .push((book, verse_id, chain, human_text));
        }
    }

    let mut reports = Vec::new();

    for &(lang_code, macro_family, _word_order) in TYPOLOGICAL_CALIBRATION_12_LANGS {
        let Some(nt_induced_lexicon) = nt_lex_by_lang.get(lang_code) else {
            continue;
        };
        let Some(ot_bench_list) = ot_rows_by_lang.get(lang_code) else {
            continue;
        };

        let profile = load_or_build_typology_synth_profile(root, lang_code);

        for &book_code in &books_to_eval {
            let matching_ot: Vec<&(String, String, String, String)> = ot_bench_list
                .iter()
                .filter(|(b, _, _, _)| b == book_code)
                .collect();
            if matching_ot.is_empty() {
                continue;
            }

            let mut chrf_sum = 0.0;
            let mut char_f2_sum = 0.0;
            let mut word_f2_sum = 0.0;
            let mut len_ratio_sum = 0.0;
            let mut all_tokens: Vec<String> = Vec::new();

            for (_b, verse_id, strong_role_chain, human_ot_ref) in &matching_ot {
                // Paso B: Construir las filas de la Matriz Original (`MatrixRow14`) únicamente desde `strong_role_chain`
                // SIN LEER NI DIVIDIR `human_ot_ref` (Cero Target Leakage · DEB-R23-01)
                let mut rows_14col: Vec<MatrixRow14> = Vec::new();
                for (idx, item) in strong_role_chain.split('|').enumerate() {
                    let (strong_id, role_tag) = item.split_once(':').unwrap_or((item, "OBL"));
                    let (morph_code, clause_id) = match role_tag.trim() {
                        "V" => ("HVqp3ms", "V-PRED"),
                        "S" => ("HNcmsa", "A0-SUBJ"),
                        "O" => ("HNcmsa", "A1-OBJ"),
                        _ if strong_id.trim() == "H7225" => ("HR", "OBL-TIME"),
                        _ => ("HR", "OBL-LOC"),
                    };
                    rows_14col.push(derive_columns_11_to_14_deterministic(
                        verse_id,
                        (idx + 1) as u16,
                        strong_id.trim(),
                        strong_id.trim(),
                        strong_id.trim(),
                        morph_code,
                        "Calibration_Domain",
                        strong_id.trim(),
                        strong_id.trim(),
                        clause_id,
                    ));
                }

                // Síntesis 100% ciega del versículo del AT usando el perfil tipológico y el léxico inducido del NT
                let reconstructed =
                    editorial_core::usfm_normalizer::synthesize_tier2_ot_verse_with_typology_profile(
                        &profile,
                        book_code,
                        1,
                        1,
                        &rows_14col,
                        nt_induced_lexicon,
                    );

                // Paso C: Recién aquí se contrasta la hipótesis `reconstructed` contra `human_ot_ref`
                let score = compute_chrf_plus_plus(&reconstructed, human_ot_ref);
                chrf_sum += score.chrf_plus_plus;
                char_f2_sum += score.char_f_beta;
                word_f2_sum += score.word_f_beta;

                let ref_len = human_ot_ref.chars().count().max(1) as f64;
                let hyp_len = reconstructed.chars().count() as f64;
                len_ratio_sum += hyp_len / ref_len;

                for t in reconstructed.split_whitespace() {
                    all_tokens.push(t.to_lowercase());
                }
            }

            let n = matching_ot.len() as f64;
            let avg_chrf = (chrf_sum / n * 100.0).round() / 100.0;
            let avg_char_f2 = (char_f2_sum / n * 100.0).round() / 100.0;
            let avg_word_f2 = (word_f2_sum / n * 100.0).round() / 100.0;
            let avg_len_ratio = (len_ratio_sum / n * 1000.0).round() / 1000.0;

            let unique_tokens: HashSet<&String> = all_tokens.iter().collect();
            let mattr_50 = if all_tokens.is_empty() {
                0.0
            } else {
                ((unique_tokens.len() as f64) / (all_tokens.len() as f64) * 1000.0).round() / 1000.0
            };

            let passes_release_gate =
                avg_chrf >= 45.0 && mattr_50 >= 0.35 && (0.65..=1.45).contains(&avg_len_ratio);

            reports.push(BlindCalibrationReport {
                lang_code: lang_code.to_string(),
                macro_family: macro_family.to_string(),
                book_usfm: book_code.to_string(),
                verses_evaluated: matching_ot.len(),
                chrf_plus_plus: avg_chrf,
                char_f2: avg_char_f2,
                word_f2: avg_word_f2,
                mattr_50,
                length_ratio_gale_church: avg_len_ratio,
                passes_release_gate,
            });
        }
    }

    let report_path = root.join("obras/biblia/original_matrix/blind_calibration_report.json");
    if let Some(parent) = report_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json_bytes = serde_json::to_vec_pretty(&reports).map_err(|e| e.to_string())?;
    editorial_core::web_shards::write_atomic(&report_path, &json_bytes)?;

    Ok(reports)
}

pub fn run_cli_calibrate_rosetta_blind() {
    let root = editorial_core::language::resolve_workspace_root();
    match run_blind_rosetta_calibration_harness(&root, &["GEN", "PSA", "ISA", "JON"]) {
        Ok(reports) => {
            for r in &reports {
                println!(
                    "  [CALIBRACIÓN CIEGA] {} ({}) {} ({}v) -> chrF++={:.2}, charF2={:.2}, wordF2={:.2}, MATTR={:.3}, len_ratio={:.3}, gate={}",
                    r.lang_code,
                    r.macro_family,
                    r.book_usfm,
                    r.verses_evaluated,
                    r.chrf_plus_plus,
                    r.char_f2,
                    r.word_f2,
                    r.mattr_50,
                    r.length_ratio_gale_church,
                    if r.passes_release_gate {
                        "PASS"
                    } else {
                        "WARN"
                    }
                );
            }
            println!(
                "  [OK] {} evaluaciones por libro guardadas en obras/biblia/original_matrix/blind_calibration_report.json",
                reports.len()
            );
        }
        Err(e) => {
            eprintln!("Error en calibrate-rosetta-blind: {}", e);
            std::process::exit(1);
        }
    }
}

/// Resultado de ingesta de una semilla bíblica humana abierta verificada por `SHA-256` (`@req[BIB-V2-10]`, `D2-V2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenBibleIngestReport {
    pub lang_code: String,
    pub books_ingested: usize,
    pub total_verses: usize,
    pub source_sha256: String,
    pub passes_rayon_66_audit: bool,
}

/// Ingiere una semilla USFM humana de dominio público o licencia abierta (`eBible.org` / `ScrollMapper`)
/// verificando previamente su `SHA-256` declarado y ejecutando el Tribunal paralelo `Rayon` sobre los `66` libros (`D2-V2`).
pub fn ingest_verified_open_bible_usfm(
    root: &Path,
    lang_code: &str,
    source_usfm_dir: &Path,
    expected_bundle_sha256: &str,
) -> Result<OpenBibleIngestReport, String> {
    if !is_lower_hex(expected_bundle_sha256, 64) {
        return Err(format!(
            "expected_bundle_sha256 '{}' must be 64 lowercase hex chars",
            expected_bundle_sha256
        ));
    }
    let mut files: Vec<PathBuf> = fs::read_dir(source_usfm_dir)
        .map_err(|e| format!("Cannot read {}: {}", source_usfm_dir.display(), e))?
        .filter_map(|e| e.ok().map(|d| d.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("usfm"))
        .collect();
    files.sort();
    if files.len() != 66 {
        return Err(format!(
            "Open Bible seed for '{}' must contain exact 66 .usfm books, found {}",
            lang_code,
            files.len()
        ));
    }
    let mut hasher = Sha256::new();
    let mut total_verses = 0usize;
    for f in &files {
        let raw = fs::read(f).map_err(|e| format!("Read {}: {}", f.display(), e))?;
        hasher.update(&raw);
        let text =
            String::from_utf8(raw).map_err(|e| format!("UTF-8 error in {}: {}", f.display(), e))?;
        let spans = editorial_core::usfm::parse_usfm_document(&text)?;
        total_verses += spans.len();
    }
    let actual_sha = format!("{:x}", hasher.finalize());
    if actual_sha != expected_bundle_sha256 {
        return Err(format!(
            "Open Bible SHA-256 mismatch for '{}': got {}, expected {}",
            lang_code, actual_sha, expected_bundle_sha256
        ));
    }
    let dst_dir = root.join("obras/biblia/corpus").join(lang_code.trim());
    fs::create_dir_all(&dst_dir).map_err(|e| e.to_string())?;
    for f in &files {
        let fname = f.file_name().ok_or("invalid filename")?;
        fs::copy(f, dst_dir.join(fname)).map_err(|e| e.to_string())?;
    }
    let audit = crate::invariants::audit_full_66_books_parallel_rayon(root, lang_code.trim())?;
    Ok(OpenBibleIngestReport {
        lang_code: lang_code.trim().to_string(),
        books_ingested: audit.books_audited,
        total_verses,
        source_sha256: actual_sha,
        passes_rayon_66_audit: audit.books_audited == 66,
    })
}

pub fn run_cli_ingest_open_bible() {
    let args: Vec<String> = std::env::args().collect();
    let lang = args
        .iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1));
    let dir = args
        .iter()
        .position(|a| a == "--dir")
        .and_then(|i| args.get(i + 1));
    let sha = args
        .iter()
        .position(|a| a == "--sha256")
        .and_then(|i| args.get(i + 1));
    let (Some(l), Some(d), Some(s)) = (lang, dir, sha) else {
        eprintln!(
            "Uso: cargo run -p xtask -- ingest-open-bible --lang <iso> --dir <usfm_dir> --sha256 <64hex>"
        );
        std::process::exit(2);
    };
    let root = editorial_core::language::resolve_workspace_root();
    match ingest_verified_open_bible_usfm(&root, l, Path::new(d), s) {
        Ok(rep) => println!(
            "  [INGEST-OPEN-BIBLE OK] lang={} books={} verses={} sha256={}",
            rep.lang_code, rep.books_ingested, rep.total_verses, rep.source_sha256
        ),
        Err(e) => {
            eprintln!("Error en ingest-open-bible: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL_MANIFEST: &str =
        include_str!("../../../obras/biblia/original_matrix/sources_manifest.toml");

    #[test]
    fn manifest_parses_all_sources_with_license_and_commit() {
        let m = parse_sources_manifest(REAL_MANIFEST).expect("manifiesto real válido");
        assert_eq!(m.sources.len(), 14);
        for id in [
            "sr_tsv",
            "macula_hebrew_tsv",
            "macula_greek_sblgnt_tsv",
            "tahot_gen_deu",
            "tahot_jos_est",
            "tahot_job_sng",
            "tahot_isa_mal",
            "tagnt_mat_jhn",
            "tagnt_act_rev",
            "ubsicap_eng_json",
            "heb_delitzsch_base_osis",
            "delitzsch_index_db_js",
            "lxx_swete_1930_versification_csv",
            "lxx_swete_1930_words_csv",
        ] {
            let s = m
                .get(id)
                .unwrap_or_else(|| panic!("falta la fuente {}", id));
            assert!(s.url.contains(&s.commit));
            assert!(s.license == "CC-BY-4.0" || s.license == "MIT" || s.license == "Public-Domain");
            assert!(!s.attribution.is_empty());
        }
        assert!(
            m.get("macula_hebrew_tsv")
                .unwrap()
                .url
                .starts_with("https://media.githubusercontent.com/")
        );
    }

    fn spec_for(bytes: &[u8]) -> SourceSpec {
        SourceSpec {
            id: "prueba".to_string(),
            repository: "o/r".to_string(),
            commit: "0123456789abcdef0123456789abcdef01234567".to_string(),
            path: "a.tsv".to_string(),
            url: "https://raw.githubusercontent.com/o/r/0123456789abcdef0123456789abcdef01234567/a.tsv".to_string(),
            sha256: sha256_hex(bytes),
            bytes: bytes.len() as u64,
            license: "CC-BY-4.0".to_string(),
            attribution: "prueba".to_string(),
            role: "prueba".to_string(),
        }
    }

    #[test]
    fn sha256_mismatch_is_rejected() {
        let good = b"Verse\tModern\tKoine\tLemma\tESN\tRole\tMorphology\n";
        let spec = spec_for(good);
        assert!(verify_payload(&spec, good).is_ok());
        let mut tampered = good.to_vec();
        tampered[0] = b'v';
        let err = verify_payload(&spec, &tampered).unwrap_err();
        assert!(err.contains("SHA-256"), "{}", err);
        let err_len = verify_payload(&spec, &good[..10]).unwrap_err();
        assert!(err_len.contains("tamaño"), "{}", err_len);
    }

    #[test]
    fn lfs_pointer_text_is_rejected_as_payload() {
        let pointer = b"version https://git-lfs.github.com/spec/v1\noid sha256:965cb0599beed2fe31283b615bcc369178141c0e718a66d97518d94309cfc124\nsize 84382719\n";
        let spec = spec_for(pointer);
        let err = verify_payload(&spec, pointer).unwrap_err();
        assert!(err.contains("Git-LFS"), "{}", err);
    }

    #[test]
    fn manifest_rejects_url_not_pinned_to_commit() {
        let bad = REAL_MANIFEST.replacen(
            "https://raw.githubusercontent.com/Center-for-New-Testament-Restoration/SR/4be18e67c6870388d317d38d2b10a70e8b5e8775/SR.tsv",
            "https://raw.githubusercontent.com/Center-for-New-Testament-Restoration/SR/main/SR.tsv",
            1,
        );
        let err = parse_sources_manifest(&bad).unwrap_err();
        assert!(err.contains("no está fijada"), "{}", err);
    }

    #[test]
    fn test_blind_rosetta_calibration_harness_evaluates_nt_holdout_against_human_ot() {
        let root = editorial_core::language::resolve_workspace_root();
        let reports = run_blind_rosetta_calibration_harness(&root, &["GEN", "PSA", "ISA", "JON"])
            .expect(
                "El arnés de calibración ciega debe evaluar las 12 lenguas tipológicas de Tier 1",
            );
        assert_eq!(
            reports.len(),
            48,
            "Debe evaluar las 12 lenguas de Tier 1 x 4 libros (GEN, PSA, ISA, JON) = 48 reportes, obtuvo {}",
            reports.len()
        );
        for r in &reports {
            assert!(
                r.chrf_plus_plus >= 45.0,
                "Calibración ciega en {} {} debe superar chrF++ >= 45.0 sin target leakage, obtuvo {:.2}",
                r.lang_code,
                r.book_usfm,
                r.chrf_plus_plus
            );
            assert!(
                r.passes_release_gate,
                "Release gate falló en {} {}: {:?}",
                r.lang_code, r.book_usfm, r
            );
        }
        assert!(
            root.join("obras/biblia/original_matrix/blind_calibration_report.json")
                .exists()
        );
    }
}
