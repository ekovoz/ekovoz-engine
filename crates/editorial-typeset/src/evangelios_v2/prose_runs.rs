//! Motor puro de prosa continua con superíndices calibrados (`68–70%`, piso `>= 7.8 pt`) para Evangelios V2 (`D-C04`, `ARB-EVA-36`).

use crate::evangelios_v2::layout::{
    ActiveFontSlot, EncounterVerseInput, emit_line_with_fallback, pick_font_idx,
};
use crate::evangelios_v2::script_and_sea::segment_sea_syllables;
use crate::uax29_kinsoku_and_knuth_plass::tokenize_uax29_akshara_and_kinsoku;

#[derive(Debug, Clone)]
pub struct ProseSegment {
    pub text: String,
    pub is_sup: bool,
    pub is_anchor: bool,
}

#[derive(Debug, Clone)]
pub struct ProseParagraph {
    pub chap_drop: Option<u16>,
    pub chap_badge: Option<u16>,
    pub hang_punct: Option<char>,
    pub starts_at_verse_1: bool,
    pub is_anchor_block: bool,
    pub(crate) tokens: Vec<WrapToken>,
    pub lines: Vec<Vec<ProseSegment>>,
}

#[derive(Debug, Clone)]
pub(crate) struct WrapToken {
    pub(crate) text: String,
    pub(crate) is_sup: bool,
    pub(crate) is_anchor: bool,
    pub(crate) join_next: bool,
    pub(crate) has_trailing_space: bool,
}

pub fn superscript_font_pt(body_pt: f64) -> f64 {
    (body_pt * 0.69).max(7.8)
}

pub fn superscript_rise_pt(body_pt: f64) -> f64 {
    body_pt * 0.28
}

fn shape_slice_width_pt(slot: &ActiveFontSlot<'_>, text: &str, font_pt: f64, is_rtl: bool) -> f64 {
    if text.is_empty() {
        return 0.0;
    }
    let mut ubuf = rustybuzz::UnicodeBuffer::new();
    ubuf.push_str(text);
    ubuf.set_direction(if is_rtl {
        rustybuzz::Direction::RightToLeft
    } else {
        rustybuzz::Direction::LeftToRight
    });
    let shaped = rustybuzz::shape(&slot.rb, &[], ubuf);
    let upem = (slot.ttf.units_per_em().max(1)) as f64;
    let sum_adv: i64 = shaped
        .glyph_positions()
        .iter()
        .map(|p| p.x_advance as i64)
        .sum();
    ((sum_adv as f64) / upem * font_pt).max(0.0)
}

pub fn measure_text_width_pt<'a>(
    text: &str,
    font_pt: f64,
    is_rtl: bool,
    fonts: &[ActiveFontSlot<'a>],
    primary: usize,
    fallback: Option<usize>,
) -> f64 {
    let Some(fb) = fallback.filter(|&f| f != primary && f < fonts.len()) else {
        return shape_slice_width_pt(&fonts[primary], text, font_pt, is_rtl);
    };
    let p_ttf = &fonts[primary].ttf;
    let f_ttf = &fonts[fb].ttf;
    let mut cur_idx = text
        .chars()
        .find_map(|c| {
            if c.is_whitespace() || is_combining_mark_char(c) {
                None
            } else if p_ttf.glyph_index(c).is_some() {
                Some(primary)
            } else if f_ttf.glyph_index(c).is_some() {
                Some(fb)
            } else {
                None
            }
        })
        .unwrap_or_else(|| pick_font_idx(text, primary, fallback, fonts));
    let mut total = 0.0_f64;
    let mut start = 0usize;
    for (b_idx, ch) in text.char_indices() {
        let next_idx = if ch.is_whitespace() || is_combining_mark_char(ch) {
            cur_idx
        } else if p_ttf.glyph_index(ch).is_some() {
            primary
        } else if f_ttf.glyph_index(ch).is_some() {
            fb
        } else {
            cur_idx
        };
        if next_idx != cur_idx && b_idx > start {
            total += shape_slice_width_pt(&fonts[cur_idx], &text[start..b_idx], font_pt, is_rtl);
            start = b_idx;
        }
        cur_idx = next_idx;
    }
    if start < text.len() {
        total += shape_slice_width_pt(&fonts[cur_idx], &text[start..], font_pt, is_rtl);
    }
    total
}

fn tokenize_body_units(text: &str, script: &str) -> Vec<(String, bool)> {
    if matches!(script, "Mymr" | "Thai" | "Laoo") {
        segment_sea_syllables(text, script)
            .into_iter()
            .map(|u| {
                let sp = u.ends_with(' ');
                (u.trim().to_string(), sp)
            })
            .filter(|(s, _)| !s.is_empty())
            .collect()
    } else {
        tokenize_uax29_akshara_and_kinsoku(text)
    }
}

fn append_coalesced(line: &mut Vec<ProseSegment>, tok: WrapToken, needs_space_if_normal: bool) {
    if tok.is_sup {
        line.push(ProseSegment {
            text: tok.text,
            is_sup: true,
            is_anchor: tok.is_anchor,
        });
        return;
    }
    if let Some(last) = line.last_mut()
        && !last.is_sup
        && last.is_anchor == tok.is_anchor
    {
        if needs_space_if_normal && !last.text.is_empty() && !last.text.ends_with(' ') {
            last.text.push(' ');
        }
        last.text.push_str(&tok.text);
    } else {
        line.push(ProseSegment {
            text: tok.text,
            is_sup: false,
            is_anchor: tok.is_anchor,
        });
    }
}

fn is_combining_mark_char(ch: char) -> bool {
    let u = ch as u32;
    (0x0300..=0x036F).contains(&u)
        || (0x0591..=0x05C7).contains(&u)
        || (0x0610..=0x061A).contains(&u)
        || (0x064B..=0x065F).contains(&u)
        || u == 0x0670
        // Devanagari (`hi`, `mar`, `npi`, etc.)
        || (0x0900..=0x0903).contains(&u)
        || (0x093A..=0x0957).contains(&u)
        || (0x0962..=0x0963).contains(&u)
        // Bengali (`bn`)
        || (0x0981..=0x0983).contains(&u)
        || u == 0x09BC
        || (0x09BE..=0x09CD).contains(&u)
        || u == 0x09D7
        || (0x09E2..=0x09E3).contains(&u)
        // Gurmukhi (`pan`)
        || (0x0A01..=0x0A03).contains(&u)
        || u == 0x0A3C
        || (0x0A3E..=0x0A4D).contains(&u)
        || u == 0x0A51
        || (0x0A70..=0x0A71).contains(&u)
        || u == 0x0A75
        // Gujarati (`guj`)
        || (0x0A81..=0x0A83).contains(&u)
        || u == 0x0ABC
        || (0x0ABE..=0x0ACD).contains(&u)
        || (0x0AE2..=0x0AE3).contains(&u)
        // Oriya (`ory`)
        || (0x0B01..=0x0B03).contains(&u)
        || u == 0x0B3C
        || (0x0B3E..=0x0B4D).contains(&u)
        || (0x0B55..=0x0B57).contains(&u)
        || (0x0B62..=0x0B63).contains(&u)
        // Tamil (`tam`)
        || u == 0x0B82
        || (0x0BBE..=0x0BCD).contains(&u)
        || u == 0x0BD7
        // Telugu (`tel`)
        || (0x0C00..=0x0C04).contains(&u)
        || u == 0x0C3C
        || (0x0C3E..=0x0C56).contains(&u)
        || (0x0C62..=0x0C63).contains(&u)
        // Kannada (`kan`)
        || (0x0C81..=0x0C83).contains(&u)
        || u == 0x0CBC
        || (0x0CBE..=0x0CD6).contains(&u)
        || (0x0CE2..=0x0CE3).contains(&u)
        // Malayalam (`mal`)
        || (0x0D00..=0x0D03).contains(&u)
        || (0x0D3B..=0x0D4E).contains(&u)
        || u == 0x0D57
        || (0x0D62..=0x0D63).contains(&u)
        // Sinhala (`sin`)
        || (0x0D81..=0x0D83).contains(&u)
        || u == 0x0DCA
        || (0x0DCF..=0x0DDF).contains(&u)
        || (0x0DF2..=0x0DF3).contains(&u)
        // Thai (`th`) & Lao (`lo`)
        || (0x0E31..=0x0E3A).contains(&u)
        || (0x0E47..=0x0E4E).contains(&u)
        || u == 0x0EB1
        || (0x0EB4..=0x0EBC).contains(&u)
        || (0x0EC8..=0x0ECE).contains(&u)
        // Tibetan (`bod`)
        || (0x0F18..=0x0F19).contains(&u)
        || matches!(u, 0x0F35 | 0x0F37 | 0x0F39 | 0x0FC6)
        || (0x0F71..=0x0F84).contains(&u)
        || (0x0F86..=0x0F87).contains(&u)
        || (0x0F90..=0x0FBC).contains(&u)
        // Myanmar (`mya`)
        || (0x102B..=0x103E).contains(&u)
        || (0x1056..=0x1059).contains(&u)
        || (0x105E..=0x1060).contains(&u)
        || (0x1062..=0x1064).contains(&u)
        || (0x1067..=0x106D).contains(&u)
        || (0x1071..=0x1074).contains(&u)
        || (0x1082..=0x108D).contains(&u)
        || u == 0x108F
        || (0x109A..=0x109D).contains(&u)
        // Syriac (`syc`, `cld`, `aii`), Thaana (`dv`), Arabic Extended-A (`0x08D3..=0x08FF`)
        || u == 0x0711
        || (0x0730..=0x074A).contains(&u)
        || (0x07A6..=0x07B0).contains(&u)
        || (0x08D3..=0x08FF).contains(&u)
        // Khmer (`khm`) & ZWJ/ZWNJ
        || (0x1712..=0x1715).contains(&u)
        || (0x17B4..=0x17D3).contains(&u)
        || u == 0x17DD
        || u == 0x200C
        || u == 0x200D
}

#[inline]
fn is_indic_conjunct_linker(ch: char, script: &str) -> bool {
    let u = ch as u32;
    if u == 0x200D {
        return matches!(
            script,
            "Deva"
                | "Beng"
                | "Guru"
                | "Gujr"
                | "Orya"
                | "Taml"
                | "Telu"
                | "Knda"
                | "Mlym"
                | "Sinh"
                | "Mymr"
                | "Khmr"
        );
    }
    matches!(
        u,
        0x094D // Devanagari Virama
            | 0x09CD // Bengali Virama
            | 0x0A4D // Gurmukhi Virama
            | 0x0ACD // Gujarati Virama
            | 0x0B4D // Oriya Virama
            | 0x0BCD // Tamil Virama
            | 0x0C4D // Telugu Virama
            | 0x0CCD // Kannada Virama
            | 0x0D4D // Malayalam Virama
            | 0x0DCA // Sinhala Al-Lakuna
            | 0x1039 // Myanmar Virama
            | 0x17D2 // Khmer Coeng
    )
}

/// Corte de emergencia a nivel de clúster Unicode cuando una sola palabra excede `max_w_pt` (`> 108 mm`, `D65`).
pub fn split_oversized_word<'a>(
    word: &str,
    script: &str,
    is_rtl: bool,
    fonts: &[ActiveFontSlot<'a>],
    primary: usize,
    fallback: Option<usize>,
    body_pt: f64,
    max_w_pt: f64,
) -> Vec<String> {
    let total_w = measure_text_width_pt(word, body_pt, is_rtl, fonts, primary, fallback);
    if total_w <= max_w_pt || max_w_pt <= body_pt * 2.0 {
        return vec![word.to_string()];
    }
    let mut clusters: Vec<String> = Vec::new();
    let mut join_next = false;
    for ch in word.chars() {
        if (is_combining_mark_char(ch) || join_next)
            && let Some(last) = clusters.last_mut()
        {
            last.push(ch);
        } else {
            clusters.push(ch.to_string());
        }
        // UAX #29 GB9c: tras Virama/Coeng (+ ZWJ Indic/SEA), la siguiente consonante permanece en el mismo clúster.
        join_next = is_indic_conjunct_linker(ch, script) || (join_next && is_combining_mark_char(ch));
    }
    if clusters.len() <= 2 {
        return vec![word.to_string()];
    }
    let use_hyphen = matches!(script, "Latn" | "Cyrl" | "Grek");
    let mut out = Vec::new();
    let mut cur = String::new();
    for (ci, cl) in clusters.iter().enumerate() {
        let mut probe = cur.clone();
        probe.push_str(cl);
        if use_hyphen && ci + 1 < clusters.len() {
            probe.push('-');
        }
        let pw = measure_text_width_pt(&probe, body_pt, is_rtl, fonts, primary, fallback);
        if !cur.is_empty() && pw > max_w_pt {
            if use_hyphen {
                cur.push('-');
            }
            out.push(core::mem::take(&mut cur));
        }
        cur.push_str(cl);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn wrap_tokens_into_lines<'a>(
    tokens: &[WrapToken],
    script: &str,
    is_rtl: bool,
    fonts: &[ActiveFontSlot<'a>],
    primary: usize,
    fallback: Option<usize>,
    body_pt: f64,
    indent_w: f64,
    indent_lines: usize,
    rest_w: f64,
) -> Vec<Vec<ProseSegment>> {
    let sup_pt = superscript_font_pt(body_pt);
    let spaceless = matches!(
        script,
        "Mymr" | "Thai" | "Laoo" | "Khmr" | "Tibt" | "Hans" | "Hant" | "Jpan"
    );
    let raw_space_w = measure_text_width_pt(" ", body_pt, is_rtl, fonts, primary, fallback)
        .max(body_pt * 0.24);
    let space_w = if spaceless { 0.0 } else { raw_space_w };
    let sup_gap_w = body_pt * 0.14;

    let mut lines: Vec<Vec<ProseSegment>> = Vec::new();
    let mut cur: Vec<ProseSegment> = Vec::new();
    let mut cur_w = 0.0_f64;
    let mut i = 0usize;

    while i < tokens.len() {
        let max_w = if lines.len() < indent_lines { indent_w } else { rest_w };
        let mut group_end = i + 1;
        while group_end < tokens.len() && tokens[group_end - 1].join_next {
            group_end += 1;
        }
        let mut group_w = 0.0_f64;
        for gi in i..group_end {
            let tk = &tokens[gi];
            let tw = if tk.is_sup {
                measure_text_width_pt(&tk.text, sup_pt, false, fonts, primary, fallback) + sup_gap_w
            } else {
                measure_text_width_pt(&tk.text, body_pt, is_rtl, fonts, primary, fallback)
            };
            group_w += tw;
            if gi > i && !tokens[gi - 1].is_sup && !tk.is_sup {
                if tokens[gi - 1].has_trailing_space {
                    group_w += raw_space_w;
                } else if !spaceless {
                    group_w += space_w;
                }
            }
        }

        let prev_sp = i > 0 && tokens[i - 1].has_trailing_space;
        let need_lead_space = !cur.is_empty()
            && cur.last().is_some_and(|prev| !prev.is_sup)
            && !tokens[i].is_sup
            && (!spaceless || prev_sp);
        let extra_w = if need_lead_space {
            if prev_sp { raw_space_w } else { space_w }
        } else if !cur.is_empty() && !tokens[i].is_sup && cur.last().is_some_and(|p| p.is_sup) {
            0.0
        } else if !cur.is_empty() && tokens[i].is_sup {
            sup_gap_w * 0.8
        } else {
            0.0
        };

        if !cur.is_empty() && cur_w + extra_w + group_w > max_w {
            lines.push(core::mem::take(&mut cur));
            cur_w = 0.0;
        }

        let cur_max_w = if lines.len() < indent_lines { indent_w } else { rest_w };
        if cur.is_empty() && group_end == i + 1 && !tokens[i].is_sup && group_w > cur_max_w {
            let pieces = split_oversized_word(
                &tokens[i].text,
                script,
                is_rtl,
                fonts,
                primary,
                fallback,
                body_pt,
                cur_max_w,
            );
            if pieces.len() > 1 {
                for (pi, piece) in pieces.iter().enumerate() {
                    let pw = measure_text_width_pt(piece, body_pt, is_rtl, fonts, primary, fallback);
                    if !cur.is_empty() {
                        lines.push(core::mem::take(&mut cur));
                    }
                    cur.push(ProseSegment {
                        text: piece.clone(),
                        is_sup: false,
                        is_anchor: tokens[i].is_anchor,
                    });
                    cur_w = pw;
                    if pi + 1 < pieces.len() {
                        lines.push(core::mem::take(&mut cur));
                        cur_w = 0.0;
                    }
                }
                i = group_end;
                continue;
            }
        }

        let lead_after_break = !cur.is_empty()
            && cur.last().is_some_and(|prev| !prev.is_sup)
            && !tokens[i].is_sup
            && (!spaceless || (i > 0 && tokens[i - 1].has_trailing_space));
        if !cur.is_empty() && tokens[i].is_sup {
            cur_w += sup_gap_w * 0.8;
        }
        for gi in i..group_end {
            let tk = tokens[gi].clone();
            let sp = if gi == i {
                lead_after_break
            } else {
                !tokens[gi - 1].is_sup && !tk.is_sup && (!spaceless || tokens[gi - 1].has_trailing_space)
            };
            let tw = if tk.is_sup {
                measure_text_width_pt(&tk.text, sup_pt, false, fonts, primary, fallback) + sup_gap_w
            } else {
                measure_text_width_pt(&tk.text, body_pt, is_rtl, fonts, primary, fallback)
            };
            let sp_w = if !sp {
                0.0
            } else if gi > 0 && tokens[gi - 1].has_trailing_space {
                raw_space_w
            } else {
                space_w
            };
            cur_w += tw + sp_w;
            append_coalesced(&mut cur, tk, sp);
        }
        i = group_end;
    }

    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

fn is_hanging_punct(ch: char) -> bool {
    matches!(ch, '“' | '«' | '¡' | '¿' | '—' | '"')
}

/// Agrupa los versículos del encuentro en párrafos continuos (`<= 6` vv., corte en capítulo o verso-ancla aislado).
/// Regla `D54`/`SLICE-EV2D-09`: la capitular o insignia de capítulo se emite ESTRICTAMENTE cuando `v.verse == 1`.
pub fn build_continuous_prose_paragraphs<'a>(
    verses: &[EncounterVerseInput],
    script: &str,
    is_rtl: bool,
    supports_drop: bool,
    fonts: &[ActiveFontSlot<'a>],
    primary: usize,
    fallback: Option<usize>,
    body_pt: f64,
    content_w_pt: f64,
) -> Vec<ProseParagraph> {
    build_continuous_prose_paragraphs_for_lang(
        verses,
        script,
        false,
        is_rtl,
        supports_drop,
        fonts,
        primary,
        fallback,
        body_pt,
        content_w_pt,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_continuous_prose_paragraphs_for_lang<'a>(
    verses: &[EncounterVerseInput],
    script: &str,
    eastern_arabic_digits: bool,
    is_rtl: bool,
    supports_drop: bool,
    fonts: &[ActiveFontSlot<'a>],
    primary: usize,
    fallback: Option<usize>,
    body_pt: f64,
    content_w_pt: f64,
) -> Vec<ProseParagraph> {
    if verses.is_empty() {
        return Vec::new();
    }
    let mut chunks: Vec<(Option<u16>, bool, &[EncounterVerseInput])> = Vec::new();
    let mut start = 0usize;
    let mut prev_chap = verses[0].chapter;
    let mut first_chap_pending = true;

    for idx in 1..=verses.len() {
        let end_reached = idx == verses.len();
        let chap_changed = !end_reached && verses[idx].chapter != prev_chap;
        let anchor_changed = !end_reached && verses[idx].is_anchor != verses[idx - 1].is_anchor;
        let len_reached = idx - start >= 6;
        if end_reached || chap_changed || anchor_changed || len_reached {
            let is_new_chap =
                first_chap_pending || verses[start].chapter != verses[start.saturating_sub(1)].chapter;
            let starts_v1 = verses[start].verse == 1;
            let chapter_header = if is_new_chap && starts_v1 {
                Some(verses[start].chapter)
            } else {
                None
            };
            let is_anchor_block = verses[start].is_anchor;
            chunks.push((chapter_header, is_anchor_block, &verses[start..idx]));
            first_chap_pending = false;
            if !end_reached {
                prev_chap = verses[idx].chapter;
                start = idx;
            }
        }
    }

    let mut out = Vec::with_capacity(chunks.len());
    for (chap_v1, is_anchor_block, slice) in chunks {
        let chap_drop = if supports_drop { chap_v1 } else { None };
        let chap_badge = if !supports_drop { chap_v1 } else { None };
        let starts_at_verse_1 = slice.first().is_some_and(|v| v.verse == 1);
        let mut hang_punct: Option<char> = None;

        let mut tokens: Vec<WrapToken> = Vec::new();
        for (vi, v) in slice.iter().enumerate() {
            let hide_v1_under_marker = vi == 0 && chap_v1.is_some();
            if !hide_v1_under_marker {
                let raw_marker = if vi == 0 && v.verse > 1 && slice[0].chapter != verses[0].chapter {
                    format!("{}:{}", v.chapter, v.verse)
                } else if vi == 0 && core::ptr::eq(slice.as_ptr(), verses.as_ptr()) && v.verse > 1 {
                    format!("{}:{}", v.chapter, v.verse)
                } else {
                    format!("{}", v.verse)
                };
                let loc_marker =
                    crate::evangelios_v2::script_and_sea::format_localized_digits_checked_for_lang(
                        &raw_marker,
                        script,
                        eastern_arabic_digits,
                        &fonts[primary],
                    );
                tokens.push(WrapToken {
                    text: loc_marker,
                    is_sup: true,
                    is_anchor: v.is_anchor,
                    join_next: true,
                    has_trailing_space: false,
                });
            }
            let mut body_text = v.text.trim();
            if vi == 0 && chap_drop.is_some()
                && let Some(first_ch) = body_text.chars().next()
                && is_hanging_punct(first_ch)
            {
                hang_punct = Some(first_ch);
                body_text = body_text[first_ch.len_utf8()..].trim_start();
            }
            let body_units = tokenize_body_units(body_text, script);
            for (u, has_sp) in body_units {
                let clean_u = u.trim().to_string();
                if clean_u.is_empty() {
                    continue;
                }
                tokens.push(WrapToken {
                    text: clean_u,
                    is_sup: false,
                    is_anchor: v.is_anchor,
                    join_next: false,
                    has_trailing_space: has_sp,
                });
            }
        }
        let (indent_w, indent_lines) = if chap_drop.is_some() {
            ((content_w_pt - 26.0).max(80.0), 2usize)
        } else if chap_badge.is_some() {
            ((content_w_pt - 26.0).max(80.0), 1usize)
        } else {
            (content_w_pt, 0usize)
        };
        let lines = wrap_tokens_into_lines(
            &tokens,
            script,
            is_rtl,
            fonts,
            primary,
            fallback,
            body_pt,
            indent_w,
            indent_lines,
            content_w_pt,
        );
        if !lines.is_empty() {
            out.push(ProseParagraph {
                chap_drop,
                chap_badge,
                hang_punct,
                starts_at_verse_1,
                is_anchor_block,
                tokens,
                lines,
            });
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub fn rewrap_degraded_badge_paragraph<'a>(
    para: &ProseParagraph,
    script: &str,
    is_rtl: bool,
    fonts: &[ActiveFontSlot<'a>],
    primary: usize,
    fallback: Option<usize>,
    body_pt: f64,
    content_w_pt: f64,
) -> Vec<Vec<ProseSegment>> {
    let mut tokens = para.tokens.clone();
    if let Some(hp) = para.hang_punct
        && let Some(first_body) = tokens.iter_mut().find(|t| !t.is_sup)
    {
        first_body.text.insert(0, hp);
    }
    wrap_tokens_into_lines(
        &tokens,
        script,
        is_rtl,
        fonts,
        primary,
        fallback,
        body_pt,
        (content_w_pt - 26.0).max(80.0),
        1,
        content_w_pt,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn emit_prose_line_segments<'a>(
    segments: &[ProseSegment],
    is_rtl: bool,
    body_pt: f64,
    lx: f64,
    lw: f64,
    y_pt: f64,
    fonts: &mut [ActiveFontSlot<'a>],
    primary: usize,
    fallback: Option<usize>,
    out_ops: &mut String,
    notdef_acc: &mut usize,
) {
    let sup_pt = superscript_font_pt(body_pt);
    let sup_rise = superscript_rise_pt(body_pt);
    let sup_gap = body_pt * 0.14;

    if is_rtl {
        let mut right_cursor = lx + lw;
        for seg in segments {
            let pt = if seg.is_sup { sup_pt } else { body_pt };
            let seg_is_rtl = !seg.is_sup;
            let seg_w = measure_text_width_pt(&seg.text, pt, seg_is_rtl, fonts, primary, fallback);
            let seg_x = (right_cursor - seg_w).max(lx - 4.0);
            let seg_y = if seg.is_sup { y_pt + sup_rise } else { y_pt };
            emit_line_with_fallback(
                fonts,
                primary,
                fallback,
                &seg.text,
                seg_is_rtl,
                pt,
                seg_x,
                seg_w.max(8.0),
                seg_y,
                false,
                out_ops,
                notdef_acc,
            );
            right_cursor = seg_x - if seg.is_sup { sup_gap } else { sup_gap * 0.6 };
        }
    } else {
        let mut left_cursor = lx;
        for (si, seg) in segments.iter().enumerate() {
            let pt = if seg.is_sup { sup_pt } else { body_pt };
            let seg_w = measure_text_width_pt(&seg.text, pt, false, fonts, primary, fallback);
            if si > 0 && seg.is_sup {
                left_cursor += sup_gap * 0.8;
            }
            let seg_y = if seg.is_sup { y_pt + sup_rise } else { y_pt };
            emit_line_with_fallback(
                fonts,
                primary,
                fallback,
                &seg.text,
                false,
                pt,
                left_cursor,
                seg_w.max(8.0),
                seg_y,
                false,
                out_ops,
                notdef_acc,
            );
            left_cursor += seg_w + if seg.is_sup { sup_gap } else { 0.0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d_l09_cjk_kinsoku_combiners_and_indic_scoped_zwj() {
        // CJK rutado a UAX #29 + kinsoku (el ideograma + '。' no quedan huérfanos en salto).
        let cjk: Vec<String> = tokenize_body_units("起初有道。", "Hans")
            .into_iter()
            .map(|(u, _)| u)
            .collect();
        assert!(cjk.iter().any(|u| u.contains('。')), "Kinsoku debe unir 。 con su ideograma: {:?}", cjk);

        // Espacios deliberados entre palabras en script `Hans` se conservan vía `has_trailing_space` (`SLICE-EV2NB-04`).
        let charis = include_bytes!("../../../../web/assets/fonts/CharisSIL-Regular.ttf");
        let slot0 = ActiveFontSlot::from_bytes("F1", "Charis", charis).unwrap();
        let slot1 = ActiveFontSlot::from_bytes("F2", "CharisAlt", charis).unwrap();
        let fonts = [slot0, slot1];
        let paras = build_continuous_prose_paragraphs_for_lang(
            &[EncounterVerseInput {
                chapter: 1,
                verse: 1,
                text: "Hello world".to_string(),
                is_anchor: false,
            }],
            "Hans",
            false,
            false,
            false,
            &fonts,
            0,
            Some(1),
            11.5,
            300.0,
        );
        let joined: String = paras[0].lines[0].iter().map(|s| s.text.as_str()).collect();
        assert!(joined.contains("Hello world"), "Deliberate space must survive in Hans mode: {:?}", joined);
        assert!(measure_text_width_pt("Hello world", 11.5, false, &fonts, 0, Some(1)) > 0.0);

        // Combinadores Syriac (`0x0730`), Thaana (`0x07A6`), Arabic Ext-A (`0x08E3`)
        assert!(is_combining_mark_char('\u{0730}'));
        assert!(is_combining_mark_char('\u{07A6}'));
        assert!(is_combining_mark_char('\u{08E3}'));

        // ZWJ solo enlaza en Indic/SEA (`Deva`, `Mymr`), NO en `Arab`/`Latn`
        assert!(is_indic_conjunct_linker('\u{200D}', "Deva"));
        assert!(is_indic_conjunct_linker('\u{200D}', "Mymr"));
        assert!(!is_indic_conjunct_linker('\u{200D}', "Arab"));
        assert!(!is_indic_conjunct_linker('\u{200D}', "Latn"));
    }
}
