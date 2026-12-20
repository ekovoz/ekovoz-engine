//! Subcomando `compile-felices-pack` (`SLICE-FEL229B-01`, `ARB-EKOVOZ-165`).
//! Compila *Los Felices* (27 láminas, Mateo 5:1–12) directamente desde `.ekpack`
//! sobre el compositor único `editorial_typeset::felices_plate_pdf` (`CLI == WASM`).

use editorial_core::pack::EkpackSeekableContainer;
use editorial_typeset::evangelios_v2::protocol::sanitize_scripture_text;
use editorial_typeset::evangelios_v2::script_and_sea::{
    detect_script_uax24, resolve_bcp47_script_override,
};
use editorial_typeset::felices_plate_pdf::{
    FelicesPdfRequest, FelicesPlateInput, FelicesPlateMask, compose_felices_pdf,
};
use editorial_typeset::font_closure_zst::{
    canonical_zst_fonts_for_iso15924, require_installed_canonical_font_for_script,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const CANONICAL_ES_PLATES: [&str; 27] = [
    "Los felices del Señor Jesús",
    "Guarda / Respeto",
    "Separador Gráfico",
    "Página de Cortesía",
    "«y abriendo Su boca, les enseñaba diciendo:» (Mt 5:2)",
    "«Felices los pobres de espíritu…» (Mt 5:3a)",
    "«…pues ellos son el reino del cielo» (Mt 5:3b)",
    "«Felices los afligidos…» (Mt 5:4a)",
    "«…pues serán reconfortados» (Mt 5:4b)",
    "«Felices los humildes…» (Mt 5:5a)",
    "«…pues serán herederos de la tierra» (Mt 5:5b)",
    "«Felices los hambrientos y sedientos de la rectitud…» (Mt 5:6a)",
    "«…pues serán satisfechos» (Mt 5:6b)",
    "«Felices los compasivos…» (Mt 5:7a)",
    "«…pues ellos recibirán compasión» (Mt 5:7b)",
    "«Felices los de limpio corazón…» (Mt 5:8a)",
    "«…pues ellos verán a Dios» (Mt 5:8b)",
    "«Felices los pacificadores…» (Mt 5:9a)",
    "«…pues serán llamados hijos de Dios» (Mt 5:9b)",
    "«Felices los perseguidos debido a la rectitud…» (Mt 5:10a)",
    "«…pues ellos son el reino del cielo» (Mt 5:10b)",
    "«Felices son cuando los insultan, persiguen y falsamente dicen toda maldad contra ustedes debido a Mí» (Mt 5:11)",
    "«Alégrense y celebren, porque grande es su recompensa en el cielo…» (Mt 5:12a)",
    "«…porque de esta forma persiguieron a los portavoces antes que ustedes» (Mt 5:12b)",
    "«Cuando vio a las multitudes, subió a la colina y tomó asiento» (Mt 5:1a)",
    "«Sus alumnos se acercaron a Él,» (Mt 5:1b)",
    "Él indicó que esta obra sea compartida libremente entre sus felices.",
];

/// Mapeo `(plate_1_based, verse, role, pair_b_0based)` — paridad 1:1 con `web/mostrador/felices_runtime.js`.
const PLATE_MAT5_BINDINGS: [(usize, u16, &str, Option<usize>); 18] = [
    (5, 2, "full", None),
    (6, 3, "a", Some(6)),
    (7, 3, "b", None),
    (8, 4, "a", Some(8)),
    (9, 4, "b", None),
    (10, 5, "a", Some(10)),
    (11, 5, "b", None),
    (12, 6, "a", Some(12)),
    (13, 6, "b", None),
    (14, 7, "a", Some(14)),
    (15, 7, "b", None),
    (16, 8, "a", Some(16)),
    (17, 8, "b", None),
    (18, 9, "a", Some(18)),
    (19, 9, "b", None),
    (20, 10, "a", Some(20)),
    (21, 10, "b", None),
    (22, 11, "full", None),
];

const PLATE_MAT5_TAIL: [(usize, u16, &str, Option<usize>); 4] = [
    (23, 12, "a", Some(23)),
    (24, 12, "b", None),
    (25, 1, "a", Some(25)),
    (26, 1, "b", None),
];

#[derive(Debug, Deserialize)]
struct MaskRow {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    align: String,
    font_size: f64,
}

#[derive(Debug, Default, Deserialize)]
struct OfflinePacksCatalog {
    #[serde(default)]
    packs: Vec<OfflinePackMeta>,
}

#[derive(Debug, Deserialize)]
struct OfflinePackMeta {
    lang: String,
    #[serde(default)]
    autonym: String,
    #[serde(default)]
    name: String,
    #[serde(default, rename = "translationName")]
    translation_name: String,
    #[serde(default)]
    script: String,
    #[serde(default, rename = "spdxLicense")]
    spdx_license: String,
}

#[derive(Debug, Default, Deserialize)]
struct ShelfProfiles {
    #[serde(default)]
    p: BTreeMap<String, (String, u8, String, u8, u8, String, String, String, String)>,
}

fn is_rtl_lang(lang: &str, script: &str, shelf_rtl: bool) -> bool {
    if shelf_rtl || matches!(script, "Arab" | "Aran" | "Hebr" | "Syrc" | "Thaa" | "Nkoo") {
        return true;
    }
    let base = lang.split('-').next().unwrap_or(lang).to_ascii_lowercase();
    matches!(
        base.as_str(),
        "ar" | "arb"
            | "fa"
            | "fas"
            | "pes"
            | "ur"
            | "urd"
            | "he"
            | "heb"
            | "hbo"
            | "ps"
            | "pus"
            | "sd"
            | "snd"
            | "ug"
            | "uig"
            | "syc"
            | "dv"
            | "div"
            | "ckb"
            | "prs"
            | "azb"
            | "pnb"
            | "skr"
            | "bal"
            | "arc"
    )
}

fn is_nastaliq_lang(lang: &str, script: &str) -> bool {
    if script == "Aran" {
        return true;
    }
    let base = lang.split('-').next().unwrap_or(lang).to_ascii_lowercase();
    matches!(base.as_str(), "ur" | "urd" | "pnb" | "skr" | "ks" | "kas")
}

fn decode_mat_chapter5(pack_bytes: &[u8], lang: &str) -> Result<BTreeMap<u16, String>, String> {
    let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(pack_bytes)?;
    let mat_entry = hdr
        .books
        .iter()
        .find(|b| b.usfm_id.eq_ignore_ascii_case("MAT"))
        .ok_or_else(|| format!("Pack `{lang}.ekpack` no contiene el libro MAT"))?;
    let start = mat_entry.frame_byte_offset as usize;
    let end = start.saturating_add(mat_entry.frame_byte_len as usize);
    if end > pack_bytes.len() {
        return Err(format!("Rango MAT inválido en `{lang}.ekpack`"));
    }
    let pairs = EkpackSeekableContainer::decode_single_book_from_range(
        &hdr,
        preamble.codec_id,
        &mat_entry.usfm_id,
        &pack_bytes[start..end],
    )?;
    let mut verses = BTreeMap::new();
    for (osis, raw) in pairs {
        let mut parts = osis.trim().split('.');
        let _bk = parts.next();
        let ch_ok = parts.next().and_then(|c| c.parse::<u16>().ok()) == Some(5);
        if !ch_ok {
            continue;
        }
        let Some(v_part) = parts.next() else {
            continue;
        };
        let Ok(v_num) = v_part.split('-').next().unwrap_or("").parse::<u16>() else {
            continue;
        };
        if (1..=12).contains(&v_num) {
            let clean = sanitize_scripture_text(raw.trim());
            if !clean.is_empty() {
                verses.insert(v_num, clean);
            }
        }
    }
    Ok(verses)
}

fn load_font_for_script_and_fallback(root: &Path, script: &str) -> Result<(Vec<u8>, Option<Vec<u8>>), String> {
    let fonts_dir = root.join("packs/fonts");
    let latin_path = root.join("web/assets/fonts/CharisSIL-Regular.ttf");
    let latin_bytes = fs::read(&latin_path)
        .map_err(|e| format!("No se pudo leer {}: {e}", latin_path.display()))?;
    if script == "Latn" {
        return Ok((latin_bytes, None));
    }
    let candidates = canonical_zst_fonts_for_iso15924(script);
    if !candidates.is_empty() {
        let fname = require_installed_canonical_font_for_script(script, &fonts_dir)?;
        let zst_bytes =
            fs::read(fonts_dir.join(&fname)).map_err(|e| format!("Error leyendo {fname}: {e}"))?;
        let ttf = zstd::stream::decode_all(zst_bytes.as_slice())
            .map_err(|e| format!("Error descomprimiendo {fname}: {e}"))?;
        return Ok((ttf, Some(latin_bytes)));
    }
    Ok((latin_bytes, None))
}

fn normalize_lang_key(lang: &str) -> String {
    lang.trim().to_string()
}

pub fn run_compile_felices_pack(
    lang: &str,
    out_dir: &Path,
    paper: &str,
) -> Result<serde_json::Value, String> {
    let root = editorial_core::language::resolve_workspace_root();
    let clean_lang = normalize_lang_key(lang);
    let pack_path = root.join("packs").join(format!("{clean_lang}.ekpack"));
    let pack_bytes =
        fs::read(&pack_path).map_err(|e| format!("No se pudo leer {}: {e}", pack_path.display()))?;

    let verses = decode_mat_chapter5(&pack_bytes, &clean_lang)?;
    if clean_lang != "es" {
        let missing: Vec<u16> = (1..=12).filter(|v| !verses.contains_key(v)).collect();
        if !missing.is_empty() {
            return Err(format!(
                "Pack `{clean_lang}.ekpack` no tiene MAT 5:1-12 completo (faltan {missing:?})"
            ));
        }
    }

    let catalog_raw = fs::read(root.join("web/data/offline_packs_catalog.json")).unwrap_or_default();
    let catalog: OfflinePacksCatalog = serde_json::from_slice(&catalog_raw).unwrap_or_default();
    let pack_meta = catalog.packs.iter().find(|p| p.lang == clean_lang);

    let shelf_raw = fs::read(root.join("web/data/evangelios/profiles_shelf_v2.json")).unwrap_or_default();
    let shelf: ShelfProfiles = serde_json::from_slice(&shelf_raw).unwrap_or_default();
    let shelf_row = shelf.p.get(&clean_lang);

    let sample_txt: String = (1..=12)
        .filter_map(|v| verses.get(&v).map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ");
    let mut script = resolve_bcp47_script_override(&clean_lang, detect_script_uax24(&sample_txt)).to_string();
    if script == "Latn"
        && let Some(meta_sc) = pack_meta.map(|m| m.script.trim()).filter(|s| !s.is_empty() && *s != "Latn" && *s != "Latin")
    {
        script = meta_sc.to_string();
    }
    let is_rtl = is_rtl_lang(&clean_lang, &script, shelf_row.is_some_and(|r| r.1 != 0));
    let is_nastaliq = is_nastaliq_lang(&clean_lang, &script);
    let is_cursive = matches!(script.as_str(), "Arab" | "Aran" | "Syrc");

    let (primary_font_bytes, secondary_font_bytes) = load_font_for_script_and_fallback(&root, &script)?;

    let masks_raw = fs::read(root.join("web/assets/felices/masks.json"))
        .map_err(|e| format!("Error leyendo masks.json: {e}"))?;
    let masks_map: BTreeMap<String, Option<MaskRow>> =
        serde_json::from_slice(&masks_raw).map_err(|e| format!("masks.json inválido: {e}"))?;

    let mut plate_jpegs = Vec::with_capacity(27);
    for idx in 1..=27usize {
        let p = root.join(format!("web/assets/felices/plates/{idx:02}.jpg"));
        let bytes = fs::read(&p).map_err(|e| format!("Falta lámina {}: {e}", p.display()))?;
        plate_jpegs.push(bytes);
    }

    let mat_name = shelf_row
        .map(|r| r.6.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| if clean_lang == "es" { "Mateo".to_string() } else { "MAT".to_string() });
    let license = pack_meta
        .map(|m| m.spdx_license.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("CC-BY-SA-4.0");
    let autonym = pack_meta
        .map(|m| m.autonym.trim())
        .filter(|s| !s.is_empty())
        .or_else(|| pack_meta.map(|m| m.name.trim()).filter(|s| !s.is_empty()))
        .unwrap_or(&clean_lang);
    let trans_name = pack_meta
        .map(|m| m.translation_name.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(autonym);

    let is_es_canonical = clean_lang == "es";
    let (cover_title, cover_subtitle, colophon_text) = if is_es_canonical {
        (
            CANONICAL_ES_PLATES[0].to_string(),
            "Mateo 5:1–12 · Español Siglo XXI".to_string(),
            format!("{} · ekovoz.github.io · {license}", CANONICAL_ES_PLATES[26]),
        )
    } else {
        (
            format!("{mat_name} 5:1–12"),
            if trans_name == autonym {
                autonym.to_string()
            } else {
                format!("{autonym} · {trans_name}")
            },
            format!("ekovoz.github.io · archive.org/details/ekovoz · {clean_lang} · {license}"),
        )
    };

    let mut binding_by_plate: BTreeMap<usize, (u16, &str, Option<usize>)> = BTreeMap::new();
    for &(pl, v, role, pair_b) in PLATE_MAT5_BINDINGS.iter().chain(PLATE_MAT5_TAIL.iter()) {
        binding_by_plate.insert(pl, (v, role, pair_b));
    }

    let mut plates = Vec::with_capacity(27);
    for idx in 0..27usize {
        let p_num = idx + 1;
        let pid = format!("{p_num:04}");
        let mask = masks_map.get(&pid).and_then(|opt| opt.as_ref()).map(|m| FelicesPlateMask {
            x: m.x,
            y: m.y,
            width: m.width,
            height: m.height,
            align: m.align.clone(),
            font_size: m.font_size,
        });
        let (text, reference, paired_b_index) = if is_es_canonical {
            let txt = if idx == 0 {
                String::new()
            } else if p_num == 27 {
                colophon_text.clone()
            } else if matches!(p_num, 2..=4) {
                String::new()
            } else {
                CANONICAL_ES_PLATES[idx].to_string()
            };
            (txt, String::new(), None)
        } else if idx == 0 || matches!(p_num, 2..=4) {
            (String::new(), String::new(), None)
        } else if p_num == 27 {
            (colophon_text.clone(), String::new(), None)
        } else if let Some(&(v_num, role, pair_b)) = binding_by_plate.get(&p_num) {
            if role == "b" {
                (format!("5:{v_num}"), String::new(), None)
            } else {
                let raw_v = verses.get(&v_num).cloned().unwrap_or_default();
                (raw_v, format!("5:{v_num}"), pair_b)
            }
        } else {
            (String::new(), String::new(), None)
        };

        plates.push(FelicesPlateInput {
            plate_id: pid,
            jpeg_bytes: plate_jpegs[idx].clone(),
            text,
            reference,
            mask,
            paired_b_index,
        });
    }

    let paper_clean = if paper.eq_ignore_ascii_case("letter") { "letter" } else { "a4" };
    let paper_code: u8 = if paper_clean == "letter" { 1 } else { 0 };
    let ui_locale = if is_es_canonical { "es" } else { "en" };

    fs::create_dir_all(out_dir)
        .map_err(|e| format!("No se pudo crear directorio {}: {e}", out_dir.display()))?;

    let make_req = |is_booklet: bool| FelicesPdfRequest {
        lang: clean_lang.clone(),
        ui_locale: ui_locale.to_string(),
        paper_code,
        is_booklet,
        is_rtl,
        is_nastaliq,
        is_cursive,
        cover_title: cover_title.clone(),
        cover_subtitle: cover_subtitle.clone(),
        colophon_text: colophon_text.clone(),
        colophon_mode: editorial_typeset::colophon_policy::ColophonMode::PublicShare,
        primary_font_bytes: primary_font_bytes.clone(),
        secondary_font_bytes: secondary_font_bytes.clone(),
        plates: plates.clone(),
    };

    let sheets_out = compose_felices_pdf(&make_req(false))?;
    let booklet_out = compose_felices_pdf(&make_req(true))?;

    let sheets_name = format!("felices-{clean_lang}-v2-sheets-{paper_clean}.pdf");
    let booklet_name = format!("felices-{clean_lang}-v2-booklet-{paper_clean}.pdf");
    let sheets_path = out_dir.join(&sheets_name);
    let booklet_path = out_dir.join(&booklet_name);

    fs::write(&sheets_path, &sheets_out.pdf_bytes)
        .map_err(|e| format!("Error escribiendo {}: {e}", sheets_path.display()))?;
    fs::write(&booklet_path, &booklet_out.pdf_bytes)
        .map_err(|e| format!("Error escribiendo {}: {e}", booklet_path.display()))?;

    Ok(serde_json::json!({
        "schema": "ekovoz.felices.v2.receipt",
        "lang": clean_lang,
        "paper": paper_clean,
        "script": script,
        "is_rtl": is_rtl,
        "sheets_path": sheets_path.to_string_lossy(),
        "booklet_path": booklet_path.to_string_lossy(),
        "sheets_bytes": sheets_out.pdf_bytes.len(),
        "booklet_bytes": booklet_out.pdf_bytes.len(),
        "sheets_pages": sheets_out.physical_pages,
        "booklet_pages": booklet_out.physical_pages,
        "sheets_min_font_pt": sheets_out.min_font_pt_used,
        "booklet_min_font_pt": booklet_out.min_font_pt_used,
        "overflow_spills_sheets": sheets_out.overflow_spills,
        "overflow_spills_booklet": booklet_out.overflow_spills
    }))
}
