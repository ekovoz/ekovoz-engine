//! Sanitización Bidi/C0 para Evangelios V2 sobre framing TSV único (`D-C03`, `D53`, `ARB-EVA-25`, `ARB-EVA-29`, `ARB-EVA-35`).

/// Sanitiza texto bíblico/editorial rechazando controles C0/C1 y anulaciones bidi peligrosas
/// (`U+202A..=U+202E`, `U+2066..=U+2069`) mientras preserva marcas benignas de dirección/ligadura
/// (`LRM U+200E`, `RLM U+200F`, `ALM U+061C`, `ZWJ U+200D`, `ZWNJ U+200C`).
pub fn sanitize_scripture_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let u = ch as u32;
        let is_benign_bidi_or_joiner =
            matches!(u, 0x200E | 0x200F | 0x061C | 0x200D | 0x200C);
        let is_dangerous_bidi_override =
            (0x202A..=0x202E).contains(&u) || (0x2066..=0x2069).contains(&u);
        if is_dangerous_bidi_override {
            continue;
        }
        if is_benign_bidi_or_joiner {
            out.push(ch);
            continue;
        }
        match u {
            0x3018 => {
                out.push('[');
                continue;
            }
            0x3019 => {
                out.push(']');
                continue;
            }
            0xFEFF => continue,
            _ => {}
        }
        if ch == '\t' || ch == '\r' || ch == '\n' {
            out.push(' ');
            continue;
        }
        if let Some(cp1252) = match u {
            0x0085 => Some('…'),
            0x0091 => Some('‘'),
            0x0092 => Some('’'),
            0x0093 => Some('“'),
            0x0094 => Some('”'),
            0x0096 => Some('–'),
            0x0097 => Some('—'),
            _ => None,
        } {
            out.push(cp1252);
            continue;
        }
        if ch.is_control() {
            continue;
        }
        out.push(ch);
    }
    out
}

fn hebrew_acrostic_name(u: u32) -> Option<&'static str> {
    Some(match u {
        0x05D0 => "Alef",
        0x05D1 => "Bet",
        0x05D2 => "Gimel",
        0x05D3 => "Dalet",
        0x05D4 => "He",
        0x05D5 => "Vav",
        0x05D6 => "Zayin",
        0x05D7 => "Chet",
        0x05D8 => "Tet",
        0x05D9 => "Yod",
        0x05DA | 0x05DB => "Kaf",
        0x05DC => "Lamed",
        0x05DD | 0x05DE => "Mem",
        0x05DF | 0x05E0 => "Nun",
        0x05E1 => "Samekh",
        0x05E2 => "Ayin",
        0x05E3 | 0x05E4 => "Pe",
        0x05E5 | 0x05E6 => "Tsadi",
        0x05E7 => "Qof",
        0x05E8 => "Resh",
        0x05E9 => "Shin",
        0x05EA => "Tav",
        _ => return None,
    })
}

/// Normalización consciente de escritura (`D-C03` / `SLICE-EVA-V2-06`):
/// además de `sanitize_scripture_text`, translitera letras acrósticas hebreas (`U+0590..=U+05FF`,
/// p. ej. Salmo 37/119) a nombres latinos (`Alef`..`Tav`, cubiertos por `CharisSIL`) cuando la escritura
/// activa del manual NO es `Hebr`.
pub fn sanitize_scripture_for_script(raw: &str, script: &str) -> String {
    let base = sanitize_scripture_text(raw);
    if script.eq_ignore_ascii_case("Hebr")
        || !base.chars().any(|c| (0x0590..=0x05FF).contains(&(c as u32)))
    {
        return base;
    }
    let mut out = String::with_capacity(base.len() + 16);
    for ch in base.chars() {
        let u = ch as u32;
        if !(0x0590..=0x05FF).contains(&u) {
            out.push(ch);
            continue;
        }
        if let Some(name) = hebrew_acrostic_name(u) {
            out.push_str(name);
            continue;
        }
        match u {
            0x05BE => out.push('-'),
            0x05C0 => out.push('|'),
            0x05C3 => out.push(':'),
            0x05F3 => out.push('\''),
            0x05F4 => out.push('"'),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_scripture_text_strips_dangerous_bidi_and_preserves_lrm_rlm_alm() {
        let dirty = "בְּרֵאשִׁית\u{202E}FAKE\u{2067} \u{200F}שָׁלוֹם\u{061C}\u{200E}1\u{0007}\u{200D}2";
        let s = sanitize_scripture_text(dirty);
        assert!(!s.contains('\u{202E}'));
        assert!(!s.contains('\u{2067}'));
        assert!(!s.contains('\u{0007}'));
        assert!(s.contains('\u{200F}'));
        assert!(s.contains('\u{061C}'));
        assert!(s.contains('\u{200E}'));
        assert!(s.contains('\u{200D}'));
    }

    #[test]
    fn test_sanitize_scripture_text_normalizes_lxx_tortoise_brackets_and_strips_bom() {
        let dirty = "\u{FEFF}〘ψαλμὸς τῷ Δαυείδ.〙 Κύριε \u{FEFF}દાનિ.";
        let clean = sanitize_scripture_text(dirty);
        assert_eq!(clean, "[ψαλμὸς τῷ Δαυείδ.] Κύριε દાનિ.");
        assert!(!clean.contains('\u{3018}'));
        assert!(!clean.contains('\u{3019}'));
        assert!(!clean.contains('\u{FEFF}'));
    }

    #[test]
    fn test_sanitize_scripture_for_script_transliterates_hebrew_acrostics_only_outside_hebr() {
        assert_eq!(sanitize_scripture_for_script("ב ג ד", "Hebr"), "ב ג ד");
        assert_eq!(
            sanitize_scripture_for_script("ב ג ד", "Arab"),
            "Bet Gimel Dalet"
        );
        assert_eq!(
            sanitize_scripture_for_script("א׃ ב־ג", "Latn"),
            "Alef: Bet-Gimel"
        );
    }
}
