//! Empaquetado PKZIP determinista sin dependencias externas (`Store` método 0 + `CRC-32` IEEE + mtime fijo)
//! para distribución portátil offline/diáspora (`<= 2.5 MiB` por ZIP, `0` crates nuevos, `0 B` en `web/`).
//! Referencia contrastada: `dmdandronav/zipsmith` (`0⭐`, MIT, `ANTI-SCAM: PASS`, `S-C77C-04`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::direct_pdfs_and_og::DirectPdfEntry;

pub const MAX_REGIONAL_ZIP_BYTES: usize = 2_621_440; // 2.5 MiB estricto DTN/Bluetooth/2G

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegionalZipEntry {
    pub id: String,
    pub title: String,
    pub filename: String,
    pub langs: Vec<String>,
    pub release_url: String,
    pub archive_url: String,
    pub sha256: String,
    pub bytes: usize,
    pub max_budget_bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RegionalZipsManifest {
    schema_version: String,
    release_tag: String,
    archive_item_id: String,
    max_zip_bytes: usize,
    packs: Vec<RegionalZipEntry>,
}

struct RegionalGroupSpec {
    id: &'static str,
    title: &'static str,
    filename: &'static str,
    langs: &'static [&'static str],
}

const REGIONAL_GROUPS_7: &[RegionalGroupSpec] = &[
    RegionalGroupSpec {
        id: "mena_arab_fa_ur",
        title: "MENA · Arabic, Persian & Urdu",
        filename: "ekovoz_jhn_mena_arab_fa_ur.zip",
        langs: &["ar", "fa", "ur"],
    },
    RegionalGroupSpec {
        id: "south_asia",
        title: "South Asia · Hindi, Bengali & Nepali",
        filename: "ekovoz_jhn_south_asia.zip",
        langs: &["hi", "bn", "npi"],
    },
    RegionalGroupSpec {
        id: "eurasia_cyrl_tr",
        title: "Eurasia · Russian & Turkish",
        filename: "ekovoz_jhn_eurasia_cyrl_tr.zip",
        langs: &["ru", "tr"],
    },
    RegionalGroupSpec {
        id: "se_asia",
        title: "Southeast Asia · Indonesian, Vietnamese, Burmese & Lao",
        filename: "ekovoz_jhn_se_asia.zip",
        langs: &["id", "vie", "mya", "lao"],
    },
    RegionalGroupSpec {
        id: "cjk",
        title: "East Asia · Chinese (Simp/Trad), Japanese & Korean",
        filename: "ekovoz_jhn_cjk.zip",
        langs: &["zh-Hans", "zh-Hant", "ja", "ko"],
    },
    RegionalGroupSpec {
        id: "latn_eu_americas",
        title: "Americas & Europe · English, Spanish, French, Portuguese & Italian",
        filename: "ekovoz_jhn_latn_eu_americas.zip",
        langs: &["en", "es", "fr", "pt", "it"],
    },
    RegionalGroupSpec {
        id: "africa_indigenous",
        title: "Africa & Americas Indigenous · Swahili, Hausa & O'dam",
        filename: "ekovoz_jhn_africa_indigenous.zip",
        langs: &["sw", "hau", "stp"],
    },
];

fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320u32 & mask);
        }
    }
    !crc
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let digest = h.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        hex.push_str(&format!("{:02x}", b));
    }
    hex
}

/// Construye un archivo PKZIP válido 100% determinista (método `Store` = `0`, mtimeDOS `1980-01-01`).
pub fn build_deterministic_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut sorted: Vec<(&str, &[u8])> = entries.to_vec();
    sorted.sort_by(|a, b| a.0.cmp(b.0));

    // Fecha DOS 1980-01-01 = 0x0021, hora = 0x0000; bandera UTF-8 = 0x0800
    const DOS_TIME: u16 = 0x0000;
    const DOS_DATE: u16 = 0x0021;
    const FLAG_UTF8: u16 = 0x0800;

    let mut out = Vec::new();
    let mut central_records: Vec<(Vec<u8>, u32, u32, u32, u32)> = Vec::with_capacity(sorted.len());

    for (name, data) in sorted {
        let name_bytes = name.as_bytes();
        let name_len = name_bytes.len() as u16;
        let data_len = data.len() as u32;
        let crc = crc32_ieee(data);
        let local_offset = out.len() as u32;

        // Local File Header (30 bytes + name)
        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed: 2.0
        out.extend_from_slice(&FLAG_UTF8.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // compression: 0 (Store)
        out.extend_from_slice(&DOS_TIME.to_le_bytes());
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&data_len.to_le_bytes());
        out.extend_from_slice(&data_len.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        central_records.push((name_bytes.to_vec(), crc, data_len, data_len, local_offset));
    }

    let cd_offset = out.len() as u32;
    let total_entries = central_records.len() as u16;
    for (name_bytes, crc, comp_sz, uncomp_sz, local_offset) in central_records {
        let name_len = name_bytes.len() as u16;
        out.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        out.extend_from_slice(&0x031Eu16.to_le_bytes()); // version made by: Unix/3.0
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&FLAG_UTF8.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // Store
        out.extend_from_slice(&DOS_TIME.to_le_bytes());
        out.extend_from_slice(&DOS_DATE.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&comp_sz.to_le_bytes());
        out.extend_from_slice(&uncomp_sz.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(&0u16.to_le_bytes()); // comment len
        out.extend_from_slice(&0u16.to_le_bytes()); // disk number start
        out.extend_from_slice(&0u16.to_le_bytes()); // internal file attrs
        out.extend_from_slice(&0x81A4_0000u32.to_le_bytes()); // external file attrs (-rw-r--r--)
        out.extend_from_slice(&local_offset.to_le_bytes());
        out.extend_from_slice(&name_bytes);
    }
    let cd_size = (out.len() as u32) - cd_offset;

    // End of Central Directory (22 bytes)
    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&total_entries.to_le_bytes());
    out.extend_from_slice(&total_entries.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    out
}

fn render_readme_offline(group: &RegionalGroupSpec, langs: &[String]) -> String {
    format!(
        "EKOVOZ OPEN BIBLE — OFFLINE PORTABLE PACK ({id})\n\
         Region: {title}\n\
         Languages ({count}): {langs_joined}\n\n\
         RIGHTS (0-NC / 0-ND — CC0 / CC-BY-SA-4.0):\n\
         You may print 1-sided, photocopy, distribute via Bluetooth/WhatsApp/USB, and translate without permission or fees.\n\n\
         LINKS & VERIFICATION:\n\
         - Web Portal & 242+ Editions: https://ekovoz.github.io/pdf/\n\
         - Permanent Mirror: https://archive.org/details/ekovoz-open-bible-john-simplex-24\n\
         - Verify PDFs locally against SHA256SUMS.txt included in this archive.\n",
        id = group.id,
        title = group.title,
        count = langs.len(),
        langs_joined = langs.join(", "),
    )
}

/// Empaqueta los 7 ZIPs regionales en `out_dir` (fuera de `web/`) y escribe `obras/biblia/campo/regional_zips_manifest.json`.
pub fn build_regional_zips_and_manifest(
    workspace_root: &Path,
    out_dir: &Path,
    direct_entries: &[DirectPdfEntry],
    release_base: &str,
    release_tag: &str,
    archive_item_id: &str,
) -> Result<Vec<RegionalZipEntry>, String> {
    let by_lang: BTreeMap<&str, &DirectPdfEntry> =
        direct_entries.iter().map(|e| (e.lang.as_str(), e)).collect();

    let mut packs = Vec::with_capacity(REGIONAL_GROUPS_7.len());
    let mut covered_langs = BTreeSet::new();

    for group in REGIONAL_GROUPS_7 {
        let mut raw_files: Vec<(String, Vec<u8>)> = Vec::with_capacity(group.langs.len() + 2);
        let mut group_sums = String::new();
        let mut langs_vec = Vec::with_capacity(group.langs.len());

        for &lang in group.langs {
            let entry = by_lang
                .get(lang)
                .ok_or_else(|| format!("Falta PDF directo para {} al armar ZIP {}", lang, group.filename))?;
            let pdf_bytes = fs::read(out_dir.join(&entry.filename))
                .map_err(|e| format!("Error leyendo {}: {e}", entry.filename))?;
            group_sums.push_str(&format!("{}  {}\n", entry.sha256, entry.filename));
            raw_files.push((entry.filename.clone(), pdf_bytes));
            langs_vec.push(lang.to_string());
            covered_langs.insert(lang);
        }

        let readme = render_readme_offline(group, &langs_vec).into_bytes();
        raw_files.push(("LEEME_OFFLINE.txt".to_string(), readme));
        raw_files.push(("SHA256SUMS.txt".to_string(), group_sums.into_bytes()));

        let slices: Vec<(&str, &[u8])> = raw_files
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_slice()))
            .collect();
        let zip_bytes = build_deterministic_stored_zip(&slices);
        if zip_bytes.len() > MAX_REGIONAL_ZIP_BYTES {
            return Err(format!(
                "ZIP regional {} ({} B) excede presupuesto DTN <= {} B (2.5 MiB)",
                group.filename,
                zip_bytes.len(),
                MAX_REGIONAL_ZIP_BYTES
            ));
        }

        fs::write(out_dir.join(group.filename), &zip_bytes)
            .map_err(|e| format!("Error escribiendo {}: {e}", group.filename))?;
        let sha = sha256_hex(&zip_bytes);
        packs.push(RegionalZipEntry {
            id: group.id.to_string(),
            title: group.title.to_string(),
            filename: group.filename.to_string(),
            langs: langs_vec,
            release_url: format!("{}/{}", release_base, group.filename),
            archive_url: format!("https://archive.org/download/{}/{}", archive_item_id, group.filename),
            sha256: sha,
            bytes: zip_bytes.len(),
            max_budget_bytes: MAX_REGIONAL_ZIP_BYTES,
        });
    }

    if covered_langs.len() != direct_entries.len() {
        return Err(format!(
            "Cobertura ZIP incompleta: {} de {} lenguas núcleo cubiertas",
            covered_langs.len(),
            direct_entries.len()
        ));
    }

    let campo_dir = workspace_root.join("obras/biblia/campo");
    fs::create_dir_all(&campo_dir).map_err(|e| e.to_string())?;
    let manifest = RegionalZipsManifest {
        schema_version: "1.0.0".to_string(),
        release_tag: release_tag.to_string(),
        archive_item_id: archive_item_id.to_string(),
        max_zip_bytes: MAX_REGIONAL_ZIP_BYTES,
        packs: packs.clone(),
    };
    fs::write(
        campo_dir.join("regional_zips_manifest.json"),
        serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| format!("Error escribiendo regional_zips_manifest.json: {e}"))?;

    Ok(packs)
}

/// Lee `obras/biblia/campo/regional_zips_manifest.json` si existe; retorna lista ordenada.
pub fn load_regional_zip_entries(workspace_root: &Path) -> Vec<RegionalZipEntry> {
    let path = workspace_root.join("obras/biblia/campo/regional_zips_manifest.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str::<RegionalZipsManifest>(&raw)
        .map(|m| m.packs)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_stored_zip_emits_valid_headers_crc_and_covers_all_24_langs() {
        let a = build_deterministic_stored_zip(&[
            ("b.txt", b"hello offline world"),
            ("a.pdf", b"%PDF-1.4 sample\n"),
        ]);
        let b = build_deterministic_stored_zip(&[
            ("a.pdf", b"%PDF-1.4 sample\n"),
            ("b.txt", b"hello offline world"),
        ]);
        assert_eq!(a, b, "El escritor PKZIP debe ser bit-a-bit determinista sin importar el orden de entrada");
        assert!(a.starts_with(b"PK\x03\x04"), "Falta firma PKZIP Local File Header");
        assert!(a.windows(4).any(|w| w == b"PK\x01\x02"), "Falta Central Directory Header");
        assert!(a.windows(4).any(|w| w == b"PK\x05\x06"), "Falta End of Central Directory");
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);

        let covered: BTreeSet<&str> = REGIONAL_GROUPS_7.iter().flat_map(|g| g.langs.iter().copied()).collect();
        assert_eq!(REGIONAL_GROUPS_7.len(), 7);
        assert_eq!(covered.len(), 24, "Los 7 ZIPs deben cubrir exactamente las 24 lenguas núcleo");
    }
}
