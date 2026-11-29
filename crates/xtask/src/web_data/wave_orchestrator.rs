//! Orquestador de olas de escalado y verificador rápido de ola (`SLICE-EKO-ESC-15`, `D6-ESC`, `D12-ESC`):
//! `scale-wave` (Checkpoint + Promote-Queued + Sync-Web-Manifests O(Δ)) y
//! `verify-wave-fast` (`corpora_registry.toml` + cabeceras EV3/SHA-256 + Lock R20 + `web/ <= 30 MB` + `tier-progress`).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use editorial_core::pack::{EkpackSeekableContainer, EkpackVerificationPolicy};
use editorial_core::web_shards::write_atomic;
use serde::{Deserialize, Serialize};

use crate::releases::measure_deployable_core_web_engine_bytes;
use crate::web_data::corpora_registry::load_and_validate_corpora_registry;
use crate::web_data::manifest_sync::{ManifestSyncReport, sync_web_manifests_only};
use crate::web_data::promote_queued::{PromoteQueuedOptions, PromoteQueuedReport, run_promote_queued};
use crate::web_data::tier_progress::render_tier_progress_table;

pub const CORE_WEB_BUDGET_LIMIT_BYTES: u64 = 30 * 1024 * 1024;
pub const WAVE_CHECKPOINT_REL_PATH: &str = "obras/biblia/build/wave_checkpoint.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WaveCheckpoint {
    pub tier_filter: Option<u8>,
    pub batch_size: usize,
    pub last_attempted: usize,
    pub last_promoted: Vec<String>,
    pub last_quarantined: Vec<(String, String)>,
    pub packs_synced: usize,
    pub manifest_entries: usize,
    pub quarantine_total: usize,
    pub web_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct ScaleWaveReport {
    pub promote: PromoteQueuedReport,
    pub sync: ManifestSyncReport,
    pub checkpoint: WaveCheckpoint,
    pub checkpoint_path: PathBuf,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FastWaveAuditReport {
    pub registry_entries: usize,
    pub active_packs_verified: usize,
    pub manifest_entries: usize,
    pub web_bytes: u64,
    pub web_budget_limit_bytes: u64,
}

/// Ejecuta una ola acotada de escalamiento: `promote-queued` -> validación estricta del registro ->
/// sincronización incremental $O(\Delta)$ de manifiestos web -> guardado reanudable de `wave_checkpoint.json`.
pub fn run_scale_wave(
    workspace_root: &Path,
    tier: Option<u8>,
    batch: usize,
) -> Result<ScaleWaveReport, String> {
    let promote = run_promote_queued(
        workspace_root,
        &PromoteQueuedOptions {
            tier,
            batch,
            priority_impact: true,
        },
    )?;
    let _ = load_and_validate_corpora_registry(workspace_root)?;
    let sync = sync_web_manifests_only(workspace_root)?;
    let web_bytes = measure_deployable_core_web_engine_bytes(workspace_root)?;
    if web_bytes > CORE_WEB_BUDGET_LIMIT_BYTES {
        return Err(format!(
            "Presupuesto web/ excedido tras scale-wave: {} B > {} B",
            web_bytes, CORE_WEB_BUDGET_LIMIT_BYTES
        ));
    }

    let checkpoint = WaveCheckpoint {
        tier_filter: tier,
        batch_size: batch,
        last_attempted: promote.attempted,
        last_promoted: promote.promoted.clone(),
        last_quarantined: promote.quarantined.clone(),
        packs_synced: sync.packs_synced,
        manifest_entries: sync.manifest_entries,
        quarantine_total: sync.quarantined_count,
        web_bytes,
    };
    let checkpoint_path = workspace_root.join(WAVE_CHECKPOINT_REL_PATH);
    if let Some(parent) = checkpoint_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let cp_json = serde_json::to_string_pretty(&checkpoint).map_err(|e| e.to_string())?;
    write_atomic(&checkpoint_path, cp_json.as_bytes())?;

    Ok(ScaleWaveReport {
        promote,
        sync,
        checkpoint,
        checkpoint_path,
    })
}

/// Verifica en < 3 s la salud íntegra de la ola: `corpora_registry.toml`,
/// integridad `EV3` + `SHA-256` de cada `.ekpack` activo en `packs/`, paridad `Lock R20` con `packs_manifest.json`,
/// presupuesto `web/ <= 30 MB` sin exclusiones, y renderizado del HUD `tier-progress`.
pub fn run_verify_wave_fast(workspace_root: &Path) -> Result<FastWaveAuditReport, String> {
    let reg = load_and_validate_corpora_registry(workspace_root)?;
    let packs_dir = workspace_root.join("packs");

    let manifest_path = workspace_root.join("packs/packs_manifest.json");
    let manifest_raw = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Error leyendo {}: {}", manifest_path.display(), e))?;
    let manifest_val: serde_json::Value = serde_json::from_str(&manifest_raw)
        .map_err(|e| format!("JSON inválido en packs/packs_manifest.json: {}", e))?;
    let web_manifest_path = workspace_root.join("web/data/packs/packs_manifest.json");
    if !web_manifest_path.is_file() {
        return Err(format!(
            "Lock R20 fallo: falta {}",
            web_manifest_path.display()
        ));
    }
    let mut manifest_langs: HashSet<String> = HashSet::new();
    let arr = manifest_val["packs"]
        .as_array()
        .ok_or_else(|| "packs_manifest.json no contiene arreglo 'packs'".to_string())?;
    for item in arr {
        if let Some(lang) = item["lang"].as_str() {
            manifest_langs.insert(lang.trim().to_string());
        }
    }

    let mut active_packs_verified = 0usize;
    for entry in reg.corpus.iter().filter(|e| e.status == "active") {
        let pack_path = packs_dir.join(format!("{}.ekpack", entry.lang_code));
        if !pack_path.is_file() {
            return Err(format!(
                "Lock R20 fallo: falta {} para corpus activo '{}'",
                pack_path.display(),
                entry.lang_code
            ));
        }
        let bytes = fs::read(&pack_path)
            .map_err(|e| format!("Error leyendo {}: {}", pack_path.display(), e))?;
        EkpackSeekableContainer::parse_header_ev3_and_verify_with_policy(
            &bytes,
            EkpackVerificationPolicy::ProductionStrict,
        )
        .map_err(|e| format!("Pack '{}' corrupto: {}", entry.lang_code, e))?;

        if !manifest_langs.contains(&entry.lang_code) {
            return Err(format!(
                "Lock R20 paridad rota: corpus activo '{}' falta en packs/packs_manifest.json",
                entry.lang_code
            ));
        }
        active_packs_verified += 1;
    }

    let web_bytes = measure_deployable_core_web_engine_bytes(workspace_root)?;
    if web_bytes > CORE_WEB_BUDGET_LIMIT_BYTES {
        return Err(format!(
            "Presupuesto web/ excedido: {} B > {} B",
            web_bytes, CORE_WEB_BUDGET_LIMIT_BYTES
        ));
    }
    let _hud = render_tier_progress_table(workspace_root)?;

    Ok(FastWaveAuditReport {
        registry_entries: reg.corpus.len(),
        active_packs_verified,
        manifest_entries: manifest_langs.len(),
        web_bytes,
        web_budget_limit_bytes: CORE_WEB_BUDGET_LIMIT_BYTES,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_esc15_wave_checkpoint_roundtrip_and_fast_verify() {
        let ws = crate::traceability::resolve_workspace_root();
        let seed_bytes = fs::read(ws.join("packs/es.ekpack"))
            .expect("El pack semilla real packs/es.ekpack debe existir en disco");
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia/build")).unwrap();
        fs::create_dir_all(root.join("obras/biblia/wal")).unwrap();
        fs::create_dir_all(root.join("packs")).unwrap();
        fs::create_dir_all(root.join("web/data/book_names")).unwrap();
        fs::create_dir_all(root.join("languages/es")).unwrap();

        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            r#"schema_version = "2.0.0"

[[corpus]]
lang_code = "es"
iso639_3 = "spa"
ebible_id = "es-rv1909-sxxi"
source_provider = "local"
tier = 1
ot_books = 39
nt_books = 27
expected_books = 66
script = "Latn"
spdx_license = "PD"
macro_region_id = 1
entropy_class = "IndoEuropeanAlphabetic"
versification_hint = "eng"
status = "active"
"#,
        )
        .unwrap();
        fs::write(root.join("packs/es.ekpack"), &seed_bytes).unwrap();

        let wave = run_scale_wave(root, Some(1), 5).unwrap();
        assert!(wave.checkpoint_path.is_file());
        assert_eq!(wave.checkpoint.batch_size, 5);
        assert_eq!(wave.sync.packs_synced, 1);

        let fast = run_verify_wave_fast(root).unwrap();
        assert_eq!(fast.active_packs_verified, 1);
        assert_eq!(fast.manifest_entries, 1);
        assert!(fast.web_bytes <= fast.web_budget_limit_bytes);
    }
}
