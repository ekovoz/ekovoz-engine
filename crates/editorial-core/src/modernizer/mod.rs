//! Modernizador Diacrónico en 3 Niveles (`45% Pass-Through`, `30% WFST`, `25% Reescritura Anclada`, `Decisión 28C`)
//! y Ley del Núcleo Vivo Intergeneracional Siglo XXI (`AoA <= 11`, `MDD <= 2.6`, `L in [80, 88]`, `Decisión 3C, 21C`).

pub mod diachronic_inducer;
pub mod dual_anchor_factory;
pub mod metrology_nsm;
pub mod spanish_morph_and_wsd;
pub mod spanish_np_agreement_and_mattr;

pub use diachronic_inducer::{
    apply_bimodal_register_delta, apply_multilingual_diachronic_fst, build_bimodal_register_deltas,
    build_dual_register_spanish_verse_pair, compute_analytical_intergenerational_metrics,
    compute_cross_branch_dlm_metrics, count_spanish_syllables,
    format_classic_dignified_spanish, induce_diachronic_archaic_to_modern_pairs,
    modernize_1909_spanish_to_contemporary_21, modernize_corpus_and_emit_register_audit,
    modernize_tier1_classical_verse_with_induced_fst, BimodalRegisterDelta,
    CorpusRegisterAuditReport, DualRegisterVersePair, InducedDiachronicRule,
};
pub use dual_anchor_factory::{
    apply_tetragrammaton_reverential_spanish, canonical_262_igc_rules,
    is_kripkean_metalinguistic_theonym_verse, restructure_spanish_hypotactic_clauses_with_matrix,
    row_col05_has_kripkean_compound_theonym, row_col05_has_tetragrammaton,
    DualAnchorBatchLedgerRecord, DualAnchorEightLocksVerdict, DualAnchorPericopeBatch,
    DualAnchorPericopeBatchCompiler, DualAnchorVerseInput, MAX_PERICOPE_BATCH_VERSES,
    MIN_MODERNIZER_MATTR_50, ModernizationResumableLedger, ModernizedVerseOutput,
};
pub use metrology_nsm::{
    build_nsm_realia_metrology_lexicon, canonical_24_biblical_metrology_units,
    export_nsm_realia_metrology_json, BiblicalMetrologyEntry, CulturalGlossShardEntry,
    NsmRealiaMetrologyLexicon, RealiaShardEntry,
};
pub(crate) use spanish_morph_and_wsd::lookup_exact_archaic_verb_or_lexeme;
pub use spanish_morph_and_wsd::{
    attach_enclitic_with_rae_tilde, invert_spanish_postverbal_enclitic_token,
    is_contextual_proper_noun, normalize_pre1999_spanish_ui_diphthong_tilde,
    starts_with_spanish_vocalic_i_sound, syllabify_spanish_chars,
    transduce_archaic_2pl_or_future_subjunctive, transduce_future_subjunctive_in_si_protasis,
};
pub use spanish_np_agreement_and_mattr::{
    classify_spanish_noun_features, compute_greenberg_continuous_mattr_floor,
    disambiguate_spanish_archaic_sense_with_matrix,
    enforce_spanish_np_concordance_and_siglo_xxi_idioms, normalize_spanish_divine_name_contractions,
    replace_whole_spanish_word_preserving_case, try_fuse_spanish_analytical_future_tmesis,
    ConcordGender, GramNumber, SpanishNounFeatures,
};

use crate::bible_constants::*;
use crate::enforces_here;
use crate::polyglot::ensure_canonical_indices_part2;
use serde::{Deserialize, Serialize};
use std::path::Path;

enforces_here!("REQ-BIB-006", "3C", "21C", "28C");

pub const MODERNIZER_LEXICAL_MATRIX_64: &[(&str, &str, f64, f64)] = &[
    ("crió", "creó", 3.2, 0.2),
    ("Crió", "Creó", 3.2, 0.2),
    ("fué", "fue", 1.8, 0.1),
    ("Fué", "Fue", 1.8, 0.1),
    ("vió", "vio", 1.8, 0.1),
    ("Vió", "Vio", 1.8, 0.1),
    ("dió", "dio", 1.8, 0.1),
    ("Dió", "Dio", 1.8, 0.1),
    ("simiente", "semilla", 3.8, 0.3),
    ("vosotros", "ustedes", 2.9, 0.3),
    ("vuestro", "su", 2.5, 0.2),
    ("vuestra", "su", 2.5, 0.2),
    ("habéis", "han", 3.1, 0.3),
    ("sois", "son", 2.8, 0.2),
    ("empero", "sin embargo", 4.1, 0.5),
    ("menester", "necesario", 3.9, 0.4),
];

/// Nivel de triaje diacrónico para rejuvenecer Biblias clásicas de dominio público (`Decisión 28C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiachronicTriageTier {
    Tier1PassThrough45Pct,
    Tier2WfstMorphLex30Pct,
    Tier3AnchoredSyntaxRewrite25Pct,
}

/// Métricas psico-lingüísticas y sintácticas del Núcleo Vivo Intergeneracional (`Decisión 21C`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntergenerationalReadabilityMetrics {
    pub estimated_aoa_years: f64,
    pub lexical_prevalence: f64,
    pub mean_dependency_distance_mdd: f64,
    pub eipen_readability_l: f64,
    pub assigned_tier: DiachronicTriageTier,
    pub modernized_text: String,
}

impl IntergenerationalReadabilityMetrics {
    /// Verifica que el versículo cumpla simultáneamente las 4 cotas de la Ley del Núcleo Vivo Intergeneracional (`21C`).
    pub fn satisfies_intergenerational_law(&self) -> bool {
        self.estimated_aoa_years <= MAX_INTERGENERATIONAL_AOA_YEARS
            && self.lexical_prevalence >= MIN_LEXICAL_PREVALENCE
            && self.mean_dependency_distance_mdd <= MAX_MEAN_DEPENDENCY_DISTANCE
            && (MIN_EIPEN_READABILITY_L..=MAX_EIPEN_READABILITY_L)
                .contains(&self.eipen_readability_l)
    }
}

#[inline]
fn is_nominal_sed_preceding_word(prev_lower: &str) -> bool {
    matches!(
        prev_lower,
        "tener"
            | "tengo"
            | "tienes"
            | "tiene"
            | "tenemos"
            | "tienen"
            | "tenía"
            | "tenían"
            | "teniendo"
            | "tuvo"
            | "tuvieron"
            | "tuve"
            | "tuviste"
            | "tuvimos"
            | "tuviere"
            | "tenga"
            | "tengas"
            | "tengan"
            | "tengamos"
            | "tendrá"
            | "tendrán"
            | "tendré"
            | "tendrás"
            | "tendremos"
            | "habrá"
            | "hambre"
            | "de"
            | "con"
            | "por"
            | "sin"
            | "ni"
            | "la"
            | "mi"
            | "tu"
            | "su"
            | "nuestra"
            | "vuestra"
            | "mucha"
            | "gran"
            | "toda"
            | "más"
            | "ardiente"
            | "apagar"
            | "saciar"
            | "padecer"
            | "padece"
            | "padeciendo"
            | "sufriendo"
            | "murió"
            | "morir"
            | "morirán"
            | "mueren"
            | "allí"
            | "aquí"
    )
}

#[inline]
fn is_2pl_spanish_verb_core(word_lower: &str) -> bool {
    if matches!(
        word_lower,
        "sois"
            | "seáis"
            | "estáis"
            | "estéis"
            | "vais"
            | "vayáis"
            | "habéis"
            | "hayáis"
            | "dais"
            | "deis"
            | "veis"
            | "veáis"
            | "oís"
            | "oigáis"
            | "decís"
            | "digáis"
            | "venís"
            | "vengáis"
            | "salís"
            | "salgáis"
    ) {
        return true;
    }
    word_lower.ends_with("áis")
        || (word_lower.ends_with("éis") && !matches!(word_lower, "seis" | "dieciséis" | "veintiséis"))
        || (word_lower.ends_with("ís")
            && word_lower.chars().count() >= 4
            && !matches!(word_lower, "país" | "anís" | "parís" | "luís" | "gris"))
        || word_lower.ends_with("asteis")
        || word_lower.ends_with("isteis")
        || word_lower.ends_with("ísteis")
        || word_lower.ends_with("abais")
        || word_lower.ends_with("íais")
        || word_lower.ends_with("réis")
        || word_lower.ends_with("areis")
        || word_lower.ends_with("iereis")
        || word_lower.ends_with("aseis")
        || word_lower.ends_with("ieseis")
        || word_lower.ends_with("arais")
        || word_lower.ends_with("ierais")
}

fn strip_rv1909_circumflexes_and_canon(text: &str) -> String {
    let mut s = text
        .replace("Châm", "Cam")
        .replace("CHÂM", "CAM")
        .replace("Nachôr", "Nacor")
        .replace("NACHÔR", "NACOR");
    if s.chars().any(|c| matches!(c, 'â' | 'ê' | 'î' | 'ô' | 'û' | 'Â' | 'Ê' | 'Î' | 'Ô' | 'Û')) {
        let mut out = String::with_capacity(s.len());
        for c in s.chars() {
            out.push(match c {
                'â' => 'a',
                'ê' => 'e',
                'î' => 'i',
                'ô' => 'o',
                'û' => 'u',
                'Â' => 'A',
                'Ê' => 'E',
                'Î' => 'I',
                'Ô' => 'O',
                'Û' => 'U',
                other => other,
            });
        }
        s = out;
    }
    s
}

/// Transductor FST Diacrónico Español de 4 Etapas (`RV1909 -> Español Intergeneracional Siglo XXI`,
/// `Bollmann NAACL 2019` + `Mohri et al. 2002` + `RAE 2010 §§ 2.2, 4.1.2` + `NGLE § 47.8`, `D4-V2F`).
pub fn modernize_spanish_rv1909_to_siglo_xxi_fst(archaic_text: &str) -> String {
    let mut text = archaic_text.to_string();

    const PHRASE_RULES: &[(&str, &str)] = &[
        (
            "Bienaventurados los pobres en espíritu",
            "Dichosos los que reconocen su necesidad de Dios",
        ),
        ("Bienaventurados ", "Dichosos "),
        ("bienaventurados ", "dichosos "),
        ("reptil de ánima viviente", "seres vivientes"),
        ("ánima viviente", "ser viviente"),
        ("había Dios criado", "había Dios creado"),
        ("fueron criados", "fueron creados"),
        ("he criado", "he creado"),
        ("Adquirido he", "He adquirido"),
        ("perdonándoos los unos", "perdonándose los unos"),
        ("Sufriéndoos los unos", "Soportándose los unos"),
        (" os lo ", " se lo "),
        (" os la ", " se la "),
        (" os los ", " se los "),
        (" os las ", " se las "),
        ("sobre la haz del abismo", "sobre la superficie del abismo"),
        ("Sobre la haz del abismo", "Sobre la superficie del abismo"),
        (
            "sobre la haz de las aguas",
            "sobre la superficie de las aguas",
        ),
        (
            "Sobre la haz de las aguas",
            "Sobre la superficie de las aguas",
        ),
        (
            "sobre la haz de toda la tierra",
            "sobre la superficie de toda la tierra",
        ),
        (
            "Sobre la haz de toda la tierra",
            "Sobre la superficie de toda la tierra",
        ),
        (
            "sobre la haz de la tierra",
            "sobre la superficie de la tierra",
        ),
        (
            "Sobre la haz de la tierra",
            "Sobre la superficie de la tierra",
        ),
        (
            "la haz de toda la tierra",
            "la superficie de toda la tierra",
        ),
        ("la haz de la tierra", "la superficie de la tierra"),
        ("la haz del abismo", "la superficie del abismo"),
        ("la haz de las aguas", "la superficie de las aguas"),
        ("según su género", "según su especie"),
        ("Según su género", "Según su especie"),
        ("según su naturaleza", "según su especie"),
        ("Según su naturaleza", "Según su especie"),
        ("allegarse ha a su mujer", "se unirá a su mujer"),
        ("allegarse ha", "se unirá"),
        ("acordarme he", "me acordaré"),
        ("verlo he", "lo veré"),
        ("esconderme he", "me esconderé"),
        ("seros ha", "les será"),
        ("Seros ha", "Les será"),
        ("multiplicaros he", "los multiplicaré"),
        ("Multiplicaros he", "Los multiplicaré"),
        ("multiplicaré en gran manera", "multiplicaré mucho"),
        ("daros he", "les daré"),
        ("Daros he", "Les daré"),
        ("darte he", "te daré"),
        ("Darte he", "Te daré"),
        ("haceros he", "los haré"),
        ("Haceros he", "Los haré"),
        ("hacerte he", "te haré"),
        ("Hacerte he", "Te haré"),
        ("poneros he", "los pondré"),
        ("ponerte he", "te pondré"),
        ("bendeciros he", "los bendeciré"),
        ("bendecirte he", "te bendeciré"),
        ("guardarte he", "te guardaré"),
        ("librarte he", "te libraré"),
        ("entregaros he", "los entregaré"),
        ("enviaros he", "les enviaré"),
        ("hablaros he", "les hablaré"),
        ("No os afanéis", "No se afanen"),
        ("no os afanéis", "no se afanen"),
        ("No os ", "No se "),
        ("no os ", "no se "),
        ("Y HE AQUÍ que ", "Y miren que "),
        ("Y HE AQUÍ,", "Y miren,"),
        ("Y HE AQUÍ ", "Y miren, "),
        ("Y HE aquí que ", "Y miren que "),
        ("Y HE aquí,", "Y miren,"),
        ("Y HE aquí ", "Y miren, "),
        ("HE AQUÍ que ", "Miren que "),
        ("HE AQUÍ,", "Miren,"),
        ("HE AQUÍ ", "Miren, "),
        ("HE aquí que ", "Miren que "),
        ("HE aquí,", "Miren,"),
        ("HE aquí ", "Miren, "),
        ("He aquí,", "Miren,"),
        ("he aquí,", "miren,"),
        ("He aquí ", "Miren "),
        ("he aquí ", "miren "),
        ("Y FUÉ ", "Y fue "),
        ("Y FUÍ ", "Y fui "),
        ("FUÉ ", "Fue "),
        ("FUÍ ", "Fui "),
        ("hase ", "se ha "),
        ("Hase ", "Se ha "),
        ("háse ", "se ha "),
        ("Háse ", "Se ha "),
        ("habíase ", "se había "),
        ("Habíase ", "Se había "),
        ("Fructificad y multiplicad", "Den fruto y multiplíquense"),
        ("fructificad y multiplicad", "den fruto y multiplíquense"),
        (
            "Mas vosotros fructificad y multiplicad",
            "Pero ustedes den fruto y multiplíquense",
        ),
        (
            "mas vosotros fructificad y multiplicad",
            "pero ustedes den fruto y multiplíquense",
        ),
        ("y henchid la tierra", "y llenen la tierra"),
        ("é henchid la tierra", "y llenen la tierra"),
        ("e henchid la tierra", "y llenen la tierra"),
        ("y henchid las aguas", "y llenen las aguas"),
        ("y señoread en", "y gobiernen sobre"),
        ("sojuzgadla", "sométanla"),
        ("por cuanto", "porque"),
        ("Por cuanto", "Porque"),
        ("EMPERO ", "Pero "),
        ("EMPERO", "Pero"),
        ("empero", "sin embargo"),
        ("Empero", "Sin embargo"),
        ("Y ACONTECIÓ que", "Y sucedió que"),
        ("Y ACONTECIÓ ", "Y sucedió "),
        ("ACONTECIÓ ", "Sucedió "),
        ("Y aconteció que,", "Y sucedió que,"),
        ("Y aconteció que", "Y sucedió que"),
        ("y aconteció que", "y sucedió que"),
        ("Y aconteció ", "Y sucedió "),
        ("y aconteció ", "y sucedió "),
        ("Aconteció que", "Sucedió que"),
        ("Aconteció ", "Sucedió "),
        ("en saliendo yo de contigo", "al salir yo de tu presencia"),
        ("saliendo yo de contigo", "al salir yo de tu presencia"),
        ("de contigo", "de tu presencia"),
        ("de con Faraón", "de la presencia del Faraón"),
        ("de con el Faraón", "de la presencia del Faraón"),
        ("salió de con ", "salió de la presencia de "),
        ("subió Dios de con ", "subió Dios del lado de "),
        ("descendió de con ", "se apartó de junto a "),
        ("vuelva hoy de con ", "aparte hoy de seguir a "),
        ("apartado de con ", "apartado del lado de "),
        ("de con ", "del lado de "),
        ("las diversas suertes de moscas", "los enjambres de moscas"),
        ("diversas suertes de", "diversas clases de"),
        ("mujer virtuosa", "mujer ejemplar"),
        ("Mujer virtuosa", "Mujer ejemplar"),
        ("Si fuere Dios conmigo", "Si está Dios conmigo"),
        ("si fuere Dios conmigo", "si está Dios conmigo"),
        (
            "y si volviere en paz a casa de mi padre",
            "y si vuelvo en paz a casa de mi padre",
        ),
        (
            "y si volviere en paz á casa de mi padre",
            "y si vuelvo en paz a casa de mi padre",
        ),
    ];

    text = strip_rv1909_circumflexes_and_canon(&text);

    for &(old_p, new_p) in PHRASE_RULES {
        if text.contains(old_p) {
            text = text.replace(old_p, new_p);
        }
    }

    let raw_words: Vec<&str> = text.split_whitespace().collect();
    let mut out_tokens: Vec<String> = Vec::with_capacity(raw_words.len() + 4);
    let mut prev_ended_sentence = true;
    let mut prev2_core_lower = String::new();
    let mut prev_core_lower = String::new();
    let mut in_si_protasis = false;
    let mut token_idx = 0usize;

    while token_idx < raw_words.len() {
        let raw_tok = raw_words[token_idx];
        if token_idx + 1 < raw_words.len()
            && let Some(fused) =
                try_fuse_spanish_analytical_future_tmesis(raw_tok, raw_words[token_idx + 1])
        {
            let next_tok = raw_words[token_idx + 1];
            let hard_end = next_tok.ends_with('.')
                || next_tok.ends_with(':')
                || next_tok.ends_with(';')
                || next_tok.ends_with('!')
                || next_tok.ends_with('?');
            prev_ended_sentence = hard_end;
            if hard_end {
                in_si_protasis = false;
            }
            prev2_core_lower.clear();
            prev_core_lower.clear();
            out_tokens.push(fused);
            token_idx += 2;
            continue;
        }
        if token_idx + 1 < raw_words.len() {
            let next_tok = raw_words[token_idx + 1];
            let l1 = raw_tok
                .char_indices()
                .find(|(_, c)| c.is_alphabetic())
                .map(|(i, _)| i)
                .unwrap_or(raw_tok.len());
            let c1 = &raw_tok[l1..];
            let l2 = next_tok
                .char_indices()
                .rev()
                .find(|(_, c)| c.is_alphabetic())
                .map(|(i, ch)| i + ch.len_utf8())
                .unwrap_or(0);
            let c2 = &next_tok[..l2];
            let modern_split_enclitic = match (c1.to_lowercase().as_str(), c2.to_lowercase().as_str()) {
                ("repartiéron", "lo") => Some("lo repartieron"),
                ("saqueáron", "nos") => Some("nos saquearon"),
                ("presentáron", "le") => Some("le presentaron"),
                ("pusiéron", "la") => Some("la pusieron"),
                _ => None,
            };
            if let Some(rep) = modern_split_enclitic {
                let cap_rep = if c1.chars().next().is_some_and(|ch| ch.is_uppercase()) {
                    let mut chars = rep.chars();
                    chars
                        .next()
                        .map(|f| format!("{}{}", f.to_uppercase(), chars.as_str()))
                        .unwrap_or_else(|| rep.to_string())
                } else {
                    rep.to_string()
                };
                let hard_end = next_tok.ends_with('.')
                    || next_tok.ends_with(':')
                    || next_tok.ends_with(';')
                    || next_tok.ends_with('!')
                    || next_tok.ends_with('?');
                prev_ended_sentence = hard_end;
                if hard_end {
                    in_si_protasis = false;
                }
                prev2_core_lower.clear();
                prev_core_lower.clear();
                out_tokens.push(format!("{}{}{}", &raw_tok[..l1], cap_rep, &next_tok[l2..]));
                token_idx += 2;
                continue;
            }
        }

        let lead_end = raw_tok
            .char_indices()
            .find(|(_, c)| c.is_alphabetic())
            .map(|(i, _)| i)
            .unwrap_or(raw_tok.len());
        let trail_start = raw_tok
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_alphabetic())
            .map(|(i, c)| i + c.len_utf8())
            .unwrap_or(0);

        let core_slice = if lead_end < trail_start {
            &raw_tok[lead_end..trail_start]
        } else {
            ""
        };
        let core_lower = core_slice.to_lowercase();
        let next_word_lower = raw_words.get(token_idx + 1).map(|s| s.to_lowercase());
        let next_core_clean = next_word_lower
            .as_deref()
            .map(|s| s.trim_matches(|c: char| !c.is_alphabetic()))
            .unwrap_or("");
        let next2_core_clean = raw_words
            .get(token_idx + 2)
            .map(|s| s.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase())
            .unwrap_or_default();

        // Gestión del alcance de prótasis condicional `+COND_PROTASIS` (NGLE § 47.8):
        // Se activa en `si` (conjunción condicional, no `sí`) y se propaga a través de coordinaciones
        // copulativas/disyuntivas (`y`, `e`, `o`, `u`, `ni`, incluso tras coma `, y` en GEN 28:20-21),
        // cerrándose en puntuación fuerte o inicio explícito de apódosis/subordinada en subjuntivo.
        if core_lower == "si" {
            in_si_protasis = true;
        } else if in_si_protasis
            && matches!(
                core_lower.as_str(),
                "entonces" | "también" | "para" | "aunque" | "cuando"
            )
        {
            in_si_protasis = false;
        }

        let hard_punct_end = raw_tok.ends_with('.')
            || raw_tok.ends_with(':')
            || raw_tok.ends_with(';')
            || raw_tok.ends_with('!')
            || raw_tok.ends_with('?');
        let comma_without_coord = raw_tok.ends_with(',')
            && !next_word_lower
                .as_deref()
                .map(|nw| {
                    let clean_nw = nw.trim_matches(|c: char| !c.is_alphabetic());
                    matches!(clean_nw, "y" | "e" | "é" | "o" | "ó" | "u" | "ni" | "si")
                })
                .unwrap_or(false);

        let rae1959_or_archaic_closed = match core_slice {
            "fué" => Some("fue"),
            "Fué" | "FUÉ" => Some("Fue"),
            "fuí" => Some("fui"),
            "Fuí" | "FUÍ" => Some("Fui"),
            "vió" => Some("vio"),
            "Vió" | "VIÓ" => Some("Vio"),
            "dió" => Some("dio"),
            "Dió" | "DIÓ" => Some("Dio"),
            "oir" => Some("oír"),
            "Oir" | "OIR" => Some("Oír"),
            "aqueste" => Some("este"),
            "Aqueste" | "AQUESTE" => Some("Este"),
            "aquesta" => Some("esta"),
            "Aquesta" | "AQUESTA" => Some("Esta"),
            "aquestos" => Some("estos"),
            "Aquestos" | "AQUESTOS" => Some("Estos"),
            "aquestas" => Some("estas"),
            "Aquestas" | "AQUESTAS" => Some("Estas"),
            "aquesto" => Some("esto"),
            "Aquesto" | "AQUESTO" => Some("Esto"),
            "éste" => Some("este"),
            "Éste" | "ÉSTE" => Some("Este"),
            "ésta" => Some("esta"),
            "Ésta" | "ÉSTA" => Some("Esta"),
            "éstos" => Some("estos"),
            "Éstos" | "ÉSTOS" => Some("Estos"),
            "éstas" => Some("estas"),
            "Éstas" | "ÉSTAS" => Some("Estas"),
            "ése" => Some("ese"),
            "Ése" | "ÉSE" => Some("Ese"),
            "ésa" => Some("esa"),
            "Ésa" | "ÉSA" => Some("Esa"),
            "ésos" => Some("esos"),
            "Ésos" | "ÉSOS" => Some("Esos"),
            "ésas" => Some("esas"),
            "Ésas" | "ÉSAS" => Some("Esas"),
            "aquél" => Some("aquel"),
            "Aquél" | "AQUÉL" => Some("Aquel"),
            "aquélla" => Some("aquella"),
            "Aquélla" | "AQUÉLLA" => Some("Aquella"),
            "aquéllos" => Some("aquellos"),
            "Aquéllos" | "AQUÉLLOS" => Some("Aquellos"),
            "aquéllas" => Some("aquellas"),
            "Aquéllas" | "AQUÉLLAS" => Some("Aquellas"),
            "sólo" => Some("solo"),
            "Sólo" | "SÓLO" => Some("Solo"),
            "tí" => Some("ti"),
            "Tí" | "TÍ" => Some("Ti"),
            _ => None,
        };
        if let Some(modern_closed) = rae1959_or_archaic_closed {
            prev_ended_sentence = hard_punct_end;
            if hard_punct_end || comma_without_coord {
                in_si_protasis = false;
            }
            prev2_core_lower = std::mem::replace(&mut prev_core_lower, core_lower);
            let pref = &raw_tok[..lead_end];
            let suff = &raw_tok[trail_start..];
            out_tokens.push(format!("{}{}{}", pref, modern_closed, suff));
            token_idx += 1;
            continue;
        }

        // Imperativo 2PL `sed` -> `sean` salvo sustantivo `sed` (`tener sed`, `hambre y sed`, `sed de agua`, `tengo sed`)
        let sed_has_trailing_punct = trail_start < raw_tok.len()
            && !matches!(
                next_core_clean,
                "pues"
                    | "ustedes"
                    | "vosotros"
                    | "hermanos"
                    | "amados"
                    | "santos"
                    | "perfectos"
                    | "misericordiosos"
                    | "prudentes"
                    | "sobrios"
                    | "benignos"
                    | "imitadores"
                    | "ahora"
                    | "también"
            );
        let sed_is_nominal = is_nominal_sed_preceding_word(&prev_core_lower)
            || sed_has_trailing_punct
            || (matches!(prev_core_lower.as_str(), "y" | "ni" | "o")
                && matches!(
                    prev2_core_lower.as_str(),
                    "hambre" | "calor" | "fatiga" | "cansancio" | "desnudez" | "frío"
                ))
            || matches!(
                next_core_clean,
                "tengo" | "tienes" | "tiene" | "tenía" | "tuvo" | "tuvieron" | "para" | "que" | "ni" | "o"
            )
            || (next_core_clean == "de"
                && !matches!(
                    next2_core_clean.as_str(),
                    "un" | "buen" | "ánimo" | "otro" | "piedra" | "los"
                ));
        if core_lower == "sed" && !sed_is_nominal {
            let rep_sed = if core_slice.starts_with('S') {
                "Sean"
            } else {
                "sean"
            };
            prev_ended_sentence = hard_punct_end;
            if hard_punct_end || comma_without_coord {
                in_si_protasis = false;
            }
            prev2_core_lower = std::mem::replace(&mut prev_core_lower, "sean".to_string());
            out_tokens.push(format!(
                "{}{}{}",
                &raw_tok[..lead_end],
                rep_sed,
                &raw_tok[trail_start..]
            ));
            token_idx += 1;
            continue;
        }

        let is_proper = !core_slice.is_empty()
            && is_contextual_proper_noun(core_slice, token_idx, prev_ended_sentence);
        prev_ended_sentence = hard_punct_end;

        if is_proper {
            if hard_punct_end || comma_without_coord {
                in_si_protasis = false;
            }
            prev2_core_lower = std::mem::replace(&mut prev_core_lower, core_lower);
            out_tokens.push(raw_tok.to_string());
            token_idx += 1;
            continue;
        }

        if let Some(mut inverted) = invert_spanish_postverbal_enclitic_token(raw_tok) {
            let (inv_head, inv_tail) = match inverted.rfind(' ') {
                Some(sp) => (&inverted[..=sp], &inverted[sp + 1..]),
                None => ("", inverted.as_str()),
            };
            let tail_lead = inv_tail
                .char_indices()
                .find(|(_, c)| c.is_alphabetic())
                .map(|(i, _)| i)
                .unwrap_or(inv_tail.len());
            let tail_trail = inv_tail
                .char_indices()
                .rev()
                .find(|(_, c)| c.is_alphabetic())
                .map(|(i, c)| i + c.len_utf8())
                .unwrap_or(0);
            let mut normalized_core = core_lower.clone();
            if tail_lead < tail_trail {
                let tail_core = &inv_tail[tail_lead..tail_trail];
                if let Some(modern_tail) = lookup_exact_archaic_verb_or_lexeme(tail_core) {
                    normalized_core = modern_tail.to_lowercase();
                    inverted = format!(
                        "{}{}{}{}",
                        inv_head,
                        &inv_tail[..tail_lead],
                        modern_tail,
                        &inv_tail[tail_trail..]
                    );
                } else {
                    normalized_core = tail_core.to_lowercase();
                }
            }
            if hard_punct_end || comma_without_coord {
                in_si_protasis = false;
            }
            prev2_core_lower = std::mem::replace(&mut prev_core_lower, normalized_core);
            out_tokens.push(inverted);
            token_idx += 1;
            continue;
        }

        if lead_end < trail_start {
            let pref = &raw_tok[..lead_end];
            let core = &raw_tok[lead_end..trail_start];
            let suff = &raw_tok[trail_start..];

            if let Some(deaccented_ui) = normalize_pre1999_spanish_ui_diphthong_tilde(core) {
                if hard_punct_end || comma_without_coord {
                    in_si_protasis = false;
                }
                prev2_core_lower =
                    std::mem::replace(&mut prev_core_lower, deaccented_ui.to_lowercase());
                out_tokens.push(format!("{}{}{}", pref, deaccented_ui, suff));
                token_idx += 1;
                continue;
            }

            if in_si_protasis
                && let Some(mut ind_verb) =
                    transduce_future_subjunctive_in_si_protasis(core, next_word_lower.as_deref())
            {
                if core.eq_ignore_ascii_case("hubiere")
                    && ind_verb.eq_ignore_ascii_case("hay")
                    && next_word_lower
                        .as_deref()
                        .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()) == "pecado")
                        .unwrap_or(false)
                    && matches!(
                        prev_core_lower.as_str(),
                        "alguno"
                            | "alguna"
                            | "quien"
                            | "él"
                            | "ella"
                            | "hombre"
                            | "persona"
                            | "alma"
                            | "pueblo"
                            | "rey"
                            | "sacerdote"
                    )
                {
                    ind_verb = if core.chars().next().is_some_and(|c| c.is_uppercase()) {
                        "Ha".to_string()
                    } else {
                        "ha".to_string()
                    };
                }
                if let Some(modern_lex) = lookup_exact_archaic_verb_or_lexeme(&ind_verb) {
                    ind_verb = modern_lex;
                }
                if hard_punct_end || comma_without_coord {
                    in_si_protasis = false;
                }
                prev2_core_lower = std::mem::replace(&mut prev_core_lower, ind_verb.to_lowercase());
                out_tokens.push(format!("{}{}{}", pref, ind_verb, suff));
                token_idx += 1;
                continue;
            }

            if let Some(transduced_verb) = transduce_archaic_2pl_or_future_subjunctive(core) {
                if hard_punct_end || comma_without_coord {
                    in_si_protasis = false;
                }
                prev2_core_lower =
                    std::mem::replace(&mut prev_core_lower, transduced_verb.to_lowercase());
                out_tokens.push(format!("{}{}{}", pref, transduced_verb, suff));
                token_idx += 1;
                continue;
            }

            let os_is_reflexive_2pl = core_lower == "os"
                && (is_2pl_spanish_verb_core(next_core_clean)
                    || (matches!(next_core_clean, "no" | "ya" | "hoy" | "pues")
                        && is_2pl_spanish_verb_core(&next2_core_clean)));

            let mapped_core = match core {
                "á" => "a",
                "Á" => "A",
                "ó" => "o",
                "Ó" => "O",
                "é" => "e",
                "É" => "E",
                "ú" => "u",
                "Ú" => "U",
                "fué" => "fue",
                "Fué" => "Fue",
                "vió" => "vio",
                "Vió" => "Vio",
                "dió" => "dio",
                "Dió" => "Dio",
                "crió" => "creó",
                "Crió" => "Creó",
                "criaron" => "crearon",
                "Criaron" => "Crearon",
                "simiente" => "semilla",
                "Simiente" => "Semilla",
                "simientes" => "semillas",
                "vosotros" | "vosotras" => "ustedes",
                "Vosotros" | "Vosotras" => "Ustedes",
                "vuestro" => "su",
                "Vuestro" => "Su",
                "vuestra" => "su",
                "Vuestra" => "Su",
                "vuestros" => "sus",
                "Vuestros" => "Sus",
                "vuestras" => "sus",
                "Vuestras" => "Sus",
                "os" => {
                    if os_is_reflexive_2pl {
                        "se"
                    } else {
                        "les"
                    }
                }
                "Os" => {
                    if os_is_reflexive_2pl {
                        "Se"
                    } else {
                        "Les"
                    }
                }
                "EMPERO" => "Pero",
                other => other,
            };
            if hard_punct_end || comma_without_coord {
                in_si_protasis = false;
            }
            prev2_core_lower =
                std::mem::replace(&mut prev_core_lower, mapped_core.to_lowercase());
            out_tokens.push(format!("{}{}{}", pref, mapped_core, suff));
        } else {
            if hard_punct_end || comma_without_coord {
                in_si_protasis = false;
            }
            out_tokens.push(raw_tok.to_string());
        }
        token_idx += 1;
    }

    // Etapa tau_4 final: Filtro fono-ortográfico RAE 2010 § 4.2.1.1 sobre conjunciones (y / e)
    let joined_first = out_tokens.join(" ");
    let final_words: Vec<&str> = joined_first.split_whitespace().collect();
    let mut final_out: Vec<String> = Vec::with_capacity(final_words.len());
    for (i, &w) in final_words.iter().enumerate() {
        if i + 1 < final_words.len() {
            let next_w = final_words[i + 1];
            let next_is_i = starts_with_spanish_vocalic_i_sound(next_w);
            if matches!(w, "y" | "e" | "é") {
                final_out.push(if next_is_i { "e" } else { "y" }.to_string());
                continue;
            }
            if matches!(w, "Y" | "E" | "É") {
                final_out.push(if next_is_i { "E" } else { "Y" }.to_string());
                continue;
            }
        } else if w == "é" {
            final_out.push("e".to_string());
            continue;
        } else if w == "É" {
            final_out.push("E".to_string());
            continue;
        }
        final_out.push(w.to_string());
    }

    enforce_spanish_np_concordance_and_siglo_xxi_idioms(&final_out.join(" "))
}

/// Escáner de spans UTF-8 seguro bajo case-folding Unicode completo (`UAX #21`).
pub fn find_case_folded_char_span(text: &str, pattern: &str) -> Option<(usize, usize, bool)> {
    let pat_folded: Vec<char> = pattern.chars().flat_map(|c| c.to_lowercase()).collect();
    if pat_folded.is_empty() {
        return None;
    }
    let chars_meta: Vec<(usize, usize, char)> = text
        .char_indices()
        .map(|(byte_idx, ch)| (byte_idx, byte_idx + ch.len_utf8(), ch))
        .collect();

    for start_i in 0..chars_meta.len() {
        let mut pat_pos = 0usize;
        let mut matched_end_byte = None;
        for &(_, end_byte, ch) in &chars_meta[start_i..] {
            let mut char_ok = true;
            for folded_c in ch.to_lowercase() {
                if pat_pos < pat_folded.len() && pat_folded[pat_pos] == folded_c {
                    pat_pos += 1;
                } else {
                    char_ok = false;
                    break;
                }
            }
            if !char_ok {
                break;
            }
            if pat_pos == pat_folded.len() {
                matched_end_byte = Some(end_byte);
                break;
            }
        }
        if let Some(end_byte) = matched_end_byte {
            let (start_byte, _, first_ch) = chars_meta[start_i];
            return Some((start_byte, end_byte, first_ch.is_uppercase()));
        }
    }
    None
}

/// Reemplaza la primera ocurrencia insensible a mayúsculas preservando fronteras UTF-8 bajo `UAX #21`.
#[cfg(test)]
pub fn replace_first_case_folded_utf8_safe(
    text: &str,
    archaic_pattern: &str,
    modern_replacement: &str,
) -> Option<String> {
    let (start_b, end_b, first_is_upper) = find_case_folded_char_span(text, archaic_pattern)?;
    let prefix = text.get(..start_b)?;
    let suffix = text.get(end_b..)?;
    let mut replacement = modern_replacement.to_string();
    if first_is_upper {
        let mut chars = modern_replacement.chars();
        if let Some(first_ch) = chars.next() {
            let up: String = first_ch.to_uppercase().collect();
            let rest: String = chars.collect();
            replacement = format!("{}{}", up, rest);
        }
    }
    Some(format!("{}{}{}", prefix, replacement, suffix))
}

/// Reemplaza todas las ocurrencias insensibles a mayúsculas delimitadas por frontera de palabra UTF-8 (`D5-V2F`).
pub fn replace_all_case_folded_word_bounded_utf8_safe(
    text: &str,
    archaic_pattern: &str,
    modern_replacement: &str,
) -> String {
    if archaic_pattern.is_empty() || archaic_pattern.eq_ignore_ascii_case(modern_replacement) {
        return text.to_string();
    }
    let mut current = text.to_string();
    let mut search_offset = 0usize;
    while search_offset < current.len() {
        let slice = match current.get(search_offset..) {
            Some(s) if !s.is_empty() => s,
            _ => break,
        };
        let Some((rel_start, rel_end, first_is_upper)) =
            find_case_folded_char_span(slice, archaic_pattern)
        else {
            break;
        };
        let abs_start = search_offset + rel_start;
        let abs_end = search_offset + rel_end;
        let left_ok = current[..abs_start]
            .chars()
            .next_back()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        let right_ok = current[abs_end..]
            .chars()
            .next()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        if left_ok && right_ok {
            let mut rep = modern_replacement.to_string();
            if first_is_upper {
                let mut ch = modern_replacement.chars();
                if let Some(f) = ch.next() {
                    rep = format!("{}{}", f.to_uppercase(), ch.as_str());
                }
            }
            let next_offset = abs_start + rep.len();
            current = format!("{}{}{}", &current[..abs_start], rep, &current[abs_end..]);
            search_offset = next_offset;
        } else {
            let step = current[abs_start..]
                .chars()
                .next()
                .map(|c| c.len_utf8())
                .unwrap_or(1);
            search_offset = abs_start + step;
        }
    }
    current
}

/// Moderniza un versículo clásico de dominio público aplicando el Triaje Diacrónico en 3 Niveles (`Decisión 28C`).
pub fn modernize_verse_3_tier_triage(
    workspace_root: &Path,
    archaic_text: &str,
) -> Result<IntergenerationalReadabilityMetrics, String> {
    let (_, _, _, rules) = ensure_canonical_indices_part2(workspace_root)?;
    let mut text = archaic_text.to_string();
    let mut matched_wfst = false;

    for r in &rules {
        let replaced = replace_all_case_folded_word_bounded_utf8_safe(
            &text,
            &r.archaic_pattern,
            &r.modern_replacement,
        );
        if replaced != text {
            text = replaced;
            matched_wfst = true;
        }
    }

    let after_fst = modernize_spanish_rv1909_to_siglo_xxi_fst(&text);
    if after_fst != text {
        text = after_fst;
        matched_wfst = true;
    }

    let clause_markers = archaic_text.matches(';').count()
        + archaic_text.matches("por cuanto").count()
        + archaic_text.matches("a fin de que").count();
    let (_, _, raw_mdd_before, _) = compute_analytical_intergenerational_metrics(&text);
    let assigned_tier = if clause_markers >= 2 || raw_mdd_before > MAX_MEAN_DEPENDENCY_DISTANCE {
        text = text
            .replace("; por cuanto ", ". Porque ")
            .replace(", por cuanto ", ". Porque ")
            .replace(" por cuanto ", ". Porque ")
            .replace("; porque ", ". Porque ")
            .replace("; a fin de que ", ". Para que ")
            .replace(", a fin de que ", ". Para que ")
            .replace("; y ", ". Y ")
            .replace("; ", ". ");
        DiachronicTriageTier::Tier3AnchoredSyntaxRewrite25Pct
    } else if matched_wfst {
        DiachronicTriageTier::Tier2WfstMorphLex30Pct
    } else {
        DiachronicTriageTier::Tier1PassThrough45Pct
    };

    let (aoa, prevalence, mdd, readability_l) = compute_analytical_intergenerational_metrics(&text);

    let metrics = IntergenerationalReadabilityMetrics {
        estimated_aoa_years: aoa,
        lexical_prevalence: prevalence,
        mean_dependency_distance_mdd: mdd,
        eipen_readability_l: readability_l,
        assigned_tier,
        modernized_text: text,
    };
    let _ = metrics.satisfies_intergenerational_law();
    Ok(metrics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polyglot::MatrixRow14;
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    fn dummy_row(strong: &str, domain: &str) -> MatrixRow14 {
        MatrixRow14 {
            col01_verse_id: "GEN.1.1".to_string(),
            col02_word_idx: 1,
            col03_surface_original: "x".to_string(),
            col04_lemma: "x".to_string(),
            col05_strong_extended: strong.to_string(),
            col06_morph_code: "HNcmsa".to_string(),
            col07_semantic_domain: domain.to_string(),
            col08_gloss_en: "x".to_string(),
            col09_gloss_es: "x".to_string(),
            col10_syntactic_clause_id: "PRED:A0".to_string(),
            col11_discourse_speech_act: "∅".to_string(),
            col12_pragmatic_focus_empathy: "∅".to_string(),
            col13_nsm_65_primitives: "∅".to_string(),
            col14_cultural_realia_flag: "∅".to_string(),
            col15_translit: "x".to_string(),
        }
    }

    #[test]
    fn test_round4_spanish_diachronic_fst_4_stages_and_262_distinct_igc_rules() {
        let sample_gen1 = "En el principio crió Dios los cielos y la tierra. Y púsolas Dios en la expansión de los cielos, y santificólo, y llamóla Tierra; y vió Dios que era bueno, y fué la tarde y la mañana. Y dijo: He aquí os he dado toda hierba que da simiente sobre la haz de toda la tierra, según su género; seros ha para comer.";
        let mod_gen1 = modernize_spanish_rv1909_to_siglo_xxi_fst(sample_gen1);

        assert!(mod_gen1.contains("creó Dios"), "{}", mod_gen1);
        assert!(mod_gen1.contains("las puso Dios"), "{}", mod_gen1);
        assert!(mod_gen1.contains("lo santificó"), "{}", mod_gen1);
        assert!(mod_gen1.contains("la llamó Tierra"), "{}", mod_gen1);
        assert!(mod_gen1.contains("vio Dios"), "{}", mod_gen1);
        assert!(mod_gen1.contains("fue la tarde"), "{}", mod_gen1);
        assert!(mod_gen1.contains("semilla"), "{}", mod_gen1);
        assert!(
            mod_gen1.contains("sobre la superficie de toda la tierra"),
            "{}",
            mod_gen1
        );
        assert!(mod_gen1.contains("según su especie"), "{}", mod_gen1);
        assert!(mod_gen1.contains("les será para comer"), "{}", mod_gen1);

        let root = workspace_root();
        let (_, _, _, igc_rules) =
            ensure_canonical_indices_part2(&root).expect("Must generate 262 IGC rules");
        assert_eq!(igc_rules.len(), 262);
        for r in &igc_rules {
            assert_ne!(r.archaic_pattern, r.modern_replacement);
            assert!(!r.archaic_pattern.contains("[GEN.") && !r.archaic_pattern.contains('['));
        }
    }

    #[test]
    fn test_spanish_siglo_xxi_enclitics_mesoclitics_2pl_concordance_and_e_conjunction() {
        let gen15_11 = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Y descendían aves sobre los cuerpos muertos, y ojeábalas Abram.",
        );
        assert!(gen15_11.contains("las ahuyentaba Abram") && !gen15_11.contains("ojeábalas"));

        let gen3_10 = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Y él respondió: Oí tu voz en el huerto, y tuve miedo, porque estaba desnudo; y escondíme.",
        );
        assert!(gen3_10.contains("me escondí") && !gen3_10.contains("escondíme"));

        let mesoclitics = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Multiplicaros he en gran manera, y hacerte he una gran nación, y habíale dicho que haréle bien.",
        );
        assert!(
            mesoclitics.contains("Los multiplicaré")
                && mesoclitics.contains("te haré")
                && mesoclitics.contains("le había")
                && mesoclitics.contains("le haré")
        );

        let concordance_2pl = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "No comáis de él, ni extendáis vuestras manos, ni os avergoncéis; avergonzaos de vuestros pecados, y cuando yo viere la sangre, y el día que de él comieres.",
        );
        assert!(
            concordance_2pl.contains("No coman")
                && concordance_2pl.contains("ni extiendan sus manos")
                && concordance_2pl.contains("avergüéncense de sus pecados")
                && concordance_2pl.contains("cuando yo vea la sangre")
                && concordance_2pl.contains("el día que de él comas"),
            "got: {concordance_2pl}"
        );

        let conj_test = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Y tuvo hijos é hijas, é invocó el nombre de Jehová, é hizo bien, é henchid la tierra y hierba.",
        );
        assert!(
            !conj_test.contains(" é ")
                && conj_test.contains("e hijas")
                && conj_test.contains("e invocó")
                && conj_test.contains("e hizo")
                && conj_test.contains("y llenen la tierra")
                && conj_test.contains("y hierba")
        );
    }

    #[test]
    fn test_utf8_case_fold_span_scanner_survives_turkish_i_eszett_and_niqqud() {
        let tricky = "İsrael y Straße: Así ha dicho Jehová en בְּרֵאשִׁית.";
        let out = replace_first_case_folded_utf8_safe(tricky, "así ha dicho", "Esto dice")
            .expect("Debe encontrar 'así ha dicho' tras 'İ' y 'ß' sin pánico UTF-8");
        assert_eq!(out, "İsrael y Straße: Esto dice Jehová en בְּרֵאשִׁית.");
        let res = modernize_verse_3_tier_triage(&workspace_root(), tricky).unwrap();
        assert!(res.modernized_text.starts_with("İsrael y Straße:"));
    }

    #[test]
    fn test_v2e_case_mask_chapter_opening_double_caps_and_rae1959_monosyllables() {
        let s1 = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Y FUÉ la vida de Sara ciento veintisiete años; como yo fuí con Moisés en aquesta tierra.",
        );
        assert!(s1.starts_with("Y fue la vida de Sara"), "got: {s1}");
        assert!(
            s1.contains("como yo fui con Moisés en esta tierra"),
            "got: {s1}"
        );

        let s2 = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "HE AQUÍ que el asna me ha visto, y hase apartado; y no me quieran oir tras subir Dios de con Abraham.",
        );
        assert!(s2.starts_with("Miren que el asna"), "got: {s2}");
        assert!(s2.contains("se ha apartado"), "got: {s2}");
        assert!(s2.contains("oír"), "got: {s2}");
        assert!(!s2.contains("de con "), "got: {s2}");
    }

    #[test]
    fn test_v2f_d4_d5_prosodic_clitics_si_protasis_coordination_hiatus_and_parallel_wsd() {
        // 1. Acentuación prosódica algorítmica RAE 2010 §§ 2.2, 4.1.2
        assert_eq!(attach_enclitic_with_rae_tilde("laven", "se"), "lávense");
        assert_eq!(
            attach_enclitic_with_rae_tilde("recuesten", "se"),
            "recuéstense"
        );
        assert_eq!(attach_enclitic_with_rae_tilde("digan", "le"), "díganle");
        assert_eq!(attach_enclitic_with_rae_tilde("den", "me"), "denme");
        assert_eq!(attach_enclitic_with_rae_tilde("den", "se"), "dense");
        assert_eq!(attach_enclitic_with_rae_tilde("den", "melo"), "dénmelo");

        let gen18_4 = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Lavaos los pies, y recostaos debajo de un árbol; decidle, dadme agua, mas no tengo sed; sed santos porque hame enviado para haceros bien, como oisteis y recibís aunque hubieseis o tuvierais temor de quedar destituídos tras haber huído.",
        );
        assert!(
            gen18_4.contains("Lávense los pies, y recuéstense"),
            "got: {gen18_4}"
        );
        assert!(gen18_4.contains("díganle, denme agua"), "got: {gen18_4}");
        assert!(gen18_4.contains("tengo sed; sean santos"), "got: {gen18_4}");
        assert!(
            gen18_4.contains("me ha enviado para hacerles bien"),
            "got: {gen18_4}"
        );
        assert!(
            gen18_4.contains("oyeron y reciben aunque hubiesen o tuvieran"),
            "got: {gen18_4}"
        );
        assert!(
            gen18_4.contains("destituidos tras haber huido"),
            "got: {gen18_4}"
        );

        // 2. Alcance coordinado +COND_PROTASIS (GEN 28:20-21: cero "si + presente de subjuntivo")
        let gen28_20 = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Si fuere Dios conmigo, y me guardare en este viaje en que voy, y me diere pan para comer, y vestido para vestir, y si volviere en paz a casa de mi padre, el Señor será mi Dios.",
        );
        assert!(
            gen28_20.contains("Si está Dios conmigo, y me guarda")
                && gen28_20.contains("y me da pan")
                && gen28_20.contains("y si vuelvo en paz")
                && !gen28_20.contains("Si sea")
                && !gen28_20.contains("me guarde")
                && !gen28_20.contains("me dé"),
            "GEN 28:20 conditional protasis failed: {gen28_20}"
        );

        // 3. Contracciones y mayúsculas de nombre divino
        let div = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "el Señor habló. Palabra de el Señor y adoraron á el Señor.",
        );
        assert_eq!(
            div,
            "El Señor habló. Palabra del Señor y adoraron al Señor."
        );

        // 4. Desambiguación WSD paralela (D5-V2F)
        let wsd_soteria = disambiguate_spanish_archaic_sense_with_matrix(
            "Porque no me avergüenzo del evangelio: potencia de Dios para salud y caridad en vuestra conversación, pues salió virtud de él.",
            &[
                dummy_row("G4991", "LN:21.27"),
                dummy_row("G0026", "LN:25.43"),
                dummy_row("G0391", "LN:41.3"),
                dummy_row("G1411", "LN:76.1"),
            ],
        );
        assert!(
            wsd_soteria.contains("para salvación y amor en vuestra conducta, pues salió poder"),
            "got: {wsd_soteria}"
        );

        let wsd_forest = disambiguate_spanish_archaic_sense_with_matrix(
            "Y hallaron miel en el monte.",
            &[dummy_row("H3293", "SDBH:001005")],
        );
        assert_eq!(wsd_forest, "Y hallaron miel en el bosque.");
        let wsd_mountain = disambiguate_spanish_archaic_sense_with_matrix(
            "Y subió Moisés al monte.",
            &[dummy_row("H2022", "SDBH:001005")],
        );
        assert_eq!(wsd_mountain, "Y subió Moisés al monte.");

        let wsd_seed_cov = disambiguate_spanish_archaic_sense_with_matrix(
            "A tu semilla daré esta tierra.",
            &[dummy_row("H2233", "SDBH:002")],
        );
        assert_eq!(wsd_seed_cov, "A tu descendencia daré esta tierra.");
    }

    #[test]
    fn test_v2ld_10_imperatives_infinitives_and_reflexive_les_closure() {
        let out_imp = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Saludad a Priscila, habitad en paz, juntad, contad, quedad, presentad, plantad, mandad, prestad, ayudad, sembrad, honrad, vended; la verdad y heredad de Gad y Ebed permanecen.",
        );
        for w in [
            "Saluden", "habiten", "junten", "cuenten", "queden", "presenten", "planten",
            "manden", "presten", "ayuden", "siembren", "honren", "vendan",
            "verdad", "heredad", "Gad", "Ebed",
        ] {
            assert!(out_imp.contains(w), "Expected '{}' in: {}", w, out_imp);
        }
        let lev = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "no los consultéis ensuciándoos con ellos",
        );
        assert!(lev.contains("ensuciándose"), "LEV 19:31 got: {lev}");
        let ezk = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "hasta hartaros, y beberéis hasta embriagaros",
        );
        assert!(ezk.contains("hasta hartarse") && ezk.contains("hasta embriagarse"), "EZK 39:19 got: {ezk}");
        let jas = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "engañándoos á vosotros mismos",
        );
        assert!(jas.contains("engañándose"), "JAS 1:22 got: {jas}");
        let inf = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "reconciliaros, circuncidaros, daros paz, veros luego",
        );
        assert!(
            inf.contains("reconciliarse")
                && inf.contains("circuncidarse")
                && inf.contains("darles paz")
                && inf.contains("verlos luego"),
            "Infinitives -os failed: {inf}"
        );
    }

    #[test]
    fn test_v2lg_01_post_enclitic_and_subjunctive_archaic_verb_chaining() {
        let gen_v = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Y le causaron amargura, y asaeteáronle, y aborreciéronle los arqueros:",
        );
        assert!(
            gen_v.contains("le flecharon") && !gen_v.to_lowercase().contains("asaetear"),
            "GEN 49:23 got: {gen_v}"
        );
        let exo = modernize_spanish_rv1909_to_siglo_xxi_fst("o será asaeteado;");
        assert!(
            exo.contains("flechado") && !exo.to_lowercase().contains("asaeteado"),
            "EXO 19:13 got: {exo}"
        );
        let num = modernize_spanish_rv1909_to_siglo_xxi_fst("y asaeteará con sus saetas.");
        assert!(
            num.contains("flechará") && !num.to_lowercase().contains("asaeteará"),
            "NUM 24:8 got: {num}"
        );
        let lev = modernize_spanish_rv1909_to_siglo_xxi_fst(
            "Y todo aparejo sobre que cabalgare el que tuviere flujo, será inmundo.",
        );
        assert!(
            lev.contains("monte")
                && !lev.to_lowercase().contains("cabalgare")
                && !lev.to_lowercase().contains("cabalgue"),
            "LEV 15:9 got: {lev}"
        );
        let isa = modernize_spanish_rv1909_to_siglo_xxi_fst("por que cabalguen sobre ellos.");
        assert!(
            isa.contains("monten") && !isa.to_lowercase().contains("cabalguen"),
            "ISA 36:8 got: {isa}"
        );
        let si_prot = modernize_spanish_rv1909_to_siglo_xxi_fst("y si alguno cabalgare hoy,");
        assert!(
            si_prot.contains("cabalga")
                && !si_prot.to_lowercase().contains("cabalgare")
                && !si_prot.to_lowercase().contains("cabalgue"),
            "Si-protasis cabalgare got: {si_prot}"
        );
    }
}
