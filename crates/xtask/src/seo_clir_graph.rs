//! Núcleo puro de enrutamiento CLIR/BCP-47 en 3 Clases (`CoreA`, `CongruentIso1B`, `DiglossicC`),
//! resolución SSOT de países y alias, topología interna *Hub-and-Spoke* y huella SimHash 64-bit
//! Unicode-aware (`SLICE-CLIR-02`, `ARB-EKOVOZ-160`).

use crate::seo_landings::LandingSpec;
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::sync::OnceLock;

pub const HREFLANG_CORE_24_SLUGS: &[(&str, &str)] = &[
    ("en", "en"),
    ("es", "es"),
    ("fr", "fr"),
    ("pt", "pt"),
    ("it", "it"),
    ("id", "id"),
    ("tr", "tr"),
    ("ru", "ru"),
    ("zh-Hans", "zh-Hans"),
    ("zh-Hant", "zh-Hant"),
    ("ja", "ja"),
    ("ko", "ko"),
    ("hi", "hi"),
    ("bn", "bn"),
    ("ar", "ar"),
    ("ur", "ur"),
    ("fa", "fa"),
    ("vie", "vi"),
    ("mya", "my"),
    ("npi", "ne"),
    ("lao", "lo"),
    ("sw", "sw"),
    ("hau", "ha"),
    ("de", "de"),
];

pub const VEHICULAR_HUBS_8: &[&str] = &["es", "fr", "pt", "id", "ar", "sw", "hi", "en"];

pub const PLURICENTRIC_GLOBAL_SLUGS: &[&str] = &[
    "es", "en", "fr", "pt", "ar", "ru", "zh-Hans", "zh-Hant", "de",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortalLangClass {
    CoreA,
    CongruentIso1B,
    DiglossicC,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClirLangProfile {
    pub class: PortalLangClass,
    pub display_autonym: String,
    pub root_html_lang: String,
    pub root_dir: &'static str,
    pub native_bcp47: String,
    pub native_dir: &'static str,
    pub vehicular_bcp47: String,
    pub vehicular_slug: String,
    pub primary_country_iso2: String,
    pub primary_country_es: String,
    pub primary_country_en: String,
    pub family: String,
    pub vehicular_exonym: String,
    pub colloquial_aliases: Vec<String>,
    pub is_class_b_hreflang_eligible: bool,
}

#[derive(Debug, Deserialize)]
struct CountriesFile {
    #[serde(default)]
    countries: Vec<CountryRow>,
}

#[derive(Debug, Deserialize)]
struct CountryRow {
    iso2: String,
    name_es: String,
    name_en: String,
    #[serde(default)]
    population: u64,
    #[serde(default)]
    primary_l1_iso3: Vec<String>,
    #[serde(default)]
    matched_pack_iso3: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BridgesFile {
    #[serde(default)]
    bridges: HashMap<String, BridgeRow>,
}

#[derive(Debug, Deserialize)]
struct BridgeRow {
    #[serde(default)]
    bridge_web_code: String,
}

#[derive(Debug)]
struct SsotLookupCache {
    countries: HashMap<String, (String, String)>,
    lang_primary_country: HashMap<String, (u64, String)>,
    bridges: HashMap<String, String>,
}

fn ssot_cache() -> &'static SsotLookupCache {
    static CACHE: OnceLock<SsotLookupCache> = OnceLock::new();
    CACHE.get_or_init(|| {
        let countries_raw = include_str!("../../../web/data/country_noahs_ark.json");
        let bridges_raw = include_str!("../../../web/data/vehicular_bridges.json");
        let mut countries = HashMap::new();
        let mut lang_primary_country: HashMap<String, (u64, String)> = HashMap::new();
        if let Ok(parsed) = serde_json::from_str::<CountriesFile>(countries_raw) {
            for c in parsed.countries {
                let iso2 = c.iso2.to_ascii_uppercase();
                countries.insert(iso2.clone(), (c.name_es, c.name_en));
                for l in c.primary_l1_iso3.iter().chain(c.matched_pack_iso3.iter()) {
                    let key = l.trim().to_ascii_lowercase();
                    if key.is_empty() {
                        continue;
                    }
                    let entry = lang_primary_country.entry(key).or_insert((0, iso2.clone()));
                    if c.population > entry.0 {
                        *entry = (c.population, iso2.clone());
                    }
                }
            }
        }
        let mut bridges = HashMap::new();
        if let Ok(parsed) = serde_json::from_str::<BridgesFile>(bridges_raw) {
            for (k, v) in parsed.bridges {
                let b = v.bridge_web_code.trim().to_ascii_lowercase();
                if !b.is_empty() {
                    bridges.insert(k.to_ascii_lowercase(), b);
                }
            }
        }
        SsotLookupCache {
            countries,
            lang_primary_country,
            bridges,
        }
    })
}

/// Devuelve el autónimo nativo real cuando el manifiesto contiene una etiqueta en inglés.
pub fn resolve_display_autonym(lang: &str, iso3: &str, raw_autonym: &str) -> String {
    match (lang.trim().to_ascii_lowercase().as_str(), iso3.trim().to_ascii_lowercase().as_str()) {
        ("hat", _) | (_, "hat") => "Kreyòl ayisyen".to_string(),
        ("pol", _) | (_, "pol") => "Polski".to_string(),
        ("hun", _) | (_, "hun") => "Magyar".to_string(),
        ("nld", _) | (_, "nld") => "Nederlands".to_string(),
        ("ron", _) | (_, "ron") => "Română".to_string(),
        ("tel", _) | (_, "tel") => "తెలుగు".to_string(),
        ("tam", _) | (_, "tam") => "தமிழ்".to_string(),
        ("mal", _) | (_, "mal") => "മലയാളം".to_string(),
        ("kan", _) | (_, "kan") => "ಕನ್ನಡ".to_string(),
        ("mar", _) | (_, "mar") => "मराठी".to_string(),
        ("guj", _) | (_, "guj") => "ગુજરાતી".to_string(),
        ("pan", _) | (_, "pan") => "ਪੰਜਾਬੀ".to_string(),
        ("ory", _) | (_, "ory") => "ଓଡ଼ିଆ".to_string(),
        ("asm", _) | (_, "asm") => "অসমীয়া".to_string(),
        ("lin", _) | (_, "lin") => "Lingála".to_string(),
        ("nya", _) | (_, "nya") => "Chichewa".to_string(),
        ("lug", _) | (_, "lug") => "Luganda".to_string(),
        ("uig", _) | (_, "uig") => "ئۇيغۇرچە".to_string(),
        ("ckb", _) | (_, "ckb") => "کوردیی ناوەندی".to_string(),
        ("mey", _) | (_, "mey") => "حسانية".to_string(),
        ("ydd", _) | (_, "ydd") => "ייִדיש".to_string(),
        ("ewe", _) | (_, "ewe") => "Eʋegbe".to_string(),
        ("som", _) | (_, "som") => "Soomaali".to_string(),
        ("amh", _) | (_, "amh") => "አማርኛ".to_string(),
        ("uzn", _) | (_, "uzn") => "Oʻzbekcha".to_string(),
        ("kaz", _) | (_, "kaz") => "Қазақша".to_string(),
        _ => raw_autonym.trim().to_string(),
    }
}

/// Tabla acotada (`<= 45` lenguas prioritarias) para exónimos coloquiales y variantes sin diacríticos.
pub fn curated_colloquial_aliases(lang: &str, iso3: &str) -> (&'static str, &'static [&'static str]) {
    match (lang.to_ascii_lowercase().as_str(), iso3.to_ascii_lowercase().as_str()) {
        ("hat", _) | (_, "hat") => ("Créole haïtien", &["Bib la", "Kreyol ayisyen", "Haitian Creole", "Kreyòl"]),
        ("quc", _) | (_, "quc") => ("Quiché", &["Quiche", "Kiche", "K'iche'"]),
        ("stp", _) | (_, "stp") => ("Tepehuán del Sureste", &["Tepehuano del Sur", "Tepehuan", "Odam", "Southeastern Tepehuan"]),
        ("tzj", _) | (_, "tzj") => ("Tzutujil", &["Tz'utujil", "Tzutuil"]),
        ("ztp", _) | (_, "ztp") => ("Zapoteco de Loxicha", &["Zapoteco", "Zapotec"]),
        ("acu", _) | (_, "acu") => ("Achuar-Shiwiar", &["Achuar", "Shiwiar"]),
        ("pol", _) | (_, "pol") => ("Polski", &["Polaco", "Polish"]),
        ("ukr", _) | (_, "ukr") => ("Українська", &["Ucraniano", "Ukrainian", "Ukrainska"]),
        ("hun", _) | (_, "hun") => ("Magyar", &["Hungaro", "Hungarian", "Húngaro"]),
        ("nld", _) | (_, "nld") => ("Nederlands", &["Dutch", "Neerlandes", "Holandes"]),
        ("ron", _) | (_, "ron") => ("Română", &["Romana", "Rumano", "Romanian"]),
        ("hrv", _) | (_, "hrv") => ("Hrvatski", &["Croata", "Croatian"]),
        ("lit", _) | (_, "lit") => ("Lietuvių", &["Lietuviu", "Lituano", "Lithuanian"]),
        ("tel", _) | (_, "tel") => ("తెలుగు", &["Telugu"]),
        ("tam", _) | (_, "tam") => ("தமிழ்", &["Tamil"]),
        ("mal", _) | (_, "mal") => ("മലയാളം", &["Malayalam"]),
        ("kan", _) | (_, "kan") => ("ಕನ್ನಡ", &["Kannada"]),
        ("mar", _) | (_, "mar") => ("मराठी", &["Marathi"]),
        ("guj", _) | (_, "guj") => ("ગુજરાતી", &["Gujarati"]),
        ("pan", _) | (_, "pan") => ("ਪੰਜਾਬੀ", &["Punjabi"]),
        ("ory", _) | (_, "ory") => ("ଓଡ଼ିଆ", &["Odia", "Oriya"]),
        ("asm", _) | (_, "asm") => ("অসমীয়া", &["Assamese"]),
        ("tha", _) | (_, "tha") => ("ไทย", &["Thai", "Tailandes"]),
        ("tgl", _) | (_, "tgl") => ("Tagalog", &["Filipino", "Wikang Tagalog"]),
        ("ceb", _) | (_, "ceb") => ("Cebuano", &["Sinugbuanong Binisaya", "Bisaya"]),
        ("hil", _) | (_, "hil") => ("Hiligaynon", &["Ilonggo"]),
        ("ilo", _) | (_, "ilo") => ("Ilokano", &["Ilocano", "Iloko"]),
        ("yor", _) | (_, "yor") => ("Yorùbá", &["Yoruba"]),
        ("ibo", _) | (_, "ibo") => ("Igbo", &["Asusu Igbo", "Ibo"]),
        ("lin", _) | (_, "lin") => ("Lingála", &["Lingala"]),
        ("kin", _) | (_, "kin") => ("Ikinyarwanda", &["Kinyarwanda", "Ruandes"]),
        ("run", _) | (_, "run") => ("Ikirundi", &["Kirundi", "Rundi"]),
        ("nya", _) | (_, "nya") => ("Chichewa", &["Nyanja", "Chinyanja"]),
        ("lug", _) | (_, "lug") => ("Luganda", &["Ganda", "Oluganda"]),
        ("uig", _) | (_, "uig") => ("ئۇيغۇرچە", &["Uyghur", "Uigur"]),
        ("ckb", _) | (_, "ckb") => ("کوردیی ناوەندی", &["Sorani Kurdish", "Kurdo"]),
        ("mey", _) | (_, "mey") => ("حسانية", &["Hassaniyya Arabic", "Hasaniya"]),
        ("ydd", _) | (_, "ydd") => ("ייִדיש", &["Yiddish", "Yidis", "Yidish"]),
        ("tdx", _) | (_, "tdx") => ("Tandroy Malagasy", &["Malagasy", "Malgache"]),
        ("ewe", _) | (_, "ewe") => ("Eʋegbe", &["Ewe", "Evegbe"]),
        ("som", _) | (_, "som") => ("Soomaali", &["Somali", "Somali"]),
        ("amh", _) | (_, "amh") => ("አማርኛ", &["Amharic", "Amarico"]),
        ("uzn", _) | (_, "uzn") => ("Oʻzbekcha", &["Uzbek", "Uzbeko"]),
        ("kaz", _) | (_, "kaz") => ("Қазақша", &["Kazakh", "Kazajo"]),
        _ => ("", &[]),
    }
}

pub fn resolve_vehicular_hub_slug(lang: &str, iso3: &str, ui_hint: &str) -> String {
    let cache = ssot_cache();
    let i3 = iso3.trim().to_ascii_lowercase();
    let l = lang.trim().to_ascii_lowercase();
    if let Some(b) = cache.bridges.get(&i3).or_else(|| cache.bridges.get(&l)) {
        if VEHICULAR_HUBS_8.contains(&b.as_str()) {
            return b.clone();
        }
    }
    let hint_base = ui_hint.split(['-', '_']).next().unwrap_or("en");
    if VEHICULAR_HUBS_8.contains(&hint_base) {
        return hint_base.to_string();
    }
    match hint_base {
        "ru" | "fa" | "ur" | "bn" => "en".to_string(),
        _ => "en".to_string(),
    }
}

fn core_24_bcp47_for_slug(slug: &str) -> Option<&'static str> {
    HREFLANG_CORE_24_SLUGS
        .iter()
        .find(|(s, _)| *s == slug)
        .map(|(_, b)| *b)
}

fn has_sufficient_native_signal(spec: &LandingSpec) -> bool {
    if spec.autonym.trim().is_empty() || spec.excerpts.is_empty() {
        return false;
    }
    let alpha_chars: usize = spec
        .excerpts
        .iter()
        .map(|(_, txt)| txt.chars().filter(|c| c.is_alphanumeric()).count())
        .sum();
    let non_empty_quotes = spec
        .excerpts
        .iter()
        .filter(|(_, txt)| txt.chars().filter(|c| c.is_alphanumeric()).count() >= 15)
        .count();
    non_empty_quotes >= 2 || alpha_chars >= 60
}

pub fn is_rtl_effective(lang: &str, script: &str) -> bool {
    editorial_core::language_iso639_3_table::is_rtl_iso15924(script)
        || matches!(
            lang.trim().to_ascii_lowercase().as_str(),
            "ar" | "fa" | "ur" | "he" | "uig" | "ckb" | "mey" | "ydd"
        )
}

pub fn resolve_clir_profile(spec: &LandingSpec, ui_hint: &str) -> ClirLangProfile {
    let ssot = ssot_cache();
    let iso3_key = {
        let norm = editorial_core::language_iso639_3_table::normalize_to_iso639_3_key(&spec.iso3);
        if norm.is_empty() {
            spec.iso3.trim()
        } else {
            norm
        }
    };
    let (_, countries_csv, _, table_script, _, _, _, _, _, family) =
        editorial_core::language_iso639_3_table::classify_by_iso639_3_primary_key(iso3_key);
    let is_pluricentric = PLURICENTRIC_GLOBAL_SLUGS.contains(&spec.lang.as_str());
    let (primary_iso2, country_es, country_en) = if is_pluricentric {
        (String::new(), String::new(), String::new())
    } else {
        let iso2 = ssot
            .lang_primary_country
            .get(&spec.lang.to_ascii_lowercase())
            .or_else(|| ssot.lang_primary_country.get(iso3_key))
            .map(|(_, iso2)| iso2.clone())
            .unwrap_or_else(|| {
                countries_csv
                    .split(',')
                    .map(str::trim)
                    .find(|s| !s.is_empty())
                    .unwrap_or("PG")
                    .to_ascii_uppercase()
            });
        let (c_es, c_en) = ssot
            .countries
            .get(&iso2)
            .cloned()
            .unwrap_or_else(|| (iso2.clone(), iso2.clone()));
        (iso2, c_es, c_en)
    };

    let eff_script = if spec.script.trim().is_empty() {
        table_script
    } else {
        spec.script.as_str()
    };
    let native_dir = if is_rtl_effective(&spec.lang, eff_script) {
        "rtl"
    } else {
        "ltr"
    };

    let mut iso1_candidate = editorial_core::language_iso639_3_table::iso639_3_to_bcp47(&spec.lang);
    if iso1_candidate.is_empty() {
        iso1_candidate = editorial_core::language_iso639_3_table::iso639_3_to_bcp47(&spec.iso3);
    }

    let vehicular_slug = resolve_vehicular_hub_slug(&spec.lang, &spec.iso3, ui_hint);
    let ui_base = ui_hint.split(['-', '_']).next().unwrap_or("en");
    let vehicular_bcp47 = if !iso1_candidate.is_empty() && core_24_bcp47_for_slug(&spec.lang).is_some() {
        iso1_candidate.to_string()
    } else {
        match ui_base {
            "es" | "fr" | "pt" | "ar" | "hi" | "id" | "ru" | "fa" | "ur" | "bn" | "sw" | "tr" | "de" | "it" => ui_base.to_string(),
            "vie" => "vi".to_string(),
            "mya" => "my".to_string(),
            "npi" => "ne".to_string(),
            "lao" => "lo".to_string(),
            "hau" => "ha".to_string(),
            _ => vehicular_slug.clone(),
        }
    };

    let (class, root_html_lang, native_bcp47, is_class_b_hreflang_eligible) =
        if let Some(core_bcp) = core_24_bcp47_for_slug(&spec.lang) {
            (
                PortalLangClass::CoreA,
                core_bcp.to_string(),
                core_bcp.to_string(),
                false,
            )
        } else if !iso1_candidate.is_empty()
            && iso1_candidate.len() == 2
            && !HREFLANG_CORE_24_SLUGS.iter().any(|(_, b)| *b == iso1_candidate)
            && has_sufficient_native_signal(spec)
        {
            (
                PortalLangClass::CongruentIso1B,
                iso1_candidate.to_string(),
                iso1_candidate.to_string(),
                true,
            )
        } else {
            let nat = if !iso1_candidate.is_empty() {
                iso1_candidate.to_string()
            } else {
                spec.lang.clone()
            };
            (
                PortalLangClass::DiglossicC,
                vehicular_bcp47.clone(),
                nat,
                false,
            )
        };

    let root_dir = if native_dir == "rtl"
        || matches!(vehicular_bcp47.as_str(), "ar" | "fa" | "ur" | "he")
    {
        "rtl"
    } else {
        "ltr"
    };

    let (curated_exonym, raw_aliases) = curated_colloquial_aliases(&spec.lang, &spec.iso3);
    let clean_fallback = if ui_base == "es" {
        spec.english_name.trim().to_string()
    } else {
        crate::seo_landings_meta::canonical_english_language_name(&spec.lang, &spec.iso3, &spec.english_name)
    };
    let vehicular_exonym = if !curated_exonym.is_empty() {
        curated_exonym.to_string()
    } else {
        clean_fallback
    };
    let display_autonym = resolve_display_autonym(&spec.lang, &spec.iso3, &spec.autonym);
    let mut colloquial_aliases = Vec::new();
    for a in raw_aliases {
        if !a.eq_ignore_ascii_case(&spec.autonym)
            && !a.eq_ignore_ascii_case(&display_autonym)
            && !colloquial_aliases.iter().any(|x: &String| x.eq_ignore_ascii_case(a))
        {
            colloquial_aliases.push((*a).to_string());
        }
    }

    ClirLangProfile {
        class,
        display_autonym,
        root_html_lang,
        root_dir,
        native_bcp47,
        native_dir,
        vehicular_bcp47,
        vehicular_slug,
        primary_country_iso2: primary_iso2,
        primary_country_es: country_es,
        primary_country_en: country_en,
        family: family.to_string(),
        vehicular_exonym,
        colloquial_aliases,
        is_class_b_hreflang_eligible,
    }
}

fn lang_geo_meta(lang: &str, iso3: &str) -> (&'static str, &'static str, String) {
    let key = {
        let norm = editorial_core::language_iso639_3_table::normalize_to_iso639_3_key(iso3);
        if norm.is_empty() { iso3.trim() } else { norm }
    };
    let (_, countries, _, _, _, _, _, _, _, fam) =
        editorial_core::language_iso639_3_table::classify_by_iso639_3_primary_key(key);
    let primary_iso2 = countries.split(',').next().unwrap_or("").trim();
    let bridge = ssot_cache()
        .bridges
        .get(&iso3.to_ascii_lowercase())
        .or_else(|| ssot_cache().bridges.get(&lang.to_ascii_lowercase()))
        .cloned()
        .unwrap_or_default();
    (primary_iso2, fam, bridge)
}

/// Topología *Hub-and-Spoke* para vecinos de cada cápsula:
/// enlace #1 fijo al portal vehicular puente + 5 vecinos rankeados por
/// `(mismo país principal > mismo puente vehicular > misma familia lingüística > misma macro-región)`.
pub fn rank_neighbors_for_capsule<'a>(
    spec: &LandingSpec,
    all: &'a [LandingSpec],
) -> Vec<&'a LandingSpec> {
    let ui_hint = crate::seo_landings_i18n::resolve_ui_hint(&spec.lang, &spec.iso3, spec.macro_region_id);
    let bridge_slug = resolve_vehicular_hub_slug(&spec.lang, &spec.iso3, ui_hint);
    let (my_country, my_fam, my_bridge) = lang_geo_meta(&spec.lang, &spec.iso3);

    let mut out: Vec<&'a LandingSpec> = Vec::with_capacity(6);
    if bridge_slug != spec.lang
        && let Some(hub) = all.iter().find(|s| s.lang == bridge_slug)
    {
        out.push(hub);
    }

    let mut scored: Vec<(i32, u64, &str, &'a LandingSpec)> = all
        .iter()
        .filter(|s| s.lang != spec.lang && !out.iter().any(|x| x.lang == s.lang))
        .map(|cand| {
            let (c_country, c_fam, c_bridge) = lang_geo_meta(&cand.lang, &cand.iso3);
            let mut score = 0i32;
            if !my_country.is_empty() && my_country == c_country {
                score += 100;
            }
            if !my_bridge.is_empty() && my_bridge == c_bridge {
                score += 40;
            } else {
                let c_ui = crate::seo_landings_i18n::resolve_ui_hint(&cand.lang, &cand.iso3, cand.macro_region_id);
                if resolve_vehicular_hub_slug(&cand.lang, &cand.iso3, c_ui) == bridge_slug {
                    score += 20;
                }
            }
            if my_fam == c_fam {
                score += 25;
            }
            if cand.macro_region_id == spec.macro_region_id {
                score += 10;
            }
            (score, cand.l1_speakers, cand.lang.as_str(), cand)
        })
        .collect();

    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.cmp(b.2))
    });

    for (_, _, _, cand) in scored {
        if out.len() >= 6 {
            break;
        }
        out.push(cand);
    }
    out
}

/// Retorna hasta `limit` enlaces *(slug, autonym)* conectados a uno de los 8 hubs vehiculares fuertes
/// desde el manifiesto en disco sin inflar el binario.
pub fn collect_spokes_for_hub(hub_slug: &str, limit: usize) -> Vec<(String, String)> {
    if !VEHICULAR_HUBS_8.contains(&hub_slug) || limit == 0 {
        return Vec::new();
    }
    static MANIFEST_ITEMS: OnceLock<Vec<(String, String, String, u64, u8)>> = OnceLock::new();
    let items = MANIFEST_ITEMS.get_or_init(|| {
        let root = editorial_core::language::resolve_workspace_root();
        let raw = fs::read_to_string(root.join("packs/packs_manifest.json")).unwrap_or_default();
        let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap_or(serde_json::Value::Null);
        let mut v = Vec::new();
        if let Some(arr) = parsed.get("packs").and_then(|x| x.as_array()) {
            for p in arr {
                let l = p.get("lang").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
                if l.is_empty() || l == "epo" {
                    continue;
                }
                let raw_iso3 = p.get("iso3").and_then(|x| x.as_str()).unwrap_or("").trim();
                let iso3 = if raw_iso3.is_empty() {
                    let norm = editorial_core::language_iso639_3_table::normalize_to_iso639_3_key(&l);
                    if norm.is_empty() { l.clone() } else { norm.to_string() }
                } else {
                    raw_iso3.to_string()
                };
                let auto = p
                    .get("autonym")
                    .and_then(|x| x.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(l.as_str())
                    .to_string();
                let spk = p.get("l1_speakers").and_then(|x| x.as_u64()).unwrap_or(0);
                let reg = p
                    .get("macro_region_id")
                    .and_then(|x| x.as_u64())
                    .map(|n| n as u8)
                    .unwrap_or_else(|| {
                        editorial_core::language_iso639_3_table::classify_by_iso639_3_primary_key(&iso3).0
                    });
                v.push((l, iso3, auto, spk, reg));
            }
        }
        v
    });

    let ssot = ssot_cache();
    let mut matched: Vec<(bool, u64, String, String)> = items
        .iter()
        .filter(|(lang, _, _, _, _)| lang != hub_slug)
        .filter(|(lang, iso3, _, _, reg)| {
            let ui = crate::seo_landings_i18n::resolve_ui_hint(lang, iso3, *reg);
            resolve_vehicular_hub_slug(lang, iso3, ui) == hub_slug
        })
        .map(|(lang, iso3, auto, spk, _)| {
            let has_explicit_bridge = ssot.bridges.contains_key(&iso3.to_ascii_lowercase())
                || ssot.bridges.contains_key(&lang.to_ascii_lowercase());
            (has_explicit_bridge, *spk, lang.clone(), auto.clone())
        })
        .collect();

    matched.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| a.2.cmp(&b.2))
    });
    matched
        .into_iter()
        .take(limit)
        .map(|(_, _, slug, auto)| (slug, auto))
        .collect()
}

pub fn strip_html_to_visible_text(html: &str) -> String {
    strip_html_blocks(html, false)
}

/// Extrae únicamente contenido editorial principal omitiendo `<header>`, `<nav>` y `<details>`
/// repetitivos (*SpotSigs* / *Boilerpipe*) para huella SimHash de alta señal.
pub fn strip_html_to_main_content_text(html: &str) -> String {
    strip_html_blocks(html, true)
}

fn strip_html_blocks(html: &str, skip_chrome: bool) -> String {
    let mut clean = String::with_capacity(html.len() / 2);
    let lower = html.to_ascii_lowercase();
    let mut i = 0usize;
    let bytes = html.as_bytes();
    let mut skipped_blocks: Vec<(&str, &str)> = vec![("<style", "</style>"), ("<script", "</script>")];
    if skip_chrome {
        skipped_blocks.extend_from_slice(&[
            ("<header", "</header>"),
            ("<nav", "</nav>"),
            ("<details", "</details>"),
        ]);
    }
    'outer: while i < bytes.len() {
        for (open_t, close_t) in &skipped_blocks {
            if lower[i..].starts_with(open_t) {
                if let Some(end) = lower[i..].find(close_t) {
                    i += end + close_t.len();
                    clean.push(' ');
                    continue 'outer;
                }
            }
        }
        if bytes[i] == b'<' {
            if let Some(end) = html[i..].find('>') {
                i += end + 1;
                clean.push(' ');
                continue;
            }
        }
        if let Some(ch) = html[i..].chars().next() {
            clean.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    clean
}

#[inline]
fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    // Mezclador de avalancha SplitMix64 para dispersión uniforme de 64 bits
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    h
}

#[inline]
fn is_combining_mark(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0300..=0x036F
            | 0x0591..=0x05C7
            | 0x064B..=0x065F
            | 0x0670
            | 0x0901..=0x0903
            | 0x093A..=0x094F
            | 0x0981..=0x0983
            | 0x09BC..=0x09CD
            | 0x0B82
            | 0x0BBE..=0x0BCD
            | 0x0C00..=0x0C56
            | 0x0D00..=0x0D4E
            | 0x0E31..=0x0E4E
            | 0x102B..=0x103F
    )
}

pub fn extract_unicode_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() || is_combining_mark(ch) || (ch == '\'' && !cur.is_empty()) {
            for lc in ch.to_lowercase() {
                cur.push(lc);
            }
        } else if !cur.is_empty() {
            push_word_or_char_ngrams(&cur, &mut tokens);
            cur.clear();
        }
    }
    if !cur.is_empty() {
        push_word_or_char_ngrams(&cur, &mut tokens);
    }
    tokens
}

fn push_word_or_char_ngrams(word: &str, out: &mut Vec<String>) {
    let chars: Vec<char> = word.chars().collect();
    if chars.len() >= 12 {
        for win in chars.windows(3) {
            out.push(win.iter().collect());
        }
    } else {
        out.push(word.to_string());
    }
}

/// SimHash de 64 bits consciente de Unicode (letras, marcas combinantes y trigramas CJK/Thai/Myanmar).
/// Devuelve `None` cuando hay `< 4` tokens (evita colisiones falsas a `0x0`, `simhash-unicode`).
pub fn simhash_64_unicode(text: &str) -> Option<u64> {
    let tokens = extract_unicode_tokens(text);
    if tokens.len() < 4 {
        return None;
    }
    let mut acc = [0i32; 64];
    for tok in &tokens {
        let h = fnv1a_64(tok.as_bytes());
        for (bit, slot) in acc.iter_mut().enumerate() {
            if (h >> bit) & 1 == 1 {
                *slot += 1;
            } else {
                *slot -= 1;
            }
        }
    }
    let mut fp = 0u64;
    for (bit, &slot) in acc.iter().enumerate() {
        if slot > 0 {
            fp |= 1u64 << bit;
        }
    }
    Some(fp)
}

#[inline]
pub fn hamming_distance_64(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

pub fn unique_token_ratio(text: &str) -> f64 {
    let tokens = extract_unicode_tokens(text);
    if tokens.is_empty() {
        return 0.0;
    }
    let uniq: BTreeSet<&str> = tokens.iter().map(String::as_str).collect();
    (uniq.len() as f64) / (tokens.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_spec(lang: &str, iso3: &str, autonym: &str, reg: u8, script: &str, quote: &str) -> LandingSpec {
        LandingSpec {
            lang: lang.to_string(),
            iso3: iso3.to_string(),
            autonym: autonym.to_string(),
            english_name: autonym.to_string(),
            translation_name: "Open".to_string(),
            spdx_license: "CC0-1.0".to_string(),
            tier: 1,
            macro_region_id: reg,
            script: script.to_string(),
            l1_speakers: 100_000,
            pack_bytes: 50_000,
            sha256_prefix: "abcdef012345".to_string(),
            books_count: 27,
            verses_count: 7957,
            first_book: "JHN".to_string(),
            first_chapter: 1,
            available_books: vec!["JHN".to_string()],
            excerpts: vec![
                ("JHN.3.16".to_string(), quote.to_string()),
                ("PSA.23.1".to_string(), quote.to_string()),
            ],
        }
    }

    #[test]
    fn classifies_classes_a_b_c_with_cld3_and_rtl_safety() {
        let hat = sample_spec(
            "hat",
            "hat",
            "Kreyòl ayisyen",
            1,
            "Latn",
            "Paske Bondye tèlman renmen lèzòm li bay sèl Pitit li a.",
        );
        let p_hat = resolve_clir_profile(&hat, "fr");
        assert_eq!(p_hat.class, PortalLangClass::CongruentIso1B);
        assert_eq!(p_hat.root_html_lang, "ht");
        assert!(p_hat.is_class_b_hreflang_eligible);
        assert_eq!(p_hat.primary_country_iso2, "HT");
        assert_eq!(p_hat.primary_country_es, "Haití");

        let stp = sample_spec(
            "stp",
            "stp",
            "O'dam",
            1,
            "Latn",
            "Na gu' Dios tiix cham jix io'm tugi'ñia' ja'tkam.",
        );
        let p_stp = resolve_clir_profile(&stp, "es");
        assert_eq!(p_stp.class, PortalLangClass::DiglossicC);
        assert_eq!(p_stp.root_html_lang, "es");
        assert_eq!(p_stp.native_bcp47, "stp");
        assert_eq!(p_stp.primary_country_iso2, "MX");

        let uig = sample_spec(
            "uig",
            "uig",
            "ئۇيغۇرچە",
            5,
            "Arab",
            "چۈنكى خۇدا دۇنيانى شۇ قەدەر سۆيدىكى، ئۆز يالغۇز ئوغلىنى بېرىپ.",
        );
        let p_uig = resolve_clir_profile(&uig, "ru");
        assert_eq!(p_uig.class, PortalLangClass::CongruentIso1B);
        assert_eq!(p_uig.root_html_lang, "ug");
        assert_eq!(p_uig.root_dir, "rtl");
        assert_eq!(p_uig.native_dir, "rtl");

        let hat_en_auto = sample_spec(
            "hat",
            "hat",
            "Haitian",
            1,
            "Latn",
            "Paske Bondye tèlman renmen lèzòm li bay sèl Pitit li a.",
        );
        let p_hat2 = resolve_clir_profile(&hat_en_auto, "fr");
        assert_eq!(p_hat2.display_autonym, "Kreyòl ayisyen");
        assert_eq!(p_hat2.vehicular_exonym, "Créole haïtien");
        assert!(p_hat2.colloquial_aliases.iter().any(|a| a == "Bib la"));

        let pol = sample_spec("pol", "pol", "Polish", 4, "Latn", "Albowiem tak Bóg umiłował świat.");
        assert_eq!(resolve_clir_profile(&pol, "en").display_autonym, "Polski");

        assert!(p_stp.colloquial_aliases.iter().any(|a| a == "Tepehuano del Sur"));

        let es = sample_spec("es", "spa", "Español Siglo XXI", 1, "Latn", "Porque de tal manera amó Dios al mundo.");
        let p_es = resolve_clir_profile(&es, "es");
        assert!(p_es.primary_country_es.is_empty() && p_es.primary_country_en.is_empty());

        let ar = sample_spec("ar", "arb", "العربية", 3, "Arab", "لأنه هكذا أحب الله العالم حتى بذل ابنه الوحيد.");
        let p_ar = resolve_clir_profile(&ar, "ar");
        assert!(p_ar.primary_country_es.is_empty() && p_ar.primary_country_en.is_empty());
    }

    #[test]
    fn simhash_unicode_supports_non_latin_and_separates_siblings() {
        let h_hi = simhash_64_unicode("क्योंकि परमेश्वर ने जगत से ऐसा प्रेम रखा कि अपना एकलौता पुत्र दिया");
        let h_te = simhash_64_unicode("దేవుడు లోకమును ఎంతో ప్రేమించెను కాగా ఆయన తన అద్వితీయ కుమారుని అనుగ్రహించెను");
        assert!(h_hi.is_some() && h_hi.unwrap() != 0);
        assert!(h_te.is_some() && h_te.unwrap() != 0);
        assert!(hamming_distance_64(h_hi.unwrap(), h_te.unwrap()) > 3);
        assert_eq!(simhash_64_unicode("uno dos"), None);
    }

    #[test]
    fn hub_and_spoke_prioritizes_vehicular_bridge_and_country() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = crate::seo_landings::collect_active_landing_specs(&root).expect("active specs");
        let stp = specs.iter().find(|s| s.lang == "stp").expect("stp");
        let nbrs = rank_neighbors_for_capsule(stp, &specs);
        assert!(!nbrs.is_empty());
        assert_eq!(nbrs[0].lang, "es", "stp first neighbor must be vehicular bridge es");
        let spokes_es = collect_spokes_for_hub("es", 10);
        assert!(!spokes_es.is_empty());
    }
}
