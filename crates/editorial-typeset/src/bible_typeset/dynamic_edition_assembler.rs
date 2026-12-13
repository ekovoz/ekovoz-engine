//! Ensamblador Editorial Dinámico (`D3-PDF`, `D7-PDF`, `D8-PDF`, `D9-PDF`).
//!
//! Compila desde `.ekpack` cualquier alcance real (`80` Biblias completas, `109` NTs,
//! `74` Porciones) libro-por-libro / bloque pequeño en Typst (`< 150 MB` RAM en host de 8 GB),
//! fusiona lossless vía `merge_and_deduplicate_canonical_blocks`, instala `/Outlines` dinámico
//! solo para los libros/capítulos presentes e inyecta `/Info` completo y colofón legal `SPDX`.

use crate::bible_typeset::{
    PaperFormat, canonical_verse_ordinal, escape_typst_plain_text, format_typst_font_tuple,
    UNIVERSAL_FONT_CHAIN,
};
use crate::editorial_pdf_spec::{
    EditorialPdfMeta, FovealScriptLayout, load_book_title_map_for_lang, resolve_book_title_3_tier,
};
use crate::pdf_builder::{
    BibleOutlineEntry, compile_typst_to_pdf_with_single_pass_metrics,
    compile_typst_to_pdf_with_verse_page_map, install_bible_outline,
    merge_and_deduplicate_canonical_blocks,
};
use crate::pdf_outline_bookmarks::encode_pdf_text_string;
use editorial_core::original_matrix::canonical_66_books_chapter_verse_counts;
use editorial_core::pack::EkpackSeekableContainer;
use editorial_core::usfm::VerseSpan;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const MAX_VERSES_PER_CHUNK: usize = 4500;

fn escape_typst_string_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' | '\n' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

fn canonical_book_order(code: &str) -> u8 {
    canonical_66_books_chapter_verse_counts()
        .into_iter()
        .find(|(_, usfm, _)| usfm.eq_ignore_ascii_case(code))
        .map(|(ord, _, _)| ord)
        .unwrap_or(99)
}

#[derive(Debug, Clone)]
pub struct AssembledEditorialPdf {
    pub pdf_bytes: Vec<u8>,
    pub total_pages: usize,
    pub books_count: usize,
    pub verses_count: usize,
    pub meta: EditorialPdfMeta,
    pub book_order: Vec<String>,
    pub canary_pages: [usize; 4],
}

fn paper_typst_clause(paper: PaperFormat) -> &'static str {
    match paper {
        PaperFormat::IsoA4 => "paper: \"a4\"",
        PaperFormat::UsLetter => "paper: \"us-letter\"",
        PaperFormat::Mobile9x16 => "width: 108mm, height: 192mm",
    }
}

fn typst_font_tuple_for_spec(script: &str, lang_code: &str, verses: &[VerseSpan]) -> String {
    let needs_ipa = matches!(lang_code, "stp" | "aud")
        || verses
            .iter()
            .take(12)
            .any(|v| v.text.contains('ɨ') || v.text.contains('ʼ') || v.text.contains('ʌ'));
    if needs_ipa && script == "Latn" {
        let mut list = vec!["\"Charis SIL\"".to_string(), "\"Gentium Plus\"".to_string(), "\"Noto Sans\"".to_string()];
        for &f in UNIVERSAL_FONT_CHAIN {
            let q = format!("\"{}\"", f);
            if !list.contains(&q) {
                list.push(q);
            }
        }
        format!("({})", list.join(", "))
    } else {
        format_typst_font_tuple(script)
    }
}

fn parse_osis_pairs_to_spans(book_usfm: &str, pairs: &[(String, String)]) -> Vec<VerseSpan> {
    let is_poetry = matches!(
        book_usfm,
        "JOB" | "PSA" | "PRO" | "ECC" | "SNG" | "LAM"
    );
    let mut spans = Vec::with_capacity(pairs.len());
    for (osis, txt) in pairs {
        let clean = txt.trim();
        if clean.is_empty() {
            continue;
        }
        let mut parts = osis.split('.');
        let book = parts.next().unwrap_or(book_usfm).to_ascii_uppercase();
        let chapter = parts.next().and_then(|s| s.parse::<u16>().ok()).unwrap_or(1);
        let v_raw = parts.next().unwrap_or("1");
        let (verse_start, verse_end) = if let Some((a, b)) = v_raw.split_once('-') {
            let s = a.parse::<u16>().unwrap_or(1);
            let e = b.parse::<u16>().unwrap_or(s);
            (s, e)
        } else {
            let s = v_raw.parse::<u16>().unwrap_or(1);
            (s, s)
        };
        spans.push(VerseSpan {
            book_usfm: book,
            chapter,
            verse_start,
            verse_end,
            style: if is_poetry {
                editorial_core::usfm::UsfmParagraphStyle::PoetryIndent1
            } else {
                editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph
            },
            is_poetry,
            section_heading_s1: None,
            text: clean.to_string(),
            footnote_glosses: Vec::new(),
        });
    }
    spans
}

fn render_cover_typst(
    meta: &EditorialPdfMeta,
    layout: FovealScriptLayout,
    paper: PaperFormat,
    font_tuple: &str,
) -> String {
    let dir_str = if layout.is_rtl { "rtl" } else { "ltr" };
    let is_es_locale = matches!(meta.lang_code.as_str(), "es" | "stp");
    let title_esc = escape_typst_plain_text(&meta.autonym);
    let eng_line = if meta.english_name.is_empty()
        || meta.autonym.eq_ignore_ascii_case(&meta.english_name)
    {
        String::new()
    } else {
        format!(
            "#v(4pt)\n#text(size: 13pt, fill: rgb(\"57534e\"))[{}]\n",
            escape_typst_plain_text(&meta.english_name)
        )
    };
    let stats_line = if is_es_locale {
        format!(
            "{} · {} libros · {} versículos",
            meta.scope.label_es(),
            meta.books_count,
            meta.verses_count
        )
    } else {
        format!(
            "{} · {} books · {} verses",
            meta.scope.label_en(),
            meta.books_count,
            meta.verses_count
        )
    };
    let tr_label = if is_es_locale { "Edición" } else { "Edition" };
    let footer_tagline = if is_es_locale {
        "Ekovoz · Edición Abierta gratuita para lectura e impresión local"
    } else {
        "Ekovoz · Free Open Edition for reading and local printing"
    };

    format!(
        "#set text(font: {fonts}, size: 11pt, dir: {dir}, kerning: true, ligatures: true, hyphenate: false)\n\
         #set page({paper}, margin: (top: 28mm, bottom: 24mm, inside: 22mm, outside: 22mm), numbering: none)\n\
         #v(1.2fr)\n\
         #line(length: 42mm, stroke: 2pt + rgb(\"69300c\"))\n\
         #v(14pt)\n\
         #text(size: 24pt, weight: \"bold\", fill: rgb(\"1c1917\"))[{title}]\n\
         {eng_line}\n\
         #v(10pt)\n\
         #text(size: 11.5pt, fill: rgb(\"69300c\"), weight: \"bold\")[{stats}]\n\
         #v(16pt)\n\
         #box(width: 100%, inset: 12pt, stroke: 0.6pt + rgb(\"d6cec2\"), radius: 4pt, fill: rgb(\"faf8f5\"))[\n\
           #text(size: 10pt, fill: rgb(\"292524\"))[*{tr_label}:* {tr_val}\\ \n\
           *ISO 639-3 / Script:* #text(dir: ltr)[{lang} · {script}]\\ \n\
           *SPDX:* #text(dir: ltr)[{spdx}]]\n\
         ]\n\
         #v(2fr)\n\
         #line(length: 100%, stroke: 0.5pt + rgb(\"d6cec2\"))\n\
         #v(6pt)\n\
         #text(size: 9pt, fill: rgb(\"57534e\"))[{footer_tagline}\\ \n\
         #text(dir: ltr)[{portal}]]\n",
        fonts = font_tuple,
        dir = dir_str,
        paper = paper_typst_clause(paper),
        title = title_esc,
        eng_line = eng_line,
        stats = escape_typst_plain_text(&stats_line),
        tr_label = tr_label,
        tr_val = escape_typst_plain_text(&meta.translation_name),
        lang = escape_typst_plain_text(&meta.lang_code),
        script = escape_typst_plain_text(&meta.script_iso15924),
        spdx = escape_typst_plain_text(&meta.spdx_license),
        footer_tagline = footer_tagline,
        portal = escape_typst_plain_text(&meta.canonical_portal_url),
    )
}

fn render_colophon_typst(
    meta: &EditorialPdfMeta,
    layout: FovealScriptLayout,
    paper: PaperFormat,
    font_tuple: &str,
) -> String {
    let dir_str = if layout.is_rtl { "rtl" } else { "ltr" };
    let is_es_locale = matches!(meta.lang_code.as_str(), "es" | "stp");
    let proof_line = if meta.spdx_proof_url.is_empty() {
        String::new()
    } else if is_es_locale {
        format!(
            "Fuente de derechos: #text(dir: ltr)[{}]\\ \n",
            escape_typst_plain_text(&meta.spdx_proof_url)
        )
    } else {
        format!(
            "Rights source: #text(dir: ltr)[{}]\\ \n",
            escape_typst_plain_text(&meta.spdx_proof_url)
        )
    };
    if is_es_locale {
        format!(
            "#set text(font: {fonts}, size: 9.5pt, dir: {dir}, kerning: true, ligatures: true, hyphenate: false)\n\
             #set par(leading: 0.55em, spacing: 0.7em)\n\
             #set page({paper}, margin: (top: 22mm, bottom: 22mm, inside: 20mm, outside: 14mm), numbering: none)\n\
             #v(1fr)\n\
             #line(length: 100%, stroke: 0.75pt + rgb(\"69300c\"))\n\
             #v(8pt)\n\
             #text(size: 12pt, weight: \"bold\", fill: rgb(\"1c1917\"))[Colofón editorial · Atribución y Licencia Abierta]\n\
             #v(8pt)\n\
             Obra: *{autonym}* (#text(dir: ltr)[{lang} · {script}])\\ \n\
             Alcance: {scope_es} ({books} libros · {verses} versículos)\\ \n\
             Traducción: {tr}\\ \n\
             Licencia: *#text(dir: ltr)[{spdx}]* — #text(dir: ltr)[{spdx_url}]\\ \n\
             {proof}\
             Portal web e impresión modular por tandas: #text(dir: ltr)[{portal}]\\ \n\
             #v(6pt)\n\
             #text(size: 8.5pt, fill: rgb(\"57534e\"))[Compilación tipográfica determinista Ekovoz (geométrica legible en A4/Carta sin marcas técnicas ni rastreadores).]\n",
            fonts = font_tuple,
            dir = dir_str,
            paper = paper_typst_clause(paper),
            autonym = escape_typst_plain_text(&meta.autonym),
            lang = escape_typst_plain_text(&meta.lang_code),
            script = escape_typst_plain_text(&meta.script_iso15924),
            scope_es = escape_typst_plain_text(meta.scope.label_es()),
            books = meta.books_count,
            verses = meta.verses_count,
            tr = escape_typst_plain_text(&meta.translation_name),
            spdx = escape_typst_plain_text(&meta.spdx_license),
            spdx_url = escape_typst_plain_text(&meta.spdx_license_url()),
            proof = proof_line,
            portal = escape_typst_plain_text(&meta.canonical_portal_url),
        )
    } else {
        format!(
            "#set text(font: {fonts}, size: 9.5pt, dir: {dir}, kerning: true, ligatures: true, hyphenate: false)\n\
             #set par(leading: 0.55em, spacing: 0.7em)\n\
             #set page({paper}, margin: (top: 22mm, bottom: 22mm, inside: 20mm, outside: 14mm), numbering: none)\n\
             #v(1fr)\n\
             #line(length: 100%, stroke: 0.75pt + rgb(\"69300c\"))\n\
             #v(8pt)\n\
             #text(size: 12pt, weight: \"bold\", fill: rgb(\"1c1917\"))[Editorial Colophon · Attribution & Open License]\n\
             #v(8pt)\n\
             Language: *{autonym}* (#text(dir: ltr)[{lang} · {script}])\\ \n\
             Scope: {scope_en} ({books} books · {verses} verses)\\ \n\
             Source text: {tr}\\ \n\
             License: *#text(dir: ltr)[{spdx}]* — #text(dir: ltr)[{spdx_url}]\\ \n\
             {proof}\
             Web portal & modular print batches: #text(dir: ltr)[{portal}]\\ \n\
             #v(6pt)\n\
             #text(size: 8.5pt, fill: rgb(\"57534e\"))[Deterministic Ekovoz typographic compilation (legible A4/Letter geometry, zero internal tracking marks).]\n",
            fonts = font_tuple,
            dir = dir_str,
            paper = paper_typst_clause(paper),
            autonym = escape_typst_plain_text(&meta.autonym),
            lang = escape_typst_plain_text(&meta.lang_code),
            script = escape_typst_plain_text(&meta.script_iso15924),
            scope_en = escape_typst_plain_text(meta.scope.label_en()),
            books = meta.books_count,
            verses = meta.verses_count,
            tr = escape_typst_plain_text(&meta.translation_name),
            spdx = escape_typst_plain_text(&meta.spdx_license),
            spdx_url = escape_typst_plain_text(&meta.spdx_license_url()),
            proof = proof_line,
            portal = escape_typst_plain_text(&meta.canonical_portal_url),
        )
    }
}

fn render_books_chunk_typst(
    meta: &EditorialPdfMeta,
    layout: FovealScriptLayout,
    paper: PaperFormat,
    font_tuple: &str,
    start_page_1based: u32,
    chunk_books: &[(&str, &str, &[VerseSpan])],
) -> String {
    let dir_str = if layout.is_rtl { "rtl" } else { "ltr" };
    let header_align = if layout.is_rtl { "left" } else { "right" };
    let leading_em = (layout.leading_ratio - 0.85).clamp(0.45, 0.85);
    let spacing_em = (leading_em + 0.08).min(0.95);
    let tracking_clause = if matches!(
        meta.script_iso15924.as_str(),
        "Arab" | "Aran" | "Syrc" | "Hebr"
    ) {
        ", tracking: 0pt"
    } else {
        ""
    };
    let margin_spec = format!(
        "(inside: {:.1}mm, outside: {:.1}mm, top: {:.0}mm, bottom: {:.0}mm)",
        layout.spine_mm, layout.outer_mm, layout.top_bottom_mm, layout.top_bottom_mm
    );
    let cols_clause = if layout.columns > 1 {
        format!(", columns: {}", layout.columns)
    } else {
        String::new()
    };
    let gutter_pt = (layout.gutter_mm * 72.0 / 25.4).max(11.0);
    let footer_autonym = escape_typst_plain_text(&meta.autonym);
    let footer_spdx = escape_typst_plain_text(&meta.spdx_license);
    let footer_portal = escape_typst_plain_text(&meta.canonical_portal_url);

    let pg_off = start_page_1based.saturating_sub(1);
    let linebreaks_mode = if matches!(
        meta.script_iso15924.as_str(),
        "Mymr" | "Thai" | "Laoo" | "Khmr" | "Tibt" | "Hans" | "Hant" | "Jpan" | "Kore" | "Hang"
    ) {
        "simple"
    } else {
        "optimized"
    };
    let justify_flag = if matches!(
        meta.script_iso15924.as_str(),
        "Mymr" | "Thai" | "Laoo" | "Khmr" | "Tibt"
    ) {
        "false"
    } else {
        "true"
    };
    let total_spans: usize = chunk_books.iter().map(|(_, _, s)| s.len()).sum();
    let mut typ = String::with_capacity(total_spans * 104 + 2048);
    typ.push_str(&format!(
        "#set text(font: {fonts}, size: {sz:.1}pt, dir: {dir}, kerning: true, ligatures: true, hyphenate: false{trk})\n\
         #set par(justify: {just}, linebreaks: \"{lb}\", leading: {lead:.2}em, spacing: {sp:.2}em)\n\
         #set page({paper}, margin: {margin}{cols_c}, header: [#align({halign})[#text(size: 7.5pt, fill: rgb(\"57534e\"))[#context {{ let m = query(<eko-v>).filter(el => el.location().page() == here().page()); let pg = counter(page).get().first() + {pg_off}; if m.len() > 0 {{ let f = m.first().value; let l = m.last().value; [#(f.book) · #text(dir: ltr)[#(f.ch):#(f.v)–#(l.ch):#(l.v)] · #pg] }} else {{ [#pg] }} }}]]#v(2pt)#line(length: 100%, stroke: 0.35pt + rgb(\"d6cec2\"))], footer: [#line(length: 100%, stroke: 0.35pt + rgb(\"d6cec2\"))#v(2pt)#text(size: 7pt, fill: rgb(\"57534e\"))[{f_auto} · #text(dir: ltr)[{f_spdx}] · #text(dir: ltr)[{f_port}]]])\n",
        fonts = font_tuple,
        sz = layout.font_pt,
        dir = dir_str,
        trk = tracking_clause,
        just = justify_flag,
        lb = linebreaks_mode,
        lead = leading_em,
        sp = spacing_em,
        paper = paper_typst_clause(paper),
        margin = margin_spec,
        cols_c = cols_clause,
        halign = header_align,
        f_auto = footer_autonym,
        f_spdx = footer_spdx,
        f_port = footer_portal,
        pg_off = pg_off,
    ));
    if layout.columns > 1 {
        typ.push_str(&format!("#set columns(gutter: {:.1}pt)\n", gutter_pt));
    }

    for (book_idx, &(_code, book_title, spans)) in chunk_books.iter().enumerate() {
        if book_idx > 0 {
            typ.push_str("\n#pagebreak(weak: true)\n");
        }
        let header_title = escape_typst_plain_text(book_title);
        let book_lit = escape_typst_string_literal(book_title);

        typ.push_str(&format!(
            "#v(4pt)\n#text(size: {:.1}pt, weight: \"bold\", fill: rgb(\"69300c\"))[{}]\n#v(4pt)\n#line(length: 28mm, stroke: 1pt + rgb(\"69300c\"))\n#v(6pt)\n",
            (layout.font_pt + 4.5).min(16.0),
            header_title
        ));

        let mut last_ch: u16 = 0;
        for (idx, sp) in spans.iter().enumerate() {
            if let Some(ordinal) = canonical_verse_ordinal(&sp.book_usfm, sp.chapter, sp.verse_start) {
                typ.push_str(&format!("#metadata(none)<ekv-{}>", ordinal));
            }
            let verse_label = if sp.verse_start == sp.verse_end {
                sp.verse_start.to_string()
            } else {
                format!("{}-{}", sp.verse_start, sp.verse_end)
            };
            if sp.chapter != last_ch {
                if idx > 0 {
                    typ.push_str("\n#v(4pt)\n");
                }
                last_ch = sp.chapter;
                typ.push_str(&format!(
                    "#text(size: {:.1}pt, weight: \"bold\", fill: rgb(\"69300c\"))[{}] ",
                    (layout.font_pt + 2.2).min(13.5),
                    sp.chapter
                ));
            } else if sp.is_poetry {
                typ.push_str("\\\n#h(0.8em)");
            } else {
                typ.push_str(" #h(0.16em, weak: true)");
            }
            typ.push_str(&format!(
                "#metadata((book: \"{}\", ch: {}, v: {}))<eko-v>#super[#text(size: 6.5pt, weight: \"bold\", fill: rgb(\"69300c\"))[{}]] {}",
                book_lit,
                sp.chapter,
                sp.verse_start,
                verse_label,
                escape_typst_plain_text(&sp.text)
            ));
            if sp.is_poetry {
                typ.push('\n');
            }
        }
        typ.push('\n');
    }
    typ
}

fn inject_pdf_info_dictionary(
    pdf_bytes: &[u8],
    meta: &EditorialPdfMeta,
) -> Result<Vec<u8>, String> {
    use lopdf::{Dictionary, Object, StringFormat};
    let mut doc = lopdf::Document::load_mem(pdf_bytes)
        .map_err(|e| format!("Failed loading PDF for /Info injection: {e}"))?;
    let mut info = Dictionary::new();
    info.set(
        "Title",
        Object::String(encode_pdf_text_string(&meta.pdf_title()), StringFormat::Literal),
    );
    info.set(
        "Author",
        Object::String(b"Ekovoz Open Bible Initiative".to_vec(), StringFormat::Literal),
    );
    info.set(
        "Subject",
        Object::String(encode_pdf_text_string(&meta.pdf_subject()), StringFormat::Literal),
    );
    info.set(
        "Keywords",
        Object::String(encode_pdf_text_string(&meta.pdf_keywords()), StringFormat::Literal),
    );
    info.set(
        "Creator",
        Object::String(b"Ekovoz Editorial Typeset (Typst 0.15.1)".to_vec(), StringFormat::Literal),
    );
    let info_id = doc.add_object(Object::Dictionary(info));
    doc.trailer.set("Info", Object::Reference(info_id));
    let mut out = Vec::with_capacity(pdf_bytes.len() + 512);
    doc.save_to(&mut out)
        .map_err(|e| format!("Failed saving PDF with /Info: {e}"))?;
    Ok(out)
}

/// Ensambla un PDF editorial completo y autónomo directamente desde `packs/<lang>.ekpack`,
/// soportando dinámicamente `66` libros, `27` (NT) o porciones (`< 27`).
pub fn assemble_editorial_pdf_from_ekpack(
    workspace_root: &Path,
    lang_code: &str,
    paper: PaperFormat,
    large_print: bool,
) -> Result<AssembledEditorialPdf, String> {
    let pack_path = workspace_root
        .join("packs")
        .join(format!("{}.ekpack", lang_code.trim()));
    let pack_bytes = fs::read(&pack_path)
        .map_err(|e| format!("Error leyendo {}: {e}", pack_path.display()))?;
    let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&pack_bytes)?;

    let mut books_sorted = hdr.books.clone();
    books_sorted.sort_by_key(|b| canonical_book_order(&b.usfm_id));

    let mut decoded_books: Vec<(String, Vec<VerseSpan>)> = Vec::with_capacity(books_sorted.len());
    let mut total_verses = 0usize;
    let mut all_sample_spans: Vec<VerseSpan> = Vec::new();
    for entry in &books_sorted {
        let start = entry.frame_byte_offset as usize;
        let end = start.saturating_add(entry.frame_byte_len as usize);
        if end > pack_bytes.len() {
            return Err(format!(
                "Rango inválido para libro {} en {}",
                entry.usfm_id,
                pack_path.display()
            ));
        }
        let pairs = EkpackSeekableContainer::decode_single_book_from_range(
            &hdr,
            preamble.codec_id,
            &entry.usfm_id,
            &pack_bytes[start..end],
        )?;
        let spans = parse_osis_pairs_to_spans(&entry.usfm_id, &pairs);
        if !spans.is_empty() {
            total_verses += spans.len();
            if all_sample_spans.len() < 16 {
                all_sample_spans.extend(spans.iter().take(4).cloned());
            }
            decoded_books.push((entry.usfm_id.to_ascii_uppercase(), spans));
        }
    }

    if decoded_books.is_empty() {
        return Err(format!("Paquete {} sin versículos decodificables", lang_code));
    }

    let meta = EditorialPdfMeta::from_workspace_manifests(
        workspace_root,
        lang_code,
        decoded_books.len(),
        total_verses,
    );
    let layout =
        FovealScriptLayout::for_script(&meta.script_iso15924, &meta.lang_code, large_print);
    let font_tuple = typst_font_tuple_for_spec(&meta.script_iso15924, &meta.lang_code, &all_sample_spans);
    let json_titles = load_book_title_map_for_lang(workspace_root, &meta.lang_code);

    let mut chunks: Vec<Vec<(String, String, &[VerseSpan])>> = Vec::new();
    let mut current_chunk: Vec<(String, String, &[VerseSpan])> = Vec::new();
    let mut current_verses: usize = 0;
    let mut book_order: Vec<String> = Vec::with_capacity(decoded_books.len());
    for (code, spans) in &decoded_books {
        book_order.push(code.clone());
        let title = json_titles
            .get(code)
            .cloned()
            .unwrap_or_else(|| resolve_book_title_3_tier(workspace_root, &meta.lang_code, code));
        if !current_chunk.is_empty() && current_verses + spans.len() > MAX_VERSES_PER_CHUNK {
            chunks.push(std::mem::take(&mut current_chunk));
            current_verses = 0;
        }
        current_verses += spans.len();
        current_chunk.push((code.clone(), title, spans.as_slice()));
    }
    if !current_chunk.is_empty() {
        chunks.push(current_chunk);
    }

    let mut pdf_chunks: Vec<Vec<u8>> = Vec::with_capacity(chunks.len() + 2);
    let cover_src = render_cover_typst(&meta, layout, paper, &font_tuple);
    let (cover_pdf, cover_pages) = compile_typst_to_pdf_with_single_pass_metrics(&cover_src)
        .map_err(|e| format!("[cover {lang_code}] {e}\n---TYPST---\n{cover_src}"))?;
    pdf_chunks.push(cover_pdf);

    let mut cumulative_page = cover_pages as u32 + 1;
    let mut book_start_pages: BTreeMap<String, u32> = BTreeMap::new();
    let mut global_verse_pages: Vec<(u32, u32)> = Vec::new();
    let mut psalms_page_hint: Option<usize> = None;

    for (chunk_idx, chunk) in chunks.iter().enumerate() {
        let chunk_refs: Vec<(&str, &str, &[VerseSpan])> = chunk
            .iter()
            .map(|(c, t, s)| (c.as_str(), t.as_str(), *s))
            .collect();
        let typ_src = render_books_chunk_typst(
            &meta,
            layout,
            paper,
            &font_tuple,
            cumulative_page,
            &chunk_refs,
        );
        let (blk_pdf, blk_pages, blk_verse_pages) =
            compile_typst_to_pdf_with_verse_page_map(&typ_src)
                .map_err(|e| format!("[chunk {chunk_idx} {lang_code}] {e}"))?;
        let mut local_map: std::collections::HashMap<u32, u32> =
            std::collections::HashMap::with_capacity(blk_verse_pages.len());
        for (ord, local_p) in blk_verse_pages {
            local_map.entry(ord).or_insert(local_p);
            global_verse_pages.push((ord, cumulative_page + local_p.saturating_sub(1)));
        }
        let mut last_book_page = cumulative_page;
        for (code, _, spans) in chunk {
            let first_global = spans
                .iter()
                .filter_map(|sp| canonical_verse_ordinal(code, sp.chapter, sp.verse_start))
                .find_map(|ord| local_map.get(&ord).copied())
                .map(|lp| cumulative_page + lp.saturating_sub(1))
                .unwrap_or(last_book_page)
                .max(last_book_page);
            book_start_pages.insert(code.clone(), first_global);
            if code == "PSA" || (psalms_page_hint.is_none() && code == "JHN") {
                psalms_page_hint = Some(first_global as usize);
            }
            last_book_page = first_global;
        }
        cumulative_page += (blk_pages as u32).max(1);
        pdf_chunks.push(blk_pdf);
    }

    let colophon_src = render_colophon_typst(&meta, layout, paper, &font_tuple);
    let (colophon_pdf, colophon_pages) =
        compile_typst_to_pdf_with_single_pass_metrics(&colophon_src)
            .map_err(|e| format!("[colophon {lang_code}] {e}\n---TYPST---\n{colophon_src}"))?;
    let _total_est_pages = (cumulative_page as usize - 1) + colophon_pages;
    pdf_chunks.push(colophon_pdf);

    let (merged_raw, _) = merge_and_deduplicate_canonical_blocks(&pdf_chunks)?;

    let mut verse_page_map: BTreeMap<u32, u32> = BTreeMap::new();
    for (ord, p) in global_verse_pages {
        verse_page_map.entry(ord).or_insert(p);
    }

    let mut outline_entries: Vec<BibleOutlineEntry> = Vec::new();
    let ot_books: Vec<&(String, Vec<VerseSpan>)> = decoded_books
        .iter()
        .filter(|(c, _)| canonical_book_order(c) <= 39)
        .collect();
    let nt_books: Vec<&(String, Vec<VerseSpan>)> = decoded_books
        .iter()
        .filter(|(c, _)| canonical_book_order(c) > 39 && canonical_book_order(c) <= 66)
        .collect();
    let other_books: Vec<&(String, Vec<VerseSpan>)> = decoded_books
        .iter()
        .filter(|(c, _)| canonical_book_order(c) > 66)
        .collect();

    let groups: Vec<(&str, &[&(String, Vec<VerseSpan>)])> = [
        ("Antiguo Testamento · Old Testament", ot_books.as_slice()),
        ("Nuevo Testamento · New Testament", nt_books.as_slice()),
        ("Escrituras · Scriptures", other_books.as_slice()),
    ]
    .into_iter()
    .filter(|(_, g)| !g.is_empty())
    .collect();

    for (group_title, group_books) in groups {
        let first_code = &group_books[0].0;
        let grp_page = *book_start_pages.get(first_code).unwrap_or(&2);
        outline_entries.push(BibleOutlineEntry {
            level: 1,
            title: group_title.to_string(),
            page: grp_page,
        });
        for (code, spans) in group_books {
            let b_title = json_titles
                .get(code.as_str())
                .cloned()
                .unwrap_or_else(|| resolve_book_title_3_tier(workspace_root, &meta.lang_code, code));
            let b_page = *book_start_pages.get(code.as_str()).unwrap_or(&grp_page);
            outline_entries.push(BibleOutlineEntry {
                level: 2,
                title: b_title,
                page: b_page,
            });
            let mut chapters_seen = std::collections::BTreeSet::new();
            for sp in spans {
                if chapters_seen.insert(sp.chapter) {
                    let ch_page = canonical_verse_ordinal(code, sp.chapter, sp.verse_start)
                        .and_then(|o| verse_page_map.get(&o).copied())
                        .unwrap_or(b_page);
                    outline_entries.push(BibleOutlineEntry {
                        level: 3,
                        title: sp.chapter.to_string(),
                        page: ch_page,
                    });
                }
            }
        }
    }

    let with_outline = if outline_entries.is_empty() {
        merged_raw
    } else {
        install_bible_outline(&merged_raw, &outline_entries)?
    };
    let final_pdf = inject_pdf_info_dictionary(&with_outline, &meta)?;
    let final_doc = lopdf::Document::load_mem(&final_pdf)
        .map_err(|e| format!("Failed verifying assembled editorial PDF: {e}"))?;
    let total_pages = final_doc.get_pages().len();
    let p1 = 1usize;
    let p2 = 2usize.min(total_pages.max(1));
    let p_mid = psalms_page_hint
        .unwrap_or_else(|| (total_pages / 2).max(p2))
        .min(total_pages.max(1));
    let p_last = total_pages.max(1);

    Ok(AssembledEditorialPdf {
        pdf_bytes: final_pdf,
        total_pages,
        books_count: decoded_books.len(),
        verses_count: total_verses,
        meta,
        book_order,
        canary_pages: [p1, p2, p_mid, p_last],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editorial_pdf_spec::CorpusScope;
    use editorial_core::language::resolve_workspace_root;

    #[test]
    fn test_d3_d7_d8_render_cover_colophon_and_book_contain_zero_internal_jargon() {
        let root = resolve_workspace_root();
        let meta = EditorialPdfMeta::from_workspace_manifests(&root, "es", 27, 7957);
        assert_eq!(meta.scope, CorpusScope::NewTestament);
        let layout = FovealScriptLayout::for_script("Latn", "es", false);
        let cover = render_cover_typst(&meta, layout, PaperFormat::IsoA4, "(\"EB Garamond\")");
        let colophon = render_colophon_typst(&meta, layout, PaperFormat::IsoA4, "(\"EB Garamond\")");
        assert!(!cover.contains("BLK-") && !cover.contains("DIRECT-"));
        assert!(!colophon.contains("BLK-") && !colophon.contains("DIRECT-"));
        assert!(cover.contains("Nuevo Testamento"));
        assert!(colophon.contains(&meta.spdx_license));
        compile_typst_to_pdf_with_single_pass_metrics(&cover).expect("cover Typst must compile");
        compile_typst_to_pdf_with_single_pass_metrics(&colophon).expect("colophon Typst must compile");
        let sample_spans = vec![VerseSpan {
            book_usfm: "GEN".to_string(),
            chapter: 1,
            verse_start: 1,
            verse_end: 1,
            style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: "En el principio creó Dios los cielos y la tierra.".to_string(),
            footnote_glosses: Vec::new(),
        }];
        let book = render_books_chunk_typst(
            &meta,
            layout,
            PaperFormat::IsoA4,
            "(\"EB Garamond\")",
            2,
            &[("GEN", "Génesis", &sample_spans)],
        );
        assert!(book.contains("counter(page).get().first() + 1"));
        compile_typst_to_pdf_with_verse_page_map(&book).expect("book Typst must compile");

        let meta_ar = EditorialPdfMeta::from_workspace_manifests(&root, "ar", 66, 31102);
        let layout_ar = FovealScriptLayout::for_script("Arab", "ar", false);
        let cover_ar =
            render_cover_typst(&meta_ar, layout_ar, PaperFormat::IsoA4, "(\"Noto Naskh Arabic\")");
        let colophon_ar = render_colophon_typst(
            &meta_ar,
            layout_ar,
            PaperFormat::IsoA4,
            "(\"Noto Naskh Arabic\")",
        );
        assert!(!cover_ar.contains("Edición Abierta"));
        assert!(cover_ar.contains("#text(dir: ltr)["));
        assert!(colophon_ar.contains("Editorial Colophon"));
        let book_ar = render_books_chunk_typst(
            &meta_ar,
            layout_ar,
            PaperFormat::IsoA4,
            "(\"Noto Naskh Arabic\")",
            2,
            &[("GEN", "التكوين", &sample_spans)],
        );
        assert!(book_ar.contains("#text(dir: ltr)["));

        let meta_mya = EditorialPdfMeta::from_workspace_manifests(&root, "mya", 66, 31102);
        let layout_mya = FovealScriptLayout::for_script("Mymr", "mya", false);
        let mya_spans = vec![VerseSpan {
            book_usfm: "GEN".to_string(),
            chapter: 1,
            verse_start: 1,
            verse_end: 1,
            style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: "အစအဦး၌ ဘုရားသခင်သည် ကောင်းကင်နှင့်မြေကြီးကို ဖန်ဆင်းတော်မူ၏။".to_string(),
            footnote_glosses: Vec::new(),
        }];
        let mya_fonts = format_typst_font_tuple("Mymr");
        assert!(mya_fonts.contains("Noto Sans Myanmar"));
        let book_mya = render_books_chunk_typst(
            &meta_mya,
            layout_mya,
            PaperFormat::IsoA4,
            &mya_fonts,
            2,
            &[("GEN", "ကမ္ဘာဦးကျမ်း", &mya_spans)],
        );
        assert!(book_mya.contains("linebreaks: \"simple\""));
        assert!(book_mya.contains("justify: false"));
        compile_typst_to_pdf_with_verse_page_map(&book_mya).expect("Myanmar chunk Typst must compile");
    }
}
