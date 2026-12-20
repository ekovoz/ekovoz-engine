//! Pure L0 (`0` disk IO) pillar enrichment and Top-24 navigation bar helpers
//! for `/pdf/`, `/pdf/es/`, and `/pdf/en/` (`WAVE-SEO-TRUST-01`, `ARB-EKOVOZ-167`).
//! Enforces `<= 4,096 B` per enrichment block and `< 14.6 KB` gzip (`RFC 6928 IW10`).

use crate::seo_landings::LandingSpec;
use crate::seo_landings_html::escape_html;

/// Exact ordered slug list for the 24 core languages highlighted at the top of `/pdf/`.
pub const TOP24_CORE_SLUGS: &[&str] = &[
    "es", "en", "fr", "pt", "it", "de", "id", "tr", "ru", "zh-Hans", "zh-Hant", "ja", "ko",
    "hi", "bn", "ar", "ur", "fa", "vie", "mya", "npi", "lao", "sw", "hau",
];

/// Pure duplex sheet calculator for local copy shops (`booklet_4n = true` -> 4 logical pages per physical sheet).
pub fn compute_duplex_sheet_budget(pages: u32, booklet_4n: bool) -> u32 {
    if pages == 0 {
        return 0;
    }
    if booklet_4n {
        pages.div_ceil(4)
    } else {
        pages.div_ceil(2)
    }
}

fn top24_display_autonym(lang: &str, raw_autonym: &str) -> String {
    match lang.trim() {
        "it" => "Italiano".to_string(),
        "tr" => "Türkçe".to_string(),
        "de" => "Deutsch".to_string(),
        "fr" => "Français".to_string(),
        "pt" => "Português".to_string(),
        "ru" => "Русский".to_string(),
        "id" => "Bahasa Indonesia".to_string(),
        "sw" => "Kiswahili".to_string(),
        "vie" => "Tiếng Việt".to_string(),
        _ => raw_autonym
            .replace(" (individual language)", "")
            .replace(" (macrolanguage)", "")
            .trim()
            .to_string(),
    }
}

/// Renders the prominent Top-24 core languages bar at the top of `/pdf/index.html`.
pub fn render_top24_languages_bar(specs: &[LandingSpec]) -> String {
    let picks: Vec<&LandingSpec> = TOP24_CORE_SLUGS
        .iter()
        .filter_map(|slug| specs.iter().find(|s| s.lang == *slug))
        .collect();
    let items: String = picks
        .iter()
        .map(|s| {
            format!(
                "<li><a href=\"./{}/\"><bdi dir=\"auto\">{}</bdi> <bdi dir=\"ltr\">({})</bdi></a></li>",
                escape_html(&s.lang),
                escape_html(&top24_display_autonym(&s.lang, &s.autonym)),
                escape_html(&s.lang)
            )
        })
        .collect();
    format!(
        "<details id=\"pdfFeaturedAccess\" class=\"reg-group\" aria-label=\"Idiomas principales y cuadernos\">\n\
         <summary>Idiomas principales ({n}) y cuadernos</summary>\n\
         <ul class=\"hub\">{items}<li><a href=\"../evangelios/es/\">Los 4 Evangelios (ES)</a></li><li><a href=\"../felices/es/\">Los Felices · Mateo 5 (ES)</a></li><li><a href=\"../imprimir/es/\">12 pasajes para imprimir (ES)</a></li></ul>\n\
         </details>",
        n = picks.len(),
        items = items
    )
}

/// Returns compact, high-intent static HTML (`<= 4,096 B`) ONLY for the flagship
/// `/pdf/es/` and `/pdf/en/` pillar capsules. Returns `""` for all other languages
/// to stay comfortably inside `web/ <= 30,000,000 B` and TCP `IW10`.
pub fn render_bible_pillar_enrichment(lang: &str) -> &'static str {
    match lang {
        "es" => BIBLE_PILLAR_ES,
        "en" => BIBLE_PILLAR_EN,
        _ => "",
    }
}

const BIBLE_PILLAR_ES: &str = "\
<section class=\"feat-box\" aria-label=\"Guía de impresión\"><h2>Cuántas hojas necesitas</h2>\
<table class=\"gtbl\"><thead><tr><th>Edición</th><th>Doble cara</th><th>Cuadernillo Dúplex</th></tr></thead><tbody>\
<tr><td>Biblia (66)</td><td>188 h</td><td>94 h</td></tr>\
<tr><td>NT (27)</td><td>56 h</td><td>28 h</td></tr>\
<tr><td>Evangelio (Juan)</td><td>12 h</td><td>6 h</td></tr>\
</tbody></table>\
<p class=\"meta\">Papelería: bond blanco 75 g/m², negro, Carta/A4; folleto doble cara volteo borde corto (PD/CC0 libre). <a href=\"../../imprimir/es/\">12 pasajes para imprimir</a>.</p></section>";

const BIBLE_PILLAR_EN: &str = "\
<section class=\"feat-box\" aria-label=\"Print guide\"><h2>Sheet Calculator</h2>\
<table class=\"gtbl\"><thead><tr><th>Edition</th><th>2-Sided</th><th>Folded Booklet</th></tr></thead><tbody>\
<tr><td>Bible (66)</td><td>188</td><td>94</td></tr>\
<tr><td>NT (27)</td><td>56</td><td>28</td></tr>\
<tr><td>Gospel</td><td>12</td><td>6</td></tr>\
</tbody></table>\
<p class=\"meta\">75 gsm B&amp;W Letter/A4; short-edge flip (PD/CC0).</p></section>";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplex_sheet_budget_matches_physical_imposition() {
        assert_eq!(compute_duplex_sheet_budget(0, false), 0);
        assert_eq!(compute_duplex_sheet_budget(0, true), 0);
        assert_eq!(compute_duplex_sheet_budget(375, false), 188);
        assert_eq!(compute_duplex_sheet_budget(375, true), 94);
        assert_eq!(compute_duplex_sheet_budget(112, false), 56);
        assert_eq!(compute_duplex_sheet_budget(112, true), 28);
        assert_eq!(compute_duplex_sheet_budget(24, false), 12);
        assert_eq!(compute_duplex_sheet_budget(24, true), 6);
        assert_eq!(compute_duplex_sheet_budget(27, true), 7);
    }

    #[test]
    fn pillar_enrichment_stays_under_budget_and_jargon_free() {
        for lang in ["es", "en"] {
            let html = render_bible_pillar_enrichment(lang);
            assert!(!html.is_empty());
            assert!(html.len() <= 1_024, "{lang} enrichment exceeded 1 KB: {}", html.len());
            for banned in ["ekpack", "WASM", "MACULA", "concepticon", "Rust", "SimHash", "4N"] {
                assert!(!html.contains(banned), "{lang} enrichment leaked internal term {banned}");
            }
        }
        assert_eq!(render_bible_pillar_enrichment("abc"), "");
        assert_eq!(render_bible_pillar_enrichment("stp"), "");
    }

    #[test]
    fn top24_bar_renders_expected_hub_links() {
        let mk = |lang: &str, autonym: &str| LandingSpec {
            lang: lang.to_string(),
            iso3: lang.to_string(),
            autonym: autonym.to_string(),
            english_name: autonym.to_string(),
            translation_name: "Open".to_string(),
            script: "Latn".to_string(),
            spdx_license: "PD".to_string(),
            tier: 1,
            books_count: 66,
            verses_count: 31102,
            pack_bytes: 1_000_000,
            l1_speakers: 1_000_000,
            macro_region_id: 3,
            sha256_prefix: "001122334455".to_string(),
            first_book: "JHN".to_string(),
            first_chapter: 1,
            available_books: vec!["JHN".to_string()],
            excerpts: vec![],
        };
        let bar = render_top24_languages_bar(&[mk("es", "Español"), mk("it", "Italian"), mk("tr", "Turkish"), mk("abc", "Ambala Ayta")]);
        assert!(bar.contains("<details id=\"pdfFeaturedAccess\""));
        assert!(bar.contains("<bdi dir=\"auto\">Italiano</bdi> <bdi dir=\"ltr\">(it)</bdi>"));
        assert!(bar.contains("<bdi dir=\"auto\">Türkçe</bdi> <bdi dir=\"ltr\">(tr)</bdi>"));
        assert!(!bar.contains("./abc/"), "non-core language must not appear in Top-24 bar");
        assert!(bar.contains("../evangelios/es/"));
        assert!(bar.contains("../felices/es/"));
    }
}
