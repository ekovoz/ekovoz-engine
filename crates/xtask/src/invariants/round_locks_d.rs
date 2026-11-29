//! Candado Determinista $\mathcal{P}_{32}$ (Ola `V2LH`: `GAP-V2LF-09` onomástica NT + multi-dominio,
//! `GAP-V2LF-06` abstención epistémica `stp` AT sin inyección española 1:1 con `stp_attention_map.tsv`,
//! y `GAP-V2LF-08` paquete offline verificable `ekovoz_fonts_bundle_v1.ekfonts` `EKF1` preservando `web/ <= 30 MB`).

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Audita materialmente en disco los 3 pilares de cierre de la Ola `V2LH` ($\mathcal{P}_{32}$).
pub fn verify_lock_p32_v2lh_onomastics_stp_abstention_and_offline_fonts_audit(
    workspace_root: &Path,
) -> Result<(), String> {
    // 1. GAP-V2LF-09: Suplemento NT, inmutabilidad 3100, reparación Strong NT y filtro H0430/SDBH
    let onom3100_raw = std::fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv"),
    )
    .map_err(|e| format!("Lock P32: missing biblical_onomasticon_3100.tsv: {e}"))?;
    let count_3100 = onom3100_raw
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .count();
    if count_3100 != 3100 {
        return Err(format!(
            "Lock P32 (D8-A): biblical_onomasticon_3100.tsv expected 3100 rows, got {count_3100}"
        ));
    }

    let nt_supp_raw = std::fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/biblical_onomasticon_nt_supplement.tsv"),
    )
    .map_err(|e| format!("Lock P32: missing biblical_onomasticon_nt_supplement.tsv: {e}"))?;
    let mut nt_supp_count = 0usize;
    for line in nt_supp_raw.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        nt_supp_count += 1;
        let oid = line.split('\t').next().unwrap_or("");
        if !oid.starts_with("ONO-NT-P-") && !oid.starts_with("ONO-NT-L-") {
            return Err(format!(
                "Lock P32 (D8-A): invalid untyped ID '{oid}' in biblical_onomasticon_nt_supplement.tsv"
            ));
        }
    }
    if nt_supp_count < 500 {
        return Err(format!(
            "Lock P32 (D8-A): biblical_onomasticon_nt_supplement.tsv expected >= 500 rows, got {nt_supp_count}"
        ));
    }

    let tsv_dir = workspace_root.join("obras/biblia/polyglot_matrix/tsv");
    let gen_tsv = std::fs::read_to_string(tsv_dir.join("01_Gen.tsv"))
        .map_err(|e| format!("Lock P32: missing 01_Gen.tsv: {e}"))?;
    for line in gen_tsv.lines().filter(|l| l.starts_with("GEN.1.1\t")) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.get(4).copied() == Some("H0430") && line.contains("REALIA_GLOSS_REQUIRED") {
            return Err(format!(
                "Lock P32 (GAP-V2LF-09): H0430 GEN.1.1 must not trigger REALIA_GLOSS_REQUIRED: {line}"
            ));
        }
    }

    let luk_tsv = std::fs::read_to_string(tsv_dir.join("42_Luk.tsv"))
        .map_err(|e| format!("Lock P32: missing 42_Luk.tsv: {e}"))?;
    let mut saw_luk2_4_david_ono = false;
    for line in luk_tsv.lines() {
        if line.contains("ONO-NT-G") {
            return Err(format!(
                "Lock P32 (D8-A): forbidden synthetic ONO-NT-G remains in 42_Luk.tsv: {line}"
            ));
        }
        if line.starts_with("LUK.3.33\t") && (line.contains("\tG0099\t") || line.contains("\tG0000\t"))
        {
            return Err(format!(
                "Lock P32 (D7-A): unaligned/corrupt LUK.3.33 Strong remains in 42_Luk.tsv: {line}"
            ));
        }
        if line.starts_with("LUK.2.4\t") && line.contains("Δαυίδ") && line.contains("(ONO-") {
            saw_luk2_4_david_ono = true;
        }
    }
    if !saw_luk2_4_david_ono {
        return Err(
            "Lock P32 (GAP-V2LF-09): LUK.2.4 Δαυίδ multi-domain LN:93 rescue missing ONO-* anchor"
                .to_string(),
        );
    }

    let act_tsv = std::fs::read_to_string(tsv_dir.join("44_Act.tsv"))
        .map_err(|e| format!("Lock P32: missing 44_Act.tsv: {e}"))?;
    let mut act_17_19_ono = false;
    let mut act_18_7_ono = false;
    for line in act_tsv.lines() {
        if line.contains("ONO-NT-G") {
            return Err(format!(
                "Lock P32 (D8-A): forbidden synthetic ONO-NT-G remains in 44_Act.tsv: {line}"
            ));
        }
        if line.starts_with("ACT.17.19\t") && line.contains("Πάγον") && line.contains("ONO-") {
            act_17_19_ono = true;
        }
        if line.starts_with("ACT.18.7\t") && line.contains("Τιτίου") && line.contains("ONO-") {
            act_18_7_ono = true;
        }
    }
    if !act_17_19_ono || !act_18_7_ono {
        return Err(format!(
            "Lock P32 (D7-A): missing repaired ONO-* anchor on ACT.17.19 Πάγον ({act_17_19_ono}) or ACT.18.7 Τιτίου ({act_18_7_ono})"
        ));
    }

    // 2. GAP-V2LF-06: Cero español en stp AT + 0 ";."/":."/",." + biyección 1:1 con stp_attention_map.tsv
    let stp_books = editorial_core::usfm_normalizer::load_verified_disk_usfm_corpus_strict(
        workspace_root,
        "stp",
    )?;
    let es_books = editorial_core::usfm_normalizer::load_verified_disk_usfm_corpus_strict(
        workspace_root,
        "es",
    )?;
    let mut es_ot_verses: BTreeMap<(u8, u16, u16), String> = BTreeMap::new();
    for b in es_books.into_iter().filter(|b| b.book_number <= 39) {
        for v in b.verses {
            es_ot_verses.insert((b.book_number, v.chapter, v.verse_start), v.text);
        }
    }

    let marker = editorial_core::usfm_normalizer::STP_AT_ABSTENTION_MARKER;
    let mut marker_osis_set: BTreeSet<String> = BTreeSet::new();
    let mut saw_exo20_13_odam = false;
    let mut saw_exo20_15_odam = false;

    for b in stp_books.into_iter().filter(|b| b.book_number <= 39) {
        for v in b.verses {
            let trimmed = v.text.trim();
            if trimmed.ends_with(";.") || trimmed.ends_with(":.") || trimmed.ends_with(",.") {
                return Err(format!(
                    "Lock P32 (D3-A): trailing punctuation debris in {}: {trimmed}",
                    v.osis_id()
                ));
            }
            if let Some(es_txt) = es_ot_verses.get(&(b.book_number, v.chapter, v.verse_start))
                && !trimmed.is_empty()
                && trimmed == es_txt.trim()
            {
                return Err(format!(
                    "Lock P32 (D1-A): byte-for-byte Spanish verse leaked in stp OT {}: {trimmed}",
                    v.osis_id()
                ));
            }
            if trimmed.replace('\u{A78C}', "'") == marker {
                marker_osis_set.insert(v.osis_id());
            }
            if b.book_usfm == "EXO" && v.chapter == 20 && v.verse_start == 13 {
                let low = trimmed.replace('\u{A78C}', "'").to_lowercase();
                if low.contains("cham") && low.contains("koo'nda'") && !low.contains("matarás") {
                    saw_exo20_13_odam = true;
                }
            }
            if b.book_usfm == "EXO" && v.chapter == 20 && v.verse_start == 15 {
                let low = trimmed.replace('\u{A78C}', "'").to_lowercase();
                if low.contains("cham") && low.contains("ɨɨxi'ñdha'") && !low.contains("hurtarás") {
                    saw_exo20_15_odam = true;
                }
            }
        }
    }
    if !saw_exo20_13_odam || !saw_exo20_15_odam {
        return Err(format!(
            "Lock P32 (D2-A): EXO 20:13 ({saw_exo20_13_odam}) / 20:15 ({saw_exo20_15_odam}) missing attested SIL 2016 Decalogue O'dam stems"
        ));
    }

    let attn_raw = std::fs::read_to_string(
        workspace_root.join("obras/biblia/taller/stp/stp_attention_map.tsv"),
    )
    .map_err(|e| format!("Lock P32: missing stp_attention_map.tsv: {e}"))?;
    let mut map_zero_set: BTreeSet<String> = BTreeSet::new();
    for line in attn_raw.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.get(4).copied() == Some("TIER_3_ROJO_ZERO_ATTESTED_ROOTS")
            && let Some(osis) = cols.get(1)
        {
            map_zero_set.insert((*osis).trim().to_string());
        }
    }
    if marker_osis_set != map_zero_set {
        let only_corpus: Vec<_> = marker_osis_set.difference(&map_zero_set).take(5).collect();
        let only_map: Vec<_> = map_zero_set.difference(&marker_osis_set).take(5).collect();
        return Err(format!(
            "Lock P32 (D3-A): abstention bijection drift (corpus={} vs attention_map={}, only_corpus={:?}, only_map={:?})",
            marker_osis_set.len(),
            map_zero_set.len(),
            only_corpus,
            only_map
        ));
    }

    // 3. GAP-V2LF-08: Bundle EKF1 en packs/fonts/, hash en manifest y presupuesto web <= 30 MB
    let bundle_path = workspace_root.join("packs/fonts/ekovoz_fonts_bundle_v1.ekfonts");
    let bundle_bytes = std::fs::read(&bundle_path)
        .map_err(|e| format!("Lock P32 (D4-A): missing {}: {e}", bundle_path.display()))?;
    let _bundle_idx = editorial_typeset::font_closure_zst::verify_ekfonts_bundle_bytes(&bundle_bytes)?;
    let actual_bundle_sha = format!("{:x}", Sha256::digest(&bundle_bytes));

    let manifest_raw =
        std::fs::read_to_string(workspace_root.join("web/data/fonts_zst_manifest.json"))
            .map_err(|e| format!("Lock P32: missing web/data/fonts_zst_manifest.json: {e}"))?;
    let manifest_json: serde_json::Value =
        serde_json::from_str(&manifest_raw).map_err(|e| e.to_string())?;
    if manifest_json["bundleFile"].as_str() != Some("ekovoz_fonts_bundle_v1.ekfonts")
        || manifest_json["bundleSha256"].as_str() != Some(actual_bundle_sha.as_str())
        || manifest_json["bundleBytes"].as_u64() != Some(bundle_bytes.len() as u64)
    {
        return Err("Lock P32 (D4-A): web/data/fonts_zst_manifest.json bundle metadata mismatch".to_string());
    }

    let web_bytes = crate::releases::measure_deployable_core_web_engine_bytes(workspace_root)?;
    if web_bytes > crate::releases::MAX_CORE_WEB_ENGINE_BYTES {
        return Err(format!(
            "Lock P32 (D4-A): web/ ({web_bytes} B) exceeds {} B ceiling",
            crate::releases::MAX_CORE_WEB_ENGINE_BYTES
        ));
    }

    Ok(())
}
