use editorial_core::language::LanguagePack;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn format_utc_yyyy_mm_dd(workspace_root: &Path) -> String {
    let ts = fs::metadata(workspace_root.join("packs/packs_manifest.json"))
        .and_then(|m| m.modified())
        .or_else(|_| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| std::time::UNIX_EPOCH + d))
        .unwrap_or_else(|_| std::time::SystemTime::now());
    let secs = ts
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_796_000_000);
    // Howard Hinnant civil-from-days algorithm in pure std integers
    let z = secs.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let yr = y + if m <= 2 { 1 } else { 0 };
    format!("{:04}-{:02}-{:02}", yr, m, d)
}

const HREFLANG_CORE_24: &[(&str, &str)] = &[
    ("en", "en"),
    ("es", "es"),
    ("fr", "fr"),
    ("pt", "pt"),
    ("it", "it"),
    ("id", "id"),
    ("tr", "tr"),
    ("ru", "ru"),
    ("zh-Hans", "zh-Hans"),
    ("zh-Hant", "zh-Hant"),
    ("ja", "ja"),
    ("ko", "ko"),
    ("hi", "hi"),
    ("bn", "bn"),
    ("ar", "ar"),
    ("ur", "ur"),
    ("fa", "fa"),
    ("vie", "vi"),
    ("mya", "my"),
    ("npi", "ne"),
    ("lao", "lo"),
    ("sw", "sw"),
    ("hau", "ha"),
    ("de", "de"),
];

/// Emite `web/sitemap.xml` (`0-404`, únicamente URLs físicamente respaldadas en `web/`) y `web/sitemap_index.xml`,
/// con cluster `hreflang` recíproco acotado a los `24` locales núcleo (`GOLD-127`, O(1)).
pub fn generate_canonical_sitemap_from_disk(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<usize, String> {
    fs::create_dir_all(web_dir).map_err(|e| format!("Error al crear {}: {}", web_dir.display(), e))?;
    let origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let lastmod = format_utc_yyyy_mm_dd(workspace_root);

    let mut urls: Vec<(String, &'static str, &'static str)> = Vec::new();
    if web_dir.join("index.html").is_file() {
        urls.push((format!("{}/", origin), "weekly", "1.0"));
    }
    if web_dir.join("pdf/index.html").is_file() {
        urls.push((format!("{}/pdf/", origin), "weekly", "0.9"));
    }
    if web_dir.join("datos/index.html").is_file() {
        urls.push((format!("{}/datos/", origin), "weekly", "0.8"));
    }
    if web_dir.join("llms.txt").is_file() {
        urls.push((format!("{}/llms.txt", origin), "weekly", "0.7"));
    }
    if web_dir.join("llms/biblia.md").is_file() {
        urls.push((format!("{}/llms/biblia.md", origin), "weekly", "0.7"));
    }

    let mut pdf_langs: Vec<String> = Vec::new();
    let pdf_root = web_dir.join("pdf");
    if let Ok(entries) = fs::read_dir(&pdf_root) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir()
                && p.join("index.html").is_file()
                && let Some(lang) = p.file_name().and_then(|s| s.to_str())
                && lang != "epo"
            {
                pdf_langs.push(lang.to_string());
            }
        }
    }
    pdf_langs.sort();
    for lang in &pdf_langs {
        urls.push((format!("{}/pdf/{}/", origin, lang), "monthly", "0.8"));
    }

    let active_hreflang: Vec<(&str, &str)> = HREFLANG_CORE_24
        .iter()
        .copied()
        .filter(|(slug, _)| pdf_langs.iter().any(|l| l == slug))
        .collect();
    let pdf_hub_loc = format!("{}/pdf/", origin);

    let mut xml = String::with_capacity(urls.len() * 140 + 4096);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"\n");
    xml.push_str("        xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n");
    for (loc, freq, prio) in &urls {
        xml.push_str("  <url>\n");
        xml.push_str(&format!("    <loc>{}</loc>\n", loc));
        xml.push_str(&format!("    <lastmod>{}</lastmod>\n", lastmod));
        xml.push_str(&format!("    <changefreq>{}</changefreq>\n", freq));
        xml.push_str(&format!("    <priority>{}</priority>\n", prio));
        if loc == &format!("{}/", origin) {
            xml.push_str(&format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}/\" />\n",
                origin
            ));
        } else if loc == &pdf_hub_loc
            || active_hreflang
                .iter()
                .any(|(slug, _)| loc == &format!("{}/pdf/{}/", origin, slug))
        {
            xml.push_str(&format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\" />\n",
                pdf_hub_loc
            ));
            for (slug, hreflang) in &active_hreflang {
                xml.push_str(&format!(
                    "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}/pdf/{}/\" />\n",
                    hreflang, origin, slug
                ));
            }
        }
        xml.push_str("  </url>\n");
    }
    xml.push_str("</urlset>\n");

    let sitemap_path = web_dir.join("sitemap.xml");
    fs::write(&sitemap_path, xml)
        .map_err(|e| format!("Error al escribir {}: {}", sitemap_path.display(), e))?;

    let phantom_biblia = web_dir.join("sitemap_biblia.xml");
    if phantom_biblia.exists() {
        let _ = fs::remove_file(&phantom_biblia);
    }

    let index_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n<sitemap><loc>{}/sitemap.xml</loc><lastmod>{}</lastmod></sitemap>\n</sitemapindex>\n",
        origin, lastmod
    );
    fs::write(web_dir.join("sitemap_index.xml"), index_xml)
        .map_err(|e| format!("Error al escribir sitemap_index.xml: {}", e))?;

    Ok(urls.len())
}

/// Genera `web/sitemap.xml` con hreflang recíproco y delega al motor `0-404` cuando hay árbol real en disco.
pub fn generate_sitemap(
    langs: &BTreeMap<String, LanguagePack>,
    web_dir: &Path,
) -> Result<usize, String> {
    let root_guess = web_dir.parent().unwrap_or(web_dir);
    let origin = crate::seo_origin::resolve_canonical_origin(root_guess);
    let lastmod = if root_guess.join("packs/packs_manifest.json").is_file() {
        format_utc_yyyy_mm_dd(root_guess)
    } else {
        "2026-11-30".to_string()
    };

    if web_dir.join("pdf/index.html").is_file() {
        return generate_canonical_sitemap_from_disk(root_guess, web_dir);
    }

    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"\n");
    xml.push_str("        xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n");

    let mut sorted_codes: Vec<&String> = langs.keys().collect();
    sorted_codes.sort();

    let mut url_count = 0;

    for code in &sorted_codes {
        let is_root = *code == "es";
        let page_url = format!("{}/?lang={}", origin, code);

        xml.push_str("  <url>\n");
        xml.push_str(&format!("    <loc>{}</loc>\n", page_url));
        xml.push_str(&format!("    <lastmod>{}</lastmod>\n", lastmod));
        xml.push_str("    <changefreq>weekly</changefreq>\n");
        xml.push_str(&format!(
            "    <priority>{}</priority>\n",
            if is_root { "1.0" } else { "0.9" }
        ));

        xml.push_str(&format!(
            "    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}/\" />\n",
            origin
        ));

        for alt_code in &sorted_codes {
            let alt_url = format!("{}/?lang={}", origin, alt_code);
            let hreflang_attr = if *alt_code == "zh-Hans" {
                "zh"
            } else {
                alt_code.as_str()
            };
            xml.push_str(&format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\" />\n",
                hreflang_attr, alt_url
            ));
        }

        xml.push_str("  </url>\n");
        url_count += 1;
    }

    xml.push_str("</urlset>\n");

    let sitemap_path = web_dir.join("sitemap.xml");
    fs::write(&sitemap_path, xml)
        .map_err(|e| format!("Error al escribir {}: {}", sitemap_path.display(), e))?;

    let phantom_biblia = web_dir.join("sitemap_biblia.xml");
    if phantom_biblia.exists() {
        let _ = fs::remove_file(&phantom_biblia);
    }

    println!(
        "  [SITEMAP] {} generado con {} URLs sin 404",
        sitemap_path.display(),
        url_count
    );
    Ok(url_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_mock_lang(code: &str, locale: &str) -> LanguagePack {
        LanguagePack {
            code: code.to_string(),
            slug: code.to_string(),
            name: code.to_uppercase(),
            autonym: code.to_uppercase(),
            direction: if code == "ar" {
                "rtl".to_string()
            } else {
                "ltr".to_string()
            },
            script: "latin".to_string(),
            font_family: "Noto Sans".to_string(),
            line_height_scale: 1.0,
            font_size_scale: 1.0,
            locale: locale.to_string(),
            approved: true,
        }
    }

    #[test]
    fn test_generate_sitemap_cartesian_structure() {
        let mut langs = BTreeMap::new();
        langs.insert("es".to_string(), create_mock_lang("es", "es_ES"));
        langs.insert("en".to_string(), create_mock_lang("en", "en_US"));
        langs.insert("zh-Hans".to_string(), create_mock_lang("zh-Hans", "zh_CN"));

        let temp_dir = std::env::temp_dir().join("ekovoz_test_sitemap");
        fs::create_dir_all(&temp_dir).unwrap();

        let count = generate_sitemap(&langs, &temp_dir).expect("Debe generar sitemap");
        assert_eq!(count, 3);

        let content = fs::read_to_string(temp_dir.join("sitemap.xml")).unwrap();
        assert!(content.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(content.contains("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\""));
        assert!(content.contains("xmlns:xhtml=\"http://www.w3.org/1999/xhtml\""));

        // x-default debe estar presente
        assert!(content.contains("hreflang=\"x-default\" href=\"https://ekovoz.github.io/\""));

        // zh-Hans debe mapearse a "zh"
        assert!(
            content.contains("hreflang=\"zh\" href=\"https://ekovoz.github.io/?lang=zh-Hans\"")
        );

        // Prioridad de es debe ser 1.0, otros 0.9
        assert!(content.contains("<loc>https://ekovoz.github.io/?lang=es</loc>"));
        assert!(content.contains("<priority>1.0</priority>"));

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_canonical_sitemap_zero_404_and_no_phantom_biblia_urls() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let web_dir = root.join("web");
        fs::create_dir_all(web_dir.join("pdf/es")).unwrap();
        fs::create_dir_all(web_dir.join("pdf/zh-Hans")).unwrap();
        fs::create_dir_all(web_dir.join("llms")).unwrap();
        fs::write(web_dir.join("index.html"), "<html></html>").unwrap();
        fs::write(web_dir.join("pdf/index.html"), "<html></html>").unwrap();
        fs::write(web_dir.join("pdf/es/index.html"), "<html>es</html>").unwrap();
        fs::write(web_dir.join("pdf/zh-Hans/index.html"), "<html>zh</html>").unwrap();
        fs::write(web_dir.join("llms.txt"), "# llms").unwrap();
        fs::write(web_dir.join("llms/biblia.md"), "# biblia").unwrap();
        fs::write(web_dir.join("sitemap_biblia.xml"), "stale").unwrap();

        let count = generate_canonical_sitemap_from_disk(root, &web_dir).unwrap();
        assert_eq!(count, 6);
        assert!(!web_dir.join("sitemap_biblia.xml").exists());

        let xml = fs::read_to_string(web_dir.join("sitemap.xml")).unwrap();
        assert!(xml.contains("https://ekovoz.github.io/pdf/zh-Hans/"));
        assert!(xml.contains("https://ekovoz.github.io/pdf/es/"));
        assert!(!xml.contains("ekovoz.org"));
        assert!(!xml.contains("evangelios"));

        let idx_xml = fs::read_to_string(web_dir.join("sitemap_index.xml")).unwrap();
        assert!(idx_xml.contains("https://ekovoz.github.io/sitemap.xml"));
        assert!(!idx_xml.contains("sitemap_biblia.xml"));

        let codes: Vec<String> = (0..10).map(|i| format!("https://ekovoz.github.io/pdf/l{}/", i)).collect();
        let batches = crate::indexnow::chunk_indexnow_batches_10000(&codes);
        assert_eq!(batches.len(), 1);
    }
}
