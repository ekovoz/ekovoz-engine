//! Emisión genérica y comprimida con Zstd de talleres Tier 2 (`packs/taller/<lang>.json.zst`, `SLICE-EKO-SC-B04`).
//! Preserva `web/data/field_workshop_stp.json` por compatibilidad mientras escala sin límite bajo `web/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use editorial_core::web_shards::write_atomic;
use serde_json::{Value, json};

use crate::web_data::corpora_registry::{
    CorporaRegistryEntry, load_and_validate_corpora_registry,
};

fn sanitize_lang_slug(lang_code: &str) -> Result<String, String> {
    let clean = lang_code.trim().to_ascii_lowercase();
    if clean.is_empty()
        || !clean
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err(format!("Invalid workshop lang_code: '{lang_code}'"));
    }
    Ok(clean)
}

/// Comprime y escribe atómicamente el payload JSON del taller en `packs/taller/<lang>.json.zst`.
pub fn emit_generic_tier2_workshop_zst(
    workspace_root: &Path,
    lang_code: &str,
    payload: &Value,
) -> Result<(PathBuf, usize), String> {
    let clean = sanitize_lang_slug(lang_code)?;
    let raw_bytes = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
    let compressed =
        zstd::stream::encode_all(raw_bytes.as_slice(), 19).map_err(|e| e.to_string())?;
    let out_path = workspace_root
        .join("packs/taller")
        .join(format!("{clean}.json.zst"));
    write_atomic(&out_path, &compressed)?;
    Ok((out_path, compressed.len()))
}

fn resolve_missing_ot_books_for_entry(
    workspace_root: &Path,
    entry: &CorporaRegistryEntry,
) -> Vec<String> {
    use std::io::Read;
    let all_specs = editorial_core::polyglot::canonical_66_books_specs();
    let ek_path = workspace_root
        .join("packs")
        .join(format!("{}.ekpack", entry.lang_code));
    if let Ok(mut f) = std::fs::File::open(&ek_path) {
        let mut hdr = [0u8; 64];
        if f.read_exact(&mut hdr).is_ok() && &hdr[0..3] == b"EV3" {
            let tiers_17b = &hdr[26..43];
            let missing: Vec<String> = all_specs
                .iter()
                .enumerate()
                .filter(|(idx, spec)| {
                    spec.book_number <= 39
                        && editorial_core::pack::unpack_book_epistemic_tier_2bit(tiers_17b, *idx)
                            >= 0b10
                })
                .map(|(_, spec)| spec.usfm_code.clone())
                .collect();
            if !missing.is_empty() {
                return missing;
            }
        }
    }
    let ot_present = entry.ot_books.min(39) as usize;
    all_specs
        .iter()
        .filter(|s| s.book_number <= 39)
        .skip(ot_present)
        .map(|s| s.usfm_code.clone())
        .collect()
}

fn build_generic_tier2_payload(workspace_root: &Path, entry: &CorporaRegistryEntry) -> Value {
    let missing_ot_books = resolve_missing_ot_books_for_entry(workspace_root, entry);
    let ot_books_pending = missing_ot_books.len();
    let dryer = crate::invariants::p8_dryer_lexicons::dryer_profile_for_lang(&entry.lang_code);
    let family = crate::web_data::corpora_registry::sil_language_family(&entry.iso639_3)
        .unwrap_or("Unclassified");
    let typology_rule = format!(
        "{} ({:?}/{:?}, case_dom={}, v2={})",
        family, dryer.sv_order, dryer.vo_order, dryer.has_case_or_dom, dryer.has_v2_fronting
    );
    let missing_set: std::collections::BTreeSet<&str> =
        missing_ot_books.iter().map(|s| s.as_str()).collect();
    let wave_defs: &[(u8, &str, &str, &[&str], &str)] = &[
        (
            1,
            "WAVE_1_PENTATEUCH_NARRATIVE",
            "Wave 1 · Pentateuch Narrative & Origins",
            &["GEN", "EXO", "RUT", "JON"],
            "ACTIVE_SEED",
        ),
        (
            2,
            "WAVE_2_DEUTERONOMISTIC_HISTORY",
            "Wave 2 · Covenant History & Return",
            &["JOS", "JDG", "1SA", "2SA", "1KI", "2KI", "EZR", "NEH", "EST"],
            "QUEUED",
        ),
        (
            3,
            "WAVE_3_PSALTER_AND_WISDOM",
            "Wave 3 · Liturgical Psalter & Wisdom",
            &["PSA", "PRO", "ECC"],
            "ACTIVE_LITURGY",
        ),
        (
            4,
            "WAVE_4_PROPHETS",
            "Wave 4 · Major & Minor Prophets",
            &["ISA", "JER", "LAM", "HOS", "AMO", "MIC", "HAB", "ZEC", "MAL"],
            "HIGH_ENTROPY",
        ),
        (
            5,
            "WAVE_5_APOCALYPTIC_POETRY",
            "Wave 5 · Legal & Apocalyptic Corpus",
            &["JOB", "EZK", "DAN", "SNG", "LEV", "NUM", "DEU"],
            "EXPERT_REVIEW",
        ),
    ];
    let waves: Vec<Value> = wave_defs
        .iter()
        .filter_map(|(num, id, title, books, st)| {
            let pending: Vec<&str> = books
                .iter()
                .copied()
                .filter(|b| missing_set.contains(b))
                .collect();
            if pending.is_empty() {
                None
            } else {
                Some(json!({
                    "wave": num,
                    "id": id,
                    "title": title,
                    "books": pending,
                    "status": st,
                }))
            }
        })
        .collect();

    let artifacts = json!([
        { "id": "01_diccionario", "file": format!("01_lexicon_{}_bridge.tsv", entry.lang_code), "label": "Lexicon Strong <-> Bridge Gloss (TSV)" },
        { "id": "02_concordancia", "file": format!("02_concordance_{}.tsv", entry.lang_code), "label": "Root Exhaustive Concordance (TSV)" },
        { "id": "03_plantilla", "file": format!("03_field_patches_{}.toml", entry.lang_code), "label": "Field Review Patches L1-L5 (TOML)" },
        { "id": "04_onomasticon", "file": "04_onomasticon_biblical_3100.tsv", "label": "Biblical Onomasticon (TSV)" },
        { "id": "05_realia", "file": "05_cultural_realia_1800.tsv", "label": "Cultural Realia & Flora/Fauna (TSV)" },
        { "id": "06_celf250", "file": "06_elicitation_celf_250.tsv", "label": "Typological Elicitation Ladder (TSV)" }
    ]);

    json!({
        "schema": "ekovoz.field_workshop_generic.v2",
        "lang_code": entry.lang_code,
        "iso639_3": entry.iso639_3,
        "ebible_id": entry.ebible_id,
        "source_provider": entry.source_provider,
        "tier": entry.tier,
        "ot_books": entry.ot_books,
        "nt_books": entry.nt_books,
        "expected_books": entry.expected_books,
        "ot_books_pending": ot_books_pending,
        "missing_ot_books": missing_ot_books,
        "language_family": family,
        "typology_rule": typology_rule,
        "entropy_class": entry.entropy_class,
        "script": entry.script,
        "macro_region_id": entry.macro_region_id,
        "status": "ACTIVE_TIER2_WORKSHOP",
        "canonical_5_ot_translation_waves": waves,
        "taller_cc0_artifacts": artifacts,
    })
}

/// Emite `packs/taller/<lang>.json.zst` para cada corpus activo Tier 2 en `corpora_registry.toml`
/// (incluyendo `stp` con su payload completo).
pub fn emit_all_active_tier2_workshops_zst(
    workspace_root: &Path,
    stp_payload: &Value,
) -> Result<Vec<(String, usize)>, String> {
    let mut tier2_entries: BTreeMap<String, Option<CorporaRegistryEntry>> = BTreeMap::new();
    if workspace_root
        .join("obras/biblia/corpora_registry.toml")
        .is_file()
    {
        let registry = load_and_validate_corpora_registry(workspace_root)?;
        for entry in registry.corpus {
            if entry.tier == 2 && entry.status == "active" {
                let clean = entry.lang_code.trim().to_ascii_lowercase();
                tier2_entries.insert(clean, Some(entry));
            }
        }
    }
    tier2_entries.entry("stp".to_string()).or_insert(None);

    let mut emitted = Vec::with_capacity(tier2_entries.len());
    for (clean_lang, maybe_entry) in tier2_entries {
        let (_, zst_bytes) = if clean_lang == "stp" {
            emit_generic_tier2_workshop_zst(workspace_root, "stp", stp_payload)?
        } else {
            let entry = maybe_entry.ok_or_else(|| {
                format!("Missing registry metadata for active Tier 2 lang '{clean_lang}'")
            })?;
            let payload = build_generic_tier2_payload(workspace_root, &entry);
            emit_generic_tier2_workshop_zst(workspace_root, &clean_lang, &payload)?
        };
        emitted.push((clean_lang, zst_bytes));
    }
    Ok(emitted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn emits_zstd_roundtrip_workshop_for_stp_and_real_non_stp_tier2() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        fs::create_dir_all(root.join("obras/biblia")).expect("mkdir");
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            r#"schema_version = "2.0.0"

[[corpus]]
lang_code = "stp"
iso639_3 = "stp"
ebible_id = "stp-sil-2016"
source_provider = "local"
tier = 2
ot_books = 0
nt_books = 27
expected_books = 27
script = "Latn"
spdx_license = "CC-BY-4.0"
macro_region_id = 1
entropy_class = "UtoAztecanPolysyntheticVso"
versification_hint = "eng"
status = "active"

[[corpus]]
lang_code = "hrv"
iso639_3 = "hrv"
ebible_id = "hrv"
source_provider = "ebible"
tier = 2
ot_books = 38
nt_books = 27
expected_books = 65
script = "Latn"
spdx_license = "PD"
macro_region_id = 4
entropy_class = "IndoEuropeanAlphabetic"
versification_hint = "eng"
status = "active"
"#,
        )
        .expect("write registry");

        let stp_payload = json!({
            "schema": "ekovoz.field_workshop_stp.v1",
            "available_workshop_langs": ["stp"],
            "stp_vso_classifier_phrase": "jir / cham (Willett 1991)",
            "canonical_5_ot_translation_waves": [{ "wave": 1 }],
            "taller_cc0_artifacts": [{ "id": "01_diccionario" }],
        });

        let emitted =
            emit_all_active_tier2_workshops_zst(root, &stp_payload).expect("emit tier2 workshops");
        assert_eq!(emitted.len(), 2);

        for lang in ["stp", "hrv"] {
            let zst_path = root.join("packs/taller").join(format!("{lang}.json.zst"));
            assert!(zst_path.is_file(), "missing {}", zst_path.display());
            let raw_compressed = fs::read(&zst_path).expect("read zst");
            let decoded =
                zstd::stream::decode_all(raw_compressed.as_slice()).expect("zstd decode");
            let json_str = std::str::from_utf8(&decoded).expect("utf8");
            let parsed: Value = serde_json::from_str(json_str).expect("parse json");
            if lang == "stp" {
                assert_eq!(parsed, stp_payload);
            } else {
                assert_eq!(parsed["schema"], "ekovoz.field_workshop_generic.v2");
                assert_eq!(parsed["lang_code"], "hrv");
                assert_eq!(parsed["ot_books_pending"], 1);
                assert_eq!(parsed["language_family"], "Indo-European");
                assert!(!json_str.contains("stp"));
                assert!(!json_str.contains("Willett"));
                assert!(!json_str.contains("jir / cham"));
            }
        }
    }
}
