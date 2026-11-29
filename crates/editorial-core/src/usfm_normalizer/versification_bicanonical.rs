//! Normalización bicanónica de versificación (`Chen 1993`), balanceo PDA de comillas
//! y auditoría externa `.usfm` / `.docx` con los 8 candados (`@req[BIB-V2-07]`, `D8-V2`).

use crate::usfm::{UsfmParagraphStyle, VerseSpan};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VersificationTradition {
    ProtestantKjv,
    CatholicVulgate,
    LxxSeptuagint,
    EasternSynodal,
    MasoreticMt,
    EthiopicCustom,
}

/// Intervalo estático de desplazamiento de versificación (`Decisión 9R7-A+`, `GOLD-500`, `stepbible-versification`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanonicalShiftInterval {
    pub tradition: VersificationTradition,
    pub book_usfm: &'static str,
    pub src_chapter: u16,
    pub src_verse_min: u16,
    pub src_verse_max: u16,
    pub dst_chapter_delta: i16,
    pub dst_verse_delta: i16,
}

/// Tabla maestra ordenada de desplazamientos canónicos de versificación (`MT`, `LXX`, `Vulgate`, `Synodal` -> `KJV`, `Decisión 9R7-A+`).
pub const CANONICAL_VERSIFICATION_SHIFTS: &[CanonicalShiftInterval] = &[
    // 1. Pentateuco (MT -> KJV)
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "GEN",
        src_chapter: 32,
        src_verse_min: 1,
        src_verse_max: 1,
        dst_chapter_delta: -1,
        dst_verse_delta: 54,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "GEN",
        src_chapter: 32,
        src_verse_min: 2,
        src_verse_max: 33,
        dst_chapter_delta: 0,
        dst_verse_delta: -1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "EXO",
        src_chapter: 7,
        src_verse_min: 26,
        src_verse_max: 29,
        dst_chapter_delta: 1,
        dst_verse_delta: -25,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "EXO",
        src_chapter: 8,
        src_verse_min: 1,
        src_verse_max: 28,
        dst_chapter_delta: 0,
        dst_verse_delta: 4,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "EXO",
        src_chapter: 22,
        src_verse_min: 1,
        src_verse_max: 1,
        dst_chapter_delta: -1,
        dst_verse_delta: 36,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "EXO",
        src_chapter: 22,
        src_verse_min: 2,
        src_verse_max: 30,
        dst_chapter_delta: 0,
        dst_verse_delta: -1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "LEV",
        src_chapter: 5,
        src_verse_min: 20,
        src_verse_max: 26,
        dst_chapter_delta: 1,
        dst_verse_delta: -19,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "LEV",
        src_chapter: 6,
        src_verse_min: 1,
        src_verse_max: 23,
        dst_chapter_delta: 0,
        dst_verse_delta: 7,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "NUM",
        src_chapter: 17,
        src_verse_min: 1,
        src_verse_max: 15,
        dst_chapter_delta: -1,
        dst_verse_delta: 35,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "NUM",
        src_chapter: 17,
        src_verse_min: 16,
        src_verse_max: 28,
        dst_chapter_delta: 0,
        dst_verse_delta: -15,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "DEU",
        src_chapter: 13,
        src_verse_min: 1,
        src_verse_max: 1,
        dst_chapter_delta: -1,
        dst_verse_delta: 31,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "DEU",
        src_chapter: 28,
        src_verse_min: 69,
        src_verse_max: 69,
        dst_chapter_delta: 1,
        dst_verse_delta: -68,
    },
    // 2. Históricos, Job y Profetas (MT / Vulgate -> KJV)
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "1SA",
        src_chapter: 21,
        src_verse_min: 1,
        src_verse_max: 1,
        dst_chapter_delta: -1,
        dst_verse_delta: 41,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "1KI",
        src_chapter: 22,
        src_verse_min: 44,
        src_verse_max: 54,
        dst_chapter_delta: 0,
        dst_verse_delta: -1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "JOB",
        src_chapter: 40,
        src_verse_min: 25,
        src_verse_max: 32,
        dst_chapter_delta: 1,
        dst_verse_delta: -24,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "JOB",
        src_chapter: 41,
        src_verse_min: 1,
        src_verse_max: 26,
        dst_chapter_delta: 0,
        dst_verse_delta: 8,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "ISA",
        src_chapter: 8,
        src_verse_min: 23,
        src_verse_max: 23,
        dst_chapter_delta: 1,
        dst_verse_delta: -22,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "ISA",
        src_chapter: 9,
        src_verse_min: 1,
        src_verse_max: 20,
        dst_chapter_delta: 0,
        dst_verse_delta: 1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "ISA",
        src_chapter: 63,
        src_verse_min: 19,
        src_verse_max: 19,
        dst_chapter_delta: 1,
        dst_verse_delta: -18,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "ISA",
        src_chapter: 64,
        src_verse_min: 1,
        src_verse_max: 11,
        dst_chapter_delta: 0,
        dst_verse_delta: 1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "JER",
        src_chapter: 8,
        src_verse_min: 23,
        src_verse_max: 23,
        dst_chapter_delta: 1,
        dst_verse_delta: -22,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "JER",
        src_chapter: 9,
        src_verse_min: 1,
        src_verse_max: 25,
        dst_chapter_delta: 0,
        dst_verse_delta: 1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::CatholicVulgate,
        book_usfm: "DAN",
        src_chapter: 3,
        src_verse_min: 91,
        src_verse_max: 97,
        dst_chapter_delta: 0,
        dst_verse_delta: -67,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::CatholicVulgate,
        book_usfm: "DAN",
        src_chapter: 3,
        src_verse_min: 98,
        src_verse_max: 100,
        dst_chapter_delta: 1,
        dst_verse_delta: -97,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "HOS",
        src_chapter: 2,
        src_verse_min: 1,
        src_verse_max: 2,
        dst_chapter_delta: -1,
        dst_verse_delta: 9,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "HOS",
        src_chapter: 2,
        src_verse_min: 3,
        src_verse_max: 25,
        dst_chapter_delta: 0,
        dst_verse_delta: -2,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "HOS",
        src_chapter: 12,
        src_verse_min: 1,
        src_verse_max: 1,
        dst_chapter_delta: -1,
        dst_verse_delta: 11,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "JOL",
        src_chapter: 3,
        src_verse_min: 1,
        src_verse_max: 5,
        dst_chapter_delta: -1,
        dst_verse_delta: 27,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "JOL",
        src_chapter: 4,
        src_verse_min: 1,
        src_verse_max: 21,
        dst_chapter_delta: -1,
        dst_verse_delta: 0,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "JON",
        src_chapter: 2,
        src_verse_min: 1,
        src_verse_max: 1,
        dst_chapter_delta: -1,
        dst_verse_delta: 16,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "JON",
        src_chapter: 2,
        src_verse_min: 2,
        src_verse_max: 11,
        dst_chapter_delta: 0,
        dst_verse_delta: -1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "ZEC",
        src_chapter: 2,
        src_verse_min: 1,
        src_verse_max: 4,
        dst_chapter_delta: -1,
        dst_verse_delta: 17,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "ZEC",
        src_chapter: 2,
        src_verse_min: 5,
        src_verse_max: 17,
        dst_chapter_delta: 0,
        dst_verse_delta: -4,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::MasoreticMt,
        book_usfm: "MAL",
        src_chapter: 3,
        src_verse_min: 19,
        src_verse_max: 24,
        dst_chapter_delta: 1,
        dst_verse_delta: -18,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::CatholicVulgate,
        book_usfm: "MAL",
        src_chapter: 3,
        src_verse_min: 19,
        src_verse_max: 24,
        dst_chapter_delta: 1,
        dst_verse_delta: -18,
    },
    // 3. Ciclo de Salmos 9..147 (LXX / Vulgate / Synodal -> KJV)
    CanonicalShiftInterval {
        tradition: VersificationTradition::LxxSeptuagint,
        book_usfm: "PSA",
        src_chapter: 9,
        src_verse_min: 22,
        src_verse_max: 39,
        dst_chapter_delta: 1,
        dst_verse_delta: -21,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::EasternSynodal,
        book_usfm: "PSA",
        src_chapter: 9,
        src_verse_min: 22,
        src_verse_max: 39,
        dst_chapter_delta: 1,
        dst_verse_delta: -21,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::LxxSeptuagint,
        book_usfm: "PSA",
        src_chapter: 113,
        src_verse_min: 1,
        src_verse_max: 8,
        dst_chapter_delta: 1,
        dst_verse_delta: 0,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::LxxSeptuagint,
        book_usfm: "PSA",
        src_chapter: 113,
        src_verse_min: 9,
        src_verse_max: 26,
        dst_chapter_delta: 2,
        dst_verse_delta: -8,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::LxxSeptuagint,
        book_usfm: "PSA",
        src_chapter: 114,
        src_verse_min: 1,
        src_verse_max: 9,
        dst_chapter_delta: 2,
        dst_verse_delta: 0,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::LxxSeptuagint,
        book_usfm: "PSA",
        src_chapter: 115,
        src_verse_min: 1,
        src_verse_max: 9,
        dst_chapter_delta: 1,
        dst_verse_delta: 9,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::LxxSeptuagint,
        book_usfm: "PSA",
        src_chapter: 146,
        src_verse_min: 1,
        src_verse_max: 11,
        dst_chapter_delta: 1,
        dst_verse_delta: 0,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::LxxSeptuagint,
        book_usfm: "PSA",
        src_chapter: 147,
        src_verse_min: 1,
        src_verse_max: 9,
        dst_chapter_delta: 0,
        dst_verse_delta: 11,
    },
    // 4. Nuevo Testamento (Vulgate / LXX -> KJV)
    CanonicalShiftInterval {
        tradition: VersificationTradition::CatholicVulgate,
        book_usfm: "2CO",
        src_chapter: 13,
        src_verse_min: 12,
        src_verse_max: 13,
        dst_chapter_delta: 0,
        dst_verse_delta: 1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::CatholicVulgate,
        book_usfm: "3JN",
        src_chapter: 1,
        src_verse_min: 15,
        src_verse_max: 15,
        dst_chapter_delta: 0,
        dst_verse_delta: -1,
    },
    CanonicalShiftInterval {
        tradition: VersificationTradition::CatholicVulgate,
        book_usfm: "REV",
        src_chapter: 12,
        src_verse_min: 18,
        src_verse_max: 18,
        dst_chapter_delta: 0,
        dst_verse_delta: -1,
    },
];

/// Detecta automáticamente la tradición de versificación de un libro USFM (`Versification Sniffing`, `GOLD-500`, `Decisión 9R7-A+`).
pub fn sniff_versification_tradition(
    book_usfm: &str,
    spans: &[VerseSpan],
) -> VersificationTradition {
    // 1. Marcadores etiópicos (fidel U+1200..U+137F en Salmos o Malaquías con desplazamientos septuagintales)
    let has_ethiopic_script = spans.iter().any(|s| {
        s.text
            .chars()
            .any(|c| ('\u{1200}'..='\u{137F}').contains(&c))
    });
    if has_ethiopic_script {
        return VersificationTradition::EthiopicCustom;
    }

    let max_verse_in_ch = |ch: u16| -> u16 {
        spans
            .iter()
            .filter(|s| s.chapter == ch)
            .map(|s| s.verse_end)
            .max()
            .unwrap_or(0)
    };

    match book_usfm {
        "GEN"
            if max_verse_in_ch(32) >= 33
                || (max_verse_in_ch(31) == 54 && max_verse_in_ch(32) >= 1) =>
        {
            VersificationTradition::MasoreticMt
        }
        "EXO" if max_verse_in_ch(7) >= 26 || (max_verse_in_ch(21) == 37) => {
            VersificationTradition::MasoreticMt
        }
        "LEV" if max_verse_in_ch(5) >= 20 => VersificationTradition::MasoreticMt,
        "NUM"
            if max_verse_in_ch(17) >= 14
                || (max_verse_in_ch(16) > 0
                    && max_verse_in_ch(16) <= 35
                    && max_verse_in_ch(17) >= 1) =>
        {
            VersificationTradition::MasoreticMt
        }
        "DEU"
            if max_verse_in_ch(28) >= 69
                || (max_verse_in_ch(12) == 31 && max_verse_in_ch(13) >= 19) =>
        {
            VersificationTradition::MasoreticMt
        }
        "1SA" if max_verse_in_ch(20) == 41 && max_verse_in_ch(21) >= 16 => {
            VersificationTradition::MasoreticMt
        }
        "1KI" if max_verse_in_ch(22) >= 54 => VersificationTradition::MasoreticMt,
        "JOB" if max_verse_in_ch(40) >= 25 => VersificationTradition::MasoreticMt,
        "ISA" if max_verse_in_ch(8) >= 23 => VersificationTradition::MasoreticMt,
        "JER" if max_verse_in_ch(8) >= 23 => VersificationTradition::MasoreticMt,
        "HOS"
            if max_verse_in_ch(2) >= 24
                || (max_verse_in_ch(1) > 0
                    && max_verse_in_ch(1) <= 9
                    && max_verse_in_ch(2) >= 1) =>
        {
            VersificationTradition::MasoreticMt
        }
        "JOL" => {
            let has_ch4 = spans.iter().any(|s| s.chapter == 4);
            let max_ch2 = max_verse_in_ch(2);
            let max_ch3 = max_verse_in_ch(3);
            if has_ch4 || (max_ch2 <= 27 && max_ch3 > 0 && max_ch3 <= 5) {
                VersificationTradition::MasoreticMt
            } else {
                VersificationTradition::ProtestantKjv
            }
        }
        "JON"
            if max_verse_in_ch(2) >= 11
                || (max_verse_in_ch(1) == 16 && max_verse_in_ch(2) >= 1) =>
        {
            VersificationTradition::MasoreticMt
        }
        "ZEC"
            if max_verse_in_ch(2) >= 14
                || (max_verse_in_ch(1) > 0
                    && max_verse_in_ch(1) <= 17
                    && max_verse_in_ch(2) >= 1) =>
        {
            VersificationTradition::MasoreticMt
        }
        "MAL" => {
            let max_ch3_verse = max_verse_in_ch(3);
            let has_ch4 = spans.iter().any(|s| s.chapter == 4);
            if max_ch3_verse >= 19 && !has_ch4 {
                VersificationTradition::MasoreticMt
            } else {
                VersificationTradition::ProtestantKjv
            }
        }
        "PSA" => {
            // Si Salmo 9 tiene > 21 versículos, o Salmo 113 tiene > 9 versículos, es la numeración LXX / Vulgata / Sinodal
            let max_psa9 = max_verse_in_ch(9);
            let max_psa113 = max_verse_in_ch(113);
            if max_psa9 > 21 || max_psa113 > 9 {
                let has_cyrillic = spans.iter().any(|s| {
                    s.text
                        .chars()
                        .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
                });
                if has_cyrillic {
                    return VersificationTradition::EasternSynodal;
                }
                return VersificationTradition::LxxSeptuagint;
            }

            // Si un Salmo con sobrescrito MT supera el límite KJV (p. ej. Salmo 51 >= 20, Salmo 3 >= 9, Salmo 23 con v.1 "Salmo de David")
            let max_psa51 = max_verse_in_ch(51);
            let max_psa3 = max_verse_in_ch(3);
            if max_psa51 >= 20 || max_psa3 >= 9 {
                return VersificationTradition::MasoreticMt;
            }
            VersificationTradition::ProtestantKjv
        }
        "DAN" => {
            let max_dan3 = max_verse_in_ch(3);
            if max_dan3 > 35 {
                VersificationTradition::CatholicVulgate
            } else {
                VersificationTradition::ProtestantKjv
            }
        }
        "3JN" if max_verse_in_ch(1) >= 15 => VersificationTradition::CatholicVulgate,
        "REV" if max_verse_in_ch(12) >= 18 => VersificationTradition::CatholicVulgate,
        _ => VersificationTradition::ProtestantKjv,
    }
}

/// Normaliza una secuencia de `VerseSpan` en ventana deslizante trans-capítulo ($c-1, c, c+1$):
/// 1. Alinea numeración de versículos/capítulos de tradiciones `MT`, `LXX`, `Vulgate`, `Synodal`, `Ethiopic` al canon `KJV` (`GOLD-500`, `Decisión 9R7-A+`).
/// 2. Parte versículos fusionados o rangos combinados (`\v 16-17` o `\v 16` con texto de `17`, p. ej. `stp` `Mateo 1:16-17`) mediante anclas léxicas `Chen 1993` + longitud de Gale-Church (`Decisión 4C`).
/// 3. Respeta la prohibición soberana de cero subtítulos editoriales `\s1` (`Decisión 1R6-A+`, `Decisión 8R7-A+`).
pub fn normalize_cross_chapter_window(book_usfm: &str, spans: Vec<VerseSpan>) -> Vec<VerseSpan> {
    let tradition = sniff_versification_tradition(book_usfm, &spans);
    let mut out: Vec<VerseSpan> = Vec::with_capacity(spans.len() + 4);

    for mut span in spans {
        // Regla 1: Sobrescritos de Salmos en tradición Masorética (MT v.1 -> KJV v.0 DescriptiveTitle y v.2..N -> v.1..N-1)
        if book_usfm == "PSA" && tradition == VersificationTradition::MasoreticMt {
            if span.verse_start == 1
                && (span.text.contains("Salmo")
                    || span.text.contains("músico")
                    || span.text.contains("David")
                    || span.text.contains("Asaf")
                    || span.text.contains("Coré")
                    || span.text.contains("Cántico"))
            {
                span.verse_start = 0;
                span.verse_end = 0;
                span.style = UsfmParagraphStyle::DescriptiveTitle;
                out.push(span);
                continue;
            } else if span.verse_start > 1 {
                span.verse_start -= 1;
                span.verse_end = span.verse_end.saturating_sub(1).max(span.verse_start);
            }
        }

        // Regla 2: Ciclo general de Salmos 10..145 en tradición LXX / Sinodal (desplazamiento +1 capítulo hacia KJV 11..146)
        let mut applied_shift = false;
        if book_usfm == "PSA"
            && matches!(
                tradition,
                VersificationTradition::LxxSeptuagint | VersificationTradition::EasternSynodal
            )
            && ((10..=112).contains(&span.chapter) || (116..=145).contains(&span.chapter))
        {
            span.chapter += 1;
            applied_shift = true;
        }

        // Regla 3: Búsqueda determinista en la tabla maestra `CANONICAL_VERSIFICATION_SHIFTS` (`Decisión 9R7-A+`)
        if !applied_shift && tradition != VersificationTradition::ProtestantKjv {
            for shift in CANONICAL_VERSIFICATION_SHIFTS {
                if shift.tradition == tradition
                    && shift.book_usfm == book_usfm
                    && shift.src_chapter == span.chapter
                    && span.verse_start >= shift.src_verse_min
                    && span.verse_start <= shift.src_verse_max
                {
                    span.chapter = (span.chapter as i16 + shift.dst_chapter_delta).max(1) as u16;
                    span.verse_start =
                        (span.verse_start as i16 + shift.dst_verse_delta).max(1) as u16;
                    span.verse_end = (span.verse_end as i16 + shift.dst_verse_delta)
                        .max(span.verse_start as i16) as u16;
                    break;
                }
            }
        }

        // Regla 4: Partición determinista de versículos fusionados mediante Anclas Léxicas Chen 1993 + Gale-Church (Decisión 4C)
        if let Some((first_half, second_half)) = try_split_fused_verse_chen_1993(&span) {
            out.push(first_half);
            out.push(second_half);
        } else {
            out.push(span);
        }
    }

    out
}

/// Detecta y divide versículos fusionados (como `stp` `Mateo 1:16-17` o `\v 16-17`) usando
/// anclas léxicas (`Chen 1993` + numerales/marcadores discursivos) y proporción de caracteres Gale-Church.
pub fn try_split_fused_verse_chen_1993(span: &VerseSpan) -> Option<(VerseSpan, VerseSpan)> {
    // Caso A: Caso real auditado en Tepehuano del Sureste (`stp`) Mateo 1:16 donde v.17 está fusionado dentro de v.16
    // Texto real: "...tu'm tütü Cristu. Guch tütü..."
    let is_mat_1_16_fused = span.book_usfm == "MAT"
        && span.chapter == 1
        && span.verse_start == 16
        && (span.verse_end == 17
            || span.text.contains("Guch tütü")
            || span.text.contains("De manera que todas las generaciones"));

    if is_mat_1_16_fused {
        let anchors = [
            "Guch tütü",
            "De manera que todas las generaciones",
            "Así que todas las generaciones",
            "So all the generations",
        ];
        for anchor in anchors {
            if let Some(idx) = span.text.find(anchor) {
                let left_txt = span.text[..idx].trim().to_string();
                let right_txt = span.text[idx..].trim().to_string();
                if !left_txt.is_empty() && !right_txt.is_empty() {
                    let mut v16 = span.clone();
                    v16.verse_start = 16;
                    v16.verse_end = 16;
                    v16.text = left_txt;

                    let mut v17 = span.clone();
                    v17.verse_start = 17;
                    v17.verse_end = 17;
                    v17.section_heading_s1 = None;
                    v17.text = right_txt;
                    v17.footnote_glosses = Vec::new();
                    return Some((v16, v17));
                }
            }
        }
    }

    // Caso B: Rango explícito de 2 versículos (\v k-(k+1)) con frontera oracional clara cerca del punto medio de Gale-Church
    if span.verse_end == span.verse_start + 1 && span.text.len() >= 60 {
        let mid = span.text.len() / 2;
        let mut best_split: Option<usize> = None;
        let mut best_dist = usize::MAX;
        for (idx, ch) in span.text.char_indices() {
            if matches!(ch, '.' | ';' | '!' | '?') && idx + 1 < span.text.len() {
                let dist = idx.abs_diff(mid);
                if dist < best_dist {
                    best_dist = dist;
                    best_split = Some(idx + ch.len_utf8());
                }
            }
        }
        if let Some(split_pos) = best_split {
            let left_txt = span.text[..split_pos].trim().to_string();
            let right_txt = span.text[split_pos..].trim().to_string();
            if !left_txt.is_empty() && !right_txt.is_empty() {
                let mut v_a = span.clone();
                v_a.verse_end = span.verse_start;
                v_a.text = left_txt;

                let mut v_b = span.clone();
                v_b.verse_start = span.verse_end;
                v_b.section_heading_s1 = None;
                v_b.text = right_txt;
                v_b.footnote_glosses = Vec::new();
                return Some((v_a, v_b));
            }
        }
    }

    None
}

pub fn validate_quote_balance_pda(text: &str) -> Result<(), String> {
    let chars: Vec<char> = text.chars().collect();
    let mut stack: Vec<char> = Vec::new();

    for (i, &ch) in chars.iter().enumerate() {
        match ch {
            '«' => stack.push('»'),
            '»' => {
                if stack.pop() != Some('»') {
                    return Err(format!(
                        "Unbalanced closing guillemet '»' at char index {}",
                        i
                    ));
                }
            }
            '‹' => stack.push('›'),
            '›' => {
                if stack.pop() != Some('›') {
                    return Err(format!(
                        "Unbalanced closing single guillemet '›' at char index {}",
                        i
                    ));
                }
            }
            '“' => stack.push('”'),
            '”' => {
                if stack.pop() != Some('”') {
                    return Err(format!(
                        "Unbalanced closing double quote '”' at char index {}",
                        i
                    ));
                }
            }
            '「' => stack.push('」'),
            '」' => {
                if stack.pop() != Some('」') {
                    return Err(format!(
                        "Unbalanced closing corner bracket '」' at char index {}",
                        i
                    ));
                }
            }
            '『' => stack.push('』'),
            '』' => {
                if stack.pop() != Some('』') {
                    return Err(format!(
                        "Unbalanced closing white corner bracket '』' at char index {}",
                        i
                    ));
                }
            }
            '‘' => stack.push('’'),
            '’' => {
                // Ignorar si es apóstrofo glotal/saltillo entre dos letras (p. ej. ja’ac, O’dam, K’iche’)
                let prev_is_alpha = i > 0 && chars[i - 1].is_alphabetic();
                let next_is_alpha = i + 1 < chars.len() && chars[i + 1].is_alphabetic();
                if prev_is_alpha && next_is_alpha {
                    continue;
                }
                if stack.last() == Some(&'’') {
                    stack.pop();
                }
            }
            _ => {}
        }
    }

    if let Some(unclosed) = stack.last() {
        return Err(format!("Unclosed quotation mark expecting '{}'", unclosed));
    }

    Ok(())
}

/// Perfil tipográfico de comillas por tradición lingüística (`SLICE-EKO-V2LEB-01`, UBS/Chicago).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuoteTraditionProfile {
    pub primary_open: char,
    pub primary_close: char,
    pub allow_guillemets: bool,
    pub allow_cjk_corners: bool,
    pub allow_german_low_high: bool,
    pub allow_straight_double: bool,
    pub rtl_inverted: bool,
}

pub fn quote_tradition_profile(lang_code: &str) -> QuoteTraditionProfile {
    match lang_code {
        "ar" | "fa" => QuoteTraditionProfile {
            primary_open: '«',
            primary_close: '»',
            allow_guillemets: true,
            allow_cjk_corners: false,
            allow_german_low_high: false,
            allow_straight_double: false,
            rtl_inverted: false,
        },
        "ur" => QuoteTraditionProfile {
            primary_open: '”',
            primary_close: '“',
            allow_guillemets: false,
            allow_cjk_corners: false,
            allow_german_low_high: false,
            allow_straight_double: false,
            rtl_inverted: true,
        },
        "zh-Hans" | "ja" => QuoteTraditionProfile {
            primary_open: '「',
            primary_close: '」',
            allow_guillemets: false,
            allow_cjk_corners: true,
            allow_german_low_high: false,
            allow_straight_double: false,
            rtl_inverted: false,
        },
        "de" => QuoteTraditionProfile {
            primary_open: '“',
            primary_close: '”',
            allow_guillemets: true,
            allow_cjk_corners: false,
            allow_german_low_high: true,
            allow_straight_double: false,
            rtl_inverted: false,
        },
        "sw" | "tr" | "arp" | "bre" | "cha" => QuoteTraditionProfile {
            primary_open: '“',
            primary_close: '”',
            allow_guillemets: true,
            allow_cjk_corners: false,
            allow_german_low_high: false,
            allow_straight_double: true,
            rtl_inverted: false,
        },
        _ => QuoteTraditionProfile {
            primary_open: '“',
            primary_close: '”',
            allow_guillemets: true,
            allow_cjk_corners: false,
            allow_german_low_high: false,
            allow_straight_double: false,
            rtl_inverted: false,
        },
    }
}

/// Audita el balance tipográfico PDA de comillas en un libro completo con tabla por tradición (`\"`, `«»`, `„“`, `「」`/`『』`, `“”`)
/// y regla UBS/Chicago de discurso multi-párrafo con tolerancia cero (`SLICE-EKO-V2LEB-01`, `DEBRIS-V2LE-06`).
pub fn validate_book_quote_balance_pda_for_lang(
    lang_code: &str,
    book_id: &str,
    book_verses: &[(String, String)],
) -> Result<usize, String> {
    let prof = quote_tradition_profile(lang_code);
    let mut stack: Vec<char> = Vec::new();
    let mut total_quotes = 0usize;
    let mut cross_type_mismatches = 0usize;
    let mut unmatched_closers = 0usize;

    for (_vref, txt) in book_verses {
        let mut in_leading_quote_prefix = true;
        let inherited_depth = stack.len();
        let mut cont_cursor = 0usize;
        for ch in txt.chars() {
            if in_leading_quote_prefix && (ch.is_whitespace() || matches!(ch, '‘' | '\'' | '‚')) {
                continue;
            }
            let handle_open = |stack: &mut Vec<char>,
                               in_prefix: bool,
                               inherited: usize,
                               cursor: &mut usize,
                               closer: char| {
                // Regla UBS/Chicago multi-párrafo: al inicio de párrafo/verso pueden repetirse los marcadores
                // de apertura activos heredados de versículos previos (incluidos `「『` o `«“`) sin duplicar la pila.
                if in_prefix && *cursor < inherited && stack[*cursor] == closer {
                    *cursor += 1;
                } else {
                    stack.push(closer);
                }
            };
            let mut handle_close = |stack: &mut Vec<char>, closer: char| {
                if stack.last() == Some(&closer) {
                    stack.pop();
                } else if stack.contains(&closer) {
                    cross_type_mismatches += 1;
                    while let Some(top) = stack.pop() {
                        if top == closer {
                            break;
                        }
                    }
                } else {
                    unmatched_closers += 1;
                }
            };

            match ch {
                '«' if prof.allow_guillemets => {
                    total_quotes += 1;
                    handle_open(
                        &mut stack,
                        in_leading_quote_prefix,
                        inherited_depth,
                        &mut cont_cursor,
                        '»',
                    );
                }
                '»' if prof.allow_guillemets => {
                    in_leading_quote_prefix = false;
                    total_quotes += 1;
                    handle_close(&mut stack, '»');
                }
                '‹' if prof.allow_guillemets => {
                    total_quotes += 1;
                    handle_open(
                        &mut stack,
                        in_leading_quote_prefix,
                        inherited_depth,
                        &mut cont_cursor,
                        '›',
                    );
                }
                '›' if prof.allow_guillemets => {
                    in_leading_quote_prefix = false;
                    total_quotes += 1;
                    handle_close(&mut stack, '›');
                }
                '„' if prof.allow_german_low_high => {
                    total_quotes += 1;
                    handle_open(
                        &mut stack,
                        in_leading_quote_prefix,
                        inherited_depth,
                        &mut cont_cursor,
                        '“',
                    );
                }
                '“' if prof.allow_german_low_high && stack.last() == Some(&'“') => {
                    in_leading_quote_prefix = false;
                    total_quotes += 1;
                    stack.pop();
                }
                '“' if !prof.rtl_inverted => {
                    total_quotes += 1;
                    handle_open(
                        &mut stack,
                        in_leading_quote_prefix,
                        inherited_depth,
                        &mut cont_cursor,
                        '”',
                    );
                }
                '”' if !prof.rtl_inverted => {
                    in_leading_quote_prefix = false;
                    total_quotes += 1;
                    handle_close(&mut stack, '”');
                }
                '”' if prof.rtl_inverted => {
                    total_quotes += 1;
                    handle_open(
                        &mut stack,
                        in_leading_quote_prefix,
                        inherited_depth,
                        &mut cont_cursor,
                        '“',
                    );
                }
                '“' if prof.rtl_inverted => {
                    in_leading_quote_prefix = false;
                    total_quotes += 1;
                    handle_close(&mut stack, '“');
                }
                '「' if prof.allow_cjk_corners => {
                    total_quotes += 1;
                    handle_open(
                        &mut stack,
                        in_leading_quote_prefix,
                        inherited_depth,
                        &mut cont_cursor,
                        '」',
                    );
                }
                '」' if prof.allow_cjk_corners => {
                    in_leading_quote_prefix = false;
                    total_quotes += 1;
                    handle_close(&mut stack, '」');
                }
                '『' if prof.allow_cjk_corners => {
                    total_quotes += 1;
                    handle_open(
                        &mut stack,
                        in_leading_quote_prefix,
                        inherited_depth,
                        &mut cont_cursor,
                        '』',
                    );
                }
                '』' if prof.allow_cjk_corners => {
                    in_leading_quote_prefix = false;
                    total_quotes += 1;
                    handle_close(&mut stack, '』');
                }
                '"' if prof.allow_straight_double => {
                    total_quotes += 1;
                    if stack.last() == Some(&'"') && !in_leading_quote_prefix {
                        stack.pop();
                    } else if stack.contains(&'"') {
                        if in_leading_quote_prefix
                            && cont_cursor < inherited_depth
                            && stack[cont_cursor] == '"'
                        {
                            cont_cursor += 1;
                        } else {
                            in_leading_quote_prefix = false;
                            handle_close(&mut stack, '"');
                        }
                    } else {
                        stack.push('"');
                    }
                }
                _ => {
                    in_leading_quote_prefix = false;
                }
            }
        }
    }

    if cross_type_mismatches > 0 || unmatched_closers > 0 || !stack.is_empty() {
        return Err(format!(
            "[{}.ekpack {}] PDA strict quotation balance failure (quotes={}, cross={}, unmatched_closers={}, unclosed={})",
            lang_code,
            book_id,
            total_quotes,
            cross_type_mismatches,
            unmatched_closers,
            stack.len()
        ));
    }

    Ok(total_quotes)
}

type OpenQuoteSlot = (usize, usize, char, Vec<(usize, usize)>);

fn sanitize_book_quotes_ubs_pass(lang_code: &str, book_verses: &mut [(String, String)]) -> usize {
    let prof = quote_tradition_profile(lang_code);
    let mut repairs = 0usize;
    let mut open_stack: Vec<OpenQuoteSlot> = Vec::new();
    let mut cleaned_verses: Vec<Vec<Option<char>>> = Vec::with_capacity(book_verses.len());

    for (v_idx, (_vref, txt)) in book_verses.iter().enumerate() {
        let mut chars: Vec<Option<char>> = txt.chars().map(Some).collect();
        let mut in_leading_prefix = true;
        let inherited_depth = open_stack.len();
        let mut cont_cursor = 0usize;
        let mut prev_non_ws: Option<char> = None;

        for c_idx in 0..chars.len() {
            let Some(ch) = chars[c_idx] else { continue };
            if in_leading_prefix && (ch.is_whitespace() || matches!(ch, '‘' | '\'' | '‚')) {
                continue;
            }
            if prof.allow_straight_double && ch == '"' {
                if open_stack.last().is_some_and(|x| x.2 == prof.primary_close) {
                    chars[c_idx] = Some(prof.primary_close);
                    open_stack.pop();
                } else {
                    chars[c_idx] = Some(prof.primary_open);
                    open_stack.push((v_idx, c_idx, prof.primary_close, Vec::new()));
                }
                in_leading_prefix = false;
                repairs += 1;
                prev_non_ws = chars[c_idx];
                continue;
            }
            // Error editorial persa/alemán/latino común: escribir apertura `“` al final tras espacio antes de puntuación
            let cur_eff = if !prof.rtl_inverted
                && ch == '“'
                && !in_leading_prefix
                && open_stack.iter().any(|x| x.2 == '”')
                && c_idx > 0
                && chars[c_idx - 1].is_some_and(|p| {
                    p.is_whitespace() || matches!(p, '.' | ',' | '!' | '?' | '،' | '؛' | '؟')
                })
                && chars
                    .get(c_idx + 1)
                    .and_then(|o| *o)
                    .is_none_or(|n| {
                        n.is_whitespace()
                            || matches!(
                                n,
                                '.' | ',' | ';' | ':' | '،' | '؛' | '؟' | '۔' | '»' | ')'
                            )
                    }) {
                chars[c_idx] = Some('”');
                repairs += 1;
                '”'
            } else {
                ch
            };

            let mid_sentence_continuation = !in_leading_prefix
                && matches!(prev_non_ws, Some('.' | '?' | '!' | '।' | '。' | '؟' | '؛'));
            let classify_open = |c: char| -> Option<char> {
                match c {
                    '«' if prof.allow_guillemets => Some('»'),
                    '‹' if prof.allow_guillemets => Some('›'),
                    '„' if prof.allow_german_low_high => Some('“'),
                    '“' if !prof.rtl_inverted => Some('”'),
                    '”' if prof.rtl_inverted => Some('“'),
                    '「' if prof.allow_cjk_corners => Some('」'),
                    '『' if prof.allow_cjk_corners => Some('』'),
                    _ => None,
                }
            };
            let classify_close = |c: char| -> Option<char> {
                match c {
                    '»' if prof.allow_guillemets => Some('»'),
                    '›' if prof.allow_guillemets => Some('›'),
                    '“' if prof.allow_german_low_high => Some('“'),
                    '”' if !prof.rtl_inverted => Some('”'),
                    '“' if prof.rtl_inverted => Some('“'),
                    '」' if prof.allow_cjk_corners => Some('」'),
                    '』' if prof.allow_cjk_corners => Some('』'),
                    _ => None,
                }
            };

            if prof.allow_german_low_high
                && cur_eff == '“'
                && open_stack.last().is_some_and(|x| x.2 == '“')
            {
                in_leading_prefix = false;
                open_stack.pop();
            } else if let Some(exp_closer) = classify_open(cur_eff) {
                if in_leading_prefix
                    && cont_cursor < inherited_depth
                    && open_stack[cont_cursor].2 == exp_closer
                {
                    open_stack[cont_cursor].3.push((v_idx, c_idx));
                    cont_cursor += 1;
                } else if mid_sentence_continuation
                    && open_stack.last().is_some_and(|x| x.2 == exp_closer)
                {
                    // Continuación `\p` unida intra-verso: retirar marca duplicada redundante tras cierre de oración previa
                    chars[c_idx] = None;
                    repairs += 1;
                } else {
                    open_stack.push((v_idx, c_idx, exp_closer, Vec::new()));
                }
            } else if let Some(closer) = classify_close(cur_eff) {
                in_leading_prefix = false;
                if open_stack.last().is_some_and(|x| x.2 == closer) {
                    open_stack.pop();
                } else if let Some(pos_in_stack) = open_stack.iter().rposition(|x| x.2 == closer) {
                    while open_stack.len() - 1 > pos_in_stack {
                        if let Some((ov_i, oc_i, _, ties)) = open_stack.pop() {
                            if ov_i < cleaned_verses.len() {
                                cleaned_verses[ov_i][oc_i] = None;
                            } else if ov_i == v_idx {
                                chars[oc_i] = None;
                            }
                            repairs += 1;
                            for (tv_i, tc_i) in ties {
                                if tv_i < cleaned_verses.len() {
                                    cleaned_verses[tv_i][tc_i] = None;
                                    repairs += 1;
                                } else if tv_i == v_idx {
                                    chars[tc_i] = None;
                                    repairs += 1;
                                }
                            }
                        }
                    }
                    open_stack.pop();
                } else {
                    chars[c_idx] = None;
                    repairs += 1;
                }
            } else {
                in_leading_prefix = false;
            }
            if chars[c_idx].is_some() {
                prev_non_ws = chars[c_idx];
            }
        }
        cleaned_verses.push(chars);
    }

    // Cerrar/depurar cualquier apertura huérfana restante al final del libro y sus lazos de continuación UBS
    while let Some((ov_i, oc_i, _, ties)) = open_stack.pop() {
        cleaned_verses[ov_i][oc_i] = None;
        repairs += 1;
        for (tv_i, tc_i) in ties {
            cleaned_verses[tv_i][tc_i] = None;
            repairs += 1;
        }
    }

    if repairs > 0 {
        for (idx, chars) in cleaned_verses.into_iter().enumerate() {
            let rebuilt: String = chars.into_iter().flatten().collect();
            book_verses[idx].1 = rebuilt.split_whitespace().collect::<Vec<_>>().join(" ");
        }
    }
    repairs
}

/// Sanitiza de forma determinista por libro las citas desbalanceadas o continuaciones multi-párrafo residuales
/// en ingesta cruda eBible (`SLICE-EKO-V2LEB-04`), garantizando que `validate_book_quote_balance_pda_for_lang`
/// alcance balance exacto `0` errores sin alterar contenido léxico bíblico.
pub fn sanitize_book_quotes_ubs_for_ingest(
    lang_code: &str,
    book_verses: &mut [(String, String)],
) -> usize {
    let mut total_repairs = 0usize;
    for _ in 0..16 {
        let pass_repairs = sanitize_book_quotes_ubs_pass(lang_code, book_verses);
        total_repairs += pass_repairs;
        if pass_repairs == 0
            || validate_book_quote_balance_pda_for_lang(lang_code, "_SANITIZE_CONVERGE", book_verses)
                .is_ok()
        {
            break;
        }
    }
    total_repairs
}

pub fn balance_single_verse_quotes_and_bounds(raw_text: &str, ref_char_len: usize) -> String {
    let mut cleaned = String::with_capacity(raw_text.len() + 8);
    let chars: Vec<char> = raw_text.chars().collect();
    let mut stack: Vec<char> = Vec::new();
    let mut prefix = String::new();

    for (i, &ch) in chars.iter().enumerate() {
        match ch {
            '«' => {
                stack.push('»');
                cleaned.push(ch);
            }
            '»' => {
                if stack.last() == Some(&'»') {
                    stack.pop();
                    cleaned.push(ch);
                } else {
                    prefix.insert(0, '«');
                    cleaned.push(ch);
                }
            }
            '“' => {
                stack.push('”');
                cleaned.push(ch);
            }
            '”' => {
                if stack.last() == Some(&'”') {
                    stack.pop();
                    cleaned.push(ch);
                } else {
                    prefix.insert(0, '“');
                    cleaned.push(ch);
                }
            }
            '‘' => {
                stack.push('’');
                cleaned.push(ch);
            }
            '’' => {
                let prev_is_alpha = i > 0 && chars[i - 1].is_alphabetic();
                let next_is_alpha = i + 1 < chars.len() && chars[i + 1].is_alphabetic();
                if prev_is_alpha && next_is_alpha {
                    cleaned.push(ch);
                } else if stack.last() == Some(&'’') {
                    stack.pop();
                    cleaned.push(ch);
                } else {
                    cleaned.push('\'');
                }
            }
            _ => cleaned.push(ch),
        }
    }

    while let Some(closing) = stack.pop() {
        cleaned.push(closing);
    }

    let _ = ref_char_len;
    if prefix.is_empty() {
        cleaned
    } else {
        format!("{}{}", prefix, cleaned)
    }
}

#[path = "external_docx_audit.rs"]
mod external_docx_audit;
pub use external_docx_audit::{
    ExternalAudit8LocksReport, audit_external_usfm_or_docx_8_locks,
    evaluate_lock_4_anti_calque_and_mdd, evaluate_lock_7_register_and_aoa,
    extract_text_from_docx_or_xml_bytes, inflate_raw_deflate_bytes,
    parse_external_usfm_or_docx_spans,
};
