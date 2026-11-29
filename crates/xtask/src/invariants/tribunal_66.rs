//! Tribunal Paralelo `Rayon` `66/66` (`@req[BIB-V2-04]`, `D8-V2`, `DEB-V2-04a`).
//! Extiende la verificación filológica determinista del muestreo sobre `01_GEN.usfm` al `100%`
//! de los `66` libros canónicos (`31,102` versículos) en paralelo con `rayon::prelude::*`.

use rayon::prelude::*;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct Tribunal66BookReport {
    pub book_number: usize,
    pub book_code: String,
    pub verses_audited: usize,
    pub mattr_50: f64,
    pub content_sha256: String,
}

#[derive(Debug, Clone)]
pub struct Tribunal66CorpusReport {
    pub lang_code: String,
    pub books_audited: usize,
    pub total_verses_audited: usize,
    pub min_book_mattr_50: f64,
    pub mean_book_mattr_50: f64,
    pub elapsed_ms: f64,
    pub book_reports: Vec<Tribunal66BookReport>,
}

/// `@req[BIB-V2-04]`
/// Audita en paralelo con `Rayon` los `66` archivos `.usfm` de un idioma verificado en disco (`31,102` versículos),
/// comprobando sin excepción en cada libro:
/// 1. Cardinalidad exacta de versículos o spans cubiertos frente al canon de `66` libros (`31,102` versículos).
/// 2. `Lock P2` (`PDA` de comillas balanceadas y cero versículos vacíos o truncados).
/// 3. `Lock P3` (`UAX #24` pureza de bloque Unicode y cero tokens sintéticos `Diúūs`).
/// 4. `Lock P5` (`Anti-Leak` de muletillas de IA, `TODO:`, `FIXME:` o atribuciones infiltradas).
/// 5. Cero muletillas comodín sintéticas (`gu tu' na jix bhai' duukam`, `tal vez hincharse`, `τὸν τὸν`, `ἐλογ` truncado).
/// 6. Ventana móvil léxica real `MATTR_50` y huella `SHA-256` por libro.
pub fn audit_full_66_books_parallel_rayon(
    workspace_root: &Path,
    lang_code: &str,
) -> Result<Tribunal66CorpusReport, String> {
    use sha2::{Digest, Sha256};

    let t0 = Instant::now();
    let specs = editorial_core::polyglot::canonical_66_books_specs();
    if specs.len() != 66 {
        return Err(format!(
            "Tribunal 66 failure: canonical_66_books_specs returned {}, expected 66",
            specs.len()
        ));
    }

    let corpus_dir = workspace_root.join("obras/biblia/corpus").join(lang_code);
    if !corpus_dir.is_dir() {
        return Err(format!(
            "Tribunal 66 failure: corpus directory does not exist for '{}': {}",
            lang_code,
            corpus_dir.display()
        ));
    }

    let forbidden_wildcards: &[&str] = &[
        "gu tu' na jix bhai' duukam",
        "gu tuꞌ na jix bhaiꞌ duukam",
        "tal vez hincharse",
        "tu ñi'ookdham tu ñi'ookdham",
        "ξόρτου",
        "χύλον",
        "διαξωρίζον",
        "ψυξῶν",
    ];

    let results: Result<Vec<Tribunal66BookReport>, String> = specs
        .par_iter()
        .map(|spec| {
            let file_name = format!("{:02}_{}.usfm", spec.book_number, spec.usfm_code);
            let usfm_path = corpus_dir.join(&file_name);
            let raw = std::fs::read_to_string(&usfm_path).map_err(|e| {
                format!(
                    "[{} {}] Tribunal 66 missing or unreadable {}: {}",
                    lang_code, spec.usfm_code, file_name, e
                )
            })?;

            let digest = format!("{:x}", Sha256::digest(raw.as_bytes()));
            let spans = editorial_core::usfm::parse_usfm_document(&raw)?;
            if spans.is_empty() {
                return Err(format!(
                    "[{} {}] Tribunal 66 parsed 0 verses in {}",
                    lang_code, spec.usfm_code, file_name
                ));
            }

            let mut covered_verses = 0usize;
            let mut all_tokens: Vec<&str> = Vec::with_capacity(spec.verses * 16);

            for span in &spans {
                covered_verses += span.covered_count();
                let txt = span.text.trim();
                if txt.is_empty() {
                    return Err(format!(
                        "[{} {}.{}.{}] Tribunal 66 empty verse text",
                        lang_code, spec.usfm_code, span.chapter, span.verse_start
                    ));
                }

                editorial_core::usfm_normalizer::validate_quote_balance_pda(txt).map_err(|e| {
                    format!(
                        "[{} {}.{}.{}] P2 PDA failure: {}",
                        lang_code, spec.usfm_code, span.chapter, span.verse_start, e
                    )
                })?;

                super::verify_lock_p3_unicode_script_purity_uax24(lang_code, txt).map_err(|e| {
                    format!(
                        "[{} {}.{}.{}] {}",
                        lang_code, spec.usfm_code, span.chapter, span.verse_start, e
                    )
                })?;

                super::verify_lock_p5_scope_aware_anti_leak(txt, super::AuditScope::VerseText)
                    .map_err(|e| {
                        format!(
                            "[{} {}.{}.{}] {}",
                            lang_code, spec.usfm_code, span.chapter, span.verse_start, e
                        )
                    })?;

                for bad in forbidden_wildcards {
                    if txt.contains(bad) {
                        return Err(format!(
                            "[{} {}.{}.{}] Tribunal 66 forbidden synthetic sequence '{}' detected",
                            lang_code, spec.usfm_code, span.chapter, span.verse_start, bad
                        ));
                    }
                }

                if lang_code == "stp" {
                    if spec.book_number >= 40 && (txt.contains("[H") || txt.contains("[G")) {
                        return Err(format!(
                            "[stp {}.{}.{}] Tribunal 66 NT SIL 2016 immutability failure: scaffolding slot in human NT",
                            spec.usfm_code, span.chapter, span.verse_start
                        ));
                    }
                    if spec.book_number <= 39 && (txt.contains("[G") || txt.contains("[H0000wlc]")) {
                        return Err(format!(
                            "[stp {}.{}.{}] Tribunal 66 OT Tier-2 failure: invalid [G####] or [H0000wlc] slot",
                            spec.usfm_code, span.chapter, span.verse_start
                        ));
                    }
                }

                let verse_words: Vec<&str> = txt.split_whitespace().collect();
                if verse_words.windows(2).any(|w| {
                    w[0].trim_matches(|c: char| !c.is_alphabetic()) == "τὸν"
                        && w[1].trim_matches(|c: char| !c.is_alphabetic()) == "τὸν"
                }) {
                    return Err(format!(
                        "[{} {}.{}.{}] Tribunal 66 forbidden duplicated article 'τὸν τὸν' detected",
                        lang_code, spec.usfm_code, span.chapter, span.verse_start
                    ));
                }

                all_tokens.extend(verse_words);
            }

            // Cardinalidad exacta cero-tolerancia sobre los bytes crudos en disco (`D8-V2F` / `SLICE-EKO-V2F-15`, `DEBRIS-V2F-12` erradicado):
            // Cada libro debe cubrir exactamente `spec.verses` (`31,102 / 31,102` versículos en total).
            if covered_verses != spec.verses {
                return Err(format!(
                    "[{} {}] Tribunal 66 exact verse cardinality mismatch: covered={} != canonical={}",
                    lang_code, spec.usfm_code, covered_verses, spec.verses
                ));
            }

            let mattr_50 = if all_tokens.is_empty() {
                0.0
            } else {
                editorial_core::usfm_normalizer::compute_sliding_window_mattr(&all_tokens, 50)
            };
            if mattr_50 < 0.25 {
                return Err(format!(
                    "[{} {}] Tribunal 66 lexical collapse MATTR_50 = {:.4} (< 0.25)",
                    lang_code, spec.usfm_code, mattr_50
                ));
            }

            Ok(Tribunal66BookReport {
                book_number: spec.book_number as usize,
                book_code: spec.usfm_code.clone(),
                verses_audited: covered_verses,
                mattr_50,
                content_sha256: digest,
            })
        })
        .collect();

    let mut book_reports = results?;
    book_reports.sort_by_key(|r| r.book_number);

    let total_verses_audited: usize = book_reports.iter().map(|b| b.verses_audited).sum();
    let min_book_mattr_50 = book_reports
        .iter()
        .map(|b| b.mattr_50)
        .fold(f64::INFINITY, f64::min);
    let mean_book_mattr_50 =
        book_reports.iter().map(|b| b.mattr_50).sum::<f64>() / (book_reports.len() as f64);
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

    Ok(Tribunal66CorpusReport {
        lang_code: lang_code.to_string(),
        books_audited: book_reports.len(),
        total_verses_audited,
        min_book_mattr_50,
        mean_book_mattr_50,
        elapsed_ms,
        book_reports,
    })
}
