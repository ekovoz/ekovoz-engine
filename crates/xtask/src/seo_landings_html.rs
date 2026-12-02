//! Renderizado HTML L0 puro (`0` IO de disco) para cápsulas `/pdf/<slug>/` y hub `/pdf/index.html`.
//! Extraído de `seo_landings.rs` (`S-C77C-01`, Parnas L0) con enlace secundario visible a `archive.org`,
//! enriquecimiento `0-NC/0-ND` en portales núcleo y sección estática de ZIPs portátiles para diáspora.

use std::collections::BTreeMap;

use crate::direct_pdfs_and_og::DirectPdfEntry;
use crate::seo_landings::LandingSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubRegionalZipLink {
    pub id: String,
    pub title: String,
    pub filename: String,
    pub langs: Vec<String>,
    pub release_url: String,
    pub archive_url: String,
    pub bytes: usize,
    pub sha256: String,
}

pub fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn json_escape_inner(raw: &str) -> String {
    let serialized = serde_json::to_string(raw).unwrap_or_else(|_| "\"\"".to_string());
    serialized
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or("")
        .to_string()
}

pub fn truncate_chars(raw: &str, max_chars: usize) -> String {
    let clean: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut count = 0usize;
    let mut end_byte = clean.len();
    for (idx, _) in clean.char_indices() {
        if count == max_chars {
            end_byte = idx;
            break;
        }
        count += 1;
    }
    if end_byte < clean.len() {
        format!("{}…", clean[..end_byte].trim_end())
    } else {
        clean
    }
}

pub fn is_rtl_language(lang: &str, script: &str) -> bool {
    let base = lang
        .split(['-', '_'])
        .next()
        .unwrap_or(lang)
        .to_ascii_lowercase();
    matches!(
        script,
        "Arab" | "Hebr" | "Syrc" | "Thaa" | "Nkoo" | "Adlm"
    ) || matches!(
        base.as_str(),
        "ar" | "arb"
            | "fa"
            | "pes"
            | "ur"
            | "urd"
            | "he"
            | "heb"
            | "ps"
            | "pus"
            | "sd"
            | "snd"
            | "ug"
            | "uig"
            | "yi"
            | "yid"
            | "syr"
            | "dv"
            | "ckb"
            | "azb"
            | "pnb"
    )
}

pub fn macro_region_title(region_id: u8) -> &'static str {
    match region_id {
        1 => "Mesoamérica, Andes y Amazonía · Americas Indigenous",
        2 => "Norteamérica y Caribe · North America & Caribbean",
        3 => "Europa Occidental y Mediterráneo · Western Europe & Mediterranean",
        4 => "Europa Oriental y Cáucaso · Eastern Europe & Caucasus",
        5 => "Asia Central y Eurasia · Central Asia",
        6 => "Oriente Medio y Norte de África · MENA",
        7 => "África Occidental y Sahel · West Africa & Sahel",
        8 => "África Oriental, Central y Austral · Sub-Saharan Africa",
        9 => "Asia del Sur · South Asia",
        10 => "Asia Oriental · East Asia",
        11 => "Sudeste Asiático · Southeast Asia",
        _ => "Oceanía y Pacífico · Oceania & Pacific",
    }
}

const HREFLANG_CORE_24_HEAD: &[(&str, &str)] = &[
    ("en", "en"), ("es", "es"), ("fr", "fr"), ("pt", "pt"), ("it", "it"), ("id", "id"),
    ("tr", "tr"), ("ru", "ru"), ("zh-Hans", "zh-Hans"), ("zh-Hant", "zh-Hant"), ("ja", "ja"),
    ("ko", "ko"), ("hi", "hi"), ("bn", "bn"), ("ar", "ar"), ("ur", "ur"), ("fa", "fa"),
    ("vie", "vi"), ("mya", "my"), ("npi", "ne"), ("lao", "lo"), ("sw", "sw"), ("hau", "ha"),
    ("de", "de"),
];

pub fn build_core_hreflang_head_links(lang: &str, origin: &str) -> String {
    if !HREFLANG_CORE_24_HEAD.iter().any(|(slug, _)| *slug == lang) {
        return String::new();
    }
    let mut out = format!("<link rel=\"alternate\" hreflang=\"x-default\" href=\"{}/pdf/\">\n", origin);
    for (slug, hreflang) in HREFLANG_CORE_24_HEAD {
        out.push_str(&format!(
            "<link rel=\"alternate\" hreflang=\"{}\" href=\"{}/pdf/{}/\">\n",
            hreflang, origin, slug
        ));
    }
    out
}

pub fn render_capsule_html(
    spec: &LandingSpec,
    origin: &str,
    neighbors: &[&LandingSpec],
    total_editions: usize,
    direct_pdf: Option<&DirectPdfEntry>,
) -> String {
    let css = "body{margin:0;background:#f8f5f0;color:#1c1917;font-family:system-ui,-apple-system,sans-serif;line-height:1.55}main{max-width:46rem;margin:0 auto;padding:1.15rem}.hd{display:flex;align-items:center;justify-content:space-between;gap:.5rem;margin-bottom:.75rem}.bdg{font-size:.82rem;color:#69300c;font-weight:700;padding:.2rem .6rem;border:1px solid #d6cec2;border-radius:999px;background:#fff}h1{font-size:1.38rem;margin:0 0 .4rem}h2{font-size:1.02rem;margin:1rem 0 .4rem}.btn{min-height:44px;display:inline-flex;align-items:center;padding:.5rem .85rem;border-radius:10px;border:1px solid #d6cec2;background:#fff;color:#1c1917;font-weight:600;text-decoration:none}.p{background:#69300c;color:#fff;border-color:#69300c}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(12rem,1fr));gap:.55rem;margin:.8rem 0}.qt{margin:.45rem 0;padding:.55rem .75rem;border-left:3px solid #69300c;background:#fff;border-radius:6px}.qt cite{display:block;font-size:.78rem;color:#69300c;font-style:normal;font-weight:700}.meta{font-size:.86rem;color:#4a4036}.tags{display:flex;flex-wrap:wrap;gap:.35rem;margin:.5rem 0}.tags a,.tags span{font-size:.78rem;padding:.2rem .5rem;border-radius:6px;border:1px solid #d6cec2;background:#fff;color:#1c1917;text-decoration:none}";

    let dir_attr = if is_rtl_language(&spec.lang, &spec.script) {
        "rtl"
    } else {
        "ltr"
    };
    let canonical = format!("{}/pdf/{}/", origin, spec.lang);
    let pack_kb = ((spec.pack_bytes as f64) / 1024.0).round() as usize;
    let ui_hint = crate::seo_landings_i18n::resolve_ui_hint(&spec.lang, &spec.iso3, spec.macro_region_id);
    let ui_s = crate::seo_landings_i18n::landing_strings(ui_hint);
    let clean_en = if ui_hint == "es" {
        spec.english_name.trim().to_string()
    } else {
        crate::seo_landings_meta::canonical_english_language_name(&spec.lang, &spec.iso3, &spec.english_name)
    };
    let same_name = clean_en.is_empty() || spec.autonym.eq_ignore_ascii_case(&clean_en);
    let clir_name = if same_name {
        format!("{} ({})", spec.autonym, spec.lang)
    } else {
        format!("{} · {} ({})", spec.autonym, clean_en, spec.lang)
    };
    let seo_meta = crate::seo_landings_meta::build_localized_seo_meta(
        &clir_name,
        &spec.translation_name,
        &spec.spdx_license,
        spec.tier,
        spec.books_count,
        spec.verses_count,
        pack_kb,
        ui_hint,
        ui_s,
    );
    let bridge_pair = crate::seo_landings_meta::resolve_diglossic_bridge_pair(&spec.lang, &spec.iso3, ui_hint);
    let app_href = format!(
        "../../?work=biblia&ui={}&lang={}&book={}&chapter={}",
        ui_hint, spec.lang, spec.first_book, spec.first_chapter
    );
    let print_shop_href = format!("{}&intent=print&dose=1&edition=01_1col_lectura", app_href);
    let stage2 = format!("{}&intent=print&dose=2", app_href);
    let stage3 = format!("{}&intent=print&dose=3", app_href);
    let vault = format!("{}&intent=vault", app_href);

    let alt_name_json = if clean_en.is_empty() {
        format!("[\"{}\",\"{}\"]", json_escape_inner(&spec.autonym), json_escape_inner(&spec.lang))
    } else {
        format!(
            "[\"{}\",\"{}\",\"{}\"]",
            json_escape_inner(&spec.autonym),
            json_escape_inner(&clean_en),
            json_escape_inner(&spec.lang)
        )
    };

    let distribution_json = if let Some(dp) = direct_pdf {
        format!(
            ",\"distribution\":[{{\"@type\":\"DataDownload\",\"encodingFormat\":\"application/pdf\",\"contentUrl\":\"{}\",\"sha256\":\"{}\",\"contentSize\":\"{}\"}},{{\"@type\":\"DataDownload\",\"encodingFormat\":\"application/pdf\",\"contentUrl\":\"{}\",\"sha256\":\"{}\",\"contentSize\":\"{}\"}}]",
            json_escape_inner(&dp.release_url),
            json_escape_inner(&dp.sha256),
            dp.bytes,
            json_escape_inner(&dp.archive_url),
            json_escape_inner(&dp.sha256),
            dp.bytes
        )
    } else {
        String::new()
    };

    let ld_json = format!(
        "{{\"@context\":\"https://schema.org\",\"@graph\":[{{\"@type\":\"DigitalDocument\",\"@id\":\"{can}#doc\",\"name\":\"{t}\",\"description\":\"{d}\",\"inLanguage\":\"{l}\",\"license\":\"{lic}\",\"isAccessibleForFree\":true,\"url\":\"{can}\"{dist}}},{{\"@type\":\"Book\",\"name\":\"{clir}\",\"alternateName\":{altn},\"inLanguage\":\"{l}\",\"bookFormat\":\"https://schema.org/EBook\",\"isAccessibleForFree\":true,\"url\":\"{can}\"}},{{\"@type\":\"BreadcrumbList\",\"itemListElement\":[{{\"@type\":\"ListItem\",\"position\":1,\"name\":\"Ekovoz\",\"item\":\"{ori}/\"}},{{\"@type\":\"ListItem\",\"position\":2,\"name\":\"PDF\",\"item\":\"{ori}/pdf/\"}},{{\"@type\":\"ListItem\",\"position\":3,\"name\":\"{l}\",\"item\":\"{can}\"}}]}}]}}",
        can = json_escape_inner(&canonical),
        t = json_escape_inner(&seo_meta.title),
        d = json_escape_inner(&seo_meta.description),
        l = json_escape_inner(&spec.lang),
        lic = json_escape_inner(&spec.spdx_license),
        dist = distribution_json,
        clir = json_escape_inner(&clir_name),
        altn = alt_name_json,
        ori = json_escape_inner(origin),
    );

    let mut quotes_html = String::new();
    for (osis, txt) in &spec.excerpts {
        quotes_html.push_str(&format!(
            "<blockquote class=\"qt\"><cite>{}</cite>{}</blockquote>",
            escape_html(osis),
            escape_html(txt)
        ));
    }

    let books_preview = if spec.available_books.len() <= 20 {
        spec.available_books.join(" · ")
    } else {
        format!(
            "{} … (+{} {} · 66)",
            spec.available_books[..14].join(" · "),
            spec.available_books.len() - 14,
            ui_s.more_word,
        )
    };

    let mut nbr_html = String::new();
    for nbr in neighbors {
        nbr_html.push_str(&format!(
            "<a href=\"../{}/\">{} ({})</a>",
            escape_html(&nbr.lang),
            escape_html(&nbr.autonym),
            escape_html(&nbr.lang)
        ));
    }

    let extra_bridge_btn = if let Some(br) = bridge_pair {
        format!(
            "<a class=\"btn\" href=\"{}&amp;bridge={}\">{} ({} + {})</a>",
            escape_html(&app_href),
            escape_html(br),
            escape_html(seo_meta.bilingual_btn_prefix),
            escape_html(&spec.lang),
            escape_html(br),
        )
    } else {
        String::new()
    };

    let og_slug = crate::direct_pdfs_and_og::resolve_og_card_slug(ui_hint, &spec.script);
    let og_image_url = format!("{}/og/og_{}.png", origin, og_slug);
    let hreflang_links = build_core_hreflang_head_links(&spec.lang, origin);
    let direct_pdf_btns = if let Some(dp) = direct_pdf {
        let sha8: String = dp.sha256.chars().take(8).collect();
        format!(
            "<a class=\"btn p\" href=\"{}\" rel=\"noopener\">PDF (JHN · {} KB)</a><a class=\"btn\" href=\"{}\" rel=\"noopener\">{} ({})</a>",
            escape_html(&dp.release_url),
            (dp.bytes / 1024).max(1),
            escape_html(&dp.archive_url),
            escape_html(ui_s.mirror_archive_label),
            escape_html(&sha8),
        )
    } else {
        String::new()
    };
    let core_note_html = if direct_pdf.is_some() {
        format!(
            "<p class=\"meta\">{} ({})</p>\n",
            escape_html(ui_s.print_freedom_note),
            escape_html(&spec.spdx_license),
        )
    } else {
        String::new()
    };
    let read_btn_class = if direct_pdf.is_some() { "btn" } else { "btn p" };

    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\" dir=\"{dir}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{title}</title>\n<meta name=\"description\" content=\"{desc}\">\n<link rel=\"canonical\" href=\"{can}\">\n{hreflangs}<meta property=\"og:type\" content=\"book\">\n<meta property=\"og:title\" content=\"{og_title}\">\n<meta property=\"og:description\" content=\"{og_desc}\">\n<meta property=\"og:url\" content=\"{can}\">\n<meta property=\"og:image\" content=\"{og_img}\">\n<meta name=\"twitter:card\" content=\"summary_large_image\">\n<script type=\"application/ld+json\">{ld}</script>\n<style>{css}</style>\n</head>\n<body>\n<main>\n<header class=\"hd\"><a class=\"btn\" href=\"../\">← Ekovoz · {total} {bnoun}</a><span class=\"bdg\">Tier {tier} · {iso} · {kb} KB</span></header>\n<h1>{clir}</h1>\n<p class=\"meta\">{desc}</p>\n{core_note}<div class=\"grid\">{dpdf}<a class=\"{rcls}\" href=\"{app}\">{open_p} {fb} {fc}</a><a class=\"btn\" href=\"{pshop}\">{l_pshop}</a><a class=\"btn\" href=\"{s2}\">{l_s2}</a><a class=\"btn\" href=\"{s3}\">{l_s3}</a>{bridge_btn}<a class=\"btn\" href=\"{vault}\">{l_pack} (<bdi>.ekpack</bdi> · {sha})</a></div>\n<h2>{l_sample}</h2>\n{quotes}\n<h2>{l_books} ({bcount}) · {lic}</h2>\n<p class=\"meta\">{books}</p>\n<h2>{l_reg}</h2>\n<nav class=\"tags\" aria-label=\"Regional neighbors\"><a href=\"../\">{l_idx} ({total})</a>{nbrs}</nav>\n</main>\n</body>\n</html>\n",
        lang = escape_html(&spec.lang),
        dir = dir_attr,
        title = escape_html(&seo_meta.title),
        desc = escape_html(&seo_meta.description),
        og_title = escape_html(&seo_meta.og_title),
        og_desc = escape_html(&seo_meta.og_description),
        can = escape_html(&canonical),
        hreflangs = hreflang_links,
        og_img = escape_html(&og_image_url),
        ld = ld_json,
        css = css,
        bnoun = escape_html(ui_s.bible_noun_plural),
        tier = spec.tier,
        iso = escape_html(&spec.iso3),
        kb = pack_kb.max(1),
        clir = escape_html(&clir_name),
        core_note = core_note_html,
        dpdf = direct_pdf_btns,
        rcls = read_btn_class,
        app = escape_html(&app_href),
        open_p = escape_html(ui_s.open_reader_prefix),
        fb = escape_html(&spec.first_book),
        fc = spec.first_chapter,
        pshop = escape_html(&print_shop_href),
        l_pshop = escape_html(seo_meta.print_shop_label),
        s2 = escape_html(&stage2),
        l_s2 = escape_html(ui_s.stage2_booklet),
        s3 = escape_html(&stage3),
        l_s3 = escape_html(ui_s.stage3_full),
        bridge_btn = extra_bridge_btn,
        vault = escape_html(&vault),
        l_pack = escape_html(ui_s.offline_pack),
        sha = escape_html(&spec.sha256_prefix),
        l_sample = escape_html(ui_s.scripture_sample),
        quotes = quotes_html,
        l_books = escape_html(ui_s.books_included),
        bcount = spec.books_count,
        lic = escape_html(&spec.spdx_license),
        books = escape_html(&books_preview),
        l_reg = escape_html(ui_s.regional_editions),
        l_idx = escape_html(ui_s.index_label),
        nbrs = nbr_html,
        total = total_editions,
    )
}

pub fn render_hub_html(
    specs: &[LandingSpec],
    origin: &str,
    regional_zips: &[HubRegionalZipLink],
) -> String {
    let mut by_region: BTreeMap<u8, Vec<&LandingSpec>> = BTreeMap::new();
    for s in specs {
        by_region.entry(s.macro_region_id).or_default().push(s);
    }

    let mut sections_html = String::new();
    for (reg_id, items) in by_region {
        sections_html.push_str(&format!(
            "<h2>{} ({})</h2><ul class=\"hub\">",
            escape_html(macro_region_title(reg_id)),
            items.len()
        ));
        for s in items {
            let label = if s.autonym.eq_ignore_ascii_case(&s.english_name) {
                format!("{} ({}) · {} libros", s.autonym, s.lang, s.books_count)
            } else {
                format!(
                    "{} · {} ({}) · {} libros",
                    s.autonym, s.english_name, s.lang, s.books_count
                )
            };
            sections_html.push_str(&format!(
                "<li><a href=\"./{}/\">{}</a></li>",
                escape_html(&s.lang),
                escape_html(&label)
            ));
        }
        sections_html.push_str("</ul>");
    }

    let offline_zips_html = if regional_zips.is_empty() {
        String::new()
    } else {
        let mut items = String::new();
        for z in regional_zips {
            let kb = (z.bytes / 1024).max(1);
            let sha8: String = z.sha256.chars().take(8).collect();
            items.push_str(&format!(
                "<li><a href=\"{}\" rel=\"noopener\">{} ({} KB · {}) · Archive.org ({})</a></li>",
                escape_html(&z.release_url),
                escape_html(&z.title),
                kb,
                escape_html(&z.langs.join(",")),
                escape_html(&sha8),
            ));
        }
        format!(
            "<section aria-label=\"Offline regional packs for diaspora and offline sharing\"><h2>Paquetes Portátiles para Compartir Offline / Diáspora (&lt;= 2.5 MB ZIP · 0-NC/0-ND)</h2><p>Descarga 1 ZIP por región con PDFs listos para imprimir 1 cara y reenviar por Bluetooth, WhatsApp o USB: <a href=\"https://archive.org/details/ekovoz-open-bible-john-simplex-24\" rel=\"noopener\">Colección completa en Internet Archive</a></p><ul class=\"hub\">{}</ul></section>",
            items
        )
    };

    let canonical = format!("{}/pdf/", origin);
    let ld_json = format!(
        "{{\"@context\":\"https://schema.org\",\"@type\":\"CollectionPage\",\"name\":\"Printable Bible PDF Directory (242 Editions) — Ekovoz\",\"url\":\"{}\",\"numberOfItems\":{},\"isAccessibleForFree\":true}}",
        json_escape_inner(&canonical),
        specs.len()
    );

    format!(
        "<!DOCTYPE html>\n<html lang=\"es\" dir=\"ltr\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>Biblia PDF para imprimir · Printable Bible PDF ({count} Biblias) — Ekovoz</title>\n<meta name=\"description\" content=\"Índice abierto de {count} Biblias verificadas (.ekpack + PDF doble cara sin internet) en Tier 0-3, listas para leer, descargar e imprimir.\">\n<link rel=\"canonical\" href=\"{can}\">\n<meta property=\"og:type\" content=\"website\">\n<meta property=\"og:title\" content=\"Printable Bible PDF & Offline Catalog ({count} Bibles) — Ekovoz\">\n<meta property=\"og:url\" content=\"{can}\">\n<meta property=\"og:image\" content=\"{ori}/og.png\">\n<script type=\"application/ld+json\">{ld}</script>\n<style>body{{margin:0;background:#f8f5f0;color:#1c1917;font-family:system-ui,-apple-system,sans-serif;line-height:1.5}}main{{max-width:56rem;margin:0 auto;padding:1.25rem}}.hd{{display:flex;align-items:center;justify-content:space-between;gap:.5rem;margin-bottom:.75rem}}.bdg{{font-size:.82rem;color:#69300c;font-weight:600;padding:.2rem .55rem;border:1px solid #d6cec2;border-radius:999px;background:#fff}}h1{{font-size:1.45rem;margin:0 0 .5rem}}h2{{font-size:1.05rem;margin:1.15rem 0 .45rem;color:#69300c}}ul{{list-style:none;padding:0;display:grid;gap:.55rem;margin:.75rem 0}}ul.hub{{grid-template-columns:repeat(auto-fill,minmax(16rem,1fr))}}a{{min-height:44px;display:flex;align-items:center;padding:.5rem .8rem;border-radius:10px;border:1px solid #d6cec2;background:#fff;color:#1c1917;font-weight:600;text-decoration:none;font-size:.9rem}}a.p{{background:#69300c;color:#fff;border-color:#69300c}}.ft{{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.65rem;margin:1rem 0}}@media(max-width:520px){{.ft{{grid-template-columns:1fr}}}}</style>\n</head>\n<body>\n<main>\n<header class=\"hd\"><a id=\"homeLink\" href=\"../\">← Ekovoz</a><span id=\"langBadge\" class=\"bdg\">{count} Biblias · PDF</span></header>\n<h1 id=\"pageTitle\">Biblia PDF para imprimir / Printable Bible PDF</h1>\n<p id=\"introCopy\">Ediciones abiertas verificadas criptográficamente (.ekpack) listas para leer sin conexión e imprimir doble cara por etapas ({count} idiomas).</p>\n<ul>\n<li><a id=\"dose1\" class=\"p\" href=\"../?work=biblia&intent=print&dose=1\">1. PDF de este capítulo (&lt;= 12 págs.)</a></li>\n<li><a id=\"dose2\" href=\"../?work=biblia&intent=print&dose=2\">2. Cuadernillo de estudio (doble cara)</a></li>\n<li><a id=\"dose3\" href=\"../?work=biblia&intent=print&dose=3\">3. Biblia completa por etapas</a></li>\n</ul>\n<div class=\"ft\"><a id=\"openApp\" href=\"../?work=biblia\">Abrir vista previa de impresión</a><a id=\"packVault\" href=\"../?work=biblia&intent=vault\">Paquete completo sin conexión</a></div>\n{zips}\n<nav aria-label=\"Directory of {count} Bibles\">{sections}</nav>\n</main>\n<script>\n(() => {{\n  const q = new URLSearchParams(location.search);\n  const rawLang = q.get(\"lang\") || \"\";\n  if (!rawLang) return;\n  const lang = /^[a-zA-Z]{{2,3}}(?:-[A-Za-z0-9]{{2,8}})*$/.test(rawLang) ? rawLang : \"es\";\n  const ui = (q.get(\"ui\") || (lang === \"en\" ? \"en\" : \"es\")).toLowerCase();\n  const isEn = ui.startsWith(\"en\");\n  document.documentElement.lang = lang;\n  document.documentElement.dir = /^(ar|fa|ur|he)$/i.test(lang) ? \"rtl\" : \"ltr\";\n  const base = `../?work=biblia&ui=${{encodeURIComponent(isEn ? \"en\" : \"es\")}}&lang=${{encodeURIComponent(lang)}}`;\n  document.getElementById(\"langBadge\").textContent = `${{lang}} · PDF`;\n  document.getElementById(\"pageTitle\").textContent = isEn ? `Printable Bible PDF (${{lang}})` : `Biblia PDF para imprimir (${{lang}})`;\n  if (isEn) {{\n    document.getElementById(\"introCopy\").textContent = \"Verified offline scripture edition ready for staged two-sided home printing.\";\n    document.getElementById(\"dose1\").textContent = \"1. This Chapter PDF (<= 12 pp.)\";\n    document.getElementById(\"dose2\").textContent = \"2. Printable Study Booklet PDF\";\n    document.getElementById(\"dose3\").textContent = \"3. Full Bible PDF Stages & Formats\";\n    document.getElementById(\"openApp\").textContent = \"Open Live Print Preview\";\n    document.getElementById(\"packVault\").textContent = \"Verified Offline Bible Pack\";\n  }}\n  document.getElementById(\"homeLink\").href = base;\n  document.getElementById(\"dose1\").href = `${{base}}&intent=print&dose=1`;\n  document.getElementById(\"dose2\").href = `${{base}}&intent=print&dose=2`;\n  document.getElementById(\"dose3\").href = `${{base}}&intent=print&dose=3`;\n  document.getElementById(\"openApp\").href = base;\n  document.getElementById(\"packVault\").href = `${{base}}&intent=vault`;\n}})();\n</script>\n</body>\n</html>\n",
        count = specs.len(),
        can = escape_html(&canonical),
        ori = escape_html(origin),
        ld = ld_json,
        zips = offline_zips_html,
        sections = sections_html,
    )
}
