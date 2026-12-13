//! Compilador SSOT en 2 capas (`IW10`) de `web/data/evangelios/profiles_shelf_v2.json` +
//! `web/data/evangelios/ot_titles_v2.json` (`D-E02`, `D-E08`, `SLICE-EV2E-01`).
//!
//! Unifica `CLI = Web` precomputando en build-time para las ~253 lenguas con Evangelios:
//! capa 1 ligera por tuplas (`<= 20 KB` crudos, `<= 6 KB` gzip) y capa 2 perezosa `ot_titles_v2.json`,
//! usando UAX #24 sobre el texto real del `.ekpack`, cascada de 4 niveles sin OSIS crudo,
//! puente regional desde `vehicular_bridges.json` con fallback neutro `"en"` y doble techo `IW10`.

use editorial_core::bible::canonical_66_books_rosetta;
use editorial_core::language_iso639_3_table::{
    classify_by_iso639_3_primary_key, normalize_to_iso639_3_key,
};
use editorial_core::pack::EkpackSeekableContainer;
use editorial_typeset::evangelios_v2::script_and_sea::{
    active_marks_mode, detect_script_uax24, is_rtl_script, resolve_bcp47_script_override,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const GOSPEL_CODES: [&str; 4] = ["MRK", "MAT", "LUK", "JHN"];
const MAX_SHELF_PROFILES_RAW_BYTES: usize = 20 * 1024;
const MAX_SHELF_PROFILES_GZ_BYTES: usize = 6 * 1024;
const MAX_INITIAL_THREE_RAW_BYTES: usize = 51 * 1024;
const MAX_INITIAL_THREE_GZ_BYTES: usize = 14_950;
const ECHO_OT_CODES: [&str; 25] = [
    "GEN", "EXO", "LEV", "NUM", "DEU", "1SA", "1KI", "2KI", "JOB", "PSA", "PRO", "ISA", "JER",
    "EZK", "DAN", "HOS", "JOL", "MIC", "ZEC", "ACT", "ROM", "GAL", "HEB", "1PE", "REV",
];

fn canonical_gospel_verses(book: &str) -> usize {
    match book {
        "MRK" => 678,
        "MAT" => 1071,
        "LUK" => 1151,
        "JHN" => 879,
        _ => 678,
    }
}

#[derive(Debug, Deserialize)]
struct GuardaSrc {
    book_order: Vec<String>,
    book_titles: BTreeMap<String, Vec<String>>,
    book_title_aliases: BTreeMap<String, String>,
    #[serde(default)]
    book_titles_extra: BTreeMap<String, BTreeMap<String, String>>,
    bridges: Vec<[String; 2]>,
}

#[derive(Debug, Clone, Default)]
pub struct VehicularBridgeOverride {
    pub bridge_web_code: Option<String>,
    pub macro_region_id: Option<usize>,
}

/// Tupla compacta IW10: `[sc, rtl(0|1), br, por_mask(0..15), av_mask, mrk, mat, luk, jhn]`.
pub type ShelfProfileTuple = (
    String,
    u8,
    String,
    u8,
    u8,
    String,
    String,
    String,
    String,
);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilesShelfV2 {
    pub v: u32,
    pub cols: [String; 9],
    pub p: BTreeMap<String, ShelfProfileTuple>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pc: BTreeMap<String, BTreeMap<String, [u16; 2]>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OtTitlesV2 {
    pub v: u32,
    pub ot: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LangProfileV2 {
    pub sc: String,
    pub rtl: bool,
    pub m: [String; 3],
    pub br: String,
    pub por_mask: u8,
    pub por: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pc: BTreeMap<String, [u16; 2]>,
    pub av: Vec<String>,
    pub bk: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LangProfilesBundleV2 {
    pub schema: String,
    pub census_packs: usize,
    pub gospel_langs: usize,
    pub profiles: BTreeMap<String, LangProfileV2>,
    pub ot_titles: BTreeMap<String, BTreeMap<String, String>>,
}

fn looks_like_raw_osis(candidate: &str, usfm_code: &str) -> bool {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return true;
    }
    if usfm_code.eq_ignore_ascii_case("JOB") && trimmed == "Job" {
        return false;
    }
    trimmed.eq_ignore_ascii_case(usfm_code)
}

fn read_web_book_name(root: &Path, lang: &str, book_code: &str) -> Option<String> {
    let p = root
        .join("web/data/book_names")
        .join(format!("{lang}.json"));
    let raw = fs::read_to_string(p).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let arr = val.get("books")?.as_array()?;
    for item in arr {
        if item
            .get("code")
            .and_then(|v| v.as_str())
            .is_some_and(|c| c.eq_ignore_ascii_case(book_code))
            && let Some(name) = item.get("name").and_then(|v| v.as_str())
            && !looks_like_raw_osis(name, book_code)
        {
            return Some(name.trim().to_string());
        }
    }
    None
}

fn read_usfm_book_name(root: &Path, lang: &str, book_code: &str) -> Option<String> {
    let p = root
        .join("obras/biblia/build/usfm_book_names")
        .join(format!("{lang}.json"));
    let raw = fs::read_to_string(p).ok()?;
    let map: BTreeMap<String, String> = serde_json::from_str(&raw).ok()?;
    for (k, v) in map {
        if k.eq_ignore_ascii_case(book_code) && !looks_like_raw_osis(&v, book_code) {
            return Some(v.trim().to_string());
        }
    }
    None
}

fn read_guarda_book_name(guarda: &GuardaSrc, lang: &str, book_code: &str) -> Option<String> {
    if let Some(extra) = guarda
        .book_titles_extra
        .get(lang)
        .and_then(|m| m.get(book_code))
        && !looks_like_raw_osis(extra, book_code)
    {
        return Some(extra.trim().to_string());
    }
    let canon = guarda
        .book_title_aliases
        .get(lang)
        .map(String::as_str)
        .unwrap_or(lang);
    let pos = guarda
        .book_order
        .iter()
        .position(|b| b.eq_ignore_ascii_case(book_code))?;
    let row = guarda.book_titles.get(canon)?;
    let title = row.get(pos)?;
    if !looks_like_raw_osis(title, book_code) {
        Some(title.trim().to_string())
    } else {
        None
    }
}

fn read_rosetta_book_name(lang: &str, book_code: &str) -> Option<String> {
    let entry = canonical_66_books_rosetta()
        .iter()
        .find(|e| e.usfm_id.eq_ignore_ascii_case(book_code))?;
    let lower = lang.trim().to_ascii_lowercase();
    let title = match lower.as_str() {
        "es" | "spa" | "es-1909" => entry.es_name.as_str(),
        "ar" | "arb" => entry.ar_name.as_str(),
        "he" | "heb" | "hbo" => entry.he_name.as_str(),
        "ja" | "jpn" => entry.ja_name.as_str(),
        "hi" | "hin" => entry.hi_name.as_str(),
        _ => entry.en_name.as_str(),
    };
    if !looks_like_raw_osis(title, book_code) {
        Some(title.to_string())
    } else {
        None
    }
}

fn resolve_single_book_title_no_osis(
    root: &Path,
    guarda: &GuardaSrc,
    lang: &str,
    bridge: &str,
    book_code: &str,
) -> String {
    let canon = guarda
        .book_title_aliases
        .get(lang)
        .map(String::as_str)
        .unwrap_or(lang);
    for candidate in [lang, canon] {
        if let Some(t) = read_guarda_book_name(guarda, candidate, book_code) {
            return t;
        }
        if let Some(t) = read_web_book_name(root, candidate, book_code) {
            return t;
        }
        if let Some(t) = read_usfm_book_name(root, candidate, book_code) {
            return t;
        }
    }
    for b_cand in [bridge, "es", "en"] {
        if let Some(t) = read_web_book_name(root, b_cand, book_code) {
            return t;
        }
        if let Some(t) = read_guarda_book_name(guarda, b_cand, book_code) {
            return t;
        }
        if let Some(t) = read_usfm_book_name(root, b_cand, book_code) {
            return t;
        }
        if let Some(t) = read_rosetta_book_name(b_cand, book_code) {
            return t;
        }
    }
    book_code.to_string()
}

pub fn load_vehicular_bridges_map(root: &Path) -> BTreeMap<String, VehicularBridgeOverride> {
    let mut out = BTreeMap::new();
    let Ok(raw) = fs::read_to_string(root.join("web/data/vehicular_bridges.json")) else {
        return out;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return out;
    };
    let Some(obj) = val.get("bridges").and_then(|v| v.as_object()) else {
        return out;
    };
    for (k, v) in obj {
        let bridge_web_code = v
            .get("bridge_web_code")
            .and_then(|b| b.as_str())
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty());
        let macro_region_id = v
            .get("macro_region_id")
            .and_then(|r| r.as_u64())
            .map(|n| n as usize)
            .filter(|n| (1..=15).contains(n));
        out.insert(
            k.trim().to_ascii_lowercase(),
            VehicularBridgeOverride {
                bridge_web_code,
                macro_region_id,
            },
        );
    }
    out
}

pub fn resolve_regional_bridge_for_lang(
    lang: &str,
    guarda_bridges: &[[String; 2]],
    catalog_entry: Option<&serde_json::Value>,
    vehicular_bridges: &BTreeMap<String, VehicularBridgeOverride>,
    hosted: &BTreeSet<String>,
) -> String {
    let clean = lang.trim().to_ascii_lowercase();
    if matches!(clean.as_str(), "amh" | "tir" | "orm" | "som") {
        return "en".to_string();
    }
    let norm = normalize_to_iso639_3_key(&clean);
    let lookup_key = if !norm.is_empty() { norm } else { clean.as_str() };
    let _ = classify_by_iso639_3_primary_key(lookup_key);

    let vb_entry = vehicular_bridges
        .get(&clean)
        .or_else(|| vehicular_bridges.get(lookup_key));
    if let Some(entry) = vb_entry {
        if let Some(ref bwc) = entry.bridge_web_code
            && !bwc.eq_ignore_ascii_case(lang)
            && (hosted.is_empty() || hosted.contains(bwc))
        {
            return bwc.clone();
        }
        if entry.bridge_web_code.is_none() {
            return "en".to_string();
        }
    }

    let cat_reg = catalog_entry
        .and_then(|v| v.get("macro_region_id").or_else(|| v.get("macroRegionId")))
        .and_then(|v| v.as_u64())
        .map(|u| u as usize)
        .filter(|r| (1..=15).contains(r))
        .or_else(|| vb_entry.and_then(|e| e.macro_region_id));

    if let Some(region_1based) = cat_reg
        && let Some(pair) = guarda_bridges.get(region_1based - 1)
    {
        for cand in pair {
            if !cand.eq_ignore_ascii_case(lang) && (hosted.is_empty() || hosted.contains(cand)) {
                return cand.clone();
            }
        }
    }

    if clean == "en" {
        if hosted.is_empty() || hosted.contains("fr") {
            "fr".to_string()
        } else {
            "es".to_string()
        }
    } else {
        "en".to_string()
    }
}

fn collect_active_pack_langs(
    root: &Path,
) -> Result<Vec<(String, Option<serde_json::Value>)>, String> {
    let cat_path = root.join("web/data/offline_packs_catalog.json");
    if let Ok(raw) = fs::read_to_string(&cat_path)
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
        && let Some(arr) = val.get("packs").and_then(|v| v.as_array())
    {
        let mut out = Vec::with_capacity(arr.len());
        let mut seen = BTreeSet::new();
        for item in arr {
            if let Some(lang) = item.get("lang").and_then(|v| v.as_str()) {
                let l = lang.trim().to_string();
                if !l.is_empty() && seen.insert(l.clone()) {
                    out.push((l, Some(item.clone())));
                }
            }
        }
        if !out.is_empty() {
            return Ok(out);
        }
    }
    let mut out = Vec::new();
    let entries = fs::read_dir(root.join("packs")).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("ekpack")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            out.push((stem.to_string(), None));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

#[derive(Debug, Deserialize)]
struct PlanEncounterStub {
    b: String,
    s: String,
    e: String,
    vc: u16,
}

#[derive(Debug, Deserialize)]
struct PlanDocStub {
    encounters: Vec<PlanEncounterStub>,
}

fn parse_cv_stub(raw: &str) -> Option<(u16, u16)> {
    let mut it = raw.trim().split('.');
    let _bk = it.next()?;
    let ch: u16 = it.next()?.parse().ok()?;
    let v_raw = it.next()?;
    let v: u16 = v_raw.split('-').next()?.parse().ok()?;
    Some((ch, v))
}

pub fn build_lang_profiles_bundle(root: &Path) -> Result<LangProfilesBundleV2, String> {
    let guarda_bytes = fs::read(root.join("web/data/evangelios/guarda_3_v2.json"))
        .map_err(|e| format!("Error leyendo guarda_3_v2.json: {e}"))?;
    let guarda: GuardaSrc = serde_json::from_slice(&guarda_bytes).map_err(|e| e.to_string())?;
    let plan_bytes = fs::read(root.join("web/data/evangelios/plan_evangelios_v2.json"))
        .map_err(|e| format!("Error leyendo plan_evangelios_v2.json: {e}"))?;
    let plan_doc: PlanDocStub = serde_json::from_slice(&plan_bytes).map_err(|e| e.to_string())?;

    let active_packs = collect_active_pack_langs(root)?;
    let hosted: BTreeSet<String> = active_packs.iter().map(|(l, _)| l.clone()).collect();
    let vehicular_bridges = load_vehicular_bridges_map(root);
    let census_packs = active_packs.len();

    let mut profiles = BTreeMap::new();
    let mut ot_langs_needed: BTreeSet<String> = [
        "es", "en", "fr", "pt", "ar", "hi", "ru", "sw", "zh-Hans", "id", "tr", "it", "ja", "ko",
        "bn", "ur", "fa", "mya", "lao", "npi", "vie", "hau",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();

    for (lang, cat_item) in &active_packs {
        let pack_path = root.join("packs").join(format!("{lang}.ekpack"));
        let Ok(pack_bytes) = fs::read(&pack_path) else {
            continue;
        };
        let Ok((preamble, hdr)) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&pack_bytes) else {
            continue;
        };

        let mut available_gospels = Vec::new();
        let mut por_mask = 0u8;
        let mut pc_map: BTreeMap<String, [u16; 2]> = BTreeMap::new();
        for (g_idx, g_code) in GOSPEL_CODES.iter().enumerate() {
            if let Some(bk) = hdr.books.iter().find(|b| b.usfm_id.eq_ignore_ascii_case(g_code))
                && bk.verse_count > 0
            {
                available_gospels.push((*g_code).to_string());
                let bk_total = canonical_gospel_verses(g_code);
                if (bk.verse_count as usize * 100) < (bk_total * 85) {
                    por_mask |= 1u8 << g_idx;
                    let start = bk.frame_byte_offset as usize;
                    let end = start.saturating_add(bk.frame_byte_len as usize);
                    let mut present_cvs: BTreeSet<(u16, u16)> = BTreeSet::new();
                    if end <= pack_bytes.len()
                        && let Ok(pairs) = EkpackSeekableContainer::decode_single_book_from_range(
                            &hdr,
                            preamble.codec_id,
                            &bk.usfm_id,
                            &pack_bytes[start..end],
                        )
                    {
                        for (osis, txt) in pairs {
                            if !txt.trim().is_empty()
                                && let Some(cv) = parse_cv_stub(&osis)
                            {
                                present_cvs.insert(cv);
                            }
                        }
                    }
                    let enc_refs: Vec<&PlanEncounterStub> = plan_doc
                        .encounters
                        .iter()
                        .filter(|e| e.b.eq_ignore_ascii_case(g_code))
                        .collect();
                    let mut non_empty_encs = 0u16;
                    let mut matched_verses = 0usize;
                    let mut canonical_sum = 0usize;
                    for er in &enc_refs {
                        canonical_sum += er.vc as usize;
                        if let (Some(scv), Some(ecv)) = (parse_cv_stub(&er.s), parse_cv_stub(&er.e)) {
                            let c = present_cvs.range(scv..=ecv).count();
                            if c > 0 {
                                non_empty_encs = non_empty_encs.saturating_add(1);
                                matched_verses += c;
                            }
                        }
                    }
                    let denom = canonical_sum.max(bk_total).max(1) as f64;
                    let pct = ((matched_verses as f64) * 100.0 / denom).round().clamp(0.0, 100.0) as u16;
                    pc_map.insert((*g_code).to_string(), [pct, non_empty_encs]);
                }
            }
        }
        if available_gospels.is_empty() {
            continue;
        }
        let is_portion = por_mask != 0;
        let has_ot = hdr
            .books
            .iter()
            .any(|b| ECHO_OT_CODES.iter().any(|ot| ot.eq_ignore_ascii_case(&b.usfm_id)));

        let mut sample = String::with_capacity(512);
        if let Some(first_bk) = available_gospels.first()
            && let Some(entry) = hdr.books.iter().find(|b| b.usfm_id.eq_ignore_ascii_case(first_bk))
        {
            let start = entry.frame_byte_offset as usize;
            let end = start.saturating_add(entry.frame_byte_len as usize);
            if end <= pack_bytes.len()
                && let Ok(pairs) = EkpackSeekableContainer::decode_single_book_from_range(
                    &hdr,
                    preamble.codec_id,
                    &entry.usfm_id,
                    &pack_bytes[start..end],
                )
            {
                for (_, txt) in pairs.into_iter().take(12) {
                    sample.push_str(txt.trim());
                    sample.push(' ');
                }
            }
        }

        let script = resolve_bcp47_script_override(lang, detect_script_uax24(&sample)).to_string();
        let rtl = is_rtl_script(&script);
        let marks_raw = active_marks_mode(&script).unicode_marks();
        let marks = [
            marks_raw[0].to_string(),
            marks_raw[1].to_string(),
            marks_raw[2].to_string(),
        ];

        let bridge = resolve_regional_bridge_for_lang(
            lang,
            &guarda.bridges,
            cat_item.as_ref(),
            &vehicular_bridges,
            &hosted,
        );
        if has_ot {
            ot_langs_needed.insert(lang.clone());
        }
        ot_langs_needed.insert(bridge.clone());

        let mut bk_titles = BTreeMap::new();
        for g_code in GOSPEL_CODES {
            bk_titles.insert(
                g_code.to_string(),
                resolve_single_book_title_no_osis(root, &guarda, lang, &bridge, g_code),
            );
        }

        profiles.insert(
            lang.clone(),
            LangProfileV2 {
                sc: script,
                rtl,
                m: marks,
                br: bridge,
                por_mask,
                por: is_portion,
                pc: pc_map,
                av: available_gospels,
                bk: bk_titles,
            },
        );
    }

    let mut ot_titles = BTreeMap::new();
    for lang in ot_langs_needed {
        let bridge = profiles
            .get(&lang)
            .map(|p| p.br.as_str())
            .unwrap_or("en");
        let mut book_map = BTreeMap::new();
        for ot_code in ECHO_OT_CODES {
            book_map.insert(
                ot_code.to_string(),
                resolve_single_book_title_no_osis(root, &guarda, &lang, bridge, ot_code),
            );
        }
        ot_titles.insert(lang, book_map);
    }

    let gospel_langs = profiles.len();
    Ok(LangProfilesBundleV2 {
        schema: "ekovoz.evangelios.lang_profiles.v2".to_string(),
        census_packs,
        gospel_langs,
        profiles,
        ot_titles,
    })
}

pub fn gospel_mask_from_av(av: &[String]) -> u8 {
    let mut mask = 0u8;
    for (idx, code) in GOSPEL_CODES.iter().enumerate() {
        if av.iter().any(|b| b.eq_ignore_ascii_case(code)) {
            mask |= 1u8 << idx;
        }
    }
    mask
}

pub fn build_two_layer_profiles_v2(
    bundle: &LangProfilesBundleV2,
) -> (ProfilesShelfV2, OtTitlesV2) {
    let mut p = BTreeMap::new();
    let mut pc = BTreeMap::new();
    for (lang, prof) in &bundle.profiles {
        let av_mask = gospel_mask_from_av(&prof.av);
        let mrk = prof.bk.get("MRK").cloned().unwrap_or_default();
        let mat = prof.bk.get("MAT").cloned().unwrap_or_default();
        let luk = prof.bk.get("LUK").cloned().unwrap_or_default();
        let jhn = prof.bk.get("JHN").cloned().unwrap_or_default();
        p.insert(
            lang.clone(),
            (
                prof.sc.clone(),
                u8::from(prof.rtl),
                prof.br.clone(),
                prof.por_mask,
                av_mask,
                mrk,
                mat,
                luk,
                jhn,
            ),
        );
        if !prof.pc.is_empty() {
            pc.insert(lang.clone(), prof.pc.clone());
        }
    }
    let shelf = ProfilesShelfV2 {
        v: 2,
        cols: [
            "sc".to_string(),
            "rtl".to_string(),
            "br".to_string(),
            "pm".to_string(),
            "av".to_string(),
            "mrk".to_string(),
            "mat".to_string(),
            "luk".to_string(),
            "jhn".to_string(),
        ],
        p,
        pc,
    };
    let ot = OtTitlesV2 {
        v: 2,
        ot: bundle.ot_titles.clone(),
    };
    (shelf, ot)
}

fn measure_gzip_bytes_node(payload: &[u8]) -> Option<usize> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("node")
        .arg("-e")
        .arg("const fs=require('fs'),z=require('zlib');process.stdout.write(String(z.gzipSync(fs.readFileSync(0),{level:9}).length))")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(payload).ok()?;
    }
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).trim().parse::<usize>().ok()
}

fn atomic_write_file(out_path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = out_path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    fs::rename(&tmp, out_path).map_err(|e| e.to_string())
}

pub fn write_evangelios_v2_profiles(root: &Path) -> Result<(usize, usize, usize, usize), String> {
    let bundle = build_lang_profiles_bundle(root)?;
    let (shelf, ot_titles) = build_two_layer_profiles_v2(&bundle);
    let shelf_bytes = serde_json::to_vec(&shelf).map_err(|e| e.to_string())?;
    let ot_bytes = serde_json::to_vec(&ot_titles).map_err(|e| e.to_string())?;

    if shelf_bytes.len() > MAX_SHELF_PROFILES_RAW_BYTES {
        return Err(format!(
            "profiles_shelf_v2.json excede techo crudo ({} > {} B)",
            shelf_bytes.len(),
            MAX_SHELF_PROFILES_RAW_BYTES
        ));
    }
    let plan_bytes = fs::read(root.join("web/data/evangelios/plan_evangelios_v2.json"))
        .map_err(|e| format!("Error leyendo plan_evangelios_v2.json: {e}"))?;
    let guarda_bytes = fs::read(root.join("web/data/evangelios/guarda_3_v2.json"))
        .map_err(|e| format!("Error leyendo guarda_3_v2.json: {e}"))?;
    let initial_raw = plan_bytes.len() + guarda_bytes.len() + shelf_bytes.len();
    if initial_raw > MAX_INITIAL_THREE_RAW_BYTES {
        return Err(format!(
            "plan + guarda + profiles_shelf excede 51 KB crudos ({initial_raw} > {MAX_INITIAL_THREE_RAW_BYTES} B)"
        ));
    }
    if let (Some(gz_plan), Some(gz_guarda), Some(gz_shelf)) = (
        measure_gzip_bytes_node(&plan_bytes),
        measure_gzip_bytes_node(&guarda_bytes),
        measure_gzip_bytes_node(&shelf_bytes),
    ) {
        if gz_shelf > MAX_SHELF_PROFILES_GZ_BYTES {
            return Err(format!(
                "profiles_shelf_v2.json excede techo gzip ({gz_shelf} > {MAX_SHELF_PROFILES_GZ_BYTES} B)"
            ));
        }
        let gz_total = gz_plan + gz_guarda + gz_shelf;
        if gz_total > MAX_INITIAL_THREE_GZ_BYTES {
            return Err(format!(
                "IW10 violado: plan({gz_plan}) + guarda({gz_guarda}) + shelf({gz_shelf}) = {gz_total} > {MAX_INITIAL_THREE_GZ_BYTES} B"
            ));
        }
    }

    atomic_write_file(&root.join("web/data/evangelios/profiles_shelf_v2.json"), &shelf_bytes)?;
    atomic_write_file(&root.join("web/data/evangelios/ot_titles_v2.json"), &ot_bytes)?;
    let obsolete = root.join("web/data/evangelios/lang_profiles_v2.json");
    if obsolete.exists() {
        let _ = fs::remove_file(&obsolete);
    }
    Ok((
        bundle.census_packs,
        bundle.gospel_langs,
        shelf_bytes.len(),
        ot_bytes.len(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use editorial_core::language::resolve_workspace_root;

    #[test]
    fn test_evangelios_v2_two_layer_profiles_iw10_and_neutral_bridge() {
        let root = resolve_workspace_root();
        let bundle = build_lang_profiles_bundle(&root).expect("build evangelios v2 bundle");
        assert_eq!(bundle.census_packs, 262);
        assert!(!bundle.profiles.contains_key("jid"), "quarantined jid must stay absent without hardcoded filter");
        assert!(bundle.gospel_langs >= 250);

        for (lang, prof) in &bundle.profiles {
            for g in GOSPEL_CODES {
                let title = prof.bk.get(g).expect("gospel title");
                assert!(
                    !looks_like_raw_osis(title, g),
                    "Raw OSIS `{title}` leaked in `{lang}` book `{g}`"
                );
            }
        }
        let stp = bundle.profiles.get("stp").expect("stp profile");
        assert_eq!(stp.br, "es");
        assert!(!stp.por);
        assert_eq!(stp.por_mask, 0);
        assert_eq!(stp.bk["MRK"], "Markos");
        assert_eq!(stp.bk["MAT"], "Mateo");
        assert_eq!(stp.bk["LUK"], "Lukas");
        assert_eq!(stp.bk["JHN"], "Juan");

        let ydd = bundle.profiles.get("ydd").expect("ydd profile");
        assert_eq!(ydd.br, "en", "ydd MUST use neutral bridge `en`, never region-1 `es`");
        assert_eq!(ydd.sc, "Hebr");
        assert!(ydd.rtl);
        assert_eq!(ydd.m, ["★", "?", "←"]);
        assert_ne!(ydd.bk["MRK"], "MRK");

        let ar = bundle.profiles.get("ar").expect("ar profile");
        assert_eq!(ar.sc, "Arab");
        assert!(ar.rtl);
        assert_eq!(ar.m, ["★", "؟", "←"]);

        let nay = bundle.profiles.get("nay").expect("nay profile");
        assert!(nay.por);
        assert_ne!(nay.por_mask, 0);
        assert_ne!(nay.por_mask & 8, 0, "nay JHN bit must be set in por_mask");
        assert!(nay.pc.contains_key("JHN"));

        let (shelf, ot_titles) = build_two_layer_profiles_v2(&bundle);
        assert!(!shelf.p.contains_key("jid"));
        assert!(shelf.p.len() >= 250);
        assert_eq!(shelf.cols[3], "pm");
        assert_eq!(shelf.p["stp"].2, "es");
        assert_eq!(shelf.p["ydd"].2, "en");
        assert_eq!(shelf.p["es"].4, 15);
        assert!(shelf.pc.len() <= 6);
        assert!(ot_titles.ot.contains_key("es"));

        let shelf_bytes = serde_json::to_vec(&shelf).unwrap();
        let plan_bytes = fs::read(root.join("web/data/evangelios/plan_evangelios_v2.json")).unwrap();
        let guarda_bytes = fs::read(root.join("web/data/evangelios/guarda_3_v2.json")).unwrap();
        assert!(
            shelf_bytes.len() <= MAX_SHELF_PROFILES_RAW_BYTES,
            "profiles_shelf_v2 raw={} > {}",
            shelf_bytes.len(),
            MAX_SHELF_PROFILES_RAW_BYTES
        );
        let raw_sum = plan_bytes.len() + guarda_bytes.len() + shelf_bytes.len();
        assert!(
            raw_sum <= MAX_INITIAL_THREE_RAW_BYTES,
            "plan+guarda+shelf raw={} > {}",
            raw_sum,
            MAX_INITIAL_THREE_RAW_BYTES
        );
        let gz_shelf = measure_gzip_bytes_node(&shelf_bytes).expect("node gzip shelf");
        let gz_plan = measure_gzip_bytes_node(&plan_bytes).expect("node gzip plan");
        let gz_guarda = measure_gzip_bytes_node(&guarda_bytes).expect("node gzip guarda");
        assert!(
            gz_shelf <= MAX_SHELF_PROFILES_GZ_BYTES,
            "profiles_shelf_v2 gz={} > {}",
            gz_shelf,
            MAX_SHELF_PROFILES_GZ_BYTES
        );
        assert!(
            gz_plan + gz_guarda + gz_shelf <= MAX_INITIAL_THREE_GZ_BYTES,
            "IW10 gz sum {} > {}",
            gz_plan + gz_guarda + gz_shelf,
            MAX_INITIAL_THREE_GZ_BYTES
        );
    }
}
