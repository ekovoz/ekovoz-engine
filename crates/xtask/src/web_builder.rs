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

pub const CORE_STATIC_PDF_LANDINGS_CAP: usize = 50;

/// Emite la ruta unificada `web/pdf/index.html` (`?lang=<id>`) más páginas estáticas ligeras `< 4 KB`
/// en `web/pdf/<lang>/index.html` hasta `CORE_STATIC_PDF_LANDINGS_CAP` para mantener `web/` acotado en O(1) (`D5-ESC`).
pub fn emit_verified_pdf_landing_pages(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<Vec<String>, String> {
    fn pdf_landing_copy(
        lang: &str,
    ) -> (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    ) {
        match lang {
            "es" | "es-1909" => (
                "Biblia PDF para imprimir",
                "Edición verificada lista para imprimir doble cara por etapas sin internet.",
                "1. PDF de este capítulo (<= 12 págs.)",
                "2. Cuadernillo de estudio (doble cara)",
                "3. Biblia completa por bloques",
                "Abrir vista previa de impresión",
                "Paquete completo sin conexión",
            ),
            "fr" => (
                "Bible PDF à imprimer",
                "Édition vérifiée prête pour l'impression recto-verso hors ligne par étapes.",
                "1. PDF du chapitre (<= 12 p.)",
                "2. Livret d'étude (recto-verso)",
                "3. Bible complète par livrets",
                "Ouvrir l'aperçu d'impression",
                "Pack complet hors ligne",
            ),
            "pt" => (
                "Bíblia PDF para imprimir",
                "Edição verificada pronta para impressão frente e verso offline por etapas.",
                "1. PDF deste capítulo (<= 12 p.)",
                "2. Livreto de estudo (frente e verso)",
                "3. Bíblia completa em etapas",
                "Abrir visualização de impressão",
                "Pacote completo offline",
            ),
            "ar" => (
                "الكتاب المقدس PDF للطباعة",
                "نسخة موثقة جاهزة للطباعة على الوجهين دون إنترنت على مراحل.",
                "1. ملف PDF لهذا الأصحاح",
                "2. كتيب دراسة قابل للطباعة",
                "3. الكتاب المقدس الكامل للطباعة",
                "فتح معاينة الطباعة الحية",
                "حزمة الكتاب المقدس للعمل دون إنترنت",
            ),
            "stp" => (
                "Biblia O'dam (27 libros NT) PDF",
                "Nuevo Testamento O'dam (27 libros verificados + borrador comunitario AT) listo para imprimir doble cara.",
                "1. PDF de este capítulo (<= 12 págs.)",
                "2. Cuadernillo de estudio (doble cara)",
                "3. Nuevo Testamento (27 libros · etapas)",
                "Abrir vista previa de impresión",
                "Paquete O'dam sin conexión (27 NT)",
            ),
            _ => (
                "Printable Bible PDF",
                "Verified offline scripture edition ready for staged two-sided home printing.",
                "1. This Chapter PDF (<= 12 pp.)",
                "2. Printable Study Booklet PDF",
                "3. Full Bible PDF Stages & Formats",
                "Open Live Print Preview",
                "Verified Offline Bible Pack",
            ),
        }
    }

    let manifest_path = workspace_root.join("packs/packs_manifest.json");
    let raw = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed reading {}: {e}", manifest_path.display()))?;
    let mut active_registry_langs: Option<std::collections::BTreeSet<String>> = None;
    if workspace_root
        .join("obras/biblia/corpora_registry.toml")
        .is_file()
    {
        let reg =
            crate::web_data::corpora_registry::load_and_validate_corpora_registry(workspace_root)?;
        if reg
            .corpus
            .iter()
            .any(|e| e.tier > 3 && e.status == "active")
        {
            return Err("Tier 4 entries must never be active in corpora_registry.toml".to_string());
        }
        active_registry_langs = Some(
            reg.corpus
                .iter()
                .filter(|e| e.status == "active" && e.lang_code != "epo")
                .map(|e| e.lang_code.clone())
                .collect(),
        );
    }
    let val: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid JSON in {}: {e}", manifest_path.display()))?;
    let packs = val["packs"]
        .as_array()
        .ok_or_else(|| "packs_manifest.json missing 'packs' array".to_string())?;

    let pdf_root = web_dir.join("pdf");
    fs::create_dir_all(&pdf_root).map_err(|e| e.to_string())?;
    let unified_src = workspace_root.join("web/pdf/index.html");
    if unified_src.is_file() && pdf_root != workspace_root.join("web/pdf")
        && let Ok(unified_html) = fs::read_to_string(&unified_src)
    {
        fs::write(pdf_root.join("index.html"), unified_html).map_err(|e| e.to_string())?;
    }

    let mut verified_langs: Vec<String> = packs
        .iter()
        .filter_map(|p| p["lang"].as_str().map(|s| s.trim().to_string()))
        .filter(|s| {
            !s.is_empty()
                && s != "epo"
                && active_registry_langs
                    .as_ref()
                    .is_none_or(|set| set.contains(s))
        })
        .collect();
    if verified_langs.len() > CORE_STATIC_PDF_LANDINGS_CAP {
        verified_langs.sort_by_key(|lang| {
            let is_core = crate::web_data::is_core_web_book_names_lang(lang);
            (!is_core, lang.clone())
        });
        verified_langs.truncate(CORE_STATIC_PDF_LANDINGS_CAP);
    }
    let verified_set: std::collections::BTreeSet<&str> =
        verified_langs.iter().map(|s| s.as_str()).collect();

    if let Ok(existing) = fs::read_dir(&pdf_root) {
        for entry in existing.flatten() {
            let p = entry.path();
            if p.is_dir()
                && let Some(name) = p.file_name().and_then(|n| n.to_str())
                && !verified_set.contains(name)
            {
                let _ = fs::remove_dir_all(&p);
            }
        }
    }

    let css = "body{margin:0;background:#f8f5f0;color:#1c1917;font-family:system-ui,-apple-system,sans-serif;line-height:1.5}main{max-width:42rem;margin:0 auto;padding:1.25rem}.hd{display:flex;align-items:center;justify-content:space-between;gap:.5rem;margin-bottom:.75rem}.bdg{font-size:.82rem;color:#1c1917;font-weight:600;padding:.2rem .55rem;border:1px solid #d6cec2;border-radius:999px;background:#fff}h1{font-size:1.45rem;margin:0 0 .5rem}ul{list-style:none;padding:0;display:grid;gap:.65rem;margin:1rem 0}a{min-height:48px;display:flex;align-items:center;padding:.55rem .9rem;border-radius:10px;border:1px solid #d6cec2;background:#fff;color:#1c1917;font-weight:600;text-decoration:none}a.p{background:#1c1917;color:#fff;border-color:#1c1917}.ft{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.65rem;margin-top:1rem}@media(max-width:520px){.ft{grid-template-columns:1fr}}";

    for lang in &verified_langs {
        let dir = pdf_root.join(lang);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let dir_attr = if matches!(lang.as_str(), "ar" | "fa" | "ur" | "he") {
            "rtl"
        } else {
            "ltr"
        };
        let (title, intro, s1, s2, s3, open_app, pack_lbl) = pdf_landing_copy(lang);
        let app_href = format!("../../?work=biblia&ui={}&lang={}", lang, lang);
        let stage1_href = format!(
            "../../?work=biblia&ui={}&lang={}&intent=print&dose=1",
            lang, lang
        );
        let stage2_href = format!(
            "../../?work=biblia&ui={}&lang={}&intent=print&dose=2",
            lang, lang
        );
        let stage3_href = format!(
            "../../?work=biblia&ui={}&lang={}&intent=print&dose=3",
            lang, lang
        );
        let pack_href = format!("../../?work=biblia&ui={}&lang={}&intent=vault", lang, lang);
        let ld_json = format!(
            "{{\"@context\":\"https://schema.org\",\"@type\":\"DigitalDocument\",\"name\":\"Holy Bible PDF ({lang})\",\"inLanguage\":\"{lang}\",\"isAccessibleForFree\":true,\"url\":\"https://ekovoz.github.io/pdf/{lang}/\"}}",
            lang = lang
        );
        let html = format!(
            "<!DOCTYPE html>\n<html lang=\"{lang}\" dir=\"{dir_attr}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{title} ({lang}) — Ekovoz</title>\n<link rel=\"canonical\" href=\"https://ekovoz.github.io/pdf/{lang}/\">\n<script type=\"application/ld+json\">{ld_json}</script>\n<style>{css}</style>\n</head>\n<body>\n<main>\n<header class=\"hd\"><a href=\"{app}\">← Ekovoz</a><span class=\"bdg\">{lang} · PDF</span></header>\n<h1>{title} ({lang})</h1>\n<p>{intro}</p>\n<ul>\n<li><a class=\"p\" href=\"{stage1}\">{s1}</a></li>\n<li><a href=\"{stage2}\">{s2}</a></li>\n<li><a href=\"{stage3}\">{s3}</a></li>\n</ul>\n<div class=\"ft\"><a href=\"{app}\">{open_app}</a><a href=\"{pack}\">{pack_lbl}</a></div>\n</main>\n</body>\n</html>\n",
            lang = lang,
            dir_attr = dir_attr,
            title = title,
            intro = intro,
            s1 = s1,
            s2 = s2,
            s3 = s3,
            open_app = open_app,
            pack_lbl = pack_lbl,
            css = css,
            ld_json = ld_json,
            stage1 = stage1_href,
            stage2 = stage2_href,
            stage3 = stage3_href,
            app = app_href,
            pack = pack_href,
        );
        if html.len() >= 4096 {
            return Err(format!(
                "Generated SEO page web/pdf/{}/index.html ({} B) exceeds 4096 B budget",
                lang,
                html.len()
            ));
        }
        fs::write(dir.join("index.html"), html).map_err(|e| e.to_string())?;
    }

    Ok(verified_langs)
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
            es_html.contains("rel=\"alternate\" hreflang=\"es\"")
                && es_html.contains("rel=\"alternate\" hreflang=\"en\""),
            "hreflang links must be reciprocal"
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
        assert!(langs.len() >= 27 && langs.len() <= CORE_STATIC_PDF_LANDINGS_CAP, "Expected bounded active living PDF landing pages, got {}", langs.len());
        assert!(root.join("web/pdf/index.html").is_file(), "Unified web/pdf/index.html route must exist");
        assert!(!langs.iter().any(|l| l == "epo"));
        assert!(
            !tmp_web.join("pdf/tlh").exists() && !tmp_web.join("pdf/epo").exists(),
            "Tier 4 and epo orphan directories must be pruned"
        );
        for lang in &langs {
            let page = tmp_web.join("pdf").join(lang).join("index.html");
            assert!(page.is_file());
            let bytes = fs::read(&page).unwrap();
            assert!(bytes.len() < 4096);
            let txt = String::from_utf8_lossy(&bytes);
            assert!(txt.contains("DigitalDocument"));
        }
        let _ = fs::remove_dir_all(&tmp_web);
    }
}
