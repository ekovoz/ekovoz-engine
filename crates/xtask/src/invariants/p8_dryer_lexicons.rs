//! Léxicos verbales curados (`24` lenguas) y Oráculo Tipológico `Dryer (1992/2013)` en 2 capas
//! para `Lock P8 MACULA` (`SLICE-EKO-V2LEB-02`, cero `verified += 1` sin verbo ni marcador de caso).

/// Orden primario de objeto respecto al verbo (`VO` vs `OV`) y posición de sujeto (`SV` vs `VS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DryerVerbObjectOrder {
    Vo,
    Ov,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DryerSubjectVerbOrder {
    Sv,
    Vs,
    Free,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DryerTypologyProfile {
    pub vo_order: DryerVerbObjectOrder,
    pub sv_order: DryerSubjectVerbOrder,
    pub has_case_or_dom: bool,
    pub has_v2_fronting: bool,
}

/// Perfil tipológico `Dryer` derivado por familia lingüística (`Glottolog/SIL`) para cubrir miles de lenguas (`SLICE-EKO-TIER-A07`).
pub fn dryer_profile_for_family(family: &str) -> DryerTypologyProfile {
    let f = family.trim().to_ascii_lowercase();
    if f.contains("afro-asiatic") || f.contains("uto-aztecan") || f.contains("mayan") || f.contains("oto-manguean") {
        DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Vo,
            sv_order: DryerSubjectVerbOrder::Vs,
            has_case_or_dom: f.contains("afro-asiatic"),
            has_v2_fronting: false,
        }
    } else if f.contains("dravidian")
        || f.contains("japonic")
        || f.contains("koreanic")
        || f.contains("turkic")
        || f.contains("mongolic")
        || f.contains("uralic")
    {
        DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Ov,
            sv_order: DryerSubjectVerbOrder::Sv,
            has_case_or_dom: true,
            has_v2_fronting: false,
        }
    } else if f.contains("sino-tibetan") || f.contains("tai-kadai") || f.contains("austroasiatic") || f.contains("atlantic-congo") {
        DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Vo,
            sv_order: DryerSubjectVerbOrder::Sv,
            has_case_or_dom: false,
            has_v2_fronting: false,
        }
    } else if f.contains("indo-european") {
        DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Vo,
            sv_order: DryerSubjectVerbOrder::Sv,
            has_case_or_dom: true,
            has_v2_fronting: false,
        }
    } else {
        DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Vo,
            sv_order: DryerSubjectVerbOrder::Sv,
            has_case_or_dom: false,
            has_v2_fronting: false,
        }
    }
}

/// Perfil tipológico `Dryer` de 2 capas para lenguas curadas + respaldo automático por familia `SIL/Glottolog`.
pub fn dryer_profile_for_lang(lang_code: &str) -> DryerTypologyProfile {
    match lang_code.trim().to_ascii_lowercase().as_str() {
        "bn" | "ben" | "ja" | "jpn" | "ko" | "kor" | "hi" | "hin" | "npi" | "ur" | "urd" | "fa" | "pes" | "tr" | "tur" => DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Ov,
            sv_order: DryerSubjectVerbOrder::Sv,
            has_case_or_dom: true,
            has_v2_fronting: false,
        },
        "he" | "heb" | "ar" | "arb" | "stp" | "cha" => DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Vo,
            sv_order: DryerSubjectVerbOrder::Vs,
            has_case_or_dom: matches!(lang_code.to_ascii_lowercase().as_str(), "he" | "heb" | "ar" | "arb"),
            has_v2_fronting: false,
        },
        "de" | "deu" | "nld" => DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Vo,
            sv_order: DryerSubjectVerbOrder::Free,
            has_case_or_dom: true,
            has_v2_fronting: true,
        },
        "ru" | "rus" | "ukr" | "srp" | "grc" | "el" | "ell" => DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Vo,
            sv_order: DryerSubjectVerbOrder::Free,
            has_case_or_dom: true,
            has_v2_fronting: false,
        },
        "es" | "spa" | "es-1909" | "ron" | "ro" | "pt" | "por" | "fr" | "fra" | "it" | "ita" | "ces" | "hrv" => DryerTypologyProfile {
            vo_order: DryerVerbObjectOrder::Vo,
            sv_order: DryerSubjectVerbOrder::Free,
            has_case_or_dom: true,
            has_v2_fronting: false,
        },
        other => {
            let iso3 = crate::web_data::corpora_registry::canonical_iso639_3(other);
            if let Some(fam) = crate::web_data::corpora_registry::sil_language_family(&iso3) {
                dryer_profile_for_family(fam)
            } else {
                DryerTypologyProfile {
                    vo_order: DryerVerbObjectOrder::Vo,
                    sv_order: DryerSubjectVerbOrder::Sv,
                    has_case_or_dom: false,
                    has_v2_fronting: false,
                }
            }
        }
    }
}

/// Léxico verbal transitivo curado por lengua/familia (`24` idiomas), usado para exigir evidencia verbal
/// positiva antes de validar o contabilizar una cláusula en `Lock P8 MACULA`.
pub fn active_transitive_verbs_for_lang(lang_code: &str) -> &'static [&'static str] {
    match lang_code {
        "es" | "es-1909" => &[
            "creó", "creo", "crió", "hizo", "formó", "engendró", "mató", "venció", "hirió",
            "derrotó", "envió", "amó", "ama", "bendijo", "llamó", "dijo", "dio", "vio", "oyó",
            "guardó", "salvó", "juzgó", "edificó", "sacó", "llevó", "tomó", "puso", "separó",
            "cubrió", "llenó",
        ],
        "en" => &[
            "created", "made", "formed", "begat", "fathered", "slew", "killed", "defeated",
            "struck", "smote", "sent", "loved", "loves", "blessed", "called", "gave", "saw",
            "heard", "kept", "saved", "delivered", "built", "judged", "led", "brought", "took",
            "set", "divided", "filled",
        ],
        "fr" => &[
            "créa", "fit", "forma", "engendra", "tua", "frappa", "vainquit", "envoya", "aima",
            "aime", "bénit", "appela", "donna", "vit", "entendit", "garda", "sauva", "bâtit",
            "jugea", "conduisit", "prit",
        ],
        "pt" => &[
            "criou", "fez", "formou", "gerou", "matou", "feriu", "venceu", "enviou", "amou",
            "ama", "abençoou", "chamou", "deu", "viu", "ouviu", "guardou", "salvou", "edificou",
            "julgou", "tirou", "tomou", "pôs",
        ],
        "de" => &[
            "schuf", "machte", "formte", "zeugte", "schlug", "tötete", "besiegte", "sandte",
            "liebte", "liebt", "segnete", "nannte", "gab", "sah", "hörte", "bewahrte", "rettete",
            "baute", "richtete", "führte", "nahm", "schied", "geschaffen", "gemacht", "bereitet",
            "gegründet", "gebildet",
        ],
        "it" => &[
            "creò", "fece", "formò", "generò", "uccise", "colpì", "vinse", "mandò", "amò", "ama",
            "benedisse", "chiamò", "diede", "vide", "udì", "custodì", "salvò", "edificò",
            "giudicò", "trasse", "prese",
        ],
        "id" => &[
            "menciptakan", "ciptakan", "menjadikan", "membuat", "membentuk", "mengalahkan",
            "membunuh", "mengutus", "mengasihi", "memberkati", "menamai", "memberi", "melihat",
            "mendengar", "memelihara", "menyelamatkan", "membangun", "menghakimi", "membawa",
            "mengambil",
        ],
        "sw" => &[
            "aliumba", "umba", "alifanya", "fanya", "aliunda", "alimpiga", "alimshinda",
            "alimuua", "alimtuma", "alipenda", "apenda", "alibariki", "aliita", "alitoa", "aliona",
            "alisikia", "alilinda", "aliokoa", "alijenga", "alihukumu",
        ],
        "tr" => &[
            "yarattı", "yaptı", "şekillendirdi", "vurdu", "öldürdü", "yendi", "gönderdi",
            "sevdi", "sever", "kutsadı", "çağırdı", "verdi", "gördü", "duydu", "korudu",
            "kurtardı", "inşa", "yargıladı",
        ],
        "ru" => &[
            "сотворил", "создал", "сделал", "образовал", "родил", "поразил", "убил", "победил",
            "послал", "возлюбил", "благословил", "назвал", "дал", "увидел", "услышал", "сохранил",
            "спас", "построил", "судил", "взял", "вывел",
        ],
        "grc" | "el" => &[
            "ἐποίησεν", "ἐποίησε", "ἔκτισεν", "ἔπλασεν", "ἐγέννησεν", "ἐπάταξεν", "ἀπέκτεινεν",
            "ἀπέστειλεν", "ἠγάπησεν", "εὐλόγησεν", "ἐκάλεσεν", "ἔδωκεν", "εἶδεν", "ἤκουσεν",
            "ἔσωσεν", "ᾠκοδόμησεν", "ἔκρινεν",
        ],
        "he" | "hbo" => &[
            "ברא", "עשה", "יצר", "הוליד", "הכה", "הרג", "שלח", "אהב", "ברך", "קרא", "נתן",
            "ראה", "שמע", "שמר", "הושיע", "בנה", "שפט", "לקח", "הוציא",
        ],
        "ar" | "arb" => &[
            "خلق", "صنع", "جعل", "كون", "أرسل", "أحب", "بارك", "دعا", "أعطى", "رأى", "سمع",
            "حفظ", "خلص", "بنى", "قضى", "أخذ", "أخرج", "ضرب", "قتل",
        ],
        "fa" => &[
            "آفرید", "ساخت", "پدید", "فرستاد", "محبت", "برکت", "خواند", "داد", "دید", "شنید",
            "نگاه", "نجات", "بنا", "داوری", "گرفت", "زد", "کشت",
        ],
        "ur" => &[
            "بنایا", "پیدا", "بنائے", "بھیجا", "محبت", "برکت", "پکارا", "دیا", "دیکھا", "سنا",
            "بچایا", "مارا", "شکست", "تعمیر", "لیا", "نکالا",
        ],
        "hi" => &[
            "सृष्टि की", "बनाया", "रचा", "भेजा", "प्रेम किया", "आशीष दी", "पुकारा", "दिया",
            "देखा", "सुना", "बचाया", "मारा", "हराया", "लिया", "निकाला",
        ],
        "bn" => &[
            "সৃষ্টি করলেন", "সৃষ্টি", "করলেন", "বানালেন", "পাঠালেন", "ভালবাসলেন", "আশীর্বাদ",
            "ডাকলেন", "দিলেন", "দেখলেন", "শুনলেন", "রক্ষা", "মারলেন", "নিলেন",
        ],
        "zh-Hans" | "zh" | "cmn" => &[
            "创造", "造了", "造天地", "做成", "生了", "击杀", "打败", "差遣", "爱了", "赐福",
            "称呼", "赐给", "看见", "听见", "保守", "拯救", "建造", "审判",
        ],
        "ja" | "jpn" => &[
            "造られた", "創造された", "作られた", "造り", "生んだ", "打った", "遣わした",
            "愛した", "祝福した", "呼んだ", "与えた", "見た", "聞いた", "守った", "救った",
            "建てた", "さばいた",
        ],
        "ko" => &[
            "창조하시니라", "창조", "만드시니라", "지으시니라", "낳고", "치시니", "보내시니",
            "사랑하시니", "복을 주시며", "부르시니라", "주시니", "보시니", "들으시니",
            "지키시니", "구원하시니", "세우시니",
        ],
        "stp" => &[
            "jix duu", "b'o'", "b’o’", "bꞌoꞌ", "duu", "gɨ'", "ma'", "mɨ'", "tu'", "kɨk",
            "soi'm", "bhai'", "chɨɨgi", "niidha'",
        ],
        "bre" => &[
            "krouas", "krouiñ", "greus", "reas", "skojas", "lazhas", "kasas", "karas",
            "bennigas", "galvas", "roas", "welas", "klevas", "miroas", "salvas",
        ],
        "cha" => &[
            "fatinas", "chegue", "na'fatinas", "matai", "gana", "tagu", "guaiya", "bendisi",
            "agang", "na'i", "li'e'", "hungok", "adahi", "satba", "juzga",
        ],
        "arp" => &[
            "nih'oonou'u", "noo'oe", "hiniino", "ne'ee", "koohu", "nihi'", "bee'", "wooteen",
            "heestoo", "no'otei",
        ],
        _ => &[],
    }
}

/// Comprueba evidencia positiva de predicado verbal transitivo para la lengua (o familia universal)
/// en el segmento evaluado. Nunca inventa verificaciones en oraciones meramente nominales.
pub fn slice_has_curated_transitive_verb(lang_code: &str, slice_lower: &str) -> bool {
    let lang_verbs = active_transitive_verbs_for_lang(lang_code);
    if match_verb_list(lang_verbs, slice_lower) {
        return true;
    }
    if lang_code.is_empty() || lang_code == "auto" {
        for probe_lang in [
            "es", "en", "fr", "pt", "de", "it", "id", "sw", "tr", "ru", "grc", "he", "ar",
            "fa", "ur", "hi", "bn", "zh-Hans", "ja", "ko", "stp", "bre", "cha", "arp",
        ] {
            if match_verb_list(active_transitive_verbs_for_lang(probe_lang), slice_lower) {
                return true;
            }
        }
    }
    false
}

fn match_verb_list(verbs: &[&str], slice_lower: &str) -> bool {
    for &verb in verbs {
        if verb.contains(' ') || verb.chars().any(|c| !c.is_ascii() && !c.is_alphabetic())
            || matches!(
                verb.chars().next(),
                Some(c) if ('\u{4E00}'..='\u{9FFF}').contains(&c)
                    || ('\u{3040}'..='\u{30FF}').contains(&c)
                    || ('\u{AC00}'..='\u{D7AF}').contains(&c)
            )
        {
            if slice_lower.contains(verb) {
                if verb == "造了" && (slice_lower.contains("铸造") || slice_lower.contains("塑造")) {
                    continue;
                }
                return true;
            }
        } else if slice_lower
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != '\u{A78C}'))
            .any(|w| w == verb)
        {
            return true;
        }
    }
    false
}

/// Señal morfosintáctica explícita de rol (`Capa 1 Dryer`: caso / posposición / marcador `DOM`) en torno al argumento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DryerCaseRoleSignal {
    pub is_marked_nominative_agent: bool,
    pub is_marked_accusative_patient: bool,
}

/// Evalúa marcadores explícitos de Capa 1 `Dryer` (ergativo/nominativo vs acusativo/DOM) alrededor de un argumento
/// en una cláusula normalizada en minúsculas (`byte_pos`, `match_len`).
pub fn detect_dryer_layer1_case_signal(
    lang_code: &str,
    clause_low: &str,
    arg_start: usize,
    arg_len: usize,
) -> DryerCaseRoleSignal {
    let before = clause_low[..arg_start.min(clause_low.len())].trim_end();
    let end = (arg_start + arg_len).min(clause_low.len());
    let arg_slice = clause_low
        .get(arg_start..end)
        .unwrap_or("");
    let after_raw = clause_low.get(end..).unwrap_or("");
    let after = after_raw.trim_start();
    let prev_tok = before
        .split_whitespace()
        .next_back()
        .unwrap_or("")
        .trim_matches(|c: char| !c.is_alphabetic());
    let mut sig = DryerCaseRoleSignal::default();

    match lang_code {
        "he" | "hbo" => {
            if prev_tok == "את"
                || prev_tok == "ואת"
                || matches!(
                    arg_slice,
                    "אתו"
                        | "אותו"
                        | "אתה"
                        | "אותה"
                        | "אתם"
                        | "אותם"
                        | "אתן"
                        | "אותן"
                        | "אתך"
                        | "אותך"
                        | "אתי"
                        | "אותי"
                        | "אתנו"
                        | "אותנו"
                        | "אתכם"
                        | "אותכם"
                        | "אתכן"
                        | "אותכן"
                        | "ואתו"
                        | "ואותו"
                        | "ואתה"
                        | "ואותה"
                        | "ואתם"
                        | "ואותם"
                )
            {
                sig.is_marked_accusative_patient = true;
            }
        }
        "grc" | "el" => {
            if matches!(prev_tok, "τὸν" | "τὴν" | "τοὺς" | "τὰς" | "τον" | "την")
                || (!matches!(prev_tok, "τὸ" | "το" | "ὁ" | "ἡ")
                    && (arg_slice.ends_with("ον")
                        || arg_slice.ends_with("ὸν")
                        || arg_slice.ends_with("όν")
                        || arg_slice.ends_with("ην")
                        || arg_slice.ends_with("ὴν")
                        || arg_slice.ends_with("ήν")
                        || arg_slice.ends_with("ῆν")
                        || arg_slice.ends_with("αν")
                        || arg_slice.ends_with("ὰν")
                        || arg_slice.ends_with("άν")
                        || arg_slice.ends_with("ους")
                        || arg_slice.ends_with("οὺς")
                        || arg_slice.ends_with("ούς")))
            {
                sig.is_marked_accusative_patient = true;
            } else if matches!(prev_tok, "ὁ" | "ἡ" | "οἱ" | "αἱ")
                || (!matches!(
                    prev_tok,
                    "τὸ"
                        | "το"
                        | "τὸν"
                        | "τὴν"
                        | "τοὺς"
                        | "τὰς"
                        | "τοῦ"
                        | "τῆς"
                        | "τῷ"
                        | "τῇ"
                        | "τῶν"
                ) && (arg_slice.ends_with("ος")
                    || arg_slice.ends_with("ὸς")
                    || arg_slice.ends_with("ός")
                    || arg_slice.ends_with("ης")
                    || arg_slice.ends_with("ὴς")
                    || arg_slice.ends_with("ής")))
            {
                sig.is_marked_nominative_agent = true;
            }
        }
        "ar" | "arb" => {
            if matches!(
                arg_slice,
                "اياه" | "اياها" | "اياهم" | "اياهن" | "اياك" | "اياكم" | "اياي" | "ايانا"
            ) {
                sig.is_marked_accusative_patient = true;
            }
        }
        "ko" => {
            // Partículas aglutinadas sin espacio inmediatamente después del sustantivo en coreano
            if after_raw.starts_with('가') || after_raw.starts_with('이') {
                sig.is_marked_nominative_agent = true;
            }
            if after_raw.starts_with('을') || after_raw.starts_with('를') {
                sig.is_marked_accusative_patient = true;
            }
        }
        "ja" | "jpn" => {
            if after.starts_with('が') || after.starts_with('は') {
                sig.is_marked_nominative_agent = true;
            }
            if after.starts_with('を') {
                sig.is_marked_accusative_patient = true;
            }
        }
        "hi" => {
            if after.starts_with("ने") {
                sig.is_marked_nominative_agent = true;
            }
            if after.starts_with("को") {
                sig.is_marked_accusative_patient = true;
            }
        }
        "ur" => {
            if after.starts_with("نے") {
                sig.is_marked_nominative_agent = true;
            }
            if after.starts_with("کو")
                && !clause_low.contains("یاد")
                && !clause_low.contains("معلوم")
                && !clause_low.contains("پسند")
            {
                sig.is_marked_accusative_patient = true;
            }
        }
        "fa" => {
            if after == "را" || after.starts_with("را ") || after.starts_with("را،") {
                sig.is_marked_accusative_patient = true;
            }
        }
        "tr" => {
            if after_raw.starts_with('ı')
                || after_raw.starts_with('i')
                || after_raw.starts_with('u')
                || after_raw.starts_with('ü')
                || after_raw.starts_with("yı")
                || after_raw.starts_with("yi")
                || after_raw.starts_with("yu")
                || after_raw.starts_with("yü")
                || arg_slice.ends_with("yı")
                || arg_slice.ends_with("yi")
                || arg_slice.ends_with("yu")
                || arg_slice.ends_with("yü")
            {
                sig.is_marked_accusative_patient = true;
            }
        }
        "de" => {
            let mut rev_words = before
                .split_whitespace()
                .rev()
                .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()));
            let prev1 = rev_words.next().unwrap_or("");
            let prev2 = rev_words.next().unwrap_or("");
            let is_dat_gen_prep = matches!(
                prev2,
                "aus"
                    | "von"
                    | "auf"
                    | "in"
                    | "an"
                    | "zu"
                    | "mit"
                    | "vor"
                    | "unter"
                    | "über"
                    | "bei"
                    | "nach"
                    | "seit"
                    | "gegenüber"
                    | "für"
                    | "um"
                    | "durch"
                    | "gegen"
                    | "ohne"
            );
            let is_feminine_or_plural_target = matches!(
                arg_slice,
                "erde"
                    | "erden"
                    | "welt"
                    | "stadt"
                    | "tiefe"
                    | "stimme"
                    | "sonne"
                    | "nacht"
                    | "feste"
            );
            if prev1 == "einen" || (prev1 == "den" && !is_dat_gen_prep) {
                sig.is_marked_accusative_patient = true;
            } else if prev1 == "der"
                && !is_dat_gen_prep
                && !is_feminine_or_plural_target
                && !matches!(prev2, "und" | "enden" | "kreis" | "mitte" | "fülle")
            {
                sig.is_marked_nominative_agent = true;
            }
        }
        "ru" => {
            let is_gen_oblique = matches!(
                prev_tok,
                "для"
                    | "у"
                    | "от"
                    | "до"
                    | "без"
                    | "из"
                    | "около"
                    | "вокруг"
                    | "ради"
                    | "против"
                    | "после"
                    | "вместо"
                    | "кроме"
            );
            let is_anim_acc = !is_gen_oblique
                && matches!(
                    arg_slice,
                    "бога"
                        | "господа"
                        | "человека"
                        | "сына"
                        | "брата"
                        | "отца"
                        | "адама"
                        | "ноя"
                        | "аврама"
                        | "авраама"
                        | "лота"
                        | "исаака"
                );
            if (arg_slice.ends_with('а') && before.contains("земля"))
                || arg_slice.ends_with('у')
                || arg_slice.ends_with('ю')
                || matches!(
                    arg_slice,
                    "его" | "ее" | "её" | "их" | "меня" | "тебя" | "нас" | "вас"
                )
                || is_anim_acc
            {
                sig.is_marked_accusative_patient = true;
            }
        }
        "bn" if after_raw.starts_with("কে") || after_raw.starts_with("রে") => {
            sig.is_marked_accusative_patient = true;
        }
        _ => {}
    }
    sig
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_v2leb_02_dryer_profiles_and_verb_coverage_24_langs() {
        for lang in [
            "es", "en", "stp", "he", "grc", "ar", "zh-Hans", "fr", "pt", "ru", "hi", "bn", "ur",
            "fa", "id", "tr", "it", "ja", "ko", "sw", "de", "arp", "bre", "cha",
        ] {
            let verbs = active_transitive_verbs_for_lang(lang);
            assert!(
                verbs.len() >= 10,
                "Lang '{}' must have >= 10 curated transitive verbs, got {}",
                lang,
                verbs.len()
            );
            let _prof = dryer_profile_for_lang(lang);
        }
        let ko_sig = detect_dryer_layer1_case_signal("ko", "하나님이 천지를 창조하시니라", 0, "하나님".len());
        assert!(ko_sig.is_marked_nominative_agent);
        let ko_pat = detect_dryer_layer1_case_signal("ko", "천지가 하나님을 창조", "천지가 ".len(), "하나님".len());
        assert!(ko_pat.is_marked_accusative_patient);
        let isa40_28 = "der herr, der ewige gott, der die enden der erde geschaffen hat";
        let erde_pos = isa40_28.find("erde").expect("erde offset");
        let de_erde_gen = detect_dryer_layer1_case_signal("de", isa40_28, erde_pos, "erde".len());
        assert!(!de_erde_gen.is_marked_nominative_agent);
        assert!(detect_dryer_layer1_case_signal("de", "der gott", "der ".len(), "gott".len()).is_marked_nominative_agent);
        assert!(detect_dryer_layer1_case_signal("de", "den gott", "den ".len(), "gott".len()).is_marked_accusative_patient);
        assert!(
            detect_dryer_layer1_case_signal("he", "כי לקח אתו אלהים", "כי לקח ".len(), "אתו".len())
                .is_marked_accusative_patient
        );
        assert!(
            detect_dryer_layer1_case_signal("grc", "ἐποίησεν ὁ θεὸς τὴν γῆν", "ἐποίησεν ὁ θεὸς τὴν ".len(), "γῆν".len())
                .is_marked_accusative_patient
        );
        assert!(
            detect_dryer_layer1_case_signal("grc", "ἐποίησεν ὁ θεός τὴν γῆν", "ἐποίησεν ὁ ".len(), "θεός".len())
                .is_marked_nominative_agent
        );
        assert_eq!(
            dryer_profile_for_family("Uralic").vo_order,
            DryerVerbObjectOrder::Ov
        );
    }
}
