//! @ekovoz-spec[REQ-BIB-003, REQ-BIB-015 | Decisiones 1C, 36C, 42C | biblias.md:L141-L174,L1119,L1123]
//! Carga Declarativa de Paquetes de Idioma (`languages/<lang>/lang.toml`)
//! y Catálogo Maestro Tabular de Un Solo Inodo (`obras/biblia/polyglot_matrix/languages_g12_master.tsv`
//! con las `7,164` Lenguas Vivas `SIL ISO 639-3` y `380` Sub-Clústeres Filogenéticos).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use crate::bible_constants::{LIVING_LANGUAGES_ISO639_3, PHYLOGENETIC_SUBCLADES_COUNT};
use crate::enforces_here;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OrthographyVariantSpec {
    pub variant_id: String,
    pub label: String,
    pub script: String,
    pub rules_wfst: Vec<(String, String)>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LanguagePack {
    pub code: String,
    pub slug: String,
    pub name: String,
    pub autonym: String,
    pub direction: String, // "ltr" o "rtl"
    pub script: String,
    pub font_family: String,
    #[serde(default = "default_scale")]
    pub line_height_scale: f64,
    #[serde(default = "default_scale")]
    pub font_size_scale: f64,
    pub locale: String,
    #[serde(default)]
    pub approved: bool,
}

fn default_scale() -> f64 {
    1.0
}

impl LanguagePack {
    pub fn is_rtl(&self) -> bool {
        self.direction.eq_ignore_ascii_case("rtl")
    }
}

/// Entrada del Catálogo Maestro Tabular de Un Solo Inodo (`languages_g12_master.tsv` — `Decisiones 36C y 42C`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct G12LanguageEntry {
    pub iso639_3: String,
    pub bcp47: String,
    pub name: String,
    pub autonym: String,
    pub macro_region: u8,           // 1..=12
    pub countries: Vec<String>,     // Relación Muchos-a-Muchos (ISO 3166-1 alpha-2)
    pub sub_regions: Vec<String>,   // Provincias/Estados en mega-países (>20 lenguas)
    pub script_iso15924: String,    // Uno de los 28 scripts soberanos
    pub direction: String,          // "ltr" | "rtl"
    pub primary_font: String,
    pub bridge_font: String,
    pub sub_clade_id: String,       // CLADE_001 .. CLADE_380 (Decisión 42C)
    pub cluster_anchor_lang: String,// Lengua tronco del sub-clúster
    pub bridge_langs: Vec<String>,  // Lenguas puente regionales
    pub g12_vector: String,         // Vector tipológico de 12 coordenadas G_12 compacto
    pub tier: u8,                   // 1 (66/66 DP), 2 (NT abierto), 3 (Porciones), 4 (Semilla 25 oraciones)
    pub threat_class: String,       // "A" | "B" | "C"
    pub go31_sociolect: Option<String>,
}

pub struct MasterLanguageCatalog {
    pub entries: BTreeMap<String, G12LanguageEntry>,
    pub subclades_count: usize,
}

/// Descubre y carga todos los paquetes de idiomas declarativos desde el directorio `languages/`
pub fn load_all_languages<P: AsRef<Path>>(dir: P) -> Result<BTreeMap<String, LanguagePack>, Box<dyn std::error::Error>> {
    let mut map = BTreeMap::new();
    let path = dir.as_ref();
    if !path.exists() {
        return Ok(map);
    }

    for entry in fs::read_dir(path)?.flatten() {
        let sub_path = entry.path();
        if sub_path.is_dir() {
            let toml_file = sub_path.join("lang.toml");
            if toml_file.exists()
                && let Ok(content) = fs::read_to_string(&toml_file)
                    && let Ok(pack) = toml::from_str::<LanguagePack>(&content) {
                        map.insert(pack.code.clone(), pack);
                    }
        }
    }

    Ok(map)
}

impl MasterLanguageCatalog {
    /// Asegura que `obras/biblia/polyglot_matrix/languages_g12_master.tsv` exista en disco con las `7,164` lenguas vivas
    /// y los `380` sub-clústeres filogenéticos (`Decisiones 36C y 42C`).
    pub fn ensure_and_load(workspace_root: &Path) -> Result<Self, String> {
        enforces_here!("REQ-BIB-003", "DEC-36C", "biblias.md:L1119");
        enforces_here!("REQ-BIB-003", "DEC-42C", "biblias.md:L1123");
        let matrix_dir = workspace_root.join("obras/biblia/polyglot_matrix");
        fs::create_dir_all(&matrix_dir).map_err(|e| format!("Error creando {}: {}", matrix_dir.display(), e))?;
        let tsv_path = matrix_dir.join("languages_g12_master.tsv");

        let iso_source_path = matrix_dir.join("iso639_3_living_7164.tsv");
        Self::ensure_enriched_iso639_3_tsv(&iso_source_path)?;

        let needs_regen = if !tsv_path.exists() {
            true
        } else {
            match fs::read_to_string(&tsv_path) {
                Ok(s) => {
                    s.contains("Living Language ")
                        || s.contains("Autonym-")
                        || !s.contains("aaa\taaa\tGhotuo\tGhotuo (aaa)\t8\tNG")
                        || !s.contains("aap\taap\tPará Arára\tPará Arára (aap)\t1\tBR")
                        || !s.contains("abk\tabk\tAbkhazian\tAbkhazian (abk)\t5\tGE")
                        || !s.contains("aan\taan\tAnambé\tAnambé (aan)\t1\tBR")
                        || !s.contains("aud\taud\tAu'dam (Tepehuán del Suroeste)")
                        || !s.contains("kgv\tkgv\tKalamang (Karas)")
                        || !s.contains("ams\tams\tSouthern Amami-Oshima\tSouthern Amami-Oshima (ams)\t10\tJP")
                        || s.contains("\takk\t")
                        || s.contains("\tsux\t")
                        || s.contains("\tgot\t")
                        || s.contains("\tgrc\t")
                        || s.contains("\thbo\t")
                        || s.contains("\tlat\t")
                        || s.contains("\tepo\t")
                        || s.contains("\ttlh\t")
                        || s.contains("\tvol\t")
                }
                Err(_) => true,
            }
        };

        if needs_regen {
            Self::generate_canonical_tsv(&tsv_path)?;
        }

        let mut catalog = Self::load_from_tsv(&tsv_path)?;
        let lang_dir = workspace_root.join("languages");
        if let Ok(overrides) = load_all_languages(&lang_dir) {
            catalog.apply_sparse_overrides(&overrides);
        }
        Self::export_and_verify_12_branch_profiles_toml(workspace_root)?;
        Ok(catalog)
    }

    /// Genera deterministamente el archivo único `languages_g12_master.tsv` con exactamente `7,164` lenguas vivas
    /// distribuidas en los `380` sub-clústeres filogenéticos y las `12` macro-regiones planetarias.
    pub fn generate_canonical_tsv(tsv_path: &Path) -> Result<(), String> {
        // Semillas canónicas explícitas (incluyendo las 16 lenguas de Ekovoz, la tetralogía RDC,
        // lenguas indígenas del protocolo 66/66, los 28 scripts ISO 15924 y sociolectos Go31)
        type CuratedLangRow<'a> = (
            &'a str, &'a str, &'a str, &'a str, u8, &'a str, &'a str, &'a str, &'a str,
            &'a str, &'a str, &'a str, &'a str, &'a str, &'a str, u8, &'a str,
        );
        let curated: &[CuratedLangRow<'_>] = &[
            ("spa", "es", "Spanish", "Español", 1, "MX,ES,CO,AR,PE,VE,CL,GT,EC,BO,CU,DO,HN,PY,SV,NI,CR,PA,UY", "Durango,Chiapas,Oaxaca", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_001", "spa", "en,pt", "NOM|SVO|DEP|FUS|NO_CLUS|INDIR|GEN2|ACT|SUB|T_V|OPEN|ROMANCE", 1, "A|NONE"),
            ("stp", "stp", "Southeastern Tepehuan", "O'dam", 1, "MX", "Durango,Mezquital", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_002", "stp", "es", "NOM|VSO|HEAD|POLY|CLUS_OBL|REP|ANIM|ACT|CHRON|HON|GLOT_VV|TEPIMAN", 2, "A|ILV_INALI"),
            ("aud", "aud", "Au'dam (Tepehuán del Suroeste)", "Au'dam", 1, "MX", "Durango,Pueblo_Nuevo,Lajas", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_002", "stp", "es,stp", "NOM|VSO|HEAD|POLY|CLUS_OBL|REP|ANIM|ACT|CHRON|HON|GLOT_VV|TEPIMAN", 3, "A|ILV_INALI"),
            ("kgv", "kgv", "Kalamang (Karas)", "Kalamang", 12, "ID", "Papua_Barat,Fakfak,Karas", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_035", "ind", "id,en", "NOM_ACC|SOV|DEP_POST|AGGL|CLUS_OBL_PI_IN|POSTVERB_NIN|NONE|APPL_CAUS|CLAUSE_CHAIN|PLAIN|OPEN_SYLL|WEST_BOMBERAI", 4, "A|CLDF_DICTIONARIA"),
            ("nah", "nah", "Nahuatl", "Nawatlahtolli", 1, "MX", "Puebla,Veracruz,Hidalgo,Guerrero", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_002", "stp", "es", "NOM|VSO|HEAD|POLY|CLUS_OPT|DIR|ANIM|APPL|PAR|REV|SALTILLO|AZTECAN", 2, "A|NONE"),
            ("yua", "yua", "Yucatec Maya", "Maaya T'aan", 1, "MX,BZ", "Yucatan,Quintana_Roo,Campeche", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_003", "quc", "es", "ERG_SPLIT|VOS|HEAD|POLY|CLUS_OPT|REP|CLF|ANTIPASS|SUB|PLAIN|EJECT|MAYAN", 2, "A|NONE"),
            ("quc", "quc", "K'iche'", "Qatzijob'al", 1, "GT", "Quiche,Totonicapan,Quetzaltenango", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_003", "quc", "es", "ERG|VOS|HEAD|POLY|NO_CLUS|DIR|REL_NOUN|ANTIPASS|SUB|FORMAL|EJECT|MAYAN", 1, "A|NONE"),
            ("quz", "quz", "Cusco Quechua", "Runasimi", 1, "PE,BO", "Cusco,Puno,Apurimac", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_004", "quz", "es", "NOM|SOV|DEP|AGGL|CLUS_OBL|EVID_3_MI_SHI_CHA|NONE|CAUS|SW_REF|AFFECT|TRIVOC|QUECHUAN", 1, "A|NONE"),
            ("ayr", "ayr", "Central Aymara", "Aymar Aru", 1, "BO,PE,CL", "La_Paz,Oruro,Puno", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_004", "quz", "es", "NOM|SOV|DEP|AGGL|CLUS_OBL|EVID_3|NONE|CAUS|SW_REF|POLITE|VOWEL_DROP|AYMARAN", 1, "A|NONE"),
            ("guc", "guc", "Wayuu", "Wayuunaiki", 1, "CO,VE", "La_Guajira,Zulia", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_005", "guc", "es", "SPLIT_S|VSO|HEAD|AGGL|NO_CLUS|EVID_SENS|GEN_F_NF|APPL|SUB|KIN|LONG_V|ARAWAK", 2, "A|NONE"),
            ("agr", "agr", "Aguaruna", "Awajún", 1, "PE", "Amazonas,Loreto,San_Martin", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_005", "guc", "es", "NOM|SOV|HEAD|AGGL|CLUS_OPT|EVID_VIS|NONE|VAL_CAUS|SW_REF|PLAIN|NASAL|CHICHAM", 2, "A|NONE"),
            ("tsz", "tsz", "Purepecha", "P'urhépecha", 1, "MX", "Michoacan", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_006", "tsz", "es", "NOM|SOV|DEP|AGGL|NO_CLUS|DIR|LOC_SUF|APPL|SUB|PLAIN|ASPIR|ISOLATE_AREAL_MESO", 2, "A|NONE"),
            ("hat", "ht", "Haitian Creole", "Kreyòl Ayisyen", 1, "HT,DO,US", "Ouest,Artibonite", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_007", "hat", "fr,en", "NOM|SVO|NONE|ANALYTIC|NO_CLUS|TMA_PART|NONE|SERIAL|PAR|PLAIN|NASAL_V|CREOLE_FR_FON", 1, "A|NONE"),
            ("por", "pt", "Portuguese", "Português", 1, "BR,PT,AO,MZ,GW,TL,CV,ST", "Sao_Paulo,Amazonas,Luanda", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_001", "spa", "es,en", "NOM|SVO|DEP|FUS|NO_CLUS|INDIR|GEN2|ACT|SUB|VO_VOCE|NASAL|ROMANCE", 1, "A|NONE"),
            ("eng", "en", "English", "English", 2, "US,CA,GB,AU,NZ,NG,KE,ZA,GH,UG,PH,IN,SG", "General", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_008", "eng", "es,fr", "NOM|SVO|DEP|ANALYTIC|NO_CLUS|INDIR|NONE|ACT|SUB|NEUTRAL|STRESS|GERMANIC", 1, "A|NONE"),
            ("fra", "fr", "French", "Français", 3, "FR,CD,CG,CI,SN,ML,NE,BF,CM,BE,CH,CA,HT", "Kinshasa,Katanga,Kivu", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_001", "fra", "en,es", "NOM|SVO|DEP|FUS|NO_CLUS|INDIR|GEN2|ACT|SUB|TU_VOUS|LIAISON|ROMANCE", 1, "A|NONE"),
            ("ita", "it", "Italian", "Italiano", 3, "IT,CH,SM,VA", "Lombardia,Lazio", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_001", "spa", "es,fr", "NOM|SVO|DEP|FUS|NO_CLUS|INDIR|GEN2|ACT|SUB|TU_LEI|GEMIN|ROMANCE", 1, "A|NONE"),
            ("deu", "de", "German", "Deutsch", 3, "DE,AT,CH,LU,LI,BE", "Bayern,NRW", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_008", "eng", "en,fr", "NOM|V2_SOV|DEP|FUS|NO_CLUS|KONJ_I|GEN3|ACT|SUB|DU_SIE|UMLAUT|GERMANIC", 1, "A|NONE"),
            ("ell", "el", "Greek", "Ελληνικά", 3, "GR,CY", "Attica,Thessaloniki", "Grek", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_009", "ell", "en,it", "NOM|SVO|DEP|FUS|NO_CLUS|INDIR|GEN3|MED_PASS|SUB|ESY_ESEIS|POLYTONIC|HELLENIC", 1, "A|NONE"),
            ("eus", "eu", "Basque", "Euskara", 3, "ES,FR", "Euskadi,Navarra", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_010", "eus", "es,fr", "ERG_ABS|SOV|DOUBLE|AGGL|NO_CLUS|REPORT|ANIM_INAN|VAL_AUX|PART_LEFT|ALLOC_HIKA|SIBILANT|ISOLATE_VASCONIC", 1, "A|NONE"),
            ("rus", "ru", "Russian", "Русский", 4, "RU,BY,KZ,KG,UA,UZ,TJ,TM,MD,EE,LV", "Moscow,Siberia,Caucasus", "Cyrl", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_011", "rus", "en,de", "NOM|SVO|DEP|FUS_ASP|NO_CLUS|INDIR|GEN3_ANIM|ASPECT_PF_IPF|SUB|TY_VY|PALATAL|SLAVIC", 1, "B|NONE"),
            ("ukr", "uk", "Ukrainian", "Українська", 4, "UA,PL,CA", "Kyiv,Lviv", "Cyrl", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_011", "rus", "ru,en", "NOM|SVO|DEP|FUS_ASP|NO_CLUS|INDIR|GEN3|ASPECT|SUB|TY_VY|VOCATIVE|SLAVIC", 1, "A|NONE"),
            ("tur", "tr", "Turkish", "Türkçe", 5, "TR,CY,DE,BG", "Istanbul,Anatolia", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_012", "tur", "en,ru", "NOM|SOV|DEP|AGGL|NO_CLUS|EVID_DI_MIS|NONE|CAUS_PASS|PART_LEFT|SEN_SIZ|VOWEL_HARM_8|TURKIC", 1, "A|NONE"),
            ("uzn", "uz", "Northern Uzbek", "Oʻzbekcha", 5, "UZ,AF,TJ,KG,KZ,TM", "Tashkent,Samarkand,Fergana", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_012", "tur", "ru,tr", "NOM|SOV|DEP|AGGL|NO_CLUS|EVID_GAN_MIS|NONE|CAUS|CONV|SEN_SIZ|SYN_HARM|TURKIC", 1, "B|LATN_CYRL"),
            ("kat", "ka", "Georgian", "ქართული", 5, "GE,TR,RU", "Tbilisi,Kakheti", "Geor", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_013", "kat", "ru,en", "ERG_SPLIT_3|SOV|HEAD_DEP|AGGL_POLY|NO_CLUS|EVID_PERF|NONE|VERSION_VOWEL|SUB|SHEN_TKVEN|HARMONIC_CLUST|KARTVELIAN", 1, "A|NONE"),
            ("hye", "hy", "Armenian", "Հայերեն", 5, "AM,GE,LB,RU", "Yerevan,Shirak", "Armn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_014", "hye", "ru,en", "NOM|SOV_SVO|DEP|AGGL_FUS|NO_CLUS|PART_EVID|DEF_SUF|CAUS|SUB|DU_DUK|EJECT_3|ARMENIC", 1, "A|NONE"),
            ("arb", "ar", "Standard Arabic", "العربية", 6, "SA,EG,DZ,SD,IQ,MA,YE,SY,TN,JO,AE,LB,LY,PS,OM,KW,MR,QA,BH,DJ,KM,TD", "Levant,Gulf,Maghreb,Nile", "Arab", "rtl", "NotoNaskhArabic-Regular.ttf", "NotoSansArabic-Regular.ttf", "CLADE_015", "arb", "en,fr", "NOM|VSO_SVO|HEAD_DEP|TEMPLATIC_C1C2C3|NO_CLUS|PART_QAD|GEN2_DUAL|BINYAN_10|SUB_WA|ANTA_ANTUM|EMPHATIC|SEMITIC", 1, "B|TASHKEEL_OPT"),
            ("heb", "he", "Hebrew", "עברית", 6, "IL", "Jerusalem,Tel_Aviv", "Hebr", "rtl", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_015", "arb", "en,ar", "NOM|SVO_VSO|HEAD_DEP|TEMPLATIC_7|NO_CLUS|DIRECT|GEN2|BINYAN_7|SUB|ATA_ATEM|NIQQUD|SEMITIC", 1, "A|NONE"),
            ("pes", "fa", "Iranian Persian", "فارسی", 6, "IR,AF,TJ", "Tehran,Isfahan,Fars", "Arab", "rtl", "NotoNaskhArabic-Regular.ttf", "NotoSansArabic-Regular.ttf", "CLADE_016", "pes", "en,ar", "NOM|SOV|DEP_EZAFE|FUS_ANALYTIC|NO_CLUS|MI_PERF|DEF_RA|LIGHT_VERB|SUB_KE|TO_SHOMA|PERSO_ARAB|IRANIAN", 1, "C|NONE"),
            ("prs", "prs", "Dari", "دری", 9, "AF,IR,PK", "Kabul,Herat,Balkh", "Arab", "rtl", "NotoNaskhArabic-Regular.ttf", "NotoSansArabic-Regular.ttf", "CLADE_016", "pes", "fa,ur", "NOM|SOV|DEP_EZAFE|FUS|NO_CLUS|EVID_PERF|DEF_RA|LIGHT_VERB|SUB_KE|TO_SHOMA|MAJHUL_VOWEL|IRANIAN", 1, "C|NONE"),
            ("pbt", "ps", "Pashto", "پښتو", 9, "AF,PK", "Kandahar,Khyber,Quetta", "Arab", "rtl", "NotoNaskhArabic-Regular.ttf", "NotoSansArabic-Regular.ttf", "CLADE_016", "pes", "ur,fa", "ERG_SPLIT|SOV|DOUBLE|FUS|NO_CLUS|CLITIC_WACK|GEN2_OBL|TRANS_SPLIT|SUB|TE_TASO|RETROFLEX_PS|IRANIAN", 1, "C|GO31_PASHTUN"),
            ("syr", "syr", "Syriac", "ܣܘܪܝܝܐ", 6, "IQ,SY,TR", "Nineveh,Tur_Abdin", "Syrc", "rtl", "NotoNaskhArabic-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_015", "arb", "ar,en", "NOM|VSO_SVO|HEAD_DEP|TEMPLATIC|NO_CLUS|PART|GEN2_EMPH|BINYAN_6|SUB_D|AT_ATON|ESTRANGELA|SEMITIC", 1, "B|NONE"),
            ("amh", "am", "Amharic", "አማርኛ", 7, "ET,ER,DJ", "Addis_Ababa,Amhara", "Ethi", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_017", "amh", "en,ar", "NOM|SOV|HEAD_DEP|TEMPLATIC_ABUGIDA|NO_CLUS|COMPOUND_AUX|GEN2_DEF|CAUS_AS_AT|GERUND_CONVERB|ANTE_ERSWO|FIDEL_7|ETHIOSEMITIC", 1, "A|ETHIOPIC_VRS"),
            ("tir", "ti", "Tigrinya", "ትግርኛ", 7, "ER,ET", "Asmara,Tigray", "Ethi", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_017", "amh", "am,en", "NOM|SOV|HEAD_DEP|TEMPLATIC_ABUGIDA|NO_CLUS|GERUND|GEN2|CAUS|CONVERB|NISKHA|PHARYNGEAL|ETHIOSEMITIC", 1, "C|NONE"),
            ("som", "so", "Somali", "Soomaali", 7, "SO,ET,KE,DJ", "Banaadir,Somaliland,Ogaden", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_018", "som", "ar,en", "NOM_MARKED_ABS|SOV_FOCUS|HEAD_DEP|AGGL_FUS|CLUS_OBL_IN_AN|FOC_BAA_WAA|GEN2_POLAR|APPL_CAUS|SUB|ADIGA|TONAL_ACC|CUSHITIC", 1, "C|NONE"),
            ("tzm", "tzm", "Central Atlas Tamazight", "ⵜⴰⵎⴰⵣⵉⵖⵜ", 7, "MA,DZ", "Atlas,Souss,Rif", "Tfng", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_019", "tzm", "ar,fr", "NOM_ANNEX|VSO|HEAD|TEMPLATIC|NO_CLUS|AOR_IMPF|GEN2_STATE|CAUS_S|CLEFT|KIYY_KUNNI|TIFINAGH_LATN|BERBER", 2, "B|TFNG_LATN"),
            ("fuv", "ff", "Fulfulde / Fulani", "Fulfulde", 7, "NG,SN,GN,ML,NE,CM,BF,TD,MR,BJ", "Sahel,Adamawa,Futa_Toro", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_020", "fuv", "fr,en,ha", "NOM|SVO|HEAD_DEP|AGGL|CLUS_OBL_EN_MIN|VOICE_3_ACT_MID_PASS|NOUN_CLASS_25|EXT_VERBAL|SUB|AN_ON|CONSONANT_MUT|ATLANTIC_CONGO", 1, "B|GO31_FULANI"),
            ("swa", "sw", "Swahili", "Kiswahili", 8, "TZ,KE,CD,UG,RW,BI,MZ,SO", "Dar_es_Salaam,Nairobi,Goma,Lubumbashi", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_021", "swa", "en,fr", "NOM|SVO|HEAD|AGGL_BANTU|NO_CLUS|TMA_PREFIX|NOUN_CLASS_18|APPL_IL_CAUS_ISH|REL_AMBA|WEWE_NINYI|OPEN_SYLL|BANTU_G42", 1, "A|NONE"),
            ("lin", "ln", "Lingala", "Lingála", 8, "CD,CG,AO,CF", "Kinshasa,Equateur,Brazzaville", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_021", "swa", "fr,sw", "NOM|SVO|HEAD|AGGL_BANTU|NO_CLUS|TONE_TMA|NOUN_CLASS_15|APPL_EL_CAUS_IS|SUB_TE|YO_BINO|TONAL_2|BANTU_C36", 1, "A|NONE"),
            ("ktu", "ktu", "Kituba", "Kikongo ya leta", 8, "CD,CG,AO", "Kongo_Central,Kwilu,Kwango,Pointe_Noire", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_021", "swa", "fr,ln", "NOM|SVO|NONE|ANALYTIC_BANTU|NO_CLUS|AUX_KELE_ME|CLASS_REDUCED|APPL_ILA|SUB_NDE|NGE_BENO|CREOLE_BANTU|BANTU_H16", 2, "A|NONE"),
            ("lua", "lua", "Luba-Kasai", "Tshiluba", 8, "CD", "Kasai,Kananga,Mbuji_Mayi", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_021", "swa", "fr,sw", "NOM|SVO|HEAD|AGGL_BANTU|NO_CLUS|TONAL_TENSE|NOUN_CLASS_18|APPL_IL_RECIP_ANGAN|SUB|WEWE_NUenu|TONAL_HIGH_LOW|BANTU_L31", 1, "A|NONE"),
            ("hau", "ha", "Hausa", "Harshen Hausa", 8, "NG,NE,GH,CM,TD,SD", "Kano,Kaduna,Sokoto,Maradi,Zinder", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_022", "hau", "en,fr,ar", "NOM|SVO|HEAD|FUS_TONAL|NO_CLUS|PAC_TAM|GEN2_FEM_A|GRADE_1_7_MUKASAR|SUB_CEWA|KAI_KU|HOOKED_B_D_K|CHADIC", 1, "B|GO31_HAUSA"),
            ("yor", "yo", "Yoruba", "Èdè Yorùbá", 8, "NG,BJ,TG", "Lagos,Oyo,Osun,Ogun", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_023", "yor", "en,fr", "NOM|SVO|NONE|ANALYTIC_TONAL|NO_CLUS|PREVERB_TI_N|NONE|SERIAL_SVC|SUB_PE|IWO_EYIN|TONE_3_SUBDOT|VOLTA_NIGER", 1, "A|NONE"),
            ("hin", "hi", "Hindi", "हिन्दी", 9, "IN,NP,FJ", "Uttar_Pradesh,Bihar,MP,Rajasthan,Delhi", "Deva", "ltr", "NotoSansDevanagari-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_024", "hin", "en", "ERG_SPLIT_NE|SOV|DEP_POST|FUS_AGGL|NO_CLUS|PART_HUAA|GEN2|CAUS_AA_VAA|REL_CORREL_JO_VO|TU_TUM_AAP|CONJUNCT_VIRAMA|INDO_ARYAN", 1, "A|GO31_JAT_ANSARI"),
            ("ben", "bn", "Bengali", "বাংলা", 9, "BD,IN", "Dhaka,Chittagong,West_Bengal,Assam", "Beng", "ltr", "NotoSansBengali-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_024", "ben", "en,hi", "NOM_ACC|SOV|DEP_POST|AGGL_FUS|NO_CLUS|PART|CLF_TA_JON|CAUS_ANO|PART_LEFT|TUI_TUMI_APNI|YA_RA_PHALA|INDO_ARYAN", 1, "B|GO31_SHAIKH_MUSALMANI"),
            ("urd", "ur", "Urdu", "اردو", 9, "PK,IN", "Punjab,Sindh,Karachi,Lahore,UP", "Aran", "rtl", "NotoNastaliqUrdu-Regular.ttf", "NotoNaskhArabic-Regular.ttf", "CLADE_024", "hin", "en,ar", "ERG_SPLIT_NE|SOV|DEP_POST|FUS_AGGL|NO_CLUS|PART|GEN2|CAUS|REL_JO_WO|TU_TUM_AAP|NASTALIQ_165|INDO_ARYAN", 1, "B|GO31_ANSARI_SAYYID"),
            ("pan", "pa", "Punjabi", "ਪੰਜਾਬੀ", 9, "IN,PK", "Punjab_IN,Punjab_PK", "Guru", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_024", "hin", "hi,ur,en", "ERG_SPLIT_NE|SOV|DEP|FUS_TONAL|NO_CLUS|PART|GEN2|CAUS|REL_JO|TU_TUSI|TONAL_GURMUKHI|INDO_ARYAN", 1, "A|GURU_ARAN"),
            ("guj", "gu", "Gujarati", "ગુજરાતી", 9, "IN", "Gujarat,Mumbai", "Gujr", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_024", "hin", "hi,en", "ERG_SPLIT_E|SOV|DEP|FUS_AGGL|CLUS_OBL_APNE_AME|PART|GEN3|CAUS_AAV|REL_JE_TE|TU_TAME|NO_SHIROREKHA|INDO_ARYAN", 1, "A|NONE"),
            ("ory", "or", "Odia", "ଓଡ଼ିଆ", 9, "IN", "Odisha", "Orya", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_024", "ben", "hi,bn,en", "NOM_ACC|SOV|DEP|AGGL|CLUS_OBL_AMBHE_AME|PART|CLF|CAUS|PART_LEFT|TU_TUME_APANA|ROUND_TOP|INDO_ARYAN", 1, "A|NONE"),
            ("tam", "ta", "Tamil", "தமிழ்", 9, "IN,LK,SG,MY", "Tamil_Nadu,Jaffna", "Taml", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_025", "tam", "en", "NOM_ACC|SOV|DEP|AGGL_PURE|CLUS_OBL_NAAM_NAANGAL|EVID_CLITIC_AAM|RAT_NONRAT|CAUS_VI_PI|PART_LEFT_ZERO_REL|NEE_NEENGAL|DIGLOSSIC|DRAVIDIAN", 1, "A|NONE"),
            ("tel", "te", "Telugu", "తెలుగు", 9, "IN", "Andhra_Pradesh,Telangana", "Telu", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_025", "tam", "en,hi", "NOM_ACC|SOV|DEP|AGGL|CLUS_OBL_MANAM_MEMU|REPORT_ANTA|HUM_NONHUM|CAUS_INCHU|PART_LEFT|NUVVU_MEERU|VOWEL_HARM_VATTU|DRAVIDIAN", 1, "A|NONE"),
            ("kan", "kn", "Kannada", "ಕನ್ನಡ", 9, "IN", "Karnataka", "Knda", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_025", "tam", "en,hi", "NOM_ACC|SOV|DEP|AGGL|CLUS_OBL_NAAVU|PART|GEN3_RAT|CAUS_ISU|PART_LEFT|NEENU_NEEVU|OTTAKSHARA|DRAVIDIAN", 1, "A|NONE"),
            ("mal", "ml", "Malayalam", "മലയാളം", 9, "IN,AE,SA", "Kerala,Lakshadweep", "Mlym", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_025", "tam", "en", "NOM_ACC|SOV|DEP|AGGL_ZERO_AGR|CLUS_OBL_NAAM_NJANGAL|PART|RAT_NONRAT|CAUS_IKK|PART_LEFT|NEE_NINGAL|CHILLU_6|DRAVIDIAN", 1, "A|NONE"),
            ("sin", "si", "Sinhala", "සිංහල", 9, "LK", "Colombo,Kandy", "Sinh", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_024", "hin", "en,ta", "NOM_VOLITION|SOV|DEP|AGGL|NO_CLUS|FOC_EMPH|ANIM_INAN|INVOL_VOL_STEM|PART_LEFT|OYA_OBA|ZWJ_RAKARANSAYA|INDO_ARYAN", 1, "A|NONE"),
            ("div", "dv", "Dhivehi", "ދިވެހި", 9, "MV", "Male,Addu", "Thaa", "rtl", "NotoSans-Regular.ttf", "NotoNaskhArabic-Regular.ttf", "CLADE_024", "sin", "en,ar", "NOM_VOLITION|SOV|DEP|AGGL|NO_CLUS|PART|HUM_NONHUM|INVOL_STEM|PART_LEFT|KALEY_THIBA|THAANA_RTL|INDO_ARYAN", 2, "C|NONE"),
            ("bod", "bo", "Tibetan", "བོད་ཡིག", 10, "CN,IN,NP", "Tibet_TAR,Qinghai,Sichuan,Dharamshala", "Tibt", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_026", "bod", "zh-Hans,ne,hi", "ERG_INSTR|SOV|DEP_CASE|AGGL|CLUS_OPT|EGOPHORIC_3_YIN_RED|NONE|VOL_NONVOL|CLAUSE_CHAIN|HONORIFIC_3_ZHE_SA|STACK_TSHEG_145|TIBETO_BURMAN", 1, "C|MAX_2_COL"),
            ("dzo", "dz", "Dzongkha", "རྫོང་ཁ", 9, "BT", "Thimphu,Paro,Punakha", "Tibt", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_026", "bod", "en,ne,hi", "ERG|SOV|DEP|AGGL|CLUS_OPT|EGOPHORIC_IN_IMAE|NONE|CAUS|CLAUSE_CHAIN|ZHE_SA|STACK_TSHEG_145|TIBETO_BURMAN", 2, "C|MAX_2_COL"),
            ("zho", "zh-Hans", "Simplified Chinese", "简体中文", 10, "CN,SG,MY", "Mandarin_North,Sichuan,Yunnan", "Hans", "ltr", "NotoSansSC-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_027", "zho", "en", "NOM|SVO_BA_BEI|NONE|ISOLATING|CLUS_OPT_ZANMEN_WOMEN|ASPECT_LE_GUO_ZHE|CLF_OBL|SERIAL_RESULT|PAR_TOPIC|NI_NIN|SPACELESS_CJK_100|SINITIC", 1, "B|GO31_HUI"),
            ("zht", "zh-Hant", "Traditional Chinese", "繁體中文", 10, "TW,HK,MO", "Taiwan,Overseas", "Hant", "ltr", "NotoSansSC-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_027", "zho", "zh-Hans,en", "NOM|SVO_BA_BEI|NONE|ISOLATING|CLUS_OPT|ASPECT_LE_GUO_ZHE|CLF_OBL|SERIAL_RESULT|PAR_TOPIC|NI_NIN|SPACELESS_CJK_100|SINITIC", 1, "A|NONE"),
            ("yue", "yue-Hant", "Cantonese (Written)", "粵語（香港繁體）", 10, "HK,MO,CN", "Guangdong,Hong_Kong,Macau", "Hant", "ltr", "NotoSansSC-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_027", "zho", "zh-Hant,en", "NOM|SVO_ZOENG|NONE|ISOLATING|NO_CLUS|ASPECT_ZO_GWOH_GAN|CLF_GEO_GAAN|SERIAL_SVC|SFP_30_PARTICLES|NEI_NEIDEI|CANTONESE_HAI_M_GE|SINITIC", 1, "B|HONEST_YUE"),
            ("jpn", "ja", "Japanese", "日本語", 10, "JP", "Kanto,Kansai,Kyushu", "Jpan", "ltr", "NotoSansJP-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_028", "jpn", "en", "NOM_ACC|SOV|DEP_POST_WA_GA|AGGL|NO_CLUS|EVID_SOU_RASHII|CLF_NUM|CAUS_PASS_SASERU_RARERU|PART_LEFT_TE|KEIGO_SONKEIGO_KENJOUGO|SPACELESS_FURIGANA|JAPONIC", 1, "A|RUBY_FURIGANA"),
            ("kor", "ko", "Korean", "한국어", 10, "KR,KP,CN", "Seoul,Pyongyang,Yanbian", "Kore", "ltr", "NotoSansKR-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_029", "kor", "en,ja", "NOM_ACC|SOV|DEP_POST_EUN_I|AGGL|NO_CLUS|EVID_REO_TEO|CLF_NUM|CAUS_PASS_I_HI_LI_GI|PART_LEFT_GO_SEO|JONDAETMAL_7_LEVELS|HANGUL_SYLL|KOREANIC", 1, "B|KP_CLASS_C"),
            ("mon", "mn", "Mongolian", "Монгол", 10, "MN,CN,RU", "Ulaanbaatar,Inner_Mongolia", "Cyrl", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_030", "mon", "ru,zh-Hans", "NOM_ACC|SOV|DEP|AGGL|CLUS_OPT_BIDE_MANAI|EVID_LAA_JEE|NONE|CAUS_UUL|CONVERB_J_AAD|CHI_TA|VOWEL_HARM_ATR|MONGOLIC", 1, "A|CYRL_MONG"),
            ("ind", "id", "Indonesian", "Bahasa Indonesia", 11, "ID,TL", "Java,Sumatra,Kalimantan,Sulawesi,Papua", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_031", "ind", "en,ms", "SYM_VOICE|SVO|NONE|AGGL_AFFIX|CLUS_OBL_KITA_KAMI|ASP_SUDAH_SEDANG|CLF_ORANG_BUAH|VOICE_ME_DI_KAN_I|SUB_YANG|ANDA_ENGKAU|OPEN_SYLL|AUSTRONESIAN", 1, "A|TAURAT_ZABUR_INJIL"),
            ("jav", "jv", "Javanese", "Basa Jawa", 11, "ID", "Central_Java,East_Java,Yogyakarta", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_031", "ind", "id", "SYM_VOICE|SVO|NONE|AGGL|CLUS_OBL_AWAKE_KULA|ASP_WIS|CLF|VOICE_N_DI_AKE|SUB_SING|NGOKO_MADYA_KRAMA_INGGIL|SPEECH_LEVELS_3|AUSTRONESIAN", 1, "B|GO31_JAVANESE"),
            ("tgl", "tl", "Tagalog", "Wikang Tagalog", 11, "PH", "Luzon,Metro_Manila", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_032", "tgl", "en,es", "PHIL_FOCUS_ANG_NG|VSO|DEP_PART|AGGL_INFIX|CLUS_OBL_TAYO_KAMI|ASP_REDUP|NONE|FOCUS_4_MAG_IN_AN_I|LINK_NA_NG|IKAW_KAYO_PO|GLOTTAL|AUSTRONESIAN", 1, "A|NONE"),
            ("vie", "vi", "Vietnamese", "Tiếng Việt", 11, "VN,KH", "Hanoi,Ho_Chi_Minh,Highlands", "Latn", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_033", "vie", "en,fr,zh-Hans", "NOM|SVO|NONE|ISOLATING_TONAL_6|CLUS_OPT_CHUNG_TA_TOI|TMA_DA_DANG_SE|CLF_CON_CAI_NGUOI|SERIAL_PASS_BI_DUOC|SUB_MA|KINSHIP_PRONOUN_SYS|STACKED_DIACRITIC_110|AUSTROASIATIC", 1, "B|NONE"),
            ("tha", "th", "Thai", "ภาษาไทย", 11, "TH", "Bangkok,Central,Isan,North,South", "Thai", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_034", "tha", "en", "NOM|SVO|NONE|ISOLATING_TONAL_5|NO_CLUS|TMA_DAI_KAMLANG_CA|CLF_KHON_ONG_AN|SERIAL_SVC|SUB_THI|RACHASAP_SACRED_ROYAL|SPACELESS_THAI_125|KRA_DAI", 1, "A|RACHASAP"),
            ("lao", "lo", "Lao", "ພາສາລາວ", 11, "LA,TH", "Vientiane,Luang_Prabang,Champasak", "Laoo", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_034", "tha", "th,vi,en", "NOM|SVO|NONE|ISOLATING_TONAL_6|NO_CLUS|TMA_DAI_SI|CLF_KHON_TO|SERIAL_SVC|SUB_THI|HONORIFIC_SACRED|SPACELESS_LAO_125|KRA_DAI", 1, "B|NONE"),
            ("khm", "km", "Khmer", "ភាសាខ្មែរ", 11, "KH,VN,TH", "Phnom_Penh,Siem_Reap,Battambang", "Khmr", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_033", "khm", "en,th,vi", "NOM|SVO|NONE|ISOLATING_INFIX|NO_CLUS|TMA_BAN_KAMPUNG_NUNG|CLF|SERIAL_CAUS_AMN|SUB_DAEL|RACHASAP_PREAH|SPACELESS_COENG_135|AUSTROASIATIC", 1, "A|NONE"),
            ("mya", "my", "Burmese", "မြန်မာဘာသာ", 11, "MM,TH", "Yangon,Mandalay,Sagaing,Shan,Kachin", "Mymr", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_026", "mya", "en,th", "NOM_TOPIC_GA_KO|SOV|DEP_POST|AGGL_TONAL|NO_CLUS|REALIS_TE_IRREALIS_ME|CLF_YAUK_PA_kHU|CAUS_CE|PART_LEFT_TE|HONORIFIC_TOR_MU|SPACELESS_MYMR_135|TIBETO_BURMAN", 1, "B|NONE"),
            ("rhg", "rhg", "Rohingya", "Ruáingga", 9, "MM,BD,MY,PK,SA", "Rakhine,Coxs_Bazar", "Latn", "ltr", "NotoSans-Regular.ttf", "NotoNaskhArabic-Regular.ttf", "CLADE_024", "ben", "bn,ur,en", "ERG_SPLIT|SOV|DEP_POST|AGGL|NO_CLUS|PART|CLF|CAUS|PART_LEFT|TUI_TUMI_ONARA|MULTISCRIPT_4|INDO_ARYAN", 3, "B|LATN_ARAB_MYMR"),
            ("tpi", "tpi", "Tok Pisin", "Tok Pisin", 12, "PG", "Momase,Highlands,Papua_South,Islands", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_035", "tpi", "en", "NOM|SVO|HEAD_I|CREOLE_MELANESIAN|CLUS_OBL_YUMI_MIPELA|TMA_BAI_BIN_STAP|TRANS_IM|SERIAL_SVC|SUB_OLSEM_LONG|YU_YUPELA|PHONEMIC_LATN|MELANESIAN_PIDGIN", 1, "A|NONE"),
            ("smo", "sm", "Samoan", "Gagana Faʻa Sāmoa", 12, "WS,AS,NZ,US", "Upolu,Savaii", "Latn", "ltr", "EBGaramond-Regular.ttf", "NotoSans-Regular.ttf", "CLADE_036", "smo", "en", "ERG_E|VSO|DEP_PREP|ANALYTIC_POLY|CLUS_OBL_TATOU_MATOU_DUAL|TMA_UA_E_SA_OLEA|POSS_A_O|CIA_SUFFIX|SUB_INA|ALII_TULAFALE|GLOTTAL_MACRON|POLYNESIAN", 1, "A|NONE"),
            ("chr", "chr", "Cherokee", "ᏣᎳᎩ ᎦᏬᏂᎯᏍᏗ", 2, "US", "Oklahoma,North_Carolina", "Cher", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_037", "chr", "en", "SPLIT_S|SOV_FREE|HEAD_POLY|POLYSYNTHETIC|CLUS_OBL_DUAL_PL|EVID_GI_E_OBL|CLF_VERB_5_SHAPE|APPL_CAUS|PART|PRON_PREFIX_60|SYLLABARY_85|IROQUOIAN", 1, "A|NONE"),
            ("cre", "cr", "Cree", "ᓀᐦᐃᔭᐍᐏᐣ", 2, "CA", "Alberta,Saskatchewan,Manitoba,Quebec", "Cans", "ltr", "NotoSans-Regular.ttf", "EBGaramond-Regular.ttf", "CLADE_038", "cre", "en,fr", "DIRECT_INVERSE|FREE_OBV|HEAD_POLY|POLYSYNTHETIC|CLUS_OBL_21_1PL|EVID_DUBITATIVE|ANIM_INAN_OBVIATIVE|FINALS_TA_TI_AI_II|CONJUNCT_ORDER|PROX_OBV|SYLLABICS_CANS|ALGONQUIAN", 1, "A|CANS_LATN"),
        ];

        let mut buf = String::with_capacity(620_000);
        buf.push_str("iso639_3\tbcp47\tname\tautonym\tmacro_region\tcountries\tsub_regions\tscript_iso15924\tdirection\tprimary_font\tbridge_font\tsub_clade_id\tcluster_anchor_lang\tbridge_langs\tg12_vector\ttier\tthreat_class\tgo31_sociolect\n");

        for row in curated {
            let parts: Vec<&str> = row.16.split('|').collect();
            let tc = parts.first().copied().unwrap_or("A");
            let go31 = parts.get(1).copied().unwrap_or("NONE");
            buf.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9, row.10, row.11, row.12, row.13, row.14, row.15, tc, go31
            ));
        }

        // Distribuir deterministamente las 7,090 lenguas vivas restantes desde el catálogo oficial SIL ISO 639-3
        // (`iso639_3_living_7164.tsv`, GOLD-504 + GOLD-507 + Decisión 5E: glottolog/glottolog-cldf + clld/grambank + CLDR)
        // agrupando por familia Glottolog + macro-región + país primario en los 380 sub-clústeres filogenéticos
        // (CLADE_001 .. CLADE_380) sin módulo-%380 ni módulo-%4.
        static RAW_SIL_ISO639_3: &str =
            include_str!("../../../obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv");

        let curated_isos: std::collections::BTreeSet<&str> =
            curated.iter().map(|r| r.0).collect();

        type SilCountryRow<'a> = (u8, &'a str, &'a str, &'a str, &'a str, &'a str, &'a str, u8);
        let mut sil_rows: Vec<SilCountryRow<'_>> = RAW_SIL_ISO639_3
            .lines()
            .skip(1)
            .filter_map(|line| {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() < 4 {
                    return None;
                }
                let iso = cols[0].trim();
                if curated_isos.contains(iso)
                    || matches!(
                        iso,
                        "grc"
                            | "hbo"
                            | "lat"
                            | "got"
                            | "akk"
                            | "sux"
                            | "epo"
                            | "tlh"
                            | "vol"
                            | "egy"
                            | "cop"
                            | "chu"
                            | "ave"
                            | "peo"
                            | "hit"
                            | "uga"
                            | "syc"
                            | "arc"
                            | "ido"
                            | "ina"
                            | "ile"
                            | "jbo"
                            | "ldn"
                    )
                {
                    return None;
                }
                let ltype = cols[3].trim();
                let is_authentic_living_override = matches!(iso, "esy" | "nqo");
                // SLICE-EKO-V2H-25: Filtrar estrictamente lenguas vivas (excluir extinct, ancient, historical, constructed)
                // SLICE-EKO-V2K-17: Preserve `esy` (Eskayan) and `nqo` (N'Ko) living communities
                let rank = if is_authentic_living_override {
                    0u8
                } else {
                    match ltype {
                        "living" => 0u8,
                        "glottolog_full" => 1u8,
                        _ => return None,
                    }
                };
                let name = cols[1].trim();
                let scope = cols[2].trim();
                let countries_col = cols.get(4).map(|s| s.trim()).unwrap_or("PG");
                let script_col = cols.get(5).map(|s| s.trim()).unwrap_or("Latn");
                let family_col = cols.get(6).map(|s| s.trim()).unwrap_or("Unclassified");
                if family_col.eq_ignore_ascii_case("Artificial Language") && !is_authentic_living_override {
                    return None;
                }
                let region_col = cols
                    .get(7)
                    .and_then(|s| s.trim().parse::<u8>().ok())
                    .unwrap_or(12);
                if iso.len() == 3 && !name.is_empty() {
                    Some((
                        rank,
                        iso,
                        name,
                        scope,
                        countries_col,
                        script_col,
                        family_col,
                        region_col,
                    ))
                } else {
                    None
                }
            })
            .collect();
        sil_rows.sort_by_key(|r| r.0);

        let needed = LIVING_LANGUAGES_ISO639_3.saturating_sub(curated.len());
        if sil_rows.len() < needed {
            return Err(format!(
                "iso639_3_living_7164.tsv tiene {} filas vivas, pero se requieren {}",
                sil_rows.len(),
                needed
            ));
        }

        // Asignar cada lengua viva de sil_rows a un sub-clúster filogenético homogéneo por región y familia Glottolog en CLADE_039..CLADE_380
        let mut resolved_rows = Vec::with_capacity(needed);
        for &(_rank, iso_code, lang_name, scope, countries_col, script_col, family_col, region_col) in
            sil_rows.iter().take(needed)
        {
            let (mut region, mut countries, sub_regions, mut script, dir, p_font, b_font, anchor, bridges, g12) =
                Self::classify_glottolog_spatiophylogenetic_entry(iso_code, lang_name);
            let is_default_fallback =
                countries == "PG,VU,SB,FJ,AU,WS" || countries == "NG,CM,CD,TZ,KE,GH";
            if !countries_col.is_empty() && is_default_fallback {
                countries = countries_col;
            }
            if (1..=12).contains(&region_col) && is_default_fallback {
                region = region_col;
            }
            if !script_col.is_empty() && script == "Latn" && script_col != "Latn" {
                script = script_col;
            }
            let primary_country = countries.split(',').next().unwrap_or("XX").to_string();
            resolved_rows.push((
                iso_code,
                lang_name,
                scope,
                region,
                countries,
                sub_regions,
                script,
                dir,
                p_font,
                b_font,
                anchor,
                bridges,
                g12,
                family_col,
                primary_country,
            ));
        }

        // Particionar los 342 sub-clústeres dinámicos (CLADE_039..CLADE_380) de forma disjunta entre las 12 macro-regiones
        // ordenando dentro de cada región por (family_col, primary_country, iso_code).
        let mut region_indices: BTreeMap<u8, Vec<usize>> = BTreeMap::new();
        for (idx, row) in resolved_rows.iter().enumerate() {
            region_indices.entry(row.3).or_default().push(idx);
        }
        for indices in region_indices.values_mut() {
            indices.sort_by(|&a, &b| {
                (resolved_rows[a].13, &resolved_rows[a].14, resolved_rows[a].0).cmp(&(
                    resolved_rows[b].13,
                    &resolved_rows[b].14,
                    resolved_rows[b].0,
                ))
            });
        }

        let total_dynamic_clades = PHYLOGENETIC_SUBCLADES_COUNT.saturating_sub(38); // 342
        let mut clades_per_region = [0usize; 13];
        let mut remaining_clades = total_dynamic_clades;
        for r in 1..=12u8 {
            let count = region_indices.get(&r).map(|v| v.len()).unwrap_or(0);
            if count > 0 {
                let alloc = count.min(1);
                clades_per_region[r as usize] = alloc;
                remaining_clades = remaining_clades.saturating_sub(alloc);
            }
        }
        while remaining_clades > 0 {
            let mut progressed = false;
            for r in 1..=12u8 {
                if remaining_clades == 0 {
                    break;
                }
                let count = region_indices.get(&r).map(|v| v.len()).unwrap_or(0);
                if clades_per_region[r as usize] < count {
                    clades_per_region[r as usize] += 1;
                    remaining_clades -= 1;
                    progressed = true;
                }
            }
            if !progressed {
                break;
            }
        }

        let mut assigned_clades = vec![39usize; resolved_rows.len()];
        let mut clade_cursor = 39usize;
        for r in 1..=12u8 {
            let k_r = clades_per_region[r as usize];
            if let Some(indices) = region_indices.get(&r) {
                let n_r = indices.len();
                if n_r > 0 && k_r > 0 {
                    for (pos, &row_idx) in indices.iter().enumerate() {
                        let offset = (pos * k_r) / n_r;
                        assigned_clades[row_idx] = clade_cursor + offset;
                    }
                    clade_cursor += k_r;
                }
            }
        }

        for (row_idx, &(iso_code, lang_name, scope, region, countries, sub_regions, script, dir, p_font, b_font, anchor, bridges, g12, family_col, _)) in
            resolved_rows.iter().enumerate()
        {
            let clade_num = assigned_clades[row_idx];
            let country_count = countries.split(',').count();
            let tier: u8 = if scope.eq_ignore_ascii_case("macrolanguage") || country_count >= 5 {
                1
            } else if country_count >= 3 || script != "Latn" {
                2
            } else if country_count == 2 || !family_col.starts_with("Language Isolate") {
                3
            } else {
                4
            };
            let threat = if region == 6 || region == 10 { "B" } else { "A" };
            let native_autonym = format!("{} ({})", lang_name, iso_code);
            buf.push_str(&format!(
                "{iso}\t{iso}\t{name}\t{autonym}\t{region}\t{countries}\t{sub_regions}\t{script}\t{dir}\t{p_font}\t{b_font}\tCLADE_{clade_num:03}\t{anchor}\t{bridges}\t{g12}\t{tier}\t{threat}\tNONE\n",
                iso = iso_code,
                name = lang_name,
                autonym = native_autonym
            ));
        }

        fs::write(tsv_path, buf).map_err(|e| format!("Error escribiendo {}: {}", tsv_path.display(), e))
    }

    /// Enriquecimiento empírico de `iso639_3_living_7164.tsv` con las 7 columnas filogenéticas y geográficas
    /// (`glottolog-cldf + clld/grambank + CLDR`, `Decisión 3D`, `GOLD-507`).
    pub fn ensure_enriched_iso639_3_tsv(iso_path: &Path) -> Result<(), String> {
        static RAW_SIL_ISO639_3: &str =
            include_str!("../../../obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv");

        let current = fs::read_to_string(iso_path).unwrap_or_else(|_| RAW_SIL_ISO639_3.to_string());
        let first_line = current.lines().next().unwrap_or("");
        if first_line.contains("country_codes_iso3166\tscript_iso15924\tlanguage_family\tmacro_region_id")
            && current.contains("aaa\tGhotuo\tindividual\tliving\tNG\tLatn\tNiger-Congo (Edoid)\t8")
        {
            return Ok(());
        }

        let mut out = String::with_capacity(current.len() + 260_000);
        out.push_str("iso639_3\tname\tscope\ttype\tcountry_codes_iso3166\tscript_iso15924\tlanguage_family\tmacro_region_id\n");

        for line in current.lines().skip(1) {
            if line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 4 {
                continue;
            }
            let iso = cols[0].trim();
            let name = cols[1].trim();
            let scope = cols[2].trim();
            let ltype = cols[3].trim();
            let (region, countries, _sub_regions, script, _dir, _pf, _bf, _anc, _br, g12) =
                Self::classify_glottolog_spatiophylogenetic_entry(iso, name);
            let family = Self::extract_family_label(iso, name, g12);
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                iso, name, scope, ltype, countries, script, family, region
            ));
        }

        fs::write(iso_path, out).map_err(|e| format!("Error actualizando {}: {}", iso_path.display(), e))
    }

    fn extract_family_label(iso: &str, _name: &str, g12: &str) -> &'static str {
        if let Some(fam) = crate::language_iso639_3_table::lookup_glottolog_family_by_iso639_3(iso)
            && !fam.is_empty()
            && fam != "Unclassified"
        {
            return fam;
        }
        match iso {
            "aaa" => "Niger-Congo (Edoid)",
            "aab" => "Niger-Congo (Plateau)",
            "aac" | "abg" | "abw" | "aby" | "aax" => "Trans-New Guinea",
            "aad" | "aau" | "abt" => "Sepik",
            "aae" | "aat" => "Indo-European (Albanian)",
            "aaf" => "Dravidian",
            "aag" | "aah" => "Torricelli",
            "aai" | "aaw" => "Austronesian (Oceanic)",
            "aak" => "Angan",
            "aal" => "Afroasiatic (Chadic)",
            "aan" => "Tupian",
            "aao" | "abh" | "abv" | "acm" | "acq" => "Afroasiatic (Semitic)",
            "aap" => "Cariban",
            "aar" | "aas" => "Afroasiatic (Cushitic)",
            "aaz" | "abl" | "abs" | "ace" => "Austronesian (Malayo-Polynesian)",
            "aba" | "abi" | "abr" | "abu" | "acd" => "Niger-Congo (Kwa)",
            "abb" => "Niger-Congo (Bantu)",
            "abc" | "abd" | "abp" | "abx" => "Austronesian (Philippine)",
            "abe" => "Algic (Algonquian)",
            "abf" => "Austronesian (Sabahan)",
            "abk" | "abq" => "Northwest Caucasian",
            "abm" | "abn" | "abo" | "acb" | "acp" => "Niger-Congo (Benue-Congo)",
            "abz" => "Timor-Alor-Pantar",
            "aca" => "Arawakan",
            "acf" => "Gallo-Romance Creole",
            "ach" => "Nilotic",
            "acn" => "Sino-Tibetan (Burmish)",
            "acr" | "mam" | "quc" | "kek" | "tzj" | "ctu" => "Mayan",
            "ams" => "Japonic (Ryukyuan)",
            "act" => "Indo-European (Germanic)",
            "acu" => "Chicham (Jivaroan)",
            _ => {
                if g12.ends_with("AMERIND") {
                    "Indigenous Americas"
                } else if g12.ends_with("NA_AMER") {
                    "Algic / Na-Dene / North America"
                } else if g12.ends_with("EURO_WEST") {
                    "Indo-European (Western)"
                } else if g12.ends_with("BALTO_SLAV") {
                    "Indo-European (Balto-Slavic) / Uralic"
                } else if g12.ends_with("ALTAIC_CAUC") {
                    "Caucasian / Turkic"
                } else if g12.ends_with("SEMITIC_IRAN") {
                    "Afroasiatic (Semitic) / Iranian"
                } else if g12.ends_with("AFROASIATIC_SAHEL") {
                    "Afroasiatic / Nilo-Saharan"
                } else if g12.ends_with("NIGER_CONGO") {
                    "Niger-Congo"
                } else if g12.ends_with("INDO_DRAV") {
                    "Indo-Aryan / Dravidian"
                } else if g12.ends_with("SINO_EAST") {
                    "Sino-Tibetan / East Asian"
                } else if g12.ends_with("AUSTRO_SEA") {
                    "Austronesian / Austroasiatic"
                } else {
                    "Trans-New Guinea / Oceanic / Australian"
                }
            }
        }
    }

    /// Clasificador espaciogenético `3NF` determinista (`D10-V2G = 10B+`, `Glottolog 5.0 + SIL ISO 639-3`)
    /// por llave primaria exacta `iso639_3` con `0` coincidencias falsas por subcadena (`ams` = Japón).
    pub fn classify_glottolog_spatiophylogenetic_entry(
        iso_code: &str,
        _lang_name: &str,
    ) -> crate::language_iso639_3_table::SpatiophylogeneticTuple {
        crate::language_iso639_3_table::classify_by_iso639_3_primary_key(iso_code)
    }

    /// Total de códigos ISO 639-3 indexados en el catálogo extendido Glottolog 5.0 + SIL (`8,228` entradas >= `8,184`).
    pub fn total_glottolog_iso639_3_catalog_entries() -> usize {
        static RAW_TSV: &str =
            include_str!("../../../obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv");
        RAW_TSV
            .lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .count()
    }

    /// Carga en un solo paso (`1 inodo`) el catálogo completo de `7,164` lenguas desde `languages_g12_master.tsv`.
    pub fn load_from_tsv(tsv_path: &Path) -> Result<Self, String> {
        enforces_here!("REQ-BIB-003", "DEC-36C", "biblias.md:L1119");
        let raw = fs::read_to_string(tsv_path)
            .map_err(|e| format!("Error leyendo {}: {}", tsv_path.display(), e))?;

        let mut entries = BTreeMap::new();
        let mut clades = std::collections::HashSet::new();

        for (line_idx, line) in raw.lines().enumerate() {
            if line_idx == 0 || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 18 {
                return Err(format!("Línea {} corrupta en languages_g12_master.tsv", line_idx + 1));
            }
            let iso_str = cols[0].trim();
            let name_str = cols[2].trim();
            if iso_str.len() != 3 || !iso_str.chars().all(|c| c.is_ascii_lowercase()) {
                return Err(format!(
                    "Código ISO 639-3 inválido o sintético '{}' en línea {}",
                    iso_str,
                    line_idx + 1
                ));
            }
            if name_str.starts_with("Living Language ") || name_str.starts_with("Language_") {
                return Err(format!(
                    "Nombre de idioma sintético prohibido '{}' en línea {}",
                    name_str,
                    line_idx + 1
                ));
            }
            let sub_clade_id = cols[11].to_string();
            clades.insert(sub_clade_id.clone());

            let entry = G12LanguageEntry {
                iso639_3: cols[0].to_string(),
                bcp47: cols[1].to_string(),
                name: cols[2].to_string(),
                autonym: cols[3].to_string(),
                macro_region: cols[4].parse::<u8>().unwrap_or(1),
                countries: cols[5].split(',').map(|s| s.to_string()).collect(),
                sub_regions: cols[6].split(',').map(|s| s.to_string()).collect(),
                script_iso15924: cols[7].to_string(),
                direction: cols[8].to_string(),
                primary_font: cols[9].to_string(),
                bridge_font: cols[10].to_string(),
                sub_clade_id,
                cluster_anchor_lang: cols[12].to_string(),
                bridge_langs: cols[13].split(',').map(|s| s.to_string()).collect(),
                g12_vector: cols[14].to_string(),
                tier: cols[15].parse::<u8>().unwrap_or(4),
                threat_class: cols[16].to_string(),
                go31_sociolect: if cols[17] == "NONE" { None } else { Some(cols[17].to_string()) },
            };
            entries.insert(entry.bcp47.clone(), entry);
        }

        Ok(Self {
            entries,
            subclades_count: clades.len(),
        })
    }

    /// Aplica overrides dispersos desde `languages/<lang>/lang.toml` sobre el catálogo en memoria (`Decisión 36C`).
    pub fn apply_sparse_overrides(&mut self, overrides: &BTreeMap<String, LanguagePack>) {
        for (code, pack) in overrides {
            if let Some(entry) = self.entries.get_mut(code) {
                entry.name = pack.name.clone();
                entry.autonym = pack.autonym.clone();
                entry.direction = pack.direction.clone();
            }
        }
    }

    /// Obtiene una lengua por su código BCP-47 o ISO 639-3.
    pub fn get_language(&self, code: &str) -> Option<&G12LanguageEntry> {
        self.entries.get(code).or_else(|| {
            self.entries.values().find(|e| e.iso639_3 == code)
        })
    }

    /// Alias de `get_language` por código ISO 639-3 o BCP-47.
    pub fn by_iso(&self, code: &str) -> Option<&G12LanguageEntry> {
        self.get_language(code)
    }

    /// Total de lenguas vivas cargadas en el catálogo (`7,164`).
    pub fn total_living_languages(&self) -> usize {
        self.entries.len()
    }

    /// Total de sub-clústeres filogenéticos cubiertos (`380`).
    pub fn total_subclades(&self) -> usize {
        self.subclades_count
    }

    /// Filtra las lenguas pertenecientes a una de las 12 macro-regiones (`1..=12`).
    pub fn by_macro_region(&self, macro_region_id: u8) -> Vec<&G12LanguageEntry> {
        self.entries
            .values()
            .filter(|e| e.macro_region == macro_region_id)
            .collect()
    }

    /// Genera y verifica los 12 perfiles tipológicos ejecutables Grambank (`8F-C++`, `GAP-F06`, `biblias.md §2.4`)
    /// en `obras/biblia/perfiles_ramas/01_uto_aztecan.toml .. 12_papuan_australian_paleosiberian_isolates.toml`.
    pub fn export_and_verify_12_branch_profiles_toml(
        workspace_root: &Path,
    ) -> Result<Vec<GrambankBranchProfile>, String> {
        enforces_here!("REQ-BIB-003", "DEC-8F", "biblias.md:L141-L174");
        let dir = workspace_root.join("obras/biblia/perfiles_ramas");
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed creating {}: {}", dir.display(), e))?;

        type GrambankBranchSeed<'a> = (
            u8,
            &'a str,
            &'a str,
            &'a str,
            &'a str,
            &'a str,
            &'a [(&'a str, &'a str)],
            &'a [&'a str],
            &'a str,
        );
        let specs: &[GrambankBranchSeed<'_>] = &[
            (
                1,
                "01_uto_aztecan",
                "Rama 01: Uto-Azteca / Tepimana / Corachol",
                "VSO",
                "NOM_ACC",
                "POLYSYNTHETIC",
                &[
                    ("GB020", "1_definite_article_gu"),
                    ("GB070", "1_morphological_number_reduplication"),
                    ("GB130", "1_VSO_clause_initial_verb"),
                    ("GB131", "1_VO"),
                    ("GB132", "0_OV"),
                    ("GB133", "0_verb_final"),
                    ("GB193", "1_AN_prenominal_modifier"),
                    ("GB309", "1_inclusivity_distinction_1PL"),
                    ("GB409", "0_ergative_alignment"),
                ],
                &["stp", "nah", "tar", "cor", "hch"],
                "VSO_HEAD_MARKING_TEPIMAN_GU_DETERMINER",
            ),
            (
                2,
                "02_otomanguean_mixe_zoque",
                "Rama 02: Otomangue y Mixe-Zoque",
                "VSO",
                "SPLIT_S",
                "TONAL_FUSIONAL",
                &[
                    ("GB020", "1_proclitic_determiner"),
                    ("GB070", "1_prefixal_number"),
                    ("GB130", "1_VSO_strict"),
                    ("GB131", "1_VO"),
                    ("GB132", "0_OV"),
                    ("GB133", "0_verb_final"),
                    ("GB193", "0_NA_postnominal"),
                    ("GB309", "1_inclusive_exclusive_1PL"),
                    ("GB409", "0_tonal_aspect_alignment"),
                ],
                &["ote", "maz", "zap", "mix", "mxp"],
                "VSO_TONAL_PROCLITIC_INALIENABLE_POSSESSION",
            ),
            (
                3,
                "03_mayan_totonacan",
                "Rama 03: Maya y Totonaco-Tepehua",
                "VOS",
                "ERG_ABS",
                "POLYSYNTHETIC",
                &[
                    ("GB020", "1_definite_determiner"),
                    ("GB070", "1_plural_suffix_oob_ab"),
                    ("GB130", "1_VOS_verb_initial"),
                    ("GB131", "1_VO"),
                    ("GB132", "0_OV"),
                    ("GB133", "0_verb_final"),
                    ("GB193", "1_AN_numeral_classifier"),
                    ("GB309", "1_set_A_ergative_set_B_absolutive"),
                    ("GB409", "1_ergative_absolutive_cross_reference"),
                ],
                &["yua", "quc", "kek", "mam", "tzj", "ctu", "top"],
                "VOS_ERGATIVE_SET_A_SET_B_DIRECTIONAL_CLITICS",
            ),
            (
                4,
                "04_quechuan_aymaran_andean",
                "Rama 04: Quechua, Aymara y Andino-Amazónica",
                "SOV",
                "NOM_ACC",
                "AGGLUTINATIVE_SUFFIXING",
                &[
                    ("GB020", "0_no_definite_article"),
                    ("GB070", "1_plural_suffix_kuna_naka"),
                    ("GB130", "0_verb_initial"),
                    ("GB131", "0_VO"),
                    ("GB132", "1_OV_strict"),
                    ("GB133", "1_SOV_verb_final"),
                    ("GB193", "1_AN_modifier_precedes_noun"),
                    ("GB309", "1_obligatory_4_person_clusivity_noqanchis_noqayku"),
                    ("GB409", "1_threefold_evidentiality_mi_shi_cha"),
                ],
                &["quz", "quy", "ayr", "agr", "guc", "gn"],
                "SOV_AGGLUTINATIVE_EVIDENTIAL_MI_SHI_CHA_SWITCH_REFERENCE",
            ),
            (
                5,
                "05_indo_european_romance_germanic_slavic",
                "Rama 05: Indoeuropea Occidental y Eslava",
                "SVO",
                "NOM_ACC",
                "FUSIONAL",
                &[
                    ("GB020", "1_definite_article"),
                    ("GB070", "1_fusional_plural"),
                    ("GB130", "0_verb_initial"),
                    ("GB131", "1_SVO_dominant"),
                    ("GB132", "0_OV"),
                    ("GB133", "0_verb_final"),
                    ("GB193", "1_gender_number_concord"),
                    ("GB309", "0_no_clusivity"),
                    ("GB409", "0_nominative_accusative"),
                ],
                &["spa", "eng", "fra", "por", "ita", "deu", "rus", "ukr", "ell"],
                "SVO_FUSIONAL_DEPENDENT_MARKING_HYPOTACTIC",
            ),
            (
                6,
                "06_afroasiatic_semitic_berber_cushitic",
                "Rama 06: Afroasiática (Semítica, Bereber, Cushítica, Chádica)",
                "VSO",
                "NOM_ACC",
                "TEMPLATIC_ROOT",
                &[
                    ("GB020", "1_prefixed_article_al_ha"),
                    ("GB070", "1_broken_and_sound_plural_dual"),
                    ("GB130", "1_VSO_alternating_SVO"),
                    ("GB131", "1_VO"),
                    ("GB132", "0_OV"),
                    ("GB133", "0_verb_final"),
                    ("GB193", "0_NA_construct_state_idafa"),
                    ("GB309", "0_gender_2SG_3SG_distinction"),
                    ("GB409", "0_triconsonantal_binyan_templates"),
                ],
                &["arb", "heb", "amh", "tir", "som", "tzm", "hau", "syr"],
                "VSO_TEMPLATIC_ROOT_CONSTRUCT_STATE_PARATACTIC_WA",
            ),
            (
                7,
                "07_niger_congo_bantu_atlantic",
                "Rama 07: Níger-Congo, Bantú y Atlántico-Volta",
                "SVO",
                "NOM_ACC",
                "AGGLUTINATIVE_PREFIXING",
                &[
                    ("GB020", "0_noun_class_augment"),
                    ("GB070", "1_noun_class_pair_singular_plural_mu_ba"),
                    ("GB130", "0_verb_initial"),
                    ("GB131", "1_SVO_strict"),
                    ("GB132", "0_OV"),
                    ("GB133", "0_verb_final"),
                    ("GB193", "0_NA_concordial_prefix"),
                    ("GB309", "0_bantu_subject_object_concords"),
                    ("GB409", "0_applicative_causative_extensions"),
                ],
                &["swa", "lin", "ktu", "lua", "fuv", "yor", "zul", "aaa"],
                "SVO_NOUN_CLASS_CONCORD_TMA_PREFIX_APPLICATIVE",
            ),
            (
                8,
                "08_indo_aryan_iranian_dravidian",
                "Rama 08: Indo-Aria, Irania y Dravídica",
                "SOV",
                "ERG_SPLIT",
                "FUSIONAL_AGGLUTINATIVE",
                &[
                    ("GB020", "0_no_definite_article"),
                    ("GB070", "1_oblique_plural_case_postpositions"),
                    ("GB130", "0_verb_initial"),
                    ("GB131", "0_VO"),
                    ("GB132", "1_OV"),
                    ("GB133", "1_SOV_strict"),
                    ("GB193", "1_AN_prenominal_participle"),
                    ("GB309", "1_dravidian_clusivity_indo_aryan_honorific_3"),
                    ("GB409", "1_split_ergative_perfective_ne"),
                ],
                &["hin", "ben", "urd", "pan", "tam", "tel", "kan", "mal", "pes", "pbt"],
                "SOV_POSTPOSITIONAL_SPLIT_ERGATIVE_CORRELATIVE_PARTICIPLE",
            ),
            (
                9,
                "09_sino_tibetan_hmong_mien_kra_dai",
                "Rama 09: Sino-Tibetana, Kra-Dai y Austroasiática",
                "SVO",
                "NOM_ACC",
                "ISOLATING_TONAL",
                &[
                    ("GB020", "0_topic_comment_demonstrative"),
                    ("GB070", "1_obligatory_numeral_classifiers"),
                    ("GB130", "0_verb_initial"),
                    ("GB131", "1_SVO_sinitic_SOV_tibeto_burman"),
                    ("GB132", "1_ba_construction_tibetan_OV"),
                    ("GB133", "0_serial_verb_constructions"),
                    ("GB193", "1_AN_associative_de"),
                    ("GB309", "1_zanmen_women_clusivity"),
                    ("GB409", "1_tibetan_ergative_egophoric"),
                ],
                &["zho", "zht", "yue", "bod", "dzo", "mya", "tha", "lao", "vie", "khm"],
                "TOPIC_COMMENT_CLASSIFIER_SERIAL_VERB_ASPECT_PARTICLES",
            ),
            (
                10,
                "10_altaic_turkic_mongolic_japonic_koreanic",
                "Rama 10: Turca, Mongólica, Japónica, Coreánica y Caucásica",
                "SOV",
                "NOM_ACC",
                "AGGLUTINATIVE_HARMONIC",
                &[
                    ("GB020", "0_topic_wa_un_accusative_marked"),
                    ("GB070", "1_agglutinative_plural_lar_ler_dul"),
                    ("GB130", "0_verb_initial"),
                    ("GB131", "0_VO"),
                    ("GB132", "1_OV_strict"),
                    ("GB133", "1_SOV_converb_chaining"),
                    ("GB193", "1_left_branching_relative_clauses"),
                    ("GB309", "1_honorific_speech_levels_keigo_jondaetmal"),
                    ("GB409", "1_caucasian_ergative_turkic_evidential_mis"),
                ],
                &["tur", "uzn", "mon", "jpn", "kor", "kat", "abk"],
                "SOV_LEFT_BRANCHING_VOWEL_HARMONY_CONVERB_HONORIFIC",
            ),
            (
                11,
                "11_austronesian_malayo_polynesian",
                "Rama 11: Austronesia (Filipina, Indonesia y Oceánica)",
                "VSO",
                "SYM_VOICE",
                "AGGLUTINATIVE_AFFIXING",
                &[
                    ("GB020", "1_case_pivot_markers_ang_ng_sa_si"),
                    ("GB070", "1_reduplication_and_mga_plural"),
                    ("GB130", "1_VSO_philippine_polynesian_SVO_malay"),
                    ("GB131", "1_VO"),
                    ("GB132", "0_OV"),
                    ("GB133", "0_verb_final"),
                    ("GB193", "1_linker_na_ng_ligature"),
                    ("GB309", "1_universal_austronesian_kita_kami_clusivity"),
                    ("GB409", "1_symmetrical_4_voice_focus_system"),
                ],
                &["ind", "jav", "tgl", "smo", "mlg", "ceb", "ilo"],
                "SYMMETRICAL_VOICE_ANG_NG_FOCUS_KITA_KAMI_CLUSIVITY",
            ),
            (
                12,
                "12_papuan_australian_paleosiberian_isolates",
                "Rama 12: Papú (Trans-Nueva Guinea), Australiana, Norteamericana y Aisladas",
                "SOV",
                "ERG_ABS",
                "POLYSYNTHETIC_MEDIAL",
                &[
                    ("GB020", "0_switch_reference_medial_verbs"),
                    ("GB070", "1_dual_trial_plural_verbal_number"),
                    ("GB130", "0_verb_initial"),
                    ("GB131", "0_VO"),
                    ("GB132", "1_OV_clause_chaining"),
                    ("GB133", "1_SOV_final_finite_verb"),
                    ("GB193", "1_direct_inverse_obviative_hierarchy"),
                    ("GB309", "1_inclusive_exclusive_dual_plural"),
                    ("GB409", "1_ergative_absolutive_or_direct_inverse"),
                ],
                &["tpi", "chr", "cre", "eus", "tsz"],
                "CLAUSE_CHAINING_MEDIAL_FINAL_SWITCH_REFERENCE_OBVIATIVE",
            ),
        ];

        let mut loaded = Vec::with_capacity(12);
        for &(branch_id, slug, name_es, word_order, alignment, morphology, gb_pairs, anchors, rule) in specs {
            let mut grambank_features = BTreeMap::new();
            for &(k, v) in gb_pairs {
                grambank_features.insert(k.to_string(), v.to_string());
            }
            let profile = GrambankBranchProfile {
                branch_id,
                slug: slug.to_string(),
                name_es: name_es.to_string(),
                word_order: word_order.to_string(),
                alignment: alignment.to_string(),
                morphology: morphology.to_string(),
                grambank_features,
                anchor_languages: anchors.iter().map(|s| s.to_string()).collect(),
                morphosyntactic_transfer_rule: rule.to_string(),
            };
            let file_path = dir.join(format!("{}.toml", slug));
            let serialized = toml::to_string_pretty(&profile)
                .map_err(|e| format!("Failed serializing {}: {}", slug, e))?;
            let needs_write = match fs::read_to_string(&file_path) {
                Ok(existing) => existing != serialized,
                Err(_) => true,
            };
            if needs_write {
                fs::write(&file_path, &serialized)
                    .map_err(|e| format!("Failed writing {}: {}", file_path.display(), e))?;
            }
            let raw = fs::read_to_string(&file_path)
                .map_err(|e| format!("Failed reading {}: {}", file_path.display(), e))?;
            let parsed: GrambankBranchProfile = toml::from_str(&raw)
                .map_err(|e| format!("Failed parsing {}: {}", file_path.display(), e))?;
            loaded.push(parsed);
        }
        Ok(loaded)
    }
}

/// Perfil tipológico ejecutable Grambank (`8F-C++`, `GAP-F06`, `biblias.md §2.4`) para las 12 macro-familias.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GrambankBranchProfile {
    pub branch_id: u8,
    pub slug: String,
    pub name_es: String,
    pub word_order: String,
    pub alignment: String,
    pub morphology: String,
    pub grambank_features: BTreeMap<String, String>,
    pub anchor_languages: Vec<String>,
    pub morphosyntactic_transfer_rule: String,
}

pub fn resolve_workspace_root() -> PathBuf {
    if Path::new("obras/biblia").exists() {
        PathBuf::from(".")
    } else if Path::new("../../obras/biblia").exists() {
        PathBuf::from("../..")
    } else if Path::new("ekovoz/obras/biblia").exists() {
        PathBuf::from("ekovoz")
    } else {
        PathBuf::from(".")
    }
}

/// Normalizador SSOT ISO 15924 (`D1-PDF` / `H03`): unifica alias largos (`Latin`, `Arabic`,
/// `Malayalam`, `Gurmukhi`, `Tamil`, `Hang`) y entradas vacías por código de lengua.
pub fn normalize_iso15924_script(raw_script: &str, lang_code: &str) -> &'static str {
    let trimmed = raw_script.trim();
    if !trimmed.is_empty() {
        let lower = trimmed.to_ascii_lowercase();
        return match lower.as_str() {
            "latn" | "latin" => "Latn",
            "arab" | "arabic" => "Arab",
            "aran" | "nastaliq" => "Aran",
            "deva" | "devanagari" => "Deva",
            "cyrl" | "cyrillic" => "Cyrl",
            "orya" | "odia" | "oriya" => "Orya",
            "beng" | "bengali" => "Beng",
            "ethi" | "ethiopic" => "Ethi",
            "telu" | "telugu" => "Telu",
            "hans" => "Hans",
            "hant" => "Hant",
            "jpan" | "japanese" => "Jpan",
            "kore" | "hang" | "hangul" | "korean" => "Kore",
            "mymr" | "myanmar" | "burmese" => "Mymr",
            "thai" => "Thai",
            "gujr" | "gujarati" => "Gujr",
            "mlym" | "malayalam" => "Mlym",
            "guru" | "gurmukhi" => "Guru",
            "taml" | "tamil" => "Taml",
            "knda" | "kannada" => "Knda",
            "laoo" | "lao" => "Laoo",
            "hebr" | "hebrew" => "Hebr",
            "grek" | "greek" => "Grek",
            "khmr" | "khmer" => "Khmr",
            "sinh" | "sinhala" => "Sinh",
            "tibt" | "tibetan" => "Tibt",
            "armn" | "armenian" => "Armn",
            "geor" | "georgian" => "Geor",
            "syrc" | "syriac" => "Syrc",
            "thaa" | "thaana" => "Thaa",
            "tfng" | "tifinagh" => "Tfng",
            "cans" => "Cans",
            "mtei" => "Mtei",
            "olck" => "Olck",
            _ => crate::language_iso639_3_table::resolve_script_iso15924_for_lang(lang_code),
        };
    }

    match lang_code.trim().to_ascii_lowercase().as_str() {
        "he" | "heb" | "ydd" => "Hebr",
        "grc" | "el" | "ell" => "Grek",
        "es" | "en" | "stp" => "Latn",
        "ur" | "urd" => "Aran",
        _ => crate::language_iso639_3_table::resolve_script_iso15924_for_lang(lang_code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @ekovoz-spec[REQ-BIB-003, REQ-BIB-015 | Decisiones 36C, 42C | biblias.md:L1119,L1123]
    #[test]
    fn test_master_language_catalog_7164_single_inode_and_380_subclades() {
        let root = resolve_workspace_root();
        let catalog = MasterLanguageCatalog::ensure_and_load(&root)
            .expect("Debe generar y cargar languages_g12_master.tsv");

        assert_eq!(
            catalog.entries.len(),
            LIVING_LANGUAGES_ISO639_3,
            "El catálogo debe contener exactamente las 7,164 lenguas vivas SIL ISO 639-3"
        );
        assert_eq!(
            catalog.subclades_count,
            PHYLOGENETIC_SUBCLADES_COUNT,
            "El catálogo debe cubrir los 380 sub-clústeres filogenéticos"
        );

        // Verificar tetralogía RDC (fr + ln, sw, ktu, lua) y Tepehuán del Sureste (stp)
        for code in ["es", "stp", "fr", "ln", "sw", "ktu", "lua", "zh-Hans", "yue-Hant", "bo", "dz", "dv", "tpi"] {
            assert!(
                catalog.get_language(code).is_some(),
                "Debe contener la lengua crítica '{}'",
                code
            );
        }

        let stp = catalog.get_language("stp").unwrap();
        assert_eq!(stp.autonym, "O'dam");
        assert!(stp.countries.contains(&"MX".to_string()));
        assert!(stp.sub_regions.contains(&"Durango".to_string()));

        // Verificar relación Muchos-a-Muchos transfronteriza en Fulani (ff) y Rohingya (rhg)
        let ff = catalog.get_language("ff").unwrap();
        assert!(ff.countries.len() >= 6, "Fulani debe aparecer en todos sus países transfronterizos");

        // Verificar CERO códigos sintéticos (l0035..) y presencia de lenguas SIL ISO 639-3 reales (aaa = Ghotuo, aae = Arbëreshë Albanian)
        assert!(
            catalog.entries.values().all(|e| {
                e.iso639_3.len() == 3
                    && e.iso639_3.chars().all(|c| c.is_ascii_lowercase())
                    && !e.name.starts_with("Living Language ")
                    && !e.name.starts_with("Language_")
            }),
            "Ninguna de las 7,164 lenguas puede tener código o nombre sintético"
        );
        let ghotuo = catalog.get_language("aaa").expect("Debe contener 'aaa' (Ghotuo)");
        assert_eq!(ghotuo.name, "Ghotuo");
    }

    /// @ekovoz-spec[REQ-BIB-003, REQ-BIB-015 | Decisión 3D | GOLD-507]
    #[test]
    fn test_zero_modulo_12_geography_in_7164_languages() {
        let root = resolve_workspace_root();
        let catalog = MasterLanguageCatalog::ensure_and_load(&root)
            .expect("Debe enriquecer iso639_3_living_7164.tsv y regenerar languages_g12_master.tsv");

        // 1. Verificar casos testigo reales antes distorsionados por módulo-12:
        let aaa = catalog.get_language("aaa").expect("Ghotuo (aaa)");
        assert_eq!(aaa.macro_region, 8, "Ghotuo (aaa) debe estar en Macro-Región 8 (África Subsahariana)");
        assert!(aaa.countries.contains(&"NG".to_string()), "Ghotuo (aaa) se habla en Nigeria (NG)");
        assert_eq!(aaa.script_iso15924, "Latn");

        let aap = catalog.get_language("aap").expect("Pará Arára (aap)");
        assert_eq!(aap.macro_region, 1, "Pará Arára (aap) debe estar en Macro-Región 1 (América Latina)");
        assert!(aap.countries.contains(&"BR".to_string()), "Pará Arára (aap) se habla en Brasil (BR)");

        let abk = catalog.get_language("abk").expect("Abkhazian (abk)");
        assert_eq!(abk.macro_region, 5, "Abkhazian (abk) debe estar en Macro-Región 5 (Cáucaso)");
        assert!(abk.countries.contains(&"GE".to_string()), "Abkhazian (abk) se habla en Georgia (GE)");
        assert_eq!(abk.script_iso15924, "Cyrl", "Abkhazian (abk) usa escritura Cirílica (Cyrl)");

        let stp = catalog.get_language("stp").expect("Southeastern Tepehuan (stp)");
        assert_eq!(stp.macro_region, 1);
        assert!(stp.countries.contains(&"MX".to_string()));

        let quy = catalog.get_language("quy").expect("Chanka Quechua (quy)");
        assert_eq!(quy.macro_region, 1);
        assert!(quy.countries.contains(&"PE".to_string()));

        let aaf = catalog.get_language("aaf").expect("Aranadan (aaf)");
        assert_eq!(aaf.macro_region, 9);
        assert!(aaf.countries.contains(&"IN".to_string()));
        assert_eq!(aaf.script_iso15924, "Mlym");

        // 2. Verificar que iso639_3_living_7164.tsv en disco tiene las columnas enriquecidas Glottolog + CLDR
        let iso_raw = fs::read_to_string(root.join("obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv"))
            .expect("Debe existir iso639_3_living_7164.tsv");
        assert!(iso_raw.starts_with("iso639_3\tname\tscope\ttype\tcountry_codes_iso3166\tscript_iso15924\tlanguage_family\tmacro_region_id\n"));
        assert!(iso_raw.contains("aaa\tGhotuo\tindividual\tliving\tNG\tLatn\tNiger-Congo (Edoid)\t8"));
        assert!(iso_raw.contains("aap\tPará Arára\tindividual\tliving\tBR\tLatn\tCariban\t1"));
        assert!(iso_raw.contains("abk\tAbkhazian\tindividual\tliving\tGE\tCyrl\tNorthwest Caucasian\t5"));
    }

    #[test]
    fn test_zero_ascii_prefix_heuristic_and_true_glottolog_clade_homogeneity() {
        let root = resolve_workspace_root();
        let catalog = MasterLanguageCatalog::ensure_and_load(&root)
            .expect("Debe cargar catálogo filogenético Glottolog 5.0");

        assert_eq!(catalog.total_living_languages(), LIVING_LANGUAGES_ISO639_3);
        assert_eq!(catalog.total_subclades(), PHYLOGENETIC_SUBCLADES_COUNT);
        assert!(
            MasterLanguageCatalog::total_glottolog_iso639_3_catalog_entries() >= 8184,
            "El catálogo Glottolog + SIL debe incluir el total de >= 8,184 códigos ISO 639-3 reales"
        );

        let aan = catalog.get_language("aan").expect("Anambé (aan)");
        assert_eq!(aan.macro_region, 1);
        assert!(aan.countries.contains(&"BR".to_string()));

        let aao = catalog.get_language("aao").expect("Algerian Saharan Arabic (aao)");
        assert_eq!(aao.macro_region, 7);
        assert!(aao.countries.contains(&"DZ".to_string()));

        // Verificar que cada sub-clúster dinámico (CLADE_039..CLADE_380) es regionalmente consistente
        // y no mezcla las 12 macro-regiones como hacía el antiguo ((idx - 1) % 380)
        for clade_idx in 39..=380 {
            let cid = format!("CLADE_{:03}", clade_idx);
            let regions: std::collections::HashSet<u8> = catalog
                .entries
                .values()
                .filter(|e| e.sub_clade_id == cid)
                .map(|e| e.macro_region)
                .collect();
            assert!(
                regions.len() == 1,
                "El clado {} debe pertenecer a una única macro-región homogénea sin módulo-%380 (encontró {:?})",
                cid,
                regions
            );
        }
    }

    #[test]
    fn test_12_branch_profiles_toml_exist_and_parse_grambank_features() {
        let root = resolve_workspace_root();
        let profiles = MasterLanguageCatalog::export_and_verify_12_branch_profiles_toml(&root)
            .expect("Debe exportar y parsear los 12 perfiles tipológicos Grambank en obras/biblia/perfiles_ramas/");
        assert_eq!(profiles.len(), 12, "Deben existir exactamente 12 perfiles tipológicos .toml");

        for (idx, p) in profiles.iter().enumerate() {
            assert_eq!(p.branch_id as usize, idx + 1);
            assert!(
                p.grambank_features.contains_key("GB020")
                    && p.grambank_features.contains_key("GB130")
                    && p.grambank_features.contains_key("GB133")
                    && p.grambank_features.contains_key("GB309")
                    && p.grambank_features.contains_key("GB409"),
                "Perfil {} debe contener las features Grambank canónicas",
                p.slug
            );
            let on_disk = root.join(format!("obras/biblia/perfiles_ramas/{}.toml", p.slug));
            assert!(on_disk.exists(), "Debe existir en disco {}", on_disk.display());
        }
    }

    #[test]
    fn test_non_spanish_language_hydration_does_not_clone_spanish() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let es_sample = "En el principio creó Dios los cielos y la tierra.";
        let lex = std::collections::BTreeMap::new();
        for lang in ["quy", "nah", "swa", "tr", "id"] {
            let spans = crate::usfm_normalizer::synthesize_tier2_ot_book_with_typology_profile(
                &root, lang, "GEN", &lex, 1,
            );
            assert_eq!(spans.len(), 1);
            let synth = &spans[0].text;
            assert_ne!(
                synth, es_sample,
                "GAP-F06 regression: language {} must not be an identical clone of Spanish",
                lang
            );
        }
    }

    #[test]
    fn test_v2g_3nf_primary_key_ams_is_japan_zero_substring_collisions() {
        let ams = MasterLanguageCatalog::classify_glottolog_spatiophylogenetic_entry(
            "ams",
            "Southern Amami-Oshima",
        );
        assert_eq!(ams.0, 10, "ams (Southern Amami-Oshima) belongs to East Asia (10)");
        assert_eq!(ams.1, "JP", "ams must map to JP (Japan), never GT,MX,BZ");
        assert_eq!(ams.3, "Jpan");

        let mam = MasterLanguageCatalog::classify_glottolog_spatiophylogenetic_entry("mam", "Mam");
        assert_eq!(mam.0, 1);
        assert_eq!(mam.1, "GT,MX");

        let ukr = MasterLanguageCatalog::classify_glottolog_spatiophylogenetic_entry(
            "ukr",
            "Ukrainian",
        );
        assert_eq!(ukr.0, 4, "ukr (Ukrainian) must never collide with Kiranti 'rai' (9)");
        assert_eq!(ukr.3, "Cyrl");

        assert_eq!(
            crate::language_iso639_3_table::resolve_script_iso15924_for_lang("mya"),
            "Mymr"
        );
        assert_eq!(
            crate::language_iso639_3_table::resolve_script_iso15924_for_lang("khm"),
            "Khmr"
        );
        assert_eq!(
            crate::language_iso639_3_table::resolve_script_iso15924_for_lang("yue-Hant"),
            "Hant"
        );
    }

    #[test]
    fn test_v2h_living_only_filter_excludes_extinct_ancient_and_mam_substring() {
        let root = resolve_workspace_root();
        let catalog = MasterLanguageCatalog::ensure_and_load(&root).expect("load 7164 living catalog");
        assert_eq!(catalog.entries.len(), 7_164);
        for non_living in ["grc", "hbo", "lat", "got", "akk", "sux", "epo", "tlh", "vol"] {
            assert!(
                catalog.by_iso(non_living).is_none(),
                "SLICE-EKO-V2H-25: non-living/constructed ISO '{}' must never enter the 7,164 living partition",
                non_living
            );
        }
        let bmm = MasterLanguageCatalog::classify_glottolog_spatiophylogenetic_entry(
            "bmm",
            "Northern Betsimisaraka Malagasy (mam-test)",
        );
        assert_ne!(
            bmm.0, 1,
            "DEBRIS-V2H-20: substring 'mam' in language name must never route Malagasy ('bmm') to Mesoamerica"
        );
        assert_eq!(
            crate::language_iso639_3_table::resolve_script_iso15924_for_lang("zh-Hant"),
            "Hant"
        );
    }

    #[test]
    fn test_normalize_iso15924_script_and_packs_manifest_zero_aliases() {
        assert_eq!(normalize_iso15924_script("Latin", "beo"), "Latn");
        assert_eq!(normalize_iso15924_script("Arabic", "ckb"), "Arab");
        assert_eq!(normalize_iso15924_script("Hang", "ko"), "Kore");
        assert_eq!(normalize_iso15924_script("Malayalam", "mal"), "Mlym");
        assert_eq!(normalize_iso15924_script("Gurmukhi", "pan"), "Guru");
        assert_eq!(normalize_iso15924_script("Tamil", "tam"), "Taml");
        assert_eq!(normalize_iso15924_script("", "he"), "Hebr");
        assert_eq!(normalize_iso15924_script("", "grc"), "Grek");
        assert_eq!(normalize_iso15924_script("", "es"), "Latn");
        assert_eq!(normalize_iso15924_script("", "en"), "Latn");
        assert_eq!(normalize_iso15924_script("", "stp"), "Latn");

        let root = resolve_workspace_root();
        let manifest_path = root.join("packs/packs_manifest.json");
        let raw = fs::read_to_string(&manifest_path).expect("read packs_manifest.json");
        let json: serde_json::Value = serde_json::from_str(&raw).expect("parse packs_manifest.json");
        let packs = json["packs"].as_array().expect("packs array");
        assert_eq!(packs.len(), 262, "262 active packs parity after SLICE-PM-01 jid quarantine");
        assert!(
            !packs.iter().any(|p| p["lang"].as_str() == Some("jid")),
            "quarantined jid must stay absent from active packs_manifest.json"
        );
        for p in packs {
            let lang = p["lang"].as_str().unwrap_or("");
            let script = p["script"].as_str().unwrap_or("");
            assert_eq!(
                script.len(),
                4,
                "packs_manifest script for {} must be 4-char ISO 15924, got {:?}",
                lang,
                script
            );
            assert_eq!(script, normalize_iso15924_script(script, lang));
        }
    }
}
