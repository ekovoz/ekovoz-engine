//! @ekovoz-spec[REQ-BIB-004 | Decisiones 4C, 15C, 34C | biblias.md:L1154]
//! Constructor y verificador del índice de anotación de la Matriz Original de 14 Columnas (Ronda 19, D3/D5/D10).
//! Proyecta la anotación experta sobre los tokens de la Col 3 (mismo tokenizador que la matriz):
//! - AT: MACULA Hebrew, identificando el versículo hebreo cuyo texto es el de la Col 3 (contenido idéntico,
//!   misma referencia o referencia `eng.vrs`) y alineando con Needleman-Wunsch; el Ketiv toma la anotación de su Qere.
//! - NT: `SR.tsv` (la Col 3 es el SR), con ventanas de versículos para los desplazamientos de versificación;
//!   TAGNT (Col 8–9) y MACULA Greek (Col 7, 10–12) por LCS de Strong; versículos solo TR desde TAGNT edición TR.
//!
//! Escribe el índice, los residuos tipificados, la versificación ENG↔ORG, el reporte con SHA-256 y la atribución.

use crate::fetch_sources::{cached_path, load_sources_manifest, sha256_hex, verify_cached_sources, SourcesManifest};
use editorial_core::annotation_index::{
    compose_columns, compose_hebrew_gloss_es, load_realia_strong_map, load_strong_nsm_map, residual_columns,
    TokenFacts, ATTRIBUTION_REL_PATH, INDEX_HEADER, INDEX_REL_PATH, REPORT_REL_PATH, RESIDUALS_REL_PATH,
    VERSIFICATION_REL_PATH,
};
use editorial_core::original_matrix::{
    canonical_66_books_chapter_verse_counts, load_canonical_31102_penta_corpus, tokenize_biblical_surface_words,
};
use editorial_core::source_annotations::{
    macula_morpheme_strong, parse_macula_greek_tsv, parse_macula_hebrew_tsv, parse_sr_tsv, parse_tagnt, parse_tahot,
    sr_mood, sr_voice, MaculaGreekToken, MaculaHebrewWord, SrToken, TagntToken, TahotWord,
};
use editorial_core::strong_lexicon::{load_strong_lexicon_14298, StrongLexicon14298Index};
use editorial_core::token_alignment::{
    align_sr_with_witness_two_pass, exact_matches, greek_key, hebrew_key, is_unpointed_hebrew,
    needleman_wunsch, AlignReason, ResidualKind,
};
use editorial_core::versification_eng_org::{EngOrgMap, VerseRef};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

pub const NT_ONOMASTICON_SUPPLEMENT_REL_PATH: &str =
    "obras/biblia/polyglot_matrix/biblical_onomasticon_nt_supplement.tsv";

/// Umbrales de aceptación de la Ronda 19 (§0 del plan).
pub const MAX_OT_UNANNOTATED_RATIO: f64 = 0.010;
pub const MAX_NT_UNANNOTATED_RATIO: f64 = 0.005;
pub const MIN_NT_TAGNT_SPANISH_RATIO: f64 = 0.950;
pub const MAX_OT_KETIV_RATIO: f64 = 0.005;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct BuildStats {
    pub ot_tokens: usize,
    pub nt_tokens: usize,
    pub ot_unannotated: usize,
    pub nt_unannotated: usize,
    pub ketiv_tokens: usize,
    pub tahot_qere_ketiv_rows: usize,
    pub tr_tokens: usize,
    pub versification_verses_ot: usize,
    pub versification_verses_nt: usize,
    pub nt_sr_tokens: usize,
    pub nt_tagnt_spanish_tokens: usize,
    pub nt_macula_tokens: usize,
    pub residuals_by_kind: BTreeMap<String, usize>,
}

impl BuildStats {
    fn ratio(n: usize, d: usize) -> f64 {
        if d == 0 { 0.0 } else { n as f64 / d as f64 }
    }
    pub fn ot_unannotated_ratio(&self) -> f64 {
        Self::ratio(self.ot_unannotated, self.ot_tokens)
    }
    pub fn nt_unannotated_ratio(&self) -> f64 {
        Self::ratio(self.nt_unannotated, self.nt_tokens)
    }
    pub fn nt_tagnt_spanish_ratio(&self) -> f64 {
        Self::ratio(self.nt_tagnt_spanish_tokens, self.nt_sr_tokens)
    }
    pub fn ot_ketiv_ratio(&self) -> f64 {
        Self::ratio(self.ketiv_tokens, self.ot_tokens)
    }
}

pub struct BuildOutput {
    pub index_tsv: String,
    pub residuals_tsv: String,
    pub versification_tsv: String,
    pub attribution_md: String,
    pub nt_onomasticon_supplement_tsv: String,
    pub stats: BuildStats,
    pub source_hashes: Vec<(String, String, String)>,
}

/// Verifica los umbrales; devuelve la lista de incumplimientos.
pub fn check_thresholds(s: &BuildStats) -> Result<(), String> {
    let mut errs = Vec::new();
    if s.ot_unannotated_ratio() > MAX_OT_UNANNOTATED_RATIO {
        errs.push(format!("AT sin anotar {:.3}% > {:.1}%", 100.0 * s.ot_unannotated_ratio(), 100.0 * MAX_OT_UNANNOTATED_RATIO));
    }
    if s.nt_unannotated_ratio() > MAX_NT_UNANNOTATED_RATIO {
        errs.push(format!("NT sin anotar {:.3}% > {:.1}%", 100.0 * s.nt_unannotated_ratio(), 100.0 * MAX_NT_UNANNOTATED_RATIO));
    }
    if s.nt_tagnt_spanish_ratio() < MIN_NT_TAGNT_SPANISH_RATIO {
        errs.push(format!("Cobertura TAGNT español {:.2}% < {:.1}%", 100.0 * s.nt_tagnt_spanish_ratio(), 100.0 * MIN_NT_TAGNT_SPANISH_RATIO));
    }
    if s.ot_ketiv_ratio() > MAX_OT_KETIV_RATIO {
        errs.push(format!("Ketiv/Qere {:.3}% > {:.1}%", 100.0 * s.ot_ketiv_ratio(), 100.0 * MAX_OT_KETIV_RATIO));
    }
    if errs.is_empty() { Ok(()) } else { Err(errs.join("; ")) }
}

fn normalize_id(id: &str) -> String {
    id.trim_start_matches(|c: char| c.is_ascii_alphabetic()).to_string()
}

/// Parsea marcos `A0:id; A1:id;id;` (MACULA Hebrew) o `A0:id A1:id;id` (MACULA Greek) y registra
/// para cada argumento `(rol, xml:id del verbo)`.
pub fn register_frame(frame: &str, verb_xml_id: &str, out: &mut HashMap<String, (String, String)>) {
    for seg in frame.split_whitespace() {
        let Some((role, ids)) = seg.split_once(':') else { continue };
        for id in ids.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            out.entry(normalize_id(id)).or_insert_with(|| (role.to_string(), verb_xml_id.to_string()));
        }
    }
}

fn lexicon_gloss(lex: &StrongLexicon14298Index, strong: &str, spanish: bool) -> String {
    lex.by_id
        .get(&editorial_core::annotation_index::base_strong(strong))
        .map(|e| {
            let g = if spanish { &e.gloss_es } else { &e.gloss_en };
            g.split([';', ',']).next().unwrap_or("").trim().to_string()
        })
        .unwrap_or_default()
}

fn hebrew_facts(
    w: &MaculaHebrewWord,
    tahot: Option<&TahotWord>,
    lex: &StrongLexicon14298Index,
    arg_of: &HashMap<String, (String, String)>,
) -> TokenFacts {
    let core = w.core();
    let english: Vec<&str> = w
        .morphemes
        .iter()
        .map(|m| if m.english.trim().is_empty() { m.gloss.trim() } else { m.english.trim() })
        .filter(|s| !s.is_empty())
        .collect();
    let macula_en = english.join(" ");
    let tahot_en = tahot.map(|tw| tw.clean_english_gloss()).unwrap_or_default();
    let gloss_en = if !tahot_en.trim().is_empty() {
        tahot_en.clone()
    } else if !macula_en.trim().is_empty() {
        macula_en
    } else {
        lexicon_gloss(lex, &macula_morpheme_strong(core), false)
    };
    let mut sources = vec!["MACULA".to_string()];
    if tahot.is_some() {
        sources.push("TAHOT".to_string());
    }
    let mut syntax = Vec::new();
    for m in &w.morphemes {
        if m.class == "verb" && !m.frame.trim().is_empty() {
            syntax.push(format!("PRED:{}", m.xml_id));
        }
        if let Some((role, verb)) = arg_of.get(&normalize_id(&m.xml_id)) {
            let s = format!("{}:{}", role, verb);
            if !syntax.contains(&s) {
                syntax.push(s);
            }
        }
    }
    let is_verb = core.class == "verb";
    TokenFacts {
        lemma: core.lemma.clone(),
        strong: macula_morpheme_strong(core),
        morph: format!(
            "{}{}",
            if core.lang.is_empty() { "H" } else { core.lang.as_str() },
            w.morphemes.iter().map(|m| m.morph.as_str()).collect::<Vec<_>>().join("/")
        ),
        domain: if core.lexdomain.trim().is_empty() {
            String::new()
        } else {
            format!("SDBH:{}", core.lexdomain.trim().replace(' ', ","))
        },
        gloss_en,
        gloss_es: compose_hebrew_gloss_es(w, lex),
        syntax: syntax.join("|"),
        mood: if is_verb { core.kind.clone() } else { String::new() },
        referent: if core.participantref.trim().is_empty() { core.subjref.clone() } else { core.participantref.clone() },
        voice_or_stem: if is_verb && !core.stem.trim().is_empty() { format!("STEM:{}", core.stem.trim()) } else { String::new() },
        sources,
    }
}

/// Genera de forma determinista el suplemento onomástico del NT (`093001` Persona / `093002` Lugar/Gentilicio,
/// `D8-A` / `ARB-EKOVOZ-124`) desde `MACULA Greek SBLGNT` + `STEPBible TAGNT` (CC BY 4.0) preservando
/// intacto `BIBLICAL_ONOMASTICON_COUNT = 3,100` en `biblical_onomasticon_3100.tsv`.
pub fn build_nt_onomasticon_supplement_tsv(
    mg: &[MaculaGreekToken],
    tagnt: &[TagntToken],
) -> String {
    #[derive(Clone)]
    struct NtOnomEntry {
        entity_class: &'static str,
        strong_base: String,
        canonical_name_es: String,
        canonical_name_en: String,
        original_lemma: String,
        louw_nida: String,
        first_occurrence_ref: String,
    }

    let mut tg_by_vid_key: HashMap<(String, String), &TagntToken> =
        HashMap::with_capacity(tagnt.len() / 8 + 64);
    let mut tg_by_strong: HashMap<u32, &TagntToken> = HashMap::with_capacity(4096);
    for t in tagnt {
        if !t.in_edition("NA28") {
            continue;
        }
        tg_by_vid_key
            .entry((t.verse_id(), greek_key(&t.greek)))
            .or_insert(t);
        if t.strong > 0 {
            tg_by_strong.entry(t.strong).or_insert(t);
        }
    }

    let mut by_strong: BTreeMap<String, NtOnomEntry> = BTreeMap::new();
    for m in mg {
        let ln_93_num = m.ln.split_whitespace().find_map(|seg| {
            let rest = seg.strip_prefix("93.")?;
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse::<u16>().ok()
        });
        let has_pri = m.morph.contains("PRI");
        if ln_93_num.is_none() && !has_pri {
            continue;
        }

        let vid = m.verse_id();
        let gk = greek_key(&m.text);
        let tg_opt = tg_by_vid_key
            .get(&(vid.clone(), gk))
            .copied()
            .or_else(|| (m.strong > 0).then(|| tg_by_strong.get(&m.strong).copied()).flatten());

        let resolved_num = if m.strong > 0 {
            m.strong
        } else {
            tg_opt.map(|t| t.strong).unwrap_or(0)
        };
        if resolved_num == 0 {
            continue;
        }
        let strong_base = format!("G{:04}", resolved_num);

        let is_place_or_gentilic = if let Some(t) = tg_opt {
            if t.grammar.ends_with("-L")
                || t.grammar.ends_with("-LG")
                || t.grammar.ends_with("-G")
            {
                true
            } else if t.grammar.ends_with("-P") {
                false
            } else {
                ln_93_num.is_some_and(|n| n >= 389)
            }
        } else {
            ln_93_num.is_some_and(|n| n >= 389)
        };
        let entity_class = if is_place_or_gentilic {
            "PLACE_OR_GENTILIC"
        } else {
            "PERSON"
        };

        let raw_es = tg_opt
            .map(|t| t.spanish.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("");
        let clean_en = m.english.trim().replace(['\t', '\n', '\r'], " ");
        let clean_es = if raw_es.is_empty() {
            clean_en.clone()
        } else {
            raw_es.replace(['\t', '\n', '\r'], " ")
        };
        let clean_lem = if m.lemma.trim().is_empty() {
            m.text.trim().to_string()
        } else {
            m.lemma.trim().to_string()
        };
        let clean_ln = if m.ln.trim().is_empty() {
            "93".to_string()
        } else {
            m.ln.trim().replace(' ', ",")
        };

        by_strong.entry(strong_base.clone()).or_insert(NtOnomEntry {
            entity_class,
            strong_base,
            canonical_name_es: clean_es,
            canonical_name_en: clean_en,
            original_lemma: clean_lem,
            louw_nida: clean_ln,
            first_occurrence_ref: vid,
        });
    }

    let mut out = String::from(
        "onomasticon_id\tentity_class\tstrong_base\tcanonical_name_es\tcanonical_name_en\toriginal_lemma\tlouw_nida\tfirst_occurrence_ref\tsource_provenance\n",
    );
    for (st, e) in by_strong {
        let prefix = if e.entity_class == "PLACE_OR_GENTILIC" {
            "ONO-NT-L"
        } else {
            "ONO-NT-P"
        };
        out.push_str(&format!(
            "{}-{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tMACULA_GREEK_SBLGNT+STEPBIBLE_TAGNT_CC_BY_4.0\n",
            prefix,
            st,
            e.entity_class,
            e.strong_base,
            e.canonical_name_es,
            e.canonical_name_en,
            e.original_lemma,
            e.louw_nida,
            e.first_occurrence_ref,
        ));
    }
    out
}

fn greek_facts(
    s: &SrToken,
    t: Option<&TagntToken>,
    m: Option<&MaculaGreekToken>,
    lex: &StrongLexicon14298Index,
    arg_of: &HashMap<String, (String, String)>,
) -> TokenFacts {
    let mut strong = s.strong_extended();
    let mut sources = vec!["SR".to_string()];
    if s.esn % 10 != 0 {
        let mut repaired = false;
        if let Some(mt) = m
            && mt.strong > 0
            && mt.strong != s.strong_number()
        {
            strong = format!("G{:04}", mt.strong);
            repaired = true;
        } else if let Some(tt) = t
            && tt.strong > 0
            && tt.strong != s.strong_number()
            && (m.is_some_and(|mt| mt.morph.contains("PRI")) || tt.strong >= 6000)
        {
            strong = format!("G{:04}", tt.strong);
            repaired = true;
        }
        if repaired {
            sources.push("ALIGN_2PASS_CONSENSUS".to_string());
        }
    }
    if t.is_some() {
        sources.push("TAGNT".to_string());
    }
    if m.is_some() {
        sources.push("MACULA".to_string());
    }
    let gloss_en = t
        .map(|x| x.english.clone())
        .filter(|x| !x.trim().is_empty())
        .or_else(|| m.map(|x| x.english.clone()).filter(|x| !x.trim().is_empty()))
        .unwrap_or_else(|| lexicon_gloss(lex, &strong, false));
    let gloss_es = match t.map(|x| x.spanish.trim()).filter(|x| !x.is_empty()) {
        Some(es) => es.to_string(),
        None => {
            sources.push("LEMMA".to_string());
            lexicon_gloss(lex, &strong, true)
        }
    };
    let mut syntax = Vec::new();
    if let Some(mt) = m {
        if !mt.role.trim().is_empty() {
            syntax.push(format!("ROLE:{}", mt.role.trim()));
        }
        if !mt.frame.trim().is_empty() {
            syntax.push(format!("PRED:{}", mt.xml_id));
        }
        if let Some((role, verb)) = arg_of.get(&normalize_id(&mt.xml_id)) {
            syntax.push(format!("{}:{}", role, verb));
        }
    }
    let morph = if m.is_some_and(|mt| mt.morph.contains("PRI")) && !s.morph.contains("PRI") {
        format!("{}:{}|N-PRI", s.role, s.morph)
    } else {
        format!("{}:{}", s.role, s.morph)
    };
    let voice = sr_voice(s);
    TokenFacts {
        lemma: s.lemma.clone(),
        strong,
        morph,
        domain: m
            .map(|x| x.ln.trim())
            .filter(|x| !x.is_empty())
            .map(|x| format!("LN:{}", x.replace(' ', ",")))
            .unwrap_or_default(),
        gloss_en,
        gloss_es,
        syntax: syntax.join("|"),
        mood: sr_mood(s).to_string(),
        referent: m
            .map(|x| if x.referent.trim().is_empty() { x.subjref.clone() } else { x.referent.clone() })
            .unwrap_or_default(),
        voice_or_stem: if voice.is_empty() { String::new() } else { format!("VOICE:{}", voice) },
        sources,
    }
}

/// Modo y voz desde la morfología Robinson de TAGNT (`V-2AAI-3S`).
fn robinson_mood_voice(grammar: &str) -> (&'static str, &'static str) {
    let Some(rest) = grammar.strip_prefix("V-") else { return ("", "") };
    let code: String = rest.split('-').next().unwrap_or("").chars().filter(|c| c.is_ascii_alphabetic()).collect();
    let chars: Vec<char> = code.chars().collect();
    let mood = match chars.last() {
        Some('I') => "indicative",
        Some('M') => "imperative",
        Some('S') => "subjunctive",
        Some('O') => "optative",
        Some('N') => "infinitive",
        Some('P') => "participle",
        _ => "",
    };
    let voice = match chars.len().checked_sub(2).and_then(|i| chars.get(i)) {
        Some('A') => "active",
        Some('M') => "middle",
        Some('P') => "passive",
        _ => "",
    };
    (mood, voice)
}

fn tr_facts(t: &TagntToken, lex: &StrongLexicon14298Index) -> TokenFacts {
    let strong = format!("G{:04}", t.strong);
    let (mood, voice) = robinson_mood_voice(&t.grammar);
    TokenFacts {
        lemma: t.lemma.clone(),
        gloss_en: if t.english.trim().is_empty() { lexicon_gloss(lex, &strong, false) } else { t.english.clone() },
        gloss_es: if t.spanish.trim().is_empty() { lexicon_gloss(lex, &strong, true) } else { t.spanish.clone() },
        strong,
        morph: format!("TR:{}", t.grammar),
        mood: mood.to_string(),
        voice_or_stem: if voice.is_empty() { String::new() } else { format!("VOICE:{}", voice) },
        sources: vec!["TAGNT_TR".to_string()],
        ..Default::default()
    }
}

struct Emitter {
    index: String,
    residuals: String,
    stats: BuildStats,
}

impl Emitter {
    fn row(&mut self, vid: &str, idx: usize, cols: &[String; 11]) {
        self.index.push_str(vid);
        self.index.push('\t');
        self.index.push_str(&idx.to_string());
        for c in cols {
            self.index.push('\t');
            self.index.push_str(c);
        }
        self.index.push('\n');
    }
    fn residual(&mut self, vid: &str, idx: usize, kind: ResidualKind, ours: &str, src: &str) {
        self.residuals.push_str(&format!("{}\t{}\t{}\t{}\t{}\n", vid, idx, kind.as_str(), ours, src));
        *self.stats.residuals_by_kind.entry(kind.as_str().to_string()).or_insert(0) += 1;
    }
}

fn read_cached(root: &Path, manifest: &SourcesManifest, id: &str) -> Result<String, String> {
    let spec = manifest.get(id).ok_or_else(|| format!("fuente '{}' ausente del manifiesto", id))?;
    let p = cached_path(root, manifest, spec);
    fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e))
}

fn collect_missing_org_tail_keys<V>(
    mh_by_verse: &HashMap<String, V>,
    emitted_vids: &std::collections::HashSet<String>,
) -> Vec<String> {
    let book_ord: HashMap<&'static str, usize> = canonical_66_books_chapter_verse_counts()
        .iter()
        .enumerate()
        .map(|(i, &(_, code, _))| (code, i))
        .collect();
    let mut keys: Vec<String> = mh_by_verse
        .keys()
        .filter(|vid| !emitted_vids.contains(*vid))
        .cloned()
        .collect();
    keys.sort_by_key(|vid| {
        if let Some(vr) = VerseRef::parse(vid) {
            (
                book_ord.get(vr.book.as_str()).copied().unwrap_or(999),
                vr.chapter,
                vr.verse,
                vid.clone(),
            )
        } else {
            (999, 0, 0, vid.clone())
        }
    });
    keys
}

/// Construye en memoria el índice completo y sus artefactos (sin escribir a disco).
pub fn build_annotation_index(root: &Path) -> Result<BuildOutput, String> {
    let verified = verify_cached_sources(root)?;
    let manifest = load_sources_manifest(root)?;
    let lex = load_strong_lexicon_14298(Some(root));
    let nsm = load_strong_nsm_map(root)?;
    let realia = load_realia_strong_map(root)?;
    let penta = load_canonical_31102_penta_corpus(Some(root));
    let eng_org = EngOrgMap::from_ubsicap_json(&read_cached(root, &manifest, "ubsicap_eng_json")?)?;

    // --- Fuentes del AT ---
    let mh_words = parse_macula_hebrew_tsv(&read_cached(root, &manifest, "macula_hebrew_tsv")?)?;
    let mut mh_by_verse: HashMap<String, Vec<&MaculaHebrewWord>> = HashMap::with_capacity(23_300);
    let mut mh_arg_of: HashMap<String, (String, String)> = HashMap::with_capacity(120_000);
    for w in &mh_words {
        mh_by_verse.entry(w.verse_id()).or_default().push(w);
        for m in &w.morphemes {
            if !m.frame.trim().is_empty() {
                register_frame(&m.frame, &m.xml_id, &mut mh_arg_of);
            }
        }
    }
    let mut mh_by_content: HashMap<(String, String), Vec<String>> = HashMap::with_capacity(23_300);
    for (vid, words) in &mh_by_verse {
        let book = vid.split('.').next().unwrap_or("").to_string();
        let joined = words.iter().map(|w| hebrew_key(&w.surface())).collect::<Vec<_>>().join(" ");
        mh_by_content.entry((book, joined)).or_default().push(vid.clone());
    }
    for refs in mh_by_content.values_mut() {
        refs.sort();
    }
    let mut tahot_qk = 0usize;
    let mut tahot_by_verse: HashMap<String, Vec<TahotWord>> = HashMap::with_capacity(23_300);
    for id in ["tahot_gen_deu", "tahot_jos_est", "tahot_job_sng", "tahot_isa_mal"] {
        for tw in parse_tahot(&read_cached(root, &manifest, id)?)? {
            if tw.is_qere_with_ketiv() {
                tahot_qk += 1;
            }
            tahot_by_verse.entry(tw.verse_id()).or_default().push(tw);
        }
    }

    // --- Fuentes del NT ---
    let sr = parse_sr_tsv(&read_cached(root, &manifest, "sr_tsv")?)?;
    let mut sr_by_verse: HashMap<String, Vec<&SrToken>> = HashMap::with_capacity(8_000);
    for t in &sr {
        sr_by_verse.entry(t.verse_id()).or_default().push(t);
    }
    let mut tagnt: Vec<TagntToken> = parse_tagnt(&read_cached(root, &manifest, "tagnt_mat_jhn")?)?;
    tagnt.extend(parse_tagnt(&read_cached(root, &manifest, "tagnt_act_rev")?)?);
    let mut tg_na28: HashMap<String, Vec<&TagntToken>> = HashMap::with_capacity(8_000);
    let mut tg_tr: HashMap<String, Vec<&TagntToken>> = HashMap::with_capacity(8_000);
    for t in &tagnt {
        if t.in_edition("NA28") {
            tg_na28.entry(t.verse_id()).or_default().push(t);
        }
        if t.in_edition("TR") {
            tg_tr.entry(t.verse_id()).or_default().push(t);
        }
    }
    let mg = parse_macula_greek_tsv(&read_cached(root, &manifest, "macula_greek_sblgnt_tsv")?)?;
    let mut mg_by_verse: HashMap<String, Vec<&MaculaGreekToken>> = HashMap::with_capacity(8_000);
    let mut mg_arg_of: HashMap<String, (String, String)> = HashMap::with_capacity(60_000);
    for t in &mg {
        mg_by_verse.entry(t.verse_id()).or_default().push(t);
        if !t.frame.trim().is_empty() {
            register_frame(&t.frame, &t.xml_id, &mut mg_arg_of);
        }
    }
    // Enriquecimiento por versículo SR en 2 pasadas (`D7-A` / `ARB-EKOVOZ-124` / `bsesic/trace`):
    // Pasada 1 = `StrongExact` (`lcs_by_strong`), Pasada 2 = `GreekKeyConsensus` solo en huecos no emparejados.
    let mut sr_tagnt: HashMap<(String, usize), &TagntToken> = HashMap::with_capacity(140_000);
    let mut sr_macula: HashMap<(String, usize), &MaculaGreekToken> = HashMap::with_capacity(140_000);
    for (vid, toks) in &sr_by_verse {
        let a: Vec<u32> = toks.iter().map(|t| t.strong_number()).collect();
        let a_keys: Vec<String> = toks.iter().map(|t| greek_key(&t.modern)).collect();
        if let Some(tg) = tg_na28.get(vid) {
            let b: Vec<u32> = tg.iter().map(|t| t.strong).collect();
            let b_keys: Vec<String> = tg.iter().map(|t| greek_key(&t.greek)).collect();
            for (i, j, reason) in align_sr_with_witness_two_pass(&a, &a_keys, &b, &b_keys) {
                if reason != AlignReason::Unmatched {
                    sr_tagnt.insert((vid.clone(), i), tg[j]);
                }
            }
        }
        if let Some(mt) = mg_by_verse.get(vid) {
            let b: Vec<u32> = mt.iter().map(|t| t.strong).collect();
            let b_keys: Vec<String> = mt.iter().map(|t| greek_key(&t.text)).collect();
            for (i, j, reason) in align_sr_with_witness_two_pass(&a, &a_keys, &b, &b_keys) {
                if reason != AlignReason::Unmatched {
                    sr_macula.insert((vid.clone(), i), mt[j]);
                }
            }
        }
    }

    let nt_onomasticon_supplement_tsv = build_nt_onomasticon_supplement_tsv(&mg, &tagnt);

    let mut em = Emitter {
        index: String::with_capacity(90_000_000),
        residuals: String::from("verse_id\tword_idx\tkind\tour_token\tsource_token\n"),
        stats: BuildStats { tahot_qere_ketiv_rows: tahot_qk, ..Default::default() },
    };
    em.index.push_str(INDEX_HEADER);
    em.index.push('\n');

    let mut emitted_vids = std::collections::HashSet::with_capacity(31_200);
    for (b_num, b_code, ch_counts) in canonical_66_books_chapter_verse_counts() {
        let is_ot = b_num <= 39;
        for (ch_idx, &v_count) in ch_counts.iter().enumerate() {
            let ch = (ch_idx + 1) as u16;
            for v in 1..=v_count {
                let vid = format!("{}.{}.{}", b_code, ch, v);
                emitted_vids.insert(vid.clone());
                let orig = penta.get(&vid).map(|p| p.orig.as_str()).unwrap_or("");
                let toks = tokenize_biblical_surface_words(orig);
                if is_ot {
                    em.stats.ot_tokens += toks.len();
                    emit_ot_verse(&mut em, &vid, b_code, &toks, &mh_by_verse, &mh_by_content, &tahot_by_verse, &eng_org, lex, &mh_arg_of, &nsm, &realia);
                } else {
                    em.stats.nt_tokens += toks.len();
                    emit_nt_verse(&mut em, &vid, b_code, ch, v, &toks, &sr_by_verse, &tg_tr, &sr_tagnt, &sr_macula, lex, &mg_arg_of, &nsm, &realia);
                }
            }
        }
    }

    // D5-V2K / SLICE-EKO-V2K-10: Indexar versículos ORG extendidos no presentes en ENG (`PSA.51.20-21`, `PSA.64.11`, etc.)
    let org_tail_keys = collect_missing_org_tail_keys(&mh_by_verse, &emitted_vids);
    for org_vid in &org_tail_keys {
        if let Some(words) = mh_by_verse.get(org_vid) {
            let tahot_words = tahot_by_verse.get(org_vid.as_str());
            em.stats.ot_tokens += words.len();
            for (i, &w) in words.iter().enumerate() {
                let tw_opt = tahot_words.and_then(|tws| tws.get(i));
                let facts = hebrew_facts(w, tw_opt, lex, &mh_arg_of);
                em.row(org_vid, i + 1, &compose_columns(&facts, &nsm, &realia));
            }
        }
    }

    let mut attribution = String::from(
        "# Atribución de fuentes de la Matriz Original de 14 Columnas\n\n\
         Las columnas 4–14 de `obras/biblia/polyglot_matrix/tsv/` se derivan de las siguientes fuentes,\n\
         fijadas por commit y SHA-256 en `sources_manifest.toml` (Ronda 19):\n\n",
    );
    let mut source_hashes = Vec::new();
    for spec in &manifest.sources {
        attribution.push_str(&format!(
            "- **{}** — {} (`{}@{}`, licencia {}). Uso: {}.\n",
            spec.id, spec.attribution, spec.repository, &spec.commit[..12], spec.license, spec.role
        ));
        source_hashes.push((spec.id.clone(), spec.sha256.clone(), spec.license.clone()));
    }
    debug_assert_eq!(verified.len(), manifest.sources.len());

    Ok(BuildOutput {
        index_tsv: em.index,
        residuals_tsv: em.residuals,
        versification_tsv: eng_org.to_tsv(),
        attribution_md: attribution,
        nt_onomasticon_supplement_tsv,
        stats: em.stats,
        source_hashes,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_ot_verse(
    em: &mut Emitter,
    vid: &str,
    book: &str,
    toks: &[String],
    mh_by_verse: &HashMap<String, Vec<&MaculaHebrewWord>>,
    mh_by_content: &HashMap<(String, String), Vec<String>>,
    tahot_by_verse: &HashMap<String, Vec<TahotWord>>,
    eng_org: &EngOrgMap,
    lex: &StrongLexicon14298Index,
    arg_of: &HashMap<String, (String, String)>,
    nsm: &HashMap<String, String>,
    realia: &HashMap<String, String>,
) {
    let keys: Vec<String> = toks.iter().map(|t| hebrew_key(t)).collect();
    let correct_org = VerseRef::parse(vid).map(|r| eng_org.eng_to_org(&r).id()).unwrap_or_else(|| vid.to_string());
    let core_joined = toks
        .iter()
        .zip(&keys)
        .filter(|(t, _)| !is_unpointed_hebrew(t))
        .map(|(_, k)| k.clone())
        .collect::<Vec<_>>()
        .join(" ");
    let mut chosen: Option<String> = None;
    if let Some(refs) = mh_by_content.get(&(book.to_string(), core_joined)) {
        chosen = if refs.iter().any(|r| r == vid) {
            Some(vid.to_string())
        } else if refs.contains(&correct_org) {
            Some(correct_org.clone())
        } else {
            refs.first().cloned()
        };
    }
    if chosen.is_none() {
        let mut best: Option<(usize, String)> = None;
        for cand in [vid.to_string(), correct_org.clone()] {
            if let Some(words) = mh_by_verse.get(&cand) {
                let src: Vec<String> = words.iter().map(|w| hebrew_key(&w.surface())).collect();
                let score = exact_matches(&keys, &src, &needleman_wunsch(&keys, &src));
                if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                    best = Some((score, cand));
                }
            }
        }
        chosen = best.map(|(_, c)| c);
    }
    let Some(chosen_ref) = chosen else {
        for (i, t) in toks.iter().enumerate() {
            em.residual(vid, i + 1, ResidualKind::Unmatched, t, "");
            em.row(vid, i + 1, &residual_columns(ResidualKind::Unmatched));
            em.stats.ot_unannotated += 1;
        }
        return;
    };
    if chosen_ref != correct_org {
        em.residual(vid, 0, ResidualKind::Versification, &format!("COL3={}", chosen_ref), &format!("ENG.VRS={}", correct_org));
        em.stats.versification_verses_ot += 1;
    }
    let words = &mh_by_verse[&chosen_ref];
    let src: Vec<String> = words.iter().map(|w| hebrew_key(&w.surface())).collect();
    let pairs = needleman_wunsch(&keys, &src);
    let mut paired_src: Vec<Option<usize>> = vec![None; toks.len()];
    let mut mismatched: Vec<Option<usize>> = vec![None; toks.len()];
    for (a, b) in &pairs {
        if let (Some(i), Some(j)) = (a, b) {
            if keys[*i] == src[*j] && !keys[*i].is_empty() {
                paired_src[*i] = Some(*j);
            } else {
                mismatched[*i] = Some(*j);
            }
        }
    }
    let tahot_words = tahot_by_verse
        .get(vid)
        .or_else(|| tahot_by_verse.get(&chosen_ref));
    for i in 0..toks.len() {
        let tw_opt = tahot_words.and_then(|tws| tws.get(i));
        if let Some(j) = paired_src[i] {
            let facts = hebrew_facts(words[j], tw_opt, lex, arg_of);
            em.row(vid, i + 1, &compose_columns(&facts, nsm, realia));
        } else if is_unpointed_hebrew(&toks[i]) && i + 1 < toks.len() && paired_src[i + 1].is_some() {
            let j = paired_src[i + 1].unwrap_or(0);
            let mut facts = hebrew_facts(words[j], tw_opt, lex, arg_of);
            facts.sources.push("KETIV".to_string());
            em.residual(vid, i + 1, ResidualKind::KetivQere, &toks[i], &words[j].surface());
            em.row(vid, i + 1, &compose_columns(&facts, nsm, realia));
            em.stats.ketiv_tokens += 1;
        } else {
            let (kind, src_tok) = match mismatched[i] {
                Some(j) => (ResidualKind::SurfaceVariant, words[j].surface()),
                None => (ResidualKind::Unmatched, String::new()),
            };
            em.residual(vid, i + 1, kind, &toks[i], &src_tok);
            em.row(vid, i + 1, &residual_columns(kind));
            em.stats.ot_unannotated += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_nt_verse(
    em: &mut Emitter,
    vid: &str,
    book: &str,
    ch: u16,
    v: u16,
    toks: &[String],
    sr_by_verse: &HashMap<String, Vec<&SrToken>>,
    tg_tr: &HashMap<String, Vec<&TagntToken>>,
    sr_tagnt: &HashMap<(String, usize), &TagntToken>,
    sr_macula: &HashMap<(String, usize), &MaculaGreekToken>,
    lex: &StrongLexicon14298Index,
    arg_of: &HashMap<String, (String, String)>,
    nsm: &HashMap<String, String>,
    realia: &HashMap<String, String>,
) {
    let keys: Vec<String> = toks.iter().map(|t| greek_key(t)).collect();
    let vref = |vv: u16| format!("{}.{}.{}", book, ch, vv);
    let mut windows: Vec<Vec<String>> = vec![vec![vid.to_string()]];
    windows.push(vec![vid.to_string(), vref(v + 1)]);
    if v > 1 {
        windows.push(vec![vref(v - 1), vid.to_string()]);
    }
    windows.push(vec![vid.to_string(), vref(v + 1), vref(v + 2)]);
    type SrTokenSeq<'a> = (String, usize, &'a SrToken);
    type BestWindowMatch<'a> = (usize, Vec<String>, Vec<SrTokenSeq<'a>>);
    let mut best: Option<BestWindowMatch<'_>> = None;
    for w in windows {
        if !w.iter().all(|r| sr_by_verse.contains_key(r)) {
            continue;
        }
        let seq: Vec<SrTokenSeq<'_>> = w
            .iter()
            .flat_map(|r| sr_by_verse[r].iter().enumerate().map(move |(k, t)| (r.clone(), k, *t)))
            .collect();
        let src: Vec<String> = seq.iter().map(|(_, _, t)| greek_key(&t.modern)).collect();
        let score = exact_matches(&keys, &src, &needleman_wunsch(&keys, &src));
        if best.as_ref().map(|(s, _, _)| score > *s).unwrap_or(true) {
            best = Some((score, w, seq));
        }
    }
    match best {
        Some((_, window, seq)) => {
            if window.len() != 1 || window[0] != vid {
                em.residual(vid, 0, ResidualKind::Versification, &format!("COL3={}", window.join("+")), &format!("SR={}", vid));
                em.stats.versification_verses_nt += 1;
            }
            let src: Vec<String> = seq.iter().map(|(_, _, t)| greek_key(&t.modern)).collect();
            let pairs = needleman_wunsch(&keys, &src);
            let mut paired: Vec<Option<usize>> = vec![None; toks.len()];
            let mut mismatched: Vec<Option<usize>> = vec![None; toks.len()];
            for (a, b) in &pairs {
                if let (Some(i), Some(j)) = (a, b) {
                    if keys[*i] == src[*j] && !keys[*i].is_empty() { paired[*i] = Some(*j) } else { mismatched[*i] = Some(*j) }
                }
            }
            for i in 0..toks.len() {
                if let Some(j) = paired[i] {
                    let (sr_ref, k, s) = &seq[j];
                    let t = sr_tagnt.get(&(sr_ref.clone(), *k)).copied();
                    let m = sr_macula.get(&(sr_ref.clone(), *k)).copied();
                    let facts = greek_facts(s, t, m, lex, arg_of);
                    em.stats.nt_sr_tokens += 1;
                    if t.map(|x| !x.spanish.trim().is_empty()).unwrap_or(false) {
                        em.stats.nt_tagnt_spanish_tokens += 1;
                    }
                    if m.is_some() {
                        em.stats.nt_macula_tokens += 1;
                    }
                    em.row(vid, i + 1, &compose_columns(&facts, nsm, realia));
                } else {
                    let (kind, src_tok) = match mismatched[i] {
                        Some(j) => (ResidualKind::SurfaceVariant, seq[j].2.modern.clone()),
                        None => (ResidualKind::Unmatched, String::new()),
                    };
                    em.residual(vid, i + 1, kind, &toks[i], &src_tok);
                    em.row(vid, i + 1, &residual_columns(kind));
                    em.stats.nt_unannotated += 1;
                }
            }
        }
        None => {
            let tr_rows: Vec<&TagntToken> = tg_tr.get(vid).cloned().unwrap_or_default();
            let src: Vec<String> = tr_rows.iter().map(|t| greek_key(&t.greek)).collect();
            let pairs = needleman_wunsch(&keys, &src);
            let mut paired: Vec<Option<usize>> = vec![None; toks.len()];
            for (a, b) in &pairs {
                if let (Some(i), Some(j)) = (a, b)
                    && keys[*i] == src[*j]
                    && !keys[*i].is_empty()
                {
                    paired[*i] = Some(*j);
                }
            }
            for i in 0..toks.len() {
                if let Some(j) = paired[i] {
                    em.residual(vid, i + 1, ResidualKind::TrSupplement, &toks[i], &tr_rows[j].greek);
                    em.row(vid, i + 1, &compose_columns(&tr_facts(tr_rows[j], lex), nsm, realia));
                    em.stats.tr_tokens += 1;
                } else {
                    em.residual(vid, i + 1, ResidualKind::Unmatched, &toks[i], "");
                    em.row(vid, i + 1, &residual_columns(ResidualKind::Unmatched));
                    em.stats.nt_unannotated += 1;
                }
            }
        }
    }
}

pub fn report_json(out: &BuildOutput, index_sha256: &str) -> serde_json::Value {
    let s = &out.stats;
    serde_json::json!({
        "generated_by": "cargo run -p xtask --release -- build-annotation-index (Ronda 19)",
        "index_rel_path": INDEX_REL_PATH,
        "index_sha256": index_sha256,
        "residuals_sha256": sha256_hex(out.residuals_tsv.as_bytes()),
        "sources": out.source_hashes.iter().map(|(id, sha, lic)| serde_json::json!({"id": id, "sha256": sha, "license": lic})).collect::<Vec<_>>(),
        "totals": {
            "ot_tokens": s.ot_tokens,
            "nt_tokens": s.nt_tokens,
            "ot_unannotated": s.ot_unannotated,
            "nt_unannotated": s.nt_unannotated,
            "ketiv_tokens": s.ketiv_tokens,
            "tahot_qere_ketiv_rows": s.tahot_qere_ketiv_rows,
            "tr_supplement_tokens": s.tr_tokens,
            "versification_verses_ot": s.versification_verses_ot,
            "versification_verses_nt": s.versification_verses_nt,
            "nt_sr_tokens": s.nt_sr_tokens,
            "nt_tagnt_spanish_tokens": s.nt_tagnt_spanish_tokens,
            "nt_macula_tokens": s.nt_macula_tokens
        },
        "ratios": {
            "ot_unannotated": s.ot_unannotated_ratio(),
            "nt_unannotated": s.nt_unannotated_ratio(),
            "nt_tagnt_spanish": s.nt_tagnt_spanish_ratio(),
            "ot_ketiv": s.ot_ketiv_ratio()
        },
        "thresholds": {
            "max_ot_unannotated": MAX_OT_UNANNOTATED_RATIO,
            "max_nt_unannotated": MAX_NT_UNANNOTATED_RATIO,
            "min_nt_tagnt_spanish": MIN_NT_TAGNT_SPANISH_RATIO,
            "max_ot_ketiv": MAX_OT_KETIV_RATIO,
            "pass": check_thresholds(s).is_ok()
        },
        "residuals_by_kind": s.residuals_by_kind
    })
}

/// Escribe los artefactos versionados y devuelve el SHA-256 del índice comprimido.
pub fn write_outputs(root: &Path, out: &BuildOutput) -> Result<String, String> {
    let dir = root.join("obras/biblia/original_matrix");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let compressed = zstd::encode_all(out.index_tsv.as_bytes(), 19).map_err(|e| e.to_string())?;
    let sha = sha256_hex(&compressed);
    fs::write(root.join(INDEX_REL_PATH), &compressed).map_err(|e| e.to_string())?;
    fs::write(root.join(RESIDUALS_REL_PATH), &out.residuals_tsv).map_err(|e| e.to_string())?;
    fs::write(root.join(VERSIFICATION_REL_PATH), &out.versification_tsv).map_err(|e| e.to_string())?;
    fs::write(root.join(ATTRIBUTION_REL_PATH), &out.attribution_md).map_err(|e| e.to_string())?;
    let supp_path = root.join(NT_ONOMASTICON_SUPPLEMENT_REL_PATH);
    if let Some(parent) = supp_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&supp_path, &out.nt_onomasticon_supplement_tsv).map_err(|e| e.to_string())?;
    let report = serde_json::to_string_pretty(&report_json(out, &sha)).map_err(|e| e.to_string())?;
    fs::write(root.join(REPORT_REL_PATH), report + "\n").map_err(|e| e.to_string())?;
    Ok(sha)
}

/// Reconstruye el índice desde las fuentes en caché y lo compara con el versionado (0 diferencias exigidas).
pub fn verify_annotation_index(root: &Path) -> Result<BuildStats, String> {
    let out = build_annotation_index(root)?;
    let committed = fs::read(root.join(INDEX_REL_PATH)).map_err(|e| format!("{}: {}", INDEX_REL_PATH, e))?;
    let text = String::from_utf8(zstd::decode_all(committed.as_slice()).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    if text != out.index_tsv {
        let line = text
            .lines()
            .zip(out.index_tsv.lines())
            .position(|(a, b)| a != b)
            .map(|n| n + 1)
            .unwrap_or(0);
        return Err(format!("annotation_index difiere de las fuentes (primera línea distinta: {})", line));
    }
    let residuals = fs::read_to_string(root.join(RESIDUALS_REL_PATH)).map_err(|e| e.to_string())?;
    if residuals != out.residuals_tsv {
        return Err("alignment_residuals.tsv difiere de la reconstrucción desde las fuentes".to_string());
    }
    let supp = fs::read_to_string(root.join(NT_ONOMASTICON_SUPPLEMENT_REL_PATH))
        .map_err(|e| format!("{}: {}", NT_ONOMASTICON_SUPPLEMENT_REL_PATH, e))?;
    if supp != out.nt_onomasticon_supplement_tsv {
        return Err("biblical_onomasticon_nt_supplement.tsv difiere de la reconstrucción desde las fuentes".to_string());
    }
    check_thresholds(&out.stats)?;
    Ok(out.stats)
}

fn print_stats(s: &BuildStats) {
    println!("  AT: {} tokens, {} sin anotar ({:.3}%), {} Ketiv ({:.3}%; TAHOT Q(K) = {}), {} versos con versificación desplazada",
        s.ot_tokens, s.ot_unannotated, 100.0 * s.ot_unannotated_ratio(), s.ketiv_tokens, 100.0 * s.ot_ketiv_ratio(), s.tahot_qere_ketiv_rows, s.versification_verses_ot);
    println!("  NT: {} tokens, {} sin anotar ({:.3}%), {} SR, {} TR, español TAGNT {:.2}%, MACULA {} tokens, {} versos con ventana",
        s.nt_tokens, s.nt_unannotated, 100.0 * s.nt_unannotated_ratio(), s.nt_sr_tokens, s.tr_tokens, 100.0 * s.nt_tagnt_spanish_ratio(), s.nt_macula_tokens, s.versification_verses_nt);
    println!("  Residuos: {:?}", s.residuals_by_kind);
}

pub fn run_cli_build_annotation_index() {
    let root = editorial_core::language::resolve_workspace_root();
    let out = match build_annotation_index(&root) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("Error en build-annotation-index: {}", e);
            std::process::exit(1);
        }
    };
    match write_outputs(&root, &out) {
        Ok(sha) => println!("  annotation_index_v1.tsv.zst escrito (SHA-256 {})", sha),
        Err(e) => {
            eprintln!("Error escribiendo artefactos: {}", e);
            std::process::exit(1);
        }
    }
    print_stats(&out.stats);
    if let Err(e) = check_thresholds(&out.stats) {
        eprintln!("COMPUERTA DE UMBRALES INCUMPLIDA: {}", e);
        std::process::exit(2);
    }
}

pub fn run_cli_verify_annotation_index() {
    let root = editorial_core::language::resolve_workspace_root();
    match verify_annotation_index(&root) {
        Ok(stats) => {
            print_stats(&stats);
            println!("  [OK] annotation_index idéntico a la reconstrucción exhaustiva desde las fuentes.");
        }
        Err(e) => {
            eprintln!("Error en verify-annotation-index: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use editorial_core::source_annotations::parse_macula_greek_tsv;

    #[test]
    fn frames_register_hebrew_and_greek_arguments() {
        let mut m = HashMap::new();
        register_frame("A0:010010010031; A1:010010010052;010010010072;", "o010010010021", &mut m);
        assert_eq!(m.get("010010010031"), Some(&("A0".to_string(), "o010010010021".to_string())));
        assert_eq!(m.get("010010010072"), Some(&("A1".to_string(), "o010010010021".to_string())));
        register_frame("A0:n40001002001 A1:n40001002004", "n40001002002", &mut m);
        assert_eq!(m.get("40001002004").map(|x| x.0.as_str()), Some("A1"));
    }

    #[test]
    fn robinson_grammar_gives_mood_and_voice() {
        assert_eq!(robinson_mood_voice("V-2AAI-3S"), ("indicative", "active"));
        assert_eq!(robinson_mood_voice("V-PNM-2P"), ("imperative", ""));
        assert_eq!(robinson_mood_voice("N-NSM"), ("", ""));
    }

    #[test]
    fn greek_facts_prefer_tagnt_spanish_and_mark_lemma_fallback() {
        let sr = parse_sr_tsv(include_str!("../../../tests/fixtures/source_excerpts/sr_mat_1_1-2.tsv")).unwrap();
        let tg = parse_tagnt(include_str!("../../../tests/fixtures/source_excerpts/tagnt_mat_1_1-2.txt")).unwrap();
        let mg = parse_macula_greek_tsv(include_str!("../../../tests/fixtures/source_excerpts/macula_greek_mat_1_1-2.tsv")).unwrap();
        let lex = load_strong_lexicon_14298(None);
        let args = HashMap::new();
        let f = greek_facts(&sr[0], Some(&tg[0]), Some(&mg[0]), lex, &args);
        assert_eq!(f.strong, "G0976");
        assert_eq!(f.gloss_es, "Libro");
        assert_eq!(f.domain, "LN:33.38");
        assert_eq!(f.sources, vec!["SR", "TAGNT", "MACULA"]);
        let g = greek_facts(&sr[0], None, None, lex, &args);
        assert!(g.sources.contains(&"LEMMA".to_string()));
        assert!(!g.gloss_es.is_empty());
    }

    #[test]
    fn thresholds_reject_excess_residuals() {
        let ok = BuildStats { ot_tokens: 1000, ot_unannotated: 5, nt_tokens: 1000, nt_unannotated: 2, nt_sr_tokens: 1000, nt_tagnt_spanish_tokens: 960, ketiv_tokens: 4, ..Default::default() };
        assert!(check_thresholds(&ok).is_ok());
        let bad = BuildStats { ot_unannotated: 50, ..ok.clone() };
        assert!(check_thresholds(&bad).unwrap_err().contains("AT sin anotar"));
        let bad_es = BuildStats { nt_tagnt_spanish_tokens: 900, ..ok };
        assert!(check_thresholds(&bad_es).unwrap_err().contains("TAGNT"));
    }

    #[test]
    fn collects_missing_org_tail_keys_in_canonical_order() {
        let mut mh: HashMap<String, usize> = HashMap::new();
        mh.insert("GEN.1.1".to_string(), 1);
        mh.insert("PSA.51.20".to_string(), 1);
        mh.insert("PSA.51.21".to_string(), 1);
        mh.insert("PSA.64.11".to_string(), 1);
        let mut emitted = std::collections::HashSet::new();
        emitted.insert("GEN.1.1".to_string());
        let missing = collect_missing_org_tail_keys(&mh, &emitted);
        assert_eq!(
            missing,
            vec![
                "PSA.51.20".to_string(),
                "PSA.51.21".to_string(),
                "PSA.64.11".to_string(),
            ]
        );
    }

    #[test]
    fn two_pass_consensus_repairs_4_corrupt_nt_strongs_and_builds_supplement() {
        use editorial_core::source_annotations::{MaculaGreekToken, SrToken, TagntToken};
        let lex = load_strong_lexicon_14298(None);
        let args = HashMap::new();

        let mk_sr = |book: &str, ch: u16, v: u16, modern: &str, lemma: &str, esn: u32| SrToken {
            book: book.to_string(),
            chapter: ch,
            verse: v,
            modern: modern.to_string(),
            lemma: lemma.to_string(),
            esn,
            role: "N".to_string(),
            morph: "....GMS".to_string(),
        };
        let mk_mg = |book: &str, ch: u16, v: u16, text: &str, lemma: &str, strong: u32, morph: &str, ln: &str, english: &str| MaculaGreekToken {
            xml_id: format!("n{}1", book),
            book: book.to_string(),
            chapter: ch,
            verse: v,
            word: 1,
            role: "".to_string(),
            english: english.to_string(),
            text: text.to_string(),
            lemma: lemma.to_string(),
            strong,
            morph: morph.to_string(),
            mood: "".to_string(),
            voice: "".to_string(),
            ln: ln.to_string(),
            frame: "".to_string(),
            subjref: "".to_string(),
            referent: "".to_string(),
        };
        let mk_tg = |book: &str, ch: u16, v: u16, greek: &str, lemma: &str, strong: u32, grammar: &str, english: &str, spanish: &str| TagntToken {
            book: book.to_string(),
            chapter: ch,
            verse: v,
            word: 1,
            kind: "NO".to_string(),
            greek: greek.to_string(),
            english: english.to_string(),
            strong,
            grammar: grammar.to_string(),
            lemma: lemma.to_string(),
            editions: "NA28".to_string(),
            spanish: spanish.to_string(),
        };

        let admin_sr = mk_sr("LUK", 3, 33, "Ἀδμὶν,", "Ἀδμίν", 955);
        let admin_mg = mk_mg("LUK", 3, 33, "Ἀδμὶν", "Ἀδμίν", 689, "N-PRI", "93.13", "admin");
        let admin_tg = mk_tg("LUK", 3, 33, "Ἀδμὶν", "Ἀδμίν", 6002, "N-GSM-P", "of Admin", "Admín");
        let admin_f = greek_facts(&admin_sr, Some(&admin_tg), Some(&admin_mg), lex, &args);
        assert_eq!(admin_f.strong, "G0689");
        assert_eq!(admin_f.gloss_es, "Admín");
        assert!(admin_f.morph.contains("N-PRI"));

        let arni_sr = mk_sr("LUK", 3, 33, "Ἀρνὶ,", "Ἀρνί", 7205);
        let arni_mg = mk_mg("LUK", 3, 33, "Ἀρνὶ", "Ἀρνί", 0, "N-PRI", "93.41", "Ram");
        let arni_tg = mk_tg("LUK", 3, 33, "Ἀρνὶ", "Ἀρνί", 6095, "N-GSM-P", "of Arni", "Arní");
        let arni_f = greek_facts(&arni_sr, Some(&arni_tg), Some(&arni_mg), lex, &args);
        assert_eq!(arni_f.strong, "G6095");
        assert_eq!(arni_f.gloss_es, "Arní");

        let areios_sr = mk_sr("ACT", 17, 19, "Ἄρειον", "Ἄρειος", 6965);
        let areios_mg = mk_mg("ACT", 17, 19, "Ἄρειον", "Ἄρειος", 697, "N-ASM", "11.81 93.412", "areopagus");
        let areios_tg = mk_tg("ACT", 17, 19, "Ἄρειον", "Ἄρειος", 697, "N-ASM-L", "Ares", "Areo");
        let areios_f = greek_facts(&areios_sr, Some(&areios_tg), Some(&areios_mg), lex, &args);
        assert_eq!(areios_f.strong, "G0697");
        assert_eq!(areios_f.gloss_es, "Areo");

        let titius_sr = mk_sr("ACT", 18, 7, "Τιτίου", "Τίτιος", 51015);
        let titius_mg = mk_mg("ACT", 18, 7, "Τιτίου", "Τίτιος", 2459, "N-GSM", "93.363", "Titius");
        let titius_tg = mk_tg("ACT", 18, 7, "Τιτίου", "Τίτιος", 6084, "N-GSM-P", "Titius", "Tito");
        let titius_f = greek_facts(&titius_sr, Some(&titius_tg), Some(&titius_mg), lex, &args);
        assert_eq!(titius_f.strong, "G2459");
        assert_eq!(titius_f.gloss_es, "Tito");

        let gal_mg = mk_mg("LUK", 2, 4, "Γαλιλαίας", "Γαλιλαία", 1056, "N-GSF", "93.444a", "Galilee");
        let gal_tg = mk_tg("LUK", 2, 4, "Γαλιλαίας", "Γαλιλαία", 1056, "N-GSF-L", "Galilee", "Galilea");
        let tsv = build_nt_onomasticon_supplement_tsv(&[arni_mg, gal_mg], &[arni_tg, gal_tg]);
        assert!(tsv.contains("ONO-NT-P-G6095\tPERSON\tG6095\tArní\tRam\tἈρνί\t93.41\tLUK.3.33"));
        assert!(tsv.contains("ONO-NT-L-G1056\tPLACE_OR_GENTILIC\tG1056\tGalilea\tGalilee\tΓαλιλαία\t93.444a\tLUK.2.4"));
    }
}

