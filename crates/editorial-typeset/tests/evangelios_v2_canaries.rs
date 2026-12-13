//! Suite Canario de 6 Arquetipos Extremos (`es`, `ar`, `ydd`, `stp|es`, `mya`, `nay`) (`SLICE-EV2D-12`, `D-R12`).
//!
//! Compila packs reales `.ekpack` + fuentes `.ttf.zst` reales sobre el motor único `editorial_typeset::evangelios_v2`,
//! cubriendo Libro `1..N`, Cuadernillo `4N` multipartes y Diglósico enfrenta-páginas, pasando íntegramente el oráculo.

use editorial_core::language::resolve_workspace_root;
use editorial_core::pack::EkpackSeekableContainer;
use editorial_core::versification_eng_org::{EngOrgMap, VerseRef};
use editorial_typeset::edition_render_spec::EditionRenderSpec;
use editorial_typeset::evangelios_v2::layout::{EncounterInput, EncounterVerseInput};
use editorial_typeset::evangelios_v2::protocol::sanitize_scripture_text;
use editorial_typeset::evangelios_v2::script_and_sea::detect_script_uax24;
use editorial_typeset::evangelios_v2::{
    EvangeliosManualRequest, GuardaFrontmatterText, render_manual_parts,
};
use editorial_typeset::font_closure_zst::canonical_zst_fonts_for_iso15924;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(serde::Deserialize)]
struct PlanJson {
    encounters: Vec<PlanEnc>,
}

#[derive(serde::Deserialize)]
struct PlanEnc {
    id: String,
    b: String,
    n: u16,
    st: u8,
    w: u16,
    #[serde(default)]
    ap: bool,
    s: String,
    e: String,
    sym: String,
    anc: String,
    ot: String,
    #[serde(default)]
    nt: Option<String>,
    syn: String,
    loc: String,
}

#[derive(serde::Deserialize)]
struct ShelfProfilesFile {
    p: BTreeMap<String, (String, u8, String, u8, u8, String, String, String, String)>,
}

#[derive(Clone)]
struct LangProfile {
    sc: String,
    _rtl: bool,
    br: String,
    por_mask: u8,
    m: [String; 3],
    bk: BTreeMap<String, String>,
}

fn decode_shelf_profiles(raw: &[u8]) -> BTreeMap<String, LangProfile> {
    let f: ShelfProfilesFile = serde_json::from_slice(raw).unwrap();
    f.p.into_iter()
        .map(|(lang, (sc, rtl, br, por_mask, _av, mrk, mat, luk, jhn))| {
            let m = editorial_typeset::evangelios_v2::script_and_sea::active_marks_mode(&sc)
                .unicode_marks()
                .map(str::to_string);
            let mut bk = BTreeMap::new();
            for (k, v) in [("MRK", mrk), ("MAT", mat), ("LUK", luk), ("JHN", jhn)] {
                if !v.is_empty() {
                    bk.insert(k.to_string(), v);
                }
            }
            (
                lang,
                LangProfile {
                    sc,
                    _rtl: rtl != 0,
                    br,
                    por_mask,
                    m,
                    bk,
                },
            )
        })
        .collect()
}

fn parse_pt(raw: &str) -> Option<(String, u16, u16)> {
    let mut it = raw.trim().split('.');
    let b = it.next()?.to_ascii_uppercase();
    let c = it.next()?.parse().ok()?;
    let v = it.next()?.split('-').next()?.parse().ok()?;
    Some((b, c, v))
}

fn parse_span(raw: &str) -> Option<(String, (u16, u16), (u16, u16))> {
    if let Some((a, b)) = raw.trim().split_once('-') {
        let (ba, ca, va) = parse_pt(a)?;
        let (_bb, cb, vb) = parse_pt(b)?;
        Some((ba, (ca, va), (cb, vb)))
    } else {
        let (b, c, v) = parse_pt(raw)?;
        Some((b, (c, v), (c, v)))
    }
}

type BookMap = BTreeMap<String, BTreeMap<(u16, u16), String>>;

fn decode_all_books(pack_bytes: &[u8]) -> BookMap {
    let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(pack_bytes).unwrap();
    let mut all: BookMap = BTreeMap::new();
    for entry in &hdr.books {
        let s = entry.frame_byte_offset as usize;
        let e = s + entry.frame_byte_len as usize;
        let pairs = EkpackSeekableContainer::decode_single_book_from_range(
            &hdr,
            preamble.codec_id,
            &entry.usfm_id,
            &pack_bytes[s..e],
        )
        .unwrap();
        let bmap = all.entry(entry.usfm_id.to_ascii_uppercase()).or_default();
        for (osis, txt) in pairs {
            if let Some((_, c, v)) = parse_pt(&osis) {
                let clean = sanitize_scripture_text(txt.trim());
                if !clean.is_empty() {
                    bmap.insert((c, v), clean);
                }
            }
        }
    }
    all
}

fn collect_echo_text(books: &BookMap, raw_span: &str) -> Option<String> {
    let (bk, (sc, sv), (ec, ev)) = parse_span(raw_span)?;
    let bmap = books.get(&bk)?;
    let mut parts: Vec<String> = bmap.range((sc, sv)..=(ec, ev)).map(|(_, t)| t.clone()).collect();
    if parts.is_empty() {
        let map = EngOrgMap::canonical();
        let s_org = map.eng_to_org(&VerseRef::new(&bk, sc, sv));
        let e_org = map.eng_to_org(&VerseRef::new(&bk, ec, ev));
        if let Some(ob) = books.get(&s_org.book) {
            parts = ob.range((s_org.chapter, s_org.verse)..=(e_org.chapter, e_org.verse))
                .map(|(_, t)| t.clone())
                .collect();
        }
    }
    if parts.is_empty() { None } else { Some(parts.join(" ")) }
}

fn resolve_echo_4level(enc: &PlanEnc, primary: &BookMap, vehicular: Option<&BookMap>) -> (String, String) {
    let candidates: &[Option<(&BookMap, &str)>] = &[
        Some((primary, enc.ot.as_str())),
        enc.nt.as_deref().map(|r| (primary, r)),
        Some((primary, enc.syn.as_str())),
        vehicular.map(|vb| (vb, enc.ot.as_str())),
        Some((primary, enc.loc.as_str())),
    ];
    for &(books, span) in candidates.iter().flatten() {
        if let Some(txt) = collect_echo_text(books, span) {
            return (span.to_string(), txt);
        }
    }
    (enc.loc.clone(), String::new())
}

fn decompress_font(root: &Path, script: &str) -> Vec<u8> {
    let fonts_dir = root.join("packs/fonts");
    for cand in canonical_zst_fonts_for_iso15924(script) {
        let p = fonts_dir.join(cand);
        if p.is_file() {
            let z = fs::read(p).unwrap();
            return zstd::stream::decode_all(z.as_slice()).unwrap();
        }
    }
    let fallback = fs::read(fonts_dir.join("CharisSIL-Regular.ttf.zst")).unwrap();
    zstd::stream::decode_all(fallback.as_slice()).unwrap()
}

fn build_encounters_for_book(
    plan: &PlanJson,
    all_books: &BookMap,
    book: &str,
    vehicular_books: Option<&BookMap>,
) -> Vec<EncounterInput> {
    let Some(verses) = all_books.get(book) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for enc in plan.encounters.iter().filter(|e| e.b == book) {
        let Some((_, sc, sv)) = parse_pt(&enc.s) else { continue };
        let Some((_, ec, ev)) = parse_pt(&enc.e) else { continue };
        let anc = parse_pt(&enc.anc);
        let mut evs = Vec::new();
        for (&(c, v), txt) in verses.range((sc, sv)..=(ec, ev)) {
            evs.push(EncounterVerseInput {
                chapter: c,
                verse: v,
                text: txt.clone(),
                is_anchor: anc.as_ref().is_some_and(|(_, ac, av)| *ac == c && *av == v),
            });
        }
        if evs.is_empty() {
            continue;
        }
        if !evs.iter().any(|v| v.is_anchor) {
            evs[0].is_anchor = true;
        }
        let range_label = if sc == ec {
            format!("{}:{}-{}", sc, sv, ev)
        } else {
            format!("{}:{}–{}:{}", sc, sv, ec, ev)
        };
        let (echo_label, echo_text) = resolve_echo_4level(enc, all_books, vehicular_books);
        out.push(EncounterInput {
            encounter_id: enc.id.clone(),
            book: enc.b.clone(),
            encounter_in_book: enc.n,
            station: enc.st,
            annual_week: enc.w,
            annual_primary: enc.ap,
            pair_sub: None,
            symbol_id: enc.sym.clone(),
            range_label,
            echo_label,
            echo_text,
            verses: evs,
        });
    }
    out
}

#[test]
fn test_six_extreme_canaries_pass_integrated_oracle_and_layout_ir() {
    let root = resolve_workspace_root();
    let plan: PlanJson =
        serde_json::from_slice(&fs::read(root.join("web/data/evangelios/plan_evangelios_v2.json")).unwrap())
            .unwrap();
    let profiles =
        decode_shelf_profiles(&fs::read(root.join("web/data/evangelios/profiles_shelf_v2.json")).unwrap());
    let latin_font = decompress_font(&root, "Latn");
    let es_pack = fs::read(root.join("packs/es.ekpack")).unwrap();
    let es_books = decode_all_books(&es_pack);

    assert_eq!(profiles["ydd"].br, "en", "H34: ydd neutral bridge must be en");
    assert_eq!(profiles["stp"].br, "es", "stp explicit vehicular bridge must remain es");

    let cases = [
        ("es", "MRK", false, false, false),
        ("es", "MAT", true, false, false),
        ("es", "LUK", false, false, true),
        ("ar", "MRK", false, false, false),
        ("ydd", "MRK", false, false, false),
        ("uig", "MRK", false, false, false),
        ("stp", "MRK", true, true, false),
        ("mya", "MRK", false, false, false),
        ("nay", "MAT", false, false, false),
    ];

    for (lang, book, booklet_4n, diglossic, large_print) in cases {
        let pack_bytes = fs::read(root.join("packs").join(format!("{lang}.ekpack"))).unwrap();
        let book_verses = decode_all_books(&pack_bytes);
        let encs = build_encounters_for_book(&plan, &book_verses, book, if diglossic { Some(&es_books) } else { None });
        assert!(!encs.is_empty(), "{lang}/{book} must have encounters");
        let total_book_encs = plan.encounters.iter().filter(|e| e.b == book).count();
        let prof = profiles.get(lang).expect("profile present");
        let bk_bit = match book { "MRK" => 1, "MAT" => 2, "LUK" => 4, "JHN" => 8, _ => 0 };
        let is_portion = lang == "nay" || (prof.por_mask & bk_bit) != 0 || prof.por_mask == 1;
        let portion_label = if is_portion {
            format!("{}% · {}/{}", (encs.len() * 100) / total_book_encs.max(1), encs.len(), total_book_encs)
        } else {
            String::new()
        };

        let sample = encs[0]
            .verses
            .iter()
            .take(6)
            .map(|v| v.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let script = detect_script_uax24(&sample);
        assert_eq!(script, prof.sc.as_str(), "profile script matches live UAX24 for {lang}");
        let f1 = if script == "Latn" {
            latin_font.clone()
        } else {
            decompress_font(&root, script)
        };
        let veh_encs = if diglossic {
            Some(build_encounters_for_book(&plan, &es_books, book, None))
        } else {
            None
        };
        let sub = match (
            encs.first().and_then(|e| e.verses.first()),
            encs.last().and_then(|e| e.verses.last()),
        ) {
            (Some(v1), Some(v2)) => format!("{}:{} – {}:{}", v1.chapter, v1.verse, v2.chapter, v2.verse),
            _ => "1:1".to_string(),
        };
        let spec_id = if diglossic { 18 } else { 17 };
        let guarda_override = if lang == "uig" {
            GuardaFrontmatterText {
                step_label: prof.m[1].clone(),
                retell: "重述".to_string(),
                shine: "发光".to_string(),
                question: "问题".to_string(),
                step: "行动".to_string(),
                is_rtl: false,
            }
        } else {
            GuardaFrontmatterText {
                step_label: prof.m[1].clone(),
                retell: "Recontar".to_string(),
                shine: "Brilla".to_string(),
                question: "Pregunta".to_string(),
                step: "Paso".to_string(),
                is_rtl: false,
            }
        };
        let req = EvangeliosManualRequest {
            lang_code: lang.to_string(),
            book_code: book.to_string(),
            book_title: prof.bk.get(book).unwrap().clone(),
            range_subtitle: sub,
            is_portion,
            portion_label,
            spec: EditionRenderSpec::from_edition_id(spec_id)
                .with_evangelios_options(booklet_4n, false, large_print),
            primary_font_bytes: &f1,
            fallback_latin_font_bytes: if script == "Latn" { None } else { Some(&latin_font) },
            vehicular_font_bytes: if diglossic { Some(&latin_font) } else { None },
            guarda: guarda_override,
            encounters: encs,
            vehicular_encounters: veh_encs,
            vehicular_lang_code: if diglossic { Some("es".to_string()) } else { None },
        };
        let parts = render_manual_parts(&req)
            .unwrap_or_else(|e| panic!("Canary {lang}/{book} (4n={booklet_4n}, dig={diglossic}, lp={large_print}) failed oracle: {e}"));
        assert!(!parts.is_empty());
        assert_eq!(parts[0].notdef_count, 0, "Canary {lang}/{book} MUST have 0 .notdef");
        if lang == "es" && book == "LUK" && large_print {
            assert_eq!(parts[0].encounter_spans[0].start_page % 2, 1, "H31: LUK 32 at 13pt MUST start on ODD folio");
        }
        if booklet_4n && parts.len() > 1 {
            // Confirmar 0 páginas > 16 hojas por cuadernillo
            for p in &parts {
                assert!(p.total_pages <= 32, "4N spread count <= 16 sheets");
            }
        }
    }
}

#[test]
fn test_ola_kb_rust_regressions_diglossia_pair_sub_rtl_digits_gb9c_and_plan_edges() {
    use editorial_typeset::evangelios_v2::compute_booklet_4n_frontmatter_overhead;
    use editorial_typeset::evangelios_v2::frontmatter::build_toc_guarda_page_slice;
    use editorial_typeset::evangelios_v2::layout::{ActiveFontSlot, LayoutGeometry};
    use editorial_typeset::evangelios_v2::plan::{
        PlanBlock, build_document_plan, estimate_encounter_logical_pages, plan_encounter_side,
    };
    use editorial_typeset::evangelios_v2::prose_runs::split_oversized_word;
    use editorial_typeset::evangelios_v2::script_and_sea::{
        format_localized_digits_for_lang, uses_eastern_arabic_digits,
    };
    use editorial_typeset::evangelios_v2::{EncounterSpan, compute_chronological_pair_subs};

    let root = resolve_workspace_root();
    let plan: PlanJson =
        serde_json::from_slice(&fs::read(root.join("web/data/evangelios/plan_evangelios_v2.json")).unwrap())
            .unwrap();
    let profiles =
        decode_shelf_profiles(&fs::read(root.join("web/data/evangelios/profiles_shelf_v2.json")).unwrap());
    let latin_font = decompress_font(&root, "Latn");
    let es_books = decode_all_books(&fs::read(root.join("packs/es.ekpack")).unwrap());

    // 1. Diglosia mismo-script no-latino (`mag+hi`, ambos Devanagari) con vehicular_font_bytes = None -> 0 .notdef
    let mag_prof = profiles.get("mag").expect("mag profile");
    let hi_prof = profiles.get("hi").expect("hi profile");
    let deva_font = decompress_font(&root, "Deva");
    let mag_books = decode_all_books(&fs::read(root.join("packs/mag.ekpack")).unwrap());
    let hi_books = decode_all_books(&fs::read(root.join("packs/hi.ekpack")).unwrap());
    let mag_encs = build_encounters_for_book(&plan, &mag_books, "MRK", Some(&hi_books));
    let hi_encs = build_encounters_for_book(&plan, &hi_books, "MRK", None);
    let req_mag_hi = EvangeliosManualRequest {
        lang_code: "mag".to_string(),
        book_code: "MRK".to_string(),
        book_title: mag_prof.bk.get("MRK").cloned().unwrap_or_else(|| "MRK".to_string()),
        range_subtitle: "1:1 – 16:20".to_string(),
        is_portion: false,
        portion_label: String::new(),
        spec: EditionRenderSpec::from_edition_id(18).with_evangelios_options(false, false, false),
        primary_font_bytes: &deva_font,
        fallback_latin_font_bytes: Some(&latin_font),
        vehicular_font_bytes: None,
        guarda: GuardaFrontmatterText {
            step_label: "?".to_string(),
            retell: hi_prof.m.first().cloned().unwrap_or_else(|| "Retell".to_string()),
            shine: "Shine".to_string(),
            question: "Question".to_string(),
            step: "Step".to_string(),
            is_rtl: false,
        },
        encounters: mag_encs[..4.min(mag_encs.len())].to_vec(),
        vehicular_encounters: Some(hi_encs[..4.min(hi_encs.len())].to_vec()),
        vehicular_lang_code: Some("hi".to_string()),
    };
    let mag_parts = render_manual_parts(&req_mag_hi).expect("mag+hi same-script diglossia must pass");
    assert_eq!(mag_parts[0].notdef_count, 0, "mag+hi must emit 0 .notdef");

    // 2. Porción diglósica `nay+es`: `nay` parcial sin pánico ni SoloClosingMarks
    let nay_books = decode_all_books(&fs::read(root.join("packs/nay.ekpack")).unwrap());
    let mut nay_encs = build_encounters_for_book(&plan, &nay_books, "JHN", Some(&es_books));
    if nay_encs.len() >= 2 {
        // Simular lado vehicular parcial (primer encuentro vacío) -> degrada limpio a PaddingBlank
        let mut partial_es = build_encounters_for_book(&plan, &es_books, "JHN", None);
        if !partial_es.is_empty() {
            partial_es[0].verses.clear();
        }
        nay_encs.truncate(4);
        let req_nay_es = EvangeliosManualRequest {
            lang_code: "nay".to_string(),
            book_code: "JHN".to_string(),
            book_title: "Juan".to_string(),
            range_subtitle: "JHN".to_string(),
            is_portion: true,
            portion_label: "18%".to_string(),
            spec: EditionRenderSpec::from_edition_id(18).with_evangelios_options(true, false, false),
            primary_font_bytes: &latin_font,
            fallback_latin_font_bytes: None,
            vehicular_font_bytes: None,
            guarda: GuardaFrontmatterText {
                step_label: "?".to_string(),
                retell: "Recontar".to_string(),
                shine: "Brilla".to_string(),
                question: "Pregunta".to_string(),
                step: "Paso".to_string(),
                is_rtl: false,
            },
            encounters: nay_encs,
            vehicular_encounters: Some(partial_es),
            vehicular_lang_code: Some("es".to_string()),
        };
        let nay_parts = render_manual_parts(&req_nay_es).expect("nay+es partial diglossic must pass");
        assert_eq!(nay_parts[0].notdef_count, 0);
    }

    // 3. `luk-01` exportado individualmente con `pair_sub: Some(1)` debe fijar `25·1`
    let mut luk_encs = build_encounters_for_book(&plan, &es_books, "LUK", None);
    let mut luk01 = luk_encs.swap_remove(0);
    assert_eq!(luk01.encounter_id, "luk-01");
    assert_eq!(luk01.annual_week, 25);
    assert!(!luk01.annual_primary);
    luk01.pair_sub = Some(1);
    let subs_luk01 = compute_chronological_pair_subs(&[luk01.clone()]);
    assert_eq!(subs_luk01.get("luk-01").copied(), Some(1), "explicit pair_sub=1 must pin 25·1");

    // 4. TOC 2 columnas RTL (`ar`/`ydd`): columna derecha recibe primeros encuentros
    let lat_slot = ActiveFontSlot::from_bytes("F1", "Test", &latin_font).unwrap();
    let mut slots = [lat_slot];
    let geom_rtl = LayoutGeometry {
        page_w_pt: 595.28,
        page_h_pt: 841.89,
        inner_margin_pt: 44.0,
        outer_margin_pt: 28.0,
        top_margin_pt: 44.0,
        bottom_margin_pt: 44.0,
        diglossic_bottom_air_pt: 0.0,
        font_pt: 11.5,
        leading_pt: 16.0,
        binding_is_rtl: true,
        is_rtl: true,
        script: "Latn",
        eastern_arabic_digits: false,
    };
    let mut toc_encs = Vec::new();
    let mut toc_spans = Vec::new();
    for i in 1..=20u16 {
        let eid = format!("mrk-{i:02}");
        toc_encs.push(EncounterInput {
            encounter_id: eid.clone(),
            book: "MRK".to_string(),
            encounter_in_book: i,
            station: 1,
            annual_week: i,
            annual_primary: true,
            pair_sub: Some(1),
            symbol_id: "sym-lamp-road".to_string(),
            range_label: format!("{i}:1-5"),
            echo_label: String::new(),
            echo_text: String::new(),
            verses: vec![],
        });
        toc_spans.push(EncounterSpan {
            encounter_id: eid,
            range_label: format!("{i}:1-5"),
            start_page: (i as usize) * 2 + 1,
            end_page: (i as usize) * 2 + 2,
        });
    }
    let dummy_req = EvangeliosManualRequest {
        lang_code: "ydd".to_string(),
        book_code: "MRK".to_string(),
        book_title: "Mark".to_string(),
        range_subtitle: "1:1-16:20".to_string(),
        is_portion: false,
        portion_label: String::new(),
        spec: EditionRenderSpec::from_edition_id(17),
        primary_font_bytes: &latin_font,
        fallback_latin_font_bytes: None,
        vehicular_font_bytes: None,
        guarda: GuardaFrontmatterText {
            step_label: "?".to_string(),
            retell: "Retell".to_string(),
            shine: "Shine".to_string(),
            question: "Q".to_string(),
            step: "Step".to_string(),
            is_rtl: false,
        },
        encounters: toc_encs.clone(),
        vehicular_encounters: None,
        vehicular_lang_code: None,
    };
    let mut nd = 0usize;
    let sym_map = BTreeMap::new();
    let raw_toc = build_toc_guarda_page_slice(
        &dummy_req,
        &toc_encs,
        &compute_chronological_pair_subs(&toc_encs),
        &toc_spans,
        0,
        20,
        false,
        true,
        14.0,
        9.0,
        2,
        geom_rtl,
        &mut slots,
        0,
        None,
        &sym_map,
        &mut nd,
    );
    let ops_str = String::from_utf8_lossy(&raw_toc.ops);
    let td_xs: Vec<f64> = ops_str
        .lines()
        .filter_map(|l| {
            let tf_idx = l.find(" Tf ")?;
            let after_tf = &l[tf_idx + 4..];
            after_tf.split_whitespace().next()?.parse::<f64>().ok()
        })
        .collect();
    assert!(td_xs.len() >= 40, "expected >= 40 positioned TOC ops (20 rows x [page,title]), got {}", td_xs.len());
    assert!(td_xs[0] > td_xs[20], "RTL 2-col TOC row 0 page (x={}) must sit to the RIGHT of row 10 page (x={})", td_xs[0], td_xs[20]);
    assert!(td_xs[1] > td_xs[21], "RTL 2-col TOC row 0 title (x={}) must sit to the RIGHT of row 10 title (x={})", td_xs[1], td_xs[21]);

    // 5. Dígitos persas/urdú (`0x06F0` `۰۱۲۳`) vs árabe (`0x0660` `٠١٢٣`)
    assert!(uses_eastern_arabic_digits("fa"));
    assert!(uses_eastern_arabic_digits("ur"));
    assert!(!uses_eastern_arabic_digits("ar"));
    assert_eq!(format_localized_digits_for_lang("0123", "Arab", true), "۰۱۲۳");
    assert_eq!(format_localized_digits_for_lang("0123", "Arab", false), "٠١٢٣");

    // 6. Indic `GB9c` conjunct linker (`mal`/`tam`) nunca parte Virama+Consonante
    let mal_font = decompress_font(&root, "Mlym");
    let mal_slot = ActiveFontSlot::from_bytes("F1", "Malayalam", &mal_font).unwrap();
    let mal_long = "ക്ഷ".repeat(45);
    let mal_pieces = split_oversized_word(&mal_long, "Mlym", false, &[mal_slot], 0, None, 11.5, 110.0);
    assert!(mal_pieces.len() > 1);
    assert!(mal_pieces.iter().all(|p| !p.ends_with('\u{0D4D}')), "Malayalam GB9c must never break after virama: {:?}", mal_pieces);

    let tam_font = decompress_font(&root, "Taml");
    let tam_slot = ActiveFontSlot::from_bytes("F1", "Tamil", &tam_font).unwrap();
    let tam_long = "க்ஷ".repeat(45);
    let tam_pieces = split_oversized_word(&tam_long, "Taml", false, &[tam_slot], 0, None, 11.5, 110.0);
    assert!(tam_pieces.len() > 1);
    assert!(tam_pieces.iter().all(|p| !p.ends_with('\u{0BCD}')), "Tamil GB9c must never break after virama: {:?}", tam_pieces);

    // 7 & 8. Degradación `DropCap -> ChapterBadge` preserva `hang_punct` y `AnchorRule` flushes tras salto de página
    let enc_drop = EncounterInput {
        encounter_id: "mrk-hang".to_string(),
        book: "MRK".to_string(),
        encounter_in_book: 1,
        station: 1,
        annual_week: 1,
        annual_primary: true,
        pair_sub: Some(1),
        symbol_id: "sym-way".to_string(),
        range_label: "1:1-6".to_string(),
        echo_label: String::new(),
        echo_text: String::new(),
        verses: vec![
            EncounterVerseInput {
                chapter: 1,
                verse: 1,
                text: "En aquel tiempo dijo a sus discipulos muchas palabras de gracia y verdad para todos los pueblos.".to_string(),
                is_anchor: false,
            },
            EncounterVerseInput {
                chapter: 1,
                verse: 2,
                text: "Palabra fiel y digna de ser recibida por todos en el camino de la vida.".to_string(),
                is_anchor: false,
            },
            EncounterVerseInput {
                chapter: 2,
                verse: 1,
                text: "«¿Quién puede perdonar pecados sino solo Dios en el cielo y en la tierra?»".to_string(),
                is_anchor: true,
            },
        ],
    };
    let tight_geom = LayoutGeometry {
        page_w_pt: 421.0,
        page_h_pt: 186.0,
        inner_margin_pt: 32.0,
        outer_margin_pt: 28.0,
        top_margin_pt: 32.0,
        bottom_margin_pt: 32.0,
        diglossic_bottom_air_pt: 0.0,
        font_pt: 11.5,
        leading_pt: 16.0,
        binding_is_rtl: false,
        is_rtl: false,
        script: "Latn",
        eastern_arabic_digits: false,
    };
    let side = plan_encounter_side(&enc_drop, "Marcos", 1, tight_geom, &slots, 0, None);
    let badge_lines: Vec<String> = side
        .iter()
        .filter(|pg| pg.blocks.iter().any(|b| matches!(b, PlanBlock::ChapterBadge { chapter: 2, .. })))
        .flat_map(|pg| pg.blocks.iter())
        .filter_map(|b| match b {
            PlanBlock::ProseLine { segments, .. } => Some(segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("")),
            _ => None,
        })
        .collect();
    if !badge_lines.is_empty() {
        assert!(badge_lines.iter().any(|s| s.contains('«')), "ChapterBadge degradation must restore hang_punct '«', got {:?}", badge_lines);
    }
    for (pi, pg) in side.iter().enumerate() {
        assert!(
            !matches!(pg.blocks.last(), Some(PlanBlock::AnchorRule { .. })),
            "Page {} must NEVER end with orphaned AnchorRule after DropCap/Badge flush",
            pi
        );
    }

    // 9. Monolingual `4N` con TOC de 2 págs -> overhead == 4 y `emit_notes_back` parity en `estimate_encounter_logical_pages`
    assert_eq!(compute_booklet_4n_frontmatter_overhead(2, false), 4);
    assert_eq!(compute_booklet_4n_frontmatter_overhead(2, true), 3);
    let short_mono = build_encounters_for_book(&plan, &es_books, "MRK", None).into_iter().take(1).collect::<Vec<_>>();
    let plan_nb = build_document_plan(
        &dummy_req,
        &short_mono,
        None,
        geom_rtl,
        595.28,
        841.89,
        None,
        None,
        &slots,
        false,
        true,
    )
    .unwrap();
    let est_nb = estimate_encounter_logical_pages(
        &short_mono[0],
        None,
        "Marcos",
        1,
        geom_rtl,
        None,
        &slots,
        None,
        None,
        false,
        true,
    );
    assert_eq!(est_nb % 2, 0, "emit_notes_back_if_odd must align odd mono encounter to even logical pages");
    assert!(plan_nb.pages.len() >= 4);

    // 10. Ola L-A canaries: zh-Hant -> Hant, ur -> Arab (۰۱۲۳), mni/MRK C1 quotes -> 0 .notdef
    assert_eq!(
        editorial_typeset::evangelios_v2::script_and_sea::resolve_bcp47_script_override("zh-Hant", "Hans"),
        "Hant"
    );
    assert_eq!(
        editorial_typeset::evangelios_v2::script_and_sea::resolve_bcp47_script_override("ur", "Arab"),
        "Arab"
    );
    assert!(uses_eastern_arabic_digits("ur"));
    assert_eq!(format_localized_digits_for_lang("6·1  1:1-20", "Arab", true), "۶·۱  ۱:۱-۲۰");

    let mni_path = root.join("packs/mni.ekpack");
    if mni_path.is_file() {
        let mni_books = decode_all_books(&fs::read(&mni_path).unwrap());
        let mut mni_encs = build_encounters_for_book(&plan, &mni_books, "MRK", Some(&es_books));
        mni_encs.truncate(2);
        for enc in &mut mni_encs {
            for v in &mut enc.verses {
                v.text = editorial_typeset::evangelios_v2::protocol::sanitize_scripture_text(&v.text);
            }
        }
        let mni_req = EvangeliosManualRequest {
            lang_code: "mni".to_string(),
            book_code: "MRK".to_string(),
            book_title: "Mark".to_string(),
            range_subtitle: "1:1 – 2:12".to_string(),
            is_portion: false,
            portion_label: String::new(),
            spec: EditionRenderSpec::from_edition_id(17),
            primary_font_bytes: &latin_font,
            fallback_latin_font_bytes: None,
            vehicular_font_bytes: None,
            guarda: dummy_req.guarda.clone(),
            encounters: mni_encs,
            vehicular_encounters: None,
            vehicular_lang_code: None,
        };
        let mni_out = render_manual_parts(&mni_req).expect("mni/MRK C1 normalized must pass oracle");
        assert_eq!(mni_out[0].notdef_count, 0, "mni/MRK must have 0 .notdef after C1 normalization");
    }

    // 11. SLICE-PM-09: Colofón dual post-mortem discreto en Page 1 con 0 .notdef y 0 jerga
    let colophon_line = editorial_typeset::evangelios_v2::frontmatter::postmortem_dual_colophon_line();
    assert!(colophon_line.contains("ekovoz.github.io") && colophon_line.contains("archive.org/details/ekovoz"));
    let mut cover_nd = 0usize;
    let cover_raw = editorial_typeset::evangelios_v2::frontmatter::build_cover_page(
        &dummy_req,
        geom_rtl,
        &mut slots,
        0,
        None,
        &sym_map,
        &mut cover_nd,
    );
    assert_eq!(cover_nd, 0, "cover dual colophon must produce 0 .notdef");
    assert!(!cover_raw.ops.is_empty(), "cover stream must emit geometry + colophon ops");
}
