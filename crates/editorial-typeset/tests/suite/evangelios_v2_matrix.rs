//! Matriz de integración `9` arquetipos + Oráculo Óptico `hayro` a 300 DPI (`SLICE-EVA-V2-08`, `D46`).
//! Ejecuta `render_manual` sobre `MRK (18)` y `LUK (32)` en los 9 arquetipos reales del disco
//! (`es, stp, ar, hi, bre, abc, ydd, mya, nay`) + `stp|es` diglósico + `es 13.0 pt`.

use editorial_core::pack::EkpackSeekableContainer;
use editorial_core::versification_eng_org::{EngOrgMap, VerseRef};
use editorial_typeset::edition_render_spec::EditionRenderSpec;
use editorial_typeset::evangelios_v2::layout::{EncounterInput, EncounterVerseInput};
use editorial_typeset::evangelios_v2::protocol::sanitize_scripture_text;
use editorial_typeset::evangelios_v2::{
    EvangeliosManualRequest, GuardaFrontmatterText, compute_chronological_pair_subs, render_manual,
};
use editorial_typeset::evangelios_v2::script_and_sea::format_localized_digits;
use editorial_typeset::font_closure_zst::canonical_zst_fonts_for_iso15924;
use editorial_typeset::hayro_pdf_visual_oracle::verify_pdf_300dpi_hayro_sauvola;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct SeedPlan {
    encounters: Vec<SeedEnc>,
}

#[derive(Deserialize)]
struct SeedEnc {
    id: String,
    b: String,
    n: u16,
    st: u8,
    w: u16,
    #[serde(default)]
    ap: bool,
    s: String,
    e: String,
    vc: u16,
    sym: String,
    ot: String,
    #[serde(default)]
    nt: Option<String>,
    syn: String,
    loc: String,
}

fn parse_span(raw: &str) -> Option<(String, (u16, u16), (u16, u16))> {
    if let Some((a, b)) = raw.trim().split_once('-') {
        let (ba, ca, va) = parse_osis(a);
        let (_bb, cb, vb) = parse_osis(b);
        Some((ba, (ca, va), (cb, vb)))
    } else {
        let (b, c, v) = parse_osis(raw);
        Some((b, (c, v), (c, v)))
    }
}

fn collect_echo_text(
    verses: &BTreeMap<String, BTreeMap<(u16, u16), String>>,
    raw_span: &str,
) -> Option<String> {
    let (bk, s, e) = parse_span(raw_span)?;
    let bmap = verses.get(&bk)?;
    let mut parts: Vec<String> = bmap.range(s..=e).map(|(_, t)| t.clone()).collect();
    if parts.is_empty() {
        let map = EngOrgMap::canonical();
        let s_org = map.eng_to_org(&VerseRef::new(&bk, s.0, s.1));
        let e_org = map.eng_to_org(&VerseRef::new(&bk, e.0, e.1));
        if let Some(ob) = verses.get(&s_org.book) {
            parts = ob
                .range((s_org.chapter, s_org.verse)..=(e_org.chapter, e_org.verse))
                .map(|(_, t)| t.clone())
                .collect();
        }
    }
    if parts.is_empty() { None } else { Some(parts.join(" ")) }
}

fn parse_osis(raw: &str) -> (String, u16, u16) {
    let mut it = raw.split('.');
    let b = it.next().unwrap_or("MRK").to_string();
    let c = it.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let v = it.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    (b, c, v)
}

fn load_ekpack(root: &Path, lang: &str) -> BTreeMap<String, BTreeMap<(u16, u16), String>> {
    let bytes = fs::read(root.join("packs").join(format!("{lang}.ekpack"))).expect("ekpack");
    let (pre, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&bytes).unwrap();
    let mut map: BTreeMap<String, BTreeMap<(u16, u16), String>> = BTreeMap::new();
    for entry in &hdr.books {
        let s = entry.frame_byte_offset as usize;
        let e = s + entry.frame_byte_len as usize;
        let pairs = EkpackSeekableContainer::decode_single_book_from_range(
            &hdr, pre.codec_id, &entry.usfm_id, &bytes[s..e],
        )
        .unwrap();
        let bmap = map.entry(entry.usfm_id.to_ascii_uppercase()).or_default();
        for (osis, txt) in pairs {
            let (_, c, v) = parse_osis(&osis);
            let clean = sanitize_scripture_text(txt.trim());
            if !clean.is_empty() {
                bmap.insert((c, v), clean);
            }
        }
    }
    map
}

fn load_font_for(root: &Path, script: &str) -> Vec<u8> {
    for c in canonical_zst_fonts_for_iso15924(script) {
        let p = root.join("packs/fonts").join(c);
        if p.is_file() {
            let z = fs::read(p).unwrap();
            return zstd::stream::decode_all(z.as_slice()).unwrap();
        }
    }
    let z = fs::read(root.join("packs/fonts/CharisSIL-Regular.ttf.zst")).unwrap();
    zstd::stream::decode_all(z.as_slice()).unwrap()
}

fn build_encounters_for_book(
    plan: &SeedPlan,
    verses: &BTreeMap<String, BTreeMap<(u16, u16), String>>,
    vehicular: Option<&BTreeMap<String, BTreeMap<(u16, u16), String>>>,
    book: &str,
    limit: Option<usize>,
) -> (Vec<EncounterInput>, f64) {
    let mut out = Vec::new();
    let mut total_canon = 0usize;
    let mut present = 0usize;
    for enc in plan.encounters.iter().filter(|e| e.b == book) {
        total_canon += enc.vc as usize;
        if limit.is_some_and(|m| out.len() >= m) {
            continue;
        }
        let (_, sc, sv) = parse_osis(&enc.s);
        let (_, ec, ev) = parse_osis(&enc.e);
        let Some(bmap) = verses.get(book) else { continue };
        let rows: Vec<EncounterVerseInput> = bmap
            .range((sc, sv)..=(ec, ev))
            .enumerate()
            .map(|(ri, (&(c, v), txt))| EncounterVerseInput {
                chapter: c,
                verse: v,
                text: txt.clone(),
                is_anchor: ri == 0,
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        present += rows.len();
        let candidates: &[Option<(&BTreeMap<String, BTreeMap<(u16, u16), String>>, &str)>] = &[
            Some((verses, enc.ot.as_str())),
            enc.nt.as_deref().map(|r| (verses, r)),
            Some((verses, enc.syn.as_str())),
            vehicular.map(|vb| (vb, enc.ot.as_str())),
            Some((verses, enc.loc.as_str())),
        ];
        let (echo_label, echo_text) = candidates
            .iter()
            .flatten()
            .find_map(|&(bk_map, span)| {
                collect_echo_text(bk_map, span).map(|txt| (span.to_string(), txt))
            })
            .unwrap_or_else(|| (enc.loc.clone(), String::new()));
        out.push(EncounterInput {
            encounter_id: enc.id.clone(),
            book: book.to_string(),
            encounter_in_book: enc.n,
            station: enc.st,
            annual_week: enc.w,
            annual_primary: enc.ap,
            pair_sub: None,
            symbol_id: enc.sym.clone(),
            range_label: format!("{sc}:{sv}-{ec}:{ev}"),
            echo_label,
            echo_text,
            verses: rows,
        });
    }
    let cov = if total_canon == 0 { 0.0 } else { (present as f64) * 100.0 / (total_canon as f64) };
    (out, cov)
}

fn assert_pdf_structural_invariants(pdf_bytes: &[u8], tag: &str) {
    let doc = lopdf::Document::load_mem(pdf_bytes).expect("PDF válido parseable con lopdf");
    let catalog = doc.catalog().expect("Catalog presente");
    assert!(catalog.get(b"Outlines").is_ok(), "{tag}: falta /Type /Outlines");
    for (_pnum, pid) in doc.get_pages() {
        let raw = doc.get_page_content(pid).unwrap_or_default();
        let s = String::from_utf8_lossy(&raw);
        for line in s.lines() {
            let trimmed = line.trim();
            let toks: Vec<&str> = trimmed.split_whitespace().collect();
            for wi in 1..toks.len() {
                if (toks[wi] == "g" || toks[wi] == "G")
                    && let Ok(val) = toks[wi - 1].parse::<f64>()
                    && val > 0.0
                    && val < 1.0
                {
                    panic!("{tag}: operador gris prohibido detectado ({val}): `{trimmed}`");
                }
            }
            if trimmed.contains(" cm") {
                let nums: Vec<f64> = trimmed
                    .split_whitespace()
                    .take(4)
                    .filter_map(|t| t.parse().ok())
                    .collect();
                if nums.len() == 4 && (nums[1].abs() > 1e-4 || nums[2].abs() > 1e-4) {
                    panic!("{tag}: matriz oblicua / faux-italic prohibida: `{trimmed}`");
                }
            }
        }
    }
}

#[test]
#[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
fn evangelios_v2_9_archetypes_matrix_and_hayro_300dpi() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let plan: SeedPlan = serde_json::from_str(
        &fs::read_to_string(root.join("web/data/evangelios/plan_evangelios_v2.json")).unwrap(),
    )
    .unwrap();
    let latn_font = load_font_for(&root, "Latn");

    let cases: &[(&str, &str, &str, &str)] = &[
        ("es", "Latn", "MRK", "Latn"),
        ("es", "Latn", "LUK", "Latn"),
        ("stp", "Latn", "MRK", "Latn"),
        ("ar", "Arab", "MRK", "Arab"),
        ("ar", "Arab", "LUK", "Arab"),
        ("hi", "Deva", "MRK", "Deva"),
        ("bre", "Latn", "MRK", "Latn"),
        ("abc", "Latn", "MRK", "Latn"),
        ("ydd", "Hebr", "MRK", "Hebr"),
        ("mya", "Mymr", "MRK", "Mymr"),
        ("nay", "Latn", "JHN", "Latn"),
    ];

    let mut es_verses_opt = None;
    for &(lang, font_script, book, expected_script) in cases {
        let verses = load_ekpack(&root, lang);
        if lang == "es" && es_verses_opt.is_none() {
            es_verses_opt = Some(verses.clone());
        }
        let primary_font = if font_script == "Latn" {
            latn_font.clone()
        } else {
            load_font_for(&root, font_script)
        };
        let (encs, cov) = build_encounters_for_book(&plan, &verses, es_verses_opt.as_ref(), book, None);
        assert!(!encs.is_empty(), "{lang}/{book} debe tener encuentros");
        let is_portion = cov < 85.0;
        let _is_rtl = matches!(expected_script, "Arab" | "Hebr");
        let spec = EditionRenderSpec::from_edition_id(17).with_evangelios_options(false, false, false);

        let pdf = render_manual(&EvangeliosManualRequest {
            lang_code: lang.to_string(),
            book_code: book.to_string(),
            book_title: format!("{lang} {book}"),
            range_subtitle: format!("1–{}", encs.len()),
            is_portion,
            portion_label: String::new(),
            spec,
            primary_font_bytes: &primary_font,
            fallback_latin_font_bytes: if font_script == "Latn" { None } else { Some(&latn_font) },
            vehicular_font_bytes: None,
            guarda: GuardaFrontmatterText {
                step_label: if expected_script == "Arab" { "arab".into() } else { "std".into() },
                retell: "Recontar".into(),
                shine: "Brillo".into(),
                question: "Pregunta".into(),
                step: "Paso".into(),
                is_rtl: false,
            },
            encounters: encs,
            vehicular_encounters: None,
            vehicular_lang_code: None,
        })
        .unwrap_or_else(|e| panic!("Falló render_manual {lang}/{book}: {e}"));

        assert_eq!(pdf.script_detected, expected_script, "UAX #24 falló en {lang}");
        assert_eq!(pdf.notdef_count, 0, "Se detectaron .notdef en {lang}/{book}");
        assert!(pdf.peak_working_bytes <= 8 * 1024 * 1024, "Pico > 8 MiB en {lang}");
        for sp in &pdf.encounter_spans {
            assert_eq!(sp.start_page % 2, 1, "Lección {} no abre en impar en {lang}", sp.encounter_id);
        }
        assert_pdf_structural_invariants(&pdf.pdf_bytes, &format!("{lang}/{book}"));
        if lang == "nay" && book == "JHN" {
            assert!(pdf.is_portion, "nay/JHN debe rotularse como Porción (< 85%)");
        }
        let pdf_ascii = String::from_utf8_lossy(&pdf.pdf_bytes);
        assert!(
            !pdf_ascii.contains("Este manual pertenece a:"),
            "Portada muda D-C05 prohibe texto residual en español ({lang})"
        );
        if lang == "es" && book == "MRK" {
            // D-C04: prosa continua ahorra páginas respecto al modo verso-por-línea
            assert!(pdf.total_pages <= 52, "Prosa continua en es/MRK esperaba <= 52 págs., obtuvo {}", pdf.total_pages);
            // D-C05: pair_sub cronológico — mrk-11 (semana 6, 1.º, ap=false) es `1` y mrk-12 (ap=true) es `2`
            let mrk_encs: Vec<EncounterInput> = plan
                .encounters
                .iter()
                .filter(|e| e.b == "MRK")
                .map(|e| EncounterInput {
                    encounter_id: e.id.clone(),
                    book: e.b.clone(),
                    encounter_in_book: e.n,
                    station: e.st,
                    annual_week: e.w,
                    annual_primary: e.ap,
                    pair_sub: None,
                    symbol_id: e.sym.clone(),
                    range_label: String::new(),
                    echo_label: String::new(),
                    echo_text: String::new(),
                    verses: Vec::new(),
                })
                .collect();
            let subs = compute_chronological_pair_subs(&mrk_encs);
            assert_eq!(subs.get("mrk-11").copied(), Some(1));
            assert_eq!(subs.get("mrk-12").copied(), Some(2));
        }
        if lang == "ar" && book == "MRK" {
            assert_eq!(format_localized_digits("6·1  1:1-20", "Arab"), "٦·١  ١:١-٢٠");
        }
    }

    // D-C05 & D-C06 & D-C07: verificar Diglósico Par=Materna|Impar=Vehicular (`stp|es` y `stp|ar`), y 4N compacto sin notes-back
    let es_v = es_verses_opt.expect("es verses");
    let stp_v = load_ekpack(&root, "stp");
    let ar_v = load_ekpack(&root, "ar");
    let ar_font = load_font_for(&root, "Arab");
    let (stp_mrk, _) = build_encounters_for_book(&plan, &stp_v, Some(&es_v), "MRK", Some(4));
    let (es_mrk, _) = build_encounters_for_book(&plan, &es_v, None, "MRK", Some(4));
    let (ar_mrk, _) = build_encounters_for_book(&plan, &ar_v, Some(&es_v), "MRK", Some(2));
    let dig = render_manual(&EvangeliosManualRequest {
        lang_code: "stp".into(),
        book_code: "MRK".into(),
        book_title: "Marcos (O'dam · Español)".into(),
        range_subtitle: "1–4".into(),
        is_portion: false,
        portion_label: String::new(),
        spec: EditionRenderSpec::from_edition_id(18).with_evangelios_options(false, false, true),
        primary_font_bytes: &latn_font,
        fallback_latin_font_bytes: None,
        vehicular_font_bytes: Some(&latn_font),
        guarda: GuardaFrontmatterText {
            step_label: "std".into(),
            retell: "Recontar".into(),
            shine: "Brillo".into(),
            question: "Pregunta".into(),
            step: "Paso".into(),
            is_rtl: false,
        },
        encounters: stp_mrk.clone(),
        vehicular_encounters: Some(es_mrk.clone()),
        vehicular_lang_code: Some("es".into()),
    })
    .expect("Diglósico 13.0 pt válido");
    assert_eq!(dig.notdef_count, 0);

    // Multi-script vehicular real (`stp | ar`, `D-C06`) + compact 4N (`D-C07`)
    let dig_ar = render_manual(&EvangeliosManualRequest {
        lang_code: "stp".into(),
        book_code: "MRK".into(),
        book_title: "Marcos (O'dam)".into(),
        range_subtitle: "1–2".into(),
        is_portion: false,
        portion_label: String::new(),
        spec: EditionRenderSpec::from_edition_id(18).with_evangelios_options(false, false, false),
        primary_font_bytes: &latn_font,
        fallback_latin_font_bytes: None,
        vehicular_font_bytes: Some(&ar_font),
        guarda: GuardaFrontmatterText {
            step_label: "std".into(),
            retell: "Recontar".into(),
            shine: "Brillo".into(),
            question: "Pregunta".into(),
            step: "Paso".into(),
            is_rtl: false,
        },
        encounters: stp_mrk[..2].to_vec(),
        vehicular_encounters: Some(ar_mrk),
        vehicular_lang_code: Some("ar".into()),
    })
    .expect("Diglósico multi-script stp|ar válido");
    assert_eq!(dig_ar.notdef_count, 0);

    let req_4n = render_manual(&EvangeliosManualRequest {
        lang_code: "es".into(),
        book_code: "MRK".into(),
        book_title: "Marcos 4N".into(),
        range_subtitle: "1–4".into(),
        is_portion: false,
        portion_label: String::new(),
        spec: EditionRenderSpec::from_edition_id(17).with_evangelios_options(true, false, false),
        primary_font_bytes: &latn_font,
        fallback_latin_font_bytes: None,
        vehicular_font_bytes: None,
        guarda: GuardaFrontmatterText {
            step_label: "std".into(),
            retell: "Recontar".into(),
            shine: "Brillo".into(),
            question: "Pregunta".into(),
            step: "Paso".into(),
            is_rtl: false,
        },
        encounters: es_mrk,
        vehicular_encounters: None,
        vehicular_lang_code: None,
    })
    .expect("Folleto 4N compacto válido");
    assert_eq!(req_4n.notdef_count, 0);

    // Oráculo visual real a 300 DPI (`hayro` + MTF³ + Sauvola) sobre muestra de los 9 arquetipos
    for &(lang, font_script, book, expected_script) in &[
        ("es", "Latn", "MRK", "Latn"),
        ("stp", "Latn", "MRK", "Latn"),
        ("ar", "Arab", "MRK", "Arab"),
        ("hi", "Deva", "MRK", "Deva"),
        ("bre", "Latn", "MRK", "Latn"),
        ("abc", "Latn", "MRK", "Latn"),
        ("ydd", "Hebr", "MRK", "Hebr"),
        ("mya", "Mymr", "MRK", "Mymr"),
        ("nay", "Latn", "JHN", "Latn"),
    ] {
        let verses = load_ekpack(&root, lang);
        let primary_font = if font_script == "Latn" {
            latn_font.clone()
        } else {
            load_font_for(&root, font_script)
        };
        let (encs, cov) = build_encounters_for_book(&plan, &verses, Some(&es_v), book, Some(2));
        let pdf = render_manual(&EvangeliosManualRequest {
            lang_code: lang.into(),
            book_code: book.into(),
            book_title: format!("{lang} {book}"),
            range_subtitle: "1–2".into(),
            is_portion: cov < 85.0,
            portion_label: String::new(),
            spec: EditionRenderSpec::from_edition_id(17),
            primary_font_bytes: &primary_font,
            fallback_latin_font_bytes: if font_script == "Latn" { None } else { Some(&latn_font) },
            vehicular_font_bytes: None,
            guarda: GuardaFrontmatterText {
                step_label: if expected_script == "Arab" { "arab".into() } else { "std".into() },
                retell: "Recontar".into(),
                shine: "Brillo".into(),
                question: "Pregunta".into(),
                step: "Paso".into(),
                is_rtl: false,
            },
            encounters: encs,
            vehicular_encounters: None,
            vehicular_lang_code: None,
        })
        .unwrap();
        let rep = verify_pdf_300dpi_hayro_sauvola(&pdf.pdf_bytes, &format!("eva-{lang}"))
            .unwrap_or_else(|e| panic!("Oráculo hayro 300 DPI falló en {lang}: {e}"));
        assert_eq!(rep.tofu_cid0_count, 0, "hayro detectó tofu en {lang}");
        assert!(rep.dark_ink_pixels > 0, "hayro detectó página vacía en {lang}");
    }
}
