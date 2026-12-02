//! Compuertas tipológicas y de pureza de escritura (`UAX #24` / `ISO 15924` + entropía `P2/P3`)
//! extraídas de `eight_locks.rs` y `macula_bipartite_p8.rs` (`SLICE-EKO-TIER-A01`, `SLICE-EKO-TIER-A04`).
//! Evita cuarentena falsa en *scriptio continua* (`Thai/Mymr/Khmr/Laoo/Hans/Jpan`) y ceguera en escrituras nuevas.

use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

static RAW_TYPOLOGY_BOUNDS_TOML: &str =
    include_str!("../../../../obras/biblia/indices/typology_bounds.toml");

#[derive(Debug, Deserialize)]
struct P2TailCeilingsSection {
    default_ie_semitic: f64,
    non_ie_high_dispersion: f64,
}

#[derive(Debug, Deserialize)]
struct TypologyBoundsDoc {
    family_bounds: HashMap<String, [f64; 2]>,
    critical_variants: CriticalVariantsSection,
    #[serde(default)]
    p2_tail_ceilings_pct: Option<P2TailCeilingsSection>,
}

#[derive(Debug, Deserialize)]
struct CriticalVariantsSection {
    tr_srgnt_omissions: Vec<String>,
}

fn typology_bounds_doc() -> &'static TypologyBoundsDoc {
    static DOC: OnceLock<TypologyBoundsDoc> = OnceLock::new();
    DOC.get_or_init(|| {
        toml::from_str(RAW_TYPOLOGY_BOUNDS_TOML)
            .expect("obras/biblia/indices/typology_bounds.toml must remain valid TOML")
    })
}

pub fn is_critical_nt_tr_srgnt_variant(vref: &str) -> bool {
    static VARIANTS: OnceLock<BTreeSet<String>> = OnceLock::new();
    let set = VARIANTS.get_or_init(|| {
        typology_bounds_doc()
            .critical_variants
            .tr_srgnt_omissions
            .iter()
            .map(|s| s.trim().to_ascii_uppercase())
            .collect()
    });
    set.contains(&vref.trim().to_ascii_uppercase())
}

/// Exime de `z < -11.5` únicamente variantes críticas `TR<->SRGNT` o el marcador canónico explícito de puente `⟦—⟧` (`D3-ESC`).
pub fn is_valid_short_verse_bridge_or_variant(vref: &str, text: &str) -> bool {
    is_critical_nt_tr_srgnt_variant(vref) || text.trim() == "⟦—⟧"
}

/// Clasificación de familia tipológica para calibración de densidad y entropía (`P2/P3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageFamilyEntropyClass {
    SemiticAbjad,
    IndoEuropeanAlphabetic,
    UtoAztecanPolysyntheticVso,
    AlgonquianPolysynthetic,
    AgglutinativeBantuTurkic,
    HellenicPolytonic,
    TonalIsolating,
    ScriptioContinuaCjk,
    LogographicCjk,
}

impl LanguageFamilyEntropyClass {
    pub fn from_lang(lang_code: &str) -> Self {
        match lang_code.trim().to_ascii_lowercase().as_str() {
            "he" | "hbo" | "ar" | "arb" | "syr" | "fa" | "pes" | "ur" | "urd" => Self::SemiticAbjad,
            "grc" | "el" | "ell" => Self::HellenicPolytonic,
            "arp" | "oji" | "cre" | "bla" | "chy" => Self::AlgonquianPolysynthetic,
            "stp" | "nah" | "tar" | "cor" | "hch" => Self::UtoAztecanPolysyntheticVso,
            "sw" | "swh" | "tr" | "tur" | "fi" | "fin" | "hu" | "hun" | "et" | "est" | "id"
            | "ind" | "ms" | "msa" => Self::AgglutinativeBantuTurkic,
            "yor" | "yo" | "ewe" | "ee" | "twi" | "tw" | "fon" | "ibo" | "ig" | "lin" | "ln" => {
                Self::TonalIsolating
            }
            "zh" | "zh-hans" | "zh-hant" | "cmn" | "ja" | "jpn" | "tha" | "th" | "mya" | "my"
            | "khm" | "km" | "lao" | "lo" => Self::ScriptioContinuaCjk,
            "ko" | "kor" => Self::LogographicCjk,
            other => {
                let label = super::typology_catalog::infer_entropy_class_for_iso3_and_script(other, "Latn");
                Self::from_label(label).unwrap_or(Self::IndoEuropeanAlphabetic)
            }
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SemiticAbjad => "SemiticAbjad",
            Self::IndoEuropeanAlphabetic => "IndoEuropeanAlphabetic",
            Self::UtoAztecanPolysyntheticVso => "UtoAztecanPolysyntheticVso",
            Self::AlgonquianPolysynthetic => "AlgonquianPolysynthetic",
            Self::AgglutinativeBantuTurkic => "AgglutinativeBantuTurkic",
            Self::HellenicPolytonic => "HellenicPolytonic",
            Self::TonalIsolating => "TonalIsolating",
            Self::ScriptioContinuaCjk => "ScriptioContinuaCjk",
            Self::LogographicCjk => "LogographicCjk",
        }
    }

    pub fn valid_graphemes_per_token_bounds(self) -> (f64, f64) {
        if let Some([lo, hi]) = typology_bounds_doc().family_bounds.get(self.label()) {
            return (*lo, *hi);
        }
        match self {
            Self::SemiticAbjad => (2.0, 18.5),
            Self::HellenicPolytonic => (1.8, 14.0),
            Self::AlgonquianPolysynthetic => (2.5, 22.0),
            Self::UtoAztecanPolysyntheticVso => (2.0, 16.0),
            Self::AgglutinativeBantuTurkic => (2.2, 18.0),
            Self::TonalIsolating => (1.5, 9.5),
            Self::ScriptioContinuaCjk => (1.0, 48.0),
            Self::LogographicCjk => (1.0, 12.0),
            Self::IndoEuropeanAlphabetic => (2.0, 14.5),
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        match label.trim() {
            "SemiticAbjad" => Some(Self::SemiticAbjad),
            "IndoEuropeanAlphabetic" => Some(Self::IndoEuropeanAlphabetic),
            "UtoAztecanPolysyntheticVso" => Some(Self::UtoAztecanPolysyntheticVso),
            "AlgonquianPolysynthetic" => Some(Self::AlgonquianPolysynthetic),
            "AgglutinativeBantuTurkic" => Some(Self::AgglutinativeBantuTurkic),
            "HellenicPolytonic" => Some(Self::HellenicPolytonic),
            "TonalIsolating" => Some(Self::TonalIsolating),
            "ScriptioContinuaCjk" => Some(Self::ScriptioContinuaCjk),
            "LogographicCjk" => Some(Self::LogographicCjk),
            _ => None,
        }
    }
}

/// Detecta empíricamente el script ISO 15924 dominante sobre los primeros 200 versículos del corpus (`SLICE-EKO-MOD-05`).
pub fn detect_dominant_iso15924_script_from_verses(verses: &[(String, String)]) -> &'static str {
    let mut counts: HashMap<&'static str, usize> = HashMap::new();
    let mut has_kana = false;
    for (_, txt) in verses.iter().take(200) {
        for ch in txt.chars() {
            let cp = ch as u32;
            if is_common_editorial_cp(cp) {
                continue;
            }
            let bucket = if is_latin_letter_cp(cp) {
                "Latn"
            } else if (0x0400..=0x052F).contains(&cp) {
                "Cyrl"
            } else if (0x0590..=0x05FF).contains(&cp) {
                "Hebr"
            } else if (0x0370..=0x03FF).contains(&cp) || (0x1F00..=0x1FFF).contains(&cp) {
                "Grek"
            } else if (0x0600..=0x06FF).contains(&cp) || (0x0750..=0x077F).contains(&cp) {
                "Arab"
            } else if (0x0900..=0x097F).contains(&cp) {
                "Deva"
            } else if (0x0980..=0x09FF).contains(&cp) {
                "Beng"
            } else if (0x0A00..=0x0A7F).contains(&cp) {
                "Guru"
            } else if (0x0A80..=0x0AFF).contains(&cp) {
                "Gujr"
            } else if (0x0B00..=0x0B7F).contains(&cp) {
                "Orya"
            } else if (0x0B80..=0x0BFF).contains(&cp) {
                "Taml"
            } else if (0x0C00..=0x0C7F).contains(&cp) {
                "Telu"
            } else if (0x0C80..=0x0CFF).contains(&cp) {
                "Knda"
            } else if (0x0D00..=0x0D7F).contains(&cp) {
                "Mlym"
            } else if (0x0D80..=0x0DFF).contains(&cp) {
                "Sinh"
            } else if (0x0E00..=0x0E7F).contains(&cp) {
                "Thai"
            } else if (0x0F00..=0x0FFF).contains(&cp) {
                "Tibt"
            } else if (0x1000..=0x109F).contains(&cp) {
                "Mymr"
            } else if (0x1780..=0x17FF).contains(&cp) {
                "Khmr"
            } else if (0x0E80..=0x0EFF).contains(&cp) {
                "Laoo"
            } else if (0x1200..=0x137F).contains(&cp) {
                "Ethi"
            } else if (0x10A0..=0x10FF).contains(&cp) {
                "Geor"
            } else if (0x0530..=0x058F).contains(&cp) {
                "Armn"
            } else if (0xAC00..=0xD7AF).contains(&cp) || (0x1100..=0x11FF).contains(&cp) {
                "Hang"
            } else if (0x3040..=0x30FF).contains(&cp) {
                has_kana = true;
                "Jpan"
            } else if (0x4E00..=0x9FFF).contains(&cp) || (0x3400..=0x4DBF).contains(&cp) {
                "Hans"
            } else {
                continue;
            };
            *counts.entry(bucket).or_insert(0) += 1;
        }
    }
    if has_kana {
        return "Jpan";
    }
    counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0)))
        .map(|(script, _)| script)
        .unwrap_or("Latn")
}

pub fn resolve_empirical_script_for_corpus(
    declared_script: &str,
    verses: &[(String, String)],
) -> &'static str {
    let detected = detect_dominant_iso15924_script_from_verses(verses);
    if detected == "Hans" && declared_script.trim().eq_ignore_ascii_case("Hant") {
        return "Hant";
    }
    detected
}

/// Resuelve el script `ISO 15924` para el candado `P3` (`D6-HRV`), evitando caer falsamente a `Latn`
/// en lenguas no listadas en el mapa estático (`ahr`, `alw`, `bfz`, `bdv`, `Zzzz`).
pub fn resolve_corpus_script_for_p3(
    lang_code: &str,
    verses: &[(String, String)],
) -> &'static str {
    let lc = lang_code.trim().to_ascii_lowercase();
    let known = matches!(
        lc.as_str(),
        "he" | "heb"
            | "hbo"
            | "grc"
            | "el"
            | "ell"
            | "ar"
            | "arb"
            | "fa"
            | "pes"
            | "ur"
            | "urd"
            | "ru"
            | "rus"
            | "srp"
            | "ukr"
            | "bel"
            | "bul"
            | "mkd"
            | "kaz"
            | "kir"
            | "tgk"
            | "hi"
            | "hin"
            | "npi"
            | "nep"
            | "mar"
            | "san"
            | "mai"
            | "bn"
            | "ben"
            | "asm"
            | "ta"
            | "tam"
            | "te"
            | "tel"
            | "kn"
            | "kan"
            | "ml"
            | "mal"
            | "gu"
            | "guj"
            | "pa"
            | "pan"
            | "or"
            | "ori"
            | "si"
            | "sin"
            | "th"
            | "tha"
            | "lo"
            | "lao"
            | "my"
            | "mya"
            | "km"
            | "khm"
            | "bo"
            | "bod"
            | "ka"
            | "kat"
            | "hy"
            | "hye"
            | "am"
            | "amh"
            | "ti"
            | "tir"
            | "syr"
            | "syc"
            | "dv"
            | "div"
            | "zh-hans"
            | "hans"
            | "cmn"
            | "zh-hant"
            | "hant"
            | "ja"
            | "jpn"
            | "ko"
            | "kor"
            | "kore"
    );
    if known {
        return iso15924_script_from_lang_fallback(lang_code);
    }
    detect_dominant_iso15924_script_from_verses(verses)
}

/// Techo máximo de versículos con `|z| > 6.5` estratificado por familia tipológica (`D8-HRV`).
pub fn p2_extreme_tail_ceiling_count(
    lang_code: &str,
    verse_count: usize,
    min_floor: usize,
) -> usize {
    let lc = lang_code.trim().to_ascii_lowercase();
    let fam = LanguageFamilyEntropyClass::from_lang(&lc);
    let is_high_dispersion = !matches!(
        fam,
        LanguageFamilyEntropyClass::SemiticAbjad | LanguageFamilyEntropyClass::HellenicPolytonic
    ) && matches!(
        lc.as_str(),
        "beo" | "stp" | "nah" | "arp" | "oji" | "cre" | "bla" | "chy" | "ulk" | "anh" | "wro" | "bea"
    );
    let ceil_pct = typology_bounds_doc()
        .p2_tail_ceilings_pct
        .as_ref()
        .map(|s| {
            if is_high_dispersion {
                s.non_ie_high_dispersion
            } else {
                s.default_ie_semitic
            }
        })
        .unwrap_or(if is_high_dispersion { 0.75 } else { 0.20 });
    let allowed = (((verse_count as f64) * ceil_pct) / 100.0).ceil() as usize;
    allowed.max(min_floor)
}

pub fn strip_canonized_apparatus_spans(text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('⟦') {
        out.push_str(&rest[..start]);
        if let Some(end_rel) = rest[start..].find('⟧') {
            rest = &rest[start + end_rel + '⟧'.len_utf8()..];
        } else {
            return Err(
                "P3 UAX#24 apparatus closure failure: unclosed '⟦' without matching '⟧'"
                    .to_string(),
            );
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// Devuelve `true` para escrituras sin delimitador obligatorio de palabra por espacio (`ARB-EKOVOZ-158`).
pub fn is_scriptio_continua_script(script: &str) -> bool {
    matches!(
        script.trim().to_ascii_lowercase().as_str(),
        "thai" | "mymr" | "myanmar" | "khmr" | "khmer" | "laoo" | "lao" | "hans" | "hant" | "hani" | "jpan" | "japanese"
    )
}

/// Resuelve el código `ISO 15924` de respaldo cuando un caller legado solo pasa `lang_code`.
pub fn iso15924_script_from_lang_fallback(lang_code: &str) -> &'static str {
    match lang_code.trim().to_ascii_lowercase().as_str() {
        "he" | "heb" | "hbo" => "Hebr",
        "grc" | "el" | "ell" => "Grek",
        "ar" | "arb" | "fa" | "pes" | "ur" | "urd" => "Arab",
        "ru" | "rus" | "srp" | "ukr" | "bel" | "bul" | "mkd" | "kaz" | "kir" | "tgk" => "Cyrl",
        "hi" | "hin" | "npi" | "nep" | "mar" | "san" | "mai" => "Deva",
        "bn" | "ben" | "asm" => "Beng",
        "ta" | "tam" => "Taml",
        "te" | "tel" => "Telu",
        "kn" | "kan" => "Knda",
        "ml" | "mal" => "Mlym",
        "gu" | "guj" => "Gujr",
        "pa" | "pan" => "Guru",
        "or" | "ori" => "Orya",
        "si" | "sin" => "Sinh",
        "th" | "tha" => "Thai",
        "lo" | "lao" => "Laoo",
        "my" | "mya" => "Mymr",
        "km" | "khm" => "Khmr",
        "bo" | "bod" => "Tibt",
        "ka" | "kat" => "Geor",
        "hy" | "hye" => "Armn",
        "am" | "amh" | "ti" | "tir" => "Ethi",
        "syr" | "syc" => "Syrc",
        "dv" | "div" => "Thaa",
        "zh-hans" | "hans" | "cmn" => "Hans",
        "zh-hant" | "hant" => "Hant",
        "ja" | "jpn" => "Jpan",
        "ko" | "kor" => "Kore",
        _ => "Latn",
    }
}

fn is_common_editorial_cp(cp: u32) -> bool {
    cp <= 0x0040
        || (0x005B..=0x0060).contains(&cp)
        || (0x007B..=0x00BF).contains(&cp)
        || (0x02B0..=0x036F).contains(&cp) // spacing modifiers + combining diacritics
        || (0x1DC0..=0x1DFF).contains(&cp) // combining diacritical marks supplement
        || (0x2000..=0x206F).contains(&cp) // general punctuation & zero-width joiners
        || (0x2150..=0x218F).contains(&cp)
        || (0x27E6..=0x27E9).contains(&cp) // mathematical/apparatus white brackets
        || (0x2E00..=0x2E7F).contains(&cp) // supplemental punctuation
        || (0x3014..=0x301B).contains(&cp) // tortoiseshell brackets (Swete CATSS apparatus)
        || (0xFE00..=0xFE0F).contains(&cp)
        || (0xFE20..=0xFE2F).contains(&cp)
}

fn is_latin_letter_cp(cp: u32) -> bool {
    (0x0041..=0x005A).contains(&cp)
        || (0x0061..=0x007A).contains(&cp)
        || (0x00C0..=0x00D6).contains(&cp)
        || (0x00D8..=0x00F6).contains(&cp)
        || (0x00F8..=0x02AF).contains(&cp)
        || (0x1D00..=0x1DBF).contains(&cp)
        || (0x1E00..=0x1EFF).contains(&cp)
        || (0xA720..=0xA7FF).contains(&cp)
}

/// Comprueba si un punto de código pertenece al script `ISO 15924` declarado o a signos editoriales comunes.
pub fn iso15924_codepoint_allowed(script: &str, cp: u32) -> bool {
    if is_common_editorial_cp(cp) {
        return true;
    }
    let norm = script.trim().to_ascii_lowercase();
    if norm.is_empty() || norm == "latn" || norm.starts_with("latin") {
        return is_latin_letter_cp(cp) || (0x2C60..=0x2C7F).contains(&cp);
    }
    if is_latin_letter_cp(cp) {
        return false;
    }
    match norm.as_str() {
        "hebr" | "hebrew" => (0x0590..=0x05FF).contains(&cp) || (0xFB1D..=0xFB4F).contains(&cp),
        "grek" | "greek" => (0x0370..=0x03FF).contains(&cp) || (0x1F00..=0x1FFF).contains(&cp),
        "arab" | "arabic" | "aran" => {
            (0x0600..=0x06FF).contains(&cp)
                || (0x0750..=0x077F).contains(&cp)
                || (0x08A0..=0x08FF).contains(&cp)
                || (0xFB50..=0xFDFF).contains(&cp)
                || (0xFE70..=0xFEFF).contains(&cp)
        }
        "cyrl" | "cyrillic" => {
            (0x0400..=0x052F).contains(&cp)
                || (0x2DE0..=0x2DFF).contains(&cp)
                || (0xA640..=0xA69F).contains(&cp)
        }
        "deva" | "devanagari" => (0x0900..=0x097F).contains(&cp) || (0xA8E0..=0xA8FF).contains(&cp),
        "beng" | "bengali" => (0x0980..=0x09FF).contains(&cp) || matches!(cp, 0x0964 | 0x0965),
        "taml" | "tamil" => (0x0B80..=0x0BFF).contains(&cp) || matches!(cp, 0x0964 | 0x0965),
        "telu" | "telugu" => (0x0C00..=0x0C7F).contains(&cp) || matches!(cp, 0x0964 | 0x0965),
        "knda" | "kannada" => (0x0C80..=0x0CFF).contains(&cp) || matches!(cp, 0x0964 | 0x0965),
        "mlym" | "malayalam" => (0x0D00..=0x0D7F).contains(&cp) || matches!(cp, 0x0964 | 0x0965),
        "gujr" | "gujarati" => (0x0A80..=0x0AFF).contains(&cp) || matches!(cp, 0x0964 | 0x0965),
        "guru" | "gurmukhi" => (0x0A00..=0x0A7F).contains(&cp) || matches!(cp, 0x0964 | 0x0965),
        "orya" | "oriya" => (0x0B00..=0x0B7F).contains(&cp) || matches!(cp, 0x0964 | 0x0965),
        "sinh" | "sinhala" => (0x0D80..=0x0DFF).contains(&cp),
        "thai" => (0x0E00..=0x0E7F).contains(&cp),
        "laoo" | "lao" => (0x0E80..=0x0EFF).contains(&cp),
        "tibt" | "tibetan" => (0x0F00..=0x0FFF).contains(&cp),
        "mymr" | "myanmar" | "burmese" => {
            (0x1000..=0x109F).contains(&cp)
                || (0xA9E0..=0xA9FF).contains(&cp)
                || (0xAA60..=0xAA7F).contains(&cp)
        }
        "geor" | "georgian" => (0x10A0..=0x10FF).contains(&cp) || (0x1C90..=0x1CBF).contains(&cp),
        "ethi" | "ethiopic" => {
            (0x1200..=0x139F).contains(&cp)
                || (0x2D80..=0x2DDF).contains(&cp)
                || (0xAB00..=0xAB2F).contains(&cp)
        }
        "armn" | "armenian" => (0x0530..=0x058F).contains(&cp) || (0xFB13..=0xFB17).contains(&cp),
        "syrc" | "syriac" => (0x0700..=0x074F).contains(&cp) || (0x0860..=0x086F).contains(&cp),
        "thaa" | "thaana" => (0x0780..=0x07BF).contains(&cp),
        "khmr" | "khmer" => (0x1780..=0x17FF).contains(&cp) || (0x19E0..=0x19FF).contains(&cp),
        "tfng" | "tifinagh" => (0x2D30..=0x2D7F).contains(&cp),
        "hans" | "hant" | "hani" | "cjk" => {
            (0x2E80..=0x2FDF).contains(&cp)
                || (0x3000..=0x303F).contains(&cp)
                || (0x3400..=0x4DBF).contains(&cp)
                || (0x4E00..=0x9FFF).contains(&cp)
                || (0xF900..=0xFAFF).contains(&cp)
                || (0xFF00..=0xFFEF).contains(&cp)
                || (0x20000..=0x2CEAF).contains(&cp)
        }
        "jpan" | "japanese" => {
            (0x2E80..=0x2FDF).contains(&cp)
                || (0x3000..=0x30FF).contains(&cp)
                || (0x31F0..=0x31FF).contains(&cp)
                || (0x3400..=0x4DBF).contains(&cp)
                || (0x4E00..=0x9FFF).contains(&cp)
                || (0xFF00..=0xFFEF).contains(&cp)
                || (0x20000..=0x2CEAF).contains(&cp)
        }
        "kore" | "hang" | "korean" | "hangul" => {
            (0x1100..=0x11FF).contains(&cp)
                || (0x3000..=0x303F).contains(&cp)
                || (0x3130..=0x318F).contains(&cp)
                || (0x3400..=0x4DBF).contains(&cp)
                || (0x4E00..=0x9FFF).contains(&cp)
                || (0xAC00..=0xD7AF).contains(&cp)
                || (0xF900..=0xFAFF).contains(&cp)
                || (0xFF00..=0xFFEF).contains(&cp)
                || (0x20000..=0x2CEAF).contains(&cp)
        }
        _ => true,
    }
}

/// Candado $\mathcal{P}_3$ (`UAX #24`) guiado explícitamente por `script` (`ISO 15924`) para **cualquier** lengua.
pub fn verify_lock_p3_script_uax24_for_script(
    lang_code: &str,
    script: &str,
    verse_text: &str,
) -> Result<(), String> {
    let forbidden_diuus = concat!("Diú", "ūs");
    if verse_text.contains(forbidden_diuus) {
        return Err(format!(
            "P3 UAX#24 failure: synthetic token '{}' detected in '{}' verse",
            forbidden_diuus, lang_code
        ));
    }
    let norm_script = script.trim().to_ascii_lowercase();
    let is_latn = norm_script.is_empty() || norm_script == "latn" || norm_script.starts_with("latin");
    if is_latn {
        for c in verse_text.chars() {
            let cp = c as u32;
            if matches!(cp, 0x27E6 | 0x27E7) {
                continue;
            }
            if !iso15924_codepoint_allowed("Latn", cp) {
                return Err(format!(
                    "P3 UAX#24 failure: foreign script codepoint U+{:04X} ('{}') detected in Latn corpus '{}'",
                    cp, c, lang_code
                ));
            }
        }
        return Ok(());
    }

    let stripped = strip_canonized_apparatus_spans(verse_text)?;
    if matches!(lang_code, "ru" | "ko") && stripped.contains('[') {
        return Err(format!(
            "P3 UAX#24 failure: unresolved square bracket '[' in '{}' verse",
            lang_code
        ));
    }
    for c in stripped.chars() {
        let cp = c as u32;
        if c.is_ascii_alphabetic() || (is_latin_letter_cp(cp) && cp > 0x007F) {
            return Err(format!(
                "P3 UAX#24 failure: Latin character U+{:04X} ('{}') leaked in non-Latn corpus '{}'",
                cp, c, lang_code
            ));
        }
        if !iso15924_codepoint_allowed(script, cp) {
            return Err(format!(
                "P3 UAX#24 failure: cross-script codepoint U+{:04X} ('{}') detected in '{}' ({})",
                cp, c, lang_code, script
            ));
        }
    }
    Ok(())
}

fn registry_script_for_lang(lang_code: &str) -> Option<&'static str> {
    static REGISTRY_SCRIPTS: std::sync::OnceLock<HashMap<String, String>> =
        std::sync::OnceLock::new();
    let map = REGISTRY_SCRIPTS.get_or_init(|| {
        let mut out = HashMap::new();
        let root = editorial_core::language::resolve_workspace_root();
        if let Ok(reg) =
            crate::web_data::corpora_registry::load_and_validate_corpora_registry(&root)
        {
            for e in reg.corpus {
                let sc = e.script.trim();
                if !sc.is_empty() {
                    out.insert(e.lang_code.trim().to_ascii_lowercase(), sc.to_string());
                }
            }
        }
        out
    });
    map.get(&lang_code.trim().to_ascii_lowercase())
        .map(String::as_str)
}

/// Candado $\mathcal{P}_3$ (`UAX #24`) con respaldo automático `ISO 15924` para callers sin metadata explícita.
pub fn verify_lock_p3_unicode_script_purity_uax24(
    lang_code: &str,
    verse_text: &str,
) -> Result<(), String> {
    let script = registry_script_for_lang(lang_code)
        .unwrap_or_else(|| iso15924_script_from_lang_fallback(lang_code));
    verify_lock_p3_script_uax24_for_script(lang_code, script, verse_text)
}

fn shannon_char_entropy_bits(text: &str) -> f64 {
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut total = 0usize;
    for ch in text.chars().filter(|c| !c.is_whitespace()) {
        *counts.entry(ch).or_insert(0) += 1;
        total += 1;
    }
    if total == 0 {
        return 0.0;
    }
    let n = total as f64;
    counts
        .values()
        .map(|&c| {
            let p = c as f64 / n;
            -p * p.log2()
        })
        .sum()
}

/// Entrada estructurada de cuarentena para ingestas nuevas que incumplen SPDX o candados `P2/P3` (`SLICE-R13-13`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorporaQuarantineEntry {
    pub lang_code: String,
    pub reason: String,
}

/// Resumen estratificado por `LanguageFamilyEntropyClass` de auditoría sobre corpus nuevos sin abortar packs válidos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorporaAuditSummary {
    pub accepted_langs: Vec<String>,
    pub quarantined: Vec<CorporaQuarantineEntry>,
}

/// Entrada enriquecida con `entropy_class` y `script` (`ISO 15924`) desde `corpora_registry.toml` (`SLICE-EKO-TIER-A04`).
pub struct RegistryAuditInput<'a> {
    pub lang_code: &'a str,
    pub spdx_license: &'a str,
    pub verses: &'a [(String, String)],
    pub expected_books: usize,
    pub entropy_class: &'a str,
    pub script: &'a str,
}

/// Audita un lote usando `entropy_class` y `script` declarados, evitando cuarentena falsa en *scriptio continua*
/// y evaluando `UAX #24` real en el `100%` de las lenguas (`ARB-EKOVOZ-158`).
pub fn audit_corpora_batch_with_registry_metadata(
    entries: &[RegistryAuditInput<'_>],
) -> CorporaAuditSummary {
    let mut accepted_langs = Vec::new();
    let mut quarantined = Vec::new();

    for entry in entries {
        if !crate::web_data::corpora_registry::is_open_redistributable_spdx(entry.spdx_license) {
            quarantined.push(CorporaQuarantineEntry {
                lang_code: entry.lang_code.to_string(),
                reason: format!("SPDX non-redistributable: {}", entry.spdx_license),
            });
            continue;
        }
        if entry.verses.is_empty() || entry.expected_books == 0 {
            quarantined.push(CorporaQuarantineEntry {
                lang_code: entry.lang_code.to_string(),
                reason: "Empty verse stream or expected_books=0".to_string(),
            });
            continue;
        }
        let fam = if entry.entropy_class.trim().is_empty()
            || entry.entropy_class.trim() == "IndoEuropeanAlphabetic"
        {
            let derived = super::typology_catalog::infer_entropy_class_for_iso3_and_script(
                entry.lang_code,
                entry.script,
            );
            LanguageFamilyEntropyClass::from_label(derived)
                .unwrap_or_else(|| LanguageFamilyEntropyClass::from_lang(entry.lang_code))
        } else {
            LanguageFamilyEntropyClass::from_label(entry.entropy_class)
                .unwrap_or_else(|| LanguageFamilyEntropyClass::from_lang(entry.lang_code))
        };
        let (min_gpt, max_gpt) = fam.valid_graphemes_per_token_bounds();
        let script = if entry.script.trim().is_empty() {
            iso15924_script_from_lang_fallback(entry.lang_code)
        } else {
            super::typology_catalog::normalize_declared_iso15924_script(entry.script)
                .unwrap_or_else(|| entry.script.trim())
        };
        let space_free =
            is_scriptio_continua_script(script) || fam == LanguageFamilyEntropyClass::ScriptioContinuaCjk;
        let mut fail_reason: Option<String> = None;

        for (vref, txt) in entry.verses {
            if txt.trim().is_empty()
                || txt.contains('\0')
                || txt.contains('\u{FFFD}')
                || txt.contains('\\')
            {
                fail_reason = Some(format!("Invalid USFM backslash, NUL or U+FFFD at {}", vref));
                break;
            }
            let p3_text: std::borrow::Cow<'_, str> =
                if entry.lang_code != "he"
                    && super::typology_catalog::is_canonical_hebrew_acrostic_chapter(vref)
                {
                    std::borrow::Cow::Owned(
                        txt.chars()
                            .filter(|&c| !('\u{0591}'..='\u{05EA}').contains(&c))
                            .collect(),
                    )
                } else {
                    std::borrow::Cow::Borrowed(txt.as_str())
                };
            if let Err(e) =
                verify_lock_p3_script_uax24_for_script(entry.lang_code, script, &p3_text)
            {
                fail_reason = Some(format!("P3 UAX24 failure at {}: {}", vref, e));
                break;
            }
            if space_free {
                let char_len = txt.chars().filter(|c| !c.is_whitespace()).count();
                if char_len > 2_500 {
                    fail_reason = Some(format!(
                        "P2/P3 scriptio continua verse length {} > 2500 at {}",
                        char_len, vref
                    ));
                    break;
                }
                if char_len >= 24 {
                    let h = shannon_char_entropy_bits(txt);
                    if h < 1.8 {
                        fail_reason = Some(format!(
                            "P2/P3 scriptio continua entropy {:.2} bits/char < 1.80 at {}",
                            h, vref
                        ));
                        break;
                    }
                }
            } else {
                let words: Vec<&str> = txt.split_whitespace().collect();
                if words.len() >= 12 {
                    let graphemes: usize = words.iter().map(|w| w.chars().count()).sum();
                    let mean_gpt = graphemes as f64 / words.len() as f64;
                    if !(min_gpt..=max_gpt).contains(&mean_gpt) {
                        fail_reason = Some(format!(
                            "P2/P3 family bounds [{:.1},{:.1}] {:?} at {}: density {:.2}",
                            min_gpt, max_gpt, fam, vref, mean_gpt
                        ));
                        break;
                    }
                }
            }
        }

        if let Some(reason) = fail_reason {
            quarantined.push(CorporaQuarantineEntry {
                lang_code: entry.lang_code.to_string(),
                reason,
            });
        } else {
            accepted_langs.push(entry.lang_code.to_string());
        }
    }

    CorporaAuditSummary {
        accepted_langs,
        quarantined,
    }
}

/// Audita un lote `(lang_code, spdx_license, verses, expected_books)` conectando `LanguageFamilyEntropyClass` (`P2/P3`)
/// y aislando entradas defectuosas en `quarantined` en lugar de abortar packs válidos (`D10-R13`, `SLICE-R13-13`).
#[cfg(test)]
pub fn audit_corpora_batch_with_typological_quarantine<'a>(
    entries: &'a [(&'a str, &'a str, &'a [(String, String)], usize)],
) -> CorporaAuditSummary {
    let wrapped: Vec<RegistryAuditInput<'a>> = entries
        .iter()
        .map(|&(lang_code, spdx_license, verses, expected_books)| RegistryAuditInput {
            lang_code,
            spdx_license,
            verses,
            expected_books,
            entropy_class: "",
            script: iso15924_script_from_lang_fallback(lang_code),
        })
        .collect();
    audit_corpora_batch_with_registry_metadata(&wrapped)
}

#[cfg(test)]
mod r13_quarantine_tests {
    use super::*;

    #[test]
    fn test_r13_quarantine_accepts_polysynthetic_and_quarantines_nd_or_usfm_leak() {
        let good_stp = vec![(
            "MAT.5.3".to_string(),
            "Mɨ jiimɨꞌn gu Dios bhaankam tɨɨꞌn yaꞌ puiꞌ jiꞌx".to_string(),
        )];
        let bad_nd = vec![(
            "GEN.1.1".to_string(),
            "En el principio creó Dios los cielos y la tierra".to_string(),
        )];
        let dirty_usfm = vec![(
            "GEN.1.1".to_string(),
            "\\v 1 En el principio creó Dios".to_string(),
        )];

        let batch = vec![
            ("stp", "CC-BY-4.0", good_stp.as_slice(), 27usize),
            ("xyz", "CC-BY-NC-ND-4.0", bad_nd.as_slice(), 66usize),
            ("es", "PD", dirty_usfm.as_slice(), 66usize),
        ];
        let summary = audit_corpora_batch_with_typological_quarantine(&batch);
        assert_eq!(summary.accepted_langs, vec!["stp".to_string()]);
        assert_eq!(summary.quarantined.len(), 2);
        assert_eq!(summary.quarantined[0].lang_code, "xyz");
        assert!(summary.quarantined[0].reason.contains("SPDX"));
        assert_eq!(summary.quarantined[1].lang_code, "es");
        assert!(summary.quarantined[1].reason.contains("backslash"));
    }

    #[test]
    fn test_scriptio_continua_thai_and_myanmar_pass_without_whitespace() {
        let thai_verse = vec![(
            "GEN.1.1".to_string(),
            "ในปฐมกาลพระเจ้าทรงเนรมิตสร้างฟ้าสวรรค์และแผ่นดินโลก".to_string(),
        )];
        let mya_verse = vec![(
            "GEN.1.1".to_string(),
            "အစအဦး၌ဘုရားသခင်သည်ကောင်းကင်နှင့်မြေကြီးကိုဖန်ဆင်းတော်မူ၏။".to_string(),
        )];
        let batch = vec![
            RegistryAuditInput {
                lang_code: "tha",
                spdx_license: "PD",
                verses: &thai_verse,
                expected_books: 66,
                entropy_class: "ScriptioContinuaCjk",
                script: "Thai",
            },
            RegistryAuditInput {
                lang_code: "mya",
                spdx_license: "PD",
                verses: &mya_verse,
                expected_books: 66,
                entropy_class: "ScriptioContinuaCjk",
                script: "Mymr",
            },
        ];
        let summary = audit_corpora_batch_with_registry_metadata(&batch);
        assert!(
            summary.quarantined.is_empty(),
            "Unexpected quarantine: {:?}",
            summary.quarantined
        );
        assert_eq!(
            summary.accepted_langs,
            vec!["tha".to_string(), "mya".to_string()]
        );
    }

    #[test]
    fn test_uax24_catches_foreign_leak_in_ron_and_tha() {
        let ron_leak = vec![("GEN.1.1".to_string(), "La început Богом a făcut cerurile".to_string())];
        let tha_leak = vec![(
            "GEN.1.1".to_string(),
            "ในปฐมกาลพระเจ้าทรงเนรมิตสร้าง heaven และโลก".to_string(),
        )];
        let batch = vec![
            RegistryAuditInput {
                lang_code: "ron",
                spdx_license: "PD",
                verses: &ron_leak,
                expected_books: 66,
                entropy_class: "IndoEuropeanAlphabetic",
                script: "Latn",
            },
            RegistryAuditInput {
                lang_code: "tha",
                spdx_license: "PD",
                verses: &tha_leak,
                expected_books: 66,
                entropy_class: "ScriptioContinuaCjk",
                script: "Thai",
            },
        ];
        let summary = audit_corpora_batch_with_registry_metadata(&batch);
        assert!(summary.accepted_langs.is_empty());
        assert_eq!(summary.quarantined.len(), 2);
        assert!(summary.quarantined[0].reason.contains("UAX24"));
        assert!(summary.quarantined[1].reason.contains("UAX24"));
    }

    #[test]
    fn test_mod05_mod07_empirical_script_detector_and_tonal_isolating_yoruba_bounds() {
        let zh_verses = vec![(
            "GEN.1.1".to_string(),
            "起初，上帝创造天地。".to_string(),
        )];
        assert_eq!(detect_dominant_iso15924_script_from_verses(&zh_verses), "Hans");
        assert_eq!(resolve_empirical_script_for_corpus("Hant", &zh_verses), "Hant");

        let yor_verses = vec![(
            "GEN.19.32".to_string(),
            "Wá, jẹ́ kí á fún baba wa ní ọtí wáìnì mu, kí á sì bá a sùn láti mú irú-ọmọ jáde".to_string(),
        )];
        let yor_batch = vec![RegistryAuditInput {
            lang_code: "yor",
            spdx_license: "CC-BY-SA-4.0",
            verses: &yor_verses,
            expected_books: 66,
            entropy_class: "TonalIsolating",
            script: "Latn",
        }];
        let yor_summary = audit_corpora_batch_with_registry_metadata(&yor_batch);
        assert!(yor_summary.quarantined.is_empty(), "{:?}", yor_summary.quarantined);
        assert!(is_critical_nt_tr_srgnt_variant("MAT.18.11"));
        assert!(!is_critical_nt_tr_srgnt_variant("GEN.1.1"));
        assert!(is_valid_short_verse_bridge_or_variant("HAT.5.23", "⟦—⟧"));
        assert!(!is_valid_short_verse_bridge_or_variant("GEN.1.1", "x"));
    }

    #[test]
    fn test_hrv05_p3_resolves_empirical_script_for_ahr_alw_bfz_bdv_without_latn_fallback() {
        let ahr = vec![("GEN.1.1".to_string(), "सुरुमातमा देवले आकास अनि धरती बनाय".to_string())];
        let alw = vec![("MAT.1.1".to_string(), "መጽሐፈ ትውልድ ዘኢየሱስ ክርስቶስ".to_string())];
        let bdv = vec![("MAT.1.1".to_string(), "ଇସା ମସିହଙ୍କ ବଂଶାବଳୀ".to_string())];
        assert_eq!(resolve_corpus_script_for_p3("ahr", &ahr), "Deva");
        assert_eq!(resolve_corpus_script_for_p3("alw", &alw), "Ethi");
        assert_eq!(resolve_corpus_script_for_p3("bdv", &bdv), "Orya");
        assert!(verify_lock_p3_script_uax24_for_script("ahr", "Deva", &ahr[0].1).is_ok());
        assert!(verify_lock_p3_script_uax24_for_script("alw", "Ethi", &alw[0].1).is_ok());
        assert!(verify_lock_p3_script_uax24_for_script("bdv", "Orya", &bdv[0].1).is_ok());
    }

    #[test]
    fn test_hrv07_typology_tail_ceiling_accepts_beo_high_dispersion_and_rejects_truncation() {
        assert_eq!(p2_extreme_tail_ceiling_count("es", 31_102, 5), 63);
        let beo_cap = p2_extreme_tail_ceiling_count("beo", 30_057, 3);
        assert!(beo_cap >= 195 && beo_cap <= 230, "expected ~226 for beo, got {}", beo_cap);
    }

    #[test]
    fn test_hrv2_08_family_auto_derivation_and_14_acrostics() {
        let mal_v = vec![(
            "GEN.1.1".to_string(),
            "ആദിയിൽ ദൈവം ആകാശവും ഭൂമിയും സൃഷ്ടിച്ചു അതിമനോഹരമായ പ്രകാശവും സമുദ്രങ്ങളും ജീവജാലങ്ങളും പർവ്വതങ്ങളും വൃക്ഷലതാദികളും നിർമ്മിച്ചു സർവ്വശക്തൻ വചനം അരുളി".to_string(),
        )];
        let bla_v = vec![(
            "GEN.1.1".to_string(),
            "Nitsitapiisinni omahksspatsikoyiistsi aahkamaapohtaawa otahkoiyissistsi niitsitapiikoan omahksskootsi".to_string(),
        )];
        let uig_ok = vec![(
            "PSA.34.1".to_string(),
            "א מەن ھەممە ۋاقىتتا پەرۋەردىگارغا مەدھىيە ئوقۇيمەن".to_string(),
        )];
        let uig_bad = vec![(
            "GEN.1.1".to_string(),
            "א باشلىنىشتا خۇدا ئاسمان بىلەن زېمىننى ياراتتى".to_string(),
        )];
        let res = audit_corpora_batch_with_registry_metadata(&[
            RegistryAuditInput {
                lang_code: "mal",
                spdx_license: "CC-BY-SA-4.0",
                verses: &mal_v,
                expected_books: 66,
                entropy_class: "IndoEuropeanAlphabetic",
                script: "Mlym",
            },
            RegistryAuditInput {
                lang_code: "bla",
                spdx_license: "PD",
                verses: &bla_v,
                expected_books: 66,
                entropy_class: "IndoEuropeanAlphabetic",
                script: "Latn",
            },
            RegistryAuditInput {
                lang_code: "uig",
                spdx_license: "PD",
                verses: &uig_ok,
                expected_books: 66,
                entropy_class: "IndoEuropeanAlphabetic",
                script: "Arab",
            },
        ]);
        assert_eq!(res.accepted_langs, vec!["mal", "bla", "uig"], "{:?}", res.quarantined);

        let rej = audit_corpora_batch_with_registry_metadata(&[RegistryAuditInput {
            lang_code: "uig",
            spdx_license: "PD",
            verses: &uig_bad,
            expected_books: 66,
            entropy_class: "Turkic",
            script: "Arab",
        }]);
        assert_eq!(rej.quarantined.len(), 1);
        assert!(rej.quarantined[0].reason.contains("UAX24"));
    }

    #[test]
    fn test_d15_rc_hebrew_niqqud_acrostic_passes_while_cdz_and_pua_stay_quarantined() {
        let tdx_ok = vec![(
            "PSA.112.1".to_string(),
            "\u{05D0}\u{05BC} Midera ani Jehovah!".to_string(),
        )];
        let cdz_bad = vec![("LUK.1.53".to_string(), "ରଙ୍ଗେ ରିଜ /kateye ଏମ".to_string())];
        let pua_bad = vec![("GEN.1.1".to_string(), "\u{E2FA} ቃል".to_string())];

        let ok_res = audit_corpora_batch_with_registry_metadata(&[RegistryAuditInput {
            lang_code: "tdx",
            spdx_license: "CC-BY-SA-4.0",
            verses: &tdx_ok,
            expected_books: 66,
            entropy_class: "AgglutinativeBantuTurkic",
            script: "Latn",
        }]);
        assert_eq!(ok_res.accepted_langs, vec!["tdx"], "{:?}", ok_res.quarantined);

        let bad_cdz = audit_corpora_batch_with_registry_metadata(&[RegistryAuditInput {
            lang_code: "cdz",
            spdx_license: "CC-BY-SA-4.0",
            verses: &cdz_bad,
            expected_books: 10,
            entropy_class: "IndoEuropeanAlphabetic",
            script: "Orya",
        }]);
        assert_eq!(bad_cdz.quarantined.len(), 1);

        let bad_pua = audit_corpora_batch_with_registry_metadata(&[RegistryAuditInput {
            lang_code: "gmv",
            spdx_license: "CC-BY-SA-4.0",
            verses: &pua_bad,
            expected_books: 27,
            entropy_class: "AfroAsiatic",
            script: "Ethi",
        }]);
        assert_eq!(bad_pua.quarantined.len(), 1);
    }
}
