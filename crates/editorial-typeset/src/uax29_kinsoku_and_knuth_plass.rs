//! Tokenización `UAX #29` (*Aksharas* Índicos y SE-Asia), *Kinsoku Shori* (`UAX #14`) y
//! Partición Dinámica de Párrafos `Knuth-Plass` sobre Avances Reales `GlyphPosition::x_advance` (`hmtx + GPOS`)
//! (`SLICE-EKO-V2I-02` & `SLICE-EKO-V2I-09`, `D2-V2I = 2B+`, `ARB-EKOVOZ-102`).

/// Línea envuelta producida por programación dinámica `Knuth-Plass` con metadatos de justificación.
#[derive(Debug, Clone, PartialEq)]
pub struct WrappedLinePlan {
    pub text: String,
    pub is_last_line: bool,
    pub word_gaps: usize,
    pub natural_width_pt: f64,
    pub is_indented_continuation: bool,
}

#[inline]
pub fn is_cjk_ideograph_or_kana(ch: char) -> bool {
    let u = ch as u32;
    (0x4E00..=0x9FFF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x3040..=0x30FF).contains(&u)
        || (0x31F0..=0x31FF).contains(&u)
        || (0xF900..=0xFAFF).contains(&u)
        || (0x20000..=0x2CEAF).contains(&u)
}

#[inline]
pub fn is_se_asian_spaceless_base(ch: char) -> bool {
    let u = ch as u32;
    (0x0E00..=0x0E7F).contains(&u)
        || (0x0E80..=0x0EFF).contains(&u)
        || (0x1780..=0x17FF).contains(&u)
        || (0x1000..=0x109F).contains(&u)
        || (0x0F00..=0x0FFF).contains(&u)
}

#[inline]
fn is_preposed_vowel_se_asian(ch: char) -> bool {
    let u = ch as u32;
    (0x0E40..=0x0E44).contains(&u) || (0x0EC0..=0x0EC4).contains(&u)
}

#[inline]
fn is_virama_or_subjoiner(ch: char) -> bool {
    matches!(
        ch as u32,
        0x17D2
            | 0x1039
            | 0x094D
            | 0x09CD
            | 0x0A4D
            | 0x0ACD
            | 0x0B4D
            | 0x0BCD
            | 0x0C4D
            | 0x0CCD
            | 0x0D4D
            | 0x0DCA
            | 0x200D
    )
}

#[inline]
pub fn is_dependent_mark_or_medial(ch: char) -> bool {
    let u = ch as u32;
    (0x0300..=0x036F).contains(&u)
        || (0x0591..=0x05C7).contains(&u)
        || (0x064B..=0x065F).contains(&u)
        || (0x0670..=0x0670).contains(&u)
        || (0x0900..=0x0903).contains(&u)
        || (0x093A..=0x094F).contains(&u)
        || (0x0951..=0x0957).contains(&u)
        || (0x0962..=0x0963).contains(&u)
        || (0x0981..=0x0983).contains(&u)
        || (0x09BC..=0x09CD).contains(&u)
        || (0x09D7..=0x09D7).contains(&u)
        || (0x09E2..=0x09E3).contains(&u)
        || (0x0A01..=0x0A03).contains(&u)
        || (0x0A3C..=0x0A51).contains(&u)
        || (0x0A70..=0x0A71).contains(&u)
        || (0x0A75..=0x0A75).contains(&u)
        || (0x0A81..=0x0A83).contains(&u)
        || (0x0ABC..=0x0ACD).contains(&u)
        || (0x0AE2..=0x0AE3).contains(&u)
        || (0x0AFA..=0x0AFF).contains(&u)
        || (0x0B01..=0x0B03).contains(&u)
        || (0x0B3C..=0x0B57).contains(&u)
        || (0x0B62..=0x0B63).contains(&u)
        || (0x0B82..=0x0B82).contains(&u)
        || (0x0BBE..=0x0BCD).contains(&u)
        || (0x0BD7..=0x0BD7).contains(&u)
        || (0x0C00..=0x0C04).contains(&u)
        || (0x0C3C..=0x0C56).contains(&u)
        || (0x0C62..=0x0C63).contains(&u)
        || (0x0C80..=0x0C83).contains(&u)
        || (0x0CBC..=0x0CD6).contains(&u)
        || (0x0CE2..=0x0CE3).contains(&u)
        || (0x0D00..=0x0D04).contains(&u)
        || (0x0D3B..=0x0D57).contains(&u)
        || (0x0D62..=0x0D63).contains(&u)
        || (0x0D81..=0x0D83).contains(&u)
        || (0x0DCA..=0x0DF3).contains(&u)
        || (0x0E31..=0x0E3A).contains(&u)
        || (0x0E47..=0x0E4E).contains(&u)
        || (0x0EB1..=0x0EBC).contains(&u)
        || (0x0EC8..=0x0ECD).contains(&u)
        || (0x0F18..=0x0F19).contains(&u)
        || (0x0F35..=0x0F39).contains(&u)
        || (0x0F71..=0x0F87).contains(&u)
        || (0x0F8D..=0x0FBC).contains(&u)
        || (0x102B..=0x103E).contains(&u)
        || (0x1056..=0x1059).contains(&u)
        || (0x105E..=0x1060).contains(&u)
        || (0x1062..=0x1064).contains(&u)
        || (0x1067..=0x106D).contains(&u)
        || (0x1071..=0x1074).contains(&u)
        || (0x1082..=0x108D).contains(&u)
        || (0x17B4..=0x17D3).contains(&u)
        || (0x17DD..=0x17DD).contains(&u)
        || (0xFE00..=0xFE0F).contains(&u)
}

#[inline]
pub fn is_kinsoku_no_start_line(ch: char) -> bool {
    matches!(
        ch,
        '。' | '，'
            | '、'
            | '；'
            | '：'
            | '？'
            | '！'
            | '）'
            | '」'
            | '』'
            | '】'
            | '》'
            | '〉'
            | '〕'
            | '—'
            | '…'
            | '·'
            | '។'
            | '៕'
            | '၊'
            | '။'
    )
}

#[inline]
fn is_kinsoku_no_end_line(ch: char) -> bool {
    matches!(
        ch,
        '（' | '「' | '『' | '【' | '《' | '〈' | '〔' | '“' | '‘'
    )
}

/// Segmenta un párrafo preservando la atomicidad de *aksharas* `UAX #29` y las prohibiciones *Kinsoku Shori* `UAX #14`.
pub fn tokenize_uax29_akshara_and_kinsoku(text: &str) -> Vec<(String, bool)> {
    let chars: Vec<char> = text.chars().collect();
    let mut raw_units: Vec<(String, bool)> = Vec::new();
    let mut i = 0usize;
    let n = chars.len();

    while i < n {
        let c = chars[i];
        if c.is_whitespace() || c == '\u{200B}' {
            if c != '\u{200B}'
                && let Some(last) = raw_units.last_mut()
            {
                last.1 = true;
            }
            i += 1;
            continue;
        }

        if is_cjk_ideograph_or_kana(c) || is_se_asian_spaceless_base(c) {
            let mut cluster = String::new();
            while i < n && is_preposed_vowel_se_asian(chars[i]) {
                cluster.push(chars[i]);
                i += 1;
            }
            if i < n && !chars[i].is_whitespace() && chars[i] != '\u{200B}' {
                cluster.push(chars[i]);
                i += 1;
            }
            loop {
                while i < n && is_dependent_mark_or_medial(chars[i]) {
                    let prev_was_virama = is_virama_or_subjoiner(chars[i]);
                    cluster.push(chars[i]);
                    i += 1;
                    if prev_was_virama && i < n && !chars[i].is_whitespace() {
                        cluster.push(chars[i]);
                        i += 1;
                    }
                }
                if i < n && is_virama_or_subjoiner(chars[i]) {
                    cluster.push(chars[i]);
                    i += 1;
                    if i < n && !chars[i].is_whitespace() {
                        cluster.push(chars[i]);
                        i += 1;
                        continue;
                    }
                }
                // Coda birmana cerrada con Asat (`U+103A`) sin Virama posterior ni marca Kinzi pendiente
                if i + 1 < n
                    && (0x1000..=0x1021).contains(&(chars[i] as u32))
                    && chars[i + 1] == '\u{103A}'
                {
                    cluster.push(chars[i]);
                    cluster.push(chars[i + 1]);
                    i += 2;
                    while i < n && is_dependent_mark_or_medial(chars[i]) {
                        cluster.push(chars[i]);
                        i += 1;
                    }
                    if i < n && chars[i] == '\u{1039}' {
                        cluster.push(chars[i]);
                        i += 1;
                        if i < n && !chars[i].is_whitespace() {
                            cluster.push(chars[i]);
                            i += 1;
                            continue;
                        }
                    }
                }
                break;
            }
            raw_units.push((cluster, false));
        } else {
            let mut word = String::new();
            while i < n
                && !chars[i].is_whitespace()
                && chars[i] != '\u{200B}'
                && !is_cjk_ideograph_or_kana(chars[i])
                && !is_se_asian_spaceless_base(chars[i])
            {
                word.push(chars[i]);
                i += 1;
            }
            let space_after = i < n && chars[i].is_whitespace() && chars[i] != '\u{200B}';
            raw_units.push((word, space_after));
        }
    }

    let mut merged: Vec<(String, bool)> = Vec::with_capacity(raw_units.len());
    let mut k = 0usize;
    while k < raw_units.len() {
        let (mut tok, mut sp) = raw_units[k].clone();
        while tok.chars().count() == 1
            && tok.chars().next().is_some_and(is_kinsoku_no_end_line)
            && k + 1 < raw_units.len()
        {
            k += 1;
            tok.push_str(&raw_units[k].0);
            sp = raw_units[k].1;
        }
        if tok.chars().all(is_kinsoku_no_start_line)
            && !tok.is_empty()
            && let Some(prev) = merged.last_mut()
        {
            prev.0.push_str(&tok);
            prev.1 = sp;
            k += 1;
            continue;
        }
        merged.push((tok, sp));
        k += 1;
    }
    merged
}

#[inline]
fn shape_token_width_pt(
    rb_face: &rustybuzz::Face<'_>,
    upem: f64,
    font_pt: f64,
    is_rtl: bool,
    tok: &str,
) -> f64 {
    if tok.is_empty() {
        return 0.0;
    }
    let mut ubuf = rustybuzz::UnicodeBuffer::new();
    ubuf.push_str(tok);
    ubuf.set_direction(if is_rtl {
        rustybuzz::Direction::RightToLeft
    } else {
        rustybuzz::Direction::LeftToRight
    });
    let shaped = rustybuzz::shape(rb_face, &[], ubuf);
    let sum_adv: i64 = shaped
        .glyph_positions()
        .iter()
        .map(|p| p.x_advance as i64)
        .sum();
    ((sum_adv as f64) / upem.max(1.0) * font_pt).max(0.25)
}

/// Partición dinámica `Knuth & Plass (1981)` (`Box-Glue-Penalty`, referencia `baskerville/paragraph-breaker`)
/// sobre los avances físicos exactos `GlyphPosition::x_advance` (`hmtx + GPOS` kerning y marcas) en puntos tipográficos.
pub fn compute_knuth_plass_line_breaks_shaper_pt(
    units: &[(String, bool)],
    rb_face: &rustybuzz::Face<'_>,
    upem: f64,
    font_pt: f64,
    is_rtl: bool,
    max_col_width_pt: f64,
    hanging_poetry_indent_pt: f64,
) -> Vec<WrappedLinePlan> {
    if units.is_empty() {
        return vec![WrappedLinePlan {
            text: String::new(),
            is_last_line: true,
            word_gaps: 0,
            natural_width_pt: 0.0,
            is_indented_continuation: false,
        }];
    }
    let n = units.len();
    let max_w = max_col_width_pt.max(48.0);
    let space_w_pt = shape_token_width_pt(rb_face, upem, font_pt, false, " ").max(font_pt * 0.23);
    let max_stretch_per_gap = space_w_pt * 0.65;
    let max_shrink_per_gap = space_w_pt * 0.24;

    let mut box_widths: Vec<f64> = Vec::with_capacity(n);
    for (tok, _) in units {
        box_widths.push(shape_token_width_pt(rb_face, upem, font_pt, is_rtl, tok));
    }

    let mut dp = vec![f64::INFINITY; n + 1];
    let mut next_break = vec![n; n + 1];
    dp[n] = 0.0;

    for i in (0..n).rev() {
        let line_avail = if i > 0 && hanging_poetry_indent_pt > 0.0 {
            (max_w - hanging_poetry_indent_pt).max(36.0)
        } else {
            max_w
        };
        let mut natural_w = 0.0_f64;
        let mut gaps = 0usize;

        for j in i..n {
            if j == i {
                natural_w += box_widths[j];
            } else {
                if units[j - 1].1 {
                    natural_w += space_w_pt;
                    gaps += 1;
                }
                natural_w += box_widths[j];
            }

            let min_possible_w = natural_w - (gaps as f64) * max_shrink_per_gap;
            if min_possible_w > line_avail && j > i {
                break;
            }

            let is_last = j + 1 == n;
            let demerits = if is_last {
                if natural_w > line_avail {
                    let over = natural_w - line_avail;
                    10_000.0 + over * over * 50.0
                } else {
                    0.0
                }
            } else {
                let diff = line_avail - natural_w;
                let ratio = if diff >= 0.0 {
                    let stretch_cap = ((gaps as f64) * max_stretch_per_gap).max(font_pt * 0.6);
                    diff / stretch_cap
                } else {
                    let shrink_cap = ((gaps as f64) * max_shrink_per_gap).max(font_pt * 0.25);
                    diff / shrink_cap
                };
                let badness = (100.0 * ratio.abs().powi(3)).min(100_000.0);
                (1.0 + badness).powi(2)
            };

            let candidate = demerits + dp[j + 1];
            if candidate < dp[i] {
                dp[i] = candidate;
                next_break[i] = j + 1;
            }
        }

        if !dp[i].is_finite() {
            dp[i] = 1_000_000.0 + dp[i + 1];
            next_break[i] = i + 1;
        }
    }

    let mut plans = Vec::new();
    let mut idx = 0usize;
    while idx < n {
        let end = next_break[idx].max(idx + 1).min(n);
        let mut line = String::new();
        let mut nat_w = 0.0_f64;
        let mut gaps = 0usize;
        for pos in idx..end {
            line.push_str(&units[pos].0);
            nat_w += box_widths[pos];
            if pos + 1 < end && units[pos].1 {
                line.push(' ');
                nat_w += space_w_pt;
                gaps += 1;
            }
        }
        plans.push(WrappedLinePlan {
            text: line,
            is_last_line: end == n,
            word_gaps: gaps,
            natural_width_pt: nat_w,
            is_indented_continuation: idx > 0 && hanging_poetry_indent_pt > 0.0,
        });
        idx = end;
    }
    plans
}

/// Partición óptima de párrafo por caracteres promedio (respaldo sin fuente).
pub fn compute_knuth_plass_line_breaks(words: &[&str], target_cpl: usize) -> Vec<String> {
    let pairs: Vec<(String, bool)> = words
        .iter()
        .enumerate()
        .map(|(idx, &w)| (w.to_string(), idx + 1 < words.len()))
        .collect();
    compute_knuth_plass_line_breaks_typed(&pairs, target_cpl)
}

/// Variante consciente de escrituras sin espacios (`join_with_space_after = false` en CJK/SE-Asia).
pub fn compute_knuth_plass_line_breaks_typed(
    units: &[(String, bool)],
    target_cpl: usize,
) -> Vec<String> {
    if units.is_empty() {
        return vec![String::new()];
    }
    let n = units.len();
    let max_width = target_cpl.max(12);
    let mut unit_widths: Vec<usize> = Vec::with_capacity(n);
    for (tok, _) in units {
        let w: usize = tok
            .chars()
            .map(|c| {
                if is_dependent_mark_or_medial(c) {
                    0
                } else if is_cjk_ideograph_or_kana(c) || ('\u{AC00}'..='\u{D7A3}').contains(&c) {
                    2
                } else {
                    1
                }
            })
            .sum();
        unit_widths.push(w.max(1));
    }

    let mut dp = vec![f64::INFINITY; n + 1];
    let mut next_break = vec![n; n + 1];
    dp[n] = 0.0;

    for i in (0..n).rev() {
        let mut line_len = 0usize;
        for j in i..n {
            if j == i {
                line_len += unit_widths[j];
            } else {
                let sep = usize::from(units[j - 1].1);
                line_len += sep + unit_widths[j];
            }
            if line_len > max_width && j > i {
                break;
            }
            let cost = if j == n - 1 {
                0.0
            } else {
                let slack = max_width.saturating_sub(line_len) as f64;
                let ratio = slack / (max_width as f64);
                (ratio * ratio * ratio) * 1000.0 + 1.0
            };
            let candidate = cost + dp[j + 1];
            if candidate < dp[i] {
                dp[i] = candidate;
                next_break[i] = j + 1;
            }
        }
    }

    let mut lines = Vec::new();
    let mut idx = 0usize;
    while idx < n {
        let end = next_break[idx].max(idx + 1).min(n);
        let mut line = String::new();
        let slice = &units[idx..end];
        for (off, (txt, has_space)) in slice.iter().enumerate() {
            line.push_str(txt);
            if off + 1 < slice.len() && *has_space {
                line.push(' ');
            }
        }
        lines.push(line);
        idx = end;
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_myanmar_asat_closes_syllable_instead_of_dragging_next_consonant() {
        assert!(!is_virama_or_subjoiner('\u{103A}'));
        assert!(is_virama_or_subjoiner('\u{1039}'));
        let units = tokenize_uax29_akshara_and_kinsoku("နှုတ်ကပတ်တော်");
        let toks: Vec<&str> = units.iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(toks, vec!["နှုတ်", "က", "ပတ်", "တော်"]);
    }
}
