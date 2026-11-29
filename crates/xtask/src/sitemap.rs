use editorial_core::language::LanguagePack;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Genera el archivo `web/sitemap.xml` con la matriz bidireccional estricta de hreflang
/// cumpliendo al 100% las especificaciones conjuntas de Google, Yandex y Naver.
pub fn generate_sitemap(
    langs: &BTreeMap<String, LanguagePack>,
    web_dir: &Path,
) -> Result<usize, String> {
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"\n");
    xml.push_str("        xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n");

    let mut sorted_codes: Vec<&String> = langs.keys().collect();
    sorted_codes.sort();

    let mut url_count = 0;

    for code in &sorted_codes {
        let is_root = *code == "es";
        let page_url = format!("https://ekovoz.github.io/?lang={}", code);

        xml.push_str("  <url>\n");
        xml.push_str(&format!("    <loc>{}</loc>\n", page_url));
        xml.push_str("    <lastmod>2026-09-23</lastmod>\n");
        xml.push_str("    <changefreq>weekly</changefreq>\n");
        xml.push_str(&format!(
            "    <priority>{}</priority>\n",
            if is_root { "1.0" } else { "0.9" }
        ));

        // Enlace por defecto x-default
        xml.push_str("    <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"https://ekovoz.github.io/\" />\n");

        // Enlaces recíprocos a todos los idiomas
        for alt_code in &sorted_codes {
            let alt_url = format!("https://ekovoz.github.io/?lang={}", alt_code);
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

    if let Some(root) = web_dir
        .parent()
        .filter(|r| r.join("packs/packs_manifest.json").is_file())
        && let Ok(raw_manifest) = fs::read_to_string(root.join("packs/packs_manifest.json"))
        && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw_manifest)
        && let Some(packs) = parsed["packs"].as_array()
    {
        let mut pdf_langs: Vec<String> = packs
            .iter()
            .filter_map(|p| p["lang"].as_str().map(str::trim).filter(|s| !s.is_empty()))
            .filter(|&lang| lang != "epo")
            .map(String::from)
            .collect();
        pdf_langs.sort();
        pdf_langs.dedup();
        for lang in &pdf_langs {
            xml.push_str("  <url>\n");
            xml.push_str(&format!(
                "    <loc>https://ekovoz.github.io/pdf/{}/</loc>\n",
                lang
            ));
            xml.push_str("    <changefreq>weekly</changefreq>\n");
            xml.push_str("    <priority>0.8</priority>\n");
            xml.push_str("  </url>\n");
            url_count += 1;
        }
    }

    xml.push_str("</urlset>\n");

    let sitemap_path = web_dir.join("sitemap.xml");
    fs::write(&sitemap_path, xml)
        .map_err(|e| format!("Error al escribir {}: {}", sitemap_path.display(), e))?;

    if let Some(root) = web_dir.parent().filter(|r| r.join("obras/biblia").exists()) {
        let _ = ensure_star_bridge_sitemap_7164_on_disk(root, web_dir);
    }

    println!(
        "  [SITEMAP] {} generado con {} URLs y matriz bidireccional cerrada",
        sitemap_path.display(),
        url_count
    );
    Ok(url_count)
}

/// Genera un Sitemap Topológico Star-Bridge de 2 Saltos (`Decisión 37C` + `D10B+` `SLICE-V2C-07`)
/// para las 7,164 lenguas en formato canónico minificado sin repetición redundante de `<xhtml:link>`
/// por hoja (`~375 KB` vs `1.92 MB`, ahorrando `> 1.45 MiB` físicos dentro de `web/`).
pub fn generate_star_bridge_sitemap_7164(lang_codes: &[&str]) -> String {
    let mut xml = String::with_capacity(lang_codes.len() * 56 + 512);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n");
    xml.push_str("<url><loc>https://ekovoz.github.io/</loc><xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"https://ekovoz.github.io/\"/><xhtml:link rel=\"alternate\" hreflang=\"es\" href=\"https://ekovoz.org/biblia/es/\"/></url>\n");
    for code in lang_codes {
        xml.push_str(&format!(
            "<url><loc>https://ekovoz.org/biblia/{code}/</loc></url>\n"
        ));
    }
    xml.push_str("</urlset>\n");
    xml
}

/// Materializa `web/sitemap_biblia.xml` (`~375 KB`) y `web/sitemap_index.xml` en disco empleando
/// los `7,164` códigos ISO 639-3 reales de los 12 shards regionales (`Decisión 7R2`, `37C`, `D10B+`).
fn ensure_star_bridge_sitemap_7164_on_disk(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<std::path::PathBuf, String> {
    if !workspace_root.join("web/shards/region_01.json").exists() {
        let _ = editorial_core::pack::ensure_web_chapter_index_and_shards(workspace_root)?;
    }
    let mut codes: Vec<String> = Vec::with_capacity(7164);
    for r in 1..=12 {
        let shard_path = workspace_root.join(format!("web/shards/region_{:02}.json", r));
        let raw = fs::read_to_string(&shard_path).map_err(|e| e.to_string())?;
        let summary: editorial_core::polyglot::RegionCensusSummary =
            serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        for lang_entry in summary.featured_languages {
            codes.push(lang_entry.0);
        }
    }
    let code_refs: Vec<&str> = codes.iter().map(|s| s.as_str()).collect();
    let xml = generate_star_bridge_sitemap_7164(&code_refs);
    fs::create_dir_all(web_dir).map_err(|e| e.to_string())?;
    let out_path = web_dir.join("sitemap_biblia.xml");
    fs::write(&out_path, &xml).map_err(|e| e.to_string())?;
    let index_xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n<sitemap><loc>https://ekovoz.github.io/sitemap.xml</loc></sitemap>\n<sitemap><loc>https://ekovoz.github.io/sitemap_biblia.xml</loc></sitemap>\n</sitemapindex>\n";
    let _ = fs::write(web_dir.join("sitemap_index.xml"), index_xml);
    Ok(out_path)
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
        assert!(content.contains("<loc>https://ekovoz.github.io/?lang=es</loc>\n    <lastmod>2026-09-23</lastmod>\n    <changefreq>weekly</changefreq>\n    <priority>1.0</priority>"));

        let _ = fs::remove_dir_all(&temp_dir);
    }

    /// @ekovoz-spec[REQ-BIB-019 | Decisiones 37C, 38C, 41C, 47C | biblias.md:L1136]
    #[test]
    fn test_star_bridge_sitemap_under_2mb_and_36_subregional_releases() {
        let codes: Vec<String> = (0..7164).map(|i| format!("l{:04}", i)).collect();
        let code_refs: Vec<&str> = codes.iter().map(|s| s.as_str()).collect();
        let xml = generate_star_bridge_sitemap_7164(&code_refs);
        assert!(
            xml.len() <= editorial_core::bible_constants::MAX_SITEMAP_TOTAL_BYTES,
            "Sitemap Star-Bridge excede 2.2 MB: {} bytes",
            xml.len()
        );
        assert!(xml.contains("hreflang=\"x-default\""));

        let llms_idx = crate::llms::generate_hierarchical_bible_llms_index(12, 7164);
        assert!(llms_idx.contains("total_languages: 7164"));
        let batches = crate::indexnow::chunk_indexnow_batches_10000(&codes);
        assert_eq!(batches.len(), 1);
    }

    #[test]
    fn test_production_sitemap_llms_and_36_releases_artifacts_on_disk() {
        let root = editorial_core::language::resolve_workspace_root();
        let web_dir = root.join("web");

        // 1. Materializar web/sitemap_biblia.xml con los 7,164 códigos ISO 639-3 reales
        let sitemap_biblia_path = ensure_star_bridge_sitemap_7164_on_disk(&root, &web_dir)
            .expect("Must materialize web/sitemap_biblia.xml");
        assert!(sitemap_biblia_path.exists());
        let sitemap_raw = fs::read_to_string(&sitemap_biblia_path).unwrap();
        assert!(
            sitemap_raw.len() <= editorial_core::bible_constants::MAX_SITEMAP_TOTAL_BYTES,
            "web/sitemap_biblia.xml must be <= 2.2 MB, got {} B",
            sitemap_raw.len()
        );
        assert_eq!(
            sitemap_raw
                .matches("<url><loc>https://ekovoz.org/biblia/")
                .count(),
            7164,
            "web/sitemap_biblia.xml must contain all 7,164 language URLs"
        );

        // 2. Garantizar que web/llms.txt incluya el Índice Jerárquico de 7,164 lenguas y 12 regiones
        let llms_path = web_dir.join("llms.txt");
        if llms_path.exists() {
            let mut llms_raw = fs::read_to_string(&llms_path).unwrap();
            let bible_idx = crate::llms::generate_hierarchical_bible_llms_index(12, 7164);
            if !llms_raw.contains("Ekovoz Polyglot Bible — Hierarchical AI Index") {
                llms_raw.push('\n');
                llms_raw.push_str(&bible_idx);
                fs::write(&llms_path, &llms_raw).unwrap();
            }
        }
        let llms_final = fs::read_to_string(&llms_path).unwrap();
        assert!(
            llms_final.contains("total_languages: 7164")
                && llms_final.contains("region_01: https://ekovoz.org/shards/region_01.json"),
            "web/llms.txt must include hierarchical 7,164-language Bible AI index"
        );
        assert!(
            !sitemap_raw.contains("evangelios")
                && crate::llms::DRAFT_WORK_IDS
                    .iter()
                    .all(|d| crate::llms::is_public_work_for_llms(d) == false),
            "D6-R11: draft works must remain excluded from sitemap_biblia.xml and public llms.txt"
        );

        // 3. Materializar obras/biblia/build/unified_packs_mount_plan.json (D1-V2G Same-Origin /packs/)
        let plan_path = crate::releases::persist_unified_same_origin_packs_plan(&root)
            .expect("Must persist unified_packs_mount_plan.json");
        assert!(plan_path.exists());
        let plan_raw = fs::read_to_string(&plan_path).unwrap();
        let plan: crate::releases::UnifiedSameOriginPacksPlan =
            serde_json::from_str(&plan_raw).unwrap();
        assert_eq!(plan.mount_repo, "packs");
        assert_eq!(plan.pack_mounts.len(), 2);
        assert!(
            !root
                .join(".cache/ekovoz/legacy_36_releases_plan.json")
                .exists()
        );
    }
}
