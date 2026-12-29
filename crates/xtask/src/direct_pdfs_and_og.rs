//! Generación determinista de tarjetas OpenGraph por macro-escritura (`web/og/*.png`, `GOLD-112/125`)
//! y Top-24 PDFs directos de Juan en modo Imprenta Simplex 1 cara (`0 B` dentro de `web/`, `GOLD-122/160`).

use std::collections::BTreeMap;
use std::fs;
use std::io::BufWriter;
use std::path::Path;

use editorial_core::pack::EkpackSeekableContainer;
use editorial_core::usfm::{UsfmParagraphStyle, VerseSpan};
use editorial_typeset::bible_typeset::PaperFormat;
use editorial_typeset::bible_typeset::streaming_tanda_pdf::{
    StreamingTandaRequest, TandaGeometryProfile, compose_streaming_tanda_pdf,
};
use image::{ExtendedColorType, ImageEncoder, Rgb, RgbImage, codecs::png::{CompressionType, FilterType, PngEncoder}};
use lopdf::{Dictionary, Object, Stream};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const CORE_24_DIRECT_PDF_LANGS: &[&str] = &[
    "en", "es", "fr", "pt", "it", "id", "tr", "ru", "zh-Hans", "zh-Hant", "ja", "ko",
    "hi", "bn", "ar", "ur", "fa", "vie", "mya", "npi", "lao", "sw", "hau", "stp",
];

const DIRECT_PDF_RELEASE_TAG: &str = "direct-pdfs-jhn-v1";
const DIRECT_PDF_RELEASE_BASE: &str =
    "https://github.com/ekovoz/ekovoz.github.io/releases/download/direct-pdfs-jhn-v1";
const ARCHIVE_ITEM_ID: &str = "ekovoz-open-bible-john-simplex-24";
const OG_MAX_SINGLE_BYTES: usize = 25_600;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DirectPdfEntry {
    pub lang: String,
    pub filename: String,
    pub release_url: String,
    pub archive_url: String,
    pub sha256: String,
    pub bytes: usize,
    pub pages: usize,
    pub verses: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DirectPdfsManifest {
    schema_version: String,
    release_tag: String,
    archive_item_id: String,
    edition_profile: String,
    book: String,
    entries: Vec<DirectPdfEntry>,
}

/// Resuelve cuál de las `8` tarjetas `web/og/og_<slug>.png` representa mejor la lengua/escritura.
pub fn resolve_og_card_slug(ui_hint: &str, script: &str) -> &'static str {
    let sc = script.trim().to_ascii_lowercase();
    let ui = ui_hint.trim().to_ascii_lowercase();
    match sc.as_str() {
        "arab" | "aran" | "hebr" | "syrc" | "thaa" => return "arab_fa_ur",
        "hans" | "hant" | "jpan" | "kore" => return "hans_hant",
        "deva" | "beng" | "guru" | "gujr" | "orya" | "taml" | "telu" | "knda" | "mlym" | "sinh" => {
            return "deva_beng";
        }
        "mymr" | "laoo" | "khmr" | "thai" | "tibt" => return "mya_lao",
        "cyrl" | "armn" | "geor" => return "cyrl",
        _ => {}
    }
    match ui.as_str() {
        "ar" | "fa" | "ur" => "arab_fa_ur",
        "zh-hans" | "zh-hant" | "ja" | "ko" => "hans_hant",
        "hi" | "bn" | "npi" => "deva_beng",
        "mya" | "lao" => "mya_lao",
        "ru" => "cyrl",
        "es" => "latn_es",
        "fr" | "pt" | "it" => "latn_fr_pt",
        _ => "latn_en",
    }
}

struct OgPalette {
    slug: &'static str,
    bg: [u8; 3],
    spine: [u8; 3],
    accent: [u8; 3],
    card: [u8; 3],
    ink: [u8; 3],
}

const OG_PALETTES_8: &[OgPalette] = &[
    OgPalette { slug: "latn_en", bg: [248, 245, 240], spine: [105, 48, 12], accent: [180, 83, 9], card: [255, 255, 255], ink: [28, 25, 23] },
    OgPalette { slug: "latn_es", bg: [248, 245, 240], spine: [124, 45, 18], accent: [217, 119, 6], card: [255, 255, 255], ink: [28, 25, 23] },
    OgPalette { slug: "latn_fr_pt", bg: [246, 244, 240], spine: [30, 58, 138], accent: [105, 48, 12], card: [255, 255, 255], ink: [28, 25, 23] },
    OgPalette { slug: "arab_fa_ur", bg: [247, 244, 237], spine: [6, 78, 59], accent: [180, 83, 9], card: [255, 255, 255], ink: [20, 24, 23] },
    OgPalette { slug: "hans_hant", bg: [248, 245, 240], spine: [127, 29, 29], accent: [180, 83, 9], card: [255, 255, 255], ink: [28, 25, 23] },
    OgPalette { slug: "deva_beng", bg: [250, 246, 238], spine: [154, 52, 18], accent: [19, 78, 74], card: [255, 255, 255], ink: [28, 25, 23] },
    OgPalette { slug: "mya_lao", bg: [247, 245, 239], spine: [88, 28, 135], accent: [105, 48, 12], card: [255, 255, 255], ink: [28, 25, 23] },
    OgPalette { slug: "cyrl", bg: [245, 245, 242], spine: [30, 41, 59], accent: [105, 48, 12], card: [255, 255, 255], ink: [15, 23, 42] },
];

fn fill_rect(img: &mut RgbImage, x0: u32, y0: u32, w: u32, h: u32, color: [u8; 3]) {
    let px = Rgb(color);
    let x_end = (x0 + w).min(img.width());
    let y_end = (y0 + h).min(img.height());
    for y in y0..y_end {
        for x in x0..x_end {
            img.put_pixel(x, y, px);
        }
    }
}

/// Emite exactamente las `8` tarjetas PNG (`1200x630`, `<= 25 KB` c/u) en `web/og/`.
pub fn emit_8_og_script_cards(web_dir: &Path) -> Result<usize, String> {
    let og_dir = web_dir.join("og");
    fs::create_dir_all(&og_dir).map_err(|e| format!("Error creando {}: {e}", og_dir.display()))?;
    for pal in OG_PALETTES_8 {
        let mut img = RgbImage::from_pixel(1200, 630, Rgb(pal.bg));
        // Lomo lateral y franja superior sobria (estilo papiro impresor)
        fill_rect(&mut img, 0, 0, 44, 630, pal.spine);
        fill_rect(&mut img, 44, 0, 1156, 18, pal.accent);
        // Hoja central limpia representando libro abierto / hoja carta 1 cara
        fill_rect(&mut img, 96, 68, 1020, 494, pal.card);
        fill_rect(&mut img, 96, 68, 1020, 12, pal.spine);
        fill_rect(&mut img, 96, 554, 1020, 8, pal.spine);
        // Representación geométrica de 2 columnas + regla focal sin artefactos de texto
        fill_rect(&mut img, 150, 126, 400, 26, pal.spine);
        fill_rect(&mut img, 150, 174, 240, 10, pal.accent);
        for row in 0..7u32 {
            let y = 224 + row * 38;
            let w_left = if row % 3 == 2 { 340 } else { 420 };
            let w_right = if row % 2 == 1 { 360 } else { 410 };
            fill_rect(&mut img, 150, y, w_left, 14, pal.ink);
            fill_rect(&mut img, 630, y, w_right, 14, pal.ink);
        }
        // Sello inferior de gratuidad / código abierto (barra sólida)
        fill_rect(&mut img, 150, 502, 220, 28, pal.accent);
        fill_rect(&mut img, 400, 502, 160, 28, pal.spine);

        let out_path = og_dir.join(format!("og_{}.png", pal.slug));
        let file = fs::File::create(&out_path)
            .map_err(|e| format!("Error abriendo {}: {e}", out_path.display()))?;
        let encoder = PngEncoder::new_with_quality(
            BufWriter::new(file),
            CompressionType::Best,
            FilterType::Sub,
        );
        encoder
            .write_image(img.as_raw(), 1200, 630, ExtendedColorType::Rgb8)
            .map_err(|e| format!("Error codificando {}: {e}", out_path.display()))?;
        let sz = fs::metadata(&out_path).map(|m| m.len() as usize).unwrap_or(0);
        if sz == 0 || sz > OG_MAX_SINGLE_BYTES {
            return Err(format!(
                "Tarjeta OG {} mide {} B (limite 1..={})",
                out_path.display(),
                sz,
                OG_MAX_SINGLE_BYTES
            ));
        }
    }
    Ok(OG_PALETTES_8.len())
}

fn normalize_typeset_script(raw_script: &str, lang: &str) -> String {
    editorial_core::language::normalize_iso15924_script(raw_script, lang).to_string()
}

fn parse_jhn_verse_spans(pairs: &[(String, String)]) -> Vec<VerseSpan> {
    let mut out = Vec::with_capacity(pairs.len());
    for (osis, txt) in pairs {
        let clean = txt.trim();
        if clean.is_empty() {
            continue;
        }
        let mut parts = osis.split('.');
        let book = parts.next().unwrap_or("JHN").to_string();
        let chapter = parts.next().and_then(|s| s.parse::<u16>().ok()).unwrap_or(1);
        let v_raw = parts.next().unwrap_or("1");
        let (verse_start, verse_end) = if let Some((a, b)) = v_raw.split_once('-') {
            let va = a.parse::<u16>().unwrap_or(1);
            let vb = b.parse::<u16>().unwrap_or(va);
            (va, vb.max(va))
        } else {
            let va = v_raw.parse::<u16>().unwrap_or(1);
            (va, va)
        };
        out.push(VerseSpan {
            book_usfm: book,
            chapter,
            verse_start,
            verse_end,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: clean.to_string(),
            footnote_glosses: Vec::new(),
        });
    }
    out
}

fn escape_pdf_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let c = if ch.is_ascii() { ch } else { ' ' };
        match c {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            _ => out.push(c),
        }
    }
    out
}

/// Agrega un colofón portátil de 2 líneas (`0-NC / 0-ND`, Bluetooth/fotocopia, URL y `archive.org`)
/// al final de la última página del PDF usando la fuente estándar PDF Type1 `/Helvetica` (0 fuentes extra, 0 tofu).
pub fn append_offline_colophon_footer(pdf_bytes: &[u8], lang: &str) -> Result<Vec<u8>, String> {
    let mut doc = lopdf::Document::load_mem(pdf_bytes)
        .map_err(|e| format!("lopdf load_mem fallo para {lang}: {e}"))?;
    let pages = doc.get_pages();
    let (&_last_num, &last_id) = pages
        .iter()
        .max_by_key(|(num, _)| *num)
        .ok_or_else(|| format!("Sin páginas PDF para colofón en {lang}"))?;

    let mut fcol_dict = Dictionary::new();
    fcol_dict.set("Type", Object::Name(b"Font".to_vec()));
    fcol_dict.set("Subtype", Object::Name(b"Type1".to_vec()));
    fcol_dict.set("BaseFont", Object::Name(b"Helvetica".to_vec()));
    let fcol_id = doc.add_object(Object::Dictionary(fcol_dict));

    let line1 = escape_pdf_literal(
        "Free open license (0-NC/0-ND): print 1-sided, photocopy, and share offline (Bluetooth/WhatsApp/USB) without permission.",
    );
    let line2 = escape_pdf_literal(&format!(
        "Portal: https://ekovoz.github.io/pdf/{}/  |  Archive mirror: https://archive.org/details/{}",
        lang, ARCHIVE_ITEM_ID
    ));
    let stream_body = format!(
        "q\n0 0 0 rg\nBT /FCol 6.8 Tf 36 22 Td ({}) Tj ET\nBT /FCol 6.8 Tf 36 13 Td ({}) Tj ET\nQ\n",
        line1, line2
    );
    let stream_id = doc.add_object(Object::Stream(Stream::new(
        Dictionary::new(),
        stream_body.into_bytes(),
    )));

    let res_ref_opt = {
        let page_obj = doc
            .get_object(last_id)
            .map_err(|e| format!("Error leyendo última página {lang}: {e}"))?;
        let page_dict = page_obj.as_dict().map_err(|e| format!("Page no es dict: {e}"))?;
        match page_dict.get(b"Resources") {
            Ok(Object::Reference(rid)) => Some(*rid),
            _ => None,
        }
    };

    if let Some(res_id) = res_ref_opt {
        let font_ref_opt = {
            let res_dict = doc.get_object(res_id).and_then(|o| o.as_dict()).map_err(|e| e.to_string())?;
            match res_dict.get(b"Font") {
                Ok(Object::Reference(fid)) => Some(*fid),
                _ => None,
            }
        };
        if let Some(fid) = font_ref_opt {
            let font_dict = doc.get_object_mut(fid).and_then(|o| o.as_dict_mut()).map_err(|e| e.to_string())?;
            font_dict.set("FCol", Object::Reference(fcol_id));
        } else {
            let res_dict = doc.get_object_mut(res_id).and_then(|o| o.as_dict_mut()).map_err(|e| e.to_string())?;
            let font_obj = res_dict.get_mut(b"Font");
            match font_obj {
                Ok(Object::Dictionary(fdict)) => fdict.set("FCol", Object::Reference(fcol_id)),
                _ => {
                    let mut fdict = Dictionary::new();
                    fdict.set("FCol", Object::Reference(fcol_id));
                    res_dict.set("Font", Object::Dictionary(fdict));
                }
            }
        }
    } else {
        let page_dict = doc.get_object_mut(last_id).and_then(|o| o.as_dict_mut()).map_err(|e| e.to_string())?;
        if !page_dict.has(b"Resources") {
            let mut rdict = Dictionary::new();
            let mut fdict = Dictionary::new();
            fdict.set("FCol", Object::Reference(fcol_id));
            rdict.set("Font", Object::Dictionary(fdict));
            page_dict.set("Resources", Object::Dictionary(rdict));
        } else if let Ok(Object::Dictionary(rdict)) = page_dict.get_mut(b"Resources") {
            match rdict.get_mut(b"Font") {
                Ok(Object::Dictionary(fdict)) => fdict.set("FCol", Object::Reference(fcol_id)),
                _ => {
                    let mut fdict = Dictionary::new();
                    fdict.set("FCol", Object::Reference(fcol_id));
                    rdict.set("Font", Object::Dictionary(fdict));
                }
            }
        }
    }

    {
        let page_dict = doc.get_object_mut(last_id).and_then(|o| o.as_dict_mut()).map_err(|e| e.to_string())?;
        let new_contents = match page_dict.get(b"Contents") {
            Ok(Object::Reference(old_id)) => Object::Array(vec![Object::Reference(*old_id), Object::Reference(stream_id)]),
            Ok(Object::Array(arr)) => {
                let mut next = arr.clone();
                next.push(Object::Reference(stream_id));
                Object::Array(next)
            }
            _ => Object::Reference(stream_id),
        };
        page_dict.set("Contents", new_contents);
    }

    let mut out = Vec::with_capacity(pdf_bytes.len() + 512);
    doc.save_to(&mut out)
        .map_err(|e| format!("Error guardando PDF con colofón para {lang}: {e}"))?;
    Ok(out)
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

/// Lee `obras/biblia/campo/direct_pdfs_manifest.json` si existe; retorna mapa `lang -> DirectPdfEntry`.
pub fn load_direct_pdf_entries(workspace_root: &Path) -> BTreeMap<String, DirectPdfEntry> {
    let path = workspace_root.join("obras/biblia/campo/direct_pdfs_manifest.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return BTreeMap::new();
    };
    let Ok(parsed) = serde_json::from_str::<DirectPdfsManifest>(&raw) else {
        return BTreeMap::new();
    };
    parsed
        .entries
        .into_iter()
        .map(|e| (e.lang.clone(), e))
        .collect()
}

/// Emite el resumen compacto y perezoso `web/data/distribution_mirrors.json` (~3 KB, 0 B en arranque frío)
/// exponiendo los 7 ZIPs regionales de diáspora y los 24 PDFs Simplex directos (GitHub Releases + Archive.org).
pub fn emit_distribution_mirrors_json(workspace_root: &Path, web_dir: &Path) -> Result<usize, String> {
    let regional_zips = crate::regional_zips::load_regional_zip_entries(workspace_root);
    let direct_entries: Vec<DirectPdfEntry> = load_direct_pdf_entries(workspace_root).into_values().collect();
    let payload = serde_json::json!({
        "schema_version": "1.0.0",
        "release_tag": DIRECT_PDF_RELEASE_TAG,
        "archive_item_id": ARCHIVE_ITEM_ID,
        "archive_collection_url": format!("https://archive.org/details/{}", ARCHIVE_ITEM_ID),
        "regional_zips": regional_zips,
        "direct_simplex_pdfs": direct_entries,
    });
    let data_dir = web_dir.join("data");
    fs::create_dir_all(&data_dir).map_err(|e| format!("Error creando {}: {e}", data_dir.display()))?;
    let out_path = data_dir.join("distribution_mirrors.json");
    fs::write(
        &out_path,
        serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| format!("Error escribiendo {}: {e}", out_path.display()))?;
    Ok(payload["regional_zips"].as_array().map(|a| a.len()).unwrap_or(0))
}

/// Compila los Top-24 Evangelios de Juan (Imprenta Simplex 1 cara) fuera de `web/` y emite
/// `direct_pdfs_manifest.json` + `archive_bundle.json` + `SHA256SUMS.txt` + `8` tarjetas `web/og/*.png`.
pub fn build_direct_pdfs_24_and_manifests(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<usize, String> {
    emit_8_og_script_cards(web_dir)?;

    let packs_manifest_raw = fs::read_to_string(workspace_root.join("packs/packs_manifest.json"))
        .map_err(|e| format!("Error leyendo packs_manifest.json: {e}"))?;
    let packs_val: serde_json::Value = serde_json::from_str(&packs_manifest_raw)
        .map_err(|e| format!("packs_manifest.json inválido: {e}"))?;
    let mut script_by_lang: BTreeMap<String, String> = BTreeMap::new();
    if let Some(arr) = packs_val["packs"].as_array() {
        for item in arr {
            if let Some(l) = item["lang"].as_str() {
                script_by_lang.insert(
                    l.to_string(),
                    item["script"].as_str().unwrap_or("").to_string(),
                );
            }
        }
    }

    let out_dir = workspace_root.join("obras/biblia/build/direct_pdfs_24");
    fs::create_dir_all(&out_dir).map_err(|e| format!("Error creando {}: {e}", out_dir.display()))?;

    let mut entries = Vec::with_capacity(CORE_24_DIRECT_PDF_LANGS.len());
    let mut sums_lines = String::new();
    let mut archive_files = Vec::new();

    for lang in CORE_24_DIRECT_PDF_LANGS {
        let pack_path = workspace_root.join("packs").join(format!("{}.ekpack", lang));
        let pack_bytes = fs::read(&pack_path)
            .map_err(|e| format!("Error leyendo {}: {e}", pack_path.display()))?;
        let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&pack_bytes)?;
        let jhn_book = hdr
            .books
            .iter()
            .find(|b| b.usfm_id.eq_ignore_ascii_case("JHN"))
            .ok_or_else(|| format!("Libro JHN faltante en {}.ekpack", lang))?;
        let start = jhn_book.frame_byte_offset as usize;
        let end = start.saturating_add(jhn_book.frame_byte_len as usize);
        if end > pack_bytes.len() {
            return Err(format!("Rango inválido para JHN en {}.ekpack", lang));
        }
        let pairs = EkpackSeekableContainer::decode_single_book_from_range(
            &hdr,
            preamble.codec_id,
            &jhn_book.usfm_id,
            &pack_bytes[start..end],
        )?;
        let spans = parse_jhn_verse_spans(&pairs);
        if spans.is_empty() {
            return Err(format!("Zero spans en JHN para {}", lang));
        }
        let raw_script = script_by_lang.get(*lang).map(String::as_str).unwrap_or("");
        let script = normalize_typeset_script(raw_script, lang);
        let is_rtl = matches!(script.as_str(), "Arab" | "Aran" | "Hebr" | "Syrc" | "Thaa");
        let jhn_title =
            editorial_typeset::editorial_pdf_spec::resolve_book_title_3_tier(workspace_root, lang, "JHN");

        let req = StreamingTandaRequest {
            tanda_id: &jhn_title,
            lang_code: lang,
            script_iso15924: &script,
            is_rtl,
            paper: PaperFormat::IsoA4,
            geometry: TandaGeometryProfile::OneColReading,
            verses: &spans,
            bridge_verses: None,
            max_pages: 50,
        };
        let receipt = compose_streaming_tanda_pdf(&req)
            .map_err(|e| format!("Error compilando JHN Simplex para {}: {}", lang, e))?;
        let pdf_with_colophon = append_offline_colophon_footer(&receipt.pdf_bytes, lang)?;
        if !pdf_with_colophon.starts_with(b"%PDF-") || pdf_with_colophon.len() <= 5_000 {
            return Err(format!(
                "PDF inválido para {} ({} B)",
                lang,
                pdf_with_colophon.len()
            ));
        }

        let filename = format!("ekovoz_jhn_{}_simplex.pdf", lang);
        let pdf_path = out_dir.join(&filename);
        fs::write(&pdf_path, &pdf_with_colophon)
            .map_err(|e| format!("Error escribiendo {}: {e}", pdf_path.display()))?;

        let sha = sha256_hex(&pdf_with_colophon);
        let release_url = format!("{}/{}", DIRECT_PDF_RELEASE_BASE, filename);
        let archive_url = format!("https://archive.org/download/{}/{}", ARCHIVE_ITEM_ID, filename);
        sums_lines.push_str(&format!("{}  {}\n", sha, filename));
        archive_files.push(serde_json::json!({
            "filename": filename,
            "local_path": format!("obras/biblia/build/direct_pdfs_24/{}", filename),
            "lang": lang,
            "sha256": sha,
            "bytes": pdf_with_colophon.len(),
        }));
        entries.push(DirectPdfEntry {
            lang: (*lang).to_string(),
            filename,
            release_url,
            archive_url,
            sha256: sha,
            bytes: pdf_with_colophon.len(),
            pages: receipt.page_count,
            verses: receipt.verses_emitted,
        });
    }

    let regional_zips = crate::regional_zips::build_regional_zips_and_manifest(
        workspace_root,
        &out_dir,
        &entries,
        DIRECT_PDF_RELEASE_BASE,
        DIRECT_PDF_RELEASE_TAG,
        ARCHIVE_ITEM_ID,
    )?;
    for z in &regional_zips {
        sums_lines.push_str(&format!("{}  {}\n", z.sha256, z.filename));
        archive_files.push(serde_json::json!({
            "filename": z.filename,
            "local_path": format!("obras/biblia/build/direct_pdfs_24/{}", z.filename),
            "group_id": z.id,
            "langs": z.langs,
            "sha256": z.sha256,
            "bytes": z.bytes,
        }));
    }

    fs::write(out_dir.join("SHA256SUMS.txt"), sums_lines)
        .map_err(|e| format!("Error escribiendo SHA256SUMS.txt: {e}"))?;

    let campo_dir = workspace_root.join("obras/biblia/campo");
    fs::create_dir_all(&campo_dir).map_err(|e| e.to_string())?;
    let manifest = DirectPdfsManifest {
        schema_version: "1.0.0".to_string(),
        release_tag: DIRECT_PDF_RELEASE_TAG.to_string(),
        archive_item_id: ARCHIVE_ITEM_ID.to_string(),
        edition_profile: "01_1col_lectura".to_string(),
        book: "JHN".to_string(),
        entries,
    };
    fs::write(
        campo_dir.join("direct_pdfs_manifest.json"),
        serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| format!("Error escribiendo direct_pdfs_manifest.json: {e}"))?;

    let archive_bundle = serde_json::json!({
        "schema_version": "1.0.0",
        "identifier": ARCHIVE_ITEM_ID,
        "mediatype": "texts",
        "collection": "opensource",
        "title": "Ekovoz Open Printable Bible — Gospel of John Simplex PDFs (24 Languages)",
        "description": "Free, zero-tracking, open-licensed printable Gospel of John PDF editions formatted for 1-sided local print-shops (01_1col_lectura). Canonical portal: https://ekovoz.github.io/pdf/",
        "licenseurl": "https://creativecommons.org/licenses/by-sa/4.0/",
        "subject": ["bible", "open-bible", "printable-pdf", "offline-first", "multilingual", "public-domain", "cc-by-sa"],
        "canonical_url": "https://ekovoz.github.io/pdf/",
        "files": archive_files,
    });
    fs::write(
        campo_dir.join("archive_bundle.json"),
        serde_json::to_string_pretty(&archive_bundle).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| format!("Error escribiendo archive_bundle.json: {e}"))?;

    Ok(manifest.entries.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_all_8_og_cards_under_budget_and_resolves_scripts() {
        let dir = tempfile::tempdir().unwrap();
        let web_dir = dir.path().join("web");
        let count = emit_8_og_script_cards(&web_dir).expect("8 OG PNGs must build cleanly");
        assert_eq!(count, 8);
        let mut total_bytes = 0usize;
        for pal in OG_PALETTES_8 {
            let p = web_dir.join("og").join(format!("og_{}.png", pal.slug));
            let raw = fs::read(&p).unwrap();
            assert!(raw.starts_with(b"\x89PNG\r\n\x1a\n"), "{} not PNG", pal.slug);
            assert!(raw.len() <= OG_MAX_SINGLE_BYTES, "{} exceeded 25 KB", pal.slug);
            total_bytes += raw.len();
        }
        assert!(total_bytes <= 204_800, "Total OG cards {} > 200 KB", total_bytes);
        assert_eq!(resolve_og_card_slug("ar", "Arab"), "arab_fa_ur");
        assert_eq!(resolve_og_card_slug("mya", "Mymr"), "mya_lao");
        assert_eq!(resolve_og_card_slug("hi", "Deva"), "deva_beng");
        assert_eq!(resolve_og_card_slug("zh-Hans", "Hans"), "hans_hant");
        assert_eq!(resolve_og_card_slug("ru", "Cyrl"), "cyrl");
        assert_eq!(resolve_og_card_slug("es", "Latn"), "latn_es");
        assert_eq!(resolve_og_card_slug("fr", "Latn"), "latn_fr_pt");
        assert_eq!(resolve_og_card_slug("en", "Latn"), "latn_en");
    }

    #[test]
    fn append_offline_colophon_to_last_page_preserves_pdf_validity() {
        let mut doc = lopdf::Document::with_version("1.4");
        let pages_id = doc.new_object_id();
        let content_id = doc.add_object(Stream::new(Dictionary::new(), b"q\nQ\n".to_vec()));
        let mut page_dict = Dictionary::new();
        page_dict.set("Type", Object::Name(b"Page".to_vec()));
        page_dict.set("Parent", Object::Reference(pages_id));
        page_dict.set("MediaBox", vec![0.into(), 0.into(), 595.into(), 842.into()]);
        page_dict.set("Contents", Object::Reference(content_id));
        let page_id = doc.add_object(page_dict);
        let mut pages_dict = Dictionary::new();
        pages_dict.set("Type", Object::Name(b"Pages".to_vec()));
        pages_dict.set("Count", 1);
        pages_dict.set("Kids", vec![Object::Reference(page_id)]);
        doc.objects.insert(pages_id, Object::Dictionary(pages_dict));
        let catalog_id = doc.add_object({
            let mut d = Dictionary::new();
            d.set("Type", Object::Name(b"Catalog".to_vec()));
            d.set("Pages", Object::Reference(pages_id));
            d
        });
        doc.trailer.set("Root", Object::Reference(catalog_id));
        let mut base_bytes = Vec::new();
        doc.save_to(&mut base_bytes).unwrap();

        let with_col = append_offline_colophon_footer(&base_bytes, "ar").expect("colophon append must succeed");
        let reloaded = lopdf::Document::load_mem(&with_col).expect("reloaded PDF must remain valid");
        assert_eq!(reloaded.get_pages().len(), 1);
        let raw_txt = String::from_utf8_lossy(&with_col);
        assert!(raw_txt.contains("/Helvetica"));
        assert!(raw_txt.contains("0-NC/0-ND"));
        assert!(raw_txt.contains("ekovoz.github.io/pdf/ar/"));
    }
}
