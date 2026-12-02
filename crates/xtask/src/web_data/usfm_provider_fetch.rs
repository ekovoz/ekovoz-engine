//! Descarga multi-proveedor de archivos USFM 3.0 (`ebible`, `door43`, `openbible`),
//! extracción de títulos canónicos y normalización inicial por libro (`SLICE-EKO-ESC-01`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::catalog_builder::write_json;

pub fn provider_archive_urls(source_provider: &str, source_id: &str) -> Vec<String> {
    let prov = source_provider.trim().to_ascii_lowercase();
    let id = source_id.trim();
    if prov == "door43" {
        let slug = id.trim_matches('/');
        vec![
            format!("https://git.door43.org/{}/archive/master.zip", slug),
            format!("https://git.door43.org/{}/archive/main.zip", slug),
        ]
    } else if prov == "openbible" {
        if id.starts_with("https://") || id.starts_with("http://") {
            vec![id.to_string()]
        } else {
            // Contrato estricto D7-DESB: prohibido adivinar /bibles/{id}/usfm.zip; exigir usfm_zip_url explícita.
            Vec::new()
        }
    } else if prov == "fetch_bible" {
        if id.starts_with("https://") || id.starts_with("http://") {
            vec![id.to_string()]
        } else if !id.is_empty() {
            vec![format!("https://v1.fetch.bible/bibles/{}/usfm.zip", id)]
        } else {
            Vec::new()
        }
    } else {
        vec![format!("https://ebible.org/Scriptures/{}_usfm.zip", id)]
    }
}

pub(crate) fn collect_usfm_files_recursive(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    if let Ok(rd) = fs::read_dir(dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                collect_usfm_files_recursive(&p, out);
            } else if p.is_file()
                && p.extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("usfm"))
            {
                out.push(p);
            }
        }
    }
}

/// Extrae títulos canónicos de libro (`\toc2` -> `\h` -> `\toc1`) desde las cabeceras `.usfm` en caché
/// y los persiste en `obras/biblia/build/usfm_book_names/<lang>.json` (`SLICE-EKO-TIER-A07`).
pub fn extract_usfm_book_titles_dir(
    workspace_root: &Path,
    lang_code: &str,
) -> Result<BTreeMap<String, String>, String> {
    let ebible_dir = workspace_root
        .join(".cache/ekovoz/ebible_usfm")
        .join(lang_code);
    let seed_dir = workspace_root.join("obras/biblia/corpus").join(lang_code);
    let dir = if ebible_dir.is_dir() {
        ebible_dir
    } else if seed_dir.is_dir() {
        seed_dir
    } else {
        return Ok(BTreeMap::new());
    };

    let mut titles = BTreeMap::new();
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    collect_usfm_files_recursive(&dir, &mut files);
    files.sort();

    for path in files {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let mut book_code: Option<String> = None;
        let mut toc2: Option<String> = None;
        let mut header_h: Option<String> = None;
        let mut toc1: Option<String> = None;
        for line in raw.lines().take(60) {
            let t = line.trim();
            if book_code.is_none() && t.starts_with("\\id ") {
                let code = t
                    .trim_start_matches("\\id")
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_uppercase();
                if code.len() == 3 {
                    book_code = Some(code);
                }
            } else if toc2.is_none() && t.starts_with("\\toc2 ") {
                let v = t.trim_start_matches("\\toc2").trim();
                if !v.is_empty() {
                    toc2 = Some(v.to_string());
                }
            } else if header_h.is_none() && t.starts_with("\\h ") {
                let v = t.trim_start_matches("\\h").trim();
                if !v.is_empty() {
                    header_h = Some(v.to_string());
                }
            } else if toc1.is_none() && t.starts_with("\\toc1 ") {
                let v = t.trim_start_matches("\\toc1").trim();
                if !v.is_empty() {
                    toc1 = Some(v.to_string());
                }
            }
        }
        if let Some(code) = book_code
            && let Some(title) = toc2.or(header_h).or(toc1)
        {
            titles.insert(code, title);
        }
    }

    if !titles.is_empty() {
        let out_path = workspace_root
            .join("obras/biblia/build/usfm_book_names")
            .join(format!("{}.json", lang_code));
        let json = serde_json::to_value(&titles).map_err(|e| e.to_string())?;
        let _ = write_json(&out_path, &json);
    }
    Ok(titles)
}

fn is_strict_canonical_esther_167(spans: &[editorial_core::usfm::VerseSpan]) -> bool {
    const CANONICAL_EST_COUNTS: [u16; 10] = [22, 23, 15, 17, 14, 14, 10, 17, 32, 3];
    let mut seen_by_ch: [BTreeSet<u16>; 10] = Default::default();
    for sp in spans {
        if !(1..=10).contains(&sp.chapter) {
            return false;
        }
        let ch_idx = (sp.chapter - 1) as usize;
        let max_v = CANONICAL_EST_COUNTS[ch_idx];
        let v_hi = sp.verse_start.max(sp.verse_end);
        if sp.verse_start == 0 || v_hi > max_v {
            return false;
        }
        for v in sp.verse_start..=v_hi {
            seen_by_ch[ch_idx].insert(v);
        }
    }
    CANONICAL_EST_COUNTS
        .iter()
        .enumerate()
        .all(|(i, &expected)| seen_by_ch[i].len() == expected as usize)
}

pub fn load_or_fetch_open_usfm_spans_with_provider(
    workspace_root: &Path,
    lang_code: &str,
    ebible_id: &str,
    source_provider: &str,
    min_cached_books: usize,
) -> Result<(Vec<editorial_core::usfm::VerseSpan>, String), String> {
    use editorial_core::polyglot::canonical_66_books_specs;
    use editorial_core::usfm::parse_usfm_document;
    use editorial_core::versification_eng_org::{
        EngOrgMap, VersificationTradition, detect_versification_scheme,
    };
    use sha2::{Digest, Sha256};

    let cache_dir = workspace_root
        .join(".cache/ekovoz/ebible_usfm")
        .join(lang_code);
    let source_marker_path = cache_dir.join(".source_id");
    let source_mismatch = fs::read_to_string(&source_marker_path)
        .ok()
        .is_some_and(|prev| prev.trim() != ebible_id.trim());
    if source_mismatch && cache_dir.is_dir() {
        let _ = fs::remove_dir_all(&cache_dir);
    }
    let mut existing_usfm = Vec::new();
    collect_usfm_files_recursive(&cache_dir, &mut existing_usfm);
    let has_cached_usfm = !source_mismatch && existing_usfm.len() >= min_cached_books.max(1);

    let specs = canonical_66_books_specs();

    if !has_cached_usfm {
        fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;
        if source_provider.trim().eq_ignore_ascii_case("fetch_bible")
            && !ebible_id.starts_with("http://")
            && !ebible_id.starts_with("https://")
        {
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .user_agent("Ekovoz-Sovereign-Ingest/2.0 (+https://ekovoz.github.io)")
                .build()
                .map_err(|e| e.to_string())?;
            let mut fetched_books = 0usize;
            for spec in &specs {
                let book_low = spec.usfm_code.to_ascii_lowercase();
                let url = format!(
                    "https://v1.fetch.bible/bibles/{}/usfm/{}.usfm",
                    ebible_id.trim(),
                    book_low
                );
                if let Ok(resp) = client.get(&url).send()
                    && resp.status().is_success()
                    && let Ok(body) = resp.text()
                {
                    let trimmed = body.trim_start_matches('\u{FEFF}').trim_start();
                    if trimmed.starts_with("\\id") {
                        let out_file = cache_dir.join(format!(
                            "{:02}_{}.usfm",
                            spec.book_number, spec.usfm_code
                        ));
                        fs::write(&out_file, body.as_bytes()).map_err(|e| e.to_string())?;
                        fetched_books += 1;
                    }
                }
            }
            if fetched_books < min_cached_books.max(1) {
                return Err(format!(
                    "Fetch.Bible {} sirvió solo {} libros USFM (< {} requeridos)",
                    ebible_id,
                    fetched_books,
                    min_cached_books.max(1)
                ));
            }
            let _ = fs::write(&source_marker_path, ebible_id.trim().as_bytes());
        } else {
            let urls = provider_archive_urls(source_provider, ebible_id);
            if urls.is_empty() {
                return Err(format!(
                    "Missing explicit usfm_zip_url for source_provider='{}' id='{}'",
                    source_provider, ebible_id
                ));
            }
            let safe_id = ebible_id.replace(['/', '\\', ':'], "_");
            let zip_path = cache_dir.join(format!("{}_usfm.zip", safe_id));
            let client = reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(45))
                .build()
                .map_err(|e| e.to_string())?;
            let mut last_err = String::new();
            let mut zip_bytes_opt = None;
            for url in &urls {
                match client.get(url).send() {
                    Ok(resp) if resp.status().is_success() => {
                        zip_bytes_opt = resp.bytes().ok();
                        if zip_bytes_opt.is_some() {
                            break;
                        }
                    }
                    Ok(resp) => last_err = format!("HTTP {} al descargar {}", resp.status(), url),
                    Err(e) => last_err = format!("Error descargando {}: {}", url, e),
                }
            }
            let zip_bytes = zip_bytes_opt.ok_or(last_err)?;
            fs::write(&zip_path, &zip_bytes).map_err(|e| e.to_string())?;
            let status = std::process::Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    &format!(
                        "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                        zip_path.display(),
                        cache_dir.display()
                    ),
                ])
                .status()
                .map_err(|e| format!("Error invocando Expand-Archive: {}", e))?;
            let _ = fs::remove_file(&zip_path);
            if !status.success() {
                return Err(format!("Expand-Archive falló para {}", ebible_id));
            }
            let _ = fs::write(&source_marker_path, ebible_id.trim().as_bytes());
        }
    }

    let canonical_ord: BTreeMap<String, u8> = specs
        .iter()
        .map(|s| (s.usfm_code.clone(), s.book_number))
        .collect();

    let mut usfm_files = Vec::new();
    collect_usfm_files_recursive(&cache_dir, &mut usfm_files);
    usfm_files.sort();

    let mut trace_hasher = Sha256::new();
    trace_hasher.update(b"EKOVOZ_EBIBLE_V2ESC05_COMPOSABLE_HYGIENE_V1:");
    if matches!(lang_code, "ru" | "ko" | "zh-Hans" | "zh-Hant") {
        trace_hasher.update(b":B09_NONLATN_ASCII_CLEAN_V2LEB05");
    }
    trace_hasher.update(lang_code.as_bytes());
    trace_hasher.update(b":");
    trace_hasher.update(ebible_id.as_bytes());
    for codec_rel in [
        "crates/editorial-core/src/usfm.rs",
        "crates/editorial-core/src/pack/myte_fsst_core.rs",
        "crates/editorial-core/src/pack/ekpack_seekable.rs",
        "crates/editorial-core/src/versification_eng_org.rs",
        "crates/editorial-core/src/usfm_normalizer/versification_bicanonical.rs",
    ] {
        if let Ok(b) = fs::read(workspace_root.join(codec_rel)) {
            trace_hasher.update(codec_rel.as_bytes());
            trace_hasher.update(&b);
        }
    }

    let eng_org = EngOrgMap::canonical();
    let has_canonical_est = usfm_files.iter().any(|p| {
        fs::read_to_string(p)
            .ok()
            .and_then(|raw| {
                raw.lines()
                    .find(|l| l.trim_start().starts_with("\\id "))
                    .map(|l| {
                        l.trim_start()
                            .trim_start_matches("\\id")
                            .split_whitespace()
                            .next()
                            .unwrap_or("")
                            .trim()
                            .eq_ignore_ascii_case("EST")
                    })
            })
            .unwrap_or(false)
    });
    let mut parsed_books: Vec<(
        u8,
        String,
        BTreeMap<u16, u16>,
        Vec<editorial_core::usfm::VerseSpan>,
    )> = Vec::new();
    let mut all_book_ch_max: BTreeMap<String, BTreeMap<u16, u16>> = BTreeMap::new();

    for path in usfm_files {
        let raw = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let Some(id_line) = raw.lines().find(|l| l.trim_start().starts_with("\\id ")) else {
            continue;
        };
        let raw_book_code = id_line
            .trim_start()
            .trim_start_matches("\\id")
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        let parse_buf = if raw.contains("\\fe ") && !raw.contains("\\fe*") {
            raw.replace("\\fe ", "\\f ")
        } else {
            raw.clone()
        };
        let Ok(parsed_spans) = parse_usfm_document(&parse_buf) else {
            continue;
        };
        if parsed_spans.is_empty() {
            continue;
        }
        let book_code = if raw_book_code == "ESG"
            && !has_canonical_est
            && is_strict_canonical_esther_167(&parsed_spans)
        {
            "EST".to_string()
        } else {
            raw_book_code
        };
        let Some(&ord) = canonical_ord.get(&book_code) else {
            continue;
        };
        trace_hasher.update(book_code.as_bytes());
        trace_hasher.update((raw.len() as u64).to_le_bytes());
        trace_hasher.update(raw.as_bytes());
        let mut ch_max: BTreeMap<u16, u16> = BTreeMap::new();
        for sp in &parsed_spans {
            let top_v = sp.verse_start.max(sp.verse_end);
            let entry = ch_max.entry(sp.chapter).or_insert(0);
            if top_v > *entry {
                *entry = top_v;
            }
        }
        all_book_ch_max.insert(book_code.clone(), ch_max.clone());
        parsed_books.push((ord, book_code, ch_max, parsed_spans));
    }

    let tradition = if matches!(lang_code, "he" | "grc") {
        VersificationTradition::for_language(lang_code)
    } else if all_book_ch_max.contains_key("JOL")
        || all_book_ch_max.contains_key("PSA")
        || all_book_ch_max.contains_key("MAL")
    {
        detect_versification_scheme(&all_book_ch_max)
    } else {
        VersificationTradition::for_language(lang_code)
    };

    let mut by_book_ord: BTreeMap<u8, Vec<editorial_core::usfm::VerseSpan>> = BTreeMap::new();
    for (ord, book_code, ch_max, parsed_spans) in parsed_books {
        let mut projected_map: BTreeMap<(u16, u16), editorial_core::usfm::VerseSpan> =
            BTreeMap::new();
        use super::usfm_text_hygiene::{HygieneDiagnostics, apply_composable_usfm_hygiene};
        let mut hygiene_diag = HygieneDiagnostics::default();

        for mut sp in parsed_spans {
            let cleaned_txt = apply_composable_usfm_hygiene(lang_code, &sp.text, &mut hygiene_diag);
            let trimmed_txt = cleaned_txt.trim();
            if trimmed_txt.is_empty() {
                continue;
            }
            if trimmed_txt.contains('\\') {
                return Err(format!(
                    "D1-V2H USFM backslash leak in {} {} {}:{}",
                    lang_code, book_code, sp.chapter, sp.verse_start
                ));
            }
            let src_chapter = sp.chapter;
            let src_v_start = sp.verse_start;
            let src_v_end = sp.verse_end;
            let mapped = eng_org.project_tradition_to_canonical_eng(
                tradition,
                &book_code,
                src_chapter,
                src_v_start,
                Some(&ch_max),
            );
            let mapped_end = if src_v_end > src_v_start {
                let end_ref = eng_org.project_tradition_to_canonical_eng(
                    tradition,
                    &book_code,
                    src_chapter,
                    src_v_end,
                    Some(&ch_max),
                );
                if end_ref.book == mapped.book
                    && end_ref.chapter == mapped.chapter
                    && end_ref.verse >= mapped.verse
                {
                    end_ref.verse
                } else {
                    mapped.verse
                }
            } else {
                mapped.verse
            };
            sp.book_usfm = mapped.book.clone();
            sp.chapter = mapped.chapter;
            sp.verse_start = mapped.verse;
            sp.verse_end = eng_org
                .merged_verse_span_end_for_tradition(
                    tradition,
                    &book_code,
                    src_chapter,
                    src_v_start,
                    &ch_max,
                )
                .unwrap_or(mapped_end);
            sp.text = trimmed_txt.to_string();
            projected_map
                .entry((sp.chapter, sp.verse_start))
                .and_modify(|existing| {
                    existing.verse_end = existing.verse_end.max(sp.verse_end);
                    existing.text.push(' ');
                    existing.text.push_str(&sp.text);
                })
                .or_insert(sp);
        }
        let mut book_spans: Vec<editorial_core::usfm::VerseSpan> =
            projected_map.into_values().collect();
        let mut book_pairs: Vec<(String, String)> = book_spans
            .iter()
            .map(|sp| (sp.osis_id(), sp.text.clone()))
            .collect();
        if editorial_core::usfm_normalizer::sanitize_book_quotes_ubs_for_ingest(
            lang_code,
            &mut book_pairs,
        ) > 0
        {
            for (sp, (_vid, clean_txt)) in book_spans.iter_mut().zip(book_pairs) {
                sp.text = clean_txt;
            }
        }
        editorial_core::usfm_normalizer::validate_book_quote_balance_pda_for_lang(
            lang_code,
            &book_code,
            &book_spans
                .iter()
                .map(|sp| (sp.osis_id(), sp.text.clone()))
                .collect::<Vec<_>>(),
        )?;
        by_book_ord.insert(ord, book_spans);
    }

    let all_spans: Vec<editorial_core::usfm::VerseSpan> =
        by_book_ord.into_values().flatten().collect();
    if all_spans.is_empty() {
        return Err(format!(
            "No se extrajeron versículos canónicos para {} ({})",
            lang_code, ebible_id
        ));
    }
    Ok((all_spans, format!("{:x}", trace_hasher.finalize())))
}

#[cfg(test)]
mod tests {
    use super::{extract_usfm_book_titles_dir, provider_archive_urls};
    use std::fs;

    #[test]
    fn test_esc01_provider_archive_urls_and_extract_book_titles() {
        assert_eq!(
            provider_archive_urls("ebible", "engbsb")[0],
            "https://ebible.org/Scriptures/engbsb_usfm.zip"
        );
        assert_eq!(
            provider_archive_urls("door43", "unfoldingWord/en_ult")[0],
            "https://git.door43.org/unfoldingWord/en_ult/archive/master.zip"
        );
        assert_eq!(
            provider_archive_urls("openbible", "https://example.org/bsb.zip")[0],
            "https://example.org/bsb.zip"
        );
        assert!(
            provider_archive_urls("openbible", "engbsb").is_empty(),
            "openbible sin URL explícita no debe adivinar rutas"
        );
        assert_eq!(
            provider_archive_urls("fetch_bible", "eng_bsb")[0],
            "https://v1.fetch.bible/bibles/eng_bsb/usfm.zip"
        );

        let tmp = tempfile::tempdir().unwrap();
        let cache = tmp.path().join(".cache/ekovoz/ebible_usfm/tst");
        fs::create_dir_all(&cache).unwrap();
        fs::write(
            cache.join("43JHN.usfm"),
            "\\id JHN Test\n\\toc2 Juan\n\\h JHN\n\\c 1\n\\v 1 En el principio\n",
        )
        .unwrap();
        let titles = extract_usfm_book_titles_dir(tmp.path(), "tst").unwrap();
        assert_eq!(titles.get("JHN").map(String::as_str), Some("Juan"));
        assert!(
            tmp.path()
                .join("obras/biblia/build/usfm_book_names/tst.json")
                .is_file()
        );
    }

    #[test]
    fn test_esg_canonical_167_maps_to_est_and_rejects_additions() {
        const CANONICAL_EST_COUNTS: [u16; 10] = [22, 23, 15, 17, 14, 14, 10, 17, 32, 3];
        let mut usfm = String::from("\\id ESG Ester Croata\n");
        for (idx, &count) in CANONICAL_EST_COUNTS.iter().enumerate() {
            let ch = (idx + 1) as u16;
            usfm.push_str(&format!("\\c {ch}\n"));
            for v in 1..=count {
                usfm.push_str(&format!("\\v {v} Verso {ch}:{v}.\n"));
            }
        }
        let spans = editorial_core::usfm::parse_usfm_document(&usfm).unwrap();
        assert!(super::is_strict_canonical_esther_167(&spans));

        // Rechaza cualquier adición griega (capítulo 11 o versículo extra fuera del canon 167)
        let with_addition_ch = editorial_core::usfm::parse_usfm_document(&format!(
            "{usfm}\\c 11\n\\v 1 Adición.\n"
        ))
        .unwrap();
        assert!(!super::is_strict_canonical_esther_167(&with_addition_ch));

        let with_extra_v = editorial_core::usfm::parse_usfm_document(&format!(
            "{usfm}\\v 4 Adición 10:4.\n"
        ))
        .unwrap();
        assert!(!super::is_strict_canonical_esther_167(&with_extra_v));

        // E2E ingestión en caché local sin EST previo -> promueve ESG a EST
        let tmp = tempfile::tempdir().unwrap();
        let cache = tmp.path().join(".cache/ekovoz/ebible_usfm/hrv");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("43-ESGhrv.usfm"), usfm).unwrap();
        fs::write(cache.join(".source_id"), "hrv\n").unwrap();
        let (parsed, _) = super::load_or_fetch_open_usfm_spans_with_provider(
            tmp.path(),
            "hrv",
            "hrv",
            "ebible",
            1,
        )
        .unwrap();
        assert_eq!(parsed.len(), 167);
        assert!(parsed.iter().all(|s| s.book_usfm == "EST"));
    }
}
