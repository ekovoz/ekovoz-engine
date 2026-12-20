//! Contrato Editorial Único (SSOT) para PDFs compartidos de Ekovoz y Archive.org (`D2-PDF`, `D3-PDF`, `D8-PDF`, `D9-PDF`, `D10-PDF`).
//!
//! Centraliza:
//! - Clasificación honesta de alcance (`FullBible`, `NewTestament`, `ScripturePortions`).
//! - Geometría foveal y cinemática de barrido de retorno acoplada (`Legge CPS` + `Inglis`).
//! - Cascada determinista de nombres de libro en 3 niveles (`0` códigos OSIS crudos).
//! - Metadatos PDF `/Info`, licenciamiento `SPDX` y colofón legal/portal canónico.

use editorial_core::bible::resolve_book_by_code_or_alias;
use editorial_core::language::normalize_iso15924_script;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusScope {
    FullBible,
    NewTestament,
    ScripturePortions,
}

impl CorpusScope {
    pub fn classify(books_count: usize) -> Self {
        if books_count >= 66 {
            Self::FullBible
        } else if books_count >= 27 {
            Self::NewTestament
        } else {
            Self::ScripturePortions
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            Self::FullBible => "Biblia Completa",
            Self::NewTestament => "Nuevo Testamento",
            Self::ScripturePortions => "Porciones de las Escrituras",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            Self::FullBible => "Complete Bible",
            Self::NewTestament => "New Testament",
            Self::ScripturePortions => "Scripture Portions",
        }
    }
}

/// Geometría foveal acoplada al script (`Vol. 03` & `Vol. 06`):
/// garantiza `1.96 * 0.0192 * col_width_max_mm <= font_pt * 0.35278 * leading_ratio`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FovealScriptLayout {
    pub columns: u8,
    pub font_pt: f64,
    pub leading_ratio: f64,
    pub col_width_max_mm: f64,
    pub gutter_mm: f64,
    pub spine_mm: f64,
    pub outer_mm: f64,
    pub top_bottom_mm: f64,
    pub is_rtl: bool,
}

impl FovealScriptLayout {
    pub fn for_script(script_iso15924: &str, lang_code: &str, large_print: bool) -> Self {
        let norm = normalize_iso15924_script(script_iso15924, lang_code);
        let is_rtl = matches!(norm, "Arab" | "Aran" | "Hebr" | "Syrc" | "Thaa");
        let spine_mm = 20.0;
        let outer_mm = 12.0;
        let top_bottom_mm = 14.0;

        if large_print || norm == "Aran" {
            return Self {
                columns: 1,
                font_pt: 11.0,
                leading_ratio: if norm == "Aran" { 1.68 } else { 1.48 },
                col_width_max_mm: 135.0,
                gutter_mm: 0.0,
                spine_mm,
                outer_mm,
                top_bottom_mm,
                is_rtl,
            };
        }

        if norm == "Tibt" {
            return Self {
                columns: 1,
                font_pt: 11.0,
                leading_ratio: 1.48,
                col_width_max_mm: 135.0,
                gutter_mm: 0.0,
                spine_mm,
                outer_mm,
                top_bottom_mm,
                is_rtl: false,
            };
        }

        let (font_pt, leading_ratio) = match norm {
            "Arab" | "Syrc" | "Hebr" => (9.0, 1.32),
            "Mymr" | "Khmr" => (8.8, 1.40),
            "Deva" | "Beng" | "Guru" | "Gujr" | "Orya" | "Taml" | "Telu" | "Knda" | "Mlym"
            | "Sinh" | "Thai" | "Laoo" => (8.8, 1.32),
            "Hans" | "Hant" | "Jpan" | "Kore" => (8.8, 1.28),
            _ => (8.6, 1.25),
        };

        Self {
            columns: 2,
            font_pt,
            leading_ratio,
            col_width_max_mm: 86.5,
            gutter_mm: 5.0,
            spine_mm,
            outer_mm,
            top_bottom_mm,
            is_rtl,
        }
    }
}

#[cfg(test)]
impl FovealScriptLayout {
    fn leading_mm(self) -> f64 {
        self.font_pt * 0.352_78 * self.leading_ratio
    }

    fn return_sweep_95_mm(self) -> f64 {
        1.96 * 0.0192 * self.col_width_max_mm
    }
}

/// Resuelve nombre humano de libro en cascada determinista de 3 niveles (`0` OSIS crudo en salida final).
pub fn resolve_book_title_3_tier(
    workspace_root: &Path,
    lang_code: &str,
    book_usfm: &str,
) -> String {
    let code_upper = book_usfm.trim().to_ascii_uppercase();
    let lang_norm = lang_code.trim();

    let json_path = workspace_root
        .join("web/data/book_names")
        .join(format!("{lang_norm}.json"));
    if let Ok(raw) = fs::read_to_string(&json_path)
        && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw)
        && let Some(books) = parsed["books"].as_array()
    {
        for entry in books {
            if entry["code"]
                .as_str()
                .is_some_and(|c| c.eq_ignore_ascii_case(&code_upper))
                && let Some(name) = entry["name"].as_str()
            {
                let trimmed = name.trim();
                if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case(&code_upper) {
                    return trimmed.to_string();
                }
            }
        }
    }

    if let Some(entry) = resolve_book_by_code_or_alias(&code_upper) {
        let lower = lang_norm.to_ascii_lowercase();
        return match lower.as_str() {
            "es" | "spa" => entry.es_name.to_string(),
            "en" | "eng" => entry.en_name.to_string(),
            "he" | "heb" | "hbo" => entry.he_name.to_string(),
            "ar" | "arb" => entry.ar_name.to_string(),
            "ja" | "jpn" => entry.ja_name.to_string(),
            "hi" | "hin" => entry.hi_name.to_string(),
            "stp" => {
                if entry.is_eponymous {
                    entry.stp_nsm_gloss.to_string()
                } else {
                    format!("{} ({})", entry.stp_nsm_gloss, entry.es_name)
                }
            }
            _ => entry.en_name.to_string(),
        };
    }

    "Scripture".to_string()
}

pub fn load_book_title_map_for_lang(
    workspace_root: &Path,
    lang_code: &str,
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let json_path = workspace_root
        .join("web/data/book_names")
        .join(format!("{}.json", lang_code.trim()));
    if let Ok(raw) = fs::read_to_string(&json_path)
        && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw)
        && let Some(books) = parsed["books"].as_array()
    {
        for b in books {
            if let (Some(c), Some(n)) = (b["code"].as_str(), b["name"].as_str()) {
                let name = n.trim();
                if !name.is_empty() {
                    map.insert(c.to_ascii_uppercase(), name.to_string());
                }
            }
        }
    }
    map
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorialPdfMeta {
    pub lang_code: String,
    pub autonym: String,
    pub english_name: String,
    pub script_iso15924: String,
    pub is_rtl: bool,
    pub books_count: usize,
    pub verses_count: usize,
    pub scope: CorpusScope,
    pub translation_name: String,
    pub spdx_license: String,
    pub spdx_proof_url: String,
    pub canonical_portal_url: String,
}

impl EditorialPdfMeta {
    pub fn from_workspace_manifests(
        workspace_root: &Path,
        lang_code: &str,
        books_count: usize,
        verses_count: usize,
    ) -> Self {
        let lang = lang_code.trim().to_string();
        let mut autonym = lang.clone();
        let mut english_name = String::new();
        let mut raw_script = String::new();
        let mut translation_name = String::new();
        let mut spdx_license = String::from("CC-BY-SA-4.0");
        let mut spdx_proof_url = String::new();

        if let Ok(raw) = fs::read_to_string(workspace_root.join("packs/packs_manifest.json"))
            && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(arr) = parsed["packs"].as_array()
            && let Some(found) = arr.iter().find(|p| p["lang"].as_str() == Some(lang.as_str()))
        {
            if let Some(v) = found["autonym"].as_str().filter(|s| !s.trim().is_empty()) {
                autonym = v.trim().to_string();
            }
            if let Some(v) = found["name"].as_str().filter(|s| !s.trim().is_empty()) {
                english_name = v.trim().to_string();
            }
            if let Some(v) = found["script"].as_str() {
                raw_script = v.trim().to_string();
            }
            if let Some(v) = found["translationName"].as_str().filter(|s| !s.trim().is_empty()) {
                translation_name = v.trim().to_string();
            }
            if let Some(v) = found["spdxLicense"].as_str().filter(|s| !s.trim().is_empty()) {
                spdx_license = v.trim().to_string();
            }
            if let Some(v) = found["spdxProofUrl"].as_str().filter(|s| !s.trim().is_empty()) {
                spdx_proof_url = v.trim().to_string();
            }
        }

        if (translation_name.is_empty() || autonym == lang)
            && let Ok(raw) =
                fs::read_to_string(workspace_root.join("web/data/offline_packs_catalog.json"))
            && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(arr) = parsed["packs"].as_array()
            && let Some(found) = arr.iter().find(|p| p["lang"].as_str() == Some(lang.as_str()))
        {
            if autonym == lang
                && let Some(v) = found["autonym"].as_str().filter(|s| !s.trim().is_empty())
            {
                autonym = v.trim().to_string();
            }
            if translation_name.is_empty()
                && let Some(v) = found["translationName"].as_str().filter(|s| !s.trim().is_empty())
            {
                translation_name = v.trim().to_string();
            }
            if spdx_license.is_empty()
                && let Some(v) = found["spdxLicense"].as_str().filter(|s| !s.trim().is_empty())
            {
                spdx_license = v.trim().to_string();
            }
        }

        if translation_name.is_empty() {
            translation_name = format!("{} Open Edition", autonym);
        }

        let script_iso15924 = normalize_iso15924_script(&raw_script, &lang).to_string();
        let is_rtl = matches!(
            script_iso15924.as_str(),
            "Arab" | "Aran" | "Hebr" | "Syrc" | "Thaa"
        );
        let scope = CorpusScope::classify(books_count);
        let canonical_portal_url = format!("https://ekovoz.github.io/pdf/{}/", lang);

        Self {
            lang_code: lang,
            autonym,
            english_name,
            script_iso15924,
            is_rtl,
            books_count,
            verses_count,
            scope,
            translation_name,
            spdx_license,
            spdx_proof_url,
            canonical_portal_url,
        }
    }

    pub fn spdx_license_url(&self) -> String {
        match self.spdx_license.as_str() {
            "CC-BY-SA-4.0" => "https://creativecommons.org/licenses/by-sa/4.0/".to_string(),
            "CC-BY-4.0" => "https://creativecommons.org/licenses/by/4.0/".to_string(),
            "CC-BY-3.0" => "https://creativecommons.org/licenses/by/3.0/".to_string(),
            "CC0-1.0" => "https://creativecommons.org/publicdomain/zero/1.0/".to_string(),
            "PD" => "https://creativecommons.org/publicdomain/mark/1.0/".to_string(),
            other => format!("https://spdx.org/licenses/{}.html", other),
        }
    }

    pub fn canonical_portal_url_for_mode(
        &self,
        mode: crate::colophon_policy::ColophonMode,
    ) -> Option<&str> {
        match mode {
            crate::colophon_policy::ColophonMode::StealthZero => None,
            crate::colophon_policy::ColophonMode::PublicShare => Some(&self.canonical_portal_url),
        }
    }

    pub fn pdf_title(&self) -> String {
        if self.english_name.is_empty() || self.autonym.eq_ignore_ascii_case(&self.english_name) {
            format!("{} — {} ({})", self.autonym, self.scope.label_en(), self.lang_code)
        } else {
            format!(
                "{} ({}) — {} [{}]",
                self.autonym,
                self.english_name,
                self.scope.label_en(),
                self.lang_code
            )
        }
    }

    pub fn pdf_subject(&self) -> String {
        format!(
            "{} · {} books · {} verses · {} · {}",
            self.translation_name,
            self.books_count,
            self.verses_count,
            self.spdx_license,
            self.canonical_portal_url
        )
    }

    pub fn pdf_keywords(&self) -> String {
        format!(
            "Bible, Scripture, {}, {}, {}, Ekovoz, Open Access, {}",
            self.lang_code, self.autonym, self.script_iso15924, self.spdx_license
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use editorial_core::language::resolve_workspace_root;

    #[test]
    fn test_corpus_scope_and_foveal_kinematics() {
        assert_eq!(CorpusScope::classify(66), CorpusScope::FullBible);
        assert_eq!(CorpusScope::classify(27), CorpusScope::NewTestament);
        assert_eq!(CorpusScope::classify(4), CorpusScope::ScripturePortions);

        for (script, lang) in [
            ("Latn", "es"),
            ("Arab", "ar"),
            ("Aran", "ur"),
            ("Hebr", "he"),
            ("Deva", "hi"),
            ("Mymr", "mya"),
            ("Tibt", "bod"),
            ("Hans", "zh-Hans"),
        ] {
            let l = FovealScriptLayout::for_script(script, lang, false);
            assert!(
                l.return_sweep_95_mm() <= l.leading_mm() + 0.05,
                "Return sweep kinematics violated for {} ({}): sweep={:.3} leading={:.3}",
                script,
                lang,
                l.return_sweep_95_mm(),
                l.leading_mm()
            );
            assert!((l.spine_mm - 20.0).abs() < 0.01);
        }
    }

    #[test]
    fn test_resolve_book_title_3_tier_never_emits_raw_osis() {
        let root = resolve_workspace_root();
        let es_gen = resolve_book_title_3_tier(&root, "es", "GEN");
        assert!(es_gen.contains("Génesis"), "got {}", es_gen);
        let ar_jhn = resolve_book_title_3_tier(&root, "ar", "JHN");
        assert!(!ar_jhn.eq_ignore_ascii_case("JHN") && !ar_jhn.is_empty());
        let mya_rev = resolve_book_title_3_tier(&root, "mya", "REV");
        assert_eq!(mya_rev, "Revelation");
    }

    #[test]
    fn test_editorial_pdf_meta_loads_manifests_and_spdx() {
        let root = resolve_workspace_root();
        let meta = EditorialPdfMeta::from_workspace_manifests(&root, "es", 66, 31102);
        assert_eq!(meta.scope, CorpusScope::FullBible);
        assert_eq!(meta.script_iso15924, "Latn");
        assert_eq!(
            meta.canonical_portal_url,
            "https://ekovoz.github.io/pdf/es/"
        );
        assert!(meta.spdx_license_url().starts_with("https://"));
    }
}
