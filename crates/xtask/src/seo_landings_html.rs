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

fn strip_iso_qualifier(raw: &str) -> String {
    raw.replace(" (individual language)", "")
        .replace(" (macrolanguage)", "")
        .trim()
        .to_string()
}

fn canonical_native_autonym(lang: &str, raw_autonym: &str) -> String {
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
        "nld" => "Nederlands".to_string(),
        "pol" => "Polski".to_string(),
        "ukr" => "Українська".to_string(),
        "ces" => "Čeština".to_string(),
        "hun" => "Magyar".to_string(),
        "ron" => "Română".to_string(),
        "nob" => "Norsk".to_string(),
        "fin" => "Suomi".to_string(),
        "isl" => "Íslenska".to_string(),
        "hrv" => "Hrvatski".to_string(),
        "slk" => "Slovenčina".to_string(),
        "srp" => "Српски".to_string(),
        _ => strip_iso_qualifier(raw_autonym),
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

pub fn render_static_security_meta_tags() -> &'static str {
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'none'; style-src 'unsafe-inline'; img-src 'self' data:; base-uri 'self'; form-action 'none';\">\n<meta name=\"referrer\" content=\"no-referrer\">\n"
}

pub fn build_core_hreflang_head_links(lang: &str, origin: &str) -> String {
    if lang != "__hub__" && !HREFLANG_CORE_24_HEAD.iter().any(|(slug, _)| *slug == lang) {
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

fn localize_rtl_book_name(ui_hint: &str, code: &str) -> Option<&'static str> {
    let base = ui_hint.split(['-', '_']).next().unwrap_or("");
    let c = code.trim();
    match base {
        "ar" => match c {
            "GEN" => Some("التكوين"),
            "EXO" => Some("الخروج"),
            "LEV" => Some("اللاويين"),
            "NUM" => Some("العدد"),
            "DEU" => Some("التثنية"),
            "JOS" => Some("يشوع"),
            "JDG" => Some("القضاة"),
            "RUT" => Some("راعوث"),
            "1SA" => Some("صموئيل الأول"),
            "2SA" => Some("صموئيل الثاني"),
            "1KI" => Some("الملوك الأول"),
            "2KI" => Some("الملوك الثاني"),
            "1CH" => Some("أخبار الأيام الأول"),
            "2CH" => Some("أخبار الأيام الثاني"),
            "PSA" => Some("المزامير"),
            "ISA" => Some("إشعياء"),
            "MAT" => Some("متى"),
            "MRK" => Some("مرقس"),
            "LUK" => Some("لوقا"),
            "JHN" => Some("يوحنا"),
            "ROM" => Some("رومية"),
            "1JN" => Some("يوحنا الأولى"),
            "REV" => Some("الرؤيا"),
            _ => None,
        },
        "fa" => match c {
            "GEN" => Some("پیدایش"),
            "EXO" => Some("خروج"),
            "LEV" => Some("لاویان"),
            "NUM" => Some("اعداد"),
            "DEU" => Some("تثنیه"),
            "JOS" => Some("یوشع"),
            "JDG" => Some("داوران"),
            "RUT" => Some("روت"),
            "1SA" => Some("اول سموئیل"),
            "2SA" => Some("دوم سموئیل"),
            "1KI" => Some("اول پادشاهان"),
            "2KI" => Some("دوم پادشاهان"),
            "1CH" => Some("اول تواریخ"),
            "2CH" => Some("دوم تواریخ"),
            "PSA" => Some("مزامیر"),
            "ISA" => Some("اشعیا"),
            "MAT" => Some("متی"),
            "MRK" => Some("مرقس"),
            "LUK" => Some("لوقا"),
            "JHN" => Some("یوحنا"),
            "ROM" => Some("رومیان"),
            "1JN" => Some("اول یوحنا"),
            "REV" => Some("مکاشفه"),
            _ => None,
        },
        "ur" => match c {
            "GEN" => Some("پیدائش"),
            "EXO" => Some("خروج"),
            "LEV" => Some("احبار"),
            "NUM" => Some("گنتی"),
            "DEU" => Some("استثنا"),
            "JOS" => Some("یشوع"),
            "JDG" => Some("قضاۃ"),
            "RUT" => Some("روت"),
            "1SA" => Some("۱ سموئیل"),
            "2SA" => Some("۲ سموئیل"),
            "1KI" => Some("۱ سلاطین"),
            "2KI" => Some("۲ سلاطین"),
            "1CH" => Some("۱ تواریخ"),
            "2CH" => Some("۲ تواریخ"),
            "PSA" => Some("زبور"),
            "ISA" => Some("یسعیاہ"),
            "MAT" => Some("متی"),
            "MRK" => Some("مرقس"),
            "LUK" => Some("لوقا"),
            "JHN" => Some("یوحنا"),
            "ROM" => Some("رومیوں"),
            "1JN" => Some("۱ یوحنا"),
            "REV" => Some("مکاشفہ"),
            _ => None,
        },
        "he" => match c {
            "GEN" => Some("בראשית"),
            "EXO" => Some("שמות"),
            "LEV" => Some("ויקרא"),
            "NUM" => Some("במדבר"),
            "DEU" => Some("דברים"),
            "JOS" => Some("יהושע"),
            "JDG" => Some("שופטים"),
            "RUT" => Some("רות"),
            "1SA" => Some("שמואל א"),
            "2SA" => Some("שמואל ב"),
            "1KI" => Some("מלכים א"),
            "2KI" => Some("מלכים ב"),
            "1CH" => Some("דברי הימים א"),
            "2CH" => Some("דברי הימים ב"),
            "PSA" => Some("תהלים"),
            "ISA" => Some("ישעיהו"),
            "MAT" => Some("מתי"),
            "MRK" => Some("מרקוס"),
            "LUK" => Some("לוקס"),
            "JHN" => Some("יוחנן"),
            "ROM" => Some("הרומים"),
            "1JN" => Some("יוחנן א"),
            "REV" => Some("התגלות"),
            _ => None,
        },
        _ => None,
    }
}

fn localize_rtl_osis(ui_hint: &str, osis: &str) -> String {
    let mut parts = osis.split('.');
    if let (Some(bk), Some(ch), Some(vs)) = (parts.next(), parts.next(), parts.next())
        && let Some(name) = localize_rtl_book_name(ui_hint, bk)
    {
        return format!("{} {}:{}", name, ch, vs);
    }
    crate::seo_landings_i18n::format_human_verse_ref(ui_hint, osis)
}

pub fn render_capsule_html_with_evangelios(
    spec: &LandingSpec,
    origin: &str,
    neighbors: &[&LandingSpec],
    total_editions: usize,
    direct_pdf: Option<&DirectPdfEntry>,
    archive_full: Option<&crate::seo_landings::ArchiveFullEditionEntry>,
    archive_evangelios_v2: Option<&BTreeMap<String, crate::seo_landings::ArchiveEvangeliosV2Entry>>,
    archive_felices: Option<&crate::seo_landings::ArchiveFelicesEntry>,
) -> String {
    let css = crate::seo_portal_theme::PDF_CAPSULE_CSS;

    let canonical = format!("{}/pdf/{}/", origin, spec.lang);
    let pack_kb = ((spec.pack_bytes as f64) / 1024.0).round() as usize;
    let ui_hint = crate::seo_landings_i18n::resolve_ui_hint(&spec.lang, &spec.iso3, spec.macro_region_id);
    let ui_s = crate::seo_landings_i18n::landing_strings(ui_hint);
    let clir_profile = crate::seo_clir_graph::resolve_clir_profile(spec, ui_hint);
    let dir_attr = clir_profile.root_dir;
    let display_autonym = clir_profile.display_autonym.as_str();
    let clean_en = if ui_hint == "es" {
        if clir_profile.vehicular_exonym.is_empty() {
            spec.english_name.trim().to_string()
        } else {
            clir_profile.vehicular_exonym.clone()
        }
    } else {
        crate::seo_landings_meta::canonical_english_language_name(&spec.lang, &spec.iso3, &spec.english_name)
    };
    let clir_name = crate::seo_landings_meta::format_clir_anchor_label(
        display_autonym,
        &clean_en,
        &spec.lang,
        &clir_profile,
    );
    let seo_meta = crate::seo_landings_meta::build_localized_seo_meta_with_clir(
        display_autonym,
        &clean_en,
        &spec.lang,
        &clir_profile,
        &spec.translation_name,
        &spec.spdx_license,
        spec.books_count,
        spec.verses_count,
        pack_kb,
        ui_hint,
        ui_s,
    );
    let bridge_pair = crate::seo_landings_meta::resolve_diglossic_bridge_pair(&spec.lang, &spec.iso3, ui_hint);
    let app_href = format!(
        "../../?work=biblia&ui={}&lang={}&ref={}.{}.1",
        ui_hint, spec.lang, spec.first_book, spec.first_chapter
    );
    let print_shop_href = format!("{}&intent=print&dose=1&edition=01_1col_lectura", app_href);
    let stage2 = format!("{}&intent=print&dose=2", app_href);
    let stage3 = format!("{}&intent=print&dose=3", app_href);
    let vault = format!("{}&intent=vault", app_href);

    let mut alt_candidates: Vec<String> = Vec::with_capacity(8);
    let mut push_alt = |s: &str| {
        let t = s.trim();
        if !t.is_empty()
            && !alt_candidates.iter().any(|x| x.eq_ignore_ascii_case(t))
            && alt_candidates.len() < 8
        {
            alt_candidates.push(t.to_string());
        }
    };
    push_alt(display_autonym);
    push_alt(&clir_profile.vehicular_exonym);
    push_alt(&clean_en);
    for a in &clir_profile.colloquial_aliases {
        push_alt(a);
    }
    push_alt(&spec.autonym);
    push_alt(&spec.lang);
    let alt_name_json = format!(
        "[{}]",
        alt_candidates
            .iter()
            .map(|v| format!("\"{}\"", json_escape_inner(v)))
            .collect::<Vec<_>>()
            .join(",")
    );
    let in_language_json = if clir_profile.native_bcp47.eq_ignore_ascii_case(&clir_profile.vehicular_bcp47) {
        format!("[\"{}\"]", json_escape_inner(&clir_profile.native_bcp47))
    } else {
        format!(
            "[\"{}\",\"{}\"]",
            json_escape_inner(&clir_profile.native_bcp47),
            json_escape_inner(&clir_profile.vehicular_bcp47)
        )
    };
    let (is_related_json, translation_of_work_json) = if clir_profile.vehicular_slug != spec.lang {
        let base_uri = format!(
            "{}/pdf/{}/",
            json_escape_inner(origin),
            json_escape_inner(&clir_profile.vehicular_slug)
        );
        (
            format!(",\"isRelatedTo\":{{\"@id\":\"{}#doc\"}}", base_uri),
            format!(",\"translationOfWork\":{{\"@id\":\"{}#book\"}}", base_uri),
        )
    } else {
        (String::new(), String::new())
    };

    let mut dist_entries: Vec<String> = Vec::new();
    if let Some(af) = archive_full {
        dist_entries.push(format!(
            "{{\"@type\":\"DataDownload\",\"encodingFormat\":\"application/pdf\",\"contentUrl\":\"{}\",\"sha256\":\"{}\",\"contentSize\":\"{}\"}}",
            json_escape_inner(&af.archive_pdf_url),
            json_escape_inner(&af.sha256),
            af.bytes,
        ));
    }
    if let Some(dp) = direct_pdf {
        dist_entries.push(format!(
            "{{\"@type\":\"DataDownload\",\"encodingFormat\":\"application/pdf\",\"contentUrl\":\"{}\",\"sha256\":\"{}\",\"contentSize\":\"{}\"}}",
            json_escape_inner(&dp.release_url),
            json_escape_inner(&dp.sha256),
            dp.bytes,
        ));
        dist_entries.push(format!(
            "{{\"@type\":\"DataDownload\",\"encodingFormat\":\"application/pdf\",\"contentUrl\":\"{}\",\"sha256\":\"{}\",\"contentSize\":\"{}\"}}",
            json_escape_inner(&dp.archive_url),
            json_escape_inner(&dp.sha256),
            dp.bytes,
        ));
    }
    let distribution_json = if dist_entries.is_empty() {
        String::new()
    } else {
        format!(",\"distribution\":[{}]", dist_entries.join(","))
    };

    let ld_json = format!(
        "{{\"@context\":\"https://schema.org\",\"@graph\":[{{\"@type\":\"DigitalDocument\",\"@id\":\"{can}#doc\",\"name\":\"{t}\",\"description\":\"{d}\",\"inLanguage\":{inlang},\"license\":\"{lic}\",\"isAccessibleForFree\":true,\"url\":\"{can}\"{rel}{dist}}},{{\"@type\":\"Book\",\"@id\":\"{can}#book\",\"name\":\"{clir}\",\"alternateName\":{altn},\"inLanguage\":{inlang},\"bookFormat\":\"https://schema.org/EBook\",\"isAccessibleForFree\":true,\"url\":\"{can}\"{tow}}},{{\"@type\":\"BreadcrumbList\",\"itemListElement\":[{{\"@type\":\"ListItem\",\"position\":1,\"name\":\"Ekovoz\",\"item\":\"{ori}/\"}},{{\"@type\":\"ListItem\",\"position\":2,\"name\":\"PDF\",\"item\":\"{ori}/pdf/\"}},{{\"@type\":\"ListItem\",\"position\":3,\"name\":\"{l}\",\"item\":\"{can}\"}}]}}]}}",
        can = json_escape_inner(&canonical),
        t = json_escape_inner(&seo_meta.title),
        d = json_escape_inner(&seo_meta.description),
        inlang = in_language_json,
        lic = json_escape_inner(&spec.spdx_license),
        rel = is_related_json,
        tow = translation_of_work_json,
        dist = distribution_json,
        clir = json_escape_inner(&clir_name),
        altn = alt_name_json,
        ori = json_escape_inner(origin),
        l = json_escape_inner(&clir_profile.native_bcp47),
    );

    let first_book_label = if dir_attr == "rtl" {
        localize_rtl_book_name(ui_hint, &spec.first_book)
            .unwrap_or_else(|| crate::seo_landings_i18n::localize_book_name(ui_hint, &spec.first_book))
    } else {
        crate::seo_landings_i18n::localize_book_name(ui_hint, &spec.first_book)
    };
    let book_list_items: Vec<String> = spec
        .available_books
        .iter()
        .map(|b| {
            if dir_attr == "rtl" {
                localize_rtl_book_name(ui_hint, b)
                    .unwrap_or_else(|| crate::seo_landings_i18n::localize_book_name(ui_hint, b))
                    .to_string()
            } else {
                crate::seo_landings_i18n::localize_book_name(ui_hint, b).to_string()
            }
        })
        .collect();
    let books_preview = if book_list_items.len() <= 6 {
        book_list_items.join(" · ")
    } else {
        format!(
            "{} … (+{} {} · {})",
            book_list_items[..3].join(" · "),
            book_list_items.len() - 3,
            ui_s.more_word,
            book_list_items.len(),
        )
    };

    let mut nbr_html = String::new();
    for nbr in neighbors {
        let nbr_label = match nbr.lang.as_str() {
            "ckb" => "کوردیی ناوەندی",
            "mey" => "حسانية",
            "pga" => "عربي جوبا",
            _ => nbr.autonym.as_str(),
        };
        nbr_html.push_str(&format!(
            "<a href=\"../{}/\"><bdi dir=\"auto\">{}</bdi> <bdi dir=\"ltr\">({})</bdi></a>",
            escape_html(&nbr.lang),
            escape_html(nbr_label),
            escape_html(&nbr.lang)
        ));
    }

    let extra_bridge_btn = if let Some(br) = bridge_pair {
        format!(
            "<a class=\"btn\" href=\"{}&amp;bridge={}\">{} <bdi dir=\"ltr\">({} + {})</bdi></a>",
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
    let mut primary_btns = String::new();
    let mut secondary_btns = String::new();
    let read_link_primary = format!(
        "<a class=\"btn\" href=\"{}\">{} <bdi dir=\"auto\">{} {}</bdi></a>",
        escape_html(&app_href),
        escape_html(ui_s.open_reader_prefix),
        escape_html(first_book_label),
        spec.first_chapter,
    );
    let mut primary_pdf_taken = false;
    if let Some(af) = archive_full {
        let mb = (af.bytes as f64) / (1024.0 * 1024.0);
        let sha8: String = af.sha256.chars().take(8).collect();
        let scope_lbl = if ui_hint.starts_with("es") {
            if af.scope_es.is_empty() { "PDF Completo" } else { af.scope_es.as_str() }
        } else if ui_hint.starts_with("en") {
            if af.scope.is_empty() { "Full PDF" } else { af.scope.as_str() }
        } else {
            ui_s.stage3_full
                .trim_start_matches(|c: char| !c.is_alphabetic())
                .trim_end_matches("PDF")
                .trim()
        };
        let spdx_lbl = if af.spdx_license.is_empty() {
            spec.spdx_license.as_str()
        } else {
            af.spdx_license.as_str()
        };
        primary_btns.push_str(&format!(
            "<a class=\"btn p\" href=\"{}\" rel=\"noopener\">{} <bdi dir=\"ltr\">PDF ({}p · {:.1} MB · {})</bdi></a>",
            escape_html(&af.archive_pdf_url),
            escape_html(scope_lbl),
            af.total_pages,
            mb,
            escape_html(spdx_lbl),
        ));
        secondary_btns.push_str(&format!(
            "<a class=\"btn\" href=\"{}\" rel=\"noopener\">{} <bdi dir=\"ltr\">({})</bdi></a>",
            escape_html(&af.archive_item_url),
            escape_html(ui_s.mirror_archive_label),
            escape_html(&sha8),
        ));
        primary_pdf_taken = true;
    }
    if let Some(dp) = direct_pdf {
        let sha8: String = dp.sha256.chars().take(8).collect();
        if !primary_pdf_taken {
            primary_btns.push_str(&format!(
                "<a class=\"btn p\" href=\"{}\" rel=\"noopener\"><bdi dir=\"ltr\">PDF ({} KB)</bdi></a>",
                escape_html(&dp.release_url),
                (dp.bytes / 1024).max(1),
            ));
            primary_pdf_taken = true;
        } else {
            secondary_btns.push_str(&format!(
                "<a class=\"btn\" href=\"{}\" rel=\"noopener\"><bdi dir=\"ltr\">PDF ({} KB)</bdi></a>",
                escape_html(&dp.release_url),
                (dp.bytes / 1024).max(1),
            ));
        }
        secondary_btns.push_str(&format!(
            "<a class=\"btn\" href=\"{}\" rel=\"noopener\">{} <bdi dir=\"ltr\">({})</bdi></a>",
            escape_html(&dp.archive_url),
            escape_html(ui_s.mirror_archive_label),
            escape_html(&sha8),
        ));
    }
    if primary_pdf_taken {
        primary_btns.push_str(&read_link_primary);
        secondary_btns.push_str(&format!(
            "<a class=\"btn\" href=\"{}\">{}</a>",
            escape_html(&print_shop_href),
            escape_html(seo_meta.print_shop_label),
        ));
    } else {
        primary_btns.push_str(&format!(
            "<a class=\"btn p\" href=\"{}\">{} <bdi dir=\"auto\">{} {}</bdi></a><a class=\"btn\" href=\"{}\">{}</a>",
            escape_html(&app_href),
            escape_html(ui_s.open_reader_prefix),
            escape_html(first_book_label),
            spec.first_chapter,
            escape_html(&print_shop_href),
            escape_html(seo_meta.print_shop_label),
        ));
    }
    let has_any_pdf = archive_full.is_some()
        || direct_pdf.is_some()
        || archive_evangelios_v2.is_some_and(|m| !m.is_empty())
        || archive_felices.is_some();
    if let Some(eva_map) = archive_evangelios_v2 {
        for bk in ["MRK", "MAT", "LUK", "JHN"] {
            if let Some(ev) = eva_map.get(bk) {
                let tag = if ev.is_portion { "*" } else { "" };
                secondary_btns.push_str(&format!(
                    "<a class=\"btn\" href=\"{}\">{}{} <bdi dir=\"ltr\">({}p)</bdi></a>",
                    escape_html(&ev.archive_pdf_url),
                    escape_html(crate::seo_landings_i18n::localize_book_name(ui_hint, bk)),
                    tag,
                    ev.total_pages,
                ));
            }
        }
    }
    if let Some(fel) = archive_felices {
        let fel_lbl = if ui_hint.starts_with("es") { "Felices" } else { "Beatitudes" };
        secondary_btns.push_str(&format!(
            "<a class=\"btn\" href=\"{}\">{} <bdi dir=\"ltr\">(28p)</bdi></a>",
            escape_html(&fel.sheets_url),
            fel_lbl,
        ));
    }
    secondary_btns.push_str(&format!(
        "<a class=\"btn\" href=\"{}\">{}</a><a class=\"btn\" href=\"{}\">{}</a>{}<a class=\"btn\" href=\"{}\">{} <bdi dir=\"ltr\">({})</bdi></a>",
        escape_html(&stage2),
        escape_html(ui_s.stage2_booklet),
        escape_html(&stage3),
        escape_html(ui_s.stage3_full),
        extra_bridge_btn,
        escape_html(&vault),
        escape_html(ui_s.offline_pack),
        escape_html(&spec.sha256_prefix),
    ));
    let more_prints_lbl = ui_s.more_pdf_formats;
    let _ = has_any_pdf;
    let core_note_html = String::new();
    let l_contact_btn = match ui_hint.split(['-', '_']).next().unwrap_or("") {
        "es" => "Contacto / Reportar",
        "ar" => "تواصل / إبلاغ",
        "fa" => "تماس / گزارش",
        "ur" => "رابطہ / رپورٹ",
        "he" => "יצירת קשר / דיווח",
        "fr" => "Contact / Signaler",
        "pt" => "Contato / Reportar",
        _ => "Contact / Report",
    };

    let mut desc_html = escape_html(&seo_meta.description);
    let tr_trimmed = crate::seo_landings_meta::sanitize_public_translation_name(&spec.translation_name);
    if dir_attr == "rtl" && !tr_trimmed.is_empty() && tr_trimmed.is_ascii() {
        let esc_tr = escape_html(&tr_trimmed);
        let paren_tr = format!("({})", esc_tr);
        if desc_html.contains(&paren_tr) {
            desc_html = desc_html.replace(&paren_tr, &format!("<bdi dir=\"ltr\">({})</bdi>", esc_tr));
        } else {
            desc_html = desc_html.replace(&esc_tr, &format!("<bdi dir=\"ltr\">{}</bdi>", esc_tr));
        }
    }
    let clir_html = if dir_attr == "rtl" {
        let mut rtl_tail: Vec<&str> = Vec::with_capacity(2);
        for cand in [clir_profile.vehicular_exonym.trim(), clean_en.trim()] {
            if !cand.is_empty()
                && !cand.eq_ignore_ascii_case(display_autonym)
                && !rtl_tail.iter().any(|p| p.eq_ignore_ascii_case(cand))
            {
                rtl_tail.push(cand);
            }
        }
        let code_label = if clir_profile.class == crate::seo_clir_graph::PortalLangClass::CongruentIso1B
            && !clir_profile.native_bcp47.eq_ignore_ascii_case(&spec.lang)
        {
            format!("{}/{}", clir_profile.native_bcp47, spec.lang)
        } else {
            spec.lang.clone()
        };
        if rtl_tail.is_empty() {
            format!(
                "<bdi dir=\"auto\">{}</bdi> <bdi dir=\"ltr\">({})</bdi>",
                escape_html(display_autonym),
                escape_html(&code_label),
            )
        } else {
            format!(
                "<bdi dir=\"auto\">{}</bdi> · <bdi dir=\"ltr\">{} ({})</bdi>",
                escape_html(display_autonym),
                escape_html(&rtl_tail.join(" · ")),
                escape_html(&code_label),
            )
        }
    } else {
        escape_html(&clir_name)
    };
    let mut quotes_bdi = String::new();
    for (osis, txt) in &spec.excerpts {
        let ref_display = if clir_profile.native_dir == "rtl" {
            localize_rtl_osis(ui_hint, osis)
        } else {
            crate::seo_landings_i18n::format_human_verse_ref(ui_hint, osis)
        };
        quotes_bdi.push_str(&format!(
            "<blockquote class=\"qt\" lang=\"{nlang}\" dir=\"{ndir}\" data-osis=\"{osis}\"><cite><bdi dir=\"auto\">{href}</bdi></cite>{qtxt}</blockquote>",
            nlang = escape_html(&clir_profile.native_bcp47),
            ndir = clir_profile.native_dir,
            osis = escape_html(osis),
            href = escape_html(&ref_display),
            qtxt = escape_html(txt)
        ));
    }
    let quotes_html = quotes_bdi;
    let veh_section_attr = if clir_profile.class != crate::seo_clir_graph::PortalLangClass::CoreA {
        format!(" lang=\"{}\"", escape_html(&clir_profile.vehicular_bcp47))
    } else {
        String::new()
    };

    let mut hub_spokes_list = crate::seo_clir_graph::collect_spokes_for_hub(&spec.lang, 14);
    let related_summary = match ui_hint.split(['-', '_']).next().unwrap_or("") {
        "es" => "Lenguas hermanas conectadas",
        "fr" => "Langues apparentées",
        "pt" => "Línguas relacionadas",
        "id" => "Bahasa terkait",
        "ar" => "لغات شقيقة متصلة",
        "hi" => "संबद्ध भाषाएँ",
        "sw" => "Lugha zinazohusiana",
        _ => "Related languages",
    };
    let render_spokes_block = |spokes: &[(String, String)]| -> String {
        if spokes.is_empty() {
            return String::new();
        }
        let links: String = spokes
            .iter()
            .map(|(slug, auto)| {
                format!(
                    "<a href=\"../{}/\"><bdi dir=\"auto\">{}</bdi> <bdi dir=\"ltr\">({})</bdi></a>",
                    escape_html(slug),
                    escape_html(&strip_iso_qualifier(auto)),
                    escape_html(slug)
                )
            })
            .collect();
        format!(
            "<details class=\"reg-group\" id=\"hubSpokes\" open><summary>{} ({})</summary><div class=\"tags\" aria-label=\"{}\">{}</div></details>\n",
            escape_html(related_summary),
            spokes.len(),
            escape_html(related_summary),
            links,
        )
    };
    let hub_spokes_html = render_spokes_block(&hub_spokes_list);

    let html_out = format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\" dir=\"{dir}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n{sec}<title>{title}</title>\n<meta name=\"description\" content=\"{desc}\">\n<link rel=\"canonical\" href=\"{can}\">\n{hreflangs}<meta property=\"og:type\" content=\"book\">\n<meta property=\"og:title\" content=\"{og_title}\">\n<meta property=\"og:description\" content=\"{og_desc}\">\n<meta property=\"og:url\" content=\"{can}\">\n<meta property=\"og:image\" content=\"{og_img}\">\n<meta name=\"twitter:card\" content=\"summary_large_image\">\n<script type=\"application/ld+json\">{ld}</script>\n<style>{css}</style>\n</head>\n<body>\n<main>\n<header class=\"hd\"><a class=\"btn\" href=\"../\">← Ekovoz · {total} {bnoun}</a><span class=\"bdg\"><bdi dir=\"ltr\">{iso} · {kb} KB</bdi></span></header>\n<section class=\"hero\"><h1>{clir}</h1>\n<p class=\"meta\"{veh_attr}>{desc_html}</p>\n{core_note}<nav class=\"grid\" aria-label=\"Primary PDF & Reader Actions\">{pbtns}</nav></section>\n<details class=\"reg-group\"><summary>{more_lbl}</summary><div class=\"grid\">{sbtns}</div></details>\n<h2>{autonym_lbl} — {l_sample}</h2>\n{quotes}\n<h2>{autonym_lbl} — {l_books} ({bcount}) · <bdi dir=\"ltr\">{lic}</bdi></h2>\n<p class=\"meta\"><bdi dir=\"auto\">{books}</bdi></p>\n<h2>{l_reg}</h2>\n<footer class=\"tags\"{veh_attr} aria-label=\"Regional neighbors\"><a href=\"../\">{l_idx} ({total})</a>{nbrs}<a href=\"../../?work=biblia&amp;lang={raw_lang}&amp;modal=support\">{l_contact}</a></footer>\n{hub_spokes}</main>\n</body>\n</html>\n",
        lang = escape_html(&clir_profile.root_html_lang),
        raw_lang = escape_html(&spec.lang),
        dir = dir_attr,
        sec = render_static_security_meta_tags(),
        title = escape_html(&seo_meta.title),
        desc = escape_html(&seo_meta.description),
        desc_html = desc_html,
        og_title = escape_html(&seo_meta.og_title),
        og_desc = escape_html(&seo_meta.og_description),
        can = escape_html(&canonical),
        hreflangs = hreflang_links,
        og_img = escape_html(&og_image_url),
        ld = ld_json,
        css = css,
        bnoun = escape_html(ui_s.bible_noun_plural),
        iso = escape_html(if spec.lang.len() <= 3 { &spec.lang } else { &spec.iso3 }),
        kb = pack_kb.max(1),
        clir = clir_html,
        autonym_lbl = escape_html(display_autonym),
        veh_attr = veh_section_attr,
        core_note = core_note_html,
        pbtns = primary_btns,
        more_lbl = escape_html(more_prints_lbl),
        sbtns = secondary_btns,
        l_sample = escape_html(ui_s.scripture_sample),
        quotes = quotes_html,
        l_books = escape_html(ui_s.books_included),
        bcount = spec.books_count,
        lic = escape_html(&spec.spdx_license),
        books = escape_html(&books_preview),
        l_reg = escape_html(ui_s.regional_editions),
        l_idx = escape_html(ui_s.index_label),
        nbrs = nbr_html,
        l_contact = escape_html(l_contact_btn),
        total = total_editions,
        hub_spokes = hub_spokes_html,
    );
    let max_bytes = crate::seo_landings::MAX_SINGLE_LANDING_BYTES;
    let mut compact = html_out;
    let soft_limit = if dir_attr == "rtl" { 11_100 } else { max_bytes };
    while compact.len() > soft_limit && hub_spokes_list.len() > 3 {
        let prev_block = render_spokes_block(&hub_spokes_list);
        hub_spokes_list.pop();
        let next_block = render_spokes_block(&hub_spokes_list);
        compact = compact.replace(&prev_block, &next_block);
    }
    if compact.len() > soft_limit && !hub_spokes_list.is_empty() {
        let prev_block = render_spokes_block(&hub_spokes_list);
        compact = compact.replace(&prev_block, "");
    }
    if compact.len() > max_bytes
        && let Some(eva_map) = archive_evangelios_v2
        && !eva_map.is_empty()
    {
        let mut compact_eva = String::new();
        for bk in ["MRK", "MAT", "LUK", "JHN"] {
            if let Some(ev) = eva_map.get(bk) {
                let tag = if ev.is_portion { "*" } else { "" };
                compact_eva.push_str(&format!(
                    "<a class=\"btn\" href=\"{}\">{}{} (<bdi dir=\"ltr\">{}p</bdi>)</a>",
                    escape_html(&ev.archive_pdf_url),
                    escape_html(crate::seo_landings_i18n::localize_book_name(ui_hint, bk)),
                    tag,
                    ev.total_pages,
                ));
            }
        }
        if !compact_eva.is_empty() {
            let item_link = format!(
                "<a class=\"btn\" href=\"https://archive.org/details/ekovoz-evangelios-{}\">Evangelios PDF</a>",
                escape_html(&spec.lang),
            );
            compact = compact.replace(&compact_eva, &item_link);
        }
    }
    if compact.len() > max_bytes && book_list_items.len() > 3 {
        let esc_books = escape_html(&books_preview);
        let short_books = format!(
            "{} … (+{} · {})",
            book_list_items[..3].join(" · "),
            book_list_items.len() - 3,
            book_list_items.len(),
        );
        compact = compact.replace(&esc_books, &escape_html(&short_books));
    }
    if compact.len() > max_bytes && neighbors.len() > 1 {
        let nbr = neighbors[0];
        let short_nbr = format!(
            "<a href=\"../{}/\">{} ({})</a>",
            escape_html(&nbr.lang),
            escape_html(&nbr.autonym),
            escape_html(&nbr.lang)
        );
        compact = compact.replace(&nbr_html, &short_nbr);
    }
    if compact.len() > max_bytes
        && let Some((osis, txt)) = spec.excerpts.first()
    {
        let ref_display = if clir_profile.native_dir == "rtl" {
            localize_rtl_osis(ui_hint, osis)
        } else {
            crate::seo_landings_i18n::format_human_verse_ref(ui_hint, osis)
        };
        let short_quote = format!(
            "<blockquote class=\"qt\" lang=\"{}\" dir=\"{}\" data-osis=\"{}\"><cite><bdi dir=\"auto\">{}</bdi></cite>{}</blockquote>",
            escape_html(&clir_profile.native_bcp47),
            clir_profile.native_dir,
            escape_html(osis),
            escape_html(&ref_display),
            escape_html(&truncate_chars(txt, 80))
        );
        if short_quote.len() < quotes_html.len() {
            compact = compact.replace(&quotes_html, &short_quote);
        }
    }
    if compact.len() > max_bytes && !hreflang_links.is_empty() {
        compact = compact.replace(&hreflang_links, "");
    }
    compact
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
    for (reg_id, items) in &by_region {
        sections_html.push_str(&format!(
            "<details class=\"reg-group\" data-region-id=\"{}\"><summary>{} ({})</summary><ul class=\"hub\">",
            reg_id,
            escape_html(macro_region_title(*reg_id)),
            items.len()
        ));
        for s in items {
            let clean_auto = canonical_native_autonym(&s.lang, &s.autonym);
            let clean_eng = strip_iso_qualifier(&s.english_name);
            let label = if clean_auto.eq_ignore_ascii_case(&clean_eng) {
                format!("{} ({}) · {} libros", clean_auto, s.lang, s.books_count)
            } else {
                format!(
                    "{} · {} ({}) · {} libros",
                    clean_auto, clean_eng, s.lang, s.books_count
                )
            };
            sections_html.push_str(&format!(
                "<li><a href=\"./{}/\"><bdi dir=\"auto\">{}</bdi></a></li>",
                escape_html(&s.lang),
                escape_html(&label)
            ));
        }
        sections_html.push_str("</ul></details>");
    }

    let featured_slugs = [
        "es", "en", "fr", "pt", "it", "de", "id", "tr", "ru", "zh-Hans", "zh-Hant", "ja", "ko",
        "hi", "bn", "ar", "ur", "fa", "vie", "mya", "npi", "lao", "sw", "hau", "stp", "quc",
        "ztp", "hat",
    ];
    let featured_picks: Vec<&LandingSpec> = featured_slugs
        .iter()
        .filter_map(|slug| specs.iter().find(|s| s.lang == *slug))
        .collect();
    let featured_links_html = featured_picks
        .iter()
        .map(|s| {
            format!(
                "<li><a href=\"./{}/\"><bdi dir=\"auto\">{}</bdi> <bdi dir=\"ltr\">({})</bdi></a></li>",
                escape_html(&s.lang),
                escape_html(&canonical_native_autonym(&s.lang, &s.autonym)),
                escape_html(&s.lang)
            )
        })
        .collect::<String>();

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
            "<details id=\"pdfDiasporaZipsDetails\" class=\"reg-group\"><summary>Paquetes Portátiles para Compartir Offline / Diáspora (&lt;= 2.5 MB ZIP · {} regionales)</summary><p>Descarga 1 ZIP por región con PDFs listos para imprimir 1 cara y reenviar por Bluetooth, WhatsApp o USB: <a href=\"https://archive.org/details/ekovoz-open-bible-john-simplex-24\" rel=\"noopener\">Colección completa en Internet Archive</a></p><ul class=\"hub\">{}</ul></details>",
            regional_zips.len(),
            items
        )
    };

    let canonical = format!("{}/pdf/", origin);
    let hub_hreflangs = build_core_hreflang_head_links("__hub__", origin);
    let ld_json = format!(
        "{{\"@context\":\"https://schema.org\",\"@type\":\"CollectionPage\",\"name\":\"Printable Bible PDF Directory ({} Editions) — Ekovoz\",\"url\":\"{}\",\"numberOfItems\":{},\"isAccessibleForFree\":true}}",
        specs.len(),
        json_escape_inner(&canonical),
        specs.len()
    );

    format!(
        "<!DOCTYPE html>\n<html lang=\"es\" dir=\"ltr\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; base-uri 'self'; form-action 'none';\">\n<meta name=\"referrer\" content=\"no-referrer\">\n<title>Biblia PDF para imprimir · Printable Bible PDF ({count} Biblias) — Ekovoz</title>\n<meta name=\"description\" content=\"Índice abierto de {count} Biblias gratuitas listas para imprimir en papel y leer sin internet.\">\n<link rel=\"canonical\" href=\"{can}\">\n{hub_hreflangs}<meta property=\"og:type\" content=\"website\">\n<meta property=\"og:title\" content=\"Printable Bible PDF & Offline Catalog ({count} Bibles) — Ekovoz\">\n<meta property=\"og:url\" content=\"{can}\">\n<meta property=\"og:image\" content=\"{ori}/og.png\">\n<script type=\"application/ld+json\">{ld}</script>\n<style>{hub_css}</style>\n</head>\n<body>\n<main>\n<header class=\"hd\"><a id=\"homeLink\" href=\"../\">← Ekovoz</a><span id=\"langBadge\" class=\"bdg\">{count} Biblias · PDF</span></header>\n<h1 id=\"pageTitle\">Biblia PDF para imprimir / Printable Bible PDF</h1>\n<p id=\"introCopy\">Ediciones abiertas verificadas listas para imprimir en cualquier papelería y leer sin conexión ({count} idiomas).</p>\n<input id=\"pdfIndexSearchInput\" class=\"srch\" type=\"search\" placeholder=\"Buscar idioma o ISO ({count} Biblias)…\" aria-label=\"Buscar entre {count} Biblias PDF\">\n<nav class=\"ft\" aria-label=\"Acciones rápidas PDF\"><a id=\"openApp\" class=\"p\" href=\"../?work=biblia&intent=print\">Abrir generador PDF en Ekovoz</a><a href=\"../evangelios/es/\">Los 4 Evangelios para imprimir</a></nav>\n<div role=\"region\" aria-label=\"Directory of {count} Bibles\">\n<section id=\"pdfFeaturedAccess\" class=\"feat-box\" aria-label=\"Idiomas principales y obras\">\n<h2>Idiomas principales ({featured_n}) y cuadernos</h2>\n<ul class=\"hub\">{featured}<li><a href=\"../felices/es/\">Los Felices (Mateo 5 para colorear)</a></li></ul>\n</section>\n<div id=\"pdfAllRegionsDirectory\" class=\"feat-box\" aria-label=\"12 macrorregiones ISO 639-3\">\n<h2>Explorar todas las 12 macrorregiones ISO 639-3 ({count} ediciones)</h2>\n{sections}\n</div>\n{zips}\n<details id=\"pdfQuickModesDetails\" class=\"reg-group\"><summary>Formatos rápidos de impresión y soporte (1 capítulo, cuadernillo, offline)</summary>\n<ul>\n<li><a id=\"dose1\" href=\"../?work=biblia&intent=print&dose=1\">1. PDF de un capítulo o pasaje (&lt;= 12 págs.)</a></li>\n<li><a id=\"dose2\" href=\"../?work=biblia&intent=print&dose=2\">2. Cuadernillo de estudio (doble cara)</a></li>\n<li><a id=\"dose3\" href=\"../?work=biblia&intent=print&dose=3\">3. Biblia completa por etapas</a></li>\n<li><a id=\"packVault\" href=\"../?work=biblia&intent=vault\">Paquete completo sin conexión</a></li>\n<li><a id=\"contactLink\" href=\"../?work=biblia&modal=support\">Contacto / Reportar</a></li>\n</ul>\n</details>\n</div>\n</main>\n<script>\n(() => {{\n  const searchEl = document.getElementById(\"pdfIndexSearchInput\");\n  const dirWrap = document.getElementById(\"pdfAllRegionsDirectory\");\n  if (searchEl && dirWrap) {{\n    const groups = Array.from(dirWrap.querySelectorAll(\"details.reg-group\"));\n    searchEl.addEventListener(\"input\", () => {{\n      const term = String(searchEl.value || \"\").trim().toLowerCase();\n      if (term && \"open\" in dirWrap) {{ dirWrap.open = true; }}\n      for (const g of groups) {{\n        let matches = 0;\n        for (const li of g.querySelectorAll(\"li\")) {{\n          const show = !term || li.textContent.toLowerCase().includes(term);\n          li.hidden = !show;\n          if (show) matches += 1;\n        }}\n        g.hidden = Boolean(term) && matches === 0;\n        g.open = Boolean(term) && matches > 0;\n      }}\n    }});\n  }}\n  const q = new URLSearchParams(location.search);\n  const rawLang = q.get(\"lang\") || \"\";\n  if (!rawLang) return;\n  const lang = /^[a-zA-Z]{{2,3}}(?:-[A-Za-z0-9]{{2,8}})*$/.test(rawLang) ? rawLang : \"es\";\n  const ui = (q.get(\"ui\") || (lang === \"en\" ? \"en\" : \"es\")).toLowerCase();\n  const isEn = ui.startsWith(\"en\");\n  document.documentElement.lang = lang;\n  document.documentElement.dir = /^(ar|fa|ur|he)$/i.test(lang) ? \"rtl\" : \"ltr\";\n  const base = `../?work=biblia&ui=${{encodeURIComponent(isEn ? \"en\" : \"es\")}}&lang=${{encodeURIComponent(lang)}}`;\n  document.getElementById(\"langBadge\").textContent = `${{lang}} · PDF`;\n  document.getElementById(\"pageTitle\").textContent = isEn ? `Printable Bible PDF (${{lang}})` : `Biblia PDF para imprimir (${{lang}})`;\n  if (isEn) {{\n    document.getElementById(\"introCopy\").textContent = \"Verified offline scripture edition ready for staged two-sided home printing.\";\n    document.getElementById(\"dose1\").textContent = \"1. Chapter or Passage PDF (<= 12 pp.)\";\n    document.getElementById(\"dose2\").textContent = \"2. Printable Study Booklet PDF\";\n    document.getElementById(\"dose3\").textContent = \"3. Full Bible PDF Stages & Formats\";\n    document.getElementById(\"openApp\").textContent = \"Open Live Print Preview\";\n    document.getElementById(\"packVault\").textContent = \"Verified Offline Bible Pack\";\n  }}\n  document.getElementById(\"homeLink\").href = base;\n  document.getElementById(\"dose1\").href = `${{base}}&intent=print&dose=1`;\n  document.getElementById(\"dose2\").href = `${{base}}&intent=print&dose=2`;\n  document.getElementById(\"dose3\").href = `${{base}}&intent=print&dose=3`;\n  document.getElementById(\"openApp\").href = base;\n  document.getElementById(\"packVault\").href = `${{base}}&intent=vault`;\n}})();\n</script>\n</body>\n</html>\n",
        count = specs.len(),
        hub_css = crate::seo_portal_theme::PDF_HUB_CSS,
        can = escape_html(&canonical),
        hub_hreflangs = hub_hreflangs,
        ori = escape_html(origin),
        ld = ld_json,
        zips = offline_zips_html,
        sections = sections_html,
        featured = featured_links_html,
        featured_n = featured_picks.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_emits_hreflang_and_visible_featured_grid() {
        let sample = LandingSpec {
            lang: "es".to_string(),
            iso3: "spa".to_string(),
            autonym: "Español".to_string(),
            english_name: "Spanish".to_string(),
            translation_name: "Siglo XXI".to_string(),
            script: "Latn".to_string(),
            spdx_license: "PD".to_string(),
            tier: 1,
            books_count: 66,
            verses_count: 31102,
            pack_bytes: 1_000_000,
            l1_speakers: 480_000_000,
            macro_region_id: 3,
            sha256_prefix: "001122334455".to_string(),
            first_book: "JHN".to_string(),
            first_chapter: 1,
            available_books: vec!["GEN".to_string(), "JHN".to_string()],
            excerpts: vec![("JHN.3.16".to_string(), "Porque de tal manera amó Dios al mundo.".to_string())],
        };
        let html = render_hub_html(&[sample], "https://ekovoz.github.io", &[]);
        assert!(html.contains("<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://ekovoz.github.io/pdf/\">"));
        assert!(html.contains("<link rel=\"alternate\" hreflang=\"es\" href=\"https://ekovoz.github.io/pdf/es/\">"));
        assert!(html.contains("<section id=\"pdfFeaturedAccess\""));
        assert!(html.contains("../evangelios/es/"));
        assert!(html.contains("../felices/es/"));
    }

    #[test]
    fn capsule_rtl_ar_isolates_bdi_without_dangling_parens_and_strips_individual_language() {
        let mut ar = sample_spec_for_test("ar", "arb", "العربية", "Arabic");
        ar.script = "Arab".to_string();
        let npi = sample_spec_for_test("npi", "npi", "Nepali (individual language)", "Nepali (individual language)");
        let it_spec = sample_spec_for_test("it", "ita", "Italian", "Italian");
        let tr_spec = sample_spec_for_test("tr", "tur", "Turkish", "Turkish");
        let hub = render_hub_html(&[ar.clone(), npi, it_spec, tr_spec], "https://ekovoz.github.io", &[]);
        assert!(!hub.contains("(individual language)"), "hub must strip (individual language)");
        assert!(hub.contains("<bdi dir=\"auto\">Italiano</bdi> <bdi dir=\"ltr\">(it)</bdi>"), "hub must prefer native autonym Italiano");
        assert!(hub.contains("<bdi dir=\"auto\">Türkçe</bdi> <bdi dir=\"ltr\">(tr)</bdi>"), "hub must prefer native autonym Türkçe");
        assert!(!hub.contains("🧳"), "hub must not emit bag emoji");
        let af = crate::seo_landings::ArchiveFullEditionEntry {
            lang: "ar".to_string(),
            identifier: "ekovoz-bible-ar".to_string(),
            archive_item_url: "https://archive.org/details/ekovoz-bible-ar".to_string(),
            archive_pdf_url: "https://archive.org/download/ekovoz-bible-ar/ekovoz-bible-ar.pdf".to_string(),
            bytes: 41_382_470,
            sha256: "c13c0ca8b2ff0d0d".to_string(),
            total_pages: 394,
            scope: "Full Bible".to_string(),
            scope_es: "Biblia completa".to_string(),
            spdx_license: "CC-BY-SA-4.0".to_string(),
        };
        let html = render_capsule_html_with_evangelios(&ar, "https://ekovoz.github.io", &[], 262, None, Some(&af), None, None);
        assert!(html.contains("<bdi dir=\"ltr\">PDF (394p · 39.5 MB · CC-BY-SA-4.0)</bdi>"));
        assert!(!html.contains("</bdi>)"), "RTL output must not leave dangling closing paren outside </bdi>");
        assert!(html.contains("<span class=\"bdg\"><bdi dir=\"ltr\">ar ·"));
    }

    fn sample_spec_for_test(lang: &str, iso3: &str, autonym: &str, english: &str) -> LandingSpec {
        LandingSpec {
            lang: lang.to_string(),
            iso3: iso3.to_string(),
            autonym: autonym.to_string(),
            english_name: english.to_string(),
            translation_name: "Open Bible".to_string(),
            script: "Latn".to_string(),
            spdx_license: "CC0-1.0".to_string(),
            tier: 1,
            books_count: 66,
            verses_count: 31102,
            pack_bytes: 1_100_000,
            l1_speakers: 10_000_000,
            macro_region_id: 6,
            sha256_prefix: "abcdef012345".to_string(),
            first_book: "JHN".to_string(),
            first_chapter: 1,
            available_books: vec!["GEN".to_string(), "JHN".to_string()],
            excerpts: vec![("JHN.3.16".to_string(), "يوحنا 3:16".to_string())],
        }
    }
}
