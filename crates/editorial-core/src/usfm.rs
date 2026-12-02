//! Analizador USFM 3.0 Determinista en Una Sola Pasada (`SLICE-EKO-V2H-07`, `D1-V2H / 1B+`).
//!
//! Soporta marcadores de estructura (`\id`, `\c`, `\s1`, `\p`, `\m`, `\q1..4`, `\b`, `\d`),
//! rangos de versículos (`\v 16` y `\v 16-17`), extracción de notas (`\f ... \f*`, `\fe ... \fe*`),
//! poda de referencias cruzadas/figuras/milestones (`\x ... \x*`, `\fig ... \fig*`, `\zaln-s ...\*`),
//! desenvolvimiento léxico con poda de cola de atributos (`\w s|attr\w* -> s`, `\rb s|g\rb* -> s`)
//! y fusión limpia de sobrescritos `\d` en `v.1` sin emitir filas duplicadas `verse_start = 0`.

use serde::{Deserialize, Serialize};

/// Estilo de párrafo o línea poética en USFM 3.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UsfmParagraphStyle {
    NarrativeParagraph,
    PoetryIndent1,
    PoetryIndent2,
    SectionHeading1,
    DescriptiveTitle,
    SelahOrRefrain,
    BlankBreak,
}

/// Rango de versículo canónico (`VerseSpan`), capaz de representar un versículo individual (`16..=16`)
/// o un rango combinado (`16..=17` como en `stp` Mateo 1:16-17 antes o después de su partición léxica).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerseSpan {
    pub book_usfm: String,
    pub chapter: u16,
    pub verse_start: u16,
    pub verse_end: u16,
    pub style: UsfmParagraphStyle,
    pub is_poetry: bool,
    pub section_heading_s1: Option<String>,
    pub text: String,
    pub footnote_glosses: Vec<String>,
}

impl VerseSpan {
    /// Identificador canónico OSIS (`MAT.1.16` o `MAT.1.16-17`).
    pub fn osis_id(&self) -> String {
        if self.verse_start == self.verse_end {
            format!("{}.{}.{}", self.book_usfm, self.chapter, self.verse_start)
        } else {
            format!(
                "{}.{}.{}-{}",
                self.book_usfm, self.chapter, self.verse_start, self.verse_end
            )
        }
    }

    /// Cantidad de versículos canónicos cubiertos por este span (`1` para simple, `>1` para rango).
    pub fn covered_count(&self) -> usize {
        if self.verse_end >= self.verse_start {
            (self.verse_end - self.verse_start + 1) as usize
        } else {
            1
        }
    }
}

fn is_ignored_header_or_meta_line(tag: &str) -> bool {
    matches!(
        tag,
        "ide"
            | "usfm"
            | "sts"
            | "rem"
            | "h"
            | "h1"
            | "h2"
            | "h3"
            | "toc1"
            | "toc2"
            | "toc3"
            | "toca1"
            | "toca2"
            | "toca3"
            | "mt"
            | "mt1"
            | "mt2"
            | "mt3"
            | "mt4"
            | "mte"
            | "mte1"
            | "mte2"
            | "ms"
            | "ms1"
            | "ms2"
            | "ms3"
            | "mr"
            | "s"
            | "s2"
            | "s3"
            | "s4"
            | "sr"
            | "r"
            | "sp"
            | "cl"
            | "cp"
            | "cd"
            | "qa"
            | "imt"
            | "imt1"
            | "imt2"
            | "is"
            | "is1"
            | "is2"
            | "ip"
            | "ipi"
            | "im"
            | "imi"
            | "ipq"
            | "imq"
            | "ipr"
            | "iq"
            | "iq1"
            | "iq2"
            | "ib"
            | "ili"
            | "ili1"
            | "ili2"
            | "iot"
            | "io"
            | "io1"
            | "io2"
            | "io3"
            | "ie"
    )
}

fn classify_paragraph_marker(tag: &str) -> Option<(UsfmParagraphStyle, bool)> {
    match tag {
        "p" | "m" | "mi" | "nb" | "pc" | "pr" | "pm" | "pmo" | "pmc" | "pmr" | "cls" | "pi"
        | "pi1" | "pi2" | "pi3" | "li" | "li1" | "li2" | "li3" | "li4" | "lf" | "lim" | "lim1" => {
            Some((UsfmParagraphStyle::NarrativeParagraph, false))
        }
        "q" | "q1" | "qm" | "qm1" | "qr" | "qc" | "qd" => {
            Some((UsfmParagraphStyle::PoetryIndent1, true))
        }
        "q2" | "q3" | "q4" | "qm2" | "qm3" => Some((UsfmParagraphStyle::PoetryIndent2, true)),
        "b" => Some((UsfmParagraphStyle::BlankBreak, false)),
        _ => None,
    }
}

/// Parsea un documento USFM 3.0 completo en una secuencia ordenada de `VerseSpan` libre de barras `\`.
fn find_unclosed_note_or_xref_close_tag(s: &str) -> Option<&'static str> {
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    while i < len {
        if bytes[i] != b'\\' {
            i += 1;
            continue;
        }
        if i + 1 >= len {
            break;
        }
        let mut j = i + 1;
        if j < len && bytes[j] == b'+' {
            j += 1;
        }
        let name_start = j;
        while j < len && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-') {
            j += 1;
        }
        let base_tag = &s[name_start..j];
        let close_tag = match base_tag {
            "f" => Some("\\f*"),
            "fe" => Some("\\fe*"),
            "ef" => Some("\\ef*"),
            "x" => Some("\\x*"),
            "ex" => Some("\\ex*"),
            _ => None,
        };
        if let Some(ct) = close_tag
            && (j == len || bytes[j].is_ascii_whitespace())
        {
            let body_start = if j < len { j + 1 } else { j };
            if let Some((_, rel_after)) = find_closing_marker(&s[body_start..], ct) {
                i = body_start + rel_after;
                continue;
            }
            return Some(ct);
        }
        i = j.max(i + 1);
    }
    None
}

fn is_structural_break_line(trimmed: &str) -> bool {
    trimmed.starts_with("\\id ")
        || trimmed.starts_with("\\c ")
        || trimmed.starts_with("\\v ")
        || trimmed.starts_with("\\s1 ")
        || trimmed == "\\s1"
}

fn fold_multiline_usfm_inline_spans(raw_usfm: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut acc = String::new();
    let mut has_open_span = false;

    for raw_line in raw_usfm.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if has_open_span {
            if is_structural_break_line(trimmed) {
                out.push(std::mem::take(&mut acc));
                has_open_span = false;
            } else {
                acc.push(' ');
                acc.push_str(trimmed);
                has_open_span = find_unclosed_note_or_xref_close_tag(&acc).is_some();
                if !has_open_span {
                    out.push(std::mem::take(&mut acc));
                }
                continue;
            }
        }
        if find_unclosed_note_or_xref_close_tag(trimmed).is_some() {
            acc = trimmed.to_string();
            has_open_span = true;
        } else {
            out.push(trimmed.to_string());
        }
    }
    if has_open_span && !acc.is_empty() {
        out.push(acc);
    }
    out
}

pub fn parse_usfm_document(raw_usfm: &str) -> Result<Vec<VerseSpan>, String> {
    let mut book_usfm = String::from("GEN");
    let mut current_chapter: u16 = 1;
    let mut current_style = UsfmParagraphStyle::NarrativeParagraph;
    let mut pending_heading: Option<String> = None;
    let mut pending_psalm_title_d: Option<String> = None;
    let mut spans: Vec<VerseSpan> = Vec::new();
    let logical_lines = fold_multiline_usfm_inline_spans(raw_usfm);

    for line_owned in &logical_lines {
        let line = line_owned.as_str();

        if let Some(rest) = line.strip_prefix("\\id ") {
            if let Some(code) = rest.split_whitespace().next() {
                book_usfm = code.trim().to_ascii_uppercase();
            }
            pending_heading = None;
            pending_psalm_title_d = None;
            continue;
        }

        if let Some(rest) = line.strip_prefix("\\c ") {
            if let Some(ch_tok) = rest.split_whitespace().next() {
                let digits: String = ch_tok.chars().take_while(|c| c.is_ascii_digit()).collect();
                if !digits.is_empty() {
                    current_chapter = digits
                        .parse::<u16>()
                        .map_err(|e| format!("Invalid chapter number '{}': {}", ch_tok, e))?;
                }
            }
            pending_heading = None;
            pending_psalm_title_d = None;
            continue;
        }

        if let Some(rest) = line.strip_prefix("\\s1")
            && (rest.is_empty() || rest.starts_with(char::is_whitespace)) {
                let (clean_h, _) = extract_usfm_footnotes(rest.trim());
                if !clean_h.is_empty() {
                    pending_heading = Some(clean_h);
                }
                continue;
            }

        if let Some(rest) = line.strip_prefix("\\d")
            && (rest.is_empty() || rest.starts_with(char::is_whitespace)) {
                let (clean_d, _) = extract_usfm_footnotes(rest.trim());
                if !clean_d.is_empty() {
                    match &mut pending_psalm_title_d {
                        Some(existing) => {
                            existing.push(' ');
                            existing.push_str(&clean_d);
                        }
                        None => pending_psalm_title_d = Some(clean_d),
                    }
                }
                continue;
            }

        if line.starts_with("\\v ") {
            parse_verse_segments_in_text(
                line,
                &book_usfm,
                current_chapter,
                current_style,
                &mut pending_heading,
                &mut pending_psalm_title_d,
                &mut spans,
            )?;
            continue;
        }

        if let Some(after_slash) = line.strip_prefix('\\') {
            let tag_end = after_slash
                .find(|c: char| c.is_whitespace() || c == '\\' || c == '*')
                .unwrap_or(after_slash.len());
            let tag = &after_slash[..tag_end];

            if is_ignored_header_or_meta_line(tag) {
                continue;
            }

            if let Some((para_style, is_poetic_cont)) = classify_paragraph_marker(tag) {
                if para_style != UsfmParagraphStyle::BlankBreak {
                    current_style = para_style;
                }
                let rest = after_slash[tag_end..].trim();
                if rest.is_empty() {
                    continue;
                }
                if rest.starts_with("\\v ") {
                    parse_verse_segments_in_text(
                        rest,
                        &book_usfm,
                        current_chapter,
                        current_style,
                        &mut pending_heading,
                        &mut pending_psalm_title_d,
                        &mut spans,
                    )?;
                } else {
                    append_continuation_fragment(
                        rest,
                        &book_usfm,
                        current_chapter,
                        is_poetic_cont,
                        &mut pending_psalm_title_d,
                        &mut spans,
                    )?;
                }
                continue;
            }
        }

        // Línea de continuación con marcadores inline (ej. `\w ...` al inicio de línea) o texto puro
        append_continuation_fragment(
            line,
            &book_usfm,
            current_chapter,
            matches!(
                current_style,
                UsfmParagraphStyle::PoetryIndent1 | UsfmParagraphStyle::PoetryIndent2
            ),
            &mut pending_psalm_title_d,
            &mut spans,
        )?;
    }

    // Si un capítulo tenía únicamente `\d` sin `\v` (caso patológico), materializar como v.1
    if let Some(orphan_d) = pending_psalm_title_d.take()
        && !orphan_d.is_empty()
    {
        spans.push(VerseSpan {
            book_usfm,
            chapter: current_chapter,
            verse_start: 1,
            verse_end: 1,
            style: UsfmParagraphStyle::DescriptiveTitle,
            is_poetry: true,
            section_heading_s1: pending_heading.take(),
            text: orphan_d,
            footnote_glosses: Vec::new(),
        });
    }

    Ok(spans)
}

fn find_inline_verse_split_positions(s: &str) -> Vec<usize> {
    let bytes = s.as_bytes();
    let mut positions = Vec::new();
    let mut i = 0usize;
    let mut in_note_or_xref = false;
    while i + 3 < bytes.len() {
        if bytes[i] == b'\\' {
            let rem = &s[i + 1..];
            if rem.starts_with("f ")
                || rem.starts_with("fe ")
                || rem.starts_with("x ")
                || rem.starts_with("ex ")
            {
                in_note_or_xref = true;
            } else if rem.starts_with("f*")
                || rem.starts_with("fe*")
                || rem.starts_with("x*")
                || rem.starts_with("ex*")
            {
                in_note_or_xref = false;
            } else if !in_note_or_xref && rem.starts_with("v ") {
                let after_v = rem[2..].trim_start();
                if after_v
                    .as_bytes()
                    .first()
                    .is_some_and(|b| b.is_ascii_digit())
                {
                    positions.push(i);
                }
            }
        }
        i += 1;
    }
    positions
}

fn append_continuation_fragment(
    fragment: &str,
    book_usfm: &str,
    current_chapter: u16,
    is_poetic_cont: bool,
    pending_psalm_title_d: &mut Option<String>,
    spans: &mut Vec<VerseSpan>,
) -> Result<(), String> {
    let v_splits = find_inline_verse_split_positions(fragment);
    if !v_splits.is_empty() {
        let prefix = fragment[..v_splits[0]].trim();
        if !prefix.is_empty() {
            append_clean_text_to_current_chapter_target(
                prefix,
                book_usfm,
                current_chapter,
                is_poetic_cont,
                pending_psalm_title_d,
                spans,
            );
        }
        let mut dummy_heading = None;
        let style = if is_poetic_cont {
            UsfmParagraphStyle::PoetryIndent1
        } else {
            UsfmParagraphStyle::NarrativeParagraph
        };
        parse_verse_segments_in_text(
            &fragment[v_splits[0]..],
            book_usfm,
            current_chapter,
            style,
            &mut dummy_heading,
            pending_psalm_title_d,
            spans,
        )?;
        return Ok(());
    }

    append_clean_text_to_current_chapter_target(
        fragment,
        book_usfm,
        current_chapter,
        is_poetic_cont,
        pending_psalm_title_d,
        spans,
    );
    Ok(())
}

fn append_clean_text_to_current_chapter_target(
    raw_fragment: &str,
    book_usfm: &str,
    current_chapter: u16,
    is_poetic_cont: bool,
    pending_psalm_title_d: &mut Option<String>,
    spans: &mut [VerseSpan],
) {
    let (clean_frag, mut extra_notes) = extract_usfm_footnotes(raw_fragment);
    if clean_frag.is_empty() && extra_notes.is_empty() {
        return;
    }
    if let Some(last) = spans.last_mut()
        && last.book_usfm == book_usfm
        && last.chapter == current_chapter
    {
        if is_poetic_cont {
            last.is_poetry = true;
        }
        if !clean_frag.is_empty() {
            if !last.text.is_empty() {
                last.text.push_str(if is_poetic_cont { " / " } else { " " });
            }
            last.text.push_str(&clean_frag);
        }
        last.footnote_glosses.append(&mut extra_notes);
    } else if !clean_frag.is_empty()
        && let Some(d_title) = pending_psalm_title_d.as_mut()
    {
        d_title.push(' ');
        d_title.push_str(&clean_frag);
    }
}

fn parse_verse_segments_in_text(
    text: &str,
    book_usfm: &str,
    chapter: u16,
    style: UsfmParagraphStyle,
    pending_heading: &mut Option<String>,
    pending_psalm_title_d: &mut Option<String>,
    spans: &mut Vec<VerseSpan>,
) -> Result<(), String> {
    let v_positions = find_inline_verse_split_positions(text);
    if v_positions.is_empty() {
        return parse_single_verse_segment(
            text,
            book_usfm,
            chapter,
            style,
            pending_heading,
            pending_psalm_title_d,
            spans,
        );
    }
    for (idx, &start_pos) in v_positions.iter().enumerate() {
        let end_pos = v_positions.get(idx + 1).copied().unwrap_or(text.len());
        parse_single_verse_segment(
            text[start_pos..end_pos].trim(),
            book_usfm,
            chapter,
            style,
            pending_heading,
            pending_psalm_title_d,
            spans,
        )?;
    }
    Ok(())
}

fn parse_single_verse_segment(
    line: &str,
    book_usfm: &str,
    chapter: u16,
    style: UsfmParagraphStyle,
    pending_heading: &mut Option<String>,
    pending_psalm_title_d: &mut Option<String>,
    spans: &mut Vec<VerseSpan>,
) -> Result<(), String> {
    let rest = line.strip_prefix("\\v ").unwrap_or(line).trim();
    let mut parts = rest.splitn(2, char::is_whitespace);
    let num_token = parts
        .next()
        .ok_or_else(|| "Missing verse number token".to_string())?;
    let raw_body = parts.next().unwrap_or("").trim();

    let clean_num_token: String = num_token
        .chars()
        .filter(|c| {
            !matches!(
                *c,
                '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
            )
        })
        .collect();
    let (v_start, v_end) = if let Some((a, b)) = clean_num_token.split_once('-') {
        let s_digits: String = a.chars().take_while(|c| c.is_ascii_digit()).collect();
        let e_digits: String = b.chars().take_while(|c| c.is_ascii_digit()).collect();
        let s = s_digits
            .parse::<u16>()
            .map_err(|e| format!("Invalid verse start '{}': {}", a, e))?;
        let e = e_digits.parse::<u16>().unwrap_or(s).max(s);
        (s, e)
    } else {
        let digits: String = clean_num_token
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let v = digits
            .parse::<u16>()
            .map_err(|e| format!("Invalid verse number '{}': {}", num_token, e))?;
        (v, v)
    };

    let (mut clean_text, footnotes) = extract_usfm_footnotes(raw_body);
    if let Some(d_title) = pending_psalm_title_d.take()
        && !d_title.is_empty()
    {
        clean_text = if clean_text.is_empty() {
            d_title
        } else {
            format!("{d_title} — {clean_text}")
        };
    }

    let is_poetry = matches!(
        style,
        UsfmParagraphStyle::PoetryIndent1
            | UsfmParagraphStyle::PoetryIndent2
            | UsfmParagraphStyle::DescriptiveTitle
            | UsfmParagraphStyle::SelahOrRefrain
    );

    spans.push(VerseSpan {
        book_usfm: book_usfm.to_string(),
        chapter,
        verse_start: v_start,
        verse_end: v_end,
        style,
        is_poetry,
        section_heading_s1: pending_heading.take(),
        text: clean_text,
        footnote_glosses: footnotes,
    });

    Ok(())
}

fn find_closing_marker(s: &str, close_tag: &str) -> Option<(usize, usize)> {
    if let Some(pos) = s.find(close_tag) {
        return Some((pos, pos + close_tag.len()));
    }
    if !close_tag.starts_with("\\+") {
        let nested_close = format!("\\+{}", &close_tag[1..]);
        if let Some(pos) = s.find(&nested_close) {
            return Some((pos, pos + nested_close.len()));
        }
    }
    None
}

fn strip_all_backslash_markers_plain(raw: &str) -> String {
    let (clean, _) = clean_usfm_inline_internal(raw, false);
    clean
}

fn clean_usfm_inline_internal(raw: &str, collect_notes: bool) -> (String, Vec<String>) {
    let mut out = String::with_capacity(raw.len());
    let mut notes = Vec::new();
    let bytes = raw.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut attr_span_depth = 0usize;

    while i < len {
        let b = bytes[i];
        if b == b'|' && attr_span_depth > 0 {
            // Cola de atributos USFM 3.0 `|strong="H7225"` o glosa ruby `|かんじ` hasta el cierre `\tag*`
            while i < len && bytes[i] != b'\\' {
                i += 1;
            }
            continue;
        }

        if b != b'\\' {
            let ch = raw[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }

        // `bytes[i] == b'\\'`
        if i + 1 >= len {
            i += 1;
            continue;
        }
        if bytes[i + 1] == b'*' {
            // Cierre de milestone `\*`
            i += 2;
            continue;
        }

        let mut j = i + 1;
        if j < len && bytes[j] == b'+' {
            j += 1;
        }
        let name_start = j;
        while j < len && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-') {
            j += 1;
        }
        let base_tag = &raw[name_start..j];

        // Caso 1: Marcador de cierre `\w*`, `\+w*`, `\bdit*`, `\rb*`, `\wj*`, etc.
        if j < len && bytes[j] == b'*' {
            if attr_span_depth > 0
                && matches!(
                    base_tag,
                    "w" | "rb" | "xt" | "fig" | "jmp" | "pn" | "png" | "qt" | "k"
                )
            {
                attr_span_depth -= 1;
            }
            i = j + 1;
            continue;
        }

        // Caso 2: Spans de extracción de notas (`\f ... \f*`, `\fe ... \fe*`, `\ef ... \ef*`)
        if matches!(base_tag, "f" | "fe" | "ef") && (j == len || bytes[j].is_ascii_whitespace()) {
            let body_start = if j < len { j + 1 } else { j };
            let close_pat = format!("\\{}*", base_tag);
            if let Some((rel_end, rel_after)) = find_closing_marker(&raw[body_start..], &close_pat)
            {
                if collect_notes {
                    let note_clean = strip_all_backslash_markers_plain(
                        &raw[body_start..body_start + rel_end],
                    )
                    .trim_start_matches(['+', '-'])
                    .trim_start()
                    .to_string();
                    if !note_clean.is_empty() {
                        notes.push(note_clean);
                    }
                }
                i = body_start + rel_after;
            } else {
                if collect_notes {
                    let note_clean = strip_all_backslash_markers_plain(&raw[body_start..])
                        .trim_start_matches(['+', '-'])
                        .trim_start()
                        .to_string();
                    if !note_clean.is_empty() {
                        notes.push(note_clean);
                    }
                }
                break;
            }
            continue;
        }

        // Caso 3: Spans no bíblicos que deben podarse completos (`\x ... \x*`, `\fig ... \fig*`, `\rq ... \rq*`, `\vp ... \vp*`, `\va ... \va*`, `\ca ... \ca*`)
        if matches!(base_tag, "x" | "ex" | "fig" | "rq" | "vp" | "va" | "ca")
            && (j == len || bytes[j].is_ascii_whitespace())
        {
            let body_start = if j < len { j + 1 } else { j };
            let close_pat = format!("\\{}*", base_tag);
            if let Some((_rel_end, rel_after)) = find_closing_marker(&raw[body_start..], &close_pat)
            {
                i = body_start + rel_after;
            } else {
                break;
            }
            continue;
        }

        // Caso 4: Milestones USFM 3.0 (`\zaln-s ...\*`, `\zaln-e\*`, `\qt-s ...\*`, `\ts-s ...\*`, `\ts\*`)
        if base_tag.ends_with("-s") || base_tag.ends_with("-e") || matches!(base_tag, "zaln" | "ts")
        {
            if let Some(star_rel) = raw[j..].find("\\*") {
                i = j + star_rel + 2;
            } else {
                i = j;
                if i < len && bytes[i] == b' ' {
                    i += 1;
                }
            }
            continue;
        }

        // Caso 5: Marcadores de palabra/carácter con posibles atributos `|...` (`\w `, `\+w `, `\rb `, `\pn `, `\png `, `\qt `, `\xt `, `\jmp `, `\k `)
        if matches!(
            base_tag,
            "w" | "rb" | "xt" | "jmp" | "pn" | "png" | "qt" | "k"
        ) {
            attr_span_depth += 1;
            i = j;
            if i < len && bytes[i] == b' ' {
                i += 1;
            }
            continue;
        }

        // Caso 6: Marcadores de salto estructural en mitad de línea (`\b`, `\p`, `\q1..4`, `\m`) -> espacio separador
        if classify_paragraph_marker(base_tag).is_some() {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
            i = j;
            if i < len && bytes[i] == b' ' {
                i += 1;
            }
            continue;
        }

        // Caso 7: Cualquier otro marcador de carácter USFM (`\wj `, `\add `, `\nd `, `\bdit `, `\it `, `\bd `, `\sc `, `\tl `, `\bk `, `\qs `, `\fr `, `\ft `, `\fq `, etc.)
        // Consumir el marcador y exactamente un espacio delimitador para preservar puntuación adyacente (`l’\w abîme\w*`).
        if matches!(base_tag, "fr" | "xo" | "fv" | "fq" | "fqa" | "fk" | "fl")
            && !out.ends_with(' ')
            && !out.is_empty()
        {
            out.push(' ');
        }
        i = j;
        if i < len && bytes[i] == b' ' {
            i += 1;
        }
    }

    // Garantía absoluta de 0 barras invertidas residuales y colapso canónico de espacios
    let sanitized: String = out
        .chars()
        .filter(|&c| c != '\\')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (sanitized, notes)
}

/// Extrae notas al pie `\f ... \f*` / `\fe ... \fe*` y limpia en una sola pasada todas las etiquetas
/// inline USFM 3.0 (`\w s|attr\w* -> s`, `\x ... \x* -> ε`, `\bdit`, `\add`, `\wj`, `\nd`, `\zaln-s ...\*`, `\rb`).
pub fn extract_usfm_footnotes(raw: &str) -> (String, Vec<String>) {
    clean_usfm_inline_internal(raw, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usfm3_inline_cleaner_strips_strong_attrs_xrefs_milestones_ruby_and_merges_psalm_d_into_v1() {
        let sample = concat!(
            "\\id PSA\n",
            "\\c 3\n",
            "\\d \\w Psaume|strong=\"H4210\"\\w* de \\w David|strong=\"H1732\"\\w*.\n",
            "\\b\n",
            "\\q1\n",
            "\\v 1 \\x a \\xo 3.1 \\xt 2 S 15:13.\\x*\\w Ô|strong=\"H3068\"\\w* \\nd Éternel\\nd*, ",
            "\\w l|strong=\"H6440\"\\w*’\\w abîme|strong=\"H8415\"\\w* ",
            "\\bdit menace\\bdit*\\f + \\fr 3:1 \\ft Note marginale\\f*!\n",
            "\\q2 \\zaln-s |x-strong=\"H7227\"\\*\\w nombreux|x-occurrence=\"1\"\\w*\\zaln-e\\* \\rb 敵|てき\\rb*.\n",
            "\\c 4\n",
            "\\q1 texto previo antes de v1\n",
            "\\v 1-2 Réponds-moi quand je crie.\n"
        );
        let spans = parse_usfm_document(sample).expect("parse sample USFM 3.0");
        assert_eq!(
            spans.len(),
            2,
            "Must emit 1 span for PSA 3:1 and 1 span for PSA 4:1-2 (zero duplicate v.0)"
        );
        assert_eq!(spans[0].osis_id(), "PSA.3.1");
        assert!(
            !spans[0].text.contains('\\'),
            "Zero backslashes allowed: {}",
            spans[0].text
        );
        assert!(
            !spans[0].text.contains("strong="),
            "Zero strong= attributes allowed: {}",
            spans[0].text
        );
        assert!(
            spans[0].text.starts_with("Psaume de David. — Ô Éternel,"),
            "Actual: {}",
            spans[0].text
        );
        assert!(
            spans[0].text.contains("l’abîme menace!"),
            "Apostrophe must not gain spurious space: {}",
            spans[0].text
        );
        assert!(
            spans[0].text.ends_with("/ nombreux 敵."),
            "Poetic continuation + uW + Ruby: {}",
            spans[0].text
        );
        assert_eq!(
            spans[0].footnote_glosses,
            vec!["3:1 Note marginale".to_string()]
        );

        assert_eq!(spans[1].osis_id(), "PSA.4.1-2");
        assert_eq!(spans[1].verse_start, 1);
        assert_eq!(spans[1].verse_end, 2);
        assert_eq!(spans[1].text, "Réponds-moi quand je crie.");
    }

    #[test]
    fn usfm3_bidi_rlm_verse_ranges_parse_all_bounds_cleanly() {
        let sample = "\\id GEN Urdu\n\\c 1\n\\p\n\\v 11\u{200F}-13 اور خُدا نے کہا۔\n\\v \u{200F}14-\u{200E}15 آسمان میں۔\n";
        let spans = parse_usfm_document(sample).expect("parse Urdu RLM ranges");
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].verse_start, 11);
        assert_eq!(spans[0].verse_end, 13);
        assert_eq!(spans[0].covered_count(), 3);
        assert_eq!(spans[1].verse_start, 14);
        assert_eq!(spans[1].verse_end, 15);
    }

    #[test]
    fn test_hrv2_10_multiline_footnote_fp_does_not_leak_crossref_into_tam_2sa_1_18() {
        let sample = concat!(
            "\\id 2SA Tamil2017\n",
            "\\c 1\n",
            "\\p\n",
            "\\v 18 (வில்வித்தையைப் பயன்படுத்தும்படி யூதா புத்திரருக்குக் கற்றுக்கொடுக்கச் சொல்லி, யாசேரின் புத்தகத்தில்\\f + \\fr 1:18 \\ft வேதாகமத்தில் இந்த புத்தகம் குறிக்கப்பட்டிருக்கிறது\n",
            "\\fp \\ft இது யூதர்களின் சேகரிப்பாகும்\n",
            "\\fp யோசுவா 10:13,\\f* எழுதியிருக்கிறது) அவன் பாடின துயரப்பாடலாவது.\n"
        );
        let spans = parse_usfm_document(sample).expect("parse multiline tam footnote");
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].osis_id(), "2SA.1.18");
        assert!(
            !spans[0].text.contains("10:13"),
            "Cross-reference inside \\f...\\fp...\\f* must stay out of verse text: {}",
            spans[0].text
        );
        assert!(
            spans[0].text.contains("எழுதியிருக்கிறது) அவன் பாடின துயரப்பாடலாவது."),
            "Outer parenthetical text after \\f* must remain intact: {}",
            spans[0].text
        );
        assert_eq!(spans[0].footnote_glosses.len(), 1);
        assert!(spans[0].footnote_glosses[0].contains("10:13"));
    }
}
