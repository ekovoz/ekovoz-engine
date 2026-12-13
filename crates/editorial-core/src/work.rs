//! @ekovoz-spec[REQ-BIB-002 | Decisión 44C | biblias.md:L64-L68,L1125]
//! Descubrimiento Dinámico de Obras y Polimorfismo `WorkKind { PlateColoringBook, ContinuousEncounterManual, CanonicalBibleCorpus }`.

use std::path::{Path, PathBuf};
use std::fs;
use serde::{Deserialize, Serialize};
use crate::manifest::WorkManifest;
use crate::bible_constants::CANONICAL_BLOCKS_COUNT;
use crate::enforces_here;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkKind {
    PlateColoringBook,
    ContinuousEncounterManual,
    CanonicalBibleCorpus,
}

#[derive(Debug, Clone)]
pub struct WorkMetadata {
    pub id: String,
    pub title: String,
    pub total_plates: usize,
    pub manifest: WorkManifest,
    pub root_path: PathBuf,
}

#[derive(Debug, Deserialize)]
struct CorpusHeader {
    pub project: Option<String>,
    pub total_plates: Option<usize>,
    pub total_canonical_blocks: Option<usize>,
    pub plates: Option<Vec<serde_json::Value>>,
}

impl WorkMetadata {
    /// Clasifica polimórficamente la obra (`Decisión 44C`).
    pub fn work_kind(&self) -> WorkKind {
        enforces_here!("REQ-BIB-002", "DEC-44C", "biblias.md:L1125");
        if self.id == "biblia" || self.manifest.is_flow_work() {
            WorkKind::CanonicalBibleCorpus
        } else if self.manifest.granularity.as_deref() == Some("encounter") {
            WorkKind::ContinuousEncounterManual
        } else {
            WorkKind::PlateColoringBook
        }
    }

    /// Calcula el número exacto de páginas esperadas para el PDF de hojas sueltas:
    /// Para obras de láminas: N láminas + 1 página de diagrama de encuadernado.
    /// Para `ContinuousEncounterManual`: 104 encuentros canónicos de Evangelios V2.
    /// Para `CanonicalBibleCorpus`: depende del perfil tipográfico; retorna el número de bloques canónicos base (80).
    pub fn expected_sheets_pages(&self) -> usize {
        match self.work_kind() {
            WorkKind::PlateColoringBook => self.total_plates + 1,
            WorkKind::ContinuousEncounterManual => 104,
            WorkKind::CanonicalBibleCorpus => CANONICAL_BLOCKS_COUNT,
        }
    }

    /// Calcula el número exacto de pliegos lógicos/físicos esperados para el cuadernillo grapado al centro:
    pub fn expected_booklet_spreads(&self) -> usize {
        let pages = self.expected_sheets_pages();
        let aligned_pages = if pages.is_multiple_of(4) {
            pages
        } else {
            pages + (4 - (pages % 4))
        };
        aligned_pages / 2
    }
}

/// Descubre y carga todas las obras canónicas presentes en el directorio especificado.
pub fn discover_all_works<P: AsRef<Path>>(obras_dir: P) -> Result<Vec<WorkMetadata>, String> {
    let dir = obras_dir.as_ref();
    if !dir.exists() || !dir.is_dir() {
        return Err(format!("Directorio de obras no existe: {}", dir.display()));
    }

    let mut works = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("Error al leer {}: {}", dir.display(), e))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let manifest_path = path.join("manifest.toml");
            let corpus_path = path.join("corpus.json");

            if manifest_path.exists() && corpus_path.exists() {
                let manifest_str = fs::read_to_string(&manifest_path)
                    .map_err(|e| format!("Error al leer {}: {}", manifest_path.display(), e))?;
                let manifest: WorkManifest = toml::from_str(&manifest_str)
                    .map_err(|e| format!("Error de sintaxis TOML en {}: {}", manifest_path.display(), e))?;

                let corpus_str = fs::read_to_string(&corpus_path)
                    .map_err(|e| format!("Error al leer {}: {}", corpus_path.display(), e))?;
                let corpus_hdr: CorpusHeader = serde_json::from_str(&corpus_str)
                    .map_err(|e| format!("Error de sintaxis JSON en {}: {}", corpus_path.display(), e))?;

                let total_plates = if let Some(tp) = corpus_hdr.total_plates {
                    tp
                } else if let Some(tb) = corpus_hdr.total_canonical_blocks {
                    tb
                } else if let Some(ref plates) = corpus_hdr.plates {
                    plates.len()
                } else {
                    0
                };

                let title = corpus_hdr.project.unwrap_or_else(|| manifest.work_id.clone());

                works.push(WorkMetadata {
                    id: manifest.work_id.clone(),
                    title,
                    total_plates,
                    manifest,
                    root_path: path,
                });
            }
        }
    }

    works.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(works)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @ekovoz-spec[REQ-BIB-002 | Decisión 44C | biblias.md:L47-L140]
    #[test]
    fn test_five_seams_engine_independence() {
        let path = if Path::new("obras").exists() {
            "obras"
        } else if Path::new("../../obras").exists() {
            "../../obras"
        } else {
            panic!("Directorio obras/ no encontrado");
        };

        let works = discover_all_works(path).expect("Debe descubrir obras en obras/");
        let biblia = works.iter().find(|w| w.id == "biblia").expect("Debe descubrir obras/biblia");
        assert_eq!(biblia.work_kind(), WorkKind::CanonicalBibleCorpus);
        assert!(biblia.manifest.is_flow_work());
        assert!(biblia.manifest.validate_license_no_nd(&[]).is_ok());
        assert!(!biblia.manifest.profiles.contains(&"foto".to_string()));
    }
}
