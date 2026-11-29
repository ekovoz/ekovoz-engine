//! @ekovoz-spec[REQ-BIB-004 | Decisiones 15C, 20C | biblias.md:L1154]
//! Lectores puros (sin red) de las fuentes expertas de la Matriz Original de 14 Columnas (Ronda 19, D1/D2/D7):
//! `SR.tsv` (CNTR), `macula-hebrew.tsv` y `macula-greek-SBLGNT.tsv` (Clear Bible / Biblica),
//! TAHOT y TAGNT (STEPBible / Tyndale House). Cada lector valida su encabezado y reporta la línea exacta del error.

use std::collections::HashMap;

/// Códigos USFM de los 66 libros en orden canónico (índice 0 = `GEN`, índice 39 = `MAT`).
pub const USFM_66: [&str; 66] = [
    "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI", "1CH", "2CH",
    "EZR", "NEH", "EST", "JOB", "PSA", "PRO", "ECC", "SNG", "ISA", "JER", "LAM", "EZK", "DAN", "HOS",
    "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL", "MAT", "MRK", "LUK",
    "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT",
    "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
];

pub fn usfm_is_canonical(code: &str) -> bool {
    USFM_66.contains(&code)
}

pub fn verse_id(book: &str, chapter: u16, verse: u16) -> String {
    format!("{}.{}.{}", book, chapter, verse)
}

fn header_index(header: &str) -> HashMap<String, usize> {
    header
        .split('\t')
        .enumerate()
        .map(|(i, h)| (h.trim().to_string(), i))
        .collect()
}

fn col<'a>(cols: &[&'a str], idx: &HashMap<String, usize>, name: &str) -> &'a str {
    idx.get(name).and_then(|&i| cols.get(i)).copied().unwrap_or("").trim()
}

fn require_columns(idx: &HashMap<String, usize>, names: &[&str], source: &str) -> Result<(), String> {
    for n in names {
        if !idx.contains_key(*n) {
            return Err(format!("{}: falta la columna obligatoria '{}'", source, n));
        }
    }
    Ok(())
}

/// Referencia `LIBRO c:v!n` de MACULA (`GEN 1:1!1`, `MAT 1:1!3`).
fn parse_macula_ref(r: &str) -> Option<(String, u16, u16, u16)> {
    let (book, rest) = r.split_once(' ')?;
    let (cv, word) = rest.split_once('!')?;
    let (c, v) = cv.split_once(':')?;
    Some((book.to_string(), c.parse().ok()?, v.parse().ok()?, word.parse().ok()?))
}

/// Referencia STEPBible `Mat.1.1#01=NKO` o `Psa.3.1(3.2)#01=L`: devuelve libro USFM, capítulo y verso
/// (de la numeración inglesa, antes del paréntesis), número de palabra y tipo de fila.
fn parse_step_ref(r: &str) -> Option<(String, u16, u16, u16, String)> {
    let (left, right) = r.split_once('#')?;
    let (word_part, kind) = right.split_once('=').unwrap_or((right, ""));
    let digits: String = word_part.chars().take_while(|c| c.is_ascii_digit()).collect();
    let word: u16 = digits.parse().ok()?;
    let base = left.split('(').next()?;
    let mut parts = base.split('.');
    let book = parts.next()?.to_ascii_uppercase();
    let c: u16 = parts.next()?.parse().ok()?;
    let v: u16 = parts.next()?.parse().ok()?;
    if !usfm_is_canonical(&book) {
        return None;
    }
    Some((book, c, v, word, kind.to_string()))
}

// ---------------------------------------------------------------------------------------------
// SR (Statistical Restoration, CNTR)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrToken {
    pub book: String,
    pub chapter: u16,
    pub verse: u16,
    pub modern: String,
    pub lemma: String,
    pub esn: u32,
    pub role: String,
    pub morph: String,
}

impl SrToken {
    pub fn verse_id(&self) -> String {
        verse_id(&self.book, self.chapter, self.verse)
    }
    /// Número Strong (Enhanced Strong Number / 10).
    pub fn strong_number(&self) -> u32 {
        self.esn / 10
    }
    /// Strong extendido: `G2424`, o `G2424.4` cuando el ESN distingue una acepción.
    pub fn strong_extended(&self) -> String {
        let sense = self.esn % 10;
        if sense == 0 {
            format!("G{:04}", self.strong_number())
        } else {
            format!("G{:04}.{}", self.strong_number(), sense)
        }
    }
}

pub fn parse_sr_tsv(text: &str) -> Result<Vec<SrToken>, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("SR.tsv vacío")?;
    let idx = header_index(header);
    require_columns(&idx, &["Verse", "Modern", "Lemma", "ESN", "Role", "Morphology"], "SR.tsv")?;
    let mut out = Vec::with_capacity(140_000);
    for (n, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let code = col(&cols, &idx, "Verse");
        if code.len() != 8 || !code.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("SR.tsv línea {}: referencia '{}' inválida", n + 2, code));
        }
        let b: usize = code[0..2].parse().map_err(|_| format!("SR.tsv línea {}", n + 2))?;
        let book = USFM_66
            .get(b.wrapping_sub(1))
            .ok_or_else(|| format!("SR.tsv línea {}: libro {} fuera de rango", n + 2, b))?;
        let esn: u32 = col(&cols, &idx, "ESN")
            .parse()
            .map_err(|_| format!("SR.tsv línea {}: ESN inválido", n + 2))?;
        out.push(SrToken {
            book: (*book).to_string(),
            chapter: code[2..5].parse().map_err(|_| format!("SR.tsv línea {}", n + 2))?,
            verse: code[5..8].parse().map_err(|_| format!("SR.tsv línea {}", n + 2))?,
            modern: col(&cols, &idx, "Modern").to_string(),
            lemma: col(&cols, &idx, "Lemma").to_string(),
            esn,
            role: col(&cols, &idx, "Role").to_string(),
            morph: col(&cols, &idx, "Morphology").to_string(),
        });
    }
    Ok(out)
}

/// Modo verbal desde la morfología posicional del SR (`IAA3..S`: 1.ª posición = modo).
pub fn sr_mood(token: &SrToken) -> &'static str {
    if token.role != "V" {
        return "";
    }
    match token.morph.chars().next() {
        Some('I') => "indicative",
        Some('M') => "imperative",
        Some('S') => "subjunctive",
        Some('O') => "optative",
        Some('N') => "infinitive",
        Some('P') => "participle",
        _ => "",
    }
}

/// Voz desde la morfología posicional del SR (3.ª posición: `A` activa, `M` media, `P` pasiva).
pub fn sr_voice(token: &SrToken) -> &'static str {
    if token.role != "V" {
        return "";
    }
    match token.morph.chars().nth(2) {
        Some('A') => "active",
        Some('M') => "middle",
        Some('P') => "passive",
        _ => "",
    }
}

// ---------------------------------------------------------------------------------------------
// MACULA Hebrew
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MaculaHebrewMorpheme {
    pub xml_id: String,
    pub class: String,
    pub text: String,
    pub strongnumberx: String,
    pub lemma: String,
    pub gloss: String,
    pub english: String,
    pub stem: String,
    pub morph: String,
    pub lang: String,
    pub kind: String,
    pub lexdomain: String,
    pub frame: String,
    pub subjref: String,
    pub participantref: String,
    pub greek: String,
    pub greekstrong: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaculaHebrewWord {
    pub book: String,
    pub chapter: u16,
    pub verse: u16,
    pub word: u16,
    pub morphemes: Vec<MaculaHebrewMorpheme>,
}

impl MaculaHebrewWord {
    pub fn verse_id(&self) -> String {
        verse_id(&self.book, self.chapter, self.verse)
    }
    /// Superficie de la palabra completa (concatenación de los morfemas).
    pub fn surface(&self) -> String {
        self.morphemes.iter().map(|m| m.text.as_str()).collect()
    }
    /// Índice del morfema núcleo léxico: el primero que no sea preposición, conjunción, artículo
    /// ni sufijo pronominal; si la palabra solo tiene partículas, el primer morfema.
    pub fn core_index(&self) -> usize {
        self.morphemes
            .iter()
            .position(|m| {
                !matches!(m.class.as_str(), "prep" | "cj" | "art")
                    && !(m.class == "pron" && m.kind == "pronominal")
            })
            .unwrap_or(0)
    }
    pub fn core(&self) -> &MaculaHebrewMorpheme {
        &self.morphemes[self.core_index()]
    }
}

/// Aplica la involución de grupo exacta $\tau_{\xi\leftrightarrow\chi}$ ($\tau^2 = \mathrm{Id}$) que repara
/// la permutación sistemática entre CATSS/CCAT (`C = χ`, `X = ξ`) y TLG Beta-Code (`C = ξ`, `X = χ`)
/// en la columna `greek` de `macula-hebrew.tsv` (`D1-A++`, `ARB-EKOVOZ-72`).
pub fn apply_catss_tlg_xi_chi_involution(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ξ' => 'χ',
            'χ' => 'ξ',
            'Ξ' => 'Χ',
            'Χ' => 'Ξ',
            other => other,
        })
        .collect()
}

/// Resuelve el código Strong extendido canónico (`openscriptures/morphhb-parsing` / `STEPBible TAHOT`)
/// de un morfema MACULA Hebrew, impidiendo que los números internos GK de prefijos inseparables
/// (`0871a`=`בְּ`, `3807a`=`לְ`, `2050b`=`וְ`, `3509a`=`כְּ`, `1886d`=`הַ`) colisionen con los
/// homógrafos léxicos `H0871` (*Atarim*), `H3807` (*kashah* machacar) o `H2050` (*hathath* tramar) (`@req[BIB-V2-06]`, `DEB-V2-06`).
pub fn macula_morpheme_strong(m: &MaculaHebrewMorpheme) -> String {
    let lm = m.lemma.trim();
    let cons: String = lm
        .chars()
        .filter(|&c| ('\u{05D0}'..='\u{05EA}').contains(&c))
        .collect();
    match (m.class.as_str(), lm, cons.as_str()) {
        ("cj", "c", _) | ("cj", _, "ו") => return "H9002".to_string(),
        ("prep", "b", _) | ("prep", _, "ב") => return "H9003".to_string(),
        ("prep", "k", _) | ("prep", _, "כ") => return "H9004".to_string(),
        ("prep", "l", _) | ("prep", _, "ל") => return "H9005".to_string(),
        ("prep", "m", _) | ("prep", _, "מ") => return "H4480".to_string(),
        ("art", "d", _) | ("art", _, "ה") => return "H9009".to_string(),
        ("rel", "s", _) | ("rel", _, "ש") => return "H7945".to_string(),
        _ => {}
    }
    if m.class == "cj" && m.strongnumberx.starts_with("2050") {
        return "H9002".to_string();
    }
    if m.class == "prep" && m.strongnumberx.starts_with("0871") {
        return "H9003".to_string();
    }
    if m.class == "prep" && m.strongnumberx.starts_with("3509") {
        return "H9004".to_string();
    }
    if m.class == "prep" && m.strongnumberx.starts_with("3807") {
        return "H9005".to_string();
    }
    if m.class == "art" && m.strongnumberx.starts_with("1886") {
        return "H9009".to_string();
    }
    macula_hebrew_strong(&m.strongnumberx)
}

/// Convierte `strongnumberx` de MACULA (`7225`, `0871a`, `1886a`) en Strong extendido (`H7225`, `H0871a`).
pub fn macula_hebrew_strong(strongnumberx: &str) -> String {
    let digits: String = strongnumberx.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return String::new();
    }
    let suffix: String = strongnumberx.chars().skip(digits.len()).collect();
    match digits.parse::<u32>() {
        Ok(n) => format!("H{:04}{}", n, suffix),
        Err(_) => String::new(),
    }
}

pub fn parse_macula_hebrew_tsv(text: &str) -> Result<Vec<MaculaHebrewWord>, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("macula-hebrew.tsv vacío")?;
    let idx = header_index(header);
    require_columns(
        &idx,
        &[
            "xml:id", "ref", "class", "text", "strongnumberx", "lemma", "gloss", "english", "stem",
            "morph", "lang", "type", "lexdomain", "frame", "subjref", "participantref",
        ],
        "macula-hebrew.tsv",
    )?;
    let mut words: Vec<MaculaHebrewWord> = Vec::with_capacity(310_000);
    for (n, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let r = col(&cols, &idx, "ref");
        let (book, c, v, w) = parse_macula_ref(r)
            .ok_or_else(|| format!("macula-hebrew.tsv línea {}: referencia '{}' inválida", n + 2, r))?;
        let m = MaculaHebrewMorpheme {
            xml_id: col(&cols, &idx, "xml:id").to_string(),
            class: col(&cols, &idx, "class").to_string(),
            text: col(&cols, &idx, "text").to_string(),
            strongnumberx: col(&cols, &idx, "strongnumberx").to_string(),
            lemma: col(&cols, &idx, "lemma").to_string(),
            gloss: col(&cols, &idx, "gloss").to_string(),
            english: col(&cols, &idx, "english").to_string(),
            stem: col(&cols, &idx, "stem").to_string(),
            morph: col(&cols, &idx, "morph").to_string(),
            lang: col(&cols, &idx, "lang").to_string(),
            kind: col(&cols, &idx, "type").to_string(),
            lexdomain: col(&cols, &idx, "lexdomain").to_string(),
            frame: col(&cols, &idx, "frame").to_string(),
            subjref: col(&cols, &idx, "subjref").to_string(),
            participantref: col(&cols, &idx, "participantref").to_string(),
            greek: apply_catss_tlg_xi_chi_involution(col(&cols, &idx, "greek")),
            greekstrong: col(&cols, &idx, "greekstrong").to_string(),
        };
        let same_word = words
            .last()
            .map(|lw| lw.book == book && lw.chapter == c && lw.verse == v && lw.word == w)
            .unwrap_or(false);
        if same_word {
            if let Some(lw) = words.last_mut() {
                lw.morphemes.push(m);
            }
        } else {
            words.push(MaculaHebrewWord { book, chapter: c, verse: v, word: w, morphemes: vec![m] });
        }
    }
    Ok(words)
}

// ---------------------------------------------------------------------------------------------
// MACULA Greek (SBLGNT)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaculaGreekToken {
    pub xml_id: String,
    pub book: String,
    pub chapter: u16,
    pub verse: u16,
    pub word: u16,
    pub role: String,
    pub english: String,
    pub text: String,
    pub lemma: String,
    pub strong: u32,
    pub morph: String,
    pub mood: String,
    pub voice: String,
    pub ln: String,
    pub frame: String,
    pub subjref: String,
    pub referent: String,
}

impl MaculaGreekToken {
    pub fn verse_id(&self) -> String {
        verse_id(&self.book, self.chapter, self.verse)
    }
}

pub fn parse_macula_greek_tsv(text: &str) -> Result<Vec<MaculaGreekToken>, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("macula-greek.tsv vacío")?;
    let idx = header_index(header);
    require_columns(
        &idx,
        &[
            "xml:id", "ref", "role", "english", "text", "lemma", "strong", "morph", "voice", "mood",
            "ln", "frame", "subjref", "referent",
        ],
        "macula-greek.tsv",
    )?;
    let mut out = Vec::with_capacity(140_000);
    for (n, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let r = col(&cols, &idx, "ref");
        let (book, c, v, w) = parse_macula_ref(r)
            .ok_or_else(|| format!("macula-greek.tsv línea {}: referencia '{}' inválida", n + 2, r))?;
        out.push(MaculaGreekToken {
            xml_id: col(&cols, &idx, "xml:id").to_string(),
            book,
            chapter: c,
            verse: v,
            word: w,
            role: col(&cols, &idx, "role").to_string(),
            english: col(&cols, &idx, "english").to_string(),
            text: col(&cols, &idx, "text").to_string(),
            lemma: col(&cols, &idx, "lemma").to_string(),
            strong: col(&cols, &idx, "strong").parse().unwrap_or(0),
            morph: col(&cols, &idx, "morph").to_string(),
            mood: col(&cols, &idx, "mood").to_string(),
            voice: col(&cols, &idx, "voice").to_string(),
            ln: col(&cols, &idx, "ln").to_string(),
            frame: col(&cols, &idx, "frame").to_string(),
            subjref: col(&cols, &idx, "subjref").to_string(),
            referent: col(&cols, &idx, "referent").to_string(),
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// STEPBible TAGNT y TAHOT
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagntToken {
    pub book: String,
    pub chapter: u16,
    pub verse: u16,
    pub word: u16,
    pub kind: String,
    pub greek: String,
    pub english: String,
    pub strong: u32,
    pub grammar: String,
    pub lemma: String,
    pub editions: String,
    pub spanish: String,
}

impl TagntToken {
    pub fn verse_id(&self) -> String {
        verse_id(&self.book, self.chapter, self.verse)
    }
    pub fn in_edition(&self, edition: &str) -> bool {
        self.editions.split('+').any(|e| e.trim() == edition)
    }
}

/// Parsea un archivo TAGNT: solo las filas de datos (`Libro.c.v#NN=Tipo`), ignorando el preámbulo y las líneas `#`.
pub fn parse_tagnt(text: &str) -> Result<Vec<TagntToken>, String> {
    let mut out = Vec::with_capacity(70_000);
    let mut saw_header = false;
    for line in text.lines() {
        if line.starts_with("Word & Type") {
            saw_header = true;
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 9 {
            continue;
        }
        let Some((book, c, v, w, kind)) = parse_step_ref(cols[0].trim()) else {
            continue;
        };
        let greek = cols[1].split(" (").next().unwrap_or("").trim().to_string();
        let (dstrong, grammar) = cols[3].split_once('=').unwrap_or((cols[3], ""));
        let strong_digits: String = dstrong
            .trim()
            .trim_start_matches('G')
            .chars()
            .take_while(|ch| ch.is_ascii_digit())
            .collect();
        let lemma = cols[4].split('=').next().unwrap_or("").trim().to_string();
        out.push(TagntToken {
            book,
            chapter: c,
            verse: v,
            word: w,
            kind,
            greek,
            english: cols[2].trim().to_string(),
            strong: strong_digits.parse().unwrap_or(0),
            grammar: grammar.trim().to_string(),
            lemma,
            editions: cols[5].trim().to_string(),
            spanish: cols[8].trim().to_string(),
        });
    }
    if !saw_header {
        return Err("TAGNT: no se encontró el encabezado 'Word & Type'".to_string());
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TahotWord {
    pub book: String,
    pub chapter: u16,
    pub verse: u16,
    pub word: u16,
    pub kind: String,
    pub hebrew: String,
    pub english: String,
    pub dstrongs: String,
    pub grammar: String,
}

impl TahotWord {
    pub fn verse_id(&self) -> String {
        verse_id(&self.book, self.chapter, self.verse)
    }
    /// Glosa inglesa normalizada desde la columna `Translation` de STEPBible TAHOT (`cols[3]`).
    pub fn clean_english_gloss(&self) -> String {
        self.english
            .replace('/', " ")
            .replace("<obj.>", "")
            .replace("[Obj.]", "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
    /// Fila de lectura Qere con Ketiv distinto (`Q(k)` en la convención de TAHOT).
    pub fn is_qere_with_ketiv(&self) -> bool {
        self.kind.starts_with('Q')
    }
    /// Strong del núcleo léxico, marcado entre llaves en `dStrongs` (`H9003/{H7225G}` → `H7225`).
    pub fn core_strong(&self) -> String {
        let inner = match (self.dstrongs.find('{'), self.dstrongs.find('}')) {
            (Some(a), Some(b)) if b > a => &self.dstrongs[a + 1..b],
            _ => self.dstrongs.as_str(),
        };
        let digits: String = inner
            .trim_start_matches('H')
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        digits.parse::<u32>().map(|n| format!("H{:04}", n)).unwrap_or_default()
    }
}

pub fn parse_tahot(text: &str) -> Result<Vec<TahotWord>, String> {
    let mut out = Vec::with_capacity(90_000);
    let mut saw_header = false;
    for line in text.lines() {
        if line.starts_with("Eng (Heb) Ref") {
            saw_header = true;
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 6 {
            continue;
        }
        let Some((book, c, v, w, kind)) = parse_step_ref(cols[0].trim()) else {
            continue;
        };
        out.push(TahotWord {
            book,
            chapter: c,
            verse: v,
            word: w,
            kind,
            hebrew: cols[1].trim().to_string(),
            english: cols[3].trim().to_string(),
            dstrongs: cols[4].trim().to_string(),
            grammar: cols[5].trim().to_string(),
        });
    }
    if !saw_header {
        return Err("TAHOT: no se encontró el encabezado 'Eng (Heb) Ref & Type'".to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR_FIX: &str = include_str!("../../../tests/fixtures/source_excerpts/sr_mat_1_1-2.tsv");
    const MH_FIX: &str =
        include_str!("../../../tests/fixtures/source_excerpts/macula_hebrew_gen_1_1-2.tsv");
    const MG_FIX: &str =
        include_str!("../../../tests/fixtures/source_excerpts/macula_greek_mat_1_1-2.tsv");
    const TAGNT_FIX: &str = include_str!("../../../tests/fixtures/source_excerpts/tagnt_mat_1_1-2.txt");
    const TAGNT_TR_FIX: &str = include_str!("../../../tests/fixtures/source_excerpts/tagnt_act_8_37.txt");
    const TAHOT_FIX: &str = include_str!("../../../tests/fixtures/source_excerpts/tahot_gen_1_1.txt");
    const TAHOT_KQ_FIX: &str = include_str!("../../../tests/fixtures/source_excerpts/tahot_1ch_1_11.txt");

    #[test]
    fn parse_sr_mat_1_1_eight_tokens_with_esn() {
        let toks = parse_sr_tsv(SR_FIX).unwrap();
        let v1: Vec<&SrToken> = toks.iter().filter(|t| t.verse_id() == "MAT.1.1").collect();
        assert_eq!(v1.len(), 8);
        assert_eq!(v1[0].modern, "¶Βίβλος");
        assert_eq!(v1[0].esn, 9760);
        assert_eq!(v1[0].strong_extended(), "G0976");
        assert_eq!(v1[2].lemma, "Ἰησοῦς");
        assert_eq!(v1[2].strong_extended(), "G2424");
        let begat = toks.iter().find(|t| t.verse_id() == "MAT.1.2" && t.role == "V").unwrap();
        assert_eq!(begat.strong_extended(), "G1080");
        assert_eq!(sr_mood(begat), "indicative");
        assert_eq!(sr_voice(begat), "active");
    }

    #[test]
    fn parse_macula_hebrew_groups_gen_1_1_into_7_words() {
        let words = parse_macula_hebrew_tsv(MH_FIX).unwrap();
        let gen11: Vec<&MaculaHebrewWord> = words.iter().filter(|w| w.verse_id() == "GEN.1.1").collect();
        assert_eq!(gen11.len(), 7);
        assert_eq!(gen11[0].morphemes.len(), 2);
        assert!(
            gen11[0].morphemes[0].text == "ב\u{5bc}\u{5b0}"
                || gen11[0].morphemes[0].text == "ב\u{5b0}\u{5bc}",
            "Unexpected morpheme text: {:?}",
            gen11[0].morphemes[0].text
        );
        let core = gen11[0].core();
        assert_eq!(macula_hebrew_strong(&core.strongnumberx), "H7225");
        assert_eq!(core.english, "beginning");
        assert_eq!(macula_hebrew_strong(&gen11[1].core().strongnumberx), "H1254");
        assert!(gen11[1].core().frame.starts_with("A0:010010010031"));
        assert_eq!(macula_hebrew_strong("0871a"), "H0871a");
        assert_eq!(gen11[4].core().strongnumberx, "8064");
    }

    #[test]
    fn parse_macula_greek_mat_1_1_ln_33_38() {
        let toks = parse_macula_greek_tsv(MG_FIX).unwrap();
        let first = &toks[0];
        assert_eq!(first.verse_id(), "MAT.1.1");
        assert_eq!(first.strong, 976);
        assert_eq!(first.ln, "33.38");
        assert_eq!(first.english, "book");
        let begat = toks.iter().find(|t| t.verse_id() == "MAT.1.2" && t.role == "v").unwrap();
        assert_eq!(begat.strong, 1080);
        assert!(begat.frame.starts_with("A0:n40001002001"));
    }

    #[test]
    fn parse_tagnt_mat_1_1_spanish_libro() {
        let toks = parse_tagnt(TAGNT_FIX).unwrap();
        let first = &toks[0];
        assert_eq!(first.verse_id(), "MAT.1.1");
        assert!(
            first.greek == "Βίβλος" || first.greek == "Βίβλος",
            "Unexpected Greek token: {:?}",
            first.greek
        );
        assert_eq!(first.strong, 976);
        assert_eq!(first.spanish, "Libro");
        assert!(first.in_edition("NA28"));
        assert_eq!(toks[3].spanish, "Ungido");
        let tr = parse_tagnt(TAGNT_TR_FIX).unwrap();
        assert!(!tr.is_empty());
        assert!(tr.iter().all(|t| t.verse_id() == "ACT.8.37" && t.in_edition("TR") && !t.in_edition("NA28")));
        assert_eq!(tr[0].spanish, "dijo");
    }

    #[test]
    fn parse_tahot_gen_1_1_core_marked_in_braces() {
        let words = parse_tahot(TAHOT_FIX).unwrap();
        assert_eq!(words.len(), 7);
        assert_eq!(words[0].dstrongs, "H9003/{H7225G}");
        assert_eq!(words[0].core_strong(), "H7225");
        assert_eq!(words[1].core_strong(), "H1254");
        let kq = parse_tahot(TAHOT_KQ_FIX).unwrap();
        assert!(kq.iter().any(|w| w.is_qere_with_ketiv()), "1CH 1:11 debe traer una fila Q(k)");
    }

    #[test]
    fn readers_reject_missing_headers() {
        assert!(parse_sr_tsv("Verse\tModern\n40001001\tx\n").is_err());
        assert!(parse_tagnt("Mat.1.1#01=NKO\tx\ty\tG0976=N\tz\tNA28\t\t\tLibro\n").is_err());
    }

    #[test]
    fn test_catss_tlg_xi_chi_involution_exact_bijection() {
        let samples = [
            ("ισσαξαρ", "ισσαχαρ"),
            ("δραξμὴν", "δραχμὴν"),
            ("ξειρί", "χειρί"),
            ("ἤρξετο", "ἤρχετο"),
            ("ξανααν", "χανααν"),
            ("ἐχαγαγών", "ἐξαγαγών"),
            ("συνέταχεν", "συνέταξεν"),
            ("ἅπαχ", "ἅπαξ"),
        ];
        for (corrupted, expected) in samples {
            let fixed = apply_catss_tlg_xi_chi_involution(corrupted);
            assert_eq!(fixed, expected, "D1-A++: Involution must fix {}", corrupted);
            let roundtrip = apply_catss_tlg_xi_chi_involution(&fixed);
            assert_eq!(roundtrip, corrupted, "D1-A++: tau^2 must equal Id");
        }
    }
}

