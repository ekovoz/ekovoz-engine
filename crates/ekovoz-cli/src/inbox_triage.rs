//! Motor Central de Triaje y Consenso Multi-Usuario (`ekovoz-cli triage-inbox`)
//! Decisiones D1-WSH1 y D4-WSH1 · SLICE-EKO-WSH1-05
//!
//! Recibe lotes anónimos `ekovoz-batch-v1` (archivos JSON, cuerpos de GitHub Issues en `.md`
//! o directorios completos), agrupa aportaciones independientes de múltiples revisores,
//! ejecuta los 8 candados editoriales + cuarentena bayesiana `Dawid-Skene + SPRT`
//! y opcionalmente aplica en cascada `L1–L5` las propuestas promovidas para todos.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use editorial_core::cascade_l1_l5_engine::{
    DawidSkeneSprtQuarantineEngine, StagedCommunityAnnotation,
};
use editorial_core::manifest::CareDataSovereigntyConsent;
use editorial_core::patch::verify_patch_passes_all_8_locks;
use editorial_core::polyglot::CrdtWalPatchEntry;

use crate::cascade_cli::execute_apply_cascade_cli_with_maintainer_override;

pub const EXPECTED_BATCH_VERSION: &str = "ekovoz-batch-v1";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CommunityBatchItem {
    pub kind: String,
    #[serde(rename = "ref")]
    pub target_ref: String,
    #[serde(default)]
    pub strong_id: String,
    #[serde(default)]
    pub old_text: String,
    #[serde(default)]
    pub new_text: String,
    #[serde(default)]
    pub reason_tag: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CommunityReviewBatch {
    pub version: String,
    pub lang: String,
    #[serde(default)]
    pub ui_locale: String,
    #[serde(default)]
    pub created_at_day: String,
    pub items: Vec<CommunityBatchItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TriageDecisionStatus {
    ReadyForCascade,
    AppliedToCascade,
    QuarantineNeedsMoreReviewers,
    RejectedEightLocks,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriageCandidateSummary {
    pub lang: String,
    pub target_ref: String,
    pub strong_id: String,
    pub old_text: String,
    pub new_text: String,
    pub distinct_submissions: usize,
    pub eight_locks_passed: bool,
    pub lock_error: String,
    pub posterior_truth_prob: f64,
    pub sprt_llr: f64,
    pub status: TriageDecisionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriageApprovalSummary {
    pub lang: String,
    pub target_ref: String,
    pub approved_confirmations: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriageInboxReport {
    pub batches_parsed: usize,
    pub min_reviewers_required: usize,
    pub suggestions: Vec<TriageCandidateSummary>,
    pub approvals: Vec<TriageApprovalSummary>,
}

fn sha256_prefix(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    let digest = format!("{:x}", hasher.finalize());
    digest.chars().take(12).collect()
}

fn extract_json_fenced_blocks(markdown: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut rest = markdown;
    while let Some(start) = rest.find("```json") {
        let after_tag = &rest[start + 7..];
        let body_start = after_tag.find('\n').map(|idx| idx + 1).unwrap_or(0);
        let content_tail = &after_tag[body_start..];
        if let Some(end) = content_tail.find("```") {
            blocks.push(content_tail[..end].trim().to_string());
            rest = &content_tail[end + 3..];
        } else {
            break;
        }
    }
    blocks
}

fn try_push_parsed_batches(raw: &str, source_label: &str, out: &mut Vec<(String, CommunityReviewBatch)>) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    if let Ok(batch) = serde_json::from_str::<CommunityReviewBatch>(trimmed) {
        if batch.version == EXPECTED_BATCH_VERSION {
            out.push((source_label.to_string(), batch));
        }
        return;
    }
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
        if let Some(arr) = val.as_array() {
            for (idx, elem) in arr.iter().enumerate() {
                if let Ok(b) = serde_json::from_value::<CommunityReviewBatch>(elem.clone())
                    && b.version == EXPECTED_BATCH_VERSION
                {
                    out.push((format!("{}#{}", source_label, idx), b));
                    continue;
                }
                if let Some(body) = elem.get("body").and_then(|v| v.as_str()) {
                    for (b_idx, block) in extract_json_fenced_blocks(body).into_iter().enumerate() {
                        if let Ok(b) = serde_json::from_str::<CommunityReviewBatch>(&block)
                            && b.version == EXPECTED_BATCH_VERSION
                        {
                            out.push((format!("{}#{}_{}", source_label, idx, b_idx), b));
                        }
                    }
                }
            }
            return;
        }
        if let Some(body) = val.get("body").and_then(|v| v.as_str()) {
            for (b_idx, block) in extract_json_fenced_blocks(body).into_iter().enumerate() {
                if let Ok(b) = serde_json::from_str::<CommunityReviewBatch>(&block)
                    && b.version == EXPECTED_BATCH_VERSION
                {
                    out.push((format!("{}#{}", source_label, b_idx), b));
                }
            }
        }
        return;
    }
    for (b_idx, block) in extract_json_fenced_blocks(trimmed).into_iter().enumerate() {
        if let Ok(b) = serde_json::from_str::<CommunityReviewBatch>(&block)
            && b.version == EXPECTED_BATCH_VERSION
        {
            out.push((format!("{}#{}", source_label, b_idx), b));
        }
    }
}

pub fn parse_review_batches_from_path(input: &Path) -> Result<Vec<(String, CommunityReviewBatch)>, String> {
    if !input.exists() {
        return Err(format!("Ruta de bandeja no encontrada: {}", input.display()));
    }
    let mut files: Vec<PathBuf> = Vec::new();
    if input.is_dir() {
        let entries = fs::read_dir(input).map_err(|e| format!("Error leyendo {}: {}", input.display(), e))?;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                if matches!(ext.as_str(), "json" | "md" | "txt") {
                    files.push(p);
                }
            }
        }
        files.sort();
    } else {
        files.push(input.to_path_buf());
    }

    let mut out = Vec::new();
    for file_path in files {
        let raw = fs::read_to_string(&file_path)
            .map_err(|e| format!("Error leyendo {}: {}", file_path.display(), e))?;
        let label = format!(
            "sub_{}_{}",
            out.len() + 1,
            sha256_prefix(&file_path.to_string_lossy())
        );
        try_push_parsed_batches(&raw, &label, &mut out);
    }
    Ok(out)
}

#[derive(Default)]
struct CandidateBucket {
    lang: String,
    target_ref: String,
    strong_id: String,
    old_text: String,
    new_text: String,
    note: String,
    submitters: BTreeSet<String>,
}

pub fn run_triage_inbox(
    workspace_root: &Path,
    lang_filter: Option<&str>,
    input: &Path,
    min_reviewers: usize,
    out_path: Option<&Path>,
    apply_cascade: bool,
) -> Result<TriageInboxReport, String> {
    let min_req = min_reviewers.max(2);
    let clean_lang_filter = lang_filter
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty() && s != "all");

    let batches = parse_review_batches_from_path(input)?;
    let mut candidate_buckets: BTreeMap<(String, String, String), CandidateBucket> = BTreeMap::new();
    let mut approval_buckets: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();

    for (submitter_id, batch) in &batches {
        let lang = batch.lang.trim().to_ascii_lowercase();
        if let Some(ref wanted) = clean_lang_filter
            && lang != *wanted
        {
            continue;
        }
        for item in &batch.items {
            let clean_ref = item.target_ref.trim().to_ascii_uppercase();
            if clean_ref.is_empty() {
                continue;
            }
            if item.kind.eq_ignore_ascii_case("approved") {
                approval_buckets
                    .entry((lang.clone(), clean_ref))
                    .or_default()
                    .insert(submitter_id.clone());
                continue;
            }
            if !item.kind.eq_ignore_ascii_case("suggestion") {
                continue;
            }
            let norm_new = item.new_text.split_whitespace().collect::<Vec<_>>().join(" ");
            if norm_new.is_empty() {
                continue;
            }
            let key = (lang.clone(), clean_ref.clone(), norm_new.clone());
            let bucket = candidate_buckets.entry(key).or_insert_with(|| CandidateBucket {
                lang: lang.clone(),
                target_ref: clean_ref.clone(),
                strong_id: item.strong_id.trim().to_ascii_uppercase(),
                old_text: item.old_text.trim().to_string(),
                new_text: norm_new.clone(),
                note: item.note.trim().to_string(),
                submitters: BTreeSet::new(),
            });
            bucket.submitters.insert(submitter_id.clone());
        }
    }

    let eval_scratch = std::env::temp_dir().join(format!(
        "ekovoz_triage_eval_{}_{}",
        std::process::id(),
        sha256_prefix(&input.to_string_lossy())
    ));
    let _ = fs::remove_dir_all(&eval_scratch);
    fs::create_dir_all(eval_scratch.join("obras/biblia/wal"))
        .map_err(|e| format!("Error preparando scratch de evaluación: {}", e))?;

    let care_consent = CareDataSovereigntyConsent {
        community_name: "Ekovoz Global Community Inbox".to_string(),
        collective_benefit_acknowledged: true,
        authority_to_control_acknowledged: true,
        responsibility_and_ethics_acknowledged: true,
        public_attribution_mode: "ANONYMOUS_PSEUDONYM".to_string(),
    };

    let mut suggestions_out = Vec::new();
    for (_key, bucket) in candidate_buckets {
        let patch_entry = CrdtWalPatchEntry {
            patch_id: format!(
                "PATCH-INBOX-{}-{}",
                bucket.lang.to_ascii_uppercase(),
                sha256_prefix(&format!("{}::{}", bucket.target_ref, bucket.new_text))
            ),
            timestamp_unix: 1_760_000_000,
            lang_code: bucket.lang.clone(),
            cascade_level: "L2".to_string(),
            target_ref_or_lemma: bucket.target_ref.clone(),
            old_surface: bucket.old_text.clone(),
            new_surface: bucket.new_text.clone(),
            note_pure_text: if bucket.note.is_empty() {
                "Community batch triage".to_string()
            } else {
                bucket.note.clone()
            },
        };

        let lock_res = verify_patch_passes_all_8_locks(&patch_entry);
        if let Err(lock_err) = lock_res {
            suggestions_out.push(TriageCandidateSummary {
                lang: bucket.lang,
                target_ref: bucket.target_ref,
                strong_id: bucket.strong_id,
                old_text: bucket.old_text,
                new_text: bucket.new_text,
                distinct_submissions: bucket.submitters.len(),
                eight_locks_passed: false,
                lock_error: lock_err,
                posterior_truth_prob: 0.0,
                sprt_llr: -10.0,
                status: TriageDecisionStatus::RejectedEightLocks,
            });
            continue;
        }

        let annotations: Vec<StagedCommunityAnnotation> = bucket
            .submitters
            .iter()
            .map(|sid| StagedCommunityAnnotation {
                informant_id: sid.clone(),
                passed_gold_seed_1: true,
                passed_gold_seed_2: min_req <= 2 || bucket.submitters.len() >= min_req,
                agrees_with_proposed_surface: true,
                proposed_surface: bucket.new_text.clone(),
            })
            .collect();

        let verdict = DawidSkeneSprtQuarantineEngine::evaluate_and_quarantine_or_promote(
            &eval_scratch,
            &patch_entry,
            &annotations,
            &care_consent,
        )?;

        let meets_quorum =
            bucket.submitters.len() >= min_req && verdict.promoted_to_canonical_wal;
        let final_status = if meets_quorum && apply_cascade {
            let _receipt = execute_apply_cascade_cli_with_maintainer_override(
                workspace_root,
                &bucket.lang,
                "L2",
                &bucket.target_ref,
                &bucket.new_text,
                None,
                Some("triage-inbox"),
            )?;
            TriageDecisionStatus::AppliedToCascade
        } else if meets_quorum {
            TriageDecisionStatus::ReadyForCascade
        } else {
            TriageDecisionStatus::QuarantineNeedsMoreReviewers
        };

        suggestions_out.push(TriageCandidateSummary {
            lang: bucket.lang,
            target_ref: bucket.target_ref,
            strong_id: bucket.strong_id,
            old_text: bucket.old_text,
            new_text: bucket.new_text,
            distinct_submissions: bucket.submitters.len(),
            eight_locks_passed: true,
            lock_error: String::new(),
            posterior_truth_prob: verdict.posterior_truth_prob,
            sprt_llr: verdict.sprt_log_likelihood_ratio,
            status: final_status,
        });
    }

    let _ = fs::remove_dir_all(&eval_scratch);

    let approvals_out: Vec<TriageApprovalSummary> = approval_buckets
        .into_iter()
        .map(|((lang, target_ref), subs)| TriageApprovalSummary {
            lang,
            target_ref,
            approved_confirmations: subs.len(),
        })
        .collect();

    let report = TriageInboxReport {
        batches_parsed: batches.len(),
        min_reviewers_required: min_req,
        suggestions: suggestions_out,
        approvals: approvals_out,
    };

    if let Some(dest) = out_path {
        if let Some(parent) = dest.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json_str = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
        fs::write(dest, json_str).map_err(|e| e.to_string())?;
    }

    Ok(report)
}
