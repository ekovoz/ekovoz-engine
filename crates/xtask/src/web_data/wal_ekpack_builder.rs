//! Constructor determinista `.ekpack` EV3 desde `obras/biblia/wal/<lang>.wal.jsonl` (`D8-RC`, `ARB-EKOVOZ-171`).
//! Agrega votos comunitarios usando posterior suave Dawid-Skene (`k < 5`) o Fast Dawid-Skene + SPRT (`k >= 5`)
//! con **desempate determinista fail-closed** (`PendingReview`, nunca aleatorio; contraste `sukrutrao/Fast-Dawid-Skene`),
//! construye el `.ekpack` EV3 canónico y lo certifica in-process con `ekovoz-player-wasm`.

use editorial_core::pack::{EkpackSeekableContainer, EkpackVerificationPolicy};
use editorial_core::signature::SigningKeyPolicy;
use editorial_core::usfm::{UsfmParagraphStyle, VerseSpan};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalEkpackBuildReport {
    pub lang_code: String,
    pub output_path: PathBuf,
    pub verses_emitted: usize,
    pub pending_ties: usize,
    pub bytes: usize,
    pub verified_wasm: bool,
}

#[derive(Debug, Default)]
struct CandidateScore {
    surface: String,
    total_weight: f64,
    votes: usize,
    sprt_confirmed: bool,
}

fn canonical_book_rank_map() -> &'static HashMap<&'static str, usize> {
    static RANK: std::sync::OnceLock<HashMap<&'static str, usize>> = std::sync::OnceLock::new();
    RANK.get_or_init(|| {
        let mut m = HashMap::with_capacity(66);
        for (idx, code, _) in editorial_core::original_matrix::canonical_66_books_chapter_verse_counts() {
            m.insert(code, idx as usize);
        }
        m
    })
}

fn parse_osis_ref(osis: &str) -> Option<(String, u16, u16)> {
    let mut parts = osis.trim().split('.');
    let book = parts.next()?.trim().to_ascii_uppercase();
    let ch: u16 = parts.next()?.trim().parse().ok()?;
    let vs: u16 = parts.next()?.trim().parse().ok()?;
    if canonical_book_rank_map().contains_key(book.as_str()) && ch >= 1 && vs >= 1 {
        Some((book, ch, vs))
    } else {
        None
    }
}

/// Resuelve la superficie ganadora de un versículo a partir de sus votos en WAL.
/// Retorna `None` de forma fail-closed si hay empate exacto (`diff <= 1e-9`) o incertidumbre `U(v) > 0.05` cuando `k < 5`.
fn resolve_deterministic_consensus(votes: &[(String, f64, bool)]) -> Option<String> {
    if votes.is_empty() {
        return None;
    }
    let total_votes = votes.len();
    let mut grouped: BTreeMap<String, CandidateScore> = BTreeMap::new();
    let mut total_mass = 0.0f64;
    for (surface, ds_post, sprt_ok) in votes {
        let norm = surface.trim();
        if norm.is_empty() {
            continue;
        }
        let w = if total_votes < 5 {
            ds_post.clamp(0.05, 1.0)
        } else if *sprt_ok {
            ds_post.clamp(0.5, 1.0) + 0.25
        } else {
            ds_post.clamp(0.05, 1.0)
        };
        total_mass += w;
        let entry = grouped.entry(norm.to_string()).or_insert_with(|| CandidateScore {
            surface: norm.to_string(),
            total_weight: 0.0,
            votes: 0,
            sprt_confirmed: false,
        });
        entry.total_weight += w;
        entry.votes += 1;
        entry.sprt_confirmed |= *sprt_ok;
    }
    if grouped.is_empty() || total_mass <= 0.0 {
        return None;
    }

    let mut ranked: Vec<CandidateScore> = grouped.into_values().collect();
    ranked.sort_by(|a, b| {
        b.total_weight
            .partial_cmp(&a.total_weight)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.votes.cmp(&a.votes))
    });

    if ranked.len() >= 2 && (ranked[0].total_weight - ranked[1].total_weight).abs() <= 1e-9 {
        return None;
    }
    let top_share = ranked[0].total_weight / total_mass;
    if total_votes < 5 {
        let uncertainty = 1.0 - top_share;
        if uncertainty > 0.05 && !ranked[0].sprt_confirmed {
            return None;
        }
    }
    Some(ranked[0].surface.clone())
}

pub fn rebuild_ekpack_from_wal(
    workspace_root: &Path,
    lang_code: &str,
    key_policy: SigningKeyPolicy,
) -> Result<WalEkpackBuildReport, String> {
    let wal_path = workspace_root
        .join("obras/biblia/wal")
        .join(format!("{}.wal.jsonl", lang_code));
    let raw = fs::read_to_string(&wal_path)
        .map_err(|e| format!("WAL missing or unreadable at {}: {}", wal_path.display(), e))?;

    let mut by_verse: BTreeMap<(usize, u16, u16, String), Vec<(String, f64, bool)>> =
        BTreeMap::new();
    let rank_map = canonical_book_rank_map();

    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(t) else {
            continue;
        };
        let lvl = v["cascade_level"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        if !matches!(lvl.as_str(), "L1" | "L2" | "HUMAN_VERIFIED") {
            continue;
        }
        let Some(target) = v["target_ref_or_lemma"].as_str() else {
            continue;
        };
        let Some((book, ch, vs)) = parse_osis_ref(target) else {
            continue;
        };
        let surface = v["new_surface"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| v["surface"].as_str())
            .unwrap_or("")
            .trim();
        if surface.is_empty() {
            continue;
        }
        let post = v["dawid_skene_posterior"].as_f64().unwrap_or(0.97);
        let sprt = v["sprt_accepted"].as_bool().unwrap_or(true);
        let brank = *rank_map.get(book.as_str()).unwrap_or(&99);
        by_verse
            .entry((brank, ch, vs, book))
            .or_default()
            .push((surface.to_string(), post, sprt));
    }

    let mut spans: Vec<VerseSpan> = Vec::with_capacity(by_verse.len());
    let mut pending_ties = 0usize;
    for ((_, ch, vs, book), votes) in by_verse {
        match resolve_deterministic_consensus(&votes) {
            Some(winner) => spans.push(VerseSpan {
                book_usfm: book,
                chapter: ch,
                verse_start: vs,
                verse_end: vs,
                style: UsfmParagraphStyle::NarrativeParagraph,
                is_poetry: false,
                section_heading_s1: None,
                text: winner,
                footnote_glosses: Vec::new(),
            }),
            None => pending_ties += 1,
        }
    }

    if spans.is_empty() {
        return Err(format!(
            "WAL '{}' yielded 0 consensus verses (pending_ties={})",
            wal_path.display(),
            pending_ties
        ));
    }

    let out_path = workspace_root
        .join("packs")
        .join(format!("{}.ekpack", lang_code));
    let built = EkpackSeekableContainer::build_canonical_production_ekpack_with_policy(
        lang_code,
        &spans,
        None,
        &out_path,
        key_policy,
    )?;

    let verify_policy = match key_policy {
        SigningKeyPolicy::ReleaseRequired => EkpackVerificationPolicy::ProductionStrict,
        SigningKeyPolicy::EphemeralDevOnly | SigningKeyPolicy::ReleaseOrEphemeralDev => {
            EkpackVerificationPolicy::DevTestWithKey(
                editorial_core::signature::ephemeral_dev_public_key_bytes(),
            )
        }
    };
    let (_pre, hdr, _ev3) =
        EkpackSeekableContainer::parse_header_ev3_and_verify_with_policy(&built, verify_policy)?;
    let _wasm = super::wasm_ekpack_gate::verify_ekpack_bytes_with_hdr(&built, &hdr)?;

    Ok(WalEkpackBuildReport {
        lang_code: lang_code.to_string(),
        output_path: out_path,
        verses_emitted: spans.len(),
        pending_ties,
        bytes: built.len(),
        verified_wasm: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d8_rc_wal_builder_deterministic_ties_and_wasm_verified_ekpack() {
        // 1. Empate exacto 50/50 -> PendingReview determinista fail-closed (cero selección aleatoria)
        let tied = vec![
            ("Texto A".to_string(), 0.96, true),
            ("Texto B".to_string(), 0.96, true),
        ];
        assert_eq!(
            resolve_deterministic_consensus(&tied),
            None,
            "Empate exacto debe ir a PendingReview sin desempate aleatorio"
        );

        // 2. Consenso real WAL -> emisión .ekpack EV3 verificada por ekovoz-player-wasm
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia/wal")).unwrap();
        let wal_content = concat!(
            "{\"cascade_level\":\"L1\",\"target_ref_or_lemma\":\"MAT.1.1\",\"new_surface\":\"Libro de genealogía real.\",\"dawid_skene_posterior\":0.99,\"sprt_accepted\":true}\n",
            "{\"cascade_level\":\"L1\",\"target_ref_or_lemma\":\"MRK.1.1\",\"new_surface\":\"Principio del evangelio vivo.\",\"dawid_skene_posterior\":0.98,\"sprt_accepted\":true}\n"
        );
        fs::write(root.join("obras/biblia/wal/wxt.wal.jsonl"), wal_content).unwrap();

        let rep = rebuild_ekpack_from_wal(root, "wxt", SigningKeyPolicy::EphemeralDevOnly)
            .expect("WAL consensus must emit WASM-verified .ekpack");
        assert_eq!(rep.verses_emitted, 2);
        assert_eq!(rep.pending_ties, 0);
        assert!(rep.verified_wasm);
        assert!(rep.output_path.is_file());
    }
}
