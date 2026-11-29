use std::collections::HashMap;
use std::sync::OnceLock;

/// Normaliza caracteres griegos politónicos y latinos acentuados para búsqueda onomástica del NT
/// sin mezclar alfabetos griego y latino (`V2LB-05`, costuras limpias `C7` `D9-A`).
pub fn strip_biblical_diacritics_for_onomasticon(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    let mut out = String::with_capacity(lower.len());
    for ch in lower.chars() {
        let base = match ch {
            // Griego politónico
            'ά' | 'ὰ' | 'ᾶ' | 'ἀ' | 'ἁ' | 'ἄ' | 'ἅ' | 'ἂ' | 'ἃ' | 'ἆ' | 'ἇ' | 'ᾀ' | 'ᾁ'
            | 'ᾄ' | 'ᾅ' | 'ᾂ' | 'ᾃ' | 'ᾆ' | 'ᾇ' | 'ᾳ' | 'ᾴ' | 'ᾲ' | 'ᾷ' => 'α',
            'έ' | 'ὲ' | 'ἐ' | 'ἑ' | 'ἔ' | 'ἕ' | 'ἒ' | 'ἓ' => 'ε',
            'ή' | 'ὴ' | 'ῆ' | 'ἠ' | 'ἡ' | 'ἤ' | 'ἥ' | 'ἢ' | 'ἣ' | 'ἦ' | 'ἧ' | 'ᾐ' | 'ᾑ'
            | 'ᾔ' | 'ᾕ' | 'ᾒ' | 'ᾓ' | 'ᾖ' | 'ᾗ' | 'ῃ' | 'ῄ' | 'ῂ' | 'ῇ' => 'η',
            'ί' | 'ὶ' | 'ῖ' | 'ἰ' | 'ἱ' | 'ἴ' | 'ἵ' | 'ἲ' | 'ἳ' | 'ἶ' | 'ἷ' | 'ϊ' | 'ΐ'
            | 'ῒ' | 'ῗ' => 'ι',
            'ό' | 'ὸ' | 'ὀ' | 'ὁ' | 'ὄ' | 'ὅ' | 'ὂ' | 'ὃ' => 'ο',
            'ύ' | 'ὺ' | 'ῦ' | 'ὐ' | 'ὑ' | 'ὔ' | 'ὕ' | 'ὒ' | 'ὓ' | 'ὖ' | 'ὗ' | 'ϋ' | 'ΰ'
            | 'ῢ' | 'ῧ' => 'υ',
            'ώ' | 'ὼ' | 'ῶ' | 'ὠ' | 'ὡ' | 'ὤ' | 'ὥ' | 'ὢ' | 'ὣ' | 'ὦ' | 'ὧ' | 'ᾠ' | 'ᾡ'
            | 'ᾤ' | 'ᾥ' | 'ᾢ' | 'ᾣ' | 'ᾦ' | 'ᾧ' | 'ῳ' | 'ῴ' | 'ῲ' | 'ῷ' => 'ω',
            'ῥ' | 'ῤ' => 'ρ',
            'ς' => 'σ',
            // Latino acentuado (junto sin contaminar letras griegas)
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            c if ('\u{0591}'..='\u{05C7}').contains(&c)
                || ('\u{0300}'..='\u{036F}').contains(&c)
                || matches!(c, ';' | ',' | '.' | ':' | '?' | '!' | '[' | ']' | '(' | ')') =>
            {
                continue;
            }
            c => c,
        };
        out.push(base);
    }
    out.trim().to_string()
}

fn trim_onomasticon_prep_prefix(clean_key: &str) -> &str {
    for pfx in ["of the ", "of ", "de los ", "de la ", "de ", "del ", "to ", "a "] {
        if let Some(rest) = clean_key.strip_prefix(pfx) {
            return rest.trim();
        }
    }
    clean_key
}

/// Resuelve cobertura onomástica del NT (`LN:93` + `SRGNT`, `V2LB-05`) sobre el catálogo canónico `3,100`
/// mediante normalización politónica griega/latina separada + glosa EN + mapeos bíblicos reales `ONO-####`.
pub fn resolve_nt_onomasticon_id_with_en(
    lemma: &str,
    surface: &str,
    strong_base: &str,
    semantic_domain: &str,
    gloss_en: &str,
    gloss_es: &str,
) -> Option<String> {
    static NT_NORM_INDEX: OnceLock<HashMap<String, String>> = OnceLock::new();
    let norm_map = NT_NORM_INDEX.get_or_init(|| {
        const RAW_ONO: &str =
            include_str!("../../../../obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv");
        let mut m = HashMap::with_capacity(10_500);
        for line in RAW_ONO.lines().skip(1) {
            let mut cols = line.split('\t');
            let Some(oid) = cols.next() else {
                continue;
            };
            let Some(es_col) = cols.next() else {
                continue;
            };
            let Some(orig_col) = cols.next() else {
                continue;
            };
            let oid = oid.trim().to_string();
            let src_head = orig_col.split('(').next().unwrap_or(orig_col);
            let norm_src = strip_biblical_diacritics_for_onomasticon(src_head);
            if !norm_src.is_empty() {
                m.entry(norm_src).or_insert_with(|| oid.clone());
            }
            let es_head = es_col.split('(').next().unwrap_or(es_col);
            let norm_es = strip_biblical_diacritics_for_onomasticon(es_head);
            if !norm_es.is_empty() {
                m.entry(norm_es).or_insert_with(|| oid.clone());
            }
            if let (Some(lp), Some(rp)) = (orig_col.rfind('('), orig_col.rfind(')'))
                && rp > lp + 1
            {
                let st_raw = orig_col[lp + 1..rp].trim();
                let st_base = crate::annotation_index::base_strong(st_raw);
                if !st_base.is_empty() {
                    m.entry(st_base).or_insert_with(|| oid.clone());
                }
            }
        }
        // Enlaces canónicos NT frecuentes hacia anclas reales de biblical_onomasticon_3100.tsv
        for (grk_or_strong, oid) in [
            ("G2424", "ONO-0018"),
            ("G5547", "ONO-0018"),
            ("G4074", "ONO-0019"),
            ("G4613", "ONO-0019"),
            ("G3972", "ONO-0020"),
            ("G4569", "ONO-0020"),
            ("G3137", "ONO-0016"),
            ("G2501", "ONO-0017"),
            ("G0011", "ONO-0001"),
            ("G2464", "ONO-0003"),
            ("G2384", "ONO-0004"),
            ("G3475", "ONO-0005"),
            ("G1138", "ONO-0009"),
            ("G4672", "ONO-0010"),
            ("G2268", "ONO-0011"),
            ("G2408", "ONO-0012"),
            ("G1158", "ONO-0014"),
            ("G2495", "ONO-0015"),
            ("G0002", "ONO-0006"), // Ἀαρών -> Aaron
        ] {
            m.entry(grk_or_strong.to_string())
                .or_insert_with(|| oid.to_string());
        }
        // Enlaces dinámicos NT por nombre canónico verificado contra m (norm_map poblado desde biblical_onomasticon_3100.tsv)
        for (strong_id, canon_name) in [
            ("G5329", "perez"),
            ("G2196", "zerah"),
            ("G2074", "hezron"),
            ("G0284", "amminadab"),
            ("G3476", "nahshon"),
            ("G4533", "salmon"),
            ("G1003", "boaz"),
            ("G5601", "obed"),
            ("G2421", "jesse"),
            ("G4497", "rehoboam"),
            ("G0007", "abijah"),
            ("G0760", "asa"),
            ("G2498", "jehoshaphat"),
            ("G2496", "joram"),
            ("G3604", "uzziah"),
            ("G2488", "jotham"),
            ("G0881", "ahaz"),
            ("G1478", "hezekiah"),
            ("G3128", "manasseh"),
            ("G0300", "amon"),
            ("G2502", "josiah"),
            ("G4528", "shealtiel"),
            ("G2216", "zerubbabel"),
            ("G2491", "johanan"),
            ("G2243", "elijah"),
            // SLICE-EKO-V2LC-B13: Ampliación verificada sobre entradas reales de biblical_onomasticon_3100.tsv
            ("G0006", "abel"),
            ("G0008", "abiathar"),
            ("G0013", "agabus"),
            ("G0028", "hagar"),
            ("G0067", "agrippa"),
            ("G0076", "adam"),
            ("G0107", "azor"),
            ("G0132", "aeneas"),
            ("G0207", "aquila"),
            ("G0223", "alexander"),
            ("G0367", "ananias"),
            ("G0406", "andrew"),
            ("G0408", "andronicus"),
            ("G0451", "anna"),
            ("G0452", "annas"),
            ("G0625", "apollos"),
            ("G0689", "ram"),
            ("G0708", "aristarchus"),
            ("G0734", "artemas"),
            ("G0745", "archelaus"),
            ("G0828", "augustus"),
            ("G0883", "achaicus"),
            ("G0885", "achim"),
            ("G0903", "balaam"),
            ("G0904", "balak"),
            ("G0912", "barabbas"),
            ("G0913", "barak"),
            ("G0918", "bartholomew"),
            ("G0921", "barnabas"),
            ("G0924", "bartimaeus"),
            ("G0958", "benjamin"),
            ("G0959", "bernice"),
            ("G1050", "gaius"),
            ("G1058", "gallio"),
            ("G1059", "gamaliel"),
            ("G1066", "gideon"),
            ("G1152", "damaris"),
            ("G1214", "demas"),
            ("G1216", "demetrius"),
            ("G1409", "drusilla"),
            ("G1648", "eleazar"),
            ("G1662", "eliakim"),
            ("G1664", "eliud"),
            ("G1665", "elizabeth"),
            ("G1666", "elisha"),
            ("G1802", "enoch"),
            ("G1889", "epaphras"),
            ("G1891", "epaphroditus"),
            ("G2037", "erastus"),
            ("G2057", "hermas"),
            ("G2060", "hermes"),
            ("G2096", "eve"),
            ("G2131", "eunice"),
            ("G2187", "ephraim"),
            ("G2195", "zacchaeus"),
            ("G2197", "zechariah"),
            ("G2199", "zebedee"),
            ("G2264", "herod"),
            ("G2266", "herodias"),
            ("G2269", "esau"),
            ("G2283", "tamar"),
            ("G2333", "theudas"),
            ("G2381", "thomas"),
            ("G2383", "jairus"),
            ("G2385", "james"),
            ("G2394", "jason"),
            ("G2403", "jezebel"),
            ("G2422", "jephthah"),
            ("G2448", "judah"),
            ("G2455", "judas"),
            ("G2474", "israel"),
            ("G2533", "caiaphas"),
            ("G2535", "cain"),
            ("G2815", "clement"),
            ("G2883", "cornelius"),
            ("G2921", "crispus"),
            ("G2976", "lazarus"),
            ("G3017", "levi"),
            ("G3065", "luke"),
            ("G3070", "lydia"),
            ("G3091", "lot"),
            ("G3136", "martha"),
            ("G3138", "mark"),
            ("G3156", "matthew"),
            ("G3157", "matthan"),
            ("G3159", "matthias"),
            ("G3198", "melchizedek"),
            ("G3413", "michael"),
            ("G3482", "nathanael"),
            ("G3497", "naaman"),
            ("G3530", "nicodemus"),
            ("G3575", "noah"),
            ("G3682", "onesimus"),
            ("G3774", "uriah"),
            ("G4091", "pilate"),
            ("G4252", "priscilla"),
            ("G4477", "rahab"),
            ("G4478", "rachel"),
            ("G4498", "rhoda"),
            ("G4503", "ruth"),
            ("G4524", "zadok"),
            ("G4545", "samuel"),
            ("G4546", "samson"),
            ("G4551", "sapphira"),
            ("G4564", "sarah"),
            ("G4609", "silas"),
            ("G4677", "susanna"),
            ("G4736", "stephen"),
            ("G4826", "simeon"),
            ("G5000", "tabitha"),
            ("G5095", "timothy"),
            ("G5103", "titus"),
            ("G5190", "tychicus"),
            ("G5328", "pharaoh"),
            ("G5344", "felix"),
            ("G5347", "festus"),
            ("G5376", "philip"),
            ("G5402", "phoebe"),
            ("G5617", "hosea"),
        ] {
            if let Some(real_oid) = m.get(canon_name).cloned() {
                m.entry(strong_id.to_string()).or_insert(real_oid);
            }
        }
        m
    });

    if !strong_base.is_empty()
        && let Some(oid) = norm_map.get(strong_base)
    {
        return Some(oid.clone());
    }
    for cand in [lemma, surface, gloss_en, gloss_es] {
        for piece in cand.split(['/', '|', ';']) {
            let key_full = strip_biblical_diacritics_for_onomasticon(piece);
            if !key_full.is_empty()
                && let Some(oid) = norm_map.get(&key_full)
            {
                return Some(oid.clone());
            }
            let key_head = trim_onomasticon_prep_prefix(&key_full);
            if !key_head.is_empty()
                && let Some(oid) = norm_map.get(key_head)
            {
                return Some(oid.clone());
            }
        }
    }

    static NT_SUPP_INDEX: OnceLock<HashMap<String, String>> = OnceLock::new();
    let supp_map = NT_SUPP_INDEX.get_or_init(|| {
        const RAW_NT_SUPP: &str = include_str!(
            "../../../../obras/biblia/polyglot_matrix/biblical_onomasticon_nt_supplement.tsv"
        );
        let mut s = HashMap::with_capacity(2048);
        for line in RAW_NT_SUPP.lines().skip(1) {
            let mut cols = line.split('\t');
            let Some(oid) = cols.next().map(str::trim) else {
                continue;
            };
            let _entity_class = cols.next();
            let Some(st_base) = cols.next().map(str::trim) else {
                continue;
            };
            let _name_es = cols.next();
            let _name_en = cols.next();
            let orig_lem = cols.next().map(str::trim).unwrap_or("");
            if oid.is_empty() {
                continue;
            }
            if !st_base.is_empty() {
                s.entry(st_base.to_string()).or_insert_with(|| oid.to_string());
            }
            let norm_lem = strip_biblical_diacritics_for_onomasticon(orig_lem);
            if !norm_lem.is_empty() {
                s.entry(norm_lem).or_insert_with(|| oid.to_string());
            }
        }
        s
    });

    if !strong_base.is_empty()
        && let Some(oid) = supp_map.get(strong_base)
    {
        return Some(oid.clone());
    }
    if semantic_domain
        .split([' ', ',', ';', '|'])
        .any(|seg| seg.trim().strip_prefix("LN:").unwrap_or(seg.trim()).starts_with("93."))
    {
        for cand in [lemma, surface] {
            for piece in cand.split(['/', '|', ';']) {
                let k = strip_biblical_diacritics_for_onomasticon(piece);
                if !k.is_empty()
                    && let Some(oid) = supp_map.get(&k)
                {
                    return Some(oid.clone());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_nt_onomasticon_id_fallback_handles_polytonic_greek_and_ln93() {
        assert_eq!(strip_biblical_diacritics_for_onomasticon("Pérez;"), "perez");
        let moses = resolve_nt_onomasticon_id_with_en("Μωϋσῆς", "Μωσῇ", "G3475", "LN:93.266", "", "Moisés");
        assert_eq!(moses.as_deref(), Some("ONO-0005"));
        let perez = resolve_nt_onomasticon_id_with_en("Φαρές", "Φαρὲς", "G5329", "LN:93.374", "Perez", "Pérez");
        assert_eq!(perez.as_deref(), Some("ONO-2338"));
        let hezron = resolve_nt_onomasticon_id_with_en("Ἑσρώμ", "Ἑσρώμ", "G2074", "LN:93.127", "Hezron;", "Hezrón");
        assert_eq!(hezron.as_deref(), Some("ONO-1193"));
        let boaz = resolve_nt_onomasticon_id_with_en("Βόος", "Βόος", "G1003", "LN:93.69", "Boaz", "Booz");
        assert_eq!(boaz.as_deref(), Some("ONO-0588"));
        let zerubbabel = resolve_nt_onomasticon_id_with_en("Ζοροβαβέλ", "Ζοροβαβέλ", "G2216", "LN:93.140", "Zerubbabel", "Zorobabel");
        assert_eq!(zerubbabel.as_deref(), Some("ONO-3040"));
        let nahshon = resolve_nt_onomasticon_id_with_en("Ναασσών", "Ναασσών", "G3476", "LN:93.271", "Nahshon", "Naasón");
        assert_eq!(nahshon.as_deref(), Some("ONO-2149"));
        let galilee =
            resolve_nt_onomasticon_id_with_en("Γαλιλαία", "Γαλιλαίας", "G1056", "LN:93.444a", "", "Galilea");
        assert_eq!(galilee.as_deref(), Some("ONO-NT-L-G1056"));
        let olivet =
            resolve_nt_onomasticon_id_with_en("ἐλαία", "Ἐλαιῶν", "G1636", "LN:3.9,93.616", "olives", "Olivos");
        assert_eq!(olivet.as_deref(), Some("ONO-NT-L-G1636"));
        let arni_ram = resolve_nt_onomasticon_id_with_en("Ἀρνί", "Ἀρνὶ", "G6095", "LN:93.41", "Ram", "Arní");
        assert_eq!(arni_ram.as_deref(), Some("ONO-2410"));
        let arni_supp = resolve_nt_onomasticon_id_with_en("Ἀρνί", "Ἀρνὶ", "G6095", "LN:93.41", "of Arni", "Arní");
        assert_eq!(arni_supp.as_deref(), Some("ONO-NT-P-G6095"));
        let addi_canon = resolve_nt_onomasticon_id_with_en("Ἀδδί", "Ἀδδὶ", "G0078", "LN:93.12", "Addi", "Adí");
        assert_eq!(addi_canon.as_deref(), Some("ONO-0100"));
        let ampliatus = resolve_nt_onomasticon_id_with_en("Ἀμπλιᾶτος", "Ἀμπλιᾶτον", "G0291", "LN:93.21", "Ampliatus", "Ampliato");
        assert_eq!(ampliatus.as_deref(), Some("ONO-0254"));
        let unbacked = resolve_nt_onomasticon_id_with_en("Ἀγνώστου", "Ἀγνώστου", "G9999", "LN:93.999", "", "");
        assert_eq!(unbacked, None, "Cero respaldo sintético sin suplemento real");
        // B13: Expanded NT personal names must resolve to real ONO-#### entries without synthetic fallback
        for (lem, surf, st, dom, en_g, es_g) in [
            ("Καϊάφας", "Καϊάφας", "G2533", "LN:93.203", "", "Caifás"),
            ("Πιλᾶτος", "Πιλᾶτος", "G4091", "LN:93.297", "", "Pilato"),
            ("Στέφανος", "Στέφανος", "G4736", "LN:93.346", "", "Esteban"),
            ("Τιμόθεος", "Τιμόθεος", "G5095", "LN:93.361", "", "Timoteo"),
            ("Μελχισεδέκ", "Μελχισεδέκ", "G3198", "LN:93.258", "", "Melquisedec"),
            ("Νικόδημος", "Νικόδημος", "G3530", "LN:93.277", "", "Nicodemo"),
        ] {
            let resolved = resolve_nt_onomasticon_id_with_en(lem, surf, st, dom, en_g, es_g);
            assert!(
                resolved
                    .as_deref()
                    .is_some_and(|id| id.starts_with("ONO-") && !id.starts_with("ONO-NT-")),
                "B13: {} ({}) must map to real canonical ONO-####, got {:?}",
                es_g,
                st,
                resolved
            );
        }
    }
}
