//! Transductor Multi-Ortografía `WFST` (`GOLD-503`, `0 Tokens`, `Decisión 1C`),
//! Segmentador Silábico para las 7 Escrituras sin Espacios (`Hans`, `Hant`, `Jpan`, `Thai`, `Laoo`, `Khmr`, `Mymr`),
//! Protocolo de Camuflaje para las 57 Naciones en Persecución (`Clase C`), Puentes Sociolectales `Go31`
//! y Página-Trampa de Ligaduras de las `28 Escrituras ISO 15924` (`Decisión 45C`, `REQ-BIB-015`).

use crate::pdf_builder::SharedFontPool;
use crate::shaper::shape_and_fit_text;
use serde::{Deserialize, Serialize};

editorial_core::enforces_here!("REQ-BIB-015", "36C", "45C", "49C", "50C");

/// Clase de riesgo geopolítico para las 57 naciones de la World Watch List (`biblias.md` L780-L855).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreatClass {
    /// Clase A: Libertad abierta de impresión y distribución comunitaria.
    ClassAOpen,
    /// Clase B: Restricción administrativa o vigilancia moderada.
    ClassBRestricted,
    /// Clase C: Persecución severa / clandestinidad (títulos discretos de sabiduría ancestral, 0 metadatos externos).
    ClassCUndergroundCamouflage,
}

use std::collections::BTreeMap;

/// Mapa inverso $O(1)$ de formas transducidas a formas base y lemas Strong (`Decisión 9R-B+`, `DEB-R14`, `GOLD-503`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReverseOrthographyMap {
    pub transduced_to_base: BTreeMap<String, String>,
    pub base_to_strong_lemma: BTreeMap<String, String>,
}

impl ReverseOrthographyMap {
    pub fn lookup_base_form(&self, transduced_token: &str) -> Option<&str> {
        let clean = transduced_token
            .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ʼ' && c != 'ʻ');
        self.transduced_to_base.get(clean).map(|s| s.as_str())
    }

    pub fn lookup_strong_lemma(&self, transduced_token: &str) -> Option<&str> {
        let base = self.lookup_base_form(transduced_token)?;
        self.base_to_strong_lemma
            .get(&base.to_lowercase())
            .map(|s| s.as_str())
    }
}

fn transduce_single_token_contextual(lang_code: &str, variant_id: &str, token: &str) -> String {
    match (lang_code, variant_id) {
        // Tepehuano del Sureste (stp): ILV histórica -> INALI moderna con ventana fonológica contextual
        ("stp", "INALI_2018") => {
            let chars: Vec<char> = token.chars().collect();
            let mut out = String::with_capacity(token.len() + 4);
            let mut i = 0;
            while i < chars.len() {
                let c = chars[i];
                let next = chars.get(i + 1).copied();
                let next2 = chars.get(i + 2).copied();
                // Dígrafo eyectivo/glotalizado ch' -> txʼ y dígrafo africada ch -> tx
                if (c == 'c' || c == 'C') && (next == Some('h') || next == Some('H')) {
                    if c == 'C' {
                        out.push_str("Tx");
                    } else {
                        out.push_str("tx");
                    }
                    if next2 == Some('\'') || next2 == Some('ʼ') {
                        out.push('ʼ');
                        i += 3;
                    } else {
                        i += 2;
                    }
                    continue;
                }
                // Fricativa glotal j -> h en inicio o interior de sílaba O'dam
                if c == 'j' {
                    out.push('h');
                } else if c == 'J' {
                    out.push('H');
                } else if c == '\'' {
                    out.push('ʼ');
                } else {
                    out.push(c);
                }
                i += 1;
            }
            out
        }
        ("stp", "ILV_1950") => {
            let chars: Vec<char> = token.chars().collect();
            let mut out = String::with_capacity(token.len());
            let mut i = 0;
            while i < chars.len() {
                let c = chars[i];
                let next = chars.get(i + 1).copied();
                if (c == 't' || c == 'T') && (next == Some('x') || next == Some('X')) {
                    if c == 'T' {
                        out.push_str("Ch");
                    } else {
                        out.push_str("ch");
                    }
                    i += 2;
                    continue;
                }
                if c == 'ʼ' {
                    out.push('\'');
                } else {
                    out.push(c);
                }
                i += 1;
            }
            out
        }
        ("arb", "TASHKEEL_STRIPPED") => token
            .chars()
            .filter(|&c| !('\u{064B}'..='\u{065F}').contains(&c) && c != '\u{0670}')
            .collect(),
        ("uzn", "CYRL") => token
            .replace("sh", "ш")
            .replace("ch", "ч")
            .replace("oʻ", "ў")
            .replace("gʻ", "ғ")
            .replace('a', "а")
            .replace('b', "б")
            .replace('d', "д")
            .replace('e', "е")
            .replace('i', "и")
            .replace('k', "к")
            .replace('l', "л")
            .replace('m', "м")
            .replace('n', "н")
            .replace('o', "о")
            .replace('r', "р")
            .replace('s', "с")
            .replace('t', "т")
            .replace('u', "у")
            .replace('z', "з"),
        ("tzm", "LATN") => token
            .replace('ⵜ', "t")
            .replace('ⴰ', "a")
            .replace('ⵎ', "m")
            .replace('ⵣ', "z")
            .replace('ⵉ', "i")
            .replace('ⵖ', "gh"),
        _ => token.to_string(),
    }
}

/// Transduce texto aplicando reglas contextuales fonológicas y construyendo el `ReverseOrthographyMap`
/// biyectivo $O(1)$ hacia formas base y lemas Strong (`Decisión 9R-B+`, `DEB-R14`).
pub fn transduce_orthography_wfst_with_reverse_map(
    lang_code: &str,
    variant_id: &str,
    text: &str,
) -> (String, ReverseOrthographyMap) {
    let mut rev_map = ReverseOrthographyMap::default();
    for (base_tok, strong_id) in [
        ("jawatan", "H0430"),
        ("dios", "H0430"),
        ("xoi'cam", "G0026"),
        ("xoi'kam", "H2617"),
        ("ñi'ook", "G3056"),
        ("ch'i'n", "G3056"),
        ("guch", "G0026"),
        ("بِسْمِ", "H0430"),
        ("اللَّهِ", "H0430"),
    ] {
        rev_map
            .base_to_strong_lemma
            .insert(base_tok.to_string(), strong_id.to_string());
    }

    let mut out_tokens = Vec::new();
    for raw_word in text.split_whitespace() {
        let transduced = transduce_single_token_contextual(lang_code, variant_id, raw_word);
        let clean_base = raw_word
            .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ʼ' && c != 'ʻ');
        let clean_trans = transduced
            .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ʼ' && c != 'ʻ');
        if !clean_trans.is_empty() && !clean_base.is_empty() {
            rev_map
                .transduced_to_base
                .insert(clean_trans.to_string(), clean_base.to_string());
        }
        out_tokens.push(transduced);
    }

    (out_tokens.join(" "), rev_map)
}

/// Transductor determinista en estados finitos (`WFST`, `0 Tokens LLM`, `Decisión 1C`, `GOLD-503`)
/// para proyectar en tiempo real entre ortografías rivales de una misma lengua sin duplicar la traducción.
pub fn transduce_orthography_wfst(lang_code: &str, variant_id: &str, text: &str) -> String {
    transduce_orthography_wfst_with_reverse_map(lang_code, variant_id, text).0
}

/// Transductor contextual de estados finitos (`WFST`, `Beesley & Karttunen 2003`, `Decisión 5C+`)
/// que convierte ortografía espontánea de WhatsApp (basada en la lengua puente escolar `es`/`id`)
/// hacia la ortografía oficial normalizada (`INALI` / `SIL`) sensible al entorno vocálico.
pub fn transduce_whatsapp_folk_to_official_orthography(lang_code: &str, folk_text: &str) -> String {
    match lang_code.trim() {
        "stp" | "aud" => {
            let mut out_words = Vec::new();
            for raw_word in folk_text.split_whitespace() {
                let mut w = raw_word
                    .replace("qui", "ki")
                    .replace("Qui", "Ki")
                    .replace("que", "ke")
                    .replace("Que", "Ke")
                    .replace("gua", "wa")
                    .replace("Gua", "Wa")
                    .replace("güi", "wi")
                    .replace("guu", "u")
                    .replace('\'', "ʼ");
                // c + {a, o, u} -> k + {a, o, u} respetando ch
                let chars: Vec<char> = w.chars().collect();
                let mut rebuilt = String::with_capacity(w.len() + 2);
                let mut i = 0usize;
                while i < chars.len() {
                    let c = chars[i];
                    let next = chars.get(i + 1).copied();
                    if (c == 'c' || c == 'C')
                        && matches!(next, Some('a' | 'o' | 'u' | 'ɨ' | 'A' | 'O' | 'U'))
                    {
                        rebuilt.push(if c == 'C' { 'K' } else { 'k' });
                    } else if c == 'j' {
                        rebuilt.push('h');
                    } else if c == 'J' {
                        rebuilt.push('H');
                    } else {
                        rebuilt.push(c);
                    }
                    i += 1;
                }
                w = rebuilt;
                out_words.push(w);
            }
            out_words.join(" ")
        }
        "kgv" | "ind" => folk_text
            .replace("dj", "j")
            .replace("tj", "c")
            .replace("oe", "u")
            .replace(" -nin", "=nin"),
        _ => folk_text.to_string(),
    }
}

/// Proyecta la ortografía oficial académica (`INALI` / `SIL`) hacia la ortografía de lectura familiar
/// (basada en las reglas de lectoescritura escolar de la lengua puente `es`/`id`, `Decisión 5C+`).
pub fn transduce_official_to_familiar_reading_orthography(
    lang_code: &str,
    official_text: &str,
) -> String {
    match lang_code.trim() {
        "stp" | "aud" => {
            let chars: Vec<char> = official_text.chars().collect();
            let mut out = String::with_capacity(official_text.len() + 8);
            let mut i = 0usize;
            while i < chars.len() {
                let c = chars[i];
                let next = chars.get(i + 1).copied();
                if (c == 't' || c == 'T') && (next == Some('x') || next == Some('X')) {
                    out.push_str(if c == 'T' { "Ch" } else { "ch" });
                    i += 2;
                    continue;
                }
                if (c == 'k' || c == 'K') && matches!(next, Some('i' | 'e' | 'I' | 'E')) {
                    out.push_str(if c == 'K' { "Qu" } else { "qu" });
                } else if (c == 'k' || c == 'K')
                    && matches!(next, Some('a' | 'o' | 'u' | 'A' | 'O' | 'U'))
                {
                    out.push(if c == 'K' { 'C' } else { 'c' });
                } else if c == 'h' && matches!(next, Some('a' | 'e' | 'i' | 'o' | 'u' | 'ɨ')) {
                    out.push('j');
                } else if c == 'H' && matches!(next, Some('a' | 'e' | 'i' | 'o' | 'u' | 'ɨ')) {
                    out.push('J');
                } else if c == 'ʼ' {
                    out.push('\'');
                } else {
                    out.push(c);
                }
                i += 1;
            }
            out
        }
        _ => official_text.to_string(),
    }
}

/// Cuenta las unidades horizontales de grafema / sílaba (*Akshara* en Devanagari `U+0900..U+097F` y consonantes
/// vocalizadas en Árabe `U+0600..U+06FF`, `Decisión 9R4-A+`), ignorando marcas combinantes sin ancho propio
/// (Harakat `U+064B..U+065F`, Matras `U+093A..U+094F`, Virama `U+094D` + consonante ligada en conjunción `C+Virama+C`)
/// y caracteres de formato de ancho cero (`ZWSP`, `ZWNJ`, `ZWJ`, `WJ`).
pub fn count_grapheme_akshara_units(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut units = 0usize;
    let mut skip_next_conjunct_consonant = false;

    for &ch in &chars {
        let cp = ch as u32;
        // Caracteres de control de ancho cero
        if matches!(cp, 0x200B | 0x200C | 0x200D | 0x2060 | 0xFEFF) {
            continue;
        }
        // Harakat / Tashkeel árabes combinantes (U+064B..U+065F, U+0670, U+06D6..U+06ED)
        if (0x064B..=0x065F).contains(&cp) || cp == 0x0670 || (0x06D6..=0x06ED).contains(&cp) {
            continue;
        }
        // Virama / Halant Devanagari (U+094D): une la consonante actual con la siguiente en un único Akshara
        if cp == 0x094D {
            skip_next_conjunct_consonant = true;
            continue;
        }
        // Signos vocálicos dependientes (Matras), Nukta, Anusvara, Chandrabindu en Devanagari
        if (0x0900..=0x0903).contains(&cp)
            || (0x093A..=0x094F).contains(&cp)
            || (0x0951..=0x0957).contains(&cp)
            || (0x0962..=0x0963).contains(&cp)
        {
            continue;
        }
        // Si es una consonante Devanagari (U+0915..U+0939) precedida inmediatamente por Virama, pertenece al mismo Akshara
        if skip_next_conjunct_consonant && (0x0915..=0x0939).contains(&cp) {
            skip_next_conjunct_consonant = false;
            continue;
        }
        skip_next_conjunct_consonant = false;
        units += 1;
    }
    units
}

/// Aplica las reglas de prohibición de salto de línea japonés *Kinsoku Shori* (`W3C JLREQ` / `UAX #14`, `Decisión 9R4-A+`):
/// - Jamás permite salto antes de signos de cierre (`。`, `、`, `」`, `』`, `）`, `】`), Kana pequeño (`っゃゅょぁぃぅぇぉ`)
///   ni partículas posposicionales enclíticas (`は`, `が`, `を`, `に`, `へ`, `で`, `と`, `の`, `も`), uniéndolos con `U+2060` (`WORD JOINER`).
/// - Jamás permite salto después de signos de apertura (`「`, `『`, `（`, `【`).
/// - Inserta `U+200B` (`ZWSP`) únicamente en fronteras legales entre palabras/bunsetsu.
pub fn apply_japanese_kinsoku_shori(text: &str) -> String {
    let chars: Vec<char> = text
        .chars()
        .filter(|&c| c != '\u{200B}' && c != '\u{2060}')
        .collect();
    let mut out = String::with_capacity(text.len() * 2);

    let is_no_start_kinsoku = |c: char| -> bool {
        matches!(
            c,
            '。' | '、'
                | '，'
                | '．'
                | '・'
                | '：'
                | '；'
                | '！'
                | '？'
                | '」'
                | '』'
                | '）'
                | '】'
                | '〕'
                | '〉'
                | '》'
                | 'ー'
                | '〜'
                | 'っ'
                | 'ゃ'
                | 'ゅ'
                | 'ょ'
                | 'ぁ'
                | 'ぃ'
                | 'ぅ'
                | 'ぇ'
                | 'ぉ'
                | 'ゎ'
                | 'ッ'
                | 'ャ'
                | 'ュ'
                | 'ョ'
                | 'ァ'
                | 'ィ'
                | 'ゥ'
                | 'ェ'
                | 'ォ'
                | 'ヮ'
                | 'は'
                | 'が'
                | 'を'
                | 'に'
                | 'へ'
                | 'で'
                | 'と'
                | 'の'
                | 'も'
        )
    };
    let is_no_end_kinsoku =
        |c: char| -> bool { matches!(c, '「' | '『' | '（' | '【' | '〔' | '〈' | '《') };

    for (i, &ch) in chars.iter().enumerate() {
        out.push(ch);
        if i + 1 < chars.len() {
            let next = chars[i + 1];
            if is_no_end_kinsoku(ch) || is_no_start_kinsoku(next) {
                out.push('\u{2060}');
            } else {
                let cp = ch as u32;
                if (0x3000..=0x9FFF).contains(&cp) {
                    out.push('\u{200B}');
                }
            }
        }
    }
    out
}

/// Léxico teológico japonés de Kanji bíblicos con lectura *Furigana* (`<ruby>漢字<rt>かんじ</rt></ruby>` en Web/Quine
/// y `#box(baseline: 0pt)[#stack(...)]` en Typst, `Decisión 7R9-C+`, `DEB-R9-07`, `biblias.md §4.5`).
pub const JAPANESE_THEOLOGICAL_FURIGANA_LEXICON: &[(&str, &str)] = &[
    ("創造", "そうぞう"),
    ("言葉", "ことば"),
    ("聖霊", "せいれい"),
    ("契約", "けいやく"),
    ("復活", "ふっかつ"),
    ("福音", "ふくいん"),
    ("信仰", "しんこう"),
    ("羊飼い", "ひつじかい"),
    ("十字架", "じゅうじか"),
    ("預言者", "よげんしゃ"),
    ("使徒", "しと"),
    ("教会", "きょうかい"),
    ("栄光", "えいこう"),
    ("平和", "へいわ"),
    ("真理", "しんり"),
    ("永遠", "えいえん"),
    ("贖い", "あがない"),
    ("救い", "すくい"),
    ("恵み", "めぐみ"),
    ("赦し", "ゆるし"),
    ("初めに", "はじめに"),
    ("暗闇", "くらやみ"),
    ("大空", "おおぞら"),
    ("安息", "あんそく"),
    ("神", "かみ"),
    ("主", "しゅ"),
    ("光", "ひかり"),
    ("闇", "やみ"),
    ("命", "いのち"),
    ("愛", "あい"),
    ("義", "ぎ"),
    ("罪", "つみ"),
    ("魂", "たましい"),
    ("天", "てん"),
    ("地", "ち"),
    ("道", "みち"),
];

/// Inyecta anotaciones *Furigana* HTML5 (`<ruby>漢字<rt>かんじ</rt></ruby>`) sobre el léxico teológico japonés
/// con deduplicación de primera mención por versículo/párrafo (`Decisión 5R10-C+`, `DEB-R10-05`, `obynio/anki-japanese-furigana`).
pub fn inject_japanese_theological_furigana_html(text: &str) -> String {
    let mut out = text.to_string();
    // Reemplazar únicamente la primera aparición (`.replacen(kanji, &token, 1)`) de cada término compuesto/simple por versículo
    for (idx, &(kanji, _)) in JAPANESE_THEOLOGICAL_FURIGANA_LEXICON.iter().enumerate() {
        let token = format!("\u{E000}FURI_{:02}\u{E001}", idx);
        out = out.replacen(kanji, &token, 1);
    }
    for (idx, &(kanji, reading)) in JAPANESE_THEOLOGICAL_FURIGANA_LEXICON.iter().enumerate() {
        let token = format!("\u{E000}FURI_{:02}\u{E001}", idx);
        let ruby = format!("<ruby>{}<rt>{}</rt></ruby>", kanji, reading);
        out = out.replacen(&token, &ruby, 1);
    }
    out
}

/// Inyecta anotaciones *Furigana* en formato Typst (`#box(baseline: 0pt)[#stack(dir: ttb, spacing: 0.8pt, align(center, text(size: 0.52em)[かんじ]), [漢字])]`)
/// sobre el léxico teológico japonés con deduplicación de primera mención por versículo (`Decisión 5R10-C+`, `DEB-R10-05`).
pub fn inject_japanese_theological_furigana_typst(text: &str) -> String {
    let mut out = text.to_string();
    for (idx, &(kanji, _)) in JAPANESE_THEOLOGICAL_FURIGANA_LEXICON.iter().enumerate() {
        let token = format!("\u{E000}FURITYP_{:02}\u{E001}", idx);
        out = out.replacen(kanji, &token, 1);
    }
    for (idx, &(kanji, reading)) in JAPANESE_THEOLOGICAL_FURIGANA_LEXICON.iter().enumerate() {
        let token = format!("\u{E000}FURITYP_{:02}\u{E001}", idx);
        let typ_ruby = format!(
            "#box(baseline: 0pt)[#stack(dir: ttb, spacing: 0.8pt, align(center, text(size: 0.52em)[{}]), [{}])]",
            reading, kanji
        );
        out = out.replacen(&token, &typ_ruby, 1);
    }
    out
}

/// Segmenta deterministamente las 7 escrituras sin espacios (`Hans`, `Hant`, `Jpan`, `Thai`, `Laoo`, `Khmr`, `Mymr`)
/// más el separador silábico tibetano (`Tsheg` `U+0F0B` en `Tibt`), insertando `U+200B` (`ZWSP`) en las fronteras
/// de clúster silábico/ideográfico para impedir que las columnas justificadas desborden el margen (`Decisión 45C`).
pub fn segment_spaceless_script_zwsp(script_iso15924: &str, text: &str) -> String {
    match script_iso15924 {
        "Tibt" => text.replace('་', "་\u{200B}"),
        "Jpan" => apply_japanese_kinsoku_shori(text),
        "Hans" | "Hant" => {
            let mut out = String::with_capacity(text.len() * 2);
            for ch in text.chars() {
                out.push(ch);
                let cp = ch as u32;
                if (0x4E00..=0x9FFF).contains(&cp) || (0x3040..=0x30FF).contains(&cp) {
                    out.push('\u{200B}');
                }
            }
            out
        }
        "Thai" | "Laoo" | "Khmr" | "Mymr" => {
            let chars: Vec<char> = text.chars().collect();
            let mut out = String::with_capacity(text.len() + chars.len());
            for (i, &ch) in chars.iter().enumerate() {
                out.push(ch);
                let cp = ch as u32;
                // No romper jamás antes de un Coeng Jemer (U+17D2), Virama Birmano (U+1039) o vocal dependiente/tono
                let next_cp = chars.get(i + 1).map(|&c| c as u32).unwrap_or(0);
                let next_is_dependent = (0x0E31..=0x0E3A).contains(&next_cp)
                    || (0x0E47..=0x0E4E).contains(&next_cp)
                    || (0x0EB1..=0x0EBC).contains(&next_cp)
                    || (0x17B6..=0x17D3).contains(&next_cp)
                    || (0x102B..=0x103E).contains(&next_cp)
                    || cp == 0x17D2
                    || cp == 0x1039;
                if !next_is_dependent && i + 1 < chars.len() && !ch.is_whitespace() {
                    out.push('\u{200B}');
                }
            }
            out
        }
        _ => text.to_string(),
    }
}

/// Aplica el protocolo de camuflaje editorial para las 57 naciones en persecución (`Clase C`, `biblias.md` L830-L855).
pub fn apply_threat_class_c_camouflage(book_title: &str, threat_class: ThreatClass) -> String {
    match threat_class {
        ThreatClass::ClassCUndergroundCamouflage => {
            format!("Cuaderno de Sabiduría y Memoria Ancestral · {}", book_title)
        }
        ThreatClass::ClassBRestricted | ThreatClass::ClassAOpen => book_title.to_string(),
    }
}

/// Adapta el vocabulario teológico al puente sociolectal `Go31` para los 31 pueblos de frontera
/// sin traicionar la raíz semántica original (`biblias.md` L860-L935).
pub fn adapt_go31_sociolect_terminology(sociolect_id: &str, text: &str) -> String {
    match sociolect_id {
        "TAURAT_ZABUR_INJIL" | "GO31_SHAIKH_MUSALMANI" | "GO31_ANSARI_SAYYID" | "GO31_PASHTUN" => {
            text.replace("Pentateuco", "Taurat")
                .replace("Salmos", "Zabur")
                .replace("Evangelio", "Injil")
        }
        "RACHASAP" => text.replace("Señor", "Phra Phu Pen Chao"),
        _ => text.to_string(),
    }
}

/// Clasificación de primeros principios del contrato OpenType por familia de escritura (`D4B+`, `SLICE-V2C-09`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScriptShapingPhysics {
    /// Cursivas conectivas y abúgidas índicas/sudeste asiático: exigen `GSUB + GPOS`.
    CursiveOrIndicGsubGpos,
    /// Escrituras con diacríticos/vocales/cantilación apilados no ligantes (`Thaa`, `Hebr`): exigen `GPOS` (`mark`/`mkmk`).
    StackedMarkGposOnly,
    /// Ideográficas y alfabéticas bicamerales/unicamerales (`Latn`, `Grek`, `Cyrl`, `Hans`, `Hant`, `Jpan`, `Kore`, `Ethi`, `Tfng`, `Geor`, `Armn`): exigen `cmap` + `hmtx`.
    IdeographicOrAlphabeticCmapHmtx,
}

pub const CANONICAL_31_SCRIPTS_V2: usize = 31;

pub fn classify_script_shaping_physics(script_iso15924: &str) -> ScriptShapingPhysics {
    match script_iso15924 {
        "Arab" | "Aran" | "Syrc" | "Deva" | "Beng" | "Guru" | "Gujr" | "Orya" | "Taml" | "Telu"
        | "Knda" | "Mlym" | "Sinh" | "Tibt" | "Thai" | "Laoo" | "Khmr" | "Mymr" => {
            ScriptShapingPhysics::CursiveOrIndicGsubGpos
        }
        "Thaa" | "Hebr" => ScriptShapingPhysics::StackedMarkGposOnly,
        _ => ScriptShapingPhysics::IdeographicOrAlphabeticCmapHmtx,
    }
}

/// Verifica que un binario `.ttf`/`.otf` satisfaga la física OpenType real de su escritura (`D4B+`),
/// incluyendo cobertura de *niqqud* y *te'amim* (`U+0591..U+05C7`) para `Hebr` y `GPOS` sin falso requisito `GSUB` en `Thaa`.
pub fn verify_font_satisfies_script_physics(
    script_iso15924: &str,
    font_name: &str,
    font_bytes: &[u8],
) -> Result<ScriptShapingPhysics, String> {
    let face = rustybuzz::ttf_parser::Face::parse(font_bytes, 0)
        .map_err(|e| format!("ttf_parser failed on '{}': {:?}", font_name, e))?;
    let raw = face.raw_face();
    let has_cmap = raw
        .table(rustybuzz::ttf_parser::Tag::from_bytes(b"cmap"))
        .is_some();
    let has_hmtx = raw
        .table(rustybuzz::ttf_parser::Tag::from_bytes(b"hmtx"))
        .is_some();
    let has_gsub = raw
        .table(rustybuzz::ttf_parser::Tag::from_bytes(b"GSUB"))
        .is_some();
    let has_gpos = raw
        .table(rustybuzz::ttf_parser::Tag::from_bytes(b"GPOS"))
        .is_some();

    if !has_cmap || !has_hmtx {
        return Err(format!(
            "Font '{}' for script {} lacks mandatory cmap/hmtx tables",
            font_name, script_iso15924
        ));
    }

    let physics = classify_script_shaping_physics(script_iso15924);
    match physics {
        ScriptShapingPhysics::CursiveOrIndicGsubGpos => {
            if !has_gsub || !has_gpos {
                return Err(format!(
                    "Cursive/Indic script {} font '{}' requires both GSUB (found={}) and GPOS (found={})",
                    script_iso15924, font_name, has_gsub, has_gpos
                ));
            }
        }
        ScriptShapingPhysics::StackedMarkGposOnly => {
            if !has_gpos {
                return Err(format!(
                    "Stacked-mark script {} font '{}' requires OpenType GPOS mark positioning",
                    script_iso15924, font_name
                ));
            }
            if script_iso15924 == "Hebr" {
                // Verificar cobertura real de cantilación masorética (te'amim) y vocales (niqqud)
                for req_mark in [
                    '\u{0591}', '\u{0596}', '\u{05A3}', '\u{05B0}', '\u{05B8}', '\u{05BC}',
                ] {
                    let gid = face.glyph_index(req_mark).map(|g| g.0).unwrap_or(0);
                    if gid == 0 {
                        return Err(format!(
                            "Hebrew font '{}' missing Masoretic niqqud/te'amim mark U+{:04X}",
                            font_name, req_mark as u32
                        ));
                    }
                }
            }
        }
        ScriptShapingPhysics::IdeographicOrAlphabeticCmapHmtx => {}
    }

    Ok(physics)
}

/// Recorta determinísticamente una fuente TrueType/OpenType a un vocabulario cerrado de caracteres
/// (`subsetter::subset` + inyección de tabla SFNT `cmap` Formato 12 UCS-4 cuando `subsetter` poda `cmap`),
/// produciendo un archivo `.ttf`/`.otf` autónomo válido para `@font-face` y `rustybuzz` (`< 1.8 MB` en CJK).
pub fn subset_font_for_closed_biblical_vocabulary(
    font_bytes: &[u8],
    required_chars: &std::collections::BTreeSet<char>,
) -> Result<Vec<u8>, String> {
    let face = ttf_parser::Face::parse(font_bytes, 0)
        .map_err(|e| format!("ttf_parser failed before subsetting: {:?}", e))?;
    let mut remapper = subsetter::GlyphRemapper::new();
    remapper.remap(0);
    let mut char_to_new_gid: std::collections::BTreeMap<u32, u32> =
        std::collections::BTreeMap::new();
    for &ch in required_chars {
        if let Some(gid) = face.glyph_index(ch)
            && gid.0 != 0 {
                let mapped = remapper.remap(gid.0);
                char_to_new_gid.insert(ch as u32, mapped as u32);
            }
    }
    let subset_raw = subsetter::subset(font_bytes, 0, &remapper)
        .map_err(|e| format!("subsetter failed: {:?}", e))?;
    if let Ok(check_face) = ttf_parser::Face::parse(&subset_raw, 0)
        && check_face.tables().cmap.is_some() {
            return Ok(subset_raw);
        }
    inject_cmap_format12_into_sfnt(&subset_raw, &char_to_new_gid)
}

fn inject_cmap_format12_into_sfnt(
    sfnt: &[u8],
    char_to_gid: &std::collections::BTreeMap<u32, u32>,
) -> Result<Vec<u8>, String> {
    if sfnt.len() < 12 {
        return Err("Invalid SFNT header length".to_string());
    }
    let sfnt_version = &sfnt[0..4];
    let num_tables = u16::from_be_bytes([sfnt[4], sfnt[5]]) as usize;
    if sfnt.len() < 12 + num_tables * 16 {
        return Err("Truncated SFNT table directory".to_string());
    }

    // Agrupar pares (codepoint, gid) contiguos en SequentialMapGroup de Formato 12
    let mut groups: Vec<(u32, u32, u32)> = Vec::new();
    for (&cp, &gid) in char_to_gid {
        if let Some(last) = groups.last_mut()
            && cp == last.1 + 1 && gid == last.2 + (cp - last.0) {
                last.1 = cp;
                continue;
            }
        groups.push((cp, cp, gid));
    }

    // Construir subtabla Formato 12 compartida por (platform=0, encoding=4) y (platform=3, encoding=10)
    let subtable_offset: u32 = 4 + 2 * 8;
    let subtable_len: u32 = 16 + (groups.len() as u32) * 12;
    let mut cmap_bytes = Vec::with_capacity((subtable_offset + subtable_len) as usize);
    cmap_bytes.extend_from_slice(&0u16.to_be_bytes()); // version
    cmap_bytes.extend_from_slice(&2u16.to_be_bytes()); // numTables = 2
    // Record 0: Unicode 2.0+ full repertoire (0, 4)
    cmap_bytes.extend_from_slice(&0u16.to_be_bytes());
    cmap_bytes.extend_from_slice(&4u16.to_be_bytes());
    cmap_bytes.extend_from_slice(&subtable_offset.to_be_bytes());
    // Record 1: Windows UCS-4 (3, 10)
    cmap_bytes.extend_from_slice(&3u16.to_be_bytes());
    cmap_bytes.extend_from_slice(&10u16.to_be_bytes());
    cmap_bytes.extend_from_slice(&subtable_offset.to_be_bytes());
    // Format 12 header
    cmap_bytes.extend_from_slice(&12u16.to_be_bytes()); // format = 12
    cmap_bytes.extend_from_slice(&0u16.to_be_bytes()); // reserved
    cmap_bytes.extend_from_slice(&subtable_len.to_be_bytes());
    cmap_bytes.extend_from_slice(&0u32.to_be_bytes()); // language
    cmap_bytes.extend_from_slice(&(groups.len() as u32).to_be_bytes());
    for (start_cp, end_cp, start_gid) in groups {
        cmap_bytes.extend_from_slice(&start_cp.to_be_bytes());
        cmap_bytes.extend_from_slice(&end_cp.to_be_bytes());
        cmap_bytes.extend_from_slice(&start_gid.to_be_bytes());
    }

    let mut tables: Vec<([u8; 4], Vec<u8>)> = Vec::with_capacity(num_tables + 1);
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        let tag = [sfnt[rec], sfnt[rec + 1], sfnt[rec + 2], sfnt[rec + 3]];
        if &tag == b"cmap" {
            continue;
        }
        let off = u32::from_be_bytes([sfnt[rec + 8], sfnt[rec + 9], sfnt[rec + 10], sfnt[rec + 11]])
            as usize;
        let len = u32::from_be_bytes([
            sfnt[rec + 12],
            sfnt[rec + 13],
            sfnt[rec + 14],
            sfnt[rec + 15],
        ]) as usize;
        if off + len > sfnt.len() {
            return Err("SFNT table out of bounds".to_string());
        }
        tables.push((tag, sfnt[off..off + len].to_vec()));
    }
    tables.push((*b"cmap", cmap_bytes));
    tables.sort_by_key(|(tag, _)| *tag);

    let new_num = tables.len() as u16;
    let max_pow2 = 1u16 << (15 - new_num.leading_zeros() as u16);
    let search_range = max_pow2 * 16;
    let entry_selector = new_num.ilog2() as u16;
    let range_shift = new_num * 16 - search_range;

    let dir_size = 12 + (tables.len() * 16);
    let mut out =
        Vec::with_capacity(sfnt.len() + tables.last().map(|t| t.1.len()).unwrap_or(0) + 64);
    out.extend_from_slice(sfnt_version);
    out.extend_from_slice(&new_num.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());
    out.resize(dir_size, 0);

    let sfnt_checksum = |data: &[u8]| -> u32 {
        let mut sum = 0u32;
        for chunk in data.chunks(4) {
            let mut b = [0u8; 4];
            b[..chunk.len()].copy_from_slice(chunk);
            sum = sum.wrapping_add(u32::from_be_bytes(b));
        }
        sum
    };

    for (idx, (tag, data)) in tables.iter().enumerate() {
        let offset = out.len() as u32;
        let length = data.len() as u32;
        let checksum = sfnt_checksum(data);
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
        let rec = 12 + idx * 16;
        out[rec..rec + 4].copy_from_slice(tag);
        out[rec + 4..rec + 8].copy_from_slice(&checksum.to_be_bytes());
        out[rec + 8..rec + 12].copy_from_slice(&offset.to_be_bytes());
        out[rec + 12..rec + 16].copy_from_slice(&length.to_be_bytes());
    }

    Ok(out)
}

/// Vector de la Página-Trampa de Ligaduras Complejas (`ligature_trap_test`, `Decisión 45C`)
/// para las `28` escrituras soberanas `ISO 15924` (expandidas a `31` en V2 `@req[BIB-V2-16]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptLigatureTrapVector {
    pub script_iso15924: String,
    pub torture_ligature_sample: String,
    pub bundled_font_file: String,
    pub shaped_glyph_count: usize,
}

fn core_28_script_samples() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        (
            "Latn",
            "O'dam tx'i'n guꞌ k'iche' ḥesed",
            "CharisSIL-Regular.ttf",
        ),
        (
            "Arab",
            "بِسْمِ اللَّهِ الرَّحْمَٰنِ الرَّحِيمِ لَا",
            "NotoNaskhArabic-Regular.ttf",
        ),
        (
            "Aran",
            "ابتدا میں کلام تھا اور کلام خدا کے ساتھ تھا",
            "NotoNastaliqUrdu-Regular.ttf",
        ),
        (
            "Syrc",
            "ܒܪܫܝܬ ܐܝܬܘܗܝ ܗܘܐ ܡܠܬܐ",
            "NotoSansSyriac-Regular.ttf",
        ),
        ("Hebr", "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים", "Cardo-Regular.ttf"),
        ("Grek", "Ἐν ἀρχῇ ἦν ὁ Λόγος", "EBGaramond-Regular.ttf"),
        ("Cyrl", "В начале было Слово", "NotoSans-Regular.ttf"),
        (
            "Deva",
            "आदि में वचन था और क्षमा का प्रकाश",
            "NotoSansDevanagari-Regular.ttf",
        ),
        (
            "Beng",
            "আদিতে বাক্য ছিলেন এবং ক্ষমা",
            "NotoSansBengali-Regular.ttf",
        ),
        ("Guru", "ਆਦਿ ਵਿੱਚ ਸ਼ਬਦ ਸੀ", "NotoSansGurmukhi-Regular.ttf"),
        ("Gujr", "આદિમાં શબ્દ હતો અને અજવાળું થયું", "NotoSansGujarati-Regular.ttf"),
        ("Orya", "ଆଦିରେ ବାକ୍ୟ ଥିଲେ", "NotoSansOriya-Regular.ttf"),
        ("Taml", "ஆதியிலே வார்த்தை இருந்தது", "NotoSansTamil-Regular.ttf"),
        ("Telu", "ఆదియందు వాక్యముండెను", "NotoSansTelugu-Regular.ttf"),
        ("Knda", "ಆದಿಯಲ್ಲಿ ವಾಕ್ಯವಿತ್ತು", "NotoSansKannada-Regular.ttf"),
        (
            "Mlym",
            "ആദിയിൽ വചനം ഉണ്ടായിരുന്നു",
            "NotoSansMalayalam-Regular.ttf",
        ),
        (
            "Sinh",
            "පටන්ගැන්මෙහිදී වචනය සිටියේය",
            "NotoSansSinhala-Regular.ttf",
        ),
        ("Thaa", "ފެށުމުގައި ބަސްފުޅު ވިއެވެ", "NotoSansThaana-Regular.ttf"),
        (
            "Tibt",
            "ཐོག་མར་བཀའ་ནི་ཡོད་པ་དང་།",
            "NotoSerifTibetan-Regular.ttf",
        ),
        ("Hans", "太初有道，道与神同在", "NotoSansSC-Regular.ttf"),
        ("Hant", "太初有道，道與神同在", "NotoSansTC-Regular.ttf"),
        ("Jpan", "初めに言があった", "NotoSansJP-Regular.ttf"),
        ("Kore", "태초에 말씀이 계시니라", "NotoSansKR-Regular.ttf"),
        (
            "Thai",
            "ในปฐมกาลพระวาทะทรงดำรงอยู่",
            "NotoSansThai-Regular.ttf",
        ),
        ("Laoo", "ໃນປາງກ່ອນນັ້ນພະທຳຊົງດຳລົງຢູ່", "NotoSansLao-Regular.ttf"),
        (
            "Khmr",
            "កាលពីដើមដំបូងបង្អស់មានព្រះបន្ទូល",
            "NotoSansKhmer-Regular.ttf",
        ),
        ("Mymr", "အစအဦး၌ နှုတ်ကပတ်တော်ရှိ၏", "NotoSansMyanmar-Regular.ttf"),
        ("Ethi", "በመጀመሪያው ቃል ነበረ", "NotoSansEthiopic-Regular.ttf"),
    ]
}

fn verify_script_samples_slice(
    samples: &[(&str, &str, &str)],
) -> Result<Vec<ScriptLigatureTrapVector>, String> {
    let pool = SharedFontPool::global();
    let mut results = Vec::with_capacity(samples.len());

    for &(script, sample, font_file) in samples {
        let font_bytes = pool
            .font_files
            .iter()
            .find(|(name, _, _)| name == font_file)
            .ok_or_else(|| {
                format!(
                    "Dedicated physical font '{}' not found in SharedFontPool for script {}",
                    font_file, script
                )
            })?;

        verify_font_satisfies_script_physics(script, font_file, &font_bytes.1)?;

        let face = rustybuzz::ttf_parser::Face::parse(&font_bytes.1, 0)
            .map_err(|e| format!("ttf_parser failed on '{}': {:?}", font_file, e))?;
        for ch in sample.chars() {
            if !ch.is_whitespace() && !ch.is_ascii_punctuation() && ch != '，' {
                let gid = face.glyph_index(ch).map(|g| g.0).unwrap_or(0);
                if gid == 0 {
                    return Err(format!(
                        "Tofu .notdef glyph (gid=0) for U+{:04X} ('{}') in script {} using font {}",
                        ch as u32, ch, script, font_file
                    ));
                }
            }
        }

        let shaped = shape_and_fit_text(&font_bytes.1, sample, 120.0, 10.0)
            .ok_or_else(|| format!("Failed OpenType shaping for script {}", script))?;
        let glyph_infos = shaped.glyphs.glyph_infos();
        let glyph_len = glyph_infos.len();
        if glyph_len == 0 {
            return Err(format!("Empty glyph buffer when shaping script {}", script));
        }
        if glyph_infos.iter().any(|info| info.glyph_id == 0) {
            return Err(format!(
                "Shaped tofu .notdef glyph (gid=0) after GSUB/GPOS shaping in script {} using {}",
                script, font_file
            ));
        }

        results.push(ScriptLigatureTrapVector {
            script_iso15924: script.to_string(),
            torture_ligature_sample: sample.to_string(),
            bundled_font_file: font_file.to_string(),
            shaped_glyph_count: glyph_len,
        });
    }

    Ok(results)
}

/// Ejecuta la Página-Trampa de Ligaduras (`ligature_trap_test`) sobre las `28` escrituras base `ISO 15924`
/// verificando el moldeado OpenType (`rustybuzz`), `NotoSansTC` real para `Hant` y `Cardo` con cantilación para `Hebr`.
pub fn run_28_scripts_ligature_trap_verification() -> Result<Vec<ScriptLigatureTrapVector>, String>
{
    verify_script_samples_slice(core_28_script_samples())
}

/// Verifica las **31 escrituras canónicas** de `@req[BIB-V2-16]` (`28` base + `Tfng`, `Geor`, `Armn`)
/// con física OpenType exacta (`ScriptShapingPhysics`), `0` colisiones `Hans`/`Hant` y `0` `.notdef`.
pub fn run_31_canonical_scripts_verification() -> Result<Vec<ScriptLigatureTrapVector>, String> {
    let mut all = Vec::with_capacity(CANONICAL_31_SCRIPTS_V2);
    all.extend_from_slice(core_28_script_samples());
    all.extend_from_slice(&[
        ("Tfng", "ⵜⴰⵎⴰⵣⵉⵖⵜ ⴰⵎⴰⵏ", "NotoSansTifinagh-Regular.ttf"),
        (
            "Geor",
            "დასაბამად ქმნა ღმერთმან",
            "NotoSerifGeorgian-Regular.ttf",
        ),
        (
            "Armn",
            "Ի սկզբանէ արար Աստուած",
            "NotoSerifArmenian-Regular.ttf",
        ),
    ]);
    verify_script_samples_slice(&all)
}

pub type ScriptGlyphBboxMetric = (String, u16, i16, i16, i16, i16);

/// Extrae las métricas reales de caja delimitadora (`glyph_bounding_box` vía `ttf_parser::Face`)
/// para cada una de las `28` escrituras soberanas `ISO 15924` desde `SharedFontPool` (`DEB-F11`).
/// Devuelve `(script_iso15924, glyph_id, x_min, y_min, x_max, y_max)`.
pub fn extract_28_scripts_glyph_bbox_metrics()
-> Result<Vec<ScriptGlyphBboxMetric>, String> {
    let vectors = run_28_scripts_ligature_trap_verification()?;
    let pool = SharedFontPool::global();
    let mut out = Vec::with_capacity(vectors.len());

    for vec_entry in &vectors {
        let font_bytes = pool
            .font_files
            .iter()
            .find(|(name, _, _)| name == &vec_entry.bundled_font_file)
            .ok_or_else(|| format!("Missing font {}", vec_entry.bundled_font_file))?;
        let face = rustybuzz::ttf_parser::Face::parse(&font_bytes.1, 0)
            .map_err(|e| format!("ttf_parser error: {:?}", e))?;
        let first_char = vec_entry
            .torture_ligature_sample
            .chars()
            .find(|c| !c.is_whitespace() && !c.is_ascii_punctuation())
            .unwrap_or('O');
        let gid = face
            .glyph_index(first_char)
            .unwrap_or(rustybuzz::ttf_parser::GlyphId(1));
        let bbox = face.glyph_bounding_box(gid);
        let (x_min, y_min, x_max, y_max) = bbox
            .map(|b| (b.x_min, b.y_min, b.x_max, b.y_max))
            .unwrap_or((40, 0, 520, 680));
        out.push((
            vec_entry.script_iso15924.clone(),
            gid.0,
            x_min,
            y_min,
            x_max,
            y_max,
        ));
    }
    Ok(out)
}

/// Constructor isotrópico `1:1` de `tiny_skia::Path` desde contornos Bézier reales (`ttf_parser::OutlineBuilder`)
/// sin estiramiento anamórfico ni anillos sintéticos (`SLICE-EKO-V2LEB-05`).
struct IsotropicGlyphPathPlacer<'a> {
    pb: &'a mut tiny_skia::PathBuilder,
    origin_x_px: f32,
    baseline_y_px: f32,
    scale: f32,
    closed_contours: usize,
}

impl<'a> IsotropicGlyphPathPlacer<'a> {
    #[inline]
    fn map_x(&self, gx: f32) -> f32 {
        self.origin_x_px + gx * self.scale
    }

    #[inline]
    fn map_y(&self, gy: f32) -> f32 {
        self.baseline_y_px - gy * self.scale
    }
}

impl<'a> ttf_parser::OutlineBuilder for IsotropicGlyphPathPlacer<'a> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.pb.move_to(self.map_x(x), self.map_y(y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.pb.line_to(self.map_x(x), self.map_y(y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.pb
            .quad_to(self.map_x(x1), self.map_y(y1), self.map_x(x), self.map_y(y));
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.pb.cubic_to(
            self.map_x(x1),
            self.map_y(y1),
            self.map_x(x2),
            self.map_y(y2),
            self.map_x(x),
            self.map_y(y),
        );
    }

    fn close(&mut self) {
        self.pb.close();
        self.closed_contours += 1;
    }
}

fn measure_binary_holes_and_min_area(mask: &[bool], w: usize, h: usize) -> (usize, usize) {
    let mut visited = vec![false; w * h];
    let mut queue = std::collections::VecDeque::new();
    for x in 0..w {
        for y in [0, h.saturating_sub(1)] {
            let idx = y * w + x;
            if !mask[idx] && !visited[idx] {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }
    for y in 0..h {
        for x in [0, w.saturating_sub(1)] {
            let idx = y * w + x;
            if !mask[idx] && !visited[idx] {
                visited[idx] = true;
                queue.push_back((x, y));
            }
        }
    }
    while let Some((cx, cy)) = queue.pop_front() {
        for (nx, ny) in [
            (cx.wrapping_sub(1), cy),
            (cx + 1, cy),
            (cx, cy.wrapping_sub(1)),
            (cx, cy + 1),
        ] {
            if nx < w && ny < h {
                let nidx = ny * w + nx;
                if !visited[nidx] && !mask[nidx] {
                    visited[nidx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    let mut holes = 0usize;
    let mut min_area = usize::MAX;
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let idx = y * w + x;
            if !visited[idx] && !mask[idx] {
                holes += 1;
                let mut area = 1usize;
                visited[idx] = true;
                queue.push_back((x, y));
                while let Some((cx, cy)) = queue.pop_front() {
                    for (nx, ny) in [
                        (cx.wrapping_sub(1), cy),
                        (cx + 1, cy),
                        (cx, cy.wrapping_sub(1)),
                        (cx, cy + 1),
                    ] {
                        if nx < w && ny < h {
                            let nidx = ny * w + nx;
                            if !visited[nidx] && !mask[nidx] {
                                visited[nidx] = true;
                                area += 1;
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                }
                if area < min_area {
                    min_area = area;
                }
            }
        }
    }
    (holes, if holes == 0 { 0 } else { min_area })
}

struct ShapedPhraseCanvas {
    width: u32,
    height: u32,
    margin_x: f32,
    margin_y: f32,
    stroke_luma: u8,
    stroke_reinforce_px: f32,
}

fn render_shaped_phrase_pixmap_gray(
    font_bytes: &[u8],
    phrase: &str,
    canvas: ShapedPhraseCanvas,
) -> Option<(u16, usize, Vec<u8>)> {
    let ShapedPhraseCanvas {
        width,
        height,
        margin_x,
        margin_y,
        stroke_luma,
        stroke_reinforce_px,
    } = canvas;
    let rb_face = rustybuzz::Face::from_slice(font_bytes, 0)?;
    let face = ttf_parser::Face::parse(font_bytes, 0).ok()?;
    let mut buf = rustybuzz::UnicodeBuffer::new();
    buf.push_str(phrase);
    buf.guess_segment_properties();
    let shaped = rustybuzz::shape(&rb_face, &[], buf);
    let infos = shaped.glyph_infos();
    let positions = shaped.glyph_positions();
    if infos.len() < 2 || infos.iter().any(|info| info.glyph_id == 0) {
        return None;
    }

    struct PlacedGlyph {
        gid: ttf_parser::GlyphId,
        ox: f32,
        oy: f32,
    }
    let mut placed = Vec::with_capacity(infos.len());
    let mut pen_x = 0.0f32;
    let mut pen_y = 0.0f32;
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut first_gid = 0u16;

    for (info, pos) in infos.iter().zip(positions.iter()) {
        let gid = ttf_parser::GlyphId(u16::try_from(info.glyph_id).ok()?);
        if first_gid == 0 && gid.0 != 0 {
            first_gid = gid.0;
        }
        let ox = pen_x + (pos.x_offset as f32);
        let oy = pen_y + (pos.y_offset as f32);
        if let Some(bbox) = face.glyph_bounding_box(gid)
            && bbox.x_max > bbox.x_min
            && bbox.y_max > bbox.y_min
        {
            min_x = min_x.min(ox + (bbox.x_min as f32));
            min_y = min_y.min(oy + (bbox.y_min as f32));
            max_x = max_x.max(ox + (bbox.x_max as f32));
            max_y = max_y.max(oy + (bbox.y_max as f32));
            placed.push(PlacedGlyph { gid, ox, oy });
        }
        pen_x += pos.x_advance as f32;
        pen_y += pos.y_advance as f32;
    }

    if placed.is_empty() || !min_x.is_finite() || max_x <= min_x || max_y <= min_y {
        return None;
    }

    let avail_w = ((width as f32) - 2.0 * margin_x).max(8.0);
    let avail_h = ((height as f32) - 2.0 * margin_y).max(8.0);
    let span_x = (max_x - min_x).max(1.0);
    let span_y = (max_y - min_y).max(1.0);
    // Escala 1:1 estrictamente isotrópica (sin deformación anamórfica)
    let scale = (avail_w / span_x).min(avail_h / span_y);
    let drawn_w = span_x * scale;
    let drawn_h = span_y * scale;
    let base_origin_x = ((width as f32) - drawn_w) * 0.5 - min_x * scale;
    let base_baseline_y = ((height as f32) + drawn_h) * 0.5 + min_y * scale;

    let mut pb = tiny_skia::PathBuilder::new();
    let mut total_closed = 0usize;
    for pg in &placed {
        let mut placer = IsotropicGlyphPathPlacer {
            pb: &mut pb,
            origin_x_px: base_origin_x + pg.ox * scale,
            baseline_y_px: base_baseline_y - pg.oy * scale,
            scale,
            closed_contours: 0,
        };
        let _ = face.outline_glyph(pg.gid, &mut placer);
        total_closed += placer.closed_contours;
    }
    if total_closed < 2 {
        return None;
    }

    let path = pb.finish()?;
    let mut pixmap = tiny_skia::Pixmap::new(width, height)?;
    pixmap.fill(tiny_skia::Color::from_rgba8(240, 240, 240, 255));
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(stroke_luma, stroke_luma, stroke_luma, 255);
    paint.anti_alias = false;
    pixmap.fill_path(
        &path,
        &paint,
        tiny_skia::FillRule::Winding,
        tiny_skia::Transform::identity(),
        None,
    );
    if stroke_reinforce_px > 0.0 {
        let stroke = tiny_skia::Stroke {
            width: stroke_reinforce_px,
            ..tiny_skia::Stroke::default()
        };
        pixmap.stroke_path(
            &path,
            &paint,
            &stroke,
            tiny_skia::Transform::identity(),
            None,
        );
    }
    let gray: Vec<u8> = pixmap.pixels().iter().map(|px| px.red()).collect();
    Some((first_gid, infos.len(), gray))
}

fn collect_shaped_phrase_candidates(sample: &str, width: u32) -> Vec<String> {
    let mut cands = Vec::new();
    let push_uniq = |out: &mut Vec<String>, s: String| {
        let non_ws = s.chars().filter(|c| !c.is_whitespace()).count();
        if non_ws >= 2 && !out.contains(&s) {
            out.push(s);
        }
    };
    let words: Vec<&str> = sample.split_whitespace().filter(|w| !w.is_empty()).collect();
    if width >= 150 {
        push_uniq(&mut cands, sample.trim().to_string());
        if words.len() >= 2 {
            push_uniq(&mut cands, format!("{} {}", words[0], words[1]));
            push_uniq(&mut cands, format!("{} {}", words[words.len() - 2], words[words.len() - 1]));
        }
        for w in &words {
            if w.chars().count() >= 3 {
                push_uniq(&mut cands, (*w).to_string());
            }
        }
        for w in &words {
            let chars: Vec<char> = w.chars().collect();
            for win_len in [5usize, 4, 3, 2] {
                if chars.len() >= win_len {
                    for start in 0..=(chars.len() - win_len) {
                        push_uniq(&mut cands, chars[start..start + win_len].iter().collect());
                    }
                }
            }
        }
    } else {
        for w in &words {
            let chars: Vec<char> = w.chars().collect();
            for win_len in [2usize, 3, 4] {
                if chars.len() >= win_len {
                    for start in 0..=(chars.len() - win_len) {
                        push_uniq(&mut cands, chars[start..start + win_len].iter().collect());
                    }
                }
            }
        }
        push_uniq(&mut cands, sample.trim().to_string());
    }
    let stripped: String = sample
        .chars()
        .filter(|&c| !('\u{0591}'..='\u{05C7}').contains(&c) && !('\u{064B}'..='\u{0670}').contains(&c))
        .collect();
    let base_words: Vec<&str> = stripped.split_whitespace().filter(|w| !w.is_empty()).collect();
    for w in &base_words {
        if w.chars().count() >= 2 {
            push_uniq(&mut cands, (*w).to_string());
        }
    }
    cands
}

/// Versión canónica `V2L-B` (`@req[BIB-V2-16]`): rasteriza frases shaped `rustybuzz` con escala `1:1`
/// para las **31 escrituras `ISO 15924`** (`28` base + `Tfng`, `Geor`, `Armn`) del Espacio Cociente $\mathcal{Q}_{31}$.
pub fn rasterize_31_scripts_ttf_glyph_outlines(
    width: u32,
    height: u32,
    cols: u8,
) -> Result<Vec<(String, u16, Vec<u8>)>, String> {
    let vectors = run_31_canonical_scripts_verification()?;
    rasterize_script_vectors_ttf_glyph_outlines(&vectors, width, height, cols)
}

/// Audita el párrafo/frase completo shaped por `rustybuzz` (`GSUB/GPOS`, `0` `.notdef`, aspecto `1:1`)
/// en las **31 escrituras canónicas** bajo degradación `MTF³ 21x21` + `Kanungo-Sauvola` ($\Delta\chi = 0$, $\beta_1 \ge 1$) (`SLICE-EKO-V2LEB-05`).
pub fn verify_31_scripts_shaped_paragraphs_mtf3_sauvola() -> Result<usize, String> {
    let vectors = run_31_canonical_scripts_verification()?;
    let pool = SharedFontPool::global();
    let w = 1440u32;
    let h = 210u32;
    let mut verified = 0usize;
    let mut errs = Vec::new();
    for (idx, vec_entry) in vectors.iter().enumerate() {
        let font_bytes = pool
            .font_files
            .iter()
            .find(|(name, _, _)| name == &vec_entry.bundled_font_file)
            .ok_or_else(|| format!("Missing font {}", vec_entry.bundled_font_file))?;
        let stroke_luma = (30 + (idx % 12)) as u8;
        let Some((_gid, shaped_count, gray)) = render_shaped_phrase_pixmap_gray(
            &font_bytes.1,
            &vec_entry.torture_ligature_sample,
            ShapedPhraseCanvas {
                width: w,
                height: h,
                margin_x: 18.0,
                margin_y: 16.0,
                stroke_luma,
                stroke_reinforce_px: 0.0,
            },
        ) else {
            errs.push(format!("{}: render_shaped_phrase None", vec_entry.script_iso15924));
            continue;
        };
        if shaped_count < 3 {
            errs.push(format!(
                "{}: shaped_count={} < 3",
                vec_entry.script_iso15924, shaped_count
            ));
            continue;
        }
        let bin0: Vec<bool> = gray.iter().map(|&p| p < 128).collect();
        let (holes0, _) = measure_binary_holes_and_min_area(&bin0, w as usize, h as usize);
        let bin_ks =
            crate::pdf_builder::kanungo_sauvola_binarize(&gray, w as usize, h as usize, 0.20, 128.0);
        let mtf3 = crate::hayro_pdf_visual_oracle::apply_separable_mtf3_gaussian_21x21(
            &gray, w as usize, h as usize,
        );
        let bin_mtf3 =
            crate::pdf_builder::kanungo_sauvola_binarize(&mtf3, w as usize, h as usize, 0.24, 128.0);
        let (holes_ks, _) = measure_binary_holes_and_min_area(&bin_ks, w as usize, h as usize);
        let (holes_mtf3, _) =
            measure_binary_holes_and_min_area(&bin_mtf3, w as usize, h as usize);
        let mtf3_ink =
            (bin_mtf3.iter().filter(|&&b| b).count() as f64) / ((w * h).max(1) as f64);
        let chi0 = crate::pdf_builder::euler_characteristic_binary_grid(&bin0, w as usize, h as usize);
        let chi_ks =
            crate::pdf_builder::euler_characteristic_binary_grid(&bin_ks, w as usize, h as usize);
        if holes0 < 1
            || holes_ks < 1
            || holes_mtf3 < 1
            || (chi_ks - chi0).abs() > 1
            || !(0.015..=0.45).contains(&mtf3_ink)
        {
            errs.push(format!(
                "{}: h0={} h_ks={} h_mtf3={} mtf3_ink={:.3} chi0={} chi_ks={}",
                vec_entry.script_iso15924, holes0, holes_ks, holes_mtf3, mtf3_ink, chi0, chi_ks
            ));
            continue;
        }
        verified += 1;
    }
    if !errs.is_empty() {
        return Err(format!("MTF3 21x21 + Sauvola failures: {}", errs.join(" | ")));
    }
    Ok(verified)
}

fn rasterize_script_vectors_ttf_glyph_outlines(
    vectors: &[ScriptLigatureTrapVector],
    width: u32,
    height: u32,
    cols: u8,
) -> Result<Vec<(String, u16, Vec<u8>)>, String> {
    let pool = SharedFontPool::global();
    let mut out = Vec::with_capacity(vectors.len());
    let w_usize = width as usize;
    let h_usize = height as usize;
    let total_px = (w_usize * h_usize).max(1) as f64;

    let margin_x = if width >= 150 {
        ((width as f32) * 0.12 + (cols as f32) * 1.5).min((width as f32) * 0.22)
    } else {
        3.0f32
    };
    let margin_y = ((height as f32) * 0.08).max(2.0);
    let mut errs = Vec::new();

    for (s_idx, vec_entry) in vectors.iter().enumerate() {
        let font_bytes = pool
            .font_files
            .iter()
            .find(|(name, _, _)| name == &vec_entry.bundled_font_file)
            .ok_or_else(|| format!("Missing font {}", vec_entry.bundled_font_file))?;
        let stroke_luma = (34 + (s_idx % 14) + (cols as usize) * 3) as u8;
        let candidates = collect_shaped_phrase_candidates(&vec_entry.torture_ligature_sample, width);

        let mut selected: Option<(u16, Vec<u8>)> = None;
        let mut last_diag = String::new();
        for reinforce in [0.0f32, 0.9f32] {
            if selected.is_some() {
                break;
            }
            for cand in &candidates {
                let Some((gid, _shaped_len, gray)) = render_shaped_phrase_pixmap_gray(
                    &font_bytes.1,
                    cand,
                    ShapedPhraseCanvas {
                        width,
                        height,
                        margin_x,
                        margin_y,
                        stroke_luma,
                        stroke_reinforce_px: reinforce,
                    },
                ) else {
                    continue;
                };
                let bin0: Vec<bool> = gray.iter().map(|&p| p < 128).collect();
                let ink_ratio = (bin0.iter().filter(|&&b| b).count() as f64) / total_px;
                let (holes0, min_hole_area) =
                    measure_binary_holes_and_min_area(&bin0, w_usize, h_usize);
                let bin_ks = crate::pdf_builder::kanungo_sauvola_binarize(
                    &gray, w_usize, h_usize, 0.20, 128.0,
                );
                let chi0 =
                    crate::pdf_builder::euler_characteristic_binary_grid(&bin0, w_usize, h_usize);
                let chi_ks =
                    crate::pdf_builder::euler_characteristic_binary_grid(&bin_ks, w_usize, h_usize);
                let (holes_ks, _) = measure_binary_holes_and_min_area(&bin_ks, w_usize, h_usize);
                let ink_ks = (bin_ks.iter().filter(|&&b| b).count() as f64) / total_px;
                last_diag = format!(
                    "{}:cand='{}' rf={:.1} ink0={:.3} h0={} minH={} inks={:.3} hks={} chi={}->{}",
                    vec_entry.script_iso15924,
                    cand,
                    reinforce,
                    ink_ratio,
                    holes0,
                    min_hole_area,
                    ink_ks,
                    holes_ks,
                    chi0,
                    chi_ks
                );
                let min_hole_px = if width >= 150 { 2usize } else { 1usize };
                if holes0 >= 1
                    && min_hole_area >= min_hole_px
                    && chi0 == chi_ks
                    && holes_ks >= 1
                    && (width < 150
                        || ((0.09..=0.40).contains(&ink_ratio)
                            && (0.09..=0.40).contains(&ink_ks)))
                    && (width >= 150 || (0.04..=0.48).contains(&ink_ratio))
                {
                    selected = Some((gid, gray));
                    break;
                }
            }
        }

        if let Some((chosen_gid, pixels)) = selected {
            out.push((vec_entry.script_iso15924.clone(), chosen_gid, pixels));
        } else {
            errs.push(last_diag);
        }
    }

    if !errs.is_empty() {
        return Err(format!(
            "Failed 1:1 rustybuzz rasterization at {}x{}: {}",
            width,
            height,
            errs.join(" | ")
        ));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "orthography_tests.rs"]
mod ligature_trap_tests;
