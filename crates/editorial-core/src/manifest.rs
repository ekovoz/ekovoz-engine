//! @ekovoz-spec[REQ-BIB-005 | Decisiones 20C, 44C | biblias.md:L232-L262,L643-L660,L1125]
//! Manifiesto Canónico de Obra (`WorkManifest`), Compuerta de Licencias (`Cero -ND`, `Cero JPG en Biblia`)
//! y Procedencia Granular por Libro (`BookProvenance`, `EditorialCategory`).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use crate::enforces_here;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EditorialCategory {
    PublishedReviewed,
    CommunityOpen,
    BridgeDraft,
}

/// Los 4 Estados Editoriales Transparentes (`Decisión 6C+`, `Principios CARE` Carroll et al. 2020).
#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FourStageEditorialStatus {
    ExperimentalDraft,
    SpeakerReviewed,
    CommunityValidated,
    PublishedReviewed,
}

impl FourStageEditorialStatus {
    pub fn label_es(&self) -> &'static str {
        match self {
            Self::ExperimentalDraft => "Borrador Semilla Experimental",
            Self::SpeakerReviewed => "Revisado por 1 Hablante (En Cuarentena)",
            Self::CommunityValidated => "Validado Comunitariamente (Dawid-Skene >= 0.90)",
            Self::PublishedReviewed => "Edición Canónica Publicada",
        }
    }
}

/// Consentimiento de Soberanía de Datos Indígenas (`Principios CARE`, Carroll et al. 2020, `Decisión 6C+`).
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct CareDataSovereigntyConsent {
    pub community_name: String,
    pub collective_benefit_acknowledged: bool,
    pub authority_to_control_acknowledged: bool,
    pub responsibility_and_ethics_acknowledged: bool,
    pub public_attribution_mode: String, // "NAMED_COMMUNITY" | "ANONYMOUS_PSEUDONYM"
}

impl CareDataSovereigntyConsent {
    pub fn is_valid_care_consent(&self) -> bool {
        !self.community_name.trim().is_empty()
            && self.collective_benefit_acknowledged
            && self.authority_to_control_acknowledged
            && self.responsibility_and_ethics_acknowledged
            && matches!(
                self.public_attribution_mode.as_str(),
                "NAMED_COMMUNITY" | "ANONYMOUS_PSEUDONYM"
            )
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct BookProvenance {
    pub book_id: String,
    pub book_license: String,
    pub source_attribution: String,
    pub editorial_category: EditorialCategory,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct WorkManifest {
    pub work_id: String,
    pub version: u32,
    pub class: String, // A, B, o C
    pub profiles: Vec<String>, // "doc", "papel" (y "foto" solo en obras de láminas, jamás en biblia)
    pub papers: Option<Vec<String>>, // "a4", "letter"
    pub dict_id: Option<String>, // "eco-universal-v1"
    pub granularity: Option<String>, // "full_work", "single_sheet", "pack", "tanda"
    pub pubkey: Option<String>, // Clave pública Ed25519 de la obra
    pub creator_commitment_hash: Option<String>, // Hash SHA-256 del compromiso de autoría privada (Convenio de Berna Art. 15.3)
    pub license: Option<String>, // Identificador SPDX (ej. "CC0-1.0" o "CC-BY-SA-4.0")
    pub translations: Vec<TranslationGate>,
}

/// Extensión declarativa opcional para `obras/biblia/manifest.toml` (`§8.A` de `biblias.md`).
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct BibleManifestExt {
    #[serde(default)]
    pub layout_mode: Option<String>,
    #[serde(default)]
    pub book_provenances: Vec<BookProvenance>,
}

impl WorkManifest {
    /// Determina si la obra es de flujo tipográfico continuo (`biblia`) en lugar de láminas fijas (`Decisión 44C`).
    pub fn is_flow_work(&self) -> bool {
        enforces_here!("REQ-BIB-002", "DEC-44C", "biblias.md:L66-L67,L1125");
        self.work_id == "biblia" || self.granularity.as_deref() == Some("tanda")
    }

    /// Valida el candado legal (`Decisión 20C`: bloqueo estricto de licencias `-ND` y prohibición de `foto`/JPG en `biblia`).
    pub fn validate_license_no_nd(&self, book_provenances: &[BookProvenance]) -> Result<(), String> {
        enforces_here!("REQ-BIB-005", "DEC-20C", "biblias.md:L251");
        if let Some(ref lic) = self.license {
            let upper = lic.to_ascii_uppercase();
            if upper.contains("-ND") || upper.contains("NODERIV") {
                return Err(format!(
                    "Licencia bloqueada por Candado Legal 20C en '{}': '{}' contiene cláusula -ND (Sin Obra Derivada)",
                    self.work_id, lic
                ));
            }
        }
        if self.is_flow_work() && self.profiles.iter().any(|p| p == "foto" || p.ends_with("jpg")) {
            return Err(
                "Violación de invariante 0 Bytes de JPG: obras/biblia no puede declarar perfil 'foto'".to_string(),
            );
        }
        for bp in book_provenances {
            let upper = bp.book_license.to_ascii_uppercase();
            if upper.contains("-ND") || upper.contains("NODERIV") {
                return Err(format!(
                    "Licencia por libro bloqueada por Candado 20C en libro '{}': '{}'",
                    bp.book_id, bp.book_license
                ));
            }
        }
        Ok(())
    }

    /// Valida que el hash de compromiso de identidad tenga el formato canónico SHA-256 (64 caracteres hex)
    pub fn is_commitment_format_valid(&self) -> bool {
        match &self.creator_commitment_hash {
            Some(hash) => hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()),
            None => false,
        }
    }

    /// Valida que el idioma solicitado esté aprobado según la Regla D9 (`SLICE-EKO-V2I-27`).
    pub fn is_language_approved(&self, lang: &str) -> bool {
        self.translations
            .iter()
            .find(|t| t.lang == lang)
            .map(|t| t.approved)
            .unwrap_or(false)
    }

    /// Evalúa si un idioma puede publicarse en `campo/` o requiere `--allow-unvetted` (`SLICE-EKO-V2I-27`).
    pub fn can_publish_to_campo(&self, lang: &str, allow_unvetted: bool) -> Result<(), String> {
        if self.is_language_approved(lang) || allow_unvetted {
            Ok(())
        } else {
            Err(format!(
                "Error Gate D9: El idioma '{}' no está aprobado para publicación en campo/. Use --allow-unvetted para forzar.",
                lang
            ))
        }
    }

    /// Verifica matemáticamente si la preimagen de una declaración privada jurada coincide con el hash del manifiesto
    pub fn verify_creator_commitment(&self, preimage: &str) -> bool {
        if let Some(target_hash) = &self.creator_commitment_hash {
            let mut hasher = Sha256::new();
            hasher.update(preimage.as_bytes());
            let computed = format!("{:x}", hasher.finalize());
            computed.eq_ignore_ascii_case(target_hash)
        } else {
            false
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TranslationGate {
    pub lang: String,
    pub approved: bool, // Regla D9
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @ekovoz-spec[REQ-BIB-005 | Decisión 20C | biblias.md:L232-L262]
    #[test]
    fn test_license_gate_rejects_nd_and_preserves_by_sa() {
        let mut manifest = WorkManifest {
            work_id: "biblia".to_string(),
            version: 1,
            class: "A".to_string(),
            profiles: vec!["doc".to_string(), "papel".to_string()],
            papers: Some(vec!["a4".to_string(), "letter".to_string()]),
            dict_id: Some("eco-universal-v1".to_string()),
            granularity: Some("tanda".to_string()),
            pubkey: None,
            creator_commitment_hash: Some("c7d9e8f1029384756152437890abcdef1234567890abcdef1234567890abcdef".to_string()),
            license: Some("CC0-1.0".to_string()),
            translations: vec![TranslationGate { lang: "es".to_string(), approved: true }],
        };

        let books = vec![
            BookProvenance {
                book_id: "01_GEN".to_string(),
                book_license: "CC0-1.0".to_string(),
                source_attribution: "WLC/TAHOT + RV1909".to_string(),
                editorial_category: EditorialCategory::PublishedReviewed,
            },
            BookProvenance {
                book_id: "40_MAT".to_string(),
                book_license: "CC-BY-SA-4.0".to_string(),
                source_attribution: "SRGNT + Biblica Open".to_string(),
                editorial_category: EditorialCategory::CommunityOpen,
            },
        ];

        assert!(manifest.is_flow_work());
        assert!(manifest.validate_license_no_nd(&books).is_ok());

        // Rechazar licencia -ND a nivel obra
        manifest.license = Some("CC-BY-NC-ND-4.0".to_string());
        assert!(manifest.validate_license_no_nd(&books).is_err());
        manifest.license = Some("CC0-1.0".to_string());

        // Rechazar perfil foto en biblia (0 Bytes de JPG)
        manifest.profiles.push("foto".to_string());
        assert!(manifest.validate_license_no_nd(&books).is_err());
    }
}
