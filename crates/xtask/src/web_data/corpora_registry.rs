//! Manifiesto declarativo de ingestión multi-Tier (`obras/biblia/corpora_registry.toml`, `D8-R13`, `SLICE-R13-11`).
//! Valida de forma fail-closed que todo corpus registrado porte licencia abierta redistribuible (`0` `-ND`).

use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

fn default_source_provider() -> String {
    "ebible".to_string()
}

fn default_script_latn() -> String {
    "Latn".to_string()
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct CorporaRegistry {
    pub schema_version: String,
    #[serde(default)]
    pub corpus: Vec<CorporaRegistryEntry>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct CorporaRegistryEntry {
    pub lang_code: String,
    #[serde(default)]
    pub iso639_3: String,
    pub ebible_id: String,
    #[serde(default = "default_source_provider")]
    pub source_provider: String,
    pub tier: u8,
    #[serde(default)]
    pub ot_books: u16,
    #[serde(default)]
    pub nt_books: u16,
    pub expected_books: u16,
    #[serde(default = "default_script_latn")]
    pub script: String,
    pub spdx_license: String,
    #[serde(default)]
    pub spdx_proof_url: String,
    #[serde(default)]
    pub copyright_notice: String,
    #[serde(default)]
    pub translation_name: String,
    #[serde(default)]
    pub publication_year: u16,
    #[serde(default)]
    pub reading_register: String,
    #[serde(default)]
    pub autonym: String,
    pub macro_region_id: u8,
    pub entropy_class: String,
    pub versification_hint: String,
    pub status: String,
    #[serde(default)]
    pub quarantine_reason: String,
}

static RAW_SIL_ISO639_3_LIVING: &str =
    include_str!("../../../../obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv");

/// Mapa oficial completo de códigos `ISO 639-1` (`184` pares) hacia `ISO 639-3` para deduplicación canónica (`D1-TIER`).
pub fn iso639_1_to_3(code: &str) -> Option<&'static str> {
    match code.trim().to_ascii_lowercase().as_str() {
        "aa" => Some("aar"), "ab" => Some("abk"), "ae" => Some("ave"), "af" => Some("afr"),
        "ak" => Some("aka"), "am" => Some("amh"), "an" => Some("arg"), "ar" => Some("arb"),
        "as" => Some("asm"), "av" => Some("ava"), "ay" => Some("aym"), "az" => Some("aze"),
        "ba" => Some("bak"), "be" => Some("bel"), "bg" => Some("bul"), "bh" => Some("bih"),
        "bi" => Some("bis"), "bm" => Some("bam"), "bn" => Some("ben"), "bo" => Some("bod"),
        "br" => Some("bre"), "bs" => Some("bos"), "ca" => Some("cat"), "ce" => Some("che"),
        "ch" => Some("cha"), "co" => Some("cos"), "cr" => Some("cre"), "cs" => Some("ces"),
        "cu" => Some("chu"), "cv" => Some("chv"), "cy" => Some("cym"), "da" => Some("dan"),
        "de" => Some("deu"), "dv" => Some("div"), "dz" => Some("dzo"), "ee" => Some("ewe"),
        "el" => Some("ell"), "en" => Some("eng"), "eo" => Some("epo"), "es" => Some("spa"),
        "et" => Some("est"), "eu" => Some("eus"), "fa" => Some("pes"), "ff" => Some("ful"),
        "fi" => Some("fin"), "fj" => Some("fij"), "fo" => Some("fao"), "fr" => Some("fra"),
        "fy" => Some("fry"), "ga" => Some("gle"), "gd" => Some("gla"), "gl" => Some("glg"),
        "gn" => Some("grn"), "gu" => Some("guj"), "gv" => Some("glv"), "ha" => Some("hau"),
        "he" => Some("heb"), "hi" => Some("hin"), "ho" => Some("hmo"), "hr" => Some("hrv"),
        "ht" => Some("hat"), "hu" => Some("hun"), "hy" => Some("hye"), "hz" => Some("her"),
        "ia" => Some("ina"), "id" => Some("ind"), "ie" => Some("ile"), "ig" => Some("ibo"),
        "ii" => Some("iii"), "ik" => Some("ipk"), "io" => Some("ido"), "is" => Some("isl"),
        "it" => Some("ita"), "iu" => Some("iku"), "ja" => Some("jpn"), "jv" => Some("jav"),
        "ka" => Some("kat"), "kg" => Some("kon"), "ki" => Some("kik"), "kj" => Some("kua"),
        "kk" => Some("kaz"), "kl" => Some("kal"), "km" => Some("khm"), "kn" => Some("kan"),
        "ko" => Some("kor"), "kr" => Some("kau"), "ks" => Some("kas"), "ku" => Some("kur"),
        "kv" => Some("kom"), "kw" => Some("cor"), "ky" => Some("kir"), "la" => Some("lat"),
        "lb" => Some("ltz"), "lg" => Some("lug"), "li" => Some("lim"), "ln" => Some("lin"),
        "lo" => Some("lao"), "lt" => Some("lit"), "lu" => Some("lub"), "lv" => Some("lav"),
        "mg" => Some("mlg"), "mh" => Some("mah"), "mi" => Some("mri"), "mk" => Some("mkd"),
        "ml" => Some("mal"), "mn" => Some("mon"), "mr" => Some("mar"), "ms" => Some("msa"),
        "mt" => Some("mlt"), "my" => Some("mya"), "na" => Some("nau"), "nb" => Some("nob"),
        "nd" => Some("nde"), "ne" => Some("nep"), "ng" => Some("ndo"), "nl" => Some("nld"),
        "nn" => Some("nno"), "no" => Some("nor"), "nr" => Some("nbl"), "nv" => Some("nav"),
        "ny" => Some("nya"), "oc" => Some("oci"), "oj" => Some("oji"), "om" => Some("orm"),
        "or" => Some("ori"), "os" => Some("oss"), "pa" => Some("pan"), "pi" => Some("pli"),
        "pl" => Some("pol"), "ps" => Some("pus"), "pt" => Some("por"), "qu" => Some("que"),
        "rm" => Some("roh"), "rn" => Some("run"), "ro" => Some("ron"), "ru" => Some("rus"),
        "rw" => Some("kin"), "sa" => Some("san"), "sc" => Some("srd"), "sd" => Some("snd"),
        "se" => Some("sme"), "sg" => Some("sag"), "si" => Some("sin"), "sk" => Some("slk"),
        "sl" => Some("slv"), "sm" => Some("smo"), "sn" => Some("sna"), "so" => Some("som"),
        "sq" => Some("sqi"), "sr" => Some("srp"), "ss" => Some("ssw"), "st" => Some("sot"),
        "su" => Some("sun"), "sv" => Some("swe"), "sw" => Some("swh"), "ta" => Some("tam"),
        "te" => Some("tel"), "tg" => Some("tgk"), "th" => Some("tha"), "ti" => Some("tir"),
        "tk" => Some("tuk"), "tl" => Some("tgl"), "tn" => Some("tsn"), "to" => Some("ton"),
        "tr" => Some("tur"), "ts" => Some("tso"), "tt" => Some("tat"), "tw" => Some("twi"),
        "ty" => Some("tah"), "ug" => Some("uig"), "uk" => Some("ukr"), "ur" => Some("urd"),
        "uz" => Some("uzb"), "ve" => Some("ven"), "vi" => Some("vie"), "vo" => Some("vol"),
        "wa" => Some("wln"), "wo" => Some("wol"), "xh" => Some("xho"), "yi" => Some("yid"),
        "yo" => Some("yor"), "za" => Some("zha"), "zh" | "zh-hans" | "zh-hant" => Some("cmn"),
        "zu" => Some("zul"),
        _ => None,
    }
}

/// Resuelve cualquier `lang_code` (`es`, `zh-Hans`, `pt-br`, `spa`, `stp`) hacia su código `ISO 639-3` canónico (`D1-TIER`).
pub fn canonical_iso639_3(lang_code: &str) -> String {
    let lc = lang_code.trim().to_ascii_lowercase();
    if let Some(mapped) = iso639_1_to_3(&lc) {
        return mapped.to_string();
    }
    if let Some((head, _)) = lc.split_once('-')
        && let Some(mapped) = iso639_1_to_3(head)
    {
        return mapped.to_string();
    }
    lc
}

fn living_iso639_3_families() -> &'static HashMap<&'static str, &'static str> {
    static LIVING_MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    LIVING_MAP.get_or_init(|| {
        let mut map = HashMap::with_capacity(7500);
        for line in RAW_SIL_ISO639_3_LIVING.lines().skip(1) {
            let mut cols = line.split('\t');
            let Some(iso) = cols.next().map(str::trim) else {
                continue;
            };
            let _name = cols.next();
            let _scope = cols.next();
            let Some(ltype) = cols.next().map(str::trim) else {
                continue;
            };
            let _countries = cols.next();
            let _script = cols.next();
            let family = cols.next().map(str::trim).unwrap_or("Unclassified");
            let is_living_override = matches!(iso, "esy" | "nqo");
            if matches!(
                iso,
                "grc" | "hbo" | "lat" | "got" | "akk" | "sux" | "epo" | "tlh" | "vol"
                    | "egy" | "cop" | "chu" | "ave" | "peo" | "hit" | "uga" | "syc"
                    | "arc" | "ido" | "ina" | "ile" | "jbo" | "ldn"
            ) {
                continue;
            }
            if !is_living_override && !matches!(ltype, "living" | "glottolog_full") {
                continue;
            }
            if !is_living_override && family.eq_ignore_ascii_case("Artificial Language") {
                continue;
            }
            if iso.len() == 3 {
                map.insert(iso, family);
            }
        }
        map
    })
}

/// Verifica que un código `ISO 639-3` sea una lengua humana viva real en `iso639_3_living_7164.tsv` (`D2-TIER`).
pub fn is_living_iso639_3(iso639_3: &str) -> bool {
    let norm = iso639_3.trim().to_ascii_lowercase();
    living_iso639_3_families().contains_key(norm.as_str())
}

/// Devuelve la familia lingüística SIL/Glottolog para una lengua viva (`A07`, `B01`, `B08`).
pub fn sil_language_family(iso639_3: &str) -> Option<&'static str> {
    let norm = iso639_3.trim().to_ascii_lowercase();
    living_iso639_3_families().get(norm.as_str()).copied()
}

/// Devuelve el nombre de referencia SIL/ISO 639-3 (columna `Ref_Name`) para una lengua viva.
pub fn sil_language_name(iso639_3: &str) -> Option<&'static str> {
    static NAMES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let map = NAMES.get_or_init(|| {
        let mut m = HashMap::with_capacity(7500);
        for line in RAW_SIL_ISO639_3_LIVING.lines().skip(1) {
            let mut cols = line.split('\t');
            let Some(iso) = cols.next().map(str::trim) else {
                continue;
            };
            let Some(name) = cols.next().map(str::trim) else {
                continue;
            };
            if iso.len() == 3 && !name.is_empty() {
                m.insert(iso, name);
            }
        }
        m
    });
    let norm = iso639_3.trim().to_ascii_lowercase();
    map.get(norm.as_str()).copied()
}

/// Nombre legible humano para el selector de corpus (autónimo curado o nombre SIL `ISO 639-3`).
pub fn display_name_for_corpus(lang_code: &str, iso639_3: &str) -> String {
    match lang_code.trim().to_ascii_lowercase().as_str() {
        "es" => "Español Siglo XXI".to_string(),
        "en" => "English".to_string(),
        "he" => "עברית WLC+Delitzsch".to_string(),
        "grc" => "Ἑλληνική LXX+SRGNT".to_string(),
        "zh-hans" => "简体中文".to_string(),
        "zh-hant" => "繁體中文".to_string(),
        "ukr" => "Українська".to_string(),
        "hau" => "Hausa".to_string(),
        "stp" => "O'dam Tepehuano".to_string(),
        "arp" => "Hinónoʼeitíít · Arapaho".to_string(),
        "bre" => "Brezhoneg".to_string(),
        "cha" => "Finuʼ Chamorro".to_string(),
        "ron" => "Română".to_string(),
        "ces" => "Čeština".to_string(),
        "vie" => "Tiếng Việt".to_string(),
        "tha" => "ไทย".to_string(),
        "yor" => "Yorùbá".to_string(),
        "mya" => "မြန်မာ".to_string(),
        "hrv" => "Hrvatski".to_string(),
        "fr" => "Français".to_string(),
        "de" => "Deutsch".to_string(),
        "pt" => "Português".to_string(),
        "ru" => "Русский".to_string(),
        "ar" => "العربية".to_string(),
        "fa" => "فارسی".to_string(),
        "ja" => "日本語".to_string(),
        "ko" => "한국어".to_string(),
        "hi" => "हिन्दी".to_string(),
        "ta" => "தமிழ்".to_string(),
        "te" => "తెలుగు".to_string(),
        "bn" => "বাংলা".to_string(),
        "srp" => "Српски".to_string(),
        _ => {
            let canon = if iso639_3.trim().is_empty() {
                canonical_iso639_3(lang_code)
            } else {
                iso639_3.trim().to_ascii_lowercase()
            };
            sil_language_name(&canon)
                .map(str::to_string)
                .unwrap_or_else(|| lang_code.trim().to_uppercase())
        }
    }
}

/// Compuerta legal SPDX fail-closed (`D8-R13`): rechaza cualquier `-ND`, `-NC`, `All Rights Reserved` o licencia desconocida.
pub fn is_open_redistributable_spdx(raw_license: &str) -> bool {
    let norm = raw_license.trim().to_ascii_uppercase();
    if norm.is_empty()
        || norm.contains("-ND")
        || norm.contains("-NC")
        || norm.contains("NONCOMMERCIAL")
        || norm.contains("NODERIVS")
        || norm.contains("NO DERIV")
        || norm.contains("ALL RIGHTS RESERVED")
    {
        return false;
    }
    matches!(
        norm.as_str(),
        "CC0-1.0"
            | "PD"
            | "PUBLIC-DOMAIN"
            | "PUBLIC DOMAIN"
            | "CC-BY-3.0"
            | "CC-BY-4.0"
            | "CC-BY-SA-3.0"
            | "CC-BY-SA-4.0"
    )
}

pub fn parse_and_validate_corpora_registry_str(raw: &str) -> Result<CorporaRegistry, String> {
    let registry: CorporaRegistry = toml::from_str(raw)
        .map_err(|e| format!("Failed parsing obras/biblia/corpora_registry.toml: {e}"))?;
    if registry.corpus.is_empty() {
        return Err("corpora_registry.toml must contain at least 1 [[corpus]] entry".to_string());
    }
    let mut seen_langs = BTreeSet::new();
    let mut seen_iso_keys = BTreeSet::new();
    for entry in &registry.corpus {
        if entry.lang_code.trim().is_empty() || entry.ebible_id.trim().is_empty() {
            return Err("corpora_registry entry has empty lang_code or ebible_id".to_string());
        }
        if !seen_langs.insert(entry.lang_code.trim().to_string()) {
            return Err(format!(
                "Duplicate lang_code '{}' in corpora_registry.toml",
                entry.lang_code
            ));
        }
        let iso3 = entry.iso639_3.trim().to_ascii_lowercase();
        if iso3.len() != 3 || !iso3.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err(format!(
                "Invalid or missing iso639_3 '{}' for '{}'",
                entry.iso639_3, entry.lang_code
            ));
        }
        let cjk_variant = if iso3 == "cmn" {
            if entry.script.trim().eq_ignore_ascii_case("hant") {
                "Hant".to_string()
            } else {
                "Hans".to_string()
            }
        } else {
            String::new()
        };
        if !seen_iso_keys.insert((entry.tier == 0, iso3.clone(), cjk_variant)) {
            return Err(format!(
                "Duplicate canonical iso639_3 '{}' in corpora_registry.toml (entry '{}')",
                iso3, entry.lang_code
            ));
        }
        if !matches!(
            entry.source_provider.as_str(),
            "local" | "ebible" | "door43" | "openbible" | "fetch_bible"
        ) {
            return Err(format!(
                "Invalid source_provider '{}' for '{}' (expected local|ebible|door43|openbible|fetch_bible)",
                entry.source_provider, entry.lang_code
            ));
        }
        if entry.tier > 4 {
            return Err(format!(
                "Invalid tier '{}' for '{}' (expected 0..=4)",
                entry.tier, entry.lang_code
            ));
        }
        if entry.tier > 0 && !is_living_iso639_3(&iso3) {
            return Err(format!(
                "D2-TIER rejected non-living or artificial language '{}' (iso639_3='{}')",
                entry.lang_code, iso3
            ));
        }
        if entry.ot_books.saturating_add(entry.nt_books) != entry.expected_books {
            return Err(format!(
                "ot_books ({}) + nt_books ({}) != expected_books ({}) for '{}'",
                entry.ot_books, entry.nt_books, entry.expected_books, entry.lang_code
            ));
        }
        let expected_tier_valid = match entry.tier {
            0 => matches!(entry.lang_code.as_str(), "he" | "grc") && entry.ot_books == 39 && entry.nt_books == 27,
            1 => entry.ot_books == 39 && entry.nt_books == 27,
            2 => entry.nt_books == 27 && entry.ot_books < 39,
            3 => entry.nt_books < 27 && entry.expected_books >= 1,
            4 => entry.expected_books == 0,
            _ => false,
        };
        if !expected_tier_valid {
            return Err(format!(
                "D3-TIER book/tier mismatch for '{}': tier={}, ot_books={}, nt_books={}, expected_books={}",
                entry.lang_code, entry.tier, entry.ot_books, entry.nt_books, entry.expected_books
            ));
        }
        if !(1..=12).contains(&entry.macro_region_id) {
            return Err(format!(
                "Invalid macro_region_id '{}' for '{}' (expected 1..=12)",
                entry.macro_region_id, entry.lang_code
            ));
        }
        if !is_open_redistributable_spdx(&entry.spdx_license) {
            return Err(format!(
                "SPDX legal gate rejected non-redistributable license '{}' for '{}'",
                entry.spdx_license, entry.lang_code
            ));
        }
        if crate::invariants::LanguageFamilyEntropyClass::from_label(&entry.entropy_class).is_none()
        {
            return Err(format!(
                "Unknown entropy_class '{}' for '{}'",
                entry.entropy_class, entry.lang_code
            ));
        }
        if !matches!(
            entry.status.as_str(),
            "active" | "queued" | "quarantined" | "archaic_hold"
        ) {
            return Err(format!(
                "Invalid status '{}' for '{}' (expected active|queued|quarantined|archaic_hold)",
                entry.status, entry.lang_code
            ));
        }
        if entry.status == "quarantined" && entry.quarantine_reason.trim().is_empty() {
            return Err(format!(
                "Quarantined entry '{}' must record non-empty quarantine_reason",
                entry.lang_code
            ));
        }
    }
    Ok(registry)
}

/// Valida de forma fail-closed que todo corpus `active` del registro de producción porte
/// `spdx_proof_url` http(s) y `copyright_notice` (atribución upstream).
pub fn validate_production_active_attributions(registry: &CorporaRegistry) -> Result<(), String> {
    for entry in &registry.corpus {
        if entry.status == "active" {
            let proof = entry.spdx_proof_url.trim();
            if proof.is_empty() || !(proof.starts_with("https://") || proof.starts_with("http://")) {
                return Err(format!(
                    "Active entry '{}' must carry a verified http(s) spdx_proof_url",
                    entry.lang_code
                ));
            }
            if entry.copyright_notice.trim().is_empty() {
                return Err(format!(
                    "Active entry '{}' must carry a non-empty copyright_notice (upstream attribution)",
                    entry.lang_code
                ));
            }
        }
    }
    Ok(())
}

pub fn load_and_validate_corpora_registry(workspace_root: &Path) -> Result<CorporaRegistry, String> {
    let path = workspace_root.join("obras/biblia/corpora_registry.toml");
    let raw = fs::read_to_string(&path)
        .map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    parse_and_validate_corpora_registry_str(&raw)
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
pub struct QuarantineEntry {
    pub lang_code: String,
    pub ebible_id: String,
    pub tier: u8,
    pub reason: String,
}

#[derive(Debug, Clone, Default, serde::Serialize, PartialEq, Eq)]
pub struct QuarantineReport {
    pub total_attempted: usize,
    pub active_succeeded: usize,
    pub quarantined: Vec<QuarantineEntry>,
}

#[cfg(test)]
pub fn active_ebible_bundles_for_tier(
    registry: &CorporaRegistry,
    tier: u8,
) -> Vec<(&str, &str)> {
    registry
        .corpus
        .iter()
        .filter(|e| e.status == "active" && e.tier == tier)
        .map(|e| (e.lang_code.as_str(), e.ebible_id.as_str()))
        .collect()
}

pub fn active_ebible_entries_for_tier(
    registry: &CorporaRegistry,
    tier: u8,
) -> Vec<&CorporaRegistryEntry> {
    registry
        .corpus
        .iter()
        .filter(|e| {
            e.status == "active"
                && e.tier == tier
                && !matches!(e.lang_code.as_str(), "es" | "en" | "he" | "grc" | "stp")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn workspace_root() -> std::path::PathBuf {
        editorial_core::language::resolve_workspace_root()
    }

    #[test]
    fn test_spdx_gate_rejects_nd_and_unverified() {
        assert!(is_open_redistributable_spdx("CC0-1.0"));
        assert!(is_open_redistributable_spdx("PD"));
        assert!(is_open_redistributable_spdx("CC-BY-4.0"));
        assert!(is_open_redistributable_spdx("CC-BY-SA-4.0"));

        assert!(!is_open_redistributable_spdx("CC-BY-NC-ND-4.0"));
        assert!(!is_open_redistributable_spdx("CC-BY-NC-4.0"));
        assert!(!is_open_redistributable_spdx("CC-BY-NC-SA-4.0"));
        assert!(!is_open_redistributable_spdx("CC-BY-ND-4.0"));
        assert!(!is_open_redistributable_spdx("All Rights Reserved"));
        assert!(!is_open_redistributable_spdx(""));

        let root = workspace_root();
        let raw = fs::read_to_string(root.join("obras/biblia/corpora_registry.toml")).unwrap();
        let poisoned = raw.replacen("spdx_license       = \"CC-BY-4.0\"", "spdx_license       = \"CC-BY-NC-ND-4.0\"", 1);
        assert!(
            parse_and_validate_corpora_registry_str(&poisoned).is_err(),
            "-ND license must fail closed during registry validation"
        );
        let no_proof = raw.replacen(
            "spdx_proof_url     = \"https://ebible.org/engbsb/copr.htm\"",
            "spdx_proof_url     = \"\"",
            1,
        );
        let reg_no_proof = parse_and_validate_corpora_registry_str(&no_proof).unwrap();
        assert!(
            validate_production_active_attributions(&reg_no_proof).is_err(),
            "active entry without spdx_proof_url must fail closed"
        );
        let no_notice = raw.replacen(
            "copyright_notice   = \"Berean Standard Bible (Public Domain / CC0-1.0, berean.bible)\"",
            "copyright_notice   = \"\"",
            1,
        );
        let reg_no_notice = parse_and_validate_corpora_registry_str(&no_notice).unwrap();
        assert!(
            validate_production_active_attributions(&reg_no_notice).is_err(),
            "active entry without copyright_notice must fail closed"
        );
    }

    #[test]
    fn test_registry_is_living_deduped_and_matches_manifest() {
        let root = workspace_root();
        let registry = load_and_validate_corpora_registry(&root)
            .expect("corpora_registry.toml must load cleanly");
        validate_production_active_attributions(&registry)
            .expect("all active production entries must carry spdx_proof_url and copyright_notice");
        let active_langs: BTreeSet<String> = registry
            .corpus
            .iter()
            .filter(|e| e.status == "active")
            .map(|e| e.lang_code.clone())
            .collect();

        assert!(!active_langs.contains("epo"), "epo must be purged from active registry");
        for entry in &registry.corpus {
            if entry.tier > 0 {
                assert!(
                    is_living_iso639_3(&entry.iso639_3),
                    "Non-living iso639_3 '{}' in entry '{}'",
                    entry.iso639_3,
                    entry.lang_code
                );
            }
            if entry.status == "active" {
                assert!(
                    root.join(format!("packs/{}.ekpack", entry.lang_code)).exists(),
                    "Missing sealed .ekpack on disk for active entry '{}'",
                    entry.lang_code
                );
            }
        }

        assert!(active_langs.len() >= 27);
        let t0 = active_ebible_bundles_for_tier(&registry, 0).len();
        let t1 = active_ebible_bundles_for_tier(&registry, 1).len();
        let t2 = active_ebible_bundles_for_tier(&registry, 2).len();
        let t3 = active_ebible_bundles_for_tier(&registry, 3).len();
        assert_eq!(t0, 2);
        assert!(t1 >= 21);
        assert!(t2 >= 1);
        assert!(t3 >= 3);
        assert_eq!(active_langs.len(), t0 + t1 + t2 + t3);
    }

    #[test]
    fn test_registry_rejects_dead_artificial_and_iso_duplicates() {
        assert!(is_living_iso639_3("spa"));
        assert!(is_living_iso639_3("pol"));
        assert!(!is_living_iso639_3("epo"));
        assert!(!is_living_iso639_3("lat"));
        assert!(!is_living_iso639_3("hbo"));
        assert!(!is_living_iso639_3("dif"));
        assert!(!is_living_iso639_3("awk"));

        let root = workspace_root();
        let base = fs::read_to_string(root.join("obras/biblia/corpora_registry.toml")).unwrap();

        let with_epo = format!(
            "{base}\n[[corpus]]\nlang_code = \"epo\"\niso639_3 = \"epo\"\nebible_id = \"epo\"\nsource_provider = \"ebible\"\ntier = 1\not_books = 39\nnt_books = 27\nexpected_books = 66\nscript = \"Latn\"\nspdx_license = \"PD\"\nmacro_region_id = 3\nentropy_class = \"IndoEuropeanAlphabetic\"\nversification_hint = \"eng\"\nstatus = \"queued\"\n"
        );
        assert!(parse_and_validate_corpora_registry_str(&with_epo).is_err());

        let with_dup_spa = format!(
            "{base}\n[[corpus]]\nlang_code = \"spa\"\niso639_3 = \"spa\"\nebible_id = \"spabes\"\nsource_provider = \"ebible\"\ntier = 1\not_books = 39\nnt_books = 27\nexpected_books = 66\nscript = \"Latn\"\nspdx_license = \"PD\"\nmacro_region_id = 1\nentropy_class = \"IndoEuropeanAlphabetic\"\nversification_hint = \"eng\"\nstatus = \"queued\"\n"
        );
        assert!(parse_and_validate_corpora_registry_str(&with_dup_spa).is_err());

        let bad_hrv_tier = format!(
            "{base}\n[[corpus]]\nlang_code = \"pol\"\niso639_3 = \"pol\"\nebible_id = \"pol65\"\nsource_provider = \"ebible\"\ntier = 1\not_books = 38\nnt_books = 27\nexpected_books = 65\nscript = \"Latn\"\nspdx_license = \"PD\"\nmacro_region_id = 4\nentropy_class = \"IndoEuropeanAlphabetic\"\nversification_hint = \"eng\"\nstatus = \"queued\"\n"
        );
        assert!(parse_and_validate_corpora_registry_str(&bad_hrv_tier).is_err());
    }

    #[test]
    fn test_tier0_he_coexists_with_living_heb() {
        let root = workspace_root();
        let base = fs::read_to_string(root.join("obras/biblia/corpora_registry.toml")).unwrap();
        let parsed = parse_and_validate_corpora_registry_str(&base)
            .expect("corpora_registry.toml debe permitir he Tier 0 y heb vivo coexistiendo");
        assert!(parsed.corpus.iter().any(|e| e.lang_code == "he" && e.tier == 0 && e.iso639_3 == "heb"));
        assert!(parsed.corpus.iter().any(|e| e.lang_code == "heb" && e.tier >= 1 && e.iso639_3 == "heb"));

        let dup_living_heb = format!(
            "{base}\n[[corpus]]\nlang_code = \"heb2\"\niso639_3 = \"heb\"\nebible_id = \"hebsg\"\nsource_provider = \"ebible\"\ntier = 2\not_books = 0\nnt_books = 27\nexpected_books = 27\nscript = \"Hebr\"\nspdx_license = \"PD\"\nmacro_region_id = 6\nentropy_class = \"SemiticAbjad\"\nversification_hint = \"eng\"\nstatus = \"active\"\n"
        );
        assert!(parse_and_validate_corpora_registry_str(&dup_living_heb).is_err());
    }
}
