//! Early Cutoff, nombres sin colisiones y huellas SHA-256 completas para `export-evangelios-v2` (`SLICE-EV2LA-12`).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct LedgerFile {
    #[serde(default)]
    pub entries: BTreeMap<String, LedgerEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub input_fingerprint: String,
    pub pdf_sha256: String,
    pub out_file: String,
    pub total_pages: usize,
    pub notdef_count: usize,
    #[serde(default)]
    pub part_paths: Vec<String>,
    #[serde(default)]
    pub part_sha256s: Vec<String>,
    #[serde(default)]
    pub parts_count: usize,
    #[serde(default)]
    pub bytes: usize,
    #[serde(default)]
    pub encounters_emitted: usize,
    #[serde(default)]
    pub is_portion: bool,
    #[serde(default)]
    pub script: String,
    #[serde(default)]
    pub oracle: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportArtifactNames {
    pub ledger_key: String,
    pub pdf_filename: String,
    pub png_prefix: String,
}

pub fn sha256_hex(parts: &[&[u8]]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    let d = h.finalize();
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| format!("Error creando {}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|e| format!("Error escribiendo {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("Error renombrando a {}: {e}", path.display()))
}

fn sanitize_slug_component(raw: &str) -> String {
    let clean: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    clean.trim_matches('_').to_string()
}

pub fn build_export_artifact_names(
    lang: &str,
    book: &str,
    is_portion: bool,
    booklet_4n: bool,
    letter: bool,
    large_print: bool,
    diglossic_lang: Option<&str>,
    only_encounters: Option<&str>,
) -> ExportArtifactNames {
    let bk_upper = book.trim().to_ascii_uppercase();
    let bk_lower = bk_upper.to_ascii_lowercase();
    let suffix = if is_portion { "portion" } else { "manual" };

    let mut variant_parts: Vec<String> = Vec::new();
    if let Some(vlang) = diglossic_lang.map(str::trim).filter(|s| !s.is_empty()) {
        variant_parts.push(format!("veh-{}", sanitize_slug_component(&vlang.to_ascii_lowercase())));
    }
    if booklet_4n {
        variant_parts.push("4n".to_string());
    }
    if letter {
        variant_parts.push("letter".to_string());
    }
    if large_print {
        variant_parts.push("13pt".to_string());
    }
    if let Some(only_raw) = only_encounters.map(str::trim).filter(|s| !s.is_empty()) {
        let short_hash = &sha256_hex(&[only_raw.as_bytes()])[..8];
        let tag = sanitize_slug_component(only_raw);
        let kept = if tag.len() > 24 { &tag[..24] } else { tag.as_str() };
        variant_parts.push(format!("enc-{kept}-{short_hash}"));
    }

    let tag_extra = if variant_parts.is_empty() {
        String::new()
    } else {
        format!("_{}", variant_parts.join("_"))
    };
    let lang_slug = sanitize_slug_component(lang);
    ExportArtifactNames {
        ledger_key: format!("{lang_slug}_{bk_upper}{tag_extra}"),
        pdf_filename: format!("evangelios_v2_{lang_slug}_{bk_lower}_{suffix}{tag_extra}.pdf"),
        png_prefix: format!("{lang_slug}_{bk_upper}{tag_extra}"),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn compute_manual_input_fingerprint(
    pack_bytes: &[u8],
    veh_pack_bytes: Option<&[u8]>,
    plan_bytes: &[u8],
    guarda_bytes: &[u8],
    shelf_bytes: Option<&[u8]>,
    ot_bytes: Option<&[u8]>,
    primary_font_bytes: &[u8],
    fallback_font_bytes: Option<&[u8]>,
    vehicular_font_bytes: Option<&[u8]>,
    spec_bytes: &[u8; 16],
    engine_version: &str,
    book: &str,
    opts_tag: &str,
) -> String {
    let mut parts: Vec<&[u8]> = Vec::with_capacity(14);
    parts.push(pack_bytes);
    parts.push(veh_pack_bytes.unwrap_or(b""));
    parts.push(plan_bytes);
    parts.push(guarda_bytes);
    parts.push(shelf_bytes.unwrap_or(b""));
    parts.push(ot_bytes.unwrap_or(b""));
    parts.push(primary_font_bytes);
    parts.push(fallback_font_bytes.unwrap_or(b""));
    parts.push(vehicular_font_bytes.unwrap_or(b""));
    parts.push(spec_bytes);
    parts.push(engine_version.as_bytes());
    parts.push(book.as_bytes());
    parts.push(opts_tag.as_bytes());
    sha256_hex(&parts)
}

pub fn verify_existing_cutoff_parts(prev: &LedgerEntry, fallback_path: &Path) -> Option<Vec<PathBuf>> {
    if !prev.part_paths.is_empty() && prev.part_paths.len() == prev.part_sha256s.len() {
        let mut verified = Vec::with_capacity(prev.part_paths.len());
        for (p_str, expected_sha) in prev.part_paths.iter().zip(prev.part_sha256s.iter()) {
            let p = PathBuf::from(p_str);
            let bytes = fs::read(&p).ok()?;
            if sha256_hex(&[&bytes]) != *expected_sha {
                return None;
            }
            verified.push(p);
        }
        return Some(verified);
    }

    let cand = if !prev.out_file.trim().is_empty() {
        PathBuf::from(&prev.out_file)
    } else {
        fallback_path.to_path_buf()
    };
    if cand.is_file() && fs::read(&cand).ok().is_some_and(|b| sha256_hex(&[&b]) == prev.pdf_sha256) {
        Some(vec![cand])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_artifact_names_avoid_collisions_across_variants() {
        let base = build_export_artifact_names("es", "MRK", false, false, false, false, None, None);
        let veh = build_export_artifact_names("es", "MRK", false, false, false, false, Some("en"), None);
        let letter = build_export_artifact_names("es", "MRK", false, true, true, false, None, None);
        let lp = build_export_artifact_names("es", "MRK", false, true, false, true, None, None);
        let enc = build_export_artifact_names("es", "MRK", false, false, false, false, None, Some("mrk-01,mrk-02"));

        let keys = [&base.ledger_key, &veh.ledger_key, &letter.ledger_key, &lp.ledger_key, &enc.ledger_key];
        for i in 0..keys.len() {
            for j in (i + 1)..keys.len() {
                assert_ne!(keys[i], keys[j], "Collision in ledger keys: {}", keys[i]);
            }
        }
        assert!(letter.pdf_filename.contains("_4n_letter.pdf"));
        assert!(lp.png_prefix.contains("_4n_13pt"));
        assert!(veh.pdf_filename.contains("_veh-en"));
    }

    #[test]
    fn test_multipart_cutoff_invalidates_if_any_part_missing_or_corrupt() {
        let td = std::env::temp_dir().join("ekovoz_cutoff_multipart_test");
        let _ = fs::remove_dir_all(&td);
        fs::create_dir_all(&td).unwrap();
        let p1 = td.join("part1.pdf");
        let p2 = td.join("part2.pdf");
        fs::write(&p1, b"%PDF-p1").unwrap();
        fs::write(&p2, b"%PDF-p2").unwrap();

        let entry = LedgerEntry {
            input_fingerprint: "fp".to_string(),
            pdf_sha256: sha256_hex(&[b"%PDF-p1"]),
            out_file: p1.to_string_lossy().into_owned(),
            total_pages: 96,
            notdef_count: 0,
            part_paths: vec![p1.to_string_lossy().into_owned(), p2.to_string_lossy().into_owned()],
            part_sha256s: vec![sha256_hex(&[b"%PDF-p1"]), sha256_hex(&[b"%PDF-p2"])],
            parts_count: 2,
            bytes: 14,
            encounters_emitted: 32,
            is_portion: false,
            script: "Latn".to_string(),
            oracle: "PASS".to_string(),
        };

        assert_eq!(verify_existing_cutoff_parts(&entry, &p1).map(|v| v.len()), Some(2));
        fs::write(&p2, b"%PDF-corrupt").unwrap();
        assert!(verify_existing_cutoff_parts(&entry, &p1).is_none());
        let _ = fs::remove_dir_all(&td);
    }

    #[test]
    fn test_fingerprint_tracks_vehicular_profiles_and_fonts() {
        let sp = [1u8; 16];
        let fp_a = compute_manual_input_fingerprint(b"p", Some(b"v1"), b"pl", b"g", Some(b"s1"), Some(b"o1"), b"f1", None, None, &sp, "ev4", "MRK", "opts");
        let fp_b = compute_manual_input_fingerprint(b"p", Some(b"v2"), b"pl", b"g", Some(b"s1"), Some(b"o1"), b"f1", None, None, &sp, "ev4", "MRK", "opts");
        let fp_c = compute_manual_input_fingerprint(b"p", Some(b"v1"), b"pl", b"g", Some(b"s2"), Some(b"o1"), b"f1", None, None, &sp, "ev4", "MRK", "opts");
        assert_ne!(fp_a, fp_b);
        assert_ne!(fp_a, fp_c);
    }
}
