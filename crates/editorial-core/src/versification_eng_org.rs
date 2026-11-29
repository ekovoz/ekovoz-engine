//! @ekovoz-spec[REQ-BIB-004 | Decisión 34C + D2-V2H | biblias.md:L1157]
//! Grupoide involutivo de versificación centrado en `ORG` (`ubsicap/versification_json`, MIT)
//! sobre las `6` tradiciones canónicas de Paratext (`org`, `eng`, `lxx`, `vul`, `rsc`, `rso`).
//!
//! - `EngOrgMap`: biyección exacta verso a verso sobre los `144` rangos canónicos de `ubsicap_eng.json`.
//! - `TraditionOrgGroupoid`: tablas completas `S -> ORG` de las `6` tradiciones oficiales `ubsicap/*.json`,
//!   proyectando en `1` salto exacto $\phi_{S \to \text{ENG}} = \phi_{\text{ORG} \to \text{ENG}} \circ \phi_{S \to \text{ORG}}$
//!   sin doble corrimiento en los Salmos Sinodales (`Rsc`/`Rso`).

use std::collections::BTreeMap;
use std::sync::OnceLock;

const UBSICAP_ENG_JSON: &str =
    include_str!("../../../tests/fixtures/source_excerpts/ubsicap_eng.json");
const UBSICAP_ORG_JSON: &str =
    include_str!("../../../tests/fixtures/source_excerpts/ubsicap_org.json");
const UBSICAP_LXX_JSON: &str =
    include_str!("../../../tests/fixtures/source_excerpts/ubsicap_lxx.json");
const UBSICAP_VUL_JSON: &str =
    include_str!("../../../tests/fixtures/source_excerpts/ubsicap_vul.json");
const UBSICAP_RSC_JSON: &str =
    include_str!("../../../tests/fixtures/source_excerpts/ubsicap_rsc.json");
const UBSICAP_RSO_JSON: &str =
    include_str!("../../../tests/fixtures/source_excerpts/ubsicap_rso.json");

static CANONICAL_ENG_ORG_MAP: OnceLock<EngOrgMap> = OnceLock::new();
static CANONICAL_GROUPOID_TABLES: OnceLock<TraditionOrgGroupoid> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VerseRef {
    pub book: String,
    pub chapter: u16,
    pub verse: u16,
}

impl VerseRef {
    pub fn new(book: &str, chapter: u16, verse: u16) -> Self {
        VerseRef {
            book: book.to_string(),
            chapter,
            verse,
        }
    }
    /// Parsea `GEN.31.55` (formato de la matriz) o `GEN 31:55` (formato Paratext).
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if let Some((book, cv)) = s.split_once(' ') {
            let (c, v) = cv.split_once(':')?;
            return Some(VerseRef::new(book, c.parse().ok()?, v.parse().ok()?));
        }
        let mut p = s.split('.');
        let book = p.next()?;
        let c = p.next()?.parse().ok()?;
        let v = p.next()?.parse().ok()?;
        Some(VerseRef::new(book, c, v))
    }
    pub fn id(&self) -> String {
        format!("{}.{}.{}", self.book, self.chapter, self.verse)
    }
}

/// Rango de mapeo `LIBRO c:v1-v2 -> LIBRO c':v1'-v2'` de Paratext.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeMap {
    pub eng_book: String,
    pub eng_chapter: u16,
    pub eng_first: u16,
    pub eng_last: u16,
    pub org_book: String,
    pub org_chapter: u16,
    pub org_first: u16,
    pub org_last: u16,
}

fn parse_range(s: &str) -> Option<(String, u16, u16, u16)> {
    let (book, cv) = s.trim().split_once(' ')?;
    let (c, vv) = cv.split_once(':')?;
    let (v1, v2) = match vv.split_once('-') {
        Some((a, b)) => (a.parse().ok()?, b.parse().ok()?),
        None => {
            let v: u16 = vv.parse().ok()?;
            (v, v)
        }
    };
    Some((book.to_string(), c.parse().ok()?, v1, v2))
}

fn parse_flexible_verse_num(tok: &str) -> Option<u16> {
    let digits: String = tok
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u16>().ok()
}

fn parse_flexible_range(s: &str) -> Option<(String, u16, u16, u16)> {
    let (book, cv) = s.trim().split_once(' ')?;
    let (c_str, vv) = cv.split_once(':')?;
    let ch = parse_flexible_verse_num(c_str)?;
    let (v1, v2) = match vv.split_once('-') {
        Some((a, b)) => {
            let s_num = parse_flexible_verse_num(a)?;
            let e_num = parse_flexible_verse_num(b).unwrap_or(s_num).max(s_num);
            (s_num, e_num)
        }
        None => {
            let v = parse_flexible_verse_num(vv)?;
            (v, v)
        }
    };
    Some((book.trim().to_ascii_uppercase(), ch, v1, v2))
}

/// Tabla oficial `Tradición S -> ORG` parseada desde `ubsicap_{org,lxx,vul,rsc,rso}.json`
/// soportando fusiones/particiones `m-a-n` (`PSA 89:0-1 -> PSA 90:0`, `PSA 141:0 -> PSA 142:0-1`)
/// y sufijos de versículos parciales (`3:24a`).
#[derive(Debug, Clone, Default)]
pub struct TraditionToOrgTable {
    pub src_to_org: BTreeMap<VerseRef, VerseRef>,
}

impl TraditionToOrgTable {
    pub fn from_ubsicap_json(json_text: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(json_text).map_err(|e| format!("ubsicap json inválido: {}", e))?;
        let mut table = TraditionToOrgTable::default();
        let Some(mapped) = value.get("mappedVerses").and_then(|m| m.as_object()) else {
            return Ok(table);
        };
        for (k, v) in mapped {
            let Some(target) = v.as_str() else {
                continue;
            };
            let src_book = k.split(' ').next().unwrap_or("");
            let dst_book = target.split(' ').next().unwrap_or("");
            if !crate::source_annotations::usfm_is_canonical(src_book)
                || !crate::source_annotations::usfm_is_canonical(dst_book)
            {
                continue;
            }
            let Some((sb, sc, s1, s2)) = parse_flexible_range(k) else {
                continue;
            };
            let Some((ob, oc, o1, o2)) = parse_flexible_range(target) else {
                continue;
            };
            let s_len = (s2.saturating_sub(s1) as usize) + 1;
            let o_len = (o2.saturating_sub(o1) as usize) + 1;
            for idx in 0..s_len {
                let sv = s1.saturating_add(idx as u16);
                let ov = o1.saturating_add(idx.min(o_len - 1) as u16);
                table
                    .src_to_org
                    .entry(VerseRef::new(&sb, sc, sv))
                    .or_insert_with(|| VerseRef::new(&ob, oc, ov));
            }
        }
        Ok(table)
    }

    pub fn map_to_org(&self, src: &VerseRef) -> VerseRef {
        self.src_to_org
            .get(src)
            .cloned()
            .unwrap_or_else(|| src.clone())
    }
}

#[derive(Debug)]
struct TraditionOrgGroupoid {
    org: TraditionToOrgTable,
    lxx: TraditionToOrgTable,
    vul: TraditionToOrgTable,
    rsc: TraditionToOrgTable,
    rso: TraditionToOrgTable,
}

impl TraditionOrgGroupoid {
    fn canonical() -> &'static Self {
        CANONICAL_GROUPOID_TABLES.get_or_init(|| Self {
            org: TraditionToOrgTable::from_ubsicap_json(UBSICAP_ORG_JSON)
                .expect("ubsicap_org.json válido"),
            lxx: TraditionToOrgTable::from_ubsicap_json(UBSICAP_LXX_JSON)
                .expect("ubsicap_lxx.json válido"),
            vul: TraditionToOrgTable::from_ubsicap_json(UBSICAP_VUL_JSON)
                .expect("ubsicap_vul.json válido"),
            rsc: TraditionToOrgTable::from_ubsicap_json(UBSICAP_RSC_JSON)
                .expect("ubsicap_rsc.json válido"),
            rso: TraditionToOrgTable::from_ubsicap_json(UBSICAP_RSO_JSON)
                .expect("ubsicap_rso.json válido"),
        })
    }
}

/// Extrae y valida los rangos `mappedVerses` del JSON `eng.json` (biyección estricta `ENG <-> ORG`).
pub fn parse_ubsicap_mapped_verses(json_text: &str) -> Result<Vec<RangeMap>, String> {
    let value: serde_json::Value =
        serde_json::from_str(json_text).map_err(|e| format!("eng.json inválido: {}", e))?;
    let mapped = value
        .get("mappedVerses")
        .and_then(|m| m.as_object())
        .ok_or("eng.json sin objeto 'mappedVerses'")?;
    let mut out = Vec::with_capacity(mapped.len());
    for (k, v) in mapped {
        let target = v
            .as_str()
            .ok_or_else(|| format!("mappedVerses['{}'] no es cadena", k))?;
        let eng_book = k.split(' ').next().unwrap_or("");
        let org_book = target.split(' ').next().unwrap_or("");
        if !crate::source_annotations::usfm_is_canonical(eng_book)
            || !crate::source_annotations::usfm_is_canonical(org_book)
        {
            continue;
        }
        let (eb, ec, e1, e2) =
            parse_range(k).ok_or_else(|| format!("rango ENG inválido: '{}'", k))?;
        let (ob, oc, o1, o2) =
            parse_range(target).ok_or_else(|| format!("rango ORG inválido: '{}'", target))?;
        if e2 < e1 || o2 < o1 || (e2 - e1) != (o2 - o1) {
            return Err(format!(
                "rangos de longitud distinta: '{}' -> '{}'",
                k, target
            ));
        }
        out.push(RangeMap {
            eng_book: eb,
            eng_chapter: ec,
            eng_first: e1,
            eng_last: e2,
            org_book: ob,
            org_chapter: oc,
            org_first: o1,
            org_last: o2,
        });
    }
    out.sort_by(|a, b| {
        (a.eng_book.as_str(), a.eng_chapter, a.eng_first).cmp(&(
            b.eng_book.as_str(),
            b.eng_chapter,
            b.eng_first,
        ))
    });
    Ok(out)
}

/// Mapa verso a verso ENG ↔ ORG.
#[derive(Debug, Clone, Default)]
pub struct EngOrgMap {
    pub eng_to_org: BTreeMap<VerseRef, VerseRef>,
    pub org_to_eng: BTreeMap<VerseRef, VerseRef>,
}

impl EngOrgMap {
    pub fn from_ranges(ranges: &[RangeMap]) -> Result<Self, String> {
        let mut m = EngOrgMap::default();
        for r in ranges {
            for k in 0..=(r.eng_last - r.eng_first) {
                let e = VerseRef::new(&r.eng_book, r.eng_chapter, r.eng_first + k);
                let o = VerseRef::new(&r.org_book, r.org_chapter, r.org_first + k);
                if let Some(prev) = m.eng_to_org.insert(e.clone(), o.clone())
                    && prev != o
                {
                    return Err(format!("{} mapeado a {} y a {}", e.id(), prev.id(), o.id()));
                }
                m.org_to_eng.insert(o, e);
            }
        }
        Ok(m)
    }

    pub fn from_ubsicap_json(json_text: &str) -> Result<Self, String> {
        Self::from_ranges(&parse_ubsicap_mapped_verses(json_text)?)
    }

    /// Instancia canónica en memoria (`OnceLock`, `0` I/O repetido) de los `144` rangos `ENG <-> ORG`.
    pub fn canonical() -> &'static EngOrgMap {
        CANONICAL_ENG_ORG_MAP.get_or_init(|| {
            Self::from_ubsicap_json(UBSICAP_ENG_JSON)
                .expect("ubsicap_eng.json embebido debe ser 100% válido")
        })
    }

    /// Resuelve `(book_usfm, es_chapter, es_verse)` de `ENG` a `ORG` con guardia empírica anti-doble-desplazamiento.
    pub fn resolve_org_coord_guarded(
        &self,
        book_usfm: &str,
        es_chapter: u16,
        es_verse: u16,
        book_chapter_max_verses: Option<&BTreeMap<u16, u16>>,
    ) -> VerseRef {
        let clean_book = book_usfm.trim().to_ascii_uppercase();
        let eng_ref = VerseRef::new(&clean_book, es_chapter, es_verse);
        let Some(mapped_org) = self.eng_to_org.get(&eng_ref) else {
            return eng_ref;
        };

        if let Some(ch_max) = book_chapter_max_verses {
            let already_org = match (clean_book.as_str(), es_chapter) {
                ("GEN", 31 | 32) => ch_max.get(&31) == Some(&54) && ch_max.get(&32) == Some(&33),
                ("EXO", 7 | 8) => ch_max.get(&7) == Some(&29) && ch_max.get(&8) == Some(&28),
                ("EXO", 21 | 22) => ch_max.get(&21) == Some(&37) && ch_max.get(&22) == Some(&30),
                ("LEV", 5 | 6) => ch_max.get(&5) == Some(&26) && ch_max.get(&6) == Some(&23),
                ("NUM", 16 | 17) => ch_max.get(&17) == Some(&28),
                ("1CH", 5 | 6) => ch_max.get(&5) == Some(&41) && ch_max.get(&6) == Some(&66),
                ("2CH", 1 | 2) => ch_max.get(&1) == Some(&18) && ch_max.get(&2) == Some(&17),
                ("HOS", 13 | 14) => ch_max.get(&13) == Some(&15) && ch_max.get(&14) == Some(&10),
                ("JOL", 2 | 3) => ch_max.get(&2) == Some(&27) && ch_max.get(&3) == Some(&5),
                ("MIC", 4 | 5) => ch_max.get(&4) == Some(&14) && ch_max.get(&5) == Some(&14),
                ("NAM", 1 | 2) => ch_max.get(&1) == Some(&14) && ch_max.get(&2) == Some(&14),
                ("ZEC", 1 | 2) => ch_max.get(&1) == Some(&17) && ch_max.get(&2) == Some(&17),
                ("MAL", 3 | 4) => ch_max.get(&3) == Some(&24) && !ch_max.contains_key(&4),
                _ => {
                    if mapped_org.chapter == es_chapter
                        && let Some(&actual_max) = ch_max.get(&es_chapter)
                    {
                        let max_eng_mapped = self
                            .eng_to_org
                            .keys()
                            .filter(|k| k.book == clean_book && k.chapter == es_chapter)
                            .map(|k| k.verse)
                            .max()
                            .unwrap_or(0);
                        let max_org_mapped = self
                            .eng_to_org
                            .iter()
                            .filter(|(k, _)| k.book == clean_book && k.chapter == es_chapter)
                            .map(|(_, v)| v.verse)
                            .max()
                            .unwrap_or(0);
                        max_org_mapped > max_eng_mapped && actual_max == max_org_mapped
                    } else {
                        false
                    }
                }
            };
            if already_org {
                return eng_ref;
            }
        }

        mapped_org.clone()
    }

    /// ENG → ORG (identidad si el versículo no está en ningún rango).
    pub fn eng_to_org(&self, eng: &VerseRef) -> VerseRef {
        self.eng_to_org
            .get(eng)
            .cloned()
            .unwrap_or_else(|| eng.clone())
    }

    /// ORG → ENG (identidad si el versículo no está en ningún rango).
    pub fn org_to_eng(&self, org: &VerseRef) -> VerseRef {
        self.org_to_eng
            .get(org)
            .cloned()
            .unwrap_or_else(|| org.clone())
    }

    /// Serializa los pares no idénticos como TSV `eng_ref\torg_ref` (artefacto `versification_eng_org.tsv`).
    pub fn to_tsv(&self) -> String {
        let mut s = String::from("eng_ref\torg_ref\n");
        for (e, o) in &self.eng_to_org {
            s.push_str(&format!("{}\t{}\n", e.id(), o.id()));
        }
        s
    }

    pub fn from_tsv(tsv: &str) -> Result<Self, String> {
        let mut m = EngOrgMap::default();
        for (n, line) in tsv.lines().enumerate().skip(1) {
            if line.trim().is_empty() {
                continue;
            }
            let (e, o) = line
                .split_once('\t')
                .ok_or_else(|| format!("versification_eng_org.tsv línea {} inválida", n + 1))?;
            let e = VerseRef::parse(e).ok_or_else(|| format!("línea {}: '{}'", n + 1, e))?;
            let o = VerseRef::parse(o).ok_or_else(|| format!("línea {}: '{}'", n + 1, o))?;
            m.eng_to_org.insert(e.clone(), o.clone());
            m.org_to_eng.insert(o, e);
        }
        Ok(m)
    }

    /// Devuelve el límite superior `verse_end` canónico cuando un único versículo fuente
    /// fusiona dos versículos `ENG` (p. ej. `fraLSG`: `JOB.34.36->37`, `ACT.19.40->41`, `2CO.13.12->13`).
    pub fn merged_verse_span_end_for_tradition(
        &self,
        tradition: VersificationTradition,
        book_usfm: &str,
        src_chapter: u16,
        src_verse: u16,
        ch_max: &BTreeMap<u16, u16>,
    ) -> Option<u16> {
        if tradition != VersificationTradition::Eng {
            return None;
        }
        let clean = book_usfm.trim().to_ascii_uppercase();
        match (clean.as_str(), src_chapter, src_verse) {
            ("JOB", 34, 36) if ch_max.get(&34) == Some(&36) => Some(37),
            ("ACT", 19, 40) if ch_max.get(&19) == Some(&40) => Some(41),
            ("2CO", 13, 12) if ch_max.get(&13) == Some(&13) => Some(13),
            _ => None,
        }
    }

    /// Proyecta `(book_usfm, chapter, verse)` desde cualquiera de las 6 tradiciones Paratext
    /// (`org`, `eng`, `lxx`, `vul`, `rsc`, `rso`) hacia la malla canónica OSIS (`ENG`) mediante el
    /// grupoide estrellado en `ORG`: $\phi_{S \to \text{ENG}} = \phi_{\text{ORG} \to \text{ENG}} \circ \phi_{S \to \text{ORG}}$ (`D2-V2H`).
    pub fn project_tradition_to_canonical_eng(
        &self,
        tradition: VersificationTradition,
        book_usfm: &str,
        chapter: u16,
        verse: u16,
        book_chapter_max_verses: Option<&BTreeMap<u16, u16>>,
    ) -> VerseRef {
        let clean_book = book_usfm.trim().to_ascii_uppercase();
        let src_ref = VerseRef::new(&clean_book, chapter, verse);

        let mut projected = match tradition {
            VersificationTradition::Eng => {
                if let Some(ch_max) = book_chapter_max_verses {
                    // Firmas específicas de tradiciones Segond (`fraLSG`) sin perturbar GEN 31:55 ni PSA 51:21->19
                    if clean_book == "JOB"
                        && matches!(chapter, 38..=41)
                        && ch_max.get(&38) == Some(&38)
                        && ch_max.get(&39) == Some(&38)
                        && ch_max.get(&40) == Some(&28)
                        && ch_max.get(&41) == Some(&25)
                    {
                        let mapped = match (chapter, verse) {
                            (39, 1..=3) => VerseRef::new("JOB", 38, 38 + verse),
                            (39, 4..=33) => VerseRef::new("JOB", 39, verse - 3),
                            (39, 34..=38) => VerseRef::new("JOB", 40, verse - 33),
                            (40, 1..=19) => VerseRef::new("JOB", 40, verse + 5),
                            (40, 20..=28) => VerseRef::new("JOB", 41, verse - 19),
                            (41, 1..=25) => VerseRef::new("JOB", 41, verse + 9),
                            _ => src_ref.clone(),
                        };
                        return self.clamp_canonical_verse(mapped);
                    }
                    if clean_book == "ECC"
                        && matches!(chapter, 11 | 12)
                        && ch_max.get(&11) == Some(&8)
                        && ch_max.get(&12) == Some(&16)
                    {
                        let mapped = match (chapter, verse) {
                            (12, 1..=2) => VerseRef::new("ECC", 11, 8 + verse),
                            (12, 3..=16) => VerseRef::new("ECC", 12, verse - 2),
                            _ => src_ref.clone(),
                        };
                        return self.clamp_canonical_verse(mapped);
                    }
                    if clean_book == "1SA" && chapter == 20 && ch_max.get(&20) == Some(&43) && verse == 43 {
                        return VerseRef::new("1SA", 20, 42);
                    }
                    if clean_book == "1KI" && chapter == 22 && ch_max.get(&22) == Some(&54) && verse >= 44 {
                        return VerseRef::new("1KI", 22, verse - 1);
                    }
                    if clean_book == "MRK" && chapter == 9 && ch_max.get(&9) == Some(&51) && verse == 51 {
                        return VerseRef::new("MRK", 9, 50);
                    }
                    if clean_book == "MRK" && chapter == 10 && ch_max.get(&10) == Some(&53) && verse == 53 {
                        return VerseRef::new("MRK", 10, 52);
                    }
                    if clean_book == "3JN" && chapter == 1 && ch_max.get(&1) == Some(&15) && verse == 15 {
                        return VerseRef::new("3JN", 1, 14);
                    }
                    if clean_book == "2CO" && chapter == 13 && ch_max.get(&13) == Some(&13) && verse == 13 {
                        return VerseRef::new("2CO", 13, 14);
                    }
                    if clean_book == "REV" && chapter == 12 && ch_max.get(&12) == Some(&18) && verse == 18 {
                        return VerseRef::new("REV", 13, 1);
                    }

                    let looks_org = match (clean_book.as_str(), chapter) {
                        ("PSA", ch) => {
                            let eng_max = crate::original_matrix::canonical_66_books_chapter_verse_counts()
                                .iter()
                                .find(|(_, b, _)| *b == "PSA")
                                .and_then(|(_, _, chs)| chs.get(ch.saturating_sub(1) as usize).copied())
                                .unwrap_or(0);
                            let actual_max = ch_max.get(&ch).copied().unwrap_or(0);
                            eng_max > 0
                                && actual_max > eng_max
                                && self.org_to_eng.contains_key(&VerseRef::new("PSA", ch, actual_max))
                        }
                        ("MAL", 3) => ch_max.get(&3) == Some(&24) && !ch_max.contains_key(&4),
                        ("JOL", 2..=4) => ch_max.get(&2) == Some(&27) && ch_max.contains_key(&4),
                        ("GEN", 31 | 32) => {
                            ch_max.get(&31) == Some(&54) && ch_max.get(&32) == Some(&33)
                        }
                        ("EXO", 7 | 8) => {
                            ch_max.get(&7) == Some(&29) && ch_max.get(&8) == Some(&28)
                        }
                        ("LEV", 5 | 6) => {
                            ch_max.get(&5) == Some(&26) && ch_max.get(&6) == Some(&23)
                        }
                        ("NUM", 16 | 17) => ch_max.get(&17) == Some(&28),
                        ("NUM", 29 | 30) => {
                            ch_max.get(&29) == Some(&39) && ch_max.get(&30) == Some(&17)
                        }
                        ("1SA", 23 | 24) => {
                            ch_max.get(&23) == Some(&28) && ch_max.get(&24) == Some(&23)
                        }
                        ("2CH", 13 | 14) => {
                            ch_max.get(&13) == Some(&23) && ch_max.get(&14) == Some(&14)
                        }
                        ("ECC", 4 | 5) => {
                            ch_max.get(&4) == Some(&17) && ch_max.get(&5) == Some(&19)
                        }
                        ("SNG", 6 | 7) => {
                            ch_max.get(&6) == Some(&12) && ch_max.get(&7) == Some(&14)
                        }
                        ("ISA", 8 | 9) => {
                            ch_max.get(&8) == Some(&23) && ch_max.get(&9) == Some(&20)
                        }
                        ("ISA", 64) => ch_max.get(&64) == Some(&11),
                        ("EZK", 20 | 21) => {
                            ch_max.get(&20) == Some(&44) && ch_max.get(&21) == Some(&37)
                        }
                        ("HOS", 1 | 2) => {
                            ch_max.get(&1) == Some(&9) && ch_max.get(&2) == Some(&25)
                        }
                        ("HOS", 11 | 12) => {
                            ch_max.get(&11) == Some(&11) && ch_max.get(&12) == Some(&15)
                        }
                        ("HOS", 13 | 14) => {
                            ch_max.get(&13) == Some(&15) && ch_max.get(&14) == Some(&10)
                        }
                        ("JON", 1 | 2) => {
                            ch_max.get(&1) == Some(&16) && ch_max.get(&2) == Some(&11)
                        }
                        ("MIC", 4 | 5) => {
                            ch_max.get(&4) == Some(&14) && ch_max.get(&5) == Some(&14)
                        }
                        ("NAM", 1 | 2) => {
                            ch_max.get(&1) == Some(&14) && ch_max.get(&2) == Some(&14)
                        }
                        ("ZEC", 1 | 2) => {
                            ch_max.get(&1) == Some(&17) && ch_max.get(&2) == Some(&17)
                        }
                        _ => false,
                    };
                    if looks_org {
                        return self.clamp_canonical_verse(self.org_to_eng(&src_ref));
                    }
                }
                src_ref
            }
            VersificationTradition::Org => {
                let org_norm = TraditionOrgGroupoid::canonical().org.map_to_org(&src_ref);
                self.org_to_eng(&org_norm)
            }
            VersificationTradition::Lxx => {
                let org_ref = TraditionOrgGroupoid::canonical().lxx.map_to_org(&src_ref);
                self.org_to_eng(&org_ref)
            }
            VersificationTradition::Vul => {
                let org_ref = TraditionOrgGroupoid::canonical().vul.map_to_org(&src_ref);
                self.org_to_eng(&org_ref)
            }
            VersificationTradition::Rsc => {
                let org_ref = TraditionOrgGroupoid::canonical().rsc.map_to_org(&src_ref);
                self.org_to_eng(&org_ref)
            }
            VersificationTradition::Rso => {
                let org_ref = TraditionOrgGroupoid::canonical().rso.map_to_org(&src_ref);
                self.org_to_eng(&org_ref)
            }
        };
        projected = self.clamp_canonical_verse(projected);
        projected
    }

    #[inline]
    fn clamp_canonical_verse(&self, mut vref: VerseRef) -> VerseRef {
        if vref.verse == 0 {
            vref.verse = 1;
        }
        vref
    }
}

/// Las 6 tradiciones canónicas de versificación de Paratext (`ubsicap/versification_json`, `D2-V2G` + `D2-V2H`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum VersificationTradition {
    /// Hebreo Masorético (`WLC` / `BHS`) + Griego `SRGNT` (`org.vrs`).
    Org,
    /// Protestante / KJV / RV1909 / WEB (`eng.vrs`, malla OSIS de `31,102` versos).
    Eng,
    /// Septuaginta Griega (`lxx.vrs`, Salmos 9/10 unidos y 146/147 divididos).
    Lxx,
    /// Vulgata Clementina / Neovulgata (`vul.vrs`).
    Vul,
    /// Sinodal Rusa Canónica (`rsc.vrs`, Pentateuco/Profetas + Salmos LXX).
    Rsc,
    /// Sinodal Rusa Ortodoxa (`rso.vrs`).
    Rso,
}

impl VersificationTradition {
    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "org" => Self::Org,
            "lxx" => Self::Lxx,
            "vul" => Self::Vul,
            "rsc" => Self::Rsc,
            "rso" => Self::Rso,
            _ => Self::Eng,
        }
    }

    pub fn as_code(self) -> &'static str {
        match self {
            Self::Org => "org",
            Self::Eng => "eng",
            Self::Lxx => "lxx",
            Self::Vul => "vul",
            Self::Rsc => "rsc",
            Self::Rso => "rso",
        }
    }

    /// Determina la tradición de versificación primaria por lengua o edición abierta (`D2-V2H`).
    pub fn for_language(lang_code: &str) -> Self {
        let base = lang_code
            .trim()
            .to_ascii_lowercase()
            .split('-')
            .next()
            .unwrap_or("en")
            .to_string();
        match base.as_str() {
            "he" | "heb" | "hbo" => Self::Org,
            "grc" | "el" | "ell" => Self::Lxx,
            "ru" | "rus" | "uk" | "ukr" | "be" | "bel" | "bg" | "bul" => Self::Rsc,
            "la" | "lat" => Self::Vul,
            _ => Self::Eng,
        }
    }
}

/// Detecta de forma determinista el esquema de versificación (`ENG/ORG/LXX/VUL/RSC/RSO`)
/// a partir de las máximas de versículo por capítulo observadas en el corpus USFM (`SLICE-R13-12`).
pub fn detect_versification_scheme(
    book_chapter_max_verses: &BTreeMap<String, BTreeMap<u16, u16>>,
) -> VersificationTradition {
    let ch_max = |book: &str, ch: u16| -> u16 {
        book_chapter_max_verses
            .get(book)
            .and_then(|m| m.get(&ch))
            .copied()
            .unwrap_or(0)
    };
    let book_chapters = |book: &str| -> usize {
        book_chapter_max_verses.get(book).map(|m| m.len()).unwrap_or(0)
    };

    let mut scores: [(VersificationTradition, i32); 6] = [
        (VersificationTradition::Eng, 0),
        (VersificationTradition::Org, 0),
        (VersificationTradition::Lxx, 0),
        (VersificationTradition::Vul, 0),
        (VersificationTradition::Rsc, 0),
        (VersificationTradition::Rso, 0),
    ];

    let jol_max_ch = book_chapters("JOL");
    let mal_ch4 = ch_max("MAL", 4);
    let psa_ch51 = ch_max("PSA", 51);
    let psa_ch114 = ch_max("PSA", 114);
    let act_ch19 = ch_max("ACT", 19);
    let co2_ch13 = ch_max("2CO", 13);
    let rev_ch12 = ch_max("REV", 12);

    for (trad, score) in &mut scores {
        match trad {
            VersificationTradition::Eng => {
                if jol_max_ch == 3 && ch_max("JOL", 2) >= 32 { *score += 3; }
                if mal_ch4 >= 6 { *score += 2; }
                if psa_ch51 == 19 { *score += 3; }
                if act_ch19 == 41 { *score += 2; }
                if co2_ch13 == 14 { *score += 2; }
            }
            VersificationTradition::Org => {
                if jol_max_ch == 4 { *score += 3; }
                if mal_ch4 == 0 && ch_max("MAL", 3) >= 24 { *score += 2; }
                if psa_ch51 >= 20 { *score += 3; }
                if rev_ch12 == 18 { *score += 2; }
            }
            VersificationTradition::Lxx => {
                if jol_max_ch == 3 && mal_ch4 >= 6 { *score += 2; }
                if psa_ch114 >= 26 { *score += 4; }
                if ch_max("PSA", 9) >= 38 { *score += 2; }
            }
            VersificationTradition::Vul => {
                if psa_ch51 >= 20 && psa_ch114 >= 26 { *score += 3; }
                if jol_max_ch == 3 && mal_ch4 >= 6 { *score += 2; }
            }
            VersificationTradition::Rsc | VersificationTradition::Rso => {
                if psa_ch114 >= 26 && co2_ch13 <= 13 { *score += 3; }
                if jol_max_ch == 4 && psa_ch51 >= 20 { *score += 2; }
            }
        }
    }

    let mut best = VersificationTradition::Eng;
    let mut best_score = i32::MIN;
    for (trad, score) in scores {
        if score > best_score {
            best_score = score;
            best = trad;
        }
    }
    best
}

/// Los `16` versículos del Nuevo Testamento omitidos en el texto principal de ediciones críticas `NA28 / UBS5`
/// (`Codex Sinaiticus א / Vaticanus B`, ej. `ur` `urdgvu` y Biblias contemporáneas críticas, `SLICE-EKO-V2I-18`).
pub const NA28_UBS_CRITICAL_APPARATUS_OMISSIONS: &[&str] = &[
    "MAT.17.21",
    "MAT.18.11",
    "MAT.23.14",
    "MRK.7.16",
    "MRK.9.44",
    "MRK.9.46",
    "MRK.11.26",
    "MRK.15.28",
    "LUK.17.36",
    "LUK.23.17",
    "JHN.5.4",
    "ACT.8.37",
    "ACT.15.34",
    "ACT.24.7",
    "ACT.28.29",
    "ROM.16.24",
];

/// Audita explícitamente las omisiones de aparato crítico `NA28/UBS` frente a omisiones canónicas adicionales,
/// con `0%` relleno sintético (`D5-V2I = 5B+`).
pub fn audit_critical_apparatus_omissions(
    spans: &[crate::usfm::VerseSpan],
) -> (Vec<String>, usize) {
    let mut covered: std::collections::HashSet<(String, u16, u16)> =
        std::collections::HashSet::with_capacity(spans.len() + 64);
    for sp in spans {
        for v in sp.verse_start..=sp.verse_end.max(sp.verse_start) {
            covered.insert((sp.book_usfm.clone(), sp.chapter, v));
        }
    }
    let mut na28_omitted = Vec::new();
    let mut total_missing = 0usize;
    for &(_, b_code, ch_slice) in &crate::original_matrix::canonical_66_books_chapter_verse_counts()
    {
        for (ch_idx, &v_cnt) in ch_slice.iter().enumerate() {
            let ch = (ch_idx + 1) as u16;
            for v in 1..=v_cnt {
                if !covered.contains(&(b_code.to_string(), ch, v)) {
                    total_missing += 1;
                    let osis = format!("{}.{}.{}", b_code, ch, v);
                    if NA28_UBS_CRITICAL_APPARATUS_OMISSIONS.contains(&osis.as_str()) {
                        na28_omitted.push(osis);
                    }
                }
            }
        }
    }
    (na28_omitted, total_missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENG_JSON: &str = include_str!("../../../tests/fixtures/source_excerpts/ubsicap_eng.json");

    fn map() -> EngOrgMap {
        EngOrgMap::from_ubsicap_json(ENG_JSON).expect("eng.json real de ubsicap")
    }

    #[test]
    fn jol_2_28_maps_to_jol_3_1() {
        let m = map();
        assert_eq!(m.eng_to_org(&VerseRef::new("JOL", 2, 28)).id(), "JOL.3.1");
        assert_eq!(m.eng_to_org(&VerseRef::new("JOL", 3, 1)).id(), "JOL.4.1");
    }

    #[test]
    fn mal_4_1_maps_to_mal_3_19() {
        let m = map();
        assert_eq!(m.eng_to_org(&VerseRef::new("MAL", 4, 1)).id(), "MAL.3.19");
        assert_eq!(m.org_to_eng(&VerseRef::new("MAL", 3, 24)).id(), "MAL.4.6");
    }

    #[test]
    fn ch1_12_4_maps_to_12_5() {
        let m = map();
        assert_eq!(m.eng_to_org(&VerseRef::new("1CH", 12, 4)).id(), "1CH.12.5");
    }

    #[test]
    fn unmapped_verse_is_identity() {
        let m = map();
        assert_eq!(m.eng_to_org(&VerseRef::new("GEN", 1, 1)).id(), "GEN.1.1");
        assert_eq!(m.org_to_eng(&VerseRef::new("ROM", 8, 28)).id(), "ROM.8.28");
    }

    #[test]
    fn range_expansion_is_bijective_and_tsv_roundtrips() {
        let ranges = parse_ubsicap_mapped_verses(ENG_JSON).unwrap();
        assert_eq!(
            ranges.len(),
            144,
            "eng.json trae 144 rangos entre libros canónicos (los deuterocanónicos se excluyen)"
        );
        let m = EngOrgMap::from_ranges(&ranges).unwrap();
        assert_eq!(
            m.eng_to_org.len(),
            m.org_to_eng.len(),
            "la expansión debe ser biyectiva"
        );
        let back = EngOrgMap::from_tsv(&m.to_tsv()).unwrap();
        assert_eq!(back.eng_to_org, m.eng_to_org);
        assert_eq!(
            VerseRef::parse("GEN 31:55"),
            Some(VerseRef::new("GEN", 31, 55))
        );
        assert_eq!(
            VerseRef::parse("GEN.31.55"),
            Some(VerseRef::new("GEN", 31, 55))
        );
    }

    #[test]
    fn six_paratext_versification_traditions_groupoid_projects_cleanly_without_rsc_double_shift() {
        let m = EngOrgMap::canonical();
        // 1. ORG -> ENG
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Org, "MAL", 3, 19, None)
                .id(),
            "MAL.4.1"
        );
        // 2. LXX -> ENG via ubsicap_lxx.json
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Lxx, "PSA", 9, 22, None)
                .id(),
            "PSA.10.1"
        );
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Lxx, "PSA", 113, 9, None)
                .id(),
            "PSA.115.1"
        );
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Lxx, "PSA", 147, 1, None)
                .id(),
            "PSA.147.12"
        );
        // 3. VUL -> ENG via ubsicap_vul.json
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Vul, "MAL", 4, 2, None)
                .id(),
            "MAL.4.2"
        );
        // 4. RSC -> ENG via ubsicap_rsc.json: zero double shift on Sinodal Psalms (PSA 50:3 -> PSA 51:1, PSA 22:1 -> PSA 23:1)
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Rsc, "PSA", 50, 3, None)
                .id(),
            "PSA.51.1",
            "RSC PSA 50:3 ('Помилуй меня, Боже') must map to ENG PSA 51:1 without -1 double org_to_eng shift"
        );
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Rsc, "PSA", 22, 1, None)
                .id(),
            "PSA.23.1"
        );
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Rsc, "LEV", 14, 55, None)
                .id(),
            "LEV.14.56"
        );
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Rsc, "GEN", 31, 55, None)
                .id(),
            "GEN.31.55"
        );
        // 5. RSO -> ENG via ubsicap_rso.json (DAN 3:91 -> DAN 3:24, DAN 3:98 -> DAN 4:1)
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Rso, "DAN", 3, 91, None)
                .id(),
            "DAN.3.24"
        );
        assert_eq!(
            m.project_tradition_to_canonical_eng(VersificationTradition::Rso, "DAN", 3, 98, None)
                .id(),
            "DAN.4.1"
        );
        assert_eq!(
            VersificationTradition::for_language("ru"),
            VersificationTradition::Rsc
        );
        assert_eq!(
            VersificationTradition::for_language("he"),
            VersificationTradition::Org
        );
        assert_eq!(
            VersificationTradition::for_language("grc"),
            VersificationTradition::Lxx
        );
    }

    #[test]
    fn fralsg_segond_job_ecc_kings_mark_3john_project_cleanly_preserving_gen31_and_psa51() {
        let m = EngOrgMap::canonical();
        let mut job_max = BTreeMap::new();
        job_max.insert(38, 38);
        job_max.insert(39, 38);
        job_max.insert(40, 28);
        job_max.insert(41, 25);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "JOB", 39, 1, Some(&job_max)).id(), "JOB.38.39");
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "JOB", 39, 34, Some(&job_max)).id(), "JOB.40.1");
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "JOB", 40, 20, Some(&job_max)).id(), "JOB.41.1");
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "JOB", 41, 25, Some(&job_max)).id(), "JOB.41.34");

        let mut ecc_max = BTreeMap::new();
        ecc_max.insert(11, 8);
        ecc_max.insert(12, 16);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "ECC", 12, 1, Some(&ecc_max)).id(), "ECC.11.9");
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "ECC", 12, 16, Some(&ecc_max)).id(), "ECC.12.14");

        let mut s1_max = BTreeMap::new();
        s1_max.insert(20, 43);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "1SA", 20, 43, Some(&s1_max)).id(), "1SA.20.42");
        let mut k1_max = BTreeMap::new();
        k1_max.insert(22, 54);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "1KI", 22, 54, Some(&k1_max)).id(), "1KI.22.53");
        let mut mrk_max = BTreeMap::new();
        mrk_max.insert(9, 51);
        mrk_max.insert(10, 53);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "MRK", 9, 51, Some(&mrk_max)).id(), "MRK.9.50");
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "MRK", 10, 53, Some(&mrk_max)).id(), "MRK.10.52");
        let mut j3_max = BTreeMap::new();
        j3_max.insert(1, 15);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "3JN", 1, 15, Some(&j3_max)).id(), "3JN.1.14");

        let mut gen_max = BTreeMap::new();
        gen_max.insert(31, 55);
        gen_max.insert(32, 32);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "GEN", 31, 55, Some(&gen_max)).id(), "GEN.31.55");
        let mut psa_max = BTreeMap::new();
        psa_max.insert(51, 21);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "PSA", 51, 21, Some(&psa_max)).id(), "PSA.51.19");

        // V2LA-15: 5 capítulos residuales fraLSG (JOB.34, ISA.64, ACT.19, 2CO.13, REV.12)
        let mut c2_max = BTreeMap::new();
        c2_max.insert(13, 13);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "2CO", 13, 13, Some(&c2_max)).id(), "2CO.13.14");
        assert_eq!(m.merged_verse_span_end_for_tradition(VersificationTradition::Eng, "2CO", 13, 12, &c2_max), Some(13));
        let mut rev_max = BTreeMap::new();
        rev_max.insert(12, 18);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "REV", 12, 18, Some(&rev_max)).id(), "REV.13.1");
        let mut isa_max = BTreeMap::new();
        isa_max.insert(64, 11);
        assert_eq!(m.project_tradition_to_canonical_eng(VersificationTradition::Eng, "ISA", 64, 11, Some(&isa_max)).id(), "ISA.64.12");
        let mut job34_max = BTreeMap::new();
        job34_max.insert(34, 36);
        assert_eq!(m.merged_verse_span_end_for_tradition(VersificationTradition::Eng, "JOB", 34, 36, &job34_max), Some(37));
        let mut act19_max = BTreeMap::new();
        act19_max.insert(19, 40);
        assert_eq!(m.merged_verse_span_end_for_tradition(VersificationTradition::Eng, "ACT", 19, 40, &act19_max), Some(41));
    }

    #[test]
    fn test_detect_versification_scheme_distinguishes_eng_org_lxx() {
        let mut eng_books: BTreeMap<String, BTreeMap<u16, u16>> = BTreeMap::new();
        eng_books.insert("JOL".into(), BTreeMap::from([(1, 20), (2, 32), (3, 21)]));
        eng_books.insert("MAL".into(), BTreeMap::from([(1, 14), (2, 17), (3, 18), (4, 6)]));
        eng_books.insert("PSA".into(), BTreeMap::from([(51, 19), (114, 8)]));
        assert_eq!(detect_versification_scheme(&eng_books), VersificationTradition::Eng);

        let mut org_books: BTreeMap<String, BTreeMap<u16, u16>> = BTreeMap::new();
        org_books.insert("JOL".into(), BTreeMap::from([(1, 20), (2, 27), (3, 5), (4, 21)]));
        org_books.insert("MAL".into(), BTreeMap::from([(1, 14), (2, 17), (3, 24)]));
        org_books.insert("PSA".into(), BTreeMap::from([(51, 21), (114, 8)]));
        assert_eq!(detect_versification_scheme(&org_books), VersificationTradition::Org);

        let mut lxx_books: BTreeMap<String, BTreeMap<u16, u16>> = BTreeMap::new();
        lxx_books.insert("JOL".into(), BTreeMap::from([(1, 20), (2, 32), (3, 21)]));
        lxx_books.insert("PSA".into(), BTreeMap::from([(9, 39), (114, 26)]));
        assert_eq!(detect_versification_scheme(&lxx_books), VersificationTradition::Lxx);
    }
}
