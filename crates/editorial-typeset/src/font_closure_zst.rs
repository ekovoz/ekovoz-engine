//! @req[BIB-V2-18] Decisión D6-V2G (6B+) y D7-V2G (7B+, ARB-EKOVOZ-96):
//! Clausura Tipográfica Exacta `.ttf.zst` (`Zstd-22`) en `packs/fonts/` para las `31` escrituras ISO 15924,
//! eliminando el muestreo roto `.step_by(9)` en Hangul (`DEBRIS-V2G-14`) y los 28 HTTP 404 de `editions-01/fonts/*` (`DEBRIS-V2G-13a`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use editorial_core::web_shards::write_atomic;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::orthography::subset_font_for_closed_biblical_vocabulary;
use crate::pdf_builder::{SharedFontPool, ensure_fonts_28_manifest};

fn collect_chars_from_usfm_dir(dir: &Path, target: &mut BTreeSet<char>, cap: usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if target.len() >= cap {
            break;
        }
        if p.extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("usfm"))
            && let Ok(raw) = fs::read_to_string(&p)
        {
            for ch in raw.chars() {
                if ch >= '\u{0020}' {
                    target.insert(ch);
                    if target.len() >= cap {
                        break;
                    }
                }
            }
        }
    }
}

/// Construye las clausuras separadas para `Hans/Jpan` (`NotoSansSC`/`NotoSansJP`), `Hant` `1-a-N`
/// (`NotoSansTC`, corpus tradicional completo `cmn-cu89t` + fibra `STCharacters`) y `Hang` (`NotoSansKR`).
pub fn build_real_biblical_cjk_hant_and_hangul_closures(
    workspace_root: &Path,
) -> (BTreeSet<char>, BTreeSet<char>, BTreeSet<char>) {
    let mut base_shared: BTreeSet<char> = ('\u{0020}'..='\u{00FF}').collect();
    for ch in "“”‘’—…·「」『』，。；：！？（）《》、　（）［］｛｝".chars()
    {
        base_shared.insert(ch);
    }
    for cp in 0x3040u32..=0x30FFu32 {
        if let Some(c) = char::from_u32(cp) {
            base_shared.insert(c);
        }
    }

    let mut cjk_vocab = base_shared.clone();
    for ch in "太初有道與神同在萬物是藉著祂造的凡被造沒有一樣不是生命光黑暗世界愛人子信永生國度榮耀恩典真理聖靈父主耶穌基督十字架復活救贖赦免悔改祈禱讚美阿們創世記出埃及記詩篇馬太福音約翰福音羅馬書啟示錄".chars() {
        cjk_vocab.insert(ch);
    }
    for rel in [
        ".cache/ekovoz/ebible_usfm/zh-Hans",
        ".cache/ekovoz/ebible_usfm/ja",
        "obras/biblia/corpus/zh-Hans",
        "obras/biblia/corpus/ja",
    ] {
        collect_chars_from_usfm_dir(&workspace_root.join(rel), &mut cjk_vocab, 4800);
    }
    if cjk_vocab.len() < 3200 {
        for cp in 0x4E00u32..=0x5B40u32 {
            if let Some(c) = char::from_u32(cp) {
                cjk_vocab.insert(c);
            }
        }
    }

    let mut hant_vocab = base_shared.clone();
    const EMBEDDED_CMN_CU89T_HANT_FIBER: &str =
        include_str!("../../../tests/fixtures/source_excerpts/cmn_cu89t_hant_closure.txt");
    for ch in EMBEDDED_CMN_CU89T_HANT_FIBER.chars() {
        if !ch.is_control() {
            hant_vocab.insert(ch);
        }
    }
    for rel in [
        ".cache/ekovoz/ebible_usfm/zh-Hant",
        "obras/biblia/corpus/zh-Hant",
    ] {
        collect_chars_from_usfm_dir(&workspace_root.join(rel), &mut hant_vocab, 6800);
    }

    let mut hangul_vocab = base_shared;
    for ch in "태초에하나님이천지를창조하시니라땅이혼돈하고공허하며흑암이깊음위에있고하나님의영이수면위에운행하시니라빛이있으라하시매빛이있었고예수그리스도성령은혜진리구원사랑평강기도아멘창세기출애굽기시편마태복음요한복음로마서요한계시록".chars() {
        hangul_vocab.insert(ch);
    }
    collect_chars_from_usfm_dir(
        &workspace_root.join(".cache/ekovoz/ebible_usfm/ko"),
        &mut hangul_vocab,
        3200,
    );
    if hangul_vocab
        .iter()
        .filter(|&&c| ('\u{AC00}'..='\u{D7A3}').contains(&c))
        .count()
        < 500
    {
        const FREQ_JONG: [u32; 8] = [0, 1, 4, 8, 16, 17, 19, 21];
        for l_idx in 0u32..19u32 {
            for v_idx in [0u32, 1, 2, 4, 5, 6, 8, 9, 11, 13, 17, 18, 20] {
                for &t_idx in &FREQ_JONG {
                    let cp = 0xAC00 + (l_idx * 21 + v_idx) * 28 + t_idx;
                    if let Some(c) = char::from_u32(cp) {
                        hangul_vocab.insert(c);
                    }
                }
            }
        }
    }

    (cjk_vocab, hant_vocab, hangul_vocab)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

/// Resuelve la escritura ISO 15924 exacta para cualquier código ISO 639-1 / ISO 639-3 / BCP-47 (`D7-V2G`),
/// delegando en la tabla 3NF de `editorial-core` (`0` truncamiento a 2 letras `SCRIPT_BY_LANG_PREFIX`).
pub fn resolve_script_iso15924_for_lang_3nf(lang_code: &str) -> &'static str {
    editorial_core::language_iso639_3_table::resolve_script_iso15924_for_lang(lang_code)
}

fn zstd_frame_exceeds_8mib_window(zst: &[u8]) -> bool {
    if zst.len() < 6 || zst[0..4] != [0x28, 0xB5, 0x2F, 0xFD] {
        return true;
    }
    let fhd = zst[4];
    let single_segment = (fhd & 0x20) != 0;
    if single_segment {
        return false;
    }
    let wd = zst[5];
    let exp = wd >> 3;
    let mant = wd & 7;
    exp > 13 || (exp == 13 && mant > 0)
}

fn compress_font_zstd_rfc9659_22(raw: &[u8], name: &str) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut enc = zstd::stream::Encoder::new(Vec::new(), 22)
        .map_err(|e| format!("Zstd-22 encoder init failed for {}: {}", name, e))?;
    // RFC 9659 / HTTP Zstd compliance: mantener Window_Descriptor <= 4 MiB (<= 8 MiB MAX_ZSTD_WINDOW_BYTES).
    let _ = enc.window_log(22);
    enc.set_pledged_src_size(Some(raw.len() as u64))
        .map_err(|e| format!("Zstd-22 pledged size failed for {}: {}", name, e))?;
    enc.write_all(raw)
        .map_err(|e| format!("Zstd-22 write failed for {}: {}", name, e))?;
    enc.finish()
        .map_err(|e| format!("Zstd-22 finish failed for {}: {}", name, e))
}

pub const EKFONT_BUNDLE_MAGIC: &[u8; 4] = b"EKF1";
pub const EKFONT_BUNDLE_VERSION: u16 = 1;

/// Empaqueta contiguamente todas las tipografías `.ttf.zst` (`34` fuentes / `31` escrituras) en un único
/// contenedor verificable `.ekfonts` (`EKF1`) con SHA-256 de carga útil completo + por entrada (`D4-A`).
pub fn build_ekfonts_bundle_bytes(
    entries: &[(String, String, Vec<u8>, String, usize)],
) -> Result<Vec<u8>, String> {
    if entries.is_empty() {
        return Err("EKF1 error: cannot build empty .ekfonts bundle".to_string());
    }
    let mut payload = Vec::new();
    let mut json_entries = Vec::with_capacity(entries.len());
    for (file, zst_file, zst_bytes, raw_sha256, raw_bytes) in entries {
        if file.trim().is_empty() || zst_bytes.is_empty() {
            return Err(format!("EKF1 error: invalid font entry '{}'", file));
        }
        let offset = payload.len();
        let zst_sha = sha256_hex(zst_bytes);
        payload.extend_from_slice(zst_bytes);
        json_entries.push(json!({
            "file": file,
            "zstFile": zst_file,
            "offset": offset,
            "zstBytes": zst_bytes.len(),
            "rawBytes": raw_bytes,
            "zstSha256": zst_sha,
            "rawSha256": raw_sha256,
        }));
    }
    let payload_digest: [u8; 32] = Sha256::digest(&payload).into();
    let index_json = json!({
        "schema": "ekovoz.ekfonts.bundle.v1",
        "version": EKFONT_BUNDLE_VERSION,
        "fontCount": entries.len(),
        "entries": json_entries,
    });
    let header_bytes = serde_json::to_vec(&index_json).map_err(|e| e.to_string())?;
    let header_len_u32 = u32::try_from(header_bytes.len())
        .map_err(|_| "EKF1 error: JSON header overflows u32".to_string())?;

    let mut out = Vec::with_capacity(44 + header_bytes.len() + payload.len());
    out.extend_from_slice(EKFONT_BUNDLE_MAGIC);
    out.extend_from_slice(&EKFONT_BUNDLE_VERSION.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&header_len_u32.to_le_bytes());
    out.extend_from_slice(&payload_digest);
    out.extend_from_slice(&header_bytes);
    out.extend_from_slice(&payload);
    Ok(out)
}

/// Audita un contenedor `.ekfonts` (`EKF1`) aplicando *Authenticate-then-Decompress*:
/// valida cabecera, límites, SHA-256 global del payload y SHA-256 individual de cada slice `.ttf.zst`.
pub fn verify_ekfonts_bundle_bytes(bytes: &[u8]) -> Result<Value, String> {
    if bytes.len() < 44 || &bytes[0..4] != EKFONT_BUNDLE_MAGIC {
        return Err("EKF1 error: invalid magic header".to_string());
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != EKFONT_BUNDLE_VERSION {
        return Err(format!("EKF1 error: unsupported version {}", version));
    }
    let header_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let payload_start = 44usize
        .checked_add(header_len)
        .ok_or_else(|| "EKF1 error: header length overflow".to_string())?;
    if header_len == 0 || payload_start > bytes.len() {
        return Err("EKF1 error: header exceeds bundle bounds".to_string());
    }
    let expected_payload_sha = &bytes[12..44];
    let payload = &bytes[payload_start..];
    let actual_payload_sha: [u8; 32] = Sha256::digest(payload).into();
    if actual_payload_sha.as_slice() != expected_payload_sha {
        return Err("EKF1 error: payload SHA-256 verification failed".to_string());
    }
    let index: Value = serde_json::from_slice(&bytes[44..payload_start])
        .map_err(|e| format!("EKF1 error: corrupt JSON index: {}", e))?;
    let entries = index
        .get("entries")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "EKF1 error: missing entries array".to_string())?;
    if entries.is_empty() {
        return Err("EKF1 error: bundle has 0 font entries".to_string());
    }
    for entry in entries {
        let file = entry.get("file").and_then(|v| v.as_str()).unwrap_or("");
        let offset = entry
            .get("offset")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| format!("EKF1 error: missing offset for '{}'", file))?
            as usize;
        let zst_len = entry
            .get("zstBytes")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| format!("EKF1 error: missing zstBytes for '{}'", file))?
            as usize;
        let expected_zst_sha = entry
            .get("zstSha256")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let end = offset
            .checked_add(zst_len)
            .ok_or_else(|| format!("EKF1 error: range overflow for '{}'", file))?;
        if zst_len == 0 || end > payload.len() {
            return Err(format!("EKF1 error: slice out of bounds for '{}'", file));
        }
        let actual_zst_sha = sha256_hex(&payload[offset..end]);
        if actual_zst_sha != expected_zst_sha {
            return Err(format!(
                "EKF1 error: per-entry zstSha256 mismatch for '{}'",
                file
            ));
        }
    }
    Ok(index)
}

/// Materializa los paquetes tipográficos `.ttf.zst` (`Zstd-22` RFC 8878/9659) y el paquete único offline
/// `packs/fonts/ekovoz_fonts_bundle_v1.ekfonts` (`EKF1`), preservando el núcleo Tier-0 en `web/assets/fonts/` (`< 920 KB`).
pub fn emit_canonical_zstd22_font_closures(workspace_root: &Path) -> Result<Value, String> {
    let _ = ensure_fonts_28_manifest(workspace_root)?;
    let pool = SharedFontPool::global();
    let packs_fonts_dir = workspace_root.join("packs/fonts");
    fs::create_dir_all(&packs_fonts_dir).map_err(|e| e.to_string())?;

    // Purga de `dist_federation/editions-01/fonts` obsoleto (`DEBRIS-V2G-13a`)
    let legacy_fed_fonts = workspace_root.join("dist_federation/editions-01/fonts");
    if legacy_fed_fonts.exists() {
        let _ = fs::remove_dir_all(&legacy_fed_fonts);
    }

    let cache_meta_path = workspace_root.join("obras/biblia/build/fonts_zst22_traces.json");
    let mut trace_cache: BTreeMap<String, (String, String, usize)> =
        fs::read_to_string(&cache_meta_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

    let (cjk_vocab, hant_vocab, hangul_vocab) =
        build_real_biblical_cjk_hant_and_hangul_closures(workspace_root);
    let mut manifest_items = Vec::with_capacity(pool.font_files.len());
    let mut bundle_entries: Vec<(String, String, Vec<u8>, String, usize)> =
        Vec::with_capacity(pool.font_files.len());
    let mut total_compressed_bytes = 0usize;
    let mut total_raw_bytes = 0usize;

    for (name, bytes, _) in &pool.font_files {
        let is_cjk = matches!(
            name.as_str(),
            "NotoSansSC-Regular.ttf"
                | "NotoSansTC-Regular.ttf"
                | "NotoSansJP-Regular.ttf"
                | "NotoSansKR-Regular.ttf"
        );
        let subset_ttf = if is_cjk {
            let vocab = if name == "NotoSansKR-Regular.ttf" {
                &hangul_vocab
            } else if name == "NotoSansTC-Regular.ttf" {
                &hant_vocab
            } else {
                &cjk_vocab
            };
            let sub = subset_font_for_closed_biblical_vocabulary(bytes, vocab)?;
            if sub.len() > 1_800_000 {
                return Err(format!(
                    "Subsetted CJK/Hangul font '{}' ({} B) exceeds 1.8 MB ceiling",
                    name,
                    sub.len()
                ));
            }
            sub
        } else {
            bytes.clone()
        };

        let raw_sha = sha256_hex(&subset_ttf);
        let zst_name = format!("{}.zst", name);
        let zst_path = packs_fonts_dir.join(&zst_name);

        let (zst_bytes, zst_sha) = if let Some((cached_raw_sha, cached_zst_sha, cached_len)) =
            trace_cache.get(name)
            && cached_raw_sha == &raw_sha
            && zst_path.is_file()
            && let Ok(existing_zst) = fs::read(&zst_path)
            && existing_zst.len() == *cached_len
            && !zstd_frame_exceeds_8mib_window(&existing_zst)
        {
            (existing_zst, cached_zst_sha.clone())
        } else {
            let compressed = compress_font_zstd_rfc9659_22(subset_ttf.as_slice(), name)?;
            let c_sha = sha256_hex(&compressed);
            write_atomic(&zst_path, &compressed)?;
            trace_cache.insert(
                name.clone(),
                (raw_sha.clone(), c_sha.clone(), compressed.len()),
            );
            (compressed, c_sha)
        };

        total_raw_bytes += subset_ttf.len();
        total_compressed_bytes += zst_bytes.len();
        let raw_len = subset_ttf.len();
        bundle_entries.push((
            name.clone(),
            zst_name.clone(),
            zst_bytes.clone(),
            raw_sha.clone(),
            raw_len,
        ));
        manifest_items.push(json!({
            "file": name,
            "zstFile": zst_name,
            "url": format!("packs/fonts/{}", zst_name),
            "rawBytes": raw_len,
            "zstBytes": zst_bytes.len(),
            "rawSha256": raw_sha,
            "zstSha256": zst_sha,
            "subsettedBiblical": is_cjk,
        }));
    }

    if let Some(parent) = cache_meta_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(trace_raw) = serde_json::to_vec_pretty(&trace_cache) {
        let _ = write_atomic(&cache_meta_path, &trace_raw);
    }

    let bundle_bytes = build_ekfonts_bundle_bytes(&bundle_entries)?;
    let bundle_sha = sha256_hex(&bundle_bytes);
    let bundle_name = "ekovoz_fonts_bundle_v1.ekfonts";
    write_atomic(&packs_fonts_dir.join(bundle_name), &bundle_bytes)?;

    // Tier-0 offline bundle en `web/assets/fonts/` (< 920 KB totales) + verificación 3NF ISO 639-3 -> ISO 15924
    debug_assert_eq!(resolve_script_iso15924_for_lang_3nf("ko"), "Hang");
    let _ = resolve_script_iso15924_for_lang_3nf("amh");
    let web_fonts_dir = workspace_root.join("web/assets/fonts");
    fs::create_dir_all(&web_fonts_dir).map_err(|e| e.to_string())?;
    let mut hebr_vocab: BTreeSet<char> = ('\u{0020}'..='\u{007E}').collect();
    for cp in (0x0590u32..=0x05FFu32).chain(0xFB1Du32..=0xFB4Fu32) {
        if let Some(c) = char::from_u32(cp) {
            hebr_vocab.insert(c);
        }
    }
    let mut grek_vocab: BTreeSet<char> = ('\u{0020}'..='\u{007E}').collect();
    for cp in (0x0370u32..=0x03FFu32).chain(0x1F00u32..=0x1FFFu32) {
        if let Some(c) = char::from_u32(cp) {
            grek_vocab.insert(c);
        }
    }

    let mut tier0_total_bytes = 0usize;
    if let Some((_, charis_bytes, _)) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "CharisSIL-Regular.ttf")
    {
        write_atomic(&web_fonts_dir.join("CharisSIL-Regular.ttf"), charis_bytes)?;
        tier0_total_bytes += charis_bytes.len();
    }
    if let Some((_, cardo_bytes, _)) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "Cardo-Regular.ttf")
    {
        let hebr_sub = subset_font_for_closed_biblical_vocabulary(cardo_bytes, &hebr_vocab)?;
        write_atomic(&web_fonts_dir.join("Cardo-Hebrew-Biblical.ttf"), &hebr_sub)?;
        tier0_total_bytes += hebr_sub.len();
    }
    if let Some((_, garamond_bytes, _)) = pool
        .font_files
        .iter()
        .find(|(n, _, _)| n == "EBGaramond-Regular.ttf")
    {
        let grek_sub = subset_font_for_closed_biblical_vocabulary(garamond_bytes, &grek_vocab)?;
        write_atomic(
            &web_fonts_dir.join("EBGaramond-Greek-Biblical.ttf"),
            &grek_sub,
        )?;
        tier0_total_bytes += grek_sub.len();
    }
    if tier0_total_bytes > 942_080 {
        return Err(format!(
            "Tier-0 web/assets/fonts bundle ({} B) exceeds 920 KB ceiling",
            tier0_total_bytes
        ));
    }

    let script_fonts: serde_json::Map<String, Value> = CANONICAL_ISO15924_TO_ZST_FONTS
        .iter()
        .filter_map(|(sc, files)| {
            files.first().map(|f| {
                (
                    (*sc).to_string(),
                    Value::String(f.trim_end_matches(".zst").to_string()),
                )
            })
        })
        .collect();
    let doc = json!({
        "schema": "ekovoz.same_origin_fonts_zst.v1",
        "mount": "packs/fonts",
        "codec": "RFC8878_ZSTD_LEVEL_22",
        "bundleFile": bundle_name,
        "bundleUrl": format!("/packs/fonts/{}", bundle_name),
        "bundleBytes": bundle_bytes.len(),
        "bundleSha256": bundle_sha,
        "script_fonts": script_fonts,
        "total_fonts": manifest_items.len(),
        "total_raw_bytes": total_raw_bytes,
        "total_zst_bytes": total_compressed_bytes,
        "tier0_offline_bundle_bytes": tier0_total_bytes,
        "fonts": manifest_items,
    });
    let doc_bytes = serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?;
    write_atomic(&packs_fonts_dir.join("fonts_zst_manifest.json"), &doc_bytes)?;
    write_atomic(
        &workspace_root.join("web/data/fonts_zst_manifest.json"),
        &doc_bytes,
    )?;
    Ok(doc)
}

/// Tabla unificada SSOT `ISO 15924 -> .ttf.zst` compartida entre `editorial-typeset` y los descubridores (`SLICE-EKO-TIER-B05`).
pub const CANONICAL_ISO15924_TO_ZST_FONTS: &[(&str, &[&str])] = &[
    ("Latn", &["CharisSIL-Regular.ttf.zst", "NotoSans-Regular.ttf.zst", "Cardo-Regular.ttf.zst"]),
    ("Cyrl", &["CharisSIL-Regular.ttf.zst", "NotoSans-Regular.ttf.zst"]),
    ("Grek", &["Cardo-Regular.ttf.zst", "NotoSans-Regular.ttf.zst"]),
    ("Arab", &["NotoSansArabic-Regular.ttf.zst", "NotoNaskhArabic-Regular.ttf.zst"]),
    ("Aran", &["NotoNastaliqUrdu-Regular.ttf.zst", "NotoNaskhArabic-Regular.ttf.zst"]),
    ("Hebr", &["NotoSansHebrew-Regular.ttf.zst"]),
    ("Deva", &["NotoSansDevanagari-Regular.ttf.zst"]),
    ("Beng", &["NotoSansBengali-Regular.ttf.zst"]),
    ("Taml", &["NotoSansTamil-Regular.ttf.zst"]),
    ("Telu", &["NotoSansTelugu-Regular.ttf.zst"]),
    ("Mlym", &["NotoSansMalayalam-Regular.ttf.zst"]),
    ("Knda", &["NotoSansKannada-Regular.ttf.zst"]),
    ("Gujr", &["NotoSansGujarati-Regular.ttf.zst"]),
    ("Guru", &["NotoSansGurmukhi-Regular.ttf.zst"]),
    ("Orya", &["NotoSansOriya-Regular.ttf.zst"]),
    ("Sinh", &["NotoSansSinhala-Regular.ttf.zst"]),
    ("Ethi", &["NotoSansEthiopic-Regular.ttf.zst"]),
    ("Syrc", &["NotoSansSyriac-Regular.ttf.zst"]),
    ("Thaa", &["NotoSansThaana-Regular.ttf.zst"]),
    ("Tfng", &["NotoSansTifinagh-Regular.ttf.zst"]),
    ("Thai", &["NotoSansThai-Regular.ttf.zst"]),
    ("Laoo", &["NotoSansLao-Regular.ttf.zst"]),
    ("Khmr", &["NotoSansKhmer-Regular.ttf.zst"]),
    ("Mymr", &["NotoSansMyanmar-Regular.ttf.zst"]),
    ("Tibt", &["NotoSerifTibetan-Regular.ttf.zst"]),
    ("Armn", &["NotoSerifArmenian-Regular.ttf.zst"]),
    ("Geor", &["NotoSerifGeorgian-Regular.ttf.zst"]),
    ("Hans", &["NotoSansSC-Regular.ttf.zst"]),
    ("Hant", &["NotoSansTC-Regular.ttf.zst"]),
    ("Jpan", &["NotoSansJP-Regular.ttf.zst"]),
    ("Hang", &["NotoSansKR-Regular.ttf.zst"]),
];

pub fn canonical_zst_fonts_for_iso15924(script: &str) -> &'static [&'static str] {
    let lc = script.trim().to_ascii_lowercase();
    let canon = if lc.is_empty() || lc.starts_with("latin") || lc == "latn" {
        "Latn"
    } else if lc == "cyrl" || lc == "cyrillic" {
        "Cyrl"
    } else if lc == "grek" || lc == "greek" {
        "Grek"
    } else if lc == "arab" || lc == "arabic" {
        "Arab"
    } else if lc == "aran" || lc == "nastaliq" {
        "Aran"
    } else if lc == "hebr" || lc == "hebrew" {
        "Hebr"
    } else if lc.starts_with("devanagari") || matches!(lc.as_str(), "deva" | "hindi" | "nepali") {
        "Deva"
    } else if lc == "beng" || lc == "bengali" {
        "Beng"
    } else if lc == "taml" || lc == "tamil" {
        "Taml"
    } else if lc == "telu" || lc == "telugu" {
        "Telu"
    } else if lc == "mlym" || lc == "malayalam" {
        "Mlym"
    } else if lc == "knda" || lc == "kannada" {
        "Knda"
    } else if lc == "gujr" || lc == "gujarati" {
        "Gujr"
    } else if lc == "guru" || lc == "gurmukhi" {
        "Guru"
    } else if lc == "orya" || lc == "oriya" {
        "Orya"
    } else if lc == "sinh" || lc == "sinhala" {
        "Sinh"
    } else if lc.starts_with("ethiopic") || matches!(lc.as_str(), "ethi" | "amharic" | "amheric") {
        "Ethi"
    } else if lc == "syrc" || lc == "syriac" {
        "Syrc"
    } else if lc == "thaa" || lc == "thaana" {
        "Thaa"
    } else if matches!(lc.as_str(), "tfng" | "tifinagh" | "tifenagh") {
        "Tfng"
    } else if lc == "thai" {
        "Thai"
    } else if lc == "laoo" || lc == "lao" {
        "Laoo"
    } else if lc == "khmr" || lc == "khmer" {
        "Khmr"
    } else if matches!(lc.as_str(), "mymr" | "burmese" | "myanmar") {
        "Mymr"
    } else if lc == "tibt" || lc == "tibetan" {
        "Tibt"
    } else if lc == "armn" || lc == "armenian" {
        "Armn"
    } else if lc == "geor" || lc == "georgian" {
        "Geor"
    } else if matches!(lc.as_str(), "kore" | "hang" | "korean" | "hangul") {
        "Hang"
    } else if lc == "hant" {
        "Hant"
    } else if lc.starts_with("han") || matches!(lc.as_str(), "hans" | "hani" | "cjk") {
        "Hans"
    } else if lc == "jpan" || lc == "japanese" {
        "Jpan"
    } else if lc == "nkoo" || lc == "nko" || lc == "n'ko" {
        return &["NotoSansNKo-Regular.ttf.zst"];
    } else {
        return &[];
    };
    CANONICAL_ISO15924_TO_ZST_FONTS
        .iter()
        .find(|(k, _)| *k == canon)
        .map(|(_, v)| *v)
        .unwrap_or(&[])
}

/// Resuelve en disco la fuente canónica exigida para una escritura ISO 15924 o falla cerrado (`SLICE-EV2NB-03`).
/// Nunca sustituye `Nkoo` por `CharisSIL-Regular.ttf.zst`.
pub fn require_installed_canonical_font_for_script(
    script: &str,
    fonts_dir: &Path,
) -> Result<&'static str, String> {
    let candidates = canonical_zst_fonts_for_iso15924(script);
    if candidates.is_empty() {
        return Err(format!("Sin perfil tipográfico canónico para '{script}'"));
    }
    for &fname in candidates {
        if fonts_dir.join(fname).is_file() {
            return Ok(fname);
        }
    }
    if candidates.contains(&"NotoSansNKo-Regular.ttf.zst") {
        return Err("Fuente Nkoo (NotoSansNKo-Regular.ttf.zst) no instalada".to_string());
    }
    Err(format!(
        "Fuente requerida para '{script}' ({}) no instalada",
        candidates[0]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canonical_iso15924_fonts_have_1_to_1_zstd_parity_on_disk() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let fonts_dir = root.join("packs/fonts");
        assert_eq!(CANONICAL_ISO15924_TO_ZST_FONTS.len(), 31);
        for (script, candidates) in CANONICAL_ISO15924_TO_ZST_FONTS {
            let resolved = canonical_zst_fonts_for_iso15924(script);
            assert_eq!(resolved, *candidates);
            let mut found_valid = false;
            for fname in *candidates {
                let p = fonts_dir.join(fname);
                if p.is_file() {
                    let bytes = std::fs::read(&p).unwrap();
                    assert!(
                        bytes.len() >= 4 && bytes[0..4] == [0x28, 0xB5, 0x2F, 0xFD],
                        "Font {} must be valid Zstd frame",
                        p.display()
                    );
                    found_valid = true;
                }
            }
            assert!(
                found_valid,
                "ISO 15924 script '{}' has no valid .ttf.zst in packs/fonts/",
                script
            );
        }
    }

    #[test]
    fn script_resolution_uses_3nf_table_without_2letter_prefix_truncation() {
        assert_eq!(resolve_script_iso15924_for_lang_3nf("amh"), "Ethi");
        assert_eq!(resolve_script_iso15924_for_lang_3nf("mya"), "Mymr");
        assert_eq!(resolve_script_iso15924_for_lang_3nf("khm"), "Khmr");
        assert_eq!(resolve_script_iso15924_for_lang_3nf("urd"), "Aran");
        assert_eq!(resolve_script_iso15924_for_lang_3nf("zh-Hant"), "Hant");
        assert_eq!(resolve_script_iso15924_for_lang_3nf("zh-TW"), "Hant");
        assert_eq!(resolve_script_iso15924_for_lang_3nf("stp"), "Latn");
        assert_eq!(
            editorial_core::language_iso639_3_table::normalize_to_iso639_3_key("zh-Hant"),
            "cmn"
        );
        assert_eq!(
            editorial_core::language_iso639_3_table::normalize_to_iso639_3_key("yue-Hant"),
            "yue"
        );

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (_hans, hant, _hangul) = build_real_biblical_cjk_hant_and_hangul_closures(&root);
        for ch in "說獨兒將發髮後后乾幹穀谷裡裏里繫系係臺台隻只眾衆".chars()
        {
            assert!(
                hant.contains(&ch),
                "NotoSansTC Hant 1-to-N fiber must contain '{}'",
                ch
            );
        }
    }

    #[test]
    fn ekfonts_ekf1_bundle_roundtrip_and_tamper_rejection() {
        let entries = vec![
            (
                "NotoSansDevanagari-Regular.ttf".to_string(),
                "NotoSansDevanagari-Regular.ttf.zst".to_string(),
                vec![0x28u8, 0xB5, 0x2F, 0xFD, 1, 2, 3, 4],
                sha256_hex(b"raw-deva-ttf-stub"),
                17usize,
            ),
            (
                "NotoNaskhArabic-Regular.ttf".to_string(),
                "NotoNaskhArabic-Regular.ttf.zst".to_string(),
                vec![0x28u8, 0xB5, 0x2F, 0xFD, 9, 8, 7, 6],
                sha256_hex(b"raw-arab-ttf-stub"),
                17usize,
            ),
        ];
        let mut bundle = build_ekfonts_bundle_bytes(&entries).expect("build EKF1 bundle");
        assert_eq!(&bundle[0..4], b"EKF1");
        let idx = verify_ekfonts_bundle_bytes(&bundle).expect("verify intact EKF1 bundle");
        assert_eq!(idx["fontCount"].as_u64(), Some(2));

        // Authenticate-then-Decompress tamper rejection
        let last = bundle.len() - 1;
        bundle[last] ^= 0xFF;
        let err = verify_ekfonts_bundle_bytes(&bundle).expect_err("tampered EKF1 must fail");
        assert!(err.contains("SHA-256"), "expected SHA-256 mismatch error, got: {err}");
    }

    #[test]
    fn nkoo_closure_has_zero_charissil_fallback_and_fails_closed() {
        assert_eq!(canonical_zst_fonts_for_iso15924("Nkoo"), &["NotoSansNKo-Regular.ttf.zst"]);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let fonts_dir = root.join("packs/fonts");
        let res = require_installed_canonical_font_for_script("Nkoo", &fonts_dir);
        if fonts_dir.join("NotoSansNKo-Regular.ttf.zst").is_file() {
            assert_eq!(res.expect("installed Nkoo"), "NotoSansNKo-Regular.ttf.zst");
        } else {
            assert_eq!(res.unwrap_err(), "Fuente Nkoo (NotoSansNKo-Regular.ttf.zst) no instalada");
        }
    }
}
