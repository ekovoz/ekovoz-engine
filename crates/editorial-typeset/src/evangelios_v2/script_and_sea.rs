//! Detector Unicode `UAX #24` directo sobre el texto decodificado (`512` chars)
//! y autómata determinista de segmentación silábica SE-Asia (`~3 KB`, `0` diccionarios ICU).
//!
//! Referencias homologadas (`ARB-EVA-32`):
//! - `kalixlouiis/mm-syllable` (`Mymr`: Virama `U+1039`, Asat `U+103A`, sufijos pegajosos y `ဿ`)
//! - `sadafakhan/thai-syllable-breaker` + `byu-matrix-lab/lao2ipa` (`Thai`/`Laoo` FSA `10` estados)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveMarksMode {
    Ltr,
    ArabicRtl,
    HebrewRtl,
}

impl ActiveMarksMode {
    pub fn unicode_marks(self) -> [&'static str; 3] {
        match self {
            Self::Ltr => ["★", "?", "→"],
            Self::ArabicRtl => ["★", "؟", "←"],
            Self::HebrewRtl => ["★", "?", "←"],
        }
    }

    #[inline]
    pub fn is_rtl(self) -> bool {
        !matches!(self, Self::Ltr)
    }
}

#[inline]
fn classify_char_iso15924(ch: char) -> Option<&'static str> {
    let u = ch as u32;
    if (0x0041..=0x005A).contains(&u)
        || (0x0061..=0x007A).contains(&u)
        || (0x00C0..=0x024F).contains(&u)
        || (0x1E00..=0x1EFF).contains(&u)
    {
        Some("Latn")
    } else if (0x0370..=0x03FF).contains(&u) || (0x1F00..=0x1FFF).contains(&u) {
        Some("Grek")
    } else if (0x0400..=0x052F).contains(&u) {
        Some("Cyrl")
    } else if (0x0530..=0x058F).contains(&u) {
        Some("Armn")
    } else if (0x0590..=0x05FF).contains(&u) {
        Some("Hebr")
    } else if (0x0600..=0x06FF).contains(&u)
        || (0x0750..=0x077F).contains(&u)
        || (0x08A0..=0x08FF).contains(&u)
    {
        Some("Arab")
    } else if (0x0700..=0x074F).contains(&u) {
        Some("Syrc")
    } else if (0x0780..=0x07BF).contains(&u) {
        Some("Thaa")
    } else if (0x07C0..=0x07FF).contains(&u) {
        Some("Nkoo")
    } else if (0x0900..=0x097F).contains(&u) {
        Some("Deva")
    } else if (0x0980..=0x09FF).contains(&u) {
        Some("Beng")
    } else if (0x0A00..=0x0A7F).contains(&u) {
        Some("Guru")
    } else if (0x0A80..=0x0AFF).contains(&u) {
        Some("Gujr")
    } else if (0x0B00..=0x0B7F).contains(&u) {
        Some("Orya")
    } else if (0x0B80..=0x0BFF).contains(&u) {
        Some("Taml")
    } else if (0x0C00..=0x0C7F).contains(&u) {
        Some("Telu")
    } else if (0x0C80..=0x0CFF).contains(&u) {
        Some("Knda")
    } else if (0x0D00..=0x0D7F).contains(&u) {
        Some("Mlym")
    } else if (0x0D80..=0x0DFF).contains(&u) {
        Some("Sinh")
    } else if (0x0E00..=0x0E7F).contains(&u) {
        Some("Thai")
    } else if (0x0E80..=0x0EFF).contains(&u) {
        Some("Laoo")
    } else if (0x0F00..=0x0FFF).contains(&u) {
        Some("Tibt")
    } else if (0x1000..=0x109F).contains(&u) || (0xAA60..=0xAA7F).contains(&u) {
        Some("Mymr")
    } else if (0x10A0..=0x10FF).contains(&u) {
        Some("Geor")
    } else if (0x1200..=0x137F).contains(&u) {
        Some("Ethi")
    } else if (0x1780..=0x17FF).contains(&u) {
        Some("Khmr")
    } else if (0x2D30..=0x2D7F).contains(&u) {
        Some("Tfng")
    } else if (0x3040..=0x30FF).contains(&u) {
        Some("Jpan")
    } else if (0xAC00..=0xD7AF).contains(&u) || (0x1100..=0x11FF).contains(&u) {
        Some("Hang")
    } else if (0x4E00..=0x9FFF).contains(&u) || (0x3400..=0x4DBF).contains(&u) {
        Some("Hans")
    } else {
        None
    }
}

/// Detecta la escritura real `UAX #24` inspeccionando hasta `512` caracteres alfabéticos.
/// Corrige en tiempo de ejecución los metadatos erróneos (`ydd`, `uig`, `dnv` y `16` índicas).
pub fn detect_script_uax24(sample: &str) -> &'static str {
    let mut counts: [(&'static str, usize); 29] = [
        ("Latn", 0),
        ("Grek", 0),
        ("Cyrl", 0),
        ("Armn", 0),
        ("Hebr", 0),
        ("Arab", 0),
        ("Syrc", 0),
        ("Thaa", 0),
        ("Nkoo", 0),
        ("Deva", 0),
        ("Beng", 0),
        ("Guru", 0),
        ("Gujr", 0),
        ("Orya", 0),
        ("Taml", 0),
        ("Telu", 0),
        ("Knda", 0),
        ("Mlym", 0),
        ("Sinh", 0),
        ("Thai", 0),
        ("Laoo", 0),
        ("Tibt", 0),
        ("Mymr", 0),
        ("Geor", 0),
        ("Ethi", 0),
        ("Khmr", 0),
        ("Tfng", 0),
        ("Jpan", 0),
        ("Hang", 0),
    ];
    let mut hans_count = 0usize;
    let mut sampled = 0usize;

    for ch in sample.chars() {
        if let Some(code) = classify_char_iso15924(ch) {
            if code == "Hans" {
                hans_count += 1;
            } else if let Some(slot) = counts.iter_mut().find(|(k, _)| *k == code) {
                slot.1 += 1;
            }
            sampled += 1;
            if sampled >= 512 {
                break;
            }
        }
    }

    let jpan_count = counts.iter().find(|(k, _)| *k == "Jpan").map_or(0, |x| x.1);
    let mut best_code = "Latn";
    let mut best_val = 0usize;
    for &(code, val) in &counts {
        if val > best_val {
            best_val = val;
            best_code = code;
        }
    }
    if hans_count > best_val {
        if jpan_count > 0 {
            return "Jpan";
        }
        return "Hans";
    }
    best_code
}

#[inline]
pub fn is_rtl_script(script: &str) -> bool {
    matches!(script, "Arab" | "Aran" | "Hebr" | "Syrc" | "Thaa" | "Nkoo")
}

#[inline]
pub fn supports_drop_cap(script: &str) -> bool {
    matches!(script, "Latn" | "Cyrl" | "Grek")
}

#[inline]
pub fn active_marks_mode(script: &str) -> ActiveMarksMode {
    match script {
        "Arab" | "Aran" => ActiveMarksMode::ArabicRtl,
        "Hebr" | "Syrc" | "Thaa" | "Nkoo" => ActiveMarksMode::HebrewRtl,
        _ => ActiveMarksMode::Ltr,
    }
}

/// Prioridad BCP-47 determinista: corrige `zh-Hant`/`zh-TW`/`zh-HK`/`zh-MO` -> `Hant` (`D-L06`),
/// manteniendo `ur` en `Arab` (`NotoSansArabic`, dígitos `۰۱۲۳` con interlínea `1.46×`).
#[inline]
pub fn resolve_bcp47_script_override(lang_code: &str, uax_script: &'static str) -> &'static str {
    let norm = lang_code.trim().to_ascii_lowercase().replace('_', "-");
    if matches!(uax_script, "Hans" | "Hant")
        && (norm == "zh-hant"
            || norm.starts_with("zh-hant-")
            || matches!(norm.as_str(), "zh-tw" | "zh-hk" | "zh-mo"))
    {
        return "Hant";
    }
    uax_script
}

#[inline]
fn localized_digit_zero_cp(script: &str, eastern_arabic: bool) -> Option<u32> {
    match script {
        "Arab" => Some(if eastern_arabic { 0x06F0 } else { 0x0660 }),
        "Deva" => Some(0x0966),
        "Beng" => Some(0x09E6),
        "Gujr" => Some(0x0AE6),
        "Taml" => Some(0x0BE6),
        "Telu" => Some(0x0C66),
        "Knda" => Some(0x0CE6),
        "Mlym" => Some(0x0D66),
        "Mymr" => Some(0x1040),
        "Thai" => Some(0x0E50),
        "Laoo" => Some(0x0ED0),
        _ => None,
    }
}

/// Convierte dígitos ASCII (`0–9`) a los dígitos nativos de la escritura (`Arab/Deva/Beng/Gujr/Taml/Telu/Knda/Mlym/Mymr/Thai/Laoo`).
/// Para `Arab`, `eastern_arabic == true` (`fa`, `ur`, `pes`, `prs`) selecciona Unicode `0x06F0` (`۰۱۲۳`).
pub fn format_localized_digits_for_lang(raw: &str, script: &str, eastern_arabic: bool) -> String {
    let Some(base) = localized_digit_zero_cp(script, eastern_arabic) else {
        return raw.to_string();
    };
    let mut out = String::with_capacity(raw.len() * 2);
    for ch in raw.chars() {
        if let Some(d) = ch.to_digit(10)
            && let Some(loc_ch) = char::from_u32(base + d)
        {
            out.push(loc_ch);
        } else {
            out.push(ch);
        }
    }
    out
}

/// Indica si el código de idioma usa dígitos árabes orientales (`۰۱۲۳`, `0x06F0`) sobre escritura `Arab`.
#[inline]
pub fn uses_eastern_arabic_digits(lang_code: &str) -> bool {
    let base = lang_code.trim().split(['-', '_']).next().unwrap_or("");
    matches!(base.to_ascii_lowercase().as_str(), "fa" | "ur" | "pes" | "prs")
}

/// Convierte dígitos ASCII (`0–9`) a los dígitos nativos de la escritura (`Arab/Deva/Beng/Mymr/Thai/Laoo`).
pub fn format_localized_digits(raw: &str, script: &str) -> String {
    format_localized_digits_for_lang(raw, script, false)
}

/// Variante segura `0 .notdef` dependiente de idioma (`D-L07`):
/// verifica únicamente que la fuente activa cubra los glifos de los dígitos nativos sustituidos
/// (sin bloquear la localización por puntuación o etiquetas latinas que se resuelven en `/F2` fallback).
pub fn format_localized_digits_checked_for_lang(
    raw: &str,
    script: &str,
    eastern_arabic: bool,
    slot: &crate::evangelios_v2::layout::ActiveFontSlot<'_>,
) -> String {
    let Some(base) = localized_digit_zero_cp(script, eastern_arabic) else {
        return raw.to_string();
    };
    let candidate = format_localized_digits_for_lang(raw, script, eastern_arabic);
    if candidate == raw {
        return raw.to_string();
    }
    let digits_ok = (0..=9u32).filter_map(|d| char::from_u32(base + d)).all(|dc| {
        !candidate.contains(dc) || slot.ttf.glyph_index(dc).is_some_and(|g| g.0 != 0)
    });
    if digits_ok {
        candidate
    } else {
        raw.to_string()
    }
}

/// Variante segura `0 .notdef`: localiza dígitos solo si la fuente activa mapea esos glifos.
pub fn format_localized_digits_checked(
    raw: &str,
    script: &str,
    slot: &crate::evangelios_v2::layout::ActiveFontSlot<'_>,
) -> String {
    format_localized_digits_checked_for_lang(raw, script, false, slot)
}

#[inline]
fn is_myanmar_consonant(c: char) -> bool {
    let u = c as u32;
    (0x1000..=0x1021).contains(&u)
}

#[inline]
fn is_myanmar_special_starter(c: char) -> bool {
    let u = c as u32;
    (0x1023..=0x102A).contains(&u)
        || matches!(u, 0x104E | 0x104A | 0x104B)
        || (0x1040..=0x1049).contains(&u)
}

#[inline]
fn is_myanmar_sticky_suffix(s: &str) -> bool {
    let trimmed = s.trim_end();
    matches!(trimmed, "င့်" | "ည့်" | "န့်" | "မ့်" | "ယ့်") || trimmed.starts_with('ဿ')
}

/// Segmentación birmana por reglas deterministas (`kalixlouiis/mm-syllable`).
/// Preserva espacios explícitos adjuntando un espacio final a la sílaba precedente cuando existen en el texto.
fn segment_myanmar_syllables(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut raw: Vec<String> = Vec::new();
    let mut cur = String::new();

    for i in 0..n {
        let ch = chars[i];
        if ch.is_whitespace() {
            if !cur.is_empty() {
                cur.push(' ');
                raw.push(core::mem::take(&mut cur));
            } else if let Some(last) = raw.last_mut()
                && !last.ends_with(' ')
            {
                last.push(' ');
            }
            continue;
        }
        let prev_virama = i > 0 && chars[i - 1] == '\u{1039}';
        let next_kills = i + 1 < n && matches!(chars[i + 1], '\u{103A}' | '\u{1039}');
        let starts_syllable = (is_myanmar_consonant(ch) && !prev_virama && !next_kills)
            || is_myanmar_special_starter(ch);

        if starts_syllable && !cur.is_empty() {
            raw.push(core::mem::take(&mut cur));
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        raw.push(cur);
    }

    let mut out: Vec<String> = Vec::with_capacity(raw.len());
    let mut idx = 0usize;
    while idx < raw.len() {
        if idx + 1 < raw.len() && is_myanmar_sticky_suffix(&raw[idx + 1]) {
            let mut merged = raw[idx].trim_end().to_string();
            merged.push_str(&raw[idx + 1]);
            out.push(merged);
            idx += 2;
        } else {
            out.push(raw[idx].clone());
            idx += 1;
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaiClass {
    V1Preposed,
    C1Consonant,
    C2Cluster,
    V2Mark,
    Tone,
    V3Follow,
    C3Final,
    Other,
}

fn classify_thai_or_lao(ch: char) -> TaiClass {
    let u = ch as u32;
    if (0x0E40..=0x0E44).contains(&u) || (0x0EC0..=0x0EC4).contains(&u) {
        return TaiClass::V1Preposed;
    }
    if (0x0E48..=0x0E4B).contains(&u) || (0x0EC8..=0x0ECB).contains(&u) {
        return TaiClass::Tone;
    }
    if matches!(
        u,
        0x0E31 | 0x0E34..=0x0E3A | 0x0E47 | 0x0E4C..=0x0E4E
            | 0x0EB1 | 0x0EB4..=0x0EBC | 0x0ECC..=0x0ECD
    ) {
        return TaiClass::V2Mark;
    }
    if matches!(u, 0x0E30 | 0x0E32 | 0x0E33 | 0x0EB0 | 0x0EB2 | 0x0EB3) {
        return TaiClass::V3Follow;
    }
    if matches!(u, 0x0E23 | 0x0E25 | 0x0E27 | 0x0EA3 | 0x0EA5 | 0x0EA7) {
        return TaiClass::C2Cluster;
    }
    if matches!(
        u,
        0x0E07 | 0x0E08 | 0x0E0A | 0x0E0D | 0x0E13 | 0x0E14 | 0x0E15 | 0x0E16 | 0x0E17 | 0x0E19
            | 0x0E1A | 0x0E1B | 0x0E1E | 0x0E1F | 0x0E21 | 0x0E22 | 0x0E28 | 0x0E29 | 0x0E2A
            | 0x0E81 | 0x0E87 | 0x0E94 | 0x0E99 | 0x0E9A | 0x0EA1 | 0x0EBD
    ) {
        return TaiClass::C3Final;
    }
    if (0x0E01..=0x0E2E).contains(&u) || (0x0E81..=0x0EAE).contains(&u) {
        return TaiClass::C1Consonant;
    }
    TaiClass::Other
}

/// FSA fonotáctico de `10` estados para tailandés y laosiano (`sadafakhan/thai-syllable-breaker` + `lao2ipa`).
fn segment_thai_or_lao_syllables(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut state: u8 = 0;

    for ch in text.chars() {
        if ch.is_whitespace() {
            if !cur.is_empty() {
                cur.push(' ');
                out.push(core::mem::take(&mut cur));
            } else if let Some(last) = out.last_mut()
                && !last.ends_with(' ')
            {
                last.push(' ');
            }
            state = 0;
            continue;
        }
        let cat = classify_thai_or_lao(ch);
        if cat == TaiClass::Other {
            if !cur.is_empty() {
                out.push(core::mem::take(&mut cur));
            }
            out.push(ch.to_string());
            state = 0;
            continue;
        }

        let next_state = match (state, cat) {
            (0, TaiClass::V1Preposed) => 1,
            (0, TaiClass::C1Consonant | TaiClass::C2Cluster | TaiClass::C3Final) => 2,
            (1, TaiClass::C1Consonant | TaiClass::C2Cluster | TaiClass::C3Final) => 2,
            (1, TaiClass::V1Preposed) => 7,
            (2, TaiClass::C2Cluster) => 3,
            (2, TaiClass::V2Mark) => 4,
            (2, TaiClass::Tone) => 5,
            (2, TaiClass::V3Follow) => 6,
            (2, TaiClass::C3Final) => 9,
            (2, TaiClass::V1Preposed) => 7,
            (2, TaiClass::C1Consonant) => 8,
            (3, TaiClass::V2Mark) => 4,
            (3, TaiClass::Tone) => 5,
            (3, TaiClass::V3Follow) => 6,
            (3, TaiClass::C3Final) => 9,
            (3, TaiClass::V1Preposed) => 7,
            (3, TaiClass::C1Consonant | TaiClass::C2Cluster) => 8,
            (4, TaiClass::Tone) => 5,
            (4, TaiClass::V3Follow) => 6,
            (4, TaiClass::C3Final) => 9,
            (4, TaiClass::V1Preposed) => 7,
            (4, TaiClass::C1Consonant | TaiClass::C2Cluster) => 8,
            (5, TaiClass::V3Follow) => 6,
            (5, TaiClass::C3Final) => 9,
            (5, TaiClass::V1Preposed) => 7,
            (5, TaiClass::C1Consonant | TaiClass::C2Cluster) => 8,
            (6, TaiClass::C3Final) => 9,
            (6, TaiClass::V1Preposed) => 7,
            (6, TaiClass::C1Consonant | TaiClass::C2Cluster) => 8,
            _ => 8,
        };

        match next_state {
            7 => {
                if !cur.is_empty() {
                    out.push(core::mem::take(&mut cur));
                }
                cur.push(ch);
                state = 1;
            }
            8 => {
                if !cur.is_empty() {
                    out.push(core::mem::take(&mut cur));
                }
                cur.push(ch);
                state = 2;
            }
            9 => {
                cur.push(ch);
                out.push(core::mem::take(&mut cur));
                state = 0;
            }
            s => {
                cur.push(ch);
                state = s;
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Segmenta texto sin espacios en sílabas/unidades (`Mymr`, `Thai`, `Laoo`, `Hans`, `Hant`, `Jpan`).
pub fn segment_sea_syllables(text: &str, script: &str) -> Vec<String> {
    match script {
        "Mymr" => segment_myanmar_syllables(text),
        "Thai" | "Laoo" => segment_thai_or_lao_syllables(text),
        "Hans" | "Hant" | "Jpan" => text
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| c.to_string())
            .collect(),
        _ => text.split_whitespace().map(|s| s.to_string()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uax24_fixes_mislabeled_ydd_uig_and_sea() {
        assert_eq!(detect_script_uax24("אין אָנהייב איז געווען דאָס וואָרט"), "Hebr");
        assert_eq!(detect_script_uax24("ئەسلىدە كالام بار ئىدى"), "Arab");
        assert_eq!(detect_script_uax24("အစအဦး၌ နှုတ်ကပတ်တော်ရှိ၏။"), "Mymr");
        assert_eq!(detect_script_uax24("आदि में वचन था"), "Deva");
        assert_eq!(detect_script_uax24("ในปฐมกาลพระวาทะทรงดำรงอยู่"), "Thai");
        assert_eq!(detect_script_uax24("En el principio era el Verbo"), "Latn");
        assert!(!supports_drop_cap("Arab"));
        assert!(!supports_drop_cap("Hebr"));
        assert!(!supports_drop_cap("Deva"));
        assert!(!supports_drop_cap("Mymr"));
        assert!(supports_drop_cap("Latn"));
        assert_eq!(active_marks_mode("Arab").unicode_marks(), ["★", "؟", "←"]);
        assert_eq!(active_marks_mode("Hebr").unicode_marks(), ["★", "?", "←"]);
    }

    #[test]
    fn test_sea_syllables_mya_thai_lao_never_split_preposed_or_asat() {
        let mya = segment_sea_syllables("နှုတ်ကပတ်တော်", "Mymr");
        assert_eq!(mya, vec!["နှုတ်", "က", "ပတ်", "တော်"]);
        let mya_sticky = segment_sea_syllables("သင့်အိမ်", "Mymr");
        assert_eq!(mya_sticky, vec!["သင့်", "အိမ်"]);

        let thai = segment_sea_syllables("เพลงความรัก", "Thai");
        assert!(
            !thai.iter().any(|s| s == "เ"),
            "La vocal prepuesta เ no debe quedar huérfana: {:?}",
            thai
        );

        let lao = segment_sea_syllables("ພຣະເຈົ້າ", "Laoo");
        assert!(
            !lao.iter().any(|s| s == "ເ"),
            "La vocal prepuesta ເ en Lao no debe quedar huérfana: {:?}",
            lao
        );
    }

    #[test]
    fn test_d_l06_bcp47_zh_hant_ur_and_indic_localized_digits() {
        assert_eq!(resolve_bcp47_script_override("zh-Hant", "Hans"), "Hant");
        assert_eq!(resolve_bcp47_script_override("zh-TW", "Hans"), "Hant");
        assert_eq!(resolve_bcp47_script_override("zh-Hans", "Hans"), "Hans");
        assert_eq!(resolve_bcp47_script_override("ur", "Arab"), "Arab");
        assert!(uses_eastern_arabic_digits("ur"));
        assert_eq!(format_localized_digits_for_lang("24:53", "Arab", true), "۲۴:۵۳");
        assert_eq!(format_localized_digits("12", "Gujr"), "૧૨");
        assert_eq!(format_localized_digits("12", "Taml"), "௧௨");
        assert_eq!(format_localized_digits("12", "Telu"), "౧౨");
        assert_eq!(format_localized_digits("12", "Knda"), "೧೨");
        assert_eq!(format_localized_digits("12", "Mlym"), "൧൨");

        let thai_spaced = segment_sea_syllables("ใน ปฐมกาล", "Thai");
        assert!(thai_spaced.iter().any(|t| t.ends_with(' ')), "SEA must preserve deliberate spaces: {:?}", thai_spaced);
        let mya_spaced = segment_sea_syllables("နှုတ် က", "Mymr");
        assert!(mya_spaced.iter().any(|t| t.ends_with(' ')), "Mymr must preserve deliberate spaces: {:?}", mya_spaced);
    }

    #[test]
    fn test_nkoo_rtl_detection_and_active_marks() {
        let sample = "ߒߞߏ ߞߊ߲ ߣߌ߫ ߛߓߍߟߌ";
        assert_eq!(detect_script_uax24(sample), "Nkoo");
        assert!(is_rtl_script("Nkoo"));
        assert!(!supports_drop_cap("Nkoo"));
        assert_eq!(active_marks_mode("Nkoo"), ActiveMarksMode::HebrewRtl);
        assert_eq!(active_marks_mode("Nkoo").unicode_marks(), ["★", "?", "←"]);
    }
}
