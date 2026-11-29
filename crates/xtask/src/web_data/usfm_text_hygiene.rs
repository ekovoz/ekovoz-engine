//! Higiene determinista composable de texto USFM para ingesta abierta (`SLICE-EKO-MOD-03`, `SLICE-EKO-ESC-05`).

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HygieneDiagnostics {
    pub bom_stripped: usize,
    pub bridge_markers_normalized: usize,
    pub crossrefs_stripped: usize,
    pub leaks_repaired: usize,
}

/// Limpia marcadores ASCII de nota/referencia filtrados en texto no latino (`mya`, `npi`, `ru`, `ko`, `zh-*`).
pub fn apply_composable_usfm_hygiene(
    lang_code: &str,
    text: &str,
    diag: &mut HygieneDiagnostics,
) -> String {
    let mut s = if text.contains('\u{FEFF}') {
        diag.bom_stripped += text.matches('\u{FEFF}').count();
        text.replace('\u{FEFF}', "")
    } else {
        text.to_string()
    };

    let cleaned_xref = sanitize_ebible_parenthetical_crossrefs(&s);
    if cleaned_xref != s {
        diag.crossrefs_stripped += 1;
        s = cleaned_xref;
    }

    let cleaned_lang = sanitize_non_latin_ascii_leaks(lang_code, &s);
    if cleaned_lang != s {
        diag.leaks_repaired += 1;
        s = cleaned_lang;
    }

    let cleaned_brackets = strip_residual_editorial_square_brackets(&s);
    let trimmed = cleaned_brackets.trim();
    if matches!(trimmed, "-" | "/" | "—" | "–" | "--" | "---") {
        diag.bridge_markers_normalized += 1;
        return "⟦—⟧".to_string();
    }
    trimmed.to_string()
}

/// Descarta notas/coordenadas técnicas entre corchetes (`[32:1]`, `[*...]`, `[...wlc]`),
/// preservando el contenido léxico de interpolaciones editoriales (`[어찌]` -> `어찌`).
pub fn strip_residual_editorial_square_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(lb) = rest.find('[') {
        out.push_str(&rest[..lb]);
        let after = &rest[lb + 1..];
        if let Some(rb) = after.find(']') {
            let inner = after[..rb].trim();
            let is_tech_tag = inner.starts_with('*')
                || inner.ends_with("wlc")
                || inner.starts_with("UNMAPPED:")
                || (inner.contains(':')
                    && inner.chars().any(|c| c.is_ascii_digit())
                    && inner.len() <= 16);
            if !is_tech_tag && !inner.is_empty() {
                out.push_str(inner);
            }
            rest = &after[rb + 1..];
        } else {
            rest = after;
        }
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn map_cyrillic_homoglyph(c: char) -> char {
    match c {
        'o' => 'о',
        'O' => 'О',
        'c' => 'с',
        'C' => 'С',
        'e' | 'é' | 'è' => 'е',
        'E' | 'É' => 'Е',
        'ë' => 'ё',
        'Ë' => 'Ё',
        'a' | 'á' => 'а',
        'A' | 'Á' => 'А',
        'k' => 'к',
        'K' => 'К',
        'p' => 'р',
        'P' => 'Р',
        'x' => 'х',
        'X' => 'Х',
        'B' => 'В',
        'M' => 'М',
        'T' => 'Т',
        'H' => 'Н',
        'y' => 'у',
        _ => c,
    }
}

/// Repara fugas tipográficas y homóglifos ASCII conocidos en corpus `zh-Hans`, `zh-Hant`, `ko`, `ru` y `mya`.
pub fn sanitize_non_latin_ascii_leaks(lang_code: &str, text: &str) -> String {
    if matches!(lang_code, "zh-Hans" | "zh-Hant") && text.contains('\u{2D8D}') {
        return text.replace('\u{2D8D}', "墩");
    }
    if lang_code == "ko" {
        let mut s = text.to_string();
        for pat in ["missing verse", "Missing verse", "MISSING VERSE"] {
            if s.contains(pat) {
                s = s.replace(pat, "⟦—⟧");
            }
        }
        let mut out = String::with_capacity(s.len());
        let mut rest = s.as_str();
        while let Some(lp) = rest.find('(') {
            if let Some(rp_rel) = rest[lp + 1..].find(')') {
                let inner = rest[lp + 1..lp + 1 + rp_rel].trim();
                let is_en_header = inner.bytes().all(|b| b.is_ascii())
                    && inner.chars().any(|c| c.is_ascii_alphabetic());
                if is_en_header {
                    out.push_str(&rest[..lp]);
                    rest = &rest[lp + 1 + rp_rel + 1..];
                    continue;
                }
            }
            out.push_str(&rest[..=lp]);
            rest = &rest[lp + 1..];
        }
        out.push_str(rest);
        return out.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    if lang_code == "ru"
        && text
            .chars()
            .any(|c| c.is_ascii_alphabetic() || ('\u{00C0}'..='\u{024F}').contains(&c))
    {
        return text
            .split(' ')
            .map(|tok| {
                let has_lat = tok
                    .chars()
                    .any(|c| c.is_ascii_alphabetic() || ('\u{00C0}'..='\u{024F}').contains(&c));
                if !has_lat {
                    return tok.to_string();
                }
                let has_cyr = tok.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c));
                let trimmed = tok.trim_matches(|c: char| !c.is_alphanumeric());
                if has_cyr || trimmed == "c" || trimmed == "B" {
                    tok.chars().map(map_cyrillic_homoglyph).collect()
                } else {
                    tok.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    if lang_code == "mya" && text.chars().any(|c| c.is_ascii_alphabetic()) {
        // Limpiar fugas embebidas de referencia/marcador ASCII (ej. `gen 1g`, `g` diacrítico mal codificado)
        // pegadas a sílabas birmanas sin afectar otros idiomas.
        let mut s = text.replace('\u{200B}', " \u{200B}");
        let mut out = Vec::new();
        for tok in s.split(' ') {
            if tok == "gen" {
                continue;
            }
            if tok.starts_with("1g")
                && tok.chars().any(|c| ('\u{1000}'..='\u{109F}').contains(&c))
            {
                let stripped: String = tok
                    .trim_start_matches(|c: char| {
                        c.is_ascii_digit() || matches!(c, 'g' | 'G' | 'e' | 'E')
                    })
                    .to_string();
                if !stripped.is_empty() && stripped != "1g" {
                    out.push(stripped);
                }
                continue;
            }
            let has_myanmar = tok.chars().any(|c| ('\u{1000}'..='\u{109F}').contains(&c));
            if has_myanmar {
                let cleaned_tok: String = tok
                    .replace("gen", "")
                    .replace("1g", "")
                    .chars()
                    .map(|ch| if ch == 'g' || ch == 'G' { '္' } else { ch })
                    .filter(|ch| !ch.is_ascii_alphabetic())
                    .collect();
                out.push(cleaned_tok);
            } else {
                let is_pure_xref_leak = tok
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '.' | '-'))
                    && tok.chars().any(|c| c.is_ascii_alphabetic())
                    && tok.len() <= 5;
                if !is_pure_xref_leak {
                    out.push(tok.to_string());
                }
            }
        }
        s = out.join(" ").replace(" \u{200B}", "\u{200B}");
        return s.trim().to_string();
    }
    if lang_code == "npi" && text.chars().any(|c| c.is_ascii_alphabetic()) {
        // Reparar etiquetas ASCII sueltas de nota al pie pegadas al devanagari (`मB` -> `म`, ` l`, ` s5`).
        return text
            .split_whitespace()
            .filter_map(|tok| {
                if matches!(tok, "l" | "B" | "s5")
                    || (tok.len() <= 3
                        && tok.chars().all(|c| c.is_ascii_alphanumeric())
                        && tok.chars().any(|c| c.is_ascii_alphabetic()))
                {
                    return None;
                }
                let has_deva = tok.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c));
                if has_deva {
                    let cleaned: String =
                        tok.chars().filter(|c| !c.is_ascii_alphabetic()).collect();
                    Some(cleaned)
                } else {
                    Some(tok.to_string())
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    text.to_string()
}

/// Elimina anotaciones paratextuales de referencias cruzadas entre paréntesis con patrón `capítulo:versículo`,
/// manteniendo intactos paréntesis léxicos/explicativos sin coordenada bíblica.
pub fn sanitize_ebible_parenthetical_crossrefs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i].1 == '(' {
            let start_byte = chars[i].0;
            let mut depth = 1usize;
            let mut j = i + 1;
            let mut close_byte = None;
            while j < chars.len() {
                match chars[j].1 {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            close_byte = Some(chars[j].0 + 1);
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if let Some(end_b) = close_byte {
                let inner = &text[start_byte + 1..end_b - 1];
                if crate::invariants::eight_locks::contains_parenthetical_crossref_leak(&format!(
                    "({})",
                    inner
                )) {
                    i = j + 1;
                    continue;
                }
            }
        }
        out.push(chars[i].1);
        i += 1;
    }
    let mut collapsed = String::with_capacity(out.len());
    let mut prev_space = false;
    for ch in out.trim().chars() {
        if ch.is_whitespace() {
            if !prev_space {
                collapsed.push(' ');
                prev_space = true;
            }
        } else {
            if prev_space && matches!(ch, ',' | '.' | ';' | ':' | '।' | '?' | '!') {
                collapsed.pop();
            }
            collapsed.push(ch);
            prev_space = false;
        }
    }
    collapsed
}

#[cfg(test)]
mod tests {
    use super::{
        HygieneDiagnostics, apply_composable_usfm_hygiene, sanitize_ebible_parenthetical_crossrefs,
        sanitize_non_latin_ascii_leaks, strip_residual_editorial_square_brackets,
    };

    #[test]
    fn test_mod03_strips_crossrefs_and_preserves_genuine_parentheses() {
        let dirty_hi = "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की। (इब्रा. 1:10, इब्रा. 11:3)";
        let clean_hi = sanitize_ebible_parenthetical_crossrefs(dirty_hi);
        assert_eq!(clean_hi, "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।");
        let genuine_pt = "vinte geras (o siclo tem vinte geras) será o vosso siclo.";
        assert_eq!(
            sanitize_ebible_parenthetical_crossrefs(genuine_pt),
            genuine_pt
        );
    }

    #[test]
    fn test_mod03_strips_tech_brackets_and_repairs_ascii_leaks() {
        assert_eq!(
            strip_residual_editorial_square_brackets("[*nota] [32:1] [어찌] слово"),
            "어찌 слово"
        );
        assert_eq!(
            sanitize_non_latin_ascii_leaks("ru", "сoюз c миp"),
            "союз с мир"
        );
        assert_eq!(sanitize_non_latin_ascii_leaks("mya", "မြန်gမာ"), "မြန်္မာ");
        assert_eq!(
            sanitize_non_latin_ascii_leaks("ko", "태초에 (I Samuel 129) missing verse"),
            "태초에 ⟦—⟧"
        );
    }

    #[test]
    fn test_esc05_composable_hygiene_repairs_nld_bom_mya_npi_and_bridge_markers() {
        let mut diag = HygieneDiagnostics::default();
        assert_eq!(
            apply_composable_usfm_hygiene("nld", "\u{FEFF}En God zeide", &mut diag),
            "En God zeide"
        );
        assert_eq!(diag.bom_stripped, 1);
        assert_eq!(
            apply_composable_usfm_hygiene("mya", "ငါ၏ gen 1gဇနီး ဖြစ်", &mut diag),
            "ငါ၏ ဇနီး ဖြစ်"
        );
        assert_eq!(
            apply_composable_usfm_hygiene("npi", "त्यसको मB पिउनेछैनन् l s5", &mut diag),
            "त्यसको म पिउनेछैनन्"
        );
        assert_eq!(
            apply_composable_usfm_hygiene("hat", " - ", &mut diag),
            "⟦—⟧"
        );
        assert_eq!(apply_composable_usfm_hygiene("hrv", "/", &mut diag), "⟦—⟧");
        assert_eq!(diag.bridge_markers_normalized, 2);
    }
}
