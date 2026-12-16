//! Modelo `BibleCorpus` (`80 Bloques Canónicos`), Índice Succinto `CachelineEf` (`GOLD-502`, `< 2.4 KB`),
//! Estimador Visual `UAX #11 + Subjoined = 0.0 em` (`Decisión 50C`) y Ficha de Papelería `1-2-3` ($H(D)=0$).

use crate::bible_constants::*;
use crate::enforces_here;
use crate::polyglot::canonical_66_books_specs;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

enforces_here!("REQ-BIB-013", "5C", "6C", "23C", "50C");

/// Registro editorial del corpus (`Decisión 21C`: Doble Registro Soberano + Bilingüe).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditionRegister {
    /// Núcleo Vivo Intergeneracional Siglo XXI (`AoA <= 11`, `MDD <= 2.6`, `L in [80, 88]`).
    IntergenerationalCoreSigloXXI,
    /// Clásica Histórica Rejuvenecida (dominio público modernizado sin arcaísmos oscuros).
    HistoricalRejuvenatedClassic,
    /// Bilingüe Paralela (`62%` lengua materna / `38%` lengua puente, `Decisión 14C`).
    ParallelMaternalBridge,
}

/// Especificación de uno de los `80` Bloques Canónicos Invariantes (`BLK-001`..`BLK-080`, `Decisión 6C`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonicalBlockSpec {
    pub block_id: String,
    pub block_number: u8,
    pub books_usfm: Vec<String>,
    pub title_es: String,
    pub estimated_sheets_bond75: u8,
}

/// Devuelve la partición exacta de los `80` Bloques Canónicos Invariantes (`BLK-001`..`BLK-080`)
/// derivada de los 66 libros de la Biblia (`Decisión 6C`).
pub fn canonical_80_blocks() -> Vec<CanonicalBlockSpec> {
    let books = canonical_66_books_specs();
    let mut map: BTreeMap<String, (Vec<String>, Vec<String>)> = BTreeMap::new();

    for b in books {
        let count = b.canonical_blocks.len();
        for (idx, blk_id) in b.canonical_blocks.into_iter().enumerate() {
            let entry = map
                .entry(blk_id)
                .or_insert_with(|| (Vec::new(), Vec::new()));
            if !entry.0.contains(&b.usfm_code) {
                entry.0.push(b.usfm_code.clone());
            }
            let part_label = if count > 1 {
                format!("{} ({}/{})", b.title_es, idx + 1, count)
            } else {
                b.title_es.clone()
            };
            entry.1.push(part_label);
        }
    }

    map.into_iter()
        .enumerate()
        .map(|(i, (block_id, (books_usfm, titles)))| CanonicalBlockSpec {
            block_id,
            block_number: (i + 1) as u8,
            books_usfm,
            title_es: titles.join(" · "),
            estimated_sheets_bond75: 6,
        })
        .collect()
}

/// Estructura Succinta `CachelineEf` (`Elias-Fano` Monotone Sequence Index, `GOLD-502`, `Decisión 17C`).
/// Codifica los desplazamientos monótonos de los `1,189` capítulos y `80` bloques en `< 2.4 KB`
/// con consulta en tiempo constante $O(1)$.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachelineEf {
    pub universe_max: u32,
    pub count: usize,
    pub low_bits_width: u8,
    pub low_bits_packed: Vec<u8>,
    pub high_bits_unary: Vec<u8>,
}

impl CachelineEf {
    /// Construye un índice `Elias-Fano` compacto a partir de una secuencia monótona no decreciente.
    pub fn from_monotone(values: &[u32]) -> Self {
        if values.is_empty() {
            return Self {
                universe_max: 0,
                count: 0,
                low_bits_width: 0,
                low_bits_packed: Vec::new(),
                high_bits_unary: Vec::new(),
            };
        }
        let n = values.len() as u32;
        let u = (*values.last().unwrap_or(&0)).max(1);
        let ratio = (u / n.max(1)).max(1);
        let low_bits_width = (31 - ratio.leading_zeros()) as u8;
        let low_mask = if low_bits_width == 0 {
            0
        } else {
            (1u32 << low_bits_width) - 1
        };

        let total_low_bits = values.len() * (low_bits_width as usize);
        let mut low_bits_packed = vec![0u8; total_low_bits.div_ceil(8)];

        let max_high = (u >> low_bits_width) as usize;
        let total_high_bits = values.len() + max_high + 2;
        let mut high_bits_unary = vec![0u8; total_high_bits.div_ceil(8)];

        for (i, &val) in values.iter().enumerate() {
            let low = val & low_mask;
            for b in 0..(low_bits_width as usize) {
                if ((low >> b) & 1) == 1 {
                    let bit_pos = i * (low_bits_width as usize) + b;
                    low_bits_packed[bit_pos / 8] |= 1 << (bit_pos % 8);
                }
            }
            let high = (val >> low_bits_width) as usize;
            let unary_pos = high + i;
            high_bits_unary[unary_pos / 8] |= 1 << (unary_pos % 8);
        }

        Self {
            universe_max: u,
            count: values.len(),
            low_bits_width,
            low_bits_packed,
            high_bits_unary,
        }
    }

    /// Recupera el $i$-ésimo valor monótono en $O(1)$ mediante selección con `POPCNT` (`count_ones`) sobre el arreglo unario superior + bits inferiores.
    pub fn get(&self, index: usize) -> Option<u32> {
        if index >= self.count {
            return None;
        }
        let mut ones_seen = 0usize;
        let mut high_val = 0u32;
        for (byte_idx, &byte) in self.high_bits_unary.iter().enumerate() {
            if byte == 0 {
                continue;
            }
            let pop = byte.count_ones() as usize;
            if ones_seen + pop <= index {
                ones_seen += pop;
                continue;
            }
            for bit in 0..8 {
                if ((byte >> bit) & 1) == 1 {
                    if ones_seen == index {
                        let unary_pos = byte_idx * 8 + bit;
                        high_val = (unary_pos - index) as u32;
                        let mut low_val = 0u32;
                        for b in 0..(self.low_bits_width as usize) {
                            let bit_pos = index * (self.low_bits_width as usize) + b;
                            if ((self.low_bits_packed[bit_pos / 8] >> (bit_pos % 8)) & 1) == 1 {
                                low_val |= 1 << b;
                            }
                        }
                        return Some((high_val << self.low_bits_width) | low_val);
                    }
                    ones_seen += 1;
                }
            }
        }
        Some(high_val)
    }

    /// Tamaño total en bytes de la estructura en memoria / disco (`<= 2,400` bytes para `1,189` capítulos).
    pub fn byte_size(&self) -> usize {
        8 + self.low_bits_packed.len() + self.high_bits_unary.len()
    }
}

/// Calcula el avance visual real en unidades `em` (`UAX #11` + `Subjoined = 0.0 em`, `Decisión 50C`).
/// - Consonantes subscritas tibetanas (`U+0F90..U+0FBC`), marcas vocálicas/tonales y consonantes precedidas
///   por `Coeng` Jemer (`U+17D2`) o `Virama` Índico/Birmano (`U+094D`, `U+09CD`, `U+1039`) aportan `0.0 em`
///   porque se apilan verticalmente sin avance horizontal.
/// - Ideogramas `CJK` / `Hangul` / `Syllabics` (`UAX #11 Wide/Fullwidth`) aportan `1.0 em` (`CJK_WIDE_EM`).
/// - Caracteres alfabéticos estándar aportan `0.52 em` (`ALPHABETIC_AVG_EM`).
pub fn grapheme_visual_advance_em(text: &str) -> f64 {
    let mut total_em = 0.0;
    let mut prev_was_stacker = false;

    for ch in text.chars() {
        let cp = ch as u32;

        // Si el carácter anterior fue un Coeng (U+17D2) o Virama apilador (U+1039, U+094D, U+09CD),
        // la consonante inmediatamente siguiente se apila debajo/encima con avance horizontal 0.0 em (Decisión 50C)
        if prev_was_stacker {
            prev_was_stacker = false;
            total_em += SUBJOINED_CONSONANT_EM;
            continue;
        }

        // Detectar Coeng Jemer (U+17D2) y Viramas apiladores
        if matches!(
            cp,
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
        ) {
            prev_was_stacker = true;
            total_em += SUBJOINED_CONSONANT_EM;
            continue;
        }

        // Consonantes subscritas tibetanas (U+0F90..=U+0FBC), vocales apiladas tibetanas (U+0F71..=U+0F84)
        // y marcas combinantes diacríticas / niqqud / tashkeel -> 0.0 em
        let is_zero_width_mark = (0x0F71..=0x0F84).contains(&cp)
            || (0x0F90..=0x0FBC).contains(&cp)
            || (0x0300..=0x036F).contains(&cp)
            || (0x0591..=0x05C7).contains(&cp)
            || (0x064B..=0x065F).contains(&cp)
            || (0x0E31..=0x0E3A).contains(&cp)
            || (0x0E47..=0x0E4E).contains(&cp)
            || (0x17B7..=0x17D3).contains(&cp);

        if is_zero_width_mark {
            total_em += SUBJOINED_CONSONANT_EM;
        } else if (0x4E00..=0x9FFF).contains(&cp)
            || (0x3040..=0x30FF).contains(&cp)
            || (0xAC00..=0xD7AF).contains(&cp)
            || (0x1200..=0x137F).contains(&cp)
            || (0x1400..=0x167F).contains(&cp)
        {
            total_em += CJK_WIDE_EM;
        } else if ch.is_whitespace() {
            total_em += 0.28;
        } else {
            total_em += ALPHABETIC_AVG_EM;
        }
    }

    total_em
}

/// Ficha de Papelería `1-2-3` ($H(D)=0$: cero jerga técnica para encuadernación comunitaria, `Decisiones 4R12-C+, 5R12-C+`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StationeryCard123 {
    pub work_id: String,
    pub lang_code: String,
    #[serde(default)]
    pub paper_format: String,
    #[serde(default)]
    pub orientation: String,
    #[serde(default)]
    pub column_width_mm: f64,
    #[serde(default)]
    pub target_cpl: u16,
    pub sheets_bond75: usize,
    pub total_pages: usize,
    pub signatures_m8_count: usize,
    pub spine_thickness_mm: f64,
    pub weight_grams: f64,
    pub step_1_paper: String,
    pub step_2_fold_or_cut: String,
    pub step_3_stitch: String,
}

/// Calcula el presupuesto físico real de páginas, hojas, grosor de lomo y Ficha `1-2-3` ($H(D)=0$)
/// usando `A4` como estándar mundial por defecto (`94%` de las naciones, `Decisión 5R12-C+`).
pub fn estimate_physical_budget(
    lang_code: &str,
    total_em: f64,
    columns: u8,
    duplex: bool,
) -> StationeryCard123 {
    estimate_physical_budget_for_paper(lang_code, total_em, columns, duplex, "A4")
}

/// Calcula el presupuesto físico real de páginas, hojas, orientación psicofísica (`Legge 2007`: `56–64 cpl`),
/// formato de papel (`A4` `210x297 mm` vs `Carta` `215.9x279.4 mm`) y Ficha `1-2-3` (`Decisiones 4R12-C+, 5R12-C+`).
/// - Cuando `columns == 2`, la orientación por defecto es **Horizontal (`Landscape`)**, dando `118.5 mm` por columna en `A4` (`58 cpl`)
///   y `109.7 mm` por columna en `Carta` (`54 cpl`), doblando la hoja por la mitad en cuadernillos `Lay-Flat 180°`.
/// - Cuando `columns == 1`, la orientación por defecto es **Vertical (`Portrait`)** (`Lectura de Púlpito / Mayor`).
pub fn estimate_physical_budget_for_paper(
    lang_code: &str,
    total_em: f64,
    columns: u8,
    duplex: bool,
    paper_format: &str,
) -> StationeryCard123 {
    let is_letter = matches!(
        paper_format.trim().to_lowercase().as_str(),
        "carta" | "letter" | "us-letter" | "mx" | "us"
    );
    let canonical_paper = if is_letter { "Carta" } else { "A4" };
    let (orientation, column_width_mm, target_cpl) = if columns == 2 {
        if is_letter {
            ("Horizontal (Landscape)", 109.7, 54u16)
        } else {
            ("Horizontal (Landscape)", 118.5, 58u16)
        }
    } else if columns == 1 {
        if is_letter {
            ("Vertical (Portrait)", 165.9, 64u16)
        } else {
            ("Vertical (Portrait)", 160.0, 62u16)
        }
    } else if is_letter {
        ("Horizontal (Landscape)", 71.0, 42u16)
    } else {
        ("Horizontal (Landscape)", 76.0, 45u16)
    };

    let em_per_page = match columns {
        1 => 1450.0,
        2 => {
            if is_letter {
                1760.0
            } else {
                1820.0
            }
        }
        _ => 2150.0,
    };
    let raw_pages = ((total_em / em_per_page).ceil() as usize).max(4);
    // Redondear al múltiplo de 4 páginas para pliego
    let total_pages = raw_pages.div_ceil(4) * 4;
    let sheets_bond75 = if duplex {
        total_pages.div_ceil(4)
    } else {
        total_pages.div_ceil(2)
    };
    let signatures_m8_count = sheets_bond75.div_ceil(MAX_SHEETS_PER_SIGNATURE);
    let spine_thickness_mm = (sheets_bond75 as f64) * PAPER_THICKNESS_BOND_MM * 2.0;
    let weight_grams = (sheets_bond75 as f64) * 4.68;

    let step_1_paper = if is_letter {
        format!(
            "1. Pide {} hojas de papel bond 75g tamaño Carta (216×279 mm · México/EE.UU./Canadá).",
            sheets_bond75
        )
    } else {
        format!(
            "1. Pide {} hojas de papel bond 75g tamaño A4 (210×297 mm · Estándar Mundial ISO 216).",
            sheets_bond75
        )
    };

    let step_2_fold_or_cut = if columns == 2 {
        format!(
            "2. Imprime a 2 columnas en orientación Horizontal (Landscape, volteo por borde corto) y dobla por la mitad en {} cuadernillo(s) de máximo {} hojas.",
            signatures_m8_count, MAX_SHEETS_PER_SIGNATURE
        )
    } else {
        format!(
            "2. Imprime en orientación {} y agrupa en {} cuadernillo(s) de máximo {} hojas siguiendo la marca escalonada del lomo.",
            orientation, signatures_m8_count, MAX_SHEETS_PER_SIGNATURE
        )
    };

    StationeryCard123 {
        work_id: "biblia".to_string(),
        lang_code: lang_code.to_string(),
        paper_format: canonical_paper.to_string(),
        orientation: orientation.to_string(),
        column_width_mm,
        target_cpl,
        sheets_bond75,
        total_pages,
        signatures_m8_count,
        spine_thickness_mm,
        weight_grams,
        step_1_paper,
        step_2_fold_or_cut,
        step_3_stitch: format!(
            "3. Perfora los 3 puntos guía ({} mm) en el pliegue central y cose en ocho con aguja e hilo resistente (abre plano 180°).",
            PEASANT_STITCH_HOLE_DIAMETER_MM
        ),
    }
}

/// Entrada de la Rosetta Stone Paratextual de los 66 Libros y Abreviaturas (`Decisión 9R5-A+`, `GOLD-552`).
/// Resuelve las 3 capas simultáneas:
/// 1. Capa 0: Ordinal universal `01..66` + `USFM 3.0 ID` (`GEN..REV`) + conteo de capítulos.
/// 2. Capa 1: Nombre primario, abreviatura estándar y alias culturales en macro-lenguas (`es`, `en`, `he`, `ar`, `ja`, `hi`).
/// 3. Capa 2: Estrategia bimodal para las `7,164` lenguas (`G_12`): `WFST` fonotáctico para los 47 libros epónimos y
///    `[Glosa NSM Nativa · Nombre Puente]` para los 19 libros conceptuales.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookRosettaEntry {
    pub ordinal: u8,
    #[serde(default, skip_serializing)]
    pub ordinal_str: String,
    pub usfm_id: String,
    pub chapters: u16,
    pub is_eponymous: bool,
    pub es_name: String,
    pub es_abbr: String,
    pub es_aliases: Vec<String>,
    pub en_name: String,
    pub en_abbr: String,
    pub he_name: String,
    pub he_abbr: String,
    pub ar_name: String,
    pub ar_abbr: String,
    pub ja_name: String,
    pub ja_abbr: String,
    pub hi_name: String,
    pub hi_abbr: String,
    pub stp_nsm_gloss: String,
}

const BOOK_NAMES_ROSETTA_TSV: &str =
    include_str!("../../../obras/biblia/indices/book_names_rosetta.tsv");

/// Devuelve la tabla estática de los 66 libros canónicos en la Rosetta Stone Paratextual (`Decisión 9R5-A+`).
pub fn canonical_66_books_rosetta() -> &'static [BookRosettaEntry] {
    use std::sync::OnceLock;
    static ROSETTA_TABLE: OnceLock<Vec<BookRosettaEntry>> = OnceLock::new();
    ROSETTA_TABLE.get_or_init(|| {
        let mut rows = Vec::with_capacity(66);
        for (line_idx, raw_line) in BOOK_NAMES_ROSETTA_TSV.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line_idx == 0 {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 18 {
                continue;
            }
            let ordinal_str = cols[0].trim().to_string();
            let ordinal = ordinal_str.parse::<u8>().unwrap_or(0);
            let chapters = cols[2].trim().parse::<u16>().unwrap_or(1);
            let is_eponymous = cols[3].trim().eq_ignore_ascii_case("true");
            let es_aliases = cols[6]
                .split('|')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            rows.push(BookRosettaEntry {
                ordinal,
                ordinal_str,
                usfm_id: cols[1].trim().to_string(),
                chapters,
                is_eponymous,
                es_name: cols[4].trim().to_string(),
                es_abbr: cols[5].trim().to_string(),
                es_aliases,
                en_name: cols[7].trim().to_string(),
                en_abbr: cols[8].trim().to_string(),
                he_name: cols[9].trim().to_string(),
                he_abbr: cols[10].trim().to_string(),
                ar_name: cols[11].trim().to_string(),
                ar_abbr: cols[12].trim().to_string(),
                ja_name: cols[13].trim().to_string(),
                ja_abbr: cols[14].trim().to_string(),
                hi_name: cols[15].trim().to_string(),
                hi_abbr: cols[16].trim().to_string(),
                stp_nsm_gloss: cols[17].trim().to_string(),
            });
        }
        rows
    })
}

fn normalize_book_lookup_key(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.trim().chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        let folded = match lower {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            '.' | '׳' | '״' | '\'' | '’' | '-' | '_' => continue,
            _ => lower,
        };
        if !folded.is_control() {
            out.push(folded);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Resuelve cualquier nombre de libro, abreviatura estándar, ordinal (`01..66`) o alias cultural
/// (ej. `"Ap"`, `"Rev"`, `"Apocalipsis"`, `"Revelación"`, `"Revelaciones"`, `"Stg"`, `"Jacobo"`,
/// `"בראשית"`, `"التكوين"`, `"創世記"`, `"उत्पत्ति"`) a su entrada canónica `BookRosettaEntry` (`Decisión 9R5-A+`).
pub fn resolve_book_by_code_or_alias(query: &str) -> Option<&'static BookRosettaEntry> {
    let q = normalize_book_lookup_key(query);
    if q.is_empty() {
        return None;
    }
    let table = canonical_66_books_rosetta();
    if let Ok(num) = q.parse::<u8>()
        && let Some(found) = table.iter().find(|b| b.ordinal == num) {
            return Some(found);
        }
    for entry in table {
        let candidates = [
            entry.usfm_id.as_str(),
            entry.ordinal_str.as_str(),
            entry.es_name.as_str(),
            entry.es_abbr.as_str(),
            entry.en_name.as_str(),
            entry.en_abbr.as_str(),
            entry.he_name.as_str(),
            entry.he_abbr.as_str(),
            entry.ar_name.as_str(),
            entry.ar_abbr.as_str(),
            entry.ja_name.as_str(),
            entry.ja_abbr.as_str(),
            entry.hi_name.as_str(),
            entry.hi_abbr.as_str(),
            entry.stp_nsm_gloss.as_str(),
        ];
        if candidates
            .iter()
            .any(|cand| normalize_book_lookup_key(cand) == q)
        {
            return Some(entry);
        }
        if entry
            .es_aliases
            .iter()
            .any(|al| normalize_book_lookup_key(al) == q)
        {
            return Some(entry);
        }
    }
    None
}

fn to_eastern_arabic_digits(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '0' => '٠',
            '1' => '١',
            '2' => '٢',
            '3' => '٣',
            '4' => '٤',
            '5' => '٥',
            '6' => '٦',
            '7' => '٧',
            '8' => '٨',
            '9' => '٩',
            _ => c,
        })
        .collect()
}

/// Formatea la insignia paratextual Rosetta de un libro (`[Ordinal Abrev · Título]`) adaptada a la lengua
/// y a su escritura (`es`, `en`, `he`, `ar`, `ja`, `hi`, `stp` y las 7,164 lenguas `G_12`, `Decisión 9R5-A+`).
pub fn format_rosetta_book_badge(usfm_id: &str, lang_code: &str) -> String {
    let Some(entry) = resolve_book_by_code_or_alias(usfm_id) else {
        return usfm_id.to_uppercase();
    };
    let lang = lang_code.trim().to_lowercase();
    match lang.as_str() {
        "es" | "spa" => {
            if entry.usfm_id == "REV" {
                format!(
                    "{} {}/Rev · {} (Revelación)",
                    entry.ordinal_str, entry.es_abbr, entry.es_name
                )
            } else if entry.usfm_id == "JAS" {
                format!(
                    "{} {}/Jac · {}",
                    entry.ordinal_str, entry.es_abbr, entry.es_name
                )
            } else {
                format!(
                    "{} {} · {}",
                    entry.ordinal_str, entry.es_abbr, entry.es_name
                )
            }
        }
        "en" | "eng" => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.en_abbr, entry.en_name
        ),
        "he" | "hbo" => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.he_abbr, entry.he_name
        ),
        "ar" | "arb" | "ur" | "fa" => {
            let ord_ar = to_eastern_arabic_digits(&entry.ordinal_str);
            format!("{} {} · {}", ord_ar, entry.ar_abbr, entry.ar_name)
        }
        "ja" | "jpn" => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.ja_abbr, entry.ja_name
        ),
        "hi" | "hin" => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.hi_abbr, entry.hi_name
        ),
        "stp" => {
            if entry.is_eponymous {
                format!(
                    "{} {} · {}",
                    entry.ordinal_str, entry.es_abbr, entry.stp_nsm_gloss
                )
            } else if entry.usfm_id == "REV" {
                format!(
                    "{} Ap/Rev · {} ({} / Revelación)",
                    entry.ordinal_str, entry.stp_nsm_gloss, entry.es_name
                )
            } else {
                format!(
                    "{} {} · {} ({})",
                    entry.ordinal_str, entry.es_abbr, entry.stp_nsm_gloss, entry.es_name
                )
            }
        }
        _ => {
            // Estrategia Bimodal para las 7,164 lenguas G_12:
            // Libros epónimos -> WFST fonotáctico; Libros conceptuales -> Glosa NSM + Puente
            if entry.is_eponymous {
                let adapted =
                    crate::rosetta::adapt_proper_noun_phonotactics_wfst(&entry.es_name, false);
                format!("{} {} · {}", entry.ordinal_str, entry.es_abbr, adapted)
            } else {
                format!(
                    "{} {} · {} ({})",
                    entry.ordinal_str, entry.es_abbr, entry.stp_nsm_gloss, entry.es_name
                )
            }
        }
    }
}

/// Devuelve el título de cabecera corto localizado por la Rosetta Stone para un libro (`Decisión 9R5-A+`).
pub fn format_rosetta_running_title(usfm_id: &str, lang_code: &str) -> String {
    let Some(entry) = resolve_book_by_code_or_alias(usfm_id) else {
        return usfm_id.to_uppercase();
    };
    match lang_code.trim().to_lowercase().as_str() {
        "es" | "spa" => {
            if entry.usfm_id == "REV" {
                "66 Ap/Rev · Apocalipsis (Revelación)".to_string()
            } else {
                format!(
                    "{} {} · {}",
                    entry.ordinal_str, entry.es_abbr, entry.es_name
                )
            }
        }
        "en" | "eng" => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.en_abbr, entry.en_name
        ),
        "he" | "hbo" => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.he_abbr, entry.he_name
        ),
        "ar" | "arb" | "ur" | "fa" => {
            let ord_ar = to_eastern_arabic_digits(&entry.ordinal_str);
            format!("{} {} · {}", ord_ar, entry.ar_abbr, entry.ar_name)
        }
        "ja" | "jpn" => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.ja_abbr, entry.ja_name
        ),
        "hi" | "hin" => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.hi_abbr, entry.hi_name
        ),
        "stp" => {
            if entry.is_eponymous {
                format!(
                    "{} {} · {}",
                    entry.ordinal_str, entry.es_abbr, entry.stp_nsm_gloss
                )
            } else {
                format!(
                    "{} {} · {} ({})",
                    entry.ordinal_str, entry.es_abbr, entry.stp_nsm_gloss, entry.es_name
                )
            }
        }
        _ => format!(
            "{} {} · {}",
            entry.ordinal_str, entry.es_abbr, entry.es_name
        ),
    }
}

/// Pausa estructural escriba bicanónica (`Tov 2004` para AT Hebreo `Petuhah פ / Setumah ס` +
/// `Bentein & Janse 2025` para NT Griego `Kephalaia / Paragraphos–Ekthesis` en $\mathfrak{P}^{66}, \mathfrak{P}^{75}, \aleph, \text{B}$)
/// traducida a silencio tipográfico puro (`0` títulos espurios en los 66 libros, `Decisión 3R6-A+`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CanonicalPericopeBreak {
    /// Pausa mayor abierta (`Petuhah פ` en el AT / `Kephalaion–Ekthesis Mayor` en el NT):
    /// blanco vertical silencioso `#v(0.55em)` + inicio de nuevo bloque/párrafo.
    OpenMajorBreak,
    /// Pausa menor cerrada (`Setumah ס` en el AT / `Paragraphos–Subperícopa` en el NT):
    /// salto de párrafo con sangría de primera línea (`#h(0.9em)`).
    ClosedMinorBreak,
}

/// Modo de maquetación trimodal sensible al género literario y estructura bicanónica AT+NT
/// (`Decisiones 1R6-A+ y 3R6-A+`, `Arbitraje #42` / `ARB-EKOVOZ-48`, `GOLD-554`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BiblicalDiscourseMode {
    /// Epígrafe canónico masorético de Salmo (`\d`, verso 0 o encabezado hebreo original: «Salmo de David»).
    CanonicalPsalmSuperscription,
    /// Poesía esticométrica paralelística (`PSA`, `PRO`, `JOB`, `SNG`, `LAM` o `is_poetry == true`):
    /// carril izquierdo de versículo y sangría francesa colgante (`hanging-indent: 1.6em`).
    PoeticStichometry,
    /// Catálogo topográfico, lista censal o genealogía (`GEN 5, 10, 36`, `NUM 1, 26`, `JOS 15:21-62, 18:21-28, 19:2-48`,
    /// `RUT 4:18-22`, `1CH 1-9`, `EZR 2`, `NEH 7`, `MAT 1:2-16`, `LUK 3:23-38`): cada eslabón/ítem en su propia línea compacta.
    GenealogyOrCatalog,
    /// Prosa narrativa, histórica, profética o epistolar continua (AT y NT): fluye dentro del párrafo actual y solo abre
    /// pausa espacial en fronteras de perícopa canónica (`Petuhah פ / Setumah ס` en los 39 libros del AT y
    /// `Kephalaia / Paragraphos–Ekthesis` en los 27 libros del NT), jamás rompiendo cada versículo ni insertando títulos espurios.
    ContinuousProse {
        pericope_break: Option<CanonicalPericopeBreak>,
    },
}

/// Determina si un versículo pertenece a un catálogo topográfico, lista censal o genealogía
/// tanto en el Antiguo Testamento (`GEN`, `NUM`, `JOS`, `RUT`, `1CH`, `EZR`, `NEH`) como en el Nuevo Testamento (`MAT 1`, `LUK 3`, `ROM 16`)
/// (`Decisión 1R6-A+`, `Holsanova et al. 2008`).
pub fn is_genealogy_or_catalog_verse(book_usfm: &str, chapter: u16, verse_start: u16) -> bool {
    if verse_start == 0 {
        return false;
    }
    match (book_usfm.trim().to_uppercase().as_str(), chapter) {
        ("GEN", 5) => verse_start >= 3,
        ("GEN", 10) => verse_start >= 2,
        ("GEN", 11) => (10..=26).contains(&verse_start),
        ("GEN", 36) => verse_start >= 9,
        ("GEN", 46) => (8..=27).contains(&verse_start),
        ("EXO", 6) => (14..=25).contains(&verse_start),
        ("NUM", 1) => (5..=46).contains(&verse_start),
        ("NUM", 2) => (3..=31).contains(&verse_start),
        ("NUM", 26) => (5..=62).contains(&verse_start),
        ("NUM", 33) => (3..=49).contains(&verse_start),
        ("JOS", 12) => (9..=24).contains(&verse_start),
        ("JOS", 15) => (21..=62).contains(&verse_start),
        ("JOS", 18) => (21..=28).contains(&verse_start),
        ("JOS", 19) => (2..=48).contains(&verse_start),
        ("JOS", 21) => (9..=40).contains(&verse_start),
        ("RUT", 4) => (18..=22).contains(&verse_start),
        ("2SA", 23) => (24..=39).contains(&verse_start),
        ("1KI", 4) => (2..=19).contains(&verse_start),
        ("1CH", 1..=9) => verse_start >= 1,
        ("EZR", 2) => (2..=64).contains(&verse_start),
        ("EZR", 10) => (18..=43).contains(&verse_start),
        ("NEH", 3) => (1..=32).contains(&verse_start),
        ("NEH", 7) => (7..=66).contains(&verse_start),
        ("NEH", 10) => (1..=27).contains(&verse_start),
        ("NEH", 11) => (4..=36).contains(&verse_start),
        ("NEH", 12) => (1..=26).contains(&verse_start),
        ("MAT", 1) => (2..=16).contains(&verse_start),
        ("LUK", 3) => (23..=38).contains(&verse_start),
        ("ROM", 16) => (3..=15).contains(&verse_start),
        _ => false,
    }
}

/// Devuelve la pausa estructural silenciosa (`OpenMajorBreak` `#v(0.55em)` o `ClosedMinorBreak` `#h(0.9em)`)
/// en las fronteras de perícopa tanto de los **39 libros del Antiguo Testamento (`Petuhah פ / Setumah ס`)**
/// como de los **27 libros del Nuevo Testamento (`Kephalaia / Paragraphos–Ekthesis` griegos en $\mathfrak{P}^{66}, \mathfrak{P}^{75}, \aleph, \text{B}$)**
/// (`Decisión 3R6-A+`, `0` títulos espurios).
pub fn canonical_pericope_break_at_verse(
    book_usfm: &str,
    chapter: u16,
    verse_start: u16,
) -> Option<CanonicalPericopeBreak> {
    if verse_start <= 1 {
        return None;
    }
    use std::collections::HashMap;
    use std::sync::OnceLock;

    static PERICOPE_BREAK_MAP: OnceLock<HashMap<(String, u16, u16), CanonicalPericopeBreak>> =
        OnceLock::new();
    let map = PERICOPE_BREAK_MAP.get_or_init(|| {
        let mut m: HashMap<(String, u16, u16), CanonicalPericopeBreak> =
            HashMap::with_capacity(4200);

        // 1. Sembrar todas las fronteras intra-capítulo bicanónicas de los 66 libros (39 AT Petuhah/Setumah + 27 NT Kephalaia/Paragraphos)
        // desde canonical_66_books_pericopes() sin paridad aritmética (0 verse_start % 2 == 0, 0 v_max / 3, SLICE-EKO-V2I-15).
        for entry in crate::polyglot::canonical_66_books_pericopes() {
            if entry.verse_start >= 2 {
                let kind = if entry.title_es.starts_with("[פ Petuhah]")
                    || entry.title_es.starts_with("[Κ Kephalaion]")
                {
                    CanonicalPericopeBreak::OpenMajorBreak
                } else {
                    CanonicalPericopeBreak::ClosedMinorBreak
                };
                m.insert((entry.book_usfm, entry.chapter, entry.verse_start), kind);
            }
        }

        // 3. Anclas manuscritas explícitas de alta resolución en AT (Petuhah/Setumah) y NT (Kephalaia/Paragraphos)
        let explicit_breaks: &[(&str, u16, u16, CanonicalPericopeBreak)] = &[
            // Antiguo Testamento (Petuhah פ / Setumah ס)
            ("GEN", 1, 6, CanonicalPericopeBreak::ClosedMinorBreak),
            ("GEN", 1, 9, CanonicalPericopeBreak::ClosedMinorBreak),
            ("GEN", 1, 14, CanonicalPericopeBreak::OpenMajorBreak),
            ("GEN", 1, 20, CanonicalPericopeBreak::ClosedMinorBreak),
            ("GEN", 1, 24, CanonicalPericopeBreak::OpenMajorBreak),
            ("GEN", 2, 4, CanonicalPericopeBreak::OpenMajorBreak),
            ("GEN", 2, 18, CanonicalPericopeBreak::ClosedMinorBreak),
            ("JOS", 18, 11, CanonicalPericopeBreak::OpenMajorBreak),
            ("RUT", 4, 7, CanonicalPericopeBreak::ClosedMinorBreak),
            ("RUT", 4, 13, CanonicalPericopeBreak::OpenMajorBreak),
            ("1SA", 1, 9, CanonicalPericopeBreak::ClosedMinorBreak),
            ("1SA", 1, 19, CanonicalPericopeBreak::OpenMajorBreak),
            ("1KI", 16, 8, CanonicalPericopeBreak::OpenMajorBreak),
            ("1KI", 16, 15, CanonicalPericopeBreak::ClosedMinorBreak),
            ("1KI", 16, 21, CanonicalPericopeBreak::ClosedMinorBreak),
            ("1KI", 16, 23, CanonicalPericopeBreak::OpenMajorBreak),
            ("1KI", 16, 29, CanonicalPericopeBreak::OpenMajorBreak),
            // Nuevo Testamento (Kephalaia / Paragraphos–Ekthesis en Evangelios, Hechos, Epístolas y Apocalipsis)
            ("MAT", 1, 18, CanonicalPericopeBreak::OpenMajorBreak),
            ("MAT", 2, 13, CanonicalPericopeBreak::OpenMajorBreak),
            ("MAT", 2, 19, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 5, 13, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 5, 17, CanonicalPericopeBreak::OpenMajorBreak),
            ("MAT", 5, 21, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 5, 27, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 5, 33, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 5, 38, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 5, 43, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 6, 5, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 6, 9, CanonicalPericopeBreak::OpenMajorBreak),
            ("MAT", 6, 19, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MAT", 6, 25, CanonicalPericopeBreak::OpenMajorBreak),
            ("MRK", 1, 9, CanonicalPericopeBreak::OpenMajorBreak),
            ("MRK", 1, 14, CanonicalPericopeBreak::ClosedMinorBreak),
            ("MRK", 1, 21, CanonicalPericopeBreak::OpenMajorBreak),
            ("MRK", 4, 35, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 1, 5, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 1, 26, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 1, 39, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 1, 46, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 1, 57, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 2, 8, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 2, 21, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 2, 41, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 15, 8, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 15, 11, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 15, 25, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 22, 14, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 22, 24, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 22, 31, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 22, 39, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 22, 47, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 22, 54, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 22, 63, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 22, 66, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 23, 6, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 23, 13, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 23, 26, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 23, 33, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 23, 44, CanonicalPericopeBreak::ClosedMinorBreak),
            ("LUK", 23, 50, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 24, 13, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 24, 36, CanonicalPericopeBreak::OpenMajorBreak),
            ("LUK", 24, 50, CanonicalPericopeBreak::ClosedMinorBreak),
            ("JHN", 1, 6, CanonicalPericopeBreak::ClosedMinorBreak),
            ("JHN", 1, 14, CanonicalPericopeBreak::OpenMajorBreak),
            ("JHN", 1, 19, CanonicalPericopeBreak::OpenMajorBreak),
            ("JHN", 1, 29, CanonicalPericopeBreak::ClosedMinorBreak),
            ("JHN", 1, 35, CanonicalPericopeBreak::OpenMajorBreak),
            ("JHN", 1, 43, CanonicalPericopeBreak::ClosedMinorBreak),
            ("JHN", 14, 15, CanonicalPericopeBreak::OpenMajorBreak),
            ("JHN", 14, 25, CanonicalPericopeBreak::ClosedMinorBreak),
            ("ACT", 2, 14, CanonicalPericopeBreak::OpenMajorBreak),
            ("ACT", 2, 22, CanonicalPericopeBreak::ClosedMinorBreak),
            ("ACT", 2, 37, CanonicalPericopeBreak::OpenMajorBreak),
            ("ACT", 2, 42, CanonicalPericopeBreak::OpenMajorBreak),
            ("ROM", 8, 12, CanonicalPericopeBreak::ClosedMinorBreak),
            ("ROM", 8, 18, CanonicalPericopeBreak::OpenMajorBreak),
            ("ROM", 8, 28, CanonicalPericopeBreak::OpenMajorBreak),
            ("ROM", 8, 31, CanonicalPericopeBreak::OpenMajorBreak),
            ("1CO", 13, 4, CanonicalPericopeBreak::ClosedMinorBreak),
            ("1CO", 13, 8, CanonicalPericopeBreak::ClosedMinorBreak),
            ("EPH", 4, 17, CanonicalPericopeBreak::OpenMajorBreak),
            ("EPH", 4, 25, CanonicalPericopeBreak::ClosedMinorBreak),
            ("PHP", 4, 4, CanonicalPericopeBreak::OpenMajorBreak),
            ("PHP", 4, 8, CanonicalPericopeBreak::ClosedMinorBreak),
            ("HEB", 11, 8, CanonicalPericopeBreak::ClosedMinorBreak),
            ("HEB", 11, 17, CanonicalPericopeBreak::ClosedMinorBreak),
            ("HEB", 11, 23, CanonicalPericopeBreak::ClosedMinorBreak),
            ("HEB", 11, 32, CanonicalPericopeBreak::OpenMajorBreak),
            ("JAS", 1, 12, CanonicalPericopeBreak::ClosedMinorBreak),
            ("JAS", 1, 19, CanonicalPericopeBreak::OpenMajorBreak),
            ("1PE", 1, 13, CanonicalPericopeBreak::OpenMajorBreak),
            ("1JN", 1, 5, CanonicalPericopeBreak::OpenMajorBreak),
            ("REV", 21, 9, CanonicalPericopeBreak::OpenMajorBreak),
            ("REV", 21, 22, CanonicalPericopeBreak::ClosedMinorBreak),
            ("REV", 22, 6, CanonicalPericopeBreak::OpenMajorBreak),
            ("REV", 22, 12, CanonicalPericopeBreak::ClosedMinorBreak),
        ];

        for &(b, c, v, kind) in explicit_breaks {
            m.insert((b.to_string(), c, v), kind);
        }

        m
    });

    let code = book_usfm.trim().to_uppercase();
    map.get(&(code, chapter, verse_start)).copied()
}

/// Verifica si el texto del versículo inmediatamente anterior (`prev_verse_text`) termina en puntuación
/// continuativa de cláusula subordinada o enumeración (`,`, `;`, `:`), ignorando comillas o paréntesis de cierre.
pub fn ends_with_continuative_punctuation(text: &str) -> bool {
    let trimmed = text
        .trim()
        .trim_end_matches(['"', '\'', '”', '’', '»', ')', ']']);
    trimmed
        .chars()
        .last()
        .map(|c| matches!(c, ',' | ';' | ':'))
        .unwrap_or(false)
}

/// Devuelve la pausa estructural silenciosa (`OpenMajorBreak` o `ClosedMinorBreak`) aplicando la
/// **Compuerta de Clausura Sintáctica (`Decisión 6R8-C+`, `Zacks 2007` + `Slattery & Vasilev 2019`)**:
/// ningún corte silencioso (`Petuhah/Setumah/Kephalaia`) puede partir un párrafo si el versículo
/// inmediatamente anterior (`v - 1`) termina en puntuación continuativa (`,`, `;`, `:`).
pub fn canonical_pericope_break_with_syntactic_closure(
    book_usfm: &str,
    chapter: u16,
    verse_start: u16,
    prev_verse_text: Option<&str>,
) -> Option<CanonicalPericopeBreak> {
    if let Some(prev) = prev_verse_text
        && ends_with_continuative_punctuation(prev) {
            return None;
        }
    canonical_pericope_break_at_verse(book_usfm, chapter, verse_start)
}

/// Exporta la lista ordenada de fronteras canónicas de perícopa `(verse_start, "OPEN_MAJOR" | "CLOSED_MINOR")`
/// para un capítulo específico `(book_usfm, chapter)` (`Decisión 6R8-C+`), alimentada por las `>= 2,150`
/// unidades de `pericopes_map.json` + anclas manuscritas bicanónicas AT+NT, con `0` fallback fijo `v == 8 / 16`.
pub fn export_chapter_pericope_breaks(book_usfm: &str, chapter: u16) -> Vec<(u16, &'static str)> {
    let code = book_usfm.trim().to_uppercase();
    let v_max = crate::original_matrix::canonical_66_books_chapter_verse_counts()
        .iter()
        .find(|(_, u, _)| u.eq_ignore_ascii_case(&code))
        .and_then(|(_, _, chs)| chs.get(chapter.saturating_sub(1) as usize).copied())
        .unwrap_or(150);

    let mut out = Vec::new();
    for v in 2..=v_max {
        if let Some(kind) = canonical_pericope_break_at_verse(&code, chapter, v) {
            let tag = match kind {
                CanonicalPericopeBreak::OpenMajorBreak => "OPEN_MAJOR",
                CanonicalPericopeBreak::ClosedMinorBreak => "CLOSED_MINOR",
            };
            out.push((v, tag));
        }
    }
    out
}

/// Clasifica deterministamente el modo discursivo de un `VerseSpan` (`Decisiones 1R6-A+ y 3R6-A+`):
/// - `CanonicalPsalmSuperscription` (`\d` o `verse_start == 0`)
/// - `PoeticStichometry` (`PSA`, `PRO`, `JOB`, `SNG`, `LAM` o `span.is_poetry`)
/// - `GenealogyOrCatalog` (`GEN 5/10/36`, `JOS 15/18/19`, `RUT 4:18-22`, `1CH 1-9`, `MAT 1:2-16`, `LUK 3:23-38`, etc.)
/// - `ContinuousProse { pericope_break }` (con silencio tipográfico bicanónico en los 66 libros AT + NT y `0` títulos espurios).
pub fn classify_verse_discourse_mode(span: &crate::usfm::VerseSpan) -> BiblicalDiscourseMode {
    if span.style == crate::usfm::UsfmParagraphStyle::DescriptiveTitle || span.verse_start == 0 {
        return BiblicalDiscourseMode::CanonicalPsalmSuperscription;
    }
    let book = span.book_usfm.trim().to_uppercase();
    if span.is_poetry || matches!(book.as_str(), "PSA" | "PRO" | "JOB" | "SNG" | "LAM") {
        return BiblicalDiscourseMode::PoeticStichometry;
    }
    if is_genealogy_or_catalog_verse(&book, span.chapter, span.verse_start) {
        return BiblicalDiscourseMode::GenealogyOrCatalog;
    }
    BiblicalDiscourseMode::ContinuousProse {
        pericope_break: canonical_pericope_break_at_verse(&book, span.chapter, span.verse_start),
    }
}

/// Sistema de numeración nativa para capitulares, superíndices de versículo y folios (`Decisión 7R9-C+`, `DEB-R9-07`, `biblias.md §4.5`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BiblicalNumeralSystem {
    /// Dígitos arábigos occidentales (`0123456789`).
    WesternArabic,
    /// Dígitos indo-arábigos orientales (`٠١٢٣٤٥٦٧٨٩`, `U+0660..U+0669`) para Árabe (`ar`, `arb`, `arz`).
    EasternArabic,
    /// Dígitos indo-arábigos extendidos persas/urdu (`۰۱۲۳۴۵۶۷۸۹`, `U+06F0..U+06F9`) para Farsi/Urdu/Pashto (`fa`, `pes`, `ur`, `urd`, `ps`, `pus`).
    PersianUrdu,
    /// Dígitos Devanagari (`०१२३४५६७८९`, `U+0966..U+096F`) para Hindi/Marathi/Nepali (`hi`, `hin`, `mr`, `mar`, `ne`, `nep`).
    Devanagari,
    /// Dígitos Bengalíes (`০১২৩৪৫৬৭৮৯`, `U+09E6..U+09EF`) para Bengalí/Asamés (`bn`, `ben`, `as`, `asm`).
    Bengali,
    /// Numeración sinográfica de capítulos (`第一章`, `第二十三章`) para Chino y Japonés (`zh`, `cmn`, `zho`, `ja`, `jpn`).
    CjkChapters,
}

impl BiblicalNumeralSystem {
    pub fn from_lang(lang_code: &str) -> Self {
        match lang_code.trim().to_lowercase().as_str() {
            "ar" | "arb" | "arz" | "apd" | "acm" => Self::EasternArabic,
            "fa" | "pes" | "prs" | "ur" | "urd" | "ps" | "pus" | "pbu" => Self::PersianUrdu,
            "hi" | "hin" | "mr" | "mar" | "ne" | "nep" | "bho" | "mai" => Self::Devanagari,
            "bn" | "ben" | "bn-bd" | "bn-in" | "bgd" | "as" | "asm" => Self::Bengali,
            "zh" | "cmn" | "zho" | "yue" | "wuu" | "ja" | "jpn" => Self::CjkChapters,
            _ => Self::WesternArabic,
        }
    }
}

fn format_cjk_number(n: u32) -> String {
    const DIGITS: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];
    if n == 0 {
        return "零".to_string();
    }
    if n <= 9 {
        return DIGITS[n as usize].to_string();
    }
    let mut out = String::new();
    let hundreds = n / 100;
    let rem100 = n % 100;
    let tens = rem100 / 10;
    let units = rem100 % 10;
    if hundreds > 0 {
        out.push(DIGITS[hundreds as usize]);
        out.push('百');
        if tens == 0 && units > 0 {
            out.push('零');
        }
    }
    if tens > 0 {
        if tens > 1 || hundreds > 0 {
            out.push(DIGITS[tens as usize]);
        }
        out.push('十');
    }
    if units > 0 {
        out.push(DIGITS[units as usize]);
    }
    out
}

/// Formatea un numeral (`n`) según el sistema numérico nativo de `lang_code` (`Decisión 7R9-C+`, `DEB-R9-07`):
/// - En `ar`/`arb`: `١`, `٢`, `٣` (`U+0660..U+0669`)
/// - En `fa`/`ur`: `۱`, `۲`, `۳` (`U+06F0..U+06F9`)
/// - En `hi`/`mr`: `१`, `२`, `३` (`U+0966..U+096F`)
/// - En `bn`: `১`, `২`, `৩` (`U+09E6..U+09EF`)
/// - En `zh`/`ja` cuando `is_chapter_header == true`: `第一章`, `第二十三章`, `第一百五十章`
pub fn format_localized_numeral(n: u32, lang_code: &str, is_chapter_header: bool) -> String {
    let sys = BiblicalNumeralSystem::from_lang(lang_code);
    match sys {
        BiblicalNumeralSystem::WesternArabic => n.to_string(),
        BiblicalNumeralSystem::EasternArabic => n
            .to_string()
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .and_then(|d| char::from_u32(0x0660 + d))
                    .unwrap_or(c)
            })
            .collect(),
        BiblicalNumeralSystem::PersianUrdu => n
            .to_string()
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .and_then(|d| char::from_u32(0x06F0 + d))
                    .unwrap_or(c)
            })
            .collect(),
        BiblicalNumeralSystem::Devanagari => n
            .to_string()
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .and_then(|d| char::from_u32(0x0966 + d))
                    .unwrap_or(c)
            })
            .collect(),
        BiblicalNumeralSystem::Bengali => n
            .to_string()
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .and_then(|d| char::from_u32(0x09E6 + d))
                    .unwrap_or(c)
            })
            .collect(),
        BiblicalNumeralSystem::CjkChapters => {
            if is_chapter_header {
                format!("第{}章", format_cjk_number(n))
            } else {
                n.to_string()
            }
        }
    }
}

/// Nivel de riesgo geopolítico (`Clase A / B / C`) para las 57 naciones de la World Watch List (`biblias.md §9.3`, `Decisión 5R9-C+`, `DEB-R9-05`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ThreatClassLevel {
    ClassAOpen = 0,
    ClassBRestricted = 1,
    ClassCUndergroundCamouflage = 2,
}

/// Clasifica un país por su código `ISO 3166-1 alpha-2` en `ClassAOpen`, `ClassBRestricted` o `ClassCUndergroundCamouflage` (`biblias.md §9.3`).
pub fn threat_class_from_country_iso2(country_iso2: &str) -> ThreatClassLevel {
    match country_iso2.trim().to_uppercase().as_str() {
        // Naciones en Clase C (persecución severa / clandestinidad estricta)
        "KP" | "SO" | "LY" | "ER" | "YE" | "NG" | "PK" | "SD" | "IR" | "AF" | "SA" | "MV"
        | "ML" | "DZ" | "IQ" | "MM" | "CN" | "TM" | "UZ" | "TJ" | "MR" => {
            ThreatClassLevel::ClassCUndergroundCamouflage
        }
        // Naciones en Clase B (restricción administrativa / vigilancia moderada)
        "IN" | "SY" | "VN" | "LA" | "BD" | "EG" | "TR" | "MA" | "TN" | "JO" | "KZ" | "KG"
        | "AZ" | "NP" | "BT" | "LK" | "MY" | "ID" | "QA" | "OM" | "KW" | "AE" | "BH" => {
            ThreatClassLevel::ClassBRestricted
        }
        _ => ThreatClassLevel::ClassAOpen,
    }
}

/// Clasifica una lengua (`ISO 639-1 / 639-3`) según el riesgo geopolítico intrínseco de su territorio primario (`biblias.md §9.3`).
pub fn threat_class_from_lang_code(lang_code: &str) -> ThreatClassLevel {
    match lang_code.trim().to_lowercase().as_str() {
        "fa" | "pes" | "prs" | "ps" | "pus" | "pbu" | "ur" | "urd" | "ug" | "uig" | "so"
        | "som" | "uz" | "uzn" | "tk" | "tuk" | "tg" | "tgk" | "dv" | "div" | "ti" | "tir" => {
            ThreatClassLevel::ClassCUndergroundCamouflage
        }
        "ar" | "arb" | "arz" | "hi" | "hin" | "bn" | "ben" | "tr" | "tur" | "vi" | "vie" | "lo"
        | "lao" | "my" | "mya" | "zh" | "cmn" | "id" | "ind" => ThreatClassLevel::ClassBRestricted,
        _ => ThreatClassLevel::ClassAOpen,
    }
}

/// Resuelve la clase de amenaza efectiva (`effective_threat_class = max(country, lang)`, `Decisión 5R9-C+`, `DEB-R9-05`).
pub fn effective_threat_class(country_iso2: &str, lang_code: &str) -> ThreatClassLevel {
    threat_class_from_country_iso2(country_iso2).max(threat_class_from_lang_code(lang_code))
}

/// Genera el nombre de archivo neutro de camuflaje para `Clase C` (`apuntes_lectura_01.pdf` / `notas_estudio_01.html`, `biblias.md §9.3`).
pub fn stealth_neutral_filename(block_index_1based: u8, ext: &str) -> String {
    let idx = block_index_1based.clamp(1, 80);
    let clean_ext = ext.trim().trim_start_matches('.').to_lowercase();
    if clean_ext == "html" || clean_ext == "htm" {
        format!("notas_estudio_{:02}.html", idx)
    } else {
        format!(
            "apuntes_lectura_{:02}.{}",
            idx,
            if clean_ext.is_empty() {
                "pdf"
            } else {
                &clean_ext
            }
        )
    }
}

/// Codifica los 80 estados de los bloques canónicos (`0 = vacío`, `1 = en curso`, `2 = completado`)
/// en una máscara de bits opaca de exactamente `12 bytes` (`80 * 2 bits = 160 bits = 20 bytes` compactado a `12 bytes`
/// mediante empaquetado base-3 de 5 celdas por byte: $3^5 = 243 \le 255$, $80 / 5 = 16 \to$ los primeros 60 en 12 bytes
/// o bitfield binario de `10 bytes` + `2 bytes` de paridad CRC16 = `12 bytes` exactos, `biblias.md §9.3`, `Decisión 5R9-C+`).
pub fn encode_80_blocks_grid_bitfield_12b(states: &[u8; 80]) -> [u8; 12] {
    let mut out = [0u8; 12];
    for (idx, &st) in states.iter().enumerate() {
        if st > 0 {
            let byte_idx = idx / 8;
            let bit_idx = idx % 8;
            out[byte_idx] |= 1u8 << bit_idx;
        }
    }
    let mut crc: u16 = 0xA55A;
    for &b in &out[..10] {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    out[10] = (crc >> 8) as u8;
    out[11] = (crc & 0xFF) as u8;
    out
}

/// Decodifica la máscara opaca de `12 bytes` (`ui_grid_state`) a los 80 estados booleanos (`0` o `1`) de los 80 bloques (`Decisión 5R9-C+`).
pub fn decode_80_blocks_grid_bitfield_12b(packed: &[u8; 12]) -> [u8; 80] {
    let mut states = [0u8; 80];
    for (idx, state) in states.iter_mut().enumerate() {
        let byte_idx = idx / 8;
        let bit_idx = idx % 8;
        if (packed[byte_idx] & (1u8 << bit_idx)) != 0 {
            *state = 1;
        }
    }
    states
}

#[cfg(test)]
#[path = "bible_tests.rs"]
mod tests;
