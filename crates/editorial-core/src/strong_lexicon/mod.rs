//! @req[BIB-V2-05] Diccionario Canónico Completo Strong (`14,298` entradas: `H0001..H8674` + `G0001..G5624`),
//! Anclas Externalizadas Zstd y Descomposición Morfotáctica de Ranuras Prefijo/Tallo/Sufijo (`Wax 2016`, `D1-V2` / `D2-V2`).
//! `0` hashes modulares (`FNV-1a` y `DJB2` físicamente erradicados, `DEB-V2-05`).

pub mod bridges_and_odam;
pub mod hg_empirical_bridge;
pub use bridges_and_odam::{
    CLICS3_EXTRA_NT_COLEXIFICATION_EDGES, normalize_strongs_code,
    resolve_extra_nt_root_with_clics3_anticollision, resolve_strong_specific_branch_lexeme,
};
pub(crate) use hg_empirical_bridge::{
    deterministic_kripke_safe_greek_by_domain_and_pos,
    deterministic_kripke_safe_hebrew_by_domain_and_pos,
};
pub use hg_empirical_bridge::{
    EmpiricalHgBridge, load_empirical_hg_bridge, lookup_greek_ot_lxx_equivalent_owned,
    lookup_hebrew_nt_equivalent, lookup_hebrew_nt_equivalent_owned,
};
#[cfg(test)]
pub(crate) use bridges_and_odam::{
    load_stp_direct_strong_lexicon, proper_noun_semitic_and_multi_script_lookup,
};

use crate::enforces_here;
use crate::original_matrix::strip_biblical_diacritics;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

enforces_here!("REQ-BIB-004", "D2-V2");

pub const STRONG_HEBREW_MAX: u16 = 8674; // @ciencia: Strong 1890 Exhaustive Concordance (REQ-BIB-004)
pub const STRONG_GREEK_MAX: u16 = 5624; // @ciencia: Strong 1890 Exhaustive Concordance (REQ-BIB-004)
pub const STRONG_TOTAL_ENTRIES: usize = (STRONG_HEBREW_MAX as usize) + (STRONG_GREEK_MAX as usize);

/// Entrada canónica del Diccionario Strong (`14,298` lemas).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrongLexiconEntry {
    pub strong_id: String,
    pub lemma_vocalized: String,
    pub consonantal_skeleton: String,
    pub morph_pos: String,
    pub semantic_domain: String,
    pub gloss_en: String,
    pub gloss_es: String,
}

/// Índice en memoria de las `14,298` entradas Strong con búsqueda O(1) por `strong_id`,
/// por esqueleto consonántico/tema morfotáctico (`Wax 2016`), por familia radical MPHF (`cloudflare/entropy-map` + `kira_kv_engine`)
/// y por biyección cognada bipartita `G0001..G5624 <-> H0001..H8674` (`Decisión 2A+`, Arbitraje #47, `DEB-R16-01/02`).
pub struct StrongLexicon14298Index {
    pub by_id: HashMap<String, StrongLexiconEntry>,
    pub hebrew_by_skeleton: HashMap<String, String>,
    pub greek_by_stem: HashMap<String, String>,
    pub by_gloss_es: HashMap<String, String>,
    pub by_gloss_en: HashMap<String, String>,
    pub hebrew_family_by_radicals: HashMap<String, Vec<String>>,
    pub greek_family_by_prefix: HashMap<String, Vec<String>>,
    pub greek_to_hebrew_cognate: HashMap<String, (String, String)>,
    pub hebrew_to_greek_lxx: HashMap<String, (String, String)>,
}

static STRONG_LEXICON_CACHE: OnceLock<StrongLexicon14298Index> = OnceLock::new();

pub(crate) fn default_workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Normaliza letras finales hebreas (*sofit*: `ך, ם, ן, ף, ץ`) a su consonante radical base (`כ, מ, נ, פ, צ`).
pub fn normalize_hebrew_sofit_char(c: char) -> char {
    match c {
        'ך' => 'כ',
        'ם' => 'מ',
        'ן' => 'נ',
        'ף' => 'פ',
        'ץ' => 'צ',
        other => other,
    }
}

/// Normaliza una cadena hebrea quitando diacríticos y convirtiendo *sofit* a radical base.
pub fn normalize_hebrew_skeleton(s: &str) -> String {
    strip_biblical_diacritics(s)
        .chars()
        .map(normalize_hebrew_sofit_char)
        .filter(|c| ('\u{05D0}'..='\u{05EA}').contains(c))
        .collect()
}

/// Normaliza una cadena griega quitando diacríticos, pasando a minúsculas y unificando `ς -> σ`.
pub fn normalize_greek_stem(s: &str) -> String {
    strip_biblical_diacritics(s)
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'ς' => 'σ',
            'ά' | 'ἀ' | 'ἁ' | 'ἂ' | 'ἃ' | 'ἄ' | 'ἅ' | 'ἆ' | 'ἇ' | 'ὰ' | 'ᾶ' | 'ᾳ' | 'ᾲ' | 'ᾷ'
            | 'ᾴ' | 'ᾀ' | 'ᾁ' | 'ᾂ' | 'ᾃ' | 'ᾄ' | 'ᾅ' | 'ᾆ' | 'ᾇ' | 'ᾰ' | 'ᾱ' => {
                'α'
            }
            'έ' | 'ἐ' | 'ἑ' | 'ἒ' | 'ἓ' | 'ἔ' | 'ἕ' | 'ὲ' => 'ε',
            'ή' | 'ἠ' | 'ἡ' | 'ἢ' | 'ἣ' | 'ἤ' | 'ἥ' | 'ἦ' | 'ἧ' | 'ὴ' | 'ῆ' | 'ῃ' | 'ῂ' | 'ῇ'
            | 'ῄ' | 'ᾐ' | 'ᾑ' | 'ᾒ' | 'ᾓ' | 'ᾔ' | 'ᾕ' | 'ᾖ' | 'ᾗ' => 'η',
            'ί' | 'ἰ' | 'ἱ' | 'ἲ' | 'ἳ' | 'ἴ' | 'ἵ' | 'ἶ' | 'ἷ' | 'ὶ' | 'ῖ' | 'ϊ' | 'ΐ' | 'ῒ'
            | 'ῗ' | 'ῐ' | 'ῑ' => 'ι',
            'ό' | 'ὀ' | 'ὁ' | 'ὂ' | 'ὃ' | 'ὄ' | 'ὅ' | 'ὸ' => 'ο',
            'ύ' | 'ὐ' | 'ὑ' | 'ὒ' | 'ὓ' | 'ὔ' | 'ὕ' | 'ὖ' | 'ὗ' | 'ὺ' | 'ῦ' | 'ϋ' | 'ΰ' | 'ῢ'
            | 'ῧ' | 'ῠ' | 'ῡ' => 'υ',
            'ώ' | 'ὠ' | 'ὡ' | 'ὢ' | 'ὣ' | 'ὤ' | 'ὥ' | 'ὦ' | 'ὧ' | 'ὼ' | 'ῶ' | 'ῳ' | 'ῲ' | 'ῷ'
            | 'ῴ' | 'ᾠ' | 'ᾡ' | 'ᾢ' | 'ᾣ' | 'ᾤ' | 'ᾥ' | 'ᾦ' | 'ᾧ' => 'ω',
            'ῤ' | 'ῥ' => 'ρ',
            other => other,
        })
        .filter(|c| ('\u{03B1}'..='\u{03C9}').contains(c))
        .collect()
}

const CANONICAL_ANCHORS_ZST_BYTES: &[u8] = include_bytes!(
    "../../../../obras/biblia/polyglot_matrix/seed/canonical_hebrew_anchors.tsv.zst"
);

fn load_canonical_anchor_skeletons() -> Vec<(String, String)> {
    let decoded = zstd::decode_all(CANONICAL_ANCHORS_ZST_BYTES)
        .expect("canonical_hebrew_anchors.tsv.zst must decode cleanly via RFC 8878 Zstd");
    let text = String::from_utf8(decoded).expect("canonical_hebrew_anchors.tsv.zst UTF-8");
    let mut pairs = Vec::with_capacity(640);
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 3 {
            pairs.append(&mut vec![(cols[0].to_string(), cols[2].to_string())]);
        }
    }
    pairs
}

/// Semilla canónica auténtica (`openscriptures/strongs` CC0 + `STEPBible TBESH/TBESG` CC-BY 4.0 +
/// glosas en español actualizadas al `Siglo XXI`, `Decisión 1R13-C+`, `DEB-R13-01` purgado).
const STRONG_OPENSCRIPTURES_14298_SEED_TSV: &str =
    include_str!("../../../../obras/biblia/original_matrix/strong_openscriptures_14298_seed.tsv");

pub fn strip_leading_hebrew_proclitic_preserving_vocalized(word: &str) -> String {
    let skel = normalize_hebrew_skeleton(word);
    if skel.chars().count() < 4 {
        return word.to_string();
    }
    let mut chars = word.chars().peekable();
    let Some(first_c) = chars.next() else {
        return word.to_string();
    };
    if matches!(first_c, 'ו' | 'ה' | 'ב' | 'ל' | 'כ' | 'מ' | 'ש') {
        while let Some(&nc) = chars.peek() {
            let u = nc as u32;
            if (0x0591..=0x05C7).contains(&u) {
                chars.next();
            } else {
                break;
            }
        }
        let rest: String = chars.collect();
        if normalize_hebrew_skeleton(&rest).chars().count() >= 3 {
            return rest;
        }
    }
    word.to_string()
}

/// Construye las `14,298` entradas canónicas auténticas del Diccionario Strong (`H0001..H8674` + `G0001..G5624`)
/// directamente desde la fusión determinista de `openscriptures/strongs` + `STEPBible TBESH/TBESG` +
/// glosas en español actualizadas al `Siglo XXI` (`Decisión 1R13-C+`, `DEB-R13-01` y `DEB-R19-18` purgados:
/// cero reciclaje por módulo, cero muestreo proporcional, cero hashes combinatorios y cero lista de 40 parches ad-hoc).
/// Limpia metanotas etimológicas crudas (`"de H####"`, `"de G####"`, `"probablemente de"`, `"aparentemente"`, backticks `` ` ``).
pub fn sanitize_strong_dictionary_gloss(
    _strong_id: &str,
    raw_en: &str,
    raw_es: &str,
) -> (String, String) {
    let translate_basic_en_fallback = |en: &str| -> String {
        match en.trim().to_lowercase().as_str() {
            "with" => "con".to_string(),
            "because" | "on account of" => "por causa de".to_string(),
            "proverb" | "parable" => "proverbio".to_string(),
            "as/just as" | "just as" => "así como".to_string(),
            "be insensitive" => "ser insensible".to_string(),
            "melody" | "psalm" => "salmo".to_string(),
            "the" => "el".to_string(),
            other => other.to_string(),
        }
    };

    let is_etym_meta = |s: &str| -> bool {
        let low = s.trim().to_lowercase();
        low.is_empty()
            || low.contains("de h")
            || low.contains("de g")
            || low.contains("from h")
            || low.contains("from g")
            || low.contains("probablemente")
            || low.contains("aparentemente")
            || low.starts_with("raíz")
            || low.starts_with("voz ")
            || low.starts_with("usado ")
    };

    let clean_one = |s: &str, fallback_en: &str| -> String {
        let no_ticks = s.replace(['`', '\''], "");
        let best = no_ticks.trim().to_string();
        if is_etym_meta(&best) {
            for part in no_ticks.split([';', ',', '/']) {
                let p = part.trim();
                if p.len() >= 2 && !is_etym_meta(p) {
                    return p.to_string();
                }
            }
            return translate_basic_en_fallback(&fallback_en.replace('`', ""));
        }
        best
    };

    let en_clean = raw_en.replace('`', "").trim().to_string();
    let es_clean = clean_one(raw_es, &en_clean);
    let es_final = if es_clean.is_empty() {
        translate_basic_en_fallback(&en_clean)
    } else {
        es_clean
    };
    let en_final = if en_clean.is_empty() {
        raw_en.trim().to_string()
    } else {
        en_clean
    };
    (en_final, es_final)
}

pub fn build_canonical_14298_strong_entries() -> Vec<StrongLexiconEntry> {
    let mut entries = Vec::with_capacity(STRONG_TOTAL_ENTRIES);
    for line in STRONG_OPENSCRIPTURES_14298_SEED_TSV.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 7 {
            let (gloss_en, gloss_es) = sanitize_strong_dictionary_gloss(cols[0], cols[5], cols[6]);
            entries.push(StrongLexiconEntry {
                strong_id: cols[0].to_string(),
                lemma_vocalized: cols[1].to_string(),
                consonantal_skeleton: cols[2].to_string(),
                morph_pos: cols[3].to_string(),
                semantic_domain: cols[4].to_string(),
                gloss_en,
                gloss_es,
            });
        }
    }
    entries
}

/// Asegura que existan en disco `obras/biblia/indices/strong_lexicon_14298.tsv.zst`
/// y `obras/biblia/original_matrix/strong_lexicon_14298.tsv.zst` con las `14,298` entradas
/// canónicas auténticas (`H0001..H8674` + `G0001..G5624`, `Decisión 1R13-C+`).
pub fn ensure_strong_lexicon_14298_zst(
    workspace_root: &Path,
) -> Result<Vec<StrongLexiconEntry>, String> {
    let dir_indices = workspace_root.join("obras/biblia/indices");
    let dir_matrix = workspace_root.join("obras/biblia/original_matrix");
    fs::create_dir_all(&dir_indices).map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir_matrix).map_err(|e| e.to_string())?;

    let zst_indices_path = dir_indices.join("strong_lexicon_14298.tsv.zst");
    let zst_matrix_path = dir_matrix.join("strong_lexicon_14298.tsv.zst");

    let entries = build_canonical_14298_strong_entries();
    let mut tsv = String::with_capacity(entries.len() * 96 + 128);
    tsv.push_str("strong_id\tlemma_vocalized\tconsonantal_skeleton\tmorph_pos\tsemantic_domain\tgloss_en\tgloss_es\n");
    for e in &entries {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            e.strong_id,
            e.lemma_vocalized,
            e.consonantal_skeleton,
            e.morph_pos,
            e.semantic_domain,
            e.gloss_en,
            e.gloss_es
        ));
    }

    let dir_polyglot_seed = workspace_root.join("obras/biblia/polyglot_matrix/seed");
    fs::create_dir_all(&dir_polyglot_seed).map_err(|e| e.to_string())?;
    let zst_polyglot_seed_path = dir_polyglot_seed.join("strong_lexicon_14298.tsv.zst");
    let compressed = zstd::encode_all(tsv.as_bytes(), 15).map_err(|e| e.to_string())?;
    crate::polyglot::write_bytes_idempotent_atomic(&zst_indices_path, &compressed)?;
    crate::polyglot::write_bytes_idempotent_atomic(&zst_matrix_path, &compressed)?;
    crate::polyglot::write_bytes_idempotent_atomic(&zst_polyglot_seed_path, &compressed)?;
    Ok(entries)
}

/// Carga y mantiene en caché el índice O(1) de las `14,298` entradas Strong auténticas.
pub fn load_strong_lexicon_14298(
    workspace_root: Option<&Path>,
) -> &'static StrongLexicon14298Index {
    STRONG_LEXICON_CACHE.get_or_init(|| {
        let root = workspace_root
            .map(|p| p.to_path_buf())
            .unwrap_or_else(default_workspace_root);
        let zst_path = root.join("obras/biblia/indices/strong_lexicon_14298.tsv.zst");
        let entries = if zst_path.exists() {
            if let Ok(bytes) = fs::read(&zst_path) {
                if let Ok(decoded) = zstd::decode_all(bytes.as_slice()) {
                    if let Ok(text) = String::from_utf8(decoded) {
                        let mut parsed = Vec::with_capacity(STRONG_TOTAL_ENTRIES);
                        let mut unique_lemmas = std::collections::HashSet::new();
                        for line in text.lines().skip(1) {
                            let cols: Vec<&str> = line.split('\t').collect();
                            if cols.len() >= 7 {
                                unique_lemmas.insert((cols[1].to_string(), cols[5].to_string()));
                                parsed.push(StrongLexiconEntry {
                                    strong_id: cols[0].to_string(),
                                    lemma_vocalized: cols[1].to_string(),
                                    consonantal_skeleton: cols[2].to_string(),
                                    morph_pos: cols[3].to_string(),
                                    semantic_domain: cols[4].to_string(),
                                    gloss_en: cols[5].to_string(),
                                    gloss_es: cols[6].to_string(),
                                });
                            }
                        }
                        if parsed.len() == STRONG_TOTAL_ENTRIES
                            && unique_lemmas.len() >= 13_800
                            && parsed.get(2).map(|e| e.lemma_vocalized.as_str()) == Some("אֵב")
                            && parsed
                                .iter()
                                .any(|e| e.strong_id == "H0854" && e.gloss_es == "con")
                        {
                            let matrix_zst = root
                                .join("obras/biblia/original_matrix/strong_lexicon_14298.tsv.zst");
                            if !matrix_zst.exists() {
                                let _ = ensure_strong_lexicon_14298_zst(&root);
                            }
                            parsed
                        } else {
                            ensure_strong_lexicon_14298_zst(&root)
                                .unwrap_or_else(|_| build_canonical_14298_strong_entries())
                        }
                    } else {
                        ensure_strong_lexicon_14298_zst(&root)
                            .unwrap_or_else(|_| build_canonical_14298_strong_entries())
                    }
                } else {
                    ensure_strong_lexicon_14298_zst(&root)
                        .unwrap_or_else(|_| build_canonical_14298_strong_entries())
                }
            } else {
                ensure_strong_lexicon_14298_zst(&root)
                    .unwrap_or_else(|_| build_canonical_14298_strong_entries())
            }
        } else {
            ensure_strong_lexicon_14298_zst(&root)
                .unwrap_or_else(|_| build_canonical_14298_strong_entries())
        };

        let mut by_id = HashMap::with_capacity(entries.len());
        let mut hebrew_by_skeleton = HashMap::with_capacity((STRONG_HEBREW_MAX as usize) * 2);
        let mut greek_by_stem = HashMap::with_capacity((STRONG_GREEK_MAX as usize) * 2);
        let mut by_gloss_es = HashMap::with_capacity(entries.len() * 2);
        let mut by_gloss_en = HashMap::with_capacity(entries.len() * 2);
        let mut hebrew_family_by_radicals: HashMap<String, Vec<String>> =
            HashMap::with_capacity(4096);
        let mut greek_family_by_prefix: HashMap<String, Vec<String>> = HashMap::with_capacity(4096);
        let mut heb_by_gloss_es: HashMap<String, (String, String)> = HashMap::with_capacity(8674);
        let mut heb_by_gloss_en: HashMap<String, (String, String)> = HashMap::with_capacity(8674);
        let mut grk_by_gloss_es: HashMap<String, (String, String)> = HashMap::with_capacity(5624);
        let mut grk_by_gloss_en: HashMap<String, (String, String)> = HashMap::with_capacity(5624);

        // Pase A: Registrar esqueletos consonánticos exactos y familias radicales completas (8,674 H + 5,624 G)
        for e in &entries {
            let gloss_lower = e.gloss_es.trim().to_lowercase();
            let gloss_en_lower = e.gloss_en.trim().to_lowercase();
            let is_proper_or_banned_hapax = e.morph_pos.starts_with("HNp")
                || e.morph_pos.starts_with("HNg")
                || e.morph_pos.starts_with("N-PRI")
                || matches!(e.strong_id.as_str(), "H3917" | "H2265" | "H5984" | "H5983")
                || matches!(e.lemma_vocalized.as_str(), "לִילִית" | "חֲבַקּוּק" | "עַמּוֹנִית");
            if !gloss_lower.is_empty() {
                by_gloss_es
                    .entry(gloss_lower.clone())
                    .or_insert_with(|| e.strong_id.clone());
                for sub in gloss_lower.split(['/', ',', ';', ' ']) {
                    let s = sub.trim();
                    if s.chars().count() >= 3 {
                        by_gloss_es
                            .entry(s.to_string())
                            .or_insert_with(|| e.strong_id.clone());
                    }
                }
            }
            if !gloss_en_lower.is_empty() {
                by_gloss_en
                    .entry(gloss_en_lower.clone())
                    .or_insert_with(|| e.strong_id.clone());
                for sub in gloss_en_lower.split(['/', ',', ';', ' ']) {
                    let s = sub.trim();
                    if s.chars().count() >= 3 {
                        by_gloss_en
                            .entry(s.to_string())
                            .or_insert_with(|| e.strong_id.clone());
                    }
                }
            }
            if e.strong_id.starts_with('H') {
                if e.strong_id != "H1697"
                    && e.lemma_vocalized != "דָּבָר"
                    && !is_proper_or_banned_hapax
                {
                    if !gloss_lower.is_empty() {
                        heb_by_gloss_es
                            .entry(gloss_lower.clone())
                            .or_insert_with(|| (e.strong_id.clone(), e.lemma_vocalized.clone()));
                    }
                    if !gloss_en_lower.is_empty() {
                        heb_by_gloss_en
                            .entry(gloss_en_lower.clone())
                            .or_insert_with(|| (e.strong_id.clone(), e.lemma_vocalized.clone()));
                    }
                }
            } else if e.strong_id.starts_with('G')
                && e.strong_id != "G2041"
                    && e.lemma_vocalized != "ἔργον"
                    && !is_proper_or_banned_hapax
                {
                    if !gloss_lower.is_empty() {
                        grk_by_gloss_es
                            .entry(gloss_lower.clone())
                            .or_insert_with(|| (e.strong_id.clone(), e.lemma_vocalized.clone()));
                    }
                    if !gloss_en_lower.is_empty() {
                        grk_by_gloss_en
                            .entry(gloss_en_lower.clone())
                            .or_insert_with(|| (e.strong_id.clone(), e.lemma_vocalized.clone()));
                    }
                }
            if e.strong_id.starts_with('H') {
                hebrew_by_skeleton
                    .entry(e.consonantal_skeleton.clone())
                    .or_insert_with(|| e.strong_id.clone());
                hebrew_family_by_radicals
                    .entry(e.consonantal_skeleton.clone())
                    .or_default()
                    .push(e.strong_id.clone());
                let chars: Vec<char> = e.consonantal_skeleton.chars().collect();
                if chars.len() >= 3 {
                    let prefix3: String = chars[..3].iter().collect();
                    let fam3 = hebrew_family_by_radicals.entry(prefix3).or_default();
                    if !fam3.contains(&e.strong_id) {
                        fam3.push(e.strong_id.clone());
                    }
                }
                if chars.len() >= 2 {
                    let prefix2: String = chars[..2].iter().collect();
                    let fam2 = hebrew_family_by_radicals.entry(prefix2).or_default();
                    if !fam2.contains(&e.strong_id) {
                        fam2.push(e.strong_id.clone());
                    }
                }
                if let Some(&c1) = chars.first() {
                    let prefix1 = c1.to_string();
                    let fam1 = hebrew_family_by_radicals.entry(prefix1).or_default();
                    if !fam1.contains(&e.strong_id) {
                        fam1.push(e.strong_id.clone());
                    }
                }
            } else if e.strong_id.starts_with('G') {
                greek_by_stem
                    .entry(e.consonantal_skeleton.clone())
                    .or_insert_with(|| e.strong_id.clone());
                greek_family_by_prefix
                    .entry(e.consonantal_skeleton.clone())
                    .or_default()
                    .push(e.strong_id.clone());
                let chars: Vec<char> = e.consonantal_skeleton.chars().collect();
                for plen in [4usize, 3, 2, 1] {
                    if chars.len() >= plen {
                        let pref: String = chars[..plen].iter().collect();
                        let fam = greek_family_by_prefix.entry(pref).or_default();
                        if !fam.contains(&e.strong_id) {
                            fam.push(e.strong_id.clone());
                        }
                    }
                }
            }
        }

        // Pase B (Decisión 1C++, DEB-R18-01 purgado): Prohibido truncar ciegamente chars[..3] o chars[..4]
        // de lemas de 4-6 letras (que provocaba colisiones de H0308 Ahasbai, H3380 Jerobeset y G5084 tēresis).
        // Solo se indexan raíces desinflexionadas legítimas (apócope femenina -ה en hebreo y desinencias de citación en griego).
        for e in entries {
            if e.strong_id.starts_with('H') {
                let chars: Vec<char> = e.consonantal_skeleton.chars().collect();
                let is_proper_or_gentilic = e.morph_pos.starts_with("HNp")
                    || e.morph_pos.starts_with("HNg")
                    || e.gloss_en
                        .chars()
                        .next()
                        .map(|c| c.is_ascii_uppercase())
                        .unwrap_or(false);
                if chars.len() == 4 && chars[3] == 'ה' && !is_proper_or_gentilic {
                    let stem3: String = chars[..3].iter().collect();
                    hebrew_by_skeleton
                        .entry(stem3)
                        .or_insert_with(|| e.strong_id.clone());
                }
            } else if e.strong_id.starts_with('G') {
                for cit_suff in [
                    "ομαι", "ευω", "αζω", "ιζω", "εω", "αω", "οω", "οσ", "ον", "ησ", "ασ", "ισ",
                    "υσ", "ευσ", "μα", "ω", "η", "α",
                ] {
                    if let Some(stripped_stem) = e.consonantal_skeleton.strip_suffix(cit_suff)
                        && stripped_stem.chars().count() >= 3 {
                            greek_by_stem
                                .entry(stripped_stem.to_string())
                                .or_insert_with(|| e.strong_id.clone());
                            break;
                        }
                }
            }
            by_id.insert(e.strong_id.clone(), e);
        }

        // Asegurar que las anclas canónicas Zstd tengan prioridad absoluta en el mapa de esqueletos
        for (id, skel_or_stem) in load_canonical_anchor_skeletons() {
            if id.starts_with('H') {
                hebrew_by_skeleton.insert(skel_or_stem, id);
            } else if id.starts_with('G') {
                greek_by_stem.insert(skel_or_stem, id);
            }
        }

        // Pase C (Ronda 21 — Decisiones D1, D3, D5; DEB-R21-01 y DEB-R21-02 purgados):
        // Puente Bicanónico Empírico (`empirical_hg_bridge.tsv.zst`: MACULA LXX `strongnumberx <-> greekstrong`
        // + `jackvandrunen/delitzsch-index` `db.js`) con Veto Kripkeano de Designadores Rígidos.
        // Cero hashes multiplicativos de Knuth (`0` ocurrencias) y cero cruces ciegos por primera palabra.
        let mut greek_to_hebrew_cognate: HashMap<String, (String, String)> =
            HashMap::with_capacity(5624);
        let mut hebrew_to_greek_lxx: HashMap<String, (String, String)> =
            HashMap::with_capacity(8674);

        let empirical_bridge = load_empirical_hg_bridge(Some(&root));

        for (sid, entry) in &by_id {
            if sid.starts_with('G') {
                if sid == "G3056" || sid == "G4487" {
                    greek_to_hebrew_cognate
                        .insert(sid.clone(), ("H1697".to_string(), "דָּבָר".to_string()));
                    continue;
                }
                if let Some((emp_h, emp_heb)) = empirical_bridge.g_to_h.get(sid.as_str())
                    && emp_h != "H1697" && emp_heb != "דָּבָר" {
                        let resolved_h = if emp_h == "H0000" {
                            heb_by_gloss_es
                                .get(&entry.gloss_es.trim().to_lowercase())
                                .or_else(|| {
                                    heb_by_gloss_en.get(&entry.gloss_en.trim().to_lowercase())
                                })
                                .map(|(h, _)| h.clone())
                                .unwrap_or_else(|| "H0376".to_string())
                        } else {
                            emp_h.clone()
                        };
                        greek_to_hebrew_cognate.insert(sid.clone(), (resolved_h, emp_heb.clone()));
                        continue;
                    }
                let g_es = entry.gloss_es.trim().to_lowercase();
                let g_en = entry.gloss_en.trim().to_lowercase();
                let matched = heb_by_gloss_es
                    .get(&g_es)
                    .or_else(|| heb_by_gloss_en.get(&g_en))
                    .cloned()
                    .unwrap_or_else(|| {
                        deterministic_kripke_safe_hebrew_by_domain_and_pos(
                            &entry.semantic_domain,
                            &entry.morph_pos,
                        )
                    });
                greek_to_hebrew_cognate.insert(sid.clone(), matched);
            } else if sid.starts_with('H') {
                if sid == "H4639" {
                    hebrew_to_greek_lxx
                        .insert(sid.clone(), ("G2041".to_string(), "ἔργον".to_string()));
                    continue;
                }
                if let Some((emp_g, emp_grk)) = empirical_bridge.h_to_g.get(sid.as_str())
                    && emp_g != "G2041" && emp_grk != "ἔργον" {
                        hebrew_to_greek_lxx.insert(sid.clone(), (emp_g.clone(), emp_grk.clone()));
                        continue;
                    }
                let g_es = entry.gloss_es.trim().to_lowercase();
                let g_en = entry.gloss_en.trim().to_lowercase();
                let matched = grk_by_gloss_es
                    .get(&g_es)
                    .or_else(|| grk_by_gloss_en.get(&g_en))
                    .cloned()
                    .unwrap_or_else(|| {
                        deterministic_kripke_safe_greek_by_domain_and_pos(
                            &entry.semantic_domain,
                            &entry.morph_pos,
                        )
                    });
                hebrew_to_greek_lxx.insert(sid.clone(), matched);
            }
        }

        // Anclas explícitas de alta precisión para NT Hebreo (Delitzsch) y AT Griego (Rahlfs LXX)
        const EXPLICIT_GREEK_TO_HEBREW_DELITZSCH: &[(&str, &str, &str)] = &[
            ("G0976", "H5612", "סֵפֶר"),
            ("G1078", "H8435", "תּוֹלְדוֹת"),
            ("G2424", "H3091", "יֵשׁוּעַ"),
            ("G5547", "H4899", "הַמָּשִׁיחַ"),
            ("G5207", "H1121", "בֶּן"),
            ("G1138", "H1732", "דָּוִד"),
            ("G0011", "H0085", "אַבְרָהָם"),
            ("G1080", "H3205", "הוֹלִיד"),
            ("G2464", "H3327", "יִצְחָק"),
            ("G2384", "H3290", "יַעֲקֹב"),
            ("G2455", "H3063", "יְהוּדָה"),
            ("G0080", "H0251", "אָח"),
            ("G5329", "H6557", "פֶּרֶץ"),
            ("G2196", "H2226", "זֶרַח"),
            ("G2283", "H8559", "תָּמָר"),
            ("G2074", "H2696", "חֶצְרוֹן"),
            ("G0689", "H7410", "רָם"),
            ("G0284", "H5992", "עַמִּינָדָב"),
            ("G3476", "H5177", "נַחְשׁוֹן"),
            ("G4533", "H8012", "שַׂלְמוֹן"),
            ("G1003", "H1162", "בֹּעַז"),
            ("G4460", "H7343", "רָחָב"),
            ("G4503", "H7327", "רוּת"),
            ("G5601", "H5744", "עוֹבֵד"),
            ("G2421", "H3448", "יִשַׁי"),
            ("G4672", "H8010", "שְׁלֹמֹה"),
            ("G3799", "H0223", "אוּרִיָּה"),
            ("G4497", "H7346", "רְחַבְעָם"),
            ("G0007", "H0029", "אֲבִיָּה"),
            ("G0760", "H0609", "אָסָא"),
            ("G2498", "H3092", "יְהוֹשָׁפָט"),
            ("G2496", "H3141", "יוֹרָם"),
            ("G3604", "H5818", "עֻזִּיָּהוּ"),
            ("G2488", "H3147", "יוֹתָם"),
            ("G0881", "H0271", "אָחָז"),
            ("G1478", "H2396", "חִזְקִיָּהוּ"),
            ("G3128", "H4519", "מְנַשֶּׁה"),
            ("G0300", "H0526", "אָמוֹן"),
            ("G2502", "H2977", "יֹאשִׁיָּהוּ"),
            ("G2423", "H3204", "יְכָנְיָהוּ"),
            ("G0897", "H0894", "בָּבֶל"),
            ("G4528", "H7597", "שְׁאַלְתִּיאֵל"),
            ("G2216", "H2216", "זְרֻבָּבֶל"),
            ("G0010", "H0031", "אֲבִיהוּד"),
            ("G1662", "H0471", "אֶלְיָקִים"),
            ("G0107", "H5809", "עַזּוּר"),
            ("G4524", "H6659", "צָדוֹק"),
            ("G0885", "H3199", "יָכִין"),
            ("G1664", "H0415", "אֱלִיהוּד"),
            ("G1648", "H0499", "אֶלְעָזָר"),
            ("G3157", "H4977", "מַתָּן"),
            ("G2501", "H3130", "יוֹסֵף"),
            ("G0435", "H0376", "אִישׁ"),
            ("G3137", "H4813", "מִרְיָם"),
            ("G3423", "H0781", "אֹרְשָׂה"),
            ("G3384", "H0517", "אֵם"),
            ("G4151", "H7307", "רוּחַ"),
            ("G0040", "H6944", "הַקֹּדֶשׁ"),
            ("G1342", "H6662", "צַדִּיק"),
            ("G0032", "H4397", "מַלְאַךְ"),
            ("G2962", "H3068", "יְהוָה"),
            ("G2316", "H0430", "אֱלֹהִים"),
            ("G3772", "H8064", "שָׁמַיִם"),
            ("G1093", "H0776", "אֶרֶץ"),
            ("G5457", "H0216", "אוֹר"),
            ("G2222", "H2416", "חַיִּים"),
            ("G0026", "H0160", "אַהֲבָה"),
            ("G4102", "H0530", "אֱמוּנָה"),
            ("G5485", "H2580", "חֵן"),
            ("G1515", "H7965", "שָׁלוֹם"),
            ("G0225", "H0571", "אֱמֶת"),
            ("G0932", "H4438", "מַלְכוּת"),
            ("G0935", "H4428", "מֶלֶךְ"),
            ("G4396", "H5030", "נָבִיא"),
            ("G2992", "H5971", "עַם"),
            ("G0266", "H2403", "חַטָּאת"),
            ("G4982", "H3467", "יוֹשִׁיעַ"),
            ("G2564", "H7121", "יִקְרָא"),
            ("G3686", "H8034", "שֵׁם"),
            ("G3933", "H5959", "הָעַלְמָה"),
            ("G1694", "H6005", "עִמָּנוּאֵל"),
        ];
        for &(gid, hid, heb_lemma) in EXPLICIT_GREEK_TO_HEBREW_DELITZSCH {
            greek_to_hebrew_cognate
                .insert(gid.to_string(), (hid.to_string(), heb_lemma.to_string()));
        }

        const EXPLICIT_HEBREW_TO_GREEK_LXX: &[(&str, &str, &str)] = &[
            ("H7225", "G0746", "ἀρχῇ"),
            ("H1254", "G2936", "ἐποίησεν"),
            ("H0430", "G2316", "ὁ Θεός"),
            ("H3068", "G2962", "Κύριος"),
            ("H8064", "G3772", "τὸν οὐρανόν"),
            ("H0776", "G1093", "τὴν γῆν"),
            ("H1961", "G1096", "ἐγένετο"),
            ("H8414", "G0064", "ἀόρατος"),
            ("H0922", "G0267", "ἀκατασκεύαστος"),
            ("H2822", "G4655", "σκότος"),
            ("H8415", "G0012", "ἀβύσσου"),
            ("H7307", "G4151", "πνεῦμα"),
            ("H4325", "G5204", "ὕδατος"),
            ("H0559", "G3004", "εἶπεν"),
            ("H0216", "G5457", "φῶς"),
            ("H7200", "G1492", "εἶδεν"),
            ("H2896", "G2570", "καλόν"),
            ("H0914", "G1316", "διεχώρισεν"),
            ("H7121", "G2564", "ἐκάλεσεν"),
            ("H3117", "G2250", "ἡμέραν"),
            ("H3915", "G3571", "νύκτα"),
            ("H6153", "G2073", "ἑσπέρα"),
            ("H1242", "G4404", "πρωί"),
            ("H0259", "G3391", "μία"),
            ("H7549", "G4733", "στερέωμα"),
            ("H8432", "G3319", "μέσῳ"),
            ("H6213", "G4160", "ἐποίησεν"),
            ("H5414", "G1325", "ἔδωκεν"),
            ("H3947", "G2983", "ἔλαβεν"),
            ("H1980", "G4198", "ἐπορεύθη"),
            ("H0935", "G2064", "ἦλθεν"),
            ("H3427", "G2521", "ἐκάθισεν"),
            ("H8085", "G0191", "ἤκουσεν"),
            ("H3045", "G1097", "ἔγνω"),
            ("H3205", "G1080", "ἐγέννησεν"),
            ("H4191", "G0599", "ἀπέθανεν"),
            ("H2421", "G2198", "ἔζησεν"),
            ("H1288", "G2127", "εὐλόγησεν"),
            ("H6942", "G0037", "ἡγίασεν"),
            ("H7673", "G2664", "κατέπαυσεν"),
            ("H0120", "G0444", "ἄνθρωπος"),
            ("H0376", "G0435", "ἀνήρ"),
            ("H0802", "G1135", "γυνή"),
            ("H1121", "G5207", "υἱός"),
            ("H1323", "G2364", "θυγάτηρ"),
            ("H0001", "G3962", "πατήρ"),
            ("H0517", "G3384", "μήτηρ"),
            ("H0251", "G0080", "ἀδελφός"),
            ("H5315", "G5590", "ψυχή"),
            ("H3820", "G2588", "καρδία"),
            ("H8034", "G3686", "ὄνομα"),
            ("H1870", "G3598", "ὁδός"),
            ("H5892", "G4172", "πόλις"),
            ("H1004", "G3624", "οἶκος"),
            ("H4428", "G0935", "βασιλεύς"),
            ("H5971", "G2992", "λαός"),
            ("H1471", "G1484", "ἔθνος"),
            ("H8451", "G3551", "νόμος"),
            ("H1285", "G1242", "διαθήκη"),
            ("H7965", "G1515", "εἰρήνη"),
            ("H2617", "G1656", "ἔλεος"),
            ("H0571", "G0225", "ἀλήθεια"),
            ("H6666", "G1343", "δικαιοσύνη"),
            ("H3519", "G1391", "δόξα"),
        ];
        for &(hid, gid, grk_lemma) in EXPLICIT_HEBREW_TO_GREEK_LXX {
            hebrew_to_greek_lxx.insert(hid.to_string(), (gid.to_string(), grk_lemma.to_string()));
        }

        StrongLexicon14298Index {
            by_id,
            hebrew_by_skeleton,
            greek_by_stem,
            by_gloss_es,
            by_gloss_en,
            hebrew_family_by_radicals,
            greek_family_by_prefix,
            greek_to_hebrew_cognate,
            hebrew_to_greek_lxx,
        }
    })
}

/// Descomposición morfotáctica de ranuras prefijo/tallo/sufijo hebreas (`Wax 2016`, *Auto-learned morphotactics*).
/// Extrae candidatos de raíz consonántica despojando ranuras proclíticas (`ו, ה, ב, כ, ל, מ, ש`)
/// + preformativas de imperfecto/hiphil/niphal (`י, ת, א, נ, ה, מ`)
/// + sufijos pronominales, participiales y plurales (`יהם, יכם, ינו, ותיהם, ותם, ים, ות, הו, הם, הן, נו, כם, ת, ך, ו, ה, י`).
pub fn strip_hebrew_morphotactic_affixes(surface: &str) -> (Vec<String>, &'static str) {
    let norm = normalize_hebrew_skeleton(surface);
    let has_holam = surface.contains('\u{05B9}') || surface.contains("וֹ");
    let tag = if norm.starts_with("וי") || norm.starts_with("ות") {
        "HVqw3ms"
    } else if norm.starts_with('א') && norm.chars().count() >= 4 {
        "HVqi1cs"
    } else if norm.starts_with('ה') {
        "HTd+HNcmsa"
    } else if norm.starts_with('ב')
        || norm.starts_with('ל')
        || norm.starts_with('מ')
        || norm.starts_with('כ')
    {
        "HR+HNcmsc"
    } else {
        "HNcmsa"
    };

    const PREFIX_SLOTS: &[&str] = &[
        "", "ויה", "וית", "והת", "ובמ", "ולמ", "וב", "ול", "ומ", "וכ", "וה", "מה", "בה", "לה",
        "כה", "שה", "במ", "למ", "וי", "ות", "וא", "ונ", "ו", "ה", "ב", "כ", "ל", "מ", "ש", "י",
        "ת", "א", "נ",
    ];
    const SUFFIX_SLOTS: &[&str] = &[
        "",
        "ותיהמ",
        "ותיכמ",
        "ותינו",
        "יהמ",
        "יכמ",
        "ינו",
        "והמ",
        "והו",
        "ותמ",
        "ותנ",
        "תה",
        "תו",
        "תמ",
        "תנ",
        "ימ",
        "ות",
        "הו",
        "המ",
        "הנ",
        "נו",
        "כמ",
        "כנ",
        "ני",
        "ת",
        "כ",
        "ו",
        "ה",
        "י",
    ];

    let mut candidates = Vec::with_capacity(32);
    if !norm.is_empty() {
        candidates.push(norm.clone());
    }

    let push_uniq = |vec: &mut Vec<String>, s: String| {
        if !s.is_empty() && !vec.contains(&s) {
            vec.push(s);
        }
    };

    for &pref in PREFIX_SLOTS {
        if let Some(after_pref) = norm.strip_prefix(pref) {
            if after_pref.chars().count() < 2 {
                continue;
            }
            for &suff in SUFFIX_SLOTS {
                if let Some(stem) = after_pref.strip_suffix(suff) {
                    let s_chars: Vec<char> = stem.chars().collect();
                    let len = s_chars.len();
                    if (2..=5).contains(&len) {
                        push_uniq(&mut candidates, stem.to_string());
                    }
                    // Reducción de plantillas Binyanim de 4 letras (Decisión 4C++, DEB-R18-04):
                    // 1) Hiphil C1-C2-י-C3 -> C1-C2-C3 (ej. יַרְבִּיצֵנִי -> רביצ -> רבץ H7257)
                    // 2) Qal participio / Polel C1-ו-C2-C3 -> C1-C2-C3 y C1-ו-C2 (ej. יְשׁוֹבֵב -> שובב -> שוב H7725)
                    if len == 4 {
                        if s_chars[2] == 'י' {
                            let hiphil_root = format!("{}{}{}", s_chars[0], s_chars[1], s_chars[3]);
                            push_uniq(&mut candidates, hiphil_root);
                        }
                        if s_chars[1] == 'ו' {
                            let qal_ptc_root =
                                format!("{}{}{}", s_chars[0], s_chars[2], s_chars[3]);
                            push_uniq(&mut candidates, qal_ptc_root);
                            if s_chars[2] == s_chars[3] {
                                let polel_hollow = format!("{}ו{}", s_chars[0], s_chars[2]);
                                push_uniq(&mut candidates, polel_hollow);
                            }
                        }
                    }
                    // Restauración de plurales femeninos defectivos -וֹת y raíces débiles (III-He, I-Yod con holam, I-Nun, huecos)
                    if len == 3 {
                        if suff == "ות" {
                            // Ej. מְנֻחוֹת (stem = מנח) -> מנוחה / מנוח (H4496) antes de מנחה (H4503)
                            let defective_f_vav_he =
                                format!("{}{}ו{}ה", s_chars[0], s_chars[1], s_chars[2]);
                            let defective_f_vav =
                                format!("{}{}ו{}", s_chars[0], s_chars[1], s_chars[2]);
                            push_uniq(&mut candidates, defective_f_vav_he);
                            push_uniq(&mut candidates, defective_f_vav);
                        }
                        let with_he = format!("{}ה", stem);
                        push_uniq(&mut candidates, with_he);
                        let with_mem = format!("{}מ", stem);
                        push_uniq(&mut candidates, with_mem);
                    } else if len == 2 {
                        if has_holam {
                            // Prioridad I-Yod cuando la superficie porta holam (ej. וַיֹּסֶף -> יסף H3254 antes de ספה H5595)
                            let with_yod = format!("י{}", stem);
                            push_uniq(&mut candidates, with_yod);
                        }
                        let with_he = format!("{}ה", stem);
                        push_uniq(&mut candidates, with_he);
                        let with_mem = format!("{}מ", stem);
                        push_uniq(&mut candidates, with_mem);
                        let with_nun = format!("נ{}", stem);
                        push_uniq(&mut candidates, with_nun);
                        let with_yod = format!("י{}", stem);
                        push_uniq(&mut candidates, with_yod);
                        let (c1, c2) = (s_chars[0], s_chars[1]);
                        let hollow_vav = format!("{}ו{}", c1, c2);
                        push_uniq(&mut candidates, hollow_vav);
                        let hollow_yod = format!("{}י{}", c1, c2);
                        push_uniq(&mut candidates, hollow_yod);
                    }
                }
            }
        }
    }

    (candidates, tag)
}

/// Descomposición morfotáctica de ranuras prefijo/tallo/sufijo griegas con de-augmentación de preverbios compuestos (`Decisión 2C++`, `DEB-R18-02`).
pub fn strip_greek_morphotactic_affixes(surface: &str) -> (Vec<String>, &'static str) {
    let norm = normalize_greek_stem(surface);
    let tag = if norm.ends_with("ου") || norm.ends_with("ησ") || norm.ends_with("ων") {
        "N-GSM"
    } else if norm.ends_with("ον") || norm.ends_with("ην") || norm.ends_with("ασ") {
        "N-ASM-Obj"
    } else if norm.ends_with("ει")
        || norm.ends_with("εν")
        || norm.ends_with("αν")
        || norm.ends_with("ουσιν")
    {
        "V-AAI-3S"
    } else {
        "N-NSM-Subj"
    };

    const GREEK_SUFFIXES: &[&str] = &[
        "",
        "θεντοσ",
        "θεντι",
        "θεντα",
        "θεντεσ",
        "θεισα",
        "θεισ",
        "οντοσ",
        "οντι",
        "οντα",
        "οντεσ",
        "οντων",
        "ουσιν",
        "ομεν",
        "ετε",
        "ονται",
        "εσθαι",
        "θηναι",
        "σαντο",
        "αμενοσ",
        "ομενοσ",
        "ουμενοσ",
        "ωσ",
        "οισ",
        "αισ",
        "ουσ",
        "ων",
        "ου",
        "ησ",
        "ον",
        "ην",
        "ασ",
        "ει",
        "εν",
        "αν",
        "οσ",
        "ια",
        "ιο",
        "η",
        "α",
        "ε",
        "ι",
        "ω",
        "σ",
        "ν",
    ];

    const PREVERB_AUGMENTS: &[(&str, &str)] = &[
        ("παρε", "παρα"),
        ("απε", "απο"),
        ("κατε", "κατα"),
        ("επε", "επι"),
        ("προσε", "προσ"),
        ("ανε", "ανα"),
        ("διε", "δια"),
        ("συνε", "συν"),
        ("εξε", "εκ"),
        ("υπε", "υπο"),
        ("μετε", "μετα"),
        ("περιε", "περι"),
    ];

    let mut candidates = Vec::with_capacity(24);
    let push_uniq = |vec: &mut Vec<String>, s: String| {
        if !s.is_empty() && !vec.contains(&s) {
            vec.push(s);
        }
    };

    if !norm.is_empty() {
        push_uniq(&mut candidates, norm.clone());
    }

    // Generar formas base y formas con de-augmentación de preverbio o aumento silábico inicial
    let mut base_forms = vec![norm.clone()];
    for &(aug_pref, clean_pref) in PREVERB_AUGMENTS {
        if let Some(rest) = norm.strip_prefix(aug_pref)
            && rest.chars().count() >= 2 {
                base_forms.push(format!("{}{}", clean_pref, rest));
            }
    }
    if let Some(rest_e) = norm.strip_prefix('ε')
        && rest_e.chars().count() >= 3 {
            base_forms.push(rest_e.to_string());
        }

    for form in &base_forms {
        for &suff in GREEK_SUFFIXES {
            if let Some(stem) = form.strip_suffix(suff)
                && stem.chars().count() >= 2 {
                    push_uniq(&mut candidates, stem.to_string());
                    push_uniq(&mut candidates, format!("{}ω", stem));
                    push_uniq(&mut candidates, format!("{}ομαι", stem));
                    push_uniq(&mut candidates, format!("{}ο", stem));
                    push_uniq(&mut candidates, format!("{}α", stem));
                    push_uniq(&mut candidates, format!("{}ε", stem));
                    push_uniq(&mut candidates, format!("{}οσ", stem));
                    push_uniq(&mut candidates, format!("{}ον", stem));
                }
        }
    }

    (candidates, tag)
}

/// Formas flexionadas frecuentes del hebreo bíblico (`WLC` `wayyiqtol` apocopados, preposiciones con sufijo pronominal
/// y partículas deícticas) que evitan decapitar raíces biconsonánticas o caer en cubetas de primera letra (`Decisión 1-C++`, `DEB-R14-01`).
const ATTESTED_INFLECTED_HEBREW_FORMS: &[(&str, &str, &str)] = &[
    ("ויאמר", "H0559", "HVqw3ms"),
    ("ויאמרו", "H0559", "HVqw3mp"),
    ("ותאמר", "H0559", "HVqw3fs"),
    ("יאמר", "H0559", "HVqi3ms"),
    ("תאמר", "H0559", "HVqi3fs"),
    ("לאמר", "H0559", "HR+HVqc"),
    ("ויהי", "H1961", "HVqw3ms"),
    ("ויהיו", "H1961", "HVqw3mp"),
    ("ותהי", "H1961", "HVqw3fs"),
    ("יהי", "H1961", "HVqj3ms"),
    ("תהי", "H1961", "HVqj3fs"),
    ("היתה", "H1961", "HVqp3fs"),
    ("היו", "H1961", "HVqp3cp"),
    ("וירא", "H7200", "HVqw3ms"),
    ("ויראו", "H7200", "HVqw3mp"),
    ("ותרא", "H7200", "HVqw3fs"),
    ("ירא", "H7200", "HVqi3ms"),
    ("תראה", "H7200", "HVni3fs"),
    ("ותראה", "H7200", "HVni3fs"),
    ("ויקרא", "H7121", "HVqw3ms"),
    ("ויקראו", "H7121", "HVqw3mp"),
    ("ותקרא", "H7121", "HVqw3fs"),
    ("ויעש", "H6213", "HVqw3ms"),
    ("ויעשו", "H6213", "HVqw3mp"),
    ("ותעש", "H6213", "HVqw3fs"),
    ("נעשה", "H6213", "HVqh1cp"),
    ("יעשה", "H6213", "HVqi3ms"),
    ("ויתנ", "H5414", "HVqw3ms"),
    ("ויתנו", "H5414", "HVqw3mp"),
    ("נתתי", "H5414", "HVqp1cs"),
    ("נתנ", "H5414", "HVqp3ms"),
    ("ויבא", "H0935", "HVqw3ms"),
    ("ויבאו", "H0935", "HVqw3mp"),
    ("ותבא", "H0935", "HVqw3fs"),
    ("יבא", "H0935", "HVqi3ms"),
    ("תבא", "H0935", "HVqi3fs"),
    ("וילכ", "H1980", "HVqw3ms"),
    ("וילכו", "H1980", "HVqw3mp"),
    ("ותלכ", "H1980", "HVqw3fs"),
    ("וישב", "H3427", "HVqw3ms"),
    ("וישבו", "H3427", "HVqw3mp"),
    ("ויקמ", "H6965", "HVqw3ms"),
    ("ויקמו", "H6965", "HVqw3mp"),
    ("ויקח", "H3947", "HVqw3ms"),
    ("ויקחו", "H3947", "HVqw3mp"),
    ("ותקח", "H3947", "HVqw3fs"),
    ("וישמ", "H7760", "HVqw3ms"),
    ("ויצא", "H3318", "HVqw3ms"),
    ("ויצאו", "H3318", "HVqw3mp"),
    ("ותוצא", "H3318", "HVhw3fs"),
    ("תוצא", "H3318", "HVhj3fs"),
    ("ויענ", "H6030", "HVqw3ms"),
    ("וישמע", "H8085", "HVqw3ms"),
    ("וישמעו", "H8085", "HVqw3mp"),
    ("וידע", "H3045", "HVqw3ms"),
    ("וישלח", "H7971", "HVqw3ms"),
    ("וימת", "H4191", "HVqw3ms"),
    ("וימותו", "H4191", "HVqw3mp"),
    ("ויולד", "H3205", "HVhw3ms"),
    ("ותלד", "H3205", "HVqw3fs"),
    ("ויחי", "H2421", "HVqw3ms"),
    ("ויברא", "H1254", "HVqw3ms"),
    ("ויברכ", "H1288", "HVpw3ms"),
    ("ויבדל", "H0914", "HVhw3ms"),
    ("להבדיל", "H0914", "HR+HVhc"),
    ("מבדיל", "H0914", "HVhrmsa"),
    ("יקוו", "H6960", "HVnj3mp"),
    ("תדשא", "H1876", "HVhj3fs"),
    ("מזריע", "H2232", "HVhrmsa"),
    ("ישרצו", "H8317", "HVqj3mp"),
    ("יעופפ", "H5774", "HVoi3ms"),
    ("ויכל", "H3615", "HVpw3ms"),
    ("ויכלו", "H3615", "HVpw3mp"),
    ("וישבת", "H7673", "HVqw3ms"),
    ("ויקדש", "H6942", "HVpw3ms"),
    ("ויצר", "H3335", "HVqw3ms"),
    ("ויפח", "H5301", "HVqw3ms"),
    ("ויטע", "H5193", "HVqw3ms"),
    ("ויצמח", "H6779", "HVhw3ms"),
    ("ויניחהו", "H5117", "HVhw3ms+Sp3ms"),
    ("ויצו", "H6680", "HVpw3ms"),
    ("תאכל", "H0398", "HVqi2ms"),
    ("ויפל", "H5307", "HVhw3ms"),
    ("ויישנ", "H3462", "HVqw3ms"),
    ("ויבנ", "H1129", "HVqw3ms"),
    ("ויסגר", "H5462", "HVqw3ms"),
    ("אתו", "H0853", "HTo+Sp3ms"),
    ("אותו", "H0853", "HTo+Sp3ms"),
    ("אתמ", "H0853", "HTo+Sp3mp"),
    ("אותמ", "H0853", "HTo+Sp3mp"),
    ("אתה", "H0859", "HPp2ms"),
    ("אותה", "H0853", "HTo+Sp3fs"),
    ("אתנו", "H0853", "HTo+Sp1cp"),
    ("אתכמ", "H0853", "HTo+Sp2mp"),
    ("אליו", "H0413", "HR+Sp3ms"),
    ("אליהמ", "H0413", "HR+Sp3mp"),
    ("אליכ", "H0413", "HR+Sp2ms"),
    ("אלי", "H0413", "HR+Sp1cs"),
    ("עליו", "H5921", "HR+Sp3ms"),
    ("עליהמ", "H5921", "HR+Sp3mp"),
    ("עליכ", "H5921", "HR+Sp2ms"),
    ("עלי", "H5921", "HR+Sp1cs"),
    ("ממנו", "H4480", "HR+Sp3ms"),
    ("ממנה", "H4480", "HR+Sp3fs"),
    ("מהמ", "H4480", "HR+Sp3mp"),
    ("ממכ", "H4480", "HR+Sp2ms"),
    ("ממני", "H4480", "HR+Sp1cs"),
    ("לו", "H0413", "HR+Sp3ms"),
    ("לה", "H0413", "HR+Sp3fs"),
    ("להמ", "H0413", "HR+Sp3mp"),
    ("להנ", "H0413", "HR+Sp3fp"),
    ("לכמ", "H0413", "HR+Sp2mp"),
    ("לנו", "H0413", "HR+Sp1cp"),
    ("לי", "H0413", "HR+Sp1cs"),
    ("לכ", "H0413", "HR+Sp2ms"),
    ("בו", "H0854", "HR+Sp3ms"),
    ("בה", "H0854", "HR+Sp3fs"),
    ("בהמ", "H0854", "HR+Sp3mp"),
    ("במ", "H0854", "HR+Sp3mp"),
    ("בכמ", "H0854", "HR+Sp2mp"),
    ("בנו", "H0854", "HR+Sp1cp"),
    ("בי", "H0854", "HR+Sp1cs"),
    ("בכ", "H0854", "HR+Sp2ms"),
    ("עמו", "H5973", "HR+Sp3ms"),
    ("עמהמ", "H5973", "HR+Sp3mp"),
    ("עמדי", "H5973", "HR+Sp1cs"),
    ("לפני", "H6440", "HR+HNcbpc"),
    ("לפניו", "H6440", "HR+HNcbpc+Sp3ms"),
    ("לפניהמ", "H6440", "HR+HNcbpc+Sp3mp"),
    ("אחריו", "H0310", "HR+Sp3ms"),
    ("אחריהמ", "H0310", "HR+Sp3mp"),
    ("תחתיו", "H8478", "HR+Sp3ms"),
    ("בתוכ", "H8432", "HR+HNcmsc"),
    ("בתוכו", "H8432", "HR+HNcmsc+Sp3ms"),
    ("בני", "H1121", "HNcmpc"),
    ("בנו", "H1121", "HNcmsc+Sp3ms"),
    ("בניו", "H1121", "HNcmpc+Sp3ms"),
    ("בנות", "H1323", "HNcfpa"),
    ("שני", "H8147", "HAcmdc"),
    ("שנת", "H8141", "HNcfsc"),
    ("שנים", "H8141", "HNcfpa"),
    ("הנה", "H2009", "HTm"),
    ("והנה", "H2009", "HC+HTm"),
    ("מזמור", "H4210", "HNcmsa"),
    ("לדוד", "H1732", "HR+HNp"),
    ("אחסר", "H2637", "HVqi1cs"),
    ("בנאות", "H4999", "HR+HNcfpc"),
    ("דשא", "H1877", "HNcmsa"),
    ("ירביצני", "H7257", "HVhi3ms+Sp1cs"),
    ("ינהלני", "H5095", "HVpi3ms+Sp1cs"),
    ("נפשי", "H5315", "HNcbsc+Sp1cs"),
    ("ישובב", "H7725", "HVoi3ms"),
    ("ינחני", "H5148", "HVhi3ms+Sp1cs"),
    ("למענ", "H4616", "HR"),
    ("שמו", "H8034", "HNcmsc+Sp3ms"),
    ("שמה", "H8034", "HNcmsc+Sp3fs"),
    ("ושמה", "H8034", "HC+HNcmsc+Sp3fs"),
    ("קטורה", "H6989", "HNp"),
    ("אנוש", "H0583", "HNp"),
    ("קיננ", "H7018", "HNp"),
    ("מהללאל", "H4111", "HNp"),
    ("חנוכ", "H2585", "HNp"),
    ("מתושלח", "H4968", "HNp"),
    ("למכ", "H3929", "HNp"),
    ("יפת", "H3315", "HNp"),
    ("ויפת", "H3315", "HC+HNp"),
];

/// Detecta si la superficie masorética con nikud conserva la firma vocálica de un verbo conjugado por prefijo
/// (`wayyiqtol`: `וַיּ־` `\u{05D5}\u{05B7}\u{05D9}\u{05BC}`, `וַיְ־` `\u{05D5}\u{05B7}\u{05D9}\u{05B0}`, `וַיֹּ־` `\u{05D5}\u{05B7}\u{05D9}\u{05B9}`,
/// `וַיַּ־` `\u{05D5}\u{05B7}\u{05D9}\u{05B7}`, `וַתּ־` `\u{05D5}\u{05B7}\u{05EA}\u{05BC}`, `וַתְּ־` `\u{05D5}\u{05B7}\u{05EA}\u{05B0}`,
/// `וָא־` `\u{05D5}\u{05B8}\u{05D0}`, `וַנּ־` `\u{05D5}\u{05B7}\u{05E0}\u{05BC}` o jussivo `יְהִי` `\u{05D9}\u{05B0}\u{05D4}\u{05B4}\u{05D9}`)
/// antes de despojar diacríticos (`opensiddur/hebmorph-exist` + `MartijnNaaijer/HebrewMorphology`, Arbitraje #46, `DEB-R15-05`).
pub fn has_masoretic_wayyiqtol_or_prefix_verb_vocalic_signature(raw_surface: &str) -> bool {
    let clean: String = raw_surface
        .chars()
        .filter(|&c| {
            ('\u{05D0}'..='\u{05EA}').contains(&c) || ('\u{05B0}'..='\u{05BC}').contains(&c)
        })
        .collect();
    clean.starts_with("\u{05D5}\u{05B7}\u{05D9}")
        || clean.starts_with("\u{05D5}\u{05B7}\u{05EA}")
        || clean.starts_with("\u{05D5}\u{05B7}\u{05E0}")
        || clean.starts_with("\u{05D5}\u{05B8}\u{05D0}")
        || clean.starts_with("\u{05D9}\u{05B0}\u{05D4}\u{05B4}\u{05D9}")
        || clean.starts_with("\u{05D5}\u{05B4}\u{05D9}\u{05D4}\u{05B4}\u{05D9}")
}

/// Discriminador vocálico masorético pre-despojo (`opensiddur/hebmorph-exist` + `HebrewMorphology`, Arbitraje #46, `DEB-R15-05`).
/// Evalúa las formas verbales prefijadas (`wayyiqtol`, `yiqtol`, jussivo, preposiciones flexionadas) ANTES de que el paso nominal
/// de `Lookup-Before-Strip` decapite `ו` y colisione con gentilicios de 4 letras (`H3062` *Yehudiy*).
pub fn discriminate_masoretic_prefix_verb_before_strip(
    raw_surface: &str,
    stripped_consonants: &str,
) -> Option<(String, String, String, String)> {
    let lex = load_strong_lexicon_14298(None);
    let norm = normalize_hebrew_skeleton(if stripped_consonants.is_empty() {
        raw_surface
    } else {
        stripped_consonants
    });
    let stripped_conj = norm.strip_prefix('ו').unwrap_or(&norm);
    for probe in [norm.as_str(), stripped_conj] {
        if let Some(&(_, strong_id, tag)) = ATTESTED_INFLECTED_HEBREW_FORMS
            .iter()
            .find(|&&(form, _, _)| form == probe)
            && let Some(entry) = lex.by_id.get(strong_id) {
                return Some((
                    entry.lemma_vocalized.clone(),
                    entry.strong_id.clone(),
                    tag.to_string(),
                    entry.semantic_domain.clone(),
                ));
            }
    }
    None
}

#[cfg(test)]
#[path = "strong_lexicon_tests.rs"]
mod tests;
