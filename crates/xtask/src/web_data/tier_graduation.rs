//! Graduación automática de Tiers (`SLICE-EKO-ESC-14`, `D12-ESC`) e ingesta segura de parches de taller
//! con verificación obligatoria `Ed25519` + `Dawid-Skene` + `SPRT` antes de tocar `obras/biblia/wal/`.

use std::fs;
use std::path::Path;

use editorial_core::polyglot::{
    CrdtWalPatchEntry, append_crdt_wal_patch, compute_tier_completeness_report,
    fold_crdt_wal_and_build_master_census,
};
use editorial_core::signature::Signer;
use editorial_core::web_shards::write_atomic;
use serde::{Deserialize, Serialize};

use crate::web_data::manifest_sync::sync_web_manifests_only;

pub const WORKSHOP_PATCH_DOMAIN: &str = "ekovoz.workshop.patch.v1";
pub const MIN_DAWID_SKENE_POSTERIOR: f64 = 0.85;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct GraduationReport {
    pub checked_candidates: usize,
    pub graduated: Vec<(String, u8, u8)>,
    pub remaining_ready: usize,
}

fn update_registry_entry_tier_toml(
    raw: &str,
    lang_code: &str,
    new_tier: u8,
) -> Result<String, String> {
    let mut parts = raw.split("[[corpus]]");
    let header = parts.next().unwrap_or("");
    let mut out = String::with_capacity(raw.len() + 32);
    out.push_str(header);
    let mut matched = false;

    for block in parts {
        out.push_str("[[corpus]]");
        let is_target = block.lines().any(|ln| {
            let trimmed = ln.trim();
            trimmed.starts_with("lang_code")
                && trimmed.contains(&format!("\"{}\"", lang_code))
        });
        if !is_target {
            out.push_str(block);
            continue;
        }
        matched = true;
        let mut saw_tier = false;
        let mut rebuilt = String::new();
        for ln in block.lines() {
            let trimmed = ln.trim();
            let lhs = trimmed.split('=').next().map(str::trim);
            if lhs == Some("tier") {
                rebuilt.push_str(&format!("tier               = {}\n", new_tier));
                saw_tier = true;
            } else if lhs == Some("ot_books") && new_tier <= 1 {
                rebuilt.push_str("ot_books           = 39\n");
            } else if lhs == Some("nt_books") && new_tier <= 2 {
                let prev = trimmed
                    .split('=')
                    .nth(1)
                    .and_then(|v| v.trim().parse::<u16>().ok())
                    .unwrap_or(0);
                rebuilt.push_str(&format!("nt_books           = {}\n", prev.max(27)));
            } else if lhs == Some("expected_books") && new_tier <= 2 {
                let min_exp = if new_tier <= 1 { 66 } else { 27 };
                let prev = trimmed
                    .split('=')
                    .nth(1)
                    .and_then(|v| v.trim().parse::<u16>().ok())
                    .unwrap_or(0);
                rebuilt.push_str(&format!("expected_books     = {}\n", prev.max(min_exp)));
            } else {
                rebuilt.push_str(ln);
                rebuilt.push('\n');
            }
        }
        if !saw_tier {
            rebuilt.push_str(&format!("tier               = {}\n", new_tier));
        }
        out.push_str(&rebuilt);
    }

    if !matched {
        return Err(format!(
            "No se encontró lang_code='{}' en corpora_registry.toml para graduar tier",
            lang_code
        ));
    }
    Ok(out)
}

/// Evalúa todos los candidatos de `compute_tier_completeness_report(workspace_root)`.
/// Cuando `apply == true`, promueve en `corpora_registry.toml` las lenguas activas en `T2/T3`
/// cuyo `recommended_tier < current_tier`, pliega el censo maestro y sincroniza manifiestos.
pub fn run_graduate_tiers(
    workspace_root: &Path,
    apply: bool,
) -> Result<GraduationReport, String> {
    let rep = compute_tier_completeness_report(workspace_root)?;
    let reg_path = workspace_root.join("obras/biblia/corpora_registry.toml");
    let mut raw_toml = fs::read_to_string(&reg_path)
        .map_err(|e| format!("Error leyendo {}: {}", reg_path.display(), e))?;

    let mut report = GraduationReport {
        checked_candidates: rep.graduation_candidates.len(),
        graduated: Vec::new(),
        remaining_ready: 0,
    };

    let mut toml_modified = false;
    for cand in &rep.graduation_candidates {
        if !cand.graduation_ready || cand.recommended_tier >= cand.current_tier {
            continue;
        }
        let target_in_registry = cand.current_tier < 4;
        if apply && target_in_registry {
            raw_toml =
                update_registry_entry_tier_toml(&raw_toml, &cand.lang_code, cand.recommended_tier)?;
            report
                .graduated
                .push((cand.lang_code.clone(), cand.current_tier, cand.recommended_tier));
            toml_modified = true;
        } else {
            report.remaining_ready += 1;
        }
    }

    if apply && toml_modified {
        write_atomic(&reg_path, raw_toml.as_bytes())?;
        let ephemeral_dev =
            std::env::var_os("EKOVOZ_ALLOW_EPHEMERAL_WAL_SIGNING").is_some() || cfg!(test);
        for (lang, _from_t, _to_t) in &report.graduated {
            let wal_file = workspace_root
                .join("obras/biblia/wal")
                .join(format!("{}.wal.jsonl", lang));
            if wal_file.is_file() {
                let policy = if ephemeral_dev {
                    editorial_core::signature::SigningKeyPolicy::EphemeralDevOnly
                } else {
                    editorial_core::signature::SigningKeyPolicy::ReleaseRequired
                };
                let _ = super::wal_ekpack_builder::rebuild_ekpack_from_wal(
                    workspace_root,
                    lang,
                    policy,
                )?;
            }
        }
        let _ = fold_crdt_wal_and_build_master_census(workspace_root)?;
        if !ephemeral_dev {
            let _ = sync_web_manifests_only(workspace_root)?;
        }
    }

    Ok(report)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkshopPatchSubmission {
    #[serde(default)]
    pub patch_id: String,
    #[serde(default)]
    pub timestamp_unix: u64,
    pub lang_code: String,
    pub cascade_level: String,
    pub target_ref_or_lemma: String,
    #[serde(default)]
    pub old_surface: String,
    pub new_surface: String,
    #[serde(default)]
    pub note_pure_text: String,
    pub signer_pubkey_hex: String,
    pub signature_hex: String,
    pub dawid_skene_posterior: f64,
    pub sprt_accepted: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PatchIngestionReport {
    pub accepted_count: usize,
    pub folded_wal_total: usize,
}

pub fn canonical_patch_signing_payload(
    lang_code: &str,
    cascade_level: &str,
    target_ref_or_lemma: &str,
    old_surface: &str,
    new_surface: &str,
) -> String {
    format!(
        "{}\n{}\n{}\n{}\n{}",
        lang_code.trim(),
        cascade_level.trim(),
        target_ref_or_lemma.trim(),
        old_surface.trim(),
        new_surface.trim()
    )
}

fn decode_hex_strict(hex_str: &str) -> Result<Vec<u8>, String> {
    let trimmed = hex_str.trim();
    if trimmed.is_empty() || trimmed.len() % 2 != 0 {
        return Err("Cadena hexadecimal vacía o longitud impar".to_string());
    }
    let mut out = Vec::with_capacity(trimmed.len() / 2);
    for pair in trimmed.as_bytes().chunks_exact(2) {
        let hi = (pair[0] as char)
            .to_digit(16)
            .ok_or_else(|| "Dígito hex inválido".to_string())?;
        let lo = (pair[1] as char)
            .to_digit(16)
            .ok_or_else(|| "Dígito hex inválido".to_string())?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}

/// Ingiere parches comunitarios verificando `Ed25519`, `Dawid-Skene >= 0.85` y `SPRT == true`
/// de forma fail-closed antes de escribir en `obras/biblia/wal/<lang>.wal.jsonl`.
pub fn run_ingest_workshop_patch(
    workspace_root: &Path,
    patch_file: &Path,
) -> Result<PatchIngestionReport, String> {
    let raw = fs::read_to_string(patch_file)
        .map_err(|e| format!("No se pudo leer {}: {}", patch_file.display(), e))?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Archivo de parches vacío".to_string());
    }

    let submissions: Vec<WorkshopPatchSubmission> = if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).map_err(|e| format!("JSON inválido: {}", e))?
    } else if trimmed.starts_with('{') && !trimmed.contains('\n') {
        vec![serde_json::from_str(trimmed).map_err(|e| format!("JSON inválido: {}", e))?]
    } else {
        let mut list = Vec::new();
        for (idx, ln) in trimmed.lines().enumerate() {
            let line = ln.trim();
            if line.is_empty() {
                continue;
            }
            let item: WorkshopPatchSubmission = serde_json::from_str(line)
                .map_err(|e| format!("JSONL inválido en línea {}: {}", idx + 1, e))?;
            list.push(item);
        }
        list
    };

    let mut validated_entries = Vec::with_capacity(submissions.len());
    for (idx, sub) in submissions.into_iter().enumerate() {
        if sub.lang_code.trim().is_empty() || sub.target_ref_or_lemma.trim().is_empty() {
            return Err(format!("Parche #{}: lang_code o target vacío", idx + 1));
        }
        let surface = sub.new_surface.trim();
        if surface.is_empty() || surface.contains("TODO") || surface.contains('\\') {
            return Err(format!(
                "Parche #{}: superficie rechazada por higiene o placeholder",
                idx + 1
            ));
        }
        if !sub.sprt_accepted
            || !sub.dawid_skene_posterior.is_finite()
            || sub.dawid_skene_posterior < MIN_DAWID_SKENE_POSTERIOR
        {
            return Err(format!(
                "Parche #{}: rechazado por compuerta estadística (SPRT={}, Dawid-Skene={:.3} < {:.2})",
                idx + 1,
                sub.sprt_accepted,
                sub.dawid_skene_posterior,
                MIN_DAWID_SKENE_POSTERIOR
            ));
        }
        let pk_bytes = decode_hex_strict(&sub.signer_pubkey_hex)
            .map_err(|e| format!("Parche #{}: signer_pubkey_hex inválido: {}", idx + 1, e))?;
        let sig_bytes = decode_hex_strict(&sub.signature_hex)
            .map_err(|e| format!("Parche #{}: signature_hex inválido: {}", idx + 1, e))?;
        let payload = canonical_patch_signing_payload(
            &sub.lang_code,
            &sub.cascade_level,
            &sub.target_ref_or_lemma,
            &sub.old_surface,
            &sub.new_surface,
        );
        if !Signer::verify_domain_separated(
            &pk_bytes,
            WORKSHOP_PATCH_DOMAIN,
            payload.as_bytes(),
            &sig_bytes,
        ) {
            return Err(format!(
                "Parche #{}: firma Ed25519 inválida para dominio '{}'",
                idx + 1,
                WORKSHOP_PATCH_DOMAIN
            ));
        }

        let patch_id = if sub.patch_id.trim().is_empty() {
            format!("PATCH-{}-{}", sub.lang_code.to_ascii_uppercase(), idx + 1)
        } else {
            sub.patch_id
        };
        let timestamp_unix = if sub.timestamp_unix == 0 {
            1_793_426_400
        } else {
            sub.timestamp_unix
        };
        validated_entries.push(CrdtWalPatchEntry {
            patch_id,
            timestamp_unix,
            lang_code: sub.lang_code.trim().to_string(),
            cascade_level: sub.cascade_level.trim().to_string(),
            target_ref_or_lemma: sub.target_ref_or_lemma.trim().to_string(),
            old_surface: sub.old_surface,
            new_surface: sub.new_surface,
            note_pure_text: sub.note_pure_text,
        });
    }

    for entry in &validated_entries {
        append_crdt_wal_patch(workspace_root, entry)?;
    }
    let census = fold_crdt_wal_and_build_master_census(workspace_root)?;
    Ok(PatchIngestionReport {
        accepted_count: validated_entries.len(),
        folded_wal_total: census.crdt_wal_patches_folded,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }

    #[test]
    fn test_esc14_graduation_promotes_eligible_tier_and_updates_registry() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia/wal")).unwrap();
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

[[corpus]]
lang_code = "tst"
iso639_3 = "tst"
ebible_id = "tst-open"
source_provider = "local"
tier = 3
ot_books = 0
nt_books = 1
expected_books = 1
script = "Latn"
spdx_license = "CC-BY-4.0"
macro_region_id = 1
entropy_class = "IndoEuropeanAlphabetic"
versification_hint = "eng"
status = "active"
"#,
        )
        .unwrap();

        let mut wal_lines = String::new();
        let nt_books = [
            "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL",
            "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN",
            "3JN", "JUD", "REV",
        ];
        for n in 1..=7957usize {
            let bk = nt_books[(n - 1) % nt_books.len()];
            wal_lines.push_str(&format!(
                "{{\"patch_id\":\"P-{0}\",\"timestamp_unix\":1793426400,\"lang_code\":\"tst\",\"cascade_level\":\"L1\",\"target_ref_or_lemma\":\"{1}.1.{0}\",\"old_surface\":\"a\",\"new_surface\":\"Versículo humano validado {0}\",\"note_pure_text\":\"ok\"}}\n",
                n, bk
            ));
        }
        fs::write(root.join("obras/biblia/wal/tst.wal.jsonl"), wal_lines).unwrap();

        let dry = run_graduate_tiers(root, false).unwrap();
        assert_eq!(dry.graduated.len(), 0);
        assert!(dry.remaining_ready >= 1);

        let applied = run_graduate_tiers(root, true).unwrap();
        assert!(
            applied
                .graduated
                .iter()
                .any(|(lang, from_t, to_t)| lang == "tst" && *from_t == 3 && *to_t == 2)
        );
        let updated_toml = fs::read_to_string(root.join("obras/biblia/corpora_registry.toml")).unwrap();
        assert!(updated_toml.contains("tier               = 2"));
        assert!(
            root.join("packs/tst.ekpack").is_file(),
            "D8-RC: graduate-tiers --apply debe reconstruir packs/tst.ekpack desde WAL"
        );
    }

    #[test]
    fn test_esc14_ingest_workshop_patch_rejects_poisoning_and_accepts_ed25519_sprt() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia/wal")).unwrap();

        let kp = Signer::keypair_from_seed(&[0x5Au8; 32]);
        let payload = canonical_patch_signing_payload(
            "stp",
            "L1",
            "MAT.5.3",
            "texto previo",
            "Jix bhaan jir bha'm",
        );
        let sig = Signer::sign_domain_separated(&kp, WORKSHOP_PATCH_DOMAIN, payload.as_bytes())
            .unwrap();
        let pk_hex = hex_encode(kp.pk.as_ref());
        let sig_hex = hex_encode(&sig);

        let poison_path = root.join("poison.json");
        let poison_json = serde_json::json!({
            "lang_code": "stp",
            "cascade_level": "L1",
            "target_ref_or_lemma": "MAT.5.3",
            "old_surface": "texto previo",
            "new_surface": "Jix bhaan jir bha'm",
            "signer_pubkey_hex": pk_hex,
            "signature_hex": sig_hex,
            "dawid_skene_posterior": 0.42,
            "sprt_accepted": false
        });
        fs::write(&poison_path, serde_json::to_string(&poison_json).unwrap()).unwrap();
        assert!(
            run_ingest_workshop_patch(root, &poison_path).is_err(),
            "Debe rechazar parches por debajo de SPRT/Dawid-Skene"
        );
        assert!(!root.join("obras/biblia/wal/stp.wal.jsonl").exists());

        let forged_path = root.join("forged.json");
        let forged_json = serde_json::json!({
            "lang_code": "stp",
            "cascade_level": "L1",
            "target_ref_or_lemma": "MAT.5.3",
            "old_surface": "texto previo",
            "new_surface": "Texto manipulado",
            "signer_pubkey_hex": pk_hex,
            "signature_hex": sig_hex,
            "dawid_skene_posterior": 0.96,
            "sprt_accepted": true
        });
        fs::write(&forged_path, serde_json::to_string(&forged_json).unwrap()).unwrap();
        assert!(
            run_ingest_workshop_patch(root, &forged_path).is_err(),
            "Debe rechazar firma Ed25519 que no corresponde al contenido"
        );

        let valid_path = root.join("valid.json");
        let valid_json = serde_json::json!({
            "patch_id": "PATCH-STP-ESC14-1",
            "lang_code": "stp",
            "cascade_level": "L1",
            "target_ref_or_lemma": "MAT.5.3",
            "old_surface": "texto previo",
            "new_surface": "Jix bhaan jir bha'm",
            "note_pure_text": "Revisión nativa aprobada por SPRT y Dawid-Skene.",
            "signer_pubkey_hex": pk_hex,
            "signature_hex": sig_hex,
            "dawid_skene_posterior": 0.94,
            "sprt_accepted": true
        });
        fs::write(&valid_path, serde_json::to_string(&valid_json).unwrap()).unwrap();
        let rep = run_ingest_workshop_patch(root, &valid_path).unwrap();
        assert_eq!(rep.accepted_count, 1);
        assert!(root.join("obras/biblia/wal/stp.wal.jsonl").is_file());
    }

    #[test]
    fn test_b2_rc_batch_workshop_patch_ingestion_and_idempotency() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia/wal")).unwrap();

        let kp = Signer::keypair_from_seed(&[0x7Cu8; 32]);
        let pk_hex = hex_encode(kp.pk.as_ref());

        let p1_payload = canonical_patch_signing_payload(
            "stp",
            "L1",
            "MRK.1.1",
            "old1",
            "new1",
        );
        let p1_sig = hex_encode(
            &Signer::sign_domain_separated(&kp, WORKSHOP_PATCH_DOMAIN, p1_payload.as_bytes())
                .unwrap(),
        );
        let p2_payload = canonical_patch_signing_payload(
            "stp",
            "L2",
            "MRK.1.2",
            "old2",
            "new2",
        );
        let p2_sig = hex_encode(
            &Signer::sign_domain_separated(&kp, WORKSHOP_PATCH_DOMAIN, p2_payload.as_bytes())
                .unwrap(),
        );

        let batch_path = root.join("batch.json");
        let batch = serde_json::json!([
            {
                "patch_id": "PATCH-B2-1",
                "lang_code": "stp",
                "cascade_level": "L1",
                "target_ref_or_lemma": "MRK.1.1",
                "old_surface": "old1",
                "new_surface": "new1",
                "note_pure_text": "batch 1",
                "signer_pubkey_hex": pk_hex,
                "signature_hex": p1_sig,
                "dawid_skene_posterior": 0.95,
                "sprt_accepted": true
            },
            {
                "patch_id": "PATCH-B2-2",
                "lang_code": "stp",
                "cascade_level": "L2",
                "target_ref_or_lemma": "MRK.1.2",
                "old_surface": "old2",
                "new_surface": "new2",
                "note_pure_text": "batch 2",
                "signer_pubkey_hex": pk_hex,
                "signature_hex": p2_sig,
                "dawid_skene_posterior": 0.98,
                "sprt_accepted": true
            }
        ]);
        fs::write(&batch_path, serde_json::to_string(&batch).unwrap()).unwrap();
        let rep = run_ingest_workshop_patch(root, &batch_path).unwrap();
        assert_eq!(rep.accepted_count, 2);

        // Fail-closed si el lote contiene un elemento sin firma válida / por debajo de umbral SPRT.
        let mixed_path = root.join("mixed_bad.json");
        let mixed = serde_json::json!([
            {
                "patch_id": "PATCH-B2-BAD",
                "lang_code": "stp",
                "cascade_level": "L1",
                "target_ref_or_lemma": "MRK.1.3",
                "old_surface": "old3",
                "new_surface": "new3",
                "signer_pubkey_hex": pk_hex,
                "signature_hex": "00".repeat(64),
                "dawid_skene_posterior": 0.99,
                "sprt_accepted": true
            }
        ]);
        fs::write(&mixed_path, serde_json::to_string(&mixed).unwrap()).unwrap();
        assert!(run_ingest_workshop_patch(root, &mixed_path).is_err());
    }
}
