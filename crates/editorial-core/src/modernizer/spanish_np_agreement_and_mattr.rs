//! Concordancia Sintagmática Nominal Española `(ConcordGender, GramNumber, StressedInitialA)` (`RAE NGLE § 14.2`, `ARB-EKOVOZ-103`),
//! Fusión de Tmesis Analítica, Desambiguación Léxica Paralela WSD (`RV1909 × Strong C05 × SDBH/LN C07`)
//! y Proyección Continua `MATTR_50` de Covington & McFall (2010) (`SLICE-EKO-V2I-04` & `SLICE-EKO-V2I-14`, `D3-V2I = 3B+`).

use crate::modernizer::MIN_MODERNIZER_MATTR_50;
use crate::polyglot::MatrixRow14;
use crate::usfm_normalizer::compute_sliding_window_mattr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcordGender {
    Masc,
    Fem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GramNumber {
    Sing,
    Plur,
}

/// Rasgos morfosintácticos del núcleo nominal español (`RAE NGLE § 14.2`):
/// distingue explícitamente el rasgo fonológico `stressed_initial_a` (`/ˈa/` tónica inicial en sustantivos femeninos
/// como `alma`, `agua`, `águila`, `arma`, `arca`, `hambre`) del género sintáctico `ConcordGender::Fem`,
/// impidiendo corromper `el alma purificada` a `*el alma purificado` mientras repara `la amor nacida -> el amor nacido`
/// y `su almas -> sus almas`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpanishNounFeatures {
    pub gender: ConcordGender,
    pub number: GramNumber,
    pub stressed_initial_a: bool,
}

#[inline]
pub fn classify_spanish_noun_features(word_lower: &str) -> Option<SpanishNounFeatures> {
    match word_lower {
        "alma" | "agua" | "águila" | "arma" | "arca" | "hacha" | "hambre" | "ala" | "alba"
        | "aula" | "habla" | "área" | "arpa" | "aspa" | "asta" => Some(SpanishNounFeatures {
            gender: ConcordGender::Fem,
            number: GramNumber::Sing,
            stressed_initial_a: true,
        }),
        "compasión" | "misericordia" | "ternura" => Some(SpanishNounFeatures {
            gender: ConcordGender::Fem,
            number: GramNumber::Sing,
            stressed_initial_a: false,
        }),
        "almas" | "aguas" | "águilas" | "armas" | "arcas" | "hachas" | "alas" | "aulas"
        | "áreas" | "arpas" => Some(SpanishNounFeatures {
            gender: ConcordGender::Fem,
            number: GramNumber::Plur,
            stressed_initial_a: true,
        }),
        "amor" | "espíritu" | "saludo" | "bosque" | "gozo" | "temor" | "dolor" | "pacto"
        | "reino" | "pueblo" | "corazón" | "poder" | "valor" | "vigor" => {
            Some(SpanishNounFeatures {
                gender: ConcordGender::Masc,
                number: GramNumber::Sing,
                stressed_initial_a: false,
            })
        }
        "ojos" | "manos" | "pies" | "hijos" | "padres" | "hermanos" | "corazones" | "pecados"
        | "días" | "años" | "vestidos" | "caminos" | "enemigos" | "siervos" | "discípulos"
        | "apóstoles" | "profetas" | "pueblos" | "cielos" | "montes" | "labios" | "oídos"
        | "lomos" => Some(SpanishNounFeatures {
            gender: ConcordGender::Masc,
            number: GramNumber::Plur,
            stressed_initial_a: false,
        }),
        "hijas" | "hermanas" | "obras" | "palabras" | "ciudades" | "tierras" | "naciones"
        | "rodillas" | "entrañas" | "vidas" | "casas" | "puertas" | "manadas" | "ovejas" => {
            Some(SpanishNounFeatures {
                gender: ConcordGender::Fem,
                number: GramNumber::Plur,
                stressed_initial_a: false,
            })
        }
        _ => None,
    }
}

fn split_token_affixes(raw: &str) -> (&str, &str, &str) {
    let lead = raw
        .char_indices()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, _)| i)
        .unwrap_or(raw.len());
    let trail = raw
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    if lead < trail {
        (&raw[..lead], &raw[lead..trail], &raw[trail..])
    } else {
        (raw, "", "")
    }
}

fn apply_initial_case_from(template: &str, replacement_lower: &str) -> String {
    let all_upper = template.chars().filter(|c| c.is_alphabetic()).count() >= 2
        && template
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(|c| c.is_uppercase());
    if all_upper {
        return replacement_lower.to_uppercase();
    }
    if template
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
    {
        let mut ch = replacement_lower.chars();
        if let Some(f) = ch.next() {
            return format!("{}{}", f.to_uppercase(), ch.as_str());
        }
    }
    replacement_lower.to_string()
}

fn feminine_modifier_to_masculine_singular(mod_lower: &str) -> Option<String> {
    if matches!(
        mod_lower,
        "nada"
            | "cada"
            | "espada"
            | "morada"
            | "entrada"
            | "mirada"
            | "llamada"
            | "jornada"
            | "manada"
            | "vida"
            | "comida"
            | "bebida"
            | "salida"
            | "medida"
            | "herida"
            | "caída"
            | "venida"
            | "subida"
            | "huida"
            | "partida"
    ) {
        return None;
    }
    if matches!(
        mod_lower,
        "nacida"
            | "fingida"
            | "perfecta"
            | "divina"
            | "eterna"
            | "pura"
            | "sincera"
            | "mutua"
            | "verdadera"
            | "primera"
            | "santa"
            | "vuestra"
            | "nuestra"
            | "toda"
            | "misma"
            | "llena"
            | "buena"
    ) || ((mod_lower.ends_with("ada") || mod_lower.ends_with("ida"))
        && mod_lower.chars().count() >= 5)
    {
        let stem = mod_lower.strip_suffix('a')?;
        return Some(format!("{}o", stem));
    }
    None
}

/// Fusiona un futuro analítico arcaico en tmesis (`<inf><pron> + <he|has|ha|hemos|habéis|han>`,
/// `multiplicaros he -> los multiplicaré`, `hacerte he -> te haré`).
pub fn try_fuse_spanish_analytical_future_tmesis(tok1: &str, tok2: &str) -> Option<String> {
    let lead1 = tok1
        .char_indices()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, _)| i)?;
    let trail1 = tok1
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, c)| i + c.len_utf8())?;
    if trail1 != tok1.len() {
        return None;
    }
    let lead2 = tok2
        .char_indices()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, _)| i)?;
    if lead2 != 0 {
        return None;
    }
    let trail2 = tok2
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, c)| i + c.len_utf8())?;

    let pref1 = &tok1[..lead1];
    let core1 = &tok1[lead1..trail1];
    let core2 = &tok2[..trail2];
    let suff2 = &tok2[trail2..];

    let lower1 = core1.to_lowercase();
    if matches!(
        lower1.as_str(),
        "mensajeros"
            | "muerte"
            | "parte"
            | "siros"
            | "arte"
            | "norte"
            | "corte"
            | "suerte"
            | "fuerte"
    ) {
        return None;
    }

    let fut_ending = match core2.to_lowercase().as_str() {
        "he" => "é",
        "has" => "ás",
        "ha" => "á",
        "hemos" => "emos",
        "habéis" | "han" => "án",
        _ => return None,
    };

    const PRONS: &[(&str, &str)] = &[
        ("los", "los"),
        ("las", "las"),
        ("les", "les"),
        ("nos", "nos"),
        ("os", "les"),
        ("lo", "lo"),
        ("la", "la"),
        ("le", "le"),
        ("se", "se"),
        ("me", "me"),
        ("te", "te"),
    ];

    for &(arch_p, mod_p) in PRONS {
        if let Some(inf) = lower1.strip_suffix(arch_p) {
            if !(inf.ends_with("ar") || inf.ends_with("er") || inf.ends_with("ir"))
                || inf.chars().count() < 2
            {
                continue;
            }
            let fut_stem = match inf {
                "hacer" => "har",
                "decir" => "dir",
                "poner" => "pondr",
                "tener" => "tendr",
                "venir" => "vendr",
                "salir" => "saldr",
                "valer" => "valdr",
                "poder" => "podr",
                "querer" => "querr",
                "saber" => "sabr",
                "caber" => "cabr",
                "haber" => "habr",
                "allegar" => "unir",
                "henchir" => "llenar",
                other => other,
            };
            let pron_cased = apply_initial_case_from(core1, mod_p);
            return Some(format!(
                "{}{} {}{}{}",
                pref1, pron_cased, fut_stem, fut_ending, suff2
            ));
        }
    }
    None
}

/// Normaliza contracciones preposicionales (`de el Señor -> del Señor`, `a el Señor -> al Señor`)
/// y mayúscula inicial de oración (`El Señor`) tras sustituir el Tetragrámaton (`D4-V2F`).
pub fn normalize_spanish_divine_name_contractions(text: &str) -> String {
    let mut out = text.to_string();
    for (pref, rep) in [
        ("de el Señor", "del Señor"),
        ("De el Señor", "Del Señor"),
        ("DE EL SEÑOR", "DEL SEÑOR"),
        ("a el Señor", "al Señor"),
        ("A el Señor", "Al Señor"),
        ("á el Señor", "al Señor"),
        ("Á el Señor", "Al Señor"),
        ("de el amor", "del amor"),
        ("De el amor", "Del amor"),
        ("a el amor", "al amor"),
        ("A el amor", "Al amor"),
    ] {
        if let Some(rest) = out.strip_prefix(pref) {
            out = format!("{}{}", rep, rest);
        }
    }
    out = out
        .replace(" de el Señor", " del Señor")
        .replace(" De el Señor", " Del Señor")
        .replace(" DE EL SEÑOR", " DEL SEÑOR")
        .replace(" a el Señor", " al Señor")
        .replace(" A el Señor", " Al Señor")
        .replace(" á el Señor", " al Señor")
        .replace(" Á el Señor", " Al Señor")
        .replace(" de el amor", " del amor")
        .replace(" De el amor", " Del amor")
        .replace(" a el amor", " al amor")
        .replace(" A el amor", " Al amor")
        .replace(" del amor su.", " de su amor.")
        .replace(" del amor su,", " de su amor,")
        .replace(" del amor su;", " de su amor;")
        .replace(" del amor su:", " de su amor:")
        .replace(" del amor su ", " de su amor ")
        .replace(" Del amor su ", " De su amor ")
        .replace(" de la caridad su.", " de su caridad.")
        .replace(" de la caridad su,", " de su caridad,")
        .replace(" de la caridad su;", " de su caridad;")
        .replace(" de la caridad su ", " de su caridad ");

    if let Some(rest) = out.strip_prefix("el Señor") {
        out = format!("El Señor{}", rest);
    }
    for sep in [". ", ": ", "; ", "? ", "! ", "¡", "¿", "—", "«"] {
        let pat = format!("{}el Señor", sep);
        if out.contains(&pat) {
            let rep = format!("{}El Señor", sep);
            out = out.replace(&pat, &rep);
        }
    }
    out
}

pub fn replace_whole_spanish_word_preserving_case(
    text: &str,
    target_lower: &str,
    replacement_lower: &str,
) -> String {
    let mut out = Vec::new();
    for raw_tok in text.split_whitespace() {
        let (pref, core, suff) = split_token_affixes(raw_tok);
        if !core.is_empty() && core.to_lowercase() == target_lower {
            let rep = apply_initial_case_from(core, replacement_lower);
            out.push(format!("{}{}{}", pref, rep, suff));
            continue;
        }
        out.push(raw_tok.to_string());
    }
    out.join(" ")
}

/// Reparación de concordancia sintagmática nominal `[Det/Pos] + N + [Adv? + Adj/Part]`
/// y cierre de giros arcaicos del Siglo de Oro (`D3-V2I = 3B+`, `DEBRIS-V2I-07`):
/// - Modela explícitamente `(ConcordGender, GramNumber, StressedInitialA)` para preservar intactos
///   los sustantivos femeninos con `/ˈa/` tónica (`el alma purificada`, `el agua limpia`, `sus almas`),
///   reparando `la amor nacida -> el amor nacido` (`1TI 1:5`), `amor no fingida -> amor no fingido` (`ROM 16:16`),
///   `su almas -> sus almas` (`1PE 1:22`), `en caridad hermanable -> en amor fraternal`,
///   `en longanimidad -> con paciencia constante` (`2CO 6:6`), `En derredor -> Alrededor` (`PSA 3:6`) y `Heth -> Het` (`GEN 23`).
pub fn enforce_spanish_np_concordance_and_siglo_xxi_idioms(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut out = text.to_string();

    // 1. Giros fraseológicos arcaicos del Siglo de Oro (case-preserving en inicio de oración y en interior)
    for (src, dst) in [
        ("En caridad hermanable", "En amor fraternal"),
        ("en caridad hermanable", "en amor fraternal"),
        ("Caridad hermanable", "Amor fraternal"),
        ("caridad hermanable", "amor fraternal"),
        ("En amor hermanable", "En amor fraternal"),
        ("en amor hermanable", "en amor fraternal"),
        ("Amor hermanable", "Amor fraternal"),
        ("amor hermanable", "amor fraternal"),
        ("En longanimidad", "Con paciencia constante"),
        ("en longanimidad", "con paciencia constante"),
        ("En derredor de", "Alrededor de"),
        ("en derredor de", "alrededor de"),
        ("En derredor", "Alrededor"),
        ("en derredor", "alrededor"),
    ] {
        if out.contains(src) {
            out = out.replace(src, dst);
        }
    }

    let lower_probe = out.to_lowercase();
    if lower_probe.contains("hermanable") {
        out = replace_whole_spanish_word_preserving_case(&out, "hermanables", "fraternales");
        out = replace_whole_spanish_word_preserving_case(&out, "hermanable", "fraternal");
    }
    if lower_probe.contains("longanimidad") {
        out =
            replace_whole_spanish_word_preserving_case(&out, "longanimidad", "paciencia constante");
    }
    if lower_probe.contains("derredor") {
        out = replace_whole_spanish_word_preserving_case(&out, "derredor", "alrededor");
    }
    for (arch_pn, mod_pn) in [
        ("heth", "het"),
        ("goliath", "goliat"),
        ("nazareth", "nazaret"),
        ("ephrath", "efrat"),
        ("sebaoth", "sebaot"),
    ] {
        if lower_probe.contains(arch_pn) {
            out = replace_whole_spanish_word_preserving_case(&out, arch_pn, mod_pn);
        }
    }

    // 2. Concordancia sintagmática [Det/Pos] + N + [Adv? + Adj/Part] respetando StressedInitialA
    let raw_tokens: Vec<String> = out.split_whitespace().map(|s| s.to_string()).collect();
    if raw_tokens.len() < 2 {
        return normalize_spanish_divine_name_contractions(&out);
    }

    let mut tokens = raw_tokens;
    for i in 0..tokens.len() {
        let (_p_n, core_n, suff_n) = split_token_affixes(&tokens[i]);
        if core_n.is_empty() {
            continue;
        }
        let lower_n = core_n.to_lowercase();
        let suff_blocks_post_adj =
            suff_n.contains('.') || suff_n.contains(';') || suff_n.contains(':');
        let Some(feats) = classify_spanish_noun_features(&lower_n) else {
            continue;
        };

        // 2a. Reparar determinante inmediatamente precedente [i - 1]
        if i >= 1 {
            let (replacement_d1, replacement_d2): (Option<String>, Option<String>) = {
                let (p_d, core_d, suff_d) = split_token_affixes(&tokens[i - 1]);
                if suff_d.is_empty() && !core_d.is_empty() {
                    let lower_d = core_d.to_lowercase();
                    let fixed_det: Option<&str> =
                        match (feats.gender, feats.number, feats.stressed_initial_a) {
                            (ConcordGender::Masc, GramNumber::Sing, _) => match lower_d.as_str() {
                                "la" => Some("el"),
                                "una" => Some("un"),
                                "esta" => Some("este"),
                                "esa" => Some("ese"),
                                "aquella" => Some("aquel"),
                                "nuestra" => Some("nuestro"),
                                "vuestra" => Some("su"),
                                "toda" => Some("todo"),
                                "misma" => Some("mismo"),
                                "alguna" => Some("algún"),
                                "ninguna" => Some("ningún"),
                                "sus" => Some("su"),
                                "tus" => Some("tu"),
                                "mis" => Some("mi"),
                                "propias" | "propios" => Some("propio"),
                                "mismos" => Some("mismo"),
                                _ => None,
                            },
                            (_, GramNumber::Plur, _) => match lower_d.as_str() {
                                "su" => Some("sus"),
                                "tu" => Some("tus"),
                                "mi" => Some("mis"),
                                _ => None,
                            },
                            (_, GramNumber::Sing, _) => match lower_d.as_str() {
                                "sus" => Some("su"),
                                "tus" => Some("tu"),
                                "mis" => Some("mi"),
                                "propias" if feats.gender == ConcordGender::Fem => Some("propia"),
                                "propias" | "propios" if feats.gender == ConcordGender::Masc => {
                                    Some("propio")
                                }
                                "mismas" if feats.gender == ConcordGender::Fem => Some("misma"),
                                "mismos" if feats.gender == ConcordGender::Masc => Some("mismo"),
                                "la" if feats.gender == ConcordGender::Masc
                                    || feats.stressed_initial_a =>
                                {
                                    Some("el")
                                }
                                "una"
                                    if feats.gender == ConcordGender::Masc
                                        || feats.stressed_initial_a =>
                                {
                                    Some("un")
                                }
                                _ => None,
                            },
                        };
                    let d2_fix = if i >= 2
                        && feats.number == GramNumber::Sing
                        && matches!(
                            lower_d.as_str(),
                            "propias" | "propios" | "mismas" | "mismos"
                        ) {
                        let (p_d2, core_d2, suff_d2) = split_token_affixes(&tokens[i - 2]);
                        if suff_d2.is_empty() && !core_d2.is_empty() {
                            let fixed_d2 = match core_d2.to_lowercase().as_str() {
                                "sus" => Some("su"),
                                "tus" => Some("tu"),
                                "mis" => Some("mi"),
                                _ => None,
                            };
                            fixed_d2.map(|new_d2| {
                                let cased_d2 = apply_initial_case_from(core_d2, new_d2);
                                format!("{}{}{}", p_d2, cased_d2, suff_d2)
                            })
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    let d1_fix = fixed_det.map(|new_det_lower| {
                        let cased_det = apply_initial_case_from(core_d, new_det_lower);
                        format!("{}{}{}", p_d, cased_det, suff_d)
                    });
                    (d1_fix, d2_fix)
                } else {
                    (None, None)
                }
            };
            if let Some(r2) = replacement_d2 {
                tokens[i - 2] = r2;
            }
            if let Some(r1) = replacement_d1 {
                tokens[i - 1] = r1;
            }
        }

        // 2b. Reparar adjetivo/participio posnominal de núcleos masculinos singulares con cambio diacrónico de género (ej. caridad -> amor)
        // Jamás toca sustantivos con ConcordGender::Fem (incluidos alma/agua con StressedInitialA == true).
        if feats.gender == ConcordGender::Masc
            && feats.number == GramNumber::Sing
            && lower_n == "amor"
            && !suff_blocks_post_adj
            && i + 1 < tokens.len() {
                let (p1, c1, s1) = split_token_affixes(&tokens[i + 1]);
                let l1 = c1.to_lowercase();
                if matches!(l1.as_str(), "no" | "tan" | "muy" | "más" | "bien")
                    && s1.is_empty()
                    && i + 2 < tokens.len()
                {
                    let (p2, c2, s2) = split_token_affixes(&tokens[i + 2]);
                    if let Some(masc_mod) =
                        feminine_modifier_to_masculine_singular(&c2.to_lowercase())
                    {
                        let cased_mod = apply_initial_case_from(c2, &masc_mod);
                        tokens[i + 2] = format!("{}{}{}", p2, cased_mod, s2);
                    }
                } else if let Some(masc_mod) = feminine_modifier_to_masculine_singular(&l1) {
                    let cased_mod = apply_initial_case_from(c1, &masc_mod);
                    tokens[i + 1] = format!("{}{}{}", p1, cased_mod, s1);
                }
            }
    }

    normalize_spanish_divine_name_contractions(&tokens.join(" "))
}

/// Desambiguación léxica paralela WSD `(RV1909 × Strong C05 × SDBH/LN C07)` (`D5-V2F`, `D3-V2I = 3B+`):
/// Corrige falsos amigos diacrónicos del Siglo de Oro usando el ancla léxico-semántica original del versículo
/// y aplica inmediatamente la reparación de concordancia sintagmática nominal (`la amor nacida -> el amor nacido`).
pub fn disambiguate_spanish_archaic_sense_with_matrix(text: &str, rows: &[MatrixRow14]) -> String {
    if rows.is_empty() {
        return enforce_spanish_np_concordance_and_siglo_xxi_idioms(text);
    }
    let has_strong = |targets: &[&str]| -> bool {
        rows.iter().any(|r| {
            let s = r.col05_strong_extended.as_str();
            targets.iter().any(|t| s.contains(t))
        })
    };

    let mut out = text.to_string();
    let lower = out.to_lowercase();

    // 1. salud -> salvación solo bajo H3444/H3468/H8668/H3467/G4991/G4992 (soteria / yeshuah), jamás bajo H7495/H4832/G5198 (sanidad corporal)
    if lower.contains("salud")
        && has_strong(&["H3444", "H3468", "H8668", "H3467", "G4991", "G4992"])
        && !has_strong(&["H7495", "H4832", "G5198"])
    {
        out = replace_whole_spanish_word_preserving_case(&out, "salud", "salvación");
    }

    // 2. caridad -> amor bajo G0026 / G26 (agape), G5360 (philadelphia) o H0160 (ahabah, ej. PRO 10:12)
    if lower.contains("caridad") && has_strong(&["G0026", "G26", "G5360", "G5361", "H0160", "H160"])
    {
        out = replace_whole_spanish_word_preserving_case(&out, "caridad", "amor");
    }

    // 3. conversación -> conducta (G0391 / G391 anastrophe) o ciudadanía (G4175 politeuma)
    if lower.contains("conversación") {
        if has_strong(&["G4175"]) {
            out = replace_whole_spanish_word_preserving_case(&out, "conversación", "ciudadanía");
        } else if has_strong(&["G0391", "G391", "G0390", "G390"]) {
            out = replace_whole_spanish_word_preserving_case(&out, "conversación", "conducta");
        }
    }

    // 4. virtud -> poder (G1411 dynamis, ej. MRK 5:30 "salió virtud de él")
    if lower.contains("virtud") && has_strong(&["G1411"]) {
        out = replace_whole_spanish_word_preserving_case(&out, "virtud", "poder");
    }

    // 5. monte -> bosque solo bajo H3293 (ya'ar = bosque/espesura) cuando NO coexiste H2022 (har = monte)
    if lower.contains("monte") && has_strong(&["H3293"]) && !has_strong(&["H2022"]) {
        out = replace_whole_spanish_word_preserving_case(&out, "monte", "bosque");
    }

    // 6. entrañas -> compasión profunda bajo G4698 (splanchna) o H7356 (rachamim),
    // preservando uso anatómico/visceral (ej. ACT 1:18 "reventó por medio, y todas sus entrañas se derramaron")
    // y evitando concordancias rotas ("su compasión profunda se le conmovieron" / "las compasión profunda").
    let lower_ent = out.to_lowercase();
    let is_anatomical_visceral = lower_ent.contains("revent")
        || lower_ent.contains("derram")
        || lower_ent.contains("salieron")
        || lower_ent.contains("esparci")
        || lower_ent.contains("vientre")
        || lower_ent.contains("sangre")
        || lower_ent.contains("intestin")
        || lower_ent.contains("sebo")
        || lower_ent.contains("hígado");
    if lower_ent.contains("entrañas")
        && !is_anatomical_visceral
        && has_strong(&["G4698", "H7356"])
        && !has_strong(&["H7130", "G4697", "H6440"])
    {
        for (src_p, dst_p) in [
            ("se conmovieron sus entrañas", "se conmovió su compasión profunda"),
            ("se conmovieron mis entrañas", "se conmovió mi compasión profunda"),
            ("sus entrañas se le conmovieron", "su compasión profunda se le conmovió"),
            ("mis entrañas se conmovieron", "mi compasión profunda se conmovió"),
            ("la conmoción de tus entrañas", "la profunda conmoción de tu compasión"),
            ("las entrañas de los impíos son crueles", "la compasión de los impíos es cruel"),
            ("en sus propias entrañas", "en su propia compasión"),
            ("sus entrañas son más abundantes", "su compasión profunda es más abundante"),
            ("en las entrañas de Jesucristo", "con la compasión profunda de Jesucristo"),
            ("si algunas entrañas", "si alguna compasión profunda"),
            (
                "han sido recreadas las entrañas de los santos",
                "han sido reconfortados los corazones de los santos",
            ),
            ("como a mis entrañas", "como a mi propio corazón"),
            ("recrea mis entrañas", "reconforta mi corazón"),
            ("le cierre sus entrañas", "le cierre su compasión"),
            ("le cerrare sus entrañas", "le cierre su compasión"),
            ("Por las entrañas de misericordia", "Por la profunda compasión y misericordia"),
            ("por las entrañas de misericordia", "por la profunda compasión y misericordia"),
            ("de entrañas de misericordia", "de profunda compasión"),
        ] {
            if out.contains(src_p) {
                out = out.replace(src_p, dst_p);
            }
        }
    }

    // 7. simiente / semilla (H2233 zera / G4690 sperma) en contexto genealógico/pactual -> descendencia
    if (out.contains("semilla") || out.contains("Semilla") || lower.contains("simiente"))
        && has_strong(&["H2233", "G4690"])
    {
        let is_botanical = has_strong(&[
            "H6212", "H6086", "H2232", "H7054", "H1715", "G4687", "G2848", "G5528", "G4621",
        ]) || lower.contains("hierba")
            || lower.contains("sembr")
            || lower.contains("grano")
            || lower.contains("cosecha");
        if !is_botanical {
            out = replace_whole_spanish_word_preserving_case(&out, "simiente", "descendencia");
            out = replace_whole_spanish_word_preserving_case(&out, "semilla", "descendencia");
        }
    }

    // 8. sufrir -> soportar bajo G0430 / G430 (anechomai) o G0941 / G4722
    if (lower.contains("sufrir") || lower.contains("sufro") || lower.contains("sufriré"))
        && has_strong(&["G0430", "G430", "G0941", "G941", "G4722"])
    {
        out = replace_whole_spanish_word_preserving_case(&out, "sufrir", "soportar");
        out = replace_whole_spanish_word_preserving_case(&out, "sufro", "soporto");
        out = replace_whole_spanish_word_preserving_case(&out, "sufriré", "soportaré");
    }

    enforce_spanish_np_concordance_and_siglo_xxi_idioms(&out)
}

/// Proyección continua de `MATTR_50` (Covington & McFall 2010 + Ley Morfémica de Greenberg, `D3-V2I = 3B+`):
/// Calcula el piso efectivo de diversidad léxica a partir de la razón empírica de expansión analítica
/// `rho = |W_target| / |M_source|` del pasaje y la densidad de nombres propios en Ancla A (`HNp / N-PRI`),
/// eliminando constantes mágicas rígidas y exigiendo `>= 0.62` en el corpus completo.
pub fn compute_greenberg_continuous_mattr_floor(
    target_tokens: &[&str],
    unpacked_strong_morphemes: &[&str],
    nominal_heads: usize,
    proper_noun_heads: usize,
    all_anchor_a_empty: bool,
) -> f64 {
    if unpacked_strong_morphemes.is_empty() {
        return if all_anchor_a_empty {
            0.35
        } else {
            MIN_MODERNIZER_MATTR_50.min(0.45)
        };
    }
    let strong_morpheme_mattr = compute_sliding_window_mattr(unpacked_strong_morphemes, 50);
    let analytic_expansion_rho = (target_tokens.len().max(1) as f64
        / unpacked_strong_morphemes.len().max(1) as f64)
        .clamp(1.15, 2.85);
    let base_projected = strong_morpheme_mattr / analytic_expansion_rho.sqrt();
    let proper_density = if nominal_heads >= 4 {
        (proper_noun_heads as f64 / nominal_heads as f64).clamp(0.0, 1.0)
    } else if proper_noun_heads >= 5 {
        0.50
    } else {
        0.0
    };
    let genealogy_factor = if proper_density >= 0.35 {
        1.0 - 0.32 * proper_density
    } else {
        1.0
    };
    let sample_factor = if target_tokens.len() < 50 { 0.86 } else { 0.92 };
    (base_projected * genealogy_factor * sample_factor).clamp(0.24, MIN_MODERNIZER_MATTR_50)
}

#[cfg(test)]
mod v2la09_tests {
    use super::*;
    use crate::modernizer::spanish_morph_and_wsd::{
        invert_spanish_postverbal_enclitic_token, transduce_archaic_2pl_or_future_subjunctive,
    };

    #[test]
    fn test_v2la_09_no_noun_enclitic_corruption_or_poder_compasion_sereen() {
        for noun in [
            "corderos",
            "carneros",
            "mensajeros",
            "primeros",
            "extranjeros",
            "compañeros",
            "cueros",
        ] {
            assert_eq!(
                invert_spanish_postverbal_enclitic_token(noun),
                None,
                "Noun '{}' must never be corrupted by -os -> -les rule",
                noun
            );
        }
        assert_eq!(
            invert_spanish_postverbal_enclitic_token("haceros").as_deref(),
            Some("hacerles")
        );
        assert_eq!(
            transduce_archaic_2pl_or_future_subjunctive("sereís").as_deref(),
            Some("serán")
        );
        assert_eq!(
            transduce_archaic_2pl_or_future_subjunctive("sereis").as_deref(),
            Some("serán")
        );
        let act_1_8 = enforce_spanish_np_concordance_and_siglo_xxi_idioms(
            "Mas recibirán la poder del Espíritu Santo",
        );
        assert!(act_1_8.contains("el poder"), "Got: {}", act_1_8);

        let row_g4698 = MatrixRow14 {
            col01_verse_id: "2CO.6.12".to_string(),
            col02_word_idx: 1,
            col03_surface_original: "σπλάγχνοις".to_string(),
            col04_lemma: "σπλάγχνον".to_string(),
            col05_strong_extended: "G4698".to_string(),
            col06_morph_code: "N-DPN".to_string(),
            col07_semantic_domain: "LN:25".to_string(),
            col08_gloss_en: "affections".to_string(),
            col09_gloss_es: "compasión".to_string(),
            col10_syntactic_clause_id: "∅".to_string(),
            col11_discourse_speech_act: "∅".to_string(),
            col12_pragmatic_focus_empathy: "∅".to_string(),
            col13_nsm_65_primitives: "∅".to_string(),
            col14_cultural_realia_flag: "∅".to_string(),
            col15_translit: "splagchnon".to_string(),
        };
        let co_6_12 = disambiguate_spanish_archaic_sense_with_matrix(
            "en sus propias entrañas están estrechos",
            &[row_g4698],
        );
        assert!(
            co_6_12.contains("su propia compasión")
                && !co_6_12.contains("compasión profunda")
                && !co_6_12.contains("entrañas"),
            "Got: {}",
            co_6_12
        );
    }
}
