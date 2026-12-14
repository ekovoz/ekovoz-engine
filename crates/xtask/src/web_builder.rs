use std::fs;
use std::path::Path;

pub fn load_flat_i18n_map(path: &Path) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    if let Ok(raw) = fs::read_to_string(path)
        && let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(&raw)
    {
        if let Some(serde_json::Value::Object(msgs)) = map.get("messages") {
            for (k, v) in msgs {
                if let Some(s) = v.as_str() {
                    out.insert(k.clone(), s.to_string());
                }
            }
        }
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                out.insert(k, s.to_string());
            }
        }
    }
    out
}

pub fn apply_data_i18n_prerender(
    html: &mut String,
    loc_map: &std::collections::BTreeMap<String, String>,
    en_map: &std::collections::BTreeMap<String, String>,
) {
    let mut keys: Vec<&String> = en_map.keys().collect();
    for k in loc_map.keys() {
        if !en_map.contains_key(k) {
            keys.push(k);
        }
    }
    for key in keys {
        let val = loc_map
            .get(key)
            .filter(|s| !s.is_empty())
            .or_else(|| en_map.get(key))
            .cloned()
            .unwrap_or_default();
        if val.is_empty() {
            continue;
        }
        let pattern = format!("data-i18n=\"{}\"", key);
        let mut search_from = 0;
        while let Some(rel_pos) = html[search_from..].find(&pattern) {
            let attr_pos = search_from + rel_pos;
            if let Some(close_open_tag) = html[attr_pos..].find('>') {
                let content_start = attr_pos + close_open_tag + 1;
                if let Some(next_lt) = html[content_start..].find('<') {
                    let content_end = content_start + next_lt;
                    html.replace_range(content_start..content_end, &val);
                    search_from = content_start + val.len();
                    continue;
                }
            }
            search_from = attr_pos + pattern.len();
        }
    }
}

/// Verifica en memoria los 16 catálogos de `web/i18n/<locale>.json` sobre `web/index.html` y purga
/// cualquier subdirectorio estático `web/<lang>/` o clon `web/ekovoz.html` (`D1-R+` · `ARB-EKOVOZ-60`).
pub fn verify_single_tree_i18n_catalogs(web_dir: &Path) -> Result<(usize, String, String), String> {
    let template_path = web_dir.join("index.html");
    let template_raw = fs::read_to_string(&template_path).map_err(|e| e.to_string())?;
    let i18n_dir = web_dir.join("i18n");
    let en_map = load_flat_i18n_map(&i18n_dir.join("en.json"));

    let ekovoz_clone = web_dir.join("ekovoz.html");
    if ekovoz_clone.exists() {
        let _ = fs::remove_file(&ekovoz_clone);
    }
    let legacy_pages_dir = web_dir.join("data/pages");
    if legacy_pages_dir.exists() {
        let _ = fs::remove_dir_all(&legacy_pages_dir);
    }

    let locales = [
        ("en", "en", "en_US", "ltr", "en"),
        ("es", "es", "es_ES", "ltr", "es"),
        ("fr", "fr", "fr_FR", "ltr", "fr"),
        ("pt", "pt", "pt_PT", "ltr", "pt"),
        ("it", "it", "it_IT", "ltr", "it"),
        ("id", "id", "id_ID", "ltr", "id"),
        ("tr", "tr", "tr_TR", "ltr", "tr"),
        ("ru", "ru", "ru_RU", "ltr", "ru"),
        ("zh-Hans", "zh", "zh_CN", "ltr", "zh"),
        ("ja", "ja", "ja_JP", "ltr", "ja"),
        ("ko", "ko", "ko_KR", "ltr", "ko"),
        ("hi", "hi", "hi_IN", "ltr", "hi"),
        ("bn", "bn", "bn_BD", "ltr", "bn"),
        ("ar", "ar", "ar_SA", "rtl", "ar"),
        ("ur", "ur", "ur_PK", "rtl", "ur"),
        ("fa", "fa", "fa_IR", "rtl", "fa"),
    ];

    let mut count = 0usize;
    let mut es_rendered = String::new();
    let mut ar_rendered = String::new();

    for (code, slug, og_locale, dir, dist_code) in locales {
        let target_dir = web_dir.join(slug);
        if target_dir.exists() {
            let _ = fs::remove_dir_all(&target_dir);
        }

        let loc_map = load_flat_i18n_map(&i18n_dir.join(format!("{}.json", code)));
        let mut c = template_raw.clone();

        if let Some(pos) = c.find("<html")
            && let Some(end) = c[pos..].find('>')
        {
            let html_tag = format!("<html lang=\"{}\" dir=\"{}\">", code, dir);
            c.replace_range(pos..pos + end + 1, &html_tag);
        }

        if let Some(title) = loc_map
            .get("mostrador.title")
            .or_else(|| en_map.get("mostrador.title"))
            && let (Some(start), Some(end)) = (c.find("<title>"), c.find("</title>"))
        {
            c.replace_range(start + 7..end, title);
        }

        let canonical_target = if slug == "en" {
            "https://ekovoz.github.io/".to_string()
        } else {
            format!("https://ekovoz.github.io/?lang={}", code)
        };
        if let Some(pos) = c.find("<link rel=\"canonical\"")
            && let Some(end) = c[pos..].find('>')
        {
            let tag = format!("<link rel=\"canonical\" href=\"{}\">", canonical_target);
            c.replace_range(pos..pos + end + 1, &tag);
        }
        if let Some(pos) = c.find("<meta property=\"og:locale\"")
            && let Some(end) = c[pos..].find('>')
        {
            let tag = format!("<meta property=\"og:locale\" content=\"{}\">", og_locale);
            c.replace_range(pos..pos + end + 1, &tag);
        }

        apply_data_i18n_prerender(&mut c, &loc_map, &en_map);

        c = c.replace(
            "/dist/en/v1/mostrador/felices-en-v1-sheets.pdf",
            &format!(
                "/dist/{}/v1/mostrador/felices-{}-v1-sheets.pdf",
                dist_code, dist_code
            ),
        );
        c = c.replace(
            "/dist/en/v1/mostrador/felices-en-v1-booklet.pdf",
            &format!(
                "/dist/{}/v1/mostrador/felices-{}-v1-booklet.pdf",
                dist_code, dist_code
            ),
        );

        if slug == "es" {
            es_rendered = c.clone();
        } else if slug == "ar" {
            ar_rendered = c.clone();
        }
        count += 1;
    }

    Ok((count, es_rendered, ar_rendered))
}

pub const CORE_STATIC_PDF_LANDINGS_CAP: usize = 300;

/// Delega a `crate::seo_landings::emit_verified_pdf_landing_pages` (`D3-SEO..D9-SEO`)
/// conservando `web_builder.rs` acotado por LCOM4.
pub fn emit_verified_pdf_landing_pages(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<Vec<String>, String> {
    crate::seo_landings::emit_verified_pdf_landing_pages(workspace_root, web_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prerender_es_contains_es_strings_and_ar_is_rtl_and_size_bounded() {
        let root = editorial_core::language::resolve_workspace_root();
        let web_dir = root.join("web");
        let (count, es_html, ar_html) = verify_single_tree_i18n_catalogs(&web_dir)
            .expect("verify_single_tree_i18n_catalogs must succeed");
        assert_eq!(count, 16);

        let index_bytes = fs::read(web_dir.join("index.html")).unwrap().len();
        assert!(
            !web_dir.join("es/index.html").exists(),
            "D1-R+: static clone web/es/index.html must not exist on disk"
        );
        assert!(
            !web_dir.join("ar/index.html").exists(),
            "D1-R+: static clone web/ar/index.html must not exist on disk"
        );
        assert!(
            !web_dir.join("ekovoz.html").exists(),
            "D1-R+: static clone web/ekovoz.html must not exist on disk"
        );

        assert!(es_html.contains("<html lang=\"es\" dir=\"ltr\">"));
        assert!(
            es_html.contains("Mostrador")
                || es_html.contains("Biblia")
                || es_html.contains("Dosis"),
            "in-memory es projection must contain Spanish strings"
        );
        assert!(ar_html.contains("<html lang=\"ar\" dir=\"rtl\">"));
        assert!(
            es_html.len() <= index_bytes + 8192,
            "projected es HTML ({}) must not bloat above index.html ({})",
            es_html.len(),
            index_bytes
        );
        assert!(
            es_html.contains("rel=\"alternate\" hreflang=\"x-default\"")
                && es_html.contains("rel=\"canonical\" href=\"https://ekovoz.github.io/?lang=es\""),
            "Single-Tree SPA projection must keep x-default hreflang and localized canonical"
        );
    }

    #[test]
    fn test_emit_verified_pdf_landing_pages_creates_all_active_under_4kb_zero_tier4_zero_epo() {
        let root = editorial_core::language::resolve_workspace_root();
        let tmp_web = std::env::temp_dir().join("ekovoz_test_pdf_landing_pages");
        let _ = fs::remove_dir_all(&tmp_web);
        for stale in ["pdf/tlh", "pdf/epo"] {
            let orphan_dir = tmp_web.join(stale);
            fs::create_dir_all(&orphan_dir).unwrap();
            fs::write(orphan_dir.join("index.html"), "stale").unwrap();
        }

        let langs = emit_verified_pdf_landing_pages(&root, &tmp_web)
            .expect("emit_verified_pdf_landing_pages must succeed");
        assert!(langs.len() >= 242 && langs.len() <= CORE_STATIC_PDF_LANDINGS_CAP, "Expected all active living PDF landing pages, got {}", langs.len());
        assert!(tmp_web.join("pdf/index.html").is_file(), "Static zero-JS web/pdf/index.html hub must exist");
        assert!(!langs.iter().any(|l| l == "epo"));
        assert!(
            !tmp_web.join("pdf/tlh").exists() && !tmp_web.join("pdf/epo").exists(),
            "Tier 4 and epo orphan directories must be pruned"
        );
        for lang in &langs {
            let page = tmp_web.join("pdf").join(lang).join("index.html");
            assert!(page.is_file());
            let bytes = fs::read(&page).unwrap();
            assert!(bytes.len() <= crate::seo_landings::MAX_SINGLE_LANDING_BYTES);
            let txt = String::from_utf8_lossy(&bytes);
            assert!(txt.contains("DigitalDocument"));
        }
        let _ = fs::remove_dir_all(&tmp_web);
    }
}
