use super::*;

/// Guardia contextual de nombres propios bíblicos (`coastalcph/histnorm`).
pub fn is_contextual_proper_noun(core: &str, token_idx: usize, prev_ended_sentence: bool) -> bool {
    let starts_upper = core
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false);
    if !starts_upper {
        return false;
    }
    let lower = core.to_lowercase();
    const BIBLICAL_PROPER_NOUN_ROOTS: &[&str] = &[
        "jericó",
        "silo",
        "apolos",
        "salomón",
        "absalón",
        "faraón",
        "aarón",
        "sión",
        "cedrón",
        "hebrón",
        "gabaón",
        "ajalón",
        "escalón",
        "ecrón",
        "balaam",
        "galaad",
        "israel",
        "jerusalén",
        "abraham",
        "moisés",
        "david",
        "josué",
        "samuel",
        "isaías",
        "jeremías",
        "bildad",
        "eldad",
        "medad",
        "hadad",
        "obed",
        "jared",
    ];
    if BIBLICAL_PROPER_NOUN_ROOTS.contains(&lower.as_str()) {
        return true;
    }
    if core.chars().filter(|c| c.is_alphabetic()).count() >= 2
        && core
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(|c| c.is_uppercase())
    {
        return false;
    }
    if invert_spanish_postverbal_enclitic_token(core).is_some()
        || transduce_archaic_2pl_or_future_subjunctive(core).is_some()
    {
        return false;
    }
    const KNOWN_ARCHAIC_FORMS: &[&str] = &[
        "á",
        "ó",
        "é",
        "ú",
        "fué",
        "fuí",
        "vió",
        "dió",
        "crió",
        "criaron",
        "simiente",
        "simientes",
        "vosotros",
        "vuestro",
        "vuestra",
        "vuestros",
        "vuestras",
        "habéis",
        "sois",
        "estáis",
        "tenéis",
        "sabéis",
        "hacéis",
        "decís",
        "recibís",
        "afanéis",
        "necesitáis",
        "henchid",
        "fructificad",
        "multiplicad",
        "multiplicaos",
        "procread",
        "señoread",
        "sed",
        "lavaos",
        "recostaos",
        "hame",
        "haceros",
        "oisteis",
        "creisteis",
        "empero",
        "aconteció",
        "suertes",
    ];
    if KNOWN_ARCHAIC_FORMS.contains(&lower.as_str()) {
        return false;
    }
    token_idx > 0 && !prev_ended_sentence
}

/// Determina si una palabra española empieza por el fonema vocálico `/i/` (`RAE 2010 § 4.2.1.1`).
#[inline]
pub fn starts_with_spanish_vocalic_i_sound(word: &str) -> bool {
    let clean: String = word
        .trim_start_matches(|c: char| !c.is_alphabetic())
        .chars()
        .flat_map(|c| c.to_lowercase())
        .collect();
    if clean.starts_with("hie")
        || clean.starts_with("hia")
        || clean.starts_with("hio")
        || clean.starts_with("hiu")
        || clean.starts_with("ia")
        || clean.starts_with("ie")
        || clean.starts_with("io")
        || clean.starts_with("iu")
    {
        return false;
    }
    clean.starts_with('i')
        || clean.starts_with('í')
        || clean.starts_with("hi")
        || clean.starts_with("hí")
}

/// Adapta la raíz de un imperativo `2PL` (`-ad`/`-a` + `os`, `-ed`/`-e` + `os`, `-id`/`-í` + `os`)
/// a su base verbal `3PL` de presente de subjuntivo (`ustedes`), lista para `attach_enclitic_with_rae_tilde`.
fn imperative_2pl_stem_to_subjunctive_3pl(stem: &str, conj_vowel: char) -> String {
    match (stem, conj_vowel) {
        ("d", 'a') => "den".to_string(),
        ("est", 'a') => "estén".to_string(),
        ("v", 'a') | ("", 'i') => "vayan".to_string(),
        ("recost", 'a') => "recuesten".to_string(),
        ("acost", 'a') => "acuesten".to_string(),
        ("sent", 'a') => "sienten".to_string(),
        ("esforz", 'a') => "esfuercen".to_string(),
        ("consol", 'a') => "consuelen".to_string(),
        ("avergonz", 'a') => "avergüencen".to_string(),
        ("acord", 'a') => "acuerden".to_string(),
        ("record", 'a') => "recuerden".to_string(),
        ("despert", 'a') => "despierten".to_string(),
        ("cerr", 'a') => "cierren".to_string(),
        ("comenz", 'a') => "comiencen".to_string(),
        ("empez", 'a') => "empiecen".to_string(),
        ("mostr", 'a') => "muestren".to_string(),
        ("cont", 'a') => "cuenten".to_string(),
        ("prob", 'a') => "prueben".to_string(),
        ("rog", 'a') => "rueguen".to_string(),
        ("neg", 'a') => "nieguen".to_string(),
        ("hac", 'e') => "hagan".to_string(),
        ("pon", 'e') => "pongan".to_string(),
        ("ten", 'e') => "tengan".to_string(),
        ("deten", 'e') => "detengan".to_string(),
        ("reten", 'e') => "retengan".to_string(),
        ("absten", 'e') => "abstengan".to_string(),
        ("tra", 'e') => "traigan".to_string(),
        ("v", 'e') => "vean".to_string(),
        ("s", 'e') => "sean".to_string(),
        ("sab", 'e') => "sepan".to_string(),
        ("volv", 'e') => "vuelvan".to_string(),
        ("mov", 'e') => "muevan".to_string(),
        ("encend", 'e') => "enciendan".to_string(),
        ("entend", 'e') => "entiendan".to_string(),
        ("extend", 'e') => "extiendan".to_string(),
        ("defend", 'e') => "defiendan".to_string(),
        ("atend", 'e') => "atiendan".to_string(),
        ("perd", 'e') => "pierdan".to_string(),
        ("conoc", 'e') => "conozcan".to_string(),
        ("reconoc", 'e') => "reconozcan".to_string(),
        ("ofrec", 'e') => "ofrezcan".to_string(),
        ("obedec", 'e') => "obedezcan".to_string(),
        ("permanec", 'e') => "permanezcan".to_string(),
        ("dec", 'i') => "digan".to_string(),
        ("bendec", 'i') => "bendigan".to_string(),
        ("maldec", 'i') => "maldigan".to_string(),
        ("ven", 'i') => "vengan".to_string(),
        ("sal", 'i') => "salgan".to_string(),
        ("o", 'i') | ("o", 'í') => "oigan".to_string(),
        ("hu", 'i') | ("hu", 'í') => "huyan".to_string(),
        ("destru", 'i') => "destruyan".to_string(),
        ("ped", 'i') | ("ped", 'í') => "pidan".to_string(),
        ("serv", 'i') | ("serv", 'í') => "sirvan".to_string(),
        ("segu", 'i') | ("segu", 'í') => "sigan".to_string(),
        ("vest", 'i') | ("vest", 'í') => "vistan".to_string(),
        ("revest", 'i') | ("revest", 'í') => "revistan".to_string(),
        ("ceñ", 'i') | ("ceñ", 'í') => "ciñan".to_string(),
        ("arrepent", 'i') | ("arrepent", 'í') => "arrepientan".to_string(),
        ("convert", 'i') | ("convert", 'í') => "conviertan".to_string(),
        ("mor", 'i') | ("mor", 'í') => "mueran".to_string(),
        ("dorm", 'i') | ("dorm", 'í') => "duerman".to_string(),
        ("reun", 'i') | ("reun", 'í') => "reúnan".to_string(),
        ("hench", 'i') | ("hench", 'í') => "llenen".to_string(),
        ("desalent", 'a') => "desalienten".to_string(),
        ("seg", 'a') => "sieguen".to_string(),
        ("envi", 'a') => "envíen".to_string(),
        ("confi", 'a') => "confíen".to_string(),
        ("gui", 'a') => "guíen".to_string(),
        ("reforz", 'a') => "refuercen".to_string(),
        _ => match conj_vowel {
            'a' => {
                if let Some(sc) = stem.strip_suffix('c') {
                    format!("{}quen", sc)
                } else if let Some(sg) = stem.strip_suffix('g') {
                    format!("{}guen", sg)
                } else if let Some(sz) = stem.strip_suffix('z') {
                    format!("{}cen", sz)
                } else {
                    format!("{}en", stem)
                }
            }
            'e' | 'i' | 'í' => {
                if let Some(sq) = stem.strip_suffix("qu") {
                    format!("{}can", sq)
                } else if let Some(sg) = stem.strip_suffix("gu") {
                    format!("{}gan", sg)
                } else if let Some(sj) = stem.strip_suffix('g') {
                    format!("{}jan", sj)
                } else if let Some(sc) = stem.strip_suffix('c')
                    && sc.ends_with(['a', 'e', 'i', 'o', 'u'])
                {
                    format!("{}zcan", sc)
                } else {
                    format!("{}an", stem)
                }
            }
            _ => format!("{}en", stem),
        },
    }
}

fn is_spanish_past_participle_after_haber(word_lower: &str) -> bool {
    let clean = word_lower.trim_matches(|c: char| !c.is_alphabetic());
    if matches!(
        clean,
        "sido"
            | "dado"
            | "ido"
            | "oído"
            | "leído"
            | "caído"
            | "raído"
            | "roído"
            | "estado"
            | "hecho"
            | "dicho"
            | "visto"
            | "puesto"
            | "muerto"
            | "roto"
            | "abierto"
            | "escrito"
            | "vuelto"
            | "cubierto"
            | "resuelto"
            | "dispuesto"
            | "compuesto"
            | "impuesto"
            | "supuesto"
            | "descubierto"
            | "encubierto"
            | "devuelto"
            | "revuelto"
            | "satisfecho"
            | "previsto"
            | "provisto"
            | "inscrito"
            | "prescrito"
            | "impreso"
            | "frito"
    ) {
        return true;
    }
    if matches!(
        clean,
        "marido"
            | "sonido"
            | "vestido"
            | "ruido"
            | "sentido"
            | "partido"
            | "entendido"
            | "herido"
            | "contenido"
            | "ejido"
            | "nido"
            | "lado"
            | "grado"
            | "prado"
            | "ganado"
            | "pecado"
            | "bocado"
            | "calzado"
            | "criado"
            | "mercado"
            | "soldado"
            | "abogado"
            | "invitado"
            | "senado"
            | "cuñado"
            | "tejido"
            | "apellido"
            | "latido"
            | "gemido"
            | "bramido"
            | "rugido"
            | "silbido"
            | "alarido"
            | "bandido"
            | "olvido"
            | "cuidado"
            | "recado"
            | "pescado"
            | "tratado"
            | "reinado"
            | "mandado"
            | "estrado"
            | "arado"
            | "collado"
            | "vallado"
            | "granado"
    ) {
        return false;
    }
    clean.chars().count() >= 5
        && (clean.ends_with("ado") || clean.ends_with("ido") || clean.ends_with("ído"))
}

/// Transduce un verbo en futuro de subjuntivo (`-are/-iere`) dentro del alcance de una prótasis
/// condicional introducida por `si` (incluyendo cláusulas coordinadas con `y`, `e`, `o`, `ni`),
/// produciendo **presente de indicativo** (`NGLE § 47.8`, `0` `*si + subjuntivo`).
pub fn transduce_future_subjunctive_in_si_protasis(
    core: &str,
    next_word_lower: Option<&str>,
) -> Option<String> {
    let lower = core.to_lowercase();
    let is_cap = core
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false);
    let apply_case = |s: &str| -> String {
        if is_cap {
            let mut ch = s.chars();
            if let Some(f) = ch.next() {
                return format!("{}{}", f.to_uppercase(), ch.as_str());
            }
        }
        s.to_string()
    };

    let locative_or_comitative = next_word_lower
        .map(|nw| {
            matches!(
                nw.trim_matches(|c: char| !c.is_alphabetic()),
                "conmigo" | "contigo" | "consigo" | "con" | "en" | "allí" | "aquí" | "presente"
            )
        })
        .unwrap_or(false);

    #[rustfmt::skip]
    let exact_ind: Option<&str> = match lower.as_str() {
        "fuere" => Some(if locative_or_comitative { "está" } else { "es" }),
        "fueres" => Some(if locative_or_comitative { "estás" } else { "eres" }),
        "fuéremos" => Some(if locative_or_comitative { "estamos" } else { "somos" }),
        "fuereis" | "fueren" => Some(if locative_or_comitative { "están" } else { "son" }),
        "estuviere" => Some("está"),
        "estuvieres" => Some("estás"),
        "estuviereis" | "estuvieren" => Some("están"),
        "hubiere" => Some(
            if next_word_lower.is_some_and(is_spanish_past_participle_after_haber) {
                "ha"
            } else {
                "hay"
            },
        ),
        "hubieres" => Some("has"),
        "hubiereis" | "hubieren" => Some("han"),
        "tuviere" => Some("tiene"),
        "tuvieres" => Some("tienes"),
        "tuviereis" | "tuvieren" => Some("tienen"),
        "hiciere" => Some("hace"),
        "hicieres" => Some("haces"),
        "hiciéremos" => Some("hacemos"),
        "hiciereis" | "hicieren" => Some("hacen"),
        "dijere" => Some("dice"),
        "dijeres" => Some("dices"),
        "dijereis" | "dijeren" => Some("dicen"),
        "diere" => Some("da"),
        "dieres" => Some("das"),
        "diereis" | "dieren" => Some("dan"),
        "viere" => Some("ve"),
        "vieres" => Some("ves"),
        "viereis" | "vieren" => Some("ven"),
        "oyere" => Some("oye"),
        "oyeres" => Some("oyes"),
        "oyereis" | "oyeren" => Some("oyen"),
        "viniere" => Some("viene"),
        "vinieres" => Some("vienes"),
        "viniereis" | "vinieren" => Some("vienen"),
        "pusiere" => Some("pone"),
        "pusieres" => Some("pones"),
        "pusiereis" | "pusieren" => Some("ponen"),
        "quisiere" => Some("quiere"),
        "quisieres" => Some("quieres"),
        "quisiereis" | "quisieren" => Some("quieren"),
        "pudiere" => Some("puede"),
        "pudieres" => Some("puedes"),
        "pudiereis" | "pudieren" => Some("pueden"),
        "supiere" => Some("sabe"),
        "supieres" => Some("sabes"),
        "supiereis" | "supieren" => Some("saben"),
        "trajere" => Some("trae"),
        "trajeres" => Some("traes"),
        "trajereis" | "trajeren" => Some("traen"),
        "cayere" => Some("cae"),
        "cayeres" => Some("caes"),
        "cayereis" | "cayeren" => Some("caen"),
        "saliere" => Some("sale"),
        "salieres" => Some("sales"),
        "saliereis" | "salieren" => Some("salen"),
        "muriere" => Some("muere"),
        "murieres" => Some("mueres"),
        "muriereis" | "murieren" => Some("mueren"),
        "pidiere" => Some("pide"),
        "pidieres" => Some("pides"),
        "pidiereis" | "pidieren" => Some("piden"),
        "sirviere" => Some("sirve"),
        "sirvieres" => Some("sirves"),
        "sirviereis" | "sirvieren" => Some("sirven"),
        "siguiere" => Some("sigue"),
        "siguieres" => Some("sigues"),
        "siguiereis" | "siguieren" => Some("siguen"),
        "huyere" => Some("huye"),
        "huyeres" => Some("huyes"),
        "huyereis" | "huyeren" => Some("huyen"),
        "anduviere" => Some("anda"),
        "anduvieres" => Some("andas"),
        "anduviereis" | "anduvieren" => Some("andan"),
        "volviere" => Some("vuelve"),
        "volvieres" => Some("vuelves"),
        "volviereis" | "volvieren" => Some("vuelven"),
        "perdiere" => Some("pierde"),
        "perdieres" => Some("pierdes"),
        "perdiereis" | "perdieren" => Some("pierden"),
        "durmiere" => Some("duerme"),
        "durmieres" => Some("duermes"),
        "durmiereis" | "durmieren" => Some("duermen"),
        "creyere" => Some("cree"),
        "creyeres" => Some("crees"),
        "creyereis" | "creyeren" => Some("creen"),
        "sentare" => Some("sienta"),
        "sentares" => Some("sientas"),
        "sentaren" => Some("sientan"),
        "encontrare" => Some("encuentra"),
        "encontrares" => Some("encuentras"),
        "encontraren" => Some("encuentran"),
        "cerrare" => Some("cierra"),
        "cerrares" => Some("cierras"),
        "cerraren" => Some("cierran"),
        "confesare" => Some("confiesa"),
        "confesares" => Some("confiesas"),
        "confesaren" => Some("confiesan"),
        "acostare" => Some("acuesta"),
        "acostares" => Some("acuestas"),
        "acostaren" => Some("acuestan"),
        "mostrare" => Some("muestra"),
        "mostrares" => Some("muestras"),
        "mostraren" => Some("muestran"),
        "comenzare" => Some("comienza"),
        "comenzares" => Some("comienzas"),
        "comenzaren" => Some("comienzan"),
        _ => None,
    };
    if let Some(ind) = exact_ind {
        return Some(apply_case(ind));
    }

    let is_present_indicative_iere = matches!(
        lower.as_str(),
        "quiere"
            | "quieres"
            | "quieren"
            | "adquiere"
            | "adquieres"
            | "adquieren"
            | "requiere"
            | "requieres"
            | "requieren"
            | "hiere"
            | "hieres"
            | "hieren"
    ) || lower.ends_with("fiere")
        || lower.ends_with("fieres")
        || lower.ends_with("fieren")
        || lower.ends_with("dhiere")
        || lower.ends_with("giere");

    if !is_present_indicative_iere {
        for &(suff_arch, suff_ind) in &[
            ("iereis", "en"),
            ("ieren", "en"),
            ("ieres", "es"),
            ("iere", "e"),
        ] {
            if let Some(stem) = lower.strip_suffix(suff_arch)
                && stem.chars().count() >= 2
            {
                return Some(apply_case(&format!("{}{}", stem, suff_ind)));
            }
        }
    }

    let is_nominal_ar = matches!(
        lower.as_str(),
        "millares"
            | "olivares"
            | "familiares"
            | "pulgares"
            | "collares"
            | "altares"
            | "lugares"
            | "hogares"
            | "lagares"
            | "pilares"
            | "manjares"
            | "paladares"
            | "mares"
            | "pares"
            | "cantares"
            | "ijares"
    );
    if !is_nominal_ar {
        for &(suff_arch, suff_ind) in &[
            ("areis", "an"),
            ("aren", "an"),
            ("ares", "as"),
            ("are", "a"),
        ] {
            if let Some(stem) = lower.strip_suffix(suff_arch)
                && stem.chars().count() >= 3
            {
                return Some(apply_case(&format!("{}{}", stem, suff_ind)));
            }
        }
    }

    None
}

/// Transductor morfológico productivo `2PL` (`vosotros`: `-áis`, `-éis`, `-ís`, `-asteis`, `-isteis`,
/// `oisteis/creisteis`, `-abais`, `-íais`, `-aseis/-ieseis`, `-arais/-ierais`, `-réis`, imperativos
/// `-ad/-ed/-id` + enclíticos con acentuación prosódica RAE 2010 `§§ 2.2, 4.1.2`) y futuro de subjuntivo.
pub fn transduce_archaic_2pl_or_future_subjunctive(core: &str) -> Option<String> {
    if let Some(exact) = lookup_exact_archaic_verb_or_lexeme(core) {
        return Some(exact);
    }
    let out = transduce_archaic_2pl_or_future_subjunctive_raw(core)?;
    Some(lookup_exact_archaic_verb_or_lexeme(&out).unwrap_or(out))
}

/// Búsqueda léxica exacta sobre el vocabulario arcaico y formas verbales preservando capitalización inicial.
pub(crate) fn lookup_exact_archaic_verb_or_lexeme(core: &str) -> Option<String> {
    let lower = core.to_lowercase();
    let is_cap = core
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false);
    let apply_case = |s: &str| -> String {
        if is_cap {
            let mut ch = s.chars();
            if let Some(f) = ch.next() {
                let up: String = f.to_uppercase().collect();
                return format!("{}{}", up, ch.as_str());
            }
        }
        s.to_string()
    };

    #[rustfmt::skip]
    const EXACT_VERB_MAP: &[(&str, &str)] = &[
        ("habéis", "han"), ("hayáis", "hayan"), ("sois", "son"), ("seáis", "sean"),
        ("estáis", "están"), ("estéis", "estén"), ("vais", "van"), ("vayáis", "vayan"),
        ("dais", "dan"), ("deis", "den"), ("veis", "ven"), ("veáis", "vean"),
        ("oís", "oyen"), ("oigáis", "oigan"), ("decís", "dicen"), ("digáis", "digan"),
        ("venís", "vienen"), ("vengáis", "vengan"), ("salís", "salen"), ("salgáis", "salgan"),
        ("tenéis", "tienen"), ("tengáis", "tengan"), ("hacéis", "hacen"), ("hagáis", "hagan"),
        ("ponéis", "ponen"), ("pongáis", "pongan"), ("traéis", "traen"), ("traigáis", "traigan"),
        ("caéis", "caen"), ("caigáis", "caigan"), ("podéis", "pueden"), ("podáis", "puedan"),
        ("queréis", "quieren"), ("queráis", "quieran"), ("sabéis", "saben"), ("sepáis", "sepan"),
        ("conocéis", "conocen"), ("conozcáis", "conozcan"), ("ofrecéis", "ofrecen"), ("ofrezcáis", "ofrezcan"),
        ("aborrecéis", "aborrecen"), ("aborrezcáis", "aborrezcan"), ("perecéis", "perecen"), ("perezcáis", "perezcan"),
        ("morís", "mueren"), ("muráis", "mueran"), ("dormís", "duermen"), ("durmáis", "duerman"),
        ("pedís", "piden"), ("pidáis", "pidan"), ("servís", "sirven"), ("sirváis", "sirvan"),
        ("seguís", "siguen"), ("sigáis", "sigan"), ("huís", "huyen"), ("huyáis", "huyan"),
        ("destruís", "destruyen"), ("destruyáis", "destruyan"), ("afanéis", "afanen"), ("necesitáis", "necesitan"),
        ("volvéis", "vuelven"), ("movéis", "mueven"), ("enviáis", "envían"), ("enviéis", "envíen"),
        ("enviais", "envían"), ("envieis", "envíen"), ("enviaren", "envíen"), ("enviares", "envíes"), ("enviare", "envíe"),
        ("confiáis", "confían"), ("confiéis", "confíen"), ("confiaren", "confíen"),
        ("guiáis", "guían"), ("guiéis", "guíen"), ("guiaren", "guíen"),
        ("criáis", "crían"), ("criéis", "críen"), ("criaren", "críen"),
        ("desviáis", "desvían"), ("desviéis", "desvíen"), ("desviaren", "desvíen"), ("fiaren", "fíen"),
        ("segáis", "siegan"), ("seguéis", "sieguen"),
        ("segaren", "sieguen"), ("segares", "siegues"), ("segare", "siegue"), ("desalentáis", "desalientan"),
        ("desalentéis", "desalienten"), ("desalentad", "desalienten"), ("pensáis", "piensan"),
        ("cerráis", "cierran"), ("sentáis", "sienten"), ("contáis", "cuenten"), ("mostráis", "muestran"),
        ("probáis", "prueban"), ("rogáis", "ruegan"), ("negáis", "niegan"), ("acordáis", "acuerdan"),
        ("recordáis", "recuerdan"), ("encontráis", "encuentran"), ("avergonzáis", "avergüenzan"),
        ("sembráis", "siembran"), ("comenzáis", "comienzan"), ("empezáis", "empiezan"),
        ("despertáis", "despiertan"), ("consoláis", "consuelan"), ("esforzáis", "esfuerzan"),
        ("entendéis", "entienden"), ("extendéis", "extienden"), ("encendéis", "encienden"),
        ("defendéis", "defienden"), ("atendéis", "atienden"), ("perdéis", "pierden"),
        ("vestís", "visten"), ("revestís", "revisten"), ("ceñís", "ciñen"),
        ("arrepentís", "arrepienten"), ("convertís", "convierten"), ("herís", "hieren"),
        ("sentís", "sienten"), ("mentís", "mienten"), ("perseguís", "persiguen"),
        ("seguís", "siguen"), ("consiguís", "consiguen"), ("proseguís", "prosiguen"),
        ("mintáis", "mientan"), ("mentáis", "mientan"), ("perseguáis", "persigan"),
        ("persigáis", "persigan"), ("negare", "niegue"),
        ("comáis", "coman"), ("bebáis", "beban"), ("temáis", "teman"), ("viváis", "vivan"),
        ("subáis", "suban"), ("abráis", "abran"), ("cubráis", "cubran"), ("recibáis", "reciban"),
        ("escribáis", "escriban"), ("extendáis", "extiendan"), ("entendáis", "entiendan"), ("encendáis", "enciendan"),
        ("defendáis", "defiendan"), ("atendáis", "atiendan"), ("perdáis", "pierdan"), ("volváis", "vuelvan"),
        ("mováis", "muevan"), ("toquéis", "toquen"), ("multipliquéis", "multipliquen"), ("busquéis", "busquen"),
        ("pequéis", "pequen"), ("juzguéis", "juzguen"), ("paguéis", "paguen"), ("lleguéis", "lleguen"),
        ("roguéis", "rueguen"), ("neguéis", "nieguen"), ("ceguéis", "cieguen"), ("penséis", "piensen"),
        ("sembréis", "siembren"), ("cerréis", "cierren"), ("tentéis", "tienten"), ("comencéis", "comiencen"),
        ("empecéis", "empiecen"), ("despertéis", "despierten"), ("acordéis", "acuerden"), ("recordéis", "recuerden"),
        ("contéis", "cuenten"), ("mostréis", "muestren"), ("probéis", "prueben"), ("encontréis", "encuentren"),
        ("avergoncéis", "avergüencen"), ("entréis", "entren"), ("juréis", "juren"), ("matéis", "maten"),
        ("hurtéis", "hurten"), ("codiciéis", "codicien"), ("forniquéis", "forniquen"), ("adulteréis", "adulteren"),
        ("contaminéis", "contaminen"), ("profanéis", "profanen"), ("olvidéis", "olviden"), ("tembléis", "tiemblen"),
        // Imperativos 2PL puros
        ("henchid", "llenen"), ("fructificad", "den fruto"), ("multiplicad", "multiplíquense"), ("multiplicaos", "multiplíquense"),
        ("señoread", "gobiernen"), ("procread", "procreen"), ("uníos", "únanse"), ("idos", "váyanse"),
        ("quitad", "quiten"), ("levantad", "levanten"), ("confortad", "fortalezcan"), ("rodead", "rodeen"),
        ("salvad", "salven"), ("reservad", "reserven"), ("trabajad", "trabajen"), ("atrancad", "atranquen"),
        ("sellad", "sellen"), ("salmead", "canten salmos"), ("titubead", "titubeen"), ("roborad", "fortalezcan"),
        ("embrazad", "empuñen"), ("reforzad", "refuercen"), ("señalad", "señalen"), ("desmochad", "corten"),
        ("lacerad", "rasguen"), ("saquead", "saqueen"), ("reedificad", "reedifiquen"), ("restaurad", "restauren"),
        ("lavad", "laven"), ("recostad", "recuesten"), ("aparejad", "preparen"), ("degollad", "degüellen"),
        ("circuncidad", "circunciden"), ("santificad", "santifiquen"), ("purificad", "purifiquen"), ("limpiad", "limpien"),
        ("edificad", "edifiquen"), ("derribad", "derriben"), ("destruid", "destruyan"), ("bendecid", "bendigan"),
        ("maldecid", "maldigan"), ("mirad", "miren"), ("escuchad", "escuchen"), ("hablad", "hablen"),
        ("llamad", "llamen"), ("buscad", "busquen"), ("tocad", "toquen"), ("juzgad", "juzguen"),
        ("amad", "amen"), ("perdonad", "perdonen"), ("orad", "oren"), ("velad", "velen"),
        ("entrad", "entren"), ("llevad", "lleven"), ("tomad", "tomen"), ("dejad", "dejen"),
        ("echad", "echen"), ("sacad", "saquen"), ("cortad", "corten"), ("quemad", "quemen"),
        ("matad", "maten"), ("guardad", "guarden"), ("andad", "anden"), ("caminad", "caminen"),
        ("esperad", "esperen"), ("alabad", "alaben"), ("cantad", "canten"), ("exaltad", "exalten"),
        ("adorad", "adoren"), ("dad", "den"), ("estad", "estén"), ("id", "vayan"),
        ("venid", "vengan"), ("salid", "salgan"), ("oíd", "oigan"), ("oid", "oigan"),
        ("decid", "digan"), ("pedid", "pidan"), ("servid", "sirvan"), ("seguid", "sigan"),
        ("huid", "huyan"), ("huíd", "huyan"), ("vivid", "vivan"), ("subid", "suban"),
        ("abrid", "abran"), ("cubrid", "cubran"), ("recibid", "reciban"), ("escribid", "escriban"),
        ("partid", "partan"), ("repartid", "repartan"), ("haced", "hagan"), ("poned", "pongan"),
        ("tened", "tengan"), ("traed", "traigan"), ("ved", "vean"), ("creed", "crean"),
        ("temed", "teman"), ("comed", "coman"), ("bebed", "beban"), ("sabed", "sepan"),
        ("conoced", "conozcan"), ("aprended", "aprendan"), ("entended", "entiendan"), ("extended", "extiendan"),
        ("encended", "enciendan"), ("volved", "vuelvan"), ("corred", "corran"), ("esconded", "escondan"),
        ("responded", "respondan"), ("retened", "retengan"), ("permaneced", "permanezcan"), ("ofreced", "ofrezcan"),
        ("obedeced", "obedezcan"), ("agradeced", "agradezcan"), ("reconoced", "reconozcan"), ("fortaleced", "fortalezcan"),
        ("estableced", "establezcan"), ("confiad", "confíen"), ("aullad", "aúllen"), ("pasad", "pasen"),
        ("alzad", "alcen"), ("considerad", "consideren"), ("procurad", "procuren"), ("enviad", "envíen"),
        ("llorad", "lloren"), ("denunciad", "denuncien"), ("pregonad", "pregonen"), ("comprad", "compren"),
        ("clamad", "clamen"), ("rogad", "rueguen"), ("morad", "moren"), ("tornad", "vuelvan"),
        ("load", "alaben"), ("invocad", "invoquen"), ("callad", "callen"), ("celebrad", "celebren"),
        ("pagad", "paguen"), ("aclamad", "aclamen"), ("librad", "libren"), ("enderezad", "enderecen"),
        ("allanad", "allanen"), ("mostrad", "muestren"), ("sacrificad", "sacrifiquen"), ("reposad", "reposen"),
        ("congregad", "congreguen"), ("inclinad", "inclinen"), ("pelead", "peleen"), ("obrad", "obren"),
        ("glorificad", "glorifiquen"), ("derramad", "derramen"), ("descended", "desciendan"), ("coged", "tomen"),
        ("caed", "caigan"), ("recoged", "recojan"), ("barred", "barran"), ("poseed", "posean"),
        ("engrandeced", "engrandezcan"), ("recorred", "recorran"), ("aborreced", "aborrezcan"), ("interceded", "intercedan"),
        ("comprended", "comprendan"), ("escoged", "escojan"), ("romped", "rompan"), ("prended", "prendan"),
        ("escarneced", "escarnezcan"), ("prometed", "prometan"), ("tañed", "tañan"), ("defended", "defiendan"),
        ("atended", "atiendan"), ("socorred", "socorran"), ("leed", "lean"), ("someted", "sometan"),
        ("apercibid", "prepárense"), ("herid", "hieran"), ("atribuid", "atribuyan"), ("dormid", "duerman"),
        ("sacudid", "sacudan"), ("uncid", "unzan"), ("inquirid", "inquieran"), ("restituid", "restituyan"),
        ("añadid", "añadan"), ("prorrumpid", "prorrumpan"), ("cumplid", "cumplan"), ("resistid", "resistan"),
        ("admitid", "admitan"), ("desistid", "desistan"), ("batid", "batan"), ("perseguid", "persigan"),
        ("aplaudid", "aplaudan"), ("proferid", "profieran"), ("ungid", "unjan"), ("ceñid", "ciñan"),
        ("exhibid", "exhiban"), ("discurrid", "discurran"), ("reunid", "reúnan"), ("requerid", "requieran"),
        ("reducid", "reduzcan"), ("séaos", "séales"), ("salúdaos", "salúdense"), ("básteos", "básteles"),
        ("díjeos", "les dije"), ("paréceos", "les parece"), ("hareos", "les haré"),
        ("conversad", "conversen"), ("temblad", "tiemblen"),
        ("abrevad", "abreven"), ("aderezad", "preparen"), ("allegad", "alleguen"),
        ("amparad", "amparen"), ("anunciad", "anuncien"), ("arad", "aren"),
        ("atestiguad", "atestigüen"), ("ayunad", "ayunen"), ("cargad", "carguen"),
        ("cegad", "cieguen"), ("cerrad", "cierren"), ("cobrad", "cobren"),
        ("coced", "cuezan"), ("confirmad", "confirmen"), ("creced", "crezcan"),
        ("descansad", "descansen"), ("disponed", "dispongan"), ("doctrinad", "instruyan"),
        ("endechad", "lamenten"), ("engendrad", "engendren"), ("ensalzad", "ensalcen"),
        ("enseñad", "enseñen"), ("entregad", "entreguen"), ("investigad", "investiguen"),
        ("mejorad", "mejoren"), ("negociad", "negocien"), ("noticiad", "anuncien"),
        ("observad", "observen"), ("palpad", "palpen"), ("parad", "deténganse"),
        ("pensad", "piensen"), ("perseverad", "perseveren"), ("pleitead", "contiendan"),
        ("posad", "posen"), ("predicad", "prediquen"), ("preparad", "preparen"),
        ("prevaricad", "prevariquen"), ("probad", "prueben"), ("proclamad", "proclamen"),
        ("profetizad", "profeticen"), ("publicad", "publiquen"),
        // SLICE-EKO-V2LD-10: imperativos 2PL -ad/-ed/-id verificados + infinitivos -os (0 falsos amigos nominales)
        ("saludad", "saluden"), ("habitad", "habiten"), ("juntad", "junten"), ("contad", "cuenten"),
        ("quedad", "queden"), ("presentad", "presenten"), ("plantad", "planten"), ("mandad", "manden"),
        ("prestad", "presten"), ("ayudad", "ayuden"), ("apartad", "aparten"), ("resucitad", "resuciten"),
        ("meditad", "mediten"), ("sonad", "suenen"), ("sanad", "sanen"), ("honrad", "honren"),
        ("doblad", "doblen"), ("acabad", "acaben"), ("llegad", "lleguen"), ("despachad", "despachen"),
        ("cercad", "cerquen"), ("confesad", "confiesen"), ("besad", "besen"), ("ajad", "ajen"),
        ("alegad", "aleguen"), ("rociad", "rocíen"), ("escalad", "escalen"), ("desamparad", "desamparen"),
        ("tirad", "tiren"), ("talad", "talen"), ("contaminad", "contaminen"), ("sembrad", "siembren"),
        ("segad", "sieguen"), ("reparad", "reparen"), ("vended", "vendan"), ("porfiad", "porfíen"),
        ("sobrellevad", "sobrelleven"), ("amortiguad", "amortigüen"), ("desead", "deseen"),
        ("preguntad", "pregunten"), ("gritad", "griten"), ("atad", "aten"), ("consultad", "consulten"),
        ("despertad", "despierten"), ("aumentad", "aumenten"), ("ejecutad", "ejecuten"),
        ("asentad", "asienten"), ("lamentad", "lamenten"), ("sustentad", "sustenten"),
        ("emparentad", "emparienten"), ("mudad", "muden"), ("untad", "unten"), ("rodad", "rueden"),
        ("aguardad", "aguarden"), ("tratad", "traten"), ("tributad", "tributen"), ("gustad", "gusten"),
        ("recordad", "recuerden"), ("vomitad", "vomiten"), ("enmendad", "enmienden"),
        ("protestad", "protesten"), ("desatad", "desaten"), ("notad", "noten"), ("imitad", "imiten"),
        ("apacentad", "apacienten"), ("reconciliaros", "reconciliarse"), ("circuncidaros", "circuncidarse"),
        ("hartaros", "hartarse"), ("veniros", "venirse"), ("zarandaros", "zarandearlos"),
        ("ensuciándoos", "ensuciándose"), ("engañándoos", "engañándose"), ("inclinándoos", "inclinándose"),
        ("encorvándoos", "encorvándose"), ("hinchándoos", "hinchándose"), ("conformándoos", "conformándose"),
        ("allegándoos", "allegándose"), ("apresurándoos", "apresurándose"), ("acomodándoos", "acomodándose"),
        ("ensuciándoles", "ensuciándose"), ("hartarles", "hartarse"), ("engañándoles", "engañándose"),
        // Presente 2PL en -éis que nunca son futuro (-rar): jamás transducir a -rán
        ("ignoréis", "ignoren"), ("adoréis", "adoren"), ("lloréis", "lloren"),
        ("moréis", "moren"), ("miréis", "miren"), ("oréis", "oren"), ("juréis", "juren"),
        ("esperéis", "esperen"), ("paréis", "paren"), ("desamparéis", "desamparen"),
        ("prosperéis", "prosperen"), ("consagréis", "consagren"), ("apuréis", "apuren"),
        ("azoréis", "azoren"), ("erréis", "yerren"), ("murmuréis", "murmuren"),
        ("obréis", "obren"), ("postréis", "postren"), ("procuréis", "procuren"),
        // Pretérito e imperfecto 2PL (incluyendo variantes RV1909 sin tilde: oisteis, creisteis)
        ("fuisteis", "fueron"), ("visteis", "vieron"), ("disteis", "dieron"), ("dijisteis", "dijeron"),
        ("hicisteis", "hicieron"), ("vinisteis", "vinieron"), ("tuvisteis", "tuvieron"), ("estuvisteis", "estuvieron"),
        ("pusisteis", "pusieron"), ("pudisteis", "pudieron"), ("quisisteis", "quisieron"), ("supisteis", "supieron"),
        ("trajisteis", "trajeron"), ("oísteis", "oyeron"), ("oisteis", "oyeron"), ("creísteis", "creyeron"),
        ("creisteis", "creyeron"), ("leísteis", "leyeron"), ("leisteis", "leyeron"), ("caísteis", "cayeron"),
        ("caisteis", "cayeron"), ("huisteis", "huyeron"), ("erais", "eran"), ("veíais", "veían"),
        // Futuro de subjuntivo (-are / -iere) -> presente de subjuntivo (contexto general relativo/temporal)
        ("fuere", "sea"), ("fueres", "seas"), ("fuéremos", "seamos"), ("fuereis", "sean"),
        ("fueren", "sean"), ("hubiere", "haya"), ("hubieres", "hayas"), ("hubiéremos", "hayamos"),
        ("hubiereis", "hayan"), ("hubieren", "hayan"), ("tuviere", "tenga"), ("tuvieres", "tengas"),
        ("tuviéremos", "tengamos"), ("tuviereis", "tengan"), ("tuvieren", "tengan"), ("estuviere", "esté"),
        ("estuvieres", "estés"), ("estuviereis", "estén"), ("estuvieren", "estén"), ("hiciere", "haga"),
        ("hicieres", "hagas"), ("hiciéremos", "hagamos"), ("hiciereis", "hagan"), ("hicieren", "hagan"),
        ("dijere", "diga"), ("dijeres", "digas"), ("dijéremos", "digamos"), ("dijereis", "digan"),
        ("dijeren", "digan"), ("viniere", "venga"), ("vinieres", "vengas"), ("viniéremos", "vengamos"),
        ("viniereis", "vengan"), ("vinieren", "vengan"), ("pusiere", "ponga"), ("pusieres", "pongas"),
        ("pusiereis", "pongan"), ("pusieren", "pongan"), ("quisiere", "quiera"), ("quisieres", "quieras"),
        ("quisiereis", "quieran"), ("quisieren", "quieran"), ("pudiere", "pueda"), ("pudieres", "puedas"),
        ("pudiereis", "puedan"), ("pudieren", "puedan"), ("supiere", "sepa"), ("supieres", "sepas"),
        ("supiereis", "sepan"), ("supieren", "sepan"), ("viere", "vea"), ("vieres", "veas"),
        ("viéremos", "veamos"), ("viereis", "vean"), ("vieren", "vean"), ("diere", "dé"),
        ("dieres", "des"), ("diereis", "den"), ("dieren", "den"), ("oyere", "oiga"),
        ("oyeres", "oigas"), ("oyereis", "oigan"), ("oyeren", "oigan"), ("trajere", "traiga"),
        ("trajeres", "traigas"), ("trajereis", "traigan"), ("trajeren", "traigan"), ("cayere", "caiga"),
        ("cayeres", "caigas"), ("cayereis", "caigan"), ("cayeren", "caigan"), ("saliere", "salga"),
        ("salieres", "salgas"), ("saliereis", "salgan"), ("salieren", "salgan"), ("muriere", "muera"),
        ("murieres", "mueras"), ("muriereis", "mueran"), ("murieren", "mueran"), ("pidiere", "pida"),
        ("pidieres", "pidas"), ("pidiereis", "pidan"), ("pidieren", "pidan"), ("sirviere", "sirva"),
        ("sirvieres", "sirvas"), ("sirviereis", "sirvan"), ("sirvieren", "sirvan"), ("siguiere", "siga"),
        ("siguieres", "sigas"), ("siguiereis", "sigan"), ("siguieren", "sigan"), ("perseguiere", "persiga"),
        ("perseguieren", "persigan"), ("huyere", "huya"), ("huyeres", "huyas"), ("huyereis", "huyan"),
        ("huyeren", "huyan"), ("comiere", "coma"), ("comieres", "comas"), ("comiereis", "coman"),
        ("comieren", "coman"), ("bebiere", "beba"), ("bebieres", "bebas"), ("bebiereis", "beban"),
        ("bebieren", "beban"), ("viviere", "viva"), ("vivieres", "vivas"), ("viviereis", "vivan"),
        ("vivieren", "vivan"), ("temiere", "tema"), ("temieres", "temas"), ("temiereis", "teman"),
        ("temieren", "teman"), ("creyere", "crea"), ("creyeres", "creas"), ("creyereis", "crean"),
        ("creyeren", "crean"), ("abriere", "abra"), ("abrieres", "abras"), ("abriereis", "abran"),
        ("abrieren", "abran"), ("recibiere", "reciba"), ("recibieres", "recibas"), ("recibiereis", "reciban"),
        ("recibieren", "reciban"), ("subiere", "suba"), ("subieres", "subas"), ("subiereis", "suban"),
        ("subieren", "suban"), ("pecare", "peque"), ("pecares", "peques"), ("pecareis", "pequen"),
        ("pecaren", "pequen"), ("buscare", "busque"), ("buscares", "busques"), ("buscareis", "busquen"),
        ("buscaren", "busquen"), ("tocare", "toque"), ("tocares", "toques"), ("tocareis", "toquen"),
        ("tocaren", "toquen"), ("llegare", "llegue"), ("llegares", "llegues"), ("llegareis", "lleguen"),
        ("llegaren", "lleguen"), ("pagare", "pague"), ("pagares", "pagues"), ("pagareis", "paguen"),
        ("pagaren", "paguen"), ("juzgare", "juzgue"), ("juzgares", "juzgues"), ("juzgareis", "juzguen"),
        ("juzgaren", "juzguen"), ("entregare", "entregue"), ("entregares", "entregues"), ("entregareis", "entreguen"),
        ("entregaren", "entreguen"), ("invocare", "invoque"), ("invocares", "invoques"), ("invocareis", "invoquen"),
        ("invocaren", "invoquen"), ("sacrificare", "sacrifique"), ("sacrificares", "sacrifiques"), ("sacrificareis", "sacrifiquen"),
        ("sacrificaren", "sacrifiquen"), ("santificare", "santifique"), ("santificares", "santifiques"), ("santificareis", "santifiquen"),
        ("santificaren", "santifiquen"), ("multiplicare", "multiplique"), ("multiplicares", "multipliques"), ("multiplicareis", "multipliquen"),
        ("multiplicaren", "multipliquen"), ("edificare", "edifique"), ("edificares", "edifiques"), ("edificareis", "edifiquen"),
        ("edificaren", "edifiquen"), ("alcanzare", "alcance"), ("alcanzares", "alcances"), ("alcanzareis", "alcancen"),
        ("alcanzaren", "alcancen"), ("comenzare", "comience"), ("comenzares", "comiences"), ("comenzareis", "comiencen"),
        ("comenzaren", "comiencen"), ("vituperare", "insulte"), ("vituperaren", "insulten"),
        ("comeréis", "comerán"), ("comereis", "comerán"), ("tocaréis", "tocarán"), ("tocareis", "tocarán"),
        ("moriréis", "morirán"), ("morireis", "morirán"), ("seréis", "serán"), ("sereis", "serán"), ("sereís", "serán"),
        ("haréis", "harán"), ("hareis", "harán"), ("hareís", "harán"),
        ("daréis", "darán"), ("dareis", "darán"), ("dareís", "darán"),
        ("diréis", "dirán"), ("direis", "dirán"), ("direís", "dirán"),
        ("veréis", "verán"), ("vereis", "verán"), ("vereís", "verán"),
        ("iréis", "irán"), ("ireis", "irán"), ("ireís", "irán"),
        ("vendréis", "vendrán"), ("vendreis", "vendrán"), ("vendreís", "vendrán"),
        ("pondréis", "pondrán"), ("pondreis", "pondrán"), ("pondreís", "pondrán"),
        ("tendréis", "tendrán"), ("tendreis", "tendrán"), ("tendreís", "tendrán"),
        ("podréis", "podrán"), ("podreis", "podrán"), ("podreís", "podrán"),
        ("sabréis", "sabrán"), ("sabreis", "sabrán"), ("sabreís", "sabrán"),
        ("saldréis", "saldrán"), ("saldreis", "saldrán"), ("saldreís", "saldrán"),
        ("habréis", "habrán"), ("habreis", "habrán"), ("habreís", "habrán"),
        ("querréis", "querrán"), ("querreis", "querrán"), ("querreís", "querrán"),
        ("recibiréis", "recibirán"), ("recibireis", "recibirán"), ("recibireís", "recibirán"), ("labrare", "labre"), ("labrares", "labres"),
        ("labrareis", "labren"), ("labraren", "labren"), ("hallare", "halle"), ("hallares", "halles"),
        ("hallareis", "hallen"), ("hallaren", "hallen"), ("matare", "mate"), ("matares", "mates"),
        ("matareis", "maten"), ("mataren", "maten"), ("derramare", "derrame"), ("derramares", "derrames"),
        ("derramareis", "derramen"), ("derramaren", "derramen"), ("bendijere", "bendiga"), ("bendijeres", "bendigas"),
        ("bendijereis", "bendigan"), ("bendijeren", "bendigan"), ("maldijere", "maldiga"), ("maldijeres", "maldigas"),
        ("maldijereis", "maldigan"), ("maldijeren", "maldigan"), ("anduviere", "ande"), ("anduvieres", "andes"),
        ("anduviereis", "anden"), ("anduvieren", "anden"), ("durmiere", "duerma"), ("durmieres", "duermas"),
        ("durmiereis", "duerman"), ("durmieren", "duerman"), ("volviere", "vuelva"), ("volvieres", "vuelvas"),
        ("volviereis", "vuelvan"), ("volvieren", "vuelvan"), ("perdiere", "pierda"), ("perdieres", "pierdas"),
        ("perdiereis", "pierdan"), ("perdieren", "pierdan"), ("extendiere", "extienda"), ("extendieres", "extiendas"),
        ("extendiereis", "extiendan"), ("extendieren", "extiendan"), ("descendiere", "descienda"), ("descendieres", "desciendas"),
        ("descendieren", "desciendan"), ("convirtiere", "convierta"), ("convirtieres", "conviertas"), ("convirtiereis", "conviertan"),
        ("convirtieren", "conviertan"), ("escogiere", "escoja"), ("escogieres", "escojas"), ("escogiereis", "escojan"),
        ("escogieren", "escojan"), ("venciere", "venza"), ("vencieres", "venzas"), ("venciereis", "venzan"),
        ("vencieren", "venzan"), ("sentare", "siente"), ("sentares", "sientes"), ("sentaren", "sienten"),
        ("encontrare", "encuentre"), ("encontrares", "encuentres"), ("encontraren", "encuentren"), ("cerrare", "cierre"),
        ("cerrares", "cierres"), ("cerraren", "cierren"), ("confesare", "confiese"), ("confesares", "confieses"),
        ("confesaren", "confiesen"), ("hollare", "huelle"), ("hollares", "huelles"), ("hollaren", "huellen"),
        ("acostare", "acueste"), ("acostares", "acuestes"), ("acostaren", "acuesten"), ("sembrare", "siembre"),
        ("sembrares", "siembres"), ("sembraren", "siembren"), ("mostrare", "muestre"), ("mostrares", "muestres"),
        ("mostraren", "muestren"), ("pluguiere", "plazca"),
        // Formas arcaicas y léxico técnico residual AT (`GAP-V2LE-07`, `LEV 11`, `EXO 39`, `GEN 15/49`)
        ("herodión", "garza"), ("caradrión", "chorlito"), ("onocrótalo", "pelícano"),
        ("somormujo", "zampullín"), ("calamón", "gallareta"), ("buho", "búho"), ("buhos", "búhos"),
        ("puerco", "cerdo"), ("puercos", "cerdos"), ("cabalgue", "monte"), ("cabalguen", "monten"),
        ("chapeos", "turbantes"), ("chapeo", "turbante"), ("pañetes", "prendas"),
        ("archeros", "arqueros"), ("archero", "arquero"),
        ("asaetearon", "flecharon"), ("asaetear", "flechar"), ("asaetean", "flechan"), ("asaetea", "flecha"), ("asaeteen", "flechen"), ("asaeteado", "flechado"), ("asaeteará", "flechará"),
        ("tendréislo", "lo tendrán"), ("tendréisla", "la tendrán"), ("tendréislos", "los tendrán"), ("tendréislas", "las tendrán"),
        ("tomaréislo", "lo tomarán"),
        ("hetheos", "hititas"), ("hetheo", "hitita"),
        ("pherezeos", "ferezeos"), ("pherezeo", "ferezeo"),
        ("raphaitas", "refaítas"), ("raphaita", "refaíta"),
        ("amorrheos", "amorreos"), ("amorrheo", "amorreo"),
        ("echanselo", "se lo echan"), ("llévanlo", "lo llevan"), ("asiéntanlo", "lo asientan"), ("danle", "le dan"),
        ("dí", "di"),
    ];

    for &(k, v) in EXACT_VERB_MAP {
        if lower == k {
            return Some(apply_case(v));
        }
    }

    None
}

fn transduce_archaic_2pl_or_future_subjunctive_raw(core: &str) -> Option<String> {
    let lower = core.to_lowercase();
    let is_cap = core
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false);
    let apply_case = |s: &str| -> String {
        if is_cap {
            let mut ch = s.chars();
            if let Some(f) = ch.next() {
                let up: String = f.to_uppercase().collect();
                return format!("{}{}", up, ch.as_str());
            }
        }
        s.to_string()
    };

    // 1. Imperativos 2PL reflexivos `-aos`, `-eos`, `-íos` con acentuación prosódica algorítmica RAE
    // (Cero sufijo `-ios` sin tilde para jamás alterar sustantivos/adjetivos como `sabios`, `labios`, `juicios`;
    // y en `-eos` solo raíces verbales reflexivas reales para jamás alterar gentilicios bíblicos `amorrheos`, `nethineos`, `hetheos`).
    if let Some(stem) = lower.strip_suffix("aos")
        && !stem.is_empty()
        && lower != "caos"
    {
        let base_3pl = imperative_2pl_stem_to_subjunctive_3pl(stem, 'a');
        let accented = attach_enclitic_with_rae_tilde(&base_3pl, "se");
        return Some(apply_case(&accented));
    }
    if let Some(stem) = lower.strip_suffix("eos")
        && matches!(
            lower.as_str(),
            "volveos"
                | "poneos"
                | "haceos"
                | "escogeos"
                | "deteneos"
                | "compadeceos"
                | "escondeos"
                | "trasponeos"
                | "meteos"
                | "entonteceos"
                | "desvaneceos"
                | "someteos"
                | "absteneos"
                | "manteneos"
                | "moveos"
                | "atendeos"
                | "extendeos"
                | "defendeos"
                | "retened"
        )
    {
        let base_3pl = imperative_2pl_stem_to_subjunctive_3pl(stem, 'e');
        let accented = attach_enclitic_with_rae_tilde(&base_3pl, "se");
        return Some(apply_case(&accented));
    }
    if let Some(stem) = lower.strip_suffix("íos")
        && !stem.is_empty()
        && !matches!(
            lower.as_str(),
            "dios"
                | "ríos"
                | "míos"
                | "tíos"
                | "fríos"
                | "impíos"
                | "vacíos"
                | "judíos"
                | "navíos"
                | "señoríos"
                | "atavíos"
                | "desvaríos"
                | "albedríos"
                | "gentíos"
                | "estíos"
                | "plantíos"
                | "rocíos"
                | "cabríos"
                | "píos"
                | "tardíos"
                | "sombríos"
                | "extravíos"
                | "bríos"
                | "críos"
                | "líos"
        )
    {
        let base_3pl = imperative_2pl_stem_to_subjunctive_3pl(stem, 'í');
        let accented = attach_enclitic_with_rae_tilde(&base_3pl, "se");
        return Some(apply_case(&accented));
    }

    // 2. Imperativos 2PL con enclítico no reflexivo (`decidle -> díganle`, `dadme -> denme`, `dadmelo -> dénmelo`, `traedlo -> tráiganlo`)
    const IMP_CLITICS: &[&str] = &[
        "melo", "mela", "melos", "melas", "noslo", "nosla", "selo", "sela", "selos", "selas",
        "los", "las", "les", "nos", "lo", "la", "le", "me",
    ];
    for &clitic in IMP_CLITICS {
        if let Some(before_clitic) = lower.strip_suffix(clitic) {
            for (imp_suf, conj_v) in [("ad", 'a'), ("ed", 'e'), ("id", 'i'), ("íd", 'í')] {
                if let Some(stem) = before_clitic.strip_suffix(imp_suf)
                    && !stem.is_empty()
                {
                    let base_3pl = imperative_2pl_stem_to_subjunctive_3pl(stem, conj_v);
                    let accented = attach_enclitic_with_rae_tilde(&base_3pl, clitic);
                    return Some(apply_case(&accented));
                }
            }
        }
    }

    // 3. Subjuntivo imperfecto 2PL (`-aseis/-ieseis/-arais/-ierais`) + indicativo/futuro 2PL
    for (arch_suf, mod_suf) in [
        ("ieseis", "iesen"),
        ("aseis", "asen"),
        ("ierais", "ieran"),
        ("arais", "aran"),
        ("asteis", "aron"),
        ("isteis", "ieron"),
        ("abais", "aban"),
        ("íais", "ían"),
        ("réis", "rán"),
    ] {
        if let Some(stem) = lower.strip_suffix(arch_suf)
            && stem.chars().count() >= 2
        {
            if arch_suf == "réis"
                && !(lower.ends_with("aréis")
                    || lower.ends_with("eréis")
                    || lower.ends_with("iréis")
                    || matches!(
                        stem,
                        "ha" | "di"
                            | "ve"
                            | "vend"
                            | "pond"
                            | "tend"
                            | "pod"
                            | "sab"
                            | "sald"
                            | "hab"
                            | "querr"
                            | "vald"
                            | "cab"
                    ))
            {
                continue;
            }
            // verbos en -j- (`dijeseis`, `trajeseis`, `hicierais` ya tienen 'i' salvo `dijeseis/trajeseis`)
            return Some(apply_case(&format!("{}{}", stem, mod_suf)));
        }
    }
    if let Some(stem) = lower.strip_suffix("eseis")
        && (stem.ends_with('j') || stem.ends_with('ñ') || stem.ends_with("ll") || stem == "fu")
    {
        return Some(apply_case(&format!("{}esen", stem)));
    }
    if let Some(stem) = lower.strip_suffix("erais")
        && (stem.ends_with('j') || stem.ends_with('ñ') || stem.ends_with("ll") || stem == "fu")
    {
        return Some(apply_case(&format!("{}eran", stem)));
    }

    if let Some(stem) = lower.strip_suffix("áis")
        && stem.chars().count() >= 2
    {
        return Some(apply_case(&format!("{}an", stem)));
    }
    if let Some(stem) = lower.strip_suffix("éis")
        && stem.chars().count() >= 2
        && !matches!(lower.as_str(), "seis" | "dieciséis" | "veintiséis")
    {
        return Some(apply_case(&format!("{}en", stem)));
    }
    if let Some(st_re) = lower
        .strip_suffix("reís")
        .or_else(|| lower.strip_suffix("reis"))
        && st_re.chars().count() >= 2
        && !matches!(
            lower.as_str(),
            "creís" | "leís" | "freís" | "reís" | "sonreís"
        )
    {
        return Some(apply_case(&format!("{}rán", st_re)));
    }
    if let Some(stem) = lower.strip_suffix("ís")
        && stem.chars().count() >= 2
        && !stem.ends_with('e')
        && !matches!(lower.as_str(), "país" | "anís" | "parís" | "luís" | "gris")
    {
        return Some(apply_case(&format!("{}en", stem)));
    }

    // 4. Futuro de subjuntivo productivo fuera de prótasis `si` -> presente de subjuntivo
    let is_present_indicative_iere = matches!(
        lower.as_str(),
        "quiere"
            | "quieres"
            | "quieren"
            | "adquiere"
            | "adquieres"
            | "adquieren"
            | "requiere"
            | "requieres"
            | "requieren"
            | "inaniere"
            | "hiere"
            | "hieres"
            | "hieren"
    ) || lower.ends_with("fiere")
        || lower.ends_with("fieres")
        || lower.ends_with("fieren")
        || lower.ends_with("dhiere")
        || lower.ends_with("dhieres")
        || lower.ends_with("dhieren")
        || lower.ends_with("giere")
        || lower.ends_with("gieres")
        || lower.ends_with("gieren");

    if !is_present_indicative_iere {
        for &(suff_arch, suff_zc, suff_reg) in &[
            ("iereis", "zcan", "an"),
            ("ieren", "zcan", "an"),
            ("ieres", "zcas", "as"),
            ("iere", "zca", "a"),
        ] {
            if let Some(stem) = lower.strip_suffix(suff_arch)
                && stem.chars().count() >= 2
            {
                if let Some(before_c) = stem.strip_suffix('c')
                    && before_c.ends_with(['a', 'e', 'i', 'o', 'u'])
                {
                    return Some(apply_case(&format!("{}{}", before_c, suff_zc)));
                }
                return Some(apply_case(&format!("{}{}", stem, suff_reg)));
            }
        }
    }

    let is_nominal_or_present_ar = matches!(
        lower.as_str(),
        "millares"
            | "olivares"
            | "familiares"
            | "pulgares"
            | "collares"
            | "altares"
            | "lugares"
            | "hogares"
            | "lagares"
            | "pilares"
            | "manjares"
            | "paladares"
            | "particulares"
            | "singulares"
            | "regulares"
            | "seculares"
            | "militares"
            | "ejemplares"
            | "escolares"
            | "solares"
            | "polares"
            | "lunares"
            | "auxiliares"
            | "similares"
            | "vulgares"
            | "cantares"
            | "ijares"
            | "telares"
            | "palmares"
            | "cañares"
            | "pinares"
            | "cedrares"
            | "mares"
            | "pares"
            | "declare"
            | "declares"
            | "desampare"
            | "desampares"
            | "ampare"
            | "ampares"
            | "prepare"
            | "prepares"
            | "separe"
            | "separes"
            | "repare"
            | "repares"
            | "compare"
            | "compares"
            | "aclare"
            | "aclares"
            | "equipare"
            | "equipares"
            | "encare"
            | "encares"
            | "pare"
            | "vare"
            | "vares"
            | "are"
            | "ares"
    );

    if !is_nominal_or_present_ar {
        for &(suff_arch, suff_e) in &[
            ("areis", "en"),
            ("aren", "en"),
            ("ares", "es"),
            ("are", "e"),
        ] {
            if let Some(stem) = lower.strip_suffix(suff_arch)
                && stem.chars().count() >= 3
            {
                let adapted = if let Some(s_c) = stem.strip_suffix('c') {
                    format!("{}qu{}", s_c, suff_e)
                } else if let Some(s_g) = stem.strip_suffix('g') {
                    format!("{}gu{}", s_g, suff_e)
                } else if let Some(s_z) = stem.strip_suffix('z') {
                    format!("{}c{}", s_z, suff_e)
                } else {
                    format!("{}{}", stem, suff_e)
                };
                return Some(apply_case(&adapted));
            }
        }
    }
    None
}

#[cfg(test)]
mod v2lfa_01_transducer_tests {
    use super::*;

    #[test]
    fn test_hubiere_protasis_participle_vs_existential_and_lev_archaic_forms() {
        assert_eq!(
            transduce_future_subjunctive_in_si_protasis("hubiere", Some("sido")).as_deref(),
            Some("ha")
        );
        assert_eq!(
            transduce_future_subjunctive_in_si_protasis("hubiere", Some("dado")).as_deref(),
            Some("ha")
        );
        assert_eq!(
            transduce_future_subjunctive_in_si_protasis("hubiere", Some("hambre")).as_deref(),
            Some("hay")
        );
        assert_eq!(
            transduce_future_subjunctive_in_si_protasis("hubiere", Some("pecado")).as_deref(),
            Some("hay")
        );
        for (arch, modern) in [
            ("herodión", "garza"),
            ("caradrión", "chorlito"),
            ("onocrótalo", "pelícano"),
            ("somormujo", "zampullín"),
            ("calamón", "gallareta"),
            ("buho", "búho"),
            ("cabalgue", "monte"),
            ("cabalgare", "monte"),
            ("cabalguen", "monten"),
            ("chapeos", "turbantes"),
            ("pañetes", "prendas"),
            ("archeros", "arqueros"),
            ("asaetearon", "flecharon"),
            ("asaetean", "flechan"),
            ("asaeteado", "flechado"),
            ("asaeteará", "flechará"),
            ("tendréislo", "lo tendrán"),
            ("tendréislos", "los tendrán"),
            ("puerco", "cerdo"),
            ("Hetheos", "Hititas"),
            ("Pherezeos", "Ferezeos"),
            ("Raphaitas", "Refaítas"),
        ] {
            assert_eq!(
                transduce_archaic_2pl_or_future_subjunctive(arch).as_deref(),
                Some(modern),
                "Failed modernizing archaic form '{arch}'"
            );
        }
    }
}
