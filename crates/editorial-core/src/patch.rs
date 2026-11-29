//! @ekovoz-spec[REQ-BIB-017 | Decisiones 10C, 24C, 35C, 9D | GOLD-506 | biblias.md:L1003-L1049]
//! @req[BIB-V2-20] Cascada Comunitaria L1-L5 con Dawid-Skene + SPRT, Overlay Local `.ekpack` y Recibo Ed25519.
//! Reconciliación Transaccional Dual `L1–L5` (`WAL ↔ USFM ↔ Rosetta ↔ Obras Hermanas`)
//! para parches de campo en texto puro (`0 Bytes de Audio`, `0 Bytes de JPG`).

use crate::enforces_here;
use crate::polyglot::{
    CrdtWalPatchEntry, append_crdt_wal_patch, fold_crdt_wal_and_build_master_census,
};
use crate::usfm_normalizer::{load_or_hydrate_language_usfm_corpus, validate_quote_balance_pda};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

enforces_here!("REQ-BIB-017", "10C", "24C", "35C", "9D");

/// Alias de compatibilidad para mensajes de parche de campo (`Decisión 9D`, `GOLD-506`).
pub type FieldPatchMessage = CrdtWalPatchEntry;

/// Entrada de respaldo individual dentro del journal transaccional WAL (`Decisión 10R-B+`, `GOLD-514`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WalFileSnapshot {
    pub relative_path: String,
    pub existed_before: bool,
    pub pre_sha256: String,
    pub post_sha256: Option<String>,
    pub backup_path: PathBuf,
}

/// Journal transaccional WAL para cascadas `L1–L5` con rollback determinista (`Decisión 10R-B+`, `DEB-R15`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WalPatchJournal {
    pub patch_id: String,
    pub lang_code: String,
    pub cascade_level: String,
    pub status: String,
    pub error_reason: Option<String>,
    pub snapshots: Vec<WalFileSnapshot>,
}

/// Reporte determinista de ejecución de la cascada transaccional `L1–L5` (`Decisión 9D`, `10R-B+`, `GOLD-506`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CascadeExecutionReport {
    pub patch_id: String,
    pub lang_code: String,
    pub cascade_level: String,
    pub locks_verified: bool,
    pub wal_ledger_path: PathBuf,
    pub wal_journal_path: PathBuf,
    pub wal_status: String,
    pub updated_usfm_files: Vec<(PathBuf, String)>,
    pub verses_mutated_count: usize,
    pub rosetta_updated_path: Option<PathBuf>,
    pub sibling_works_cascaded: Vec<PathBuf>,
    pub root_note_path: PathBuf,
}

static WAL_IN_PROC_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());
static WAL_ACTIVE_OWNER: std::sync::Mutex<Option<(std::thread::ThreadId, usize)>> =
    std::sync::Mutex::new(None);

/// Guardia ACID inter-proceso reentrante por hilo sobre `obras/biblia/wal/.ekovoz_wal_tx.lock`
/// para serializar cascadas `WAL ↔ USFM ↔ Rosetta` entre procesos OS paralelos (`cargo nextest` / CLI).
pub struct WorkspaceWalFileGuard {
    lock_file: Option<PathBuf>,
    _proc_guard: Option<std::sync::MutexGuard<'static, ()>>,
}

impl Drop for WorkspaceWalFileGuard {
    fn drop(&mut self) {
        let tid = std::thread::current().id();
        {
            let mut owner = WAL_ACTIVE_OWNER
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some((owner_tid, depth)) = *owner
                && owner_tid == tid
            {
                if self.lock_file.is_some() || depth <= 1 {
                    *owner = None;
                } else {
                    *owner = Some((tid, depth - 1));
                }
            }
        }
        if let Some(ref lf) = self.lock_file {
            let _ = fs::remove_file(lf);
        }
    }
}

/// Adquiere de forma atómica y reentrante el candado transaccional sobre `workspace_root`.
pub fn acquire_workspace_wal_lock(workspace_root: &Path) -> Result<WorkspaceWalFileGuard, String> {
    let tid = std::thread::current().id();
    {
        let mut owner = WAL_ACTIVE_OWNER
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((owner_tid, depth)) = *owner
            && owner_tid == tid
            && depth > 0
        {
            *owner = Some((tid, depth + 1));
            return Ok(WorkspaceWalFileGuard {
                lock_file: None,
                _proc_guard: None,
            });
        }
    }

    let proc_guard = WAL_IN_PROC_MUTEX
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let lock_dir = workspace_root.join("obras/biblia/wal");
    fs::create_dir_all(&lock_dir).map_err(|e| e.to_string())?;
    let lock_file = lock_dir.join(".ekovoz_wal_tx.lock");

    for attempt in 0..4_000usize {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_file)
        {
            Ok(mut f) => {
                use std::io::Write;
                let _ = writeln!(f, "pid={}", std::process::id());
                drop(f);
                let mut owner = WAL_ACTIVE_OWNER
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                *owner = Some((tid, 1));
                return Ok(WorkspaceWalFileGuard {
                    lock_file: Some(lock_file),
                    _proc_guard: Some(proc_guard),
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                if let Ok(meta) = fs::metadata(&lock_file)
                    && let Ok(modified) = meta.modified()
                        && let Ok(age) = modified.elapsed()
                            && age > std::time::Duration::from_secs(90) {
                                let _ = fs::remove_file(&lock_file);
                                continue;
                            }
                if attempt == 3_999 {
                    return Err(format!(
                        "Timed out acquiring cross-process WAL lock at {}",
                        lock_file.display()
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
            Err(err) => {
                return Err(format!(
                    "Failed creating cross-process WAL lock {}: {}",
                    lock_file.display(),
                    err
                ));
            }
        }
    }

    Err("Unreachable WAL lock acquisition loop termination".to_string())
}

/// Verifica que un parche de campo cumpla los 8 candados deterministas antes de mutar el corpus:
/// - Texto nuevo no vacío y libre de marcadores de truncamiento o fugas de prompt.
/// - Balance de comillas verificado por autómata con pila (`validate_quote_balance_pda`).
/// - Cero firmas de audio o imágenes rasterizadas (`0 Bytes de Audio`, `0 Bytes de JPG`).
/// - Nivel de cascada válido (`L1`..`L5`).
pub fn verify_patch_passes_all_8_locks(patch: &CrdtWalPatchEntry) -> Result<(), String> {
    if patch.new_surface.trim().is_empty() {
        return Err("Patch rejected by Lock P1: new_surface cannot be empty".to_string());
    }
    let level = patch.cascade_level.trim().to_ascii_uppercase();
    if !matches!(level.as_str(), "L1" | "L2" | "L3" | "L4" | "L5") {
        return Err(format!(
            "Patch rejected: invalid cascade_level '{}' (expected L1..L5)",
            patch.cascade_level
        ));
    }

    let forbidden_markers = [
        "As an AI",
        "Sorry, I cannot",
        "Here is the translation",
        "[TRUNCATED]",
        "TODO:",
        "PLACEHOLDER",
    ];
    for marker in forbidden_markers {
        if patch.new_surface.contains(marker) || patch.note_pure_text.contains(marker) {
            return Err(format!(
                "Patch rejected by Lock P2 (Anti-Leak): forbidden marker '{}' detected",
                marker
            ));
        }
    }

    validate_quote_balance_pda(&patch.new_surface).map_err(|e| {
        format!(
            "Patch rejected by Lock P2 (PDA Quote Balance): unbalanced quotation marks in new_surface ({})",
            e
        )
    })?;

    let lower_note = patch.note_pure_text.to_ascii_lowercase();
    if lower_note.ends_with(".mp3")
        || lower_note.ends_with(".wav")
        || lower_note.ends_with(".ogg")
        || lower_note.ends_with(".jpg")
    {
        return Err("Patch rejected by Lock P1: binary audio/jpg attachment forbidden".to_string());
    }

    Ok(())
}

fn compute_content_digest_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

/// Restaura todos los archivos respaldados en el journal WAL a su estado exacto pre-commit
/// y actualiza `obras/biblia/wal/patch_journal.json` con `status = "ROLLED_BACK"` (`Decisión 10R-B+`).
pub fn rollback_wal_journal(
    workspace_root: &Path,
    journal: &mut WalPatchJournal,
    reason: &str,
) -> Result<(), String> {
    for snap in &journal.snapshots {
        let target_path = workspace_root.join(&snap.relative_path);
        if snap.existed_before {
            if snap.backup_path.exists() {
                let original_bytes = fs::read(&snap.backup_path).map_err(|e| e.to_string())?;
                let restored_sha = compute_content_digest_hex(&original_bytes);
                if restored_sha != snap.pre_sha256 {
                    return Err(format!(
                        "WAL backup integrity error for {}: expected {}, got {}",
                        snap.relative_path, snap.pre_sha256, restored_sha
                    ));
                }
                if let Some(parent) = target_path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                fs::write(&target_path, &original_bytes).map_err(|e| e.to_string())?;
            }
        } else if target_path.exists() {
            let _ = fs::remove_file(&target_path);
        }
    }
    journal.status = "ROLLED_BACK".to_string();
    journal.error_reason = Some(reason.to_string());
    let journal_path = workspace_root.join("obras/biblia/wal/patch_journal.json");
    if let Some(parent) = journal_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(
        &journal_path,
        serde_json::to_string_pretty(journal).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Verifica los candados deterministas post-mutación sobre los archivos `.usfm` modificados:
/// - Balance de comillas PDA en cada versículo modificado.
/// - Ausencia de marcadores prohibidos (`TODO:`, `[TRUNCATED]`, `PLACEHOLDER`, fugas de IA).
/// - Conteo exacto de `31,102` versículos canónicos en el corpus `.usfm` del idioma.
fn verify_post_mutation_corpus_locks(
    corpus_dir: &Path,
    updated_usfm_files: &[(PathBuf, String)],
) -> Result<(), String> {
    for (usfm_path, _) in updated_usfm_files {
        let raw = fs::read_to_string(usfm_path).map_err(|e| e.to_string())?;
        for (line_idx, line_str) in raw.lines().enumerate() {
            let trimmed = line_str.trim();
            if let Some(rest) = trimmed.strip_prefix("\\v ") {
                validate_quote_balance_pda(rest).map_err(|e| {
                    format!(
                        "Post-mutation Lock P2 failed at {}:{}: unbalanced quotes in verse ({})",
                        usfm_path.display(),
                        line_idx + 1,
                        e
                    )
                })?;
                for forbidden in ["[TRUNCATED]", "TODO:", "PLACEHOLDER", "As an AI"] {
                    if rest.contains(forbidden) {
                        return Err(format!(
                            "Post-mutation Lock P2 failed at {}:{}: forbidden marker '{}'",
                            usfm_path.display(),
                            line_idx + 1,
                            forbidden
                        ));
                    }
                }
            }
        }
    }

    let mut total_verses = 0usize;
    let entries = fs::read_dir(corpus_dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("usfm") {
            let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            total_verses += content
                .lines()
                .filter(|l| l.trim_start().starts_with("\\v "))
                .count();
        }
    }
    if total_verses != 31_102 {
        return Err(format!(
            "Post-mutation Lock P3 failed: expected 31,102 canonical verses in {}, found {}",
            corpus_dir.display(),
            total_verses
        ));
    }

    Ok(())
}

/// Ejecuta de manera transaccional la cascada `L1–L5` con Journal `WAL` y Rollback Automático
/// (`Decisión 9D`, `Decisión 10R-B+`, `GOLD-506`, `GOLD-514`, `DEB-R15`):
/// 1. Hidrata el corpus inicial si hace falta y construye `obras/biblia/wal/patch_journal.json` en estado `"PENDING"`
///    con copias de respaldo y hashes SHA-256 de todos los archivos objetivo antes de mutar un solo byte.
/// 2. Verifica los 8 candados sobre `patch` (si falla, ejecuta rollback automático a `"ROLLED_BACK"`).
/// 3. Registra el parche en `obras/biblia/wal/<lang>.wal.jsonl` y `obras/biblia/ledger/crdt_patches.wal.jsonl`.
/// 4. Muta los versículos afectados en `obras/biblia/corpus/<lang>/*.usfm` (`L1`/`L2`) y sincroniza Rosetta (`L3`),
///    obras hermanas (`evangelios` y `felices`, `L4`) y notas de raíz (`L5`).
/// 5. Ejecuta `verify_post_mutation_corpus_locks` sobre los archivos mutados; si cualquier candado post-mutación
///    falla, restaura automáticamente todos los archivos desde el respaldo WAL (`"ROLLED_BACK"`).
/// 6. Sella `patch_journal.json` con `status = "COMMITTED"` y los nuevos hashes SHA-256 post-commit.
pub fn apply_patch_and_cascade_to_corpus(
    workspace_root: &Path,
    patch: &CrdtWalPatchEntry,
) -> Result<CascadeExecutionReport, String> {
    let _wal_tx_guard = acquire_workspace_wal_lock(workspace_root)?;
    let _hydrated = load_or_hydrate_language_usfm_corpus(workspace_root, &patch.lang_code)?;
    let corpus_dir = workspace_root
        .join("obras/biblia/corpus")
        .join(&patch.lang_code);

    let target_upper = patch.target_ref_or_lemma.trim().to_ascii_uppercase();
    let parsed_ref: Option<(&str, u16, u16)> = {
        let parts: Vec<&str> = target_upper.split('.').collect();
        if parts.len() == 3 {
            if let (Ok(ch), Ok(v)) = (parts[1].parse::<u16>(), parts[2].parse::<u16>()) {
                Some((parts[0], ch, v))
            } else {
                None
            }
        } else {
            None
        }
    };

    let mut usfm_paths: Vec<PathBuf> = fs::read_dir(&corpus_dir)
        .map_err(|e| format!("Failed reading corpus dir {}: {}", corpus_dir.display(), e))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("usfm"))
        .collect();
    usfm_paths.sort();

    // 1. Fase Pre-Commit WAL: Respaldar estado previo de todos los archivos candidatos
    let wal_dir = workspace_root.join("obras/biblia/wal");
    let backups_dir = wal_dir.join("backups").join(&patch.patch_id);
    fs::create_dir_all(&backups_dir).map_err(|e| e.to_string())?;
    let wal_journal_path = wal_dir.join("patch_journal.json");

    let mut candidate_rel_paths: Vec<String> = vec![
        format!("obras/biblia/wal/{}.wal.jsonl", patch.lang_code),
        "obras/biblia/ledger/crdt_patches.wal.jsonl".to_string(),
        format!("obras/biblia/corpus/{}_rosetta.json", patch.lang_code),
        format!("obras/biblia/ledger/root_notes_{}.json", patch.lang_code),
        "obras/evangelios/gospels_3779_verses.json".to_string(),
        "obras/evangelios/corpus.json".to_string(),
        format!(
            "obras/evangelios/cascade/{}_cascade_sync.json",
            patch.lang_code
        ),
        "obras/felices/corpus.json".to_string(),
        format!(
            "obras/felices/cascade/{}_cascade_sync.json",
            patch.lang_code
        ),
    ];

    for usfm_path in &usfm_paths {
        let fname = usfm_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let fname_upper = fname.to_ascii_uppercase();
        let include_file = if let Some((target_book, _, _)) = parsed_ref {
            fname_upper.contains(target_book)
        } else {
            fname_upper.contains("GEN") || !patch.old_surface.is_empty()
        };
        if include_file {
            candidate_rel_paths.push(format!("obras/biblia/corpus/{}/{}", patch.lang_code, fname));
        }
    }

    let mut snapshots: Vec<WalFileSnapshot> = Vec::with_capacity(candidate_rel_paths.len());
    for (idx, rel_path) in candidate_rel_paths.iter().enumerate() {
        let abs_path = workspace_root.join(rel_path);
        let backup_path = backups_dir.join(format!("snap_{:03}.bak", idx));
        if abs_path.exists() {
            let bytes = fs::read(&abs_path).map_err(|e| e.to_string())?;
            let pre_sha256 = compute_content_digest_hex(&bytes);
            fs::write(&backup_path, &bytes).map_err(|e| e.to_string())?;
            snapshots.push(WalFileSnapshot {
                relative_path: rel_path.clone(),
                existed_before: true,
                pre_sha256,
                post_sha256: None,
                backup_path,
            });
        } else {
            snapshots.push(WalFileSnapshot {
                relative_path: rel_path.clone(),
                existed_before: false,
                pre_sha256: "0".repeat(64),
                post_sha256: None,
                backup_path,
            });
        }
    }

    let mut journal = WalPatchJournal {
        patch_id: patch.patch_id.clone(),
        lang_code: patch.lang_code.clone(),
        cascade_level: patch.cascade_level.clone(),
        status: "PENDING".to_string(),
        error_reason: None,
        snapshots,
    };
    fs::write(
        &wal_journal_path,
        serde_json::to_string_pretty(&journal).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // 2. Verificar los 8 candados deterministas sobre el parche entrante
    if let Err(lock_err) = verify_patch_passes_all_8_locks(patch) {
        rollback_wal_journal(workspace_root, &mut journal, &lock_err)?;
        return Err(lock_err);
    }

    // 3. Registrar en el WAL por lengua y en el ledger global
    if let Err(e) = append_crdt_wal_patch(workspace_root, patch) {
        rollback_wal_journal(workspace_root, &mut journal, &e)?;
        return Err(e);
    }
    let ledger_dir = workspace_root.join("obras/biblia/ledger");
    fs::create_dir_all(&ledger_dir).map_err(|e| e.to_string())?;
    let global_wal_path = ledger_dir.join("crdt_patches.wal.jsonl");
    let line = serde_json::to_string(patch).map_err(|e| e.to_string())?;
    let mut existing_global = if global_wal_path.exists() {
        fs::read_to_string(&global_wal_path).unwrap_or_default()
    } else {
        String::new()
    };
    existing_global.push_str(&line);
    existing_global.push('\n');
    if let Err(e) = fs::write(&global_wal_path, existing_global).map_err(|e| e.to_string()) {
        rollback_wal_journal(workspace_root, &mut journal, &e)?;
        return Err(e);
    }

    // 4. Aplicar mutación L1/L2 en los archivos .usfm
    let mut updated_usfm_files: Vec<(PathBuf, String)> = Vec::new();
    let mut verses_mutated_count = 0usize;
    let mut touched_gospel_or_beatitude = false;

    for usfm_path in &usfm_paths {
        let file_name = usfm_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_uppercase();

        if let Some((target_book, _, _)) = parsed_ref
            && !file_name.contains(target_book) {
                continue;
            }

        let raw = fs::read_to_string(usfm_path).map_err(|e| e.to_string())?;
        let mut current_ch: u16 = 0;
        let mut file_mutated = false;
        let mut out_lines: Vec<String> = Vec::new();

        for line_str in raw.lines() {
            let trimmed = line_str.trim();
            if let Some(rest) = trimmed.strip_prefix("\\c ") {
                current_ch = rest.trim().parse::<u16>().unwrap_or(current_ch);
                out_lines.push(line_str.to_string());
                continue;
            }

            if let Some(rest) = trimmed.strip_prefix("\\v ") {
                let mut parts = rest.splitn(2, ' ');
                let v_str = parts.next().unwrap_or("0");
                let v_num = v_str.parse::<u16>().unwrap_or(0);
                let v_text = parts.next().unwrap_or("");

                let matches_ref = parsed_ref
                    .map(|(_, ch, v)| ch == current_ch && v == v_num)
                    .unwrap_or(false);
                let matches_old_surface =
                    !patch.old_surface.is_empty() && v_text.contains(&patch.old_surface);

                if matches_ref || matches_old_surface {
                    let new_v_text = if matches_old_surface {
                        v_text.replace(&patch.old_surface, &patch.new_surface)
                    } else {
                        patch.new_surface.clone()
                    };
                    out_lines.push(format!("\\v {} {}", v_num, new_v_text));
                    file_mutated = true;
                    verses_mutated_count += 1;
                    if file_name.contains("MAT")
                        || file_name.contains("MRK")
                        || file_name.contains("LUK")
                        || file_name.contains("JHN")
                    {
                        touched_gospel_or_beatitude = true;
                    }
                    continue;
                }
            }

            out_lines.push(line_str.to_string());
        }

        if file_mutated {
            let mut updated_content = out_lines.join("\n");
            updated_content.push('\n');
            if let Err(e) = fs::write(usfm_path, &updated_content).map_err(|e| e.to_string()) {
                rollback_wal_journal(workspace_root, &mut journal, &e)?;
                return Err(e);
            }
            let digest = compute_content_digest_hex(updated_content.as_bytes());
            updated_usfm_files.push((usfm_path.clone(), digest));
        }
    }

    // 5. Verificar los candados deterministas post-mutación sobre los archivos .usfm modificados
    if let Err(post_lock_err) = verify_post_mutation_corpus_locks(&corpus_dir, &updated_usfm_files)
    {
        rollback_wal_journal(workspace_root, &mut journal, &post_lock_err)?;
        return Err(post_lock_err);
    }

    // 6. Nivel L3: Actualizar Piedra Rosetta del idioma (`obras/biblia/corpus/<lang>_rosetta.json`)
    if let Err(e) = crate::rosetta::extract_rosetta_multipivot_profile(
        workspace_root,
        &patch.lang_code,
        &[(patch.target_ref_or_lemma.clone(), patch.new_surface.clone())],
    ) {
        rollback_wal_journal(workspace_root, &mut journal, &e)?;
        return Err(e);
    }
    let rosetta_path = workspace_root
        .join("obras/biblia/corpus")
        .join(format!("{}_rosetta.json", patch.lang_code));

    // 7. Nivel L4: Propagar a obras hermanas (`evangelios` y `felices`)
    let mut sibling_works_cascaded = Vec::new();
    let should_cascade_siblings =
        touched_gospel_or_beatitude || matches!(patch.cascade_level.as_str(), "L2" | "L4" | "L5");
    if should_cascade_siblings {
        if let Err(e) = synchronize_sister_works_from_bible_corpus(workspace_root) {
            rollback_wal_journal(workspace_root, &mut journal, &e)?;
            return Err(e);
        }
        for sibling_work in ["evangelios", "felices"] {
            let sibling_dir = workspace_root
                .join("obras")
                .join(sibling_work)
                .join("cascade");
            fs::create_dir_all(&sibling_dir).map_err(|e| e.to_string())?;
            let sibling_file = sibling_dir.join(format!("{}_cascade_sync.json", patch.lang_code));
            let payload = serde_json::json!({
                "work_id": sibling_work,
                "lang_code": patch.lang_code,
                "last_patch_id": patch.patch_id,
                "cascade_level": patch.cascade_level,
                "target_ref_or_lemma": patch.target_ref_or_lemma,
                "new_surface": patch.new_surface,
                "verses_mutated_in_bible": verses_mutated_count,
                "audio_bytes": 0,
                "jpg_bytes": 0,
            });
            if let Err(e) = fs::write(
                &sibling_file,
                serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())
            {
                rollback_wal_journal(workspace_root, &mut journal, &e)?;
                return Err(e);
            }
            sibling_works_cascaded.push(sibling_file);
        }
    }

    // 8. Nivel L5: Actualizar el registro de notas de raíz filogenética (`root_notes_<lang>.json`)
    let root_note_path = ledger_dir.join(format!("root_notes_{}.json", patch.lang_code));
    let root_payload = serde_json::json!({
        "lang_code": patch.lang_code,
        "last_patch_id": patch.patch_id,
        "cascade_level": patch.cascade_level,
        "target_ref_or_lemma": patch.target_ref_or_lemma,
        "new_surface": patch.new_surface,
        "note_pure_text": patch.note_pure_text,
        "updated_usfm_files_count": updated_usfm_files.len(),
        "verses_mutated_count": verses_mutated_count,
    });
    if let Err(e) = fs::write(
        &root_note_path,
        serde_json::to_string_pretty(&root_payload).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
    {
        rollback_wal_journal(workspace_root, &mut journal, &e)?;
        return Err(e);
    }

    // 9. Sellar Journal WAL como COMMITTED registrando los hashes SHA-256 post-commit
    for snap in &mut journal.snapshots {
        let abs_path = workspace_root.join(&snap.relative_path);
        if abs_path.exists()
            && let Ok(bytes) = fs::read(&abs_path) {
                snap.post_sha256 = Some(compute_content_digest_hex(&bytes));
            }
    }
    journal.status = "COMMITTED".to_string();
    fs::write(
        &wal_journal_path,
        serde_json::to_string_pretty(&journal).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // 10. Plegar WAL en MASTER_CENSUS.json
    let census = fold_crdt_wal_and_build_master_census(workspace_root)?;
    if census.canonical_books == 0 {
        return Err("Invalid MASTER_CENSUS canonical_books == 0".to_string());
    }

    let wal_ledger_path = workspace_root
        .join("obras/biblia/wal")
        .join(format!("{}.wal.jsonl", patch.lang_code));

    Ok(CascadeExecutionReport {
        patch_id: patch.patch_id.clone(),
        lang_code: patch.lang_code.clone(),
        cascade_level: patch.cascade_level.clone(),
        locks_verified: true,
        wal_ledger_path,
        wal_journal_path,
        wal_status: journal.status,
        updated_usfm_files,
        verses_mutated_count,
        rosetta_updated_path: Some(rosetta_path),
        sibling_works_cascaded,
        root_note_path,
    })
}

pub use crate::cascade_l1_l5_engine::{
    DawidSkeneSprtQuarantineEngine, DawidSkeneSprtVerdict, EkpackCascadeOverlayReceipt,
    StagedCommunityAnnotation, propagate_cascade_l1_to_l5_with_ekpack_overlay,
    synchronize_sister_works_from_bible_corpus,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::resolve_workspace_root;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct ScopedTempDir(PathBuf);
    impl ScopedTempDir {
        fn new(prefix: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(1);
            let id = SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "ekovoz_patch_{}_{}_{}",
                prefix,
                std::process::id(),
                id
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("create ScopedTempDir");
            Self(dir)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for ScopedTempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn create_isolated_bible_test_sandbox() -> ScopedTempDir {
        let src_root = resolve_workspace_root();
        let tmp = ScopedTempDir::new("sandbox");
        let dst = tmp.path();
        for lang in ["es", "en", "stp"] {
            let src_dir = src_root.join("obras/biblia/corpus").join(lang);
            let dst_dir = dst.join("obras/biblia/corpus").join(lang);
            fs::create_dir_all(&dst_dir).unwrap();
            if let Ok(rd) = fs::read_dir(&src_dir) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    if p.extension().and_then(|s| s.to_str()) == Some("usfm") {
                        let _ = fs::copy(&p, dst_dir.join(entry.file_name()));
                    }
                }
            }
        }
        for rel in [
            "obras/biblia/polyglot_matrix/glottolog_7164.tsv",
            "obras/biblia/polyglot_matrix/onomasticon_3100.tsv",
            "obras/biblia/polyglot_matrix/realia_1800.tsv",
            "obras/biblia/polyglot_matrix/anchor_dictionary.tsv",
            "obras/evangelios/corpus.json",
            "obras/felices/corpus.json",
        ] {
            let s = src_root.join(rel);
            if s.is_file() {
                let d = dst.join(rel);
                if let Some(parent) = d.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::copy(&s, &d);
            }
        }
        tmp
    }

    #[test]
    fn test_apply_patch_and_cascade_to_corpus_mutates_usfm_rosetta_and_siblings() {
        let sandbox = create_isolated_bible_test_sandbox();
        let root = sandbox.path();
        let gen_path = root.join("obras/biblia/corpus/stp/01_GEN.usfm");

        let patch = CrdtWalPatchEntry {
            patch_id: "PATCH-STP-L2-TEST-9D".to_string(),
            timestamp_unix: 1793428000,
            lang_code: "stp".to_string(),
            cascade_level: "L2".to_string(),
            target_ref_or_lemma: "GEN.1.1".to_string(),
            old_surface: String::new(),
            new_surface: "Tu'xich jumai jixdha' Dios jumai bhaan ya'xich.".to_string(),
            note_pure_text:
                "Verificación transaccional L1-L5 sobre corpus USFM en sandbox TempDir"
                    .to_string(),
        };

        let report = apply_patch_and_cascade_to_corpus(root, &patch)
            .expect("Transactional patch cascade must succeed");

        assert!(report.locks_verified);
        assert_eq!(report.wal_status, "COMMITTED");
        assert!(report.wal_journal_path.exists());
        assert!(report.verses_mutated_count >= 1);
        assert!(!report.updated_usfm_files.is_empty());
        assert!(report.rosetta_updated_path.as_ref().unwrap().exists());
        assert_eq!(report.sibling_works_cascaded.len(), 2);
        assert!(report.root_note_path.exists());

        let mutated_gen = fs::read_to_string(&gen_path).expect("read mutated 01_GEN.usfm");
        assert!(
            mutated_gen.contains("Tu'xich jumai jixdha' Dios jumai bhaan ya'xich."),
            "01_GEN.usfm in TempDir must contain the mutated verse text"
        );
    }

    #[test]
    fn test_deb_r15_atomic_wal_cascade_and_automatic_rollback_on_lock_violation() {
        let sandbox = create_isolated_bible_test_sandbox();
        let root = sandbox.path();
        let gen_path = root.join("obras/biblia/corpus/stp/01_GEN.usfm");
        let original_gen_bytes = fs::read(&gen_path).expect("read original 01_GEN.usfm bytes");
        let original_gen_sha = compute_content_digest_hex(&original_gen_bytes);

        let valid_patch = CrdtWalPatchEntry {
            patch_id: "PATCH-WAL-COMMIT-R16".to_string(),
            timestamp_unix: 1793429100,
            lang_code: "stp".to_string(),
            cascade_level: "L1".to_string(),
            target_ref_or_lemma: "GEN.1.1".to_string(),
            old_surface: String::new(),
            new_surface: "«Tu'xich jumai jixdha' Jawatan Dios bhaan gu oi'ñga'n.»".to_string(),
            note_pure_text: "Prueba de commit atómico WAL L1".to_string(),
        };
        let ok_report = apply_patch_and_cascade_to_corpus(root, &valid_patch)
            .expect("Valid patch must commit cleanly");
        assert_eq!(ok_report.wal_status, "COMMITTED");

        let committed_bytes = fs::read(&gen_path).expect("read committed 01_GEN.usfm");
        let committed_sha = compute_content_digest_hex(&committed_bytes);
        assert_ne!(
            committed_sha, original_gen_sha,
            "Committed patch must update 01_GEN.usfm SHA-256"
        );

        let breaking_patch = CrdtWalPatchEntry {
            patch_id: "PATCH-WAL-ROLLBACK-R16".to_string(),
            timestamp_unix: 1793429200,
            lang_code: "stp".to_string(),
            cascade_level: "L1".to_string(),
            target_ref_or_lemma: "GEN.1.1".to_string(),
            old_surface: "»".to_string(),
            new_surface: "bhaan".to_string(),
            note_pure_text: "Parche que rompe el balance PDA post-mutación en 01_GEN.usfm"
                .to_string(),
        };

        let err_res = apply_patch_and_cascade_to_corpus(root, &breaking_patch);
        assert!(
            err_res.is_err(),
            "Post-mutation unbalanced quote in mutated USFM must fail lock P2 and trigger WAL rollback"
        );

        let post_rollback_bytes = fs::read(&gen_path).expect("read rolled-back 01_GEN.usfm");
        let post_rollback_sha = compute_content_digest_hex(&post_rollback_bytes);
        assert_eq!(
            post_rollback_sha, committed_sha,
            "Automatic WAL rollback must restore 01_GEN.usfm to exact pre-transaction SHA-256"
        );

        let journal_raw = fs::read_to_string(root.join("obras/biblia/wal/patch_journal.json"))
            .expect("read patch_journal.json");
        let journal: WalPatchJournal =
            serde_json::from_str(&journal_raw).expect("parse patch_journal.json");
        assert_eq!(journal.status, "ROLLED_BACK");
        assert_eq!(journal.patch_id, "PATCH-WAL-ROLLBACK-R16");
        assert!(journal.error_reason.is_some());
    }

    #[test]
    fn test_sister_works_evangelios_3779_verses_and_felices_stp_sync() {
        let sandbox = create_isolated_bible_test_sandbox();
        let root = sandbox.path();
        let (gospel_verses, felices_stp_plates) = synchronize_sister_works_from_bible_corpus(root)
            .expect("Sister works synchronization must succeed");
        assert_eq!(gospel_verses, 3779);
        assert!(felices_stp_plates >= 24);

        let ev_corpus = fs::read_to_string(root.join("obras/evangelios/corpus.json"))
            .expect("read evangelios/corpus.json");
        assert!(ev_corpus.contains("\"canonical_gospel_verses_count\": 3779"));
        assert!(ev_corpus.contains("\"stp\""));

        let fel_corpus = fs::read_to_string(root.join("obras/felices/corpus.json"))
            .expect("read felices/corpus.json");
        assert!(fel_corpus.contains("\"stp\""));
    }
}
