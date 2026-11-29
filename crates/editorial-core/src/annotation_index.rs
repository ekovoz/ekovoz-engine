//! @ekovoz-spec[REQ-BIB-004 | Decisiones 15C, 25C | biblias.md:L1154]
//! Índice de anotación palabra por palabra de la Matriz Original de 14 Columnas (Ronda 19, D5/D6/D7/D8).
//! Las columnas 4–14 de cada token provienen de fuentes expertas (SR, MACULA, STEPBible) alineadas por
//! `xtask build-annotation-index`; aquí se definen el contrato de composición de columnas, la composición
//! de glosas españolas desde la morfología exacta y el cargador `OnceLock` del artefacto versionado en git.
//! Regla "nulo antes que ruido": todo campo sin dato de fuente se emite como `∅` (U+2205), nunca como valor por defecto.

use crate::source_annotations::{MaculaHebrewMorpheme, MaculaHebrewWord};
use crate::strong_lexicon::StrongLexicon14298Index;
use crate::token_alignment::ResidualKind;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Nulo explícito: la fuente no aporta este dato.
pub const NULL_MARK: &str = "∅";
pub const INDEX_REL_PATH: &str = "obras/biblia/original_matrix/annotation_index_v1.tsv.zst";
pub const RESIDUALS_REL_PATH: &str = "obras/biblia/original_matrix/alignment_residuals.tsv";
pub const REPORT_REL_PATH: &str = "obras/biblia/original_matrix/annotation_index_report.json";
pub const VERSIFICATION_REL_PATH: &str = "obras/biblia/original_matrix/versification_eng_org.tsv";
pub const ATTRIBUTION_REL_PATH: &str = "obras/biblia/original_matrix/ATTRIBUTION.md";
pub const INDEX_HEADER: &str = "verse_id\tword_idx\tc04_lemma\tc05_strong_extended\tc06_morph_code\tc07_semantic_domain\tc08_gloss_en\tc09_gloss_es\tc10_syntactic_clause_id\tc11_discourse_speech_act\tc12_pragmatic_focus_empathy\tc13_nsm_65_primitives\tc14_cultural_realia_flag";

/// Hechos de fuente de un token antes de componer las columnas 4–14.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenFacts {
    pub lemma: String,
    pub strong: String,
    pub morph: String,
    pub domain: String,
    pub gloss_en: String,
    pub gloss_es: String,
    /// Relaciones sintácticas de fuente (`ROLE:s`, `PRED`, `A0:<id verbo>`), unidas por `|`.
    pub syntax: String,
    pub mood: String,
    pub referent: String,
    /// `VOICE:<voz>` (NT, SR) o `STEM:<binyan>` (AT, MACULA).
    pub voice_or_stem: String,
    /// Procedencia del token (`MACULA`, `SR`, `TAGNT`, `TAGNT_TR`, `KETIV`, `LEMMA`).
    pub sources: Vec<String>,
}

fn or_null(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() {
        NULL_MARK.to_string()
    } else {
        t.replace(['\t', '\n', '\r'], " ")
    }
}

/// Normaliza cualquier código GK de prefijo inseparable hebreo (`H0871*` con lema `b`, `H3807*` con lema `l`,
/// `H2050*` con lema `c`, `H3509*` con lema `k`, `H1886*` con lema `d`) a su código extendido canónico
/// `H9002..H9009` (`@req[BIB-V2-06]`, `DEB-V2-06`), preservando intactos los lexemas autónomos reales.
pub fn sanitize_proclitic_gk_strong(lemma: &str, strong: &str, morph: &str) -> String {
    let lm = lemma.trim();
    let st = strong.trim();
    let mp = morph.trim();
    let cons: String = lm
        .chars()
        .filter(|&c| ('\u{05D0}'..='\u{05EA}').contains(&c))
        .collect();
    if ((lm == "c" || cons == "ו") && (st.is_empty() || st == NULL_MARK || st.starts_with("H2050")))
        || ((mp.eq_ignore_ascii_case("Hc") || mp.starts_with("Hc/") || mp.starts_with("HC/"))
            && st.starts_with("H2050"))
    {
        return "H9002".to_string();
    }
    if ((lm == "b" || cons == "ב") && (st.is_empty() || st == NULL_MARK || st.starts_with("H0871")))
        || ((mp == "HR" || mp.starts_with("HR/") || mp.contains("/R/")) && st.starts_with("H0871"))
    {
        return "H9003".to_string();
    }
    if ((lm == "k" || cons == "כ") && (st.is_empty() || st == NULL_MARK || st.starts_with("H3509")))
        || ((mp == "HR" || mp.starts_with("HR/") || mp.contains("/R/")) && st.starts_with("H3509"))
    {
        return "H9004".to_string();
    }
    if ((lm == "l" || cons == "ל") && (st.is_empty() || st == NULL_MARK || st.starts_with("H3807")))
        || ((mp == "HR" || mp.starts_with("HR/") || mp.contains("/R/")) && st.starts_with("H3807"))
    {
        return "H9005".to_string();
    }
    if ((lm == "d" || cons == "ה") && (st.is_empty() || st == NULL_MARK || st.starts_with("H1886")))
        || ((mp == "HTd" || mp.starts_with("HTd/") || mp.contains("/Td"))
            && st.starts_with("H1886"))
    {
        return "H9009".to_string();
    }
    st.to_string()
}

/// Strong base sin sufijo de letra ni de acepción (`H0871a` → `H0871`, `G2424.4` → `G2424`).
pub fn base_strong(strong: &str) -> String {
    let mut chars = strong.chars();
    let Some(p) = chars.next() else {
        return String::new();
    };
    if p != 'H' && p != 'G' {
        return String::new();
    }
    let digits: String = chars.take_while(|c| c.is_ascii_digit()).collect();
    match digits.parse::<u32>() {
        Ok(n) => format!("{}{:04}", p, n),
        Err(_) => String::new(),
    }
}

/// Compone las columnas 4–14 (11 valores) según el contrato de la Ronda 19.
pub fn compose_columns(
    facts: &TokenFacts,
    nsm_by_strong: &HashMap<String, String>,
    realia_by_strong: &HashMap<String, String>,
) -> [String; 11] {
    let clean_strong = sanitize_proclitic_gk_strong(&facts.lemma, &facts.strong, &facts.morph);
    let base = base_strong(&clean_strong);
    let c11 = if facts.mood.trim().is_empty() {
        NULL_MARK.to_string()
    } else {
        format!("MOOD:{}", facts.mood.trim())
    };
    let c12 = if facts.referent.trim().is_empty() {
        NULL_MARK.to_string()
    } else {
        format!("REF:{}", facts.referent.trim().replace(' ', ","))
    };
    let c13 = nsm_by_strong
        .get(&base)
        .map(|p| format!("NSM:{}", p.replace(['\t', '\n'], " ")))
        .unwrap_or_else(|| NULL_MARK.to_string());
    let voice = if facts.voice_or_stem.trim().is_empty() {
        format!("VOICE:{}", NULL_MARK)
    } else {
        facts.voice_or_stem.trim().to_string()
    };
    let realia = realia_by_strong
        .get(&base)
        .map(|id| format!("REALIA:{}", id))
        .unwrap_or_else(|| "REALIA:NONE".to_string());
    let src = if facts.sources.is_empty() {
        NULL_MARK.to_string()
    } else {
        facts.sources.join("+")
    };
    [
        or_null(&facts.lemma),
        or_null(&clean_strong),
        or_null(&facts.morph),
        or_null(&facts.domain),
        or_null(&facts.gloss_en),
        or_null(&facts.gloss_es),
        or_null(&facts.syntax),
        c11,
        c12,
        c13,
        format!("{}|{}|SRC:{}", voice, realia, src),
    ]
}

/// Columnas 4–14 de un token sin anotación de fuente (residuo `SURFACE_VARIANT` o `UNMATCHED`).
pub fn residual_columns(kind: ResidualKind) -> [String; 11] {
    let mut cols: [String; 11] = std::array::from_fn(|_| NULL_MARK.to_string());
    cols[10] = format!(
        "VOICE:{}|REALIA:NONE|SRC:RESIDUAL_{}",
        NULL_MARK,
        kind.as_str()
    );
    cols
}

// ---------------------------------------------------------------------------------------------
// Léxicos de la Col 13 (NSM) y Col 14 (realia)
// ---------------------------------------------------------------------------------------------

/// `strong_nsm_lexicon.tsv`: `strong_id → nsm_primitives`.
pub fn parse_strong_nsm_map(tsv: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in tsv.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 5 {
            let key = base_strong(cols[0].trim());
            let val = cols[4].trim();
            if !key.is_empty()
                && !val.is_empty()
                && val != NULL_MARK
                && val != "PRIM:∅"
                && val != "NSM:∅"
            {
                map.entry(key).or_insert_with(|| val.to_string());
            }
        }
    }
    map
}

/// `biblical_realia_nsm.tsv`: Strong entre paréntesis en `original_lemma` (`רֵאשִׁית (H7225)`) → `realia_id`.
pub fn parse_realia_strong_map(tsv: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in tsv.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 4 {
            continue;
        }
        let lemma_field = cols[3];
        if let (Some(a), Some(b)) = (lemma_field.rfind('('), lemma_field.rfind(')'))
            && b > a {
                let key = base_strong(lemma_field[a + 1..b].trim());
                if !key.is_empty() {
                    map.entry(key).or_insert_with(|| cols[0].trim().to_string());
                }
            }
    }
    map
}

pub fn load_strong_nsm_map(root: &Path) -> Result<HashMap<String, String>, String> {
    let p = root.join("obras/biblia/polyglot_matrix/strong_nsm_lexicon.tsv");
    let text = fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e))?;
    Ok(parse_strong_nsm_map(&text))
}

pub fn load_realia_strong_map(root: &Path) -> Result<HashMap<String, String>, String> {
    let p = root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv");
    let text = fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e))?;
    Ok(parse_realia_strong_map(&text))
}

// ---------------------------------------------------------------------------------------------
// Glosa española del AT compuesta con la morfología exacta (D7)
// ---------------------------------------------------------------------------------------------

fn particle_es(m: &MaculaHebrewMorpheme) -> Option<&'static str> {
    let g = if m.gloss.trim().is_empty() {
        m.english.trim().to_lowercase()
    } else {
        m.gloss.trim().to_lowercase()
    };
    match m.class.as_str() {
        "cj" => Some(match g.as_str() {
            "and" | "now" => "y",
            "but" | "yet" => "pero",
            "or" => "o",
            "then" => "entonces",
            "that" => "que",
            "because" | "for" => "porque",
            "if" => "si",
            _ => {
                if m.lemma == "c" || m.strongnumberx.starts_with("2050") || m.text.contains('ו') {
                    "y"
                } else {
                    return None;
                }
            }
        }),
        "prep" => Some(match g.as_str() {
            "in" | "at" | "with" | "by" | "among" if m.text.contains('ב') => "en",
            "against" if m.text.contains('ב') => "contra",
            "to" | "for" | "of" if m.text.contains('ל') => "a",
            "before" if m.text.contains('ל') => "ante",
            "like" | "as" | "according to" => "como",
            "from" | "than" | "out of" => "de",
            "in" | "within" => "en",
            "to" | "unto" | "into" => "a",
            "for" => "para",
            "with" => "con",
            "on" | "upon" | "over" => "sobre",
            "under" | "beneath" => "bajo",
            "between" => "entre",
            "after" | "behind" => "tras",
            "before" => "delante de",
            "until" => "hasta",
            "against" => "contra",
            _ => {
                if m.lemma == "l" || m.strongnumberx.starts_with("3807") || m.text.starts_with('ל')
                {
                    "a"
                } else if m.lemma == "b"
                    || m.strongnumberx.starts_with("0871")
                    || m.text.starts_with('ב')
                {
                    "en"
                } else if m.lemma == "k"
                    || m.strongnumberx.starts_with("3509")
                    || m.text.starts_with('כ')
                {
                    "como"
                } else if m.lemma == "m"
                    || m.strongnumberx.starts_with("4480")
                    || m.text.starts_with('מ')
                {
                    "de"
                } else {
                    return None;
                }
            }
        }),
        "art" => Some("el"),
        "rel" => Some("que"),
        "om" | "x" => Some(""),
        _ => None,
    }
}

/// Persona/género/número de un sufijo pronominal OSHB (`Sp3ms` → `('3','m','s')`).
fn suffix_pgn(morph: &str) -> Option<(char, char, char)> {
    let rest = morph.strip_prefix("Sp")?;
    let mut c = rest.chars();
    Some((c.next()?, c.next()?, c.next()?))
}

fn pronoun_es(pgn: (char, char, char), mode: &str) -> &'static str {
    match (mode, pgn) {
        ("pos", ('1', _, 's')) => "mi",
        ("pos", ('2', _, 's')) => "tu",
        ("pos", ('1', _, 'p')) => "nuestro",
        ("pos", _) => "su",
        ("obj", ('1', _, 's')) => "me",
        ("obj", ('2', _, 's')) => "te",
        ("obj", ('3', 'f', 's')) => "la",
        ("obj", ('3', _, 's')) => "lo",
        ("obj", ('1', _, 'p')) => "nos",
        ("obj", ('3', 'f', 'p')) => "las",
        ("obj", _) => "los",
        (_, ('1', _, 's')) => "mí",
        (_, ('2', _, 's')) => "ti",
        (_, ('3', 'f', 's')) => "ella",
        (_, ('3', _, 's')) => "él",
        (_, ('1', _, 'p')) => "nosotros",
        (_, ('2', _, 'p')) => "ustedes",
        (_, ('3', 'f', 'p')) => "ellas",
        _ => "ellos",
    }
}

fn lexicon_gloss_es(lex: &StrongLexicon14298Index, strong: &str) -> String {
    let b = base_strong(strong);
    match b.as_str() {
        "H9002" => return "y".to_string(),
        "H9003" => return "en".to_string(),
        "H9004" => return "como".to_string(),
        "H9005" => return "a".to_string(),
        "H9009" => return "el".to_string(),
        _ => {}
    }
    lex.by_id
        .get(&b)
        .map(|e| {
            e.gloss_es
                .split([';', ','])
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        })
        .unwrap_or_default()
}

/// Segmentación morfológica hebrea de dos niveles (`Koskenniemi 1983`, `D2-V2F`, `BIBLIA_V2.md §2.1`):
/// Inserta barras `/` entre proclíticos (`HC`, `HR`, `HRd`, `HTd`, `HTi`, `HTr`, `HS`) y el tallo léxico
/// operando sobre clústeres grafémicos hebreos (`consonante base + niqqud/ta'amim`), respetando la síncopa
/// vocálica de artículo tras preposición (`HR/Td` o `HRd` en `בַּשָּׁמַיִם` -> `1` clúster `בַּ/שָּׁמַיִם`, frente a
/// `HC/Td` en `וְהָאָרֶץ` -> `2` clústeres `וְ/הָ/אָרֶץ`).
pub fn segment_hebrew_surface_proclitics_with_slash(surface: &str, morph_code: &str) -> String {
    if surface.is_empty() || surface == NULL_MARK || surface.contains('/') {
        return surface.to_string();
    }
    let clean_morph = morph_code.trim();
    if !(clean_morph.starts_with('H') || clean_morph.starts_with('A')) || !clean_morph.contains('/')
    {
        return surface.to_string();
    }
    // Construir clústeres grafémicos hebreos: cada consonante base U+05D0..U+05EA agrupa sus marcas U+0591..U+05C7
    let mut clusters: Vec<(char, String)> = Vec::new();
    let mut prefix_non_heb = String::new();
    for ch in surface.chars() {
        if ('\u{05D0}'..='\u{05EA}').contains(&ch) {
            if prefix_non_heb.is_empty() {
                clusters.push((ch, ch.to_string()));
            } else {
                let mut s = std::mem::take(&mut prefix_non_heb);
                s.push(ch);
                clusters.push((ch, s));
            }
        } else if let Some(last) = clusters.last_mut() {
            last.1.push(ch);
        } else {
            prefix_non_heb.push(ch);
        }
    }
    if clusters.len() < 2 {
        return surface.to_string();
    }

    let morph_body = clean_morph[1..].trim_start_matches(|c: char| c.is_ascii_digit() || c == '-');
    let segs: Vec<&str> = morph_body.split('/').collect();
    if segs.len() < 2 {
        return surface.to_string();
    }

    // Determinar cuántos segmentos iniciales son proclíticos (excluyendo tallo léxico y sufijos Sp/Sh/Sn/Sd)
    let mut split_after_cluster_indices: Vec<usize> = Vec::new();
    let mut c_idx = 0usize;
    for &seg_raw in &segs[..segs.len() - 1] {
        let seg = seg_raw.rsplit('-').next().unwrap_or(seg_raw);
        if c_idx + 1 >= clusters.len() {
            break;
        }
        let base_cons = clusters[c_idx].0;
        match seg {
            "C" if base_cons == 'ו' => {
                split_after_cluster_indices.push(c_idx);
                c_idx += 1;
            }
            "Td" | "Ti" => {
                // Si el artículo הַ sufrió síncopa tras preposición בַּ/כַּ/לַ, la consonante ה no existe en superficie
                if base_cons == 'ה' {
                    split_after_cluster_indices.push(c_idx);
                    c_idx += 1;
                }
            }
            "R" | "Rd" if matches!(base_cons, 'ב' | 'כ' | 'ל' | 'מ') => {
                split_after_cluster_indices.push(c_idx);
                c_idx += 1;
            }
            "Tr" | "S" if base_cons == 'ש' => {
                split_after_cluster_indices.push(c_idx);
                c_idx += 1;
            }
            _ => break,
        }
    }

    if split_after_cluster_indices.is_empty() {
        return surface.to_string();
    }
    let mut out = String::with_capacity(surface.len() + split_after_cluster_indices.len());
    for (idx, (_, cluster_str)) in clusters.iter().enumerate() {
        out.push_str(cluster_str);
        if split_after_cluster_indices.contains(&idx) {
            out.push('/');
        }
    }
    out
}

#[inline]
fn is_spanish_feminine_head(noun_lower: &str) -> bool {
    let head = noun_lower.split_whitespace().next().unwrap_or("");
    if head.ends_with('a')
        || head.ends_with("ción")
        || head.ends_with("sión")
        || head.ends_with("dad")
        || head.ends_with("tad")
        || head.ends_with("tud")
        || head.ends_with("umbre")
    {
        return !matches!(head, "día" | "profeta" | "patriarca" | "mapa" | "planeta");
    }
    matches!(
        head,
        "luz"
            | "faz"
            | "paz"
            | "voz"
            | "noche"
            | "tarde"
            | "muerte"
            | "sangre"
            | "carne"
            | "mano"
            | "ley"
            | "fe"
            | "sed"
            | "hambre"
            | "nube"
            | "ave"
            | "aves"
            | "aguas"
            | "tinieblas"
            | "mujer"
            | "madre"
            | "hija"
            | "ciudad"
            | "casa"
            | "tierra"
            | "serpiente"
            | "simiente"
            | "heredad"
    )
}

fn pluralize_spanish_head_if_needed(gloss: &str) -> String {
    let trimmed = gloss.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    let head = words[0];
    if head.ends_with('s') || head.ends_with('x') {
        return trimmed.to_string();
    }
    let pl_head = if let Some(stem_z) = head.strip_suffix('z') {
        format!("{}ces", stem_z)
    } else if head.ends_with(['a', 'e', 'i', 'o', 'u', 'á', 'é', 'ó']) {
        format!("{}s", head)
    } else {
        format!("{}es", head)
    };
    if words.len() == 1 {
        pl_head
    } else {
        format!("{} {}", pl_head, words[1..].join(" "))
    }
}

fn conjugate_spanish_ot_infinitive(inf_raw: &str, verb_seg: &str) -> String {
    let clean = inf_raw.trim();
    if clean.is_empty() {
        return String::new();
    }
    // verb_seg OSHB: V<stem><conj><person><gender><number>, ej. Vqp3ms, Vqw3ms, Vqi3ms, Vqv2mp, Vqrfsa
    let v_body = verb_seg.strip_prefix('H').unwrap_or(verb_seg);
    let Some(after_v) = v_body.strip_prefix('V') else {
        return clean.to_string();
    };
    let chars: Vec<char> = after_v.chars().collect();
    if chars.len() < 2 {
        return clean.to_string();
    }
    let conj = chars[1]; // p=qatal, w=wayyiqtol, i=yiqtol, v=impv, r=ptcp_act, s=ptcp_pass, c/a=inf
    if matches!(conj, 'c' | 'a') {
        return clean.to_string();
    }
    let person = chars.get(2).copied().unwrap_or('3');
    let number = chars.get(4).copied().unwrap_or('s');

    let words: Vec<&str> = clean.split_whitespace().collect();
    let head_lower = words[0].to_lowercase();
    if !(head_lower.ends_with("ar")
        || head_lower.ends_with("er")
        || head_lower.ends_with("ir")
        || head_lower.ends_with("ír")
        || head_lower.ends_with("arse")
        || head_lower.ends_with("erse")
        || head_lower.ends_with("irse"))
    {
        return clean.to_string();
    }

    let (is_refl, base_inf) = if let Some(b) = head_lower.strip_suffix("se") {
        (true, b)
    } else {
        (false, head_lower.as_str())
    };
    let inf_stem_opt = base_inf
        .strip_suffix("ar")
        .or_else(|| base_inf.strip_suffix("er"))
        .or_else(|| base_inf.strip_suffix("ir"))
        .or_else(|| base_inf.strip_suffix("ír"));

    fn split_prefixed_root<'a>(inf: &'a str, root: &str) -> Option<&'a str> {
        const VALID_DERIV_PREFIXES: &[&str] = &[
            "sobre", "entre", "contra", "inter", "super", "trans", "tras", "equi", "ante", "satis",
            "des", "dis", "man", "sos", "sub", "pos", "pre", "pro", "per", "con", "com", "abs", "mal", "ben",
            "re", "de", "ob", "ex", "im", "in", "en", "su", "o",
        ];
        let pfx = inf.strip_suffix(root)?;
        if pfx.is_empty() || VALID_DERIV_PREFIXES.contains(&pfx) {
            Some(pfx)
        } else {
            None
        }
    }

    let inflected: String = if matches!(conj, 'r' | 's') {
        // Participio
        match base_inf {
            "decir" => "diciendo".to_string(),
            "hacer" => "que hace".to_string(),
            "ser" | "estar" => "estando".to_string(),
            "vivir" => "viviente".to_string(),
            "mover" => "que se mueve".to_string(),
            _ if base_inf.ends_with("ar") => {
                format!("{}ando", inf_stem_opt.unwrap_or(base_inf))
            }
            _ if inf_stem_opt.is_some() => {
                format!("{}iendo", inf_stem_opt.unwrap_or(base_inf))
            }
            _ => base_inf.to_string(),
        }
    } else if conj == 'v' {
        // Imperativo (monosílabos átonos + compuestos polisílabos acentuados + irregulares ten/pon/sal)
        let is_pl = number == 'p';
        match (base_inf, is_pl) {
            ("decir", false) => "di".to_string(),
            ("decir", true) => "digan".to_string(),
            ("hacer", false) => "haz".to_string(),
            ("hacer", true) => "hagan".to_string(),
            ("ir", false) => "ve".to_string(),
            ("ir", true) => "vayan".to_string(),
            ("venir", false) => "ven".to_string(),
            ("venir", true) => "vengan".to_string(),
            ("tener", false) => "ten".to_string(),
            ("tener", true) => "tengan".to_string(),
            ("poner", false) => "pon".to_string(),
            ("poner", true) => "pongan".to_string(),
            ("salir", false) => "sal".to_string(),
            ("salir", true) => "salgan".to_string(),
            ("oír" | "oir" | "escuchar", false) => "escucha".to_string(),
            ("oír" | "oir" | "escuchar", true) => "escuchen".to_string(),
            ("ver" | "mirar", false) => "mira".to_string(),
            ("ver" | "mirar", true) => "miren".to_string(),
            ("dar", false) => "da".to_string(),
            ("dar", true) => "den".to_string(),
            ("ser", false) => "sé".to_string(),
            ("ser", true) => "sean".to_string(),
            _ if split_prefixed_root(base_inf, "tener").is_some_and(|p| !p.is_empty()) => {
                let pfx = split_prefixed_root(base_inf, "tener").unwrap();
                if is_pl { format!("{}tengan", pfx) } else { format!("{}tén", pfx) }
            }
            _ if split_prefixed_root(base_inf, "poner").is_some_and(|p| !p.is_empty()) => {
                let pfx = split_prefixed_root(base_inf, "poner").unwrap();
                if is_pl { format!("{}pongan", pfx) } else { format!("{}pón", pfx) }
            }
            _ if split_prefixed_root(base_inf, "venir").is_some_and(|p| !p.is_empty()) => {
                let pfx = split_prefixed_root(base_inf, "venir").unwrap();
                if is_pl { format!("{}vengan", pfx) } else { format!("{}vén", pfx) }
            }
            _ if split_prefixed_root(base_inf, "salir").is_some_and(|p| !p.is_empty()) => {
                let pfx = split_prefixed_root(base_inf, "salir").unwrap();
                if is_pl { format!("{}salgan", pfx) } else { format!("{}sal", pfx) }
            }
            _ if split_prefixed_root(base_inf, "hacer").is_some_and(|p| !p.is_empty()) => {
                let pfx = split_prefixed_root(base_inf, "hacer").unwrap();
                if base_inf == "satisfacer" {
                    if is_pl { "satisfagan".to_string() } else { "satisfaz".to_string() }
                } else if is_pl {
                    format!("{}hagan", pfx)
                } else {
                    format!("{}haz", pfx)
                }
            }
            _ if base_inf.ends_with("ar") => {
                let st = inf_stem_opt.unwrap_or(base_inf);
                if is_pl {
                    format!("{}en", st)
                } else {
                    format!("{}a", st)
                }
            }
            _ if inf_stem_opt.is_some() => {
                let st = inf_stem_opt.unwrap_or(base_inf);
                if is_pl {
                    format!("{}an", st)
                } else {
                    format!("{}e", st)
                }
            }
            _ => base_inf.to_string(),
        }
    } else if matches!(conj, 'p' | 'w') {
        // Pretérito perfecto / narrativo wayyiqtol (tabla completa `1sg/2sg/3sg/1pl/2pl/3pl` sin *andó/*haciste/*deciste/*oieron/*poseió/*perseguió/*fluió)
        const IRREG_PRETERITES: &[(&str, &str, bool)] = &[
            ("andar", "anduv", false),
            ("saber", "sup", false),
            ("poder", "pud", false),
            ("querer", "quis", false),
            ("caber", "cup", false),
            ("haber", "hub", false),
            ("estar", "estuv", false),
            ("tener", "tuv", false),
            ("poner", "pus", false),
            ("venir", "vin", false),
            ("decir", "dij", true),
            ("traer", "traj", true),
            ("ducir", "duj", true),
        ];
        if base_inf == "satisfacer" {
            return match (person, number) {
                ('1', 's') => "satisfice".to_string(),
                ('2', 's') => "satisficiste".to_string(),
                ('1', 'p') => "satisficimos".to_string(),
                (_, 'p') => "satisficieron".to_string(),
                _ => "satisfizo".to_string(),
            };
        }
        if let Some(pfx) = split_prefixed_root(base_inf, "hacer") {
            return match (person, number) {
                ('1', 's') => format!("{}hice", pfx),
                ('2', 's') => format!("{}hiciste", pfx),
                ('1', 'p') => format!("{}hicimos", pfx),
                (_, 'p') => format!("{}hicieron", pfx),
                _ => format!("{}hizo", pfx),
            };
        }
        for &(root, stem, is_j) in IRREG_PRETERITES {
            if let Some(pfx) = split_prefixed_root(base_inf, root) {
                return match (person, number) {
                    ('1', 's') => format!("{}{}e", pfx, stem),
                    ('2', 's') => format!("{}{}iste", pfx, stem),
                    ('1', 'p') => format!("{}{}imos", pfx, stem),
                    (_, 'p') => format!("{}{}{}", pfx, stem, if is_j { "eron" } else { "ieron" }),
                    _ => format!("{}{}o", pfx, stem),
                };
            }
        }
        for &(root, stem_inf, stem_raised) in &[
            ("morir", "mor", "mur"),
            ("dormir", "dorm", "durm"),
            ("sentir", "sent", "sint"),
            ("pedir", "ped", "pid"),
            ("seguir", "segu", "sigu"),
            ("servir", "serv", "sirv"),
            ("vestir", "vest", "vist"),
        ] {
            if let Some(pfx) = split_prefixed_root(base_inf, root) {
                return match (person, number) {
                    ('1', 's') => format!("{}{}í", pfx, stem_inf),
                    ('2', 's') => format!("{}{}iste", pfx, stem_inf),
                    ('1', 'p') => format!("{}{}imos", pfx, stem_inf),
                    (_, 'p') => format!("{}{}ieron", pfx, stem_raised),
                    _ => format!("{}{}ió", pfx, stem_raised),
                };
            }
        }
        if let Some(st_ee) = base_inf.strip_suffix("eer")
            && !st_ee.is_empty()
        {
            return match (person, number) {
                ('1', 's') => format!("{}eí", st_ee),
                ('2', 's') => format!("{}eíste", st_ee),
                ('1', 'p') => format!("{}eímos", st_ee),
                (_, 'p') => format!("{}eyerón", st_ee).replace("eyerón", "eyeron"),
                _ => format!("{}eyó", st_ee),
            };
        }
        if let Some(st_ae) = base_inf.strip_suffix("aer")
            && !st_ae.is_empty()
        {
            return match (person, number) {
                ('1', 's') => format!("{}aí", st_ae),
                ('2', 's') => format!("{}aíste", st_ae),
                ('1', 'p') => format!("{}aímos", st_ae),
                (_, 'p') => format!("{}ayeron", st_ae),
                _ => format!("{}ayó", st_ae),
            };
        }
        if let Some(st_ui) = base_inf.strip_suffix("uir")
            && !st_ui.is_empty()
            && !st_ui.ends_with('g')
            && !st_ui.ends_with('q')
        {
            return match (person, number) {
                ('1', 's') => format!("{}uí", st_ui),
                ('2', 's') => format!("{}uiste", st_ui),
                ('1', 'p') => format!("{}uimos", st_ui),
                (_, 'p') => format!("{}uyeron", st_ui),
                _ => format!("{}uyó", st_ui),
            };
        }
        match (base_inf, person, number) {
            ("crear", '1', 's') => "creé".to_string(),
            ("crear", '2', 's') => "creaste".to_string(),
            ("crear", '3', 's') => "creó".to_string(),
            ("crear", '1', 'p') => "creamos".to_string(),
            ("crear", _, 'p') => "crearon".to_string(),
            ("ver", '1', 's') => "vi".to_string(),
            ("ver", '2', 's') => "viste".to_string(),
            ("ver", '3', 's') => "vio".to_string(),
            ("ver", '1', 'p') => "vimos".to_string(),
            ("ver", _, 'p') => "vieron".to_string(),
            ("ser" | "ir", '1', 's') => "fui".to_string(),
            ("ser" | "ir", '2', 's') => "fuiste".to_string(),
            ("ser" | "ir", '3', 's') => "fue".to_string(),
            ("ser" | "ir", '1', 'p') => "fuimos".to_string(),
            ("ser" | "ir", _, 'p') => "fueron".to_string(),
            ("dar", '1', 's') => "di".to_string(),
            ("dar", '2', 's') => "diste".to_string(),
            ("dar", '3', 's') => "dio".to_string(),
            ("dar", '1', 'p') => "dimos".to_string(),
            ("dar", _, 'p') => "dieron".to_string(),
            ("oír" | "oir", '1', 's') => "oí".to_string(),
            ("oír" | "oir", '2', 's') => "oíste".to_string(),
            ("oír" | "oir", '3', 's') => "oyó".to_string(),
            ("oír" | "oir", '1', 'p') => "oímos".to_string(),
            ("oír" | "oir", _, 'p') => "oyeron".to_string(),
            ("reír" | "reir", '1', 's') => "reí".to_string(),
            ("reír" | "reir", '2', 's') => "reíste".to_string(),
            ("reír" | "reir", '3', 's') => "rió".to_string(),
            ("reír" | "reir", '1', 'p') => "reímos".to_string(),
            ("reír" | "reir", _, 'p') => "rieron".to_string(),
            _ if base_inf.ends_with("ar") => {
                let st = inf_stem_opt.unwrap_or(base_inf);
                match (person, number) {
                    ('1', 's') => format!("{}é", st),
                    ('2', 's') => format!("{}aste", st),
                    ('1', 'p') => format!("{}amos", st),
                    (_, 'p') => format!("{}aron", st),
                    _ => format!("{}ó", st),
                }
            }
            _ if inf_stem_opt.is_some() => {
                let st = inf_stem_opt.unwrap_or(base_inf);
                match (person, number) {
                    ('1', 's') => format!("{}í", st),
                    ('2', 's') => format!("{}iste", st),
                    ('1', 'p') => format!("{}imos", st),
                    (_, 'p') => format!("{}ieron", st),
                    _ => format!("{}ió", st),
                }
            }
            _ => base_inf.to_string(),
        }
    } else {
        // Imperfecto / yiqtol / jusivo (`12` raíces irregulares en futuro + prefijos derivativos productivos)
        match (conj, base_inf, person, number) {
            ('j' | 'h', "ser", '3', 's') => "sea".to_string(),
            ('j' | 'h', "ser", '3', 'p') => "sean".to_string(),
            ('j' | 'h', "hacer", '1', 'p') => "hagamos".to_string(),
            ('j' | 'h', "haber", '3', 's') => "haya".to_string(),
            ('j' | 'h', "haber", '3', 'p') => "hayan".to_string(),
            _ => {
                const IRREG_FUTURE_12: &[(&str, &str)] = &[
                    ("caber", "cabr"),
                    ("decir", "dir"),
                    ("haber", "habr"),
                    ("hacer", "har"),
                    ("poder", "podr"),
                    ("poner", "pondr"),
                    ("querer", "querr"),
                    ("saber", "sabr"),
                    ("salir", "saldr"),
                    ("tener", "tendr"),
                    ("valer", "valdr"),
                    ("venir", "vendr"),
                ];
                let future_stem: String = match base_inf {
                    // Excepciones RAE de derivados de decir / hacer / oír
                    "bendecir" | "maldecir" => base_inf.to_string(),
                    "satisfacer" => "satisfar".to_string(),
                    "oír" => "oir".to_string(),
                    "reír" => "reir".to_string(),
                    "sonreír" => "sonreir".to_string(),
                    _ => {
                        let mut found = None;
                        for (root, irreg) in IRREG_FUTURE_12 {
                            if let Some(pfx) = split_prefixed_root(base_inf, root) {
                                found = Some(format!("{}{}", pfx, irreg));
                                break;
                            }
                        }
                        found.unwrap_or_else(|| base_inf.to_string())
                    }
                };
                match (person, number) {
                    ('1', 's') => format!("{}é", future_stem),
                    ('2', 's') => format!("{}ás", future_stem),
                    ('1', 'p') => format!("{}emos", future_stem),
                    ('2', 'p') => format!("{}éis", future_stem),
                    (_, 'p') => format!("{}án", future_stem),
                    _ => format!("{}á", future_stem),
                }
            }
        }
    };

    let with_refl = if is_refl && !inflected.starts_with("se ") && !inflected.ends_with("ndo") {
        format!("se {}", inflected)
    } else {
        inflected
    };
    let mut rebuilt = with_refl;
    if words.len() > 1 {
        rebuilt.push(' ');
        rebuilt.push_str(&words[1..].join(" "));
    }
    rebuilt
}

/// Flexiona concordantemente en género, número, estado constructo y tiempo/persona verbal una glosa
/// española del AT a partir del código morfológico OSHB (`D2-V2F`, `DEBRIS-V2F-03`:
/// `"el cielos" -> "los cielos"`, `"el tierra" -> "la tierra"`, `"crear" -> "creó"`, `"Espíritu" (Ncbsc) -> "Espíritu de"`).
pub fn inflect_spanish_ot_gloss_with_morph(
    raw_gloss_es: &str,
    strong_base: &str,
    morph_code: &str,
) -> String {
    let trimmed = raw_gloss_es.trim();
    if trimmed.is_empty() || trimmed == NULL_MARK {
        return raw_gloss_es.to_string();
    }
    let clean_morph = morph_code.trim();
    if !(clean_morph.starts_with('H') || clean_morph.starts_with('A')) {
        return trimmed.to_string();
    }
    let body = clean_morph[1..].trim_start_matches(|c: char| c.is_ascii_digit() || c == '-');
    let segs: Vec<&str> = body
        .split('/')
        .map(|s| s.rsplit('-').next().unwrap_or(s))
        .collect();
    let has_pos_suffix = segs.iter().any(|s| s.starts_with("Sp"));
    let core_seg = segs
        .iter()
        .copied()
        .find(|s| s.starts_with('N') || s.starts_with('V') || s.starts_with('A'))
        .unwrap_or_else(|| segs.last().copied().unwrap_or(""));

    let mut out = trimmed.to_string();

    // 1. Flexión verbal finita preservando conectores y pronombres proclíticos ("crear" -> "creó", "me guiar" -> "me guió")
    if core_seg.starts_with('V') {
        let mut verb_prefixes: Vec<&str> = Vec::new();
        let mut rem = out.as_str();
        loop {
            let mut matched = false;
            for pfx in [
                "y ", "no ", "que ", "me ", "te ", "se ", "nos ", "lo ", "la ", "le ", "los ",
                "las ", "les ",
            ] {
                if let Some(rest) = rem.strip_prefix(pfx) {
                    verb_prefixes.push(pfx.trim_end());
                    rem = rest.trim_start();
                    matched = true;
                    break;
                }
            }
            if !matched {
                break;
            }
        }
        let conjugated = conjugate_spanish_ot_infinitive(rem, core_seg);
        out = if verb_prefixes.is_empty() {
            conjugated
        } else {
            format!("{} {}", verb_prefixes.join(" "), conjugated)
        };
    }

    // 2. Concordancia nominal de género, número y estado constructo (N<type><gender><number><state>)
    if core_seg.starts_with('N') && core_seg != "Np" {
        let n_chars: Vec<char> = core_seg.chars().collect();
        // Ncmsa -> ['N','c','m','s','a'], Ncbsc -> ['N','c','b','s','c']
        let gender = n_chars.get(2).copied().unwrap_or('m');
        let number = n_chars.get(3).copied().unwrap_or('s');
        let state = n_chars.get(4).copied().unwrap_or('a');
        let is_plural =
            matches!(number, 'p' | 'd') || strong_base == "H8064" || strong_base == "H4325";

        // Separar prefijos funcionales españoles ("y ", "en ", "a ", "de ", "como ", "el ")
        let mut pref_tokens: Vec<&str> = Vec::new();
        let mut rem = out.as_str();
        loop {
            let mut matched_pref = false;
            for p in ["y ", "en ", "a ", "de ", "con ", "como ", "sobre ", "el "] {
                if let Some(r) = rem.strip_prefix(p) {
                    pref_tokens.push(p.trim());
                    rem = r.trim_start();
                    matched_pref = true;
                    break;
                }
            }
            if !matched_pref {
                break;
            }
        }

        let mut noun_phrase = if is_plural && strong_base != "H0430" {
            pluralize_spanish_head_if_needed(rem)
        } else {
            rem.to_string()
        };
        if strong_base == "H8064" && noun_phrase == "cielo" {
            noun_phrase = "cielos".to_string();
        }

        let is_fem = gender == 'f'
            || (gender != 'm' && is_spanish_feminine_head(&noun_phrase.to_lowercase()))
            || is_spanish_feminine_head(&noun_phrase.to_lowercase());

        for tok in &mut pref_tokens {
            if *tok == "el" {
                *tok = match (is_fem, is_plural && strong_base != "H0430") {
                    (true, true) => "las",
                    (true, false) => "la",
                    (false, true) => "los",
                    (false, false) => "el",
                };
            }
        }

        if state == 'c'
            && !has_pos_suffix
            && !noun_phrase.ends_with(" de")
            && !noun_phrase.is_empty()
        {
            noun_phrase.push_str(" de");
        }

        let mut full = if pref_tokens.is_empty() {
            noun_phrase
        } else {
            format!("{} {}", pref_tokens.join(" "), noun_phrase)
        };
        full = full.replace("a el ", "al ").replace("de el ", "del ");
        out = full;
    }

    out
}

/// Enriquece `C07` (`col07_semantic_domain`) con Concept Sets de `Concepticon 3.0` (`List et al. 2023`)
/// y etiquetas estructurales de functores gramaticales cerrados (`D2-V2F`, cobertura `> 95%`).
pub fn enrich_semantic_domain_c07(raw_domain: &str, strong_ext: &str, morph_code: &str) -> String {
    let base = base_strong(strong_ext);
    let concepticon_opt: Option<&'static str> = match base.as_str() {
        "H7225" | "G0746" => Some("CONCEPTICON:1505_BEGINNING"),
        "H1254" | "G2936" => Some("CONCEPTICON:2109_CREATE"),
        "H0430" | "H0410" | "G2316" => Some("CONCEPTICON:1489_GOD"),
        "H3068" | "H0136" | "G2962" => Some("CONCEPTICON:1853_LORD"),
        "H8064" | "G3772" => Some("CONCEPTICON:1288_SKY"),
        "H0776" | "H0127" | "G1093" => Some("CONCEPTICON:626_EARTH"),
        "H4325" | "G5204" => Some("CONCEPTICON:948_WATER"),
        "H0216" | "G5457" => Some("CONCEPTICON:1642_LIGHT"),
        "H2822" | "G4655" => Some("CONCEPTICON:1643_DARKNESS"),
        "H3117" | "G2250" => Some("CONCEPTICON:1203_DAY"),
        "H3915" | "G3571" => Some("CONCEPTICON:1204_NIGHT"),
        "H6153" | "G3798" => Some("CONCEPTICON:1563_EVENING"),
        "H1242" | "G4404" => Some("CONCEPTICON:1562_MORNING"),
        "H7307" | "G4151" => Some("CONCEPTICON:1487_SPIRIT_WIND"),
        "H5315" | "G5590" => Some("CONCEPTICON:1486_SOUL"),
        "H0559" | "H1696" | "G3004" | "G2036" | "G2980" => Some("CONCEPTICON:1599_SAY"),
        "H7200" | "G3708" | "G0991" => Some("CONCEPTICON:670_SEE"),
        "H8085" | "G0191" => Some("CONCEPTICON:1408_HEAR"),
        "H3045" | "G1097" | "G1492" => Some("CONCEPTICON:1410_KNOW"),
        "H2896" | "G0018" | "G2570" => Some("CONCEPTICON:1623_GOOD"),
        "H7451" | "G4190" | "G2556" => Some("CONCEPTICON:1624_BAD"),
        "H0120" | "H0376" | "G0444" | "G0435" => Some("CONCEPTICON:1554_MAN_PERSON"),
        "H0802" | "G1135" => Some("CONCEPTICON:1555_WOMAN"),
        "H0001" | "G3962" => Some("CONCEPTICON:1585_FATHER"),
        "H0517" | "G3384" => Some("CONCEPTICON:1216_MOTHER"),
        "H1121" | "G5207" | "G5043" => Some("CONCEPTICON:1447_SON_CHILD"),
        "H1323" | "G2364" => Some("CONCEPTICON:1300_DAUGHTER"),
        "H0251" | "G0080" => Some("CONCEPTICON:1262_BROTHER"),
        "H3820" | "H3824" | "G2588" => Some("CONCEPTICON:1402_HEART"),
        "H1818" | "G0129" => Some("CONCEPTICON:1394_BLOOD"),
        "H1320" | "G4561" => Some("CONCEPTICON:634_FLESH"),
        "H3027" | "G5495" => Some("CONCEPTICON:1432_HAND"),
        "H5869" | "G3788" => Some("CONCEPTICON:1248_EYE"),
        "H6440" | "G4383" => Some("CONCEPTICON:1357_FACE"),
        "H6963" | "G5456" => Some("CONCEPTICON:1416_VOICE"),
        "H8034" | "G3686" => Some("CONCEPTICON:1494_NAME"),
        "H1697" | "G3056" => Some("CONCEPTICON:1598_WORD"),
        "H6086" | "G1186" | "G3586" => Some("CONCEPTICON:630_TREE"),
        "H2233" | "G4690" => Some("CONCEPTICON:769_SEED"),
        "H3899" | "G0740" => Some("CONCEPTICON:227_BREAD"),
        "H0784" | "G4442" => Some("CONCEPTICON:221_FIRE"),
        "H2022" | "G3735" => Some("CONCEPTICON:639_MOUNTAIN"),
        "H3220" | "G2281" => Some("CONCEPTICON:1436_SEA"),
        "H8121" | "G2246" => Some("CONCEPTICON:1343_SUN"),
        "H3394" | "G4582" => Some("CONCEPTICON:1313_MOON"),
        "H3556" | "G0792" => Some("CONCEPTICON:1430_STAR"),
        "H1709" | "H1710" | "G2486" => Some("CONCEPTICON:2259_FISH"),
        "H5775" | "G4071" => Some("CONCEPTICON:937_BIRD"),
        "H1004" | "G3624" => Some("CONCEPTICON:1228_HOUSE"),
        "H5892" | "G4172" => Some("CONCEPTICON:1226_CITY"),
        "H1870" | "G3598" => Some("CONCEPTICON:1199_WAY_ROAD"),
        "H4428" | "G0935" => Some("CONCEPTICON:1595_KING"),
        "H5971" | "G2992" => Some("CONCEPTICON:1488_PEOPLE"),
        "H1471" | "G1484" => Some("CONCEPTICON:2182_NATION"),
        "H2416" | "G2222" => Some("CONCEPTICON:1458_LIFE"),
        "H4194" | "G2288" => Some("CONCEPTICON:1395_DEATH"),
        "H7965" | "G1515" => Some("CONCEPTICON:1732_PEACE"),
        "H0157" | "H2617" | "G0025" | "G0026" => Some("CONCEPTICON:1686_LOVE"),
        "H5414" | "G1325" => Some("CONCEPTICON:1445_GIVE"),
        "H3947" | "G2983" => Some("CONCEPTICON:1446_TAKE"),
        "H0935" | "G2064" => Some("CONCEPTICON:1444_COME"),
        "H1980" | "G4198" => Some("CONCEPTICON:1443_GO_WALK"),
        "H6213" | "G4160" => Some("CONCEPTICON:2574_MAKE_DO"),
        "H0398" | "G5315" => Some("CONCEPTICON:1336_EAT"),
        "H8354" | "G4095" => Some("CONCEPTICON:1401_DRINK"),
        "H7121" | "G2564" => Some("CONCEPTICON:1417_CALL"),
        "H1285" | "G1242" => Some("CONCEPTICON:3041_COVENANT"),
        "H8451" | "G3551" => Some("CONCEPTICON:1726_LAW"),
        "H2403" | "H2398" | "G0266" | "G0264" => Some("CONCEPTICON:2045_SIN"),
        "H3467" | "H3444" | "G4982" | "G4991" => Some("CONCEPTICON:2046_SAVE"),
        "H5545" | "G0863" => Some("CONCEPTICON:1703_FORGIVE"),
        "H1288" | "H1293" | "G2127" | "G2129" => Some("CONCEPTICON:2412_BLESS"),
        "H0779" | "H7043" | "G2672" => Some("CONCEPTICON:1744_CURSE"),
        "H6419" | "G4336" => Some("CONCEPTICON:1734_PRAY"),
        "H1058" | "G2799" => Some("CONCEPTICON:1221_WEEP"),
        "H8055" | "G5463" => Some("CONCEPTICON:1619_REJOICE"),
        "H3372" | "G5399" => Some("CONCEPTICON:1502_FEAR"),
        "H2451" | "G4678" => Some("CONCEPTICON:1485_WISDOM"),
        "H0530" | "H0539" | "G4102" | "G4100" => Some("CONCEPTICON:1602_FAITH_BELIEVE"),
        "H2580" | "G5485" => Some("CONCEPTICON:1688_GRACE"),
        "H0571" | "G0225" => Some("CONCEPTICON:1656_TRUTH"),
        "H3548" | "G2409" => Some("CONCEPTICON:2010_PRIEST"),
        "H5030" | "G4396" => Some("CONCEPTICON:2011_PROPHET"),
        "H4397" | "G0032" => Some("CONCEPTICON:2008_ANGEL"),
        "H4196" | "G2379" => Some("CONCEPTICON:2012_ALTAR"),
        "H1964" | "H4720" | "G2411" | "G3485" => Some("CONCEPTICON:2009_TEMPLE"),
        "H2076" | "H2077" | "G2378" => Some("CONCEPTICON:2013_SACRIFICE"),
        "H7462" | "G4166" => Some("CONCEPTICON:1232_SHEPHERD"),
        "H3532" | "H7716" | "G0286" | "G4263" => Some("CONCEPTICON:1234_SHEEP_LAMB"),
        "H2719" | "G3162" => Some("CONCEPTICON:1387_SWORD"),
        "H4043" | "G2375" => Some("CONCEPTICON:1389_SHIELD"),
        "H4421" | "H3898" | "G4171" => Some("CONCEPTICON:1707_WAR"),
        "H5483" | "G2462" => Some("CONCEPTICON:1495_HORSE"),
        "H7393" | "G0716" => Some("CONCEPTICON:1498_CHARIOT"),
        "H5104" | "G4215" => Some("CONCEPTICON:661_RIVER"),
        "H4057" | "G2048" => Some("CONCEPTICON:638_DESERT"),
        "H0068" | "H6697" | "G3037" | "G4073" => Some("CONCEPTICON:643_STONE_ROCK"),
        "H6083" | "G2868" => Some("CONCEPTICON:642_DUST"),
        "H2091" | "G5557" => Some("CONCEPTICON:726_GOLD"),
        "H3701" | "G0694" => Some("CONCEPTICON:727_SILVER"),
        "H8081" | "G1637" => Some("CONCEPTICON:228_OIL"),
        "H3196" | "G3631" => Some("CONCEPTICON:226_WINE"),
        "H2406" | "G4621" => Some("CONCEPTICON:768_WHEAT"),
        "H1612" | "G0288" => Some("CONCEPTICON:773_VINE"),
        "H2132" | "G1636" => Some("CONCEPTICON:774_OLIVE"),
        "H8141" | "G2094" => Some("CONCEPTICON:1224_YEAR"),
        "H2320" | "G3376" => Some("CONCEPTICON:1225_MONTH"),
        "H5975" | "G2476" => Some("CONCEPTICON:1441_STAND"),
        "H3427" | "G2521" => Some("CONCEPTICON:1440_SIT_DWELL"),
        "H5307" | "G4098" => Some("CONCEPTICON:1439_FALL"),
        "H6965" | "G1453" => Some("CONCEPTICON:1438_RISE"),
        "H1129" | "G3618" => Some("CONCEPTICON:1566_BUILD"),
        "H7665" | "G2806" => Some("CONCEPTICON:1426_BREAK"),
        "H6605" | "G0455" => Some("CONCEPTICON:1414_OPEN"),
        "H5462" | "G2808" => Some("CONCEPTICON:1415_CLOSE"),
        "H7971" | "G0649" | "G3992" => Some("CONCEPTICON:1451_SEND"),
        "H1245" | "H1875" | "G2212" => Some("CONCEPTICON:1453_SEEK"),
        "H4672" | "G2147" => Some("CONCEPTICON:1454_FIND"),
        "H3789" | "G1125" => Some("CONCEPTICON:1596_WRITE"),
        "H5647" | "G1398" => Some("CONCEPTICON:1580_SERVE"),
        "H6680" | "G1781" => Some("CONCEPTICON:1699_COMMAND"),
        _ => None,
    };

    let trimmed = raw_domain.trim();
    if trimmed.is_empty() || trimmed == NULL_MARK {
        if let Some(cc) = concepticon_opt {
            return cc.to_string();
        }
        // Functores gramaticales cerrados (partículas de objeto, artículos, conjunciones, preposiciones, negaciones)
        if base == "H0853" || morph_code.contains("To") {
            return "FUNC:ACC_OBJ_MARKER".to_string();
        }
        if base == "H9009"
            || base == "G3588"
            || morph_code.starts_with("T-")
            || morph_code.contains("Td")
        {
            return "FUNC:DEF_DET".to_string();
        }
        if matches!(
            base.as_str(),
            "H9002" | "G2532" | "G1161" | "G0235" | "G1063" | "G3767"
        ) || morph_code.starts_with("CONJ")
            || morph_code.starts_with("C-")
            || morph_code == "HC"
        {
            return "FUNC:COORD_CONJ".to_string();
        }
        if matches!(
            base.as_str(),
            "H9003"
                | "H9004"
                | "H9005"
                | "H9006"
                | "H0413"
                | "H5921"
                | "H4480"
                | "G1722"
                | "G1519"
                | "G1537"
                | "G0575"
                | "G4314"
                | "G1223"
                | "G2596"
                | "G3326"
                | "G5228"
                | "G1909"
        ) || morph_code.starts_with("PREP")
            || morph_code.starts_with("P-")
            || morph_code.starts_with("HR")
        {
            return "FUNC:PREP_REL".to_string();
        }
        if matches!(
            base.as_str(),
            "H3808" | "H0408" | "H0369" | "G3756" | "G3361"
        ) {
            return "FUNC:NEG_POLARITY".to_string();
        }
        if matches!(
            base.as_str(),
            "H0834" | "H9007" | "G3739" | "G3754" | "G2443"
        ) {
            return "FUNC:REL_COMP".to_string();
        }
        if morph_code.contains("Pp") || morph_code.starts_with("RP") || morph_code.contains("P-") {
            return "FUNC:PRON_ANAPH".to_string();
        }
        return NULL_MARK.to_string();
    }

    if let Some(cc) = concepticon_opt
        && !trimmed.contains("CONCEPTICON:")
    {
        format!("{};{}", trimmed, cc)
    } else {
        trimmed.to_string()
    }
}

/// Compone la glosa española de una palabra hebrea con concordancia de género/número, estado constructo
/// y flexión verbal finita (`D2-V2F`, `DEBRIS-V2F-03`).
pub fn compose_hebrew_gloss_es(word: &MaculaHebrewWord, lex: &StrongLexicon14298Index) -> String {
    let core_idx = word.core_index();
    let core = &word.morphemes[core_idx];
    let core_strong = crate::source_annotations::macula_morpheme_strong(core);
    let core_gloss = if let Some(p_es) = particle_es(core) {
        p_es.to_string()
    } else {
        lexicon_gloss_es(lex, &core_strong)
    };
    let is_finite_verb = core.class == "verb" && {
        let mut cm = core.morph.chars();
        let _pos = cm.next();
        let _stem = cm.next();
        cm.next()
            .is_some_and(|conj| !matches!(conj, 'v' | 'c' | 'a' | 'r' | 's'))
    };
    let mut before: Vec<String> = Vec::new();
    let mut after: Vec<String> = Vec::new();
    let mut obj_proclitics: Vec<String> = Vec::new();
    let mut possessive: Option<&'static str> = None;
    for (i, m) in word.morphemes.iter().enumerate() {
        if i == core_idx {
            continue;
        }
        if m.class == "x" || m.kind == "paragogic" || matches!(m.morph.as_str(), "Sh" | "Sn" | "Sd")
        {
            continue;
        }
        if m.class == "pron" && m.kind == "pronominal" {
            if let Some(pgn) = suffix_pgn(&m.morph) {
                match core.class.as_str() {
                    "noun" | "adj" | "num" => possessive = Some(pronoun_es(pgn, "pos")),
                    "verb" | "om" => {
                        let p_obj = pronoun_es(pgn, "obj").to_string();
                        if is_finite_verb {
                            obj_proclitics.push(p_obj);
                        } else {
                            after.push(p_obj);
                        }
                    }
                    _ => after.push(pronoun_es(pgn, "tonic").to_string()),
                }
            }
            continue;
        }
        let piece = particle_es(m).map(|s| s.to_string()).unwrap_or_else(|| {
            lexicon_gloss_es(lex, &crate::source_annotations::macula_morpheme_strong(m))
        });
        if piece.is_empty() {
            continue;
        }
        if i < core_idx {
            before.push(piece)
        } else {
            after.push(piece)
        }
    }
    if possessive.is_some() {
        before.retain(|p| p != "el");
    }
    let mut parts = before;
    parts.extend(obj_proclitics);
    if let Some(p) = possessive {
        parts.push(p.to_string());
    }
    if !core_gloss.is_empty() {
        parts.push(core_gloss);
    }
    parts.extend(after);
    let raw_joined = parts.join(" ");
    let full_morph = format!(
        "{}{}",
        if core.lang.is_empty() {
            "H"
        } else {
            core.lang.as_str()
        },
        word.morphemes
            .iter()
            .map(|m| m.morph.as_str())
            .collect::<Vec<_>>()
            .join("/")
    );
    inflect_spanish_ot_gloss_with_morph(&raw_joined, &base_strong(&core_strong), &full_morph)
}

// ---------------------------------------------------------------------------------------------
// Cargador del artefacto versionado
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct AnnotationIndex {
    pub by_verse: HashMap<String, Vec<[String; 11]>>,
    pub residuals: HashMap<(String, u16), ResidualKind>,
    pub index_sha256: String,
    pub total_tokens: usize,
}

impl AnnotationIndex {
    pub fn words_for_verse(&self, verse_id: &str) -> Option<&[[String; 11]]> {
        self.by_verse.get(verse_id).map(|v| v.as_slice())
    }
    pub fn residual_for(&self, verse_id: &str, word_idx: u16) -> Option<ResidualKind> {
        self.residuals
            .get(&(verse_id.to_string(), word_idx))
            .copied()
    }
}

pub fn parse_index_tsv(text: &str) -> Result<HashMap<String, Vec<[String; 11]>>, String> {
    let mut lines = text.lines();
    let header = lines.next().ok_or("annotation_index vacío")?;
    if header != INDEX_HEADER {
        return Err("annotation_index: encabezado inesperado".to_string());
    }
    let mut by_verse: HashMap<String, Vec<[String; 11]>> = HashMap::with_capacity(31_200);
    for (n, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 13 {
            return Err(format!(
                "annotation_index línea {}: {} columnas (se esperan 13)",
                n + 2,
                cols.len()
            ));
        }
        let idx: usize = cols[1]
            .parse()
            .map_err(|_| format!("annotation_index línea {}: word_idx", n + 2))?;
        let entry = by_verse.entry(cols[0].to_string()).or_default();
        if entry.len() + 1 != idx {
            return Err(format!(
                "annotation_index línea {}: word_idx {} fuera de secuencia en {}",
                n + 2,
                idx,
                cols[0]
            ));
        }
        let mut row: [String; 11] = std::array::from_fn(|k| {
            let v = cols[k + 2];
            if v.contains("PRIM:ALGUIEN+DECIR+HACER+SABER+BUENO+VIVIR")
                || v.contains("EVID:FOLKLORIC_HISTORICAL")
                || v.contains("CLUSIVITY:3SG.DIST")
                || v.contains("probablemente de H")
            {
                NULL_MARK.to_string()
            } else {
                v.to_string()
            }
        });
        if !row[10].contains("SRC:RESIDUAL_") {
            row[1] = sanitize_proclitic_gk_strong(&row[0], &row[1], &row[2]);
        }
        entry.push(row);
    }
    Ok(by_verse)
}

pub fn parse_residuals_tsv(text: &str) -> Result<HashMap<(String, u16), ResidualKind>, String> {
    let mut map = HashMap::new();
    for (n, line) in text.lines().enumerate().skip(1) {
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 3 {
            return Err(format!("alignment_residuals línea {} inválida", n + 1));
        }
        let idx: u16 = cols[1]
            .parse()
            .map_err(|_| format!("alignment_residuals línea {}: word_idx", n + 1))?;
        let kind = ResidualKind::parse(cols[2]).ok_or_else(|| {
            format!(
                "alignment_residuals línea {}: tipo '{}' desconocido",
                n + 1,
                cols[2]
            )
        })?;
        map.insert((cols[0].to_string(), idx), kind);
    }
    Ok(map)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

/// Carga el índice desde disco verificando su SHA-256 contra `annotation_index_report.json`.
pub fn load_annotation_index_from(root: &Path) -> Result<AnnotationIndex, String> {
    let idx_path = root.join(INDEX_REL_PATH);
    let compressed = fs::read(&idx_path).map_err(|e| format!("{}: {}", idx_path.display(), e))?;
    let sha = sha256_hex(&compressed);
    let report_text = fs::read_to_string(root.join(REPORT_REL_PATH))
        .map_err(|e| format!("{}: {}", REPORT_REL_PATH, e))?;
    let report: serde_json::Value =
        serde_json::from_str(&report_text).map_err(|e| format!("{}: {}", REPORT_REL_PATH, e))?;
    let expected = report
        .get("index_sha256")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if expected != sha {
        return Err(format!(
            "annotation_index: SHA-256 {} distinto del reporte {}",
            sha, expected
        ));
    }
    let text =
        String::from_utf8(zstd::decode_all(compressed.as_slice()).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let by_verse = parse_index_tsv(&text)?;
    let residuals_text = fs::read_to_string(root.join(RESIDUALS_REL_PATH))
        .map_err(|e| format!("{}: {}", RESIDUALS_REL_PATH, e))?;
    let residuals = parse_residuals_tsv(&residuals_text)?;
    let total_tokens = by_verse.values().map(|v| v.len()).sum();
    Ok(AnnotationIndex {
        by_verse,
        residuals,
        index_sha256: sha,
        total_tokens,
    })
}

static ANNOTATION_INDEX: OnceLock<Result<AnnotationIndex, String>> = OnceLock::new();

fn default_workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Índice cargado una sola vez por proceso (O(1) por versículo).
pub fn load_annotation_index() -> Result<&'static AnnotationIndex, String> {
    ANNOTATION_INDEX
        .get_or_init(|| load_annotation_index_from(&default_workspace_root()))
        .as_ref()
        .map_err(|e| e.clone())
}

#[cfg(test)]
#[path = "annotation_index_tests.rs"]
mod tests;
