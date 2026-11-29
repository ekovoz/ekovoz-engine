//! Morfología Diacrónica Española Nivel L0, Acentuación Prosódica Algorítmica RAE 2010 (`§§ 2.2, 4.1.2`)
//! y Alcance Coordinado de Prótasis Condicional (`+COND_PROTASIS`, NGLE `§ 47.8`) (`D4-V2F`, `D10-V2F`, `SLICE-EKO-V2I-04`).

#[inline]
fn is_strong_unaccented_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'o')
}

#[inline]
fn is_accented_vowel(c: char) -> bool {
    matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ú')
}

#[inline]
fn is_spanish_vowel(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'ü' | 'á' | 'é' | 'í' | 'ó' | 'ú'
    )
}

#[inline]
fn strip_vowel_tilde(c: char) -> char {
    match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' => 'u',
        other => other,
    }
}

#[inline]
fn add_vowel_tilde(c: char) -> char {
    match c {
        'a' => 'á',
        'e' => 'é',
        'i' => 'í',
        'o' => 'ó',
        'u' => 'ú',
        other => other,
    }
}

#[inline]
fn forms_spanish_diphthong(v1: char, v2: char) -> bool {
    // Dos vocales fuertes (o débil tónica í/ú que actúa como fuerte en hiato) forman hiato
    if (is_strong_unaccented_vowel(v1) || matches!(v1, 'á' | 'é' | 'ó'))
        && (is_strong_unaccented_vowel(v2) || matches!(v2, 'á' | 'é' | 'ó'))
    {
        return false;
    }
    if matches!(v1, 'í' | 'ú') || matches!(v2, 'í' | 'ú') {
        return false;
    }
    if v1 == v2 {
        return false;
    }
    true
}

#[inline]
fn is_inseparable_onset_pair(c1: char, c2: char) -> bool {
    (c1 == 'c' && c2 == 'h')
        || (c1 == 'l' && c2 == 'l')
        || (c1 == 'r' && c2 == 'r')
        || (matches!(c1, 'p' | 'b' | 'f' | 'c' | 'g') && matches!(c2, 'l' | 'r'))
        || (matches!(c1, 't' | 'd') && c2 == 'r')
}

/// Silabea una palabra española en minúsculas devolviendo los rangos de índices de `chars` por sílaba
/// conforme a la Ortografía de la lengua española (`RAE 2010 § 2.2`).
pub fn syllabify_spanish_chars(chars: &[char]) -> Vec<(usize, usize)> {
    let n = chars.len();
    if n == 0 {
        return Vec::new();
    }
    // Identificar núcleos vocálicos (diptongos/triptongos unidos, incluyendo qu/gu + e/i)
    let mut nuclei: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        // 'u' muda en que/qui/gue/gui
        if (c == 'q' || c == 'g')
            && i + 2 < n
            && chars[i + 1] == 'u'
            && matches!(chars[i + 2], 'e' | 'i' | 'é' | 'í')
        {
            i += 2;
            continue;
        }
        if is_spanish_vowel(c) {
            let start = i;
            let mut end = i + 1;
            while end < n {
                // Saltar 'h' muda intervocálica solo si forma diptongo (ej. ahu-yen-tar, prohi-bir)
                if chars[end] == 'h'
                    && end + 1 < n
                    && is_spanish_vowel(chars[end + 1])
                    && forms_spanish_diphthong(chars[end - 1], chars[end + 1])
                {
                    end += 2;
                    continue;
                }
                if is_spanish_vowel(chars[end])
                    && forms_spanish_diphthong(chars[end - 1], chars[end])
                {
                    end += 1;
                } else {
                    break;
                }
            }
            nuclei.push((start, end));
            i = end;
        } else {
            i += 1;
        }
    }

    if nuclei.len() <= 1 {
        return vec![(0, n)];
    }

    let mut boundaries: Vec<usize> = Vec::with_capacity(nuclei.len() + 1);
    boundaries.push(0);
    for k in 0..(nuclei.len() - 1) {
        let prev_end = nuclei[k].1;
        let next_start = nuclei[k + 1].0;
        // Si antes de next_start había 'qu' o 'gu' con 'u' muda, el clúster consonántico termina antes de 'q'/'g'
        let eff_next_start = if next_start >= 2
            && chars[next_start - 1] == 'u'
            && matches!(chars[next_start - 2], 'q' | 'g')
            && matches!(chars[next_start], 'e' | 'i' | 'é' | 'í')
            && next_start - 2 >= prev_end
        {
            next_start - 2
        } else {
            next_start
        };
        let cons_len = eff_next_start.saturating_sub(prev_end);
        let split_at = match cons_len {
            0 => eff_next_start,
            1 => prev_end, // V - C V
            2 => {
                if is_inseparable_onset_pair(chars[prev_end], chars[prev_end + 1]) {
                    prev_end
                } else {
                    prev_end + 1
                }
            }
            3 => {
                if is_inseparable_onset_pair(chars[prev_end + 1], chars[prev_end + 2]) {
                    prev_end + 1
                } else {
                    prev_end + 2
                }
            }
            _ => eff_next_start.saturating_sub(2),
        };
        boundaries.push(split_at);
    }
    boundaries.push(n);

    let mut out = Vec::with_capacity(boundaries.len() - 1);
    for w in boundaries.windows(2) {
        if w[0] < w[1] {
            out.push((w[0], w[1]));
        }
    }
    out
}

/// Adjunta uno o dos pronombres enclíticos a una base verbal finita (`3PL` imperativo/subjuntivo)
/// aplicando algorítmicamente la regla general de acentuación gráfica `RAE 2010 §§ 2.2, 4.1.2`:
/// - `laven + se -> lávense` (esdrújula)
/// - `recuesten + se -> recuéstense` (esdrújula)
/// - `digan + le -> díganle` (esdrújula)
/// - `den + me -> denme`, `den + se -> dense` (bisílaba llana en vocal -> sin tilde)
/// - `den + melo -> dénmelo` (esdrújula -> con tilde)
/// - `reúnan + se -> reúnanse` (conserva tilde de hiato / esdrújula)
pub fn attach_enclitic_with_rae_tilde(base_verb_lower: &str, clitic_lower: &str) -> String {
    let base_chars: Vec<char> = base_verb_lower.chars().collect();
    if base_chars.is_empty() {
        return clitic_lower.to_string();
    }
    let base_sylls = syllabify_spanish_chars(&base_chars);
    if base_sylls.is_empty() {
        return format!("{}{}", base_verb_lower, clitic_lower);
    }

    // Determinar índice del carácter vocálico tónico en base_chars
    let explicit_tilde_pos = base_chars.iter().position(|&c| is_accented_vowel(c));
    let stressed_syll_idx = if let Some(pos) = explicit_tilde_pos {
        base_sylls
            .iter()
            .position(|&(s, e)| pos >= s && pos < e)
            .unwrap_or(base_sylls.len() - 1)
    } else if base_sylls.len() == 1 {
        0
    } else {
        let last_ch = *base_chars.last().unwrap();
        if is_spanish_vowel(last_ch) || matches!(last_ch, 'n' | 's') {
            base_sylls.len() - 2
        } else {
            base_sylls.len() - 1
        }
    };

    let (s_start, s_end) = base_sylls[stressed_syll_idx];
    // Elegir la vocal núcleo tónica dentro de la sílaba tónica
    let stressed_char_idx = if let Some(pos) = explicit_tilde_pos {
        pos
    } else {
        let mut chosen = None;
        for (idx, &ch) in base_chars.iter().enumerate().take(s_end).skip(s_start) {
            // Saltar 'u' muda de qu/gu
            if ch == 'u'
                && idx > 0
                && matches!(base_chars[idx - 1], 'q' | 'g')
                && idx + 1 < base_chars.len()
                && matches!(base_chars[idx + 1], 'e' | 'i')
            {
                continue;
            }
            if is_strong_unaccented_vowel(ch) {
                chosen = Some(idx);
                break;
            }
            if is_spanish_vowel(ch) {
                // En diptongo ui/iu sin vocal fuerte, la tónica es la segunda débil
                chosen = Some(idx);
            }
        }
        chosen.unwrap_or(s_start)
    };

    let preserves_hiatus_tilde = matches!(base_chars[stressed_char_idx], 'í' | 'ú')
        && ((stressed_char_idx > 0
            && is_strong_unaccented_vowel(strip_vowel_tilde(base_chars[stressed_char_idx - 1])))
            || (stressed_char_idx + 1 < base_chars.len()
                && is_strong_unaccented_vowel(strip_vowel_tilde(
                    base_chars[stressed_char_idx + 1],
                ))));

    let mut combined: Vec<char> = base_chars
        .iter()
        .map(|&c| strip_vowel_tilde(c))
        .chain(clitic_lower.chars())
        .collect();
    if preserves_hiatus_tilde {
        combined[stressed_char_idx] = add_vowel_tilde(combined[stressed_char_idx]);
        return combined.into_iter().collect();
    }

    let comb_sylls = syllabify_spanish_chars(&combined);
    let comb_stressed_syll = comb_sylls
        .iter()
        .position(|&(s, e)| stressed_char_idx >= s && stressed_char_idx < e)
        .unwrap_or(0);

    let total_sylls = comb_sylls.len();
    let dist_from_end = total_sylls.saturating_sub(1 + comb_stressed_syll);
    let ends_vowel_n_s = combined
        .last()
        .map(|&c| is_spanish_vowel(c) || matches!(c, 'n' | 's'))
        .unwrap_or(false);

    let needs_tilde = if total_sylls <= 1 {
        false
    } else if dist_from_end >= 2 {
        // Esdrújula o sobreesdrújula -> siempre lleva tilde
        true
    } else if dist_from_end == 1 {
        // Llana -> lleva tilde si NO termina en vocal, n o s
        !ends_vowel_n_s
    } else {
        // Aguda -> lleva tilde si termina en vocal, n o s
        ends_vowel_n_s
    };

    if needs_tilde {
        combined[stressed_char_idx] = add_vowel_tilde(combined[stressed_char_idx]);
    }
    combined.into_iter().collect()
}

/// Desacentúa hiatos/diptongos pre-RAE-1999 (`destituídos -> destituidos`, `huído -> huido`,
/// `destruír -> destruir`, `fuí -> fui`, `huí -> hui`) respetando agudas bisílabas legítimas (`destruí`).
pub fn normalize_pre1999_spanish_ui_diphthong_tilde(core: &str) -> Option<String> {
    let lower = core.to_lowercase();
    let apply_case = |res_lower: &str| -> String {
        let all_upper = core.chars().filter(|c| c.is_alphabetic()).count() >= 2
            && core
                .chars()
                .filter(|c| c.is_alphabetic())
                .all(|c| c.is_uppercase());
        if all_upper {
            return res_lower.to_uppercase();
        }
        let starts_upper = core
            .chars()
            .next()
            .map(|c| c.is_uppercase())
            .unwrap_or(false);
        if starts_upper {
            let mut ch = res_lower.chars();
            if let Some(f) = ch.next() {
                let up: String = f.to_uppercase().collect();
                return format!("{}{}", up, ch.as_str());
            }
        }
        res_lower.to_string()
    };

    if matches!(lower.as_str(), "huí" | "fuí" | "luí") {
        return Some(apply_case(&lower.replace('í', "i")));
    }
    for (old_suf, new_suf) in [
        ("uído", "uido"),
        ("uída", "uida"),
        ("uídos", "uidos"),
        ("uídas", "uidas"),
        ("uír", "uir"),
    ] {
        if let Some(stem) = lower.strip_suffix(old_suf) {
            return Some(apply_case(&format!("{}{}", stem, new_suf)));
        }
    }
    None
}

/// Invierte de forma productiva un verbo en pretérito/imperfecto/presente/futuro o auxiliar `haber`
/// con pronombre enclítico post-verbal del siglo XVI/XIX (`santificólo -> lo santificó`,
/// `ojeábalas -> las ahuyentaba`, `hame -> me ha`, `habíanle -> le habían`).
pub fn invert_spanish_postverbal_enclitic_token(token: &str) -> Option<String> {
    let lead_end = token
        .char_indices()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, _)| i)
        .unwrap_or(token.len());
    if lead_end == token.len() {
        return None;
    }
    let trail_start = token
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_alphabetic())
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    if trail_start <= lead_end {
        return None;
    }

    let prefix_punct = &token[..lead_end];
    let core = &token[lead_end..trail_start];
    let suffix_punct = &token[trail_start..];
    let lower = core.to_lowercase();

    // Gerundios con -os se adaptan a 3PL (-los/-les/-se) sin invertir proclíticamente ni corromper -los/-nos
    if lower.contains("ándo") || lower.contains("iéndo") || lower.contains("yendo") {
        if matches!(
            lower.as_str(),
            s if s.ends_with("los")
                || s.ends_with("las")
                || s.ends_with("les")
                || s.ends_with("nos")
                || s.ends_with("se")
                || s.ends_with("me")
                || s.ends_with("te")
        ) {
            return None;
        }
        if let Some(stem_ger) = lower.strip_suffix("os")
            && (stem_ger.ends_with("ándo")
                || stem_ger.ends_with("iéndo")
                || stem_ger.ends_with("yendo"))
        {
            let adapted = if matches!(
                stem_ger,
                "amándo"
                    | "gozándo"
                    | "saludándo"
                    | "consolándo"
                    | "exhortándo"
                    | "lavándo"
                    | "volviéndo"
                    | "apartándo"
                    | "sometiéndo"
                    | "sujetándo"
                    | "esforzándo"
                    | "acercándo"
                    | "humillándo"
                    | "guardándo"
                    | "vistiéndo"
                    | "revistiéndo"
                    | "embriagándo"
                    | "avergonzándo"
                    | "levantándo"
                    | "arrepintiéndo"
                    | "convirtiéndo"
                    | "reuniéndo"
                    | "acordándo"
                    | "quejándo"
                    | "juntándo"
                    | "ensuciándo"
                    | "engañándo"
                    | "inclinándo"
                    | "encorvándo"
                    | "hinchándo"
                    | "conformándo"
                    | "allegándo"
                    | "apresurándo"
                    | "acomodándo"
            ) {
                format!("{}se", stem_ger)
            } else {
                format!("{}les", stem_ger)
            };
            let is_cap = core
                .chars()
                .next()
                .map(|c| c.is_uppercase())
                .unwrap_or(false);
            let cased = if is_cap {
                let mut ch = adapted.chars();
                if let Some(f) = ch.next() {
                    format!("{}{}", f.to_uppercase(), ch.as_str())
                } else {
                    adapted
                }
            } else {
                adapted
            };
            return Some(format!("{}{}{}", prefix_punct, cased, suffix_punct));
        }
        return None;
    }

    let is_cap = core
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false);
    let apply_cap = |pron: &str, verb: &str| -> String {
        if is_cap {
            let mut ch = pron.chars();
            if let Some(first) = ch.next() {
                let up: String = first.to_uppercase().collect();
                return format!(
                    "{}{}{} {}{}",
                    prefix_punct,
                    up,
                    ch.as_str(),
                    verb,
                    suffix_punct
                );
            }
        }
        format!("{}{} {}{}", prefix_punct, pron, verb, suffix_punct)
    };

    // Auxiliar haber + enclítico (hame -> me ha, hale -> le ha, habíanle -> le habían, helo -> lo he)
    const HABER_ENCLITICS: &[(&str, &str, &str)] = &[
        ("hame", "me", "ha"),
        ("háme", "me", "ha"),
        ("hate", "te", "ha"),
        ("háte", "te", "ha"),
        ("hale", "le", "ha"),
        ("hále", "le", "ha"),
        ("halos", "los", "ha"),
        ("halas", "las", "ha"),
        ("hanos", "nos", "ha"),
        ("hános", "nos", "ha"),
        ("haos", "les", "ha"),
        ("hanme", "me", "han"),
        ("hanle", "le", "han"),
        ("hanles", "les", "han"),
        ("hanlos", "los", "han"),
        ("hanlas", "las", "han"),
        ("helo", "lo", "he"),
        ("hela", "la", "he"),
        ("helos", "los", "he"),
        ("helas", "las", "he"),
    ];
    for &(full_h, pron_h, aux_h) in HABER_ENCLITICS {
        if lower == full_h {
            return Some(apply_cap(pron_h, aux_h));
        }
    }

    // Futuro 2PL con enclítico (`tendréislo -> lo tendrán`, `tendréisla -> la tendrán`, `tomaréislo -> lo tomarán`)
    for &pron in &[
        "los", "las", "les", "nos", "lo", "la", "le", "se", "me", "te",
    ] {
        if let Some(before_pron) = lower.strip_suffix(pron)
            && before_pron.ends_with("réis")
            && let Some(fut_3pl) =
                spanish_archaic_transducer::transduce_archaic_2pl_or_future_subjunctive(
                    before_pron,
                )
        {
            return Some(apply_cap(pron, &fut_3pl));
        }
    }

    // Infinitivos con enclítico 2PL `-os` (`haceros -> hacerles`, `apartaros -> apartarse`, `salvaros -> salvarlos`)
    for inf_end in ["ar", "er", "ir"] {
        if let Some(stem_plus_inf) = lower.strip_suffix("os")
            && stem_plus_inf.ends_with(inf_end)
            && stem_plus_inf.chars().count() >= 3
        {
            let reflexive_inf = matches!(
                stem_plus_inf,
                "apartar"
                    | "arrepentir"
                    | "convertir"
                    | "allegar"
                    | "acercar"
                    | "juntar"
                    | "congregar"
                    | "reunir"
                    | "sentar"
                    | "levantar"
                    | "postrar"
                    | "humillar"
                    | "volver"
                    | "vestir"
                    | "revestir"
                    | "ceñir"
                    | "limpiar"
                    | "lavar"
                    | "santificar"
                    | "purificar"
                    | "gozar"
                    | "alegrar"
                    | "gloriar"
                    | "abstener"
                    | "guardar"
                    | "esconder"
                    | "presentar"
                    | "embriagar"
                    | "rebelar"
                    | "quedar"
                    | "poner"
                    | "echar"
                    | "avergonzar"
                    | "engrandecer"
                    | "envanecer"
                    | "ensoberbecer"
                    | "turbar"
                    | "espantar"
                    | "maravillar"
                    | "contaminar"
                    | "corromper"
                    | "sujetar"
                    | "someter"
                    | "fortalecer"
                    | "esforzar"
                    | "acordar"
                    | "acostar"
                    | "recostar"
                    | "despertar"
                    | "alejar"
                    | "casar"
                    | "bautizar"
                    | "despojar"
                    | "reconciliar"
                    | "circuncidar"
                    | "hartar"
                    | "venir"
            );
            let direct_obj_inf = matches!(
                stem_plus_inf,
                "salvar"
                    | "librar"
                    | "matar"
                    | "destruir"
                    | "consumir"
                    | "llevar"
                    | "sacar"
                    | "meter"
                    | "entregar"
                    | "tomar"
                    | "recibir"
                    | "bendecir"
                    | "edificar"
                    | "confirmar"
                    | "consolad"
                    | "consolar"
                    | "engañar"
                    | "tentar"
                    | "estorbar"
                    | "visitar"
                    | "ayudar"
                    | "zarandar"
                    | "ver"
            );
            let indirect_obj_inf = matches!(
                stem_plus_inf,
                "hacer"
                    | "decir"
                    | "dar"
                    | "hablar"
                    | "escribir"
                    | "mostrar"
                    | "enseñar"
                    | "predicar"
                    | "anunciar"
                    | "declarar"
                    | "mandar"
                    | "pedir"
                    | "responder"
                    | "preguntar"
                    | "prometer"
                    | "ofrecer"
                    | "servir"
                    | "seguir"
                    | "obedecer"
                    | "perdonar"
                    | "conceder"
                    | "enviar"
                    | "traer"
                    | "poner"
                    | "quitar"
                    | "abrir"
                    | "cerrar"
                    | "pagar"
                    | "devolver"
                    | "revelar"
                    | "manifestar"
                    | "recordar"
                    | "advertir"
                    | "avisar"
                    | "rogar"
                    | "suplicar"
                    | "aconsejar"
                    | "ordenar"
                    | "prohibir"
                    | "imponer"
                    | "repartir"
                    | "prestar"
                    | "vender"
                    | "comprar"
                    | "heredar"
                    | "preparar"
                    | "buscar"
                    | "hallar"
                    | "leer"
                    | "contar"
                    | "referir"
                    | "explicar"
                    | "asegurar"
                    | "jurar"
                    | "testificar"
                    | "encomendar"
                    | "encargar"
                    | "dirigir"
                    | "señalar"
                    | "indicar"
                    | "convenir"
                    | "parecer"
                    | "faltar"
                    | "bastar"
                    | "suceder"
                    | "acontecer"
                    | "sobrevenir"
                    | "ocurrir"
                    | "tocar"
                    | "importar"
                    | "aprovechar"
                    | "dañar"
                    | "perjudicar"
                    | "agradar"
                    | "ser"
                    | "haber"
                    | "poder"
                    | "querer"
                    | "saber"
                    | "ver"
                    | "oír"
                    | "dejar"
                    | "echar"
                    | "tener"
                    | "mantener"
                    | "detener"
                    | "sostener"
                    | "obtener"
                    | "retener"
                    | "disponer"
                    | "exponer"
                    | "oponer"
                    | "proponer"
                    | "suponer"
                    | "mover"
                    | "amar"
                    | "odiar"
                    | "temer"
                    | "esperar"
                    | "creer"
                    | "juzgar"
                    | "condenar"
                    | "castigar"
                    | "herir"
                    | "sanar"
                    | "curar"
                    | "ungir"
                    | "cubrir"
                    | "descubrir"
                    | "ocultar"
                    | "proteger"
                    | "defender"
                    | "rescatar"
                    | "redimir"
                    | "socorrer"
                    | "amparar"
                    | "animar"
                    | "fortalecer"
                    | "guiar"
                    | "conducir"
                    | "llamar"
                    | "convocar"
                    | "invitar"
                    | "escoger"
                    | "elegir"
                    | "separar"
                    | "maldecir"
                    | "consagrar"
                    | "renovar"
                    | "transformar"
                    | "cambiar"
                    | "crear"
                    | "formar"
                    | "construir"
                    | "derribar"
                    | "arruinar"
                    | "quemar"
                    | "cortar"
                    | "romper"
                    | "vencer"
                    | "derrotar"
                    | "perseguir"
                    | "alcanzar"
                    | "prender"
                    | "atar"
                    | "soltar"
                    | "desatar"
                    | "liberar"
                    | "vengar"
                    | "recompensar"
                    | "premiar"
                    | "honrar"
                    | "glorificar"
                    | "exaltar"
                    | "despreciar"
                    | "insultar"
                    | "probar"
                    | "examinar"
                    | "conocer"
                    | "reconocer"
                    | "entender"
                    | "comprender"
                    | "olvidar"
                    | "acoger"
                    | "despedir"
                    | "expulsar"
                    | "desterrar"
                    | "esparcir"
                    | "recoger"
                    | "alimentar"
                    | "sustentar"
                    | "hartar"
                    | "saciar"
                    | "multiplicar"
                    | "aumentar"
            );
            if !reflexive_inf && !direct_obj_inf && !indirect_obj_inf {
                continue;
            }
            let suffix_clitic = if reflexive_inf {
                "se"
            } else if direct_obj_inf {
                "los"
            } else {
                "les"
            };
            let rebuilt = format!("{}{}", stem_plus_inf, suffix_clitic);
            let cased = if is_cap {
                let mut ch = rebuilt.chars();
                if let Some(f) = ch.next() {
                    format!("{}{}", f.to_uppercase(), ch.as_str())
                } else {
                    rebuilt
                }
            } else {
                rebuilt
            };
            return Some(format!("{}{}{}", prefix_punct, cased, suffix_punct));
        }
    }

    const IRREGULAR_STEMS: &[(&str, &str)] = &[
        ("ojeába", "ahuyentaba"),
        ("díste", "diste"),
        ("víste", "viste"),
        ("oíste", "oíste"),
        ("púso", "puso"),
        ("púse", "puse"),
        ("hízo", "hizo"),
        ("híce", "hice"),
        ("bendíjo", "bendijo"),
        ("maldíjo", "maldijo"),
        ("díjo", "dijo"),
        ("díje", "dije"),
        ("trájo", "trajo"),
        ("tráje", "traje"),
        ("dió", "dio"),
        ("dí", "di"),
        ("vió", "vio"),
        ("ví", "vi"),
        ("fué", "fue"),
        ("fuí", "fui"),
        ("víno", "vino"),
        ("víne", "vine"),
        ("túvo", "tuvo"),
        ("túve", "tuve"),
        ("estúvo", "estuvo"),
        ("estúve", "estuve"),
        ("quíso", "quiso"),
        ("quíse", "quise"),
        ("púdo", "pudo"),
        ("púde", "pude"),
        ("súpo", "supo"),
        ("súpe", "supe"),
        ("andúvo", "anduvo"),
        ("crió", "creó"),
        ("había", "había"),
        ("habían", "habían"),
        ("hacía", "hacía"),
        ("hacían", "hacían"),
        ("decía", "decía"),
        ("decían", "decían"),
        ("tenía", "tenía"),
        ("tenían", "tenían"),
        ("venía", "venía"),
        ("venían", "venían"),
        ("seguía", "seguía"),
        ("seguían", "seguían"),
        ("traía", "traía"),
        ("traían", "traían"),
        ("estába", "estaba"),
        ("estában", "estaban"),
        ("dába", "daba"),
        ("dában", "daban"),
        ("íba", "iba"),
        ("íban", "iban"),
        ("éra", "era"),
        ("éran", "eran"),
        ("véía", "veía"),
        ("veía", "veía"),
        ("veían", "veían"),
        ("oía", "oía"),
        ("oían", "oían"),
        ("paréce", "parece"),
        ("háce", "hace"),
        ("díce", "dice"),
        ("tiéne", "tiene"),
        ("puéde", "puede"),
        ("quiere", "quiere"),
        ("quiére", "quiere"),
        ("sábe", "sabe"),
        ("conóce", "conoce"),
        ("lláma", "llama"),
        ("lláman", "llaman"),
        ("quéda", "queda"),
        ("váya", "vaya"),
        ("haré", "haré"),
        ("hará", "hará"),
        ("harán", "harán"),
        ("daré", "daré"),
        ("dará", "dará"),
        ("darán", "darán"),
        ("diré", "diré"),
        ("dirá", "dirá"),
        ("dirán", "dirán"),
        ("pondré", "pondré"),
        ("pondrá", "pondrá"),
        ("pondrán", "pondrán"),
        ("seré", "seré"),
        ("será", "será"),
        ("serán", "serán"),
        ("vendré", "vendré"),
        ("vendrá", "vendrá"),
        ("vendrán", "vendrán"),
        ("saldré", "saldré"),
        ("saldrá", "saldrá"),
        ("tendré", "tendré"),
        ("tendrá", "tendrá"),
        ("séa", "sea"),
        ("séan", "sean"),
    ];
    const DOUBLE_ENCLITICS: &[(&str, &str)] = &[
        ("selo", "se lo"),
        ("sela", "se la"),
        ("selos", "se los"),
        ("selas", "se las"),
        ("sele", "se le"),
        ("seles", "se les"),
        ("melo", "me lo"),
        ("mela", "me la"),
        ("melos", "me los"),
        ("melas", "me las"),
        ("telo", "te lo"),
        ("tela", "te la"),
        ("telos", "te los"),
        ("telas", "te las"),
        ("noslo", "nos lo"),
        ("nosla", "nos la"),
        ("oslo", "se lo"),
        ("osla", "se la"),
    ];
    const ENCLITICS: &[&str] = &[
        "los", "las", "les", "nos", "lo", "la", "le", "se", "me", "te",
    ];

    for &(irr_arch, irr_mod) in IRREGULAR_STEMS {
        if let Some(rest) = lower.strip_prefix(irr_arch) {
            for &(dbl_arch, dbl_mod) in DOUBLE_ENCLITICS {
                if rest == dbl_arch {
                    return Some(apply_cap(dbl_mod, irr_mod));
                }
            }
            if ENCLITICS.contains(&rest) {
                return Some(apply_cap(rest, irr_mod));
            }
            if rest == "os" {
                return Some(apply_cap("les", irr_mod));
            }
        }
    }

    for &(dbl_arch, dbl_mod) in DOUBLE_ENCLITICS {
        if let Some(before_pron) = lower.strip_suffix(dbl_arch) {
            if before_pron.chars().count() < 3 {
                continue;
            }
            if let Some(stem_aba) = before_pron.strip_suffix("ába")
                && !stem_aba.is_empty()
            {
                return Some(apply_cap(dbl_mod, &format!("{}aba", stem_aba)));
            }
            if before_pron.ends_with('ó')
                || before_pron.ends_with('é')
                || before_pron.ends_with('í')
                || before_pron.ends_with('á')
                || before_pron.ends_with("ía")
            {
                return Some(apply_cap(dbl_mod, before_pron));
            }
        }
    }

    for &pron in ENCLITICS {
        if let Some(before_pron) = lower.strip_suffix(pron) {
            if before_pron.chars().count() < 3 {
                continue;
            }
            if (before_pron.ends_with('ó')
                || before_pron.ends_with('é')
                || before_pron.ends_with('í')
                || before_pron.ends_with('á')
                || before_pron.ends_with("ía")
                || before_pron.ends_with("ían")
                || before_pron.ends_with("án"))
                && !matches!(
                    lower.as_str(),
                    "delante"
                        | "mediante"
                        | "obstante"
                        | "bastante"
                        | "semejante"
                        | "durante"
                        | "gigante"
                        | "elefante"
                        | "oriente"
                        | "occidente"
                        | "presente"
                        | "viviente"
                        | "serpiente"
                        | "corriente"
                        | "iente"
                )
            {
                let verb = if before_pron == "crió" {
                    "creó"
                } else {
                    before_pron
                };
                return Some(apply_cap(pron, verb));
            }
            if let Some(stem_aba) = before_pron.strip_suffix("ába")
                && !stem_aba.is_empty()
            {
                let verb = if stem_aba == "oje" {
                    "ahuyentaba".to_string()
                } else {
                    format!("{}aba", stem_aba)
                };
                return Some(apply_cap(pron, &verb));
            }
            if let Some(stem_aban) = before_pron.strip_suffix("ában")
                && !stem_aban.is_empty()
            {
                let verb = format!("{}aban", stem_aban);
                return Some(apply_cap(pron, &verb));
            }
            if let Some(stem_ar) = before_pron.strip_suffix("áron")
                && !stem_ar.is_empty()
            {
                let verb = if stem_ar == "cri" {
                    "crearon".to_string()
                } else {
                    format!("{}aron", stem_ar)
                };
                return Some(apply_cap(pron, &verb));
            }
            if let Some(stem_er) = before_pron.strip_suffix("éron")
                && !stem_er.is_empty()
            {
                let verb = format!("{}eron", stem_er);
                return Some(apply_cap(pron, &verb));
            }
            if let Some(stem_aste) = before_pron.strip_suffix("áste")
                && stem_aste.chars().count() >= 2
            {
                let verb = format!("{}aste", stem_aste);
                return Some(apply_cap(pron, &verb));
            }
            if let Some(stem_iste) = before_pron.strip_suffix("íste")
                && stem_iste.chars().count() >= 2
            {
                let verb = format!("{}iste", stem_iste);
                return Some(apply_cap(pron, &verb));
            }
        }
    }

    None
}

#[path = "spanish_archaic_transducer.rs"]
mod spanish_archaic_transducer;
pub(crate) use spanish_archaic_transducer::lookup_exact_archaic_verb_or_lexeme;
pub use spanish_archaic_transducer::{
    is_contextual_proper_noun, starts_with_spanish_vocalic_i_sound,
    transduce_archaic_2pl_or_future_subjunctive, transduce_future_subjunctive_in_si_protasis,
};
