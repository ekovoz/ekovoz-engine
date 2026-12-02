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
    if s.contains('\u{2236}') {
        s = s.replace('\u{2236}', ":");
        diag.leaks_repaired += 1;
    }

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

    let cleaned_lossless = apply_lossless_typographic_normalizations(lang_code, &s);
    if cleaned_lossless != s {
        diag.leaks_repaired += 1;
        s = cleaned_lossless;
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
        // Limpiar fugas embebidas de referencia/marcador ASCII (ej. `ငါ\u{200B}၏\u{200B}gen 1gဇနီး`,
        // `g` diacrítico mal codificado) pegadas a `\u{200B}` o sílabas birmanas sin afectar otros idiomas.
        let mut s = text.replace('\u{200B}', " \u{200B} ");
        let mut out = Vec::new();
        for tok in s.split_whitespace() {
            let pure = tok.trim_matches('\u{200B}');
            if pure == "gen" || (pure.chars().all(|c| c.is_ascii_alphanumeric()) && pure.len() <= 5 && pure.chars().any(|c| c.is_ascii_alphabetic())) {
                continue;
            }
            if pure.chars().any(|c| ('\u{1000}'..='\u{109F}').contains(&c)) {
                let cleaned_tok: String = tok
                    .replace("gen", "")
                    .replace("1g", "")
                    .chars()
                    .map(|ch| if ch == 'g' || ch == 'G' { '္' } else { ch })
                    .filter(|ch| !ch.is_ascii_alphabetic())
                    .collect();
                if !cleaned_tok.trim_matches('\u{200B}').is_empty() {
                    out.push(cleaned_tok);
                }
            } else {
                out.push(tok.to_string());
            }
        }
        s = out.join(" ").replace(" \u{200B} ", "\u{200B}").replace(" \u{200B}", "\u{200B}");
        return s.trim().to_string();
    }
    if lang_code == "pan"
        && text.chars().any(|c| ('\u{0A00}'..='\u{0A7F}').contains(&c))
        && text.chars().any(|c| c.is_ascii_alphabetic())
    {
        // Reparar OCR clásico de danda `'।'` (`U+0964`) como `'l'`/`'I'` aislado o pegado tras vocal Gurmukhi (`pan GEN.19.8`, `EXO.17.5`, `1KI.10.27`).
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len() + 8);
        for i in 0..chars.len() {
            let ch = chars[i];
            let prev_ascii_alpha = i > 0 && chars[i - 1].is_ascii_alphabetic();
            let next_ascii_alpha = i + 1 < chars.len() && chars[i + 1].is_ascii_alphabetic();
            if matches!(ch, 'l' | 'I') && !prev_ascii_alpha && !next_ascii_alpha {
                out.push('।');
                if let Some(&nxt) = chars.get(i + 1)
                    && !nxt.is_whitespace()
                    && !matches!(nxt, ',' | '.' | ';' | ':' | '?' | '!' | ')' | '।')
                {
                    out.push(' ');
                }
                continue;
            }
            if ch.is_ascii_alphabetic() && !prev_ascii_alpha && !next_ascii_alpha {
                let adj_guru = (i > 0 && ('\u{0A00}'..='\u{0A7F}').contains(&chars[i - 1]))
                    || (i + 1 < chars.len()
                        && ('\u{0A00}'..='\u{0A7F}').contains(&chars[i + 1]));
                if adj_guru {
                    // Descartar llamador aislado de nota al pie pegado a Gurmukhi (ej. `bਜਾਂ` en `pan JOB.41.1`).
                    continue;
                }
            }
            out.push(ch);
        }
        return out.split_whitespace().collect::<Vec<_>>().join(" ");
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

fn transliterate_hebrew_acrostic_token(tok: &str) -> Option<&'static str> {
    match tok {
        "א" => Some("Alef"),
        "ב" | "בּ" => Some("Bet"),
        "ג" => Some("Gimel"),
        "ד" => Some("Dalet"),
        "ה" => Some("He"),
        "ו" => Some("Vav"),
        "ז" => Some("Zayin"),
        "ח" => Some("Het"),
        "ט" => Some("Tet"),
        "י" => Some("Yod"),
        "כ" | "ך" => Some("Kaf"),
        "ל" => Some("Lamed"),
        "מ" => Some("Mem"),
        "נ" => Some("Nun"),
        "ס" => Some("Samekh"),
        "ע" => Some("Ayin"),
        "פ" | "פּ" => Some("Pe"),
        "צ" | "ץ" => Some("Tsadi"),
        "ק" => Some("Qof"),
        "ר" => Some("Resh"),
        "ש" => Some("Shin"),
        "ת" => Some("Tav"),
        "לופ" => Some("Pol"),
        _ => None,
    }
}

/// Normalizaciones tipográficas 100% lossless (`D11-DESB`, `D12-DESB`):
/// - `U+2212` ('−' signo menos tipográfico, ej. `hoy DAN.3.23`) -> `-`
/// - `U+00D7` ('×' signo multiplicación entre dígitos, ej. `sav MAT.18.22` `70×7`) -> `x`
/// - `U+0510` ('Ԑ' cirílico confusable en texto latino africano, ej. `yns MAT.16.14`) -> `Ɛ` (`U+0190`)
/// - Acrósticos hebreos en `tdx` Salmos (`א..ת` -> `Alef..Tav`) y firma `לופ` -> `Pol` (`1CO.16.21`)
/// - Invariante estricto `D12-DESB`: JAMÁS muta ni borra codepoints PUA (`U+E000..=U+F8FF`).
pub fn apply_lossless_typographic_normalizations(lang_code: &str, text: &str) -> String {
    let mut s = if text.contains('\u{2212}') {
        text.replace('\u{2212}', "-")
    } else {
        text.to_string()
    };

    if s.contains('\u{00D7}') {
        let chars: Vec<char> = s.chars().collect();
        let mut out = String::with_capacity(s.len());
        for i in 0..chars.len() {
            if chars[i] == '\u{00D7}' {
                let adj_digit = (i > 0 && chars[i - 1].is_ascii_digit())
                    || (i + 1 < chars.len() && chars[i + 1].is_ascii_digit());
                if adj_digit {
                    out.push('x');
                    continue;
                }
            }
            out.push(chars[i]);
        }
        s = out;
    }

    if s.contains('\u{0510}')
        && (lang_code == "yns" || s.chars().any(|c| c.is_ascii_alphabetic()))
    {
        s = s.replace('\u{0510}', "\u{0190}");
    }

    if lang_code == "lit" {
        s = s
            .replace('\u{039F}', "O")
            .replace('\u{0399}', "I")
            .replace('\u{039D}', "N")
            .replace('\u{039C}', "M")
            .replace('\u{0391}', "A")
            .replace('\u{03A4}', "T")
            .replace('\u{03BF}', "o")
            .replace(['\u{231C}', '\u{231D}'], "");
    }

    if lang_code == "rmy" {
        s = s.replace('\u{043E}', "o").replace('\u{0435}', "e");
    }

    if lang_code == "mai" {
        // Typo único gujarati anusvara (U+0A82) por devanagari anusvara (U+0902) en EXO.35.17
        s = s.replace('\u{0A82}', "\u{0902}");
    }

    if lang_code == "nme" {
        s = s
            .replace('\u{0440}', "p")
            .replace('\u{0435}', "e")
            .replace('\u{0430}', "a")
            .replace('\u{0441}', "c")
            .replace('\u{0421}', "C")
            .replace('\u{0422}', "T")
            .replace('\u{2006}', " ")
            .replace('\u{02BB}', "'");
    }

    if lang_code == "tdx" && s.chars().any(|c| ('\u{0590}'..='\u{05FF}').contains(&c)) {
        s = s
            .split_whitespace()
            .map(|tok| transliterate_hebrew_acrostic_token(tok).unwrap_or(tok))
            .collect::<Vec<_>>()
            .join(" ");
    }

    s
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
                // Solo podar el paréntesis exterior completo cuando NO contiene paréntesis anidados ni supera 240 chars
                // (cubre `hin2017 LEV.19.18` 101 chars y `beo MRK.16.8` 112 chars, preservando `nld HEB.7.21`).
                if !inner.contains('(')
                    && inner.chars().count() <= 240
                    && crate::invariants::eight_locks::contains_parenthetical_crossref_leak(&format!(
                        "({})",
                        inner
                    ))
                {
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

    #[test]
    fn test_hrv06_hygiene_preserves_nld_heb7_21_cleans_mya_rut4_10_and_normalizes_npi_colon() {
        let mut diag = HygieneDiagnostics::default();
        let nld_heb7_21 = "(7:20) (want genen zijn wel zonder eedzwering priesters geworden; (7:21) Maar Deze met eedzwering, door Dien, Die tot Hem gezegd heeft).";
        let cleaned_nld = apply_composable_usfm_hygiene("nld", nld_heb7_21, &mut diag);
        assert!(
            cleaned_nld.contains("Maar Deze met eedzwering"),
            "nld HEB.7.21 narrative must survive intact, got: {}",
            cleaned_nld
        );
        let mya_rut4_10 = "ငါ\u{200B}၏\u{200B}gen 1gဇနီး";
        let cleaned_mya = apply_composable_usfm_hygiene("mya", mya_rut4_10, &mut diag);
        assert!(
            !cleaned_mya.chars().any(|c| c.is_ascii_alphabetic()),
            "mya RUT.4.10 must contain zero ASCII letters, got: {}",
            cleaned_mya
        );
        let npi_act2_22 = "यी वचनहरू सुन्\u{200D}नुहोस्∶ परमेश्\u{200D}वरले";
        let cleaned_npi = apply_composable_usfm_hygiene("npi", npi_act2_22, &mut diag);
        assert!(!cleaned_npi.contains('\u{2236}'));
        assert!(cleaned_npi.contains(':'));
    }

    #[test]
    fn test_hrv2_10_pan_gurmukhi_danda_repaired_and_cdz_veto_preserved() {
        let mut diag = HygieneDiagnostics::default();
        let pan_gen19_8 = "ਵੇਖੋ ਮੇਰੀਆਂ ਦੋ ਧੀਆਂ ਹਨ, ਜਿਨ੍ਹਾਂ ਨੇ ਕਿਸੇ ਮਨੁੱਖ ਨਾਲ ਸੰਗ ਨਹੀਂ ਕੀਤਾ l ਮੈਂ ਉਨ੍ਹਾਂ ਨੂੰ";
        let cleaned_pan = apply_composable_usfm_hygiene("pan", pan_gen19_8, &mut diag);
        assert!(
            !cleaned_pan.chars().any(|c| c.is_ascii_alphabetic()),
            "pan GEN.19.8 must repair standalone 'l' to Gurmukhi danda '।', got: {}",
            cleaned_pan
        );
        assert!(cleaned_pan.contains('।'));

        let pan_attached = "ਢੇਰਾਂ ਦੇ ਢੇਰ ਮਿਲਦੀ ਹੈl";
        let cleaned_attached = apply_composable_usfm_hygiene("pan", pan_attached, &mut diag);
        assert_eq!(cleaned_attached, "ਢੇਰਾਂ ਦੇ ਢੇਰ ਮਿਲਦੀ ਹੈ।");

        let pan_job41_1 = "bਜਾਂ ਡੋਰੀ ਨਾਲ ਉਹ ਦੀ ਜੀਭ ਨੂੰ ਦਬਾ ਸਕਦਾ ਹੈਂ?";
        let cleaned_job41 = apply_composable_usfm_hygiene("pan", pan_job41_1, &mut diag);
        assert_eq!(cleaned_job41, "ਜਾਂ ਡੋਰੀ ਨਾਲ ਉਹ ਦੀ ਜੀਭ ਨੂੰ ਦਬਾ ਸਕਦਾ ਹੈਂ?");

        let cdz_luk1_53 = "কাই/kateye";
        let cleaned_cdz = apply_composable_usfm_hygiene("cdz", cdz_luk1_53, &mut diag);
        assert!(
            cleaned_cdz.contains("/kateye"),
            "Real upstream untranslated defect in cdz LUK.1.53 must remain unmasked for quarantine veto, got: {}",
            cleaned_cdz
        );
    }

    #[test]
    fn test_d10_d12_desb_hin2017_beo_lossless_rescues_and_ethiopic_pua_preservation() {
        let mut diag = HygieneDiagnostics::default();

        // SLICE-EKO-DESB-09: hin2017 LEV.19.18 (101 chars entre paréntesis) y beo MRK.16.8 (112 chars)
        let hin_lev19_18 = "मैं यहोवा हूँ। (मत्ती 5:43, मत्ती 19:19, मत्ती 22:39, मर. 12:31,33, लूका 10:27, रोम. 12:19, रोम. 13:9, गला. 5:14, याकू. 2:8)";
        let clean_hin = apply_composable_usfm_hygiene("hi", hin_lev19_18, &mut diag);
        assert_eq!(clean_hin, "मैं यहोवा हूँ।");

        let beo_mrk16_8 = "Ilia da beda:iba:le, eno dunuma hame sia:i. (Maga 16:9-20 da musa:dafa meloa dedei amo ganodini hame dedene legei. Amabela:? Eno dunu da fa:no amo meloa dedebela:?)";
        let clean_beo = apply_composable_usfm_hygiene("beo", beo_mrk16_8, &mut diag);
        assert_eq!(clean_beo, "Ilia da beda:iba:le, eno dunuma hame sia:i.");

        // SLICE-EKO-DESB-10: hoy (U+2212), sav (U+00D7), yns (U+0510), tdx (acróstico/1CO)
        let clean_hoy = apply_composable_usfm_hygiene("hoy", "मुरू मंळसागोळ\u{2212}शद्रक", &mut diag);
        assert_eq!(clean_hoy, "मुरू मंळसागोळ-शद्रक");

        let clean_sav = apply_composable_usfm_hygiene("sav", "waas yasna-kanak (70\u{00D7}7).", &mut diag);
        assert_eq!(clean_sav, "waas yasna-kanak (70x7).");

        let clean_yns = apply_composable_usfm_hygiene("yns", "bumwɛy naa \u{0510}li", &mut diag);
        assert_eq!(clean_yns, "bumwɛy naa \u{0190}li");

        let clean_tdx = apply_composable_usfm_hygiene("tdx", "ל Misongo; Anoniako: לופ", &mut diag);
        assert_eq!(clean_tdx, "Lamed Misongo; Anoniako: Pol");

        // SLICE-EKO-DESB-11: Invariante anti-strip PUA (Ethiopic gmv/gof jamás pierde codepoints PUA)
        let pua_sample = "\u{E2FA}\u{E2FD} በመጀመሪያ";
        let kept_pua = apply_composable_usfm_hygiene("gmv", pua_sample, &mut diag);
        assert_eq!(kept_pua, pua_sample);

        // SLICE-EKO-HRV3-06: Rescate homóglifos de teclado Latn sin tocar PUA (lit griego, rmy cirílico)
        assert_eq!(
            apply_composable_usfm_hygiene("lit", "\u{039F} j\u{03BF}s \u{0399}r \u{0391}\u{03A4}\u{039D}\u{039C} \u{231C}nors\u{231D}", &mut diag),
            "O jos Ir ATNM nors"
        );
        assert_eq!(
            apply_composable_usfm_hygiene("rmy", "k\u{043E}r \u{0435}k", &mut diag),
            "kor ek"
        );
        assert_eq!(
            apply_composable_usfm_hygiene("mai", "चा\u{0A82}ड़ि", &mut diag),
            "चा\u{0902}ड़ि"
        );
        assert_eq!(
            apply_composable_usfm_hygiene("nme", "Pecu \u{0440}\u{0435}u \u{0421}ine\u{2006}\u{02BB}Ih", &mut diag),
            "Pecu peu Cine 'Ih"
        );
    }
}
