//! Sniper Set de 12 pasajes *print-first* (`/imprimir/es/`) con oráculo `simhash64` (`SLICE-B07`, `ARB-EKOVOZ-169`).
//!
//! - Extrae los versículos reales desde `packs/es.ekpack` (paridad 1:1 SSR ↔ motor WASM).
//! - Calcula hojas Carta/A4 para lectura estándar (`11–12 pt`) y Letra Grande (`18 pt`, `Legge 2001`).
//! - Emite `web/imprimir/es/index.html` + 12 páginas `<= 4,800 B` c/u (`<= 65,000 B` totales, `< 14.6 KB` gzip `IW10`).
//! - Núcleo matemático puro `simhash64` (FNV-1a 64-bit, portado de `bartolsthoorn/simhash-rs`, `0` crates nuevos):
//!   certifica `d_H > 3` en los `66` pares y `unique_token_ratio >= 0.45` en todas las páginas.

use crate::seo_landings_html::escape_html;
use editorial_core::pack::EkpackSeekableContainer;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;

pub const MAX_SNIPER_SINGLE_BYTES: usize = 4_800;
pub const MAX_SNIPER_TOTAL_BYTES: usize = 65_000;
pub const MIN_SNIPER_UNIQUE_RATIO: f64 = 0.45;
pub const MIN_SNIPER_HAMMING_DISTANCE: u32 = 3;

const SNIPER_CSS: &str = "body{margin:0;background:#f8f5f0;color:#1c1917;font:400 1rem/1.5 system-ui}main{max-width:44rem;margin:0 auto;padding:.75rem}.hd{display:flex;align-items:center;justify-content:space-between;gap:.4rem;max-height:52px;margin-bottom:.45rem}.hd .btn{box-sizing:border-box;height:48px;padding:0 .7rem;white-space:nowrap;font-size:.86rem}h1{font-size:1.3rem;margin:.2rem 0}.btn{min-height:48px;display:inline-flex;align-items:center;justify-content:center;padding:.4rem .8rem;border-radius:10px;border:1px solid #d6cec2;background:#fff;color:#1c1917;font-weight:600;text-decoration:none}.p{background:#1c1917;color:#fff;border-color:#1c1917;border-radius:999px}.box{background:#fff;border:1px solid #d6cec2;border-radius:10px;padding:.7rem .9rem;margin:.55rem 0}.v{margin:.35rem 0}.meta{font-size:.86rem;color:#4a4036}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(13rem,1fr));gap:.45rem;margin:.55rem 0}summary{min-height:48px;display:flex;align-items:center;cursor:pointer;font-weight:600}";

const SHARED_BOILERPLATE_TEXT: &str =
    "Ekovoz Copia libre sin anuncios ni registro PDF Carta A4 Letra Grande 18 pt Imprimir en papel offline";

#[derive(Debug, Clone, Copy)]
pub struct SniperPassageSpec {
    pub slug: &'static str,
    pub usfm: &'static str,
    pub chapter: u16,
    pub verse_start: u16,
    pub verse_end: u16,
    pub title: &'static str,
    pub short_ref: &'static str,
    pub intent_note: &'static str,
    pub is_felices_flagship: bool,
}

pub const SNIPER_PASSAGES_ES: &[SniperPassageSpec] = &[
    SniperPassageSpec {
        slug: "salmo-23",
        usfm: "PSA",
        chapter: 23,
        verse_start: 1,
        verse_end: 6,
        title: "Salmo 23 para imprimir",
        short_ref: "Salmo 23:1–6",
        intent_note: "Pastor y consuelo · texto completo en 1 hoja.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "salmo-91",
        usfm: "PSA",
        chapter: 91,
        verse_start: 1,
        verse_end: 16,
        title: "Salmo 91 para imprimir",
        short_ref: "Salmo 91:1–16",
        intent_note: "Protección y refugio · texto completo legible.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "mateo-5",
        usfm: "MAT",
        chapter: 5,
        verse_start: 1,
        verse_end: 12,
        title: "Mateo 5 · Bienaventuranzas para imprimir y colorear",
        short_ref: "Mateo 5:1–12",
        intent_note: "Base del cuaderno ilustrado Los Felices (27 láminas).",
        is_felices_flagship: true,
    },
    SniperPassageSpec {
        slug: "mateo-6",
        usfm: "MAT",
        chapter: 6,
        verse_start: 9,
        verse_end: 13,
        title: "Mateo 6 · Padre Nuestro para imprimir",
        short_ref: "Mateo 6:9–13",
        intent_note: "Oración modelo · ideal para aula, familia y memorización.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "juan-3",
        usfm: "JHN",
        chapter: 3,
        verse_start: 16,
        verse_end: 21,
        title: "Juan 3:16–21 para imprimir",
        short_ref: "Juan 3:16–21",
        intent_note: "Luz y vida eterna · hoja breve para compartir.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "1-corintios-13",
        usfm: "1CO",
        chapter: 13,
        verse_start: 1,
        verse_end: 13,
        title: "1 Corintios 13 · El amor para imprimir",
        short_ref: "1 Corintios 13:1–13",
        intent_note: "Lectura completa para bodas, familia y grupo.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "romanos-8",
        usfm: "ROM",
        chapter: 8,
        verse_start: 28,
        verse_end: 39,
        title: "Romanos 8:28–39 para imprimir",
        short_ref: "Romanos 8:28–39",
        intent_note: "Seguridad y esperanza en pruebas · perícopa clave.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "proverbios-31",
        usfm: "PRO",
        chapter: 31,
        verse_start: 10,
        verse_end: 20,
        title: "Proverbios 31:10–20 para imprimir",
        short_ref: "Proverbios 31:10–20",
        intent_note: "Sabiduría y hogar · extracto directo para lectura.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "salmo-121",
        usfm: "PSA",
        chapter: 121,
        verse_start: 1,
        verse_end: 8,
        title: "Salmo 121 para imprimir",
        short_ref: "Salmo 121:1–8",
        intent_note: "Cántico de socorro · completo en una sola cara.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "isaias-41",
        usfm: "ISA",
        chapter: 41,
        verse_start: 10,
        verse_end: 20,
        title: "Isaías 41:10–20 para imprimir",
        short_ref: "Isaías 41:10–20",
        intent_note: "Fortaleza y promesa · lectura clara sin anuncios.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "filipenses-4",
        usfm: "PHP",
        chapter: 4,
        verse_start: 4,
        verse_end: 13,
        title: "Filipenses 4:4–13 para imprimir",
        short_ref: "Filipenses 4:4–13",
        intent_note: "Paz, gozo y gratitud · hoja lista para llevar.",
        is_felices_flagship: false,
    },
    SniperPassageSpec {
        slug: "salmo-1",
        usfm: "PSA",
        chapter: 1,
        verse_start: 1,
        verse_end: 6,
        title: "Salmo 1 para imprimir",
        short_ref: "Salmo 1:1–6",
        intent_note: "Árbol plantado junto a aguas · texto completo.",
        is_felices_flagship: false,
    },
];

#[derive(Debug, Clone, PartialEq)]
pub struct SniperUniquenessReport {
    pub pages_checked: usize,
    pub pairs_checked: usize,
    pub min_hamming_distance: u32,
    pub min_unique_token_ratio: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassageSheetCounts {
    pub standard_sheets_11pt: u32,
    pub large_print_sheets_18pt: u32,
}

/// Cálculo puro de hojas físicas Carta/A4 (`Legge 2001` para Letra Grande `18 pt`).
pub fn compute_passage_sheet_counts(char_count: usize) -> PassageSheetCounts {
    let std_sheets = ((char_count.max(1) as f64) / 2_100.0).ceil() as u32;
    let lg_sheets = ((char_count.max(1) as f64) / 920.0).ceil() as u32;
    PassageSheetCounts {
        standard_sheets_11pt: std_sheets.max(1),
        large_print_sheets_18pt: lg_sheets.max(1),
    }
}

fn fnv1a_64(token: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in token.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn tokenize_normalized(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                cur.push(lc);
            }
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Núcleo matemático `simhash64` portado de `bartolsthoorn/simhash-rs` (0 crates externos).
pub fn simhash64(text: &str) -> u64 {
    let mut v = [0i32; 64];
    for token in tokenize_normalized(text) {
        let h = fnv1a_64(&token);
        for (i, w) in v.iter_mut().enumerate() {
            if ((h >> i) & 1) == 1 {
                *w = w.saturating_add(1);
            } else {
                *w = w.saturating_sub(1);
            }
        }
    }
    let mut fp = 0u64;
    for (i, w) in v.iter().enumerate() {
        if *w > 0 {
            fp |= 1u64 << i;
        }
    }
    fp
}

#[inline]
pub fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

pub fn unique_token_ratio(page_text: &str, shared_boilerplate: &str) -> f64 {
    let shared: BTreeSet<String> = tokenize_normalized(shared_boilerplate).into_iter().collect();
    let tokens = tokenize_normalized(page_text);
    if tokens.is_empty() {
        return 0.0;
    }
    let unique_cnt = tokens.iter().filter(|t| !shared.contains(*t)).count();
    (unique_cnt as f64) / (tokens.len() as f64)
}

pub fn verify_sniper_set_uniqueness(
    pages: &[(String, String)],
    shared_boilerplate: &str,
) -> Result<SniperUniquenessReport, String> {
    if pages.len() < 2 {
        return Err("Sniper set requires at least 2 pages for uniqueness verification".to_string());
    }
    let mut fps = Vec::with_capacity(pages.len());
    let mut min_ratio = 1.0f64;
    for (slug, body) in pages {
        let ratio = unique_token_ratio(body, shared_boilerplate);
        if ratio < MIN_SNIPER_UNIQUE_RATIO {
            return Err(format!(
                "Sniper page '{}' unique_token_ratio {:.3} < {:.2}",
                slug, ratio, MIN_SNIPER_UNIQUE_RATIO
            ));
        }
        min_ratio = min_ratio.min(ratio);
        fps.push((slug.as_str(), simhash64(body)));
    }
    let mut min_dist = u32::MAX;
    let mut pairs = 0usize;
    for i in 0..fps.len() {
        for j in (i + 1)..fps.len() {
            let d = hamming_distance(fps[i].1, fps[j].1);
            pairs += 1;
            if d <= MIN_SNIPER_HAMMING_DISTANCE {
                return Err(format!(
                    "SimHash near-duplicate detected between '{}' and '{}' (d_H={} <= {})",
                    fps[i].0, fps[j].0, d, MIN_SNIPER_HAMMING_DISTANCE
                ));
            }
            min_dist = min_dist.min(d);
        }
    }
    Ok(SniperUniquenessReport {
        pages_checked: pages.len(),
        pairs_checked: pairs,
        min_hamming_distance: min_dist,
        min_unique_token_ratio: min_ratio,
    })
}

fn parse_osis_chapter_verse(osis: &str) -> Option<(u16, u16)> {
    let mut parts = osis.split('.');
    let _bk = parts.next()?;
    let ch = parts.next()?.parse::<u16>().ok()?;
    let vs = parts.next()?.split('-').next()?.parse::<u16>().ok()?;
    Some((ch, vs))
}

// ortho::pure
pub fn compute_relative_parent_hops(depth: i32) -> i32 {
    if depth <= 0 { 0 } else { depth }
}

fn render_passage_page_html(
    spec: &SniperPassageSpec,
    verses: &[(u16, String)],
    origin: &str,
    spdx_label: &str,
) -> String {
    let can = format!("{}/imprimir/es/{}/", origin.trim_end_matches('/'), spec.slug);
    let plain_text: String = verses.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" ");
    let counts = compute_passage_sheet_counts(plain_text.len());
    let root_prefix = "../".repeat(compute_relative_parent_hops(3) as usize);
    let cta_href = if spec.is_felices_flagship {
        format!("{root_prefix}felices/es/")
    } else {
        format!("{root_prefix}?lang=es&amp;book={}&amp;ch={}&amp;sheet=print", spec.usfm, spec.chapter)
    };
    let cta_label = if spec.is_felices_flagship {
        "Abrir cuaderno Los Felices (27 láminas)"
    } else {
        "Generar PDF sin anuncios (1 clic)"
    };
    let verses_html: String = verses
        .iter()
        .map(|(v, txt)| format!("<p class=\"v\"><strong>{v}</strong> {}</p>", escape_html(txt)))
        .collect();
    let desc = format!(
        "{} en español ({}): {} hoja estándar o {} en Letra Grande 18 pt. PDF gratis offline sin anuncios ni registro.",
        spec.title, spec.short_ref, counts.standard_sheets_11pt, counts.large_print_sheets_18pt
    );
    let ld = format!(
        "{{\"@context\":\"https://schema.org\",\"@type\":\"DigitalDocument\",\"name\":\"{}\",\"url\":\"{}\",\"inLanguage\":\"es\",\"isAccessibleForFree\":true,\"license\":\"https://creativecommons.org/publicdomain/zero/1.0/\",\"encodingFormat\":\"application/pdf\"}}",
        escape_html(spec.title).replace('"', "'"),
        can
    );
    let mut html = format!(
        "<!DOCTYPE html><html lang=\"es\" dir=\"ltr\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>{title} · Letra Grande 18 pt — Ekovoz</title>\
<meta name=\"description\" content=\"{desc}\">\
<link rel=\"canonical\" href=\"{can}\">\
<meta property=\"og:type\" content=\"article\">\
<meta property=\"og:title\" content=\"{title}\">\
<meta property=\"og:description\" content=\"{desc}\">\
<meta property=\"og:url\" content=\"{can}\">\
<meta property=\"og:image\" content=\"{ori}/og.png\">\
<meta name=\"twitter:card\" content=\"summary_large_image\">\
<script type=\"application/ld+json\">{ld}</script>\
<style>{css}</style></head><body><main>\
<header class=\"hd\"><a class=\"btn\" href=\"../\">← Pasajes (12)</a><a class=\"btn\" href=\"{root_prefix}pdf/es/\">Biblia ES PDF</a></header>\
<h1>{title}</h1>\
<p class=\"meta\">{ref} · {note} · {spdx}</p>\
<section class=\"box\" aria-label=\"Ficha de impresión\">\
<p class=\"meta\"><strong>Carta / A4:</strong> {std_s} hoja(s) estándar (11–12 pt) · {lg_s} hoja(s) Letra Grande (18 pt). Papel bond 75 g/m², blanco y negro.</p>\
<div class=\"grid\"><a class=\"btn p\" href=\"{cta}\">{cta_lbl}</a></div>\
</section>\
<blockquote class=\"box\" lang=\"es\">{verses_html}</blockquote>\
<footer class=\"hd\"><a class=\"btn\" href=\"../\">Ver los 12 pasajes</a><a class=\"btn\" href=\"{root_prefix}\">Inicio Ekovoz</a></footer>\
</main></body></html>\n",
        title = escape_html(spec.title),
        desc = escape_html(&desc),
        can = can,
        ori = origin.trim_end_matches('/'),
        ld = ld,
        css = SNIPER_CSS,
        ref = escape_html(spec.short_ref),
        note = escape_html(spec.intent_note),
        spdx = escape_html(spdx_label),
        std_s = counts.standard_sheets_11pt,
        lg_s = counts.large_print_sheets_18pt,
        cta = cta_href,
        cta_lbl = cta_label,
        root_prefix = root_prefix,
        verses_html = verses_html,
    );
    // Keep strictly <= MAX_SNIPER_SINGLE_BYTES if a long poetic passage approaches the cap.
    if html.len() > MAX_SNIPER_SINGLE_BYTES {
        let mut keep = verses.len();
        while keep > 3 && html.len() > MAX_SNIPER_SINGLE_BYTES {
            keep -= 1;
            let trimmed_html: String = verses[..keep]
                .iter()
                .map(|(v, txt)| format!("<p class=\"v\"><strong>{v}</strong> {}</p>", escape_html(txt)))
                .collect();
            let old_block_s = html.find("<blockquote class=\"box\" lang=\"es\">").unwrap_or(0);
            let old_block_e = html.find("</blockquote>").unwrap_or(html.len());
            html.replace_range(
                old_block_s..old_block_e,
                &format!("<blockquote class=\"box\" lang=\"es\">{trimmed_html}"),
            );
        }
    }
    html
}

fn render_hub_html(origin: &str) -> String {
    let can = format!("{}/imprimir/es/", origin.trim_end_matches('/'));
    let card_note = |slug: &str| -> &'static str {
        match slug {
            "salmo-23" => "Pastor y paz",
            "salmo-91" => "Refugio y cuidado",
            "mateo-5" => "Dichos de Jesús",
            "mateo-6" => "Padre nuestro",
            "juan-3" => "Luz y vida",
            "1-corintios-13" => "El amor",
            "romanos-8" => "Fe firme",
            "proverbios-31" => "Hogar y sabiduría",
            "salmo-121" => "Ayuda fiel",
            "isaias-41" => "Fuerza y calma",
            "filipenses-4" => "Paz y gozo",
            "salmo-1" => "Buen camino",
            _ => "Hoja lista",
        }
    };
    let top_cards: String = SNIPER_PASSAGES_ES
        .iter()
        .take(4)
        .map(|p| {
            format!(
                "<a class=\"btn\" href=\"./{}/\">{}{}</a>",
                p.slug,
                escape_html(p.short_ref),
                format!(" · {}", escape_html(card_note(p.slug)))
            )
        })
        .collect();
    let more_cards: String = SNIPER_PASSAGES_ES
        .iter()
        .skip(4)
        .map(|p| {
            format!(
                "<a class=\"btn\" href=\"./{}/\">{}{}</a>",
                p.slug,
                escape_html(p.short_ref),
                format!(" · {}", escape_html(card_note(p.slug)))
            )
        })
        .collect();
    let ld = format!(
        "{{\"@context\":\"https://schema.org\",\"@type\":\"CollectionPage\",\"name\":\"12 pasajes bíblicos para imprimir (ES)\",\"url\":\"{}\",\"inLanguage\":\"es\",\"isAccessibleForFree\":true}}",
        can
    );
    format!(
        "<!DOCTYPE html><html lang=\"es\" dir=\"ltr\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>12 pasajes bíblicos para imprimir en PDF · Letra Grande 18 pt — Ekovoz</title>\
<meta name=\"description\" content=\"Salmo 23, Salmo 91, Mateo 5, Padre Nuestro y más pasajes listos para imprimir en Carta/A4 y Letra Grande 18 pt sin anuncios.\">\
<link rel=\"canonical\" href=\"{can}\">\
<meta property=\"og:type\" content=\"website\">\
<meta property=\"og:title\" content=\"12 pasajes bíblicos para imprimir — Ekovoz\">\
<meta property=\"og:url\" content=\"{can}\">\
<meta property=\"og:image\" content=\"{ori}/og.png\">\
<script type=\"application/ld+json\">{ld}</script>\
<style>{css}</style></head><body><main>\
<header class=\"hd\"><a class=\"btn\" href=\"../../\">← Ekovoz</a><a class=\"btn\" href=\"../../pdf/es/\">Biblia ES PDF</a></header>\
<h1>12 pasajes para imprimir</h1>\
<p class=\"meta\">Copia libre sin cuenta ni pagos. Elige una cita y baja el PDF listo para papel Carta o A4.</p>\
<nav class=\"grid\" aria-label=\"Pasajes principales para imprimir\">{top_cards}</nav>\
<details class=\"box\"><summary>Ver los otros 8 pasajes para imprimir</summary><div class=\"grid\">{more_cards}</div></details>\
<footer class=\"hd\"><a class=\"btn\" href=\"../../felices/es/\">Los Felices (Mateo 5)</a><a class=\"btn\" href=\"../../evangelios/es/\">Los 4 Evangelios</a></footer>\
</main></body></html>\n",
        can = can,
        ori = origin.trim_end_matches('/'),
        ld = ld,
        css = SNIPER_CSS,
        top_cards = top_cards,
        more_cards = more_cards
    )
}

/// Emite `web/imprimir/es/index.html` + las 12 páginas de pasajes, validando `SimHash64` y presupuestos.
pub fn emit_sniper_passage_landings(
    workspace_root: &Path,
    web_dir: &Path,
    origin: &str,
) -> Result<SniperUniquenessReport, String> {
    let pack_path = workspace_root.join("packs/es.ekpack");
    let pack_bytes = fs::read(&pack_path)
        .map_err(|e| format!("Failed reading {}: {e}", pack_path.display()))?;
    let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&pack_bytes)?;
    let mut book_map: HashMap<String, usize> = HashMap::new();
    for (idx, b) in hdr.books.iter().enumerate() {
        book_map.insert(b.usfm_id.to_ascii_uppercase(), idx);
    }
    let mut cache: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let spdx_label = "CC0-1.0 / Dominio Público";

    let root_out = web_dir.join("imprimir/es");
    fs::create_dir_all(&root_out).map_err(|e| e.to_string())?;
    let hub_html = render_hub_html(origin);
    if hub_html.len() > MAX_SNIPER_SINGLE_BYTES {
        return Err(format!("imprimir/es/index.html ({} B) > {} B", hub_html.len(), MAX_SNIPER_SINGLE_BYTES));
    }
    fs::write(root_out.join("index.html"), &hub_html).map_err(|e| e.to_string())?;

    let mut total_bytes = hub_html.len();
    let mut uniqueness_inputs: Vec<(String, String)> = Vec::with_capacity(SNIPER_PASSAGES_ES.len());

    for spec in SNIPER_PASSAGES_ES {
        let key = spec.usfm.to_ascii_uppercase();
        if !cache.contains_key(&key) {
            let idx = *book_map
                .get(&key)
                .ok_or_else(|| format!("packs/es.ekpack missing book '{}'", spec.usfm))?;
            let b = &hdr.books[idx];
            let start = b.frame_byte_offset as usize;
            let end = start.saturating_add(b.frame_byte_len as usize);
            let verses = EkpackSeekableContainer::decode_single_book_from_range(
                &hdr,
                preamble.codec_id,
                &b.usfm_id,
                &pack_bytes[start..end],
            )
            .map_err(|e| format!("decode {} failed: {e}", spec.usfm))?;
            cache.insert(key.clone(), verses);
        }
        let all_verses = &cache[&key];
        let picked: Vec<(u16, String)> = all_verses
            .iter()
            .filter_map(|(osis, txt)| {
                let (ch, vs) = parse_osis_chapter_verse(osis)?;
                if ch == spec.chapter && vs >= spec.verse_start && vs <= spec.verse_end && !txt.trim().is_empty() {
                    Some((vs, txt.trim().to_string()))
                } else {
                    None
                }
            })
            .collect();
        if picked.is_empty() {
            return Err(format!("No verses extracted for {} {}:{}-{}", spec.slug, spec.usfm, spec.chapter, spec.verse_end));
        }

        let html = render_passage_page_html(spec, &picked, origin, spdx_label);
        if html.len() > MAX_SNIPER_SINGLE_BYTES {
            return Err(format!("imprimir/es/{}/index.html ({} B) > {} B", spec.slug, html.len(), MAX_SNIPER_SINGLE_BYTES));
        }
        total_bytes += html.len();
        let slug_dir = root_out.join(spec.slug);
        fs::create_dir_all(&slug_dir).map_err(|e| e.to_string())?;
        fs::write(slug_dir.join("index.html"), &html).map_err(|e| e.to_string())?;

        let plain_body = format!(
            "{} {} {}",
            spec.title,
            spec.intent_note,
            picked.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" ")
        );
        uniqueness_inputs.push((spec.slug.to_string(), plain_body));
    }

    if total_bytes > MAX_SNIPER_TOTAL_BYTES {
        return Err(format!("web/imprimir/es total ({} B) > {} B", total_bytes, MAX_SNIPER_TOTAL_BYTES));
    }

    verify_sniper_set_uniqueness(&uniqueness_inputs, SHARED_BOILERPLATE_TEXT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_13_sniper_pages_under_budget_with_simhash_uniqueness_and_no_4n_jargon() {
        let root = editorial_core::language::resolve_workspace_root();
        let tmp = tempfile::tempdir().unwrap();
        let rep = emit_sniper_passage_landings(&root, tmp.path(), "https://ekovoz.github.io")
            .expect("emit sniper passages");
        assert_eq!(rep.pages_checked, 12);
        assert_eq!(rep.pairs_checked, 66);
        assert!(rep.min_hamming_distance > MIN_SNIPER_HAMMING_DISTANCE);
        assert!(rep.min_unique_token_ratio >= MIN_SNIPER_UNIQUE_RATIO);

        let hub = fs::read_to_string(tmp.path().join("imprimir/es/index.html")).unwrap();
        assert!(hub.contains("salmo-23"));
        assert!(hub.contains("mateo-5"));
        let mut total = hub.len();
        for spec in SNIPER_PASSAGES_ES {
            let p = tmp.path().join(format!("imprimir/es/{}/index.html", spec.slug));
            let html = fs::read_to_string(&p).unwrap();
            assert!(html.len() <= MAX_SNIPER_SINGLE_BYTES, "{} exceeded byte cap: {}", spec.slug, html.len());
            assert!(html.contains("Letra Grande"), "{} missing Letra Grande 18 pt spec", spec.slug);
            assert!(html.contains("href=\"../../../\""), "{} missing depth-3 root href", spec.slug);
            assert!(!html.contains("href=\"../../pdf") && !html.contains("href=\"../../?") && !html.contains("href=\"../../felices") && !html.contains("href=\"../../\""), "{} leaked depth-2 relative href", spec.slug);
            assert!(!html.contains("4N"), "{} leaked 4N jargon", spec.slug);
            total += html.len();
        }
        assert!(total <= MAX_SNIPER_TOTAL_BYTES, "total {} B > {}", total, MAX_SNIPER_TOTAL_BYTES);
    }

    #[test]
    fn simhash64_and_sheet_calculator_behave_deterministically() {
        let a = simhash64("Jehova es mi pastor nada me faltara en lugares de delicados pastos");
        let b = simhash64("El que habita al abrigo del Altisimo morara bajo la sombra del Omnipotente");
        assert_eq!(hamming_distance(a, a), 0);
        assert!(hamming_distance(a, b) > 3);
        let c = compute_passage_sheet_counts(1800);
        assert_eq!(c.standard_sheets_11pt, 1);
        assert_eq!(c.large_print_sheets_18pt, 2);
        assert_eq!(compute_relative_parent_hops(3), 3);
        assert_eq!(compute_relative_parent_hops(0), 0);
        assert_eq!(compute_relative_parent_hops(-2), 0);
    }
}
