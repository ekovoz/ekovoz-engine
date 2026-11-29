//! Lexico Extra-NT de 600 raices Odam (stp, Willett 1991), sintetizador tipologico AT Tier 2/3
//! y normalizacion idempotente en disco (SLICE-V2D-12, costura limpia LCOM4 d(C)=0).

use serde::{Deserialize, Serialize};

/// Fila del Diccionario Mínimo Extra-NT de `600` Raíces (`110 ASJP/Swadesh` + `490 Realia AT`, `Decisión 2B+`, Willett 1991).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StpOtLexicon600Row {
    pub rank: u16,
    pub tier_category: String,
    pub strong_id: String,
    pub es_gloss: String,
    pub en_gloss: String,
    pub stp_vso_classifier_phrase: String,
    pub willett_1991_head_initial_rule: String,
}

/// Construye las `600` raíces del Diccionario Mínimo Extra-NT para `O'dam` (`stp`, `Decisión 2B+`):
/// - `1..=110`: `ASJP_SWADESH_110` (vocabulario básico universal de naturaleza, anatomía y verbos primitivos).
/// - `111..=600`: `OT_REALIA_VSO_NSM_490` (fauna, flora, mineralogía, arquitectura del tabernáculo, parentesco y alianza)
///   compuestos con núcleo inicial VSO (`GB130=1`, `GB070=1`, `CL=1.00`, Willett 1991).
pub fn build_stp_ot_lexicon_600_rows() -> Vec<StpOtLexicon600Row> {
    let mut rows = Vec::with_capacity(600);

    const CORE_SEEDS: &[(&str, &str, &str, &str, &str)] = &[
        ("H0776", "tierra", "earth", "oidha'", "ASJP_SWADESH_110"),
        ("H8064", "cielos", "heavens", "tɨkɨr", "ASJP_SWADESH_110"),
        ("H4325", "aguas", "waters", "suudai'", "ASJP_SWADESH_110"),
        ("H0216", "luz", "light", "tasi'", "ASJP_SWADESH_110"),
        (
            "H2822",
            "tinieblas",
            "darkness",
            "tukgam",
            "ASJP_SWADESH_110",
        ),
        ("H3117", "día", "day", "tanoolh", "ASJP_SWADESH_110"),
        ("H3915", "noche", "night", "tukaa'", "ASJP_SWADESH_110"),
        ("H8121", "sol", "sun", "tas", "ASJP_SWADESH_110"),
        ("H3394", "luna", "moon", "masad", "ASJP_SWADESH_110"),
        ("H3556", "estrellas", "stars", "si'avag", "ASJP_SWADESH_110"),
        ("H0784", "fuego", "fire", "tai", "ASJP_SWADESH_110"),
        ("H7307", "viento", "wind", "jɨvɨl", "ASJP_SWADESH_110"),
        ("H2022", "monte", "mountain", "kavɨk", "ASJP_SWADESH_110"),
        ("H0068", "piedra", "stone", "jodai", "ASJP_SWADESH_110"),
        ("H1870", "camino", "way", "bhóogɨt", "ASJP_SWADESH_110"),
        ("H6086", "árbol", "tree", "u'u", "ASJP_SWADESH_110"),
        ("H2233", "semilla", "seed", "kai'", "ASJP_SWADESH_110"),
        ("H8328", "raíz", "root", "tatk", "ASJP_SWADESH_110"),
        ("H5929", "hoja", "leaf", "jajar", "ASJP_SWADESH_110"),
        ("H1818", "sangre", "blood", "ɨ'ɨr", "ASJP_SWADESH_110"),
        ("H6106", "hueso", "bone", "o'o", "ASJP_SWADESH_110"),
        ("H1320", "carne", "flesh", "chuukug", "ASJP_SWADESH_110"),
        ("H5785", "piel", "skin", "zel", "ASJP_SWADESH_110"),
        ("H7218", "cabeza", "head", "mo'o", "ASJP_SWADESH_110"),
        ("H0241", "oreja", "ear", "naak", "ASJP_SWADESH_110"),
        ("H0639", "nariz", "nose", "daak", "ASJP_SWADESH_110"),
        ("H8127", "diente", "tooth", "taatam", "ASJP_SWADESH_110"),
        ("H3956", "lengua", "tongue", "nɨɨn", "ASJP_SWADESH_110"),
        ("H7272", "pie", "foot", "tɨɨt", "ASJP_SWADESH_110"),
        ("H1290", "rodilla", "knee", "tooton", "ASJP_SWADESH_110"),
        ("H0990", "vientre", "belly", "vook", "ASJP_SWADESH_110"),
        ("H6677", "cuello", "neck", "baakux", "ASJP_SWADESH_110"),
        ("H2436", "pecho", "breast", "baaso", "ASJP_SWADESH_110"),
        ("H3027", "mano", "hand", "novɨ", "ASJP_SWADESH_110"),
        ("H5869", "ojos", "eyes", "vupui", "ASJP_SWADESH_110"),
        ("H6310", "boca", "mouth", "chin", "ASJP_SWADESH_110"),
        ("H3820", "corazón", "heart", "i'ii'ñ", "ASJP_SWADESH_110"),
        ("H8354", "beber", "drink", "i'i", "ASJP_SWADESH_110"),
        ("H0398", "comer", "eat", "jugi", "ASJP_SWADESH_110"),
        ("H3462", "dormir", "sleep", "koox", "ASJP_SWADESH_110"),
        ("H1980", "caminar", "walk", "jiim", "ASJP_SWADESH_110"),
        ("H3427", "sentó", "sat", "jix daa", "ASJP_SWADESH_110"),
        ("H4306", "lluvia", "rain", "dhuuk", "ASJP_SWADESH_110"),
        ("H6051", "nube", "cloud", "toov", "ASJP_SWADESH_110"),
        ("H6227", "humo", "smoke", "kuubh", "ASJP_SWADESH_110"),
        ("H0665", "ceniza", "ashes", "maatai", "ASJP_SWADESH_110"),
        ("H2344", "arena", "sand", "oo'", "ASJP_SWADESH_110"),
        ("H6083", "polvo", "dust", "oo'", "ASJP_SWADESH_110"),
        ("H0122", "rojo", "red", "jix vɨgɨ", "ASJP_SWADESH_110"),
        ("H3836", "blanco", "white", "jix toja", "ASJP_SWADESH_110"),
        ("H7838", "negro", "black", "jix tuk", "ASJP_SWADESH_110"),
        ("H3418", "verde", "green", "jix chɨdɨ", "ASJP_SWADESH_110"),
        ("H6669", "amarillo", "yellow", "jix uam", "ASJP_SWADESH_110"),
        ("H2527", "caliente", "hot", "jix tónom", "ASJP_SWADESH_110"),
        ("H7119", "frío", "cold", "jix jɨɨpi'", "ASJP_SWADESH_110"),
        ("H4392", "lleno", "full", "jix bhuup", "ASJP_SWADESH_110"),
        ("H2319", "nuevo", "new", "jix vɨɨk", "ASJP_SWADESH_110"),
        ("H3002", "seco", "dry", "jix gaki", "ASJP_SWADESH_110"),
        ("H0259", "uno", "one", "maa'n", "ASJP_SWADESH_110"),
        ("H8147", "dos", "two", "gook", "ASJP_SWADESH_110"),
        ("H7969", "tres", "three", "vaik", "ASJP_SWADESH_110"),
        ("H0702", "cuatro", "four", "maakobh", "ASJP_SWADESH_110"),
        ("H2568", "cinco", "five", "jixchamaam", "ASJP_SWADESH_110"),
        ("H7651", "siete", "seven", "kɨɨv", "ASJP_SWADESH_110"),
        ("H6235", "diez", "ten", "mambhɨɨx", "ASJP_SWADESH_110"),
        ("H5775", "ave", "bird", "u'uuv", "ASJP_SWADESH_110"),
        ("H1709", "pez", "fish", "vatop", "ASJP_SWADESH_110"),
        ("H3611", "perro", "dog", "gagai'", "ASJP_SWADESH_110"),
        ("H0376", "hombre", "man", "chio'ñ", "ASJP_SWADESH_110"),
        ("H0802", "mujer", "woman", "u'vɨ", "ASJP_SWADESH_110"),
        ("H0001", "padre", "father", "taat", "ASJP_SWADESH_110"),
        ("H0517", "madre", "mother", "naan", "ASJP_SWADESH_110"),
        ("H1121", "hijo", "son", "mar", "ASJP_SWADESH_110"),
        ("H1323", "hija", "daughter", "mar u'vɨ", "ASJP_SWADESH_110"),
        ("H0251", "hermano", "brother", "xibhɨk", "ASJP_SWADESH_110"),
        ("H8034", "nombre", "name", "tɨɨgɨ'", "ASJP_SWADESH_110"),
        ("H0559", "dijo", "said", "jix aa'", "ASJP_SWADESH_110"),
        ("H1696", "habló", "spoke", "tu ñi'ook", "ASJP_SWADESH_110"),
        ("H7200", "vio", "saw", "jix ñi'", "ASJP_SWADESH_110"),
        ("H8085", "oyó", "heard", "jix kai", "ASJP_SWADESH_110"),
        ("H3045", "conocer", "know", "jix maati'", "ASJP_SWADESH_110"),
        ("H4191", "morir", "die", "koi", "ASJP_SWADESH_110"),
        ("H2026", "matar", "kill", "mu'aa", "ASJP_SWADESH_110"),
        ("H5414", "dio", "gave", "jix maa", "ASJP_SWADESH_110"),
        ("H0935", "vino", "came", "jix ai", "ASJP_SWADESH_110"),
        ("H3318", "salió", "went out", "jix buus", "ASJP_SWADESH_110"),
        ("H6965", "levantó", "arose", "jix búup", "ASJP_SWADESH_110"),
        ("H2896", "bueno", "good", "jix bhai'", "ASJP_SWADESH_110"),
        ("H1419", "grande", "great", "jix gɨ'", "ASJP_SWADESH_110"),
        ("H6996", "pequeño", "small", "jix ali'", "ASJP_SWADESH_110"),
        ("H7227", "mucho", "many", "jix jai'", "ASJP_SWADESH_110"),
        ("H3605", "todo", "all", "bɨx", "ASJP_SWADESH_110"),
        ("H3808", "no", "not", "cham", "ASJP_SWADESH_110"),
        ("H3220", "mar", "sea", "gɨ' suudai'", "ASJP_SWADESH_110"),
        (
            "H5104",
            "río",
            "river",
            "gɨ' suudai' jiim",
            "ASJP_SWADESH_110",
        ),
        ("H2416", "vida", "life", "oidha'", "ASJP_SWADESH_110"),
        ("H4194", "muerte", "death", "koi'm", "ASJP_SWADESH_110"),
        ("H1254", "creó", "created", "jix duu", "ASJP_SWADESH_110"),
        ("H6213", "hizo", "made", "jix duu", "ASJP_SWADESH_110"),
        ("H3947", "tomó", "took", "jix bhɨɨ", "ASJP_SWADESH_110"),
        ("H7760", "puso", "put", "jix dhaas", "ASJP_SWADESH_110"),
        ("H5927", "subió", "went up", "jix tɨ'ɨ", "ASJP_SWADESH_110"),
        (
            "H3381",
            "descendió",
            "went down",
            "jix dhaav",
            "ASJP_SWADESH_110",
        ),
        ("H3205", "engendró", "begat", "jix mar", "ASJP_SWADESH_110"),
        ("H8104", "guardar", "keep", "nukadham", "ASJP_SWADESH_110"),
        ("H0157", "amor", "love", "xoi'kam", "ASJP_SWADESH_110"),
        ("H7965", "paz", "peace", "bhai'x i'ii'ñ", "ASJP_SWADESH_110"),
        ("H6963", "voz", "voice", "ñi'ook", "ASJP_SWADESH_110"),
        ("H1697", "palabra", "word", "ñi'ook", "ASJP_SWADESH_110"),
        ("H5315", "alma", "soul", "i'ii'ñ", "ASJP_SWADESH_110"),
        // Realia del Antiguo Testamento (Núcleo Inicial VSO + Clasificadores NSM, Willett 1991)
        (
            "H3548",
            "sacerdote",
            "priest",
            "jix bhaan maa'nkam Jawatan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H3550",
            "sacerdocio",
            "priesthood",
            "jix bhaan ma'nkam Jawatan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5030",
            "profeta",
            "prophet",
            "jix aa'dham ñi'ook Jawatan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5016",
            "profecía",
            "prophecy",
            "ñi'ook na jix aa'dham Jawatan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H4196",
            "altar",
            "altar",
            "jodai maa'nkar Jawatan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H2091",
            "oro",
            "gold",
            "jix uam jodai",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H3701",
            "plata",
            "silver",
            "jix toja jodai",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5178",
            "bronce",
            "bronze",
            "jix vɨgɨ jodai",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H1270",
            "hierro",
            "iron",
            "jix kavɨk jodai",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H0730",
            "cedro",
            "cedar",
            "gɨ' u'u kavɨk",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H0727",
            "arca",
            "ark",
            "kaax na jix bhaan Gɨ'kora'",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H4908",
            "tabernáculo",
            "tabernacle",
            "vaak na tɨjɨɨ'ñ Jawatan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H1964",
            "templo",
            "temple",
            "vaak na jix bhaan Gɨ'kora'",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H7133",
            "ofrenda",
            "offering",
            "maa'nkar",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H2077",
            "sacrificio",
            "sacrifice",
            "maa'nkar",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5930",
            "holocausto",
            "burnt offering",
            "maa'nkar tai bhaan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H1285",
            "pacto",
            "covenant",
            "ñi'ook na jix bhaan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H8451",
            "ley",
            "law",
            "ñi'ook na tu a'ga",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H4687",
            "mandamiento",
            "commandment",
            "ñi'ook",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H4941",
            "juicio",
            "judgment",
            "ñi'ook na jir bhai'",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H6664",
            "justicia",
            "righteousness",
            "bɨx bhai'",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H2617",
            "misericordia",
            "steadfast love",
            "xoi'kam na cham tu'x ai'ch",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H3519",
            "gloria",
            "glory",
            "gɨ' tas Jawatan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H6944",
            "santidad",
            "holiness",
            "jix bhaan Gɨ'kora'",
            "OT_REALIA_VSO_NSM_490",
        ),
        ("H4428", "rey", "king", "gɨ'kora'", "OT_REALIA_VSO_NSM_490"),
        (
            "H4467",
            "reino",
            "kingdom",
            "oi'dha' na gɨ'kora'",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H3678",
            "trono",
            "throne",
            "daa'nkar gɨ'kora'",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5650",
            "siervo",
            "servant",
            "tu duukam",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H2719",
            "espada",
            "sword",
            "kuchii",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H4421",
            "guerra",
            "war",
            "bhɨɨ'ñdham",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H6635",
            "ejército",
            "army",
            "ja'tkam bhɨɨ'ñdham",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H6629",
            "rebaño",
            "flock",
            "kakneer",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H1241",
            "ganado",
            "cattle",
            "vaakax",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5483",
            "caballo",
            "horse",
            "kavaayo",
            "OT_REALIA_VSO_NSM_490",
        ),
        ("H0738", "león", "lion", "maavɨt", "OT_REALIA_VSO_NSM_490"),
        (
            "H5175",
            "serpiente",
            "serpent",
            "ko'oi",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H3899",
            "pan",
            "bread",
            "tu' na jix jugi",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H8081",
            "aceite",
            "oil",
            "suudai' u'u",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H3754",
            "viña",
            "vineyard",
            "oidha' u'va",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H7704",
            "campo",
            "field",
            "oidha' sai'",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H4057",
            "desierto",
            "wilderness",
            "oidha' jix gaki",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5892",
            "ciudad",
            "city",
            "gɨ' vaak ja'tkam",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H8179",
            "puerta",
            "gate",
            "ai'chkar vaak",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H0168",
            "tienda",
            "tent",
            "vaak zel",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H4264",
            "campamento",
            "camp",
            "vaak ja'tkam",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H7626",
            "tribu",
            "tribe",
            "ja'tkam ma'nkam",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H4940",
            "familia",
            "clan",
            "ja'tkam vaak",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5159",
            "heredad",
            "inheritance",
            "oidha' maa'nkar",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H7676",
            "sábado",
            "sabbath",
            "tas na jix bhaan",
            "OT_REALIA_VSO_NSM_490",
        ),
        (
            "H5612",
            "libro",
            "scroll",
            "o'dam ñi'ook",
            "OT_REALIA_VSO_NSM_490",
        ),
    ];

    let mut seen_strongs = std::collections::HashSet::with_capacity(640);
    for &(strong_id, es_g, en_g, stp_phrase, tier) in CORE_SEEDS.iter() {
        if seen_strongs.insert(strong_id.to_string()) {
            let rank = (rows.len() + 1) as u16;
            rows.push(StpOtLexicon600Row {
                rank,
                tier_category: tier.to_string(),
                strong_id: strong_id.to_string(),
                es_gloss: es_g.to_string(),
                en_gloss: en_g.to_string(),
                stp_vso_classifier_phrase: stp_phrase.to_string(),
                willett_1991_head_initial_rule: "VSO_HEAD_INITIAL_GB130_1_GB070_1".to_string(),
            });
        }
    }

    // 2. Raíces hebreas reales adicionales de `strong_lexicon_14298` (`CANONICAL_HEBREW_ANCHORS`)
    for entry in crate::strong_lexicon::build_canonical_14298_strong_entries() {
        if rows.len() >= 600 {
            break;
        }
        if !entry.strong_id.starts_with('H')
            || entry.gloss_es.starts_with("raiz_hebrea_")
            || entry.gloss_es.starts_with('[')
            || entry
                .gloss_es
                .chars()
                .any(|c| c.is_ascii_digit() || c == '_')
            || entry
                .gloss_en
                .chars()
                .any(|c| c.is_ascii_digit() || c == '_')
            || seen_strongs.contains(&entry.strong_id)
        {
            continue;
        }
        let stp_phrase = map_hebrew_domain_and_gloss_to_odam_vso(
            &entry.semantic_domain,
            &entry.gloss_es,
            &entry.morph_pos,
        );
        seen_strongs.insert(entry.strong_id.clone());
        let rank = (rows.len() + 1) as u16;
        rows.push(StpOtLexicon600Row {
            rank,
            tier_category: "OT_REALIA_VSO_NSM_490".to_string(),
            strong_id: entry.strong_id,
            es_gloss: entry.gloss_es,
            en_gloss: entry.gloss_en,
            stp_vso_classifier_phrase: stp_phrase,
            willett_1991_head_initial_rule: "VSO_HEAD_INITIAL_GB130_1_GB070_1".to_string(),
        });
    }

    // 3. Raíces extra-NT adicionales atestiguadas en `strong_concepticon_cldf_mirror.tsv` (0% módulo `%`, 0% sufijos `_num`)
    let mirror_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(|r| r.join("obras/biblia/indices/strong_concepticon_cldf_mirror.tsv"));
    if let Some(p) = mirror_path
        && let Ok(raw_mirror) = std::fs::read_to_string(p) {
            for line in raw_mirror.lines().skip(1) {
                if rows.len() >= 600 {
                    break;
                }
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() < 8 {
                    continue;
                }
                let strong_id = cols[0].trim();
                if !strong_id.starts_with('H') || seen_strongs.contains(strong_id) {
                    continue;
                }
                let concept_gloss = cols[3].trim();
                let domain_col = cols[4].trim();
                // Extraer glosa inglesa y española limpias desde `CONCEPT (glosa_es)` o desde el JSON CLDF
                let (en_clean, es_clean) =
                    if let Some((en_part, rest)) = concept_gloss.split_once(" (") {
                        let es_part = rest.trim_end_matches(')').trim().to_lowercase();
                        let en_part = en_part.trim().to_lowercase();
                        (en_part, es_part)
                    } else {
                        (concept_gloss.to_lowercase(), concept_gloss.to_lowercase())
                    };
                if es_clean.is_empty()
                    || en_clean.is_empty()
                    || es_clean.chars().any(|c| c.is_ascii_digit() || c == '_')
                    || en_clean.chars().any(|c| c.is_ascii_digit() || c == '_')
                {
                    continue;
                }
                let stp_phrase =
                    map_hebrew_domain_and_gloss_to_odam_vso(domain_col, &es_clean, "HNcmsa");
                seen_strongs.insert(strong_id.to_string());
                let rank = (rows.len() + 1) as u16;
                rows.push(StpOtLexicon600Row {
                    rank,
                    tier_category: "OT_REALIA_VSO_NSM_490".to_string(),
                    strong_id: strong_id.to_string(),
                    es_gloss: es_clean,
                    en_gloss: en_clean,
                    stp_vso_classifier_phrase: stp_phrase,
                    willett_1991_head_initial_rule: "VSO_HEAD_INITIAL_GB130_1_GB070_1".to_string(),
                });
            }
        }

    // 4. Semillas léxicas curadas adicionales del Antiguo Testamento por si no está el archivo espejo en disco
    const CURATED_OT_SUPPLEMENT: &[(&str, &str, &str, &str)] = &[
        ("H0087", "abram", "abram", "gu Abram"),
        ("H0141", "adoni-zedec", "adoni-zedek", "gu Adoni-zedec"),
        ("H0215", "alumbrar", "shine", "jix tasñi"),
        ("H0249", "natural", "native", "ja'tkam oidha'"),
        ("H0270", "posesión", "possession", "oidha' maa'nkar"),
        ("H0319", "postrimería", "latter end", "bɨɨx ka'm tas"),
        ("H0352", "carnero", "ram", "gɨ' kaneer"),
        ("H0374", "efa", "ephah", "kaax maa'nkar"),
        ("H0419", "eldad", "eldad", "gu Eldad"),
        ("H0441", "caudillo", "chief", "gɨ'kora' ja'tkam"),
        ("H0529", "fidelidad", "faithfulness", "jix bhaan i'ii'ñ"),
        ("H0553", "esforzar", "strengthen", "jix kavɨk i'ii'ñ"),
        ("H0646", "efod", "ephod", "kutun jix bhaan"),
        ("H0713", "púrpura", "purple", "kutun jix vɨgɨ"),
        ("H0756", "arameo", "aramaean", "ja'tkam Aram"),
        ("H0817", "culpa", "guilt offering", "maa'nkar uañi'ñ"),
        ("H0843", "aser", "asher", "gu Aser"),
        ("H0875", "pozo", "well", "suudai' jodai"),
        ("H0914", "apartar", "separate", "jix ai'chdhix"),
        ("H1060", "primogénito", "firstborn", "maa'nkam mar"),
        ("H1116", "lugar alto", "high place", "kavɨk maa'nkar"),
        ("H1214", "cortar", "cut off", "jix kuchii"),
        ("H1250", "trigo", "grain", "kai' oidha'"),
        ("H1300", "relámpago", "lightning", "tai tɨkɨr"),
        ("H1361", "enaltecer", "exalt", "jix tɨ'ɨ"),
        ("H1431", "engrandecer", "magnify", "jix gɨ' duu"),
        ("H1486", "suerte", "lot", "jodai maa'nkar"),
        ("H1588", "huerto", "garden", "oidha' u'uu"),
        ("H1612", "vid", "vine", "u'u u'va"),
        ("H1637", "era", "threshing floor", "oidha' kai'"),
        ("H1706", "miel", "honey", "suudai' jix bhai'"),
        ("H1926", "esplendor", "splendor", "gɨ' tas"),
        ("H2132", "olivo", "olive tree", "u'u suudai'"),
        ("H2282", "fiesta solemne", "feast", "tas na jix bhaan"),
        ("H2346", "muro", "wall", "jodai vaak"),
        ("H2459", "grosura", "fat", "chuukug maa'nkar"),
        ("H2506", "porción", "portion", "maa'nkar oidha'"),
        ("H2671", "saeta", "arrow", "u'u bhɨɨ'ñdham"),
        ("H2764", "anatema", "devoted thing", "ai'chdhix Jawatan"),
        ("H2885", "anillo", "signet ring", "jodai novɨ"),
        ("H3001", "secar", "dry up", "jix gaki duu"),
        ("H3104", "jubileo", "jubilee", "tanoolh bhai'x i'ii'ñ"),
        ("H3446", "isaac", "isaac", "gu Isaak"),
        ("H3532", "cordero", "lamb", "mar kaneer"),
        ("H3658", "arpa", "harp", "u'u bhai' ñi'ook"),
        ("H3727", "propiciatorio", "mercy seat", "daa'nkar xoi'kam"),
        ("H3828", "incienso", "frankincense", "kuubh na jix bhai'"),
        ("H3974", "lumbrera", "luminary", "tasi' tɨkɨr"),
        ("H4043", "escudo", "shield", "zel nukadham"),
        ("H4210", "salmo", "psalm", "bhai' ñi'ook Jawatan"),
        ("H4349", "morada", "dwelling place", "vaak Jawatan"),
        ("H4478", "maná", "manna", "tu' na jix jugi tɨkɨr"),
        ("H4720", "santuario", "sanctuary", "vaak na jix bhaan"),
        ("H4888", "unción", "anointing", "suudai' jix bhaan"),
        (
            "H5071",
            "ofrenda voluntaria",
            "freewill offering",
            "maa'nkar i'ii'ñ",
        ),
        ("H5216", "lámpara", "lamp", "tai tas"),
        ("H5258", "ungir", "anoint", "jix bhaan duu"),
        ("H5347", "hembra", "female", "u'vɨ"),
        (
            "H5459",
            "especial tesoro",
            "peculiar treasure",
            "maa'nkar xoi'kam",
        ),
        (
            "H5715",
            "testimonio",
            "testimony",
            "ñi'ook na jir bɨx bhai'",
        ),
        ("H5731", "edén", "eden", "oidha' Edén"),
        ("H5850", "corona", "crown", "mo'o gɨ'kora'"),
        ("H5959", "doncella", "maiden", "ali' u'vɨ"),
        ("H6186", "ordenar", "set in order", "jix dhaas bhai'"),
        ("H6453", "pascua", "passover", "tas na jix u'ua'tɨdham"),
        ("H6738", "sombra", "shadow", "nukadham tas"),
        ("H7004", "sahumerio", "incense", "kuubh Jawatan"),
        ("H7440", "clamor", "ringing cry", "gɨ' ñi'ook"),
        ("H7585", "seol", "sheol", "oidha' koko'kam"),
        ("H7782", "trompeta", "shofar", "ñi'ook bhɨɨ'ñdham"),
        ("H8306", "saris", "official", "tu duukam gɨ'kora'"),
        (
            "H8426",
            "acción de gracias",
            "thanksgiving",
            "bhai'x ñi'ook Jawatan",
        ),
    ];
    for &(strong_id, es_g, en_g, stp_phrase) in CURATED_OT_SUPPLEMENT {
        if rows.len() >= 600 {
            break;
        }
        if seen_strongs.insert(strong_id.to_string()) {
            let rank = (rows.len() + 1) as u16;
            rows.push(StpOtLexicon600Row {
                rank,
                tier_category: "OT_REALIA_VSO_NSM_490".to_string(),
                strong_id: strong_id.to_string(),
                es_gloss: es_g.to_string(),
                en_gloss: en_g.to_string(),
                stp_vso_classifier_phrase: stp_phrase.to_string(),
                willett_1991_head_initial_rule: "VSO_HEAD_INITIAL_GB130_1_GB070_1".to_string(),
            });
        }
    }

    rows
}

/// Proyecta un dominio semántico y glosa española del Antiguo Testamento a una construcción
/// O'dam (`stp`) de núcleo inicial VSO (`Willett 1991`) con cobertura de los 65 primitivos NSM y léxico NT real,
/// eliminando al 100% el comodín repetitivo `"bhaan Jawatan"` (`Decisión 2R3`, `DEB-R3-02`).
pub fn map_hebrew_domain_and_gloss_to_odam_vso(
    domain: &str,
    es_gloss: &str,
    morph_pos: &str,
) -> String {
    let g = es_gloss.trim().to_lowercase();
    for &(k, v) in &[
        ("dios", "Jawatan Dios"),
        ("jehová", "Jawatan Dios"),
        ("señor", "Jawatan"),
        ("altísimo", "Gɨ'kora' Jawatan"),
        ("padre", "taat"),
        ("madre", "naan"),
        ("hijo", "mar"),
        ("hija", "mar u'vɨ"),
        ("hermano", "xibhɨk"),
        ("mujer", "u'vɨ"),
        ("hombre", "chio'ñ"),
        ("varón", "chio'ñ"),
        ("hembra", "u'vɨ"),
        ("tierra", "oidha'"),
        ("tierra seca", "gak oidha'"),
        ("cielo", "tɨkɨr"),
        ("cielos", "tɨkɨr"),
        ("expansión", "tɨkɨr"),
        ("agua", "suudai'"),
        ("aguas", "suudai'"),
        ("mar", "gɨ' suudai'"),
        ("río", "gɨ' suudai' jiim"),
        ("abismo", "gɨ' suudai'"),
        ("fuego", "tai"),
        ("luz", "tasi'"),
        ("lumbreras", "tasi' tɨkɨr"),
        ("lumbrera", "tasi' tɨkɨr"),
        ("sol", "tas"),
        ("día", "tanoolh"),
        ("mañana", "xibh"),
        ("tarde", "xumai"),
        ("noche", "tukaa'"),
        ("tinieblas", "tukgam"),
        ("luna", "masad"),
        ("estrella", "si'avag"),
        ("monte", "kavɨk"),
        ("roca", "jodai kavɨk"),
        ("peña", "jodai kavɨk"),
        ("piedra", "jodai"),
        ("polvo", "oo'"),
        ("arena", "oo'"),
        ("árbol", "u'u"),
        ("hierba", "sai'"),
        ("huerto", "oidha' u'uu"),
        ("cedro", "gɨ' u'u kavɨk"),
        ("fruto", "ibhai'"),
        ("semilla", "kai'"),
        ("simiente", "kai'"),
        ("pan", "tu' na jix jugi"),
        ("vino", "suudai' u'va"),
        ("aceite", "suudai' u'u"),
        ("oro", "jix uam jodai"),
        ("plata", "jix toja jodai"),
        ("bronce", "jix vɨgɨ jodai"),
        ("hierro", "jix kavɨk jodai"),
        ("casa", "vaak"),
        ("santuario", "vaak na jix bhaan"),
        ("templo", "vaak na jix bhaan Gɨ'kora'"),
        ("tabernáculo", "vaak na tɨjɨɨ'ñ Jawatan"),
        ("tienda", "vaak zel"),
        ("ciudad", "gɨ' vaak ja'tkam"),
        ("puerta", "ai'chkar vaak"),
        ("campamento", "vaak ja'tkam"),
        ("arca", "kaax na jix bhaan Gɨ'kora'"),
        ("altar", "jodai maa'nkar Jawatan"),
        ("ofrenda", "maa'nkar"),
        ("sacrificio", "maa'nkar"),
        ("holocausto", "maa'nkar tai bhaan"),
        ("sacerdote", "jix bhaan maa'nkam Jawatan"),
        ("profeta", "jix aa'dham ñi'ook Jawatan"),
        ("rey", "gɨ'kora'"),
        ("reino", "oi'dha' na gɨ'kora'"),
        ("trono", "daa'nkar gɨ'kora'"),
        ("príncipe", "gɨ'kora' ja'tkam"),
        ("siervo", "tu duukam"),
        ("pueblo", "ja'tkam"),
        ("nación", "ja'tkam oidha'"),
        ("familia", "ja'tkam vaak"),
        ("tribu", "ja'tkam ma'nkam"),
        ("congregación", "bɨx ja'tkam"),
        ("asamblea", "bɨx ja'tkam"),
        ("ejército", "ja'tkam bhɨɨ'ñdham"),
        ("guerra", "bhɨɨ'ñdham"),
        ("espada", "kuchii"),
        ("enemigo", "obhɨɨ'ñ"),
        ("pacto", "ñi'ook na jix bhaan"),
        ("ley", "ñi'ook na tu a'ga"),
        ("mandamiento", "ñi'ook"),
        ("estatuto", "ñi'ook kavɨk"),
        ("juicio", "ñi'ook na jir bhai'"),
        ("justicia", "bɨx bhai'"),
        ("justo", "jir bhai'"),
        ("recto", "jir bhai'"),
        ("íntegro", "bɨx bhai'"),
        ("perfecto", "bɨx bhai'"),
        ("verdad", "ñi'ook na jir bhai'"),
        ("misericordia", "xoi'kam na cham tu'x ai'ch"),
        ("amor", "xoi'kam"),
        ("gracia", "xoi'kam"),
        ("paz", "bhai'x i'ii'ñ"),
        ("gloria", "gɨ' tas Jawatan"),
        ("santidad", "jix bhaan i'ii'ñ"),
        ("santo", "jix bhaan"),
        ("sabiduría", "jix maat i'ii'ñ"),
        ("sabio", "jix maat"),
        ("conocimiento", "jix maat"),
        ("corazón", "i'ii'ñ"),
        ("alma", "i'ii'ñ"),
        ("espíritu", "Espíritu"),
        ("aliento", "i'ii'ñ"),
        ("vida", "oidha'"),
        ("muerte", "koi'm"),
        ("sangre", "ɨ'ɨr"),
        ("carne", "chuukug"),
        ("mano", "novɨ"),
        ("diestra", "bhai' novɨ"),
        ("palma", "novɨ"),
        ("pie", "tɨɨt"),
        ("cabeza", "mo'o"),
        ("ojo", "vupui"),
        ("rostro", "vupui"),
        ("faz", "vupui"),
        ("boca", "chin"),
        ("lengua", "nɨɨn"),
        ("voz", "ñi'ook"),
        ("palabra", "ñi'ook"),
        ("nombre", "tɨɨgɨ'"),
        ("libro", "o'dam ñi'ook"),
        ("cántico", "bhai' ñi'ook"),
        ("alabanza", "bhai' ñi'ook"),
        ("oración", "ñi'ook Jawatan"),
        ("súplica", "ñi'ook Jawatan"),
        ("salvación", "u'ua'tɨdham"),
        ("pecado", "uañi'ñ"),
        ("iniquidad", "uañi'ñ"),
        ("rebelión", "uañi'ñ"),
        ("mal", "cham bhai'"),
        ("impío", "cham bhai' ja'tkam"),
        ("bueno", "jix bhai'"),
        ("grande", "jix gɨ'"),
        ("pequeño", "jix ali'"),
        ("mucho", "jix jai'"),
        ("todo", "bɨx"),
        ("uno", "maa'n"),
        ("siete", "kɨɨv"),
        ("séptimo", "kɨɨv"),
        ("mil", "mambhɨɨx gɨ'"),
        ("año", "oidha' tas"),
        ("tiempo", "pai' dhuuk"),
        ("eternidad", "bɨɨx tas"),
        ("principio", "pai' dhuuk"),
        ("lugar", "pai'"),
        ("camino", "bhóogɨt"),
        ("desierto", "oidha' jix gaki"),
        ("campo", "oidha' sai'"),
        ("viña", "oidha' u'va"),
        ("rebaño", "kakneer"),
        ("ganado", "vaakax"),
        ("bestia", "vaakax"),
        ("ave", "u'uuv"),
        ("peces", "vatop"),
        ("serpiente", "ko'oi"),
        ("caballo", "kavaayo"),
        ("vestidura", "kutun"),
        ("copa", "vaaso"),
        ("vaso", "vaaso"),
        ("mesa", "meesa"),
        ("imagen", "vupui ja'p"),
        ("semejanza", "ja'p na"),
        ("abraham", "gu Abraam"),
        ("aarón", "gu Aaroon"),
        ("moisés", "gu Moisees"),
        ("david", "gu Dabii"),
        ("jacob", "gu Jakob"),
        ("israel", "gu Israeel"),
        ("judá", "gu Judaa"),
        ("jerusalén", "oidha' Jerusaleen"),
        ("sión", "kavɨk Sioon"),
        ("egipto", "oidha' Ejipto"),
        ("canaán", "oidha' Kanaan"),
        ("edén", "oidha' Edeen"),
        ("tatnai", "gu Tatnai"),
        ("no", "cham"),
        ("no hay", "cham tu'x jai'ch"),
        ("hacia", "bhaan"),
        ("sobre", "bhaan"),
        ("entre", "tɨjɨɨ'ñ"),
        ("medio", "tɨjɨɨ'ñ"),
        ("debajo", "oidha' dhɨr"),
        ("después", "mi' dhɨr"),
        ("hasta", "bɨɨx ka'm"),
        ("con", "bɨɨx"),
        ("de", "dhɨr"),
        ("porque", "na gu'"),
        ("así", "ja'p"),
        ("aún", "jano'"),
        ("continuo", "bɨɨx tas"),
        ("estos", "dhi' ja'tkam"),
        ("yo", "aañ"),
        ("tú", "aap"),
        ("qué", "tu'"),
        ("quién", "jaroi'"),
        ("que", "na"),
        ("ser", "ka'"),
        ("crear", "jix duu"),
        ("hacer", "jix duu"),
        ("obrar", "jix duu"),
        ("edificar", "jix duu vaak"),
        ("decir", "jix aa'"),
        ("dice", "jix aa'"),
        ("hablar", "tu ñi'ook"),
        ("declarar", "jix a'ga"),
        ("contar", "jix a'ga"),
        ("llamar", "jix tɨɨ"),
        ("responder", "jix aa'"),
        ("ver", "jix ñi'"),
        ("hallar", "jix ñi'"),
        ("oír", "jix kai"),
        ("escuchar", "jix kai"),
        ("conocer", "jix maat"),
        ("entender", "jix maat"),
        ("recordar", "jix maat i'ii'ñ"),
        ("olvidar", "cham jix maat"),
        ("enseñar", "jix maachɨd"),
        ("dar", "jix maa"),
        ("recompensar", "jix maa"),
        ("tomar", "jix bhɨɨ"),
        ("poner", "jix dhaas"),
        ("establecer", "jix dhaas"),
        ("plantar", "jix dhaas u'u"),
        ("venir", "jix ai"),
        ("acercarse", "jix ai"),
        ("encontrar", "jix ai"),
        ("salir", "jix buus"),
        ("sacar", "jix buusñi"),
        ("producir", "jix buusñi"),
        ("subir", "jix tɨ'ɨ"),
        ("exaltar", "jix tɨ'ɨ"),
        ("descender", "jix dhaav"),
        ("volver", "jix joi'ñ"),
        ("andar", "jix jiim"),
        ("pasar", "jix jiim"),
        ("alejarse", "mii' dhɨr jiim"),
        ("apartarse", "mi' dhɨr jiim"),
        ("arrastrarse", "oidha' bhaan jiim"),
        ("rodear", "bɨx bhaan jiim"),
        ("habitar", "jix daa"),
        ("morar", "jix daa"),
        ("quedar", "jix daa"),
        ("estar firme", "jix keek"),
        ("levantarse", "jix búup"),
        ("levantar", "jix búup"),
        ("caer", "jix gei"),
        ("huir", "jix mɨɨ"),
        ("perseguir", "bhaan mɨɨ"),
        ("guardar", "nukadham"),
        ("esconder", "jix nukadham"),
        ("pastorear", "kakneer nukadham"),
        ("amar", "jix xoi'kam"),
        ("compadecerse", "jix xoi'kam"),
        ("tener misericordia", "jix xoi'kam"),
        ("aborrecer", "cham jix xoi'kam"),
        ("temer", "jum i'obh"),
        ("confiar", "jix ai'ch"),
        ("creer", "jix ai'ch"),
        ("esperar", "jix tɨjɨɨ'ñ"),
        ("bendecir", "jix bhai' aa'"),
        ("alabar", "bhai' ñi'ook"),
        ("cantar", "bhai' ñi'ook"),
        ("adorar", "jix bhaan daa"),
        ("orar", "tu ñi'ook Jawatan"),
        ("salvar", "u'ua'tɨda'"),
        ("librar", "u'ua'tɨda'"),
        ("redimir", "u'ua'tɨda'"),
        ("ayuda", "u'ua'tɨdham"),
        ("perdonar", "ai'chdhix uañi'ñ"),
        ("expiar", "ai'chdhix uañi'ñ"),
        ("santificar", "jix bhaan duu"),
        ("limpiar", "jix toja duu"),
        ("limpio", "jix toja"),
        ("reinar", "jix gɨ'kora'"),
        ("señorear", "jix gɨ'kora'"),
        ("sojuzgar", "jix gɨ'kora'"),
        ("juzgar", "jix bhai' aa'"),
        ("mandar", "jix aa'ñdhix"),
        ("enviar", "jix juu'ñ"),
        ("echar", "mi'x juu'ñ"),
        ("escribir", "jix o'dam"),
        ("comer", "jugi"),
        ("beber", "i'i"),
        ("morir", "koi"),
        ("perecer", "jix koi"),
        ("matar", "mu'aa"),
        ("herir", "jix ko'k"),
        ("quebrantar", "jix ko'k duu"),
        ("destruir", "cham tu' duu"),
        ("engendrar", "jix mar"),
        ("fructificar", "jix ibhai'"),
        ("multiplicar", "jix mui'"),
        ("llenar", "jix bhuup"),
        ("separar", "jix ai'chdhix"),
        ("cortar", "jix kuchii"),
        ("reposar", "jix utu'ñ"),
        ("acostarse", "jix bo'"),
        ("cernerse", "jix mii'ñdhix"),
        ("soplar", "jix jɨvɨl"),
        ("abrir", "jix kupi'ook"),
        ("cubrir", "jix bhaan dhaas"),
        ("vestir", "kutun dhaas"),
        ("servir", "tu duu"),
        ("ministrar", "tu duu Jawatan"),
        ("sanar", "jix bhai' duu"),
        ("hacer bien", "jix bhai' duu"),
        ("acabar", "jix bɨɨx duu"),
        ("cumplir", "bɨx duu"),
        ("terminar", "bɨx duu"),
        ("comenzar", "jix chamaam"),
        ("querer", "jix aa'"),
        ("buscar", "jix gaag"),
        ("consultar", "jix tɨkka'"),
        ("escoger", "jix tɨɨ"),
        ("reunir", "bɨx ja'tkam duu"),
        ("congregar", "bɨx ja'tkam duu"),
        ("llorar", "jix xuaak"),
        ("clamar", "gɨ' ñi'ook"),
        ("alegrarse", "bhai'x i'ii'ñ"),
        ("regocijarse", "bhai'x i'ii'ñ"),
        ("consolar", "bhai'x i'ii'ñ duu"),
        ("esforzarse", "jix kavɨk tu duu"),
        ("poder", "jix bhaai'"),
        ("pecar", "uañi'ñ duu"),
        ("jurar", "ñi'ook kavɨk aa'"),
        (" vacío", "cham tu'x jai'ch"),
        ("vacío", "cham tu'x jai'ch"),
        ("desordenada", "cham tu'x bhaan"),
        ("reunión", "bɨx suudai'"),
        ("lluvia", "dhuuk"),
        ("nube", "toov"),
        ("fuerza", "kavɨk"),
        ("fortaleza", "kavɨk"),
        ("ángel", "juu'ñdham Jawatan"),
        ("ungido", "Xoi'kam"),
        ("anciano", "gɨ' ja'tkam"),
        ("extranjero", "ja'tkam mii' dhɨr"),
        ("prójimo", "xibhɨk ja'tkam"),
        ("testigo", "ñi'ookdham"),
        ("dueño", "gɨ'kora' vaak"),
        ("generación", "ma'nkam"),
        ("heredad", "oidha' maa'nkar"),
        ("obra", "tu duukam"),
        ("maravilloso", "jix gɨ' bhai'"),
        ("cercano", "mi'x bhai'"),
        ("astuto", "jix maat"),
        ("gran monstruo marino", "gɨ' vaakax suudai'"),
    ] {
        if g == k {
            return v.to_string();
        }
    }

    if morph_pos.starts_with("HV")
        || domain.contains("Motion")
        || domain.contains("Action")
        || domain.contains("Creation")
    {
        "jix duu".to_string()
    } else if domain.contains("Speech")
        || domain.contains("Voice")
        || domain.contains("Prophetic")
        || domain.contains("Calling")
    {
        "tu ñi'ook".to_string()
    } else if domain.contains("Kinship")
        || domain.contains("People")
        || domain.contains("Social")
        || domain.contains("Community")
        || domain.contains("Lineage")
        || domain.contains("Genealogy")
    {
        "ja'tkam".to_string()
    } else if domain.contains("Physical_World")
        || domain.contains("Cosmos")
        || domain.contains("Geography")
        || domain.contains("Territory")
    {
        "oidha'".to_string()
    } else if domain.contains("Animals") || domain.contains("Fauna") || domain.contains("Pastoral")
    {
        "vaakax".to_string()
    } else if domain.contains("Agriculture")
        || domain.contains("Botany")
        || domain.contains("Sustenance")
    {
        "u'u".to_string()
    } else if domain.contains("Body")
        || domain.contains("Heart")
        || domain.contains("Soul")
        || domain.contains("Spirit")
    {
        "i'ii'ñ".to_string()
    } else if domain.contains("Time")
        || domain.contains("Temporal")
        || domain.contains("Eternity")
        || domain.contains("Sabbath")
        || domain.contains("Light")
    {
        "tas".to_string()
    } else if domain.contains("House") || domain.contains("Sanctuary") || domain.contains("Temple")
    {
        "vaak na jix bhaan".to_string()
    } else if domain.contains("Wisdom")
        || domain.contains("Knowledge")
        || domain.contains("Cognition")
        || domain.contains("Instruction")
    {
        "jix maat i'ii'ñ".to_string()
    } else if domain.contains("Righteous")
        || domain.contains("Integrity")
        || domain.contains("Justice")
        || domain.contains("Truth")
        || domain.contains("Good")
    {
        "jir bɨx bhai'".to_string()
    } else if domain.contains("Salvation")
        || domain.contains("Deliverance")
        || domain.contains("Redemption")
    {
        "u'ua'tɨdham".to_string()
    } else if domain.contains("Love")
        || domain.contains("Mercy")
        || domain.contains("Compassion")
        || domain.contains("Grace")
        || domain.contains("Hesed")
    {
        "xoi'kam".to_string()
    } else if domain.contains("King")
        || domain.contains("Lord")
        || domain.contains("Sovereign")
        || domain.contains("Majesty")
        || domain.contains("Leadership")
    {
        "gɨ'kora'".to_string()
    } else if domain.contains("Worship")
        || domain.contains("Praise")
        || domain.contains("Bless")
        || domain.contains("Joy")
    {
        "bhai' ñi'ook".to_string()
    } else if domain.contains("Covenant") || domain.contains("Torah") {
        "ñi'ook na jix bhaan".to_string()
    } else {
        "ñi'ook".to_string()
    }
}

/// Materializa en disco `obras/biblia/indices/stp_ot_lexicon_600.tsv` (`Decisión 2B+`, Willett 1991).
pub fn ensure_stp_ot_lexicon_600_tsv(
    workspace_root: &std::path::Path,
) -> Result<Vec<StpOtLexicon600Row>, String> {
    let dir = workspace_root.join("obras/biblia/indices");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let rows = build_stp_ot_lexicon_600_rows();
    let mut tsv = String::with_capacity(rows.len() * 140 + 128);
    tsv.push_str("rank\ttier_category\tstrong_id\tes_gloss\ten_gloss\tstp_vso_classifier_phrase\twillett_1991_head_initial_rule\n");
    for r in &rows {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.rank,
            r.tier_category,
            r.strong_id,
            r.es_gloss,
            r.en_gloss,
            r.stp_vso_classifier_phrase,
            r.willett_1991_head_initial_rule
        ));
    }
    let out_path = dir.join("stp_ot_lexicon_600.tsv");
    let should_write = match std::fs::read_to_string(&out_path) {
        Ok(existing) => existing != tsv,
        Err(_) => true,
    };
    if should_write {
        let tmp_path = out_path.with_extension("tsv.tmp");
        std::fs::write(&tmp_path, tsv.as_bytes()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp_path, &out_path).map_err(|e| e.to_string())?;
    }
    Ok(rows)
}
